//! A login from the window (C13, a person's act; C232, Sign in is `acq
//! auth`), through the program's routes with no page. What a login says
//! and when it ends is the verbs' (`acquisition-verbs/tests/daemon.rs` and
//! its golden, `fixtures/login.txt`); what is pinned here is what the
//! program adds: a window with no account to stand in, the account it then
//! stands in, the browser its link is handed to, and that no token comes
//! its way.

use std::io::Write as _;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::harness::{self, Desktop};
use crate::served::address_of;

/// What the program answers a request of the bar's, which must be
/// answered, its text kept in `heard`.
fn answer(reply: harness::Reply, heard: &mut Vec<String>) -> Value {
    assert_eq!(reply.status, 200, "{}", reply.body);
    heard.push(reply.body.clone());
    serde_json::from_str(&reply.body).unwrap_or_else(|e| panic!("{e}: {}", reply.body))
}

/// A click on Sign in: the link the answer shows, waiting on the browser.
fn sign_in(desk: &Desktop, heard: &mut Vec<String>) -> String {
    let said = answer(desk.post("login", "{}"), heard);
    assert_eq!(said["login"]["pending"], true, "{said}");
    assert_eq!(said["again"], 1, "{said}");
    let link = said["login"]["link"].as_str().expect("the link");
    let link = link.strip_prefix("To log in, open: ").expect("its words");
    link.to_string()
}

/// The bar once its login is over.
fn over(desk: &Desktop, heard: &mut Vec<String>) -> Value {
    let deadline = Instant::now() + harness::HANG;
    loop {
        let said = answer(desk.get("update"), heard);
        if said["login"]["pending"] != true {
            return said;
        }
        assert!(Instant::now() < deadline, "the login did not end: {said}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(unix)]
fn is_socket(path: &Path) -> bool {
    use std::os::unix::fs::FileTypeExt as _;
    std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_socket())
}

#[cfg(not(unix))]
fn is_socket(_: &Path) -> bool {
    false
}

/// Every file under `dir`, a socket left out, with its bytes.
fn files_under(dir: &Path, into: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).expect("a directory of the test's") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files_under(&path, into);
        } else if !is_socket(&path) {
            let bytes = match std::fs::read(&path) {
                Ok(bytes) => bytes,
                // removed since it was listed, as SQLite removes a log
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => panic!("{}: {e}", path.display()),
            };
            into.push((path.display().to_string(), bytes));
        }
    }
}

