//! The fold, as a table: a form's texts in, the query they mean out.

use acquisition_window::form::{Folded, LINES, Texts, fold};

fn form(texts: &[(&str, &str)]) -> Folded {
    let mut held = Texts::default();
    for (input, text) in texts {
        assert!(held.set(input, text), "the form has no input {input}");
    }
    fold(&held)
}

/// A form's texts, and the query they mean, written as a person would
/// type it: the fold's text is what the search prints of that query.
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
    (&[("rarity", "unique")], "rarity=unique"),
    (&[("rarity", "nonunique")], "-rarity=unique"),
    (&[("rarity", "")], ""),
    (
        &[("quality.min", "5"), ("quality.max", "2,5")],
        "quality>=5 quality<=2.5",
    ),
    (&[("ilvl.max", "-3")], "ilvl<=-3"),
    (
        &[("colors.r", "2"), ("colors.b", "1")],
        "sockets.red>=2 sockets.blue>=1",
    ),
    (
        &[("linked.r", "3"), ("linked.g", "1")],
        "linked(red>=3 green>=1)",
    ),
    (&[("linked.b", "2")], "linked(blue>=2)"),
    (
        &[("corrupted", "on"), ("priced", "on")],
        "has:priced is:corrupted",
    ),
    (&[("query", "ilvl>=80")], "ilvl>=80"),
    (&[("query", "rarity=rare ilvl>=80")], "rarity=rare ilvl>=80"),
    // the lines in the table's order, then the query box as one child
    (
        &[
            ("query", "rarity=rare ilvl>=80"),
            ("quality.min", "5"),
            ("tab", "d"),
        ],
        r#"(tab:"d" or character:"d") quality>=5 (rarity=rare ilvl>=80)"#,
    ),
    (
        &[("query", "ilvl>=80 or ilvl<=2"), ("corrupted", "on")],
        "is:corrupted (ilvl>=80 or ilvl<=2)",
    ),
];

#[test]
#[ignore = "the fold is not built"]
fn the_fold_makes_of_each_form_the_query_its_rows_mean() {
    for (texts, query) in MEANS {
        let folded = form(texts);
        assert_eq!(folded.faults, [], "{texts:?}");
        let meant = folded.meant.unwrap_or_else(|e| panic!("{texts:?}: {e:?}"));
        let printed = acquisition_search::print(&acquisition_search::parse(query).unwrap());
        assert_eq!(meant.text(), printed, "{texts:?}");
        assert_eq!(meant.filters(), !query.is_empty(), "{texts:?}");
    }
}

#[test]
#[ignore = "the fold is not built"]
fn a_number_that_is_none_filters_nothing_and_is_told_what_its_input_takes() {
    let folded = form(&[
        ("quality.min", "abc"),
        ("quality.max", "10"),
        ("colors.r", "1.5"),
    ]);
    let faults: Vec<&str> = folded.faults.iter().map(|f| f.input.as_str()).collect();
    assert_eq!(faults, ["colors.r", "quality.min"], "in the table's order");
    assert_eq!(folded.meant.unwrap().text(), "quality<=10");
    // alone, it is no filter at all
    let alone = form(&[("quality.min", "1,000")]);
    assert_eq!(alone.faults.len(), 1);
    assert!(!alone.filters());
}

#[test]
#[ignore = "the fold is not built"]
fn a_query_the_search_refuses_is_a_refusal_of_the_query_box_in_the_searchs_words() {
    for text in [
        "ilvl>=",
        "il",
        "rarity=unique ilvl>",
        "nosuchfield=1",
        "\"unclosed",
    ] {
        let folded = form(&[("query", text), ("quality.min", "5")]);
        let refusal = folded.meant.clone().expect_err(text);
        assert_eq!(refusal.input, "query", "{text}");
        let asked = acquisition_search::parse_query(text).expect_err(text);
        assert_eq!(refusal.error, asked, "{text}: the search's own error");
        assert!(folded.filters(), "{text}: a text is typed");
    }
}

#[test]
#[ignore = "the fold is not built"]
fn every_row_of_the_form_means_a_term_the_search_binds() {
    // each input alone, holding a text its line can read, makes a query
    // that binds and that filters
    for input in LINES.iter().flat_map(|line| line.inputs()) {
        let text = match &input.line.asks {
            acquisition_window::form::Asks::OneOf(choices) => choices
                .iter()
                .map(|c| c.value)
                .find(|v| !v.is_empty())
                .unwrap(),
            acquisition_window::form::Asks::Query => "ilvl>=1",
            _ => "2",
        };
        let folded = form(&[(&input.name, text)]);
        assert_eq!(folded.faults, [], "{}", input.name);
        let meant = folded
            .meant
            .unwrap_or_else(|e| panic!("{}: {e:?}", input.name));
        assert!(meant.filters(), "{}", input.name);
        acquisition_search::parse_query(meant.text())
            .unwrap_or_else(|e| panic!("{}: {} does not bind: {e}", input.name, meant.text()));
    }
    // and every choice of every list
    for line in LINES {
        if let acquisition_window::form::Asks::OneOf(choices) = &line.asks {
            for choice in *choices {
                let folded = form(&[(line.name, choice.value)]);
                assert_eq!(
                    folded.meant.unwrap().filters(),
                    !choice.term.is_empty(),
                    "{} {}",
                    line.name,
                    choice.value
                );
            }
        }
    }
}

#[test]
fn every_query_the_folds_table_expects_is_one_the_search_binds() {
    for (texts, query) in MEANS {
        acquisition_search::parse_query(query)
            .unwrap_or_else(|e| panic!("{texts:?}: {query}: {e}"));
    }
}
