//! The adapter's part (C122) against a peer that replays a real
//! daemon's hello: `acq daemon status` against one that then never
//! answers its status, or answers one no world on disk can stage, and
//! `acq daemon stop` against one that acknowledges the stop and
//! lingers, or goes. Its own binary: the tests
//! set the process environment (`session`), which the one binary of
//! modules must not (`tools/arch-check.sh`, the layout rule). The
//! bounds themselves are the client crate's (`contract.rs` and
//! `client.rs`, forced at zero); here each expiry is forced by a peer.

mod harness;

use std::path::PathBuf;

use harness::{Transcript, command, golden};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

/// The hello a real daemon of this session's world gave, as a line to
/// replay, its pid, and the world's socket, that daemon stopped and its
/// socket free for a peer to bind.
async fn replayed_hello(s: &harness::Session) -> (String, u64, PathBuf) {
    let (reply, _, pid, socket) = replayed(s).await;
    (reply, pid, socket)
}

/// [`replayed_hello`], with the status that daemon answered next, as a
/// document to change and replay.
async fn replayed(s: &harness::Session) -> (String, Value, u64, PathBuf) {
    replayed_in(s).await.0
}

/// [`replayed`], with the world's id, which its socket's name carries.
async fn replayed_in(s: &harness::Session) -> ((String, Value, u64, PathBuf), String) {
    use acquisition_store::world::World;

    let daemon = harness::start_daemon_in_process(s, &harness::acqd_built()).await;
    let world = World::observe().unwrap();
    let socket = world.socket_path().unwrap();
    let hello = {
        let mut line = serde_json::to_string(&acquisition_protocol::protocol::Bootstrap::Hello {
            version: acquisition_protocol::VERSION.to_string(),
            contract: acquisition_protocol::CONTRACT_REVISION.to_string(),
            world: world.name(),
        })
        .unwrap();
        line.push('\n');
        line
    };
    let (reply, status) = {
        let stream = acquisition_client::endpoint::connect(&socket)
            .await
            .unwrap();
        let (read, mut write) = tokio::io::split(stream);
        let mut read = BufReader::new(read);
        write.write_all(hello.as_bytes()).await.unwrap();
        let mut reply = String::new();
        read.read_line(&mut reply).await.unwrap();
        let mut ask =
            serde_json::to_string(&acquisition_protocol::protocol::Request::DaemonStatus {})
                .unwrap();
        ask.push('\n');
        write.write_all(ask.as_bytes()).await.unwrap();
        let mut status = String::new();
        read.read_line(&mut status).await.unwrap();
        (reply, serde_json::from_str::<Value>(&status).unwrap())
    };
    let pid = serde_json::from_str::<Value>(&reply).unwrap()["pid"]
        .as_u64()
        .expect("the daemon's pid");
    drop(daemon);
    ((reply, status, pid, socket), world.id())
}

/// `acq daemon status` against the stalled peer exits non-zero
/// with the client's refusal on stderr, naming the daemon's pid and the
/// kill line. The bound is the client crate's (`contract.rs`, forced at
/// zero); here the expiry is forced by a peer that never answers, under
/// `ACQ_HELLO_WITHIN=1` on the command, and no wall-clock bound is
/// asserted. The peer replays the hello a real daemon of this world
/// gave, as the verbs crate's diagnosis pin does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_daemon_that_answers_hello_and_not_its_status_is_refused_naming_its_pid() {
    let s = harness::session("stalled");
    let (reply, pid, socket) = replayed_hello(&s).await;

    let mut listener = acquisition_client::endpoint::Listener::bind(&socket).unwrap();
    let peer = tokio::spawn(async move {
        loop {
            let stream = listener.accept().await.unwrap();
            let reply = reply.clone();
            tokio::spawn(async move {
                let (read, mut write) = tokio::io::split(stream);
                let mut lines = BufReader::new(read).lines();
                let _hello = lines.next_line().await.unwrap();
                write.write_all(reply.as_bytes()).await.unwrap();
                let _status = lines.next_line().await.unwrap();
                // Holds the connection, and never answers.
                std::future::pending::<()>().await;
                drop(write);
            });
        }
    });

    let base = s.base.clone();
    let out = tokio::task::spawn_blocking(move || {
        command(&base, &["daemon", "status"])
            .env("ACQ_HELLO_WITHIN", "1")
            .output()
            .expect("spawning acq")
    })
    .await
    .unwrap();
    peer.abort();
    let _ = peer.await;

    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let shown = String::from_utf8_lossy(&out.stderr);
    assert!(
        shown.contains(&format!(
            "(pid {pid}) answered the handshake and then not its status within 1s"
        )) && shown.contains(&format!(
            "stop it by hand (`{} {pid}`) and run the command again",
            if cfg!(windows) {
                "taskkill /F /PID"
            } else {
                "kill"
            }
        )),
        "{shown}"
    );
    assert!(out.stdout.is_empty(), "{out:?}");
}

