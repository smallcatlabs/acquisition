//! Parent jobs and apply: the fan-out, and a parent's end against its
//! children's. The fan-out runs through the door (C158, a daemon scenario
//! crosses the daemon's frontend boundary only); apply's admission is
//! rows of the admission table (`queue.rs`); the cancels and the finish
//! are component tests, each forcing an interleaving through the
//! daemon's internals that no request reaches.
//!
//! C23 (a parent job submits child jobs; retired, its reason is this
//! paragraph): work that needs many requests is a parent job that
//! submits child jobs. A parent finishes when its last descendant does
//! and cancels its descendants when cancelled; its failure carries its
//! children's tally (done, failed, cancelled, the failed ids) as a field,
//! never as prose a client reads back: a held parent's tally is
//! `queue.rs`'s, a failed child's through a live daemon the verbs crate's
//! `tests/daemon.rs`. The queue, dispatcher, priorities, ETAs and events
//! already work per job, so children get them free.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::*;
use crate::mockggg::{HttpRequest, response_text};
use crate::transport::{Reply, reply};
use acquisition_store::index::account_path;
use tokio::sync::oneshot;

/// The apply parent (C43: a plan's action set executed
/// exactly): one child per admitted tuple, no send of its own, no
/// expansion, with the children's responses recorded through the store
/// like any other fetch. Through the door: the mock, a live session for
/// Alice, the apply a client's `Submit` as her; its end and the children
/// read through `Result` and `List`, and the account's store through the
/// store's read API, as a frontend reads it while the daemon runs (C12).
#[test]
fn apply_fans_out_exactly_its_tuples_and_records_through_the_store() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    Door::open(
        Server::Mock,
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .store_dir(dir.clone())
    .sessions(sessions)
    .run(|mut door| async move {
        let apply = Request::Submit {
            kind: "apply".into(),
            params: json!({ "jobs": [
                { "kind": "stashes", "params": { "league": "Standard" } },
                { "kind": "stash", "params": { "league": "Standard", "id": "dump", "deep": false } },
            ] }),
            priority: 0,
            submitted_by: "test".into(),
            account: Some(ALICE_ID.into()),
        };
        let id = match door.request(apply).await {
            Response::Submitted { id } => id,
            other => panic!("the apply answered {other:?}"),
        };
        let (info, outcome) = door.await_terminal(id).await;
        let Outcome::Success { payload } = outcome else {
            panic!("apply failed: {outcome:?}")
        };
        assert_eq!(info.state, JobState::Done);
        assert_eq!(payload["requests"], json!(2));
        assert_eq!(payload["child_jobs"].as_array().unwrap().len(), 2);
        assert_eq!(payload["children"]["done"], json!(2));
        // Exactly the tuples became children — same kinds, same params,
        // same order (ids ascend in submission order), nothing more (a
        // route's opening HEAD is its child's own send, no job) — and the
        // payload's child_jobs echoes them in that order.
        let jobs = door.every_job().await;
        let children: Vec<(JobId, String, Value, Option<String>)> = jobs
            .into_iter()
            .filter(|job| job.parent == Some(id))
            .map(|job| (job.id, job.kind, job.params, job.account))
            .collect();
        let tuples: Vec<(&str, &Value)> = children
            .iter()
            .map(|(_, kind, params, _)| (kind.as_str(), params))
            .collect();
        assert_eq!(
            tuples,
            [
                ("stashes", &json!({ "league": "Standard" })),
                (
                    "stash",
                    &json!({ "league": "Standard", "id": "dump", "deep": false })
                ),
            ],
            "children must be the admitted tuples verbatim, in order"
        );
        let child_ids: Vec<JobId> = children.iter().map(|(id, ..)| *id).collect();
        assert_eq!(payload["child_jobs"], json!(child_ids));
        // Children run as the parent's account, and their responses landed
        // in that account's store file.
        assert!(
            children
                .iter()
                .all(|(_, _, _, a)| a.as_deref() == Some(ALICE_ID))
        );
        let store = FactsWriter::open(&account_path(&dir, "Alice#1234")).unwrap();
        assert_eq!(store.status().unwrap().responses, 2);
        drop(store);
        door.finish().await;
    });
}

