//! What each job kind does and what it records: a job's send as the
//! dispatcher's pass makes it and its answer as its task lands it, the
//! bearers, and apply's admission.
//!
//! Rulings: `decisions/daemon.md`, `decisions/plans.md`, `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C43** (apply, a pure fan-out parent): the daemon stays plan-blind
//!   (it cannot link the plan crate, and it reads no intent — C34; the
//!   store it links to write facts, keep its queue and read what its door
//!   judges: the account index and C164's stored listing), so what it
//!   admits is vocabulary — only single-request kinds, each of which
//!   submits no children; the vocabulary is `validate_apply`'s.
//!   Admission is at submit, before a job id exists: a malformed tuple
//!   list, an empty one, one longer than `APPLY_MAX_ACTIONS`, or a logical
//!   bound over the caller's `max_requests` refuses the submit whole — the
//!   mid-fan-out terminalization path is never the budget's normal
//!   mechanism. Plan validation, the staleness check, and rendering
//!   actions to tuples are the frontend's (`acq refresh --apply`, through
//!   the planner's validating parse).

use super::*;

/// What a job's answer can fail with; 429 is its own arm so the job can
/// be re-queued rather than failed.
#[derive(Debug)]
pub(super) enum ApiError {
    RateLimited(String),
    /// A failure of the kind it names (C165), read here where the daemon
    /// knows it.
    Other(FailureKind, String),
}

/// C165: the failure kind of a token refusal that fails its job: the
/// kind its typed cause made (`Refusal::failure`: a refresh's answer),
/// else by the refusal's own kind — a session that cannot give a token
/// `not_logged_in`, the provider not answering `upstream`, the daemon's
/// own fault `internal`.
pub(super) fn token_failure(refusal: &Refusal) -> FailureKind {
    if let Some(kind) = refusal.failure {
        return kind;
    }
    match refusal.kind {
        ErrorKind::NotLoggedIn | ErrorKind::UnknownAccount | ErrorKind::AmbiguousAccount => {
            FailureKind::NotLoggedIn
        }
        ErrorKind::Upstream => FailureKind::Upstream,
        _ => FailureKind::Internal,
    }
}

/// C210: what a login's own profile fetch ends with where a newer login
/// took the staging slot before it ran: it names no account, so there is
/// no session it could be sent on.
const SUPERSEDED_LOGIN_WORDS: &str = "this profile fetch was a login's, and a newer login took \
its place before it was sent, so nothing is sent for it";

/// C201: what a login ends with, after the index's fault, where the
/// account index cannot be read as its profile lands. Read at every
/// frontend, so it names no command. It offers no older copy of the
/// index: one made before an account was listed would give that account's
/// file away, the fault the login fails for.
const INDEX_UNREAD_AT_LOGIN_WORDS: &str = "without it a login cannot tell which file holds this \
account's items, so this login was not kept; repair that file, then log in again";

/// C87 — who hears of a 401 on a session's token: the daemon, which
/// clears that token from the session that holds it and no other
/// ([`Daemon::reject_access_token`], its compare the 401 rule: a token
/// a refresh installed meanwhile stands). The token itself is read by
/// the dispatcher's pass as the send starts (C226) and travels with the
/// send.
pub(super) struct SessionBearer {
    daemon: Arc<Daemon>,
    /// Set when `rejected` cleared the session's token, to the session's
    /// key and its generations then: the job's error says so, and the job
    /// lands the clear in the keyring entry (C135,
    /// [`Daemon::land_rejection`]).
    cleared: Mutex<Option<(String, AuthGenerations)>>,
}

impl SessionBearer {
    pub(super) fn new(daemon: Arc<Daemon>) -> Self {
        SessionBearer {
            daemon,
            cleared: Mutex::new(None),
        }
    }

    /// The session's key and its generations when `rejected` cleared its
    /// token.
    fn cleared_at(&self) -> Option<(String, AuthGenerations)> {
        self.cleared.lock().unwrap().clone()
    }
}

impl Bearer for SessionBearer {
    fn rejected(&self, token: &auth::Secret) {
        if let Some(cleared) = self.daemon.reject_access_token(token) {
            *self.cleared.lock().unwrap() = Some(cleared);
        }
    }
}

/// A login's staged access token (C50): held outside the session map, so
/// there is nothing to forget — a 401 fails the login whole.
struct StagedBearer;

impl Bearer for StagedBearer {
    fn rejected(&self, _token: &auth::Secret) {}
}

/// C226 — a job's send as the pass made it, for the task that carries it
/// from its handoff to the job's outcome: what was rendered and read
/// under the pass's hold, so the task reads nothing of them again.
pub(super) struct Sending {
    pub(super) kind: String,
    params: Value,
    /// The job's account, an id (C210), or none.
    account: Option<String>,
    url: String,
    /// The username the job runs as: its session's when its token was
    /// read, or the login's whose staged token it carries.
    username: String,
    /// C210: a login's own profile fetch, on its staged token.
    logins_own: bool,
    /// The session's bearer, where the send carries a session's token.
    session: Option<Arc<SessionBearer>>,
}

/// What the pass found of a job's token ([`Daemon::token_in`]).
pub(super) enum Token {
    /// A token that outlives a send's deadline, and its session's
    /// username.
    Held(auth::Secret, String),
    /// None, or one with no more life than a send's deadline: the
    /// account's refresh comes first (C226).
    Due,
    /// No session gives one: the job fails in these words.
    Refused(Refusal),
}

