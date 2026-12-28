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
    idx.record_login("Bob#0001", "u-bob", false, 20).unwrap();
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
    idx.record_login("Bob#0001", "u-bob", true, 30).unwrap();
    assert_eq!(idx.persisted()[0].username, "Bob#0001");
    idx.mark_not_persisted("u-bob", "Bob#0001").unwrap();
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
    idx.record_login("Alice#1234", "u-alice", true, 10).unwrap();
    let e = named(&idx, "Alice#1234").unwrap();
    assert_eq!((e.uuid.as_deref(), e.persisted), (Some("u-alice"), true));
    assert_eq!(idx.resolve(Some("u-alice")).unwrap().username, "Alice#1234");
    // A later login with the same uuid under a new name is a rename:
    // the mapping updates, no second entry appears.
    idx.record_login("Alicia#9999", "u-alice", true, 20)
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
    idx.record_login("Bob#0001", "u-bob", true, 40).unwrap();
    assert_eq!(idx.entries().len(), 2);
    assert_eq!(
        named(&idx, "Bob#0001").unwrap().uuid.as_deref(),
        Some("u-bob")
    );
    // A rename onto a name a uuid-less leftover holds drops the twin.
    leftover(&mut idx, "Cleo#0002", false, 50);
    idx.record_login("Cleo#0002", "u-alice", true, 60).unwrap();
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
    idx.record_login("Old#1", "u-a", true, 1).unwrap();
    idx.record_login("New#2", "u-b", true, 2).unwrap();
    idx.record_login("Else#3", "u-b", true, 3).unwrap();
    assert_eq!(idx.facts_for("u-a", "New#2"), "Old_1.db");
    idx.record_login("New#2", "u-a", true, 4).unwrap();
    assert_eq!(idx.facts_for("u-c", "Old#1"), "~facts-u-c.db");
    idx.record_login("Old#1", "u-c", true, 5).unwrap();
    // a filesystem that folds case holds `old_1.db` and `Old_1.db` as one
    // file, so a name that differs from a taken file's only in case is
    // taken too
    assert_eq!(idx.facts_for("u-d", "old#1"), "~facts-u-d.db");
    idx.record_login("old#1", "u-d", true, 6).unwrap();
    // a forgotten account's file is still its own (C237): another that
    // logs in under the name it is spelled from, case aside, is given one
    // of its own, and the account finds it again
    idx.record_login("Gone#1", "u-gone", true, 7).unwrap();
    idx.forget("u-gone").unwrap();
    let mut idx = Index::load(dir).unwrap();
    assert_eq!(idx.facts_for("u-e", "gone#1"), "~facts-u-e.db");
    idx.record_login("Gone#1", "u-e", true, 8).unwrap();
    idx.record_login("Gone#1", "u-gone", true, 9).unwrap();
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
    assert_eq!(
        [file("u-gone"), file("u-e")],
        ["Gone_1.db", "~facts-u-e.db"]
    );
    assert_eq!(named(&idx, "New#2").unwrap().uuid.as_deref(), Some("u-a"));
    assert_eq!(named(&idx, "Old#1").unwrap().uuid.as_deref(), Some("u-c"));
}

/// C237 (a person forgets an account): a forget takes the one entry that
/// carries the id off the list, though another wears its name, keeps
/// which facts file it had, and writes nothing where no entry carries the
/// id; the one account left is then picked with none named. A login as
/// the account lists it again with that file, under the name it had or
/// another, and the index is then written as if it was never forgotten.
/// An index an earlier build wrote, with no second list, reads.
#[test]
fn c237_a_forget_unlists_one_account_and_a_login_lists_it_over_its_own_file() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let earlier = r#"{"accounts":[
        {"username":"Twin#1","last_login":1,"persisted":true,"uuid":"u-kept"},
        {"username":"Twin#1","last_login":2,"persisted":true,"uuid":"u-gone","facts_file":"Old_1.db"}
    ]}"#;
    std::fs::write(index_path(dir), earlier).unwrap();
    let on_disk = || std::fs::read_to_string(index_path(dir)).unwrap();

    let mut idx = Index::load(dir).unwrap();
    for id in ["u-nobody", "Twin#1"] {
        idx.forget(id).unwrap();
        assert_eq!(on_disk(), earlier, "nothing carries {id}");
    }
    assert!(matches!(idx.resolve(None), Err(Resolve::Ambiguous(_))));

    idx.forget("u-gone").unwrap();
    let kept = on_disk();
    let mut idx = Index::load(dir).unwrap();
    assert_eq!(idx.by_id("u-gone"), None);
    let left = idx.resolve(None).unwrap();
    assert_eq!(left.uuid.as_deref(), Some("u-kept"));
    assert!(left.persisted, "the other's entry stands as it was");
    assert_eq!(
        idx.resolve(Some("u-gone")),
        Err(Resolve::NotFound("u-gone".into()))
    );
    idx.forget("u-gone").unwrap();
    assert_eq!(on_disk(), kept, "forgotten already: nothing to write");

    for name in ["Twin#1", "Renamed#2"] {
        std::fs::write(index_path(dir), &kept).unwrap();
        let mut idx = Index::load(dir).unwrap();
        idx.record_login(name, "u-gone", true, 3).unwrap();
        let idx = Index::load(dir).unwrap();
        let entry = idx.by_id("u-gone").unwrap();
        assert_eq!((entry.username.as_str(), entry.persisted), (name, true));
        assert_eq!(entry.facts_name(), "Old_1.db", "{name}");
        assert_eq!(idx.entries().len(), 2, "{name}");
        assert!(!on_disk().contains("forgotten"), "{name}: {}", on_disk());
    }
}

