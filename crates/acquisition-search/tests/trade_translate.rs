//! The translation (C113; `trade/translate.rs`), through the crate's
//! boundary: a decoded site search in, the text and the report out, the
//! text asked of items.
//!
//! - **Every fixture** (`trade-translate.toml`, its expected texts worked by
//!   hand from the catalogue's rows): the text, the scope, every clause's
//!   status, the fidelity and the remainder; the guard, checked here
//!   apart from the module's own check; a reported-only clause absent
//!   from the text and present in the report; and the text asked of its
//!   items — every match matches and no fail does, a fail being what a
//!   weaker reading would take.
//! - **Every catalogue row has a fixture**: the rows the fixtures' reports
//!   read, and the few no clause reads (the decoder's, the empty group).
//! - **Every stat id of the table translates**, alone and with a bound,
//!   and the statuses are what the catalogue's header counts.
//! - **A generated site query** — filters, groups and ids drawn from the
//!   catalogue and the stat table — translates, its text binds, its
//!   print reads back to the same tree, and the guard holds; and as a
//!   request's query, alone and beside its own text, it reads as the
//!   same translation.

use crate::common;

use std::collections::{BTreeMap, BTreeSet};

use acquisition_search::answer::QueryInput;
use acquisition_search::trade::translate::{Status, Translation};
use acquisition_search::tree::{self, Node};
use acquisition_search::{
    ErrorKind, decode, decode_json, from_json, parse_query, print, translate, translate_in,
};
use common::generated::{config, site_query};
use common::routes::{Ids, members};
use common::*;
use proptest::prelude::*;
use serde::Deserialize;
use serde_json::Value as Json;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Cases {
    case: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    query: Option<String>,
    #[serde(default)]
    covers: Vec<String>,
    #[serde(default)]
    realm: Option<String>,
    text: String,
    fidelity: String,
    statuses: BTreeMap<String, String>,
    #[serde(default)]
    matches: Vec<String>,
    #[serde(default)]
    fails: Vec<String>,
    #[serde(default)]
    others: BTreeMap<String, Other>,
    /// Words the report gives a clause, by where it stands: each among
    /// the clause's notes.
    #[serde(default)]
    notes: BTreeMap<String, Vec<String>>,
}

/// An ambiguous clause's other reading as a case works it by hand
/// (C119): the fragment, and the case's items it adds and drops — by
/// their ids, `m<n>` and `f<n>` — against the text as run.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Other {
    reading: String,
    #[serde(default)]
    adds: Vec<String>,
    #[serde(default)]
    drops: Vec<String>,
}

#[derive(Deserialize)]
struct Captured {
    search: Vec<Search>,
}

#[derive(Deserialize)]
struct Search {
    name: String,
    id: String,
}

fn cases() -> Vec<Case> {
    toml::from_str::<Cases>(include_str!("trade-translate.toml"))
        .unwrap()
        .case
}

/// A case's input: its URL with each `{q…}` the captured id, or its JSON.
fn input(case: &Case) -> String {
    match (&case.url, &case.query) {
        (Some(url), None) => {
            let captured: Captured = toml::from_str(include_str!("trade-decode.toml")).unwrap();
            let mut url = url.clone();
            // the longest names first, so `{q2b}` is never read as `{q2}`
            let mut searches = captured.search;
            searches.sort_by_key(|s| std::cmp::Reverse(s.name.len()));
            for s in searches {
                url = url.replace(&format!("{{{}}}", s.name), &s.id);
            }
            url
        }
        (None, Some(query)) => query.clone(),
        _ => panic!("{}: a URL or a query, one", case.name),
    }
}

fn word(status: Status) -> String {
    serde_json::to_value(status)
        .unwrap()
        .as_str()
        .unwrap()
        .to_string()
}

/// C113's guard, read off the report alone (the module's own check is
/// apart): every running clause owns one path of the tree or is one the
/// tree gives none — an `and` or `if` group, a group none of whose
/// filters runs, a filter inside a weighted sum; no path twice; every path of the tree under a clause's; a clause
/// that does not run owns none and writes nothing.
fn guard(t: &Translation) -> Result<(), String> {
    let report = serde_json::to_value(t).unwrap();
    let root = from_json(&report["tree"]).map_err(|e| e.to_string())?;
    let printed: BTreeMap<String, String> = tree::nodes(&root)
        .into_iter()
        .map(|p| (p.path, p.text))
        .collect();
    let under = |p: &str, o: &str| o.is_empty() || p == o || p.starts_with(&format!("{o}."));
    let by_at: BTreeMap<&str, &acquisition_search::trade::translate::Clause> =
        t.clauses.iter().map(|c| (c.at.as_str(), c)).collect();
    // a group's clause is the one whose deciding row is a group type's
    let group_row = |at: &str| {
        by_at
            .get(at)
            .and_then(|c| c.rows.first())
            .filter(|r| r.starts_with("stats."))
            .map(String::as_str)
    };
    let mut owned: BTreeSet<&str> = BTreeSet::new();
    for c in &t.clauses {
        if !c.status.runs() {
            if c.path.is_some() || c.term.is_some() {
                return Err(format!("{} does not run and writes {:?}", c.at, c.term));
            }
            continue;
        }
        let group_of = c.at.rsplit_once('.').map(|(g, _)| g).unwrap_or("");
        match &c.path {
            Some(path) => {
                let text = if path.is_empty() {
                    print(&root)
                } else {
                    printed
                        .get(path)
                        .cloned()
                        .ok_or_else(|| format!("{} owns {path:?}, no path of the tree", c.at))?
                };
                if !owned.insert(path) {
                    return Err(format!("{path:?} owned twice"));
                }
                // a filter of a group that writes a node lies inside it
                if c.at.starts_with("stats.")
                    && let Some(gp) = by_at.get(group_of).and_then(|g| g.path.as_deref())
                    && (path == gp || !under(path, gp))
                {
                    return Err(format!(
                        "{} at {path:?} is outside its group's {gp:?}",
                        c.at
                    ));
                }
                if c.term.as_deref() != Some(text.as_str()) {
                    return Err(format!("{}'s term is not its node's text", c.at));
                }
            }
            None => {
                let inside = format!("{}.", c.at);
                let none_runs = || {
                    !t.clauses
                        .iter()
                        .any(|f| f.at.starts_with(&inside) && f.status.runs())
                };
                // a count or a weighted sum with no bound of its own writes
                // no node of its own (t37, t38), the latter where one stat
                // is its presence alone
                let unbounded = by_at.get(c.at.as_str()).is_some_and(|g| {
                    ["min", "max"]
                        .iter()
                        .all(|k| g.site["value"].get(k).is_none_or(Json::is_null))
                });
                let running = t
                    .clauses
                    .iter()
                    .filter(|f| f.at.starts_with(&inside) && f.status.runs())
                    .count();
                let ownless = matches!(group_row(&c.at), Some("stats.and" | "stats.if"))
                    || (group_row(&c.at) == Some("stats.count") && unbounded)
                    || (matches!(group_row(&c.at), Some("stats.weight" | "stats.weight2"))
                        && unbounded
                        && running == 1)
                    || (group_row(&c.at).is_some() && none_runs())
                    // a filter of a group whose own pair runs backwards:
                    // the group matches nothing and is the one node
                    || by_at
                        .get(group_of)
                        .is_some_and(|g| g.rows.iter().any(|r| r == "query.inverted"))
                    || (matches!(group_row(group_of), Some("stats.weight" | "stats.weight2"))
                        && !by_at.get(group_of).is_some_and(|g| {
                            ["min", "max"]
                                .iter()
                                .all(|k| g.site["value"].get(k).is_none_or(Json::is_null))
                        }));
                if !ownless {
                    return Err(format!("{} runs and owns no path", c.at));
                }
            }
        }
    }
    let owner_of = |p: &str| {
        owned.contains("")
            || owned.contains(p)
            || p.match_indices('.').any(|(at, _)| owned.contains(&p[..at]))
    };
    if let Some(stray) = printed.keys().find(|p| !owner_of(p)) {
        return Err(format!("{stray:?} is no clause's"));
    }
    Ok(())
}