/// What the pass made of a routed job before its step
/// ([`Daemon::prepare_send`]).
pub(super) enum Ready {
    /// Its send, and the bearer its request carries.
    Send(Sending, Option<(Arc<dyn Bearer>, auth::Secret)>),
    /// Its account's refresh comes first.
    Refresh,
    /// It fails unsent.
    Failed(Outcome),
}

/// Why a stash job is not one the stored listing lets through (C164).
enum Unlisted {
    /// The store could not be read, or whether it is there not told.
    Unread(String),
    /// The stored listing, or its parent's stored rows, do not name it.
    Unnamed(String),
}

/// The account index's fault in words, its file first. Bounded: a
/// malformed index's parse error can quote a stored value whole (C127, no
/// refusal quotes a value whole).
pub(super) fn index_fault(e: &anyhow::Error) -> String {
    format!(
        "accounts index: {}",
        bounded_message(&format_args!("{e:#}"), "")
    )
}

impl Daemon {
    /// Apply one change to the account index, reporting failure to the
    /// caller. The one writer of the index: it requires the credentials
    /// lock held (C144, the index written under the one lock; C148, never
    /// under `shared`), as the value only [`Daemon::hold_credentials`]
    /// makes, so a writer outside the lock does not compile (`held.rs`).
    /// It never calls `note_error`. No-op in tests (no store directory).
    pub(super) fn index_apply(
        &self,
        _credentials: &held::CredentialsHeld<'_>,
        f: impl FnOnce(&mut Index) -> anyhow::Result<()>,
    ) -> Result<(), String> {
        let Some(dir) = &self.store_dir else {
            return Ok(());
        };
        Index::load(dir)
            .and_then(|mut index| f(&mut index))
            .map_err(|e| index_fault(&e))
    }

    /// Hand a successful API body to the shared store. The daemon's whole
    /// involvement: endpoint + params + body; what is inside is the store's
    /// business. The result is classified: a body the store refuses as
    /// malformed (`acquisition_store::MalformedBody` — the response itself
    /// is bad, and ingesting it would have poisoned facts) comes back as
    /// the job's `Outcome::Failure`, so the caller returns it instead of
    /// reporting success; the store keeps that body verbatim in its
    /// `refused` table and the failure names the row, so the finding is
    /// readable without a re-fetch. The list-shaped jobs also pre-check
    /// their top-level array (a nicer early failure, and `refresh` needs
    /// the list anyway); entry-level judgment lives in the store alone and
    /// propagates from here.
    ///
    /// C144 — the daemon reports no success it did not earn: a store that
    /// cannot be opened (a schema newer than this daemon's, a file that is
    /// not a store) or written after the send, a job with no account to
    /// file it under, or a kind the store knows no place for
    /// (`Endpoint::from_job` answers `None`: a kind this daemon runs and
    /// the store does not record, which no client kind is today and the
    /// next endpoint would be), fails the job too, in a sentence that
    /// names the store's fault. The send was made, so the failure keeps
    /// what it fetched as its payload (`Outcome::failure_keeping`): the
    /// params and the body, which reach the client that asked.
    pub(super) fn record(
        &self,
        account: Option<&str>,
        kind: &str,
        params: &Value,
        body: &Value,
    ) -> Result<(), Box<Outcome>> {
        let Some(dir) = &self.store_dir else {
            return Ok(());
        };
        let not_recorded = |fault: String| {
            self.note_error(&format!("store: {kind} not recorded: {fault}"));
            Box::new(Outcome::failure_keeping(
                format!("the response was fetched, but the store could not record it: {fault}"),
                json!({ "params": params, "body": body }),
            ))
        };
        // Judged before the account and the open: a kind nothing can be
        // recorded under creates no account file.
        let Some(endpoint) = Endpoint::from_job(kind, params) else {
            return Err(not_recorded(format!(
                "the store knows no place for a {kind} response"
            )));
        };
        // The job's account — its id, fixed at submit — selects the file,
        // through the daemon's facts binding (C201: the account keeps its
        // one file whatever its name becomes), never the session at
        // landing time: a login as B while A's refresh is still landing
        // must not file A's tabs under B.
        let Some(account) = account else {
            return Err(not_recorded(format!(
                "the job has no account to file the {kind} response under"
            )));
        };
        let result = self
            .with_store(dir, account, |store| {
                store.record(&endpoint, params, 200, body, acquisition_store::now())
            })
            .map_err(not_recorded)?;
        match result {
            Ok(ingest) => {
                self.log(&format!(
                    "store: {kind} {} -> response {} | {} items (+{} ~{} >{} -{}){}",
                    target_of(kind, params),
                    ingest.response_id,
                    ingest.items,
                    ingest.added,
                    ingest.changed,
                    ingest.moved,
                    ingest.removed,
                    match ingest.withheld {
                        Some(n) => format!(
                            " | WITHHELD: the location was retired by a listing; {n} item fact(s) kept on the response row, nothing landed"
                        ),
                        None => String::new(),
                    }
                ));
                self.unjudge_after(Some(account), &endpoint);
                Ok(())
            }
            Err(e) => match e.downcast_ref::<acquisition_store::MalformedBody>() {
                // GGG's answer, which the store would not take
                Some(malformed) => Err(Box::new(Outcome::failure(
                    FailureKind::Upstream,
                    malformed.to_string(),
                ))),
                None => Err(not_recorded(format!("recording failed: {e:#}"))),
            },
        }
    }

