//! The ladder: every closure (a Cloudflare block, a 429 or a reported
//! restriction, or five sends in a row that failed), made, held and
//! ended by one type under one lock (C216), and their file (C217), whose
//! format, read and write are the store's (C243).
//!
//! A closure has a kind, the routes it is over (none: every route), an
//! end on the wall clock and a length. A closure is over a lane when it
//! names any route the limiter has on that lane at the asking, so a route
//! that joins the lane after its 429 is held with it (#601). A send starts
//! only when every closure over its lane has ended, and the first then is
//! the trial. Only the trial's answer changes a closure ([`next_secs`], the
//! one table). No verb and no person ends one.
//!
//! One send is out at a time (C222), so [`Ladder::admit`], called in the
//! choke point's step, and [`Ladder::answer`], called as that send ends,
//! take turns. A trial's closures are closed again as long, in the file
//! too, before its send starts, and one whose write fails does not start.
//! So a trial that is never answered, its daemon dead or its ticket
//! dropped, needs nothing more done: its closures stand.
//!
//! The file holds the closures and nothing else, and is written only when
//! one changes, by this ladder alone; a diagnosis reads it too, where no
//! daemon runs. An answer's write that fails is logged, and memory stands.
//! A file that cannot be read is logged and read as holding none. A lane's
//! run of failed sends (C190) is in memory, the lifetime's.
//!
//! Each closure made, closed again or ended, and each read or write of
//! the file that failed, is said as it happens, under the ladder's lock,
//! in the daemon's news ([`News`]), whose locks are innermost.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use acquisition_store::closures::{self as on_file, Closures};

use crate::news::News;
use crate::rails::iso_utc;
use crate::ratelimit::Clock;

/// C190: the sends in a row that failed, answered as failed or not at
/// all, that close a lane.
pub(crate) const RUN_TO_CLOSE: u32 = 5;
/// C216: what a closure's first length adds to what its answer asked.
pub(crate) const FLOOR: Duration = Duration::from_secs(60);
/// C216: the longest closure. A trial answered the same after it closes
/// for as long again: one trial an hour.
pub(crate) const CAP: Duration = Duration::from_secs(on_file::CAP_SECS);
/// How long a send waits before it asks again where a timer is the only
/// thing there is, and the lane a send was on when it was answered: the
/// limiter's, whose docs say each.
pub(crate) use acquisition_pacing::{ASK_AGAIN, Lane};

/// C190: what a run's closure leaves to do once its routes reopen.
pub(crate) const RELIST: &str =
    "list the league again: what was fetched just before the closure may be older than GGG's state";

/// What made a closure, and so what ends it ([`next_secs`]).
pub(crate) use acquisition_store::closures::Kind;

/// One closure, as memory holds it: the file's
/// ([`acquisition_store::closures::Closure`]), and whether its trial is
/// out. Times are unix seconds on the daemon's wall clock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Closure {
    pub(crate) kind: Kind,
    /// The endpoint keys it is over (`stash@<account id>`, C211), the
    /// routes on its lane when it was made. None: every route.
    pub(crate) routes: Vec<String>,
    /// When it last closed.
    pub(crate) since: i64,
    /// How long it lasts: its rung.
    pub(crate) secs: u64,
    /// When one send goes as its trial.
    pub(crate) until: i64,
    /// Its trial is out. This lifetime's: the file holds the closure as it
    /// stands if no answer comes.
    pub(crate) trial_out: bool,
}

impl Closure {
    /// Whether it is over `lane`: it names a route on it, or every route.
    fn over(&self, lane: &Lane) -> bool {
        self.routes.is_empty() || self.routes.iter().any(|named| lane.routes.contains(named))
    }

    /// Whether its length is the cap: its waiting work no longer holds
    /// the daemon up (C217).
    fn at_cap(&self) -> bool {
        self.secs >= CAP.as_secs()
    }

