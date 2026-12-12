//! The dispatcher and a job's life: picking what runs, running it,
//! concluding it, and finishing its parent. C148: nothing is picked
//! before the start's restore lands (the fifth landing), which wakes the
//! dispatcher for the jobs the queue restored.
//!
//! Rulings: `decisions/daemon.md`, `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C23** (a parent job submits children): children exist only once
//!   their parent runs, so a progress denominator grows while a client
//!   watches ("0/1", then "8/8", and again when each map/unique tab lands):
//!   any progress UI must expect the tree to widen.

use super::*;

/// What `execute` hands back to `process`.
pub(super) enum Exec {
    Done(Outcome),
    RateLimited(String),
    /// C25: the job was turned away before its send, for this cause (a
    /// halt, the exit, another job's turn); nothing of it reached GGG.
    /// It is waiting, as it was, with no retry spent (C225).
    TurnedAway(String),
}

tokio::task_local! {
    /// C134: the job whose task is being polled, set by `run_active` for
    /// the whole of `process`. A panic happens inside a poll, on the
    /// polling thread, so the panic hook reads it there (`try_with`)
    /// and its fault marker names the job; outside a job's task it is
    /// unset and the hook writes no marker. No job spawns a task of its
    /// own, so the daemon's half of every send a job makes is polled
    /// under it; the one thread a job hands work to, a landing's blocking
    /// thread, runs under it too (`spawn_landing`, C148). The HTTP library's half is not: hyper-util spawns the
    /// connection tasks that read and parse GGG's bytes, and a panic in
    /// one of them writes no marker: its job, running with its request
    /// out, fails at the next start as any cut send does (C225).
    pub(super) static RUNNING_JOB: JobId;
}

pub(super) fn may_requeue_429(retries: u32, cancel_requested: bool) -> bool {
    retries < MAX_429_RETRIES && !cancel_requested
}

/// C23: a parent's held success with its children's tally added to its
/// payload, as a success carries it. C47: the held result is read from a
/// running parent's row at a restore, and a payload that is no object
/// (nor null, which becomes one) has no place for the tally: the parent
/// fails as holding a row this daemon cannot read
/// ([`unreadable_held_result`]), never a panic at every start.
fn success_with_tally(pid: JobId, mut payload: Value, tally: Children) -> Outcome {
    if payload.is_null() {
        payload = json!({});
    }
    match payload.as_object_mut() {
        Some(fields) => {
            fields.insert("children".into(), json!(tally));
            Outcome::Success { payload }
        }
        None => unreadable_held_result(pid, tally),
    }
}

/// C23: a held failure's own tally (the restore's unreadable children)
/// added to memory's; `false`, `tally` unchanged, where a count would
/// pass what a count can hold, which only a row can give (C47).
fn add_held(tally: &mut Children, held: Children) -> bool {
    let (Some(done), Some(failed), Some(cancelled)) = (
        tally.done.checked_add(held.done),
        tally.failed.checked_add(held.failed),
        tally.cancelled.checked_add(held.cancelled),
    ) else {
        return false;
    };
    (tally.done, tally.failed, tally.cancelled) = (done, failed, cancelled);
    tally.failed_ids.extend(held.failed_ids);
    tally.failed_ids.sort_unstable();
    true
}

/// C47: parent `pid`'s held result, as its row gave it, cannot be read
/// by this daemon: the parent fails as a row this daemon cannot read
/// does, in the words the restore gives a tree holding one, with the
/// tally memory built (C23).
fn unreadable_held_result(pid: JobId, tally: Children) -> Outcome {
    Outcome::Failure {
        error: format!(
            "its tree holds job {pid}, whose stored row this daemon cannot read; the build that wrote it can read it"
        ),
        kind: Some(FailureKind::Internal),
        children: Some(tally),
        payload: None,
    }
}

