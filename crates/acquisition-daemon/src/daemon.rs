//! The daemon: one job queue, a dispatcher running at most one task per
//! scheduling key, and a JSON-lines server on a Unix socket or, on
//! Windows, a named pipe (C112). It owns the shared state and clients
//! reach it over local IPC (C2); every API request is a job, never a call
//! (C4).
//!
//! Lifecycle follows the gpg-agent model: clients spawn it on demand, it exits
//! on its own an hour after its last connection, submit or job's end, with
//! no live jobs (C3).
//!
//! This file holds the daemon's state and what every part of it calls:
//! the knobs, `Entry`, `Refusal`, the session layer, `Shared`, the
//! `Daemon` struct, the credential store and the basics. Its children,
//! under `daemon/`, one line each:
//!
//! - `endpoint.rs`: the socket or named pipe on each platform.
//! - `routes.rs`: the routes and the per-route knowledge.
//! - `queue.rs`: the persisted queue and its admission.
//! - `dispatch.rs`: the dispatcher and a job's life.
//! - `kinds.rs`: what each job kind does and what it records.
//! - `login.rs`: the login flow, logout and forget.
//! - `held.rs`: the credentials lock as a type.
//! - `refresh.rs`: the single-flight refresh and the dead bearer.
//! - `quote.rs`: the quote.
//! - `life.rs`: the lifecycle as a machine (C157): serving, the drain, the leave.
//! - `server.rs`: the connection, the requests, the idle verdict and the
//!   lifecycle's driver, and the exit.
//! - `start.rs`: `run`, the locks, the log and the knobs read at start.
//!
//! The tests are `tests.rs` and the files under `tests/`.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C31** (one daemon, many sessions): the Cloudflare bound is the
//!   choke point's step (C222: one send in flight per lane, 200 ms
//!   between any two starts), per process; the real-mode lock that keeps a second real daemon from
//!   doubling it (C83, C132) is taken in `run` (`start.rs`) before the log
//!   directory is made, the log rotated or opened, or anything sends,
//!   whatever the root — a refused contender may append its refusal to an
//!   existing log afterward. GGG counts `Account` rules per account
//!   (N37), so two accounts never contend on the policies'
//!   counters (ground truth's layer 2): what they share is the per-IP
//!   Cloudflare bound (layer 1) and the `Ip`-scoped token endpoint, which
//!   is what the one choke point exists for. Every persisted account is
//!   restored as a live session at start. Limiter and opened-route keying
//!   is a **precondition of the session map, not an optimization**: with
//!   two live sessions on one policy each response would overwrite shared
//!   state with a different account's counters, and the next send from
//!   the other account floods (a 429 path). As built: the endpoint key is
//!   `route@account`; a policy's state is keyed `name@account` only when
//!   *every* rule of the policy is `Account`-scoped and the send had an
//!   account — `Ip` rules, mixed scopes, and accountless sends share the
//!   bare name (over-waits at worst), one notch more conservative than
//!   "Account rules per account" if GGG ever mixes scopes in one policy.
//!   The token route (`oauth-token`) is deliberately accountless: it is
//!   `Ip`-scoped and is sent no HEAD first (C223), so an accounted key
//!   would be unpaced on an account's first login.
//! - **C49** (only the session layer interprets accounts; retired, its
//!   reason is this comment): everywhere else an account is data — a
//!   field on the job, a path segment for the store, an opaque key
//!   component for the limiter — since an `if account == …` outside the
//!   session layer is a second interpreter of what an account means. The
//!   limiter never reads the account in its key; scope comes from
//!   `X-Rate-Limit-Rules`.
//! - **C50** (the account key is the profile uuid): after token exchange
//!   the daemon submits a profile job — causal service of the client's
//!   `acq auth` — and the session is registered, the keyring written, and
//!   `accounts.json` updated only when the uuid lands. A retry repeats the
//!   token exchange, paced by the `Ip`-scoped token policy, so a retry
//!   loop is already bounded. The token response's `username`
//!   (`name#discriminator`) stays the display name, and what a person
//!   types at a frontend's door. An index entry without a uuid restores
//!   no session: one re-auth, no migration. The mock serves deterministic
//!   per-username uuids.
//! - **C51** (no default account): the index file is
//!   `store/<provider>/accounts.json` (username, uuid when known, last
//!   login); a frontend's door matches a name, with or without its
//!   discriminator, or a uuid there, and sends the account's id.
//!   GUI/MCP hold their own selection and pass it. One-off (non-persisted)
//!   sessions are accounts: listed, selectable, marked "not persisted".
//!   `account` is a protocol field on `Submit`/`JobInfo`, not a params
//!   entry; fixed at submit (resolved against the live session, refused
//!   before a job exists otherwise), checked again at the moment a token
//!   is taken (a mismatch fails the job with no send), and it selects the
//!   store file — never the session at landing time. Shown in `jobs`,
//!   `dash`, the daemon log, and the journal (the `route` field is the
//!   endpoint key, `stash@<account id>`).
//! - **C210** (an account is its id on the socket): `account` on a
//!   request and on a job is the account's profile uuid, compared whole;
//!   the sessions are held by it (`Sessions`), and no request's string is
//!   matched against a name. A string that is no id the index holds is
//!   `unknown_account`, and an id with no session `not_logged_in`
//!   (`resolve_account`, `index_judged`). A login's own profile fetch,
//!   made before an id exists, names no account (`login.rs`).
//! - **C211** (what the daemon remembers is filed under the id): the
//!   endpoint key is built from the job's account (`keyed_route_for`),
//!   so the limiter's state, a held wait, an opened route and a closed
//!   route are under `route@<account id>`, and the dead-grant mark's calls take the
//!   id; a refresh that reports a new username changes the session's
//!   `username` and the index alone.
//! - **Per-endpoint HEADs** (N24, N38, N39): the free HEAD is per
//!   endpoint, not an API property — `HEAD /account/leagues` is counted
//!   and `HEAD /profile` is 403, so both routes are in `NO_HEAD_ROUTES`
//!   (`daemon/routes.rs`, C32), excused from a route's opening HEAD
//!   (C223) and taught by their first GET; pacing was never wrong
//!   (headers are post-increment and trusted), a HEAD there is just a
//!   wasted hit.
//! - **Store and keyring:** under `store/<provider>/`, the facts file the
//!   account's index entry names (`AccountEntry::facts_path`, C201),
//!   opened lazily on first record; `tabs`/`items`/`store` take the selector and never
//!   span accounts. Keyring: one entry per account, filed under its id
//!   (C224, a keyring entry is filed under its account's id); the index file is how
//!   the daemon knows which entries to restore (the keyring crate cannot
//!   enumerate). Restore continues past a dead grant — the terminal-grant
//!   mark is per session. The `jobs` table lives in the per-daemon
//!   `daemon.db`, not inside an account file, and carries the account
//!   column (C6).
//! - **Mock:** the login page accepts any username and policies count per
//!   username (the access token carries it, `at-<user>-<rand>`), so
//!   two-account tests can distinguish per-account from shared counting.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use acquisition_store::jobs::{JobDb, JobRow, ListedJob, Retention};
use acquisition_store::world::{BuildLock, Lock, NotTaken, World, app_runtime_dir};
use acquisition_store::{Endpoint, FactsBinding, FactsWriter, Index};
use anyhow::Result;
use serde_json::{Value, json};
use tokio::io::{AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::{Notify, broadcast, watch};

use std::collections::VecDeque;

use crate::frame::{Frame, FrameReader};
use crate::provider::{CALLBACK_PATH, Provider, SCOPES};
use crate::rails::{BlockShape, Rails, RailsConfig, Verdict, read_state};
use crate::ratelimit::{
    Bearer, ChokePoint, Clock, EndpointState, RetryAfter, SendError, SystemClock, url_path,
};
use crate::ratelimit::{Expired, endpoint_key, split_endpoint_key, within_on};
use acquisition_protocol::artifact::Artifact;
use acquisition_protocol::job::{
    Children, FailureKind, JobId, JobInfo, JobState, JobTimes, MAX_429_RETRIES, MOCK_ONLY_KINDS,
    Outcome, Priority, client_kinds, target_of,
};
use acquisition_protocol::protocol::{
    Bootstrap, BootstrapReply, EXIT_BOUND, ErrorKind, ErrorRecord, LIST_LIMIT_MAX, ListCounts,
    ListState, MAX_FRAME_BYTES, Quote, QuoteJob, QuoteScope, Request, Response, SessionStatus,
};
use acquisition_protocol::provider::ggg_mode;
use acquisition_protocol::realm::{Family, Realm};

use crate::{auth, mockggg};

mod entry;
use entry::{Ended, Entry, JobResult};
mod dispatch;
mod endpoint;
mod held;
mod kinds;
mod life;
mod login;
mod queue;
mod quote;
mod refresh;
mod routes;
mod server;
mod start;
#[cfg(test)]
mod tests;

pub use start::{DIAGNOSTIC_CAP_BYTES, rotate_if_over, run};

use dispatch::RUNNING_JOB;
use endpoint::{Accept, BoundSocket, Listener, Stream};
use kinds::{ApiError, admit_work_count, validate_apply};
use queue::{
    APPLY_MAX_ACTIONS, DAEMON_SUBMITTER, Evicted, admit_client, admit_client_submitter,
    admit_realm, admit_segments, bounded_message, check_sleep, describe, describe_str,
    judge_listed, known_kind,
};
use refresh::AccessTokenResult;
use routes::why_no_url;
use start::idle_shutdown_from_env;

/// C3: the idle exit, an hour, so an
/// agent's session and a person's sitting meet the daemon they started a
/// while ago. A live job holds the daemon however long it waits, and so
/// does a lane's wait still running (C219, `Daemon::judge`).
const IDLE_SHUTDOWN: Duration = Duration::from_secs(3600);

/// C157: how soon the idle verdict is judged again while a clause other
/// than time holds the daemon (a connection, a live job, a pending login,
/// a landing, the limiter live), none of which wakes the lifecycle when it
/// lets go. When only time holds it, the verdict is judged at the knob's
/// own deadline.
const IDLE_REJUDGE: Duration = Duration::from_secs(5);

/// C157: the longest the idle deadline is armed for. The knob's parser
/// takes any whole number of seconds, which no instant can carry; a
/// remainder past this re-judges at it.
const IDLE_CAP: Duration = Duration::from_secs(24 * 60 * 60);

/// The pause between two of the drain's looks at what is still in flight.
const DRAIN_POLL: Duration = Duration::from_millis(10);

/// C133: how long past the bound the exit may take to leave (the
/// checkpoints, the socket) before the bound's own thread ends the
/// process at once. Under the five seconds a client's stop waits past the
/// bound.
const LEAVE_GRACE: Duration = Duration::from_secs(3);

/// C133: what ends the process at once, with no lock and no checkpoint:
/// a line for the log and the exit code. `run` installs one that writes
/// through a clone of the log's file, removes the socket and exits; a
/// harness daemon has none, or a test's recorder.
pub(super) type EndAtOnce = Arc<dyn Fn(&str, i32) + Send + Sync>;

/// C133: the exit's own state, outside every lock, so a cause that
/// begins the exit (a stop, the idle verdict, a signal) arms its bound
/// before it can wait on one. The drain's deadline is an instant on the
/// daemon's `Clock`, set from the `now` the arming cause read, so the
/// lifecycle's driver reads one clock (C158: a test's parking clock parks
/// it; the system clock runs it as tokio's). The bound is hard on a plain
/// OS thread of its own, on the OS's time: a worker blocked on a lock
/// can block every tokio worker, and then no timer on the runtime runs.
/// C157: the causes' events reach the lifecycle's driver through the
/// exit's own channel, made with it, so an event a cause hands before the
/// driver starts waits for it; a send takes no lock. The receiver is
/// taken once, by the driver at its start.
struct Exit {
    begun: AtomicBool,
    deadline: OnceLock<Instant>,
    bound: Duration,
    grace: Duration,
    end: OnceLock<EndAtOnce>,
    ingress: tokio::sync::mpsc::UnboundedSender<life::Event>,
    driver: Mutex<Option<tokio::sync::mpsc::UnboundedReceiver<life::Event>>>,
}

impl Exit {
    fn with_bound(bound: Duration) -> Exit {
        let (ingress, driver) = tokio::sync::mpsc::unbounded_channel();
        Exit {
            begun: AtomicBool::new(false),
            deadline: OnceLock::new(),
            bound,
            grace: LEAVE_GRACE,
            end: OnceLock::new(),
            ingress,
            driver: Mutex::new(Some(driver)),
        }
    }

    /// C157: hand the lifecycle's driver a cause's event, taking no lock.
    fn hand(&self, event: life::Event) {
        // The receiver lives as long as the exit, so the send fails only
        // once the driver has left, when no event matters.
        let _ = self.ingress.send(event);
    }

    /// C157: the causes' events, for the one driver; `None` once taken.
    fn take_ingress(&self) -> Option<tokio::sync::mpsc::UnboundedReceiver<life::Event>> {
        self.driver.lock().unwrap().take()
    }

    fn begun(&self) -> bool {
        self.begun.load(Ordering::SeqCst)
    }

    /// Begin the exit, once, taking no lock; `false` if it had begun
    /// already. Arms the drain's deadline, `now` (the daemon's clock, as
    /// the cause read it) plus the bound, and, when an end is installed,
    /// the thread that ends the process at once if the exit has not left
    /// by the bound and its grace, whatever holds a lock or a worker.
    fn arm(&self, why: &str, now: Instant) -> bool {
        if self.begun.swap(true, Ordering::SeqCst) {
            return false;
        }
        let _ = self.deadline.set(now + self.bound);
        if let Some(end) = self.end.get() {
            let end = end.clone();
            let at = std::time::Instant::now() + self.bound + self.grace;
            let line = format!(
                "the exit ({why}) had not left {}s past its {}s bound: exiting at once, with no checkpoint",
                self.grace.as_secs_f64(),
                self.bound.as_secs_f64()
            );
            let _ = std::thread::Builder::new()
                .name("acqd-exit-bound".into())
                .spawn(move || {
                    std::thread::sleep(at.saturating_duration_since(std::time::Instant::now()));
                    end(&line, 1);
                });
        }
        true
    }

    /// End the process at once: the installed end, or a bare exit. A
    /// second signal is its one caller, so it is Unix's alone.
    #[cfg(unix)]
    fn end_at_once(&self, why: &str, code: i32) -> ! {
        if let Some(end) = self.end.get() {
            end(why, code);
        }
        std::process::exit(code)
    }
}

impl Default for Exit {
    fn default() -> Exit {
        Exit::with_bound(EXIT_BOUND)
    }
}
const ERROR_HISTORY: usize = 50;

/// The login's own profile job: interactive, and nothing else on the
/// account can run before the login completes anyway.
const LOGIN_PRIORITY: Priority = u8::MAX - 1;

/// How long a login waits for its profile job before failing whole. Room
/// for a full token-endpoint hold; a rails-halted daemon fails the login
/// rather than pinning the flow forever.
const LOGIN_PROFILE_TIMEOUT: Duration = Duration::from_secs(120);

/// How long a login waits for the browser's redirect before failing. A
/// user reading the authorize page takes a minute; five is room for a
/// password reset on the way. Widened by `ACQ_LOGIN_WITHIN`
/// ([`Daemon::login_within`]); the expiry fails the flow in words that
/// say to run the login again (C137, pinned by forcing it).
const LOGIN_WITHIN: Duration = Duration::from_secs(300);

/// A job's state from the word `daemon.db` records it by.
fn job_state(word: &str) -> Option<JobState> {
    Some(match word {
        "waiting" => JobState::Waiting,
        "running" => JobState::Running,
        "done" => JobState::Done,
        "failed" => JobState::Failed,
        "cancelled" => JobState::Cancelled,
        _ => return None,
    })
}

/// C6: a job the table answers for, as memory held it — finished, so
/// with no ETA.
fn listed_info(row: ListedJob) -> Option<JobInfo> {
    Some(JobInfo {
        id: row.id,
        kind: row.kind,
        state: job_state(&row.state)?,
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
    })
}

/// A request the daemon will not perform, classified where it is made
/// (C47; the wire shape is C85's `Response::Error`): the [`ErrorKind`] a
/// frontend branches on and the message a person reads, which stays
/// useful on its own. The message says what the request lacks in the
/// request's own words and names no frontend's flag or command, a
/// person's own act apart (`acq auth`): each frontend adds its way on by
/// the kind, as it does for its own refusal of that kind (C143).
/// A `Refusal` cannot be made without its kind, so nothing reaches the
/// wire unclassified; `git grep 'ErrorKind::<Kind>'` lists a kind's
/// sites. Its words are a surface a person reads, held by one golden at
/// the frontend that shows them (C153).
///
/// Not a kind of its own: a rails halt never refuses a submit — a halted
/// send waits, and `quote` names the halt in its body. The one request it
/// reaches the wire through is `auth_check`, whose forced refresh the
/// choke point refuses under the halt: that is `upstream`, the provider
/// not answered, with the session still standing. To a job, the same
/// refusal carries `halted`: the job is turned away, not failed (C25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub kind: ErrorKind,
    pub message: String,
    /// C25: the refresh was refused by a halt, or answered by the block
    /// that sets one; GGG saw nothing. Never on the wire (the kind is
    /// `upstream`); a job that meets it returns to waiting and spends no
    /// retry.
    pub halted: bool,
    /// C25: the refresh was called off before it was sent, for the job
    /// that owned its flight was cancelled. Never on the wire: a caller
    /// still wanting the refresh asks again (`valid_access_token`), and a
    /// cancelled job that meets it concludes cancelled.
    pub cancelled: bool,
    /// C165: the failure kind a job this refusal fails takes, read from
    /// the refusal's own typed cause where one makes it (a token
    /// refresh's answer, `TokenError::failure`); `None` leaves the kind
    /// to the refusal's `kind`. Never on the wire.
    pub failure: Option<FailureKind>,
    /// C121 with C148: the selector no live session matched, its account
    /// index judgement still owed (`Daemon::judged`). Never on the wire.
    pub unmatched: Option<String>,
}

