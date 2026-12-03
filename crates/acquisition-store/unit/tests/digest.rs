use super::*;
use crate::{Endpoint, Store};
use proptest::prelude::*;
use rusqlite::types::Value as Sql;
use serde_json::{Value, json};

/// The test's own digest of one location's rows, by the module doc's
/// words and none of its code: the column names, then each row's fields,
/// each as a type tag, a length and its bytes.
fn own_digest(names: &[String], rows: &[&Vec<Sql>]) -> String {
    use sha2::Digest as _;
    let mut h = sha2::Sha256::new();
    let mut put = |tag: u8, bytes: &[u8]| {
        h.update([tag]);
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(bytes);
    };
    put(3, b"acquisition location items digest");
    for name in names {
        put(3, name.as_bytes());
    }
    for row in rows {
        for v in row.iter() {
            match v {
                Sql::Null => put(0, &[]),
                Sql::Integer(i) => put(1, &i.to_le_bytes()),
                Sql::Real(f) => put(2, &f.to_bits().to_le_bytes()),
                Sql::Text(t) => put(3, t.as_bytes()),
                Sql::Blob(b) => put(4, b),
            }
        }
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Every location the file holds, tabs then characters, as `kind/realm/
/// league/id`, with the digest it stores and the test's own: every item
/// row read whole (`SELECT *`), the columns `PRAGMA table_info` names but
/// `removed_at`, and a location's rows picked out in Rust: live, of its
/// kind and realm, a tab's of its league, at its id, sorted by id.
pub(crate) fn digests(conn: &rusqlite::Connection) -> Vec<(String, Option<String>, String)> {
    let names: Vec<String> = {
        let mut stmt = conn
            .prepare("SELECT name FROM pragma_table_info('items')")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let at = |name: &str| names.iter().position(|n| n == name).unwrap();
    let rows: Vec<Vec<Sql>> = {
        let mut stmt = conn.prepare("SELECT * FROM items").unwrap();
        let n = stmt.column_count();
        stmt.query_map([], |r| (0..n).map(|i| r.get::<_, Sql>(i)).collect())
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let removed = at("removed_at");
    let hashed: Vec<String> = names
        .iter()
        .filter(|n| *n != "removed_at")
        .cloned()
        .collect();
    let text = |v: &Sql| match v {
        Sql::Text(t) => Some(t.clone()),
        _ => None,
    };
    let of = |kind: &str, realm: &str, league: Option<&str>, id: &str| -> String {
        let mut picked: Vec<Vec<Sql>> = rows
            .iter()
            .filter(|r| {
                r[removed] == Sql::Null
                    && text(&r[at("location_kind")]).as_deref() == Some(kind)
                    && text(&r[at("realm")]).as_deref() == Some(realm)
                    && text(&r[at("location_id")]).as_deref() == Some(id)
                    && league.is_none_or(|l| text(&r[at("league")]).as_deref() == Some(l))
            })
            .map(|r| {
                r.iter()
                    .enumerate()
                    .filter(|(i, _)| *i != removed)
                    .map(|(_, v)| v.clone())
                    .collect()
            })
            .collect();
        picked.sort_by_key(|r| text(&r[0]).unwrap());
        own_digest(&hashed, &picked.iter().collect::<Vec<_>>())
    };
    let mut out = Vec::new();
    let mut tabs = conn
        .prepare("SELECT realm, league, id, items_digest FROM tabs ORDER BY realm, league, id")
        .unwrap();
    let tabs: Vec<(String, String, String, Option<String>)> = tabs
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for (realm, league, id, stored) in tabs {
        let own = of("stash", &realm, Some(&league), &id);
        out.push((format!("stash/{realm}/{league}/{id}"), stored, own));
    }
    let mut characters = conn
        .prepare("SELECT realm, id, items_digest FROM characters ORDER BY id")
        .unwrap();
    let characters: Vec<(String, String, Option<String>)> = characters
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    for (realm, id, stored) in characters {
        let own = of("character", &realm, None, &id);
        out.push((format!("character/{realm}/{id}"), stored, own));
    }
    out
}

/// Every location's stored digest is settled and is the test's own.
pub(crate) fn assert_settled(conn: &rusqlite::Connection) {
    for (at, stored, own) in digests(conn) {
        assert_eq!(stored.as_deref(), Some(own.as_str()), "{at}");
    }
}

/// The digest `conn` stores for one location, by its `kind/realm/league/id`.
fn stored(conn: &rusqlite::Connection, location: &str) -> Option<String> {
    digests(conn)
        .into_iter()
        .find(|(at, _, _)| at == location)
        .unwrap_or_else(|| panic!("no location {location}"))
        .1
}

/// The hashed columns are every column of `items` but `removed_at`, in
/// the table's order: a column added to the table and not to the list
/// fails here.
#[test]
fn the_digest_hashes_every_column_of_items_but_removed_at() {
    let s = Store::open_memory().unwrap();
    let mut names: Vec<String> = {
        let mut stmt = s
            .conn
            .prepare("SELECT name FROM pragma_table_info('items')")
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    names.retain(|n| n != "removed_at");
    assert_eq!(names, COLUMNS);
}

fn listing(tabs: &[&str]) -> Value {
    json!({ "stashes": tabs.iter().enumerate()
        .map(|(i, id)| json!({ "id": id, "name": id, "type": "PremiumStash", "index": i }))
        .collect::<Vec<_>>() })
}

fn fetch(s: &mut Store, league: &str, id: &str, items: Vec<Value>, at: i64) {
    s.record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: league.into(),
            id: id.into(),
            sub: None,
        },
        &json!({ "league": league }),
        200,
        &json!({ "stash": { "id": id, "name": id, "type": "PremiumStash", "items": items } }),
        at,
    )
    .unwrap();
}

fn item(id: &str) -> Value {
    json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 })
}

/// A small account: two tabs and a character, each holding an item.
fn small() -> Store {
    let mut s = Store::open_memory().unwrap();
    s.record(
        &Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        &json!({}),
        200,
        &listing(&["t1", "t2"]),
        10,
    )
    .unwrap();
    fetch(&mut s, "Standard", "t1", vec![item("i1")], 11);
    fetch(&mut s, "Standard", "t2", vec![item("i2")], 12);
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c1", "name": "Exile", "league": "Standard" } ] }),
        13,
    )
    .unwrap();
    s.record(
        &Endpoint::Character {
            realm: "pc".into(),
            name: "Exile".into(),
        },
        &json!({}),
        200,
        &json!({ "character": { "id": "c1", "name": "Exile", "league": "Standard", "inventory": [ item("i3") ] } }),
        14,
    )
    .unwrap();
    assert_settled(&s.conn);
    s
}

