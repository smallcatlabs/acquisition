//! The persisted job queue and its admission: the writes to `daemon.db`,
//! the restore, submit, cancel and priority.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C6** (the job queue persists): the table is `daemon.db`'s `jobs`, in
//!   the provider's store directory beside the account files (the store's
//!   `jobs.rs`); SQLite because it is the store crate's one persistence
//!   idiom, debuggable with `sqlite3`, and readable by a frontend with no
//!   daemon. Besides a `result` for an id this lifetime never held, the
//!   table answers `status`, `result` and the job list for a tree that has
//!   left memory (`Daemon::evict_tree`), and `result` for a finished job
//!   whose outcome `Daemon::end` let go (its row's write landed and no
//!   queue write has failed this lifetime), its tree still running or not
//!   (`Daemon::result_of`). What each open row comes back as
//!   at start is `restore_jobs`'s doc. Ids continue from the table's
//!   sequence (`AUTOINCREMENT`, never reused, so a stale `acq result <id>`
//!   can never name a different job). A queue **write** failure is
//!   sticky, at runtime and at the restore alike (retention's prune is
//!   not, see `restore_jobs`): a submit whose insert fails is refused with its id rolled
//!   back (a job exists only once its row does), later submits are refused
//!   outright, and the dispatcher stops picking while running jobs finish.
//!   Completions are the accepted residual: a job already running when the
//!   flag trips finishes in memory but its outcome write fails, so disk
//!   still says running and the next daemon restores it as `restore_jobs`
//!   says — the send already happened, so refusing to finish it would
//!   record nothing at all. The same residual, for the same reason, is
//!   every other change a running job's own end makes: a 429's
//!   requeue (memory waiting with its retry counted, disk running with
//!   none) and a parent's deferred result (held in memory, not on disk).
//!   Each write's failure trips the flag, so no new work is taken, though
//!   jobs already running may also finish ahead of disk, and the next
//!   lifetime restores their rows as `restore_jobs` says.
//!   The same teeth apply per transition: a
//!   `waiting→running` write that fails reverts the job and hands off
//!   no send (C225: a send the queue cannot see must not happen,
//!   `c225_a_row_that_cannot_be_written_running_starts_no_send`), `cancel` and
//!   `set-priority` report a failed write instead of claiming success (the
//!   cancel still wins the job's terminal surface in this lifetime, though
//!   an already-running job may still complete its in-flight send — sends
//!   are committed once dispatched), and a `result` read failure is an
//!   error, never "no job". `submit_child` is refused once its parent is
//!   terminal or asked to cancel, under the lock `cancel` takes, so
//!   cancellation cannot race an active fan-out into submitting unseen
//!   children; a cancellation that lands after the last child is honored
//!   when the held result is installed, cancelled children never count
//!   toward a parent's success, and `finish` arbitrates a pending
//!   `cancel_requested` under the final lock. Terminal rows are pruned at
//!   start by age — `ACQ_JOB_RETENTION_DAYS` (default 7) for done,
//!   cancelled and skipped, `ACQ_FAILED_JOB_RETENTION_DAYS` (default
//!   30) for failed, misread values logged as `CONFIG` errors like the
//!   rails knobs
//!   (`start.rs`). Outcomes are stored verbatim, bodies included (a full
//!   refresh is ~50 MB, bounded by retention), and uncompressed:
//!   compression would cost a crate and make the column unreadable in
//!   `sqlite3`, and compressing one column later is a local change. The
//!   world lock (C83, `<root>/daemon.lock`,
//!   `acquisition_store::world::Lock`) is taken before `daemon.db` opens,
//!   and a daemon that cannot take it refuses to start naming the holder.

use super::*;

/// C134: the fault marker's file name, in the provider's directory.
pub(super) const FAULT_MARKER: &str = "fault.json";

/// C134: what the job a panic ran in concludes with in the next lifetime.
const FAULT_WORDS: &str = "interrupted by a fault in the daemon while it ran (the daemon log has the \
panic), and not replayed, so whatever broke the daemon is not sent again; resubmit if still wanted";

/// C225: what a job that sends concludes with where a start finds its
/// row running: its request had started, and a crash is an answer of
/// nothing.
const INTERRUPTED_SEND_WORDS: &str = "interrupted: its request had started when the daemon stopped, and GGG may have answered it, so the daemon does not send it again; a new plan asks for whatever is still missing";

/// C50: what a login's profile fetch left open by the last lifetime
/// concludes with in this one.
const LOST_LOGIN_WORDS: &str = "this profile fetch was a login's, and the login was lost when \
the daemon that ran it ended, so nothing is sent for it; log in again (`acq auth`)";

/// C210: what an open job concludes with at the restore where its
/// `account` is no id the account index holds, which is every job an
/// earlier build queued under its account's name: nothing an earlier
/// build filed under a name is read, and the way on is the same job
/// submitted again, which a frontend's door names by the id.
const NO_SUCH_ACCOUNT_WORDS: &str = "not run: its account is no id the account index holds, as \
a job an earlier build queued under its account's name is not; submit it again";

/// C6: the finished rows the job list reads from the table under one
/// take of its lock. A persist (every state change's) waits on the lock,
/// so the page bounds that wait to one page's read, however long the
/// daemon has run; a few hundred narrow rows is a short read, and a
/// list costs a lifetime's rows over this many takes.
pub(super) const LIST_PAGE: usize = 256;

/// C166: the most bytes of rows, as JSON, one page of the job list
/// carries: half the frame ([`MAX_FRAME_BYTES`]). The rest of the answer
/// (its tag, `next` and the counts) is under a kilobyte, so the half left
/// over is headroom no page reaches, and a page always fits its frame
/// whatever its row count. The page is cut by each row's [`row_bound`],
/// never above the row's bytes, and chosen before a row is built. One row
/// always fits: a page carries at least one row when any remain, and a
/// row's bound is its params, at most [`PARAMS_MAX_BYTES`] (an eighth of
/// the frame), six times its strings (a submitter at most
/// [`SUBMITTER_MAX_BYTES`]) and [`ROW_FIXED`].
pub(super) const LIST_PAGE_BUDGET: usize = MAX_FRAME_BYTES / 2;

/// C166: one page of the job list ([`Daemon::job_page`]).
#[derive(Debug)]
pub(super) struct JobPage {
    pub(super) jobs: Vec<JobInfo>,
    pub(super) next: Option<JobId>,
    pub(super) counts: ListCounts,
}

/// C166: how many of the list have left memory, by finished state
/// ([`Shared::evicted`]).
#[derive(Debug, Default)]
pub(super) struct Evicted {
    done: u64,
    failed: u64,
    cancelled: u64,
    skipped: u64,
}

impl Evicted {
    /// One more job of `state` has left memory.
    pub(super) fn count(&mut self, state: JobState) {
        match state {
            JobState::Done => self.done += 1,
            JobState::Failed => self.failed += 1,
            JobState::Cancelled => self.cancelled += 1,
            JobState::Skipped => self.skipped += 1,
            // Only a concluded tree leaves memory.
            JobState::Waiting | JobState::Running => {}
        }
    }
}

impl Shared {
    /// C166: the counts over every job of the list: memory's by state,
    /// the evicted beside them, and of the waiting jobs predicted to start
    /// later than now the soonest and the latest start, from `etas`. A
    /// waiting job `etas` leaves out has no estimate (C216, its route's
    /// trial is out) and may start before or after any other, so while
    /// one waits the counts name neither.
    pub(super) fn counts(&self, etas: &HashMap<JobId, u64>) -> ListCounts {
        let mut counts = ListCounts {
            done: self.evicted.done,
            failed: self.evicted.failed,
            cancelled: self.evicted.cancelled,
            skipped: self.evicted.skipped,
            ..ListCounts::default()
        };
        let mut unestimated = false;
        for e in self.jobs.values() {
            match e.info().state {
                JobState::Running => counts.running += 1,
                JobState::Waiting => {
                    counts.waiting += 1;
                    match etas.get(&e.info().id) {
                        None => unestimated = true,
                        Some(&0) => {}
                        Some(&eta) => {
                            counts.soonest_eta_seconds =
                                Some(counts.soonest_eta_seconds.map_or(eta, |s| s.min(eta)));
                            counts.latest_eta_seconds =
                                Some(counts.latest_eta_seconds.map_or(eta, |l| l.max(eta)));
                        }
                    }
                }
                JobState::Done => counts.done += 1,
                JobState::Failed => counts.failed += 1,
                JobState::Cancelled => counts.cancelled += 1,
                JobState::Skipped => counts.skipped += 1,
            }
        }
        if unestimated {
            counts.soonest_eta_seconds = None;
            counts.latest_eta_seconds = None;
        }
        counts.total = counts.running
            + counts.waiting
            + counts.done
            + counts.failed
            + counts.cancelled
            + counts.skipped;
        counts
    }
}

/// C166: what a row's fields take as JSON besides its params and its
/// three strings: the keys, the state, and every number at its widest
/// (a job id, a parent and an ETA of twenty digits, three times of
/// twenty, a priority and a retry count), under 400 bytes, held to 512
/// so a field added is not over it at once
/// (`c166_a_rows_bound_holds_its_widest_row` pins it).
pub(super) const ROW_FIXED: usize = 512;

/// C166: the most bytes a job's row takes as JSON in a list page, from
/// the bytes of its params' JSON text and of its kind, submitter and
/// account together: the params as they are, each byte of the strings
/// at worst six (`\u00XX`), and [`ROW_FIXED`] for the rest. A page is
/// chosen by this bound before any row is built, so it never carries
/// more than its budget.
pub(super) fn row_bound(params: usize, text: usize) -> usize {
    params
        .saturating_add(text.saturating_mul(6))
        .saturating_add(ROW_FIXED)
}

/// [`row_bound`] of a job memory holds.
pub(super) fn info_bound(info: &JobInfo) -> usize {
    let text =
        info.kind.len() + info.submitted_by.len() + info.account.as_deref().map_or(0, str::len);
    row_bound(json_len(&info.params), text)
}

