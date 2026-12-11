//! The persisted job queue: `store/<provider>/daemon.db`, one row per job,
//! written by the daemon at every state change and read back when a
//! daemon starts. The daemon's memory is the source of truth for its live
//! trees; this table is their mirror, and answers for a tree that has
//! concluded and left memory (C6). The queue survives a restart —
//! idle exit, `daemon stop`, a version respawn, a crash. What a
//! restarting daemon does with each row — resume, replay, hold, or fail
//! as interrupted — is its decision, not this crate's.
//!
//! This crate knows nothing about job semantics (what `running` means for
//! a restart, which kinds are per-lifetime); it stores rows and hands them
//! back. Those decisions are the daemon's (C6). Ids come from
//! `AUTOINCREMENT`, so an id is never reused even after its row is pruned:
//! a stale `acq result <id>` names nothing rather than a different job.
//!
//! The daemon is this table's only writer, through [`JobDb`]; a frontend
//! asks the daemon (`acq jobs`, `acq result`) while one answers, and reads
//! the table through [`Persisted`] only when none does.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C45** (with no daemon, read the ledger): [`Persisted::read`] opens
//!   a read-only connection that creates nothing (no file, no schema, no
//!   world) and reads none of the bulk columns (a parent's held `deferred`
//!   result can be a whole refresh), never the daemon's open [`JobDb`]; the
//!   daemon's list carries what disk cannot (ETAs, re-queue counts as they
//!   move).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::Serialize;
use serde_json::Value;

use crate::index::HoldsAccountFacts;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS jobs (
    id               INTEGER PRIMARY KEY AUTOINCREMENT,
    kind             TEXT    NOT NULL,
    state            TEXT    NOT NULL,   -- waiting|running|done|failed|cancelled
    priority         INTEGER NOT NULL,
    submitted_by     TEXT    NOT NULL,
    parent           INTEGER,
    retries          INTEGER NOT NULL,
    account          TEXT,
    params           TEXT    NOT NULL,   -- verbatim JSON
    outcome          TEXT,               -- JSON, set once terminal
    deferred         TEXT,               -- a parent's held-back outcome while its children run
    cancel_requested INTEGER NOT NULL DEFAULT 0,
    submitted_at     INTEGER NOT NULL,   -- unix seconds
    updated_at       INTEGER NOT NULL,
    started_at       INTEGER,            -- the first start (schema v2)
    finished_at      INTEGER             -- when it became terminal (v2)
);
CREATE INDEX IF NOT EXISTS jobs_state ON jobs (state);
";

/// One job as the table holds it. Column-for-column with the daemon's
/// `JobInfo` plus the restart-relevant runtime fields.
#[derive(Clone, Debug, PartialEq)]
pub struct JobRow {
    pub id: u64,
    pub kind: String,
    pub state: String,
    pub priority: u8,
    pub submitted_by: String,
    pub parent: Option<u64>,
    pub retries: u32,
    pub account: Option<String>,
    pub params: Value,
    pub outcome: Option<Value>,
    pub deferred: Option<Value>,
    pub cancel_requested: bool,
    pub submitted_at: i64,
    pub updated_at: i64,
    /// C165: the job's first start, `None` until it runs.
    pub started_at: Option<i64>,
    /// C165: when it became terminal, `None` until it does.
    pub finished_at: Option<i64>,
}

/// One job as a list names it: the columns that lead the row, before its
/// C166: a finished row's id and the bytes of its text, read without
/// its text: what a job list page is chosen by before any row is built.
/// `params` is the bytes of the params' JSON text as stored, `text` those
/// of its kind, submitter and account together, unescaped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListedSize {
    pub id: u64,
    pub params: u64,
    pub text: u64,
}

