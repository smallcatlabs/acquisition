use super::*;

/// A row an index file written before ids holds: a name and no id. No
/// function writes one (a session has its account's id, C210), so a test
/// puts it where such a file would have.
fn leftover(idx: &mut Index, username: &str, persisted: bool, at: i64) {
    idx.entries.push(AccountEntry {
        username: username.into(),
        last_login: at,
        persisted,
        uuid: None,
        keyring_names: Vec::new(),
        facts_file: None,
    });
    idx.save().unwrap();
}

/// The entry now named `username`, for a test whose question is the name
/// a row carries; the index itself finds no row by its name alone.
fn named<'a>(idx: &'a Index, username: &str) -> Option<&'a AccountEntry> {
    idx.entries.iter().find(|e| e.username == username)
}

#[test]
fn round_trip_and_resolution() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    assert_eq!(idx.resolve(None), Err(Resolve::Empty));
    leftover(&mut idx, "Alice#1234", true, 10);
    assert_eq!(idx.resolve(None).unwrap().username, "Alice#1234");
    leftover(&mut idx, "Bob#0001", false, 20);
    assert!(matches!(idx.resolve(None), Err(Resolve::Ambiguous(ref v)) if v.len() == 2));
    assert_eq!(idx.resolve(Some("alice")).unwrap().username, "Alice#1234");
    assert_eq!(
        idx.resolve(Some("Alice#1234")).unwrap().username,
        "Alice#1234"
    );
    assert_eq!(
        idx.resolve(Some("Ali")),
        Err(Resolve::NotFound("Ali".into()))
    );
    idx.record_login("Bob#0001", "u-bob", false, 20, &[])
        .unwrap();
    assert_eq!(idx.resolve(Some("u-bob")).unwrap().username, "Bob#0001");
    // Reload from disk: same content; persisted order is by recency.
    let idx = Index::load(dir).unwrap();
    assert_eq!(idx.entries().len(), 2);
    assert_eq!(
        idx.persisted()
            .iter()
            .map(|e| e.username.as_str())
            .collect::<Vec<_>>(),
        vec!["Alice#1234"]
    );
    let mut idx = idx;
    idx.record_login("Bob#0001", "u-bob", true, 30, &[])
        .unwrap();
    assert_eq!(idx.persisted()[0].username, "Bob#0001");
    idx.settle_keyring_names("u-bob", "Bob#0001", &[], &[], Some(false))
        .unwrap();
    assert_eq!(idx.persisted().len(), 1);
    assert_eq!(
        account_path(dir, "Alice#1234").file_name().unwrap(),
        "Alice_1234.db"
    );
}

#[test]
fn record_login_requires_the_uuid_and_follows_renames() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Alice#1234", "u-alice", true, 10, &[])
        .unwrap();
    let e = named(&idx, "Alice#1234").unwrap();
    assert_eq!((e.uuid.as_deref(), e.persisted), (Some("u-alice"), true));
    assert_eq!(idx.resolve(Some("u-alice")).unwrap().username, "Alice#1234");
    // A later login with the same uuid under a new name is a rename:
    // the mapping updates, no second entry appears.
    idx.record_login("Alicia#9999", "u-alice", true, 20, &[])
        .unwrap();
    assert_eq!(idx.entries().len(), 1);
    assert_eq!(
        idx.resolve(Some("u-alice")).unwrap().username,
        "Alicia#9999"
    );
    assert!(named(&idx, "Alice#1234").is_none());
    // C201: the renamed entry keeps the facts file it had, and names it.
    let alicia = named(&idx, "Alicia#9999").unwrap();
    assert_eq!(alicia.facts_path(dir), account_path(dir, "Alice#1234"));
    assert_eq!(alicia.facts_file.as_deref(), Some("Alice_1234.db"));
    // A pre-uuid leftover entry gains its uuid in place.
    leftover(&mut idx, "Bob#0001", true, 30);
    assert!(named(&idx, "Bob#0001").unwrap().uuid.is_none());
    idx.record_login("Bob#0001", "u-bob", true, 40, &[])
        .unwrap();
    assert_eq!(idx.entries().len(), 2);
    assert_eq!(
        named(&idx, "Bob#0001").unwrap().uuid.as_deref(),
        Some("u-bob")
    );
    // A rename onto a name a uuid-less leftover holds drops the twin.
    leftover(&mut idx, "Cleo#0002", false, 50);
    idx.record_login("Cleo#0002", "u-alice", true, 60, &[])
        .unwrap();
    let cleos: Vec<_> = idx
        .entries()
        .iter()
        .filter(|e| e.username == "Cleo#0002")
        .collect();
    assert_eq!(cleos.len(), 1);
    assert_eq!(cleos[0].uuid.as_deref(), Some("u-alice"));
    assert_eq!(cleos[0].facts_path(dir), account_path(dir, "Alice#1234"));
}

