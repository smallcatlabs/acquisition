//! What each job kind does and what it records: the kinds' one match, the
//! API send and its bearers, and apply's admission.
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

/// What a network call can fail with; 429 is its own arm so the job can
/// be re-queued rather than failed.
#[derive(Debug)]
pub(super) enum ApiError {
    RateLimited(String),
    /// A failure of the kind it names (C165), read here where the daemon
    /// knows it.
    Other(FailureKind, String),
    /// C25: a halt refused a send this job needed, after the pick (its
    /// own, its refresh's, or its probe's), or the block that sets one
    /// answered it. GGG saw nothing of the job: it returns to waiting.
    Halted(String),
    /// C25: the job was cancelled while it waited at the choke point
    /// (its own send's admission, or its refresh's), and nothing of it
    /// was sent. It concludes cancelled.
    Cancelled,
}

/// C25: a token refusal reaching its job. A halt's turns the job away to
/// wait for the reset; a refresh called off when its owner was cancelled
/// reaches a job only once that job is cancelled too (one still wanting
/// the token asks again), and it concludes cancelled; any other fails it
/// in the refusal's words.
fn refused(refusal: Refusal) -> Result<Outcome, ApiError> {
    let kind = token_failure(&refusal);
    turned_away(refusal, |message| Ok(Outcome::failure(kind, message)))
}

/// C165: the failure kind of a send whose rate-limit headers the limiter
/// could not take: each cause is GGG's answer, headers it could not
/// parse or a policy other than the route's, so `upstream`, never the
/// daemon's own fault.
fn observation_failure(error: &crate::ratelimit::PolicyObservationError) -> FailureKind {
    use crate::ratelimit::PolicyObservationError;
    match error {
        PolicyObservationError::Parse(_) | PolicyObservationError::PolicyMismatch { .. } => {
            FailureKind::Upstream
        }
    }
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

/// [`refused`]'s split, with what any other refusal becomes given by the
/// caller: the one place a refusal is turned into cancelled, halted or a
/// failure.
fn turned_away<T>(
    refusal: Refusal,
    failed: impl FnOnce(String) -> Result<T, ApiError>,
) -> Result<T, ApiError> {
    if refusal.cancelled {
        Err(ApiError::Cancelled)
    } else if refusal.halted {
        Err(ApiError::Halted(refusal.message))
    } else {
        failed(refusal.message)
    }
}

/// How a GET authenticates (C87): through the account's session, whose
/// token is read after gate admission and told of a 401; through a
/// login's staged tokens, which no session holds yet (a 401 fails the
/// login whole, C50); or not at all (the mock's fake data endpoint).
enum Auth {
    None,
    Session {
        token: auth::Secret,
        username: String,
    },
    Staged(auth::Secret),
}

/// C210: what a login's own profile fetch ends with where a newer login
/// took the staging slot before it ran: it names no account, so there is
/// no session it could be sent on.
const SUPERSEDED_LOGIN_WORDS: &str = "this profile fetch was a login's, and a newer login took \
its place before it was sent, so nothing is sent for it";

/// C87 — the session's token, as the choke point reads it after admission.
/// `expected` is the token the job learned before it waited; what goes out
/// is whatever the session holds *now*: the same token, or the one a
/// refresh installed meanwhile, or nothing — the token was rejected while
/// this send waited, and the send does not go out. A rejection reaches
/// the session through `rejected`, under the rejecting send's permit.
pub(super) struct SessionBearer<'a> {
    daemon: &'a Daemon,
    /// The job's account, as its token was taken under
    /// (`valid_access_token`): an account's id (C210), or none for the
    /// sole session.
    account: Option<&'a str>,
    /// The session's username when the token was taken, for the words.
    username: &'a str,
    expected: &'a auth::Secret,
    /// Set when `rejected` cleared the session's token, to the session's
    /// key and its generations then: the job's error says so, and the job
    /// lands the clear in the keyring entry (C135,
    /// [`Daemon::land_rejection`]).
    cleared: Mutex<Option<(String, AuthGenerations)>>,
}

