//! One ending: a job in memory ([`Entry`]) and the one function
//! that makes it terminal ([`Daemon::end`]), held together in this module
//! so the compiler holds the rule. `Entry`'s fields are private here:
//! another module reads a job through [`Entry::info`] and the readers
//! beside it, and its outcome through [`Daemon::result_of`] alone, the
//! one reader; changes an open job only by a named transition (a start, a
//! re-queue, a priority, a cancel request, a held result), and
//! can make one terminal only by calling [`Daemon::end`], which carries
//! every duty an ending has. Adding a site that sets a terminal state or
//! an outcome by hand fails to build.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::*;

/// A job [`Daemon::end`] made terminal: its info, for the event sent
/// after the lock, and whether its row's write landed (C6).
pub(super) struct Ended {
    pub(super) info: JobInfo,
    pub(super) landed: bool,
}

/// What memory keeps of a job's outcome. A finished job's outcome stays
/// in memory only while its row is not written whole: [`Daemon::end`]
/// drops it once the row's write landed and no queue write has failed
/// this lifetime, and from then the table answers for it
/// ([`Daemon::result_of`], the one reader). A stash job's outcome holds
/// the tab's whole body, and a finished child stays in memory until its
/// tree ends: kept with it, an apply's memory would grow with every tab
/// it landed (#461).
enum Kept {
    /// Not ended: no outcome yet.
    Nothing,
    /// Ended, the outcome in memory: its row's write did not land, or a
    /// queue write failed this lifetime and a row may say less than
    /// memory (C6).
    Held(Outcome),
    /// Ended, its outcome its row's alone: the row was written whole
    /// with it, or the restore loaded the job finished from its row.
    OnDisk,
}

/// What [`Daemon::result_of`] finds for a job.
pub(super) enum JobResult {
    /// Ended: its outcome and its times (C165), boxed, as the other
    /// answers carry nothing.
    Ended(Box<(Outcome, JobTimes)>),
    /// Not ended, in this state.
    Open(JobState),
    /// Not in memory, and no outcome in the table: no job, as a client
    /// hears it.
    Unknown,
}

/// One job in memory. Its params are `info.params`, the one copy (C7,
/// they travel on `JobInfo` as submitted).
pub(super) struct Entry {
    info: JobInfo,
    outcome: Kept,
    cancel_requested: bool,
    /// When a pass first took this job as its lane's first waiting job
    /// and could not start its send: the origin of that send's journaled
    /// wait. In memory alone, and none once a send of its has left.
    ready: Option<Instant>,
    /// A parent's own result, held back until its descendants finish. Set
    /// means "running, waiting on children, with no active dispatcher task".
    deferred: Option<Outcome>,
    /// C227: a stash job the store must be asked about before its send:
    /// every one when it is made, whoever queued it and from a row too,
    /// when a landing could have changed its answer, and when a 429
    /// puts it back to waiting. The pass takes none for its send; in
    /// memory alone, so a restored row is judged again.
    unjudged: bool,
    /// A test's outcomes with no JSON form ([`Entry::unwritable`]): no
    /// outcome a job makes lacks one, so a test marks one.
    #[cfg(test)]
    unwritable: bool,
}

impl Entry {
    /// A job as submitted: waiting, nothing held, no cancel asked.
    pub(super) fn waiting(info: JobInfo) -> Entry {
        Entry {
            unjudged: info.kind == "stash",
            info,
            outcome: Kept::Nothing,
            cancel_requested: false,
            ready: None,
            deferred: None,
            #[cfg(test)]
            unwritable: false,
        }
    }

    /// C227: whether the store has yet to be asked about this stash job.
    pub(super) fn unjudged(&self) -> bool {
        self.unjudged
    }

    /// C227: the store is being asked about this job as it is now.
    pub(super) fn judged(&mut self) {
        self.unjudged = false;
    }

    /// C227: what the store said of this stash job may no longer hold.
    pub(super) fn unjudge(&mut self) {
        self.unjudged = self.info.kind == "stash";
    }

    /// A test's job in a given state, holding no outcome: a fixture,
    /// never an ending (no stamp, no write, no eviction, no event).
    #[cfg(test)]
    pub(super) fn fixture(info: JobInfo) -> Entry {
        Entry::waiting(info)
    }

