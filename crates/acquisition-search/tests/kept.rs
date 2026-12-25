//! The kept form's oracle (`kept.rs`, `acquisition_store::derived`): a
//! load through what an earlier reader kept is the load that derives
//! every row, and reads of the store only the rows of the locations
//! whose key moved. A corpus is held to the reference where a test names
//! it (`common::held_to_fresh`: first, second and reopened; C98), and
//! here the worlds more than one test file loads are, once; what else
//! stands here is what no other test's world reaches — the
//! rows a load is handed, the states a kept file can be left in, and
//! generated sequences of ingests with a reader that skips steps.
//!
//! An answer is a function of the corpus and the request alone, so two
//! equal corpora answer every query alike; these tests compare corpora.

use crate::common;

use acquisition_plan::price::{Buyout, Price, PriceTarget, PriceWriteError, set_buyout};
use acquisition_search::answer::Membership;
use acquisition_search::corpus::Split;
use acquisition_search::{Corpus, Realm, kept};
use acquisition_store::derived::Kept;
use acquisition_store::{AnnotationError, Annotations, Endpoint, FactsWriter, Provenance, Store};
use common::*;
use proptest::prelude::*;
use serde_json::{Value, json};

/// A live pc load with its split, held to the reference.
fn split(s: &Store, intent: &Annotations) -> Split {
    let mut split = Split::default();
    let realm = Realm::parse("pc").unwrap();
    let corpus =
        Corpus::load_split(s, intent, Some(&realm), Membership::Live, None, &mut split).unwrap();
    let reference = Corpus::derived_fresh(s, intent, Some(&realm), Membership::Live).unwrap();
    assert!(corpus == reference, "the load is not the reference's");
    split
}

/// What the split says the store handed over: item rows, and locations
/// derived.
fn read(s: &Store, intent: &Annotations) -> (usize, usize) {
    let split = split(s, intent);
    (split.rows_read, split.locations_derived)
}

/// Two tabs of two and one rings in Standard, and a character wearing a
/// belt: four items at three locations.
fn world(mut s: FactsWriter) -> FactsWriter {
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "One"), tab("t2", "Two")]),
        10,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "One",
        vec![
            ring("a", "Rare", json!({})),
            ring("b", "Magic", json!({ "x": 1 })),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![ring("c", "Rare", json!({}))],
        21,
    );
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        30,
    );
    fetch_character(
        &mut s,
        "pc",
        json!({ "id": "c1", "name": "Mover", "league": "Standard", "equipment": [
            item("worn", "Grim Clasp", "Leather Belt", "Rare", json!({})) ] }),
        31,
    );
    s
}

/// Everything the search keeps beside `s`, in slot order.
fn kept_rows(s: &Store) -> Vec<Kept> {
    let mut rows = Vec::new();
    assert!(s.kept_each(kept::KIND, |slot, key, value| rows.push(Kept {
        slot: slot.into(),
        key: key.to_vec(),
        value: value.to_vec(),
    })));
    rows.sort_by(|a, b| a.slot.cmp(&b.slot));
    rows
}

/// The first load derives every location and keeps it; the next, through
/// another handle on the file and through the read-only door, is handed
/// no item row. A listing that moves no item row moves no key, and what
/// it changes of a place is in the answer over the kept bytes. A fetch
/// that lands is read alone: its tab's rows and no other's, though it
/// says what the last one said. A rebuild drops what was kept.
#[test]
fn a_load_reads_the_rows_of_the_locations_whose_key_moved_and_of_no_other() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = world(store_in(&dir));
    let intent = intent(&s);
    assert_eq!(read(&s, &intent), (4, 3));
    assert_eq!(kept_rows(&s).len(), 3);
    let other = Store::open_read_only(s.path()).unwrap();
    assert_eq!(read(&other, &intent), (0, 0));
    assert_eq!(read(&s, &intent), (0, 0));

    // a listing renames a tab and gives it another type: no row is read,
    // and the place is the listing's
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "t1", "name": "Renamed", "type": "QuadStash" }, tab("t2", "Two")]),
        40,
    );
    assert_eq!(read(&other, &intent), (0, 0));
    let corpus = load_with(&other, &intent, Some("pc"));
    let a = corpus.items().find(|h| h.id() == "a").unwrap();
    assert_eq!(
        (
            a.place().made().name.as_deref(),
            a.place().made().tab_type.as_deref()
        ),
        (Some("Renamed"), Some("QuadStash"))
    );

    // one tab's fetch lands: its two rows are read, and they alone
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![
            ring("c", "Rare", json!({})),
            ring("d", "Rare", json!({ "x": 2 })),
        ],
        50,
    );
    assert_eq!(read(&other, &intent), (2, 1));
    assert_eq!(read(&s, &intent), (0, 0));

    // a fetch that says the same again moves when each row was last
    // seen, which the item holds: its tab is read again, and it alone
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![
            ring("c", "Rare", json!({})),
            ring("d", "Rare", json!({ "x": 2 })),
        ],
        51,
    );
    assert_eq!(read(&other, &intent), (2, 1));

    s.rebuild().unwrap();
    assert!(kept_rows(&s).is_empty());
    assert_eq!(read(&other, &intent), (5, 3));
    assert_eq!(read(&s, &intent), (0, 0));
}

/// A character's items carry the league its listing gives it today,
/// which no item row holds: a listing that moves the character moves the
/// key, and the items are derived again in the league it is in. A corpus
/// advanced from one made before the move carries no body of the old key.
#[test]
fn a_character_listed_into_another_league_is_derived_again() {
    let mut s = world(store());
    let intent = intent(&s);
    assert_eq!(read(&s, &intent), (4, 3));
    let before = load_with(&s, &intent, Some("pc"));
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Hardcore" }]),
        40,
    );
    assert_eq!(read(&s, &intent), (1, 1));
    let corpus = load_with(&s, &intent, Some("pc"));
    let advanced = held_to_fresh(before.advance(&s, &intent).unwrap(), &s, &intent);
    for corpus in [&corpus, &advanced] {
        let worn = corpus.items().find(|h| h.id() == "worn").unwrap();
        assert_eq!(worn.document().facts.league.as_deref(), Some("Hardcore"));
    }
    assert_eq!(read(&s, &intent), (0, 0));
}

/// An item's place as the tests below read it: its location, its tab,
/// what it is socketed in by id and name, and when its location was
/// fetched.
type Placed = (
    String,
    Option<(String, Option<String>)>,
    Option<(String, Option<String>)>,
    Option<i64>,
);

