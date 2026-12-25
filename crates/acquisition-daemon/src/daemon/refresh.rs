//! The single-flight token refresh and the dead bearer: tokens installed, a
//! rejected access token forgotten, and the refresh every waiter shares.
//! C148: a refresh lands on a blocking thread, its tokens installed and
//! published under `shared`, its keyring save and index writes under
//! `credentials` alone, its keyring mark written under `shared` after.
//! C135: what a landing saves is one keyring entry, the access token and
//! its expiry beside the refresh token (`auth::KeyringEntry`), so a start
//! restores a session that refreshes only once that token has no more
//! life than a send's deadline ([`live_token`], C226).
//!
//! Rulings: `decisions/daemon.md`, `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::*;

/// C226, C135 — the one judge of an access token's life: `session`'s
/// token, where it outlives a send's deadline ([`REQUEST_TIMEOUT`]) from
/// `wall`. A send is cut at its deadline (C161), so a token that lives
/// longer than that when its send starts lives through the send. The
/// dispatcher's pass asks as it takes a job's step, so no wait stands
/// between the answer and the send, and [`Daemon::valid_access_token`]
/// asks before it refreshes. `None`: no token, or one that is due, and
/// the account's refresh comes first.
pub(super) fn live_token(session: &AuthSession, wall: SystemTime) -> Option<&auth::Secret> {
    let left = session.access_expires_at?.duration_since(wall).ok()?;
    session
        .access_token
        .as_ref()
        .filter(|_| left > REQUEST_TIMEOUT)
}

/// C226: what a job ends with where its account's refresh granted a
/// token that is due as it lands. It is not asked for again: the grant
/// is GGG's, and a second would be no longer.
fn short_grant_words(username: &str, left: Duration) -> String {
    format!(
        "the token refresh for {username} granted an access token with {} s of life, and a send needs one that outlives its deadline of {} s; nothing was sent for this job",
        left.as_secs(),
        REQUEST_TIMEOUT.as_secs()
    )
}

pub(super) type AccessTokenResult = Result<(auth::Secret, String), Refusal>;

pub(super) const SESSION_CHANGED_DURING_REFRESH: &str =
    "authentication session changed while token refresh was in progress";
pub(super) const REFRESH_OWNER_ABANDONED: &str =
    "token refresh owner was abandoned before producing a result";
pub(super) const REFRESH_CALLED_OFF: &str =
    "token refresh called off before it was sent: the job that asked for it was cancelled";

struct RefreshOwnerGuard<'a> {
    daemon: &'a Arc<Daemon>,
    /// The session's key: its account's id (C210).
    account: String,
    id: u64,
    generations: AuthGenerations,
    result: Option<watch::Sender<Option<AccessTokenResult>>>,
}

impl RefreshOwnerGuard<'_> {
    /// Hand the flight's sender to its landing. A refresh that failed
    /// lands where it is: it writes nothing but the session table. One
    /// that brought tokens lands on a blocking thread (C148), which runs
    /// to its end whether or not this owner is still awaiting it, so from
    /// here the guard has nothing to publish on drop: the landing does.
    async fn finish(mut self, refresh: Result<auth::TokenResponse, Refusal>) -> AccessTokenResult {
        let sender = self.result.take().expect("refresh owner result exists");
        let (account, id, generations) = (self.account.clone(), self.id, self.generations);
        if refresh.is_err() {
            return self
                .daemon
                .finish_refresh(&account, id, generations, refresh, &sender);
        }
        self.daemon
            .spawn_landing(move |daemon| {
                daemon.finish_refresh(&account, id, generations, refresh, &sender)
            })
            .await
            .unwrap_or_else(|_| Err(Refusal::new(ErrorKind::Internal, REFRESH_OWNER_ABANDONED)))
    }
}

