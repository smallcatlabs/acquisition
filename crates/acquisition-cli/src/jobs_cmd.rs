//! The job verbs' text: submitting a job and waiting on it, its progress
//! lines, its report and outcome, and the jobs table, live and persisted
//! (C45).
//!
//! Rulings: `decisions/frontends.md`; the cross-cutting ones are `AGENTS.md`'s.

use std::io::{IsTerminal as _, Write as _};
use std::time::{Duration, Instant};

use acquisition_client::client::{Client, Observed, Signal, Subscription};
use acquisition_protocol::job::{JobInfo, JobTimes, Outcome};
use acquisition_protocol::protocol::ListState;
use acquisition_protocol::realm::Realm;
use acquisition_verbs::jobs::{job_info, result_live};
use acquisition_verbs::onward::{self, Offered};
use acquisition_verbs::words::times_said;
use acquisition_verbs::{
    At, Fault, Job, JobCounts, JobResult, Jobs, Listed, PersistedJobs, Progress,
};
use anyhow::{Result, bail};

use crate::run::{Ctx, attach};
use crate::terminal::{AlreadyReported, Terminal};
use acquisition_search::words::plural;

/// The job list with its ways on, as this terminal sends them: every job
/// where some are left out, and with no daemon the person's act that
/// starts one.
pub(crate) fn offered_jobs(cx: &Ctx, jobs: Jobs) -> Offered<Jobs> {
    let ways = onward::jobs(&jobs);
    let next = onward::jobs_act(&jobs).map(|act| cx.frontend.act(act));
    Offered::with(jobs, ways, &Terminal::this_command()).next(next)
}

/// ` (`every`)`, the command that lists what a text says it left out.
fn listed_by(every: Option<&str>) -> String {
    every
        .map(|every| format!(" (`{every}`)"))
        .unwrap_or_default()
}

/// The persisted queue as text (C45): what `jobs` says with no daemon —
/// the same table as the live list,
/// without ETAs, under a line that says how old the picture is and what
/// restores it. `persisted` is [`Jobs::Absent`]'s, none where this world
/// has no queue yet.
pub(crate) fn persisted_queue_text(
    persisted: Option<&PersistedJobs>,
    every: Option<&str>,
) -> Result<String> {
    let spawns = "a job command or `acq auth` starts one";
    Ok(match persisted {
        None => format!("daemon is not running; no queue on disk ({spawns})\n"),
        Some(p) if p.total == 0 => {
            format!("daemon is not running; nothing waits on disk ({spawns})\n")
        }
        Some(p) => {
            let jobs = p
                .jobs
                .iter()
                .map(job_info)
                .collect::<Result<Vec<_>, Fault>>()?;
            let mut text = format!(
                "daemon is not running; on disk: {} waiting, {} recorded running, written {} — \
                 a job command spawns a successor that restores them, and `acq cancel <id>` \
                 then acts on them\n{}{}",
                p.waiting,
                p.recorded_running,
                acquisition_store::age::ago(acquisition_store::now(), p.written_at),
                rows_text(&jobs),
                summary_text(&p.counts(), Counted::Ledger)
            );
            if p.left_out > 0 {
                text.push_str(&format!(
                    "{} more waiting or recorded running on disk not listed{}\n",
                    p.left_out,
                    listed_by(every)
                ));
            }
            text
        }
    })
}

/// `status <id>` with no daemon: the row as recorded, in `jobs`' absent
/// shape — `running: false` beside what the ledger holds, and `next`.
pub(crate) fn print_persisted_job(id: u64, job: &Job, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(job)?);
        return Ok(());
    }
    let Job::Absent { persisted, .. } = job else {
        return Ok(());
    };
    println!(
        "daemon is not running; job {id} as the ledger on disk records it, written {}",
        acquisition_store::age::ago(acquisition_store::now(), Some(persisted.updated_at)),
    );
    let job = job_info(persisted)?;
    print_table(std::slice::from_ref(&job));
    if let Some(words) = times_said(&job.times) {
        println!("job {id}: {words}");
    }
    Ok(())
}

