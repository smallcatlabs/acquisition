//! A league's tabs as `tabs` gives them on both surfaces (`src/tabs.rs`,
//! C115, C118), through the crate's boundary: the store's rows in, the
//! document out. The frontends' tests pin what their adapters add (the
//! text, the size of the MCP's answer, the arguments' mapping); the
//! listing rule is pinned here, once (C122).
//!
//! The fixture is the one the seats' finding was staged over: 41 tabs of
//! pc Standard, two premium tabs fetched with five items between them and
//! 39 of another type never fetched — more than the read economy's bound
//! (`acquisition_store::bound::LISTED`, C53), so the listing is that many
//! with the most items and the rest counted.

use crate::common;

use acquisition_search::places::{Kind, Place, every};
use acquisition_search::tabs::{Selection, Tabs};
use acquisition_store::age::Age;
use acquisition_store::bound::LISTED;
use acquisition_store::filter::{TabFilter, Words};
use acquisition_store::{FactsWriter, Store, TabRow};
use common::*;
use serde_json::{Value, json};

/// The answer's time every document here is made at: three days after
/// the fixtures' fetches (C53: an age under test is made from a time
/// given, never the clock).
const NOW: i64 = 3 * 86_400 + 20;

/// Rings (`t1`, two items) and Dump (`t2`, three) fetched, and 39 tabs of
/// `kind` never fetched.
fn league(kind: &str) -> FactsWriter {
    let mut s = store();
    let mut listed = vec![tab("t1", "Rings"), tab("t2", "Dump")];
    listed.extend(
        (0..39).map(|i| json!({ "id": format!("q{i}"), "name": format!("Q {i}"), "type": kind })),
    );
    list_tabs(&mut s, "pc", "Standard", json!(listed), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![
            item("r1", "Doom Loop", "Two-Stone Ring", "Rare", json!({})),
            item("r2", "Rune Coil", "Two-Stone Ring", "Rare", json!({})),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Dump",
        vec![
            item(
                "kaom",
                "Kaom's Heart",
                "Glorious Plate",
                "Unique",
                json!({}),
            ),
            item("plain", "Dull Turn", "Iron Ring", "Rare", json!({})),
            item("str", "Grim Knot", "Iron Ring", "Rare", json!({})),
        ],
        30,
    );
    s
}

fn tabs_of(s: &Store, select: &Selection, expand: bool) -> Value {
    let rows = s.tabs("pc", "Standard").unwrap();
    serde_json::to_value(Tabs::of("pc", "Standard", rows, select, None, expand, NOW)).unwrap()
}

/// A filter of one type word.
fn of_type(kind: &str) -> TabFilter {
    TabFilter {
        kind: Words::new([kind]),
        ..TabFilter::default()
    }
}

fn listed(doc: &Value) -> Vec<&str> {
    doc["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect()
}

/// C53 (an age the text prints stands in words beside its epoch): each
/// listed tab says its fetch's age at the answer's time under
/// `fetched_at_age`, the words `acq tabs` prints, `never` beside a null.
#[test]
fn a_listed_tabs_fetch_carries_its_age_in_words_beside_the_epoch() {
    let s = league("QuadStash");
    let doc = tabs_of(&s, &Selection::default(), false);
    let row = |id: &str| {
        doc["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == id)
            .unwrap_or_else(|| panic!("{id}: {doc}"))
            .clone()
    };
    let (t1, t2, q0) = (row("t1"), row("t2"), row("q0"));
    assert_eq!(
        (&t1["fetched_at"], &t1["fetched_at_age"]),
        (&json!(20), &json!("3d ago"))
    );
    assert_eq!(
        (&t2["fetched_at"], &t2["fetched_at_age"]),
        (&json!(30), &json!("2d ago"))
    );
    assert_eq!(
        (&q0["fetched_at"], &q0["fetched_at_age"]),
        (&Value::Null, &json!("never"))
    );
}

/// Counts first, by type beside them, then the ten with the most items
/// and the rest counted, the cut naming `expand`; `expand` lists all.
#[test]
fn a_large_league_is_counted_first_and_lists_the_ten_with_the_most_items() {
    const { assert!(41 > LISTED + 2) };
    let s = league("QuadStash");
    let doc = tabs_of(&s, &Selection::default(), false);
    assert_eq!(
        (
            &doc["tabs"],
            &doc["fetched"],
            &doc["never_fetched"],
            &doc["folders"],
            &doc["items"]
        ),
        (&json!(41), &json!(2), &json!(39), &json!(0), &json!(5)),
        "{doc}"
    );
    assert_eq!(
        doc["by_type"],
        json!([
            { "type": "PremiumStash", "tabs": 2, "fetched": 2, "never": 0, "items": 5 },
            { "type": "QuadStash", "tabs": 39, "fetched": 0, "never": 39, "items": 0 },
        ])
    );
    assert_eq!(doc["listed"], "most_items");
    let ids = listed(&doc);
    assert_eq!(ids.len(), LISTED);
    // the most items first, then by id
    assert_eq!(ids[..2], ["t2", "t1"]);
    assert_eq!(ids[2..4], ["q0", "q1"]);
    assert_eq!(
        (&doc["left_out"], &doc["left_out_needs"]),
        (&json!(41 - LISTED), &json!("expand"))
    );
    // no selection asked, none said
    assert!(
        doc.get("selection").is_none() && doc.get("selected").is_none(),
        "{doc}"
    );

    let all = tabs_of(&s, &Selection::default(), true);
    assert_eq!(all["listed"], "all");
    assert_eq!(listed(&all).len(), 41);
    assert_eq!(all["left_out"], 0);
    assert!(all.get("left_out_needs").is_none(), "{all}");
    // the counts are the league's either way
    assert_eq!(all["by_type"], doc["by_type"]);
}

/// C53, the one rule: a league of thirty tabs or fewer, once listed
/// whole, lists the bound's ten with the most items like any other;
/// `limit` names more or fewer, zero included, and a limit past the
/// league lists it whole in the listing's order; `expand` is the whole
/// whatever `limit` says.
#[test]
fn a_league_of_thirty_or_fewer_lists_the_ten_with_the_most_items_and_limit_names_more() {
    // Rings and Dump fetched, and eighteen tabs never fetched: twenty
    let mut s = store();
    let mut tabs = vec![tab("t1", "Rings"), tab("t2", "Dump")];
    tabs.extend((0..18).map(
        |i| json!({ "id": format!("q{i:02}"), "name": format!("Q {i}"), "type": "QuadStash" }),
    ));
    list_tabs(&mut s, "pc", "Standard", json!(tabs), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![item("r1", "Doom Loop", "Two-Stone Ring", "Rare", json!({}))],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Dump",
        vec![
            item("d1", "Grim Knot", "Iron Ring", "Rare", json!({})),
            item("d2", "Dull Turn", "Iron Ring", "Rare", json!({})),
        ],
        30,
    );
    const { assert!(20 > LISTED && 20 <= 30) };
    let at = |limit: Option<usize>, expand: bool| {
        let rows = s.tabs("pc", "Standard").unwrap();
        serde_json::to_value(Tabs::of(
            "pc",
            "Standard",
            rows,
            &Selection::default(),
            limit,
            expand,
            NOW,
        ))
        .unwrap()
    };

    let doc = at(None, false);
    assert_eq!(doc["tabs"], 20, "{doc}");
    assert_eq!(doc["listed"], "most_items");
    let ids = listed(&doc);
    assert_eq!(ids.len(), LISTED);
    assert_eq!(
        ids[..3],
        ["t2", "t1", "q00"],
        "the most items first, then by id"
    );
    assert_eq!(
        (&doc["left_out"], &doc["left_out_needs"]),
        (&json!(20 - LISTED), &json!("expand"))
    );

    let more = at(Some(15), false);
    assert_eq!((listed(&more).len(), &more["left_out"]), (15, &json!(5)));
    assert_eq!(more["listed"], "most_items");
    let fewer = at(Some(1), false);
    assert_eq!(listed(&fewer), ["t2"]);
    assert_eq!(fewer["left_out"], 19);
    let none = at(Some(0), false);
    assert!(listed(&none).is_empty(), "{none}");
    assert_eq!(none["left_out"], 20);

    // past the league: whole, in the listing's order, nothing to expand
    let past = at(Some(25), false);
    assert_eq!(past["listed"], "all");
    assert_eq!(listed(&past)[..3], ["t1", "t2", "q00"]);
    assert_eq!(past["left_out"], 0);
    assert!(past.get("left_out_needs").is_none(), "{past}");
    // expand is the whole whatever the limit
    assert_eq!(at(Some(2), true)["rows"], past["rows"]);
    assert_eq!(at(None, true)["rows"], past["rows"]);
}

/// A selection by type and by never-fetched narrows the rows under the
/// league's counts, `selected` counting them, and the same rule cuts
/// them; a type is GGG's, read in any case.
#[test]
fn a_selection_narrows_the_rows_under_the_leagues_counts() {
    let s = league("UniqueStash");
    let never = Selection {
        filter: of_type("UniqueStash"),
        age: Some(Age::NeverFetched),
    };
    let doc = tabs_of(&s, &never, false);
    assert_eq!(doc["tabs"], 41, "{doc}");
    assert_eq!(doc["selected"], 39, "{doc}");
    assert_eq!(
        doc["selection"],
        json!({ "type": "UniqueStash", "never_fetched": true })
    );
    assert_eq!(doc["listed"], "most_items");
    assert_eq!(listed(&doc).len(), LISTED);
    assert_eq!(
        (&doc["left_out"], &doc["left_out_needs"]),
        (&json!(39 - LISTED), &json!("expand"))
    );
    let all = tabs_of(&s, &never, true);
    assert_eq!(listed(&all).len(), 39, "{all}");
    assert!(
        all["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["fetched_at"].is_null() && r["type"] == "UniqueStash"),
        "{all}"
    );

    // a few selected are listed whole, whatever the league holds
    let premium = Selection {
        filter: of_type("premiumstash"),
        age: None,
    };
    let doc = tabs_of(&s, &premium, false);
    assert_eq!(
        (&doc["selected"], &doc["listed"]),
        (&json!(2), &json!("all"))
    );
    assert_eq!(listed(&doc), ["t1", "t2"]);
    assert_eq!(doc["left_out"], 0);
    assert!(doc.get("left_out_needs").is_none(), "{doc}");

    // the never fetched alone: every type's
    let unfetched = Selection {
        filter: TabFilter::default(),
        age: Some(Age::NeverFetched),
    };
    let doc = tabs_of(&s, &unfetched, true);
    assert_eq!(doc["selected"], 39, "{doc}");
    assert_eq!(unfetched.words(), "never-fetched tabs");
    assert_eq!(never.words(), "never-fetched UniqueStash tabs");
}

/// C241: under a filter word or an age word the rows are the tabs it
/// chooses, `selected` counting them, and their pages are counted apart and
/// never listed, each of an age on its own; the league's counts stay the
/// league's. With no word every row is listed and no page counted apart.
#[test]
fn a_filter_lists_its_tabs_and_counts_their_pages_apart() {
    let row = |id: &str, parent: Option<&str>, kind: &str, fetched_at: Option<i64>| TabRow {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.into(),
        parent: parent.map(str::to_string),
        name: id.into(),
        r#type: kind.into(),
        idx: None,
        listed_at: Some(0),
        listed_at_age: None,
        fetched_at,
        fetched_at_age: None,
        removed_at: None,
        removed_at_age: None,
        item_count: 0,
        fetched_items: None,
        listed_items: None,
        listed_map: None,
    };
    let rows = [
        row("sale", None, "Folder", None),
        row("maps", Some("sale"), "MapStash", Some(NOW - 10)),
        row("p1", Some("maps"), "MapStash", Some(NOW - 100)),
        row("p2", Some("maps"), "MapStash", None),
        row("lost", Some("gone"), "MapStash", None),
        row("dump", None, "QuadStash", Some(NOW - 100)),
    ];
    let of = |filter: TabFilter, age: Option<Age>| {
        let select = Selection { filter, age };
        let rows = rows.to_vec();
        let doc = Tabs::of("pc", "Standard", rows, &select, None, false, NOW);
        assert_eq!(doc.counts.tabs, 6, "the league's");
        let doc = serde_json::to_value(doc).unwrap();
        let ids: Vec<String> = listed(&doc).into_iter().map(str::to_string).collect();
        let said = doc["selection"].clone();
        assert_eq!(doc["selected"], ids.len());
        (ids, doc["selected_pages"].as_u64(), said)
    };
    let older = Some(Age::OlderThan(50));
    let maps = || of_type("mapstash");
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    let type_said = json!({ "type": "mapstash" });
    assert_eq!(of(maps(), None), (ids(&["maps"]), Some(2), type_said));
    let said = json!({ "type": "mapstash", "older_than": 50 });
    assert_eq!(of(maps(), older), (ids(&[]), Some(2), said));
    let said = json!({ "type": "mapstash", "never_fetched": true });
    let never = Some(Age::NeverFetched);
    assert_eq!(of(maps(), never), (ids(&[]), Some(1), said));
    let said = json!({ "never_fetched": true });
    let bare = TabFilter::default;
    assert_eq!(of(bare(), never), (ids(&[]), Some(1), said));
    let said = json!({ "older_than": 50 });
    assert_eq!(of(bare(), older), (ids(&["dump"]), Some(2), said));
    let every = Selection::default();
    let doc = Tabs::of("pc", "Standard", rows.to_vec(), &every, None, false, NOW);
    assert_eq!((doc.rows.len(), doc.selected_pages), (6, None));
}

/// Every place, each before those it holds: its id, its own count and
/// whether it is listed.
fn counted(places: &[Place]) -> Vec<(&str, usize, bool)> {
    let every = every(places).into_iter();
    every.map(|p| (p.id(), p.own, p.listed)).collect()
}

/// A league's places (`src/places.rs`) over a folder, a map tab with
/// pages, a page whose tab the store does not hold, a tab fetched empty
/// and one never fetched: the tree in stash order, each place's kind and
/// the items the store holds in the place itself, every one listed.
#[test]
fn the_places_are_the_stash_tree_in_order_each_counting_its_own_items() {
    let places = places(&stash_tree(), "pc", "Standard", None);
    let shape: Vec<(&str, Kind, Vec<&str>)> = places
        .iter()
        .map(|p| (p.id(), p.place, p.places.iter().map(Place::id).collect()))
        .collect();
    assert_eq!(
        shape,
        [
            ("t1", Kind::Tab, vec![]),
            ("f1", Kind::Folder, vec!["c1", "c2"]),
            ("m1", Kind::Tab, vec!["s1", "s2"]),
            ("e1", Kind::Tab, vec![]),
            ("p1", Kind::Page, vec![]),
        ]
    );
    let held = |at: usize| places[at].places.iter().map(|p| p.place);
    assert!(held(1).all(|kind| kind == Kind::Tab), "a folder's");
    assert!(held(2).all(|kind| kind == Kind::Page), "a map tab's");
    assert_eq!(
        counted(&places),
        [
            ("t1", 2, true),
            ("f1", 0, true),
            ("c1", 1, true),
            ("c2", 0, true),
            ("m1", 0, true),
            ("s1", 2, true),
            ("s2", 0, true),
            ("e1", 0, true),
            ("p1", 1, true),
        ]
    );
}

/// A league's characters are places after its tabs, in the store's order,
/// another league's not among them, each counting what it holds.
#[test]
fn a_leagues_characters_are_places_after_its_tabs() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 10);
    list_characters(
        &mut s,
        "pc",
        json!([
            { "id": "ch1", "name": "Low", "league": "Standard", "level": 10 },
            { "id": "ch2", "name": "High", "league": "Standard", "level": 90 },
            { "id": "ch3", "name": "Elsewhere", "league": "Hardcore", "level": 50 },
        ]),
        10,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "ch2", "name": "High", "league": "Standard", "level": 90,
                "inventory": [item("bag", "Doom Loop", "Iron Ring", "Rare", json!({}))], "equipment": [] }),
        20,
    );
    let of = |query| places(&s, "pc", "Standard", query);
    let kinds: Vec<Kind> = of(None).iter().map(|p| p.place).collect();
    assert_eq!(kinds, [Kind::Tab, Kind::Character, Kind::Character]);
    assert_eq!(
        counted(&of(None)),
        [("t1", 0, true), ("ch2", 1, true), ("ch1", 0, true)],
        "the store's order: level first"
    );
    assert_eq!(
        counted(&of(Some("rarity=rare"))),
        [("t1", 0, false), ("ch2", 1, true), ("ch1", 0, false)]
    );
}