/// C201: two accounts never share a facts file, and an account that has
/// one keeps it. A (`Old#1`) and B (`New#2`) log in; B is renamed `Else#3`
/// and keeps `New_2.db`; A is then renamed `New#2` and keeps `Old_1.db`,
/// never the file B holds; and C, a new account taking `Old#1`, whose
/// file A holds, gets a file made from its uuid; so does D, taking
/// `old#1`, whose file differs from A's only in case. Each entry's file,
/// read back from disk, is its own.
#[test]
fn c201_two_accounts_never_share_a_facts_file_and_each_keeps_its_own() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Old#1", "u-a", true, 1, &[]).unwrap();
    idx.record_login("New#2", "u-b", true, 2, &[]).unwrap();
    idx.record_login("Else#3", "u-b", true, 3, &[]).unwrap();
    assert_eq!(idx.facts_for("u-a", "New#2"), "Old_1.db");
    idx.record_login("New#2", "u-a", true, 4, &[]).unwrap();
    assert_eq!(idx.facts_for("u-c", "Old#1"), "~facts-u-c.db");
    idx.record_login("Old#1", "u-c", true, 5, &[]).unwrap();
    // a filesystem that folds case holds `old_1.db` and `Old_1.db` as one
    // file, so a name that differs from a taken file's only in case is
    // taken too
    assert_eq!(idx.facts_for("u-d", "old#1"), "~facts-u-d.db");
    idx.record_login("old#1", "u-d", true, 6, &[]).unwrap();
    let idx = Index::load(dir).unwrap();
    let file = |uuid: &str| {
        idx.by_id(uuid)
            .unwrap()
            .facts_path(dir)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    };
    assert_eq!(
        [file("u-a"), file("u-b"), file("u-c"), file("u-d")],
        ["Old_1.db", "New_2.db", "~facts-u-c.db", "~facts-u-d.db"]
    );
    assert_eq!(named(&idx, "New#2").unwrap().uuid.as_deref(), Some("u-a"));
    assert_eq!(named(&idx, "Old#1").unwrap().uuid.as_deref(), Some("u-c"));
}

/// C201: an index holding no renamed account is written byte for byte as
/// before the entries named their facts files: no entry carries
/// `facts_file`, since each file is the one its username gives.
#[test]
fn c201_an_index_of_accounts_never_renamed_is_written_as_before() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Alice#1234", "u-alice", true, 10, &["Alice#1234".into()])
        .unwrap();
    leftover(&mut idx, "Bob#0001", false, 20);
    idx.hold_keyring_name("u-carol", "Carol#3", 30).unwrap();
    assert_eq!(
        std::fs::read_to_string(index_path(dir)).unwrap(),
        r#"{
  "accounts": [
    {
      "username": "Alice#1234",
      "last_login": 10,
      "persisted": true,
      "uuid": "u-alice",
      "keyring_names": [
        "Alice#1234"
      ]
    },
    {
      "username": "Bob#0001",
      "last_login": 20,
      "persisted": false
    },
    {
      "username": "Carol#3",
      "last_login": 30,
      "persisted": false,
      "uuid": "u-carol",
      "keyring_names": [
        "Carol#3"
      ]
    }
  ]
}"#
    );
}

