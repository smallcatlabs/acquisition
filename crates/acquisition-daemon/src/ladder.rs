//! The ladder: every closure (a Cloudflare block, a 429 or a reported
//! restriction, or five sends in a row that failed), made, held and
//! ended by one type under one lock (C216), and their file (C217).
//!
//! A closure has a kind, the routes it is over (none: every route), an
//! end on the wall clock and a length. A send starts only when every
//! closure over its route has ended, and the first then is the trial,
//! alone in the closure's scope until it is answered. Only the trial's
//! answer changes a closure ([`step`], the one table). No verb and no
//! person ends one.
//!
//! Two calls write, and nothing else does:
//!
//! - [`Ladder::admit`] answers wait this long, or go, with a [`Ticket`]
//!   naming the closures the send is the trial of. It is called in the
//!   choke point's step, under the limiter's lock, and a send starts at
//!   its return: the caller holds no `.await` and no I/O between it and
//!   the transport's call, so only this lock orders a start and an
//!   answer.
//! - [`Ladder::answer`] takes the ticket and what was heard ([`Heard`]):
//!   what the answer ends, lengthens and makes is one write.
//!
//! A trial's ticket dropped unanswered is an answer of nothing, as a
//! crash is: its closures stand again as long. Any other ticket dropped
//! counts nothing.
//!
//! The file holds the closures and nothing else, each saying whether its
//! trial is out, and is written only when a closure or its trial changes.
//! A trial is written out before its send starts, and one whose write
//! fails does not start. An answer's write that fails is logged, and
//! memory stands. At a start, a closure whose trial the file holds out
//! stands again as long, from then; a file that cannot be read is logged
//! and read as holding none. A lane's run of failed sends (C190) is in
//! memory, the lifetime's.
//!
//! Each closure made, closed again or ended, and each read or write of
//! the file that failed, is said as it happens, under the ladder's lock,
//! in the daemon's news ([`News`]), whose locks are innermost.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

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
pub(crate) const CAP: Duration = Duration::from_secs(3600);
/// How long a send waits before it asks again where a timer is the only
/// thing there is (C226: every other wait at a start ends when told):
/// after its own trial's write failed, which nothing tells, and in a
/// window full of sends not yet answered (`window_at`), whose answers
/// come when they come. A test's reading of a lane (`ChokePoint::check`)
/// says it too while another's trial is out.
pub(crate) const ASK_AGAIN: Duration = Duration::from_secs(1);

/// C190: what a run's closure leaves to do once its routes reopen.
pub(crate) const RELIST: &str =
    "list the league again: what was fetched just before the closure may be older than GGG's state";

/// What made a closure, and so what ends it ([`step`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Kind {
    /// Cloudflare answered in GGG's place (C129). Over every route.
    Block,
    /// A 429 of GGG's own, or a report of a restriction. Over its lane.
    Limited,
    /// Five sends in a row that failed, answered as failed or not at all
    /// (C190). Over its lane.
    Run,
}

/// One closure, as memory and the file hold it. Times are unix seconds
/// on the daemon's wall clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Closure {
    pub(crate) kind: Kind,
    /// The endpoint keys it is over (`stash@<account id>`, C211), the
    /// routes on its lane when it was made. None: every route.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) routes: Vec<String>,
    /// When it last closed.
    pub(crate) since: i64,
    /// How long it lasts: its rung.
    pub(crate) secs: u64,
    /// When one send goes as its trial.
    pub(crate) until: i64,
    /// Its trial has started and is not answered.
    #[serde(default)]
    pub(crate) trial_out: bool,
}

