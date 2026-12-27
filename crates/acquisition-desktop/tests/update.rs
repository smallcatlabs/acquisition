//! The refresh a click starts (C232, a click in the desktop window is a
//! command typed at the terminal: Update is `acq refresh --apply --to-end`,
//! Stop its cancel; C233, the window reaches a daemon as `acq` does, at a
//! click, unless it is from before an update), through the program's three
//! routes with no browser. What a round says and when it ends is the verbs'
//! (`acquisition-verbs/tests/daemon.rs` and the round's golden,
//! `fixtures/round.txt`); what is pinned here is what the program adds: the
//! league the window stands in, one refresh of its own a window, a Stop that
//! names the window's own job, the refusals' kind and words, and no daemon
//! reached before a click.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::harness::{self, Desktop, seeded};
use crate::served::address_of;

/// What a click on Update sends: the address the window stands at.
fn click(desk: &Desktop) -> (u16, Value) {
    answer(desk.post(
        "update",
        &json!({ "address": address_of(desk) }).to_string(),
    ))
}

/// What a click on Stop sends: the job the page drew.
fn stop(desk: &Desktop, job: u64) -> (u16, Value) {
    answer(desk.post("update/stop", &json!({ "job_id": job }).to_string()))
}

/// One reading of the round, which must be answered.
fn read(desk: &Desktop) -> Value {
    let (status, said) = answer(desk.get("update"));
    assert_eq!(status, 200, "{said}");
    said
}

/// A route's status and what it says: of a body that is no click the
/// whole; else the round, `{}` where the answer names none, and in it, as
/// `refused`, what the last click was refused for, where one was.
fn answer(reply: harness::Reply) -> (u16, Value) {
    let mut said: Value =
        serde_json::from_str(&reply.body).unwrap_or_else(|e| panic!("{e}: {}", reply.body));
    if reply.status != 200 {
        return (reply.status, said);
    }
    let round = said["round"].take();
    let mut round = if round.is_null() { json!({}) } else { round };
    if let Some(refused) = said.get("refused") {
        round["refused"] = refused.clone();
    }
    (reply.status, round)
}

/// The basis the store stands at, as a reading says it.
fn basis(desk: &Desktop) -> Value {
    let said: Value = serde_json::from_str(&desk.get("update").body).expect("JSON");
    assert!(said["basis"].is_object(), "{said}");
    said["basis"].clone()
}

/// A refusal as the page reads it, an answer like any other: its kind and
/// its words, which name no record's id (C116: a capital and one to three
/// digits, a whole word).
fn refused(answered: &(u16, Value), kind: &str) -> String {
    let (status, said) = answered;
    assert_eq!(*status, 200, "{said}");
    let refusal = &said["refused"];
    assert_eq!(refusal["kind"], kind, "{said}");
    let words = refusal["error"].as_str().expect("the refusal's words");
    for word in words.split(|c: char| !c.is_ascii_alphanumeric()) {
        let mut chars = word.chars();
        let id = chars.next().is_some_and(|c| c.is_ascii_uppercase())
            && (1..=3).contains(&chars.as_str().len())
            && chars.all(|c| c.is_ascii_digit());
        assert!(!id, "{word} in {words:?}");
    }
    words.to_string()
}

/// Job `id` as `acq status` says it, under the world at `base`.
fn state(base: &Path, id: u64) -> String {
    let said: Value =
        serde_json::from_str(&harness::acq(base, &["status", &id.to_string(), "--json"]))
            .expect("one document");
    said["state"].as_str().expect("a state").to_string()
}

