//! The limiter: what it knows of each endpoint and policy, each lane's
//! count, and the arithmetic that turns a lane's last report and its sends
//! since into a wait.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C18** (state keyed by policy name, from headers): a lane is the key
//!   a policy's state is kept under ([`policy_state_key`]), per account
//!   where every rule of the policy is `Account`'s; a route sends on a
//!   lane of its own, its endpoint key, until a report names its policy.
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
//!
//! - **C222** (a send's start): a lane is busy while a send on a route
//!   that is on it now is unanswered, a HEAD's too ([`Limiter::admit`]),
//!   so a report that moves a route moves its unanswered send with it;
//!   and no send starts within [`SPACING`] of the last one handed off,
//!   on any lane, which [`Limiter::wait_for`] reads, so the dispatcher's
//!   hint and every estimate see it as admission does.
//!
//! The limiter paces by the count and the spacing alone. What a 429 or a reported
//! restriction asks is a closure's, the ladder's (`ladder.rs`, C216): no
//! hold here waits on a `Retry-After` or a `restricted` time.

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
/// The OAuth token endpoint's route: never probed, accountless (N33).
pub const TOKEN_ROUTE: &str = "oauth-token";

// ---- the limiter ----------------------------------------------------------

/// How long an endpoint whose probe came back degraded (N20) stays closed
/// before another probe is tried. Login clears it early.
pub const PROBE_COOLDOWN: Duration = Duration::from_secs(60);

/// What the limiter knows about one endpoint (URL path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EndpointState {
    /// Never heard from: needs a probe before the first real send.
    Unknown,
    /// Governed by the named policy.
    Policy(String),
    /// Answered 2xx with no rate-limit headers at all, on a route declared
    /// policyless (`Limiter::declare_policyless`; per-route knowledge, as
    /// `GET /profile` is, N38). Paced by nothing but its lane and the
    /// spacing (C222).
    /// Strict observation never creates it for any other route.
    Policyless,
    /// The probe failed or came back without a policy (N20); closed until
    /// `until`, then probed again. C165: `kind` is the failure a job that
    /// meets the closure takes: the one the daemon named for it, or
    /// upstream for a closure no probe of the daemon's classified.
    Degraded {
        until: Instant,
        reason: String,
        kind: FailureKind,
    },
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

/// The key a policy's state lives under: per account when every rule of
/// the policy is `Account`-scoped and the send was for an account; the
/// bare policy name otherwise (`Ip` rules, or a policy mixing scopes —
/// shared state over-waits at worst, never floods).
pub(crate) fn policy_state_key(policy: &Policy, account: Option<&str>) -> String {
    let all_account = !policy.rules.is_empty() && policy.rules.iter().all(|r| r.name == "Account");
    match account {
        Some(account) if all_account => format!("{}@{account}", policy.name),
        _ => policy.name.clone(),
    }
}

/// The policy name in a state key (`stash-request-limit@<account id>` →
/// `stash-request-limit`).
pub(crate) fn policy_name_of(state_key: &str) -> &str {
    split_endpoint_key(state_key).0
}

/// C219: a send, by the order the choke point handed it to the transport:
/// a later handoff has a greater id. A send refused before its start
/// (a stale bearer, C87) has none, and is no send.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct SendId(u64);

/// A send handed to the transport whose exchange has not ended.
#[derive(Clone)]
struct Unanswered {
    endpoint: String,
    /// The lane it started on: its policy's state key, or the endpoint
    /// itself while no report has reached the route.
    lane: String,
    /// A GET or a POST; a HEAD is not counted (N24).
    counted: bool,
    /// Its headers carried a usable report, whichever lane took it.
    reported: bool,
}

/// A probe's two instants: when its headers came, which dates a usable
/// report (C219), and when its exchange ended, its drain included, which
/// dates a failure's cooldown.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProbeAt {
    pub(crate) heard: Instant,
    pub(crate) ended: Instant,
}

/// One of a lane's sends since its report.
#[derive(Clone, Copy, Debug)]
pub(super) struct Since {
    id: SendId,
    answered: bool,
}