/// The bytes `value` takes as JSON, counted without building it.
pub(super) fn json_len(value: &impl serde::Serialize) -> usize {
    /// A writer that only counts.
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0 += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut count = Count(0);
    // Serializing to a writer that never fails fails only on a value with
    // no JSON form, which a job is not; such a value counts what it wrote.
    let _ = serde_json::to_writer(&mut count, value);
    count.0
}

/// C47: where a stored row's parents lead, by their raw `parent` fields:
/// to the root of its tree, or into a chain that returns to itself (a row
/// its own parent, or a longer loop). The daemon writes a parent before
/// its child, so only a hand-edited or corrupted table holds a loop; it
/// is read, never walked forever, as a start or a lookup that never
/// finishes is what no row may cause.
enum Chain {
    /// The chain ends at this row: no parent, or one the walk was not
    /// given.
    Root(JobId),
    /// The chain enters a loop, named by its least id (the same for every
    /// row that leads into it); `on_it` where the row is on the loop
    /// itself, a row this daemon cannot read.
    Loop { least: JobId, on_it: bool },
}

impl Chain {
    /// Job `id`'s chain, `up` giving a row's parent (`None` at a root).
    /// The walk is bounded by the rows it has seen: it ends at a root or
    /// at the first row it meets twice, which closes the loop.
    fn of<E>(id: JobId, mut up: impl FnMut(JobId) -> Result<Option<JobId>, E>) -> Result<Chain, E> {
        let mut seen = vec![id];
        let mut at = id;
        while let Some(parent) = up(at)? {
            if let Some(start) = seen.iter().position(|&row| row == parent) {
                let least = seen[start..].iter().copied().min().unwrap_or(parent);
                return Ok(Chain::Loop {
                    least,
                    on_it: start == 0,
                });
            }
            seen.push(parent);
            at = parent;
        }
        Ok(Chain::Root(at))
    }
}

/// C47 — why this daemon cannot read a stored row: never an entry, left
/// on disk as written, and refused by a lookup by id. The restore's log
/// and a lookup's refusal both render from it, so their words agree.
#[derive(Debug, Clone)]
pub(super) enum Unreadable {
    /// Its stored parents lead back to it ([`Chain`]).
    Loop,
    /// Its state word is none this daemon knows.
    State(String),
    /// It is open and its kind is no row of [`KINDS`], as an earlier
    /// build's may be: it cannot be run. A finished row's kind is a label,
    /// and reads.
    Kind(String),
    /// It has ended and its written outcome does not read as this build's.
    Outcome,
}

impl Unreadable {
    /// C47 — the one judgement of whether this daemon can read stored row
    /// `id`, which the restore and every lookup by id call: `None` where
    /// it can. `outcome` is the row's written outcome, where the caller
    /// read it (`status` reads none, so it answers a row whose outcome
    /// does not read, as the list does). `up` gives a row's parent: the
    /// restore's from the rows it loaded, a lookup's from the table. The
    /// loop is judged first.
    pub(super) fn of<E>(
        id: JobId,
        state: &str,
        kind: &str,
        outcome: Option<&Value>,
        up: impl FnMut(JobId) -> Result<Option<JobId>, E>,
    ) -> Result<Option<Unreadable>, E> {
        if let Chain::Loop { on_it: true, .. } = Chain::of(id, up)? {
            return Ok(Some(Unreadable::Loop));
        }
        Ok(match JobState::from_word(state) {
            None => Some(Unreadable::State(state.to_string())),
            Some(state) if !state.is_terminal() && !known_kind(kind) => {
                Some(Unreadable::Kind(kind.to_string()))
            }
            Some(state)
                if state.is_terminal()
                    && outcome.is_some_and(|value| {
                        <Outcome as serde::Deserialize>::deserialize(value).is_err()
                    }) =>
            {
                Some(Unreadable::Outcome)
            }
            Some(_) => None,
        })
    }

    /// What is wrong with the row, as the restore's log says it.
    pub(super) fn why(&self) -> String {
        match self {
            Unreadable::Loop => "its stored parents lead back to it".to_string(),
            Unreadable::State(word) => {
                format!("its stored state {word:?} is not one this daemon knows")
            }
            Unreadable::Kind(kind) => format!(
                "its stored kind {} is not one this daemon knows",
                describe_str(kind)
            ),
            Unreadable::Outcome => "its stored outcome cannot be read by this daemon".to_string(),
        }
    }

    /// A lookup's refusal of row `id`. The job exists, so never
    /// `unknown_job`; the queue's read of it failed, so `queue_failed`, as
    /// an unreadable table is.
    pub(super) fn refusal(&self, id: JobId) -> Refusal {
        let (why, remedy) = (self.why(), self.remedy());
        Refusal::new(
            ErrorKind::QueueFailed,
            match self {
                Unreadable::Outcome => format!("job {id} ended, but {why}; {remedy}"),
                Unreadable::Loop | Unreadable::State(_) | Unreadable::Kind(_) => {
                    format!("job {id} is on disk, but {why}, so it cannot be read here; {remedy}")
                }
            },
        )
    }

    /// What to do about the row, for a lookup's refusal and for the
    /// failure of its tree's open jobs. No build wrote a loop, so none is
    /// named as one that reads it.
    pub(super) fn remedy(&self) -> &'static str {
        match self {
            Unreadable::Loop => "submit the job again if it is still wanted",
            Unreadable::State(_) | Unreadable::Kind(_) | Unreadable::Outcome => {
                "the build that wrote it can read it"
            }
        }
    }
}

/// A lookup's judgement of stored row `id` ([`Unreadable::of`]), its
/// parents read from the table: `Err` refuses a row this daemon cannot
/// read, or a table that cannot be read.
fn judge_stored(
    db: &JobDb,
    id: JobId,
    state: &str,
    kind: &str,
    outcome: Option<&Value>,
) -> Result<(), Refusal> {
    let up = |at: JobId| Ok(db.listed(at)?.and_then(|row| row.parent));
    match Unreadable::of(id, state, kind, outcome, up) {
        Ok(None) => Ok(()),
        Ok(Some(why)) => Err(why.refusal(id)),
        Err(e) => Err(unread_queue(&e)),
    }
}

/// A table that cannot be read: an error, never "no job".
fn unread_queue(e: &anyhow::Error) -> Refusal {
    Refusal::new(
        ErrorKind::QueueFailed,
        format!("could not read the persisted queue: {e:#}"),
    )
}

impl Daemon {
    /// Mirror one job to `daemon.db`. Called with the `Shared` lock held,
    /// so the table sees changes in memory's order. A failed write trips
    /// the sticky queue failure ([`Self::trip_queue_failure`], refused
    /// loudly at the next submit): disk has diverged from memory, so no
    /// new work may be taken. An outcome with no JSON form is such a
    /// write, failed before the table is reached ([`Entry::row`]).
    /// A job whose outcome is on disk alone has ended, and its row is its
    /// record: a write of it changes nothing, writes nothing and trips
    /// nothing, and the log says so; `false`, as no write landed.
    pub(super) fn persist(&self, entry: &mut Entry) -> bool {
        let Some(row) = entry.row(self.unix_now()) else {
            self.log(&format!(
                "job {} has ended {} and a write of its row was asked for; nothing is written: its first outcome and its row stand",
                entry.info().id,
                entry.info().state
            ));
            return false;
        };
        let written = row
            .map_err(|e| anyhow::Error::new(e).context("an outcome it holds has no JSON form"))
            .and_then(|row| self.jobs_db.lock().unwrap().upsert(&row));
        match written {
            Ok(()) => true,
            Err(e) => {
                self.trip_queue_failure(&format!("persisting job {}", entry.info().id), &e);
                false
            }
        }
    }

    /// C6: a queue write failed — `what` names it, `e` says why — so disk
    /// has diverged from memory: the sticky queue failure is set, and the
    /// first failure of a lifetime logged (safe under `shared`: `log`
    /// takes no lock but its own). From here new submits are refused as
    /// `queue_failed` and the dispatcher picks nothing. Its caller is
    /// `persist`; retention's prune is not one (`restore_jobs`).
    pub(super) fn trip_queue_failure(&self, what: &str, e: &anyhow::Error) {
        let mut failure = self.queue_failure.lock().unwrap();
        if failure.is_none() {
            *failure = Some(format!("{e:#}"));
            self.log(&format!(
                "JOBS QUEUE FAILED {what}: {e:#}; refusing new jobs until restart"
            ));
        }
    }

    /// C134: where a panic leaves its fault marker, beside `daemon.db` in
    /// the provider's directory. `None` for a daemon that serves no world
    /// (the in-process harness): it neither writes nor reads one.
    pub(super) fn fault_marker_path(&self) -> Option<PathBuf> {
        self.world.as_ref()?;
        Some(self.store_dir.as_ref()?.join(FAULT_MARKER))
    }

