//! The crate's boundary (C122): a request in, an answer out, as JSON. The
//! worked example whole (`answer.rs`), every count as printed there and
//! worked by hand; the route property; invariants 2 and 6 of the surface;
//! C93's composition; C92's sort scalar; C96's scope; C98's basis at the
//! answer's boundary.
//!
//! C91 (one typed tree; retired, its rule and reason at `language.rs`):
//! this file holds the tree as evaluated — and, or, not and
//! at-least-N-of with both bounds composed over an undecided term (C93's
//! test) — and the canonical query each answer prints back (the worked
//! example's).

use crate::common;

use acquisition_search::answer::{Membership, Request, ScopePlace};
use acquisition_search::{Corpus, Realm};
use acquisition_store::{FactsWriter, Store};
use common::answer;
use common::*;
use serde_json::{Value, json};

const LIFE: &str = "+# to maximum Life";

fn counts(term: &Value) -> [u64; 4] {
    ["matched", "failed", "lacked", "undecided"].map(|k| term[k]["count"].as_u64().unwrap())
}

/// Run a count's route as the request it is.
fn follow(corpus: &Corpus, count: &Value) -> Vec<String> {
    let request = serde_json::from_value(count["request"].clone()).unwrap();
    let routed = as_json(&answer(corpus, &request).unwrap());
    assert_eq!(
        routed["total"]["matched"], count["count"],
        "{}",
        count["request"]
    );
    assert_eq!(count["denominator"], "scope");
    ids(&routed)
}

#[test]
fn c100_the_worked_example_whole_counts_as_printed_there() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let a = as_json(&ask(&corpus, WORKED).unwrap());

    // the canonical query, as text and as tree (C104)
    assert_eq!(
        a["query"]["text"],
        r##"league=Standard class=Rings rarity=rare line("# to maximum Life" arg1>=90) pseudo.total_res>=60"##
    );
    assert!(a["query"]["tree"]["all"].is_array());

    // the scope says what was searched (C96), the basis what it was read at (C98)
    let scope = &a["scope"];
    assert_eq!(scope["account"], json!({ "uuid": "u-1", "name": "A" }));
    assert_eq!(
        (&scope["realm"], &scope["membership"]),
        (&json!("pc"), &json!("live"))
    );
    assert_eq!(
        (&scope["items"], &scope["fetched"], &scope["never_fetched"]),
        (&json!(7), &json!(2), &json!(1))
    );
    assert_eq!(
        (
            &scope["oldest_fetch"],
            &scope["newest_fetch"],
            &scope["list_seen"]
        ),
        (&json!(20), &json!(30), &json!(10))
    );
    // each names the location it is the fetch of
    assert_eq!(
        (
            &scope["oldest_fetch_location"]["kind"],
            &scope["oldest_fetch_location"]["league"]
        ),
        (&json!("stash"), &json!("Standard"))
    );
    assert_ne!(
        scope["oldest_fetch_location"]["id"],
        scope["newest_fetch_location"]["id"]
    );
    assert_eq!(scope["leagues"], json!(["Standard"]));
    assert_eq!(a["basis"]["account"], "u-1");
    assert_eq!(
        a["basis"]["snapshot"]["response"],
        s.revision().unwrap().response
    );
    assert_eq!(
        (&a["basis"]["classes"], &a["basis"]["totals"]),
        (&json!(1), &json!(6))
    );

    // each term over the seven, independently (C93)
    let terms = a["terms"].as_array().unwrap();
    let paths: Vec<&str> = terms.iter().map(|t| t["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["0", "1", "2", "3", "4"]);
    assert_eq!(counts(&terms[0]), [7, 0, 0, 0]);
    assert_eq!(counts(&terms[1]), [6, 0, 0, 1]); // r5's base is in no class table
    assert_eq!(counts(&terms[2]), [6, 1, 0, 0]); // r4 is magic
    // r2 holds 20 and 75: failed, and the one that reaches 90 only
    // together; r7 has no life line; r6's explicit 95 is a witness
    assert_eq!(counts(&terms[3]), [5, 1, 1, 0]);
    assert_eq!(terms[3]["together"]["count"], 1);
    assert_eq!(
        (
            &terms[3]["together"]["slot"],
            &terms[3]["together"]["bound"]
        ),
        (&json!("arg1"), &json!(90))
    );
    // r3 totals 55; r6's total is an incomplete subtotal
    assert_eq!(counts(&terms[4]), [5, 1, 0, 1]);
    assert!(
        terms[0].get("together").is_none(),
        "not applicable is absent, never zero"
    );

    // r1; r5 and r6 are undecided at the root and are no match (C93), and
    // the answer says why by reason, each with its example, and what
    // might help — hints, never guarantees (V8)
    assert_eq!(a["total"]["matched"], 1);
    assert_eq!(a["total"]["undecided"]["count"], 2);
    assert_eq!(ids(&a), ["r1"]);
    let why = &a["total"]["undecided_reasons"][0];
    assert_eq!(why["example"]["id"], "r5");
    assert_eq!(why["unread"], "the class: base not in the table");
    assert!(
        why["hint"]
            .as_str()
            .unwrap()
            .contains("a refresh will not help; a reference update may")
    );
    let why = &a["total"]["undecided_reasons"][1];
    assert_eq!(why["example"]["id"], "r6");
    assert_eq!(why["unread"], "implicit lines");
    assert!(why["hint"].as_str().unwrap().contains("may help"));

    // a row: the header, the place by name and id, the lines the query touched
    let r1 = &a["rows"][0];
    assert_eq!(
        (&r1["id"], &r1["base"], &r1["rarity"]),
        (&json!("r1"), &json!("Two-Stone Ring"), &json!("Rare"))
    );
    assert_eq!(r1["place"]["league"], "Standard");
    assert_eq!(
        (&r1["place"]["name"], &r1["place"]["id"]),
        (&json!("Rings"), &json!("t1"))
    );
    let shows: Vec<&Value> = r1["matched"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["shows"].as_array().unwrap())
        .collect();
    assert!(
        shows
            .contains(&&json!({ "line": { "source": "explicit", "text": "+95 to maximum Life" } }))
    );
    assert!(shows.contains(&&json!({ "value": { "name": "pseudo.total_res", "value": 65 } })));
    assert!(a.get("zero").is_none());

    // the routes the example names, by their members
    assert_eq!(follow(&corpus, &terms[3]["failed"]), ["r2"]);
    assert_eq!(
        terms[3]["failed"]["request"]["query"]["text"],
        r##"line("# to maximum Life") -line("# to maximum Life" arg1>=90)"##
    );
    assert_eq!(follow(&corpus, &terms[3]["together"]), ["r2"]);
    assert_eq!(follow(&corpus, &terms[3]["lacked"]), ["r7"]);
    assert_eq!(follow(&corpus, &terms[1]["undecided"]), ["r5"]);
    assert_eq!(follow(&corpus, &terms[4]["undecided"]), ["r6"]);
    assert_eq!(follow(&corpus, &a["total"]["undecided"]), ["r5", "r6"]);
    // the basis is stated once, on the answer (B3)
    assert!(terms[3]["failed"].get("counted_at").is_none());
}

/// Invariant 4, and rule 5 of the crate: every count an answer shows has a
/// route, the route is a request this build runs, and it returns exactly
/// the members counted — per term the four routes are disjoint and cover
/// the scope.
#[test]
fn the_route_property_every_count_routes_to_exactly_its_members() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    for text in [
        WORKED,
        "",
        r##"rarity=rare or "+# to maximum Life">=100"##,
        r##"-rarity=magic -line("# to maximum Life" arg1>=90)"##,
        r##"holds(rarity=rare, "+# to maximum Life">=95, sum("+#% to Fire Resistance")>=65)>=2"##,
        r##"undecided(sum("+#% to Fire Resistance")>=60) or tab:dump"##,
        r##"undecided(pseudo.total_res) or (pseudo.total_fire_res=..60 -pseudo.total_res>=65)"##,
        r##"line(template:life source=implicit) name:r2 has:note -has:ilvl is:identified "two-stone""##,
        r##"line("# to maximum Life" (arg1>=100 or arg1<=20))"##,
        r##"character:mover league:hard ilvl=80..86 id:t2 true() false()"##,
        // comparisons nested where a selector by syntax would lose them
        r##"line(template:life (source=explicit arg1>=90))"##,
        r##"line((template:life arg1>=96) or (template:resistance arg1>=65))"##,
        r##"line(template:life -(arg1>=90 source=implicit))"##,
    ] {
        let a = as_json(&ask(&corpus, text).unwrap());
        for term in a["terms"].as_array().unwrap() {
            let mut all: Vec<String> = Vec::new();
            for kind in ["matched", "failed", "lacked", "undecided"] {
                let count = &term[kind];
                if count["count"] == 0 {
                    assert!(count.get("request").is_none());
                    continue;
                }
                all.extend(follow(&corpus, count));
            }
            all.sort();
            let whole: Vec<String> = ["r1", "r2", "r3", "r4", "r5", "r6", "r7"]
                .map(String::from)
                .to_vec();
            assert_eq!(
                all, whole,
                "`{}` in `{text}`: its four routes partition the scope",
                term["term"]
            );
            if term["together"]["count"].as_u64().is_some_and(|n| n > 0) {
                follow(&corpus, &term["together"]);
            }
        }
        if a["total"]["undecided"]["count"] != 0 {
            follow(&corpus, &a["total"]["undecided"]);
        }
        // every command an answer would print is one the parser takes
        let text = a["query"]["text"].as_str().unwrap();
        assert_eq!(as_json(&ask(&corpus, text).unwrap())["query"]["text"], text);
    }
}

/// Invariant 2: a `:` or `~` selector prints back as authored, with what
/// it resolved to beside it.
#[test]
fn invariant_2_a_selector_is_printed_as_authored_with_its_binding_beside_it() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let a = as_json(
        &ask(
            &corpus,
            r##"base:ring line(template~"resist" arg1>=60) rarity:ra"##,
        )
        .unwrap(),
    );
    assert_eq!(
        a["query"]["text"],
        r##"base:ring line(template~"resist" arg1>=60) rarity:ra"##
    );
    let terms = a["terms"].as_array().unwrap();
    assert_eq!(
        terms[0]["resolved"],
        json!({ "of": "base", "values": [{ "value": "Two-Stone Ring", "items": 6 }, { "value": "Mystery Ring", "items": 1 }], "more": 0 })
    );
    assert_eq!(
        terms[1]["resolved"],
        json!({ "of": "template", "values": [{ "value": "#% to Fire Resistance", "items": 7 }], "more": 0 })
    );
    // `ra` picks `rare` among the legal values and no other
    assert_eq!(
        terms[2]["resolved"]["values"],
        json!([{ "value": "Rare", "items": 6 }])
    );
    // an exact selector resolves to nothing but itself
    let a = as_json(&ask(&corpus, "base=\"Two-Stone Ring\"").unwrap());
    assert!(a["terms"][0].get("resolved").is_none());
}

/// Invariant 6: search is a pure read — every table of the facts file is
/// the same before and after.
#[test]
fn invariant_6_a_search_writes_nothing() {
    fn dump(path: &std::path::Path) -> Vec<String> {
        let conn = rusqlite::Connection::open(path).unwrap();
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        let mut out = Vec::new();
        for table in tables {
            let mut stmt = conn.prepare(&format!("SELECT * FROM \"{table}\"")).unwrap();
            let n = stmt.column_count();
            let mut rows = stmt.query([]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                let cells: Vec<String> = (0..n)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect();
                out.push(format!("{table}: {}", cells.join(" | ")));
            }
        }
        out
    }
    let dir = tempfile::tempdir().unwrap();
    let s = worked_in(&dir);
    let path = s.path().to_path_buf();
    let before = dump(&path);
    assert!(before.len() > 10);
    let corpus = load(&s, None);
    for text in [WORKED, "", r##"name="nothing here""##] {
        ask(&corpus, text).unwrap();
    }
    common::show(&s, "r1", true).unwrap();
    assert_eq!(dump(&path), before);
}

