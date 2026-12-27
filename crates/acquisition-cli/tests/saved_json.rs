//! `acq saved` and `acq search --saved` at a terminal (C167, user-scoped intent
//! in the world's `user.db`): what the adapter adds to the verbs' saved search
//! — the parse of each spelling of `set`, the text, the refusal's shape and
//! exit, every printed command running as printed, and `--saved` beside the
//! words it excludes. The verbs' semantics is pinned once, in
//! `acquisition-verbs/tests/documents.rs` (C122). The world is seeded through
//! the store crate as `price_json.rs` seeds it, so no daemon runs:
//! `ACQ_NO_SPAWN=1` makes any contact an error.

use std::path::{Path, PathBuf};
use std::process::Output;

use acquisition_store::{Provenance, SAVED_SEARCH_SCOPE, SavedSearch, User};
use serde_json::{Value, json};

use crate::harness;

use harness::{Transcript, golden, offline_acq as acq, shell_words, sole_json};

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// `acq <args> --json`, its one document.
fn json_of(base: &Path, args: &[&str]) -> Value {
    let mut args = args.to_vec();
    args.push("--json");
    sole_json(&acq(base, &args))
}

/// A printed command run as printed: its words as a shell splits them,
/// `--json` added (a JSON pin may add it), its document; it must answer.
fn run_printed(base: &Path, line: &str) -> Value {
    let words = shell_words(line);
    assert_eq!(words[0], "acq", "{line}");
    let mut args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    args.push("--json");
    let out = acq(base, &args);
    assert!(
        out.status.success(),
        "`{line}` does not run as printed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        stderr(&out)
    );
    sole_json(&out)
}

