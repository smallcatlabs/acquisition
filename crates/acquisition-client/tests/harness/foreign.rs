//! A daemon of another build, scripted: what a client meets of one is its
//! answers on the world's socket, the world's lock while it runs, and its
//! going when it is told to stop. No build in the tree is another build,
//! so a test that wants one runs this.

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use acquisition_client::endpoint::Listener;
use acquisition_client::frame::{Frame, FrameReader};
use acquisition_protocol::protocol::MAX_FRAME_BYTES;
use acquisition_store::world::{Lock, World};
use serde_json::{Value, json};
use tokio::io::{AsyncWriteExt as _, BufReader};

use super::HANG;

/// A scripted daemon of a future revision listening at `socket`: answers
/// every hello with `hello_reply`, every `daemon_stop` with `stop_reply`,
/// anything else with an error of a kind this build does not know, and
/// tells `heard` each request's name. Having answered `stopping` it exits
/// as a daemon does (C133): it removes its endpoint, stops listening, lets
/// `lock` go and closes the connection, so the client's stop, which
/// returns once the connection has ended and the endpoint is gone, returns
/// at once instead of waiting out its bound, and the next daemon finds the
/// world free.
pub async fn foreign_daemon(
    socket: &Path,
    hello_reply: Value,
    stop_reply: Value,
    lock: Option<Lock>,
    heard: impl Fn(&str) + Send + Sync + 'static,
) -> tokio::task::JoinHandle<()> {
    let socket = socket.to_path_buf();
    let mut listener =
        Listener::bind(&socket).unwrap_or_else(|e| panic!("bind {}: {e:?}", socket.display()));
    let exited = Arc::new(tokio::sync::Notify::new());
    let lock = Arc::new(Mutex::new(lock));
    let heard = Arc::new(heard);
    tokio::spawn(async move {
        loop {
            let stream = tokio::select! {
                stream = listener.accept() => stream.expect("accept"),
                () = exited.notified() => break,
            };
            let (read, mut write) = tokio::io::split(stream);
            let mut reader = FrameReader::new(BufReader::new(read), MAX_FRAME_BYTES);
            let hello_reply = hello_reply.clone();
            let stop_reply = stop_reply.clone();
            let (socket, exited) = (socket.clone(), exited.clone());
            let (lock, heard) = (lock.clone(), heard.clone());
            tokio::spawn(async move {
                while let Ok(Frame::Line(bytes)) = reader.next().await {
                    let frame: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                    let request = frame["req"].as_str().unwrap_or("?");
                    heard(request);
                    let reply = match request {
                        "hello" => hello_reply.clone(),
                        "daemon_stop" => stop_reply.clone(),
                        _ => {
                            json!({ "resp": "error", "kind": "future_kind", "message": "unknown to 9.9.9" })
                        }
                    };
                    let mut line = reply.to_string();
                    line.push('\n');
                    if write.write_all(line.as_bytes()).await.is_err() {
                        break;
                    }
                    if reply["resp"] == "stopping" {
                        // On Unix the socket file; on Windows the listener's
                        // waiting instance, which the accept loop drops.
                        let _ = std::fs::remove_file(&socket);
                        drop(lock.lock().expect("the lock's holder").take());
                        exited.notify_one();
                        break;
                    }
                }
            });
        }
    })
}

/// An older release's daemon running on a world: a [`foreign_daemon`] that
/// holds the world's lock, as this test process, on a thread of its own
/// until it is told to stop or this value drops.
pub struct Older {
    heard: Arc<Mutex<Vec<String>>>,
    ends: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Older {
    /// On the world at `root`, listening at `socket`, the endpoint this
    /// build's own daemon of that world binds.
    pub fn start(root: &Path, socket: &Path) -> Older {
        let world = World::observe_at(root).expect("the older daemon's world");
        // a daemon stopped just before lets the lock go as its process ends
        let deadline = Instant::now() + HANG;
        let lock = loop {
            match Lock::acquire(&world.lock_path()) {
                Ok(lock) => break lock,
                Err(held) => assert!(Instant::now() < deadline, "{held}"),
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        let hello = json!({
            "resp": "hello",
            "version": "0.0.1",
            "contract": "ffffffffffff",
            "pid": std::process::id(),
            "provider": "mock",
            "world": world.name(),
        });
        let heard = Arc::new(Mutex::new(Vec::new()));
        let (ends, ended) = tokio::sync::oneshot::channel();
        let (listens, listening) = std::sync::mpsc::channel();
        let (socket, hears) = (socket.to_path_buf(), heard.clone());
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("the older daemon's runtime");
            runtime.block_on(async {
                let hear = move |request: &str| {
                    let mut heard = hears.lock().expect("what it heard");
                    heard.push(request.to_string());
                };
                let stopping = json!({ "resp": "stopping" });
                let daemon = foreign_daemon(&socket, hello, stopping, Some(lock), hear).await;
                listens.send(()).expect("the test waits for it");
                tokio::select! {
                    gone = daemon => gone.expect("the older daemon"),
                    _ = ended => {}
                }
            });
        });
        listening.recv().expect("the older daemon listens");
        Older {
            heard,
            ends: Some(ends),
            thread: Some(thread),
        }
    }

    /// The requests it was sent, in order.
    pub fn heard(&self) -> Vec<String> {
        self.heard.lock().expect("what it heard").clone()
    }
}

impl Drop for Older {
    fn drop(&mut self) {
        let _ = self.ends.take().map(|ends| ends.send(()));
        let ended = self.thread.take().map(std::thread::JoinHandle::join);
        if !std::thread::panicking() {
            assert!(!matches!(ended, Some(Err(_))), "the older daemon panicked");
        }
    }
}