/// C93 (absent versus undecided; retired, its rule and reason at
/// `unread.rs`): composition over an undecided term, asked of r6, whose
/// sum is an incomplete subtotal. The worked example above holds the four
/// counts per atomic term, only the terms that needed what was unread
/// left undecided, and the items undecided at the root no match, counted
/// apart with their reasons.
#[test]
fn c93_undecided_composes_and_is_never_a_match() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let open = r##"sum("+#% to Fire Resistance")>=60"##;
    let of_r6 = |text: &str| {
        let a = as_json(&ask(&corpus, &format!("id:r6 ({text})")).unwrap());
        (
            a["total"]["matched"].as_u64().unwrap(),
            a["total"]["undecided"]["count"].as_u64().unwrap(),
        )
    };
    assert_eq!(of_r6(&format!("{open} rarity=rare")), (0, 1));
    assert_eq!(
        of_r6(&format!("{open} or rarity=rare")),
        (1, 0),
        "true or undecided is true"
    );
    assert_eq!(
        of_r6(&format!("{open} rarity=magic")),
        (0, 0),
        "false and undecided is false"
    );
    assert_eq!(
        of_r6(&format!("-{open} rarity=rare")),
        (0, 1),
        "not undecided is undecided"
    );
    // one sure, one open: the count is in [1, 2]
    assert_eq!(of_r6(&format!("holds(rarity=rare, {open})>=1")), (1, 0));
    assert_eq!(of_r6(&format!("holds(rarity=rare, {open})>=2")), (0, 1));
    assert_eq!(of_r6(&format!("holds(rarity=rare, {open})<=1")), (0, 1));
    assert_eq!(of_r6(&format!("holds(rarity=magic, {open})>=2")), (0, 0));
    // asked for by name it is decided, and known absence does not satisfy it
    assert_eq!(of_r6(&format!("undecided({open}) rarity=rare")), (1, 0));
    assert_eq!(of_r6("undecided(name) or undecided(league)"), (0, 0));
    // a readable line is a witness; a readable miss beside an unread array is not
    assert_eq!(of_r6(r##""+# to maximum Life">=90 rarity=rare"##), (1, 0));
    assert_eq!(of_r6(r##""+# to maximum Life">=96 rarity=rare"##), (0, 1));
    // the group's own source rules the unread array out
    assert_eq!(
        of_r6(r##"line("# to maximum Life" source=explicit arg1>=96) or rarity=magic"##),
        (0, 0)
    );
    // a phrase: a hit in what is readable matches; no hit is undecided
    assert_eq!(of_r6(r##""maximum life" rarity=rare"##), (1, 0));
    assert_eq!(of_r6(r##""chaos" rarity=rare"##), (0, 1));
}

/// C92 (one occurrence bound; retired, its reason is this comment): a
/// comparison on a line binds one occurrence, and the item's total is
/// asked for by name: `sum` of the line, or a named total (C94, named
/// totals), is the item's sum. Conditions on one line are one term and
/// hold on one occurrence. Only a ranged line (`# to #`) names its
/// numbers `low` and `high` and admits `avg`; a comparison, sort or sum
/// naming no slot on a line with several is an error that lists them. A
/// row shows the line whole; an item with no qualifying line sorts last;
/// the answer counts the items whose lines reach a lower bound only
/// together. A sum is built from occurrences by a word, and an occurrence
/// cannot be recovered from a sum. This file holds the binding and the
/// sum (this test), the row's whole line and the sort (the next), and the
/// together count (the worked example's); the slot words are
/// `language.rs`'s corpus, and the slots a refusal lists
/// `seat_faults.rs`'s.
///
/// Here, r2's implicit 20 meets `source=implicit` and its explicit 75 meets
/// `arg1>=75`; no occurrence meets both, so the group fails, while the
/// two asked as two terms each hold. A sum's group selects the same way:
/// r2's implicit life sums to 20, never its explicit 75 beside it, and
/// the sum of the line is both, 95.
#[test]
fn c92_a_groups_conditions_hold_on_one_occurrence() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let of_r2 = |text: &str| {
        as_json(&ask(&corpus, &format!("id:r2 {text}")).unwrap())["total"]["matched"].clone()
    };
    assert_eq!(
        of_r2(r##"line("# to maximum Life" source=implicit arg1>=75)"##),
        0
    );
    assert_eq!(
        of_r2(r##"line("# to maximum Life" source=implicit) line("# to maximum Life" arg1>=75)"##),
        1
    );
    assert_eq!(
        of_r2(r##"line("# to maximum Life" source=implicit arg1>=20)"##),
        1
    );
    let implicit = r##"sum(line("# to maximum Life" source=implicit).arg1)"##;
    assert_eq!(of_r2(&format!("{implicit}=20")), 1);
    assert_eq!(of_r2(&format!("{implicit}>20")), 0);
    // the item's sum, asked for by its word, is every occurrence's
    assert_eq!(of_r2(r##"sum("# to maximum Life")=95"##), 1);
}

/// C92 — the sort scalar is the largest satisfying occurrence; an item
/// with none sorts last in either direction, its status shown.
#[test]
fn c92_the_sort_scalar_and_an_item_without_one_last_either_way() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let sorted = |desc: bool| {
        let request = serde_json::from_value(json!({
            "scope": { "realm": "pc" },
            "query": { "text": "rarity=rare" },
            "view": { "rows": { "sort": format!("line(\"{LIFE}\").arg1"), "desc": desc } },
        }))
        .unwrap();
        let a = as_json(&answer(&corpus, &request).unwrap());
        assert_eq!(
            a["view"]["rows"]["sort"],
            "line(\"# to maximum Life\").arg1"
        );
        let rows: Vec<(String, Value)> = a["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["id"].as_str().unwrap().to_string(), sort_value(r).clone()))
            .collect();
        rows
    };
    let down = sorted(true);
    let order: Vec<&str> = down.iter().map(|(id, _)| id.as_str()).collect();
    // r3 100; r1 and r5 95 in the corpus's order; r2's largest is 75; r6's
    // 95 is no largest while its implicit array is unread; r7 has none
    assert_eq!(order, ["r3", "r1", "r5", "r2", "r6", "r7"]);
    // a row says what it sorts by: the occurrence whose slot is the
    // largest, beside the number
    assert_eq!(down[3].1["value"], 75);
    assert_eq!(down[3].1["shows"][0]["line"]["text"], "+75 to maximum Life");
    assert_eq!(down[4].1["value"], 95);
    assert_eq!(down[4].1["status"], "incomplete");
    assert_eq!(down[5].1, json!({ "status": "no satisfying occurrence" }));
    let up = sorted(false);
    let order: Vec<&str> = up.iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(order, ["r2", "r1", "r5", "r3", "r6", "r7"]);

    // the limit counts what it leaves out, and says how to go on
    let request = serde_json::from_value(json!({ "view": { "rows": { "limit": 2 } } })).unwrap();
    let a = as_json(&answer(&corpus, &request).unwrap());
    let mut rows = a["view"]["rows"].clone();
    let next = rows.as_object_mut().unwrap().shift_remove("next").unwrap();
    assert_eq!(rows, json!({ "limit": 2, "returned": 2, "left_out": 5 }));
    assert_eq!(next["request"]["view"]["rows"]["after"], 2);
    assert_eq!(a["total"]["matched"], 7);
}

/// C188 (the game the characters state; retired, its rule and reason at
/// `acquisition-store/unit/tests/corpus.rs`) — the scope says the
/// tables' game as written and, for each realm of it the tables name,
/// the newest release its characters state: one entry under one realm,
/// one per such realm under all, none for a realm the tables do not
/// name (poe2) or whose characters state none. The one comparison says
/// which way each stands from the tables' release, and only a sentence
/// under all names its realm.
#[test]
fn c188_the_scope_says_the_tables_game_and_each_realms_characters() {
    use acquisition_search::answer::Apart;
    let mut s = worked();
    let tables = acquisition_search::class::table().unwrap().game();
    let (major, minor) = acquisition_store::release(tables).unwrap();
    let (ahead, behind) = (
        format!("{major}.{}.0b", minor + 1),
        format!("{major}.{}.1", minor - 1),
    );
    for (realm, version, at) in [
        ("pc", json!(ahead), 50),
        ("xbox", json!(behind), 51),
        ("poe2", json!("0.4.0"), 52),
        ("sony", Value::Null, 53),
    ] {
        let character = json!({ "id": format!("c-{realm}"), "name": format!("On{realm}"),
                                "metadata": { "version": version } });
        list_characters(&mut s, realm, json!([character.clone()]), at);
        fetch_character(&mut s, realm, character, at);
    }
    let game = |realm: &str, version: &str, at: i64| json!({ "realm": realm, "version": version, "fetched_at": at });
    // the entries without their ages, which the answer makes at its time
    let games = |a: &Value| {
        let mut games = a["scope"]["store_games"].clone();
        for game in games.as_array_mut().unwrap() {
            game.as_object_mut().unwrap().shift_remove("fetched_at_age");
        }
        games
    };
    let all = ask(&load(&s, Some("all")), "").unwrap();
    let a = as_json(&all);
    assert_eq!(a["scope"]["tables_game"], json!(tables));
    assert_eq!(
        games(&a),
        json!([game("pc", &ahead, 50), game("xbox", &behind, 51)])
    );
    let apart: Vec<(&str, Apart)> = all
        .scope
        .releases_apart()
        .into_iter()
        .map(|(g, apart)| (g.realm.as_str(), apart))
        .collect();
    assert_eq!(
        apart,
        [("pc", Apart::StoreAhead), ("xbox", Apart::StoreBehind)]
    );
    let words = all.scope.releases_words(60);
    assert!(
        words[0].starts_with("on pc: these tables read release "),
        "{words:?}"
    );
    assert!(words[1].starts_with("on xbox: "), "{words:?}");
    // its age in words beside its time, made when the answer is aged
    // (the helper's answer is aged at the clock; this one at 60)
    let aged = as_json(&all.clone().aged(60));
    assert_eq!(aged["scope"]["store_games"][1]["fetched_at_age"], "9s ago");

    let pc = ask(&load(&s, Some("pc")), "").unwrap();
    assert_eq!(games(&as_json(&pc)), json!([game("pc", &ahead, 50)]));
    let one = pc.scope.releases_words(60);
    assert_eq!(one.len(), 1);
    assert!(one[0].starts_with("these tables read release "), "{one:?}");
    for (realm, none) in [("poe2", json!([])), ("sony", json!([]))] {
        let a = as_json(&ask(&load(&s, Some(realm)), "").unwrap());
        assert_eq!(a["scope"]["store_games"], none, "{realm}");
    }
    // a realm at the tables' release is not apart
    fetch_character(
        &mut s,
        "xbox",
        json!({ "id": "c-xbox", "name": "Onxbox", "metadata": { "version": format!("{major}.{minor}.0") } }),
        54,
    );
    assert_eq!(
        ask(&load(&s, Some("xbox")), "")
            .unwrap()
            .scope
            .releases_apart()
            .len(),
        0
    );
}

/// C96 (the realm is the scope; retired, its reason is this comment):
/// place is terms, but the realm is the search's scope, never a term, and
/// a query never spans realms by default. League, tab, character and
/// container are terms; which realm a search runs over is stated outside
/// the conditions, printed back in every answer, and never hoisted from a
/// branch of the tree. Over a store holding more than one realm, a query
/// naming none is an error that lists them, and an explicit all-realms
/// scope exists. Within a realm the default is every league, live items.
/// The scope block says what was searched: items, realms, leagues,
/// locations never fetched, the oldest fetch. A template and a total mean
/// different things in two games (C58, realm above league). This test
/// holds the refusal and its list, `all`, a realm the store lacks, and
/// the realm a route carries; the worked example holds the scope block
/// and its default membership, `live` (what `live` holds is
/// `membership.rs`'s); the place terms, and the realm refused as a term,
/// are `language.rs`'s corpus; every league under one realm is
/// `counts.rs`'s.
///
/// Here, over a store holding more than one realm a search names one; all
/// is a scope of its own; a realm the store lacks is a valid scope of
/// nothing, and says so.
#[test]
fn c96_the_realm_is_the_scope_and_is_always_resolved() {
    let mut s = worked();
    // one realm held: none named resolves to it, and the answer prints it
    assert_eq!(load(&s, None).realm, Realm::One("pc".to_string()));
    list_tabs(&mut s, "xbox", "Standard", json!([tab("x1", "Box")]), 40);
    fetch_tab(
        &mut s,
        "xbox",
        "Standard",
        "x1",
        "Box",
        vec![ring("rx", "Rare", json!({}))],
        41,
    );
    let e = refused_as_fresh(
        Corpus::load(&s, &intent(&s), None).unwrap_err(),
        &s,
        &intent(&s),
        None,
        acquisition_search::answer::Membership::Live,
    );
    assert_eq!(e.to_json()["kind"], "realm_needed");
    // each realm in the request's words; the request each is, the
    // search's own refusal offers (`offers.rs`)
    assert!(
        e.to_string()
            .ends_with(" — realm pc · realm xbox · realm all"),
        "{e}"
    );
    let all = load(&s, Some("all"));
    let a = as_json(&ask(&all, "").unwrap());
    assert_eq!(
        (&a["scope"]["realm"], &a["total"]["matched"]),
        (&json!("all"), &json!(8))
    );
    assert_eq!(
        a["terms"],
        json!([]),
        "the empty query: every item in scope"
    );
    let pc = as_json(&ask(&load(&s, Some("pc")), "").unwrap());
    assert_eq!(
        (&pc["scope"]["items"], &pc["scope"]["fetched"]),
        (&json!(7), &json!(2))
    );
    // a route carries its realm resolved
    let xbox = as_json(&ask(&load(&s, Some("xbox")), "rarity=rare").unwrap());
    assert_eq!(
        xbox["terms"][0]["matched"]["request"]["scope"],
        json!({ "account": "u-1", "realm": "xbox", "membership": "live" })
    );
    let sony = as_json(&ask(&load(&s, Some("sony")), "").unwrap());
    assert_eq!(
        (&sony["scope"]["items"], &sony["scope"]["realm_not_held"]),
        (&json!(0), &json!(true))
    );
    assert_eq!(
        Realm::parse("ps4").unwrap_err().to_json()["kind"],
        "realm_unknown"
    );
    // a request naming another realm than the corpus holds is refused;
    // one naming another account is the door's (`Account::admits`, #479)
    let other = serde_json::from_value(json!({ "scope": { "realm": "pc" } })).unwrap();
    assert_eq!(
        answer(&all, &other).unwrap_err().to_json()["kind"],
        "realm_mismatch"
    );
}

/// #479: a request that names its account names it so in all its answer
/// hands on — every route, `next`, a continuation's start across a
/// changed basis, a realm-needed offer, the tabs pointer — and the answer
/// keeps the words as `scope.account.selector`: a door names the request
/// by the words that pick the account alone in its index, and the search
/// repeats them. One that names none has no such key, and what it hands
/// on names the account by its id.
#[test]
fn a_request_naming_its_account_is_named_so_in_all_it_hands_on() {
    let mut s = worked();
    let pc = load(&s, Some("pc"));
    let mut nexts = Vec::new();
    for (words, named) in [(Some("Alice#9"), "Alice#9"), (None, "u-1")] {
        let mut sent = json!({ "query": { "text": "rarity=rare" },
                               "view": { "rows": { "limit": 1 } } });
        if let Some(words) = words {
            sent["scope"] = json!({ "account": words });
        }
        let request: Request = serde_json::from_value(sent).unwrap();
        let answered = answer(&pc, &request).unwrap();
        let a = as_json(&answered);
        assert_eq!(
            a["scope"]["account"].get("selector"),
            words.map(|words| json!(words)).as_ref(),
            "{a}"
        );
        let mut held = Vec::new();
        requests_in(&a, &mut held);
        assert!(held.len() > 1, "{a}");
        for held in held {
            assert_eq!(held["request"]["scope"]["account"], named, "{held}");
        }
        let next = a["view"]["rows"]["next"]["request"].clone();
        assert_eq!(next["scope"]["account"], named, "{a}");
        // the tabs pointer: the words, else the name the facts hold
        assert_eq!(
            answered.tabs_pointer().map(|p| p.account),
            Some(words.unwrap_or("A").to_string()),
        );
        nexts.push((
            serde_json::from_value::<Request>(next).unwrap(),
            request,
            named,
        ));
    }
    // a continuation's start, across a changed basis
    fetch_tab(&mut s, "pc", "Standard", "t3", "Never", vec![], 40);
    let later = load(&s, Some("pc"));
    for (next, _, named) in &nexts {
        let e = answer(&later, next).unwrap_err().to_json();
        assert_eq!(e["kind"], "basis_changed", "{e}");
        assert_eq!(e["offers"][0]["request"]["scope"]["account"], *named, "{e}");
    }
    // a realm-needed offer, the store holding a second realm
    list_tabs(&mut s, "xbox", "Standard", json!([tab("x1", "Box")]), 41);
    fetch_tab(&mut s, "xbox", "Standard", "x1", "Box", vec![], 42);
    for (_, request, named) in &nexts {
        let e = refused_as_fresh(
            request.corpus(&s, &intent(&s)).unwrap_err(),
            &s,
            &intent(&s),
            None,
            Membership::Live,
        )
        .to_json();
        assert_eq!(e["kind"], "realm_needed", "{e}");
        let offers = e["offers"].as_array().unwrap();
        assert_eq!(offers.len(), 3, "{e}");
        for offer in offers {
            assert_eq!(offer["request"]["scope"]["account"], *named, "{e}");
        }
    }
}

/// C98, at the answer's boundary: an answer from a held corpus describes
/// the state its basis names, whatever landed since; the check before
/// every answer sees the change, and the next load carries it.
#[test]
fn c98_a_held_corpus_answers_at_its_basis_and_the_check_sees_the_change() {
    let dir = tempfile::tempdir().unwrap();
    let s = worked_in(&dir);
    let path = s.path().to_path_buf();
    let intent = intent(&s);
    let held = load_with(&s, &intent, Some("pc"));
    assert!(held.is_current(&s, &intent).unwrap());
    let mut other = FactsWriter::open(&path).unwrap();
    fetch_tab(
        &mut other,
        "pc",
        "Standard",
        "t3",
        "Never",
        vec![ring("late", "Rare", json!({}))],
        50,
    );

    let a = as_json(&ask(&held, "").unwrap());
    assert_eq!(
        (&a["total"]["matched"], &a["scope"]["never_fetched"]),
        (&json!(7), &json!(1))
    );
    assert_eq!(a["basis"], serde_json::to_value(&held.basis).unwrap());
    assert!(!held.is_current(&s, &intent).unwrap());

    let next = load(&s, Some("pc"));
    assert!(next.basis.snapshot.response > held.basis.snapshot.response);
    let a = as_json(&ask(&next, "").unwrap());
    assert_eq!(
        (&a["total"]["matched"], &a["scope"]["never_fetched"]),
        (&json!(8), &json!(0))
    );
}

/// C98 — the basis names the store: two facts files of one account at
/// one revision are two stores, their bases differ, and a corpus read
/// from one is not current against the other.
#[test]
fn c98_the_basis_names_the_store_and_the_check_tells_two_files_apart() {
    let (dir_a, dir_b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (a, b) = (worked_in(&dir_a), worked_in(&dir_b));
    assert_eq!(a.revision().unwrap(), b.revision().unwrap());
    let intent = intent(&a);
    let (of_a, of_b) = (
        load_with(&a, &intent, Some("pc")),
        load_with(&b, &intent, Some("pc")),
    );
    assert_eq!(of_a.basis.account, of_b.basis.account);
    assert_ne!(of_a.basis.store, of_b.basis.store);
    assert!(of_a.is_current(&a, &intent).unwrap() && !of_a.is_current(&b, &intent).unwrap());
    // twelve hex digits, no path: the same file under another handle is the same store
    let again = load(&FactsWriter::open(a.path()).unwrap(), Some("pc"));
    assert_eq!(again.basis, of_a.basis);
    assert!(
        of_a.basis.store.len() == 12 && of_a.basis.store.chars().all(|c| c.is_ascii_hexdigit())
    );
    let answered = as_json(&ask(&of_a, "").unwrap());
    assert_eq!(answered["basis"]["store"], of_a.basis.store.as_str());
    assert!(
        !answered
            .to_string()
            .contains(a.path().parent().unwrap().to_str().unwrap())
    );
}

/// C98 — one holder for every resident frontend (`Holder`): two
/// asks over an unchanged store are answered over one corpus; a tab
/// recorded between them hands back another, at a higher snapshot,
/// counting the new item; another membership loads anew and replaces;
/// a realm is the one the load resolves, a site search's URL's where the
/// scope names none, so a request naming no realm over a store of two is
/// refused, never answered over the URL's corpus; and a second store is
/// never answered from the first's corpus. No step reads a clock.
#[test]
fn c98_the_holder_reuses_one_corpus_while_its_basis_and_scope_hold() {
    use acquisition_search::{Holder, Request};
    use std::sync::Arc;
    let asked = |request: Value| serde_json::from_value::<Request>(request).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let s = worked_in(&dir);
    let intent = intent(&s);
    let holder = Holder::new();
    let live = asked(json!({}));

    let first = held_to_fresh(holder.corpus(&live, &s, &intent).unwrap(), &s, &intent);
    let again = held_to_fresh(holder.corpus(&live, &s, &intent).unwrap(), &s, &intent);
    assert!(Arc::ptr_eq(&first, &again), "an unchanged store loads once");

    let mut other = FactsWriter::open(s.path()).unwrap();
    fetch_tab(
        &mut other,
        "pc",
        "Standard",
        "t3",
        "Never",
        vec![ring("late", "Rare", json!({}))],
        50,
    );
    let moved = held_to_fresh(holder.corpus(&live, &s, &intent).unwrap(), &s, &intent);
    assert!(
        !Arc::ptr_eq(&first, &moved),
        "a recorded tab moves the basis"
    );
    assert!(moved.basis.snapshot.response > first.basis.snapshot.response);
    assert_eq!(
        as_json(&answer(&moved, &live).unwrap())["total"]["matched"],
        json!(8)
    );

    let all = asked(json!({ "scope": { "membership": "all" } }));
    let of_all = held_to_fresh(holder.corpus(&all, &s, &intent).unwrap(), &s, &intent);
    assert!(!Arc::ptr_eq(&moved, &of_all));
    assert_eq!(
        of_all.membership,
        acquisition_search::answer::Membership::All
    );
    let back = held_to_fresh(holder.corpus(&live, &s, &intent).unwrap(), &s, &intent);
    assert!(
        !Arc::ptr_eq(&moved, &back),
        "one slot: the other scope replaced it"
    );

    // a second realm, then nothing moves between the two asks
    list_tabs(
        &mut other,
        "xbox",
        "Standard",
        json!([tab("x1", "Box")]),
        60,
    );
    fetch_tab(
        &mut other,
        "xbox",
        "Standard",
        "x1",
        "Box",
        vec![ring("rx", "Rare", json!({}))],
        61,
    );
    const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";
    let url = format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}");
    let site = asked(json!({ "query": { "trade": url } }));
    assert_eq!(
        held_to_fresh(holder.corpus(&site, &s, &intent).unwrap(), &s, &intent).realm,
        Realm::One("pc".to_string())
    );
    let e = refused_as_fresh(
        holder.corpus(&live, &s, &intent).unwrap_err(),
        &s,
        &intent,
        None,
        acquisition_search::answer::Membership::Live,
    );
    assert_eq!(e.to_json()["kind"], "realm_needed", "{}", e.to_json());

    let pc = asked(json!({ "scope": { "realm": "pc" } }));
    let of_s = held_to_fresh(holder.corpus(&pc, &s, &intent).unwrap(), &s, &intent);
    let dir_b = tempfile::tempdir().unwrap();
    let b = worked_in(&dir_b);
    let of_b = held_to_fresh(holder.corpus(&pc, &b, &intent).unwrap(), &b, &intent);
    assert!(!Arc::ptr_eq(&of_s, &of_b));
    assert_ne!(of_s.basis.store, of_b.basis.store);
    assert_eq!(of_b.basis, load_with(&b, &intent, Some("pc")).basis);
}

/// C104 (the text and the tree; retired, its rule and reason at
/// `language.rs`): a request sends the text or the tree, and the answer
/// returns both.
#[test]
fn c104_a_tree_is_accepted_and_the_answer_returns_both() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let by_text = as_json(&ask(&corpus, WORKED).unwrap());
    let request =
        serde_json::from_value(json!({ "query": { "tree": by_text["query"]["tree"] } })).unwrap();
    let by_tree = as_json(&answer(&corpus, &request).unwrap());
    assert_eq!(by_tree, by_text);
    // a name in any case, sent as a tree, is the name its text spells:
    // one value, the same order and the same answer
    let mixed = "(SOCKETS.Red>=1 or sockets.red>=2) PSEUDO.Total_Res>=0";
    let by_text = as_json(&ask(&corpus, mixed).unwrap());
    let request = serde_json::from_value(json!({ "query": { "tree": { "all": [
        { "any": [
            { "field": "SOCKETS.Red", "op": ">=", "value": 1 },
            { "field": "sockets.red", "op": ">=", "value": 2 },
        ] },
        { "value": { "pseudo": "Total_Res" }, "op": ">=", "number": 0 },
    ] } } }))
    .unwrap();
    let by_tree = as_json(&answer(&corpus, &request).unwrap());
    assert_eq!(by_tree, by_text);
    assert_eq!(
        by_text["view"]["rows"]["values"],
        json!(["sockets.red", "pseudo.total_res"])
    );
    let both = serde_json::from_value(
        json!({ "query": { "text": "", "tree": by_text["query"]["tree"] } }),
    )
    .unwrap();
    assert_eq!(
        answer(&corpus, &both).unwrap_err().to_json()["kind"],
        "tree"
    );
    assert!(serde_json::from_value::<acquisition_search::Request>(json!({ "views": {} })).is_err());
}

/// C115: an answer weighed 31 KB by default on the owner's store, over
/// every seat runner's harness cut, a count's request a third of it —
/// 13,693 bytes for 17 numbers. Unasked, it carries the routes a next step
/// hangs on — what is undecided, what holds only together, what each term
/// matched where nothing matched, what a key could not place — and every
/// other count is its number alone; asked, every count that is not zero
/// holds its route, and the numbers are the same either way.
/// A vocabulary's computed values are placed as its templates are: a
/// default `line:resist` count kept five of their requests when only
/// `value` buckets shed theirs, the CLI printing those routes without
/// `--routes`.
#[test]
fn c115_a_computed_bucket_sheds_its_route_as_a_value_does() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let request = serde_json::from_value(json!({
        "query": { "text": "rarity=rare" },
        "view": { "counts": { "keys": ["line:resist"] } }
    }))
    .unwrap();
    let a = as_json(&answered(&corpus, &request).unwrap());
    let buckets = a["view"]["counts"]["tables"][0]["buckets"]
        .as_array()
        .unwrap();
    assert!(
        buckets.iter().any(|b| b["bucket"] == "computed"),
        "the fixture must carry a computed value:\n{a}"
    );
    for b in buckets {
        let placed = b["bucket"] != "none" && b["bucket"] != "undecided";
        assert_eq!(
            b.get("request").is_none(),
            placed,
            "{} bucket {}: {b}",
            b["bucket"],
            b["value"]
        );
    }
}

#[test]
fn c115_an_answer_unasked_carries_only_the_routes_a_next_step_hangs_on() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    // the crate's own answer, not this suite's, which asks every route
    let asked = |text: &str, view: Value| -> Value {
        let request =
            serde_json::from_value(json!({ "query": { "text": text }, "view": view })).unwrap();
        as_json(&answered(&corpus, &request).unwrap())
    };
    let routed = |count: &Value| count.get("request").is_some();
    let a = asked(WORKED, json!({ "rows": {} }));
    for term in a["terms"].as_array().unwrap() {
        for k in ["matched", "failed", "lacked"] {
            assert!(
                !routed(&term[k]),
                "{k} of term {}: {}",
                term["path"],
                term[k]
            );
        }
    }
    assert!(routed(&a["terms"][1]["undecided"]), "{}", a["terms"][1]);
    assert!(routed(&a["terms"][4]["undecided"]), "{}", a["terms"][4]);
    assert!(routed(&a["terms"][3]["together"]), "{}", a["terms"][3]);
    assert!(routed(&a["total"]["undecided"]), "{}", a["total"]);

    let every = asked(WORKED, json!({ "rows": {}, "routes": true }));
    for (term, all) in a["terms"]
        .as_array()
        .unwrap()
        .iter()
        .zip(every["terms"].as_array().unwrap())
    {
        assert_eq!(counts(term), counts(all), "{}", term["path"]);
        for k in ["matched", "failed", "lacked", "undecided"] {
            assert_eq!(routed(&all[k]), all[k]["count"] != 0, "{k}: {}", all[k]);
        }
    }
    assert_eq!(follow(&corpus, &every["terms"][2]["failed"]), ["r4"]);

    // where nothing matched, what each term matched alone is the way on
    let none = asked("rarity=rare rarity=magic", json!({ "rows": {} }));
    assert_eq!(none["total"]["matched"], 0);
    for term in none["terms"].as_array().unwrap() {
        assert!(routed(&term["matched"]), "{term}");
        assert!(!routed(&term["failed"]), "{term}");
    }

    // a count: a value's bucket is its number, what the key could not
    // place keeps its route — and both have theirs when asked
    let by_class = asked("", json!({ "counts": { "keys": ["class"] } }));
    let buckets = by_class["view"]["counts"]["tables"][0]["buckets"]
        .as_array()
        .unwrap();
    assert_eq!(buckets.len(), 2, "{buckets:?}");
    assert_eq!(buckets[0]["bucket"], "value");
    assert!(!routed(&buckets[0]), "{}", buckets[0]);
    assert_eq!(buckets[1]["bucket"], "undecided");
    assert!(routed(&buckets[1]), "{}", buckets[1]);
    let by_class = asked(
        "",
        json!({ "counts": { "keys": ["class"] }, "routes": true }),
    );
    assert!(routed(
        &by_class["view"]["counts"]["tables"][0]["buckets"][0]
    ));
}

/// `scope.list_seen` under a query that fixes one league is that league's
/// list (and the characters'), never the realm's oldest (the re-sit,
/// mcp-opus fault 2): Standard's tabs were listed at 10, an empty
/// Allflame listing at 5. A refinement, the old text parenthesised and a
/// term appended, fixes the same league through its nested conjunction
/// (`fixed_league`, `src/answer.rs`). A league no list names keeps the
/// realm's oldest, never none.
#[test]
fn the_scopes_list_age_under_a_query_fixing_one_league_is_that_leagues() {
    let mut s = worked();
    list_tabs(&mut s, "pc", "Allflame", json!([]), 5);
    let corpus = load(&s, Some("pc"));
    let fixed = as_json(&ask(&corpus, "league=Standard").unwrap());
    assert_eq!(fixed["scope"]["list_seen"], 10, "{}", fixed["scope"]);
    // the field's name in any case, as the binder reads it
    let shouted = as_json(&ask(&corpus, "LEAGUE=Standard").unwrap());
    assert_eq!(shouted["scope"]["list_seen"], 10, "{}", shouted["scope"]);
    let refined = as_json(&ask(&corpus, "(league=Standard rarity=rare) ilvl>=1").unwrap());
    assert_eq!(refined["scope"]["list_seen"], 10, "{}", refined["scope"]);
    let whole = as_json(&ask(&corpus, "").unwrap());
    assert_eq!(whole["scope"]["list_seen"], 5, "{}", whole["scope"]);
    let unknown = as_json(&ask(&corpus, "league=Nowhere").unwrap());
    assert_eq!(unknown["scope"]["list_seen"], 5, "{}", unknown["scope"]);
}

/// The scope's `tabs` pointer names a league the query names: of the
/// leagues its `league=` terms name through and and or, the first in the
/// scope's order (the most never-fetched tabs first) that holds a
/// never-fetched tab, the rest of the named that hold one counted. A term
/// under a not names nothing and excludes its league; a query that names
/// none points at the realm's most it does not exclude, every other
/// counted. The field's name is read in any case. Phrecia holds three
/// never-fetched tabs, Allflame two, Standard one (`worked`'s `Never`).
#[test]
fn the_tabs_pointer_names_a_league_the_query_names() {
    let mut s = worked();
    let never = |prefix: &str, n: usize| -> Value {
        (0..n)
            .map(|i| tab(&format!("{prefix}{i}"), "Never"))
            .collect()
    };
    list_tabs(&mut s, "pc", "Allflame", never("a", 2), 11);
    list_tabs(&mut s, "pc", "Phrecia", never("p", 3), 11);
    let corpus = load(&s, Some("pc"));
    let pointer = |text: &str| {
        ask(&corpus, text)
            .unwrap()
            .tabs_pointer()
            .map(|p| (p.account, p.realm, p.league, p.other_leagues))
    };
    let at = |league: &str, others: usize| {
        Some((
            "A".to_string(),
            "pc".to_string(),
            league.to_string(),
            others,
        ))
    };
    for (text, expected) in [
        ("", at("Phrecia", 2)),
        ("league=Standard", at("Standard", 0)),
        // two terms: the named league holding the most, never the realm's
        ("league=Standard or league=Allflame", at("Allflame", 1)),
        // and-ed, any-case: the store's spelling
        ("league=Standard league=allflame", at("Allflame", 1)),
        (
            "(league=Standard or league=Nowhere) rarity=rare",
            at("Standard", 0),
        ),
        // the field's name in any case, as the binder reads it
        ("LEAGUE=Standard or LEAGUE=Allflame", at("Allflame", 1)),
        // a negated term names nothing, and its league is never pointed
        // at, also where the query names no other
        ("league=Standard -league=Phrecia", at("Standard", 0)),
        ("-league=Phrecia", at("Allflame", 1)),
        ("league=Phrecia -league=Phrecia", None),
        ("league=Nowhere", None),
    ] {
        assert_eq!(pointer(text), expected, "`{text}`");
    }
}

/// A counts or cross view keyed by `league` names the scope's leagues
/// no match is in (without it, three buckets stood beside eight leagues
/// and said nothing of the five): a bucket is a value a matching item
/// holds, so Allflame, whose one listed tab was never fetched, or a query
/// every Standard item fails, leaves a league with none. A league is held
/// under any realm; the field is absent where every league in scope has
/// a bucket, and beside any key but `league`.
#[test]
fn a_league_count_names_the_scopes_leagues_no_match_is_in() {
    let mut s = worked();
    let counted = |corpus: &Corpus, text: &str, view: Value| -> Value {
        let request =
            serde_json::from_value(json!({ "query": { "text": text }, "view": view })).unwrap();
        as_json(&answered(corpus, &request).unwrap())
    };
    let league = json!({ "counts": { "keys": ["league", "rarity"] } });
    let cross = json!({ "cross": { "keys": ["rarity", "league"] } });
    let corpus = load(&s, Some("pc"));
    let every = counted(&corpus, "", league.clone());
    assert_eq!(every["scope"]["leagues"], json!(["Standard"]), "{every}");
    for table in every["view"]["counts"]["tables"].as_array().unwrap() {
        assert!(table.get("unmatched_leagues").is_none(), "{table}");
    }

    list_tabs(&mut s, "pc", "Allflame", json!([tab("a1", "Gear")]), 5);
    let corpus = load(&s, Some("pc"));
    let a = counted(&corpus, "", league.clone());
    assert_eq!(
        a["scope"]["leagues"],
        json!(["Allflame", "Standard"]),
        "{a}"
    );
    let tables = &a["view"]["counts"]["tables"];
    assert_eq!(tables[0]["unmatched_leagues"], json!(["Allflame"]), "{a}");
    assert!(tables[1].get("unmatched_leagues").is_none(), "{a}");
    let c = counted(&corpus, "", cross.clone());
    assert_eq!(
        c["view"]["cross"]["unmatched_leagues"],
        json!(["Allflame"]),
        "{c}"
    );
    // a match none of Standard's items is: neither league has a bucket
    let none = counted(&corpus, "rarity=rare rarity=magic", league.clone());
    assert_eq!(
        none["view"]["counts"]["tables"][0]["unmatched_leagues"],
        json!(["Allflame", "Standard"]),
        "{none}"
    );

    // all realms: Standard's buckets are two, one per realm, and Standard
    // is held; poe2's Dawn holds nothing
    fetch_tab(
        &mut s,
        "poe2",
        "Standard",
        "p1",
        "Gear",
        vec![ring("q1", "Rare", json!({}))],
        12,
    );
    list_tabs(&mut s, "poe2", "Dawn", json!([tab("d1", "Gear")]), 5);
    let corpus = load(&s, Some("all"));
    let a = counted(&corpus, "", league);
    let buckets = a["view"]["counts"]["tables"][0]["buckets"]
        .as_array()
        .unwrap();
    assert_eq!(
        buckets.iter().filter(|b| b["value"] == "Standard").count(),
        2,
        "{a}"
    );
    assert_eq!(
        a["view"]["counts"]["tables"][0]["unmatched_leagues"],
        json!(["Allflame", "Dawn"]),
        "{a}"
    );
    let c = counted(&corpus, "", cross);
    assert_eq!(
        c["view"]["cross"]["unmatched_leagues"],
        json!(["Allflame", "Dawn"]),
        "{c}"
    );
}

/// C115, a row as slim as the decision view allows (C53, C100): a row says
/// each term it touched by its path, which the terms block names, and the
/// lines it touched with their values, and nothing else of the term; a
/// line has `flags` only where it has any; `next` is the request alone,
/// never a terminal's token beside it.
#[test]
fn a_touched_term_on_a_row_is_its_path_its_lines_and_what_it_left_out() {
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let request = serde_json::from_value(json!({
        "query": { "text": "\"+# to maximum Life\">=90" },
        "view": { "rows": { "limit": 1, "sort": "line(\"# to maximum Life\").arg1", "desc": true } },
    }))
    .unwrap();
    let a = as_json(&answered(&corpus, &request).unwrap());
    assert_eq!(a["rows"][0]["id"], "r3", "{a}");
    let touched = a["rows"][0]["matched"].as_array().unwrap();
    assert!(!touched.is_empty(), "{a}");
    for t in touched {
        let keys: Vec<&String> = t.as_object().unwrap().keys().collect();
        assert!(
            keys.iter()
                .all(|k| ["path", "shows", "left_out"].contains(&k.as_str())),
            "{t}"
        );
    }
    let life = touched.iter().find(|t| t["path"] == "0").unwrap();
    assert_eq!(
        life["shows"],
        json!([{ "line": { "source": "explicit", "text": "+100 to maximum Life" } }])
    );
    assert_eq!(
        a["terms"][0]["term"],
        "line(\"# to maximum Life\" arg1>=90)"
    );
    let next = &a["view"]["rows"]["next"];
    assert!(
        next.get("token").is_none() && next["request"].is_object(),
        "{next}"
    );
}

/// The words a printed command's quoting is pinned on, each beside its
/// quoting for every shell C156 names: one table, `shell-words.json`,
/// which the daemon's twin and the CLI's run through each shell read too
/// (C1 keeps the functions two, not their cases).
fn shell_words() -> Vec<(String, [(acquisition_search::answer::Shell, String); 4])> {
    use acquisition_search::answer::Shell;
    let rows: Vec<Value> = serde_json::from_str(include_str!("shell-words.json")).unwrap();
    rows.iter()
        .map(|row| {
            let column = |name: &str| row[name].as_str().unwrap().to_string();
            (
                column("word"),
                Shell::DECLARED.map(|(name, shell)| (shell, column(name))),
            )
        })
        .collect()
}

/// C156 — a printed command's words are quoted for the shell it
/// will be pasted into: a POSIX shell's single quotes, `'\''` for a
/// quote inside; PowerShell's, a quote inside doubled (the typographic
/// ones too), `@` and `,` quoted, and a bare word PowerShell would read
/// as a number it prints another way quoted; Windows PowerShell 5.1's,
/// PowerShell's over the C runtime's escapes; cmd.exe's, the C
/// runtime's double quotes with every character cmd reads escaped by a
/// caret. The shell is `ACQ_SHELL`'s, else PowerShell on Windows
/// outside Git Bash and a POSIX shell elsewhere.
#[test]
fn a_printed_word_is_quoted_for_the_declared_shell() {
    use acquisition_search::answer::{Shell, shell_quoted};
    assert_eq!(Shell::detected(true, false), Shell::Pwsh);
    assert_eq!(Shell::detected(true, true), Shell::Posix);
    assert_eq!(Shell::detected(false, false), Shell::Posix);
    assert_eq!(Shell::detected(false, true), Shell::Posix);
    for (name, shell) in Shell::DECLARED {
        assert_eq!(Shell::named(name), Some(shell));
    }
    assert_eq!(Shell::named("bash"), None);
    assert_eq!(Shell::named("PWSH"), None);
    for (word, quoted) in shell_words() {
        for (shell, expected) in &quoted {
            assert_eq!(&shell.quoted(&word), expected, "{shell:?}: {word}");
        }
        // the shell is the environment's, which this process may declare
        // or run under Git Bash
        let here = Shell::of_environment();
        let expected = &quoted.iter().find(|(shell, _)| *shell == here).unwrap().1;
        assert_eq!(&shell_quoted(&word), expected, "{word}");
    }
}

// ---- the matches' fetch span on `total` (C118, C162) ----------------------------------------
//
// C118 (an answer's ages; retired, its rule and reason at `seat_faults.rs`):
// the subject's places, their oldest and newest fetch with their locations
// and when its lists were seen, on `total` on every view, and the scope's
// oldest kept apart from it in the JSON, are these tests'.

const DAY: i64 = 86_400;
/// The answer's time for the span's ages: eight days after the first
/// fetch of [`three_tabs`].
const AT: i64 = 1_000 + 8 * DAY;
/// The span's keys on `total`, beside `matched`.
const SPAN: [&str; 9] = [
    "places",
    "oldest_fetch",
    "oldest_fetch_age",
    "oldest_fetch_location",
    "newest_fetch",
    "newest_fetch_age",
    "newest_fetch_location",
    "list_seen",
    "list_seen_age",
];

/// The span's keys `total` carries, and nothing else of it.
fn subject(a: &Value) -> Value {
    Value::Object(
        SPAN.iter()
            .filter_map(|k| a["total"].get(*k).map(|v| (k.to_string(), v.clone())))
            .collect(),
    )
}

fn stash(id: &str, name: &str, league: &str) -> Value {
    json!({ "kind": "stash", "id": id, "name": name, "realm": "pc", "league": league })
}

fn asked_at(corpus: &Corpus, request: Value) -> Value {
    let request = serde_json::from_value(request).unwrap();
    as_json(&answer(corpus, &request).unwrap().aged(AT))
}

/// Standard's list seen at 500; `Old` (t3) fetched at 1,000 holding a
/// magic ring; `Rings` (t1) two days later holding three rares; `Dump`
/// (t2) five days later holding one.
fn three_tabs() -> FactsWriter {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Dump"), tab("t3", "Old")]),
        500,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Old",
        vec![ring("m1", "Magic", json!({}))],
        1_000,
    );
    let rares = ["r1", "r2", "r4"].map(|id| ring(id, "Rare", json!({})));
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        rares.to_vec(),
        1_000 + 2 * DAY,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Dump",
        vec![ring("r3", "Rare", json!({}))],
        1_000 + 5 * DAY,
    );
    s
}

/// The scope's ages, read alone, pass for the matches': `total` says
/// the matches' own, over their two locations, on the rows however
/// limited, on the counts and on the cross view alike, and the scope's
/// oldest is its own older location's.
#[test]
fn c162_total_carries_the_matches_fetch_span_on_every_view() {
    let corpus = load(&three_tabs(), Some("pc"));
    let expected = json!({
        "places": 2,
        "oldest_fetch": 1_000 + 2 * DAY,
        "oldest_fetch_age": "6d ago",
        "oldest_fetch_location": stash("t1", "Rings", "Standard"),
        "newest_fetch": 1_000 + 5 * DAY,
        "newest_fetch_age": "3d ago",
        "newest_fetch_location": stash("t2", "Dump", "Standard"),
        "list_seen": 500,
        "list_seen_age": "8d ago",
    });
    let query = json!({ "text": "rarity=rare" });
    for view in [
        json!({}),
        json!({ "rows": { "limit": 1 } }),
        json!({ "counts": { "keys": ["league"] } }),
        json!({ "cross": { "keys": ["league", "rarity"] } }),
    ] {
        let a = asked_at(&corpus, json!({ "query": query, "view": view }));
        assert_eq!(a["total"]["matched"], 4, "{view}");
        assert_eq!(subject(&a), expected, "{view}");
        // the scope's oldest is the older location no match is in
        assert_eq!(
            (
                &a["scope"]["oldest_fetch"],
                &a["scope"]["oldest_fetch_location"]["id"]
            ),
            (&json!(1_000), &json!("t3")),
            "{view}"
        );
    }
}

#[test]
fn c162_matches_in_one_location_are_one_place_its_fetch_both_ways() {
    let corpus = load(&three_tabs(), Some("pc"));
    let a = asked_at(&corpus, json!({ "query": { "text": "id:r3" } }));
    let dump = stash("t2", "Dump", "Standard");
    assert_eq!(a["total"]["places"], 1);
    assert_eq!(
        (
            &a["total"]["oldest_fetch"],
            &a["total"]["oldest_fetch_location"]
        ),
        (&json!(1_000 + 5 * DAY), &dump)
    );
    assert_eq!(
        (
            &a["total"]["newest_fetch"],
            &a["total"]["newest_fetch_location"]
        ),
        (&json!(1_000 + 5 * DAY), &dump)
    );
}

#[test]
fn c162_a_location_holding_three_matches_is_counted_once() {
    let corpus = load(&three_tabs(), Some("pc"));
    let a = asked_at(
        &corpus,
        json!({ "query": { "text": "rarity=rare -id:r3" } }),
    );
    assert_eq!(
        (&a["total"]["matched"], &a["total"]["places"]),
        (&json!(3), &json!(1))
    );
    assert_eq!(
        a["total"]["oldest_fetch_location"],
        stash("t1", "Rings", "Standard")
    );
    assert_eq!(
        a["total"]["oldest_fetch_location"],
        a["total"]["newest_fetch_location"]
    );
}

/// Nothing matched: no span, and no place.
#[test]
fn c162_no_match_has_no_places_and_no_span() {
    let corpus = load(&three_tabs(), Some("pc"));
    let a = asked_at(&corpus, json!({ "query": { "text": "rarity=unique" } }));
    assert_eq!(subject(&a), json!({ "places": 0 }));
}

/// A socketed item sits where its holder does: the two are one place.
#[test]
fn c162_a_socketed_match_is_its_holders_place() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Gear")]), 10);
    let gem = item("g1", "", "Fireball", "Gem", json!({}));
    let holder = ring("r1", "Rare", json!({ "socketedItems": [gem] }));
    fetch_tab(&mut s, "pc", "Standard", "t1", "Gear", vec![holder], 20);
    let corpus = load(&s, Some("pc"));
    let a = asked_at(&corpus, json!({ "query": { "text": "" } }));
    assert_eq!(ids(&a), ["g1", "r1"]);
    assert_eq!(a["total"]["places"], 1);
    assert_eq!(
        a["total"]["oldest_fetch_location"],
        stash("t1", "Gear", "Standard")
    );
}

/// A tab id recurs across leagues and is two places; a character's does
/// not, so one character matched in two of its leagues is one place.
#[test]
fn c162_places_are_keyed_as_the_corpus_keys_a_location() {
    let mut s = store();
    for (league, item_id, at) in [("Old", "r-old", 20), ("Standard", "r-std", 40)] {
        list_tabs(&mut s, "pc", league, json!([tab("x1", "Shared")]), at - 5);
        fetch_tab(
            &mut s,
            "pc",
            league,
            "x1",
            "Shared",
            vec![ring(item_id, "Rare", json!({}))],
            at,
        );
    }
    let a = asked_at(
        &load(&s, Some("pc")),
        json!({ "query": { "text": "rarity=rare" } }),
    );
    assert_eq!(a["total"]["places"], 2);
    assert_eq!(
        (
            &a["total"]["oldest_fetch_location"],
            &a["total"]["newest_fetch_location"]
        ),
        (
            &stash("x1", "Shared", "Old"),
            &stash("x1", "Shared", "Standard")
        )
    );
    // both tab lists name a place of the set: the older is Old's
    assert_eq!(a["total"]["list_seen"], 15);

    let mut s = store();
    let in_league = |league: &str, equipment: Vec<Value>| json!({ "id": "c1", "name": "Mover", "league": league, "equipment": equipment });
    let listed = |league: &str| json!([{ "id": "c1", "name": "Mover", "league": league }]);
    list_characters(&mut s, "pc", listed("Settlers"), 10);
    let both = vec![
        ring("kept", "Rare", json!({})),
        ring("gone", "Rare", json!({})),
    ];
    fetch_character(&mut s, "pc", in_league("Settlers", both), 20);
    list_characters(&mut s, "pc", listed("Standard"), 30);
    let both = vec![
        ring("kept", "Rare", json!({})),
        ring("left", "Rare", json!({})),
    ];
    fetch_character(&mut s, "pc", in_league("Standard", both), 40);
    fetch_character(
        &mut s,
        "pc",
        in_league("Standard", vec![ring("kept", "Rare", json!({}))]),
        50,
    );
    // under both, matches in each of the character's two leagues
    for (membership, matched) in [
        (Membership::All, &["gone", "kept", "left"][..]),
        (Membership::Removed, &["gone", "left"][..]),
    ] {
        let intent = intent(&s);
        let corpus = held_to_fresh(
            Corpus::load_of(&s, &intent, Some(&Realm::parse("pc").unwrap()), membership).unwrap(),
            &s,
            &intent,
        );
        let a = asked_at(
            &corpus,
            json!({ "scope": { "membership": membership }, "query": { "text": "rarity=rare" } }),
        );
        assert_eq!(a["scope"]["membership"], json!(membership));
        assert_eq!(ids(&a), matched, "{membership:?}");
        let mut leagues: Vec<&str> = a["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["place"]["league"].as_str().unwrap())
            .collect();
        leagues.sort();
        leagues.dedup();
        assert_eq!(leagues, ["Settlers", "Standard"], "{membership:?}");
        assert_eq!(a["total"]["places"], 1, "{membership:?}");
        assert_eq!(a["total"]["oldest_fetch_location"]["kind"], "character");
        assert_eq!(
            a["total"]["list_seen"], 30,
            "{membership:?}: the character list"
        );
    }
}

/// Under `all`, a retired tab keeps its last fetch, so its removed item's
/// place stands inside the span; a retired tab's substashes lose theirs,
/// so their removed items' places are counted and fetched by none.
#[test]
fn c162_a_retired_places_fetch_is_its_locations_last_or_none() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "Rings"), tab("t2", "Gone"), { "id": "m1", "name": "Maps", "type": "MapStash" }]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Gone",
        vec![ring("c", "Magic", json!({}))],
        30,
    );
    let stash_of = |sub: Option<&str>| acquisition_store::Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "m1".into(),
        sub: sub.map(str::to_string),
    };
    s.record(
        &stash_of(None),
        &json!({ "id": "m1" }),
        200,
        &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [], "children": [
            { "id": "s1", "name": "Tier 1", "type": "MapStash" },
            { "id": "s2", "name": "Tier 2", "type": "MapStash" } ] } }),
        31,
    )
    .unwrap();
    for (sub, id) in [("s1", "x1"), ("s2", "x2")] {
        s.record(
            &stash_of(Some(sub)),
            &json!({ "id": "m1", "sub": sub }),
            200,
            &json!({ "stash": { "id": sub, "name": sub, "type": "MapStash", "items": [ring(id, "Rare", json!({}))] } }),
            32,
        )
        .unwrap();
    }
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("a", "Rare", json!({}))],
        50,
    );
    // Gone and Maps leave the list: Maps' substashes with it
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 60);
    let over = |membership: Membership, text: &str| {
        let intent = intent(&s);
        let corpus = held_to_fresh(
            Corpus::load_of(&s, &intent, Some(&Realm::parse("pc").unwrap()), membership).unwrap(),
            &s,
            &intent,
        );
        asked_at(
            &corpus,
            json!({ "scope": { "membership": membership }, "query": { "text": text } }),
        )
    };

    // the retired tab's fetch is kept: the oldest, apart from the scope's
    let a = over(Membership::All, "-id:x1 -id:x2");
    assert_eq!(ids(&a), ["a", "c"]);
    assert_eq!(a["total"]["places"], 2);
    assert_eq!(
        (
            &a["total"]["oldest_fetch"],
            &a["total"]["oldest_fetch_location"]
        ),
        (&json!(30), &stash("t2", "Gone", "Standard"))
    );
    assert_eq!(a["total"]["newest_fetch"], 50);
    assert_eq!(a["scope"]["oldest_fetch"], 50);

    // a cleared substash is a place, outside the fetch extremes
    let a = over(Membership::All, "rarity=rare");
    assert_eq!(ids(&a), ["a", "x1", "x2"]);
    assert_eq!(a["total"]["places"], 3);
    assert_eq!(
        (&a["total"]["oldest_fetch"], &a["total"]["newest_fetch"]),
        (&json!(50), &json!(50))
    );

    // such places alone: the span with no fetch, and the list that names them
    for membership in [Membership::All, Membership::Removed] {
        let a = over(membership, "id:x1 or id:x2");
        assert_eq!(
            subject(&a),
            json!({
                "places": 2,
                "oldest_fetch": null,
                "newest_fetch": null,
                "list_seen": 60,
                "list_seen_age": "8d ago",
            }),
            "{membership:?}"
        );
    }
}

