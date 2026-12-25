//! The dispatcher and a job's life: the pass that starts each job's
//! request (C226), the task that carries it to its end, concluding it,
//! and finishing its parent. C148: nothing is taken before the start's
//! restore lands (the fifth landing), which wakes the dispatcher for the
//! jobs the queue restored.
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
use std::convert::Infallible;
use std::ops::ControlFlow;

/// What the pass gives a task to do for one job ([`Daemon::pass`]). A
/// job has at most one, and while it has one its lane is passed over.
pub(super) enum Task {
    /// A job that sends nothing, running from the pass that began it
    /// (C225), `username` its session's where it needed a token.
    Unsent { username: Option<String> },
    /// C226: its account's token is none or due, so the refresh comes
    /// first; the job is waiting, and nothing of it is sent by this task.
    Refresh,
    /// C227: a stash job the store has not been asked about, which is
    /// asked first, with no lock held; the job is waiting.
    Judge,
    /// C226: its own request, handed off in the pass that wrote its row
    /// running, and polled once since.
    Sent(kinds::Sending, Carried),
    /// C223: its route's opening HEAD, the lane's; the job is waiting.
    Head(kinds::Sending, Carried),
}

/// What one pass came to ([`Daemon::pass`]).
#[derive(Default)]
pub(super) struct Pass {
    /// C226: the send this pass handed off, which ended it: carried
    /// before anything else is done with the pass.
    go: Option<(JobId, kinds::Sending, Box<Leaving>)>,
    /// The tasks it made that carry no send of the job's.
    tasks: Vec<(JobId, Task)>,
    /// The waiting jobs it found could not be sent, each with its end.
    failed: Vec<(JobId, Outcome)>,
    /// The shortest wait a lane answered.
    wait: Option<Duration>,
}

impl Pass {
    /// Whether the pass started nothing and ended nothing: the
    /// dispatcher then waits.
    fn idle(&self) -> bool {
        self.go.is_none() && self.tasks.is_empty() && self.failed.is_empty()
    }

    /// A test's reading: the jobs this pass failed unsent, each with
    /// its end.
    #[cfg(test)]
    pub(super) fn failed(&self) -> &[(JobId, Outcome)] {
        &self.failed
    }

    /// A test's reading: the jobs this pass gave a task, in its order.
    #[cfg(test)]
    pub(super) fn started(&self) -> Vec<JobId> {
        let tasks = self.tasks.iter().map(|(id, _)| *id);
        tasks.chain(self.go.iter().map(|(id, ..)| *id)).collect()
    }
}

/// What the pass made of one job ([`Daemon::take`]).
enum Taken {
    /// Its lane is busy: a report or an end wakes the dispatcher.
    Nothing,
    /// Its lane answered a wait.
    Wait(Duration),
    /// A halt: no job that sends goes in this pass.
    Halted,
    Task(Task),
    Failed(Outcome),
    Go(kinds::Sending, Box<Leaving>),
}

tokio::task_local! {
    /// C134: the job being worked on, set by a job's task for the whole
    /// of its run ([`Daemon::run`]) and by the dispatcher's pass around
    /// each job's work in it ([`Daemon::pass`]). A panic happens on the
    /// thread that does the work, so the panic hook reads it there
    /// (`try_with`) and its fault marker names the job; outside a job's
    /// work it is unset and the hook writes no marker. No job spawns a
    /// task of its own, so the daemon's half of every send a job makes
    /// is polled under it, the first poll at the handoff aside, which is
    /// the choke point's; the one thread a job hands work to, a
    /// landing's blocking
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
    let (Some(done), Some(failed), Some(cancelled), Some(skipped)) = (
        tally.done.checked_add(held.done),
        tally.failed.checked_add(held.failed),
        tally.cancelled.checked_add(held.cancelled),
        tally.skipped.checked_add(held.skipped),
    ) else {
        return false;
    };
    (tally.done, tally.failed, tally.cancelled, tally.skipped) = (done, failed, cancelled, skipped);
    tally.failed_ids.extend(held.failed_ids);
    tally.failed_ids.sort_unstable();
    tally.skipped_ids.extend(held.skipped_ids);
    tally.skipped_ids.sort_unstable();
    true
}