impl Drop for RefreshOwnerGuard<'_> {
    fn drop(&mut self) {
        let Some(result) = self.result.take() else {
            return;
        };
        if result.borrow().is_some() {
            return;
        }
        {
            let mut s = self.daemon.shared.lock().unwrap();
            if let Some(session) = s.auth.find_mut(&self.account) {
                let owns_current_flight = session.generations == self.generations
                    && session.refresh_flight.as_ref().is_some_and(|flight| {
                        flight.id == self.id && flight.generations == self.generations
                    });
                if owns_current_flight {
                    session.refresh_flight = None;
                }
            }
        }
        result.send_replace(Some(Err(Refusal::new(
            ErrorKind::Internal,
            REFRESH_OWNER_ABANDONED,
        ))));
    }
}

impl Daemon {
    /// Install fresh tokens in a session, under the caller's hold of
    /// `shared`: the access token and its expiry, the refresh token the
    /// provider rotated, the username, the generations advanced. Nothing
    /// is persisted here (C148): the landing saves the session's tokens
    /// under `credentials` alone ([`Self::persist_credentials`]).
    pub(super) fn install_tokens_locked(
        &self,
        session: &mut AuthSession,
        tokens: auth::TokenResponse,
    ) {
        session.access_token = Some(tokens.access_token);
        // C47: `expires_in` is bounded where the response is read
        // (`auth::MAX_ACCESS_TOKEN_LIFETIME_SECS`), so the sum is safe.
        session.access_expires_at =
            Some(self.choke.wall() + Duration::from_secs(tokens.expires_in));
        session.refresh_token = Some(tokens.refresh_token);
        session.username = Some(tokens.username);
        session.advance_access_token();
        session.advance_refresh_token();
    }

    /// C144 — the one persist of a keyring entry, login's and refresh's
    /// alike: C135, the refresh token with the access token and its expiry
    /// beside it, written as the entry's secret here and read back in
    /// `start::restore_sessions` alone. Takes the caller's hold of
    /// `credentials` (`held.rs`: the value only the lock gives, so a
    /// persist outside it does not compile) and never runs
    /// under `shared` (C148), so the keyring and the index land together,
    /// ordered with logout and forget. C224 (a keyring entry is filed
    /// under its account's id): the entry is saved under the id it names,
    /// so a rename at GGG moves nothing in the keyring. The index lists
    /// the account before its entry is saved ([`Index::list_account`]):
    /// an index that cannot be read or cannot list it means no save, the
    /// keyring status and a warning say so, and no credential exists for
    /// an account the index does not know. A listed account is saved
    /// though the index cannot be written: its entry is in reach by its
    /// id. A failed save clears the entry it would have replaced, which
    /// holds a token the grant rotated away or the previous login's. The
    /// account index then records the login at `at` under `username`
    /// (by the account's id, so a rename moves the entry's name alone).
    pub(super) fn persist_credentials(
        &self,
        credentials: &held::CredentialsHeld<'_>,
        username: &str,
        entry: &auth::KeyringEntry,
        at: i64,
    ) -> Persisted {
        let service = self.provider.keyring_service;
        let id = entry.account.as_str();
        // The index lists the account before the keyring holds its entry:
        // an index that cannot list it means no save, so no credential
        // lands for an account no verb can find. The session keeps its
        // tokens in memory.
        if let Err(e) = self.index_apply(credentials, |index| index.list_account(id, username, at))
        {
            return Persisted {
                keyring: format!("unavailable: not saved, the account index could not list the account: {e}"),
                warnings: vec![
                    "keyring save skipped: the account index could not list the account first (session is in-memory only)"
                        .to_string(),
                ],
                indexed: Err(e),
            };
        }
        let saved = self.credential_store.save(service, &entry.to_secret(), id);
        let mut warnings = Vec::new();
        let keyring = match &saved {
            Ok(()) => "ok".to_string(),
            Err(e) => {
                warnings.push(format!(
                    "keyring save failed: {e} (session is in-memory only)"
                ));
                // A keyring turned off fails the save too, and its warning
                // says so; only a clear the keyring refused adds one.
                if let Err(auth::NotCleared::Failed(clear)) =
                    self.credential_store.clear(service, id)
                {
                    warnings.push(format!(
                        "the entry the save would have replaced, for {username}, could not be cleared: {clear}"
                    ));
                }
                format!("unavailable: {e}")
            }
        };
        let persisted = saved.is_ok();
        let indexed = self.index_apply(credentials, |index| {
            index.record_login(username, id, persisted, at)
        });
        Persisted {
            keyring,
            warnings,
            indexed,
        }
    }

