//! The browser-driven check's client (C187): a headless Chromium-family
//! browser found and started on a profile under the test's scratch, and
//! a page of it driven over its debugging protocol by a loopback
//! WebSocket client, no crate added. A file under `tests/`, included by
//! `#[path]` as `seeded.rs` is, by an adapter that re-exports the shared
//! harness: it takes [`Proc`] and [`isolate_at`] from there, and the
//! browsers it knows from the adapter (`known_browsers`). It knows no
//! page's markup; what a check reads of a frontend's own pages is that
//! frontend's test.
//!
//! No wait has a bound of its own: each waits in the page for what it
//! expects, and a page that never shows it is a test the runner ends at
//! its hang ceiling (C137). A wait that has stood for [`SAID_AFTER`] says
//! on stderr what it is for and waits on, and what the page said went
//! wrong while the socket was read (an exception it threw, an error on
//! its console or in the browser's log), so the test the runner ends
//! has named the wait it sat in and what the page met before it;
//! nothing is asserted of the time. One thing ends a wait at once: the
//! page failing to load one of its own assets or routes, a request to
//! its own origin that got no answer, which the test neither failed nor
//! expects. The wait fails naming it, since what it waits for may never
//! come (#446).
//!
//! A page that said something went wrong fails its test as the test
//! ends, with what it said, where the test did not say beforehand that it
//! expects it ([`Page::expects_wrong`]). So a fault a page survives is
//! a failure that carries its stack, never a pass.
//!
//! **A hold is in effect before a test is given it.** A test holds a
//! request of its page (to type while an ask is in flight, to fail a
//! fetch) through [`Cdp::hold`] alone, on a page opened to hold
//! ([`Page::blank_holding`]). Such a page's every request has passed
//! through the protocol's `Fetch` domain since before it loaded, each let
//! go as it is read unless a hold names it, so no hold is ever switched
//! on under a page that is already sending: the reply to `Fetch.enable`
//! comes before the interception covers a loaded page's next request,
//! and an ask sent in that gap is answered unheld and its hold never
//! comes. [`Cdp::call`] refuses a `Fetch` method, so there is no second
//! way to hold.
#![allow(dead_code)] // each test binary uses the slice it needs

use std::collections::VecDeque;
use std::ffi::OsString;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Proc, isolate_at, known_browsers};

/// One WebSocket to a debugging target: text frames, masked out, as
/// RFC 6455 has a client send them, and the events read while waiting
/// for a call's reply kept for a later wait. Every request the page sends
/// is noted as it is read, by its URL, where `Network` is enabled.
pub struct Cdp {
    stream: TcpStream,
    next: u64,
    events: VecDeque<Value>,
    pub requests: Vec<String>,
    waits: Waits,
    wrong: Wrong,
    /// Whether every request of the page passes through the `Fetch`
    /// domain, as it has since before the page loaded.
    passing: bool,
    /// How many requests were read paused and let go unheld: the page's
    /// own, which show the interception in effect.
    passed: usize,
    /// The patterns of the requests held for the test ([`Cdp::hold`]).
    holding: Vec<String>,
    /// The origin of the document the page was sent to, whose every
    /// asset and route is the page's own ([`Cdp::unloaded`]).
    own: Option<String>,
    /// The URL of each request the test failed on purpose whose failed
    /// load is not yet heard ([`Cdp::fail`], [`Cdp::unloaded`]).
    failed: Vec<String>,
    /// A part of each thing the test expects the page to say went wrong
    /// ([`Page::expects_wrong`]).
    expected: Vec<String>,
}

/// `bytes` in base64, as the protocol takes a body: the standard
/// alphabet, padded.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

/// Whether `url` matches `pattern` as the protocol's `Fetch` patterns
/// match: `*` any run of characters, `?` any one.
fn matches(pattern: &str, url: &str) -> bool {
    let (pattern, url): (Vec<char>, Vec<char>) = (pattern.chars().collect(), url.chars().collect());
    // `reach[u]`: the pattern read so far matches the first `u` of `url`
    let mut reach = vec![false; url.len() + 1];
    reach[0] = true;
    for p in pattern {
        let mut next = vec![false; url.len() + 1];
        for u in 0..=url.len() {
            next[u] = match p {
                '*' => reach[u] || (u > 0 && next[u - 1]),
                '?' => u > 0 && reach[u - 1],
                c => u > 0 && reach[u - 1] && url[u - 1] == c,
            };
        }
        reach = next;
    }
    reach[url.len()]
}

/// What a page said went wrong, a line each, in the order read
/// ([`wrong`]).
type Wrong = Arc<Mutex<Vec<String>>>;