fn placed_of(corpus: &Corpus, id: &str) -> Placed {
    let held = corpus
        .items()
        .find(|h| h.id() == id)
        .unwrap_or_else(|| panic!("no item {id}"));
    let named = |n: &acquisition_search::corpus::Named| (n.id.clone(), n.name.clone());
    (
        held.place().made().id.clone(),
        held.place().made().parent.as_ref().map(named),
        held.place().made().socketed_in.as_ref().map(named),
        held.place().made().fetched_at,
    )
}

/// A gem whose holder was fetched in another tab without it stays where
/// its row was left, socketed in that holder: it is named from the
/// holder's own tab, which a location naming its own sockets does not
/// hold; derived, and from what was kept.
#[test]
fn a_gem_is_named_from_a_holder_in_another_tab() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "One"), tab("t2", "Two")]),
        10,
    );
    let gem = item(
        "g",
        "",
        "Fireball",
        "Gem",
        json!({ "socket": 0, "frameTypeId": "Gem" }),
    );
    let holder = |gems: Vec<Value>| {
        ring(
            "r",
            "Rare",
            json!({ "sockets": [{ "group": 0, "sColour": "R" }], "socketedItems": gems }),
        )
    };
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "One",
        vec![holder(vec![gem]), ring("q", "Rare", json!({ "x": 1 }))],
        20,
    );
    // the holder fetched in the second tab without its gem: the gem's row
    // stays in the first, socketed in it
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![holder(Vec::new())],
        30,
    );
    let intent = intent(&s);
    let expect = |corpus: &Corpus| {
        assert_eq!(
            placed_of(corpus, "g"),
            (
                "t1".to_string(),
                None,
                Some(("r".to_string(), Some("Ring r Two-Stone Ring".to_string()))),
                Some(20)
            )
        );
        assert_eq!(
            placed_of(corpus, "r"),
            ("t2".to_string(), None, None, Some(30))
        );
    };
    // derived, then read from what was kept
    expect(&load_with(&s, &intent, Some("pc")));
    expect(&load_with(&s, &intent, Some("pc")));
}

/// An item's id is held as its 64 lowercase hex digits' bytes, and any
/// other id as its text (the corpus layout's decision 4): both kinds in
/// one corpus read back, are found by their id and print as their text,
/// a gem socketed in a packed id's holder named from it, derived and
/// from what was kept.
#[test]
fn an_id_of_hex_digits_and_any_other_id_are_held_alike() {
    let packed = ["ff".repeat(32), "1b".repeat(32), "0a".repeat(32)];
    // upper case, one digit short, a word, and digits alone, one with a
    // leading zero and one past what a number in a query has: each held
    // as text, and asked by the id typed
    let text = [
        "AB".repeat(32),
        "a".repeat(63),
        "z".to_string(),
        "0123456789".to_string(),
        "123456789012345678901".to_string(),
    ];
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t1", "One")]), 10);
    let gem = item(
        "g",
        "",
        "Fireball",
        "Gem",
        json!({ "socket": 0, "frameTypeId": "Gem" }),
    );
    let mut items = vec![ring(
        &packed[0],
        "Rare",
        json!({ "sockets": [{ "group": 0, "sColour": "R" }], "socketedItems": [gem] }),
    )];
    for (x, id) in packed[1..].iter().chain(&text).enumerate() {
        items.push(ring(id, "Rare", json!({ "x": x + 1 })));
    }
    fetch_tab(&mut s, "pc", "Standard", "t1", "One", items, 20);
    let intent = intent(&s);
    for _ in ["derived", "kept"] {
        let corpus = load_with(&s, &intent, Some("pc"));
        for id in packed.iter().chain(&text) {
            let found = corpus
                .held(id)
                .unwrap_or_else(|| panic!("{id} is not found"));
            assert_eq!(found.id().to_string(), *id);
            let matched =
                as_json(&ask(&corpus, &format!("id:{id}")).unwrap())["total"]["matched"].clone();
            assert_eq!(matched, 1, "{id}");
        }
        assert!(corpus.held(&"FF".repeat(32)).is_none());
        assert_eq!(
            placed_of(&corpus, "g").2,
            Some((
                packed[0].clone(),
                Some(format!("Ring {} Two-Stone Ring", packed[0]))
            ))
        );
    }
}

// ---- a holder over a moving store ---------------------------------------------------------

/// The live pc corpus `holder` holds over `s`, held to the reference.
fn held(
    holder: &acquisition_search::Holder,
    s: &Store,
    intent: &Annotations,
) -> std::sync::Arc<Corpus> {
    held_to_fresh(
        holder.corpus(&request_in("pc"), s, intent).unwrap(),
        s,
        intent,
    )
}

/// Each item a corpus holds, by its id, whole.
fn by_id(
    corpus: &Corpus,
) -> std::collections::BTreeMap<String, acquisition_search::corpus::ItemRef<'_>> {
    corpus.items().map(|h| (h.id().to_string(), h)).collect()
}

/// The items of `corpus` at the tab `tab`, whole, by id.
fn at_tab<'a>(
    corpus: &'a Corpus,
    tab: &str,
) -> std::collections::BTreeMap<String, acquisition_search::corpus::ItemRef<'a>> {
    by_id(corpus)
        .into_iter()
        .filter(|(_, h)| h.place().made().id == tab)
        .collect()
}

/// An item's price as the answer prints it, or none where it has none.
fn price_text(corpus: &Corpus, id: &str) -> Option<String> {
    by_id(corpus)[id].price().price().map(|p| p.text.clone())
}

/// Where its price came from, where it has one.
fn price_from(corpus: &Corpus, id: &str) -> Option<String> {
    by_id(corpus)[id]
        .price()
        .price()
        .and_then(|p| p.from.clone())
}

/// Three public tabs and a folder in pc Standard, the third tab in the
/// folder: `One` (t1) holds `a`, noted `~price 5 chaos`, and `b`, with
/// none and a line; `Two` (t2) holds `c`, noted `~price 3 chaos`, and `e`, with
/// none; `Three` (t3) holds `d`, with none.
fn priced_world() -> FactsWriter {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("One", true, "Two"),
        10,
    );
    let noted = |id: &str, note: &str| ring(id, "Rare", json!({ "note": note }));
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "One",
        vec![
            noted("a", "~price 5 chaos"),
            ring(
                "b",
                "Rare",
                json!({ "x": 1, "explicitMods": ["+10 to Strength"] }),
            ),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![
            noted("c", "~price 3 chaos"),
            ring("e", "Rare", json!({ "x": 1 })),
        ],
        21,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Three",
        vec![ring("d", "Rare", json!({}))],
        22,
    );
    s
}

