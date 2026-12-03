//! The kept form's oracle (`kept.rs`, `acquisition_store::derived`): a
//! load through what an earlier reader kept is the load that derives
//! every row, and reads of the store only the rows of the locations
//! whose key moved. Every corpus any test loads is held to the reference
//! where it is loaded (`common::held_to_fresh`: first, second and
//! reopened); what stands here is what no other test's world reaches —
//! the rows a load is handed, the states a kept file can be left in, and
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
use acquisition_store::{AnnotationError, Annotations, Endpoint, Provenance, Store};
use common::*;
use proptest::prelude::*;
use serde_json::{Value, json};

/// A live pc load with its split, held to the reference.
fn split(s: &Store, intent: &Annotations) -> Split {
    let mut split = Split::default();
    let realm = Realm::parse("pc").unwrap();
    let corpus = Corpus::load_split(s, intent, Some(&realm), Membership::Live, &mut split).unwrap();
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
fn world(mut s: Store) -> Store {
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
    let a = corpus
        .items()
        .iter()
        .find(|h| h.item.facts.id == "a")
        .unwrap();
    assert_eq!(
        (a.place.name.as_deref(), a.place.tab_type.as_deref()),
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
/// key, and the items are derived again in the league it is in.
#[test]
fn a_character_listed_into_another_league_is_derived_again() {
    let mut s = world(store());
    let intent = intent(&s);
    assert_eq!(read(&s, &intent), (4, 3));
    list_characters(
        &mut s,
        "pc",
        json!([{ "id": "c1", "name": "Mover", "league": "Hardcore" }]),
        40,
    );
    assert_eq!(read(&s, &intent), (1, 1));
    let corpus = load_with(&s, &intent, Some("pc"));
    let worn = corpus
        .items()
        .iter()
        .find(|h| h.item.facts.id == "worn")
        .unwrap();
    assert_eq!(worn.item.facts.league.as_deref(), Some("Hardcore"));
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
        .iter()
        .find(|h| h.item.facts.id == id)
        .unwrap_or_else(|| panic!("no item {id}"));
    let named = |n: &acquisition_search::corpus::Named| (n.id.clone(), n.name.clone());
    (
        held.place.id.clone(),
        held.place.parent.as_ref().map(named),
        held.place.socketed_in.as_ref().map(named),
        held.place.fetched_at,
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
    assert_eq!(read(&s, &intent), (0, 0));
    expect(&load_with(&s, &intent, Some("pc")));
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
    let a = corpus
        .items()
        .iter()
        .find(|h| h.item.facts.id == "a")
        .unwrap();
    assert_eq!(a.item.note.as_deref(), Some("~price 5 chaos"));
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
    let s = Store::open(&facts).unwrap();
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

fn apply(s: &mut Store, intent: &mut Annotations, op: &Op, at: i64) {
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
            assert!(s.forget_kept());
        }
    }
}

/// Every realm and every membership loaded, each held to the reference
/// (`held_to_fresh`: the load, a second and what is kept of each), and a
/// refusal to the reference's.
fn read_every_way(s: &Store, intent: &Annotations) {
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
    /// every realm and under every membership.
    #[test]
    fn every_load_over_a_moving_store_is_the_reference_whatever_was_kept(
        ops in prop::collection::vec((op(), any::<bool>()), 1..12),
        every in any::<bool>(),
    ) {
        let mut s = store();
        let mut intent = intent(&s);
        for (n, (op, here)) in ops.iter().enumerate() {
            apply(&mut s, &mut intent, op, 100 + n as i64);
            if every || *here {
                read_every_way(&s, &intent);
            }
        }
        read_every_way(&s, &intent);
    }
}
