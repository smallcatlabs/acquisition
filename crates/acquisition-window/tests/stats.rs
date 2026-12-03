//! The stat lines a person adds: groups and stats made by acts, what
//! they mean held to the search's trade translation of the same site
//! query, a line's key its own for good, and the finder a stat is picked
//! from.

use std::collections::BTreeMap;

use acquisition_search::Translation;
use acquisition_search::trade::catalogue::catalogue;
use acquisition_search::trade::translate::{group_value_keys, stat_value_keys};
use acquisition_search::trade::vocabulary::vocabulary;
use acquisition_window::Document;
use acquisition_window::document::{FormInput, StatGroup, StatSection};
use acquisition_window::find::{self, Find, Finder, find};
use acquisition_window::form::Told;
use serde_json::{Value, json};

use crate::world::{World, drawn, standard, state, world};

/// Two stats of the site's, by the ids its query names them by, which a
/// seeded ring carries: `+# to maximum Life` and `+#% to Fire
/// Resistance`, explicit. Each document that draws one says its text.
const LIFE: &str = "explicit.stat_3299347043";
const FIRE: &str = "explicit.stat_3372524247";

/// The document's stat section, which stands open.
fn section(document: &Document) -> &StatSection {
    document
        .form
        .iter()
        .find_map(|group| group.stats.as_ref())
        .expect("the stat section stands open")
}

fn act(world: &mut World, address: &str, acts: Value) -> Document {
    world.after(address, &acts.to_string())
}

fn edit(input: &str, text: &str) -> Value {
    json!({ "edit": { "input": input, "text": text } })
}

/// The group types the catalogue runs, read from it.
fn kinds_run() -> Vec<String> {
    catalogue()
        .unwrap()
        .rows()
        .iter()
        .filter(|row| row.disposition.runs())
        .filter_map(|row| row.key.strip_prefix("stats."))
        .filter(|kind| !kind.contains('.'))
        .map(str::to_string)
        .collect()
}

fn translated(query: &Value) -> Translation {
    let decoded = acquisition_search::decode_json(&json!({ "query": query })).unwrap();
    acquisition_search::translate(&decoded).unwrap()
}

/// What a clause tells its line: nothing where it runs and has no note.
fn told_of(translation: &Translation, at: &str) -> Option<Told> {
    let clause = translation
        .clauses
        .iter()
        .find(|clause| clause.at == at)
        .unwrap_or_else(|| panic!("no clause at {at}"));
    (!clause.status.runs() || !clause.notes.is_empty()).then(|| Told {
        runs: clause.status.runs(),
        words: clause.notes.clone(),
    })
}

/// A number as the site's query holds what a person typed in a box.
fn typed(text: &str) -> Value {
    json!(text.parse::<i64>().unwrap())
}

/// The group `group` of a document filled by `fill` (a part of the
/// group's own, or of a stat's, to its text or to none), then held to
/// the translation of the same site query, written here from the kind,
/// the two stats and the texts alone: the query the list is drawn
/// under, and what the group and each stat is told, at their own keys
/// and nowhere else.
fn means_the_site_query(
    world: &mut World,
    made: &Document,
    kind: &str,
    fill: &dyn Fn(bool, &str) -> Option<&'static str>,
) -> Translation {
    let group: StatGroup = section(made)
        .groups
        .iter()
        .find(|group| group.kind == kind && !group.lines.is_empty())
        .expect("the group")
        .clone();
    let mut edits = Vec::new();
    let mut value = |inputs: &[FormInput], of_group: bool| {
        let mut held = serde_json::Map::new();
        for input in inputs {
            let part = input.part.expect("a part");
            if let Some(text) = fill(of_group, part) {
                edits.push(edit(&input.name, text));
                held.insert(part.to_string(), typed(text));
            }
        }
        held
    };
    let mut site = json!({ "type": kind, "filters": [] });
    let own = value(&group.inputs, true);
    if !own.is_empty() {
        site["value"] = Value::Object(own);
    }
    for (line, id) in group.lines.iter().zip([LIFE, FIRE]) {
        let mut filter = json!({ "id": id });
        let held = value(&line.inputs, false);
        if !held.is_empty() {
            filter["value"] = Value::Object(held);
        }
        site["filters"].as_array_mut().unwrap().push(filter);
    }
    let filled = act(world, &made.address, Value::Array(edits));
    let translation = translated(&json!({ "stats": [site] }));
    assert_eq!(drawn(&filled).query, translation.text, "{kind}");

    let shown = section(&filled)
        .groups
        .iter()
        .find(|shown| shown.key == group.key)
        .expect("the group");
    let mut told = BTreeMap::new();
    assert_eq!(shown.told, told_of(&translation, "stats.0"), "{kind}");
    told.extend(shown.told.clone().map(|told| (shown.key.clone(), told)));
    for (m, line) in shown.lines.iter().enumerate() {
        let at = format!("stats.0.{m}");
        assert_eq!(line.told, told_of(&translation, &at), "{kind} {at}");
        told.extend(
            line.told
                .clone()
                .map(|told| (line.key.clone().unwrap(), told)),
        );
    }
    // nothing is told at any other name: not at the empty group before
    // it, nor at a place among the site's `stats`
    assert_eq!(state(&filled).search().fold().told, told, "{kind}");
    translation
}