/// C25: whether a job is still wanted: open, and no cancel asked of it.
/// A cancel ends a waiting job at once and flags a running one, so this
/// is the one question a job's turn and a refresh's two checks ask.
pub(super) fn wanted(entry: &Entry) -> bool {
    !entry.info().state.is_terminal() && !entry.cancel_requested()
}

/// C225 — a job's turn at the choke point's step: the daemon's lock held
/// through the step, so a cancel, a change of priority and the row's
/// write are one lock's. Entered, it turns away a job no longer wanted
/// and a waiting job that another waiting job of its lane is ahead of
/// (rule 5: a lane takes its waiting job of the highest priority; the
/// dispatcher then picks that one). Asked to begin, it writes the row
/// running ([`Daemon::begin_in`]); the job's event is emitted once the
/// locks are released.
pub(super) struct JobTurn<'a> {
    pub(super) daemon: &'a Daemon,
    pub(super) id: JobId,
}

impl Turn for JobTurn<'_> {
    fn enter(&self) -> Result<Box<dyn Entered + '_>, SendError> {
        let (daemon, id) = (self.daemon, self.id);
        let shared = daemon.shared.lock().unwrap();
        let Some(me) = shared.jobs.get(&id).filter(|e| wanted(e)) else {
            return Err(SendError::Cancelled);
        };
        if me.info().state == JobState::Waiting {
            let lane = daemon.serial_key(me);
            let ahead = shared
                .queue_order()
                .into_iter()
                .take_while(|&q| q != id)
                .find(|q| {
                    shared
                        .jobs
                        .get(q)
                        .is_some_and(|e| daemon.serial_key(e) == lane)
                });
            if let Some(ahead) = ahead {
                return Err(SendError::Halted(format!(
                    "job {ahead} is ahead of it on its rate limit"
                )));
            }
        }
        Ok(Box::new(JobEntered {
            daemon,
            id,
            shared: Some(shared),
            began: None,
        }))
    }
}

struct JobEntered<'a> {
    daemon: &'a Daemon,
    id: JobId,
    /// `None` only as the turn is dropped.
    shared: Option<std::sync::MutexGuard<'a, Shared>>,
    began: Option<JobInfo>,
}

impl Entered for JobEntered<'_> {
    fn begin(&mut self) -> bool {
        let Some(shared) = self.shared.as_mut() else {
            return false;
        };
        match self.daemon.begin_in(shared, self.id) {
            Some(began) => {
                self.began = began;
                true
            }
            None => false,
        }
    }
}

impl Drop for JobEntered<'_> {
    fn drop(&mut self) {
        drop(self.shared.take());
        if let Some(info) = self.began.take() {
            self.daemon.emit(info);
        }
    }
}

impl Daemon {
    // ---- dispatcher -----------------------------------------------------

    /// Starts at most one task per scheduling key. The choke point's step
    /// (C222, P-B's bound), not this dispatcher, owns the send bound. Woken by submits, completions,
    /// and reprioritization.
    pub(super) async fn dispatcher(self: Arc<Self>) {
        loop {
            let picks = self.pick_runnable();
            for id in picks {
                tokio::spawn(self.clone().run_active(id));
            }
            self.work.notified().await;
        }
    }

