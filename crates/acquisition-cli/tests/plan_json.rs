//! Process-level pin of the `--json` stdout contract for the plan
//! surface (C38: a tampered envelope never reaches the daemon; C41: plan
//! and no-op apply run with no daemon at all — `ACQ_NO_SPAWN` makes any
//! contact an error): the CLI is itself an API (C11), apply consumes
//! `refresh --plan --json`, the document or its `plan` alone, and only a
//! spawned
//! binary can prove what actually lands on stdout — the in-process tests
//! cannot see it.
//!
//! Facts are seeded through the store crate directly (the same crate the
//! daemon writes through), so no daemon runs: the socket points into an
//! empty temp dir and `ACQ_NO_SPAWN=1` makes any spawn attempt an error
//! rather than a stray process.

use std::path::{Path, PathBuf};

use acquisition_plan::RefreshPlan;
use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter, Index};
use serde_json::{Value, json};

use crate::harness;

use harness::{offline_acq as acq, sole_json};

const USER: &str = "Alice#1234";
const UUID: &str = "u-e2e";

fn seed_store(base: &Path) -> PathBuf {
    let mock = base.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    // Seed at the current clock: the plan below compiles at real time, and
    // a fresh listing keeps the expected action set to exactly one
    // never-fetched tab (an ancient listing would add a re-list).
    let at = harness::now();
    let mut index = Index::load(&mock).unwrap();
    index.record_login(USER, UUID, false, at).unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": UUID, "name": USER }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
            ] }),
            at,
        )
        .unwrap();
    mock
}

