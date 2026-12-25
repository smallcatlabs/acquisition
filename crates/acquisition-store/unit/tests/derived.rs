use super::*;
use crate::{FactsWriter, Store};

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
    let s = FactsWriter::open_memory().unwrap();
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
    assert!(s.forget_kept().is_ok());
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
    let first = FactsWriter::open(&facts).unwrap();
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

/// C212 — a call that asks for nothing and one that keeps nothing open
/// no file: a reader that had every location already makes none.
#[test]
fn nothing_asked_and_nothing_kept_opens_no_file() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let s = FactsWriter::open(&facts).unwrap();
    let none: [(&str, &[u8]); 0] = [];
    assert!(s.kept("search", none, |_, _| panic!("nothing was asked")));
    assert!(s.keep("search", &[]));
    assert!(!path_beside(&facts).unwrap().exists());
    assert!(!dir.path().join("derived").exists());
}

#[test]
fn a_rebuild_drops_what_was_kept() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let mut s = FactsWriter::open(&facts).unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    s.rebuild().unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
    assert_eq!(
        kept(&FactsWriter::open(&facts).unwrap(), "search"),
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
        let s = FactsWriter::open(&facts).unwrap();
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
    let s = FactsWriter::open(&facts).unwrap();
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
        drop(FactsWriter::open(&facts).unwrap());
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
        let s = FactsWriter::open(&facts).unwrap();
        assert_eq!(
            kept(&s, "search"),
            (Vec::new(), false),
            "spoiled as {spoil}"
        );
        assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
        assert!(s.forget_kept().is_err(), "spoiled as {spoil}");
        assert!(s.revision().is_ok());
    }
}

/// C212 — a reader is handed a slot's value only where it asks for the
/// slot with the key kept there, each at its place in what was asked;
/// a slot not asked, another kind's, and one under another key hand
/// over nothing, and asking for nothing reads nothing.
#[test]
fn a_value_is_handed_over_only_to_the_slot_and_key_asked() {
    let s = FactsWriter::open_memory().unwrap();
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

/// C212 — and no byte of a slot not asked is read: beside a value that
/// is no bytes at all, which no read of every slot gets past, the slot
/// asked is handed over and the read ends well.
#[test]
fn a_slot_not_asked_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let s = FactsWriter::open(&facts).unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    rusqlite::Connection::open(path_beside(&facts).unwrap())
        .unwrap()
        .execute(
            "INSERT INTO kept (kind, slot, key, value) VALUES ('search', 'odd', x'6b', 'a text')",
            [],
        )
        .unwrap();
    assert!(!s.kept_each("search", |_, _, _| {}), "every slot read");
    let asked: [(&str, &[u8]); 1] = [("t1", b"k1")];
    let mut handed = Vec::new();
    assert!(s.kept("search", asked, |n, value| handed.push((n, value.to_vec()))));
    assert_eq!(handed, [(0, b"one".to_vec())]);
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
/// facts file is byte for byte what it was, and a rebuild says the
/// path is no kept file.
#[cfg(unix)]
#[test]
fn a_kept_path_that_is_the_facts_file_is_never_written() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    drop(FactsWriter::open(&facts).unwrap());
    std::os::unix::fs::symlink(".", dir.path().join("derived")).unwrap();
    let before = files(dir.path());
    {
        let s = Store::open_read_only(&facts).unwrap();
        assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
        assert_eq!(kept(&s, "search").0, []);
        assert!(s.forget_kept().is_err());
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
    // a rebuild says what is in the way, and never to move the facts
    let mut s = FactsWriter::open(&facts).unwrap();
    let e = format!("{:#}", s.rebuild().unwrap_err());
    assert!(e.contains("is not this store's kept file"), "{e}");
    assert!(s.revision().is_ok());
    drop(s);
    std::fs::remove_file(dir.path().join("derived")).unwrap();
    let mut s = FactsWriter::open(&facts).unwrap();
    s.rebuild().unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
}

/// C212 — nor is anything written to another program's file that stands
/// where the kept file would: it is a miss, and byte for byte what it
/// was.
#[test]
fn a_kept_path_that_is_anothers_file_is_never_written() {
    let other = tempfile::tempdir().unwrap();
    let facts = other.path().join("a.db");
    drop(FactsWriter::open(&facts).unwrap());
    let file = path_beside(&facts).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    rusqlite::Connection::open(&file)
        .unwrap()
        .execute_batch(
            "CREATE TABLE theirs (x); INSERT INTO theirs VALUES (1); PRAGMA user_version = 7;",
        )
        .unwrap();
    let theirs = std::fs::read(&file).unwrap();
    let s = FactsWriter::open(&facts).unwrap();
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
    let mut s = FactsWriter::open(&facts).unwrap();
    assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    let holder = rusqlite::Connection::open(path_beside(&facts).unwrap()).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let e = format!("{:#}", s.rebuild().unwrap_err());
    assert!(
        e.contains("could not be dropped") && e.contains("run the rebuild again"),
        "{e}"
    );
    assert_eq!(kept(&s, "search").0.len(), 1);
    holder.execute_batch("ROLLBACK").unwrap();
    s.rebuild().unwrap();
    assert_eq!(kept(&s, "search"), (Vec::new(), true));
}

/// C212 — a rebuild removes nothing and writes to nothing it has not
/// proven its own. Where what stands at the kept file's path is no
/// database, or another's, or one somebody emptied, the rebuild is an
/// error that names the file and says what it is, the file is byte for
/// byte what it was with nothing made beside it, and once it is gone
/// the next reader keeps.
#[test]
fn a_rebuild_names_a_file_it_cannot_drop_and_leaves_it_as_it_stands() {
    let anothers = |file: &std::path::Path| {
        // as the kept file was before it carried an id: a table of the
        // name, a version, and nothing that says whose it is
        rusqlite::Connection::open(file)
            .unwrap()
            .execute_batch(
                "CREATE TABLE kept (kind TEXT, slot TEXT, key BLOB, value BLOB);
                 PRAGMA user_version = 1;",
            )
            .unwrap();
    };
    let no_database = |file: &std::path::Path| {
        std::fs::write(
            file,
            b"somebody's notes, and longer than a header: ".repeat(40),
        )
        .unwrap();
    };
    // a database somebody emptied: no table, no stamp, and not no bytes
    let emptied = |file: &std::path::Path| {
        rusqlite::Connection::open(file)
            .unwrap()
            .execute_batch("CREATE TABLE t (x); DROP TABLE t;")
            .unwrap();
        assert!(std::fs::metadata(file).unwrap().len() > 0);
    };
    let spoils: [&dyn Fn(&std::path::Path); 3] = [&anothers, &no_database, &emptied];
    for spoil in spoils {
        let dir = tempfile::tempdir().unwrap();
        let facts = dir.path().join("a.db");
        drop(FactsWriter::open(&facts).unwrap());
        let file = path_beside(&facts).unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        spoil(&file);
        let before = std::fs::read(&file).unwrap();
        let mut s = FactsWriter::open(&facts).unwrap();
        assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
        let e = format!("{:#}", s.rebuild().unwrap_err());
        assert!(
            e.contains(&file.display().to_string()) && e.contains("is not this store's kept file"),
            "{e}"
        );
        assert_eq!(std::fs::read(&file).unwrap(), before);
        assert_eq!(
            std::fs::read_dir(file.parent().unwrap()).unwrap().count(),
            1,
            "something was made beside it"
        );
        std::fs::remove_file(&file).unwrap();
        s.rebuild().unwrap();
        assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    }
}

/// C212 — a kept file of ours that lost its table, or holds one of
/// another shape, is made again: a rebuild empties it, and the next
/// reader keeps and is handed what it kept.
#[test]
fn a_kept_file_of_ours_without_its_table_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    {
        let s = FactsWriter::open(&facts).unwrap();
        assert!(s.keep("search", &[row("t1", b"k1", b"one")]));
    }
    for broken in [
        "DROP TABLE kept;",
        "DROP TABLE kept; CREATE TABLE kept (x);",
    ] {
        rusqlite::Connection::open(path_beside(&facts).unwrap())
            .unwrap()
            .execute_batch(broken)
            .unwrap();
        let mut s = FactsWriter::open(&facts).unwrap();
        s.rebuild().unwrap();
        assert!(s.keep("search", &[row("t1", b"k2", b"two")]), "{broken}");
        assert_eq!(kept(&s, "search").0, [row("t1", b"k2", b"two")]);
        let asked: [(&str, &[u8]); 1] = [("t1", b"k2")];
        let mut handed = Vec::new();
        assert!(s.kept("search", asked, |n, value| handed.push((n, value.to_vec()))));
        assert_eq!(handed, [(0, b"two".to_vec())]);
    }
}

