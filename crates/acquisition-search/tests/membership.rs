//! Membership (`corpus.rs`, `answer.rs`; C108, C100): `live` by default,
//! `all` on request — the removed beside the live, each marked with when
//! it left, at the place it was last seen — or `removed`, those alone;
//! through the crate's boundary, a request in, an answer out, as JSON.
//! Every count is worked by hand on a store built through the store's own
//! ingest: a fetch that no longer has an item, and a listing that no
//! longer names a tab.

use crate::common;

use acquisition_search::Corpus;
use acquisition_search::answer::{Membership, Request};
use acquisition_store::{FactsWriter, Store};
use common::answer;
use common::routes::{members, set};
use common::*;
use serde_json::{Value, json};

fn ring(id: &str, rarity: &str, life: i64) -> Value {
    item(
        id,
        &format!("Ring {id}"),
        "Two-Stone Ring",
        rarity,
        json!({ "explicitMods": [format!("+{life} to maximum Life")] }),
    )
}

/// Two tabs, `Rings` holding `a` and `b` and `Gone` holding `c`; then a
/// fetch of `Rings` at 50 that has `a` alone, so `b` left at 50; then a
/// listing at 60 that names `Rings` alone, so `Gone` is retired and `c`
/// left with it at 60. One live item, two removed.
fn left() -> FactsWriter {
    leaving(store())
}

/// [`left`]'s responses, into `s`.
fn leaving(mut s: FactsWriter) -> FactsWriter {
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Gone")]),
        10,
    );
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", both, 20);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Gone",
        vec![ring("c", "Magic", 70)],
        30,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95)],
        50,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 60);
    s
}

fn all(s: &Store) -> Corpus {
    let intent = intent(s);
    held_to_fresh(
        Corpus::load_of(
            s,
            &intent,
            Some(&acquisition_search::Realm::parse("pc").unwrap()),
            Membership::All,
        )
        .unwrap(),
        s,
        &intent,
    )
}

fn asked(corpus: &Corpus, request: Value) -> Result<Value, Value> {
    let request: Request = serde_json::from_value(request).unwrap();
    answer(corpus, &request)
        .map(|a| as_json(&a))
        .map_err(|e| e.to_json())
}

