//! A new account's first league in the window (C232, a click in the window
//! is a command typed at the terminal): from Sign in to its items with no
//! terminal. What a first run offers and when its click is refused is the
//! verbs'
//! (`acquisition-verbs/tests/`); what is pinned here is what the program
//! and its page add.

use std::time::{Duration, Instant};

use acquisition_window::document::{Fetch, Fetches};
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

/// Sign in, one click on a league, and every item of it is in the window:
/// a known item of a tab is on the page under that tab's head, and a known
/// one of a character under that character's; a terminal's plan of the
/// league whole has nothing left to send, the characters a later round
/// alone finds among what was fetched; and the click wrote nothing
/// a person sets by hand.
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
    // a click opens it beside the window, and tells it nothing of the
    // window's address
    let opens = page.cdp.eval(&format!(
        "(({{ href, target, rel, textContent }}) => \
           [href === textContent, target, rel])({link}.querySelector('a'))"
    ));
    assert_eq!(opens, json!([true, "_blank", "noopener noreferrer"]));
    let link = page.cdp.eval(&format!("{link}.textContent"));
    let link = link.as_str();
    harness::approve(link.expect("the link"), Some("alice"));

    let league = "document.querySelector('#first > [data-realm=\"pc\"][data-league=\"Standard\"]')";
    page.cdp
        .until(&format!("{league} !== null && !{league}.disabled"));
    page.cdp.click(league);
    page.cdp.until(
        "document.getElementById('first').hidden \
         && document.getElementById('stop').disabled \
         && document.querySelector('#refresh [data-key=\"report\"]') !== null",
    );
    let shown = page
        .cdp
        .eval("document.querySelector('#refresh').innerText");
    let ended = until(&desk, |_| true);
    assert!(ended["round"].get("fault").is_none(), "{ended}");
    assert_eq!(ended["round"]["open"], false, "{shown}");

    let world = base.join("store").join("mock");
    let index = acquisition_store::Index::load(&world).expect("the accounts");
    let uuid = index.entries()[0].uuid.as_deref().expect("an id");
    let intent = acquisition_store::Annotations::open_read_only_for(&world, uuid).expect("made");
    assert!(intent.list(None, None).expect("a read").rows.is_empty());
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
    // how old it is stands beside each place and for the league
    let aged = "['.row.place .aged', '#ages .aged'].map((at) => \
                document.querySelector(at)?.textContent.replace(/[0-9]+ min ago/, 'just now'))";
    assert_eq!(
        page.cdp.eval(aged),
        json!(["just now", "oldest download just now"])
    );

    // the pages it left out, every tab's in one click
    let offer = "document.querySelector('#offer:not([hidden]) .one')";
    page.cdp.until(&format!(
        "{offer}?.textContent.startsWith('The pages of the map and unique tabs in Standard') \
         && !{offer}.querySelector('button').disabled"
    ));
    page.cdp.click(&format!("{offer}.querySelector('button')"));
    let over = "document.getElementById('stop').disabled \
                && !document.getElementById('update').disabled \
                && document.querySelector('#refresh [data-key=\"report\"]') !== null";
    page.cdp.until(&format!("{offer} === null && {over}"));
    let left = "refresh tabs --pages --older-than 1h --plan --realm pc --league Standard --json";
    let left = harness::acq(&base, &left.split(' ').collect::<Vec<_>>());
    let left: Value = serde_json::from_str(&left).expect("JSON");
    assert_eq!(left["plan"]["logical_requests"], 0, "{left}");

    let left = "refresh --older-than 1h --plan --realm pc --league Standard --json";
    let left = harness::acq(&base, &left.split(' ').collect::<Vec<_>>());
    let left: Value = serde_json::from_str(&left).expect("JSON");
    assert_eq!(left["plan"]["logical_requests"], 0, "{left}");
    for whole in ["tabs", "characters"] {
        let asked = &left["plan"]["basis"]["request"][whole];
        assert_eq!(asked, &json!({}), "every one of them: {left}");
    }
}

/// A league with none of the player's characters is in the bar's box, and
/// Update there downloads it; how that ended is there again once another
/// league was refreshed since.
#[test]
fn a_league_of_no_character_is_downloaded_and_its_end_outlasts_anothers_refresh() {
    let scratch = harness::scratch("secondleague");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::logged_in(&base, "alice");
    harness::acq(&base, &["leagues"]);
    let desk = harness::start_clicking(harness::exe(), &base, "alice", &harness::PC_STANDARD);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    page.navigate(&desk.url);
    let choose = |name: &str| {
        format!(
            "(() => {{ const select = document.getElementById('league'); \
               select.selectedIndex = Array.from(select.options) \
                 .findIndex((one) => one.dataset.name === '{name}'); \
               select.dispatchEvent(new Event('change')); }})()"
        )
    };
    let update = "document.getElementById('update')";
    let over = |league: &str| {
        format!(
            "document.querySelector('#refresh [data-key=\"headed\"]')?.textContent \
               === '{league} (Path of Exile 1)' \
             && document.querySelector('#refresh [data-key=\"report\"]') !== null \
             && !{update}.disabled"
        )
    };
    page.cdp.until(&format!("!{update}.disabled"));
    page.cdp.eval(&choose("Hardcore"));
    page.cdp.until(&format!(
        "document.getElementById('updated').textContent.includes('not looked up') && !{update}.disabled"
    ));
    page.cdp.click(update);
    page.cdp.until(&over("Hardcore"));
    page.cdp
        .until("document.getElementById('updated').textContent.startsWith('Every tab')");

    page.cdp.eval(&choose("Standard"));
    let tab = "document.querySelector('#body .row[data-place=\"dump\"] .control')";
    page.cdp
        .until(&format!("{tab} !== null && !{tab}.disabled"));
    page.cdp.click(tab);
    page.cdp.until(&over("Standard"));
    page.cdp.eval(&choose("Hardcore"));
    page.cdp.until(&over("Hardcore"));
}