    /// A 401 landed on a send that carried `token` (C87): the session
    /// forgets it and the log says so. Reached from the choke point through
    /// `Bearer::rejected`, before the rejecting send ends, so a send its
    /// lane held reads the cleared session at its next try. The job
    /// that met the 401 fails as it did; the next send for that account is
    /// the refresh (`TESTING-NOTES.md`, the C87 scenarios). Returns the
    /// key of the session whose token was cleared (its account's id,
    /// C210) and the session's generations then,
    /// for the job to land the clear in the keyring entry
    /// ([`Self::land_rejection`]), or `None` when no session held it any
    /// more.
    pub(super) fn reject_access_token(
        &self,
        token: &auth::Secret,
    ) -> Option<(String, AuthGenerations)> {
        let (key, username, generations) = {
            let mut s = self.shared.lock().unwrap();
            let key = s.auth.reject_access_token(token)?;
            let session = s.auth.find(&key)?;
            let username = session.username.clone().unwrap_or_default();
            (key, username, session.generations)
        };
        // C158: the session's expiry cleared.
        self.auth_changed.notify_one();
        self.log(&format!(
            "access token for {username} rejected (401); forgotten — the next send refreshes first"
        ));
        Some((key, generations))
    }

    /// C135 with C87 — the keyring entry holds what the session holds,
    /// so a rejected access token leaves the entry as it leaves the
    /// session, and no restart restores a bearer GGG already rejected.
    /// The job whose send met the 401 lands it, after the send, as a
    /// landing (C148: under `credentials`, on a blocking thread, counted
    /// in `landings` for the exit's drain): the entry is rewritten with
    /// the refresh token alone through the one persist, only while the
    /// session's generations are those of the clear (a refresh, a
    /// re-login or a logout in the gap landed its own entry, or none) and
    /// only for a session whose keyring holds its entry (`ok`). One more
    /// keyring write, on a 401 alone, which GGG answers only to a revoked
    /// token.
    pub(super) async fn land_rejection(
        self: &Arc<Self>,
        account: &str,
        generations: AuthGenerations,
    ) {
        let account = account.to_string();
        // A landing that panics aborts the daemon (C134); there is no
        // other way for it to end without returning.
        let _ = self
            .spawn_landing(move |daemon| daemon.persist_rejection(&account, generations))
            .await;
    }

    /// [`Self::land_rejection`]'s body, on the landing's thread. `account`
    /// is the session's key (its account's id, C210), the key its keyring
    /// entry is filed under (C224).
    ///
    /// C135 with C87: the write is a narrowing, saved without the account index.
    /// The index-first listing of [`Self::persist_credentials`] guards an
    /// account: no credential lands for one no verb can find. This
    /// rewrite adds none: it saves under the session's own id, whose
    /// entry its `ok` keyring already holds, the refresh token the entry
    /// held and no access token. So an index that cannot be read at the 401
    /// does not keep the rejected bearer for the next lifetime. A save
    /// that fails leaves the entry and warns: its refresh token is still
    /// the live grant, and clearing it would trade one 401 after a
    /// restart for a login.
    fn persist_rejection(&self, account: &str, generations: AuthGenerations) {
        let credentials = self.hold_credentials();
        let (entry, username) = {
            let s = self.shared.lock().unwrap();
            let Some(session) = s.auth.find(account) else {
                return;
            };
            if session.generations != generations
                || session.keyring != "ok"
                || session.access_token.is_some()
            {
                return;
            }
            let Some(entry) = session.keyring_entry() else {
                return;
            };
            (entry, session.username.clone().unwrap_or_default())
        };
        let saved =
            self.credential_store
                .save(self.provider.keyring_service, &entry.to_secret(), account);
        if let Err(e) = &saved {
            let mut s = self.shared.lock().unwrap();
            if let Some(session) = s.auth.find_mut(account)
                && session.generations == generations
            {
                session.keyring = format!("unavailable: {e}");
            }
        }
        drop(credentials);
        if let Err(e) = saved {
            // C158: the session's keyring word changed.
            self.auth_changed.notify_one();
            self.note_error(&format!(
                "keyring save failed: {e}: the entry for {username} still holds the access token GGG rejected, so a restart before the next refresh sends it once more"
            ));
        }
    }