/// C3 and C4: submit a job as this process, naming `account`, the one
/// [`crate::run::connect_as`] chose before the daemon was reached (C51).
pub(crate) async fn submit(
    cx: &Ctx,
    client: &mut Client,
    account: Option<&str>,
    kind: String,
    params: serde_json::Value,
    priority: u8,
) -> Result<u64> {
    Ok(
        acquisition_verbs::jobs::submit(&cx.frontend, client, &kind, params, priority, account)
            .await?,
    )
}

/// `jobs --watch`: the subscriber's sequence under C85, as the reference
/// consumer. Subscribe first, then take the snapshot over a request
/// connection to the same daemon instance (a restart landing between the
/// two connections starts the sequence over); a job that changes between
/// subscribing and reading is an event, never a gap. Every event is an
/// invalidation, so the job is re-read over the request connection before
/// its line is printed — an event never stands in for the read, and a
/// read that fails restarts the sequence rather than trusting the hint.
/// On `resync_required` the lagged subscription is dropped — its queued
/// events predate any snapshot taken now — and the sequence starts over
/// with a fresh subscription and snapshot; when the daemon goes, observe
/// it again — an observer never spawns — and subscribe and snapshot
/// afresh if it is back. Pinned by `tests/watch_recovery.rs`.
pub(crate) async fn watch_jobs(cx: &Ctx, json: bool, view: ListState, all: bool) -> Result<()> {
    // each snapshot the `jobs` document (C149), the newest ten open and
    // ten finished beside the counts of every job, every one under
    // `--all` (C53, C166)
    let print_snapshot = |listed: Listed| -> Result<()> {
        let jobs = offered_jobs(cx, Jobs::Live(listed));
        if json {
            println!("{}", serde_json::to_string_pretty(&jobs)?);
        } else if let Jobs::Live(listed) = &jobs.answer {
            print!("{}", jobs_text(listed, jobs.offers.whole()));
        }
        Ok(())
    };
    loop {
        let mut subscription = match Subscription::observe_at(&cx.frontend.root).await? {
            Observed::Compatible(subscription) => subscription,
            Observed::Absent => bail!("daemon stopped (it spawns on demand for job commands)"),
            Observed::Incompatible(found) => bail!("{found}"),
            Observed::Unresponsive(found) => bail!("{found}"),
        };
        let mut client = attach(cx).await?;
        if client.daemon().pid() != subscription.daemon().pid() {
            // A restart between the two connections: the subscription is
            // to a daemon that is gone. Start over.
            continue;
        }
        print_snapshot(Listed::read(&mut client, view, all).await?)?;
        loop {
            let signal = match subscription.next().await {
                Ok(signal) => signal,
                // A transport failure mid-stream is a disconnect; anything
                // else is a protocol violation worth stopping on.
                Err(e) if e.downcast_ref::<std::io::Error>().is_some() => None,
                Err(e) => return Err(e),
            };
            match signal {
                Some(Signal::Event(hint)) => {
                    // The read, never the hint, is what gets printed; a
                    // read that fails restarts the sequence.
                    let job = match client.status(hint.id).await {
                        Ok(job) => job,
                        Err(e) => {
                            if !json {
                                println!(
                                    "re-reading job {} failed ({e:#}); subscribing and reading again",
                                    hint.id
                                );
                            }
                            break;
                        }
                    };
                    if json {
                        // its times said, as every job document says them (C165)
                        let job = acquisition_verbs::jobs::aged(job, acquisition_store::now());
                        println!("{}", serde_json::to_string(&job)?);
                    } else {
                        println!("job {:>3}  {:<8} -> {}", job.id, job.kind, job.state);
                    }
                }
                Some(Signal::ResyncRequired { missed }) => {
                    if !json {
                        println!("missed {missed} event(s); subscribing and reading again");
                    }
                    break;
                }
                None => {
                    if !json {
                        println!("daemon went away; watching for it");
                    }
                    break;
                }
            }
        }
    }
}

