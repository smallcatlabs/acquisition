//! The job verbs (C4, API requests are jobs): submit, wait, and the
//! queue's reads, live or from the ledger on disk when no daemon answers
//! (C45, the ledger answers). An observer never spawns (C10); a job verb
//! that submits picks its account at the frontend's door before any
//! daemon is reached ([`job_account`]), so an account that cannot be
//! picked is refused with none spawned (C3, C121).

use std::time::Duration;

use acquisition_client::client::{Client, DaemonError};
use acquisition_protocol::job::{
    CLIENT_KINDS, Children, FailureKind, JobInfo, JobState, JobTimes, MOCK_ONLY_KINDS, Outcome,
    target_of,
};
use acquisition_protocol::protocol::{
    ErrorKind, LIST_LIMIT_MAX, ListCounts, ListState, Request, Response,
};
use acquisition_protocol::status::{Closure, RailsStatus};
use acquisition_store::Selector;
use acquisition_store::bound::{LISTED, bounded};
use acquisition_store::jobs::{Persisted, PersistedJob, PersistedRecord};
use serde::Serialize;
use serde::ser::{SerializeMap, Serializer};
use serde_json::Value;

use crate::fault::Fault;
use crate::frontend::{Act, Frontend};
use crate::refusal::{Surface, Way, offer};

/// The longest pause between two readings of a [`wait`], and the least
/// time between two readings that judge a job stranded ([`Watch`]).
pub(crate) const POLL: Duration = Duration::from_millis(500);

/// The pauses between the readings of a wait on the daemon: 25 ms, then
/// each twice the last, up to half a second (`POLL`), so a command whose
/// one request is answered at once ends with it.
/// [`wait`] and the terminal's login sleep by it alone. The readings are
/// local: none is a send.
#[derive(Debug)]
pub struct Pauses {
    next: Duration,
}

impl Default for Pauses {
    fn default() -> Pauses {
        Pauses {
            next: Duration::from_millis(25),
        }
    }
}

impl Pauses {
    /// The next pause, slept.
    pub async fn pause(&mut self) {
        tokio::time::sleep(self.take()).await;
    }

    /// The next pause's length, the one after it made ready.
    fn take(&mut self) -> Duration {
        let pause = self.next;
        self.next = (pause * 2).min(POLL);
        pause
    }
}

/// What the children of a parent job are doing right now: `children` in
/// the parent's document ([`Job`]), under the words a result's tally
/// counts them by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ChildTally {
    pub total: usize,
    pub done: usize,
    pub failed: usize,
    pub cancelled: usize,
    /// C231 (a moot job ends skipped): not sent, or not sent again
    /// after a 429, the account's stored listing not naming what they
    /// fetch.
    pub skipped: usize,
    pub running: usize,
    pub waiting: usize,
    /// Absent where no waiting child has a start predicted later than now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<NextChild>,
}

/// The soonest predicted start among a parent's waiting children, with
/// that child's kind: a start, never an end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct NextChild {
    pub kind: String,
    pub starts_in_seconds: u64,
}

/// One reading of a job being waited for, for a frontend's progress
/// line: the job, and for a parent that runs its children's tally (C23);
/// and the closures that can hold it (C216, the
/// ladder: a block's over every route, a lane's over its routes), from
/// the daemon's status, the one place a closure is a fact.
#[derive(Clone, Debug)]
pub struct Progress {
    pub job: JobInfo,
    pub children: Option<ChildTally>,
    pub closures: Vec<Closure>,
}

/// C51: the account a job of `kind` names to the daemon, chosen at the
/// frontend's door ([`Frontend::account`]) before any daemon is reached,
/// so a refusal spawns none: none known, a name the index does not hold and
/// several unpicked are the door's refusals, with the accounts (C121).
/// C210: what is sent is the picked account's id
/// ([`crate::frontend::Account::id`]),
/// whatever the selector was (a full name, a name without its
/// discriminator, an id, or none among one account), so the daemon
/// matches no name; an entry with no id is refused here, `not_logged_in`.
/// A kind that needs no account ([`needs_no_account`]) and names none is
/// judged by no index. The door asks no daemon, so the daemon judges
/// only the session (C3).
pub fn job_account(
    frontend: &Frontend,
    kind: &str,
    selector: Option<&str>,
) -> Result<Option<String>, Fault> {
    if selector.is_none() && needs_no_account(kind, frontend.provider) {
        return Ok(None);
    }
    session_account(frontend, selector).map(Some)
}

/// C210: the id a session verb (`auth check`, `auth logout`) or a job
/// names the account `selector` picks by: the door's pick
/// ([`Frontend::account`]), as its id.
pub fn session_account(frontend: &Frontend, selector: Option<&str>) -> Result<String, Fault> {
    Ok(frontend.account(selector)?.id()?.to_string())
}

/// The kinds the daemon runs with no account (its `kind_needs_account`,
/// read here so the frontend asks no account of them): `sleep`, and
/// `fetch` under the stand-in provider.
pub fn needs_no_account(kind: &str, provider: &str) -> bool {
    match kind {
        "sleep" => true,
        "fetch" => provider != acquisition_protocol::provider::GGG,
        _ => false,
    }
}

/// C4 and C3: submit one job and return its id. `account` is the id of
/// the one the door picked ([`job_account`]); the submitter is this
/// frontend's channel and process (C65).
pub async fn submit(
    frontend: &Frontend,
    client: &mut Client,
    kind: &str,
    params: Value,
    priority: u8,
    account: Option<&str>,
) -> Result<u64, Fault> {
    let request = Request::Submit {
        kind: kind.into(),
        params,
        priority,
        submitted_by: format!("{}:{}", frontend.via, std::process::id()),
        account: account.map(str::to_string),
    };
    match client.request(&request).await.map_err(Fault::from_client)? {
        Response::Submitted { id } => Ok(id),
        Response::Error { kind, message } => Err(Fault::Daemon(DaemonError { kind, message })),
        other => Err(unexpected(other)),
    }
}

/// C4 (a rate-limit wait is a job state, never a blocked call): read the
/// job until it is terminal and return its outcome. `progress` is given
/// each reading, a parent's with its children's tally (C23). A job a
/// halted daemon can no longer finish (`stranded`), so read twice a poll
/// apart (`Watch`), ends the wait with the daemon's `upstream` refusal,
/// naming the halt: the job waits on disk for the next daemon, and
/// nothing sends until then (C25, C218). `jobs` is the caller's command
/// that lists jobs, which the refusal names; with none, that clause is
/// left out.
pub async fn wait(
    client: &mut Client,
    id: u64,
    mut progress: Option<&mut (dyn FnMut(&Progress) + Send)>,
    jobs: Option<&str>,
) -> Result<Outcome, Fault> {
    let mut watch = Watch::default();
    let mut pauses = Pauses::default();
    loop {
        // a status the reading went on without is a hint missed, never the
        // wait's answer: a stalled connection fails its next reading
        let read = reading(client, id, progress.as_deref_mut()).await?;
        if let Some(outcome) = read.outcome {
            return Ok(outcome);
        }
        if let Some(halt) = watch.read(read.stranded, std::time::Instant::now()) {
            return Err(halted(id, &halt, jobs));
        }
        pauses.pause().await;
    }
}