/// With no account on disk the window opens on Sign in: its first reading
/// names no account and says how to sign in, in the window's word for it
/// (C143), an ask has nothing to answer over, Update is refused in the
/// same words, and no daemon is reached (C233). A click on Sign in starts
/// a login, whose link is shown and, under `--no-window`, opened nowhere;
/// once it is approved the window stands in the account it signed in, in
/// the league the program was started with, and says who signed in. An
/// account named that the empty store does not hold is refused at the
/// start.
///
/// Invariant 5, and no token in the program (#581): none is in any answer
/// the program gave through the whole login, nor in any file under the
/// test's world, its logs and its temporary directory included.
#[test]
fn a_window_with_no_account_opens_on_sign_in_and_stands_in_the_one_that_signed_in() {
    let scratch = harness::scratch("signin");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let named = harness::command(&base.join("store"), &["--no-window", "--account", "alice"])
        .output()
        .expect("running acq-desktop");
    let said = String::from_utf8_lossy(&named.stderr);
    assert!(!named.status.success() && named.stdout.is_empty());
    assert!(said.contains("no login made a store for `alice`"), "{said}");
    let desk = harness::start_with(harness::exe(), &base, &["--league", "Standard"]);
    let at = address_of(&desk);
    assert!(at.contains("Standard"), "{at}");
    let ask = json!({ "address": at, "rows": { "at": "pick", "count": 40 } }).to_string();

    let nobody = answer(desk.get("update"), &mut heard);
    assert_eq!(nobody["account"], Value::Null, "{nobody}");
    assert!(
        nobody.get("basis").is_none(),
        "nothing to ask over: {nobody}"
    );
    assert!(nobody.get("login").is_none(), "{nobody}");
    let words = nobody["nobody"].as_str().expect("why, and the way");
    assert!(
        words.starts_with("no account's store in ") && words.ends_with(" \u{2014} click Sign in"),
        "{words}"
    );
    let unasked = desk.post_ask(&ask);
    assert_eq!((unasked.status, unasked.body.as_str()), (204, ""));
    let click = answer(
        desk.post("update", &json!({ "address": at }).to_string()),
        &mut heard,
    );
    assert_eq!(click["refused"]["words"], nobody["nobody"], "{click}");
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");

    let _daemon = harness::daemon(&base, &[]);
    let link = sign_in(&desk, &mut heard);
    assert_eq!(sign_in(&desk, &mut heard), link, "one login at a time");
    let waiting = answer(desk.get("update"), &mut heard);
    assert!(waiting.get("nobody").is_none(), "{waiting}");
    assert!(waiting.get("refused").is_none(), "{waiting}");
    harness::approve(&link, Some("alice"));
    let signed = over(&desk, &mut heard);
    assert_eq!(signed["account"], "alice", "{signed}");
    assert_eq!(
        signed["login"]["ended"], "the login succeeded: alice signed in",
        "{signed}"
    );
    assert!(signed.get("nobody").is_none(), "{signed}");
    let document = desk.post_ask(&ask);
    assert_eq!(document.status, 200, "{}", document.body);
    let shown: Value = serde_json::from_str(&document.body).expect("JSON");
    assert_eq!(shown["basis"], signed["basis"], "{shown}");
    assert_eq!(address_of(&desk), shown["address"], "in the league named");
    heard.push(document.body);
    assert_eq!(harness::handed(&base), [""; 0], "--no-window opens nothing");

    // a send that carried one, after which the daemon holds both
    harness::acq(&base, &["stashes", "--account", "alice"]);
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files_under(&base, &mut files);
    assert!(
        files.iter().any(|(path, _)| path.contains("logs")),
        "the logs are among them"
    );
    files.extend(
        heard
            .into_iter()
            .map(|said| ("an answer".to_string(), said.into_bytes())),
    );
    for (path, bytes) in &files {
        assert!(!holds_a_token(bytes), "{path} holds a token");
    }
    // the breaker: one of each, as the mock writes them, is found
    for kind in ["at", "rt"] {
        let planted = format!(r#"{{"token":"{kind}-{}.alice"}}"#, "aZ09_-xy".repeat(4));
        assert!(holds_a_token(planted.as_bytes()), "{planted}");
    }
}

/// Whether `bytes` hold a token of the mock's: `at-` or `rt-`, 24 random
/// bytes in base64's URL alphabet, a dot and the user's name
/// (`acquisition-daemon/src/mockggg.rs`, `token_for`).
fn holds_a_token(bytes: &[u8]) -> bool {
    bytes.windows(36).any(|window| {
        (window.starts_with(b"at-") || window.starts_with(b"rt-"))
            && window[35] == b'.'
            && window[3..35]
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    })
}

/// The account a window stands in is set once: a login that succeeds as
/// that account, or as another, says who signed in and changes nothing
/// else. Held open across both are two refreshes of the window's account,
/// its own and one started elsewhere, which stand in the bar as they were;
/// the list is asked and answered over the same account; and an Update
/// after them is that account's. The refreshes are held by the mock's own
/// limit on tabs, 30 in 300 seconds, which the one started elsewhere
/// spends.
#[test]
fn a_login_in_a_window_that_shows_an_account_changes_nothing_but_what_it_says() {
    let scratch = harness::scratch("stays");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    harness::logged_in(&base, "bob");
    let elsewhere = harness::elsewhere_of(&base, "alice", 40);
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &["--league", "Standard"]);
    let ask = json!({ "address": address_of(&desk), "rows": { "at": "pick", "count": 40 } });
    let click = json!({ "address": address_of(&desk) }).to_string();
    // what the bar holds that a login must leave: the account, and each
    // refresh by its job, open
    let stands = |said: &Value| {
        let of = |one: &Value| json!([one["job_id"], one["open"]]);
        let others: Vec<Value> = said["others"].as_array().unwrap().iter().map(of).collect();
        json!([said["account"], of(&said["round"]), others])
    };
    let started = answer(desk.post("update", &click), &mut heard);
    let job = started["round"]["job_id"].as_u64().expect("a round");
    let before = stands(&started);
    assert_eq!(before, json!(["alice", [job, true], [[elsewhere, true]]]));
    let list = |said: &Value| json!([said["leagues"], said["address"]]);
    let shown = desk.ask(&ask);

    for (user, says) in [
        ("alice", "the login succeeded: alice signed in"),
        ("bob", "bob signed in. This window still shows alice"),
    ] {
        let link = sign_in(&desk, &mut heard);
        harness::approve(&link, Some(user));
        let after = over(&desk, &mut heard);
        let ended = after["login"]["ended"].as_str().expect("its end");
        assert!(ended.contains(says), "{ended}");
        assert_eq!(stands(&after), before, "{user} signed in: {after}");
        let asked = desk.ask(&ask);
        assert_eq!(list(&asked), list(&shown), "{user} signed in");
        for basis in [&after["basis"], &asked["basis"]] {
            assert_eq!(basis["account"], shown["basis"]["account"], "{user}");
        }
    }

    let stop = json!({ "job_id": job }).to_string();
    let stopped = answer(desk.post("update/stop", &stop), &mut heard);
    assert_eq!(stopped["round"]["open"], false, "{stopped}");
    let again = answer(desk.post("update", &click), &mut heard);
    assert!(again.get("refused").is_none(), "{again}");
    assert!(
        again.get("login").is_none(),
        "its end is said until a click"
    );
    let next = again["round"]["job_id"].as_u64().expect("a round");
    assert_ne!(next, job);
    let told = harness::acq(&base, &["jobs", "--json", "--all"]);
    let jobs: Value = serde_json::from_str(&told).expect("JSON");
    let mine = jobs["rows"]
        .as_array()
        .expect("the jobs")
        .iter()
        .any(|one| one["id"] == next && one["account"] == shown["basis"]["account"]);
    assert!(mine, "Update after the logins is alice's: {told}");
}

