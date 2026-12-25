//! The harness the daemon's scenario tests share: the clocks, the
//! credential stores, the scripted servers, the test daemons, the journal
//! readers and the four journal oracles.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use crate::daemon::life::{Effect, Event as LifeEvent, Life};
use crate::daemon::server::{InFlight, Leave};
use crate::daemon::*;
/// The check of a send no test cancels (C25).
pub(super) use crate::ratelimit::ALWAYS;
use crate::ratelimit::Clock;
use crate::ratelimit::PolicyFromHeaders;
use acquisition_transport::Transport;
use std::collections::HashSet;
use std::future::Future;
use tokio::sync::oneshot;

pub(super) use crate::testing::{HANG, MANUAL_WALL_ORIGIN, ParkingClock};
pub(super) use crate::transport::{
    BASE, Ends, Hold, InProcess, Received, ScriptedResponse, Sent, TOKEN_HEADERS, UNREAD_ACCOUNT,
};

pub(super) struct NoopCredentialStore;

impl CredentialStore for NoopCredentialStore {
    fn save(&self, _service: &str, _secret: &auth::Secret, _id: &str) -> Result<(), String> {
        Ok(())
    }

    fn load(&self, _service: &str, _id: &str) -> Result<Option<auth::Secret>, String> {
        Ok(None)
    }

    fn clear(&self, _service: &str, _id: &str) -> Result<(), auth::NotCleared> {
        Ok(())
    }
}

/// An in-memory keyring that records every call and can be told to fail
/// any of the three (C144: every result reaches the caller), keyed as
/// the OS keyring is, by the account's id (C224). A save
/// records its attempt and, when it succeeds, holds the entry; a clear
/// records its attempt and, when it succeeds, removes it. It keeps each
/// secret as its text, for a test to assert on (the text is read
/// through the test-only door).
#[derive(Default)]
pub(super) struct RecordingCredentialStore {
    pub(super) saves: Mutex<Vec<(String, String, String)>>,
    pub(super) cleared: Mutex<Vec<String>>,
    /// The entries a load reads, by the id each is filed under.
    pub(super) entries: Mutex<HashMap<String, String>>,
    pub(super) fail_save: Mutex<Option<String>>,
    pub(super) fail_load: Mutex<Option<String>>,
    /// A load under one of these ids fails with its reason; a load
    /// under any other reads as usual.
    pub(super) fail_load_under: Mutex<HashMap<String, String>>,
    pub(super) fail_clear: Mutex<Option<String>>,
    /// The keyring turned off, as `ACQ_NO_KEYRING` turns it off: a clear
    /// tries nothing and says why.
    pub(super) keyring_off: Mutex<Option<String>>,
    /// Run once at the next clear, before it acts: a test's pause where
    /// a clear is under way.
    pub(super) on_clear: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Run once at the next save, before it acts: a test's pause where a
    /// save is under way, as a keychain prompt holds one (C148).
    pub(super) on_save: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Run once at the next load, before it acts: a test's pause where
    /// the start's restore reads the keyring, as a keychain prompt holds
    /// it (C148).
    pub(super) on_load: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl RecordingCredentialStore {
    /// A store whose every `op` (`save`, `load`, `clear`) fails with `why`.
    pub(super) fn failing(op: &str, why: &str) -> Self {
        let store = Self::default();
        let slot = match op {
            "save" => &store.fail_save,
            "load" => &store.fail_load,
            "clear" => &store.fail_clear,
            other => panic!("no such credential-store call: {other}"),
        };
        *slot.lock().unwrap() = Some(why.to_string());
        store
    }
}

impl CredentialStore for RecordingCredentialStore {
    fn save(&self, service: &str, secret: &auth::Secret, id: &str) -> Result<(), String> {
        let secret = secret.exposed_for_test();
        let hook = self.on_save.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        self.saves
            .lock()
            .unwrap()
            .push((service.to_string(), secret.to_string(), id.to_string()));
        if let Some(why) = self.fail_save.lock().unwrap().clone() {
            return Err(why);
        }
        self.entries
            .lock()
            .unwrap()
            .insert(id.to_string(), secret.to_string());
        Ok(())
    }

    fn load(&self, _service: &str, id: &str) -> Result<Option<auth::Secret>, String> {
        let hook = self.on_load.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        if let Some(why) = self.fail_load.lock().unwrap().clone() {
            return Err(why);
        }
        if let Some(why) = self.fail_load_under.lock().unwrap().get(id) {
            return Err(why.clone());
        }
        Ok(self
            .entries
            .lock()
            .unwrap()
            .get(id)
            .map(|text| text.as_str().into()))
    }

    fn clear(&self, _service: &str, id: &str) -> Result<(), auth::NotCleared> {
        let hook = self.on_clear.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        if let Some(why) = self.keyring_off.lock().unwrap().clone() {
            return Err(auth::NotCleared::Off(why));
        }
        self.cleared.lock().unwrap().push(id.to_string());
        if let Some(why) = self.fail_clear.lock().unwrap().clone() {
            return Err(auth::NotCleared::Failed(why));
        }
        self.entries.lock().unwrap().remove(id);
        Ok(())
    }
}

/// The index's entry now named `username`, for a test whose question is
/// what name an account's row carries (a rename followed, an old name
/// gone). A test reads it; nothing the daemon does finds a row by its
/// name (C210, an account is its id on the socket).
pub(super) fn entry_named<'a>(
    index: &'a Index,
    username: &str,
) -> Option<&'a acquisition_store::AccountEntry> {
    index.entries().iter().find(|e| e.username == username)
}

/// C135: the saves a store recorded, each secret read as the restore
/// reads it, under the id it was filed under (C224), and shown as the
/// refresh token it holds. Panics on a save that is not its id's own
/// entry.
pub(super) fn saved_refresh_tokens(
    saves: &[(String, String, String)],
) -> Vec<(String, String, String)> {
    saves
        .iter()
        .map(|(service, secret, id)| {
            (
                service.clone(),
                own_entry(secret, id)
                    .refresh_token
                    .exposed_for_test()
                    .to_string(),
                id.clone(),
            )
        })
        .collect()
}

/// C135: a store's entries, each secret shown as the refresh token it
/// holds; each must be the own entry of the id it is filed under (C224).
pub(super) fn entry_refresh_tokens(entries: &HashMap<String, String>) -> HashMap<String, String> {
    entries
        .iter()
        .map(|(id, secret)| {
            (
                id.clone(),
                own_entry(secret, id)
                    .refresh_token
                    .exposed_for_test()
                    .to_string(),
            )
        })
        .collect()
}

/// The secret of the account `id`'s own entry holding `refresh` alone,
/// as a fake store files it under `id` (C224).
pub(super) fn own_secret(id: &str, refresh: &str) -> String {
    auth::KeyringEntry::new(id, refresh.into(), None)
        .to_secret()
        .exposed_for_test()
        .to_string()
}

/// The entry a fake store's `secret`, filed under `id`, holds, read as
/// the restore reads it now; panics where it is not `id`'s own (C224).
pub(super) fn own_entry(secret: &str, id: &str) -> auth::KeyringEntry {
    auth::KeyringEntry::read(&secret.into(), id, SystemTime::now()).own()
}

/// The recording store a harness daemon from `test_daemon_with` saves
/// into. Panics if the daemon holds any other store.
pub(super) fn harness_credentials(daemon: &Daemon) -> &RecordingCredentialStore {
    let store: &dyn std::any::Any = &*daemon.credential_store;
    store
        .downcast_ref()
        .expect("the harness daemon's credential store is the test's recorder")
}

impl ScriptedResponse {
    /// A GGG response on `/fetch`, with the full rate-limit header set.
    pub(super) fn full(
        method: &'static str,
        status: &'static str,
        retry_after: Option<u64>,
        body: &str,
    ) -> Self {
        ScriptedResponse::full_at(method, "/fetch", status, retry_after, body)
    }

    /// `full`'s GGG response on any method and path.
    pub(super) fn full_at(
        method: &'static str,
        path: &'static str,
        status: &'static str,
        retry_after: Option<u64>,
        body: &str,
    ) -> Self {
        let retry_after = retry_after
            .map(|seconds| format!("Retry-After: {seconds}\r\n"))
            .unwrap_or_default();
        ScriptedResponse {
            method,
            path,
            status,
            headers: format!(
                "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n{retry_after}"
            ),
            body: body.into(),
        }
    }

    /// The same response carrying `Retry-After` exactly as given, for a
    /// value `full` cannot spell (garbled, negative, over-cap).
    pub(super) fn with_raw_retry_after(mut self, raw: &str) -> Self {
        self.headers.push_str(&format!("Retry-After: {raw}\r\n"));
        self
    }

