//! A seat's faults (`search/LEDGER.md`, "Holes ruled", the seat row),
//! each reproduced here as a failing test before it was fixed: the class
//! reading (V1, V2, F2), the undecided block's shape (V8, F9), a tab's
//! type as a field (V10), the place keys under an all-realms scope (F3),
//! and the answer's words — the help's limit (F1), a comparison after a
//! group (F4), a closed set's refusal (F5), a computed value's case
//! (F10), a partial id (F7), what a row sorts by (F6). The text these
//! render to is `acquisition-cli/tests/search_json.rs`.
//!
//! The faults a seat of the trade import met in the answer itself follow,
//! each named for the fault; its CLI and MCP faults are those crates'
//! `seat_faults` and `search_tools`.

use crate::common;

use std::collections::BTreeSet;

use acquisition_search::price::{SiteGap, site_hint};
use acquisition_search::{Request, describe, parse_query};
use acquisition_store::{FactsWriter, Store};
use common::answer;
use common::routes::{members, set};
use common::*;
use serde_json::{Value, json};

fn plain(id: &str, base: &str, frame: &str, more: Value) -> Value {
    let mut body = json!({ "id": id, "name": "", "typeLine": base, "baseType": base,
        "frameTypeId": frame, "identified": true, "ilvl": 0, "x": 0, "y": 0 });
    for (key, value) in more.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

fn asked(s: &Store, realm: &str, text: &str) -> Value {
    as_json(&ask(&load(s, Some(realm)), text).unwrap())
}

fn view(s: &Store, realm: &str, text: &str, view: Value) -> Value {
    let request: Request =
        serde_json::from_value(json!({ "query": { "text": text }, "view": view })).unwrap();
    as_json(&answer(&load(s, Some(realm)), &request).unwrap())
}

fn counts(a: &Value, path: &str) -> (u64, u64, u64, u64) {
    let t = a["terms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["path"] == path)
        .unwrap();
    let n = |k: &str| t[k]["count"].as_u64().unwrap();
    (n("matched"), n("failed"), n("lacked"), n("undecided"))
}

fn bucket<'a>(table: &'a Value, value: &str) -> Vec<&'a Value> {
    table["buckets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["bucket"] == "value" && b["value"] == value)
        .collect()
}

/// One tab, `Gear`: three blighted maps, two invitations, a rare Energy
/// Blade and one whose frame could not be read, two items named as beasts
/// are with no bestiary line — bases the table lacks, as a beast was
/// before its line was read (J9) — a plain map and a ring.
fn seat_stash() -> FactsWriter {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("g1", "Gear")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "g1",
        "Gear",
        vec![
            plain("b13", "Blighted Map (Tier 13)", "Normal", json!({})),
            plain("b16", "Blight-ravaged Map (Tier 16)", "Rare", json!({})),
            plain("m1", "Map (Tier 1)", "Normal", json!({})),
            plain("inv", "Polaric Invitation", "Normal", json!({})),
            plain("quest", "Incandescent Invitation", "Quest", json!({})),
            item("blade", "Storm Edge", "Energy Blade", "Rare", json!({})),
            item(
                "zblade",
                "Dull Edge",
                "Energy Blade",
                "Rare",
                json!({ "frameTypeId": 7 }),
            ),
            item("beast", "Dune Hellion", "Dune Hellion", "Rare", json!({})),
            item("wolf", "Snow Wolf", "Snow Wolf", "Rare", json!({})),
            item("ring", "Doom Loop", "Iron Ring", "Rare", json!({})),
        ],
        20,
    );
    s
}

/// V1 (owner: "I approve your suggestion for blighted maps"):
/// a blighted or blight-ravaged map's class is read from its base past
/// the prefix the API adds, so it is Maps like the plain map — never
/// undecided as a base the table lacks.
#[test]
fn v1_a_blighted_maps_class_is_read_past_the_prefix_the_api_adds() {
    let s = seat_stash();
    assert_eq!(ids(&asked(&s, "pc", "class=Maps")), ["b13", "b16", "m1"]);
    // `class:map` picks Misc Map Items too, the normal invitation's (V2)
    assert_eq!(
        ids(&asked(&s, "pc", "class:map")),
        ["b13", "b16", "inv", "m1"]
    );
    let open = asked(&s, "pc", "undecided(class)");
    assert!(
        !ids(&open).iter().any(|id| id == "b13" || id == "b16"),
        "{:?}",
        ids(&open)
    );
    let shown = serde_json::to_value(common::show(&s, "b16", false).unwrap()).unwrap();
    assert_eq!(shown["class"], json!({ "is": "Maps" }));
    // what stays undecided under `class=Maps` is the two beasts, whose
    // bases the table lacks — never a blighted map
    assert_eq!(
        asked(&s, "pc", "class=Maps")["total"]["undecided"]["count"],
        2
    );
}

/// V2 (owner: "let's use frame to determine an invitation's class"): a
/// base the table lists under Misc Map Items and Quest Items is read by
/// its frame — the quest frame Quest Items, any other Misc Map Items.
#[test]
fn v2_an_invitations_class_is_its_frames() {
    let s = seat_stash();
    assert_eq!(ids(&asked(&s, "pc", "class=\"Misc Map Items\"")), ["inv"]);
    assert_eq!(ids(&asked(&s, "pc", "class=\"Quest Items\"")), ["quest"]);
    let open = asked(&s, "pc", "undecided(class)");
    assert!(
        !ids(&open).iter().any(|id| id == "inv" || id == "quest"),
        "{:?}",
        ids(&open)
    );
    let shown = serde_json::to_value(common::show(&s, "inv", false).unwrap()).unwrap();
    assert_eq!(shown["class"], json!({ "is": "Misc Map Items" }));
    let shown = serde_json::to_value(common::show(&s, "quest", false).unwrap()).unwrap();
    assert_eq!(shown["class"], json!({ "is": "Quest Items" }));
}

/// F2: `class:X` on an item whose base the table lists under several
/// classes was undecided under every `X`. The rule (owner: "The frame
/// picks among candidates, then any remaining match is true"): the rare
/// blade is each of two sword classes, so `class:sword` is true and
/// `class:ring` false; the blade whose frame could not be read keeps its
/// candidates, so a term false under every one is false and a term a
/// candidate satisfies is undecided (C93).
#[test]
fn f2_a_class_term_false_under_every_candidate_class_is_false() {
    let s = seat_stash();
    // ring matched; the blades failed, no candidate of theirs Rings; beast
    // and wolf undecided, the table lacking their bases
    let a = asked(&s, "pc", "class:ring");
    assert_eq!(counts(&a, "0"), (1, 7, 0, 2), "{}", a["terms"][0]);
    assert_eq!(
        ids(&asked(&s, "pc", "-class:ring")),
        ["b13", "b16", "blade", "inv", "m1", "quest", "zblade"]
    );
    // the rare blade is a sword, and no gem; the frameless one is open
    // under a candidate it may be
    let swords = asked(&s, "pc", "class:sword");
    assert_eq!(counts(&swords, "0"), (1, 6, 0, 3), "{}", swords["terms"][0]);
    assert_eq!(ids(&swords), ["blade"]);
    assert_eq!(
        ids(&asked(&s, "pc", "undecided(class:sword)")),
        ["beast", "wolf", "zblade"]
    );
    assert_eq!(counts(&asked(&s, "pc", "class:gem"), "0"), (0, 7, 0, 3));
    assert_eq!(
        ids(&asked(&s, "pc", "undecided(class:ring)")),
        ["beast", "wolf"]
    );
    // what is not established: the beasts and the frameless blade
    assert_eq!(
        ids(&asked(&s, "pc", "undecided(class)")),
        ["beast", "wolf", "zblade"]
    );
    assert_eq!(
        asked(&s, "pc", "has:class")["terms"][0]["undecided"]["count"],
        3
    );
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["class"] } }))["view"]["counts"]["tables"]
        [0];
    let undecided = table["buckets"].as_array().unwrap().last().unwrap();
    assert_eq!(undecided["bucket"], "undecided");
    assert_eq!(undecided["count"], 3);
    // every route returns exactly what it counted (invariant 4): the
    // failed route admits the frameless blade, whose class no `has:`
    // establishes
    let a = asked(&s, "pc", "class:ring");
    assert_eq!(members(&s, &a["terms"][0]["failed"]).len(), 7);
    assert!(members(&s, &a["terms"][0]["failed"]).contains("zblade"));
    assert_eq!(members(&s, &a["terms"][0]["undecided"]).len(), 2);
    assert_eq!(a["terms"][0]["lacked"]["count"], 0);
}

