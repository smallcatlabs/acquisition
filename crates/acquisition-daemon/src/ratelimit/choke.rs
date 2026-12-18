//! The choke point: the one transport (the transport crate's, C161), the
//! bearer and the session a send carries (C128, C205), the send errors and
//! the classification of a landed response, and every send's start: one
//! step under the limiter's lock (C222, [`Lanes::step`]) reads the
//! rails' halt, the lane, the count and the spacing, the interlock's
//! answer (C235), the ladder's closures (C216) and whether the route is
//! opened (C223), and the send it starts is one [`Started`] value, which
//! holds the interlock's permit, until its answer is heard
//! ([`ChokePoint::record_completed`]). A job's step is taken by the
//! dispatcher's pass, which reads the job's token under the same hold
//! (C226); a refresh's and a login's by the loop over it
//! ([`ChokePoint::start`]). Both wait at a start by one wait
//! ([`ChokePoint::wait_to_start`]).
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
//!   uncounted (N24), its job waiting still, and the step is asked again
//!   for the job's own request once the HEAD has ended: a second job
//!   meets the route opened. The HEAD's answer takes the one answer path every
//!   send takes (its report at its headers, the rails, the ladder, the
//!   bearer), and the record that frees its lane opens its route unless a
//!   block or a 401 answered it. A block or a 401 is the HEAD's
//!   answer to its job, which fails as a GET's would (C129, C87);
//!   any other answer, or none, leaves the job to its own send, and fails
//!   nothing. A HEAD never handed off (a halt, a cancel, a bearer that
//!   is no header value) opens nothing.

use super::session::{Destinations, SiteSession};
use super::*;
use crate::ladder::{Admit, Heard, Hold, Ladder, Ticket};
use crate::provider::Provider;
use acquisition_pacing::interlock::{Interlock, Kind, No, Opening, Permit};
use std::ops::ControlFlow;

// The seam's types are this file's alone in a production build, and the one
// production transport is built here (C161; `tools/arch-check.sh` check 15).
#[cfg(test)]
pub(crate) use acquisition_transport::{Answer, Pending, Prepared, Transport};
#[cfg(not(test))]
use acquisition_transport::{Answer, Prepared, Transport};

// ---- the choke point ------------------------------------------------------

/// The bearer of an authenticated send, as the choke point sees it (C87):
/// who hears of a 401. The token itself is read by whoever takes the
/// send's step, as it takes it (C226: the dispatcher's pass, under the
/// daemon's lock), and travels with the send (`Started`); the session
/// hears of a rejection *before the rejecting send ends*, so the next
/// step for its account reads the cleared session. A token read before a
/// rejection landed, on another lane, may land 401 too, as a send on the
/// wire may: nothing guards the instant.
pub trait Bearer: Send + Sync {
    /// A 401 of GGG's own landed on `token`; called before its send ends.
    fn rejected(&self, token: &crate::auth::Secret);
}

/// A send nobody can cancel: the choke point's own tests.
#[cfg(test)]
pub const ALWAYS: fn() -> bool = || true;

/// Why a send whose start could not be recorded did not start (C225).
pub(crate) const UNRECORDED: &str = "its start could not be recorded, so nothing was sent";

const CANCELLED: &str = "cancelled before it was sent";

