//! The limiter: what it knows of each endpoint and policy, each lane's
//! count, and the arithmetic that turns a lane's last report and its sends
//! since into a wait.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C18** (state keyed by policy name, from headers): a lane is the key
//!   its policy's sends share ([`policy_state_key`]), per account where
//!   every rule of the policy is `Account`'s; a route sends on a lane of
//!   its own, its endpoint key, until a report names its policy. A lane
//!   whose policy mixes scopes holds a count for each account's `Account`
//!   rules and one for the rest ([`Limiter::counted_on`]), as GGG counts
//!   them (N37), and C219 holds of each.
//! - **C19** (paced as counted; retired to C219, a lane's count, its rule
//!   and reason this bullet): a counted send whose answer carries no
//!   usable policy headers is paced as if the server counted it, as a send
//!   lost in transport is, since a run of headerless origin 503s (N35, the
//!   origin's bare 503) went out unpaced; this bounds an outage at the
//!   policy's own rate with no new policy. A 2xx's job keeps its body
//!   (C220, a body stands), and any other such job fails and is never
//!   sent again (C26, a 429's fate). The mechanism is C219's: such a send
//!   stays among its lane's sends since and moves the report's time to
//!   its exchange's end ([`Limiter::end`]).
//! - **C219** (a lane's count): the choke point tells the limiter three
//!   events of each send, under its lock: its handoff to the transport
//!   ([`Limiter::hand_off`], which issues its [`SendId`]), its headers
//!   ([`Limiter::heard`], at the instant they came) and its exchange's end
//!   ([`Limiter::end`]: its body complete or cut, or its send dropped).
//!   A lane holds its last report, the request it is of and when it came,
//!   and the counted sends since: each handed off after that request.
//!   Order is by those events, never by clock readings, so a send answered
//!   before the next handoff is never added twice. Two routes that learn
//!   they share a lane may each have a send the other's report leaves
//!   out: the one over C219 names, which C222's one send per lane allows
//!   only at that discovery. A report of an older request than the
//!   held one's is dropped; a newer one replaces the count, up or down,
//!   whatever its shape (N9). A window full by its report's hits plus the
//!   sends since is full until one period and [`REPORT_MARGIN`] after its
//!   count is dated, and from then only the unanswered count. The count is
//!   dated when the report's headers came, and moved to the end of each
//!   send since that ends with no usable report on its lane; the rules'
//!   age a quote gives stays the report's. A HEAD has an id and is never
//!   counted (N24).
//! - **C223** (a route's opening): a route is opened by the end of a HEAD
//!   on it ([`Limiter::end`]) unless a block or a 401 answered it, and
//!   the opened routes are a lifetime's; [`Limiter::head_due`] reads it,
//!   and the excused routes, under the step's lock. Opening is apart from
//!   a route's lane: a route opened unlearned is on its own lane until a
//!   report names its policy, and a route learned by a HEAD a 401
//!   answered stays unopened.
//!
//! - **C222** (a send's start): a lane is busy while a send on a route
//!   that is on it now is unanswered, a HEAD's too ([`Limiter::admit`]),
//!   so a report that moves a route moves its unanswered send with it;
//!   and no send starts within [`SPACING`] of the last one handed off,
//!   on any lane, which [`Limiter::wait_for`] reads, so the dispatcher's
//!   hint and every estimate see it as admission does.
//!
//! The limiter paces by the count and the spacing alone. What a 429 or a reported
//! restriction asks is a closure's, the ladder's (the daemon's `ladder.rs`,
//! C216): no hold here waits on a `Retry-After` or a `restricted` time.

use super::*;

/// C219: how long past one period after its report came a full window
/// stays full. Nothing a report counts outlives one period after it came
/// (N62, hits counted from bucket starts); this is the clocks' slack.
pub const REPORT_MARGIN: Duration = Duration::from_millis(100);
/// C219: how long a lane no report has reached waits after a counted send
/// that brought none, a declared policyless route aside (C32).
pub const UNREACHED_WAIT: Duration = Duration::from_secs(60);
/// C222: no two sends start within this of each other, on any lane: the
/// C++ app's pace, which GGG has seen for years (N26), five starts a
/// second across every lane.
pub const SPACING: Duration = Duration::from_millis(200);
/// How long a send waits before it asks again where a timer is the only
/// thing there is (C226: every other wait at a start ends when told):
/// after its own trial's write failed, which nothing tells, and in a
/// window full of sends not yet answered (`window_at`), whose answers
/// come when they come. A test's reading of a lane (`ChokePoint::check`)
/// says it too while another's trial is out. The first and the last are
/// the daemon's ladder's and its choke point's, which read it from here.
pub const ASK_AGAIN: Duration = Duration::from_secs(1);
/// The OAuth token endpoint's route: accountless (N33), and sent no HEAD
/// first (C223, an excused route).
pub const TOKEN_ROUTE: &str = "oauth-token";