/// G2 (owner): "The frame picks among candidates, then any remaining
/// match is true." One name for two things — a gem frame keeps the gem
/// classes, any other frame the rest; one thing listed twice — a
/// breachstone is Breachstones and Misc Map Items, and a count by class
/// lists it under each, every bucket's route returning what it counted.
#[test]
fn g2_the_frame_picks_among_candidates_and_the_item_is_each_that_remains() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("g1", "Gear")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "g1",
        "Gear",
        vec![
            plain("gem", "Energy Blade", "Gem", json!({})),
            item("sword", "Storm Edge", "Energy Blade", "Rare", json!({})),
            plain("stone", "Chayula's Breachstone", "Normal", json!({})),
            plain("echo", "Echo of Loneliness", "Quest", json!({})),
            plain("frag", "Echo of Loneliness", "Normal", json!({})),
        ],
        20,
    );
    assert_eq!(ids(&asked(&s, "pc", "class:gem")), ["gem"]);
    assert_eq!(ids(&asked(&s, "pc", "class:sword")), ["sword"]);
    assert_eq!(
        ids(&asked(&s, "pc", "class=\"One Hand Swords\"")),
        ["sword"]
    );
    assert_eq!(
        ids(&asked(&s, "pc", "class=\"Two Hand Swords\"")),
        ["sword"]
    );
    assert_eq!(ids(&asked(&s, "pc", "class=Breachstones")), ["stone"]);
    assert_eq!(ids(&asked(&s, "pc", "class=\"Misc Map Items\"")), ["stone"]);
    assert_eq!(ids(&asked(&s, "pc", "class=\"Quest Items\"")), ["echo"]);
    assert_eq!(ids(&asked(&s, "pc", "class=\"Map Fragments\"")), ["frag"]);
    assert_eq!(asked(&s, "pc", "undecided(class)")["total"]["matched"], 0);
    // a `:` says what it resolved to, both classes of an item among them
    let a = asked(&s, "pc", "class:map");
    let picked: Vec<&str> = a["terms"][0]["resolved"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["value"].as_str().unwrap())
        .collect();
    assert_eq!(picked, ["Map Fragments", "Misc Map Items"]);
    // counted under each: five items, seven entries, every route exact
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["class"] } }))["view"]["counts"]["tables"]
        [0];
    let mut sum = 0;
    for b in table["buckets"].as_array().unwrap() {
        sum += b["count"].as_u64().unwrap();
        members(&s, b);
    }
    assert_eq!(sum, 7);
    let cross = &view(
        &s,
        "pc",
        "",
        json!({ "cross": { "keys": ["class", "rarity"] } }),
    )["view"]["cross"];
    assert_eq!(cross["cells_in_all"], 7);
    for cell in cross["cells"].as_array().unwrap() {
        members(&s, cell);
    }
    let shown = serde_json::to_value(common::show(&s, "stone", false).unwrap()).unwrap();
    assert_eq!(
        shown["class"],
        json!({ "all": ["Breachstones", "Misc Map Items"] })
    );
}

/// V8 (owner: "i like your proposal better. let's go with it as you've
/// suggested"): the answer shows its undecided items as one line per
/// distinct reason — by what was unread, the kind a count tallies (C105)
/// — each with one example item, then the one route; no item list, no
/// count per reason. Bounded, the rest counted (invariant 5). F9 was the
/// old shape: one reason repeated once per term.
#[test]
fn v8_the_undecided_block_is_one_line_per_distinct_reason_with_an_example() {
    let s = seat_stash();
    // three terms the blade is open under, and the beasts under every one:
    // two reasons, however many terms met them
    let a = asked(&s, "pc", "class:sword or class:gem or class:staves");
    assert_eq!(a["total"]["undecided"]["count"], 3);
    assert!(
        a["total"].get("undecided_items").is_none(),
        "{}",
        a["total"]
    );
    let reasons = a["total"]["undecided_reasons"].as_array().unwrap();
    // in the corpus's order: the beast is met before the blade, so the
    // beasts' reason is first and the beast its example (rule 9)
    assert_eq!(reasons.len(), 2, "{reasons:?}");
    assert_eq!(reasons[0]["unread"], "the class: base not in the table");
    assert_eq!(reasons[0]["example"]["id"], "beast");
    assert_eq!(reasons[0]["example"]["name"], "Dune Hellion Dune Hellion");
    assert!(
        reasons[0]["problem"]
            .as_str()
            .unwrap()
            .contains("`Dune Hellion` is not in the class table")
    );
    assert_eq!(
        reasons[0]["hint"],
        "a refresh will not help; a reference update may"
    );
    assert_eq!(reasons[1]["unread"], "`frameTypeId`");
    assert_eq!(reasons[1]["example"]["id"], "zblade");
    assert_eq!(
        reasons[1]["problem"],
        "`frameTypeId` is a number, not a string"
    );
    assert!(reasons[0].get("path").is_none() && reasons[0].get("term").is_none());
    assert!(a["total"].get("reasons_left_out").is_none());
    // the same two whichever term is written first (rule 9 of the crate)
    let b = asked(&s, "pc", "class:staves or class:gem or class:sword");
    assert_eq!(
        b["total"]["undecided_reasons"],
        a["total"]["undecided_reasons"]
    );
    // the one route returns every undecided item with its reasons
    assert_eq!(
        members(&s, &a["total"]["undecided"]),
        set(&["beast", "wolf", "zblade"])
    );
    // bounded: eleven flags unread are eleven reasons, ten listed and one
    // counted, in the item's order
    let flags = [
        "corrupted",
        "identified",
        "split",
        "duplicated",
        "replica",
        "fractured",
        "mutated",
        "synthesised",
        "veiled",
        "searing",
        "tangled",
    ];
    let mut body = json!({});
    for flag in flags {
        body[flag] = json!("unread");
    }
    let (corpus, _) = generated::fixture(vec![body]);
    let terms: Vec<String> = flags.iter().map(|f| format!("is:{f}")).collect();
    let a = generated::run(
        &corpus,
        &generated::request(&terms.join(" "), None, false, 10),
    )
    .unwrap();
    let reasons = a["total"]["undecided_reasons"].as_array().unwrap();
    assert_eq!(reasons.len(), 10, "{reasons:?}");
    assert_eq!(a["total"]["reasons_left_out"], 1);
    for reason in reasons {
        let unread = reason["unread"].as_str().unwrap();
        assert!(flags.iter().any(|f| unread == format!("`{f}`")), "{unread}");
        assert_eq!(reason["example"]["id"], "i0");
    }
}