const T1: &str = "stash/pc/Standard/t1";
const T2: &str = "stash/pc/Standard/t2";
const C1: &str = "character/pc/c1";

/// A write by plain SQL, outside `record`, nulls the digest of every
/// location its row leaves or reaches and of none else; a location's own
/// coordinate or retirement moved nulls its own; a column restated as it
/// was, and the settling update itself, null nothing. `settle` then
/// brings each back to the test's own.
#[test]
fn a_row_written_outside_record_leaves_its_locations_digest_null() {
    let s = small();
    let nulls = |s: &Store| -> Vec<String> {
        digests(&s.conn)
            .into_iter()
            .filter(|(_, stored, _)| stored.is_none())
            .map(|(at, _, _)| at)
            .collect()
    };
    let by_hand = |sql: &str, nulled: &[&str]| {
        s.conn.execute_batch(sql).unwrap();
        assert_eq!(nulls(&s), nulled, "{sql}");
        settle(&s.conn).unwrap();
        assert_settled(&s.conn);
    };
    let before = stored(&s.conn, T1);
    by_hand("UPDATE items SET name = 'by hand' WHERE id = 'i1'", &[T1]);
    assert_ne!(
        stored(&s.conn, T1),
        before,
        "the row moved, so the digest did"
    );
    by_hand(
        "UPDATE items SET location_id = 't2' WHERE id = 'i1'",
        &[T1, T2],
    );
    by_hand(
        "INSERT INTO items (id, realm, league, location_kind, location_id, json, first_seen, last_seen)
         VALUES ('i4', 'pc', 'Standard', 'character', 'c1', '{}', 1, 1)",
        &[C1],
    );
    by_hand("DELETE FROM items WHERE id = 'i3'", &[C1]);
    by_hand("UPDATE items SET removed_at = 20 WHERE id = 'i2'", &[T2]);
    by_hand("UPDATE tabs SET removed_at = 20 WHERE id = 't2'", &[T2]);
    by_hand("UPDATE characters SET league = 'Hardcore'", &[C1]);
    by_hand(
        "UPDATE characters SET realm = 'xbox'",
        &["character/xbox/c1"],
    );
    // restated as they were, and a listing's own columns: nothing
    by_hand(
        "UPDATE tabs SET realm = realm, league = league, id = id, removed_at = removed_at,
                         name = 'renamed', listed_at = 99, fetched_at = NULL",
        &[],
    );
    by_hand(
        "UPDATE characters SET realm = realm, league = league, removed_at = removed_at, name = 'Other'",
        &[],
    );
    // the settling update fires nothing: a digest written by hand stands
    s.conn
        .execute(
            "UPDATE tabs SET items_digest = 'by hand' WHERE id = 't1'",
            [],
        )
        .unwrap();
    assert!(nulls(&s).is_empty());
    assert_eq!(stored(&s.conn, T1).as_deref(), Some("by hand"));
}

