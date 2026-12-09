//! The world (C83) through the binaries: the world lock and the
//! real-mode lock, each staged with a second daemon that refuses to start
//! and names the holder; a client on another world refusing the daemon
//! and never replacing it (C83, C10); the rails state moving into the
//! world once so a persisted trip survives (a directory macOS clears at
//! reboot would lose it); and the diagnostics under the log directory,
//! bounded by rotation.
//!
//! `ACQ_PROVIDER=ggg` appears here on two daemons the real-mode lock test
//! starts directly, and on the commands that observe and stop them. Nothing
//! reaches GGG: the daemons start with no session (`ACQ_NO_KEYRING=1`,
//! an empty scratch store, so nothing to restore), nothing is submitted
//! to them, and belt and braces, `ACQ_TRIPWIRE=1 ACQ_MAX_SENDS=0` halts
//! every send before it could happen. The real-mode lock is per OS user
//! at a fixed path in the user's own data directory (C132), which no
//! variable the harness moves can relocate, so this test takes the
//! owner's real lock: it contends with any real-mode daemon of his — a
//! live driver's, or the one a bare `acq` spawns and leaves idling — and
//! with this test in a second gate, which is why `AGENTS.md` forbids a
//! bare `acq` or a second gate while the gate runs; the failure names the
//! holder's pid. Both of its daemons are killed when it ends, however it
//! ends, so it never leaves the lock held.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::harness;