/// Default CLI mode: block with progress until the job finishes, then print
/// its result. This is where "rate limited, retrying in 4m37s..." UX lives.
pub(crate) async fn block_on_job(
    frontend: &acquisition_verbs::Frontend,
    client: &mut Client,
    id: u64,
    json: bool,
) -> Result<()> {
    wait_for_job(client, id, json).await?;
    print_result(frontend, client, id, json, true).await
}

/// [`block_on_job`] for a job asked in one place, which its result says
/// beside itself (C235): in the document, and in text on stderr, since
/// stdout is GGG's answer.
pub(crate) async fn block_on_job_at(
    frontend: &acquisition_verbs::Frontend,
    client: &mut Client,
    id: u64,
    realm: Realm,
    league: Option<String>,
    json: bool,
) -> Result<()> {
    wait_for_job(client, id, json).await?;
    let result = result_live(client, id).await?;
    let at = At {
        answer: result.acted(frontend).offered(&Terminal::writing()),
        realm,
        league,
    };
    if json {
        return print_document(&at, &at.answer.outcome);
    }
    eprintln!("{}", at.line());
    print_outcome(frontend, &at.answer, false, true)
}

/// Progress is redrawn in place only on a tty; captured output (the
/// driver's `.out` files, an agent's shell) gets a plain line per change,
/// at most every this often — a 13-minute apply is not 1,500 lines.
const PROGRESS_EVERY: Duration = Duration::from_secs(10);

/// Block until the job is terminal and return its outcome, through the
/// layer's wait (C4). Progress goes to stderr: stdout is the answer and
/// nothing else, in text mode as in JSON, so what a caller captures is
/// what the job returned. `quiet` skips the progress line.
pub(crate) async fn wait_for_job(client: &mut Client, id: u64, quiet: bool) -> Result<Outcome> {
    let mut progress = Progressor::new();
    let mut report = |p: &Progress| progress.report(p);
    let outcome = acquisition_verbs::jobs::wait(
        client,
        id,
        (!quiet).then_some(&mut report as &mut (dyn FnMut(&Progress) + Send)),
        Some("jobs"),
    )
    .await?;
    Ok(outcome)
}

/// The progress line's state: redrawn in place on a tty, a plain line per
/// change elsewhere, at most every [`PROGRESS_EVERY`].
pub(crate) struct Progressor {
    tty: bool,
    last: String,
    last_print: Option<Instant>,
}

impl Progressor {
    pub(crate) fn new() -> Progressor {
        Progressor {
            tty: std::io::stderr().is_terminal(),
            last: String::new(),
            last_print: None,
        }
    }

    /// One reading of the job, its line the verbs' whole: printed when it
    /// changed and is due, and a tty's line ended once the job is
    /// terminal.
    pub(crate) fn report(&mut self, p: &Progress) {
        let terminal = p.job.state.is_terminal();
        let line = acquisition_verbs::words::progress_line(p, acquisition_store::now());
        let due = self
            .last_print
            .is_none_or(|t| t.elapsed() >= PROGRESS_EVERY);
        if line != self.last && (self.tty || terminal || due) {
            if self.tty {
                eprint!("\r\x1b[2K{line}");
                std::io::stderr().flush().ok();
            } else {
                eprintln!("{line}");
            }
            self.last = line;
            self.last_print = Some(Instant::now());
        }
        if terminal && self.tty {
            eprintln!();
        }
    }
}

/// `waited`: the job's last progress line said its times (C165), so the
/// text says them no second time.
pub(crate) async fn print_result(
    frontend: &acquisition_verbs::Frontend,
    client: &mut Client,
    id: u64,
    json: bool,
    waited: bool,
) -> Result<()> {
    print_job_result(frontend, &result_live(client, id).await?, json, waited)
}

/// `acq result` with no daemon (C45): the ledger's finished job, printed
/// as a daemon's answer is ([`print_result`]).
pub(crate) fn print_result_on_disk(
    frontend: &acquisition_verbs::Frontend,
    id: u64,
    json: bool,
) -> Result<()> {
    print_job_result(frontend, &frontend.result_on_disk(id)?, json, false)
}