/// What the peer does once it has acknowledged a stop.
#[derive(Clone, Copy)]
enum OnStop {
    /// Holds the connection and its endpoint while the client does: a
    /// daemon that may still be running.
    Linger,
    /// Removes its endpoint and ends the connection: a daemon gone.
    Go,
}

/// A peer on `socket`, bound before this returns, that answers the
/// first connection's hello with `first` and every later one's with
/// `reply` (a daemon replaced between `daemon stop`'s two looks, where
/// they differ), a stop with `stopping` and then does as `on_stop` says,
/// and any other request with a session status naming `alice`, whose
/// session is not in the keyring (`daemon stop` asks the sessions before
/// it stops). Gone, it removes its endpoint and the task ends.
fn stopping_peer(
    socket: PathBuf,
    first: String,
    reply: String,
    on_stop: OnStop,
) -> tokio::task::JoinHandle<()> {
    let auth = json!({
        "resp": "auth",
        "logged_in": true,
        "pending": false,
        "username": "alice",
        "uuid": "uuid-alice",
        "access_expires_in_seconds": 3500,
        "keyring": "off",
        "provider": "mock",
        "accounts": [{
            "uuid": "uuid-alice",
            "username": "alice",
            "access_expires_in_seconds": 3500,
            "keyring": "off",
        }],
    });
    let auth = format!("{auth}\n");
    let gone = std::sync::Arc::new(tokio::sync::Notify::new());
    let mut listener = acquisition_client::endpoint::Listener::bind(&socket).unwrap();
    tokio::spawn(async move {
        let mut hello = Some(first);
        loop {
            let stream = tokio::select! {
                accepted = listener.accept() => accepted.unwrap(),
                () = gone.notified() => break,
            };
            let answer = hello.take().unwrap_or_else(|| reply.clone());
            let (auth, gone) = (auth.clone(), gone.clone());
            tokio::spawn(async move {
                let (read, mut write) = tokio::io::split(stream);
                let mut lines = BufReader::new(read).lines();
                let Ok(Some(_hello)) = lines.next_line().await else {
                    return;
                };
                write.write_all(answer.as_bytes()).await.unwrap();
                while let Ok(Some(line)) = lines.next_line().await {
                    if !line.contains("\"daemon_stop\"") {
                        write.write_all(auth.as_bytes()).await.unwrap();
                        continue;
                    }
                    write.write_all(b"{\"resp\":\"stopping\"}\n").await.unwrap();
                    match on_stop {
                        // Held until the client ends it, so no instance
                        // of the name outlives the command (on Windows a
                        // name is listed while one is open).
                        OnStop::Linger => while let Ok(Some(_)) = lines.next_line().await {},
                        // The connection ends as this task does; the
                        // endpoint goes with the listener.
                        OnStop::Go => gone.notify_one(),
                    }
                    return;
                }
            });
        }
        drop(listener);
        #[cfg(unix)]
        let _ = std::fs::remove_file(&socket);
    })
}

/// `acq daemon stop` with `args` and `env` against the peer in place,
/// run to its end off the runtime; the peer is then stopped whatever the
/// command did, so a command that never sent the request the peer waits
/// for fails on its own output and never hangs the test.
async fn stop_against(
    base: &std::path::Path,
    peer: tokio::task::JoinHandle<()>,
    args: &'static [&'static str],
    env: &'static [(&'static str, &'static str)],
) -> std::process::Output {
    let base = base.to_path_buf();
    let out = tokio::task::spawn_blocking(move || {
        let mut cmd = command(&base, args);
        for (key, value) in env {
            cmd.env(key, value);
        }
        cmd.output().expect("spawning acq")
    })
    .await
    .unwrap();
    peer.abort();
    let _ = peer.await;
    out
}

