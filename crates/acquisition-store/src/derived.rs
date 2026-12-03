//! C212 — what a reader keeps of what it derived from the facts, beside
//! the facts file and never in it: `<the facts file's folder>/derived/<the
//! facts file's name>`, one SQLite file of opaque bytes, each under a
//! kind its reader names and a slot within it, with the key its reader
//! made for it. An in-memory store keeps its own in memory.
//!
//! - **Nothing here is a fact, and nothing here can be wrong for long.**
//!   The store never reads a value and never trusts one: a reader asks
//!   for what is kept under its kind, compares each key with the key it
//!   makes from the facts it just read, and derives again where they
//!   differ. So every failure here is a miss, never an error: a file
//!   that cannot be opened, read or written, one another build wrote in
//!   another shape (emptied on sight), a write that loses a race. The
//!   facts file is whole without this one, and `Store::rebuild` empties
//!   it.
//! - **Any door may write it** (C124, the read-only door, opens the
//!   *facts* read-only): a reader that derived something keeps it whether
//!   or not it may write a fact, which is what lets the next reader, of
//!   any frontend, skip the derivation.
//! - **A write is one immediate transaction, after the facts read that
//!   made it has ended**, and waits a short while for another writer,
//!   then gives up: keeping is best effort, and a slot two readers race
//!   for holds one of their values whole, under that value's key.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

/// The shape of the file. One at another version is emptied and made
/// again: nothing in it is worth a migration.
const DERIVED_VERSION: i64 = 1;

const SCHEMA: &str = "CREATE TABLE kept (
    kind  TEXT NOT NULL,   -- the reader's name for what it keeps
    slot  TEXT NOT NULL,   -- which of them, as the reader names it
    key   BLOB NOT NULL,   -- everything the value was derived from, as the reader states it
    value BLOB NOT NULL,
    PRIMARY KEY (kind, slot)
);";

/// How long a write waits on another before it gives up.
const WRITE_WAIT: Duration = Duration::from_millis(250);

/// Where the kept derivations of the facts file at `facts` live.
pub(crate) fn path_beside(facts: &Path) -> Option<PathBuf> {
    Some(facts.parent()?.join("derived").join(facts.file_name()?))
}

pub(crate) struct Derived {
    conn: Connection,
}

impl Derived {
    /// The file beside the facts at `facts`, made where none is; in
    /// memory beside an in-memory store. `None` where it cannot be had,
    /// which a reader meets as nothing kept.
    pub(crate) fn beside(facts: &Path) -> Option<Derived> {
        let conn = if facts == Path::new(":memory:") {
            Connection::open_in_memory().ok()?
        } else {
            let path = path_beside(facts)?;
            std::fs::create_dir_all(path.parent()?).ok()?;
            Connection::open(path).ok()?
        };
        Derived::prepared(conn).ok()
    }

    fn prepared(mut conn: Connection) -> rusqlite::Result<Derived> {
        conn.busy_timeout(WRITE_WAIT)?;
        // WAL: a reader never waits on a writer, and a frame torn by a
        // crash fails its checksum and is not read
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version != DERIVED_VERSION {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // read again under the lock: another reader may have made it
            let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            if version != DERIVED_VERSION {
                tx.execute_batch("DROP TABLE IF EXISTS kept;")?;
                tx.execute_batch(SCHEMA)?;
                tx.pragma_update(None, "user_version", DERIVED_VERSION)?;
            }
            tx.commit()?;
        }
        Ok(Derived { conn })
    }

    pub(crate) fn each(
        &self,
        kind: &str,
        mut each: impl FnMut(&str, &[u8], &[u8]),
    ) -> rusqlite::Result<()> {
        let mut stmt = self
            .conn
            .prepare_cached("SELECT slot, key, value FROM kept WHERE kind = ?1")?;
        let mut rows = stmt.query([kind])?;
        while let Some(row) = rows.next()? {
            each(
                row.get_ref(0)?.as_str()?,
                row.get_ref(1)?.as_blob()?,
                row.get_ref(2)?.as_blob()?,
            );
        }
        Ok(())
    }

    pub(crate) fn keep(&mut self, kind: &str, rows: &[Kept]) -> rusqlite::Result<()> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO kept (kind, slot, key, value) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (kind, slot) DO UPDATE SET key = excluded.key, value = excluded.value",
            )?;
            for row in rows {
                stmt.execute(rusqlite::params![kind, row.slot, row.key, row.value])?;
            }
        }
        tx.commit()
    }

    pub(crate) fn forget(&mut self) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM kept", []).map(|_| ())
    }
}

/// One value a reader keeps: its slot, the key it was derived under, and
/// its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kept {
    pub slot: String,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

impl crate::Store {
    fn derived(&self) -> Option<std::cell::RefMut<'_, Derived>> {
        let cell = self
            .derived
            .get_or_init(|| Derived::beside(&self.path).map(std::cell::RefCell::new));
        cell.as_ref()?.try_borrow_mut().ok()
    }

    /// Everything kept under `kind`, each handed to `each` as its slot,
    /// its key and its value. `false` where the kept file could not be
    /// read to its end: what was handed over before then stands, each
    /// value under its own key, and the rest is a miss.
    pub fn kept(&self, kind: &str, each: impl FnMut(&str, &[u8], &[u8])) -> bool {
        self.derived()
            .is_some_and(|derived| derived.each(kind, each).is_ok())
    }

    /// Keep `rows` under `kind`, each in place of whatever its slot held,
    /// all or none. Best effort: `false` where nothing was kept, which
    /// costs the next reader its derivation and nothing else.
    pub fn keep(&self, kind: &str, rows: &[Kept]) -> bool {
        rows.is_empty()
            || self
                .derived()
                .is_some_and(|mut derived| derived.keep(kind, rows).is_ok())
    }

    /// Drop everything kept beside this store, of every kind. `false`
    /// where it could not be dropped.
    pub fn forget_kept(&self) -> bool {
        self.derived()
            .is_some_and(|mut derived| derived.forget().is_ok())
    }
}

#[cfg(test)]
#[path = "../unit/tests/derived.rs"]
mod tests;