/// Over every realm, the matches' lists are their own realm's: an older
/// list of the same league in another realm is the scope's alone.
#[test]
fn c162_the_matches_lists_are_their_realms_over_every_realm() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 300);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("r1", "Rare", json!({}))],
        310,
    );
    list_tabs(&mut s, "xbox", "Standard", json!([tab("x1", "Box")]), 100);
    fetch_tab(
        &mut s,
        "xbox",
        "Standard",
        "x1",
        "Box",
        vec![ring("m1", "Magic", json!({}))],
        110,
    );
    let a = asked_at(
        &load(&s, Some("all")),
        json!({ "query": { "text": "rarity=rare" } }),
    );
    assert_eq!(a["scope"]["realm"], "all");
    assert_eq!(
        (&a["total"]["list_seen"], &a["scope"]["list_seen"]),
        (&json!(300), &json!(100))
    );
}

/// The lists that name the matches' places: a stash place's league's tab
/// list, and the character list where a character is among them; the
/// scope's narrowing under a fixed league is its own.
#[test]
fn c162_the_matches_lists_are_those_that_name_their_places() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Other", json!([tab("o1", "Elsewhere")]), 100);
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        200,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 300);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![ring("s1", "Rare", json!({}))],
        400,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard",
                "equipment": [ring("ch1", "Magic", json!({}))] }),
        410,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Other",
        "o1",
        "Elsewhere",
        vec![ring("o-r", "Rare", json!({}))],
        420,
    );
    let corpus = load(&s, Some("pc"));
    // a stash item and a character item: the older of the two lists
    let a = asked_at(&corpus, json!({ "query": { "text": "league=Standard" } }));
    assert_eq!(ids(&a), ["ch1", "s1"]);
    assert_eq!(
        (&a["total"]["places"], &a["total"]["list_seen"]),
        (&json!(2), &json!(200))
    );
    assert_eq!(a["scope"]["list_seen"], 200);
    // stash items of one league alone: that league's tab list, where the
    // scope narrows to the league's lists, the characters' among them
    let a = asked_at(
        &corpus,
        json!({ "query": { "text": "league=Standard rarity=rare" } }),
    );
    assert_eq!(ids(&a), ["s1"]);
    assert_eq!(
        (&a["total"]["list_seen"], &a["scope"]["list_seen"]),
        (&json!(300), &json!(200))
    );
}

