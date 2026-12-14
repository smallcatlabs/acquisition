//! A location's digest (facts v10): `tabs.items_digest` and
//! `characters.items_digest`, the SHA-256 of the item rows a tab, a
//! substash or a character holds now, so that a reader can tell a
//! location whose rows moved from one whose rows did not without reading
//! them. Nothing in this crate reads it but the header of the search
//! read ([`crate::corpus::LocationRow::items_digest`]).
//!
//! - **What is hashed.** The location's live rows (`removed_at IS NULL`),
//!   selected as the search read's live pass selects a location's rows
//!   (`corpus.rs`): a tab's by its realm, league and id, a character's by
//!   its realm and id. In id order, every column of `items` but
//!   `removed_at` ([`COLUMNS`], held to the table by a test), each field
//!   as a type tag and a length before its bytes, a null its own tag, so
//!   that a text moved from one field to the next, or a null beside an
//!   empty text, is another digest. The stream opens with the column
//!   names, so a column added to the list moves every digest. A location
//!   with no live row has the digest of none. Hashed by column name, not
//!   by the file's own column order, which a file's history decides.
//! - **No write leaves one stale.** The triggers ([`TRIGGERS`]) null the
//!   digest of the location an item row's write leaves and of the one it
//!   reaches, of the one a row displaced by a replace sat at, and a
//!   location's own where its realm, league, id or retirement moves. A null is no digest: a reader takes it as "derive
//!   it", so nulling too much costs a recomputation and never a stale
//!   answer. The location triggers fire on a change alone (a listing
//!   restates every tab's `removed_at` as null), and the update that
//!   settles a digest fires none of them.
//! - **Settled in the writer's transaction.** [`settle`] recomputes every
//!   null digest; `FactsWriter::record`, `FactsWriter::rebuild` and the migration call
//!   it before they commit, after the note columns' fill
//!   (`snapshot::BodyFields::fill`), whose writes null the digests of the
//!   rows they make, so no committed state of theirs holds a null. A
//!   write by any other path leaves a null behind, never a wrong value:
//!   the note columns keep the same rule.

use anyhow::Result;
use rusqlite::{Connection, types::ValueRef};
use sha2::{Digest as _, Sha256};

/// Every column of `items` a location's digest hashes, in the order
/// `schema.sql` declares them: all but `removed_at`, which only selects
/// the live rows.
pub(crate) const COLUMNS: &[&str] = &[
    "id",
    "realm",
    "league",
    "location_kind",
    "location_id",
    "container",
    "socketed_in",
    "name",
    "type_line",
    "base_type",
    "rarity",
    "stack_size",
    "x",
    "y",
    "w",
    "h",
    "json",
    "first_seen",
    "last_seen",
    "seen_response",
    "note",
    "note_unread",
    "inventory_id",
    "inventory_id_unread",
];

/// What every digest's stream opens with, before the column names.
const DOMAIN: &[u8] = b"acquisition location items digest";

/// The triggers that null a location's digest. An item row's write nulls
/// the tab at the row's realm, league and location id (the tab's key, so
/// the lookup is the primary key's) and the character at the row's
/// location id (a character's key alone: one in another realm is nulled
/// too, which costs a recomputation); an update does so for the row's old
/// place and its new. A row that takes an id another row holds (an
/// `INSERT OR REPLACE`, or an `UPDATE OR REPLACE` of the id) deletes
/// that row without its delete trigger while recursive triggers are off,
/// SQLite's default, so the location the row already holding the id sits
/// at is nulled before the write. That is a displacement by item id, the
/// table's key: a write that names SQLite's own `rowid` to replace
/// another row is outside what the triggers hold, and no writer here
/// names one. A tab's or a character's own digest is nulled where a
/// column the live read selects its rows or joins it by moves.
pub(crate) const TRIGGERS: &str = "
CREATE TRIGGER IF NOT EXISTS items_digest_on_insert AFTER INSERT ON items BEGIN
    UPDATE tabs SET items_digest = NULL WHERE realm = NEW.realm AND league = NEW.league
        AND id = NEW.location_id AND items_digest IS NOT NULL;
    UPDATE characters SET items_digest = NULL WHERE id = NEW.location_id AND items_digest IS NOT NULL;
END;
CREATE TRIGGER IF NOT EXISTS items_digest_on_update AFTER UPDATE ON items BEGIN
    UPDATE tabs SET items_digest = NULL WHERE realm = OLD.realm AND league = OLD.league
        AND id = OLD.location_id AND items_digest IS NOT NULL;
    UPDATE characters SET items_digest = NULL WHERE id = OLD.location_id AND items_digest IS NOT NULL;
    UPDATE tabs SET items_digest = NULL WHERE realm = NEW.realm AND league = NEW.league
        AND id = NEW.location_id AND items_digest IS NOT NULL;
    UPDATE characters SET items_digest = NULL WHERE id = NEW.location_id AND items_digest IS NOT NULL;
END;
CREATE TRIGGER IF NOT EXISTS items_digest_on_displace BEFORE INSERT ON items BEGIN
    UPDATE tabs SET items_digest = NULL WHERE items_digest IS NOT NULL
        AND (realm, league, id) IN (SELECT realm, league, location_id FROM items WHERE id = NEW.id);
    UPDATE characters SET items_digest = NULL WHERE items_digest IS NOT NULL
        AND id IN (SELECT location_id FROM items WHERE id = NEW.id);
