//! The rails: the ceiling and the halted refresh, each a
//! scenario through the door (C158). A halt's bare cause is read through
//! `DaemonStatus.rails.halted`, its full words through a quote's `halted`
//! or the job's failure; a parked job through `Status` (Waiting, no retry
//! spent); "nothing picked" through `Door::settle`, which resolves only
//! at a park where nothing can run, so a dispatcher re-picking a turned
//! away job would never let it resolve (`Door::quiet` where a send is
//! held); the queue on disk through the store's observer read once the
//! door's run has returned and no daemon answers (C45).
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::*;
use acquisition_protocol::status::RailsStatus;
use acquisition_store::jobs::daemon_db_path;

// ---- The rails (`rails.rs`) ---------------------------------------------

/// `DaemonStatus`'s rails, as a frontend reads them: `halted` is the
/// halt's bare cause.
async fn rails_status(door: &mut Door) -> RailsStatus {
    match door.request(Request::DaemonStatus {}).await {
        Response::DaemonStatus { rails, .. } => rails,
        other => panic!("the daemon's status answered {other:?}"),
    }
}

/// The halt's full words, as a quote carries them (`Quote.halted`): an
/// empty quote with the account omitted, on a daemon with one session.
async fn quote_halted(door: &mut Door) -> Option<String> {
    let quote = Request::Quote {
        jobs: vec![],
        account: None,
    };
    match door.request(quote).await {
        Response::Quote { quote } => quote.halted,
        other => panic!("the quote answered {other:?}"),
    }
}

/// `Dashboard`'s errors, newest first.
async fn dashboard_errors(door: &mut Door) -> Vec<String> {
    match door.request(Request::Dashboard {}).await {
        Response::Dashboard { errors, .. } => errors.into_iter().map(|e| e.message).collect(),
        other => panic!("the dashboard answered {other:?}"),
    }
}

/// Job `id` as `Status` reads it.
async fn status(door: &mut Door, id: JobId) -> JobInfo {
    match door.request(Request::Status { id }).await {
        Response::Status { job } => job,
        other => panic!("job {id}'s status answered {other:?}"),
    }
}

/// `AuthCheck` for the sole session, refused: the refusal's kind and
/// words.
async fn auth_check_refused(door: &mut Door) -> (ErrorKind, String) {
    match door.request(Request::AuthCheck { account: None }).await {
        Response::Error { kind, message } => (kind, message),
        other => panic!("the auth check answered {other:?}"),
    }
}

/// C25: job `id` parked, as `Status` reads it: waiting, no retry spent.
async fn assert_waiting(door: &mut Door, id: JobId, what: &str) {
    let job = status(door, id).await;
    assert_eq!(job.state, JobState::Waiting, "{what}: job {id}");
    assert_eq!(job.retries, 0, "{what}: job {id}: a halt spends no retry");
}

/// C25 on disk: job `id`'s row waiting, no retry spent, no outcome, as
/// an observer reads the ledger under `dir` once the run is over.
fn assert_waiting_on_disk(dir: &std::path::Path, id: JobId, what: &str) {
    let row = on_disk(dir, id).unwrap_or_else(|| panic!("{what}: job {id}'s row"));
    assert_eq!(row.job.state, "waiting", "{what}: job {id} on disk");
    assert_eq!(row.job.retries, 0, "{what}: job {id} on disk");
    assert_eq!(row.outcome, None, "{what}: job {id} on disk");
}

/// A door on `script` with the rails `config`, its clock and credential
/// store fresh.
fn script_door(script: Vec<ScriptedResponse>, config: RailsConfig) -> DoorBuilder {
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .rails(config)
}

