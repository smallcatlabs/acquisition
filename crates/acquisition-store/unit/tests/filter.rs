use super::*;
use crate::{CharacterRow, CharacterSnapshot, TabRow, TabSnapshot};
use serde_json::{Value, json};

/// One league's tabs as `(id, parent, name, type)`: a tab, a folder
/// holding a tab and a map tab, a map tab with named pages and one
/// unnamed, a unique tab with a page, a page whose parent has no row,
/// and a tab the listing names last.
const TABS: [(&str, &str, &str, &str); 12] = [
    ("t1", "", "Currency", "CurrencyStash"),
    ("f1", "", "Trade", "Folder"),
    ("c1", "f1", "Dump 1", "PremiumStash"),
    ("m1", "f1", "Maps in folder", "MapStash"),
    ("p1", "m1", "Tier 1", "MapStash"),
    ("m2", "", "Maps", "MapStash"),
    ("p2", "m2", "Tier 16", "MapStash"),
    ("p3", "m2", "", "MapStash"),
    ("u1", "", "Uniques", "UniqueStash"),
    ("p4", "u1", "", "UniqueStash"),
    ("o1", "gone", "Lost", "MapStash"),
    ("q1", "", "Quad dump", "QuadStash"),
];

fn tab_rows() -> Vec<TabRow> {
    let row = |(id, parent, name, kind): &(&str, &str, &str, &str)| TabRow {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.to_string(),
        parent: (!parent.is_empty()).then(|| parent.to_string()),
        name: name.to_string(),
        r#type: kind.to_string(),
        idx: None,
        listed_at: None,
        listed_at_age: None,
        fetched_at: None,
        fetched_at_age: None,
        removed_at: None,
        removed_at_age: None,
        item_count: 0,
        fetched_items: None,
        listed_items: None,
        listed_map: None,
    };
    TABS.iter().map(row).collect()
}

fn tab_snapshots() -> Vec<TabSnapshot> {
    let row = |(id, parent, name, kind): &(&str, &str, &str, &str)| TabSnapshot {
        id: id.to_string(),
        parent: (!parent.is_empty()).then(|| parent.to_string()),
        name: name.to_string(),
        r#type: kind.to_string(),
        idx: None,
        listed_at: None,
        listed_response: None,
        fetched_at: None,
        metadata: Value::Null,
        item_count: 0,
    };
    TABS.iter().map(row).collect()
}

/// `tabs; pages` as ids, each in the rows' order.
fn chosen<T: ListedTab>(filter: &TabFilter, rows: &[T]) -> String {
    let chosen = filter.choose(rows);
    let ids = |rows: &[&T]| rows.iter().map(|t| t.id()).collect::<Vec<_>>().join(" ");
    format!("{}; {}", ids(&chosen.tabs), ids(&chosen.pages))
}

/// C241 (a list under a filter is its refresh): the one choice of tabs,
/// as a table of filters over one league's rows, each row naming the
/// tabs it chooses and, apart, their pages. The store's rows and a
/// snapshot's are given as views and answer alike, so a list and a plan
/// cannot choose apart.
#[test]
fn c241_a_filter_chooses_tabs_by_what_a_listing_carries_and_their_pages_apart() {
    let (rows, snapshots) = (tab_rows(), tab_snapshots());
    for (filter, tabs_then_pages) in [
        // no word: every tab, and no folder; every page on record apart,
        // and never the page whose parent has no row
        (json!({}), "t1 c1 m1 m2 u1 q1; p1 p2 p3 p4"),
        // a type whole, in any case; a page takes its tab's verdict
        (json!({ "type": "mapstash" }), "m1 m2; p1 p2 p3"),
        (json!({ "type": "Map" }), "; "),
        // several values of one word are alternatives
        (json!({ "type": ["CurrencyStash", "QuadStash"] }), "t1 q1; "),
        // a name where the text is contained, in any case
        (json!({ "name": "DUMP" }), "c1 q1; "),
        // different words all hold
        (json!({ "name": "dump", "type": "QuadStash" }), "q1; "),
        // a folder's children by its name, and a tab in no folder fails
        (json!({ "folder": "trade" }), "c1 m1; p1"),
        // a page's tab is judged whole, its folder included
        (json!({ "folder": "trade", "type": "MapStash" }), "m1; p1"),
        // every tab but map and unique tabs
        (
            json!({ "not_type": ["MapStash", "UniqueStash"] }),
            "t1 c1 q1; ",
        ),
        // a `not_` word excludes last, and a tab in no folder passes it
        (json!({ "name": "dump", "not_folder": "trade" }), "q1; "),
        (json!({ "not_name": "maps" }), "t1 c1 u1 q1; p4"),
        // a page is never judged by its own name, nor a folder by its
        // own, nor a page whose parent has no row by anything
        (json!({ "name": "Tier" }), "; "),
        (json!({ "name": "Trade" }), "; "),
        (json!({ "type": "Folder" }), "; "),
        (json!({ "name": "Lost" }), "; "),
    ] {
        let read: TabFilter = serde_json::from_value(filter.clone()).unwrap();
        assert_eq!(chosen(&read, &rows), tabs_then_pages, "{filter}");
        assert_eq!(chosen(&read, &snapshots), tabs_then_pages, "{filter}");
        assert_eq!(read.is_empty(), filter == json!({}), "{filter}");
    }
    // a tab listed later is in the same words
    let mut later = tab_rows();
    later.push(TabRow {
        id: "t9".into(),
        name: "New".into(),
        r#type: "PremiumStash".into(),
        ..later[0].clone()
    });
    let but_maps: TabFilter =
        serde_json::from_value(json!({ "not_type": ["MapStash", "UniqueStash"] })).unwrap();
    assert_eq!(chosen(&but_maps, &later), "t1 c1 q1 t9; ");
}