END;
CREATE TRIGGER IF NOT EXISTS items_digest_on_displace_by_id BEFORE UPDATE OF id ON items
    WHEN NEW.id IS NOT OLD.id
BEGIN
    UPDATE tabs SET items_digest = NULL WHERE items_digest IS NOT NULL
        AND (realm, league, id) IN (SELECT realm, league, location_id FROM items WHERE id = NEW.id);
    UPDATE characters SET items_digest = NULL WHERE items_digest IS NOT NULL
        AND id IN (SELECT location_id FROM items WHERE id = NEW.id);
END;
CREATE TRIGGER IF NOT EXISTS items_digest_on_delete AFTER DELETE ON items BEGIN
    UPDATE tabs SET items_digest = NULL WHERE realm = OLD.realm AND league = OLD.league
        AND id = OLD.location_id AND items_digest IS NOT NULL;
    UPDATE characters SET items_digest = NULL WHERE id = OLD.location_id AND items_digest IS NOT NULL;
END;
CREATE TRIGGER IF NOT EXISTS tabs_digest_on_place AFTER UPDATE OF realm, league, id, removed_at ON tabs
    WHEN OLD.realm IS NOT NEW.realm OR OLD.league IS NOT NEW.league OR OLD.id IS NOT NEW.id
      OR OLD.removed_at IS NOT NEW.removed_at
BEGIN
    UPDATE tabs SET items_digest = NULL WHERE rowid = NEW.rowid;
END;
CREATE TRIGGER IF NOT EXISTS characters_digest_on_place AFTER UPDATE OF realm, league, id, removed_at ON characters
    WHEN OLD.realm IS NOT NEW.realm OR OLD.league IS NOT NEW.league OR OLD.id IS NOT NEW.id
      OR OLD.removed_at IS NOT NEW.removed_at
BEGIN
    UPDATE characters SET items_digest = NULL WHERE rowid = NEW.rowid;
END;";

/// One field into the stream: its type tag, its length as eight bytes
/// little-endian, then its bytes. A null is tag 0 and no bytes; an
/// integer and a real their eight bytes little-endian.
pub(crate) fn field(hasher: &mut Sha256, value: ValueRef<'_>) {
    let (tag, bytes): (u8, std::borrow::Cow<'_, [u8]>) = match value {
        ValueRef::Null => (0, (&[][..]).into()),
        ValueRef::Integer(i) => (1, i.to_le_bytes().to_vec().into()),
        ValueRef::Real(f) => (2, f.to_bits().to_le_bytes().to_vec().into()),
        ValueRef::Text(t) => (3, t.into()),
        ValueRef::Blob(b) => (4, b.into()),
    };
    hasher.update([tag]);
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(&bytes);
}

/// The digest of the rows `sql` selects with `params`: [`COLUMNS`], in
/// that order, of each row it returns.
fn of_rows(conn: &Connection, sql: &str, params: impl rusqlite::Params) -> Result<String> {
    let mut hasher = Sha256::new();
    field(&mut hasher, ValueRef::Text(DOMAIN));
    for column in COLUMNS {
        field(&mut hasher, ValueRef::Text(column.as_bytes()));
    }
    let mut stmt = conn.prepare_cached(sql)?;
    let mut rows = stmt.query(params)?;
    while let Some(row) = rows.next()? {
        for i in 0..COLUMNS.len() {
            field(&mut hasher, row.get_ref(i)?);
        }
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Recompute every null digest, tabs and characters, inside `conn`'s
/// transaction; how many it settled. The update writes `items_digest`
/// alone, so it fires no trigger.
pub(crate) fn settle(conn: &Connection) -> Result<usize> {
    let columns = COLUMNS.join(", ");
    let tab_rows = format!(
        "SELECT {columns} FROM items
          WHERE location_kind = 'stash' AND location_id = ?3 AND realm = ?1 AND league = ?2
            AND removed_at IS NULL
          ORDER BY id"
    );
    let character_rows = format!(
        "SELECT {columns} FROM items
          WHERE location_kind = 'character' AND location_id = ?2 AND realm = ?1
            AND removed_at IS NULL
          ORDER BY id"
    );
    let tabs: Vec<(i64, String, String, String)> = {
        let mut stmt =
            conn.prepare("SELECT rowid, realm, league, id FROM tabs WHERE items_digest IS NULL")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
        rows.collect::<Result<_, _>>()?
    };
    let characters: Vec<(i64, String, String)> = {
        let mut stmt =
            conn.prepare("SELECT rowid, realm, id FROM characters WHERE items_digest IS NULL")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        rows.collect::<Result<_, _>>()?
    };
    let settled = tabs.len() + characters.len();
    for (rowid, realm, league, id) in tabs {
        let digest = of_rows(conn, &tab_rows, rusqlite::params![realm, league, id])?;
        conn.prepare_cached("UPDATE tabs SET items_digest = ?2 WHERE rowid = ?1")?
            .execute(rusqlite::params![rowid, digest])?;
    }
    for (rowid, realm, id) in characters {
        let digest = of_rows(conn, &character_rows, rusqlite::params![realm, id])?;
        conn.prepare_cached("UPDATE characters SET items_digest = ?2 WHERE rowid = ?1")?
            .execute(rusqlite::params![rowid, digest])?;
    }
    Ok(settled)
}

#[cfg(test)]
#[path = "../unit/tests/digest.rs"]
pub(crate) mod tests;