/// C231 (a moot job ends skipped): what a parent's failure sentence adds
/// for its skipped children, with why in words; nothing where none was.
fn skipped_words(skipped: u64) -> String {
    match skipped {
        0 => String::new(),
        n => format!(", {n} skipped, which the account's stored listing does not name"),
    }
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
/// is the one question a job's refresh asks at each of its checks.
pub(super) fn wanted(entry: &Entry) -> bool {
    !entry.info().state.is_terminal() && !entry.cancel_requested()
}

impl Daemon {
    // ---- dispatcher -----------------------------------------------------

    /// C226 — the dispatcher: the one place a job's request starts. Its
    /// passes ([`Self::dispatch`]) wait by the one wait at a start
    /// ([`ChokePoint::wait_to_start`]: what can change a step's answer,
    /// or the shortest wait a lane answered, on either face of the
    /// daemon's clock, C160), and beside it on work (a submit, a change
    /// of priority, a task's end, the restore's landing). No task polls,
    /// and a waiting job costs no wake.
    pub(super) async fn dispatcher(self: Arc<Self>) {
        loop {
            let passes = self
                .choke
                .wait_to_start(|| ControlFlow::<Infallible, _>::Continue(self.dispatch()));
            tokio::select! {
                () = self.work.notified() => {}
                never = passes => match never {},
            }
        }
    }

    /// Pass until a pass starts nothing and ends nothing; the shortest
    /// wait that last pass was answered. C226, invariant 1: a pass ends
    /// at its first handoff, and the first thing done once its locks are
    /// let go is that send's carry ([`Leaving::carry`]: the transport
    /// called and polled once, here, on the dispatcher's own thread,
    /// under the job's mark as its work in the pass is, C134), with no
    /// `.await`, no spawn and no I/O before it; the task that carries
    /// the rest is spawned after.
    pub(super) fn dispatch(self: &Arc<Self>) -> Option<Duration> {
        loop {
            let pass = self.pass();
            let idle = pass.idle();
            let Pass {
                go,
                tasks,
                failed,
                wait,
            } = pass;
            let carried = go.map(|(id, sending, leaving)| {
                let head = leaving.head();
                let carried = RUNNING_JOB.sync_scope(id, || leaving.carry());
                (id, sending, head, carried)
            });
            if let Some((id, sending, head, carried)) = carried {
                let task = match head {
                    true => Task::Head(sending, carried),
                    false => Task::Sent(sending, carried),
                };
                tokio::spawn(self.clone().run(id, task));
            }
            for (id, task) in tasks {
                tokio::spawn(self.clone().run(id, task));
            }
            for (id, outcome) in failed {
                self.conclude_open(id, outcome);
            }
            if idle {
                return wait;
            }
        }
    }

    /// C226 — one pass over the waiting jobs, under `shared` and then one
    /// hold of the limiter for the whole of it, so every lane is read
    /// once and a job's lane, its token and its step are one reading.
    /// The jobs are walked in dispatch order; a lane a job with a task is
    /// on is passed over (the job running its send through to its
    /// outcome row, one waiting through its route's opening HEAD or its
    /// account's refresh, one that sends nothing), and so is every job
    /// behind a lane's first waiting job: a lane takes its waiting job of
    /// the highest priority. That job is then taken ([`Self::take`]),
    /// its work under [`RUNNING_JOB`] (C134). A pass ends at its first
    /// handoff.
    ///
    /// C133: an exiting daemon starts nothing, of any kind; the queue is
    /// the next daemon's. Asked before the lock: the exit wakes the
    /// dispatcher, and a wake must not park a worker behind a keyring
    /// prompt holding `shared`. C148: nothing starts before the start's
    /// restore lands: a job the queue restored (C6) would read a session
    /// that is not there yet and fail as not logged in; the landing
    /// wakes the dispatcher. A failed queue means no new dispatch at
    /// all: every transition a job makes from here would widen the
    /// memory/disk divergence. A halted daemon (the rails, `rails.rs`)
    /// sends nothing: network jobs wait, on disk, for the next daemon,
    /// and so does the kind with no route whose refresh is due
    /// (`whoami`, [`Self::take`]).
    pub(super) fn pass(self: &Arc<Self>) -> Pass {
        let mut pass = Pass::default();
        if self.exit.begun() || !self.restore_landed() {
            return pass;
        }
        let mut shared = self.shared.lock().unwrap();
        if self.queue_failed().is_some() {
            return pass;
        }
        let s = &mut *shared;
        let mut lanes = self.choke.lanes();
        let lane_of = |lanes: &Lanes<'_>, route: Option<&str>, id: JobId| match route {
            Some(route) => lanes.key(route).to_string(),
            None => format!("solo:{id}"),
        };
        let routed = |entry: &Entry| {
            let info = entry.info();
            self.keyed_route_for(&info.kind, &info.params, info.account.as_deref())
        };
        let mut busy: HashSet<String> = s
            .active_jobs
            .iter()
            .filter_map(|id| s.jobs.get(id))
            .map(|entry| {
                let route = routed(entry).map(|(route, _)| route);
                lane_of(&lanes, route.as_deref(), entry.info().id)
            })
            .collect();
        let mut halted = self.rails().halted().is_some();
        for id in s.queue_order() {
            let entry = &s.jobs[&id];
            let route = routed(entry);
            if halted && route.is_some() {
                continue;
            }
            let lane = route.as_ref().map(|(route, _)| route.as_str());
            if !busy.insert(lane_of(&lanes, lane, id)) {
                continue;
            }
            match RUNNING_JOB.sync_scope(id, || self.take(s, &mut lanes, id, route, halted)) {
                Taken::Nothing => {}
                Taken::Wait(wait) => {
                    pass.wait = Some(pass.wait.map_or(wait, |shortest| shortest.min(wait)));
                }
                Taken::Halted => halted = true,
                Taken::Task(task) => pass.tasks.push((id, task)),
                Taken::Failed(outcome) => pass.failed.push((id, outcome)),
                Taken::Go(sending, leaving) => {
                    pass.go = Some((id, sending, leaving));
                    break;
                }
            }
        }
        pass
    }

    /// One lane's first waiting job, in the pass (C226), its lane free
    /// of any job with a task:
    /// - a kind that sends nothing begins (C225) and gets its task;
    /// - a job whose send cannot be made fails unsent, waiting as it was
    ///   until the pass ends;
    /// - a job whose token is none, or has no more life than a send's
    ///   deadline, gets a task that asks for its account's refresh, and
    ///   waits; under a halt (`halted`, C25) it waits with no task, a
    ///   refresh being a send;
    /// - otherwise the choke point's step is taken with the token just
    ///   read ([`Lanes::get`]): on go the row is written running inside
    ///   the step and the send is the job's, or it is its route's opening
    ///   HEAD, no row written and the job waiting (C223); a busy lane or
    ///   a wait leaves it waiting, with no task.
    fn take(
        self: &Arc<Self>,
        s: &mut Shared,
        lanes: &mut Lanes<'_>,
        id: JobId,
        route: Option<(String, String)>,
        halted: bool,
    ) -> Taken {
        let info = s.jobs[&id].info();
        let Some((route, url)) = route else {
            let (kind, account) = (info.kind.clone(), info.account.clone());
            let username = match kind.as_str() {
                // Fake data, so in real mode it must not cost a token
                // POST.
                "whoami" if self.provider.is_real() => {
                    return Taken::Failed(Outcome::failure(
                        FailureKind::Internal,
                        "whoami is a mock-only job kind; not run against real GGG",
                    ));
                }
                "whoami" => match self.token_in(s, account.as_deref()) {
                    kinds::Token::Held(_, username) => Some(username),
                    kinds::Token::Due if halted => return Taken::Nothing,
                    kinds::Token::Due => {
                        s.active_jobs.insert(id);
                        return Taken::Task(Task::Refresh);
                    }
                    kinds::Token::Refused(refusal) => {
                        return Taken::Failed(Outcome::failure(
                            kinds::token_failure(&refusal),
                            refusal.message,
                        ));
                    }
                },
                _ => None,
            };
            if !self.begin_in(s, id) {
                return Taken::Nothing;
            }
            s.active_jobs.insert(id);
            return Taken::Task(Task::Unsent { username });
        };
        if s.jobs[&id].unjudged() {
            s.active_jobs.insert(id);
            return Taken::Task(Task::Judge);
        }
        let (sending, bearer) = match self.prepare_send(s, info, &url) {
            kinds::Ready::Send(sending, bearer) => (sending, bearer),
            kinds::Ready::Refresh => {
                s.active_jobs.insert(id);
                return Taken::Task(Task::Refresh);
            }
            kinds::Ready::Failed(outcome) => return Taken::Failed(outcome),
        };
        let now = self.choke.now();
        let Some(since) = s.jobs.get_mut(&id).map(|entry| entry.ready_since(now)) else {
            return Taken::Nothing;
        };
        let kind = sending.kind.clone();
        let step = lanes.get(&route, &url, bearer, since, || {
            let begun = self.begin_in(s, id);
            if !begun {
                self.note_error(&format!(
                    "job {id} ({kind}): still waiting with no retry spent: {UNRECORDED}"
                ));
            }
            begun
        });
        match step {
            Ok(Step::Go(leaving)) => {
                s.active_jobs.insert(id);
                if let Some(entry) = s.jobs.get_mut(&id) {
                    entry.left();
                }
                Taken::Go(sending, leaving)
            }
            Ok(Step::Busy) => Taken::Nothing,
            Ok(Step::Wait(wait)) => Taken::Wait(wait),
            Ok(Step::Halted(_)) => Taken::Halted,
            Err(SendError::Transport(error)) => Taken::Failed(Outcome::failure(
                FailureKind::Upstream,
                format!("GET {url} failed: {error}"),
            )),
            Err(error) => Taken::Failed(Outcome::failure(
                FailureKind::Upstream,
                format!("GET {}: {error}", url_path(&url)),
            )),
        }
    }

    /// One job's task, from the pass that made it to the job's end or its
    /// return to waiting with no task; then its lane is given back and
    /// the dispatcher woken.
    async fn run(self: Arc<Self>, id: JobId, task: Task) {
        RUNNING_JOB.scope(id, self.work_on(id, task)).await;
        self.shared.lock().unwrap().active_jobs.remove(&id);
        self.work.notify_one();
    }

    async fn work_on(self: &Arc<Self>, id: JobId, task: Task) {
        let outcome = match task {
            Task::Unsent { username } => {
                let (kind, params) = {
                    let s = self.shared.lock().unwrap();
                    let Some(entry) = s.jobs.get(&id) else {
                        return;
                    };
                    (entry.info().kind.clone(), entry.info().params.clone())
                };
                Some(self.run_unsent(id, &kind, params, username).await)
            }
            Task::Refresh => self.refresh_for(id).await,
            Task::Judge => {
                self.judge_listed_job(id);
                None
            }
            // C223: a block or a 401 on its route's opening HEAD fails
            // the job as a GET's would; any other answer, or none, leaves
            // the job waiting for its own send, which the dispatcher,
            // woken as this task ends, takes up.
            Task::Head(sending, carried) => {
                let sent = carried.await;
                match &sent {
                    Ok(response) if response.ends_its_job() => {
                        match self.answered(&sending, sent).await {
                            Err(ApiError::Other(kind, error)) => {
                                Some(Outcome::failure(kind, error))
                            }
                            Err(ApiError::RateLimited(evidence)) => {
                                Some(Outcome::failure(FailureKind::RateLimited, evidence))
                            }
                            Ok(_) => None,
                        }
                    }
                    _ => None,
                }
            }
            Task::Sent(sending, carried) => {
                let sent = carried.await;
                match self.answered(&sending, sent).await {
                    Ok((body, rate)) => Some(self.land(id, &sending, body, rate)),
                    Err(ApiError::Other(kind, error)) => Some(Outcome::failure(kind, error)),
                    Err(ApiError::RateLimited(evidence)) => {
                        self.requeue_429(id, &sending.kind, evidence)
                    }
                }
            }
        };
        if let Some(outcome) = outcome {
            self.conclude_open(id, outcome);
        }
    }

    /// C26: a GET's 429 with GGG's policy headers is recovered from, not
    /// surfaced, unless it keeps happening. Its answer closed its lane
    /// for its Retry-After and a minute (C216); putting the job back to
    /// waiting (it keeps its place: order is priority, then id) makes it
    /// go out once that closure ends, with the ETA visible meanwhile. Its
    /// task is still its own until [`Self::run`] gives it up, the one
    /// place a job's task is given up, so no pass takes the job before
    /// then. `None`: re-queued; else its failure.
    fn requeue_429(&self, id: JobId, kind: &str, evidence: String) -> Option<Outcome> {
        let requeued = {
            let mut s = self.shared.lock().unwrap();
            let entry = s.jobs.get_mut(&id)?;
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
                None
            }
            None => Some(Outcome::failure(
                FailureKind::RateLimited,
                format!("rate limited (429) {MAX_429_RETRIES} times; giving up: {evidence}"),
            )),
        }
    }

    /// A job's end from its task or from the pass: logged where it is a
    /// failure, and concluded. Only an open job's: a cancel ends a waiting
    /// job at once (`cancel`), and what its task then returns is no second
    /// ending; a cancel asked of a running job is the one ending's to
    /// arbitrate ([`Self::end`]).
    fn conclude_open(&self, id: JobId, outcome: Outcome) {
        let kind = {
            let s = self.shared.lock().unwrap();
            match s.jobs.get(&id) {
                Some(entry) if !entry.info().state.is_terminal() => entry.info().kind.clone(),
                _ => return,
            }
        };
        if let Outcome::Failure { error, .. } = &outcome {
            self.note_error(&format!("job {id} ({kind}): {error}"));
        }
        self.conclude(id, outcome);
    }

    /// C225 — the one place a job's row is written running: `id` started,
    /// its row written and its event emitted, under `shared` (the log's
    /// locks are innermost). A job that sends is begun by the pass inside
    /// the choke point's step, once the lane, the spacing, the count and
    /// the closures all admit its request, after the closures' file is
    /// written (C217) and before the handoff, whose instant is read after
    /// this returns: nothing of a job's stands between that instant and
    /// the transport. A job that sends nothing is begun by the pass that
    /// takes it. `false` where the row could not be written:
    /// memory is as it was (C165, no start that did not happen), and the
    /// queue's failure is sticky (C6). `false` too for a job that is not
    /// waiting: it began once.
    fn begin_in(&self, s: &mut Shared, id: JobId) -> bool {
        let waiting = |e: &&mut Entry| e.info().state == JobState::Waiting;
        let Some(entry) = s.jobs.get_mut(&id).filter(waiting) else {
            return false;
        };
        let first_start = entry.info().times.started_at;
        entry.start(self.unix_now());
        if !self.persist(entry) {
            entry.revert_start(first_start);
            return false;
        }
        self.emit(entry.info().clone());
        true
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
            let (mut done, mut failed, mut cancelled, mut skipped) = (0, 0, 0, 0);
            let (mut failed_ids, mut skipped_ids) = (Vec::new(), Vec::new());
            for c in &children {
                match c.info().state {
                    JobState::Done => done += 1,
                    JobState::Failed => {
                        failed += 1;
                        failed_ids.push(c.info().id);
                    }
                    JobState::Cancelled => cancelled += 1,
                    // C231: no failure, so it fails no parent
                    JobState::Skipped => {
                        skipped += 1;
                        skipped_ids.push(c.info().id);
                    }
                    // every child is terminal here (the return above)
                    JobState::Waiting | JobState::Running => {}
                }
            }
            let total = children.len();
            // Sorted for every reader: the ids are the remedy's handles
            // (`acq result <id>`), and a HashMap's order is noise.
            failed_ids.sort_unstable();
            skipped_ids.sort_unstable();
            let tally = Children {
                done,
                failed,
                cancelled,
                failed_ids,
                skipped,
                skipped_ids,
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
                    error: format!(
                        "{cancelled} of {total} child jobs were cancelled{}",
                        skipped_words(skipped)
                    ),
                    kind: Some(FailureKind::Children),
                    children: Some(tally),
                    payload: None,
                },
                // The counts in words; the ids ride in the tally alone,
                // never as prose a client reads back (C23).
                Outcome::Success { .. } => Outcome::Failure {
                    error: format!(
                        "{failed} of {total} child jobs failed, {done} done{}{}",
                        if cancelled > 0 {
                            format!(", {cancelled} cancelled")
                        } else {
                            String::new()
                        },
                        skipped_words(skipped)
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
                // C231: only a stash job is judged moot, and a stash job
                // holds no result for children; it stands as it is
                skipped @ Outcome::Skipped { .. } => skipped,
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
                tally(&mut s.evicted, entry.info().state);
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
}