/// What the limiter remembers about one lane: its last report and the
/// sends since (C219).
#[derive(Clone)]
pub(super) struct PolicyState {
    /// The report: the policy and each window's count as GGG gave them.
    pub(super) policy: Policy,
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
    pub(super) since: Vec<Since>,
    /// The raw headers, for the dashboard.
    pub(super) raw: serde_json::Value,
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
    pub(super) policies: HashMap<String, PolicyState>,
    /// Endpoint key (URL path) → what we know, learned from probes and
    /// responses. Absent means `Unknown`.
    endpoints: HashMap<String, EndpointState>,
    /// Every landed 429, including setup failures and stopped/malformed
    /// responses. Bookkeeping happens before caller classification.
    violations: u64,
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
pub(crate) enum Admission {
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
    pub(crate) fn admit(&self, endpoint: &str, now: Instant) -> Admission {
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
    /// once a report named it, else the endpoint itself (C18, C222).
    fn lane_of<'a>(&'a self, endpoint: &'a str) -> &'a str {
        match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(key)) => key,
            _ => endpoint,
        }
    }

    /// C222: the sends handed off whose exchange has not ended, on every
    /// lane: the status's `in_flight`.
    pub(crate) fn in_flight(&self) -> usize {
        self.unanswered.len()
    }

    /// C219: when the lane `endpoint` is on lets its next send start, or
    /// `None`, now: a policy's by its count, else the hold of a lane no
    /// report has reached.
    fn frees_at(&self, endpoint: &str, now: Instant) -> Option<Instant> {
        match self.endpoints.get(endpoint) {
            Some(EndpointState::Policy(key)) => self
                .policies
                .get(key)
                .and_then(|state| next_safe_send(state, now)),
            _ => self.unreached.get(endpoint).copied(),
        }
    }