// ---- C204: a scope that names places ---------------------------------------

/// The scope's fixture: pc Standard's tabs `t1` (two Two-Stone Rings and
/// a ring whose base the class table lacks), `t2`, the map tab `m1` with
/// an item of its own and its pages `s1` and `s2`, the folder `f1`'s
/// `c1`, and `t3` never fetched; one tab id under two spellings of a
/// league (`t1` in `standard`) and under two leagues (`t2` in Hardcore);
/// one coordinate held in two realms (poe2 Standard's `t1`); and the
/// character `ch1`, all with matching items outside any one place.
fn scoped_world() -> FactsWriter {
    use acquisition_store::Endpoint;
    let mut s = store();
    let at = |ilvl: u64| json!({ "ilvl": ilvl });
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([
            tab("t1", "Rings"),
            tab("t2", "Dump"),
            { "id": "m1", "name": "Maps", "type": "MapStash" },
            { "id": "f1", "name": "Old", "type": "Folder", "children": [
                { "id": "c1", "name": "Old 1", "type": "PremiumStash" } ] },
            tab("t3", "Never"),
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
            item("r1", "Doom Loop", "Two-Stone Ring", "Rare", at(84)),
            item("r2", "", "Two-Stone Ring", "Magic", at(70)),
            item("u1", "Odd", "Odd Band", "Rare", at(60)),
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
            item("d1", "Grim Knot", "Iron Ring", "Rare", at(50)),
            item("d2", "Kaom's Heart", "Glorious Plate", "Unique", at(86)),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "c1",
        "Old 1",
        vec![item("o1", "Grim Knot", "Iron Ring", "Rare", at(83))],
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
    let map = |id: &str, ilvl: u64| item(id, "", "Crimson Temple Map", "Normal", at(ilvl));
    stash(
        "m1",
        None,
        json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [map("map0", 75)],
            "children": [
            { "id": "s1", "name": "Tier 16", "type": "MapStash", "parent": "m1", "metadata": { "items": 2 } },
            { "id": "s2", "name": "Tier 15", "type": "MapStash", "parent": "m1", "metadata": { "items": 1 } } ] } }),
    );
    stash(
        "m1",
        Some("s1"),
        json!({ "stash": { "id": "s1", "name": "Tier 16", "type": "MapStash", "parent": "m1",
                           "items": [map("map1", 80), map("map2", 81)] } }),
    );
    stash(
        "m1",
        Some("s2"),
        json!({ "stash": { "id": "s2", "name": "Tier 15", "type": "MapStash", "parent": "m1",
                           "items": [map("map3", 82)] } }),
    );
    for (realm, league, id, items) in [
        (
            "pc",
            "standard",
            "t1",
            vec![item("x1", "Doom Loop", "Two-Stone Ring", "Rare", at(84))],
        ),
        (
            "pc",
            "Hardcore",
            "t2",
            vec![item("h1", "Grim Knot", "Iron Ring", "Rare", at(85))],
        ),
        (
            "poe2",
            "Standard",
            "t1",
            vec![item("p1", "Grim Knot", "Iron Ring", "Rare", at(77))],
        ),
    ] {
        list_tabs(&mut s, realm, league, json!([tab(id, "Rings")]), 10);
        fetch_tab(&mut s, realm, league, id, "Rings", items, 20);
    }
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "ch1", "name": "Exile", "league": "Standard", "level": 90 }]),
        10,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "ch1", "name": "Exile", "league": "Standard", "level": 90,
                "inventory": [item("i1", "Grim Knot", "Iron Ring", "Rare", at(79))], "equipment": [] }),
        20,
    );
    s
}

