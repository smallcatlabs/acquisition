//! What each act leaves: the state, and the document of it.

use acquisition_store::{Endpoint, Store};
use acquisition_window::document::{Body, Control, Row};
use serde_json::json;

use crate::world::{NOW, drawn, list, seeded, standard, state, world};

#[test]
fn a_window_in_no_league_lists_the_leagues_and_draws_nothing_until_one_is_chosen() {
    let mut world = world();
    let opened = world.ask("{}");
    assert!(matches!(opened.body, Body::Choose), "{:?}", opened.body);
    let leagues: Vec<(&str, &str, bool)> = opened
        .leagues
        .iter()
        .map(|l| (l.realm.as_str(), l.name.as_str(), l.shown))
        .collect();
    assert_eq!(
        leagues,
        [
            ("pc", "Hardcore", false),
            ("pc", "Standard", false),
            ("poe2", "Standard", false)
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

    // a page GGG gives no name, or the remove-only mark alone, is named
    // by its id, as every answer names it
    for given in ["", " (Remove-only)"] {
        Store::open(&world.facts)
            .unwrap()
            .record(
                &Endpoint::Stash {
                    realm: seeded::PC.into(),
                    league: seeded::STANDARD.into(),
                    id: "m1".into(),
                    sub: None,
                },
                &json!({ "realm": seeded::PC, "league": seeded::STANDARD }),
                200,
                &json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash",
                    "items": [seeded::orb(crate::world::OWN_ITEM, None)],
                    "children": [{ "id": "s1", "name": given, "type": "MapStash",
                        "metadata": { "items": 1 } }] } }),
                NOW - 60,
            )
            .unwrap();
        let open = world.after(&standard(), r#"[{"toggle":{"place":"m1"}}]"#);
        let named = drawn(&open).list.drawn.iter().find_map(|row| match row {
            Row::Head { place, name, .. } if place == "s1" => Some(name.clone()),
            _ => None,
        });
        assert_eq!(named.as_deref(), Some("s1"), "{given:?}: {}", list(&open));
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
    let Body::Refused(refusal) = &typing.body else {
        panic!("{:?}", typing.body)
    };
    assert_eq!(refusal.input, "query");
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

    // a number that is none is told of its line, in the translation's
    // words, and filters nothing
    let red = world.after(
        &standard(),
        r#"[{"edit":{"input":"misc_filters.quality.min","text":"abc"}}]"#,
    );
    let line = red
        .form
        .iter()
        .flat_map(|group| &group.lines)
        .find(|line| line.label == "Quality")
        .expect("its group stands open");
    let told = line.told.as_ref().expect("the line is told");
    assert!(!told.runs && !told.words.is_empty(), "{told:?}");
    assert_eq!(line.inputs[0].text, "abc");
    assert_eq!((drawn(&red).query.as_str(), drawn(&red).items), ("", 11));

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
    // its lines by source, in the order the search reads them, each
    // section of one kind
    let sections: Vec<(&str, Vec<&str>)> = card
        .sections
        .iter()
        .map(|s| {
            (
                s.kind.as_str(),
                s.lines.iter().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        sections,
        [
            ("item_level", vec!["Item Level: 84"]),
            (
                "explicit",
                vec!["+75 to maximum Life", "+40% to Fire Resistance"]
            ),
            ("implicit", vec!["+20 to maximum Life"]),
        ]
    );
    assert_eq!(drawn(&picked).pick.as_deref(), Some("r2"));
    assert_eq!(drawn(&picked).list.reveal, None, "a click moves no scroll");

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
        "acts": [{ "pick": { "item": "r2" } }], "rows": { "at": "pick", "count": 4 } })
        .to_string(),
    );
    assert_eq!(
        drawn(&hidden).list.reveal,
        None,
        "its row is not in the list"
    );
    assert!(drawn(&hidden).card.is_some());

    // an item's note is its card's last section, as written
    let noted = world.after(
        &standard(),
        &format!(
            r#"[{{"league":{{"realm":"pc","name":"Hardcore"}}}},{{"pick":{{"item":"{}"}}}}]"#,
            seeded::HOSTILE_ITEM
        ),
    );
    let card = drawn(&noted).card.as_ref().expect("a card");
    assert_eq!(
        card.sections
            .last()
            .map(|s| (s.kind.as_str(), s.lines.clone())),
        Some(("note", vec![seeded::HOSTILE_NOTE.to_string()]))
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
    assert_eq!(moved(&last, r#""first""#).2, Some(4));
    assert_eq!(moved(&first, r#""last""#).2, Some(10));
    assert_eq!(
        moved(&first, r#"{"by":-1}"#).1.as_deref(),
        Some("r1"),
        "it stops at the first"
    );
    // every place closed: no item's row, and nothing changes
    let (unmoved, pick, row) = moved(&standard(), r#"{"by":1}"#);
    assert_eq!((unmoved, pick, row), (standard(), None, None));
    // an act after the move that changes nothing leaves its reveal
    let still = world.after(
        &first,
        r#"[{"move":"last"},{"toggle":{"place":"no-such-place"}}]"#,
    );
    assert_eq!(drawn(&still).list.reveal, Some(10));
}