fn under_all(corpus: &Corpus, text: &str) -> Value {
    asked(
        corpus,
        json!({ "scope": { "membership": "all" }, "query": { "text": text } }),
    )
    .unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// The request a refusal's one offer is.
fn offered(e: &Value) -> Request {
    serde_json::from_value(e["offers"][0]["request"].clone()).unwrap()
}

/// Live is what it was: the one item in the stash, no row marked, and
/// the scope saying so.
#[test]
fn live_is_the_default_and_holds_what_is_in_the_stash() {
    let s = left();
    let corpus = load(&s, Some("pc"));
    let a = as_json(&ask(&corpus, "").unwrap());
    assert_eq!(in_order(&a), ["a"]);
    assert_eq!(a["scope"]["membership"], "live");
    assert_eq!(a["scope"]["items"], 1);
    assert!(a["scope"].get("removed").is_none());
    assert!(a["rows"][0].get("removed_at").is_none());
    // the retired tab is no location of the scope
    assert_eq!(
        (&a["scope"]["fetched"], &a["scope"]["never_fetched"]),
        (&json!(1), &json!(0))
    );
}

/// All adds the removed, each row marked with when it left and sitting
/// where it was last seen — `c` in a tab a listing retired, by that
/// tab's name; the scope block counts the two apart, and coverage is
/// still the live locations'.
#[test]
fn all_adds_the_removed_each_marked_at_the_place_it_was_last_seen() {
    let s = left();
    let corpus = all(&s);
    let a = under_all(&corpus, "");
    assert_eq!(in_order(&a), ["a", "b", "c"]);
    assert_eq!(a["total"]["matched"], 3);
    let scope = &a["scope"];
    assert_eq!(scope["membership"], "all");
    assert_eq!((&scope["items"], &scope["removed"]), (&json!(1), &json!(2)));
    assert_eq!(
        (&scope["fetched"], &scope["never_fetched"]),
        (&json!(1), &json!(0))
    );
    let rows = a["rows"].as_array().unwrap();
    assert!(rows[0].get("removed_at").is_none());
    assert_eq!(rows[1]["removed_at"], 50);
    assert_eq!(rows[1]["place"]["name"], "Rings");
    assert_eq!(rows[2]["removed_at"], 60);
    assert_eq!(rows[2]["place"]["name"], "Gone");
    assert_eq!(rows[2]["place"]["league"], "Standard");

    // a removed item is found by its place, and by what its body says
    assert_eq!(in_order(&under_all(&corpus, "tab:Gone")), ["c"]);
    assert_eq!(in_order(&under_all(&corpus, "tab:Rings")), ["a", "b"]);
    assert_eq!(in_order(&under_all(&corpus, "rarity=rare")), ["a", "b"]);
    assert_eq!(
        in_order(&under_all(&corpus, r##""+# to maximum Life">=75"##)),
        ["a", "b"]
    );
    assert_eq!(in_order(&under_all(&corpus, "id:t2")), ["c"]);
    assert_eq!(in_order(&under_all(&corpus, "id:b")), ["b"]);
    // every term counts over the three
    let a = under_all(&corpus, "rarity=rare");
    assert_eq!(
        (
            &a["terms"][0]["matched"]["count"],
            &a["terms"][0]["failed"]["count"]
        ),
        (&json!(2), &json!(1))
    );
}

/// A removed item's price is lacked, never undecided: an item not in the
/// stash has no listing state.
#[test]
fn a_removed_items_price_is_lacked() {
    let s = left();
    let corpus = all(&s);
    let live = as_json(&ask(&load(&s, Some("pc")), "-has:priced").unwrap());
    assert_eq!(
        (
            &live["total"]["matched"],
            &live["total"]["undecided"]["count"]
        ),
        (&json!(1), &json!(0))
    );
    let a = under_all(&corpus, "-has:priced");
    assert_eq!(in_order(&a), ["a", "b", "c"]);
    assert_eq!(a["total"]["undecided"]["count"], 0);
    assert_eq!(under_all(&corpus, "has:priced")["total"]["matched"], 0);
    assert_eq!(
        under_all(&corpus, "undecided(has:priced)")["total"]["matched"],
        0
    );
    let shown = serde_json::to_value(show(&s, "b", false).unwrap()).unwrap();
    assert_eq!(shown["price"]["status"], "none");
    assert_eq!(shown["price"]["kind"], "removed");
}

/// Every route of an answer under `all` is a request under `all`, and
/// the command it prints says so; a corpus holds one membership, and a
/// request naming the other is refused as another realm is.
#[test]
fn a_route_under_all_is_under_all_and_a_corpus_holds_one_membership() {
    let s = left();
    let corpus = all(&s);
    let a = under_all(&corpus, "rarity=rare");
    let route = &a["terms"][0]["failed"];
    assert_eq!(route["request"]["scope"]["membership"], "all");
    assert_eq!(members(&corpus, route), set(&["c"]));
    // a continuation too
    let cut = asked(
        &corpus,
        json!({ "scope": { "membership": "all" }, "view": { "rows": { "limit": 1 } } }),
    )
    .unwrap();
    let next = cut["view"]["rows"]["next"]["request"].clone();
    assert_eq!(next["scope"]["membership"], "all");
    assert_eq!(in_order(&asked(&corpus, next).unwrap()), ["b"]);

    let e = asked(&corpus, json!({ "query": { "text": "" } })).unwrap_err();
    assert_eq!(e["kind"], "membership_mismatch", "{e}");
    let e = asked(
        &load(&s, Some("pc")),
        json!({ "scope": { "membership": "all" } }),
    )
    .unwrap_err();
    assert_eq!(e["kind"], "membership_mismatch", "{e}");
    // a live answer's route is under live, the default a terminal
    // leaves unsaid (`printed.rs`)
    let live = as_json(&ask(&load(&s, Some("pc")), "rarity=rare").unwrap());
    assert_eq!(
        live["terms"][0]["matched"]["request"]["scope"]["membership"], "live",
        "{live}"
    );
}

/// AQ4 across a refresh that removed the item: an id an earlier answer
/// printed and the stash no longer holds matches nothing live, and the
/// term says the id left, when, and the route under `all` — whatever
/// the total — so that it never reads as an item that did not exist. A
/// retired tab's id is said the same way.
#[test]
fn aq4_an_id_that_left_says_so_with_when_and_the_route_under_all() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Gone")]),
        10,
    );
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", both, 20);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Gone",
        vec![ring("c", "Magic", 70)],
        30,
    );
    // every id printed is accepted back while the item is there
    let before = load(&s, Some("pc"));
    let printed = in_order(&as_json(&ask(&before, "").unwrap()));
    assert_eq!(printed, ["a", "b", "c"]);
    for id in &printed {
        let a = as_json(&ask(&before, &format!("id:{id}")).unwrap());
        assert_eq!(in_order(&a), [id.as_str()]);
        assert!(a["terms"][0].get("removed").is_none());
    }
    // the refresh
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95)],
        50,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 60);
    let live = load(&s, Some("pc"));
    let everything = all(&s);

    for (id, at, found) in [("b", 50, "b"), ("c", 60, "c"), ("t2", 60, "c")] {
        let a = as_json(&ask(&live, &format!("id:{id}")).unwrap());
        assert_eq!(a["total"]["matched"], 0, "{id}");
        let removed = &a["terms"][0]["removed"];
        assert_eq!(removed["removed_at"], at, "{id}: {}", a["terms"][0]);
        assert_eq!(removed["request"]["scope"]["membership"], "all");
        assert_eq!(removed["request"]["query"]["text"], format!("id:{id}"));
        let request: Request = serde_json::from_value(removed["request"].clone()).unwrap();
        assert_eq!(
            in_order(&as_json(&answer(&everything, &request).unwrap())),
            [found]
        );
        // the zero block no longer says the id is a part of one
        let nothing = &a["zero"]["resolved_to_nothing"][0];
        assert_eq!(nothing["of"], "id");
        assert!(nothing.get("note").is_none(), "{nothing}");
    }
    // whatever the total: beside an id that is there
    let a = as_json(&ask(&live, "id:a or id:b").unwrap());
    assert_eq!(in_order(&a), ["a"]);
    let by_term: Vec<bool> = a["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t.get("removed").is_some())
        .collect();
    assert_eq!(by_term, [false, true]);
    // an id the store never held is still a part of one, and no more
    let a = as_json(&ask(&live, "id:zzz").unwrap());
    assert!(a["terms"][0].get("removed").is_none());
    assert!(a["zero"]["resolved_to_nothing"][0]["note"].is_string());
    // under all the id is there, and nothing is said of its leaving
    let a = under_all(&everything, "id:b");
    assert!(a["terms"][0].get("removed").is_none());

    // `show` shows a removed item, marked, at the place it left
    for (id, at, place) in [("b", 50, "Rings"), ("c", 60, "Gone")] {
        let shown = serde_json::to_value(show(&s, id, false).unwrap()).unwrap();
        assert_eq!(shown["item"]["facts"]["removed_at"], at);
        assert_eq!(shown["place"]["name"], place);
    }
    let shown = serde_json::to_value(show(&s, "a", false).unwrap()).unwrap();
    assert!(shown["item"]["facts"]["removed_at"].is_null());
}