/// C232: a click on a league answers the download it started, where the
/// page then stands, and no first run; a second click is refused, its
/// answer the first's refresh and no other, and no place to stand.
#[test]
fn a_second_click_on_a_league_answers_the_firsts_download_and_starts_none() {
    let scratch = harness::scratch("firstrefused");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    harness::acq(&base, &["leagues", "--stored"]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    answer(desk.post("first", "{}"));
    until(&desk, |said| said.get("again").is_none());
    let click = |league: &str| {
        let picked = json!({ "realm": "pc", "name": league });
        answer(desk.post("update", &picked.to_string()))
    };

    let started = click("Standard");
    assert!(started.get("refused").is_none(), "{started}");
    assert!(started.get("first").is_none(), "over: {started}");
    let stands = json!({ "realm": "pc", "name": "Standard" });
    assert_eq!(started["league"], stands);
    assert!(started["round"]["job_id"].is_u64(), "{started}");

    let ended = until(&desk, |said| said["round"]["open"] == false);
    let before = jobs(&base);
    let second = click("Hardcore");
    assert_eq!(second["refused"]["kind"], "refused", "{second}");
    assert_eq!(second["round"], ended["round"], "the same refresh");
    assert!(second.get("league").is_none(), "{second}");
    assert_eq!(jobs(&base), before, "nothing started");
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
    harness::acq(&base, &["leagues", "--stored"]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let signed_in = |user: &str| {
        let link = answer(desk.post("login", "{}"))["login"]["link"].clone();
        let link = link.as_str();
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
    // the pages a download leaves out, by the words of the button that
    // fetches them
    let button = Fetches::from(Fetch::Pages).label;
    let says = offered["first"]["says"].as_str().expect("what it says");
    assert!(says.contains(button), "{button}: {says}");
}

/// The world of an account that signed in before, its characters listed and
/// nothing fetched: one in Standard, one in `long`, a league named in one
/// long word.
fn listed(base: &std::path::Path, long: &str) {
    let mut world = seeded::Seeded::owner().alone(seeded::ALICE);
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

/// The leagues of a first run, one named in a word wider than the window,
/// are drawn whole in a narrow one, and the last button is reached in one
/// too short for them; a click on one sends its realm and its name.
#[test]
fn a_first_runs_leagues_are_reached_in_a_narrow_and_a_short_window() {
    let scratch = harness::scratch("firstnarrow");
    let base = scratch.0.clone();
    let long = "Unbroken".repeat(20);
    listed(&base, &long);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    let tall = |page: &mut Page, height: u32| {
        page.cdp.call(
            "Emulation.setDeviceMetricsOverride",
            json!({ "width": 400, "height": height, "deviceScaleFactor": 1, "mobile": false }),
        );
    };
    tall(&mut page, 600);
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

    // turned by a wheel, as a person scrolls: what hides its overflow
    // moves under a script and not under that
    tall(&mut page, 200);
    let last = "document.querySelector('#first > button:last-child').getBoundingClientRect()";
    assert_eq!(
        page.cdp.eval(&format!("{last}.top > innerHeight")),
        true,
        "the last button is below the window"
    );
    page.cdp.wheel("document.getElementById('first')", 5000.0);
    page.cdp
        .until(&format!("{last}.top >= 0 && {last}.bottom <= innerHeight"));
    tall(&mut page, 600);

    page.cdp.eval(
        "(() => { window.clicked = []; const sent = window.fetch; \
           window.fetch = (route, made) => { \
             if (made?.method === 'POST' && route === 'update') window.clicked.push(JSON.parse(made.body)); \
             return sent(route, made); }; return true; })()",
    );
    assert!(harness::no_daemon_appeared(&base), "a daemon appeared");

    // the click starts the download, on a daemon the test owns, which has
    // no session for her: refused, the leagues stand to pick from again
    let _daemon = harness::daemon(&base, &[]);
    page.cdp.click(&standard);
    page.cdp
        .until("document.querySelector('#refresh [data-key=\"refused\"]') !== null");
    assert_eq!(
        page.cdp.eval("window.clicked"),
        json!([{ "realm": "pc", "name": "Standard" }])
    );
    assert_eq!(
        page.cdp.eval(&format!(
            "!document.getElementById('first').hidden && !{standard}.disabled"
        )),
        true
    );
}