/// What each row is among the rows of its league: a page by its
/// parent's type, a folder by its own, a row whose parent has no row,
/// and a tab with the folder it is in.
#[test]
fn a_row_stands_as_a_page_a_folder_an_orphan_or_a_tab() {
    let rows = tab_rows();
    let among = TabRows::of(&rows);
    let said: Vec<String> = rows
        .iter()
        .map(|row| match among.standing(row) {
            Standing::Page { parent } => format!("{} page of {}", row.id, parent.id),
            Standing::Folder => format!("{} folder", row.id),
            Standing::Orphan => format!("{} orphan", row.id),
            Standing::Tab { folder: Some(f) } => format!("{} tab in {}", row.id, f.id),
            Standing::Tab { folder: None } => format!("{} tab", row.id),
        })
        .collect();
    assert_eq!(
        said,
        [
            "t1 tab",
            "f1 folder",
            "c1 tab in f1",
            "m1 tab in f1",
            "p1 page of m1",
            "m2 tab",
            "p2 page of m2",
            "p3 page of m2",
            "u1 tab",
            "p4 page of u1",
            "o1 orphan",
            "q1 tab",
        ]
    );
    assert!(among.row("m2").is_some() && among.row("gone").is_none());
    assert!(holds_pages("MapStash") && holds_pages("UniqueStash") && !holds_pages("Folder"));
}

/// What waits for a fetch, over a map tab's pages and a tab outside one: a
/// page the listing counts empty while the store holds nothing at it waits
/// for none; one it counts items at, or gives no count, does, and so does
/// one it counts empty where the store holds an item. A tab's count is no
/// page's, a folder waits for nothing, nor does a page whose tab has no row,
/// which no request can name, and what was fetched is here. The store's
/// rows and a snapshot's answer alike.
#[test]
fn a_page_listed_empty_waits_for_no_fetch_and_every_other_never_fetched_does() {
    let (mut rows, mut snapshots) = (tab_rows(), tab_snapshots());
    for (id, listed, held, fetched) in [
        ("p1", Some(0), 0, None),
        ("p2", Some(3), 0, None),
        ("p3", None, 0, None),
        ("p4", Some(0), 1, None),
        ("t1", Some(0), 0, None),
        ("q1", None, 0, Some(5)),
    ] {
        let row = rows.iter_mut().find(|row| row.id == id).unwrap();
        (row.listed_items, row.item_count, row.fetched_at) = (listed, held, fetched);
        let row = snapshots.iter_mut().find(|row| row.id == id).unwrap();
        (row.item_count, row.fetched_at) = (held, fetched);
        row.metadata = match listed {
            Some(items) => json!({ "items": items }),
            None => json!({ "colour": "ff0000" }),
        };
    }
    fn read<T: ListedTab>(rows: &[T]) -> (Vec<&str>, Vec<&str>) {
        let among = TabRows::of(rows);
        let of = |holds: &dyn Fn(&T) -> bool| {
            let held = rows.iter().filter(|row| holds(row));
            held.map(ListedTab::id).collect()
        };
        (
            of(&|row| among.is_empty_page(row)),
            of(&|row| !among.still_to_come(row)),
        )
    }
    let said = (vec!["p1"], vec!["f1", "p1", "o1", "q1"]);
    assert_eq!(read(&rows), said);
    assert_eq!(read(&snapshots), said);
}

