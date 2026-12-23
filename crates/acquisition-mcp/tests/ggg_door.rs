//! C14 at the MCP boundary (agent traffic against GGG is allowed; the
//! daemon is the single gate) with C88 (no rule on who starts a
//! real-mode daemon): in real-GGG mode a spending tool of `acq-mcp`
//! starts the daemon it needs, as the CLI does, and what stands between
//! the agent and GGG is that daemon's own gate. Pinned in the mode it
//! opens, under rails that send nothing: the daemon's ceiling is zero,
//! so it refuses every send before it could happen (`rails.rs`), no
//! login exists and no keyring is read. The account's store is seeded
//! so the call passes its offline gates and reaches the daemon's door:
//! written by the store crate, sent by no one.

use crate::harness;

use std::path::Path;

use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter, Index};
use harness::Mcp;
use serde_json::json;

const USER: &str = "Refusal#0001";
const UUID: &str = "00000000-0000-4000-8000-00000000c013";

/// What a login leaves on disk for provider `ggg`, with no login and no
/// daemon: the index entry and the facts file's account identity (the
/// one profile response a login lands). Nothing is listed, so a policy
/// over the league plans the stash listing — one request owed.
fn seed_ggg_account(base: &Path) {
    let dir = base.join("store").join("ggg");
    std::fs::create_dir_all(&dir).unwrap();
    let at = harness::now();
    let mut index = Index::load(&dir).unwrap();
    index.record_login(USER, UUID, false, at).unwrap();
    let mut store = FactsWriter::open(&account_path(&dir, USER)).unwrap();
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": UUID, "name": USER }),
            at,
        )
        .unwrap();
}

/// The words a real-mode daemon refuses to start in when this OS user
/// already runs one (C132, the real-mode lock): the user's own daemon,
/// or another suite's test of the lock.
const LOCK_HELD: &str = "one real-mode daemon per OS user";

/// The world's log, made empty. A daemon the lock refuses makes no file,
/// its log among them, and adds its refusal to a log that stands: without
/// one, a server in a world no daemon has run in can say only that its
/// daemon exited.
fn made_log(base: &Path) {
    let world = acquisition_store::world::World::observe_at(&base.join("store")).unwrap();
    let dir = base.join("logs").join(world.id()).join("ggg");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("daemon.log"), "").unwrap();
}

/// Stops the world's daemon when the test ends, however it ends: a
/// real-mode daemon left behind by a failed assertion would hold this OS
/// user's real-mode lock until it idled out. Declared after the scratch
/// directory, so it runs before that is removed.
struct StopsTheDaemon<'a>(&'a Path, &'a [(&'a str, &'a str)]);

impl Drop for StopsTheDaemon<'_> {
    fn drop(&mut self) {
        let _ = harness::acq_with(self.0, &["daemon", "stop", "--json"], self.1);
    }
}

#[test]
fn c14_in_real_mode_a_spending_tool_starts_the_daemon_and_the_daemon_is_the_gate() {
    let scratch = harness::scratch("m8g");
    let base = scratch.0.clone();
    let real = [("ACQ_PROVIDER", "ggg"), ("ACQ_MAX_SENDS", "0")];

    seed_ggg_account(&base);
    made_log(&base);
    let _stops = StopsTheDaemon(&base, &real);
    let mut mcp = Mcp::start(&base, &real);
    assert!(harness::no_daemon_appeared(&base));

    // submit_job reaches the door and the door starts a daemon. The job
    // itself is refused by that daemon, the gate: the account has no
    // session, since a login is a person's act and none was made.
    let msg = mcp.expect_err("submit_job", json!({ "kind": "stashes" }));
    eprintln!("what the server said of the job, verbatim:\n{msg}");
    if msg.contains(LOCK_HELD) {
        // The lock is held outside this test, so the daemon this server
        // started was refused by name: the start was made, which is the
        // property, and the one gate per OS user held.
        return;
    }
    assert!(
        !msg.contains("never starts one") && !msg.contains("no daemon running"),
        "the server did not start a daemon in real mode: {msg}"
    );
    let status = mcp.expect_ok("daemon_status", json!({}));
    assert_eq!(status["running"], true, "{status}");
    assert_eq!(status["compatible"], true, "{status}");
    assert_eq!(status["provider"], "ggg", "{status}");
    assert_eq!(status["rails"]["max_sends"], 0, "{status}");
    assert_eq!(status["rails"]["sends"], 0, "{status}");
    assert!(
        msg.contains("not logged in") || msg.contains("not_logged_in") || msg.contains("acq auth"),
        "the daemon's refusal names the login a person makes: {msg}"
    );

    let _ = mcp.child.kill();
    let out = harness::acq_with(&base, &["daemon", "stop", "--json"], &real);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // The other absence stays: under `ACQ_NO_SPAWN=1` the knob is named.
    let mut mcp = Mcp::start(&base, &[("ACQ_NO_SPAWN", "1")]);
    let msg = mcp.expect_err("submit_job", json!({ "kind": "sleep" }));
    assert!(msg.contains("ACQ_NO_SPAWN"), "{msg}");
    let _ = mcp.child.kill();
}