/// The stash tree: a folder, a map tab with pages, a page whose tab the
/// store does not hold, a tab fetched empty and one never fetched.
fn stash_tree() -> FactsWriter {
    use acquisition_store::Endpoint;
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([
            tab("t1", "Rings"),
            { "id": "f1", "name": "Old", "type": "Folder", "children": [
                { "id": "c1", "name": "Old 1", "type": "PremiumStash" },
                { "id": "c2", "name": "Old 2", "type": "PremiumStash" } ] },
            { "id": "m1", "name": "Maps", "type": "MapStash" },
            tab("e1", "Empty"),
        ]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![
            item("r1", "Doom Loop", "Two-Stone Ring", "Rare", json!({})),
            item("r2", "Rune Coil", "Two-Stone Ring", "Rare", json!({})),
        ],
        20,
    );
    fetch_tab(&mut s, "pc", "Standard", "e1", "Empty", vec![], 20);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "c1",
        "Old 1",
        vec![item("o1", "Grim Knot", "Iron Ring", "Rare", json!({}))],
        20,
    );
    let mut stash = |id: &str, sub: Option<&str>, body: Value| {
        s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: id.into(),
                sub: sub.map(str::to_string),
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &body,
            30,
        )
        .unwrap();
    };
    stash(
        "m1",
        None,
        json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
            { "id": "s1", "name": "Tier 16", "type": "MapStash", "parent": "m1", "metadata": { "items": 2 } },
            { "id": "s2", "name": "Tier 15", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } } ] } }),
    );
    stash(
        "m1",
        Some("s1"),
        json!({ "stash": { "id": "s1", "name": "Tier 16", "type": "MapStash", "parent": "m1", "items": [
            item("map1", "", "Crimson Temple Map", "Normal", json!({})),
            item("map2", "", "Crimson Temple Map", "Normal", json!({})) ] } }),
    );
    // a page whose tab the store never held
    stash(
        "x9",
        Some("p1"),
        json!({ "stash": { "id": "p1", "name": "Lost", "type": "UniqueStash", "parent": "x9", "items": [
            item("lost1", "Kaom's Heart", "Glorious Plate", "Unique", json!({})) ] } }),
    );
    s
}