    /// C134: the job the last lifetime's panic ran in, from its marker:
    /// `Some(None)` for a marker that names none or cannot be read (it is
    /// removed all the same), `None` for no marker at all.
    fn read_fault_marker(&self, path: &std::path::Path) -> Option<Option<JobId>> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
            Err(e) => {
                self.log(&format!(
                    "FAULT: the marker {} could not be read ({e}); no job is failed for it",
                    path.display()
                ));
                return Some(None);
            }
        };
        let job = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|marker| marker.get("job").and_then(Value::as_u64));
        if job.is_none() {
            self.log(&format!(
                "FAULT: the marker {} names no job; no job is failed for it",
                path.display()
            ));
        }
        Some(job)
    }

    /// The sticky queue-write failure, if one has happened.
    pub(super) fn queue_failed(&self) -> Option<String> {
        self.queue_failure.lock().unwrap().clone()
    }

    /// Take the previous lifetime's open jobs from `daemon.db` (C6), in
    /// this order, before the dispatcher starts. A row this daemon cannot
    /// read is never an entry, and its tree fails (C47, the comment at the
    /// loop below). The job a fault marker names fails unless cancelling or a
    /// parent (C134); a marker naming a row that is no entry fails no job,
    /// as a marker naming no job fails none. A login's
    /// profile fetch (kind `profile` under the daemon's own submitter,
    /// C136), waiting or running and not cancelling, fails: its login was
    /// lost with the lifetime that ran it, and nothing is sent for it
    /// (C50). An open job whose `account` is no id the account index
    /// holds, an earlier build's job under its account's name among
    /// them, fails saying to submit it again, and nothing is sent for it
    /// (C210: the daemon matches no name; judged against the index, the
    /// sessions being restored after the queue); with no index to read,
    /// none is judged, and such a job fails at its token. Of the other
    /// running jobs, one asked to cancel ends
    /// cancelled; a parent whose held result was written keeps holding
    /// it; a parent whose children exist is mid-fan-out (its held result
    /// was not yet written) — re-running it would submit a duplicate child
    /// set, so it is held for its existing children with a synthetic
    /// result; a job that sends (its kind has a route) was running
    /// only because its request had started, so it fails as interrupted
    /// and is never sent again (C225); a job that sends nothing runs
    /// again. Every other
    /// waiting job resumes as it was. An open parent's finished children
    /// come back with it (its summary counts them). Ids continue from the
    /// table's sequence. Other terminal rows stay in the table for
    /// `result`, pruned by age first.
    /// A read failure is fatal to startup, like an unopenable file: a
    /// daemon that cannot see the previous lifetime's rows would reissue
    /// ids from 1 against them. A write at the restore is a queue write
    /// like any other: one that fails trips the sticky queue failure and
    /// the restore goes on (C6). Retention's prune is logged and not sticky: it deletes only
    /// terminal rows memory never holds, so a failed one leaves old rows
    /// on disk longer and no job that memory and disk disagree on.
    pub(super) fn restore_jobs(&self, retention: Retention) -> Result<()> {
        let db = &self.jobs_db;
        let (rows, next_id, pruned) = {
            let db = db.lock().unwrap();
            let pruned = db.prune(retention, self.unix_now()).unwrap_or_else(|e| {
                self.log(&format!("JOBS: prune failed: {e:#}"));
                0
            });
            match (db.load_open(), db.next_id()) {
                (Ok(rows), Ok(next)) => (rows, next, pruned),
                (Err(e), _) | (_, Err(e)) => {
                    anyhow::bail!("could not read {}: {e:#}", db.path().display());
                }
            }
        };
        // C134: the job the last lifetime's panic ran in fails instead of
        // replaying, so what broke the daemon is sent once.
        let marker = self.fault_marker_path();
        let faulted = marker
            .as_deref()
            .and_then(|path| self.read_fault_marker(path))
            .flatten();
        // C47: a row this daemon cannot read ([`Unreadable`]) is judged
        // wherever `load_open` found it, a finished child of an open
        // parent too, and said, each and then their count, never dropped
        // in silence. It is never an entry: its row stays on disk as
        // written, and a request for it is refused as unreadable. It
        // taints its tree, found by the raw `parent` fields of the rows
        // loaded, which still read: every readable open row of that tree
        // fails below, as the fault marker's and a lost login's jobs fail
        // where they stand, and nothing of the tree is sent. A loop's
        // tree is the one its least id names ([`Chain`]).
        let mut parent_of: HashMap<JobId, Option<JobId>> =
            rows.iter().map(|row| (row.id, row.parent)).collect();
        // Every loaded row's parent, readable or not, so "has a child" is
        // read as the tree is found, from the raw `parent` fields.
        let loaded_parents: HashSet<JobId> = parent_of.values().flatten().copied().collect();
        // The parents of every ancestor the load left out (a finished row
        // above an open one, which only a hand-made table holds), read
        // from the table, so the walk here is the walk a lookup makes and
        // the two judge a loop alike.
        {
            let db = db.lock().unwrap();
            let mut above: Vec<JobId> = loaded_parents.iter().copied().collect();
            while let Some(id) = above.pop() {
                if parent_of.contains_key(&id) {
                    continue;
                }
                let row = db.listed(id).map_err(|e| {
                    anyhow::anyhow!("could not read {}: {e:#}", db.path().display())
                })?;
                if let Some(row) = row {
                    parent_of.insert(id, row.parent);
                    above.extend(row.parent);
                }
            }
        }
        let up = |id: JobId| {
            Ok::<_, std::convert::Infallible>(
                parent_of
                    .get(&id)
                    .copied()
                    .flatten()
                    .filter(|parent| parent_of.contains_key(parent)),
            )
        };
        let root_of = |id: JobId| match Chain::of(id, up) {
            Ok(Chain::Root(root)) => root,
            Ok(Chain::Loop { least, .. }) => least,
        };
        let mut entries: Vec<Entry> = Vec::with_capacity(rows.len());
        let mut unread = 0;
        // each tainted tree's root, with the first unreadable row in it
        // and what to do about that row
        let mut tainted: HashMap<JobId, (JobId, &'static str)> = HashMap::new();
        // Each parent's unreadable direct children,
        // for the tally the parent holds (C23).
        let mut unreadable_children: HashMap<JobId, Vec<JobId>> = HashMap::new();
        for row in rows {
            let (id, parent) = (row.id, row.parent);
            let Ok(judged) = Unreadable::of(id, &row.state, &row.kind, row.outcome.as_ref(), up);
            let Some(why) = judged else {
                // A finished child loaded with its open parent keeps no
                // outcome in memory: it is on disk, where it was read
                // from, and the table answers for it (`Daemon::result_of`).
                entries.extend(Entry::from_row(row).map(|(entry, _)| entry));
                continue;
            };
            unread += 1;
            self.log(&format!(
                "JOBS: job {id} not restored: {}; its row is left on disk",
                why.why()
            ));
            tainted.entry(root_of(id)).or_insert((id, why.remedy()));
            if let Some(parent) = parent {
                unreadable_children.entry(parent).or_default().push(id);
            }
        }
        if unread > 0 {
            let rows = if unread == 1 { "row" } else { "rows" };
            self.log(&format!(
                "JOBS: {unread} {rows} not restored: this daemon cannot read them, and the open jobs of their trees fail"
            ));
        }
        let has_children: HashSet<JobId> = entries.iter().filter_map(|e| e.info().parent).collect();
        let (mut requeued, mut held, mut interrupted, mut fault, mut lost_login) = (0, 0, 0, 0, 0);
        // C210: the ids the account index holds, which an open job's
        // account is judged against; `None` where this daemon keeps no
        // index or cannot read it, and then no job is judged here.
        let known_ids: Option<HashSet<String>> = self.store_dir.as_deref().and_then(|dir| {
            let index = Index::load(dir).ok()?;
            Some(
                index
                    .entries()
                    .iter()
                    .filter_map(|e| e.uuid.clone())
                    .collect(),
            )
        });
        let mut no_account = 0;
        let mut unreadable_tree = 0;
        // C134 with the one ending: every write this restore makes, under
        // the lock, each ending's and each re-queue's, is folded into one
        // fact, and the marker is removed only
        // when all landed. A parent `maybe_finish_parent` ends after the
        // lock is outside it, the unreadable tree's parents among them:
        // the marker's job is never a parent (C134's
        // arm excludes one), so its failure is in the fact, and a
        // parent's write refused after the lock trips the sticky queue
        // failure, the parent finished by the next restore.
        let mut every_write_landed = true;
        let mut finish_parents = Vec::new();
        let mut restored = Vec::new();
        {
            let mut s = self.shared.lock().unwrap();
            s.next_id = next_id;
            // Everything the restore loaded is in memory, as read,
            // before any of it ends, so a tree's eviction (`evict_tree`,
            // which takes a job whose parent is not in memory for a root)
            // and a parent's tally see the whole tree. The info of each
            // job as loaded is kept for its event, since a tree an ending
            // concludes leaves memory with its last job, a terminal member
            // still to be visited among it.
            let mut loaded: Vec<JobInfo> = Vec::with_capacity(entries.len());
            for entry in entries {
                loaded.push(entry.info().clone());
                s.jobs.insert(entry.info().id, entry);
            }
            // Each job, in the order it was loaded, decided by the arms in
            // their order: what ends, ends through the one ending;
            // what stays open is changed by name and written.
            for as_loaded in loaded {
                let id = as_loaded.id;
                let Some(entry) = s.jobs.get_mut(&id) else {
                    // left with its tree when an earlier job of it ended:
                    // a terminal job, as it was loaded
                    restored.push(as_loaded);
                    continue;
                };
                let state = entry.info().state;
                let open = matches!(state, JobState::Running | JobState::Waiting);
                // C47: an open job of a tree holding a row this
                // daemon cannot read fails, and nothing of the tree is
                // sent. A leaf (no child among the loaded rows) ends where
                // it stands. A parent (any child among them, readable or
                // not) is never ended here: it holds the failure in place
                // of its held result, with a tally of its unreadable
                // direct children, which are never entries, counted
                // failed, and `maybe_finish_parent` ends it after the
                // lock, adding the tally it builds from memory (C23).
                let ending = if let Some((unreadable, remedy)) =
                    tainted.get(&root_of(id)).filter(|_| open)
                {
                    unreadable_tree += 1;
                    let error = format!(
                        "not run: its tree holds job {unreadable}, whose stored row this daemon cannot read; {remedy}"
                    );
                    if loaded_parents.contains(&id) {
                        let mut failed_ids =
                            unreadable_children.get(&id).cloned().unwrap_or_default();
                        failed_ids.sort_unstable();
                        entry.hold(Some(Outcome::Failure {
                            error,
                            kind: Some(FailureKind::Internal),
                            children: Some(Children {
                                done: 0,
                                failed: failed_ids.len() as u64,
                                cancelled: 0,
                                failed_ids,
                                ..Children::default()
                            }),
                            payload: None,
                        }));
                        finish_parents.push(id);
                        every_write_landed &= self.persist(entry);
                        None
                    } else {
                        Some(Outcome::failure(FailureKind::Internal, error))
                    }
                } else {
                    // C134: the marker's job, open and neither cancelling
                    // nor a parent (a parent's held or mid-fan-out finish
                    // is never a replay), fails whether its task had set
                    // it running or was still at the limiter.
                    if faulted == Some(id)
                        && open
                        && !entry.cancel_requested()
                        && entry.deferred().is_none()
                        && !has_children.contains(&id)
                    {
                        fault += 1;
                        Some(Outcome::failure(FailureKind::Interrupted, FAULT_WORDS))
                    } else if entry.info().kind == "profile"
                        && entry.info().submitted_by == DAEMON_SUBMITTER
                        && open
                        && !entry.cancel_requested()
                    {
                        // C50: the fetch belongs to its login's lifetime.
                        // The login's staged tokens died with that
                        // lifetime, so a replay would send on the restored
                        // session with no one waiting for the uuid.
                        lost_login += 1;
                        Some(Outcome::failure(FailureKind::NotLoggedIn, LOST_LOGIN_WORDS))
                    } else if open
                        && let (Some(known), Some(account)) = (&known_ids, &entry.info().account)
                        && !known.contains(account)
                    {
                        // C210: its account is no known account's id. A
                        // leaf ends where it stands; a parent holds the
                        // failure for the children it has, each of which
                        // fails here too (a child has its parent's
                        // account).
                        no_account += 1;
                        let failure =
                            Outcome::failure(FailureKind::Interrupted, NO_SUCH_ACCOUNT_WORDS);
                        if has_children.contains(&id) || entry.deferred().is_some() {
                            entry.hold(Some(failure));
                            finish_parents.push(id);
                            every_write_landed &= self.persist(entry);
                            None
                        } else {
                            Some(failure)
                        }
                    } else if state == JobState::Running {
                        // C225: a kind with a route is running only once
                        // its own request was handed off.
                        let sent = self
                            .route_for(&entry.info().kind, &entry.info().params)
                            .is_some();
                        if entry.cancel_requested() {
                            Some(Outcome::Cancelled)
                        } else if entry.deferred().is_some() {
                            // Holding its result for children: no task to
                            // give it; it finishes when they do.
                            finish_parents.push(id);
                            every_write_landed &= self.persist(entry);
                            None
                        } else if has_children.contains(&id) {
                            // Mid-fan-out: children were submitted but the
                            // held result was not yet written. Re-running
                            // the parent would submit them all again, so it
                            // holds for the set it has — but how many
                            // children never got submitted is unknowable,
                            // so once they land it finishes as
                            // interrupted, never as success.
                            entry.hold(Some(Outcome::failure(
                                FailureKind::Interrupted,
                                "interrupted by a daemon restart mid fan-out: the children \
                                    submitted before the restart ran (their responses are in \
                                    the store), but the full child set is unknown — resubmit \
                                    to complete it",
                            )));
                            held += 1;
                            finish_parents.push(id);
                            every_write_landed &= self.persist(entry);
                            None
                        } else if sent {
                            // C225: a crash is an answer of nothing. GGG
                            // may have answered the request, so the job
                            // fails and is never sent again.
                            interrupted += 1;
                            Some(Outcome::failure(
                                FailureKind::Interrupted,
                                INTERRUPTED_SEND_WORDS,
                            ))
                        } else {
                            // A job that sends nothing runs again.
                            entry.requeue();
                            requeued += 1;
                            every_write_landed &= self.persist(entry);
                            None
                        }
                    } else {
                        None
                    }
                };
                match ending.and_then(|outcome| self.end(&mut s, id, outcome)) {
                    Some(ended) => {
                        every_write_landed &= ended.landed;
                        restored.push(ended.info);
                    }
                    None => {
                        let info = s.jobs.get(&id).map_or(as_loaded, |e| e.info().clone());
                        restored.push(info);
                    }
                }
            }
            // C6: the list reads this daemon's work from the first id it
            // issues and what the restore brought back by its ids; a tree
            // the restore concluded left memory as its last job ended
            // (`end`), and a tree it loaded already terminal leaves here.
            s.first_id = next_id;
            s.restored = restored.iter().map(|info| info.id).collect();
            s.restored.sort_unstable();
            for info in restored.iter().filter(|info| info.state.is_terminal()) {
                self.evict_tree(&mut s, info.id);
            }
        }
        // C134: removed once every write of the restore landed, its job's
        // failure among them, so a second restore finds the job terminal
        // and the marker gone. A write the queue refused keeps the marker:
        // a row may still say the job was open, and the next restore fails
        // it, not replays it.
        if !every_write_landed {
            if let Some(path) = &marker {
                self.log(&format!(
                    "FAULT: the marker {} is kept: a write of the restore could not be made, its job's failure among those it may have been",
                    path.display()
                ));
            }
        } else if let Some(path) = &marker {
            match std::fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => self.log(&format!(
                    "FAULT: the marker {} could not be removed: {e}",
                    path.display()
                )),
            }
        }
        if !restored.is_empty() {
            self.log(&format!(
                "JOBS: restored {} from {} ({requeued} re-queued from running, {held} parents held mid-fan-out, {interrupted} failed with their requests started, {fault} failed by a fault, {lost_login} lost logins' profile fetches failed, {no_account} failed under an account that is no known id, {unreadable_tree} failed in trees holding an unreadable row, {pruned} old rows pruned); next id {next_id}",
                restored.len(),
                db.lock().unwrap().path().display()
            ));
        }
        for info in restored {
            self.emit(info);
        }
        // A parent whose last child finished in the instant before the
        // previous daemon died is finished now.
        for pid in finish_parents {
            self.maybe_finish_parent(pid);
        }
        self.work.notify_one();
        Ok(())
    }

    /// A job's outcome and times (C165) as its row records them, for
    /// [`Self::result_of`], the one reader: a job whose tree has left
    /// memory, an earlier lifetime's, or one whose outcome `Daemon::end`
    /// let go. `Ok(None)` is no row, or a row with no
    /// outcome; a queue that cannot be read is an error, never mistaken
    /// for "no job". A row this daemon cannot read ([`Unreadable`]) is
    /// refused, never "no job" (C47).
    pub(super) fn stored_result(&self, id: JobId) -> Result<Option<(Outcome, JobTimes)>, Refusal> {
        let row = {
            let db = self.jobs_db.lock().unwrap();
            let Some(row) = db.get(id).map_err(|e| unread_queue(&e))? else {
                return Ok(None);
            };
            judge_stored(&db, id, &row.state, &row.kind, row.outcome.as_ref())?;
            row
        };
        Ok(Entry::from_row(row)
            .and_then(|(entry, outcome)| Some((outcome?, entry.info().times.clone()))))
    }

    /// C6: a job this daemon does not hold in memory, as the table
    /// records it — a tree concluded and evicted, or an earlier daemon's
    /// job. `Ok(None)` is genuinely no such job; a queue that cannot be
    /// read is an error, never "no job". A row this daemon cannot read
    /// ([`Unreadable`]) is refused (C47); its outcome is not read here.
    pub(super) fn stored_job(&self, id: JobId) -> Result<Option<JobInfo>, Refusal> {
        let db = self.jobs_db.lock().unwrap();
        let Some(row) = db.listed(id).map_err(|e| unread_queue(&e))? else {
            return Ok(None);
        };
        judge_stored(&db, id, &row.state, &row.kind, None)?;
        Ok(listed_info(row))
    }

    /// The job list (C6): every job memory holds, the waiting ones with
    /// their ETAs, and the finished rows of this daemon's work (from
    /// `Shared::first_id` on) and of what its restore brought back (by
    /// `Shared::restored`), read from the table; by id. Never the rows
    /// between: an earlier lifetime's other finished jobs are not this
    /// daemon's list. Memory is read first
    /// and the table after, so a tree evicted between the two reads is in
    /// the second; a job in both is memory's. The table is read outside
    /// `shared`, and without the bulk columns, in pages of [`LIST_PAGE`]
    /// rows, the table's lock taken and released per page, so a persist
    /// waits on at most one page, never on a lifetime's list. Paging after
    /// the memory read loses nothing: a row is written before its job
    /// leaves memory, so a job evicted while the pages are read was in
    /// memory at the first read and is listed from there, and a row the
    /// pages read twice cannot be, since each page starts past the last.
    pub(super) fn job_list(&self) -> Result<Vec<JobInfo>, Refusal> {
        let (mut jobs, first, restored) = {
            let s = self.shared.lock().unwrap();
            let held: HashSet<JobId> = s.jobs.keys().copied().collect();
            // A restored job still in memory is listed from memory.
            let restored: Vec<JobId> = s
                .restored
                .iter()
                .copied()
                .filter(|id| !held.contains(id))
                .collect();
            (s.list(self), s.first_id, restored)
        };
        let read = || -> anyhow::Result<Vec<acquisition_store::jobs::PersistedJob>> {
            let mut rows = Vec::new();
            for ids in restored.chunks(LIST_PAGE) {
                rows.extend(self.jobs_db.lock().unwrap().listed_finished(ids)?);
            }
            let mut from = first;
            loop {
                let page = self
                    .jobs_db
                    .lock()
                    .unwrap()
                    .listed_finished_from(from, LIST_PAGE)?;
                let last = page.last().map(|row| row.id);
                let full = page.len() == LIST_PAGE;
                rows.extend(page);
                match last {
                    Some(id) if full => from = id + 1,
                    _ => return Ok(rows),
                }
            }
        };
        let finished = read().map_err(|e| {
            Refusal::new(
                ErrorKind::QueueFailed,
                format!("could not read the persisted queue: {e:#}"),
            )
        })?;
        let held: HashSet<JobId> = jobs.iter().map(|j| j.id).collect();
        jobs.extend(
            finished
                .into_iter()
                .filter(|row| !held.contains(&row.id))
                .filter_map(listed_info),
        );
        jobs.sort_by_key(|info| info.id);
        Ok(jobs)
    }

    /// C166 (the job list is paged): one page of the job list
    /// ([`Self::job_list`]'s jobs, of `state`), newest first by id, the
    /// jobs below `after` when it is given, at most `limit` of them and at
    /// most [`LIST_PAGE_BUDGET`] bytes of them as JSON; `next` is the last
    /// listed id when jobs remain below it. The counts are over every job
    /// of the list, whatever `state` pages: memory's jobs and those that
    /// left it ([`Shared::evicted`]), counted under one take of `shared`.
    ///
    /// Read as `job_list` reads, without loss: memory first, then the
    /// table's finished rows in reads of [`LIST_PAGE`], the table's lock
    /// taken and released per read, a job in both memory's. Paging adds
    /// no loss: ids are stable and never reused, and a page lists jobs
    /// below its `after`, so the pages of `all` list each job that existed
    /// at the first page once, newest first, and skip none of them (one
    /// submitted since has a higher id, above every page after the
    /// first). Under `open`, a job that finishes between pages leaves the
    /// list; under `finished`, one that finishes between pages above the
    /// page being read is not on it.
    ///
    /// The page is chosen before any row is built: each source names its
    /// candidates by id and [`row_bound`], the most bytes the row can take
    /// as JSON, memory's from its entry and the table's from its sizes
    /// ([`acquisition_store::jobs::ListedSize`]), read without a row's
    /// text. The candidates are cut by `limit` and the budget, and only
    /// the rows the page carries are built: memory's cloned under a second
    /// take of `shared` (one that left memory since is read from the
    /// table, its row written before it left; one whose state no longer
    /// matches is left off), the table's read by their ids. Each source
    /// names `limit + 1` candidates, so a page knows whether a job remains
    /// below it without an empty last page, and holds no more than that
    /// many ids and sizes.
    pub(super) fn job_page(
        &self,
        state: ListState,
        limit: usize,
        after: Option<JobId>,
    ) -> Result<JobPage, Refusal> {
        self.job_page_within(state, limit, after, LIST_PAGE_BUDGET)
    }

    /// [`Self::job_page`] under a byte budget of `budget`: the daemon's is
    /// [`LIST_PAGE_BUDGET`]; a test passes one it can reach.
    pub(super) fn job_page_within(
        &self,
        state: ListState,
        limit: usize,
        after: Option<JobId>,
        budget: usize,
    ) -> Result<JobPage, Refusal> {
        if !(1..=LIST_LIMIT_MAX).contains(&limit) {
            return Err(Refusal::new(
                ErrorKind::BadRequest,
                format!("a list page holds 1 to {LIST_LIMIT_MAX} jobs; {limit} were asked for"),
            ));
        }
        let queue_failed = |e: anyhow::Error| {
            Refusal::new(
                ErrorKind::QueueFailed,
                format!("could not read the persisted queue: {e:#}"),
            )
        };
        let below = after.unwrap_or(JobId::MAX);
        let wanted = limit + 1;
        // (id, the row's bound)
        let (mut candidates, held, first, restored, etas, counts) = {
            let s = self.shared.lock().unwrap();
            let etas = s.waiting_etas(self, None);
            let mut ids: Vec<JobId> = s
                .jobs
                .values()
                .filter(|e| e.info().id < below && state.holds(e.info().state))
                .map(|e| e.info().id)
                .collect();
            ids.sort_unstable_by_key(|id| std::cmp::Reverse(*id));
            ids.truncate(wanted);
            let candidates: Vec<(JobId, usize)> = ids
                .iter()
                .map(|id| (*id, info_bound(s.jobs[id].info())))
                .collect();
            let held: HashSet<JobId> = s.jobs.keys().copied().collect();
            // A restored job still in memory is listed from memory.
            let restored: Vec<JobId> = s
                .restored
                .iter()
                .copied()
                .filter(|id| *id < below && !held.contains(id))
                .collect();
            let counts = s.counts(&etas);
            (candidates, held, s.first_id, restored, etas, counts)
        };
        if state != ListState::Open {
            let sizes = || -> anyhow::Result<Vec<acquisition_store::jobs::ListedSize>> {
                let mut rows = Vec::new();
                // This daemon's own finished rows, down from the page's
                // start.
                let mut from = below;
                let mut own = 0;
                while own < wanted {
                    let page = self
                        .jobs_db
                        .lock()
                        .unwrap()
                        .finished_sizes_below(first, from, LIST_PAGE)?;
                    let last = page.last().map(|row| row.id);
                    let full = page.len() == LIST_PAGE;
                    for row in page.into_iter().filter(|row| !held.contains(&row.id)) {
                        if own < wanted {
                            own += 1;
                            rows.push(row);
                        }
                    }
                    match last {
                        Some(id) if full => from = id,
                        _ => break,
                    }
                }
                // What the restore brought back, by its ids, newest
                // first.
                let mut back = 0;
                for ids in restored.rchunks(LIST_PAGE) {
                    if back >= wanted {
                        break;
                    }
                    let page = self.jobs_db.lock().unwrap().finished_sizes(ids)?;
                    for row in page.into_iter().take(wanted - back) {
                        back += 1;
                        rows.push(row);
                    }
                }
                Ok(rows)
            };
            candidates.extend(sizes().map_err(queue_failed)?.into_iter().map(|row| {
                let bound = row_bound(
                    usize::try_from(row.params).unwrap_or(usize::MAX),
                    usize::try_from(row.text).unwrap_or(usize::MAX),
                );
                (row.id, bound)
            }));
        }
        candidates.sort_unstable_by_key(|(id, _)| std::cmp::Reverse(*id));
        let mut chosen = Vec::new();
        let mut bytes = 0usize;
        for &(id, bound) in candidates.iter().take(limit) {
            // A row and the comma after it.
            let size = bound.saturating_add(1);
            if !chosen.is_empty() && bytes.saturating_add(size) > budget {
                break;
            }
            bytes = bytes.saturating_add(size);
            chosen.push(id);
        }
        let next = (candidates.len() > chosen.len())
            .then(|| chosen.last().copied())
            .flatten();
        // Build the chosen rows, and only those. A job never comes back
        // to memory, so one memory no longer holds has left it, its row
        // written first: the table reads it.
        let mut jobs = Vec::with_capacity(chosen.len());
        let mut from_table: Vec<JobId> = Vec::new();
        {
            let s = self.shared.lock().unwrap();
            for &id in &chosen {
                match s.jobs.get(&id) {
                    Some(e) if state.holds(e.info().state) => {
                        let mut info = self.page_row(e.info());
                        info.eta_seconds = if info.state == JobState::Waiting {
                            etas.get(&id).copied()
                        } else {
                            None
                        };
                        jobs.push(info);
                    }
                    // Its state has moved off the list's since the first
                    // read: left off.
                    Some(_) => {}
                    None => from_table.push(id),
                }
            }
        }
        if state != ListState::Open && !from_table.is_empty() {
            from_table.sort_unstable();
            let rows = self
                .page_rows(|db| db.listed_finished(&from_table))
                .map_err(queue_failed)?;
            jobs.extend(rows.into_iter().filter_map(listed_info));
        }
        jobs.sort_unstable_by_key(|job| std::cmp::Reverse(job.id));
        Ok(JobPage { jobs, next, counts })
    }

    /// C166: a list page's row made from memory, a clone of the job's
    /// record: the one place a page clones one, counted for a test.
    fn page_row(&self, info: &JobInfo) -> JobInfo {
        #[cfg(test)]
        self.list_rows_built
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        info.clone()
    }

    /// C166: a list page's whole rows read from the table by `read`,
    /// under one take of its lock: the one place a page reads one,
    /// every row read counted for a test, whatever the page keeps.
    fn page_rows(
        &self,
        read: impl FnOnce(&JobDb) -> anyhow::Result<Vec<PersistedJob>>,
    ) -> anyhow::Result<Vec<PersistedJob>> {
        let rows = read(&self.jobs_db.lock().unwrap())?;
        #[cfg(test)]
        self.list_rows_built
            .fetch_add(rows.len(), std::sync::atomic::Ordering::Relaxed);
        Ok(rows)
    }

    /// A test's submit of a root job as the daemon's own work would be
    /// submitted.
    #[cfg(test)]
    pub(super) fn submit(
        &self,
        kind: String,
        params: Value,
        priority: Priority,
        submitted_by: String,
        account: Option<String>,
    ) -> Result<JobId, Refusal> {
        self.submit_and_mark(
            kind,
            params,
            priority,
            submitted_by,
            account,
            false,
            |_, _| {},
        )
    }

    /// A client's submit: [`Self::submit`], refused under the insert's
    /// lock once the exit has begun (C133; [`Self::submit_marked`]).
    pub(super) fn submit_client(
        &self,
        kind: String,
        params: Value,
        priority: Priority,
        submitted_by: String,
        account: Option<String>,
    ) -> Result<JobId, Refusal> {
        self.submit_and_mark(
            kind,
            params,
            priority,
            submitted_by,
            account,
            true,
            |_, _| {},
        )
    }

    /// [`Self::submit`], with `mark` run on the new id where the job is
    /// inserted ([`Self::submit_marked`]); `client` a client's submit.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn submit_and_mark(
        &self,
        kind: String,
        params: Value,
        priority: Priority,
        submitted_by: String,
        account: Option<String>,
        client: bool,
        mark: impl FnOnce(&mut Shared, JobId),
    ) -> Result<JobId, Refusal> {
        // An `apply` is admitted or refused whole, before a job id exists
        // (C43): vocabulary and budget checked
        // here, so a refusal admits nothing. A realm a kind's family does
        // not take is refused the same way, before an id exists.
        if kind == "apply" {
            validate_apply(&params)?;
        }
        admit_realm(&kind, &params)?;
        admit_params_size(&params)?;
        admit_submitter(&submitted_by)?;
        self.submit_marked(
            kind,
            params,
            priority,
            submitted_by,
            account,
            None,
            client,
            mark,
        )
    }

    /// A child inherits its parent's priority, submitter, and account.
    /// The cancellation guard lives in `submit_marked`, inside the
    /// same critical section as the insert.
    pub(super) fn submit_child(
        &self,
        parent: JobId,
        kind: &str,
        params: Value,
    ) -> Result<JobId, Refusal> {
        let (priority, by, account) = {
            let s = self.shared.lock().unwrap();
            let p = s.jobs.get(&parent).ok_or_else(|| parent_gone(parent))?;
            (
                p.info().priority,
                p.info().submitted_by.clone(),
                p.info().account.clone(),
            )
        };
        self.submit_marked(
            kind.into(),
            params,
            priority,
            by,
            account,
            Some(parent),
            false,
            |_, _| {},
        )
    }

    /// A job exists only once its row does: an insert that fails rolls the
    /// id back and refuses the submit, so memory can never run ahead of
    /// the ids disk has seen. `mark` is run on the new id inside
    /// the critical section that inserts the job: no worker can pick the
    /// job before the mark is made. The login's profile job is the one
    /// caller with a mark (C144: its staged token serves that job alone).
    /// `client` is a client's submit, refused here once the exit has
    /// begun (C133).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn submit_marked(
        &self,
        kind: String,
        params: Value,
        priority: Priority,
        submitted_by: String,
        account: Option<String>,
        parent: Option<JobId>,
        client: bool,
        mark: impl FnOnce(&mut Shared, JobId),
    ) -> Result<JobId, Refusal> {
        if let Some(e) = self.queue_failed() {
            return Err(Refusal::queue_failed(&e));
        }
        let now = self.choke.now();
        let info = {
            let mut s = self.shared.lock().unwrap();
            // C133: a client's submit that sees the exit begun is
            // refused, here under the insert's lock as well as at the
            // server's door, in the server's words from the one place they
            // are made. What the window keeps, a check passed before the
            // exit began and an insert landing after, is a submit-then-stop
            // ordering, not a lost job: the row is persisted waiting, not
            // taken this lifetime (the drain is for what is past
            // admission), run by the next daemon (C6) and reattached
            // by its id (C27), as a submit a moment earlier would be, so the
            // client's `Submitted` is true. Closing it would put a lock on
            // the exit every cause reaches. The daemon's own submits are
            // not refused here: a login landing in the drain queues its
            // profile job for the next daemon, and a child's fan-out is the
            // drain's.
            if client {
                self.refuse_while_stopping()?;
            }
            // The parent guard sits here, inside the same critical section
            // as the insert: `cancel` takes this lock to enumerate
            // children, so a child can never be inserted after a
            // cancellation has swept and missed it.
            if let Some(pid) = parent {
                let p = s.jobs.get(&pid).ok_or_else(|| parent_gone(pid))?;
                if p.info().state.is_terminal() || p.cancel_requested() {
                    return Err(Refusal::new(
                        ErrorKind::Refused,
                        format!("parent job {pid} was cancelled"),
                    ));
                }
            }
            self.mark_activity(now);
            let id = s.next_id;
            s.next_id += 1;
            let info = JobInfo {
                id,
                kind,
                state: JobState::Waiting,
                priority,
                submitted_by,
                eta_seconds: None,
                parent,
                retries: 0,
                account,
                params,
                times: JobTimes {
                    submitted_at: Some(self.unix_now()),
                    ..JobTimes::default()
                },
            };
            let mut entry = Entry::waiting(info.clone());
            if !self.persist(&mut entry) {
                s.next_id -= 1;
                let e = self.queue_failed().unwrap_or_default();
                return Err(Refusal::queue_failed(&e));
            }
            s.jobs.insert(id, entry);
            mark(&mut s, id);
            info
        };
        let id = info.id;
        self.emit(info);
        self.work.notify_one();
        Ok(id)
    }

    pub(super) fn cancel(&self, id: JobId) -> Result<(), Refusal> {
        // Cancelling a parent cancels everything under it: waiting
        // descendants immediately, running ones at their next slice.
        let mut emits = Vec::new();
        let mut persist_failed = false;
        {
            let mut s = self.shared.lock().unwrap();
            let Some(state) = s.jobs.get(&id).map(|e| e.info().state) else {
                drop(s);
                let state = self.ended_elsewhere(id)?;
                return Err(Refusal::new(
                    ErrorKind::WrongState,
                    format!("job {id} already {state}"),
                ));
            };
            if state.is_terminal() {
                return Err(Refusal::new(
                    ErrorKind::WrongState,
                    format!("job {id} already {state}"),
                ));
            }
            // Each job this cancel ends, ends through the one ending,
            // which stamps it as activity (C3), writes it and evicts the
            // tree once all of it is terminal; so a job of the tree
            // collected here may have left with its tree's last, and is
            // passed over.
            for t in s.tree(id) {
                let Some(entry) = s.jobs.get_mut(&t) else {
                    continue;
                };
                match entry.info().state {
                    JobState::Waiting => {}
                    // A parent waiting on children isn't on any worker;
                    // cancel it outright.
                    JobState::Running if entry.deferred().is_some() => entry.hold(None),
                    JobState::Running => {
                        entry.request_cancel();
                        persist_failed |= !self.persist(entry);
                        continue;
                    }
                    _ => continue,
                }
                if let Some(ended) = self.end(&mut s, t, Outcome::Cancelled) {
                    persist_failed |= !ended.landed;
                    // emitted once stamped, its finish with it (C165)
                    emits.push(ended.info);
                }
            }
        }
        // C25, C226: a refresh this tree's jobs own is called off at its
        // next step, asked at once.
        self.choke.tell_changed();
        // A cancelled child may have been the last thing its parent was
        // holding for; without this the parent would wait forever.
        let parents: HashSet<JobId> = emits
            .iter()
            .filter(|i| i.state.is_terminal())
            .filter_map(|i| i.parent)
            .collect();
        for info in emits {
            self.emit(info);
        }
        for pid in parents {
            self.maybe_finish_parent(pid);
        }
        if persist_failed {
            // The cancellation holds for this lifetime — nothing here will
            // send — but disk may still say waiting/running, so a restart
            // can revive the job. Say so instead of claiming success.
            return Err(Refusal::new(
                ErrorKind::QueueFailed,
                "cancelled for this daemon's lifetime, but the queue write failed — the \
                 cancellation may not survive a restart; the daemon refuses new jobs until then",
            ));
        }
        Ok(())
    }

    /// C6: how a job this daemon does not hold in memory ended, read from
    /// the table after `shared` is released. A job not in memory is read
    /// and never acted on: a terminal row is its end, for the caller's
    /// `wrong_state` refusal; a row still open on disk that memory does
    /// not hold (one written behind this daemon) is `queue_failed`, in
    /// words that say this daemon does not hold it and the next start
    /// restores it or says why it cannot; a row this daemon cannot read is
    /// refused as unreadable by [`Self::stored_job`]; no row at all is no
    /// job; a table that cannot be read is an error.
    fn ended_elsewhere(&self, id: JobId) -> Result<JobState, Refusal> {
        match self.stored_job(id)? {
            Some(job) if job.state.is_terminal() => Ok(job.state),
            Some(_) => Err(Refusal::new(
                ErrorKind::QueueFailed,
                format!(
                    "job {id} is open on disk but this daemon does not hold it, so nothing is \
                     done to it; the next start of the daemon restores it or says why it cannot"
                ),
            )),
            None => Err(Refusal::no_job(id)),
        }
    }

    pub(super) fn set_priority(&self, id: JobId, priority: Priority) -> Result<(), Refusal> {
        let mut s = self.shared.lock().unwrap();
        let Some(entry) = s.jobs.get_mut(&id) else {
            drop(s);
            let state = self.ended_elsewhere(id)?;
            return Err(Refusal::new(
                ErrorKind::WrongState,
                format!("job {id} is {state}, not waiting"),
            ));
        };
        if entry.info().state != JobState::Waiting {
            return Err(Refusal::new(
                ErrorKind::WrongState,
                format!("job {id} is {}, not waiting", entry.info().state),
            ));
        }
        let before = entry.info().priority;
        entry.set_priority(priority);
        if !self.persist(entry) {
            entry.set_priority(before);
            return Err(Refusal::new(
                ErrorKind::QueueFailed,
                "priority unchanged: the queue write failed; the daemon refuses new work until restart",
            ));
        }
        Ok(())
    }

    /// C25: whether job `id` is no longer wanted ([`dispatch::wanted`]):
    /// cancelled, ended, or gone from memory with its tree.
    pub(super) fn cancelled(&self, id: JobId) -> bool {
        let s = self.shared.lock().unwrap();
        !s.jobs.get(&id).is_some_and(dispatch::wanted)
    }
}