/// bulk ones (`outcome`, `deferred`, which can be a whole refresh), so a
/// read of many never walks a body. Column for column the daemon's
/// `JobInfo`, its ETA aside: what the daemon answers `status` and its job
/// list with for a job it no longer holds in memory (C6, a concluded tree
/// leaves memory and the table answers for it).
#[derive(Clone, Debug, PartialEq)]
pub struct ListedJob {
    pub id: u64,
    pub kind: String,
    pub state: String,
    pub priority: u8,
    pub submitted_by: String,
    pub parent: Option<u64>,
    pub retries: u32,
    pub account: Option<String>,
    pub params: Value,
    /// C165: the job's times, as [`JobRow`] holds them.
    pub submitted_at: i64,
    pub started_at: Option<i64>,
    pub finished_at: Option<i64>,
}

/// How long terminal rows are kept, in days, by final state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Retention {
    pub done_days: u32,
    pub failed_days: u32,
}

impl Default for Retention {
    fn default() -> Self {
        Retention {
            done_days: 7,
            failed_days: 30,
        }
    }
}

pub fn daemon_db_path(dir: &Path) -> PathBuf {
    dir.join("daemon.db")
}

/// A read-only connection to the ledger at `path`, under the store wait
/// (C137): the one opener a frontend's reads of the queue share, so the
/// wait they enforce is set, and read back by its pin, in one place. A
/// daemon may be writing; the wait is a connection setting, never a
/// write to the file.
fn open_read_only(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .with_context(|| format!("opening {} read-only", path.display()))?;
    conn.busy_timeout(crate::store_wait())?;
    refuse_account_facts(&conn, path)?;
    Ok(conn)
}

/// A `daemon.db` holding the facts of an account named `daemon`, kept there
/// by a build before the account path's escape, is refused with the move
/// that frees it ([`HoldsAccountFacts`]), read from `sqlite_master` before
/// anything is written.
fn refuse_account_facts(conn: &Connection, path: &Path) -> Result<()> {
    match HoldsAccountFacts::probe(conn, path, "daemon")? {
        Some(found) => Err(found.into()),
        None => Ok(()),
    }
}

/// The queue's schema version, stamped in `user_version` (C48, the
/// schema is internal). A file a build before the stamp wrote carries
/// 0 and the same table, and is stamped on open; a file stamped newer than
/// this build is refused ([`QueueSchemaTooNew`]), never guessed at. v2
/// adds `started_at` and `finished_at` (C165), each a column a daemon's
/// open adds where the file lacks it, its old rows with neither time; a
/// frontend's read-only read of a v1 file reads them absent.
pub const JOBS_SCHEMA_VERSION: i64 = 2;

/// The columns schema v2 added, in [`SCHEMA`]'s order.
const V2_COLUMNS: [&str; 2] = ["started_at", "finished_at"];

/// Whether the `jobs` table at `conn` has `column`.
fn has_column(conn: &Connection, column: &str) -> rusqlite::Result<bool> {
    let mut stmt = conn.prepare("SELECT 1 FROM pragma_table_info('jobs') WHERE name = ?1")?;
    stmt.exists([column])
}

/// The select list for the v2 columns at `conn`: the columns, or NULL
/// in their place for a file of v1 that a read-only reader must not
/// migrate (C45: an observer changes nothing).
fn time_columns(conn: &Connection) -> rusqlite::Result<String> {
    let mut out = Vec::new();
    for column in V2_COLUMNS {
        out.push(match has_column(conn, column)? {
            true => column.to_string(),
            false => format!("NULL AS {column}"),
        });
    }
    Ok(out.join(", "))
}

/// `daemon.db` written by a newer build than this one. The daemon refuses
/// to start on it (C6: a queue it cannot read is not run against), in
/// words that say what to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QueueSchemaTooNew {
    pub found: i64,
    pub supported: i64,
}

impl std::fmt::Display for QueueSchemaTooNew {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "daemon.db uses schema v{}, newer than this build's v{}: run the build that wrote it",
            self.found, self.supported
        )
    }
}

impl std::error::Error for QueueSchemaTooNew {}

pub struct JobDb {
    conn: Connection,
    path: PathBuf,
}

