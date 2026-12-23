//! C10's observation tier through the real binary: an observer never spawns or
//! replaces a daemon, and reports absence, contract mismatch, artifact mismatch
//! and provider mismatch distinctly (C84). The trap the first test pins: `acq
//! daemon status` typed in a shell wanting the mock while a real-mode daemon
//! runs must not replace it with a mock one. Provider mismatch is staged by a
//! mock daemon observed from a client that wants ggg. The artifact dimension is
//! staged with one build's binaries (the second test): a copy of `acq` whose
//! sibling `acqd` is another file sees the running daemon as another artifact,
//! a copy whose sibling is a copy of `acqd` sees the same one by hash, and a
//! copy with no sibling at all matches nothing. The contract dimension takes
//! the same path (`DaemonId::verdict`) and is pinned at the unit level and in
//! the client's contract tests, where a scripted peer can claim any contract.
//!
//! `ACQ_PROVIDER=ggg` appears here only on observing and stopping commands,
//! which cannot spawn by construction: no daemon in real mode ever exists
//! in this test, and nothing reaches GGG.

use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::harness;

use harness::{
    acq, acqd, command, command_of, scratch_tmp, sockets_under, sole_json, start_daemon, text,
};

/// The same command from a shell that wants the real provider. Only
/// observing and stopping verbs are run this way (module doc).
fn acq_wanting_ggg(base: &Path, args: &[&str]) -> Output {
    command(base, args)
        .env("ACQ_PROVIDER", "ggg")
        .output()
        .expect("spawning acq")
}