/// A tab's body as GGG answers its stash GET, with an item of its own.
fn tab_body(id: &str) -> Value {
    json!({ "stash": {
        "id": id, "name": id, "type": "PremiumStash", "index": 0,
        "items": [ { "id": format!("item-of-{id}"), "name": "", "typeLine": "Chaos Orb" } ],
    } })
}

/// The scenario's own transport for two tabs, `a` and `b`, of Standard:
/// every `HEAD` a 204 with a policy, `a`'s GET its body at once, and
/// `b`'s announced on `arrived` and answered with its body only once
/// `release` fires; any other request is failed in words naming it.
fn two_tabs_server(arrived: oneshot::Sender<()>, release: oneshot::Receiver<()>) -> Server {
    let held = Mutex::new(Some((arrived, release)));
    Server::own(move |request: HttpRequest| {
        let headers = "X-Rate-Limit-Policy: stash-request-limit\r\nX-Rate-Limit-Rules: Account\r\n\
                       X-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
        let ok = |id: &str| {
            let body = tab_body(id).to_string();
            Reply::Bytes(response_text("200 OK", "application/json", headers, &body))
        };
        let answer = match (request.method.as_str(), request.path.as_str()) {
            ("HEAD", _) => Ok(reply("204 No Content", headers, "")),
            ("GET", "/stash/Standard/a") => Ok(ok("a")),
            ("GET", "/stash/Standard/b") => {
                let (arrived, release) = held.lock().unwrap().take().expect("b is fetched once");
                arrived.send(()).unwrap();
                Err((release, ok("b")))
            }
            (method, path) => Ok(Reply::Failed(format!(
                "the two tabs' server expected their GETs, and {method} {path} came"
            ))),
        };
        async move {
            match answer {
                Ok(reply) => reply,
                Err((release, reply)) => {
                    let _ = release.await;
                    reply
                }
            }
        }
    })
}

/// A finished child of a running apply gives its result, the tab's
/// body, and the same result once the apply has ended: its outcome is
/// read from the table once its row is written (#461), not only once
/// its tree has left memory. Through the door: Alice's live session,
/// the apply of two stash children a client's `Submit`, the scenario's
/// own transport answering the first tab's GET at once and holding the
/// second's until released. While the second is held the first child's
/// `Result` is its success with the tab's body and the apply is still
/// running; after the release and the apply's end, the first child's
/// `Result` is the same, whole.
#[test]
fn a_finished_child_of_a_running_apply_gives_its_result_before_and_after_the_apply_ends() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    let store_dir = TestPath::dir();
    let (arrived_tx, arrived) = oneshot::channel();
    let (release, release_rx) = oneshot::channel();
    Door::open(
        two_tabs_server(arrived_tx, release_rx),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .store_dir(store_dir.to_path_buf())
    .sessions(sessions)
    .run(|mut door| async move {
        let tab = |id: &str| json!({ "kind": "stash", "params": { "league": "Standard", "id": id, "deep": false } });
        let apply = Request::Submit {
            kind: "apply".into(),
            params: json!({ "jobs": [tab("a"), tab("b")] }),
            priority: 0,
            submitted_by: "test".into(),
            account: Some(ALICE_ID.into()),
        };
        let id = match door.request(apply).await {
            Response::Submitted { id } => id,
            other => panic!("the apply answered {other:?}"),
        };
        door.await_behind_own_holds("awaiting the second tab's GET", arrived)
            .await
            .expect("the server announces the second tab's GET");
        let mut children: Vec<JobId> = door
            .every_job()
            .await
            .iter()
            .filter(|job| job.parent == Some(id))
            .map(|job| job.id)
            .collect();
        children.sort_unstable();
        let first = children[0];
        let (info, _) = door.await_terminal_behind_own_holds(first).await;
        assert_eq!(info.state, JobState::Done, "{info:?}");
        let during = door.request(Request::Result { id: first }).await;
        let Response::Result {
            outcome: Outcome::Success { payload },
            ..
        } = &during
        else {
            panic!("the first child's result while the apply runs: {during:?}")
        };
        assert_eq!(payload["stash"], tab_body("a")["stash"], "{payload}");
        match door.request(Request::Status { id }).await {
            Response::Status { job } => assert_eq!(job.state, JobState::Running, "{job:?}"),
            other => panic!("the apply's status answered {other:?}"),
        }
        release.send(()).unwrap();
        let (apply, outcome) = door.await_terminal(id).await;
        assert_eq!(apply.state, JobState::Done, "{outcome:?}");
        let after = door.request(Request::Result { id: first }).await;
        assert_eq!(
            serde_json::to_value(&after).unwrap(),
            serde_json::to_value(&during).unwrap(),
            "the first child's result, before and after the apply ended"
        );
        door.finish().await;
    });
}

