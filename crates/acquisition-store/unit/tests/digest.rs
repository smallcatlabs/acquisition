use super::*;
use crate::{Endpoint, FactsWriter, Store};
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
    let s = FactsWriter::open_memory().unwrap();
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

fn fetch(s: &mut FactsWriter, league: &str, id: &str, items: Vec<Value>, at: i64) {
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
fn small() -> FactsWriter {
    let mut s = FactsWriter::open_memory().unwrap();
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

/// The locations whose digest is null, as `kind/realm/league/id`.
fn nulls(s: &Store) -> Vec<String> {
    digests(&s.conn)
        .into_iter()
        .filter(|(_, stored, _)| stored.is_none())
        .map(|(at, _, _)| at)
        .collect()
}

/// `sql` run by plain SQL nulls the digests `nulled` names and no other;
/// `settle` then brings each back to the test's own.
fn by_hand(s: &Store, sql: &str, nulled: &[&str]) {
    s.conn.execute_batch(sql).unwrap();
    assert_eq!(nulls(s), nulled, "{sql}");
    settle(&s.conn).unwrap();
    assert_settled(&s.conn);
}

/// A write by plain SQL, outside `record`, nulls the digest of every
/// location its row leaves or reaches and of none else; a location's own
/// coordinate or retirement moved nulls its own; a column restated as it
/// was, and the settling update itself, null nothing. `settle` then
/// brings each back to the test's own.
#[test]
fn a_row_written_outside_record_leaves_its_locations_digest_null() {
    let s = small();
    let before = stored(&s.conn, T1);
    by_hand(
        &s,
        "UPDATE items SET name = 'by hand' WHERE id = 'i1'",
        &[T1],
    );
    assert_ne!(
        stored(&s.conn, T1),
        before,
        "the row moved, so the digest did"
    );
    by_hand(
        &s,
        "UPDATE items SET location_id = 't2' WHERE id = 'i1'",
        &[T1, T2],
    );
    by_hand(
        &s,
        "INSERT INTO items (id, realm, league, location_kind, location_id, json, first_seen, last_seen)
         VALUES ('i4', 'pc', 'Standard', 'character', 'c1', '{}', 1, 1)",
        &[C1],
    );
    by_hand(&s, "DELETE FROM items WHERE id = 'i3'", &[C1]);
    by_hand(
        &s,
        "UPDATE items SET removed_at = 20 WHERE id = 'i2'",
        &[T2],
    );
    by_hand(&s, "UPDATE tabs SET removed_at = 20 WHERE id = 't2'", &[T2]);
    by_hand(&s, "UPDATE characters SET league = 'Hardcore'", &[C1]);
    by_hand(
        &s,
        "UPDATE characters SET realm = 'xbox'",
        &["character/xbox/c1"],
    );
    // restated as they were, and a listing's own columns: nothing
    by_hand(
        &s,
        "UPDATE tabs SET realm = realm, league = league, id = id, removed_at = removed_at,
                         name = 'renamed', listed_at = 99, fetched_at = NULL",
        &[],
    );
    by_hand(
        &s,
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

/// A row that takes an id another row holds, by `INSERT OR REPLACE` or
/// `UPDATE OR REPLACE`, deletes that row without its delete trigger
/// (SQLite fires none for a replaced row while recursive triggers are
/// off, its default): the location the displaced row sat at is nulled
/// as the one the row reaches is.
#[test]
fn a_row_replaced_onto_an_id_another_location_holds_nulls_both_locations() {
    let s = small();
    by_hand(
        &s,
        "INSERT OR REPLACE INTO items (id, realm, league, location_kind, location_id, json, first_seen, last_seen)
         VALUES ('i1', 'pc', 'Standard', 'stash', 't2', '{}', 1, 1)",
        &[T1, T2],
    );
    // i1 is at t2 now; taking i3's id displaces the row at c1
    by_hand(
        &s,
        "UPDATE OR REPLACE items SET id = 'i3' WHERE id = 'i1'",
        &[T2, C1],
    );
}

/// The statements the build before the note columns wrote an item with,
/// verbatim: its insert names none of them, and its update writes a new
/// body beside them. Such a build may hold a connection to a file a newer
/// one migrated.
const OLDER_INSERT: &str = "INSERT INTO items (id, league, location_kind, location_id, socketed_in, name, type_line, base_type, rarity, stack_size, x, y, w, h, json, first_seen, last_seen, realm, container, seen_response)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?16, ?17, ?18, ?19)";
const OLDER_UPDATE: &str = "UPDATE items SET league = ?2, location_kind = ?3, location_id = ?4, socketed_in = ?5, name = ?6, type_line = ?7, base_type = ?8,
                        rarity = ?9, stack_size = ?10, x = ?11, y = ?12, w = ?13, h = ?14, json = ?15, last_seen = ?16, removed_at = NULL, realm = ?17,
                        container = ?18, seen_response = ?19
                  WHERE id = ?1";

/// One item written as the older build's ingest wrote it: its update
/// where the id is on record, its insert where not; socketed gems are
/// left out.
fn older_write(
    conn: &rusqlite::Connection,
    realm: &str,
    league: Option<&str>,
    kind: &str,
    location_id: &str,
    item: &Value,
    at: i64,
) {
    let mut item = item.clone();
    if let Some(o) = item.as_object_mut() {
        o.shift_remove("socketedItems");
    }
    let id = item["id"].as_str().unwrap().to_string();
    let c = crate::Columns::of(&item);
    let container = if kind == "stash" {
        "items"
    } else {
        "inventory"
    };
    let held: bool = conn
        .query_row("SELECT count(*) FROM items WHERE id = ?1", [&id], |r| {
            r.get(0)
        })
        .unwrap();
    let sql = if held { OLDER_UPDATE } else { OLDER_INSERT };
    conn.execute(
        sql,
        rusqlite::params![
            id,
            league,
            kind,
            location_id,
            Option::<&str>::None,
            c.name,
            c.type_line,
            c.base_type,
            c.rarity,
            c.stack_size,
            c.x,
            c.y,
            c.w,
            c.h,
            item.to_string(),
            at,
            realm,
            container,
            Option::<i64>::None
        ],
    )
    .unwrap();
}

/// The pricing read of every realm and league is the reference's: it
/// never fails, and reads no note but the one in the row's body now.
fn assert_reads_as_the_reference(s: &Store) {
    let tx = s.conn.unchecked_transaction().unwrap();
    for realm in REALMS {
        for league in LEAGUES {
            assert_eq!(
                crate::snapshot::read_items(&tx, realm, league).unwrap(),
                crate::snapshot::tests::read_items_extracting(&tx, realm, league),
                "{realm}/{league}"
            );
        }
    }
    tx.finish().unwrap();
}

/// How many item rows have a note flag no maker set.
fn unmade(s: &Store) -> i64 {
    s.conn
        .query_row(
            "SELECT count(*) FROM items WHERE note_unread IS NULL OR inventory_id_unread IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap()
}

/// The older build's daemon, writing through a connection it opened
/// before a newer frontend migrated the file: its update of a priced
/// item's body (1 chaos to 5) and its insert of an item, which name no
/// note column. The pricing read reads the body's note now, never the
/// one the row held before, and never fails on a flag no one set; the
/// locations the two rows sit at are nulled; and the next `record` makes
/// every row's note and settles every digest.
#[test]
fn an_older_writer_after_the_migration_leaves_no_stale_note_and_no_failed_read() {
    let mut s = small();
    let priced = |id: &str, price: &str| {
        let mut v = item(id);
        v["note"] = json!(price);
        v
    };
    fetch(
        &mut s,
        "Standard",
        "t1",
        vec![priced("i1", "~price 1 chaos")],
        15,
    );
    assert_settled(&s.conn);
    assert_eq!(unmade(&s), 0);
    let older = |id: &str, tab: &str, price: &str| {
        older_write(
            &s.conn,
            "pc",
            Some("Standard"),
            "stash",
            tab,
            &priced(id, price),
            16,
        );
    };
    older("i1", "t1", "~price 5 chaos");
    older("i5", "t2", "~price 2 chaos");
    assert_eq!(nulls(&s), [T1, T2]);
    assert_reads_as_the_reference(&s);
    let tx = s.conn.unchecked_transaction().unwrap();
    let read = crate::snapshot::read_items(&tx, "pc", "Standard").unwrap();
    tx.finish().unwrap();
    let note = |id: &str| read.iter().find(|i| i.id == id).unwrap().note.clone();
    assert_eq!(note("i1").as_deref(), Some("~price 5 chaos"));
    assert_eq!(note("i5").as_deref(), Some("~price 2 chaos"));
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c1", "name": "Exile", "league": "Standard" } ] }),
        17,
    )
    .unwrap();
    assert_eq!(unmade(&s), 0);
    assert_settled(&s.conn);
    assert_reads_as_the_reference(&s);
}

/// More rows than one batch of the fill, each written with no note made:
/// the next `record` makes every one.
#[test]
fn a_record_makes_every_unmade_rows_note_however_many() {
    let mut s = small();
    {
        let tx = s.conn.unchecked_transaction().unwrap();
        for n in 0..2_500 {
            let mut v = item(&format!("m{n}"));
            v["note"] = json!(format!("~price {n} chaos"));
            older_write(&tx, "pc", Some("Standard"), "stash", "t1", &v, 15);
        }
        tx.commit().unwrap();
    }
    assert_eq!(unmade(&s), 2_500);
    const {
        assert!(
            2_500 > 2 * crate::snapshot::FILL_BATCH,
            "three batches at least"
        )
    };
    s.record(
        &Endpoint::Characters { realm: "pc".into() },
        &json!({}),
        200,
        &json!({ "characters": [ { "id": "c1", "name": "Exile", "league": "Standard" } ] }),
        16,
    )
    .unwrap();
    assert_eq!(unmade(&s), 0);
    assert_settled(&s.conn);
    assert_reads_as_the_reference(&s);
}

/// The digest of literal rows through the module's own hashing.
fn digest_of(rows: &[Vec<Sql>]) -> String {
    let s = FactsWriter::open_memory().unwrap();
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
    /// The older build's writer at a tab, outside `record`
    /// ([`older_write`]): a body updated or an item inserted with no note
    /// made.
    OlderWrite {
        league: usize,
        tab: usize,
        items: Vec<(usize, u8)>,
    },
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
        1 => (0..2usize, 0..3usize, items()).prop_map(|(league, tab, items)| Op::OlderWrite {
            league,
            tab,
            items
        }),
    ]
}

fn apply(s: &mut FactsWriter, op: &Op, at: i64) {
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
        Op::OlderWrite { league, tab, items } => {
            for item in bodies(items) {
                older_write(
                    &s.conn,
                    "pc",
                    Some(LEAGUES[*league]),
                    "stash",
                    TABS[*tab],
                    &item,
                    at,
                );
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// Over generated sequences of ingests (a fetch the same, changed,
    /// shorter, longer or empty, one that takes an item another location
    /// held, a substash's; a listing that retires, revives or renames a
    /// tab, or moves a character's league or realm; `rebuild`; the older
    /// build's writer outside them), after each commit no location's
    /// digest is null and each is the test's own reading of its rows, and
    /// no row's note is unmade; after the older writer, a digest is null
    /// or the test's own; and after every step the pricing read of every
    /// realm and league is today's extraction's.
    #[test]
    fn every_commit_leaves_each_locations_digest_settled_and_its_own(
        ops in prop::collection::vec(op(), 1..14),
    ) {
        let mut s = FactsWriter::open_memory().unwrap();
        // the account a corpus read needs on record
        s.record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-1", "name": "tom" }),
            1,
        )
        .unwrap();
        for (n, op) in ops.iter().enumerate() {
            apply(&mut s, op, 100 + n as i64);
            let committed = !matches!(op, Op::OlderWrite { .. });
            for (at, stored, own) in digests(&s.conn) {
                if committed || stored.is_some() {
                    prop_assert_eq!(stored.as_deref(), Some(own.as_str()), "{} after {:?}", at, op);
                }
            }
            if committed {
                prop_assert_eq!(unmade(&s), 0, "after {:?}", op);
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
            // and the corpus read by holdings is the whole read (C108)
            crate::corpus::tests::assert_located_is_whole(&s, crate::corpus::RealmScope::All);
            for realm in REALMS {
                crate::corpus::tests::assert_located_is_whole(
                    &s,
                    crate::corpus::RealmScope::One(realm),
                );
            }
        }
    }
}

/// Each live item whose last sight is not its location's latest fetch: its
/// id, the sight, and the fetch, none where its location has none.
fn sighted_apart(conn: &Connection) -> Vec<(String, i64, Option<i64>)> {
    conn.prepare(
        "SELECT i.id, i.last_seen, COALESCE(t.fetched_at, c.fetched_at) AS fetched
           FROM items i
           LEFT JOIN tabs t ON i.location_kind = 'stash' AND t.realm = i.realm
                AND t.league = i.league AND t.id = i.location_id
           LEFT JOIN characters c ON i.location_kind = 'character' AND c.id = i.location_id
          WHERE i.removed_at IS NULL AND fetched IS NOT i.last_seen",
    )
    .unwrap()
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// A live item was last seen by its location's latest fetch, a tab's,
    /// a substash's or a character's, whatever came before it: so the
    /// shop, which ages an item by its last sight, and a refresh, which
    /// ages its tab by the fetch, never disagree on one. A body the store
    /// refuses moves neither. Two steps share each second, as two fetches
    /// can.
    #[test]
    fn a_live_items_last_sight_is_its_locations_latest_fetch(
        ops in prop::collection::vec(op(), 1..14),
    ) {
        let mut s = FactsWriter::open_memory().unwrap();
        for (n, op) in ops.iter().enumerate() {
            // the older build's writer saw an item and wrote no fetch; and
            // one character's id in two realms is the pool's, never GGG's
            if matches!(
                op,
                Op::OlderWrite { .. }
                    | Op::FetchCharacter { realm: 1, .. }
                    | Op::ListCharacters { realm: 1, .. }
            ) {
                continue;
            }
            let at = 100 + n as i64 / 2;
            apply(&mut s, op, at);
            prop_assert_eq!(sighted_apart(&s.conn), vec![], "after {:?}", op);
            for tab in TABS {
                let refused = s.record(
                    &Endpoint::Stash {
                        realm: "pc".into(),
                        league: LEAGUES[0].into(),
                        id: tab.into(),
                        sub: None,
                    },
                    &json!({}),
                    200,
                    &json!({ "stash": { "id": tab, "items": [body(1, 0), { "name": "no id" }] } }),
                    at + 1,
                );
                prop_assert!(refused.is_err());
            }
            prop_assert_eq!(sighted_apart(&s.conn), vec![], "after a refused body");
        }
    }
}
