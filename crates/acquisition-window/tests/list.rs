//! The list over the seeded world: every row the list counts is drawn,
//! at its index, and the items under each place are the search's own
//! answer scoped to that place, parted by where each lies.

use acquisition_search::answer::VALUES;
use acquisition_search::answer::{
    PlaceKind, QueryInput, Request, Rows, Scope, ScopePlace, Shape, View,
};
use acquisition_search::corpus::{Holder, Realm};
use acquisition_search::trade::vocabulary::{ValueEntry, value_entry, values};
use acquisition_window::Document;
use acquisition_window::columns::ROOM;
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

/// A head's own control: what it fetches and what its button says. A
/// page carries its tab's type and is fetched alone, where its tab brings
/// its pages; a never fetched tab has the control of a fetched one; a
/// folder and the one head of a list by item have none.
#[test]
fn each_head_carries_the_control_that_fetches_its_place() {
    use acquisition_window::Fetch;
    let mut world = world();
    let controls = |document: &Document| -> Vec<(String, Option<(Fetch, &'static str)>)> {
        drawn(document)
            .list
            .drawn
            .iter()
            .filter_map(|row| match row {
                Row::Head { place, control, .. } => {
                    Some((place.clone(), control.map(|c| (c.fetch, c.label))))
                }
                Row::Item { .. } => None,
            })
            .collect()
    };
    let one = Some((Fetch::Tab, "Refresh"));
    let want = [
        ("f1", None),
        ("c1", one),
        ("m1", Some((Fetch::Pages, "Refresh with pages…"))),
        ("s1", one),
        ("t1", one),
        ("t2", one),
        ("t3", one),
        ("ch1", Some((Fetch::Character, "Refresh"))),
    ]
    .map(|(place, control)| (place.to_string(), control));
    assert_eq!(controls(&all_open(&mut world, &acts("tab", "", &[]))), want);
    let by_item = all_open(&mut world, &acts("item", "", &[]));
    assert_eq!(controls(&by_item), [(String::new(), None)]);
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

/// A row's cells. Its price is the amount and its currency, or empty: who
/// set it, why it is not known and what the trade site shows are the
/// card's lines, whose words the search holds.
#[test]
fn a_rows_cells_say_its_name_its_price_alone_and_each_value_as_the_cli_row_does() {
    // the tab `Dump` made public, the rest of the listing as it was
    let tab = |id: &str, name: &str, index: u64| serde_json::json!({ "id": id, "name": name, "type": "PremiumStash", "index": index });
    let mut dump = tab("t2", "Dump", 4);
    dump["metadata"] = serde_json::json!({ "public": true });
    let listed = seeded::Response {
        endpoint: acquisition_store::Endpoint::Stashes {
            realm: seeded::PC.into(),
            league: seeded::STANDARD.into(),
        },
        body: serde_json::json!({ "stashes": [
            { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
              "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
            { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
            tab("t1", seeded::RINGS_TAB_NAME, 3),
            dump,
            tab(seeded::NEVER_FETCHED_TAB, seeded::NEVER_FETCHED_NAME, 5),
        ] }),
        age: 0,
    };
    // an orb whose note is no text in a public tab: its price is open
    let mut world = crate::world::world_with(vec![
        listed,
        seeded::Response {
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
                  "x": 1, "y": 0, "stackSize": 2, "note": 7 },
                // a stated price whose amount is past what the search reads
                { "id": "i-vast", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                  "x": 2, "y": 0, "stackSize": 1, "note": "~price 12345678901 chaos" }] } }),
            age: 0,
        },
    ]);
    let document = all_open(
        &mut world,
        &acts(
            "item",
            r##"sum("# to maximum Life")>=0 or line("# to maximum Life").arg1>=0"##,
            &[],
        ),
    );
    let rows = cells(&document);
    // a price set; none; and one not established
    let priced = format!("{} {}", seeded::PRICED_AMOUNT, seeded::PRICED_CURRENCY);
    assert_eq!(cell(&rows, seeded::PRICED_ITEM, 1), priced);
    assert_eq!(cell(&rows, "r1", 1), "", "{rows:?}");
    assert_eq!(cell(&rows, "i-open", 1), "", "{rows:?}");
    // the name, a value's number, and a value with its status beside it
    assert_eq!(cell(&rows, "r1", 0), "Doom Loop Two-Stone Ring");
    assert_eq!(cell(&rows, "r1", 2), seeded::DOOM_LOOP_LIFE.to_string());
    assert_eq!(cell(&rows, seeded::HEX_BAND_ID, 2), "incomplete at 40");
    assert_eq!(cell(&rows, "i-open", 4), "2", "its stack");
    // the price's head orders the list as the search orders by price:
    // the amount within one currency, smallest first, then turned round,
    // the open price and the unpriced after the priced either way
    let clicked = world.after(&document.address, r#"[{"order":{"column":"price"}}]"#);
    let by_price: Vec<String> = cells(&clicked).into_iter().map(|(id, _)| id).collect();
    assert_eq!(
        by_price[..2],
        [seeded::PRICED_ITEM, "i-noted"],
        "{by_price:?}"
    );
    let turned = world.after(&clicked.address, r#"[{"order":{"column":"price"}}]"#);
    let by_price: Vec<String> = cells(&turned).into_iter().map(|(id, _)| id).collect();
    assert_eq!(
        by_price[..2],
        ["i-noted", seeded::PRICED_ITEM],
        "{by_price:?}"
    );
    assert_eq!(by_price.len(), rows.len());
    // a stated price the order could not read is that price still, ordered
    // by price or not
    assert_eq!(cell(&rows, "i-vast", 1), "12345678901 chaos", "{rows:?}");
    let rows = cells(&clicked);
    assert_eq!(cell(&rows, "i-vast", 1), "12345678901 chaos", "{rows:?}");

    // no cell says what the trade site shows; the card does, after the
    // price where there is one
    assert_eq!(cell(&rows, "plain", 1), "", "{rows:?}");
    let mut priced = |id: &str| {
        let pick = serde_json::json!([{ "pick": { "item": id } }]).to_string();
        let picked = world.after(&document.address, &pick);
        drawn(&picked).card.clone().expect("a card").priced
    };
    let shows = "The trade site's item search shows this item.";
    assert_eq!(priced("plain"), [shows]);
    let [price, _site] = &priced("i-open")[..] else {
        panic!("a line of the price and one of the site")
    };
    assert!(price.starts_with("Price not known: "), "{price}");
}

/// Every item of a PoE2 league, for which no trade site was read, has an
/// empty price cell and a card that says nothing of a price or a site.
#[test]
fn a_poe2_items_price_says_nothing_of_a_trade_site() {
    let mut world = crate::world::poe2();
    let to = serde_json::json!([{ "league": { "realm": "poe2", "name": "Standard" } }]);
    let to = world.after(&standard(), &to.to_string()).address;
    let document = world.after(&to, &acts("item", "", &[]));
    let rows = cells(&document);
    assert!(!rows.is_empty(), "{document:?}");
    for (id, cells) in &rows {
        assert_eq!(cells[1], "", "{id}");
        let pick = serde_json::json!([{ "pick": { "item": id } }]).to_string();
        let picked = world.after(&document.address, &pick);
        assert!(
            drawn(&picked)
                .card
                .as_ref()
                .expect("a card")
                .priced
                .is_empty(),
            "{id}"
        );
    }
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

/// Thirteen values a query compares, one more than a row carries.
const COMPARED: [&str; 13] = [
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

/// A query that compares every one of [`COMPARED`].
fn comparing_all() -> String {
    COMPARED
        .iter()
        .map(|value| format!("{value}>=0"))
        .collect::<Vec<_>>()
        .join(" or ")
}

fn canonical(value: &str) -> String {
    acquisition_search::print_value(&acquisition_search::parse_value(value).unwrap())
}

#[test]
fn with_the_list_full_an_order_by_a_value_outside_it_draws_its_column_in_every_stretch() {
    let mut world = world();
    let compared = COMPARED;
    let query = comparing_all();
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
    // the price orders by its word, smallest first, its head marked, and
    // is no value: its column stands once
    let clicked = world.after(&ordered.address, r#"[{"order":{"column":"price"}}]"#);
    assert!(
        clicked.address.contains(r#""sort":"price"}"#),
        "{}",
        clicked.address
    );
    assert_eq!(keys(&clicked), ["name", "price"]);
    let price = &drawn(&clicked).list.columns[1];
    assert!(price.orders);
    assert_eq!(price.ordered, Some(Ordered::Asc));
    // the standing order said in the search's words for it (its table's
    // phrase, `OrderWord::said`), each way; a value's by its head; and by
    // tab, ordered or not, that a column orders within each place, which
    // the list as one run of items does not say
    let said = |word: &str, desc: bool| {
        acquisition_search::answer::order_word(word)
            .map(|word| format!("{}, within each place", word.said(desc)))
            .unwrap()
    };
    assert_eq!(price.said, said("price", false));
    assert_eq!(
        drawn(&clicked).list.columns[0].said,
        "Name: orders the items within each place"
    );
    let turned = world.after(&clicked.address, r#"[{"order":{"column":"price"}}]"#);
    assert_eq!(drawn(&turned).list.columns[1].said, said("price", true));
    let named = world.after(&clicked.address, r#"[{"order":{"column":"name"}}]"#);
    assert_eq!(drawn(&named).list.columns[0].said, said("name", false));
    let level = drawn(&ordered).list.columns[2].clone();
    let way = match level.ordered.expect("the order's column") {
        Ordered::Asc => "smallest first",
        Ordered::Desc => "largest first",
    };
    assert_eq!(
        level.said,
        format!("{}, {way}, within each place", level.head)
    );
    let one_run = world.after(&ordered.address, r#"[{"by":"item"}]"#);
    let said: Vec<String> = drawn(&one_run)
        .list
        .columns
        .iter()
        .map(|column| column.said.clone())
        .collect();
    assert_eq!(said, ["Name", "Price", &format!("{}, {way}", level.head)]);
}

/// Entries of the value listing, by their ids: `+# to maximum Life`,
/// explicit, which the seeded rings carry; `+# to Armour` and `+# to
/// Armour (Local)`, explicit, two ids of one value; the item level's
/// field.
const LIFE: &str = "explicit.stat_3299347043";
const ARMOUR: &str = "explicit.stat_809229260";
const LOCAL_ARMOUR: &str = "explicit.stat_3484657501";
const ILVL: &str = "misc_filters.ilvl";

fn entry(id: &str) -> ValueEntry {
    value_entry(id)
        .unwrap()
        .unwrap_or_else(|| panic!("the listing lists {id}"))
}

fn add(id: &str) -> String {
    format!(r#"{{"add_column":{{"id":"{id}"}}}}"#)
}

fn remove(id: &str) -> String {
    format!(r#"{{"remove_column":{{"id":"{id}"}}}}"#)
}

/// `acts` with `more` after them.
fn then(acts: &str, more: &[String]) -> String {
    let acts = acts.trim().trim_end_matches(']');
    let joint = if acts.trim_end().ends_with('[') {
        ""
    } else {
        ","
    };
    format!("{acts}{joint}{}]", more.join(","))
}

/// Each column's key, head and the id that removes it.
fn heads(document: &Document) -> Vec<(String, String, Option<String>)> {
    drawn(document)
        .list
        .columns
        .iter()
        .map(|c| (c.name.clone(), c.head.clone(), c.added.clone()))
        .collect()
}

/// A value the query neither compares nor orders by, added: its column
/// stands after the query's, headed by the entry's text and carrying its
/// id, its cells the rows' values, in every stretch; removed, the window
/// is as before. Added twice, or by a second id of the same value, it
/// stands once and the first id removes it. An id the listing lacks, or
/// gives no value, changes nothing.
#[test]
fn a_column_added_stands_after_the_querys_headed_by_its_entry_and_goes_when_removed() {
    let mut world = world();
    let life = entry(LIFE);
    let (armour, local) = (entry(ARMOUR), entry(LOCAL_ARMOUR));
    assert_eq!(armour.value, local.value, "two ids of one value");
    assert_ne!(armour.texts, local.texts);
    // asked of the listing, with no value: a stat with no number
    let unvalued = "explicit.stat_1145451936";
    assert!(
        acquisition_search::trade::vocabulary::entries(&[unvalued]).unwrap()[0].is_some()
            && value_entry(unvalued).unwrap().is_none()
    );
    for by in ["tab", "item"] {
        let asked = acts(by, "ilvl>=80", &[]);
        let plain = all_open(&mut world, &asked);
        let after =
            |world: &mut World, more: &[String]| world.after(&plain.address, &then("[]", more));
        let added = after(&mut world, &[add(LIFE)]);
        let mut expected = heads(&plain);
        expected.push((
            life.value.clone(),
            "+# to maximum Life".to_string(),
            Some(LIFE.to_string()),
        ));
        assert_eq!(heads(&added), expected, "{by}");
        let rows = cells(&added);
        assert_eq!(
            cell(&rows, "r1", 3),
            seeded::DOOM_LOOP_LIFE.to_string(),
            "{by}"
        );
        assert_eq!(cell(&rows, "r1", 2), "84", "{by}: the query's cells stand");
        assert_eq!(
            after(&mut world, &[add(LIFE), remove(LIFE)]).address,
            plain.address,
            "{by}"
        );
        assert_eq!(
            after(&mut world, &[add(LIFE), add(LIFE)]).address,
            added.address,
            "{by}"
        );

        // a second id of one value stands not, and removes nothing
        let first = after(&mut world, &[add(ARMOUR)]);
        let both = after(&mut world, &[add(ARMOUR), add(LOCAL_ARMOUR)]);
        assert_eq!(both.address, first.address, "{by}");
        assert_eq!(heads(&both).last().unwrap().1, "+# to Armour", "{by}");
        let other = after(&mut world, &[add(ARMOUR), remove(LOCAL_ARMOUR)]);
        assert_eq!(other.address, first.address, "{by}");
        let gone = after(&mut world, &[add(ARMOUR), remove(ARMOUR)]);
        assert_eq!(gone.address, plain.address, "{by}");

        for nothing in ["explicit.stat_0", unvalued, ""] {
            assert_eq!(
                after(&mut world, &[add(nothing)]).address,
                plain.address,
                "{by}: {nothing:?}"
            );
            assert_eq!(
                after(&mut world, &[remove(nothing)]).address,
                plain.address,
                "{by}"
            );
        }
    }
}

/// A value the query compares, added, keeps its one column and its head
/// from the form line, and stays when the add is removed. A head is the
/// form line's, else a stat line's the search holds, else the added
/// entry's, else the value's own text: each case this build's tables can
/// make, the first beside the rest in `columns.rs`'s own test.
#[test]
fn a_column_added_that_the_query_compares_keeps_its_place_and_its_head() {
    let mut world = world();
    let ilvl = entry(ILVL);
    assert_eq!(ilvl.value, "ilvl");
    let filled = r#"[{"edit":{"input":"misc_filters.ilvl.min","text":"1"}}]"#;
    let compared = world.after(&standard(), filled);
    let added = world.after(&compared.address, &then("[]", &[add(ILVL)]));
    let label = |document: &Document| {
        heads(document)
            .into_iter()
            .filter(|(name, ..)| name == "ilvl")
            .collect::<Vec<_>>()
    };
    let (_, head, by) = label(&compared).pop().unwrap();
    assert_ne!(head, "ilvl", "the form line's label");
    assert_eq!(by, None);
    assert_eq!(
        label(&added),
        [("ilvl".to_string(), head.clone(), Some(ILVL.to_string()))]
    );
    assert_eq!(
        keys(&added),
        keys(&compared),
        "its one column, at its place"
    );
    let removed = world.after(&added.address, &then("[]", &[remove(ILVL)]));
    assert_eq!(removed.address, compared.address);
    assert_eq!(
        label(&removed),
        [("ilvl".to_string(), head, None)],
        "it stays"
    );

    // a stat line the search holds before the entry added: `+# to Armour`
    // bounded, `+# to Armour (Local)` added, one value
    let lined = world.after(
        &standard(),
        &then(
            r#"[{"stat":{"id":"explicit.stat_809229260"}},{"edit":{"input":"2.min","text":"1"}}]"#,
            &[add(LOCAL_ARMOUR)],
        ),
    );
    let value = entry(ARMOUR).value;
    let armour: Vec<_> = heads(&lined)
        .into_iter()
        .filter(|(name, ..)| *name == value)
        .collect();
    assert_eq!(
        armour,
        [(
            value.clone(),
            "+# to Armour".to_string(),
            Some(LOCAL_ARMOUR.to_string())
        )]
    );
}

/// A stat line with a bound heads its column with the stat's text.
#[test]
fn a_stat_line_with_a_bound_heads_its_column_with_the_stats_text() {
    let mut world = world();
    let document = world.after(
        &standard(),
        r#"[{"stat":{"id":"explicit.stat_3299347043"}},{"edit":{"input":"2.min","text":"70"}}]"#,
    );
    let value = entry(LIFE).value;
    assert!(
        heads(&document).contains(&(value, "+# to maximum Life".to_string(), None)),
        "{:?}",
        heads(&document)
    );
}

/// With the query comparing more values than a row carries and the list
/// ordered by one it does not compare, a column added is drawn with the
/// order's value and the query's last are not, in every stretch. With as
/// many added as a search holds, the query's are all cut, and one more
/// changes nothing. An order by an added value moves no column.
#[test]
fn with_the_list_full_a_column_added_and_the_orders_value_are_drawn_and_the_querys_last_are_not() {
    let mut world = world();
    let query = comparing_all();
    let life = entry(LIFE).value;
    for by in ["tab", "item"] {
        let asked = acts(by, &query, &["price.amount"]);
        let full = all_open(&mut world, &asked);
        let added = world.after(&full.address, &then("[]", &[add(LIFE)]));
        let mut expected: Vec<String> = ["name", "price"].map(String::from).to_vec();
        expected.extend(COMPARED[..VALUES - 2].iter().map(|v| canonical(v)));
        expected.extend(["price.amount".to_string(), life.clone()]);
        assert_eq!(keys(&added), expected, "{by}");
        let rows = cells(&added);
        assert_eq!(rows.len(), drawn(&added).items, "{by}");
        assert_eq!(
            cell(&rows, "r1", VALUES + 1),
            seeded::DOOM_LOOP_LIFE.to_string(),
            "{by}"
        );

        // as many as a search holds, of distinct values the query does not
        // compare, and one more
        let listed = values("resistance", 50).unwrap();
        let compared: Vec<String> = COMPARED.iter().map(|v| canonical(v)).collect();
        let mut ids: Vec<String> = Vec::new();
        let mut seen = Vec::new();
        for e in &listed.entries {
            if !seen.contains(&e.value) && !compared.contains(&e.value) {
                seen.push(e.value.clone());
                ids.push(e.id.clone());
            }
        }
        assert!(ids.len() > ROOM, "{ids:?}");
        let room: Vec<String> = ids[..ROOM].iter().map(|id| add(id)).collect();
        let filled = world.after(&full.address, &then("[]", &room));
        let mut expected: Vec<String> =
            ["name", "price", "price.amount"].map(String::from).to_vec();
        expected.extend(seen[..ROOM].iter().cloned());
        assert_eq!(keys(&filled), expected, "{by}");
        let past = world.after(&filled.address, &then("[]", &[add(&ids[ROOM])]));
        assert_eq!(past.address, filled.address, "{by}");
        cells(&filled);

        // ordered by an added value, each column stands where it stood
        let (first, second) = (&seen[0], &seen[1]);
        let two = world.after(
            &standard(),
            &then(r#"[{"by":"item"}]"#, &[add(&ids[0]), add(&ids[1])]),
        );
        for (column, clicks) in [(first, 1), (second, 1), (second, 2)] {
            let order: Vec<String> = (0..clicks)
                .map(|_| format!(r#"{{"order":{{"column":{}}}}}"#, serde_json::json!(column)))
                .collect();
            let ordered = world.after(&two.address, &then("[]", &order));
            assert_eq!(keys(&ordered), keys(&two), "{by}: ordered by {column}");
            let marked: Vec<String> = drawn(&ordered)
                .list
                .columns
                .iter()
                .filter(|c| c.ordered.is_some())
                .map(|c| c.name.clone())
                .collect();
            assert_eq!(marked, std::slice::from_ref(column), "{by}");
        }
    }
}

/// A stash response of pc's `league`.
fn stash_of(
    league: &str,
    id: &str,
    sub: Option<&str>,
    stash: serde_json::Value,
) -> seeded::Response {
    seeded::Response {
        endpoint: acquisition_store::Endpoint::Stash {
            realm: seeded::PC.into(),
            league: league.into(),
            id: id.into(),
            sub: sub.map(str::to_string),
        },
        body: serde_json::json!({ "stash": stash }),
        age: 0,
    }
}

/// The stash listing of pc's `league`.
fn stashes_of(league: &str, stashes: serde_json::Value) -> seeded::Response {
    seeded::Response {
        endpoint: acquisition_store::Endpoint::Stashes {
            realm: seeded::PC.into(),
            league: league.into(),
        },
        body: serde_json::json!({ "stashes": stashes }),
        age: 0,
    }
}

/// pc's character listing.
fn characters_of(characters: serde_json::Value) -> seeded::Response {
    seeded::Response {
        endpoint: acquisition_store::Endpoint::Characters {
            realm: seeded::PC.into(),
        },
        body: serde_json::json!({ "characters": characters }),
        age: 0,
    }
}

/// A league part way through its download, pc's `Arriving`: a folder of a
/// tab that is here, one that is not and a map tab whose page is not; a map
/// tab with a page here, one to come and one GGG lists empty; and a
/// character listed alone.
fn arriving() -> Vec<seeded::Response> {
    use serde_json::json;
    let page = |id: &str, items: usize| json!({ "id": id, "name": id, "type": "MapStash", "metadata": { "items": items } });
    let of = |id: &str, sub, stash| stash_of("Arriving", id, sub, stash);
    vec![
        stashes_of(
            "Arriving",
            json!([
                { "id": "fd", "name": "Folder", "type": "Folder", "index": 0, "children": [
                    { "id": "here", "name": "Here", "type": "PremiumStash", "index": 1 },
                    { "id": "wait", "name": "Wait", "type": "PremiumStash", "index": 2 },
                    { "id": "in", "name": "Maps inside", "type": "MapStash", "index": 3 }] },
                { "id": "mt", "name": "Maps", "type": "MapStash", "index": 4 },
            ]),
        ),
        of(
            "here",
            None,
            json!({ "id": "here", "name": "Here", "type": "PremiumStash", "items": [seeded::orb("a-1", None)] }),
        ),
        of(
            "in",
            None,
            json!({ "id": "in", "name": "Maps inside", "type": "MapStash", "items": [], "children": [page("in-1", 2)] }),
        ),
        of(
            "mt",
            None,
            json!({ "id": "mt", "name": "Maps", "type": "MapStash", "items": [],
                "children": [page("mt-1", 1), page("mt-2", 4), page("mt-0", 0)] }),
        ),
        of(
            "mt",
            Some("mt-1"),
            json!({ "id": "mt-1", "name": "mt-1", "type": "MapStash", "items": [seeded::orb("a-2", None)] }),
        ),
        characters_of(json!([
            { "id": "ch1", "name": "Exile", "league": "Standard" },
            { "id": "ch9", "name": "Newcomer", "league": "Arriving" }
        ])),
    ]
}

/// A map tab's pages, each carrying its tab's name as GGG lists them, are
/// called by the map each holds, with its place among them where another
/// holds a map of that name; and a unique tab's, all of one name, by their
/// places alone.
#[test]
fn pages_of_one_name_are_called_by_their_map_or_their_place() {
    use serde_json::json;
    const MAPS: &str = "1 (Remove-only)";
    let map = |id: &str, name: &str| json!({ "id": id, "name": MAPS, "type": "MapStash", "metadata": { "items": 1, "map": { "section": "special", "name": name, "index": 0 } } });
    let unique = |id: &str| json!({ "id": id, "name": " (Remove-only)", "type": "UniqueStash", "metadata": { "items": 1 } });
    let twin = |id: &str| json!({ "id": id, "name": "Uniques (Remove-only)", "type": "UniqueStash", "metadata": { "items": 1 } });
    let mut world = crate::world::world_with(vec![
        stashes_of(
            "Paged",
            json!([
                { "id": "mt", "name": MAPS, "type": "MapStash", "index": 0 },
                { "id": "uq", "name": "Uniques", "type": "UniqueStash", "index": 1 },
            ]),
        ),
        stash_of(
            "Paged",
            "mt",
            None,
            json!({ "id": "mt", "name": MAPS, "type": "MapStash", "items": [], "children": [
                map("m1", "Map (Tier 16)"), map("m2", "Nightmare Map"), map("m3", "Map (Tier 16)")] }),
        ),
        stash_of(
            "Paged",
            "uq",
            None,
            json!({ "id": "uq", "name": "Uniques", "type": "UniqueStash", "items": [],
                "children": [unique("u1"), twin("u2"), twin("u3")] }),
        ),
    ]);
    let acts = json!([
        { "league": { "realm": "pc", "name": "Paged" } },
        { "toggle": { "place": "mt" } },
        { "toggle": { "place": "uq" } }
    ]);
    let document = world.after(&standard(), &acts.to_string());
    let heads: Vec<(String, Option<&str>)> = drawn(&document)
        .list
        .drawn
        .iter()
        .filter_map(|row| match row {
            Row::Head {
                name, beside, hint, ..
            } => Some((
                match beside {
                    Some(beside) => format!("{name} ({beside})"),
                    None => name.clone(),
                },
                hint.as_deref(),
            )),
            Row::Item { .. } => None,
        })
        .collect();
    let one = |words: &str, hint| (words.to_string(), hint);
    assert_eq!(
        heads,
        [
            one(MAPS, None),
            one("Map (Tier 16) (page 1)", Some("This page's id is m1.")),
            one("Nightmare Map", Some("This page's id is m2.")),
            one("Map (Tier 16) (page 3)", Some("This page's id is m3.")),
            one("Uniques", None),
            one("Page 1", Some("This page's id is u1.")),
            one("Page 2", Some("This page's id is u2.")),
            one("Page 3", Some("This page's id is u3.")),
        ]
    );
}

/// What each place of a league is called, by a head and by the card of an
/// item that lies in it alike. A page GGG gave no name is its place among
/// its tab's pages, its id in the hint, and one whose name no
/// other of them has keeps it; a
/// character is marked as one; and tabs that share a name are told apart by
/// their number in the stash, which a folder takes none of. A query that
/// leaves pages or tabs out changes no name.
#[test]
fn a_place_is_called_the_same_by_its_head_and_by_the_card_whatever_is_asked() {
    use serde_json::json;
    let page = |id: &str, name: &str| json!({ "id": id, "name": name, "type": "UniqueStash", "metadata": { "items": 1 } });
    let holding = |id: &str, name: &str, kind: &str, item: &str| json!({ "id": id, "name": name, "type": kind, "items": [seeded::orb(item, None)] });
    let of = |id: &str, sub, stash| stash_of("Named", id, sub, stash);
    const HEIST: &str = "Heist (Remove-only)";
    let mut world = crate::world::world_with(vec![
        stashes_of(
            "Named",
            json!([
                { "id": "fd", "name": "Sale", "type": "Folder", "index": 0, "children": [
                    { "id": "h1", "name": HEIST, "type": "PremiumStash", "index": 1 }] },
                { "id": "uq", "name": "Uniques", "type": "UniqueStash", "index": 2 },
                { "id": "h2", "name": HEIST, "type": "PremiumStash", "index": 3 },
            ]),
        ),
        of("h1", None, holding("h1", HEIST, "PremiumStash", "in-h1")),
        of("h2", None, holding("h2", HEIST, "PremiumStash", "in-h2")),
        of(
            "uq",
            None,
            json!({ "id": "uq", "name": "Uniques", "type": "UniqueStash", "items": [],
                "children": [page("aa01", ""), page("aa02", "Rings"), page("aa03", " (Remove-only)")] }),
        ),
        of(
            "uq",
            Some("aa01"),
            holding("aa01", "", "UniqueStash", "in-1"),
        ),
        of(
            "uq",
            Some("aa03"),
            holding("aa03", " (Remove-only)", "UniqueStash", "in-3"),
        ),
        characters_of(json!([
            { "id": "ch1", "name": "Exile", "league": "Standard" },
            { "id": "ch9", "name": "Newcomer", "league": "Named" }
        ])),
    ]);
    let stand = json!({ "league": { "realm": "pc", "name": "Named" } });
    let open = json!({ "toggle": { "place": "uq" } });
    let heads = |document: &Document| -> Vec<(String, Option<String>)> {
        let rows = drawn(document).list.drawn.iter();
        rows.filter_map(|row| match row {
            Row::Head {
                name, beside, hint, ..
            } => {
                let beside = beside.as_ref().map(|b| format!(" ({b})"));
                Some((
                    format!("{name}{}", beside.unwrap_or_default()),
                    hint.clone(),
                ))
            }
            Row::Item { .. } => None,
        })
        .collect()
    };
    let all = world.after(&standard(), &json!([stand, open]).to_string());
    let id = |id: &str| Some(format!("This page's id is {id}."));
    let one = |words: &str, hint| (words.to_string(), hint);
    assert_eq!(
        heads(&all),
        [
            one("Sale", None),
            one("Heist (Remove-only) (tab 1)", None),
            one("Uniques", None),
            one("Page 1", id("aa01")),
            one("Rings", None),
            one("Page 3", id("aa03")),
            one("Heist (Remove-only) (tab 3)", None),
            one("Newcomer (character)", None),
        ]
    );
    // the third page's item alone, and the second tab's: each is called what
    // it was, and the card of each says the same words
    for (item, said, card) in [
        (
            "in-3",
            vec![one("Uniques", None), one("Page 3", id("aa03"))],
            "Uniques / Page 3, x 0, y 0",
        ),
        (
            "in-h2",
            vec![one("Heist (Remove-only) (tab 3)", None)],
            "Heist (Remove-only) (tab 3), x 0, y 0",
        ),
    ] {
        let query = json!({ "edit": { "input": "query", "text": format!("id=\"{item}\"") } });
        let pick = json!({ "pick": { "item": item } });
        let one = world.after(&all.address, &json!([query, pick]).to_string());
        assert_eq!(heads(&one), said, "{item}");
        assert_eq!(
            drawn(&one).card.as_ref().expect("a card").lies,
            card,
            "{item}"
        );
    }
    // the league is offered with what it holds: a folder is no tab, nor is
    // a page
    let offered: Vec<(&str, &str)> = all
        .leagues
        .iter()
        .map(|league| (league.says.as_str(), league.holds.as_str()))
        .collect();
    assert_eq!(
        offered,
        [
            ("Hardcore (Path of Exile 1)", "1 tab"),
            ("Named (Path of Exile 1)", "3 tabs, 1 character"),
            ("Standard (Path of Exile 1)", "5 tabs, 1 character"),
            ("Standard (Path of Exile 2)", "1 tab"),
            ("Settlers (Path of Exile 1)", "nothing downloaded yet"),
        ]
    );
}

/// What a head says beside its name while its league arrives: its count,
/// and what under it is still to come, at any depth, a folder's pages of
/// the tabs it holds among them; that itself is not updated yet; and its
/// plain count where nothing is to come, 0 of a page GGG lists empty.
/// Under a query a head says the same of the places the query leaves out,
/// and the one head of a list by item says it of the whole league.
#[test]
fn a_head_says_beside_its_count_what_under_it_is_still_to_come() {
    let mut world = crate::world::world_with(arriving());
    let mut heads = |acts: serde_json::Value| -> Vec<(String, String)> {
        let mut all = vec![serde_json::json!({ "league": { "realm": "pc", "name": "Arriving" } })];
        all.extend(acts.as_array().unwrap().iter().cloned());
        let document = world.after(&standard(), &serde_json::Value::from(all).to_string());
        let rows = drawn(&document).list.drawn.iter();
        rows.filter_map(|row| match row {
            Row::Head { place, counted, .. } => Some((place.clone(), counted.clone())),
            Row::Item { .. } => None,
        })
        .collect()
    };
    let said = |heads: &[(&str, &str)]| -> Vec<(String, String)> {
        let own = |&(place, counted): &(&str, &str)| (place.to_string(), counted.to_string());
        heads.iter().map(own).collect()
    };
    const FOLDER: (&str, &str) = ("fd", "1 · 1 tab and 1 page not updated yet");
    const MAPS: (&str, &str) = ("mt", "1 · 1 page not updated yet");
    assert_eq!(
        heads(
            serde_json::json!([{ "toggle": { "place": "in" } }, { "toggle": { "place": "mt" } }])
        ),
        said(&[
            FOLDER,
            ("here", "1"),
            ("wait", "not updated yet"),
            ("in", "0 · 1 page not updated yet"),
            ("in-1", "not updated yet"),
            MAPS,
            ("mt-1", "1"),
            ("mt-2", "not updated yet"),
            ("mt-0", "0"),
            ("ch9", "not updated yet"),
        ])
    );
    // every orb matches, and each place that holds none is left out
    let query = serde_json::json!({ "edit": { "input": "query", "text": "stack>=1" } });
    assert_eq!(
        heads(serde_json::json!([query])),
        said(&[FOLDER, ("here", "1"), MAPS, ("mt-1", "1")])
    );
    for acts in [
        serde_json::json!([{ "by": "item" }]),
        serde_json::json!([{ "by": "item" }, query]),
    ] {
        assert_eq!(
            heads(acts),
            said(&[("", "2 · 1 tab, 2 pages and 1 character not updated yet")])
        );
    }
}

/// How much of a league is here, in one sentence beside its count: the
/// same whatever is asked of the league, a query that matches nothing and
/// one that cannot be read among them, and by tab as by item. A listing
/// never seen is not looked up, and nothing is then said to be all here;
/// the pages Update leaves out are told apart; and of Path of Exile 2, which
/// shares no stash, the characters alone are spoken of.
#[test]
fn the_document_says_how_much_of_its_league_is_here_whatever_is_asked() {
    use serde_json::json;
    let one = |league: &str, items: serde_json::Value| {
        vec![
            stashes_of(
                league,
                json!([{ "id": "o", "name": "One", "type": "MapStash", "index": 0 }]),
            ),
            stash_of(
                league,
                "o",
                None,
                json!({ "id": "o", "name": "One", "type": "MapStash", "items": [], "children": [
                    { "id": "o-1", "name": "o-1", "type": "MapStash", "metadata": { "items": items } },
                    { "id": "o-2", "name": "o-2", "type": "MapStash", "metadata": { "items": items } }] }),
            ),
        ]
    };
    let mut held = arriving();
    held.extend(one("Paged", json!(3)));
    held.extend(one("Whole", json!(0)));
    held.push(stashes_of("Bare", json!([])));
    held.push(stashes_of("Gone", json!([])));
    // the last listing is the one that stands: arriving's, and those gone
    held.push(characters_of(json!([
        { "id": "ch1", "name": "Exile", "league": "Standard" },
        { "id": "ch9", "name": "Newcomer", "league": "Arriving" },
        { "id": "g1", "name": "Lost", "league": "Gone", "deleted": true },
        { "id": "g4", "name": "Kept", "league": "Gone", "expired": true },
        { "id": "g2", "name": "Old", "league": "Whole", "expired": true },
        { "id": "g3", "name": "Older", "league": "Whole", "deleted": true }
    ])));
    // one that expired once it was here: it was updated, and is not counted
    held.push(seeded::Response {
        endpoint: acquisition_store::Endpoint::Character {
            realm: seeded::PC.into(),
            name: "Kept".into(),
        },
        body: json!({ "character": { "id": "g4", "name": "Kept", "league": "Gone", "equipment": [], "inventory": [] } }),
        age: 0,
    });
    let stash_alone = crate::world::alone_with(one("Paged", json!(3)));
    let characters_alone = crate::world::alone_with(vec![characters_of(
        json!([{ "id": "ch9", "name": "Newcomer", "league": "Known" }]),
    )]);
    let mut worlds = [
        crate::world::world_with(held),
        stash_alone,
        characters_alone,
        crate::world::logged_in_alone(),
        crate::world::poe2(),
    ];
    for (at, realm, league, says) in [
        (
            0,
            "pc",
            "Arriving",
            "1 tab and 1 character are not updated yet; 2 pages of map and unique tabs are not updated yet.",
        ),
        (0, "pc", "Standard", "1 tab is not updated yet."),
        (
            0,
            "pc",
            "Whole",
            "Every tab and character has been updated, except 2 characters deleted or expired before they could be.",
        ),
        (
            0,
            "pc",
            "Gone",
            "Every character has been updated, except 1 character deleted or expired before it could be.",
        ),
        (
            0,
            "pc",
            "Paged",
            "Every tab has been updated; 2 pages of map and unique tabs are not updated yet.",
        ),
        (0, "pc", "Bare", "There is no tab and no character here."),
        (
            1,
            "pc",
            "Paged",
            "The characters are not looked up yet; 2 pages of map and unique tabs are not updated yet.",
        ),
        (
            2,
            "pc",
            "Known",
            "The tabs are not looked up yet; 1 character is not updated yet.",
        ),
        (
            3,
            "pc",
            "Standard",
            "The tabs and characters are not looked up yet.",
        ),
        (
            3,
            "poe2",
            "Standard",
            "The characters are not looked up yet.",
        ),
        (4, "poe2", "Standard", "Every character has been updated."),
    ] {
        let stand = json!({ "league": { "realm": realm, "name": league } });
        let asks = |text: &str| json!({ "edit": { "input": "query", "text": text } });
        for acts in [
            json!([stand]),
            json!([stand, { "by": "item" }]),
            json!([stand, asks("name:\"no such item\"")]),
            json!([stand, asks("ilvl>=")]),
        ] {
            let document = worlds[at].after(&standard(), &acts.to_string());
            assert_eq!(document.updated.as_deref(), Some(says), "{acts}");
        }
    }
    // in no league there is none to speak of
    assert_eq!(worlds[0].ask("{}").updated, None);
}

/// What a list says where the one ring whose implicit lines cannot be read
/// is undecided under its search.
const UNREAD: &str = "1 item could not be checked against this search, so this list leaves it out: part of what GGG sent could not be read.";

/// C93, as a player meets it: an item the search could not decide is no
/// item that does not match. A list says how many it leaves out so and
/// why, whether it holds others or none, in its own league alone, and
/// that no item matches only where every item was decided. A league whose
/// tabs are listed and none fetched never says that none matches: the
/// document's own sentence says it is not updated yet.
#[test]
fn c93_a_list_says_how_many_items_its_search_could_not_decide_and_why() {
    use acquisition_window::window::NO_MATCH;
    const POE2: &str = "2 items could not be checked against this search, so this list leaves them out: Acquisition has no Path of Exile 2 data for what the search asks.";
    const NEW_BASE: &str = "1 item could not be checked against this search, so this list leaves it out: Acquisition's game data does not hold the base type.";
    const SITE: &str = "1 item could not be checked against this search, so this list leaves it out: what is known of the item and of the trade site does not settle whether the site shows it.";
    const SEVERAL: &str = "2 items could not be checked against this search, so this list leaves them out. One of the reasons: part of what GGG sent could not be read.";
    let query = |text: &str| serde_json::json!({ "edit": { "input": "query", "text": text } });
    let category = serde_json::json!({ "edit": { "input": "type_filters.category.option", "text": "weapon" } });
    let life = |least: u32| format!(r##"line("# to maximum Life" arg1>={least})"##);
    // and on pc a ring of a base the class table lacks, as a new league's,
    // and in the public tab a stack of cards alone; and a league whose
    // one tab is listed alone
    let mut world = crate::world::world_with(vec![
        seeded::Response {
            endpoint: acquisition_store::Endpoint::Stashes {
                realm: seeded::PC.into(),
                league: "Listed".into(),
            },
            body: serde_json::json!({ "stashes": [{ "id": "l1", "name": "Listed", "type": "PremiumStash", "index": 0 }] }),
            age: 0,
        },
        seeded::Response {
            endpoint: acquisition_store::Endpoint::Stash {
                realm: seeded::PC.into(),
                league: seeded::STANDARD.into(),
                id: "t3".into(),
                sub: None,
            },
            body: serde_json::json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash",
            "items": [{ "id": "i-new", "name": "", "typeLine": "Unheard Of Ring",
                "baseType": "Unheard Of Ring", "rarity": "Normal", "frameTypeId": "Normal",
                "identified": true, "ilvl": 80, "w": 1, "h": 1, "x": 0, "y": 0 }] } }),
            age: 0,
        },
        seeded::Response {
            endpoint: acquisition_store::Endpoint::Stash {
                realm: seeded::PC.into(),
                league: seeded::STANDARD.into(),
                id: "c1".into(),
                sub: None,
            },
            body: serde_json::json!({ "stash": { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash",
            "items": [{ "id": "i-cards", "name": "", "typeLine": "The Doctor",
                "baseType": "The Doctor", "frameTypeId": "DivinationCard", "stackSize": 5,
                "identified": true, "ilvl": 0, "w": 1, "h": 1, "x": 0, "y": 0 }] } }),
            age: 0,
        },
    ]);
    for (realm, league, edit, items, says) in [
        // no table covers the realm: the form's own filter, and two tables
        // that say one thing
        ("poe2", "Standard", category.clone(), 0, vec![POE2]),
        (
            "poe2",
            "Standard",
            query("category=weapon pseudo.total_life>=1"),
            0,
            vec![POE2],
        ),
        // a property no PoE2 item was seen to display, by the form's own
        // filter
        (
            "poe2",
            "Standard",
            serde_json::json!({ "edit": { "input": "map_filters.area_level.min", "text": "1" } }),
            0,
            vec![POE2],
        ),
        // decided there: a match, and none
        ("poe2", "Standard", query("rarity=rare"), 2, vec![]),
        (
            "poe2",
            "Standard",
            query("rarity=unique"),
            0,
            vec![NO_MATCH],
        ),
        // the same filter where the table covers the realm and lacks a base
        ("pc", "Standard", category.clone(), 0, vec![NEW_BASE]),
        ("pc", "Hardcore", category, 0, vec![NO_MATCH]),
        // one ring's implicit lines cannot be read: beside matches, alone,
        // and not in another league of its realm
        ("pc", "Standard", query(&life(90)), 2, vec![UNREAD]),
        ("pc", "Standard", query(&life(600)), 0, vec![UNREAD]),
        ("pc", "Hardcore", query(&life(90)), 0, vec![NO_MATCH]),
        ("pc", "Listed", query("rarity=rare"), 0, vec![]),
        // a rule the trade site's own evidence leaves open
        ("pc", "Standard", query("site=search"), 0, vec![SITE]),
        // and two of them at once, two reasons to a player
        (
            "pc",
            "Standard",
            query(&format!("{} or category=weapon", life(600))),
            0,
            vec![SEVERAL],
        ),
    ] {
        for by in ["tab", "item"] {
            let to = serde_json::json!({ "league": { "realm": realm, "name": league } });
            let acts = serde_json::json!([to, edit, { "by": by }]);
            let document = world.after(&standard(), &acts.to_string());
            let drawn = drawn(&document);
            assert_eq!(drawn.items, items, "{acts}");
            assert_eq!(drawn.says, says, "{acts}");
            if league == "Listed" {
                let updated = document.updated.as_deref();
                assert_eq!(updated, Some("1 tab is not updated yet."), "{acts}");
            }
        }
    }
}

/// A list says of itself what it leaves out and that nothing matches,
/// so a filter the search does not run never drops out of the list
/// unsaid, and a search that matches nothing never draws a blank list.
/// Each sentence is a line or a
/// stat group of the form that holds a text and is not run, by the label
/// the form draws it under, with what it is told; then, where the list
/// holds no item, that none matches.
#[test]
fn a_list_says_what_the_search_leaves_out_and_that_no_item_matches() {
    use acquisition_window::document::Body;
    use acquisition_window::window::NO_MATCH;
    const FIRE_TOTAL: &str = "pseudo.pseudo_total_fire_resistance";
    const COLD_TOTAL: &str = "pseudo.pseudo_total_cold_resistance";
    let mut world = world();
    let says = |document: &Document| drawn(document).says.clone();
    let not_run = |label: &str, words: &[String]| {
        format!(
            "{label} is not run, so this list leaves it out: {}",
            words.join(" ")
        )
    };
    let runs = r#"{"edit":{"input":"misc_filters.ilvl.min","text":"1"}}"#;

    // every line runs and the list holds an item: it says nothing
    for acts in ["[]".to_string(), format!("[{runs}]")] {
        let document = world.after(&standard(), &acts);
        assert!(drawn(&document).items > 0, "{acts}");
        assert_eq!(says(&document), Vec::<String>::new(), "{acts}");
    }

    // a weighted sum over two totals, bounded, beside a line that runs:
    // the sum of the two totals runs, and nothing it tells is a refusal
    let section_of = |document: &Document| {
        document
            .form
            .iter()
            .find_map(|group| group.stats.as_ref())
            .expect("the stat section")
            .clone()
    };
    let totals = format!(
        r#"{{"group":{{"kind":"weight"}}}},
            {{"stat":{{"id":"{FIRE_TOTAL}","group":"1"}}}},
            {{"stat":{{"id":"{COLD_TOTAL}","group":"1"}}}},
            {{"edit":{{"input":"1.min","text":"60"}}}}"#
    );
    let summed = world.after(&standard(), &format!("[{runs},{totals}]"));
    let group = &section_of(&summed).groups[0];
    for told in group
        .told
        .iter()
        .chain(group.lines.iter().filter_map(|line| line.told.as_ref()))
    {
        assert!(told.runs, "{told:?}");
        assert!(
            told.words.iter().all(|word| !word.contains("unsupported")),
            "{told:?}"
        );
    }
    assert!(
        drawn(&summed)
            .query
            .contains("sum(pseudo.total_fire_res, pseudo.total_cold_res)>=60"),
        "{}",
        drawn(&summed).query
    );
    // but the ring whose implicit lines cannot be read has no sum
    assert_eq!(says(&summed), [UNREAD]);

    // the same group with a total weighted 0, which the site has not
    // been asked: the group alone is said, by its kind's words and its
    // own told
    let totals = format!(r#"{totals}, {{"edit":{{"input":"2.weight","text":"0"}}}}"#);
    let weighted = world.after(&standard(), &format!("[{runs},{totals}]"));
    let section = section_of(&weighted);
    let group = &section.groups[0];
    let told = group.told.as_ref().expect("the group is told");
    assert!(!told.runs, "the weighted sum with a weight of 0 is not run");
    assert!(
        group
            .lines
            .iter()
            .all(|line| line.told.as_ref().is_some_and(|told| !told.runs)),
        "its stats are told so too, and say nothing of their own"
    );
    assert!(drawn(&weighted).items > 0);
    assert_eq!(says(&weighted), [not_run("Weighted Sum", &told.words)]);

    // a search that matches nothing, By Tab and By Item, and with no row
    // asked for
    let none = r#"{"edit":{"input":"query","text":"name:\"no such item at all\""}}"#;
    for acts in [format!("[{none}]"), format!(r#"[{none},{{"by":"item"}}]"#)] {
        let document = world.after(&standard(), &acts);
        assert_eq!(drawn(&document).items, 0, "{acts}");
        assert_eq!(says(&document), [NO_MATCH], "{acts}");
        let address = &document.address;
        let unrowed = world.ask(
            &serde_json::json!({ "address": address, "rows": { "at": { "row": 0 }, "count": 0 } })
                .to_string(),
        );
        let Body::Drawn(unrowed) = &unrowed.body else {
            panic!("no list is drawn");
        };
        assert!(unrowed.list.drawn.is_empty());
        assert_eq!(unrowed.says, [NO_MATCH], "{acts}, no row asked for");
    }
    // and after what it leaves out
    let both = world.after(&standard(), &format!("[{none},{totals}]"));
    assert_eq!(
        says(&both),
        [not_run("Weighted Sum", &told.words), NO_MATCH.to_string()]
    );
}

/// The site's filters at 20 % quality in a PoE2 league, whose items it is
/// not known of (C93): each finds the item by the value it displays, its
/// column headed as the filter is, and says on its line what it asks. The
/// text typed is the form's in every league: chosen under it, a PC league
/// asks at 20 % of the same text, and the PoE2 league again the value
/// displayed.
#[test]
fn a_filter_the_site_reads_at_20_quality_asks_a_poe2_league_the_value_displayed() {
    use acquisition_window::form::Told;
    let mut world = crate::world::poe2();
    let league = |realm: &str| {
        serde_json::json!([{ "league": { "realm": realm, "name": "Standard" } }]).to_string()
    };
    let told = |document: &Document, filter: &str| -> Option<Told> {
        let min = format!("{filter}.min");
        let mut lines = document.form.iter().flat_map(|group| &group.lines);
        let line = lines.find(|line| line.inputs.iter().any(|input| input.name == min));
        line.unwrap().told.clone()
    };
    for (filter, label, value, asks, at_20, found) in [
        (
            "weapon_filters.dps",
            "Damage per Second",
            "30",
            "pseudo.dps",
            "pseudo.dps_q20",
            "cold",
        ),
        (
            "weapon_filters.pdps",
            "Physical DPS",
            "22.5",
            "pseudo.pdps",
            "pseudo.pdps_q20",
            "cold",
        ),
        (
            "armour_filters.ar",
            "Armour",
            "110",
            "armour",
            "armour.q20",
            "shield",
        ),
        (
            "armour_filters.ev",
            "Evasion",
            "55",
            "evasion_rating",
            "evasion_rating.q20",
            "shield",
        ),
        (
            "armour_filters.es",
            "Energy Shield",
            "33",
            "energy_shield",
            "energy_shield.q20",
            "shield",
        ),
    ] {
        let edits: Vec<serde_json::Value> = ["min", "max"]
            .map(|key| serde_json::json!({ "edit": { "input": format!("{filter}.{key}"), "text": value } }))
            .into();
        let typed = world.after(&standard(), &serde_json::json!(edits).to_string());
        let on_pc = drawn(&typed).query.clone();
        assert_eq!(on_pc, format!("{at_20}={value}..{value}"));
        let told_on_pc = told(&typed, filter).expect("what the site figures");
        assert!(told_on_pc.words[0].contains("20% quality, as the site figures it"));

        let there = world.after(&typed.address, &league("poe2"));
        let list = drawn(&there);
        assert_eq!(list.query, format!("{asks}={value}..{value}"));
        assert_eq!(list.items, 1, "{filter}");
        assert!(
            list.list
                .drawn
                .iter()
                .any(|row| matches!(row, Row::Item { id, .. } if id == found)),
            "{filter}"
        );
        let heads: Vec<&str> = list.list.columns.iter().map(|c| c.head.as_str()).collect();
        assert_eq!(heads, ["Name", "Price", label]);
        // the one item with a damage in words not known, which leaves the
        // damage of every kind open and has nothing to do with quality
        let says: &[&str] = if asks == "pseudo.dps" { &[UNREAD] } else { &[] };
        assert_eq!(list.says, says, "{filter}");
        // the line says what the search's own report says of the filter
        let there_told = told(&there, filter).expect("what is asked there");
        assert!(there_told.runs && there_told.words[0].contains("own quality"));

        // a column added by the filter's name reads what the filter asks,
        // so it is the one column, and stands with the filter blank
        let blank = |key: &str| serde_json::json!({ "edit": { "input": format!("{filter}.{key}"), "text": "" } });
        let added = world.after(
            &there.address,
            &serde_json::json!([{ "add_column": { "id": filter } }]).to_string(),
        );
        let alone = world.after(
            &added.address,
            &serde_json::json!([blank("min"), blank("max")]).to_string(),
        );
        let in_pc = world.after(&alone.address, &league("pc"));
        for (document, reads) in [(&added, asks), (&alone, asks), (&in_pc, at_20)] {
            let columns = &drawn(document).list.columns;
            let values: Vec<(&str, &str)> = columns[2..]
                .iter()
                .map(|c| (c.head.as_str(), c.name.as_str()))
                .collect();
            assert_eq!(values, [(label, reads)]);
            assert_eq!(columns[2].added.as_deref(), Some(filter));
        }

        let back = world.after(&there.address, &league("pc"));
        assert_eq!(back.address, typed.address, "no text went");
        assert_eq!(drawn(&back).query, on_pc);
        assert_eq!(told(&back, filter), Some(told_on_pc));
    }
}

/// A sort by the column of a filter the site reads at 20 % quality, chosen
/// on PC, follows its column into a PoE2 league: the list stands there in
/// the order of the value displayed, under the one head, a click turns it
/// round, and back on PC the sort is as it was chosen.
#[test]
fn a_sort_by_a_filters_column_follows_it_into_a_poe2_league_and_comes_back() {
    let mut world = crate::world::poe2();
    let to = |realm: &str| {
        serde_json::json!([{ "league": { "realm": realm, "name": "Standard" } }]).to_string()
    };
    let click = |value: &str| serde_json::json!([{ "order": { "column": value } }]).to_string();
    let heads = |document: &Document| -> Vec<(String, String, Option<Ordered>)> {
        let columns = &drawn(document).list.columns[2..];
        let of = |c: &acquisition_window::document::ColumnHead| {
            (c.head.clone(), c.name.clone(), c.ordered)
        };
        columns.iter().map(of).collect()
    };
    let armour =
        |value: &str, ordered| vec![("Armour".to_string(), value.to_string(), Some(ordered))];
    let first = |document: &Document| {
        drawn(document).list.drawn.iter().find_map(|row| match row {
            Row::Item { id, .. } => Some(id.clone()),
            _ => None,
        })
    };
    let added = r#"[{"add_column":{"id":"armour_filters.ar"}},{"by":"item"}]"#;
    let added = world.after(&standard(), added);
    let sorted = world.after(&added.address, &click("armour.q20"));
    assert_eq!(heads(&sorted), armour("armour.q20", Ordered::Desc));

    let there = world.after(&sorted.address, &to("poe2"));
    assert_eq!(heads(&there), armour("armour", Ordered::Desc));
    assert_eq!(first(&there).as_deref(), Some("shield"));
    let turned = world.after(&there.address, &click("armour"));
    assert_eq!(heads(&turned), armour("armour", Ordered::Asc));

    let back = world.after(&there.address, &to("pc"));
    assert_eq!(back.address, sorted.address);
    assert_eq!(heads(&back), armour("armour.q20", Ordered::Desc));
}