/// V10 (owner: "let's add tab type in the next build session"): GGG's
/// `type` of the tab an item is in is the field `tab.type`, verbatim from
/// the store's read (C108), so everything in a map tab, whatever it is
/// called, can be asked for; a substash's is its tab's; an item on a
/// character lacks it.
#[test]
fn v10_a_tabs_type_is_a_field() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([
            tab("d1", "Dump"),
            { "id": "m1", "name": "Atlas", "type": "MapStash" },
            { "id": "q1", "name": "Bulk", "type": "QuadStash" }
        ]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![item("r1", "Doom Loop", "Iron Ring", "Rare", json!({}))],
        20,
    );
    let sub = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "m1".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &sub(None),
        &json!({ "id": "m1" }),
        200,
        &json!({ "stash": { "id": "m1", "name": "Atlas", "type": "MapStash", "items": [],
                            "children": [{ "id": "s1", "name": "1", "type": "MapStash" }] } }),
        21,
    )
    .unwrap();
    s.record(
        &sub(Some("s1")),
        &json!({ "id": "m1", "sub": "s1" }),
        200,
        &json!({ "stash": { "id": "s1", "name": "1", "type": "MapStash",
                            "items": [item("map", "", "Beach Map", "Normal", json!({}))] } }),
        22,
    )
    .unwrap();
    s.record(
        &acquisition_store::Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "q1".into(),
            sub: None,
        },
        &json!({ "id": "q1" }),
        200,
        &json!({ "stash": { "id": "q1", "name": "Bulk", "type": "QuadStash",
                            "items": [plain("chaos", "Chaos Orb", "Currency", json!({ "stackSize": 3 }))] } }),
        23,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard", "equipment": [
            item("worn", "Grim Clasp", "Leather Belt", "Rare", json!({})) ] }),
        31,
    );
    // the map is found by what its tab is, not what it is called
    assert_eq!(ids(&asked(&s, "pc", "tab.type=MapStash")), ["map"]);
    assert_eq!(ids(&asked(&s, "pc", "tab.type:map")), ["map"]);
    assert_eq!(ids(&asked(&s, "pc", "tab.type=quadstash")), ["chaos"]);
    assert_eq!(
        ids(&asked(&s, "pc", "tab.type:stash")),
        ["chaos", "map", "r1"]
    );
    // `tab:` is still the name, never the type
    assert_eq!(asked(&s, "pc", "tab:mapstash")["total"]["matched"], 0);
    assert_eq!(ids(&asked(&s, "pc", "tab:atlas")), ["map"]);
    // known absence on a character (C93), never undecided
    assert_eq!(ids(&asked(&s, "pc", "-has:tab.type")), ["worn"]);
    let a = asked(&s, "pc", "tab.type=MapStash");
    assert_eq!(counts(&a, "0"), (1, 2, 1, 0), "{}", a["terms"][0]);
    assert_eq!(a["rows"][0]["place"]["tab_type"], "MapStash");
    // a `:` says what it picked (invariant 2)
    let picked = asked(&s, "pc", "tab.type:stash");
    assert_eq!(
        picked["terms"][0]["resolved"]["values"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    // counted, `none` for the character's item, every bucket routed
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["tab.type"] } }))["view"]["counts"]
        ["tables"][0];
    let shape: Vec<(String, u64)> = table["buckets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            (
                b["value"].as_str().map_or_else(
                    || format!("({})", b["bucket"].as_str().unwrap()),
                    str::to_string,
                ),
                b["count"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        shape,
        [
            ("MapStash".to_string(), 1),
            ("PremiumStash".to_string(), 1),
            ("QuadStash".to_string(), 1),
            ("(none)".to_string(), 1)
        ]
    );
    for b in table["buckets"].as_array().unwrap() {
        members(&s, b);
    }
    // the help lists it, under `tab` too, and `show` carries it
    let d = serde_json::to_value(describe(&["tab".to_string()]).unwrap()).unwrap();
    let names: Vec<&str> = d["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    // every field of the tab is named under it, GGG's flags too (C117)
    assert_eq!(names, ["tab", "tab.type", "tab.public", "tab.remove_only"]);
    let shown = serde_json::to_value(common::show(&s, "map", false).unwrap()).unwrap();
    assert_eq!(shown["place"]["tab_type"], "MapStash");
    let shown = serde_json::to_value(common::show(&s, "worn", false).unwrap()).unwrap();
    assert!(shown["place"].get("tab_type").is_none());
    for example in [
        "tab.type=MapStash",
        "tab.type:map",
        "undecided(tab.type)",
        "has:tab.type",
    ] {
        parse_query(example).unwrap_or_else(|e| panic!("{example}: {e}"));
    }
}

/// F3: under `--realm all` a place value — a league, a character, a
/// container, a tab's type — is keyed by realm, as a tab and a vocabulary
/// row are (C96, C97): poe2's Standard is another league, and its bucket's
/// route is scoped to its realm. Under one realm nothing changes.
#[test]
fn f3_under_all_realms_a_place_value_is_keyed_by_realm() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("d1", "Dump")]), 10);
    list_tabs(&mut s, "pc", "Hardcore", json!([tab("d2", "Dump")]), 11);
    list_tabs(&mut s, "poe2", "Standard", json!([tab("p1", "Dump")]), 12);
    let ring = |id: &str| item(id, "Doom Loop", "Iron Ring", "Rare", json!({}));
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![ring("a"), ring("b")],
        20,
    );
    fetch_tab(&mut s, "pc", "Hardcore", "d2", "Dump", vec![ring("c")], 21);
    fetch_tab(
        &mut s,
        "poe2",
        "Standard",
        "p1",
        "Dump",
        vec![ring("d")],
        22,
    );
    let a = view(
        &s,
        "all",
        "",
        json!({ "counts": { "keys": ["league", "tab.type"] } }),
    );
    let league = &a["view"]["counts"]["tables"][0];
    let rows: Vec<(String, String, u64)> = league["buckets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| {
            (
                b["realm"].as_str().unwrap().to_string(),
                b["value"].as_str().unwrap().to_string(),
                b["count"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("pc".to_string(), "Standard".to_string(), 2),
            ("pc".to_string(), "Hardcore".to_string(), 1),
            ("poe2".to_string(), "Standard".to_string(), 1)
        ]
    );
    let standard = bucket(league, "Standard");
    assert_eq!(standard[0]["request"]["scope"]["realm"], "pc");
    assert_eq!(standard[1]["request"]["scope"]["realm"], "poe2");
    assert_eq!(standard[0]["term"], "league=Standard");
    for b in league["buckets"].as_array().unwrap() {
        members(&s, b);
    }
    // the tab's type too: one PremiumStash bucket for each realm
    let types = &a["view"]["counts"]["tables"][1];
    assert_eq!(bucket(types, "PremiumStash").len(), 2);
    // a crossed table's cell carries the realm of its place key
    let c = view(
        &s,
        "all",
        "",
        json!({ "cross": { "keys": ["league", "rarity"] } }),
    );
    let cells = c["view"]["cross"]["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 3, "{cells:?}");
    for cell in cells {
        assert!(cell["of"][0]["realm"].is_string(), "{cell}");
        members(&s, cell);
    }
    // under one realm the key is the value alone, routed over the scope
    let one = view(&s, "pc", "", json!({ "counts": { "keys": ["league"] } }));
    let league = &one["view"]["counts"]["tables"][0];
    assert!(league["buckets"][0].get("realm").is_none());
    assert_eq!(
        bucket(league, "Standard")[0]["request"]["scope"]["realm"],
        "pc"
    );
}

/// F1: the help's limit S53 contradicted its own field list — "an item's
/// class is not a field" beside `class`, a closed-set field. It says what
/// the class table makes true: the class is a derivation the search owns,
/// read from the base by the class table, and an item the table cannot
/// class is undecided with its reason.
#[test]
fn f1_the_helps_limit_on_class_says_what_the_class_table_made_true() {
    let d = serde_json::to_value(describe(&["all".to_string()]).unwrap()).unwrap();
    let s53 = d["limits"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["said"].as_str().unwrap().contains("class"))
        .unwrap()["said"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!s53.contains("is not a field"), "{s53}");
    assert!(s53.contains("class table"), "{s53}");
    assert!(s53.contains("undecided"), "{s53}");
    assert!(
        d["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["name"] == "class" && f["kind"] == "closed set")
    );
}

/// F4: a comparison written after `line( … )` — `line("T")>=15` — got a
/// parser message that said nothing of the language. It names the two
/// spellings that exist, `line("T").<slot>>=15` and `line("T" <slot>>=15)`,
/// one pair per slot the template has, each a query that binds. C92 (one
/// occurrence bound; retired, its rule and reason at `answer.rs`): a
/// comparison naming no slot on a line with several is refused, and the
/// refusal lists the slots.
#[test]
fn f4_a_comparison_after_a_line_group_names_the_two_spellings() {
    let ranged = "line(\"Adds # to # Cold Damage\")>=15";
    let e = parse_query(ranged).unwrap_err();
    let e = serde_json::to_value(&e).unwrap();
    assert_eq!(e["kind"], "slot_missing", "{e}");
    let readings: Vec<&str> = e["readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert_eq!(
        readings,
        [
            "line(\"Adds # to # Cold Damage\").low>=15",
            "line(\"Adds # to # Cold Damage\" low>=15)",
            "line(\"Adds # to # Cold Damage\").high>=15",
            "line(\"Adds # to # Cold Damage\" high>=15)",
            "line(\"Adds # to # Cold Damage\").avg>=15",
            "line(\"Adds # to # Cold Damage\" avg>=15)",
        ]
    );
    for reading in readings {
        parse_query(reading).unwrap_or_else(|e| panic!("{reading}: {e}"));
    }
    // one number: the one slot; no quoted template: arg1
    for (text, first, second) in [
        (
            "line(\"# to maximum Life\")>=90",
            "line(\"# to maximum Life\").arg1>=90",
            "line(\"# to maximum Life\" arg1>=90)",
        ),
        (
            "line(template:cold is:fractured)=15..45",
            "line(template:cold is:fractured).arg1=15..45",
            "line(template:cold is:fractured arg1=15..45)",
        ),
    ] {
        let e = serde_json::to_value(parse_query(text).unwrap_err()).unwrap();
        assert_eq!(e["kind"], "slot_missing", "`{text}`: {e}");
        assert_eq!(e["readings"], json!([first, second]), "`{text}`");
        parse_query(first).unwrap();
        parse_query(second).unwrap();
    }
    // the message says where a slot goes, and the span is the group's
    let e = parse_query(ranged).unwrap_err();
    assert!(e.message.contains("slot"), "{}", e.message);
    assert_eq!(e.span, Some((0, ranged.len())));
}

/// F5: `class:staff` answered with all 82 names, twice, and the one meant
/// not singled out. A closed set's refusal offers the near names first —
/// a plural the game spells otherwise among them — and leaves the full
/// list to `--describe <field>`; a short list is still printed whole.
#[test]
fn f5_a_closed_sets_refusal_offers_the_near_names_and_not_the_list() {
    let (corpus, _) = generated::fixture(vec![json!({})]);
    let e = ask(&corpus, "class:staff").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_value");
    assert_eq!(e["readings"], json!(["class=Staves", "class=Warstaves"]));
    let message = e["error"].as_str().unwrap();
    assert!(!message.contains("Abyss Jewels"), "{message}");
    // `=` on the singular
    let e = ask(&corpus, "class=ring").unwrap_err().to_json();
    assert_eq!(e["readings"][0], "class=Rings");
    assert!(!e["error"].as_str().unwrap().contains("Abyss Jewels"));
    // nothing near: the list is behind describe, never inline
    let e = ask(&corpus, "class:zzzz").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_value");
    assert!(e.get("readings").is_none(), "{e}");
    let message = e["error"].as_str().unwrap();
    assert!(message.contains("describe `class`"), "{message}");
    assert!(!message.contains("Abyss Jewels"), "{message}");
    // a short list is printed whole, as before
    let e = ask(&corpus, "rarity=zz").unwrap_err().to_json();
    assert!(
        e["error"]
            .as_str()
            .unwrap()
            .contains("normal, magic, rare, unique")
    );
    assert_eq!(
        e["readings"],
        json!([
            "rarity=normal",
            "rarity=magic",
            "rarity=rare",
            "rarity=unique"
        ])
    );
    let e = ask(&corpus, "rarity=rar").unwrap_err().to_json();
    assert_eq!(e["readings"], json!(["rarity=rare"]));
    // the plural forms a name may take: y to ies, f to ves, a bare s
    for (typed, first) in [
        ("class=glove", "class=Gloves"),
        ("class=boot", "class=Boots"),
        ("class=\"body armour\"", "class=\"Body Armours\""),
        ("class=quiver", "class=Quivers"),
        ("class:stavs", "class=Staves"),
    ] {
        let e = ask(&corpus, typed).unwrap_err().to_json();
        assert_eq!(e["readings"][0], first, "`{typed}`: {e}");
    }
}

/// F10: `has:Pseudo.DPS` offered no near reading. A computed value's name
/// is any-case, as every name is, and a misspelling offers the near one
/// — never `has:` on a total, which the same build refuses (T2).
#[test]
fn f10_a_computed_value_is_named_in_any_case_and_a_near_one_is_offered() {
    let (corpus, _) = generated::fixture(vec![json!({
        "properties": [
            { "name": "Physical Damage", "values": [["10-20", 0]], "displayMode": 0 },
            { "name": "Attacks per Second", "values": [["1.5", 0]], "displayMode": 0 } ]
    })]);
    for (typed, as_written) in [
        ("has:Pseudo.DPS", "has:pseudo.dps"),
        ("Pseudo.DPS>=1", "pseudo.dps>=1"),
        ("PSEUDO.total_res>=0", "pseudo.total_res>=0"),
        ("undecided(Pseudo.Total_Res)", "undecided(pseudo.total_res)"),
    ] {
        let a = as_json(&ask(&corpus, typed).unwrap_or_else(|e| panic!("`{typed}`: {e}")));
        let b = as_json(&ask(&corpus, as_written).unwrap());
        assert_eq!(a["total"], b["total"], "`{typed}`");
    }
    let e = ask(&corpus, "has:psuedo.dps").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_name");
    assert_eq!(e["readings"], json!(["has:pseudo.dps"]));
    // a word that is a part of names offers the total it ends first (#392)
    for (typed, first) in [
        ("life>=90", "pseudo.total_life>=90"),
        ("res>=60", "pseudo.total_res>=60"),
        ("pseudo.life>=90", "pseudo.total_life>=90"),
        ("pseudo.adds_cold.arg1>=30", "pseudo.adds_cold.avg>=30"),
        ("undecided(pseudo.life)", "undecided(pseudo.total_life)"),
        (
            "sum(2*pseudo.life, ilvl)>=9",
            "sum(2*pseudo.total_life, ilvl)>=9",
        ),
        ("dps>=1", "pseudo.dps>=1"),
    ] {
        let e = ask(&corpus, typed).unwrap_err().to_json();
        assert_eq!(e["readings"][0], first, "`{typed}`: {e}");
        for reading in e["readings"].as_array().into_iter().flatten() {
            let reading = reading.as_str().unwrap();
            ask(&corpus, reading).unwrap_or_else(|e| panic!("`{reading}` offered, refused: {e}"));
        }
    }
    let e = ask(&corpus, "psuedo.dps>=1").unwrap_err().to_json();
    assert_eq!(e["readings"], json!(["pseudo.dps>=1"]));
    // a total is offered behind `has:` as a derived field is, since it
    // can be lacked (C94), and what is offered binds
    let e = ask(&corpus, "has:psuedo.total_res").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_name");
    assert_eq!(e["readings"], json!(["has:pseudo.total_res"]));
    for reading in e["readings"].as_array().into_iter().flatten() {
        let reading = reading.as_str().unwrap();
        ask(&corpus, reading).unwrap_or_else(|e| panic!("`{reading}` offered, refused: {e}"));
    }
}

/// F7: a partial id got the never-fetched sentence as its zero
/// explanation. `id:` takes an id whole, as an answer printed it, and a
/// zero answer says so: the term is listed among what resolved to nothing,
/// with that note and no suggestion.
#[test]
fn f7_a_partial_id_is_said_to_find_nothing_because_an_id_is_whole() {
    let (corpus, _) = generated::fixture(vec![json!({}), json!({})]);
    let whole = as_json(&ask(&corpus, "id:i0").unwrap());
    assert_eq!(whole["total"]["matched"], 1);
    let part = as_json(&ask(&corpus, "id:i").unwrap());
    assert_eq!(part["total"]["matched"], 0);
    let nothing = part["zero"]["resolved_to_nothing"].as_array().unwrap();
    assert_eq!(nothing.len(), 1, "{nothing:?}");
    assert_eq!(nothing[0]["of"], "id");
    assert_eq!(nothing[0]["term"], "id:i");
    assert_eq!(nothing[0]["suggestions"], json!([]));
    assert!(
        nothing[0]["note"].as_str().unwrap().contains("whole"),
        "{}",
        nothing[0]
    );
    // an id that matched is not in the block
    assert_eq!(
        as_json(&ask(&corpus, "id:i0 rarity=unique").unwrap())["zero"]["resolved_to_nothing"],
        json!([])
    );
}

/// F6: a sort on a line the query did not name showed the number and not
/// the line, and a field's sort the number and not the field. A row says
/// what it sorts by: the field, the occurrence whose slot sorted it, a
/// sum's contributors, a computed value's inputs — as the query's own
/// terms are shown (C100).
#[test]
fn f6_a_row_says_what_it_sorts_by() {
    let (corpus, _) = generated::fixture(vec![
        json!({ "ilvl": 78, "explicitMods": ["Adds 1 to 4 Cold Damage", "+30 to maximum Life"] }),
        json!({ "ilvl": 73, "explicitMods": ["Adds 3 to 9 Cold Damage", "+20 to maximum Life", "+25 to maximum Life"] }),
    ]);
    let sorted = |sort: &str| -> Value {
        let a = generated::run(
            &corpus,
            &generated::request("rarity=rare", Some(sort), true, 10),
        )
        .unwrap();
        a["rows"][0].clone()
    };
    // a key that holds "by " is said once, and why the row is last (#683)
    let key = r##"line("Socketed Gems are Supported by Level # Ice Bite").arg1"##;
    let request = generated::request("rarity=rare", Some(key), true, 10);
    let a = common::answer(&corpus, &serde_json::from_value(request).unwrap()).unwrap();
    let (pieces, _) = acquisition_search::words::row_shows(&a, &a.rows[0]);
    let Some(acquisition_search::words::RowPiece::Seen(said)) = pieces.first() else {
        panic!("the row says how it sorts")
    };
    assert_eq!(
        *said,
        format!("sorts last: no satisfying occurrence ({key})")
    );
    // a field: its name beside the number
    let row = sorted("ilvl");
    assert_eq!(row["id"], "i0");
    assert_eq!(
        *sort_value(&row),
        json!({ "value": 78, "shows": [{ "value": { "name": "ilvl", "value": 78 } }] })
    );
    // a line: the occurrence whose slot sorted the row
    let row = sorted("line(\"Adds # to # Cold Damage\").high");
    assert_eq!(row["id"], "i1");
    assert_eq!(sort_value(&row)["value"], 9);
    assert_eq!(
        sort_value(&row)["shows"],
        json!([{ "line": { "source": "explicit", "text": "Adds 3 to 9 Cold Damage" } }])
    );
    // a sum: what it added
    let row = sorted("sum(\"# to maximum Life\")");
    assert_eq!(row["id"], "i1");
    assert_eq!(sort_value(&row)["value"], 45);
    let texts: Vec<&str> = sort_value(&row)["shows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["line"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(texts, ["+20 to maximum Life", "+25 to maximum Life"]);
    // nothing to sort by: nothing shown, the status as before
    let a = generated::run(
        &corpus,
        &generated::request("rarity=rare", Some("line(template:spirit).arg1"), true, 10),
    )
    .unwrap();
    assert_eq!(
        *sort_value(&a["rows"][0]),
        json!({ "status": "no satisfying occurrence" })
    );
}

// ---- the review faults, each reproduced first --------------------------------------------

/// A stash tab whose GGG `type` was no string is stored as
/// none, and the search read it as known absence — `-has:tab.type`
/// matched it. Every stash tab has a type, so none on one is unread,
/// said where the place is read; a character's item still lacks it.
#[test]
fn review_a_stash_tabs_type_the_store_could_not_read_is_unread() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("d1", "Dump"), { "id": "n1", "name": "Odd", "type": 123 }]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![item("r1", "Doom Loop", "Iron Ring", "Rare", json!({}))],
        20,
    );
    s.record(
        &acquisition_store::Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "n1".into(),
            sub: None,
        },
        &json!({ "id": "n1" }),
        200,
        &json!({ "stash": { "id": "n1", "name": "Odd", "type": 123,
                            "items": [item("odd", "Hex Band", "Iron Ring", "Rare", json!({}))] } }),
        21,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard", "equipment": [
            item("worn", "Grim Clasp", "Leather Belt", "Rare", json!({})) ] }),
        31,
    );
    // the character's item lacks it; the odd tab's is not established
    assert_eq!(ids(&asked(&s, "pc", "-has:tab.type")), ["worn"]);
    let a = asked(&s, "pc", "has:tab.type");
    assert_eq!(counts(&a, "0"), (1, 0, 1, 1), "{}", a["terms"][0]);
    assert_eq!(ids(&asked(&s, "pc", "undecided(tab.type)")), ["odd"]);
    let why =
        &asked(&s, "pc", "undecided(tab.type)")["rows"][0]["matched"][0]["shows"][0]["undecided"];
    assert_eq!(why["unread"], "the tab's type");
    assert!(
        why["problem"]
            .as_str()
            .unwrap()
            .contains("no type for tab n1"),
        "{why}"
    );
    assert_eq!(
        asked(&s, "pc", "tab.type=PremiumStash")["terms"][0]["undecided"]["count"],
        1
    );
    // counted apart, with its kind tallied, and routed
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["tab.type"] } }))["view"]["counts"]
        ["tables"][0];
    let undecided = table["buckets"].as_array().unwrap().last().unwrap();
    assert_eq!(undecided["bucket"], "undecided");
    assert_eq!(
        undecided["tally"],
        json!([{ "unread": "the tab's type", "items": 1 }])
    );
    assert_eq!(
        members(&s, undecided),
        ["odd".to_string()].into_iter().collect()
    );
    let shown = serde_json::to_value(common::show(&s, "odd", false).unwrap()).unwrap();
    assert_eq!(shown["item"]["unread"][0]["part"], "tab_type");
    assert_eq!(shown["item"]["unread"][0]["problem"], why["problem"]);
    assert!(shown["place"].get("tab_type").is_none());
    // the reason is the place's, made from the listing at each load, and
    // no part of what is kept of the item: a listing that then gives the
    // type moves no item row, and the bytes kept of the item are the same
    let kept_of_odd = |s: &Store| {
        let corpus = load(s, Some("pc"));
        let odd = corpus.items().find(|held| held.id() == "odd").unwrap();
        (
            odd.unread().count(),
            acquisition_search::kept::encode(&[acquisition_search::kept::Kept::of(odd)]),
        )
    };
    let (unread_before, before) = kept_of_odd(&s);
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("d1", "Dump"), tab("n1", "Odd")]),
        40,
    );
    assert!(ids(&asked(&s, "pc", "undecided(tab.type)")).is_empty());
    let (unread_after, after) = kept_of_odd(&s);
    assert_eq!((unread_before, unread_after), (1, 0));
    assert_eq!(before, after);
}