/// A stash place of a scope, in a realm where one is named.
fn stash_at(realm: Option<&str>, league: &str, id: &str) -> Value {
    let mut place = json!({ "kind": "stash", "id": id, "league": league });
    if let Some(realm) = realm {
        place["realm"] = json!(realm);
    }
    place
}

/// A character place of a scope.
fn character_at(realm: Option<&str>, id: &str) -> Value {
    let mut place = json!({ "kind": "character", "id": id });
    if let Some(realm) = realm {
        place["realm"] = json!(realm);
    }
    place
}

/// A request over `realm` scoped to `places`, every row listed, sorted
/// by `sort` where one is named.
fn scoped(realm: &str, places: &[Value], query: &str, sort: Option<(&str, bool)>) -> Request {
    let mut rows = json!({ "limit": 1000 });
    if let Some((by, desc)) = sort {
        rows["sort"] = json!(by);
        rows["desc"] = json!(desc);
    }
    serde_json::from_value(json!({
        "scope": { "realm": realm, "places": places },
        "query": { "text": query },
        "view": { "rows": rows },
    }))
    .unwrap()
}

/// A place's terms, as the places document of its realm and league
/// spells them (`counts::place_terms`, whose twins are the realm's
/// listings): a tab's or a page's request unasked, a character's `id:`.
fn terms_of(s: &Store, realm: &str, place: &Value) -> Option<String> {
    let id = place["id"].as_str().unwrap();
    match place["kind"].as_str().unwrap() {
        "character" => Some(format!("id:{id}")),
        _ => {
            let league = place["league"].as_str().unwrap();
            let doc = places(
                s,
                Listed::Tabs,
                realm,
                league,
                &acquisition_search::places::Asking::default(),
                0,
            )
            .ok()?;
            let place = doc.every().into_iter().find(|p| p.id() == id)?;
            place.request.as_ref()?.query.text.clone()
        }
    }
}