use harness::{
    Proc, TEMP_VARS, Transcript, acqd, golden, scratch, scratch_tmp, sockets_under, sole_json, text,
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
/// it running; returns it with its pid.
fn start_daemon(base: &Path, store: &str, env: &[(&str, &str)]) -> (Proc, u64) {
    let mut cmd = daemon_command(base, store);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let child = cmd
        .spawn()
        .unwrap_or_else(|e| panic!("spawning {}: {e}", acqd().display()));
    let daemon = Proc(child, acqd());
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        let mut status = command(base, store, &["daemon", "status", "--json"]);
        for (k, v) in env {
            status.env(k, v);
        }
        let out = status.output().unwrap();
        let status = sole_json(&out);
        if let Some(pid) = status["pid"].as_u64() {
            assert_eq!(status["compatible"], true, "{status}");
            return (daemon, pid);
        }
        assert!(
            Instant::now() < deadline,
            "the daemon ({}) did not come up",
            acqd().display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Start a daemon that is expected to refuse: wait for it to exit and
/// return its exit status and stderr.
fn refused_daemon(mut cmd: Command) -> (std::process::ExitStatus, String) {
    let child = cmd.spawn().expect("spawning acqd");
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut daemon = Proc(child, acqd());
    loop {
        if let Some(status) = daemon.0.try_wait().unwrap() {
            let mut stderr = String::new();
            if let Some(mut pipe) = daemon.0.stderr.take() {
                use std::io::Read as _;
                let _ = pipe.read_to_string(&mut stderr);
            }
            return (status, stderr);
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

/// C83, C31, C132: a second real-mode daemon for this OS user refuses to
/// start whatever its world and whatever its temp, runtime and home
/// variables — `TMPDIR`, `TEMP`, `TMP`, `XDG_RUNTIME_DIR`, `HOME`,
/// `XDG_DATA_HOME`, `USERPROFILE` and `LOCALAPPDATA` all moved from the
/// first's, so a lock derived from any of them would be a second lock —
/// naming the holder and the real-mode lock; a mock daemon on
/// that other world starts, since the lock is real mode's. Nothing reaches
/// GGG (module doc), and the first daemon has sent nothing after the
/// refusal.
#[test]
fn c83_c31_a_second_real_mode_daemon_for_this_user_refuses_naming_the_holder() {
    let scratch = scratch("real");
    let base = &scratch.0;
    let real = [
        ("ACQ_PROVIDER", "ggg"),
        ("ACQ_TRIPWIRE", "1"),
        ("ACQ_MAX_SENDS", "0"),
    ];
    let (_first, pid) = start_daemon(base, "one", &real);
    let out = command(base, "one", &["daemon", "status", "--json"])
        .env("ACQ_PROVIDER", "ggg")
        .output()
        .unwrap();
    let status = sole_json(&out);
    assert_eq!(status["provider"], "ggg", "{status}");
    // Belt and braces (module doc): the ceiling is zero, so `Rails::halted`
    // refuses every send before it could happen (`rails.rs`); the status
    // document reports a halt only once a send has tripped one, so it
    // shows the ceiling, not a cause.
    assert_eq!(status["rails"]["max_sends"], 0, "{status}");
    assert_eq!(status["rails"]["tripwire_enabled"], true, "{status}");
    assert_eq!(status["rails"]["sends"], 0, "{status}");

    // Another world, another socket, real mode, and every variable a temp,
    // runtime, home or data directory is read from moved elsewhere (C132):
    // refused on the real-mode lock all the same, and the refusal names
    // it. The moved home exists, so a lock read from it would be made
    // there and the contender would start.
    // No longer than the harness's own `tmp`, so the socket a contender
    // would bind there stays under the cap (`harness::socket_fits_under`).
    let elsewhere = base.join("t2");
    std::fs::create_dir_all(&elsewhere).unwrap();
    assert_ne!(elsewhere, scratch_tmp(base));
    let mut second = daemon_command(base, "two");
    for (k, v) in &real {
        second.env(k, v);
    }
    for k in TEMP_VARS
        .into_iter()
        .chain(["HOME", "XDG_DATA_HOME", "USERPROFILE", "LOCALAPPDATA"])
    {
        second.env(k, &elsewhere);
    }
    let (status, stderr) = refused_daemon(second);
    eprintln!("the real-mode lock's refusal, verbatim:\n{stderr}");
    assert!(
        !status.success(),
        "the second real-mode daemon started: {stderr}"
    );
    assert!(
        stderr.contains("another real-mode daemon is running for this OS user")
            && stderr.contains(&format!("pid {pid}"))
            && stderr.contains("ggg.lock")
            && stderr.contains("one real-mode daemon per OS user"),
        "{stderr}"
    );
    // The lock it met is not under its own moved directories: the path
    // derives from the OS user's recorded home, not from them.
    assert!(
        !stderr.contains(&elsewhere.display().to_string()),
        "the refusal named a lock under the moved directories: {stderr}"
    );
    // No send: the first daemon's count is still zero.
    let out = command(base, "one", &["daemon", "status", "--json"])
        .env("ACQ_PROVIDER", "ggg")
        .output()
        .unwrap();
    let status = sole_json(&out);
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

    let out = command(base, "one", &["daemon", "stop", "--json"])
        .env("ACQ_PROVIDER", "ggg")
        .output()
        .unwrap();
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
    assert_eq!(sole_json(&out), absent);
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

/// C83: the rails state persists in the world — a trip written there
/// halts the next daemon on that root; `reset-tripwire` with no daemon
/// clears the world's file, clears an empty directory in its place (the
/// daemon refuses to start over one, naming the verb) and names a
/// non-empty one for the hand.
#[test]
fn c83_the_rails_state_lives_in_the_world_and_reset_tripwire_clears_it() {
    let scratch = scratch("rails");
    let base = &scratch.0;
    let env = [("ACQ_TRIPWIRE", "1")];
    let current = base.join("store").join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    std::fs::write(
        &current,
        r#"{"tripped":"429 on GET /stash/Standard (staged trip)"}"#,
    )
    .unwrap();

    let (_daemon, _pid) = start_daemon(base, "store", &env);
    let out = acq_in(base, "store", &["daemon", "status", "--json"], &env);
    let status = sole_json(&out);
    assert_eq!(status["rails"]["tripwire_enabled"], true, "{status}");
    assert!(
        status["rails"]["halted"]
            .as_str()
            .is_some_and(|h| h.contains("staged trip")),
        "the trip in the world was not honoured: {status}"
    );
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &env);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &env);

    // With no daemon, the reset clears the world's file so the next
    // daemon starts clear.
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &env);
    assert!(out.status.success(), "{out:?}");
    let cleared = sole_json(&out);
    assert_eq!(cleared["cleared"], true, "{cleared}");
    // The file is gone, so compare its directory (canonical on both
    // sides) and its name.
    let state = PathBuf::from(cleared["state"].as_str().unwrap());
    assert_eq!(
        state.parent().unwrap().canonicalize().unwrap(),
        current.parent().unwrap().canonicalize().unwrap(),
        "{cleared}"
    );
    assert_eq!(state.file_name(), current.file_name(), "{cleared}");
    assert!(!current.exists(), "the world's rails state was not cleared");
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &env);
    assert_eq!(sole_json(&out)["cleared"], false);

    // A directory in the state file's place: the daemon
    // refuses to start over it, naming this verb; the verb clears an
    // empty one and names a non-empty one for the hand.
    std::fs::create_dir(&current).unwrap();
    let mut cmd = daemon_command(base, "store");
    for (k, v) in &env {
        cmd.env(k, v);
    }
    let (status, stderr) = refused_daemon(cmd);
    assert!(
        !status.success()
            && stderr.contains("could not be read")
            && stderr.contains("reset-tripwire"),
        "{stderr}"
    );
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["cleared"], true);
    assert!(!current.exists(), "the empty directory was cleared");
    std::fs::create_dir_all(current.join("inside")).unwrap();
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &env);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
    assert!(
        msg.contains("not empty") && msg.contains("by hand"),
        "{msg}"
    );
    assert!(
        current.join("inside").exists(),
        "a non-empty directory was touched"
    );
    std::fs::remove_dir_all(&current).unwrap();
}

/// C24 (a dead grant's mark persists until `acq auth`) with C216 (no verb
/// ends a closure): the offline reset clears the trip alone. An earlier
/// build's block mark and closed routes, beside the trip in the same file,
/// are read and dropped and refuse nothing; the dead-grant marks stay; the
/// closures' own file is left as it was. A file nobody can read is still
/// the verb's to remove. Each of its three answers says the trip alone is
/// cleared, or nothing, and that each wait of a closure is at most an
/// hour, then its trial: the golden's
/// words.
#[test]
fn c24_the_offline_reset_clears_the_trip_alone_and_keeps_the_dead_grant_marks() {
    let scratch = scratch("rails-owners");
    let base = &scratch.0;
    let current = base.join("store").join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    std::fs::write(
        &current,
        r#"{"tripped":"429 on GET /stash/Standard","blocked":"Cloudflare answered in GGG's place: 403 on GET stash@A#1 at 2026-10-22T00:00:00.000Z","refresh_failed_by_id":{"u-a":"400 invalid_grant"},"closed_routes_by_id":{"stash@u-a":{"invalid":12,"status":400,"closed_at":1800000000,"cooldown_secs":3600,"until":1800003600}}}"#,
    )
    .unwrap();
    let closures = current.with_file_name("closures.json");
    let staged =
        r#"{"closures":[{"kind":"block","since":1800000000,"secs":120,"until":1800000120}]}"#;
    std::fs::write(&closures, staged).unwrap();
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["cleared"], true);
    assert_eq!(sole_json(&out)["unreadable"], false);
    let held: Value = serde_json::from_str(&std::fs::read_to_string(&current).unwrap()).unwrap();
    assert!(held.get("tripped").is_none_or(|t| t.is_null()), "{held}");
    assert_eq!(
        held["refresh_failed_by_id"]["u-a"], "400 invalid_grant",
        "the dead-grant mark was lost: {held}"
    );
    assert_eq!(
        std::fs::read_to_string(&closures).unwrap(),
        staged,
        "the reset touched a closure"
    );
    // Nothing left to clear: the marks stay, and the verb says so.
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["cleared"], false);
    assert!(current.exists(), "the dead-grant marks keep the file");
    assert_eq!(sole_json(&out)["unreadable"], false);
    // A file nobody can read is still the verb's to remove: the daemon
    // refuses to start over it, naming this verb.
    std::fs::write(&current, "{corrupt").unwrap();
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    assert!(out.status.success(), "{out:?}");
    let removed = sole_json(&out);
    assert_eq!(removed["cleared"], true, "{removed}");
    assert_eq!(removed["unreadable"], true, "{removed}");
    assert!(!current.exists(), "the unreadable state was not removed");
    assert_eq!(std::fs::read_to_string(&closures).unwrap(), staged);

    // The three answers in words: a trip cleared, nothing to clear, and
    // a file removed unread, which never says a trip was cleared.
    let mut t = Transcript::new(base);
    std::fs::write(
        &current,
        r#"{"tripped":"429 on GET /stash/Standard","refresh_failed_by_id":{"u-a":"400 invalid_grant"}}"#,
    )
    .unwrap();
    t.run(
        &["daemon", "reset-tripwire"],
        &[
            "cleared the trip persisted in ",
            ", and nothing else: a closure is no halt: each wait is at most an hour, then one send goes as its trial, whose answer ends the closure or closes it again, and no verb opens it sooner",
        ],
    );
    t.run(
        &["daemon", "reset-tripwire"],
        &["no trip is persisted: nothing cleared; a closure is no halt"],
    );
    std::fs::write(&current, "{corrupt").unwrap();
    let said = t.run(
        &["daemon", "reset-tripwire"],
        &[
            "which could not be read as rails state: whatever it held is gone, a trip or dead-grant marks alike",
            "each wait is at most an hour",
        ],
    );
    let said = String::from_utf8_lossy(&said.stdout);
    assert!(!said.contains("cleared the trip"), "{said}");
    assert!(!current.exists(), "the unreadable state was not removed");
    golden(file!(), "the_offline_reset", &t);
}