    /// A test's mark: this job's outcomes, its own and a held one, have
    /// no JSON form: the converter its row's write uses
    /// ([`Entry::to_json`]) answers an error for them, so the write fails
    /// before the table is reached.
    #[cfg(test)]
    pub(super) fn unwritable(&mut self) {
        self.unwritable = true;
    }

    /// Whether memory holds its outcome, for a test of what memory keeps.
    #[cfg(test)]
    pub(super) fn holds_outcome(&self) -> bool {
        matches!(self.outcome, Kept::Held(_))
    }

    /// The job as a client reads it.
    pub(super) fn info(&self) -> &JobInfo {
        &self.info
    }

    /// When this job was first ready for the send a pass is now trying
    /// to start, `now` where this is that pass.
    pub(super) fn ready_since(&mut self, now: Instant) -> Instant {
        *self.ready.get_or_insert(now)
    }

    /// A send of its has left: its next is ready when a pass next takes
    /// it.
    pub(super) fn left(&mut self) {
        self.ready = None;
    }

    /// Whether a cancel was asked of it while it ran.
    pub(super) fn cancel_requested(&self) -> bool {
        self.cancel_requested
    }

    /// A parent's result, held until its descendants finish.
    pub(super) fn deferred(&self) -> Option<&Outcome> {
        self.deferred.as_ref()
    }

    /// C165: the job's transition into running, the one place a start is
    /// set: its first, kept by a 429's re-queue and a restart. A record
    /// that never had one (a running row of schema v1, a parent restored
    /// still running) keeps none: a persist is no start.
    pub(super) fn start(&mut self, now: i64) {
        self.info.state = JobState::Running;
        self.info.times.started_at.get_or_insert(now);
    }

    /// A start the queue could not write, undone: back to waiting, with
    /// the start it had before (C165), so no start that did not happen
    /// is kept.
    pub(super) fn revert_start(&mut self, started_at: Option<i64>) {
        self.info.state = JobState::Waiting;
        self.info.times.started_at = started_at;
    }

    /// P-A: a 429 recovered from: back to waiting behind the limiter's
    /// hold, its retry counted.
    pub(super) fn requeue_429(&mut self) {
        self.info.retries += 1;
        self.info.state = JobState::Waiting;
        // C227: a landing passed it over while its request was out
        self.unjudge();
    }

    /// C6: a job that sends nothing, found running at a start, re-queued
    /// to run again (C225).
    pub(super) fn requeue(&mut self) {
        self.info.state = JobState::Waiting;
    }

    /// Its priority, changed while it waits.
    pub(super) fn set_priority(&mut self, priority: Priority) {
        self.info.priority = priority;
    }

    /// A cancel asked of it while it runs, honoured at its end.
    pub(super) fn request_cancel(&mut self) {
        self.cancel_requested = true;
    }

    /// A parent's own result, held until its descendants finish; or, with
    /// `None`, the held result dropped.
    pub(super) fn hold(&mut self, deferred: Option<Outcome>) {
        self.deferred = deferred;
    }

    /// The held result, taken as the parent concludes.
    pub(super) fn take_deferred(&mut self) -> Option<Outcome> {
        self.deferred.take()
    }

    /// C165: the finish this state makes true, set once when the job is
    /// terminal and never moved after. [`Entry::row`] calls it before
    /// every row it gives, so memory and the row agree. The submission is
    /// set at submit, the start by [`Self::start`].
    pub(super) fn stamp(&mut self, now: i64) {
        if self.info.state.is_terminal() {
            self.info.times.finished_at.get_or_insert(now);
        }
    }

    /// The row `daemon.db` holds for this job (C6): `JobInfo` column for
    /// column plus the fields a restart needs. `eta_seconds` is a
    /// prediction, never stored. An outcome with no JSON form is an
    /// error, which [`Daemon::persist`] takes for a failed write: a row
    /// written without it would be called landed, and the outcome then
    /// dropped from memory with no copy anywhere.
    ///
    /// `None` for a job whose outcome is on disk alone, nothing of it
    /// changed: it has ended, its row is its record, and a row from
    /// memory would replace the stored outcome with none
    /// ([`Daemon::persist`] writes nothing for it). Any other is stamped
    /// first ([`Entry::stamp`]).
    pub(super) fn row(&mut self, now: i64) -> Option<Result<JobRow, serde_json::Error>> {
        if matches!(self.outcome, Kept::OnDisk) {
            return None;
        }
        self.stamp(now);
        Some(self.stamped_row(now))
    }