    /// C226 — a waiting job's ask for its account's refresh, as the task
    /// the pass gave it: the job's token was none or due, so the refresh
    /// goes first ([`Self::valid_access_token`], the single flight every
    /// asker shares) and the job waits, with nothing of its own sent.
    /// `None` leaves it waiting, for the pass this task's end wakes: the
    /// token is installed; or a halt refused the refresh (C25: no send
    /// goes in this lifetime, and the pass passes the job over); or the
    /// job was cancelled, and has ended. Any other refusal fails the job
    /// in its words, and so does a grant that is due as it lands
    /// ([`short_grant_words`]): the job is not sent on it, and no second
    /// refresh is asked for it.
    pub(super) async fn refresh_for(self: &Arc<Self>, id: JobId) -> Option<Outcome> {
        let account = {
            let s = self.shared.lock().unwrap();
            s.jobs.get(&id)?.info().account.clone()
        };
        let account = account.as_deref();
        match self.valid_access_token(account, false, Some(id)).await {
            Ok((token, username)) => {
                let s = self.shared.lock().unwrap();
                let wall = self.choke.wall();
                let session = s.auth.get(account).ok()?;
                if session.access_token.as_ref() != Some(&token)
                    || live_token(session, wall).is_some()
                {
                    return None;
                }
                let left = session
                    .access_expires_at
                    .and_then(|expires| expires.duration_since(wall).ok())
                    .unwrap_or_default();
                Some(Outcome::failure(
                    FailureKind::Upstream,
                    short_grant_words(&username, left),
                ))
            }
            Err(refusal) if refusal.cancelled || refusal.halted => None,
            Err(refusal) => Some(Outcome::failure(
                kinds::token_failure(&refusal),
                refusal.message,
            )),
        }
    }

    /// Current access token, refreshing through the provider if it has
    /// no more life than a send's deadline ([`live_token`]). A job's
    /// refresh and `auth check` call this; clients never see tokens.
    /// `force_refresh` skips the cached token so the provider round-trip is
    /// guaranteed — that's what makes `auth check` an actual proof.
    /// `account` is the job's account (fixed at submit), an id (C210): the
    /// token handed back is that account's session's, with the username
    /// the session has then, looked up at the moment the token
    /// is taken — a logout of A after A's job was submitted fails A's job
    /// here, before any send ("no session for A"). `None` is the sole
    /// session (auth verbs), refused when several are live.
    ///
    /// `party` is the job that asks, or `None` for a caller that is no
    /// job (C25). The flight's owner carries its POST to the choke point
    /// with its own job's cancel check, so a cancel of the owner turns the
    /// POST away unsent and the flight ends `cancelled`. A refresh is
    /// shared, and a cancel of one job never cancels it for another: every
    /// waiter on a called-off flight that still wants the token asks
    /// again, the first as the owner of a fresh flight. No send is added;
    /// the one POST the flight would have made is made by the new owner.
    pub(super) async fn valid_access_token(
        self: &Arc<Self>,
        account: Option<&str>,
        force_refresh: bool,
        party: Option<JobId>,
    ) -> AccessTokenResult {
        loop {
            let result = self
                .valid_access_token_once(account, force_refresh, party)
                .await;
            match &result {
                Err(refusal)
                    if refusal.cancelled && party.is_none_or(|job| !self.cancelled(job)) => {}
                _ => return result,
            }
        }
    }