    /// How long until its end, from `now`.
    fn left(&self, now: SystemTime) -> Duration {
        (UNIX_EPOCH + Duration::from_secs(self.until.max(0) as u64))
            .duration_since(now)
            .unwrap_or(Duration::ZERO)
    }

    /// Closed from `now` for `secs`, its trial not out.
    fn close(&mut self, secs: u64, now: i64) {
        self.secs = secs.min(CAP.as_secs());
        self.since = now;
        self.until = now.saturating_add(self.secs as i64);
        self.trial_out = false;
    }

    fn scope(&self) -> String {
        if self.routes.is_empty() {
            "every route".to_string()
        } else {
            self.routes.join(", ")
        }
    }

    fn cause(&self) -> String {
        match self.kind {
            Kind::Block => "Cloudflare answered in GGG's place".to_string(),
            Kind::Limited => "GGG limited it".to_string(),
            Kind::Run => {
                format!("{RUN_TO_CLOSE} sends in a row failed (answered as failed, or not at all)")
            }
        }
    }

    fn trial_at(&self) -> String {
        iso_utc(UNIX_EPOCH + Duration::from_secs(self.until.max(0) as u64))
    }

    /// The closure as the status reports it: its facts, no words.
    pub(crate) fn status(self) -> acquisition_protocol::status::Closure {
        use acquisition_protocol::status::ClosureKind;
        acquisition_protocol::status::Closure {
            kind: match self.kind {
                Kind::Block => ClosureKind::Block,
                Kind::Limited => ClosureKind::Limited,
                Kind::Run => ClosureKind::Run,
            },
            routes: self.routes,
            since: self.since,
            secs: self.secs,
            until: self.until,
            trial_out: self.trial_out,
        }
    }

    /// The closure as it stands, for a refusal that meets it (a login's)
    /// and for the failure of the job whose answer closed it.
    pub(crate) fn words(&self) -> String {
        format!(
            "{} closed for {} s after {}; nothing is sent there until {}, when one send goes as the trial, and no verb opens it sooner{}",
            self.scope(),
            self.secs,
            self.cause(),
            self.trial_at(),
            match self.kind {
                Kind::Run => format!("; {RELIST} once it reopens"),
                Kind::Block | Kind::Limited => String::new(),
            }
        )
    }
}

/// What the failure of a job Cloudflare answered says of the closures
/// that answer made or closed again (`closed`, [`Ladder::answer`]'s): their
/// words, or, where it changed none because one already stood, that every
/// route is closed, each wait at most an hour, then its trial.
pub(crate) fn block_words(closed: &[String]) -> String {
    if closed.is_empty() {
        "every route is closed: each wait is at most an hour, then one send goes as its trial"
            .to_string()
    } else {
        closed.join("; ")
    }
}

/// The words of each closure an answer made or closed again, put after a
/// failure's own.
pub(crate) fn closed_suffix(closed: &[String]) -> String {
    closed.iter().map(|words| format!(" — {words}")).collect()
}

/// What the choke point heard for one send, as the ladder reads it: no
/// method, no route and no body. An answer may be two: a 2xx that reports
/// a restriction is `ok` and `limited`. Built by [`Heard::of`] alone, so
/// the fields agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Heard {
    /// The status that landed; `None`: no answer.
    pub(crate) status: Option<u16>,
    /// Cloudflare answered in GGG's place (C129): a 4xx that is not GGG's.
    pub(crate) block: bool,
    /// An answer of GGG's own: one that landed and is neither a block
    /// nor Cloudflare's 5xx.
    pub(crate) own: bool,
    /// A 429 of GGG's own, or a report of a restriction on any answer.
    pub(crate) limited: bool,
    /// A 2xx of GGG's own.
    pub(crate) ok: bool,
    /// C190: a 5xx, Cloudflare's too, a 4xx of GGG's own other than 401
    /// and 429, or no answer.
    pub(crate) failed: bool,
    /// What the answer asked for: its `Retry-After` or its report's
    /// restriction, the longer, and zero where neither is usable.
    pub(crate) asked: u64,
}