    /// C201: the facts file a job of `account` lands in, under `dir`:
    /// the one the daemon's binding has for the account's id (`Sessions`;
    /// C211, what a daemon remembers is filed under the id), read under
    /// `shared` and released before any store is touched. A rename at
    /// GGG moves nothing here: the job's account is the id it was
    /// submitted under. `None` for an id this daemon never bound, which
    /// no session's job has.
    fn facts_path(&self, dir: &Path, account: &str) -> Option<PathBuf> {
        self.shared.lock().unwrap().auth.facts.path(dir, account)
    }

    /// `account`'s store under `dir`, opened where the one held is
    /// another file or none, and `f` run on it under the lock; the open's
    /// fault in words, its path named, where it cannot be opened.
    fn with_store<R>(
        &self,
        dir: &Path,
        account: &str,
        f: impl FnOnce(&mut FactsWriter) -> R,
    ) -> Result<R, String> {
        let Some(path) = self.facts_path(dir, account) else {
            return Err(format!(
                "no facts file is bound for the account {}",
                describe_str(account)
            ));
        };
        let mut guard = self.store.lock().unwrap();
        if guard.as_ref().is_none_or(|(held, _)| *held != path) {
            let store = FactsWriter::open(&path)
                .map_err(|e| format!("could not open {}: {e:#}", path.display()))?;
            self.log(&format!("store: {} opened for {account}", path.display()));
            *guard = Some((path, store));
        }
        let Some((_, store)) = guard.as_mut() else {
            unreachable!("the store was opened above")
        };
        Ok(f(store))
    }

    /// C164 — A client's `stash` job, after its account resolves and
    /// before an id exists, judged against the account's stored listing
    /// of its realm and league (`judge_listed`), read through the store's
    /// read API; it reads the store and sends nothing. Admitted where no
    /// store directory is set, the account has no store file yet (none is
    /// created to judge it) or no listing of that realm and league is
    /// stored; refused where the store cannot be read, as the job would
    /// fail at its landing after a send (C144), and where whether the
    /// file is there cannot be told, never taken for absent. Any other kind
    /// passes.
    pub(super) fn admit_listed(
        &self,
        kind: &str,
        params: &Value,
        account: Option<&str>,
    ) -> Result<(), Refusal> {
        self.judge_stored(kind, params, account).map_err(
            |(Unlisted::Unread(words) | Unlisted::Unnamed(words))| {
                Refusal::new(ErrorKind::Refused, words)
            },
        )
    }

    /// C164's judging ([`Self::admit_listed`]), telling a tab the store
    /// does not name from a store that could not be read.
    fn judge_stored(
        &self,
        kind: &str,
        params: &Value,
        account: Option<&str>,
    ) -> Result<(), Unlisted> {
        let (Some(dir), Some(account)) = (&self.store_dir, account) else {
            return Ok(());
        };
        let Some(Endpoint::Stash {
            realm,
            league,
            id,
            sub,
        }) = (kind == "stash")
            .then(|| Endpoint::from_job(kind, params))
            .flatten()
        else {
            return Ok(());
        };
        // the league quoted bounded, as every client value a refusal
        // quotes (C127)
        let quoted = describe_str(&league);
        let unread = |fault: String| {
            Unlisted::Unread(format!(
                "the stash listing stored for {realm} {quoted} could not be read to judge this tab: {fault}"
            ))
        };
        // an id nothing bound has no store file to judge against
        let Some(path) = self.facts_path(dir, account) else {
            return Ok(());
        };
        match path.try_exists() {
            Ok(true) => {}
            Ok(false) => return Ok(()),
            Err(e) => {
                return Err(unread(format!(
                    "whether {} is there cannot be told: {e}",
                    path.display()
                )));
            }
        }
        let listing = self
            .with_store(dir, account, |store| store.stash_listing(&realm, &league))
            .map_err(unread)?
            .map_err(|e| unread(format!("{e:#}")))?;
        let Some(listing) = listing else {
            return Ok(());
        };
        judge_listed(
            &listing,
            &realm,
            &league,
            &id,
            sub.as_deref(),
            acquisition_store::now(),
        )
        .map_err(Unlisted::Unnamed)
    }

    /// C227 — what a landing does to the judgments made before it:
    /// `landed`, a listing or a tab's fetch, has just been recorded for
    /// `account`, and each of the account's waiting stash jobs of its
    /// realm and league is unjudged again, so the pass asks the store
    /// about it before its send ([`Self::judge_listed_job`]). Either
    /// landing can change the answer for any of them: a listing retires
    /// the tabs it dropped, and a tab's fetch the substashes it no longer
    /// carries, which the stored rows name as tabs too. No store is read
    /// here. A job whose request has started goes to its answer, and is
    /// unjudged if that answer puts it back to waiting
    /// ([`Entry::requeue_429`]).
    fn unjudge_after(&self, account: Option<&str>, landed: &Endpoint) {
        let (realm, league) = match landed {
            Endpoint::Stashes { realm, league } => (realm, league),
            Endpoint::Stash {
                realm,
                league,
                sub: None,
                ..
            } => (realm, league),
            _ => return,
        };
        let touched = |info: &JobInfo| {
            info.state == JobState::Waiting
                && info.account.as_deref() == account
                && matches!(
                    Endpoint::from_job(&info.kind, &info.params),
                    Some(Endpoint::Stash { realm: r, league: l, .. })
                        if r == *realm && l == *league
                )
        };
        let mut s = self.shared.lock().unwrap();
        for entry in s.jobs.values_mut().filter(|entry| touched(entry.info())) {
            entry.unjudge();
        }
        drop(s);
        self.work.notify_one();
    }