    /// Waiting jobs, in dispatch order, that can start a task right now.
    pub(super) fn pick_runnable(&self) -> Vec<JobId> {
        // C133: an exiting daemon starts nothing, of any kind, and a job
        // its halt turned away is not picked again at once (the drain
        // would spin). The queue is the next
        // daemon's. Asked before the lock: the exit wakes the dispatcher,
        // and a wake must not park a worker behind a keyring prompt
        // holding `shared`.
        if self.exit.begun() {
            return Vec::new();
        }
        // C148: nothing starts before the start's restore lands: a job the
        // queue restored (C6) would read a session that is not there yet
        // and fail as not logged in. The landing wakes the dispatcher.
        if !self.restore_landed() {
            return Vec::new();
        }
        let mut s = self.shared.lock().unwrap();
        // A failed queue means no new dispatch at all: every transition
        // a job makes from here would widen the memory/disk divergence.
        if self.queue_failed().is_some() {
            return Vec::new();
        }
        let mut busy: HashSet<String> = s.active_jobs.values().cloned().collect();
        let halted = self.rails().halted().is_some();
        let mut picks = Vec::new();
        for id in s.queue_order() {
            let entry = &s.jobs[&id];
            let route = self.keyed_route_for(
                &entry.info().kind,
                &entry.info().params,
                entry.info().account.as_deref(),
            );
            // A halted daemon (the rails, `rails.rs`) sends nothing:
            // network jobs wait, on disk, for the next daemon, and so does
            // the kind with no route that may still send (`whoami`'s
            // refresh). A job a halt turned away after its pick (C25) is
            // so not picked again at once.
            if halted && Self::may_send(route.is_some(), &entry.info().kind) {
                continue;
            }
            let key = self.serial_key(entry);
            if busy.contains(&key) {
                continue;
            }
            busy.insert(key.clone());
            picks.push((id, key));
        }
        for (id, key) in &picks {
            s.active_jobs.insert(*id, key.clone());
        }
        picks.into_iter().map(|(id, _)| id).collect()
    }

    async fn run_active(self: Arc<Self>, id: JobId) {
        RUNNING_JOB.scope(id, self.process(id)).await;
        self.shared.lock().unwrap().active_jobs.remove(&id);
        self.work.notify_one();
    }

    /// One picked job's run. C225: a job that sends is waiting until its
    /// own request is handed off, so nothing here writes its row or waits
    /// for its lane: its token, its lane, the spacing, a closure and its
    /// route's opening HEAD are the choke point's one wait, and its turn
    /// ([`JobTurn`]) writes the row running inside the step that starts
    /// the send. A job that never sends is running from here.
    async fn process(self: &Arc<Self>, id: JobId) {
        let ready = self.choke.now();
        let (route, account, kind, params) = {
            let s = self.shared.lock().unwrap();
            match s.jobs.get(&id) {
                Some(e) if e.info().state == JobState::Waiting => (
                    self.keyed_route_for(
                        &e.info().kind,
                        &e.info().params,
                        e.info().account.as_deref(),
                    ),
                    e.info().account.clone(),
                    e.info().kind.clone(),
                    e.info().params.clone(),
                ),
                _ => return,
            }
        };
        if Self::may_send(route.is_some(), &kind) {
            // A halted daemon (C25) sends nothing, and the pick passes
            // the job over for the lifetime.
            if self.rails().halted().is_some() {
                return;
            }
        } else if !self.begin(id) {
            return;
        }

        let route = route.map(|(route, _)| route);
        let outcome = match self
            .execute(id, &kind, params, route, account.as_deref(), ready)
            .await
        {
            Exec::Done(outcome) => outcome,
            Exec::RateLimited(evidence) => {
                // P-A: a 429 is recovered from, not surfaced — unless it keeps
                // happening. Its answer closed its lane for its Retry-After
                // and a minute (C216); putting the job back to waiting (it
                // keeps its place: order is priority, then id) makes it go
                // out once that closure ends, with the ETA visible meanwhile.
                let requeued = {
                    let mut s = self.shared.lock().unwrap();
                    let Some(entry) = s.jobs.get_mut(&id) else {
                        return;
                    };
                    if may_requeue_429(entry.info().retries, entry.cancel_requested()) {
                        entry.requeue_429();
                        self.persist(entry);
                        Some(entry.info().clone())
                    } else {
                        None
                    }
                };
                match requeued {
                    Some(info) => {
                        self.note_error(&format!(
                            "job {id} ({kind}): rate limited (429), re-queued behind its closure (retry {}/{MAX_429_RETRIES}): {evidence}",
                            info.retries
                        ));
                        self.emit(info);
                        return; // scheduling key released; re-pick after the closure
                    }
                    None => Outcome::failure(
                        FailureKind::RateLimited,
                        format!(
                            "rate limited (429) {MAX_429_RETRIES} times; giving up: {evidence}"
                        ),
                    ),
                }
            }
            // C25: turned away before its send. Its row was never written
            // running, so there is nothing to undo: it is waiting, in
            // memory and on disk, with no retry spent, and its key is
            // given back on return.
            Exec::TurnedAway(cause) => {
                self.log(&format!(
                    "job {id} ({kind}): turned away before its send, still waiting with no retry spent: {cause}"
                ));
                return;
            }
        };
        // A cancel ends a waiting job at once (`cancel`), and what its
        // task then returns is no second ending.
        if !self.is_open(id) {
            return;
        }
        if let Outcome::Failure { error, .. } = &outcome {
            self.note_error(&format!("job {id} ({kind}): {error}"));
        }
        self.conclude(id, outcome);
    }