/// [`priced_world`]'s listing: t1 named `one`, t2 public or not and
/// named `two`.
fn priced_tabs(one: &str, public: bool, two: &str) -> Value {
    json!([
        { "id": "t1", "name": one, "type": "PremiumStash", "metadata": { "public": true } },
        { "id": "t2", "name": two, "type": "PremiumStash", "metadata": { "public": public } },
        { "id": "f", "name": "Shelf", "type": "Folder", "children": [
            { "id": "t3", "name": "Three", "type": "PremiumStash",
              "metadata": { "public": true } } ] },
    ])
}

/// A listing that renames a tab gives its items the new name, and the
/// other tabs' items are what they were. The renamed tab's items are
/// unchanged, so the advance carries its body by pointer, asking it of
/// neither the kept file nor the rows and adding nothing to the tables,
/// and gives it a placement of its own, which the answer reads under the
/// new name (the corpus layout's decisions 4 and 5).
#[test]
fn a_tab_renamed_names_its_items_anew_and_leaves_the_others() {
    let mut s = priced_world();
    let intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("Renamed", true, "Two"),
        40,
    );
    let mut split = Split::default();
    let advanced = held_to_fresh(
        before.advance_split(&s, &intent, &mut split).unwrap(),
        &s,
        &intent,
    );
    let (read, derived, asked, _, _) = counted(&split);
    assert_eq!((read, derived, asked), (0, 0, 0), "{split:?}");
    assert_eq!(advanced.tables_bytes(), before.tables_bytes());
    let (then, now) = (by_id(&before)["b"], by_id(&advanced)["b"]);
    let (then, now) = (then.body().lines(), now.body().lines());
    assert_eq!(now.len(), 1);
    assert!(
        now.zip(then).all(|(now, then)| now.is(then)),
        "the body was made again"
    );
    let answered = as_json(&ask(&advanced, "rarity=rare").unwrap()).to_string();
    assert!(answered.contains("Renamed"), "{answered}");
    let after = held(&holder, &s, &intent);
    for id in ["a", "b"] {
        assert_eq!(
            by_id(&before)[id].place().made().name.as_deref(),
            Some("One")
        );
        assert_eq!(
            by_id(&after)[id].place().made().name.as_deref(),
            Some("Renamed")
        );
    }
    assert_eq!(price_text(&after, "a").as_deref(), Some("5 chaos"));
    for tab in ["t2", "t3"] {
        assert_eq!(at_tab(&after, tab), at_tab(&before, tab), "{tab}");
    }
}

/// A tab whose `public` flips takes its note's price with it: a note is
/// a price only where the index sees it. The other tabs' items stand.
#[test]
fn a_tab_whose_public_flips_prices_its_items_anew_and_leaves_the_others() {
    let mut s = priced_world();
    let intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);
    assert_eq!(by_id(&before)["c"].place().made().public, Some(true));
    assert_eq!(price_text(&before, "c").as_deref(), Some("3 chaos"));
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("One", false, "Two"),
        40,
    );
    let private = held(&holder, &s, &intent);
    assert_eq!(by_id(&private)["c"].place().made().public, Some(false));
    assert_eq!(price_text(&private, "c"), None);
    for tab in ["t1", "t3"] {
        assert_eq!(at_tab(&private, tab), at_tab(&before, tab), "{tab}");
    }
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("One", true, "Two"),
        41,
    );
    let public = held(&holder, &s, &intent);
    assert_eq!(at_tab(&public, "t2"), at_tab(&before, "t2"));
}

/// A tab whose name starts being a price prices its items with no note
/// by it, and one whose name stops being one prices them as before; the
/// other tabs' items stand through both.
#[test]
fn a_tab_whose_name_starts_and_stops_being_a_price_prices_its_items_by_it() {
    let mut s = priced_world();
    let intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);
    assert_eq!(price_text(&before, "e"), None);
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("One", true, "~price 2 chaos"),
        40,
    );
    let priced = held(&holder, &s, &intent);
    assert_eq!(price_text(&priced, "e").as_deref(), Some("2 chaos"));
    assert_eq!(price_from(&priced, "e").as_deref(), Some("tab/pc/t2"));
    // the note is more specific than the tab's name
    assert_eq!(price_text(&priced, "c").as_deref(), Some("3 chaos"));
    for tab in ["t1", "t3"] {
        assert_eq!(at_tab(&priced, tab), at_tab(&before, tab), "{tab}");
    }
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        priced_tabs("One", true, "Two"),
        41,
    );
    let unpriced = held(&holder, &s, &intent);
    assert_eq!(price_text(&unpriced, "e"), None);
    assert_eq!(by_id(&unpriced)["e"], by_id(&before)["e"]);
    for tab in ["t1", "t3"] {
        assert_eq!(at_tab(&unpriced, tab), at_tab(&before, tab), "{tab}");
    }
}

/// A price row written on a tab, then on the folder, then on an item,
/// prices the items under it by the row, and the items no row covers are
/// what they were.
#[test]
fn a_price_row_on_a_tab_a_folder_and_an_item_prices_the_items_under_it() {
    let s = priced_world();
    let mut intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);
    let write = |intent: &mut Annotations, target: &str, amount: &str| {
        let target: PriceTarget = target.parse().unwrap();
        let price = Buyout::Exact(Price {
            amount: amount.parse().unwrap(),
            currency: "chaos".into(),
        });
        set_buyout(intent, &target, &price, None, &Provenance::via("test")).unwrap();
    };

    write(&mut intent, "tab/pc/t1", "7");
    let tab = held(&holder, &s, &intent);
    assert_eq!(price_text(&tab, "b").as_deref(), Some("7 chaos"));
    assert_eq!(price_from(&tab, "b").as_deref(), Some("tab/pc/t1"));
    // the note is more specific than the tab's row
    assert_eq!(price_text(&tab, "a").as_deref(), Some("5 chaos"));
    for tab_id in ["t2", "t3"] {
        assert_eq!(at_tab(&tab, tab_id), at_tab(&before, tab_id), "{tab_id}");
    }

    write(&mut intent, "tab/pc/f", "8");
    let folder = held(&holder, &s, &intent);
    assert_eq!(price_text(&folder, "d").as_deref(), Some("8 chaos"));
    assert_eq!(price_from(&folder, "d").as_deref(), Some("tab/pc/f"));
    assert_eq!(at_tab(&folder, "t1"), at_tab(&tab, "t1"));
    assert_eq!(at_tab(&folder, "t2"), at_tab(&before, "t2"));

    write(&mut intent, "item/e", "9");
    let item = held(&holder, &s, &intent);
    assert_eq!(price_text(&item, "e").as_deref(), Some("9 chaos"));
    assert_eq!(price_from(&item, "e").as_deref(), Some("item/e"));
    assert_eq!(by_id(&item)["c"], by_id(&before)["c"]);
    assert_eq!(at_tab(&item, "t1"), at_tab(&tab, "t1"));
    assert_eq!(at_tab(&item, "t3"), at_tab(&folder, "t3"));
}