/// What every translation holds, fixture or generated: the text binds and
/// reads back to the tree it was printed from; the remainder is the
/// unsupported clauses; the fidelity is the worst status; the guard.
fn holds(t: &Translation) -> Result<(), String> {
    let bound = parse_query(&t.text).map_err(|e| format!("`{}` is refused: {e}", t.text))?;
    if bound.tree() != &t.tree {
        return Err(format!("`{}` does not read back as its tree", t.text));
    }
    if print(bound.tree()) != t.text {
        return Err(format!("`{}` does not print back as itself", t.text));
    }
    let unsupported: Vec<&str> = t
        .clauses
        .iter()
        .filter(|c| c.status == Status::Unsupported)
        .map(|c| c.at.as_str())
        .collect();
    if t.remainder.iter().map(String::as_str).collect::<Vec<_>>() != unsupported {
        return Err("the remainder is not the unsupported clauses".to_string());
    }
    let fidelity = if !unsupported.is_empty() {
        "partial"
    } else if t.clauses.iter().any(|c| c.status == Status::Ambiguous) {
        "ambiguous"
    } else {
        "exact"
    };
    let said = serde_json::to_value(t.fidelity).unwrap();
    if said != fidelity {
        return Err(format!(
            "fidelity {said}, where the statuses say {fidelity}"
        ));
    }
    guard(t)
}

/// The fixture's items, each in its league's tab, ids `m<n>` and `f<n>`.
fn store_of(case: &Case) -> acquisition_store::FactsWriter {
    let mut s = store();
    let mut by_league: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for (prefix, bodies) in [("m", &case.matches), ("f", &case.fails)] {
        for (n, body) in bodies.iter().enumerate() {
            let mut more: Value = serde_json::from_str(body)
                .unwrap_or_else(|e| panic!("{}: an item is no JSON: {e}", case.name));
            let league = more
                .as_object_mut()
                .unwrap()
                .shift_remove("_league")
                .and_then(|l| l.as_str().map(str::to_string))
                .unwrap_or_else(|| "Standard".to_string());
            let id = format!("{prefix}{n}");
            by_league
                .entry(league)
                .or_default()
                .push(item(&id, "", "Iron Ring", "Rare", more));
        }
    }
    for (league, items) in by_league {
        let tab_id = format!("t-{league}");
        list_tabs(&mut s, "pc", &league, json!([tab(&tab_id, "Tab")]), 10);
        fetch_tab(&mut s, "pc", &league, &tab_id, "Tab", items, 20);
    }
    s
}

/// C113: every fixture translates to its text, its scope, its
/// statuses and its fidelity, worked by hand; the guard holds; and the
/// text, asked of the fixture's items, matches every match and no fail.
#[test]
fn c113_every_fixture_translates_as_worked_by_hand() {
    let cases = cases();
    assert!(cases.len() >= 80, "{} cases", cases.len());
    for case in &cases {
        worked_by_hand(case);
    }
}

/// The fixture named, translated and asked as every fixture is.
fn sat(name: &str) {
    let cases = cases();
    let case = cases
        .iter()
        .find(|c| c.name.starts_with(name))
        .unwrap_or_else(|| panic!("no fixture {name}"));
    worked_by_hand(case);
}

/// Round x (2026-10-18; the owner: "accepted"): a digit the site writes in
/// a stat's text is a number of the line, never the id's wording. x01 and
/// x03 fetched twenty Blight-ravaged maps displaying `at 50% value …
/// Anointed up to 9 times` under the id whose text writes 25% and 3; a
/// bound compares the site's own `#` and never the digit — t30's minimum
/// of 15 found 16 `per 10 Strength`, t31's maximum of 12 found 10; and two
/// ids whose texts differ in such a digit alone are one line, the clause
/// ambiguous with the other id named.
#[test]
fn a_written_digit_is_a_number_of_the_line() {
    sat("a written digit is a number of the line");
    sat("a written digit is never the number a bound compares");
    sat("two ids whose texts differ in a written digit alone");
    let q =
        json!({ "stats": [{ "type": "and", "filters": [{ "id": "explicit.stat_889691035" }] }] });
    let t = translate(&decode(&q.to_string()).unwrap()).unwrap();
    let c = t.clauses.iter().find(|c| c.at == "stats.0.0").unwrap();
    assert!(
        c.rows.iter().any(|r| r == "stat.text.collision"),
        "{:?}",
        c.rows
    );
    assert!(
        c.notes
            .iter()
            .any(|n| n == "the text's other id: explicit.stat_2241560081"),
        "{:?}",
        c.notes
    );
}