/// Stop the daemon running under `base` and wait until none answers.
fn stop_daemon(base: &Path) {
    harness::acq(base, &["daemon", "stop"]);
    let deadline = Instant::now() + harness::HANG;
    while !harness::no_daemon_appeared(base) {
        assert!(Instant::now() < deadline, "the daemon did not stop");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// C232: Update in a logged-in world answers the round it submitted,
/// open, its job named; a second click while that round is open starts
/// nothing and answers the same round, as a terminal runs one command at
/// a time; readings, one a request, come through a later round to the
/// refresh's end, no fault, with nothing of the league left to send.
/// Before the click there is no round, and one that is over reads the
/// same end again. What a click
/// before each was refused for is gone once the click is accepted. The
/// document's keys, their order and its interval are the verbs' golden's
/// (C122).
#[test]
fn update_answers_its_round_and_readings_come_to_its_end() {
    let scratch = harness::scratch("update");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    assert_eq!(read(&desk), json!({}));
    refused(
        &answer(desk.post("update", r#"{"address": ""}"#)),
        "refused",
    );

    let (status, started) = click(&desk);
    assert_eq!(status, 200, "{started}");
    assert!(started.get("refused").is_none(), "{started}");
    let id = started["job_id"].as_u64().expect("the round's job");
    assert_eq!(started["open"], true, "{started}");
    assert!(
        started["applied"]
            .as_str()
            .is_some_and(|said| said.contains(&format!("job {id}"))),
        "{started}"
    );
    let other = stop(&desk, id + 1);
    refused(&other, "refused");
    assert_eq!(other.1["job_id"], id, "the round stands: {other:?}");
    assert_eq!(click(&desk), (200, started), "a second click");

    let deadline = Instant::now() + harness::HANG;
    let end = loop {
        let said = read(&desk);
        assert!(said.get("fault").is_none(), "{said}");
        if said["open"] == false {
            break said;
        }
        assert!(Instant::now() < deadline, "the round did not end: {said}");
        std::thread::sleep(Duration::from_millis(200));
    };
    assert_eq!(state(&base, id), "done");
    let last = end["job_id"].as_u64().expect("the last round's job");
    assert!(last > id, "the maps' pages are a later round's: {end}");
    assert_eq!(state(&base, last), "done");
    // the tabs and their pages: the policy keeps no characters
    let left = "refresh tabs --pages --older-than 1h --plan --realm pc --league Standard --json";
    let left = harness::acq(&base, &left.split(' ').collect::<Vec<_>>());
    let left: Value = serde_json::from_str(&left).expect("JSON");
    assert_eq!(left["plan"]["logical_requests"], 0, "{left}");
    let asked = &left["plan"]["basis"]["request"]["tabs"];
    assert_eq!(asked, &serde_json::json!({}), "every tab: {left}");
    assert_eq!(read(&desk), end, "a refresh that is over");
}

/// C232 (a click has the command's words) and C116: a click is refused,
/// its kind and words naming no id, where the
/// window stands in no league (the program's own sentence), which starts
/// no daemon; where the account has no session in the daemon running; and
/// where it has no sync policy. No round is held after any of them, and
/// each reading after one says what the click was refused for.
#[test]
fn update_is_refused_with_no_league_no_session_or_no_policy() {
    let scratch = harness::scratch("refused");
    let base = scratch.0.clone();
    seeded::Seeded::owner().write(&base.join("store"), harness::now() - 3600);

    let nowhere = harness::start_clicking(harness::exe(), &base, harness::ACCOUNT, &[]);
    let click_nowhere = click(&nowhere);
    assert_eq!(
        refused(&click_nowhere, "refused"),
        "Update refreshes the league the window stands in: choose a league first"
    );
    assert!(click_nowhere.1.get("job_id").is_none(), "{click_nowhere:?}");
    assert_eq!(read(&nowhere), click_nowhere.1);
    assert_eq!(read(&nowhere), click_nowhere.1, "until a click is accepted");
    assert!(
        harness::no_daemon_appeared(&base),
        "a click with no league started a daemon"
    );

    let _daemon = harness::daemon(&base, &[]);
    let unsigned = harness::start_clicking(
        harness::exe(),
        &base,
        harness::ACCOUNT,
        &harness::PC_STANDARD,
    );
    let clicked = click(&unsigned);
    let words = refused(&clicked, "not_logged_in");
    assert!(words.ends_with("click Sign in"), "{words}");
    assert_eq!(read(&unsigned), clicked.1);

    // an account logged in whose files hold no sync policy
    harness::login(&harness::acq_exe(), &base, Some("dana"), &[]);
    harness::acq(&base, &["policy", "--account", "dana"]);
    let unruled = harness::start_clicking(harness::exe(), &base, "dana", &harness::PC_STANDARD);
    let clicked = click(&unruled);
    let words = refused(&clicked, "refused");
    assert!(words.contains("no sync policy"), "{words}");
    assert_eq!(read(&unruled), clicked.1);
}

/// C232 (Stop is `acq cancel` of a refresh the window shows): with two
/// accounts' refreshes held open by a daemon that sends no more, the
/// window over one account refuses a Stop of the other's job, saying so,
/// and both jobs stay open; each window's Stop of its own job ends it
/// cancelled.
#[test]
fn stop_refuses_a_refresh_of_another_account() {
    let scratch = harness::scratch("stopother");
    let base = scratch.0.clone();
    // the sends of both setups (each login's three and its listing): the
    // daemon halts on the last, and every job after it waits (C25)
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "8")]);
    harness::logged_in(&base, "alice");
    harness::logged_in(&base, "bob");
    let alice = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let bob = harness::start_clicking(harness::exe(), &base, "bob", &harness::PC_STANDARD);
    let (status, mine) = click(&alice);
    assert_eq!(status, 200, "{mine}");
    let (status, theirs) = click(&bob);
    assert_eq!(status, 200, "{theirs}");
    let (mine, theirs) = (
        mine["job_id"].as_u64().expect("alice's job"),
        theirs["job_id"].as_u64().expect("bob's job"),
    );

    assert_eq!(
        refused(&stop(&alice, theirs), "refused"),
        format!("this window shows no refresh as job {theirs}: nothing was stopped")
    );
    for id in [mine, theirs] {
        let now = state(&base, id);
        assert!(now == "waiting" || now == "running", "job {id} is {now}");
    }

    for (desk, id) in [(&bob, theirs), (&alice, mine)] {
        let (status, end) = stop(desk, id);
        assert_eq!(status, 200, "{end}");
        assert!(end.get("refused").is_none(), "a Stop accepted: {end}");
        assert_eq!(
            (&end["job_id"], &end["open"]),
            (&json!(id), &json!(false)),
            "{end}"
        );
        assert_eq!(state(&base, id), "cancelled");
    }
}

/// C232 (Stop is `acq cancel` of a refresh the window shows): a Stop that
/// reaches a round whose job ended in the daemon since the page last read
/// it cancels nothing and answers the job's end, no fault, and the job is
/// done, not cancelled; once the window holds its round's end, a Stop of
/// its job answers that end and contacts nothing, so no daemon appears
/// where the last one stopped; a Stop of any other job is refused and
/// nothing is cancelled.
#[test]
fn stop_of_a_refresh_that_just_ended_answers_its_end() {
    let scratch = harness::scratch("stopended");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let (status, started) = click(&desk);
    assert_eq!(status, 200, "{started}");
    let id = started["job_id"].as_u64().expect("the round's job");
    harness::acq(&base, &["result", &id.to_string(), "--wait", "--json"]);

    let (status, end) = stop(&desk, id);
    assert_eq!(status, 200, "{end}");
    assert_eq!((&end["job_id"], &end["open"]), (&json!(id), &json!(false)));
    assert!(end.get("fault").is_none(), "{end}");
    assert_eq!(state(&base, id), "done");
    assert_eq!(read(&desk), end);

    // the round over, no daemon running: its Stop is its end, contacting
    // nothing; another job's is refused, and nothing is cancelled
    stop_daemon(&base);
    assert_eq!(stop(&desk, id), (200, end));
    assert_eq!(
        refused(&stop(&desk, id + 1), "refused"),
        format!(
            "this window shows no refresh as job {}: nothing was stopped",
            id + 1
        )
    );
    assert!(
        harness::no_daemon_appeared(&base),
        "a Stop of a round that is over reached a daemon"
    );
}

/// C232 (Update is the way on, and no command is): a window whose daemon
/// stopped under its refresh names no command and no terminal, neither
/// while the refresh is open nor once it is over, when what it says ends
/// at the button; and its readings started no daemon. When a refresh is
/// over so is the verbs' (`tests/daemon.rs`).
#[test]
fn a_refresh_whose_daemon_stopped_names_the_button_and_no_command() {
    let scratch = harness::scratch("gone");
    let base = scratch.0.clone();
    // the setup's sends: a daemon that sends no more holds the job open
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let (status, started) = click(&desk);
    assert_eq!((status, &started["open"]), (200, &json!(true)), "{started}");
    stop_daemon(&base);

    let mut said = read(&desk);
    assert_eq!(said["open"], true, "absent once: {said}");
    let deadline = Instant::now() + harness::HANG;
    loop {
        let words = said["fault"].as_str().expect("what it met");
        assert!(
            !words.contains("acq ") && !words.contains("terminal"),
            "{words}"
        );
        if said["open"] == false {
            assert!(words.ends_with("click Update"), "{words}");
            break;
        }
        assert!(Instant::now() < deadline, "the round did not end: {said}");
        std::thread::sleep(Duration::from_millis(200));
        said = read(&desk);
    }
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");
}

/// C233 (a look starts no daemon): a program asked everything but Update,
/// read as it opens and once a landing moved the facts, each of them a
/// look for a refresh started elsewhere, its asks answered, a Stop of a
/// job it never started refused and bodies that are no click refused,
/// reaches no daemon, and none appears in its world. What it does say is
/// that a basis moved (C16, the one feed line): each reading says the
/// basis an ask answers, and another once a response lands by another
/// handle, which the next ask then answers. The same of a window over an
/// account that signed in before with nothing fetched, whose first run
/// offers a look-up and does none.
#[test]
fn a_window_never_clicked_reaches_no_daemon() {
    let scratch = harness::scratch("unclick");
    let base = scratch.0.clone();
    seeded::Seeded::owner().write(&base.join("store"), harness::now() - 3600);
    let desk = harness::start_clicking(
        harness::exe(),
        &base,
        harness::ACCOUNT,
        &harness::PC_STANDARD,
    );
    assert_eq!(read(&desk), json!({}));
    let asked =
        desk.ask(&json!({ "address": address_of(&desk), "rows": { "at": "pick", "count": 40 } }));
    assert!(asked["address"].is_string(), "{asked}");
    let before = basis(&desk);
    assert_eq!(asked["basis"], before);
    harness::land_bulk(&base.join("store"), "b0000", "Landed");
    assert_ne!(basis(&desk), before, "a response landed");
    let asked = desk.ask(&json!({ "address": address_of(&desk) }));
    assert_eq!(asked["basis"], basis(&desk));
    let stopped = stop(&desk, 1);
    assert_eq!(
        refused(&stopped, "refused"),
        "this window shows no refresh as job 1: nothing was stopped"
    );
    for (route, body) in [
        ("update", "{}"),
        ("update", r#"{"address": "", "league": "Standard"}"#),
        ("update/stop", r#"{"job_id": "1"}"#),
        ("update/stop", "not json"),
        ("update/dismiss", "{}"),
        ("keep", r#"{"realm": "pc", "league": "Standard"}"#),
        (
            "keep",
            r#"{"realm": "pc", "league": "Standard", "revision": 0, "account": "bob"}"#,
        ),
    ] {
        let (status, said) = answer(desk.post(route, body));
        assert_eq!(
            (status, &said["kind"]),
            (400, &json!("not_a_click")),
            "{route} {body}"
        );
    }
    assert_eq!(read(&desk), stopped.1);
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");

    let scratch = harness::scratch("unclicked");
    let base = scratch.0.clone();
    let daemon = harness::daemon(&base, &[]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    // a terminal's first `acq policy` makes the account's files
    harness::acq(&base, &["policy"]);
    stop_daemon(&base);
    drop(daemon);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    for _ in 0..3 {
        let said: Value = serde_json::from_str(&desk.get("update").body).expect("JSON");
        assert_eq!(said["first"]["look_up"], "Look up my leagues", "{said}");
        assert!(said.get("again").is_none(), "{said}");
        let document = desk.ask(&json!({ "address": "" }));
        assert_eq!(document["body"], "choose", "{document}");
        assert!(document["notice"].is_string(), "no league held: {document}");
    }
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");
}

/// C233: a refresh a terminal started is in the first reading's answer,
/// beside no round of the window's own, with the seconds to the next
/// reading; and a click on its Stop, then on its Dismiss, each answered in
/// the one shape: it is over, and then gone, a refusal before the click
/// gone with it. When it is found is the verbs' (`tests/daemon.rs`).
#[test]
fn a_refresh_started_elsewhere_is_in_the_answer_until_it_is_dismissed() {
    let scratch = harness::scratch("elsewhere");
    let base = scratch.0.clone();
    // the setup's sends: a daemon that sends no more holds it open
    let _daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "4")]);
    harness::logged_in(&base, "alice");
    let job = harness::elsewhere(&base, "alice");
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let whole = |reply: harness::Reply| -> Value {
        assert_eq!(reply.status, 200, "{}", reply.body);
        serde_json::from_str(&reply.body).expect("JSON")
    };

    let found = whole(desk.get("update"));
    assert!(found.get("round").is_none(), "{found}");
    assert_eq!(found["again"], 1, "{found}");
    let others = found["others"].as_array().expect("the refreshes");
    assert_eq!(others.len(), 1, "{found}");
    assert_eq!(
        (&others[0]["job_id"], &others[0]["open"]),
        (&json!(job), &json!(true)),
        "{found}"
    );
    refused(&stop(&desk, job + 100), "refused");

    let click = |route: &str| whole(desk.post(route, &json!({ "job_id": job }).to_string()));
    let stopped = click("update/stop");
    assert_eq!(stopped["others"][0]["open"], false, "{stopped}");
    assert!(stopped["others"][0]["report"].is_string(), "{stopped}");
    for gone in ["again", "refused"] {
        assert!(stopped.get(gone).is_none(), "{gone}: {stopped}");
    }
    assert_eq!(state(&base, job), "cancelled");
    let dismissed = click("update/dismiss");
    assert!(dismissed.get("others").is_none(), "{dismissed}");
}

/// C47: a store the window cannot read is said, not left out: each
/// reading's `basis` is null while the facts cannot be read, the ask a
/// page then makes is refused in the store's words, and once they read
/// again the basis is the one it was.
#[test]
fn a_reading_over_a_store_that_cannot_be_read_says_its_basis_is_null() {
    let scratch = harness::scratch("unread");
    let base = scratch.0.clone();
    let world = base.join("store");
    seeded::Seeded::owner().write(&world, harness::now() - 3600);
    let desk = harness::start_clicking(
        harness::exe(),
        &base,
        harness::ACCOUNT,
        &harness::PC_STANDARD,
    );
    let whole =
        |desk: &Desktop| -> Value { serde_json::from_str(&desk.get("update").body).expect("JSON") };
    let before = whole(&desk)["basis"].clone();
    assert!(before.is_object(), "{before}");

    harness::facts_readable(&world, false);
    let said = whole(&desk);
    assert_eq!(said.get("basis"), Some(&Value::Null), "{said}");
    let asked = desk.post_ask(&json!({ "address": address_of(&desk) }).to_string());
    let words = serde_json::from_str::<Value>(&asked.body).expect("JSON")["words"].clone();
    assert!(
        asked.status == 500 && words.as_str().is_some_and(|w| w.contains("account")),
        "{} {words}",
        asked.status
    );

    harness::facts_readable(&world, true);
    assert_eq!(whole(&desk)["basis"], before);
}

/// C232 and C233: every click on Update looks, whatever comes of it: one
/// row for each way a click returns, each over a window that no reading
/// was asked of, with a refresh started elsewhere beforehand. The answer
/// names what the click was refused for, or nothing, and that refresh,
/// open, so with its Stop. Three rows have none to show: the daemon has
/// ended the jobs of an account with no session, and two windows open no door,
/// so neither starts a daemon nor replaces one: one from before an update,
/// and one that can start no daemon where none runs.
#[test]
fn every_click_on_update_shows_a_refresh_started_elsewhere_whatever_it_is_refused_for() {
    let scratch = harness::scratch("clicks");
    let base = scratch.0.clone();
    let covered = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    // erin's refresh is ended before any other is started, and sends
    // nothing: her login's three sends are the first daemon's ceiling, so
    // it holds the refresh whole (C25), and the next daemon, which has no
    // session for her, fails it unsent
    let first = harness::daemon(&base, &[("ACQ_MAX_SENDS", "3")]);
    harness::login(&harness::acq_exe(), &base, Some("erin"), &[]);
    harness::acq(&base, &["policy", "set", "--account", "erin", covered]);
    let erins = harness::elsewhere(&base, "erin");
    stop_daemon(&base);
    drop(first);
    // the sends of the setup left (alice's login's three and her listing,
    // and a second login's two): the daemon halts on the last, and every
    // refresh after it is held whole
    let mut daemon = harness::daemon(&base, &[("ACQ_MAX_SENDS", "6")]);
    let ended = Instant::now() + harness::HANG;
    while state(&base, erins) != "failed" {
        assert!(Instant::now() < ended, "erin's refresh did not end");
        std::thread::sleep(Duration::from_millis(50));
    }
    harness::logged_in(&base, "alice");
    harness::login(&harness::acq_exe(), &base, Some("dana"), &[]);
    harness::acq(&base, &["policy", "--account", "dana"]);
    let [alices, danas] = ["alice", "dana"].map(|u| harness::elsewhere(&base, u));
    let (stale_in, stale) = installed();
    let window = |program: &Path, user: &str| {
        harness::start_clicking(program, &base, user, &harness::PC_STANDARD)
    };
    let opened_before = window(&stale, "alice");
    place(
        &harness::acqd_beside(harness::exe()),
        &stale_in.0.join(acquisition_client::locator::ACQD),
    );
    let alice = window(harness::exe(), "alice");
    let standard = address_of(&alice);
    let elsewhere_in = standard.replace("Standard", "Hardcore");
    assert_ne!(standard, elsewhere_in);

    let mut wrong = Vec::new();
    let mut row = |came: &str, desk: &Desktop, address: &str, kind: Option<&str>, jobs: &[u64]| {
        let reply = desk.post("update", &json!({ "address": address }).to_string());
        let said: Value = serde_json::from_str(&reply.body).expect("JSON");
        let others: Vec<u64> = said["others"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|one| one["open"] == true)
            .filter_map(|one| one["job_id"].as_u64())
            .collect();
        if said["refused"]["kind"].as_str() != kind || others != jobs {
            wrong.push(format!("{came}: {said}"));
        }
    };
    let (mine, exe) = ([alices], harness::exe());
    row(
        "no league",
        &window(exe, "alice"),
        "",
        Some("refused"),
        &mine,
    );
    let (dana, erin) = (window(exe, "dana"), window(exe, "erin"));
    row("no policy", &dana, &standard, Some("refused"), &[danas]);
    row("no session", &erin, &standard, Some("not_logged_in"), &[]);
    let uncovered = window(exe, "alice");
    row(
        "a planning refusal",
        &uncovered,
        &elsewhere_in,
        Some("refused"),
        &mine,
    );
    row("accepted", &alice, &standard, None, &mine);
    let second = harness::elsewhere(&base, "alice");
    row(
        "its own round open",
        &alice,
        &standard,
        None,
        &[alices, second],
    );
    let both = [alices, second];
    row(
        "no league, its own round open",
        &alice,
        "",
        Some("refused"),
        &both,
    );
    row(
        "an update since",
        &opened_before,
        &standard,
        Some("incompatible"),
        &[],
    );
    assert!(daemon.0.try_wait().expect("the daemon").is_none());

    stop_daemon(&base);
    let (_alone_in, alone) = installed();
    row(
        "no door",
        &window(&alone, "alice"),
        &standard,
        Some("spawn_failed"),
        &[],
    );
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// C233, what the program adds to the window's door (the door itself is
/// pinned by the verbs' `a_window_from_before_an_update_replaces_nothing`):
/// a click in a window whose `acqd` is not what stood beside it when it
/// opened is answered in the door's one sentence and kind, as any
/// refusal is, and reaches no daemon. Staged as an install that adds an
/// `acqd` beside a program that opened with none: a link of the program
/// in a directory of its own under the build, the build's `acqd` linked
/// beside it once it is serving.
#[test]
fn a_click_in_a_window_from_before_an_update_says_so_and_reaches_no_daemon() {
    let scratch = harness::scratch("stale");
    let base = scratch.0.clone();
    seeded::Seeded::owner().write(&base.join("store"), harness::now() - 3600);
    let (installation, program) = installed();
    let desk = harness::start_clicking(&program, &base, harness::ACCOUNT, &harness::PC_STANDARD);
    place(
        &harness::acqd_beside(harness::exe()),
        &installation.0.join(acquisition_client::locator::ACQD),
    );

    let clicked = click(&desk);
    assert_eq!(
        refused(&clicked, "incompatible"),
        acquisition_verbs::Fault::Updated.to_string()
    );
    assert_eq!(read(&desk), clicked.1);
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");
}

/// The program placed in a directory of its own beside the build's, with
/// no `acqd` beside it: the directory, removed when it drops, and the
/// program in it.
fn installed() -> (harness::Scratch, PathBuf) {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = harness::exe()
        .parent()
        .expect("the build's directory")
        .join("own-installations")
        .join(format!(
            "desktop-{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the installation's directory");
    let installation = harness::Scratch(dir);
    let program = installation
        .0
        .join(harness::exe().file_name().expect("the program's name"));
    place(harness::exe(), &program);
    (installation, program)
}

/// `from` placed at `to`: a hard link where the filesystem makes one,
/// else a copy.
fn place(from: &Path, to: &Path) {
    if std::fs::hard_link(from, to).is_err() {
        std::fs::copy(from, to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
    }
}