/// C210 (an account is its id on the socket): a session's index writes
/// find its account's entry by the id. A name another account wears is
/// never the entry: holding a keyring name for `u-b` as `Twin#1`, which
/// `u-a` is named too, gives `u-b` an entry of its own and leaves
/// `u-a`'s as it was, and a pass of clears for `u-b` settles `u-b`'s
/// alone. An entry with no id, which an index file written before ids
/// holds, is the same account's and is the one found.
#[test]
fn c210_a_sessions_index_writes_find_the_entry_by_its_id_never_by_a_shared_name() {
    let temp = tempfile::tempdir().unwrap();
    let mut idx = Index::load(temp.path()).unwrap();
    idx.record_login("Twin#1", "u-a", true, 1, &["Twin#1".into()])
        .unwrap();
    assert!(idx.find("u-b", "Twin#1").is_none());
    idx.hold_keyring_name("u-b", "Twin#1", 2).unwrap();
    idx.settle_keyring_names("u-b", "Twin#1", &[], &["Twin#1".into()], Some(false))
        .unwrap();
    let read = Index::load(temp.path()).unwrap();
    let (a, b) = (read.by_id("u-a").unwrap(), read.by_id("u-b").unwrap());
    assert_eq!(
        (a.persisted, a.keyring_names.as_slice(), a.last_login),
        (true, ["Twin#1".to_string()].as_slice(), 1),
        "{a:?}"
    );
    assert_eq!(
        (b.username.as_str(), b.persisted, b.keyring_names.is_empty()),
        ("Twin#1", false, true),
        "{b:?}"
    );
    assert_ne!(a.facts_name(), b.facts_name(), "each its own facts file");

    leftover(&mut idx, "Old#9", true, 3);
    idx.hold_keyring_name("u-c", "Old#9", 4).unwrap();
    let entry = idx.find("u-c", "Old#9").unwrap();
    assert_eq!(
        (entry.uuid.as_deref(), entry.last_login, idx.entries().len()),
        (None, 3, 3),
        "the entry with no id is the account's, and no second one is made: {entry:?}"
    );
}

/// When no entry matches a selector by username or uuid, a name an entry
/// holds for its keyring matches it whole (case-insensitive), never
/// without its discriminator or by prefix; a current username wins over
/// another entry's held name, and a held name two entries match is
/// ambiguous.
#[test]
fn a_selector_matches_a_held_keyring_name() {
    let temp = tempfile::tempdir().unwrap();
    let mut idx = Index::load(temp.path()).unwrap();
    idx.record_login(
        "test-user",
        "u-1",
        true,
        1,
        &["B#2".into(), "Carol#3".into()],
    )
    .unwrap();
    idx.record_login("Carol#3", "u-3", true, 2, &[]).unwrap();
    for sel in ["B#2", "b#2"] {
        assert_eq!(
            idx.resolve(Some(sel)).unwrap().username,
            "test-user",
            "{sel}"
        );
    }
    for sel in ["B", "B#"] {
        assert_eq!(idx.resolve(Some(sel)), Err(Resolve::NotFound(sel.into())));
    }
    // A current username, whole or without its discriminator, wins
    // over the name another entry holds.
    for sel in ["Carol#3", "carol"] {
        assert_eq!(idx.resolve(Some(sel)).unwrap().username, "Carol#3", "{sel}");
    }

    idx.record_login("Dave#4", "u-4", true, 3, &["B#2".into()])
        .unwrap();
    assert!(matches!(
        idx.resolve(Some("B#2")),
        Err(Resolve::Ambiguous(ref v))
            if v.iter().map(|e| e.username.as_str()).eq(["test-user", "Dave#4"])
    ));
}

/// C144 (no keyring entry out of the index's reach): a rename records
/// the new username and the old name its keyring entry may still be
/// under in one write, so a process that stops after that write — staged
/// as a crash that lets one write land — leaves an index that reaches
/// both. As two writes, a stop between the username and the held name
/// would leave the old name's entry out of every verb's reach.
#[test]
fn c144_a_stop_after_the_renames_write_leaves_the_old_name_in_reach() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Alice#1", "u-a", true, 10, &["Alice#1".into()])
        .unwrap();

    // The rename's persist: the new name saved, the old not cleared.
    idx.saves_left.set(Some(1));
    let _ = idx.record_login(
        "Alicia#2",
        "u-a",
        true,
        20,
        &["Alice#1".into(), "Alicia#2".into()],
    );
    let read = Index::load(dir).unwrap();
    let entry = read.find("u-a", "Alicia#2").unwrap();
    assert_eq!(entry.username, "Alicia#2");
    for name in ["Alice#1", "Alicia#2"] {
        assert!(
            entry.keyring_reach().iter().any(|n| n == name),
            "{name} in reach of {entry:?}"
        );
    }
}

/// C144: a held name leaves only on a clear that succeeded, a failed
/// clear holds its name, and an entry an earlier build wrote with the
/// single `keyring_name` reads into the list and is never written
/// with it again.
#[test]
fn c144_a_name_leaves_only_on_its_successful_clear() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(
            index_path(dir),
            r#"{"accounts":[{"username":"C#3","last_login":1,"persisted":true,"uuid":"u-a","keyring_name":"A#1"}]}"#,
        )
        .unwrap();
    let mut idx = Index::load(dir).unwrap();
    assert_eq!(idx.find("u-a", "x").unwrap().keyring_names, ["A#1"]);
    idx.settle_keyring_names(
        "u-a",
        "x",
        &["B#2".into()],
        &["A#1".into(), "C#3".into()],
        Some(false),
    )
    .unwrap();
    let text = std::fs::read_to_string(index_path(dir)).unwrap();
    assert!(!text.contains("\"keyring_name\""), "{text}");
    let read = Index::load(dir).unwrap();
    let entry = named(&read, "C#3").unwrap();
    assert_eq!(entry.keyring_names, ["B#2"]);
    assert!(!entry.persisted);
}

