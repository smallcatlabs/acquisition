//! The choke point: the one transport (the transport crate's, C161), the
//! bearer and the session a send carries (C128, C205), the send errors and
//! the classification of a landed response, and every send through the
//! limiter, the gate and the ladder (C216): a send starts at the ladder's
//! admission, the last step before the transport, and every completed
//! exchange is its ticket's answer.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C21** (the burst bound at the send boundary; retired to C222, a
//!   send's start, its rule and reason this bullet): every send the daemon
//!   makes, OAuth's code exchange and refresh included, is held from its
//!   start until its body completes, and the dispatcher keeps no global
//!   cap on job tasks. Cloudflare watches bursts across policies and
//!   fronts the token endpoint (N33, the token endpoint's policy), so the
//!   bound describes sends, never waiting work. Its cap of two sends
//!   across lanes gives way to C222's one send in flight per lane and
//!   200 ms between any two starts.

use super::session::{Destinations, SiteSession};
use super::*;
use crate::ladder::{ASK_AGAIN, Admit, Heard, Hold, Ladder, Ticket};
use crate::provider::Provider;

// The seam's types are this file's alone in a production build, and the one
// production transport is built here (C161; `tools/arch-check.sh` check 15).
#[cfg(test)]
pub(crate) use acquisition_transport::{Answer, Pending, Prepared, Transport};
#[cfg(not(test))]
use acquisition_transport::{Answer, Prepared, Transport};

// ---- the choke point ------------------------------------------------------

/// The bearer of an authenticated send, as the choke point sees it (C87).
/// A job learns its token before it waits for the limiter and the gate,
/// and that wait can be minutes; in the meantime another send may have
/// carried the same token to a 401. So the token is not a string handed
/// in up front: it is *read after admission*, from the session, and the
/// session hears of a rejection *before the rejecting send's permit is
/// released* — the two together mean no send leaves the gate carrying a
/// bearer whose rejection has already landed. Sends admitted alongside
/// the rejected one are on the wire already and may land 401 too.
pub trait Bearer: Send + Sync {
    /// The token this send carries, read once the send holds its permit.
    /// `None`: the token it was going to carry is gone (rejected, C87),
    /// so the send does not go out — the caller releases the permit,
    /// refreshes outside it, and tries admission again.
    fn token(&self) -> Option<crate::auth::Secret>;
    /// A 401 landed on `token`; called while the permit is still held.
    fn rejected(&self, token: &crate::auth::Secret);
}

/// Why a HEAD probe did not leave its route with a policy.
#[derive(Debug, Clone)]
pub enum ProbeError {
    /// The bearer read after admission was gone (C87): nothing was sent.
    StaleBearer,
    /// The status the probe landed with (`None` when it never landed —
    /// refused by a halt, or lost in transport) and the limiter's reason.
    /// The status is what lets the daemon act on a 401 (C87) without
    /// parsing the reason. `halted`: the rails' ceiling or the
    /// exit refused the probe before it was sent; its job waits (C25).
    Failed {
        status: Option<u16>,
        reason: String,
        halted: bool,
    },
    /// C129: Cloudflare answered the probe in GGG's place. No probe
    /// failure: the route learns no policy and is not degraded, and the
    /// words carry the closure the answer made (C216, the ladder).
    Blocked(String),
    /// The probe was to carry a bearer to a URL off the provider's API
    /// origin (C128): nothing was sent, and the route is closed for a
    /// cooldown so its waiting job does not ask again at once.
    OffOrigin(String),
    /// C25: the probe was no longer wanted at admission; nothing was sent
    /// and the route is untouched.
    Cancelled,
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProbeError::StaleBearer => f.write_str(STALE_BEARER),
            ProbeError::Failed { reason, .. } => f.write_str(reason),
            ProbeError::Blocked(reason) => f.write_str(reason),
            ProbeError::OffOrigin(reason) => f.write_str(reason),
            ProbeError::Cancelled => f.write_str(CANCELLED),
        }
    }
}

const STALE_BEARER: &str = "the bearer this send was to carry was rejected before it left the gate";

/// C25: whether the send is still wanted, asked at the choke point's
/// admission: at the top of every pass of its pacing loop and again once
/// the gate admits it, before the send. A job's check is "not cancelled";
/// a refresh's is its flight owner's alone (the owner's job is not
/// cancelled, or the owner is no job), and a waiter on a flight called
/// off that way asks again, as the owner of a fresh one if it still
/// wants the token. `false` turns the send away with nothing sent (`SendError::Cancelled`);
/// a send already admitted is never called back.
pub type Wanted<'a> = &'a (dyn Fn() -> bool + Sync);

/// The check of a send nobody can cancel: the choke point's own tests.
pub const ALWAYS_WANTED: Wanted<'static> = &|| true;

const CANCELLED: &str = "cancelled before it was sent";

#[derive(Debug)]
pub enum SendError {
    /// The bearer read after admission was gone (C87): nothing was sent
    /// and the permit is released; refresh, then try admission again.
    StaleBearer,
    Transport(String),
    /// Refused before any permit by the live-test rails (their
    /// ceiling) or by the exit; nothing was sent.
    Halted(String),
    /// Refused before any permit: the send was to carry a bearer to a URL
    /// off the provider's API origin (C128). Nothing was sent.
    OffOrigin(String),
    /// C25: the send was no longer wanted at admission (its job was
    /// cancelled while it waited); nothing was sent.
    Cancelled,
}

/// A landed exchange after its body transfer has resolved. Non-2xx statuses
/// retain their status precedence even when `body` is a transfer failure;
/// clean 2xx transfer failures are returned as `SendError::Transport` before
/// callers can inspect this package (D3/D8). A 3xx's `body` is not the
/// server's: it says where the redirect pointed, redacted (C130).
/// `protocol` names a clean 2xx's protocol failure: its body is kept on
/// every method (C220, a body stands), and the journal line names it.
pub struct CompletedResponse {
    pub status: http::StatusCode,
    pub rate: serde_json::Value,
    pub retry_after: RetryAfter,
    pub body: Result<String, String>,
    /// C129: for a non-2xx, the choke point's one judgement of what it
    /// was — its body's shape, and whether Cloudflare answered in GGG's
    /// place. `None` for a 2xx. Callers act on this, never on the body.
    pub verdict: Option<Verdict>,
    /// C220: the 2xx's pacing headers were unusable; the send is
    /// journaled as this failure, and its body is the server's.
    pub protocol: Option<PolicyObservationError>,
    /// C216: the words of each closure this answer made or closed again
    /// (the ladder's `answer`); its job's failure says them.
    pub closed: Vec<String>,
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::StaleBearer => f.write_str(STALE_BEARER),
            SendError::Transport(error) => write!(f, "{error}"),
            SendError::Halted(cause) => write!(f, "{cause}"),
            SendError::OffOrigin(reason) => write!(f, "{reason}"),
            SendError::Cancelled => f.write_str(CANCELLED),
        }
    }
}