/// One reading of a job, all [`wait`]'s loop reads each time round:
/// `progress` is handed its [`Progress`] before anything after it can
/// fail, so a terminal reading's line is drawn whatever follows; with none
/// given, no tally and no closure is read. It judges nothing across
/// readings: its caller feeds the halt to a `Watch` of its own.
pub async fn reading(
    client: &mut Client,
    id: u64,
    progress: Option<&mut (dyn FnMut(&Progress) + Send + '_)>,
) -> Result<Reading, Fault> {
    let job = client.status(id).await.map_err(Fault::from_client)?;
    let terminal = job.state.is_terminal();
    let children = match progress {
        Some(_) => children_of(client, &job).await?,
        None => None,
    };
    let (mut closures, mut halt, mut unread) = (Vec::new(), None, None);
    if !terminal {
        match rails(client).await {
            Ok(rails) => (closures, halt) = (rails.closures, rails.halted),
            Err(fault) => unread = Some(fault),
        }
    }
    if let Some(report) = progress {
        report(&Progress {
            closures: of_account(closures, job.account.as_deref()),
            job,
            children,
        });
    }
    if terminal {
        return Ok(Reading {
            outcome: Some(outcome_live(client, id).await?),
            stranded: None,
            unread,
        });
    }
    let stranded = stranded(client, id, halt).await?;
    Ok(Reading {
        outcome: None,
        stranded,
        unread,
    })
}

/// What one [`reading`] of a job found beside the progress it handed on.
#[derive(Debug)]
pub struct Reading {
    /// The job's outcome, where it is terminal.
    pub outcome: Option<Outcome>,
    /// Where the job is not terminal, the daemon's halt it is stranded
    /// under, if any: one reading's, which ends nothing alone.
    pub stranded: Option<String>,
    /// The daemon's status, where the reading could not read it and went
    /// on without it (no closures on the line, no halt judged): its
    /// fault. The wait goes on as it
    /// always has, its next reading on the same connection failing where
    /// the connection stalled; a round, which reads each time on a
    /// connection of its own, shows it.
    pub unread: Option<Fault>,
}

/// The refusal a wait ends on (C25, C218): the daemon's `upstream` kind,
/// naming the halt; `jobs` is a clause left out with none (C143, a shared
/// text names no frontend's command).
pub(crate) fn halted(id: u64, halt: &str, jobs: Option<&str>) -> Fault {
    Fault::Daemon(DaemonError {
        kind: ErrorKind::Upstream,
        message: format!(
            "the daemon halted ({halt}), and nothing sends until the next daemon: \
             job {id} waits on disk for it{}",
            jobs.map(|jobs| format!(", and `{jobs}` reads it"))
                .unwrap_or_default()
        ),
    })
}

/// The judgement of a halt across the readings [`Watch`] feeds it: a job
/// is stranded only when two in a row, a poll apart, find it so. One reading
/// can fall between a job's last answer and its end, or between a job
/// that sends nothing (an apply's parent, which a halted daemon still
/// runs) being listed and being picked; a poll later, the first has
/// ended and the second runs.
#[derive(Debug, Default)]
struct Strand {
    seen: bool,
}

impl Strand {
    /// This reading (`stranded`'s halt, or none), and the halt to end the
    /// wait on, if the last reading found the job stranded too.
    fn read(&mut self, halt: Option<String>) -> Option<String> {
        let again = self.seen;
        self.seen = halt.is_some();
        halt.filter(|_| again)
    }
}

/// [`Strand`] for readings that come closer than a poll: a wait's first
/// ones ([`Pauses`]), and a round's, read by a page, stopped right after a
/// reading, or read by a second page. A reading sooner than [`POLL`] after
/// the last one fed neither counts toward a halt nor clears one, so two
/// stranded readings end a wait or a round only a poll apart.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    strand: Strand,
    fed: Option<std::time::Instant>,
}

impl Watch {
    /// This reading's halt, or none, taken `at`; the halt to end on, as
    /// [`Strand::read`] judges it, where the reading is fed.
    pub(crate) fn read(&mut self, halt: Option<String>, at: std::time::Instant) -> Option<String> {
        if self
            .fed
            .is_some_and(|fed| at.saturating_duration_since(fed) < POLL)
        {
            return None;
        }
        self.fed = Some(at);
        self.strand.read(halt)
    }
}

/// C25 (a halt leaves jobs waiting for the lifetime) and C218 (a live
/// run's ceiling halts at its first 429 or block): the daemon's `halt`,
/// as its status said it, if job `id` can no longer finish under it. A
/// halted daemon picks no waiting job, so the job is stranded when
/// nothing in its tree runs: no job of it is running with no unfinished
/// child of its own (a parent holding its result for its children reads
/// as running, C23). A send that met the halt still runs its job to its
/// end, so the last send of a ceiling met exactly strands nothing. None
/// when the daemon is not halted.
async fn stranded(
    client: &mut Client,
    id: u64,
    halt: Option<String>,
) -> Result<Option<String>, Fault> {
    let Some(halt) = halt else {
        return Ok(None);
    };
    let below = |jobs: &[JobInfo]| jobs.last().is_some_and(|job| job.id < id);
    let jobs = pages(client, ListState::All, below).await?.0;
    Ok(nothing_runs(jobs, id).then_some(halt))
}

/// `stranded`'s judgement over the daemon's list. A job that ended between the wait's reads is never stranded: the next
/// read returns its outcome.
fn nothing_runs(mut jobs: Vec<JobInfo>, id: u64) -> bool {
    if jobs
        .iter()
        .any(|job| job.id == id && job.state.is_terminal())
    {
        return false;
    }
    // Oldest first, so a parent joins the tree before its children.
    jobs.sort_by_key(|job| job.id);
    let mut tree = std::collections::HashSet::from([id]);
    for job in &jobs {
        if job.parent.is_some_and(|parent| tree.contains(&parent)) {
            tree.insert(job.id);
        }
    }
    let unfinished_child = |parent: u64| {
        jobs.iter()
            .any(|job| job.parent == Some(parent) && !job.state.is_terminal())
    };
    !jobs.iter().any(|job| {
        tree.contains(&job.id) && job.state == JobState::Running && !unfinished_child(job.id)
    })
}

/// The daemon's rails, as its status gives them: the one place a closure
/// (C216) and a halt (C25) are facts, neither carried by the job's status
/// or the list, so one more request for each that a reading needs.
async fn rails(client: &mut Client) -> Result<RailsStatus, Fault> {
    match client
        .request(&Request::DaemonStatus {})
        .await
        .map_err(Fault::from_client)?
    {
        Response::DaemonStatus { rails, .. } => Ok(rails),
        Response::Error { kind, message } => Err(Fault::Daemon(DaemonError { kind, message })),
        other => Err(unexpected(other)),
    }
}

/// The account a route's key names, by what follows its `@`
/// (`stash@<account id>`, C211; a name in a journal an earlier build
/// wrote): none for a route no account owns.
pub(crate) fn owner_of(route: &str) -> Option<&str> {
    route.split_once('@').map(|(_, owner)| owner)
}

/// The closures among `closures` that can hold a job of `account`: one
/// over every route (a block's, C216), and one naming a route of its own
/// (`route@<account id>`, C211) or a route no account owns (the token
/// endpoint, whose refresh an account's job may wait on).
fn of_account(closures: Vec<Closure>, account: Option<&str>) -> Vec<Closure> {
    closures
        .into_iter()
        .filter(|closure| {
            closure.routes.is_empty()
                || closure.routes.iter().any(|route| match owner_of(route) {
                    Some(owner) => Some(owner) == account,
                    None => true,
                })
        })
        .collect()
}

/// C166: one page of the daemon's job list, as it answered.
#[derive(Clone, Debug)]
pub struct Page {
    /// Newest first.
    pub jobs: Vec<JobInfo>,
    /// The id after which the next page starts; `None` on the last.
    pub next: Option<u64>,
    /// Over every job of the list, whatever the page's state.
    pub counts: ListCounts,
}

