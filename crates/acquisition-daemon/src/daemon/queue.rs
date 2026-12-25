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
//!   daemon. It answers for what memory let go (`Daemon::evict_tree`,
//!   `Daemon::result_of`). Ids continue from the table's sequence
//!   (`AUTOINCREMENT`, never reused, so a stale `acq result <id>` can
//!   never name a different job).
//!
//!   A queue **write** failure is sticky, at runtime and at the restore
//!   alike: new submits are refused and the dispatcher stops picking,
//!   while running jobs finish. Retention's prune is not such a write
//!   (`restore_jobs`). A write that fails takes nothing new: a submit's
//!   rolls its id back (a job exists only once its row does), and a
//!   `waiting→running` one reverts the job and hands off no send (C225);
//!   `cancel` and `set-priority` report it instead of claiming success.
//!   The accepted residual is what a job already running does: its
//!   outcome, a 429's requeue and a parent's deferred result stand in
//!   memory with disk still saying running, and the next daemon restores
//!   the row as `restore_jobs` says. The send already happened, so
//!   refusing to finish it would record nothing at all.
//!
//!   Outcomes are stored verbatim, bodies included (a full refresh is
//!   ~50 MB, bounded by retention's prune at start, `start.rs`), and
//!   uncompressed: compression would cost a crate and make the column
//!   unreadable in `sqlite3`. The world lock (C83) is taken before
//!   `daemon.db` opens, and a daemon that cannot take it refuses to start.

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

/// C6: the finished rows the job list reads under one take of the
/// table's lock, which every state change's persist waits on: the page
/// bounds that wait to one short read, however long the daemon has run.
pub(super) const LIST_PAGE: usize = 256;

/// C166: the most bytes of rows, as JSON, one page of the job list
/// carries, by each row's [`row_bound`]: half the frame
/// ([`MAX_FRAME_BYTES`]), so a page fits its frame whatever its row
/// count, the rest of the answer being under a kilobyte. A page carries
/// at least one row when any remain, and one always fits: its params are
/// at most [`PARAMS_MAX_BYTES`], an eighth of the frame.
pub(super) const LIST_PAGE_BUDGET: usize = MAX_FRAME_BYTES / 2;

/// C166: one page of the job list ([`Daemon::job_page`]).
#[derive(Debug)]
pub(super) struct JobPage {
    pub(super) jobs: Vec<JobInfo>,
    pub(super) next: Option<JobId>,
    pub(super) counts: ListCounts,
}

/// C166: one more job of `state` in `counts`.
pub(super) fn tally(counts: &mut ListCounts, state: JobState) {
    counts.total += 1;
    *match state {
        JobState::Running => &mut counts.running,
        JobState::Waiting => &mut counts.waiting,
        JobState::Done => &mut counts.done,
        JobState::Failed => &mut counts.failed,
        JobState::Cancelled => &mut counts.cancelled,
        JobState::Skipped => &mut counts.skipped,
    } += 1;
}

