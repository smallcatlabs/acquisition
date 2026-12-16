//! C104 (the text and the tree; retired, its reason is this paragraph):
//! the text is carried on every surface, and the tree is accepted and
//! always returned. The canonical text and the canonical tree are one
//! value, each printing to the other; every frontend passes the text, a
//! request may send the tree an answer returned instead (a GUI's rows
//! hold one), and every answer carries both. Text is what a person and an
//! agent write and hand each other, and a refinement stays the previous
//! query plus one term (S195, refinement composes). This file holds the round trip, over generated trees and
//! over the corpus (`tests/language.toml`), where every construct of the
//! language has a case; a tree sent and both returned are `answer.rs`'s.
//! The boundary pinned is the crate's: `parse`, `print`, `to_json`,
//! `from_json`.
//!
//! C91 (one typed tree; retired, its reason is this paragraph): a query is
//! one typed tree and a value, immutable and serializable, handed between
//! a human and an agent and read from a site search (C113, the third
//! spelling). And, or, not and at-least-N-of, with a lower and an upper
//! bound, compose across every field, line and place alike, and every
//! surface encodes the one tree. A refinement is the old query,
//! parenthesised, and a new term. There are no silent modes: an ambiguity
//! the grammar defines is an error that shows the readings, and everything
//! else follows one visible rule the canonical query prints back. The C++
//! app cannot compose and the site composes only among stats (S169, the
//! owner's boolean query), and an answer must say how it was understood.
//! This file holds the tree's round trip over every node kind, the
//! refinement case and each ambiguity with its readings; composition as
//! evaluated and the canonical query printed back are `answer.rs`'s.
//!
//! Two other rulings' cases stand in the corpus, their rules and reasons
//! at `answer.rs`: C92's slot words (one occurrence bound; retired), the
//! `slots.` and `values.` cases — `low`, `high` and `avg` on a ranged
//! line alone, and a comparison, sum or sort naming no slot on a line with
//! several refused, whose listed slots are `seat_faults.rs`'s; and C96's
//! place (the realm is the scope; retired), the `item.place` and
//! `item.realm_is_scope` cases — league, tab, character and container
//! are terms, and a realm is no term, as text or as a tree.

use acquisition_search::{
    Collection, ErrorKind, LanguageError, Member, Node, Number, Op, Probe, QUERY_RULE, Value,
    ValueRef, Weighed, check, from_json, parse, parse_value, print, print_value, to_json,
};
use proptest::prelude::*;
use serde::Deserialize;

// ---- the corpus ------------------------------------------------------------

#[derive(Deserialize)]
struct Corpus {
    case: Vec<Case>,
    value: Vec<Case>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    construct: String,
    text: String,
    canonical: Option<String>,
    error: Option<String>,
    readings: Option<Vec<String>>,
    /// Lines as the game displays them, each an explicit line of a rare
    /// item of its own, that a template typed with its numbers is asked
    /// of: the readings are asked of them (C91).
    shown: Option<Vec<String>>,
    /// Those of `shown` that the last reading selects, and the first
    /// selects with others or alone: what the line typed says.
    selects: Option<Vec<String>>,
}

/// The constructs of the language, section by section, and the errors the
/// grammar defines. A construct with no case in the corpus fails the test,
/// and so does a case naming a construct that is not here.
const CONSTRUCTS: &[&str] = &[
    // Composition
    "composition.empty",
    "composition.and",
    "composition.or",
    "composition.not",
    "composition.parens",
    "composition.refinement",
    "composition.mixed_and_or",
    "composition.holds",
    "composition.holds_needs_bound",
    "composition.undecided_thing",
    "composition.undecided_term",
    "composition.constants",
    // Strings
    "strings.escapes",
    "strings.bad_escape",
    "strings.unterminated",
    "strings.multirow_template",
    "strings.template_sign",
    "strings.template_negative",
    // Item-level
    "item.phrase",
    "item.template_alone",
    "item.literal_hash",
    "item.bare_word",
    "item.contains",
    "item.whole",
    "item.pattern",
    "item.header",
    "item.text_field",
    "item.closed_set",
    "item.number",
    "item.number_unread",
    "item.range",
    "item.range_needs_equals",
    "item.comparison_needs_number",
    "item.spaced_operator",
    "item.unquoted_value",
    "item.has",
    "item.is",
    "item.place",
    "item.id",
    "item.realm_is_scope",
    "item.unknown_call",
    // Members
    "members.line",
    "members.template_forms",
    "members.linked",
    "members.inside",
    "members.bare_word",
    "members.empty",
    "members.not_inside_group",
    "members.template_with_numbers",
    // Slots
    "slots.args",
    "slots.ranged",
    "slots.not_ranged",
    "slots.two_pairs",
    "slots.paren_range",
    "slots.beyond",
    "slots.unchecked_selector",
    "slots.two_rows",
    // Values
    "values.shorthand",
    "values.projection_lowers",
    "values.slotless_several",
    "values.slotless_none",
    "values.slots_outside_group",
    "values.group_shorthand",
    "values.sum",
    "values.sum_slotless",
    "values.sum_several",
    "values.sum_several_refused",
    "values.pseudo",
    "values.pseudo_unbuilt",
    "values.pseudo_slot",
    "values.pseudo_needs_comparison",
    "values.names",
    "values.has_on_derived",
    "values.sockets",
    "values.price",
    // What --sort and --sum take
    "sort.projection",
    "sort.slotless",
    "sort.field",
    "sort.computed",
    "sort.sum_several",
    // The worked example, and the acceptance set
    "worked_example",
    "acceptance.OQ1",
    "acceptance.OQ2",
    "acceptance.OQ3",
    "acceptance.OQ4",
    "acceptance.OQ5",
    "acceptance.OQ6",
    "acceptance.OQ7",
    "acceptance.AQ2",
    "acceptance.AQ3",
    "acceptance.AQ4",
    "acceptance.AQ5",
];