/// Realm admission: a kind in a realm family (`acquisition_protocol::realm`) must name a
/// realm that family takes — or none, meaning pc. Runs at the client's
/// door before the account resolves, so no later refusal (C164's) quotes
/// a realm outside the closed set; and at submit for every kind and per
/// tuple inside `validate_apply`, the daemon's own submissions included,
/// so a job that would
/// render a stash URL under `poe2` never gets an id (C59: no code path
/// renders an unobserved URL shape). Kinds outside the families ignore
/// the param. A realm that is not a string of at most `PREVIEW_BYTES` is
/// refused here first, by `describe`, so the protocol's realm refusal,
/// which quotes the value whole, only ever quotes a short one.
pub(super) fn admit_realm(kind: &str, params: &Value) -> Result<(), Refusal> {
    let family = match kind {
        "characters" | "character" => Family::Characters,
        "stashes" | "stash" => Family::Stashes,
        "leagues" => Family::Leagues,
        _ => return Ok(()),
    };
    match params.get("realm") {
        None | Some(Value::Null) => {}
        Some(Value::String(realm)) if realm.len() <= PREVIEW_BYTES => {}
        Some(other) => {
            return Err(Refusal::new(
                ErrorKind::Refused,
                format!(
                    "realm must be a string naming one of {}, not {}",
                    Realm::ALL.map(Realm::as_str).join(", "),
                    describe(other)
                ),
            ));
        }
    }
    family
        .realm_of(params)
        .map(|_| ())
        .map_err(|e| Refusal::new(ErrorKind::Refused, e))
}