#[test]
fn c10_observation_never_spawns_or_replaces_and_reports_the_mismatch() {
    let scratch = harness::scratch("obs");
    let base = scratch.0.clone();

    // Absent: reported as a state by `daemon status` and `jobs` (with
    // nothing on disk to read, C45: no world, so `persisted` is null),
    // as an error by `dash` — and none spawns: the world's root is never
    // created (a spawn creates it first, C83), so no socket can derive
    // from it.
    let absent = serde_json::json!({ "running": false, "persisted": null });
    // the list names the person's act that starts one, beside it
    let absent_queue = |mut listed: serde_json::Value| {
        let next = listed.as_object_mut().unwrap().shift_remove("next");
        assert!(next.unwrap().to_string().contains(" acq auth check`"));
        listed
    };
    let out = acq(&base, &["daemon", "status", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out), absent);
    let out = acq(&base, &["jobs", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(absent_queue(sole_json(&out)), absent);
    assert!(
        !base.join("store").exists(),
        "jobs created the world's root — a spawn"
    );
    let out = acq(&base, &["dash", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
    assert!(msg.contains("not running"), "{msg}");
    assert!(
        !base.join("store").exists(),
        "dash created the world's root — a spawn"
    );
    // The dashboard is its snapshot alone: without --json it refuses,
    // naming the snapshot, what it shows, and the verbs that say the
    // daemon and the queue in words, and asks no daemon.
    let out = acq(&base, &["dash"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let said = String::from_utf8_lossy(&out.stderr);
    for remedy in [
        "acq dash --json",
        "each rate-limit policy's windows",
        "acq daemon status",
        "acq jobs --watch",
    ] {
        assert!(said.contains(remedy), "{remedy}: {said}");
    }
    assert!(
        !base.join("store").exists(),
        "dash created the world's root — a spawn"
    );

    // A mock daemon is up. A shell that wants ggg observes it: reported
    // as running and incompatible on the provider dimension alone, with
    // exit 0 — and it is still the same daemon afterwards.
    let (_daemon, pid) = start_daemon(&base);
    // The report's fields are the verbs crate's (`documents.rs`); here,
    // the exit code, the text and that nothing is replaced.
    let out = acq_wanting_ggg(&base, &["daemon", "status", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["pid"], pid);
    // Stays a literal, as every mismatch report below: each names a
    // socket, a pid, paths and digests that vary, and asserts one word.
    let out = acq_wanting_ggg(&base, &["daemon", "status"]);
    assert!(out.status.success(), "{out:?}");
    let shown = text(&out);
    assert!(
        shown.contains("another provider")
            && !shown.contains("another contract")
            && !shown.contains("another artifact"),
        "{shown}"
    );
    assert!(shown.contains("acq daemon stop"), "{shown}");

    // Reading verbs (the dashboard included) and an acting verb from that
    // shell refuse with the same report; nothing is replaced.
    for args in [
        &["jobs", "--json"][..],
        &["dash", "--json"][..],
        &["cancel", "1", "--json"][..],
    ] {
        let out = acq_wanting_ggg(&base, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
        assert!(
            msg.contains("another provider") && msg.contains(&format!("pid {pid}")),
            "{args:?}: {msg}"
        );
    }
    let out = acq(&base, &["daemon", "status", "--json"]);
    let status = sole_json(&out);
    assert_eq!(status["pid"], pid, "the daemon was replaced: {status}");
    assert_eq!(status["compatible"], true, "{status}");

    // `daemon stop` from that shell stops the daemon it would not use —
    // the resolution the reports point at — and says which it stopped.
    let out = acq_wanting_ggg(&base, &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let stopped = sole_json(&out);
    assert_eq!(stopped["pid"], pid, "{stopped}");
    // The socket it was stopped through: this world's, in the scratch
    // runtime directory (C83), gone once the daemon has exited.
    let socket = PathBuf::from(stopped["socket"].as_str().unwrap());
    if cfg!(windows) {
        // A pipe (C112): in the pipe namespace, named by this world.
        assert!(
            socket.to_string_lossy().starts_with(r"\\.\pipe\acq-"),
            "{stopped}"
        );
    } else {
        assert!(
            socket.starts_with(scratch_tmp(&base))
                && socket.extension().is_some_and(|e| e == "sock"),
            "{stopped}"
        );
    }
    let deadline = Instant::now() + Duration::from_secs(120);
    while !matches!(acquisition_client::endpoint::exists(&socket), Ok(false)) {
        assert!(Instant::now() < deadline, "the daemon did not exit");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(sockets_under(&scratch_tmp(&base)).is_empty());
    // Absent again, and the text names the log that daemon left.
    let out = acq(&base, &["daemon", "status"]);
    assert!(out.status.success(), "{out:?}");
    let shown = text(&out);
    assert!(
        shown.contains("last log: ") && shown.contains("daemon.log"),
        "{shown}"
    );
}

/// A copy of the binary under test in `dir`, with `sibling` — if any —
/// placed beside it as `acqd`.
fn stage(dir: &Path, sibling: Option<&Path>) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let acq = dir.join(format!("acq{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(harness::acq_exe(), &acq).unwrap();
    if let Some(sibling) = sibling {
        std::fs::copy(sibling, dir.join(acquisition_client::locator::ACQD)).unwrap();
    }
    acq
}

/// C10: a partial install, a frontend whose sibling `acqd` is
/// not the artifact that runs (staged without a rebuild: a script that
/// `exec`s the built daemon, so the client hashes the script and the
/// daemon its own file). A use verb spawns, judges it another build,
/// replaces it, spawns the same file again and refuses "still, after a
/// respawn"; before it refuses it stops the daemon it started, so no
/// daemon of the world is left bound, counted by the endpoints under the
/// scratch runtime directory. Unix: a script cannot stand as
/// `acqd.exe`; the door's code is the same on both.
#[cfg(unix)]
#[test]
fn c10_a_partial_install_refuses_and_leaves_no_daemon_bound() {
    use std::os::unix::fs::PermissionsExt as _;

    let scratch = harness::scratch("partial");
    let base = scratch.0.clone();
    // A failure below must not leave the daemon for its idle exit.
    let _stop = harness::stop_on_drop(&base);
    // The daemon the script runs is a copy under a path with an
    // apostrophe, so the script's quoting is exercised: unescaped, the
    // shell cannot run it and the test fails before the mismatch.
    let quoted = base.join("it's here");
    std::fs::create_dir_all(&quoted).unwrap();
    let real_acqd = quoted.join("acqd-real");
    std::fs::copy(acqd(), &real_acqd).unwrap();
    let dir = base.join("partial");
    let acq = stage(&dir, None);
    let script = dir.join(acquisition_client::locator::ACQD);
    std::fs::write(
        &script,
        // Single-quoted for the shell, each `'` in the path closed,
        // escaped and reopened.
        format!(
            "#!/bin/sh\nexec '{}' \"$@\"\n",
            real_acqd.display().to_string().replace('\'', r"'\''")
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let out = command_of(
        &acq,
        &base,
        &["submit", "sleep", "--params", r#"{"seconds":0}"#, "--json"],
    )
    .output()
    .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
    assert_eq!(
        sockets_under(&scratch_tmp(&base)),
        Vec::<PathBuf>::new(),
        "a daemon of the world is still bound: {msg}"
    );
    assert!(
        msg.contains("still, after a respawn")
            && msg.contains("was stopped again, so none is left running")
            && msg.contains("build or install them together"),
        "{msg}"
    );
}

/// C84's artifact dimension through the binaries: the running daemon is
/// the `acqd` beside `acq`; a copy of `acq` whose sibling is a copy of
/// that daemon judges it the same artifact (different inode, same bytes:
/// the hash path); one whose sibling is another file judges it another
/// artifact and reports both sides, and never replaces it; one with no
/// sibling matches nothing and says it could not have started it. The
/// compatible report carries the daemon's contract and artifact beside
/// the vitals.
#[test]
fn c84_the_artifact_dimension_is_the_sibling_acqd_this_client_would_start() {
    let scratch = harness::scratch("art");
    let base = scratch.0.clone();
    let (_daemon, pid) = start_daemon(&base);
    let real_acqd = acqd();

    // The binary under test, whose sibling is the daemon itself.
    let out = acq(&base, &["daemon", "status", "--json"]);
    let status = sole_json(&out);
    assert_eq!(status["compatible"], true, "{status}");
    assert!(
        status["contract"].as_str().is_some_and(|c| c.len() == 12),
        "{status}"
    );
    let reported = &status["artifact"];
    assert_eq!(
        Path::new(reported["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        real_acqd.canonicalize().unwrap(),
        "{status}"
    );
    let sha = reported["sha256"].as_str().unwrap().to_string();
    assert!(
        sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
        "{status}"
    );
    // The compatible report says how the daemon's file relates to this client's
    // sibling, and names the sibling; the three dimensions are there in both
    // shapes.
    assert_eq!(status["artifact_relation"], "same_file", "{status}");
    for key in [
        "contract_matches",
        "artifact_matches",
        "provider_matches",
        "world_matches",
    ] {
        assert_eq!(status[key], true, "{key}: {status}");
    }
    // The world (C83): the daemon's canonical root is this shell's store,
    // and the paths this shell resolves are reported beside it.
    assert_eq!(
        status["world"],
        acquisition_store::world::canonical(&base.join("store"))
            .unwrap()
            .display()
            .to_string(),
        "{status}"
    );
    assert_eq!(status["wanted"]["world"], status["world"], "{status}");
    // The socket (C83): derived from the world into the runtime
    // directory — the one file bound there, named by the world's id —
    // the one this shell reached the daemon through.
    let world = acquisition_store::world::World::observe_at(&base.join("store")).unwrap();
    assert_eq!(
        sockets_under(&scratch_tmp(&base)),
        vec![PathBuf::from(status["socket"].as_str().unwrap())],
        "{status}"
    );
    assert!(
        status["socket"]
            .as_str()
            .unwrap()
            .ends_with(&if cfg!(windows) {
                format!("-{}", world.id())
            } else {
                format!("/{}", world.socket_name())
            }),
        "{status}"
    );
    assert!(
        status["log"]
            .as_str()
            .unwrap()
            .starts_with(&base.join("logs").display().to_string()),
        "{status}"
    );
    assert_eq!(
        Path::new(status["wanted"]["acqd"]["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        real_acqd.canonicalize().unwrap(),
        "{status}"
    );
    let out = acq(&base, &["daemon", "status"]);
    let shown = text(&out);
    assert!(
        shown.contains(&sha[..12])
            && shown.contains("this client's sibling")
            && !shown.contains("another copy"),
        "{shown}"
    );

    // A copy of acq beside a copy of acqd: another inode, the same bytes —
    // the same artifact, settled by hash, and reported as a copy: the
    // daemon's path is the original, the sibling is the copy.
    let copy = stage(&base.join("copy"), Some(&real_acqd));
    let copied_acqd = acquisition_store::world::canonical(
        &base.join("copy").join(acquisition_client::locator::ACQD),
    )
    .unwrap();
    let out = command_of(&copy, &base, &["daemon", "status", "--json"])
        .output()
        .unwrap();
    let status = sole_json(&out);
    assert_eq!(status["compatible"], true, "{status}");
    assert_eq!(status["pid"], pid, "{status}");
    assert_eq!(status["artifact_relation"], "same_bytes", "{status}");
    assert_eq!(
        Path::new(status["artifact"]["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        real_acqd.canonicalize().unwrap(),
        "the daemon's file is the original: {status}"
    );
    assert_eq!(
        acquisition_store::world::canonical(Path::new(
            status["wanted"]["acqd"]["path"].as_str().unwrap()
        ))
        .unwrap(),
        copied_acqd,
        "the sibling is the copy: {status}"
    );
    let out = command_of(&copy, &base, &["daemon", "status"])
        .output()
        .unwrap();
    let shown = text(&out);
    assert!(
        shown.contains("another copy") && shown.contains(&copied_acqd.display().to_string()),
        "{shown}"
    );

    // A copy of acq beside another file named acqd (here: acq itself):
    // another artifact — reported with both hashes, the daemon left alone.
    let bogus = stage(&base.join("bogus"), Some(harness::acq_exe()));
    let out = command_of(&bogus, &base, &["daemon", "status", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let report = sole_json(&out);
    assert_eq!(report["running"], true, "{report}");
    assert_eq!(report["compatible"], false, "{report}");
    assert_eq!(report["contract_matches"], true, "{report}");
    assert_eq!(report["artifact_matches"], false, "{report}");
    assert_eq!(report["artifact_relation"], "different", "{report}");
    assert_eq!(report["provider_matches"], true, "{report}");
    assert_eq!(report["artifact"]["sha256"], sha, "{report}");
    assert_eq!(
        Path::new(report["wanted"]["acqd"]["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        base.join("bogus")
            .join(acquisition_client::locator::ACQD)
            .canonicalize()
            .unwrap(),
        "{report}"
    );
    assert!(
        report["artifact_mismatch"]
            .as_str()
            .unwrap()
            .contains("another file"),
        "{report}"
    );
    let out = command_of(&bogus, &base, &["daemon", "status"])
        .output()
        .unwrap();
    let shown = text(&out);
    assert!(
        shown.contains("another artifact")
            && !shown.contains("another contract")
            && !shown.contains("another provider")
            && shown.contains("acq daemon stop"),
        "{shown}"
    );
    for args in [&["jobs", "--json"][..], &["cancel", "1", "--json"][..]] {
        let out = command_of(&bogus, &base, args).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        let msg = sole_json(&out)["error"].as_str().unwrap().to_string();
        assert!(
            msg.contains("another artifact") && msg.contains(&format!("pid {pid}")),
            "{args:?}: {msg}"
        );
    }

    // A copy of acq with no acqd beside it: it could not have started the
    // daemon, and says so.
    let alone = stage(&base.join("alone"), None);
    let out = command_of(&alone, &base, &["daemon", "status", "--json"])
        .output()
        .unwrap();
    let report = sole_json(&out);
    assert_eq!(report["compatible"], false, "{report}");
    assert_eq!(report["artifact_matches"], false, "{report}");
    assert_eq!(report["artifact_relation"], "no_sibling", "{report}");
    assert_eq!(report["wanted"]["acqd"], Value::Null, "{report}");
    assert!(
        report["wanted"]["acqd_absent"]
            .as_str()
            .unwrap()
            .contains(&format!("no {} beside", acquisition_client::locator::ACQD)),
        "{report}"
    );
    let out = command_of(&alone, &base, &["version", "--json"])
        .output()
        .unwrap();
    let version = sole_json(&out);
    assert_eq!(version["acqd"], Value::Null, "{version}");
    assert_eq!(version["contract"], status["contract"], "{version}");

    // Nothing above replaced the daemon.
    let out = acq(&base, &["daemon", "status", "--json"]);
    let status = sole_json(&out);
    assert_eq!(status["pid"], pid, "the daemon was replaced: {status}");
    let out = acq(&base, &["daemon", "stop", "--json"]);
    assert!(out.status.success(), "{out:?}");
}