/// Price rows written while a corpus is held: the holder's next corpus
/// prices the items under them anew from the items the corpus it gave
/// before holds, and that corpus still says each item's earlier price.
#[test]
fn a_price_row_leaves_the_corpus_given_before_at_its_prices() {
    let s = priced_world();
    let mut intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);
    let ids = ["a", "b", "c", "d", "e"];
    let prices = |corpus: &Corpus| -> Vec<Option<String>> {
        ids.iter().map(|id| price_text(corpus, id)).collect()
    };
    let some = |text: &str| Some(text.to_string());
    let earlier = vec![some("5 chaos"), None, some("3 chaos"), None, None];
    assert_eq!(prices(&before), earlier);
    priced(&mut intent, "tab/pc/t1", "7");
    priced(&mut intent, "item/e", "9");
    let after = held(&holder, &s, &intent);
    assert_eq!(
        prices(&after),
        [
            some("5 chaos"),
            some("7 chaos"),
            some("3 chaos"),
            None,
            some("9 chaos")
        ]
    );
    assert_eq!(prices(&before), earlier);
}

/// A holder renamed in its own tab while its gem's row lies in another:
/// the gem's tab moved no row, and the gem is named by the new name. The
/// third tab's items stand.
#[test]
fn a_holder_renamed_while_its_gem_lies_in_another_tab_names_the_gem_anew() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("t1", "One"), tab("t2", "Two"), tab("t3", "Three")]),
        10,
    );
    let gem = item(
        "g",
        "",
        "Fireball",
        "Gem",
        json!({ "socket": 0, "frameTypeId": "Gem" }),
    );
    let holder = |name: &str, gems: Vec<Value>| {
        item(
            "r",
            name,
            "Two-Stone Ring",
            "Rare",
            json!({ "sockets": [{ "group": 0, "sColour": "R" }], "socketedItems": gems }),
        )
    };
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "One",
        vec![
            holder("Ring r", vec![gem]),
            ring("q", "Rare", json!({ "x": 1 })),
        ],
        20,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![holder("Ring r", Vec::new())],
        30,
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Three",
        vec![ring("u", "Rare", json!({}))],
        31,
    );
    let intent = intent(&s);
    let corpora = acquisition_search::Holder::new();
    let before = held(&corpora, &s, &intent);
    assert_eq!(
        placed_of(&before, "g").2,
        Some(("r".to_string(), Some("Ring r Two-Stone Ring".to_string())))
    );
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t2",
        "Two",
        vec![holder("Bright Coil", Vec::new())],
        40,
    );
    let after = held(&corpora, &s, &intent);
    assert_eq!(
        placed_of(&after, "g"),
        (
            "t1".to_string(),
            None,
            Some((
                "r".to_string(),
                Some("Bright Coil Two-Stone Ring".to_string())
            )),
            Some(20)
        )
    );
    // the corpus given before still names the gem by the name it had
    assert_eq!(
        placed_of(&before, "g").2,
        Some(("r".to_string(), Some("Ring r Two-Stone Ring".to_string())))
    );
    assert_eq!(by_id(&after)["q"], by_id(&before)["q"]);
    assert_eq!(at_tab(&after, "t3"), at_tab(&before, "t3"));
}

/// Three tabs with items and one with none, in pc Standard: `t1` holds
/// `a` and `b`, `t2` holds `c`, `t3` holds `d` and `e`, and `t4` was
/// fetched empty.
fn landing_world(mut s: FactsWriter) -> FactsWriter {
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([
            tab("t1", "One"),
            { "id": "t2", "name": "Two", "type": "PremiumStash", "metadata": { "public": true } },
            tab("t3", "Three"),
            tab("t4", "Four"),
        ]),
        10,
    );
    let rings = |ids: &[&str]| -> Vec<Value> {
        ids.iter()
            .enumerate()
            .map(|(x, id)| ring(id, "Rare", json!({ "x": x })))
            .collect()
    };
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t1",
        "One",
        rings(&["a", "b"]),
        20,
    );
    fetch_tab(&mut s, "pc", "Standard", "t2", "Two", rings(&["c"]), 21);
    fetch_tab(
        &mut s,
        "pc",
        "Standard",
        "t3",
        "Three",
        rings(&["d", "e"]),
        22,
    );
    fetch_tab(&mut s, "pc", "Standard", "t4", "Four", Vec::new(), 23);
    s
}

/// `t1` recorded again in [`landing_world`]: `a` changed, `b` as it was.
fn land(s: &mut FactsWriter) {
    fetch_tab(
        s,
        "pc",
        "Standard",
        "t1",
        "One",
        vec![
            ring("a", "Magic", json!({ "x": 0 })),
            ring("b", "Rare", json!({ "x": 1 })),
        ],
        40,
    );
}

/// Whether each item of `now` at the tab `tab` is `then`'s own, by id.
fn shared(then: &Corpus, now: &Corpus, tab: &str) -> Vec<(String, bool)> {
    now.items()
        .filter(|held| held.place().made().id == tab)
        .map(|held| {
            let id = held.id().to_string();
            let own = then.items().any(|earlier| earlier.is(held));
            (id, own)
        })
        .collect()
}

/// What an advance's split counts: the item rows read, the locations
/// derived, asked of the kept file, carried and priced again.
fn counted(split: &Split) -> (usize, usize, usize, usize, usize) {
    (
        split.rows_read,
        split.locations_derived,
        split.holdings_asked,
        split.holdings_carried,
        split.holdings_repriced,
    )
}