/// Each kind the catalogue runs, read from it: a group of it made by an
/// act after an empty group that holds bounds of its own, two stats
/// picked into it, and what it means held to the translation
/// ([`means_the_site_query`]), once with every input the document draws
/// filled and once as a query that runs and adds a term. The inputs
/// drawn are the keys the translation takes for the kind, less `option`,
/// whose row does not run.
#[test]
fn each_kind_the_catalogue_runs_means_what_the_translation_writes_of_its_site_query() {
    let kinds = kinds_run();
    assert!(kinds.len() >= 6, "{kinds:?}");
    for kind in &kinds {
        let mut world = world();
        // an empty group stands before it, its own bound typed: it is
        // left out of the site's `stats`, so the group under test is
        // the site's first while it is the search's second
        let made = act(
            &mut world,
            &standard(),
            json!([{ "group": { "kind": "count" } }, { "group": { "kind": kind } }]),
        );
        let (before, key) = match &section(&made).groups[..] {
            [before, group] => (before.key.clone(), group.key.clone()),
            other => panic!("{kind}: {other:?}"),
        };
        let made = act(
            &mut world,
            &made.address,
            json!([
                edit(&format!("{before}.min"), "1"),
                { "stat": { "id": LIFE, "group": key } },
                { "stat": { "id": FIRE, "group": key } },
            ]),
        );
        let group = &section(&made).groups[1];
        assert_eq!(
            (group.key.as_str(), group.kind),
            (key.as_str(), kind.as_str())
        );
        let labels: Vec<(&str, Option<&str>)> = group
            .lines
            .iter()
            .map(|line| (line.label.as_str(), line.category))
            .collect();
        assert_eq!(
            labels,
            [
                ("+# to maximum Life", Some("explicit")),
                ("+#% to Fire Resistance", Some("explicit"))
            ]
        );
        let parts = |inputs: &[FormInput]| -> Vec<&str> {
            inputs.iter().map(|input| input.part.unwrap()).collect()
        };
        assert_eq!(parts(&group.inputs), group_value_keys(kind), "{kind}");
        let taken: Vec<&str> = stat_value_keys(kind)
            .iter()
            .copied()
            .filter(|part| *part != "option")
            .collect();
        for line in &group.lines {
            assert_eq!(parts(&line.inputs), taken, "{kind}");
        }

        // every drawn input filled
        means_the_site_query(&mut world, &made, kind, &|of_group, part| {
            Some(match (of_group, part) {
                (true, "min") => "1",
                (true, _) => "2",
                (false, "min") => "10",
                (false, "max") => "200",
                (false, _) => "3",
            })
        });

        // a query that runs and adds a term: a weighted sum by its
        // group's bound and a weight on each stat, no stat bounded; any
        // other kind by a bound on each stat, and its own where it
        // takes one
        let weighted = taken.contains(&"weight");
        let runs = means_the_site_query(&mut world, &made, kind, &|of_group, part| match (
            of_group, weighted, part,
        ) {
            (true, true, "min") => Some("100"),
            (false, true, "weight") => Some("1"),
            (true, false, "min") => Some("1"),
            (false, false, "min") => Some("10"),
            _ => None,
        });
        assert!(!runs.text.is_empty(), "{kind}: {runs:?}");
        assert!(runs.remainder.is_empty(), "{kind}: {:?}", runs.remainder);
        assert!(
            runs.clauses.iter().all(|clause| clause.status.runs()),
            "{kind}: {:?}",
            runs.clauses
        );
    }
}

/// The text each input of the section holds, by its name.
fn texts(document: &Document) -> BTreeMap<String, String> {
    section(document)
        .groups
        .iter()
        .flat_map(|group| {
            group
                .inputs
                .iter()
                .chain(group.lines.iter().flat_map(|line| &line.inputs))
        })
        .map(|input| (input.name.clone(), input.text.clone()))
        .collect()
}