#[test]
fn corrupt_index_is_an_error_not_a_reset() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(index_path(dir), "{nope").unwrap();
    assert!(Index::load(dir).is_err());
}

/// C144 (the index is written atomically): a writer that stops between
/// writing its temporary file and the rename — a crash staged by writing
/// the temporary and never renaming it — leaves the index as it was,
/// readable whole, and the next save replaces it.
#[test]
fn c144_a_crash_between_write_and_rename_leaves_the_index_whole() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Alice#1234", "u-alice", true, 10, &[])
        .unwrap();
    let before = std::fs::read_to_string(index_path(dir)).unwrap();

    idx.entries.push(AccountEntry {
        username: "Bob#0001".into(),
        last_login: 20,
        persisted: true,
        uuid: None,
        keyring_names: Vec::new(),
        facts_file: None,
    });
    let orphan = idx.write_temp().unwrap();
    assert!(orphan.exists());
    assert_eq!(std::fs::read_to_string(index_path(dir)).unwrap(), before);
    let read = Index::load(dir).unwrap();
    assert_eq!(read.entries().len(), 1, "the old index, whole");

    idx.save().unwrap();
    assert_eq!(Index::load(dir).unwrap().entries().len(), 2);
}

/// C144: two writers for two accounts saving at once — two processes, or
/// a daemon writer beside a stray one — never tear the file: each save
/// has a temporary of its own, so a reader always parses an index one of
/// them wrote whole. (That neither loses the other's change is the
/// daemon's lock: its every index write takes the credentials hold as a
/// value, C148.)
#[test]
fn c144_two_accounts_saving_at_once_never_tear_the_index() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_path_buf();
    Index::load(&dir)
        .unwrap()
        .record_login("seed", "u-seed", false, 0, &[])
        .unwrap();
    // Scoped: every thread has finished before the folder goes, a
    // panicking one included.
    std::thread::scope(|s| {
        for name in ["Alice#1234", "Bob#0001"] {
            let dir = &dir;
            s.spawn(move || {
                for at in 0..50 {
                    let mut idx = Index::load(dir).unwrap();
                    idx.record_login(name, &format!("u-{name}"), at % 2 == 0, at, &[])
                        .unwrap();
                }
            });
        }
        s.spawn(|| {
            for _ in 0..100 {
                Index::load(&dir).expect("never a torn index");
            }
        });
    });
    assert!(Index::load(&dir).is_ok());
}

/// An account's facts file never meets a file the world keeps beside
/// the accounts: a stem `user` (C167's user file), `daemon` (the queue)
/// or ending `.annotations` (an intent file), in any case, is escaped
/// with a character no username's file holds, so the escape meets no
/// other account's name; any other stem keeps its name.
#[test]
fn an_account_named_as_a_world_file_is_escaped_and_meets_no_other_name() {
    let dir = Path::new("/w");
    let name = |username: &str| {
        account_path(dir, username)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    };
    for (username, file) in [
        ("user", "~user.db"),
        ("User", "~User.db"),
        ("daemon", "~daemon.db"),
        ("DAEMON", "~DAEMON.db"),
        ("u-1.annotations", "~u-1.annotations.db"),
        ("~user", "_user.db"),
        ("users", "users.db"),
        ("Alice#1234", "Alice_1234.db"),
    ] {
        assert_eq!(name(username), file, "{username}");
    }
    assert_ne!(account_path(dir, "user"), crate::user::user_path(dir));
    assert_ne!(
        account_path(dir, "daemon"),
        crate::jobs::daemon_db_path(dir)
    );
}