    /// C227 — the one judging: a waiting stash job the pass found
    /// unjudged, asked of the store as it is now with no lock held, and
    /// ended skipped (C231, a moot job ends skipped) where the store does
    /// not name it and its row is waiting still: unsent, or, where a 429
    /// put it back, not sent again, its reason saying which. The only
    /// producer of the state. The pass takes no stash job for its send
    /// that is unjudged, and one is unjudged when it is made (a submit,
    /// a restored row), when a landing could have changed its answer
    /// ([`Self::unjudge_after`]) and when a 429 puts it back to waiting.
    /// It is marked judged before the store is read, so a landing
    /// recorded during the read unjudges it again, and the skip is made
    /// only where it is judged still: one a landing unjudged is left
    /// waiting for the pass to judge again on the store as the landing
    /// left it. A store that cannot be read ends nothing.
    pub(super) fn judge_listed_job(&self, id: JobId) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            s.jobs.get_mut(&id).map(|entry| {
                entry.judged();
                entry.info().clone()
            })
        };
        let Some(job) = job else { return };
        let Err(Unlisted::Unnamed(words)) =
            self.judge_stored(&job.kind, &job.params, job.account.as_deref())
        else {
            return;
        };
        // a 429 put it back: its request went, and is not sent again
        let reason = match job.retries {
            0 => format!("not sent: {words}"),
            _ => format!("not sent again after a 429: {words}"),
        };
        let ended = {
            let mut s = self.shared.lock().unwrap();
            // a landing since the read unjudged it: the read is stale
            let waits =
                |entry: &Entry| entry.info().state == JobState::Waiting && !entry.unjudged();
            let skipped = Outcome::Skipped {
                reason: reason.clone(),
            };
            s.jobs
                .get(&id)
                .is_some_and(waits)
                .then(|| self.end(&mut s, id, skipped))
                .flatten()
        };
        if let Some(ended) = ended {
            // no failure, so no recent error: the log says it
            self.log(&format!("job {id} (stash) skipped: {reason}"));
            self.after_end(ended);
        }
    }

    /// C226 — the access token of `account`'s session as a send would
    /// carry it now, read under the caller's hold of `shared`
    /// ([`refresh::live_token`], the one judge of a token's life).
    pub(super) fn token_in(&self, s: &Shared, account: Option<&str>) -> Token {
        let session = match s.auth.get(account) {
            Ok(session) => session,
            Err(refusal) => return Token::Refused(refusal),
        };
        match refresh::live_token(session, self.choke.wall()) {
            Some(token) => Token::Held(token.clone(), session.username.clone().unwrap_or_default()),
            None => Token::Due,
        }
    }

    /// C127, C226 — authenticate a routed job's send, under the pass's
    /// hold of `shared`: its bearer, and the username it runs as. The
    /// mock's `fetch` carries none. The login's own profile job runs on
    /// the staged tokens (C144): the account may have no registered
    /// session yet, or a dead one being replaced — the new tokens are
    /// the ones being proven; where a newer login took the staging slot
    /// it is sent on no session and fails unsent (C210: it names no
    /// account). Any other job, a client's profile in the same window
    /// included, runs on its account's session, whose token is read
    /// here, as its send starts; one that is due is no send's (C226). A
    /// bearer's URL is judged before any token is read (C128).
    pub(super) fn prepare_send(self: &Arc<Self>, s: &Shared, info: &JobInfo, url: &str) -> Ready {
        let (id, kind, params) = (info.id, info.kind.as_str(), &info.params);
        let account = info.account.as_deref();
        let sending = |username: String, logins_own: bool, session| Sending {
            kind: kind.to_string(),
            params: params.clone(),
            account: account.map(str::to_string),
            url: url.to_string(),
            username,
            logins_own,
            session,
        };
        if kind == "fetch" {
            return Ready::Send(sending(String::new(), false, None), None);
        }
        if let Err(reason) = self.choke.bearer_goes_to(url) {
            return Ready::Failed(Outcome::failure(
                FailureKind::Upstream,
                format!("GET {}: {reason}", url_path(url)),
            ));
        }
        let staged = s
            .auth
            .staging
            .as_ref()
            .filter(|staging| kind == "profile" && staging.profile_job == Some(id))
            .map(|staging| (staging.access_token.clone(), staging.username.clone()));
        match staged {
            Some((token, username)) => Ready::Send(
                sending(username, true, None),
                Some((Arc::new(StagedBearer), token)),
            ),
            // C210: a profile fetch that names no account is a login's
            // own (C136, the daemon's own submitter), and runs on that
            // login's staged tokens alone. With none (a newer login took
            // the slot) it is sent on no session.
            None if kind == "profile" && info.submitted_by == DAEMON_SUBMITTER => Ready::Failed(
                Outcome::failure(FailureKind::NotLoggedIn, SUPERSEDED_LOGIN_WORDS),
            ),
            None => match self.token_in(s, account) {
                Token::Refused(refusal) => {
                    Ready::Failed(Outcome::failure(token_failure(&refusal), refusal.message))
                }
                Token::Due => Ready::Refresh,
                Token::Held(token, username) => {
                    let bearer = Arc::new(SessionBearer::new(self.clone()));
                    Ready::Send(
                        sending(username, false, Some(bearer.clone())),
                        Some((bearer, token)),
                    )
                }
            },
        }
    }

    /// A job that sends nothing, run from the pass that began it (C225):
    /// a fan-out parent, the mock's `sleep` and `whoami`, and a row whose
    /// params render no URL, which fails in the door's words (C127)
    /// having spent no refresh. `username` is `whoami`'s, its session's
    /// when the pass read its token.
    pub(super) async fn run_unsent(
        self: &Arc<Self>,
        id: JobId,
        kind: &str,
        params: Value,
        username: Option<String>,
    ) -> Outcome {
        match kind {
            "characters" | "character" | "leagues" | "profile" | "stashes" | "stash" => {
                Outcome::failure(FailureKind::Internal, why_no_url(kind, &params))
            }
            // Never sent to GGG: real mode has no such endpoint, and so
            // no route for it.
            "fetch" => Outcome::failure(
                FailureKind::Internal,
                "fetch is a mock-only kind; real mode has no fake data endpoint",
            ),
            // A plan's action set, executed exactly (C38): a pure
            // fan-out parent. Each admitted tuple becomes one child job; the
            // parent sends nothing itself, so it has no route and no token —
            // children authenticate and pace themselves. Admission validated
            // the vocabulary at submit; it is checked again here because a
            // restored `daemon.db` row was admitted by an earlier lifetime,
            // possibly an earlier build.
            "apply" => {
                if let Err(error) = validate_apply(&params) {
                    return Outcome::failure(FailureKind::Internal, error.to_string());
                }
                let jobs = params
                    .get("jobs")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut submitted = Vec::new();
                for job in &jobs {
                    let kind = job.get("kind").and_then(Value::as_str).unwrap_or_default();
                    let child_params = job.get("params").cloned().unwrap_or_else(|| json!({}));
                    match self.submit_child(id, kind, child_params) {
                        Ok(cid) => submitted.push(cid),
                        Err(e) => {
                            return fan_out_stopped(
                                self.cancelled(id),
                                submitted.len(),
                                &e.message,
                            );
                        }
                    }
                }
                Outcome::Success {
                    payload: json!({
                        "provider": self.provider.name,
                        "requests": submitted.len(),
                        "child_jobs": submitted,
                    }),
                }
            }
            "sleep" => {
                // C160: seconds on the daemon's clock, in 200 ms slices so a
                // cancel is seen within one: real seconds under the system
                // clock (the watch tests want a job that visibly takes
                // time), parked and advanced under the door's
                // clock like any other wait. The door's check of `seconds` (C127), again: a row that
                // never passed the door fails in its words rather than
                // panic in the timer or run a default it would refuse.
                if let Err(words) = check_sleep(&params) {
                    return Outcome::failure(FailureKind::Internal, words);
                }
                let seconds = params.get("seconds").and_then(Value::as_f64).unwrap_or(3.0);
                let deadline = self.choke.now() + Duration::from_secs_f64(seconds);
                while self.choke.now() < deadline {
                    if self.cancelled(id) {
                        return Outcome::Cancelled;
                    }
                    self.choke.sleep(Duration::from_millis(200)).await;
                }
                Outcome::Success {
                    payload: json!({ "slept_seconds": seconds }),
                }
            }
            // The mock-only auth-exercising kind: access-token expiry and
            // silent refresh through the daemon-owned session. Fake data,
            // so in real mode it is not run and costs no token POST (the
            // pass fails it there). The token the pass read proves the
            // session; no part of it is in the payload, which any
            // connected client may read (as C7 keeps params free of
            // secrets). C225: it sends nothing of its own, and is running
            // once its token is held.
            "whoami" => {
                self.choke.sleep(Duration::from_millis(300)).await;
                if self.cancelled(id) {
                    return Outcome::Cancelled;
                }
                Outcome::Success {
                    payload: json!({
                        "note": "fake data — the mock never talks to GGG",
                        "username": username.unwrap_or_default(),
                        "league": "Standard",
                        "characters": [
                            { "name": "StashHoarder", "class": "Scion", "level": 97 },
                            { "name": "MuleQuadTab", "class": "Witch", "level": 12 },
                        ],
                    }),
                }
            }
            // C47, a broken invariant: the door refuses a kind outside the
            // table (C127), and the restore makes no entry of a row of one.
            other => unreachable!("job kind {other:?} is no row of the kind table"),
        }
    }

    /// What a job's 2xx becomes: each sending kind's parse and record,
    /// after its send ([`Self::answered`]). `v` is the body and `rate`
    /// its rate-limit headers.
    pub(super) fn land(&self, id: JobId, sending: &Sending, v: Value, rate: Value) -> Outcome {
        let Sending {
            kind,
            params,
            account,
            username,
            logins_own,
            ..
        } = sending;
        let (kind, account) = (kind.as_str(), account.as_deref());
        match kind {
            // The one real API call: GET {api_base}/character. Same code in
            // both modes; only the provider's base URL differs.
            "characters" => {
                // A 2xx without the `characters` array is a malformed
                // response, not an empty account: the job fails and
                // nothing is recorded (the store would refuse it too —
                // ingesting it as empty would retire every character).
                let Some(characters) = v.get("characters").and_then(Value::as_array) else {
                    return Outcome::failure(
                        FailureKind::Upstream,
                        "characters response without a `characters` array",
                    );
                };
                let characters = json!(characters);
                if let Err(failure) = self.record(account, kind, params, &v) {
                    return *failure;
                }
                Outcome::Success {
                    payload: json!({
                        "provider": self.provider.name,
                        "username": username,
                        "characters": characters,
                        "rate_limit": rate,
                    }),
                }
            }
            "character" | "leagues" | "profile" => {
                // C210, C201: a login's own profile fetch names no
                // account, no id existing before its answer, so its
                // landing records under the uuid the answer carries: the
                // id is bound to the file the account has (a re-login
                // under a new name lands in the file it had), read from
                // the index here, before the record, never under `shared`.
                // Any other job records under its own account.
                let logged_in_as = match (logins_own, v.get("uuid").and_then(Value::as_str)) {
                    (true, Some(uuid)) => {
                        if let Some(dir) = &self.store_dir {
                            // An index that cannot be read cannot say
                            // whose file the username's is, so nothing is
                            // bound or recorded and the login fails here.
                            // The failure keeps the body (C144).
                            let file = match Index::load(dir) {
                                Ok(index) => index.facts_for(uuid, username),
                                Err(e) => {
                                    return Outcome::failure_keeping(
                                        format!(
                                            "{}; {INDEX_UNREAD_AT_LOGIN_WORDS}",
                                            index_fault(&e)
                                        ),
                                        json!({ "params": params, "body": v }),
                                    );
                                }
                            };
                            self.shared.lock().unwrap().auth.facts.bind(uuid, file);
                        }
                        Some(uuid)
                    }
                    // C50: no uuid, no login; there is no account to
                    // record the answer under.
                    (true, None) => {
                        return Outcome::failure(
                            FailureKind::Upstream,
                            "profile response carried no uuid",
                        );
                    }
                    (false, _) => None,
                };
                if let Err(failure) = self.record(logged_in_as.or(account), kind, params, &v) {
                    return *failure;
                }
                Outcome::Success {
                    payload: json!({
                        "provider": self.provider.name,
                        "username": username,
                        "params": params,
                        "body": v,
                        "rate_limit": rate,
                    }),
                }
            }
            // The stash list: one request under stash-list-request-limit, the
            // second real policy.
            "stashes" => {
                let league = params
                    .get("league")
                    .and_then(Value::as_str)
                    .unwrap_or("Standard")
                    .to_string();
                // A 2xx without the `stashes` array is a malformed
                // response, not an empty account: the job fails and
                // nothing is recorded — ingested as empty it would retire
                // every tab and mint a false listing basis.
                let Some(stashes) = v.get("stashes").and_then(Value::as_array) else {
                    return Outcome::failure(
                        FailureKind::Upstream,
                        "stashes response without a `stashes` array",
                    );
                };
                let stashes = json!(stashes);
                if let Err(failure) = self.record(account, kind, params, &v) {
                    return *failure;
                }
                Outcome::Success {
                    payload: json!({
                        "provider": self.provider.name,
                        "username": username,
                        "league": league,
                        "stashes": stashes,
                        "rate_limit": rate,
                    }),
                }
            }
            "stash" => {
                if let Err(failure) = self.record(account, kind, params, &v) {
                    return *failure;
                }
                let stash = v.get("stash").cloned().unwrap_or(v);
                // Map/unique tabs carry their substashes as stubs; following
                // them is opt-in per tab (--deep) because one map tab can
                // hold hundreds. Each substash becomes a child job.
                let deep = params.get("deep").and_then(Value::as_bool).unwrap_or(false);
                let children = stash
                    .get("children")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut submitted = Vec::new();
                if deep {
                    // `route_for` rendered this job's URL from the same realm.
                    let Ok(realm) = Realm::from_params(params) else {
                        let words = why_no_url(kind, params);
                        return Outcome::failure(FailureKind::Internal, words);
                    };
                    let league = params.get("league").cloned().unwrap_or(json!("Standard"));
                    let tab = params.get("id").cloned().unwrap_or(Value::Null);
                    for child in &children {
                        let Some(sub) = child.get("id").and_then(Value::as_str) else {
                            continue;
                        };
                        match self.submit_child(
                            id,
                            "stash",
                            json!({ "realm": realm, "league": league, "id": tab, "sub": sub, "deep": false }),
                        ) {
                            Ok(cid) => submitted.push(cid),
                            Err(e) => {
                                return fan_out_stopped(
                                    self.cancelled(id),
                                    submitted.len(),
                                    &e.message,
                                );
                            }
                        }
                    }
                }
                Outcome::Success {
                    payload: json!({
                        "provider": self.provider.name,
                        "stash": stash,
                        "substashes_listed": children.len(),
                        "substash_jobs": submitted,
                        "rate_limit": rate,
                    }),
                }
            }
            // A real request to the mock's fake data endpoint, so the
            // limiter learns a second policy from real headers.
            "fetch" => Outcome::Success {
                payload: json!({
                    "note": "fake data from the in-process mock",
                    "params": params,
                    "items": v.get("items").cloned().unwrap_or(v),
                    "rate_limit": rate,
                }),
            },
            // C47, a broken invariant: only a routed kind has a send.
            other => unreachable!("job kind {other:?} sends nothing"),
        }
    }

    /// The answer to a job's send, for its job: the rate headers logged,
    /// and a non-2xx turned into a typed error. A 429 is distinguishable
    /// so the job can be re-queued behind its lane's closure (C26); a
    /// Cloudflare-shaped 403/503 is never retried (invariant 3). The
    /// answer is its route's opening HEAD's only where a block or a 401
    /// answered that (C223), and its words name the HEAD. C87: a 401
    /// that cleared the session's token is landed in the keyring entry
    /// here, and the failure says the token is forgotten; the job fails,
    /// and no send is tried again for it (C226).
    pub(super) async fn answered(
        self: &Arc<Self>,
        sending: &Sending,
        sent: Result<CompletedResponse, SendError>,
    ) -> Result<(Value, Value), ApiError> {
        let url = sending.url.as_str();
        let cleared = sending
            .session
            .as_ref()
            .and_then(|bearer| bearer.cleared_at());
        if let Some((key, generations)) = &cleared {
            self.land_rejection(key, *generations).await;
        }
        let response = sent.map_err(|error| {
            ApiError::Other(FailureKind::Upstream, format!("GET {url} failed: {error}"))
        })?;
        let method = response.method;
        let status = response.status;
        let rate = response.rate;
        let retry_after = response.retry_after;
        let path = url_path(url);
        // C220: a 2xx whose rate-limit headers were unusable keeps its
        // body, and the log says so beside the journal's line.
        let unusable = response
            .protocol
            .as_ref()
            .map(|error| format!("; its rate-limit headers were unusable: {error}"))
            .unwrap_or_default();
        self.log(&format!(
            "{method} {path} -> {status} | {}{unusable}",
            crate::ratelimit::rate_words(&rate)
        ));
        let classified = classify_api_body(
            method,
            status,
            &retry_after,
            &path,
            rate,
            response.body,
            response.verdict,
            &response.closed,
        );
        if cleared.is_some() {
            let username = &sending.username;
            return classified.map_err(|error| match error {
                ApiError::Other(kind, evidence) => ApiError::Other(kind, format!(
                    "{evidence} — the access token for {username} was rejected and is forgotten; the next send refreshes it first"
                )),
                other => other,
            });
        }
        classified
    }
}