impl std::error::Error for SendError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ResponseClassification {
    /// C129: Cloudflare answered in GGG's place. Terminal, never retried,
    /// and its answer closes every route (C216).
    Blocked,
    Success,
    RateLimited(RetryAfter),
    Http(u16),
    Network,
    Protocol(PolicyObservationError),
}

/// D8 precedence in one total function. Observation is already complete when
/// this runs; it can update pacing but never override status/network outcome.
/// A block (C129, the response's [`Verdict`]) comes first: a 429 that is
/// Cloudflare's is no rate limit of GGG's.
pub(super) fn classify_response(
    status: Option<u16>,
    network_error: bool,
    observation: Result<(), PolicyObservationError>,
    retry_after: &RetryAfter,
    block: bool,
) -> ResponseClassification {
    if block {
        return ResponseClassification::Blocked;
    }
    if status == Some(429) {
        return ResponseClassification::RateLimited(retry_after.clone());
    }
    if let Some(status) = status
        && !(200..300).contains(&status)
    {
        return ResponseClassification::Http(status);
    }
    if network_error {
        return ResponseClassification::Network;
    }
    match observation {
        Ok(()) => ResponseClassification::Success,
        Err(error) => ResponseClassification::Protocol(error),
    }
}

struct SentAt {
    at: Instant,
    endpoint: String,
    method: &'static str,
    url: String,
    outcome: String,
    ok: bool,
}

const SEND_HISTORY: usize = 100;

/// Callers name the *route* they're sending on (`character-list`,
/// `stash-list`, …), not the URL: one route covers every league/id variant
/// of a path, so it gets one probe and one policy, and a per-tab route can
/// never turn into a probe per tab (the shape of the 2024 incident, N2).
pub struct ChokePoint {
    // Private on purpose: the transport (the transport crate's, C161)
    // privately owns the workspace's only HTTP client, so every HTTP
    // request must come through a method that consults the limiter and
    // reports the response back to it.
    transport: Box<dyn Transport>,
    pub(super) limiter: Mutex<Limiter>,
    gate: SendGate,
    sends: Mutex<VecDeque<SentAt>>,
    clock: Arc<dyn Clock>,
    rails: Arc<Rails>,
    /// C216: the closures. A send starts only at its
    /// admission ([`Ladder::admit`]), the last step of `acquire_send` and
    /// `acquire_head`, and every completed exchange answers its ticket.
    ladder: Arc<Ladder>,
    /// Where a send goes: the provider's API origin and its token
    /// endpoint, given at construction, which each credential reads
    /// (C128, a bearer to the API origin; C205, the session to both).
    destinations: Destinations,
    /// C205 — the anonymous session GGG issued, sent back by
    /// [`Self::carry`] and replaced by what a reply sets.
    session: SiteSession,
}

/// C161 — a send's deadline, the choke point's, on its clock: one instant
/// per send, this long after the prepared request is handed to the
/// transport, over the answer and then the body, so that a hung send
/// fails as a transport error instead of holding its permit and
/// scheduling key forever. The one client keeps no timeout of its own.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// A send the deadline cut before any answer: its transport failure.
pub(crate) fn send_expired() -> String {
    format!(
        "the send did not complete within {} s",
        REQUEST_TIMEOUT.as_secs()
    )
}

/// A send the deadline cut during its body: its body failure, under the
/// status that landed.
pub(crate) fn body_expired() -> String {
    format!(
        "the body did not complete within {} s",
        REQUEST_TIMEOUT.as_secs()
    )
}

/// Longest uninterrupted wait inside the choke point's admission loops, so a
/// halt that happens while a task is parked in a wait is honored within
/// about this long rather than at the end of the wait.
const HALT_POLL: Duration = Duration::from_secs(1);

/// The shortest wait an admission loop parks for when the limiter asks
/// for any wait at all: a pacing wait is never shorter, so a journaled
/// `wait_ms` under it on a real clock is scheduling, not pacing (the
/// harness's pacing oracle reads it so).
pub(crate) const PACING_FLOOR: Duration = Duration::from_millis(50);

/// C219: a send the choke point handed to the transport, by the id its
/// handoff took ([`Limiter::hand_off`]). Dropped, it ends the send's
/// exchange at that instant ([`Limiter::end`]): its body complete or cut,
/// its answer never come, or its permit dropped with the send unanswered,
/// as a deadline's cut ends it (C161).
struct Handed<'a> {
    choke: &'a ChokePoint,
    id: SendId,
}

impl Drop for Handed<'_> {
    fn drop(&mut self) {
        let now = self.choke.now();
        self.choke
            .limiter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .end(self.id, now);
    }
}

impl ChokePoint {
    /// The daemon's choke point: its clock, its rails, its ladder (C216),
    /// and the provider,
    /// whose API origin is the only one a bearer goes to (C128) and whose
    /// API origin and token endpoint are the only places its session goes
    /// (C205).
    /// The one production transport is built here alone, and this is
    /// called once outside the daemon's tests, by the daemon's builder
    /// (`tools/arch-check.sh`, check 15; invariant 1): the
    /// registration's user-agent as its client's default (invariant 4) and
    /// no timeout (the deadline is the choke point's, [`REQUEST_TIMEOUT`]).
    pub(crate) fn with_clock_and_rails(
        clock: Arc<dyn Clock>,
        rails: Arc<Rails>,
        ladder: Arc<Ladder>,
        provider: &Provider,
    ) -> Self {
        let production = acquisition_transport::Production::new(crate::provider::USER_AGENT);
        ChokePoint::over(clock, rails, ladder, provider, Box::new(production))
    }