    async fn valid_access_token_once(
        self: &Arc<Self>,
        account: Option<&str>,
        force_refresh: bool,
        party: Option<JobId>,
    ) -> AccessTokenResult {
        enum Decision {
            Owner {
                id: u64,
                generations: AuthGenerations,
                refresh_token: auth::Secret,
                result: watch::Sender<Option<AccessTokenResult>>,
            },
            Waiter(watch::Receiver<Option<AccessTokenResult>>),
        }

        let (key, username, decision) = {
            let mut s = self.shared.lock().unwrap();
            let wall = self.choke.wall();
            let session = s.auth.get_mut(account)?;
            let key = session.key();
            let username = session.username.clone().unwrap_or_default();
            if !force_refresh && let Some(token) = live_token(session, wall) {
                return Ok((token.clone(), username));
            }
            let refresh_token = match &session.refresh_token {
                Some(rt) => rt.clone(),
                None => {
                    return Err(Refusal::new(
                        ErrorKind::NotLoggedIn,
                        format!("no refresh token for {username} — run `acq auth`"),
                    ));
                }
            };
            // A grant the provider already rejected is terminal (C24):
            // it is not sent again until login or logout replaces it. The
            // mark is filed under the account's id (C211).
            if let Some(cause) = self.rails().refresh_failed(&key) {
                return Err(Refusal::new(
                    ErrorKind::NotLoggedIn,
                    format!("token refresh disabled for {username}: {cause}; run `acq auth`"),
                ));
            }
            let generations = session.generations;
            let decision = if let Some(flight) = &session.refresh_flight
                && flight.generations == generations
            {
                Decision::Waiter(flight.result.subscribe())
            } else {
                let id = session.next_refresh_flight;
                session.next_refresh_flight = session.next_refresh_flight.wrapping_add(1);
                let (result, _) = watch::channel(None);
                session.refresh_flight = Some(RefreshFlight {
                    id,
                    generations,
                    result: result.clone(),
                });
                Decision::Owner {
                    id,
                    generations,
                    refresh_token,
                    result,
                }
            };
            (key, username, decision)
        };
        match decision {
            Decision::Waiter(result) => wait_for_refresh(result).await,
            Decision::Owner {
                id,
                generations,
                refresh_token,
                result,
            } => {
                let owner = RefreshOwnerGuard {
                    daemon: self,
                    account: key.clone(),
                    id,
                    generations,
                    result: Some(result),
                };
                // May wait on the token endpoint's limiter; the shared lock is
                // not held here, so every concurrent caller can join this owner.
                let wanted = || party.is_none_or(|job| !self.cancelled(job));
                let refresh =
                    auth::refresh(&self.choke, &self.provider, &refresh_token, &wanted).await;
                // The dead-token stop (C24): mark a rejected grant before
                // the flight is closed, so no caller can pass the fast path
                // and re-send the dead token in between; and only while
                // this flight is still the current one, so a stale flight
                // cannot disable a session that re-authenticated meanwhile. The persisted cause is the
                // status plus a fixed reason, never the response body.
                if let Some((error, status)) = refresh
                    .as_ref()
                    .err()
                    .and_then(|e| Some((e, e.rejected()?)))
                {
                    let current = {
                        let s = self.shared.lock().unwrap();
                        s.auth.find(&key).is_some_and(|session| {
                            session.generations == generations
                                && session.refresh_flight.as_ref().is_some_and(|f| f.id == id)
                        })
                    };
                    let cause = format!("refresh token rejected with HTTP {status}");
                    if current && self.rails().mark_refresh_failed(&key, &cause) {
                        self.note_error(&format!(
                            "AUTH: {username}: {cause}; further refreshes disabled until `acq auth` ({error})"
                        ));
                    }
                }
                // A rejected grant is a dead session (`not_logged_in`: the
                // remedy is login); a Cloudflare block (C129: no rejected
                // grant, and no dead-grant mark above) fails its job for
                // good (`blocked`, invariant 3); anything else — transport,
                // a 5xx, exhausted 429s — is the provider not answering
                // (`upstream`), with the session still standing. A halt's
                // refusal carries the mark that turns a job away (C25): the
                // job and every waiter on this flight return to waiting.
                let refresh = refresh.map_err(|e| {
                    if e.cause == auth::TokenFault::Cancelled {
                        return Refusal {
                            cancelled: true,
                            ..Refusal::new(ErrorKind::Upstream, REFRESH_CALLED_OFF)
                        };
                    }
                    let kind = if e.rejected().is_some() {
                        ErrorKind::NotLoggedIn
                    } else {
                        ErrorKind::Upstream
                    };
                    Refusal {
                        halted: e.cause == auth::TokenFault::Halted,
                        failure: Some(e.failure()),
                        ..Refusal::new(kind, format!("token refresh failed: {e}"))
                    }
                });
                owner.finish(refresh).await
            }
        }
    }