impl<'a> SessionBearer<'a> {
    pub(super) fn new(
        daemon: &'a Daemon,
        account: Option<&'a str>,
        username: &'a str,
        expected: &'a auth::Secret,
    ) -> Self {
        SessionBearer {
            daemon,
            account,
            username,
            expected,
            cleared: Mutex::new(None),
        }
    }

    /// The session's key and its generations when `rejected` cleared its
    /// token.
    fn cleared_at(&self) -> Option<(String, AuthGenerations)> {
        self.cleared.lock().unwrap().clone()
    }
}

impl Bearer for SessionBearer<'_> {
    fn token(&self) -> Option<auth::Secret> {
        let s = self.daemon.shared.lock().unwrap();
        let session = s.auth.get(self.account).ok()?;
        let current = session.access_token.clone()?;
        if current != *self.expected {
            self.daemon.log(&format!(
                "send for {} carries the token a refresh installed while it waited",
                self.username
            ));
        }
        Some(current)
    }

    fn rejected(&self, token: &auth::Secret) {
        if let Some(cleared) = self.daemon.reject_access_token(token) {
            *self.cleared.lock().unwrap() = Some(cleared);
        }
    }
}

/// A login's staged access token (C50): held outside the session map, so
/// there is nothing to re-read or to forget — a 401 fails the login whole.
struct StagedBearer(auth::Secret);

impl Bearer for StagedBearer {
    fn token(&self) -> Option<auth::Secret> {
        Some(self.0.clone())
    }

