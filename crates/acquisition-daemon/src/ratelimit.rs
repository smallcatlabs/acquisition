//! The header-driven rate limiter and the choke point in front of it.
//! The limiter's arithmetic and the header grammar that reads a string are
//! the pacing crate's (`acquisition-pacing`), re-exported here; the choke
//! point, the clock and the readers of an HTTP header map (`policy.rs`)
//! are this module's.
//!
//! C17 (a custom limiter; retired, its rule and reason are this
//! paragraph): the rate limiter is a custom policy layer that parses
//! GGG's headers, over a simple enforcement mechanism, since GGG's
//! header-driven limits are too specific for an off-the-shelf policy; no
//! rate-limit crate stands in for it. What it promises is invariant 2's
//! (the headers are the source of truth), held by the tables of
//! `ratelimit/tests/spec.rs` and the pacing crate's simulation (C33, the
//! spec is tables and a simulation).
//!
//! Source of truth for every rule here is `docs/design/network-ground-truth.md`,
//! cited by claim number (N…/Q…/P-…). The limiter learns from GGG's
//! responses (invariant 2, C18): the last `X-Rate-Limit-*` report per
//! policy plus the sends since (C219, a lane's count). There is no local
//! token counting. The frozen C++ design
//! is a property source, not a template (C22): its properties hold here
//! with the three adaptations that entry records.
//!
//! `ChokePoint` is invariant 1 made structural: it privately owns the one
//! transport, which privately owns the workspace's only HTTP client (C161),
//! so nothing can send a request without first asking the limiter and
//! then the interlock (C235), and every response is observed by both.
//!
//! A route's first send in a lifetime is its opening HEAD (C223; N16's
//! sanctioned pattern; N24: HEADs report the policy without counting), so
//! server-side residue and other tools' hits are known before we add to
//! them. A HEAD that comes back partial (N20) opens its route all the
//! same, and its next GET teaches it when that answer reports the rate
//! limit.
//!
//! Every daemon-owned send, an API GET, a route's opening HEAD or an
//! OAuth token request (P-B/N33), starts at one step: one send in flight
//! per lane and 200 ms between any two starts (C222, invariant 1). The
//! dispatcher keeps one task per scheduling key and no global cap (C21,
//! retired to C222).
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use acquisition_protocol::status::{PolicyStatus, SendRecord};

use crate::rails::{Rails, SendReport, Verdict};

mod choke;
mod policy;
mod session;
pub(crate) use session::sets_session;
#[cfg(test)]
#[path = "ratelimit/tests/spec.rs"]
mod spec;

pub use acquisition_pacing::*;
pub use choke::*;
pub use policy::*;

/// The URL path, for logs.
pub fn url_path(url: &str) -> String {
    url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_else(|_| url.to_string())
}

/// The one source of time for the limiter, the daemon's token expiry, and
/// the send journal. Two faces on purpose: `now` is monotonic and pauses
/// while the machine sleeps; `wall` is the clock on the wall and does not.
/// Token expiry read on `now` would sleep past expiry while the machine
/// sleeps; a fake that can move the two faces apart makes that a cheap
/// test.
pub(crate) trait Clock: Send + Sync {
    fn now(&self) -> Instant;

    fn wall(&self) -> SystemTime;

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;