impl Heard {
    /// `status` is what landed, `None` for no answer, which a 2xx whose
    /// body was cut is too, its headers heard all the same; `block` and
    /// `cloudflare_5xx` are the verdict's (`Verdict::of`, its `block`
    /// and `unreachable`); `retry_after` is the seconds the header
    /// carried, and `restricted` the longest restriction its report
    /// shows, each `None` where there is none to use.
    pub(crate) fn of(
        status: Option<u16>,
        block: bool,
        cloudflare_5xx: bool,
        retry_after: Option<u64>,
        restricted: Option<u64>,
    ) -> Heard {
        let own = status.is_some() && !block && !cloudflare_5xx;
        let restricted = restricted.unwrap_or(0);
        Heard {
            status,
            block,
            own,
            limited: (own && status == Some(429)) || restricted > 0,
            ok: own && matches!(status, Some(200..300)),
            failed: match status {
                None => true,
                Some(401 | 429) => false,
                Some(400..500) => own,
                Some(500..600) => !block,
                Some(_) => false,
            },
            asked: retry_after.unwrap_or(0).max(restricted),
        }
    }

    /// No answer.
    #[cfg(test)]
    pub(crate) fn nothing() -> Heard {
        Heard::of(None, false, false, None, None)
    }

    /// The first length of a closure this answer makes: what it asked,
    /// plus the floor, at most the cap.
    pub(crate) fn first_secs(&self) -> u64 {
        self.asked
            .saturating_add(FLOOR.as_secs())
            .min(CAP.as_secs())
    }

    fn words(&self) -> String {
        match self.status {
            Some(status) => status.to_string(),
            None => "by nothing".to_string(),
        }
    }
}

/// C216, the one table: what a trial's answer leaves a closure of `kind`
/// that stood `secs`. Nothing, for it ends, or the length it closes again
/// for, which [`Closure::close`] holds to the cap.
///
/// | Kind | Ended by | Twice as long after |
/// | --- | --- | --- |
/// | a block | any answer of GGG's own | a block |
/// | limited | a 2xx reporting no restriction | a 429 of GGG's own, or a report of a restriction |
/// | a run | a 2xx | a failed answer that is an answer |
///
/// Twice as long is at least that answer's own first length. Anything else
/// closes it again as long: no answer keeps a trial's rung, so a dead
/// network is asked once a rung.
pub(crate) fn next_secs(kind: Kind, secs: u64, heard: &Heard) -> Option<u64> {
    let (ends, same) = match kind {
        Kind::Block => (heard.own, heard.block),
        Kind::Limited => (heard.ok && !heard.limited, heard.limited),
        Kind::Run => (heard.ok, heard.failed && heard.status.is_some()),
    };
    match (ends, same) {
        (true, _) => None,
        (_, true) => Some(heard.first_secs().max(secs.saturating_mul(2))),
        _ => Some(secs),
    }
}

/// What holds a send on a lane, as a read ([`Ladder::hold`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hold {
    /// A closure over it has this long to run.
    Until(Duration),
    /// A closure's trial is out: nothing says when it is answered, nor
    /// whether its answer ends the closure.
    Trial,
}

/// [`Ladder::admit`]'s answer.
pub(crate) enum Admit {
    /// The send starts now.
    Go(Ticket),
    /// Ask again after this long.
    Wait(Duration),
}

/// A send's leave to start, spent by [`Ladder::answer`]. A trial's is the
/// trial of every closure marked so; dropped unanswered, it takes the marks
/// with it, and its closures stand as [`Ladder::admit`] left them.
#[must_use = "a ticket is answered"]
pub(crate) struct Ticket {
    ladder: Arc<Ladder>,
    trial: bool,
}

impl Ticket {
    /// Whether this send is the trial of a closure.
    #[cfg(test)]
    pub(crate) fn is_trial(&self) -> bool {
        self.trial
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if self.trial {
            let mut s = self.ladder.state.lock().unwrap();
            for closure in &mut s.closures {
                closure.trial_out = false;
            }
        }
    }
}