/// Each row's realm and id, in order.
fn placed_ids(answer: &Value) -> Vec<(String, String)> {
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["place"]["realm"].as_str().unwrap().to_string(),
                r["id"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// C204's property: an answer scoped to places holds, within each realm,
/// the rows — in the order — of the answer whose query puts the places'
/// terms, joined by `or`, before the same query, and its total and its
/// undecided are that answer's (a place covers the items lying in it and
/// its pages; the one exception, an item whose own id is a place's id
/// lying elsewhere, which an `id:` term selects, no GGG id space makes and
/// no fixture here holds); under all realms, each realm's so, in
/// the one order of the answer over every realm. Over sets of places —
/// a tab, a tab of pages, a tab with one of its pages, a page, a tab in
/// a folder, one id under two spellings of a league and under two
/// leagues, a character beside a tab, a place not held, and one
/// coordinate in two realms — queries, and sorts.
#[test]
fn c204_a_scope_of_places_answers_what_their_terms_select_before_the_query() {
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    let all = load(&s, Some("all"));
    let st = |league: &str, id: &str| stash_at(None, league, id);
    let one_realm: Vec<Vec<Value>> = vec![
        vec![st("Standard", "t1")],
        vec![st("Standard", "m1")],
        vec![st("Standard", "m1"), st("Standard", "s1")],
        vec![st("Standard", "s2")],
        vec![st("Standard", "c1")],
        vec![st("standard", "t1")],
        vec![st("Standard", "t1"), st("standard", "t1")],
        vec![st("Hardcore", "t2"), st("Standard", "t2")],
        vec![character_at(None, "ch1"), st("Standard", "t1")],
        vec![st("Standard", "zz"), st("Standard", "t1")],
        vec![st("Standard", "t3")],
    ];
    let queries = [
        "",
        "rarity=rare",
        "class=rings",
        "ilvl>=80",
        "rarity=normal ilvl>=76",
    ];
    let sorts = [None, Some(("ilvl", true)), Some(("ilvl", false))];
    // the reference over one realm: the places' terms or-ed, before the
    // query
    let reference = |realm: &str, places: &[Value], query: &str, sort| {
        let terms: Vec<String> = places
            .iter()
            .filter_map(|p| terms_of(&s, realm, p))
            .map(|t| format!("({t})"))
            .collect();
        let text = match (terms.is_empty(), query.is_empty()) {
            (true, _) => return None,
            (false, true) => terms.join(" or "),
            (false, false) => format!("({}) ({query})", terms.join(" or ")),
        };
        let corpus = load(&s, Some(realm));
        Some(as_json(
            &answer(&corpus, &scoped(realm, &[], &text, sort)).unwrap(),
        ))
    };
    for places in &one_realm {
        for query in queries {
            for sort in sorts {
                let asked = as_json(&answer(&pc, &scoped("pc", places, query, sort)).unwrap());
                let said = format!("{places:?} {query:?} {sort:?}");
                match reference("pc", places, query, sort) {
                    Some(expected) => {
                        assert_eq!(in_order(&asked), in_order(&expected), "{said}");
                        assert_eq!(
                            asked["total"]["matched"], expected["total"]["matched"],
                            "{said}"
                        );
                        assert_eq!(
                            asked["total"]["undecided"]["count"],
                            expected["total"]["undecided"]["count"],
                            "{said}"
                        );
                    }
                    None => assert_eq!(asked["total"]["matched"], 0, "{said}"),
                }
            }
        }
    }
    // under all realms: each realm's places so, in the one order
    let at = |realm: &str, league: &str, id: &str| stash_at(Some(realm), league, id);
    let all_realms: Vec<Vec<Value>> = vec![
        vec![at("pc", "Standard", "t1"), at("poe2", "Standard", "t1")],
        vec![at("poe2", "Standard", "t1")],
        vec![at("pc", "Standard", "m1"), character_at(Some("pc"), "ch1")],
        vec![at("pc", "Hardcore", "t2"), at("poe2", "Standard", "t1")],
    ];
    for places in &all_realms {
        for query in queries {
            for sort in sorts {
                let asked = as_json(&answer(&all, &scoped("all", places, query, sort)).unwrap());
                let said = format!("{places:?} {query:?} {sort:?}");
                let mut wanted = std::collections::HashSet::new();
                for realm in ["pc", "poe2"] {
                    let of: Vec<Value> = places
                        .iter()
                        .filter(|p| p["realm"] == realm)
                        .map(|p| {
                            let mut p = p.clone();
                            p.as_object_mut().unwrap().shift_remove("realm");
                            p
                        })
                        .collect();
                    if let Some(expected) = reference(realm, &of, query, sort) {
                        wanted.extend(placed_ids(&expected));
                    }
                }
                let whole = as_json(&answer(&all, &scoped("all", &[], query, sort)).unwrap());
                let ordered: Vec<(String, String)> = placed_ids(&whole)
                    .into_iter()
                    .filter(|at| wanted.contains(at))
                    .collect();
                assert_eq!(placed_ids(&asked), ordered, "{said}");
                assert_eq!(asked["total"]["matched"], ordered.len(), "{said}");
            }
        }
    }
}

/// C204, worked by hand over the scope's fixture: the scope block, each
/// term's four counts, the total and the undecided are of the places
/// alone. `m1` and `c1`: map0 (normal, 75), map1 (80) and map2 (81) in
/// `s1`, map3 (82) in `s2`, o1 (rare, 83) in `c1` — five items, four
/// locations fetched; `rarity=normal` matches four and fails one,
/// `ilvl>=80` matches four and fails one, and three match both. `t1`
/// under `class=rings`: two rings and one base the class table lacks,
/// undecided. A place not held is said and refuses nothing; a tab never
/// fetched is a location never fetched.
#[test]
fn c204_a_scope_of_places_counts_those_places_alone() {
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    let st = |id: &str| stash_at(None, "Standard", id);
    let a = as_json(
        &answer(
            &pc,
            &scoped("pc", &[st("m1"), st("c1")], "rarity=normal ilvl>=80", None),
        )
        .unwrap(),
    );
    assert_eq!(in_order(&a), ["map1", "map2", "map3"], "{a}");
    assert_eq!(a["total"]["matched"], 3);
    assert_eq!(a["total"]["undecided"]["count"], 0);
    assert_eq!(counts(&a["terms"][0]), [4, 1, 0, 0], "{}", a["terms"][0]);
    assert_eq!(counts(&a["terms"][1]), [4, 1, 0, 0], "{}", a["terms"][1]);
    let scope = &a["scope"];
    assert_eq!(
        (
            &scope["items"],
            &scope["fetched"],
            &scope["never_fetched"],
            &scope["folders"]
        ),
        (&json!(5), &json!(4), &json!(0), &json!(0)),
        "{scope}"
    );
    assert_eq!(scope["places"], json!([st("m1"), st("c1")]), "{scope}");
    assert!(scope.get("places_not_held").is_none(), "{scope}");

    let a = as_json(&answer(&pc, &scoped("pc", &[st("t1")], "class=rings", None)).unwrap());
    assert_eq!(in_order(&a), ["r1", "r2"]);
    assert_eq!(counts(&a["terms"][0]), [2, 0, 0, 1], "{}", a["terms"][0]);
    assert_eq!(a["total"]["undecided"]["count"], 1);
    assert_eq!(a["scope"]["items"], 3);

    let a = as_json(&answer(&pc, &scoped("pc", &[st("zz"), st("t3")], "", None)).unwrap());
    assert_eq!(a["total"]["matched"], 0);
    assert_eq!(a["scope"]["places_not_held"], json!([st("zz")]), "{a}");
    assert_eq!(
        (&a["scope"]["items"], &a["scope"]["never_fetched"]),
        (&json!(0), &json!(1)),
        "{}",
        a["scope"]
    );
}

/// Every object of an answer that holds a request and its count: a
/// route, an offer's request beside none.
fn requests_in(value: &Value, out: &mut Vec<Value>) {
    match value {
        Value::Object(map) => {
            if map.contains_key("request") {
                out.push(value.clone());
            }
            for v in map.values() {
                requests_in(v, out);
            }
        }
        Value::Array(items) => {
            for v in items {
                requests_in(v, out);
            }
        }
        _ => {}
    }
}

/// C204: everything an answer scoped to places hands on keeps the scope —
/// every route's request, each run to its count, a counts view's
/// buckets, an explanation's forced counts, a zero answer's offers, and a
/// continuation, whose second page is the rows after the first — each of
/// those places alone where matching items lie outside them.
#[test]
fn c204_what_a_scoped_answer_hands_on_keeps_its_places() {
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    let places = [
        stash_at(None, "Standard", "m1"),
        stash_at(None, "Standard", "c1"),
    ];
    let with_routes = |mut request: Request| {
        request.view.routes = true;
        request
    };
    let check = |a: &Value| {
        let mut found = Vec::new();
        requests_in(a, &mut found);
        assert!(!found.is_empty(), "{a}");
        for held in found {
            let request: Request = serde_json::from_value(held["request"].clone()).unwrap();
            assert_eq!(
                serde_json::to_value(&request.scope.places).unwrap(),
                json!(places),
                "{held}"
            );
            if let Some(count) = held.get("count") {
                let routed = as_json(&answer(&pc, &request).unwrap());
                assert_eq!(&routed["total"]["matched"], count, "{held}");
            }
        }
    };
    // the routes of a rows answer, and its continuation
    let mut first = scoped("pc", &places, "ilvl>=76", Some(("ilvl", true)));
    let every = as_json(&answer(&pc, &first).unwrap());
    assert_eq!(in_order(&every), ["o1", "map3", "map2", "map1"], "{every}");
    // a place named again is the place named once, its first kept
    let again = [places[0].clone(), places[1].clone(), places[0].clone()];
    let twice = scoped("pc", &again, "ilvl>=76", Some(("ilvl", true)));
    assert_eq!(as_json(&answer(&pc, &twice).unwrap()), every);
    check(&as_json(&answer(&pc, &with_routes(first.clone())).unwrap()));
    if let acquisition_search::answer::Shape::Rows(rows) = &mut first.view.shape {
        rows.limit = Some(2);
    }
    let a = answer(&pc, &first).unwrap();
    let next = match &a.view {
        acquisition_search::answer::ViewOut::Rows(rows) => rows.next.clone().unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        serde_json::to_value(&next.request.scope.places).unwrap(),
        json!(places)
    );
    let second = as_json(&answer(&pc, &next.request).unwrap());
    assert_eq!(in_order(&second), ["map2", "map1"]);
    let token = acquisition_search::Request::from_token(&next.request.token()).unwrap();
    assert_eq!(token, next.request);

    // a counts view's buckets
    let counted: Request = serde_json::from_value(json!({
        "scope": { "realm": "pc", "places": places },
        "query": { "text": "ilvl>=76" },
        "view": { "counts": { "keys": ["rarity"] }, "routes": true },
    }))
    .unwrap();
    let a = as_json(&answer(&pc, &counted).unwrap());
    check(&a);

    // an explanation's forced counts, of the places alone
    let explained: Request = serde_json::from_value(json!({
        "scope": { "realm": "pc", "places": places },
        "query": { "text": "rarity=normal ilvl>=80" },
        "view": { "explain": { "path": "0" }, "routes": true },
    }))
    .unwrap();
    let a = as_json(&answer(&pc, &explained).unwrap());
    assert_eq!(
        a["view"]["explain"]["forced_true"]["matched"]["count"], 4,
        "{a}"
    );
    check(&a);

    // a zero answer's offers
    let a = as_json(
        &answer(
            &pc,
            &with_routes(scoped("pc", &places, "rarity=unique", None)),
        )
        .unwrap(),
    );
    assert_eq!(a["total"]["matched"], 0, "{a}");
    assert!(
        a["zero"]["offers"]["explain"]
            .as_array()
            .is_some_and(|o| !o.is_empty())
    );
    check(&a);
}

/// C204, the design's D4 (no window over several places): parted by the
/// location each row carries, the rows of an answer over several places
/// are, for a page, a character or a tab with no pages, that place's own
/// answer in order, and for a tab of pages the rows of its answer that
/// lie in the tab itself — under a sort and with none.
#[test]
fn c204_rows_parted_by_their_location_are_each_places_answer() {
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    let st = |id: &str| stash_at(None, "Standard", id);
    let places = [
        st("t1"),
        st("m1"),
        st("s1"),
        character_at(None, "ch1"),
        st("c1"),
    ];
    for sort in [None, Some(("ilvl", true))] {
        let a = as_json(&answer(&pc, &scoped("pc", &places, "", sort)).unwrap());
        for place in &places {
            let id = place["id"].as_str().unwrap();
            let parted: Vec<String> = a["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["place"]["id"] == id)
                .map(|r| r["id"].as_str().unwrap().to_string())
                .collect();
            let own = as_json(
                &answer(&pc, &scoped("pc", std::slice::from_ref(place), "", sort)).unwrap(),
            );
            let lying: Vec<String> = own["rows"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["place"]["id"] == id)
                .map(|r| r["id"].as_str().unwrap().to_string())
                .collect();
            assert_eq!(parted, lying, "{id} {sort:?}");
            if id != "m1" {
                assert_eq!(parted, in_order(&own), "{id}: its own answer whole");
            }
        }
    }
}

/// C204: a place's coordinate is whole, or the request is refused before
/// any item is read — a stash place with no league, a place with no
/// realm under all realms, one of another realm
/// than the search's — by the check and by an answer asked unchecked
/// alike; and under a realm the request leaves to the store, a place of
/// another realm is the corpus's mismatch.
#[test]
fn c204_a_place_short_of_its_coordinate_is_refused() {
    let request = |scope: Value| -> Request {
        serde_json::from_value(json!({ "scope": scope, "query": { "text": "" } })).unwrap()
    };
    for scope in [
        json!({ "realm": "pc", "places": [{ "kind": "stash", "id": "t1" }] }),
        json!({ "realm": "all", "places": [{ "kind": "stash", "id": "t1", "league": "Standard" }] }),
        json!({ "realm": "pc", "places": [{ "realm": "poe2", "kind": "stash", "id": "t1", "league": "Standard" }] }),
        json!({ "realm": "pc", "places": [{ "kind": "stash", "id": " ", "league": "Standard" }] }),
    ] {
        let refused = request(scope.clone()).check().unwrap_err();
        assert_eq!(
            serde_json::to_value(refused.kind).unwrap(),
            "tree",
            "{scope}"
        );
    }
    assert!(
        serde_json::from_value::<Request>(json!({
            "scope": { "places": [{ "kind": "tab", "id": "t1", "league": "Standard" }] } }))
        .is_err(),
        "a kind is stash or character"
    );
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    // an answer asked unchecked refuses it the same
    let leagueless = request(json!({ "realm": "pc", "places": [{ "kind": "stash", "id": "t1" }] }));
    assert_eq!(answer(&pc, &leagueless).unwrap_err().kind(), "tree");
    let unresolved = request(
        json!({ "places": [{ "realm": "poe2", "kind": "stash", "id": "t1", "league": "Standard" }] }),
    );
    assert_eq!(
        answer(&pc, &unresolved).unwrap_err().kind(),
        "realm_mismatch"
    );
}

/// C204: a place a row carries reads back as a scope's place. A stash
/// row's `place` and a character row's, each put into `scope.places`
/// unchanged — the keys a row's place carries beside its coordinate set
/// aside, a character's league no part of its coordinate — answer for
/// that place, as its coordinate alone does; a key no row's place
/// carries is still refused. A place with every key set, built whole so
/// a key added to it is set here too, reads back as its coordinate
/// (#367).
#[test]
fn c204_a_rows_place_read_back_is_a_scope_place() {
    let s = scoped_world();
    let pc = load(&s, Some("pc"));
    let every = as_json(&answer(&pc, &scoped("pc", &[], "", None)).unwrap());
    let row_place = |id: &str| -> Value {
        every["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["place"]["id"] == id)
            .map(|r| r["place"].clone())
            .unwrap_or_else(|| panic!("no row in {id}"))
    };
    for (id, coordinate) in [
        ("s1", stash_at(None, "Standard", "s1")),
        ("ch1", character_at(None, "ch1")),
    ] {
        let carried = row_place(id);
        assert!(
            carried.get("name").is_some(),
            "a row's place whole: {carried}"
        );
        let whole =
            as_json(&answer(&pc, &scoped("pc", std::slice::from_ref(&carried), "", None)).unwrap());
        let alone = as_json(
            &answer(
                &pc,
                &scoped("pc", std::slice::from_ref(&coordinate), "", None),
            )
            .unwrap(),
        );
        assert!(!in_order(&whole).is_empty(), "{id}");
        assert_eq!(in_order(&whole), in_order(&alone), "{id}");
        assert_eq!(whole["scope"]["places"], json!([coordinate]), "{id}");
    }
    assert!(
        serde_json::from_value::<Request>(json!({ "scope": { "places": [
            { "kind": "stash", "id": "t1", "league": "Standard", "leauge": "Standard" } ] } }))
        .is_err(),
        "a key no row's place carries"
    );
    let named = || acquisition_search::corpus::Named {
        id: "n".into(),
        name: Some("N".into()),
    };
    let every_key = acquisition_search::corpus::Place {
        realm: "pc".into(),
        league: Some("Standard".into()),
        kind: "stash".into(),
        id: "s1".into(),
        name: Some("Gear".into()),
        tab_type: Some("NormalStash".into()),
        parent: Some(named()),
        container: Some("stash".into()),
        socketed_in: Some(named()),
        cell: Some(acquisition_search::derive::Cell { x: 1, y: 2 }),
        fetched_at: Some(60),
        fetched_at_age: Some("1m ago".into()),
        public: Some(true),
        remove_only: Some(false),
    };
    let read: ScopePlace = serde_json::from_value(serde_json::to_value(&every_key).unwrap())
        .expect("every key a row's place carries is read");
    assert_eq!(
        serde_json::to_value(read).unwrap(),
        json!({ "realm": "pc", "kind": "stash", "id": "s1", "league": "Standard" })
    );
}

/// C204: a place is held where the corpus holds it or one of its pages,
/// whatever the membership: a map tab its listing retired, asked with the
/// removed items, is held where its pages' items answer, and they are
/// its rows.
#[test]
fn c204_a_retired_tab_is_held_by_its_pages() {
    use acquisition_store::Endpoint;
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "m9", "name": "Maps", "type": "MapStash" }]),
        10,
    );
    let mut stash = |sub: Option<&str>, body: Value| {
        s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "m9".into(),
                sub: sub.map(str::to_string),
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &body,
            20,
        )
        .unwrap();
    };
    stash(
        None,
        json!({ "stash": { "id": "m9", "name": "Maps", "type": "MapStash", "items": [],
            "children": [{ "id": "p9", "name": "Tier 1", "type": "MapStash", "parent": "m9",
                           "metadata": { "items": 1 } }] } }),
    );
    stash(
        Some("p9"),
        json!({ "stash": { "id": "p9", "name": "Tier 1", "type": "MapStash", "parent": "m9",
                           "items": [item("old", "", "Crimson Temple Map", "Normal", json!({}))] } }),
    );
    // the listing no longer names the map tab: it and its page retire
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 30);
    let intent = intent(&s);
    let all = held_to_fresh(
        acquisition_search::Corpus::load_of(
            &s,
            &intent,
            Some(&acquisition_search::Realm::parse("pc").unwrap()),
            Membership::All,
        )
        .unwrap(),
        &s,
        &intent,
    );
    let mut asked = scoped("pc", &[stash_at(None, "Standard", "m9")], "", None);
    asked.scope.membership = Membership::All;
    let a = as_json(&answer(&all, &asked).unwrap());
    assert_eq!(in_order(&a), ["old"], "{a}");
    assert!(
        a["scope"].get("places_not_held").is_none(),
        "{}",
        a["scope"]
    );
}