/// C25: the ceiling halts after n sends and holds the queue for the
/// lifetime. A ceiling of two is met exactly by a job's HEAD and GET; a
/// second job then waits, nothing more is sent, and the rails count two
/// sends. The halt is announced once in the error ring.
#[test]
fn the_ceiling_halts_after_n_sends_and_holds_the_queue() {
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse::full("GET", "200 OK", None, r#"{"ok":true}"#),
    ];
    script_door(script, ceiling(2)).run(|mut door| async move {
        let first = door.submit("fetch", None).await;
        let (job, outcome) = door.await_terminal(first).await;
        assert_eq!(
            job.state,
            JobState::Done,
            "HEAD + GET reach the ceiling exactly: {outcome:?}"
        );
        let halted = rails_status(&mut door).await.halted;
        assert!(
            halted
                .as_deref()
                .is_some_and(|h| h.contains("ceiling: 2 of 2")),
            "{halted:?}"
        );
        let second = door.submit("fetch", None).await;
        door.settle().await;
        let job = status(&mut door, second).await;
        assert_eq!(
            job.state,
            JobState::Waiting,
            "a ceiling halt holds the queue too"
        );
        assert_eq!(rails_status(&mut door).await.sends, 2);
        assert_eq!(door.journal_methods(), ["HEAD", "GET"]);
        let announced = dashboard_errors(&mut door)
            .await
            .into_iter()
            .filter(|m| m.contains("LIVE-TEST RAILS HALTED: ceiling: 2 of 2"))
            .count();
        assert_eq!(announced, 1, "the halt is announced once in the error ring");
        door.finish().await;
    });
}

/// C25: a halted daemon refuses a refresh before any send. A job's
/// opening HEAD meets the ceiling of one, and its GET is refused by the
/// halt, which is announced once in the error ring as a GET's would be;
/// then `AuthCheck`, whose session's
/// refresh is due, is refused in the halt's words, an upstream refusal
/// and not a dead session, and nothing more reaches the wire: no token
/// `POST`.
#[test]
fn halted_daemon_refuses_refresh_before_any_send() {
    let script = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
    script_door(script, ceiling(1))
        .sessions(logged_in_sessions())
        .run(|mut door| async move {
            door.submit("fetch", None).await;
            door.settle().await;
            let halted = rails_status(&mut door).await.halted;
            assert!(
                halted
                    .as_deref()
                    .is_some_and(|h| h.contains("ceiling: 1 of 1")),
                "the HEAD met the ceiling: {halted:?}"
            );
            let announced = dashboard_errors(&mut door)
                .await
                .into_iter()
                .filter(|m| m.contains("LIVE-TEST RAILS HALTED: ceiling: 1 of 1"))
                .count();
            assert_eq!(
                announced, 1,
                "the HEAD's halt is announced once in the error ring"
            );
            let (kind, message) = auth_check_refused(&mut door).await;
            assert!(message.contains("halted by live-test rails"), "{message}");
            assert_eq!(
                kind,
                ErrorKind::Upstream,
                "a halted refresh is not a dead session: {message}"
            );
            assert_eq!(door.journal_methods(), ["HEAD"], "no refresh was sent");
            door.finish().await;
        });
}

/// One row of the ceiling's table (C25: a halt that lands after the pick
/// turns the job away; nothing fails for want of a send): the ceiling,
/// the refresh-due sessions and the accounts whose `profile` jobs are
/// submitted, the token answers the script holds, then the words the
/// halt's bare cause carries and the wire. Named for the test it
/// replaced.
struct Ceiling {
    name: &'static str,
    max_sends: u64,
    sessions: fn() -> Sessions,
    accounts: &'static [&'static str],
    script: Vec<ScriptedResponse>,
    halted: &'static str,
    wire: &'static [&'static str],
}

