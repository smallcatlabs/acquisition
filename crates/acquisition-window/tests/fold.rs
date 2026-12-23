//! The form and its fold: the capture's filters in the document, a
//! form's texts in, the query they mean out.

use std::collections::BTreeMap;

use acquisition_search::corpus::Realm;
use acquisition_search::sockets::SOCKET_WORDS;
use acquisition_search::trade::catalogue::{self, FILTERS_JSON};
use acquisition_search::{Node, Number, Translation};
use acquisition_window::document::{Control, FormGroup};
use acquisition_window::form::{Asks, Folded, NO, OWN, Takes, Texts, Told, YES, fold};
use acquisition_window::stats::Stats;
use serde_json::{Value, json};

use crate::world::world;

fn form(texts: &[(&str, &str)]) -> Folded {
    let mut held = Texts::default();
    for (input, text) in texts {
        assert!(held.set(input, text), "the form has no input {input}");
    }
    // PoE1's leagues, on each platform, mean one thing, as a window does
    // before a league is chosen
    let folded = fold(&held, &Stats::default(), None);
    for realm in ["pc", "xbox", "sony"] {
        let realm = Realm::parse(realm).unwrap();
        assert_eq!(fold(&held, &Stats::default(), Some(&realm)), folded);
    }
    folded
}

/// What the search's trade translation makes of a site query object:
/// the call `acq search --trade` makes of the same JSON.
fn translated(query: &Value) -> Translation {
    let decoded = acquisition_search::decode_json(&json!({ "query": query })).unwrap();
    acquisition_search::translate(&decoded).unwrap()
}

/// A filter's value where the site's query object holds it.
fn site(group: &str, filter: &str, value: Value) -> Value {
    match group {
        "status_filters" => json!({ filter: value }),
        _ => json!({ "filters": { group: { "filters": { filter: value } } } }),
    }
}

/// The form holding `texts` means what the translation writes of
/// `query`, and tells of each line what its clause says: nothing of a
/// clause that runs and has no note.
fn means_the_site_query(texts: &[(&str, &str)], query: &Value) {
    let folded = form(texts);
    let translation = translated(query);
    let meant = folded
        .meant
        .unwrap_or_else(|refusal| panic!("{texts:?}: {refusal:?}"));
    assert_eq!(meant.text(), translation.text, "{texts:?}");
    let told: BTreeMap<String, Told> = translation
        .clauses
        .into_iter()
        .filter(|clause| !clause.status.runs() || !clause.notes.is_empty())
        .map(|clause| {
            let told = Told {
                runs: clause.status.runs(),
                words: clause.notes,
            };
            (clause.at, told)
        })
        .collect();
    assert_eq!(folded.told, told, "{texts:?}");
}

