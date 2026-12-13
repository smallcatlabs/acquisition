//! The crate's test support (C158, a daemon scenario's time moves by its
//! own hand or when nothing it started can run): the one test clock every
//! daemon test runs on, and the one hang ceiling, visible to the
//! daemon's tests and to the limiter's spec alike.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use crate::ratelimit::Clock;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};

/// Wall-clock origin for scenarios: 2000-01-01T00:00:00Z. Deliberately
/// synthetic so a journal written under this clock is recognizable as a
/// scenario even if someone strips the header line.
pub(crate) const MANUAL_WALL_ORIGIN: Duration = Duration::from_secs(946_684_800);

/// C158, the clock every daemon test runs on: a clock whose sleeps park,
/// moved by the door's park hook in a scenario and by the test's own hand
/// in a component test; nothing moves it by itself. `sleep`
/// and `sleep_until` park in a map ordered by deadline (then by arrival,
/// so equal deadlines wake first-come), and a sleep that ends on either
/// face (`sleep_either`) on its wall deadline as well, which a lid close
/// brings its place forward to; `advance_to(t)` wakes
/// every sleeper due by `t`, in deadline order; `advance_to_next()` moves
/// to the earliest parked deadline and wakes the sleepers due there, so
/// each sleeper wakes at its own deadline, never a summed overshoot;
/// `sleepers()` is how many are parked now (a woken or dropped sleep is
/// not). Two faces, `now` and `wall`, from [`MANUAL_WALL_ORIGIN`], its
/// journal's clock `manual`. Tokio's paused clock behind the project's
/// own trait, without `test-util` (C84).
pub(crate) struct ParkingClock {
    inner: Mutex<Parked>,
}

struct Parked {
    now: Instant,
    wall: SystemTime,
    next_id: u64,
    /// Each parked sleep by when it is due on `now`, with its wall
    /// deadline if it ends on either face.
    parked: std::collections::BTreeMap<(Instant, u64), (std::task::Waker, Option<SystemTime>)>,
    /// Each parked sleep's key in `parked`: its deadline, or the earlier
    /// instant its wall deadline falls due since a lid close.
    keys: HashMap<u64, Instant>,
    woken: HashSet<u64>,
    /// Each lid close: the wall when it closed, and for how long.
    lids: Vec<(SystemTime, Duration)>,
}

impl ParkingClock {
    pub(crate) fn new() -> Self {
        ParkingClock {
            inner: Mutex::new(Parked {
                now: Instant::now(),
                wall: SystemTime::UNIX_EPOCH + MANUAL_WALL_ORIGIN,
                next_id: 0,
                parked: Default::default(),
                keys: HashMap::new(),
                woken: HashSet::new(),
                lids: Vec::new(),
            }),
        }
    }

    /// Time passes normally by `duration`: both faces move, and every
    /// sleeper due by then wakes ([`Self::advance_to`]).
    pub(crate) fn advance(&self, duration: Duration) {
        let to = self
            .now()
            .checked_add(duration)
            .expect("bounded test deadline");
        self.advance_to(to);
    }

