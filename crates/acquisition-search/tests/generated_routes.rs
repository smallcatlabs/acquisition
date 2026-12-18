//! C92, C93, C100; surface invariant 4 and rule 5 of the crate.
//! Generated count/route checks.
//! Only Request -> answer -> JSON is inspected; fixture bodies enter by
//! FactsWriter::record. No binder, evaluator, selector or route builder is an oracle.
//!
//! This checks consistency, not semantic equivalence or completion: an
//! evaluator and its routes can agree on a wrong classification. The
//! other generated properties and the hand-counted regressions remain
//! necessary.

use crate::common;

use std::collections::{BTreeSet, HashMap};

use acquisition_search::{Corpus, Request};
use acquisition_store::{Endpoint, FactsWriter};
use common::answer;
use proptest::prelude::*;
use serde_json::{Value, json};

type Ids = BTreeSet<String>;

fn group() -> BoxedStrategy<String> {
    let leaf = prop_oneof![
        proptest::sample::select(vec![
            "template:life",
            "template:resistance",
            "template:Frozen",
            "template:absent",
            "template~\"life|resistance\"",
            "source=explicit",
            "source=implicit",
            "source=hybrid",
            "is:crafted",
            "is:fractured",
            "-is:crafted",
            "true()",
            "false()",
        ])
        .prop_map(str::to_string),
        (
            proptest::sample::select(vec![">=", ">", "<=", "<", "="]),
            -5i32..101
        )
            .prop_map(|(op, n)| format!("arg1{op}{n}")),
    ];
    leaf.prop_recursive(3, 18, 3, |inner| {
        prop_oneof![
            inner.clone().prop_map(|a| format!("-({a})")),
            inner.clone().prop_map(|a| format!("--({a})")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a} and {b})")),
            (inner.clone(), inner).prop_map(|(a, b)| format!("({a} or {b})")),
        ]
    })
    .boxed()
}

fn query() -> BoxedStrategy<String> {
    let leaf = prop_oneof![
        group().prop_map(|g| format!("line({g})")),
        (group(), -5i32..101).prop_map(|(g, n)| format!("sum(line({g}).arg1)>={n}")),
        group().prop_map(|g| format!("undecided(line({g}).arg1)")),
        group().prop_map(|g| format!("undecided(sum(line({g}).arg1))")),
        proptest::sample::select(vec![
            "rarity=rare",
            "base:ring",
            "ilvl>=80",
            "has:ilvl",
            "has:note",
            "is:corrupted",
            "is:shaper",
            "undecided(ilvl)",
            "\"life\"",
            "true()",
            "false()",
            // the category, a ranged total with a row that reads it, the
            // percentile
            "category=weapon",
            "category:ring",
            "has:category",
            "undecided(category)",
            "class:sword",
            "pseudo.adds_cold>=3",
            "pseudo.adds_cold_to_attacks>=3",
            "pseudo.adds_cold_to_spells.low>=3",
            "has:pseudo.adds_cold_to_spells",
            "undecided(pseudo.adds_cold)",
            "pseudo.defence_pct>=50",
            "has:pseudo.defence_pct",
            "undecided(pseudo.defence_pct)",
        ])
        .prop_map(str::to_string),
    ];
    leaf.prop_recursive(2, 8, 2, |inner| {
        prop_oneof![
            inner.clone().prop_map(|a| format!("-({a})")),
            inner.clone().prop_map(|a| format!("undecided({a})")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}) and ({b})")),
            (inner.clone(), inner.clone()).prop_map(|(a, b)| format!("({a}) or ({b})")),
            (inner.clone(), inner).prop_map(|(a, b)| format!("holds({a}, {b})=1")),
        ]
    })
    .boxed()
}

fn flag() -> impl Strategy<Value = Value> {
    proptest::sample::select(vec![json!(false), json!(true), json!("unread")])
}