/// C166: one page of `state`, at most `limit` jobs below `after`.
pub async fn page(
    client: &mut Client,
    state: ListState,
    limit: usize,
    after: Option<u64>,
) -> Result<Page, Fault> {
    let request = Request::List {
        state,
        limit,
        after,
    };
    match client.request(&request).await.map_err(Fault::from_client)? {
        Response::Jobs { jobs, next, counts } => Ok(Page { jobs, next, counts }),
        Response::Error { kind, message } => Err(Fault::Daemon(DaemonError { kind, message })),
        other => Err(unexpected(other)),
    }
}

/// C166, the page loop: the jobs of `state`, newest first, read a page
/// of the most the daemon serves at a time, each resumed after the last,
/// until the last page or until `enough` says the jobs read so far
/// suffice; with the counts of the last page read. Every reader that
/// needs more than one first page reads through here.
async fn pages(
    client: &mut Client,
    state: ListState,
    mut enough: impl FnMut(&[JobInfo]) -> bool,
) -> Result<(Vec<JobInfo>, ListCounts), Fault> {
    let mut jobs = Vec::new();
    let mut after = None;
    loop {
        let page = page(client, state, LIST_LIMIT_MAX, after).await?;
        jobs.extend(page.jobs);
        match page.next {
            Some(next) if !enough(&jobs) => after = Some(next),
            _ => return Ok((jobs, page.counts)),
        }
    }
}

/// C166: every job of `state`, newest first (`pages` to the last).
pub async fn every(client: &mut Client, state: ListState) -> Result<Vec<JobInfo>, Fault> {
    Ok(pages(client, state, |_| false).await?.0)
}

/// The children of `job` counted, where it is a parent that has begun to
/// run them and the daemon lists any: what a wait's progress and the
/// job's own document say of them.
async fn children_of(client: &mut Client, job: &JobInfo) -> Result<Option<ChildTally>, Fault> {
    if job.kind != "apply" || job.state == JobState::Waiting {
        return Ok(None);
    }
    let tally = tally(client, job.id).await?;
    Ok((tally.total > 0).then_some(tally))
}

/// A parent's children, counted from the daemon's list. A child's id is
/// above its parent's (it was submitted after it), so the pages, newest
/// first, are read until one reaches below the parent.
async fn tally(client: &mut Client, parent: u64) -> Result<ChildTally, Fault> {
    let below = |jobs: &[JobInfo]| jobs.last().is_some_and(|job| job.id < parent);
    let jobs = pages(client, ListState::All, below).await?.0;
    Ok(ChildTally::of(&jobs, parent))
}

impl ChildTally {
    /// The children of `parent` among `jobs`, counted.
    fn of(jobs: &[JobInfo], parent: u64) -> ChildTally {
        let mut tally = ChildTally::default();
        for job in jobs.iter().filter(|job| job.parent == Some(parent)) {
            tally.total += 1;
            match job.state {
                JobState::Done => tally.done += 1,
                JobState::Failed => tally.failed += 1,
                JobState::Cancelled => tally.cancelled += 1,
                JobState::Skipped => tally.skipped += 1,
                JobState::Running => tally.running += 1,
                JobState::Waiting => {
                    tally.waiting += 1;
                    if let Some(eta) = job.eta_seconds
                        && eta > 0
                        && tally
                            .next
                            .as_ref()
                            .is_none_or(|next| eta < next.starts_in_seconds)
                    {
                        tally.next = Some(NextChild {
                            kind: job.kind.clone(),
                            starts_in_seconds: eta,
                        });
                    }
                }
            }
        }
        tally
    }
}

/// C165 and C163 (every time a document carries has its words beside
/// it): a job's times, each that happened said at `now`, the answer's
/// time, by the store's one formatter, as [`PersistedJob::aged`] says a
/// ledger row's. The daemon sends the times; a frontend says them.
pub fn said(mut times: JobTimes, now: i64) -> JobTimes {
    let words = |at: Option<i64>| at.map(|at| acquisition_store::age::ago(now, Some(at)));
    times.submitted_at_age = words(times.submitted_at);
    times.started_at_age = words(times.started_at);
    times.finished_at_age = words(times.finished_at);
    times
}

/// A job as a document carries it: its times said at `now` ([`said`]).
pub fn aged(mut job: JobInfo, now: i64) -> JobInfo {
    job.times = said(job.times, now);
    job
}

/// The queue: the daemon's list, or with no daemon the ledger's open
/// rows (C45), each one document counted beside its rows (C149, every
/// answer one object; C53, the read economy). `persisted` is `None` when
/// this world has no queue yet.
#[derive(Clone, Debug)]
pub enum Jobs {
    Live(Listed),
    Absent { persisted: Option<PersistedJobs> },
}

/// Jobs by state, every state named, a zero included.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ByState {
    pub running: usize,
    pub waiting: usize,
    /// The finished jobs a daemon holds, a live count: the ledger records
    /// none (C146).
    pub done: usize,
    pub failed: usize,
    pub cancelled: usize,
    /// C231 (a moot job ends skipped): the finished jobs a daemon holds
    /// that were not sent, the account's stored listing not naming what
    /// they fetch; a live count, as `done` is.
    pub skipped: usize,
}

/// The counts `acq jobs` prints on its last line, made over every job a
/// list holds before any cut: how many, by state, and of the waiting
/// jobs the soonest and the latest predicted start, in seconds from now,
/// 0 for one due now (C244) — a start, never an end. A waiting job with
/// no estimate may start before or after any other, so while one waits
/// neither is named (C216).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct JobCounts {
    /// Every job the list holds: on the live list, every job this daemon
    /// holds, those submitted to it and those it restored alike.
    pub total: usize,
    pub by_state: ByState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_starts_in_seconds: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_starts_in_seconds: Option<u64>,
}

impl From<&ListCounts> for JobCounts {
    /// C166: the daemon's counts over its whole list, as the document
    /// carries them.
    fn from(counts: &ListCounts) -> JobCounts {
        let n = |count: u64| usize::try_from(count).unwrap_or(usize::MAX);
        JobCounts {
            total: n(counts.total),
            by_state: ByState {
                running: n(counts.running),
                waiting: n(counts.waiting),
                done: n(counts.done),
                failed: n(counts.failed),
                cancelled: n(counts.cancelled),
                skipped: n(counts.skipped),
            },
            next_starts_in_seconds: counts.soonest_eta_seconds,
            last_starts_in_seconds: counts.latest_eta_seconds,
        }
    }
}

impl JobCounts {
    /// The counts of `jobs`, whole: the same rule as the daemon's over
    /// its list, a waiting row with no `eta_seconds` leaving no range (a
    /// ledger's rows carry none).
    pub fn of(jobs: &[JobInfo]) -> JobCounts {
        let count = |s: JobState| jobs.iter().filter(|j| j.state == s).count();
        let waiting = || jobs.iter().filter(|j| j.state == JobState::Waiting);
        let estimated = waiting().all(|j| j.eta_seconds.is_some());
        let etas = || {
            waiting()
                .filter_map(|j| j.eta_seconds)
                .filter(|_| estimated)
        };
        JobCounts {
            total: jobs.len(),
            by_state: ByState {
                running: count(JobState::Running),
                waiting: count(JobState::Waiting),
                done: count(JobState::Done),
                failed: count(JobState::Failed),
                cancelled: count(JobState::Cancelled),
                skipped: count(JobState::Skipped),
            },
            next_starts_in_seconds: etas().min(),
            last_starts_in_seconds: etas().max(),
        }
    }
}