/// An invitation whose frame could not be read was open with
/// the class table's reason — "the table never chooses; a refresh will
/// not help" — where the missing evidence is the frame, which a refresh
/// may bring. The class stays undecided, for the frame's reason, once.
#[test]
fn review_an_invitation_whose_frame_is_unread_is_open_for_the_frame() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("g1", "Gear")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "g1",
        "Gear",
        vec![
            plain(
                "noframe",
                "Polaric Invitation",
                "Normal",
                json!({ "frameTypeId": 7 }),
            ),
            plain("inv", "Polaric Invitation", "Normal", json!({})),
        ],
        20,
    );
    assert_eq!(ids(&asked(&s, "pc", "class=\"Misc Map Items\"")), ["inv"]);
    let open = asked(&s, "pc", "undecided(class)");
    assert_eq!(ids(&open), ["noframe"]);
    let why = &open["rows"][0]["matched"][0]["shows"][0]["undecided"];
    assert_eq!(why["unread"], "`frameTypeId`");
    assert_eq!(why["problem"], "`frameTypeId` is a number, not a string");
    assert!(
        why["hint"]
            .as_str()
            .unwrap()
            .starts_with("a refresh may help"),
        "{why}"
    );
    assert_eq!(
        open["rows"][0]["matched"][0]["shows"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        asked(&s, "pc", "class=\"Quest Items\"")["terms"][0]["undecided"]["count"],
        1
    );
    let shown = serde_json::to_value(common::show(&s, "noframe", false).unwrap()).unwrap();
    assert_eq!(
        shown["class"]["frame_unread"]["candidates"],
        json!(["Misc Map Items", "Quest Items"])
    );
    // the candidates are kept (F2): a term
    // false under both is false, and `-class:ring` finds the item
    assert_eq!(ids(&asked(&s, "pc", "-class:ring")), ["inv", "noframe"]);
    assert_eq!(counts(&asked(&s, "pc", "class:ring"), "0"), (0, 2, 0, 0));
    assert_eq!(counts(&asked(&s, "pc", "class:map"), "0"), (1, 0, 0, 1));
}