fn lines() -> BoxedStrategy<Value> {
    let line = (0u8..6, -5i32..101, flag(), flag()).prop_map(|(kind, n, crafted, fractured)| {
        let description = match kind {
            0 => format!("{n} to maximum Life"),
            1 => format!("{n}% to Cold Resistance"),
            2 => format!("Adds {n} to {} Cold Damage", n + 10),
            3 => format!("{n} to Armour"),
            4 => format!("{n}% increased Armour"),
            _ => "Cannot be Frozen".to_string(),
        };
        json!({"description": description, "flags": {"crafted": crafted, "fractured": fractured}})
    });
    prop_oneof![
        1 => Just(json!("unread")),
        5 => proptest::collection::vec(line, 0..4).prop_map(Value::Array),
    ]
    .boxed()
}

/// What the category, the ranged totals and the percentile read beside
/// the lines: a base — the fixture's, which no table knows, a ring, a
/// sword, a body armour, or no string — a displayed armour, a mark, and
/// a crucible node's lines.
fn built() -> impl Strategy<Value = Value> {
    (
        proptest::sample::select(vec![
            json!(null),
            json!("Iron Ring"),
            json!("Rusted Sword"),
            json!("Plate Vest"),
            json!(5),
        ]),
        proptest::sample::select(vec![json!(null), json!("23"), json!("30"), json!("many")]),
        flag(),
        prop_oneof![3 => Just(json!(null)), 1 => lines()],
    )
        .prop_map(|(base, armour, searing, crucible)| {
            let mut body = json!({ "searing": searing });
            if !base.is_null() {
                body["baseType"] = base;
            }
            if !armour.is_null() {
                body["properties"] =
                    json!([{ "name": "Armour", "values": [[armour, 0]], "displayMode": 0 }]);
            }
            if !crucible.is_null() {
                body["crucibleMods"] = crucible;
            }
            body
        })
}

fn body() -> impl Strategy<Value = Value> {
    (lines(), lines(), flag(), flag(), 0u8..3, built()).prop_map(
        |(explicit, implicit, corrupted, shaper, n, mut body)| {
            let more = json!({"explicitMods": explicit, "implicitMods": implicit,
            "corrupted": corrupted, "influences": {"shaper": shaper, "hunter": "unread"},
            "ilvl": ([json!(84), json!(null), json!("unread")][usize::from(n)])});
            for (key, value) in more.as_object().unwrap() {
                body[key] = value.clone();
            }
            body
        },
    )
}

fn anchors() -> Vec<Value> {
    vec![
        json!({"explicitMods": ["+95 to maximum Life"]}),
        json!({"explicitMods": ["+20 to maximum Life", "+75 to maximum Life"]}),
        json!({}),
        json!({"implicitMods": "unread"}),
        json!({"explicitMods": ["+20 to maximum Life",
            {"description": "+95 to maximum Life", "flags": "unread"}]}),
        json!({"explicitMods": [{"description": "Cannot be Frozen", "flags": "unread"}],
            "hybrid": "unread"}),
    ]
}

fn fixture(bodies: Vec<Value>) -> (Corpus, Ids) {
    let mut store = FactsWriter::open_memory().unwrap();
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({"uuid": "route-account", "name": "Route test"}),
            1,
        )
        .unwrap();
    common::list_tabs(
        &mut store,
        "pc",
        "Standard",
        json!([common::tab("t", "Routes")]),
        2,
    );
    let ids: Ids = (0..bodies.len()).map(|n| format!("i{n}")).collect();
    let items = bodies
        .into_iter()
        .enumerate()
        .map(|(n, body)| common::item(&format!("i{n}"), "", "Ring", "Rare", body))
        .collect();
    common::fetch_tab(&mut store, "pc", "Standard", "t", "Routes", items, 3);
    // The scope oracle excludes this item; it comes from fixture IDs, never
    // from the evaluator's classification or the corpus's internal items.
    common::list_tabs(
        &mut store,
        "poe2",
        "Standard",
        json!([common::tab("other", "Other")]),
        4,
    );
    common::fetch_tab(
        &mut store,
        "poe2",
        "Standard",
        "other",
        "Other",
        vec![common::item("outside", "", "Ring", "Rare", json!({}))],
        5,
    );
    let intent = common::intent(&store);
    let corpus = common::load_with(&store, &intent, Some("pc"));
    (common::generated::held_whole(corpus, &store, &intent), ids)
}

