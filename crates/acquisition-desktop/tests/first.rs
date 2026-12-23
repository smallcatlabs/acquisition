//! A new account's first league in the window (C232, a click in the window
//! is a command typed at the terminal; C168, a page writes intent as the
//! verbs do): from Sign in to its items with no terminal. What a first run
//! offers and when its click is refused is the verbs'
//! (`acquisition-verbs/tests/`); what is pinned here is what the program
//! and its page add.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::harness::{self, Desktop, Page, seeded};

/// The bar's answer to a request.
fn answer(reply: harness::Reply) -> Value {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).expect("JSON")
}

/// The bar's answer once `done` holds of one.
fn until(desk: &Desktop, done: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + harness::HANG;
    loop {
        let said = answer(desk.get("update"));
        if done(&said) {
            return said;
        }
        assert!(Instant::now() < deadline, "it never held: {said}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The id and the kind of every job the daemon under `base` lists.
fn jobs(base: &std::path::Path) -> Vec<Value> {
    let jobs = harness::acq(base, &["jobs", "--json", "--all"]);
    let jobs: Value = serde_json::from_str(&jobs).expect("JSON");
    let rows = jobs["rows"].as_array().expect("the jobs").iter();
    rows.map(|job| json!([job["id"], job["kind"]])).collect()
}

/// The stored sync policy, as `acq policy --json` answers it.
fn policy(base: &std::path::Path) -> Value {
    serde_json::from_str(&harness::acq(base, &["policy", "--json"])).expect("JSON")
}

/// Sign in, one click on a league, and every item of it is in the window:
/// the stored policy names the league with every tab and every character;
/// a known item of a tab is on the page under that tab's head, and a known
/// one of a character under that character's; and a terminal's
/// plan has nothing left to send, the pages a later round alone finds
/// among what was fetched.
#[test]
fn a_new_player_goes_from_sign_in_to_every_item_of_a_league_in_one_click() {
    let scratch = harness::scratch("first");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    page.navigate(&desk.url);
    let signin = "document.getElementById('signin')";
    page.cdp.until(&format!("!{signin}.disabled"));
    page.cdp.click(signin);
    let link = "document.querySelector('#login [data-key=\"link\"]')";
    page.cdp.until(&format!("{link} !== null"));
    let link = page.cdp.eval(&format!("{link}.textContent"));
    let link = link
        .as_str()
        .and_then(|l| l.strip_prefix("To log in, open: "));
    harness::approve(link.expect("the link"), Some("alice"));

    let league = "document.querySelector('#first > [data-realm=\"pc\"][data-league=\"Standard\"]')";
    page.cdp
        .until(&format!("{league} !== null && !{league}.disabled"));
    page.cdp.click(league);
    page.cdp.until(
        "document.getElementById('first').hidden \
         && document.getElementById('update').textContent === 'Update' \
         && document.querySelector('#refresh [data-key=\"report\"]') !== null",
    );
    let shown = page
        .cdp
        .eval("document.querySelector('#refresh').innerText");
    let ended = until(&desk, |_| true);
    assert!(ended["round"].get("fault").is_none(), "{ended}");
    assert_eq!(ended["round"]["open"], false, "{shown}");

    let policy = policy(&base);
    assert_eq!(policy["policy"]["written_via"], "desktop", "{policy}");
    let kept = &policy["policy"]["value"]["realms"]["pc"]["leagues"]["Standard"];
    assert_eq!(
        (&kept["tabs"], &kept["characters"]),
        (&json!("all"), &json!("all")),
        "{policy}"
    );
    for (kind, name, holds) in [
        ("tab", "Dump", "Empyrean Knot"),
        ("character", "StashHoarder", "Alpha's Howl"),
    ] {
        let head = format!(
            "Array.from(document.querySelectorAll('.row.place[data-kind=\"{kind}\"]')) \
               .find((row) => row.querySelector('.name').textContent === '{name}')"
        );
        page.cdp.until(&format!("{head} !== undefined"));
        page.cdp.click(&head);
        // open: the rows under its head, up to the next one, all items
        let under = format!(
            "(() => {{ const names = []; \
               for (let at = Number({head}.dataset.row) + 1; ; at += 1) {{ \
                 const row = document.querySelector(`#body .row[data-row=\"${{at}}\"]`); \
                 if (row?.dataset.id === undefined) return names; \
                 names.push(row.firstElementChild.textContent); }} }})()"
        );
        page.cdp.until(&format!("{under}.length > 0"));
        let names = page.cdp.eval(&under);
        let held = names.as_array().expect("the names").iter();
        assert!(
            held.filter_map(Value::as_str)
                .any(|one| one.contains(holds)),
            "{holds} under {name}: {names}"
        );
    }
    let left = [
        "refresh", "--plan", "--realm", "pc", "--league", "Standard", "--json",
    ];
    let left: Value = serde_json::from_str(&harness::acq(&base, &left)).expect("JSON");
    assert_eq!(left["plan"]["logical_requests"], 0, "{left}");
}

/// C168: a click on a league that is refused writes nothing and starts no
/// Update: one at a revision a terminal's write moved, whose answer has the
/// verbs' refusal whole, the revision that stands in it, and offers the
/// leagues again at that one; and, once one was kept, a second click, whose answer
/// has the first's refresh and no other. The one kept answers its receipt
/// and where the page then stands, and the terminal's league is left as it
/// was.
#[test]
fn a_refused_click_on_a_league_writes_nothing_and_starts_no_update() {
    let scratch = harness::scratch("firstrefused");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    harness::acq(&base, &["policy"]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    answer(desk.post("first", "{}"));
    let offered = until(&desk, |said| said.get("again").is_none());
    assert_eq!(offered["first"]["revision"], 0, "{offered}");
    let click = |league: &str, revision: &Value| {
        let picked = json!({ "realm": "pc", "league": league, "revision": revision });
        answer(desk.post("keep", &picked.to_string()))
    };

    let theirs = r#"{"version":3,"realms":{"pc":{"leagues":{"Hardcore":{"tabs":"all","max_age_seconds":60}}}}}"#;
    harness::acq(&base, &["policy", "set", theirs]);
    let (stands, before) = (policy(&base)["policy"].clone(), jobs(&base));
    let refused = click("Standard", &offered["first"]["revision"]);
    let why = &refused["refused"];
    assert_eq!(why["kind"], "conflict", "{refused}");
    assert_eq!(why["revision"], stands["revision"], "{refused}");
    assert_eq!(why["current"]["value"], stands["value"], "{refused}");
    let words = why["error"].as_str().expect("its words");
    assert!(words.ends_with("click the league again"), "{words}");
    assert_eq!(why["revision"], refused["first"]["revision"], "{refused}");
    for absent in ["round", "kept", "league"] {
        assert!(refused.get(absent).is_none(), "{absent}: {refused}");
    }
    assert_eq!(policy(&base)["policy"]["value"], stands["value"]);
    assert_eq!(jobs(&base), before, "no Update");

    let kept = click("Standard", &refused["first"]["revision"]);
    assert!(kept.get("refused").is_none(), "{kept}");
    assert!(kept.get("first").is_none(), "over once one is kept: {kept}");
    assert_eq!(kept["league"], json!({ "realm": "pc", "name": "Standard" }));
    assert_eq!(kept["kept"]["written"]["revision"], 2, "{kept}");
    let id = kept["round"]["job_id"].clone();
    assert!(id.is_u64(), "Update follows: {kept}");

    let ended = until(&desk, |said| said["round"]["open"] == false);
    let (stands, before) = (policy(&base)["policy"].clone(), jobs(&base));
    let second = click("Hardcore", &json!(2));
    assert_eq!(second["refused"]["kind"], "refused", "{second}");
    assert_eq!(second["round"], ended["round"], "the same refresh");
    assert_eq!(policy(&base)["policy"]["value"], stands["value"]);
    assert_eq!(jobs(&base), before, "no Update");
    let leagues = &stands["value"]["realms"]["pc"]["leagues"];
    assert_eq!(leagues["Hardcore"]["max_age_seconds"], 60, "{leagues}");
    assert_eq!(leagues["Standard"]["tabs"], "all", "{leagues}");
}

/// C232: the look-up follows a login that signs in the account the window
/// stands in, and no other: another one's login ends with nothing looked
/// up.
#[test]
fn a_login_looks_up_the_leagues_of_the_account_the_window_shows_alone() {
    let scratch = harness::scratch("firstother");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    harness::acq(&base, &["policy"]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let signed_in = |user: &str| {
        let link = answer(desk.post("login", "{}"))["login"]["link"].clone();
        let link = link
            .as_str()
            .and_then(|l| l.strip_prefix("To log in, open: "));
        harness::approve(link.expect("the link"), Some(user));
        until(&desk, |said| said["login"]["pending"] != true)
    };
    let other = signed_in("bob");
    let ended = other["login"]["ended"].as_str().expect("its end");
    assert!(ended.contains("bob"), "{other}");
    assert_eq!(other["account"], "alice", "{other}");
    assert_eq!(other["first"]["look_up"], "Look up my leagues", "{other}");
    let jobs = jobs(&base);
    assert!(jobs.iter().all(|job| job[1] == "profile"), "{jobs:?}");

    let hers = signed_in("alice");
    assert!(hers["first"].get("look_up").is_none(), "looking: {hers}");
    let offered = until(&desk, |said| said.get("again").is_none());
    let leagues = offered["first"]["leagues"].as_array().expect("the leagues");
    assert!(
        leagues.iter().any(|one| one["league"] == "Standard"),
        "{offered}"
    );
}

/// The world of an account that signed in before, its characters listed and
/// nothing fetched: one in Standard, one in `long`, a league named in one
/// long word.
fn listed(base: &std::path::Path, long: &str) {
    let mut world = seeded::Seeded::owner().alone(seeded::ALICE).no_policy();
    let responses = &mut world.accounts[0].responses;
    responses.retain(|r| r.endpoint == acquisition_store::Endpoint::Profile);
    responses.push(seeded::Response {
        endpoint: acquisition_store::Endpoint::Characters { realm: "pc".into() },
        body: json!({ "characters": [
            { "id": "c1", "name": "Exile", "class": "Witch", "level": 1, "league": "Standard" },
            { "id": "c2", "name": "Wanderer", "class": "Witch", "level": 1, "league": long },
        ] }),
        age: 0,
    });
    world.write(&base.join("store"), harness::now() - 3600);
}

/// C168: a league's button is one offer at one revision. A terminal's
/// write that keeps less of the league lands and the page takes a reading:
/// the button drawn before it is gone, so its click writes nothing and
/// starts no Update; the one in its place says what is kept, and its click
/// is answered by that. The leagues, one named in a word wider than the
/// window, are drawn whole in a narrow one.
#[test]
fn a_leagues_button_is_drawn_again_once_the_policy_moved() {
    let scratch = harness::scratch("firststale");
    let base = scratch.0.clone();
    let long = "Unbroken".repeat(20);
    listed(&base, &long);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    page.cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({ "width": 400, "height": 600, "deviceScaleFactor": 1, "mobile": false }),
    );
    page.navigate(&desk.url);
    let offer =
        |league: &str| format!("document.querySelector('#first [data-league=\"{league}\"]')");
    let standard = offer("Standard");
    page.cdp
        .until(&format!("{standard} !== null && !{standard}.disabled"));
    let whole = page.cdp.eval(&format!(
        "(() => {{ const pane = document.getElementById('first'); \
           const box = pane.getBoundingClientRect(); \
           const inside = (el) => {{ const at = el.getBoundingClientRect(); \
             return at.left >= box.left && at.right <= box.right && el.scrollWidth <= el.clientWidth; }}; \
           return {{ page: document.documentElement.scrollWidth <= innerWidth, \
                     pane: box.width > 0 && pane.scrollWidth <= pane.clientWidth, \
                     buttons: Array.from(pane.querySelectorAll('button'), inside), \
                     wraps: {}.querySelector('.name').offsetHeight > {standard}.querySelector('.name').offsetHeight }}; }})()",
        offer(&long)
    ));
    assert_eq!(
        whole,
        json!({ "page": true, "pane": true, "buttons": [true, true, true], "wraps": true })
    );

    // the revision of the last reading drawn, and the clicks sent
    page.cdp.eval(&format!(
        "(() => {{ window.before = {standard}; window.read = null; window.kept = 0; \
           const fetched = window.fetch; \
           window.fetch = async function (url) {{ \
             if (url === 'keep') window.kept += 1; \
             const reply = await fetched.apply(this, arguments); \
             if (url === 'update') {{ const said = await reply.clone().json(); \
               setTimeout(() => {{ window.read = said.first?.revision; }}, 0); }} \
             return reply; }}; return true; }})()"
    ));
    let narrow = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":60}}}}}"#;
    harness::acq(&base, &["policy", "set", narrow]);
    let stands = policy(&base)["policy"].clone();
    page.cdp
        .until(&format!("window.read === {}", stands["revision"]));
    page.cdp.eval("window.before.click()");
    assert_eq!(page.cdp.eval("window.kept"), 0, "a stale offer was sent");
    let said = answer(desk.get("update"));
    assert!(said.get("round").is_none(), "{said}");
    assert_eq!(policy(&base)["policy"]["value"], stands["value"]);

    let words = page.cdp.eval(&format!("{standard}.innerText"));
    let keeps = said["first"]["leagues"]
        .as_array()
        .expect("the leagues")
        .iter()
        .find(|one| one["league"] == "Standard")
        .and_then(|one| one["keeps"].as_str());
    let keeps = keeps.expect("what is kept of it");
    assert!(
        words.as_str().is_some_and(|words| words.contains(keeps)),
        "{keeps}: {words}"
    );
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");
}