    /// C225 — the one place a job's row is written running: `id` started,
    /// its row written, under `shared`. `None` where the row could not be
    /// written: memory is as it was (C165, no start that did not happen),
    /// and the queue's failure is sticky (C6). `Some(None)` for a job
    /// already running, or gone.
    fn begin_in(&self, s: &mut Shared, id: JobId) -> Option<Option<JobInfo>> {
        let Some(entry) = s.jobs.get_mut(&id) else {
            return Some(None);
        };
        if entry.info().state != JobState::Waiting {
            return Some(None);
        }
        let first_start = entry.info().times.started_at;
        entry.start(self.unix_now());
        if !self.persist(entry) {
            entry.revert_start(first_start);
            return None;
        }
        Some(Some(entry.info().clone()))
    }

    /// [`Self::begin_in`] for a job that starts with no send of its own:
    /// a kind that never sends, at its pick, and `whoami` once it holds
    /// its token. `false`: it did not start, and does not run.
    pub(super) fn begin(&self, id: JobId) -> bool {
        let began = {
            let mut s = self.shared.lock().unwrap();
            if !s.jobs.get(&id).is_some_and(wanted) {
                return false;
            }
            self.begin_in(&mut s, id)
        };
        match began {
            Some(info) => {
                info.into_iter().for_each(|info| self.emit(info));
                true
            }
            None => false,
        }
    }

    /// Whether job `id` is open, so still its own task's to conclude: a
    /// cancel asked of it while it ran included (the one ending
    /// arbitrates that, [`Self::end`]).
    fn is_open(&self, id: JobId) -> bool {
        let s = self.shared.lock().unwrap();
        s.jobs
            .get(&id)
            .is_some_and(|e| !e.info().state.is_terminal())
    }

    /// A finished job's landing. A job that spawned children holds its
    /// own result until they're all done (its scheduling key is already
    /// given back so children can run); anything else finishes. A
    /// cancellation that landed during the fan-out is honored here, under
    /// the lock: the held result becomes `Cancelled`, so a parent
    /// cancelled after its last child was submitted can never report
    /// success.
    pub(super) fn conclude(&self, id: JobId, outcome: Outcome) {
        let has_children = {
            let mut s = self.shared.lock().unwrap();
            let spawned = s.jobs.values().any(|e| e.info().parent == Some(id));
            if spawned
                && let Some(entry) = s.jobs.get_mut(&id)
                && entry.info().state == JobState::Running
            {
                let held = if entry.cancel_requested() {
                    Outcome::Cancelled
                } else {
                    outcome.clone()
                };
                entry.hold(Some(held));
                self.persist(entry);
            }
            spawned
        };
        if has_children {
            self.maybe_finish_parent(id);
        } else {
            self.finish(id, outcome);
        }
    }

