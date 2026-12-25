//! The login flow: the session registered only when the profile's uuid
//! lands, and every way a login fails whole.
//!
//! C158, a scenario crosses the daemon's frontend boundary only: a login
//! here is `AuthStart`, the browser's callback played by the scenario
//! ([`Door::browser`], the frontend's side of the boundary), and
//! `await_auth` over `AuthStatus`; a logout is `AuthLogout`; what a
//! scenario reads is the protocol's answers, the journal, the fixture's
//! record of the wire, its own credential store and the account index on
//! disk (the store's read API, C12). A scenario that starts logged out
//! opens with no session: the door's default legacy session reads as
//! logged in.
//!
//! The component tests, each with the boundary it needs:
//! `a_superseded_login_cannot_complete_and_leaves_no_zombie` (a
//! completion superseded by generation: `complete_login`'s return and the
//! staging slot have no boundary read);
//! `c144_a_client_profile_job_in_the_staging_window_never_gets_the_staged_token`
//! (the same account's staging window, which a client job through the
//! door would wait out behind the held login profile on its scheduling
//! key); `a_callback_connection_that_sends_nothing_does_not_block_the_login`
//! and `a_callback_read_past_its_bound_is_dropped_and_the_flow_waits`
//! (`wait_callback`, the callback listener's own reads); `c144_a_logout_logs_only_the_clear_that_worked_as_cleared`
//! (the daemon log, which the door does not read);
//! `c144_restore_reads_through_the_credential_store_and_reports_a_failed_load`
//! and `c224_an_entry_that_does_not_name_its_account_restores_nothing`
//! (`restore_sessions` as a function);
//! `c144_a_login_finalised_under_an_unwritable_index_leaves_nothing_to_restore`
//! (a freeze between the profile's write and the landing);
//! `c144_a_login_cannot_land_between_a_logouts_clear_and_its_mark` (a
//! store hook calling back into the daemon); and
//! `the_retry_word_is_quoted_for_the_declared_shell` (a table).
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::login::wait_callback;
use crate::daemon::*;
use acquisition_protocol::protocol::KeyringOutcome;
use acquisition_protocol::status::RailsStatus;
use acquisition_store::Store;
use acquisition_store::index::account_path;
use acquisition_store::jobs::daemon_db_path;

// ---- uuid-at-login (C50) ---------------------------------------------

fn login_tokens(access: &str, user: &str) -> auth::TokenResponse {
    auth::TokenResponse {
        access_token: access.into(),
        refresh_token: format!("rt-{user}").into(),
        expires_in: 3600,
        username: user.into(),
    }
}

/// A daemon wired for the login's component tests: a recording
/// credential store, a scratch store directory, no session, on the
/// manual clock.
fn login_daemon() -> (
    Arc<Daemon>,
    Arc<RecordingCredentialStore>,
    TestPath,
    TestPath,
) {
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let log_path = test_log_path();
    let log = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&log_path)
        .unwrap();
    let news = News::new(log, Arc::new(ParkingClock::new()));
    let daemon = Builder {
        transport: Some(Box::new(refused())),
        store_dir: Some(store_dir.to_path_buf()),
        log_path: log_path.to_str().map(str::to_string),
        ..Daemon::builder(Provider::mock(BASE), credentials.clone(), news)
    }
    .build();
    (daemon, credentials, store_dir, log_path)
}

/// The code exchange answered `status` with `body` and the token route's
/// headers.
fn exchange(status: &'static str, body: String) -> ScriptedResponse {
    ScriptedResponse {
        method: "POST",
        path: "/token",
        status,
        headers: TOKEN_HEADERS.into(),
        body,
    }
}

/// The login's `GET /profile` answered `status` with `body`, without
/// rate headers as GGG serves it (C32).
fn profile(status: &'static str, body: String) -> ScriptedResponse {
    ScriptedResponse {
        method: "GET",
        path: "/profile",
        status,
        headers: String::new(),
        body,
    }
}

/// A profile body naming `user` with its uuid.
fn profile_of(user: &str) -> String {
    json!({ "uuid": format!("uuid-{user}"), "name": user }).to_string()
}

/// A logged-out door on `server`, saving into `credentials`, recording
/// into `store_dir`, on `clock`.
fn logged_out(
    server: Server,
    clock: &Arc<ParkingClock>,
    credentials: &Arc<RecordingCredentialStore>,
    store_dir: &std::path::Path,
) -> DoorBuilder {
    Door::open(server, clock.clone(), credentials.clone())
        .sessions(Sessions::default())
        .store_dir(store_dir.to_path_buf())
}

/// `AuthStart` through the door: the authorize URL the user opens.
async fn authorize(door: &mut Door) -> String {
    match door.request(Request::AuthStart {}).await {
        Response::AuthUrl { authorize_url } => authorize_url,
        other => panic!("a login's start answered {other:?}"),
    }
}

/// A page the browser ends a login at is read by whoever started it, at
/// any frontend: it sends them back to Acquisition, and names no command
/// and no terminal.
fn names_no_frontend(page: &str) {
    assert!(page.contains("Acquisition"), "{page}");
    for word in ["terminal", "acq auth", "<code>"] {
        assert!(!page.contains(word), "{word:?} in {page}");
    }
}

/// A login approved in the browser with `code` (the account server's
/// account), awaited to its end.
async fn log_in(door: &mut Door, code: &str) -> AuthAnswer {
    let url = authorize(door).await;
    let (status, page) = door.browser(&code_callback(&url, code)).await;
    assert_eq!(status, 200, "{page}");
    // the code is not exchanged yet, so the page says no login
    assert!(page.contains("The browser's part is done"), "{page}");
    assert!(!page.to_lowercase().contains("logged in"), "{page}");
    names_no_frontend(&page);
    door.await_auth(|answer| !answer.pending).await
}

/// `DaemonStatus`'s rails, as a frontend reads them.
async fn rails_status(door: &mut Door) -> RailsStatus {
    match door.request(Request::DaemonStatus {}).await {
        Response::DaemonStatus { rails, .. } => rails,
        other => panic!("the daemon's status answered {other:?}"),
    }
}

/// `Dashboard`'s errors, newest first.
async fn dashboard_errors(door: &mut Door) -> Vec<String> {
    match door.request(Request::Dashboard {}).await {
        Response::Dashboard { errors, .. } => errors.into_iter().map(|e| e.message).collect(),
        other => panic!("the dashboard answered {other:?}"),
    }
}

/// The accounts `AuthStatus` lists, by name and keyring word.
fn accounts(answer: &AuthAnswer) -> Vec<(String, String)> {
    answer
        .accounts
        .iter()
        .map(|a| (a.username.clone(), a.keyring.clone()))
        .collect()
}

/// A login is not a login until the profile fetch delivers the account
/// uuid: until then nothing is registered — no session, no keyring
/// entry, no index row — and when it lands, everything is, with the
/// uuid (the account server's, per username).
#[test]
fn login_registers_the_session_only_when_the_profile_uuid_lands() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let store = credentials.clone();
    logged_out(
        Server::Account(("GET", "/profile", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let url = authorize(&mut door).await;
        let (status, page) = door.browser(&code_callback(&url, "Alice#1234")).await;
        assert_eq!(status, 200, "{page}");
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the login's profile reached the server")
            .unwrap();

        // The profile held: the flow is still pending and nothing is
        // registered.
        let staged = door.await_auth(|_| true).await;
        assert!(staged.pending, "{staged:?}");
        assert!(!staged.logged_in, "{staged:?}");
        assert_eq!((staged.login_ok, staged.login_error), (None, None));
        assert!(staged.accounts.is_empty(), "no session exists yet");
        assert!(store.saves.lock().unwrap().is_empty());
        assert!(!acquisition_store::index_path(&dir).exists());

        // Released: the session visible with its keyring written, the
        // index row with the uuid, the flow's result naming the account.
        release.send(()).unwrap();
        let landed = door.await_auth(|answer| !answer.pending).await;
        assert_eq!(landed.login_ok.as_deref(), Some("Alice#1234"), "{landed:?}");
        assert_eq!(landed.login_error, None);
        assert!(landed.logged_in);
        assert_eq!(
            accounts(&landed),
            [("Alice#1234".to_string(), "ok".to_string())]
        );
        assert_eq!(store.saves.lock().unwrap().len(), 1);
        let index = Index::load(&dir).unwrap();
        let entry = entry_named(&index, "Alice#1234").expect("indexed at login");
        assert_eq!(entry.uuid.as_deref(), Some("uuid-Alice#1234"));
        assert!(entry.persisted);

        // A re-login as the same account lands the same uuid, and the
        // index keeps one entry per account.
        let again = log_in(&mut door, "Alice#1234").await;
        assert_eq!(again.login_ok.as_deref(), Some("Alice#1234"), "{again:?}");
        let index = Index::load(&dir).unwrap();
        assert_eq!(index.entries().len(), 1);
        assert_eq!(
            entry_named(&index, "Alice#1234").unwrap().uuid.as_deref(),
            Some("uuid-Alice#1234")
        );
        let wire = door.sent();
        assert_eq!(
            wire,
            [
                sent("Alice#1234", "POST"),
                sent("Alice#1234", "GET"),
                sent("Alice#1234", "POST"),
                sent("Alice#1234", "GET"),
            ]
        );
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
}

/// C50: a login whose profile fetch fails fails whole: no provisional
/// identity — the staged tokens are dropped, no keyring entry is
/// minted, the index is untouched, and the flow's terminal result is
/// the failure, which the daemon's errors carry. Two failures: GGG
/// refuses the profile; or GGG answers it and the profile job concludes
/// and leaves memory (C6), but its row cannot be read back from the
/// queue, and that read's failure is the login's answer at once, never
/// a wait for an event that will not come and a timeout naming none.
/// The second's queue is the scenario's own file, staged before the door
/// opens with a trigger that leaves a finished row's outcome unreadable:
/// the row's write succeeds, so the queue is not failed and the job
/// leaves memory, and only the read back fails.
#[test]
fn a_login_whose_profile_fetch_fails_fails_whole() {
    let refused = (
        profile(
            "404 Not Found",
            r#"{"error":{"code":1,"message":"Resource not found"}}"#.into(),
        ),
        false,
        "profile fetch failed",
    );
    let unreadable = (
        profile("200 OK", profile_of("Alice#1234")),
        true,
        "finished, but its outcome could not be read: could not read the persisted queue",
    );
    for (answer, unreadable_row, words) in [refused, unreadable] {
        login_fails_whole(answer, unreadable_row, words);
    }
}

/// One case of [`a_login_whose_profile_fetch_fails_fails_whole`]: the
/// profile answered with `answer`, on a queue whose finished rows read
/// back unreadable when `unreadable_row`, the login's error carrying
/// `words`.
fn login_fails_whole(answer: ScriptedResponse, unreadable_row: bool, words: &'static str) {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let store = credentials.clone();
    let script = vec![
        exchange("200 OK", token_body("at-x", "rt-x", "Alice#1234")),
        answer,
    ];
    let queue_dir = TestPath::dir();
    let mut door = logged_out(Server::Script(script), &clock, &credentials, &store_dir);
    if unreadable_row {
        let path = daemon_db_path(&queue_dir);
        let jobs = JobDb::open(&path).unwrap();
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER unreadable AFTER INSERT ON jobs WHEN NEW.state = 'done'
                 BEGIN UPDATE jobs SET outcome = x'ff' WHERE id = NEW.id; END",
            )
            .unwrap();
        door = door.jobs_db(jobs);
    }
    door.run(|mut door| async move {
        let url = authorize(&mut door).await;
        let (status, page) = door.browser(&code_callback(&url, "code-x")).await;
        assert_eq!(status, 200, "{page}");
        let ended = door.await_auth(|answer| !answer.pending).await;
        assert!(!ended.logged_in && ended.login_ok.is_none(), "{ended:?}");
        let error = ended.login_error.expect("the login failed");
        assert!(error.contains(words), "{error}");
        assert!(ended.accounts.is_empty(), "no session appeared");
        assert!(store.saves.lock().unwrap().is_empty());
        assert!(!acquisition_store::index_path(&dir).exists());
        let errors = dashboard_errors(&mut door).await;
        assert!(
            errors
                .iter()
                .any(|e| e.contains("login failed for Alice#1234")),
            "the failure is reported: {errors:?}"
        );
        door.finish().await;
    });
}

/// An aborted *re-login* leaves the previously registered session
/// exactly as it was (staging never touches the session map), and the
/// flow's terminal result reports the failure even though `logged_in`
/// stays true — so `acq auth` cannot mistake the surviving session for
/// this login succeeding. The profile fetch really fails: the old
/// session's token is read as its expiry, the seeded one's and never the
/// exchange's.
#[test]
fn an_aborted_relogin_keeps_the_old_session_and_reports_the_failure() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let store = credentials.clone();
    let parking = clock.clone();
    let expires = clock.wall() + Duration::from_secs(7200);
    let script = vec![
        exchange("200 OK", token_body("at-y", "rt-y", "Alice#1234")),
        profile(
            "404 Not Found",
            r#"{"error":{"code":1,"message":"Resource not found"}}"#.into(),
        ),
    ];
    logged_out(Server::Script(script), &clock, &credentials, &store_dir)
        .sessions(Sessions::with(AuthSession {
            username: Some("Alice#1234".into()),
            access_token: Some("at-x".into()),
            access_expires_at: Some(expires),
            refresh_token: Some("rt-x".into()),
            keyring: "ok".into(),
            ..AuthSession::of("uuid-Alice#1234")
        }))
        .run(|mut door| async move {
            let clock = parking;
            let ended = log_in(&mut door, "code-y").await;
            assert!(ended.logged_in, "the old session is still live");
            assert!(
                ended.login_ok.is_none(),
                "the failed flow claims no success"
            );
            let error = ended.login_error.clone().expect("the login failed");
            assert!(error.contains("profile fetch"), "{error}");
            assert_eq!(ended.username.as_deref(), Some("Alice#1234"));
            assert_eq!(
                accounts(&ended),
                [("Alice#1234".to_string(), "ok".to_string())]
            );
            let seeded = expires.duration_since(clock.wall()).unwrap().as_secs();
            assert!(seeded > 3600, "the seeded expiry outlasts the exchange's");
            assert_eq!(
                ended.access_expires_in_seconds,
                Some(seeded),
                "the old session's token is untouched: the staged tokens never reached it"
            );
            assert!(store.saves.lock().unwrap().is_empty(), "nothing saved");
            door.finish().await;
        });
}

