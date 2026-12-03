use super::*;
use crate::Store;

fn row(slot: &str, key: &[u8], value: &[u8]) -> Kept {
    Kept {
        slot: slot.into(),
        key: key.to_vec(),
        value: value.to_vec(),
    }
}

/// Everything kept under `kind`, in slot order, and whether the read
/// reached its end.
fn kept(s: &Store, kind: &str) -> (Vec<Kept>, bool) {
    let mut rows = Vec::new();
    let whole = s.kept_each(kind, |slot, key, value| rows.push(row(slot, key, value)));
    rows.sort_by(|a, b| a.slot.cmp(&b.slot));
    (rows, whole)
}

#[test]
fn a_value_is_kept_under_its_kind_and_slot_and_replaced_there() {
    let s = Store::open_memory().unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
    assert!(s.keep(
        "search",
        &[row("t1", b"k1", b"one"), row("t2", b"k2", &[0, 255, 7])]
    ));
    assert!(s.keep("other", &[row("t1", b"k9", b"another's")]));
    assert!(s.keep("search", &[row("t1", b"k3", b"")]));
    assert_eq!(
        kept(&s, "search").0,
        [row("t1", b"k3", b""), row("t2", b"k2", &[0, 255, 7])]
    );
    assert_eq!(kept(&s, "other").0, [row("t1", b"k9", b"another's")]);
    // nothing to keep is kept, whatever the file
    assert!(s.keep("search", &[]));
    assert!(s.forget_kept());
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
    assert_eq!(kept(&s, "other"), (Vec::new(), true));
}

/// C212 — the file is beside the facts, under `derived/`, by the facts file's
/// name; a second handle on the facts, the read-only door's included,
/// reads what the first kept and keeps its own; and the facts file holds
/// none of it.
#[test]
fn the_kept_file_is_beside_the_facts_and_every_door_reads_and_writes_it() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("mock").join("Alice_1234.db");
    let first = Store::open(&facts).unwrap();
    assert!(first.keep("search", &[row("t1", b"k1", b"one")]));
    let file = dir
        .path()
        .join("mock")
        .join("derived")
        .join("Alice_1234.db");
    assert!(file.is_file());
    assert_eq!(path_beside(&facts).as_deref(), Some(file.as_path()));
    let reader = Store::open_read_only(&facts).unwrap();
    assert_eq!(kept(&reader, "search").0, [row("t1", b"k1", b"one")]);
    assert!(reader.keep("search", &[row("t2", b"k2", b"two")]));
    assert_eq!(kept(&first, "search").0.len(), 2);
    let tables: Vec<String> = first
        .conn
        .prepare("SELECT name FROM sqlite_schema WHERE name LIKE '%kept%'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(tables.is_empty(), "{tables:?}");
}

#[test]
fn a_rebuild_drops_what_was_kept() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let mut s = Store::open(&facts).unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    s.rebuild().unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
    assert_eq!(
        kept(&Store::open(&facts).unwrap(), "search"),
        (Vec::new(), true)
    );
}

/// A kept file another build wrote in another shape is emptied and made
/// again, never read and never an error.
#[test]
fn a_kept_file_at_another_version_is_emptied() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    {
        let s = Store::open(&facts).unwrap();
        assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    }
    let file = path_beside(&facts).unwrap();
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch(
            "DROP TABLE kept; CREATE TABLE kept (slot TEXT, other INTEGER);
             INSERT INTO kept VALUES ('t1', 5); PRAGMA user_version = 99;",
        )
        .unwrap();
    let s = Store::open(&facts).unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
    assert!(s.keep("search", &[row("t1", b"k2", b"two")]));
    assert_eq!(kept(&s, "search").0, [row("t1", b"k2", b"two")]);
}

/// C212 — a kept file that cannot be had is a miss at every call, and the facts
/// are read as ever: what is no SQLite file, a folder where the file
/// would be, and a file where its folder would be.
#[test]
fn a_kept_file_that_cannot_be_opened_is_a_miss_and_never_an_error() {
    for spoil in [0, 1, 2] {
        let dir = tempfile::tempdir().unwrap();
        let facts = dir.path().join("a.db");
        drop(Store::open(&facts).unwrap());
        let file = path_beside(&facts).unwrap();
        match spoil {
            0 => {
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(
                    &file,
                    b"this is no database, and is longer than a header: ".repeat(40),
                )
                .unwrap();
            }
            1 => std::fs::create_dir_all(&file).unwrap(),
            _ => std::fs::write(file.parent().unwrap(), b"a file where a folder goes").unwrap(),
        }
        let s = Store::open(&facts).unwrap();
        assert_eq!(
            kept(&s, "search"),
            (Vec::new(), false),
            "spoiled as {spoil}"
        );
        assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
        // a file that is no database is removed when asked to be
        // dropped (a rebuild's remedy); what is no file is left
        assert_eq!(s.forget_kept(), spoil == 0, "spoiled as {spoil}");
        assert!(s.revision().is_ok());
    }
}