/// A query gap: one tab id under two leagues spelled alike but
/// for case — `Standard` and `standard`, a fixture the store's ingest
/// admits — was two buckets of one item whose route returned both, since
/// `league=` is any-case. The route tests the league by the pattern that
/// selects one spelling, as a text field's bucket does.
#[test]
fn review_a_tabs_route_selects_its_leagues_spelling_where_two_differ_by_case() {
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
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["tab"] } }))["view"]["counts"]["tables"]
        [0];
    let buckets = table["buckets"].as_array().unwrap();
    assert_eq!(buckets.len(), 2, "{table}");
    for b in buckets {
        assert_eq!(b["count"], 1);
        assert!(b["term"].as_str().unwrap().contains("league~"), "{b}");
        members(&s, b);
    }
    // one league alone: the plain term, as before
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("d1", "Dump")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![item("a", "Doom Loop", "Iron Ring", "Rare", json!({}))],
        20,
    );
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["tab"] } }))["view"]["counts"]["tables"]
        [0];
    assert_eq!(table["buckets"][0]["term"], "id:d1 league=Standard");
    // a second spelling listed and holding no item: a bucket reads twins
    // from the items, so the plain term stands and selects the one
    list_tabs(&mut s, "pc", "standard", json!([tab("d1", "Dump")]), 30);
    let table = &view(&s, "pc", "", json!({ "counts": { "keys": ["tab"] } }))["view"]["counts"]["tables"]
        [0];
    let bucket = &table["buckets"][0];
    assert_eq!(bucket["term"], "id:d1 league=Standard");
    assert_eq!(members(&s, bucket), BTreeSet::from(["a".to_string()]));
}

/// A query gap: `has:Pseudo.dpx` offered the bare `pseudo.dps`,
/// which is no query, and `has:pseudo.total_re` bare totals. What is
/// offered is asked as it was asked — `has:` of the near name, a derived
/// field's or a total's (C94) — and binds.
#[test]
fn review_has_on_a_misspelt_computed_value_offers_what_binds() {
    let (corpus, _) = generated::fixture(vec![json!({})]);
    let e = ask(&corpus, "has:Pseudo.dpx").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_name");
    assert_eq!(e["readings"], json!(["has:pseudo.dps"]));
    let e = ask(&corpus, "has:pseudo.total_re").unwrap_err().to_json();
    assert_eq!(e["kind"], "unknown_name");
    let readings = e["readings"].as_array().unwrap();
    assert!(
        readings.contains(&json!("has:pseudo.total_res")),
        "{readings:?}"
    );
    for reading in readings {
        let reading = reading.as_str().unwrap();
        ask(&corpus, reading).unwrap_or_else(|e| panic!("`{reading}` offered, refused: {e}"));
    }
}

/// F4 offered `line("T").arg1=foo`, which the parser
/// refuses, and on a template with a ranged pair and a third number
/// offered no `arg3`. A reading is a query that binds (rule 5), and the
/// slot words are every one the template has.
#[test]
fn review_f4_offers_only_readings_that_bind_and_every_slot_the_template_has() {
    let e =
        serde_json::to_value(parse_query("line(\"# to maximum Life\")=foo").unwrap_err()).unwrap();
    assert_eq!(e["kind"], "comparison_needs_number", "{e}");
    assert!(e.get("readings").is_none(), "{e}");
    let shield =
        "line(\"# to # Added Physical Damage per # Armour or Evasion Rating on Shield\")>=1";
    let e = serde_json::to_value(parse_query(shield).unwrap_err()).unwrap();
    assert_eq!(e["kind"], "slot_missing");
    let readings: Vec<&str> = e["readings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r.as_str().unwrap())
        .collect();
    assert_eq!(readings.len(), 8, "{readings:?}");
    assert!(
        readings.iter().any(|r| r.ends_with(".arg3>=1")),
        "{readings:?}"
    );
    assert!(
        readings.iter().any(|r| r.ends_with(" arg3>=1)")),
        "{readings:?}"
    );
    for reading in readings {
        parse_query(reading).unwrap_or_else(|e| panic!("{reading}: {e}"));
    }
    // a template with no number takes no slot: no reading is offered
    let e =
        serde_json::to_value(parse_query("line(\"Cannot be Frozen\")>=1").unwrap_err()).unwrap();
    assert_eq!(e["kind"], "slot_missing");
    assert!(e.get("readings").is_none(), "{e}");
}

/// A unique tab's pages come from GGG with an empty name, or with the
/// ` (Remove-only)` mark alone: a row placed there printed `~price 4554
/// chaos / `. Such a page has no name, and the reader is shown its id
/// (C53).
#[test]
fn a_unique_tabs_page_with_no_name_is_named_by_its_id() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "u1", "name": "~price 1 chaos", "type": "UniqueStash" },
               { "id": "u2", "name": " (Remove-only)", "type": "UniqueStash" }]),
        10,
    );
    let sub = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "u1".into(),
        sub: sub.map(str::to_string),
    };
    // a unique tab named by the mark alone, fetched first, so the scope's
    // oldest fetch names it, and a page of it whose row names it as its
    // parent
    let tab2 = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "u2".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &tab2(None),
        &json!({ "id": "u2" }),
        200,
        &json!({ "stash": { "id": "u2", "name": " (Remove-only)", "type": "UniqueStash", "items": [],
                            "children": [{ "id": "q1", "name": "Belts", "type": "UniqueStash" }] } }),
        15,
    )
    .unwrap();
    s.record(
        &tab2(Some("q1")),
        &json!({ "id": "u2", "sub": "q1" }),
        200,
        &json!({ "stash": { "id": "q1", "name": "Belts", "type": "UniqueStash",
                            "items": [item("i-q1", "Headhunter", "Leather Belt", "Unique", json!({}))] } }),
        22,
    )
    .unwrap();
    s.record(
        &sub(None),
        &json!({ "id": "u1" }),
        200,
        &json!({ "stash": { "id": "u1", "name": "~price 1 chaos", "type": "UniqueStash", "items": [],
                            "children": [{ "id": "p1", "name": "", "type": "UniqueStash" },
                                         { "id": "p2", "name": " (Remove-only)", "type": "UniqueStash" },
                                         { "id": "p3", "name": "Rings", "type": "UniqueStash" }] } }),
        20,
    )
    .unwrap();
    for (page, name, at) in [
        ("p1", "", 21),
        // the newest page fetched, so the scope and the total name it
        ("p2", " (Remove-only)", 24),
        ("p3", "Rings", 23),
    ] {
        s.record(
            &sub(Some(page)),
            &json!({ "id": "u1", "sub": page }),
            200,
            &json!({ "stash": { "id": page, "name": name, "type": "UniqueStash",
                                "items": [item(&format!("i-{page}"), "Kaom's Heart", "Glorious Plate", "Unique", json!({}))] } }),
            at,
        )
        .unwrap();
    }
    let a = asked(&s, "pc", "rarity=unique");
    let places: Vec<(String, Value, Value)> = a["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["place"]["name"].clone(),
                r["place"]["parent"]["name"].clone(),
            )
        })
        .collect();
    assert_eq!(
        places,
        [
            ("i-p1".to_string(), Value::Null, json!("~price 1 chaos")),
            ("i-p2".to_string(), Value::Null, json!("~price 1 chaos")),
            ("i-p3".to_string(), json!("Rings"), json!("~price 1 chaos")),
            ("i-q1".to_string(), json!("Belts"), Value::Null),
        ]
    );
    // the tab named by the mark alone is named by its id alike as the
    // scope's oldest fetch and as a row's parent (else the parent's name
    // keeps the mark)
    assert_eq!(
        a["scope"]["oldest_fetch_location"],
        json!({ "kind": "stash", "id": "u2", "name": null, "realm": "pc", "league": "Standard" }),
        "{}",
        a["scope"]
    );
    // the scope's and the total's newest fetch name that page as the
    // row's place does: by its id, no name (else the scope
    // keeps the mark as the name); the raw name still decides
    // `tab.remove_only` (C117, pinned by its field test)
    for at in ["scope", "total"] {
        assert_eq!(
            a[at]["newest_fetch_location"],
            json!({ "kind": "stash", "id": "p2", "name": null, "realm": "pc", "league": "Standard" }),
            "{at}: {}",
            a[at]
        );
    }
}