/// Under a query each place counts the matches lying in the place itself,
/// a map tab's own beside its pages', and is listed where it holds a match
/// or a listed place; and one tab id listed under two spellings of a
/// league (`seat_faults.rs`) counts, in each, that spelling's alone.
#[test]
fn under_a_query_a_place_counts_its_own_matches_and_is_listed_by_what_it_holds() {
    use acquisition_store::Endpoint;
    let mut s = stash_tree();
    s.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "m1".into(),
            sub: None,
        },
        &json!({ "realm": "pc", "league": "Standard" }),
        200,
        &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [
            item("own1", "", "Crimson Temple Map", "Normal", json!({})) ], "children": [
            { "id": "s1", "name": "Tier 16", "type": "MapStash", "parent": "m1", "metadata": { "items": 2 } },
            { "id": "s2", "name": "Tier 15", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } } ] } }),
        40,
    )
    .unwrap();
    let listed = |query: &str| -> Vec<(String, usize)> {
        let places = places(&s, "pc", "Standard", Some(query));
        let counted = counted(&places).into_iter();
        let listed = counted.filter(|(_, _, listed)| *listed);
        listed.map(|(id, own, _)| (id.to_string(), own)).collect()
    };
    let held = |places: &[(&str, usize)]| -> Vec<(String, usize)> {
        places.iter().map(|(id, n)| (id.to_string(), *n)).collect()
    };
    assert_eq!(listed("rarity=normal"), held(&[("m1", 1), ("s1", 2)]));
    // a folder is listed for its tab's match, and holds none itself
    assert_eq!(
        listed("rarity=rare"),
        held(&[("t1", 2), ("f1", 0), ("c1", 1)])
    );
    assert_eq!(listed("rarity=unique"), held(&[("p1", 1)]));
    // one tab id under two spellings of a league
    let mut s = store();
    for (league, id, at) in [("Standard", "a", 10), ("standard", "b", 11)] {
        list_tabs(&mut s, "pc", league, json!([tab("d1", "Dump")]), at);
        fetch_tab(
            &mut s,
            "pc",
            league,
            "d1",
            "Dump",
            vec![item(id, "Doom Loop", "Iron Ring", "Rare", json!({}))],
            at + 10,
        );
    }
    for league in ["Standard", "standard"] {
        let places = places(&s, "pc", league, Some("rarity=rare"));
        assert_eq!(counted(&places), [("d1", 1, true)], "{league}");
    }
}