fn priced(intent: &mut Annotations, target: &str, amount: &str) {
    let target: PriceTarget = target.parse().unwrap();
    let price = Buyout::Exact(Price {
        amount: amount.parse().unwrap(),
        currency: "chaos".into(),
    });
    set_buyout(intent, &target, &price, None, &Provenance::via("test")).unwrap();
}

/// A tab landing again and again with texts no earlier landing had: each
/// advance carries the other tabs, until the corpus's tables hold twice
/// what its lineage's last whole load made them hold; the next corpus is
/// then a whole load, every location asked of the kept file and none
/// carried, and the advance after it carries again (the corpus layout's
/// decision 2). Every corpus advanced is the reference's.
#[test]
fn tables_grown_to_twice_a_whole_loads_make_the_next_corpus_whole() {
    let mut s = landing_world(store());
    let intent = intent(&s);
    let pc = Realm::parse("pc").unwrap();
    let mut now = load_with(&s, &intent, Some("pc"));
    let mut whole_at = None;
    for n in 0..60 {
        let text = format!("landing {n} {}", "x".repeat(400));
        fetch_tab(
            &mut s,
            "pc",
            "Standard",
            "t1",
            "One",
            vec![
                ring("a", "Rare", json!({ "x": 0, "descrText": text })),
                ring("b", "Rare", json!({ "x": 1 })),
            ],
            40 + n,
        );
        let mut split = Split::default();
        now = held_to_fresh(
            now.advance_split(&s, &intent, &mut split).unwrap(),
            &s,
            &intent,
        );
        let (_, derived, asked, carried, _) = counted(&split);
        assert_eq!(derived, 1, "landing {n}: {split:?}");
        match whole_at {
            None if carried == 0 => {
                // every tab asked of the kept file, the landed one missing
                assert_eq!(asked, 4, "landing {n}: {split:?}");
                assert!(n > 0, "the first landing made a whole load");
                whole_at = Some(n);
            }
            // the landed tab asked and missed, the other three carried
            None => assert_eq!((asked, carried), (1, 3), "landing {n}: {split:?}"),
            Some(_) => {
                assert_eq!((asked, carried), (1, 3), "landing {n}: {split:?}");
                break;
            }
        }
    }
    assert!(whole_at.is_some(), "no landing made a whole load");
    let fresh = Corpus::derived_fresh(&s, &intent, Some(&pc), Membership::Live).unwrap();
    assert!(now == fresh);
}

/// One tab lands, the kept file emptied first so that a location asked
/// of it is read as rows: the holder's next corpus holds the other tabs'
/// items as the earlier corpus's own and the tab's anew, and the advance
/// reads the tab's rows alone, asks the kept file for it alone and
/// carries the other three, the empty one among them. A price row written
/// then is no location read or asked, and every location priced again; a
/// second intent file at the same revision with another price is priced
/// by its own rows; and a copy of the store at another path shares
/// nothing with the corpus of the first.
#[test]
fn a_landed_tab_is_read_alone_and_every_other_location_is_carried() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = landing_world(store_in(&dir));
    let mut intent = intent(&s);
    let holder = acquisition_search::Holder::new();
    let before = held(&holder, &s, &intent);

    assert!(s.forget_kept().is_ok());
    land(&mut s);
    // held to the reference here and not by `held_to_fresh`, whose second
    // load would find no bytes of what was carried: the kept file was
    // emptied, and a carried location is asked of it for nothing
    let pc = Realm::parse("pc").unwrap();
    let fresh = || Corpus::derived_fresh(&s, &intent, Some(&pc), Membership::Live).unwrap();
    let mut split = Split::default();
    let advanced = before.advance_split(&s, &intent, &mut split).unwrap();
    assert!(advanced == fresh(), "the advance is not the reference's");
    assert_eq!(counted(&split), (2, 1, 1, 3, 0), "{split:?}");
    let through_holder = holder.corpus(&request_in("pc"), &s, &intent).unwrap();
    assert!(
        *through_holder == fresh(),
        "the holder's is not the reference's"
    );
    for now in [&advanced, &*through_holder] {
        for tab in ["t2", "t3"] {
            assert!(
                shared(&before, now, tab).iter().all(|(_, own)| *own),
                "{tab}: {:?}",
                shared(&before, now, tab)
            );
        }
        assert_eq!(
            shared(&before, now, "t1"),
            [("a".to_string(), false), ("b".to_string(), false)]
        );
        assert_eq!(by_id(now)["a"].body().rarity(), Some("Magic"));
    }

    // a load keeps what was carried again, so a load after it reads none
    Corpus::load(&s, &intent, Some(&pc)).unwrap();

    // a price row: nothing asked of the kept file or read, all priced again
    priced(&mut intent, "tab/pc/t2", "4");
    let mut split = Split::default();
    let repriced = held_to_fresh(
        through_holder
            .advance_split(&s, &intent, &mut split)
            .unwrap(),
        &s,
        &intent,
    );
    assert_eq!(counted(&split), (0, 0, 0, 0, 4), "{split:?}");
    assert_eq!(price_text(&repriced, "c").as_deref(), Some("4 chaos"));
    for tab in ["t1", "t2", "t3"] {
        assert!(
            shared(&through_holder, &repriced, tab)
                .iter()
                .all(|(_, own)| !*own),
            "{tab}"
        );
    }

    // another intent file at the same revision, with another price
    let mut other = common::intent(&s);
    priced(&mut other, "tab/pc/t2", "5");
    assert_eq!(other.revision().unwrap(), intent.revision().unwrap());
    let mut split = Split::default();
    let theirs = held_to_fresh(
        repriced.advance_split(&s, &other, &mut split).unwrap(),
        &s,
        &other,
    );
    assert_eq!(counted(&split), (0, 0, 0, 0, 4), "{split:?}");
    assert_eq!(price_text(&theirs, "c").as_deref(), Some("5 chaos"));

    // the same store at another path: another store, read whole
    let dir_b = tempfile::tempdir().unwrap();
    let mut copy = landing_world(store_in(&dir_b));
    land(&mut copy);
    let mut split = Split::default();
    let of_copy = held_to_fresh(
        repriced.advance_split(&copy, &intent, &mut split).unwrap(),
        &copy,
        &intent,
    );
    assert_eq!(counted(&split), (5, 4, 4, 0, 0), "{split:?}");
    assert_ne!(of_copy.basis.store, repriced.basis.store);
    for tab in ["t1", "t2", "t3"] {
        assert!(
            shared(&repriced, &of_copy, tab)
                .iter()
                .all(|(_, own)| !*own),
            "{tab}"
        );
    }
}