/// A saved search of `name` written through the store's door at `id`,
/// as another writer would.
pub(crate) fn put(mock: &Path, id: &str, name: &str) {
    User::open_for(mock)
        .unwrap()
        .put::<SavedSearch>(
            SAVED_SEARCH_SCOPE,
            id,
            &json!({ "version": 2, "name": name, "query": { "text": "rarity=rare" },
                     "scope": { "realm": "pc", "membership": "live" } }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();
}

/// A saved search as a build before C194 wrote it, at version 1, the
/// text alone: through the store's door under a kind of that version.
pub(crate) fn put_v1(mock: &Path, id: &str, name: &str, text: &str) {
    User::open_for(mock)
        .unwrap()
        .put::<OlderSaved>(
            SAVED_SEARCH_SCOPE,
            id,
            &json!({ "version": 1, "name": name, "text": text,
                     "scope": { "realm": "pc", "membership": "live" } }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();
}

/// The saved search's kind as a build before C194 wrote it.
#[derive(serde::Serialize)]
#[serde(transparent)]
pub(crate) struct OlderSaved(pub(crate) Value);

impl acquisition_store::IntentValue for OlderSaved {
    const KIND: &'static str = "saved-search";
    const VERSION: i64 = 1;
    fn parse(value: &Value) -> Result<Self, String> {
        Ok(OlderSaved(value.clone()))
    }
}

/// The world of `price_json.rs`, one account and its pc facts, with no
/// saved search yet: the story starts from none.
fn world(base: &Path) -> PathBuf {
    crate::price_json::world()
        .without_saved()
        .write(base, harness::now())
}

/// The id of the one saved search named `name` the list holds.
fn id_named(base: &Path, name: &str) -> String {
    let listed = json_of(base, &["saved", "list", "--expand"]);
    let ids: Vec<&str> = listed["searches"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["name"] == name)
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    let [id] = ids.as_slice() else {
        panic!("{name}: {listed}")
    };
    id.to_string()
}

/// The three spellings of `set`, each one parse — a create carrying its
/// query and a name with no `--id`, an edit by `--id` and a query, a
/// rename by `--id` and `--name` with no query and no `--if-revision` —
/// with the list, the show, the clear and each refusal, as a person
/// reads them; `--json` is the verbs' document whole.
#[test]
fn saved_searches_are_listed_shown_set_and_cleared_at_a_terminal() {
    let scratch = harness::scratch("saved");
    let base = scratch.0.clone();
    // the life rings' tabs never fetched, so the site search's zero
    // answer, and what it offers, is read where it is asked
    let mock = crate::price_json::world()
        .without_saved()
        .unfetched(&["t1", "t2"])
        .write(&base, harness::now());
    let mut t = Transcript::offline(&base);
    t.run(
        &["saved"],
        &["no saved searches", "acq saved set --name NAME"],
    );
    t.run(
        &[
            "saved",
            "set",
            "--name",
            "rings",
            "rarity=rare   class:rings",
        ],
        &[
            "rings over pc live: rarity=rare class:rings (revision 1), was unset",
            "undoes it",
        ],
    );
    let id = id_named(&base, "rings");
    t.placeholder(&id, "id");
    put(&mock, "0000000000a2", "amulets");
    let listed = t.run(&["saved", "list"], &["2 saved searches", "0000000000a2"]);
    assert!(String::from_utf8_lossy(&listed.stdout).contains(&id));
    t.run(
        &["saved", "show", &id],
        &[
            "scope: pc live",
            "query: rarity=rare class:rings",
            "revision 1",
        ],
    );
    t.run(
        &["saved", "set", "--id", &id, "rarity=unique", "--if-revision", "1"],
        &["rarity=unique (revision 2), was rings over pc live: rarity=rare class:rings (revision 1)"],
    );
    t.run(
        &["saved", "set", "--id", &id, "--name", "unique rings"],
        &[
            "unique rings over pc live: rarity=unique (revision 3), was rings over pc live: \
             rarity=unique (revision 2)",
            "puts the prior back, whole",
        ],
    );
    put(&mock, "0000000000a3", "amulets");
    for (args, facts) in [
        (
            &["saved", "show", "amulets"][..],
            &[
                "2 saved searches are named amulets",
                "acq saved show 0000000000a2",
            ][..],
        ),
        (
            &["saved", "show", "nothing"][..],
            &[
                "no saved search has the id or the name nothing",
                "acq saved list",
            ][..],
        ),
        (
            &[
                "saved",
                "set",
                "--id",
                &id,
                "--name",
                "x",
                "--if-revision",
                "1",
            ][..],
            &["stands at revision 3", "--if-revision 3"][..],
        ),
        (
            &[
                "saved",
                "set",
                "--name",
                "x",
                "rarity=rare",
                "--if-revision",
                "1",
            ][..],
            &["`--if-revision` names the revision of the saved search `--id` names"][..],
        ),
        (
            &["saved", "set", "--name", "x", "rarity=="][..],
            &["found `=`"][..],
        ),
        (
            &["saved", "clear", "not-an-id"][..],
            &["is no saved search's id"][..],
        ),
    ] {
        let out = t.run(args, facts);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
    }
    t.run(
        &["saved", "clear", &id],
        &["cleared at revision 4", "--if-revision 0", "puts it back"],
    );
    // a site search, kept as given and read at each listing (C194); a
    // row a build before it wrote, the text alone, beside it
    let url = crate::search_json::trade_url();
    t.placeholder(crate::search_json::TRADE_ID, "trade-id");
    t.run(
        &["saved", "set", "--name", "life", "--trade", &url],
        &[
            "life over pc live: league=Standard",
            "(from a site search: partial)",
        ],
    );
    let life = id_named(&base, "life");
    t.placeholder(&life, "life-id");
    t.run(
        &["saved", "show", &life],
        &["(from a site search: partial)", "site search: https://"],
    );
    put_v1(&mock, "0000000000a4", "old", "rarity=rare   class:rings");
    t.run(
        &["saved", "list"],
        &["old", "rarity=rare class:rings", "life"],
    );
    t.run(
        &["search", "--saved", &life, "--limit", "1"],
        &["trade   ", "not run"],
    );
    // a second account holding xbox, and a create naming no realm
    // and no account is refused for the realm, each held offered
    acquisition_store::Index::load(&mock)
        .unwrap()
        .record_login("Bob#9", "u-bob", false, harness::now())
        .unwrap();
    acquisition_store::FactsWriter::open(&acquisition_store::index::account_path(&mock, "Bob#9"))
        .unwrap()
        .record(
            &acquisition_store::Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [{ "id": "b1", "name": "b1", "type": "PremiumStash", "index": 0 }] }),
            1_000,
        )
        .unwrap();
    let out = t.run(
        &["saved", "set", "--name", "x", "rarity=rare"],
        &["names no realm", "pc | xbox"],
    );
    assert_eq!(out.status.code(), Some(1));
    // --json is the verbs' document whole
    let frontend = acquisition_verbs::Frontend {
        via: "cli",
        door: acquisition_verbs::Door::Human,
        provider: "mock",
        root: base.clone(),
        journal: acquisition_verbs::JournalKnob::Default,
    };
    assert_eq!(
        json_of(&base, &["saved", "list"]),
        serde_json::to_value(acquisition_verbs::saved::list(&frontend, None, false).unwrap())
            .unwrap()
    );
    // beside a row, its run and its clear
    let mut shown = json_of(&base, &["saved", "show", "0000000000a2"]);
    let offers = shown
        .as_object_mut()
        .unwrap()
        .shift_remove("offers")
        .unwrap();
    let lines: Vec<String> = offers
        .as_array()
        .unwrap()
        .iter()
        .map(harness::offered_line)
        .collect();
    assert_eq!(
        lines,
        [
            "acq search --saved 0000000000a2",
            "acq saved clear 0000000000a2 --if-revision 1"
        ]
    );
    assert_eq!(
        shown,
        serde_json::to_value(acquisition_verbs::saved::show(&frontend, "0000000000a2").unwrap())
            .unwrap()
    );

    // a `user.db` holding the facts of an account named `user`, at the
    // literal path a build before the account path's escape kept them,
    // refused naming the move, what a refresh fetches and what it does not
    std::fs::remove_file(mock.join("user.db")).unwrap();
    for left in ["user.db-wal", "user.db-shm"] {
        assert!(!mock.join(left).exists(), "{left}");
    }
    let mut legacy = acquisition_store::FactsWriter::open(&mock.join("user.db")).unwrap();
    legacy
        .record(
            &acquisition_store::Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u", "name": "user" }),
            1_000,
        )
        .unwrap();
    drop(legacy);
    let out = t.run(
        &["saved"],
        &[
            "holds the facts of an account named user",
            "move it and its -wal and -shm files aside",
            "the next refresh fetches what the account holds now",
            "but not the history the file held",
            "the moved file is its only copy",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    golden(file!(), "list_show_set_and_clear", &t);
}

/// C194 at a terminal: `--trade` and `--trade-file` hand the site
/// search on as typed, a JSON file's query stored as its object with a
/// key the translation does not run; `--saved` runs the row's source,
/// its answer carrying the translation's report as `--trade` gives it;
/// a version 1 row runs as `acq search` runs its text.
#[test]
fn c194_a_site_search_saved_at_a_terminal_keeps_its_source_and_runs_with_its_report() {
    let scratch = harness::scratch("savedtrade");
    let base = scratch.0.clone();
    let mock = world(&base);
    let url = crate::search_json::trade_url();
    let envelope = json!({ "league": "Standard", "query": {
        "status": { "option": "online" },
        "stats": [{ "type": "and", "filters": [{ "id": "explicit.stat_9999999999" }] }]
    } });
    let file = base.join("site.json");
    std::fs::write(&file, envelope.to_string()).unwrap();
    for (args, stored) in [
        (vec!["--trade", url.as_str()], json!(url)),
        (
            vec!["--trade-file", file.to_str().unwrap()],
            envelope.clone(),
        ),
    ] {
        let mut set = vec!["saved", "set", "--name", "site", "--realm", "pc"];
        if args[0] == "--trade" {
            set.truncate(4);
        }
        set.extend(&args);
        let written = json_of(&base, &set);
        let row = &written["written"];
        assert_eq!(row["query"], json!({ "trade": stored }), "{written}");
        assert_eq!(row["scope"]["realm"], "pc", "{written}");
        let id = written["target"]["id"].as_str().unwrap().to_string();
        let saved = json_of(&base, &["search", "--saved", &id]);
        let typed = json_of(&base, &[&["search"][..], &args].concat());
        assert_eq!(saved["query"], typed["query"], "{id}");
        assert!(saved["query"]["trade"]["fidelity"].is_string(), "{saved}");
        assert_eq!(saved["query"]["text"], row["text"], "{saved}");
        // its undo, run as printed, clears it
        let undone = run_printed(&base, &harness::offered_line(&written["undo"]));
        assert_eq!(undone["written"], Value::Null, "{undone}");
    }
    put_v1(&mock, "0000000000b4", "old", "rarity=rare   class:rings");
    let stored = || {
        User::open_for(&mock)
            .unwrap()
            .get(SAVED_SEARCH_SCOPE, "0000000000b4", "saved-search")
            .unwrap()
            .unwrap()
            .value
    };
    let v1 = stored();
    assert_eq!(v1["version"], 1, "{v1}");
    assert_eq!(
        json_of(&base, &["search", "--saved", "0000000000b4"])["query"],
        json_of(
            &base,
            &["search", "--realm", "pc", "rarity=rare class:rings"]
        )["query"]
    );
    json_of(&base, &["saved", "list"]);
    json_of(&base, &["saved", "show", "0000000000b4"]);
    assert_eq!(stored(), v1, "a read rewrote the version 1 row");
}

/// Every command a receipt or a refusal of `acq saved` prints runs as
/// printed and answers: a create's undo, a clear's (which recreates over
/// the tombstone), a rename's whose name starts with `-` and whose text
/// is the language's not; a conflict's write again; an ambiguous name's
/// opens by id; a name none holds, the list.
#[test]
fn every_command_a_saved_receipt_or_refusal_prints_runs_as_printed() {
    let scratch = harness::scratch("savedrun");
    let base = scratch.0.clone();
    let mock = world(&base);
    let line = |doc: &Value, key: &str| harness::offered_line(&doc[key]);
    let created = json_of(&base, &["saved", "set", "--name", "rings", "rarity=rare"]);
    let id = created["target"]["id"].as_str().unwrap().to_string();
    assert_eq!(
        created["written"]["scope"]["realm"], "pc",
        "the one realm held"
    );
    let undone = run_printed(&base, &line(&created, "undo"));
    assert!(
        undone["written"].is_null(),
        "the create's undo clears it: {undone}"
    );
    let back = run_printed(&base, &line(&undone, "undo"));
    assert_eq!(
        back["written"]["name"], "rings",
        "the clear's undo recreates"
    );
    let edited = json_of(&base, &["saved", "set", "--id", &id, " -is:corrupted"]);
    let not = edited["written"]["text"].as_str().unwrap().to_string();
    assert!(not.starts_with('-'), "{edited}");
    let renamed = json_of(&base, &["saved", "set", "--id", &id, "--name=-rings"]);
    assert_eq!(renamed["written"]["name"], "-rings");
    let restored = run_printed(&base, &line(&renamed, "undo"));
    assert_eq!(
        (&restored["written"]["name"], &restored["written"]["text"]),
        (&json!("rings"), &json!(not))
    );
    // the edit's undo names the revision the rename moved past: refused
    // as a conflict, whose write again runs as printed and lands
    let stale = shell_words(&line(&edited, "undo"));
    let mut args: Vec<&str> = stale[1..].iter().map(String::as_str).collect();
    args.push("--json");
    let conflict = sole_json(&acq(&base, &args));
    assert_eq!(
        (&conflict["kind"], &conflict["revision"]),
        (&json!("conflict"), &restored["revision"]),
        "{conflict}"
    );
    let again = run_printed(&base, &harness::offered_line(&conflict["offers"][0]));
    assert_eq!(again["written"]["text"], "rarity=rare");
    put(&mock, "0000000000a2", "amulets");
    put(&mock, "0000000000a3", "amulets");
    let ambiguous = json_of(&base, &["search", "--saved", "amulets"]);
    assert_eq!(ambiguous["kind"], "ambiguous_saved_search", "{ambiguous}");
    for offer in ambiguous["offers"].as_array().unwrap() {
        let request = harness::offered_line(offer);
        assert!(
            request.starts_with("acq search --saved 0000000000a"),
            "{request}"
        );
        let answer = run_printed(&base, &request);
        assert_eq!(answer["query"]["text"], "rarity=rare", "{answer}");
    }
    let shown = json_of(&base, &["saved", "show", "amulets"]);
    for offer in shown["offers"].as_array().unwrap() {
        assert_eq!(
            run_printed(&base, &harness::offered_line(offer))["name"],
            "amulets"
        );
    }
    let missing = json_of(&base, &["saved", "show", "nothing"]);
    assert_eq!(missing["kind"], "saved_search_not_found");
    let listed = run_printed(&base, &harness::offered_line(&missing["offers"][0]));
    assert_eq!(listed["total"], 3);
}

/// C156: a receipt written under `ACQ_SHELL` prints its undo for the shell
/// that names, and run through that shell, on every one this machine has
/// (Git Bash's `sh` too on Windows), it puts back whole what was there: a
/// name and a text holding quotes, a space and letters beyond ASCII. The
/// undo's words, run with no shell, put back the same.
#[test]
fn c156_a_receipts_undo_runs_as_printed_through_the_shell_declared() {
    use acquisition_search::answer::Shell;
    let scratch = harness::scratch("savedshells");
    let base = scratch.0.clone();
    world(&base);
    let (name, text) = ("Café's \"rings\"", "typeLine=\"Chaos Orb\"");
    let created = json_of(&base, &["saved", "set", "--name", name, text]);
    let id = created["target"]["id"].as_str().unwrap().to_string();
    let edit = [
        "saved",
        "set",
        "--id",
        &id,
        "--name",
        "other",
        "rarity=rare",
        "--json",
    ];
    let restored = |back: &Value, how: &str| {
        assert_eq!(
            (&back["written"]["name"], &back["written"]["text"]),
            (&json!(name), &created["written"]["text"]),
            "{how}: {back}"
        );
    };
    let mut shells = harness::shells_here();
    if cfg!(windows) {
        shells.push(Shell::Posix);
    }
    for shell in shells {
        let declared = Shell::DECLARED.iter().find(|(_, s)| *s == shell).unwrap().0;
        let out = harness::offline_command(&base, &edit)
            .env("ACQ_SHELL", declared)
            .output()
            .unwrap();
        assert!(out.status.success(), "{shell:?}: {out:?}");
        let line = harness::offered_line_in(&sole_json(&out)["undo"], shell);
        let line = line.replacen("acq ", "acq --json ", 1);
        let out = harness::offline_printed_in(shell, &base, &line)
            .output()
            .expect("running the printed undo");
        assert!(out.status.success(), "{shell:?}: `{line}`: {out:?}");
        restored(&sole_json(&out), &line);
    }
    let edited = sole_json(&acq(&base, &edit));
    let back = harness::run_argv(&base, &edited["undo"], &["--json"]);
    restored(&back, "no shell");
}

/// `acq search --saved` runs the row's request: equal to `acq search`
/// with its text and its scope typed, view flags and `--account` beside
/// it; a query, `--query-file`, `--trade`, `--trade-file`, `--realm`,
/// `--place` or `--membership` beside it is refused as a continuation
/// refuses them (a saved search stores no places),
/// and `--next` and `--request` refuse it as they refuse a query.
#[test]
fn search_saved_runs_the_rows_request_and_refuses_each_word_of_scope_or_query_beside_it() {
    let scratch = harness::scratch("savedsrc");
    let base = scratch.0.clone();
    world(&base);
    let created = json_of(
        &base,
        &[
            "saved",
            "set",
            "--name",
            "chaos",
            "--membership",
            "all",
            "typeLine=\"Chaos Orb\"",
        ],
    );
    let id = created["target"]["id"].as_str().unwrap().to_string();
    let text = created["written"]["text"].as_str().unwrap().to_string();
    for view in [&[][..], &["--limit", "1"][..], &["--count", "rarity"][..]] {
        let saved: Vec<&str> = [&["search", "--saved", id.as_str()][..], view].concat();
        let typed: Vec<&str> = [
            &[
                "search",
                "--realm",
                "pc",
                "--membership",
                "all",
                text.as_str(),
            ][..],
            view,
        ]
        .concat();
        let (by_saved, by_typing) = (json_of(&base, &saved), json_of(&base, &typed));
        assert!(by_saved.get("error").is_none(), "{by_saved}");
        assert_eq!(by_saved, by_typing, "{view:?}");
    }
    let by_name = json_of(
        &base,
        &["--account", "Alice#1234", "search", "--saved", "chaos"],
    );
    assert_eq!(
        by_name["total"],
        json_of(&base, &["search", "--saved", &id])["total"]
    );
    let file = base.join("words.txt");
    std::fs::write(&file, "rarity=rare").unwrap();
    let file = file.display().to_string();
    for (beside, words) in [
        ("a query", &["rarity=rare"][..]),
        ("--query-file", &["--query-file", file.as_str()][..]),
        ("--trade", &["--trade", "abc"][..]),
        ("--trade-file", &["--trade-file", file.as_str()][..]),
        ("--realm", &["--realm", "pc"][..]),
        ("--place", &["--place", "stash/Standard/t1"][..]),
        ("--membership", &["--membership", "live"][..]),
    ] {
        let args: Vec<&str> = [&["search", "--saved", id.as_str()][..], words].concat();
        let doc = json_of(&base, &args);
        assert_eq!(doc["kind"], "view", "{beside}: {doc}");
        assert!(
            doc["error"]
                .as_str()
                .unwrap()
                .contains(&format!("{beside} has nowhere to stand beside it")),
            "{beside}: {doc}"
        );
    }
    for whole in [&["--next", "acq1.x"][..], &["--request", file.as_str()][..]] {
        let args: Vec<&str> = [&["search", "--saved", id.as_str()][..], whole].concat();
        let doc = json_of(&base, &args);
        assert!(
            doc["error"]
                .as_str()
                .unwrap()
                .contains("--saved has nowhere to stand beside it"),
            "{whole:?}: {doc}"
        );
    }
}

/// The commands a text prints between backticks, in order.
fn printed_commands(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|c| c.starts_with("acq "))
        .map(str::to_string)
        .collect()
}

/// With two accounts known, the text of `acq --account <name> saved show` and
/// of a write prints its run as that account, and the run and the clear it
/// prints run as printed. And a conflict over a row a later build wrote, at
/// revision 3 under `--if-revision 1`, offers the row's show, which runs as
/// printed.
#[test]
fn the_printed_run_carries_the_account_and_every_offer_runs_with_two_accounts() {
    let scratch = harness::scratch("savedacc");
    let base = scratch.0.clone();
    let mock = world(&base);
    acquisition_store::Index::load(&mock)
        .unwrap()
        .record_login("Bob#9", "u-bob", false, harness::now())
        .unwrap();
    let alice = "Alice#1234";
    let written = acq(
        &base,
        &[
            "--account",
            alice,
            "saved",
            "set",
            "--name",
            "rings",
            "--realm",
            "pc",
            "rarity=rare",
        ],
    );
    assert!(written.status.success(), "{}", stderr(&written));
    let id = id_named(&base, "rings");
    let shown = acq(&base, &["--account", alice, "saved", "show", &id]);
    let text = String::from_utf8_lossy(&shown.stdout).into_owned()
        + &String::from_utf8_lossy(&written.stdout);
    let commands = printed_commands(&text);
    let runs: Vec<&String> = commands.iter().filter(|c| c.contains("--saved")).collect();
    assert_eq!(runs.len(), 2, "{text}");
    for run in runs {
        assert!(run.starts_with("acq --account"), "{run}");
        let answer = run_printed(&base, run);
        assert!(answer.get("error").is_none(), "{run}: {answer}");
    }
    let clear = commands
        .iter()
        .find(|c| c.starts_with("acq saved clear"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(run_printed(&base, clear)["written"].is_null());

    // a row a later build wrote, at revision 3: the conflict offers its show
    let back = acq(
        &base,
        &[
            "saved",
            "set",
            "--name",
            "amulets",
            "--realm",
            "pc",
            "rarity=rare",
        ],
    );
    assert!(back.status.success());
    let id = id_named(&base, "amulets");
    assert!(
        acq(&base, &["saved", "set", "--id", &id, "--name", "x"])
            .status
            .success()
    );
    User::open_for(&mock)
        .unwrap()
        .put::<NewerSaved>(
            SAVED_SEARCH_SCOPE,
            &id,
            &json!({ "version": 3, "name": "x", "query": { "text": "x" }, "scope": {} }),
            Some(2),
            &Provenance::via("future"),
        )
        .unwrap();
    let conflict = json_of(
        &base,
        &[
            "saved",
            "set",
            "--id",
            &id,
            "--name",
            "renamed",
            "--if-revision",
            "1",
        ],
    );
    assert_eq!(
        (&conflict["kind"], &conflict["revision"]),
        (&json!("conflict"), &json!(3)),
        "{conflict}"
    );
    let [offer] = conflict["offers"].as_array().unwrap().as_slice() else {
        panic!("{conflict}")
    };
    // by its words: the id is minted, and PowerShell quotes one it would
    // read as a number (C156)
    let line = harness::offered_line(offer);
    assert_eq!(shell_words(&line), ["acq", "saved", "show", id.as_str()]);
    assert_eq!(run_printed(&base, &line)["revision"], 3);
}

/// A saved search as a later build would write it, through the store's
/// door: a kind of the same name whose parse takes any shape.
#[derive(serde::Serialize)]
#[serde(transparent)]
pub(crate) struct NewerSaved(pub(crate) Value);

impl acquisition_store::IntentValue for NewerSaved {
    const KIND: &'static str = "saved-search";
    const VERSION: i64 = 3;
    fn parse(value: &Value) -> Result<Self, String> {
        Ok(NewerSaved(value.clone()))
    }
}

/// A saved search written with no account and no realm, many accounts
/// known, reads the realms every account's facts hold, one store at a
/// time: with the process's descriptors capped below what every store
/// held open at once would take, the write lands over the realm they
/// all hold.
#[cfg(unix)]
#[test]
fn a_realm_read_across_every_account_opens_one_store_at_a_time() {
    use acquisition_store::{Endpoint, FactsWriter, Index};
    let scratch = harness::scratch("savedscan");
    let base = scratch.0.clone();
    let mock = world(&base);
    let mut index = Index::load(&mock).unwrap();
    for n in 0..60 {
        let (name, uuid) = (format!("Many#{n}"), format!("u-many-{n}"));
        index.record_login(&name, &uuid, false, 1).unwrap();
        let path = index.resolve(Some(&uuid)).unwrap().facts_path(&mock);
        FactsWriter::open(&path)
            .unwrap()
            .record(
                &Endpoint::Profile,
                &json!({}),
                200,
                &json!({ "uuid": uuid, "name": name }),
                1,
            )
            .unwrap();
    }
    let mut capped = harness::offline_command_capped(
        &base,
        &["saved", "set", "--name", "many", "rarity=rare"],
        48,
    );
    let out = capped.output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    let id = id_named(&base, "many");
    assert_eq!(
        json_of(&base, &["saved", "show", &id])["scope"]["realm"],
        "pc"
    );
}
