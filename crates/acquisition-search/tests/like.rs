//! The query an item gives (`like.rs`): asked unchanged it finds the item
//! it was made from, over the mock daemon's items, the worlds of both
//! realms and the generated bodies; and the query of one item of each kind,
//! as one golden.

use std::collections::BTreeMap;

use acquisition_search::answer::{Rows, Shape};
use acquisition_search::{Corpus, Realm, Request, parse, print};
use acquisition_store::{FactsWriter, Store};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::cases::Held;
use crate::common::generated::{self, config, holed};
use crate::common::{
    answered, as_json, fetch_character, fetch_tab, ids, item, list_characters, list_tabs, load,
    show, store, tab,
};
use crate::panel::{MOCK_ITEMS, golden};

/// The mock daemon's items the golden shows, by id.
const UNIQUE: &str = "21abf69498b2822dca121f574d5edeb1e5094585835d141aa0a9804c93150033";
const RARE: &str = "51e6c1055b1d94f8c53921012d459ec5d2f4e353f674f4b03192c79375c4c682";
const GEM: &str = "e7faac8c5a32ed515872d051c1943d02366126bd8bc959ee1aae80a4e26d84bb";
const CURRENCY: &str = "19ae55aa95f410a20763547ba18f36841612ac41c13ffe3e28e92e9d8de03567";
const MAP: &str = "3c7ca2f1050c2cf5245df59b525c84f267e7ea3e363eeec45ac5fa4723033d6b";
const JEWEL: &str = "c52162ffb438d0c790709f2c116ca853509c6adacb4757dbeed847d9f9c7b2a1";

/// What `show` gives of item `id`: its query's request and what it left
/// out, or none.
fn given(s: &Store, id: &str) -> Option<(Request, usize)> {
    let more = show(s, id, false).unwrap().more_like_this?;
    Some((more.request, more.left_out))
}

fn text(request: &Request) -> &str {
    request.query.text.as_deref().expect("the query's text")
}

/// The query of `id` parses and prints back the same, and asked as given
/// over `corpus`, every match listed, it finds the item.
fn finds_its_item(corpus: &Corpus, request: &Request, id: &str) {
    let query = text(request);
    assert_eq!(print(&parse(query).unwrap()), query, "{id}");
    let mut request = request.clone();
    request.view = Shape::Rows(Rows {
        limit: Some(corpus.items().len()),
        ..Default::default()
    })
    .into();
    let found = as_json(&answered(corpus, &request).unwrap_or_else(|e| panic!("{id}: {e}")));
    assert!(
        ids(&found).iter().any(|found| found == id),
        "{id}: {query}\n{found}"
    );
}

/// Items of the kinds the mock daemon's lack.
fn kinds() -> Vec<Value> {
    let body = |id: &str, name: &str, base: &str, rarity: &str, more: Value| {
        item(id, name, base, rarity, more)
    };
    vec![
        body(
            "two-alike",
            "Rune Coil",
            "Two-Stone Ring",
            "Rare",
            json!({
            "implicitMods": ["+20 to maximum Life"],
            "explicitMods": ["+75 to maximum Life", "+20 to maximum Life", "+20 to maximum Life", "-30% to Fire Resistance"] }),
        ),
        body(
            "ranged",
            "Storm Song",
            "Imperial Claw",
            "Rare",
            json!({
            "explicitMods": ["Adds 11 to 20 Physical Damage", "Adds 1.25 to 2.5 Fire Damage"] }),
        ),
        body(
            "veiled",
            "Veil Knot",
            "Coral Ring",
            "Rare",
            json!({
            "veiled": true, "explicitMods": ["+50 to maximum Life"],
            "veiledMods": [{ "description": "Veiled Suffix", "image": "Suffix01", "flags": { "veiled": true } }] }),
        ),
        body(
            "rows",
            "Alpha's Howl",
            "Sinner Tricorne",
            "Unique",
            json!({
            "explicitMods": ["Adds 1 to 2 Fire Damage\nto Attacks", "Cannot be Frozen"] }),
        ),
        body(
            "several",
            "Doom Loop",
            "Two-Stone Ring",
            "Rare",
            json!({
            "explicitMods": ["Has 3 of 5 parts and 7 more", "Adds 16 to 22 Fire Damage and 16 to 22 Cold Damage"] }),
        ),
        body(
            "flask",
            "",
            "Granite Flask",
            "Magic",
            json!({
            "typeLine": "Chemist's Granite Flask of Armour",
            "utilityMods": ["+1500 to Armour"], "explicitMods": ["25% reduced Charges per use"] }),
        ),
        body(
            "unidentified",
            "",
            "Onyx Amulet",
            "Unique",
            json!({ "identified": false }),
        ),
        // a number past what the search reads leaves its line unbounded, and
        // a source its language has no word for leaves the line out
        body(
            "unread",
            "Dire Turn",
            "Iron Ring",
            "Rare",
            json!({
            "explicitMods": ["+12345678901234 to Strength", "+20 to maximum Mana"],
            "omenMods": ["A line of a source not known"] }),
        ),
    ]
}