/// C144, a stop reports only what it observed, with C137: `acq daemon
/// stop` against a daemon that acknowledges the stop and lingers past
/// the stop's bound, the bound forced at zero (`ACQ_STOP_WITHIN=0`),
/// says on stderr that the daemon may still be running, in the replace
/// path's clause with the seconds the wait was armed with, and the
/// command that tells whether it is; then that the login it held ends
/// when it exits, never that it ended. It exits 1, its `--json` saying
/// `exit_confirmed: false` beside `stopped: true` and the login under
/// `sessions_ending`, `sessions_ended` empty. The same stop seen gone,
/// under the isolation list's bound, exits 0 with `exit_confirmed: true`;
/// there the daemon that named the session was replaced before the stop
/// (another pid), so no session is said to have ended with it. A stop
/// with no daemon listening answers `stopped: false` and `running:
/// false` alone. No
/// wall-clock bound is asserted: the peer decides which.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stop_the_daemon_acknowledged_and_did_not_go_says_so_and_exits_1() {
    let s = harness::session("stop-unseen");
    let (reply, pid, socket) = replayed_hello(&s).await;

    let peer = stopping_peer(socket.clone(), reply.clone(), reply.clone(), OnStop::Linger);
    let base = s.base.clone();
    let t = tokio::task::spawn_blocking(move || {
        let mut t = Transcript::new(&base).knob("ACQ_STOP_WITHIN", Some("0"));
        let out = t.run(
            &["daemon", "stop"],
            &[
                "acknowledged a stop but did not confirm its exit within 0s, so it may still be running: `acq daemon status` says whether it is",
                "its logins not in the keyring end when it exits: alice",
            ],
        );
        // The pid is the golden's placeholder; the daemon it names is the
        // one that acknowledged.
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.starts_with(&format!("the daemon (pid {pid}) ")), "{said}");
        assert!(!said.contains("logged out"), "{said}");
        t
    })
    .await;
    peer.abort();
    let _ = peer.await;
    golden(
        file!(),
        "a_stop_the_daemon_acknowledged_and_did_not_go",
        &t.unwrap(),
    );

    let peer = stopping_peer(socket.clone(), reply.clone(), reply.clone(), OnStop::Linger);
    let out = stop_against(
        &s.base,
        peer,
        &["daemon", "stop", "--json"],
        &[("ACQ_STOP_WITHIN", "0")],
    )
    .await;
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let doc = harness::sole_json(&out);
    assert_eq!(doc["stopped"], json!(true), "{doc}");
    assert_eq!(doc["exit_confirmed"], json!(false), "{doc}");
    assert_eq!(doc["pid"], json!(pid), "{doc}");
    assert_eq!(doc["sessions_ending"], json!(["alice"]), "{doc}");
    assert_eq!(
        doc["sessions_ended"],
        json!([]),
        "nothing confirmed ended: {doc}"
    );

    // Gone, and the daemon that named the session was another pid.
    let mut replaced: Value = serde_json::from_str(&reply).unwrap();
    replaced["pid"] = json!(pid + 1);
    let peer = stopping_peer(socket, format!("{replaced}\n"), reply, OnStop::Go);
    let out = stop_against(&s.base, peer, &["daemon", "stop", "--json"], &[]).await;
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let doc = harness::sole_json(&out);
    assert_eq!(doc["stopped"], json!(true), "{doc}");
    assert_eq!(doc["exit_confirmed"], json!(true), "{doc}");
    assert_eq!(doc["pid"], json!(pid), "{doc}");
    assert_eq!(doc["sessions_ended"], json!([]), "{doc}");
    assert_eq!(doc["sessions_ending"], json!([]), "{doc}");

    // With no daemon listening, the answer is those two keys alone.
    let out = command(&s.base, &["daemon", "stop", "--json"])
        .output()
        .expect("spawning acq");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        harness::sole_json(&out),
        json!({ "stopped": false, "running": false })
    );
}