/// C43 and C166: the work one request carries, an apply's actions or a
/// quote's jobs, is at most `APPLY_MAX_ACTIONS`, judged before any of
/// it, in one sentence: `what` the request (`an apply`), `unit` what it
/// counts and `nothing` what was not done (`submitted`).
pub(super) fn admit_work_count(
    count: usize,
    what: &str,
    unit: &str,
    nothing: &str,
) -> Result<(), Refusal> {
    if count <= APPLY_MAX_ACTIONS {
        return Ok(());
    }
    Err(Refusal::new(
        ErrorKind::Refused,
        format!(
            "{what} of {count} {unit} exceeds the bound of {APPLY_MAX_ACTIONS} {unit} — \
nothing was {nothing}; a sync policy that covers fewer tabs or characters plans fewer actions"
        ),
    ))
}

/// The `apply` admission check (C43 — vocabulary, not meaning; C42 — the
/// logical budget at admission): the vocabulary a plan-blind daemon can
/// enforce. `params.jobs` must be a non-empty array of `(kind, params)`
/// tuples in which every kind is a single-request one that submits no
/// children — `stashes`, `stash` with `deep` absent/false, `characters`,
/// or `character` with a name — so no child can expand the reviewed set;
/// it carries at most `APPLY_MAX_ACTIONS` tuples, judged before any tuple
/// and before `max_requests`, so an oversized plan is told to narrow its
/// selection whatever its budget says; and when the caller declares `max_requests`,
/// the tuple count must not exceed it. Runs at submit, before a job id
/// exists, so a refusal admits nothing (mid-fan-out terminalization is
/// never the budget's mechanism); a misread budget refuses too — a limit
/// half-honored by ignoring it would spend exactly what the caller tried
/// to cap.
pub(super) fn validate_apply(params: &Value) -> Result<(), Refusal> {
    let refused = |message: String| Refusal::new(ErrorKind::Refused, message);
    let Some(jobs) = params.get("jobs").and_then(Value::as_array) else {
        return Err(refused(
            "apply needs a `jobs` array of {kind, params} tuples (a plan's actions)".into(),
        ));
    };
    if jobs.is_empty() {
        return Err(refused(
            "apply with an empty `jobs` array: a plan with no actions has nothing to execute"
                .into(),
        ));
    }
    admit_work_count(jobs.len(), "an apply", "actions", "submitted")?;
    for (i, job) in jobs.iter().enumerate() {
        let kind = job.get("kind").and_then(Value::as_str).unwrap_or("");
        let params = job.get("params").cloned().unwrap_or(Value::Null);
        admit_realm(kind, &params).map_err(|e| refused(format!("action {i}: {e}")))?;
        admit_segments(kind, &params).map_err(|e| refused(format!("action {i}: {e}")))?;
        match kind {
            "stashes" => {}
            "stash" => {
                if params.get("deep").and_then(Value::as_bool).unwrap_or(false) {
                    return Err(refused(format!(
                        "action {i}: a plan's stash fetch never fans out (`deep` must be false)"
                    )));
                }
            }
            // A stash's id and a character's name are required segments,
            // judged by `admit_segments` above (C127).
            "characters" | "character" => {}
            other => {
                return Err(refused(format!(
                    "action {i}: kind {} is not in the plan vocabulary \
                     (stashes, stash, characters, character)",
                    describe_str(other)
                )));
            }
        }
    }
    if let Some(max) = params.get("max_requests") {
        let Some(max) = max.as_u64() else {
            return Err(refused(format!(
                "max_requests must be a non-negative integer, not {}",
                describe(max)
            )));
        };
        if jobs.len() as u64 > max {
            return Err(refused(format!(
                "plan exceeds the budget: {} logical request(s) against max_requests {max} — nothing was submitted",
                jobs.len()
            )));
        }
    }
    Ok(())
}

