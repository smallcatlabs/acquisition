//! What each act leaves: the state, and the document of it.

use acquisition_window::document::{Body, Control, Copies, Refused, Row};
use serde_json::json;

use crate::world::{NO_LEAGUE_HELD, drawn, list, seeded, standard, state, world, world_with};

#[test]
fn a_window_in_no_league_lists_the_leagues_and_draws_nothing_until_one_is_chosen() {
    let mut world = world();
    let opened = world.ask("{}");
    assert!(matches!(opened.body, Body::Choose), "{:?}", opened.body);
    // a store that lists a league says nothing of itself
    let said = serde_json::to_value(&opened).unwrap();
    assert!(said.get("notice").is_none(), "{said}");
    let leagues: Vec<(&str, &str, &str, bool)> = opened
        .leagues
        .iter()
        .map(|l| (l.realm.as_str(), l.name.as_str(), l.says.as_str(), l.shown))
        .collect();
    assert_eq!(
        leagues,
        [
            ("pc", "Hardcore", "Hardcore (Path of Exile 1)", false),
            ("pc", "Standard", "Standard (Path of Exile 1)", false),
            ("poe2", "Standard", "Standard (Path of Exile 2)", false),
            ("pc", "Settlers", "Settlers (Path of Exile 1)", false)
        ]
    );
    // the form is drawn all the same: the top row, which has no heading,
    // open, and every headed group closed and drawing no line
    let top: Vec<&str> = opened.form[0]
        .lines
        .iter()
        .map(|line| line.label.as_str())
        .collect();
    assert_eq!(
        (opened.form[0].title.as_deref(), opened.form[0].open, top),
        (None, true, vec!["Tab", "Name", "Query"])
    );
    assert!(opened.form.len() > 1);
    for group in &opened.form[1..] {
        assert!(
            group.title.is_some() && !group.open && group.lines.is_empty(),
            "{group:?}"
        );
    }

    let chosen = world.after(
        &opened.address,
        r#"[{"league":{"realm":"pc","name":"Standard"}}]"#,
    );
    assert_eq!(chosen.address, standard());
    assert_eq!(drawn(&chosen).items, 11);
    assert!(
        chosen
            .leagues
            .iter()
            .any(|l| l.shown && l.name == "Standard" && l.realm == "pc")
    );
    // a folder stands open, every other place closed
    assert_eq!(
        list(&chosen),
        "- f1 [2]\n  + c1 [2]\n+ m1 [2]\n+ t1 [2]\n+ t2 [4]\n+ t3 [0]\n+ ch1 [1]\n"
    );
}