/// C149 and C53: the daemon's job list as one document — its counts over
/// every job ([`JobCounts`], the daemon's, C166), then `rows`, in id
/// order: the ten newest open jobs (running or waiting) and the ten
/// newest finished, or of one of them when the view is narrowed to it;
/// every job of the view under `expand` (the CLI's `--all`). What the
/// view leaves out is counted, open and finished apart (no exemption for
/// the open jobs): the earliest of each.
#[derive(Clone, Debug, Serialize)]
pub struct Listed {
    #[serde(flatten)]
    pub counts: JobCounts,
    pub rows: Vec<JobInfo>,
    /// Open jobs of the view not in `rows`: the earliest.
    pub open_left_out: usize,
    /// Finished jobs of the view not in `rows`: the earliest.
    pub finished_left_out: usize,
    /// What lists them all: the request's `expand`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
}

impl Listed {
    /// C166: the view `view` names, read as pages.
    pub async fn read(client: &mut Client, view: ListState, expand: bool) -> Result<Listed, Fault> {
        if expand {
            let (rows, counts) = pages(client, view, |_| false).await?;
            return Ok(Listed::of(rows, &counts, view));
        }
        // The open page first, so a job that finishes between the two
        // reads is kept as the finished read has it.
        let mut rows = Vec::new();
        let mut counts = ListCounts::default();
        for state in [ListState::Open, ListState::Finished] {
            if view == state || view == ListState::All {
                let page = page(client, state, LISTED, None).await?;
                rows.extend(page.jobs);
                counts = page.counts;
            }
        }
        Ok(Listed::of(rows, &counts, view))
    }

    /// The document of `rows` in the order they were read, each one's times
    /// said now ([`aged`], C165). The view's two first pages are two reads, so a job can be in both (running at the open read,
    /// finished by the finished one): it is one row, its later reading.
    pub fn of(rows: Vec<JobInfo>, counts: &ListCounts, view: ListState) -> Listed {
        let now = acquisition_store::now();
        let by_id: std::collections::BTreeMap<u64, JobInfo> = rows
            .into_iter()
            .map(|job| (job.id, aged(job, now)))
            .collect();
        let rows: Vec<JobInfo> = by_id.into_values().collect();
        let counts = JobCounts::from(counts);
        let by = &counts.by_state;
        let shown = |finished: bool| {
            rows.iter()
                .filter(|j| j.state.is_terminal() == finished)
                .count()
        };
        let left_out = |state: ListState, held: usize, finished: bool| {
            if view == state || view == ListState::All {
                held.saturating_sub(shown(finished))
            } else {
                0
            }
        };
        let open_left_out = left_out(ListState::Open, by.running + by.waiting, false);
        let finished_left_out = left_out(
            ListState::Finished,
            by.done + by.failed + by.cancelled + by.skipped,
            true,
        );
        Listed {
            counts,
            rows,
            open_left_out,
            finished_left_out,
            left_out_needs: (open_left_out + finished_left_out > 0).then_some("expand"),
        }
    }
}

/// C45 and C149: the ledger's open rows as one document — `jobs` (the
/// store's rows, ten, every one under `expand`, each row's times in words
/// as one job's are, C163), `written_at`, and the
/// ledger's counts over every open row: `total`, `waiting`,
/// `recorded_running`, the words `daemon_status` uses, and `left_out`.
#[derive(Clone, Debug, Serialize)]
pub struct PersistedJobs {
    pub jobs: Vec<PersistedJob>,
    pub written_at: Option<i64>,
    /// How old this picture is.
    pub written_at_age: String,
    /// Every open row the ledger holds.
    pub total: usize,
    pub waiting: usize,
    pub recorded_running: usize,
    /// The open rows not in `jobs`.
    pub left_out: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
}

impl PersistedJobs {
    /// The ledger's open rows, counted whole and then cut by the one rule,
    /// its last write and each listed row's times said as ages at `now`,
    /// the answer's time (C53, C163).
    pub fn of(persisted: Persisted, expand: bool, now: i64) -> PersistedJobs {
        let (total, waiting, recorded_running) = (
            persisted.jobs.len(),
            persisted.waiting(),
            persisted.recorded_running(),
        );
        let (jobs, left_out) = bounded(persisted.jobs, None, expand);
        PersistedJobs {
            jobs: jobs.into_iter().map(|job| job.aged(now)).collect(),
            written_at: persisted.written_at,
            written_at_age: acquisition_store::age::ago(now, persisted.written_at),
            total,
            waiting,
            recorded_running,
            left_out,
            left_out_needs: (left_out > 0).then_some("expand"),
        }
    }

    /// The ledger's counts in the live list's shape, for one summary
    /// line: what was recorded running counts as running.
    pub fn counts(&self) -> JobCounts {
        JobCounts {
            total: self.total,
            by_state: ByState {
                running: self.recorded_running,
                waiting: self.waiting,
                ..ByState::default()
            },
            ..JobCounts::default()
        }
    }
}

/// One job: the daemon's reading, a parent's children counted beside it
/// (`children_of`), or with no daemon the ledger's row as recorded
/// (C45), with `next`, the command that starts a daemon.
#[derive(Clone, Debug)]
pub enum Job {
    Live {
        job: JobInfo,
        children: Option<ChildTally>,
    },
    Absent {
        persisted: PersistedJob,
        next: String,
    },
}

/// A terminal job's outcome with the job's id and, where known, its
/// account beside it (C53, additive): from the daemon, or from the
/// ledger on disk, which is final once the job is.
#[derive(Clone, Debug, Serialize)]
pub struct JobResult {
    pub job_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(flatten)]
    pub outcome: Outcome,
    /// C165: when the job was submitted, started and finished, each with
    /// its words (C163); absent where the daemon or the row has none.
    #[serde(flatten)]
    pub times: JobTimes,
    /// C23 (a parent's failure carries its children's tally): for a
    /// parent whose children failed, the first
    /// [`FAILED_CHILDREN_DETAILED`] of them with their kind, target and
    /// own error, read by the same reader as the parent (the daemon, or
    /// the ledger when none answers, C45), so one call answers what
    /// failed and why. The tally's `failed_ids` stays whole beside it:
    /// every id, details for the first ten. Empty, and absent from the
    /// JSON, for any other outcome.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub failed_children: Vec<FailedChild>,
    /// C231 (a moot job ends skipped): for a parent whose tally counts
    /// skipped children, the first [`FAILED_CHILDREN_DETAILED`] of them
    /// with their kind, target and reason, read as `failed_children`
    /// are. The tally's `skipped` and `skipped_ids` stay whole beside
    /// it. Empty, and absent from the JSON, where none was skipped.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub skipped_children: Vec<SkippedChild>,
    /// C165 and C143: a failure's way on as the surface that answers
    /// sends it back, each `{request, says}` ([`JobResult::offered`]);
    /// none for a kind whose way on sends nothing, or a failure from
    /// before the kinds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<Value>,
    /// What a cancelled refresh leaves, and how to get the rest
    /// ([`Outcome::Cancelled`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kept: Option<&'static str>,
    /// The person's act a failure asks for ([`JobResult::acted`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// The way on before a surface spells it ([`way_on`]).
    #[serde(skip)]
    pub way_on: Option<WayOn>,
    /// The job's kind, as the record that gave the outcome names it:
    /// the ledger's row, or the daemon's status where it still holds the
    /// job; `None` where neither names it. A
    /// renderer reads it here, never in a second read of the job.
    #[serde(skip)]
    pub kind: Option<String>,
}

/// What a cancelled refresh says of what had arrived.
const KEPT: &str = "what had arrived is kept; to fetch the rest, ask for the same refresh again";

impl JobResult {
    /// The result of a job of `kind`, where one is known, with what that
    /// kind's end leaves: a cancelled refresh keeps what had arrived.
    fn of_kind(mut self, kind: Option<String>) -> JobResult {
        let refresh = kind.as_deref() == Some("apply");
        self.kept = (refresh && matches!(self.outcome, Outcome::Cancelled)).then_some(KEPT);
        self.kind = kind;
        self
    }