/// MCP fault 4: a tab and a character fetched in one second, the scope
/// named the tab as its newest fetch and the total the character, one tie
/// broken two ways. A span's tie is broken by the store's order of
/// locations on every block, whatever order the facts arrived or the
/// matches were met in.
#[test]
fn mcp4_a_tie_in_the_fetch_span_names_one_location_on_every_block() {
    for character_first in [false, true] {
        let mut s = store();
        list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Dump")]), 10);
        list_characters(
            &mut s,
            "pc",
            json!([{ "id": "c1", "name": "Witch", "league": "Standard" }]),
            10,
        );
        let tab_fetch = |s: &mut FactsWriter| {
            fetch_tab(
                s,
                "pc",
                "Standard",
                "t1",
                "Dump",
                vec![ring("r1", "Rare", json!({ "ilvl": 10 }))],
                50,
            );
        };
        let character_fetch = |s: &mut FactsWriter| {
            fetch_character(
                s,
                "pc",
                json!({ "id": "c1", "name": "Witch", "league": "Standard",
                        "equipment": [ring("r2", "Rare", json!({ "ilvl": 20 }))] }),
                50,
            );
        };
        if character_first {
            character_fetch(&mut s);
            tab_fetch(&mut s);
        } else {
            tab_fetch(&mut s);
            character_fetch(&mut s);
        }
        for desc in [false, true] {
            let a = view(
                &s,
                "pc",
                "rarity=rare",
                json!({ "rows": { "sort": "ilvl", "desc": desc } }),
            );
            assert_eq!(a["total"]["places"], 2);
            for end in ["oldest_fetch_location", "newest_fetch_location"] {
                assert_eq!(
                    a["scope"][end], a["total"][end],
                    "{end}, desc {desc}, character first {character_first}"
                );
            }
        }
    }
    let d = serde_json::to_value(describe(&["all".to_string()]).unwrap()).unwrap();
    assert!(
        d.to_string()
            .contains("the first in the store's order on a tie"),
        "the gloss of the two location fields says how a tie is broken"
    );
}

/// "Where do I pick it up" needed the item's cell, which agents found
/// only in the stored body. The place carries GGG's cell for an item in a
/// tab or a character's inventory; a worn item's place is its slot, and
/// has none.
#[test]
fn an_items_place_says_which_cell_it_sits_in() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("d1", "Dump")]), 10);
    let mut ring = item("r1", "Doom Loop", "Iron Ring", "Rare", json!({}));
    ring["x"] = json!(6);
    ring["y"] = json!(7);
    fetch_tab(&mut s, "pc", "Standard", "d1", "Dump", vec![ring], 20);
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    let mut bag = item("bag", "Grim Clasp", "Leather Belt", "Rare", json!({}));
    bag["x"] = json!(2);
    bag["y"] = json!(3);
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard",
                "equipment": [item("worn", "Storm Band", "Iron Ring", "Rare", json!({}))],
                "inventory": [bag] }),
        31,
    );
    let a = asked(&s, "pc", "rarity=rare");
    let mut cells: Vec<(String, Value)> = a["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["place"]["cell"].clone(),
            )
        })
        .collect();
    cells.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        cells,
        [
            ("bag".to_string(), json!({ "x": 2, "y": 3 })),
            ("r1".to_string(), json!({ "x": 6, "y": 7 })),
            ("worn".to_string(), Value::Null),
        ]
    );
}

/// C118 (an answer's ages; retired, its reason is this comment): an
/// answer says how old its subject and each row are, and what kind of
/// place it could not see. A row carries its location's fetch age beside
/// `place` (C53, output levels). The subject, the set asked about, has its
/// places' oldest and newest fetch with their locations and when its
/// lists were seen, named for the set. A wider scope's ages stand apart in
/// the JSON. The scope line says the never fetched by tab type, the
/// largest named and the rest counted, and points at the list that
/// exists. The scope's age, read alone, passes for the matches', and a
/// place without its age leaves "how old is it" a second call. This file holds a row's place and `show`'s carrying
/// the fetch (this test) and the never fetched by type (the next); the
/// subject's span and the scope's oldest kept apart from it are
/// `answer.rs`'s; the scope line, its pointer at `tabs` and a row's age in
/// words are the CLI's `tests/seat_faults.rs`.
///
/// "Where do I pick it up" needed how old the place is, and a row said
/// the place alone: the age was in `show`'s `last_seen` or `tabs`'s
/// column, never beside the place. The place carries when its
/// location was last fetched — a tab's, a page's own and never its tab's,
/// a character's for every item it holds.
#[test]
fn an_items_place_says_when_its_location_was_fetched() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("d1", "Dump"), { "id": "u1", "name": "Uniques", "type": "UniqueStash" }]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![item("r1", "Doom Loop", "Iron Ring", "Rare", json!({}))],
        20,
    );
    let sub = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "u1".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &sub(None),
        &json!({ "id": "u1" }),
        200,
        &json!({ "stash": { "id": "u1", "name": "Uniques", "type": "UniqueStash", "items": [],
                            "children": [{ "id": "p1", "name": "Rings", "type": "UniqueStash" }] } }),
        25,
    )
    .unwrap();
    s.record(
        &sub(Some("p1")),
        &json!({ "id": "u1", "sub": "p1" }),
        200,
        &json!({ "stash": { "id": "p1", "name": "Rings", "type": "UniqueStash",
                            "items": [item("u-p1", "Kaom's Heart", "Glorious Plate", "Unique", json!({}))] } }),
        40,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard",
                "equipment": [item("worn", "Storm Band", "Iron Ring", "Rare", json!({}))],
                "inventory": [item("bag", "Grim Clasp", "Leather Belt", "Rare", json!({}))] }),
        31,
    );
    let a = asked(&s, "pc", "");
    let mut ages: Vec<(String, Value)> = a["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["place"]["fetched_at"].clone(),
            )
        })
        .collect();
    ages.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        ages,
        [
            ("bag".to_string(), json!(31)),
            ("r1".to_string(), json!(20)),
            ("u-p1".to_string(), json!(40)),
            ("worn".to_string(), json!(31)),
        ]
    );
    // `show` places an item as a row does
    let shown = serde_json::to_value(show(&s, "u-p1", false).unwrap()).unwrap();
    assert_eq!(shown["place"]["fetched_at"], 40, "{shown}");
}

/// A map search was given the same flat "2940 locations were never
/// fetched" as a ring search, over a map tab 61 of 2,550 fetched, and no
/// reader could size what a "you have none" left out. C118: the scope
/// counts the never fetched by type, as `tabs` counts a type, the most
/// never fetched first, a character's type `character`, folders apart.
#[test]
fn the_scope_says_the_never_fetched_by_tab_type() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "f1", "name": "Folder", "type": "Folder" },
               { "id": "m1", "name": "Maps", "type": "MapStash", "parent": "f1" },
               tab("d1", "Dump"), tab("d2", "Never")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![item("r1", "Doom Loop", "Iron Ring", "Rare", json!({}))],
        20,
    );
    let sub = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "m1".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &sub(None),
        &json!({ "id": "m1" }),
        200,
        &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                            "children": [{ "id": "p1", "name": "1", "type": "MapStash" },
                                         { "id": "p2", "name": "2", "type": "MapStash" },
                                         { "id": "p3", "name": "3", "type": "MapStash" }] } }),
        21,
    )
    .unwrap();
    s.record(
        &sub(Some("p1")),
        &json!({ "id": "m1", "sub": "p1" }),
        200,
        &json!({ "stash": { "id": "p1", "name": "1", "type": "MapStash",
                            "items": [item("map", "", "Strand Map", "Normal", json!({}))] } }),
        22,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    let a = asked(&s, "pc", "");
    assert_eq!(a["scope"]["never_fetched"], 4, "{}", a["scope"]);
    assert_eq!(
        a["scope"]["never_fetched_by_type"],
        json!([
            { "type": "MapStash", "tabs": 4, "fetched": 2, "never": 2, "items": 1 },
            { "type": "PremiumStash", "tabs": 2, "fetched": 1, "never": 1, "items": 1 },
            { "type": "character", "tabs": 1, "fetched": 0, "never": 1, "items": 0 },
        ])
    );
    // the leagues a tab never fetched sits in, a character's apart
    assert_eq!(a["scope"]["never_fetched_leagues"], json!(["Standard"]));
}