/// What came back is live again: a fetch that has the item once more
/// takes its mark away, and a listing that names the tab again brings
/// the tab back with nothing in it until it is fetched.
#[test]
fn what_comes_back_is_live_again() {
    let mut s = left();
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", both, 70);
    assert_eq!(
        in_order(&as_json(&ask(&load(&s, Some("pc")), "").unwrap())),
        ["a", "b"]
    );
    let a = under_all(&all(&s), "");
    assert_eq!(in_order(&a), ["a", "b", "c"]);
    assert!(a["rows"][1].get("removed_at").is_none());
    assert_eq!(
        (&a["scope"]["items"], &a["scope"]["removed"]),
        (&json!(2), &json!(1))
    );
    let live = as_json(&ask(&load(&s, Some("pc")), "id:b").unwrap());
    assert!(live["terms"][0].get("removed").is_none());
}

/// `show` reads the row of the item it names and no other's (C108):
/// beside a stored row no read of the corpus gets past, which stands
/// before every other in its order, the live item, the removed one, the item at no place and the id of nothing are each
/// answered.
#[test]
fn show_reads_no_other_items_row() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = leaving(store_in(&dir));
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95), ring("0-damaged", "Rare", 80)],
        70,
    );
    let whole = serde_json::to_value(show(&s, "a", true).unwrap().aged(100)).unwrap();
    let raw = rusqlite::Connection::open(s.path()).unwrap();
    raw.execute("UPDATE items SET json = x'00' WHERE id = '0-damaged'", [])
        .unwrap();
    raw.execute("DELETE FROM tabs WHERE id = 't2'", []).unwrap();
    assert!(Corpus::load(&s, &intent(&s), None).is_err());

    let shown = show(&s, "a", true).unwrap().aged(100);
    assert_eq!(serde_json::to_value(shown).unwrap(), whole);
    let removed = serde_json::to_value(show(&s, "b", false).unwrap()).unwrap();
    assert_eq!(removed["item"]["facts"]["removed_at"], 50);
    let refused = |id: &str| {
        let e = show(&s, id, false).unwrap_err().to_json();
        (e["kind"].clone(), e["error"].clone())
    };
    assert_eq!(
        refused("c"),
        (
            json!("item_not_live"),
            json!(
                "item `c` is in the store and at no tab or character the store holds: the search reads an item at its place"
            )
        )
    );
    assert_eq!(
        refused("nothing"),
        (
            json!("item_not_found"),
            json!(
                "no item `nothing` in this store: an id is given whole, as an answer printed it (2 live items, every realm)"
            )
        )
    );
    assert!(show(&s, "0-damaged", false).is_err());
}

/// A tab a listing retired that held no item: the id left, and the term
/// says a tab did — under `live` with the route, which finds nothing,
/// and under `all`, where there is nothing more to find, with none; the
/// two answers never disagree on whether the id was ever there. `show`
/// of a retired tab's id says it is one and prints the search under
/// `all`, made by the one maker of a command.
#[test]
fn a_retired_tab_that_held_nothing_is_said_to_have_left_either_way() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Gone"), tab("t4", "Empty")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95)],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Gone",
        vec![ring("c", "Magic", 70)],
        30,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 60);

    let live = as_json(&ask(&load(&s, Some("pc")), "id:t4").unwrap());
    let removed = &live["terms"][0]["removed"];
    assert_eq!(
        (&removed["what"], &removed["removed_at"]),
        (&json!("tab"), &json!(60))
    );
    let request: Request = serde_json::from_value(removed["request"].clone()).unwrap();
    let everything = all(&s);
    let followed = as_json(&answer(&everything, &request).unwrap());
    assert_eq!(followed["total"]["matched"], 0);
    let said = &followed["terms"][0]["removed"];
    assert_eq!(
        (&said["what"], &said["removed_at"]),
        (&json!("tab"), &json!(60))
    );
    assert!(said.get("request").is_none(), "{said}");
    assert!(
        followed["zero"]["resolved_to_nothing"][0]
            .get("note")
            .is_none(),
        "{}",
        followed["zero"]
    );
    // what an item's id and a tab's that held one say they were
    let a = as_json(&ask(&load(&s, Some("pc")), "id:c or id:t2").unwrap());
    let what: Vec<&str> = a["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["removed"]["what"].as_str().unwrap())
        .collect();
    assert_eq!(what, ["item", "tab"]);

    for (id, name) in [("t2", "Gone"), ("t4", "Empty")] {
        let e = show(&s, id, false).unwrap_err().to_json();
        assert_eq!(e["kind"], "not_an_item");
        assert!(e["error"].as_str().unwrap().contains(name), "{e}");
        // said in the request's words, the membership among them, and
        // made of them (a terminal's spelling is the CLI's, `printed.rs`)
        assert_eq!(
            e["offers"][0]["says"],
            format!("the search, under membership all, of what was in the tab `{name}`")
        );
        assert_eq!(
            serde_json::to_value(offered(&e)).unwrap(),
            json!({ "query": { "text": format!("id:{id}") },
                    "scope": { "account": "u-1", "realm": "pc", "membership": "all" },
                    "view": { "rows": {} } })
        );
    }
    // a live tab's is the live search, as it was
    let e = show(&s, "t1", false).unwrap_err().to_json();
    assert_eq!(
        e["offers"][0]["says"],
        "the search of what is in the tab `Rings`"
    );
    assert_eq!(
        serde_json::to_value(offered(&e)).unwrap(),
        json!({ "query": { "text": "id:t1" },
                "scope": { "account": "u-1", "realm": "pc", "membership": "live" },
                "view": { "rows": {} } })
    );
}