    /// The result with the person's act its failure always asks for: a
    /// login where its account has no session. The login a 403 may ask
    /// for is a person's to judge, and stays in the way on's words.
    pub fn acted(mut self, frontend: &Frontend) -> JobResult {
        let no_session = matches!(
            self.outcome,
            Outcome::Failure {
                kind: Some(FailureKind::NotLoggedIn),
                ..
            }
        );
        self.next = no_session.then(|| frontend.act(crate::frontend::Act::LogIn));
        self
    }

    /// The result with its way on spelled by `surface` as `offers`.
    pub fn offered(mut self, surface: &dyn Surface) -> JobResult {
        if let Some(way_on) = &self.way_on {
            self.offers = way_on
                .ways
                .iter()
                .filter_map(|(way, says)| offer(way, says, surface))
                .collect();
        }
        self
    }
}

/// C165: a failed job's way on — the words every surface shares, and
/// the ways each spells in its own terms (C143).
#[derive(Clone, Debug, PartialEq)]
pub struct WayOn {
    /// What the failure leaves to do, in words: the reason the ways are
    /// offered, or, where none is, why.
    pub words: String,
    pub ways: Vec<(Way, String)>,
}

/// C165 (a failed job says what kind of failure it is): a failure's way on
/// by its kind, from the job's own `kind` and `params` where the reader
/// holds them. A block, and a 403 or 503 never retried, offers nothing that
/// sends (invariant 3). None for a failure with no kind, a success or a
/// cancellation.
pub fn way_on(
    outcome: &Outcome,
    id: u64,
    account: Option<&str>,
    job: Option<(&str, &Value)>,
    failed: &[FailedChild],
) -> Option<WayOn> {
    let Outcome::Failure {
        kind: Some(kind), ..
    } = outcome
    else {
        return None;
    };
    // the job's account as the daemon reported it, repeated as given
    let submit = |kind: &str, params: Value| Way::Submit {
        account: account.map(Selector::typed),
        kind: kind.to_string(),
        params,
    };
    // the same job again, where it is one a client may submit
    let again = |says: &str| -> Vec<(Way, String)> {
        job.filter(|(kind, _)| CLIENT_KINDS.contains(kind) || MOCK_ONLY_KINDS.contains(kind))
            .map(|(kind, params)| vec![(submit(kind, params.clone()), says.to_string())])
            .unwrap_or_default()
    };
    // the listing a 404's target is named in, its realm and league kept
    let listing = || -> Vec<(Way, String)> {
        let Some((kind, params)) = job else {
            return Vec::new();
        };
        let kept = |keys: &[&str]| -> Value {
            Value::Object(
                keys.iter()
                    .filter_map(|k| Some((k.to_string(), params.get(*k)?.clone())))
                    .collect(),
            )
        };
        match kind {
            // a client's stash params carry `sub: null` for a tab
            "stash" if params.get("sub").is_some_and(|sub| !sub.is_null()) => vec![(
                submit("stash", kept(&["realm", "league", "id"])),
                "the parent tab's fetch, which lists its substashes again".into(),
            )],
            "stash" => vec![(
                submit("stashes", kept(&["realm", "league"])),
                "the league's listing, which names its tabs again".into(),
            )],
            "character" => vec![(
                submit("characters", kept(&["realm"])),
                "the character list, which names the characters again".into(),
            )],
            _ => Vec::new(),
        }
    };
    let (words, ways) = match kind {
        FailureKind::NotFound => (
            "GGG has nothing there now; fetch what lists it again",
            listing(),
        ),
        FailureKind::Upstream => (
            "GGG's answer could not be used; submit the same job again later",
            again("the same job again, later"),
        ),
        FailureKind::RateLimited => (
            "a rate limit ended it; submit the same job again once the closure its 429 made has ended",
            again("the same job again, once the closure its 429 made has ended"),
        ),
        FailureKind::Blocked => (
            "do not submit it again, nor work like it: Cloudflare answered in GGG's place, which \
             is never retried; every route is closed while that closure stands: each wait is at \
             most an hour, then one send goes as its trial, whose answer ends the closure or \
             closes it again, and no verb opens it sooner: wait, there is nothing to run",
            Vec::new(),
        ),
        FailureKind::NotRetried => (
            "GGG answered 403 or 503, which is never retried: do not submit it again until a \
             person has looked; a 403 that names an authorization error asks for a login, a \
             person's (`acq auth`)",
            Vec::new(),
        ),
        FailureKind::NotRecorded => (
            "what it fetched is kept with its result",
            vec![(
                Way::Result { id, wait: false },
                "the result, which keeps what it fetched".into(),
            )],
        ),
        FailureKind::Children => (
            "its children failed; each failed child's own result says why",
            failed
                .iter()
                .map(|child| {
                    (
                        Way::Result {
                            id: child.job_id,
                            wait: false,
                        },
                        format!("failed child {}'s own result", child.job_id),
                    )
                })
                .collect(),
        ),
        FailureKind::NotLoggedIn => (
            "its account has no session to send with: a login, which is a person's (`acq auth`)",
            Vec::new(),
        ),
        FailureKind::Interrupted => (
            "a daemon's end stopped it; a new plan asks only for what is still missing, or submit the same job again",
            again("the same job again"),
        ),
        FailureKind::Internal => ("the daemon's own fault; nothing is offered", Vec::new()),
    };
    Some(WayOn {
        words: words.to_string(),
        ways,
    })
}

/// How many of a parent's failed children, and of its skipped ones, a
/// result details; the tally lists every id (C23, the one exemption from
/// the read economy's bound). The bound's own number, held once (C53).
pub const FAILED_CHILDREN_DETAILED: usize = acquisition_store::bound::LISTED;

/// One failed child of a parent, as the parent's result details it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FailedChild {
    pub job_id: u64,
    /// Its kind and target, empty when no record of the child can be
    /// read (live, a daemon that no longer holds it after a restart).
    pub kind: String,
    pub target: String,
    /// Its own error; or, where it cannot be read, what happened — that
    /// no result is retained, or why the read failed.
    pub error: String,
}

/// C231 (a moot job ends skipped): one skipped child of a parent, as the
/// parent's result details it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SkippedChild {
    pub job_id: u64,
    /// Its kind and target, empty when no record of the child can be
    /// read, as a failed child's are.
    pub kind: String,
    pub target: String,
    /// Why it was not sent, in the daemon's words; or, where its result
    /// cannot be read, what happened.
    pub reason: String,
}

/// The words for a child confirmed absent — the daemon does not know
/// its id, or the ledger holds no row for it — and for nothing else: a
/// read that failed for another reason says why (`child_said`).
pub const NO_RESULT: &str = "no result retained for this job";

/// The tally a parent's outcome carries: a failure's own, or the one in a
/// success's payload, which lists no failed child.
fn tally_of(outcome: &Outcome) -> Children {
    match outcome {
        Outcome::Failure { children, .. } => children.clone(),
        Outcome::Success { payload } => payload
            .get("children")
            .and_then(|tally| serde_json::from_value(tally.clone()).ok()),
        _ => None,
    }
    .unwrap_or_default()
}

/// A parent's children as its end counts them: the outcome's own tally,
/// whatever a reading before it saw. A cancelled one carries none, so
/// `read`, the last count, stands where nothing was left open in it. None
/// where neither counts them all.
pub(crate) fn final_tally(outcome: &Outcome, read: Option<ChildTally>) -> Option<ChildTally> {
    if matches!(outcome, Outcome::Cancelled) {
        return read.filter(|tally| tally.running + tally.waiting == 0);
    }
    let own = tally_of(outcome);
    let count = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
    let ended = [own.done, own.failed, own.cancelled, own.skipped];
    let total = ended.into_iter().fold(0, u64::saturating_add);
    (total > 0).then(|| ChildTally {
        total: count(total),
        done: count(own.done),
        failed: count(own.failed),
        cancelled: count(own.cancelled),
        skipped: count(own.skipped),
        running: 0,
        waiting: 0,
        next: None,
    })
}