/// Round x (2026-10-18; the owner: "accepted"): the site compares a text
/// of exactly two `#`, no `# to #` among them, by the mean of the two, as
/// it compares a ranged line. On the Burning Ground line, 2500 Fire Damage
/// for 4 seconds or for 1, every bracket a displayed number meets found
/// nothing (t28 at 3 to 5; x04 at 4, x05 at 1, x06 at 2 to 3, x07 at 2400
/// to 2600), x14 at 1250 to 1253 found every item carrying the line, x15
/// at 1254 to 2400 none, and x13, x16 and x17 agree. The language's `avg`
/// is that mean on any template of two numbers, and on one of three it is
/// still the error that lists the slots.
#[test]
fn a_two_numbered_stat_is_compared_by_its_average() {
    sat("a text of two numbers is compared by their mean");
    sat("a text of two numbers is never compared by either");
    sat("two numbers: their mean compared");
    let s = store();
    let corpus = load(&s, Some("pc"));
    assert!(
        ask(
            &corpus,
            r##"line("# Fire Damage per second for # seconds").avg>=1250"##
        )
        .is_ok()
    );
    let e = ask(&corpus, r##"line("# of # for # seconds").avg>=1"##).unwrap_err();
    assert!(e.to_string().contains("takes: arg1, arg2, arg3"), "{e}");
}

/// Round x (2026-10-18; the owner: "accepted"): the site's `map_blighted`
/// is the `Blighted` prefix alone. Its own Blight-ravaged mark found 7,983
/// maps (x01), every one fetched `Blight-ravaged Map (Tier …)`; beside
/// `map_blighted` true it found none (x02), beside false the same 7,983
/// (x03). The clause is exact, a Blight-ravaged map outside `true` and
/// inside `false`, and carries no other reading; the mark is the same
/// shape over the `Blight-ravaged` prefix.
#[test]
fn a_blight_ravaged_map_is_not_a_blighted_one() {
    sat("a blighted map: a map, its type line's prefix");
    sat("not a blighted map");
    sat("the trade seat's T6");
    sat("a Blight-ravaged map: a map, its type line's own prefix");
    sat("not a Blight-ravaged map");
}

/// The site's Vaal filter is GGG's own mark, `is:vaal` (the 4b sitting
/// round): a Vaal gem matches and a Vaal Regalia, whose name only begins
/// so, does not, nor a corrupted Vaal gem under the `false` beside it.
#[test]
fn the_vaal_filter_is_the_vaal_mark_not_the_name() {
    sat("a vaal gem, and not");
}

/// A ranged line that is no filter of the site bounds its value as the
/// site's ranged filters do (`translate::between`): on the site's
/// Elemental DPS, for each pair — a minimum, a maximum, both, both
/// equal, both backwards — the term `between` makes is the one the
/// translation writes of the filter; neither is no term. It says nothing
/// of a pair that bounds, and of one that runs backwards its own
/// sentence, which claims nothing of the site, and the pair as the
/// site's clause names it. A comparison of its field is bound whatever
/// the pair, so a field is taken exactly where an ordered comparison of
/// it is.
#[test]
fn a_ranged_line_of_its_own_bounds_its_value_as_a_site_filter_does() {
    use acquisition_search::trade::translate::between;
    use acquisition_search::tree::Number;
    let pairs = [
        (Some(50), None, "pseudo.edps>=50"),
        (None, Some(80), "pseudo.edps<=80"),
        (Some(50), Some(80), "pseudo.edps=50..80"),
        (Some(50), Some(50), "pseudo.edps=50..50"),
        (Some(80), Some(50), "false()"),
    ];
    for (min, max, term) in pairs {
        let mut value = serde_json::Map::new();
        value.extend(min.map(|n| ("min".to_string(), json!(n))));
        value.extend(max.map(|n| ("max".to_string(), json!(n))));
        let site = translate(
            &decode_json(
                &json!({ "query": { "filters": { "weapon_filters": { "filters": {
                "edps": value } } } } }),
            )
            .unwrap(),
        )
        .unwrap();
        let made = between("pseudo.edps", min.map(Number::Int), max.map(Number::Int))
            .unwrap()
            .unwrap();
        assert_eq!(print(&made.node), term);
        assert_eq!(print(&made.node), site.text, "{min:?} {max:?}");
        match term {
            "false()" => assert_eq!(
                made.notes.last(),
                site.clauses[0].notes.last(),
                "the pair, as the site's clause names it"
            ),
            _ => assert!(made.notes.is_empty(), "{min:?} {max:?}: {:?}", made.notes),
        }
    }
    // the backwards pair's words, whole
    let made = between(
        "pseudo.cdps",
        Some(Number::Int(200)),
        Some(Number::Float(100.5)),
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        made.notes,
        [
            "A minimum above its maximum matches nothing.",
            "its minimum 200 is above its maximum 100.5",
        ]
    );
    assert_eq!(between("pseudo.cdps", None, None).unwrap(), None);
    // a field is taken where an ordered comparison of it is: a ranged
    // total's slot, bounding and backwards (`tests/ranged.rs`) …
    let avg = |min: i64, max: Option<i64>| {
        between(
            "pseudo.adds_fire.avg",
            Some(Number::Int(min)),
            max.map(Number::Int),
        )
    };
    assert_eq!(
        print(&avg(11, None).unwrap().unwrap().node),
        "pseudo.adds_fire.avg>=11"
    );
    let backwards = avg(20, Some(11)).unwrap().unwrap();
    assert_eq!(print(&backwards.node), "false()");
    assert_eq!(
        backwards.notes,
        [
            "A minimum above its maximum matches nothing.",
            "its minimum 20 is above its maximum 11",
        ]
    );
    // … and a presence alone, backwards, is the error its comparison is
    let priced = between("priced", Some(Number::Int(200)), Some(Number::Int(100)));
    assert_eq!(priced, Err(parse_query("priced>=200").unwrap_err()));
    // a value the language does not bind is its error, whatever the pair
    for (min, max) in [(None, None), (Some(1), None), (Some(200), Some(100))] {
        assert!(
            between("pseudo.nothing", min.map(Number::Int), max.map(Number::Int)).is_err(),
            "{min:?} {max:?}"
        );
    }
}

/// One fixture: its text, scope, statuses and fidelity, the guard, and
/// its items asked the text.
fn worked_by_hand(case: &Case) {
    let decoded = decode(&input(case)).unwrap_or_else(|e| panic!("{}: {e}", case.name));
    let t = translate(&decoded).unwrap_or_else(|e| panic!("{}: {e}", case.name));
    assert_eq!(t.text, case.text, "{}", case.name);
    assert_eq!(t.realm, case.realm, "{}", case.name);
    let statuses: BTreeMap<String, String> = t
        .clauses
        .iter()
        .map(|c| (c.at.clone(), word(c.status)))
        .collect();
    assert_eq!(
        statuses.len(),
        t.clauses.len(),
        "{}: an `at` twice",
        case.name
    );
    assert_eq!(statuses, case.statuses, "{}", case.name);
    for (at, notes) in &case.notes {
        let clause = t.clauses.iter().find(|c| &c.at == at).unwrap();
        for note in notes {
            assert!(
                clause.notes.contains(note),
                "{}: {at} does not say {note:?}: {:?}",
                case.name,
                clause.notes
            );
        }
    }
    assert_eq!(
        serde_json::to_value(t.fidelity).unwrap(),
        case.fidelity,
        "{}",
        case.name
    );
    holds(&t).unwrap_or_else(|e| panic!("{}: {e}", case.name));
    // a clause that does not run is in the report and nowhere in the
    // text; every clause that runs writes its term into it
    for c in &t.clauses {
        match &c.term {
            Some(term) => assert!(t.text.contains(term.as_str()), "{}: {}", case.name, c.at),
            None => assert!(
                !c.status.runs() || c.path.is_none(),
                "{}: {}",
                case.name,
                c.at
            ),
        }
        if matches!(c.status, Status::Ambiguous | Status::Unsupported) {
            assert!(!c.notes.is_empty(), "{}: {} has no note", case.name, c.at);
        }
    }
    if case.matches.is_empty() && case.fails.is_empty() {
        return;
    }
    let s = store_of(case);
    let a = as_json(&ask(&load(&s, Some("pc")), &t.text).unwrap());
    let expected: Vec<String> = (0..case.matches.len()).map(|n| format!("m{n}")).collect();
    assert_eq!(ids(&a), expected, "{}: `{}`", case.name, t.text);
    // the answer's undecided is `total.undecided` (C100); a missing key
    // fails here rather than passing as 0
    assert_eq!(
        a["total"]["undecided"]["count"].as_u64().unwrap(),
        0,
        "{}",
        case.name
    );
}

/// C119 (what an ambiguous clause risks; retired, its reason is this
/// comment): an ambiguous clause says what is at stake: its row may carry
/// the other reading, and the answer counts the items in scope that
/// reading would add or drop, with a route. The other reading is a
/// fragment in the language, with the clause's bound where it needs one,
/// applied where the clause has every property of the shape asked; a row
/// with no other reading prints nothing (C93, absent versus undecided).
/// The report (C99, the translation's report) should finish its sentence:
/// without it each ambiguity is measured by hand. This file holds the readings,
/// the counts and their routes over every fixture; what a catalogue row
/// may carry as a reading is `trade_catalogue.rs`'s.
///
/// Here, an ambiguous clause whose row carries its other reading says what
/// is at stake — every fixture's readings are the ones it works by hand,
/// and a clause with none carries none (C93: absent, never zero) — and,
/// asked over the fixture's items as the site's search, the answer counts
/// the items the reading adds and drops against the text as run, each
/// count's route returning exactly those items. The trade seat's T5 is a
/// row of its own, the sum with and without its scourge line; T4's rarity
/// carries none, 3.30 spelling its `reduced` form under a minimum in one
/// word, t30's `per # Strength` holding that form; T6's tier bound carries
/// one that moves none of its maps, each naming its tier.
#[test]
fn c119_an_ambiguous_clause_says_what_its_other_reading_adds_and_drops() {
    let mut read = 0;
    for case in &cases() {
        let t = translate(&decode(&input(case)).unwrap()).unwrap();
        let readings: BTreeMap<String, String> = t
            .clauses
            .iter()
            .filter_map(|c| c.other.as_ref().map(|o| (c.at.clone(), o.text.clone())))
            .collect();
        let expected: BTreeMap<String, String> = case
            .others
            .iter()
            .map(|(at, o)| (at.clone(), o.reading.clone()))
            .collect();
        assert_eq!(readings, expected, "{}", case.name);
        for c in t.clauses.iter().filter(|c| c.other.is_some()) {
            assert_eq!(c.status, Status::Ambiguous, "{}: {}", case.name, c.at);
        }
        if case.others.is_empty() || (case.matches.is_empty() && case.fails.is_empty()) {
            continue;
        }
        let s = store_of(case);
        let corpus = load(&s, Some("pc"));
        let request: acquisition_search::Request = serde_json::from_value(json!({
            "scope": { "realm": "pc" },
            "query": { "trade": input(case) },
            "view": { "rows": { "limit": 0 } },
        }))
        .unwrap();
        // unasked: a stake's route is one a next step hangs on (C115)
        let a = as_json(&answered(&corpus, &request).unwrap());
        for (at, other) in &case.others {
            let clause = a["query"]["trade"]["clauses"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["at"] == json!(at))
                .unwrap_or_else(|| panic!("{}: no clause {at}", case.name));
            let stake = &clause["other"];
            assert_eq!(stake["reading"], json!(other.reading), "{}", case.name);
            for (side, expected) in [("adds", &other.adds), ("drops", &other.drops)] {
                let expected: Ids = expected.iter().cloned().collect();
                assert_eq!(
                    members(&corpus, &stake[side]),
                    expected,
                    "{}: {at} {side}: {stake}",
                    case.name
                );
                read += usize::from(!expected.is_empty());
            }
        }
    }
    assert!(read >= 5, "{read} stakes read");
    // every row that carries a reading is read as one by some fixture
    let catalogue = acquisition_search::trade::catalogue::catalogue().unwrap();
    let carried: BTreeSet<&str> = catalogue
        .rows()
        .iter()
        .filter(|r| r.other.is_some())
        .map(|r| r.key.as_str())
        .collect();
    assert!(!carried.is_empty());
    let mut met: BTreeSet<&str> = BTreeSet::new();
    for case in &cases() {
        let t = translate(&decode(&input(case)).unwrap()).unwrap();
        for c in t.clauses.iter().filter(|c| c.other.is_some()) {
            met.extend(
                c.rows
                    .iter()
                    .filter_map(|r| carried.get(r.as_str()).copied()),
            );
        }
    }
    assert_eq!(met, carried, "rows whose reading no fixture reads");
}

/// C119 on several workers: what each fixture's other reading adds and
/// drops is counted against each item's truth under the query as run,
/// and asked on two workers, on three and on one an item, the answer is
/// the one pass's, whole. A fixture's items lie by id, its fails before
/// its matches, so its runs hold truths that differ: one run's taken for
/// another's would count an add or a drop on the wrong item, a count of
/// none included. A fixture of matches alone or fails alone holds one
/// truth, nothing a run could take for another's, and is passed over.
#[test]
fn c119_an_other_reading_on_several_workers_is_the_one_pass() {
    let mut asked = 0;
    let mut moved = 0;
    for case in &cases() {
        // both truths among the stored items, or nothing to split
        if case.others.is_empty() || case.matches.is_empty() || case.fails.is_empty() {
            continue;
        }
        let corpus = load(&store_of(case), Some("pc"));
        let request: acquisition_search::Request = serde_json::from_value(json!({
            "scope": { "realm": "pc" },
            "query": { "trade": input(case) },
            "view": { "rows": { "limit": 0 } },
        }))
        .unwrap();
        let items = corpus.items().len();
        let a = on_workers(&corpus, &request, &[2, 3, items])
            .unwrap_or_else(|e| panic!("{}: {e}", case.name));
        // an answer, never a refusal every count of workers shares, and
        // the stake the fixture names, so what was compared held one
        assert!(a.get("refused").is_none(), "{}: {a}", case.name);
        for (at, other) in &case.others {
            let clause = a["query"]["trade"]["clauses"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["at"] == json!(at))
                .unwrap_or_else(|| panic!("{}: no clause {at}", case.name));
            for (side, expected) in [("adds", &other.adds), ("drops", &other.drops)] {
                assert_eq!(
                    clause["other"][side]["count"],
                    json!(expected.len()),
                    "{}: {at} {side}: {clause}",
                    case.name
                );
                moved += expected.len();
            }
        }
        asked += 1;
    }
    assert!(asked >= 3, "{asked} fixtures asked");
    assert!(moved >= 1, "no other reading adds or drops an item");
}

/// C113: one test walks the catalogue — every row is read by some
/// fixture's report, or is one the decoder holds or the empty group,
/// which a fixture shows by what it covers; and a PoE2 URL is refused by
/// name before anything translates (`url.poe2`).
#[test]
fn c113_every_catalogue_row_has_a_fixture() {
    const UNREAD: [&str; 5] = ["url.realm", "url.id", "json", "query.stats", "url.poe2"];
    let mut read: BTreeSet<String> = BTreeSet::new();
    for case in cases() {
        let t = translate(&decode(&input(&case)).unwrap()).unwrap();
        for c in &t.clauses {
            read.extend(c.rows.iter().cloned());
        }
        for covered in &case.covers {
            assert!(
                UNREAD.contains(&covered.as_str()),
                "{}: {covered}",
                case.name
            );
            read.insert(covered.clone());
        }
    }
    let e = decode("https://www.pathofexile.com/trade2/search/poe2/Standard/x").unwrap_err();
    assert_eq!(e.kind, ErrorKind::Trade);
    assert!(e.message.contains("PoE1 only"), "{e}");
    read.insert("url.poe2".to_string());
    let catalogue = acquisition_search::trade::catalogue::catalogue().unwrap();
    let rows: BTreeSet<String> = catalogue.rows().iter().map(|r| r.key.clone()).collect();
    let missing: Vec<&String> = rows.difference(&read).collect();
    assert!(missing.is_empty(), "rows no fixture reads: {missing:?}");
    let unknown: Vec<&String> = read.difference(&rows).collect();
    assert!(unknown.is_empty(), "rows the catalogue lacks: {unknown:?}");
}

#[derive(Deserialize)]
struct Table {
    stat: Vec<Stat>,
}

#[derive(Deserialize)]
struct Stat {
    id: String,
    #[serde(rename = "in")]
    categories: Vec<String>,
}

/// C113: every one of the stat table's category and id pairs
/// translates, alone and with a bound — each a filter of one `and` group —
/// and holds what every translation holds; the statuses, counted here
/// alone (the catalogue's header and the forms table's point here), and
/// with a bound how many pairs each line rule labels: a form no sum holds,
/// and of those how many carry the other reading that leaves out their
/// forms below nothing, every one of them a form the value does not sum; a
/// form summed below nothing in words no capture shows; a refused form; a
/// wording the game data gives; a number written as a digit, exact; and a
/// text of three numbers or more with neither one `# to #` nor two, which
/// compares its first (a text of two `# to #` compares its first pair's
/// mean). The counts are the stat table's of 2026-11-17. Every pair and
/// the counts where `ACQ_CASES=full` (CI); here a sixteenth of them, a
/// fresh one each run, since a debug build binds the whole table's text in
/// half a minute.
#[test]
fn c113_every_stat_id_of_the_table_translates() {
    let table: Table = toml::from_str(include_str!("../reference/trade-stats-v1.toml")).unwrap();
    let ids: Vec<String> = table
        .stat
        .iter()
        .flat_map(|s| s.categories.iter().map(move |c| format!("{c}.{}", s.id)))
        .collect();
    assert_eq!(ids.len(), 14_700);
    let stride = common::generated::cases(16, 1) as usize;
    let offset = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as usize
        % stride;
    let share: Vec<&String> = ids.iter().skip(offset).step_by(stride).collect();
    // with a bound: the pairs a form no sum holds labels, those of them
    // read the other way without it, and those a form counted below
    // nothing in words no capture shows labels
    for (value, statuses, forms, readings, opposite) in [
        (json!({}), [13_679, 801, 220], 0, 0, 0),
        (json!({ "min": 1 }), [12_562, 1_918, 220], 883, 11, 326),
    ] {
        let filters: Vec<Value> = share
            .iter()
            .map(|id| json!({ "id": id, "value": value }))
            .collect();
        let query = json!({ "stats": [{ "type": "and", "filters": filters }] });
        let t = translate(&decode(&query.to_string()).unwrap()).unwrap();
        holds(&t).unwrap_or_else(|e| panic!("every {stride}th pair from {offset}: {e}"));
        let each = &t.clauses[1..];
        assert_eq!(each.len(), share.len());
        if let Some(refused) = each
            .iter()
            .find(|c| c.rows.iter().any(|r| r == "query.unknown"))
        {
            panic!("{} is refused: {:?}", refused.at, refused.notes);
        }
        if stride > 1 {
            continue;
        }
        let count = |status: Status| each.iter().filter(|c| c.status == status).count();
        let read = |row: &str| {
            each.iter()
                .filter(|c| c.rows.iter().any(|r| r == row))
                .count()
        };
        assert_eq!(
            [
                count(Status::Exact),
                count(Status::Ambiguous),
                count(Status::Unsupported)
            ],
            statuses,
            "{value}"
        );
        assert_eq!(read("stat.text.two"), 220);
        assert_eq!(read("stat.text.numbers"), 2_243);
        assert_eq!(read("stat.text.many"), 6);
        assert_eq!(read("stat.text.forms"), forms, "{value}");
        // the other reading is the forms row's alone, each leaving out
        // forms below nothing the value does not sum
        let read_otherwise: Vec<_> = each.iter().filter(|c| c.other.is_some()).collect();
        assert!(
            read_otherwise
                .iter()
                .all(|c| c.rows.iter().any(|r| r == "stat.text.forms")),
            "{value}"
        );
        assert_eq!(read_otherwise.len(), readings, "{value}");
        assert_eq!(read("stat.text.opposite"), opposite, "{value}");
        assert_eq!(read("stat.text.refused"), 49);
        assert_eq!(read("stat.text.wording"), 290);
    }
}

/// A site query with a null-valued key, `nulled`, beside every key of
/// every object it holds — the query object's, each group's, each filter's
/// and each value's.
fn with_nulls(value: &Json) -> Json {
    match value {
        Json::Object(o) => {
            let mut out: serde_json::Map<String, Json> =
                o.iter().map(|(k, v)| (k.clone(), with_nulls(v))).collect();
            out.insert("nulled".to_string(), Json::Null);
            Json::Object(out)
        }
        Json::Array(a) => Json::Array(a.iter().map(with_nulls).collect()),
        other => other.clone(),
    }
}

/// What a record's citation looks like in a reader's words: a decision,
/// claim or contract id (`C96`, `S26`, `K6`), a sitting's search (`t55`,
/// `u065`, `e043`), a file's path, or the builder's own words for its
/// process. A reader meets each in the report and cannot read it.
fn cites(text: &str) -> Vec<String> {
    // a quoted span is the game's own words (a stat's text, a form of it),
    // never a record: a numberless stat's text says "captured", which is
    // no research word
    let mut unquoted = String::new();
    for (i, part) in text.split('"').enumerate() {
        if i % 2 == 0 {
            unquoted.push_str(part);
            unquoted.push(' ');
        }
    }
    let text = unquoted.as_str();
    let mut found: Vec<String> = text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            let mut chars = w.chars();
            let Some(first) = chars.next() else {
                return false;
            };
            let rest: String = chars.collect();
            !rest.is_empty()
                && rest.chars().all(|c| c.is_ascii_digit())
                && (("CSKNJV".contains(first) && rest.len() <= 3)
                    || ("tuvwef".contains(first) && (2..=3).contains(&rest.len())))
        })
        .map(str::to_string)
        .collect();
    for word in [
        "tests/",
        "decisions/",
        "reference/",
        "search/",
        ".toml",
        ".rs",
        ".md",
        "sitting",
        "census",
        "the owner",
        "verbatim",
        "the park",
        "capture",
    ] {
        if text.contains(word) {
            found.push(word.to_string());
        }
    }
    found
}