    /// Predicted wait for a request with `ahead` same-policy requests queued
    /// before it: the wait run forward ([`Limiter::etas_for`]). An
    /// estimate, not a promise.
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
            let Some(report) = lane.policy_for(endpoint).map(|state| state.report_at(t)) else {
                lane.last_start = Some(t);
                continue;
            };
            let id = lane.hand_off(endpoint, true, t);
            let _ = lane.take(id, endpoint, Ok(report), serde_json::Value::Null, t);
            lane.end(id, t);
        }
        eta
    }

    /// A copy of what admission reads for `endpoint`: its route's state,
    /// its lane, the sends unanswered and its hold, and nothing of any
    /// other lane.
    fn lane_alone(&self, endpoint: &str) -> Limiter {
        let state = self.endpoints.get(endpoint).cloned();
        let lane = match &state {
            Some(EndpointState::Policy(key)) => self
                .policies
                .get(key)
                .map(|lane| (key.clone(), lane.clone())),
            _ => None,
        };
        Limiter {
            policies: lane.into_iter().collect(),
            endpoints: state
                .map(|state| (endpoint.to_string(), state))
                .into_iter()
                .collect(),
            violations: 0,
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

    /// What the limiter knows about `endpoint` right now; an expired
    /// cooldown reads as `Unknown` (time to probe again).
    pub fn endpoint_state(&self, endpoint: &str, now: Instant) -> EndpointState {
        match self.endpoints.get(endpoint) {
            None => EndpointState::Unknown,
            Some(EndpointState::Degraded { until, .. }) if *until <= now => EndpointState::Unknown,
            Some(state) => state.clone(),
        }
    }

    /// C219: the send of `endpoint` the choke point hands to the transport
    /// at `now`: its id, the next in handoff order. A counted one joins
    /// its lane's sends since, and the next start on any lane waits
    /// [`SPACING`] from `now` (C222).
    pub(crate) fn hand_off(&mut self, endpoint: &str, counted: bool, now: Instant) -> SendId {
        self.last_start = Some(now);
        self.issue(endpoint, counted)
    }

    /// The send of `endpoint` as the count holds it: its id, and its place
    /// among its lane's unanswered and its sends since, with no start the
    /// spacing reads: the spec's tables of the count hand off through it.
    pub(super) fn issue(&mut self, endpoint: &str, counted: bool) -> SendId {
        let id = SendId(self.next_send);
        self.next_send = self.next_send.saturating_add(1);
        let lane = self.lane_of(endpoint).to_string();
        if counted && let Some(state) = self.policies.get_mut(&lane) {
            state.since.push(Since {
                id,
                answered: false,
            });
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

    /// The headers of the send `id` on `endpoint` came at `now`. A landed
    /// 429 is a violation, counted before anything else. A usable report
    /// is taken (C219); an unusable one is the error the send's journal
    /// line names, and the send stays counted until its end (C220).
    pub(crate) fn heard(
        &mut self,
        id: SendId,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        status: u16,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        if status == 429 {
            self.violations = self.violations.saturating_add(1);
        }
        self.take(id, endpoint, observation, raw, now)
    }

    /// C219: the report the send `id`'s headers carry. A declared
    /// policyless route answering with no rate-limit header at all is what
    /// it was declared to be (C32). A usable report moves the route to its
    /// policy's lane, and replaces that lane's count unless the lane holds
    /// a newer request's; a report naming another policy than the route's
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
        let key = policy_state_key(&policy, split_endpoint_key(endpoint).1);
        self.endpoints
            .insert(endpoint.to_string(), EndpointState::Policy(key.clone()));
        if let Some(send) = self.unanswered.get_mut(&id) {
            send.reported = true;
        }
        match self.policies.entry(key) {
            std::collections::hash_map::Entry::Vacant(lane) => {
                lane.insert(PolicyState {
                    policy,
                    report: id,
                    headers_at: now,
                    pacing_basis: now,
                    since: Vec::new(),
                    raw,
                });
            }
            std::collections::hash_map::Entry::Occupied(lane) => {
                let state = lane.into_mut();
                if id > state.report {
                    state.policy = policy;
                    state.report = id;
                    state.headers_at = now;
                    state.pacing_basis = now;
                    state.raw = raw;
                    state.since.retain(|s| s.id > id);
                }
            }
        }
        mismatch.map_or(Ok(()), Err)
    }

    /// C219: the send `id`'s exchange ended at `now`: its body complete or
    /// cut, its answer never come, or its send dropped. A counted send
    /// still among its lane's sends since brought no usable report there
    /// (one that did is no longer among them): it is answered, and moves
    /// the pacing basis to now. One on a lane no report has reached that
    /// brought none holds that lane [`UNREACHED_WAIT`], a declared
    /// policyless route aside.
    pub(crate) fn end(&mut self, id: SendId, now: Instant) {
        let Some(send) = self.unanswered.remove(&id) else {
            return;
        };
        if !send.counted {
            return;
        }
        match self.policies.get_mut(&send.lane) {
            Some(state) => {
                if let Some(since) = state.since.iter_mut().find(|s| s.id == id) {
                    since.answered = true;
                    state.pacing_basis = state.pacing_basis.max(now);
                }
            }
            None if !send.reported
                && !self
                    .policyless_routes
                    .contains(split_endpoint_key(&send.endpoint).0) =>
            {
                let until = now.checked_add(UNREACHED_WAIT).unwrap_or(now);
                let held = self.unreached.entry(send.lane).or_insert(until);
                *held = (*held).max(until);
            }
            None => {}
        }
    }

    /// Record a probe's outcome: a Full policy teaches the policy without
    /// counting a hit (N24), its report dated `heard`, when its headers
    /// came (C219); every partial/malformed set and transport/HTTP failure
    /// closes the endpoint for `PROBE_COOLDOWN` (N20/D8) from `ended`, when
    /// its exchange ended.
    pub(crate) fn observe_probe(
        &mut self,
        id: SendId,
        endpoint: &str,
        outcome: Result<Policy, String>,
        raw: serde_json::Value,
        at: ProbeAt,
    ) {
        let ProbeAt { heard, ended } = at;
        let reason = match outcome {
            Ok(policy) => match self.take(id, endpoint, Ok(policy), raw, heard) {
                Ok(()) => return,
                Err(error) => format!("probe observation failed: {error}"),
            },
            Err(e) => format!("probe failed: {e}"),
        };
        self.degrade_for(endpoint, reason, PROBE_COOLDOWN, ended);
    }

    /// Close `endpoint` as a probe that failed for `reason` would, with no
    /// probe sent.
    pub(super) fn fail_probe(&mut self, endpoint: &str, reason: &str, now: Instant) {
        self.degrade_for(
            endpoint,
            format!("probe failed: {reason}"),
            PROBE_COOLDOWN,
            now,
        );
    }

    /// C165: the closure `endpoint` is under fails the jobs that meet it
    /// as `kind`. Nothing where the endpoint is not closed.
    pub fn name_closure(&mut self, endpoint: &str, kind: FailureKind) {
        if let Some(EndpointState::Degraded { kind: named, .. }) = self.endpoints.get_mut(endpoint)
        {
            *named = kind;
        }
    }

    /// Frozen D4 behavior for a setup probe that lands as 429. Only a Full
    /// policy plus acceptable Retry-After establishes the endpoint; any
    /// other 429 is a setup failure that degrades it. The HEAD itself
    /// consumes no job retry, but it is a counted violation. What its
    /// `Retry-After` asks is the closure its answer makes (C216, the
    /// ladder), on the probe's route and every route of its lane; a login
    /// that clears the degrade leaves the closure.
    pub(crate) fn observe_probe_429(
        &mut self,
        id: SendId,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        retry_after: &RetryAfter,
        raw: serde_json::Value,
        at: ProbeAt,
    ) -> Result<(), String> {
        let ProbeAt { heard, ended } = at;
        self.violations = self.violations.saturating_add(1);
        match (observation, retry_after) {
            (Ok(policy), RetryAfter::Acceptable { .. }) => self
                .take(id, endpoint, Ok(policy), raw, heard)
                .map_err(|error| error.to_string()),
            (Ok(_), retry_after) => {
                let reason = format!("HEAD returned 429 with {retry_after}");
                self.degrade_for(endpoint, reason.clone(), PROBE_COOLDOWN, ended);
                Err(reason)
            }
            (Err(policy_error), retry_after) => {
                let cooldown = retry_after
                    .seconds()
                    .map(Duration::from_secs)
                    .unwrap_or(Duration::ZERO)
                    .max(PROBE_COOLDOWN);
                let reason = format!(
                    "HEAD returned 429 with non-Full policy headers ({policy_error}) and {retry_after}"
                );
                self.degrade_for(endpoint, reason.clone(), cooldown, ended);
                Err(reason)
            }
        }
    }

    fn degrade_for(&mut self, endpoint: &str, reason: String, cooldown: Duration, now: Instant) {
        self.endpoints.insert(
            endpoint.to_string(),
            EndpointState::Degraded {
                until: now.checked_add(cooldown).unwrap_or(now),
                reason,
                kind: FailureKind::Upstream,
            },
        );
    }

    /// Forget every degraded endpoint (login changed what a probe would
    /// see, so don't make the user sit out the cooldown).
    pub fn forget_degraded(&mut self) {
        self.endpoints
            .retain(|_, st| !matches!(st, EndpointState::Degraded { .. }));
    }

    pub fn violation_count(&self) -> u64 {
        self.violations
    }

    fn policy_for(&self, endpoint: &str) -> Option<&PolicyState> {
        match self.endpoints.get(endpoint)? {
            EndpointState::Policy(name) => self.policies.get(name),
            _ => None,
        }
    }

    pub fn statuses(&self, now: Instant) -> Vec<PolicyStatus> {
        let mut out: Vec<PolicyStatus> = self
            .policies
            .iter()
            .map(|(name, s)| PolicyStatus {
                policy: name.clone(),
                endpoints: {
                    let mut e: Vec<String> = self
                        .endpoints
                        .iter()
                        .filter(|(_, st)| matches!(st, EndpointState::Policy(p) if p == name))
                        .map(|(k, _)| k.clone())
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
                // The sends since the report: the wire's field
                // keeps its old name until the plan schema steps (#528).
                history_len: s.counts().0 as usize,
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
        let state = self.endpoint_state(endpoint, now);
        let (rules, observed_seconds_ago, eta) = match &state {
            EndpointState::Policy(name) => {
                let (rules, observed) = self
                    .policies
                    .get(name)
                    .map(|ps| {
                        (
                            rule_statuses(ps),
                            now.saturating_duration_since(ps.headers_at).as_secs(),
                        )
                    })
                    .unwrap_or_default();
                (
                    rules,
                    Some(observed),
                    Some(self.eta_for(endpoint, ahead, now)),
                )
            }
            EndpointState::Policyless => {
                (Vec::new(), None, Some(self.eta_for(endpoint, ahead, now)))
            }
            _ => (Vec::new(), None, None),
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
    pub(crate) fn lane(&self, endpoint: &str, now: Instant) -> crate::ladder::Lane {
        let EndpointState::Policy(name) = self.endpoint_state(endpoint, now) else {
            return crate::ladder::Lane {
                key: endpoint.to_string(),
                routes: vec![endpoint.to_string()],
            };
        };
        let mut routes: Vec<String> = self
            .endpoints
            .iter()
            .filter(|(_, state)| matches!(state, EndpointState::Policy(p) if *p == name))
            .map(|(key, _)| key.clone())
            .collect();
        routes.sort();
        crate::ladder::Lane { key: name, routes }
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

    pub fn degraded_endpoints(&self, now: Instant) -> Vec<DegradedEndpoint> {
        let mut v: Vec<DegradedEndpoint> = self
            .endpoints
            .iter()
            .filter_map(|(k, st)| match st {
                EndpointState::Degraded { until, reason, .. } if *until > now => {
                    Some(DegradedEndpoint {
                        endpoint: k.clone(),
                        seconds_left: until.saturating_duration_since(now).as_secs_f64(),
                        reason: reason.clone(),
                    })
                }
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| a.endpoint.cmp(&b.endpoint));
        v
    }
}

/// The spec's shorthands: each a send's three events at one instant, as
/// the count holds them; none is a start the spacing reads (C222), so a
/// table's waits are the count's alone.
#[cfg(test)]
impl Limiter {
    /// A send on `endpoint` handed off and answered at once at `now`, its
    /// headers `observation`, its status a 200.
    pub(crate) fn observe(
        &mut self,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        counted: bool,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        self.landed(endpoint, observation, raw, counted, 200, now)
    }

    /// [`Self::observe`] with the status that landed.
    pub(crate) fn landed(
        &mut self,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        counted: bool,
        status: u16,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        let id = self.issue(endpoint, counted);
        let taken = self.heard(id, endpoint, observation, raw, status, now);
        self.end(id, now);
        taken
    }

    /// A HEAD on `endpoint` handed off and answered at once at `now`.
    pub(crate) fn probe(
        &mut self,
        endpoint: &str,
        outcome: Result<Policy, String>,
        raw: serde_json::Value,
        now: Instant,
    ) {
        let id = self.issue(endpoint, false);
        self.observe_probe(
            id,
            endpoint,
            outcome,
            raw,
            ProbeAt {
                heard: now,
                ended: now,
            },
        );
        self.end(id, now);
    }

    /// A HEAD on `endpoint` answered 429 at once at `now`.
    pub(crate) fn probe_429(
        &mut self,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        retry_after: &RetryAfter,
        raw: serde_json::Value,
        now: Instant,
    ) -> Result<(), String> {
        let id = self.issue(endpoint, false);
        let setup = self.observe_probe_429(
            id,
            endpoint,
            observation,
            retry_after,
            raw,
            ProbeAt {
                heard: now,
                ended: now,
            },
        );
        self.end(id, now);
        setup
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
/// ([`crate::ladder::ASK_AGAIN`], a choice: only their answers free it,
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
            (unanswered, at.checked_add(crate::ladder::ASK_AGAIN))
        };
    };
    if count < limit.max_hits {
        (count, None)
    } else {
        (count, Some(expires))
    }
}

/// The earliest instant the next send on this lane may start, or `None`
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
    /// Seconds since the policy's report came, the basis of `rules`,
    /// older than any "as of now" the caller stamps.
    pub observed_seconds_ago: Option<u64>,
    /// Forward-simulated wait for a request with `ahead` others before
    /// it; `None` unless `state` is `Policy` (a `Policyless` route is the
    /// caller's call — the limiter has nothing to say about it).
    pub eta: Option<Duration>,
}

/// A policy's rules and window states as `RuleStatus` rows — the one
/// renderer, shared by the dashboard's `statuses` and a quote's scopes.
/// No window is padded (C219): `bucket_secs` reads 0 until the plan
/// schema steps (#528).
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
                        bucket_secs: 0,
                    }
                })
                .collect(),
        })
        .collect()
}