/// A parent that has ended is never finished again, whatever it holds:
/// `maybe_finish_parent` finishes an open parent alone. A root runs over
/// a parent whose one child has ended, so the parent ends with its tally
/// and stays in memory under the live root, its outcome on disk; it is
/// then given a held result, which no path of the daemon leaves on an
/// ended job (a restored row's is dropped), and asked to finish. It stays
/// as it ended, its result its first, and it is not asked to end again,
/// which would change nothing but say so in the log (`Daemon::end`). A
/// component test: the held result on an ended job is fabricated.
#[tokio::test]
async fn a_finished_parent_is_never_finished_again() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let start = |id: JobId| {
        let mut s = daemon.shared.lock().unwrap();
        let entry = s.jobs.get_mut(&id).unwrap();
        entry.start(daemon.unix_now());
        assert!(daemon.persist(entry));
    };
    let root = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    start(root);
    let parent = daemon.submit_child(root, "sleep", json!({})).unwrap();
    start(parent);
    let child = daemon.submit_child(parent, "sleep", json!({})).unwrap();
    daemon.start_and_finish(child, Outcome::Success { payload: json!({}) });
    daemon.conclude(
        parent,
        Outcome::Success {
            payload: json!({ "ended": "once" }),
        },
    );
    let first = held(&daemon, parent).unwrap();
    assert_eq!(first.0.state, JobState::Done, "{first:?}");
    daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get_mut(&parent)
        .expect("the live root keeps it")
        .hold(Some(Outcome::Success {
            payload: json!({ "ended": "twice" }),
        }));
    daemon.maybe_finish_parent(parent);
    let again = held(&daemon, parent).unwrap();
    assert_eq!(
        serde_json::to_value(&again).unwrap(),
        serde_json::to_value(&first).unwrap(),
        "the parent as it first ended"
    );
    let text = std::fs::read_to_string(&*log).unwrap();
    assert!(
        !text.contains("asked to end again"),
        "the parent is not asked to end again: {text}"
    );
    finish_harness(None, &log);
}

#[tokio::test]
async fn a_cancelled_parent_cannot_gain_children() {
    // The race: cancel() enumerates children while the fan-out loop
    // keeps submitting. submit_child refuses under the same lock
    // cancel takes.
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let parent = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "t1", "deep": true }),
            0,
            "t".into(),
            None,
        )
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        s.jobs.get_mut(&parent).unwrap().start(daemon.unix_now());
    }
    daemon.cancel(parent).unwrap();
    let err = daemon.submit_child(parent, "stash", json!({})).unwrap_err();
    assert!(err.message.contains("cancelled"), "{err}");
    finish_harness(None, &log);
}