impl Closure {
    fn over(&self, route: &str) -> bool {
        self.routes.is_empty() || self.routes.iter().any(|named| named == route)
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
    /// No answer: nothing landed, or it was not read to its end.
    pub(crate) nothing: bool,
    /// What the answer asked for: its `Retry-After` or its report's
    /// restriction, the longer, and zero where neither is usable.
    pub(crate) asked: u64,
}

impl Heard {
    /// `status` is what landed, `None` for no answer; `block` and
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
        let nothing = status.is_none();
        let block = block && !nothing;
        let own = !nothing && !block && !cloudflare_5xx;
        let class = |range: std::ops::Range<u16>| status.is_some_and(|s| range.contains(&s));
        let restricted = restricted.filter(|secs| *secs > 0);
        Heard {
            status,
            block,
            own,
            limited: (own && status == Some(429)) || restricted.is_some(),
            ok: own && class(200..300),
            failed: nothing
                || (!block && class(500..600))
                || (own && class(400..500) && !matches!(status, Some(401 | 429))),
            nothing,
            asked: retry_after.unwrap_or(0).max(restricted.unwrap_or(0)),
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

/// What a trial's answer does to its closure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// The answer its kind names: the closure is gone.
    End,
    /// The answer that made it: closed again for the longer of that
    /// answer's own first length and twice the last, at most the cap.
    Twice,
    /// Any other, or none: closed again as long.
    Again,
}

/// C216, the one table: what a trial's answer does to a closure of
/// `kind`.
///
/// | Kind | Ended by | Twice as long after |
/// | --- | --- | --- |
/// | a block | any answer of GGG's own | a block |
/// | limited | a 2xx reporting no restriction | a 429 of GGG's own, or a report of a restriction |
/// | a run | a 2xx | a failed answer that is an answer |
///
/// Anything else closes it again as long: no answer keeps a trial's
/// rung, so a dead network is asked once a rung.
pub(crate) fn step(kind: Kind, heard: &Heard) -> Step {
    let (ends, same) = match kind {
        Kind::Block => (heard.own, heard.block),
        Kind::Limited => (heard.ok && !heard.limited, heard.limited),
        Kind::Run => (heard.ok, heard.failed && !heard.nothing),
    };
    match (ends, same) {
        (_, true) => Step::Twice,
        (true, false) => Step::End,
        (false, false) => Step::Again,
    }
}

/// What a trial's answer leaves a closure of `kind` that stood `secs`
/// ([`step`]): nothing, for it ends, or the length it closes again for,
/// at most the cap.
pub(crate) fn next_secs(kind: Kind, secs: u64, heard: &Heard) -> Option<u64> {
    match step(kind, heard) {
        Step::End => None,
        Step::Twice => Some(heard.first_secs().max(secs.saturating_mul(2))),
        Step::Again => Some(secs),
    }
    .map(|secs| secs.min(CAP.as_secs()))
}

/// The lane a send was on when it was answered, read from the limiter
/// then: the key its run is counted under (`Limiter::lane_of`) and the
/// endpoint keys on it, which a closure the answer makes is over.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lane {
    pub(crate) key: String,
    pub(crate) routes: Vec<String>,
}

impl Lane {
    /// A route no report has put on a shared lane: a lane of its own.
    #[cfg(test)]
    pub(crate) fn alone(route: &str) -> Lane {
        Lane {
            key: route.to_string(),
            routes: vec![route.to_string()],
        }
    }
}

/// What holds a send on a route, as a read ([`Ladder::hold`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hold {
    /// A closure over it has this long to run.
    Until(Duration),
    /// A closure's trial is out: nothing says when it is answered, nor
    /// whether its answer ends the closure.
    Trial,
}

/// [`Ladder::admit`]'s answer.
#[derive(Debug)]
pub(crate) enum Admit {
    /// The send starts now.
    Go(Ticket),
    /// Ask again after this long.
    Wait(Duration),
    /// A closure's trial over the route is out, and every closure over
    /// it has otherwise ended: nothing says when the trial is answered,
    /// so ask again when a send ends (C226, no task polls).
    Trial,
}

/// A send's leave to start, and the closures it is the trial of. Neither
/// `Clone` nor detachable: it is spent by [`Ladder::answer`], and one
/// dropped unanswered that is a trial closes its closures again as long.
#[derive(Debug)]
#[must_use = "a ticket is answered, or its drop is an answer of nothing"]
pub(crate) struct Ticket {
    ladder: Arc<Ladder>,
    route: String,
    trial_of: Vec<u64>,
    answered: bool,
}

impl Ticket {
    /// Whether this send is the trial of a closure.
    pub(crate) fn is_trial(&self) -> bool {
        !self.trial_of.is_empty()
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        if !self.answered && self.is_trial() {
            self.ladder.unanswered(&self.trial_of);
        }
    }
}

/// The file's one format.
#[derive(Debug, Default, Serialize, Deserialize)]
struct OnFile {
    #[serde(default)]
    closures: Vec<Closure>,
}