/// A stat's own words, quoted in a note, are no record: the note the Linux
/// gate met on 686263cf (run 42516071391) names a form of a stat whose
/// text says "captured".
#[test]
fn a_stats_quoted_words_cite_no_record() {
    let note = "the bound sums the text and its plurals; not its forms \"Red Beasts captured in your \
                Maps gain a Modifier that provides a chance to not be consumed when sacrificed at \
                the Blood Altar\" (numberless)";
    assert_eq!(cites(note), Vec::<String>::new());
    assert!(cites("named in a capture of the site").contains(&"capture".to_string()));
}

/// The report's words are a reader's: every row's `says`, and every note a
/// clause carries over every fixture, cite no record (a reader meets `S26`,
/// `t55` or `decisions/trade.md` in a clause's notes and cannot read it).
/// The row's `note` keeps its evidence for `--describe trade`.
#[test]
fn the_reports_words_cite_no_record() {
    let c = acquisition_search::trade::catalogue::catalogue().unwrap();
    for row in c.rows() {
        if let Some(says) = &row.says {
            assert_eq!(cites(says), Vec::<String>::new(), "{}: {says}", row.key);
        }
        assert_eq!(row.note.is_some(), row.says.is_some(), "{}", row.key);
    }
    for case in cases() {
        let t = translate(&decode(&input(&case)).unwrap()).unwrap();
        for clause in &t.clauses {
            for note in &clause.notes {
                assert_eq!(
                    cites(note),
                    Vec::<String>::new(),
                    "{}: {}: {note}",
                    case.name,
                    clause.at
                );
            }
        }
    }
}