/// What a child its parent's tally lists as `listed` (`failed` or
/// `skipped`) says of itself, from the read of its outcome, never a guess:
/// its own error or reason; a tally that disagrees with the child's own
/// outcome, said; [`NO_RESULT`] for confirmed absence alone (the daemon's
/// `unknown_job`, the ledger's missing row); any other failed read with
/// its cause.
fn child_said(listed: &str, read: Result<Outcome, Fault>) -> String {
    let own = match read {
        Ok(Outcome::Failure { error, .. }) if listed == "failed" => return error,
        Ok(Outcome::Skipped { reason }) if listed == "skipped" => return reason,
        Ok(Outcome::Success { .. }) => "a success",
        Ok(Outcome::Failure { .. }) => "a failure",
        Ok(Outcome::Cancelled) => "a cancellation",
        Ok(Outcome::Skipped { .. }) => "skipped",
        Err(Fault::Daemon(e)) if e.kind == ErrorKind::UnknownJob => return NO_RESULT.into(),
        Err(Fault::NoJobOnDisk { .. }) => return NO_RESULT.into(),
        Err(fault) => return format!("its result could not be read: {fault}"),
    };
    format!("the parent's tally lists it {listed}, but its own outcome is {own}")
}

/// A ledger row's outcome as the child reader takes it: none recorded,
/// or one this build cannot parse, each said.
fn disk_outcome(outcome: Option<Value>) -> Result<Outcome, String> {
    let Some(outcome) = outcome else {
        return Err("its row on disk records no outcome yet".into());
    };
    serde_json::from_value(outcome).map_err(|e| format!("its outcome on disk does not parse: {e}"))
}

impl Serialize for Jobs {
    /// Live: `running: true` beside the listed document ([`Listed`]).
    /// Absent: `running: false` and the persisted queue.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Jobs::Live(listed) => {
                #[derive(Serialize)]
                struct Live<'a> {
                    running: bool,
                    #[serde(flatten)]
                    listed: &'a Listed,
                }
                Live {
                    running: true,
                    listed,
                }
                .serialize(serializer)
            }
            Jobs::Absent { persisted } => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("running", &false)?;
                map.serialize_entry("persisted", persisted)?;
                map.end()
            }
        }
    }
}

impl Serialize for Job {
    /// Live: the job as the daemon reads it and, on a parent, `children`.
    /// Absent: `running: false`, the ledger's row and `next`.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Job::Live { job, children } => {
                #[derive(Serialize)]
                struct Live<'a> {
                    #[serde(flatten)]
                    job: &'a JobInfo,
                    #[serde(skip_serializing_if = "Option::is_none")]
                    children: &'a Option<ChildTally>,
                }
                Live { job, children }.serialize(serializer)
            }
            Job::Absent { persisted, next } => {
                let mut map = serializer.serialize_map(Some(3))?;
                map.serialize_entry("running", &false)?;
                map.serialize_entry("persisted", persisted)?;
                map.serialize_entry("next", next)?;
                map.end()
            }
        }
    }
}

/// C45 and C47 (no panic on input): a ledger row in the live list's
/// shape, for one table — no ETA (nothing is predicting), the state as
/// recorded. A state this build does not know is a fault naming the row.
pub fn job_info(job: &PersistedJob) -> Result<JobInfo, Fault> {
    let Some(state) = JobState::from_word(&job.state) else {
        return Err(Fault::Other(anyhow::anyhow!(
            "job {} on disk has state `{}`, which this build does not know",
            job.id,
            job.state
        )));
    };
    Ok(JobInfo {
        id: job.id,
        kind: job.kind.clone(),
        state,
        priority: job.priority,
        submitted_by: job.submitted_by.clone(),
        eta_seconds: None,
        parent: job.parent,
        retries: job.retries,
        account: job.account.clone(),
        params: job.params.clone(),
        times: times_of(job),
    })
}

/// C165: a ledger row's times as a job's record carries them, with the
/// words the row was said with.
fn times_of(job: &PersistedJob) -> JobTimes {
    JobTimes {
        submitted_at: Some(job.submitted_at),
        submitted_at_age: job.submitted_at_age.clone(),
        started_at: job.started_at,
        started_at_age: job.started_at_age.clone(),
        finished_at: job.finished_at,
        finished_at_age: job.finished_at_age.clone(),
    }
}

/// C4: a terminal job's outcome from the daemon, with its account where
/// the daemon still lists the job.
pub async fn result_live(client: &mut Client, id: u64) -> Result<JobResult, Fault> {
    let (outcome, times) = answer_live(client, id).await?;
    // A previous lifetime's job has no status; its outcome stands alone.
    let job = client.status(id).await.ok();
    let account = job.as_ref().and_then(|job| job.account.clone());
    let (failed_children, skipped_children) = children_live(client, &outcome).await;
    let way_on = way_on(
        &outcome,
        id,
        account.as_deref(),
        job.as_ref().map(|job| (job.kind.as_str(), &job.params)),
        &failed_children,
    );
    Ok(JobResult {
        job_id: id,
        account,
        outcome,
        times: said(times, acquisition_store::now()),
        failed_children,
        skipped_children,
        offers: Vec::new(),
        kept: None,
        next: None,
        way_on,
        kind: None,
    }
    .of_kind(job.map(|job| job.kind)))
}

/// C23, C231 and C45: a parent's first failed children and its first
/// skipped ones, read through the daemon, never the ledger while it
/// answers: their results across restarts, their kind and target while it
/// still holds them.
pub async fn children_live(
    client: &mut Client,
    outcome: &Outcome,
) -> (Vec<FailedChild>, Vec<SkippedChild>) {
    let tally = tally_of(outcome);
    let (mut failed, mut skipped) = (Vec::new(), Vec::new());
    for &job_id in tally.failed_ids.iter().take(FAILED_CHILDREN_DETAILED) {
        let (kind, target, error) = child_live(client, job_id, "failed").await;
        failed.push(FailedChild {
            job_id,
            kind,
            target,
            error,
        });
    }
    for &job_id in tally.skipped_ids.iter().take(FAILED_CHILDREN_DETAILED) {
        let (kind, target, reason) = child_live(client, job_id, "skipped").await;
        skipped.push(SkippedChild {
            job_id,
            kind,
            target,
            reason,
        });
    }
    (failed, skipped)
}

/// A child's kind, its target and what it says of itself ([`child_said`]).
async fn child_live(client: &mut Client, id: u64, listed: &str) -> (String, String, String) {
    let said = child_said(listed, outcome_live(client, id).await);
    match client.status(id).await {
        Ok(job) => (job.kind.clone(), job.target(), said),
        Err(_) => (String::new(), String::new(), said),
    }
}

/// C4: a terminal job's outcome from the daemon alone; a job not yet
/// terminal is the daemon's `wrong_state` refusal (C85).
pub async fn outcome_live(client: &mut Client, id: u64) -> Result<Outcome, Fault> {
    Ok(answer_live(client, id).await?.0)
}

/// [`outcome_live`] with the job's times as the daemon answers them
/// (C165), unsaid.
async fn answer_live(client: &mut Client, id: u64) -> Result<(Outcome, JobTimes), Fault> {
    match client
        .request(&Request::Result { id })
        .await
        .map_err(Fault::from_client)?
    {
        Response::Result { outcome, times, .. } => Ok((outcome, times)),
        Response::Error { kind, message } => Err(Fault::Daemon(DaemonError { kind, message })),
        other => Err(unexpected(other)),
    }
}