/// Every key of the section, groups and stats, in the order drawn.
fn keys(document: &Document) -> Vec<String> {
    section(document)
        .groups
        .iter()
        .flat_map(|group| {
            [group.key.clone()]
                .into_iter()
                .chain(group.lines.iter().map(|line| line.key.clone().unwrap()))
        })
        .collect()
}

/// A line's key is its own for good. With three stats in a group, the
/// first removed leaves the other two their texts, and an edit naming
/// the removed stat's input changes nothing. A key is never made twice
/// in a search: the last line made removed, the next takes the key
/// after it, so an edit of the removed line that rides the same ask
/// lands nowhere; and over a run of adds and removes every key made is
/// new.
#[test]
fn a_lines_key_is_its_own_and_is_never_made_twice() {
    let mut world = world();
    // a stat picked into no group makes the And group that holds it
    let three = act(
        &mut world,
        &standard(),
        json!([{ "stat": { "id": LIFE } }, { "stat": { "id": FIRE, "group": "1" } },
               { "stat": { "id": LIFE, "group": "1" } }]),
    );
    assert_eq!(keys(&three), ["1", "2", "3", "4"]);
    assert_eq!(section(&three).groups[0].kind, "and");
    let typed = act(
        &mut world,
        &three.address,
        json!([
            edit("2.min", "10"),
            edit("3.min", "20"),
            edit("4.max", "30")
        ]),
    );
    let removed = act(
        &mut world,
        &typed.address,
        json!([{ "remove": { "line": "2" } }]),
    );
    assert_eq!(keys(&removed), ["1", "3", "4"]);
    assert_eq!(
        texts(&removed),
        BTreeMap::from(
            [
                ("3.min", "20"),
                ("3.max", ""),
                ("4.min", ""),
                ("4.max", "30")
            ]
            .map(|(name, text)| (name.to_string(), text.to_string()))
        )
    );
    assert!(
        !removed.address.contains("\"2.min\""),
        "a removed line's text goes with it: {}",
        removed.address
    );
    let late = act(&mut world, &removed.address, json!([edit("2.min", "99")]));
    assert_eq!(late.address, removed.address);

    // the last line made removed, and another added in the same ask: an
    // edit of the removed one that follows reaches no line
    let again = act(
        &mut world,
        &removed.address,
        json!([{ "remove": { "line": "4" } }, { "stat": { "id": FIRE, "group": "1" } },
               edit("4.max", "7"), edit("5.max", "8")]),
    );
    assert_eq!(keys(&again), ["1", "3", "5"]);
    assert_eq!(texts(&again)["5.max"], "8");
    assert!(!again.address.contains("\"4.max\""), "{}", again.address);

    // a run of adds and removes: every key made is one never seen
    let mut seen: Vec<String> = keys(&again);
    seen.extend(["2".to_string(), "4".to_string()]);
    let mut at = again;
    for acts in [
        json!([{ "remove": { "line": "1" } }]),
        json!([{ "group": { "kind": "count" } }]),
        json!([{ "stat": { "id": LIFE } }]),
        json!([{ "remove": { "line": "8" } }, { "remove": { "line": "6" } }, { "stat": { "id": LIFE } }]),
        json!([{ "group": { "kind": "not" } }, { "remove": { "line": "7" } }, { "group": { "kind": "if" } }]),
    ] {
        at = act(&mut world, &at.address, acts);
        for key in keys(&at) {
            if !seen.contains(&key) {
                let made: u32 = key.parse().unwrap();
                assert!(
                    seen.iter().all(|old| old.parse::<u32>().unwrap() < made),
                    "{key} after {seen:?}"
                );
                seen.push(key);
            }
        }
    }
    // twelve lines were made, and their keys are the first twelve
    let mut made: Vec<u32> = seen.iter().map(|key| key.parse().unwrap()).collect();
    made.sort();
    assert_eq!(made, (1..=12).collect::<Vec<u32>>());
}