#[tokio::test]
async fn a_parent_cancelled_after_its_last_child_is_not_a_success() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let parent = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "t1", "deep": true }),
            0,
            "t".into(),
            None,
        )
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        s.jobs.get_mut(&parent).unwrap().start(daemon.unix_now());
    }
    let _child = daemon.submit_child(parent, "stash", json!({})).unwrap();
    // The cancellation lands after the fan-out submitted its last
    // child but before the parent's own outcome is installed.
    daemon.cancel(parent).unwrap();
    daemon.conclude(
        parent,
        Outcome::Success {
            payload: json!({ "tabs_listed": 1 }),
        },
    );
    let (info, outcome) = held(&daemon, parent).unwrap();
    assert_eq!(info.state, JobState::Cancelled, "never a success");
    assert!(matches!(outcome, Some(Outcome::Cancelled)));
    finish_harness(None, &log);
}

#[tokio::test]
async fn cancelled_children_do_not_make_a_parent_successful() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let parent = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "t1", "deep": true }),
            0,
            "t".into(),
            None,
        )
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        s.jobs.get_mut(&parent).unwrap().start(daemon.unix_now());
    }
    let child = daemon.submit_child(parent, "stash", json!({})).unwrap();
    daemon.cancel(child).unwrap();
    daemon.conclude(parent, Outcome::Success { payload: json!({}) });
    let Outcome::Failure {
        error,
        kind: Some(FailureKind::Children),
        ..
    } = held(&daemon, parent).unwrap().1.unwrap()
    else {
        panic!("a parent with cancelled children must not succeed")
    };
    assert!(error.contains("cancelled"), "{error}");
    finish_harness(None, &log);
}

#[tokio::test]
async fn a_cancellation_pending_at_finish_wins_the_terminal_state() {
    // The gap this pins: a caller (conclude, maybe_finish_parent)
    // computes an outcome, releases the lock, and a cancel lands
    // before finish takes the final lock. The stale success must not
    // be written.
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let id = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        s.jobs.get_mut(&id).unwrap().start(daemon.unix_now());
    }
    daemon.cancel(id).unwrap();
    daemon.finish(
        id,
        Outcome::Success {
            payload: json!({ "stale": true }),
        },
    );
    let (info, outcome) = held(&daemon, id).unwrap();
    assert_eq!(info.state, JobState::Cancelled);
    assert!(matches!(outcome, Some(Outcome::Cancelled)));
    finish_harness(None, &log);
}

/// C23: cancelling a parent cancels every descendant. A waiting child
/// and a waiting grandchild end cancelled at once, sending nothing; a
/// running child is asked to stop, and its work coming back after is no
/// success. A component test: a running child needs its start forced,
/// which no request orders.
#[tokio::test]
async fn cancelling_a_parent_cancels_its_descendants() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let parent = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "t1", "deep": true }),
            0,
            "t".into(),
            None,
        )
        .unwrap();
    let start = |id: JobId| {
        let mut s = daemon.shared.lock().unwrap();
        s.jobs.get_mut(&id).unwrap().start(daemon.unix_now());
    };
    start(parent);
    let waiting = daemon.submit_child(parent, "stash", json!({})).unwrap();
    let running = daemon.submit_child(parent, "stash", json!({})).unwrap();
    start(running);
    let grandchild = daemon.submit_child(running, "stash", json!({})).unwrap();

    daemon.cancel(parent).unwrap();
    for id in [waiting, grandchild] {
        let (info, outcome) = held(&daemon, id).unwrap();
        assert_eq!(info.state, JobState::Cancelled, "descendant {id}");
        assert!(matches!(outcome, Some(Outcome::Cancelled)), "{outcome:?}");
    }
    assert!(
        daemon.shared.lock().unwrap().jobs[&running].cancel_requested(),
        "the running child was not asked to stop"
    );

    // The running child's work and then the parent's come back: both
    // end cancelled.
    daemon.conclude(running, Outcome::Success { payload: json!({}) });
    daemon.conclude(parent, Outcome::Success { payload: json!({}) });
    for id in [running, parent] {
        let (info, outcome) = held(&daemon, id).unwrap();
        assert_eq!(info.state, JobState::Cancelled, "job {id}");
        assert!(matches!(outcome, Some(Outcome::Cancelled)), "{outcome:?}");
    }
    finish_harness(None, &log);
}

