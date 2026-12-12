//! The choke point: the one transport (the transport crate's, C161), the
//! bearer and the session a send carries (C128, C205), the send errors and
//! the classification of a landed response, and every send's start: one
//! step under the limiter's lock (C222, [`ChokePoint::start`]) reads the
//! rails' halt, the lane, the count and the spacing, the ladder's
//! closures (C216) and whether the route is opened (C223), and the send
//! it starts is one [`Started`] value until its answer is heard
//! ([`ChokePoint::record_completed`]).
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
//! - **C20** (the probe job; retired to C223, a route's opening, its rule
//!   and reason this bullet): a route's first send in a lifetime was a
//!   visible `probe` job, one HEAD queued ahead of the route's jobs, and
//!   a probe that failed closed its route for a cooldown, so that one
//!   failed probe did not close it until a restart. HEAD probing is
//!   GGG's sanctioned pattern (N16, HEAD probes sanctioned), so the HEAD
//!   stays, as the first send of its job's own turn. HEAD has regressed
//!   server-side before (N20, HEAD carries the headers): a cooldown made
//!   such a regression a stopped route where the first GET teaches as
//!   well, and a probe job was a second kind of work for the dispatcher
//!   to order.
//! - **C223** (a route's opening): the step chooses the HEAD. A send on a
//!   route neither excused nor opened this lifetime starts as its HEAD,
//!   uncounted (N24), and a send's exchange ([`ChokePoint::exchange`])
//!   asks the step again until its own method goes: a second job meets
//!   the route opened. The HEAD's answer takes the one answer path every
//!   send takes (its report at its headers, the rails, the ladder, the
//!   bearer), and the record that frees its lane opens its route unless a
//!   block or a 401 answered it. A block or a 401 ends the exchange with
//!   the HEAD's answer, for its job to fail as a GET's would (C129, C87);
//!   any other answer, or none, leaves the job to its own send, and fails
//!   nothing. A HEAD never handed off (a halt, a cancel, a stale bearer,
//!   a bearer that is no header value) opens nothing.

use super::session::{Destinations, SiteSession};
use super::*;
#[cfg(test)]
use crate::ladder::ASK_AGAIN;
use crate::ladder::{Admit, Heard, Hold, Ladder, Ticket};
use crate::provider::Provider;

// The seam's types are this file's alone in a production build, and the one
// production transport is built here (C161; `tools/arch-check.sh` check 15).
#[cfg(test)]
pub(crate) use acquisition_transport::{Answer, Pending, Prepared, Transport};
#[cfg(not(test))]
use acquisition_transport::{Answer, Prepared, Transport};

// ---- the choke point ------------------------------------------------------

/// The bearer of an authenticated send, as the choke point sees it (C87).
/// A job learns its token before it waits for the limiter, and that wait
/// can be minutes; in the meantime another send may have carried the same
/// token to a 401. So the token is not a string handed in up front: it is
/// *read before each try at the send's step*, from the session, and the
/// session hears of a rejection *before the rejecting send ends*, so a
/// send its lane held reads the cleared token at its next try
/// (`ChokePoint::start`). A token read before a rejection landed, on
/// another lane or on its own in the instant it lands, may land 401
/// too, as a send on the wire may: nothing guards the instant.
pub trait Bearer: Send + Sync {
    /// The token this send carries, read before its step. `None`: the
    /// token it was going to carry is gone (rejected, C87), so the send
    /// does not go out — the caller refreshes and tries again.
    fn token(&self) -> Option<crate::auth::Secret>;
    /// A 401 of GGG's own landed on `token`; called before its send ends.
    fn rejected(&self, token: &crate::auth::Secret);
}

const STALE_BEARER: &str = "the bearer this send was to carry was rejected before the send started";

