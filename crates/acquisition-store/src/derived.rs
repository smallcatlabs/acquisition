//! C212 — what a reader keeps of what it derived from the facts, beside
//! the facts file and never in it: `<the facts file's folder>/derived/<the
//! facts file's name>`, one SQLite file of opaque bytes, each under a
//! kind its reader names and a slot within it, with the key its reader
//! made for it. An in-memory store keeps its own in memory.
//!
//! - **Nothing here is a fact, and nothing here can be wrong for long.**
//!   The store never reads a value. A reader asks for a slot's value
//!   with the key it made from the facts it just read, and is handed the
//!   value only where the key kept with it is that key; elsewhere it
//!   derives again. So every failure here is a miss, never an error: a
//!   file that cannot be opened, read or written, a write that loses a
//!   race. A file that could not be had at one call is asked for again
//!   at the next. The facts file is whole without this one.
//! - **A file not proven this one is never opened as a database, never
//!   written and never removed.** The file carries this module's
//!   application id, set with its table in the transaction that makes
//!   it. Whose a file at the path is, is read from its first hundred
//!   bytes as plain bytes: no connection is opened on it, so nothing of
//!   it is recovered, nothing is made beside it, and no pragma reaches
//!   it. A file is made only where none stands or the one that stands
//!   holds no byte. Anything else that does not carry the id —
//!   another program's, a file of notes, or the facts file itself,
//!   where the path is a link to it — is left as it stands and is a
//!   miss at every call. One that carries the id in another shape, or
//!   whose table is not this build's, is emptied and made again.
//! - **Any door may write it** (C124, the read-only door, opens the
//!   *facts* read-only): a reader that derived something keeps it whether
//!   or not it may write a fact, which is what lets the next reader, of
//!   any frontend, skip the derivation.
//! - **A write is one immediate transaction, after the facts read that
//!   made it has ended**, and waits a short while for another writer,
//!   then gives up: keeping is best effort, and a slot two readers race
//!   for holds one of their values whole, under that value's key.
//! - **`FactsWriter::rebuild` drops it, or says it could not**: the one
//!   remedy for a kept file a reader should not trust. It deletes every
//!   row of a file that is ours. Where it cannot, the rebuild is an
//!   error that names the file and says what is so: that another holds
//!   it and the rebuild is to be run again, or that what stands there
//!   is not this store's kept file, and searches keep nothing while it
//!   does. It removes no file and prescribes nothing about one that is
//!   not ours.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};

/// The shape of the file. One of ours at another version is emptied and
/// made again: nothing in it is worth a migration.
const DERIVED_VERSION: i64 = 1;

/// SQLite's application id of a kept file, `ACQd`: what says a file is
/// this module's before anything is written to it.
const APPLICATION_ID: i64 = 0x4143_5164;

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

/// Whose the file at `path` is, read as plain bytes: SQLite's header
/// holds the application id at its byte 68.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Whose {
    /// None stands, or one that holds no byte: ours to make.
    Nobodys,
    Ours,
    Anothers,
}

fn whose(path: &Path) -> std::io::Result<Whose> {
    use std::io::Read;
    let mut header = Vec::with_capacity(100);
    match std::fs::File::open(path) {
        Ok(file) => file.take(100).read_to_end(&mut header)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Whose::Nobodys),
        Err(e) => return Err(e),
    };
    if header.is_empty() {
        return Ok(Whose::Nobodys);
    }
    let id = header
        .get(68..72)
        .and_then(|id| <[u8; 4]>::try_from(id).ok())
        .map(i32::from_be_bytes);
    Ok(
        match header.len() == 100
            && header.starts_with(b"SQLite format 3\0")
            && id.map(i64::from) == Some(APPLICATION_ID)
        {
            true => Whose::Ours,
            false => Whose::Anothers,
        },
    )
}

pub(crate) struct Derived {
    conn: Connection,
}

