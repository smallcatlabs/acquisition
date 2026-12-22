//! A login from the window (C13, a person's act; C232, Sign in is `acq
//! auth`), through the program's routes with no page. What a login says
//! and when it ends is the verbs' (`acquisition-verbs/tests/daemon.rs` and
//! its golden, `fixtures/login.txt`); what is pinned here is what the
//! program adds: a window with no account to stand in, the account it then
//! stands in, the browser its link is handed to, and that no token comes
//! its way.

use std::path::Path;
use std::time::Instant;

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
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Every file under `dir`, a socket left out, with its bytes.
fn files_under(dir: &Path, into: &mut Vec<(String, Vec<u8>)>) {
    for entry in std::fs::read_dir(dir).expect("a directory of the test's") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            files_under(&path, into);
        } else if path.is_file() {
            // a file SQLite removed since it was listed holds nothing
            let bytes = std::fs::read(&path).unwrap_or_default();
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
/// the league the program was started with, and says who signed in.
///
/// Invariant 5, and no token in the program (#581): none is in any answer
/// the program gave through the whole login, nor in any file under the
/// test's world, its logs and its temporary directory included.
#[test]
fn a_window_with_no_account_opens_on_sign_in_and_stands_in_the_one_that_signed_in() {
    let scratch = harness::scratch("signin");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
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

/// A login as another account moves the window to it: the name, the store
/// it reads and the basis are the new account's, and the refreshes of the
/// one before leave the bar, their jobs untouched. A login as the account
/// the window stands in leaves its refreshes shown. A login given up
/// leaves the window where it stood, whatever becomes of its page.
#[test]
fn a_login_as_another_account_moves_the_window_and_one_as_the_same_does_not() {
    let scratch = harness::scratch("moves");
    let base = scratch.0.clone();
    let mut heard = Vec::new();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &["--league", "Standard"]);
    let click = json!({ "address": address_of(&desk) }).to_string();
    let round = answer(desk.post("update", &click), &mut heard);
    let job = round["round"]["job_id"].as_u64().expect("a round");

    let link = sign_in(&desk, &mut heard);
    harness::approve(&link, Some("alice"));
    let same = over(&desk, &mut heard);
    assert_eq!(same["account"], "alice");
    assert_eq!(same["round"]["job_id"], job, "{same}");
    assert!(same["login"]["ended"].is_string(), "{same}");
    harness::acq(&base, &["result", &job.to_string(), "--wait", "--json"]);
    let next = answer(desk.post("update", &click), &mut heard);
    assert!(next.get("refused").is_none(), "{next}");
    assert!(next.get("login").is_none(), "its end is said until a click");
    let job = next["round"]["job_id"].as_u64().unwrap_or(job);

    let link = sign_in(&desk, &mut heard);
    let given_up = answer(desk.post("login/stop", "{}"), &mut heard);
    assert_eq!(given_up["login"]["pending"], false, "{given_up}");
    harness::approve(&link, Some("carol"));
    let still = answer(desk.get("update"), &mut heard);
    assert_eq!(still["account"], "alice", "{still}");

    let link = sign_in(&desk, &mut heard);
    harness::approve(&link, Some("bob"));
    let moved = over(&desk, &mut heard);
    assert_eq!(moved["account"], "bob", "{moved}");
    assert!(moved.get("round").is_none(), "{moved}");
    assert_ne!(moved["basis"], same["basis"]);
    let document = desk.ask(&json!({ "address": address_of(&desk) }));
    assert_eq!(document["basis"], moved["basis"], "{document}");
    let notice = document["notice"].as_str().expect("bob holds no league");
    assert!(notice.contains("bob"), "{notice}");
    let ended = harness::acq(&base, &["result", &job.to_string(), "--wait", "--json"]);
    let ended: Value = serde_json::from_str(&ended).expect("JSON");
    assert_eq!(ended["outcome"], "success", "{ended}");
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
        std::thread::sleep(std::time::Duration::from_millis(20));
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