/// What a message of the debugging protocol says went wrong in the page,
/// where it says so: an exception the page threw and nothing caught, an
/// error written to its console, or an error in the browser's log (a
/// request that failed). A page says these only where `Runtime` and `Log`
/// are enabled, as [`Page::blank`] enables them.
fn wrong(message: &Value) -> Option<String> {
    let params = &message["params"];
    match message["method"].as_str()? {
        "Runtime.exceptionThrown" => {
            let details = &params["exceptionDetails"];
            let what = details["exception"]["description"]
                .as_str()
                .or(details["text"].as_str())
                .unwrap_or("an exception");
            Some(format!("the page threw: {what}"))
        }
        "Runtime.consoleAPICalled" if params["type"] == "error" => {
            let words: Vec<String> = params["args"]
                .as_array()?
                .iter()
                .map(|arg| match (&arg["description"], &arg["value"]) {
                    (Value::String(described), _) => described.clone(),
                    (_, Value::String(text)) => text.clone(),
                    (_, value) => value.to_string(),
                })
                .collect();
            Some(format!("the page's console: {}", words.join(" ")))
        }
        "Log.entryAdded" if params["entry"]["level"] == "error" => Some(format!(
            "the browser's log: {} {}",
            params["entry"]["text"].as_str().unwrap_or_default(),
            params["entry"]["url"].as_str().unwrap_or_default()
        )),
        _ => None,
    }
}

/// How long a wait stands before its socket's watcher says what it is
/// for, and how often it says so again: no bound on the wait, which only
/// the runner's hang ceiling ends (C137).
const SAID_AFTER: Duration = Duration::from_secs(30);

/// What a socket is being read for, the outermost wait first, each with
/// when it began.
type Waits = Arc<Mutex<Vec<(Instant, String)>>>;

/// A wait named to its socket's watcher for as long as this lives.
struct Named(Waits);

impl Drop for Named {
    fn drop(&mut self) {
        if let Ok(mut waits) = self.0.lock() {
            waits.pop();
        }
    }
}

/// Say on stderr what `waits` holds, innermost first, once its outermost
/// wait has stood for [`SAID_AFTER`] and at each further one, until the
/// socket that owns it is dropped; and after it each line of `wrong` not
/// yet said. A thread and not a read timeout: Windows leaves a socket's
/// state undefined after a receive times out.
fn watch(waits: Weak<Mutex<Vec<(Instant, String)>>>, wrong: Wrong) {
    std::thread::spawn(move || {
        let mut said: Option<(Instant, u64)> = None;
        let mut told = 0;
        loop {
            std::thread::sleep(Duration::from_secs(1));
            let Some(waits) = waits.upgrade() else { return };
            let standing = {
                let waits = waits.lock().expect("the waits");
                waits.first().map(|(since, _)| {
                    let named: Vec<&str> =
                        waits.iter().rev().map(|(_, what)| what.as_str()).collect();
                    (*since, named.join(", in "))
                })
            };
            let Some((since, named)) = standing else {
                continue;
            };
            let periods = since.elapsed().as_secs() / SAID_AFTER.as_secs();
            let before = match said {
                Some((of, periods)) if of == since => periods,
                _ => 0,
            };
            if periods > before {
                eprintln!(
                    "still waiting after {} s for {named}",
                    periods * SAID_AFTER.as_secs()
                );
                said = Some((since, periods));
                let wrong = wrong.lock().expect("what the page said");
                for line in &wrong[told.min(wrong.len())..] {
                    eprintln!("  {line}");
                }
                told = wrong.len();
            }
        }
    });
}