#[test]
fn json_stdout_is_the_contract_surface() {
    let scratch = harness::scratch("e2e");
    let base = scratch.0.clone();
    seed_store(&base);

    // `--json` is total: a refusal is {"error": …} on stdout with exit 1,
    // not prose on stderr.
    let planned = ["refresh", "tabs", "--older-than", "1h", "--plan", "--json"];
    let out = acq(&base, &[&planned[..], &["--never-fetched"]].concat());
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = sole_json(&out);
    assert!(
        err["error"].as_str().unwrap().contains("are both given"),
        "{err}"
    );

    // The plan: stdout is exactly one JSON document, the plan document
    // the MCP's refresh_plan returns, whose `plan` the planner's own
    // validating parse accepts — schema stamp, recomputed derived
    // quantities and all — so what a pipe receives is what apply can
    // trust. No daemon means no quote: the reason stands beside the
    // envelope as `quote_note`, never in it, with the plan's ages and the
    // compile's notes, and nothing is said on stderr.
    let out = acq(&base, &planned);
    assert!(out.status.success(), "{out:?}");
    let planned = sole_json(&out);
    let envelope = planned["plan"].clone();
    let plan = RefreshPlan::from_value(&envelope)
        .unwrap_or_else(|e| panic!("its `plan` is not a valid plan envelope ({e}):\n{planned:#}"));
    assert_eq!(plan.league, "Standard");
    assert_eq!(plan.account_uuid, UUID);
    assert_eq!(plan.account_name.as_deref(), Some(USER));
    assert_eq!(plan.provider, "mock");
    // The seeded facts: one listed, never-fetched tab (the listing itself
    // is fresh at plan time, so the fetch is the single action).
    assert_eq!(plan.logical_requests, 1, "{:?}", plan.actions);
    assert_eq!(plan.quote, None);
    assert!(
        planned["quote_note"]
            .as_str()
            .is_some_and(|note| note.contains("no quote")),
        "{planned}"
    );
    assert_eq!(planned["generated_at_age"], json!("0s ago"), "{planned}");
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{out:?}");

    // ---- the apply gates that run before any daemon contact ----
    // (ACQ_NO_SPAWN=1 stands for the whole test, so any path that reached
    // the daemon would fail with its distinct "forbids starting" error —
    // the assertions below prove each gate fires first.)

    // A reviewed plan, the document `--plan --json` printed or its `plan`
    // alone, applies as it is: it passes the gate, and then needs the daemon, which this harness forbids. The
    // refusal is the connect policy's, proving apply spends only through a
    // daemon.
    let document_file = base.join("document.json");
    std::fs::write(&document_file, &out.stdout).unwrap();
    let envelope_file = base.join("plan.json");
    std::fs::write(&envelope_file, serde_json::to_vec(&envelope).unwrap()).unwrap();
    for file in [&document_file, &envelope_file] {
        let apply_arg = format!("--apply={}", file.display());
        let out = acq(&base, &["refresh", &apply_arg, "--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let msg = sole_json(&out);
        let msg = msg["error"].as_str().unwrap();
        assert!(msg.contains("ACQ_NO_SPAWN"), "{}: {msg}", file.display());
    }

    // A tampered envelope never reaches the daemon either: the planner's
    // validating parse refuses it whole (forged counts are exactly what
    // admission budgeting must not trust), alone or under a document's
    // `plan`.
    let mut forged: Value = envelope.clone();
    forged["logical_requests"] = json!(0);
    let mut forged_document = planned.clone();
    forged_document["plan"] = forged.clone();
    for (name, value) in [
        ("forged-plan.json", &forged),
        ("forged-document.json", &forged_document),
    ] {
        let forged_path = base.join(name);
        std::fs::write(&forged_path, serde_json::to_vec(value).unwrap()).unwrap();
        let apply_arg = format!("--apply={}", forged_path.display());
        let out = acq(&base, &["refresh", &apply_arg, "--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        // the reader's refusal, its words the verbs' to hold: one
        // document on stdout, nothing on stderr, refused and offering the
        // plan compiled again
        let err = sole_json(&out);
        assert!(err["error"].is_string(), "{err}");
        assert_eq!(err["kind"], json!("refused"), "{err}");
        assert_eq!(
            harness::offered_line(&err["offers"][0]),
            "acq refresh tabs --older-than 1h --plan --account 'Alice#1234' --realm pc --league Standard",
            "{err}"
        );
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{out:?}");
    }

    // An empty plan applies as a no-op without any daemon at all: fetch
    // the one tab through the store crate (as the daemon would record it),
    // and the compiled plan has nothing to do.
    let mock = base.join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "t1", "deep": false }),
            200,
            &json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": [] } }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let out = acq(&base, &["refresh", "tabs", "--older-than", "1h", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let done = sole_json(&out)["rounds"][0].clone();
    assert_eq!(done["requests"], json!(0));
    assert!(
        done["note"].as_str().unwrap().contains("nothing to do"),
        "{done}"
    );
}

/// The adapter's part of what a refresh fetches: `acq refresh characters`
/// takes ids, and prints the named character by id and name before the
/// apply, which here needs the daemon this harness forbids; `acq refresh
/// tabs` names no character; and a bare `acq refresh` is both.
#[test]
fn refresh_is_the_league_whole_and_each_part_after_its_word() {
    let scratch = harness::scratch("e2e-characters");
    let base = scratch.0.clone();
    let mock = seed_store(&base);
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({ "realm": "pc" }),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "Alpha", "league": "Standard", "class": "Witch", "level": 90 },
                { "id": "c2", "name": "Beta", "league": "Standard", "class": "Witch", "level": 90 },
            ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);

    let out = acq(&base, &["refresh", "characters", "c1", "gone"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for fact in [
        "list characters",
        "fetch 1 character",
        "c1  Alpha",
        "unknown characters (not fetched): gone",
    ] {
        assert!(said.contains(fact), "{fact}: {said}");
    }
    assert!(!said.contains("Beta"), "{said}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("ACQ_NO_SPAWN"),
        "{out:?}"
    );

    for (args, characters) in [(&["refresh", "tabs"][..], false), (&["refresh"], true)] {
        let out = acq(&base, args);
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(said.contains("fetch 1 tab "), "{said}");
        assert_eq!(said.contains("fetch 2 characters "), characters, "{said}");
        assert_eq!(said.contains("list characters"), characters, "{said}");
    }
}

/// A saved plan reviewed with `--plan=FILE` says what its compile
/// recorded — why no quote stands, and the compile's notes — in its text and in its JSON, on every path the review
/// takes: a document with work to do, a document with none (all it covers
/// fresh, its JSON still carrying the quote's note), and a bare envelope,
/// which recorded none and says none. The table's cells are which of the
/// two each surface shows, the text's said in the words the compile
/// said it in: the quote's note as recorded, the notes' line as the compiled plan's text says it.
#[test]
fn a_saved_plan_reviewed_says_what_its_compile_recorded_on_every_path() {
    let scratch = harness::scratch("e2e-recorded");
    let base = scratch.0.clone();
    let mock = seed_store(&base);
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 },
                { "id": "t2", "name": "Two", "type": "PremiumStash", "index": 1 },
            ] }),
            harness::now(),
        )
        .unwrap();
    // the realm's characters listed, none in the league planned
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({ "realm": "pc" }),
            200,
            &json!({ "characters": [
                { "id": "c1", "name": "Elsewhere", "league": "Mirage", "class": "Witch", "level": 90 },
            ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let save = |name: &str, doc: &Value| {
        let path = base.join(name);
        std::fs::write(&path, serde_json::to_vec(doc).unwrap()).unwrap();
        path
    };
    let compiled = || {
        let hour = ["refresh", "--older-than", "1h", "--plan"];
        let document = sole_json(&acq(&base, &[&hour[..], &["--json"]].concat()));
        let out = acq(&base, &hour);
        assert!(out.status.success(), "{out:?}");
        (document, String::from_utf8(out.stdout).unwrap())
    };
    let (planned, planned_text) = compiled();
    assert_eq!(planned["plan"]["logical_requests"], json!(2), "{planned}");
    let with_work = save("with-work.json", &planned);
    let bare = save("bare.json", &planned["plan"]);
    // both tabs fetched: the plan has nothing to do, and its document still
    // records why no quote stands
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    for id in ["t1", "t2"] {
        store
            .record(
                &Endpoint::Stash {
                    realm: "pc".into(),
                    league: "Standard".into(),
                    id: id.into(),
                    sub: None,
                },
                &json!({ "league": "Standard", "id": id, "deep": false }),
                200,
                &json!({ "stash": { "id": id, "name": id, "type": "PremiumStash", "items": [] } }),
                harness::now(),
            )
            .unwrap();
    }
    drop(store);
    let (fresh, fresh_text) = compiled();
    assert_eq!(fresh["plan"]["actions"], json!([]), "{fresh}");
    assert!(fresh["quote_note"].is_string(), "{fresh}");
    let no_work = save("no-work.json", &fresh);

    // (the text's line, the JSON's member) of each recorded observation
    let observations = [
        ("quote, when compiled: ", "quote_note"),
        ("characters: none in ", "notes"),
    ];
    // each line as the compile said it: the notes' as its text said it, the
    // quote's as its document recorded it
    let said = |saved: &Value, compiled_text: &str| {
        observations.map(|(line, member)| match member {
            "quote_note" => format!("{line}{}", saved[member].as_str().unwrap()),
            _ => compiled_text
                .lines()
                .find(|l| l.starts_with(line))
                .unwrap_or_else(|| panic!("{line}: {compiled_text}"))
                .to_string(),
        })
    };
    let shown = |file: &std::path::Path, saved: &Value, expected: [String; 2]| {
        let source = format!("--plan={}", file.display());
        let out = acq(&base, &["refresh", &source]);
        assert!(out.status.success(), "{out:?}");
        let text = String::from_utf8(out.stdout).unwrap();
        let doc = sole_json(&acq(&base, &["refresh", &source, "--json"]));
        // the ages said again at the reading, and what was recorded said
        // as it was
        assert!(doc["generated_at_age"].is_string(), "{doc}");
        for (_, member) in observations {
            if let Some(recorded) = saved.get(member) {
                assert_eq!(&doc[member], recorded, "{member}: {doc}");
            }
        }
        let mut cells = [(false, false); 2];
        for (cell, ((line, member), expected)) in
            cells.iter_mut().zip(observations.iter().zip(&expected))
        {
            // a line begun and said otherwise is never a cell's yes
            for l in text.lines().filter(|l| l.starts_with(line)) {
                assert_eq!(l, expected, "{text}");
            }
            *cell = (
                text.lines().any(|l| l == expected),
                doc.get(*member).is_some(),
            );
        }
        cells
    };
    let table = [
        (
            "a document with work to do",
            &with_work,
            &planned,
            &planned_text,
            true,
        ),
        (
            "a document with nothing to do",
            &no_work,
            &fresh,
            &fresh_text,
            true,
        ),
        ("a bare envelope", &bare, &planned, &planned_text, false),
    ];
    for (row, file, saved, compiled_text, recorded) in table {
        let on_file = if recorded { saved } else { &saved["plan"] };
        assert_eq!(
            shown(file, on_file, said(saved, compiled_text)),
            [(recorded, recorded); 2],
            "{row}: (text, JSON) of the quote's note and the notes"
        );
    }
}