// ---- the limiter ----------------------------------------------------------

/// Which lane one endpoint (URL path) is on, as the limiter knows it.
/// Whether a HEAD is due on it is apart ([`Limiter::head_due`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointState {
    /// No report has named its policy: it is on a lane of its own.
    Unknown,
    /// Governed by the named policy.
    Policy(String),
    /// Answered 2xx with no rate-limit headers at all, on a route declared
    /// policyless (`Limiter::declare_policyless`; per-route knowledge, as
    /// `GET /profile` is, N38). Paced by nothing but its lane and the
    /// spacing (C222).
    /// Strict observation never creates it for any other route.
    Policyless,
}

/// The limiter's endpoint key: the route, plus the account the send is for
/// when there is one, by its id (C211) — `stash@<account id>`. It never reads the
/// account; it only decides whether a policy's *state* is per account, and
/// that comes from the policy's own `X-Rate-Limit-Rules` (N37: `Account`
/// rules count per account on GGG's side; `Ip` rules per IP).
pub fn endpoint_key(route: &str, account: Option<&str>) -> String {
    match account {
        Some(account) => format!("{route}@{account}"),
        None => route.to_string(),
    }
}

/// `(route, account)` of an endpoint key. Routes never contain `@`.
pub fn split_endpoint_key(key: &str) -> (&str, Option<&str>) {
    match key.split_once('@') {
        Some((route, account)) => (route, Some(account)),
        None => (key, None),
    }
}

/// The key of the lane a policy's sends share: per account when every
/// rule of the policy is `Account`-scoped and the send was for an account;
/// the bare policy name otherwise (`Ip` rules, a policy mixing scopes,
/// whose sends share its `Ip` counters whatever their account, or a send
/// with no account).
pub(crate) fn policy_state_key(policy: &Policy, account: Option<&str>) -> String {
    let all_account = !policy.rules.is_empty() && policy.rules.iter().all(|r| r.name == "Account");
    match account {
        Some(account) if all_account => account_key(&policy.name, account),
        _ => policy.name.clone(),
    }
}

/// The key `account`'s own count on the policy `name` is kept under.
fn account_key(name: &str, account: &str) -> String {
    format!("{name}@{account}")
}

/// The policy name in a state key (`stash-request-limit@<account id>` →
/// `stash-request-limit`).
pub(crate) fn policy_name_of(state_key: &str) -> &str {
    split_endpoint_key(state_key).0
}

/// C219: a send, by the order the choke point handed it to the transport:
/// a later handoff has a greater id. A send refused before its start
/// (a bearer bound off the API origin, C128) has none, and is no send.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SendId(u64);

/// A send handed to the transport whose exchange has not ended.
#[derive(Clone)]
struct Unanswered {
    endpoint: String,
    /// The lane it started on: its policy's state key, or the endpoint
    /// itself while no report has reached the route.
    lane: String,
    /// A GET or a POST; a HEAD is not counted (N24), and it is the one
    /// send that is not.
    counted: bool,
    /// Its headers carried a usable report, whichever lane took it.
    reported: bool,
}

/// One of a lane's sends since its report.
/// `pub` for the daemon's tests alone, until #594 narrows it.
#[derive(Clone, Copy, Debug)]
pub struct Since {
    id: SendId,
    answered: bool,
}

/// One count of a lane: its last report and the sends since (C219). A
/// lane holds one, or where its policy mixes scopes one for each part
/// (C18).
/// `pub` with three fields for the daemon's tests alone, until #594 narrows it.
#[derive(Clone)]
pub struct PolicyState {
    /// The report: the policy, its rules those this count is of, and each
    /// window's count as GGG gave them.
    pub policy: Policy,
    /// The request the report is of.
    report: SendId,
    /// When the report's headers came: the age a quote and the dashboard
    /// give its rules.
    headers_at: Instant,
    /// When the lane's count is dated, for its windows to free from: the
    /// report's headers, moved to the end of each send since that ended
    /// with no report this lane took.
    pacing_basis: Instant,
    /// The lane's counted sends handed off after the report's request, in
    /// handoff order.
    pub since: Vec<Since>,
    /// The raw headers, for the dashboard.
    pub raw: serde_json::Value,
}