#[derive(Debug)]
pub enum SendError {
    /// The send landed no answer, or its request could not be made (a
    /// bearer that is no header value, before its step: nothing sent).
    Transport(String),
    /// Turned away at the step, not now and for this cause: the live-test
    /// rails (their ceiling) or the exit. Nothing was sent, and what
    /// asked is as it was.
    Halted(String),
    /// Refused before any wait: the send was to carry a bearer to a URL
    /// off the provider's API origin (C128). Nothing was sent.
    OffOrigin(String),
    /// C25: the send was no longer wanted at a try (the job that owned
    /// its refresh was cancelled, a newer login took its place); nothing
    /// was sent.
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

impl CompletedResponse {
    /// C223: whether this answer, a route's opening HEAD's, ends the job
    /// it was sent for: a block (C129) or a 401 (C87), which fails that
    /// job as a GET's would and leaves the route unopened. Any other
    /// answer of a HEAD's opens the route and leaves the job to its own
    /// send.
    pub(crate) fn ends_its_job(&self) -> bool {
        keeps_unopened(self.status, self.verdict)
    }
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
    /// ([`Lanes`]); the rails' and the ladder's are taken under it,
    /// never it under theirs.
    pub(super) limiter: Mutex<Limiter>,
    /// C235: the second judge of every start, told every answer and
    /// every end. Its lock is taken only under the limiter's, as the
    /// rails' and the ladder's are.
    interlock: Mutex<Interlock>,
    /// C226: told whenever a step's answer may have changed but by time
    /// passing ([`ChokePoint::tell_changed`]), so whoever waits at a
    /// start asks its step again.
    changed: tokio::sync::Notify,
    sends: Mutex<VecDeque<SentAt>>,
    clock: Arc<dyn Clock>,
    rails: Arc<Rails>,
    /// C216: the closures. A send starts only at its admission
    /// ([`Ladder::admit`]), in the step ([`Lanes::step`]), and every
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

/// C222: a send the step started, from its handoff ([`Limiter::hand_off`])
/// until its answer is heard: its id, the interlock's permit (C235), its
/// leave from the ladder, and the bearer it carries. It owns what it
/// needs (C226: the choke point, its route, its token), so it moves into
/// the task that carries it. Only
/// the step makes one ([`Lanes::step`]); [`ChokePoint::carry`] and
/// [`ChokePoint::body_by`] borrow it, and
/// [`ChokePoint::record_completed`] consumes it: the rails record, the
/// ladder answers, a 401 of GGG's own reaches the bearer, then the send
/// ends in the limiter, which frees its lane. Neither `Clone` nor
/// detachable; dropped, it is an answer of nothing (C161, a cut send):
/// a trial's closures stand again as long, and the send ends then.
#[must_use = "a started send is recorded, or its drop is an answer of nothing"]
struct Started {
    choke: Arc<ChokePoint>,
    id: SendId,
    route: String,
    /// C235: the interlock's word that it may start, and as what.
    permit: Permit,
    /// `None` once its answer was heard, or as its drop begins.
    ticket: Option<Ticket>,
    bearer: Option<(Arc<dyn Bearer>, crate::auth::Secret)>,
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

impl Started {
    /// C223: whether it is its route's opening HEAD, uncounted (N24): a
    /// send is one exactly where its permit is a probe's (C235).
    fn head(&self) -> bool {
        self.permit.kind() == Kind::Probe
    }

    /// C161: the send's one deadline, [`REQUEST_TIMEOUT`] from its start.
    fn deadline(&self) -> Instant {
        self.at + REQUEST_TIMEOUT
    }
}

impl Drop for Started {
    fn drop(&mut self) {
        let Some(ticket) = self.ticket.take() else {
            return;
        };
        drop(ticket);
        let now = self.choke.now();
        // An answer of nothing opens a HEAD's route (C223).
        use std::sync::PoisonError;
        let mut limiter = self
            .choke
            .limiter
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        limiter.end(self.id, now, true);
        let mut interlock = self
            .choke
            .interlock
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        interlock.ended(&self.permit, now);
        drop((interlock, limiter));
        self.choke.tell_changed();
    }
}

/// What a try at the step came to ([`Lanes::step`]).
pub(crate) enum Step {
    /// The send started: its request is to be carried at once.
    Go(Box<Leaving>),
    /// Its lane is busy, or a closure's trial over it is out: try again
    /// once an end frees it. A report frees no lane a send holds: the
    /// interlock keeps an open send on every lane a report has put it on
    /// (C235).
    Busy,
    /// Try again after this long.
    Wait(Duration),
    /// Not now, for this cause: the live-test rails (their ceiling), the
    /// exit, or a start that could not be recorded (C225). Nothing was
    /// sent, and what asked is as it was.
    Halted(String),
}

/// C226 — a send the step handed off, with the request it leaves as:
/// all [`Lanes::step`] gives its caller, and all that can reach the
/// transport. Its caller lets go of every lock and calls
/// [`Leaving::carry`] with no `.await`, no spawn and no I/O between
/// (invariant 1: the spacing counts from the handoff, so the transport
/// must hear of the request then). Dropped uncarried, its send is an
/// answer of nothing ([`Started`]).
#[must_use = "a send handed off is carried at once"]
pub(crate) struct Leaving {
    started: Started,
    request: Prepared,
    /// The method of the send's own request, for its journal line: a
    /// HEAD in its place says HEAD.
    method: &'static str,
    url: String,
}

impl Leaving {
    /// C223: whether this is the route's opening HEAD, sent in place of
    /// the request that asked: its job is waiting still.
    pub(crate) fn head(&self) -> bool {
        self.started.head()
    }