impl Refusal {
    fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Refusal {
            kind,
            message: message.into(),
            halted: false,
            cancelled: false,
            failure: None,
            unmatched: None,
        }
    }

    fn no_job(id: JobId) -> Self {
        Refusal::new(ErrorKind::UnknownJob, format!("no job {id}"))
    }

    /// C47: a row the table holds whose state word this daemon does
    /// not know. The job exists, so never `unknown_job`; the queue's read
    /// of it failed, so `queue_failed`, as an unreadable table is.
    fn unknown_state(id: JobId, word: &str) -> Self {
        Refusal::new(
            ErrorKind::QueueFailed,
            format!(
                "job {id} is on disk, but its stored state {word:?} is not one this daemon knows, so it cannot be read here; the build that wrote it can read it"
            ),
        )
    }

    /// C47: an open row the table holds whose kind is no row of the kind
    /// table (`queue::KINDS`), as an earlier build's may be: the restore
    /// left it on disk and holds no entry for it. The job exists, so never
    /// `unknown_job`; the queue's read of it failed, so `queue_failed`, as
    /// a state word this daemon does not know is.
    fn unknown_kind(id: JobId, kind: &str) -> Self {
        Refusal::new(
            ErrorKind::QueueFailed,
            format!(
                "job {id} is on disk, but its stored kind {} is not one this daemon knows, so it cannot be read here; the build that wrote it can read it",
                describe_str(kind)
            ),
        )
    }

    /// C47: a terminal row whose stored outcome no longer reads as
    /// this build's. `Status` answers the row; `result` says it ended.
    fn unreadable_outcome(id: JobId) -> Self {
        Refusal::new(
            ErrorKind::QueueFailed,
            format!(
                "job {id} ended, but its stored outcome cannot be read by this daemon; the build that wrote it can read it"
            ),
        )
    }

    /// C47: a job memory knows has ended whose row gives no outcome: no
    /// row, or one with no outcome in it. The job exists, so never
    /// `unknown_job`; the queue's read of it failed, so `queue_failed`.
    fn no_stored_outcome(id: JobId) -> Self {
        Refusal::new(
            ErrorKind::QueueFailed,
            format!(
                "job {id} ended, but the persisted queue holds no outcome for it, so its result cannot be read; submit the job again if its result is still wanted"
            ),
        )
    }

    fn queue_failed(cause: &str) -> Self {
        Refusal::new(
            ErrorKind::QueueFailed,
            format!(
                "the persisted queue failed ({cause}); the daemon refuses new jobs — restart it once daemon.db is writable"
            ),
        )
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl PartialEq<&str> for Refusal {
    fn eq(&self, other: &&str) -> bool {
        self.message == *other
    }
}

impl From<Refusal> for Response {
    fn from(r: Refusal) -> Response {
        Response::Error {
            kind: r.kind,
            message: r.message,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct AuthGenerations {
    session: u64,
    access_token: u64,
    refresh_token: u64,
}

struct RefreshFlight {
    id: u64,
    generations: AuthGenerations,
    result: watch::Sender<Option<AccessTokenResult>>,
}

/// A login whose token exchange succeeded but whose profile fetch has not
/// landed the uuid yet (C50). Held *outside* the
/// session map: the previously live session for the same account keeps
/// serving its jobs untouched. C144 — the staged access token serves the
/// login's own profile job alone, the one `profile_job` names
/// (`staged_profile_token`): a client's profile job for the same account
/// in the window runs on the account's session, or fails `not_logged_in`
/// when there is none. A login whose profile fetch fails drops this
/// slot: it fails whole.
struct Staging {
    /// The flow that staged this; stale flows can neither complete nor
    /// abort it.
    flow: u64,
    /// The login's own profile job, marked where it is inserted
    /// (`submit_marked`), so no worker sees it unmarked. `None` only in
    /// the instant between the stage and that submit. The exit's drain
    /// counts the login while this job is terminal and the slot is not
    /// yet cleared (C133: a pending login has the bound to land).
    profile_job: Option<JobId>,
    username: String,
    access_token: auth::Secret,
    access_expires_at: SystemTime,
    refresh_token: auth::Secret,
}

struct AuthSession {
    access_token: Option<auth::Secret>,
    /// Wall-clock, not `Instant`: on macOS a monotonic clock does not advance
    /// while the machine sleeps, so an `Instant` deadline would wake believing
    /// an expired token still has hours left and send 401s until it caught up.
    access_expires_at: Option<SystemTime>,
    refresh_token: Option<auth::Secret>,
    /// The account's name as GGG last reported it: a login's, a restored
    /// entry's, or a refresh's answer, which changes this and the index
    /// alone when it differs (C210: nothing the daemon remembers is filed
    /// under it).
    username: Option<String>,
    /// The account's id (C50, the stable account key): the uuid the
    /// login's profile fetch delivered, or the one a restored session's
    /// index entry carries; the session's key, the `account` of its jobs
    /// and what its routes, its closures and its dead-grant mark are
    /// filed under (C210, C211). Every session has one
    /// ([`AuthSession::of`]): a login registers no session before its
    /// profile delivers it, and an index entry that has none restores
    /// none.
    uuid: String,
    /// "ok" or an error description shown in `auth status`.
    keyring: String,
    generations: AuthGenerations,
    refresh_flight: Option<RefreshFlight>,
    next_refresh_flight: u64,
}

/// Every live session, by its account's id (C210, an account is its id
/// on the socket). One daemon, many sessions (C31): the daemon holds no
/// default (C51) — a caller names the account by its id, or there is
/// exactly one.
#[derive(Default)]
struct Sessions {
    by_id: HashMap<String, AuthSession>,
    /// A login flow waiting on the browser (its flow generation).
    pending: Option<u64>,
    /// Login code exchanges on the wire or landing: a spawned task's,
    /// neither a job nor a refresh, counted here so the exit's drain
    /// sees them (C133).
    exchanges: usize,
    next_flow: u64,
    /// A login past token exchange, waiting on its profile job's uuid.
    staging: Option<Staging>,
    /// C148: the flow whose login is being recorded, from the staging
    /// slot taken to the session registered or the flow failed. A second
    /// login is refused while it is set, and the exit's drain waits for it.
    landing: Option<u64>,
    /// How the most recent login flow ended: the username it registered, or
    /// the error it failed with. Cleared when a new flow starts; this is
    /// what `acq auth` reports, so a failed login is never mistaken for a
    /// different account's live session.
    flow_result: Option<Result<String, String>>,
    /// The id of the account of the most recent login — reported, never
    /// used to pick.
    last_login: Option<String>,
    /// Keyring health from restore, shown when there is no session to ask.
    keyring: String,
    /// C201: the facts file each account this daemon met has, by its id
    /// (C211, what a daemon remembers is filed under the id), bound at
    /// the restore, a login's profile landing and a session's
    /// registration, never unbound; what a landing writes to and a stash
    /// job is judged against (`with_store`, `admit_listed`), so a job in
    /// flight across a rename lands in the account's one file.
    facts: FactsBinding,
}

/// The id names no live session: `not_logged_in`, remedy `acq auth`.
fn no_session(id: &str) -> Refusal {
    Refusal::new(
        ErrorKind::NotLoggedIn,
        format!(
            "no session for account {} — run `acq auth`",
            describe_str(id)
        ),
    )
}

impl Sessions {
    /// Invariant: a session's map key is its account's id, its `uuid`.
    /// Every insert goes through `replace`, and nothing moves a
    /// session: a refresh that reports a new username changes the
    /// session's `username` alone (C210), so lookups can trust the key.
    fn find(&self, id: &str) -> Option<&AuthSession> {
        self.by_id.get(id)
    }

    fn find_mut(&mut self, id: &str) -> Option<&mut AuthSession> {
        self.by_id.get_mut(id)
    }

    /// Drop the live session of the account `id`, and the most recent
    /// login's with it when it is that session's.
    fn drop_session(&mut self, id: &str) {
        self.by_id.remove(id);
        if self.last_login.as_deref() == Some(id) {
            self.last_login = None;
        }
    }

    /// C87 — an access token the provider rejected with a 401 is dead: the
    /// session that holds it forgets it, so its next token lookup refreshes
    /// before any send. Keyed by the token, not the account: the only
    /// session touched is the one still holding *this* token, so a 401
    /// that lands after a refresh already replaced it changes nothing
    /// (`None`), and no code outside the session layer names an account
    /// (C49). The refresh token and the generations are untouched — a
    /// refresh already in flight installs over the cleared slot as it
    /// would have. Returns the key of the session whose token was cleared.
    fn reject_access_token(&mut self, token: &auth::Secret) -> Option<String> {
        let (id, session) = self
            .by_id
            .iter_mut()
            .find(|(_, session)| session.access_token.as_ref() == Some(token))?;
        session.access_token = None;
        session.access_expires_at = None;
        Some(id.clone())
    }

    /// The session an operation is for: the account's whose id is named,
    /// or the sole one. No id with several live is refused — the daemon
    /// does not guess whose stash to spend sends on.
    fn get(&self, account: Option<&str>) -> Result<&AuthSession, Refusal> {
        match account {
            Some(id) => self.find(id).ok_or_else(|| no_session(id)),
            None => match self.by_id.len() {
                0 => Err(Refusal::new(
                    ErrorKind::NotLoggedIn,
                    "not logged in — run `acq auth`",
                )),
                1 => Ok(self.by_id.values().next().expect("one")),
                _ => Err(Refusal::new(
                    ErrorKind::AmbiguousAccount,
                    format!(
                        "several accounts are logged in ({}), and the request names no account",
                        self.usernames().join(", ")
                    ),
                )),
            },
        }
    }

    fn get_mut(&mut self, account: Option<&str>) -> Result<&mut AuthSession, Refusal> {
        match account {
            Some(id) => match self.by_id.contains_key(id) {
                true => Ok(self.by_id.get_mut(id).expect("just found")),
                false => Err(no_session(id)),
            },
            None => {
                self.get(None)?;
                Ok(self.by_id.values_mut().next().expect("one"))
            }
        }
    }

    /// The live sessions' usernames, sorted: how a refusal and the log
    /// name the accounts logged in.
    fn usernames(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .by_id
            .values()
            .map(|session| session.username.clone().unwrap_or_default())
            .collect();
        v.sort();
        v
    }

    /// Insert or replace an account's session, under its id. Replacing
    /// advances the old session's generations so an in-flight refresh for
    /// it lands stale. C201: an id nothing bound to a facts file yet takes
    /// what the session's username gives.
    fn replace(&mut self, mut session: AuthSession) -> &mut AuthSession {
        let key = session.key();
        if let Some(old) = self.by_id.remove(&key) {
            session.generations = AuthGenerations {
                session: old.generations.session.wrapping_add(1),
                access_token: old.generations.access_token.wrapping_add(1),
                refresh_token: old.generations.refresh_token.wrapping_add(1),
            };
            session.next_refresh_flight = old.next_refresh_flight;
        }
        if let Some(username) = &session.username {
            self.facts.bind_unbound(&session.uuid, username);
        }
        self.last_login = Some(key.clone());
        self.by_id.entry(key).or_insert(session)
    }

    #[cfg(test)]
    fn with(session: AuthSession) -> Sessions {
        let mut s = Sessions {
            keyring: "ok".into(),
            ..Sessions::default()
        };
        s.replace(session);
        s
    }

    /// Test helper: the sole session.
    #[cfg(test)]
    fn one(&self) -> &AuthSession {
        assert_eq!(self.by_id.len(), 1, "exactly one session expected");
        self.by_id.values().next().expect("one")
    }

    #[cfg(test)]
    fn one_mut(&mut self) -> &mut AuthSession {
        assert_eq!(self.by_id.len(), 1, "exactly one session expected");
        self.by_id.values_mut().next().expect("one")
    }

    /// Test helper: the sole session, a harness daemon's default one,
    /// made the account `id` known as `username`, under its id as a
    /// login would have registered it.
    #[cfg(test)]
    fn identify(&mut self, id: &str, username: &str) {
        assert_eq!(self.by_id.len(), 1, "exactly one session expected");
        let (_, mut session) = self.by_id.drain().next().expect("one");
        session.uuid = id.to_string();
        session.username = Some(username.to_string());
        self.facts.bind_unbound(id, username);
        self.last_login = Some(id.to_string());
        self.by_id.insert(id.to_string(), session);
    }
}

impl AuthSession {
    /// A session of the account `id` that holds nothing yet: no token,
    /// no name, no keyring word. The one way a session is made, so none
    /// exists without its account's id (C210, an account is its id on
    /// the socket); a caller fills in what it holds.
    fn of(id: &str) -> AuthSession {
        AuthSession {
            access_token: None,
            access_expires_at: None,
            refresh_token: None,
            username: None,
            uuid: id.to_string(),
            keyring: String::new(),
            generations: AuthGenerations::default(),
            refresh_flight: None,
            next_refresh_flight: 0,
        }
    }

    /// The session's key in [`Sessions`]: its account's id.
    fn key(&self) -> String {
        self.uuid.clone()
    }

    /// C135: the keyring entry for the tokens this session holds, the
    /// access token beside the refresh token, naming its account's id
    /// (C224); `None` with no refresh token.
    fn keyring_entry(&self) -> Option<auth::KeyringEntry> {
        let refresh_token = self.refresh_token.clone()?;
        let access = self.access_token.clone().zip(self.access_expires_at);
        Some(auth::KeyringEntry::new(&self.uuid, refresh_token, access))
    }

    fn advance_access_token(&mut self) {
        self.generations.access_token = self.generations.access_token.wrapping_add(1);
    }

    fn advance_refresh_token(&mut self) {
        self.generations.refresh_token = self.generations.refresh_token.wrapping_add(1);
    }
}

struct Shared {
    /// C6: the live trees, and a concluded tree's
    /// jobs until its root concludes. A concluded tree whose every row is
    /// persisted leaves ([`Daemon::evict_tree`]); the table answers for
    /// it.
    jobs: HashMap<JobId, Entry>,
    next_id: JobId,
    /// The first id this daemon issues, `next_id` as the restore left it:
    /// the job list reads this daemon's finished rows from here on (C6).
    first_id: JobId,
    /// The ids the restore brought back, by id: the job list reads their
    /// finished rows by id once they have left memory (C6). Bounded by
    /// the earlier lifetime's open work; never the rows between.
    restored: Vec<JobId>,
    /// C166: the jobs of the list that have left memory, by their
    /// finished state. Eviction is the one way a job leaves memory, and
    /// only a concluded tree whose rows are persisted leaves
    /// ([`Daemon::evict_tree`]), so memory and these count every job the
    /// list pages through, under one lock, never by reading the table's
    /// rows.
    evicted: Evicted,
    auth: Sessions,
    /// C148: landings spawned and not yet returned, each a keyring or
    /// account-index write the exit's drain waits for
    /// ([`Daemon::spawn_landing`]).
    landings: usize,
    /// Recent errors for the dashboard, newest last (bounded ring). Every
    /// entry is also in the log; this is the structured, queryable subset.
    errors: VecDeque<(Instant, String)>,
    /// Jobs with an active dispatcher task → their scheduling key.
    ///
    /// This is ordering ownership, not HTTP capacity: the choke point's
    /// step owns the send bound (C222). One active task per key keeps same-policy priority
    /// and FIFO stable without letting auth or pacing waits block other keys.
    active_jobs: HashMap<JobId, String>,
}

impl Shared {
    /// `root` and every job under it in memory, `root` first, each parent
    /// before its children: one parent-to-children map built per call and
    /// walked from the root, so a tree costs one pass over the jobs in
    /// memory however deep or wide it is. A job whose parent has left
    /// memory is under no root here (`evict_tree`, `cancel`).
    fn tree(&self, root: JobId) -> Vec<JobId> {
        let mut children: HashMap<JobId, Vec<JobId>> = HashMap::new();
        for e in self.jobs.values() {
            if let Some(parent) = e.info().parent {
                children.entry(parent).or_default().push(e.info().id);
            }
        }
        let mut tree = vec![root];
        let mut i = 0;
        while i < tree.len() {
            if let Some(under) = children.remove(&tree[i]) {
                tree.extend(under);
            }
            i += 1;
        }
        tree
    }

    /// Waiting jobs in dispatch order: highest priority first, then FIFO.
    fn queue_order(&self) -> Vec<JobId> {
        let mut waiting: Vec<&Entry> = self
            .jobs
            .values()
            .filter(|e| e.info().state == JobState::Waiting)
            .collect();
        waiting.sort_by_key(|e| (std::cmp::Reverse(e.info().priority), e.info().id));
        waiting.iter().map(|e| e.info().id).collect()
    }

    /// Snapshot with eta filled in for waiting jobs. The daemon can predict
    /// because it sees the whole queue and the limiter.
    fn snapshot(&self, daemon: &Daemon, id: JobId) -> Option<JobInfo> {
        let entry = self.jobs.get(&id)?;
        let mut info = entry.info().clone();
        info.eta_seconds = if info.state == JobState::Waiting {
            self.waiting_etas(daemon, Some(id)).get(&id).copied()
        } else {
            None
        };
        Some(info)
    }

    /// Every job, by id, each with its eta. The queue is ordered and each
    /// route simulated once per call, never once per job: a per-job
    /// snapshot walked the whole queue for every waiting job, all under
    /// `shared`, and 3,408 jobs held the dispatcher for a second.
    fn list(&self, daemon: &Daemon) -> Vec<JobInfo> {
        let etas = self.waiting_etas(daemon, None);
        let mut jobs: Vec<JobInfo> = self
            .jobs
            .values()
            .map(|e| {
                let mut info = e.info().clone();
                info.eta_seconds = if info.state == JobState::Waiting {
                    etas.get(&info.id).copied()
                } else {
                    None
                };
                info
            })
            .collect();
        jobs.sort_by_key(|info| info.id);
        jobs
    }

    /// The eta, in seconds, of each waiting job (only `only`'s, when
    /// given). Only same-route jobs ahead of a job compete for its
    /// policy, so its estimate is its route's forward simulation at the
    /// count of those; a job whose kind sends nothing waits for nothing.
    /// Under a halt no send goes in this lifetime (C25), so a job the
    /// dispatcher holds under one (a routed job, or one that sends
    /// unrouted) has no estimate, as under a closure whose trial is out:
    /// it is left out of the map, and the counts name no start.
    fn waiting_etas(&self, daemon: &Daemon, only: Option<JobId>) -> HashMap<JobId, u64> {
        let mut etas = HashMap::new();
        let halted = daemon.rails().halted().is_some();
        // Per route: how many of its jobs the walk has passed, and the
        // waiting jobs it must estimate, with their counts ahead.
        let mut routes: HashMap<String, (usize, Vec<(JobId, usize)>)> = HashMap::new();
        for id in self.queue_order() {
            let e = &self.jobs[&id];
            let wanted = only.is_none_or(|o| o == id);
            match daemon.keyed_route_for(
                &e.info().kind,
                &e.info().params,
                e.info().account.as_deref(),
            ) {
                Some((route, _)) if !halted => {
                    let (passed, wanted_here) = routes.entry(route).or_default();
                    if wanted {
                        wanted_here.push((id, *passed));
                    }
                    *passed += 1;
                }
                route
                    if wanted && !(halted && Daemon::may_send(route.is_some(), &e.info().kind)) =>
                {
                    etas.insert(id, 0);
                }
                _ => {}
            }
            if only == Some(id) {
                break;
            }
        }
        for (route, (_, wanted)) in routes {
            let Some(&(_, deepest)) = wanted.last() else {
                continue;
            };
            // A route whose closure's trial is out gives its jobs no
            // estimate (C216): they are left out of the map.
            let Some(by_position) = daemon.choke.etas_for(&route, deepest + 1) else {
                continue;
            };
            for (id, ahead) in wanted {
                etas.insert(id, by_position[ahead].as_secs());
            }
        }
        etas
    }
}

/// C148, C157: the daemon's connections as one atomic word, so admitting
/// a connection and committing the idle exit contend on it and on
/// nothing else: the open count (the low 32 bits), the admissions'
/// generation (the next 31 bits, wrapping within them, moved by every
/// admission), and the idle exit's claim (the top bit). A verdict reads
/// the word once ([`Connections::word`]); the idle commit claims exactly
/// that word ([`Connections::claim`]), so a connection admitted since,
/// even one that has closed again, fails the claim, and a connection
/// admitted after it finds the claim and is refused as stopping
/// ([`Daemon::refuse_while_stopping`]). The claim is cleared by nothing:
/// once claimed, the exit begins. Lock-free throughout: `hello` waits on
/// no lock.
#[derive(Default)]
struct Connections(AtomicU64);

impl Connections {
    const OPEN: u64 = (1 << 32) - 1;
    const GENERATION: u64 = ((1 << 31) - 1) << 32;
    const CLAIM: u64 = 1 << 63;

    /// A connection admitted: counted, its generation moved. Admitted
    /// after a claim, it is counted all the same; its requests are
    /// refused as stopping.
    fn admit(&self) {
        let _ = self
            .0
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |word| {
                let generation = ((word & Self::GENERATION) + (1 << 32)) & Self::GENERATION;
                Some(((word & !Self::GENERATION) + 1) | generation)
            });
    }

    /// A connection closed.
    fn close(&self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }

    /// How many connections are open.
    fn open(&self) -> usize {
        usize::try_from(self.0.load(Ordering::SeqCst) & Self::OPEN).unwrap_or(usize::MAX)
    }

    /// The word as it stands, for a verdict to judge and a claim to name.
    fn word(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }

    /// The open count in a word a verdict read.
    fn open_in(word: u64) -> u64 {
        word & Self::OPEN
    }

    /// C157: claim the word for the idle exit, only if it is still
    /// `judged`, unclaimed and with nothing open; `false` when a
    /// connection has been admitted since.
    fn claim(&self, judged: u64) -> bool {
        Self::open_in(judged) == 0
            && judged & Self::CLAIM == 0
            && self
                .0
                .compare_exchange(
                    judged,
                    judged | Self::CLAIM,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                )
                .is_ok()
    }

    /// Whether the idle exit has claimed the word.
    fn claimed(&self) -> bool {
        self.0.load(Ordering::SeqCst) & Self::CLAIM != 0
    }

    /// A test's count of open connections, standing in for admissions.
    #[cfg(test)]
    fn store(&self, open: u64, ordering: Ordering) {
        let word = self.0.load(ordering);
        self.0
            .store((word & !Self::OPEN) | (open & Self::OPEN), ordering);
    }
}

/// The lock order. A thread that holds one of these takes only those
/// after it: `credentials` → `store` → `shared` → `jobs_db` →
/// `queue_failure` → `log`. `credentials` is taken only on a blocking
/// thread, and nothing holding `shared` takes it (C148).
/// Under `shared`, the choke point's `limiter` (and under it, in a send's
/// step, the rails' `state` and the ladder's `state`), the ladder's
/// `state`, the choke point's `sends` and the rails' `state` are leaves:
/// none takes a daemon lock, and none of the last four takes the
/// `limiter`. `log` is innermost. No
/// std guard is held across an `.await` (clippy's `await_holding_lock`,
/// denied by the gate). A guard in a `match` scrutinee lives through
/// every arm, so a result that is reported is bound to a local first
/// (`leave`).
pub struct Daemon {
    /// C148 — the keyring and account-index I/O of a landing (a
    /// refresh's, a login's, a logout's or forget's, the start's restore,
    /// a rejected token's clear (C135), the profile job's uuid write)
    /// runs under this lock alone, on a blocking thread, so the landings
    /// stay ordered with each other (C144) while no request, bearer read,
    /// status document or `hello` waits on the I/O. Every landing counts
    /// in `landings`, which the idle verdict and the exit's drain read.
    /// Taken through [`Daemon::hold_credentials`] alone, whose value every
    /// index write and every keyring persist requires (`held.rs`).
    credentials: Mutex<()>,
    shared: Mutex<Shared>,
    /// C148: open connections, outside every lock, so `hello` takes none;
    /// C157: the word the idle exit's commit claims ([`Connections`]).
    connections: Connections,
    /// C148: the last activity, in nanoseconds after `started` on the
    /// daemon's clock, outside every lock as `connections` is.
    last_activity: AtomicU64,
    /// C158: the blocking tasks [`Daemon::blocking`] has spawned whose
    /// completion a runtime task has not yet observed (the count holds
    /// past the closure's return, through tokio's wake of the task that
    /// awaits it), outside every lock. Nothing in the daemon reads it;
    /// a door scenario's park hook does.
    blocking_in_flight: AtomicUsize,
    /// C158: notified after every publication that changes what
    /// `AuthStatus` answers (the login flow's start and end, a login's
    /// session, a logout, the restore, a refresh's install and landing, a
    /// rename, a bearer's rejection and its failed save), outside the
    /// `shared` hold that published it. One permit is kept for a waiter
    /// not yet waiting, which a broadcast would drop. Nothing in the
    /// daemon reads it; a door scenario's `await_auth` does, a hint
    /// whose truth is the `AuthStatus` it then reads.
    auth_changed: Notify,
    /// On `Daemon`, not `Shared`, so `log`'s uptime prefix needs no lock:
    /// `persist` logs failures while holding `shared`.
    started: Instant,
    events: broadcast::Sender<JobInfo>,
    work: Notify,
    log: Mutex<std::fs::File>,
    /// The single rate-limit choke point (`AGENTS.md` invariant 1). It owns the
    /// HTTP client, so all outbound requests — OAuth included — consult the
    /// header-driven limiter and feed their responses back to it.
    choke: ChokePoint,
    /// Real GGG by default; the in-process mock when the daemon was
    /// started under `ACQ_PROVIDER=mock` (C88).
    provider: Provider,
    /// The executable this daemon runs from, identified and hashed once
    /// at startup (C84, `artifact.rs`); what `hello` reports. `None` in
    /// the in-process harness, which runs from no executable of its own.
    artifact: Option<Artifact>,
    credential_store: Arc<dyn CredentialStore>,
    /// The world this daemon serves (C83): its canonical root, as `hello`
    /// names it. `None` in the in-process harness, which serves no world.
    world: Option<String>,
    /// The log file this daemon opened, as `daemon_status` reports it —
    /// the path as opened, exactly (a log root that is not valid UTF-8 is
    /// refused at start), never recomputed by a client from its own
    /// environment. `None` in the in-process harness.
    log_path: Option<String>,
    /// The socket this daemon bound (C83: derived from its world into the
    /// runtime directory), removed when it exits — only while the path
    /// still names the file this daemon bound: a successor on the same
    /// world may have replaced it while this daemon was on its way out,
    /// and its rendezvous must not be unlinked from under it. `None` in the
    /// in-process harness, which binds nothing.
    socket_path: Option<BoundSocket>,
    /// The provider's store directory (`acquisition-store`): one file per
    /// account plus the account index. `None` in tests: nothing recorded.
    store_dir: Option<PathBuf>,
    /// The open store, by its file: opened on first record and reopened
    /// when a job's account names another file (C201: the binding, not
    /// the username, says which). The daemon only ever writes it.
    store: Mutex<Option<(PathBuf, FactsWriter)>>,
    /// C133: the exit, begun at most once. Outside every lock.
    exit: Exit,
    /// C148 — whether the start's restore has landed: `false` from the
    /// start until the restore's landing has published its sessions
    /// ([`Daemon::begin_restore`]). A request that needs a session waits
    /// for it ([`Daemon::restore_landed`]); the dispatcher picks nothing
    /// before it. Outside every lock, as `hello`'s state is. A harness
    /// daemon starts landed, having nothing to restore.
    restore: watch::Sender<bool>,
    /// The persisted queue (`daemon.db`), mirrored from memory at every
    /// state change and read at start. Always present: `run` refuses to
    /// start without it, and test daemons get a throwaway in-memory one —
    /// so every test exercises the mirror.
    jobs_db: Mutex<JobDb>,
    /// Set (sticky) by the first failed queue write. A daemon whose
    /// mirror diverges from memory must not take or dispatch new work:
    /// finished jobs would replay and ids could repeat after a restart.
    /// Running jobs finish (their sends are committed); everything else
    /// refuses until a restart finds a working `daemon.db`.
    queue_failure: Mutex<Option<String>>,
    /// The browser wait of a login: [`LOGIN_WITHIN`], or `ACQ_LOGIN_WITHIN`
    /// read at the start (`start::login_within_from_env`); a test sets it
    /// to zero to force the expiry (C137).
    login_within: Duration,
    /// A test's pause where a refresh's landing releases `credentials`,
    /// run once (C144: the landings are ordered by that lock, C148).
    #[cfg(test)]
    refresh_landed_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// A test's view into the lifecycle's driver (C157), set before the
    /// driver is spawned.
    #[cfg(test)]
    life_probe: OnceLock<server::LifeProbe>,
    /// A test's hold in [`Daemon::blocking`]'s observing task, taken by
    /// the next completion: `observed` fires once the blocking task's
    /// completion has been seen on the runtime, and the count is lowered
    /// only when `go` fires (C158).
    #[cfg(test)]
    blocking_probe: Mutex<
        Option<(
            tokio::sync::oneshot::Sender<()>,
            tokio::sync::oneshot::Receiver<()>,
        )>,
    >,
    /// C166: the rows list pages have made, each clone from memory and
    /// each whole row read from the table, kept or not
    /// (`Daemon::page_row`, `Daemon::page_rows`), so a test sees that no
    /// row past a page is made.
    #[cfg(test)]
    list_rows_built: AtomicUsize,
}

/// The one constructor of a [`Daemon`] (t5's "construct with a base URL, a
/// clock and a credential store"): `run` and the test harnesses build
/// through it, so the struct's literal exists here alone. What every
/// daemon shares (the locks, the counters, the channels) is made here;
/// what a caller varies is an option, its default the in-process
/// harness's: the rails off on the given clock, a ladder that keeps its
/// closures in memory (C216), an in-memory queue, no
/// session, the restore landed, no world, the login's browser wait of
/// [`LOGIN_WITHIN`]; the exit is C133's, its bound and grace the
/// constants' unless a test passes its own ([`Builder::exit`]). The choke point
/// is built from the clock, the rails, the ladder and the provider's base, and
/// learns what the real one knows about routes. The exit's at-once end
/// holds the daemon itself, so `run` installs it on the built daemon.
#[must_use = "a builder does nothing until it is built"]
struct Builder {
    provider: Provider,
    clock: Arc<dyn Clock>,
    credential_store: Arc<dyn CredentialStore>,
    log: std::fs::File,
    rails: Option<Arc<Rails>>,
    ladder: Option<Arc<crate::ladder::Ladder>>,
    jobs_db: Option<JobDb>,
    sessions: Sessions,
    restore_landed: bool,
    login_within: Duration,
    artifact: Option<Artifact>,
    world: Option<String>,
    log_path: Option<String>,
    socket_path: Option<BoundSocket>,
    store_dir: Option<PathBuf>,
    events_capacity: usize,
    exit: Exit,
    /// C161: the transport the choke point carries its sends through, for
    /// a test: an in-process fixture's. A shipped daemon's is the
    /// production one alone.
    #[cfg(test)]
    transport: Option<Box<dyn crate::ratelimit::Transport>>,
}

impl Daemon {
    /// A [`Builder`] over what every daemon is built from: its provider,
    /// its clock, its credential store and its log's file.
    fn builder(
        provider: Provider,
        clock: Arc<dyn Clock>,
        credential_store: Arc<dyn CredentialStore>,
        log: std::fs::File,
    ) -> Builder {
        Builder {
            provider,
            clock,
            credential_store,
            log,
            rails: None,
            ladder: None,
            jobs_db: None,
            sessions: Sessions::default(),
            restore_landed: true,
            login_within: LOGIN_WITHIN,
            artifact: None,
            world: None,
            log_path: None,
            socket_path: None,
            store_dir: None,
            events_capacity: 256,
            exit: Exit::default(),
            #[cfg(test)]
            transport: None,
        }
    }
}

impl Builder {
    /// The rails the choke point consults (C25); off by default.
    fn rails(mut self, rails: Arc<Rails>) -> Builder {
        self.rails = Some(rails);
        self
    }

    /// The closures (C216, C217): `run` opens them over
    /// the world's file; in memory by default.
    fn ladder(mut self, ladder: Arc<crate::ladder::Ladder>) -> Builder {
        self.ladder = Some(ladder);
        self
    }

    /// The persisted queue (C6); in memory by default.
    fn jobs_db(mut self, jobs_db: JobDb) -> Builder {
        self.jobs_db = Some(jobs_db);
        self
    }

    /// The sessions the daemon starts with; none by default.
    #[cfg_attr(not(test), allow(dead_code))] // `run` restores its own
    fn sessions(mut self, sessions: Sessions) -> Builder {
        self.sessions = sessions;
        self
    }

    /// C148: whether the start's restore has landed; `run` starts it
    /// unlanded and begins the restore.
    fn restore_landed(mut self, landed: bool) -> Builder {
        self.restore_landed = landed;
        self
    }

    /// The login's browser wait (C137, `ACQ_LOGIN_WITHIN`).
    fn login_within(mut self, within: Duration) -> Builder {
        self.login_within = within;
        self
    }

    /// What `hello` reports of the executable (C84).
    fn artifact(mut self, artifact: Artifact) -> Builder {
        self.artifact = Some(artifact);
        self
    }

    /// The world served (C83), its socket and its store directory.
    fn world(mut self, world: String, socket_path: BoundSocket, store_dir: PathBuf) -> Builder {
        self.world = Some(world);
        self.socket_path = Some(socket_path);
        self.store_dir = Some(store_dir);
        self
    }

    /// The store directory alone, without a world: what the profile's
    /// facts and the account index are written under. `world` sets it
    /// with the rest; nothing else differs.
    #[cfg_attr(not(test), allow(dead_code))] // `run` serves a world
    fn store_dir(mut self, store_dir: PathBuf) -> Builder {
        self.store_dir = Some(store_dir);
        self
    }

    /// The log's path, as `daemon_status` reports it.
    fn log_path(mut self, log_path: Option<String>) -> Builder {
        self.log_path = log_path;
        self
    }

    /// How many events a subscriber may fall behind (C85).
    #[cfg_attr(not(test), allow(dead_code))] // `run` keeps the default
    fn events_capacity(mut self, capacity: usize) -> Builder {
        self.events_capacity = capacity;
        self
    }

    /// C133: the exit, its bound and grace; the constants' by default.
    /// A test that varies the bound passes [`Exit::with_bound`] here,
    /// before any cause can arm it.
    #[cfg_attr(not(test), allow(dead_code))] // `run` keeps the default
    fn exit(mut self, exit: Exit) -> Builder {
        self.exit = exit;
        self
    }

    /// C161: the choke point's transport, for a test (the door's
    /// fixtures and the component constructors'); the production one by
    /// default.
    #[cfg(test)]
    fn transport(mut self, transport: Box<dyn crate::ratelimit::Transport>) -> Builder {
        self.transport = Some(transport);
        self
    }

    /// The daemon.
    fn build(self) -> Arc<Daemon> {
        let rails = self.rails.unwrap_or_else(|| {
            Arc::new(Rails::with_config_and_clock(
                RailsConfig::default(),
                self.clock.clone(),
            ))
        });
        let ladder = self
            .ladder
            .unwrap_or_else(|| crate::ladder::Ladder::open(None, self.clock.clone()));
        // The one production choke point, and with it the one production
        // transport (`tools/arch-check.sh`, check 15); a test's transport
        // takes the production one's place.
        let choke = ChokePoint::with_clock_and_rails(self.clock, rails, ladder, &self.provider);
        #[cfg(test)]
        let choke = match self.transport {
            Some(transport) => choke.carried_by(transport),
            None => choke,
        };
        Daemon::declare_route_knowledge(&choke);
        let jobs_db = match self.jobs_db {
            Some(db) => db,
            None => JobDb::open_memory().expect("an in-memory queue opens"),
        };
        Arc::new(Daemon {
            credentials: Mutex::new(()),
            shared: Mutex::new(Shared {
                jobs: HashMap::new(),
                next_id: 1,
                first_id: 1,
                restored: Vec::new(),
                evicted: Evicted::default(),
                auth: self.sessions,
                landings: 0,
                errors: VecDeque::new(),
                active_jobs: HashMap::new(),
            }),
            connections: Connections::default(),
            last_activity: AtomicU64::new(0),
            blocking_in_flight: AtomicUsize::new(0),
            auth_changed: Notify::new(),
            started: choke.now(),
            events: broadcast::channel(self.events_capacity).0,
            work: Notify::new(),
            log: Mutex::new(self.log),
            choke,
            provider: self.provider,
            artifact: self.artifact,
            credential_store: self.credential_store,
            world: self.world,
            log_path: self.log_path,
            socket_path: self.socket_path,
            store_dir: self.store_dir,
            store: Mutex::new(None),
            jobs_db: Mutex::new(jobs_db),
            queue_failure: Mutex::new(None),
            exit: self.exit,
            restore: watch::channel(self.restore_landed).0,
            login_within: self.login_within,
            #[cfg(test)]
            refresh_landed_hook: Mutex::new(None),
            #[cfg(test)]
            life_probe: OnceLock::new(),
            #[cfg(test)]
            blocking_probe: Mutex::new(None),
            #[cfg(test)]
            list_rows_built: AtomicUsize::new(0),
        })
    }
}

/// Where a refresh token is kept (invariant 5): the OS keyring in a
/// running daemon. `Any` lets the in-process harness name the test store
/// its daemons default to.
/// C144: every call's result reaches its caller and the words the user
/// reads; restore reads through `load`, so a test can stage a store that
/// fails at any of the three.
/// C135: what is saved and loaded is the entry's secret
/// ([`auth::KeyringEntry`]), a string the store never parses.
/// C224: every call names the account by its id, the key its entry is
/// filed under.
trait CredentialStore: Send + Sync + std::any::Any {
    fn save(&self, service: &str, secret: &auth::Secret, id: &str) -> Result<(), String>;
    /// The stored secret; `Ok(None)` when the store works and holds no
    /// entry under the id.
    fn load(&self, service: &str, id: &str) -> Result<Option<auth::Secret>, String>;
    fn clear(&self, service: &str, id: &str) -> Result<(), auth::NotCleared>;
}

struct OsCredentialStore;

impl CredentialStore for OsCredentialStore {
    fn save(&self, service: &str, secret: &auth::Secret, id: &str) -> Result<(), String> {
        auth::keyring_save(service, secret, id)
    }

    fn load(&self, service: &str, id: &str) -> Result<Option<auth::Secret>, String> {
        auth::keyring_load(service, id)
    }

    fn clear(&self, service: &str, id: &str) -> Result<(), auth::NotCleared> {
        auth::keyring_clear(service, id)
    }
}

/// The one function that writes a line to the daemon's log, with
/// its uptime stamp when the daemon has one (a line before it is built, a
/// startup refusal, has none). Every writer calls it: [`Daemon::log`]
/// and so every `note_error`, the exit that ends at once and the panic
/// hook through their clones of the file, and the startup lines.
///
/// The guarantee is that no token reaches the log, and it has two halves.
/// What the daemon holds: every token is an [`auth::Secret`], whose text
/// no code outside `auth.rs` reads and whose formatting is a placeholder.
/// What it receives: a line's words are values the daemon chose or parsed
/// into its own types, never upstream text judged safe by its shape (a
/// token can be a lowercase word, a string of digits, or sit in a
/// header).
/// - A rate line (`ratelimit::rate_words`) is the windows the limiter
///   parsed, each rule by its label (`ratelimit::rule_label`: `Ip`,
///   `Account`, `Client`, else "a rule outside GGG's"), and a
///   `Retry-After` as its seconds or named as malformed, negative or over
///   the cap. A policy is never named; a line names the route the daemon
///   keys it on. The parser's own words name rules the same way.
/// - An OAuth `error` is one of RFC 6749's codes
///   (`auth::oauth_error_words`), else "an error code outside OAuth's".
/// - A token endpoint's refusal body is its OAuth code or "an unreadable
///   body", and a grant that does not parse "a malformed body"; an API
///   failure's body is GGG's numeric error code or its size, and a 2xx
///   that is not JSON serde's category and position.
///
/// What is kept raw, as GGG's contract evidence: each send's rate
/// snapshot and a non-2xx's response-header snapshot in the journal
/// (`rails::SendReport`), and an API 2xx's body with
/// its rate snapshot in the job's payload. A token endpoint's body is
/// kept nowhere. Kept in the words: the account names and uuids (the
/// diagnosis redacts them), a job's kind and params (client text, which
/// C7 keeps free of secrets), the OS keyring's and the transport's own
/// error words, and C130's redirect target with its query redacted (a
/// ruling's words). A type guards what is held; text received goes
/// around it, so this rule is the second half until #132 types it too.
/// A write that fails is dropped: the log is a
/// diagnostic, and the caller may be the thread that ends the process.
fn write_log_line(log: &std::fs::File, uptime: Option<u64>, line: &str) {
    let mut log = log;
    let _ = match uptime {
        Some(uptime) => writeln!(log, "[{uptime:>5}s] {line}"),
        None => writeln!(log, "{line}"),
    };
}

impl Daemon {
    /// Seconds since the Unix epoch on the daemon's clock, for persisted
    /// rows — the same wall face the journal stamps, so a scenario's rows
    /// and its journal agree.
    fn unix_now(&self) -> i64 {
        self.choke
            .wall()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    /// Seconds this daemon has run, on its clock.
    fn uptime_seconds(&self) -> u64 {
        self.choke
            .now()
            .saturating_duration_since(self.started)
            .as_secs()
    }

    /// C148: run a landing (a refresh's, a login's, a logout's or
    /// forget's, a rejected token's clear, the profile job's uuid write;
    /// the start's restore through [`Self::start_landing`]) on a blocking
    /// thread, counted in `landings` from before it is spawned until it
    /// returns, its `credentials` released by then, so the idle verdict
    /// and the exit's drain wait for every keyring and index write in
    /// flight whichever path made it.
    /// A landing spawned from a job's task runs under that job's mark
    /// ([`RUNNING_JOB`]), so a panic in it names the job (C134).
    async fn spawn_landing<T: Send + 'static>(
        self: &Arc<Self>,
        landing: impl FnOnce(&Daemon) -> T + Send + 'static,
    ) -> Result<T, tokio::task::JoinError> {
        self.start_landing(landing).await
    }

    /// [`Self::spawn_landing`]'s first half, which returns at once: the
    /// landing is counted in `landings` before this returns, so a caller
    /// that does not await it (the start's restore) is still seen by the
    /// idle verdict and the exit's drain from that moment.
    fn start_landing<T: Send + 'static>(
        self: &Arc<Self>,
        landing: impl FnOnce(&Daemon) -> T + Send + 'static,
    ) -> tokio::task::JoinHandle<T> {
        /// Lowers the count when the landing returns.
        struct Counted(Arc<Daemon>);
        impl Drop for Counted {
            fn drop(&mut self) {
                self.0.shared.lock().unwrap().landings -= 1;
            }
        }
        self.shared.lock().unwrap().landings += 1;
        let counted = Counted(self.clone());
        let job = RUNNING_JOB.try_with(|id| *id).ok();
        self.blocking(move || match job {
            Some(id) => RUNNING_JOB.sync_scope(id, || landing(&counted.0)),
            None => landing(&counted.0),
        })
    }

    /// C158 — the daemon's one `spawn_blocking`: `f` on a blocking
    /// thread, counted in `blocking_in_flight` from before the spawn until
    /// a runtime task has observed its completion. The count is lowered
    /// by a task of its own on the runtime, which awaits the blocking
    /// task's raw handle and lowers it after that await returns: lowered
    /// on the blocking thread as the closure returned, it would read zero
    /// before tokio woke the awaiter, and a park in that handoff would
    /// move time ahead of the continuation. That task runs whether the
    /// caller awaits the handle returned or drops it (the start's restore
    /// drops it); the handle returned is that task's, carrying `f`'s
    /// value or its panic, and no caller aborts it. A door scenario's park
    /// hook moves virtual time only while this count and the transports'
    /// holds are zero, since a runtime parked beside a blocking
    /// thread is not idle: time moved under a landing or the idle
    /// verdict would change what it reads. `tools/arch-check.sh` (check
    /// 10) refuses any other `spawn_blocking` in the daemon's sources, so
    /// a new blocking task cannot silently break the door's determinism.
    /// C148's `landings` stays its own count, what the idle verdict and
    /// the drain read; this one only the hook reads.
    fn blocking<T: Send + 'static>(
        self: &Arc<Self>,
        f: impl FnOnce() -> T + Send + 'static,
    ) -> tokio::task::JoinHandle<T> {
        /// Lowers the count when the runtime task that observed the
        /// completion drops it (or the runtime drops that task).
        struct Counted(Arc<Daemon>);
        impl Drop for Counted {
            fn drop(&mut self) {
                self.0.blocking_in_flight.fetch_sub(1, Ordering::SeqCst);
            }
        }
        self.blocking_in_flight.fetch_add(1, Ordering::SeqCst);
        let counted = Counted(self.clone());
        let raw = tokio::task::spawn_blocking(f);
        tokio::spawn(async move {
            let done = raw.await;
            // A test's hold after the completion is observed and before the
            // count drops, run once.
            #[cfg(test)]
            {
                let probe = counted.0.blocking_probe.lock().unwrap().take();
                if let Some((observed, go)) = probe {
                    let _ = observed.send(());
                    let _ = go.await;
                }
            }
            drop(counted);
            match done {
                Ok(value) => value,
                Err(e) if e.is_panic() => std::panic::resume_unwind(e.into_panic()),
                Err(e) => panic!("a blocking task did not run to its end: {e}"),
            }
        })
    }

    /// C160: `future` raced against `bound` on the daemon's clock, as
    /// tokio's `timeout` races it on tokio's wheel ([`within_on`]).
    async fn within<T>(
        &self,
        bound: Duration,
        future: impl std::future::Future<Output = T>,
    ) -> Result<T, Expired> {
        within_on(&*self.choke.clock(), bound, future).await
    }

    /// C148: whether the start's restore has landed.
    fn restore_landed(&self) -> bool {
        *self.restore.borrow()
    }

    /// C148: wait until the start's restore has landed; at once when it
    /// has. A request that needs a session awaits this before it reads
    /// one: it waits, never refused, since a client submits the moment
    /// `hello` answers and reads the answer under no deadline, so the
    /// wait is the keychain prompt's own length.
    async fn await_restore(&self) {
        let mut landed = self.restore.subscribe();
        // The sender lives as long as the daemon, so the wait ends only
        // when the restore lands.
        let _ = landed.wait_for(|landed| *landed).await;
    }

    /// C148: mark activity at `now` on the daemon's clock, taking no lock.
    /// A stamp never moves back: an older `now` that lands late is kept
    /// out by the maximum.
    fn mark_activity(&self, now: Instant) {
        let nanos = now.saturating_duration_since(self.started).as_nanos();
        self.last_activity
            .fetch_max(u64::try_from(nanos).unwrap_or(u64::MAX), Ordering::SeqCst);
    }

    /// The last activity [`Self::mark_activity`] stamped.
    fn last_activity(&self) -> Instant {
        self.started + Duration::from_nanos(self.last_activity.load(Ordering::SeqCst))
    }

    /// Takes only `log`, the innermost lock: the uptime stamp reads the
    /// clock, not `shared`, so it may be called under any other lock.
    fn log(&self, msg: &str) {
        let uptime = self.uptime_seconds();
        let f = self.log.lock().unwrap();
        write_log_line(&f, Some(uptime), msg);
    }

    fn emit(&self, info: JobInfo) {
        self.log(&format!("job {} -> {}", info.id, info.state));
        let _ = self.events.send(info);
    }

    /// Log an error and keep it in the dashboard's recent-errors ring.
    fn note_error(&self, msg: &str) {
        {
            let mut s = self.shared.lock().unwrap();
            self.keep_error(&mut s, msg);
        }
        self.log(msg);
    }

    /// [`Self::note_error`]'s ring, for a caller already under `shared`,
    /// which logs the error itself.
    fn keep_error(&self, s: &mut Shared, msg: &str) {
        if s.errors.len() >= ERROR_HISTORY {
            s.errors.pop_front();
        }
        s.errors.push_back((self.choke.now(), msg.to_string()));
    }

    fn rails(&self) -> &Arc<Rails> {
        self.choke.rails()
    }

    /// Log a rails halt once, the first time any send path notices it,
    /// every write of the rails state that failed, and the ladder's news.
    pub(super) fn announce_halt(&self) {
        for error in self.rails().take_unwritten() {
            self.note_error(&format!("RAILS STATE NOT WRITTEN: {error}"));
        }
        // C216: each closure made, closed again or ended, and each read
        // or write of its file that failed, with its scope and its time,
        // said where a halt is said.
        for news in self.choke.ladder().take_news() {
            self.note_error(&news);
        }
        if let Some(cause) = self.rails().take_unannounced_halt() {
            self.note_error(&format!(
                "LIVE-TEST RAILS HALTED: {cause} — sends refused for the rest of this daemon's lifetime"
            ));
        }
    }

    /// C210 — the account a job runs as, from the `account` a request
    /// names: the id of a live session, compared whole, or, absent, the
    /// sole session's; anything else is refused at submit, before a job
    /// exists. No name is matched: a string that is no live session's id
    /// is judged against the account index ([`Self::judged`]).
    fn resolve_account(
        &self,
        kind: &str,
        requested: Option<&str>,
    ) -> Result<Option<String>, Refusal> {
        let s = self.shared.lock().unwrap();
        match requested {
            Some(id) => match s.auth.find(id) {
                Some(_) => Ok(Some(id.to_string())),
                None => Err(Self::unmatched(id, Self::not_live(&s.auth, id))),
            },
            // A job that will need a token must not exist without an
            // account: it would slip past the token-time check. With
            // several sessions live, nothing is guessed.
            None if !self.kind_needs_account(kind) => Ok(None),
            None => s.auth.get(None).map(|session| Some(session.uuid.clone())),
        }
    }

    /// The `account` a session verb names (`auth check`, a quote), as
    /// the live session's id; `None` stays `None` (the sole session, or
    /// a refusal downstream when several are live).
    fn live_account(&self, account: Option<&str>) -> Result<Option<String>, Refusal> {
        let Some(id) = account else { return Ok(None) };
        let s = self.shared.lock().unwrap();
        match s.auth.find(id) {
            Some(_) => Ok(Some(id.to_string())),
            None => Err(Self::unmatched(id, Self::not_live(&s.auth, id))),
        }
    }

    /// The id of the session an `auth check` verifies: the one its
    /// request named, else the sole session's, as a request naming no
    /// account means it.
    fn checked_account(&self, account: Option<String>) -> Result<String, Refusal> {
        match account {
            Some(id) => Ok(id),
            None => {
                let s = self.shared.lock().unwrap();
                s.auth.get(None).map(|session| session.uuid.clone())
            }
        }
    }

    /// The refusal of an id no live session has: `not_logged_in`, saying
    /// the id and the live accounts by name (a frontend whose index names
    /// an account this daemon has no session for).
    fn not_live(sessions: &Sessions, id: &str) -> Refusal {
        match sessions.by_id.is_empty() {
            true => Refusal::new(
                ErrorKind::NotLoggedIn,
                format!(
                    "account {}: not logged in — run `acq auth`",
                    describe_str(id)
                ),
            ),
            false => Refusal::new(
                ErrorKind::NotLoggedIn,
                format!(
                    "account {} is not logged in (live: {}); log in as it first",
                    describe_str(id),
                    sessions.usernames().join(", ")
                ),
            ),
        }
    }

    /// C121, the daemon alike: the refusal of an `account` no live
    /// session has, the site's own `not_logged_in`, marked with the
    /// string so the request's path judges it against the account
    /// index ([`Self::judged`]). No I/O here: the lookups run on a
    /// request's task, under `shared`'s brief holds.
    fn unmatched(account: &str, held: Refusal) -> Refusal {
        Refusal {
            unmatched: Some(account.to_string()),
            ..held
        }
    }

    /// C121 with C148: a refusal of an
    /// `account` no live session has, judged against the account index
    /// where C148 reads credentials — a counted landing on a blocking
    /// thread, under `credentials` ([`Self::index_judged`]) — never by a
    /// file read on the request's task. Any other refusal as it is.
    pub(super) async fn judged(self: &Arc<Self>, refusal: Refusal) -> Refusal {
        if refusal.unmatched.is_none() {
            return refusal;
        }
        let owed = refusal.clone();
        self.spawn_landing(move |daemon| daemon.index_judged(owed))
            .await
            .unwrap_or(refusal)
    }

    /// [`Self::judged`]'s landing, under `credentials`, which orders it
    /// with the logins and forgets that write the index: the sessions
    /// looked at again first (a login that landed since makes the id a
    /// live one's, and the refusal stands as made, to be asked again);
    /// then a string that is no id the index holds, an account's name
    /// among them (C210: the daemon matches no name), is
    /// `unknown_account`, no login to make; otherwise the refusal as
    /// made, `not_logged_in`: the index holds the id with no session
    /// live, holds no account at all, cannot be read, or this daemon
    /// keeps none.
    fn index_judged(&self, held: Refusal) -> Refusal {
        let Some(account) = held.unmatched.clone() else {
            return held;
        };
        let _credentials = self.hold_credentials();
        let live = self.shared.lock().unwrap().auth.find(&account).is_some();
        let never_held = !live
            && self.store_dir.as_deref().is_some_and(|dir| {
                Index::load(dir).is_ok_and(|index| {
                    !index.entries().is_empty() && index.by_id(&account).is_none()
                })
            });
        match never_held {
            true => Self::no_such_id(&account),
            false => held,
        }
    }

    /// `unknown_account`, of a string that is no known account's id: an
    /// account is named by its id on the socket, and a name, which a
    /// person types at a frontend's door, is matched by no daemon (C210).
    fn no_such_id(account: &str) -> Refusal {
        Refusal::new(
            ErrorKind::UnknownAccount,
            format!(
                "no account has the id {}: a request names an account by its id, never by its name",
                describe_str(account)
            ),
        )
    }

    /// Every kind that sends with a token. `sleep` never sends; the mock's
    /// `fetch` is open.
    fn kind_needs_account(&self, kind: &str) -> bool {
        match kind {
            "sleep" => false,
            "fetch" => self.provider.is_real(),
            _ => true,
        }
    }
}