fn corpus() -> Corpus {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/language.toml");
    toml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn kind_of(e: &LanguageError) -> String {
    serde_json::to_value(e.kind)
        .unwrap()
        .as_str()
        .unwrap()
        .to_string()
}

/// A text that parses prints as its canonical form, and the canonical form
/// is a fixed point: it parses to the same tree and prints as itself. The
/// tree survives its JSON form, as a value and as a string.
fn assert_round_trip(text: &str, canonical: &str) {
    let tree = parse(text).unwrap_or_else(|e| panic!("`{text}` did not parse: {e}"));
    assert_eq!(print(&tree), canonical, "the canonical form of `{text}`");
    assert_eq!(
        parse(canonical).unwrap(),
        tree,
        "`{canonical}` parses to the tree of `{text}`"
    );
    assert_eq!(
        from_json(&to_json(&tree)).unwrap(),
        tree,
        "the JSON form of `{text}`"
    );
    let wire = serde_json::to_string(&tree).unwrap();
    assert_eq!(
        serde_json::from_str::<Node>(&wire).unwrap(),
        tree,
        "the wire form of `{text}`"
    );
}

fn assert_error(case: &Case, e: &LanguageError) {
    let expected = case.error.as_deref().unwrap();
    assert_eq!(kind_of(e), expected, "`{}`: {e}", case.text);
    assert!(
        e.span.is_none_or(|(a, b)| a <= b && b <= case.text.len()),
        "`{}`: the span",
        case.text
    );
    if let Some(readings) = &case.readings {
        assert_eq!(&e.readings, readings, "the readings of `{}`", case.text);
    }
}

#[test]
fn c104_every_case_of_the_corpus_round_trips_or_refuses_by_kind() {
    let corpus = corpus();
    for case in &corpus.case {
        match (&case.canonical, &case.error) {
            (Some(canonical), None) => assert_round_trip(&case.text, canonical),
            (None, Some(_)) => match parse(&case.text) {
                Ok(tree) => panic!("`{}` parsed as `{}`", case.text, print(&tree)),
                Err(e) => assert_error(case, &e),
            },
            _ => panic!(
                "`{}`: a case gives `canonical` or `error`, one of them",
                case.text
            ),
        }
    }
    for case in &corpus.value {
        match (&case.canonical, &case.error) {
            (Some(canonical), None) => {
                let value =
                    parse_value(&case.text).unwrap_or_else(|e| panic!("`{}`: {e}", case.text));
                assert_eq!(
                    &print_value(&value),
                    canonical,
                    "the canonical form of `{}`",
                    case.text
                );
                assert_eq!(parse_value(canonical).unwrap(), value);
            }
            (None, Some(_)) => assert_error(case, &parse_value(&case.text).unwrap_err()),
            _ => panic!(
                "`{}`: a case gives `canonical` or `error`, one of them",
                case.text
            ),
        }
    }
}

/// C91 — an error shows its readings, and a reading is never notation the
/// parser itself refuses: an item-level reading parses as a query, a
/// member-level one inside its group. (An unknown call's readings are call
/// names, and a reading with `…` in it leaves a number for the author.)
/// Where a case shows lines, its readings select what the line typed
/// says: the last exactly the lines it names, the first those among
/// others.
#[test]
fn c91_every_reading_an_error_shows_is_a_text_the_parser_accepts() {
    for case in corpus().case.iter().filter(|c| c.error.is_some()) {
        let e = parse(&case.text).unwrap_err();
        if kind_of(&e) == "unknown_call" {
            continue;
        }
        for reading in e.readings.iter().filter(|r| !r.contains('…')) {
            let accepted = parse(reading).is_ok() || parse(&format!("line({reading})")).is_ok();
            assert!(
                accepted,
                "`{}` offers `{reading}`, which does not parse",
                case.text
            );
        }
        if let (Some(shown), Some(selects)) = (&case.shown, &case.selects) {
            readings_select(&case.text, &e.readings, shown, selects);
        }
    }
}

/// Each line of `shown` on a rare item of its own; the readings asked of
/// them, by the lines their items show.
fn readings_select(text: &str, readings: &[String], shown: &[String], selects: &[String]) {
    use crate::common::{fetch_tab, ids, item, list_tabs, load, store, tab};
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        serde_json::json!([tab("t1", "Mods")]),
        10,
    );
    let items = shown
        .iter()
        .enumerate()
        .map(|(n, line)| {
            let explicit = serde_json::json!({ "explicitMods": [line] });
            item(
                &format!("i{n}"),
                "Shown",
                "Two-Stone Ring",
                "Rare",
                explicit,
            )
        })
        .collect();
    fetch_tab(&mut s, "pc", "Standard", "t1", "Mods", items, 20);
    let corpus = load(&s, None);
    let selected = |reading: &str| -> Vec<String> {
        let answer = crate::common::ask(&corpus, reading)
            .unwrap_or_else(|e| panic!("`{text}` offers `{reading}`: {e:?}"));
        ids(&crate::common::as_json(&answer))
            .iter()
            .map(|id| shown[id[1..].parse::<usize>().unwrap()].clone())
            .collect()
    };
    let (Some(first), Some(last)) = (readings.first(), readings.last()) else {
        panic!("`{text}` shows lines and offers no reading");
    };
    let mut expected = selects.to_vec();
    expected.sort();
    let mut got = selected(last);
    got.sort();
    assert_eq!(got, expected, "`{text}` offers `{last}`");
    let any = selected(first);
    for line in selects {
        assert!(
            any.contains(line),
            "`{text}` offers `{first}`, which misses `{line}`"
        );
    }
}

