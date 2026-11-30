//! The list over the seeded world: every row the list counts is drawn,
//! at its index, and the items under each place are the search's own
//! answer scoped to that place, parted by where each lies.

use acquisition_search::answer::{
    PlaceKind, QueryInput, Request, Rows, Scope, ScopePlace, Shape, View,
};
use acquisition_search::corpus::{Holder, Realm};
use acquisition_window::Document;
use acquisition_window::document::{Ordered, Row};

use crate::world::{World, drawn, seeded, standard, world};

const QUERIES: &[&str] = &[
    "",
    "rarity=rare",
    "ilvl>=84",
    "stack>=1",
    "name:ring or typeline:ring",
];
/// The heads clicked, in turn.
const ORDERS: &[&[&str]] = &[&[], &["ilvl"], &["ilvl", "ilvl"], &["name"], &["stack"]];

/// The document of a search with every place open: each closed head
/// toggled until none is closed.
fn all_open(world: &mut World, acts: &str) -> Document {
    let mut document = world.after(&standard(), acts);
    loop {
        let closed: Vec<String> = drawn(&document)
            .list
            .drawn
            .iter()
            .filter_map(|row| match row {
                Row::Head {
                    place,
                    open: Some(false),
                    ..
                } => Some(format!(r#"{{"toggle":{{"place":"{place}"}}}}"#)),
                _ => None,
            })
            .collect();
        if closed.is_empty() {
            return document;
        }
        document = world.after(&document.address, &format!("[{}]", closed.join(",")));
    }
}

/// The seeded world's place `id` as a scope names it.
fn place(id: &str) -> ScopePlace {
    let character = id == "ch1";
    ScopePlace {
        realm: None,
        kind: if character {
            PlaceKind::Character
        } else {
            PlaceKind::Stash
        },
        id: id.to_string(),
        league: (!character).then(|| seeded::STANDARD.to_string()),
    }
}

/// The ids the search answers for `query` scoped to `places`, in the
/// order the document's columns say, each with the id of the place it
/// lies in.
fn asked(world: &World, document: &Document, places: Vec<ScopePlace>) -> Vec<(String, String)> {
    let ordered = drawn(document)
        .list
        .columns
        .iter()
        .find_map(|c| c.ordered.map(|o| (c.name.clone(), o)));
    // a column's key is the sort it orders by
    let sort = ordered.as_ref().map(|(name, _)| name.clone());
    let request = Request {
        scope: Scope {
            realm: Some(Realm::One(seeded::PC.to_string())),
            places,
            ..Scope::default()
        },
        query: QueryInput {
            text: Some(drawn(document).query.clone()),
            ..QueryInput::default()
        },
        view: View::from(Shape::Rows(Rows {
            limit: Some(1000),
            sort,
            desc: matches!(ordered, Some((_, Ordered::Desc))),
            ..Rows::default()
        })),
        ..Request::default()
    };
    let corpus = Holder::new()
        .corpus(&request, &world.store, &world.intent)
        .unwrap();
    acquisition_search::answer(&corpus, &request)
        .unwrap()
        .rows
        .into_iter()
        .map(|row| (row.id, row.place.id))
        .collect()
}

fn acts(by: &str, query: &str, order: &[&str]) -> String {
    let mut acts = vec![
        format!(r#"{{"by":"{by}"}}"#),
        serde_json::json!({ "edit": { "input": "query", "text": query } }).to_string(),
    ];
    acts.extend(
        order
            .iter()
            .map(|c| format!(r#"{{"order":{{"column":"{c}"}}}}"#)),
    );
    format!("[{}]", acts.join(","))
}

#[test]
fn every_row_the_list_counts_is_drawn_at_its_index_and_any_run_of_rows_is_that_run() {
    let mut world = world();
    for by in ["tab", "item"] {
        for query in QUERIES {
            let whole = all_open(&mut world, &acts(by, query, &[]));
            let list = &drawn(&whole).list;
            assert_eq!(list.drawn.len(), list.rows, "{by} {query}");
            for (at, row) in list.drawn.iter().enumerate() {
                let (Row::Head { row, .. } | Row::Item { row, .. }) = row;
                assert_eq!(*row, at, "{by} {query}");
            }
            for (from, count) in [
                (0, 1),
                (1, 3),
                (list.rows / 2, 4),
                (list.rows - 1, 9),
                (list.rows, 2),
            ] {
                let ask = serde_json::json!({ "address": whole.address,
                    "rows": { "at": { "row": from }, "count": count } });
                let run = world.ask(&ask.to_string());
                let run = &drawn(&run).list;
                let to = (from + count).min(list.rows);
                assert_eq!(
                    run.drawn,
                    list.drawn[from.min(to)..to],
                    "{by} {query} {from}+{count}"
                );
                assert_eq!((run.rows, &run.key), (list.rows, &list.key));
            }
        }
    }
}

#[test]
fn the_items_under_each_place_are_its_own_scoped_answer_parted_by_where_each_lies() {
    let mut world = world();
    for query in QUERIES {
        for order in ORDERS {
            let document = all_open(&mut world, &acts("tab", query, order));
            let rows = &drawn(&document).list.drawn;
            let mut items = 0;
            for (at, row) in rows.iter().enumerate() {
                let Row::Head {
                    place: id,
                    depth,
                    kind,
                    count,
                    ..
                } = row
                else {
                    continue;
                };
                // the item rows straight under the head, one level in
                let own: Vec<&str> = rows[at + 1..]
                    .iter()
                    .map_while(|row| match row {
                        Row::Item { id, depth: d, .. } if *d == depth + 1 => Some(id.as_str()),
                        _ => None,
                    })
                    .collect();
                items += own.len();
                if *kind == Some(acquisition_search::places::Kind::Folder) {
                    assert!(own.is_empty(), "{query} {order:?}: a folder holds no item");
                    continue;
                }
                let answered = asked(&world, &document, vec![place(id)]);
                let lying: Vec<&str> = answered
                    .iter()
                    .filter(|(_, at)| at == id)
                    .map(|(item, _)| item.as_str())
                    .collect();
                assert_eq!(own, lying, "{query} {order:?}: {id}");
                assert_eq!(
                    *count,
                    answered.len(),
                    "{query} {order:?}: {id} counts what it holds"
                );
            }
            assert_eq!(items, drawn(&document).items, "{query} {order:?}");
        }
    }
    // the tab's own item stands under the tab, before its page
    let document = all_open(&mut world, &acts("tab", "", &[]));
    assert!(
        crate::world::list(&document).contains("- m1 [2]\n  i-own\n  - s1 [1]\n    i-map\n"),
        "{}",
        crate::world::list(&document)
    );
}

#[test]
fn by_item_the_rows_are_the_leagues_answer_in_its_order_under_one_head() {
    let mut world = world();
    let tops = ["c1", "m1", "t1", "t2", "t3", "ch1"].map(place).to_vec();
    for query in QUERIES {
        for order in ORDERS {
            let document = all_open(&mut world, &acts("item", query, order));
            let rows = &drawn(&document).list.drawn;
            let answered: Vec<String> = asked(&world, &document, tops.clone())
                .into_iter()
                .map(|(item, _)| item)
                .collect();
            let Some(Row::Head {
                count,
                open: None,
                depth: 0,
                ..
            }) = rows.first()
            else {
                panic!("{query} {order:?}: one head that cannot be closed");
            };
            assert_eq!(*count, answered.len(), "{query} {order:?}");
            let items: Vec<&str> = rows[1..]
                .iter()
                .map(|row| match row {
                    Row::Item { id, depth: 1, .. } => id.as_str(),
                    other => panic!("{query} {order:?}: {other:?}"),
                })
                .collect();
            assert_eq!(items, answered, "{query} {order:?}");
        }
    }
}

/// The keys of the document's columns, in order.
fn keys(document: &Document) -> Vec<String> {
    drawn(document)
        .list
        .columns
        .iter()
        .map(|column| column.name.clone())
        .collect()
}

/// Every item row's cells, by id, after a check that each row has a
/// cell for every column: one list in every stretch.
fn cells(document: &Document) -> Vec<(String, Vec<String>)> {
    let columns = drawn(document).list.columns.len();
    drawn(document)
        .list
        .drawn
        .iter()
        .filter_map(|row| match row {
            Row::Item { id, cells, .. } => {
                assert_eq!(cells.len(), columns, "{id}: {cells:?}");
                Some((id.clone(), cells.clone()))
            }
            Row::Head { .. } => None,
        })
        .collect()
}

fn cell<'a>(cells: &'a [(String, Vec<String>)], id: &str, at: usize) -> &'a str {
    &cells
        .iter()
        .find(|(i, _)| i == id)
        .unwrap_or_else(|| panic!("no row {id}"))
        .1[at]
}

#[test]
fn the_columns_are_name_price_and_what_the_query_compares_one_list_in_every_stretch() {
    let mut world = world();
    let life = r##"sum("# to maximum Life")"##;
    for by in ["tab", "item"] {
        // two values, and only the orbs, which the query does not match,
        // carry a stack: no stack is drawn
        let document = all_open(
            &mut world,
            &acts(by, "pseudo.total_res>=0 or ilvl>=80", &[]),
        );
        assert_eq!(
            keys(&document),
            ["name", "price", "pseudo.total_res", "ilvl"],
            "{by}: in the query's order"
        );
        let rows = cells(&document);
        assert_eq!(cell(&rows, "r1", 3), "84", "{by}");
        assert!(rows.iter().all(|(id, _)| !id.starts_with("i-")), "{by}");

        // a match in another place carries a stack: `stack` stands in every
        // stretch, the rings' tab, which holds none, among them
        let document = all_open(
            &mut world,
            &acts(by, &format!("{life}>=0 or ilvl>=80"), &[]),
        );
        let life = acquisition_search::print_value(&acquisition_search::parse_value(life).unwrap());
        assert_eq!(
            keys(&document),
            ["name", "price", life.as_str(), "ilvl", "stack"],
            "{by}"
        );
        let rows = cells(&document);
        assert_eq!(cell(&rows, "r1", 4), "", "{by}: a ring has no stack");
        assert_eq!(cell(&rows, "i-plain", 4), "5", "{by}");
    }
}

#[test]
fn a_rows_cells_say_its_name_its_price_and_each_value_as_the_cli_row_does() {
    // an orb whose note is no text in a public tab: its price is open
    let mut world = crate::world::world_with(vec![seeded::Response {
        endpoint: acquisition_store::Endpoint::Stash {
            realm: seeded::PC.into(),
            league: seeded::STANDARD.into(),
            id: "c1".into(),
            sub: None,
        },
        body: serde_json::json!({ "stash": { "id": "c1", "name": "~price 3 chaos",
            "type": "PremiumStash", "items": [
                seeded::orb("i-noted", Some("~price 5 chaos")),
                seeded::orb(seeded::PRICED_ITEM, None),
                { "id": "i-open", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                  "x": 1, "y": 0, "stackSize": 2, "note": 7 }] } }),
        age: 0,
    }]);
    let document = all_open(
        &mut world,
        &acts(
            "item",
            r##"sum("# to maximum Life")>=0 or line("# to maximum Life").arg1>=0"##,
            &[],
        ),
    );
    let rows = cells(&document);
    // a price set, absent and open, in the words of a row that carries
    // its item (`words::price_words`)
    assert!(
        cell(&rows, seeded::PRICED_ITEM, 1).starts_with(&format!(
            "{} {} ·",
            seeded::PRICED_AMOUNT,
            seeded::PRICED_CURRENCY
        )),
        "{rows:?}"
    );
    assert!(cell(&rows, "r1", 1).starts_with("none ("), "{rows:?}");
    assert!(
        cell(&rows, "i-open", 1).starts_with("undecided: "),
        "{rows:?}"
    );
    // the name, a value's number, and a value with its status beside it
    assert_eq!(cell(&rows, "r1", 0), "Doom Loop Two-Stone Ring");
    assert_eq!(cell(&rows, "r1", 2), seeded::DOOM_LOOP_LIFE.to_string());
    assert_eq!(cell(&rows, seeded::HEX_BAND_ID, 2), "incomplete at 40");
    assert_eq!(cell(&rows, "i-open", 4), "2", "its stack");
}

#[test]
fn a_value_is_headed_by_the_form_line_that_compares_it_else_by_its_text() {
    let mut world = world();
    let filled = r#"[{"edit":{"input":"misc_filters.ilvl.min","text":"1"}},
                     {"edit":{"input":"query","text":"pseudo.total_res>=0"}}]"#;
    let document = world.after(&standard(), filled);
    let label = document
        .form
        .iter()
        .flat_map(|group| &group.lines)
        .find(|line| {
            line.inputs
                .iter()
                .any(|i| i.name == "misc_filters.ilvl.min")
        })
        .map(|line| line.label.clone())
        .unwrap();
    let heads: Vec<(String, String)> = drawn(&document)
        .list
        .columns
        .iter()
        .map(|c| (c.name.clone(), c.head.clone()))
        .collect();
    assert!(heads.contains(&("ilvl".to_string(), label)), "{heads:?}");
    assert!(
        heads.contains(&(
            "pseudo.total_res".to_string(),
            "pseudo.total_res".to_string()
        )),
        "{heads:?}"
    );
}

#[test]
fn an_order_by_a_value_keeps_its_column_through_the_address_and_a_cleared_filter() {
    let mut world = world();
    let ordered = |document: &Document| -> Vec<(String, Option<Ordered>)> {
        drawn(document)
            .list
            .columns
            .iter()
            .filter(|c| c.ordered.is_some())
            .map(|c| (c.name.clone(), c.ordered))
            .collect()
    };
    let by_ilvl = vec![("ilvl".to_string(), Some(Ordered::Desc))];
    let document = all_open(&mut world, &acts("tab", "ilvl>=80", &["ilvl"]));
    assert_eq!(ordered(&document), by_ilvl);
    // written and read back
    let again = world.after(&document.address, "[]");
    assert_eq!(again.address, document.address);
    assert_eq!(ordered(&again), by_ilvl);
    // its filter cleared: the order stands, and with it its column
    let cleared = all_open(&mut world, &acts("tab", "", &["ilvl"]));
    // the order's value joins the query's, and `stack` stands after it
    assert_eq!(keys(&cleared), ["name", "price", "ilvl", "stack"]);
    assert_eq!(ordered(&cleared), by_ilvl);
    cells(&cleared);
    let cleared = world.after(
        &document.address,
        r#"[{"edit":{"input":"query","text":""}}]"#,
    );
    assert_eq!(ordered(&cleared), by_ilvl);
    assert!(keys(&cleared).contains(&"ilvl".to_string()));
}

#[test]
fn with_the_list_full_an_order_by_a_value_outside_it_draws_its_column_in_every_stretch() {
    let mut world = world();
    let compared = [
        "ilvl",
        "reqlevel",
        "sockets",
        "links",
        "pseudo.total_res",
        r##"line("# to maximum Life").arg1"##,
        r##"sum("# to maximum Life")"##,
        r##"sum("#% to Fire Resistance")"##,
        r##"sum("#% to Cold Resistance")"##,
        r##"sum("#% to Lightning Resistance")"##,
        r##"sum("# to Strength")"##,
        r##"sum("# to Dexterity")"##,
        r##"sum("# to Intelligence")"##,
    ];
    let query = compared
        .iter()
        .map(|value| format!("{value}>=0"))
        .collect::<Vec<_>>()
        .join(" or ");
    let canonical = |value: &str| {
        acquisition_search::print_value(&acquisition_search::parse_value(value).unwrap())
    };
    for by in ["tab", "item"] {
        let plain = all_open(&mut world, &acts(by, &query, &[]));
        assert_eq!(
            keys(&plain).len(),
            2 + acquisition_search::answer::VALUES,
            "{by}"
        );
        let document = all_open(&mut world, &acts(by, &query, &["price.amount"]));
        let keys = keys(&document);
        assert_eq!(keys.len(), 2 + acquisition_search::answer::VALUES, "{by}");
        assert_eq!(
            keys.last().map(String::as_str),
            Some("price.amount"),
            "{by}"
        );
        assert_eq!(keys[2], canonical(compared[0]), "{by}");
        let rows = cells(&document);
        assert_eq!(rows.len(), drawn(&document).items, "{by}");
    }
}

#[test]
fn a_league_that_holds_no_place_asks_no_list_and_heads_the_orders_value_alone() {
    let mut world = world();
    let settlers = r#"{"league":{"realm":"pc","name":"Settlers"},"searches":[{"name":"Search"}]}"#;
    // a scope that names no place is the realm whole, where the orbs of
    // another league carry stacks: none heads a column here
    let empty = world.after(settlers, "[]");
    assert_eq!(drawn(&empty).list.rows, 0, "no place, no row");
    assert_eq!(keys(&empty), ["name", "price"]);
    let ordered = world.after(
        settlers,
        r#"[{"edit":{"input":"query","text":"reqlevel>=1"}},{"order":{"column":"ilvl"}}]"#,
    );
    assert_eq!(keys(&ordered), ["name", "price", "ilvl"]);
    // the price orders nothing: a click on its head leaves the order
    let clicked = world.after(&ordered.address, r#"[{"order":{"column":"price"}}]"#);
    assert_eq!(clicked.address, ordered.address);
}
