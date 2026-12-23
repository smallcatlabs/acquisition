//! A new account's first run in the window, from Sign in to its items with
//! no terminal (a prototype): one login, one click on a league.

use serde_json::{Value, json};

use crate::harness::{self, Desktop, Page};

/// All that the page shows a person, as text.
const SHOWN: &str = "document.body.innerText";

/// The words of the program's own a player is not to meet on the way.
const NOT_SAID: [&str; 4] = ["sync policy", "store", "terminal", "acq "];

fn a_player_reads(page: &mut Page, stage: &str) {
    let shown = page.cdp.eval(SHOWN);
    let shown = shown.as_str().expect("text").to_lowercase();
    for word in NOT_SAID {
        assert!(!shown.contains(word), "{stage}: {word:?} in\n{shown}");
    }
}

fn answer(reply: harness::Reply) -> Value {
    assert_eq!(reply.status, 200, "{}", reply.body);
    serde_json::from_str(&reply.body).expect("JSON")
}

/// The bar's answer once its first run looks nothing up.
fn looked_up(desk: &Desktop) -> Value {
    let deadline = std::time::Instant::now() + harness::HANG;
    loop {
        let said = answer(desk.get("update"));
        if said["first"].get("again").is_none() {
            return said;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "still looking: {said}"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// An empty store, a click on Sign in and a click on a league: the
/// league's tabs are listed, each saying it is not updated yet, and then
/// every item of it is on screen, its map and unique tabs' pages too,
/// which only a later round finds. What was kept is all of that league,
/// as `acq policy keep` keeps it, written by this window.
#[test]
fn a_new_player_goes_from_sign_in_to_items_with_two_clicks_and_no_terminal() {
    let scratch = harness::scratch("first");
    let base = scratch.0.clone();
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let _daemon = harness::daemon(&base, &[]);
    let mut page = Page::blank(&harness::profile_of(&scratch));
    page.navigate(&desk.url);
    let signin = "document.getElementById('signin')";
    page.cdp.until(&format!("!{signin}.disabled"));
    page.cdp.until(&format!(
        "{SHOWN}.includes('To see your items, click Sign in')"
    ));
    a_player_reads(&mut page, "opened");

    // what the page draws at each change, kept: the tabs' unfilled heads
    // may stand for less than a poll of this test's
    page.cdp.eval(
        "(() => { window.seen = []; new MutationObserver(() => { \
           const heads = Array.from(document.querySelectorAll('.row.place'), (r) => r.textContent); \
           if (heads.length > 0) window.seen.push(heads); \
         }).observe(document.getElementById('body'), { childList: true }); return null; })()",
    );
    page.cdp.click(signin);
    let link = "document.querySelector('#login [data-key=\"link\"]')";
    page.cdp.until(&format!("{link} !== null"));
    let words = page.cdp.eval(&format!("{link}.textContent"));
    let link = words.as_str().expect("the link");
    a_player_reads(&mut page, "signing in");
    harness::approve(
        link.strip_prefix("To log in, open: ").expect("its words"),
        Some("alice"),
    );

    let league = |realm: &str, name: &str| {
        format!("document.querySelector('#first [data-realm=\"{realm}\"][data-league=\"{name}\"]')")
    };
    let standard = league("pc", "Standard");
    page.cdp
        .until(&format!("{standard} !== null && !{standard}.disabled"));
    let has = |of: &str| format!("{of}.querySelector('.has').textContent");
    assert_eq!(
        page.cdp.eval(&has(&standard)),
        json!("2 characters: StashHoarder, MuleQuadTab")
    );
    assert_eq!(
        page.cdp.eval(&format!(
            "{}.querySelector('.name').textContent",
            league("poe2", "Standard")
        )),
        json!("Standard (Path of Exile 2)")
    );
    // a league with nothing of the player's is folded away
    assert_eq!(
        page.cdp.eval(&format!(
            "{}.closest('details') !== null",
            league("pc", "Hardcore")
        )),
        json!(true)
    );
    a_player_reads(&mut page, "choosing");

    page.cdp.click(&standard);
    page.cdp.until("window.seen.length > 0");
    page.cdp.until(
        "document.getElementById('update').textContent === 'Update' \
         && document.querySelector('#refresh [data-key=\"report\"]') !== null",
    );
    a_player_reads(&mut page, "updated");
    let seen = page.cdp.eval("window.seen");
    let drawn = |head: &str| {
        let snapshots = seen.as_array().expect("the snapshots").iter();
        snapshots
            .flat_map(|heads| heads.as_array().expect("heads"))
            .any(|one| one == head)
    };
    // the last tab of the league, listed before it is fetched
    assert!(drawn("▸Maps (empty)not updated yet"), "{seen}");

    // every item, by the terminal's own count
    let plan = [
        "refresh", "--plan", "--realm", "pc", "--league", "Standard", "--json",
    ];
    let plan: Value = serde_json::from_str(&harness::acq(&base, &plan)).expect("JSON");
    assert_eq!(plan["plan"]["logical_requests"], 0, "nothing left: {plan}");
    let items = "document.getElementById('counted').textContent";
    page.cdp.until(&format!("parseInt({items}) > 0"));
    let address = page.cdp.eval("decodeURIComponent(location.hash.slice(1))");
    let document =
        desk.ask(&json!({ "address": address, "rows": { "at": { "row": 0 }, "count": 60 } }));
    let drawn = &document["body"]["drawn"];
    page.cdp
        .until(&format!("{items} === '{} items'", drawn["items"]));
    let heads: Vec<&Value> = drawn["list"]["drawn"]
        .as_array()
        .expect("rows")
        .iter()
        .filter_map(|row| row.get("head"))
        .collect();
    assert!(
        heads.iter().all(|head| head["never_fetched"] == false),
        "{heads:?}"
    );
    page.cdp
        .until("!document.body.innerText.includes('not updated yet')");
    page.cdp
        .click("document.querySelector('.row.place[data-kind=\"tab\"]')");
    page.cdp
        .until("document.querySelector('.row.item') !== null");

    let policy: Value = serde_json::from_str(&harness::acq(&base, &["policy", "--json"])).unwrap();
    assert_eq!(policy["policy"]["written_via"], "desktop", "{policy}");
    assert_eq!(
        policy["policy"]["value"]["realms"],
        json!({ "pc": { "leagues": { "Standard":
            { "tabs": "all", "characters": "all", "max_age_seconds": 86400 } } } })
    );
}

/// C168 and C233: a window opened over an account that signed in before
/// asks the daemon nothing until its look-up is clicked. A league offered
/// before a terminal wrote the policy is refused, in the window's words,
/// and writes nothing; the answer offers it again at the revision that
/// stands, and that click keeps the league beside what the terminal wrote
/// and answers the write's receipt.
#[test]
fn a_league_offered_before_a_terminals_write_is_refused_and_writes_nothing() {
    let scratch = harness::scratch("firststale");
    let base = scratch.0.clone();
    let _daemon = harness::daemon(&base, &[]);
    harness::login(&harness::acq_exe(), &base, Some("alice"), &[]);
    let desk = harness::start_with(harness::exe(), &base, &[]);
    let jobs = || -> usize {
        let jobs: Value =
            serde_json::from_str(&harness::acq(&base, &["jobs", "--json", "--all"])).expect("JSON");
        jobs["rows"].as_array().expect("the jobs").len()
    };
    let (before, opened) = (jobs(), answer(desk.get("update")));
    assert_eq!(opened["first"]["look_up"], "Look up my leagues", "{opened}");
    assert_eq!(opened["first"]["leagues"], json!([]), "{opened}");
    assert_eq!(jobs(), before, "nothing is looked up unasked");

    let looking = answer(desk.post("first", "{}"));
    assert_eq!(looking["again"], 1, "{looking}");
    let offered = looked_up(&desk);
    assert_eq!(offered["first"]["revision"], 0, "{offered}");
    assert!(offered["first"].get("look_up").is_none(), "{offered}");

    let theirs = r#"{"version":3,"realms":{"pc":{"leagues":{"Hardcore":{"tabs":"all","max_age_seconds":60}}}}}"#;
    harness::acq(&base, &["policy", "set", theirs]);
    let click = |revision: &Value| {
        let picked = json!({ "realm": "pc", "league": "Standard", "revision": revision });
        answer(desk.post("keep", &picked.to_string()))
    };
    let refused = click(&offered["first"]["revision"]);
    assert_eq!(refused["refused"]["kind"], "conflict", "{refused}");
    let words = refused["refused"]["words"].as_str().expect("words");
    assert!(words.contains("click the league again"), "{words}");
    assert!(refused.get("round").is_none(), "{refused}");
    let stands = || -> Value {
        serde_json::from_str(&harness::acq(&base, &["policy", "--json"])).expect("JSON")
    };
    assert_eq!(stands()["policy"]["revision"], 1);

    let kept = click(&refused["first"]["revision"]);
    assert!(kept.get("refused").is_none(), "{kept}");
    assert!(kept.get("first").is_none(), "over once a league is picked");
    assert_eq!(kept["league"], json!({ "realm": "pc", "name": "Standard" }));
    assert_eq!(kept["kept"]["written"]["revision"], 2, "{kept}");
    assert_eq!(kept["round"]["open"], true, "{kept}");
    let leagues = &stands()["policy"]["value"]["realms"]["pc"]["leagues"];
    assert_eq!(leagues["Hardcore"]["max_age_seconds"], 60, "{leagues}");
    assert_eq!(leagues["Standard"]["tabs"], "all", "{leagues}");
}