/// What a file a connection is open on says it is.
#[derive(Clone, Copy)]
struct Stamp {
    application: i64,
    version: i64,
    /// How many things its schema holds.
    things: i64,
    /// Its `kept` table is this build's, as written.
    table: bool,
}

impl Stamp {
    fn of(conn: &Connection) -> rusqlite::Result<Stamp> {
        Ok(Stamp {
            application: conn.query_row("PRAGMA application_id", [], |r| r.get(0))?,
            version: conn.query_row("PRAGMA user_version", [], |r| r.get(0))?,
            things: conn.query_row("SELECT count(*) FROM sqlite_schema", [], |r| r.get(0))?,
            table: conn.query_row(
                "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = 'kept' AND sql = ?1",
                [SCHEMA.trim_end_matches(';')],
                |r| r.get::<_, i64>(0),
            )? == 1,
        })
    }

    /// A file nobody has written: ours to make.
    fn empty(self) -> bool {
        self.application == 0 && self.version == 0 && self.things == 0
    }

    fn ours(self) -> bool {
        self.application == APPLICATION_ID
    }

    /// Ours, in this build's shape: nothing to make.
    fn ready(self) -> bool {
        self.ours() && self.version == DERIVED_VERSION && self.table
    }
}

impl Derived {
    /// The file beside the facts at `facts`, made where none is; in
    /// memory beside an in-memory store. `Ok(None)` where there is no
    /// place of ours: the facts have no folder, or what stands at the
    /// path is not ours ([`whose`]), which is left as it stands. An
    /// error where it could not be had this time.
    pub(crate) fn beside(facts: &Path) -> anyhow::Result<Option<Derived>> {
        let conn = if facts == Path::new(":memory:") {
            Connection::open_in_memory()?
        } else {
            let Some(path) = path_beside(facts) else {
                return Ok(None);
            };
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            if whose(&path)? == Whose::Anothers {
                return Ok(None);
            }
            Connection::open(path)?
        };
        Ok(Derived::prepared(conn)?)
    }