/// A login approved after its window closed leaves an account whose file
/// of prices and sync policy no frontend made. A window over it is not
/// refused: it opens on Sign in, as with no account, saying what was not
/// found and that a login starts it empty, and makes nothing. The login
/// makes the file, and the window stands in the account, as the next one
/// then opens in it.
#[test]
fn a_window_over_an_account_whose_login_no_window_ended_opens_on_sign_in() {
    let scratch = harness::scratch("unmade");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let _daemon = harness::daemon(&base, &[]);
    let closed = harness::start_with(harness::exe(), &base, &[]);
    let link = sign_in(&closed, &mut heard);
    drop(closed);
    harness::approve(&link, Some("alice"));
    let world = base.join("store").join("mock");
    let deadline = Instant::now() + harness::HANG;
    let uuid = loop {
        let index = acquisition_store::Index::load(&world);
        if let Some(entry) = index
            .ok()
            .and_then(|index| index.entries().first().cloned())
        {
            break entry.uuid.expect("an id");
        }
        assert!(Instant::now() < deadline, "the daemon recorded no login");
        std::thread::sleep(Duration::from_millis(20));
    };
    let file = acquisition_store::annotations_path(&world, &uuid);

    let desk = harness::start_with(harness::exe(), &base, &["--account", "alice"]);
    let said = answer(desk.get("update"), &mut heard);
    assert_eq!(said["account"], Value::Null, "{said}");
    let why = said["nobody"].as_str().expect("why");
    assert!(
        why.contains("prices and the sync policy of alice were not found")
            && why.contains("click Sign in"),
        "{why}"
    );
    assert_eq!(desk.post_ask(r#"{"address": ""}"#).status, 204);
    assert!(!file.exists(), "opening the window made the file");
    let link = sign_in(&desk, &mut heard);
    harness::approve(&link, Some("alice"));
    let stands = over(&desk, &mut heard);
    assert_eq!(stands["account"], "alice", "{stands}");
    assert!(file.exists());
    desk.ask(&json!({ "address": "" }));
    let next = harness::start_with(harness::exe(), &base, &[]);
    assert_eq!(answer(next.get("update"), &mut heard)["account"], "alice");
}

/// What a request of the bar's does is done whole though its connection is
/// gone before the answer: a click on Sign in cut as it starts the daemon
/// is a login that waits, as the next reading says; and readings cut as a
/// login ends leave the bar and the list on the one account it signed in.
#[test]
fn a_request_cut_before_its_answer_is_done_whole() {
    let scratch = harness::scratch("cut");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let cut = |method: &str, route: &str| {
        let mut stream = std::net::TcpStream::connect(&desk.addr).expect("the window");
        let ask = format!(
            "{method} /{}/{route} HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://{addr}\r\nContent-Length: 0\r\n\r\n",
            desk.token,
            addr = desk.addr
        );
        stream.write_all(ask.as_bytes()).expect("the request");
        // sent and taken up, then gone
        std::thread::sleep(Duration::from_millis(5));
    };
    cut("POST", "login");
    let deadline = Instant::now() + harness::HANG;
    let link = loop {
        let said = answer(desk.get("update"), &mut heard);
        if let Some(link) = said["login"]["link"].as_str() {
            break link.replace("To log in, open: ", "");
        }
        assert!(Instant::now() < deadline, "the click was lost: {said}");
        std::thread::sleep(Duration::from_millis(50));
    };
    harness::approve(&link, Some("alice"));
    for _ in 0..20 {
        cut("GET", "update");
    }
    let said = over(&desk, &mut heard);
    assert_eq!(said["account"], "alice", "{said}");
    let list = desk.ask(&json!({ "address": "" }));
    assert_eq!(list["basis"], said["basis"], "one account for both");
}

/// The link is handed to the person's own browser, once, as the click
/// starts the login: not to the window's, which is opened on a profile
/// that knows no account of theirs, and not again at a second click or a
/// reading. What the window says of it is that it asked.
#[cfg(unix)]
#[test]
fn a_logins_link_is_handed_once_to_the_persons_own_browser() {
    let scratch = harness::scratch("opens");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let _daemon = harness::daemon(&base, &[]);
    let record = base.join("window.txt");
    let browser = crate::launch::staying(&base, "window", &record, true);
    let desk = harness::start_in(&browser, &base, &[]);
    let link = sign_in(&desk, &mut heard);
    assert_eq!(sign_in(&desk, &mut heard), link);
    let said = answer(desk.get("update"), &mut heard);
    assert!(
        said["login"]["handed"]
            .as_str()
            .is_some_and(|words| words.starts_with("(asked your system to open it")),
        "{said}"
    );
    let deadline = Instant::now() + harness::HANG;
    while harness::handed(&base).is_empty() {
        assert!(Instant::now() < deadline, "the opener was handed nothing");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(harness::handed(&base), [link.as_str()]);
    let window = std::fs::read_to_string(&record).expect("the window's arguments");
    assert!(!window.contains(&link), "{window}");
    // the page gone, the program ends and the stand-in with it
    assert_eq!(desk.post("here", "").status, 204);
    assert_eq!(desk.post("bye", "").status, 204);
    let mut desk = desk;
    desk.proc.wait_exit(harness::HANG);
}
