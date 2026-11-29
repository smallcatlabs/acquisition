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
    let ordered = document
        .columns
        .iter()
        .find_map(|c| c.ordered.map(|o| (c.name, o)));
    let sort = ordered.map(|(name, _)| {
        acquisition_window::columns::named(name)
            .and_then(|c| c.orders())
            .unwrap()
            .to_string()
    });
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
#[ignore = "the window is not built"]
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
#[ignore = "the window is not built"]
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
#[ignore = "the window is not built"]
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

#[test]
#[ignore = "the window is not built"]
fn a_cell_is_the_text_of_what_its_column_shows_of_the_item() {
    let mut world = world();
    let document = all_open(&mut world, &acts("tab", "", &[]));
    let heads: Vec<&str> = document.columns.iter().map(|c| c.name).collect();
    assert_eq!(heads, ["name", "q", "stack", "corr", "lvl", "ilvl"]);
    let cells = |id: &str| -> Vec<String> {
        drawn(&document)
            .list
            .drawn
            .iter()
            .find_map(|row| match row {
                Row::Item { id: i, cells, .. } if i == id => Some(cells.clone()),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no row {id}"))
    };
    // a rare ring of level 84: its name and base, no quality, no stack
    assert_eq!(
        cells("r1"),
        ["Doom Loop Two-Stone Ring", "", "", "", "", "84"]
    );
    // a stack of five orbs: the type line alone, the stack a value the
    // search computes
    assert_eq!(cells("i-plain"), ["Chaos Orb", "", "5", "", "", ""]);
}