    /// The request given to the transport, and its send polled once,
    /// here, on the caller's thread: the transport's first poll is the
    /// handoff's own, whenever the task that carries the rest is next
    /// run. What comes back is the send from that poll on, to its
    /// record ([`ChokePoint::finish_send`]): a task awaits it. The poll
    /// takes no waker: whoever awaits [`Carried`] polls it again with
    /// its own, and it waits for no budget of the caller's task.
    pub(crate) fn carry(self) -> Carried {
        let Leaving {
            started,
            request,
            method,
            url,
        } = self;
        let choke = started.choke.clone();
        let mut send: Pin<Box<dyn Future<Output = Sent> + Send>> = Box::pin(async move {
            let result = choke.carry(&started, request).await;
            choke.finish_send(started, method, &url, result).await
        });
        let mut first = std::task::Context::from_waker(std::task::Waker::noop());
        // Outside the caller's cooperative budget: with it spent, the
        // deadline's select would answer pending before it polled the
        // transport, and the request would leave whenever its task ran.
        let polled = std::pin::pin!(tokio::task::unconstrained(send.as_mut())).poll(&mut first);
        match polled {
            std::task::Poll::Ready(sent) => Carried(Box::pin(std::future::ready(sent))),
            std::task::Poll::Pending => Carried(send),
        }
    }
}

/// What a send comes to: its completed response, or why none.
type Sent = Result<CompletedResponse, SendError>;

/// A send on the wire, polled once at its handoff ([`Leaving::carry`]):
/// the send still out, or what that poll answered.
pub(crate) struct Carried(Pin<Box<dyn Future<Output = Sent> + Send>>);

impl Future for Carried {
    type Output = Sent;