/// A kind changed drops the texts its new kind takes no input for and
/// keeps the rest; and an act that names a kind the catalogue does not
/// run, a stat the vocabulary lacks or runs neither way, or a key the
/// search has not, leaves the state as it was.
#[test]
fn a_kind_changed_keeps_the_texts_it_takes_and_an_act_of_nothing_changes_nothing() {
    let mut world = world();
    let sum = act(
        &mut world,
        &standard(),
        json!([{ "group": { "kind": "weight" } }, { "stat": { "id": LIFE, "group": "1" } },
               edit("1.min", "100"), edit("1.max", "900"), edit("2.weight", "2"),
               edit("2.min", "5")]),
    );
    assert_eq!(texts(&sum).len(), 5);
    // a count takes the group's bounds and a stat's, and no weight
    let count = act(
        &mut world,
        &sum.address,
        json!([{ "kind": { "group": "1", "kind": "count" } }]),
    );
    assert_eq!(section(&count).groups[0].kind, "count");
    assert_eq!(
        texts(&count),
        BTreeMap::from(
            [
                ("1.min", "100"),
                ("1.max", "900"),
                ("2.min", "5"),
                ("2.max", "")
            ]
            .map(|(name, text)| (name.to_string(), text.to_string()))
        )
    );
    assert!(!count.address.contains("weight"), "{}", count.address);
    // an And group takes no bound of its own
    let and = act(
        &mut world,
        &count.address,
        json!([{ "kind": { "group": "1", "kind": "and" } }]),
    );
    assert_eq!(
        texts(&and),
        BTreeMap::from(
            [("2.min", "5"), ("2.max", "")]
                .map(|(name, text)| (name.to_string(), text.to_string()))
        )
    );
    // a weight typed where no input takes one is no edit
    let unheld = act(
        &mut world,
        &and.address,
        json!([edit("2.weight", "4"), edit("1.min", "1")]),
    );
    assert_eq!(unheld.address, and.address);

    // the finder lists a stat that runs neither way, which says why
    let unrun = find(&Find {
        finder: Finder::Stat,
        words: "area contains".to_string(),
    })
    .unwrap()
    .entries
    .into_iter()
    .find(|entry| entry.why.is_some())
    .expect("a stat that runs neither alone nor with a bound");
    for nothing in [
        // a kind the catalogue does not run, and ones it has no row for
        json!({ "group": { "kind": "crucible" } }),
        json!({ "group": { "kind": "filter.option" } }),
        json!({ "group": { "kind": "" } }),
        json!({ "kind": { "group": "1", "kind": "mercenary" } }),
        // the kind it has
        json!({ "kind": { "group": "1", "kind": "and" } }),
        // a stat the vocabulary lacks, and one that runs neither way
        json!({ "stat": { "id": "explicit.stat_0", "group": "1" } }),
        json!({ "stat": { "id": "explicit.stat_0" } }),
        json!({ "stat": { "id": unrun.id, "group": "1" } }),
        json!({ "stat": { "id": unrun.id } }),
        // a key the search has not: one never made, one written another
        // way, and a stat's where a group's is named
        json!({ "stat": { "id": LIFE, "group": "9" } }),
        json!({ "stat": { "id": LIFE, "group": "01" } }),
        json!({ "stat": { "id": LIFE, "group": "2" } }),
        json!({ "kind": { "group": "2", "kind": "not" } }),
        json!({ "kind": { "group": "9", "kind": "not" } }),
        json!({ "remove": { "line": "9" } }),
        json!({ "remove": { "line": "" } }),
    ] {
        let after = act(&mut world, &and.address, json!([nothing.clone()]));
        assert_eq!(after.address, and.address, "{nothing}");
    }
}