/// C127 — Where a kind may be submitted from, and in which provider mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Door {
    /// A client submits it in either mode.
    Client,
    /// A client submits it against the mock alone: it sends nothing real,
    /// or sends only to the mock's fake endpoints.
    MockOnly,
}

/// A kind's further check of its params: the refusal's words, or nothing.
pub(super) type ParamCheck = fn(&Value) -> Result<(), String>;

/// C127 — One row of the kind table: a kind, the params that become path
/// segments of its URL, and any further check of its params. Its door is
/// the protocol's lists' ([`door`]).
pub(super) struct KindRow {
    pub(super) kind: &'static str,
    /// Params each rendered as exactly one path segment (`route_for`).
    pub(super) segments: &'static [&'static str],
    /// The segment params without which no URL renders.
    pub(super) required: &'static [&'static str],
    /// A further check of the params, run at submit.
    pub(super) check: Option<ParamCheck>,
}

/// The longest `sleep` the mock takes, in seconds: an hour is longer than
/// any demonstration or test wants, and a bound keeps the timer finite.
pub(super) const SLEEP_MAX_SECONDS: f64 = 3600.0;

/// C127 — The kind table: one row per kind the daemon runs, with the path
/// segments its URL renders, the params it requires and its submit-time
/// check. The client's door (`admit_client`) and apply's tuples
/// (`validate_apply`, by `admit_segments`) read it; a kind that is not a
/// row is refused at the door, in words that list the protocol's client
/// kinds. It is not the only place a kind is named: a new kind is also
/// added to the protocol's `CLIENT_KINDS` or `MOCK_ONLY_KINDS` and its
/// `target_of`, to `route_for`, `may_send` and, where it is sent no HEAD
/// first, `NO_HEAD_ROUTES` (`routes.rs`), to `kind_needs_account` (`daemon.rs`), to `admit_realm`
/// (here), to the run arms and apply's vocabulary (`kinds.rs`), and to the
/// store's `Endpoint::from_job`.
pub(super) const KINDS: &[KindRow] = &[
    KindRow {
        kind: "profile",
        segments: &[],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "characters",
        segments: &[],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "character",
        segments: &["name"],
        required: &["name"],
        check: None,
    },
    KindRow {
        kind: "leagues",
        segments: &[],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "stashes",
        segments: &["league"],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "stash",
        segments: &["league", "id", "sub"],
        required: &["id"],
        check: None,
    },
    KindRow {
        kind: "apply",
        segments: &[],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "sleep",
        segments: &[],
        required: &[],
        check: Some(check_sleep),
    },
    KindRow {
        kind: "fetch",
        segments: &[],
        required: &[],
        check: None,
    },
    KindRow {
        kind: "whoami",
        segments: &[],
        required: &[],
        check: None,
    },
];