    /// [`Entry::row`]'s row once the job is stamped, its outcome the one
    /// memory holds, if any.
    fn stamped_row(&self, now: i64) -> Result<JobRow, serde_json::Error> {
        let json = |o: &Outcome| self.to_json(o);
        let outcome = match &self.outcome {
            Kept::Held(outcome) => Some(json(outcome)?),
            Kept::Nothing | Kept::OnDisk => None,
        };
        Ok(JobRow {
            id: self.info.id,
            kind: self.info.kind.clone(),
            state: self.info.state.to_string(),
            priority: self.info.priority,
            submitted_by: self.info.submitted_by.clone(),
            parent: self.info.parent,
            retries: self.info.retries,
            account: self.info.account.clone(),
            params: self.info.params.clone(),
            outcome,
            deferred: self.deferred.as_ref().map(json).transpose()?,
            cancel_requested: self.cancel_requested,
            submitted_at: self.info.times.submitted_at.unwrap_or(now),
            updated_at: now,
            started_at: self.info.times.started_at,
            finished_at: self.info.times.finished_at,
        })
    }

    /// An outcome's JSON form for this job's row: `serde_json`'s, or under
    /// a test's mark ([`Entry::unwritable`]) the error a value with no
    /// JSON form gives, in its place.
    fn to_json(&self, outcome: &Outcome) -> Result<Value, serde_json::Error> {
        #[cfg(test)]
        if self.unwritable {
            return Err(serde::ser::Error::custom(
                "a test's outcome with no JSON form",
            ));
        }
        serde_json::to_value(outcome)
    }

    /// [`Entry::from_row`], a state word this daemon does not know, or an
    /// open row of a kind it does not know (`known_kind`), refused rather
    /// than read as no row (C47).
    pub(super) fn from_row_read(row: JobRow) -> Result<Option<(Entry, Option<Outcome>)>, Refusal> {
        match job_state(&row.state) {
            Some(state) if !state.is_terminal() && !known_kind(&row.kind) => {
                Err(Refusal::unknown_kind(row.id, &row.kind))
            }
            Some(_) => Ok(Entry::from_row(row)),
            None => Err(Refusal::unknown_state(row.id, &row.state)),
        }
    }

    /// A row as an entry, and beside it the row's outcome as this build
    /// reads it: `None` where the row holds none or one that no longer
    /// reads. What a restart does with `running` (re-queue), with a kind
    /// it does not run, and with the outcome, is decided by the caller;
    /// this is the plain mapping. The entry keeps no outcome: a finished row's is on
    /// disk, which is where it was read from. A held result (`deferred`)
    /// is kept only on a running row, the one state this daemon writes
    /// one in (`conclude`, and the restore's holds), and dropped from any
    /// other: a held result on a running job is what tells a cancel that
    /// no worker owns it, and what lets `maybe_finish_parent` finish a
    /// parent, so a row must not claim it for a job the dispatcher may
    /// pick or one that has ended (C47: a row is input).
    pub(super) fn from_row(row: JobRow) -> Option<(Entry, Option<Outcome>)> {
        let state = job_state(&row.state)?;
        let outcome = |v: Option<Value>| v.and_then(|v| serde_json::from_value(v).ok());
        let stored = outcome(row.outcome);
        let kept = if state.is_terminal() {
            Kept::OnDisk
        } else {
            Kept::Nothing
        };
        let entry = Entry {
            unjudged: row.kind == "stash",
            info: JobInfo {
                id: row.id,
                kind: row.kind,
                state,
                priority: row.priority,
                submitted_by: row.submitted_by,
                eta_seconds: None,
                parent: row.parent,
                retries: row.retries,
                account: row.account,
                params: row.params,
                times: JobTimes {
                    submitted_at: Some(row.submitted_at),
                    started_at: row.started_at,
                    finished_at: row.finished_at,
                    ..JobTimes::default()
                },
            },
            outcome: kept,
            cancel_requested: row.cancel_requested,
            ready: None,
            deferred: if state == JobState::Running {
                outcome(row.deferred)
            } else {
                None
            },
            #[cfg(test)]
            unwritable: false,
        };
        Some((entry, stored))
    }
}