    /// The daemon's choke point over another transport, for a test: a
    /// shipped daemon holds the production one alone. Its ladder keeps
    /// its closures in memory, on the same clock.
    #[cfg(test)]
    pub(crate) fn with_transport(
        clock: Arc<dyn Clock>,
        rails: Arc<Rails>,
        provider: &Provider,
        transport: Box<dyn Transport>,
    ) -> Self {
        let ladder = Ladder::open(None, clock.clone());
        ChokePoint::over(clock, rails, ladder, provider, transport)
    }

    /// This choke point with `transport` in its transport's place, for
    /// the daemon's builder under a test.
    #[cfg(test)]
    pub(crate) fn carried_by(mut self, transport: Box<dyn Transport>) -> Self {
        self.transport = transport;
        self
    }

    fn over(
        clock: Arc<dyn Clock>,
        rails: Arc<Rails>,
        ladder: Arc<Ladder>,
        provider: &Provider,
        transport: Box<dyn Transport>,
    ) -> Self {
        ChokePoint {
            transport,
            limiter: Mutex::new(Limiter::new()),
            gate: SendGate::new(),
            sends: Mutex::new(VecDeque::new()),
            clock,
            rails,
            ladder,
            destinations: Destinations::of(provider),
            session: SiteSession::default(),
        }
    }

    /// C128 — A bearer goes only to the provider's API origin: scheme, host
    /// and port, as the URL parser compares them. Judged here, at the one
    /// place a bearer is attached, before any wait or permit, so the
    /// property holds whatever URL a caller hands in. A refused send sent
    /// nothing, so it leaves no journal line, as a halted one leaves none.
    fn admit_bearer_url(&self, url: &str) -> Result<(), String> {
        if self.destinations.of_url(url).takes_bearer() {
            return Ok(());
        }
        Err(format!(
            "refused before sending: a bearer goes only to the provider's API origin ({}), not to {}",
            self.destinations.api_words(),
            url_origin_words(url)
        ))
    }

    pub fn rails(&self) -> &Arc<Rails> {
        &self.rails
    }

    /// C216: the closures, for the daemon's status, its log, a login's
    /// refusal and the idle verdict, each a read; only a send writes.
    pub(crate) fn ladder(&self) -> &Arc<Ladder> {
        &self.ladder
    }

    pub(crate) fn now(&self) -> Instant {
        self.clock.now()
    }

    pub(crate) fn wall(&self) -> SystemTime {
        self.clock.wall()
    }

    /// The clock itself, shared: for a wait that holds no daemon (the
    /// login's callback reads, `daemon/login.rs`), so it too sleeps
    /// through the daemon's one clock (C160).
    pub(crate) fn clock(&self) -> Arc<dyn Clock> {
        self.clock.clone()
    }

    pub(crate) async fn sleep(&self, duration: Duration) {
        self.clock.sleep(duration).await;
    }

    /// Sleep until `deadline` on the clock's `now` face (`Clock::sleep_until`).
    pub(crate) async fn sleep_until(&self, deadline: Instant) {
        self.clock.sleep_until(deadline).await;
    }

    /// C161 — `request` carried by the transport, and its answer bounded by
    /// the send's `deadline` on the clock: one cut before any answer is a
    /// transport failure in [`send_expired`]'s words, the transport's
    /// future dropped at the cut, which closes its connection. The one
    /// reader of the transport, and it takes the send's gate permit, as
    /// [`Self::body_by`] does: a send method the seam's table does not walk
    /// still cannot reach the transport, or read a body, holding none
    /// (invariant 1). It takes the send's ticket too (C216): a send
    /// reaches the transport only once the ladder admitted it, and its
    /// caller holds no `.await` and no I/O from that admission to here.
    ///
    /// C205 — the one place the session is attached and heard: a send to
    /// the API origin or the token endpoint carries the session held, and
    /// its answer's headers, as they land and before its body, replace it
    /// with any GGG set. A send anywhere else neither carries nor hears
    /// one.
    ///
    /// C219 — the one handoff: the request is handed to the transport
    /// under the id the limiter issues here, and the send is the
    /// returned [`Handed`]'s until its exchange ends.
    async fn carry(
        &self,
        _permit: &SendPermit,
        _ticket: &Ticket,
        endpoint: &str,
        counted: bool,
        mut request: Prepared,
        deadline: Instant,
    ) -> (Handed<'_>, Result<Answer, String>) {
        let session = self
            .destinations
            .of_url(&request.url)
            .takes_session()
            .then_some(&self.session);
        if let Some(session) = session {
            session.stamp(&mut request.headers);
        }
        let handed = Handed {
            choke: self,
            id: self.limiter.lock().unwrap().hand_off(endpoint, counted),
        };
        let answer = by_on(&*self.clock, deadline, self.transport.send(request))
            .await
            .unwrap_or_else(|Expired| Err(send_expired()));
        if let (Some(session), Ok(answer)) = (session, &answer) {
            session.hear(&answer.headers);
        }
        (handed, answer)
    }

    /// C161 — an answer's body, bounded by the same `deadline` as its
    /// answer, so no second budget opens: one cut is a body failure in
    /// [`body_expired`]'s words, the status kept by the caller.
    async fn body_by(
        &self,
        _permit: &SendPermit,
        body: acquisition_transport::Pending<'static, Result<String, String>>,
        deadline: Instant,
    ) -> Result<String, String> {
        by_on(&*self.clock, deadline, body)
            .await
            .unwrap_or_else(|Expired| Err(body_expired()))
    }

    /// See `Limiter::declare_policyless`.
    pub fn declare_policyless(&self, route: &str) {
        self.limiter.lock().unwrap().declare_policyless(route);
    }

    /// Ask whether `route` may send now, or learn how long to wait. This is a
    /// pacing hint for the cancellation-aware dispatcher; every transport
    /// method repeats the final check under a live gate permit, and the
    /// ladder's admission decides last.
    ///
    /// C216: a closure over the route is a wait here, for its remainder
    /// on the wall clock, so a send parked in admission waits it out too.
    pub fn check(&self, route: &str) -> Result<(), Duration> {
        let wait = self.limiter.lock().unwrap().wait_for(route, self.now());
        // A trial out says no time: the send asks again.
        let wait = wait.max(match self.ladder.hold(route) {
            Some(Hold::Until(left)) => left,
            Some(Hold::Trial) => ASK_AGAIN,
            None => Duration::ZERO,
        });
        if wait.is_zero() { Ok(()) } else { Err(wait) }
    }

