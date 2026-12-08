//! The adapter's part (C122) against a peer that replays a real
//! daemon's hello: `acq daemon status` against one that then never
//! answers its status, and `acq daemon stop` against one that
//! acknowledges the stop and lingers, or goes. Its own binary: the tests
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
    let reply = {
        let stream = acquisition_client::endpoint::connect(&socket)
            .await
            .unwrap();
        let (read, mut write) = tokio::io::split(stream);
        write.write_all(hello.as_bytes()).await.unwrap();
        let mut reply = String::new();
        BufReader::new(read).read_line(&mut reply).await.unwrap();
        reply
    };
    let pid = serde_json::from_str::<Value>(&reply).unwrap()["pid"]
        .as_u64()
        .expect("the daemon's pid");
    drop(daemon);
    (reply, pid, socket)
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