/// C212 — another's database that an interrupted write left to be
/// recovered is not recovered by us: reading whose it is writes nothing,
/// so the file and its journal are byte for byte what they were, and it
/// is a miss.
#[test]
fn anothers_database_left_mid_write_is_not_recovered_by_a_reader() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    drop(FactsWriter::open(&facts).unwrap());
    let file = path_beside(&facts).unwrap();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // a database of another program, caught with its rollback journal
    // hot: copied while a transaction that spilled to disk is open
    let theirs = dir.path().join("theirs.db");
    let writer = rusqlite::Connection::open(&theirs).unwrap();
    writer
        .execute_batch(
            "PRAGMA journal_mode = DELETE; PRAGMA synchronous = OFF; PRAGMA cache_size = 1;
             CREATE TABLE theirs (x); INSERT INTO theirs VALUES (zeroblob(100000));
             BEGIN; UPDATE theirs SET x = randomblob(100000); INSERT INTO theirs VALUES (randomblob(200000));",
        )
        .unwrap();
    let journal = |db: &std::path::Path| {
        let mut name = db.as_os_str().to_owned();
        name.push("-journal");
        std::path::PathBuf::from(name)
    };
    assert!(
        journal(&theirs).is_file(),
        "the writer left no journal to copy"
    );
    std::fs::copy(&theirs, &file).unwrap();
    std::fs::copy(journal(&theirs), journal(&file)).unwrap();
    drop(writer);
    let before = (
        std::fs::read(&file).unwrap(),
        std::fs::read(journal(&file)).unwrap(),
    );
    let s = FactsWriter::open(&facts).unwrap();
    assert!(!s.keep("search", &[row("t1", b"k1", b"one")]));
    assert_eq!(kept(&s, "search").0, []);
    assert!(journal(&file).is_file(), "the journal was played back");
    assert!(
        (
            std::fs::read(&file).unwrap(),
            std::fs::read(journal(&file)).unwrap()
        ) == before,
        "another's database was written"
    );
}

/// C212 — a kept file that could not be had at one call is asked for
/// again at the next: a store that met another's lock while the file was
/// being made keeps once the other is done.
#[test]
fn a_kept_file_that_could_not_be_opened_once_is_opened_at_the_next_call() {
    let dir = tempfile::tempdir().unwrap();
    let facts = dir.path().join("a.db");
    let s = FactsWriter::open(&facts).unwrap();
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