/// C83: the offline reset holds the world lock across its read and its
/// write, so no daemon can start between them and have its marks
/// overwritten; while another process holds the lock, it refuses and
/// leaves the file as it was.
#[test]
fn the_offline_reset_holds_the_world_lock() {
    let scratch = scratch("rails-lock");
    let base = &scratch.0;
    let current = base.join("store").join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    let staged = r#"{"tripped":"429 on GET /stash/Standard"}"#;
    std::fs::write(&current, staged).unwrap();
    let world = acquisition_store::world::World::observe_at(&base.join("store")).unwrap();
    let held = acquisition_store::world::Lock::acquire(&world.lock_path()).unwrap();
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(sole_json(&out)["error"].is_string(), "{out:?}");
    // the refusal's words are the golden's (C153): what the lock shows
    // of its holder and no more, a process by its pid that is a daemon
    // or a command that writes the store, with no path, and this command
    // again as the way on under either
    let mut t = Transcript::new(base);
    let refused = t.run(
        &["daemon", "reset-tripwire"],
        &[
            "this store is held by another process (pid ",
            "a daemon or a command that writes the store",
            "nothing was cleared",
            "run `acq daemon reset-tripwire` again",
        ],
    );
    // the pid is this test's own, the holder's: a golden normalises it,
    // so it is asserted here
    let said = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(
        said.contains(&format!("(pid {})", std::process::id())),
        "{said}"
    );
    // and no promise of what the command does when run again, which
    // depends on what it then finds
    for unsaid in [
        "daemon.lock",
        "a daemon took",
        "it asks",
        "clears the halt itself",
    ] {
        assert!(!said.contains(unsaid), "{unsaid:?} is in: {said}");
    }
    golden(file!(), "world_lock_held", &t);
    assert_eq!(std::fs::read_to_string(&current).unwrap(), staged);
    drop(held);
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["cleared"], true);
    assert!(!current.exists());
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
        .record_login(USER, "u-held", false, harness::now(), &[])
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