/// A league's places held are asked over the corpus they were read beside:
/// one of another basis, realm or membership is refused, and so is a query
/// the search refuses, as it refuses it.
#[test]
fn a_leagues_held_places_refuse_another_corpus() {
    use acquisition_search::answer::Membership;
    let mut s = stash_tree();
    let (held, corpus) = held_places(&s, "pc", "Standard");
    assert_eq!(held.basis(), &corpus.basis);
    let search = ask(&corpus, "rarity=").unwrap_err().kind();
    assert_eq!(
        held.asked(&corpus, Some("rarity=")).unwrap_err().kind(),
        search
    );

    // the corpus refused: another membership, another realm, another basis
    let refused =
        |corpus: &acquisition_search::Corpus| held.asked(corpus, None).unwrap_err().kind();
    let intent = intent(&s);
    let all = held_to_fresh(
        acquisition_search::Corpus::load_of(
            &s,
            &intent,
            Some(&acquisition_search::corpus::Realm::parse("pc").unwrap()),
            Membership::All,
        )
        .unwrap(),
        &s,
        &intent,
    );
    assert_eq!(refused(&all), "membership_mismatch");
    assert_eq!(refused(&load(&s, Some("poe2"))), "realm_mismatch");
    fetch_tab(&mut s, "pc", "Standard", "e1", "Empty", vec![], 50);
    assert_eq!(refused(&load(&s, Some("pc"))), "basis_changed");
}