/// C216 (the ladder), as `acq daemon status` says it: each closure in the
/// status in one rendering, its kind in words, its routes or every route,
/// since when, for how long, until when or that its trial is out, and that
/// nothing is to be run, for each wait is at most an hour, then its trial;
/// a block's job is not to
/// be submitted again, a run's league is listed again once it reopens,
/// and a closure at the hour's cap no longer keeps the daemon up. The
/// peer replays a real daemon's hello and status with three closures put
/// in its rails: a block over every route, a 429's over an account's two
/// stash routes at the cap, and a run whose trial is out, a send on the
/// wire, which no world on disk can stage (a start stands such a closure
/// again, C217). Each end is far enough from a minute's edge that the
/// words do not move while the command runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_status_with_closures_says_each_and_that_nothing_opens_it() {
    let s = harness::session("closures");
    let ((reply, mut status, _pid, socket), world) = replayed_in(&s).await;
    let now = harness::now();
    status["uptime_seconds"] = json!(61);
    // The harness's own look at the daemon may not have hung up yet.
    status["connections"] = json!(1);
    status["rails"]["closures"] = json!([
        {
            "kind": "block",
            "since": now - 30,
            "secs": 660,
            "until": now + 630,
            "trial_out": false,
        },
        {
            "kind": "limited",
            "routes": ["stash@u-a", "stash-list@u-a"],
            "since": now - 90,
            "secs": 3600,
            "until": now + 3510,
            "trial_out": false,
        },
        {
            "kind": "run",
            "routes": ["character@u-a"],
            "since": now - 300,
            "secs": 240,
            "until": now - 60,
            "trial_out": true,
        },
    ]);
    let status = format!("{status}\n");
    // What moves between machines and runs, outside the normaliser's
    // rules: the socket, a named pipe on Windows, as the normaliser leaves
    // it; the world's id; and the artifact's path and hash.
    let hello: Value = serde_json::from_str(&reply).unwrap();
    let mut drawn = vec![
        (
            harness::normalise(&socket.display().to_string(), &s.base),
            "socket",
        ),
        (world, "world"),
    ];
    if let Some(path) = hello["artifact"]["path"].as_str() {
        drawn.push((path.to_string(), "acqd"));
    }
    if let Some(sha) = hello["artifact"]["sha256"].as_str() {
        drawn.push((sha[..sha.len().min(12)].to_string(), "sha256"));
    }

    let mut listener = acquisition_client::endpoint::Listener::bind(&socket).unwrap();
    let peer = tokio::spawn(async move {
        loop {
            let stream = listener.accept().await.unwrap();
            let (reply, status) = (reply.clone(), status.clone());
            tokio::spawn(async move {
                let (read, mut write) = tokio::io::split(stream);
                let mut lines = BufReader::new(read).lines();
                let Ok(Some(_hello)) = lines.next_line().await else {
                    return;
                };
                write.write_all(reply.as_bytes()).await.unwrap();
                while let Ok(Some(_status)) = lines.next_line().await {
                    write.write_all(status.as_bytes()).await.unwrap();
                }
            });
        }
    });

    let base = s.base.clone();
    let t = tokio::task::spawn_blocking(move || {
        let mut t = Transcript::new(&base);
        for (value, name) in &drawn {
            t.placeholder(value, name);
        }
        t.run(
            &["daemon", "status"],
            &[
                "CLOSED: every route — a block: Cloudflare answered in GGG's place; closed ",
                " for 11m; until ~10m from now, when one send goes as its trial\n",
                "the job Cloudflare answered failed for good: do not submit it again",
                "CLOSED: stash@u-a, stash-list@u-a — a limit: GGG answered 429 or reported a restriction; closed ",
                " for 60m; until ~58m from now",
                "at the hour's cap: one trial an hour, and work waiting under it no longer keeps the daemon up",
                "CLOSED: character@u-a — a run: five sends on it in a row failed, answered as failed or not at all; closed ",
                " for 4m; its trial is out",
                "nothing to run: each wait is at most an hour, then one send goes as its trial, and no verb opens it sooner; work under it waits",
                "once it reopens, list the league again",
            ],
        );
        t
    })
    .await
    .unwrap();
    peer.abort();
    let _ = peer.await;
    golden(file!(), "a_status_with_closures", &t);
}