/// A cancel the daemon took (C4, jobs not calls): the job, and that its
/// cancel is asked; a running job stops at its next check, which its
/// result says. The one document every frontend answers a cancel with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CancelRequested {
    pub job_id: u64,
    pub cancel_requested: bool,
}

impl Frontend {
    /// C10: a cancel sent to the daemon running, cascading to the job's
    /// descendants; with none running, [`Fault::NoDaemon`].
    pub async fn cancel(&self, id: u64) -> Result<CancelRequested, Fault> {
        let mut client = self.attach().await?;
        match client
            .request(&Request::Cancel { id })
            .await
            .map_err(Fault::from_client)?
        {
            Response::Ack { .. } => Ok(CancelRequested {
                job_id: id,
                cancel_requested: true,
            }),
            Response::Error { kind, message } => Err(Fault::Daemon(DaemonError { kind, message })),
            other => Err(unexpected(other)),
        }
    }

    /// C45 (the ledger answers) and C10: the queue, live, or from the
    /// ledger on disk when no daemon answers; never spawns. The ledger holds open rows alone, so with no daemon
    /// the view does not narrow them.
    pub async fn jobs(&self, view: ListState, expand: bool) -> Result<Jobs, Fault> {
        match self.observe().await? {
            Some(mut client) => Ok(Jobs::Live(Listed::read(&mut client, view, expand).await?)),
            None => Ok(Jobs::Absent {
                persisted: self
                    .persisted()?
                    .map(|p| PersistedJobs::of(p, expand, acquisition_store::now())),
            }),
        }
    }

    /// C45 and C10: one job, live, a parent's children counted as a
    /// wait's progress counts them, or the ledger's row with `next` when
    /// no daemon answers; [`Fault::NoJobOnDisk`] when neither holds it.
    pub async fn job(&self, id: u64) -> Result<Job, Fault> {
        match self.observe().await? {
            Some(mut client) => {
                let job = client.status(id).await.map_err(Fault::from_client)?;
                let children = children_of(&mut client, &job).await?;
                Ok(Job::Live {
                    job: aged(job, acquisition_store::now()),
                    children,
                })
            }
            None => self.job_on_disk(id),
        }
    }

    /// C45: one job as the ledger on disk records it, its last write said
    /// as an age at the answer's time (C53), as the text says it.
    pub fn job_on_disk(&self, id: u64) -> Result<Job, Fault> {
        let record = self.record(id)?;
        Ok(Job::Absent {
            persisted: record.job.aged(acquisition_store::now()),
            next: self.act(Act::StartDaemon),
        })
    }

    /// C45 and C10: a terminal job's outcome, live, or from the ledger
    /// when no daemon answers, with its id and account beside it.
    pub async fn result(&self, id: u64) -> Result<JobResult, Fault> {
        match self.observe().await? {
            Some(mut client) => {
                let result = result_live(&mut client, id).await?;
                if result.kind.is_some() {
                    return Ok(result);
                }
                // a previous lifetime's job, whose kind the ledger names
                let kind = self.record(id).ok().map(|record| record.job.kind);
                Ok(result.of_kind(kind))
            }
            None => self.result_on_disk(id),
        }
    }

    /// C45: a terminal job's outcome as the ledger on disk holds it,
    /// which is final; an unfinished job is [`Fault::Unfinished`].
    pub fn result_on_disk(&self, id: u64) -> Result<JobResult, Fault> {
        let record = self.record(id)?;
        let Some(outcome) = record.outcome else {
            return Err(Fault::Unfinished {
                id,
                state: record.job.state,
                next: self.act(Act::StartDaemon),
            });
        };
        let outcome: Outcome = serde_json::from_value(outcome).map_err(|e| {
            Fault::Other(anyhow::anyhow!(
                "job {id}'s outcome on disk does not parse: {e}"
            ))
        })?;
        let tally = tally_of(&outcome);
        let failed_children: Vec<FailedChild> = (tally.failed_ids.iter())
            .take(FAILED_CHILDREN_DETAILED)
            .map(|&job_id| {
                let (kind, target, error) = self.child_on_disk(job_id, "failed");
                FailedChild {
                    job_id,
                    kind,
                    target,
                    error,
                }
            })
            .collect();
        let skipped_children: Vec<SkippedChild> = (tally.skipped_ids.iter())
            .take(FAILED_CHILDREN_DETAILED)
            .map(|&job_id| {
                let (kind, target, reason) = self.child_on_disk(job_id, "skipped");
                SkippedChild {
                    job_id,
                    kind,
                    target,
                    reason,
                }
            })
            .collect();
        let job = record.job.aged(acquisition_store::now());
        let way_on = way_on(
            &outcome,
            id,
            job.account.as_deref(),
            Some((job.kind.as_str(), &job.params)),
            &failed_children,
        );
        Ok(JobResult {
            job_id: id,
            outcome,
            times: times_of(&job),
            account: job.account,
            failed_children,
            skipped_children,
            offers: Vec::new(),
            kept: None,
            next: None,
            way_on,
            kind: None,
        }
        .of_kind(Some(job.kind)))
    }

    /// [`child_live`] from the ledger.
    fn child_on_disk(&self, id: u64, listed: &str) -> (String, String, String) {
        match self.record(id) {
            Ok(child) => {
                let said = match disk_outcome(child.outcome) {
                    Ok(outcome) => child_said(listed, Ok(outcome)),
                    Err(said) => said,
                };
                let target = target_of(&child.job.kind, &child.job.params);
                (child.job.kind, target, said)
            }
            Err(fault) => (String::new(), String::new(), child_said(listed, Err(fault))),
        }
    }

    /// C45: the ledger's open rows in this world, `None` when it has no
    /// queue yet. Read-only, never while a daemon answers.
    pub fn persisted(&self) -> Result<Option<Persisted>, Fault> {
        Persisted::observe_at(&self.root, self.provider).map_err(Fault::Unopened)
    }

    fn record(&self, id: u64) -> Result<PersistedRecord, Fault> {
        Persisted::observe_job_at(&self.root, self.provider, id)
            .map_err(Fault::Unopened)?
            .ok_or_else(|| Fault::NoJobOnDisk {
                id,
                next: self.act(Act::StartDaemon),
            })
    }
}