/// An id is said to have left only where nothing live of the scope has
/// it: a tab id two leagues share, retired in one and live in the other,
/// left nothing. And under `all` the scope names every league its items
/// sit in, one whose every tab is retired among them.
#[test]
fn an_id_live_elsewhere_in_the_scope_has_not_left_and_all_names_every_league() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Old",
        json!([tab("o1", "First"), tab("x1", "Shared")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Old",
        "o1",
        "First",
        vec![ring("old1", "Rare", 60)],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Old",
        "x1",
        "Shared",
        vec![ring("old2", "Rare", 61)],
        21,
    );
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("x1", "Shared"), tab("t1", "Rings")]),
        22,
    );
    fetch_tab(&mut s, "pc", "Standard", "x1", "Shared", vec![], 23);
    list_tabs(&mut s, "pc", "Old", json!([]), 30);

    let live = load(&s, Some("pc"));
    let a = as_json(&ask(&live, "id:x1").unwrap());
    assert_eq!(a["total"]["matched"], 0);
    assert!(a["terms"][0].get("removed").is_none(), "{}", a["terms"][0]);
    assert_eq!(a["scope"]["leagues"], json!(["Standard"]));
    // the tab that is gone everywhere did leave
    let a = as_json(&ask(&live, "id:o1").unwrap());
    assert_eq!(a["terms"][0]["removed"]["what"], "tab");

    let everything = all(&s);
    let a = under_all(&everything, "");
    assert_eq!(in_order(&a), ["old1", "old2"]);
    assert_eq!(a["scope"]["leagues"], json!(["Old", "Standard"]));
    assert_eq!(
        in_order(&under_all(&everything, "league=Old")),
        ["old1", "old2"]
    );
    assert_eq!(a["rows"][1]["place"]["league"], "Old");
}

/// A removed character item is in the league it was last seen in, as a
/// removed stash item is in its tab's: `gone` left a character in
/// Settlers, the character was then listed and fetched in Standard, and
/// under `all` the one character has an item in each — its gear in the
/// league it is in today, what left it in the league it left in. The
/// scope names both leagues. Live, the character's items are in its
/// league today, as they were (S131).
#[test]
fn a_removed_character_item_is_in_the_league_it_was_last_seen_in() {
    let mut s = store();
    let in_league = |league: &str, equipment: Vec<Value>| json!({ "id": "c1", "name": "Mover", "league": league, "equipment": equipment });
    let listed = |league: &str| json!([{ "id": "c1", "name": "Mover", "league": league }]);
    list_characters(&mut s, "pc", listed("Settlers"), 10);
    let both = vec![ring("kept", "Rare", 90), ring("gone", "Rare", 80)];
    fetch_character(&mut s, "pc", in_league("Settlers", both), 20);
    fetch_character(
        &mut s,
        "pc",
        in_league("Settlers", vec![ring("kept", "Rare", 90)]),
        30,
    );
    // the league ends: the character is in Standard, and is fetched there
    list_characters(&mut s, "pc", listed("Standard"), 40);
    fetch_character(
        &mut s,
        "pc",
        in_league("Standard", vec![ring("kept", "Rare", 90)]),
        50,
    );

    let live = as_json(&ask(&load(&s, Some("pc")), "").unwrap());
    assert_eq!(in_order(&live), ["kept"]);
    assert_eq!(live["rows"][0]["place"]["league"], "Standard");
    assert_eq!(live["scope"]["leagues"], json!(["Standard"]));

    let everything = all(&s);
    let a = under_all(&everything, "");
    let leagued: Vec<(String, Value, Value)> = a["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["place"]["league"].clone(),
                r["place"]["name"].clone(),
            )
        })
        .collect();
    assert_eq!(
        leagued,
        [
            ("gone".to_string(), json!("Settlers"), json!("Mover")),
            ("kept".to_string(), json!("Standard"), json!("Mover")),
        ]
    );
    assert_eq!(a["rows"][0]["removed_at"], 30);
    assert_eq!(
        in_order(&under_all(&everything, "league=Settlers")),
        ["gone"]
    );
    assert_eq!(
        in_order(&under_all(&everything, "league=Standard")),
        ["kept"]
    );
    assert_eq!(a["scope"]["leagues"], json!(["Settlers", "Standard"]));
    // and `show` says the same of it
    let shown = serde_json::to_value(show(&s, "gone", false).unwrap()).unwrap();
    assert_eq!(shown["place"]["league"], "Settlers");
}