/// C225 — a send's turn, entered at each try at the choke point's step
/// (`ChokePoint::start`), after the bearer's token is read and before the
/// limiter's lock. An `Err` turns the send away with nothing sent: no
/// longer wanted (C25, `SendError::Cancelled`), or not now
/// (`SendError::Halted`). What it returns is held through the step and
/// dropped after it, so whoever owns the send can make its own state and
/// the step one: a job's turn holds the daemon's lock (taken before the
/// limiter's, the order every path takes), and writes the job's row
/// running when the step asks it to begin.
///
/// A predicate is a turn that only asks whether the send is wanted: a
/// login's, and a refresh's, which is its flight owner's alone (a waiter
/// on a flight called off asks again, as the owner of a fresh one if it
/// still wants the token).
pub trait Turn: Sync {
    fn enter(&self) -> Result<Box<dyn Entered + '_>, SendError>;
}

/// A turn entered ([`Turn::enter`]), held through one try at the step.
pub trait Entered {
    /// Asked inside the step, under the limiter's lock, once the lane, the
    /// spacing, the count and the closures all admit the send's own
    /// request, after the closures' file is written (C217) and before the
    /// handoff, whose instant is read after this returns: the spacing
    /// counts from the request's leaving (C222). Never asked for a route's
    /// opening HEAD, which is its lane's (C223). `false`: the start could
    /// not be recorded, and the step hands nothing off.
    fn begin(&mut self) -> bool;
}

/// The turn of a send that has no state to record.
struct Unrecorded;

impl Entered for Unrecorded {
    fn begin(&mut self) -> bool {
        true
    }
}

impl<F: Fn() -> bool + Sync> Turn for F {
    fn enter(&self) -> Result<Box<dyn Entered + '_>, SendError> {
        if self() {
            Ok(Box::new(Unrecorded))
        } else {
            Err(SendError::Cancelled)
        }
    }
}

/// The turn of a send nobody can cancel: the choke point's own tests.
pub const ALWAYS: &dyn Turn = &|| true;

/// Why a send whose start could not be recorded was turned away (C225).
const UNRECORDED: &str = "its start could not be recorded, so nothing was sent";

const CANCELLED: &str = "cancelled before it was sent";

#[derive(Debug)]
pub enum SendError {
    /// The bearer read before the step was gone (C87): nothing was sent;
    /// refresh, then try again.
    StaleBearer,
    /// The send landed no answer, or its request could not be made (a
    /// bearer that is no header value, before its step: nothing sent).
    Transport(String),
    /// Turned away at the step, not now and for this cause: the live-test
    /// rails (their ceiling), the exit, a turn that is another's first, or
    /// a start that could not be recorded (C225). Nothing was sent, and
    /// what asked is as it was.
    Halted(String),
    /// Refused before any wait: the send was to carry a bearer to a URL
    /// off the provider's API origin (C128). Nothing was sent.
    OffOrigin(String),
    /// C25: the send was no longer wanted at its turn (its job was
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
    /// The method of the send that answered: a route's opening HEAD whose
    /// answer was a block or a 401 ends its exchange (C223).
    pub method: &'static str,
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
/// of a path, so it gets one opening HEAD and one policy, and a per-tab
/// route can never turn into a HEAD per tab (the shape of the 2024
/// incident, N2).
pub struct ChokePoint {
    // Private on purpose: the transport (the transport crate's, C161)
    // privately owns the workspace's only HTTP client, so every HTTP
    // request must come through a method that consults the limiter and
    // reports the response back to it.
    transport: Box<dyn Transport>,
    /// C222: the lanes, the count and the spacing. Its lock is the step's
    /// ([`Self::start`]); the rails' and the ladder's are taken under it,
    /// never it under theirs.
    pub(super) limiter: Mutex<Limiter>,
    /// C222: told after every report and every end, the two events that
    /// free a lane, so a send its lane held tries its step again.
    freed: tokio::sync::Notify,
    sends: Mutex<VecDeque<SentAt>>,
    clock: Arc<dyn Clock>,
    rails: Arc<Rails>,
    /// C216: the closures. A send starts only at its admission
    /// ([`Ladder::admit`]), in the step of [`Self::start`], and every
    /// completed exchange answers its ticket.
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
/// fails as a transport error instead of holding its lane and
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

/// Longest uninterrupted wait inside the start's loop, so a halt that
/// happens while a task sleeps out a wait is honored within about this
/// long rather than at the end of the wait.
const HALT_POLL: Duration = Duration::from_secs(1);

/// C222: a send the step started, from its handoff ([`Limiter::hand_off`])
/// until its answer is heard: its id, its leave from the ladder, and the
/// bearer it carries. Only the step makes one ([`ChokePoint::start`]);
/// [`ChokePoint::carry`] and [`ChokePoint::body_by`] borrow it, and
/// [`ChokePoint::record_completed`] consumes it: the rails record, the
/// ladder answers, a 401 of GGG's own reaches the bearer, then the send
/// ends in the limiter, which frees its lane. Neither `Clone` nor
/// detachable; dropped, it is an answer of nothing (C161, a cut send):
/// a trial's closures stand again as long, and the send ends then.
#[must_use = "a started send is recorded, or its drop is an answer of nothing"]
pub(crate) struct Started<'a> {
    choke: &'a ChokePoint,
    id: SendId,
    route: &'a str,
    /// C223: the route's opening HEAD, uncounted (N24).
    head: bool,
    /// `None` once its answer was heard, or as its drop begins.
    ticket: Option<Ticket>,
    bearer: Option<(&'a dyn Bearer, crate::auth::Secret)>,
    /// From the send's ready instant to its start: the journal's `wait_ms`.
    wait: Duration,
    /// Its start on the clock's monotonic face: its deadline's origin.
    at: Instant,
    /// Its start on the clock's wall face: the journal's `start`.
    start: SystemTime,
    /// When its headers came, on the clock's wall face: the journal's
    /// `heard`. `None` until they come.
    heard: Option<SystemTime>,
}

impl Started<'_> {
    /// C161: the send's one deadline, [`REQUEST_TIMEOUT`] from its start.
    fn deadline(&self) -> Instant {
        self.at + REQUEST_TIMEOUT
    }
}

impl Drop for Started<'_> {
    fn drop(&mut self) {
        let Some(ticket) = self.ticket.take() else {
            return;
        };
        drop(ticket);
        let now = self.choke.now();
        // An answer of nothing opens a HEAD's route (C223).
        self.choke
            .limiter
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .end(self.id, now, true);
        self.choke.freed.notify_waiters();
    }
}