/// The digest of literal rows through the module's own hashing.
fn digest_of(rows: &[Vec<Sql>]) -> String {
    let s = Store::open_memory().unwrap();
    let one = format!(
        "SELECT {}",
        (1..=COLUMNS.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    match rows {
        [] => of_rows(&s.conn, "SELECT * FROM (SELECT 1) WHERE 0", []).unwrap(),
        [row] => of_rows(&s.conn, &one, rusqlite::params_from_iter(row.iter())).unwrap(),
        _ => unreachable!(),
    }
}

/// A row of every column null but its id, then `fields` set.
fn row(fields: &[(&str, Sql)]) -> Vec<Sql> {
    COLUMNS
        .iter()
        .map(|c| match fields.iter().find(|(f, _)| f == c) {
            Some((_, v)) => v.clone(),
            None if *c == "id" => Sql::Text("i1".into()),
            None => Sql::Null,
        })
        .collect()
}

/// Two locations' rows that differ only in which field holds a text, in
/// where one text ends and the next begins, in a null against an empty
/// text, or in a value's type, have different digests; no rows is a
/// digest of its own, and the stream is the test's own reading of it.
#[test]
fn rows_that_differ_only_in_where_a_text_sits_or_a_null_have_different_digests() {
    let text = |t: &str| Sql::Text(t.into());
    let pairs = [
        (
            row(&[("name", text("x"))]),
            row(&[("type_line", text("x"))]),
        ),
        (
            row(&[("name", text("ab")), ("type_line", text(""))]),
            row(&[("name", text("a")), ("type_line", text("b"))]),
        ),
        (row(&[("rarity", Sql::Null)]), row(&[("rarity", text(""))])),
        (
            row(&[("stack_size", Sql::Integer(1))]),
            row(&[("stack_size", text("1"))]),
        ),
        (row(&[("note", Sql::Null)]), row(&[("note", text(""))])),
    ];
    for (a, b) in &pairs {
        let (da, db) = (
            digest_of(std::slice::from_ref(a)),
            digest_of(std::slice::from_ref(b)),
        );
        assert_ne!(da, db, "{a:?} and {b:?}");
        let names: Vec<String> = COLUMNS.iter().map(|c| c.to_string()).collect();
        assert_eq!(da, own_digest(&names, &[a]));
    }
    assert_ne!(digest_of(&[]), digest_of(&[row(&[])]));
    // And in a store: one location whose row's null became an empty
    // text, by hand, settles to another digest.
    let s = small();
    let null = stored(&s.conn, T1);
    s.conn
        .execute("UPDATE items SET rarity = '' WHERE id = 'i1'", [])
        .unwrap();
    settle(&s.conn).unwrap();
    assert_ne!(stored(&s.conn, T1), null);
    assert_settled(&s.conn);
}

const LEAGUES: [&str; 2] = ["Standard", "Hardcore"];
const REALMS: [&str; 2] = ["pc", "xbox"];
const TABS: [&str; 3] = ["t0", "t1", "t2"];
const NAMES: [&str; 2] = ["One", "Two"];
const SUBS: [&str; 2] = ["s0", "s1"];
const CHARACTERS: [&str; 2] = ["c0", "c1"];

/// One step of a generated sequence: the ingests a location's rows and
/// place move by.
#[derive(Debug, Clone)]
enum Op {
    /// A league's tab listing: the tabs it names, each with a name.
    ListTabs {
        league: usize,
        tabs: Vec<(usize, usize)>,
    },
    /// A tab's fetch, with the substash stubs it lists.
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
}

/// An item of a small pool, in one of four states: its note none, a
/// price, a number, an object; the first carries a socketed gem in two.
fn body(i: usize, variant: u8) -> Value {
    let mut v = json!({ "id": format!("i{i}"), "name": "", "typeLine": format!("Thing {i}"),
                        "baseType": "Thing", "x": variant, "y": 0, "inventoryId": "Stash1" });
    match variant {
        1 => v["note"] = json!(format!("~price {i} chaos")),
        2 => v["note"] = json!(5),
        3 => v["note"] = json!({ "x": [1] }),
        _ => {}
    }
    if i == 0 && variant % 2 == 1 {
        v["socketedItems"] = json!([{ "id": "g0", "typeLine": "Gem", "note": "~b/o 1 divine" }]);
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
        1 => (0..2usize, prop::collection::vec((0..3usize, 0..2usize), 0..4))
            .prop_map(|(league, tabs)| Op::ListTabs { league, tabs }),
        3 => (0..2usize, 0..3usize, items(), prop::collection::vec(0..2usize, 0..3)).prop_map(
            |(league, tab, items, subs)| Op::FetchTab {
                league,
                tab,
                items,
                subs
            }
        ),
        1 => (0..2usize, 0..2usize, items()).prop_map(|(league, sub, items)| Op::FetchSub {
            league,
            sub,
            items
        }),
        1 => (
            0..2usize,
            prop::collection::vec((0..2usize, prop::option::of(0..2usize)), 0..3)
        )
            .prop_map(|(realm, characters)| Op::ListCharacters { realm, characters }),
        2 => (0..2usize, 0..2usize, items()).prop_map(|(realm, character, items)| {
            Op::FetchCharacter {
                realm,
                character,
                items,
            }
        }),
        1 => Just(Op::Rebuild),
    ]
}

fn apply(s: &mut Store, op: &Op, at: i64) {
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
                .filter(|(t, _)| seen.insert(*t))
                .enumerate()
                .map(|(i, (t, n))| {
                    json!({ "id": TABS[*t], "name": NAMES[*n], "type": "PremiumStash", "index": i })
                })
                .collect();
            s.record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: LEAGUES[*league].into(),
                },
                &json!({ "league": LEAGUES[*league] }),
                200,
                &json!({ "stashes": entries }),
                at,
            )
            .unwrap();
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
            s.record(
                &Endpoint::Characters {
                    realm: REALMS[*realm].into(),
                },
                &json!({ "realm": REALMS[*realm] }),
                200,
                &json!({ "characters": entries }),
                at,
            )
            .unwrap();
        }
        Op::FetchCharacter {
            realm,
            character,
            items,
        } => {
            let name = CHARACTERS[*character];
            s.record(
                &Endpoint::Character {
                    realm: REALMS[*realm].into(),
                    name: name.into(),
                },
                &json!({ "realm": REALMS[*realm], "name": name }),
                200,
                &json!({ "character": { "id": name, "name": name, "league": "Standard",
                                        "inventory": bodies(items) } }),
                at,
            )
            .unwrap();
        }
        Op::Rebuild => {
            s.rebuild().unwrap();
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// Over generated sequences of ingests (a fetch the same, changed,
    /// shorter, longer or empty, one that takes an item another location
    /// held, a substash's; a listing that retires, revives or renames a
    /// tab, or moves a character's league or realm; `rebuild`), after
    /// each commit no location's digest is null and each is the test's
    /// own reading of its rows; and the pricing read of every realm and
    /// league, which reads the note columns, is today's extraction's.
    #[test]
    fn every_commit_leaves_each_locations_digest_settled_and_its_own(
        ops in prop::collection::vec(op(), 1..14),
    ) {
        let mut s = Store::open_memory().unwrap();
        for (n, op) in ops.iter().enumerate() {
            apply(&mut s, op, 100 + n as i64);
            for (at, stored, own) in digests(&s.conn) {
                prop_assert_eq!(stored.as_deref(), Some(own.as_str()), "{} after {:?}", at, op);
            }
            let tx = s.conn.unchecked_transaction().unwrap();
            for realm in REALMS {
                for league in LEAGUES {
                    prop_assert_eq!(
                        crate::snapshot::read_items(&tx, realm, league).unwrap(),
                        crate::snapshot::tests::read_items_extracting(&tx, realm, league),
                        "{}/{} after {:?}", realm, league, op
                    );
                }
            }
            tx.finish().unwrap();
        }
    }
}