    /// Cloudflare's error 1015 as its docs describe it (N48): a 429 with
    /// `Retry-After: 30`, an HTML page, and no GGG header. The page's one
    /// marker, its "Ray ID", comes after its 300th character, past what a
    /// job's failure text keeps of a body, so a shape read from the kept
    /// text would miss it.
    pub(super) fn cloudflare_1015_429() -> Self {
        let filler = "You are being rate limited. ".repeat(12);
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "429 Too Many Requests",
            headers: "Retry-After: 30\r\n".into(),
            body: format!(
                "<!DOCTYPE html><html><head><title>Access denied</title></head><body><h1>Access denied</h1><p>{filler}</p><p>Ray ID: 8a1f2c3d4e5f6a7b</p></body></html>"
            ),
        }
    }

    /// A Cloudflare challenge in GGG's place (N28): a 403 carrying
    /// `cf-mitigated: challenge` and no GGG header.
    pub(super) fn cloudflare_403_challenge() -> Self {
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "403 Forbidden",
            headers: "cf-mitigated: challenge\r\n".into(),
            body: "<!DOCTYPE html><html><head><title>Just a moment...</title></head><body></body></html>".into(),
        }
    }

    /// Cloudflare answering for an origin it cannot reach: a 522 with
    /// Cloudflare's own error page ("Ray ID" in its footer) and no GGG
    /// header. The page's text is from knowledge of it, not a capture.
    pub(super) fn cloudflare_522() -> Self {
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "522 Origin Connection Time-out",
            headers: String::new(),
            body: "<!DOCTYPE html><html><head><title>api.pathofexile.com | 522: Connection timed out</title></head><body><h1>Connection timed out</h1><p>Cloudflare was unable to establish a connection to the origin web server.</p><p>Cloudflare Ray ID: 8a1f2c3d4e5f6a7b</p></body></html>".into(),
        }
    }

    /// GGG's origin 503 (N35): openresty's page, no rate header, no
    /// Cloudflare marker.
    pub(super) fn origin_503() -> Self {
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "503 Service Unavailable",
            headers: String::new(),
            body: "<html><head><title>503 Service Temporarily Unavailable</title></head><body><center><h1>503 Service Temporarily Unavailable</h1></center><hr><center>openresty</center></body></html>".into(),
        }
    }

    pub(super) fn malformed_head_429() -> Self {
        ScriptedResponse {
            method: "HEAD",
            path: "/fetch",
            status: "429 Too Many Requests",
            headers: "X-Rate-Limit-Policy: dispatcher-test-policy\r\nRetry-After: 0\r\n".into(),
            body: String::new(),
        }
    }
}

/// A token answer in the scripted server's shape: `POST /token`, the
/// given status and headers, and the rotated grant (`at-new`, `rt-rotated`
/// for `test-user`, an hour) or `body` as given.
pub(super) fn token_answer(
    status: &'static str,
    headers: &str,
    body: Option<&str>,
) -> ScriptedResponse {
    ScriptedResponse {
        method: "POST",
        path: "/token",
        status,
        headers: headers.into(),
        body: body
            .map(str::to_string)
            .unwrap_or_else(|| token_body("at-new", "rt-rotated", "test-user")),
    }
}

/// A token body as GGG answers a grant: the two tokens, an hour's
/// lifetime and the account's name.
pub(super) fn token_body(access_token: &str, refresh_token: &str, username: &str) -> String {
    json!({
        "access_token": access_token,
        "refresh_token": refresh_token,
        "expires_in": 3600,
        "username": username,
    })
    .to_string()
}

/// C158, which boundary keeps a component test off the door: the value
/// the three constructors take first, so the census
/// (`tools/daemon-tests-census.py`) reads it where the test builds its
/// daemon, never a sentence. One variant per boundary C158 and the door's
/// module doc name, and one the tests showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Boundary {
    /// Several workers: the park hook fires per worker and never means
    /// all are idle.
    Workers,
    /// A child process.
    Child,
    /// The daemon's own frontend or callback socket, which no scripted
    /// GGG server stands in for.
    #[cfg_attr(not(unix), allow(dead_code))] // its tests, the listener's, are Unix's alone
    Socket,
    /// A function or a table: the test builds a daemon only to call one,
    /// or to read or stage state no frontend reaches (an internal, a file
    /// the daemon writes that no frontend reads).
    Function,
    /// A hand-driven clock the test reads or moves itself.
    Clock,
}

/// A harness daemon facing `transport` (C161: an in-process fixture of
/// the test support's, answering at [`BASE`]) on the mock provider's
/// name, built for a component test that says which `boundary` keeps it
/// off the door.
pub(super) fn test_daemon(
    boundary: Boundary,
    transport: impl Transport + 'static,
    clock: Arc<dyn Clock>,
) -> (Arc<Daemon>, TestPath) {
    test_daemon_with(
        boundary,
        Provider::mock(BASE),
        transport,
        clock,
        RailsConfig::default(),
    )
}

/// The refusing transport on a hold of the test's own: a component
/// daemon that sends nothing, or whose every send must fail as a connect
/// nothing answers would.
pub(super) fn refused() -> InProcess {
    crate::transport::refusing(&Hold::new())
}

/// The scripted transport on a hold of the test's own, the responses in
/// order: the transport, the methods it received (what the journal is
/// held equal to) and its ends ([`assert_whole`]).
pub(super) fn scripted_transport(
    responses: Vec<ScriptedResponse>,
) -> (InProcess, Arc<Mutex<Vec<String>>>, Ends) {
    let script = responses.into_iter().map(Into::into).collect();
    let (transport, record) = crate::transport::scripted(&Hold::new(), script);
    (transport, record.wire, record.ends)
}

/// The account transport on a hold of the test's own
/// ([`crate::transport::account`]): the request numbered `held.2` of
/// those on `held`'s method and path held behind its barriers.
pub(super) fn account_transport(
    held: (&'static str, &'static str, usize),
) -> (InProcess, crate::transport::AccountRecord) {
    crate::transport::account(&Hold::new(), held)
}

/// A fixture asked whole and without a fault (a request it did not
/// expect): what a component test awaited a scripted server's end for.
pub(super) fn assert_whole(ends: &Ends) {
    assert!(ends.whole(), "the fixture was asked whole");
    assert_eq!(ends.faults(), Vec::<String>::new(), "the fixture's faults");
}

/// A path in a folder of the test's own: the folder is a
/// `tempfile::TempDir`, removed when this value drops, so a test that
/// fails leaves nothing behind either. It derefs to the path. A helper
/// that makes one returns it, never the bare path, which would outlive
/// its folder. Whatever writes into the folder (a thread, a permission
/// taken away) ends before it drops; the one exception is the daemon
/// itself. Its log, journal and `daemon.db` stay open while its tasks
/// hold it, past the test body and so past this value, and Windows
/// refuses to delete an open file: there the folder stays behind, as
/// the hand-written removes it replaced did. Unix deletes it.
pub(super) struct TestPath {
    path: PathBuf,
    _dir: tempfile::TempDir,
}

impl TestPath {
    /// The folder itself.
    pub(super) fn dir() -> TestPath {
        let dir = tempfile::tempdir().unwrap();
        TestPath {
            path: dir.path().to_path_buf(),
            _dir: dir,
        }
    }

    /// A file `name` in a folder made inside `parent`, not yet written:
    /// for a child process that ends by `exit`, which runs no `Drop`, so
    /// the folder is removed with the parent's, never left behind.
    pub(super) fn file_in(parent: &std::path::Path, name: &str) -> TestPath {
        let dir = tempfile::tempdir_in(parent).unwrap();
        TestPath {
            path: dir.path().join(name),
            _dir: dir,
        }
    }

    /// A file `name` in the folder, not yet written.
    pub(super) fn file(name: &str) -> TestPath {
        let dir = tempfile::tempdir().unwrap();
        TestPath {
            path: dir.path().join(name),
            _dir: dir,
        }
    }
}

impl std::ops::Deref for TestPath {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.path
    }
}

impl AsRef<std::path::Path> for TestPath {
    fn as_ref(&self) -> &std::path::Path {
        &self.path
    }
}

/// A harness daemon's log; its journal lands beside it ([`journal_of`]).
pub(super) fn test_log_path() -> TestPath {
    TestPath::file("daemon.log")
}

/// A `daemon.db` for one test.
pub(super) fn test_db_path() -> TestPath {
    TestPath::file("daemon.db")
}

/// The send journal every harness daemon writes, beside its log.
pub(super) fn journal_of(log_path: &std::path::Path) -> PathBuf {
    log_path.with_extension("jsonl")
}

/// Every harness daemon journals, on the test's clock, so that
/// `assert_journal_matches_wire` can hold the daemon's own account of
/// what it sent against what the server received. The rails handle
/// comes back through `daemon.choke.rails()`. Its credential store is a
/// `RecordingCredentialStore` (`harness_credentials` reads it): a harness
/// daemon never writes the developer's keychain unless its test names
/// the OS store. One empty session ([`test_daemon_at`] takes others).
pub(super) fn test_daemon_with(
    boundary: Boundary,
    provider: Provider,
    transport: impl Transport + 'static,
    clock: Arc<dyn Clock>,
    config: RailsConfig,
) -> (Arc<Daemon>, TestPath) {
    test_daemon_at(
        boundary,
        provider,
        transport,
        clock,
        config,
        test_log_path(),
        Sessions::with(AuthSession::of(HARNESS_ID)),
    )
}