/// C47: whether `kind` is a row of [`KINDS`], the kinds this daemon runs.
/// An open stored row of any other kind is one this daemon cannot read
/// ([`Unreadable::Kind`]).
fn known_kind(kind: &str) -> bool {
    KINDS.iter().any(|row| row.kind == kind)
}

/// C127 — A row's door, as the protocol names the kinds a client may
/// submit (`acquisition_protocol::job::CLIENT_KINDS` and
/// `MOCK_ONLY_KINDS`, the lists every frontend prints): every row is a
/// kind one of the lists names, and only the second's are the mock's.
pub(super) fn door(kind: &str) -> Door {
    if MOCK_ONLY_KINDS.contains(&kind) {
        Door::MockOnly
    } else {
        Door::Client
    }
}

/// The longest path param a segment takes, in UTF-8 bytes. The longest
/// legitimate values are a few dozen bytes: a stash or substash id is 10
/// hex characters, a character's id 64, a character name a couple of
/// dozen, and a league name with an event or private suffix about 40
/// ("Ruthless Hardcore SSF Mercenaries (PL55)"). 255 is several times
/// that, and keeps a three-segment URL under a few kilobytes encoded.
pub(super) const SEGMENT_MAX_BYTES: usize = 255;

/// C127 — Whether a param is exactly one path segment: at most
/// `SEGMENT_MAX_BYTES`; no separator (`/`, or `\`, which a URL parser
/// reads as one); no control character (a URL parser drops tabs and
/// newlines, which can make a dot segment of what was not one); and its
/// head, the part before any `;`, names something other than dots and
/// spaces. A server that strips `;` path parameters (Tomcat, Jetty) reads
/// `..;x` as `..`, and one that trims trailing dots and spaces (IIS) reads
/// `.. .` as `..`; an empty head would leave an empty segment. Anything
/// else is legal and is percent-encoded where it is rendered (a space in a
/// league name, `#` in an event's).
pub(super) fn is_one_segment(value: &str) -> bool {
    let head = value.split(';').next().unwrap_or(value);
    value.len() <= SEGMENT_MAX_BYTES
        && !head.chars().all(|c| c == '.' || c.is_whitespace())
        && !value.contains(['/', '\\'])
        && !value.chars().any(char::is_control)
}

