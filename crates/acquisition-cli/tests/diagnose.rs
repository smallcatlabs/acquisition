//! `acq diagnose`: what the CLI adds to the layer's diagnosis, its
//! text — every section in the words its own verb prints, the two tails
//! last, the whole redacted before it is printed — and its exit status,
//! 0 whatever it found. The document and the redaction are pinned in the
//! verbs crate (`acquisition-verbs/tests/daemon.rs`, C122); here, that the
//! text carries none of what the test planted either, held as a golden
//! whose facts name each section.

use std::path::Path;

use acquisition_store::index::account_path;
use acquisition_store::world::World;
use serde_json::json;

use crate::harness;
use harness::seeded::{CAROL, CAROL_UUID, Seeded};

use harness::{Transcript, acq, golden, no_daemon_appeared, sole_json};

/// What the test plants: the account's name and uuid in the index, the
/// store file's name and the log, and five tokens in the log.
const USER: &str = CAROL;
const UUID: &str = CAROL_UUID;
const TOKEN: &str = "sentinel-code-7f3a";
/// Two more token shapes: a quoted value after `=`, and a JSON body's
/// spacing.
const QUOTED: &str = "sentinel-refresh-q1";
const SPACED: &str = "sentinel-code-q2";
/// Their twins with tabs.
const TABBED: &str = "sentinel-code-t1";
const TABBED_BEARER: &str = "sentinel-bearer-t2";

/// The seeded world's account that only logged in, alone: its profile on
/// record and no location, so the store section says what an empty
/// store's facts are; and the log and journal a last daemon of this world would
/// have left under the isolation's log directory: two sends of two
/// accounts and a torn last line.
fn seed(base: &Path) {
    let mock = Seeded::owner()
        .alone(USER)
        .write(&base.join("store"), 1_000);
    let store_file = account_path(&mock, USER);
    let world = World::observe_at(&base.join("store")).unwrap();
    let logs = base.join("logs").join(world.id()).join("mock");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(
        logs.join("daemon.log"),
        format!(
            "[    0s] world: {}\n\
             [    5s] store: {} opened for {USER}\n\
             [    5s] logged in as {USER} ({UUID})\n\
             [    6s] callback /auth/path-of-exile?code={TOKEN}&state=s\n\
             [    6s] refresh_token=\"{QUOTED}\"\n\
             [    6s] body {{\"code\": \"{SPACED}\"}}\n\
             [    6s] body {{\"code\":\t\"{TABBED}\"}}\n\
             [    6s] Authorization: Bearer\t{TABBED_BEARER}\n",
            world.root().display(),
            store_file.display(),
        ),
    )
    .unwrap();
    let send = |account: &str| {
        json!({ "method": "GET", "route": format!("stash@{account}"), "path": "/stash/Standard/a1",
                "status": 200, "counted": true, "wait_ms": 0 })
        .to_string()
    };
    std::fs::write(
        logs.join("sends.jsonl"),
        format!(
            "{}\n{}\n{{\"route\":\"stash@{USER}",
            send(USER),
            send("Bob#5678")
        ),
    )
    .unwrap();
}