/// C25, the ceiling's table: each row's jobs are turned away and wait,
/// no retry spent, as `Status` reads them once the runtime has settled
/// (a turned-away job is not picked again at once: a re-pick would
/// never let it settle) and as an observer reads the ledger after the
/// run; the halt's bare cause carries the row's words, and the wire and
/// the journal hold the row's sends.
///
/// - A ceiling of one met by the job's own refresh `POST`: its `GET` is
///   then refused by the halt.
/// - Two accounts, each with a refresh due, picked together: the token
///   route admits one `POST` at a time; the first meets the ceiling of
///   one, and the second account's refresh, already running, is refused
///   by the halt. That job is turned away as the first is.
/// - A ceiling of none: the daemon is halted from its start, the pick
///   passes the job over, and it waits with nothing sent (the pick's
///   arm, not the turn-away after it).
#[test]
fn the_ceiling_turns_jobs_away_after_and_at_the_pick() {
    let rows = [
        Ceiling {
            name: "a_halt_after_the_pick_leaves_the_job_waiting",
            max_sends: 1,
            sessions: logged_in_sessions,
            accounts: &[TEST_ID],
            script: vec![token_answer("200 OK", TOKEN_HEADERS, None)],
            halted: "ceiling: 1 of 1",
            wire: &["POST"],
        },
        Ceiling {
            name: "a_halt_after_the_pick_leaves_a_refreshing_job_waiting",
            max_sends: 1,
            sessions: two_accounts,
            accounts: &[TEST_ID, OTHER_ID],
            script: vec![token_answer("200 OK", TOKEN_HEADERS, None)],
            halted: "ceiling: 1 of 1",
            wire: &["POST"],
        },
        Ceiling {
            name: "a_ceiling_of_none_leaves_the_job_waiting",
            max_sends: 0,
            sessions: logged_in_sessions,
            accounts: &[TEST_ID],
            script: vec![],
            halted: "ceiling: 0 sends allowed",
            wire: &[],
        },
    ];
    for row in rows {
        let Ceiling {
            name,
            max_sends,
            sessions,
            accounts,
            script,
            halted,
            wire,
        } = row;
        let dir = TestPath::dir();
        let ids: Mutex<Vec<JobId>> = Mutex::default();
        let parked = &ids;
        script_door(script, ceiling(max_sends))
            .sessions(sessions())
            .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
            .run(|mut door| async move {
                let mut ids = Vec::new();
                for &account in accounts {
                    ids.push(door.submit("profile", Some(account)).await);
                }
                door.settle().await;
                for &id in &ids {
                    assert_waiting(&mut door, id, name).await;
                }
                parked.lock().unwrap().extend(ids);
                let read = rails_status(&mut door).await.halted;
                assert!(
                    read.as_deref().is_some_and(|h| h.contains(halted)),
                    "{name}: the halt lacks {halted:?}: {read:?}"
                );
                let received: Vec<String> = door.received().into_iter().map(|r| r.method).collect();
                assert_eq!(received, wire, "{name}: the wire");
                assert_eq!(door.journal_methods(), wire, "{name}: the journal");
                door.finish().await;
            });
        for id in ids.into_inner().unwrap() {
            assert_waiting_on_disk(&dir, id, name);
        }
    }
}