/// C201: an index holding no renamed account is written byte for byte as
/// before the entries named their facts files: no entry carries
/// `facts_file`, since each file is the one its username gives.
#[test]
fn c201_an_index_of_accounts_never_renamed_is_written_as_before() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut idx = Index::load(dir).unwrap();
    idx.record_login("Alice#1234", "u-alice", true, 10).unwrap();
    leftover(&mut idx, "Bob#0001", false, 20);
    idx.list_account("u-carol", "Carol#3", 30).unwrap();
    assert_eq!(
        std::fs::read_to_string(index_path(dir)).unwrap(),
        r#"{
  "accounts": [
    {
      "username": "Alice#1234",
      "last_login": 10,
      "persisted": true,
      "uuid": "u-alice"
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
      "uuid": "u-carol"
    }
  ]
}"#
    );
}

/// C210 (an account is its id on the socket): a session's index writes
/// find its account's entry by the id. A name another account wears is
/// never the entry: listing `u-b` as `Twin#1`, which `u-a` is named too,
/// gives `u-b` an entry of its own and leaves `u-a`'s as it was, and a
/// logout's mark for `u-b` marks `u-b`'s alone. An entry with no id,
/// which an index file written before ids holds, is the same account's:
/// listing the account adopts it, and no second entry is made.
#[test]
fn c210_a_sessions_index_writes_find_the_entry_by_its_id_never_by_a_shared_name() {
    let temp = tempfile::tempdir().unwrap();
    let mut idx = Index::load(temp.path()).unwrap();
    idx.record_login("Twin#1", "u-a", true, 1).unwrap();
    assert!(idx.find("u-b", "Twin#1").is_none());
    idx.list_account("u-b", "Twin#1", 2).unwrap();
    idx.mark_not_persisted("u-b", "Twin#1").unwrap();
    let read = Index::load(temp.path()).unwrap();
    let (a, b) = (read.by_id("u-a").unwrap(), read.by_id("u-b").unwrap());
    assert_eq!((a.persisted, a.last_login), (true, 1), "{a:?}");
    assert_eq!(
        (b.username.as_str(), b.persisted),
        ("Twin#1", false),
        "{b:?}"
    );
    assert_ne!(a.facts_name(), b.facts_name(), "each its own facts file");

    // A listed account needs no write: its entry stands as it was.
    idx.list_account("u-a", "Renamed#5", 9).unwrap();
    let a = idx.by_id("u-a").unwrap();
    assert_eq!((a.username.as_str(), a.last_login), ("Twin#1", 1), "{a:?}");

    leftover(&mut idx, "Old#9", true, 3);
    idx.list_account("u-c", "Old#9", 4).unwrap();
    let entry = idx.find("u-c", "Old#9").unwrap();
    assert_eq!(
        (entry.uuid.as_deref(), entry.persisted, idx.entries().len()),
        (Some("u-c"), false, 3),
        "the entry with no id is the account's, and no second one is made: {entry:?}"
    );
}