/// What a try at the step came to ([`ChokePoint::start`]).
enum Step<'a> {
    /// The send started.
    Go(Started<'a>),
    /// Its lane is busy: try again once a report or an end frees it.
    Busy,
    /// Try again after this long.
    Wait(Duration),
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
    /// its closures in memory, on the same clock, and says its news where
    /// the rails say theirs.
    #[cfg(test)]
    pub(crate) fn with_transport(
        clock: Arc<dyn Clock>,
        rails: Arc<Rails>,
        provider: &Provider,
        transport: Box<dyn Transport>,
    ) -> Self {
        let ladder = Ladder::open(None, clock.clone(), rails.news().clone());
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
            freed: tokio::sync::Notify::new(),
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
    /// place a bearer is attached, before any wait or step, so the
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
    /// the send's deadline on the clock: one cut before any answer is a
    /// transport failure in [`send_expired`]'s words, the transport's
    /// future dropped at the cut, which closes its connection. The one
    /// reader of the transport, and it takes the send the step started,
    /// as [`Self::body_by`] does: a send method the seam's table does not
    /// walk still cannot reach the transport, or read a body, with no
    /// send started (invariant 1). Its caller holds no `.await` and no I/O
    /// from the step ([`Self::start`]) to here.
    ///
    /// C205 — the one place the session is attached and heard: a send to
    /// the API origin or the token endpoint carries the session held, and
    /// its answer's headers, as they land and before its body, replace it
    /// with any GGG set. A send anywhere else neither carries nor hears
    /// one.
    async fn carry(&self, started: &Started<'_>, mut request: Prepared) -> Result<Answer, String> {
        let session = self
            .destinations
            .of_url(&request.url)
            .takes_session()
            .then_some(&self.session);
        if let Some(session) = session {
            session.stamp(&mut request.headers);
        }
        let answer = by_on(
            &*self.clock,
            started.deadline(),
            self.transport.send(request),
        )
        .await
        .unwrap_or_else(|Expired| Err(send_expired()));
        if let (Some(session), Ok(answer)) = (session, &answer) {
            session.hear(&answer.headers);
        }
        answer
    }

    /// C161 — an answer's body, bounded by the same deadline as its
    /// answer, so no second budget opens: one cut is a body failure in
    /// [`body_expired`]'s words, the status kept by the caller.
    async fn body_by(
        &self,
        started: &Started<'_>,
        body: acquisition_transport::Pending<'static, Result<String, String>>,
    ) -> Result<String, String> {
        by_on(&*self.clock, started.deadline(), body)
            .await
            .unwrap_or_else(|Expired| Err(body_expired()))
    }

    /// See `Limiter::declare_policyless`.
    pub fn declare_policyless(&self, route: &str) {
        self.limiter.lock().unwrap().declare_policyless(route);
    }

    /// See `Limiter::declare_excused`.
    pub fn declare_excused(&self, route: &str) {
        self.limiter.lock().unwrap().declare_excused(route);
    }

    /// C223: whether `route` is excused from its opening HEAD.
    pub fn excused(&self, route: &str) -> bool {
        self.limiter.lock().unwrap().excused(route)
    }

    /// C223: whether the next send on `route` would be its opening HEAD,
    /// as the step would read it now.
    pub fn head_due(&self, route: &str) -> bool {
        self.limiter.lock().unwrap().head_due(route)
    }

    /// Ask whether `route` may send now, or learn how long to wait: its
    /// lane's count and the spacing (C222), and the closures over it: a
    /// test's reading of what the step of `ChokePoint::start` would say,
    /// and no production path's.
    ///
    /// C216: a closure over the route is a wait here, for its remainder
    /// on the wall clock, so a send parked in admission waits it out too.
    #[cfg(test)]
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

    /// The key of the lane `route` is on, the dispatcher's scheduling key:
    /// its policy's state key once known (same-name policies share
    /// counters across routes, N6), else the route itself.
    pub fn serial_key(&self, route: &str) -> String {
        match self.limiter.lock().unwrap().endpoint_state(route) {
            EndpointState::Policy(name) => name,
            _ => route.to_string(),
        }
    }

    /// C222 — a send's start, the one way a request reaches the transport.
    /// Each try reads first, with no lock held, what may block or fail:
    /// the bearer's token (C87), read afresh each try, and the request
    /// `prepare` makes, authorized. Then its `turn` is entered (C225),
    /// which may take the daemon's lock and says whether the send is
    /// still wanted (C25) and whether it is its turn. Then one step under
    /// the limiter's lock: the rails' halt; [`Limiter::admit`] (its lane
    /// busy, its count's or the spacing's wait, or go); the ladder's
    /// admission (C216), which may write a trial out; the turn's
    /// [`Entered::begin`] for the send's own request, which writes a
    /// job's row running; and on go the handoff ([`Limiter::hand_off`]),
    /// its instant read after those writes, as the route's opening HEAD
    /// where a GET's route is due one ([`Limiter::head_due`], C223),
    /// uncounted (N24), the request's method then HEAD; a POST is never
    /// one. Nothing after the handoff can fail before the transport is
    /// called, so no send the step handed off is withdrawn. A busy lane waits
    /// for a report or an end, its wake enabled before the step; a wait
    /// sleeps on the clock, at most [`HALT_POLL`] at a time.
    ///
    /// A bearer that is no header value fails here, before the step: no
    /// send, counted nowhere, its words the transport failure's (C161).
    async fn start<'a>(
        &'a self,
        route: &'a str,
        since: Instant,
        turn: &dyn Turn,
        bearer: Option<&'a dyn Bearer>,
        prepare: &impl Fn() -> Prepared,
    ) -> Result<(Started<'a>, Prepared), SendError> {
        loop {
            let freed = self.freed.notified();
            let mut freed = std::pin::pin!(freed);
            freed.as_mut().enable();
            let token = match bearer {
                Some(bearer) => Some(bearer.token().ok_or(SendError::StaleBearer)?),
                None => None,
            };
            let mut request = prepare();
            if let Some(token) = &token {
                token
                    .authorize(&mut request.headers)
                    .map_err(SendError::Transport)?;
            }
            let step = {
                let mut entered = turn.enter()?;
                let mut limiter = self.limiter.lock().unwrap();
                if let Some(cause) = self.rails.halted() {
                    return Err(SendError::Halted(cause));
                }
                match limiter.admit(route, self.now()) {
                    Admission::Busy => Step::Busy,
                    Admission::Wait(wait) => Step::Wait(wait),
                    Admission::Go => match self.ladder.admit(route) {
                        Admit::Wait(wait) => Step::Wait(wait),
                        Admit::Go(ticket) => {
                            let head =
                                request.method == http::Method::GET && limiter.head_due(route);
                            if head {
                                request.method = http::Method::HEAD;
                            } else if !entered.begin() {
                                // C225: no handoff. The ticket drops here,
                                // a trial's as an answer of nothing (C217).
                                return Err(SendError::Halted(UNRECORDED.to_string()));
                            }
                            let at = self.now();
                            Step::Go(Started {
                                choke: self,
                                id: limiter.hand_off(route, !head, at),
                                route,
                                head,
                                ticket: Some(ticket),
                                bearer: bearer.zip(token),
                                wait: at.saturating_duration_since(since),
                                at,
                                start: self.wall(),
                                heard: None,
                            })
                        }
                    },
                }
            };
            match step {
                Step::Go(started) => return Ok((started, request)),
                Step::Busy => freed.await,
                Step::Wait(wait) => self.sleep(wait.min(HALT_POLL)).await,
            }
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

    /// C222: the sends started whose answer is not yet heard, on every
    /// lane: the status's `in_flight`.
    pub fn in_flight(&self) -> usize {
        self.limiter.lock().unwrap().in_flight()
    }

    pub fn policyless_endpoints(&self) -> Vec<String> {
        self.limiter.lock().unwrap().policyless_endpoints()
    }

    pub fn is_live(&self) -> bool {
        self.limiter.lock().unwrap().is_live(self.now())
    }

    pub fn endpoint_state(&self, route: &str) -> EndpointState {
        self.limiter.lock().unwrap().endpoint_state(route)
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

    /// Every response comes through here, as its headers land: the send
    /// keeps the instant for its journal line's `heard`, the limiter
    /// learns from it, and a send its lane held tries its step again, as
    /// the report may have moved a route off it (C222).
    fn observe(
        &self,
        started: &mut Started<'_>,
        result: &Result<Answer, String>,
    ) -> Result<(), PolicyObservationError> {
        let Ok(answer) = result else {
            return Ok(());
        };
        started.heard = Some(self.wall());
        let observation = self.limiter.lock().unwrap().heard(
            started.id,
            started.route,
            Policy::from_headers(&answer.headers),
            rate_limit_snapshot(&answer.headers),
            answer.status.as_u16(),
            self.now(),
        );
        self.freed.notify_waiters();
        observation
    }

    /// One send of a GET or a POST from its start to its record: `method`
    /// to `url`, its request what `prepare` makes, its bearer's token
    /// read before its step ([`Self::start`]). C223: where the step hands
    /// off the route's opening HEAD in its place, the HEAD's answer is
    /// recorded as any send's, and the step is asked again, until `method`
    /// goes, ready from the HEAD's end; but a HEAD that a block or a 401
    /// answered ends the exchange with its answer ([`keeps_unopened`]),
    /// and a cancel, a halt or a stale bearer before the next step ends it
    /// as for any send.
    #[allow(clippy::too_many_arguments)]
    async fn exchange(
        &self,
        route: &str,
        method: &'static str,
        url: &str,
        bearer: Option<&dyn Bearer>,
        since: Instant,
        turn: &dyn Turn,
        prepare: impl Fn() -> Prepared,
    ) -> Result<CompletedResponse, SendError> {
        let mut since = since;
        loop {
            let (started, request) = self.start(route, since, turn, bearer, &prepare).await?;
            let head = started.head;
            let result = self.carry(&started, request).await;
            let answer = self.finish_send(started, method, url, result).await;
            match &answer {
                Ok(response) if head && !keeps_unopened(response.status, response.verdict) => {}
                Err(SendError::Transport(_)) if head => {}
                _ => return answer,
            }
            since = self.now();
        }
    }

    /// C223: `route` opened as a headerless HEAD's answer opens it,
    /// teaching nothing and counting nothing: a test whose subject is a
    /// GET starts from here.
    #[cfg(test)]
    pub(crate) fn opened(&self, route: &str) {
        let none = Policy::parse(|_| None);
        let now = self.now();
        let _ = self.limiter.lock().unwrap().landed(
            route,
            none,
            serde_json::Value::Null,
            false,
            200,
            now,
        );
    }

    /// C223: a test's one send on `route` to `url`, the first step of a
    /// GET's exchange: the route's opening HEAD where one is due, recorded
    /// as the exchange records it, and no send after it.
    #[cfg(test)]
    pub(crate) async fn opening(
        &self,
        route: &str,
        url: &str,
        bearer: Option<&dyn Bearer>,
        since: Instant,
        turn: &dyn Turn,
    ) -> Result<CompletedResponse, SendError> {
        if bearer.is_some() {
            self.admit_bearer_url(url).map_err(SendError::OffOrigin)?;
        }
        let prepare = || Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        let (started, request) = self.start(route, since, turn, bearer, &prepare).await?;
        let result = self.carry(&started, request).await;
        self.finish_send(started, "GET", url, result).await
    }

    /// Observation is independent of status classification. Full matching
    /// headers update pacing on every landed response, while a malformed or
    /// mismatched observation becomes a protocol failure only when the HTTP
    /// response would otherwise be a clean success (D8). That failure
    /// comes back as the completed response with the failure named and its
    /// body kept (C220, a body stands), the journal naming it. The
    /// exchange ends when its body does (C219).
    async fn finish_send(
        &self,
        mut started: Started<'_>,
        method: &'static str,
        url: &str,
        result: Result<Answer, String>,
    ) -> Result<CompletedResponse, SendError> {
        let method = if started.head { "HEAD" } else { method };
        let retry_after = result.as_ref().map_or(RetryAfter::Missing, |answer| {
            retry_after_from_headers(&answer.headers)
        });
        // C216: the longest restriction the answer's report shows, for
        // the closure it makes.
        let restricted = result
            .as_ref()
            .ok()
            .and_then(|answer| restricted_of(&Policy::from_headers(&answer.headers)));
        let observation = self.observe(&mut started, &result);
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
                // text. It is drained, so the send holds its lane the whole
                // exchange, and replaced here, once, by where it pointed.
                let redirect = status
                    .is_redirection()
                    .then(|| redirect_evidence(&answer.headers));
                let body = self.body_by(&started, answer.body).await;
                Ok((status, body.map(|body| redirect.unwrap_or(body))))
            }
            Err(error) => Err(error),
        };
        // C219: the exchange ends with its body, or with no answer. A send
        // that brought no usable report stays counted, dated here; one
        // lost in transport may still have been counted server-side (the
        // deadline's cut after the server answered is the obvious case,
        // C161).
        let ended_at = self.now();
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
            started,
            method,
            url,
            &result,
            protocol_failure.as_deref(),
            &rate,
            &headers,
            verdict,
            &retry_after,
            restricted,
            session_set,
            ended_at,
        );
        match (classification, result) {
            (ResponseClassification::Success, Ok((status, Ok(body))))
            | (ResponseClassification::Blocked, Ok((status, Ok(body))))
            | (ResponseClassification::RateLimited(_), Ok((status, Ok(body))))
            | (ResponseClassification::Http(_), Ok((status, Ok(body)))) => Ok(CompletedResponse {
                method,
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
                    method,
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
                    method,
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

    /// Every completed exchange — landed or not — passes through here, and
    /// its [`Started`] send ends here, in this order: the rails (journal,
    /// ceiling); the ladder (C216), which hears it as its ticket's answer;
    /// a 401 of GGG's own told to the bearer that carried it (C87, never
    /// one Cloudflare gave in GGG's place, C129); the
    /// dashboard ring; then the send's end in the limiter at `ended`, the
    /// instant its exchange ended, which frees its lane (C222) and opens a
    /// HEAD's route unless a block or a 401 answered it (C223). So the next
    /// send on its lane meets the ceiling, the closure, the cleared token
    /// and the opened route its answer made. Returns the words of each
    /// closure the answer made or closed again.
    #[allow(clippy::too_many_arguments)]
    fn record_completed(
        &self,
        mut started: Started<'_>,
        method: &'static str,
        url: &str,
        result: &Result<(http::StatusCode, Result<String, String>), String>,
        protocol_failure: Option<&str>,
        rate: &serde_json::Value,
        headers: &serde_json::Value,
        verdict: Option<Verdict>,
        retry_after: &RetryAfter,
        restricted: Option<u64>,
        session_set: bool,
        ended: Instant,
    ) -> Vec<String> {
        let endpoint = started.route;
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
        self.rails.record(&SendReport {
            method,
            route: endpoint,
            url_path: &path,
            status,
            error: transport_error.or(protocol_failure),
            ok,
            counted: !started.head,
            rate,
            headers,
            verdict,
            start: started.start,
            heard: started.heard,
            wait: started.wait,
            session_set,
        });
        // The lane is read from the limiter first, its lock let go: the
        // ladder's lock is taken under the limiter's only in the step.
        let lane = self.limiter.lock().unwrap().lane(endpoint);
        let ticket = started
            .ticket
            .take()
            .expect("a started send is answered once");
        let closed = self.ladder.answer(
            ticket,
            &heard_of(result, verdict, retry_after, restricted),
            &lane,
        );
        if status == Some(401)
            && !verdict.is_some_and(|verdict| verdict.block)
            && let Some((bearer, token)) = &started.bearer
        {
            bearer.rejected(token);
        }
        {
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
        }
        let opens = !keeps_unopened_by(status, verdict);
        self.limiter.lock().unwrap().end(started.id, ended, opens);
        self.freed.notify_waiters();
        closed
    }

    /// The one way to send a form POST. Its only caller is the token
    /// request: a clean 2xx whose pacing headers are unusable comes back
    /// with its body and the failure named (C220), and its tokens are
    /// installed (C131).
    pub async fn post_form(
        &self,
        route: &str,
        url: &str,
        params: &[(&str, &str)],
        since: Instant,
        turn: &dyn Turn,
    ) -> Result<CompletedResponse, SendError> {
        let prepare = || {
            let mut request = Prepared::new(http::Method::POST, url, crate::provider::USER_AGENT);
            request.form = Some(
                params
                    .iter()
                    .map(|(name, value)| (name.to_string(), value.to_string()))
                    .collect(),
            );
            request
        };
        self.exchange(route, "POST", url, None, since, turn, prepare)
            .await
    }

    /// Bearer-authenticated GET. Its turn is entered at each try of the
    /// step, which decides (`ChokePoint::start`). The token is
    /// read from `bearer` before each try at the step, and a 401 is told
    /// to it before the send ends (C87).
    pub async fn get_bearer(
        &self,
        route: &str,
        url: &str,
        bearer: &dyn Bearer,
        since: Instant,
        turn: &dyn Turn,
    ) -> Result<CompletedResponse, SendError> {
        self.admit_bearer_url(url).map_err(SendError::OffOrigin)?;
        let prepare = || Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        self.exchange(route, "GET", url, Some(bearer), since, turn, prepare)
            .await
    }

    /// Unauthenticated GET (mock-only fake data endpoints).
    /// `since` is when the send became ready (see `SendReport::wait`).
    pub async fn get(
        &self,
        route: &str,
        url: &str,
        since: Instant,
        turn: &dyn Turn,
    ) -> Result<CompletedResponse, SendError> {
        let prepare = || Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        self.exchange(route, "GET", url, None, since, turn, prepare)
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

/// C223: whether a route's opening HEAD answered `status` with `verdict`
/// leaves its route unopened: a block (C129) or a 401 (C87), whose job
/// fails as a GET's would. Any other answer opens it.
fn keeps_unopened(status: http::StatusCode, verdict: Option<Verdict>) -> bool {
    keeps_unopened_by(Some(status.as_u16()), verdict)
}

/// [`keeps_unopened`] of an answer that may not have landed: none opens.
fn keeps_unopened_by(status: Option<u16>, verdict: Option<Verdict>) -> bool {
    verdict.is_some_and(|verdict| verdict.block) || status == Some(401)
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
