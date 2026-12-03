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
    let whole = s.kept(kind, |slot, key, value| rows.push(row(slot, key, value)));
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
        assert!(!s.forget_kept());
        assert!(s.revision().is_ok());
    }
}