/// By place, a removed character item stands in the league it left, not
/// in its character's: `c` left `z` in Hardcore and wears `a` in
/// Standard today, so under `all` the first by place is `z` and the last
/// is `a`, though one character holds both.
#[test]
fn by_place_a_removed_character_item_stands_in_the_league_it_left() {
    let mut s = store();
    let in_league = |league: &str, equipment: Vec<Value>| json!({ "id": "c", "name": "c", "league": league, "equipment": equipment });
    let listed = |league: &str| json!([{ "id": "c", "name": "c", "league": league }]);
    list_characters(&mut s, "pc", listed("Hardcore"), 10);
    let both = vec![ring("a", "Rare", 90), ring("z", "Rare", 80)];
    fetch_character(&mut s, "pc", in_league("Hardcore", both), 20);
    fetch_character(
        &mut s,
        "pc",
        in_league("Hardcore", vec![ring("a", "Rare", 90)]),
        30,
    );
    list_characters(&mut s, "pc", listed("Standard"), 40);
    fetch_character(
        &mut s,
        "pc",
        in_league("Standard", vec![ring("a", "Rare", 90)]),
        50,
    );
    let everything = all(&s);
    for (desc, first) in [(false, "z"), (true, "a")] {
        let a = asked(
            &everything,
            json!({ "scope": { "membership": "all" },
                    "view": { "rows": { "sort": "place", "desc": desc, "limit": 1 } } }),
        )
        .unwrap();
        assert_eq!(in_order(&a), [first], "desc {desc}");
    }
}

// ---- `removed` alone (`search/LEDGER.md`, "Holes ruled", 11c) ---------------------------------

/// The corpus a request under `removed` is asked of, as an adapter
/// loads it.
fn removed_alone(s: &Store) -> Corpus {
    let request: Request =
        serde_json::from_value(json!({ "scope": { "realm": "pc", "membership": "removed" } }))
            .unwrap();
    let intent = intent(s);
    held_to_fresh(request.corpus(s, &intent).unwrap(), s, &intent)
}

fn under_removed(corpus: &Corpus, text: &str) -> Value {
    asked(
        corpus,
        json!({ "scope": { "membership": "removed" }, "query": { "text": text } }),
    )
    .unwrap_or_else(|e| panic!("{text}: {e}"))
}

