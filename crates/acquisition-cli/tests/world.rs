//! The world (C83) through the binaries: the world lock and the
//! real-mode lock, each staged with a second daemon that refuses to start
//! and names the holder; a client on another world refusing the daemon
//! and never replacing it (C83, C10); the rails state in the world, so a
//! dead grant's mark survives (a directory macOS clears at reboot would
//! lose it); and the diagnostics under the log directory, bounded by
//! rotation.
//!
//! `ACQ_PROVIDER=ggg` appears here on two daemons the real-mode lock test
//! starts directly, and on the commands that observe and stop them. Nothing
//! reaches GGG: the daemons start with no session (`ACQ_NO_KEYRING=1`,
//! an empty scratch store, so nothing to restore), nothing is submitted
//! to them, and belt and braces, `ACQ_MAX_SENDS=0` halts every send
//! before it could happen. The real-mode lock is per OS user
//! at a fixed path in the user's own data directory (C132), which no
//! variable the harness moves can relocate, so this test meets the
//! user's real lock, and whoever holds it: a real-mode daemon of the
//! user's own, or this test in another suite on the machine. It asks
//! only that a real-mode daemon finding the lock held is refused, so it
//! passes beside any holder. While its own first daemon holds the lock,
//! a little under a second, a real-mode daemon the user starts is
//! refused. Its daemons are killed when it ends, however it ends, so it
//! never leaves the lock held.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::harness;

use harness::{
    Proc, TEMP_VARS, Transcript, acqd, golden, offered_line, scratch, scratch_tmp, sockets_under,
    sole_json, text,
};

/// `acq` under one isolation: a store root (the world, whose socket
/// derives from it, C83) and a log directory the caller names under
/// `base`.
fn command(base: &Path, store: &str, args: &[&str]) -> Command {
    harness::command_in(base, store, args)
}

fn acq(base: &Path, store: &str, args: &[&str]) -> Output {
    command(base, store, args).output().expect("spawning acq")
}

/// The daemon's command under the same isolation as `command`, its
/// stderr piped so a refusal can be read (a lazy spawn's would go to the
/// log; a driver captures stderr as this does).
fn daemon_command(base: &Path, store: &str) -> Command {
    harness::daemon_command_at(&acqd(), &base.join(store), base)
}

/// Start a daemon and wait until `acq daemon status` (under `env`) sees
/// it running; returns it with its pid. A daemon that exits first fails
/// the test at once, with what it said.
fn start_daemon(base: &Path, store: &str, env: &[(&str, &str)]) -> (Proc, u64) {
    try_start_daemon(base, store, env).unwrap_or_else(|(status, stderr)| {
        panic!(
            "the daemon ({}) exited at its start ({status}):\n{stderr}",
            acqd().display()
        )
    })
}

