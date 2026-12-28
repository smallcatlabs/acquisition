//! A window whose account does not open (C242): it opens all the same,
//! says why on its page and on the terminal, and its Try again opens the
//! account once nothing stands in the way. Which refusal sends a click to
//! the use door is the verbs' (`acquisition-verbs/tests/daemon.rs`,
//! `a_click_replaces_an_older_releases_daemon_and_opens_the_account_it_held`);
//! what is pinned here is what the program and its page add, the words a
//! player reads among it, in one golden (`tests/fixtures/refused.txt`).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::harness::{self, Desktop, Page};

/// The format the older release writes, which this build migrates.
const OLDER: i64 = 8;

/// The bar's answer to a request.
fn answer(reply: harness::Reply) -> Value {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).expect("JSON")
}

/// Why no account stands, which the answer says beside its button's word.
fn why(said: &Value) -> String {
    assert_eq!(said["account"], Value::Null, "{said}");
    assert_eq!(said["retry"], "Try again", "{said}");
    said["nobody"].as_str().expect("why").to_string()
}

/// A world alice has logged in to and fetched a listing in, its daemon
/// gone.
struct Held {
    base: PathBuf,
    /// Her facts and her prices.
    files: [PathBuf; 2],
    /// Where a daemon of this world listens.
    socket: PathBuf,
    _scratch: harness::Scratch,
}

fn held(tag: &str) -> Held {
    let scratch = harness::scratch(tag);
    let base = scratch.0.clone();
    let mut daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let status = harness::acq(&base, &["daemon", "status", "--json"]);
    let status: Value = serde_json::from_str(&status).expect("JSON");
    let socket = status["socket"].as_str().expect("its socket").into();
    harness::acq(&base, &["daemon", "stop"]);
    daemon.wait_exit(harness::HANG);
    let world = base.join("store").join("mock");
    let files = [
        acquisition_store::index::account_path(&world, "alice"),
        acquisition_store::annotations_path(&world, &harness::indexed_id(&base, "alice")),
    ];
    Held {
        base,
        files,
        socket,
        _scratch: scratch,
    }
}

impl Held {
    /// The format of alice's facts, set `to` one first where it is given.
    fn format(&self, to: Option<i64>) -> i64 {
        let facts = rusqlite::Connection::open(&self.files[0]).expect("the facts");
        if let Some(to) = to {
            facts
                .pragma_update(None, "user_version", to)
                .expect("the format set");
        }
        facts
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("the format")
    }

    fn bytes(&self) -> [Vec<u8>; 2] {
        self.files
            .each_ref()
            .map(|path| std::fs::read(path).expect("her file"))
    }

    fn store(&self) -> PathBuf {
        self.base.join("store")
    }
}

/// A click on Try again: the bar's answer.
fn try_again(desk: &Desktop) -> Value {
    answer(desk.post("retry", "{}"))
}