/// C231 (a moot job ends skipped): a skipped child fails no parent, and
/// every parent's end counts and names it. Done beside skipped, the
/// parent ends done, the tally in its payload; a failed child, or a
/// cancelled one, fails it in a sentence that counts the skipped and
/// says why; a held failure of the parent's own keeps its sentence and
/// its kind, its tally counting them. A component test: each child's end
/// is given, as the judgment that skips one is the `c227_` tests'.
#[tokio::test]
async fn c231_a_parent_counts_its_skipped_children_whatever_its_end() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let skipped = || Outcome::Skipped {
        reason: "not sent: the stash listing names no tab".into(),
    };
    let done = || Outcome::Success { payload: json!({}) };
    let failed = || Outcome::failure(FailureKind::NotFound, "GET /stash/Standard/t9 returned 404");
    let held_failure = || Outcome::failure(FailureKind::Interrupted, "interrupted mid fan-out");
    // the parent's own end, its children's ends, then what it ends as:
    // its state, its sentence where it fails, and its kind
    type Case = (
        Outcome,
        Vec<Outcome>,
        JobState,
        Option<&'static str>,
        Option<FailureKind>,
    );
    let cases: [Case; 4] = [
        (done(), vec![done(), skipped()], JobState::Done, None, None),
        (
            done(),
            vec![done(), failed(), skipped()],
            JobState::Failed,
            Some(
                "1 of 3 child jobs failed, 1 done, 1 skipped, which the account's stored \
                 listing does not name",
            ),
            Some(FailureKind::Children),
        ),
        (
            done(),
            vec![Outcome::Cancelled, skipped()],
            JobState::Failed,
            Some(
                "1 of 2 child jobs were cancelled, 1 skipped, which the account's stored \
                 listing does not name",
            ),
            Some(FailureKind::Children),
        ),
        (
            held_failure(),
            vec![done(), skipped()],
            JobState::Failed,
            Some("interrupted mid fan-out"),
            Some(FailureKind::Interrupted),
        ),
    ];
    for (own, ends, state, sentence, kind) in cases {
        let parent = daemon
            .submit("sleep".into(), json!({}), 0, "t".into(), None)
            .unwrap();
        {
            let mut s = daemon.shared.lock().unwrap();
            let entry = s.jobs.get_mut(&parent).unwrap();
            entry.start(daemon.unix_now());
            assert!(daemon.persist(entry));
        }
        let children: Vec<JobId> = ends
            .iter()
            .map(|_| daemon.submit_child(parent, "sleep", json!({})).unwrap())
            .collect();
        daemon.conclude(parent, own);
        let mut tally = Children::default();
        for (&child, end) in children.iter().zip(ends) {
            match &end {
                Outcome::Success { .. } => tally.done += 1,
                Outcome::Failure { .. } => (tally.failed, tally.failed_ids) = (1, vec![child]),
                Outcome::Cancelled => tally.cancelled += 1,
                Outcome::Skipped { .. } => (tally.skipped, tally.skipped_ids) = (1, vec![child]),
            }
            if matches!(end, Outcome::Cancelled) {
                daemon.cancel(child).unwrap();
            } else {
                daemon.start_and_finish(child, end);
            }
        }
        let (info, outcome) = held(&daemon, parent).unwrap();
        let outcome = outcome.expect("the parent ended");
        assert_eq!(info.state, state, "{outcome:?}");
        let read = match &outcome {
            Outcome::Success { payload } => {
                assert_eq!(sentence, None);
                serde_json::from_value(payload["children"].clone()).unwrap()
            }
            Outcome::Failure {
                error,
                kind: read_kind,
                children: Some(children),
                ..
            } => {
                assert_eq!((Some(error.as_str()), *read_kind), (sentence, kind));
                children.clone()
            }
            other => panic!("the parent carries its tally: {other:?}"),
        };
        assert_eq!(read, tally, "{outcome:?}");
    }
    finish_harness(None, &log);
}