    /// `conn`, on a file that is ours or holds nothing, made ready.
    fn prepared(mut conn: Connection) -> rusqlite::Result<Option<Derived>> {
        conn.busy_timeout(WRITE_WAIT)?;
        if !Stamp::of(&conn)?.ready() {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            // read under the lock: another reader may have made it, and
            // what was no byte when its bytes were read may be another's
            // by now
            let found = Stamp::of(&tx)?;
            if !found.ours() && !found.empty() {
                return Ok(None);
            }
            if !found.ready() {
                let tables: Vec<String> = tx
                    .prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")?
                    .query_map([], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
                for table in tables {
                    tx.execute_batch(&format!("DROP TABLE \"{}\";", table.replace('"', "\"\"")))?;
                }
                // the id first: from this commit on the file says whose
                // it is
                tx.pragma_update(None, "application_id", APPLICATION_ID)?;
                tx.execute_batch(SCHEMA)?;
                tx.pragma_update(None, "user_version", DERIVED_VERSION)?;
            }
            tx.commit()?;
        }
        // WAL: a reader never waits on a writer, and a frame torn by a
        // crash fails its checksum and is not read. After the file is
        // ours, and a no-op where it is WAL already.
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        Ok(Some(Derived { conn }))
    }

    fn asked<'a>(
        &self,
        kind: &str,
        asked: impl IntoIterator<Item = (&'a str, &'a [u8])>,
        mut each: impl FnMut(usize, &[u8]),
    ) -> rusqlite::Result<()> {
        // one read transaction: one snapshot, and one lock taken
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare_cached(
                "SELECT value FROM kept WHERE kind = ?1 AND slot = ?2 AND key = ?3",
            )?;
            for (n, (slot, key)) in asked.into_iter().enumerate() {
                let mut rows = stmt.query(rusqlite::params![kind, slot, key])?;
                if let Some(row) = rows.next()? {
                    each(n, row.get_ref(0)?.as_blob()?);
                }
            }
        }
        tx.finish()
    }

    fn each(&self, kind: &str, mut each: impl FnMut(&str, &[u8], &[u8])) -> rusqlite::Result<()> {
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

    fn keep(&mut self, kind: &str, rows: &[Kept]) -> rusqlite::Result<()> {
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

    fn forget(&mut self) -> rusqlite::Result<()> {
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
    /// `f` over the kept file, opened by the first call that has it and
    /// held from then on. `Ok(None)` where there is no place of ours
    /// ([`Derived::beside`]); an error where it could not be had or `f`
    /// failed, which the next call tries again.
    fn with_derived<T>(
        &self,
        f: impl FnOnce(&mut Derived) -> rusqlite::Result<T>,
    ) -> anyhow::Result<Option<T>> {
        let mut held = self.derived.try_borrow_mut()?;
        if held.is_none() {
            *held = Derived::beside(&self.path)?;
        }
        match held.as_mut() {
            Some(derived) => Ok(Some(f(derived)?)),
            None => Ok(None),
        }
    }

    /// What is kept under `kind` at each slot asked, where the key kept
    /// with it is the key asked: `each` is handed the place in `asked`
    /// and the value. Nothing else is read: a slot not asked, or kept
    /// under another key, hands over no byte. `false` where the kept file
    /// could not be read to the end of what was asked: what was handed
    /// over before then stands, and the rest is a miss. Nothing asked
    /// opens no file, as nothing kept does ([`crate::Store::keep`]).
    pub fn kept<'a>(
        &self,
        kind: &str,
        asked: impl IntoIterator<Item = (&'a str, &'a [u8])>,
        each: impl FnMut(usize, &[u8]),
    ) -> bool {
        let mut asked = asked.into_iter().peekable();
        asked.peek().is_none()
            || matches!(
                self.with_derived(|derived| derived.asked(kind, asked, each)),
                Ok(Some(()))
            )
    }

    /// Everything kept under `kind`, whatever its key, each handed to
    /// `each` as its slot, its key and its value: what a tool that
    /// inspects the kept file reads, and no reader of a corpus. `false`
    /// where the file could not be read to its end.
    pub fn kept_each(&self, kind: &str, each: impl FnMut(&str, &[u8], &[u8])) -> bool {
        matches!(
            self.with_derived(|derived| derived.each(kind, each)),
            Ok(Some(()))
        )
    }

    /// Keep `rows` under `kind`, each in place of whatever its slot held,
    /// all or none. Best effort: `false` where nothing was kept, which
    /// costs the next reader its derivation and nothing else.
    pub fn keep(&self, kind: &str, rows: &[Kept]) -> bool {
        rows.is_empty()
            || matches!(
                self.with_derived(|derived| derived.keep(kind, rows)),
                Ok(Some(()))
            )
    }

    /// Drop everything kept beside this store, of every kind. `false`
    /// where it was not dropped.
    pub fn forget_kept(&self) -> bool {
        self.dropped().is_ok()
    }

    /// [`Store::forget_kept`], with why not, in words that name the file
    /// and say what is so. `Ok` where every row of a kept file that is
    /// ours was deleted, and where the store has no place for one.
    /// Nothing is removed, and nothing is said of what to do with a
    /// file that is not ours: it is the person's.
    pub(crate) fn dropped(&self) -> anyhow::Result<()> {
        let Some(path) = path_beside(&self.path).filter(|_| self.path != Path::new(":memory:"))
        else {
            return self.with_derived(Derived::forget).map(|_| ());
        };
        match self.with_derived(Derived::forget) {
            Ok(Some(())) => Ok(()),
            Ok(None) => Err(anyhow::anyhow!(
                "{} is not this store's kept file, and searches keep nothing while it stands there",
                path.display()
            )),
            Err(e) => Err(e.context(format!(
                "{} could not be emptied: run the rebuild again",
                path.display()
            ))),
        }
    }
}

#[cfg(test)]
#[path = "../unit/tests/derived.rs"]
mod tests;