    /// The refresh's landing (C144, C148), `account` the session's key
    /// (its account's id, C210). A refresh that failed only
    /// closes its flight. One that brought tokens holds `credentials`
    /// throughout, which orders it with logout, forget and login, and
    /// takes `shared` twice, never across the I/O: first it checks its
    /// flight is current, installs the tokens (a new username with them,
    /// C210: the session stays under its id) and marks
    /// the session's keyring `saving`, closes its flight and publishes the
    /// token to the flight's waiters, so a waiter and a bearer read are
    /// served at the install; then the keyring and the index
    /// ([`Self::persist_credentials`]); then the keyring mark. The exit's
    /// drain waits for it as for every landing (`spawn_landing`). A
    /// caller that finds no valid token in the gap starts a refresh of
    /// its own, whose landing waits for this one. A logout lands wholly before it (the refresh is
    /// stale) or wholly after (its not-persisted mark stands). It blocks
    /// when it brings tokens: the owner runs it on a blocking thread.
    pub(super) fn finish_refresh(
        &self,
        account: &str,
        id: u64,
        generations: AuthGenerations,
        refresh: Result<auth::TokenResponse, Refusal>,
        sender: &watch::Sender<Option<AccessTokenResult>>,
    ) -> AccessTokenResult {
        // Held only for a refresh that succeeded: the landing below is
        // only then, and it takes this hold.
        let credentials = refresh.is_ok().then(|| self.hold_credentials());
        let mut renamed = None;
        let mut landing = None;
        let mut installed = None;
        let outcome = {
            let mut s = self.shared.lock().unwrap();
            let Some(session) = s.auth.find_mut(account) else {
                return finish_stale(sender);
            };
            let owns_current_flight = session
                .refresh_flight
                .as_ref()
                .is_some_and(|flight| flight.id == id && flight.generations == generations);
            if !owns_current_flight || session.generations != generations {
                Err(session_changed())
            } else {
                match refresh {
                    Ok(tokens) => {
                        // GGG returns the same account on a refresh; if the
                        // name ever differs (a rename), the session's
                        // `username` takes it and nothing else moves
                        // (C210: the session, its routes and its marks are
                        // the id's; C224: so is its keyring entry), and the
                        // index follows the session's uuid (`record_login`).
                        let was = session.username.clone().unwrap_or_default();
                        if tokens.username != was {
                            renamed = Some((was.clone(), tokens.username.clone()));
                        }
                        let result = (tokens.access_token.clone(), tokens.username.clone());
                        let username = tokens.username.clone();
                        self.install_tokens_locked(session, tokens);
                        // C135: what is saved is what the session holds,
                        // the access token and its expiry beside the
                        // refresh token, taken at the install.
                        landing = session
                            .keyring_entry()
                            .map(|entry| Landing { username, entry });
                        // C144: `auth status` says no `ok` for a save that
                        // has not landed.
                        session.keyring = "saving".into();
                        // The flight closes at the install: its published
                        // token serves only the waiters it already had,
                        // never one that comes after the token may have
                        // left the session (a 401, C87). The save in flight
                        // is the drain's through `landings`.
                        session.refresh_flight = None;
                        installed = Some(session.generations);
                        Ok(result)
                    }
                    Err(error) => {
                        session.refresh_flight = None;
                        Err(error)
                    }
                }
            }
        };
        sender.send_replace(Some(outcome.clone()));
        if installed.is_some() {
            // C158: the installed expiry, the `saving` keyring word and a
            // rename published.
            self.auth_changed.notify_one();
        }
        let mut warning = None;
        if let (Some(landing), Some(credentials)) = (landing, credentials.as_ref()) {
            let persisted = self.persist_credentials(
                credentials,
                &landing.username,
                &landing.entry,
                self.unix_now(),
            );
            let mut warnings = persisted.warnings;
            if let Err(e) = persisted.indexed {
                warnings.push(e);
            }
            warning = (!warnings.is_empty()).then(|| warnings.join("; "));
            let mut s = self.shared.lock().unwrap();
            // Only the session this landing installed, by its generations:
            // no other landing ran meanwhile (`credentials`), so it is
            // still there, and a refresh that began in the gap installs
            // only after this landing releases.
            if let Some(session) = s.auth.find_mut(account)
                && Some(session.generations) == installed
            {
                session.keyring = persisted.keyring;
            }
            drop(s);
            // C158: the save's keyring word published.
            self.auth_changed.notify_one();
        }
        drop(credentials);
        #[cfg(test)]
        self.refresh_landed();
        if let Ok((_, username)) = &outcome {
            let was = renamed.as_ref().map_or(username, |(was, _)| was);
            self.log(&format!("access token refreshed for {was}"));
        }
        if let Some((was, new_name)) = renamed {
            self.note_error(&format!(
                "AUTH: refresh for {was} returned username {new_name}; session follows the new name"
            ));
        }
        if let Some(warning) = warning {
            self.note_error(&warning);
        }
        outcome
    }