impl PolicyState {
    /// The sends since, and those of them not yet answered.
    fn counts(&self) -> (u32, u32) {
        (
            count_of(self.since.len()),
            count_of(self.since.iter().filter(|s| !s.answered).count()),
        )
    }

    /// The report a send handed off at `t` and answered at once would
    /// bring: each window's count as admission reads it at `t`
    /// ([`window_at`]), every send before it included, plus the send
    /// itself.
    fn report_at(&self, t: Instant) -> Policy {
        let (since, unanswered) = self.counts();
        let mut report = self.policy.clone();
        for rule in &mut report.rules {
            for (limit, state) in rule.limits.iter().zip(rule.state.iter_mut()) {
                let count = state.hits.saturating_add(since);
                let (at_t, _) = window_at(count, unanswered, limit, self.pacing_basis, t);
                state.hits = at_t.saturating_add(1);
            }
        }
        report
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyObservationError {
    Parse(PolicyParseError),
    PolicyMismatch {
        established: String,
        observed: String,
    },
}

impl fmt::Display for PolicyObservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PolicyObservationError::Parse(error) => write!(f, "{error}"),
            PolicyObservationError::PolicyMismatch {
                established,
                observed,
            } => {
                // The names are GGG's text; the words say what happened,
                // and the journal holds the names.
                let _ = (established, observed);
                f.write_str(
                    "endpoint is established under one policy but the response reported another",
                )
            }
        }
    }
}

impl std::error::Error for PolicyObservationError {}

#[derive(Default)]
pub struct Limiter {
    /// Each count by its key: its lane's, or an account's own on a lane
    /// whose policy mixes scopes (`Limiter::counted_on`).
    /// `pub` for the daemon's tests alone, until #594 narrows it.
    pub policies: HashMap<String, PolicyState>,
    /// Endpoint key (URL path) → the lane a report put it on. Absent
    /// means `Unknown`.
    endpoints: HashMap<String, EndpointState>,
    /// C223: the endpoint keys a HEAD opened this lifetime.
    opened: HashSet<String>,
    /// C223: the bare routes sent no HEAD first: the token endpoint's and
    /// those the daemon declares (`Limiter::declare_excused`).
    excused: HashSet<String>,
    /// C219: each lane no report has reached, held until the instant
    /// [`UNREACHED_WAIT`] after its last counted send that brought none.
    unreached: HashMap<String, Instant>,
    /// Bare routes that may answer without any rate-limit header. Every
    /// other route's headerless 2xx stays a protocol failure.
    policyless_routes: HashSet<String>,
    /// The next handoff's id.
    next_send: u64,
    /// C219: every send handed off whose exchange has not ended.
    unanswered: BTreeMap<SendId, Unanswered>,
    /// C222: when the last send was handed off, on any lane.
    last_start: Option<Instant>,
}

/// C222: what [`Limiter::admit`] answers a send on a route now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// A send on a route its lane holds now is unanswered: the lane frees
    /// at a report that moves a route or at a send's end.
    Busy,
    /// The lane's count or the spacing asks this long.
    Wait(Duration),
    /// It may start now.
    Go,
}

impl Limiter {
    pub fn new() -> Self {
        Limiter::default()
    }

    /// Declare that `route` (bare, no account) may answer a 2xx with no
    /// `X-Rate-Limit-*` headers. Such an answer makes the endpoint
    /// `Policyless` instead of a protocol failure; headers, if they ever
    /// appear, are learned strictly as on any other route.
    pub fn declare_policyless(&mut self, route: &str) {
        self.policyless_routes.insert(route.to_string());
    }

    /// C223: declare that `route` (bare, no account) is sent no HEAD
    /// first: its first send in a lifetime is its own.
    pub fn declare_excused(&mut self, route: &str) {
        self.excused.insert(route.to_string());
    }

    /// C223: whether `endpoint` is excused from its opening HEAD: the
    /// token endpoint, or a route declared so.
    pub fn excused(&self, endpoint: &str) -> bool {
        let route = split_endpoint_key(endpoint).0;
        route == TOKEN_ROUTE || self.excused.contains(route)
    }

    /// C223: whether a send on `endpoint` now is its route's opening HEAD:
    /// neither excused nor opened this lifetime.
    pub fn head_due(&self, endpoint: &str) -> bool {
        !self.excused(endpoint) && !self.opened.contains(endpoint)
    }