/// The mock daemon's items and [`kinds`], in one tab each, and their ids,
/// a socketed item's among them.
fn mock() -> (FactsWriter, Vec<String>) {
    let fixture: BTreeMap<String, Vec<Value>> = serde_json::from_str(MOCK_ITEMS).unwrap();
    let mut s = store();
    list_tabs(
        &mut s,
        "pc",
        "Standard",
        json!([tab("mock", "Mock"), tab("kinds", "Kinds")]),
        2,
    );
    let mock: Vec<Value> = fixture.into_values().flatten().collect();
    let kinds = kinds();
    let ids = mock
        .iter()
        .chain(&kinds)
        .flat_map(|body| {
            std::iter::once(body).chain(body["socketedItems"].as_array().into_iter().flatten())
        })
        .map(|body| body["id"].as_str().unwrap().to_string())
        .collect();
    fetch_tab(&mut s, "pc", "Standard", "mock", "Mock", mock, 3);
    fetch_tab(&mut s, "pc", "Standard", "kinds", "Kinds", kinds, 4);
    (s, ids)
}

/// Every id `corpus` holds.
fn every_id(corpus: &Corpus) -> Vec<String> {
    corpus.items().map(|held| held.id().to_string()).collect()
}

#[test]
fn an_items_query_finds_the_item_it_was_made_from() {
    let (s, listed) = mock();
    let corpus = load(&s, Some("pc"));
    let mut held = every_id(&corpus);
    let mut listed = listed;
    held.sort();
    listed.sort();
    assert_eq!(held, listed);
    let mut asked = vec![(s, "pc"), (poe2_sceptre(), "poe2")];
    for (world, realm) in [
        ("acceptance", "pc"),
        ("leveling", "pc"),
        ("covens", "pc"),
        ("poe2", "poe2"),
    ] {
        asked.push((Held::of(world).store, realm));
    }
    for (s, realm) in &asked {
        let corpus = load(s, Some(realm));
        for id in every_id(&corpus) {
            let (request, _) = given(s, &id).unwrap_or_else(|| panic!("{id} gives no query"));
            assert_eq!(request.scope.realm, Some(Realm::One(realm.to_string())));
            finds_its_item(&corpus, &request, &id);
        }
    }
}

/// A PoE2 character's sceptre, its lines marked up as GGG's bodies mark
/// them.
fn poe2_sceptre() -> FactsWriter {
    let mut s = store();
    let sceptre = item(
        "sceptre",
        "Dusk Song",
        "Rattling Sceptre",
        "Rare",
        json!({ "realm": "poe2",
            "runeMods": ["+12% to [Resistances|Fire Resistance]"],
            "explicitMods": ["+31 to [Spirit|Spirit]", "Allies in your Presence deal 4 to 7 added [Attack] Fire Damage"] }),
    );
    let of = json!({ "id": "w1", "name": "Marauder", "realm": "poe2", "league": "Standard" });
    list_characters(&mut s, "poe2", json!([of]), 2);
    let mut whole = of;
    whole["equipment"] = json!([sceptre]);
    fetch_character(&mut s, "poe2", whole, 3);
    s
}

/// An item of each kind, its query as printed.
#[test]
fn the_query_of_one_item_of_each_kind() {
    let (s, _) = mock();
    let poe2 = poe2_sceptre();
    let mut out = String::new();
    for (kind, s, id) in [
        ("a unique", &s, UNIQUE),
        ("a unique not identified", &s, "unidentified"),
        ("a rare", &s, RARE),
        ("ranged lines", &s, "ranged"),
        ("lines of one template, two of them equal", &s, "two-alike"),
        ("a veiled line", &s, "veiled"),
        ("a line over two rows", &s, "rows"),
        ("lines of several numbers", &s, "several"),
        ("a gem", &s, GEM),
        ("a currency", &s, CURRENCY),
        ("a map", &s, MAP),
        ("a jewel", &s, JEWEL),
        ("a flask", &s, "flask"),
        (
            "a number unread, and a source the search has no word for",
            &s,
            "unread",
        ),
        ("a PoE2 item", &poe2, "sceptre"),
    ] {
        let (request, left_out) = given(s, id).unwrap_or_else(|| panic!("{id} gives no query"));
        out.push_str(&format!("== {kind}\n{}\n", text(&request)));
        if left_out > 0 {
            out.push_str(&format!("left out: {left_out}\n"));
        }
        out.push('\n');
    }
    golden(file!(), "each_kind", &out);
}

/// An item whose base cannot be read, with no line, gives no query.
#[test]
fn an_item_nothing_can_be_asked_of_gives_no_query() {
    let mut s = store();
    list_tabs(&mut s, "pc", "Standard", json!([tab("t", "T")]), 2);
    let bare = json!({ "id": "bare", "name": "A name", "typeLine": "Thing", "baseType": 5,
        "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "x": 0, "y": 0 });
    fetch_tab(&mut s, "pc", "Standard", "t", "T", vec![bare], 3);
    assert!(given(&s, "bare").is_none());
}

proptest! {
    #![proptest_config(config(24, 200))]

    /// Over generated bodies, what cannot be read among them: whatever
    /// query an item gives finds the item.
    #[test]
    fn a_generated_items_query_finds_it(bodies in proptest::collection::vec(holed(), 1..5)) {
        let (s, corpus, _) = generated::fixture_with_store(bodies.iter().map(|b| b.json()).collect());
        for id in every_id(&corpus) {
            if let Some((request, _)) = given(&s, &id) {
                finds_its_item(&corpus, &request, &id);
            }
        }
    }
}