    /// The test's pause where a refresh's landing releases `credentials`,
    /// after its mark (C148), where a test stages a logout.
    #[cfg(test)]
    fn refresh_landed(&self) {
        let hook = self.refresh_landed_hook.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
    }
}

/// What a refresh's landing persists, taken from the session at its
/// install.
struct Landing {
    username: String,
    entry: auth::KeyringEntry,
}

/// What [`Daemon::persist_credentials`] did: the session's keyring
/// status (`ok` or `unavailable: …`), every warning beside it, and the
/// index write's result.
pub(super) struct Persisted {
    pub(super) keyring: String,
    pub(super) warnings: Vec<String>,
    pub(super) indexed: Result<(), String>,
}

/// A refresh whose session vanished (logged out) while it was in flight.
/// The session a refresh was for is gone or replaced: whoever waited on
/// it has no session to use — `not_logged_in`.
fn session_changed() -> Refusal {
    Refusal::new(ErrorKind::NotLoggedIn, SESSION_CHANGED_DURING_REFRESH)
}

fn finish_stale(sender: &watch::Sender<Option<AccessTokenResult>>) -> AccessTokenResult {
    let outcome: AccessTokenResult = Err(session_changed());
    sender.send_replace(Some(outcome.clone()));
    outcome
}

async fn wait_for_refresh(
    mut result: watch::Receiver<Option<AccessTokenResult>>,
) -> AccessTokenResult {
    loop {
        if let Some(outcome) = result.borrow().clone() {
            return outcome;
        }
        if result.changed().await.is_err() {
            return Err(Refusal::new(ErrorKind::Internal, REFRESH_OWNER_ABANDONED));
        }
    }
}