/// #479 and C51 (an account is selected exactly): for every entry of each
/// staged index, the maker gives none or words that resolve to that
/// entry alone, so a command printed with them runs as printed. Each
/// case names what the maker gives, the username where it picks one
/// account and the id where it does not, and none for an entry no words
/// pick: an id-less `Alice` beside `Alice#1`, whose bare name `Alice`
/// also matches.
#[test]
fn c51_a_selector_resolves_to_the_entry_it_was_made_for() {
    /// A case's name, how its index is staged, and each entry's name
    /// beside the words the maker gives it.
    type Case = (
        &'static str,
        fn(&mut Index),
        &'static [(&'static str, Option<&'static str>)],
    );
    let cases: [Case; 5] = [
        (
            "two of one name",
            |idx| {
                idx.record_login("Twin#1", "u-a", true, 1).unwrap();
                idx.record_login("Twin#1", "u-b", true, 2).unwrap();
            },
            &[("Twin#1", Some("u-a")), ("Twin#1", Some("u-b"))],
        ),
        (
            "two differing in case",
            |idx| {
                idx.record_login("Case#1", "u-a", true, 1).unwrap();
                idx.record_login("case#1", "u-b", true, 2).unwrap();
            },
            &[("Case#1", Some("u-a")), ("case#1", Some("u-b"))],
        ),
        (
            "a bare name beside name#1",
            |idx| {
                idx.record_login("Bare", "u-a", true, 1).unwrap();
                idx.record_login("Bare#1", "u-b", true, 2).unwrap();
            },
            &[("Bare", Some("u-a")), ("Bare#1", Some("Bare#1"))],
        ),
        (
            "an entry with no id",
            |idx| {
                leftover(idx, "Old#9", true, 1);
                idx.record_login("Bob#5", "u-b", true, 2).unwrap();
            },
            &[("Old#9", Some("Old#9")), ("Bob#5", Some("Bob#5"))],
        ),
        (
            "an id-less Alice beside Alice#1",
            |idx| {
                leftover(idx, "Alice", true, 1);
                idx.record_login("Alice#1", "u-b", true, 2).unwrap();
            },
            &[("Alice", None), ("Alice#1", Some("Alice#1"))],
        ),
    ];
    for (case, stage, expected) in cases {
        let temp = tempfile::tempdir().unwrap();
        let mut idx = Index::load(temp.path()).unwrap();
        stage(&mut idx);
        let made: Vec<(&str, Option<String>)> = idx
            .entries()
            .iter()
            .map(|e| {
                let selector = idx.selector(e);
                if let Some(selector) = &selector {
                    assert_eq!(
                        idx.resolve(Some(selector.as_str())),
                        Ok(e),
                        "{case}: {selector} picks {e:?} alone"
                    );
                }
                (e.username.as_str(), selector.map(|s| s.to_string()))
            })
            .collect();
        let expected: Vec<(&str, Option<String>)> = expected
            .iter()
            .map(|(name, words)| (*name, words.map(str::to_string)))
            .collect();
        assert_eq!(made, expected, "{case}");
    }
}

/// C224 (a keyring entry is filed under its account's id): an index an
/// earlier build wrote, whose entries name keyring items by
/// `keyring_name` or `keyring_names`, reads with both ignored, and the
/// next write drops them.
#[test]
fn c224_an_earlier_builds_keyring_names_are_read_ignored_and_dropped_at_the_next_write() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    std::fs::write(
        index_path(dir),
        r#"{"accounts":[{"username":"C#3","last_login":1,"persisted":true,"uuid":"u-a","keyring_name":"A#1"},{"username":"D#4","last_login":2,"persisted":true,"uuid":"u-d","keyring_names":["B#2","D#4"]}]}"#,
    )
    .unwrap();
    let mut idx = Index::load(dir).unwrap();
    assert_eq!(idx.persisted().len(), 2);
    idx.mark_not_persisted("u-a", "C#3").unwrap();
    let text = std::fs::read_to_string(index_path(dir)).unwrap();
    assert!(!text.contains("keyring_name"), "{text}");
    let read = Index::load(dir).unwrap();
    let persisted: Vec<_> = read
        .persisted()
        .iter()
        .map(|e| e.username.clone())
        .collect();
    assert_eq!(persisted, ["D#4"]);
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
    idx.record_login("Alice#1234", "u-alice", true, 10).unwrap();
    let before = std::fs::read_to_string(index_path(dir)).unwrap();

    idx.entries.push(AccountEntry {
        username: "Bob#0001".into(),
        last_login: 20,
        persisted: true,
        uuid: None,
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
        .record_login("seed", "u-seed", false, 0)
        .unwrap();
    // Scoped: every thread has finished before the folder goes, a
    // panicking one included.
    std::thread::scope(|s| {
        for name in ["Alice#1234", "Bob#0001"] {
            let dir = &dir;
            s.spawn(move || {
                for at in 0..50 {
                    let mut idx = Index::load(dir).unwrap();
                    idx.record_login(name, &format!("u-{name}"), at % 2 == 0, at)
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

/// Every account file is found by its name, the world's own files aside,
/// and a stem reads back as a username that gives it, its discriminator
/// told by its digits.
#[test]
fn the_account_files_that_stand_are_found_by_name_and_a_stem_reads_as_its_username() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    assert_eq!(account_files(&dir.join("none")), []);
    for name in [
        "accounts.json",
        "Alice_1234.db",
        "Alice_1234.db-wal",
        "daemon.db",
        "u-a.annotations.db",
        "User.db",
        "~user.db",
    ] {
        std::fs::write(dir.join(name), "").unwrap();
    }
    assert_eq!(
        account_files(dir),
        [
            AccountFile::Facts(dir.join("Alice_1234.db")),
            AccountFile::Intent { id: "u-a".into() },
            AccountFile::Facts(dir.join("~user.db")),
        ]
    );
    for username in ["Alice#1234", "Dora_Lee#1", "alice", "user", "a_b"] {
        let stem = facts_stem_of(username);
        assert_eq!(username_of_stem(&stem), username, "{stem}");
    }
    assert_eq!(username_of_stem("_12"), "_12", "no name before the digits");
}