/// The outcome of a fan-out whose child submission was refused: the
/// parent was cancelled, or the queue failed. Already-submitted children
/// run either way (their sends are theirs); the parent never claims
/// success over a partial set.
fn fan_out_stopped(cancelled: bool, submitted: usize, why: &str) -> Outcome {
    if cancelled {
        Outcome::Cancelled
    } else {
        Outcome::failure(
            FailureKind::Internal,
            format!("fan-out stopped after {submitted} children: {why}"),
        )
    }
}

/// C129: a GET Cloudflare answered in GGG's place, a block, or for an
/// origin it could not reach, its 5xx. The status and the rate headers
/// are the evidence, never the body (the page is Cloudflare's, no word of
/// GGG's). A block fails its job for good (invariant 3), in the words of
/// the closure its answer made over every route (C216); a 5xx fails it as
/// GGG not answering, with the words of a closure its answer made, the
/// fifth failed answer of its lane's run (C190).
fn cloudflare_failure(
    method: &str,
    path: &str,
    status: http::StatusCode,
    rate: &Value,
    verdict: Verdict,
    closed: &[String],
) -> ApiError {
    let rate = crate::ratelimit::rate_words(rate);
    if verdict.block {
        return ApiError::Other(
            FailureKind::Blocked,
            format!(
                "{method} {path} returned {status}; {rate} — Cloudflare answered in GGG's place; NOT retrying; {}",
                crate::ladder::block_words(closed)
            ),
        );
    }
    let mut words = format!(
        "{method} {path} returned {status}; {rate} — Cloudflare could not reach GGG; NOT retrying"
    );
    for closure in closed {
        words.push_str(&format!(" — {closure}"));
    }
    ApiError::Other(FailureKind::Upstream, words)
}

