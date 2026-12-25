//! A checked copy of one SQLite file, the one mechanism under every
//! backup and every restore (C35, backup is a store-managed snapshot;
//! C201, the history in an account's facts is state the tool keeps).
//!
//! `copy_checked` writes a consistent snapshot of an open connection's
//! file where nothing stands: [`crate::annotations::Annotations::export`]
//! and [`crate::Store::export`] are it for the intent files and the
//! facts, and a restore is the same copy pointed back, from a backup's
//! file opened through its read-only door to the store's path; a
//! backup's facts file through [`FactsCopy`], which takes it at any
//! version the writing door migrates.
//!
//! A raw file copy under WAL is no backup, and neither is a file written
//! beside another file's log: a `-wal` left by a file moved aside would be
//! replayed into the copy at its next open. So a destination stands when
//! the file or either of its companions does ([`standing`]), and nothing
//! is written there.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

/// The file at `path` and the two companions SQLite keeps beside it under
/// WAL, `-wal` and `-shm`, in that order: what a person moves aside
/// together.
pub fn sqlite_files(path: &Path) -> [PathBuf; 3] {
    let with = |suffix: &str| {
        let mut name = path.as_os_str().to_owned();
        name.push(suffix);
        PathBuf::from(name)
    };
    [path.to_path_buf(), with("-wal"), with("-shm")]
}

/// Which of [`sqlite_files`] stand at `path`: the destination is taken if
/// any is. A file whose presence cannot be told is counted as standing,
/// never taken for absent.
pub fn standing(path: &Path) -> Vec<PathBuf> {
    sqlite_files(path)
        .into_iter()
        .filter(|file| file.try_exists().unwrap_or(true))
        .collect()
}

/// A consistent snapshot of `conn`'s file at `dest`, via SQLite's
/// `VACUUM INTO`, published atomically, or why not. `VACUUM INTO` writes
/// its file directly and never fsyncs it, so an interrupted copy would
/// leave a partial file that both looks whole and blocks every retry. The
/// copy is therefore written to a partial named for this invocation
/// (`<dest>.partial-<pid>-<n>-<nanos>`, so two copies never share or
/// remove each other's), checked with `quick_check`, fsynced, then
/// published by `hard_link`, which the kernel refuses if `dest` appeared
/// meanwhile: two copies to one destination end with one file and one
/// `AlreadyExists`, never a replaced file. Only on a filesystem without
/// hard links does a `rename` stand in, and that fallback is the one
/// place a simultaneous copy could still replace another's. On unix the
/// publish ends with the directory synced, so the link is durable as the
/// file is; Windows cannot sync a directory and the publish stands
/// unsynced there. Refused as `AlreadyExists` before anything is written
/// where any of [`sqlite_files`] stands at `dest`; the partial is removed
/// either way. The copy is in rollback-journal mode: reading it leaves no
/// `-wal` beside it, and the store's writing door makes it WAL at its
/// first open.
pub(crate) fn copy_checked(conn: &Connection, dest: &Path) -> std::io::Result<()> {
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let exists = |found: &Path| {
        std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            match found == dest {
                true => format!("{} exists; a copy never overwrites a file", dest.display()),
                false => format!(
                    "{} stands beside {}; a copy is never written beside another file's log",
                    found.display(),
                    dest.display()
                ),
            },
        )
    };
    if let Some(found) = standing(dest).first() {
        return Err(exists(found));
    }
    // The partial's name is unique per process and per copy within it:
    // the clock alone is not — two threads copying within one tick
    // (microseconds on macOS) shared a name, one VACUUM failed on the
    // other's file and its cleanup removed that file before it was
    // published, so both were refused (the C35 race test, one run in
    // twelve).
    static COPIES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let mut partial = dest.as_os_str().to_owned();
    partial.push(format!(
        ".partial-{}-{}-{}",
        std::process::id(),
        COPIES.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let partial = PathBuf::from(partial);
    let published = copy_to(conn, &partial).and_then(|()| {
        publish(std::fs::hard_link(&partial, dest), &partial, dest, &exists)
            .and_then(|()| crate::sync_dir(dest.parent()))
    });
    let _ = std::fs::remove_file(&partial);
    published
}

/// The partial given its name, `linked` being what a hard link to it
/// answered. A drive without hard links (FAT, exFAT) refuses one in words
/// that differ by system, so any failure but a file standing there is
/// answered by a rename, guarded by a last look.
fn publish(
    linked: std::io::Result<()>,
    partial: &Path,
    dest: &Path,
    exists: &dyn Fn(&Path) -> std::io::Error,
) -> std::io::Result<()> {
    match linked {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(exists(dest)),
        Err(_) => match standing(dest).first() {
            Some(found) => Err(exists(found)),
            None => std::fs::rename(partial, dest),
        },
    }
}

/// The copy itself: vacuumed into `partial`, integrity-checked through
/// a fresh connection, and fsynced.
fn copy_to(conn: &Connection, partial: &Path) -> std::io::Result<()> {
    let sql = |e: rusqlite::Error| std::io::Error::other(e.to_string());
    conn.execute("VACUUM INTO ?1", [partial.to_string_lossy()])
        .map_err(sql)?;
    let verdict: String = Connection::open(partial)
        .and_then(|c| c.query_row("PRAGMA quick_check", [], |r| r.get(0)))
        .map_err(sql)?;
    if verdict != "ok" {
        return Err(std::io::Error::other(format!(
            "the copy {} failed its integrity check: {verdict}",
            partial.display()
        )));
    }
    // Opened for writing: Windows refuses to flush a read-only handle.
    std::fs::OpenOptions::new()
        .write(true)
        .open(partial)?
        .sync_all()
}

/// A backup's facts file, opened through the restore's door: read-only,
/// as [`crate::Store::open_read_only`] opens a file, but at any version
/// the store's writing door migrates (the released format to this
/// build's), since a backup made by an earlier build is put back as it
/// was made. Nothing is written to it. It holds only the reads a
/// restore's checks make, each one every such version answers; the copy
/// a restore puts back keeps the backup's version, and the writing door
/// migrates it at its first open (C124: who migrates is unchanged).
pub struct FactsCopy {
    conn: Connection,
}

/// What a facts file holds of its history, counted: the items on record
/// now, the items since removed, and the item events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactsHistory {
    pub items: i64,
    pub items_removed: i64,
    pub events: i64,
}