/// C204: under places every part of the scope block is of the places
/// asked: its listing age is their listing bases' alone, with or without
/// a term that names their league — the stash list seen at 100, the
/// character list at 10, and a scope of one stash tab.
#[test]
fn c204_a_scope_of_places_lists_its_own_listing_age() {
    let mut s = store();
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "ch1", "name": "Exile", "league": "Standard", "level": 90 }]),
        10,
    );
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 100);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "Rings",
        vec![item("r1", "Doom Loop", "Two-Stone Ring", "Rare", json!({}))],
        110,
    );
    let pc = load(&s, Some("pc"));
    let places = [stash_at(None, "Standard", "t1")];
    let seen: Vec<Value> = ["", "league=Standard"]
        .into_iter()
        .map(|query| {
            as_json(&answer(&pc, &scoped("pc", &places, query, None)).unwrap())["scope"]
                ["list_seen"]
                .clone()
        })
        .collect();
    assert_eq!(seen, [json!(100), json!(100)]);
}

// ---- an answer on several workers ----------------------------------------------------------

/// One tab of pc Standard holding `items`, each at its own cell in the
/// order given, so the corpus holds them in that order.
fn one_tab(items: Vec<Value>) -> Corpus {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "Rings")]), 10);
    let items = items
        .into_iter()
        .enumerate()
        .map(|(x, mut body)| {
            body["x"] = json!(x);
            body
        })
        .collect();
    fetch_tab(&mut s, "pc", "Standard", "t1", "Rings", items, 20);
    load(&s, Some("pc"))
}