    /// If `pid` is waiting on children and none are left running, finish it
    /// with its held-back result plus a summary of what the children did.
    /// Only an open parent is finished: one that has ended is not ended
    /// again, whatever it holds (`Entry::from_row` keeps a held result on
    /// a running row alone, and `Daemon::end` changes nothing of an ended
    /// job). The held result and its tally are read before they are used
    /// (`success_with_tally`, `add_held`): a running parent's row gives
    /// them at a restore (C47).
    pub(super) fn maybe_finish_parent(&self, pid: JobId) {
        let final_outcome = {
            let mut s = self.shared.lock().unwrap();
            let Some(parent) = s.jobs.get(&pid) else {
                return;
            };
            if parent.info().state.is_terminal() || parent.deferred().is_none() {
                return;
            }
            let children: Vec<&Entry> = s
                .jobs
                .values()
                .filter(|e| e.info().parent == Some(pid))
                .collect();
            if children.iter().any(|e| !e.info().state.is_terminal()) {
                return;
            }
            let (mut done, mut failed, mut cancelled) = (0, 0, 0);
            let mut failed_ids = Vec::new();
            for c in &children {
                match c.info().state {
                    JobState::Done => done += 1,
                    JobState::Failed => {
                        failed += 1;
                        failed_ids.push(c.info().id);
                    }
                    _ => cancelled += 1,
                }
            }
            let total = children.len();
            // Sorted for every reader: the ids are the remedy's handles
            // (`acq result <id>`), and a HashMap's order is noise.
            failed_ids.sort_unstable();
            let tally = Children {
                done,
                failed,
                cancelled,
                failed_ids,
            };
            let deferred = s.jobs.get_mut(&pid).unwrap().take_deferred().unwrap();
            // C23: every parent failure carries the tally as a field, the
            // sentence kept for a reader; a success carries it in its
            // payload, as it always has.
            match deferred {
                Outcome::Success { payload } if failed == 0 && cancelled == 0 => {
                    success_with_tally(pid, payload, tally)
                }
                // Cancelled children mean the work was not completed; a
                // parent must not call that success.
                Outcome::Success { .. } if failed == 0 => Outcome::Failure {
                    error: format!("{cancelled} of {total} child jobs were cancelled"),
                    kind: Some(FailureKind::Children),
                    children: Some(tally),
                    payload: None,
                },
                // The counts in words; the ids ride in the tally alone,
                // never as prose a client reads back (C23).
                Outcome::Success { .. } => Outcome::Failure {
                    error: format!(
                        "{failed} of {total} child jobs failed, {done} done{}",
                        if cancelled > 0 {
                            format!(", {cancelled} cancelled")
                        } else {
                            String::new()
                        }
                    ),
                    kind: Some(FailureKind::Children),
                    children: Some(tally),
                    payload: None,
                },
                // A held failure (the interrupted fan-out a restart
                // installs, the parent's own, or one the restore installs
                // over a child it cannot read): its message and its kind
                // stand, and a tally of its own (the restore's unreadable
                // children, never entries) is added to memory's.
                Outcome::Failure {
                    error,
                    kind,
                    children: held,
                    ..
                } => {
                    let mut tally = tally;
                    if held.is_none_or(|held| add_held(&mut tally, held)) {
                        Outcome::Failure {
                            error,
                            kind,
                            children: Some(tally),
                            payload: None,
                        }
                    } else {
                        unreadable_held_result(pid, tally)
                    }
                }
                Outcome::Cancelled => Outcome::Cancelled,
            }
        };
        self.finish(pid, final_outcome);
    }

    /// A job's end, as a caller of [`Self::end`] finishes it once the lock
    /// is released: `maybe_finish_parent` lands here, and a test's
    /// `start_and_finish`.
    /// Emits the job's terminal info and tells its parent, after the lock.
    pub(super) fn finish(&self, id: JobId, outcome: Outcome) {
        let ended = {
            let mut s = self.shared.lock().unwrap();
            self.end(&mut s, id, outcome)
        };
        if let Some(ended) = ended {
            self.after_end(ended);
        }
    }