/// A rejected refresh grant marks the account so the dead token is
/// never re-sent; only a completed login clears the mark, since until
/// then the keyring still held the rejected token. The mark is read
/// once the landing is done: the landing publishes the login before it
/// clears the mark. C210: the mark is the account's, filed under its
/// id, so the login that clears it is the one whose profile carries that
/// id, here under a name the account did not have when it was marked.
#[test]
fn a_completed_login_clears_the_dead_grant_mark() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let expired = clock.wall();
    let script = vec![
        exchange("400 Bad Request", r#"{"error":"invalid_grant"}"#.into()),
        exchange("200 OK", token_body("at-x", "rt-x", "Renamed#9")),
        profile(
            "200 OK",
            json!({ "uuid": ALICE_ID, "name": "Renamed#9" }).to_string(),
        ),
    ];
    logged_out(Server::Script(script), &clock, &credentials, &store_dir)
        .sessions(Sessions::with(AuthSession {
            username: Some("Alice#1234".into()),
            access_token: Some("at-old".into()),
            access_expires_at: Some(expired),
            refresh_token: Some("rt-old".into()),
            keyring: "ok".into(),
            ..AuthSession::of(ALICE_ID)
        }))
        .run(|mut door| async move {
            let check = door
                .request(Request::AuthCheck {
                    account: Some(ALICE_ID.into()),
                })
                .await;
            let Response::Error { kind, message } = &check else {
                panic!("a rejected refresh is the check's answer: {check:?}")
            };
            assert_eq!(*kind, ErrorKind::NotLoggedIn, "{message}");
            let marked = rails_status(&mut door).await.refresh_failed;
            assert!(
                marked
                    .as_deref()
                    .is_some_and(|m| m.starts_with(&format!("{ALICE_ID}: "))),
                "{marked:?}"
            );

            let landed = log_in(&mut door, "code-x").await;
            assert_eq!(landed.login_ok.as_deref(), Some("Renamed#9"), "{landed:?}");
            door.settle().await;
            assert_eq!(rails_status(&mut door).await.refresh_failed, None);
            door.finish().await;
        });
}

/// C210, C211: two accounts under one name, exactly or case aside, are
/// each their own. Each logs in, its profile carrying its own id, which
/// the login's answer gives beside the name; both sessions stand, where
/// a session filed under its name would have been replaced by the second
/// login. A leagues job under each id is sent with that account's bearer,
/// paced under that account's key (the journal's `route`), and both accounts' landings go into two facts
/// files, each entry of the index naming its own. C224: each keyring
/// entry is filed under its account's id, so a restart restores both,
/// each with its own bearer; a logout of one leaves the other's entry,
/// and a second restart restores the other alone. Through the door on a
/// script: the bearers are read where the server received them.
#[test]
fn c210_two_accounts_under_one_name_each_send_as_themselves() {
    for (case, second) in [("one name", "Twin#1"), ("case aside", "twin#1")] {
        let clock = Arc::new(ParkingClock::new());
        let credentials = Arc::new(RecordingCredentialStore::default());
        let store_dir = TestPath::dir();
        let dir = store_dir.to_path_buf();
        let who = |uuid: &str, name: &str| json!({ "uuid": uuid, "name": name }).to_string();
        let leagues = || {
            ScriptedResponse::full_at(
                "GET",
                "/account/leagues",
                "200 OK",
                None,
                r#"{"leagues":[{"id":"Standard","realm":"pc"}]}"#,
            )
        };
        let script = vec![
            exchange("200 OK", token_body("at-a", "rt-a", "Twin#1")),
            profile("200 OK", who("u-a", "Twin#1")),
            exchange("200 OK", token_body("at-b", "rt-b", second)),
            profile("200 OK", who("u-b", second)),
            leagues(),
            leagues(),
        ];
        logged_out(Server::Script(script), &clock, &credentials, &store_dir).run(
            |mut door| async move {
                for (code, name, id) in [("code-a", "Twin#1", "u-a"), ("code-b", second, "u-b")] {
                    let landed = log_in(&mut door, code).await;
                    assert_eq!(
                        (landed.login_ok.as_deref(), landed.login_uuid.as_deref()),
                        (Some(name), Some(id)),
                        "{case}: {landed:?}"
                    );
                }
                let status = door.await_auth(|answer| !answer.pending).await;
                let mut live: Vec<String> =
                    status.accounts.iter().map(|a| a.username.clone()).collect();
                live.sort();
                let mut both = vec!["Twin#1".to_string(), second.to_string()];
                both.sort();
                assert_eq!(live, both, "{case}: both sessions stand");

                for id in ["u-a", "u-b"] {
                    let job = door.submit("leagues", Some(id)).await;
                    let (info, outcome) = door.await_terminal(job).await;
                    assert!(
                        matches!(outcome, Outcome::Success { .. }),
                        "{case}: {outcome:?}"
                    );
                    assert_eq!(info.account.as_deref(), Some(id), "{case}");
                }
                let bearers: Vec<Option<String>> = door
                    .received()
                    .into_iter()
                    .filter(|request| request.path == "/account/leagues")
                    .map(|request| request.bearer)
                    .collect();
                assert_eq!(
                    bearers,
                    [Some("at-a".to_string()), Some("at-b".to_string())],
                    "{case}: each job carried its own account's bearer"
                );
                let keys: Vec<Value> = door
                    .journal()
                    .into_iter()
                    .filter(|line| line["path"] == "/account/leagues")
                    .map(|line| line["route"].clone())
                    .collect();
                assert_eq!(keys, ["league@u-a", "league@u-b"], "{case}");
                door.finish().await;
            },
        );
        let index = Index::load(&dir).unwrap();
        let file = |id: &str| {
            index
                .by_id(id)
                .expect("the account's entry")
                .facts_path(&dir)
        };
        assert_ne!(file("u-a"), file("u-b"), "{case}: one facts file each");
        for (id, name) in [("u-a", "Twin#1"), ("u-b", second)] {
            assert_eq!(index.by_id(id).unwrap().username, name, "{case}");
            let store = Store::open_read_only(&file(id)).unwrap();
            assert_eq!(
                store.account_uuids().unwrap(),
                [id],
                "{case}: the file is this account's alone"
            );
            assert!(store.league_list().unwrap().is_some(), "{case}: {id}");
            assert_eq!(
                store.status().unwrap().responses,
                2,
                "{case}: {id}'s profile and its leagues landed in its own file"
            );
        }

        // C224 (a keyring entry is filed under its account's id): the
        // next lifetime, restored from the same world, gives each
        // account its own entry, whatever name the two share, and each
        // sends its own bearer. A logout of one clears its entry alone.
        let script = vec![leagues(), leagues()];
        let (read, case_) = (credentials.clone(), case);
        Door::open(
            Server::Script(script),
            Arc::new(ParkingClock::new()),
            credentials.clone(),
        )
        .store_dir(dir.clone())
        .restore()
        .run(|mut door| async move {
            let status = door.await_auth(|answer| !answer.pending).await;
            assert_eq!(status.accounts.len(), 2, "{case_}: {:?}", status.accounts);
            for id in ["u-a", "u-b"] {
                let job = door.submit("leagues", Some(id)).await;
                let (_, outcome) = door.await_terminal(job).await;
                assert!(
                    matches!(outcome, Outcome::Success { .. }),
                    "{case_}: {outcome:?}"
                );
            }
            let bearers: Vec<Option<String>> = door
                .received()
                .into_iter()
                .map(|request| request.bearer)
                .collect();
            assert_eq!(
                bearers,
                [Some("at-a".to_string()), Some("at-b".to_string())],
                "{case_}: each restored account's own bearer"
            );
            let answer = door
                .request(Request::AuthLogout {
                    account: Some("u-a".into()),
                })
                .await;
            assert!(
                matches!(answer, Response::Ack { .. }),
                "{case_}: {answer:?}"
            );
            let mut left: Vec<String> = read.entries.lock().unwrap().keys().cloned().collect();
            left.sort();
            assert_eq!(left, ["u-b"], "{case_}: the other's entry stands");
            door.finish().await;
        });

        // A second restart: the other account restores, and the one
        // logged out is not logged in and sends nothing.
        Door::open(
            Server::Script(vec![leagues()]),
            Arc::new(ParkingClock::new()),
            credentials.clone(),
        )
        .store_dir(dir.clone())
        .restore()
        .run(|mut door| async move {
            let status = door.await_auth(|answer| !answer.pending).await;
            let live: Vec<&str> = status
                .accounts
                .iter()
                .map(|a| a.username.as_str())
                .collect();
            assert_eq!(live, [second], "{case}: {:?}", status.accounts);
            let answer = door
                .request(Request::Submit {
                    kind: "leagues".into(),
                    params: json!({}),
                    priority: 0,
                    submitted_by: "test".into(),
                    account: Some("u-a".into()),
                })
                .await;
            assert!(
                matches!(
                    &answer,
                    Response::Error {
                        kind: ErrorKind::NotLoggedIn,
                        ..
                    }
                ),
                "{case}: the account logged out: {answer:?}"
            );
            let job = door.submit("leagues", Some("u-b")).await;
            let (_, outcome) = door.await_terminal(job).await;
            assert!(
                matches!(outcome, Outcome::Success { .. }),
                "{case}: {outcome:?}"
            );
            let bearers: Vec<Option<String>> = door
                .received()
                .into_iter()
                .map(|request| request.bearer)
                .collect();
            assert_eq!(bearers, [Some("at-b".to_string())], "{case}");
            door.finish().await;
        });
    }
}