    /// One queue position's ETA on `route`, a simulation a job: the
    /// oracle the listing's one pass ([`ChokePoint::etas_for`]) is held
    /// to, and no production path's. `None` as there.
    #[cfg(test)]
    pub(crate) fn eta_for(&self, route: &str, ahead: u32) -> Option<Duration> {
        let (from, left) = self.estimated_from(route)?;
        Some(self.limiter.lock().unwrap().eta_for(route, ahead, from) + left)
    }

    /// Every queue position's ETA on `route` under one limiter lock —
    /// see `Limiter::etas_for`. `None` while a closure's trial over the
    /// route is out: nothing says when it is answered, nor whether its
    /// answer reopens the route, so no position has an estimate (C216).
    pub fn etas_for(&self, route: &str, count: usize) -> Option<Vec<Duration>> {
        let (from, left) = self.estimated_from(route)?;
        let mut etas = self.limiter.lock().unwrap().etas_for(route, count, from);
        for eta in &mut etas {
            *eta += left;
        }
        Some(etas)
    }

    /// C216: where an estimate on `route` starts, and how far that is from
    /// now: the end of its closure, the limiter's simulation run from
    /// there, or now; none while a closure's trial over it is out.
    fn estimated_from(&self, route: &str) -> Option<(Instant, Duration)> {
        let now = self.now();
        let left = match self.ladder.hold(route) {
            Some(Hold::Until(left)) => left,
            Some(Hold::Trial) => return None,
            None => Duration::ZERO,
        };
        Some((now.checked_add(left).unwrap_or(now), left))
    }

    /// The key under which in-flight requests on `route` must be
    /// serialized: its policy name once known (same-name policies share
    /// counters across routes, N6), else the route itself.
    pub fn serial_key(&self, route: &str) -> String {
        match self
            .limiter
            .lock()
            .unwrap()
            .endpoint_state(route, self.now())
        {
            EndpointState::Policy(name) => name,
            _ => route.to_string(),
        }
    }

    /// Acquire an ordinary actual-send permit and repeat the limiter check
    /// immediately before dispatch. The pre-check keeps rate-limit sleeps
    /// permit-free. Rechecking both the route mapping and limiter state after
    /// admission closes races with landed responses, including N33's
    /// `oauth-token` -> `token-request-limit` discovery transition. A send
    /// no longer `wanted` (C25) is turned away at the same two points. A
    /// waiter the gate re-keys while it waits (`SendGate::rekey_policy`)
    /// is granted under the new key, found stale here, and queues again
    /// behind later waiters (#373).
    ///
    /// C216: the last step is the ladder's admission, under its lock, so
    /// an answer another lane's send gave while this one waited for its
    /// permit is met here, whatever worker it landed on. The ticket rides
    /// beside the permit to `carry`, with no `.await` between.
    async fn acquire_send(
        &self,
        route: &str,
        wanted: Wanted<'_>,
    ) -> Result<(SendPermit, Ticket), SendError> {
        // Rails are consulted before any waiting or permit: a halted daemon
        // neither sleeps toward a send nor occupies gate capacity.
        loop {
            // Re-checked every iteration and again after admission: a task
            // parked in a hold sleep or in the gate must not send after a
            // halt that began while it waited.
            if let Some(cause) = self.rails.halted() {
                return Err(SendError::Halted(cause));
            }
            if !wanted() {
                return Err(SendError::Cancelled);
            }
            if let Err(wait) = self.check(route) {
                self.sleep(wait.clamp(PACING_FLOOR, HALT_POLL)).await;
                continue;
            }

            let serial_key = self.serial_key(route);
            let permit = self.gate.acquire(serial_key.clone()).await;
            if let Some(cause) = self.rails.halted() {
                drop(permit);
                return Err(SendError::Halted(cause));
            }
            if !wanted() {
                drop(permit);
                return Err(SendError::Cancelled);
            }
            let mapping_is_current = self.serial_key(route) == serial_key;
            match (mapping_is_current, self.check(route)) {
                (true, Ok(())) => match self.ladder.admit(route) {
                    Admit::Go(ticket) => return Ok((permit, ticket)),
                    Admit::Wait(wait) => {
                        drop(permit);
                        self.sleep(wait.clamp(PACING_FLOOR, HALT_POLL)).await;
                    }
                },
                (_, pacing) => {
                    drop(permit);
                    if let Err(wait) = pacing {
                        self.sleep(wait.clamp(PACING_FLOOR, HALT_POLL)).await;
                    }
                }
            }
        }
    }

    /// HEAD uses the same permit-free pacing loop, then takes the gate's
    /// exclusive writer reservation. A final check after admission handles a
    /// landed response that made a closure while the probe was queued, and
    /// the ladder's admission is the last step, as `acquire_send`'s is.
    async fn acquire_head(
        &self,
        route: &str,
        wanted: Wanted<'_>,
    ) -> Result<(SendPermit, Ticket), SendError> {
        loop {
            if let Some(cause) = self.rails.halted() {
                return Err(SendError::Halted(cause));
            }
            if !wanted() {
                return Err(SendError::Cancelled);
            }
            if let Err(wait) = self.check(route) {
                self.sleep(wait.clamp(PACING_FLOOR, HALT_POLL)).await;
                continue;
            }

            let permit = self.gate.acquire_head().await;
            if let Some(cause) = self.rails.halted() {
                drop(permit);
                return Err(SendError::Halted(cause));
            }
            if !wanted() {
                drop(permit);
                return Err(SendError::Cancelled);
            }
            let wait = match self.check(route) {
                Ok(()) => match self.ladder.admit(route) {
                    Admit::Go(ticket) => return Ok((permit, ticket)),
                    Admit::Wait(wait) => wait,
                },
                Err(wait) => wait,
            };
            drop(permit);
            self.sleep(wait.clamp(PACING_FLOOR, HALT_POLL)).await;
        }
    }

    pub fn policy_statuses(&self) -> Vec<PolicyStatus> {
        self.limiter.lock().unwrap().statuses(self.now())
    }