/// What a place holds is still to come by the store's one reading, over
/// the count its listing entry stored: a page listed empty is not, one
/// listed with items or with no count is, and so are a tab in a folder and
/// a character never fetched, but not one GGG lists as deleted or expired,
/// which no fetch fills.
#[test]
fn a_place_is_still_to_come_by_the_stores_reading_of_its_listing() {
    let mut s = stash_tree();
    let page = |id: &str, metadata: Value| json!({ "id": id, "name": id, "type": "MapStash", "parent": "m1", "metadata": metadata });
    s.record(
        &acquisition_store::Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "m1".into(),
            sub: None,
        },
        &json!({ "realm": "pc", "league": "Standard" }),
        200,
        &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
            page("s1", json!({ "items": 2 })),
            page("s2", json!({ "items": 1 })),
            page("empty", json!({ "items": 0 })),
            page("uncounted", json!({})),
            page("odd", json!({ "items": "0" })),
            // read as no count, as the planner reads them
            page("false", json!({ "items": false })),
            page("vast", json!({ "items": 9_223_372_036_854_775_808_u64 })) ] } }),
        40,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([
            { "id": "ch1", "name": "High", "league": "Standard" },
            { "id": "ch2", "name": "Lost", "league": "Standard", "deleted": true },
            { "id": "ch3", "name": "Old", "league": "Standard", "expired": true } ]),
        40,
    );
    let places = places(&s, "pc", "Standard", None);
    let every = every(&places).into_iter();
    let mut to_come: Vec<_> = every.filter(|p| p.still_to_come).map(Place::id).collect();
    to_come.sort();
    assert_eq!(
        to_come,
        ["c2", "ch1", "false", "odd", "s2", "uncounted", "vast"]
    );
}