fn run(corpus: &Corpus, request: &Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(request.clone()).map_err(|e| e.to_string())?;
    let answer = answer(corpus, &request).map_err(|e| e.to_string())?;
    serde_json::to_value(answer).map_err(|e| e.to_string())
}

fn count(value: &Value) -> Result<usize, String> {
    value
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("not a count: {value}"))
}

/// Follow every count, including together and root/zero undecided routes.
/// Change only the row limit to observe the full membership, not just the
/// default page of twenty. The original query and scope are kept verbatim.
fn route_ids(
    counted: &Value,
    scope: &Ids,
    follow: &mut impl FnMut(&Value) -> Result<Value, String>,
    cache: &mut HashMap<String, Ids>,
) -> Result<Ids, String> {
    let expected = count(&counted["count"])?;
    let Some(request) = counted.get("request") else {
        return if expected == 0 {
            Ok(Ids::new())
        } else {
            Err(format!("nonzero count has no route: {counted}"))
        };
    };
    let mut request = request.clone();
    request["view"]["rows"]["limit"] = json!(scope.len().max(1));
    let key = request.to_string();
    let ids = if let Some(ids) = cache.get(&key) {
        ids.clone()
    } else {
        let response = follow(&request).map_err(|e| format!("route refused: {request}: {e}"))?;
        let rows = response["rows"]
            .as_array()
            .ok_or("route has no rows array")?;
        let ids: Ids = rows
            .iter()
            .map(|row| {
                row["id"]
                    .as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("row has no id: {row}"))
            })
            .collect::<Result<_, _>>()?;
        if ids.len() != rows.len() || ids.len() != count(&response["total"]["matched"])? {
            return Err(format!(
                "route rows are duplicated or incomplete: {request}: {response}"
            ));
        }
        if !ids.is_subset(scope) {
            return Err(format!("route leaves scope: {request}: {ids:?}"));
        }
        cache.insert(key, ids.clone());
        ids
    };
    if ids.len() != expected {
        return Err(format!(
            "route count mismatch: expected {expected}, got {}: {counted}",
            ids.len()
        ));
    }
    Ok(ids)
}