    /// One endpoint's quote-relevant state under a single limiter lock —
    /// see `Limiter::project`. A closure is the quote's to say (C216):
    /// this projects the limiter alone.
    pub fn project(&self, route: &str, ahead: u32) -> ScopeProjection {
        self.limiter
            .lock()
            .unwrap()
            .project(route, ahead, self.now())
    }

    /// Requests holding N4's live send gate and its global bound.
    pub fn actual_send_occupancy(&self) -> (usize, usize) {
        self.gate.occupancy()
    }

    pub fn policyless_endpoints(&self) -> Vec<String> {
        self.limiter.lock().unwrap().policyless_endpoints()
    }

    pub fn is_live(&self) -> bool {
        self.limiter.lock().unwrap().is_live(self.now())
    }

    pub fn endpoint_state(&self, route: &str) -> EndpointState {
        self.limiter
            .lock()
            .unwrap()
            .endpoint_state(route, self.now())
    }

    pub fn degraded_endpoints(&self) -> Vec<DegradedEndpoint> {
        self.limiter.lock().unwrap().degraded_endpoints(self.now())
    }

    pub fn forget_degraded(&self) {
        self.limiter.lock().unwrap().forget_degraded();
    }

    /// Close an endpoint without a probe round-trip (e.g. no session to
    /// probe with), its jobs failing as `kind` (C165). Same cooldown as a
    /// failed probe.
    pub fn degrade(&self, route: &str, reason: &str, kind: FailureKind) {
        let mut limiter = self.limiter.lock().unwrap();
        limiter.fail_probe(route, reason, self.now());
        limiter.name_closure(route, kind);
    }

    /// C165: the closure a probe left `route` under fails its jobs as
    /// `kind`, the probe's own failure.
    pub fn name_closure(&self, route: &str, kind: FailureKind) {
        self.limiter.lock().unwrap().name_closure(route, kind);
    }

    /// The HEAD probe (N16). Not counted by the server (N24); teaches the
    /// limiter the endpoint's policy, or degrades the endpoint (N20). A
    /// block (C129) does neither: its answer closes every route (C216) and
    /// fails the probe in the closure's words, leaving the route unknown,
    /// so the job that needed the probe waits for the next one, which the
    /// closure's end makes its trial. Its answer is the ladder's as any
    /// send's is: a HEAD joins its lane's run and may be a trial.
    /// Returns the raw rate headers on success for the probe job's payload;
    /// a failure carries the status the probe landed with, if it landed,
    /// so the caller can tell a rejected bearer (401, C87) from a closed
    /// route without reading the reason.
    pub async fn head(
        &self,
        route: &str,
        url: &str,
        bearer: Option<&dyn Bearer>,
        since: Instant,
        wanted: Wanted<'_>,
    ) -> Result<(http::StatusCode, Policy, serde_json::Value), ProbeError> {
        if bearer.is_some()
            && let Err(reason) = self.admit_bearer_url(url)
        {
            // Closed like a probe with no session to probe with, so the
            // job waiting on this route does not queue another at once.
            self.degrade(route, &reason, FailureKind::Upstream);
            return Err(ProbeError::OffOrigin(reason));
        }
        let (permit, ticket) =
            self.acquire_head(route, wanted)
                .await
                .map_err(|error| match error {
                    SendError::Cancelled => ProbeError::Cancelled,
                    error => ProbeError::Failed {
                        status: None,
                        halted: matches!(error, SendError::Halted(_)),
                        reason: error.to_string(),
                    },
                })?;
        // Read after admission (C87): the exclusive permit may have waited
        // behind sends that carried this token to a 401. A stale bearer
        // drops the ticket, nothing sent: a trial's is an answer of nothing
        // (C216), any other counts nothing.
        let token = match bearer {
            Some(bearer) => match bearer.token() {
                Some(token) => Some(token),
                None => return Err(ProbeError::StaleBearer),
            },
            None => None,
        };
        let wait = self.now().saturating_duration_since(since);
        let mut request = Prepared::new(http::Method::HEAD, url, crate::provider::USER_AGENT);
        let authorized = match &token {
            Some(token) => token.authorize(&mut request.headers),
            None => Ok(()),
        };
        // C161: the send's one deadline, taken as it is handed over.
        let deadline = self.now() + REQUEST_TIMEOUT;
        let (handed, sent) = match authorized {
            Ok(()) => {
                let (handed, sent) = self
                    .carry(&permit, &ticket, route, false, request, deadline)
                    .await;
                (Some(handed), sent)
            }
            Err(error) => (None, Err(error)),
        };
        // C219: a report's time is when its headers came, before the drain.
        let heard_at = self.now();
        let session_set = sent
            .as_ref()
            .is_ok_and(|answer| sets_session(&answer.headers));
        let (policy, retry_after, raw, headers) = sent.as_ref().map_or_else(
            |_| {
                (
                    None,
                    RetryAfter::Missing,
                    serde_json::Value::Null,
                    serde_json::Value::Null,
                )
            },
            |answer| {
                (
                    Some(Policy::from_headers(&answer.headers)),
                    retry_after_from_headers(&answer.headers),
                    rate_limit_snapshot(&answer.headers),
                    if answer.status.is_success() {
                        serde_json::Value::Null
                    } else {
                        response_headers_snapshot(&answer.headers)
                    },
                )
            },
        );
        // A HEAD normally has no body, but draining it keeps the exclusive
        // permit live through the complete exchange even for a malformed
        // server response that does carry one.
        let completed = match sent {
            Ok(answer) => Ok((
                answer.status,
                self.body_by(&permit, answer.body, deadline).await,
            )),
            Err(error) => Err(error),
        };
        let outcome: Result<Policy, String> = match &completed {
            Ok((status, _)) if status.as_u16() == 429 => policy
                .clone()
                .expect("landed responses have a policy parse result")
                .map_err(|error| error.to_string()),
            Ok((status, Ok(_))) if status.is_success() => policy
                .clone()
                .expect("landed responses have a policy parse result")
                .map_err(|error| error.to_string()),
            Ok((status, Err(error))) if status.is_success() => {
                Err(format!("HEAD body transfer failed: {error}"))
            }
            // A HEAD has no body: the headers are the whole of the evidence.
            // The headers' text stays the journal's; the reason, which
            // reaches the log, carries the rate line as parsed.
            Ok((status, _)) => Err(format!("HEAD returned {status}; {}", rate_words(&headers))),
            Err(error) => Err(format!("HEAD failed: {error}")),
        };
        // C129: a HEAD has no body, so no page marker counts here; only
        // `cf-mitigated`, or a 429 with no policy header, makes a block,
        // which is no probe failure. A 403 without `cf-mitigated` is no
        // block and degrades the route as any failed probe does, and so
        // does Cloudflare's 5xx, a failed answer of no one's (C190).
        let verdict = completed.as_ref().ok().and_then(|(status, _)| {
            (!status.is_success()).then(|| Verdict::of(status.as_u16(), &headers, None))
        });
        let blocked = verdict.is_some_and(|verdict| verdict.block);
        // A failure is dated when the exchange ended, the drain included.
        let ended_at = self.now();
        let restricted = policy.as_ref().and_then(restricted_of);
        let id = handed.as_ref().map(|handed| handed.id);
        if blocked {
            // No probe failure: the route learns no policy and is not
            // degraded from an answer that was not GGG's, so the job
            // waiting on it is probed afresh once the closure ends.
        } else if let (Some(id), true) = (
            id,
            completed
                .as_ref()
                .is_ok_and(|(status, _)| status.as_u16() == 429),
        ) {
            let _ = self.limiter.lock().unwrap().observe_probe_429(
                id,
                route,
                policy.expect("a 429 is a landed response"),
                &retry_after,
                raw.clone(),
                ProbeAt {
                    heard: heard_at,
                    ended: ended_at,
                },
            );
        } else {
            let mut limiter = self.limiter.lock().unwrap();
            match (id, outcome.clone()) {
                (Some(id), outcome) => limiter.observe_probe(
                    id,
                    route,
                    outcome,
                    raw.clone(),
                    ProbeAt {
                        heard: heard_at,
                        ended: ended_at,
                    },
                ),
                (None, Err(reason)) => limiter.fail_probe(route, &reason, ended_at),
                (None, Ok(_)) => unreachable!("a HEAD that was never sent learns no policy"),
            }
        }
        drop(handed);
        let protocol_failure = match (&completed, &outcome) {
            (Ok((status, Ok(_))), Err(error)) if status.is_success() => Some(error.as_str()),
            _ => None,
        };
        let closed = self.record_completed(
            ticket,
            route,
            "HEAD",
            url,
            &completed,
            protocol_failure,
            &raw,
            &headers,
            verdict,
            &retry_after,
            restricted,
            false,
            wait,
            session_set,
        );
        let status = completed.as_ref().ok().map(|(status, _)| status.as_u16());
        if blocked {
            // Cloudflare's answer is no rejection of the bearer either.
            return Err(ProbeError::Blocked(format!(
                "HEAD returned {}; Cloudflare answered in GGG's place — NOT retrying; {}",
                status.map_or_else(String::new, |status| status.to_string()),
                crate::ladder::block_words(&closed)
            )));
        }
        // A rejection is published while this permit is still held (C87),
        // so no waiter admitted after it can read the rejected token.
        if status == Some(401)
            && let (Some(bearer), Some(token)) = (bearer, &token)
        {
            bearer.rejected(token);
        }
        // The limiter decided whether that was good enough; report what it
        // concluded so the probe job's outcome matches the endpoint state.
        match self
            .limiter
            .lock()
            .unwrap()
            .endpoint_state(route, self.now())
        {
            EndpointState::Policy(_) => {
                let Ok(policy) = outcome else {
                    unreachable!("policy state implies a parsed policy")
                };
                Ok((completed.unwrap().0, policy, raw))
            }
            EndpointState::Degraded { reason, .. } => Err(ProbeError::Failed {
                status,
                halted: false,
                reason: format!("{reason}; endpoint closed for a cooldown"),
            }),
            other => Err(ProbeError::Failed {
                status,
                halted: false,
                reason: format!("unexpected endpoint state after probe: {other:?}"),
            }),
        }
    }