impl Cdp {
    fn connect(ws_url: &str) -> Cdp {
        let rest = ws_url.strip_prefix("ws://").expect("a ws:// URL");
        let (addr, path) = rest.split_once('/').expect("a path");
        let mut stream = TcpStream::connect(addr).expect("connecting to the browser");
        write!(
            stream,
            "GET /{path} HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
             Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        )
        .expect("the handshake");
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut b = [0u8];
            stream.read_exact(&mut b).expect("the handshake's answer");
            head.push(b[0]);
        }
        let head = String::from_utf8_lossy(&head);
        assert!(head.starts_with("HTTP/1.1 101"), "no upgrade: {head}");
        let waits = Waits::default();
        let wrong = Wrong::default();
        watch(Arc::downgrade(&waits), Arc::clone(&wrong));
        Cdp {
            stream,
            next: 0,
            events: VecDeque::new(),
            requests: Vec::new(),
            waits,
            wrong,
            passing: false,
            passed: 0,
            holding: Vec::new(),
            own: None,
            failed: Vec::new(),
            expected: Vec::new(),
        }
    }

    /// Name a wait to the socket's watcher until the value is dropped.
    fn named(&self, what: String) -> Named {
        self.waits
            .lock()
            .expect("the waits")
            .push((Instant::now(), what));
        Named(Arc::clone(&self.waits))
    }

    fn send(&mut self, text: &str) {
        self.try_send(text).expect("sending a frame");
    }

    fn try_send(&mut self, text: &str) -> std::io::Result<()> {
        let data = text.as_bytes();
        let mask = [0x12u8, 0x34, 0x56, 0x78];
        let mut frame = vec![0x81u8];
        match data.len() {
            n if n < 126 => frame.push(0x80 | n as u8),
            n if n < 65536 => {
                frame.push(0x80 | 126);
                frame.extend_from_slice(&(n as u16).to_be_bytes());
            }
            n => {
                frame.push(0x80 | 127);
                frame.extend_from_slice(&(n as u64).to_be_bytes());
            }
        }
        frame.extend_from_slice(&mask);
        frame.extend(data.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        self.stream.write_all(&frame)
    }

    /// What the page has said went wrong so far, a line each ([`wrong`]).
    pub fn said_wrong(&self) -> Vec<String> {
        self.wrong.lock().expect("what the page said").clone()
    }

    /// [`Cdp::try_receive`]'s message: the browser is there to send one.
    fn receive(&mut self) -> Value {
        self.try_receive().expect("a message from the browser")
    }

    /// The browser's log line of a request of the page's own origin that
    /// never got an answer (a `net::` error), where the test neither
    /// failed it ([`Cdp::fail`]) nor expects it ([`Page::expects_wrong`]).
    /// An answer of any status is an answer, and a request the page
    /// aborted itself (`net::ERR_ABORTED`) is its own choice. A request the
    /// test failed excuses the one failed load it made, the first heard
    /// of its URL, and no later request to that URL.
    fn unloaded(&mut self, message: &Value) -> Option<String> {
        let own = self.own.as_deref()?;
        let entry = &message["params"]["entry"];
        let url = entry["url"].as_str()?;
        let text = entry["text"].as_str()?;
        let line = wrong(message)?;
        let unanswered = message["method"] == "Log.entryAdded"
            && entry["source"] == "network"
            && url
                .strip_prefix(own)
                .is_some_and(|rest| rest.starts_with('/'))
            && text.contains("net::ERR_")
            && !text.contains("net::ERR_ABORTED")
            && !self.expected.iter().any(|part| line.contains(part));
        if !unanswered {
            return None;
        }
        match self.failed.iter().position(|failed| failed == url) {
            Some(excused) => {
                self.failed.remove(excused);
                None
            }
            None => Some(format!("{url} ({text})")),
        }
    }

    /// The next message, or why the socket gave no message: the browser
    /// closed it, or is gone. Every message the browser sends is read here
    /// and only here, once, whichever wait reads it: a request the page
    /// sends is noted by its URL, and what it says went wrong in the page
    /// by its words.
    ///
    /// A page that could not load one of its own assets or routes ends
    /// the wait reading here at once, naming it ([`Cdp::unloaded`]): what
    /// it waits for may never come, and the runner would end the test only
    /// at its hang ceiling, minutes on. It is judged as it is read, never
    /// where a message is taken from the queue of those kept for a later
    /// wait, so no reader can keep it unjudged (#446).
    ///
    /// A request read paused that no hold names is let go here and is no
    /// message to the caller; one a hold names is the caller's event, held
    /// until the test lets it go.
    fn try_receive(&mut self) -> std::io::Result<Value> {
        loop {
            let message = self.frame()?;
            if let Some(line) = wrong(&message) {
                self.wrong.lock().expect("what the page said").push(line);
            }
            if let Some(unloaded) = self.unloaded(&message) {
                let named = {
                    let waits = self.waits.lock().expect("the waits");
                    let named: Vec<&str> =
                        waits.iter().rev().map(|(_, what)| what.as_str()).collect();
                    named.join(", in ")
                };
                panic!(
                    "the page could not load one of its own: {unloaded}; so the wait for {named} ends here"
                );
            }
            if message["method"] == "Network.requestWillBeSent"
                && let Some(url) = message["params"]["request"]["url"].as_str()
            {
                self.requests.push(url.to_string());
            }
            if message["method"] == "Fetch.requestPaused" {
                let url = message["params"]["request"]["url"]
                    .as_str()
                    .unwrap_or_default();
                if !self.holding.iter().any(|pattern| matches(pattern, url)) {
                    self.passed += 1;
                    self.next += 1;
                    let go = json!({ "id": self.next, "method": "Fetch.continueRequest",
                        "params": { "requestId": message["params"]["requestId"] } });
                    self.try_send(&go.to_string())?;
                    continue;
                }
            }
            return Ok(message);
        }
    }

    /// Every request of the page passes through the `Fetch` domain from
    /// here on: asked before the page loads ([`Page::blank_holding`]).
    fn pass_every_request(&mut self) {
        self.asked(
            "Fetch.enable",
            json!({ "patterns": [{ "urlPattern": "*" }] }),
        );
        self.passing = true;
    }

    /// From here on, a request of the page whose URL matches `pattern`
    /// (`*` any run of characters, `?` any one) is held: it goes nowhere
    /// until the test lets it go ([`Cdp::let_go`]) or fails it
    /// ([`Cdp::fail`]), and [`Cdp::held`] gives each as it comes. "From
    /// here on" is exact: every request the browser paused before this
    /// call is read and let go first.
    ///
    /// The hold is in effect as this returns, and that is checked, not
    /// assumed: the page was opened to hold, so its requests have passed
    /// through the interception since before it loaded, and one of its
    /// own has been read paused. A page that was not, or none read, is a
    /// panic here and never a wait that cannot end (the module doc).
    pub fn hold(&mut self, pattern: &str) {
        assert!(
            self.passing,
            "a hold is asked of a page that was not opened to hold: open it with \
             `Page::blank_holding`, so the hold is in effect before the page sends anything"
        );
        self.read_to_here(format!("what the page sent before the hold of `{pattern}`"));
        assert!(
            self.passed > 0,
            "no request of the page was read paused, so the hold is not proven in effect: \
             load the page before holding"
        );
        self.holding.push(pattern.to_string());
    }

    /// The next request held ([`Cdp::hold`]), waited for: the protocol's
    /// `Fetch.requestPaused` event, its `params.request` what was sent.
    pub fn held(&mut self) -> Value {
        self.event("Fetch.requestPaused")
    }

    /// No request is held from here on. One held and not yet let go
    /// stays held.
    pub fn hold_no_more(&mut self) {
        self.holding.clear();
    }

    /// A held request goes on to the server. One the page has dropped
    /// since has nowhere to go, and that is no failure.
    pub fn let_go(&mut self, held: &Value) {
        self.asked(
            "Fetch.continueRequest",
            json!({ "requestId": held["params"]["requestId"] }),
        );
    }

    /// A held request is answered here, as a server would answer it:
    /// status 200, `content_type` and `body`, and nothing is sent on. So a
    /// test that holds a request to a host off the loopback (an item's art
    /// on GGG's CDN) asks that host nothing.
    pub fn fulfil(&mut self, held: &Value, content_type: &str, body: &[u8]) {
        let answered = self.asked(
            "Fetch.fulfillRequest",
            json!({ "requestId": held["params"]["requestId"], "responseCode": 200,
                    "responseHeaders": [{ "name": "Content-Type", "value": content_type }],
                    "body": base64(body) }),
        );
        assert!(
            answered.get("error").is_none(),
            "Fetch.fulfillRequest: {answered}"
        );
    }

    /// A held request fails in the page, as the network would fail it:
    /// `reason` is the protocol's word (`ConnectionReset`).
    pub fn fail(&mut self, held: &Value, reason: &str) {
        if let Some(url) = held["params"]["request"]["url"].as_str() {
            self.failed.push(url.to_string());
        }
        let failed = self.asked(
            "Fetch.failRequest",
            json!({ "requestId": held["params"]["requestId"], "errorReason": reason }),
        );
        assert!(failed.get("error").is_none(), "Fetch.failRequest: {failed}");
    }

    fn frame(&mut self) -> std::io::Result<Value> {
        let mut message = Vec::new();
        loop {
            let mut head = [0u8; 2];
            self.stream.read_exact(&mut head)?;
            let mut n = u64::from(head[1] & 0x7f);
            if n == 126 {
                let mut len = [0u8; 2];
                self.stream.read_exact(&mut len)?;
                n = u64::from(u16::from_be_bytes(len));
            } else if n == 127 {
                let mut len = [0u8; 8];
                self.stream.read_exact(&mut len)?;
                n = u64::from_be_bytes(len);
            }
            let mut payload = vec![0u8; n as usize];
            self.stream.read_exact(&mut payload)?;
            match head[0] & 0x0f {
                0x9 | 0xa => continue,
                0x8 => return Err(std::io::Error::other("the browser closed the socket")),
                _ => message.extend(payload),
            }
            if head[0] & 0x80 != 0 {
                return Ok(serde_json::from_slice(&message).expect("a JSON message"));
            }
        }
    }

    /// Everything the browser sent before now, read, so that what the
    /// page said went wrong is whole: one call is sent and its reply read
    /// to, the events before it kept, the wait named `what`. A socket the
    /// browser has closed has no more to say, and is read no further.
    fn read_to_here(&mut self, what: String) {
        self.next += 1;
        let id = self.next;
        let _named = self.named(what);
        let call =
            json!({ "id": id, "method": "Runtime.evaluate", "params": { "expression": "0" } });
        if self.try_send(&call.to_string()).is_err() {
            return;
        }
        while let Ok(message) = self.try_receive() {
            if message["id"] == id {
                return;
            }
            if message.get("method").is_some() {
                self.events.push_back(message);
            }
        }
    }

    /// One call, its result; events read meanwhile are kept.
    pub fn call(&mut self, method: &str, params: Value) -> Value {
        let reply = self.reply(method, params);
        assert!(reply.get("error").is_none(), "{method}: {reply}");
        reply["result"].clone()
    }

    /// One call, its whole reply, an error among them; events read
    /// meanwhile are kept. A method of the `Fetch` domain is refused: a
    /// request is held through [`Cdp::hold`] alone (the module doc).
    pub fn reply(&mut self, method: &str, params: Value) -> Value {
        assert!(
            !method.starts_with("Fetch."),
            "{method}: a test holds a request through `Cdp::hold`, `held`, `let_go` and `fail`, \
             which give a hold only once it is in effect"
        );
        self.asked(method, params)
    }

    /// [`Cdp::reply`], of any method.
    fn asked(&mut self, method: &str, params: Value) -> Value {
        self.next += 1;
        let id = self.next;
        let _named = self.named(match params["expression"].as_str() {
            Some(expression) => {
                let head: String = expression.chars().take(120).collect();
                format!("the reply to {method} of `{head}`")
            }
            None => format!("the reply to {method}"),
        });
        self.send(&json!({ "id": id, "method": method, "params": params }).to_string());
        loop {
            let reply = self.receive();
            if reply["id"] == id {
                return reply;
            }
            if reply.get("method").is_some() {
                self.events.push_back(reply);
            }
        }
    }

    /// The next event named `method`, those before it passed over.
    pub fn event(&mut self, method: &str) -> Value {
        let _named = self.named(format!("the event {method}"));
        loop {
            let event = match self.events.pop_front() {
                Some(event) => event,
                None => self.receive(),
            };
            if event["method"] == method {
                return event;
            }
        }
    }

    /// An expression's value in the page, a promise's once it settles.
    pub fn eval(&mut self, expression: &str) -> Value {
        let got = self.call(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        );
        assert!(
            got.get("exceptionDetails").is_none(),
            "{expression}: {}",
            got["exceptionDetails"]
        );
        got["result"]["value"].clone()
    }

    /// Wait in the page, a frame at a time, until `condition` holds: no
    /// bound but the runner's hang ceiling (C137).
    pub fn until(&mut self, condition: &str) {
        let _named = self.named(format!("the page to hold `{condition}`"));
        self.eval(&format!(
            "new Promise((done) => {{ const look = () => {{ let held = false; \
             try {{ held = !!({condition}); }} catch (e) {{}} \
             if (held) done(true); else requestAnimationFrame(look); }}; look(); }})"
        ));
    }

    /// Keys as a user's would: each character a key down carrying its
    /// text and a key up; `\u{8}` the backspace key, `\r` the Enter key.
    pub fn keys(&mut self, text: &str) {
        for c in text.chars() {
            let down = match c {
                '\u{8}' => {
                    json!({ "type": "rawKeyDown", "key": "Backspace", "code": "Backspace", "windowsVirtualKeyCode": 8 })
                }
                '\r' => {
                    json!({ "type": "keyDown", "key": "Enter", "code": "Enter", "windowsVirtualKeyCode": 13, "text": "\r" })
                }
                c => json!({ "type": "keyDown", "key": c.to_string(), "text": c.to_string() }),
            };
            let key = down["key"].clone();
            self.call("Input.dispatchKeyEvent", down);
            self.call(
                "Input.dispatchKeyEvent",
                json!({ "type": "keyUp", "key": key }),
            );
        }
    }

    /// A key that writes no text, as a user's would: `ArrowDown`,
    /// `ArrowUp`, `PageDown`, `PageUp`, `Home`, `End`, `Escape`, `Tab` or
    /// `F2`.
    pub fn press(&mut self, key: &str) {
        let code = match key {
            "ArrowDown" => 40,
            "ArrowUp" => 38,
            "PageDown" => 34,
            "PageUp" => 33,
            "Home" => 36,
            "End" => 35,
            "Escape" => 27,
            "Tab" => 9,
            "F2" => 113,
            other => panic!("no key {other}"),
        };
        for kind in ["rawKeyDown", "keyUp"] {
            self.call(
                "Input.dispatchKeyEvent",
                json!({ "type": kind, "key": key, "code": key, "windowsVirtualKeyCode": code }),
            );
        }
    }

    /// A letter typed at a focused select, as a user's key would: the key
    /// down, its character, the key up; the select takes the first option
    /// its text begins with (its type-ahead, which a blur starts again).
    pub fn type_ahead(&mut self, letter: char) {
        let key = letter.to_string();
        let code = format!("Key{}", letter.to_ascii_uppercase());
        let vk = u32::from(letter.to_ascii_uppercase());
        self.call(
            "Input.dispatchKeyEvent",
            json!({ "type": "rawKeyDown", "key": key, "code": code, "windowsVirtualKeyCode": vk }),
        );
        self.call(
            "Input.dispatchKeyEvent",
            json!({ "type": "char", "key": key, "text": key }),
        );
        self.call(
            "Input.dispatchKeyEvent",
            json!({ "type": "keyUp", "key": key, "code": code, "windowsVirtualKeyCode": vk }),
        );
    }

    /// A click as a user's pointer would: on the middle of the element
    /// `element` evaluates to, scrolled into view first.
    pub fn click(&mut self, element: &str) {
        self.clicks(element, 1);
    }

    /// A double click as a user's pointer would: [`Cdp::click`], then a
    /// second click at the same place, counted as the second.
    pub fn double_click(&mut self, element: &str) {
        self.clicks(element, 2);
    }

    /// A turn of the wheel as a user's would: `delta_y` pixels down (up
    /// where it is less than nothing) with the pointer over the middle of
    /// the element `element` evaluates to, which is not scrolled into
    /// view first. The page scrolls whatever stands under the pointer;
    /// [`Cdp::until`] waits for what it drew.
    pub fn wheel(&mut self, element: &str, delta_y: f64) {
        let at = self.eval(&format!(
            "(() => {{ const r = ({element}).getBoundingClientRect(); \
             return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
        ));
        let (x, y) = (at[0].clone(), at[1].clone());
        self.call(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseMoved", "x": x, "y": y }),
        );
        self.call(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": 0, "deltaY": delta_y }),
        );
    }

    /// `count` clicks on the middle of `element`, each counted in turn.
    fn clicks(&mut self, element: &str, count: u32) {
        let at = self.eval(&format!(
            "(() => {{ const el = {element}; el.scrollIntoView({{ block: 'center' }}); \
             const r = el.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
        ));
        let (x, y) = (at[0].clone(), at[1].clone());
        self.call(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseMoved", "x": x, "y": y }),
        );
        for click in 1..=count {
            for kind in ["mousePressed", "mouseReleased"] {
                self.call(
                    "Input.dispatchMouseEvent",
                    json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": click }),
                );
            }
        }
    }
}