    /// How long to wait before sending to `endpoint`, by its lane's count
    /// (C219) and the spacing since the last start (C222).
    pub fn wait_for(&self, endpoint: &str, now: Instant) -> Duration {
        let spaced = self.last_start.and_then(|last| last.checked_add(SPACING));
        self.frees_at(endpoint, now)
            .max(spaced)
            .map(|t| t.saturating_duration_since(now))
            .unwrap_or(Duration::ZERO)
    }

    /// C222: whether a send on `endpoint` may start at `now`. Busy first,
    /// since only a report or an end frees a lane and nothing says when;
    /// then the wait its count and the spacing ask.
    pub fn admit(&self, endpoint: &str, now: Instant) -> Admission {
        let lane = self.lane_of(endpoint);
        if self
            .unanswered
            .values()
            .any(|send| self.lane_of(&send.endpoint) == lane)
        {
            return Admission::Busy;
        }
        match self.wait_for(endpoint, now) {
            wait if wait.is_zero() => Admission::Go,
            wait => Admission::Wait(wait),
        }
    }

    /// The key of the lane `endpoint` is on now: its policy's state key
    /// once a report named it (same-name policies share counters across
    /// routes, N6), else the endpoint itself (C18, C222). The one
    /// derivation of a lane's name.
    pub fn lane_of<'a>(&'a self, endpoint: &'a str) -> &'a str {
        match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(key)) => key,
            _ => endpoint,
        }
    }

    /// C18: the keys of the counts a send on `endpoint` joins and waits
    /// for: its lane's, and before it its account's own where the lane's
    /// policy mixes scopes; none while no report has reached the route.
    /// The one pairing of a lane with an account.
    fn counted_on(&self, endpoint: &str) -> Vec<String> {
        let Some(EndpointState::Policy(lane)) = self.endpoints.get(endpoint) else {
            return Vec::new();
        };
        let own = split_endpoint_key(endpoint)
            .1
            .map(|account| account_key(lane, account))
            .filter(|own| self.policies.contains_key(own));
        own.into_iter().chain([lane.clone()]).collect()
    }

    /// The counts `endpoint` is paced by ([`Limiter::counted_on`]).
    fn counts_of(&self, endpoint: &str) -> impl Iterator<Item = &PolicyState> {
        let keys = self.counted_on(endpoint).into_iter();
        keys.filter_map(|key| self.policies.get(&key))
    }

    /// C18: a report's parts, each by the key of the count it replaces:
    /// for a send with an account on a policy that mixes scopes its
    /// `Account` rules and the rest, else the report whole. An account's
    /// own count whose policy names no `Account` rule any more is a part
    /// with no rule.
    fn parts_of(&self, mut report: Policy, account: Option<&str>) -> Vec<(String, Policy)> {
        let lane = policy_state_key(&report, account);
        let own = account.map(|account| account_key(&report.name, account));
        let Some(own) = own.filter(|own| *own != lane) else {
            return vec![(lane, report)];
        };
        let (rules, rest) = std::mem::take(&mut report.rules)
            .into_iter()
            .partition::<Vec<_>, _>(|rule| rule.name == "Account");
        let part = |rules| Policy {
            rules,
            ..report.clone()
        };
        let mut parts = vec![(lane, part(rest))];
        if !rules.is_empty() || self.policies.contains_key(&own) {
            parts.push((own, part(rules)));
        }
        parts
    }

    /// C222: the sends handed off whose exchange has not ended, on every
    /// lane: the status's `in_flight`.
    pub fn in_flight(&self) -> usize {
        self.unanswered.len()
    }

    /// C219: when the lane `endpoint` is on lets its next send start, or
    /// `None`, now: a policy's by the latest of its counts, else the hold
    /// of a lane no report has reached.
    fn frees_at(&self, endpoint: &str, now: Instant) -> Option<Instant> {
        match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(_)) => self
                .counts_of(endpoint)
                .filter_map(|state| next_safe_send(state, now))
                .max(),
            _ => self.unreached.get(endpoint).copied(),
        }
    }

    /// Predicted wait for a request with `ahead` same-policy requests queued
    /// before it: the wait run forward ([`Limiter::etas_for`]), each of them
    /// taken as `endpoint`'s own, which on a policy that mixes scopes
    /// over-waits by another account's. An estimate, not a promise.
    pub fn eta_for(&self, endpoint: &str, ahead: u32, now: Instant) -> Duration {
        self.simulate(endpoint, ahead as usize, now, |_| {})
    }

    /// `eta_for` for every queue position at once: element `k` is
    /// `eta_for(endpoint, k, now)`, for `k` in `0..count`. The simulation
    /// for `ahead = k` is the prefix of the one for any larger `ahead`, so
    /// one pass yields them all (the daemon's `List`).
    pub fn etas_for(&self, endpoint: &str, count: usize, now: Instant) -> Vec<Duration> {
        let mut etas = Vec::with_capacity(count);
        if let Some(last) = count.checked_sub(1) {
            self.simulate(endpoint, last, now, |eta| etas.push(eta));
        }
        etas
    }

    /// C219's wait run forward, behind `eta_for` and `etas_for`: `each` is
    /// called with the ETA at every position `0..=ahead`, in order, and
    /// the last is returned. One rule: on a copy of the lane alone, each
    /// position starts when admission's own [`Self::wait_for`] says, and
    /// its send is handed off, answered at once by the report of the count
    /// it makes ([`PolicyState::report_at`]) and ended there, through the
    /// events a real send goes through, before the next position reads
    /// the wait. Every position starts the spacing afresh (C222), report
    /// or none; a lane no report has reached adds no send to its count:
    /// nothing says what its next report counts, so every position reads
    /// its hold.
    fn simulate(
        &self,
        endpoint: &str,
        ahead: usize,
        now: Instant,
        mut each: impl FnMut(Duration),
    ) -> Duration {
        let mut lane = self.lane_alone(endpoint);
        let mut t = now;
        let mut eta = Duration::ZERO;
        for k in 0..=ahead {
            t = t.checked_add(lane.wait_for(endpoint, t)).unwrap_or(t);
            eta = t.saturating_duration_since(now);
            each(eta);
            if k == ahead {
                break;
            }
            let parts = lane.counts_of(endpoint).map(|state| state.report_at(t));
            let whole = parts.reduce(|mut whole, part| {
                whole.rules.extend(part.rules);
                whole
            });
            let Some(report) = whole else {
                lane.last_start = Some(t);
                continue;
            };
            let id = lane.hand_off(endpoint, true, t);
            let _ = lane.take(id, endpoint, Ok(report), serde_json::Value::Null, t);
            lane.end(id, t, true);
        }
        eta
    }

    /// A copy of what admission reads for `endpoint`: its route's state,
    /// the counts it is paced by, the sends unanswered and its hold, and
    /// nothing of any other lane.
    fn lane_alone(&self, endpoint: &str) -> Limiter {
        let state = self.endpoints.get(endpoint).cloned();
        let counts = self.counted_on(endpoint).into_iter();
        let counts = counts.filter_map(|key| self.policies.get_key_value(&key));
        Limiter {
            policies: counts
                .map(|(key, state)| (key.clone(), state.clone()))
                .collect(),
            endpoints: state
                .map(|state| (endpoint.to_string(), state))
                .into_iter()
                .collect(),
            opened: HashSet::new(),
            excused: HashSet::new(),
            unreached: self
                .unreached
                .get(endpoint)
                .map(|until| (endpoint.to_string(), *until))
                .into_iter()
                .collect(),
            policyless_routes: self.policyless_routes.clone(),
            next_send: self.next_send,
            unanswered: self.unanswered.clone(),
            last_start: self.last_start,
        }
    }

    /// The lane the limiter knows `endpoint` is on.
    pub fn endpoint_state(&self, endpoint: &str) -> EndpointState {
        self.endpoints
            .get(endpoint)
            .cloned()
            .unwrap_or(EndpointState::Unknown)
    }

    /// C219: the send of `endpoint` the choke point hands to the transport
    /// at `now`: its id, the next in handoff order. A counted one joins
    /// its lane's sends since, and the next start on any lane waits
    /// [`SPACING`] from `now` (C222).
    pub fn hand_off(&mut self, endpoint: &str, counted: bool, now: Instant) -> SendId {
        self.last_start = Some(now);
        self.issue(endpoint, counted)
    }

    /// The send of `endpoint` as the count holds it: its id, and its place
    /// among its lane's unanswered and its sends since, with no start the
    /// spacing reads: the spec's tables of the count hand off through it.
    /// `pub` for the daemon's tests alone, until #594 narrows it.
    pub fn issue(&mut self, endpoint: &str, counted: bool) -> SendId {
        let id = SendId(self.next_send);
        self.next_send = self.next_send.saturating_add(1);
        let lane = self.lane_of(endpoint).to_string();
        for key in self.counted_on(endpoint) {
            if counted && let Some(state) = self.policies.get_mut(&key) {
                state.since.push(Since {
                    id,
                    answered: false,
                });
            }
        }
        self.unanswered.insert(
            id,
            Unanswered {
                endpoint: endpoint.to_string(),
                lane,
                counted,
                reported: false,
            },
        );
        id
    }

    /// The headers of the send `id` on `endpoint` came at `now`. A usable
    /// report is taken (C219); an unusable one is the error the send's
    /// journal line names, and the send stays counted until its end (C220).
    pub fn heard(
        &mut self,
        id: SendId,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        self.take(id, endpoint, observation, raw, now)
    }

    /// C219: the report the send `id`'s headers carry. A declared
    /// policyless route answering with no rate-limit header at all is what
    /// it was declared to be (C32). A usable report moves the route to its
    /// policy's lane, and each of its parts ([`Limiter::parts_of`]) replaces
    /// its count unless that count is a newer request's; a report naming another policy than the route's
    /// is taken there too, and still named as the mismatch it is (#474).
    fn take(
        &mut self,
        id: SendId,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        let established = match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(name)) => Some(name.clone()),
            _ => None,
        };
        let policy = match observation {
            Ok(policy) => policy,
            // A declared-policyless route answering with no rate-limit
            // header at all (not a partial or malformed set) is what it
            // was declared to be. An established policy vanishing from a
            // route is still a protocol failure.
            Err(PolicyParseError::MissingHeader { ref name })
                if name == "x-rate-limit-policy"
                    && established.is_none()
                    && raw.as_object().is_some_and(|m| m.is_empty())
                    && self
                        .policyless_routes
                        .contains(split_endpoint_key(endpoint).0) =>
            {
                self.endpoints
                    .insert(endpoint.to_string(), EndpointState::Policyless);
                return Ok(());
            }
            Err(error) => return Err(PolicyObservationError::Parse(error)),
        };
        let mismatch = established
            .as_deref()
            .map(policy_name_of)
            .filter(|name| *name != policy.name)
            .map(|established| PolicyObservationError::PolicyMismatch {
                established: established.to_string(),
                observed: policy.name.clone(),
            });
        let account = split_endpoint_key(endpoint).1;
        let lane = policy_state_key(&policy, account);
        self.endpoints
            .insert(endpoint.to_string(), EndpointState::Policy(lane));
        if let Some(send) = self.unanswered.get_mut(&id) {
            send.reported = true;
        }
        for (key, policy) in self.parts_of(policy, account) {
            match self.policies.entry(key) {
                std::collections::hash_map::Entry::Vacant(lane) => {
                    lane.insert(PolicyState {
                        policy,
                        report: id,
                        headers_at: now,
                        pacing_basis: now,
                        since: Vec::new(),
                        raw: raw.clone(),
                    });
                }
                std::collections::hash_map::Entry::Occupied(lane) => {
                    let state = lane.into_mut();
                    if id > state.report {
                        state.policy = policy;
                        state.report = id;
                        state.headers_at = now;
                        state.pacing_basis = now;
                        state.raw = raw.clone();
                        state.since.retain(|s| s.id > id);
                    }
                }
            }
        }
        // A part with no rule paces nothing.
        self.policies
            .retain(|_, state| !state.policy.rules.is_empty());
        mismatch.map_or(Ok(()), Err)
    }

    /// C219: the send `id`'s exchange ended at `now`: its body complete or
    /// cut, its answer never come, or its send dropped. A counted send
    /// still among a count's sends since brought no usable report there
    /// (one that did is no longer among them): it is answered, and moves
    /// the pacing basis to now. One on a lane no report has reached that
    /// brought none holds that lane [`UNREACHED_WAIT`], a declared
    /// policyless route aside.
    ///
    /// C223: a HEAD's end opens its route where `opens`, which is false
    /// only for an answer that was a block or a 401: the end that frees
    /// its lane is the one that opens it, so the next send on the route
    /// meets it opened.
    pub fn end(&mut self, id: SendId, now: Instant, opens: bool) {
        let Some(send) = self.unanswered.remove(&id) else {
            return;
        };
        if !send.counted {
            if opens {
                self.opened.insert(send.endpoint);
            }
            return;
        }
        // By its id, never by its route: a report may have moved that since.
        for state in self.policies.values_mut() {
            if let Some(since) = state.since.iter_mut().find(|s| s.id == id) {
                since.answered = true;
                state.pacing_basis = state.pacing_basis.max(now);
            }
        }
        if !self.policies.contains_key(&send.lane)
            && !send.reported
            && !self
                .policyless_routes
                .contains(split_endpoint_key(&send.endpoint).0)
        {
            let until = now.checked_add(UNREACHED_WAIT).unwrap_or(now);
            let held = self.unreached.entry(send.lane).or_insert(until);
            *held = (*held).max(until);
        }
    }

    /// A row for each count, by its key, with the endpoints paced by it: a
    /// lane whose policy mixes scopes has one for each part.
    pub fn statuses(&self, now: Instant) -> Vec<PolicyStatus> {
        let mut out: Vec<PolicyStatus> = self
            .policies
            .iter()
            .map(|(name, s)| PolicyStatus {
                policy: name.clone(),
                endpoints: {
                    let mut e: Vec<String> = self
                        .endpoints
                        .keys()
                        .filter(|endpoint| self.counted_on(endpoint).contains(name))
                        .cloned()
                        .collect();
                    e.sort();
                    e
                },
                rules: rule_statuses(s),
                next_safe_in_seconds: next_safe_send(s, now)
                    .map(|t| t.saturating_duration_since(now).as_secs_f64())
                    .unwrap_or(0.0),
                last_observed_seconds_ago: now
                    .saturating_duration_since(s.headers_at)
                    .as_secs_f64(),
                sends_since: s.counts().0 as usize,
                headers: s.raw.clone(),
            })
            .collect();
        out.sort_by(|a, b| a.policy.cmp(&b.policy));
        out
    }

    /// C219: whether a lane holds a wait not yet over or a send is
    /// unanswered; the spacing (C222) holds nothing up. The daemon declines to idle-exit while this is true.
    pub fn is_live(&self, now: Instant) -> bool {
        !self.unanswered.is_empty()
            || self.unreached.values().any(|until| *until > now)
            || self
                .policies
                .values()
                .any(|s| next_safe_send(s, now).is_some())
    }

    /// Everything a quote needs about one endpoint, computed in a single
    /// call so the rules, the observation age, and the ETA describe the
    /// same instant — separate reads could straddle a landing response.
    pub fn project(&self, endpoint: &str, ahead: u32, now: Instant) -> ScopeProjection {
        let state = self.endpoint_state(endpoint);
        let (rules, observed_seconds_ago, eta) = match &state {
            EndpointState::Policy(_) => {
                let age = |ps: &PolicyState| now.saturating_duration_since(ps.headers_at);
                let oldest = self.counts_of(endpoint).map(age).max();
                (
                    self.counts_of(endpoint).flat_map(rule_statuses).collect(),
                    Some(oldest.unwrap_or_default().as_secs()),
                    Some(self.eta_for(endpoint, ahead, now)),
                )
            }
            EndpointState::Policyless => {
                (Vec::new(), None, Some(self.eta_for(endpoint, ahead, now)))
            }
            EndpointState::Unknown => (Vec::new(), None, None),
        };
        ScopeProjection {
            state,
            rules,
            observed_seconds_ago,
            eta,
        }
    }

    /// C216: the lane `endpoint` is on now, as the ladder reads it: the
    /// key its run is counted under (the policy's state key once known,
    /// as [`Limiter::admit`] reads it, else the route itself), and
    /// the endpoint keys the policy maps then, else the route alone.
    pub fn lane(&self, endpoint: &str) -> Lane {
        let key = self.lane_of(endpoint);
        let mut routes: Vec<String> = match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(_)) => self
                .endpoints
                .iter()
                .filter(|(_, state)| matches!(state, EndpointState::Policy(p) if p == key))
                .map(|(route, _)| route.clone())
                .collect(),
            _ => vec![endpoint.to_string()],
        };
        routes.sort();
        Lane {
            key: key.to_string(),
            routes,
        }
    }

    /// Endpoints that have answered without any policy header.
    pub fn policyless_endpoints(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .endpoints
            .iter()
            .filter(|(_, st)| **st == EndpointState::Policyless)
            .map(|(k, _)| k.clone())
            .collect();
        v.sort();
        v
    }
}