/// [`test_daemon_with`], its log (and the journal beside it) at
/// `log_path`, which a child process names inside its own directory, and
/// its sessions `sessions`, as the daemon's builder takes them. The
/// daemon carries its sends through `transport` (the builder's test-only
/// option, C161).
pub(super) fn test_daemon_at(
    _boundary: Boundary,
    provider: Provider,
    transport: impl Transport + 'static,
    clock: Arc<dyn Clock>,
    config: RailsConfig,
    log_path: TestPath,
    sessions: Sessions,
) -> (Arc<Daemon>, TestPath) {
    let daemon = test_builder(provider, transport, clock, config, &log_path, sessions).build();
    (daemon, log_path)
}

/// [`test_daemon`] over the refusing transport, its sessions
/// `sessions`, the store under `store_dir`: a component daemon that
/// reads the account's stored facts there (C227's judgment).
pub(super) fn test_daemon_over_store(
    clock: Arc<dyn Clock>,
    sessions: Sessions,
    store_dir: PathBuf,
) -> (Arc<Daemon>, TestPath) {
    let log_path = test_log_path();
    let daemon = Builder {
        store_dir: Some(store_dir),
        ..test_builder(
            Provider::mock(BASE),
            refused(),
            clock,
            RailsConfig::default(),
            &log_path,
            sessions,
        )
    }
    .build();
    (daemon, log_path)
}

/// [`test_daemon_at`]'s builder, not yet built.
fn test_builder(
    provider: Provider,
    transport: impl Transport + 'static,
    clock: Arc<dyn Clock>,
    config: RailsConfig,
    log_path: &TestPath,
    sessions: Sessions,
) -> Builder {
    let log = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(log_path)
        .unwrap();
    let news = News::new(log, clock.clone());
    let rails = Arc::new(Rails::with_config_and_clock(
        RailsConfig {
            journal_path: Some(journal_of(log_path)),
            ..config
        },
        clock,
        news.clone(),
    ));
    let credentials: Arc<dyn CredentialStore> = Arc::new(RecordingCredentialStore::default());
    Builder {
        transport: Some(Box::new(transport)),
        rails: Some(rails),
        sessions,
        log_path: log_path.to_str().map(str::to_string),
        ..Daemon::builder(provider, credentials, news)
    }
}

pub(super) fn read_journal(path: &std::path::Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .expect("journal was written")
        .lines()
        .map(|l| serde_json::from_str(l).expect("journal line is JSON"))
        .collect()
}

/// Job `id` as a client reads it: from memory, or from the table once
/// its tree has concluded and left memory (C6); its outcome once
/// terminal, as `result` reads it ([`Daemon::result_of`]). `None` for an
/// id neither holds. The outcome is read first: a job it finds ended is
/// ended at the read of its record after it.
pub(super) fn held(daemon: &Daemon, id: JobId) -> Option<(JobInfo, Option<Outcome>)> {
    let outcome = match daemon.result_of(id).expect("the result reads") {
        JobResult::Ended(ended) => Some(ended.0),
        JobResult::Open(_) | JobResult::Unknown => None,
    };
    let in_memory = daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get(&id)
        .map(|e| e.info().clone());
    let info = match in_memory {
        Some(info) => info,
        None => daemon.stored_job(id).expect("the table reads")?,
    };
    Some((info, outcome))
}

/// The state of job `id` as a client reads it ([`held`]).
pub(super) fn state_of(daemon: &Daemon, id: JobId) -> JobState {
    held(daemon, id).expect("a job the daemon issued").0.state
}