/// The collision of a facts file with the user file and with the queue,
/// in both orders: an account named `user` opened before and after the
/// user file exists, and one named `daemon` before and after the queue,
/// each order leaving both files what they are — the user file's saved
/// search reads back, the queue opens, the facts file holds its profile.
#[test]
fn an_account_named_user_or_daemon_leaves_the_world_file_what_it_is_in_either_order() {
    use crate::user::{SAVED_SEARCH_SCOPE, SavedSearch, User};
    let via = crate::Provenance::via("test");
    let saved = serde_json::json!({ "version": 2, "name": "rings",
        "scope": { "realm": "pc", "membership": "live" }, "query": { "text": "" } });
    let facts = |dir: &Path, username: &str| {
        let mut store = crate::FactsWriter::open(&account_path(dir, username)).unwrap();
        store
            .record(
                &crate::Endpoint::Profile,
                &serde_json::json!({}),
                200,
                &serde_json::json!({ "uuid": "u", "name": username }),
                1_000,
            )
            .unwrap();
    };
    let user_file = |dir: &Path| {
        let mut user = User::open_for(dir).unwrap();
        if user.list(None, None).unwrap().list.rows.is_empty() {
            user.put::<SavedSearch>(SAVED_SEARCH_SCOPE, "0123456789ab", &saved, None, &via)
                .unwrap();
        }
    };
    let held = |dir: &Path, username: &str| {
        let user = User::open_for(dir).unwrap();
        assert_eq!(
            user.list(None, None).unwrap().list.rows.len(),
            1,
            "{username}"
        );
        let store = crate::FactsWriter::open(&account_path(dir, username)).unwrap();
        assert_eq!(
            store.status().unwrap().responses,
            1,
            "{username}: the facts"
        );
    };
    for user_first in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        if user_first {
            user_file(dir);
            facts(dir, "user");
        } else {
            facts(dir, "user");
            user_file(dir);
        }
        held(dir, "user");

        let queue = crate::jobs::daemon_db_path(dir);
        if user_first {
            crate::jobs::JobDb::open(&queue).unwrap();
            facts(dir, "daemon");
        } else {
            facts(dir, "daemon");
            crate::jobs::JobDb::open(&queue).unwrap();
        }
        crate::jobs::JobDb::open(&queue).unwrap();
        let store = crate::FactsWriter::open(&account_path(dir, "daemon")).unwrap();
        assert_eq!(store.status().unwrap().responses, 1, "daemon: the facts");
    }
}

/// A world a build before the escape wrote, an account named `user` with
/// its facts at the literal `<dir>/user.db` and one named `daemon` at
/// `<dir>/daemon.db`, staged at those paths and never through
/// [`account_path`]. Each world file's opener refuses with the file and
/// the deletion that frees it, leaving the file byte for byte (no path
/// is prescribed as a destination).
#[test]
fn a_world_file_holding_an_earlier_builds_account_facts_is_refused_naming_the_move() {
    use crate::annotations::AnnotationError;
    use crate::index::HoldsAccountFacts;
    use crate::jobs::{JobDb, Persisted};
    use crate::user::User;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let legacy = |file: &str, username: &str| {
        let path = dir.join(file);
        let mut store = crate::FactsWriter::open(&path).unwrap();
        store
            .record(
                &crate::Endpoint::Profile,
                &serde_json::json!({}),
                200,
                &serde_json::json!({ "uuid": "u", "name": username }),
                1_000,
            )
            .unwrap();
        drop(store);
        std::fs::read(&path).unwrap()
    };
    let user_bytes = legacy("user.db", "user");
    let daemon_bytes = legacy("daemon.db", "daemon");
    let named = |found: &HoldsAccountFacts, file: &str, account: &str| {
        assert_eq!(found.file, dir.join(file));
        let words = found.to_string();
        for fact in [
            &found.file.display().to_string(),
            &format!("an account named {account}"),
            "no Acquisition process running",
            "move it and its -wal and -shm files aside",
            "the next refresh fetches what the account holds now",
            "but not the history the file held",
            "the moved file is its only copy",
        ] {
            assert!(words.contains(fact), "{fact}: {words}");
        }
    };

    for opened in [User::open_for(dir), User::open_read_only_for(dir)] {
        match opened {
            Err(AnnotationError::HoldsAccountFacts(found)) => {
                named(&found, "user.db", "user");
            }
            Err(other) => panic!("{other}"),
            Ok(_) => panic!("the user file opened over an account's facts"),
        }
    }
    let queue = dir.join("daemon.db");
    for refused in [
        JobDb::open(&queue).err().unwrap(),
        Persisted::read(dir).err().unwrap(),
    ] {
        let found = refused.downcast_ref::<HoldsAccountFacts>().unwrap();
        named(found, "daemon.db", "daemon");
    }
    assert_eq!(std::fs::read(dir.join("user.db")).unwrap(), user_bytes);
    assert_eq!(std::fs::read(&queue).unwrap(), daemon_bytes);
}