/// An answer evaluated on several workers is the one pass's, whole: over
/// a scope of no item, where it still has the query's shape, every term
/// counted at nothing; and over two places named with a matching item in
/// the place between them, which is no run's.
#[test]
fn an_answer_on_several_workers_is_the_one_pass_over_any_scope() {
    let empty = load(&store(), Some("pc"));
    let a = on_workers(&empty, &request(WORKED), &[2, 3, 8]).unwrap();
    assert_eq!(a["total"]["matched"], 0);
    let terms = a["terms"].as_array().unwrap();
    assert_eq!(terms.len(), 5);
    assert!(terms.iter().all(|t| counts(t) == [0, 0, 0, 0]), "{terms:?}");

    // t1's r1, r2 and r4, then t2's r3, then t3's magic m1
    let corpus = load(&three_tabs(), Some("pc"));
    let between: Request = serde_json::from_value(json!({
        "scope": { "realm": "pc", "places": [
            { "kind": "stash", "id": "t1", "league": "Standard" },
            { "kind": "stash", "id": "t3", "league": "Standard" },
        ] },
        "query": { "text": "rarity=rare" },
    }))
    .unwrap();
    for workers in [2, 3, 4, 8] {
        let a = on_workers(&corpus, &between, &[workers]).unwrap();
        assert_eq!(in_order(&a), ["r1", "r2", "r4"]);
        assert_eq!(counts(&a["terms"][0]), [3, 1, 0, 0]);
    }

    // a count's buckets and their sums, of every item and of the two
    // places; and of rings each of its own level, one of a base no table
    // holds, so a bucket's sum and its unread are joined across runs
    let counted = |places: Value, keys: Value| -> Request {
        serde_json::from_value(json!({
            "scope": { "realm": "pc", "places": places },
            "query": { "text": "" },
            "view": { "counts": { "keys": keys, "sum": "ilvl" } },
        }))
        .unwrap()
    };
    let keys = json!(["rarity", "class", "tab", "league"]);
    for places in [
        json!([]),
        serde_json::to_value(&between.scope.places).unwrap(),
    ] {
        let a = on_workers(&corpus, &counted(places, keys.clone()), &[2, 3, 4, 8]).unwrap();
        let tables = a["view"]["counts"]["tables"].as_array().unwrap();
        assert_eq!(tables.len(), 4, "{a}");
    }
    let levelled = one_tab(
        (60..70)
            .map(|level| {
                let id = format!("l{level}");
                match level {
                    63 => item(
                        &id,
                        "Ring",
                        "Mystery Ring",
                        "Rare",
                        json!({ "ilvl": level }),
                    ),
                    _ => ring(&id, "Rare", json!({ "ilvl": level })),
                }
            })
            .collect(),
    );
    let a = on_workers(&levelled, &counted(json!([]), keys), &[2, 3, 4, 8]).unwrap();
    let class = &a["view"]["counts"]["tables"][1]["buckets"];
    assert_eq!(class[0]["sum"]["value"], 582, "{a}");
    assert_eq!(class[1]["tally"][0]["items"], 1, "{a}");
}

/// Two kinds of reason an item is undecided, met on four rings at two
/// workers: the class of a base no table holds on the first and the
/// last, one in each run, and an implicit array that is none on the
/// third, the second run's first. Each is said once, in the order one
/// pass meets them, the class first, and its example is the first item
/// that met it — the first run's, never the second's.
#[test]
fn an_undecided_reason_met_in_two_runs_is_said_once_by_its_first_item() {
    let mystery = |id: &str| {
        item(
            id,
            &format!("Ring {id}"),
            "Mystery Ring",
            "Rare",
            json!({ "explicitMods": lines(&[95], 65) }),
        )
    };
    let corpus = one_tab(vec![
        mystery("u0"),
        ring("u1", "Rare", json!({ "explicitMods": lines(&[95], 65) })),
        ring(
            "u2",
            "Rare",
            json!({ "implicitMods": "unreadable", "explicitMods": lines(&[95], 65) }),
        ),
        mystery("u3"),
    ]);
    for workers in [2, 3, 4, 5] {
        let a = on_workers(&corpus, &request(WORKED), &[workers]).unwrap();
        assert_eq!(in_order(&a), ["u1"]);
        assert_eq!(a["total"]["undecided"]["count"], 3);
        let why: Vec<(&Value, &Value)> = a["total"]["undecided_reasons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (&r["unread"], &r["example"]["id"]))
            .collect();
        assert_eq!(
            why,
            [
                (&json!("the class: base not in the table"), &json!("u0")),
                (&json!("implicit lines"), &json!("u2")),
            ],
            "{workers} workers"
        );
    }
}

/// What a term's selector resolved to, at two workers over four rings: a
/// fire resistance on the first and the third, one in each run, and a
/// cold resistance on the last alone. Each value is counted by the items
/// that carry it over the whole scope, as one pass counts it.
#[test]
fn a_resolved_value_met_in_two_runs_counts_the_items_of_both() {
    let corpus = one_tab(vec![
        ring(
            "v0",
            "Rare",
            json!({ "explicitMods": ["+30% to Fire Resistance"] }),
        ),
        ring(
            "v1",
            "Rare",
            json!({ "explicitMods": ["+30 to maximum Life"] }),
        ),
        ring(
            "v2",
            "Rare",
            json!({ "explicitMods": ["+20% to Fire Resistance"] }),
        ),
        ring(
            "v3",
            "Rare",
            json!({ "explicitMods": ["+25% to Cold Resistance"] }),
        ),
    ]);
    for workers in [2, 3, 4] {
        let a = on_workers(&corpus, &request("line(template:resistance)"), &[workers]).unwrap();
        assert_eq!(
            a["terms"][0]["resolved"]["values"],
            json!([
                { "value": "#% to Fire Resistance", "items": 2 },
                { "value": "#% to Cold Resistance", "items": 1 },
            ]),
            "{workers} workers"
        );
    }
}
