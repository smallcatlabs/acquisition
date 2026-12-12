//! C45 (with no daemon, the ledger on disk; retired, its rule and reason
//! at `crates/acquisition-verbs/tests/daemon.rs`) through the real
//! binary: an observer with no daemon to ask reads
//! the queue from the ledger on disk, and spawns nothing. What `jobs` and
//! `daemon status` answer from it is the verbs crate's
//! (`acquisition-verbs/tests/daemon.rs`); here, the text a person reads.
//! The ledger is seeded through the store crate (the daemon's own
//! writer): two waiting rows (one a child), one recorded running, one
//! done that must not appear.
//! And C6's retention beside it: a result a previous daemon left is
//! served to `result --wait` as to `result`. And C225's words: a job a
//! start finds mid-send reads failed, saying why it is not sent again.

use acquisition_store::jobs::{JobDb, JobRow, daemon_db_path};
use serde_json::json;

use crate::harness;

use harness::{Transcript, acq, golden, scratch_tmp, sockets_under, sole_json, start_daemon, text};

fn row(id: u64, state: &str, parent: Option<u64>, updated_at: i64) -> JobRow {
    JobRow {
        id,
        kind: "stash".into(),
        state: state.into(),
        priority: 5,
        submitted_by: "cli".into(),
        parent,
        retries: 0,
        account: Some("Exile#1234".into()),
        params: json!({ "league": "Standard", "id": format!("tab{id}") }),
        outcome: None,
        deferred: None,
        cancel_requested: false,
        submitted_at: 1_700_000_000,
        updated_at,
        started_at: None,
        finished_at: None,
    }
}

#[test]
fn c45_an_observer_with_no_daemon_reads_the_queue_on_disk() {
    let scratch = harness::scratch("c45");
    let base = scratch.0.clone();

    // The ledger as a mock-mode daemon leaves it: under the world's
    // provider directory (C83).
    let dir = base.join("store").join("mock");
    let db = JobDb::open(&daemon_db_path(&dir)).unwrap();
    db.upsert(&row(1, "waiting", None, 1_700_000_010)).unwrap();
    db.upsert(&JobRow {
        started_at: Some(1_700_000_001),
        ..row(2, "running", None, 1_700_000_030)
    })
    .unwrap();
    db.upsert(&row(3, "waiting", Some(2), 1_700_000_020))
        .unwrap();
    db.upsert(&JobRow {
        outcome: Some(json!({ "outcome": "success", "payload": { "fetched": 1 } })),
        started_at: Some(1_700_000_001),
        finished_at: Some(1_700_000_005),
        ..row(4, "done", None, 1_700_000_005)
    })
    .unwrap();
    db.checkpoint().unwrap();
    drop(db);

    // The text form: the counts and the shared table, no ETA column
    // filled.
    let mut t = Transcript::new(&base);
    let out = t.run(
        &["jobs"],
        &[
            "2 waiting, 1 recorded running",
            "Standard/tab3",
            "3 jobs on disk: 1 recorded running, 2 waiting; done not recorded",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let shown = text(&out);
    assert!(shown.contains("2 waiting, 1 recorded running"), "{shown}");
    assert!(shown.contains("Standard/tab3"), "{shown}");
    assert!(!shown.contains("tab4"), "a done row was listed: {shown}");
    // C165: each row says when, and one job all its times, from the
    // ledger as a daemon would: a recorded running row its start, a
    // finished job's result its finish beside the payload
    let out = t.run(&["status", "2"], &["job 2: submitted", ", started "]);
    assert!(out.status.success(), "{out:?}");
    let out = t.run(&["result", "4"], &["job 4: submitted", ", finished "]);
    assert!(out.status.success(), "{out:?}");
    golden(file!(), "the_queue_read_from_the_ledger", &t);
    let out = acq(&base, &["daemon", "status", "--json"]);
    assert!(out.status.success(), "{out:?}");

    // Nothing spawned: no socket derived into the scratch runtime
    // directory, and the ledger is untouched.
    assert!(
        sockets_under(&scratch_tmp(&base)).is_empty(),
        "an observer spawned"
    );
    let db = JobDb::open(&daemon_db_path(&dir)).unwrap();
    assert_eq!(db.load().unwrap().len(), 4);
}

/// C6, retention: a job finished by a previous daemon is no longer in
/// the queue, so it has no status, but its result is still served.
/// A `result --wait` that asked for the status first would refuse such a
/// job as unknown while `result` printed it.
#[test]
fn result_wait_serves_a_previous_daemons_result() {
    let scratch = harness::scratch("rwait");
    let base = scratch.0.clone();
    let (daemon, _) = start_daemon(&base);
    let out = acq(
        &base,
        &["submit", "sleep", "--params", r#"{"seconds":0}"#, "--json"],
    );
    assert!(out.status.success(), "{}", text(&out));
    let id = sole_json(&out)["job_id"].as_u64().expect("the job's id");
    assert!(acq(&base, &["daemon", "stop"]).status.success());
    drop(daemon);

    let (_daemon, _) = start_daemon(&base);
    let plain = acq(&base, &["result", &id.to_string(), "--json"]);
    assert!(plain.status.success(), "{}", text(&plain));
    let waited = acq(&base, &["result", &id.to_string(), "--wait", "--json"]);
    assert!(waited.status.success(), "{}", text(&waited));
    assert_eq!(sole_json(&waited), sole_json(&plain));
}

/// C225 as a person reads it: a daemon that starts over a ledger whose
/// row is running, a job that sends, fails it, and its result says that
/// its request had started, that the daemon does not send it again, and
/// the way on. The rule itself is the daemon's
/// (`c225_a_restore_fails_a_running_send_and_finishes_a_parent_whose_children_are_done`);
/// here, the words.
#[test]
fn c225_a_job_found_mid_send_at_a_start_says_why_it_is_not_sent_again() {
    let scratch = harness::scratch("c225");
    let base = scratch.0.clone();
    let dir = base.join("store").join("mock");
    let db = JobDb::open(&daemon_db_path(&dir)).unwrap();
    // A kind that needs no account, so no login stands between the
    // start and the rule.
    db.upsert(&JobRow {
        kind: "leagues".into(),
        account: None,
        params: json!({}),
        started_at: Some(1_700_000_001),
        ..row(1, "running", None, 1_700_000_030)
    })
    .unwrap();
    db.checkpoint().unwrap();
    drop(db);

    let (_daemon, _) = start_daemon(&base);
    let mut t = Transcript::new(&base);
    let out = t.run(
        &["result", "1"],
        &[
            "its request had started when the daemon stopped",
            "GGG may have answered it, so the daemon does not send it again",
            "a new plan asks for whatever is still missing",
        ],
    );
    assert!(!out.status.success(), "a failed job's result: {out:?}");
    golden(
        file!(),
        "a_job_found_mid_send_at_a_start_says_why_it_is_not_sent_again",
        &t,
    );
}