    fn poll(
        self: Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        self.get_mut().0.as_mut().poll(cx)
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
    /// its closures in memory, on the same clock, and says its news where
    /// the rails say theirs.
    #[cfg(test)]
    pub(crate) fn with_transport(
        clock: Arc<dyn Clock>,
        rails: Arc<Rails>,
        provider: &Provider,
        transport: Box<dyn Transport>,
    ) -> Arc<Self> {
        let ladder = Ladder::open(None, clock.clone(), rails.news().clone());
        Arc::new(ChokePoint::over(clock, rails, ladder, provider, transport))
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
            interlock: Mutex::new(Interlock::new(&[(TOKEN_ROUTE, Opening::NoProbe)])),
            changed: tokio::sync::Notify::new(),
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
    pub(crate) fn bearer_goes_to(&self, url: &str) -> Result<(), String> {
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
    /// from the step ([`Lanes::step`]) to here ([`Leaving::carry`]).
    ///
    /// C205 — the one place the session is attached and heard: a send to
    /// the API origin or the token endpoint carries the session held, and
    /// its answer's headers, as they land and before its body, replace it
    /// with any GGG set. A send anywhere else neither carries nor hears
    /// one.
    async fn carry(&self, started: &Started, mut request: Prepared) -> Result<Answer, String> {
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
        started: &Started,
        body: acquisition_transport::Pending<'static, Result<String, String>>,
    ) -> Result<String, String> {
        by_on(&*self.clock, started.deadline(), body)
            .await
            .unwrap_or_else(|Expired| Err(body_expired()))
    }

    /// See `Limiter::declare_policyless`. A route whose answers carry no
    /// report has nothing a HEAD could teach, so it is excused its
    /// opening HEAD as well ([`Self::declare_excused`]), and the two
    /// judges hold one table (C235, C159).
    pub fn declare_policyless(&self, route: &str) {
        let mut limiter = self.limiter.lock().unwrap();
        limiter.declare_policyless(route);
        limiter.declare_excused(route);
        let mut interlock = self.interlock.lock().unwrap();
        interlock.declare(route, Opening::Policyless);
    }

    /// See `Limiter::declare_excused`: told to the interlock too (C235).
    pub fn declare_excused(&self, route: &str) {
        let mut limiter = self.limiter.lock().unwrap();
        limiter.declare_excused(route);
        let mut interlock = self.interlock.lock().unwrap();
        interlock.declare(route, Opening::NoProbe);
    }

    /// Ask whether `route` may send now, or learn how long to wait: its
    /// lane's count and the spacing (C222), the interlock's word (C235),
    /// and the closures over it: a test's reading of what the step
    /// ([`Lanes::step`]) would say, and no production path's.
    ///
    /// C216: a closure over the route is a wait here, for its remainder
    /// on the wall clock, so a send parked in admission waits it out too.
    #[cfg(test)]
    pub fn check(&self, route: &str) -> Result<(), Duration> {
        let now = self.now();
        let limiter = self.limiter.lock().unwrap();
        let wait = limiter.wait_for(route, now);
        let kind = match limiter.head_due(route) {
            true => Kind::Probe,
            false => Kind::Counted,
        };
        let wait = wait.max(
            match self.interlock.lock().unwrap().check(route, kind, now) {
                Ok(()) => Duration::ZERO,
                Err(No::Until(until)) => until.saturating_duration_since(now),
                Err(No::WhenASendEnds) => ASK_AGAIN,
            },
        );
        drop(limiter);
        // A trial out says no time: the send asks again.
        let wait = wait.max(match self.ladder.hold(route) {
            Some(Hold::Until(left)) => left,
            Some(Hold::Trial) => crate::ladder::ASK_AGAIN,
            None => Duration::ZERO,
        });
        if wait.is_zero() { Ok(()) } else { Err(wait) }
    }

    /// One queue position's ETA on `route`, a simulation a job: the
    /// oracle the listing's one pass ([`Lanes::etas_for`]) is held
    /// to, and no production path's. `None` as there.
    #[cfg(test)]
    pub(crate) fn eta_for(&self, route: &str, ahead: u32) -> Option<Duration> {
        let (from, left) = self.estimated_from(route)?;
        Some(self.limiter.lock().unwrap().eta_for(route, ahead, from) + left)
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

    /// C226 — tell whoever waits at a start that its step's answer may
    /// have changed: a report (which may show a window room) and a
    /// send's end (which frees its lane), a
    /// trial's leave given back unsent, the exit's beginning (a halt), a
    /// job's cancel (which calls off its refresh) and a login superseded.
    /// The ceiling is met only by a send's record, before its end tells
    /// this. Time passing is the wait's own timer.
    pub(crate) fn tell_changed(&self) {
        self.changed.notify_waiters();
    }

    /// C226 — the one wait at a start: the dispatcher's and
    /// [`Self::start`]'s. `step` is asked with the wake enabled first, so
    /// nothing told between the step and the wait is lost; it ends the
    /// wait with what it breaks with, or says how long to wait, `None`
    /// where it found its lane busy. The wait ends when told
    /// ([`Self::tell_changed`]) or when that long has passed on either
    /// face of the clock ([`Clock::sleep_either`]), and the step is asked
    /// again. A wait is a hint and the step the judge: a wake that comes
    /// early costs one step and starts nothing early.
    pub(crate) async fn wait_to_start<T>(
        &self,
        mut step: impl FnMut() -> ControlFlow<T, Option<Duration>>,
    ) -> T {
        loop {
            let changed = self.changed.notified();
            let mut changed = std::pin::pin!(changed);
            changed.as_mut().enable();
            let wait = match step() {
                ControlFlow::Break(done) => return done,
                ControlFlow::Continue(wait) => wait,
            };
            let timer = async {
                match wait {
                    Some(wait) => self.clock.sleep_either(wait).await,
                    None => std::future::pending().await,
                }
            };
            tokio::select! {
                () = changed => {}
                () = timer => {}
            }
        }
    }

    /// The limiter's lock, taken: the lanes and the step ([`Lanes`]).
    pub(crate) fn lanes(self: &Arc<Self>) -> Lanes<'_> {
        Lanes {
            choke: self,
            limiter: self.limiter.lock().unwrap(),
        }
    }

    /// The loop over the step ([`Lanes::step`]) for a send that is no
    /// job's: a token refresh, a login's code exchange, a test's GET. A
    /// job's send has no loop: the dispatcher's pass takes its step
    /// (C226). Each try asks `wanted` first, with no lock held (C25: a
    /// refresh is its flight owner's alone, and a waiter on a flight
    /// called off asks again as the owner of a fresh one), makes the
    /// request `prepare` makes, authorized with `bearer`'s token, and
    /// takes the step, where `begin` records the start of the send's own
    /// request (a test's; a refresh and a login record none), and waits
    /// by the one wait ([`Self::wait_to_start`]): a halt, a cancel and a
    /// login superseded each tell it, so it leaves at once.
    ///
    /// A bearer that is no header value fails here, before the step: no
    /// send, counted nowhere, its words the transport failure's (C161).
    async fn start(
        self: &Arc<Self>,
        route: &str,
        since: Instant,
        wanted: &(impl Fn() -> bool + Sync),
        bearer: Option<&(Arc<dyn Bearer>, crate::auth::Secret)>,
        prepare: &(impl Fn() -> Prepared + Sync),
        begin: &(impl Fn() -> bool + Sync),
    ) -> Result<Leaving, SendError> {
        self.wait_to_start(|| {
            if !wanted() {
                return ControlFlow::Break(Err(SendError::Cancelled));
            }
            let mut request = prepare();
            if let Some((_, token)) = bearer
                && let Err(error) = token.authorize(&mut request.headers)
            {
                return ControlFlow::Break(Err(SendError::Transport(error)));
            }
            match self
                .lanes()
                .step(route, request, bearer.cloned(), since, begin)
            {
                Step::Go(leaving) => ControlFlow::Break(Ok(*leaving)),
                Step::Halted(cause) => ControlFlow::Break(Err(SendError::Halted(cause))),
                Step::Busy => ControlFlow::Continue(None),
                Step::Wait(wait) => ControlFlow::Continue(Some(wait)),
            }
        })
        .await
    }

    pub fn policy_statuses(&self) -> Vec<PolicyStatus> {
        self.limiter.lock().unwrap().statuses(self.now())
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
    /// and the interlock learn from it (C235), and a send that waited
    /// tries its step again, as the report may show its window room
    /// (C219).
    fn observe(
        &self,
        started: &mut Started,
        result: &Result<Answer, String>,
    ) -> Result<(), PolicyObservationError> {
        let Ok(answer) = result else {
            return Ok(());
        };
        started.heard = Some(self.wall());
        let report = Policy::from_headers(&answer.headers);
        let mut limiter = self.limiter.lock().unwrap();
        let now = self.now();
        // C235: the interlock hears the report the limiter is given, or
        // none where it did not parse, at the same instant.
        let mut interlock = self.interlock.lock().unwrap();
        interlock.heard(&started.permit, report.as_ref().ok(), now);
        drop(interlock);
        let observation = limiter.heard(
            started.id,
            &started.route,
            report,
            rate_limit_snapshot(&answer.headers),
            now,
        );
        drop(limiter);
        self.tell_changed();
        observation
    }

    /// A test's GET from its start to its record, by the loop a refresh
    /// takes ([`Self::start`]). C223: where the step hands off the
    /// route's opening HEAD in its place, the HEAD's answer is recorded
    /// as any send's, and the step is asked again, until the GET goes,
    /// ready from the HEAD's end; but a HEAD that a block or a 401
    /// answered ends the exchange with its answer
    /// ([`CompletedResponse::ends_its_job`]), and a cancel or a halt
    /// before the next step ends it as for any send. The dispatcher does
    /// the same for a job, a pass at a time (C226).
    #[cfg(test)]
    async fn exchange(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        bearer: Option<(Arc<dyn Bearer>, crate::auth::Secret)>,
        since: Instant,
        wanted: impl Fn() -> bool + Sync,
        begin: impl Fn() -> bool + Sync,
    ) -> Result<CompletedResponse, SendError> {
        let prepare = || Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        let mut since = since;
        loop {
            let leaving = self
                .start(route, since, &wanted, bearer.as_ref(), &prepare, &begin)
                .await?;
            let head = leaving.head();
            let answer = leaving.carry().await;
            match &answer {
                Ok(response) if head && !response.ends_its_job() => {}
                Err(SendError::Transport(_)) if head => {}
                _ => return answer,
            }
            since = self.now();
        }
    }

    /// C223: `route` opened as a headerless HEAD's answer opens it,
    /// teaching nothing and counting nothing: a test whose subject is a
    /// GET starts from here. To the interlock its route is one sent no
    /// HEAD first (C235), which is what such a test means by it, on
    /// every account: so `route` is a bare route, never an account's.
    #[cfg(test)]
    pub(crate) fn opened(&self, route: &str) {
        assert!(
            split_endpoint_key(route).1.is_none(),
            "a test opens a bare route: the interlock is told the route, for every account"
        );
        let none = Policy::parse(|_| None);
        let now = self.now();
        let mut limiter = self.limiter.lock().unwrap();
        let _ = limiter.observe(route, none, serde_json::Value::Null, false, now);
        let mut interlock = self.interlock.lock().unwrap();
        interlock.declare(split_endpoint_key(route).0, Opening::NoProbe);
    }

    /// `route` taught `report` as its opening HEAD answered at once would
    /// teach it, to both judges and with nothing sent: the limiter's
    /// uncounted send, and the interlock's probe, started, heard and
    /// ended now (C235). The spacing counts from it as from any start,
    /// so a test lets it pass by its own hand before its next send.
    #[cfg(test)]
    pub(crate) fn taught(
        &self,
        route: &str,
        report: Result<Policy, PolicyParseError>,
        raw: serde_json::Value,
    ) -> Result<(), PolicyObservationError> {
        let now = self.now();
        let mut limiter = self.limiter.lock().unwrap();
        let mut interlock = self.interlock.lock().unwrap();
        let permit = interlock
            .start(route, Kind::Probe, now)
            .expect("a test teaches a route where its HEAD could start");
        interlock.heard(&permit, report.as_ref().ok(), now);
        interlock.ended(&permit, now);
        limiter.observe(route, report, raw, false, now)
    }

    /// C223: a test's one send on `route` to `url`, the first step of a
    /// GET's exchange: the route's opening HEAD where one is due, recorded
    /// as the exchange records it, and no send after it.
    #[cfg(test)]
    pub(crate) async fn opening(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        bearer: Option<(Arc<dyn Bearer>, crate::auth::Secret)>,
        since: Instant,
        wanted: impl Fn() -> bool + Sync,
    ) -> Result<CompletedResponse, SendError> {
        if bearer.is_some() {
            self.bearer_goes_to(url).map_err(SendError::OffOrigin)?;
        }
        let prepare = || Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        let leaving = self
            .start(route, since, &wanted, bearer.as_ref(), &prepare, &|| true)
            .await?;
        leaving.carry().await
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
        mut started: Started,
        method: &'static str,
        url: &str,
        result: Result<Answer, String>,
    ) -> Result<CompletedResponse, SendError> {
        let method = if started.head() { "HEAD" } else { method };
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
        mut started: Started,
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
        let endpoint = started.route.clone();
        let endpoint = endpoint.as_str();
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
            counted: !started.head(),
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
        let mut limiter = self.limiter.lock().unwrap();
        limiter.end(started.id, ended, opens);
        let mut interlock = self.interlock.lock().unwrap();
        interlock.ended(&started.permit, ended);
        drop((interlock, limiter));
        self.tell_changed();
        closed
    }

    /// The one way to send a form POST. Its only caller is the token
    /// request: a clean 2xx whose pacing headers are unusable comes back
    /// with its body and the failure named (C220), and its tokens are
    /// installed (C131). `wanted` is asked before each try at the step
    /// (`Self::start`). A POST is never a route's opening HEAD, so its
    /// start is its own send's.
    pub async fn post_form(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        params: &[(&str, &str)],
        since: Instant,
        wanted: impl Fn() -> bool + Sync,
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
        let leaving = self
            .start(route, since, &wanted, None, &prepare, &|| true)
            .await?;
        leaving.carry().await
    }

    /// A test's bearer-authenticated GET through the loop a refresh
    /// takes ([`Self::exchange`]): `bearer` is the token it carries and
    /// who is told of a 401 before the send ends (C87). A job's GET is the
    /// dispatcher's ([`Lanes::get`]).
    #[cfg(test)]
    pub(crate) async fn get_bearer(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        bearer: (Arc<dyn Bearer>, crate::auth::Secret),
        since: Instant,
        wanted: impl Fn() -> bool + Sync,
    ) -> Result<CompletedResponse, SendError> {
        self.bearer_goes_to(url).map_err(SendError::OffOrigin)?;
        self.exchange(route, url, Some(bearer), since, wanted, || true)
            .await
    }

    /// A test's unauthenticated GET ([`Self::exchange`]).
    /// `since` is when the send became ready (see `SendReport::wait`).
    #[cfg(test)]
    pub(crate) async fn get(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        since: Instant,
        wanted: impl Fn() -> bool + Sync,
    ) -> Result<CompletedResponse, SendError> {
        self.exchange(route, url, None, since, wanted, || true)
            .await
    }

    /// [`Self::get`] whose own request's start is recorded by `begin`,
    /// as a job's row is written running in the step (C225).
    #[cfg(test)]
    pub(crate) async fn get_begun(
        self: &Arc<Self>,
        route: &str,
        url: &str,
        since: Instant,
        begin: impl Fn() -> bool + Sync,
    ) -> Result<CompletedResponse, SendError> {
        self.exchange(route, url, None, since, ALWAYS, begin).await
    }
}

/// C226 — the limiter's lock, held: the lanes as one reader sees them,
/// and the step taken under it ([`ChokePoint::lanes`]). The dispatcher's
/// pass holds one for the whole pass, under the daemon's lock, so each
/// job's lane, its token and its step are read under one hold; a refresh
/// and a login hold one for each try ([`ChokePoint::start`]); a job's
/// estimates and a quote hold one for their whole read, under the
/// daemon's lock, so every job they group by lane is grouped by one
/// reading. The rails' and the ladder's locks are taken under it, never
/// it under theirs.
pub(crate) struct Lanes<'a> {
    choke: &'a Arc<ChokePoint>,
    limiter: std::sync::MutexGuard<'a, Limiter>,
}

impl Lanes<'_> {
    /// The key of the lane `route` is on now ([`Limiter::lane_of`]).
    pub(crate) fn key<'b>(&'b self, route: &'b str) -> &'b str {
        self.limiter.lane_of(route)
    }

    /// C223: whether the next send on `route` would be its opening HEAD,
    /// as the step would read it now.
    pub(crate) fn head_due(&self, route: &str) -> bool {
        self.limiter.head_due(route)
    }

    /// One endpoint's quote-relevant state ([`Limiter::project`]). A
    /// closure is the quote's to say (C216): this projects the limiter
    /// alone.
    pub(crate) fn project(&self, route: &str, ahead: u32) -> ScopeProjection {
        self.limiter.project(route, ahead, self.choke.now())
    }

    /// Every queue position's ETA on `route` ([`Limiter::etas_for`]).
    /// `None` while a closure's trial over the route is out: nothing says
    /// when it is answered, nor whether its answer reopens the route, so
    /// no position has an estimate (C216).
    pub(crate) fn etas_for(&self, route: &str, count: usize) -> Option<Vec<Duration>> {
        let (from, left) = self.choke.estimated_from(route)?;
        let etas = self.limiter.etas_for(route, count, from);
        Some(etas.into_iter().map(|eta| eta + left).collect())
    }

    /// C222, C226 — a send's start, the one way a request reaches the
    /// transport: one step under the limiter's lock, with nothing in it
    /// that waits. In this order: the rails' halt; [`Limiter::admit`]
    /// (its lane busy, its count's or the spacing's wait, or go); the
    /// interlock's check (C235), whose refusal is a wait or busy and
    /// never a failure, and which stands before the ladder because a
    /// ticket the ladder gave and the interlock refused would be a trial
    /// dropped (C217); the ladder's admission (C216), which may write a
    /// trial out, and says busy while another's trial is out (its end
    /// frees the lane's waiters as any send's does); `begin` for the
    /// send's own request,
    /// which writes a job's row running (C225) and is never asked for a
    /// route's opening HEAD, which is its lane's (C223); and on go the
    /// handoff ([`Limiter::hand_off`]) and the interlock's permit
    /// ([`Interlock::start`]), their one instant read after those
    /// writes, so the spacing counts from the request's leaving. The
    /// send starts as the route's opening HEAD where a GET's route is
    /// due one ([`Limiter::head_due`]), uncounted (N24), the request's
    /// method then HEAD; a POST is never one. `request` is whole as it
    /// comes: its bearer's token read and attached by the caller under
    /// the hold it takes this step in. Nothing after the handoff can
    /// fail before the transport is called ([`Leaving::carry`]), so no
    /// send the step handed off is withdrawn.
    ///
    /// `begin` answering `false` hands nothing off: the ticket drops
    /// here, a trial's as an answer of nothing (C217), and the lane's
    /// waiters are told.
    fn step(
        &mut self,
        route: &str,
        mut request: Prepared,
        bearer: Option<(Arc<dyn Bearer>, crate::auth::Secret)>,
        since: Instant,
        begin: impl FnOnce() -> bool,
    ) -> Step {
        let choke = self.choke;
        if let Some(cause) = choke.rails.halted() {
            return Step::Halted(cause);
        }
        let now = choke.now();
        match self.limiter.admit(route, now) {
            Admission::Busy => return Step::Busy,
            Admission::Wait(wait) => return Step::Wait(wait),
            Admission::Go => {}
        }
        // C235: the interlock, held from its check to its start, so no
        // call of it falls between the two.
        let mut interlock = choke.interlock.lock().unwrap();
        let head = request.method == http::Method::GET && self.limiter.head_due(route);
        let kind = if head { Kind::Probe } else { Kind::Counted };
        match interlock.check(route, kind, now) {
            Err(No::Until(until)) => return Step::Wait(until.saturating_duration_since(now)),
            Err(No::WhenASendEnds) => return Step::Busy,
            Ok(()) => {}
        }
        match choke.ladder.admit(route) {
            Admit::Wait(wait) => Step::Wait(wait),
            Admit::Trial => Step::Busy,
            Admit::Go(ticket) => {
                let method = if request.method == http::Method::POST {
                    "POST"
                } else {
                    "GET"
                };
                if head {
                    request.method = http::Method::HEAD;
                } else if !begin() {
                    drop(ticket);
                    choke.tell_changed();
                    return Step::Halted(UNRECORDED.to_string());
                }
                let at = choke.now();
                // A broken internal invariant (C47): under this hold
                // a check that passed makes its start pass, and the
                // two judges hold one table of the routes sent no
                // HEAD. Nothing is sent.
                let permit = interlock
                    .start(route, kind, at)
                    .ok()
                    .filter(|permit| permit.kind() == kind)
                    .expect("the interlock permits, as the kind asked, the start its check passed");
                Step::Go(Box::new(Leaving {
                    started: Started {
                        choke: choke.clone(),
                        id: self.limiter.hand_off(route, !head, at),
                        route: route.to_string(),
                        permit,
                        ticket: Some(ticket),
                        bearer,
                        wait: at.saturating_duration_since(since),
                        at,
                        start: choke.wall(),
                        heard: None,
                    },
                    method,
                    url: request.url.clone(),
                    request,
                }))
            }
        }
    }

    /// C226 — the step of a job's GET to `url` on `route`, for the
    /// dispatcher's pass: `bearer` is the token the pass read under its
    /// hold of the daemon's lock, and who hears of its 401 (C87);
    /// `begin` writes the job's row running (C225). `Err` before the
    /// step, nothing sent and nothing counted: a bearer bound off the
    /// provider's API origin (C128), or one that is no header value, in
    /// the transport failure's words (C161).
    pub(crate) fn get(
        &mut self,
        route: &str,
        url: &str,
        bearer: Option<(Arc<dyn Bearer>, crate::auth::Secret)>,
        since: Instant,
        begin: impl FnOnce() -> bool,
    ) -> Result<Step, SendError> {
        let mut request = Prepared::new(http::Method::GET, url, crate::provider::USER_AGENT);
        if let Some((_, token)) = &bearer {
            self.choke
                .bearer_goes_to(url)
                .map_err(SendError::OffOrigin)?;
            token
                .authorize(&mut request.headers)
                .map_err(SendError::Transport)?;
        }
        Ok(self.step(route, request, bearer, since, begin))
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