    /// Recent sends, newest first.
    pub fn recent_sends(&self) -> Vec<SendRecord> {
        let sends = self.sends.lock().unwrap();
        sends
            .iter()
            .rev()
            .map(|s| SendRecord {
                seconds_ago: self.now().saturating_duration_since(s.at).as_secs_f64(),
                endpoint: s.endpoint.clone(),
                method: s.method.to_string(),
                url: s.url.clone(),
                outcome: s.outcome.clone(),
                ok: s.ok,
            })
            .collect()
    }

    /// Every response comes through here, as its headers land: the
    /// limiter learns from it and the send log records it.
    fn observe(
        &self,
        endpoint: &str,
        result: &Result<Answer, String>,
        handed: Option<&Handed<'_>>,
    ) -> Result<(), PolicyObservationError> {
        if let (Ok(r), Some(handed)) = (result, handed) {
            let policy = Policy::from_headers(&r.headers);
            let raw = rate_limit_snapshot(&r.headers);
            let mut limiter = self.limiter.lock().unwrap();
            let observation = limiter.heard(
                handed.id,
                endpoint,
                policy,
                raw,
                r.status.as_u16(),
                self.now(),
            );
            if let EndpointState::Policy(policy) = limiter.endpoint_state(endpoint, self.now()) {
                // Header discovery happens before body completion. Rekeying
                // the live permit and queued waiters atomically prevents the
                // stable route key and learned policy name from overlapping.
                self.gate.rekey_policy(endpoint, &policy);
            }
            return observation;
        }
        Ok(())
    }