/// A page the test drives: the browser it runs in, killed when the test
/// ends, and the page's socket, loaded with `url`.
pub struct Page {
    _browser: Browser,
    pub cdp: Cdp,
    /// The loader of the document the page holds.
    loader: Value,
    /// The address of the page's debugging socket ([`Page::look`]).
    ws: String,
}

/// As a test ends, what its page said went wrong ([`wrong`]). A test that
/// already failed has it printed beside its failure. A test that did not
/// fails here with it, where the test did not expect it
/// ([`Page::expects_wrong`]): the socket is first read to now, so an
/// error the page said last is among them.
impl Drop for Page {
    fn drop(&mut self) {
        if std::thread::panicking() {
            for line in self.cdp.said_wrong() {
                eprintln!("  {line}");
            }
            return;
        }
        self.cdp
            .read_to_here("what the page said before its test ended".to_string());
        let unexpected: Vec<String> = self
            .cdp
            .said_wrong()
            .into_iter()
            .filter(|line| !self.cdp.expected.iter().any(|part| line.contains(part)))
            .collect();
        assert!(
            unexpected.is_empty(),
            "the page said something went wrong, and its test expected none of it \
             (`Page::expects_wrong` names what a test expects):\n  {}",
            unexpected.join("\n  ")
        );
    }
}