/// What has left, asked in one request: the removed and nothing live,
/// each row marked with when it left at the place it was last seen. The
/// scope counts the live and the removed as `all` counts them, and the
/// membership says which were searched; every term counts over the
/// removed alone.
#[test]
fn removed_is_what_has_left_and_nothing_live() {
    let s = left();
    let corpus = removed_alone(&s);
    let a = under_removed(&corpus, "");
    assert_eq!(in_order(&a), ["b", "c"]);
    assert_eq!(a["total"]["matched"], 2);
    let scope = &a["scope"];
    assert_eq!(scope["membership"], "removed");
    assert_eq!((&scope["items"], &scope["removed"]), (&json!(1), &json!(2)));
    assert_eq!(
        (&scope["fetched"], &scope["never_fetched"]),
        (&json!(1), &json!(0))
    );
    let rows = a["rows"].as_array().unwrap();
    assert_eq!(
        (&rows[0]["removed_at"], &rows[0]["place"]["name"]),
        (&json!(50), &json!("Rings"))
    );
    assert_eq!(
        (&rows[1]["removed_at"], &rows[1]["place"]["name"]),
        (&json!(60), &json!("Gone"))
    );

    assert_eq!(in_order(&under_removed(&corpus, "tab:Rings")), ["b"]);
    assert_eq!(in_order(&under_removed(&corpus, "id:t2")), ["c"]);
    assert_eq!(in_order(&under_removed(&corpus, "id:b")), ["b"]);
    assert_eq!(
        in_order(&under_removed(&corpus, r##""+# to maximum Life">=75"##)),
        ["b"]
    );
    // `a` is in the stash: failed by no term, counted by none
    let a = under_removed(&corpus, "rarity=rare");
    assert_eq!(in_order(&a), ["b"]);
    assert_eq!(
        (
            &a["terms"][0]["matched"]["count"],
            &a["terms"][0]["failed"]["count"]
        ),
        (&json!(1), &json!(1))
    );
    // a removed item's price is lacked here as under `all`
    let a = under_removed(&corpus, "-has:priced");
    assert_eq!(in_order(&a), ["b", "c"]);
    assert_eq!(a["total"]["undecided"]["count"], 0);
}

/// The removed alone are the rows `all` marks, on every store this file
/// builds: one answer never names an item as having left that the other
/// does not.
#[test]
fn removed_is_the_rows_all_marks() {
    let mut back = left();
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut back, "pc", "Standard", "t1", "Rings", both, 70);
    for (s, expected) in [(left(), vec!["b", "c"]), (back, vec!["c"])] {
        let everything = under_all(&all(&s), "");
        let marked: Vec<String> = everything["rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r.get("removed_at").is_some())
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect();
        let alone = under_removed(&removed_alone(&s), "");
        assert_eq!(in_order(&alone), marked);
        assert_eq!(marked, expected);
        assert_eq!(alone["scope"]["removed"], everything["scope"]["removed"]);
        assert_eq!(alone["scope"]["items"], everything["scope"]["items"]);
        assert_eq!(alone["scope"]["leagues"], everything["scope"]["leagues"]);
    }
}

/// Every route of an answer under `removed` is a request under
/// `removed`, a continuation and a table's bucket among them, and the
/// command says so; a corpus holds one membership, and a request naming
/// another is refused, both named.
#[test]
fn a_route_under_removed_is_under_removed() {
    let s = left();
    let corpus = removed_alone(&s);
    let a = under_removed(&corpus, "rarity=rare");
    let route = &a["terms"][0]["failed"];
    assert_eq!(route["request"]["scope"]["membership"], "removed");
    assert_eq!(members(&corpus, route), set(&["c"]));
    let cut = asked(
        &corpus,
        json!({ "scope": { "membership": "removed" }, "view": { "rows": { "limit": 1 } } }),
    )
    .unwrap();
    assert_eq!(in_order(&cut), ["b"]);
    let next = cut["view"]["rows"]["next"]["request"].clone();
    assert_eq!(next["scope"]["membership"], "removed");
    assert_eq!(in_order(&asked(&corpus, next).unwrap()), ["c"]);
    // counted by tab: one in each, the retired tab by its name
    let counted = asked(
        &corpus,
        json!({ "scope": { "membership": "removed" }, "view": { "counts": { "keys": ["tab"] } } }),
    )
    .unwrap();
    // a bucket's request sent back is its members
    let tables = counted["view"]["counts"]["tables"].as_array().unwrap();
    let buckets = tables[0]["buckets"].as_array().unwrap();
    assert_eq!(buckets.len(), 2, "{buckets:?}");
    for bucket in buckets {
        assert_eq!(bucket["count"], 1, "{bucket}");
        let back = asked(&corpus, bucket["request"].clone()).unwrap();
        assert_eq!(back["total"]["matched"], 1, "{bucket}");
        assert!(back["rows"][0].get("removed_at").is_some(), "{back}");
    }
    let text = counted.to_string();
    assert!(!text.contains(r#""membership":"all""#), "{text}");
    assert!(!text.contains(r#""membership":"live""#), "{text}");
    assert!(
        text.matches(r#""membership":"removed""#).count() >= 3,
        "{text}"
    );

    for (held, named) in [
        (&corpus, "all"),
        (&corpus, "live"),
        (&all(&s), "removed"),
        (&load(&s, Some("pc")), "removed"),
    ] {
        let e = asked(held, json!({ "scope": { "membership": named } })).unwrap_err();
        assert_eq!(e["kind"], "membership_mismatch", "{e}");
        assert!(
            e["error"]
                .as_str()
                .unwrap()
                .contains(&format!("names membership `{named}`")),
            "{e}"
        );
    }
    let e = asked(&corpus, json!({ "scope": { "membership": "all" } })).unwrap_err();
    assert!(
        e["error"].as_str().unwrap().contains("holds the removed"),
        "{e}"
    );
}

/// A store nothing has left answers zero under `removed`, its scope
/// saying so; and what came back is no longer among the removed.
#[test]
fn nothing_removed_is_zero_and_what_came_back_is_not_among_them() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95)],
        20,
    );
    let a = under_removed(&removed_alone(&s), "");
    assert_eq!(a["total"]["matched"], 0);
    assert_eq!(
        (&a["scope"]["items"], &a["scope"]["removed"]),
        (&json!(1), &json!(0))
    );
    assert!(a["rows"].as_array().unwrap().is_empty());

    let mut s = left();
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", both, 70);
    let a = under_removed(&removed_alone(&s), "");
    assert_eq!(in_order(&a), ["c"]);
    assert_eq!(
        (&a["scope"]["items"], &a["scope"]["removed"]),
        (&json!(2), &json!(1))
    );
}

/// An id under `removed`: a live item's matches nothing and is not said
/// to have left; a retired tab's that held nothing is said to have, with
/// no route, as under `all`.
#[test]
fn an_id_under_removed_is_said_to_have_left_only_where_it_did() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Gone"), tab("t4", "Empty")]),
        10,
    );
    let both = vec![ring("a", "Rare", 95), ring("b", "Rare", 80)];
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", both, 20);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", 95)],
        50,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 60);
    let corpus = removed_alone(&s);
    let a = under_removed(&corpus, "id:a");
    assert_eq!(a["total"]["matched"], 0);
    assert!(a["terms"][0].get("removed").is_none(), "{}", a["terms"][0]);
    let a = under_removed(&corpus, "id:t4");
    let said = &a["terms"][0]["removed"];
    assert_eq!(
        (&said["what"], &said["removed_at"]),
        (&json!("tab"), &json!(60))
    );
    assert!(said.get("request").is_none(), "{said}");
    // under live, an id that left still prints the route under `all`
    let a = as_json(&ask(&load(&s, Some("pc")), "id:b").unwrap());
    assert_eq!(
        a["terms"][0]["removed"]["request"]["scope"]["membership"],
        "all"
    );
}