/// A page of a tab is fetched on its own, so when it was fetched is its
/// own and not its tab's: an item on the page carries the page's, one in
/// the tab the tab's, and each names the tab it is in.
#[test]
fn a_page_is_fetched_when_its_own_fetch_says_and_not_when_its_tabs_did() {
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([{ "id": "t0", "name": "Maps", "type": "MapStash" }]),
        10,
    );
    s.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t0".into(),
            sub: None,
        },
        &json!({}),
        200,
        &json!({ "stash": { "id": "t0", "name": "Maps", "type": "MapStash",
            "items": [ring("in-tab", "Rare", json!({}))],
            "children": [{ "id": "s0", "name": "Page", "type": "MapStash" }] } }),
        20,
    )
    .unwrap();
    s.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t0".into(),
            sub: Some("s0".into()),
        },
        &json!({}),
        200,
        &json!({ "stash": { "id": "s0", "name": "Page", "type": "MapStash",
            "items": [ring("on-page", "Rare", json!({}))] } }),
        35,
    )
    .unwrap();
    let intent = intent(&s);
    for _ in 0..2 {
        let corpus = load_with(&s, &intent, Some("pc"));
        assert_eq!(
            placed_of(&corpus, "on-page"),
            (
                "s0".to_string(),
                Some(("t0".to_string(), Some("Maps".to_string()))),
                None,
                Some(35)
            )
        );
        assert_eq!(
            placed_of(&corpus, "in-tab"),
            ("t0".to_string(), None, None, Some(20))
        );
    }
}

/// A writer older than the digest leaves a location's digest unsettled:
/// that location has no key, so every load derives it from its rows and
/// keeps nothing of it, and the others are read from what was kept. The
/// next ingest settles it, and it is kept again.
#[test]
fn a_location_whose_digest_is_not_settled_is_derived_at_every_load_and_never_kept() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = world(store_in(&dir));
    let intent = intent(&s);
    assert_eq!(read(&s, &intent), (4, 3));
    let before = kept_rows(&s);
    // the older build's write: a body changed outside the store's ingest
    let older = rusqlite::Connection::open(s.path()).unwrap();
    let body = ring("a", "Rare", json!({ "note": "~price 5 chaos" })).to_string();
    assert_eq!(
        older
            .execute("UPDATE items SET json = ?1 WHERE id = 'a'", [&body])
            .unwrap(),
        1
    );
    drop(older);
    assert!(unsettled(&s));
    for _ in 0..2 {
        assert_eq!(read(&s, &intent), (2, 1));
        assert_eq!(kept_rows(&s), before, "an unsettled location was kept");
    }
    let corpus = load_with(&s, &intent, Some("pc"));
    let a = corpus.items().find(|h| h.id() == "a").unwrap();
    assert_eq!(a.body().note(), Some("~price 5 chaos"));
    // the body edited again, its digest still not settled: a corpus made
    // from the last reads the second body, two absent keys being no key
    let older = rusqlite::Connection::open(s.path()).unwrap();
    let body = ring("a", "Rare", json!({ "note": "~price 6 chaos" })).to_string();
    assert_eq!(
        older
            .execute("UPDATE items SET json = ?1 WHERE id = 'a'", [&body])
            .unwrap(),
        1
    );
    drop(older);
    assert!(unsettled(&s));
    let advanced = held_to_fresh(corpus.advance(&s, &intent).unwrap(), &s, &intent);
    let a = advanced.items().find(|h| h.id() == "a").unwrap();
    assert_eq!(a.body().note(), Some("~price 6 chaos"));
    // an ingest settles every digest in its transaction
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Standard" }]),
        60,
    );
    assert!(!unsettled(&s));
    assert_eq!(read(&s, &intent), (2, 1));
    assert_eq!(read(&s, &intent), (0, 0));
}

/// Bytes that do not read as a location's items, and bytes under a key
/// that is not the location's, are that location's miss: it is derived
/// from its rows, and kept again. A kept file that cannot be opened is
/// every location's miss at every load, and never an error.
#[test]
fn kept_bytes_that_cannot_be_read_and_a_file_that_cannot_be_opened_are_misses() {
    let dir = tempfile::tempdir().unwrap();
    let s = world(store_in(&dir));
    let intent = intent(&s);
    assert_eq!(read(&s, &intent), (4, 3));
    let good = kept_rows(&s);
    let t1 = good.iter().find(|row| row.slot.contains("2:t1")).unwrap();
    let spoiled = [
        // cut short
        Kept {
            value: t1.value[..t1.value.len() / 2].to_vec(),
            ..t1.clone()
        },
        // nothing at all, and what is no item
        Kept {
            value: Vec::new(),
            ..t1.clone()
        },
        Kept {
            value: vec![0xff; 40],
            ..t1.clone()
        },
        // whole, with more after it
        Kept {
            value: [t1.value.as_slice(), &[0]].concat(),
            ..t1.clone()
        },
        // another build's, or another digest's
        Kept {
            key: [t1.key.as_slice(), &[1]].concat(),
            ..t1.clone()
        },
    ];
    for row in spoiled {
        assert!(s.keep(kept::KIND, std::slice::from_ref(&row)));
        assert_eq!(read(&s, &intent), (2, 1), "{row:?}");
        assert_eq!(kept_rows(&s), good, "kept again as it was");
        assert_eq!(read(&s, &intent), (0, 0));
    }

    let facts = s.path().to_path_buf();
    drop(s);
    let file = facts
        .parent()
        .unwrap()
        .join("derived")
        .join(facts.file_name().unwrap());
    assert!(file.is_file());
    for sidecar in ["-wal", "-shm"] {
        let mut name = file.clone().into_os_string();
        name.push(sidecar);
        let _ = std::fs::remove_file(name);
    }
    std::fs::write(
        &file,
        b"no database at all, and longer than one's header: ".repeat(40),
    )
    .unwrap();
    let s = FactsWriter::open(&facts).unwrap();
    for _ in 0..2 {
        assert_eq!(read(&s, &intent), (4, 3));
    }
    let corpus = Corpus::load(&s, &intent, Some(&Realm::parse("pc").unwrap())).unwrap();
    assert_eq!(corpus.items().len(), 4);
}