/// [`start_daemon`] for a daemon that may refuse: the daemon with its
/// pid once it runs, or its exit status and stderr where it exited
/// first.
fn try_start_daemon(
    base: &Path,
    store: &str,
    env: &[(&str, &str)],
) -> Result<(Proc, u64), (ExitStatus, String)> {
    let mut cmd = daemon_command(base, store);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let child = cmd
        .spawn()
        .unwrap_or_else(|e| panic!("spawning {}: {e}", acqd().display()));
    let mut daemon = Proc(child, acqd());
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(exit) = daemon.0.try_wait().unwrap() {
            return Err((exit, stderr_of(&mut daemon)));
        }
        let mut status = command(base, store, &["daemon", "status", "--json"]);
        for (k, v) in env {
            status.env(k, v);
        }
        let out = status.output().unwrap();
        let status = sole_json(&out);
        if let Some(pid) = status["pid"].as_u64() {
            assert_eq!(status["compatible"], true, "{status}");
            return Ok((daemon, pid));
        }
        assert!(
            Instant::now() < deadline,
            "the daemon ({}) did not come up",
            acqd().display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// What an exited daemon wrote to its piped stderr.
fn stderr_of(daemon: &mut Proc) -> String {
    let mut stderr = String::new();
    if let Some(mut pipe) = daemon.0.stderr.take() {
        use std::io::Read as _;
        let _ = pipe.read_to_string(&mut stderr);
    }
    stderr
}

/// Start a daemon that is expected to refuse: wait for it to exit and
/// return its exit status and stderr.
fn refused_daemon(mut cmd: Command) -> (ExitStatus, String) {
    let child = cmd.spawn().expect("spawning acqd");
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut daemon = Proc(child, acqd());
    loop {
        if let Some(status) = daemon.0.try_wait().unwrap() {
            return (status, stderr_of(&mut daemon));
        }
        assert!(
            Instant::now() < deadline,
            "the second daemon did not exit: it should have refused"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn daemon_log(base: &Path, store: &str, provider: &str) -> PathBuf {
    let world = acquisition_store::world::World::observe_at(&base.join(store)).expect("the world");
    base.join("logs")
        .join(world.id())
        .join(provider)
        .join("daemon.log")
}

/// `acq` under the isolation plus `env`, applied last.
fn acq_in(base: &Path, store: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = command(base, store, args);
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("spawning acq")
}

/// Wait until `acq daemon status` under `env` says nothing is running.
fn wait_stopped(base: &Path, store: &str, env: &[(&str, &str)]) {
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let status = sole_json(&acq_in(base, store, &["daemon", "status", "--json"], env));
        if status["running"] == Value::Bool(false) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the daemon did not exit: {status}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// C83, C6: a second daemon on the same world refuses to start, naming
/// the holder by pid and the lock by path, in its stderr and in the
/// world's log; the first daemon is untouched. The words of a held lock
/// are said only where the lock was found held: a daemon whose world's
/// lock could not be opened says that cause and names no holder.
#[test]
fn c83_a_second_daemon_on_the_same_world_refuses_naming_the_holder() {
    let scratch = scratch("lock");
    let base = &scratch.0;
    let (_first, pid) = start_daemon(base, "store", &[]);
    // the lock by the path a report spells it at, as a person types it
    let lock = acquisition_store::world::canonical(&base.join("store"))
        .unwrap()
        .join("daemon.lock");
    assert!(lock.is_file(), "the world lock file exists");

    // The incumbent's log, grown past the cap while it runs: a contender
    // must not rotate it from under the incumbent (the locks come before
    // the log is touched).
    let log_path = daemon_log(base, "store", "mock");
    // A write handle: Windows lets an append-only one change no length.
    std::fs::OpenOptions::new()
        .write(true)
        .open(&log_path)
        .unwrap()
        .set_len(1u64 << 30)
        .unwrap();

    // Another socket, the same store root: refused on the lock, not on
    // the socket.
    let (status, stderr) = refused_daemon(daemon_command(base, "store"));
    eprintln!("the world lock's refusal, verbatim:\n{stderr}");
    assert!(!status.success(), "the second daemon started: {stderr}");
    assert!(
        !PathBuf::from(format!("{}.1", log_path.display())).exists(),
        "the contender rotated the incumbent's log"
    );
    assert!(
        std::fs::metadata(&log_path).unwrap().len() >= 1u64 << 30,
        "the incumbent's log was replaced"
    );
    assert!(
        // what the lock shows of its holder and no more: a daemon, or a
        // command that writes the store
        stderr.contains("another process holds this world")
            // the lock's own sentence whole: this world's lock by its
            // path, joined to its holder's pid
            && stderr.contains(&format!(
                "{} is held by another process (pid {pid})",
                lock.display()
            ))
            && stderr.contains("it is a daemon, or a command that writes the store")
            && stderr.contains("a daemon starts beside neither")
            // both ways on, in no frontend's words
            && stderr.contains("if a daemon is running, use it or stop it first")
            && stderr.contains("otherwise let the command finish"),
        "{stderr}"
    );
    // The refusal is at the end of a file that is mostly a hole: read
    // the tail only (a gate must not read a gibibyte into memory).
    let log = {
        use std::io::{Read as _, Seek as _, SeekFrom};
        let mut file = std::fs::File::open(&log_path).unwrap();
        let len = file.metadata().unwrap().len();
        file.seek(SeekFrom::Start(len.saturating_sub(4096)))
            .unwrap();
        let mut tail = Vec::new();
        file.read_to_end(&mut tail).unwrap();
        String::from_utf8_lossy(&tail).into_owned()
    };
    assert!(
        log.contains("STARTUP: another process holds this world")
            && log.contains(&format!("pid {pid}")),
        "the refusal reached the incumbent's log (appended, not rotated): {}",
        log.trim_start_matches('\0')
    );
    // A contender under another log directory whose world/provider
    // directory exists but holds no log: refused the same way, and it
    // creates no file there.
    let other_logs = base.join("other-logs");
    let other_log = other_logs
        .join(
            acquisition_store::world::World::observe_at(&base.join("store"))
                .unwrap()
                .id(),
        )
        .join("mock")
        .join("daemon.log");
    std::fs::create_dir_all(other_log.parent().unwrap()).unwrap();
    let mut contender = daemon_command(base, "store");
    contender.env("ACQ_LOG_DIR", &other_logs);
    let (status, stderr) = refused_daemon(contender);
    assert!(
        !status.success() && stderr.contains("another process holds this world"),
        "{stderr}"
    );
    assert!(
        !other_log.exists(),
        "a refused contender created a log under its own directory"
    );

    // The first daemon still answers, and it is the same one.
    let out = acq(base, "store", &["daemon", "status", "--json"]);
    let status = sole_json(&out);
    assert_eq!(status["pid"], pid, "{status}");
    assert_eq!(
        status["world"],
        acquisition_store::world::canonical(&base.join("store"))
            .unwrap()
            .display()
            .to_string(),
        "{status}"
    );
    let out = acq(base, "store", &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");

    // A world whose lock could not be opened, no one holding it (a
    // directory stands at the lock's path): refused for that cause, with
    // what stands there, and with no holder and no holder's remedy, since
    // no daemon stopped and no command finished would free it.
    let blocked = base.join("blocked");
    std::fs::create_dir_all(blocked.join("daemon.lock")).unwrap();
    let (status, stderr) = refused_daemon(daemon_command(base, "blocked"));
    assert!(!status.success(), "a daemon started: {stderr}");
    for said in ["could not take the lock", "daemon.lock", "is a directory"] {
        assert!(stderr.contains(said), "{said:?} is not in: {stderr}");
    }
    for unsaid in [
        "another process",
        "is held",
        "if a daemon is running",
        "let the command finish",
    ] {
        assert!(!stderr.contains(unsaid), "{unsaid:?} is in: {stderr}");
    }
    assert!(
        blocked.join("daemon.lock").is_dir(),
        "the directory is gone"
    );
}

/// C6 (the job queue persists; retired, its rule and reason at
/// `crates/acquisition-daemon/src/daemon/tests/queue.rs`): a daemon that
/// cannot read its queue refuses to start, naming the file and leaving
/// what it holds as it found it. Run on it would restart ids at 1 and
/// reuse them against the table's history once the file came back. Two
/// worlds, one for each of the start's two reads: a `daemon.db` that is
/// not SQLite, which the open refuses, and a queue that opens and holds a
/// waiting row whose priority no job can have, which the restore cannot
/// read.
#[test]
fn c6_a_daemon_that_cannot_read_its_queue_refuses_to_start() {
    use acquisition_store::jobs::{JobDb, JobRow};
    let scratch = scratch("queue");
    let base = &scratch.0;
    let queue = |store: &str| {
        let db = base.join(store).join("mock").join("daemon.db");
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        db
    };
    let refused = |store: &str, at: &str| {
        let (status, stderr) = refused_daemon(daemon_command(base, store));
        assert!(!status.success(), "the daemon started: {stderr}");
        assert!(
            stderr.contains(at)
                && stderr.contains("daemon.db")
                && stderr.contains("will not run without its queue"),
            "{stderr}"
        );
    };

    let unopenable = queue("unopenable");
    let not_a_queue = vec![0x5a_u8; 8192];
    std::fs::write(&unopenable, &not_a_queue).unwrap();
    refused("unopenable", "could not open");
    assert_eq!(
        std::fs::read(&unopenable).unwrap(),
        not_a_queue,
        "the refused start rewrote the file it could not open"
    );

    let unreadable = queue("unreadable");
    JobDb::open(&unreadable)
        .unwrap()
        .upsert(&JobRow {
            id: 7,
            kind: "stash".into(),
            state: "waiting".into(),
            priority: 5,
            submitted_by: "cli".into(),
            parent: None,
            retries: 0,
            account: Some("Exile#1234".into()),
            params: serde_json::json!({ "league": "Standard", "id": "tab7" }),
            outcome: None,
            deferred: None,
            cancel_requested: false,
            submitted_at: 1_700_000_000,
            updated_at: 1_700_000_000,
            started_at: None,
            finished_at: None,
        })
        .unwrap();
    let raw = || rusqlite::Connection::open(&unreadable).unwrap();
    raw()
        .execute("UPDATE jobs SET priority = 256 WHERE id = 7", [])
        .unwrap();
    refused("unreadable", "restore of the persisted queue failed");
    let priority: i64 = raw()
        .query_row("SELECT priority FROM jobs WHERE id = 7", [], |r| r.get(0))
        .unwrap();
    assert_eq!(
        priority, 256,
        "the refused start rewrote the row it could not read"
    );
}

/// C83, C31, C132: a real-mode daemon that finds this OS user's
/// real-mode lock held refuses to start, whatever its world and whatever
/// its temp, runtime and home variables, naming the holder and the lock;
/// a mock daemon on that world starts, since the lock is real mode's.
/// Each of the two real-mode daemons has `TMPDIR`, `TEMP`, `TMP`,
/// `XDG_RUNTIME_DIR`, `HOME`, `XDG_DATA_HOME`, `USERPROFILE` and
/// `LOCALAPPDATA` all moved to a directory of its own, so a lock derived
/// from any of them would be a lock of its own. The first is refused
/// only where the lock is already held outside this test, and that
/// refusal is then the property; where it starts, the second is refused
/// naming it. Nothing reaches GGG (module doc), and the first daemon has
/// sent nothing after the refusal.
#[test]
fn c83_c31_a_second_real_mode_daemon_for_this_user_refuses_naming_the_holder() {
    let scratch = scratch("real");
    let base = &scratch.0;
    // No longer than the harness's own `tmp`, so the socket a daemon binds
    // there stays under the cap (`harness::socket_fits_under`). Each
    // exists, so a lock read from it would be made there and its daemon
    // would start.
    let moved = |name: &str| {
        let elsewhere = base.join(name);
        std::fs::create_dir_all(&elsewhere).unwrap();
        assert_ne!(elsewhere, scratch_tmp(base));
        elsewhere.to_str().unwrap().to_string()
    };
    let (t1, t2) = (moved("t1"), moved("t2"));
    let real = |elsewhere| -> Vec<(&str, &str)> {
        [("ACQ_PROVIDER", "ggg"), ("ACQ_MAX_SENDS", "0")]
            .into_iter()
            .chain(
                TEMP_VARS
                    .into_iter()
                    .chain(["HOME", "XDG_DATA_HOME", "USERPROFILE", "LOCALAPPDATA"])
                    .map(move |k| (k, elsewhere)),
            )
            .collect()
    };
    // The refusal: the words, the lock by name, what it says of the
    // holder (`held`), and no lock under the refused daemon's own moved
    // directories, since the path derives from the OS user's recorded
    // home and not from them.
    let refused = |status: ExitStatus, stderr: &str, held: &str, elsewhere: &str| {
        eprintln!("the real-mode lock's refusal, verbatim:\n{stderr}");
        assert!(!status.success(), "a real-mode daemon started: {stderr}");
        assert!(
            stderr.contains("another real-mode daemon is running for this OS user")
                && stderr.contains(held)
                && stderr.contains("ggg.lock")
                && stderr.contains("one real-mode daemon per OS user"),
            "{stderr}"
        );
        assert!(
            !stderr.contains(elsewhere),
            "the refusal named a lock under the moved directories: {stderr}"
        );
    };

    let one = real(&t1);
    let (_first, pid) = match try_start_daemon(base, "one", &one) {
        Ok(started) => started,
        // The lock is held outside this test: a real-mode daemon of the
        // user's, or this test in another suite. This daemon is the one
        // refused, and a second would race the holder's exit. Its pid
        // is the holder's to write, and a holder just started has not
        // written it yet.
        Err((status, stderr)) => {
            return refused(status, &stderr, "is held by another process (", &t1);
        }
    };
    let status = sole_json(&acq_in(base, "one", &["daemon", "status", "--json"], &one));
    assert_eq!(status["provider"], "ggg", "{status}");
    // Belt and braces (module doc): the ceiling is zero, so `Rails::halted`
    // refuses every send before it could happen (`rails.rs`).
    assert_eq!(status["rails"]["max_sends"], 0, "{status}");
    assert_eq!(status["rails"]["sends"], 0, "{status}");

    // Another world, another socket, real mode, its variables moved
    // elsewhere again: refused on the real-mode lock all the same, naming
    // the first.
    let mut second = daemon_command(base, "two");
    second.envs(real(&t2));
    let (status, stderr) = refused_daemon(second);
    refused(status, &stderr, &format!("(pid {pid})"), &t2);
    // No send: the first daemon's count is still zero.
    let status = sole_json(&acq_in(base, "one", &["daemon", "status", "--json"], &one));
    assert_eq!(status["pid"], pid, "{status}");
    assert_eq!(status["rails"]["sends"], 0, "{status}");
    // The refused contender held no lock, so it made nothing in its world's log
    // directory: its refusal is on stderr alone — there was no log to append to
    // yet.
    assert!(
        !daemon_log(base, "two", "ggg").exists(),
        "a refused contender created its world's log"
    );

    // The same other world in mock mode starts: the lock is real mode's.
    let (_mock, mock_pid) = start_daemon(base, "two", &[]);
    assert_ne!(mock_pid, pid);
    let out = acq(base, "two", &["daemon", "status", "--json"]);
    assert_eq!(sole_json(&out)["provider"], "mock");

    let out = acq_in(base, "one", &["daemon", "stop", "--json"], &one);
    assert!(out.status.success(), "{out:?}");
    let out = acq(base, "two", &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");
}

/// C83, C10, through the binaries: the socket derives from the world,
/// so a shell on another world does not find this daemon at all — its
/// status says not running, a reading verb says so, and a job command
/// starts a daemon of its own on its own socket rather than replacing
/// this one; two worlds run two daemons at once, each shell seeing its
/// own; a shell whose root does not exist has no world, no socket, and
/// creates none by observing; `daemon stop` stops only the shell's own.
#[test]
fn c83_a_shell_on_another_world_has_its_own_rendezvous_and_never_replaces_this_daemon() {
    let scratch = scratch("other");
    let base = &scratch.0;
    std::fs::create_dir_all(base.join("elsewhere")).unwrap();
    let (_daemon, pid) = start_daemon(base, "store", &[]);
    let home = sole_json(&acq(base, "store", &["daemon", "status", "--json"]));
    let home_socket = PathBuf::from(home["socket"].as_str().unwrap());
    assert_eq!(sockets_under(&scratch_tmp(base)), vec![home_socket.clone()]);

    // From another world: not running, and a reading verb says so — with
    // nothing on disk there to read (C45: a root, no ledger).
    let absent = serde_json::json!({ "running": false, "persisted": null });
    let out = acq(base, "elsewhere", &["daemon", "status", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out), absent);
    let out = acq(base, "elsewhere", &["jobs", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let mut listed = sole_json(&out);
    // the person's act that starts one there stands beside it
    let next = listed.as_object_mut().unwrap().shift_remove("next");
    assert!(next.unwrap().to_string().contains("elsewhere"), "{out:?}");
    assert_eq!(listed, absent);
    assert_eq!(
        sockets_under(&scratch_tmp(base)),
        vec![home_socket.clone()],
        "a reading verb spawned a daemon"
    );

    // A job command from there starts that world's daemon — on its own
    // socket, beside this one, which it never touches.
    let sleep = ["submit", "sleep", "--params", r#"{"seconds":0}"#, "--json"];
    let out = acq(base, "elsewhere", &sleep);
    assert!(out.status.success(), "{out:?}");
    let out = acq(base, "elsewhere", &["daemon", "status", "--json"]);
    let other = sole_json(&out);
    let other_pid = other["pid"].as_u64().expect("a daemon for the other world");
    assert_ne!(other_pid, pid, "{other}");
    assert_eq!(other["compatible"], true, "{other}");
    let other_socket = PathBuf::from(other["socket"].as_str().unwrap());
    assert_ne!(other_socket, home_socket, "another world, another socket");
    let mut both = vec![home_socket.clone(), other_socket.clone()];
    both.sort();
    assert_eq!(
        sockets_under(&scratch_tmp(base)),
        both,
        "two worlds, two sockets"
    );
    assert_eq!(
        other["world"],
        acquisition_store::world::canonical(&base.join("elsewhere"))
            .unwrap()
            .display()
            .to_string(),
        "{other}"
    );
    let out = acq(base, "store", &["daemon", "status", "--json"]);
    let status = sole_json(&out);
    assert_eq!(status["pid"], pid, "the daemon was replaced: {status}");
    assert_eq!(status["compatible"], true, "{status}");
    assert_eq!(
        status["socket"],
        home_socket.display().to_string(),
        "{status}"
    );

    // No root: no world, no socket, nothing created.
    let out = acq(base, "nowhere", &["daemon", "status", "--json"]);
    assert_eq!(
        sole_json(&out),
        serde_json::json!({ "running": false, "persisted": null })
    );
    assert!(
        !base.join("nowhere").exists(),
        "observation created the root"
    );

    // Each shell stops its own and only its own.
    let out = acq(base, "elsewhere", &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let stopped = sole_json(&out);
    assert_eq!(stopped["pid"], other_pid, "{stopped}");
    assert_eq!(stopped["compatible"], true, "{stopped}");
    wait_stopped(base, "elsewhere", &[]);
    let out = acq(base, "store", &["daemon", "status", "--json"]);
    assert_eq!(
        sole_json(&out)["pid"],
        pid,
        "the other world's stop reached this daemon"
    );
    let out = acq(base, "store", &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["pid"], pid);
}

/// C83 and C24: the rails state persists in the world, and a dead
/// grant's mark in it survives a restart. An earlier build's halt and
/// block mark beside it halt nothing (C25, no halt outlives its
/// lifetime): the daemon over them is not halted, a job it is given goes
/// to the mock and lands in the journal, and its dead grant stays dead.
/// A state no daemon can read, a file or a directory in the
/// file's place, refuses the start, naming the file,
/// with the remedy for what failed: a read mended, a file not the
/// format removed by hand.
#[test]
fn c83_the_rails_state_lives_in_the_world_and_a_state_no_daemon_reads_refuses_its_start() {
    let scratch = scratch("rails");
    let base = &scratch.0;
    let current = base.join("store").join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    let staged = r#"{"tripped":"429 on GET /stash/Standard","blocked":"Cloudflare answered in GGG's place: 403 on GET stash@A#1 at 2026-10-22T00:00:00.000Z","refresh_failed_by_id":{"u-a":"400 invalid_grant"}}"#;
    std::fs::write(&current, staged).unwrap();

    let journal = harness::journal_path(base);
    let (_daemon, _pid) =
        start_daemon(base, "store", &[("ACQ_JOURNAL", journal.to_str().unwrap())]);
    // The mock's open fetch goes out, and lands in the journal; a daemon
    // that held it back fails here at the deadline, never hangs.
    let out = acq_in(base, "store", &["submit", "fetch", "--detach"], &[]);
    assert!(out.status.success(), "{out:?}");
    // The fetch's GET, answered 200, as the journal holds it: its probe
    // goes first, and a send counted is no GET landed.
    let fetched = |line: &str| {
        serde_json::from_str::<Value>(line).is_ok_and(|sent| {
            sent["method"] == "GET" && sent["path"] == "/fetch" && sent["status"] == 200
        })
    };
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let sent = std::fs::read_to_string(&journal).unwrap_or_default();
        if sent.lines().any(fetched) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the fetch's GET did not land in the journal: {sent}"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let status = sole_json(&acq_in(base, "store", &["daemon", "status", "--json"], &[]));
    assert_eq!(status["rails"]["halted"], Value::Null, "{status}");
    assert!(
        status["rails"]["refresh_failed"]
            .as_str()
            .is_some_and(|marks| marks.contains("u-a: 400 invalid_grant")),
        "the dead grant in the world was not honoured: {status}"
    );
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &[]);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &[]);
    let held: Value = serde_json::from_str(&std::fs::read_to_string(&current).unwrap()).unwrap();
    assert_eq!(
        held["refresh_failed_by_id"]["u-a"], "400 invalid_grant",
        "the dead-grant mark was lost: {held}"
    );

    // A state no daemon can read: a file that is not the format, then a
    // directory in the file's place.
    std::fs::write(&current, "{corrupt").unwrap();
    let corrupt = refused_daemon(daemon_command(base, "store"));
    std::fs::remove_file(&current).unwrap();
    std::fs::create_dir(&current).unwrap();
    let directory = refused_daemon(daemon_command(base, "store"));
    // Each refuses the start, naming the file, with the store's remedy
    // for what failed (its words are the store's reader's test's).
    for ((status, stderr), read_failed) in [(corrupt, false), (directory, true)] {
        assert!(!status.success(), "{stderr}");
        assert!(stderr.contains("rails.json"), "{stderr}");
        let remedy = acquisition_store::world::RailsStateUnread {
            cause: String::new(),
            read_failed,
        }
        .remedy();
        assert!(stderr.contains(remedy), "{remedy:?} is not in: {stderr}");
    }
    std::fs::remove_dir_all(&current).unwrap();
}

/// C193 (a frontend's writes of the facts go through one door, which
/// refuses where a daemon could be hurt), as a person at a terminal reads
/// the door's two refusals: with the world lock held and no daemon of
/// this build holding it, a read whose file is to be migrated first, and
/// `store rebuild`. Each exits 1 with its kind and, in its document's
/// `next`, both ways on, the line that stops a daemon first; the words
/// are the golden's, what the lock shows of its holder by its pid and no
/// path, and a remedy true whichever holds it; the file is left byte for
/// byte; and with the world free the same rebuild runs.
#[test]
fn c193_a_read_and_a_rebuild_where_the_world_is_held_say_what_to_stop() {
    use acquisition_store::index::account_path;
    use acquisition_store::{Endpoint, FactsWriter, Index};
    const USER: &str = "Alice#1234";
    let scratch = scratch("facts-held");
    let base = &scratch.0;
    let mock = base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    Index::load(&mock)
        .unwrap()
        .record_login(USER, "u-held", false, harness::now())
        .unwrap();
    let facts = account_path(&mock, USER);
    FactsWriter::open(&facts)
        .unwrap()
        .record(
            &Endpoint::Profile,
            &serde_json::json!({}),
            200,
            &serde_json::json!({ "uuid": "u-held", "name": USER }),
            harness::now(),
        )
        .unwrap();
    // one version behind: a file this build migrates as it opens it
    {
        let raw = rusqlite::Connection::open(&facts).unwrap();
        let version: i64 = raw
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        raw.pragma_update(None, "user_version", version - 1)
            .unwrap();
    }
    let before = std::fs::read(&facts).unwrap();
    let world = acquisition_store::world::World::observe_at(&base.join("store")).unwrap();
    let held = acquisition_store::world::Lock::acquire(&world.lock_path()).unwrap();
    for (leaf, kind) in [("status", "store"), ("rebuild", "refused")] {
        let out = acq(base, "store", &["--account", USER, "store", leaf, "--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], kind, "{doc}");
        let next = doc["next"].as_str().unwrap();
        assert!(
            next.contains("acq daemon stop") && next.contains("otherwise the other command"),
            "{doc}"
        );
    }
    let mut t = Transcript::new(base);
    let refused = t.run(
        &["--account", USER, "store", "status"],
        &[
            "the file of Alice#1234's items is in an older format",
            "this store is held by another process (pid ",
            "a daemon or a command that writes the store",
            "the holder is not known to be a daemon of this build",
            "the file was left as found",
            "if a daemon is running, stop it with `acq daemon stop`; otherwise let the other command finish; then run this one again",
        ],
    );
    // the pid is this test's own, the holder's: a golden normalises it,
    // so it is asserted here; and no path leads
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(
        said.contains(&format!("(pid {})", std::process::id())),
        "{said}"
    );
    assert!(!said.contains("daemon.lock"), "{said}");
    t.run(
        &["--account", USER, "store", "rebuild"],
        &[
            "this store is held by another process (pid ",
            "a daemon or a command that writes the store",
            "nothing was rebuilt",
            "if a daemon is running, stop it with `acq daemon stop`; otherwise let the other command finish; then run this one again",
        ],
    );
    golden(file!(), "facts_under_a_held_world", &t);
    assert_eq!(std::fs::read(&facts).unwrap(), before, "a refusal wrote");
    drop(held);
    let out = acq(base, "store", &["--account", USER, "store", "rebuild"]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        text(&out).contains("re-extracted columns for 0 items"),
        "{out:?}"
    );
    assert_ne!(std::fs::read(&facts).unwrap(), before, "migrated as opened");
}

/// The halt's advice: a ceiling is the lifetime's alone, so `daemon
/// status` sends the reader to the next daemon; and a command that waits
/// on a job the halt strands ends, naming the halt, rather than wait for
/// a daemon that will send nothing more (C25, C218).
#[test]
fn a_ceiling_halt_is_advised_as_the_lifetimes() {
    let scratch = scratch("halts");
    let base = &scratch.0;

    // The mock's open fetch probes its route first: that one send meets a
    // ceiling of one exactly, and the fetch waits behind the halt.
    let ceiling = [("ACQ_MAX_SENDS", "1")];
    let (_daemon, _pid) = start_daemon(base, "store", &ceiling);
    let out = acq_in(base, "store", &["submit", "fetch", "--detach"], &ceiling);
    assert!(out.status.success(), "{out:?}");
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let status = sole_json(&acq_in(
            base,
            "store",
            &["daemon", "status", "--json"],
            &ceiling,
        ));
        if status["rails"]["halted"].is_string() {
            assert_eq!(offered_line(&status["offers"][0]), "acq jobs", "{status}");
            assert!(
                status["next"]
                    .as_str()
                    .is_some_and(|next| next.contains("acq daemon stop")),
                "{status}"
            );
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the ceiling never halted: {status}"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let said = text(&acq_in(base, "store", &["daemon", "status"], &ceiling));
    assert!(
        said.contains("HALTED: ceiling")
            && said.contains("the next one starts fresh")
            && said.contains("next:   `acq jobs` lists the queued jobs"),
        "{said}"
    );
    let waited = Instant::now();
    let out = acq_in(base, "store", &["submit", "fetch"], &ceiling);
    let refusal = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        refusal.contains("the daemon halted (ceiling: 1 of 1")
            && refusal.contains("waits on disk for it, and `jobs` reads it"),
        "{refusal}"
    );
    assert!(
        waited.elapsed() < Duration::from_secs(60),
        "the wait ended late: {:?}",
        waited.elapsed()
    );
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &ceiling);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &ceiling);
}

/// C83: the log and the default journal live under the log directory,
/// one subdirectory per world and provider, beside a `world` file naming
/// the root; they are bounded — a log over the cap is rotated once at
/// the daemon's start to `daemon.log.1`, and `daemon status` reports the
/// paths.
#[test]
fn c83_diagnostics_live_under_the_log_directory_and_are_bounded() {
    let scratch = scratch("logs");
    let base = &scratch.0;
    std::fs::create_dir_all(base.join("store")).unwrap();
    let log = daemon_log(base, "store", "mock");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    // A log the last lifetime left over the cap — a gibibyte, sparse, so
    // the test stages no bytes and pins no number: the length is what
    // rotation reads (the cap is the daemon's, `daemon/start.rs`).
    let over = 1u64 << 30;
    std::fs::File::create(&log).unwrap().set_len(over).unwrap();

    // This daemon keeps the default journal (no `ACQ_JOURNAL`).
    let mut cmd = daemon_command(base, "store");
    cmd.env_remove("ACQ_JOURNAL");
    let child = cmd.spawn().unwrap();
    let _daemon = Proc(child, acqd());
    let deadline = Instant::now() + Duration::from_secs(120);
    let status = loop {
        let out = acq(base, "store", &["daemon", "status", "--json"]);
        let status = sole_json(&out);
        if status["pid"].is_number() {
            break status;
        }
        assert!(Instant::now() < deadline, "the daemon did not come up");
        std::thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(status["log"], log.display().to_string(), "{status}");
    assert_eq!(
        status["rails"]["journal"],
        log.with_file_name("sends.jsonl").display().to_string(),
        "{status}"
    );
    // The path is the daemon's own report: a shell with another log
    // directory, or none, still learns the file the daemon opened.
    for other in [Some(base.join("elsewhere-logs")), None] {
        let mut cmd = command(base, "store", &["daemon", "status", "--json"]);
        match &other {
            Some(dir) => {
                cmd.env("ACQ_LOG_DIR", dir);
            }
            None => {
                cmd.env_remove("ACQ_LOG_DIR");
            }
        }
        let out = cmd.output().unwrap();
        let status = sole_json(&out);
        assert_eq!(
            status["log"],
            log.display().to_string(),
            "{other:?}: {status}"
        );
        let out = {
            let mut cmd = command(base, "store", &["daemon", "status"]);
            match &other {
                Some(dir) => {
                    cmd.env("ACQ_LOG_DIR", dir);
                }
                None => {
                    cmd.env_remove("ACQ_LOG_DIR");
                }
            }
            cmd.output().unwrap()
        };
        assert!(
            text(&out).contains(&format!("log:    {}", log.display())),
            "{other:?}: {}",
            text(&out)
        );
    }
    let previous = PathBuf::from(format!("{}.1", log.display()));
    assert_eq!(
        std::fs::metadata(&previous).unwrap().len(),
        over,
        "the over-cap log became the previous generation"
    );
    let now = std::fs::read_to_string(&log).unwrap();
    assert!(
        now.len() < 4096,
        "the current log is fresh: {} bytes",
        now.len()
    );
    assert!(
        now.contains("log: rotated") && now.contains("daemon.log.1"),
        "{now}"
    );
    assert!(now.contains("world: "), "{now}");
    let marker = log.parent().unwrap().parent().unwrap().join("world");
    assert_eq!(
        std::fs::read_to_string(&marker).unwrap().trim(),
        acquisition_store::world::canonical(&base.join("store"))
            .unwrap()
            .display()
            .to_string()
    );
    let out = acq(base, "store", &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");

    // A log directory that is not valid UTF-8 refuses the start, before
    // anything is made: the path crosses the wire exactly or not at all.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = std::ffi::OsString::from(std::ffi::OsStr::from_bytes(b"/tmp/acq-\xff-logs"));
        let mut cmd = daemon_command(base, "store");
        cmd.env("ACQ_LOG_DIR", &odd);
        let (status, stderr) = refused_daemon(cmd);
        assert!(
            !status.success()
                && stderr.contains("not valid UTF-8")
                && stderr.contains("ACQ_LOG_DIR"),
            "{stderr}"
        );
        assert!(
            sockets_under(&scratch_tmp(base)).is_empty(),
            "the refused daemon bound the world's socket"
        );
    }
}

/// C83: a socket path over the cap is refused by name — by the daemon
/// before it binds, and by a shell before it connects — rather than by
/// `bind`'s `ENAMETOOLONG`. Staged with a runtime directory deep enough
/// to push the path past 103 bytes. Unix only: a named pipe's name is
/// fixed-length and lives in no directory (C112).
#[cfg(unix)]
#[test]
fn c83_a_socket_path_over_the_cap_is_refused_by_name() {
    let scratch = scratch("cap");
    let base = &scratch.0;
    let deep = base.join("tmp").join("x".repeat(96));
    std::fs::create_dir_all(&deep).unwrap();
    let deep_s = deep.display().to_string();
    let env = [
        ("TMPDIR", deep_s.as_str()),
        ("XDG_RUNTIME_DIR", deep_s.as_str()),
    ];
    let mut cmd = daemon_command(base, "store");
    for (k, v) in &env {
        cmd.env(k, v);
    }
    let (status, stderr) = refused_daemon(cmd);
    assert!(
        !status.success() && stderr.contains("at most 103"),
        "{stderr}"
    );
    assert!(sockets_under(&deep).is_empty());
    let out = acq_in(base, "store", &["daemon", "status", "--json"], &env);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
    assert!(msg.contains("at most 103"), "{msg}");
}

/// C83: a runtime directory the environment names in bytes that are not
/// UTF-8 (Linux permits it in `XDG_RUNTIME_DIR`; `TMPDIR` anywhere)
/// cannot name a socket in a report, so the daemon refuses to start
/// naming the variable, and every JSON surface that would carry the
/// socket — `daemon status`, `daemon stop` — answers C11's total
/// `{"error": …}` with exit 1, never a panic.
#[cfg(unix)]
#[test]
fn c83_a_runtime_directory_that_is_not_utf8_is_refused_by_name_and_never_panics_a_report() {
    use std::os::unix::ffi::OsStrExt;
    let scratch = scratch("utf8");
    let base = &scratch.0;
    std::fs::create_dir_all(base.join("store")).unwrap();
    let mut odd = base.join("tmp").into_os_string();
    odd.push(std::ffi::OsStr::from_bytes(b"-\xff"));
    // The daemon: refused before anything binds.
    let mut cmd = daemon_command(base, "store");
    cmd.env("TMPDIR", &odd).env("XDG_RUNTIME_DIR", &odd);
    let (status, stderr) = refused_daemon(cmd);
    assert!(
        !status.success()
            && stderr.contains("not valid UTF-8")
            && (stderr.contains("XDG_RUNTIME_DIR") || stderr.contains("TMPDIR")),
        "{stderr}"
    );
    // The shells: a total JSON error, exit 1, on both surfaces.
    for verb in [
        &["daemon", "status", "--json"][..],
        &["daemon", "stop", "--json"][..],
    ] {
        let mut cmd = command(base, "store", verb);
        cmd.env("TMPDIR", &odd).env("XDG_RUNTIME_DIR", &odd);
        let out = cmd.output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{verb:?}: {out:?}");
        let text = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(!text.contains("panicked"), "{verb:?}: {text}");
        let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
        assert!(msg.contains("not valid UTF-8"), "{verb:?}: {msg}");
    }
}