/// C201: a login whose profile lands while the account index cannot be
/// read fails whole, in words that name the file and what to do. The
/// username's own file is another account's here (`u-old` was renamed
/// away from the name and keeps the file), which only the index can say:
/// nothing is recorded in it, no session appears and no keyring entry is
/// saved. Once the index reads again, a second login lands the account
/// in a file of its own, on the same daemon.
#[test]
fn a_login_under_an_unreadable_index_fails_whole_and_records_nothing() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let mut index = Index::load(&dir).unwrap();
    index.record_login("Alice#1234", "u-old", false, 1).unwrap();
    index.record_login("Moved#1", "u-old", false, 2).unwrap();
    let theirs = index.by_id("u-old").unwrap().facts_path(&dir);
    assert_eq!(theirs, account_path(&dir, "Alice#1234"));
    let path = acquisition_store::index_path(&dir);
    let good = std::fs::read(&path).unwrap();
    std::fs::write(&path, "not an index").unwrap();
    let files = |dir: &std::path::Path| {
        let mut names: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        names
    };
    let before = files(&dir);
    let store = credentials.clone();
    let script = vec![
        exchange("200 OK", token_body("at-x", "rt-x", "Alice#1234")),
        profile("200 OK", profile_of("Alice#1234")),
        exchange("200 OK", token_body("at-y", "rt-y", "Alice#1234")),
        profile("200 OK", profile_of("Alice#1234")),
    ];
    logged_out(Server::Script(script), &clock, &credentials, &store_dir).run(
        |mut door| async move {
            let ended = log_in(&mut door, "code-x").await;
            assert!(!ended.logged_in && ended.login_ok.is_none(), "{ended:?}");
            assert_eq!(files(&dir), before, "no facts file was made or opened");
            let error = ended.login_error.expect("the login failed");
            for words in [
                path.to_str().unwrap(),
                "this login was not kept",
                "repair that file, then log in again",
            ] {
                assert!(error.contains(words), "{words:?} is not in: {error}");
            }
            assert!(ended.accounts.is_empty(), "the session never appeared");
            assert!(store.saves.lock().unwrap().is_empty());
            assert!(store.entries.lock().unwrap().is_empty());
            assert_eq!(std::fs::read(&path).unwrap(), b"not an index");

            std::fs::write(&path, good).unwrap();
            let landed = log_in(&mut door, "code-y").await;
            assert_eq!(landed.login_ok.as_deref(), Some("Alice#1234"), "{landed:?}");
            assert_eq!(store.entries.lock().unwrap().len(), 1);
            let index = Index::load(&dir).unwrap();
            let own = index.by_id("uuid-Alice#1234").unwrap().facts_path(&dir);
            assert_ne!(own, theirs);
            assert_eq!(
                Store::open_read_only(&own)
                    .unwrap()
                    .account_uuids()
                    .unwrap(),
                ["uuid-Alice#1234"]
            );
            assert!(!theirs.exists(), "the other account's file is untouched");
            door.finish().await;
        },
    );
}

/// A superseded flow can neither stage nor complete, and its staged
/// tokens do not linger. A component test: a completion superseded by
/// generation has no boundary read (`complete_login`'s return and the
/// staging slot).
#[tokio::test]
async fn a_superseded_login_cannot_complete_and_leaves_no_zombie() {
    let (daemon, credentials, _store_dir, _log_path) = login_daemon();

    let g1 = daemon.begin_auth_flow();
    daemon
        .stage_auth_flow(g1, login_tokens("at-x.Alice#1234", "Alice#1234"))
        .expect("current flow stages");
    // The user restarted the login before the profile landed: the new
    // flow owns the login state from here.
    let g2 = daemon.begin_auth_flow();
    assert!(!daemon.complete_login(g1, "Alice#1234", "u-stale"));
    {
        let s = daemon.shared.lock().unwrap();
        assert!(s.auth.by_id.is_empty(), "no session appeared");
        assert!(s.auth.staging.is_none(), "no staged tokens linger");
        assert_eq!(s.auth.pending, Some(g2), "the new flow is untouched");
        assert!(
            s.auth.flow_result.is_none(),
            "the new flow's result is its own"
        );
    }
    assert!(credentials.saves.lock().unwrap().is_empty());
    // A stale token exchange cannot stage either.
    assert!(
        daemon
            .stage_auth_flow(g1, login_tokens("at-y.Alice#1234", "Alice#1234"))
            .is_none()
    );
}

/// C129 over C24, the login arm: Cloudflare's challenge on the code
/// exchange is no rejected grant. Driven from the browser's callback:
/// the flow fails with words that say Cloudflare answered and that every
/// route is closed (C216), not with Cloudflare's page or a word to log in
/// again; nothing halts, one closure stands over every route, and wire ==
/// journal == one POST.
#[test]
fn a_cloudflare_block_on_the_code_exchange_is_no_rejected_grant() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let challenge = ScriptedResponse {
        method: "POST",
        path: "/token",
        ..ScriptedResponse::cloudflare_403_challenge()
    };
    logged_out(
        Server::Script(vec![challenge]),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let ended = log_in(&mut door, "code-x").await;
        let error = ended.login_error.expect("the login failed");
        assert!(
            error.contains("Cloudflare answered in GGG's place"),
            "{error}"
        );
        assert!(error.contains("every route closed"), "{error}");
        assert!(!error.contains("acq auth"), "{error}");
        assert!(!error.contains("Just a moment"), "{error}");
        let rails = rails_status(&mut door).await;
        assert_eq!(rails.halted, None, "a block is no halt");
        assert!(
            matches!(rails.closures.as_slice(), [closure] if closure.routes.is_empty()),
            "{rails:?}"
        );
        assert_eq!(door.journal_methods(), ["POST"]);
        door.finish().await;
    });
}

/// C216, the login arm: a block on the code exchange is announced among
/// the daemon's errors when it lands, as a closure any answer makes is. A
/// login started while the closure over the token endpoint stands is
/// refused at its start, in the closure's words, nothing sent; once the
/// closure has ended the login goes, and its code exchange, the trial,
/// ends the closure, and the profile follows.
#[test]
fn a_login_is_refused_under_a_closure_and_goes_as_its_trial_after_it() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let challenge = ScriptedResponse {
        method: "POST",
        path: "/token",
        ..ScriptedResponse::cloudflare_403_challenge()
    };
    let script = vec![
        challenge,
        exchange("200 OK", token_body("at-x", "rt-x", "Alice#1234")),
        profile("200 OK", profile_of("Alice#1234")),
    ];
    logged_out(Server::Script(script), &clock, &credentials, &store_dir).run(
        |mut door| async move {
            let ended = log_in(&mut door, "code-x").await;
            assert!(ended.login_error.is_some(), "{ended:?}");
            let logged = dashboard_errors(&mut door).await;
            assert!(
                logged
                    .iter()
                    .any(|e| e.starts_with("CLOSED at ") && e.contains("every route closed")),
                "the exchange's block is announced: {logged:?}"
            );

            let (kind, message) = match door.request(Request::AuthStart {}).await {
                Response::Error { kind, message } => (kind, message),
                other => panic!("a login under the closure started: {other:?}"),
            };
            assert_eq!(kind, ErrorKind::Upstream, "{message}");
            assert!(message.contains("a login cannot start now"), "{message}");
            assert!(message.contains("every route closed"), "{message}");
            assert_eq!(door.journal_methods(), ["POST"], "the refusal sent nothing");

            door.advance(crate::ladder::FLOOR);
            let ended = log_in(&mut door, "code-y").await;
            assert_eq!(ended.login_ok.as_deref(), Some("Alice#1234"), "{ended:?}");
            assert!(rails_status(&mut door).await.closures.is_empty());
            assert_eq!(door.journal_methods(), ["POST", "POST", "GET"]);
            door.finish().await;
        },
    );
}

/// C25, the login arm: a flow a newer login superseded sends nothing.
/// Its callback still lands (the browser was already sent), but its code
/// exchange is turned away before its start: no POST reaches
/// the wire, the newer flow stays pending, and the journal agrees. The
/// account server records any POST that reaches it and holds none (its
/// hold matches no request); the stale end notifies nothing, so the
/// runtime is let settle.
#[test]
fn a_superseded_login_flow_sends_no_code_exchange() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    logged_out(
        Server::Account(("POST", "/never", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let first = authorize(&mut door).await;
        let _second = authorize(&mut door).await;
        let (status, page) = door.browser(&code_callback(&first, "test-user")).await;
        assert_eq!(status, 200, "{page}");
        door.settle().await;

        let waiting = door.await_auth(|_| true).await;
        assert!(waiting.pending, "the newer flow stays pending: {waiting:?}");
        assert_eq!((waiting.login_ok, waiting.login_error), (None, None));
        assert!(!waiting.logged_in);
        assert!(
            door.sent().is_empty(),
            "the superseded flow sent its exchange"
        );
        assert!(door.journal_methods().is_empty());
        door.finish().await;
    });
}

// ---- the callback listener --------------------------------------------

/// The login's bounds race their future against the daemon's clock
/// (`within_on`, C160) as tokio's `timeout` races it: a bound's expiry
/// never waits behind its future's cooperative budget. On the system
/// clock, whose sleep spends that budget, a bound of zero (the expiry
/// forced, C137) over a future that exhausts the budget on every poll and
/// never completes (a receive loop on a channel kept full, as a callback
/// body kept readable or job events kept coming would) expires. A
/// component test of a function: the race itself, on a plain runtime.
#[tokio::test]
async fn a_bound_expires_though_its_future_spends_every_poll_budget() {
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<u32>();
    for message in 0..1_000 {
        sender.send(message).unwrap();
    }
    let busy = async move {
        loop {
            let message = receiver.recv().await.expect("the sender is held");
            sender.send(message).expect("the receiver is held");
        }
    };
    let bounded = tokio::time::timeout(
        HANG,
        crate::ratelimit::within_on(&SystemClock, Duration::ZERO, busy),
    )
    .await
    .expect("the bound expired behind a future that spends its budget");
    assert!(bounded.is_err(), "the busy future never completes");
}

/// A callback connection that sends nothing holds nothing up: with a
/// read bound of an hour, a silent connection and then the browser's
/// redirect on a second connection, `wait_callback` returns the code
/// within the test's guard. Green for one reason: a listener that read
/// its connections one at a time would wait the hour on the silent one,
/// so the redirect could only be answered by a task of its own. A
/// component test: the callback listener's own reads.
#[tokio::test]
async fn a_callback_connection_that_sends_nothing_does_not_block_the_login() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let waiting = tokio::spawn(async move {
        wait_callback(
            listener,
            "st-expected",
            Duration::from_secs(3600),
            Arc::new(SystemClock),
        )
        .await
    });

    let silent = tokio::net::TcpStream::connect(addr).await.unwrap();
    let redirect = format!("http://{addr}{CALLBACK_PATH}?code=code-x&state=st-expected");
    let answered = tokio::time::timeout(HANG, reqwest::get(&redirect))
        .await
        .expect("the redirect was answered while the silent connection was open")
        .unwrap();
    assert!(answered.status().is_success(), "{answered:?}");
    let code = tokio::time::timeout(HANG, waiting)
        .await
        .expect("the flow ended on the redirect")
        .unwrap();
    assert_eq!(code, Ok("code-x".into()));
    drop(silent);
}