#[derive(Debug, Default)]
struct State {
    closures: Vec<Closure>,
    /// C190: per lane key, the sends in a row that failed. The lifetime's.
    runs: HashMap<String, u32>,
    /// The last write failed, so the next failure is not said again.
    unwritten: bool,
}

impl State {
    /// An end is at most the cap from now, whatever the wall clock did
    /// since it was set, and a length at most the cap. Returns whether
    /// anything moved: the file is then written ([`Ladder::state`]).
    fn bound(&mut self, wall: SystemTime) -> bool {
        let now = wall_secs(wall);
        let mut moved = false;
        for closure in &mut self.closures {
            let held = on_file::bounded(closure.until, closure.secs, now);
            if held != (closure.until, closure.secs) {
                (closure.until, closure.secs) = held;
                moved = true;
            }
        }
        moved
    }

    fn exists(&self, kind: Kind, lane: &Lane) -> bool {
        self.closures
            .iter()
            .any(|closure| closure.kind == kind && closure.over(lane))
    }

    fn make(
        &mut self,
        kind: Kind,
        routes: Vec<String>,
        heard: &Heard,
        now: i64,
        at: &str,
        news: &News,
    ) -> String {
        let mut closure = Closure {
            kind,
            routes,
            since: now,
            secs: 0,
            until: now,
            trial_out: false,
        };
        closure.close(heard.first_secs(), now);
        let words = closure.words();
        news.error(&format!(
            "CLOSED at {at}: {words} (answered {})",
            heard.words()
        ));
        self.closures.push(closure);
        words
    }
}

/// See the module doc.
pub(crate) struct Ladder {
    /// Where the closures persist; `None` keeps them in memory alone.
    path: Option<PathBuf>,
    clock: Arc<dyn Clock>,
    state: Mutex<State>,
    /// Where each closure made, closed again or ended, and each failed
    /// read or write of the file, is said as it happens.
    news: Arc<News>,
}

impl Ladder {
    /// The ladder over the file at `path`, read once (C217). An end read
    /// is at most the cap from now.
    pub(crate) fn open(
        path: Option<PathBuf>,
        clock: Arc<dyn Clock>,
        news: Arc<News>,
    ) -> Arc<Ladder> {
        let mut state = State::default();
        match path.as_deref().map(read) {
            None | Some(Ok(None)) => {}
            Some(Ok(Some(read))) => state = read,
            Some(Err(error)) => news.error(&format!(
                "CLOSURES NOT READ at {}: {error}; read as holding none, and the next closure's write replaces the file",
                iso_utc(clock.wall())
            )),
        }
        let ladder = Ladder {
            path,
            clock,
            state: Mutex::new(state),
            news,
        };
        // The first read bounds each end, and writes what it moved.
        drop(ladder.state());
        Arc::new(ladder)
    }

    /// A ladder over no file holding `closures` as one just opened holds
    /// them: the harness's replay of a journal (C217, closures on file),
    /// which reads none of its news.
    #[cfg(test)]
    pub(crate) fn holding(closures: Vec<Closure>, clock: Arc<dyn Clock>) -> Arc<Ladder> {
        Arc::new(Ladder {
            path: None,
            news: News::scratch(clock.clone()),
            clock,
            state: Mutex::new(State {
                closures,
                ..State::default()
            }),
        })
    }

    /// The closures under their lock and the wall clock read once under
    /// it, each end bounded by that reading first ([`State::bound`]): the
    /// one way in, and the one reading a caller compares an end with, so
    /// the status, an admission and the next start read the same end, and
    /// a clock set back holds a send no longer than the cap. The file is
    /// written where an end moved, and where an earlier write failed:
    /// what memory holds and the file does not is written at the next
    /// read that can.
    fn state(&self) -> (std::sync::MutexGuard<'_, State>, SystemTime) {
        let mut s = self.state.lock().unwrap();
        let wall = self.clock.wall();
        if s.bound(wall) || s.unwritten {
            self.write_logged(&mut s);
        }
        (s, wall)
    }