impl Page {
    /// The test expects the page to say something went wrong that holds
    /// `part`: an exception's message, a console error's words. Said
    /// before the page says it, such a line does not fail the test as it
    /// ends.
    pub fn expects_wrong(&mut self, part: &str) {
        self.cdp.expected.push(part.to_string());
    }

    /// [`Page::blank`], for a test that holds requests: every request of
    /// whatever it loads passes through the harness from the first, so a
    /// hold asked for later is in effect when it is given ([`Cdp::hold`]).
    pub fn blank_holding(profile: &std::path::Path) -> Page {
        let mut page = Page::blank(profile);
        page.cdp.pass_every_request();
        page
    }

    /// A blank page, its lifecycle's events enabled, nothing loaded yet.
    pub fn blank(profile: &std::path::Path) -> Page {
        let browser = start_browser(profile);
        let page_ws = {
            let mut root = Cdp::connect(&browser.endpoint);
            let target = root.call("Target.createTarget", json!({ "url": "about:blank" }));
            let id = target["targetId"]
                .as_str()
                .expect("a target id")
                .to_string();
            let (base, _) = browser
                .endpoint
                .split_once("/devtools/browser/")
                .expect("a browser endpoint");
            format!("{base}/devtools/page/{id}")
        };
        let mut cdp = Cdp::connect(&page_ws);
        cdp.call("Page.enable", json!({}));
        cdp.call("Page.setLifecycleEventsEnabled", json!({ "enabled": true }));
        // what the page throws, and the errors of its console and of the
        // browser's log, are said to the socket ([`wrong`])
        cdp.call("Runtime.enable", json!({}));
        cdp.call("Log.enable", json!({}));
        Page {
            _browser: browser,
            cdp,
            loader: Value::Null,
            ws: page_ws,
        }
    }