/// The read bound's expiry (C137, pinned by forcing it): a connection
/// that has sent nothing when its bound expires is dropped without a
/// response, and the flow waits on; the listener still accepts. Green
/// for one reason: the second connection's EOF, read while the flow's
/// task still runs, is written only by a task that accepted it and
/// dropped it at its own expiry; a connection left in the backlog reads
/// nothing until the listener closes. A component test: the callback
/// listener's own reads.
#[tokio::test]
async fn a_callback_read_past_its_bound_is_dropped_and_the_flow_waits() {
    use tokio::io::AsyncReadExt as _;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let waiting = tokio::spawn(async move {
        wait_callback(
            listener,
            "st-expected",
            Duration::ZERO,
            Arc::new(SystemClock),
        )
        .await
    });

    let mut silent = tokio::net::TcpStream::connect(addr).await.unwrap();
    let mut byte = [0u8; 1];
    let read = tokio::time::timeout(HANG, silent.read(&mut byte))
        .await
        .expect("the daemon closed the silent connection");
    assert_eq!(read.ok(), Some(0), "closed without a response");
    assert!(!waiting.is_finished(), "the flow still waits");

    // The listener is still accepting: a second silent connection is
    // taken and dropped at the zero bound, so it too reads EOF; one left
    // in the backlog would read nothing while the listener stands.
    let mut second = tokio::net::TcpStream::connect(addr).await.unwrap();
    let read = tokio::time::timeout(HANG, second.read(&mut byte))
        .await
        .expect("the daemon accepted and closed the second connection");
    assert_eq!(read.ok(), Some(0), "closed without a response");
    assert!(!waiting.is_finished(), "the flow still waits");
    waiting.abort();
}

/// A denial is reported in the browser's words: a redirect with the
/// flow's state and `error=access_denied` ends the flow failed, its
/// result carrying the error as OAuth's code and a word on what to do,
/// never "state mismatch"; the browser reads a page that says so. The
/// free-text description is text received, and these words reach the
/// log, so it is not carried.
#[test]
fn a_denied_login_is_reported_in_the_browsers_words() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    logged_out(Server::None, &clock, &credentials, &store_dir).run(|mut door| async move {
        let url = authorize(&mut door).await;
        let (status, page) = door.browser(&denied_callback(&url)).await;
        assert_eq!(status, 200);
        assert!(page.contains("denied in the browser"), "{page}");
        assert!(page.contains("start the login again"), "{page}");
        names_no_frontend(&page);

        let ended = door.await_auth(|answer| !answer.pending).await;
        assert!(!ended.logged_in);
        assert_eq!(ended.login_ok, None);
        let error = ended.login_error.expect("the flow failed");
        assert!(error.contains("denied in the browser"), "{error}");
        assert!(error.contains("access_denied"), "{error}");
        assert!(!error.contains("The user denied"), "{error}");
        assert!(error.ends_with("start the login again"), "{error}");
        assert!(!error.contains("acq auth"), "{error}");
        assert!(!error.contains("state mismatch"), "{error}");
        door.finish().await;
    });
}

/// Any other error is said as what it is, on the page and in the flow's
/// result alike: the authorization did not complete, with OAuth's code
/// for it, or that the code is none of OAuth's; never that the login was
/// denied, and never the text received.
#[test]
fn an_authorization_error_that_is_no_denial_is_not_called_one() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    logged_out(Server::None, &clock, &credentials, &store_dir).run(|mut door| async move {
        for (error, said) in [
            ("server_error", "(server_error)"),
            ("temporarily_unavailable", "(temporarily_unavailable)"),
            ("<b>odd</b>", "(an error code outside OAuth's)"),
        ] {
            let url = authorize(&mut door).await;
            let (status, page) = door.browser(&error_callback(&url, error)).await;
            assert_eq!(status, 200);
            assert!(page.contains("start the login again"), "{page}");
            names_no_frontend(&page);
            let ended = door.await_auth(|answer| !answer.pending).await;
            let failure = ended.login_error.expect("the flow failed");
            assert!(failure.ends_with("start the login again"), "{failure}");
            for words in [&page, &failure] {
                assert!(words.contains("authorization did not complete"), "{words}");
                assert!(words.contains(said), "{words}");
                assert!(!words.contains("denied"), "{words}");
                assert!(!words.contains("odd"), "{words}");
            }
        }
        door.finish().await;
    });
}

/// A request on the callback path without the flow's state is answered
/// 400 and ignored: the flow waits, and the browser's own redirect then
/// completes the login. So is one with the state and neither a code nor
/// an error. A local process that finds the port can neither end the
/// flow nor take the code.
#[test]
fn a_callback_with_another_state_is_answered_and_the_login_waits() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    logged_out(Server::Mock, &clock, &credentials, &store_dir).run(|mut door| async move {
        let url = authorize(&mut door).await;
        for stray in stray_callbacks(&url) {
            let (status, page) = door.browser(&stray).await;
            assert_eq!(status, 400, "{stray}");
            assert!(page.contains("still waiting"), "{page}");
            names_no_frontend(&page);
            let waiting = door.await_auth(|_| true).await;
            assert!(waiting.pending, "the flow still waits after {stray}");
            assert!(!waiting.logged_in, "{stray}");
            assert_eq!(
                (waiting.login_ok, waiting.login_error),
                (None, None),
                "{stray}"
            );
        }

        // The mock approves as its own user: its 302 followed to the
        // daemon's callback.
        let approve = url.replacen("/authorize?", "/approve?", 1);
        let (status, page) = door.browser(&approve).await;
        assert_eq!(status, 200, "{page}");
        let ended = door.await_auth(|answer| !answer.pending).await;
        assert!(ended.logged_in, "{ended:?}");
        assert_eq!(ended.login_ok.as_deref(), Some(mockggg::USERNAME));
        door.finish().await;
    });
}

/// C137, the browser wait's expiry forced: a daemon whose `login_within`
/// is zero fails the flow before any redirect, its result saying the
/// browser did not complete the login within the bound and to run the
/// login again, and the flow is no longer pending.
#[test]
fn an_expired_browser_wait_fails_the_flow_with_its_words() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    logged_out(Server::None, &clock, &credentials, &store_dir)
        .login_within(Duration::ZERO)
        .run(|mut door| async move {
            authorize(&mut door).await;
            let ended = door.await_auth(|answer| !answer.pending).await;
            assert!(!ended.logged_in);
            assert_eq!(ended.login_ok, None);
            let error = ended.login_error.expect("the flow failed");
            assert!(
                error.contains("the browser did not complete the login within 0 s"),
                "{error}"
            );
            assert!(error.contains("start the login again"), "{error}");
            door.finish().await;
        });
}

/// C131, the login arm: a code exchange answered 200 with its tokens but
/// no rate-limit header at all installs them, and the login completes
/// on them; the exchange stays a journaled protocol failure. What the
/// session holds is read where a frontend meets it: the keyring entry the
/// login saved (C135, the access token beside the refresh token).
#[test]
fn a_headerless_code_exchange_2xx_installs_its_tokens() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let store = credentials.clone();
    let parking = clock.clone();
    let grant = ScriptedResponse {
        headers: String::new(),
        ..exchange("200 OK", token_body("at-new", "rt-rotated", "test-user"))
    };
    let script = vec![grant, profile("200 OK", profile_of("test-user"))];
    logged_out(Server::Script(script), &clock, &credentials, &store_dir).run(
        |mut door| async move {
            let ended = log_in(&mut door, "code-x").await;
            assert_eq!(
                (
                    ended.logged_in,
                    ended.login_ok.as_deref(),
                    ended.login_error.as_deref()
                ),
                (true, Some("test-user"), None)
            );
            assert_eq!(
                accounts(&ended),
                [("test-user".to_string(), "ok".to_string())]
            );
            assert_eq!(
                saved_refresh_tokens(&store.saves.lock().unwrap())
                    .iter()
                    .map(|(_, token, user)| (token.as_str(), user.as_str()))
                    .collect::<Vec<_>>(),
                [("rt-rotated", TEST_ID)]
            );
            let saved = store.entries.lock().unwrap()[TEST_ID].clone();
            let entry =
                auth::KeyringEntry::read(&saved.as_str().into(), TEST_ID, parking.wall()).own();
            assert_eq!(
                entry
                    .access_token
                    .as_ref()
                    .map(auth::Secret::exposed_for_test),
                Some("at-new")
            );
            let sends = door.journal();
            assert_eq!(sends[0]["method"], "POST");
            assert_eq!(sends[0]["ok"], false, "{}", sends[0]);
            door.finish().await;
        },
    );
}

/// C47 with C134, the login arm: a code exchange whose `expires_in` no
/// clock can add fails the login as the provider's error, stages and
/// saves nothing, gives back its count for the exit's drain, and leaves
/// the daemon answering: a sum that panicked under `shared` in the
/// exchange's task would wedge the daemon. The count given back is read
/// at the exit: a stop leaves before the drain's bound on the clock,
/// which a pending exchange would hold (C133); that the daemon still
/// answers is every request after the failure.
#[test]
fn an_out_of_range_expires_in_is_a_token_error() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let store = credentials.clone();
    let parking = clock.clone();
    let grant = exchange(
        "200 OK",
        json!({
            "access_token": "at-huge",
            "refresh_token": "rt-huge",
            "expires_in": u64::MAX,
            "username": "test-user",
        })
        .to_string(),
    );
    logged_out(
        Server::Script(vec![grant]),
        &clock,
        &credentials,
        &store_dir,
    )
    .exit_bound(HELD)
    .life(IDLE_SHUTDOWN)
    .run(|mut door| async move {
        let clock = parking;
        let ended = log_in(&mut door, "code-x").await;
        assert_eq!((ended.logged_in, ended.login_ok.as_deref()), (false, None));
        let error = ended.login_error.expect("the login failed");
        assert!(error.contains("token exchange failed"), "{error}");
        assert!(error.contains("lifetime"), "{error}");
        assert!(
            !error.contains("at-huge") && !error.contains("rt-huge"),
            "{error}"
        );
        assert!(store.saves.lock().unwrap().is_empty(), "nothing saved");
        assert_eq!(door.journal_methods(), ["POST"], "one POST");

        let stopped = clock.now();
        door.stop();
        door.await_leave().await;
        let drained = clock.now() - stopped;
        assert!(
            drained < HELD,
            "a clean drain leaves before its bound: {drained:?}"
        );
        door.finish().await;
    });
}