/// The characters as `(id, name, class, league)`: one of a class, one
/// with no class, one of another class, and one the listing gave no
/// league.
const CHARACTERS: [(&str, &str, &str, &str); 4] = [
    ("a", "Alice", "Witch", "Standard"),
    ("b", "Bob", "", "Standard"),
    ("c", "Carol", "Ranger", "Standard"),
    ("d", "Dave", "Witch", ""),
];

/// C241, the characters: chosen by class, whole, and by name, where the
/// text is contained, each in any case. A character with no class fails
/// `class` and passes `not_class`, and one the listing gave no league is
/// chosen by no filter, the one with no word included.
#[test]
fn c241_a_filter_chooses_characters_by_class_and_name() {
    let given = |text: &str| (!text.is_empty()).then(|| text.to_string());
    let rows: Vec<CharacterRow> = CHARACTERS
        .iter()
        .map(|(id, name, class, league)| CharacterRow {
            id: id.to_string(),
            name: name.to_string(),
            realm: "pc".into(),
            league: given(league),
            class: given(class),
            level: None,
            listed_at: None,
            listed_at_age: None,
            fetched_at: None,
            fetched_at_age: None,
            item_count: 0,
            fetched_items: None,
            gone: false,
        })
        .collect();
    let snapshots: Vec<CharacterSnapshot> = CHARACTERS
        .iter()
        .map(|(id, name, class, league)| CharacterSnapshot {
            id: id.to_string(),
            name: name.to_string(),
            league: given(league),
            class: given(class),
            listed_at: None,
            listed_response: None,
            fetched_at: None,
            listed: Value::Null,
            fetched: Value::Null,
        })
        .collect();
    for (filter, chosen) in [
        (json!({}), "a b c"),
        (json!({ "class": "witch" }), "a"),
        (json!({ "class": "Wit" }), ""),
        (json!({ "not_class": "Witch" }), "b c"),
        (
            json!({ "class": ["Witch", "Ranger"], "not_name": "CAR" }),
            "a",
        ),
        (json!({ "name": "o" }), "b c"),
        (json!({ "name": "dave" }), ""),
    ] {
        let read: CharacterFilter = serde_json::from_value(filter.clone()).unwrap();
        let ids = |ids: Vec<&str>| ids.join(" ");
        let of_rows = read.choose(&rows).iter().map(|c| c.id.as_str()).collect();
        let of_snapshots = read
            .choose(&snapshots)
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids(of_rows), chosen, "{filter}");
        assert_eq!(ids(of_snapshots), chosen, "{filter}");
        assert_eq!(read.is_empty(), filter == json!({}), "{filter}");
    }
}

/// Wherever a document says a word's values, one is a string and
/// several are a list; a list of one is read and written as the string;
/// a word this build does not know, and a value that is no text, are
/// refused.
#[test]
fn a_words_values_are_one_string_or_a_list_in_a_document() {
    let one: TabFilter = serde_json::from_value(json!({ "type": ["MapStash"] })).unwrap();
    assert_eq!(one.kind.values(), ["MapStash"]);
    assert_eq!(
        serde_json::to_value(&one).unwrap(),
        json!({ "type": "MapStash" })
    );
    let several = json!({ "name": ["a", "b"], "not_folder": "old" });
    let read: TabFilter = serde_json::from_value(several.clone()).unwrap();
    assert_eq!(serde_json::to_value(&read).unwrap(), several);
    assert_eq!(
        serde_json::to_value(TabFilter::default()).unwrap(),
        json!({})
    );
    assert_eq!(
        serde_json::to_value(CharacterFilter {
            class: Words::new(["Witch"]),
            ..CharacterFilter::default()
        })
        .unwrap(),
        json!({ "class": "Witch" })
    );
    for refused in [json!({ "class": "Witch" }), json!({ "type": 3 })] {
        assert!(
            serde_json::from_value::<TabFilter>(refused.clone()).is_err(),
            "{refused}"
        );
    }
    assert!(serde_json::from_value::<CharacterFilter>(json!({ "folder": "x" })).is_err());
}