impl Shared {
    /// C166: the counts over every job of the list: memory's by state,
    /// the evicted beside them, and of the waiting jobs predicted to start
    /// later than now the soonest and the latest start, from `etas`. A
    /// waiting job `etas` leaves out has no estimate (C216, its route's
    /// trial is out) and may start before or after any other, so while
    /// one waits the counts name neither.
    pub(super) fn counts(&self, etas: &HashMap<JobId, u64>) -> ListCounts {
        let mut counts = self.evicted.clone();
        let mut unestimated = false;
        for e in self.jobs.values() {
            tally(&mut counts, e.info().state);
            if e.info().state != JobState::Waiting {
                continue;
            }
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
        if unestimated {
            counts.soonest_eta_seconds = None;
            counts.latest_eta_seconds = None;
        }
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

/// A writer that counts every byte and keeps the first `cap`, so a large
/// value is measured or quoted without a copy of it.
struct Head {
    kept: Vec<u8>,
    cap: usize,
    total: usize,
}

impl Head {
    fn new(cap: usize) -> Head {
        Head {
            kept: Vec::new(),
            cap,
            total: 0,
        }
    }

    /// Whether there was more than is kept.
    fn cut(&self) -> bool {
        self.total > self.cap
    }

    /// The text kept, short of a character the cap cut.
    fn text(&self) -> &str {
        let whole = match std::str::from_utf8(&self.kept) {
            Ok(_) => self.kept.len(),
            Err(e) => e.valid_up_to(),
        };
        std::str::from_utf8(&self.kept[..whole]).unwrap_or("")
    }
}

impl std::io::Write for Head {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let room = self.cap - self.kept.len();
        self.kept.extend_from_slice(&buf[..room.min(buf.len())]);
        self.total += buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The bytes `value` takes as JSON, counted without building it.
pub(super) fn json_len(value: &impl serde::Serialize) -> usize {
    let mut head = Head::new(0);
    // Serializing to a writer that never fails fails only on a value with
    // no JSON form, which a job is not; such a value counts what it wrote.
    let _ = serde_json::to_writer(&mut head, value);
    head.total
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
    /// It is open and its kind is none this daemon runs ([`known_kind`]),
    /// as an earlier build's may be: it cannot be run. A finished row's
    /// kind is a label, and reads.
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

    /// Take the previous lifetime's open jobs from `daemon.db` (C6),
    /// before the dispatcher starts: retention's prune first, then every
    /// open row and an open parent's finished children (its summary counts
    /// them), each decided by the first arm below that takes it. A
    /// waiting job no arm takes resumes as it was.
    ///
    /// A read failure is fatal to startup, like an unopenable file: a
    /// daemon that cannot see the previous lifetime's rows would reissue
    /// ids from 1 against them. A write that fails trips the sticky queue
    /// failure and the restore goes on. The prune's failure is logged and
    /// not sticky: it deletes only terminal rows memory never holds, so
    /// it leaves no job that memory and disk disagree on.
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
        match &marker {
            Some(path) if !every_write_landed => self.log(&format!(
                "FAULT: the marker {} is kept: a write of the restore could not be made, its job's failure among those it may have been",
                path.display()
            )),
            Some(path) => {
                if let Err(e) = std::fs::remove_file(path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    self.log(&format!(
                        "FAULT: the marker {} could not be removed: {e}",
                        path.display()
                    ));
                }
            }
            None => {}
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
    /// `Shared::restored`), by id; never an earlier lifetime's other
    /// finished jobs. Memory is read first and the table after, outside
    /// `shared`, its lock taken per page of [`LIST_PAGE`] rows. That loses
    /// nothing: a row is written before its job leaves memory, so a job
    /// evicted while the pages are read was in memory at the first read
    /// and is listed from there.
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
        let finished = read().map_err(|e| unread_queue(&e))?;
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
    /// of the list, whatever `state` pages.
    ///
    /// Read as `job_list` reads. Paging adds no loss: ids are stable and
    /// never reused, so the pages of `all` list each job that existed at
    /// the first page once. Under `open`, a job that finishes between
    /// pages leaves the list; under `finished`, one that finishes above
    /// the page being read is not on it.
    ///
    /// The page is chosen before any row is built, from each candidate's
    /// id and [`row_bound`], and only the rows it carries are built: one
    /// whose state no longer matches by then is left off. Each source
    /// names `limit + 1` candidates, so a page knows whether a job remains
    /// below it.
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
                while rows.len() < wanted {
                    let page = self
                        .jobs_db
                        .lock()
                        .unwrap()
                        .finished_sizes_below(first, from, LIST_PAGE)?;
                    let last = page.last().map(|row| row.id);
                    let full = page.len() == LIST_PAGE;
                    rows.extend(page.into_iter().filter(|row| !held.contains(&row.id)));
                    rows.truncate(wanted);
                    match last {
                        Some(id) if full => from = id,
                        _ => break,
                    }
                }
                // What the restore brought back, by its ids, newest
                // first.
                let most = rows.len() + wanted;
                for ids in restored.rchunks(LIST_PAGE) {
                    if rows.len() >= most {
                        break;
                    }
                    rows.extend(self.jobs_db.lock().unwrap().finished_sizes(ids)?);
                    rows.truncate(most);
                }
                Ok(rows)
            };
            let rows = sizes().map_err(|e| unread_queue(&e))?;
            candidates.extend(rows.into_iter().map(|row| {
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
                .map_err(|e| unread_queue(&e))?;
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
        admit_submit(&kind, &params, &submitted_by)?;
        self.submit_marked(
            kind,
            params,
            priority,
            submitted_by,
            account,
            None,
            false,
            |_, _| {},
        )
    }

    /// A client's submit, judged by [`admit_submit`] and refused under the
    /// insert's lock once the exit has begun (C133;
    /// [`Self::submit_marked`]).
    pub(super) fn submit_client(
        &self,
        kind: String,
        params: Value,
        priority: Priority,
        submitted_by: String,
        account: Option<String>,
    ) -> Result<JobId, Refusal> {
        admit_submit(&kind, &params, &submitted_by)?;
        self.submit_marked(
            kind,
            params,
            priority,
            submitted_by,
            account,
            None,
            true,
            |_, _| {},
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
        let parents: HashSet<JobId> = emits.iter().filter_map(|i| i.parent).collect();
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

/// The longest `sleep` the mock takes, in seconds: an hour is longer than
/// any demonstration or test wants, and a bound keeps the timer finite.
pub(super) const SLEEP_MAX_SECONDS: f64 = 3600.0;

/// C47, C127: whether `kind` is one this daemon runs: the kinds the
/// protocol lists for a client (`acquisition_protocol::job::CLIENT_KINDS`
/// and `MOCK_ONLY_KINDS`, which every frontend prints). An open stored
/// row of any other kind is one this daemon cannot read
/// ([`Unreadable::Kind`]). A new kind is added to one of those lists and
/// to its `target_of`, to [`segments`] and `admit_realm` (here), to
/// `route_for`, `may_send` and, where it is sent no HEAD first,
/// `NO_HEAD_ROUTES` (`routes.rs`), to `kind_needs_account` (`daemon.rs`),
/// to the run arms and apply's vocabulary (`kinds.rs`), and to the
/// store's `Endpoint::from_job`.
fn known_kind(kind: &str) -> bool {
    CLIENT_KINDS.contains(&kind) || MOCK_ONLY_KINDS.contains(&kind)
}

/// C127: the params `kind` renders each as exactly one path segment
/// (`route_for`), and whether its URL cannot be rendered without it.
fn segments(kind: &str) -> &'static [(&'static str, bool)] {
    match kind {
        "character" => &[("name", true)],
        "stashes" => &[("league", false)],
        "stash" => &[("league", false), ("id", true), ("sub", false)],
        _ => &[],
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

/// C127 — The kind's segment params, judged: each one its URL requires is
/// present, and each one present is a string that is exactly one path
/// segment. `route_for` renders no URL for params this refuses, and a
/// job's failure then says these words.
pub(super) fn admit_segments(kind: &str, params: &Value) -> Result<(), String> {
    for &(name, required) in segments(kind) {
        match params.get(name) {
            None | Some(Value::Null) if required => {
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
/// `size` given the text's whole length.
fn preview<T: serde::Serialize + ?Sized>(value: &T, size: impl FnOnce(usize) -> String) -> String {
    let mut head = Head::new(PREVIEW_BYTES);
    // Serializing a `Value` or a `str` fails only on the writer, which
    // never does.
    let _ = serde_json::to_writer(&mut head, value);
    if head.cut() {
        format!("{}… ({})", head.text(), size(head.total))
    } else {
        head.text().to_string()
    }
}

/// The longest message of an error a refusal quotes, in bytes: the
/// longest the decoder writes for a value it names by type (an unknown
/// `req`, which lists the fifteen this version reads) is about 300.
pub(super) const MESSAGE_MAX_BYTES: usize = 512;

/// C127 — An error's message, bounded: whole when it is at most
/// `MESSAGE_MAX_BYTES`; else its head, its whole length, and `tail`
/// (where the cut text said where it went wrong). The decoder's message
/// for a frame that is not a request quotes the mistyped value whole,
/// Debug-escaped, so a value that fits the request frame could make a
/// refusal over the response frame. Its message has no one shape to find
/// the value in, so the whole text is bounded.
pub(super) fn bounded_message(error: &dyn std::fmt::Display, tail: &str) -> String {
    let mut head = Head::new(MESSAGE_MAX_BYTES);
    // `Head` never fails, and no error quoted here has a failing `Display`.
    let _ = std::io::Write::write_fmt(&mut head, format_args!("{error}"));
    if head.cut() {
        format!(
            "{}… (a message of {} bytes, cut){tail}",
            head.text(),
            head.total
        )
    } else {
        head.text().to_string()
    }
}

/// The most bytes a submit's `params` may take as JSON: they are stored
/// and echoed as submitted (C7), so unbounded junk would outgrow the
/// response frame. The largest legitimate ones are an `apply`'s, one
/// tuple per action of a plan: the largest known plan, 3,408 actions, is
/// 560 KB with a 64-byte league name. 8 MiB is over ten times that, and
/// an eighth of the frame.
pub(super) const PARAMS_MAX_BYTES: usize = 8 << 20;

/// The most actions one `apply` may carry. Each becomes a child job, so
/// the count, not the bytes, is what grows the queue and the parent's
/// answer. It guards the frame, not a plan's size: the largest known plan
/// is 3,408 actions (one realm and league of 3,347 tabs, N47, and 59
/// characters, N42), a heavy account is estimated at 12,000, and 50,000
/// is four times that.
pub(super) const APPLY_MAX_ACTIONS: usize = 50_000;

/// A root submit's admission, before a job id exists, so a refusal
/// admits nothing: an `apply`'s vocabulary and budget (C43), a realm the
/// kind's family does not take, and the sizes of its params and its
/// submitter (C127).
fn admit_submit(kind: &str, params: &Value, submitted_by: &str) -> Result<(), Refusal> {
    if kind == "apply" {
        validate_apply(params)?;
    }
    admit_realm(kind, params)?;
    admit_params_size(params)?;
    admit_submitter(submitted_by)
}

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
/// `server.rs`), before account resolution and before an id exists: an
/// unknown kind, a mock-only kind in real mode, a path param no URL takes
/// ([`admit_segments`]) and a `sleep` beyond its bound ([`check_sleep`])
/// are refused. What every root submit is judged by is `submit_client`'s;
/// the daemon's own submissions never pass this door.
pub(super) fn admit_client(kind: &str, params: &Value, real: bool) -> Result<(), Refusal> {
    let refused = |message: String| Refusal::new(ErrorKind::Refused, message);
    if !known_kind(kind) {
        return Err(refused(format!(
            "unknown job kind {}; a client may submit: {}",
            describe_str(kind),
            client_kinds(real)
        )));
    }
    if real && MOCK_ONLY_KINDS.contains(&kind) {
        return Err(refused(format!(
            "{kind} is a mock-only kind and is refused in real mode"
        )));
    }
    admit_segments(kind, params).map_err(refused)?;
    if kind == "sleep" {
        check_sleep(params).map_err(refused)?;
    }
    Ok(())
}

/// C164 — A client's stash job for tab `id` (and substash `sub`) of
/// `realm` and `league`, judged against the account's stored listing of
/// them: the tab must stand in it; a substash is judged only where the
/// stored rows name the tab's substashes, so one of a tab never fetched,
/// or a folder, is admitted. The words name what left it out, its age at
/// `now` (the store's clock, as `tabs` says it), the value described,
/// never echoed whole (C127), and the fetch that makes the retry pass: a
/// `stashes` job for a tab, and for a substash a `stash` job for its
/// parent, since a `stashes` job keeps the parent's stored rows.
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
