//! The limiter: what it knows of each endpoint and policy, each lane's
//! count, and the arithmetic that turns a lane's last report and its sends
//! since into a wait.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C18** (state keyed by policy name, from headers): a lane is the key
//!   its policy's sends share ([`Limiter::lane_of`]); a route sends on a
//!   lane of its own, its endpoint key, until a report names its policy. A
//!   lane whose policy mixes scopes holds a count for each account's
//!   `Account` rules and one for the rest, as GGG counts them (N37), and
//!   C219 holds of each.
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
//! - **C219** (a lane's count): the choke point tells the limiter two
//!   events of each send, under its lock: its handoff to the transport
//!   ([`Limiter::hand_off`]) and its exchange's end, with the report its
//!   headers made ([`Limiter::end`]). One request is out at a time, so a
//!   count is its last report plus a number: the counted sends since,
//!   none of whose answers brought a report. A report replaces the count,
//!   up or down, whatever its shape (N9).
//! - **C223** (a route's opening): a route is opened by the end of a HEAD
//!   on it ([`Limiter::end`]), and [`Limiter::head_due`] reads it. Opening
//!   is apart from a route's lane: a route opened unlearned is on its own
//!   lane until a report names its policy, and a route learned by a HEAD a
//!   401 answered stays unopened.
//! - **C222** (a send's start): nothing starts while a send is out, a
//!   HEAD's too ([`Limiter::admit`]), nor within [`SPACING`] of the last
//!   one handed off.
//!
//! The limiter paces by the count and the spacing alone. What a 429 or a
//! reported restriction asks is a closure's, the ladder's (the daemon's
//! `ladder.rs`, C216): no hold here waits on a `Retry-After` or a
//! `restricted` time.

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
/// How long before asking again where nothing tells: a trial whose write
/// failed (C226).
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyObservationError {
    Parse(PolicyParseError),
    PolicyMismatch,
}

impl fmt::Display for PolicyObservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PolicyObservationError::Parse(error) => write!(f, "{error}"),
            // The names are GGG's text, which the journal holds.
            PolicyObservationError::PolicyMismatch => f.write_str(
                "endpoint is established under one policy but the response reported another",
            ),
        }
    }
}

impl std::error::Error for PolicyObservationError {}

/// C219: what is counted under one key: a lane's rules, an account's own
/// `Account` rules on a lane whose policy mixes scopes, or, with no
/// policy, an endpoint no report has reached.
#[derive(Clone, Debug)]
struct Count {
    policy: Option<Policy>,
    /// The report's rate headers as they came.
    raw: serde_json::Value,
    /// When the report came; for a count with none, its first send.
    reported: Instant,
    /// What the windows are dated from: the report, or the end of a later
    /// send that brought none.
    basis: Instant,
    /// The counted sends since the report.
    since: u32,
}

impl Count {
    fn windows(&self) -> impl Iterator<Item = (&Window, &WindowState)> {
        let rules = self.policy.iter().flat_map(|policy| &policy.rules);
        rules.flat_map(|rule| rule.limits.iter().zip(&rule.state))
    }

    /// When this count lets a send start: past the last of its full
    /// windows, or the minute of a count no report has reached. `None`:
    /// nothing is full.
    fn frees_at(&self) -> Option<Instant> {
        if self.policy.is_none() {
            let held = (self.since > 0).then(|| self.basis.checked_add(UNREACHED_WAIT));
            return held.flatten();
        }
        let full = |(limit, state): &(&Window, &WindowState)| {
            state.hits.saturating_add(self.since) >= limit.max_hits
        };
        let frees = |(limit, _): (&Window, &WindowState)| {
            let period = Duration::from_secs(limit.period_secs);
            self.basis.checked_add(period)?.checked_add(REPORT_MARGIN)
        };
        self.windows().filter(full).filter_map(frees).max()
    }

    /// A counted send started at `t` and answered at once, for an
    /// estimate: each window as the server would report it then.
    fn sent_at(&mut self, t: Instant) {
        let since = std::mem::take(&mut self.since);
        let basis = std::mem::replace(&mut self.basis, t);
        for rule in self.policy.iter_mut().flat_map(|policy| &mut policy.rules) {
            for (limit, state) in rule.limits.iter().zip(&mut rule.state) {
                let period = Duration::from_secs(limit.period_secs) + REPORT_MARGIN;
                let over = basis.checked_add(period).is_some_and(|ends| ends <= t);
                state.hits = match over {
                    true => 1,
                    false => state.hits.saturating_add(since).saturating_add(1),
                };
            }
        }
    }
}