    /// Whether a send on `lane` may start now, the lane read from the
    /// limiter in the step that starts it. A closure over it still running
    /// is a wait for the longest left. With none running the send is the
    /// trial of each, closed again as long before this returns; where that
    /// cannot be written they are left as they were, and it asks again.
    pub(crate) fn admit(self: &Arc<Self>, lane: &Lane) -> Admit {
        let (mut s, wall) = self.state();
        let over = || s.closures.iter().filter(|closure| closure.over(lane));
        let wait = over().map(|closure| closure.left(wall)).max();
        if let Some(wait) = wait.filter(|wait| !wait.is_zero()) {
            return Admit::Wait(wait);
        }
        let trial = wait.is_some();
        if trial {
            let before = s.closures.clone();
            for closure in s.closures.iter_mut().filter(|closure| closure.over(lane)) {
                closure.close(closure.secs, wall_secs(wall));
                closure.trial_out = true;
            }
            if !self.write_logged(&mut s) {
                s.closures = before;
                return Admit::Wait(ASK_AGAIN);
            }
        }
        Admit::Go(Ticket {
            ladder: self.clone(),
            trial,
        })
    }

    /// One send's answer: what it does to the closures it was the trial
    /// of ([`next_secs`]), to its lane's run (C190) and what it makes, as
    /// one write, done before this returns. Returns the words of each
    /// closure it made or closed again, for the failure of the job it
    /// answered.
    pub(crate) fn answer(&self, mut ticket: Ticket, heard: &Heard, lane: &Lane) -> Vec<String> {
        let trial = std::mem::take(&mut ticket.trial);
        let (mut guard, wall) = self.state();
        let (now, at) = (wall_secs(wall), iso_utc(wall));
        let s = &mut *guard;
        let before = s.closures.clone();
        let mut said = Vec::new();
        s.closures.retain_mut(|closure| {
            if !(trial && closure.trial_out) {
                return true;
            }
            let secs = next_secs(closure.kind, closure.secs, heard);
            let line = match secs {
                None => format!(
                    "REOPENED at {at}: {}, its trial answered {}{}",
                    closure.scope(),
                    heard.words(),
                    match closure.kind {
                        Kind::Run => format!("; {RELIST}"),
                        Kind::Block | Kind::Limited => String::new(),
                    }
                ),
                Some(secs) => {
                    closure.close(secs, now);
                    said.push(closure.words());
                    format!(
                        "CLOSED AGAIN at {at}: {}; its trial was answered {}",
                        closure.words(),
                        heard.words()
                    )
                }
            };
            self.news.error(&line);
            secs.is_some()
        });
        // C190: a failed answer joins its lane's run, any other answer of
        // GGG's own ends it, and a block does neither.
        let run = if heard.failed {
            let run = s.runs.entry(lane.key.clone()).or_default();
            *run = run.saturating_add(1);
            *run
        } else {
            if heard.own {
                s.runs.remove(&lane.key);
            }
            0
        };
        let makes = [
            (Kind::Block, heard.block, Vec::new()),
            (Kind::Limited, heard.limited, lane.routes.clone()),
            (Kind::Run, run >= RUN_TO_CLOSE, lane.routes.clone()),
        ];
        for (kind, made, routes) in makes {
            if made && !s.exists(kind, lane) {
                said.push(s.make(kind, routes, heard, now, &at, &self.news));
            }
        }
        if s.closures != before {
            self.write_logged(s);
        }
        said
    }

    /// What holds a send on `lane` now, for a pacing hint and an
    /// estimate: `None` when no closure does, a trial due included. A
    /// trial out over the lane comes first, whatever else has time to
    /// run: its answer may close the lane again, so nothing over it has
    /// a known end. Else the longest closure still running.
    /// [`Ladder::admit`] decides.
    pub(crate) fn hold(&self, lane: &Lane) -> Option<Hold> {
        let (s, wall) = self.state();
        let over = || s.closures.iter().filter(|closure| closure.over(lane));
        if over().any(|closure| closure.trial_out) {
            return Some(Hold::Trial);
        }
        over()
            .map(|closure| closure.left(wall))
            .max()
            .filter(|left| !left.is_zero())
            .map(Hold::Until)
    }