/// C144 (a staged login token serves the login's own profile job alone):
/// in the window between the token exchange and the login's
/// completion, a client's `profile` job for the account being logged in
/// sends on the account's session — a refresh, then its GET with the
/// session's token — never with the staged token, and writes nothing of
/// the login's. A client's profile job for an account with no session
/// fails `not_logged_in` and sends nothing. The login's own profile job,
/// submitted after, carries the staged token. One whose slot a newer
/// login took fails `not_logged_in` in its own words and sends nothing:
/// it names no account (C210), so it is never sent on the sole session
/// that is live beside it. A component test: the
/// window it pins is the same account's (the client's profile job for
/// the account whose token is staged), and a client job for that account
/// through the door would wait behind the held login profile on its
/// scheduling key; a boundary twin needs an interleaving the door does
/// not draw.
#[tokio::test]
async fn c144_a_client_profile_job_in_the_staging_window_never_gets_the_staged_token() {
    let (transport, record) = account_transport(("GET", "/never", 0));
    let sent_log = record.sent;
    let (mut daemon, log_path) =
        test_daemon(Boundary::Function, transport, Arc::new(ParkingClock::new()));
    logged_in(&mut daemon);
    let dispatcher = tokio::spawn(daemon.clone().dispatcher());

    let generation = daemon.begin_auth_flow();
    daemon
        .stage_auth_flow(generation, login_tokens("at-staged", "test-user"))
        .expect("current flow stages");
    let staged = |daemon: &Daemon| {
        daemon
            .shared
            .lock()
            .unwrap()
            .auth
            .staging
            .as_ref()
            .map(|st| st.username.clone())
    };
    assert_eq!(staged(&daemon).as_deref(), Some("test-user"));

    let client = daemon
        .submit(
            "profile".into(),
            json!({}),
            0,
            "cli:1".into(),
            Some(TEST_ID.into()),
        )
        .unwrap();
    let (info, outcome) = wait_terminal(&daemon, client).await;
    assert_eq!(info.state, JobState::Done, "{outcome:?}");
    assert_eq!(
        sent_log.lock().unwrap().as_slice(),
        [sent("test-user", "POST"), sent("test-user", "GET")],
        "the client's fetch ran on the session: its refresh, then its GET"
    );
    {
        let s = daemon.shared.lock().unwrap();
        let staging = s.auth.staging.as_ref().expect("the login is still staged");
        assert_eq!(
            staging.profile_job, None,
            "the client's job was not the login's"
        );
        assert_eq!(
            s.auth.pending,
            Some(generation),
            "the login is still pending"
        );
    }

    // An account with no session: the staged slot is not its fallback.
    let generation_carol = daemon.begin_auth_flow();
    daemon
        .stage_auth_flow(generation_carol, login_tokens("at-staged", "carol"))
        .expect("current flow stages");
    let carol = daemon
        .submit(
            "profile".into(),
            json!({}),
            0,
            "cli:1".into(),
            Some("carol".into()),
        )
        .unwrap();
    let (info, outcome) = wait_terminal(&daemon, carol).await;
    assert_eq!(info.state, JobState::Failed, "{outcome:?}");
    assert_eq!(
        sent_log.lock().unwrap().len(),
        2,
        "nothing was sent for carol"
    );

    // The login's own profile job carries the staged token.
    let login = daemon
        .submit_login_profile(generation_carol, "carol")
        .unwrap();
    let (info, outcome) = wait_terminal(&daemon, login).await;
    assert_eq!(info.state, JobState::Done, "{outcome:?}");
    assert_eq!(
        sent_log.lock().unwrap().last(),
        Some(&sent("staged", "GET")),
        "the login's own fetch sent with the staged token"
    );

    // A newer login takes the slot before carol's next profile job is
    // marked on it: that job is a login's that no staged token serves.
    let generation_dave = daemon.begin_auth_flow();
    daemon
        .stage_auth_flow(generation_dave, login_tokens("at-dave", "dave"))
        .expect("the newer flow stages");
    let sent_before = sent_log.lock().unwrap().len();
    let stale = daemon
        .submit_login_profile(generation_carol, "carol")
        .unwrap();
    let (info, outcome) = wait_terminal(&daemon, stale).await;
    assert_eq!(info.state, JobState::Failed, "{outcome:?}");
    let Outcome::Failure { error, kind, .. } = &outcome else {
        panic!("the superseded login's fetch has a failure outcome: {outcome:?}")
    };
    assert_eq!(*kind, Some(FailureKind::NotLoggedIn), "{error}");
    assert!(
        error.contains("a newer login took its place"),
        "the failure says why: {error}"
    );
    assert_eq!(
        sent_log.lock().unwrap().len(),
        sent_before,
        "nothing was sent for it, on the sole session or any other"
    );
    finish_harness(dispatcher, &log_path);
}

// ---- C144: every credential-store result reaches the caller ----------

/// The keyring family's door: `store` holding `test-user`'s entry
/// `rt-old`, and an account index in `store_dir` that knows `test-user`
/// as `uuid-test-user` (the account server's uuid for it), persisted;
/// the session live when `live`, else none.
fn keyring_door(
    server: Server,
    store: &Arc<RecordingCredentialStore>,
    store_dir: &std::path::Path,
    live: bool,
) -> DoorBuilder {
    store
        .entries
        .lock()
        .unwrap()
        .insert(TEST_ID.into(), own_secret(TEST_ID, "rt-old"));
    Index::load(store_dir)
        .unwrap()
        .record_login("test-user", TEST_ID, true, 1)
        .unwrap();
    let sessions = if live {
        logged_in_sessions()
    } else {
        Sessions::default()
    };
    Door::open(server, Arc::new(ParkingClock::new()), store.clone())
        .sessions(sessions)
        .store_dir(store_dir.to_path_buf())
}

/// `AuthLogout` of `account` (the sole session's when `None`), as the
/// CLI sends it.
async fn logout(door: &mut Door, account: Option<&str>) -> Response {
    door.request(Request::AuthLogout {
        account: account.map(str::to_string),
    })
    .await
}

/// Whether the index on disk marks `account` persisted.
fn persisted(store_dir: &std::path::Path, account: &str) -> bool {
    entry_named(&Index::load(store_dir).unwrap(), account)
        .expect("the account is indexed")
        .persisted
}

/// C144: a logout whose keyring clear fails answers that on the wire —
/// `internal`, in words that say the session was dropped and the entry
/// was not, and the request that tries again — never success. The index
/// marks the account not persisted either way, so no later start restores
/// the session; the retry, a logout of the now not-live account, clears
/// the entry once the keyring works.
#[test]
fn c144_a_logout_whose_keyring_clear_fails_says_so_on_the_wire() {
    let store = Arc::new(RecordingCredentialStore::failing(
        "clear",
        "keychain locked",
    ));
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let credentials = store.clone();
    keyring_door(Server::None, &store, &store_dir, true).run(|mut door| async move {
        let answer = logout(&mut door, None).await;
        let Response::Error { kind, message } = &answer else {
            panic!("the failed clear is the answer: {answer:?}");
        };
        assert_eq!(*kind, ErrorKind::Internal);
        for fact in [
            "logged out test-user (session dropped, not restored at start), but",
            "its keyring entry could not be cleared: keychain locked",
            "`acq auth logout --account uuid-test-user` tries again",
        ] {
            assert!(message.contains(fact), "{fact:?} in {message}");
        }
        let after = door.await_auth(|_| true).await;
        assert!(
            !after.logged_in && after.accounts.is_empty(),
            "the session is dropped: {after:?}"
        );
        assert!(!persisted(&dir, "test-user"));
        assert!(credentials.entries.lock().unwrap().contains_key(TEST_ID));

        // The keyring works again: the retry reaches the entry.
        *credentials.fail_clear.lock().unwrap() = None;
        let retry = logout(&mut door, Some(TEST_ID)).await;
        assert!(
            matches!(
                retry,
                Response::Ack {
                    keyring: Some(KeyringOutcome::Cleared)
                }
            ),
            "{retry:?}"
        );
        assert!(credentials.entries.lock().unwrap().is_empty());
        door.finish().await;
    });
}

/// C144: a logout whose clear works is acknowledged with the keyring's
/// outcome as data (no frontend reads it from a sentence), and the entry
/// is gone. The same where the logout is the first thing asked of a daemon
/// that restores the session from the keyring, as one started for it does:
/// the restored grant, with no access token beside it, is dropped and
/// nothing is sent.
#[test]
fn a_logout_clears_the_keyring_entry_and_acks() {
    for restored in [false, true] {
        let store = Arc::new(RecordingCredentialStore::default());
        let store_dir = TestPath::dir();
        let credentials = store.clone();
        let mut door = keyring_door(Server::None, &store, &store_dir, !restored);
        if restored {
            door = door.restore();
        }
        door.run(|mut door| async move {
            let answer = logout(&mut door, restored.then_some(TEST_ID)).await;
            assert!(
                matches!(
                    answer,
                    Response::Ack {
                        keyring: Some(KeyringOutcome::Cleared)
                    }
                ),
                "restored {restored}: {answer:?}"
            );
            assert!(credentials.entries.lock().unwrap().is_empty());
            assert_eq!(credentials.cleared.lock().unwrap().as_slice(), [TEST_ID]);
            let log = door.log_text();
            assert!(
                log.contains("logged out test-user (keyring entry cleared)"),
                "restored {restored}: a live session was ended: {log}"
            );
            assert!(door.journal().is_empty(), "restored {restored}");
            door.finish().await;
        });
    }
}

/// C144: a logout of an account with no live session clears the entry
/// whether or not the index marks it persisted — a failed save or a failed logout clear leaves an
/// entry the mark does not show — and a failed clear is the answer,
/// never "cleared". What its log says of each clear is the component
/// case beside this one.
#[test]
fn c144_a_logout_with_no_session_clears_an_unmarked_entry_and_reports_a_failed_clear() {
    let store = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let credentials = store.clone();
    let door = keyring_door(Server::None, &store, &store_dir, false);
    Index::load(&store_dir)
        .unwrap()
        .mark_not_persisted(TEST_ID, "test-user")
        .unwrap();
    door.run(|mut door| async move {
        let answer = logout(&mut door, Some(TEST_ID)).await;
        assert!(
            matches!(
                answer,
                Response::Ack {
                    keyring: Some(KeyringOutcome::Cleared)
                }
            ),
            "{answer:?}"
        );
        assert!(
            credentials.entries.lock().unwrap().is_empty(),
            "an unmarked entry is cleared"
        );

        credentials
            .entries
            .lock()
            .unwrap()
            .insert(TEST_ID.into(), own_secret(TEST_ID, "rt-old"));
        *credentials.fail_clear.lock().unwrap() = Some("keychain locked".into());
        let answer = logout(&mut door, Some(TEST_ID)).await;
        let Response::Error { kind, message } = &answer else {
            panic!("the failed clear is the answer: {answer:?}");
        };
        assert_eq!(*kind, ErrorKind::Internal);
        assert!(
            message.contains("its keyring entry could not be cleared: keychain locked"),
            "{message}"
        );
        door.finish().await;
    });
}

/// C144, the log's half of the logout above: only the clear
/// that worked is logged as cleared. A component test: the daemon log has
/// no boundary surface (the door reads no log).
#[tokio::test]
async fn c144_a_logout_logs_only_the_clear_that_worked_as_cleared() {
    let (daemon, store, dir, log_path) = login_daemon();
    store
        .entries
        .lock()
        .unwrap()
        .insert(TEST_ID.into(), own_secret(TEST_ID, "rt-old"));
    Index::load(&dir)
        .unwrap()
        .record_login("test-user", TEST_ID, false, 1)
        .unwrap();

    daemon.logout(Some(TEST_ID), false).unwrap();
    store
        .entries
        .lock()
        .unwrap()
        .insert(TEST_ID.into(), own_secret(TEST_ID, "rt-old"));
    *store.fail_clear.lock().unwrap() = Some("keychain locked".into());
    daemon.logout(Some(TEST_ID), false).unwrap_err();
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert_eq!(
        log.matches("test-user had no session (keyring entry cleared)")
            .count(),
        1,
        "only the clear that worked is logged as cleared:\n{log}"
    );

    // a forget is headed so only where the account left the list
    daemon.logout(Some(TEST_ID), true).unwrap_err();
    *store.fail_clear.lock().unwrap() = None;
    let forgot = || {
        let log = std::fs::read_to_string(&log_path).unwrap();
        log.matches("forgot test-user").count()
    };
    assert_eq!(forgot(), 0);
    daemon.logout(Some(TEST_ID), true).unwrap();
    assert_eq!(forgot(), 1);
}