/// A removed character item under `removed` is in the league it left
/// in, as under `all`.
#[test]
fn a_removed_character_item_alone_is_in_the_league_it_left_in() {
    let mut s = store();
    let in_league = |league: &str, equipment: Vec<Value>| json!({ "id": "c1", "name": "Mover", "league": league, "equipment": equipment });
    let listed = |league: &str| json!([{ "id": "c1", "name": "Mover", "league": league }]);
    list_characters(&mut s, "pc", listed("Settlers"), 10);
    let both = vec![ring("kept", "Rare", 90), ring("gone", "Rare", 80)];
    fetch_character(&mut s, "pc", in_league("Settlers", both), 20);
    fetch_character(
        &mut s,
        "pc",
        in_league("Settlers", vec![ring("kept", "Rare", 90)]),
        30,
    );
    list_characters(&mut s, "pc", listed("Standard"), 40);
    fetch_character(
        &mut s,
        "pc",
        in_league("Standard", vec![ring("kept", "Rare", 90)]),
        50,
    );
    let corpus = removed_alone(&s);
    let a = under_removed(&corpus, "");
    assert_eq!(in_order(&a), ["gone"]);
    assert_eq!(a["rows"][0]["place"]["league"], "Settlers");
    assert_eq!(a["rows"][0]["removed_at"], 30);
    assert_eq!(
        in_order(&under_removed(&corpus, "league=Settlers")),
        ["gone"]
    );
    assert!(in_order(&under_removed(&corpus, "league=Standard")).is_empty());
}

/// `is:removed` is no flag, and its refusal says where the removed are:
/// a membership of the scope, never a term.
#[test]
fn is_removed_is_refused_toward_the_membership() {
    let s = left();
    let e = ask(&load(&s, Some("pc")), "is:removed")
        .unwrap_err()
        .to_json();
    assert_eq!(e["kind"], "unknown_name", "{e}");
    let said = e["error"].as_str().unwrap();
    assert!(said.contains("membership `removed`"), "{e}");
    assert!(said.contains("never a term"), "{e}");
}

/// Over two realms: the live items the scope counts and does not search
/// are its realm's alone, and `all` realms under `removed` is the
/// removed of each.
#[test]
fn removed_over_two_realms_counts_each_realms_own() {
    let mut s = left();
    list_tabs(&mut s, "xbox", "Standard", json!([tab("x1", "Box")]), 70);
    let two = vec![ring("xa", "Rare", 50), ring("xb", "Rare", 51)];
    fetch_tab(&mut s, "xbox", "Standard", "x1", "Box", two, 80);
    fetch_tab(
        &mut s,
        "xbox",
        "Standard",
        "x1",
        "Box",
        vec![ring("xa", "Rare", 50)],
        90,
    );
    let of = |realm: &str| {
        let request: Request =
            serde_json::from_value(json!({ "scope": { "realm": realm, "membership": "removed" } }))
                .unwrap();
        let intent = intent(&s);
        let corpus = held_to_fresh(request.corpus(&s, &intent).unwrap(), &s, &intent);
        as_json(&answer(&corpus, &request).unwrap())
    };
    for (realm, rows, items, removed) in [
        ("pc", vec!["b", "c"], 1, 2),
        ("xbox", vec!["xb"], 1, 1),
        ("all", vec!["b", "c", "xb"], 2, 3),
    ] {
        let a = of(realm);
        let mut got = in_order(&a);
        got.sort();
        assert_eq!(got, rows, "{realm}");
        assert_eq!(
            (&a["scope"]["items"], &a["scope"]["removed"]),
            (&json!(items), &json!(removed)),
            "{realm}"
        );
    }
}