/// C129 on HEAD: a status only Cloudflare sends is the evidence, and a
/// route's opening HEAD answered 522 with no body (a HEAD has none) is a
/// failed answer like any other (C190: Cloudflare's 5xx is no answer of
/// GGG's own, and joins its lane's run): no halt and no mark. It fails no
/// job (C223): it opens its route, and the job's GET goes after it. One
/// failed answer closes nothing.
#[test]
fn a_head_522_opens_its_route_and_halts_nothing() {
    let script = vec![
        ScriptedResponse {
            method: "HEAD",
            body: String::new(),
            ..ScriptedResponse::cloudflare_522()
        },
        ScriptedResponse::full("GET", "200 OK", None, r#"{"items":[]}"#),
    ];
    script_door(script, RailsConfig::default()).run(|mut door| async move {
        let id = door.submit("fetch", None).await;
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let rails = rails_status(&mut door).await;
        assert_eq!(rails.halted, None, "no halt");
        assert!(rails.closures.is_empty(), "one failed answer: {rails:?}");
        assert_eq!(quote_halted(&mut door).await, None);
        let sends = door.journal();
        assert_eq!(sends.len(), 2, "{sends:?}");
        assert_eq!(sends[0]["method"], "HEAD");
        assert_eq!(sends[0]["status"], 522);
        assert_eq!(sends[1]["method"], "GET");
        door.finish().await;
    });
}

/// C129 on the token route: a token POST answered by Cloudflare's 522 is
/// an ordinary failure, no halt: it refuses as the provider not answering,
/// quoting none of Cloudflare's page (it is no word of GGG's on the
/// grant), and marks no dead grant.
#[test]
fn a_token_522_refuses_quoting_no_page_and_halts_nothing() {
    let script = vec![ScriptedResponse {
        method: "POST",
        path: "/token",
        ..ScriptedResponse::cloudflare_522()
    }];
    script_door(script, RailsConfig::default())
        .sessions(logged_in_sessions())
        .run(|mut door| async move {
            let (kind, refusal) = auth_check_refused(&mut door).await;
            assert_eq!(kind, ErrorKind::Upstream, "{refusal}");
            assert!(
                refusal.contains("Cloudflare could not reach GGG at the token endpoint (522"),
                "{refusal}"
            );
            let rails = rails_status(&mut door).await;
            assert_eq!(rails.halted, None, "no halt");
            assert_eq!(rails.refresh_failed, None, "no dead grant");
            for page in ["Ray ID", "Connection timed out", "DOCTYPE", "unable to"] {
                assert!(!refusal.contains(page), "{page}: {refusal}");
            }
            assert!(!refusal.contains("acq auth"), "{refusal}");
            assert_eq!(door.journal_methods(), ["POST"]);
            door.finish().await;
        });
}

/// C129 and C25 (with no ceiling, no answer halts the daemon): a GET
/// answered by a 503 carrying Cloudflare's page halts nothing, with the
/// knob that once halted on one set or not. The job fails as GGG not answering, and
/// quotes none of Cloudflare's page.
#[test]
fn a_cloudflare_503_fails_its_job_quoting_no_page_and_halts_nothing() {
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse {
            status: "503 Service Unavailable",
            ..ScriptedResponse::cloudflare_522()
        },
    ];
    let config = RailsConfig {
        warnings: vec![format!("{} is set", crate::rails::RETIRED_KNOB)],
        ..RailsConfig::default()
    };
    script_door(script, config).run(|mut door| async move {
        let id = door.submit("fetch", None).await;
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Failed, "{job:?}");
        let Outcome::Failure { error, kind, .. } = outcome else {
            panic!("the 503 did not fail its job: {outcome:?}")
        };
        assert_eq!(kind, Some(FailureKind::Upstream), "{error}");
        assert!(error.contains("Cloudflare could not reach GGG"), "{error}");
        assert_eq!(quote_halted(&mut door).await, None, "no halt");
        assert_eq!(rails_status(&mut door).await.halted, None, "no halt");
        for page in ["Ray ID", "Connection timed out", "DOCTYPE", "unable to"] {
            assert!(!error.contains(page), "{page}: {error}");
        }
        assert_eq!(door.journal_methods(), ["HEAD", "GET"]);
        door.finish().await;
    });
}