impl JobDb {
    pub fn open(path: &Path) -> Result<JobDb> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let conn = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
        Self::init(conn, path.to_path_buf())
    }

    pub fn open_memory() -> Result<JobDb> {
        Self::init(Connection::open_in_memory()?, PathBuf::from(":memory:"))
    }

    /// The version gate first, before any pragma that writes (as the
    /// facts and annotation files order it); then WAL, the schema
    /// and the stamp where the file has none. One daemon per world (C83)
    /// is what keeps two opens from racing the stamp, so no transaction
    /// serialises it here.
    fn init(conn: Connection, path: PathBuf) -> Result<JobDb> {
        conn.busy_timeout(crate::store_wait())?;
        refuse_account_facts(&conn, &path)?;
        let found: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if found > JOBS_SCHEMA_VERSION {
            return Err(QueueSchemaTooNew {
                found,
                supported: JOBS_SCHEMA_VERSION,
            }
            .into());
        }
        crate::ensure_wal(&conn, crate::store_wait())?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.execute_batch(SCHEMA)?;
        if found < JOBS_SCHEMA_VERSION {
            // v1 to v2 (C165): the columns the file lacks, added in place,
            // each old row with neither time; the stamp in the same
            // transaction.
            let tx = conn.unchecked_transaction()?;
            for column in V2_COLUMNS {
                if !has_column(&tx, column)? {
                    tx.execute_batch(&format!("ALTER TABLE jobs ADD COLUMN {column} INTEGER"))?;
                }
            }
            tx.pragma_update(None, "user_version", JOBS_SCHEMA_VERSION)?;
            tx.commit()?;
        }
        Ok(JobDb { conn, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Checkpoint and truncate the queue's WAL
    /// ([`crate::FactsWriter::checkpoint`] says why): the daemon calls it
    /// on its way out.
    pub fn checkpoint(&self) -> Result<crate::Checkpoint> {
        crate::checkpoint(&self.conn)
    }

    /// Insert or replace the row for `row.id`. One small transaction; the
    /// daemon calls this under the lock that guards its in-memory job, so
    /// the table sees every change in the order memory did.
    pub fn upsert(&self, row: &JobRow) -> Result<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO jobs
             (id, kind, state, priority, submitted_by, parent, retries, account, params,
              outcome, deferred, cancel_requested, submitted_at, updated_at,
              started_at, finished_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                row.id,
                row.kind,
                row.state,
                row.priority,
                row.submitted_by,
                row.parent,
                row.retries,
                row.account,
                row.params.to_string(),
                row.outcome.as_ref().map(Value::to_string),
                row.deferred.as_ref().map(Value::to_string),
                row.cancel_requested,
                row.submitted_at,
                row.updated_at,
                row.started_at,
                row.finished_at,
            ],
        )?;
        Ok(())
    }

    /// One row by id, if it exists.
    pub fn get(&self, id: u64) -> Result<Option<JobRow>> {
        let mut rows = self.select("WHERE id = ?1", params![id])?;
        Ok(rows.pop())
    }

    pub fn delete(&self, id: u64) -> Result<()> {
        self.conn
            .execute("DELETE FROM jobs WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Delete every row of `kind`, open or finished. Returns how many went.
    pub fn delete_kind(&self, kind: &str) -> Result<usize> {
        Ok(self
            .conn
            .execute("DELETE FROM jobs WHERE kind = ?1", params![kind])?)
    }

    /// Every row, by id.
    pub fn load(&self) -> Result<Vec<JobRow>> {
        self.select("", [])
    }

    /// The rows a restarting daemon takes back: everything not yet
    /// terminal, plus the finished children of those (a parent's own
    /// result summarizes its children, so a parent held open needs them;
    /// one level suffices — a parent only finishes once every descendant
    /// has).
    pub fn load_open(&self) -> Result<Vec<JobRow>> {
        self.select(
            "WHERE state IN ('waiting', 'running')
                OR parent IN (SELECT id FROM jobs WHERE state IN ('waiting', 'running'))",
            [],
        )
    }

    fn select(&self, filter: &str, args: impl rusqlite::Params) -> Result<Vec<JobRow>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT id, kind, state, priority, submitted_by, parent, retries, account, params,
                    outcome, deferred, cancel_requested, submitted_at, updated_at,
                    started_at, finished_at
             FROM jobs {filter} ORDER BY id"
        ))?;
        let rows = stmt.query_map(args, |r| {
            Ok(JobRow {
                id: r.get(0)?,
                kind: r.get(1)?,
                state: r.get(2)?,
                priority: r.get(3)?,
                submitted_by: r.get(4)?,
                parent: r.get(5)?,
                retries: r.get(6)?,
                account: r.get(7)?,
                params: parse(r.get::<_, String>(8)?),
                outcome: r.get::<_, Option<String>>(9)?.map(parse),
                deferred: r.get::<_, Option<String>>(10)?.map(parse),
                cancel_requested: r.get(11)?,
                submitted_at: r.get(12)?,
                updated_at: r.get(13)?,
                started_at: r.get(14)?,
                finished_at: r.get(15)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// One row by id as a list names it ([`ListedJob`]).
    pub fn listed(&self, id: u64) -> Result<Option<ListedJob>> {
        let mut rows = self.list_where("id = ?1", params![id])?;
        Ok(rows.pop())
    }

    /// The first `limit` terminal rows of id `first` and after, by id, as a
    /// list names them: a daemon's list reads its own work from the first
    /// id it issued, a page at a time, the next page from one past the
    /// last id of this one; a page shorter than `limit` is the last. A
    /// range of the primary key, read without the bulk columns.
    pub fn listed_finished_from(&self, first: u64, limit: usize) -> Result<Vec<ListedJob>> {
        self.list_where(
            "id >= ?1 AND state IN ('done', 'failed', 'cancelled') ORDER BY id LIMIT ?2",
            params![first, limit],
        )
    }

    /// C166: the last `limit` terminal rows of id `first` and after and
    /// below `below`, newest first, as a list names them: a daemon's list
    /// page reads its own work down from the page's start, a read at a
    /// time, the next read below the last id of this one; a read shorter
    /// than `limit` is the last. A range of the primary key, read without
    /// the bulk columns. A `below` past SQLite's integer range is read as
    /// the top of it.
    pub fn listed_finished_below(
        &self,
        first: u64,
        below: u64,
        limit: usize,
    ) -> Result<Vec<ListedJob>> {
        let below = below.min(i64::MAX as u64);
        self.list_where(
            "id >= ?1 AND id < ?2 AND state IN ('done', 'failed', 'cancelled')
             ORDER BY id DESC LIMIT ?3",
            params![first, below, limit],
        )
    }

    /// C166: [`Self::listed_finished_below`]'s rows as their sizes alone
    /// ([`ListedSize`]), newest first: no column's text is returned, so a
    /// page is chosen without holding a row's params.
    pub fn finished_sizes_below(
        &self,
        first: u64,
        below: u64,
        limit: usize,
    ) -> Result<Vec<ListedSize>> {
        let below = below.min(i64::MAX as u64);
        self.sizes_where(
            "id >= ?1 AND id < ?2 AND state IN ('done', 'failed', 'cancelled')
             ORDER BY id DESC LIMIT ?3",
            params![first, below, limit],
        )
    }

    /// C166: the terminal rows among `ids` as their sizes alone, newest
    /// first, one primary-key lookup each.
    pub fn finished_sizes(&self, ids: &[u64]) -> Result<Vec<ListedSize>> {
        let mut rows = Vec::new();
        for &id in ids {
            rows.extend(self.sizes_where(
                "id = ?1 AND state IN ('done', 'failed', 'cancelled')",
                params![id],
            )?);
        }
        rows.sort_by_key(|row| std::cmp::Reverse(row.id));
        Ok(rows)
    }

    /// Sizes by `octet_length`, the bytes of a column's text, which SQLite
    /// counts without returning the text.
    fn sizes_where(&self, filter: &str, args: impl rusqlite::Params) -> Result<Vec<ListedSize>> {
        let mut stmt = self.conn.prepare_cached(&format!(
            "SELECT id, octet_length(params),
                    octet_length(kind) + octet_length(submitted_by)
                        + coalesce(octet_length(account), 0)
             FROM jobs WHERE {filter}"
        ))?;
        let rows = stmt.query_map(args, |r| {
            Ok(ListedSize {
                id: r.get(0)?,
                params: r.get(1)?,
                text: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// The terminal rows among `ids`, by id, as a list names them: a
    /// daemon's list reads what its restore brought back by the ids the
    /// restore took, one primary-key lookup each, never the rows between.
    pub fn listed_finished(&self, ids: &[u64]) -> Result<Vec<ListedJob>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT id, kind, state, priority, submitted_by, parent, retries, account, params,
                    submitted_at, started_at, finished_at
             FROM jobs WHERE id = ?1 AND state IN ('done', 'failed', 'cancelled')",
        )?;
        let mut rows = Vec::new();
        for &id in ids {
            if let Some(row) = stmt.query_row(params![id], listed_row).optional()? {
                rows.push(row);
            }
        }
        rows.sort_by_key(|row| row.id);
        Ok(rows)
    }

    fn list_where(&self, filter: &str, args: impl rusqlite::Params) -> Result<Vec<ListedJob>> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT id, kind, state, priority, submitted_by, parent, retries, account, params,
                    submitted_at, started_at, finished_at
             FROM jobs WHERE {filter}"
        ))?;
        let rows = stmt.query_map(args, listed_row)?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// The next id a new job gets: one past the largest ever issued, pruned
    /// rows included (`sqlite_sequence` remembers what the table forgot).
    pub fn next_id(&self) -> Result<u64> {
        let seq: Option<u64> = self
            .conn
            .query_row(
                "SELECT seq FROM sqlite_sequence WHERE name = 'jobs'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        Ok(seq.unwrap_or(0) + 1)
    }

    /// Delete terminal rows older than the retention for their state, as
    /// of `now` (unix seconds). A finished child of a still-open parent is
    /// live state, not history, and stays. Returns how many went.
    pub fn prune(&self, retention: Retention, now: i64) -> Result<usize> {
        let day = 86_400i64;
        let done_before = now - i64::from(retention.done_days) * day;
        let failed_before = now - i64::from(retention.failed_days) * day;
        let n = self.conn.execute(
            "DELETE FROM jobs
             WHERE ((state IN ('done', 'cancelled') AND updated_at < ?1)
                 OR (state = 'failed' AND updated_at < ?2))
               AND (parent IS NULL
                    OR parent NOT IN (SELECT id FROM jobs WHERE state IN ('waiting', 'running')))",
            params![done_before, failed_before],
        )?;
        Ok(n)
    }
}

/// One open job as the ledger holds it, for a reader with no daemon to
/// ask (C45): the identifying and restart-relevant columns, none of the
/// bulk ones. Serializes as the `persisted.jobs` entries of `acq jobs`
/// and the MCP's `list_jobs` when `running` is false.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PersistedJob {
    pub id: u64,
    pub kind: String,
    /// `waiting` or `running` — as recorded at the last write, which for
    /// `running` means "was running when the daemon left"; its successor
    /// decides what that becomes (C6).
    pub state: String,
    pub priority: u8,
    pub submitted_by: String,
    pub parent: Option<u64>,
    pub retries: u32,
    pub account: Option<String>,
    /// Verbatim, and public like `JobInfo::params` (C7).
    pub params: Value,
    pub cancel_requested: bool,
    pub submitted_at: i64,
    /// C163 (every time a document carries has its words beside it):
    /// `submitted_at` in words at the answer's time, where the answer's
    /// maker says it ([`PersistedJob::aged`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub submitted_at_age: Option<String>,
    pub updated_at: i64,
    /// C53: `updated_at` in words at the answer's time, where the
    /// answer's maker says it ([`PersistedJob::aged`]): `job_status`
    /// with no daemon, whose text says when its row was written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at_age: Option<String>,
    /// C165: the job's first start, absent until it runs (and from a row
    /// of schema v1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<i64>,
    /// C163: `started_at` in words at the answer's time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at_age: Option<String>,
    /// C165: when it became terminal, absent until it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<i64>,
    /// C163: `finished_at` in words at the answer's time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at_age: Option<String>,
}

impl PersistedJob {
    /// C53 and C163: the row with each of its times said at `now`, the
    /// answer's time; a time absent has no words.
    pub fn aged(mut self, now: i64) -> PersistedJob {
        let said = |at: Option<i64>| at.map(|at| crate::age::ago(now, Some(at)));
        self.submitted_at_age = said(Some(self.submitted_at));
        self.updated_at_age = said(Some(self.updated_at));
        self.started_at_age = said(self.started_at);
        self.finished_at_age = said(self.finished_at);
        self
    }
}

/// The queue as the ledger holds it, read with no daemon running (C45).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Persisted {
    /// Every non-terminal row, by id.
    pub jobs: Vec<PersistedJob>,
    /// When any row was last written (unix seconds): how old this
    /// picture is. `None` for a table with no rows at all.
    pub written_at: Option<i64>,
}

/// One job of any state as the ledger holds it, with its outcome once
/// terminal — what `acq status <id>` and `acq result <id>` answer with no
/// daemon to ask (C45): a finished job's result is on disk for as long as
/// the daemon's retention keeps it, and a reader should not need a daemon
/// started to read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PersistedRecord {
    /// The row; its `state` is any of the five, as recorded.
    pub job: PersistedJob,
    /// The outcome as the daemon wrote it (`{"outcome": …}`), `None`
    /// until the job is terminal.
    pub outcome: Option<Value>,
}

/// The world at `root` as an observer finds it (C83: creating nothing):
/// `None` when the root does not exist, an error for one that cannot be
/// resolved.
fn observed_world(root: &Path) -> Result<Option<crate::world::World>> {
    match crate::world::World::observe_at(root) {
        Ok(world) => Ok(Some(world)),
        Err(e) if e.absent => Ok(None),
        Err(e) => Err(anyhow::anyhow!("{e}")),
    }
}

impl Persisted {
    /// One job of the provider's ledger in this shell's world, or `None`
    /// when there is no ledger or it holds no such id. Same door and same
    /// errors as [`Persisted::observe`].
    pub fn observe_job(provider: &str, id: u64) -> Result<Option<PersistedRecord>> {
        Self::observe_job_at(&crate::world::intended_root(), provider, id)
    }

    /// C147, a ledger read takes the world it acts on:
    /// [`Persisted::observe_job`] in the world at `root`, the one a
    /// frontend captured, not the one the environment names now.
    pub fn observe_job_at(root: &Path, provider: &str, id: u64) -> Result<Option<PersistedRecord>> {
        match observed_world(root)? {
            Some(world) => Self::read_job(&world.provider_dir(provider), id),
            None => Ok(None),
        }
    }

    /// One job of the ledger under `dir`, read-only as [`Persisted::read`].
    pub fn read_job(dir: &Path, id: u64) -> Result<Option<PersistedRecord>> {
        let path = daemon_db_path(dir);
        if !path.exists() {
            return Ok(None);
        }
        let conn = open_read_only(&path)?;
        let context = || format!("reading job {id} in {}", path.display());
        let times = time_columns(&conn).with_context(context)?;
        conn.query_row(
            &format!(
                "SELECT id, kind, state, priority, submitted_by, parent, retries, account,
                        params, cancel_requested, submitted_at, updated_at, outcome, {times}
                 FROM jobs WHERE id = ?1"
            ),
            [id],
            |r| {
                Ok(PersistedRecord {
                    job: PersistedJob {
                        id: r.get(0)?,
                        kind: r.get(1)?,
                        state: r.get(2)?,
                        priority: r.get(3)?,
                        submitted_by: r.get(4)?,
                        parent: r.get(5)?,
                        retries: r.get(6)?,
                        account: r.get(7)?,
                        params: parse(r.get::<_, String>(8)?),
                        cancel_requested: r.get(9)?,
                        submitted_at: r.get(10)?,
                        updated_at: r.get(11)?,
                        submitted_at_age: None,
                        updated_at_age: None,
                        started_at: r.get(13)?,
                        started_at_age: None,
                        finished_at: r.get(14)?,
                        finished_at_age: None,
                    },
                    outcome: r.get::<_, Option<String>>(12)?.map(parse),
                })
            },
        )
        .optional()
        .with_context(context)
    }

    /// The provider's ledger in this shell's world, or `None` when there
    /// is nothing to read: no world root yet (an observer creates none,
    /// C83) or no `daemon.db` under it. Anything else that goes wrong
    /// — a root that is not a directory, a file that is not a database —
    /// is an error, never "no jobs" (C47).
    pub fn observe(provider: &str) -> Result<Option<Persisted>> {
        Self::observe_at(&crate::world::intended_root(), provider)
    }

    /// C147, a ledger read takes the world it acts on:
    /// [`Persisted::observe`] in the world at `root`, the one a frontend
    /// captured, not the one the environment names now.
    pub fn observe_at(root: &Path, provider: &str) -> Result<Option<Persisted>> {
        match observed_world(root)? {
            Some(world) => Self::read(&world.provider_dir(provider)),
            None => Ok(None),
        }
    }

    /// The ledger under `dir` (`daemon.db`, the daemon's store directory
    /// for a provider), or `None` when the file does not exist. Opened
    /// read-only: no schema is created and a missing table is an error.
    pub fn read(dir: &Path) -> Result<Option<Persisted>> {
        let path = daemon_db_path(dir);
        if !path.exists() {
            return Ok(None);
        }
        let conn = open_read_only(&path)?;
        let context = || format!("reading the queue in {}", path.display());
        let written_at: Option<i64> = conn
            .query_row("SELECT MAX(updated_at) FROM jobs", [], |r| r.get(0))
            .with_context(context)?;
        let times = time_columns(&conn).with_context(context)?;
        let mut stmt = conn
            .prepare(&format!(
                "SELECT id, kind, state, priority, submitted_by, parent, retries, account,
                        params, cancel_requested, submitted_at, updated_at, {times}
                 FROM jobs WHERE state IN ('waiting', 'running') ORDER BY id"
            ))
            .with_context(context)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(PersistedJob {
                    id: r.get(0)?,
                    kind: r.get(1)?,
                    state: r.get(2)?,
                    priority: r.get(3)?,
                    submitted_by: r.get(4)?,
                    parent: r.get(5)?,
                    retries: r.get(6)?,
                    account: r.get(7)?,
                    params: parse(r.get::<_, String>(8)?),
                    cancel_requested: r.get(9)?,
                    submitted_at: r.get(10)?,
                    updated_at: r.get(11)?,
                    submitted_at_age: None,
                    updated_at_age: None,
                    started_at: r.get(12)?,
                    started_at_age: None,
                    finished_at: r.get(13)?,
                    finished_at_age: None,
                })
            })
            .with_context(context)?;
        let jobs = rows
            .collect::<std::result::Result<Vec<_>, _>>()
            .with_context(context)?;
        Ok(Some(Persisted { jobs, written_at }))
    }

    /// Rows recorded `waiting`.
    pub fn waiting(&self) -> usize {
        self.jobs.iter().filter(|j| j.state == "waiting").count()
    }

    /// Rows recorded `running` when the daemon left.
    pub fn recorded_running(&self) -> usize {
        self.jobs.iter().filter(|j| j.state == "running").count()
    }
}

/// One [`ListedJob`] from a select of its nine leading columns and its
/// three times.
fn listed_row(r: &rusqlite::Row) -> rusqlite::Result<ListedJob> {
    Ok(ListedJob {
        id: r.get(0)?,
        kind: r.get(1)?,
        state: r.get(2)?,
        priority: r.get(3)?,
        submitted_by: r.get(4)?,
        parent: r.get(5)?,
        retries: r.get(6)?,
        account: r.get(7)?,
        params: parse(r.get::<_, String>(8)?),
        submitted_at: r.get(9)?,
        started_at: r.get(10)?,
        finished_at: r.get(11)?,
    })
}

fn parse(text: String) -> Value {
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

#[cfg(test)]
#[path = "../unit/tests/jobs.rs"]
mod tests;