/// The send that is out: its endpoint, and whether the server counts it.
struct Out {
    endpoint: String,
    counted: bool,
}

#[derive(Default)]
pub struct Limiter {
    counts: HashMap<String, Count>,
    /// The counts each endpoint's last report put it on, its lane's last.
    /// Absent: no report has named its policy, and it counts under itself.
    on: HashMap<String, Vec<String>>,
    /// C223: the endpoint keys a HEAD opened this lifetime.
    opened: HashSet<String>,
    /// C223: the bare routes sent no HEAD first, the token endpoint aside.
    excused: HashSet<String>,
    /// C32: the bare routes declared to have no policy, and the endpoints
    /// on one that answered with no rate-limit header.
    policyless_routes: HashSet<String>,
    policyless: HashSet<String>,
    /// C222: the one send whose exchange has not ended.
    out: Option<Out>,
    /// C222: when the last send was handed off.
    last_start: Option<Instant>,
}

/// C222: what [`Limiter::admit`] answers a send on a route now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// Another send is out: this one waits for its end.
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

    /// C32: a route whose 2xx may carry no rate-limit header at all.
    pub fn declare_policyless(&mut self, route: &str) {
        self.policyless_routes.insert(route.to_string());
    }

    /// C223: a route sent no HEAD first.
    pub fn declare_excused(&mut self, route: &str) {
        self.excused.insert(route.to_string());
    }

    /// C223: whether the next send on `endpoint` is its opening HEAD.
    pub fn head_due(&self, endpoint: &str) -> bool {
        let route = split_endpoint_key(endpoint).0;
        let excused = route == TOKEN_ROUTE || self.excused.contains(route);
        !excused && !self.opened.contains(endpoint)
    }

    /// How long the count and the spacing hold a send on `endpoint`; what
    /// is out is [`Self::admit`]'s to say.
    pub fn wait_for(&self, endpoint: &str, now: Instant) -> Duration {
        let spaced = self.last_start.and_then(|last| last.checked_add(SPACING));
        let frees = self.counts_of(endpoint).filter_map(Count::frees_at).max();
        let until = spaced.max(frees);
        until.map_or(Duration::ZERO, |t| t.saturating_duration_since(now))
    }

    /// C222: whether a send on `endpoint` may start now.
    pub fn admit(&self, endpoint: &str, now: Instant) -> Admission {
        if self.out.is_some() {
            return Admission::Busy;
        }
        match self.wait_for(endpoint, now) {
            Duration::ZERO => Admission::Go,
            wait => Admission::Wait(wait),
        }
    }

    /// The key of the lane `endpoint` is on: its policy's, or its own.
    pub fn lane_of<'a>(&'a self, endpoint: &'a str) -> &'a str {
        self.keys_of(endpoint).last().unwrap_or(endpoint)
    }

    /// The keys a send on `endpoint` counts under.
    fn keys_of<'a>(&'a self, endpoint: &'a str) -> impl Iterator<Item = &'a str> {
        let learned = self.on.get(endpoint);
        let own = learned.is_none().then_some(endpoint);
        learned.into_iter().flatten().map(String::as_str).chain(own)
    }

    fn counts_of<'a>(&'a self, endpoint: &'a str) -> impl Iterator<Item = &'a Count> {
        self.keys_of(endpoint)
            .filter_map(|key| self.counts.get(key))
    }

    /// How many sends are out: none or one (C222).
    pub fn in_flight(&self) -> usize {
        usize::from(self.out.is_some())
    }

    /// The wait of a send with `ahead` others before it on its lane.
    pub fn eta_for(&self, endpoint: &str, ahead: u32, now: Instant) -> Duration {
        let etas = self.etas_for(endpoint, ahead as usize + 1, now);
        etas.last().copied().unwrap_or_default()
    }

    /// The wait of each of the next `count` sends on `endpoint`, each
    /// answered as it starts and nothing sent on another lane between.
    pub fn etas_for(&self, endpoint: &str, count: usize, now: Instant) -> Vec<Duration> {
        let mut counts: Vec<Count> = self.counts_of(endpoint).cloned().collect();
        let mut t = now + self.wait_for(endpoint, now);
        let mut etas = Vec::with_capacity(count);
        while etas.len() < count {
            etas.push(t.saturating_duration_since(now));
            let known = counts.iter_mut().filter(|count| count.policy.is_some());
            let frees = known.filter_map(|count| {
                count.sent_at(t);
                count.frees_at()
            });
            let frees = frees.max();
            t = (t + SPACING).max(frees.unwrap_or(t));
        }
        etas
    }

    pub fn endpoint_state(&self, endpoint: &str) -> EndpointState {
        match self.on.get(endpoint).and_then(|keys| keys.last()) {
            Some(lane) => EndpointState::Policy(lane.clone()),
            None if self.policyless.contains(endpoint) => EndpointState::Policyless,
            None => EndpointState::Unknown,
        }
    }

    /// The send out left at `now`, later than its handoff: the spacing
    /// counts from here.
    pub fn left(&mut self, now: Instant) {
        self.last_start = Some(now);
    }

    /// C222: a send on `endpoint` goes to the transport now. `counted`:
    /// the server counts it, as it does all but a HEAD (N24).
    pub fn hand_off(&mut self, endpoint: &str, counted: bool, now: Instant) {
        self.last_start = Some(now);
        self.issue(endpoint, counted, now);
    }

    fn issue(&mut self, endpoint: &str, counted: bool, now: Instant) {
        assert!(self.out.is_none(), "one request at a time");
        self.out = Some(Out {
            endpoint: endpoint.to_string(),
            counted,
        });
        if !counted {
            return;
        }
        let policyless = self
            .policyless_routes
            .contains(split_endpoint_key(endpoint).0);
        if !policyless && !self.on.contains_key(endpoint) {
            let unreached = || Count {
                policy: None,
                raw: serde_json::Value::Null,
                reported: now,
                basis: now,
                since: 0,
            };
            self.counts
                .entry(endpoint.to_string())
                .or_insert_with(unreached);
        }
        self.each_count(endpoint, |count| {
            count.since = count.since.saturating_add(1)
        });
    }

    fn each_count(&mut self, endpoint: &str, mut change: impl FnMut(&mut Count)) {
        let keys: Vec<String> = self.keys_of(endpoint).map(str::to_string).collect();
        for key in keys {
            if let Some(count) = self.counts.get_mut(&key) {
                change(count);
            }
        }
    }

    /// C219: the exchange of the send that is out has ended, answered, cut
    /// or dropped. `heard` is what its headers said and those headers,
    /// `None` where none came; `opens` whether a HEAD's end opens its route
    /// (C223). `Err` where a report it needed was not there, or one named
    /// another policy than its route was on, which is taken all the same.
    pub fn end(
        &mut self,
        heard: Option<(Result<Policy, PolicyParseError>, serde_json::Value)>,
        opens: bool,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        let Some(Out { endpoint, counted }) = self.out.take() else {
            return Ok(());
        };
        if counted {
            self.each_count(&endpoint, |count| count.basis = now);
        } else if opens {
            self.opened.insert(endpoint.clone());
        }
        let Some((report, raw)) = heard else {
            return Ok(());
        };
        let (route, account) = split_endpoint_key(&endpoint);
        let policy = match report {
            Ok(policy) => policy,
            // C32: no rate-limit header at all, on a route declared so.
            Err(PolicyParseError::MissingHeader { .. })
                if !self.on.contains_key(&endpoint)
                    && raw.as_object().is_some_and(|headers| headers.is_empty())
                    && self.policyless_routes.contains(route) =>
            {
                self.policyless.insert(endpoint);
                return Ok(());
            }
            Err(error) => return Err(PolicyObservationError::Parse(error)),
        };
        let named = |count: &Count| count.policy.as_ref().map(|p| p.name != policy.name);
        let mismatch = self.counts_of(&endpoint).find_map(named) == Some(true);
        // C18: each account's `Account` rules are counted apart, and the
        // rest once for them all.
        let (own, shared): (Vec<_>, Vec<_>) = policy
            .rules
            .into_iter()
            .partition(|rule| account.is_some() && rule.name == "Account");
        if !self.on.contains_key(&endpoint) {
            self.counts.remove(&endpoint);
        }
        let mut on = Vec::new();
        for (rules, account) in [(own, account), (shared, None)] {
            let key = endpoint_key(&policy.name, account);
            // A rule the policy no longer has takes its count with it.
            self.counts.remove(&key);
            if rules.is_empty() {
                continue;
            }
            let name = policy.name.clone();
            let count = Count {
                policy: Some(Policy { name, rules }),
                raw: raw.clone(),
                reported: now,
                basis: now,
                since: 0,
            };
            self.counts.insert(key.clone(), count);
            on.push(key);
        }
        self.on.insert(endpoint, on);
        if mismatch {
            return Err(PolicyObservationError::PolicyMismatch);
        }
        Ok(())
    }

    /// Each count a report made, for the status views.
    pub fn statuses(&self, now: Instant) -> Vec<PolicyStatus> {
        let status = |(key, count): (&String, &Count)| {
            let policy = count.policy.as_ref()?;
            let on = self.on.iter().filter(|(_, keys)| keys.contains(key));
            let mut endpoints: Vec<String> = on.map(|(endpoint, _)| endpoint.clone()).collect();
            endpoints.sort();
            let wait = count.frees_at().map(|t| t.saturating_duration_since(now));
            Some(PolicyStatus {
                policy: key.clone(),
                endpoints,
                rules: rule_statuses(policy),
                next_safe_in_seconds: wait.unwrap_or_default().as_secs_f64(),
                last_observed_seconds_ago: now
                    .saturating_duration_since(count.reported)
                    .as_secs_f64(),
                sends_since: count.since as usize,
                headers: count.raw.clone(),
            })
        };
        let mut out: Vec<PolicyStatus> = self.counts.iter().filter_map(status).collect();
        out.sort_by(|a, b| a.policy.cmp(&b.policy));
        out
    }

    /// Whether a send is out or a count still asks a wait: what holds the
    /// daemon up.
    pub fn is_live(&self, now: Instant) -> bool {
        let mut frees = self.counts.values().filter_map(Count::frees_at);
        self.out.is_some() || frees.any(|at| at > now)
    }

    /// One endpoint's state for a quote, read at one instant.
    pub fn project(&self, endpoint: &str, ahead: u32, now: Instant) -> ScopeProjection {
        let state = self.endpoint_state(endpoint);
        let reports = || {
            let counts = self.counts_of(endpoint);
            counts.filter_map(|count| Some((count.policy.as_ref()?, count.reported)))
        };
        let oldest = reports().map(|(_, at)| at).min();
        ScopeProjection {
            rules: reports()
                .flat_map(|(policy, _)| rule_statuses(policy))
                .collect(),
            observed_seconds_ago: oldest.map(|at| now.saturating_duration_since(at).as_secs()),
            eta: (state != EndpointState::Unknown).then(|| self.eta_for(endpoint, ahead, now)),
            state,
        }
    }

    /// The lane `endpoint` is on now, and every endpoint on it.
    pub fn lane(&self, endpoint: &str) -> Lane {
        let Some(key) = self.on.get(endpoint).and_then(|keys| keys.last()) else {
            return Lane::alone(endpoint);
        };
        let routes = self.on.iter().filter(|(_, on)| on.last() == Some(key));
        let mut routes: Vec<String> = routes.map(|(route, _)| route.clone()).collect();
        routes.sort();
        Lane {
            key: key.clone(),
            routes,
        }
    }

    pub fn policyless_endpoints(&self) -> Vec<String> {
        let mut endpoints: Vec<String> = self.policyless.iter().cloned().collect();
        endpoints.retain(|endpoint| !self.on.contains_key(endpoint));
        endpoints.sort();
        endpoints
    }

    /// One exchange that began and ended at `now`, its spacing aside: how a
    /// test tells the limiter of a report.
    pub fn observe(
        &mut self,
        endpoint: &str,
        observation: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
        counted: bool,
        now: Instant,
    ) -> Result<(), PolicyObservationError> {
        self.issue(endpoint, counted, now);
        self.end(Some((observation, raw)), true, now)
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
    pub fn alone(route: &str) -> Lane {
        Lane {
            key: route.to_string(),
            routes: vec![route.to_string()],
        }
    }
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
    /// it; `None` while `state` is `Unknown`.
    pub eta: Option<Duration>,
}

/// A policy's rules and window states as `RuleStatus` rows — the one
/// renderer, shared by the dashboard's `statuses` and a quote's scopes.
fn rule_statuses(policy: &Policy) -> Vec<RuleStatus> {
    let window = |(limit, state): (&Window, &WindowState)| WindowStatus {
        hits: state.hits,
        max_hits: limit.max_hits,
        period_secs: limit.period_secs,
        restriction_secs: limit.restriction_secs,
        restricted_secs: state.restricted_secs,
    };
    let rule = |rule: &Rule| RuleStatus {
        name: rule.name.clone(),
        windows: rule.limits.iter().zip(&rule.state).map(window).collect(),
    };
    policy.rules.iter().map(rule).collect()
}