    /// Observation is independent of status classification. Full matching
    /// headers update pacing on every landed response, while a malformed or
    /// mismatched observation becomes a protocol failure only when the HTTP
    /// response would otherwise be a clean success (D8). That failure
    /// comes back as the completed response with the failure named and its
    /// body kept (C220, a body stands), the journal naming it. `handed` is
    /// the send the transport carried, `None` for one never handed to it;
    /// its exchange ends when its body does (C219).
    #[allow(clippy::too_many_arguments)]
    async fn finish_send(
        &self,
        permit: &SendPermit,
        ticket: Ticket,
        handed: Option<Handed<'_>>,
        endpoint: &str,
        method: &'static str,
        url: &str,
        result: Result<Answer, String>,
        deadline: Instant,
        counted: bool,
        wait: Duration,
    ) -> Result<CompletedResponse, SendError> {
        let retry_after = result.as_ref().map_or(RetryAfter::Missing, |answer| {
            retry_after_from_headers(&answer.headers)
        });
        // C216: the longest restriction the answer's report shows, for
        // the closure it makes.
        let restricted = result
            .as_ref()
            .ok()
            .and_then(|answer| restricted_of(&Policy::from_headers(&answer.headers)));
        let observation = self.observe(endpoint, &result, handed.as_ref());
        let status = result.as_ref().ok().map(|answer| answer.status.as_u16());
        let session_set = result
            .as_ref()
            .is_ok_and(|answer| sets_session(&answer.headers));
        let rate = result
            .as_ref()
            .map(|answer| rate_limit_snapshot(&answer.headers))
            .unwrap_or(serde_json::Value::Null);
        let headers = result
            .as_ref()
            .ok()
            .filter(|answer| !answer.status.is_success())
            .map(|answer| response_headers_snapshot(&answer.headers))
            .unwrap_or(serde_json::Value::Null);
        let result = match result {
            Ok(answer) => {
                let status = answer.status;
                // C130: a 3xx's body echoes its target, query and all, and
                // every caller turns a non-2xx body into failure or refusal
                // text. It is drained, so the permit spans the whole
                // exchange, and replaced here, once, by where it pointed.
                let redirect = status
                    .is_redirection()
                    .then(|| redirect_evidence(&answer.headers));
                let body = self.body_by(permit, answer.body, deadline).await;
                Ok((status, body.map(|body| redirect.unwrap_or(body))))
            }
            Err(error) => Err(error),
        };
        // C219: the exchange ends with its body, or with no answer. A send
        // that brought no usable report stays counted, dated here; one
        // lost in transport may still have been counted server-side (the
        // deadline's cut after the server answered is the obvious case,
        // C161).
        drop(handed);
        // C129: decided once, here, from the status, the headers and the
        // whole body; the journal, the mark and the caller all read this.
        let verdict = verdict_of(&result, &headers);
        let classification = classify_response(
            status,
            match &result {
                Ok((_, body)) => body.is_err(),
                Err(_) => true,
            },
            observation,
            &retry_after,
            verdict.is_some_and(|verdict| verdict.block),
        );
        let protocol_failure = match &classification {
            ResponseClassification::Protocol(error) => Some(error.to_string()),
            _ => None,
        };
        let closed = self.record_completed(
            ticket,
            endpoint,
            method,
            url,
            &result,
            protocol_failure.as_deref(),
            &rate,
            &headers,
            verdict,
            &retry_after,
            restricted,
            counted,
            wait,
            session_set,
        );
        match (classification, result) {
            (ResponseClassification::Success, Ok((status, Ok(body))))
            | (ResponseClassification::Blocked, Ok((status, Ok(body))))
            | (ResponseClassification::RateLimited(_), Ok((status, Ok(body))))
            | (ResponseClassification::Http(_), Ok((status, Ok(body)))) => Ok(CompletedResponse {
                status,
                rate,
                retry_after,
                body: Ok(body),
                verdict,
                protocol: None,
                closed,
            }),
            (ResponseClassification::Blocked, Ok((status, Err(error))))
            | (ResponseClassification::RateLimited(_), Ok((status, Err(error))))
            | (ResponseClassification::Http(_), Ok((status, Err(error)))) => {
                Ok(CompletedResponse {
                    status,
                    rate,
                    retry_after,
                    body: Err(error),
                    verdict,
                    protocol: None,
                    closed,
                })
            }
            // C220: a 2xx keeps its body whatever its headers were, so a
            // token grant is installed (C131) and a GET's job gets what
            // the send spent GGG's request on; the journal above already
            // holds the failure.
            (ResponseClassification::Protocol(error), Ok((status, Ok(body)))) => {
                Ok(CompletedResponse {
                    status,
                    rate,
                    retry_after,
                    body: Ok(body),
                    verdict,
                    protocol: Some(error),
                    closed,
                })
            }
            (ResponseClassification::Network, Err(error)) => Err(SendError::Transport(error)),
            (ResponseClassification::Network, Ok((_, Err(error)))) => {
                Err(SendError::Transport(error))
            }
            (classification, result) => {
                unreachable!(
                    "classification {classification:?} disagrees with transport {result:?}"
                )
            }
        }
    }

    /// Every completed exchange — landed or not — passes through here: the
    /// rails (journal, ceiling), then the ladder (C216), which
    /// hears it as its ticket's answer, then the dashboard ring. Returns
    /// the words of each closure the answer made or closed again.
    #[allow(clippy::too_many_arguments)]
    fn record_completed(
        &self,
        ticket: Ticket,
        endpoint: &str,
        method: &'static str,
        url: &str,
        result: &Result<(http::StatusCode, Result<String, String>), String>,
        protocol_failure: Option<&str>,
        rate: &serde_json::Value,
        headers: &serde_json::Value,
        verdict: Option<Verdict>,
        retry_after: &RetryAfter,
        restricted: Option<u64>,
        counted: bool,
        wait: Duration,
        session_set: bool,
    ) -> Vec<String> {
        let (outcome, ok) = match (result, protocol_failure) {
            (_, Some(error)) => (format!("protocol failure: {error}"), false),
            (Ok((status, Err(error))), None) => {
                (format!("{status}; body transfer failure: {error}"), false)
            }
            (Ok((status, Ok(_))), None) => (status.to_string(), status.is_success()),
            (Err(error), None) => (format!("error: {error}"), false),
        };
        let path = url_path(url);
        let transport_error = result.as_ref().err().map(String::as_str);
        let status = result.as_ref().ok().map(|(status, _)| status.as_u16());
        // Recorded while the caller still holds the send's permit, so a
        // met ceiling halts every send admitted after it.
        self.rails.record(&SendReport {
            method,
            route: endpoint,
            url_path: &path,
            status,
            error: transport_error.or(protocol_failure),
            ok,
            counted,
            rate,
            headers,
            verdict,
            wait,
            session_set,
        });
        // C216: the answer, under the ladder's lock, before the permit is
        // released and before the job's row is written: a send admitted
        // after it meets what it made. The lane is read from the limiter
        // first, its lock let go: the two locks are never held together.
        let lane = self.limiter.lock().unwrap().lane(endpoint, self.now());
        let closed = self.ladder.answer(
            ticket,
            &heard_of(result, verdict, retry_after, restricted),
            &lane,
        );
        let mut sends = self.sends.lock().unwrap();
        if sends.len() >= SEND_HISTORY {
            sends.pop_front();
        }
        sends.push_back(SentAt {
            at: self.now(),
            endpoint: endpoint.to_string(),
            method,
            url: url.to_string(),
            outcome,
            ok,
        });
        closed
    }