    fn rejected(&self, _token: &auth::Secret) {}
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
            .map_err(|e| {
                format!(
                    "accounts index: {}",
                    bounded_message(&format_args!("{e:#}"), "")
                )
            })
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
        let refused = |message: String| Refusal::new(ErrorKind::Refused, message);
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
            refused(format!(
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
        .map_err(refused)
    }

    /// Whether job `id` was submitted by the daemon itself (C136, the
    /// submitter no client can name).
    fn is_daemons_own(&self, id: JobId) -> bool {
        self.shared
            .lock()
            .unwrap()
            .jobs
            .get(&id)
            .is_some_and(|e| e.info().submitted_by == DAEMON_SUBMITTER)
    }

    /// C127 — render, then authenticate: the URL a session's job sends
    /// on, its bearer, and the username it runs as. A row whose params
    /// render no URL fails in the door's words before any token is taken,
    /// so it never spends a refresh nor reports a session failure in
    /// place of its own. The login's own profile job runs on the staged
    /// tokens (C144, `staged_profile_token`): the account may have no
    /// registered session yet, or a dead one being replaced — the new
    /// tokens are the ones being proven; where a newer login took the
    /// staging slot it is sent on no session and fails unsent (C210: it
    /// names no account). Any other job, a client's profile
    /// in the same window included, runs on the session. What stops the job is what
    /// `execute_inner` returns: a failure, or a halt's refusal (C25).
    async fn render_then_authenticate(
        self: &Arc<Self>,
        id: JobId,
        kind: &str,
        params: &Value,
        account: Option<&str>,
    ) -> Result<(String, Auth, String), Box<Result<Outcome, ApiError>>> {
        let Some((_, url)) = self.route_for(kind, params) else {
            return Err(Box::new(Ok(Outcome::failure(
                FailureKind::Internal,
                why_no_url(kind, params),
            ))));
        };
        let staged = (kind == "profile")
            .then(|| self.staged_profile_token(id))
            .flatten();
        let (auth, username) = match staged {
            Some((token, username)) => (Auth::Staged(token), username),
            // C210: a profile fetch that names no account is a login's
            // own, and runs on that login's staged tokens alone. With
            // none (a newer login took the slot) it is sent on no
            // session.
            None if kind == "profile" && self.is_daemons_own(id) => {
                return Err(Box::new(Ok(Outcome::failure(
                    FailureKind::NotLoggedIn,
                    SUPERSEDED_LOGIN_WORDS,
                ))));
            }
            None => {
                let (token, username) = self
                    .valid_access_token(account, false, Some(id))
                    .await
                    .map_err(|e| Box::new(refused(e)))?;
                (
                    Auth::Session {
                        token,
                        username: username.clone(),
                    },
                    username,
                )
            }
        };
        Ok((url, auth, username))
    }

    pub(super) async fn execute_inner(
        self: &Arc<Self>,
        id: JobId,
        kind: &str,
        params: Value,
        route: Option<String>,
        account: Option<&str>,
        ready: Instant,
    ) -> Result<Outcome, ApiError> {
        Ok(match kind {
            // The one real API call: GET {api_base}/character. Same code in
            // both modes; only the provider's base URL differs. The choke
            // point classifies and observes every response; the dispatcher
            // requeues only acceptable 429s, while Cloudflare-shaped blocks
            // are never retried.
            "characters" => {
                let (url, auth, username) = match self
                    .render_then_authenticate(id, kind, &params, account)
                    .await
                {
                    Ok(rendered) => rendered,
                    Err(stop) => return *stop,
                };
                let route = route.as_deref().expect("characters is a network kind");
                let (v, rate) = self.api_get(id, account, route, &url, auth, ready).await?;
                // A 2xx without the `characters` array is a malformed
                // response, not an empty account: the job fails and
                // nothing is recorded (the store would refuse it too —
                // ingesting it as empty would retire every character).
                let Some(characters) = v.get("characters").and_then(Value::as_array) else {
                    return Ok(Outcome::failure(
                        FailureKind::Upstream,
                        "characters response without a `characters` array",
                    ));
                };
                let characters = json!(characters);
                if let Err(failure) = self.record(account, kind, &params, &v) {
                    return Ok(*failure);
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
                let (url, auth, username) = match self
                    .render_then_authenticate(id, kind, &params, account)
                    .await
                {
                    Ok(rendered) => rendered,
                    Err(stop) => return *stop,
                };
                let route = route.as_deref().expect("network kind");
                let logins_own = matches!(auth, Auth::Staged(_));
                let (v, rate) = self.api_get(id, account, route, &url, auth, ready).await?;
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
                            // An index that cannot be read binds what
                            // the username gives; the login then fails
                            // at its index write, in that write's words.
                            let file = Index::load(dir)
                                .map(|index| index.facts_for(uuid, &username))
                                .ok();
                            let mut s = self.shared.lock().unwrap();
                            match file {
                                Some(file) => s.auth.facts.bind(uuid, file),
                                None => s.auth.facts.bind_unbound(uuid, &username),
                            }
                        }
                        Some(uuid)
                    }
                    // C50: no uuid, no login; there is no account to
                    // record the answer under.
                    (true, None) => {
                        return Ok(Outcome::failure(
                            FailureKind::Upstream,
                            "profile response carried no uuid",
                        ));
                    }
                    (false, _) => None,
                };
                if let Err(failure) = self.record(logged_in_as.or(account), kind, &params, &v) {
                    return Ok(*failure);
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
            // second real policy. Tab contents are a later step.
            "stashes" => {
                let (url, auth, username) = match self
                    .render_then_authenticate(id, kind, &params, account)
                    .await
                {
                    Ok(rendered) => rendered,
                    Err(stop) => return *stop,
                };
                let league = params
                    .get("league")
                    .and_then(Value::as_str)
                    .unwrap_or("Standard")
                    .to_string();
                let route = route.as_deref().expect("stashes is a network kind");
                let (v, rate) = self.api_get(id, account, route, &url, auth, ready).await?;
                // A 2xx without the `stashes` array is a malformed
                // response, not an empty account: the job fails and
                // nothing is recorded — ingested as empty it would retire
                // every tab and mint a false listing basis.
                let Some(stashes) = v.get("stashes").and_then(Value::as_array) else {
                    return Ok(Outcome::failure(
                        FailureKind::Upstream,
                        "stashes response without a `stashes` array",
                    ));
                };
                let stashes = json!(stashes);
                if let Err(failure) = self.record(account, kind, &params, &v) {
                    return Ok(*failure);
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
                let (url, auth, _) = match self
                    .render_then_authenticate(id, kind, &params, account)
                    .await
                {
                    Ok(rendered) => rendered,
                    Err(stop) => return *stop,
                };
                let route = route.as_deref().expect("stash is a network kind");
                let (v, rate) = self.api_get(id, account, route, &url, auth, ready).await?;
                if let Err(failure) = self.record(account, kind, &params, &v) {
                    return Ok(*failure);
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
                    let Ok(realm) = Realm::from_params(&params) else {
                        let words = why_no_url(kind, &params);
                        return Ok(Outcome::failure(FailureKind::Internal, words));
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
                                return Ok(fan_out_stopped(
                                    self.cancelled(id),
                                    submitted.len(),
                                    &e.message,
                                ));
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
            // A plan's action set, executed exactly (C38): a pure
            // fan-out parent. Each admitted tuple becomes one child job; the
            // parent sends nothing itself, so it has no route and no token —
            // children authenticate and pace themselves. Admission validated
            // the vocabulary at submit; it is checked again here because a
            // restored `daemon.db` row was admitted by an earlier lifetime,
            // possibly an earlier build.
            "apply" => {
                if let Err(error) = validate_apply(&params) {
                    return Ok(Outcome::failure(FailureKind::Internal, error.to_string()));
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
                            return Ok(fan_out_stopped(
                                self.cancelled(id),
                                submitted.len(),
                                &e.message,
                            ));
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
                    return Ok(Outcome::failure(FailureKind::Internal, words));
                }
                let seconds = params.get("seconds").and_then(Value::as_f64).unwrap_or(3.0);
                let deadline = self.choke.now() + Duration::from_secs_f64(seconds);
                while self.choke.now() < deadline {
                    if self.cancelled(id) {
                        return Ok(Outcome::Cancelled);
                    }
                    self.choke.sleep(Duration::from_millis(200)).await;
                }
                Outcome::Success {
                    payload: json!({ "slept_seconds": seconds }),
                }
            }
            "fetch" => {
                // A real request to the mock's fake data endpoint, so the
                // limiter learns a second policy from real headers. Never
                // sent to GGG: real mode has no such endpoint.
                if self.provider.is_real() {
                    return Ok(Outcome::failure(
                        FailureKind::Internal,
                        "fetch is a mock-only kind; real mode has no fake data endpoint",
                    ));
                }
                let url = format!("{}/fetch", self.provider.api_base);
                let route = route.as_deref().expect("mock fetch is a network kind");
                let (v, rate) = self
                    .api_get(id, account, route, &url, Auth::None, ready)
                    .await?;
                Outcome::Success {
                    payload: json!({
                        "note": "fake data from the in-process mock",
                        "params": params,
                        "items": v.get("items").cloned().unwrap_or(v),
                        "rate_limit": rate,
                    }),
                }
            }
            "whoami" => {
                // The mock-only auth-exercising kind: access-token expiry and
                // silent refresh through the daemon-owned session. Fake data,
                // so in real mode it must not cost a token POST.
                if self.provider.is_real() {
                    return Ok(Outcome::failure(
                        FailureKind::Internal,
                        "whoami is a mock-only job kind; not run against real GGG",
                    ));
                }
                // The token proves the session; no part of it is in the
                // payload, which any connected client may read (as C7
                // keeps params free of secrets).
                let (_token, username) =
                    match self.valid_access_token(account, false, Some(id)).await {
                        Ok(pair) => pair,
                        Err(error) => return refused(error),
                    };
                self.choke.sleep(Duration::from_millis(300)).await;
                if self.cancelled(id) {
                    return Ok(Outcome::Cancelled);
                }
                Outcome::Success {
                    payload: json!({
                        "note": "fake data — the mock never talks to GGG",
                        "username": username,
                        "league": "Standard",
                        "characters": [
                            { "name": "StashHoarder", "class": "Scion", "level": 97 },
                            { "name": "MuleQuadTab", "class": "Witch", "level": 12 },
                        ],
                    }),
                }
            }
            // The HEAD probe (N16): discovers an endpoint's policy and the
            // account's current counters before the first real send, without
            // counting against the policy (N24). Submitted by the daemon
            // itself; visible like any other job so it can be inspected.
            "probe" => {
                let (Some(route), Some(url)) = (
                    params
                        .get("route")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    params
                        .get("url")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                ) else {
                    return Ok(Outcome::failure(
                        FailureKind::Internal,
                        "probe needs a route and a url",
                    ));
                };
                let mut session = if self.needs_auth(&route) {
                    match self.valid_access_token(account, false, Some(id)).await {
                        Ok(pair) => Some(pair),
                        // C25: a halt closes nothing; the probe waits too,
                        // and a cancel closes nothing either.
                        Err(error) => {
                            let kind = token_failure(&error);
                            return turned_away(error, |message| {
                                // Close the endpoint too, or the waiting job
                                // would just ask for another probe; login
                                // reopens it. The job meets the closure
                                // with this kind (C165).
                                self.choke.degrade(&route, &message, kind);
                                Ok(Outcome::failure(kind, message))
                            });
                        }
                    }
                } else {
                    None
                };
                let mut retried = false;
                let wanted = || !self.cancel_asked(id);
                let (probed, cleared_for) = loop {
                    let bearer = session.as_ref().map(|(token, username)| {
                        SessionBearer::new(self, account, username, token)
                    });
                    let probed = self
                        .choke
                        .head(
                            &route,
                            &url,
                            bearer.as_ref().map(|b| b as &dyn Bearer),
                            ready,
                            &wanted,
                        )
                        .await;
                    let cleared = bearer
                        .as_ref()
                        .and_then(|b| Some((b.username.to_string(), b.cleared_at()?)));
                    if let Some((_, (key, generations))) = &cleared {
                        self.land_rejection(key, *generations).await;
                    }
                    let cleared_for = cleared.map(|(username, _)| username);
                    match probed {
                        // C87: the token this probe was to carry was rejected
                        // while it waited for the exclusive permit. Refresh
                        // outside it and try admission once more.
                        Err(ProbeError::StaleBearer) if !retried => {
                            retried = true;
                            match self.valid_access_token(account, false, Some(id)).await {
                                Ok(pair) => session = Some(pair),
                                Err(error) => {
                                    let kind = token_failure(&error);
                                    return turned_away(error, |message| {
                                        self.choke.degrade(&route, &message, kind);
                                        Ok(Outcome::failure(kind, message))
                                    });
                                }
                            }
                        }
                        other => break (other, cleared_for),
                    }
                };
                self.announce_trip();
                match probed {
                    Ok((status, policy, headers)) => {
                        // The name goes to the job's payload, not the log.
                        let name = policy.name;
                        // The headers' text stays the payload's and
                        // the journal's; the line carries the parsed rate.
                        self.log(&format!(
                            "HEAD {} -> {status} | {}",
                            url_path(&url),
                            crate::ratelimit::rate_words(&headers)
                        ));
                        Outcome::Success {
                            payload: json!({
                                "route": route,
                                "endpoint": url_path(&url),
                                "status": status.as_u16(),
                                "policy": name,
                                "rate_limit": headers,
                            }),
                        }
                    }
                    // C25: a probe a halt refused, or Cloudflare answered,
                    // waits like any job. Failed, it would fail every job
                    // waiting on its route.
                    // C25: cancelled before the HEAD went out; the route
                    // is untouched.
                    Err(ProbeError::Cancelled) => return Err(ApiError::Cancelled),
                    Err(error @ ProbeError::Failed { halted: true, .. }) => {
                        return Err(ApiError::Halted(format!(
                            "HEAD {}: {error}",
                            url_path(&url)
                        )));
                    }
                    Err(error) => {
                        // C165: the HEAD's landed status, as a GET's: its
                        // 429 a rate limit ending it, a 403 or 503 (a
                        // block halts instead, above) never retried, any
                        // other failure of the probe GGG's
                        let kind = match &error {
                            ProbeError::Failed {
                                status: Some(429), ..
                            } => FailureKind::RateLimited,
                            ProbeError::Failed {
                                status: Some(403 | 503),
                                ..
                            } => FailureKind::NotRetried,
                            _ => FailureKind::Upstream,
                        };
                        let mut message = format!("HEAD {}: {error}", url_path(&url));
                        if let Some(username) = cleared_for {
                            message.push_str(&format!(
                                " — the access token for {username} was rejected and is forgotten; the next send refreshes it first"
                            ));
                            // The limiter closed the route with the bare
                            // HEAD status as its reason; the job waiting
                            // on this probe reports that reason, so it
                            // is re-closed with the whole story.
                            self.choke.degrade(&route, &message, kind);
                        } else {
                            // the closure its route's jobs meet, with its kind
                            self.choke.name_closure(&route, kind);
                        }
                        Outcome::failure(kind, message)
                    }
                }
            }
            // The door refuses a kind outside the table (C127); this is a
            // restored row from a build with another table.
            other => Outcome::failure(
                FailureKind::Internal,
                format!(
                    "unknown job kind {}; a client may submit: {}",
                    describe_str(other),
                    client_kinds(self.provider.is_real())
                ),
            ),
        })
    }

    /// One rate-limited GET: sends with the receipt, logs the rate headers,
    /// and turns non-2xx into a typed error. A 429 is distinguishable so the
    /// caller can re-queue the job behind the limiter's hold (P-A); a
    /// Cloudflare-shaped 403/503 is never retried (invariant 3).
    async fn api_get(
        self: &Arc<Self>,
        id: JobId,
        account: Option<&str>,
        route: &str,
        url: &str,
        mut auth: Auth,
        ready: Instant,
    ) -> Result<(Value, Value), ApiError> {
        let mut retried = false;
        // C25: a cancel reaches the send until the gate admits it.
        let wanted = || !self.cancel_asked(id);
        loop {
            let (sent, cleared_for) = match &auth {
                Auth::Session { token, username } => {
                    let bearer = SessionBearer::new(self, account, username, token);
                    let sent = self
                        .choke
                        .get_bearer(route, url, &bearer, ready, &wanted)
                        .await;
                    let cleared_at = bearer.cleared_at();
                    if let Some((key, generations)) = &cleared_at {
                        self.land_rejection(key, *generations).await;
                    }
                    (sent, cleared_at.map(|_| username.clone()))
                }
                Auth::Staged(token) => (
                    self.choke
                        .get_bearer(route, url, &StagedBearer(token.clone()), ready, &wanted)
                        .await,
                    None,
                ),
                Auth::None => (self.choke.get(route, url, ready, &wanted).await, None),
            };
            let response = match sent {
                // C87: the token this send was to carry was rejected while
                // it waited at the gate. The permit is released; refresh
                // outside it and try admission once more.
                Err(SendError::StaleBearer) if !retried => {
                    retried = true;
                    match self.valid_access_token(account, false, Some(id)).await {
                        Ok((token, username)) => {
                            auth = Auth::Session { token, username };
                            continue;
                        }
                        Err(mut refusal) => {
                            refusal.message = format!("GET {}: {}", url_path(url), refusal.message);
                            let kind = token_failure(&refusal);
                            return turned_away(refusal, |message| {
                                Err(ApiError::Other(kind, message))
                            });
                        }
                    }
                }
                Err(SendError::StaleBearer) => {
                    return Err(ApiError::Other(
                        FailureKind::Upstream,
                        format!(
                            "GET {}: {} — twice; giving up",
                            url_path(url),
                            SendError::StaleBearer
                        ),
                    ));
                }
                Err(SendError::Protocol(error)) => {
                    return Err(ApiError::Other(
                        observation_failure(&error),
                        format!(
                            "GET {}: rate-limit protocol failure: {error}",
                            url_path(url)
                        ),
                    ));
                }
                Err(SendError::Transport(error)) => {
                    return Err(ApiError::Other(
                        FailureKind::Upstream,
                        format!("GET {url} failed: {error}"),
                    ));
                }
                Err(SendError::Halted(cause)) => {
                    return Err(ApiError::Halted(format!(
                        "GET {} refused: {cause}",
                        url_path(url)
                    )));
                }
                Err(SendError::OffOrigin(reason)) => {
                    return Err(ApiError::Other(
                        FailureKind::Upstream,
                        format!("GET {}: {reason}", url_path(url)),
                    ));
                }
                Err(SendError::Cancelled) => return Err(ApiError::Cancelled),
                Ok(response) => response,
            };
            self.announce_trip();
            let status = response.status;
            let rate = response.rate;
            let retry_after = response.retry_after;
            let path = url_path(url);
            self.log(&format!(
                "GET {path} -> {status} | {}",
                crate::ratelimit::rate_words(&rate)
            ));
            if let Some(verdict) = response
                .verdict
                .filter(|verdict| verdict.block || verdict.unreachable)
            {
                // C129: the choke point has halted, for a block or an
                // unreachable origin. The job fails in the halt's words,
                // true of whatever else it holds (a tripwire's trip beside
                // an unreachable halt outlives a restart), and Cloudflare's
                // page is no word of GGG's to quote, as on the token route.
                return Err(cloudflare_failure(
                    &path,
                    status,
                    &rate,
                    verdict,
                    self.choke.rails().halted(),
                ));
            }
            let classified = classify_api_body(
                status,
                &retry_after,
                &path,
                rate,
                response.body,
                response.verdict,
            );
            // C190: the answer that closed its route says so, and what to
            // do once it reopens, in the job's own failure: the reason
            // outlives the closure.
            let classified = match &response.closed {
                Some(closure) => classified.map_err(|error| match error {
                    ApiError::Other(kind, evidence) => ApiError::Other(
                        kind,
                        format!(
                            "{evidence} — {}",
                            crate::rails::closure_words(route, closure)
                        ),
                    ),
                    other => other,
                }),
                None => classified,
            };
            if let Some(username) = cleared_for {
                return classified.map_err(|error| match error {
                    ApiError::Other(kind, evidence) => ApiError::Other(kind, format!(
                        "{evidence} — the access token for {username} was rejected and is forgotten; the next send refreshes it first"
                    )),
                    other => other,
                });
            }
            return classified;
        }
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

/// C129: a GET Cloudflare answered in GGG's place, a block or an origin
/// it could not reach. The status and the rate headers are the evidence,
/// never the body (the page is Cloudflare's, no word of GGG's); `halt` is
/// the rails' own words when the daemon has them, else the remedy of the
/// halt the verdict set.
fn cloudflare_failure(
    path: &str,
    status: http::StatusCode,
    rate: &Value,
    verdict: Verdict,
    halt: Option<String>,
) -> ApiError {
    let halt = halt.unwrap_or_else(|| {
        if verdict.block {
            format!(
                "Cloudflare answered in GGG's place: {}",
                crate::rails::BLOCK_REMEDY
            )
        } else {
            format!(
                "Cloudflare could not reach GGG: {}",
                crate::rails::UNREACHABLE_REMEDY
            )
        }
    });
    ApiError::Other(
        FailureKind::Blocked,
        format!(
            "GET {path} returned {status}; {} — NOT retrying; {halt}",
            crate::ratelimit::rate_words(rate)
        ),
    )
}

/// A response's outcome for its job. `verdict` is the choke point's
/// judgement of a non-2xx (C129): a block is terminal and never re-queued,
/// whatever its `Retry-After`, and its shape is read from the whole body,
/// not from the 300 characters another failure's text keeps. A block
/// and an unreachable origin keep none of Cloudflare's page.
pub(super) fn classify_api_body(
    status: http::StatusCode,
    retry_after: &RetryAfter,
    path: &str,
    rate: Value,
    body: Result<String, String>,
    verdict: Option<Verdict>,
) -> Result<(Value, Value), ApiError> {
    // Status owns non-2xx outcomes even if reading the error body also failed
    // (C22, the C++ design's D8). The body error remains in the evidence rather than becoming fake
    // empty content.
    if !status.is_success() {
        if let Some(verdict) = verdict.filter(|verdict| verdict.block || verdict.unreachable) {
            return Err(cloudflare_failure(path, status, &rate, verdict, None));
        }
        let shape = verdict.map_or(BlockShape::Unclassified, |verdict| verdict.shape);
        let body = match body {
            // C130: a 3xx's body is the choke point's own words, where it
            // pointed with its query redacted, not the server's text.
            Ok(evidence) if status.is_redirection() => evidence,
            Ok(body) => api_error_words(&body),
            Err(error) => format!("a body read transport failure: {error}"),
        };
        let evidence = format!(
            "GET {path} returned {status}; {}; {body}",
            crate::ratelimit::rate_words(&rate)
        );
        // A 429 that reaches here is GGG's own (Cloudflare's, a block,
        // failed above and halts every later send): an acceptable
        // `Retry-After` re-queues its job (C26); any other fails it at
        // once, its route keeping C19's hold all the same.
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
        ApiError::Other(
            FailureKind::Upstream,
            format!("GET {path} body read transport failure after {status}: {error}"),
        )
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