/// Each clause's note, as the report gives it, that holds the place of
/// any clause of the same search, its own included: `(the clause's place,
/// the note)`. A place that is a plain word (`sort`, `name`, `type`) is
/// read where the note quotes it, in backticks or double quotes, so prose
/// that says the word passes; any other place is read wherever it stands.
fn places_in_notes(report: &Value) -> Vec<(String, String)> {
    let clauses = report["clauses"].as_array().unwrap();
    let mut found = Vec::new();
    for clause in clauses {
        for note in clause["notes"].as_array().into_iter().flatten() {
            let note = note.as_str().unwrap();
            let named = clauses.iter().any(|c| {
                let at = c["at"].as_str().unwrap();
                if at.chars().all(|c| c.is_ascii_lowercase()) {
                    note.contains(&format!("`{at}`")) || note.contains(&format!("\"{at}\""))
                } else {
                    note.contains(at)
                }
            });
            if named {
                found.push((clause["at"].as_str().unwrap().to_string(), note.to_string()));
            }
        }
    }
    found
}

/// [`places_in_notes`] reads a clause's own place in backticks, a
/// sibling's dotted place bare, and a plain-word place quoted, and passes
/// prose that says a plain word.
#[test]
fn a_place_in_a_note_is_read_however_it_is_written() {
    let report = |notes: [&str; 1]| {
        json!({ "clauses": [
            { "at": "sort", "notes": [] },
            { "at": "stats.0", "notes": [] },
            { "at": "stats.0.0", "notes": notes },
            { "at": "stats.0.1", "notes": [] },
        ] })
    };
    for note in [
        "no row names the filter `stats.0.0`",
        "its group stats.0.1 is unsupported",
        "the site's `sort` is reported",
    ] {
        assert_eq!(places_in_notes(&report([note])).len(), 1, "{note}");
    }
    assert!(places_in_notes(&report(["The site's sort is reported."])).is_empty());
}