impl Daemon {
    /// The one ending, the only code that makes a job terminal.
    /// Under `shared`, in order: a pending cancel is arbitrated (if
    /// `cancel` set the flag at any point before this, including between a
    /// caller computing `outcome` and the lock, the job ends `Cancelled`,
    /// never with the stale outcome; work already sent may have landed
    /// regardless, since sends are committed once dispatched); the state
    /// and the outcome are set; activity is stamped (C3:
    /// under the lock the idle verdict reads it under, by the signature,
    /// so no verdict sees the job ended with the hour spent); the row is
    /// written, and whether it landed is returned (C6); the outcome leaves
    /// memory when the write landed and no queue write has failed this
    /// lifetime (`queue_failed`, the guard `evict_tree` reads), and
    /// otherwise stays, memory answering for it ([`Kept`]); the concluded
    /// tree leaves memory (`evict_tree`). What must happen after the lock,
    /// the event and the parent's tally (C23), is returned for the caller
    /// ([`Self::after_end`]). `None` for a job memory does not hold, and
    /// for one that has ended: a second end changes nothing, its first
    /// outcome and its row standing as they are, nothing written and
    /// nothing returned to tell, and the log and the dashboard's recent
    /// errors say so. It is no panic: a queue row is the next lifetime's
    /// input, and no row may end the process (C47).
    pub(super) fn end(&self, s: &mut Shared, id: JobId, outcome: Outcome) -> Option<Ended> {
        let entry = s.jobs.get_mut(&id)?;
        let state_of = |outcome: &Outcome| match outcome {
            Outcome::Success { .. } => JobState::Done,
            Outcome::Failure { .. } => JobState::Failed,
            Outcome::Cancelled => JobState::Cancelled,
        };
        if entry.info.state.is_terminal() {
            let message = format!(
                "job {id} has ended {} and was asked to end again as {}; nothing is changed: its first outcome and its row stand",
                entry.info.state,
                state_of(&outcome)
            );
            self.note_error(&message);
            return None;
        }
        self.mark_activity(self.choke.now());
        let outcome = if entry.cancel_requested {
            Outcome::Cancelled
        } else {
            outcome
        };
        entry.info.state = state_of(&outcome);
        entry.outcome = Kept::Held(outcome);
        let landed = self.persist(entry);
        if landed && self.queue_failed().is_none() {
            entry.outcome = Kept::OnDisk;
        }
        let info = entry.info.clone();
        self.evict_tree(s, id);
        Some(Ended { info, landed })
    }

    /// The one reader of a job's outcome and times (#461): a finished
    /// job's outcome is memory's until [`Self::end`] lets it go (its
    /// row's write landed and no queue write has failed this lifetime),
    /// and the table's after, whether its tree still runs or has left
    /// memory.
    /// Under `shared` the job is found open, its outcome held (a clone),
    /// on disk, or not in memory; the table is read after the lock is
    /// released, on the caller's task, as a departed tree's is. A
    /// job memory knows has ended whose row gives no outcome (no row, or
    /// none in it) is refused as a row this daemon cannot read (C47),
    /// never answered as no job; a table that cannot be read is an error,
    /// never "no job".
    pub(super) fn result_of(&self, id: JobId) -> Result<JobResult, Refusal> {
        let ended_on_disk = {
            let s = self.shared.lock().unwrap();
            match s.jobs.get(&id) {
                None => false,
                Some(entry) => match &entry.outcome {
                    Kept::Nothing => return Ok(JobResult::Open(entry.info.state)),
                    Kept::Held(outcome) => {
                        return Ok(JobResult::Ended(Box::new((
                            outcome.clone(),
                            entry.info.times.clone(),
                        ))));
                    }
                    Kept::OnDisk => true,
                },
            }
        };
        match self.stored_result(id)? {
            Some(ended) => Ok(JobResult::Ended(Box::new(ended))),
            None if ended_on_disk => Err(Refusal::no_stored_outcome(id)),
            None => Ok(JobResult::Unknown),
        }
    }
}