/// C242: over an account the store does not hold, facts a newer build
/// wrote, prices that do not open, and a store a command holds, the window
/// opens with its button, and what the page says of it is said on the
/// terminal too. A click on the first three says the same, and no daemon
/// is started, before it or after. On the last it tries for a daemon,
/// which cannot start: the click says that, ends nothing and leaves both
/// files as they were; and once the store is let go the next click opens
/// the account, contacting no daemon, and the button is gone. A click
/// after that changes nothing. The words of each are the golden's.
/// Regenerate with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p
/// acquisition-desktop --test main refused::`, then read the diff.
#[test]
fn a_window_whose_account_does_not_open_says_why_and_opens_it_once_it_can() {
    let held = held("refused");
    let base = held.base.clone();
    let current = held.format(None);
    let whole = held.bytes();
    let mut states: Vec<(&str, String)> = Vec::new();
    // the daemon a click starts exits on the held lock, and the door then
    // looks for another for as long as the hello's deadline
    let env = [("ACQ_HELLO_WITHIN", "0")];
    let opened = |account: &str| {
        let (desk, told) = harness::start_heard(&base, &["--account", account], &env);
        let said = answer(desk.get("update"));
        let why = why(&said);
        assert_eq!(told, format!("acq-desktop: {why}\n"));
        assert_eq!(desk.post_ask(r#"{"address": ""}"#).status, 204);
        (desk, why)
    };

    let newer = || {
        held.format(Some(current + 1));
    };
    let garbled = || std::fs::write(&held.files[1], [b'x'; 4096]).expect("no store");
    let rows: [(&str, &str, &dyn Fn()); 3] = [
        ("an account the store does not hold", "bob", &|| {}),
        ("facts a newer build wrote", "alice", &newer),
        ("prices that do not open", "alice", &garbled),
    ];
    for (name, account, stage) in rows {
        stage();
        let staged = held.bytes();
        let (desk, before) = opened(account);
        assert_eq!(why(&try_again(&desk)), before, "{name}");
        assert_eq!(held.bytes(), staged, "{name}");
        assert!(harness::no_daemon_appeared(&base), "{name}: a daemon");
        states.push((name, before));
        drop(desk);
        for (path, bytes) in held.files.iter().zip(&whole) {
            std::fs::write(path, bytes).expect("her file put back");
        }
    }

    held.format(Some(OLDER));
    let world = acquisition_store::world::World::observe_at(&held.store()).expect("the world");
    let lock = acquisition_store::world::Lock::acquire(&world.lock_path()).expect("the lock");
    let staged = held.bytes();
    let (desk, before) = opened("alice");
    states.push(("a store an older daemon, or a command, holds", before));
    let refused = why(&try_again(&desk));
    states.push(("a click on it where no daemon could start", refused));
    assert!(harness::no_daemon_appeared(&base), "a daemon beside it");
    assert_eq!(held.bytes(), staged, "a click that opened nothing wrote");
    drop(lock);
    let stands = try_again(&desk);
    assert_eq!(stands["account"], "alice", "{stands}");
    assert!(stands.get("nobody").is_none(), "{stands}");
    assert!(stands.get("retry").is_none(), "{stands}");
    assert_eq!(held.format(None), current);
    assert_eq!(try_again(&desk), stands, "a click in a window that stands");
    assert_eq!(desk.post_ask(r#"{"address": ""}"#).status, 200);
    assert!(harness::no_daemon_appeared(&base), "nothing to replace");

    // the facts a reader must find, so a blind regeneration fails
    let words = |name: &str| &states.iter().find(|(n, _)| *n == name).expect(name).1;
    let older = words("a store an older daemon, or a command, holds");
    assert!(
        older.starts_with(
            "alice's items are not open yet. An older Acquisition may still be running"
        ) && older
            .lines()
            .next()
            .is_some_and(|way| way.contains("click Try again"))
            && !older.contains("acq daemon stop"),
        "{older}"
    );
    let newer = words("facts a newer build wrote");
    assert!(newer.contains("install the newer one"), "{newer}");
    let door = words("a click on it where no daemon could start");
    assert!(
        door.contains("another process holds this world") && door.ends_with("click Try again"),
        "{door}"
    );
    let actual: String = states
        .iter()
        .map(|(name, said)| format!("== {name} ==\n{}\n", settled(said, &world)))
        .collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/refused.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &actual).expect("the golden");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    harness::same_text(
        &expected,
        &actual,
        "crates/acquisition-desktop/tests/fixtures/refused.txt",
        "ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-desktop --test main refused::",
    );
}

/// `said` with what each run, machine and platform names its own way.
fn settled(said: &str, world: &acquisition_store::world::World) -> String {
    let acqd = harness::acqd_beside(harness::exe());
    let acqd = acquisition_store::world::canonical(&acqd).expect("the daemon's path");
    said.replace(&world.lock_path().display().to_string(), "<lock>")
        .replace(&acqd.display().to_string(), "<acqd>")
        .replace(&format!("pid {}", std::process::id()), "pid <pid>")
        // how Windows says the same end
        .replace("exit code: 1", "exit status: 1")
}

/// C242 on the page, over an older release's daemon still running: at the
/// smallest window the words and the button are whole and in view beside
/// Sign in, and nothing else is to click; one click replaces that daemon,
/// and the page stands in the account, its button gone.
#[test]
fn one_click_on_the_page_replaces_an_older_daemon_and_shows_the_account() {
    let held = held("oldpage");
    held.format(Some(OLDER));
    let older = harness::Older::start(&held.store(), &held.socket);
    let desk = harness::start_with(harness::exe(), &held.base, &harness::PC_STANDARD);
    let mut page = Page::blank(&harness::profile_of(&held._scratch));
    page.cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({ "width": 700, "height": 600, "deviceScaleFactor": 1, "mobile": false }),
    );
    page.navigate(&desk.url);
    let button = "document.getElementById('retry')";
    page.cdp
        .until(&format!("!{button}.hidden && !{button}.disabled"));
    let said = why(&answer(desk.get("update")));
    let lines = "document.querySelector('#login > [data-key=nobody]').textContent";
    assert_eq!(page.cdp.eval(lines), said);
    assert_eq!(page.cdp.eval(&format!("{button}.textContent")), "Try again");
    let in_view = "['login', 'signin', 'retry'].every((id) => { \
         const node = document.getElementById(id); const at = node.getBoundingClientRect(); \
         return at.height > 0 && at.left >= 0 && at.right <= innerWidth && at.bottom <= innerHeight \
           && node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight; })";
    assert_eq!(page.cdp.eval(in_view), true);
    let reached = "Array.from(document.querySelectorAll('button, select, input, a, [tabindex]'))\
        .filter((n) => n.getClientRects().length > 0).map((n) => n.id)";
    assert_eq!(page.cdp.eval(reached), json!(["signin", "retry"]));
    assert_eq!(older.heard(), [""; 0], "contacted before the click");
    page.cdp.click(button);
    page.cdp.until(
        "document.getElementById('account').innerText === 'alice' \
         && document.querySelectorAll('#body .row.place').length > 0",
    );
    assert_eq!(
        page.cdp.eval(&format!(
            "[{button}.getClientRects().length, document.getElementById('login').hidden]"
        )),
        json!([0, true])
    );
    assert_eq!(older.heard(), ["hello", "daemon_stop"]);
    drop(page);
    harness::acq(&held.base, &["daemon", "stop"]);
}