    /// A second socket to the page, which hears nothing the page says
    /// and lets the first's messages lie unread: a test looks through it
    /// at the page's own state ([`Cdp::until`]) where a read of the first
    /// would take what the test means a later read of it to find.
    pub fn look(&self) -> Cdp {
        Cdp::connect(&self.ws)
    }

    /// Load `url` and wait for its document's load. Its origin is the
    /// page's own from here on ([`Cdp::unloaded`]).
    pub fn navigate(&mut self, url: &str) {
        self.cdp.own = origin(url);
        let navigated = self.cdp.call("Page.navigate", json!({ "url": url }));
        let loader = navigated["loaderId"].clone();
        assert!(
            loader.is_string(),
            "the navigation names no loader: {navigated}"
        );
        // the load of this navigation's document, by its loader, whichever
        // side of the navigation's answer it was read on: a load of the
        // blank page carries another loader
        let _named = self.cdp.named(format!("the load of {url}"));
        loop {
            let event = self.cdp.event("Page.lifecycleEvent");
            if event["params"]["name"] == "load" && event["params"]["loaderId"] == loader {
                break;
            }
        }
        self.loader = loader;
    }

    /// Wait for the load of a document the page loads itself, by a loader
    /// other than the one it holds, and hold that one.
    pub fn loaded_again(&mut self) {
        let _named = self
            .cdp
            .named("the load of a page after the one held".to_string());
        loop {
            let event = self.cdp.event("Page.lifecycleEvent");
            if event["params"]["name"] == "load" && event["params"]["loaderId"] != self.loader {
                self.loader = event["params"]["loaderId"].clone();
                return;
            }
        }
    }
}