/// `path` at `mode` until this drops, then back at the mode it had, so
/// the folder can go however the test ends. The daemon harness's
/// `with_mode`, which this crate's tests cannot reach.
#[cfg(unix)]
struct WithMode<'a> {
    path: &'a std::path::Path,
    was: std::fs::Permissions,
}

#[cfg(unix)]
fn with_mode(path: &std::path::Path, mode: u32) -> WithMode<'_> {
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

/// The offline reset names a lock it could not open for what failed,
/// never as a lock another process holds: a read-only world with no
/// daemon in it fails to create its lock file, and the file is left.
#[cfg(unix)]
#[test]
fn the_offline_reset_names_a_lock_it_could_not_open() {
    let scratch = scratch("rails-lock-io");
    let base = &scratch.0;
    let root = base.join("store");
    let current = root.join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    let staged = r#"{"tripped":"429 on GET /stash/Standard"}"#;
    std::fs::write(&current, staged).unwrap();
    let read_only = with_mode(&root, 0o555);
    let out = acq_in(base, "store", &["daemon", "reset-tripwire", "--json"], &[]);
    drop(read_only);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
    assert!(
        msg.contains("could not take the lock")
            && msg.contains("cleared nothing")
            && !msg.contains("held by another process"),
        "{msg}"
    );
    assert_eq!(std::fs::read_to_string(&current).unwrap(), staged);
}