/// `AuthForget` of `account`, as `acq accounts forget` sends it.
async fn forget(door: &mut Door, account: &str) -> Response {
    door.request(Request::AuthForget {
        account: account.into(),
    })
    .await
}

/// The ids the index on disk lists.
fn listed(store_dir: &std::path::Path) -> Vec<String> {
    let index = Index::load(store_dir).unwrap();
    let ids = index.entries().iter().map(|e| e.uuid.clone().unwrap());
    ids.collect()
}

/// C237 (a person forgets an account): an account is logged out and taken
/// off the index, its session live or not, and the id asked again is
/// `unknown_account` while the index lists another and `not_logged_in`
/// once it lists none. A clear the keyring refused is the answer, and the
/// account stays listed, not persisted, for the retry the answer names. An
/// index that cannot be written is the answer too, which claims neither
/// that the account is listed nor that it is not. With the keyring off
/// nothing is cleared, and the account is taken off the index all the same.
/// The dead-grant mark of an account taken off goes with it, a session
/// dropped or none, and stands while the account stays listed.
#[test]
fn c237_a_forget_logs_the_account_out_and_takes_it_off_the_index() {
    let store = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let credentials = store.clone();
    // the one with no session carries a mark an earlier daemon left
    let rails_file = TestPath::file("c237-rails.json");
    let marked = acquisition_store::world::RailsState {
        refresh_failed_by_id: HashMap::from([("u-other".into(), "rejected".into())]),
        ..Default::default()
    };
    marked.write(&rails_file).unwrap();
    let door = keyring_door(Server::None, &store, &store_dir, true).rails(RailsConfig {
        state_path: Some(rails_file.to_path_buf()),
        ..RailsConfig::default()
    });
    let mut index = Index::load(&dir).unwrap();
    index.record_login("Other#1", "u-other", true, 2).unwrap();
    let entries = &store.entries;
    let secret = own_secret("u-other", "rt-other");
    entries.lock().unwrap().insert("u-other".into(), secret);
    door.run(|mut door| async move {
        let cleared = |answer: &Response| {
            let keyring = Some(KeyringOutcome::Cleared);
            matches!(answer, Response::Ack { keyring: said } if *said == keyring)
        };
        let kind = |answer: &Response| match answer {
            Response::Error { kind, .. } => Some(*kind),
            _ => None,
        };
        let saved = || {
            let entries = credentials.entries.lock().unwrap();
            entries.keys().cloned().collect::<Vec<String>>()
        };

        // the one with a live session
        let answer = forget(&mut door, TEST_ID).await;
        assert!(cleared(&answer), "{answer:?}");
        assert_eq!(listed(&dir), ["u-other"]);
        assert_eq!(saved(), ["u-other"]);
        let after = door.await_auth(|_| true).await;
        assert!(!after.logged_in && after.accounts.is_empty(), "{after:?}");
        let again = forget(&mut door, TEST_ID).await;
        assert_eq!(kind(&again), Some(ErrorKind::UnknownAccount), "{again:?}");

        // the one with none, its clear refused, then worked
        *credentials.fail_clear.lock().unwrap() = Some("keychain locked".into());
        let answer = forget(&mut door, "u-other").await;
        let Response::Error { kind: of, message } = &answer else {
            panic!("the refused clear is the answer: {answer:?}");
        };
        assert_eq!(*of, ErrorKind::Internal);
        assert_eq!(
            message,
            "Other#1 had no session (not restored at start), but its keyring entry could not be cleared: keychain locked, so it is still listed; `acq accounts forget --account u-other` tries again"
        );
        assert_eq!(listed(&dir), ["u-other"]);
        assert_eq!(saved(), ["u-other"]);
        assert!(!persisted(&dir, "Other#1"));
        let mark = rails_status(&mut door).await.refresh_failed;
        assert_eq!(mark.as_deref(), Some("u-other: rejected"));
        *credentials.fail_clear.lock().unwrap() = None;
        let answer = forget(&mut door, "u-other").await;
        assert!(cleared(&answer), "{answer:?}");
        assert_eq!(rails_status(&mut door).await.refresh_failed, None);
        assert_eq!((listed(&dir).len(), saved().len()), (0, 0));
        let again = forget(&mut door, "u-other").await;
        assert_eq!(kind(&again), Some(ErrorKind::NotLoggedIn), "{again:?}");

        // an index that cannot be written, and then the keyring off
        let mut index = Index::load(&dir).unwrap();
        index.record_login("test-user", TEST_ID, true, 3).unwrap();
        #[cfg(unix)]
        {
            let frozen = freeze(&dir);
            let answer = forget(&mut door, TEST_ID).await;
            drop(frozen);
            let Response::Error { kind: of, message } = &answer else {
                panic!("the unwritten index is the answer: {answer:?}");
            };
            assert_eq!(*of, ErrorKind::Internal);
            assert!(
                message.starts_with("test-user had no session (keyring entry cleared), but the account index could not be written ("),
                "{message}"
            );
            assert!(
                message.ends_with("), so a start may still try to restore it, and `acq accounts` shows whether it is still listed; if it is, `acq accounts forget --account uuid-test-user` tries again"),
                "{message}"
            );
            assert_eq!(listed(&dir), [TEST_ID]);
        }
        *credentials.keyring_off.lock().unwrap() = Some("disabled by ACQ_NO_KEYRING".into());
        let answer = forget(&mut door, TEST_ID).await;
        let off = Some(KeyringOutcome::Off);
        assert!(
            matches!(&answer, Response::Ack { keyring } if *keyring == off),
            "{answer:?}"
        );
        assert!(listed(&dir).is_empty());
        door.finish().await;
    });
}

/// C224 (a keyring entry is filed under its account's id): an entry read
/// under an account's id restores only where it names that id. One that
/// names another id, one that names none, a bare refresh token and a
/// secret that is no object each restore nothing, and the log says the
/// entry filed for the account does not name it; the account logs in
/// again, and its login saves over the entry. A component test:
/// `restore_sessions` as a function, over a directory and a store.
#[test]
fn c224_an_entry_that_does_not_name_its_account_restores_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    {
        let mut index = Index::load(&dir).unwrap();
        for (at, (name, id)) in [
            ("A#1", "u-a"),
            ("B#2", "u-b"),
            ("C#3", "u-c"),
            ("D#4", "u-d"),
            ("E#5", "u-e"),
        ]
        .into_iter()
        .enumerate()
        {
            index.record_login(name, id, true, at as i64).unwrap();
        }
    }
    let store = RecordingCredentialStore::default();
    {
        let mut entries = store.entries.lock().unwrap();
        entries.insert("u-a".into(), own_secret("u-z", "rt-a"));
        entries.insert("u-b".into(), json!({ "refresh_token": "rt-b" }).to_string());
        entries.insert("u-c".into(), "rt-c".into());
        entries.insert("u-d".into(), "42".into());
        entries.insert("u-e".into(), own_secret("u-e", "rt-e"));
    }
    let mut log = Vec::new();
    let sessions =
        start::restore_sessions(&store, "acq-mock", &dir, None, SystemTime::now(), &mut log);
    let log = log.join("\n");
    assert_eq!(
        ["u-a", "u-b", "u-c", "u-d", "u-e"].map(|id| sessions.find(id).is_some()),
        [false, false, false, false, true],
        "{log}"
    );
    assert_eq!(
        sessions
            .find("u-e")
            .unwrap()
            .refresh_token
            .as_ref()
            .map(auth::Secret::exposed_for_test),
        Some("rt-e")
    );
    for name in ["A#1", "B#2", "C#3", "D#4"] {
        assert!(
            log.contains(&format!(
                "the keyring entry filed for {name} does not name {name}, so its session is not restored: log in again (`acq auth`)"
            )),
            "{name}: {log}"
        );
    }
    assert_eq!(sessions.keyring, "ok", "the keyring itself answered");
}