/// A note names a clause by its text or by what it is, never by its place
/// in the site's query (#421): a frontend that draws the search as lines
/// of its own has no place to find it by, and the place it would read is
/// not its line's where an empty group stands before. Over every fixture
/// and every search of the oracle, no note holds the place of any clause
/// of its search, its own included ([`places_in_notes`]): the report
/// prints a clause's own place on its line.
#[test]
fn a_note_names_no_clause_by_its_place() {
    let mut searches: Vec<(String, Translation)> = cases()
        .iter()
        .map(|case| {
            let t = translate(&decode(&input(case)).unwrap()).unwrap();
            (case.name.clone(), t)
        })
        .collect();
    for search in crate::trade_oracle::searches() {
        let mut decoded = decode_json(&search.query).unwrap();
        decoded.league = Some(search.league.clone());
        searches.push((search.name, translate(&decoded).unwrap()));
    }
    let found: Vec<(String, String, String)> = searches
        .iter()
        .flat_map(|(name, t)| {
            places_in_notes(&serde_json::to_value(t).unwrap())
                .into_iter()
                .map(|(at, note)| (name.clone(), at, note))
        })
        .collect();
    assert!(found.is_empty(), "{found:#?}");
}

proptest! {
    #![proptest_config(config(64, 512))]

    /// C113: a generated site query translates; its text binds and
    /// prints back as itself, its tree reads back, and the guard holds.
    #[test]
    fn c113_a_generated_site_query_translates_and_reads_back(query in site_query()) {
        let decoded = decode(&query.to_string()).map_err(|e| TestCaseError::fail(format!("{query}: {e}")))?;
        let t = translate(&decoded).map_err(|e| TestCaseError::fail(format!("{query}: {e}")))?;
        holds(&t).map_err(|e| TestCaseError::fail(format!("{query}: {e}")))?;
        // a pair that runs backwards matches nothing, as the site answers
        // it (T35), and never reaches the binder: no clause is refused for
        // a range or a count that runs from high to low, on a filter, a stat
        // filter or a group's value, which the generator draws alike
        for clause in &t.clauses {
            for note in &clause.notes {
                prop_assert!(
                    !note.contains("runs from low to high") && !note.contains("is an empty range"),
                    "{}: {} is refused for its pair: {}",
                    clause.at,
                    clause.site,
                    note
                );
            }
        }
        // the report's words cite no record, whatever the query
        for clause in &t.clauses {
            for note in &clause.notes {
                prop_assert!(cites(note).is_empty(), "{}: {}: {:?}", clause.at, note, cites(note));
            }
        }
        // the tree the report carries is the tree the text parses to
        let report = serde_json::to_value(&t).unwrap();
        let carried: Node = from_json(&report["tree"]).unwrap();
        prop_assert_eq!(&carried, &t.tree);
        // a key sent null is absent wherever it stands (u059): the query
        // with a null beside every key it holds, and every filter's own,
        // translates as the query
        let nulled = translate(&decode(&with_nulls(&query).to_string()).unwrap())
            .map_err(|e| TestCaseError::fail(format!("{query}: {e}")))?;
        prop_assert_eq!(&nulled.text, &t.text);
        prop_assert_eq!(&nulled.clauses, &t.clauses);
        prop_assert_eq!(nulled.fidelity, t.fidelity);
        // as a request's query: the site search alone, as an
        // object and as its text, and beside the text it translates to —
        // what a printed request and a continuation send — read as the
        // translation, its report this build's
        for trade in [query.clone(), Json::String(query.to_string())] {
            for text in [None, Some(t.text.clone())] {
                let input = QueryInput { text, tree: None, trade: Some(trade.clone()) };
                let read = input
                    .read(None)
                    .map_err(|e| TestCaseError::fail(format!("{query}: {e}")))?;
                prop_assert_eq!(read.query.text(), t.text.clone());
                let again = read.translation.unwrap();
                prop_assert_eq!(again.clauses, t.clauses.clone());
                prop_assert_eq!(again.fidelity, t.fidelity);
            }
        }
    }
}

/// A report clause is one of two shapes (C100): an exact clause with a term
/// of its own is `at`, `status`, `term` and `path` exactly; any other — or
/// one that matches nothing, whose term never says why, a slimmed row
/// carrying no `rows` — keeps the site's filter and its catalogue rows.
fn slim_or_whole(c: &Value) {
    let mut keys: Vec<&str> = c.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort();
    let inverted = c["rows"]
        .as_array()
        .is_some_and(|r| r.contains(&json!("query.inverted")));
    if c["status"] == "exact" && c.get("term").is_some() && !inverted {
        assert_eq!(keys, ["at", "path", "status", "term"], "{c}");
    } else {
        assert!(c.get("site").is_some() && c.get("rows").is_some(), "{c}");
    }
}