/// A finished job's result, whoever read it. An apply's success, its
/// kind read with its outcome, prints its report: the line, its skipped
/// rows; its times in words on stderr unless `waited` (its last
/// progress line said them). Any other outcome prints through the one
/// renderer, as does an apply's success whose kind went with a daemon's
/// restart, which prints its payload.
fn print_job_result(
    frontend: &acquisition_verbs::Frontend,
    result: &JobResult,
    json: bool,
    waited: bool,
) -> Result<()> {
    if json
        || !matches!(result.outcome, Outcome::Success { .. })
        || result.kind.as_deref() != Some("apply")
    {
        return print_outcome(frontend, result, json, waited);
    }
    print!("{}", report(result));
    if !waited && let Some(words) = times_said(&result.times) {
        eprintln!("job {}: {words}", result.job_id);
    }
    Ok(())
}

/// A terminal job's document on stdout, and the exit its outcome gives.
fn print_document(document: &impl serde::Serialize, outcome: &Outcome) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(document)?);
    match outcome {
        Outcome::Success { .. } | Outcome::Skipped { .. } => Ok(()),
        Outcome::Failure { .. } | Outcome::Cancelled => Err(AlreadyReported.into()),
    }
}

/// A terminal job's outcome, from the daemon or from the ledger on disk.
/// JSON is the layer's document, the outcome with the job's id, account
/// and failed and skipped children beside it (additive, C53): a blocking
/// verb has no other way to say which job it was or whose. A success
/// exits 0, and so does a skipped job (C231, a moot job ends skipped: no
/// failure), its reason on stdout — a failed or cancelled job left
/// nothing on stdout to use, so the exit says so in both modes (C11),
/// and the text of one is [`report`]'s on stderr; the JSON outcome
/// is the report, and main adds no second message. Its times in words
/// (C165) follow on stderr, a success's on a line of their own beside
/// the payload, unless `waited`: the job's last progress line said them.
pub(crate) fn print_outcome(
    frontend: &acquisition_verbs::Frontend,
    result: &JobResult,
    json: bool,
    waited: bool,
) -> Result<()> {
    // C165 and C143: a failure's way on as this terminal's command lines
    let result = &result.clone().acted(frontend).offered(&Terminal::writing());
    if json {
        return print_document(result, &result.outcome);
    }
    let times = times_said(&result.times).filter(|_| !waited);
    match &result.outcome {
        Outcome::Success { payload } => {
            println!("{}", serde_json::to_string_pretty(payload)?);
            if let Some(words) = times {
                eprintln!("job {}: {words}", result.job_id);
            }
            Ok(())
        }
        Outcome::Skipped { .. } => {
            print!("{}", report(result));
            if let Some(words) = times {
                eprintln!("job {}: {words}", result.job_id);
            }
            Ok(())
        }
        Outcome::Failure { .. } | Outcome::Cancelled => {
            let mut text = report(result);
            text.push_str(&way_on_line(result));
            if let Some(words) = times {
                text.push_str(&format!("  {words}\n"));
            }
            bail!("{}", text.trim_end())
        }
    }
}

/// A finished job's report as this terminal prints it
/// ([`acquisition_verbs::words::job_report`]), the command that shows
/// its whole result named where the report points at it.
pub(crate) fn report(result: &JobResult) -> String {
    let command = format!("acq result {} --json", result.job_id);
    acquisition_verbs::words::job_report(result, Some(&command))
}

/// C165: a failed job's way on as one line of text
/// ([`acquisition_verbs::words::way_on_said`]): the words and the first
/// offer's command line, then the rest counted, which `--json` lists.
pub(crate) fn way_on_line(result: &JobResult) -> String {
    let line = acquisition_verbs::words::way_on_said(result);
    let spelled = result
        .offers
        .first()
        .is_some_and(|o| o["request"].as_str().is_some());
    match (result.offers.len(), line.strip_suffix('\n')) {
        (n @ 2.., Some(line)) if spelled => {
            format!("{line}, and {} more in `--json`'s offers\n", n - 1)
        }
        _ => line,
    }
}