/// `url`'s origin (`http://127.0.0.1:58200`), where it has one.
fn origin(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    (!host.is_empty()).then(|| format!("{scheme}://{host}"))
}

// ---- the browser (the browser-driven check, C187) ---------------------

/// The browser the check drives: the executable `named` names (the
/// tests pass `ACQ_TEST_BROWSER`), or else the first of `known` that
/// exists. The adapter hands the harness the known list as
/// `known_browsers`: the listener's crate's, which the desktop program
/// launches from too. None found is a refusal naming the variable and every path
/// tried: a gate machine without a browser fails the check, never skips
/// it (C187).
pub fn locate_browser(named: Option<OsString>, known: &[PathBuf]) -> Result<PathBuf, String> {
    if let Some(named) = named {
        let path = PathBuf::from(named);
        return if path.is_file() {
            Ok(path)
        } else {
            Err(format!(
                "ACQ_TEST_BROWSER names {}, which is not a file: name a Chromium-family \
                 browser's executable (Chrome, Brave, Edge or Chromium)",
                path.display()
            ))
        };
    }
    known.iter().find(|p| p.is_file()).cloned().ok_or_else(|| {
        let tried: Vec<String> = known.iter().map(|p| format!("  {}", p.display())).collect();
        format!(
            "no Chromium-family browser found: the gate's browser tests drive one headless. \
             Install Chrome, Brave, Edge or Chromium, or set ACQ_TEST_BROWSER to one's \
             executable. Tried:\n{}",
            tried.join("\n")
        )
    })
}

/// A headless browser the test owns: the process, killed and reaped when
/// the test ends ([`Proc`]), and the browser's own debugging endpoint
/// (`ws://127.0.0.1:<port>/devtools/browser/<id>`).
pub struct Browser {
    pub proc: Proc,
    pub endpoint: String,
}

/// [`start_browser_at`] the browser [`locate_browser`] finds, a failure
/// to find or start one failing the test.
pub fn start_browser(profile: &Path) -> Browser {
    let exe = locate_browser(std::env::var_os("ACQ_TEST_BROWSER"), &known_browsers())
        .unwrap_or_else(|e| panic!("{e}"));
    start_browser_at(&exe, profile).unwrap_or_else(|e| panic!("{e}"))
}