#[derive(Debug, Default)]
struct State {
    /// The closures, by an id of this lifetime's.
    closures: BTreeMap<u64, Closure>,
    next_id: u64,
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
        let latest = wall_secs(wall).saturating_add(CAP.as_secs() as i64);
        let mut moved = false;
        for closure in self.closures.values_mut() {
            if closure.until > latest || closure.secs > CAP.as_secs() {
                closure.until = closure.until.min(latest);
                closure.secs = closure.secs.min(CAP.as_secs());
                moved = true;
            }
        }
        moved
    }

    fn exists(&self, kind: Kind, route: &str) -> bool {
        self.closures
            .values()
            .any(|closure| closure.kind == kind && closure.over(route))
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
        self.closures.insert(self.next_id, closure);
        self.next_id += 1;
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

impl std::fmt::Debug for Ladder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ladder").field("path", &self.path).finish()
    }
}

impl Ladder {
    /// The ladder over the file at `path`, read once. A closure whose
    /// trial the file holds out stands again as long, from now (C217: a
    /// crash is an answer of nothing), and an end read is at most the cap
    /// from now. A file that cannot be read is said in `news` and read as
    /// holding none.
    pub(crate) fn open(
        path: Option<PathBuf>,
        clock: Arc<dyn Clock>,
        news: Arc<News>,
    ) -> Arc<Ladder> {
        let now = wall_secs(clock.wall());
        let at = iso_utc(clock.wall());
        let mut state = State::default();
        let mut stood_again = false;
        match path.as_deref().map(read) {
            None | Some(Ok(None)) => {}
            Some(Ok(Some(file))) => {
                for mut closure in file.closures {
                    if closure.trial_out {
                        closure.close(closure.secs, now);
                        stood_again = true;
                        news.error(&format!(
                            "CLOSED AGAIN at {at}: {}; its trial was out when the last daemon ended",
                            closure.words()
                        ));
                    }
                    state.closures.insert(state.next_id, closure);
                    state.next_id += 1;
                }
            }
            Some(Err(error)) => news.error(&format!(
                "CLOSURES NOT READ at {at}: {error}; read as holding none, and the next closure's write replaces the file"
            )),
        }
        let ladder = Ladder {
            path,
            clock,
            state: Mutex::new(state),
            news,
        };
        // The first read bounds each end, and writes what it moved.
        let (mut s, _) = ladder.state();
        if stood_again {
            ladder.write_logged(&mut s);
        }
        drop(s);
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
                next_id: closures.len() as u64,
                closures: (0..).zip(closures).collect(),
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

    /// Whether a send on `route` may start now. Every closure over it
    /// must have ended with no trial out; the send is then the trial of
    /// each, written out before this returns. A closure still running is
    /// a wait for the longest left; with none running, a trial out is
    /// [`Admit::Trial`]. A trial whose write fails does not start, and
    /// asks again.
    pub(crate) fn admit(self: &Arc<Self>, route: &str) -> Admit {
        let (mut guard, wall) = self.state();
        let s = &mut *guard;
        let mut wait = Duration::ZERO;
        let mut trial_out = false;
        let mut trial_of = Vec::new();
        for (id, closure) in &mut s.closures {
            if !closure.over(route) {
                continue;
            }
            if closure.trial_out {
                trial_out = true;
            } else {
                wait = wait.max(closure.left(wall));
            }
            trial_of.push(*id);
        }
        if !wait.is_zero() {
            return Admit::Wait(wait);
        }
        if trial_out {
            return Admit::Trial;
        }
        if !trial_of.is_empty() {
            for id in &trial_of {
                if let Some(closure) = s.closures.get_mut(id) {
                    closure.trial_out = true;
                }
            }
            if !self.write_logged(s) {
                for id in &trial_of {
                    if let Some(closure) = s.closures.get_mut(id) {
                        closure.trial_out = false;
                    }
                }
                return Admit::Wait(ASK_AGAIN);
            }
        }
        Admit::Go(Ticket {
            ladder: self.clone(),
            route: route.to_string(),
            trial_of,
            answered: false,
        })
    }

    /// One send's answer: what it does to the closures it was the trial
    /// of ([`step`]), to its lane's run (C190) and what it makes, as one
    /// write, done before this returns. Returns the words of each closure
    /// it made or closed again, for the failure of the job it answered.
    pub(crate) fn answer(&self, mut ticket: Ticket, heard: &Heard, lane: &Lane) -> Vec<String> {
        ticket.answered = true;
        let route = ticket.route.as_str();
        let (mut guard, wall) = self.state();
        let (now, at) = (wall_secs(wall), iso_utc(wall));
        let s = &mut *guard;
        let mut said = Vec::new();
        let mut changed = false;
        for id in &ticket.trial_of {
            let Some(closure) = s.closures.get_mut(id) else {
                continue;
            };
            changed = true;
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
            if secs.is_none() {
                s.closures.remove(id);
            }
            self.news.error(&line);
        }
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
        let mut routes = lane.routes.clone();
        if !routes.iter().any(|named| named == route) {
            routes.push(route.to_string());
        }
        routes.sort();
        let makes = [
            (Kind::Block, heard.block, Vec::new()),
            (Kind::Limited, heard.limited, routes.clone()),
            (Kind::Run, run >= RUN_TO_CLOSE, routes),
        ];
        for (kind, made, routes) in makes {
            if made && !s.exists(kind, route) {
                said.push(s.make(kind, routes, heard, now, &at, &self.news));
                changed = true;
            }
        }
        if changed {
            self.write_logged(s);
        }
        said
    }

    /// A trial's ticket was dropped unanswered: an answer of nothing.
    /// Its closures stand again as long; nothing else is counted.
    fn unanswered(&self, trial_of: &[u64]) {
        let (mut guard, wall) = self.state();
        let (now, at) = (wall_secs(wall), iso_utc(wall));
        let s = &mut *guard;
        for id in trial_of {
            let Some(closure) = s.closures.get_mut(id) else {
                continue;
            };
            closure.close(closure.secs, now);
            let line = format!(
                "CLOSED AGAIN at {at}: {}; its trial was not answered",
                closure.words()
            );
            self.news.error(&line);
        }
        self.write_logged(s);
    }

    /// What holds a send on `route` now, for a pacing hint and an
    /// estimate: `None` when no closure does, a trial due included. A
    /// trial out over the route comes first, whatever else has time to
    /// run: its answer may close the route again, so nothing over it has
    /// a known end. Else the longest closure still running.
    /// [`Ladder::admit`] decides.
    pub(crate) fn hold(&self, route: &str) -> Option<Hold> {
        let (s, wall) = self.state();
        let over = || s.closures.values().filter(|closure| closure.over(route));
        if over().any(|closure| closure.trial_out) {
            return Some(Hold::Trial);
        }
        over()
            .map(|closure| closure.left(wall))
            .max()
            .filter(|left| !left.is_zero())
            .map(Hold::Until)
    }

    /// The words of a closure over `route` that has not ended, if one
    /// stands: what a login is refused with at its start. One that has
    /// ended refuses nothing: the next send there is its trial.
    pub(crate) fn standing(&self, route: &str) -> Option<String> {
        let (s, wall) = self.state();
        s.closures
            .values()
            .filter(|closure| closure.over(route) && !closure.left(wall).is_zero())
            .max_by_key(|closure| closure.until)
            .map(Closure::words)
    }

    /// Whether a closure at the cap is over `route`, its trial not out:
    /// work that waits under one does not hold the daemon up (C217). A
    /// trial out is a send on the wire, whose job holds the daemon until
    /// it is answered.
    pub(crate) fn at_cap(&self, route: &str) -> bool {
        let (s, _) = self.state();
        s.closures
            .values()
            .any(|closure| closure.over(route) && closure.at_cap() && !closure.trial_out)
    }

    /// The closures as they stand, for the status.
    pub(crate) fn closures(&self) -> Vec<Closure> {
        self.state().0.closures.values().cloned().collect()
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
        let file = OnFile {
            closures: s.closures.values().cloned().collect(),
        };
        let written = if file.closures.is_empty() {
            match std::fs::remove_file(path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            }
        } else {
            serde_json::to_string(&file)
                .map_err(std::io::Error::other)
                .and_then(|text| acquisition_store::world::replace_file(path, &text))
        };
        match written {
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

/// The file at `path`: `None` where there is none, an error in words
/// where it cannot be read.
fn read(path: &Path) -> Result<Option<OnFile>, String> {
    match std::fs::read_to_string(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{} could not be read ({error})", path.display())),
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|error| format!("{} is not readable ({error})", path.display())),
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