    /// What follows an [`Self::end`] once `shared` is released: the job's
    /// terminal event, then its parent told, so the parent's tally is
    /// built where it always is (`maybe_finish_parent`, C23).
    pub(super) fn after_end(&self, ended: Ended) {
        let parent = ended.info.parent;
        self.emit(ended.info);
        if let Some(pid) = parent {
            self.maybe_finish_parent(pid);
        }
    }

    /// C6: a concluded tree leaves memory, and the
    /// table answers for it. Called under `shared` wherever a job becomes
    /// terminal (`finish`, `cancel`) with that job's id. The tree is the
    /// one whose root `id` reaches by its parents in memory, a walk that
    /// ends: memory holds no chain of parents that returns to itself, as
    /// the restore takes no row on one (`Chain`, the one guard) and every
    /// job submitted since has a parent memory held before it. It leaves
    /// only when its root and every job under it are terminal, so a child stays
    /// until its parent concludes (the parent's tally scans its children),
    /// and a child's call finds its root still live and returns after a
    /// walk up its parents; a concluded root's tree is collected in one
    /// pass over memory (`Shared::tree`). A tree the restore brought back
    /// leaves as any other does: the job list reads its rows by the ids
    /// the restore took (`Shared::restored`). Every row was
    /// written at its job's last change, under this lock, before this
    /// call; a failed queue write is sticky, and once one has happened a
    /// row may say less than memory, so nothing leaves.
    pub(super) fn evict_tree(&self, s: &mut Shared, id: JobId) {
        if self.queue_failed().is_some() {
            return;
        }
        let mut root = id;
        while let Some(parent) = s.jobs.get(&root).and_then(|e| e.info().parent) {
            if !s.jobs.contains_key(&parent) {
                break;
            }
            root = parent;
        }
        if !s
            .jobs
            .get(&root)
            .is_some_and(|e| e.info().state.is_terminal())
        {
            return;
        }
        let tree = s.tree(root);
        if tree
            .iter()
            .any(|job| !s.jobs[job].info().state.is_terminal())
        {
            return;
        }
        for job in tree {
            if let Some(entry) = s.jobs.remove(&job) {
                s.evicted.count(entry.info().state);
            }
        }
    }

    /// A test's job ended before it ever ran: through `running`, so
    /// subscribers see the same state sequence as every other job.
    #[cfg(test)]
    pub(super) fn start_and_finish(&self, id: JobId, outcome: Outcome) {
        let info = {
            let mut s = self.shared.lock().unwrap();
            let Some(entry) = s.jobs.get_mut(&id) else {
                return;
            };
            if entry.info().state != JobState::Waiting {
                return;
            }
            entry.start(self.unix_now());
            self.persist(entry);
            entry.info().clone()
        };
        self.emit(info);
        self.finish(id, outcome);
    }

    /// `ready` is when the dispatcher picked the job: every send it makes
    /// journals its wait from that instant.
    pub(super) async fn execute(
        self: &Arc<Self>,
        id: JobId,
        kind: &str,
        params: Value,
        route: Option<String>,
        account: Option<&str>,
        ready: Instant,
    ) -> Exec {
        // Network kinds bubble a 429 up as `Exec::RateLimited`; everything
        // else is an ordinary outcome.
        match self
            .execute_inner(id, kind, params, route, account, ready)
            .await
        {
            Ok(outcome) => Exec::Done(outcome),
            Err(ApiError::RateLimited(evidence)) => Exec::RateLimited(evidence),
            Err(ApiError::Other(kind, error)) => Exec::Done(Outcome::failure(kind, error)),
            Err(ApiError::Halted(cause)) => Exec::TurnedAway(cause),
            // C25: cancelled while it waited at the choke point; nothing
            // of it was sent.
            Err(ApiError::Cancelled) => Exec::Done(Outcome::Cancelled),
        }
    }
}