/// C224 (a keyring entry is filed under its account's id): an earlier
/// build's world, whose index marks two accounts persisted, one entry
/// naming its keyring items (`keyring_names`) and one not, and whose
/// keyring holds a bare refresh token under each username. The start
/// reads under each id, finds nothing, restores neither, and the store
/// records no save and no clear: an item filed under a name is never
/// read, moved or deleted. A login of one then saves under its id, the
/// item under its name still stands beside it, and the index the login
/// writes holds no name.
#[test]
fn c224_an_earlier_builds_world_restores_nothing_and_leaves_its_items_under_names() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    std::fs::write(
        acquisition_store::index_path(&store_dir),
        json!({ "accounts": [
            { "username": "Old#1", "last_login": 2, "persisted": true,
              "uuid": "uuid-Old#1", "keyring_names": ["Old#1"] },
            { "username": "Bare#2", "last_login": 1, "persisted": true,
              "uuid": "uuid-Bare#2" },
        ] })
        .to_string(),
    )
    .unwrap();
    {
        let mut entries = credentials.entries.lock().unwrap();
        entries.insert("Old#1".into(), "rt-old1".into());
        entries.insert("Bare#2".into(), "rt-old2".into());
    }
    let (store, dir) = (credentials.clone(), store_dir.to_path_buf());
    logged_out(
        Server::Account(("GET", "/never", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .restore()
    .run(|mut door| async move {
        let restored = door.await_auth(|_| true).await;
        assert!(
            !restored.logged_in && restored.accounts.is_empty(),
            "{restored:?}"
        );
        assert!(store.saves.lock().unwrap().is_empty());
        assert!(store.cleared.lock().unwrap().is_empty());

        let landed = log_in(&mut door, "Old#1").await;
        assert_eq!(landed.login_ok.as_deref(), Some("Old#1"), "{landed:?}");
        let entries = store.entries.lock().unwrap().clone();
        let mut keys: Vec<&str> = entries.keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(keys, ["Bare#2", "Old#1", "uuid-Old#1"]);
        assert_eq!(
            entries["Old#1"], "rt-old1",
            "the item under the name stands"
        );
        assert_eq!(
            own_entry(&entries["uuid-Old#1"], "uuid-Old#1").refresh_token,
            "rt-Old#1"
        );
        assert!(store.cleared.lock().unwrap().is_empty());
        let text = std::fs::read_to_string(acquisition_store::index_path(&dir)).unwrap();
        assert!(!text.contains("keyring_name"), "{text}");
        door.finish().await;
    });
}

/// C144: restore reads through the credential store, so a load
/// that fails reaches the keyring status `auth status` reports and the
/// log, and the account is not restored; an entry the store holds comes
/// back as a session; an entry it lacks is logged. A component test:
/// `restore_sessions` as a function, over a directory and a store.
#[test]
fn c144_restore_reads_through_the_credential_store_and_reports_a_failed_load() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    {
        let mut index = Index::load(&dir).unwrap();
        index.record_login("alice", "u-a", true, 2).unwrap();
        index.record_login("bob", "u-b", true, 1).unwrap();
    }

    let store = RecordingCredentialStore::default();
    store
        .entries
        .lock()
        .unwrap()
        .insert("u-a".into(), own_secret("u-a", "rt-a"));
    let mut log = Vec::new();
    let sessions =
        start::restore_sessions(&store, "acq-mock", &dir, None, SystemTime::now(), &mut log);
    assert_eq!(sessions.keyring, "ok");
    assert_eq!(
        sessions
            .find("u-a")
            .unwrap()
            .refresh_token
            .as_ref()
            .map(auth::Secret::exposed_for_test),
        Some("rt-a")
    );
    assert!(sessions.find("u-b").is_none());
    let log = log.join("\n");
    assert!(
        log.contains("index lists bob as persisted but the keyring has no entry"),
        "{log}"
    );

    let failing = RecordingCredentialStore::failing("load", "keychain locked");
    let mut log = Vec::new();
    let sessions = start::restore_sessions(
        &failing,
        "acq-mock",
        &dir,
        None,
        SystemTime::now(),
        &mut log,
    );
    assert!(sessions.by_id.is_empty());
    assert_eq!(sessions.keyring, "unavailable: keychain locked");
    let log = log.join("\n");
    assert!(
        log.contains("keyring read for alice failed: keychain locked"),
        "{log}"
    );
    // A failure dropped would read as a missing entry, the keyring healthy.
    assert!(!log.contains("has no entry"), "{log}");
}

/// A login of `user` staged to the point its profile's uuid lands: the
/// flow begun, the tokens in the staging slot. Returns the generation.
fn staged_login(daemon: &Daemon, user: &str) -> u64 {
    let generation = daemon.begin_auth_flow();
    daemon
        .stage_auth_flow(generation, login_tokens(&format!("at-x.{user}"), user))
        .expect("current flow stages");
    generation
}

/// C144 (the daemon reports no success it did not earn): a login's
/// finalisation as a recovery scenario. The login completes with the
/// index directory unwritable: the index cannot hold the name, so the
/// persist saves nothing (the index knows a name before the keyring
/// does), the flow fails in words naming the index, no credential exists
/// under the name, and a restore over the directory afterwards — the
/// restart — finds no session and reports the keyring healthy. No entry
/// is saved at all, so none is cleared back, which the assertion on the
/// store's cleared list pins. A component test: the
/// freeze must fall between the profile's write and the landing, a point
/// no request reaches.
#[cfg(unix)]
#[tokio::test]
async fn c144_a_login_finalised_under_an_unwritable_index_leaves_nothing_to_restore() {
    let (daemon, credentials, store_dir, _log_path) = login_daemon();
    let generation = staged_login(&daemon, "Alice#1");
    let frozen = freeze(&store_dir);
    assert!(
        !daemon.complete_login(generation, "Alice#1", "u-a"),
        "the login does not complete"
    );
    drop(frozen);
    let flow = daemon.shared.lock().unwrap().auth.flow_result.clone();
    let error = match flow {
        Some(Err(error)) => error,
        other => panic!("the flow failed: {other:?}"),
    };
    assert!(
        error.contains("could not record the login in the account index"),
        "{error}"
    );
    assert!(
        credentials.entries.lock().unwrap().is_empty(),
        "no credential under a name the index could not hold"
    );
    assert!(
        credentials.cleared.lock().unwrap().is_empty(),
        "nothing was saved, so nothing had to be cleared back"
    );
    assert!(
        daemon.shared.lock().unwrap().auth.by_id.is_empty(),
        "no session registered"
    );

    // The restart: a restore over the thawed directory.
    let mut log = Vec::new();
    let sessions = start::restore_sessions(
        &*credentials,
        daemon.provider.keyring_service,
        &store_dir,
        None,
        std::time::SystemTime::now(),
        &mut log,
    );
    assert!(
        sessions.by_id.is_empty(),
        "nothing to restore: {}",
        log.join("\n")
    );
    assert_eq!(sessions.keyring, "ok");
}

/// C144 (a failed save clears the entry it would have replaced): a
/// re-login goes through the persist
/// a refresh uses, so a re-login whose save fails clears the previous
/// login's entry instead of leaving it behind while the index says the
/// account is not persisted; the session's keyring word says why.
#[test]
fn c144_a_re_login_whose_save_fails_clears_the_previous_entry() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    Index::load(&store_dir)
        .unwrap()
        .record_login("Alice#1", "uuid-Alice#1", true, 1)
        .unwrap();
    credentials.entries.lock().unwrap().insert(
        "uuid-Alice#1".into(),
        own_secret("uuid-Alice#1", "rt-previous"),
    );
    *credentials.fail_save.lock().unwrap() = Some("keychain locked".into());
    let dir = store_dir.to_path_buf();
    let store = credentials.clone();
    logged_out(
        Server::Account(("GET", "/never", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let landed = log_in(&mut door, "Alice#1").await;
        assert_eq!(landed.login_ok.as_deref(), Some("Alice#1"), "{landed:?}");
        assert!(
            store.entries.lock().unwrap().is_empty(),
            "the previous login's entry is cleared"
        );
        assert_eq!(store.cleared.lock().unwrap().as_slice(), ["uuid-Alice#1"]);
        assert!(!persisted(&dir, "Alice#1"));
        assert_eq!(
            accounts(&landed),
            [(
                "Alice#1".to_string(),
                "unavailable: keychain locked".to_string()
            )]
        );
        door.finish().await;
    });
}

/// C224 (a keyring entry is filed under its account's id): a re-login
/// under a renamed username moves the uuid's index entry to the new name
/// and saves over the entry under the id, clearing nothing. The index
/// knows the uuid the account server answers for the new name.
/// C201 (the history is kept state): the login's profile, which carries
/// that uuid, lands in the facts file the account had under its old
/// name, and no file is made for the new name.
#[test]
fn c224_a_re_login_under_a_renamed_username_saves_under_its_id() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    Index::load(&store_dir)
        .unwrap()
        .record_login("Old#1", "uuid-New#1", true, 1)
        .unwrap();
    let old = acquisition_store::index::account_path(&store_dir, "Old#1");
    FactsWriter::open(&old)
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "uuid-New#1", "name": "Old#1" }),
            1,
        )
        .unwrap();
    credentials
        .entries
        .lock()
        .unwrap()
        .insert("uuid-New#1".into(), own_secret("uuid-New#1", "rt-old"));
    let dir = store_dir.to_path_buf();
    let store = credentials.clone();
    logged_out(
        Server::Account(("GET", "/never", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let landed = log_in(&mut door, "New#1").await;
        assert_eq!(landed.login_ok.as_deref(), Some("New#1"), "{landed:?}");
        assert_eq!(
            entry_refresh_tokens(&store.entries.lock().unwrap()),
            HashMap::from([("uuid-New#1".to_string(), "rt-New#1".to_string())]),
            "one entry, under the id"
        );
        assert!(store.cleared.lock().unwrap().is_empty());
        let index = Index::load(&dir).unwrap();
        assert!(entry_named(&index, "Old#1").is_none());
        let entry = entry_named(&index, "New#1").unwrap();
        assert_eq!(entry.uuid.as_deref(), Some("uuid-New#1"));
        assert!(entry.persisted);
        assert_eq!(
            entry.facts_path(&dir),
            old,
            "the entry names the file it had"
        );
        assert_eq!(
            Store::open_read_only(&old)
                .unwrap()
                .status()
                .unwrap()
                .responses,
            2,
            "the new login's profile landed beside the old one"
        );
        assert!(
            !acquisition_store::index::account_path(&dir, "New#1").exists(),
            "no file is made for the new name"
        );
        door.finish().await;
    });
}

/// C144 (no success the daemon did not earn): with the keyring turned
/// off (`ACQ_NO_KEYRING`) a clear tries nothing, so it is never reported
/// as one. Logged in with the keyring on, then restarted with it off, a
/// logout of the known account drops the session and marks it not
/// persisted, and its answer is an `ack` whose `keyring` is `off` — a
/// success that says nothing was cleared, neither an error nor "keyring
/// cleared" over the entry still there. So is a second logout's, of the
/// account with no session.
#[test]
fn c144_a_logout_with_the_keyring_off_says_nothing_was_cleared() {
    let store = Arc::new(RecordingCredentialStore::default());
    *store.keyring_off.lock().unwrap() = Some("disabled by ACQ_NO_KEYRING".into());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let credentials = store.clone();
    keyring_door(Server::None, &store, &store_dir, true).run(|mut door| async move {
        for account in [None, Some(TEST_ID)] {
            let answer = logout(&mut door, account).await;
            assert!(
                matches!(
                    answer,
                    Response::Ack {
                        keyring: Some(KeyringOutcome::Off)
                    }
                ),
                "a clear that did not happen is said as data: {answer:?}"
            );
        }
        let after = door.await_auth(|_| true).await;
        assert!(!after.logged_in && after.accounts.is_empty(), "{after:?}");
        assert!(!persisted(&dir, "test-user"));
        assert!(
            credentials.entries.lock().unwrap().contains_key(TEST_ID),
            "the entry a run with the keyring on saved is still there"
        );
        door.finish().await;
    });
}

/// C144 (every result reaches the words): a logout says "not restored at
/// start" only when its index write marked the account not persisted.
/// With the index directory unwritable and the keyring clear failing,
/// both restoration inputs stand, and the answer says so, never that the
/// account would not be restored. A live session's index failure reaches its
/// answer the same way: a logout whose clear worked but whose mark was
/// not written is no `ack`. The live session the logout drops comes from
/// a login through the browser.
#[cfg(unix)]
#[test]
fn c144_a_logout_says_what_the_index_write_did() {
    let store = Arc::new(RecordingCredentialStore::failing(
        "clear",
        "keychain locked",
    ));
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let credentials = store.clone();
    keyring_door(Server::Account(("GET", "/never", 0)), &store, &store_dir, false).run(
        |mut door| async move {
            let frozen = freeze(&dir);
            let answer = logout(&mut door, Some(TEST_ID)).await;
            drop(frozen);
            let Response::Error { kind, message } = &answer else {
                panic!("the logout's failures are the answer: {answer:?}");
            };
            assert_eq!(*kind, ErrorKind::Internal);
            assert!(!message.contains("not restored at start"), "{message}");
            for fact in [
                "test-user had no session, but the account index could not mark it not persisted (",
                "so a start may still try to restore it",
                "its keyring entry could not be cleared: keychain locked",
            ] {
                assert!(message.contains(fact), "{fact:?} in {message}");
            }
            assert!(persisted(&dir, "test-user"));

            // A live session whose clear works and whose mark cannot be
            // written.
            *credentials.fail_clear.lock().unwrap() = None;
            let landed = log_in(&mut door, "test-user").await;
            assert_eq!(landed.login_ok.as_deref(), Some("test-user"), "{landed:?}");
            let frozen = freeze(&dir);
            let answer = logout(&mut door, None).await;
            drop(frozen);
            let Response::Error { kind, message } = &answer else {
                panic!("an unwritten mark is not an ack: {answer:?}");
            };
            assert_eq!(*kind, ErrorKind::Internal);
            assert!(
                message.contains(
                    "logged out test-user (session dropped, keyring entry cleared), but the account index could not mark it not persisted ("
                ),
                "{message}"
            );
            door.finish().await;
        },
    );
}