/// Job `id`'s end. On a parking clock (C158) the wait moves the clock to
/// its next sleeper's deadline once the daemon has been quiet a while
/// with no send in flight and no blocking task: what a door's park hook
/// does, read from the yields a component test's runtime gives, so a
/// send that waits out the spacing (C222, a send's start) or a lane's
/// count still ends. A send in flight is never cut by it: its deadline
/// moves only with the scenario's own advances.
pub(super) async fn wait_terminal(daemon: &Daemon, id: JobId) -> (JobInfo, Outcome) {
    /// Yields of a quiet daemon before the clock moves: far past what a
    /// current-thread runtime's ready tasks need to run out.
    const QUIET: u32 = 256;
    let clock = daemon.choke.clock();
    tokio::time::timeout(HANG, async {
        let mut quiet = 0;
        loop {
            if let Some((info, Some(outcome))) = held(daemon, id)
                && info.state.is_terminal()
            {
                return (info, outcome);
            }
            let parked = clock.parking().filter(|clock| {
                clock.sleepers() > 0
                    && daemon.choke.in_flight() == 0
                    && daemon
                        .blocking_in_flight
                        .load(std::sync::atomic::Ordering::SeqCst)
                        == 0
            });
            match parked {
                Some(clock) if quiet >= QUIET => {
                    clock.advance_to_next();
                    quiet = 0;
                }
                Some(_) => quiet += 1,
                None => quiet = 0,
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("dispatcher completed the scripted job")
}

/// The liveness guard on a wait: far past any healthy answer, and
/// short of the local runner's kill (`.config/nextest.toml`'s default
/// profile ends a test at four 30 s periods, 120 s, [`HANG`]'s equal), so
/// the guard fires first, by its own margin, and names the wait. A
/// starvation bound, never a wait's signal: where a wait has an exact
/// one (the token route's hold in
/// `c148_a_token_rejected_while_its_save_is_held_is_not_handed_out_again`),
/// the wait fails on it, and this bound stays around it for a runner
/// that starves the work.
pub(super) const ANSWERED_WITHIN: Duration = Duration::from_secs(30);

/// The bound of a drain a test holds open and releases: far past
/// anything the drain waits for, so it cannot expire before the release,
/// and safely added to an instant. Virtual: on the daemon's clock. A
/// clean leave reads less than it on the clock.
pub(super) const HELD: Duration = Duration::from_secs(60 * 60);

/// C157, the runner: a lifecycle, a script of events, every effect asked
/// for, from its start.
pub(super) fn drive(machine: &mut Life, script: &[LifeEvent]) -> Vec<Effect> {
    let mut effects = machine.start();
    for event in script {
        effects.extend(machine.step(event.clone()));
    }
    effects
}

/// C157: the lifecycle's driver on `daemon`, the idle knob at `knob`,
/// spawned, its leave recorded instead of performed: the receiver gets
/// what the bound cut (`None` when the drain was clean) when the driver
/// reaches `Leave`. The exit's bound is the daemon's (`Exit::with_bound`,
/// where a test sets it), since a bound replaced here would replace an
/// exit a cause may have armed already.
pub(super) fn spawn_life(
    daemon: &Arc<Daemon>,
    knob: Duration,
) -> (
    tokio::task::JoinHandle<()>,
    oneshot::Receiver<Option<InFlight>>,
) {
    let (left, leave) = recorded_leave();
    (tokio::spawn(daemon.clone().life(knob, left)), leave)
}

/// C133, the drain of an exit a test began with `begin_exit`, as the stop's
/// connection hands it: its event given to the lifecycle's driver, which
/// runs in place to its leave, recorded; what the bound cut, `None` when
/// nothing was. The idle knob is the default's, which never expires here.
pub(super) fn drain(daemon: &Arc<Daemon>) -> impl Future<Output = Option<InFlight>> + use<> {
    daemon.exit.hand(LifeEvent::StopRequested { won: true });
    let daemon = daemon.clone();
    async move {
        let (left, leave) = recorded_leave();
        daemon.life(IDLE_SHUTDOWN, left).await;
        leave.await.expect("the driver reached its leave")
    }
}

/// C158, coordinated driving: a drain on a parking clock a component
/// test drives by hand, awaited to its end. `drain` is the harness's
/// [`drain`] awaited in place, a spawned drain's handle or a spawned
/// driver's recorded leave. The clock moves only after the test has seen
/// the state the driver waits for, nothing in flight (`InFlight` empty,
/// read through `try_lock`, so the test never waits on `shared`), and
/// only to a deadline the driver has registered before the drain's own
/// (its next look, `DRAIN_POLL` on): never to the drain's deadline, so
/// work still landing is never cut, and never a wait for a sleeper the
/// driver may not register (a driver that found quiet on its first look
/// has left, and `drain` answers at once). A look that finds the lock
/// held again re-arms, and is advanced in turn.
pub(super) async fn drive_drain<T>(
    clock: &ParkingClock,
    daemon: &Daemon,
    drain: impl Future<Output = T>,
) -> T {
    let mut drain = std::pin::pin!(drain);
    tokio::time::timeout(HANG, async {
        loop {
            // The poll's interval: a component test on a plain runtime has no
            // park hook to wake it when the state it waits for holds.
            tokio::select! {
                biased;
                out = &mut drain => return out,
                () = tokio::time::sleep(Duration::from_millis(1)) => {}
            }
            let quiet = daemon
                .shared
                .try_lock()
                .is_ok_and(|s| InFlight::of(&s) == InFlight::default());
            if quiet
                && let (Some(look), Some(&bound)) =
                    (clock.next_deadline(), daemon.exit.deadline.get())
                && look < bound
            {
                clock.advance_to(look);
            }
        }
    })
    .await
    .expect("the drain ended")
}

/// C158: wait, under the hang ceiling, until the drain's driver has
/// registered a sleep on `clock` (its first look, parked because what it
/// waits for is still in flight or `shared` is held).
pub(super) async fn await_a_look(clock: &ParkingClock) {
    tokio::time::timeout(HANG, async {
        while clock.sleepers() == 0 {
            // The poll's interval: a component test on a plain runtime has no
            // park hook to wake it when the state it waits for holds.
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .expect("the driver registered its first look");
}

/// A leave that records what the bound cut, and its receiver.
fn recorded_leave() -> (Leave, oneshot::Receiver<Option<InFlight>>) {
    let (tx, rx) = oneshot::channel();
    (
        Box::new(move |_daemon, cut| {
            let _ = tx.send(cut);
        }),
        rx,
    )
}

/// The teardown of a harness daemon that faces a scripted server or no
/// server. Every journaling harness daemon ends through this,
/// `finish_harness_mock` or the door's [`finish_with`], so no journal a
/// harness daemon writes goes unread.
pub(super) fn finish_harness(
    dispatcher: impl Into<Option<tokio::task::JoinHandle<()>>>,
    log_path: &std::path::Path,
) {
    finish_with(dispatcher, log_path, &[], &[], false);
}

/// The teardown of a harness daemon that faces the counting mock
/// (`mockggg`): [`finish_harness`]'s, and `assert_never_over_the_limit`.
pub(super) fn finish_harness_mock(
    dispatcher: impl Into<Option<tokio::task::JoinHandle<()>>>,
    log_path: &std::path::Path,
) {
    finish_with(dispatcher, log_path, &[], &[], true);
}

/// Abort the dispatcher, if the test started one and still holds it,
/// so no task writes while the oracles read; read the journal and hold
/// it to the contract oracle and the pacing replay ([`assert_paced`],
/// over the closures `on_file` its daemon started under, C217, and the
/// lid closes its clock went through), and,
/// against the counting mock, to `assert_never_over_the_limit`. A
/// daemon whose rails journal nothing has no file beside its log, and
/// the read is skipped. The log and the journal go with the test's
/// [`TestPath`].
pub(super) fn finish_with(
    dispatcher: impl Into<Option<tokio::task::JoinHandle<()>>>,
    log_path: &std::path::Path,
    on_file: &[crate::ladder::Closure],
    lids: &[(std::time::SystemTime, Duration)],
    mock: bool,
) {
    if let Some(dispatcher) = dispatcher.into() {
        dispatcher.abort();
    }
    if journal_of(log_path).exists() {
        let sends = journal_sends(log_path);
        assert_wire_contract(&sends);
        assert_paced(&sends, on_file, lids);
        if mock {
            assert_never_over_the_limit(&sends);
        }
    }
}

/// The token servers record bodies, not methods; every one was a POST.
pub(super) fn wire_posts(requests: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    vec!["POST".to_string(); requests.lock().unwrap().len()]
}

/// Journal == wire. The recorder is what the server received; the
/// journal is what the daemon *claims* it sent. Every send must appear
/// in both, in order, and a journal line that no server saw is as much
/// a defect as a send the journal missed (risk R4 of
/// `spikes/rust-playground/LIVE-TESTING.md` at `9fa99459`). Wire
/// entries are compared by method, which is what the scripted servers
/// record; the journal is read back here, before the harness deletes it.
pub(super) fn assert_journal_matches_wire(log_path: &std::path::Path, wire: &[String]) {
    let sends = journal_sends(log_path);
    let journaled: Vec<&str> = sends
        .iter()
        .map(|l| l["method"].as_str().expect("journal method"))
        .collect();
    assert_eq!(
        journaled, wire,
        "journal (left) disagrees with what the server received (right)"
    );
}

/// `finish_harness` for tests that hold a wire recorder: the journal
/// held equal to the wire, then the rest of the teardown.
pub(super) fn finish_harness_wire(
    dispatcher: tokio::task::JoinHandle<()>,
    log_path: &std::path::Path,
    wire: &Arc<Mutex<Vec<String>>>,
) {
    assert_journal_matches_wire(log_path, &wire.lock().unwrap());
    finish_harness(dispatcher, log_path);
}

/// The journal's send lines, header dropped. Every harness daemon runs
/// on the test clock (C158), whose instants and walls are one reading,
/// so [`assert_paced`] can replay its walls exactly; on a real clock
/// they are sampled apart, to the millisecond.
pub(super) fn journal_sends(log_path: &std::path::Path) -> Vec<Value> {
    let mut lines = read_journal(&journal_of(log_path));
    let header = lines.first().expect("journal has a header");
    assert_eq!(header["event"], "open", "first journal line is the header");
    assert_eq!(
        header["clock"], "manual",
        "harness daemons run on the test clock"
    );
    lines.remove(0);
    lines
}

/// C216: a closure's first length, in milliseconds, for an answer that
/// asked `asked` seconds: what it asked plus a minute, at most an hour,
/// bounded in seconds by the ladder's own reading before it is counted in
/// milliseconds.
pub(super) fn closure_ms(asked: u64) -> u64 {
    crate::ladder::Heard::of(Some(429), false, false, Some(asked), None).first_secs() * 1000
}

/// The rest of the wire contract the register walk (TESTING-NOTES,
/// experiment 3) found expressible over the journal alone and true of
/// the product with rails off:
///
/// - C223, a route's opening (N16/N24), and C159, its excused routes: in
///   one daemon lifetime a send is a HEAD exactly when its route, its
///   endpoint key with the account, is unopened then: not excused (the
///   token endpoint, `TOKEN_ROUTE`, or one the daemon declares,
///   `Daemon::NO_HEAD_ROUTES`, C32: [`head_exempt`]; the route's name
///   is the part of its endpoint key before `@`, as the client harness's
///   rule reads it), and no HEAD of it this lifetime answered but by a
///   block or a 401. A route's sends share one lane at a time, so each
///   route's are read in the order they started.
/// - N24, accounting: a HEAD is never counted; everything else is.
///
/// Not here: "after a 401 the next send is the refresh". The journal
/// records completed sends in completion order, and sends on other lanes
/// overlap, so a send started beside the rejected one lands after it — as
/// a second 401, or as another account's send. What C87 promises is
/// about the token read, not adjacency: no send reads a bearer whose
/// rejection has landed (one read before it landed may still go). The
/// sequential shape is pinned over the journal by the
/// `rejected_access_token_*` scenarios, the concurrent shape at the
/// server by `rejected_access_token_is_not_dispatched_*` and, for a send
/// that read its token before waiting on its lane,
/// `c222_a_send_waiting_on_its_lane_reads_the_cleared_token_at_its_next_try`.
fn assert_wire_contract(sends: &[Value]) {
    let mut opened: HashSet<(u64, String)> = HashSet::new();
    let mut order: Vec<&Value> = sends.iter().collect();
    order.sort_by_key(|send| send["start"].as_str().map(journal_ms));
    for send in order {
        let pid = send["pid"].as_u64().unwrap();
        let route = send["route"].as_str().unwrap().to_string();
        let method = send["method"].as_str().unwrap();
        let unopened = !head_exempt(&route) && !opened.contains(&(pid, route.clone()));
        assert_eq!(
            method == "HEAD",
            unopened,
            "C223: a send on {route} in pid {pid} is a HEAD exactly when its route is \
             unopened: {send}"
        );
        if method == "HEAD" && send["block"] != true && send["status"] != 401 {
            opened.insert((pid, route));
        }
        assert_eq!(
            send["counted"],
            method != "HEAD",
            "HEADs are not counted and everything else is: {send}"
        );
    }
}

/// [`crate::ratelimit::SPACING`] in the journal's milliseconds: the wait
/// of a send ready within 200 ms of the start before it (C222).
pub(super) const SPACING_MS: u64 = crate::ratelimit::SPACING.as_millis() as u64;

/// C159: whether `route` is excused from its opening HEAD (C223): the
/// token endpoint and the routes the daemon declares, read from the
/// daemon's own constants, the one set (the copies outside the daemon
/// crate are held equal to it by check 11 of `tools/arch-check.sh`).
fn head_exempt(route: &str) -> bool {
    let name = crate::ratelimit::split_endpoint_key(route).0;
    name == crate::ratelimit::TOKEN_ROUTE || Daemon::NO_HEAD_ROUTES.contains(&name)
}

/// The pacing invariant's safety half, on every journal a harness daemon
/// writes: no send started where the daemon's own rules refuse it. The
/// journal is replayed through the daemon's own limiter (C219, C222; one
/// a lifetime, which learns from nothing before it) and its own ladder
/// (C216; one a journal, as its file outlives a lifetime, holding at the
/// start the closures `on_file`, C217), told the events each line
/// records: the send handed off at its `start`; its report taken at its
/// `heard`, as the choke point hears headers, a HEAD's as any send's;
/// and at its `ts`, its
/// answer told to the ladder, by what [`heard_of_line`] reads, and its
/// exchange ended. In one millisecond, whose order the journal does not
/// keep, the replay takes the order that admits: ends, then the start,
/// then reports (a report heard in its own end's millisecond goes with
/// that end), so a report beside a start is the discovery overlap C219
/// accepts. At each start the state must admit it: its lane, as it
/// stood then, with nothing out; the spacing kept; the count's wait
/// zero; no closure over its route. The journal is the test clock's
/// ([`journal_sends`]), whose walls and instants are one reading but
/// for each lid close in `lids`, which the walls step over: an event's
/// instant is its wall less the lid closes before it, and the replay's
/// ladder reads the walls, as the daemon's does.
///
/// The other half, that no send waited longer than its rules asked, is
/// no replay's: it needs when each send was ready and how the step
/// polled, which no journal can establish. Each scenario pins it by its
/// literal waits (`journal_waits`, the wire tables, the pacing table).
fn assert_paced(
    sends: &[Value],
    on_file: &[crate::ladder::Closure],
    lids: &[(std::time::SystemTime, Duration)],
) {
    use crate::ladder::{Admit, Ladder};
    use crate::ratelimit::{Admission, Limiter, Policy};
    use std::collections::BTreeSet;
    let ms_of = |send: &Value, key: &str| send[key].as_str().map(journal_ms);
    let clock = Arc::new(ParkingClock::new());
    let (base, origin) = (clock.now(), MANUAL_WALL_ORIGIN.as_millis() as u64);
    let lids: Vec<(u64, Duration)> = lids
        .iter()
        .map(|(closed, slept)| {
            let closed = closed.duration_since(std::time::UNIX_EPOCH);
            (
                closed.expect("a wall after the epoch").as_millis() as u64,
                *slept,
            )
        })
        .collect();
    let slept = |ms: u64| -> Duration {
        let before = lids.iter().filter(|(closed, _)| *closed < ms);
        before.map(|(_, slept)| *slept).sum()
    };
    let at = |ms: u64| {
        let wall = ms.checked_sub(origin);
        let wall = wall.expect("a journal instant after the manual clock's origin");
        base + Duration::from_millis(wall) - slept(ms)
    };
    // The replay's clock to `ms`: its walls through the lid closes before
    // it, then both faces.
    let move_to = |ms: u64| {
        let wall = clock.wall().duration_since(std::time::UNIX_EPOCH);
        let elapsed = wall.expect("a wall after the epoch") - MANUAL_WALL_ORIGIN;
        clock.laptop_sleep(slept(ms) - (elapsed - (clock.now() - base)));
        clock.advance_to(at(ms));
    };
    let ladder = Ladder::holding(on_file.to_vec(), clock.clone());
    let mut limiters: HashMap<u64, Limiter> = HashMap::new();
    let mut sent: HashMap<usize, (crate::ratelimit::SendId, crate::ladder::Ticket)> =
        HashMap::new();
    // Each send's heard and end, by (instant, rank, send, kind): at one
    // instant ends rank before a start and reports after it; a report
    // heard in its own end's millisecond ranks with that end, just before.
    const ENDS: u8 = 0;
    const STARTS: u8 = 1;
    const REPORTS: u8 = 2;
    const HEARD: u8 = 0;
    const END: u8 = 1;
    let mut pending: BTreeSet<(u64, u8, usize, u8)> = BTreeSet::new();
    let route_of = |send: &Value| send["route"].as_str().expect("route").to_string();
    let pid_of = |send: &Value| send["pid"].as_u64().unwrap_or_default();
    let start_of = |send: &Value| {
        ms_of(send, "start")
            .unwrap_or_else(|| panic!("C222: every send's line carries its start: {send}"))
    };
    let mut order: Vec<usize> = (0..sends.len()).collect();
    order.sort_by_key(|&i| (start_of(&sends[i]), i));
    // Each start in order, then a last pass that tells the rest.
    for next in order.into_iter().map(Some).chain([None]) {
        let upto = next.map_or((u64::MAX, STARTS), |i| (start_of(&sends[i]), STARTS));
        while let Some(&(t, _, i, kind)) =
            pending.first().filter(|(t, rank, ..)| (*t, *rank) < upto)
        {
            pending.pop_first();
            let send = &sends[i];
            let (route, rate) = (route_of(send), rate_of(send));
            let limiter = limiters
                .get_mut(&pid_of(send))
                .expect("a lifetime's limiter");
            let status = send["status"].as_u64().map(|status| status as u16);
            if kind == HEARD {
                assert!(status.is_some(), "a heard send landed: {send}");
                let _ = limiter.heard(
                    sent[&i].0,
                    &route,
                    Policy::from_headers(&rate),
                    send["rate"].clone(),
                    at(t),
                );
                continue;
            }
            let heard = heard_of_line(send);
            let (id, ticket) = sent.remove(&i).expect("a send ends once");
            move_to(t);
            let lane = limiter.lane(&route);
            ladder.answer(ticket, &heard, &lane);
            // C223: a HEAD's end opens its route but for a block's or a
            // 401's, as the choke point's does.
            limiter.end(id, at(t), !(heard.block || status == Some(401)));
        }
        let Some(i) = next else { break };
        let send = &sends[i];
        let (route, start) = (route_of(send), start_of(send));
        let end = ms_of(send, "ts").expect("ts");
        assert!(start <= end, "a send ended before it started: {send}");
        let limiter = limiters.entry(pid_of(send)).or_insert_with(|| {
            let mut limiter = Limiter::new();
            for route in Daemon::POLICYLESS_ROUTES {
                limiter.declare_policyless(route);
            }
            limiter
        });
        match limiter.admit(&route, at(start)) {
            Admission::Go => {}
            Admission::Busy => panic!("C222: {route} started while its lane had one out: {send}"),
            Admission::Wait(wait) => {
                panic!(
                    "C222, C219: {route} started {wait:?} before its spacing or its count let it: {send}"
                )
            }
        }
        let id = limiter.hand_off(&route, send["counted"] == true, at(start));
        move_to(start);
        let Admit::Go(ticket) = ladder.admit(&limiter.lane(&route)) else {
            panic!("C216: {route} started inside a closure: {send}");
        };
        sent.insert(i, (id, ticket));
        match ms_of(send, "heard") {
            Some(heard) => {
                assert!(
                    (start..=end).contains(&heard),
                    "a send heard outside its exchange: {send}"
                );
                let rank = if heard == end { ENDS } else { REPORTS };
                pending.insert((heard, rank, i, HEARD));
            }
            None if !send["status"].is_null() => {
                panic!("a send that landed names when it was heard: {send}")
            }
            _ => {}
        }
        pending.insert((end, ENDS, i, END));
    }
}

/// What the ladder heard of the send a journal line records, by the
/// production functions on the facts the line keeps (`Verdict::judged`,
/// `heard_of`, `retry_after_from_headers`, `restricted_of`), never by a
/// copy of their rules: the status that landed; the verdict on a landed
/// non-2xx, from its headers and its body's shape; its `Retry-After`;
/// the restriction its report shows. It asserts the line's `block` equal
/// to the verdict it rebuilds (C218). A 2xx line that is not `ok` and
/// names no error is a body that did not arrive, which the ladder hears
/// as no answer: the choke point writes no other such line (a 2xx it
/// read whole is `ok`, or names its protocol failure).
fn heard_of_line(send: &Value) -> crate::ladder::Heard {
    use crate::rails::{BlockShape, Verdict};
    let rate = rate_of(send);
    let landed = send["status"].as_u64().map(|status| {
        u16::try_from(status)
            .ok()
            .and_then(|status| http::StatusCode::from_u16(status).ok())
            .expect("a journal status")
    });
    let result = match landed {
        Some(status) => {
            let unread = status.is_success() && send["ok"] == false && send["error"].is_null();
            Ok((
                status,
                if unread {
                    Err(String::new())
                } else {
                    Ok(String::new())
                },
            ))
        }
        None => Err(String::new()),
    };
    // A line that names no shape read no body, which `Verdict::of`
    // judges unclassified (a report a test records by hand).
    let verdict = landed.filter(|status| !status.is_success()).map(|status| {
        let shape = [BlockShape::Cloudflare, BlockShape::Origin]
            .into_iter()
            .find(|shape| send["shape"] == shape.as_str())
            .unwrap_or(BlockShape::Unclassified);
        Verdict::judged(status.as_u16(), &send["headers"], shape)
    });
    // C218: the line's `block`, which a live run's driver stops on, is
    // the verdict this reading rebuilds, and absent where it rebuilds none.
    assert_eq!(
        send.get("block"),
        verdict.map(|verdict| Value::Bool(verdict.block)).as_ref(),
        "the journal's block is the verdict's: {send}"
    );
    crate::ratelimit::heard_of(
        &result,
        verdict,
        &crate::ratelimit::retry_after_from_headers(&rate),
        crate::ratelimit::restricted_of(&crate::ratelimit::Policy::from_headers(&rate)),
    )
}

/// The rate headers a journal line keeps (`rate_limit_snapshot`, one
/// field a name, the first the answer carried), as the header map the
/// daemon's readers took them from. A field that was no text, which the
/// snapshot keeps as [`UNREADABLE`](crate::ratelimit::UNREADABLE), is
/// rebuilt as no text (a `0xff` byte), so each reader refuses it as it
/// did on the wire.
fn rate_of(send: &Value) -> http::HeaderMap {
    let mut map = http::HeaderMap::new();
    for (name, value) in send["rate"].as_object().into_iter().flatten() {
        let value = value.as_str().map(|value| {
            if value == crate::ratelimit::UNREADABLE {
                http::HeaderValue::from_bytes(&[0xff])
            } else {
                http::HeaderValue::from_str(value)
            }
        });
        if let (Ok(name), Some(Ok(value))) = (http::HeaderName::from_bytes(name.as_bytes()), value)
        {
            map.insert(name, value);
        }
    }
    map
}

/// The pacing replay reads an answer by the facts the production verdict
/// reads (`heard_of_line`), and refuses a start the daemon's rules
/// refuse at its instant. Each pair: the journal it must accept, and, a
/// send started sooner than the rules let it, the one it must refuse.
///
/// - A 403 whose page carries Cloudflare's marker and that names its auth
///   error (`WWW-Authenticate`), with no policy header and no
///   `cf-mitigated`, is GGG's own (C129, what a block is): it closes no
///   route, and a send on another goes at once.
/// - A landed 2xx whose body did not arrive is no answer (C216): the
///   trial it was closes its closure again as long.
/// - A `Retry-After` past any number of milliseconds closes for the cap,
///   bounded in seconds before it is counted.
/// - A rate header whose period the policy parser refuses gives the
///   route no window: the answer stays counted (C219), on top of the
///   report the parser last accepted, which it fills.
/// - The window is the one the limiter holds now: a policy whose window
///   shrank paces by the shorter.
/// - A report whose window is full holds the next send a period and the
///   margin from its headers; a 2xx with no rate-limit header at all on
///   the declared policyless route holds nothing but the spacing (C32).
/// - A field that was no text is heard as unreadable, as on the wire: a
///   policy named so is refused, its route held as one no report has
///   reached, and its report's restriction closes nothing.
/// - What the limiter learns is its lifetime's: a lane is the routes
///   that answered under its key in this lifetime.
/// - A lane is the key the limiter keeps a policy's state under: under a
///   policy of `Account` rules alone, one per account, so failed answers
///   on two accounts are two runs (C190), and five on one close it.
///
/// And the starts (C222): a line names its `start` where its exchange
/// took time, and otherwise starts as it ends, a later line of its
/// lifetime moved on to 200 ms past the one before; a line that landed
/// is heard as it ends unless it names its `heard`.
/// - Two sends on one route that overlap are refused, by a millisecond
///   too; a start at the instant the other ended is accepted. Two starts
///   199 ms apart are refused; 200 ms apart are accepted, and a lid
///   close between them counts for nothing.
/// - A lane is read as it stood at the instant: a send beside another
///   route's send out goes where its own route was on another lane
///   then, whatever it reported after, in that millisecond too.
/// - Two routes' sends out when their reports reveal one lane (the
///   discovery overlap) go; the lane's next send waits for the count the
///   later report and the send after it leave.
///
/// A start later than the rules ask is no replay's to refuse: each
/// scenario pins its waits by their literal values.
#[test]
fn the_pacing_oracle_reads_an_answer_as_the_verdict_does() {
    let ts_of = |ms: u64| {
        format!(
            "2000-01-01T{:02}:{:02}:{:02}.{:03}Z",
            ms / 3_600_000,
            ms / 60_000 % 60,
            ms / 1000 % 60,
            ms % 1000
        )
    };
    let epoch = journal_ms(&ts_of(0));
    let timed = |journal: Vec<Value>| -> Vec<Value> {
        let mut last: HashMap<u64, u64> = HashMap::new();
        journal
            .into_iter()
            .map(|mut line| {
                let pid = line["pid"].as_u64().unwrap();
                if line.get("start").is_none() {
                    let end = journal_ms(line["ts"].as_str().unwrap()) - epoch;
                    let start = last
                        .get(&pid)
                        .map_or(end, |prev| end.max(prev + SPACING_MS));
                    line["ts"] = json!(ts_of(start));
                    line["start"] = json!(ts_of(start));
                }
                if line.get("heard").is_none() && !line["status"].is_null() {
                    line["heard"] = line["ts"].clone();
                }
                last.insert(pid, journal_ms(line["start"].as_str().unwrap()) - epoch);
                line
            })
            .collect()
    };
    let line = |at_s: u64, route: &str, status: Option<u16>, extra: Value| {
        let mut line = json!({
            "ts": ts_of(at_s * 1000),
            "pid": 1,
            "method": "GET",
            "route": route,
            "status": status,
            "error": null,
            "ok": status.is_some_and(|s| (200..300).contains(&s)),
            "counted": true,
            "rate": { "x-rate-limit-policy": "p" },
            "wait_ms": 0,
        });
        for (key, value) in extra.as_object().unwrap() {
            line[key] = value.clone();
        }
        line
    };
    // A send that started, and was answered at once, at `start` ms.
    let sent_at = |start: u64| json!({ "start": ts_of(start), "ts": ts_of(start) });
    let ggg_429 = |retry_after: &str| {
        line(
            0,
            "fetch",
            Some(429),
            json!({
                "rate": { "x-rate-limit-policy": "p", "retry-after": retry_after },
                "headers": { "x-rate-limit-policy": "p", "retry-after": retry_after },
                "shape": "unclassified",
                "block": false,
            }),
        )
    };
    let auth_403 = |www_authenticate: bool| {
        let mut headers = json!({ "content-type": "text/html" });
        if www_authenticate {
            headers["www-authenticate"] = json!("Bearer error=\"invalid_token\"");
        }
        line(
            0,
            "fetch",
            Some(403),
            json!({
                "rate": {},
                "headers": headers,
                "shape": "cloudflare",
                "block": !www_authenticate,
                "ok": false,
            }),
        )
    };
    let unread_2xx = line(60, "fetch", Some(200), json!({ "ok": false }));
    // A policy `name` of one window of `period` seconds, reported `hits`
    // of 2.
    let reported = |name: &str, period: &str, hits: u32| {
        json!({
            "x-rate-limit-policy": name,
            "x-rate-limit-rules": "Account",
            "x-rate-limit-account": format!("2:{period}:0"),
            "x-rate-limit-account-state": format!("{hits}:{period}:0"),
        })
    };
    // Reported 1 of 2: a send on top of it fills it.
    let policy = |period: &str| reported("p", period, 1);
    let margin = crate::ratelimit::REPORT_MARGIN.as_millis() as u64;
    // After a minute's window learned, an answer at 1 s whose period the
    // parser refuses, and the next send at `start`.
    let unparsed = |start: u64| {
        vec![
            line(0, "fetch", Some(200), json!({ "rate": policy("60") })),
            line(
                1,
                "fetch",
                Some(200),
                json!({
                    "rate": policy("18446744073709551615"),
                    "ok": false,
                    "error": "unreadable rate headers",
                }),
            ),
            line(0, "fetch", Some(200), sent_at(start)),
        ]
    };
    let window = 1000 + 60_000 + margin;
    // A minute's window, then a second's under the same policy, then an
    // answer at 2 s whose headers the parser refuses, and the next send
    // at `start`: the limiter paces it by the second's window it holds
    // now.
    let shrunk = |start: u64| {
        vec![
            line(0, "fetch", Some(200), json!({ "rate": policy("60") })),
            line(1, "fetch", Some(200), json!({ "rate": policy("1") })),
            line(
                2,
                "fetch",
                Some(200),
                json!({
                    "rate": policy("18446744073709551615"),
                    "ok": false,
                    "error": "unreadable rate headers",
                }),
            ),
            line(0, "fetch", Some(200), sent_at(start)),
        ]
    };
    let second = 2000 + 1_000 + margin;
    // Two routes learn one policy in one lifetime; in the next, the first
    // is answered GGG's own 429 before the second has answered at all,
    // and the second sends a second later.
    let next_lifetime = vec![
        line(0, "stash", Some(200), json!({ "rate": policy("60") })),
        line(0, "stash-list", Some(200), json!({ "rate": policy("60") })),
        line(
            1,
            "stash",
            Some(429),
            json!({
                "pid": 2,
                "rate": policy("60"),
                "headers": { "x-rate-limit-policy": "p" },
                "shape": "unclassified",
                "block": false,
            }),
        ),
        line(
            2,
            "stash-list",
            Some(200),
            json!({ "pid": 2, "rate": policy("60") }),
        ),
    ];
    // A 200 whose policy name was no text (the journal's placeholder)
    // beside rules that report a restriction of 300 s, and the next send
    // at `start`.
    let unreadable = |start: u64| {
        vec![
            line(
                0,
                "fetch",
                Some(200),
                json!({ "rate": {
                    "x-rate-limit-policy": "<non-utf8>",
                    "x-rate-limit-rules": "Account",
                    "x-rate-limit-account": "100:60:300",
                    "x-rate-limit-account-state": "1:60:300",
                } }),
            ),
            line(0, "fetch", Some(200), sent_at(start)),
        ]
    };
    let unreached = crate::ratelimit::UNREACHED_WAIT.as_millis() as u64;
    // Five of GGG's own 500s under one all-`Account` policy, the last on
    // `last`'s account, then a send there at once.
    let five_failed = |last: &str| {
        let failed = |route: &str| {
            line(
                0,
                route,
                Some(500),
                json!({ "rate": policy("60"), "headers": {}, "block": false, "ok": false }),
            )
        };
        let mut journal: Vec<Value> = (0..4).map(|_| failed("stash@a")).collect();
        journal.push(failed(last));
        journal.push(line(1, last, Some(200), json!({ "rate": policy("60") })));
        journal
    };
    // A report of 2 of 2 in a 10 s window, and the next send at `start`.
    let reported_full = |start: u64| {
        vec![
            line(
                0,
                "fetch",
                Some(200),
                json!({ "rate": reported("p", "10", 2) }),
            ),
            line(0, "fetch", Some(200), sent_at(start)),
        ]
    };
    let full = 10_000 + margin;
    // Two routes learning they share a 2:10 lane, their sends overlapping:
    // `a` out from 0 to 500 ms and heard at 100, reporting 2 of 2; `b` out
    // from 200 to 400 ms, a route of its own when it started, heard at
    // 300 reporting 1 of 2, the newer request, its count leaving `a`'s
    // send out (C219's one over). Then a send on `b` at 500 ms, at once,
    // and, if `then` holds a start, one on `a` then.
    let discovered = |then: Option<u64>| {
        let out = |start: u64, heard: u64, end: u64| json!({ "start": ts_of(start), "heard": ts_of(heard), "ts": ts_of(end) });
        let mut journal = vec![
            line(0, "a", Some(200), out(0, 100, 500)),
            line(0, "b", Some(200), out(200, 300, 400)),
            line(0, "b", Some(200), sent_at(500)),
        ];
        journal[0]["rate"] = reported("p", "10", 2);
        journal[1]["rate"] = reported("p", "10", 1);
        journal[2]["rate"] = reported("p", "10", 2);
        if let Some(start) = then {
            journal.push(line(0, "a", Some(200), sent_at(start)));
        }
        journal
    };
    // `a` on policy `p` and `b` on `q`; `a` out from 400 to 1000 ms; `b`
    // starts at 600 ms and reports `p`: it was on `q` when it started.
    let moved = || {
        let mut journal = vec![
            line(0, "a", Some(200), json!({ "rate": reported("p", "60", 1) })),
            line(0, "b", Some(200), json!({ "rate": reported("q", "60", 1) })),
            line(
                0,
                "a",
                Some(200),
                json!({ "start": ts_of(400), "ts": ts_of(1000) }),
            ),
            line(0, "b", Some(200), sent_at(600)),
        ];
        journal[2]["rate"] = reported("p", "60", 1);
        journal[3]["rate"] = reported("p", "60", 1);
        journal
    };
    // `a` on `q` and `b` on `p`; `a` out from 400 to 1000 ms, heard at
    // 600 ms reporting `p`; `b` starts on `p` in that millisecond.
    let reported_beside = || {
        let out = json!({ "start": ts_of(400), "heard": ts_of(600), "ts": ts_of(1000) });
        let mut journal = vec![
            line(0, "a", Some(200), json!({ "rate": reported("q", "60", 1) })),
            line(0, "b", Some(200), json!({ "rate": reported("p", "60", 1) })),
            line(0, "a", Some(200), out),
            line(0, "b", Some(200), sent_at(600)),
        ];
        journal[2]["rate"] = reported("p", "60", 1);
        journal[3]["rate"] = reported("p", "60", 1);
        journal
    };
    // A lid closed 100 ms after the first send, for an hour.
    let lid = [(
        std::time::UNIX_EPOCH + MANUAL_WALL_ORIGIN + Duration::from_millis(100),
        Duration::from_secs(3600),
    )];
    let hour = 3_600_000;
    // C222: two sends `apart` ms apart, the first out `out` ms, on `a` and
    // then `second`.
    let started = |apart: u64, out: u64, second: &str| {
        vec![
            line(
                0,
                "a",
                Some(200),
                json!({ "rate": policy("60"), "start": ts_of(0), "ts": ts_of(out) }),
            ),
            line(
                0,
                second,
                Some(200),
                json!({
                    "rate": policy("60"),
                    "start": ts_of(apart),
                    "ts": ts_of(apart),
                }),
            ),
        ]
    };
    // A 2xx with no rate-limit header at all on the declared policyless
    // route, and the next send there at `start`.
    let policyless = |start: u64| {
        vec![
            line(0, "profile", Some(200), json!({ "rate": {} })),
            line(0, "profile", Some(200), sent_at(start)),
        ]
        .into_iter()
        .map(|mut line| {
            line["rate"] = json!({});
            line
        })
        .collect::<Vec<_>>()
    };
    let rows: Vec<(&str, Vec<Value>, bool)> = vec![
        ("two starts 200 ms apart", started(200, 0, "b"), true),
        ("two starts 199 ms apart", started(199, 0, "b"), false),
        (
            "two sends on one route that overlap",
            started(300, 400, "a"),
            false,
        ),
        (
            "a start a millisecond before its route's previous send ended",
            started(400, 401, "a"),
            false,
        ),
        (
            "a start at the instant its route's previous send ended",
            started(400, 400, "a"),
            true,
        ),
        (
            "a send on another route beside one out",
            started(300, 400, "b"),
            true,
        ),
        (
            "a send beside one on the lane its route joined only after",
            moved(),
            true,
        ),
        (
            "a start in the millisecond another route's send reports its lane",
            reported_beside(),
            true,
        ),
        (
            "a reported full window holds the next send a period and the margin",
            reported_full(full),
            true,
        ),
        (
            "a send a second after a reported full window",
            reported_full(1000),
            false,
        ),
        (
            "a send a millisecond before the reported full window frees",
            reported_full(full - 1),
            false,
        ),
        (
            "the discovery overlap's one over goes at once",
            discovered(None),
            true,
        ),
        (
            "after the one over, the shared lane is full a period and the margin",
            discovered(Some(500 + full)),
            true,
        ),
        (
            "a send before the full window after the one over",
            discovered(Some(500 + full - 1)),
            false,
        ),
        (
            "a headerless 2xx on the declared policyless route holds nothing but the spacing",
            policyless(SPACING_MS),
            true,
        ),
        (
            "GGG's own 403 closes no route",
            vec![auth_403(true), line(1, "other", Some(200), json!({}))],
            true,
        ),
        (
            "Cloudflare's 403 closes every route",
            vec![auth_403(false), line(1, "other", Some(200), json!({}))],
            false,
        ),
        (
            "a 2xx whose body did not arrive closes its trial's closure again",
            vec![
                ggg_429("0"),
                unread_2xx.clone(),
                line(0, "fetch", Some(200), sent_at(120_000)),
            ],
            true,
        ),
        (
            "a send before the closure stood again its length",
            vec![
                ggg_429("0"),
                unread_2xx,
                line(61, "fetch", Some(200), json!({})),
            ],
            false,
        ),
        (
            "an over-large Retry-After closes for the cap",
            vec![
                ggg_429("18446744073709551615"),
                line(0, "fetch", Some(200), sent_at(3_600_000)),
            ],
            true,
        ),
        (
            "a send before the cap",
            vec![
                ggg_429("18446744073709551615"),
                line(60, "fetch", Some(200), json!({})),
            ],
            false,
        ),
        (
            "a period the parser refuses gives no window, and the send stays counted",
            unparsed(window),
            true,
        ),
        (
            "a send before the window the parser accepted frees",
            unparsed(window - 1),
            false,
        ),
        (
            "a window the limiter replaced paces the next send",
            shrunk(second),
            true,
        ),
        (
            "a send before the window the limiter holds now frees",
            shrunk(second - 1),
            false,
        ),
        (
            "a policy whose name was no text is refused, and its restriction closes nothing",
            unreadable(unreached),
            true,
        ),
        (
            "a send at once after a policy whose name was no text",
            unreadable(1000),
            false,
        ),
        (
            "a lifetime's lane is the routes it learned, not the last lifetime's",
            next_lifetime,
            true,
        ),
        (
            "failed answers on two accounts' lanes make no run",
            five_failed("stash@b"),
            true,
        ),
        (
            "five on one account's lane close it",
            five_failed("stash@a"),
            false,
        ),
    ];
    let across_a_lid: Vec<(&str, Vec<Value>, bool)> = vec![
        (
            "two starts 200 ms apart, a lid close between",
            started(hour + 200, 0, "b"),
            true,
        ),
        (
            "two starts 199 ms apart, a lid close between",
            started(hour + 199, 0, "b"),
            false,
        ),
    ];
    let misread: Vec<String> = (rows.into_iter().map(|row| (row, &[][..])))
        .chain(across_a_lid.into_iter().map(|row| (row, &lid[..])))
        .filter_map(|((case, journal, accepts), lids)| {
            let journal = timed(journal);
            let read = std::panic::catch_unwind(|| assert_paced(&journal, &[], lids));
            (read.is_ok() != accepts).then(|| {
                let verb = if accepts { "refused" } else { "accepted" };
                format!("{verb}: {case}")
            })
        })
        .collect();
    assert!(misread.is_empty(), "{misread:#?}");
}

/// A journal line's `ts` (`2000-01-01T00:01:00.000Z`) as milliseconds
/// since the epoch, for C190's gaps: the rails' own format, read here.
pub(super) fn journal_ms(ts: &str) -> u64 {
    let num = |range: std::ops::Range<usize>| -> u64 {
        ts.get(range)
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("a journal ts: {ts}"))
    };
    let (y, m, d) = (num(0..4) as i64, num(5..7) as i64, num(8..10) as i64);
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = (era * 146_097 + doe - 719_468) as u64;
    ((days * 24 + num(11..13)) * 60 + num(14..16)) * 60_000 + num(17..19) * 1000 + num(20..23)
}

/// N4/N25 over the journal: no send is answered 429, and every window
/// state a response reports is within its limit with no restriction
/// active. Against the scripted server this is vacuous (it echoes what
/// the script says); against `mockggg` on the test clock the state is
/// the mock's own count, so a limiter that sends one too many fails
/// here. Runs in `finish_harness_mock`, over every daemon facing it. Rule names come from `X-Rate-Limit-Rules`, so this reads any
/// rule set, not only `Account`.
fn assert_never_over_the_limit(sends: &[Value]) {
    for send in sends {
        assert_ne!(send["status"], 429, "a send was answered 429: {send}");
        let rate = &send["rate"];
        let Some(rules) = rate["x-rate-limit-rules"].as_str() else {
            continue;
        };
        for rule in rules.split(',').map(|r| r.trim().to_ascii_lowercase()) {
            let limits = rate[format!("x-rate-limit-{rule}")]
                .as_str()
                .unwrap_or_else(|| panic!("limits for rule {rule}: {send}"));
            let states = rate[format!("x-rate-limit-{rule}-state")]
                .as_str()
                .unwrap_or_else(|| panic!("state for rule {rule}: {send}"));
            for (limit, state) in limits.split(',').zip(states.split(',')) {
                let max: u64 = limit.split(':').next().unwrap().parse().unwrap();
                let mut parts = state.split(':');
                let hits: u64 = parts.next().unwrap().parse().unwrap();
                let _period = parts.next();
                let restricted: u64 = parts.next().unwrap().parse().unwrap();
                assert!(
                    hits <= max,
                    "{rule} window {limit} reported {state}: over the limit: {send}"
                );
                assert_eq!(
                    restricted, 0,
                    "{rule} window {limit} reported an active restriction: {send}"
                );
            }
        }
    }
}

/// The rails' config with a ceiling of `max_sends`: the one halt a
/// scenario can stage (C25), met after that many sends or at the first
/// 429 or block (C218), and of none, halted from the start.
pub(super) fn ceiling(max_sends: u64) -> RailsConfig {
    RailsConfig {
        max_sends: Some(max_sends),
        ..RailsConfig::default()
    }
}

/// C210 (an account is its id on the socket): the ids of the harness's
/// accounts, each `uuid-<name>` as the account transport's profile
/// answers it ([`crate::transport::account`]). A test names an account
/// to the daemon by one; the name is what a keyring entry, a token
/// answer and the wire's record carry.
pub(super) const TEST_ID: &str = "uuid-test-user";
/// The id of a harness daemon's default session, which a test gives no
/// name and no token: every session has its account's id.
pub(super) const HARNESS_ID: &str = "uuid-harness";
/// `other`'s id ([`two_accounts`]).
pub(super) const OTHER_ID: &str = "uuid-other";
/// `Alice#1234`'s id ([`live_sessions`]).
pub(super) const ALICE_ID: &str = "uuid-Alice#1234";

/// Session in memory, and a fresh recording store in place of whatever
/// the test's daemon held: these tests must never touch the real keychain
/// (slow, and may prompt).
pub(super) fn logged_in(daemon: &mut Arc<Daemon>) {
    Arc::get_mut(daemon).unwrap().credential_store = Arc::new(RecordingCredentialStore::default());
    let mut s = daemon.shared.lock().unwrap();
    s.auth.one_mut().refresh_token = Some("rt-old".into());
    s.auth.identify(TEST_ID, "test-user");
    s.auth.keyring = "ok".into();
}

/// The sessions [`logged_in`] leaves a harness daemon with, for a door:
/// `test-user` under [`TEST_ID`], its refresh token `rt-old`, the
/// keyring `ok`.
pub(super) fn logged_in_sessions() -> Sessions {
    let mut sessions = Sessions::with(AuthSession {
        refresh_token: Some("rt-old".into()),
        ..AuthSession::of(HARNESS_ID)
    });
    sessions.identify(TEST_ID, "test-user");
    sessions.keyring = "ok".into();
    sessions
}

/// A component test's own job, for a test that drives the dispatcher's
/// pass itself: job `id` placed in memory waiting, as a submit leaves
/// one, with no row and no event.
pub(super) fn waiting_fixture(daemon: &Daemon, id: JobId, kind: &str) {
    let info = JobInfo {
        id,
        kind: kind.into(),
        state: JobState::Waiting,
        priority: 0,
        submitted_by: "test".into(),
        eta_seconds: None,
        parent: None,
        retries: 0,
        account: None,
        params: json!({}),
        times: JobTimes::default(),
    };
    let mut s = daemon.shared.lock().unwrap();
    s.jobs.insert(id, Entry::fixture(info));
}

/// Job `id` as an observer reads it from the ledger under `dir`, with no
/// daemon answering (C45, the store's `Persisted` view): a scenario's
/// disk read, once its door's `run` has returned, on the directory whose
/// `daemon.db` it gave the door; never while a daemon answers.
pub(super) fn on_disk(
    dir: &std::path::Path,
    id: JobId,
) -> Option<acquisition_store::jobs::PersistedRecord> {
    acquisition_store::jobs::Persisted::read_job(dir, id).expect("the ledger reads")
}

/// One live session, `Alice#1234`, holding the access token
/// `at-test.Alice#1234` until an hour past `clock`'s wall (as an install
/// writes the expiry) and no refresh token: a job admitted for it sends at
/// once, with no refresh first. [`logged_in_sessions`] is the
/// refresh-due shape.
pub(super) fn live_sessions(clock: &ParkingClock) -> Sessions {
    Sessions::with(AuthSession {
        username: Some("Alice#1234".into()),
        access_token: Some("at-test.Alice#1234".into()),
        access_expires_at: Some(clock.wall() + Duration::from_secs(3600)),
        ..AuthSession::of(ALICE_ID)
    })
}

/// Two refresh-due sessions: `test-user` and `other`, each holding a
/// refresh token (`rt-old`, `rt-other`) and no access token, so each
/// one's first job refreshes. The cancel family's (`dispatch.rs`) and
/// the rails' two-account scenarios (`rails.rs`).
pub(super) fn two_accounts() -> Sessions {
    let mut sessions = logged_in_sessions();
    sessions.replace(AuthSession {
        username: Some("other".into()),
        refresh_token: Some("rt-other".into()),
        ..AuthSession::of(OTHER_ID)
    });
    sessions
}

/// `path` at `mode` until this drops, then back at the mode it had. A
/// test that takes write away from a folder holds one, declared after the
/// folder's own guard: it drops first, so the folder can go however the
/// test ends. Restoring by hand after the call ran only when the call
/// returned.
#[cfg(unix)]
pub(super) struct WithMode<'a> {
    path: &'a std::path::Path,
    was: std::fs::Permissions,
}

#[cfg(unix)]
pub(super) fn with_mode(path: &std::path::Path, mode: u32) -> WithMode<'_> {
    use std::os::unix::fs::PermissionsExt;
    let was = std::fs::metadata(path).unwrap().permissions();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    WithMode { path, was }
}

#[cfg(unix)]
impl Drop for WithMode<'_> {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(self.path, self.was.clone());
    }
}

/// The index directory made read-only while the guard lives, so the
/// index's next write fails while its reads work.
#[cfg(unix)]
pub(super) fn freeze(dir: &std::path::Path) -> WithMode<'_> {
    with_mode(dir, 0o555)
}

pub(super) fn sent(account: &str, method: &str) -> Sent {
    (method.to_string(), account.to_string())
}

/// The methods the server saw, for the journal oracle.
pub(super) fn wire_methods(sent: &Arc<Mutex<Vec<Sent>>>) -> Vec<String> {
    sent.lock()
        .unwrap()
        .iter()
        .map(|(m, _)| m.clone())
        .collect()
}