/// C165: the latest of a job's times in words, the jobs table's `when`:
/// its finish, else its start, else its submission.
fn latest_said(times: &JobTimes) -> String {
    [
        ("finished", &times.finished_at_age),
        ("started", &times.started_at_age),
        ("submitted", &times.submitted_at_age),
    ]
    .into_iter()
    .find_map(|(what, age)| Some(format!("{what} {}", age.as_deref()?)))
    .unwrap_or_default()
}

/// `jobs` as text, a function of its document (C53, C149): the rows,
/// the counts by state read from the document, and what it left out —
/// the earliest open and finished past the newest ten of each — with
/// `every`, the document's offer that lists them.
pub(crate) fn jobs_text(listed: &Listed, every: Option<&str>) -> String {
    let mut out = String::new();
    if !listed.rows.is_empty() {
        out.push_str(&rows_text(&listed.rows));
    }
    out.push_str(&summary_text(&listed.counts, Counted::Live));
    if listed.open_left_out > 0 {
        out.push_str(&format!(
            "{} earlier open jobs not listed{}\n",
            listed.open_left_out,
            listed_by(every)
        ));
    }
    if listed.finished_left_out > 0 {
        out.push_str(&format!(
            "{} earlier finished jobs not listed{}\n",
            listed.finished_left_out,
            listed_by(every)
        ));
    }
    out
}

pub(crate) fn print_table(jobs: &[JobInfo]) {
    print!("{}", table_text(jobs));
}

fn table_text(jobs: &[JobInfo]) -> String {
    if jobs.is_empty() {
        return "no jobs\n".to_string();
    }
    rows_text(jobs) + &summary_text(&JobCounts::of(jobs), Counted::Selected)
}

fn rows_text(jobs: &[JobInfo]) -> String {
    // Widths from the data: a route label or an account name must never
    // push the columns out of line or be cut.
    let rows: Vec<[String; 10]> = jobs
        .iter()
        .map(|job| {
            [
                job.id.to_string(),
                job.parent.map(|p| p.to_string()).unwrap_or_default(),
                job.kind.clone(),
                job.target(),
                if job.retries > 0 {
                    format!("{} ↻{}", job.state, job.retries)
                } else {
                    job.state.to_string()
                },
                job.priority.to_string(),
                job.account.clone().unwrap_or_else(|| "-".into()),
                job.submitted_by.clone(),
                latest_said(&job.times),
                job.eta_seconds
                    .map(|s| format!("~{s}s"))
                    .unwrap_or_default(),
            ]
        })
        .collect();
    let heads = [
        "id", "parent", "kind", "target", "state", "prio", "account", "by", "when", "eta",
    ];
    let mut w = [0usize; 10];
    for (i, h) in heads.iter().enumerate() {
        w[i] = h.len();
    }
    for r in &rows {
        for (i, cell) in r.iter().enumerate() {
            w[i] = w[i].max(cell.chars().count());
        }
    }
    let line = |cells: [&str; 10]| {
        format!(
            "{:>w0$}  {:>w1$}  {:<w2$}  {:<w3$}  {:<w4$}  {:>w5$}  {:<w6$}  {:<w7$}  {:<w8$}  {}",
            cells[0],
            cells[1],
            cells[2],
            cells[3],
            cells[4],
            cells[5],
            cells[6],
            cells[7],
            cells[8],
            cells[9],
            w0 = w[0],
            w1 = w[1],
            w2 = w[2],
            w3 = w[3],
            w4 = w[4],
            w5 = w[5],
            w6 = w[6],
            w7 = w[7],
            w8 = w[8],
        )
    };
    let mut out = format!("{}\n", line(heads).trim_end());
    for r in &rows {
        out.push_str(&format!(
            "{}\n",
            line([
                &r[0], &r[1], &r[2], &r[3], &r[4], &r[5], &r[6], &r[7], &r[8], &r[9]
            ])
            .trim_end()
        ));
    }
    out
}

/// Where a job table's counts were taken (C146: a count says what it
/// counts): one summary line serves three reads, each saying its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Counted {
    /// The live list: the jobs this daemon holds, those submitted to it
    /// and those it restored from the ledger alike.
    Live,
    /// The ledger read with no daemon: what is on disk, its `running`
    /// recorded rather than current, and no `done` recorded at all.
    Ledger,
    /// The jobs a command selected: those it shows.
    Selected,
}