/// The whole form of a window, every group opened.
fn opened_form() -> Vec<FormGroup> {
    let capture: Value = serde_json::from_str(FILTERS_JSON).unwrap();
    let groups: Vec<&str> = capture["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["id"].as_str().unwrap())
        .collect();
    let address = json!({ "searches": [{ "groups": groups }] }).to_string();
    world().ask(&json!({ "address": address }).to_string()).form
}

/// The walk of the capture, with no list of its own: every group, filter
/// and choice named below is read from the capture, and whether a filter
/// runs and which keys its value takes from its catalogue row.
#[test]
fn the_form_is_the_captures_filters_and_each_means_what_the_translation_writes() {
    let capture: Value = serde_json::from_str(FILTERS_JSON).unwrap();
    let rows = catalogue::catalogue().unwrap();
    let form = opened_form();
    let mut headed = form.iter().filter(|group| group.title.is_some());
    let (mut filters, mut running, mut choices) = (0, 0, 0);
    for group in capture["result"].as_array().unwrap() {
        let id = group["id"].as_str().unwrap();
        let row_of = |filter: &Value| {
            let filter = filter["id"].as_str().unwrap();
            let key = match id {
                "status_filters" => format!("query.{filter}"),
                _ => format!("{id}.{filter}"),
            };
            rows.row(&key).unwrap_or_else(|| panic!("no row for {key}"))
        };
        let captured = group["filters"].as_array().unwrap();
        filters += captured.len();
        if !captured
            .iter()
            .any(|filter| row_of(filter).disposition.runs())
        {
            // a group none of whose filters runs is not drawn
            assert!(form.iter().all(|shown| shown.group != id), "{id}");
            continue;
        }
        let shown = headed.next().unwrap_or_else(|| panic!("no group for {id}"));
        assert_eq!(
            (shown.group.as_str(), shown.title.as_deref(), shown.open),
            (id, group["title"].as_str(), true)
        );
        let mut lines = shown.lines.iter();
        for filter in captured {
            let filter_id = filter["id"].as_str().unwrap();
            let line = lines
                .next()
                .unwrap_or_else(|| panic!("no line for {id}.{filter_id}"));
            assert_eq!(
                line.label,
                filter["text"].as_str().unwrap_or(filter_id),
                "{id}.{filter_id}"
            );
            let row = row_of(filter);
            let at = match id {
                "status_filters" => filter_id.to_string(),
                _ => format!("{id}.{filter_id}"),
            };
            let socket_keys = || SOCKET_WORDS.iter().map(|word| word.key);
            let keys: Vec<&str> = match row.shape.as_deref() {
                Some("option" | "input") => vec!["option"],
                Some("minmax") => vec!["min", "max"],
                Some("sockets") => socket_keys().chain(["min", "max"]).collect(),
                Some("minmax_option") => vec!["option", "min", "max"],
                other => panic!("{at}: a shape the form does not know, {other:?}"),
            };
            let names: Vec<String> = keys.iter().map(|key| format!("{at}.{key}")).collect();
            let name = |key: &str| format!("{at}.{key}");
            if !row.disposition.runs() {
                // no input, its row's sentence, and no text held for it
                assert!(line.inputs.is_empty(), "{at}");
                assert_eq!(
                    line.told,
                    Some(Told {
                        runs: false,
                        words: row.says.iter().cloned().collect()
                    }),
                    "{at}"
                );
                for name in &names {
                    assert!(!Texts::default().set(name, "1"), "{name}");
                }
                continue;
            }
            running += 1;
            assert_eq!(
                line.inputs
                    .iter()
                    .map(|input| input.name.as_str())
                    .collect::<Vec<_>>(),
                names,
                "{at}"
            );
            assert_eq!(line.told, None, "{at}: it holds no text");
            for (input, key) in line.inputs.iter().zip(&keys) {
                assert_eq!(
                    input.part,
                    (keys.len() > 1).then_some(*key),
                    "{}",
                    input.name
                );
                assert_eq!(
                    input.control,
                    match (*key, filter["option"]["options"].is_array()) {
                        ("option", true) => Control::Choice,
                        ("option", false) => Control::Text,
                        _ => Control::Number,
                    },
                    "{}",
                    input.name
                );
            }
            // each choice the capture lists, as it lists it, and in turn
            if let Some(options) = filter["option"]["options"].as_array() {
                let listed: Vec<(String, String)> = options
                    .iter()
                    .map(|option| {
                        (
                            option["id"].as_str().unwrap_or_default().to_string(),
                            option["text"].as_str().unwrap().to_string(),
                        )
                    })
                    .collect();
                assert_eq!(line.inputs[0].choices, listed, "{at}");
                for (value, _) in listed.iter().filter(|(value, _)| !value.is_empty()) {
                    choices += 1;
                    means_the_site_query(
                        &[(&name("option"), value)],
                        &site(id, filter_id, json!({ "option": value })),
                    );
                }
            }
            // a sample in each number, alone and all together
            let numbers: Vec<&str> = keys.iter().copied().filter(|k| *k != "option").collect();
            for key in &numbers {
                means_the_site_query(
                    &[(&name(key), "2")],
                    &site(id, filter_id, json!({ *key: 2 })),
                );
            }
            if numbers.len() > 1 {
                let texts: Vec<(String, &str)> =
                    numbers.iter().map(|key| (name(key), "2,5")).collect();
                let texts: Vec<(&str, &str)> = texts
                    .iter()
                    .map(|(name, text)| (name.as_str(), *text))
                    .collect();
                let value: serde_json::Map<String, Value> = numbers
                    .iter()
                    .map(|key| (key.to_string(), json!(2.5)))
                    .collect();
                means_the_site_query(&texts, &site(id, filter_id, Value::Object(value)));
            }
        }
        // then the window's own lines under that heading, in their order
        let own: Vec<&str> = OWN
            .iter()
            .filter(|row| row.heading.is_some() && row.heading == group["title"].as_str())
            .map(|row| row.label)
            .collect();
        assert_eq!(
            lines.map(|line| line.label.as_str()).collect::<Vec<_>>(),
            own
        );
    }
    // after the site's groups stands the stat section, closed, and no
    // other: a group the capture has not
    let after: Vec<(&str, bool)> = headed
        .map(|group| (group.group.as_str(), group.open))
        .collect();
    assert_eq!(after, [(acquisition_window::stats::SECTION, false)]);
    // the walk met filters that run, ones that do not, and choices
    assert!(filters > running && running > 0 && choices > 0);
}

#[test]
fn sockets_by_colour_a_link_group_and_two_filters_mean_what_the_translation_writes() {
    means_the_site_query(
        &[
            ("socket_filters.sockets.r", "2"),
            ("socket_filters.sockets.b", "1"),
            ("socket_filters.sockets.min", "3"),
        ],
        &site(
            "socket_filters",
            "sockets",
            json!({ "r": 2, "b": 1, "min": 3 }),
        ),
    );
    means_the_site_query(
        &[
            ("socket_filters.links.r", "3"),
            ("socket_filters.links.g", " 1 "),
            ("socket_filters.links.min", "5"),
            ("socket_filters.links.max", "6"),
        ],
        &site(
            "socket_filters",
            "links",
            json!({ "r": 3, "g": 1, "min": 5, "max": 6 }),
        ),
    );
    // two filters of two groups, and two of one
    means_the_site_query(
        &[
            ("misc_filters.quality.min", "5"),
            ("type_filters.rarity.option", "unique"),
            ("misc_filters.corrupted.option", "false"),
        ],
        &json!({ "filters": {
            "type_filters": { "filters": { "rarity": { "option": "unique" } } },
            "misc_filters": { "filters": {
                "quality": { "min": 5 }, "corrupted": { "option": "false" } } } } }),
    );
    // the site's own reading of a pair is the translation's: a maximum
    // of 0, and a minimum above its maximum
    means_the_site_query(
        &[("socket_filters.sockets.max", "0")],
        &site("socket_filters", "sockets", json!({ "max": 0 })),
    );
    means_the_site_query(
        &[
            ("misc_filters.ilvl.min", "9"),
            ("misc_filters.ilvl.max", "3"),
        ],
        &site("misc_filters", "ilvl", json!({ "min": 9, "max": 3 })),
    );
}

/// A text an input of a site filter cannot read as its kind is a slip,
/// whichever input holds it: the form makes no query, and the refusal
/// names the input, with what it holds and no key of the site's query in
/// its words, and a number box's the rule for a number, its text held to
/// it as typed. A number box reads a number the search reads and a choice
/// one of its choices, so the translation is handed no value of another
/// kind and tells no line it holds none, and a slip is written nowhere,
/// so the rest of the form is told as it is alone.
#[test]
fn a_text_a_site_filter_cannot_read_as_its_kind_is_a_refusal_naming_its_input() {
    for group in acquisition_window::form::groups() {
        for line in &group.lines {
            let Asks::Site { path, .. } = &line.asks else {
                continue;
            };
            for input in &line.inputs {
                let slips: &[&str] = match input.takes {
                    Takes::Number => &[
                        "abc",
                        "-",
                        "1,000",
                        "1e999",
                        "\"",
                        "\\ (",
                        "tr ue",
                        "84.000000000000001",
                        "12345678901",
                    ],
                    // a choice is read by its value, never its words
                    Takes::OneOf(_) => &["abc", "Yes", "\"", "tr ue"],
                    // a free text is read as itself (`Asks::Words`'s
                    // test); no filter of this capture takes one and runs
                    Takes::Text => continue,
                    Takes::Query => panic!("{}: a site filter is no query box", input.name),
                };
                for slip in slips {
                    let folded = form(&[(&input.name, slip)]);
                    let refusal = folded
                        .meant
                        .clone()
                        .expect_err(&format!("{} {slip:?}", input.name));
                    assert_eq!(refusal.input, input.name, "{slip:?}");
                    let words = &refusal.error.message;
                    assert!(
                        words.contains(&format!("`{}`", slip.trim())),
                        "{} {slip:?}: {words}",
                        input.name
                    );
                    // a number box's slip says the rule its text is held to
                    if matches!(input.takes, Takes::Number) {
                        assert!(
                            words.contains(acquisition_search::NUMBER_RULE),
                            "{} {slip:?}: {words}",
                            input.name
                        );
                    }
                    for key in path.iter().map(String::as_str).chain(input.key) {
                        assert!(
                            !words.contains(&format!("`{key}`")) && !words.contains(&line.name),
                            "{} {slip:?}: {words}",
                            input.name
                        );
                    }
                    assert!(folded.told.is_empty(), "{} {slip:?}", input.name);
                    assert!(folded.filters(), "{} {slip:?}: a text is typed", input.name);
                }
            }
        }
    }
    // a slip is written nowhere: beside it, another line's bound is read
    // and told as it is alone, and the refusal still stands
    let folded = form(&[
        ("misc_filters.quality.min", "abc"),
        ("misc_filters.ilvl.min", "9"),
        ("misc_filters.ilvl.max", "3"),
    ]);
    let alone = form(&[
        ("misc_filters.ilvl.min", "9"),
        ("misc_filters.ilvl.max", "3"),
    ]);
    assert!(!alone.told.is_empty(), "a pair that runs backwards is told");
    assert_eq!(folded.told, alone.told);
    assert_eq!(folded.meant.unwrap_err().input, "misc_filters.quality.min");
}

fn printed(query: &str) -> String {
    acquisition_search::print(acquisition_search::parse_query(query).unwrap().tree())
}

/// A form's own texts, and the query they mean, written as a person
/// would type it: the fold's text is what the search prints of that
/// query, which the search binds.
const MEANS: &[(&[(&str, &str)], &str)] = &[
    (&[], ""),
    (&[("tab", " dump ")], r#"tab:"dump" or character:"dump""#),
    (
        &[("name", "kaom's")],
        r#"name:"kaom's" or typeline:"kaom's""#,
    ),
    (
        &[("name", r#"a "b" \ c"#)],
        r#"name:"a \"b\" \\ c" or typeline:"a \"b\" \\ c""#,
    ),
    (&[("query", "ilvl>=80")], "ilvl>=80"),
    (&[("query", "rarity=rare ilvl>=80")], "rarity=rare ilvl>=80"),
    // the own lines in the form's order, then the query box as one child
    (
        &[
            ("query", "rarity=rare ilvl>=80"),
            ("priced", "true"),
            ("tab", "d"),
        ],
        r#"(tab:"d" or character:"d") has:priced (rarity=rare ilvl>=80)"#,
    ),
    (
        &[("query", "ilvl>=80 or ilvl<=2"), ("enchanted", "false")],
        "-line(source=enchant) (ilvl>=80 or ilvl<=2)",
    ),
    // a range's minimum, its maximum, and both, read as a number box reads
    (&[("cdps.min", "100")], "pseudo.cdps>=100"),
    (&[("cdps.max", " 2,5 ")], "pseudo.cdps<=2.5"),
    (
        &[("cdps.min", "100"), ("cdps.max", "200")],
        "pseudo.cdps=100..200",
    ),
    (
        &[("cdps.min", "100"), ("cdps.max", "100")],
        "pseudo.cdps=100..100",
    ),
];

#[test]
fn the_fold_makes_of_the_own_lines_the_query_their_rows_mean() {
    for (texts, query) in MEANS {
        let folded = form(texts);
        assert!(folded.told.is_empty(), "{texts:?}");
        let meant = folded.meant.unwrap_or_else(|e| panic!("{texts:?}: {e:?}"));
        assert_eq!(meant.text(), printed(query), "{texts:?}");
        assert_eq!(meant.filters(), !query.is_empty(), "{texts:?}");
    }
}

/// No row of the own lines can be refused: each, holding a text it can
/// read, makes a query the search binds and that filters.
#[test]
fn every_own_line_means_a_query_the_search_binds() {
    for row in OWN {
        let min = format!("{}.min", row.name);
        let (input, text) = match row.asks {
            Asks::Words(_) => (row.name, "2"),
            Asks::Flag(_) => (row.name, YES),
            Asks::Query => (row.name, "ilvl>=1"),
            Asks::Range(_) => (min.as_str(), "2"),
            Asks::Site { .. } => panic!("{}: an own line is no site filter", row.name),
        };
        let folded = form(&[(input, text)]);
        assert!(folded.told.is_empty(), "{}", row.name);
        let meant = folded
            .meant
            .unwrap_or_else(|refusal| panic!("{}: {refusal:?}", row.name));
        assert!(meant.filters(), "{}", row.name);
        acquisition_search::parse_query(meant.text())
            .unwrap_or_else(|e| panic!("{}: {} does not bind: {e}", row.name, meant.text()));
    }
}

/// An own range is drawn as a site range is, two number boxes named by
/// its line's name and `min` and `max`, and means its value between what
/// they hold as the site's ranged filters mean theirs: one bound, both,
/// nothing for none, and a pair that runs backwards `false()`, its line
/// told what the search says of such a pair on a line that is no filter
/// of the site. A text either box cannot read as a number is a slip
/// naming that box, the other read as it is alone. Chaos DPS is one, under Weapon Filters after the site's
/// lines.
#[test]
fn an_own_range_bounds_its_value_as_a_site_range_does() {
    let mut ranges = 0;
    for row in OWN {
        let Asks::Range(value) = row.asks else {
            continue;
        };
        ranges += 1;
        let (min, max) = (format!("{}.min", row.name), format!("{}.max", row.name));
        let means = |texts: &[(&str, &str)]| {
            let folded = form(texts);
            let meant = folded
                .meant
                .unwrap_or_else(|refusal| panic!("{texts:?}: {refusal:?}"));
            (meant.text().to_string(), folded.told)
        };
        let none = BTreeMap::new();
        assert_eq!(means(&[]), (String::new(), none.clone()), "{}", row.name);
        assert_eq!(
            means(&[(&min, "100")]),
            (printed(&format!("{value}>=100")), none.clone())
        );
        assert_eq!(
            means(&[(&max, "200")]),
            (printed(&format!("{value}<=200")), none.clone())
        );
        assert_eq!(
            means(&[(&min, "100"), (&max, "200")]),
            (printed(&format!("{value}=100..200")), none.clone())
        );
        // backwards: nothing, told exactly what the search says of the
        // pair (its words are the search's to pin)
        let (text, told) = means(&[(&min, "200"), (&max, "100")]);
        assert_eq!(text, "false()");
        let said = acquisition_search::trade::translate::between(
            value,
            Some(Number::Int(200)),
            Some(Number::Int(100)),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            told,
            BTreeMap::from([(
                row.name.to_string(),
                Told {
                    runs: true,
                    words: said.notes,
                }
            )])
        );
        // a slip in either box names it, the other read as it is alone
        for (slipped, other, alone) in [
            (&min, &max, format!("{value}<=200")),
            (&max, &min, format!("{value}>=200")),
        ] {
            for slip in [
                "abc",
                "-",
                "1,000",
                "1e999",
                "12345678901",
                "84.000000000000001",
            ] {
                let folded = form(&[(slipped, slip), (other, "200")]);
                assert_eq!(folded.meant.unwrap_err().input, *slipped, "{slip:?}");
                assert!(folded.told.is_empty(), "{slipped} {slip:?}");
            }
            assert_eq!(means(&[(other, "200")]).0, printed(&alone));
        }
    }
    assert!(ranges > 0);
    // Chaos DPS, as drawn: the last line of Weapon Filters, two numbers
    let form = opened_form();
    let weapons = form
        .iter()
        .find(|group| group.title.as_deref() == Some("Weapon Filters"))
        .unwrap();
    let last = weapons.lines.last().unwrap();
    let drawn: Vec<(&str, Option<&str>, Control)> = last
        .inputs
        .iter()
        .map(|input| (input.name.as_str(), input.part, input.control))
        .collect();
    assert_eq!(
        (last.label.as_str(), drawn),
        (
            "Chaos DPS",
            vec![
                ("cdps.min", Some("min"), Control::Number),
                ("cdps.max", Some("max"), Control::Number),
            ]
        )
    );
}

#[test]
fn an_own_flag_means_its_term_at_yes_the_not_of_it_at_no_and_nothing_at_any() {
    let mut flags = 0;
    for row in OWN {
        let Asks::Flag(term) = row.asks else {
            continue;
        };
        flags += 1;
        let means = |text: &str| {
            let folded = form(&[(row.name, text)]);
            (folded.meant.unwrap().text().to_string(), folded.told)
        };
        let nothing = Default::default();
        assert_eq!(means(YES), (printed(term), nothing), "{}", row.name);
        let not = acquisition_search::print(&Node::Not(Box::new(
            acquisition_search::parse(term).unwrap(),
        )));
        assert_eq!(means(NO).0, not, "{}", row.name);
        assert_eq!(not, printed(&format!("-({term})")), "{}", row.name);
        assert_eq!(
            means(""),
            (String::new(), Default::default()),
            "{}",
            row.name
        );
        // a text that is none of the three is a slip, which names it
        let slipped = form(&[(row.name, "maybe")]);
        assert_eq!(slipped.meant.unwrap_err().input, row.name);
        assert!(slipped.told.is_empty(), "{}", row.name);
    }
    assert!(flags > 0);
    // its choices are the site's own flags', by value and by label
    let form = opened_form();
    let input = |name: &str| {
        form.iter()
            .flat_map(|group| &group.lines)
            .flat_map(|line| &line.inputs)
            .find(|input| input.name == name)
            .unwrap_or_else(|| panic!("no input {name}"))
    };
    assert_eq!(
        input("priced").choices,
        input("misc_filters.corrupted.option").choices
    );
    assert_eq!(input("priced").control, Control::Choice);
}

/// The trees are joined and never spliced: the own lines' in the form's
/// order, then the site's as one child, then the query box's as one
/// child.
#[test]
fn the_own_lines_the_sites_and_the_query_box_are_joined_in_that_order() {
    let query = json!({ "filters": { "misc_filters": { "filters": {
        "ilvl": { "min": 5 }, "corrupted": { "option": "true" } } } } });
    let site = translated(&query);
    let folded = form(&[
        ("query", "rarity=rare ilvl>=80"),
        ("misc_filters.ilvl.min", "5"),
        ("misc_filters.corrupted.option", "true"),
        ("priced", "true"),
        ("tab", "d"),
    ]);
    let tree = |query: &str| {
        acquisition_search::parse_query(query)
            .unwrap()
            .tree()
            .clone()
    };
    let whole = Node::All(vec![
        tree(r#"tab:"d" or character:"d""#),
        tree("has:priced"),
        site.tree.clone(),
        tree("rarity=rare ilvl>=80"),
    ]);
    assert!(matches!(site.tree, Node::All(_)), "two clauses, one child");
    assert_eq!(
        folded.meant.unwrap().text(),
        acquisition_search::print(&whole)
    );
}

#[test]
fn a_query_the_search_refuses_is_a_refusal_of_the_query_box_in_the_searchs_words() {
    for text in [
        "ilvl>=",
        "il",
        "rarity=unique ilvl>",
        "nosuchfield=1",
        "\"unclosed",
    ] {
        let folded = form(&[("query", text), ("misc_filters.quality.min", "5")]);
        let refusal = folded.meant.clone().expect_err(text);
        assert_eq!(refusal.input, "query", "{text}");
        let asked = acquisition_search::parse_query(text).expect_err(text);
        assert_eq!(refusal.error, asked, "{text}: the search's own error");
        assert!(folded.filters(), "{text}: a text is typed");
    }
}