// ---- generated sequences -----------------------------------------------------------------

const LEAGUES: [&str; 2] = ["Standard", "Hardcore"];
const REALMS: [&str; 2] = ["pc", "xbox"];
const TABS: [&str; 3] = ["t0", "t1", "t2"];
const NAMES: [&str; 2] = ["One", "~price 2 chaos"];
const SUBS: [&str; 2] = ["s0", "s1"];
const CHARACTERS: [&str; 2] = ["c0", "c1"];

/// What a listing says a tab's type is: two types, and one that is no
/// string, which the store holds as none.
fn tab_type(n: usize) -> Value {
    match n {
        0 => json!("PremiumStash"),
        1 => json!("QuadStash"),
        _ => json!(7),
    }
}

/// One step of a generated sequence: an ingest that moves a location's
/// rows or its place, a price written, or a state the kept file is left
/// in.
#[derive(Debug, Clone)]
enum Op {
    /// A league's listing: each tab with a name and a type.
    ListTabs {
        league: usize,
        tabs: Vec<(usize, usize, usize)>,
    },
    /// A tab's fetch, with the substashes it lists.
    FetchTab {
        league: usize,
        tab: usize,
        items: Vec<(usize, u8)>,
        subs: Vec<usize>,
    },
    /// A substash of the first tab, fetched.
    FetchSub {
        league: usize,
        sub: usize,
        items: Vec<(usize, u8)>,
    },
    /// A realm's character listing: each character with its league.
    ListCharacters {
        realm: usize,
        characters: Vec<(usize, Option<usize>)>,
    },
    FetchCharacter {
        realm: usize,
        character: usize,
        items: Vec<(usize, u8)>,
    },
    Rebuild,
    /// The owner prices an item or a tab.
    Price {
        item: Option<usize>,
        amount: u8,
    },
    /// One kept location's bytes or key spoiled.
    Spoil {
        which: usize,
        how: u8,
    },
    /// Everything kept lost: a write that never landed.
    Forget,
}

/// An item of a small pool, in one of four states of its note and cell;
/// the first carries a socketed gem in two.
fn body(i: usize, variant: u8) -> Value {
    let rarity = ["Rare", "Magic", "Normal", "Unique"][usize::from(variant) % 4];
    let mut v = ring(
        &format!("i{i}"),
        rarity,
        json!({ "x": variant, "explicitMods": lines(&[40 + i as i64], i64::from(variant)) }),
    );
    match variant {
        1 => v["note"] = json!(format!("~price {i} chaos")),
        2 => v["note"] = json!(5),
        3 => v["explicitMods"] = json!("no array"),
        _ => {}
    }
    if i == 0 && variant % 2 == 1 {
        v["sockets"] = json!([{ "group": 0, "sColour": "R" }]);
        v["socketedItems"] = json!([item(
            "g0",
            "",
            "Fireball",
            "Gem",
            json!({ "socket": 0, "note": "~b/o 1 divine" })
        )]);
    }
    v
}

/// A fetch's items, each id once.
fn bodies(items: &[(usize, u8)]) -> Vec<Value> {
    let mut seen = std::collections::BTreeSet::new();
    items
        .iter()
        .filter(|(i, _)| seen.insert(*i))
        .map(|(i, v)| body(*i, *v))
        .collect()
}

fn items() -> impl Strategy<Value = Vec<(usize, u8)>> {
    prop::collection::vec((0..5usize, 0..4u8), 0..5)
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        2 => (0..2usize, prop::collection::vec((0..3usize, 0..2usize, 0..3usize), 0..4))
            .prop_map(|(league, tabs)| Op::ListTabs { league, tabs }),
        4 => (0..2usize, 0..3usize, items(), prop::collection::vec(0..2usize, 0..3)).prop_map(
            |(league, tab, items, subs)| Op::FetchTab { league, tab, items, subs }
        ),
        1 => (0..2usize, 0..2usize, items())
            .prop_map(|(league, sub, items)| Op::FetchSub { league, sub, items }),
        2 => (0..2usize, prop::collection::vec((0..2usize, prop::option::of(0..2usize)), 0..3))
            .prop_map(|(realm, characters)| Op::ListCharacters { realm, characters }),
        2 => (0..2usize, 0..2usize, items()).prop_map(|(realm, character, items)| {
            Op::FetchCharacter { realm, character, items }
        }),
        1 => Just(Op::Rebuild),
        2 => (prop::option::of(0..5usize), 1..4u8).prop_map(|(item, amount)| Op::Price { item, amount }),
        3 => (0..8usize, 0..5u8).prop_map(|(which, how)| Op::Spoil { which, how }),
        1 => Just(Op::Forget),
    ]
}