/// Agents asking "would a buyer see it" inferred whether a tab is public
/// from `has:priced` and `price show` at four calls a task while the
/// store held GGG's flag. C117: GGG's facts about a tab are fields —
/// `tab.public` (the listing's `metadata.public`; a substash's is its
/// tab's; an item on a character lacks it), `tab.remove_only` (the mark
/// GGG ends the name with, N47) — and so is `price.side`, the side that
/// set the effective price; each is listed in `describe fields` in plain
/// words, and none says what the site would list. That is `site`, the
/// plan's rule's answer: `search` or `none`, undecided with its reason
/// where the rule is (here a stack of a class the site was never read on,
/// and a substash), and lacked by a removed item, which a row and a count
/// under membership `all` tell apart from the value `none`.
#[test]
fn ggg_s_facts_about_a_tab_and_a_prices_side_are_fields() {
    use acquisition_plan::price::{Buyout, Price, PriceTarget, set_buyout};
    use acquisition_plan::site::Undecided;
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([
            { "id": "s1", "name": "Sale", "type": "PremiumStash", "metadata": { "public": true } },
            { "id": "d1", "name": "Dump (Remove-only)", "type": "PremiumStash" },
            { "id": "u1", "name": "Uniques (Remove-only)", "type": "UniqueStash",
              "metadata": { "public": true } },
        ]),
        10,
    );
    let ring = |id: &str, more: Value| item(id, "Loop", "Iron Ring", "Rare", more);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "s1",
        "Sale",
        vec![
            ring("noted", json!({ "note": "~price 5 chaos" })),
            ring("plain", json!({})),
            ring("gone", json!({})),
        ],
        19,
    );
    // a stack of divination cards, a class the site's item search was
    // never read on; and `gone`, taken out since
    let pile = item(
        "pile",
        "",
        "A Chilling Wind",
        "Normal",
        json!({ "stackSize": 3, "maxStackSize": 6 }),
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "s1",
        "Sale",
        vec![
            ring("noted", json!({ "note": "~price 5 chaos" })),
            ring("plain", json!({})),
            pile,
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump (Remove-only)",
        vec![ring("rowed", json!({}))],
        21,
    );
    let sub = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "u1".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &sub(None),
        &json!({ "id": "u1" }),
        200,
        &json!({ "stash": { "id": "u1", "name": "Uniques (Remove-only)", "type": "UniqueStash",
                            "items": [],
                            "children": [{ "id": "p1", "name": " (Remove-only)", "type": "UniqueStash" }] } }),
        25,
    )
    .unwrap();
    s.record(
        &sub(Some("p1")),
        &json!({ "id": "u1", "sub": "p1" }),
        200,
        &json!({ "stash": { "id": "p1", "name": " (Remove-only)", "type": "UniqueStash",
                            "items": [item("paged", "Kaom's Heart", "Glorious Plate", "Unique", json!({}))] } }),
        26,
    )
    .unwrap();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard",
                "equipment": [ring("worn", json!({}))], "inventory": [] }),
        31,
    );
    let mut intent = common::intent(&s);
    let target: PriceTarget = "item/rowed".parse().unwrap();
    let twelve = Buyout::Exact(Price {
        amount: "12".parse().unwrap(),
        currency: "chaos".into(),
    });
    set_buyout(
        &mut intent,
        &target,
        &twelve,
        None,
        &acquisition_store::Provenance::via("test"),
    )
    .unwrap();
    let corpus = load_with(&s, &intent, Some("pc"));
    let found = |text: &str| -> BTreeSet<String> {
        ids(&as_json(&ask(&corpus, text).unwrap()))
            .into_iter()
            .collect()
    };
    // public is the listing's flag, a substash's its tab's; a character's
    // item lacks it, never false (C93)
    assert_eq!(
        found("tab.public=true"),
        set(&["noted", "paged", "pile", "plain"])
    );
    assert_eq!(found("tab.public=false"), set(&["rowed"]));
    assert_eq!(found("-has:tab.public"), set(&["worn"]));
    // the mark on the name, a substash's its tab's
    assert_eq!(found("tab.remove_only=true"), set(&["paged", "rowed"]));
    assert_eq!(
        found("tab.remove_only=false"),
        set(&["noted", "pile", "plain"])
    );
    assert_eq!(found("-has:tab.remove_only"), set(&["worn"]));
    // the side that set the price; no price, no side
    assert_eq!(found("price.side=game"), set(&["noted"]));
    assert_eq!(found("price.side=manual"), set(&["rowed"]));
    assert_eq!(
        found("-has:price.side"),
        set(&["paged", "pile", "plain", "worn"])
    );
    // a count by one: every item in a bucket, the character's under none
    let request: Request =
        serde_json::from_value(json!({ "view": { "counts": { "keys": ["tab.public"] } } }))
            .unwrap();
    let counted = as_json(&answer(&corpus, &request).unwrap());
    let table = &counted["view"]["counts"]["tables"][0];
    assert_eq!(bucket(table, "true")[0]["count"], 4, "{table}");
    assert_eq!(bucket(table, "false")[0]["count"], 1, "{table}");
    // a row shows the fact a term asked, as any closed field's value
    let a = as_json(&ask(&corpus, "tab.public=false").unwrap());
    assert_eq!(
        a["rows"][0]["matched"][0]["shows"],
        json!([{ "value": { "name": "tab.public", "value": "false" } }]),
        "{a}"
    );
    // each is listed in `describe fields`, in words that cite no record
    // and say nothing of the site
    let d = serde_json::to_value(describe(&["fields".to_string()]).unwrap()).unwrap();
    for name in ["tab.public", "tab.remove_only", "price.side"] {
        let entry = d["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["name"] == name)
            .unwrap_or_else(|| panic!("{name} is not in describe fields"));
        let what = entry["what"].as_str().unwrap();
        assert!(!what.contains("site"), "{name}: {what}");
        assert!(
            !what.contains("C1") && !what.contains("N4"),
            "{name}: {what}"
        );
    }

    // what the seller's item search shows: both items of the public tab,
    // the unpriced one among them; neither the private tab's priced item
    // nor the character's; the stack and the substash undecided
    assert_eq!(found("class=\"Divination Cards\""), set(&["pile"]));
    assert_eq!(found("site=search"), set(&["noted", "plain"]));
    assert_eq!(found("site=none"), set(&["rowed", "worn"]));
    assert_eq!(found("undecided(site)"), set(&["paged", "pile"]));
    // each example `describe` gives of it runs as printed; its words are
    // the golden `seat_faults/a_rows_text_says_what_the_site_shows`
    let d = serde_json::to_value(describe(&["site".to_string()]).unwrap()).unwrap();
    let entry = d["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == "site")
        .unwrap_or_else(|| panic!("site is not in describe: {d}"));
    let examples: Vec<(String, BTreeSet<String>)> = entry["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let text = e.as_str().unwrap();
            (text.to_string(), found(text))
        })
        .collect();
    assert_eq!(
        examples,
        [
            // shown, with no price a buyer can read
            ("site=search -has:priced", set(&["plain"])),
            // priced, and never shown
            ("site=none has:priced", set(&["rowed"])),
            ("undecided(site)", set(&["paged", "pile"])),
        ]
        .map(|(text, ids)| (text.to_string(), ids))
    );
    // `describe answer` says what a row carries of it
    let d = serde_json::to_value(describe(&["answer".to_string()]).unwrap()).unwrap();
    let rows = d.to_string();
    for said in [
        "`site`",
        "`site_undecided`",
        "never both",
        "neither on a removed item",
    ] {
        assert!(rows.contains(said), "{said}: {rows}");
    }
    // a term and a count's key, and no value a row carries
    let valued: Request =
        serde_json::from_value(json!({ "view": { "rows": { "values": ["site"] } } })).unwrap();
    let refused = answer(&corpus, &valued).unwrap_err().to_string();
    assert!(refused.contains("site"), "{refused}");
    // a row says it once: the value, or why it is undecided
    let rows = as_json(&ask(&corpus, "").unwrap());
    let row = |id: &str| -> Value {
        rows["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("no row {id} in {rows}"))
            .clone()
    };
    for (id, site) in [
        ("noted", "search"),
        ("plain", "search"),
        ("rowed", "none"),
        ("worn", "none"),
    ] {
        assert_eq!(row(id)["site"], site, "{id}");
        assert!(row(id).get("site_undecided").is_none(), "{id}");
    }
    for (id, why) in [("pile", Undecided::Stack), ("paged", Undecided::Substash)] {
        assert!(row(id).get("site").is_none(), "{id}");
        assert_eq!(row(id)["site_undecided"], why.reason(), "{id}");
    }
    // under membership `all`, the item taken out lacks it: a count keys
    // the value `none` and that absence apart, and each bucket's route
    // returns its members
    let all = common::all_of(&s);
    let request: Request = serde_json::from_value(json!({
        "scope": { "membership": "all" },
        "view": { "counts": { "keys": ["site"] } } }))
    .unwrap();
    let counted = as_json(&answer(&all, &request).unwrap());
    let table = &counted["view"]["counts"]["tables"][0];
    let apart = |which: &str| -> &Value {
        table["buckets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["bucket"] == which)
            .unwrap_or_else(|| panic!("no `{which}` bucket in {table}"))
    };
    assert_eq!(
        members(&all, bucket(table, "search")[0]),
        set(&["noted", "plain"])
    );
    assert_eq!(
        members(&all, bucket(table, "none")[0]),
        set(&["rowed", "worn"])
    );
    assert_eq!(members(&all, apart("undecided")), set(&["paged", "pile"]));
    assert_eq!(members(&all, apart("none")), set(&["gone"]));
    let removed = as_json(
        &answer(
            &all,
            &serde_json::from_value(json!({
                "scope": { "membership": "all" }, "query": { "text": "id:gone" } }))
            .unwrap(),
        )
        .unwrap(),
    );
    let gone = &removed["rows"][0];
    assert!(gone["removed_at"].is_number(), "{removed}");
    assert!(
        gone.get("site").is_none() && gone.get("site_undecided").is_none(),
        "{removed}"
    );
}

/// C117: a stack in a public tab whose class is not established is
/// undecided in `site` with one reason and one hint whatever the cause —
/// a base not a string or absent, a frame or a bestiary line not read, a
/// base the table lacks (its bestiary line read or not), a base under
/// several classes its frame picks none of or with no frame; for a base
/// the table lacks and one absent, `undecided(class)` beside it gives
/// the account of why. Each cause's own words are the class's tests.
#[test]
fn a_stack_whose_class_is_not_established_is_undecided_for_that_alone() {
    use acquisition_plan::site::Undecided;
    use acquisition_search::class::ClassGap;
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "s1", "name": "Sale", "type": "PremiumStash", "metadata": { "public": true } }]),
        10,
    );
    // a field given as null is left out of the body
    let stack = |id: &str, base: &str, more: Value| {
        let mut body = item(id, "", base, "Normal", more);
        body["stackSize"] = json!(3);
        body.as_object_mut().unwrap().retain(|_, v| !v.is_null());
        body
    };
    let open = vec![
        stack(
            "blank",
            "Scroll of Wisdom",
            json!({ "baseType": 5, "typeLine": 5 }),
        ),
        stack("bare", "Scroll of Wisdom", json!({ "baseType": null })),
        stack("framed", "Energy Blade", json!({ "frameTypeId": 5 })),
        stack("beastly", "A Chilling Wind", json!({ "descrText": 7 })),
        stack("unknown", "Made Up Shard", json!({})),
        stack("unknown_beast", "Made Up Shard", json!({ "descrText": 7 })),
        stack("several", "Energy Blade", json!({ "frameTypeId": "Quest" })),
        stack("frameless", "Energy Blade", json!({ "frameTypeId": null })),
    ];
    let all: Vec<String> = ids(&json!({ "rows": open }));
    fetch_tab(&mut s, "pc", "Standard", "s1", "Sale", open, 20);
    let (site, class) = (
        asked(&s, "pc", "undecided(site)"),
        asked(&s, "pc", "undecided(class)"),
    );
    assert_eq!(ids(&site), all);
    let why = |a: &Value, id: &str| -> Vec<Value> {
        let row = a["rows"].as_array().unwrap().iter().find(|r| r["id"] == id);
        let shows = row.unwrap()["matched"][0]["shows"].as_array().unwrap();
        shows
            .iter()
            .map(|shown| shown["undecided"].clone())
            .collect()
    };
    let one = (Undecided::StackClassUnread, SiteGap::StackClassUnread);
    let one = vec![(json!(one.0.reason()), json!(site_hint(one.1)))];
    for id in &all {
        let said = why(&site, id).into_iter();
        let said: Vec<_> = said
            .map(|w| (w["problem"].clone(), w["hint"].clone()))
            .collect();
        assert_eq!(said, one, "{id}");
    }
    // the class gives the account of why: a reference update for a base
    // the table lacks, a fresh body for one absent
    for (id, gap) in [
        ("unknown", ClassGap::NotInTable),
        ("bare", ClassGap::NoBase),
    ] {
        let said = &why(&class, id)[0];
        assert_eq!(
            (&said["unread"], &said["hint"]),
            (&json!(gap.unread()), &json!(gap.hint())),
            "{id}"
        );
    }
}