fn check_routes(
    document: &Value,
    scope: &Ids,
    follow: &mut impl FnMut(&Value) -> Result<Value, String>,
) -> Result<(), String> {
    fn walk(
        value: &Value,
        scope: &Ids,
        follow: &mut impl FnMut(&Value) -> Result<Value, String>,
        cache: &mut HashMap<String, Ids>,
    ) -> Result<(), String> {
        match value {
            Value::Object(fields) => {
                if fields.contains_key("count") {
                    route_ids(value, scope, follow, cache)?;
                }
                for child in fields.values() {
                    walk(child, scope, follow, cache)?;
                }
            }
            Value::Array(children) => {
                for child in children {
                    walk(child, scope, follow, cache)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    let mut cache = HashMap::new();
    walk(document, scope, follow, &mut cache)?;
    let terms = document["terms"]
        .as_array()
        .ok_or("answer has no terms array")?;
    // All queries this generator makes are nonempty, even on an empty
    // scope. Losing the terms block must not make the property vacuous.
    if terms.is_empty() {
        return Err("nonempty query has no terms".to_string());
    }
    for term in terms {
        let mut partition = Ids::new();
        for kind in ["matched", "failed", "lacked", "undecided"] {
            let ids = route_ids(&term[kind], scope, follow, &mut cache)?;
            if !partition.is_disjoint(&ids) {
                return Err(format!("term routes overlap at {kind}: {term}"));
            }
            partition.extend(ids);
        }
        if &partition != scope {
            return Err(format!(
                "term routes do not cover scope: {term}: {partition:?} != {scope:?}"
            ));
        }
    }
    Ok(())
}

proptest! {
    // Fixed gate cost; failed cases shrink and print here rather than writing
    // an unrequested regression file. Retain a reported seed/case on failure.
    #![proptest_config(common::generated::config(64, 512))]
    #[test]
    fn c93_generated_routes_partition_the_scope(
        a in group(), b in group(), c in group(), outer in query(),
        extra in proptest::collection::vec(body(), 0..7), empty in 0u8..12,
    ) {
        let mut bodies = if empty == 0 { Vec::new() } else { anchors() };
        if empty != 0 { bodies.extend(extra); }
        let (corpus, scope) = fixture(bodies);
        // The two original audit shapes, plus item-level composition, sums
        // and probes. Every generated query is intended to be valid: no
        // rejected input is silently skipped with prop_assume or filtering.
        for query in [format!("line(({a} and {b}) or {c})"),
            format!("line({a} and -({b} or {c}))"), outer] {
            let request = json!({"scope": {"realm": "pc"}, "query": {"text": query}});
            let document = run(&corpus, &request).map_err(TestCaseError::fail)?;
            check_routes(&document, &scope, &mut |r| run(&corpus, r))
                .map_err(|e| TestCaseError::fail(format!("query {query}: {e}")))?;
        }
    }
}

/// What a count by one key puts a drawn body under: `none`, `undecided`,
/// or the value it displays, in hundred-thousandths.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Expect {
    None,
    Undecided,
    Value(i128),
}

impl Expect {
    /// Of a bucket the count printed: its kind, and a value's number.
    fn of(bucket: &Value) -> Result<Expect, String> {
        match bucket["bucket"].as_str() {
            Some("none") => Ok(Expect::None),
            Some("undecided") => Ok(Expect::Undecided),
            Some("value") => Ok(Expect::Value(units_of(&bucket["value"])?)),
            _ => Err(format!("a bucket of no kind: {bucket}")),
        }
    }
}

/// A displayed number in hundred-thousandths, read from the text the
/// bucket prints it as, which must first be one the query rule reads —
/// signed digits, at most ten whole and five decimals, no exponent — so
/// a printed number past the rule fails here, never rounded into it.
fn units_of(value: &Value) -> Result<i128, String> {
    let text = value.to_string();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let digits_only = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let reads = !whole.is_empty()
        && digits_only(whole)
        && digits_only(fraction)
        && whole.trim_start_matches('0').len() <= 10
        && fraction.len() <= 5;
    if !reads {
        return Err(format!("a bucket prints `{text}`, no number a query reads"));
    }
    let units: i128 = format!("{whole}{fraction:0<5}")
        .parse()
        .map_err(|_| format!("no number: {text}"))?;
    Ok(if negative { -units } else { units })
}

/// A whole number of a body's field — `ilvl`, `stackSize`, the `Level`
/// requirement — to the number rule's edges and past them: within it, at
/// its edge, one past it, the most an i64 holds, none, or no number.
fn whole() -> BoxedStrategy<Value> {
    prop_oneof![
        3 => (-5i64..100).prop_map(Value::from),
        2 => proptest::sample::select(vec![
            json!(9_999_999_999_i64),
            json!(-9_999_999_999_i64),
            json!(10_000_000_000_i64),
            json!(-10_000_000_000_i64),
            json!(i64::MAX),
        ]),
        1 => proptest::sample::select(vec![json!(null), json!("unread")]),
    ]
    .boxed()
}

/// Where a drawn whole number is counted: none where the body has none,
/// undecided where it is no number or past ten whole digits.
fn whole_expect(value: &Value) -> Expect {
    match value {
        Value::Null => Expect::None,
        value => match value.as_i64() {
            Some(n) if n.unsigned_abs() <= 9_999_999_999 => Expect::Value(i128::from(n) * 100_000),
            _ => Expect::Undecided,
        },
    }
}

/// A gem's experience written `a/b`: its percent cut toward nothing to a
/// fifth decimal, at the rule's edge, or past ten whole digits, which
/// is undecided.
fn experience() -> BoxedStrategy<Option<(i128, i128)>> {
    prop_oneof![
        1 => Just(None),
        3 => (0i128..1000, 1i128..1000).prop_map(Some),
        1 => proptest::sample::select(vec![
            Some((99_999_999, 1)),
            Some((100_000_000, 1)),
            Some((9_999_999_999, 3)),
        ]),
    ]
    .boxed()
}

/// A body of numbers — its `ilvl`, `stackSize` and `Level` requirement,
/// and a gem's experience — and where a count by each of `KEYS` puts it.
fn numbered() -> impl Strategy<Value = (Value, [Expect; 4])> {
    (whole(), whole(), whole(), experience()).prop_map(|(ilvl, stack, level, experience)| {
        let mut body = json!({ "ilvl": ilvl, "stackSize": stack });
        if !level.is_null() {
            let text = level
                .as_str()
                .map_or_else(|| level.to_string(), str::to_string);
            body["requirements"] =
                json!([{ "name": "Level", "values": [[text, 0]], "displayMode": 0 }]);
        }
        let percent = match experience {
            None => Expect::None,
            Some((a, b)) => {
                body["additionalProperties"] = json!([{ "name": "Experience",
                    "values": [[format!("{a}/{b}"), 0]], "displayMode": 2 }]);
                match a * 100 * 100_000 / b {
                    units if units < 10i128.pow(15) => Expect::Value(units),
                    _ => Expect::Undecided,
                }
            }
        };
        // an `ilvl` of 0 is GGG's spelling of none (`derive.rs`)
        let ilvl = match ilvl.as_i64() {
            Some(0) => Expect::None,
            _ => whole_expect(&ilvl),
        };
        let expect = [ilvl, whole_expect(&stack), whole_expect(&level), percent];
        (body, expect)
    })
}

/// The keys a count of [`numbered`] bodies is by, in the order of each
/// body's expectations.
const KEYS: [&str; 4] = ["ilvl", "stack", "reqlevel", "experience"];

proptest! {
    #![proptest_config(common::generated::config(32, 256))]
    /// Surface invariant 4 and rule 5 of the crate, over a count by a
    /// number field: every bucket the count prints is a route that parses
    /// and returns what it counted — exactly the bodies its value, `none`
    /// or `undecided` says — so a number past the rule, read from a body or
    /// computed from one, is in the undecided bucket, never a value bucket
    /// whose route the parser refuses.
    #[test]
    fn c93_a_count_by_a_number_routes_every_bucket_to_what_it_counted(
        mut drawn in proptest::collection::vec(numbered(), 0..8),
    ) {
        // one body past the rule on every key in every case: its
        // `stackSize` of 12345678901 is undecided on `stack`, and its
        // experience of a hundred million is ten billion percent
        let past_all = json!(12_345_678_901_i64);
        drawn.push((
            json!({ "ilvl": past_all, "stackSize": past_all, "requirements":
                [{ "name": "Level", "values": [["12345678901", 0]], "displayMode": 0 }],
                "additionalProperties": [{ "name": "Experience",
                    "values": [["100000000/1", 0]], "displayMode": 2 }] }),
            [Expect::Undecided; 4],
        ));
        let expected: Vec<[Expect; 4]> = drawn.iter().map(|d| d.1).collect();
        let (corpus, scope) = fixture(drawn.into_iter().map(|d| d.0).collect());
        let request = json!({ "scope": { "realm": "pc" }, "query": { "text": "true()" },
            "view": { "counts": { "keys": KEYS, "limit": 20 } } });
        let document = run(&corpus, &request).map_err(TestCaseError::fail)?;
        let mut follow = |r: &Value| run(&corpus, r);
        check_routes(&document, &scope, &mut follow).map_err(TestCaseError::fail)?;
        let tables = document["view"]["counts"]["tables"].as_array().ok_or("no tables").map_err(TestCaseError::fail)?;
        prop_assert_eq!(tables.len(), KEYS.len());
        let mut cache = HashMap::new();
        for (at, table) in tables.iter().enumerate() {
            let mut partition = Ids::new();
            for bucket in table["buckets"].as_array().into_iter().flatten() {
                let ids = route_ids(bucket, &scope, &mut follow, &mut cache).map_err(TestCaseError::fail)?;
                prop_assert!(partition.is_disjoint(&ids), "buckets overlap: {}", table);
                let says = Expect::of(bucket).map_err(TestCaseError::fail)?;
                let bodies: Ids = expected
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e[at] == says)
                    .map(|(n, _)| format!("i{n}"))
                    .collect();
                prop_assert_eq!(&ids, &bodies, "the bucket {} of {}", bucket, table["key"]);
                partition.extend(ids);
            }
            prop_assert_eq!(&partition, &scope, "the buckets of {} are the matches", table["key"]);
        }
    }
}

/// Negative controls on real boundary output: the checker must reject each
/// fault, including equal-sized overlapping routes (counts alone miss it).
#[test]
fn the_route_checker_rejects_refusal_miscounts_missing_routes_and_overlap() {
    let (corpus, scope) = fixture(vec![
        json!({"explicitMods": ["+95 to maximum Life"]}),
        json!({"explicitMods": ["+20 to maximum Life"]}),
        json!({}),
        json!({"implicitMods": "unread"}),
    ]);
    let document = run(
        &corpus,
        &json!({"query": {"text": "line(template:life arg1>=90)"}}),
    )
    .unwrap();
    let check = |v: &Value| check_routes(v, &scope, &mut |r| run(&corpus, r));
    check(&document).unwrap();
    for kind in ["matched", "failed", "lacked", "undecided"] {
        assert_eq!(document["terms"][0][kind]["count"], 1);
    }
    let mut bad = document.clone();
    bad["terms"][0]["matched"]["request"]["query"] = json!({"text": "not_a_field=1"});
    assert!(check(&bad).unwrap_err().contains("route refused"));
    let mut bad = document.clone();
    bad["terms"][0]["matched"]["count"] = json!(2);
    assert!(check(&bad).unwrap_err().contains("count mismatch"));
    let mut bad = document.clone();
    bad["terms"][0]["matched"]
        .as_object_mut()
        .unwrap()
        .shift_remove("request");
    assert!(check(&bad).unwrap_err().contains("no route"));
    let mut bad = document.clone();
    bad["terms"][0]["failed"]["request"] = document["terms"][0]["matched"]["request"].clone();
    assert!(check(&bad).unwrap_err().contains("overlap"));
    let mut bad = document.clone();
    bad["terms"][0]["failed"] = json!({"count": 0});
    assert!(check(&bad).unwrap_err().contains("do not cover"));
    let mut bad = document;
    bad["terms"] = json!([]);
    assert!(check(&bad).unwrap_err().contains("no terms"));
}

#[test]
fn route_membership_is_checked_beyond_the_default_page() {
    let (corpus, scope) = fixture(vec![json!({}); 24]);
    let document = run(&corpus, &json!({"query": {"text": "true()"}})).unwrap();
    // the default page is the store's one bound (C53), past which the
    // routes are checked
    assert_eq!(
        document["rows"].as_array().unwrap().len(),
        acquisition_store::bound::LISTED
    );
    check_routes(&document, &scope, &mut |r| run(&corpus, r)).unwrap();
}