/// How `proc` exited, or `None` where `deadline` came first.
fn exited_by(proc: &mut Proc, deadline: std::time::Instant) -> Option<String> {
    loop {
        if let Ok(Some(status)) = proc.0.try_wait() {
            return Some(status.to_string());
        }
        if std::time::Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// How long a started browser has to say where its debugging protocol
/// listens, which one in order does in under a second.
const LISTENS_WITHIN: std::time::Duration = std::time::Duration::from_secs(20);

/// How many browsers are started before a hang fails the test: all of them
/// end well inside the runner's own limit, which ends a test with none of
/// its words.
///
/// Chrome on macOS starts its crash reporter from a fork of itself, on
/// every start and under no switch, and the fork's child can deadlock on a
/// lock another of Chrome's threads held at that instant
/// (`xpc_atfork_child`, then a mutex): the browser then waits for that
/// child for ever, having written nothing. It is rare and Chrome's
/// alone, so another start answers it. The test itself is run once.
const STARTS: usize = 3;

/// `exe` started headless on `profile`, under the one isolation list,
/// and its endpoint read from the line it writes to its standard error
/// when its debugging protocol listens: no wait but the hang ceiling
/// (C137), since the line comes, or the browser exits, or it has hung and
/// another is started ([`STARTS`]).
///
/// The guard owns the process from the spawn, so a failure before the
/// line still kills it. A browser that exits before the line is refused
/// at once, naming how it exited and what it wrote. The process is
/// started in the test's own process group (Unix) and job (Windows),
/// never detached as the client detaches a daemon it spawns: when the
/// runner ends a test at its ceiling, no destructor runs, and nextest
/// ends the test's whole group or job, the browser in it.
///
/// On macOS a Chromium-family browser copies its app bundle into the
/// user's own folders at each start and removes the copy only as it
/// exits by itself, which a killed browser never does: each start left
/// a folder of some thousand files that nothing collects. The copy
/// guards a browser that outlives an update of the app under it, which
/// a test's browser does not, so the feature is off
/// (`MacAppCodeSignClone`, a name the browser ignores elsewhere).
pub fn start_browser_at(exe: &Path, profile: &Path) -> Result<Browser, String> {
    start_browser_within(exe, profile, LISTENS_WITHIN)
}

/// [`start_browser_at`], each start given `limit` to listen.
pub fn start_browser_within(
    exe: &Path,
    profile: &Path,
    limit: std::time::Duration,
) -> Result<Browser, String> {
    let mut hung = String::new();
    for _ in 0..STARTS {
        match start_once(exe, profile, limit) {
            Ok(browser) => return Ok(browser),
            Err(NoStart::Exited(e)) => return Err(e),
            Err(NoStart::Hung(wrote)) => {
                eprintln!("the browser hung as it started, so another is started");
                hung = wrote;
            }
        }
    }
    Err(format!(
        "the browser {} was started {STARTS} times and {limit:?} on its debugging protocol \
         did not listen; the last wrote:\n{hung}",
        exe.display()
    ))
}

/// Why one start gave no browser: it exited, said whole, or it hung, with
/// what it wrote.
enum NoStart {
    Exited(String),
    Hung(String),
}

fn start_once(exe: &Path, profile: &Path, limit: std::time::Duration) -> Result<Browser, NoStart> {
    use std::io::BufRead as _;
    let mut cmd = Command::new(exe);
    cmd.args([
        "--headless=new",
        &format!("--user-data-dir={}", profile.display()),
        "--remote-debugging-port=0",
        "--no-first-run",
        "--no-default-browser-check",
        "--disable-features=MacAppCodeSignClone",
        "about:blank",
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::piped());
    isolate_at(&mut cmd, profile, profile);
    let child = cmd
        .spawn()
        .map_err(|e| NoStart::Exited(format!("starting the browser {}: {e}", exe.display())))?;
    let mut proc = Proc(child, exe.to_path_buf());
    let mut stderr = std::io::BufReader::new(proc.0.stderr.take().expect("piped stderr"));
    // its lines come through a thread, so the wait for the one that names
    // the endpoint has an end; past that line the thread drains what the
    // browser writes, so a full pipe never stalls it
    let (lines, read) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        while stderr.read_line(&mut line).unwrap_or(0) > 0 {
            let _ = lines.send(std::mem::take(&mut line));
        }
    });
    let deadline = std::time::Instant::now() + limit;
    let mut said = String::new();
    let exited = |status: String, said: &str| {
        NoStart::Exited(format!(
            "the browser {} exited before its debugging protocol listened ({status}); it \
             wrote:\n{said}",
            exe.display()
        ))
    };
    let endpoint = loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let line = match read.recv_timeout(left) {
            Ok(line) => line,
            // its stderr closed: it exits, or it is as hung as one that
            // writes nothing, and the same limit ends the wait
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected)
                if let Some(status) = exited_by(&mut proc, deadline) =>
            {
                return Err(exited(status, &said));
            }
            Err(_) => {
                // exited, its stderr held open by a child it left
                if let Some(status) = exited_by(&mut proc, deadline) {
                    return Err(exited(status, &said));
                }
                // the child it waits for outlives it, found by its parent
                // while that still stands
                #[cfg(unix)]
                let _ = Command::new("pkill")
                    .args(["-KILL", "-P", &proc.id().to_string()])
                    .status();
                return Err(NoStart::Hung(said));
            }
        };
        if let Some(url) = line.trim().strip_prefix("DevTools listening on ") {
            break url.to_string();
        }
        said.push_str(&line);
    };
    Ok(Browser { proc, endpoint })
}