/// A check of this file's own fixtures, and no product code is asked:
/// it keeps `CONSTRUCTS` and the corpus naming each other, so that a
/// construct listed here is one the other tests of this file ask the
/// language. A construct added to the language and to neither passes.
#[test]
fn the_list_of_constructs_and_the_corpus_name_each_other() {
    let corpus = corpus();
    let cases: Vec<&Case> = corpus.case.iter().chain(&corpus.value).collect();
    for case in &cases {
        assert!(
            CONSTRUCTS.contains(&case.construct.as_str()),
            "`{}` is no construct of the list",
            case.construct
        );
    }
    println!("{:<34} cases  first case", "construct");
    for construct in CONSTRUCTS {
        let mine: Vec<&&Case> = cases.iter().filter(|c| c.construct == *construct).collect();
        assert!(!mine.is_empty(), "the corpus has no case for `{construct}`");
        println!(
            "{construct:<34} {:>5}  {}",
            mine.len(),
            mine[0].text.replace('\n', "\\n")
        );
    }
}

// ---- invariant 1 of the surface ----------------------------------------------

/// Canonicalisation lowers shorthand and normalises spelling; it never
/// reorders, flattens, merges, deduplicates or simplifies.
#[test]
fn invariant_1_the_printer_never_reorders_flattens_merges_deduplicates_or_simplifies() {
    let kept = [
        // nesting is kept: two trees, two texts
        "(rarity=rare is:corrupted) ilvl>=84",
        "rarity=rare is:corrupted ilvl>=84",
        "rarity=rare (is:corrupted ilvl>=84)",
        // order is kept
        "ilvl>=84 rarity=rare",
        // a repeated term stays repeated
        "rarity=rare rarity=rare",
        "line(\"# to maximum Life\" arg1>=90 arg1>=90)",
        // nothing is simplified: a double negation, a constant, a bound that implies another
        "--is:corrupted",
        "true() rarity=rare",
        "rarity=rare or false()",
        "ilvl>=84 ilvl>=80",
        // two groups over one template are never merged into one occurrence
        "line(\"Adds # to # Cold Damage\" low>=15) line(\"Adds # to # Cold Damage\" high<=45)",
    ];
    for text in kept {
        assert_round_trip(text, text);
    }
    let trees: Vec<Node> = kept.iter().map(|t| parse(t).unwrap()).collect();
    for (i, a) in trees.iter().enumerate() {
        for b in &trees[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

// ---- the JSON form ---------------------------------------------------------------

/// The worked example, as `answer.rs` writes it: the request's tree
/// prints as the answer's `query` line.
#[test]
fn c104_the_worked_example_tree_prints_as_its_query_line() {
    let tree = serde_json::json!({ "all": [
        { "field": "league", "op": "=", "value": "Standard" },
        { "field": "class",  "op": "=", "value": "ring" },
        { "field": "rarity", "op": "=", "value": "rare" },
        { "exists": "lines", "where": { "all": [
            { "attr": "template", "op": "=",  "value": "# to maximum Life" },
            { "attr": "arg1",     "op": ">=", "value": 90 } ] } },
        { "value": { "pseudo": "total_res" }, "op": ">=", "number": 60 } ] });
    let node = from_json(&tree).unwrap();
    assert_eq!(
        print(&node),
        r##"league=Standard class=ring rarity=rare line("# to maximum Life" arg1>=90) pseudo.total_res>=60"##
    );
    assert_eq!(
        to_json(&node),
        tree,
        "a tree that is read re-serializes to exactly what was read"
    );
}

/// A tree that arrives as JSON is read strictly and checked before use.
#[test]
fn c104_a_tree_the_language_cannot_say_is_refused() {
    let refused = [
        // an unknown key beside a known one; a missing one
        serde_json::json!({ "field": "ilvl", "op": ">=", "value": 84, "note": "x" }),
        serde_json::json!({ "field": "ilvl", "op": ">=" }),
        serde_json::json!({ "all": [], "any": [] }),
        serde_json::json!({ "nothing": 1 }),
        // a group of one is its member
        serde_json::json!({ "all": [ { "is": "corrupted" } ] }),
        serde_json::json!({ "not": { "any": [] } }),
        // the grammar's own errors hold for a tree as for a text
        serde_json::json!({ "field": "realm", "op": ":", "value": "pc" }),
        // (`has` on a total is the binder's refusal, T2: `tests/pseudo.rs`)
        serde_json::json!({ "holds": [ { "is": "corrupted" } ] }),
        serde_json::json!({ "field": "ilvl", "op": ">=", "value": { "from": 1, "to": 2 } }),
        serde_json::json!({ "field": "ilvl", "op": ">=", "value": "high" }),
        serde_json::json!({ "field": "arg1", "op": ">=", "value": 90 }),
        serde_json::json!({ "field": "text", "op": ":", "value": "" }),
        // a slot the quoted template does not have; a template typed with its numbers
        serde_json::json!({ "exists": "lines", "where": { "all": [
            { "attr": "template", "op": "=", "value": "# to maximum Life" },
            { "attr": "low", "op": ">=", "value": 90 } ] } }),
        serde_json::json!({ "exists": "lines", "where": { "attr": "template", "op": "=", "value": "+92 to maximum Life" } }),
        // a sign before a # is spelling, which a tree never holds
        serde_json::json!({ "exists": "lines", "where": { "any": [
            { "attr": "template", "op": "=", "value": "+# to maximum Life" },
            { "is": "crafted" } ] } }),
        // a comparison on a projection lowers into the group: a tree never holds it
        serde_json::json!({ "value": { "lines": { "attr": "template", "op": "=", "value": "# to maximum Life" }, "slot": "arg1" }, "op": ">=", "number": 90 }),
    ];
    for json in &refused {
        assert!(from_json(json).is_err(), "{json} was accepted");
    }
    // …and two that are fine, so the list above is not refusing everything:
    // the number rule's edge
    assert!(
        from_json(&serde_json::json!({ "field": "stack", "op": ">=", "value": -9999999999.99999 }))
            .is_ok()
    );
    assert!(
        from_json(&serde_json::json!({ "all": [] })).is_ok(),
        "the empty query"
    );
    // 90.0 is 90: a number has one tree.
    assert_eq!(
        from_json(&serde_json::json!({ "field": "ilvl", "op": ">=", "value": 90.0 })).unwrap(),
        parse("ilvl>=90").unwrap()
    );
}

/// C215 — a sum of several values has one tree per meaning: its text and
/// its JSON each print to and read from it, a weight of 1 is no weight
/// wherever it is written, and the JSON reader holds every rule the
/// parser does, each refusal with the reading the text's shows.
#[test]
fn c215_a_sum_of_several_values_reads_back_from_its_text_and_its_json() {
    let life = serde_json::json!({ "sum": {
        "lines": { "attr": "template", "op": "=", "value": "# to maximum Life" },
        "slot": "arg1" } });
    let compared =
        |sum: serde_json::Value| serde_json::json!({ "value": sum, "op": ">=", "number": 60 });
    let canonical = compared(serde_json::json!({ "sum_of": [
        { "value": { "pseudo": "total_fire_res" } },
        { "weight": 2, "value": life } ] }));
    let tree = parse(r##"sum(pseudo.total_fire_res, 2*"# to maximum Life")>=60"##).unwrap();
    assert_eq!(to_json(&tree), canonical);
    assert_eq!(
        serde_json::to_string(&to_json(&tree)).unwrap(),
        serde_json::to_string(&canonical).unwrap(),
        "the weight before the value"
    );
    assert_eq!(from_json(&canonical), Ok(tree.clone()));
    // a weight of 1, whole or not, is read as none
    for one in [serde_json::json!(1), serde_json::json!(1.0)] {
        let mut weighed = canonical.clone();
        weighed["value"]["sum_of"][0]["weight"] = one;
        assert_eq!(from_json(&weighed), Ok(tree.clone()));
    }
    // a lone line weighed by 1 is the line's sum, as text and as JSON
    assert_eq!(
        parse(r##"sum(1*"# to maximum Life")>=60"##),
        parse(r##"sum("# to maximum Life")>=60"##)
    );
    let refused = |json: serde_json::Value, readings: &[&str]| {
        let e = from_json(&json).expect_err(&json.to_string());
        assert_eq!(e.readings, readings, "the readings of {json}");
    };
    refused(
        compared(serde_json::json!({ "sum_of": [ { "weight": 1, "value": life } ] })),
        &[r##"sum(line("# to maximum Life").arg1)>=60"##],
    );
    refused(
        compared(serde_json::json!({ "sum_of": [ { "value": { "pseudo": "total_life" } } ] })),
        &["pseudo.total_life>=60"],
    );
    refused(compared(serde_json::json!({ "sum_of": [] })), &[]);
    refused(
        compared(serde_json::json!({ "sum_of": [
            { "weight": 0, "value": { "field": "stack" } },
            { "value": { "pseudo": "total_life" } } ] })),
        &["pseudo.total_life>=60"],
    );
    refused(
        compared(serde_json::json!({ "sum_of": [
            { "weight": 0.00001, "value": { "field": "stack" } },
            { "value": { "pseudo": "total_life" } } ] })),
        &[],
    );
    // one occurrence's number is no term: the line's sum is
    refused(
        compared(serde_json::json!({ "sum_of": [
            { "weight": 2, "value": { "lines": life["sum"]["lines"], "slot": "arg1" } } ] })),
        &[r##"sum(2*line("# to maximum Life").arg1)>=60"##],
    );
    // a third level, its terms lifted into the second
    let inner = serde_json::json!({ "sum_of": [
        { "weight": 0.5, "value": { "field": "ilvl" } },
        { "weight": 0.5, "value": { "field": "stack" } } ] });
    refused(
        compared(serde_json::json!({ "sum_of": [
            { "value": { "field": "stack" } },
            { "value": { "sum_of": [
                { "value": { "field": "ilvl" } },
                { "weight": 2, "value": inner } ] } } ] })),
        &["sum(stack, sum(ilvl, ilvl, stack))>=60"],
    );
    // every weight, at any level, is read before any is multiplied: a
    // weight past four whole digits is refused for itself, where a third
    // level would otherwise multiply it into a reading
    let past = serde_json::json!({ "sum_of": [
        { "weight": 1e34, "value": { "field": "ilvl" } },
        { "value": { "field": "stack" } } ] });
    let e = from_json(&compared(serde_json::json!({ "sum_of": [
        { "value": { "field": "stack" } },
        { "weight": 2, "value": { "sum_of": [
            { "value": { "field": "ilvl" } },
            { "weight": 2, "value": past } ] } } ] })))
    .unwrap_err();
    assert!(e.message.contains("four whole digits"), "{e:?}");
    assert!(e.readings.is_empty(), "{e:?}");
    for weight in ["10000", "-10000", "12345.6", "0.00001"] {
        let e = parse(&format!("sum(stack, {weight}*ilvl)>=1")).unwrap_err();
        assert!(e.message.contains("four whole digits"), "{weight}: {e:?}");
    }
    parse("sum(stack, 9999.9999*ilvl, -9999.9999*stack)>=1").unwrap();
    // strict as every node is: a key that is not a term's
    assert!(
        from_json(&compared(serde_json::json!({ "sum_of": [
            { "value": { "field": "stack" }, "times": 2 },
            { "value": { "field": "ilvl" } } ] })))
        .is_err()
    );
}

/// A number in a query is one rule, said in words: at most ten whole
/// digits and five decimals. A typed number past it is refused at its own
/// span, whole or not, saying the rule and the nearest number it reads —
/// none past ten whole digits, where no number is nearer than another; a
/// tree's number is the float JSON decodes it to, held to the same rule by
/// the text it prints as, so `84.000000000000001` sent as a tree is 84. A
/// `holds` bound is a count, read by the count's rule and refused in its
/// words, a range's each end.
#[test]
fn a_number_in_a_query_is_held_to_one_rule_said_in_words() {
    let refusal = |written: &str, nearest: Option<&str>| {
        let refused = format!("a number in a query is {QUERY_RULE}, and `{written}` is not one");
        match nearest {
            Some(nearest) => format!("{refused}: the nearest one is {nearest}"),
            None => refused,
        }
    };
    for (text, span, nearest) in [
        ("ilvl=84.000000000000001", (5, 23), Some("84")),
        ("rarity=rare ilvl<84.000000000000001", (17, 35), Some("84")),
        ("ilvl=1.000006", (5, 13), Some("1.00001")),
        ("ilvl=-12345678901", (5, 17), None),
        ("ilvl=9999999999.999995", (5, 22), None),
        (
            "line(template:life arg1>=0.123456)",
            (25, 33),
            Some("0.12346"),
        ),
    ] {
        let e = parse(text).unwrap_err();
        assert_eq!(e.kind, ErrorKind::Unexpected, "{text}: {e:?}");
        assert_eq!(e.span, Some(span), "{text}: the number's span");
        assert_eq!(e.message, refusal(&text[span.0..span.1], nearest), "{text}");
    }
    // a weight keeps its own rule and its own words
    let e = parse("sum(stack, 0.000001*ilvl)>=1").unwrap_err();
    assert!(e.message.contains("four whole digits"), "{e:?}");
    // a tree: each number but a weight, wherever it stands
    let field = |value: serde_json::Value| serde_json::json!({ "field": "ilvl", "op": "=", "value": value });
    let sent: serde_json::Value =
        serde_json::from_str(r#"{ "field": "ilvl", "op": "=", "value": 84.000000000000001 }"#)
            .unwrap();
    assert_eq!(from_json(&sent), parse("ilvl=84"));
    for (json, written, nearest) in [
        (field(serde_json::json!(0.000001)), "0.000001", Some("0")),
        (
            field(serde_json::json!(12345678901_i64)),
            "12345678901",
            None,
        ),
        (
            field(serde_json::json!({ "from": 0, "to": 0.30000000000000004 })),
            "0.30000000000000004",
            Some("0.3"),
        ),
        (
            serde_json::json!({ "exists": "lines", "where": { "all": [
                { "attr": "template", "op": "=", "value": "# to maximum Life" },
                { "attr": "arg1", "op": ">=", "value": 90.000001 } ] } }),
            "90.000001",
            Some("90"),
        ),
        (
            serde_json::json!({ "value": { "sum_of": [ { "weight": 2, "value": { "field": "ilvl" } } ] },
                "op": "=", "number": 168.000001 }),
            "168.000001",
            Some("168"),
        ),
    ] {
        let e = from_json(&json).expect_err(&json.to_string());
        assert_eq!(e.kind, ErrorKind::Unexpected, "{json}: {e:?}");
        assert_eq!(e.message, refusal(written, nearest), "{json}");
    }
    // a count: a whole number written with a fraction of zeros is one, and
    // what is no count says the count's rule, at the bound that is not
    let count = "`holds` counts queries: its bound is a whole number from 0 to 4294967295, and `>` and `<` keep the count they ask for within them";
    assert_eq!(
        parse("holds(true())=1.000000"),
        parse("holds(true())=1"),
        "a fraction of zeros"
    );
    for (text, span) in [
        ("holds(true())=10000000000", (14, 25)),
        ("holds(true())>=1.5", (15, 18)),
        ("holds(true())=0.0000001", (14, 23)),
        ("holds(true())=1..10000000000", (17, 28)),
        ("holds(true())=-1..2", (14, 16)),
    ] {
        let e = parse(text).unwrap_err();
        assert_eq!(e.kind, ErrorKind::HoldsNeedsBound, "{text}: {e:?}");
        assert_eq!(e.message, count, "{text}");
        assert_eq!(e.span, Some(span), "{text}: the bound's span");
    }
}

/// A value for a field that takes a text — a text field, `id`, a line's
/// `template` — is the text that was typed, a number's spelling among it:
/// typed, its literal; sent as a tree, the text the number prints as, a
/// number too wide for the rule on `id` among them; and the text and the
/// tree each print and read back to it. A range there stays a range, and
/// only a tree built by hand holds a number there, which is refused.
#[test]
fn c104_a_number_for_a_field_that_takes_a_text_is_its_text() {
    let text = |field: &str, value: &str| Node::Test {
        field: field.into(),
        op: Op::Contains,
        value: Value::Text(value.into()),
    };
    assert_eq!(parse("name:1.10"), Ok(text("name", "1.10")));
    // a range is a range, for the binder to refuse
    assert_eq!(
        parse("name=1..2"),
        Ok(Node::Test {
            field: "name".into(),
            op: Op::Eq,
            value: Value::Range {
                from: Some(Number::Int(1)),
                to: Some(Number::Int(2)),
            },
        })
    );
    // an ordering is one refusal, the field's own words, typed or sent as
    // a tree, a number, a word or a range
    let takes = |name: &str| match name {
        "id" => "`id` takes `:` or `=` and a whole id, as an answer printed it".to_string(),
        name => {
            format!("`{name}` is text: it takes `:` contains, `=` the whole value, `~` a pattern")
        }
    };
    let field = |name: &str, value: serde_json::Value| serde_json::json!({ "field": name, "op": ">=", "value": value });
    let template = |value: serde_json::Value| {
        serde_json::json!({ "exists": "lines", "where":
            { "attr": "template", "op": ">=", "value": value } })
    };
    for (name, typed, sent) in [
        ("name", "name>=5", field("name", serde_json::json!(5))),
        ("name", "name>=abc", field("name", serde_json::json!("abc"))),
        (
            "name",
            "name>=1..2",
            field("name", serde_json::json!({ "from": 1, "to": 2 })),
        ),
        // the operator first: an endpoint outside the number rule is
        // never read before it
        (
            "name",
            "name>=10000000000..2",
            field(
                "name",
                serde_json::json!({ "from": 10000000000_i64, "to": 2 }),
            ),
        ),
        ("id", "id>=5", field("id", serde_json::json!(5))),
        (
            "template",
            "line(template>=5)",
            template(serde_json::json!(5)),
        ),
        (
            "template",
            "line(template>=abc)",
            template(serde_json::json!("abc")),
        ),
    ] {
        for e in [parse(typed).unwrap_err(), from_json(&sent).unwrap_err()] {
            assert_eq!(e.kind, ErrorKind::OperatorMismatch, "{typed}: {e:?}");
            assert_eq!(e.message, takes(name), "{typed}");
        }
    }
    assert_eq!(parse("ID:0123456789"), Ok(text("id", "0123456789")));
    assert_eq!(
        parse("line(template:1.10)"),
        Ok(Node::Members {
            of: Collection::Lines,
            where_: Box::new(Member::Test {
                attr: "template".into(),
                op: Op::Contains,
                value: Value::Text("1.10".into()),
            }),
        })
    );
    for (json, field, written) in [
        (
            serde_json::json!({ "field": "name", "op": ":", "value": 1.1 }),
            "name",
            "1.1",
        ),
        (
            serde_json::json!({ "field": "Name", "op": ":", "value": 1.0 }),
            "name",
            "1",
        ),
        (
            serde_json::json!({ "field": "id", "op": ":", "value": 12345678901234567890_u64 }),
            "id",
            "12345678901234567000",
        ),
    ] {
        let tree = from_json(&json).unwrap_or_else(|e| panic!("{json}: {e:?}"));
        assert_eq!(tree, text(field, written), "{json}");
        assert_eq!(parse(&print(&tree)), Ok(tree), "{json}");
    }
    let hand_built = Node::Test {
        field: "name".into(),
        op: Op::Contains,
        value: Value::Number(Number::Float(1.1)),
    };
    assert_eq!(check(&hand_built).map_err(|e| e.kind), Err(ErrorKind::Tree));
}

/// A whole number is an `Int` exactly when an i64 holds it, which is what
/// the parser reads such digits as: the edge a generated f64 rarely lands
/// on. Past ten whole digits a tree holding one is refused, by the rule a
/// typed number is held to, and its constructor still gives one tree.
#[test]
fn c104_a_whole_number_at_the_edge_of_an_i64_has_one_tree() {
    let two_63 = 9_223_372_036_854_775_808.0_f64;
    for f in [
        9.089555452199103e18,
        two_63,
        -two_63,
        two_63 - 1024.0,
        9.0e15,
        -0.0,
        1.0e300,
    ] {
        let tree = Node::Test {
            field: "ilvl".into(),
            op: Op::Ge,
            value: Value::Number(Number::from_f64(f)),
        };
        if f == 0.0 {
            assert!(check(&tree).is_ok());
            assert_eq!(parse(&print(&tree)), Ok(tree), "{f:e}");
        } else {
            let kind = |e: LanguageError| e.kind;
            assert_eq!(
                check(&tree).map_err(kind),
                Err(ErrorKind::Unexpected),
                "{f:e}"
            );
            assert_eq!(
                parse(&print(&tree)).map_err(kind),
                Err(ErrorKind::Unexpected),
                "{f:e}"
            );
        }
    }
    assert_eq!(
        Number::from_f64(two_63 - 1024.0),
        Number::Int(9_223_372_036_854_774_784)
    );
    assert_eq!(Number::from_f64(two_63), Number::Float(two_63));
    assert_eq!(Number::from_f64(-two_63), Number::Int(i64::MIN));
}

// ---- generated trees -------------------------------------------------------------

const FIELDS: &[&str] = &[
    "name",
    "typeline",
    "base",
    "text",
    "rarity",
    "class",
    "ilvl",
    "league",
    "tab",
    "id",
    "sockets",
    "sockets.red",
    "price.amount",
    "reqlevel",
    "line",
    "holds",
    "true",
];
const NAMES: &[&str] = &[
    "corrupted",
    "fractured",
    "note",
    "priced",
    "price.lot",
    "reqlevel",
];
const ATTRS: &[&str] = &["source", "template", "red", "green", "size", "kind"];
/// Quoted templates with the slot words each takes (`template.rs`).
const TEMPLATES: &[(&str, &[&str])] = &[
    ("# to maximum Life", &["arg1"]),
    (
        "Adds # to # Cold Damage",
        &["low", "high", "avg", "arg1", "arg2"],
    ),
    (
        "# to # Added Physical Damage per # Armour or Evasion Rating on Shield",
        &["low", "high", "avg", "arg1", "arg2", "arg3"],
    ),
    (
        "Adds # to # Fire Damage and # to # Cold Damage",
        &["arg1", "arg2", "arg3", "arg4"],
    ),
    ("Bow: Adds (#-#) to (#-#) Cold Damage", &["arg1", "arg4"]),
    (
        "Monsters' Action Speed cannot be modified\nbelow \"Base\" \\ Value by #%",
        &["arg1"],
    ),
];
const SLOTS: &[&str] = &["low", "high", "avg", "arg1", "arg2", "arg12"];

fn pick(of: &'static [&'static str]) -> impl Strategy<Value = String> {
    proptest::sample::select(of).prop_map(str::to_string)
}

fn text() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z_][a-zA-Z0-9_]{0,8}",
        "[0-9]{1,4}",
        Just("and".to_string()),
        Just("OR".to_string()),
        // quotes, backslashes, row breaks, `#`, operators, other scripts
        "[ -~\\n]{0,12}",
        "\\PC{0,8}",
    ]
}

/// Numbers as an author writes them, under the rule a number in a query
/// is held to: whole, or up to five decimal places, at most ten whole
/// digits, to the rule's edges. Every finite f64 has its own test below,
/// through the text alone.
fn number() -> impl Strategy<Value = Number> {
    prop_oneof![
        (-9_999_999_999i64..=9_999_999_999).prop_map(Number::Int),
        (-100_000_000i64..100_000_000).prop_map(|n| Number::from_f64(n as f64 / 10_000.0)),
        (-999_999_999_999_999i64..=999_999_999_999_999)
            .prop_map(|n| Number::from_f64(n as f64 / 100_000.0)),
    ]
}

/// Whether a printed number is one the rule reads, counted here from its
/// text alone: at most ten whole digits, leading zeroes aside, and five
/// decimals.
fn under_the_rule(text: &str) -> bool {
    let digits = text.trim_start_matches('-');
    let (whole, decimals) = digits.split_once('.').unwrap_or((digits, ""));
    whole.trim_start_matches('0').len() <= 10 && decimals.len() <= 5
}

fn range() -> impl Strategy<Value = Value> {
    (number(), number(), 0..3u8).prop_map(|(a, b, shape)| {
        let (low, high) = if a.as_f64() <= b.as_f64() {
            (a, b)
        } else {
            (b, a)
        };
        match shape {
            0 => Value::Range {
                from: Some(low),
                to: None,
            },
            1 => Value::Range {
                from: None,
                to: Some(high),
            },
            _ => Value::Range {
                from: Some(low),
                to: Some(high),
            },
        }
    })
}

/// An operator with a right-hand side it takes.
fn op_value() -> impl Strategy<Value = (Op, Value)> {
    prop_oneof![
        text().prop_map(|t| (Op::Contains, Value::Text(t))),
        number().prop_map(|n| (Op::Contains, Value::Number(n))),
        text().prop_map(|t| (Op::Eq, Value::Text(t))),
        text().prop_map(|t| (Op::Match, Value::Text(t))),
        range().prop_map(|r| (Op::Eq, r)),
        (
            proptest::sample::select(&[Op::Eq, Op::Gt, Op::Ge, Op::Lt, Op::Le][..]),
            number()
        )
            .prop_map(|(op, n)| (op, Value::Number(n))),
    ]
}

fn numeric() -> impl Strategy<Value = (Op, Value)> {
    prop_oneof![
        range().prop_map(|r| (Op::Eq, r)),
        (
            proptest::sample::select(&[Op::Eq, Op::Gt, Op::Ge, Op::Lt, Op::Le][..]),
            number()
        )
            .prop_map(|(op, n)| (op, Value::Number(n))),
    ]
}

/// The fields of [`FIELDS`] that take a text, whose value is never a
/// number: one typed there is the text it was typed as.
const TEXT_FIELDS: &[&str] = &["name", "typeline", "base", "text", "league", "tab", "id"];

/// A member's condition. `slots`: the slot words it may name; a quoted
/// template is only ever added by `lines`, which knows the words it takes.
fn member(slots: &'static [&'static str]) -> impl Strategy<Value = Member> {
    let leaf = prop_oneof![
        (pick(ATTRS), op_value())
            .prop_filter(
                "a quoted template is `lines`' to add, and a template is text",
                |(attr, (op, value))| {
                    !(attr == "template"
                        && (matches!(value, Value::Number(_))
                            || *op == Op::Eq && matches!(value, Value::Text(_))))
                }
            )
            .prop_map(|(attr, (op, value))| Member::Test { attr, op, value }),
        (pick(slots), numeric()).prop_map(|(attr, (op, value))| Member::Test { attr, op, value }),
        pick(NAMES).prop_map(Member::Is),
        any::<bool>().prop_map(Member::Const),
    ];
    leaf.prop_recursive(3, 12, 3, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 2..4).prop_map(Member::All),
            proptest::collection::vec(inner.clone(), 2..4).prop_map(Member::Any),
            inner.prop_map(|m| Member::Not(Box::new(m))),
        ]
    })
}

/// A line's group and a slot word it takes: over one quoted template, whose
/// own numbers say which slots exist, or over none, where any slot may be
/// named.
fn lines() -> impl Strategy<Value = (Member, String)> {
    let quoted = proptest::sample::select(TEMPLATES).prop_flat_map(|(template, slots)| {
        let template_test = Member::Test {
            attr: "template".to_string(),
            op: Op::Eq,
            value: Value::Text(template.to_string()),
        };
        (
            proptest::collection::vec(member(slots), 0..3),
            0..3usize,
            pick(slots),
        )
            .prop_map(move |(mut rest, at, slot)| {
                rest.insert(at.min(rest.len()), template_test.clone());
                let group = if rest.len() == 1 {
                    rest.remove(0)
                } else {
                    Member::All(rest)
                };
                (group, slot)
            })
    });
    prop_oneof![quoted, (member(SLOTS), pick(SLOTS))]
}

/// A weight as an author writes one (`exact::reads`), 1 most often,
/// which is none, and never 0.
fn weight() -> impl Strategy<Value = Number> {
    prop_oneof![
        3 => Just(Weighed::ONE),
        2 => (-100_000_000i64..100_000_000)
            .prop_filter("a weight of 0 is refused", |n| *n != 0)
            .prop_map(|n| Number::from_f64(n as f64 / 10_000.0)),
    ]
}

/// A sum of several values over `terms` (C215): two terms at least, or
/// one weighed.
fn weighed_sum(terms: impl Strategy<Value = ValueRef>) -> impl Strategy<Value = ValueRef> {
    proptest::collection::vec((weight(), terms), 1..4).prop_filter_map(
        "a lone term with no weight is itself",
        |terms| {
            let terms: Vec<Weighed> = terms
                .into_iter()
                .map(|(weight, value)| Weighed { weight, value })
                .collect();
            (terms.len() > 1 || terms[0].weighed()).then_some(ValueRef::WeighedSum(terms))
        },
    )
}

fn value_ref() -> impl Strategy<Value = ValueRef> {
    let term = || prop_oneof![one_value(), pick(FIELDS).prop_map(ValueRef::Field),];
    prop_oneof![
        3 => one_value(),
        1 => weighed_sum(prop_oneof![3 => term(), 1 => weighed_sum(term())]),
    ]
}

/// A value of one thing: a computed value, or a line's sum.
fn one_value() -> impl Strategy<Value = ValueRef> {
    prop_oneof![
        ("[a-z][a-z0-9_]{0,8}", proptest::option::of(pick(SLOTS)))
            .prop_filter("a name is never a word of the grammar", |(name, _)| {
                !["and", "or", "not"].contains(&name.as_str())
            })
            .prop_map(|(name, slot)| ValueRef::Pseudo { name, slot }),
        lines().prop_map(|(lines, slot)| ValueRef::Sum {
            lines: Box::new(lines),
            slot
        }),
    ]
}

fn node() -> impl Strategy<Value = Node> {
    let leaf = prop_oneof![
        (pick(FIELDS), op_value())
            .prop_filter("an empty phrase finds nothing", |(field, (op, value))| {
                !(field == "text" && *op == Op::Contains && *value == Value::Text(String::new()))
            })
            .prop_filter("a text field's value is a text", |(field, (_, value))| {
                !(TEXT_FIELDS.contains(&field.as_str()) && matches!(value, Value::Number(_)))
            })
            .prop_map(|(field, (op, value))| Node::Test { field, op, value }),
        pick(NAMES).prop_map(Node::Has),
        pick(NAMES).prop_map(Node::Is),
        any::<bool>().prop_map(Node::Const),
        lines().prop_map(|(group, _)| Node::Members {
            of: Collection::Lines,
            where_: Box::new(group)
        }),
        member(&["red", "blue", "size"]).prop_map(|group| Node::Members {
            of: Collection::Links,
            where_: Box::new(group)
        }),
        (value_ref(), numeric()).prop_map(|(value, (op, rhs))| Node::Compare { value, op, rhs }),
        value_ref().prop_map(|v| Node::Undecided(Probe::Thing(v))),
        pick(FIELDS).prop_map(|f| Node::Undecided(Probe::Thing(ValueRef::Field(f)))),
        lines().prop_map(|(lines, slot)| {
            Node::Undecided(Probe::Thing(ValueRef::Projection {
                lines: Box::new(lines),
                slot,
            }))
        }),
    ];
    leaf.prop_recursive(4, 24, 4, |inner| {
        prop_oneof![
            proptest::collection::vec(inner.clone(), 2..5).prop_map(Node::All),
            proptest::collection::vec(inner.clone(), 2..5).prop_map(Node::Any),
            inner.clone().prop_map(|n| Node::Not(Box::new(n))),
            inner
                .clone()
                .prop_map(|n| Node::Undecided(Probe::Term(Box::new(n)))),
            (
                proptest::collection::vec(inner, 1..4),
                0..5u32,
                0..5u32,
                0..3u8
            )
                .prop_map(|(of, a, b, shape)| {
                    let (low, high) = (a.min(b), a.max(b));
                    let (min, max) = match shape {
                        0 => (Some(low), None),
                        1 => (None, Some(high)),
                        _ => (Some(low), Some(high)),
                    };
                    Node::Holds { of, min, max }
                }),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// C104 — every tree the language can say prints to a text that parses
    /// back to it, and that text is canonical: printing the parsed text
    /// gives it again. The JSON form makes the same trip.
    #[test]
    fn c104_a_generated_tree_survives_its_text_and_its_json(tree in node()) {
        prop_assert!(check(&tree).is_ok(), "the generator made an invalid tree: {:?}", check(&tree));
        let text = print(&tree);
        let parsed = parse(&text);
        prop_assert_eq!(parsed.as_ref(), Ok(&tree), "the text was `{}`", text);
        prop_assert_eq!(print(&parsed.unwrap()), text);
        prop_assert_eq!(from_json(&to_json(&tree)), Ok(tree.clone()));
        let wire = serde_json::to_string(&tree).unwrap();
        prop_assert_eq!(serde_json::from_str::<Node>(&wire).ok(), Some(tree));
    }

    /// A number has one spelling, and it reads back as the same number
    /// where the rule reads it; any other is refused, by its text and as
    /// a tree.
    #[test]
    fn c104_any_finite_number_survives_its_text_or_is_refused(f in prop_oneof![
        any::<f64>().prop_filter("finite", |f| f.is_finite()),
        (-99_999_999_999_999_999i64..=99_999_999_999_999_999).prop_map(|n| n as f64 / 1_000_000.0),
    ]) {
        let tree = Node::Test { field: "ilvl".into(), op: Op::Ge, value: Value::Number(Number::from_f64(f)) };
        let text = print(&tree);
        if under_the_rule(&text["ilvl>=".len()..]) {
            prop_assert_eq!(parse(&text), Ok(tree));
        } else {
            prop_assert_eq!(parse(&text).map_err(|e| e.kind), Err(ErrorKind::Unexpected));
            prop_assert_eq!(check(&tree).map_err(|e| e.kind), Err(ErrorKind::Unexpected));
        }
    }

    /// What `--sort` and `--sum` take makes the same trip.
    #[test]
    fn c104_a_generated_value_survives_its_text(value in prop_oneof![
        value_ref(),
        pick(FIELDS).prop_map(ValueRef::Field),
        lines().prop_map(|(lines, slot)| ValueRef::Projection { lines: Box::new(lines), slot }),
    ]) {
        let text = print_value(&value);
        prop_assert_eq!(parse_value(&text), Ok(value), "the text was `{}`", text);
    }

    /// C47 — no text makes the parser panic: it is a query or a structured
    /// error whose span lies inside the text.
    #[test]
    fn c47_any_text_is_a_query_or_a_structured_error(text in "[ -~\\n]{0,40}|\\PC{0,20}") {
        if let Err(e) = parse(&text) {
            prop_assert!(e.span.is_none_or(|(a, b)| a <= b && b <= text.len()), "{:?}", e);
        }
    }
}