/// A response's outcome for its job. `verdict` is the choke point's
/// judgement of a non-2xx (C129): a block is terminal and never re-queued,
/// whatever its `Retry-After`, and its shape is read from the whole body,
/// not from the 300 characters another failure's text keeps. A block
/// and Cloudflare's 5xx keep none of Cloudflare's page. `closed` is the
/// words of each closure the answer made or closed again (C216), which
/// the failure says: its reason outlives the closure. `method` is the
/// send's that answered: a GET's, or its route's opening HEAD's (C223).
#[allow(clippy::too_many_arguments)]
pub(super) fn classify_api_body(
    method: &str,
    status: http::StatusCode,
    retry_after: &RetryAfter,
    path: &str,
    rate: Value,
    body: Result<String, String>,
    verdict: Option<Verdict>,
    closed: &[String],
) -> Result<(Value, Value), ApiError> {
    // Status owns non-2xx outcomes even if reading the error body also failed
    // (C22, the C++ design's D8). The body error remains in the evidence rather than becoming fake
    // empty content.
    if !status.is_success() {
        if let Some(verdict) = verdict.filter(|verdict| verdict.block || verdict.unreachable) {
            return Err(cloudflare_failure(
                method, path, status, &rate, verdict, closed,
            ));
        }
        let shape = verdict.map_or(BlockShape::Unclassified, |verdict| verdict.shape);
        let body = match body {
            // C130: a 3xx's body is the choke point's own words, where it
            // pointed with its query redacted, not the server's text.
            Ok(evidence) if status.is_redirection() => evidence,
            Ok(body) => api_error_words(&body),
            Err(error) => format!("a body read transport failure: {error}"),
        };
        let mut evidence = format!(
            "{method} {path} returned {status}; {}; {body}",
            crate::ratelimit::rate_words(&rate)
        );
        for closure in closed {
            evidence.push_str(&format!(" — {closure}"));
        }
        // A 429 that reaches here is GGG's own (Cloudflare's, a block,
        // failed above and closed every route): an acceptable
        // `Retry-After` re-queues its job behind its lane's closure (C26);
        // any other fails it at once, the closure standing all the same.
        // C165: the failure's kind from the status, the way on it leaves
        return Err(match status.as_u16() {
            429 if retry_after.is_acceptable() => ApiError::RateLimited(evidence),
            429 => ApiError::Other(
                FailureKind::RateLimited,
                format!("terminal rate limit: {evidence}; {retry_after}; NOT retrying"),
            ),
            // never retried (invariant 3), so nothing offered sends; no
            // block, which is the verdict's alone (above), and sets none
            403 | 503 => ApiError::Other(
                FailureKind::NotRetried,
                format!(
                    "{evidence} — {}; NOT retrying (invariant 3)",
                    shape.describe()
                ),
            ),
            404 => ApiError::Other(FailureKind::NotFound, evidence),
            _ => ApiError::Other(FailureKind::Upstream, evidence),
        });
    }

    let body = body.map_err(|error| {
        let mut words =
            format!("{method} {path} body read transport failure after {status}: {error}");
        for closure in closed {
            words.push_str(&format!(" — {closure}"));
        }
        ApiError::Other(FailureKind::Upstream, words)
    })?;
    // Serde's message can quote a value of the body; its category
    // and position are the daemon's own.
    serde_json::from_str::<Value>(&body)
        .map(|value| (value, rate))
        .map_err(|error| {
            ApiError::Other(
                FailureKind::Upstream,
                format!(
                    "bad JSON from {path}: {:?} at line {} column {}",
                    error.classify(),
                    error.line(),
                    error.column()
                ),
            )
        })
}

/// A log line's words are values the daemon chose or parsed: what
/// an API failure's words carry of its body, GGG's error code as the
/// number it parses to (`{"error":{"code":N,…}}`), else the body's length.
/// Never its text, whose message is GGG's prose and may echo anything.
fn api_error_words(body: &str) -> String {
    match serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| value.get("error")?.get("code")?.as_u64())
    {
        Some(code) => format!("GGG error code {code}"),
        None => format!("a body of {} bytes", body.len()),
    }
}