/// C127 — The kind's segment params, judged: each one the row requires is
/// present, and each one present is a string that is exactly one path
/// segment. `route_for` renders no URL for params this refuses, and a
/// job's failure then says these words.
pub(super) fn admit_segments(kind: &str, params: &Value) -> Result<(), String> {
    let Some(row) = KINDS.iter().find(|row| row.kind == kind) else {
        return Ok(());
    };
    for name in row.segments {
        match params.get(*name) {
            None | Some(Value::Null) if row.required.contains(name) => {
                let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                return Err(format!("{kind} needs {article} {name}"));
            }
            None | Some(Value::Null) => {}
            Some(Value::String(value)) if is_one_segment(value) => {}
            Some(Value::String(value)) => {
                return Err(format!(
                    "{kind}: `{name}` {} is not one path segment — it must name something \
other than dots and spaces before any `;`, be at most {SEGMENT_MAX_BYTES} bytes, and hold no \
slash, backslash or control character",
                    describe_str(value)
                ));
            }
            Some(other) => {
                return Err(format!(
                    "{kind}: `{name}` must be a string that is one path segment, not {}",
                    describe(other)
                ));
            }
        }
    }
    Ok(())
}

/// C127 — `sleep`'s `seconds`, when given: a number from 0 to the bound.
/// The door runs it at submit and the runner again before its timer, so a
/// row that never passed the door fails in the same words.
pub(super) fn check_sleep(params: &Value) -> Result<(), String> {
    match params.get("seconds") {
        None | Some(Value::Null) => Ok(()),
        Some(seconds) => match seconds.as_f64() {
            Some(s) if s.is_finite() && (0.0..=SLEEP_MAX_SECONDS).contains(&s) => Ok(()),
            _ => Err(format!(
                "sleep: `seconds` must be a number from 0 to {SLEEP_MAX_SECONDS}, not {}",
                describe(seconds)
            )),
        },
    }
}

/// The longest JSON text of a client's value a refusal quotes whole, and
/// the length of the head it quotes of a longer one, in bytes.
pub(super) const PREVIEW_BYTES: usize = 48;

/// A client's refused value in words: its JSON text whole when that is at
/// most `PREVIEW_BYTES`; otherwise the head of its JSON text, then its
/// JSON type and its size. A refusal never echoes a client's value whole:
/// a response frame has the request's bound (`MAX_FRAME_BYTES`), and each
/// escape grows the text, so a value that fits a request may not fit
/// the refusal that quotes it, and the refusal would be lost. A string's
/// size is its UTF-8 bytes, the measure a segment's bound uses; any other
/// value's is the bytes of its JSON text.
pub(super) fn describe(value: &Value) -> String {
    if let Value::String(text) = value {
        return describe_str(text);
    }
    let what = match value {
        Value::Null => "null",
        Value::Bool(_) => "a boolean",
        Value::Number(_) => "a number",
        Value::String(_) => "a string",
        Value::Array(_) => "an array",
        Value::Object(_) => "an object",
    };
    preview(value, |json_bytes| {
        format!("{what} of {json_bytes} bytes as JSON")
    })
}

/// `describe` for a value that is a string already (a kind, an account
/// selector), without building a `Value` of it.
pub(super) fn describe_str(text: &str) -> String {
    preview(text, |_| format!("a string of {} bytes", text.len()))
}