/// C117: a tab fetched before any listing of it was received has no
/// `public` to read, so it is not taken as not public, nor as public:
/// `tab.public` is undecided, saying the tab's listing was not received
/// and what a refresh of the stash list may supply, and `site` is
/// undecided with the same refresh, both from the one read of the
/// listing state. The ring's note would be the game's price were its tab
/// public, so its price is undecided by that, never a known absence; a
/// ring in a plain-named such tab under a hand row is priced by its row,
/// and its tab's flag is undecided all the same.
#[test]
fn a_tab_no_listing_was_received_for_is_neither_public_nor_private() {
    use acquisition_plan::price::{Buyout, Price, PriceTarget, set_buyout};
    use acquisition_search::PriceGap;
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "s1", "name": "Sale", "type": "PremiumStash", "metadata": { "public": true } }]),
        10,
    );
    let ring = |id: &str, more: Value| item(id, "Loop", "Iron Ring", "Rare", more);
    let noted = json!({ "note": "~price 5 chaos" });
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "s1",
        "Sale",
        vec![ring("shown", noted.clone())],
        20,
    );
    // fetched directly, never in a listing received
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "x1",
        "~price 4 chaos",
        vec![ring("unlisted", noted)],
        21,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "x2",
        "Plain",
        vec![ring("rowed", json!({}))],
        22,
    );
    let mut intent = common::intent(&s);
    let target: PriceTarget = "item/rowed".parse().unwrap();
    let three = Buyout::Exact(Price {
        amount: "3".parse().unwrap(),
        currency: "chaos".into(),
    });
    set_buyout(
        &mut intent,
        &target,
        &three,
        None,
        &acquisition_store::Provenance::via("test"),
    )
    .unwrap();
    let corpus = load_with(&s, &intent, Some("pc"));
    let answered = |text: &str| as_json(&ask(&corpus, text).unwrap());
    let found = |text: &str| -> BTreeSet<String> { ids(&answered(text)).into_iter().collect() };
    assert_eq!(found("price.side=game"), set(&["shown"]));
    assert_eq!(found("price.side=manual"), set(&["rowed"]));
    assert_eq!(found("undecided(priced)"), set(&["unlisted"]));
    assert!(found("-has:priced").is_empty());
    assert_eq!(found("undecided(tab.public)"), set(&["rowed", "unlisted"]));
    assert!(found("-has:tab.public").is_empty());
    assert!(found("tab.public=false").is_empty());
    assert_eq!(found("site=search"), set(&["shown"]));
    assert!(found("site=none").is_empty());
    assert_eq!(found("undecided(site)"), set(&["rowed", "unlisted"]));
    // the reasons: the price's names the refresh that settles it
    let why = |text: &str, id: &str| -> Value {
        let open = answered(text);
        let row = open["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("{id}: {open}"))
            .clone();
        row["matched"][0]["shows"][0]["undecided"].clone()
    };
    let price = why("undecided(priced)", "unlisted");
    assert_eq!(
        (&price["unread"], &price["hint"]),
        (
            &json!(PriceGap::Visibility.unread()),
            &json!(PriceGap::Visibility.hint())
        ),
        "{price}"
    );
    let problem = price["problem"].as_str().unwrap();
    assert!(
        problem.contains("no listing of the tab was received"),
        "{problem}"
    );
    for id in ["unlisted", "rowed"] {
        let public = why("undecided(tab.public)", id);
        assert_eq!(public["unread"], "whether the tab is public", "{public}");
        assert_eq!(public["hint"], PriceGap::Visibility.hint(), "{public}");
        let problem = public["problem"].as_str().unwrap();
        assert!(
            problem.contains("no listing of the tab was received"),
            "{problem}"
        );
    }
    let site = why("undecided(site)", "unlisted");
    assert_eq!(site["hint"], site_hint(SiteGap::Uncovered), "{site}");
}

/// C117: a listing that arrives for a tab fetched before it settles
/// whether the tab is public and no more: a stack of divination cards
/// there is undecided as uncovered, and after a listing says the tab is
/// public, undecided still, now for the stack's own reason.
#[test]
fn a_listing_received_later_settles_the_flag_and_no_more() {
    use acquisition_plan::site::Undecided;
    let mut s = store();
    let stack = json!({ "stackSize": 3, "maxStackSize": 6 });
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "x1",
        "Cards",
        vec![item("pile", "", "A Chilling Wind", "Normal", stack)],
        20,
    );
    let why = |s: &FactsWriter| -> Value {
        let open = asked(s, "pc", "undecided(site)");
        assert_eq!(ids(&open), ["pile"], "{open}");
        open["rows"][0]["matched"][0]["shows"][0]["undecided"].clone()
    };
    let before = why(&s);
    assert_eq!(before["hint"], site_hint(SiteGap::Uncovered), "{before}");
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "x1", "name": "Cards", "type": "PremiumStash", "metadata": { "public": true } }]),
        30,
    );
    assert_eq!(ids(&asked(&s, "pc", "tab.public=true")), ["pile"]);
    let after = why(&s);
    assert_eq!(after["problem"], Undecided::Stack.reason(), "{after}");
    assert_eq!(after["hint"], site_hint(SiteGap::Stack), "{after}");
}

/// A row sorted by a total named one line (`total_ele_res: 32` beside the
/// crafted fire line alone), so an agent could not see whether anything
/// else counted. A sort's `shows` keeps every line that contributed: here
/// three, a hybrid line among them, whose value is the total's weight
/// times its number — the total 105 is 43 + 36 + 2 × 13. An item with one
/// contributing line shows that one.
#[test]
fn a_row_sorted_by_a_total_shows_every_line_that_contributed() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("d1", "Dump")]), 10);
    let res = |lines: &[&str]| json!({ "explicitMods": lines });
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "d1",
        "Dump",
        vec![
            ring(
                "three",
                "Rare",
                res(&[
                    "+43% to Fire Resistance",
                    "+36% to Lightning Resistance",
                    "+13% to Fire and Cold Resistances",
                    "+50 to maximum Life",
                ]),
            ),
            ring("one", "Rare", res(&["+32% to Fire Resistance"])),
        ],
        20,
    );
    let a = view(
        &s,
        "pc",
        "",
        json!({ "rows": { "sort": "pseudo.total_ele_res", "desc": true } }),
    );
    let rows = a["rows"].as_array().unwrap();
    let shown = |row: &Value| -> Vec<String> {
        sort_value(row)["shows"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["line"]["text"].as_str().map(str::to_string))
            .collect()
    };
    assert_eq!(rows[0]["id"], "three");
    assert_eq!(sort_value(&rows[0])["value"], 105, "{}", rows[0]);
    assert_eq!(
        shown(&rows[0]),
        [
            "+43% to Fire Resistance",
            "+36% to Lightning Resistance",
            "+13% to Fire and Cold Resistances",
        ],
        "{}",
        rows[0]
    );
    assert_eq!(sort_value(&rows[1])["value"], 32, "{}", rows[1]);
    assert_eq!(shown(&rows[1]), ["+32% to Fire Resistance"]);
}

/// A flag GGG has added to an item and to its mods (N63) can be asked for
/// as an answer prints it, of each.
#[test]
fn a_forgemarked_item_and_its_line_are_each_found_by_the_flag() {
    let (corpus, _) = generated::fixture(vec![
        json!({ "forgemarked": true, "explicitMods": [
            { "description": "+30 to maximum Life", "flags": { "fractured": true, "forgemarked": true } } ] }),
        json!({ "explicitMods": [
            { "description": "+30 to maximum Life", "flags": { "fractured": true } } ] }),
    ]);
    for text in [
        "is:forgemarked",
        "line(\"# to maximum Life\" is:forgemarked)",
    ] {
        assert_eq!(
            ids(&as_json(&ask(&corpus, text).unwrap())),
            ["i0"],
            "{text}"
        );
    }
    for flag in ["breach", "forgemark"] {
        let none = as_json(&ask(&corpus, &format!("line(is:{flag})")).unwrap());
        assert!(ids(&none).is_empty(), "{flag}");
    }
}