/// An answer of a shape the request does not take.
pub(crate) fn unexpected(response: Response) -> Fault {
    Fault::Transport(anyhow::anyhow!("unexpected response: {response:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C25 and C218: under a halt, a waited job is stranded when nothing
    /// in its tree runs. A parent holding its result for its children
    /// reads as running and runs nothing; a parent whose children are all
    /// done is concluding, and runs; a job outside the tree is not the
    /// waited job's.
    #[test]
    fn a_job_is_stranded_when_nothing_in_its_tree_runs() {
        use JobState::{Done, Running, Waiting};
        let job = |id: u64, state: JobState, parent: Option<u64>| JobInfo {
            id,
            kind: "fetch".into(),
            state,
            priority: Default::default(),
            submitted_by: "t".into(),
            eta_seconds: None,
            parent,
            retries: 0,
            account: None,
            params: Value::Null,
            times: JobTimes::default(),
        };
        let rows: [(&str, Vec<JobInfo>, bool); 10] = [
            ("a lone job waiting", vec![job(5, Waiting, None)], true),
            ("a lone job running", vec![job(5, Running, None)], false),
            (
                "a parent with a child running",
                vec![
                    job(5, Running, None),
                    job(6, Running, Some(5)),
                    job(7, Waiting, Some(5)),
                ],
                false,
            ),
            (
                "a parent whose children all wait",
                vec![
                    job(5, Running, None),
                    job(6, Done, Some(5)),
                    job(7, Waiting, Some(5)),
                ],
                true,
            ),
            (
                "a child holding for its own waiting child",
                vec![
                    job(5, Running, None),
                    job(6, Running, Some(5)),
                    job(8, Waiting, Some(6)),
                ],
                true,
            ),
            (
                "a grandchild running",
                vec![
                    job(5, Running, None),
                    job(6, Running, Some(5)),
                    job(8, Running, Some(6)),
                ],
                false,
            ),
            (
                "a parent whose children are all done, concluding",
                vec![job(5, Running, None), job(6, Done, Some(5))],
                false,
            ),
            (
                "a job running outside the tree",
                vec![job(4, Running, None), job(5, Waiting, None)],
                true,
            ),
            (
                "the waited job done between the reads",
                vec![job(5, Done, None)],
                false,
            ),
            (
                "the waited job failed between the reads",
                vec![job(5, JobState::Failed, None), job(6, Waiting, Some(5))],
                false,
            ),
        ];
        for (what, jobs, stranded) in rows {
            assert_eq!(nothing_runs(jobs, 5), stranded, "{what}");
        }
    }

    /// A parent's document says its children by state, under a result's
    /// words, with the soonest start among those waiting that have one;
    /// another parent's are not counted, and a job with none says nothing
    /// of them (C53, additive).
    #[test]
    fn a_parents_document_counts_its_children_and_a_lone_jobs_says_nothing_of_them() {
        use JobState::{Cancelled, Done, Failed, Running, Skipped, Waiting};
        let job = |id: u64, kind: &str, state, parent, eta_seconds| JobInfo {
            id,
            kind: kind.into(),
            state,
            priority: Default::default(),
            submitted_by: "t".into(),
            eta_seconds,
            parent,
            retries: 0,
            account: None,
            params: Value::Null,
            times: JobTimes::default(),
        };
        let parent = job(5, "apply", Running, None, None);
        let jobs = [
            parent.clone(),
            job(6, "stash", Done, Some(5), None),
            job(7, "stash", Done, Some(5), None),
            job(8, "stash", Failed, Some(5), None),
            job(9, "stash", Cancelled, Some(5), None),
            job(10, "stash", Skipped, Some(5), None),
            job(11, "stash", Running, Some(5), None),
            job(12, "stash", Waiting, Some(5), Some(343)),
            job(13, "character", Waiting, Some(5), Some(12)),
            job(14, "stash", Waiting, Some(5), None),
            job(15, "stash", Waiting, Some(4), Some(1)),
        ];
        let said = |children| {
            let job = parent.clone();
            serde_json::to_value(Job::Live { job, children }).unwrap()
        };
        assert_eq!(
            said(Some(ChildTally::of(&jobs, 5)))["children"],
            serde_json::json!({
                "total": 9, "done": 2, "failed": 1, "cancelled": 1, "skipped": 1,
                "running": 1, "waiting": 3,
                "next": { "kind": "character", "starts_in_seconds": 12 }
            })
        );
        assert_eq!(said(None), serde_json::to_value(&parent).unwrap());
    }

    /// A wait's pauses, by their lengths and no clock (C137): the first
    /// is 25 ms, each later one twice the last, and none is past a poll.
    #[test]
    fn a_waits_pauses_double_from_25_ms_up_to_a_poll() {
        let mut pauses = Pauses::default();
        let taken: Vec<u128> = (0..7).map(|_| pauses.take().as_millis()).collect();
        assert_eq!(taken, [25, 50, 100, 200, 400, 500, 500]);
        assert_eq!(POLL.as_millis(), 500);
    }

    /// The wait ends on a halt only when two readings in a row find the
    /// job stranded: one between a job's last answer and its end, or
    /// between a send-free job's listing and its pick, is read again.
    #[test]
    fn a_wait_ends_on_a_halt_read_twice_in_a_row() {
        let halt = || Some("ceiling: 2 of 2".to_string());
        let mut strand = Strand::default();
        assert_eq!(strand.read(halt()), None, "the first reading waits");
        assert_eq!(strand.read(None), None, "the job ran again");
        assert_eq!(strand.read(halt()), None, "a first reading again");
        assert_eq!(strand.read(halt()), halt(), "the second in a row ends it");
        let mut strand = Strand::default();
        assert_eq!(strand.read(None), None);
        assert_eq!(strand.read(None), None, "no halt, no end");
    }

    /// A round's readings come at a page's pace (C233): two stranded
    /// readings a poll apart end it with the halt's refusal, the one the
    /// wait ends on, which names the caller's command that lists jobs and,
    /// with none, says the rest; two closer than a poll do not, and a
    /// reading that close neither counts toward a halt nor clears one.
    #[test]
    fn a_round_ends_on_a_halt_read_twice_a_poll_apart_and_never_closer() {
        let halt = || Some("ceiling: 2 of 2".to_string());
        let start = std::time::Instant::now();
        let close = POLL / 5;

        let mut watch = Watch::default();
        assert_eq!(watch.read(halt(), start), None, "the first reading waits");
        assert_eq!(watch.read(halt(), start + POLL), halt(), "a poll apart");
        let refusal = halted(7, &halt().unwrap(), Some("jobs"));
        assert_eq!(refusal.kind(), "upstream");
        assert_eq!(
            refusal.to_string(),
            "the daemon halted (ceiling: 2 of 2), and nothing sends until the next daemon: \
             job 7 waits on disk for it, and `jobs` reads it"
        );
        assert_eq!(
            halted(7, &halt().unwrap(), None).to_string(),
            "the daemon halted (ceiling: 2 of 2), and nothing sends until the next daemon: \
             job 7 waits on disk for it",
            "with no command, the clause that names one is left out"
        );

        let mut watch = Watch::default();
        assert_eq!(watch.read(halt(), start), None);
        assert_eq!(
            watch.read(halt(), start + close),
            None,
            "a stop right after"
        );
        assert_eq!(watch.read(None, start + 2 * close), None, "a second page");
        assert_eq!(
            watch.read(halt(), start + POLL),
            halt(),
            "the close readings neither counted nor cleared the first"
        );

        let mut watch = Watch::default();
        assert_eq!(watch.read(halt(), start), None);
        assert_eq!(watch.read(None, start + POLL), None, "the job ran again");
        assert_eq!(watch.read(halt(), start + POLL + close), None);
        assert_eq!(watch.read(halt(), start + 2 * POLL), None, "a first again");
    }

    /// C216 (the ladder): a job's progress names the closures that can
    /// hold it: one over every route, which a block makes and every
    /// account's job waits under; its account's own; and one over a route
    /// no account owns (the token endpoint, whose refresh an account's job
    /// may wait on); never another account's.
    #[test]
    fn c216_a_jobs_closures_are_every_routes_its_accounts_and_the_accountless() {
        use acquisition_protocol::status::ClosureKind;
        let closure = |kind: ClosureKind, routes: &[&str]| Closure {
            kind,
            routes: routes.iter().map(|route| route.to_string()).collect(),
            since: 0,
            secs: 60,
            until: 0,
            trial_out: false,
        };
        let all = || {
            vec![
                closure(ClosureKind::Block, &[]),
                closure(ClosureKind::Run, &["stash@A#1", "stash-list@A#1"]),
                closure(ClosureKind::Limited, &["stash@B#2"]),
                closure(ClosureKind::Run, &["oauth-token"]),
            ]
        };
        let routes = |kept: Vec<Closure>| {
            kept.into_iter()
                .map(|closure| closure.routes.join(","))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            routes(of_account(all(), Some("A#1"))),
            ["", "stash@A#1,stash-list@A#1", "oauth-token"]
        );
        assert_eq!(
            routes(of_account(all(), Some("B#2"))),
            ["", "stash@B#2", "oauth-token"]
        );
        assert_eq!(routes(of_account(all(), None)), ["", "oauth-token"]);
    }
}