/// A league the account's league list names and the store holds nothing
/// of is offered after those it holds something of, the newest first, so
/// a second league is reached with no terminal; and chosen, the window
/// stands in it and says it was never looked up. A league, a place and the
/// window say when the oldest of what they hold was fetched, a page apart
/// from the rest of its league.
#[test]
fn a_league_only_named_is_offered_too_and_what_is_held_says_when_it_was_fetched() {
    use crate::world::NOW;
    use acquisition_store::Endpoint;
    let response = |endpoint, body, age| seeded::Response {
        endpoint,
        body,
        age,
    };
    let page = |sub: Option<&str>, body| {
        let endpoint = Endpoint::Stash {
            realm: seeded::PC.into(),
            league: seeded::STANDARD.into(),
            id: "m1".into(),
            sub: sub.map(String::from),
        };
        response(endpoint, json!({ "stash": body }), -60)
    };
    let mut world = world_with(vec![
        response(
            Endpoint::Leagues,
            json!({ "leagues": [
                { "id": "Standard", "realm": "pc", "startAt": "2013-01-23T21:00:00Z" },
                { "id": "Older", "realm": "pc", "startAt": "2025-01-01T00:00:00Z" },
                { "id": "Newer", "realm": "pc", "startAt": "2026-01-01T00:00:00Z" },
            ] }),
            0,
        ),
        // the map tab's page, a minute after everything else
        page(
            Some("s1"),
            json!({ "id": "s1", "parent": "m1", "name": "1", "type": "MapStash", "items": [] }),
        ),
    ]);
    let written = NOW - 3600;
    let opened = world.after(&standard(), "[]");
    let said = serde_json::to_value(&opened).unwrap();
    let offered: Vec<_> = said["leagues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| json!([one["name"], one["holds"], one["oldest"]["at"]]))
        .collect();
    assert_eq!(offered[0], json!(["Hardcore", "1 tab", written]), "{said}");
    assert_eq!(
        offered[offered.len() - 2..],
        [
            json!(["Newer", "nothing downloaded yet", null]),
            json!(["Older", "nothing downloaded yet", null]),
        ]
    );
    assert_eq!(
        said["ages"],
        json!([
            // a character of the seeded world, fetched before the rest
            { "says": "oldest download", "at": written - 20 },
            { "says": "oldest page of a map or unique tab", "at": written + 60 },
        ])
    );
    let heads = &drawn(&opened).list.drawn;
    let maps = heads.iter().find_map(|row| match row {
        Row::Head { place, fetched, .. } if place == "m1" => Some(*fetched),
        _ => None,
    });
    assert_eq!(maps, Some(Some(written)), "its own fetch is the older");

    let chosen = world.after(
        &opened.address,
        r#"[{"league":{"realm":"pc","name":"Newer"}}]"#,
    );
    assert_eq!(
        chosen.updated.as_deref(),
        Some("The tabs are not looked up yet.")
    );
    assert!(chosen.ages.is_empty() && chosen.notice.is_none());
}

/// A store that lists no league of the account's items (#480): an
/// account that has logged in and done nothing else, and one whose only
/// fetch was a character listing that found none. Whatever stands in the
/// list's place (the leagues to choose from, an empty list, a search
/// refused for a text its input cannot read), the document says the
/// sentence it is given, as given, once; an account with a league held
/// says none (above).
#[test]
fn a_store_that_lists_no_league_says_the_sentence_given_whatever_stands_in_the_lists_place() {
    use crate::world::{logged_in_alone, no_character_found};
    let worlds = [
        (logged_in_alone(), "a login alone"),
        (no_character_found(), "a character listing that found none"),
    ];
    for (mut world, what) in worlds {
        let opened = world.ask("{}");
        assert!(opened.leagues.is_empty(), "{what}: {:?}", opened.leagues);
        let stood = world.after(&standard(), "[]");
        let refused = world.after(
            &standard(),
            r#"[{"edit":{"input":"misc_filters.ilvl.min","text":"seventy"}}]"#,
        );
        for (document, body) in [
            (&opened, "choose"),
            (&stood, "drawn"),
            (&refused, "refused"),
        ] {
            let said = serde_json::to_value(document).unwrap();
            let stands = match &said["body"] {
                serde_json::Value::String(word) => word.as_str(),
                serde_json::Value::Object(one) => one.keys().next().unwrap().as_str(),
                other => panic!("{other}"),
            };
            assert_eq!(stands, body, "{what}: {said}");
            assert_eq!(said["notice"], NO_LEAGUE_HELD, "{what}, {body}: {said}");
            assert_eq!(
                said.to_string().matches(NO_LEAGUE_HELD).count(),
                1,
                "{what}, {body}: said once: {said}"
            );
        }
    }
}

#[test]
fn an_edit_lands_as_typed_and_a_form_that_makes_no_query_draws_no_list() {
    let mut world = world();
    let typing = world.after(
        &standard(),
        r#"[{"edit":{"input":"query","text":"ilvl>="}}]"#,
    );
    // the state moved on, and the form says the text as typed
    assert_eq!(state(&typing).search().texts().get("query"), "ilvl>=");
    let Body::Refused(refused) = &typing.body else {
        panic!("{:?}", typing.body)
    };
    assert_eq!(refused.refusal.input, "query");
    let box_ = typing
        .form
        .iter()
        .flat_map(|group| &group.lines)
        .flat_map(|line| &line.inputs)
        .find(|input| input.name == "query")
        .unwrap();
    assert_eq!(
        (box_.control, box_.text.as_str()),
        (Control::Query, "ilvl>=")
    );

    // the next text that binds draws
    let typed = world.after(
        &typing.address,
        r#"[{"edit":{"input":"query","text":"ilvl>=84"}}]"#,
    );
    assert_eq!(drawn(&typed).query, "ilvl>=84");
    assert_eq!(drawn(&typed).items, 6);

    // a number box's text that is no number makes no query either: the
    // refusal names the box, and the form says the text as typed
    let red = world.after(
        &standard(),
        r#"[{"edit":{"input":"misc_filters.quality.min","text":"abc"}}]"#,
    );
    let Body::Refused(refused) = &red.body else {
        panic!("{:?}", red.body)
    };
    assert_eq!(refused.refusal.input, "misc_filters.quality.min");
    let line = red
        .form
        .iter()
        .flat_map(|group| &group.lines)
        .find(|line| line.label == "Quality")
        .expect("its group stands open");
    assert_eq!((line.inputs[0].text.as_str(), &line.told), ("abc", &None));

    // a number typed in a range filter of the site draws the rows the
    // query it means draws
    let ranged = world.after(
        &standard(),
        r#"[{"edit":{"input":"misc_filters.ilvl.min","text":"84"}}]"#,
    );
    assert_eq!(
        (drawn(&ranged).query.as_str(), drawn(&ranged).items),
        (drawn(&typed).query.as_str(), drawn(&typed).items)
    );
}

/// A text an input cannot read as its kind stops the search, whichever
/// input holds it: a number box's text that is no number the search
/// reads, half typed or too long, and a choice's that is none of its
/// choices, each a refusal naming that input, with no list and no query,
/// its line told nothing it is not told blank. Over the list the refused
/// search says it is not run until that input can be read, by its line's
/// label and its part (a group's own bound by the group's kind), with the
/// refusal's words and no key of the site's query; the query box's the
/// same. A text that reads, and an empty box, draw, and no line is told
/// of a number. Of two slips the first in the form's order is named, the
/// stat lines after the site's; a slip beside half a query names the
/// slip.
#[test]
fn a_text_an_input_cannot_read_as_its_kind_stops_the_search_naming_that_input() {
    const LIFE: &str = "explicit.stat_3299347043";
    let stat = |kind: &str| json!([{ "group": { "kind": kind } }, { "stat": { "id": LIFE, "group": "1" } }]);
    // each input, and the label and part the refused search names it by
    let inputs = [
        (
            "a filter's number box",
            json!([]),
            "misc_filters.ilvl.min",
            "Item Level min",
        ),
        ("an own range's box", json!([]), "cdps.max", "Chaos DPS max"),
        (
            "a stat's min",
            stat("and"),
            "2.min",
            "+# to maximum Life min",
        ),
        (
            "a stat's max",
            stat("and"),
            "2.max",
            "+# to maximum Life max",
        ),
        (
            "a stat's weight",
            stat("weight"),
            "2.weight",
            "+# to maximum Life weight",
        ),
        ("a count's bound", stat("count"), "1.min", "Count min"),
        (
            "a weighted sum's bound",
            stat("weight"),
            "1.max",
            "Weighted Sum max",
        ),
    ];
    // what a refused search says of its list, which names `label` and
    // no key of the site's query
    let says = |refused: &Refused, label: &str| {
        let says = &refused.says;
        assert_eq!(
            says,
            &format!(
                "This search is not run until {label} can be read: {}",
                refused.refusal.error.message
            )
        );
        for key in [
            "misc_filters",
            "ilvl",
            "filters.",
            "stats.",
            "`value`",
            "`min`",
            "`max`",
            "`weight`",
            &refused.refusal.input,
        ] {
            assert!(!says.contains(key), "{says}");
        }
    };
    let slips = ["seventy", "-", "1e", "1,234", "12345678901", "1.23456"];
    let reads = ["70", "7,5", " 70 ", ""];
    let mut world = world();
    let mut ask = |setup: &serde_json::Value, edits: &[(&str, &str)]| {
        let mut acts = setup.as_array().unwrap().clone();
        acts.extend(
            edits
                .iter()
                .map(|(input, text)| json!({ "edit": { "input": input, "text": text } })),
        );
        world.after(&standard(), &serde_json::Value::Array(acts).to_string())
    };
    // what the form tells of each line and stat group, by the inputs it
    // holds
    let told = |document: &acquisition_window::Document| {
        let mut told = Vec::new();
        for group in &document.form {
            for line in &group.lines {
                told.push((&line.inputs, &line.told));
            }
            for held in group.stats.iter().flat_map(|section| &section.groups) {
                told.push((&held.inputs, &held.told));
                for line in &held.lines {
                    told.push((&line.inputs, &line.told));
                }
            }
        }
        told.into_iter()
            .map(|(inputs, told)| {
                let names = inputs.iter().map(|input| input.name.clone()).collect();
                (names, told.clone())
            })
            .collect::<Vec<(Vec<String>, Option<acquisition_window::form::Told>)>>()
    };
    let its = |document: &acquisition_window::Document, input: &str| {
        told(document)
            .into_iter()
            .find(|(names, _)| names.iter().any(|name| name == input))
            .and_then(|(_, told)| told)
    };
    for (what, setup, input, label) in &inputs {
        let blank = its(&ask(setup, &[]), input);
        for text in slips {
            let document = ask(setup, &[(input, text)]);
            let Body::Refused(refused) = &document.body else {
                panic!("{what} {text:?}: {:?}", document.body)
            };
            assert_eq!(&refused.refusal.input, input, "{what} {text:?}");
            says(refused, label);
            assert_eq!(
                its(&document, input),
                blank,
                "{what} {text:?}: a slip tells its line nothing it is not told blank"
            );
        }
        for text in reads {
            let document = ask(setup, &[(input, text)]);
            assert!(
                matches!(document.body, Body::Drawn(_)),
                "{what} {text:?}: {:?}",
                document.body
            );
            for (names, told) in told(&document) {
                assert!(
                    told.iter()
                        .flat_map(|told| &told.words)
                        .all(|words| !words.contains("number")),
                    "{what} {text:?}: {names:?} {told:?}"
                );
            }
        }
    }
    let mut named =
        |setup: &serde_json::Value, edits: &[(&str, &str)]| match &ask(setup, edits).body {
            Body::Refused(refused) => refused.refusal.input.clone(),
            other => panic!("{edits:?}: {other:?}"),
        };
    // a choice, the site's and an own line's, holding none of its choices
    for input in ["misc_filters.corrupted.option", "priced"] {
        assert_eq!(named(&json!([]), &[(input, "maybe")]), input);
    }
    // two slips: the first in the form's order
    let and = stat("and");
    assert_eq!(
        named(
            &and,
            &[("2.min", "seventy"), ("misc_filters.ilvl.max", "-")]
        ),
        "misc_filters.ilvl.max"
    );
    assert_eq!(named(&and, &[("2.max", "1e"), ("2.min", "-")]), "2.min");
    assert_eq!(
        named(&stat("count"), &[("2.min", "1e"), ("1.max", "-")]),
        "1.max",
        "a group's own bound before its stats'"
    );
    // beside half a query, the slip
    assert_eq!(
        named(&and, &[("query", "ilvl>="), ("2.min", "seventy")]),
        "2.min"
    );
    // half a query alone: the query box, by its label
    let Body::Refused(refused) = &ask(&json!([]), &[("query", "ilvl>=")]).body else {
        panic!("half a query draws")
    };
    says(refused, "Query");
}

/// A group opened by hand, and one holding a text, are open in the
/// document of the address alone: what a reload asks.
#[test]
fn a_group_opened_by_hand_and_one_holding_a_text_are_open_after_a_reload() {
    let mut world = world();
    let open = |document: &acquisition_window::Document| -> Vec<String> {
        document
            .form
            .iter()
            .filter(|group| group.open && group.title.is_some())
            .map(|group| group.group.clone())
            .collect()
    };
    let clicked = world.after(&standard(), r#"[{"heading":{"group":"req_filters"}}]"#);
    assert_eq!(open(&clicked), ["req_filters"]);
    let reloaded = world.after(&clicked.address, "[]");
    assert_eq!(reloaded.address, clicked.address);
    assert_eq!(open(&reloaded), ["req_filters"]);
    assert!(
        reloaded
            .form
            .iter()
            .any(|group| group.open && group.lines.iter().any(|line| line.label == "Strength")),
        "an open group draws its lines"
    );

    // a text an address carries with no click
    let held = r#"{"league":{"realm":"pc","name":"Standard"},
        "searches":[{"form":{"socket_filters.sockets.min":"1"}}]}"#;
    let carried = world.after(held, "[]");
    assert_eq!(open(&carried), ["socket_filters"]);
    // its heading clicked closes nothing, and the click changes no state
    let again = world.after(
        &carried.address,
        r#"[{"heading":{"group":"socket_filters"}}]"#,
    );
    assert_eq!(again.address, carried.address);
    assert_eq!(open(&again), ["socket_filters"]);

    // a heading clicked twice is as it was
    let closed = world.after(&clicked.address, r#"[{"heading":{"group":"req_filters"}}]"#);
    assert_eq!(closed.address, standard());
    assert!(open(&closed).is_empty());
}

#[test]
fn a_toggle_flips_a_place_for_good_or_for_the_filter_in_hand() {
    let mut world = world();
    // with no filter: t1 opened, the folder closed
    let opened = world.after(
        &standard(),
        r#"[{"toggle":{"place":"t1"}},{"toggle":{"place":"f1"}}]"#,
    );
    assert_eq!(
        list(&opened),
        "+ f1 [2]\n+ m1 [2]\n- t1 [2]\n  r1\n  r2\n+ t2 [4]\n+ t3 [0]\n+ ch1 [1]\n"
    );
    // under a filter the places with a match stand open and the rest are
    // not listed; the folder closed for good is closed here too
    let rings = r#"[{"edit":{"input":"query","text":"rarity=rare"}}]"#;
    let filtered = world.after(&opened.address, rings);
    assert_eq!(
        list(&filtered),
        "- t1 [2]\n  r1\n  r2\n- t2 [3]\n  plain\n  r3\n  str\n"
    );
    // a tab closed under the filter is closed for that filter alone
    let closed = world.after(&filtered.address, r#"[{"toggle":{"place":"t2"}}]"#);
    assert_eq!(list(&closed), "- t1 [2]\n  r1\n  r2\n+ t2 [3]\n");
    let cleared = world.after(&closed.address, r#"[{"edit":{"input":"query","text":""}}]"#);
    assert_eq!(
        list(&cleared),
        list(&opened),
        "the list is as it was before the filter"
    );
    assert_eq!(cleared.address, opened.address);

    // a place the list does not hold changes nothing: one the league
    // does not list, and one the filter in hand does not match
    let none = world.after(&opened.address, r#"[{"toggle":{"place":"no-such-place"}}]"#);
    assert_eq!(none.address, opened.address);
    let unmatched = world.after(&filtered.address, r#"[{"toggle":{"place":"m1"}}]"#);
    assert_eq!(unmatched.address, filtered.address);

    // under a form that makes no query there is no list to change: the
    // toggle changes nothing, a folder's among them, and the edit stands
    let typing = r#"[{"edit":{"input":"query","text":"ilvl>="}}]"#;
    let refused = world.after(&opened.address, typing);
    let clicked = world.after(
        &opened.address,
        r#"[{"edit":{"input":"query","text":"ilvl>="}},{"toggle":{"place":"t2"}},{"toggle":{"place":"f1"}}]"#,
    );
    assert_eq!(clicked.address, refused.address);
    assert!(matches!(
        clicked.body,
        acquisition_window::document::Body::Refused(_)
    ));

    // each act that changes the stat lines is a change of the form, as
    // an edit is: the flip made under the filter in hand goes, and the
    // ones kept stay. Over a search that holds a group and a stat
    // (`explicit.stat_3299347043`, `+# to maximum Life`) and stands
    // under the filter, t2 closed for it:
    let lined = world.after(
        &opened.address,
        r#"[{"stat":{"id":"explicit.stat_3299347043"}},{"edit":{"input":"query","text":"rarity=rare"}},
            {"toggle":{"place":"t2"}}]"#,
    );
    let flips = |document: &acquisition_window::Document| {
        let state = state(document);
        let search = state.search();
        (
            search.is_open("t2", false, true),
            search.is_open("t1", false, false),
            search.is_open("f1", true, true),
        )
    };
    assert!(list(&lined).contains("+ t2 ["), "{}", list(&lined));
    assert_eq!(flips(&lined), (false, true, false));
    for (act, changes) in [
        (r#"{"group":{"kind":"count"}}"#, true),
        (
            r#"{"stat":{"id":"explicit.stat_3372524247","group":"1"}}"#,
            true,
        ),
        (r#"{"kind":{"group":"1","kind":"if"}}"#, true),
        (r#"{"remove":{"line":"2"}}"#, true),
        // and one that changes nothing lets nothing go
        (r#"{"kind":{"group":"1","kind":"and"}}"#, false),
        (r#"{"remove":{"line":"9"}}"#, false),
    ] {
        let after = world.after(&lined.address, &format!("[{act}]"));
        assert_eq!(flips(&after), (changes, true, false), "{act}");
        // with the filter cleared the list is as it was before it: the
        // tab opened and the folder closed for good are kept
        let cleared = world.after(
            &after.address,
            r#"[{"edit":{"input":"query","text":""}},{"remove":{"line":"1"}},{"remove":{"line":"3"}}]"#,
        );
        assert_eq!(list(&cleared), list(&opened), "{act}");
    }
}

#[test]
fn another_league_keeps_its_own_opens_and_this_ones_wait() {
    let mut world = world();
    let opened = world.after(&standard(), r#"[{"toggle":{"place":"t1"}}]"#);
    let hardcore = world.after(
        &opened.address,
        r#"[{"league":{"realm":"pc","name":"Hardcore"}}]"#,
    );
    assert_eq!(list(&hardcore), "+ h1 [1]\n");
    let back = world.after(
        &hardcore.address,
        r#"[{"league":{"realm":"pc","name":"Standard"}}]"#,
    );
    assert_eq!(list(&back), list(&opened));

    // the pick waits too: an item of another league is no pick of this
    // one's document, though one corpus holds both, and it is picked
    // again where the window stands in its league
    let to = |realm: &str, name: &str| {
        format!(r#"[{{"league":{{"realm":"{realm}","name":"{name}"}}}}]"#)
    };
    let picked = world.after(&standard(), r#"[{"pick":{"item":"r2"}}]"#);
    let away = world.after(&picked.address, &to("pc", "Hardcore"));
    assert_eq!(
        (drawn(&away).pick.as_deref(), &drawn(&away).card),
        (None, &None)
    );
    assert_eq!(state(&away).search().pick(), Some("r2"));
    let home = world.after(&away.address, &to("pc", "Standard"));
    assert_eq!(drawn(&home).pick.as_deref(), Some("r2"));
    assert_eq!(drawn(&home).card, drawn(&picked).card);
    let other_realm = world.after(&picked.address, &to("poe2", "Standard"));
    assert_eq!(drawn(&other_realm).pick, None);

    // a league the store does not list is a league with nothing in it
    let nowhere = world.after(
        &standard(),
        r#"[{"league":{"realm":"pc","name":"Nowhere"}}]"#,
    );
    assert_eq!((drawn(&nowhere).items, list(&nowhere).as_str()), (0, ""));
}

#[test]
fn a_pick_draws_its_card_and_a_page_that_opens_at_the_pick_is_shown_its_row() {
    let mut world = world();
    let picked = world.after(
        &standard(),
        r#"[{"toggle":{"place":"t1"}},{"pick":{"item":"r2"}}]"#,
    );
    let card = drawn(&picked).card.as_ref().expect("a card");
    assert_eq!(
        (card.id.as_str(), &card.name),
        (
            "r2",
            &vec!["Rune Coil".to_string(), "Two-Stone Ring".to_string()]
        )
    );
    assert!(card.lies.contains("Rings"), "{}", card.lies);
    // its frame, and its panel: the blocks of GGG's item template, the
    // implicit line's before the explicit lines'
    assert_eq!(card.frame.as_deref(), Some("Rare"));
    let blocks: Vec<Vec<(&str, &str)>> = card
        .blocks
        .iter()
        .map(|b| {
            b.lines
                .iter()
                .map(|l| (l.kind.as_str(), l.text.as_str()))
                .collect()
        })
        .collect();
    assert_eq!(
        blocks,
        [
            vec![("item_level", "Item Level: 84")],
            vec![("implicit", "+20 to maximum Life")],
            vec![
                ("explicit", "+75 to maximum Life"),
                ("explicit", "+40% to Fire Resistance")
            ],
        ]
    );
    assert_eq!(drawn(&picked).pick.as_deref(), Some("r2"));
    assert_eq!(drawn(&picked).list.reveal, None, "a click moves no scroll");

    // what its button copies: the game's text, of the body as stored
    let Some(Copies::Text(text)) = &card.copies else {
        panic!("no text: {:?}", card.copies);
    };
    assert!(
        text.starts_with(
            "Item Class: Rings\r\nRarity: Rare\r\nRune Coil\r\nTwo-Stone Ring\r\n--------\r\n"
        ),
        "{text}"
    );

    // its button asks its query in a search added for it, the item its
    // pick, whatever the form held, and the search left keeps that
    let more = card.more.as_ref().expect("a query");
    assert_eq!(more.label, "Find more like this");
    assert_eq!(more.left_out, None);
    let narrowed = world.after(
        &picked.address,
        r#"[{"edit": {"input": "query", "text": "ilvl>=1"}},
            {"edit": {"input": "name", "text": "r"}}]"#,
    );
    // another search stands after it, and the new one goes between them
    let narrowed = world.after(
        &narrowed.address,
        r#"["add_search", {"show_search": {"search": "1"}}]"#,
    );
    let act = json!([{ "more_like": { "item": "r2", "query": more.query } }]);
    let like = world.after(&narrowed.address, &act.to_string());
    assert_eq!(tabs(&like), ["1 Search 1", "3* Search 3", "2 Search 2"]);
    assert_eq!(drawn(&like).query, more.query, "no filter of the first");
    assert_eq!(drawn(&like).pick.as_deref(), Some("r2"));
    assert!(list(&like).contains("r2"), "{}", list(&like));
    let back = world.after(&like.address, r#"[{"close_search":{"search":"3"}}]"#);
    assert_eq!(tabs(&back), ["1* Search 1", "2 Search 2"]);
    assert_eq!(of_its_search(&back), of_its_search(&narrowed));

    // a reload: the address alone, the rows around the pick wanted
    let ask =
        serde_json::json!({ "address": picked.address, "rows": { "at": "pick", "count": 4 } });
    let reloaded = world.ask(&ask.to_string());
    assert_eq!(drawn(&reloaded).list.reveal, Some(5));
    assert_eq!(
        list(&reloaded),
        "- t1 [2]\n  r1\n  r2\n+ t2 [4]\n",
        "from two rows above it"
    );
    assert_eq!(drawn(&reloaded).card, drawn(&picked).card);

    // an item the corpus does not hold, and one whose place is closed
    let gone = world.after(&standard(), r#"[{"pick":{"item":"no-such-item"}}]"#);
    assert_eq!(
        (drawn(&gone).pick.as_deref(), &drawn(&gone).card),
        (None, &None)
    );
    assert_eq!(
        state(&gone).search().pick(),
        Some("no-such-item"),
        "the state holds what was picked"
    );
    let hidden = world.ask(
        &serde_json::json!({ "address": standard(),
        "acts": [{ "on": { "search": "1", "act": { "pick": { "item": "r2" } } } }],
        "rows": { "at": "pick", "count": 4 } })
        .to_string(),
    );
    assert_eq!(
        drawn(&hidden).list.reveal,
        None,
        "its row is not in the list"
    );
    assert!(drawn(&hidden).card.is_some());

    // an item's note is its card's last block, as written
    let noted = world.after(
        &standard(),
        &format!(
            r#"[{{"league":{{"realm":"pc","name":"Hardcore"}}}},{{"pick":{{"item":"{}"}}}}]"#,
            seeded::HOSTILE_ITEM
        ),
    );
    let card = drawn(&noted).card.as_ref().expect("a card");
    assert_eq!(
        card.blocks.last().map(|b| b
            .lines
            .iter()
            .map(|l| (l.kind.as_str(), l.text.as_str()))
            .collect::<Vec<_>>()),
        Some(vec![("note", seeded::HOSTILE_NOTE)])
    );
}

#[test]
fn a_key_moves_the_pick_to_the_item_its_row_lands_on_and_reveals_it() {
    let mut world = world();
    // t1 and t2 open: rows 0 f1, 1 c1, 2 m1, 3 t1, 4 r1, 5 r2, 6 t2,
    // 7 kaom, 8 plain, 9 r3, 10 str, 11 t3, 12 ch1
    let open = world.after(
        &standard(),
        r#"[{"toggle":{"place":"t1"}},{"toggle":{"place":"t2"}}]"#,
    );
    let mut moved = |from: &str, to: &str| {
        let document = world.after(from, &format!(r#"[{{"move":{to}}}]"#));
        let at = drawn(&document);
        (document.address.clone(), at.pick.clone(), at.list.reveal)
    };
    // with nothing picked a move starts above the first row
    let (first, pick, row) = moved(&open.address, r#"{"by":1}"#);
    assert_eq!((pick.as_deref(), row), (Some("r1"), Some(4)));
    let (second, pick, row) = moved(&first, r#"{"by":1}"#);
    assert_eq!((pick.as_deref(), row), (Some("r2"), Some(5)));
    // over a head to the next item
    let (third, pick, row) = moved(&second, r#"{"by":1}"#);
    assert_eq!((pick.as_deref(), row), (Some("kaom"), Some(7)));
    let (_, pick, row) = moved(&third, r#"{"by":-1}"#);
    assert_eq!((pick.as_deref(), row), (Some("r2"), Some(5)));
    // a page down lands on the nearest item at or past its row, and
    // stops at the last
    let (_, pick, row) = moved(&first, r#"{"by":3}"#);
    assert_eq!((pick.as_deref(), row), (Some("kaom"), Some(7)));
    let (last, pick, row) = moved(&first, r#"{"by":100}"#);
    assert_eq!((pick.as_deref(), row), (Some("str"), Some(10)));
    assert_eq!(moved(&last, r#"{"by":1}"#).1.as_deref(), Some("str"));
    // the first item is picked and the list's top shown, its heads with it
    let (_, pick, row) = moved(&last, r#""first""#);
    assert_eq!((pick.as_deref(), row), (Some("r1"), Some(0)));
    assert_eq!(moved(&first, r#""last""#).2, Some(10));
    assert_eq!(
        moved(&first, r#"{"by":-1}"#).1.as_deref(),
        Some("r1"),
        "it stops at the first"
    );
    // every place closed: no item's row, and nothing changes
    let (unmoved, pick, row) = moved(&standard(), r#"{"by":1}"#);
    assert_eq!((unmoved, pick, row), (standard(), None, None));
    let (unmoved, pick, row) = moved(&standard(), r#""first""#);
    assert_eq!((unmoved, pick, row), (standard(), None, Some(0)));
    // an act after the move that changes nothing leaves its reveal
    let still = world.after(
        &first,
        r#"[{"move":"last"},{"toggle":{"place":"no-such-place"}}]"#,
    );
    assert_eq!(drawn(&still).list.reveal, Some(10));

    // an order chosen shows the list's top and leaves the pick, the rows
    // drawn being those there though the page wanted others
    for by in ["price", "name"] {
        let ask = serde_json::json!({ "address": last,
            "acts": [{ "on": { "search": "1", "act": { "order": { "column": by } } } }],
            "rows": { "at": { "row": 9 }, "count": 4 } });
        let ordered = world.ask(&ask.to_string());
        let at = drawn(&ordered);
        assert_eq!((at.list.reveal, at.pick.as_deref()), (Some(0), Some("str")));
        assert!(
            matches!(at.list.drawn.first(), Some(Row::Head { row: 0, .. })),
            "{}",
            list(&ordered)
        );
    }
}

/// A card stands though the search leaves its item out, and the document
/// says so then, not where the item's place is only closed.
#[test]
fn a_card_whose_item_the_search_leaves_out_says_so() {
    let mut world = world();
    let picked = world.after(&standard(), r#"[{"pick":{"item":"r2"}}]"#);
    assert_eq!(drawn(&picked).unlisted, None, "its place is closed");
    for (query, unlisted) in [
        ("id=r2", None),
        (
            "id=r1",
            Some("This search leaves this item out of its list."),
        ),
        (
            "id=kaom",
            Some("This search leaves this item out of its list."),
        ),
    ] {
        let edit = serde_json::json!([{ "edit": { "input": "query", "text": query } }]);
        let asked = world.after(&picked.address, &edit.to_string());
        assert!(drawn(&asked).card.is_some(), "{query}");
        assert_eq!(drawn(&asked).unlisted.as_deref(), unlisted, "{query}");
    }
}

/// The tabs a document draws: each search's key and name, the shown one
/// marked `*`.
fn tabs(document: &acquisition_window::Document) -> Vec<String> {
    document
        .searches
        .iter()
        .map(|tab| {
            let mark = if tab.shown { "*" } else { "" };
            format!("{}{mark} {}", tab.key, tab.name)
        })
        .collect()
}

/// What a document draws of its search shown: the form, the layout and
/// the list with its pick and card, as a page reads them.
fn of_its_search(document: &acquisition_window::Document) -> serde_json::Value {
    let drawn = serde_json::to_value(document).unwrap();
    json!([drawn["form"], drawn["by"], drawn["body"]])
}

/// The four acts on searches, each naming a search by its key but the
/// first. A search added is a new one after the last, shown, empty and
/// named by its key; each search keeps its own form, order, open
/// places and pick through a switch; a name is kept as typed, a blank
/// one giving the default; a closed search hands the shown one to the
/// search before it, else the one after, and the only search closed
/// leaves a new one. A key is never made twice over a run of adds and
/// closes, and an act naming a key no search holds changes nothing.
#[test]
fn a_search_is_added_shown_named_and_closed_by_its_own_key() {
    let mut world = world();
    let empty = world.after(&standard(), "[]");
    assert_eq!(tabs(&empty), ["1* Search 1"]);
    assert_eq!(empty.search, "1");

    // the first search: a text, an order, a place flipped and a pick
    let first = world.after(
        &standard(),
        r#"[{"edit":{"input":"query","text":"rarity=rare"}},{"order":{"column":"ilvl"}},
            {"toggle":{"place":"t1"}},{"pick":{"item":"r2"}}]"#,
    );
    assert_eq!(drawn(&first).pick.as_deref(), Some("r2"));

    // added: after the last, shown, empty and named by its key
    let added = world.after(&first.address, r#"["add_search"]"#);
    assert_eq!(tabs(&added), ["1 Search 1", "2* Search 2"]);
    assert_eq!(added.search, "2");
    assert_eq!(
        of_its_search(&added),
        of_its_search(&world.after(&empty.address, "[]")),
        "a search added is as a window opens"
    );

    // the second search's own: another text, a layout and a pick
    let second = world.after(
        &added.address,
        r#"[{"edit":{"input":"query","text":"rarity=unique"}},{"by":"item"},{"pick":{"item":"kaom"}}]"#,
    );
    assert_eq!(drawn(&second).pick.as_deref(), Some("kaom"));
    assert_ne!(list(&second), list(&first));
    // each shown again draws its own, whatever the other holds
    let back = world.after(&second.address, r#"[{"show_search":{"search":"1"}}]"#);
    assert_eq!(tabs(&back), ["1* Search 1", "2 Search 2"]);
    assert_eq!(of_its_search(&back), of_its_search(&first));
    let forth = world.after(&back.address, r#"[{"show_search":{"search":"2"}}]"#);
    assert_eq!(of_its_search(&forth), of_its_search(&second));
    assert_eq!(forth.address, second.address);

    // named as typed, and named blank
    let named = world.after(
        &forth.address,
        r#"[{"name_search":{"search":"1","name":" Rings  "}}]"#,
    );
    assert_eq!(tabs(&named), ["1  Rings  ", "2* Search 2"]);
    let blank = world.after(
        &named.address,
        r#"[{"name_search":{"search":"1","name":" \t"}}]"#,
    );
    assert_eq!(tabs(&blank), ["1 Search 1", "2* Search 2"]);

    // closed where shown with one before: the one before is shown
    let three = world.after(
        &named.address,
        r#"["add_search",{"show_search":{"search":"2"}}]"#,
    );
    assert_eq!(tabs(&three), ["1  Rings  ", "2* Search 2", "3 Search 3"]);
    let after = world.after(&three.address, r#"[{"close_search":{"search":"2"}}]"#);
    assert_eq!(tabs(&after), ["1*  Rings  ", "3 Search 3"]);
    // closed where not shown: the one shown stays
    let other = world.after(&three.address, r#"[{"close_search":{"search":"1"}}]"#);
    assert_eq!(tabs(&other), ["2* Search 2", "3 Search 3"]);
    // closed where shown with only one after: the one after is shown
    let first_closed = world.after(&after.address, r#"[{"close_search":{"search":"1"}}]"#);
    assert_eq!(tabs(&first_closed), ["3* Search 3"]);
    let before = world.after(&after.address, r#"[{"close_search":{"search":"3"}}]"#);
    assert_eq!(tabs(&before), ["1*  Rings  "]);
    assert_eq!(of_its_search(&before), of_its_search(&first));
    // the only search closed leaves a new one, under a key never made
    let only = world.after(&before.address, r#"[{"close_search":{"search":"1"}}]"#);
    assert_eq!(tabs(&only), ["4* Search 4"]);
    assert_eq!(
        of_its_search(&only),
        of_its_search(&world.after(&empty.address, "[]")),
        "the search left is as a window opens"
    );
    assert_eq!(
        only.leagues, empty.leagues,
        "the window stands where it stood"
    );

    // an act naming a key no search holds changes nothing: a closed
    // search's, and texts that are no key's as it is written
    for gone in ["2", "1", "0", "04", " 4", "", "x"] {
        for act in [
            json!({ "show_search": { "search": gone } }),
            json!({ "name_search": { "search": gone, "name": "x" } }),
            json!({ "close_search": { "search": gone } }),
        ] {
            let acted = world.after(&only.address, &json!([act]).to_string());
            assert_eq!(acted.address, only.address, "{act}");
        }
    }

    // a run of adds and closes makes each key once
    let mut made = std::collections::BTreeSet::new();
    let mut address = standard();
    for round in 0..6 {
        let acts = match round % 3 {
            0 => json!(["add_search", "add_search"]),
            1 => json!([{ "close_search": { "search": state_shown(&address) } }]),
            _ => json!(
                state_keys(&address)
                    .iter()
                    .map(|key| json!({ "close_search": { "search": key } }))
                    .collect::<Vec<_>>()
            ),
        };
        let document = world.after(&address, &acts.to_string());
        for tab in &document.searches {
            made.insert(tab.key.clone());
        }
        address = document.address;
    }
    let keys: Vec<u32> = made.iter().map(|key| key.parse().unwrap()).collect();
    assert_eq!(
        keys.len() as u32,
        *keys.iter().max().unwrap(),
        "every key from 1 made once and none again: {keys:?}"
    );
}

/// The keys of the searches `address` holds, in order.
fn state_keys(address: &str) -> Vec<String> {
    acquisition_window::State::read(address)
        .searches()
        .iter()
        .map(|search| search.key().to_string())
        .collect()
}

/// The key of the search `address` shows.
fn state_shown(address: &str) -> String {
    acquisition_window::State::read(address).shown().to_string()
}

/// The address `document` writes, as JSON: what a test compares of a
/// search, field by field.
fn wire(document: &acquisition_window::Document) -> serde_json::Value {
    serde_json::from_str(&document.address).unwrap()
}

/// An act made on a search names it, and is done only where that search
/// is the one shown as its turn comes, so keys typed into the query box
/// as a search is added never land in the new search's box.
/// In one ask, a search added and then an act of every kind made on the
/// search shown before: the new search is as added and the old one as it
/// was, and the act after the one not done, a name, is done. So too for
/// an edit made on a search closed in the same ask before it. An ask
/// that writes such an act with no key is malformed (the state's own
/// test, `an_act_on_a_search_with_no_key_is_malformed`).
#[test]
fn an_act_made_on_a_search_not_shown_as_its_turn_comes_is_not_done_and_the_acts_after_it_are() {
    const LIFE: &str = "explicit.stat_3299347043";
    const FIRE: &str = "explicit.stat_3372524247";
    let mut world = world();
    // the first search holds a text, a stat group (1) with a stat (2)
    // and a column, so that every act below changes it where it is done
    let first = world.after(
        &standard(),
        &json!([{ "edit": { "input": "query", "text": "ilvl>=1" } },
                { "stat": { "id": LIFE } },
                { "add_column": { "id": "misc_filters.ilvl" } }])
        .to_string(),
    );
    let acts = [
        json!({ "edit": { "input": "query", "text": "ilvl>=1 is:duplicated" } }),
        json!({ "heading": { "group": "misc_filters" } }),
        json!({ "group": { "kind": "count" } }),
        json!({ "stat": { "id": FIRE } }),
        json!({ "kind": { "group": "1", "kind": "not" } }),
        json!({ "remove": { "line": "2" } }),
        json!({ "toggle": { "place": "t1" } }),
        json!({ "order": { "column": "ilvl" } }),
        json!({ "add_column": { "id": LIFE } }),
        json!({ "remove_column": { "id": "misc_filters.ilvl" } }),
        json!({ "by": "item" }),
        json!({ "pick": { "item": "r2" } }),
        json!({ "move": "last" }),
    ];
    let on =
        |search: &str, act: &serde_json::Value| json!({ "on": { "search": search, "act": act } });
    let ask = |world: &mut crate::world::World, address: &str, acts: serde_json::Value| {
        world.ask(
            &json!({ "address": address, "acts": acts, "rows": { "at": { "row": 0 }, "count": 50 } })
                .to_string(),
        )
    };
    for act in &acts {
        // done on the search shown, it changes that search
        let done = ask(&mut world, &first.address, json!([on("1", act)]));
        assert_ne!(
            wire(&done)["searches"][0],
            wire(&first)["searches"][0],
            "{act} done changes the search"
        );
        // made on the search shown before one is added, it is not done
        let added = ask(
            &mut world,
            &first.address,
            json!(["add_search", on("1", act),
                   { "name_search": { "search": "2", "name": "Named" } }]),
        );
        let searches = &wire(&added)["searches"];
        assert_eq!(
            searches[0],
            wire(&first)["searches"][0],
            "{act}: the old search"
        );
        assert_eq!(
            searches[1],
            json!({ "key": 2, "name": "Named" }),
            "{act}: the new search is as added, and named"
        );
        assert_eq!(added.search, "2", "{act}");
    }

    // a search closed, then an edit made on it: the edit lands nowhere
    let three = world.after(
        &standard(),
        r#"["add_search","add_search",{"show_search":{"search":"2"}}]"#,
    );
    let acted = ask(
        &mut world,
        &three.address,
        json!([{ "close_search": { "search": "2" } },
               on("2", &json!({ "edit": { "input": "name", "text": "bulk" } }))]),
    );
    let held: Vec<(String, String)> = state(&acted)
        .searches()
        .iter()
        .map(|search| {
            (
                search.key().to_string(),
                search.texts().get("name").to_string(),
            )
        })
        .collect();
    assert_eq!(
        held,
        [
            ("1".to_string(), String::new()),
            ("3".to_string(), String::new())
        ]
    );
    assert_eq!(acted.search, "1");
}

/// A PoE2 item's card has no button that copies it, and says nothing of
/// one: how the game writes such an item is not known.
#[test]
fn a_poe2_items_card_copies_nothing() {
    let mut world = crate::world::poe2();
    let picked = world.after(
        &standard(),
        r#"[{"league":{"realm":"poe2","name":"Standard"}},{"pick":{"item":"ring"}}]"#,
    );
    let card = drawn(&picked).card.as_ref().expect("a card");
    assert_eq!(card.copies, None);
    let said = serde_json::to_value(card).unwrap();
    assert!(said.get("copies").is_none(), "{said}");
}