/// C212 — a reader is handed a slot's value only where it asks for the
/// slot with the key kept there, each at its place in what was asked;
/// a slot not asked, another kind's, and one under another key hand
/// over nothing, and asking for nothing reads nothing.
#[test]
fn a_value_is_handed_over_only_to_the_slot_and_key_asked() {
    let s = Store::open_memory().unwrap();
    assert!(s.keep(
        "search",
        &[
            row("t1", b"k1", b"one"),
            row("t2", b"k2", b"two"),
            row("t3", b"k3", b"three")
        ]
    ));
    assert!(s.keep("other", &[row("t4", b"k4", b"another's")]));
    let asked: [(&str, &[u8]); 5] = [
        ("t3", b"k3"),
        ("t2", b"stale"),
        ("absent", b"k1"),
        ("t4", b"k4"),
        ("t1", b"k1"),
    ];
    let mut handed = Vec::new();
    assert!(s.kept("search", asked, |n, value| handed.push((n, value.to_vec()))));
    assert_eq!(handed, [(0, b"three".to_vec()), (4, b"one".to_vec())]);
    let none: [(&str, &[u8]); 0] = [];
    assert!(s.kept("search", none, |_, _| panic!("nothing was asked")));
}

/// Every file of `dir`, by its name, with its bytes.
#[cfg(unix)]
fn files(dir: &std::path::Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .map(|path| {
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                std::fs::read(&path).unwrap(),
            )
        })
        .collect()
}

/// C212 — nothing is written to a file that is not the kept file. Where
/// `derived` is a link to the folder it is in, the kept file's path is
/// the facts file's: a reader keeps nothing and is handed nothing, the
/// facts file is byte for byte what it was, and it opens as before.
#[cfg(unix)]
#[test]
fn a_kept_path_that_is_the_facts_file_is_never_written() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    drop(Store::open(&facts).unwrap());
    std::os::unix::fs::symlink(".", dir.path().join("derived")).unwrap();
    let before = files(dir.path());
    {
        let s = Store::open_read_only(&facts).unwrap();
        assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
        assert_eq!(kept(&s, "search").0, []);
        assert!(s.forget_kept(), "nothing of ours is there to drop");
    }
    // beside it, only what SQLite makes to read a file in WAL mode
    let after = files(dir.path());
    assert_eq!(after["a.db"], before["a.db"], "the facts file was written");
    for (name, bytes) in after.iter().filter(|(name, _)| !before.contains_key(*name)) {
        assert!(
            name == "a.db-shm" || (name == "a.db-wal" && bytes.is_empty()),
            "{name} is new, {} bytes",
            bytes.len()
        );
    }
    let mut s = Store::open(&facts).unwrap();
    s.rebuild().unwrap();
    assert!(s.revision().is_ok());
}

/// C212 — nor is anything written to another program's file that stands
/// where the kept file would: it is a miss, and byte for byte what it
/// was.
#[test]
fn a_kept_path_that_is_anothers_file_is_never_written() {
    let other = tempfile::tempdir().unwrap();
    let facts = other.path().join("a.db");
    drop(Store::open(&facts).unwrap());
    let file = path_beside(&facts).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch(
            "CREATE TABLE theirs (x); INSERT INTO theirs VALUES (1); PRAGMA user_version = 7;",
        )
        .unwrap();
    let theirs = std::fs::read(&file).unwrap();
    let s = Store::open(&facts).unwrap();
    assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
    assert_eq!(std::fs::read(&file).unwrap(), theirs);
}

/// C212 — a rebuild that could not drop what was kept says so, and never
/// answers as one that did: while another writer holds the kept file the
/// columns are re-extracted and the rebuild is an error in words; run
/// again once the writer is done, it drops them.
#[test]
fn a_rebuild_that_cannot_drop_what_was_kept_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let mut s = Store::open(&facts).unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    let holder = rusqlite::Connection::open(path_beside(&facts).unwrap()).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let e = s.rebuild().unwrap_err().to_string();
    assert!(
        e.contains("could not be dropped") && e.contains("again"),
        "{e}"
    );
    assert_eq!(kept(&s, "search").0.len(), 1);
    holder.execute_batch("ROLLBACK").unwrap();
    s.rebuild().unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
}

/// C212 — a kept file that is no database is a miss to every reader, and
/// a rebuild puts it right: the file is removed, and the next reader
/// keeps again.
#[test]
fn a_rebuild_removes_a_kept_file_that_is_no_database() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    drop(Store::open(&facts).unwrap());
    let file = path_beside(&facts).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        b"this is no database, and is longer than a header: ".repeat(40),
    )
    .unwrap();
    let mut s = Store::open(&facts).unwrap();
    assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
    s.rebuild().unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    assert_eq!(kept(&s, "search").0, [row("t1", b"k1", b"one")]);
}

/// C212 — a kept file that could not be had at one call is asked for
/// again at the next: a store that met another's lock while the file was
/// being made keeps once the other is done.
#[test]
fn a_kept_file_that_could_not_be_opened_once_is_opened_at_the_next_call() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let s = Store::open(&facts).unwrap();
    let file = path_beside(&facts).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let holder = rusqlite::Connection::open(&file).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE").unwrap();
    assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
    holder.execute_batch("ROLLBACK").unwrap();
    drop(holder);
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    assert_eq!(kept(&s, "search").0, [row("t1", b"k1", b"one")]);
}