/// The JSON text of `value` whole if it is short; else its head, then
/// `size` given the text's whole length. One pass that keeps only the
/// head, so a large value is never copied to describe it.
fn preview<T: serde::Serialize + ?Sized>(value: &T, size: impl FnOnce(usize) -> String) -> String {
    /// A writer that counts everything and keeps the first bytes.
    struct Head {
        kept: Vec<u8>,
        total: usize,
    }
    impl std::io::Write for Head {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            let room = (PREVIEW_BYTES + 1).saturating_sub(self.kept.len());
            self.kept.extend_from_slice(&buf[..room.min(buf.len())]);
            self.total += buf.len();
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut head = Head {
        kept: Vec::new(),
        total: 0,
    };
    // Serializing a `Value` or a `str` fails only on the writer, which
    // never does.
    let _ = serde_json::to_writer(&mut head, value);
    let end = head.kept.len().min(PREVIEW_BYTES);
    let kept = &head.kept[..end];
    let text = match std::str::from_utf8(kept) {
        Ok(text) => text,
        // Cut inside a character: keep what precedes it.
        Err(e) => std::str::from_utf8(&kept[..e.valid_up_to()]).unwrap_or(""),
    };
    if head.total <= PREVIEW_BYTES {
        text.to_string()
    } else {
        format!("{text}… ({})", size(head.total))
    }
}

/// The longest message of an error a refusal quotes, in bytes: the
/// longest the decoder writes for a value it names by type (an unknown
/// `req`, which lists the fifteen this version reads) is about 300.
pub(super) const MESSAGE_MAX_BYTES: usize = 512;

/// C127 — An error's message, bounded: whole when it is at most
/// `MESSAGE_MAX_BYTES`; else its head, cut on a character boundary, its
/// whole length, and `tail` (where the cut text said where it went
/// wrong). The decoder's message for a frame that is not a request quotes
/// the mistyped value whole, Debug-escaped, so a value that fits the
/// request frame made a refusal over the response frame, and the refusal
/// was lost. Its message has no one shape to find the value in (a string
/// is quoted, a variant or a field is in backticks), so the whole text is
/// bounded, and its head keeps the decoder's words and the value's type.
/// One pass that keeps only the head.
pub(super) fn bounded_message(error: &dyn std::fmt::Display, tail: &str) -> String {
    /// A writer that counts everything and keeps the head whole.
    struct Head {
        kept: String,
        cut: bool,
        total: usize,
    }
    impl std::fmt::Write for Head {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            self.total += s.len();
            if !self.cut {
                let room = MESSAGE_MAX_BYTES - self.kept.len();
                let mut end = room.min(s.len());
                while !s.is_char_boundary(end) {
                    end -= 1;
                }
                self.kept.push_str(&s[..end]);
                self.cut = end < s.len();
            }
            Ok(())
        }
    }
    let mut head = Head {
        kept: String::new(),
        cut: false,
        total: 0,
    };
    // `Head` never fails; a `Display` that does leaves what it wrote.
    let _ = std::fmt::write(&mut head, format_args!("{error}"));
    if head.cut {
        format!(
            "{}… (a message of {} bytes, cut){tail}",
            head.kept, head.total
        )
    } else {
        head.kept
    }
}

/// The most bytes a submit's `params` may take as JSON. They are stored
/// and echoed as submitted (C7), so without a bound one submit of junk
/// made `list` larger than the response frame, and the queue kept it.
/// The largest legitimate params are an `apply`'s, one tuple per action
/// of a plan, and a plan is one (realm, league): the owner's Standard,
/// 3,347 tabs (3,009 of them map and unique substashes, N47) and 59
/// characters, is 3,408 actions, about 370 KB, or 560 KB with a 64-byte
/// league name. 8 MiB is over twenty times that, and an eighth of the
/// frame.
pub(super) const PARAMS_MAX_BYTES: usize = 8 << 20;

/// The most actions one `apply` may carry. Each becomes a child job, so
/// the count, not the bytes, is what grows the queue: tiny tuples under
/// `PARAMS_MAX_BYTES` reached about 381,000 children, enough to put
/// `list` past its frame. Measured at this bound, one apply's `list` is
/// about 9 MiB with tiny tuples, 15 MiB with realistic ones, and 28 MiB
/// (44% of the frame) at worst: a 128-byte submitter and params just
/// under `PARAMS_MAX_BYTES`, which the parent's own entry carries whole.
/// Several applies together can still outgrow the frame.
/// The bound guards the frame, not a plan's size: the planner has no size limit
/// of its own, and a plan is one (realm, league), the largest observed,
/// the owner's Standard, at most 3,408 actions (two listings, 3,347 tabs
/// by N47, the realm's 59 characters by N42). A heavy account, with a remove-only map tab from
/// each of some 35 leagues, is estimated at 10,000 to 12,000; 50,000 is
/// four to five times that.
pub(super) const APPLY_MAX_ACTIONS: usize = 50_000;

/// C127 — A submit's `params` are at most `PARAMS_MAX_BYTES` as JSON,
/// judged after the checks that name a param, so a value one of them
/// refuses is refused in its words. The refusal names the size, never
/// the value.
pub(super) fn admit_params_size(params: &Value) -> Result<(), Refusal> {
    let size = json_len(params);
    if size <= PARAMS_MAX_BYTES {
        return Ok(());
    }
    Err(Refusal::new(
        ErrorKind::Refused,
        format!(
            "params of {size} bytes as JSON exceed the bound of {PARAMS_MAX_BYTES} bytes; \
submit the work in parts"
        ),
    ))
}

/// The most bytes a submit's `submitted_by` may take. It is stored and
/// echoed like its params; a real one is a frontend's name and its pid
/// (`cli:12345`, `acquisition-verbs`' `jobs.rs`), a dozen bytes.
pub(super) const SUBMITTER_MAX_BYTES: usize = 128;

/// C127 — A submit's `submitted_by` is at most `SUBMITTER_MAX_BYTES`; the
/// refusal describes it, never echoes it.
pub(super) fn admit_submitter(submitted_by: &str) -> Result<(), Refusal> {
    if submitted_by.len() <= SUBMITTER_MAX_BYTES {
        return Ok(());
    }
    Err(Refusal::new(
        ErrorKind::Refused,
        format!(
            "submitted_by must be at most {SUBMITTER_MAX_BYTES} bytes, not {}",
            describe_str(submitted_by)
        ),
    ))
}

/// C136 — The submitter the daemon's own work carries: the login's
/// profile fetch (`login.rs`), which calls `submit` directly and never
/// passes the client's door.
pub(super) const DAEMON_SUBMITTER: &str = "daemon";

/// C136 — A client's submit may not carry the daemon's own submitter, so
/// a rule keyed on it (C50's lost login, at restore) rests on a mark no
/// client can forge. Judged at the client's door (`server.rs`), before an
/// id exists; the refusal says the rule, never the value.
pub(super) fn admit_client_submitter(submitted_by: &str) -> Result<(), Refusal> {
    if submitted_by != DAEMON_SUBMITTER {
        return Ok(());
    }
    Err(Refusal::new(
        ErrorKind::Refused,
        "this submitted_by is reserved for the daemon's own work and a client cannot \
submit under it; name the frontend instead"
            .to_string(),
    ))
}

/// C127 — Admission at the client's door (`Request::Submit`, in
/// `server.rs`), before account resolution and before an id exists: the
/// kind is a row of `KINDS` a client may name in this provider mode, and
/// its params pass the row's checks. The daemon's own submissions call
/// `submit` directly and never pass this door; `submit` still judges an
/// `apply`'s tuples.
///
/// Before an id exists the door refuses an unknown kind, a mock-only kind
/// in real mode, a path param missing where
/// required, too long, or not one segment as any server reads it
/// ([`admit_segments`]), a `sleep` beyond its bound ([`check_sleep`], the
/// row's check), and params over theirs ([`admit_params_size`] and
/// [`admit_submitter`], in `submit_and_mark`, before the insert).
pub(super) fn admit_client(kind: &str, params: &Value, real: bool) -> Result<(), Refusal> {
    let refused = |message: String| Refusal::new(ErrorKind::Refused, message);
    let Some(row) = KINDS.iter().find(|row| row.kind == kind) else {
        return Err(refused(format!(
            "unknown job kind {}; a client may submit: {}",
            describe_str(kind),
            client_kinds(real)
        )));
    };
    match door(row.kind) {
        Door::MockOnly if real => {
            return Err(refused(format!(
                "{kind} is a mock-only kind and is refused in real mode"
            )));
        }
        Door::MockOnly | Door::Client => {}
    }
    admit_segments(kind, params).map_err(refused)?;
    if let Some(check) = row.check {
        check(params).map_err(refused)?;
    }
    Ok(())
}

/// C164 — A client's stash job for tab `id` (and substash `sub`) of
/// `realm` and `league`, judged against the account's stored listing of
/// them: the tab must stand in it (a tab the listing dropped, or names
/// under a retired parent, is not among its tabs); a substash is judged
/// only where the stored rows name the tab's substashes, so one of a tab
/// never fetched, or a folder, is admitted. The words name what left it
/// out, its age at `now` (the store's clock, as `tabs` says it), the
/// value described, never echoed whole (C127), and the fetch that makes
/// the retry pass: for a tab, the
/// league's listing and the `stashes` job that fetches it again; for a
/// substash, its parent's stored rows, as old as the parent's last fetch,
/// and a `stash` job for the parent, since a `stashes` job keeps them.
/// Judged in `admit_listed` (`kinds.rs`), after
/// the account resolves and before an id exists; the daemon's own
/// submissions never pass it. This and the account index are what the
/// daemon reads of the store at its door, so a change to the store's
/// `StashListing` reaches here.
pub(super) fn judge_listed(
    listing: &acquisition_store::StashListing,
    realm: &str,
    league: &str,
    id: &str,
    sub: Option<&str>,
    now: i64,
) -> Result<(), String> {
    // the league a client sent, quoted bounded as the tab is (C127); the
    // realm is one the door names
    let league = describe_str(league);
    let Some(tab) = listing.tabs.iter().find(|t| t.id == id) else {
        return Err(format!(
            "the stash listing stored for {realm} {league} (fetched {}) names no tab {} that stands; \
a stashes job for {realm} {league} fetches the listing again",
            acquisition_store::age::ago(now, Some(listing.fetched_at)),
            describe_str(id)
        ));
    };
    let Some(sub) = sub else { return Ok(()) };
    let mut subs = listing
        .tabs
        .iter()
        .filter(|t| {
            !acquisition_store::is_folder_type(&tab.r#type) && t.parent.as_deref() == Some(id)
        })
        .peekable();
    if subs.peek().is_none() || subs.any(|t| t.id == sub) {
        return Ok(());
    }
    let parent = describe_str(id);
    Err(format!(
        "the substashes stored for tab {parent} of {realm} {league} (fetched {}) name no substash {} \
that stands; a stash job for tab {parent} fetches its substashes again",
        acquisition_store::age::ago(now, tab.fetched_at),
        describe_str(sub)
    ))
}

/// A child submission's parent is no longer there to take it.
fn parent_gone(parent: JobId) -> Refusal {
    Refusal::new(ErrorKind::Refused, format!("parent job {parent} is gone"))
}