/// C25's cancel arm: a cancel that lands while the job runs, and that a
/// halt then meets before the job's send, concludes the job cancelled.
/// It never returns to waiting, where the next daemon would send it. The job's
/// refresh POST is held on the wire and the job cancelled; once the
/// runtime is quiet the POST is released, lands and meets the ceiling of
/// one; the job's GET is refused by the halt, which comes before the
/// cancel at the choke point, and the job, parked by it, concludes
/// cancelled, through the protocol and, after the run, on disk.
#[test]
fn a_cancel_before_the_halt_parks_the_job_concludes_it_cancelled() {
    let dir = TestPath::dir();
    let ids: Mutex<Vec<JobId>> = Mutex::default();
    let cancelled = &ids;
    Door::open(
        Server::Account(("POST", "/token", 0)),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .rails(ceiling(1))
    .sessions(logged_in_sessions())
    .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        cancelled.lock().unwrap().push(id);
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the job's refresh reached the server")
            .unwrap();
        match door.request(Request::Cancel { id }).await {
            Response::Ack { .. } => {}
            other => panic!("the cancel of job {id} answered {other:?}"),
        }
        door.quiet().await;
        release.send(()).unwrap();
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Cancelled, "{outcome:?}");
        let wire = door.sent();
        assert_eq!(wire, [sent("test-user", "POST")]);
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
    let id = ids.into_inner().unwrap()[0];
    let row = on_disk(&dir, id).expect("the row");
    assert_eq!(row.job.state, "cancelled", "on disk");
}

/// C218: under a live run's ceiling, a daemon sends nothing after its
/// first 429 or block, however many sends the ceiling has left. A job's
/// GET answered GGG's own 429, or Cloudflare's challenge, meets the
/// ceiling of ten at its second send: the halt names the answer, a job
/// submitted after it waits (C25), and past every closure the answer made
/// (an hour, the longest a first closure lasts) the halt alone holds it:
/// the journal holds the two sends.
#[test]
fn c218_a_429_or_a_block_meets_the_ceiling() {
    let ggg_429 = ScriptedResponse::full("GET", "429 Too Many Requests", Some(1), "{}");
    for (what, answer, words) in [
        ("GGG's 429", ggg_429, "a 429 at send 2 of 10"),
        (
            "a block",
            ScriptedResponse::cloudflare_403_challenge(),
            "a block (Cloudflare answered in GGG's place) at send 2 of 10",
        ),
    ] {
        let script = vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            answer,
        ];
        script_door(script, ceiling(10)).run(|mut door| async move {
            door.submit("fetch", None).await;
            // The probe, then the GET the spacing after it (C222).
            door.settle().await;
            door.advance(crate::ratelimit::SPACING);
            door.settle().await;
            let rails = rails_status(&mut door).await;
            let halted = rails.halted.unwrap_or_default();
            assert!(halted.starts_with(words), "{what}: {halted}");
            assert_eq!(rails.sends, 2, "{what}");
            let second = door.submit("fetch", None).await;
            door.settle().await;
            door.advance(Duration::from_secs(2 * 3600));
            door.settle().await;
            assert_waiting(&mut door, second, what).await;
            assert_eq!(door.journal_methods(), ["HEAD", "GET"], "{what}");
            door.finish().await;
        });
    }
}

/// Invariant 3 on the token route: a refresh answered by a Cloudflare
/// block on the token POST fails the job that asked for good (C129: no
/// rejected grant, no dead-grant mark), and its answer closes every route
/// (C216), which is no halt with no ceiling (C218 is the next test's).
/// Failed on disk after the run, never re-sent.
#[test]
fn a_blocked_token_post_fails_its_job_for_good() {
    let challenge = ScriptedResponse {
        method: "POST",
        path: "/token",
        ..ScriptedResponse::cloudflare_403_challenge()
    };
    let dir = TestPath::dir();
    let ids: Mutex<Vec<JobId>> = Mutex::default();
    let failed = &ids;
    script_door(vec![challenge], RailsConfig::default())
        .sessions(logged_in_sessions())
        .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
        .run(|mut door| async move {
            let id = door.submit("profile", Some(TEST_ID)).await;
            failed.lock().unwrap().push(id);
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(job.state, JobState::Failed, "{outcome:?}");
            let Outcome::Failure { error, kind, .. } = outcome else {
                panic!("{outcome:?}")
            };
            assert_eq!(kind, Some(FailureKind::Blocked), "{error}");
            assert!(error.contains("every route closed"), "{error}");
            let rails = rails_status(&mut door).await;
            assert_eq!(rails.halted, None, "a block is no halt");
            assert_eq!(rails.refresh_failed, None, "no dead grant");
            assert!(
                matches!(rails.closures.as_slice(), [closure] if closure.routes.is_empty()),
                "{rails:?}"
            );
            assert_eq!(door.journal_methods(), ["POST"]);
            door.finish().await;
        });
    let id = ids.into_inner().unwrap()[0];
    let row = on_disk(&dir, id).expect("the row");
    assert_eq!(row.job.state, "failed", "on disk");
}