fn apply(s: &mut FactsWriter, intent: &mut Annotations, op: &Op, at: i64) {
    let stash = |league: usize, id: &str, sub: Option<&str>| Endpoint::Stash {
        realm: "pc".into(),
        league: LEAGUES[league].into(),
        id: id.into(),
        sub: sub.map(str::to_string),
    };
    match op {
        Op::ListTabs { league, tabs } => {
            let mut seen = std::collections::BTreeSet::new();
            let entries: Vec<Value> = tabs
                .iter()
                .filter(|(t, _, _)| seen.insert(*t))
                .enumerate()
                .map(|(i, (t, name, kind))| {
                    json!({ "id": TABS[*t], "name": NAMES[*name],
                            "type": tab_type(*kind), "index": i })
                })
                .collect();
            list_tabs(s, "pc", LEAGUES[*league], json!(entries), at);
        }
        Op::FetchTab {
            league,
            tab,
            items,
            subs,
        } => {
            let mut seen = std::collections::BTreeSet::new();
            let children: Vec<Value> = subs
                .iter()
                .filter(|s| seen.insert(**s))
                .map(|s| json!({ "id": SUBS[*s], "name": SUBS[*s], "type": "UniqueStash" }))
                .collect();
            s.record(
                &stash(*league, TABS[*tab], None),
                &json!({}),
                200,
                &json!({ "stash": { "id": TABS[*tab], "name": TABS[*tab], "type": "UniqueStash",
                                    "items": bodies(items), "children": children } }),
                at,
            )
            .unwrap();
        }
        Op::FetchSub { league, sub, items } => {
            s.record(
                &stash(*league, TABS[0], Some(SUBS[*sub])),
                &json!({}),
                200,
                &json!({ "stash": { "id": SUBS[*sub], "name": SUBS[*sub], "type": "UniqueStash",
                                    "items": bodies(items) } }),
                at,
            )
            .unwrap();
        }
        Op::ListCharacters { realm, characters } => {
            let mut seen = std::collections::BTreeSet::new();
            let entries: Vec<Value> = characters
                .iter()
                .filter(|(c, _)| seen.insert(*c))
                .map(|(c, league)| {
                    json!({ "id": CHARACTERS[*c], "name": CHARACTERS[*c],
                            "league": league.map(|l| LEAGUES[l]) })
                })
                .collect();
            list_characters(s, REALMS[*realm], json!(entries), at);
        }
        Op::FetchCharacter {
            realm,
            character,
            items,
        } => {
            let name = CHARACTERS[*character];
            fetch_character(
                s,
                REALMS[*realm],
                json!({ "id": name, "name": name, "league": "Standard", "inventory": bodies(items) }),
                at,
            );
        }
        Op::Rebuild => {
            s.rebuild().unwrap();
        }
        Op::Price { item, amount } => {
            let target: PriceTarget = match item {
                Some(i) => format!("item/i{i}"),
                None => "character/c0".to_string(),
            }
            .parse()
            .unwrap();
            let price = Buyout::Exact(Price {
                amount: amount.to_string().parse().unwrap(),
                currency: "chaos".into(),
            });
            let via = Provenance::via("test");
            // a row that stands is replaced at the revision it stands
            // at; the write lands either way, or the step is no price
            // written
            match set_buyout(intent, &target, &price, None, &via) {
                Ok(_) => {}
                Err(PriceWriteError::Store(AnnotationError::Conflict { current: Some(row) })) => {
                    set_buyout(intent, &target, &price, Some(row.revision), &via).unwrap();
                }
                Err(e) => panic!("the price was not written: {e}"),
            }
        }
        Op::Spoil { which, how } => {
            let rows = kept_rows(s);
            if rows.is_empty() {
                return;
            }
            let row = &rows[which % rows.len()];
            let spoiled = match how {
                0 => Kept {
                    value: row.value[..row.value.len() / 2].to_vec(),
                    ..row.clone()
                },
                1 => Kept {
                    value: Vec::new(),
                    ..row.clone()
                },
                2 => Kept {
                    value: vec![0xff; 9],
                    ..row.clone()
                },
                3 => Kept {
                    key: [row.key.as_slice(), &[1]].concat(),
                    ..row.clone()
                },
                // another location's bytes, under that location's key:
                // the key is not this one's
                _ => Kept {
                    slot: row.slot.clone(),
                    ..rows[(which + 1) % rows.len()].clone()
                },
            };
            // the same bytes kept again are no spoiling
            if spoiled != *row {
                assert!(s.keep(kept::KIND, &[spoiled]));
            }
        }
        Op::Forget => {
            assert!(s.forget_kept().is_ok());
        }
    }
}

/// Every realm and every membership loaded, each held to the reference
/// (`held_to_fresh`: the load, a second and what is kept of each), and a
/// refusal to the reference's; and each realm's live corpus made from the
/// one `held` keeps for it from the last read, held so too and kept in
/// its place.
fn read_every_way(
    s: &Store,
    intent: &Annotations,
    held: &mut std::collections::BTreeMap<&'static str, Corpus>,
) {
    for realm in ["pc", "xbox", "all"] {
        for membership in [Membership::Live, Membership::All, Membership::Removed] {
            let of = Realm::parse(realm).unwrap();
            match Corpus::load_of(s, intent, Some(&of), membership) {
                Ok(corpus) => {
                    held_to_fresh(corpus, s, intent);
                }
                Err(e) => {
                    refused_as_fresh(e, s, intent, Some(realm), membership);
                }
            }
        }
        let next = match held.get(realm) {
            Some(earlier) => earlier.advance(s, intent),
            None => Corpus::load(s, intent, Some(&Realm::parse(realm).unwrap())),
        };
        match next {
            Ok(next) => {
                held.insert(realm, held_to_fresh(next, s, intent));
            }
            Err(e) => {
                refused_as_fresh(e, s, intent, Some(realm), Membership::Live);
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 96, ..ProptestConfig::default() })]

    /// Over generated sequences of ingests (a fetch the same, changed,
    /// shorter, longer or empty, one that takes an item another location
    /// held, a substash's; a listing that retires, revives, renames or
    /// retypes a tab, or moves a character's league or realm; `rebuild`),
    /// of prices written, and of what a kept file can be left holding (a
    /// location's bytes cut short, emptied or no items at all, its key
    /// another's, everything lost), a reader that loads after every step
    /// and one that loads only after some both hold the reference, in
    /// every realm and under every membership; and so does a live corpus
    /// of each realm made from the last one read, as a holder makes it.
    #[test]
    fn every_load_over_a_moving_store_is_the_reference_whatever_was_kept(
        ops in prop::collection::vec((op(), any::<bool>()), 1..12),
        every in any::<bool>(),
    ) {
        let mut s = store();
        let mut intent = intent(&s);
        let mut held = std::collections::BTreeMap::new();
        for (n, (op, here)) in ops.iter().enumerate() {
            apply(&mut s, &mut intent, op, 100 + n as i64);
            if every || *here {
                read_every_way(&s, &intent, &mut held);
            }
        }
        read_every_way(&s, &intent, &mut held);
    }
}

/// The worlds more than one test file loads (`common::worked`, in memory
/// and in a file, and `common::orders`), each held whole, once: its live
/// load and its load under `all` to the reference in full
/// (`held_to_fresh`), and over the live one the worked query and the
/// query of everything to the answer read afresh. Any other load of a
/// hand-written world, one a file's own tests share among them, is held
/// only where a test calls `held_to_fresh`, itself or through a helper
/// (`common::all_of`; C98).
#[test]
fn each_world_test_files_share_is_held_whole_once() {
    let dir = tempfile::tempdir().unwrap();
    for world in [worked(), worked_in(&dir), orders()] {
        let intent = intent(&world);
        let live = generated::held_whole(load_with(&world, &intent, Some("pc")), &world, &intent);
        for query in [WORKED, ""] {
            ask(&live, query).unwrap();
        }
        all_of(&world);
    }
}
