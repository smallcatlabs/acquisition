//! Process-level pin of the `--json` stdout contract for the policy/plan
//! surface (C44 end to end: a moved policy revision refuses apply with
//! the remedy named; C38: a tampered envelope never reaches the daemon;
//! C41: plan and no-op apply run with no daemon at all — `ACQ_NO_SPAWN`
//! makes any contact an error): the CLI is itself an API (C11),
//! apply consumes `refresh --plan --json`, the document or its `plan`
//! alone, and only a spawned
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

/// `--if-revision 0` writes only where no policy stands (revisions start
/// at 1), so a driver that read none writes under compare-and-swap too:
/// on an empty world it writes revision 1, and a second write under 0 is
/// refused naming the stored revision, as a wrong revision is, leaving
/// revision 1 standing.
#[test]
fn a_policy_written_under_revision_0_is_created_only_where_none_stands() {
    let scratch = harness::scratch("create0");
    let base = scratch.0.clone();
    seed_store(&base);
    let first = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(
        &base,
        &["policy", "set", first, "--if-revision", "0", "--json"],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["revision"], json!(1));

    let second = r#"{"version":3,"realms":{"pc":{"leagues":{"Hardcore":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(
        &base,
        &["policy", "set", second, "--if-revision", "0", "--json"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    // a write refused for its revision is `conflict`, the stored row beside its
    // revision as `policy show` prints it (C11); its words are seat_faults'
    // golden a_policy_write_refused_for_its_revision
    let refused = sole_json(&out);
    assert_eq!(refused["kind"], json!("conflict"), "{refused}");
    assert_eq!(refused["revision"], json!(1), "{refused}");
    let shown = sole_json(&acq(&base, &["policy", "show", "--json"]))["policy"].clone();
    assert_eq!(refused["current"].clone(), shown, "{refused}");
    assert_eq!(shown["revision"], json!(1));
    assert_eq!(
        shown["value"],
        serde_json::from_str::<Value>(first).unwrap()
    );
}

#[test]
fn json_stdout_is_the_contract_surface() {
    let scratch = harness::scratch("e2e");
    let base = scratch.0.clone();
    seed_store(&base);

    // No policy yet: `policy show --json` answers `"policy": null`, exit
    // 0 — absent intent is data, not an error, and a success is one
    // object, never a bare null (C149), the MCP's `sync_policy` shape.
    // `leagues_held` beside it: the seeded tab's league, which no policy
    // names
    let out = acq(&base, &["policy", "show", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let no_policy = json!({
        "policy": null,
        "leagues_held": [{
            "realm": "pc", "policy": "none", "policy_revision": null, "policy_names_realm": false,
            "leagues_total": 1, "left_out": 0,
            "leagues": [{ "league": "Standard", "tabs": 1, "characters": 0, "named": false }],
        }],
    });
    assert_eq!(sole_json(&out), no_policy);

    // `--json` is total: a refusal is {"error": …} on stdout with exit 1,
    // not prose on stderr.
    let out = acq(&base, &["refresh", "--plan", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let err = sole_json(&out);
    assert!(
        err["error"].as_str().unwrap().contains("no sync policy"),
        "{err}"
    );

    // A typo'd policy is refused as {"error": …} naming the field, and
    // stores nothing (the show below still answers null).
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_secs":60}}}}}"#,
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        sole_json(&out)["error"]
            .as_str()
            .unwrap()
            .contains("max_age_secs")
    );
    let out = acq(&base, &["policy", "show", "--json"]);
    assert_eq!(sole_json(&out), no_policy);

    // A valid write answers the stored row, and C126's note on a league
    // the fetched league list does not hold: here no list was ever
    // fetched. Show answers the same row.
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(&base, &["policy", "set", policy, "--json"]);
    assert!(out.status.success(), "{out:?}");
    let mut row = sole_json(&out);
    assert_eq!(
        row.as_object_mut().unwrap().shift_remove("league_notes"),
        Some(
            json!([{ "realm": "pc", "league": "Standard", "list_fetched_at": null,
                       "list_fetched_at_age": "never" }])
        )
    );
    assert_eq!(row["revision"], json!(1));
    assert_eq!(row["value"], serde_json::from_str::<Value>(policy).unwrap());
    // C65: the row says which channel wrote it; no actor was claimed.
    assert_eq!(row["written_via"], json!("cli"));
    assert!(row.get("actor").is_none(), "{row}");
    // The receipt every write answers stands beside the row: a first
    // write's prior null, its undo its clear.
    let receipt = row.as_object_mut().unwrap();
    let written = receipt.shift_remove("written");
    assert_eq!(receipt.shift_remove("prior"), Some(Value::Null));
    assert!(receipt.shift_remove("target").is_some() && receipt.shift_remove("undo").is_some());
    // what follows it: the plan of the league it covers, and the league
    // list its note says was never fetched
    let offers = receipt.shift_remove("offers").unwrap();
    let lines: Vec<String> = offers
        .as_array()
        .unwrap()
        .iter()
        .map(harness::offered_line)
        .collect();
    assert_eq!(
        lines,
        [
            "acq refresh --plan --account 'Alice#1234' --realm pc --league Standard",
            "acq leagues --account 'Alice#1234'"
        ]
    );
    // the policy in words: the receipt's lines are the read's, and the
    // read's text prints them; their wording is the verbs' golden
    let said = receipt.shift_remove("said").unwrap();
    assert_eq!(written.as_ref(), Some(&row));
    let out = acq(&base, &["policy", "show", "--json"]);
    let shown = sole_json(&out);
    assert_eq!((&shown["policy"], &shown["said"]), (&row, &said));
    let line = said[0].as_str().unwrap();
    let out = acq(&base, &["policy", "show"]);
    let printed = String::from_utf8_lossy(&out.stdout);
    assert!(printed.contains(&format!("\n  {line}\n")), "{printed}");

    // A conflicting --if-revision is {"error": …} naming the current
    // revision, exit 1.
    let out = acq(
        &base,
        &["policy", "set", policy, "--if-revision", "7", "--json"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        sole_json(&out)["error"]
            .as_str()
            .unwrap()
            .contains("revision 1")
    );

    // The plan: stdout is exactly one JSON document, the plan document
    // the MCP's refresh_plan returns, whose `plan` the planner's own
    // validating parse accepts — schema stamp, recomputed derived
    // quantities and all — so what a pipe receives is what apply can
    // trust. No daemon means no quote: the reason stands beside the
    // envelope as `quote_note`, never in it, with the plan's ages and the
    // compile's notes, and nothing is said on stderr.
    let out = acq(&base, &["refresh", "--plan", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let planned = sole_json(&out);
    let envelope = planned["plan"].clone();
    let plan = RefreshPlan::from_value(&envelope)
        .unwrap_or_else(|e| panic!("its `plan` is not a valid plan envelope ({e}):\n{planned:#}"));
    assert_eq!(plan.league, "Standard");
    assert_eq!(plan.account_uuid, UUID);
    assert_eq!(plan.account_name.as_deref(), Some(USER));
    assert_eq!(plan.provider, "mock");
    assert_eq!(plan.basis.policy_revision, Some(1));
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
    assert_eq!(
        planned["uncovered_tabs"],
        json!({ "count": 0, "of": 1 }),
        "{planned}"
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{out:?}");

    // ---- the apply gates that run before any daemon contact ----
    // (ACQ_NO_SPAWN=1 stands for the whole test, so any path that reached
    // the daemon would fail with its distinct "forbids starting" error —
    // the assertions below prove each gate fires first.)

    // The staleness gate (C44), end to end: the reviewed plan cites
    // revision 1; a policy write moves intent to revision 2; applying the
    // stale plan is a structured refusal naming both revisions, whether
    // the file holds the document `--plan --json` printed or its `plan`
    // alone: `--apply` reads either.
    let document_file = base.join("stale-document.json");
    std::fs::write(&document_file, &out.stdout).unwrap();
    let envelope_file = base.join("stale-plan.json");
    std::fs::write(&envelope_file, serde_json::to_vec(&envelope).unwrap()).unwrap();
    let out = acq(&base, &["policy", "set", policy, "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["revision"], json!(2));
    for file in [&document_file, &envelope_file] {
        let apply_arg = format!("--apply={}", file.display());
        let out = acq(&base, &["refresh", &apply_arg, "--json"]);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        let err = sole_json(&out);
        let msg = err["error"].as_str().unwrap();
        assert!(
            msg.contains("revision 1") && msg.contains("revision 2") && msg.contains("replan"),
            "{}: {msg}",
            file.display()
        );
        assert!(err["offers"].is_array(), "the replan offered: {err}");
    }

    // A plan at the current revision passes the gate — and then needs the
    // daemon, which this harness forbids: the refusal is the connect
    // policy's, proving apply spends only through a daemon.
    let out = acq(&base, &["refresh", "--apply", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let msg = sole_json(&out);
    let msg = msg["error"].as_str().unwrap();
    assert!(msg.contains("ACQ_NO_SPAWN"), "{msg}");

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
            "acq refresh --plan --account 'Alice#1234' --realm pc --league Standard",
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
    let out = acq(&base, &["refresh", "--apply", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let done = sole_json(&out);
    assert_eq!(done["requests"], json!(0));
    assert!(
        done["note"].as_str().unwrap().contains("nothing to do"),
        "{done}"
    );
}

/// The adapter's part of `acq refresh --characters` (C76): the flag's
/// comma-separated ids reach the selection, which compiles with no policy
/// at all and prints the named character by id and name before the
/// apply, which here needs the daemon this harness forbids; `--all` names
/// no character; and a bare `refresh` names the flag among its choices.
#[test]
fn refresh_characters_names_characters_by_id_in_a_selection() {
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

    let out = acq(&base, &["refresh", "--characters", "c1,gone"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    for fact in [
        "a selection",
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

    let out = acq(&base, &["refresh", "--all"]);
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.contains("fetch 1 tab"), "{said}");
    assert!(!said.contains("character"), "{said}");

    let out = acq(&base, &["refresh"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--characters <id,...>"),
        "{out:?}"
    );
}

/// C36 (the sync policy; retired, its rule and reason at
/// `acquisition-plan/unit/tests/lib.rs`): `policy set` writes the
/// realms it names and keeps the rest: a poe2 policy set alone leaves
/// the pc one standing, a realm named with no leagues is removed, and
/// `--replace` alone writes the whole policy.
#[test]
fn a_poe2_policy_set_alone_leaves_the_pc_policy_standing() {
    let scratch = harness::scratch("e2e-merge");
    let base = scratch.0.clone();
    seed_store(&base);
    let pc = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let poe2 = r#"{"version":3,"realms":{"poe2":{"leagues":{"Standard":{"characters":"all","max_age_seconds":600}}}}}"#;
    let no_poe2 = r#"{"version":3,"realms":{"poe2":{"leagues":{}}}}"#;
    let set = |args: &[&str]| {
        let out = acq(&base, &[&["policy", "set"], args, &["--json"]].concat());
        assert!(out.status.success(), "{out:?}");
        sole_json(&out)
    };
    assert_eq!(set(&[pc])["revision"], json!(1));
    let both = set(&[poe2]);
    assert_eq!(both["revision"], json!(2));
    assert_eq!(
        both["value"]["realms"]["pc"],
        serde_json::from_str::<Value>(pc).unwrap()["realms"]["pc"],
        "{both}"
    );
    assert!(both["value"]["realms"]["poe2"].is_object(), "{both}");
    // The pc plan still compiles: its coverage survived the poe2 write.
    let out = acq(&base, &["refresh", "--plan", "--realm", "pc", "--json"]);
    assert!(out.status.success(), "{out:?}");
    let gone = set(&[no_poe2]);
    assert_eq!(gone["revision"], json!(3));
    assert_eq!(gone["value"], serde_json::from_str::<Value>(pc).unwrap());
    // `--replace` writes the whole: the pc realm the value omits is gone.
    let replaced = set(&[poe2, "--replace"]);
    assert_eq!(replaced["revision"], json!(4));
    assert_eq!(
        replaced["value"],
        serde_json::from_str::<Value>(poe2).unwrap()
    );
}

/// The receipt shape: `policy set --json` answers the shape every write answers
/// — `target`, `written`, `prior` (null on a first write), the flattened row's
/// `revision` the next write's — and `undo`, the command line that writes the
/// prior back whole over the revision this write left, which runs as printed
/// with a second account known; a first write's is its clear. A clear's
/// undo, the policy written again as a create, runs as printed and puts
/// the policy beyond ASCII back whole.
#[test]
fn a_policy_receipts_undo_runs_as_printed_and_so_does_a_clears() {
    let scratch = harness::scratch("e2e-policy-undo");
    let base = scratch.0.clone();
    let mock = seed_store(&base);
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    // a league beyond ASCII, which the undo carries whole through the
    // platform's shell (a pipe under Windows PowerShell 5.1 would make
    // `Café` `Caf?`)
    let pc = r#"{"version":3,"realms":{"pc":{"leagues":{"Café":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let poe2 = r#"{"version":3,"realms":{"poe2":{"leagues":{"Standard":{"characters":"all","max_age_seconds":600}}}}}"#;
    let set = |args: &[&str]| {
        let out = acq(
            &base,
            &[&["policy", "set", "--account", USER], args, &["--json"]].concat(),
        );
        assert!(out.status.success(), "{out:?}");
        sole_json(&out)
    };
    let first = set(&[pc]);
    assert_eq!(
        (
            &first["prior"],
            &first["revision"],
            &first["written"]["revision"]
        ),
        (&Value::Null, &json!(1), &json!(1)),
        "{first}"
    );
    assert_eq!(
        first["target"],
        json!({ "account": USER, "realms": ["pc"] })
    );
    assert_eq!(
        harness::offered_line(&first["undo"]),
        "acq policy clear --account 'Alice#1234' --if-revision 1"
    );
    let merged = set(&[poe2]);
    assert_eq!(
        merged["prior"]["value"],
        serde_json::from_str::<Value>(pc).unwrap()
    );
    let line = harness::offered_line(&merged["undo"]);
    // the JSON is one quoted word on every platform (C156)
    assert!(
        line.starts_with("acq policy set --account 'Alice#1234' --replace --if-revision 2 '{"),
        "{line}"
    );
    // run as printed through the shell it is printed for, `sh` or on
    // Windows PowerShell 7, `--json` added as a refusal's offers are run;
    // then, C156: on every shell this machine has, the receipt written with
    // ACQ_SHELL declaring it prints an undo that runs as printed through
    // it, `--json` added as a refusal's offers are run, and puts the
    // policy beyond ASCII back whole: `sh`, and on Windows PowerShell 7,
    // Windows PowerShell 5.1 and cmd.exe
    let out = harness::offline_printed(&base, &line.replacen("acq ", "acq --json ", 1))
        .output()
        .expect("running the printed undo");
    assert!(out.status.success(), "`{line}`: {out:?}");
    let back = sole_json(&out);
    assert_eq!(back["revision"], json!(3));
    assert_eq!(back["value"], serde_json::from_str::<Value>(pc).unwrap());
    assert_eq!(back["prior"].clone(), merged["written"].clone());
    use acquisition_search::answer::Shell;
    let mut revision = 3;
    // Git Bash's `sh` too on Windows: the four declared shells
    let mut shells = harness::shells_here();
    if cfg!(windows) {
        shells.push(Shell::Posix);
    }
    for shell in shells {
        let name = Shell::DECLARED.iter().find(|(_, s)| *s == shell).unwrap().0;
        let out =
            harness::offline_command(&base, &["policy", "set", "--account", USER, poe2, "--json"])
                .env("ACQ_SHELL", name)
                .output()
                .unwrap();
        assert!(out.status.success(), "{shell:?}: {out:?}");
        let merged = sole_json(&out);
        revision += 1;
        assert_eq!(merged["revision"], json!(revision), "{merged}");
        let line = harness::offered_line_in(&merged["undo"], shell);
        let out =
            harness::offline_printed_in(shell, &base, &line.replacen("acq ", "acq --json ", 1))
                .output()
                .expect("running the printed undo");
        assert!(out.status.success(), "{shell:?}: `{line}`: {out:?}");
        let back = sole_json(&out);
        revision += 1;
        assert_eq!(back["revision"], json!(revision), "{shell:?}: {back}");
        assert_eq!(
            back["value"],
            serde_json::from_str::<Value>(pc).unwrap(),
            "{shell:?}"
        );
        assert_eq!(
            back["prior"].clone(),
            merged["written"].clone(),
            "{shell:?}"
        );
    }
    // from the same state, the undo's words run with no shell put the
    // same policy back as its printed line did
    let out =
        harness::offline_command(&base, &["policy", "set", "--account", USER, poe2, "--json"])
            .output()
            .unwrap();
    assert!(out.status.success(), "{out:?}");
    let merged = sole_json(&out);
    harness::offered_line(&merged["undo"]);
    let back = harness::run_argv(&base, &merged["undo"], &["--json"]);
    assert_eq!(back["revision"], json!(revision + 2), "{back}");
    assert_eq!(back["value"], serde_json::from_str::<Value>(pc).unwrap());
    assert_eq!(back["prior"].clone(), merged["written"].clone());
    // the clear, naming no revision, clears the one that stands; its undo
    // writes the policy again as a create, run as printed
    let out = harness::offline_command(&base, &["policy", "clear", "--account", USER, "--json"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let cleared = sole_json(&out);
    assert_eq!(
        (&cleared["written"], &cleared["revision"]),
        (&Value::Null, &json!(revision + 3)),
        "{cleared}"
    );
    let line = harness::offered_line(&cleared["undo"]);
    let out = harness::offline_printed(&base, &line.replacen("acq ", "acq --json ", 1))
        .output()
        .expect("running the printed undo");
    assert!(out.status.success(), "`{line}`: {out:?}");
    let back = sole_json(&out);
    assert_eq!(back["revision"], json!(revision + 4), "{back}");
    assert_eq!(back["value"], serde_json::from_str::<Value>(pc).unwrap());
}

/// A saved plan reviewed with `--plan=FILE` says what its compile
/// recorded — why no quote stands, the compile's notes, the tabs outside
/// the policy — in its text and in its JSON, on every path the review
/// takes: a document with work to do, a document with none (all it covers
/// fresh, its JSON still carrying the quote's note), and a bare envelope,
/// which recorded none and says none. The table's cells are which of the
/// three each surface shows, the text's said in the words the compile
/// said it in: the quote's note as recorded, each other line as the
/// compiled plan's text says it.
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
    // the realm's characters listed, none in the league the policy covers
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
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":["t1"],"characters":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    let save = |name: &str, doc: &Value| {
        let path = base.join(name);
        std::fs::write(&path, serde_json::to_vec(doc).unwrap()).unwrap();
        path
    };
    let compiled = || {
        (sole_json(&acq(&base, &["refresh", "--plan", "--json"])), {
            let out = acq(&base, &["refresh", "--plan"]);
            assert!(out.status.success(), "{out:?}");
            String::from_utf8(out.stdout).unwrap()
        })
    };
    let (planned, planned_text) = compiled();
    assert_eq!(planned["plan"]["logical_requests"], json!(1), "{planned}");
    let with_work = save("with-work.json", &planned);
    let bare = save("bare.json", &planned["plan"]);
    // t1 fetched: the plan has nothing to do, and its document still
    // records why no quote stands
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
    let (fresh, fresh_text) = compiled();
    assert_eq!(fresh["plan"]["actions"], json!([]), "{fresh}");
    assert!(fresh["quote_note"].is_string(), "{fresh}");
    let no_work = save("no-work.json", &fresh);

    // (the text's line, the JSON's member) of each recorded observation
    let observations = [
        ("quote, when compiled: ", "quote_note"),
        ("characters: none in ", "notes"),
        ("outside the policy: ", "uncovered_tabs"),
    ];
    // each line as the compile said it: the quote's note as its document
    // recorded it, the others as its text said them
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
    let shown = |file: &std::path::Path, saved: &Value, expected: [String; 3]| {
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
        let mut cells = [(false, false); 3];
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
            [(recorded, recorded); 3],
            "{row}: (text, JSON) of the quote's note, the notes, the tabs outside"
        );
    }
}