/// The stat section is a group of the form after the site's: closed
/// until a person opens it or it holds a stat, and closed again by its
/// heading only where it holds none and no text is typed in it, so no
/// input that holds a text is hidden. Open, it draws the kinds a group
/// may be and, where the search holds no group, a finder of no group.
#[test]
fn the_stat_section_stands_open_where_it_holds_a_stat_or_a_text_or_a_person_opened_it() {
    let mut world = world();
    let closed = world.after(&standard(), "[]");
    let last = closed.form.last().unwrap();
    assert_eq!(
        (
            last.group.as_str(),
            last.title.as_deref(),
            last.open,
            &last.stats
        ),
        ("stats", Some("Stat Filters"), false, &None)
    );
    let heading = json!([{ "heading": { "group": "stats" } }]);
    let opened = act(&mut world, &standard(), heading.clone());
    let shown = section(&opened);
    assert!(shown.groups.is_empty() && shown.finder);
    assert_eq!(
        shown
            .kinds
            .iter()
            .map(|(kind, _)| kind.to_string())
            .collect::<Vec<_>>(),
        kinds_run()
    );
    // what a reload asks draws the same, and its heading closes it
    assert_eq!(world.after(&opened.address, "[]").form, opened.form);
    assert_eq!(
        act(&mut world, &opened.address, heading.clone()).address,
        standard()
    );

    // an empty group opens nothing by itself, and has a finder of its
    // own: none stands after the groups
    let grouped = act(
        &mut world,
        &standard(),
        json!([{ "group": { "kind": "if" } }]),
    );
    assert!(!section(&grouped).finder);
    // a stat an address carries with no click holds the section open,
    // whatever is clicked
    let held = r#"{"league":{"realm":"pc","name":"Standard"},"searches":[{"name":"Search",
        "stats":[{"key":1,"kind":"and","stats":[{"key":2,"id":"explicit.stat_3299347043"}]}],"made":2}]}"#;
    let carried = world.after(held, "[]");
    assert_eq!(keys(&carried), ["1", "2"]);
    assert_eq!(
        act(&mut world, &carried.address, heading.clone()).address,
        carried.address
    );
    // its last stat removed, it stands open until its heading is clicked
    let emptied = act(
        &mut world,
        &carried.address,
        json!([{ "remove": { "line": "2" } }]),
    );
    assert!(emptied.form.last().unwrap().open);
    let shut = act(&mut world, &emptied.address, heading.clone());
    assert!(!shut.form.last().unwrap().open);
    // a text in a group's own bound holds it open with no stat in it,
    // whatever is clicked, and blanked, the heading closes it again
    let bounded = act(
        &mut world,
        &standard(),
        json!([{ "group": { "kind": "count" } }, edit("1.min", "2")]),
    );
    let clicked = act(&mut world, &bounded.address, heading.clone());
    assert_eq!(clicked.address, bounded.address);
    assert!(clicked.form.last().unwrap().open);
    let blanked = act(
        &mut world,
        &bounded.address,
        json!([edit("1.min", ""), heading[0]]),
    );
    assert!(!blanked.form.last().unwrap().open);
}

/// The stat finder lists what the search's vocabulary lists for the
/// same words, in its order, the rest counted; an entry that runs
/// neither way says why and every other says nothing. The value finder
/// lists what the value listing lists for the same words, in its order,
/// each entry by its first text and group, none with a why.
#[test]
fn the_finder_lists_what_the_vocabulary_lists_in_its_order() {
    for words in [
        "life",
        "item level",
        "~fire res",
        "",
        "no such value anywhere",
    ] {
        let found = find(&Find {
            finder: Finder::Value,
            words: words.to_string(),
        })
        .unwrap();
        let listed = acquisition_search::trade::vocabulary::values(words, find::MOST).unwrap();
        assert_eq!(found.more, listed.left_out, "{words:?}");
        let entries: Vec<(&str, &str, &str, bool)> = found
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.label.as_str(), e.category, e.why.is_none()))
            .collect();
        let expected: Vec<(&str, &str, &str, bool)> = listed
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.texts[0].as_str(), e.group, true))
            .collect();
        assert_eq!(entries, expected, "{words:?}");
    }
    for words in [
        "life",
        "to maximum life",
        "~fire res",
        "area contains",
        "",
        "no such stat anywhere",
    ] {
        let found = find(&Find {
            finder: Finder::Stat,
            words: words.to_string(),
        })
        .unwrap();
        let listed = vocabulary(words, find::MOST).unwrap();
        assert_eq!(found.more, listed.left_out, "{words:?}");
        let entries: Vec<(&str, String, &str, bool)> = found
            .entries
            .iter()
            .map(|e| (e.id.as_str(), e.label.clone(), e.category, e.why.is_none()))
            .collect();
        let expected: Vec<(&str, String, &str, bool)> = listed
            .entries
            .iter()
            .map(|e| {
                (
                    e.id.as_str(),
                    e.texts.join(" / "),
                    e.group,
                    e.alone.runs() || e.bounded.runs(),
                )
            })
            .collect();
        assert_eq!(entries, expected, "{words:?}");
        assert!(found.entries.len() <= find::MOST);
    }
    let life = find(&Find {
        finder: Finder::Stat,
        words: "to maximum life".to_string(),
    })
    .unwrap();
    assert!(life.entries.iter().any(|e| e.id == LIFE && e.why.is_none()));
    assert!(life.more > 0, "more match than are listed");
    // an ask reads from the JSON a page sends, and no other finder is
    let ask: Find = serde_json::from_str(r#"{"finder":"stat","words":"life"}"#).unwrap();
    assert_eq!((ask.finder, ask.words.as_str()), (Finder::Stat, "life"));
    let ask: Find = serde_json::from_str(r#"{"finder":"value","words":"life"}"#).unwrap();
    assert_eq!(ask.finder, Finder::Value);
    assert!(serde_json::from_str::<Find>(r#"{"finder":"column","words":""}"#).is_err());
    assert!(serde_json::from_str::<Find>(r#"{"finder":"stat","group":"1"}"#).is_err());
}