/// The spec's shorthands: each a send's three events at one instant, as
/// the count holds them; none is a start the spacing reads (C222), so a
/// table's waits are the count's alone.
impl Limiter {
    /// A send on `endpoint` handed off and answered at once at `now`, its
    /// headers `observation`.
    /// `pub` for the daemon's tests alone, until #594 narrows it.
    pub fn observe(
        &mut self,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        counted: bool,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        let id = self.issue(endpoint, counted);
        let taken = self.heard(id, endpoint, observation, raw, now);
        self.end(id, now, true);
        taken
    }
}

/// The lane a send was on when it was answered, read from the limiter
/// then: the key its run is counted under (`Limiter::lane_of`) and the
/// endpoint keys on it, which a closure the answer makes is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lane {
    pub key: String,
    pub routes: Vec<String>,
}

impl Lane {
    /// A route no report has put on a shared lane: a lane of its own.
    /// `pub` for the daemon's tests alone, until #594 narrows it.
    pub fn alone(route: &str) -> Lane {
        Lane {
            key: route.to_string(),
            routes: vec![route.to_string()],
        }
    }
}

/// A count of sends as a window's count, saturating.
fn count_of(sends: usize) -> u32 {
    u32::try_from(sends).unwrap_or(u32::MAX)
}

/// C219, one window at `at`: `count` is its report's hits plus its sends
/// on top, `unanswered` those of them not yet answered. Until one period
/// and [`REPORT_MARGIN`] after `report_at` the window counts `count`, and
/// from then only `unanswered`. Full by `count`, it frees at that instant;
/// full by the unanswered alone, it asks again in a second
/// ([`ASK_AGAIN`], a choice: only their answers free it,
/// and nothing says when they come). Returns the window's count at `at`,
/// as admission and the forward simulation read it, and when it frees if
/// that is past `at`.
fn window_at(
    count: u32,
    unanswered: u32,
    limit: &Window,
    report_at: Instant,
    at: Instant,
) -> (u32, Option<Instant>) {
    // Within the parser's bounds no sum here leaves the clock's range.
    let expires = report_at
        .checked_add(Duration::from_secs(limit.period_secs))
        .and_then(|t| t.checked_add(REPORT_MARGIN));
    let Some(expires) = expires.filter(|expires| at < *expires) else {
        return if unanswered < limit.max_hits {
            (unanswered, None)
        } else {
            (unanswered, at.checked_add(ASK_AGAIN))
        };
    };
    if count < limit.max_hits {
        (count, None)
    } else {
        (count, Some(expires))
    }
}