/// 0a: a store's age is its removed items, and what has left is told
/// apart from what is live by one lookup a gone id, never a scan of the
/// live locations for each. Over many removed items and many tabs, the
/// answer is what the few-removed stores above say: a removed item's id
/// left as an item, a retired tab's as a tab, a tab id live in another
/// league of the scope never, and the live items alone are counted.
#[test]
fn many_removed_items_are_each_told_apart_from_the_live_ones() {
    let mut s = store();
    let tabs: Vec<Value> = (0..40)
        .map(|t| tab(&format!("t{t}"), &format!("Tab {t}")))
        .collect();
    list_tabs(&mut s, "pc", "Standard", Value::Array(tabs), 10);
    list_tabs(
        &mut s,
        "pc",
        "Old",
        json!([tab("t0", "Shared"), tab("o1", "Old")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Old",
        "o1",
        "Old",
        vec![ring("old", "Rare", 60)],
        11,
    );
    for t in 0..40 {
        let rings = (0..50)
            .map(|i| ring(&format!("r{t}x{i}"), "Rare", 60 + i))
            .collect();
        fetch_tab(
            &mut s,
            "pc",
            "Standard",
            &format!("t{t}"),
            &format!("Tab {t}"),
            rings,
            20,
        );
        // all but the first ring of each tab leave
        let kept = vec![ring(&format!("r{t}x0"), "Rare", 60)];
        fetch_tab(
            &mut s,
            "pc",
            "Standard",
            &format!("t{t}"),
            &format!("Tab {t}"),
            kept,
            30,
        );
    }
    // the Old league's tabs are retired, `t0` among them, live in Standard
    list_tabs(&mut s, "pc", "Old", json!([]), 40);

    let live = load(&s, Some("pc"));
    let a = as_json(&ask(&live, "").unwrap());
    assert_eq!(a["total"]["matched"], 40, "{}", a["total"]);
    let a = as_json(&ask(&live, "id:r7x3 or id:o1 or id:t0 or id:old").unwrap());
    let what: Vec<Value> = a["terms"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["removed"]["what"].clone())
        .collect();
    assert_eq!(
        what,
        [json!("item"), json!("tab"), Value::Null, json!("item")],
        "{}",
        a["terms"]
    );
}

/// C53 (an age the text prints stands in words beside its epoch, made at
/// the answer's own time): every time the CLI's search text says as an
/// age — a row's place fetched, a row's removal, the scope's oldest and
/// newest fetch and when its lists were seen, a removed id's leaving —
/// stands in the answer beside its epoch under the epoch's name and
/// `_age`, and `show` says its place and removal the same way. The
/// answer's time is given (`Answer::aged`, `Shown::aged`), never the
/// clock: at 140, `left`'s fetch and `b`'s removal at 50 are 90 seconds
/// old, and the listing at 60 that retired `Gone` 80.
#[test]
fn c53_an_answer_says_each_age_its_text_prints_beside_the_epoch() {
    const NOW: i64 = 140;
    let s = left();
    let a = as_json(
        &answer(
            &all(&s),
            &serde_json::from_value(json!({ "scope": { "membership": "all" } })).unwrap(),
        )
        .unwrap()
        .aged(NOW),
    );
    let rows = a["rows"].as_array().unwrap();
    assert_eq!(in_order(&a), ["a", "b", "c"]);
    assert_eq!(
        (
            &rows[0]["place"]["fetched_at"],
            &rows[0]["place"]["fetched_at_age"]
        ),
        (&json!(50), &json!("1m ago"))
    );
    assert!(
        rows[0].get("removed_at_age").is_none(),
        "a live row: {}",
        rows[0]
    );
    assert_eq!(
        (&rows[1]["removed_at"], &rows[1]["removed_at_age"]),
        (&json!(50), &json!("1m ago"))
    );
    assert_eq!(
        (&rows[2]["removed_at"], &rows[2]["removed_at_age"]),
        (&json!(60), &json!("80s ago"))
    );
    let scope = &a["scope"];
    assert_eq!(
        (&scope["oldest_fetch"], &scope["oldest_fetch_age"]),
        (&json!(50), &json!("1m ago"))
    );
    assert_eq!(
        (&scope["newest_fetch"], &scope["newest_fetch_age"]),
        (&json!(50), &json!("1m ago"))
    );
    assert_eq!(
        (&scope["list_seen"], &scope["list_seen_age"]),
        (&json!(60), &json!("80s ago"))
    );
    // a removed id's leaving, on the live corpus's term
    let live = as_json(&ask(&load(&s, Some("pc")), "id:b").unwrap().aged(NOW));
    let removed = &live["terms"][0]["removed"];
    assert_eq!(
        (&removed["removed_at"], &removed["removed_at_age"]),
        (&json!(50), &json!("1m ago"))
    );
    // said again at another time, the words are that time's
    let later = as_json(
        &ask(&load(&s, Some("pc")), "id:b")
            .unwrap()
            .aged(NOW + 86_400),
    );
    assert_eq!(later["terms"][0]["removed"]["removed_at_age"], "24h ago");
    // `show`: the place and the removal, the same words
    let shown = serde_json::to_value(show(&s, "b", false).unwrap().aged(NOW)).unwrap();
    assert_eq!(shown["place"]["fetched_at_age"], "1m ago", "{shown}");
    assert_eq!(
        shown["item"]["facts"]["removed_at_age"], "1m ago",
        "{shown}"
    );
    let shown = serde_json::to_value(show(&s, "a", false).unwrap().aged(NOW)).unwrap();
    assert!(
        shown["item"]["facts"].get("removed_at_age").is_none(),
        "{shown}"
    );
}

/// C143, a shared refusal speaks the request's words: a membership that
/// is none of the three is refused in one wording wherever it is sent,
/// a request read whole (the MCP's search, `acq search --request`) and
/// the terminal's flag alike (`Membership::unknown`), where the request
/// said serde's `unknown variant`.
#[test]
fn c143_a_word_that_is_no_membership_is_refused_in_the_requests_words() {
    let said = Membership::unknown("gone");
    for word in ["live", "all", "removed", "`gone`"] {
        assert!(said.contains(word), "{said}");
    }
    let e = acquisition_search::answer::Asked::read(&json!({ "scope": { "membership": "gone" } }))
        .unwrap_err();
    assert!(e.to_string().contains(&said), "{e}");
    assert!(!e.to_string().contains("unknown variant"), "{e}");
    let parsed: Request =
        serde_json::from_value(json!({ "scope": { "membership": "all" } })).unwrap();
    assert_eq!(parsed.scope.membership, Membership::All);
}