/// The trade report weighed 2,732 bytes of a three-row answer of 7,888:
/// each clause echoed the site's filter, its catalogue row and the row's
/// sentence beside the text that states the whole translation. An exact
/// clause with a term of its own is that term alone; every other clause, a
/// weighted sum's filter with no term of its own among them, keeps the
/// site's filter, its rows and what they say, and `describe` keeps every
/// row's sentence.
#[test]
fn a_trade_reports_exact_clause_is_where_it_stands_and_its_term_alone() {
    const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";
    let s = worked();
    let corpus = load(&s, Some("pc"));
    let asked = |query: Value| -> Value {
        let request = serde_json::from_value(
            json!({ "scope": { "realm": "pc" }, "query": { "trade": query }, "view": { "rows": { "limit": 0 } } }),
        )
        .unwrap();
        as_json(&answered(&corpus, &request).unwrap())
    };
    let a = asked(json!(format!(
        "https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}"
    )));
    let clauses = a["query"]["trade"]["clauses"].as_array().unwrap();
    let (exact, other): (Vec<&Value>, Vec<&Value>) = clauses
        .iter()
        .partition(|c| c["status"] == "exact" && c.get("term").is_some());
    assert!(!exact.is_empty() && !other.is_empty(), "{a}");
    for c in &exact {
        slim_or_whole(c);
    }
    let league = exact.iter().find(|c| c["at"] == "url.league").unwrap();
    assert_eq!(
        **league,
        json!({ "at": "url.league", "status": "exact", "term": "league=Standard", "path": "0" })
    );
    for c in &other {
        slim_or_whole(c);
        assert!(!c["notes"].as_array().unwrap().is_empty(), "{c}");
    }
    // a weighted sum's filters have no term of their own (the sum is the
    // group's), so the text does not state them: each keeps its whole row
    let summed = asked(
        json!({ "query": { "stats": [{ "type": "weight", "value": { "min": 60 }, "filters": [
        { "id": "implicit.stat_3372524247", "value": { "weight": 1 } },
        { "id": "implicit.stat_4220027924", "value": { "weight": 1 } } ] }] } }),
    );
    for at in ["stats.0.0", "stats.0.1"] {
        let c = summed["query"]["trade"]["clauses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["at"] == at)
            .unwrap();
        assert_eq!(c["status"], "exact", "{c}");
        assert!(c.get("term").is_none(), "{c}");
        slim_or_whole(c);
        assert_eq!(c["rows"], json!(["stat.implicit"]), "{c}");
        assert!(c["site"]["id"].is_string(), "{c}");
    }
    // a clause that matches nothing is exact and its term `false()`,
    // which says nothing of why: it keeps its row, the pair named
    let inverted = asked(
        json!({ "query": { "filters": { "misc_filters": { "filters": { "ilvl": { "min": 85, "max": 80 } } } } } }),
    );
    let c = &inverted["query"]["trade"]["clauses"][0];
    assert_eq!(
        (&c["status"], &c["term"]),
        (&json!("exact"), &json!("false()")),
        "{c}"
    );
    slim_or_whole(c);
    assert_eq!(
        c["rows"],
        json!(["misc_filters.ilvl", "query.inverted"]),
        "{c}"
    );
    assert_eq!(
        c["notes"].as_array().unwrap().last().unwrap(),
        "its minimum 85 is above its maximum 80",
        "{c}"
    );
    // under `if` the clause's term is the stat absent or `false()`, which
    // says nothing of the pair either: the clause is known by its row,
    // never by its term's spelling
    let under_if = asked(json!({ "query": { "stats": [{ "type": "if", "filters": [
        { "id": "implicit.stat_3299347043", "value": { "min": 5, "max": 0 } }] }] } }));
    let c = under_if["query"]["trade"]["clauses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["at"] == "stats.0.0")
        .unwrap();
    assert_eq!(c["status"], "exact", "{c}");
    assert_ne!(c["term"], "false()", "{c}");
    slim_or_whole(c);
    assert!(
        c["rows"]
            .as_array()
            .unwrap()
            .contains(&json!("query.inverted")),
        "{c}"
    );
    assert_eq!(
        c["notes"].as_array().unwrap().last().unwrap(),
        "its minimum 5 is above its maximum 0",
        "{c}"
    );
    // the check refuses a row that says neither its term nor its filter
    let bare = json!({ "at": "stats.0.0", "status": "exact" });
    assert!(std::panic::catch_unwind(|| slim_or_whole(&bare)).is_err());
    // the sentence an exact clause does not carry is the catalogue's
    let described =
        serde_json::to_value(acquisition_search::describe(&["trade".to_string()]).unwrap())
            .unwrap();
    let row = described["trade"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"] == "url.league")
        .unwrap()
        .clone();
    assert_eq!(
        row["says"],
        "The league the URL names, or the query JSON carries beside its query, becomes a term of the search, like any other.",
        "{row}"
    );
}

/// C142 (the defences' reading; retired, its reason is this comment): a
/// trade envelope may name the reading of the site's four defence
/// filters: `defences: "displayed"` lands Armour, Evasion, Energy Shield
/// and Ward on the displayed fields; absent, or `"q20"`, lands them on the
/// site's normalised ones (C114, the property bridge). Each clause's term
/// and the translated text name the field used; the option is read beside
/// `league` (C141, the league beside the JSON) and nothing else of the
/// envelope changes. The site cannot ask for a defence as the item stands,
/// and one reading named beside the query serves the window's form and
/// `--trade` alike, without a control per field. This file holds Armour
/// here, the other three in the fixtures' `as displayed` and `at 20 %
/// quality` cases, each clause's term and note naming its field, and the
/// envelope's other keys unchanged beside it in the C195 test below; the
/// option as decoded is `trade_decode.rs`'s.
///
/// Here, the site's Armour filter lands `armour.q20`, the site's reading
/// at 20 % quality, ambiguous as the catalogue measured it; under the
/// envelope's `defences: displayed` it lands `armour`, as the item stands,
/// exact, its note naming the field. Asked of a piece displaying 300
/// Armour at no quality — 360 at 20 % — a minimum of 330 holds of one
/// reading and not the other.
#[test]
fn c142_the_defences_reading_lands_the_field_it_names() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("a1", "A")]), 10);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "a1",
        "A",
        vec![item(
            "plate",
            "Plate",
            "Plate Vest",
            "Rare",
            json!({ "properties": [{ "name": "Armour", "values": [["300", 0]], "displayMode": 0 }] }),
        )],
        20,
    );
    let query = json!({ "filters": { "armour_filters": { "filters": { "ar": { "min": 330 } } } } });
    for (defences, field, status, matched) in [
        (Value::Null, "armour.q20>=330", Status::Ambiguous, 1),
        (json!("displayed"), "armour>=330", Status::Exact, 0),
    ] {
        let envelope = json!({ "defences": defences, "query": query });
        let t = translate(&decode(&envelope.to_string()).unwrap()).unwrap();
        assert_eq!(t.text, field, "{defences}");
        let clause = t
            .clauses
            .iter()
            .find(|c| c.at == "armour_filters.ar")
            .unwrap();
        assert_eq!(clause.status, status, "{defences}");
        if status == Status::Exact {
            assert!(
                clause.notes.iter().any(|n| n.contains("`armour`")),
                "{:?}",
                clause.notes
            );
        }
        let request: acquisition_search::Request = serde_json::from_value(json!({
            "scope": { "realm": "pc" },
            "query": { "trade": envelope },
        }))
        .unwrap();
        let a = as_json(&answer(&load(&s, Some("pc")), &request).unwrap());
        assert_eq!(a["total"]["matched"], matched, "{defences}");
    }
}

/// C114 (the property bridge): the realm changes what a filter asks in
/// PoE2 alone, and of the site's filters only the six the site reads at
/// 20 % quality; under every other realm, and over all of them, the
/// translation is the one no realm is stated for.
#[test]
fn c114_the_realm_changes_the_six_filters_at_20_quality_and_in_poe2_alone() {
    use acquisition_search::corpus::Realm;
    let mut moved = Vec::new();
    for row in acquisition_search::trade::catalogue::catalogue()
        .unwrap()
        .rows()
    {
        let Some((group, filter)) = row
            .key
            .split_once('.')
            .filter(|(group, _)| group.ends_with("_filters"))
        else {
            continue;
        };
        let query =
            json!({ "filters": { group: { "filters": { filter: { "min": 2, "max": 9 } } } } });
        let decoded = decode(&query.to_string()).unwrap();
        let stated = translate(&decoded).unwrap();
        let inside =
            |realm: &str| translate_in(&decoded, Some(&Realm::parse(realm).unwrap())).unwrap();
        for realm in ["pc", "xbox", "sony", "all"] {
            assert_eq!(json!(inside(realm)), json!(stated), "{realm}: {}", row.key);
        }
        let poe2 = inside("poe2");
        if json!(poe2) != json!(stated) {
            moved.push((row.key.clone(), stated.text, poe2.text));
        }
    }
    let moved: Vec<(&str, &str, &str)> = moved
        .iter()
        .map(|(key, stated, poe2)| (key.as_str(), stated.as_str(), poe2.as_str()))
        .collect();
    assert_eq!(
        moved,
        [
            (
                "weapon_filters.dps",
                "pseudo.dps_q20=2..9",
                "pseudo.dps=2..9"
            ),
            (
                "weapon_filters.pdps",
                "pseudo.pdps_q20=2..9",
                "pseudo.pdps=2..9"
            ),
            ("armour_filters.ar", "armour.q20=2..9", "armour=2..9"),
            (
                "armour_filters.ev",
                "evasion_rating.q20=2..9",
                "evasion_rating=2..9"
            ),
            (
                "armour_filters.es",
                "energy_shield.q20=2..9",
                "energy_shield=2..9"
            ),
            ("armour_filters.ward", "ward.q20=2..9", "ward=2..9"),
        ]
    );
}