    /// Move both faces to `t` (never back) and wake, in deadline order,
    /// every sleeper due by `t`. Waking only schedules: a woken task runs
    /// when the test yields, and reads `now` as `t`.
    pub(crate) fn advance_to(&self, t: Instant) {
        let wakers = {
            let mut p = self.inner.lock().unwrap();
            if t > p.now {
                let by = t - p.now;
                p.now = t;
                p.wall += by;
            }
            let now = p.now;
            let mut wakers = Vec::new();
            while let Some(entry) = p.parked.first_entry() {
                if entry.key().0 > now {
                    break;
                }
                let ((_, id), (waker, _)) = entry.remove_entry();
                p.keys.remove(&id);
                p.woken.insert(id);
                wakers.push(waker);
            }
            wakers
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Move to the earliest parked deadline and wake what is due there;
    /// the deadline moved to, or `None` when nothing is parked.
    pub(crate) fn advance_to_next(&self) -> Option<Instant> {
        let next = self.next_deadline()?;
        self.advance_to(next);
        Some(next)
    }

    /// C222: a sleep no longer than the spacing (a send's start) ends: the
    /// clock moves to the next deadline if it is due within
    /// [`crate::ratelimit::SPACING`] of now, and says whether it moved. A
    /// component test that drives its clock by hand lets the spacing pass
    /// so, never a deadline, a closure or a count's wait.
    pub(crate) fn pass_spacing(&self) -> bool {
        let due = self
            .next_deadline()
            .filter(|at| *at <= self.now() + crate::ratelimit::SPACING);
        if let Some(at) = due {
            self.advance_to(at);
        }
        due.is_some()
    }

    /// How many sleeps are parked now.
    pub(crate) fn sleepers(&self) -> usize {
        self.inner.lock().unwrap().parked.len()
    }

    /// The earliest parked deadline, if any.
    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        self.inner.lock().unwrap().parked.keys().next().map(|k| k.0)
    }

    /// The lid closes: the wall clock moves, the monotonic clock does not.
    /// A sleep that ends on either face wakes if its wall deadline has
    /// passed, and is otherwise due on `now` when the wall left to it is;
    /// every other sleeper stays parked.
    pub(crate) fn laptop_sleep(&self, duration: Duration) {
        let wakers = {
            let mut p = self.inner.lock().unwrap();
            let closed = p.wall;
            p.lids.push((closed, duration));
            p.wall += duration;
            let (now, wall) = (p.now, p.wall);
            let either: Vec<_> = p
                .parked
                .iter()
                .filter_map(|(&key, &(_, by))| by.map(|by| (key, by)))
                .collect();
            let mut wakers = Vec::new();
            for ((at, id), by) in either {
                let (waker, _) = p.parked.remove(&(at, id)).expect("listed above");
                let at = due(at, Some(by), now, wall);
                if at > now {
                    p.keys.insert(id, at);
                    p.parked.insert((at, id), (waker, Some(by)));
                } else {
                    p.keys.remove(&id);
                    p.woken.insert(id);
                    wakers.push(waker);
                }
            }
            wakers
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Every lid close so far ([`Self::laptop_sleep`]), in order: the wall
    /// when it closed, and for how long. A journal's walls step over each,
    /// its instants do not.
    pub(crate) fn lid_closes(&self) -> Vec<(SystemTime, Duration)> {
        self.inner.lock().unwrap().lids.clone()
    }

    /// A sleep due at `deadline` on `now`, or at `wall` on the wall if it
    /// ends on either face.
    fn park(
        &self,
        deadline: Instant,
        wall: Option<SystemTime>,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(ParkedSleep {
            clock: self,
            deadline,
            wall,
            id: None,
        })
    }
}

/// When a sleep is due on `now`: at its deadline, or sooner where it ends
/// on either face and the wall has less left to `by`. The one rule, read
/// when a sleep first parks and at each lid close.
fn due(deadline: Instant, by: Option<SystemTime>, now: Instant, wall: SystemTime) -> Instant {
    match by {
        Some(by) => deadline.min(now + by.duration_since(wall).unwrap_or_default()),
        None => deadline,
    }
}

/// One parked sleep: registered on its first poll, ready once woken,
/// unregistered when dropped (a cancelled sleep is never counted).
struct ParkedSleep<'a> {
    clock: &'a ParkingClock,
    deadline: Instant,
    wall: Option<SystemTime>,
    id: Option<u64>,
}

impl Future for ParkedSleep<'_> {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<()> {
        let mut p = self.clock.inner.lock().unwrap();
        match self.id {
            Some(id) => {
                if p.woken.remove(&id) {
                    drop(p);
                    self.id = None;
                    return std::task::Poll::Ready(());
                }
                let at = p.keys[&id];
                p.parked.insert((at, id), (cx.waker().clone(), self.wall));
                std::task::Poll::Pending
            }
            None => {
                let at = due(self.deadline, self.wall, p.now, p.wall);
                if at <= p.now {
                    return std::task::Poll::Ready(());
                }
                let id = p.next_id;
                p.next_id += 1;
                p.keys.insert(id, at);
                p.parked.insert((at, id), (cx.waker().clone(), self.wall));
                drop(p);
                self.id = Some(id);
                std::task::Poll::Pending
            }
        }
    }
}

impl Drop for ParkedSleep<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            let mut p = self.clock.inner.lock().unwrap();
            if let Some(at) = p.keys.remove(&id) {
                p.parked.remove(&(at, id));
            }
            p.woken.remove(&id);
        }
    }
}

impl Clock for ParkingClock {
    fn now(&self) -> Instant {
        self.inner.lock().unwrap().now
    }

    fn wall(&self) -> SystemTime {
        self.inner.lock().unwrap().wall
    }

    fn kind(&self) -> &'static str {
        "manual"
    }

    fn parking(&self) -> Option<&ParkingClock> {
        Some(self)
    }

    fn sleep(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let deadline = self
            .now()
            .checked_add(duration)
            .expect("bounded test deadline");
        self.park(deadline, None)
    }

    fn sleep_until(&self, deadline: Instant) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        self.park(deadline, None)
    }

    /// Parked on both deadlines: `advance_to` wakes it on `now`, a lid
    /// close on the wall ([`Self::laptop_sleep`]).
    fn sleep_either(&self, duration: Duration) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        let (now, wall) = {
            let p = self.inner.lock().unwrap();
            (p.now, p.wall)
        };
        let deadline = now.checked_add(duration).expect("bounded test deadline");
        self.park(deadline, Some(wall + duration))
    }
}

/// The hang ceiling: how long a test waits before it calls a wait hung,
/// never a measure of the wait (C137, the deadline's contract is its
/// expiry behaviour); the process harness's ceiling.
pub(crate) const HANG: Duration = Duration::from_secs(120);