/// C144 (one critical section for a logout): a logout's live-or-known
/// decision, its clears and its not-persisted mark are one hold of the
/// lock a login persists under, `credentials` since C148, so a login of
/// the same account lands before the logout or after it, never between.
/// The login is staged to land at the logout's clear as soon as that lock
/// lets it: at once if it is free there, else once the logout has
/// answered. A logout that cleared outside the lock would let the login
/// land there — its credential saved, the account marked persisted, its
/// session live — and the logout's late mark would then say not persisted
/// under a live session: a start would not restore the account the user
/// had just logged in to, and the daemon would have acknowledged a logout
/// that did not hold. A component test: a store hook that calls back into
/// the daemon at the clear.
#[tokio::test]
async fn c144_a_login_cannot_land_between_a_logouts_clear_and_its_mark() {
    let (daemon, credentials, store_dir, _log_path) = login_daemon();
    Index::load(&store_dir)
        .unwrap()
        .record_login("Alice#1", "u-a", true, 1)
        .unwrap();
    credentials
        .entries
        .lock()
        .unwrap()
        .insert("u-a".into(), own_secret("u-a", "rt-previous"));
    let generation = staged_login(&daemon, "Alice#1");
    let deferred = Arc::new(Mutex::new(false));
    {
        let weak = Arc::downgrade(&daemon);
        let deferred = deferred.clone();
        *credentials.on_clear.lock().unwrap() = Some(Box::new(move || {
            let daemon = weak.upgrade().expect("the daemon outlives the logout");
            let free = daemon.credentials.try_lock().is_ok();
            if free {
                assert!(daemon.complete_login(generation, "Alice#1", "u-a"));
            } else {
                *deferred.lock().unwrap() = true;
            }
        }));
    }

    let answer = daemon
        .handle_request(
            Request::AuthLogout {
                account: Some("u-a".into()),
            },
            &mut None,
        )
        .await;
    if *deferred.lock().unwrap() {
        assert!(daemon.complete_login(generation, "Alice#1", "u-a"));
    }
    assert!(
        !matches!(answer, Response::Error { .. }),
        "the logout held: {answer:?}"
    );
    let live = daemon.shared.lock().unwrap().auth.find("u-a").is_some();
    assert!(live, "the login landed");
    let entry = entry_named(&Index::load(&store_dir).unwrap(), "Alice#1")
        .cloned()
        .unwrap();
    assert!(
        entry.persisted,
        "a live session's account is restored at start: {entry:?}"
    );
    assert_eq!(
        entry_refresh_tokens(&credentials.entries.lock().unwrap())
            .get("u-a")
            .map(String::as_str),
        Some("rt-Alice#1"),
        "the login's credential stands"
    );
}

/// C135: a login's landing saves the staged access token and its expiry
/// as unix seconds beside the refresh token, what the session it
/// registers holds: the saved expiry, read against the clock's wall, is
/// the one `auth status` reports.
#[test]
fn a_logins_landing_saves_the_access_token_beside_the_refresh_token() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let store = credentials.clone();
    let parking = clock.clone();
    logged_out(
        Server::Account(("GET", "/never", 0)),
        &clock,
        &credentials,
        &store_dir,
    )
    .run(|mut door| async move {
        let landed = log_in(&mut door, "Alice#1").await;
        assert_eq!(landed.login_ok.as_deref(), Some("Alice#1"), "{landed:?}");
        let wall = parking.wall();
        let secret = store.entries.lock().unwrap()["uuid-Alice#1"].clone();
        let entry = auth::KeyringEntry::read(&secret.as_str().into(), "uuid-Alice#1", wall).own();
        assert_eq!(
            entry
                .access_token
                .as_ref()
                .map(auth::Secret::exposed_for_test),
            Some("at-Alice#1")
        );
        assert_eq!(entry.refresh_token, "rt-Alice#1");
        let reported = landed
            .access_expires_in_seconds
            .expect("the session's expiry is reported");
        // The whole seconds from the wall to the saved expiry: the wall
        // stands the spacing past the exchange (C222), so it falls inside
        // a second.
        let saved = entry.access_expires_at.expect("the expiry is saved");
        let left = (SystemTime::UNIX_EPOCH + Duration::from_secs(saved))
            .duration_since(wall)
            .unwrap()
            .as_secs();
        assert_eq!(left, reported);
        door.finish().await;
    });
}

/// C156 — the logout's retry word is quoted for the shell it will
/// be pasted into by the same rules as the search crate's
/// `shell_quoted`, whose twin this is (C1 keeps them two): every row of
/// the one table both read, `shell-words.json`, for every shell
/// `ACQ_SHELL` declares, and `shell_word` the environment's shell. A
/// component test: a table.
#[test]
fn the_retry_word_is_quoted_for_the_declared_shell() {
    use crate::daemon::login::{
        cmd_word, posix_word, powershell_word, powershell5_word, shell_word,
    };
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../acquisition-search/tests/shell-words.json"
    ))
    .unwrap();
    assert!(rows.len() > 20);
    let declared = std::env::var("ACQ_SHELL").ok();
    let here = match declared.as_deref() {
        Some(name @ ("posix" | "pwsh" | "powershell5" | "cmd")) => name,
        _ if cfg!(windows) && std::env::var_os("MSYSTEM").is_none() => "pwsh",
        _ => "posix",
    };
    for row in &rows {
        let word = row["word"].as_str().unwrap();
        let want = |shell: &str| row[shell].as_str().unwrap().to_string();
        assert_eq!(posix_word(word), want("posix"), "{word}");
        assert_eq!(powershell_word(word), want("pwsh"), "{word}");
        assert_eq!(powershell5_word(word), want("powershell5"), "{word}");
        assert_eq!(cmd_word(word), want("cmd"), "{word}");
        assert_eq!(shell_word(word), want(here), "{word}");
    }
}

// ---- invariant 5 on disk ---------------------------------------------

/// The four planted tokens: the login's grant and the refresh's.
const PLANTED: [&str; 4] = [
    "at-planted-k7Qv",
    "rt-planted-k7Qv",
    "at-rotated-p2Wx",
    "rt-rotated-p2Wx",
];

/// Every file under `dir`, at any depth, as bytes, by path.
fn files_under(dir: &std::path::Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).expect("the world's directory reads") {
            let path = entry.expect("a world entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() {
                let bytes = std::fs::read(&path).expect("a world file reads");
                files.push((path, bytes));
            }
        }
    }
    files
}

/// Invariant 5 on disk: a login and a refresh through the door
/// with planted tokens, in a world whose queue (`daemon.db`) and rails
/// state are files under its store directory, beside the daemon's log
/// and its journal. The credential store saved both refresh tokens, so
/// the tokens reached the daemon's every write path; and no file the
/// daemon wrote, read as bytes, holds any token's text. What holds it
/// is the secret type (no `Serialize`, a placeholder under `Debug` and
/// `Display`) and the credential store being the one place a token is
/// written; this is what fails if a token reaches a file by any other
/// path.
#[test]
fn a_login_and_a_refresh_leave_no_token_in_any_file_of_the_world() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let store = credentials.clone();
    let script = vec![
        exchange("200 OK", token_body(PLANTED[0], PLANTED[1], "Alice#1234")),
        profile("200 OK", profile_of("Alice#1234")),
        exchange("200 OK", token_body(PLANTED[2], PLANTED[3], "Alice#1234")),
    ];
    let jobs_db = JobDb::open(&daemon_db_path(&dir)).expect("the world's queue opens");
    logged_out(Server::Script(script), &clock, &credentials, &store_dir)
        .jobs_db(jobs_db)
        .rails(RailsConfig {
            state_path: Some(dir.join("rails-state.json")),
            ..RailsConfig::default()
        })
        .world(dir.display().to_string(), dir.clone())
        .run(|mut door| async move {
            let landed = log_in(&mut door, "code-x").await;
            assert_eq!(landed.login_ok.as_deref(), Some("Alice#1234"), "{landed:?}");
            let check = door
                .request(Request::AuthCheck {
                    account: Some(ALICE_ID.into()),
                })
                .await;
            assert!(matches!(check, Response::Auth { .. }), "{check:?}");
            door.settle().await;
            assert_eq!(
                saved_refresh_tokens(&store.saves.lock().unwrap())
                    .into_iter()
                    .map(|(_, token, _)| token)
                    .collect::<Vec<_>>(),
                [PLANTED[1], PLANTED[3]],
                "both grants reached the credential store"
            );
            let mut read = files_under(&dir);
            assert!(
                read.iter().any(|(path, _)| path == &daemon_db_path(&dir)),
                "the queue is a file of the world: {read:?}"
            );
            read.push(("the daemon log".into(), door.log_text().into_bytes()));
            read.push(("the journal".into(), door.journal_text().into_bytes()));
            for (path, bytes) in &read {
                for token in PLANTED {
                    assert!(
                        !bytes
                            .windows(token.len())
                            .any(|window| window == token.as_bytes()),
                        "{} holds the token {token}",
                        path.display()
                    );
                }
            }
            door.finish().await;
        });
}

/// C205 through the door, against the mock that issues a session to every
/// request of the daemon's that sends back none it issued (N61): a login
/// (the code exchange and the profile), a probe and a GET, a GET sent
/// unprobed, and a refresh are issued one session between them, so each
/// send after the first carried it, and the journal marks the first
/// send's line alone. Its value, like a token's, is in no file of the
/// world, the daemon's log or its journal.
#[test]
fn c205_a_run_against_the_mock_is_issued_one_session_and_keeps_it_out_of_every_file() {
    let clock = Arc::new(ParkingClock::new());
    let credentials = Arc::new(RecordingCredentialStore::default());
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    let jobs_db = JobDb::open(&daemon_db_path(&dir)).expect("the world's queue opens");
    logged_out(Server::Mock, &clock, &credentials, &store_dir)
        .jobs_db(jobs_db)
        .rails(RailsConfig {
            state_path: Some(dir.join("rails-state.json")),
            ..RailsConfig::default()
        })
        .world(dir.display().to_string(), dir.clone())
        .run(|mut door| async move {
            let url = authorize(&mut door).await;
            let approve = url.replacen("/authorize?", "/approve?", 1);
            let (status, page) = door.browser(&approve).await;
            assert_eq!(status, 200, "{page}");
            let landed = door.await_auth(|answer| !answer.pending).await;
            assert_eq!(landed.login_ok.as_deref(), Some(mockggg::USERNAME));
            // the id the login recorded, as a frontend's door reads it
            let account = entry_named(&Index::load(&dir).unwrap(), mockggg::USERNAME)
                .and_then(|entry| entry.uuid.clone())
                .expect("the login recorded the account's id");
            for kind in ["characters", "leagues"] {
                let id = door.submit(kind, Some(&account)).await;
                let (info, outcome) = door.await_terminal(id).await;
                assert_eq!(info.state, JobState::Done, "{kind}: {outcome:?}");
            }
            // The access token spent: the check refreshes.
            {
                let mut shared = door.daemon().shared.lock().unwrap();
                let session = shared.auth.find_mut(&account).unwrap();
                session.access_token = None;
                session.access_expires_at = None;
            }
            let check = door
                .request(Request::AuthCheck {
                    account: Some(account.clone()),
                })
                .await;
            assert!(matches!(check, Response::Auth { .. }), "{check:?}");
            door.settle().await;
            let sends: Vec<(String, String)> = door
                .journal()
                .iter()
                .map(|send| {
                    (
                        send["method"].as_str().unwrap().to_string(),
                        send["path"].as_str().unwrap().to_string(),
                    )
                })
                .collect();
            let methods: Vec<&str> = sends.iter().map(|(method, _)| method.as_str()).collect();
            assert_eq!(
                (methods.first(), methods.last()),
                (Some(&"POST"), Some(&"POST")),
                "a code exchange first and a refresh last: {sends:?}"
            );
            assert!(methods.contains(&"HEAD"), "a probe: {sends:?}");
            assert!(sends.len() >= 5, "{sends:?}");
            let issued = door.mock().sessions();
            assert_eq!(issued, ["mock-session-1"], "over {sends:?}");
            // The journal counts it: the first send's line alone says
            // its reply set a session, and none holds the value.
            let marked: Vec<bool> = door
                .journal()
                .iter()
                .map(|send| send["session"] == "set")
                .collect();
            let mut expected = vec![false; marked.len()];
            expected[0] = true;
            assert_eq!(marked, expected, "over {sends:?}");

            let mut read = files_under(&dir);
            read.push(("the daemon log".into(), door.log_text().into_bytes()));
            read.push(("the journal".into(), door.journal_text().into_bytes()));
            for (path, bytes) in &read {
                assert!(
                    !bytes
                        .windows(issued[0].len())
                        .any(|window| window == issued[0].as_bytes()),
                    "{} holds the session",
                    path.display()
                );
            }
            door.finish().await;
        });
}