/// With no daemon, every section prints — the ledger's picture with
/// the last log, the store's counts, the world's rails file, the journal
/// with its torn line reported, the log — and nothing planted is in the
/// text; `--json` is the whole document; both exit 0 and start nothing.
/// Then the closures on disk, and a file of them that does not read.
#[test]
fn a_diagnosis_with_no_daemon_prints_every_section_and_nothing_planted() {
    let scratch = harness::scratch("diagnose");
    let base = scratch.0.clone();
    seed(&base);

    // The isolation list turns journals off (`ACQ_JOURNAL=0`); unset,
    // the command reads the world's default journal, where `seed` wrote.
    let mut t = Transcript::new(&base).knob("ACQ_JOURNAL", None);
    let out = t.run(
        &["diagnose"],
        &[
            "Replaced before printing: 7 occurrences of account names and uuids",
            "5 occurrences of token-shaped strings",
            "== daemon\ndaemon is not running; no queue on disk\nlast log: <logs>",
            // the profile alone
            "responses 1 ",
            "facts: no locations; no location list seen",
            "holds\nnothing: no account's refresh disabled",
            "== journal: the last 3 lines of <logs>/mock/sends.jsonl (the world's)",
            "\"route\":\"stash@<account 1>\"",
            "\"route\":\"stash@<account 2>\"",
            "(not read: line 3 of this tail is not JSON",
            "logged in as <account 1> (<account 1 uuid>)",
            "?code=<token 1>&state=s",
            "refresh_token=\"<token 2>\"",
            "{\"code\": \"<token 3>\"}",
            "{\"code\":\t\"<token 4>\"}",
            "Bearer\t<token 5>",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout);
    for planted in [
        USER,
        "Alice",
        "Alice_1234",
        "Bob#5678",
        UUID,
        TOKEN,
        QUOTED,
        SPACED,
        TABBED,
        TABBED_BEARER,
    ] {
        assert!(
            !printed.contains(planted),
            "the text holds {planted:?}, which the test planted in the index, the store file's \
             name, the log (the account, its uuid, a code, a quoted refresh token, a JSON \
             body's code, and that code and a bearer token after tabs) and the journal's route \
             keys:\n{printed}"
        );
    }

    let document = sole_json(&acq(&base, &["diagnose", "--lines", "2", "--json"]));
    for section in [
        "version",
        "daemon",
        "store",
        "rails",
        "journal",
        "log",
        "redactions",
    ] {
        assert!(!document[section].is_null(), "no {section}: {document:#}");
    }
    assert_eq!(
        (
            document["log"]["lines"].as_array().map(Vec::len),
            document["log"]["earlier_left_out"].clone()
        ),
        (Some(2), json!(true)),
        "`--lines 2` bounds the log's tail: {document:#}"
    );
    // Under the isolation's `ACQ_JOURNAL=0`, journals are off in this
    // shell, and the section says so rather than read the world's.
    assert!(
        document["journal"]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("ACQ_JOURNAL=0")),
        "{document:#}"
    );

    // C243: the closures on disk, one of each kind and a mark, their ids
    // no other place's: each said in `daemon status`'s words, the ended
    // one too.
    let mock = base.join("store").join("mock");
    let now = harness::now();
    std::fs::write(
        mock.join("closures.json"),
        json!({ "closures": [
            { "kind": "block", "since": now - 90, "secs": 720, "until": now + 630 },
            { "kind": "limited", "routes": ["stash-list@u-closed", "stash@u-closed"],
              "since": now - 30, "secs": 3_600, "until": now + 3_570 },
            { "kind": "run", "routes": ["league@u-closed"],
              "since": now - 180, "secs": 60, "until": now - 120 },
        ] })
        .to_string(),
    )
    .unwrap();
    t.run(
        &["diagnose", "--lines", "0"],
        &[
            "holds\nno mark: no account's refresh disabled\n3 closures on disk, which the next daemon starts under:\n",
            "CLOSED: every route — a block: Cloudflare answered in GGG's place; closed ",
            " for 12m; until ~10m from now, when one send goes as its trial\n",
            "no verb opens it sooner; work under it waits\n        the job Cloudflare answered failed for good",
            "CLOSED: stash-list@<account 2>, stash@<account 2> — a limit: ",
            " for 60m; until ~59m from now",
            "CLOSED: league@<account 2> — a run: ",
            "ended: the next send on it is its trial",
        ],
    );
    // A file that is not the format is said as one, and the mark prints.
    std::fs::write(mock.join("closures.json"), "{torn").unwrap();
    std::fs::write(
        mock.join("rails.json"),
        json!({ "refresh_failed_by_id": { "u-marked": "refresh token rejected" } }).to_string(),
    )
    .unwrap();
    t.run(
        &["diagnose", "--lines", "0"],
        &[
            "holds\nrefresh disabled for <account 2>: refresh token rejected",
            "closures not read: <store>/mock/closures.json is not readable (",
        ],
    );

    assert!(no_daemon_appeared(&base), "a diagnosis started a daemon");
    golden(file!(), "no_daemon", &t);
}

/// C152 (the journal's path a field of its own; retired, its rule and
/// reason at `crates/acquisition-daemon/src/rails.rs`), what the CLI
/// adds: a
/// daemon started under an unwritable `ACQ_JOURNAL`, diagnosed by an
/// `acq` whose knob differs (unset, the world's default), prints the
/// rails line with the journal's redacted path before the daemon's words
/// and neither spelling of the directory anywhere in its text, and exits
/// 0. The document's redaction is the verbs crate's pin (C122). The
/// journal's directory is a file, so no platform can create it.
#[test]
fn c152_a_journal_the_daemon_could_not_open_is_redacted_in_the_text() {
    let scratch = harness::scratch("diagnose-journal");
    let base = scratch.0.clone();
    std::fs::create_dir_all(base.join("store")).unwrap();
    let blocked = base.join("private-runs");
    std::fs::write(&blocked, "a file where the journal's directory would be").unwrap();
    let journal = blocked.join("sends.jsonl");
    let (_daemon, _pid) =
        harness::start_daemon_with(&base, &[("ACQ_JOURNAL", journal.to_str().unwrap())]);

    let out = harness::command(&base, &["diagnose"])
        .env_remove("ACQ_JOURNAL")
        .output()
        .expect("spawning acq");
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout).replace('\\', "/");
    for fact in [
        "journal <journal>/sends.jsonl NOT WRITTEN — could not be opened: ",
        "== journal\nnot read: the daemon running reports <journal>/sends.jsonl: NOT WRITTEN",
    ] {
        assert!(printed.contains(fact), "{fact:?} is not in:\n{printed}");
    }
    for spelling in [
        blocked.display().to_string(),
        blocked.canonicalize().unwrap().display().to_string(),
    ] {
        assert!(
            !printed.contains(&spelling.replace('\\', "/")),
            "the text prints {spelling}, the directory the daemon's ACQ_JOURNAL named from \
             another shell:\n{printed}"
        );
    }
}

/// A world nothing has written yet is no failure: each section that
/// has nothing to read says why, and the command exits 0.
#[test]
fn a_diagnosis_of_an_empty_world_says_why_each_part_is_unread_and_exits_0() {
    let scratch = harness::scratch("diagnose-empty");
    let base = scratch.0.clone();
    let out = acq(&base, &["diagnose"]);
    assert!(out.status.success(), "{out:?}");
    let printed = String::from_utf8_lossy(&out.stdout);
    for fact in [
        "no account has logged in in this world",
        "== rails\nnot read: no world to read at",
        "== journal\nnot read: no world to read at",
        "== log\nnot read: no world to read at",
    ] {
        assert!(printed.contains(fact), "{fact:?} is not in:\n{printed}");
    }
    assert!(no_daemon_appeared(&base), "a diagnosis started a daemon");
}