/// C25's pick-time hold on `whoami`, which has no route and may still
/// send a refresh: two accounts' `whoami`, each with a refresh due. The
/// first refresh `POST` is held at the server, which names the account
/// it is for; released, it meets the ceiling of one, its job runs to its
/// end (`whoami` pauses on the clock after its refresh, and a settle
/// resolves at the park that would move the clock to it, so its end is
/// awaited before the runtime is settled), and
/// the other's refresh is refused by the halt. That job waits, no retry
/// spent, and the pick passes it over while halted: the runtime settles
/// (no spin), and no second refresh reaches the wire.
#[test]
fn a_parked_whoami_is_not_picked_again_while_halted() {
    let dir = TestPath::dir();
    let ids: Mutex<Vec<JobId>> = Mutex::default();
    let parked = &ids;
    Door::open(
        Server::Account(("POST", "/token", 0)),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .rails(ceiling(1))
    .sessions(two_accounts())
    .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let mut jobs = Vec::new();
        for (account, id) in [("test-user", TEST_ID), ("other", OTHER_ID)] {
            jobs.push((account, door.submit("whoami", Some(id)).await));
        }
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("a refresh reached the server")
            .unwrap();
        let first = door.sent()[0].1.clone();
        let (landed, turned_away) = if first == jobs[0].0 {
            (jobs[0].1, jobs[1].1)
        } else {
            (jobs[1].1, jobs[0].1)
        };
        release.send(()).unwrap();
        let (job, outcome) = door.await_terminal(landed).await;
        assert_eq!(job.state, JobState::Done, "{first}'s whoami: {outcome:?}");
        door.settle().await;
        assert_waiting(&mut door, turned_away, "the turned-away whoami").await;
        parked.lock().unwrap().push(turned_away);
        let wire = door.sent();
        assert_eq!(wire, [sent(&first, "POST")], "no second refresh");
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
    let id = ids.into_inner().unwrap()[0];
    assert_waiting_on_disk(&dir, id, "the turned-away whoami");
}

/// A rails write that fails is never silent: the mark this daemon holds
/// but could not write, a dead grant's (a refresh `AuthCheck` asked,
/// rejected 400), is logged as the daemon's error (a restart would not
/// keep it), and the lifetime keeps the mark (C24).
#[test]
fn a_rails_write_that_fails_is_logged() {
    // Under a regular file, which no platform opens as a directory.
    let temp = TestPath::dir();
    let blocker = temp.join("blocker");
    std::fs::write(&blocker, b"").unwrap();
    let script = vec![token_answer(
        "400 Bad Request",
        TOKEN_HEADERS,
        Some(r#"{"error":"invalid_grant"}"#),
    )];
    let config = RailsConfig {
        state_path: Some(blocker.join("rails.json")),
        ..RailsConfig::default()
    };
    script_door(script, config)
        .sessions(logged_in_sessions())
        .run(|mut door| async move {
            let (_, rejected) = auth_check_refused(&mut door).await;
            let marked = rails_status(&mut door).await.refresh_failed;
            assert!(marked.is_some(), "the dead grant is marked: {rejected}");
            let errors = dashboard_errors(&mut door).await;
            let unwritten = errors
                .iter()
                .filter(|m| m.contains("could not be written"))
                .count();
            assert_eq!(unwritten, 1, "the unwritten grant is logged: {errors:?}");
            assert!(
                rails_status(&mut door).await.refresh_failed.is_some(),
                "the dead grant stands"
            );
            door.finish().await;
        });
}