/// The halt's advice follows its kind: a tripwire's persists in the world
/// and waits out the post-violation time before `reset-tripwire`, which
/// says it cleared the trip alone; a ceiling is the lifetime's alone, so
/// `daemon status` sends the reader to the next daemon, never to the
/// reset; a trip beside a ceiling met is advised as both, for the reset
/// lifts the trip alone.
#[test]
fn a_ceiling_halt_is_advised_as_the_lifetimes_and_a_trip_as_a_reset() {
    let scratch = scratch("halts");
    let base = &scratch.0;

    // The mock's open fetch probes its route first: that one send meets a
    // ceiling of one exactly, and the fetch waits behind the halt.
    let ceiling = [("ACQ_TRIPWIRE", "1"), ("ACQ_MAX_SENDS", "1")];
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
            && !said.contains("reset-tripwire"),
        "{said}"
    );
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &ceiling);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &ceiling);

    let trip = [("ACQ_TRIPWIRE", "1")];
    let current = base.join("store").join("mock").join("rails.json");
    std::fs::create_dir_all(current.parent().unwrap()).unwrap();
    std::fs::write(
        &current,
        r#"{"tripped":"429 on GET /stash/Standard (staged trip)"}"#,
    )
    .unwrap();
    let (_daemon, _pid) = start_daemon(base, "store", &trip);
    let said = text(&acq_in(base, "store", &["daemon", "status"], &trip));
    assert!(
        said.contains("staged trip")
            && said.contains("reset-tripwire")
            && said.contains("post-violation"),
        "{said}"
    );
    assert!(!said.contains("ceiling is met too"), "{said}");
    // The reset clears the trip alone, and says what a closure's waits are.
    let mut t = Transcript::new(base).knob("ACQ_TRIPWIRE", Some("1"));
    t.run(
        &["daemon", "reset-tripwire"],
        &[
            "the tripwire's trip cleared, and nothing else",
            "a closure is no halt: each wait is at most an hour, then one send goes as its trial, whose answer ends the closure or closes it again, and no verb opens it sooner",
            "a met send ceiling only a new daemon lifts",
        ],
    );
    golden(file!(), "the_online_reset", &t);
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &trip);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &trip);
    // the trip again, which the reset cleared from the world
    std::fs::write(
        &current,
        r#"{"tripped":"429 on GET /stash/Standard (staged trip)"}"#,
    )
    .unwrap();

    // The trip beside a ceiling already met: the reset lifts the trip
    // alone, so the advice names the ceiling and the next daemon too.
    let both = [("ACQ_TRIPWIRE", "1"), ("ACQ_MAX_SENDS", "0")];
    let (_daemon, _pid) = start_daemon(base, "store", &both);
    let said = text(&acq_in(base, "store", &["daemon", "status"], &both));
    assert!(
        said.contains("staged trip")
            && said.contains("ceiling is met too, and a reset does not lift it")
            && said.contains("the next daemon"),
        "{said}"
    );
    let out = acq_in(base, "store", &["daemon", "stop", "--json"], &both);
    assert!(out.status.success(), "{out:?}");
    wait_stopped(base, "store", &both);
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