/// The last line of a job table: the counts by state, where they were
/// taken ([`Counted`]), and for what waits when the next starts and when
/// the last does — a start, never an end: how long a request then takes
/// is not predicted.
fn summary_text(counts: &JobCounts, counted: Counted) -> String {
    if counts.total == 0 {
        return "no jobs\n".to_string();
    }
    let by = &counts.by_state;
    let running = match counted {
        Counted::Ledger => format!("{} recorded running", by.running),
        Counted::Live | Counted::Selected => format!("{} running", by.running),
    };
    let mut parts = vec![running];
    let waiting = by.waiting;
    parts.push(
        match (counts.next_starts_in_seconds, counts.last_starts_in_seconds) {
            (Some(next), Some(last)) if last > next => {
                format!("{waiting} waiting (next starts in ~{next}s, the last in ~{last}s)")
            }
            (Some(next), _) => format!("{waiting} waiting (next starts in ~{next}s)"),
            _ => format!("{waiting} waiting"),
        },
    );
    if counted == Counted::Ledger {
        return format!(
            "{} on disk: {}; done not recorded\n",
            plural(counts.total, "job", "jobs"),
            parts.join(", ")
        );
    }
    parts.push(format!("{} done", by.done));
    if by.failed > 0 {
        parts.push(format!("{} failed", by.failed));
    }
    if by.cancelled > 0 {
        parts.push(format!("{} cancelled", by.cancelled));
    }
    if by.skipped > 0 {
        parts.push(format!("{} skipped", by.skipped));
    }
    let held = match counted {
        Counted::Live => " this daemon holds (its own and the restored)",
        Counted::Ledger | Counted::Selected => "",
    };
    format!(
        "{}{held}: {}\n",
        plural(counts.total, "job", "jobs"),
        parts.join(", ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_protocol::job::{FailureKind, JobState};
    use acquisition_protocol::protocol::ListCounts;

    /// C53 and C149: `jobs`' text is a function of its document — the
    /// counts line read from it over every job, and what it left out,
    /// open and finished apart, each with the flag that lists every one
    /// (the open jobs are cut too);
    /// C166: the counts are the daemon's, over jobs the rows leave out.
    #[test]
    fn c149_the_jobs_text_counts_every_job_and_says_what_it_left_out() {
        let job = |id: u64, state: JobState| JobInfo {
            id,
            kind: "sleep".into(),
            state,
            priority: 0,
            submitted_by: "cli:1".into(),
            eta_seconds: (state == JobState::Waiting).then_some(id),
            parent: None,
            retries: 0,
            account: None,
            params: serde_json::json!({}),
            times: Default::default(),
        };
        // the daemon's whole list: 15 done, 13 waiting, the soonest
        // waiting starting in 16 s and the latest in 28 s
        let counts = ListCounts {
            total: 28,
            waiting: 13,
            done: 15,
            soonest_eta_seconds: Some(16),
            latest_eta_seconds: Some(28),
            ..ListCounts::default()
        };
        // the first pages: the newest ten of each state
        let newest: Vec<JobInfo> = (6..=15)
            .map(|id| job(id, JobState::Done))
            .chain((19..=28).map(|id| job(id, JobState::Waiting)))
            .collect();
        let text = jobs_text(
            &Listed::of(newest, &counts, ListState::All),
            Some("acq jobs --all"),
        );
        assert_eq!(text.lines().filter(|l| l.contains(" sleep ")).count(), 20);
        assert!(
            text.contains(
                "28 jobs this daemon holds (its own and the restored): 0 running, 13 waiting (next starts in ~16s, the last in ~28s), 15 done\n"
            ),
            "{text}"
        );
        assert!(
            text.ends_with(
                "3 earlier open jobs not listed (`acq jobs --all`)\n5 earlier finished jobs not listed (`acq jobs --all`)\n"
            ),
            "{text}"
        );
        let every: Vec<JobInfo> = (1..=15)
            .map(|id| job(id, JobState::Done))
            .chain((16..=28).map(|id| job(id, JobState::Waiting)))
            .collect();
        let all = jobs_text(
            &Listed::of(every, &counts, ListState::All),
            Some("acq jobs --all"),
        );
        assert_eq!(all.lines().filter(|l| l.contains(" sleep ")).count(), 28);
        assert!(!all.contains("not listed"), "{all}");
        // a view narrowed to the open jobs leaves out none of the finished
        let open: Vec<JobInfo> = (19..=28).map(|id| job(id, JobState::Waiting)).collect();
        let narrowed = jobs_text(
            &Listed::of(open, &counts, ListState::Open),
            Some("acq jobs --all"),
        );
        assert!(
            narrowed.ends_with("3 earlier open jobs not listed (`acq jobs --all`)\n"),
            "{narrowed}"
        );
        // a selected job's table keeps its own context: the jobs it shows
        let one = table_text(&[job(3, JobState::Waiting)]);
        assert!(
            one.ends_with("1 job: 0 running, 1 waiting (next starts in ~3s), 0 done\n"),
            "{one}"
        );
        // a waiting job with no estimate (its route's trial is out) may
        // start before or after the other: no start is named
        let unestimated = JobInfo {
            eta_seconds: None,
            ..job(4, JobState::Waiting)
        };
        let two = table_text(&[job(3, JobState::Waiting), unestimated]);
        assert!(
            two.ends_with("2 jobs: 0 running, 2 waiting, 0 done\n"),
            "{two}"
        );
    }

    /// C165 and invariant 3 (never retry through a block): a blocked
    /// fetch's result offers nothing at this terminal, and its one line
    /// of text says not to submit it again, naming no command.
    #[test]
    fn c165_a_blocked_fetch_offers_nothing_and_says_not_to_retry() {
        let outcome = Outcome::failure(
            FailureKind::Blocked,
            "GET /stash/Standard/t1 returned 403 Forbidden; NOT retrying",
        );
        let params = serde_json::json!({ "league": "Standard", "id": "t1" });
        let way_on = acquisition_verbs::jobs::way_on(
            &outcome,
            5,
            Some("alice"),
            Some(("stash", &params)),
            &[],
        );
        let result = JobResult {
            job_id: 5,
            account: Some("alice".into()),
            outcome,
            times: Default::default(),
            failed_children: Vec::new(),
            skipped_children: Vec::new(),
            offers: Vec::new(),
            next: None,
            way_on,
            kind: None,
        }
        .offered(&Terminal::writing());
        assert!(result.offers.is_empty(), "{:?}", result.offers);
        let line = way_on_line(&result);
        assert!(line.contains("do not submit it again"), "{line}");
        assert!(
            !line.contains('`'),
            "a blocked fetch names no command: {line}"
        );
    }

    /// C165 and C143: a parent whose three children failed offers each
    /// child's result; this terminal's line names the first as its
    /// command and counts the rest, which only `--json` lists (the
    /// verbs' line says no count, `words::way_on_said`).
    #[test]
    fn c165_a_failures_way_on_line_counts_the_offers_past_the_first() {
        let child = |job_id: u64| acquisition_verbs::FailedChild {
            job_id,
            kind: "stash".into(),
            target: format!("Standard/t{job_id}"),
            error: format!("GET /stash/Standard/t{job_id} returned 404"),
        };
        let failed = vec![child(7), child(8), child(9)];
        let outcome = Outcome::failure(FailureKind::Children, "3 of 5 child jobs failed, 2 done");
        let way_on = acquisition_verbs::jobs::way_on(&outcome, 4, None, None, &failed);
        let result = JobResult {
            job_id: 4,
            account: None,
            outcome,
            times: Default::default(),
            failed_children: failed,
            skipped_children: Vec::new(),
            offers: Vec::new(),
            next: None,
            way_on,
            kind: None,
        }
        .offered(&Terminal::writing());
        assert_eq!(
            way_on_line(&result),
            "  its children failed; each failed child's own result says why: \
             `acq result 7 --json`, and 2 more in `--json`'s offers\n"
        );
    }
}