    /// The words of a closure over `lane` that has not ended, if one
    /// stands: what a login is refused with at its start. One that has
    /// ended refuses nothing: the next send there is its trial.
    pub(crate) fn standing(&self, lane: &Lane) -> Option<String> {
        let (s, wall) = self.state();
        s.closures
            .iter()
            .filter(|closure| closure.over(lane) && !closure.left(wall).is_zero())
            .max_by_key(|closure| closure.until)
            .map(Closure::words)
    }

    /// Whether a closure at the cap is over `lane`, its trial not out:
    /// work that waits under one does not hold the daemon up (C217). A
    /// trial out is a send on the wire, whose job holds the daemon until
    /// it is answered.
    pub(crate) fn at_cap(&self, lane: &Lane) -> bool {
        let (s, _) = self.state();
        s.closures
            .iter()
            .any(|closure| closure.over(lane) && closure.at_cap() && !closure.trial_out)
    }

    /// The closures as they stand, for the status.
    pub(crate) fn closures(&self) -> Vec<Closure> {
        self.state().0.closures.clone()
    }

    /// Where the ladder says its news: the daemon's builder holds the
    /// daemon's to it.
    pub(crate) fn news(&self) -> &Arc<News> {
        &self.news
    }

    /// Write the closures; a failure is said once until a write
    /// succeeds. Returns whether the file holds what memory does.
    fn write_logged(&self, s: &mut State) -> bool {
        let Some(path) = &self.path else {
            return true;
        };
        let file = Closures {
            closures: s
                .closures
                .iter()
                .cloned()
                .map(on_file::Closure::from)
                .collect(),
        };
        match file.write(path) {
            Ok(()) => {
                s.unwritten = false;
                true
            }
            Err(error) => {
                if !s.unwritten {
                    self.news.error(&format!(
                        "CLOSURES NOT WRITTEN at {}: {} could not be written ({error}); a trial does not start until it can be, and what a restart keeps differs from what this daemon holds",
                        iso_utc(self.clock.wall()),
                        path.display()
                    ));
                }
                s.unwritten = true;
                false
            }
        }
    }
}

/// What the file at `path` holds, as a ladder just opened holds it:
/// `None` where there is no file, an error in words where it cannot be
/// read ([`Closures::read`]).
fn read(path: &Path) -> Result<Option<State>, String> {
    let file = Closures::read(path)?;
    Ok(file.map(|file| State {
        closures: file.closures.into_iter().map(Closure::from).collect(),
        ..State::default()
    }))
}

impl From<on_file::Closure> for Closure {
    /// No trial of a closure just read is out: a trial is one lifetime's.
    fn from(on_file: on_file::Closure) -> Closure {
        let on_file::Closure {
            kind,
            routes,
            since,
            secs,
            until,
        } = on_file;
        Closure {
            kind,
            routes,
            since,
            secs,
            until,
            trial_out: false,
        }
    }
}

impl From<Closure> for on_file::Closure {
    fn from(held: Closure) -> on_file::Closure {
        let Closure {
            kind,
            routes,
            since,
            secs,
            until,
            trial_out: _,
        } = held;
        on_file::Closure {
            kind,
            routes,
            since,
            secs,
            until,
        }
    }
}

/// Unix seconds of `at`, rounded up: a closure computed from it lasts at
/// least its length.
fn wall_secs(at: SystemTime) -> i64 {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = since.as_secs() + u64::from(since.subsec_nanos() > 0);
    i64::try_from(secs).unwrap_or(i64::MAX)
}

#[cfg(test)]
#[path = "tests/ladder.rs"]
mod tests;