    /// Sleep until `deadline` on this clock's `now` face. The default
    /// reads `now` once and sleeps the remainder; a clock whose own
    /// sleep reads its now later overrides it, so the deadline stays
    /// absolute (the system clock, through tokio's `sleep_until`), and so
    /// does a clock that parks by deadline (the tests' `ParkingClock`,
    /// C158).
    fn sleep_until(&self, deadline: Instant) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        self.sleep(deadline.saturating_duration_since(self.now()))
    }

    /// C226 — sleep until `duration` has passed on either face, whichever
    /// is first: a wait at a start ([`ChokePoint::wait_to_start`]), whose
    /// step reads a closure's end on the wall and a lane's on `now`, so
    /// neither face holds a start past its time on the other. No other
    /// timer takes it: a send's deadline stepped forward with the wall
    /// would cut a send on the wire. The default sleeps on `now` in
    /// [`TICK`]s and reads both faces at each, since no wall timer can be
    /// armed; a tick takes no lock and asks no step. A wall set back is
    /// read as no time passed on it. A clock that parks by deadline
    /// overrides it (the tests' `ParkingClock`, C158).
    fn sleep_either(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let (now, wall) = (self.now(), self.wall());
        Box::pin(async move {
            loop {
                let on_now = self.now().saturating_duration_since(now);
                let on_wall = self.wall().duration_since(wall).unwrap_or_default();
                let left = duration.saturating_sub(on_now.max(on_wall));
                if left.is_zero() {
                    return;
                }
                self.sleep(left.min(TICK)).await;
            }
        })
    }

    /// `"system"` or `"manual"`: written into the journal header so a
    /// fake-clock journal can never pass for live evidence.
    fn kind(&self) -> &'static str;

    /// The tests' parking clock (C158) this is, if it is one, for a
    /// harness wait that moves it.
    #[cfg(test)]
    fn parking(&self) -> Option<&crate::testing::ParkingClock> {
        None
    }
}

/// The longest a wait at a start sleeps on `now` before it reads the wall
/// again ([`Clock::sleep_either`]): after the machine sleeps through a
/// closure's end, its trial goes within this long of waking.
const TICK: Duration = Duration::from_secs(1);

pub(crate) struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }

    fn wall(&self) -> SystemTime {
        SystemTime::now()
    }

    fn kind(&self) -> &'static str {
        "system"
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(tokio::time::sleep(duration))
    }

    /// The absolute deadline as armed: tokio's relative `sleep` reads its
    /// own now when it is built, which the default's remainder would
    /// carry past the instant the caller meant.
    fn sleep_until(&self, deadline: Instant) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(tokio::time::sleep_until(deadline.into()))
    }
}

/// A bound that expired before its future was ready ([`within_on`],
/// [`by_on`]): the daemon's own, since tokio's `Elapsed` is built only by
/// tokio.
#[derive(Debug)]
pub(crate) struct Expired;

/// C160 — every tokio timer in the daemon sleeps through its one `Clock`:
/// `future` raced against `bound` on `clock` ([`race`]). For a bound that
/// holds no daemon (the login's callback reads); a daemon's own is
/// `Daemon::within`.
pub(crate) async fn within_on<T>(
    clock: &dyn Clock,
    bound: Duration,
    future: impl Future<Output = T>,
) -> Result<T, Expired> {
    race(future, clock.sleep(bound)).await
}

/// C161 — `future` raced against the absolute `deadline` on `clock`
/// ([`race`]): a send's deadline, taken once and spent by its answer and
/// then its body, so the body has what the answer left.
pub(crate) async fn by_on<T>(
    clock: &dyn Clock,
    deadline: Instant,
    future: impl Future<Output = T>,
) -> Result<T, Expired> {
    race(future, clock.sleep_until(deadline)).await
}

/// The one race of a future against a bound's sleep, `biased` so the
/// future is polled first and one ready at its bound's instant wins, as
/// tokio's `timeout` has it. The sleep is polled outside the task's
/// cooperative budget, as tokio's `timeout` polls its timer, so a future
/// that spends the whole budget on every poll never holds an expired
/// bound back (the system clock's sleep spends that budget). The loser is
/// dropped when the race ends.
async fn race<T>(
    future: impl Future<Output = T>,
    bound: Pin<Box<dyn Future<Output = ()> + Send + '_>>,
) -> Result<T, Expired> {
    tokio::select! {
        biased;
        done = future => Ok(done),
        () = tokio::task::unconstrained(bound) => Err(Expired),
    }
}