impl FactsCopy {
    /// The file at `path`, or the read-only door's refusal of it: a file
    /// stamped below the released format, or newer than this build, or
    /// unstamped beside tables, is refused and left as found.
    ///
    /// So is a file that lacks a table the schema declares: every version
    /// this door takes holds them all (no table was added since the
    /// released format), SQLite's own check passes without one, and a
    /// store put back without one fails at its next read.
    pub fn open(path: &Path) -> anyhow::Result<FactsCopy> {
        let conn = crate::read_only_connection(path, crate::FACT_SCHEMA_FLOOR)?;
        for table in schema_tables() {
            let held: bool = conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = ?1)",
                [table],
                |r| r.get(0),
            )?;
            if !held {
                anyhow::bail!(
                    "{} lacks the `{table}` table every facts file holds",
                    path.display()
                );
            }
        }
        Ok(FactsCopy { conn })
    }

    /// `PRAGMA quick_check`: `None` where it passes, what it found
    /// otherwise.
    pub fn quick_check(&self) -> anyhow::Result<Option<String>> {
        Ok(quick_check(&self.conn)?)
    }

    /// The uuids of the accounts whose profile the file records, in order.
    pub fn account_uuids(&self) -> anyhow::Result<Vec<String>> {
        Ok(crate::account_uuids_in(&self.conn)?)
    }

    /// What the file holds of its history, as `store status` counts it,
    /// in one read.
    pub fn history(&self) -> anyhow::Result<FactsHistory> {
        Ok(crate::history_in(&self.conn)?)
    }

    /// The file copied to `dest` through the one checked copy, at its own
    /// version: refused where anything stands at `dest`.
    pub fn export(&self, dest: &Path) -> anyhow::Result<()> {
        Ok(copy_checked(&self.conn, dest)?)
    }
}

/// The tables `schema.sql` declares, in its order: the schema's own text
/// is the list, so a table added there is one a backup is held to.
pub(crate) fn schema_tables() -> impl Iterator<Item = &'static str> {
    crate::SCHEMA.lines().filter_map(|line| {
        line.strip_prefix("CREATE TABLE IF NOT EXISTS ")?
            .split_whitespace()
            .next()
    })
}

/// `PRAGMA quick_check` on an open connection, `ok` or what it found:
/// a backup's file is checked before a restore writes anything.
pub(crate) fn quick_check(conn: &Connection) -> rusqlite::Result<Option<String>> {
    let verdict: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    Ok((verdict != "ok").then_some(verdict))
}

#[cfg(test)]
#[path = "../unit/tests/backup.rs"]
mod tests;