/// The earliest instant this count lets the next send start, or `None`
/// if it may start at `now`: the latest of its windows' ([`window_at`]).
/// Invariant 2: a window's count is the report's, up or down, plus the
/// sends since; a reported restriction is no deadline here: it is the
/// closure its answer makes (C216, the ladder).
fn next_safe_send(s: &PolicyState, now: Instant) -> Option<Instant> {
    let (since, unanswered) = s.counts();
    let mut next: Option<Instant> = None;
    for rule in &s.policy.rules {
        for (i, limit) in rule.limits.iter().enumerate() {
            let Some(st) = rule.state.get(i) else {
                continue;
            };
            let count = st.hits.saturating_add(since);
            if let (_, Some(frees)) = window_at(count, unanswered, limit, s.pacing_basis, now) {
                next = Some(next.map_or(frees, |n| n.max(frees)));
            }
        }
    }
    next
}

// ---- dashboard views ------------------------------------------------------

/// One endpoint's quote-relevant state, from `Limiter::project`: rules,
/// observation age, and ETA taken together, describing one instant.
#[derive(Debug, Clone)]
pub struct ScopeProjection {
    pub state: EndpointState,
    /// The governing policy's windows as last reported; empty unless
    /// `state` is `Policy`.
    pub rules: Vec<RuleStatus>,
    /// Seconds since the report `rules` are of came, the oldest where
    /// they are of two (C18), older than any "as of now" the caller stamps.
    pub observed_seconds_ago: Option<u64>,
    /// Forward-simulated wait for a request with `ahead` others before
    /// it; `None` unless `state` is `Policy` (a `Policyless` route is the
    /// caller's call — the limiter has nothing to say about it).
    pub eta: Option<Duration>,
}

/// A policy's rules and window states as `RuleStatus` rows — the one
/// renderer, shared by the dashboard's `statuses` and a quote's scopes.
fn rule_statuses(ps: &PolicyState) -> Vec<RuleStatus> {
    ps.policy
        .rules
        .iter()
        .map(|r| RuleStatus {
            name: r.name.clone(),
            windows: r
                .limits
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let st = r.state.get(i);
                    WindowStatus {
                        hits: st.map(|s| s.hits).unwrap_or(0),
                        max_hits: w.max_hits,
                        period_secs: w.period_secs,
                        restriction_secs: w.restriction_secs,
                        restricted_secs: st.map(|s| s.restricted_secs).unwrap_or(0),
                    }
                })
                .collect(),
        })
        .collect()
}