/// C114: a request that names no realm is read in the one its answer is
/// of, an account's only one; so the routes that answer prints, which name
/// it, run as printed, and its query beside an item is not refused as
/// another build's.
#[test]
fn c114_a_site_search_naming_no_realm_is_read_in_the_realm_it_is_answered_in() {
    let s = crate::cases::Held::of("poe2").store;
    let trade = json!({ "query": { "filters": { "armour_filters": { "filters": { "ar": { "min": 110, "max": 110 } } } } } });
    let request =
        serde_json::from_value(json!({ "query": { "trade": trade }, "view": { "routes": true } }))
            .unwrap();
    let a = as_json(&answer(&load(&s, None), &request).unwrap());
    assert_eq!(a["scope"]["realm"], "poe2");
    assert_eq!(a["query"]["text"], "armour=110..110");
    assert_eq!(ids(&a), ["shield"]);

    // as printed, the text beside the search and the realm named
    let printed = json!({ "trade": trade, "text": a["query"]["text"] });
    let again =
        serde_json::from_value(json!({ "scope": { "realm": "poe2" }, "query": printed })).unwrap();
    let again = as_json(&answer(&load(&s, Some("poe2")), &again).unwrap());
    assert_eq!(ids(&again), ["shield"]);
    let input: QueryInput = serde_json::from_value(printed.clone()).unwrap();
    let shown =
        acquisition_search::show::show(&s, &intent(&s), "shield", false, Some(&input)).unwrap();
    assert_eq!(json!(shown)["against"]["outcome"], "match");

    // the site's own text is no text of a search in PoE2, nor PoE2's of one in pc
    for (realm, text) in [("poe2", "armour.q20=110..110"), ("pc", "armour=110..110")] {
        let input: QueryInput =
            serde_json::from_value(json!({ "trade": trade, "text": text })).unwrap();
        let realm = acquisition_search::corpus::Realm::parse(realm).unwrap();
        assert_eq!(input.read(Some(&realm)).unwrap_err().kind, ErrorKind::Trade);
    }
}

/// C195, the search goes back as asked: an answer to a site search
/// carries `query.trade.link`, written from the query object as it was
/// read — a nested null kept, no `status` added — under its league and
/// the realm it ran in, which a decode gives back; beside it, the names
/// of what the site cannot be asked, and what a reader must know: a
/// clause of the query not run here runs there (a key beside the query
/// is no such clause), and a search that names no status takes the
/// site's. Where the site could not be asked it — an id names no league,
/// a scope of every realm is no realm's — one sentence says why, and
/// `show` carries the link as an answer does.
#[test]
fn c195_a_site_searchs_report_carries_its_link_or_says_why_none() {
    use acquisition_search::answer::{LINK_NO_STATUS, LINK_RUNS_THERE};
    const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";
    let s = worked();
    let pc = load(&s, Some("pc"));
    let all = load(&s, Some("all"));
    let asked = |corpus: &acquisition_search::Corpus, realm: &str, query: Value| -> Value {
        let request = serde_json::from_value(json!({
            "scope": { "realm": realm },
            "query": { "trade": query },
            "view": { "rows": { "limit": 0 } },
        }))
        .unwrap();
        as_json(&answered(corpus, &request).unwrap())["query"]["trade"].clone()
    };
    let back = |link: &Value| decode(link["url"].as_str().unwrap()).unwrap();

    // a URL: the same query, league and realm
    let url = format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}");
    let report = asked(&pc, "pc", json!(url));
    let link = &report["link"];
    let d = back(link);
    assert_eq!(d.query, decode(TRADE_ID).unwrap().query, "{link}");
    assert_eq!(
        (d.league.as_deref(), d.realm.as_deref()),
        (Some("Standard"), Some("pc"))
    );
    assert!(link.get("left_out").is_none(), "{link}");

    // an id names no league: no link, and why
    let report = asked(&pc, "pc", json!(TRADE_ID));
    let none = report["link"]["none"].as_str().unwrap();
    assert!(none.contains("no league"), "{none}");
    assert!(report["link"].get("url").is_none());

    // a JSON: its query as read, a nested null kept and no status added;
    // the status it leaves unsaid is the site's
    let query = json!({ "filters": { "misc_filters": { "filters": { "ilvl": { "min": 75, "max": null } } } } });
    let report = asked(
        &pc,
        "pc",
        json!({ "league": "Hardcore Standard", "query": query }),
    );
    let link = &report["link"];
    let d = back(link);
    assert_eq!(d.query, query, "{link}");
    assert_eq!(d.league.as_deref(), Some("Hardcore Standard"));
    assert_eq!(link["notes"], json!([LINK_NO_STATUS]), "{link}");
    // the same under the corpus context: the report set aside carries it
    let request = serde_json::from_value(json!({
        "scope": { "realm": "pc" },
        "query": { "trade": { "league": "Standard", "query": query } },
        "context": "corpus",
        "view": { "rows": { "limit": 0 } },
    }))
    .unwrap();
    let a = as_json(&answered(&pc, &request).unwrap());
    assert_eq!(back(&a["set_aside"]["trade"]["link"]).query, query, "{a}");

    // what stands beside the query is named, and a remainder of an
    // envelope key alone says nothing runs there
    let report = asked(
        &pc,
        "pc",
        json!({ "league": "Standard", "defences": "displayed", "sort": { "price": "asc" },
                "realm": "pc", "query": { "status": { "option": "any" } } }),
    );
    assert_eq!(report["fidelity"], "partial", "{report}");
    assert_eq!(report["remainder"], json!(["envelope.realm"]), "{report}");
    let link = &report["link"];
    assert_eq!(
        link["left_out"],
        json!(["defences", "sort", "realm"]),
        "{link}"
    );
    assert!(link.get("notes").is_none(), "{link}");
    assert_eq!(
        back(link).query,
        json!({ "status": { "option": "any" } }),
        "the query alone goes back"
    );
    // a clause of the query not run here runs there
    let report = asked(
        &pc,
        "pc",
        json!({ "league": "Standard", "query": { "status": { "option": "any" }, "unheard": 1 } }),
    );
    assert_eq!(report["remainder"], json!(["unheard"]), "{report}");
    assert_eq!(
        report["link"]["notes"],
        json!([LINK_RUNS_THERE]),
        "{report}"
    );

    // every realm is no realm's
    let report = asked(&all, "all", json!({ "league": "Standard", "query": {} }));
    let none = report["link"]["none"].as_str().unwrap();
    assert!(none.contains("every realm"), "{none}");

    // show: the item's realm is the search's
    let input = QueryInput {
        trade: Some(json!({ "league": "Standard", "query": query })),
        ..QueryInput::default()
    };
    let shown = acquisition_search::show::show(&s, &intent(&s), "r1", false, Some(&input)).unwrap();
    let shown = serde_json::to_value(shown).unwrap();
    let d = back(&shown["against"]["query"]["trade"]["link"]);
    assert_eq!((d.query, d.realm.as_deref()), (query, Some("pc")));

    // `describe trade` says the key once, and that the language has none
    let described =
        serde_json::to_value(acquisition_search::describe(&["trade".to_string()]).unwrap())
            .unwrap();
    let key = described["trade"]["report"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["name"] == "link")
        .unwrap()
        .clone();
    let what = key["what"].as_str().unwrap();
    for said in [
        "`url`",
        "`left_out`",
        "`notes`",
        "`none`",
        "typed in the language has no trade report, and no link",
    ] {
        assert!(what.contains(said), "{said}: {what}");
    }
}
