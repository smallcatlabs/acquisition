//! The browser-driven check's client (C187): a headless Chromium-family
//! browser found and started on a profile under the test's scratch, and
//! a page of it driven over its debugging protocol by a loopback
//! WebSocket client, no crate added. A file under `tests/`, included by
//! `#[path]` as `seeded.rs` is, by an adapter that re-exports the shared
//! harness: it takes [`Proc`] and [`isolate_at`] from there. It knows no
//! page's markup; what a check reads of a frontend's own pages is that
//! frontend's test.
//!
//! No wait has a bound of its own: each waits in the page for what it
//! expects, and a page that never shows it is a test the runner ends at
//! its hang ceiling (C137). A wait that has stood for [`SAID_AFTER`] says
//! on stderr what it is for and waits on, so the test the runner ends
//! has named the wait it sat in; nothing is asserted of the time.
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

use super::{Proc, isolate_at};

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
/// socket that owns it is dropped. A thread and not a read timeout:
/// Windows leaves a socket's state undefined after a receive times out.
fn watch(waits: Weak<Mutex<Vec<(Instant, String)>>>) {
    std::thread::spawn(move || {
        let mut said: Option<(Instant, u64)> = None;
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
        watch(Arc::downgrade(&waits));
        Cdp {
            stream,
            next: 0,
            events: VecDeque::new(),
            requests: Vec::new(),
            waits,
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
        self.stream.write_all(&frame).expect("sending a frame");
    }

    /// The next message, a request the page sends noted by its URL.
    fn receive(&mut self) -> Value {
        let message = self.frame();
        if message["method"] == "Network.requestWillBeSent"
            && let Some(url) = message["params"]["request"]["url"].as_str()
        {
            self.requests.push(url.to_string());
        }
        message
    }

    fn frame(&mut self) -> Value {
        let mut message = Vec::new();
        loop {
            let mut head = [0u8; 2];
            self.stream.read_exact(&mut head).expect("a frame's head");
            let mut n = u64::from(head[1] & 0x7f);
            if n == 126 {
                let mut len = [0u8; 2];
                self.stream.read_exact(&mut len).expect("a frame's length");
                n = u64::from(u16::from_be_bytes(len));
            } else if n == 127 {
                let mut len = [0u8; 8];
                self.stream.read_exact(&mut len).expect("a frame's length");
                n = u64::from_be_bytes(len);
            }
            let mut payload = vec![0u8; n as usize];
            self.stream
                .read_exact(&mut payload)
                .expect("a frame's body");
            match head[0] & 0x0f {
                0x9 | 0xa => continue,
                0x8 => panic!("the browser closed the socket"),
                _ => message.extend(payload),
            }
            if head[0] & 0x80 != 0 {
                return serde_json::from_slice(&message).expect("a JSON message");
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
    /// meanwhile are kept.
    pub fn reply(&mut self, method: &str, params: Value) -> Value {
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
    /// `ArrowUp`, `Escape` or `Tab`.
    pub fn press(&mut self, key: &str) {
        let code = match key {
            "ArrowDown" => 40,
            "ArrowUp" => 38,
            "Escape" => 27,
            "Tab" => 9,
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
        let at = self.eval(&format!(
            "(() => {{ const el = {element}; el.scrollIntoView({{ block: 'center' }}); \
             const r = el.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()"
        ));
        let (x, y) = (at[0].clone(), at[1].clone());
        self.call(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseMoved", "x": x, "y": y }),
        );
        for kind in ["mousePressed", "mouseReleased"] {
            self.call(
                "Input.dispatchMouseEvent",
                json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 }),
            );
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
}

impl Page {
    pub fn open(profile: &std::path::Path, url: &str) -> Page {
        let mut page = Page::blank(profile);
        page.navigate(url);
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
        Page {
            _browser: browser,
            cdp,
            loader: Value::Null,
        }
    }

    /// Load `url` and wait for its document's load.
    pub fn navigate(&mut self, url: &str) {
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

// ---- the browser (the browser-driven check, C187) ---------------------

/// The Chromium-family browsers the locator knows, in the order it tries
/// them: macOS's Chrome and Brave; the Linux paths the hosted Ubuntu
/// image installs (`/usr/bin/google-chrome`, and `/usr/bin/chromium`
/// linked to its Chromium), then Brave's own binary where its Linux
/// package puts it; on Windows, Chrome and Edge under `Program Files`
/// and `Program Files (x86)`, read from the environment's own names for
/// those folders.
///
/// Brave on Linux is `/opt/brave.com/brave/brave`, never the
/// `/usr/bin/brave-browser` on the PATH: that one is a script which
/// starts the binary as a child, so ending the process the harness
/// spawned ends the script and leaves the browser running (#322).
pub fn known_browsers() -> Vec<PathBuf> {
    let mut known: Vec<PathBuf> = vec![
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into(),
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser".into(),
    ];
    if let Some(home) = std::env::var_os("HOME") {
        known.push(
            PathBuf::from(home).join("Applications/Brave Browser.app/Contents/MacOS/Brave Browser"),
        );
    }
    known.push("/usr/bin/google-chrome".into());
    known.push("/usr/bin/chromium".into());
    known.push("/opt/brave.com/brave/brave".into());
    for folder in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(dir) = std::env::var_os(folder) {
            let dir = PathBuf::from(dir);
            known.push(dir.join(r"Google\Chrome\Application\chrome.exe"));
            known.push(dir.join(r"Microsoft\Edge\Application\msedge.exe"));
        }
    }
    known
}

/// The browser the check drives: the executable `named` names (the
/// tests pass `ACQ_TEST_BROWSER`), or else the first of `known` that
/// exists. None found is a refusal naming the variable and every path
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

/// `exe` started headless on `profile`, under the one isolation list,
/// and its endpoint read from the line it writes to its standard error
/// when its debugging protocol listens: no wait but the hang ceiling
/// (C137), since the line comes, or the browser exits, or the test is
/// ended by the runner.
///
/// The guard owns the process from the spawn, so a failure before the
/// line still kills it. A browser that exits before the line is refused
/// at once, naming how it exited and what it wrote. The process is
/// started in the test's own process group (Unix) and job (Windows),
/// never detached as the client detaches a daemon it spawns: when the
/// runner ends a test at its ceiling, no destructor runs, and nextest
/// ends the test's whole group or job, the browser in it.
pub fn start_browser_at(exe: &Path, profile: &Path) -> Result<Browser, String> {
    use std::io::BufRead as _;
    let mut cmd = Command::new(exe);
    cmd.args([
        "--headless=new",
        &format!("--user-data-dir={}", profile.display()),
        "--remote-debugging-port=0",
        "--no-first-run",
        "--no-default-browser-check",
        "about:blank",
    ])
    .stdin(std::process::Stdio::null())
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::piped());
    isolate_at(&mut cmd, profile, profile);
    let child = cmd
        .spawn()
        .map_err(|e| format!("starting the browser {}: {e}", exe.display()))?;
    let mut proc = Proc(child, exe.to_path_buf());
    let mut stderr = std::io::BufReader::new(proc.0.stderr.take().expect("piped stderr"));
    let mut said = String::new();
    let endpoint = loop {
        let mut line = String::new();
        let read = stderr.read_line(&mut line).unwrap_or(0);
        if read == 0 {
            let status = proc.0.wait().map(|s| s.to_string()).unwrap_or_default();
            return Err(format!(
                "the browser {} exited before its debugging protocol listened ({status}); it \
                 wrote:\n{said}",
                exe.display()
            ));
        }
        if let Some(url) = line.trim().strip_prefix("DevTools listening on ") {
            break url.to_string();
        }
        said.push_str(&line);
    };
    // the rest of what it writes is drained, so a full pipe never stalls it
    std::thread::spawn(move || std::io::copy(&mut stderr, &mut std::io::sink()));
    Ok(Browser { proc, endpoint })
}