    /// The one way to send a form POST: waits for the limiter, then sends.
    /// The limiter lock is never held across an await. Its only caller is
    /// the token request: a clean 2xx whose pacing headers are unusable
    /// comes back with its body and the failure named (C220), and its
    /// tokens are installed (C131).
    pub async fn post_form(
        &self,
        route: &str,
        url: &str,
        params: &[(&str, &str)],
        since: Instant,
        wanted: Wanted<'_>,
    ) -> Result<CompletedResponse, SendError> {
        let (permit, ticket) = self.acquire_send(route, wanted).await?;
        let wait = self.now().saturating_duration_since(since);
        let mut request = Prepared::new(http::Method::POST, url, crate::provider::USER_AGENT);
        request.form = Some(
            params
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        );
        let deadline = self.now() + REQUEST_TIMEOUT;
        let (handed, result) = self
            .carry(&permit, &ticket, route, true, request, deadline)
            .await;
        self.finish_send(
            &permit,
            ticket,
            Some(handed),
            route,
            "POST",
            url,
            result,
            deadline,
            true,
            wait,
        )
        .await
    }

    /// Bearer-authenticated GET. The dispatcher may pre-wait while the job is
    /// cancellable; this method owns the final limiter check and live permit.
    /// The token is read from `bearer` after admission and a 401 is
    /// reported to it before the permit is released (C87).
    pub async fn get_bearer(
        &self,
        route: &str,
        url: &str,
        bearer: &dyn Bearer,
        since: Instant,
        wanted: Wanted<'_>,
    ) -> Result<CompletedResponse, SendError> {
        self.admit_bearer_url(url).map_err(SendError::OffOrigin)?;
        let (permit, ticket) = self.acquire_send(route, wanted).await?;
        // A stale bearer drops the ticket, nothing sent: a trial's is an
        // answer of nothing (C216), any other counts nothing.
        let Some(token) = bearer.token() else {
            return Err(SendError::StaleBearer);
        };
        let wait = self.now().saturating_duration_since(since);
        let mut request = Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        let deadline = self.now() + REQUEST_TIMEOUT;
        // A bearer that is no header value is never handed to the
        // transport: no send, counted nowhere (C219).
        let (handed, result) = match token.authorize(&mut request.headers) {
            Ok(()) => {
                let (handed, result) = self
                    .carry(&permit, &ticket, route, true, request, deadline)
                    .await;
                (Some(handed), result)
            }
            Err(error) => (None, Err(error)),
        };
        let response = self
            .finish_send(
                &permit, ticket, handed, route, "GET", url, result, deadline, true, wait,
            )
            .await;
        // C129: a 401 Cloudflare gave in GGG's place is no rejection of
        // the bearer, as on the probe: the token GGG never judged stands.
        if let Ok(completed) = &response
            && completed.status.as_u16() == 401
            && !completed.verdict.is_some_and(|verdict| verdict.block)
        {
            bearer.rejected(&token);
        }
        response
    }

    /// Unauthenticated GET (mock-only fake data endpoints).
    /// `since` is when the send became ready (see `SendReport::wait`).
    pub async fn get(
        &self,
        route: &str,
        url: &str,
        since: Instant,
        wanted: Wanted<'_>,
    ) -> Result<CompletedResponse, SendError> {
        let (permit, ticket) = self.acquire_send(route, wanted).await?;
        let wait = self.now().saturating_duration_since(since);
        let request = Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        let deadline = self.now() + REQUEST_TIMEOUT;
        let (handed, result) = self
            .carry(&permit, &ticket, route, true, request, deadline)
            .await;
        self.finish_send(
            &permit,
            ticket,
            Some(handed),
            route,
            "GET",
            url,
            result,
            deadline,
            true,
            wait,
        )
        .await
    }
}

/// C216: what the ladder hears of one completed exchange, built here for
/// every method alike: the status that landed, `None` when nothing landed
/// and when a 2xx's body did not arrive (no answer, as `Network` is); the
/// verdict's block and Cloudflare 5xx (C129); what the `Retry-After`
/// carried; and the longest restriction its report shows.
pub(crate) fn heard_of(
    result: &Result<(http::StatusCode, Result<String, String>), String>,
    verdict: Option<Verdict>,
    retry_after: &RetryAfter,
    restricted: Option<u64>,
) -> Heard {
    let status = match result {
        Ok((status, body)) if !(status.is_success() && body.is_err()) => Some(status.as_u16()),
        _ => None,
    };
    Heard::of(
        status,
        verdict.is_some_and(|verdict| verdict.block),
        verdict.is_some_and(|verdict| verdict.unreachable),
        retry_after.carried_secs(),
        restricted,
    )
}

/// The longest restriction a parsed report shows, in seconds; `None` for
/// a report that did not parse.
pub(crate) fn restricted_of(policy: &Result<Policy, PolicyParseError>) -> Option<u64> {
    policy
        .as_ref()
        .ok()?
        .rules
        .iter()
        .flat_map(|rule| rule.state.iter())
        .map(|state| state.restricted_secs)
        .max()
}

/// C129: the verdict on a landed non-2xx, from its status, its headers (the
/// `response_headers_snapshot`) and its whole body; `None` for a 2xx or a
/// send that never landed.
fn verdict_of(
    result: &Result<(http::StatusCode, Result<String, String>), String>,
    headers: &serde_json::Value,
) -> Option<Verdict> {
    let (status, body) = result.as_ref().ok()?;
    (!status.is_success()).then(|| Verdict::of(status.as_u16(), headers, body.as_deref().ok()))
}

/// A URL's origin in words for a refusal: its serialized origin, or the
/// fact that it does not parse as one.
fn url_origin_words(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(url) => url.origin().ascii_serialization(),
        Err(_) => "a URL that does not parse".into(),
    }
}
