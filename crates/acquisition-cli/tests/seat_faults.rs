//! The faults seats found at the CLI, each held by the test named for it.
//! A test here drives the real binary in a scratch world against the
//! mock; nothing reaches GGG.

use std::path::{Path, PathBuf};

use acquisition_store::index::account_path;
use acquisition_store::{Annotations, Endpoint, FactsWriter, Index, IntentValue, Provenance};
use serde_json::{Value, json};

use crate::harness;

use harness::{Transcript, acq, golden, login, sole_json, start_daemon, text};

/// One account's facts in two leagues of pc, seeded through the store
/// crate with no daemon: Standard holds tab `a1` with item `i-std`,
/// Allflame holds tab `b1` with item `i-all`.
fn seed_two_leagues(base: &Path) {
    seed_two_leagues_at(base, harness::now());
}

/// A second account of [`seed_two_leagues`]'s name, `u-twin`, with
/// facts of its own: its profile and Standard's tab `a1` with the item
/// `i-std`, the ids hers are, so a command run as the wrong one of the
/// two answers rather than refuses, and what it answered says whose.
fn seed_twin(base: &Path) {
    let mock = base.join("store").join("mock");
    let at = harness::now();
    let mut index = Index::load(&mock).unwrap();
    index
        .record_login("Alice#1234", "u-twin", false, at)
        .unwrap();
    let path = index.resolve(Some("u-twin")).unwrap().facts_path(&mock);
    let mut store = FactsWriter::open(&path).unwrap();
    let mut record = |ep: Endpoint, params: Value, body: Value| {
        store.record(&ep, &params, 200, &body, at).unwrap();
    };
    record(
        Endpoint::Profile,
        json!({}),
        json!({ "uuid": "u-twin", "name": "Alice#1234" }),
    );
    record(
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        json!({ "league": "Standard" }),
        json!({ "stashes": [ { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 } ] }),
    );
    record(
        Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "a1".into(),
            sub: None,
        },
        json!({}),
        json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
            { "id": "i-std", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
    );
}

/// [`seed_two_leagues`], every response recorded at `at`.
fn seed_two_leagues_at(base: &Path, at: i64) {
    const USER: &str = "Alice#1234";
    const UUID: &str = "u-seat";
    let mock = base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    Index::load(&mock)
        .unwrap()
        .record_login(USER, UUID, false, at)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let mut record = |ep: Endpoint, params: Value, body: Value| {
        store.record(&ep, &params, 200, &body, at).unwrap();
    };
    record(
        Endpoint::Profile,
        json!({}),
        json!({ "uuid": UUID, "name": USER }),
    );
    for (league, tab, item) in [("Standard", "a1", "i-std"), ("Allflame", "b1", "i-all")] {
        record(
            Endpoint::Stashes {
                realm: "pc".into(),
                league: league.into(),
            },
            json!({ "league": league }),
            json!({ "stashes": [ { "id": tab, "name": "Gear", "type": "PremiumStash", "index": 0 } ] }),
        );
        record(
            Endpoint::Stash {
                realm: "pc".into(),
                league: league.into(),
                id: tab.into(),
                sub: None,
            },
            json!({}),
            json!({ "stash": { "id": tab, "name": "Gear", "type": "PremiumStash", "items": [
                { "id": item, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
        );
    }
}

/// A fresh daemon with nothing to restore said `keyring: ok` under
/// `ACQ_NO_KEYRING=1`: the status started as `ok` and changed only when a
/// save was tried, so the one line that says whether a login will outlive
/// the daemon was wrong until the first login.
#[test]
fn a_fresh_daemon_told_not_to_use_the_keyring_never_reports_it_ok() {
    let scratch = harness::scratch("seat-keyring");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);

    let mut t = Transcript::new(&base);
    let out = t.run(
        &["auth", "status"],
        &["keyring: unavailable: disabled by ACQ_NO_KEYRING"],
    );
    let said = text(&out);
    assert!(!said.contains("keyring: ok"), "{said}");
    golden(file!(), "auth_status_without_a_keyring", &t);

    let status: Value = sole_json(&acq(&base, &["auth", "status", "--json"]));
    assert_eq!(
        status["keyring"], "unavailable: disabled by ACQ_NO_KEYRING",
        "{status}"
    );
}

/// A price target names no league, `set` takes none, and `show` read
/// Standard unless told: the command a `set` printed as its next step
/// failed for every target outside Standard, and `--league` on `set` was
/// a usage error. `show` and `list` now read the league the facts hold
/// their target in, and a wrong `--league` is refused naming the right
/// one.
#[test]
fn a_price_target_outside_standard_reads_back_as_its_set_printed() {
    let scratch = harness::scratch("seat-league");
    let base = scratch.0.clone();
    seed_two_leagues(&base);

    let out = acq(&base, &["price", "set", "tab/pc/b1", "exact", "5", "chaos"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("next: `acq price show tab/pc/b1 --account 'Alice#1234'` reads it"),
        "{said}"
    );

    // The printed command, as printed.
    let out = acq(&base, &["price", "show", "tab/pc/b1"]);
    assert!(out.status.success(), "{}", text(&out));
    let view = sole_json(&acq(&base, &["price", "show", "tab/pc/b1", "--json"]));
    assert_eq!(view["league"], "Allflame", "{view}");

    // An item, and a container given to `list`, find their league too.
    let view = sole_json(&acq(&base, &["price", "show", "item/i-all", "--json"]));
    assert_eq!(view["league"], "Allflame", "{view}");
    let view = sole_json(&acq(
        &base,
        &["price", "list", "--in", "tab/pc/b1", "--json"],
    ));
    assert_eq!(view["league"], "Allflame", "{view}");

    // A league the target is not in is refused, naming the one it is in.
    let out = acq(
        &base,
        &["price", "show", "tab/pc/b1", "--league", "Standard"],
    );
    assert!(!out.status.success());
    let said = text(&out);
    assert!(
        said.contains("acq price show tab/pc/b1") && said.contains("--league Allflame"),
        "{said}"
    );
}

/// `price status` counted another league's rows under "name nothing in
/// these facts", the words for an orphan: of the owner's 16 rows the 11
/// that priced Allflame read as lost in Standard, and the 5 that priced
/// Standard as lost in Allflame. A row the facts hold in another league
/// is counted as that; "names nothing" is left to the row that does.
#[test]
fn another_leagues_price_row_is_never_counted_as_naming_nothing() {
    let scratch = harness::scratch("seat-rows");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    for target in ["tab/pc/b1", "item/i-all", "tab/pc/gone"] {
        let out = acq(&base, &["price", "set", target, "exact", "5", "chaos"]);
        assert!(out.status.success(), "{}", text(&out));
    }

    let mut t = Transcript::new(&base);
    t.run(
        &["price", "status", "--league", "Standard"],
        &[
            "facts: 1 location, 1 fetched (fetched ",
            "Standard / Gear); stash listing ",
            // the league the rows price is named beside the one read
            "leagues: Standard (this); also held: Allflame (1 tab, no policy)",
            "1 name nothing in this league's facts",
            "2 for other leagues",
        ],
    );
    let report = sole_json(&acq(
        &base,
        &["price", "status", "--league", "Standard", "--json"],
    ));
    assert_eq!(
        report["rows"]["other_league"],
        json!([{ "scope": "item", "id": "i-all" }, { "scope": "tab", "realm": "pc", "id": "b1" }]),
        "{report}"
    );
    assert_eq!(
        report["rows"]["unmatched"].as_array().map(Vec::len),
        Some(1)
    );

    t.run(
        &["price", "status", "--league", "Allflame"],
        &[
            "Allflame / Gear); stash listing ",
            "rows: 2 of 3 apply here",
        ],
    );
    golden(file!(), "price_status_other_leagues", &t);
}

/// `--json` was not total: a command line the parser refused printed
/// clap's text on stderr and nothing on stdout, so a program reading
/// stdout met an empty answer. It is the one document now, with
/// `kind: "usage"` and the parser's exit 2; without `--json` nothing
/// changes, and help is never a failure.
#[test]
fn a_command_line_the_parser_refuses_is_one_json_document_under_json() {
    let scratch = harness::scratch("seat-usage");
    let base = scratch.0.clone();

    let out = acq(
        &base,
        &[
            "price",
            "set",
            "tab/pc/b1",
            "exact",
            "5",
            "chaos",
            "--league",
            "Allflame",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let report = sole_json(&out);
    assert_eq!(report["kind"], "usage", "{report}");
    let message = report["error"].as_str().unwrap();
    assert!(
        message.starts_with("unexpected argument '--league'"),
        "{message}"
    );
    assert!(message.contains("Usage: acq price set"), "{message}");
    assert!(out.stderr.is_empty(), "{out:?}");

    // No verb at all is a refusal too.
    let out = acq(&base, &["--json", "no-such-verb"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(sole_json(&out)["kind"], "usage");

    // Text mode is the parser's own, untouched.
    let out = acq(&base, &["price", "set", "--league", "Allflame"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("error: "));

    // Help is an answer, in either mode.
    let out = acq(&base, &["price", "--help", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("Usage: acq price"));
}

/// An account that could not be picked offline was a message with no
/// kind, and the accounts to pick from were inside the prose. The
/// document says which failure it is in the daemon's words for the same
/// remedy, and lists the accounts.
#[test]
fn an_account_that_cannot_be_picked_says_which_failure_and_lists_the_accounts() {
    let scratch = harness::scratch("seat-account");
    let base = scratch.0.clone();

    seed_two_leagues(&base);
    Index::load(&base.join("store").join("mock"))
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();

    // One case through the binary: exit 1 and the fault's fields under
    // `--json`. Which failure each selector is, is the verbs crate's
    // (C121; `acquisition-verbs/tests/documents.rs`).
    let out = acq(&base, &["tabs", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let report = sole_json(&out);
    assert_eq!(report["kind"], "ambiguous_account", "{report}");
    assert_eq!(
        harness::usernames(&report["accounts"]),
        ["Alice#1234", "Bob#5678"],
        "{report}"
    );
    assert!(report["error"].is_string(), "{report}");
    // the owner's ruling on #246: nothing remembers an account, the
    // environment included, so a set `ACQ_ACCOUNT` is ignored, silently
    let set = harness::command(&base, &["tabs", "--json"])
        .env("ACQ_ACCOUNT", "Bob#5678")
        .output()
        .unwrap();
    assert_eq!(sole_json(&set), report, "the variable chose an account");
    assert!(
        set.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    // C51, the owner's ruling on #246: a job names its account among
    // several, refused at the frontend's door before any daemon is
    // reached, so none is spawned for it
    let job = acq(&base, &["stashes", "--league", "Standard", "--json"]);
    assert_eq!(job.status.code(), Some(1), "{job:?}");
    let refused = sole_json(&job);
    assert_eq!(refused["kind"], "ambiguous_account", "{refused}");
    assert_eq!(
        harness::usernames(&refused["accounts"]),
        ["Alice#1234", "Bob#5678"]
    );
    let status = sole_json(&acq(&base, &["daemon", "status", "--json"]));
    assert_eq!(
        status["running"],
        json!(false),
        "a daemon was spawned: {status}"
    );

    // the text named the accounts and no command to run: it prints one
    // ready command per account, the JSON's offers' own lines, each
    // running as printed; past the store's bound of ten, the rest counted
    // with the command that lists them. The kind stays `ambiguous_account`
    // (C121).
    drop(FactsWriter::open(&account_path(&base.join("store").join("mock"), "Bob#5678")).unwrap());
    let mut t = Transcript::new(&base);
    let out = t.run(
        &["tabs", "--realm", "pc", "--league", "Allflame"],
        &[
            "2 accounts are known and one is to be picked: Alice#1234, Bob#5678; name one with --account\n",
            "  `acq --account 'Alice#1234' tabs --league=Allflame --realm=pc`\n",
            "  `acq --account 'Bob#5678' tabs --league=Allflame --realm=pc`\n",
        ],
    );
    let said = stderr(&out);
    let printed: Vec<&str> = said
        .split('`')
        .filter(|c| c.starts_with("acq --account"))
        .collect();
    assert_eq!(printed.len(), 2, "{said}");
    let offers = report["offers"].as_array().unwrap();
    let lines: Vec<&str> = offers
        .iter()
        .filter_map(|o| o["request"].as_str())
        .collect();
    assert!(
        lines.iter().all(|l| l.contains("--json")),
        "the JSON's offers repeat the JSON command: {report}"
    );
    for command in printed {
        let ran = run_as_printed(&base, command);
        assert!(ran.status.success(), "`{command}`: {}", text(&ran));
    }
    // twelve accounts: ten commands, and the two left counted
    let mut index = Index::load(&base.join("store").join("mock")).unwrap();
    for n in 0..10 {
        index
            .record_login(
                &format!("Extra{n:02}#1"),
                &format!("u-x{n}"),
                false,
                harness::now(),
            )
            .unwrap();
    }
    // the sentence names the bound's count too, the rest counted, and
    // the JSON's list stays whole
    let out = t.run(
        &["tabs"],
        &[
            "12 accounts are known and one is to be picked: Alice#1234, Bob#5678, Extra00#1, Extra01#1, Extra02#1, Extra03#1, Extra04#1, Extra05#1, Extra06#1, Extra07#1, and 2 more; name one",
            "\n  and 2 more: `acq accounts --expand` lists every account\n",
        ],
    );
    let whole = sole_json(&acq(&base, &["tabs", "--json"]));
    assert_eq!(
        whole["accounts"].as_array().map(Vec::len),
        Some(12),
        "{whole}"
    );
    let ready = stderr(&out)
        .lines()
        .filter(|l| l.starts_with("  `acq --account"))
        .count();
    assert_eq!(ready, 10, "{}", stderr(&out));
    let every = run_as_printed(&base, "acq accounts --expand");
    assert!(every.status.success(), "{}", text(&every));
    golden(file!(), "account_to_pick", &t);

    // every text refusal whose JSON offers accounts prints them as ready
    // commands, by the one renderer: an account no login made, two known;
    // and a request read whole with no account, two known, printed as the
    // request the JSON offers, rebound to each account
    let scratch = harness::scratch("seat-account-unknown");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    FactsWriter::open(&account_path(&mock, "Bob#5678"))
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-bob", "name": "Bob#5678" }),
            harness::now(),
        )
        .unwrap();
    let request = base.join("request.json");
    std::fs::write(&request, r#"{"query":{"text":""}}"#).unwrap();
    let request = request.to_str().unwrap().to_string();
    // a request whose own scope names an account no login made: each
    // command carries the request rebound to an account known, never the
    // file beside a scope still naming `Missing`
    let missing = base.join("missing.json");
    std::fs::write(
        &missing,
        r#"{"scope":{"account":"Missing"},"query":{"text":""}}"#,
    )
    .unwrap();
    let missing = missing.to_str().unwrap().to_string();
    let mut t = Transcript::new(&base);
    for (args, said) in [
        (
            vec![
                "--account",
                "Missing",
                "tabs",
                "--realm",
                "pc",
                "--league",
                "Allflame",
            ],
            "no account listed here is named `Missing`",
        ),
        (
            vec!["search", "--request", request.as_str()],
            "2 accounts are known and one is to be picked",
        ),
        (
            vec!["search", "--request", missing.as_str()],
            "no account listed here is named `Missing`",
        ),
    ] {
        let out = t.run(&args, &[said]);
        let printed: Vec<String> = stderr(&out)
            .lines()
            .filter_map(|l| l.strip_prefix("  `")?.strip_suffix('`'))
            .map(str::to_string)
            .collect();
        assert_eq!(printed.len(), 2, "{args:?}: {}", stderr(&out));
        for command in &printed {
            let ran = run_as_printed(&base, command);
            assert!(ran.status.success(), "`{command}`: {}", text(&ran));
        }
    }
    golden(file!(), "account_to_pick_every_path", &t);

    // the three kinds told apart (C121): a name no login made is
    // `unknown_account`, on a store verb and on a job verb alike, the
    // door's with a daemon up; an account the index holds with no session
    // is the daemon's `not_logged_in`; and so is no account known at all
    let (_daemon, _pid) = start_daemon(&base);
    for (args, kind) in [
        (
            vec!["--account", "Missing", "--json", "store", "status"],
            "unknown_account",
        ),
        (
            vec!["--account", "Missing", "--json", "profile"],
            "unknown_account",
        ),
        (
            vec!["--account", "Bob#5678", "--json", "profile"],
            "not_logged_in",
        ),
    ] {
        let out = acq(&base, &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
        assert_eq!(sole_json(&out)["kind"], kind, "{args:?}: {}", text(&out));
    }
    let none = harness::scratch("seat-account-none");
    let out = sole_json(&acq(&none.0, &["--json", "tabs"]));
    assert_eq!(out["kind"], "not_logged_in", "{out}");
    // with none known, a name is no typo of a known one: not_logged_in,
    // as the help says
    let out = sole_json(&acq(&none.0, &["--account", "Typo", "--json", "tabs"]));
    assert_eq!(out["kind"], "not_logged_in", "{out}");
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// A job verb in text mode printed its progress lines and its payload on
/// one stream, and nothing it printed said which account the job ran as:
/// with a store known beside the login, the job verbs took the login
/// silently while every offline verb refused. Stdout is the payload
/// alone; progress is stderr's and names the account as the job holds
/// it, by its id; the JSON outcome carries the job's id and account.
#[test]
fn a_job_verb_prints_its_answer_alone_and_says_whose_job_it_was() {
    let scratch = harness::scratch("seat-job");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "alice");

    // C165: the waited job's last line says when it was submitted,
    // started and finished
    let id = harness::indexed_id(&base, "alice");
    let mut t = Transcript::new(&base);
    let done = format!("({id}): done; submitted ");
    let out = t.run(&["profile"], &[&done, ", started ", ", finished "]);
    assert!(out.status.success(), "{}", text(&out));
    let payload: Value = serde_json::from_str(&stdout(&out))
        .unwrap_or_else(|e| panic!("stdout is not the payload alone ({e}):\n{}", stdout(&out)));
    assert_eq!(payload["body"]["name"], "alice", "{payload}");
    let progress = stderr(&out);
    assert!(progress.contains(&format!("({id}): done")), "{progress}");
    golden(file!(), "a_job_verbs_progress_names_the_account", &t);

    let outcome = sole_json(&acq(&base, &["profile", "--json"]));
    assert_eq!(outcome["outcome"], "success", "{outcome}");
    assert_eq!(outcome["account"], id.as_str(), "{outcome}");
    assert!(outcome["job_id"].is_u64(), "{outcome}");
}

/// C165: a stash job for a tab no stored listing names, with none
/// stored, is admitted and its 404 fails it, and the failure said only
/// that GGG returned 404, nothing of what to do. It says its kind,
/// `not_found`, and offers the fetch of the league's listing, in JSON and
/// in one line of text; run as printed, the listing lands, and the same
/// job is then refused at submit before anything is sent (C164).
#[test]
fn c165_a_failed_fetch_offers_the_listing_that_names_its_target() {
    let scratch = harness::scratch("seat-not-found");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "alice");

    let id = harness::indexed_id(&base, "alice");
    let out = acq(
        &base,
        &[
            "stash",
            "no-such-tab",
            "--realm",
            "pc",
            "--league",
            "Standard",
            "--json",
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let doc = sole_json(&out);
    assert_eq!(
        (&doc["outcome"], &doc["kind"]),
        (&json!("failure"), &json!("not_found")),
        "{doc}"
    );
    let offers = doc["offers"].as_array().unwrap_or_else(|| panic!("{doc}"));
    assert_eq!(offers.len(), 1, "{doc}");
    assert_eq!(
        offers[0]["argv"],
        json!([
            "acq",
            "stashes",
            "--account",
            id.as_str(),
            "--realm",
            "pc",
            "--league",
            "Standard"
        ]),
        "{doc}"
    );

    let mut t = Transcript::new(&base);
    let out = t.run(
        &["stash", "no-such-tab", "--realm", "pc", "--league", "Standard"],
        &[
            "returned 404",
            &format!(
                "GGG has nothing there now; fetch what lists it again: `acq stashes --account {id} --realm pc --league Standard`"
            ),
        ],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    golden(file!(), "a_failed_fetch_and_its_way_on", &t);
    let printed = stderr(&out)
        .lines()
        .find_map(|l| l.split('`').nth(1).filter(|c| c.starts_with("acq ")))
        .map(str::to_string)
        .unwrap_or_else(|| panic!("no command printed: {}", stderr(&out)));
    let ran = run_as_printed(&base, &printed);
    assert!(ran.status.success(), "`{printed}`: {}", text(&ran));
    let again = sole_json(&acq(
        &base,
        &[
            "stash",
            "no-such-tab",
            "--realm",
            "pc",
            "--league",
            "Standard",
            "--json",
        ],
    ));
    assert_eq!(
        again["kind"], "refused",
        "the listing now refuses it: {again}"
    );
}

/// Nothing waited for a job: a `--detach`ed job was collected by polling
/// `result` until it stopped refusing. And `result` of a cancelled job
/// exited 0 with nothing a caller could use, where a waiting one exited 1.
/// `result --wait` blocks until the job is terminal; only a success
/// exits 0.
#[test]
fn a_detached_job_is_collected_by_waiting_and_a_cancelled_one_is_no_success() {
    let scratch = harness::scratch("seat-wait");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);

    let submit = |seconds: f64| -> u64 {
        let params = format!("{{\"seconds\":{seconds}}}");
        let out = acq(
            &base,
            &["submit", "sleep", "--params", &params, "--detach", "--json"],
        );
        sole_json(&out)["job_id"].as_u64().expect("a job id")
    };

    let id = submit(1.5).to_string();
    let out = acq(&base, &["result", &id, "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(sole_json(&out)["kind"], "wrong_state");
    let out = acq(&base, &["result", &id, "--wait", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let outcome = sole_json(&out);
    assert_eq!(outcome["outcome"], "success", "{outcome}");
    assert_eq!(outcome["job_id"].to_string(), id, "{outcome}");

    let id = submit(60.0).to_string();
    assert!(acq(&base, &["cancel", &id]).status.success());
    let out = acq(&base, &["result", &id, "--wait", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(sole_json(&out)["outcome"], "cancelled");
    let mut t = Transcript::new(&base);
    // C165: a result read without waiting says the job's times, the
    // cancelled sleep's submission, start and finish
    let out = t.run(
        &["result", &id],
        &["was cancelled", "submitted ", ", started ", ", finished "],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    assert!(
        stderr(&out).contains(&format!("job {id} was cancelled")),
        "{out:?}"
    );
    // and its status says all three under the table, whose `when` is
    // the latest (asserted apart from the golden: the table's `by`
    // holds the submitter's pid)
    let status = acq(&base, &["status", &id]);
    let said = text(&status);
    assert!(status.status.success(), "{said}");
    assert!(
        said.contains("finished ")
            && said.contains(&format!("job {id}: submitted "))
            && said.contains(", started "),
        "{said}"
    );
    golden(file!(), "a_cancelled_jobs_result", &t);
}

/// `status <id>` and `result <id>` said only "daemon is not running"
/// once the daemon had idled out, which it does sixty seconds after the
/// last job: a detached job's result was unreadable without starting a
/// daemon, and in real mode an agent's shell cannot start one. A finished
/// job's outcome is on disk and is answered from there, as `jobs` answers
/// the queue (C45); nothing is spawned.
#[test]
fn a_finished_jobs_result_is_answered_from_disk_with_no_daemon() {
    let scratch = harness::scratch("seat-disk");
    let base = scratch.0.clone();
    let (daemon, _pid) = start_daemon(&base);

    let out = acq(
        &base,
        &[
            "submit",
            "sleep",
            "--params",
            "{\"seconds\":0.1}",
            "--detach",
            "--json",
        ],
    );
    let id = sole_json(&out)["job_id"]
        .as_u64()
        .expect("a job id")
        .to_string();
    let waited = acq(&base, &["result", &id, "--wait", "--json"]);
    assert_eq!(waited.status.code(), Some(0), "{waited:?}");
    assert!(acq(&base, &["daemon", "stop"]).status.success());
    drop(daemon);

    // What the ledger answers is the verbs crate's (C45,
    // `acquisition-verbs/tests/daemon.rs`); here, the exit codes and the
    // text lines.
    let out = acq(&base, &["result", &id, "--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    // Stays a literal: the job's table under this line pads its `by`
    // header to the submitting pid's width, so a golden would shift.
    let said = stdout(&acq(&base, &["status", &id]));
    assert!(
        said.starts_with(&format!(
            "daemon is not running; job {id} as the ledger on disk records it"
        )),
        "{said}"
    );

    // Stays a literal: one refusal line, which a golden holds no better.
    let out = acq(&base, &["result", "999"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        stderr(&out).contains("no job 999 on disk, and the daemon is not running"),
        "{out:?}"
    );

    // Nothing above started a daemon — and with none running the status
    // still says where the last one logged.
    let status = sole_json(&acq(&base, &["daemon", "status", "--json"]));
    assert_eq!(status["running"], false, "{status}");
    let log = status["log"].as_str().expect("the last daemon's log");
    assert!(
        std::path::Path::new(log).ends_with("mock/daemon.log"),
        "{status}"
    );
    // Stays a literal: the log path's directory is the world's hash,
    // which no golden rule normalises.
    assert!(stdout(&acq(&base, &["daemon", "status"])).contains(&format!("last log: {log}")));
}

/// `auth status` with no daemon was an error, "daemon is not running",
/// where the tour called the verb the local session: it could not say
/// what a daemon would start from. It answers from the index — which
/// accounts a job command will restore and which need a login — and
/// starts nothing.
#[test]
fn auth_status_with_no_daemon_says_what_a_daemon_would_restore() {
    let scratch = harness::scratch("seat-auth");
    let base = scratch.0.clone();
    seed_two_leagues(&base);

    let out = acq(&base, &["auth", "status"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let said = stdout(&out);
    assert!(
        said.starts_with("daemon is not running, so no session is live"),
        "{said}"
    );
    assert!(
        said.contains("Alice#1234: not persisted — `acq auth` logs in again"),
        "{said}"
    );

    let status = sole_json(&acq(&base, &["auth", "status", "--json"]));
    assert_eq!(status["running"], false, "{status}");
    assert_eq!(status["accounts"][0]["username"], "Alice#1234", "{status}");
    assert_eq!(status["accounts"][0]["persisted"], false, "{status}");

    let status = sole_json(&acq(&base, &["daemon", "status", "--json"]));
    assert_eq!(status["running"], false, "{status}");
}

/// A deep selection of a map tab with no pages on record said its pages
/// "arrive with its fetch; apply, then select it again for them", and
/// after a fetch that listed none said it again, word for word: followed,
/// it loops. The plan cannot tell never fetched from fetched with none,
/// so the line says what is true of both and asks for no second round;
/// the mock's "Maps (empty)" lists no pages, and both runs print the one
/// line.
#[test]
fn a_deep_selection_of_a_tab_with_no_pages_on_record_promises_none() {
    let scratch = harness::scratch("seat-no-pages");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "alice");
    assert!(
        acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );
    let line = "pages of \"Maps (empty)\": none to fetch on record — its fetch lists any it has, \
                and one that lists none means it has none";
    let mut t = Transcript::new(&base);
    for _ in 0..2 {
        let out = t.run(&["refresh", "--tabs", "mape", "--deep"], &[line]);
        assert!(out.status.success(), "{}", text(&out));
        assert!(!stdout(&out).contains("select it again"), "{}", text(&out));
    }
    golden(file!(), "a_tab_with_no_pages_on_record", &t);
}

/// "Everything in one league" took two rounds and nothing said so: a map
/// or unique tab's substashes can be planned only once the tab has been
/// fetched, and the first apply ended on its tally. An apply now ends by
/// compiling the policy again and saying what is still planned, as a
/// number in JSON and as the next action in text, until nothing is.
#[test]
fn an_apply_ends_by_saying_what_a_new_plan_would_still_fetch() {
    let scratch = harness::scratch("seat-rounds");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "alice");
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    // The listings a plan compiles from.
    assert!(
        acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );
    assert!(acq(&base, &["characters"]).status.success());

    let mut t = Transcript::new(&base);
    let out = t.run(
        &["refresh", "--apply"],
        &[
            "next: `acq refresh --plan --account alice --realm pc --league Standard` — ",
            " more are planned now",
            // every cause the count can have (under a 60 s age, five
            // listings had gone stale)
            "what it left undone, or what went stale since",
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    let said = stdout(&out);
    let last = said.lines().last().unwrap_or_default();
    assert!(
        last.starts_with(
            "next: `acq refresh --plan --account alice --realm pc --league Standard` — "
        ) && last.contains(" more are planned now"),
        "{said}"
    );
    golden(file!(), "an_apply_ends_on_what_is_still_planned", &t);

    // The count itself is the verbs crate's (C111); the second round here
    // is what leaves nothing planned.
    let out = acq(&base, &["refresh", "--apply", "--json"]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));

    let mut t = Transcript::new(&base);
    // the facts line prints where nothing is to do, as on every plan
    let said = stdout(&t.run(
        &["refresh", "--plan"],
        &[
            "nothing to do",
            "facts: stash listed ",
            "; characters listed ",
        ],
    ));
    assert!(said.contains("nothing to do"), "{said}");
    golden(file!(), "the_second_round_leaves_nothing_planned", &t);
}

/// `search --describe` was 117,523 bytes with no way to read it in parts
/// but by knowing an entry's name, and the names were listed only in the
/// error for a wrong one. Nine tenths of the page is the computed values'
/// and the categories' definitions. Bare, it is the index: every name
/// with one line, under what a host shows whole, ending on how to read
/// an entry; `all` is the page as it was. Under C53 the index is the
/// bare answer in JSON too, and `all` the whole; the foot's words are the
/// golden `search_json/describe_at_a_terminal`.
#[test]
fn describe_is_an_index_that_names_every_entry_and_says_how_to_read_one() {
    let scratch = harness::scratch("seat-describe");
    let base = scratch.0.clone();

    let index = stdout(&acq(&base, &["search", "--describe"]));
    assert!(index.len() < 50_000, "the index is {} bytes", index.len());
    let life = index
        .lines()
        .find(|l| l.trim_start().starts_with("pseudo.total_life "))
        .expect("the index names pseudo.total_life");
    assert!(life.ends_with("(`+# total maximum Life`)"), "{life}");
    assert!(
        index.contains("\n  accessory.ring "),
        "the index names a category"
    );
    assert!(!index.contains("the sum over the item's lines of"));

    // An entry named is whole, and so is everything under `all`, in text
    // and in JSON; bare JSON is the index, as the text is.
    let entry = stdout(&acq(&base, &["search", "--describe", "pseudo.total_life"]));
    assert!(
        entry.contains("the sum over the item's lines of"),
        "{entry}"
    );
    let all = stdout(&acq(&base, &["search", "--describe", "all"]));
    assert!(all.len() > 100_000 && all.contains("the sum over the item's lines of"));
    let bare = sole_json(&acq(&base, &["search", "--describe", "--json"]));
    let line = bare["computed"][0]["what"].as_str().unwrap_or_default();
    assert!(!line.is_empty() && !line.contains(": "), "{line}");
    assert!(bare["next"].is_string(), "{bare}");
    let whole = sole_json(&acq(&base, &["search", "--describe", "all", "--json"]));
    let defined = whole["computed"][0]["what"].as_str().unwrap_or_default();
    assert!(
        defined.contains("the sum over the item's lines of"),
        "{defined}"
    );
    assert!(whole.get("next").is_none(), "{whole}");
}

/// A reader that closed stdout, as `acq … | head` leaves it, ends the
/// command quietly, in text and in JSON: nothing on stderr, where the
/// standard library's `print!` panics, and the status a shell reports of
/// any tool whose reader left. A refusal cut off so is no success either.
/// The reader is gone before the command starts, so its first write meets
/// it closed.
#[test]
fn a_reader_that_closes_stdout_leaves_nothing_on_stderr() {
    let gone = if cfg!(unix) { 141 } else { 1 };
    let scratch = harness::scratch("seat-closed-stdout");
    // the refusal among them, with a reader: this world knows no account
    let refused = acq(&scratch.0, &["--json", "tabs"]);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    for args in [
        &["search", "--describe", "all"][..],
        &["--json", "search", "--describe", "all"],
        &["--json", "tabs"],
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = harness::command(&scratch.0, args)
            .stdout(writer)
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap()
            .wait_with_output()
            .unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{args:?}");
        assert_eq!(out.status.code(), Some(gone), "{args:?}: {out:?}");
    }
}

/// `acq jobs` listed every finished job of the daemon's lifetime above
/// the ones still open, 48 rows where the question was what waits. It
/// lists the open jobs and the ten most recent finished, counts all of
/// them on its last line, and says how many it left out and how to see
/// them; JSON is every job, as before.
#[test]
fn jobs_lists_what_is_open_and_counts_the_finished_it_leaves_out() {
    let scratch = harness::scratch("seat-jobs");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);

    let mut last = String::new();
    for _ in 0..12 {
        let out = acq(
            &base,
            &[
                "submit",
                "sleep",
                "--params",
                "{\"seconds\":0}",
                "--detach",
                "--json",
            ],
        );
        last = sole_json(&out)["job_id"]
            .as_u64()
            .expect("a job id")
            .to_string();
    }
    for id in 1..=12 {
        let out = acq(&base, &["result", &id.to_string(), "--wait", "--json"]);
        assert!(out.status.success(), "{out:?}");
    }
    assert_eq!(last, "12");

    // Stays a literal: the jobs table pads its `by` header to the
    // submitting pid's width, so a golden would shift with the pid.
    let said = stdout(&acq(&base, &["jobs"]));
    let rows = said.lines().filter(|l| l.contains(" sleep ")).count();
    assert_eq!(rows, 10, "{said}");
    assert!(
        !said.contains("\n 1  "),
        "the earliest is left out:\n{said}"
    );
    assert!(
        said.contains(
            "12 jobs this daemon holds (its own and the restored): 0 running, 0 waiting, 12 done"
        ),
        "{said}"
    );
    assert!(
        said.ends_with("2 earlier finished jobs not listed (`acq jobs --all`)\n"),
        "{said}"
    );

    let said = stdout(&acq(&base, &["jobs", "--all"]));
    assert_eq!(
        said.lines().filter(|l| l.contains(" sleep ")).count(),
        12,
        "{said}"
    );
    assert!(!said.contains("not listed"), "{said}");

    // the same document (C149): every job counted, ten finished listed
    let listed = sole_json(&acq(&base, &["jobs", "--json"]));
    assert_eq!(listed["total"], 12, "{listed}");
    assert_eq!(listed["by_state"]["done"], 12, "{listed}");
    assert_eq!(
        listed["rows"].as_array().map(Vec::len),
        Some(10),
        "{listed}"
    );
    assert_eq!(listed["finished_left_out"], 2, "{listed}");
    let all = sole_json(&acq(&base, &["jobs", "--all", "--json"]));
    assert_eq!(all["rows"].as_array().map(Vec::len), Some(12), "{all}");
}

/// `daemon stop` said one line, and the next job command said "not
/// logged in": a session the keyring does not hold lives in the daemon
/// alone, so stopping it is a logout, and nothing said so. The stop names
/// the accounts it logged out.
#[test]
fn stopping_a_daemon_says_which_logins_ended_with_it() {
    let scratch = harness::scratch("seat-stop");
    let base = scratch.0.clone();
    let (daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "alice");

    let mut t = Transcript::new(&base);
    let out = t.run(
        &["daemon", "stop"],
        &["logged out with it: alice — not in the keyring"],
    );
    let said = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        said.contains("logged out with it: alice — not in the keyring"),
        "{said}"
    );
    golden(file!(), "a_stop_names_the_logins_it_ended", &t);
    drop(daemon);

    // With no session there is nothing to say.
    let (_daemon, _pid) = start_daemon(&base);
    let stopped = sole_json(&acq(&base, &["daemon", "stop", "--json"]));
    assert_eq!(stopped["sessions_ended"], json!([]), "{stopped}");
}

/// `acq tabs` printed every tab of the league with its only summary on
/// the last line: 355 KB for the owner's Standard, enough to turn a
/// reader away or fill its context. The counts are the first line, and a
/// league of more than ten tabs is counted by type with its ten largest
/// (C53, the one rule, a league of thirty or fewer included); `--limit`
/// lists more, `--expand` every tab. `--json` is the same document
/// (C115): its tabs are `rows`, cut the same way, every one under
/// `--expand` — the refresh-run script reads them there, and aborts on a
/// flat list. The head's items are the tabs' alone, and it says so with
/// the command that counts the characters' (without it, `20231 items`
/// read as the league's, where `price status` said 21311, and the
/// difference was worked out by arithmetic).
#[test]
fn tabs_says_its_counts_first_and_that_its_items_are_the_tabs_alone() {
    let scratch = harness::scratch("seat-tabs");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mut t = Transcript::new(&base);
    let said = stdout(&t.run(&["tabs", "--league", "Standard"], &["1 tabs in Standard: 1 fetched; 1 items in tabs (characters apart: `acq store characters --account 'Alice#1234' --realm pc --league Standard`)"]));
    assert!(
        said.contains("a1"),
        "a small league is listed whole:\n{said}"
    );

    // Forty more tabs listed and never fetched.
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let stashes: Vec<Value> = (0..41)
        .map(|i| {
            if i == 0 {
                json!({ "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 })
            } else {
                json!({ "id": format!("q{i}"), "name": format!("Dump {i}"), "type": "QuadStash", "index": i })
            }
        })
        .collect();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": stashes }),
            harness::now(),
        )
        .unwrap();
    drop(store);

    let said = stdout(&t.run(
        &["tabs", "--league", "Standard"],
        &[
            "41 tabs in Standard: 1 fetched, 40 never fetched; 1 items",
            "next: `acq --account 'Alice#1234' tabs --league=Standard --expand` lists all 41",
        ],
    ));
    assert!(
        said.lines().count() < 25,
        "a large league is counted, never listed:\n{said}"
    );
    let all = stdout(&acq(&base, &["tabs", "--league", "Standard", "--expand"]));
    assert!(all.contains("q40") && all.lines().count() > 41, "{all}");
    // The document `--json` prints is the search crate's (`tabs.rs`).

    // The next commands keep the league shown: they named Standard's
    // defaults whatever league the summary was of.
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Hard Mode".into(),
            },
            &json!({ "league": "Hard Mode" }),
            200,
            &json!({ "stashes": stashes }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    t.run(
        &["tabs", "--league", "Hard Mode"],
        &[
            "`acq --account 'Alice#1234' tabs '--league=Hard Mode' --expand` lists all 41",
            r#"`acq search --account 'Alice#1234' --realm pc 'league="Hard Mode"' --count tab`"#,
        ],
    );
    // Twenty tabs, thirty or fewer: counted and the ten listed, like any
    // league over the bound; `--limit` lists more.
    let small: Vec<Value> = stashes[..20].to_vec();
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Small".into(),
            },
            &json!({ "league": "Small" }),
            200,
            &json!({ "stashes": small }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    t.run(
        &["tabs", "--league", "Small"],
        &[
            "20 tabs in Small: 0 fetched, 20 never fetched; 0 items",
            "the 10 with the most items:",
            "`acq --account 'Alice#1234' tabs --league=Small --expand` lists all 20",
        ],
    );
    t.run(
        &["tabs", "--league", "Small", "--limit", "15"],
        &["the 15 with the most items:"],
    );
    golden(file!(), "tabs_counts_first", &t);
    let all = stdout(&acq(&base, &["tabs", "--expand", "--league", "Hard Mode"]));
    assert!(all.contains("q40") && all.lines().count() > 41, "{all}");
    let counted = acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            r#"league="Hard Mode""#,
            "--count",
            "tab",
        ],
    );
    assert!(counted.status.success(), "{}", text(&counted));
}

/// An answer of "0 matches" for a unique the person owns could say that
/// 437 of 521 unique-stash tabs were never fetched and not which — `tabs`
/// listed a league whole or its ten largest, with no selection. `--type`
/// and `--never-fetched` select the rows under the league's counts, the
/// same cut and `--expand` listing the rest; the scope line's pointer
/// lists the never fetched.
#[test]
fn tabs_lists_the_never_fetched_of_one_type() {
    let scratch = harness::scratch("seat-tabs-never");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let mut stashes: Vec<Value> =
        vec![json!({ "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 })];
    stashes.extend((1..=40).map(
        |i| json!({ "id": format!("u{i}"), "name": format!("Uniques {i}"), "type": "UniqueStash", "index": i }),
    ));
    stashes.push(json!({ "id": "f1", "name": "Folder", "type": "Folder", "index": 41 }));
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": stashes }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    // What the selection holds is the search crate's (`tabs.rs`); here,
    // the flags read as it, in the text.
    // the text: the league's counts, the selection in words, the rows,
    // and what lists the rest
    let mut t = Transcript::new(&base);
    t.run(
        &["tabs", "--league", "Standard", "--type", "UniqueStash", "--never-fetched"],
        &[
            "40 never-fetched UniqueStash tabs",
            "10 of 40 shown: `acq --account 'Alice#1234' tabs --type=UniqueStash --never-fetched --league=Standard --expand` lists all",
        ],
    );
    t.run(
        &[
            "tabs", "--league", "Standard",
            "--type",
            "UniqueStash",
            "--never-fetched",
            "--limit",
            "25",
        ],
        &["25 of 40 shown: `acq --account 'Alice#1234' tabs --limit=25 --type=UniqueStash --never-fetched --league=Standard --expand` lists all"],
    );
    golden(file!(), "tabs_never_fetched_of_a_type", &t);
    let all = stdout(&acq(
        &base,
        &[
            "tabs",
            "--league",
            "Standard",
            "--type",
            "UniqueStash",
            "--never-fetched",
            "--expand",
        ],
    ));
    assert!(all.contains("u40") && !all.contains("shown:"), "{all}");
}

/// `show` printed `price   none (none)` for an unpriced item — the
/// listing state's kind beside its status — which read as two empty
/// fields until `price show` explained it. The line says why none, in the
/// words its JSON carries.
#[test]
fn shows_price_line_says_why_none() {
    let scratch = harness::scratch("seat-price-why");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(
        &["show", "i-std"],
        &["price   none (nothing applies) · why: acq price show "],
    ));
    let line = shown
        .lines()
        .find(|l| l.starts_with("price   "))
        .unwrap_or_else(|| panic!("{shown}"));
    assert!(!line.contains("(none)"), "{line}");
    golden(file!(), "show_price_line_why_none", &t);
    let doc = sole_json(&acq(&base, &["show", "--json", "i-std"]));
    assert_eq!(doc["price"]["why"], "nothing applies", "{}", doc["price"]);
}

/// A daemon with `alice` logged in, a Standard policy over every tab and
/// the stash listing on record; the plan document compiled from it is
/// written to `plan.json` under `base` as `--plan --json` prints it, and
/// its envelope returned beside the file's `--apply` and the login's
/// guard.
fn a_saved_plan(base: &Path) -> (String, Value, harness::StopOnDrop) {
    let guard = login(base, "alice");
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(base, &["policy", "set", policy]).status.success());
    assert!(
        acq(base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );
    let out = acq(base, &["refresh", "--plan", "--json"]);
    let plan = sole_json(&out)["plan"].clone();
    let path = base.join("plan.json");
    std::fs::write(&path, &out.stdout).unwrap();
    (format!("--apply={}", path.display()), plan, guard)
}

/// A saved plan applied later said its listings' ages as at the plan's
/// making with `ago`, so two applies minutes apart printed one frozen
/// `stash listed 53s ago`. Each age names its clock: the listing's before
/// the plan, as the envelope's own words measure it, and the plan's at
/// the answer's time.
#[test]
fn an_applied_plan_says_its_listings_before_the_plan_and_its_own_age_now() {
    let scratch = harness::scratch("seat-plan-age");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let (_, _, _login) = a_saved_plan(&base);
    // two rounds: the second fetches the substashes the first revealed
    for _ in 0..2 {
        let out = acq(&base, &["refresh", "--apply", "--json"]);
        assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    }
    // a plan with nothing to do, made two minutes ago over a stash list
    // 53 seconds older than it
    let mut plan = sole_json(&acq(&base, &["refresh", "--plan", "--json"]))["plan"].clone();
    assert_eq!(plan["actions"], json!([]), "{plan}");
    let made = harness::now() - 150;
    plan["generated_at"] = json!(made);
    plan["basis"]["snapshot_taken_at"] = json!(made);
    plan["basis"]["stash_listing"]["fetched_at"] = json!(made - 53);
    let path = base.join("later.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&plan).unwrap()).unwrap();
    let said = stdout(&acq(
        &base,
        &["refresh", &format!("--apply={}", path.display())],
    ));
    let facts = said
        .lines()
        .find(|l| l.starts_with("facts: "))
        .unwrap_or_else(|| panic!("{said}"));
    assert_eq!(
        facts, "facts: stash listed 53s before the plan; plan made 2m ago",
        "{said}"
    );
    // the reviewed file's audit view says its basis by the same clocks
    let audit = stdout(&acq(
        &base,
        &["refresh", &format!("--plan={}", path.display()), "--expand"],
    ));
    let basis = audit
        .lines()
        .find(|l| l.starts_with("basis: "))
        .unwrap_or_else(|| panic!("{audit}"));
    assert_eq!(
        basis,
        format!(
            "basis: stash listed 53s before the plan (response {}), characters never listed; plan made 2m ago",
            plan["basis"]["stash_listing"]["response_id"]
        ),
        "{audit}"
    );
}

/// C111. A plan file applied twice fetched twice: the same command run
/// again spent seven requests on tabs seconds fresh, and the limiter held
/// the next round 292 s. A plan spends each request once, so the second
/// apply sends nothing, says what spent the plan, and is no failure.
#[test]
fn a_plan_file_applied_twice_sends_nothing_the_second_time() {
    let scratch = harness::scratch("seat-replay");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let (apply, plan, _login) = a_saved_plan(&base);
    let planned = plan["logical_requests"].as_u64().expect("a count");
    assert!(planned > 1, "{plan}");

    // What spent the plan is the verbs crate's (C111,
    // `a_plan_applied_twice_is_spent_the_second_time`); here, the exit
    // codes and the line the second apply says.
    let first = acq(&base, &["refresh", &apply, "--json"]);
    assert_eq!(first.status.code(), Some(0), "{}", text(&first));

    let spent = format!(
        "nothing to do: every request of this plan is spent — {planned} fetched after it was compiled, the latest "
    );
    let mut t = Transcript::new(&base);
    let out = t.run(&["refresh", &apply], &[&spent]);
    assert!(out.status.success(), "{}", text(&out));
    let said = stdout(&out);
    assert!(said.starts_with(&spent), "{said}");
    golden(file!(), "a_spent_plan_applied_again", &t);
}

/// C111, across doors: a fetch `acq stash` queued spends the plan's
/// action for that tab. The verb spells its request with `"sub": null`
/// where a plan's omits `sub`, and the guard compared the two as JSON,
/// so an apply behind a waiting `acq stash` queued the tab a second time.
#[test]
fn an_apply_behind_a_waiting_stash_fetch_does_not_queue_it_again() {
    let scratch = harness::scratch("seat-door");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let (apply, plan, _login) = a_saved_plan(&base);
    let tab = plan["actions"][0]["id"]
        .as_str()
        .expect("a tab id")
        .to_string();
    let other = plan["actions"][1]["id"].as_str().expect("a second tab");

    // Spend the stash route's burst so the next fetches wait — on
    // another tab, which spends that tab's action and not this one's.
    let params = json!({ "realm": "pc", "league": "Standard", "id": other, "deep": false });
    for _ in 0..20 {
        let out = acq(
            &base,
            &[
                "submit",
                "stash",
                "--params",
                &params.to_string(),
                "--detach",
                "--json",
            ],
        );
        assert!(out.status.success(), "{}", text(&out));
    }
    let open_jobs = || {
        sole_json(&acq(&base, &["jobs", "--all", "--json"]))["rows"]
            .as_array()
            .expect("a list of jobs")
            .clone()
    };
    // Run `args` until `found` lists its job, then leave its client:
    // the job stays.
    let held = |args: &[&str], found: &dyn Fn(&[Value]) -> Option<Value>| {
        let mut child = harness::command(&base, args)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawning acq");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        let job = loop {
            if let Some(job) = found(&open_jobs()) {
                break job;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "never listed: {args:?}"
            );
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        let _ = child.kill();
        let _ = child.wait();
        job
    };

    held(&["stash", &tab], &|jobs| {
        jobs.iter()
            .find(|j| j["kind"] == "stash" && j["params"].get("sub") == Some(&Value::Null))
            .cloned()
    });

    let applied = held(&["refresh", &apply, "--json"], &|jobs| {
        jobs.iter().find(|j| j["kind"] == "apply").cloned()
    });
    let sent: Vec<&Value> = applied["params"]["jobs"]
        .as_array()
        .expect("the apply's requests")
        .iter()
        .map(|job| &job["params"]["id"])
        .collect();
    assert!(
        !sent.contains(&&json!(tab)),
        "the apply queued the tab `acq stash` holds: {applied}"
    );
    assert_eq!(
        sent.len() + 2,
        plan["actions"].as_array().map_or(0, Vec::len),
        "{applied}"
    );
}

/// C111, the retry: an apply whose caller gave up while its fetches
/// waited on the limiter is run again. The first apply's requests are
/// still queued, so the store shows nothing fetched; the daemon's own
/// list is what says they are spent, and the second apply names the job
/// to wait for instead of queueing every request a second time.
#[test]
fn an_apply_retried_while_its_requests_wait_queues_nothing_more() {
    let scratch = harness::scratch("seat-retry");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let (apply, plan, _login) = a_saved_plan(&base);

    // Spend the stash route's burst so the apply's fetches wait.
    let tab = plan["actions"][0]["id"].as_str().expect("a tab id");
    let params = json!({ "realm": "pc", "league": "Standard", "id": tab, "deep": false });
    for _ in 0..20 {
        let out = acq(
            &base,
            &[
                "submit",
                "stash",
                "--params",
                &params.to_string(),
                "--detach",
                "--json",
            ],
        );
        assert!(out.status.success(), "{}", text(&out));
    }
    let open_jobs = || {
        sole_json(&acq(&base, &["jobs", "--all", "--json"]))["rows"]
            .as_array()
            .expect("a list of jobs")
            .clone()
    };
    // The burst's first fetch lands, so the tab it fetched is spent by
    // its fetch and not by the jobs still queued behind it: sends start
    // 200 ms apart, the first that long after the route's probe.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while !open_jobs()
        .iter()
        .any(|j| j["kind"] == "stash" && j["state"] == "done")
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the burst's first fetch never landed"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    // The caller that gives up: the apply is started and never read.
    let mut first = harness::command(&base, &["refresh", &apply, "--json"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("spawning acq");
    let parent = loop {
        let jobs = open_jobs();
        let fanned_out = jobs.iter().find(|j| j["kind"] == "apply").filter(|apply| {
            let children = jobs.iter().filter(|j| j["parent"] == apply["id"]).count();
            children
                == apply["params"]["jobs"]
                    .as_array()
                    .map_or(usize::MAX, Vec::len)
        });
        if let Some(apply) = fanned_out {
            break apply["id"].as_u64().expect("an id");
        }
        assert!(
            std::time::Instant::now() < deadline,
            "the apply never fanned out: {jobs:?}"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    };
    let _ = first.kill();
    let _ = first.wait();

    // What the daemon's list spends is the verbs crate's (C111,
    // `a_plan_held_whole_by_a_queued_job_has_no_remaining_count`); here,
    // the exit code and the text: the shared note names the job holding
    // the requests, and the CLI's own way to wait for it follows.
    // Stays a literal: the apply above is killed mid-fan-out by design,
    // so what this one finds queued is a race a golden would freeze.
    let out = acq(&base, &["refresh", &apply]);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out));
    let said = stdout(&out);
    assert!(said.contains(&format!("in job {parent}")), "{said}");
    assert!(
        said.contains("`acq result ") && said.contains(" --wait`"),
        "{said}"
    );
}

/// A reader took `exact` for "the site would show me the same": the
/// translation's fidelity is how far the text is the site's search, and
/// the items are the store's, worn and stashed, priced or not, and what
/// the site's item search shows of each is its `site`. Every translation
/// says so under its first line, an exact one too, and each clause with
/// no stash meaning is named with its note, not by its key alone.
#[test]
fn a_trade_answer_says_its_items_are_the_stores_whatever_its_fidelity() {
    let scratch = harness::scratch("seat-trade-over");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mut child = harness::command(&base, &["search", "--realm", "pc", "--trade-file", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write as _;
    child
        .stdin
        .take()
        .unwrap()
        .write_all(br#"{"query": {"status": {"option": "online"}, "type": "Chaos Orb"}}"#)
        .unwrap();
    let out = child.wait_with_output().unwrap();
    let shown = stdout(&out);
    let lines: Vec<&str> = shown.lines().collect();
    assert!(
        lines[0].starts_with("trade   from the query JSON: exact"),
        "{shown}"
    );
    // the line under the first: its words are the golden `trade_over_line`'s
    assert!(lines[1].starts_with("        over      "), "{shown}");
    // the link, or why none (C195): its words are the goldens'
    assert!(lines[2].starts_with("        link      "), "{shown}");
    assert!(
        lines[3].starts_with(
            "        reported  status  Online, available or securable is the seller's state"
        ),
        "{shown}"
    );
}

/// The never-fetched were named under a zero total alone, so an answer
/// of N said nothing of what it could not see. Every total over a scope
/// with a never-fetched location says so.
#[test]
fn every_total_says_what_was_never_fetched_not_a_zeros_alone() {
    let scratch = harness::scratch("seat-never");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    // a third tab, listed and never fetched
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                                  { "id": "a2", "name": "Never", "type": "PremiumStash", "index": 1 } ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    for (query, total) in [
        ("league=Standard", "total   1 match"),
        ("league=Nowhere", "total   0 matches"),
    ] {
        t.run(
            &["search", "--realm", "pc", query],
            &[
                total,
                "1 location was never fetched: nothing here says what it holds",
            ],
        );
    }
    golden(file!(), "every_total_says_the_never_fetched", &t);
}

/// C188: tables from an older release than the items read a reworded line
/// as lacked, and nothing said so. Under the total, beside the
/// never-fetched, an answer says when the tables' release is not the one
/// its characters were last fetched from, and what cures it: one realm a
/// release ahead, one behind, one at the tables' (neither sentence), and
/// every realm, each sentence opening with its realm. The releases are
/// the tables' own, one either side.
#[test]
fn the_total_says_when_the_tables_and_the_characters_are_from_different_releases() {
    let scratch = harness::scratch("seat-releases");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let tables = acquisition_search::class::table().unwrap().game();
    let (major, minor) = acquisition_store::release(tables).unwrap();
    let (r, ahead, behind) = (
        format!("{major}.{minor}"),
        format!("{major}.{}", minor + 1),
        format!("{major}.{}", minor - 1),
    );
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    for (realm, version) in [
        ("pc", format!("{ahead}.0")),
        ("xbox", format!("{behind}.2")),
        ("sony", format!("{r}.0b")),
    ] {
        let character = json!({ "id": format!("c-{realm}"), "name": format!("On{realm}"),
                                "league": "Standard", "metadata": { "version": version } });
        store
            .record(
                &Endpoint::Characters {
                    realm: realm.into(),
                },
                &json!({ "realm": realm }),
                200,
                &json!({ "characters": [character.clone()] }),
                harness::now(),
            )
            .unwrap();
        store
            .record(
                &Endpoint::Character {
                    realm: realm.into(),
                    name: format!("On{realm}"),
                },
                &json!({ "realm": realm }),
                200,
                &json!({ "character": character }),
                harness::now(),
            )
            .unwrap();
    }
    drop(store);
    // each sentence in two, either side of its age, which the golden
    // normalises and the facts are read before
    let ahead_words =
        format!("these tables read release {r} and a character here was fetched from {ahead} (");
    let ahead_cure = format!(
        "ago): an item of {ahead} may read undecided, or lack a line the tables do not know, until a newer acq"
    );
    let behind_words = format!(
        "these tables read release {r} and no character here was fetched from it, the newest from {behind} ("
    );
    let behind_cure =
        "ago): items may show earlier wording the tables do not read; a fetch cures it".to_string();
    let mut t = Transcript::new(&base);
    t.run(&["search", "--realm", "pc"], &[&ahead_words, &ahead_cure]);
    t.run(
        &["search", "--realm", "xbox"],
        &[&behind_words, &behind_cure],
    );
    let at = t.run(&["search", "--realm", "sony"], &["total   0 matches"]);
    assert!(!text(&at).contains("these tables read"), "{}", text(&at));
    t.run(
        &["search", "--realm", "all"],
        &[
            &format!("on pc: {ahead_words}"),
            &format!("on xbox: {behind_words}"),
        ],
    );
    golden(file!(), "the_tables_and_the_characters_releases", &t);
}

/// A map search printed the flat "2940 locations never fetched" a ring
/// search printed, beside a map tab 61 of 2,550 fetched, and pointed at
/// `--view locations`, which is not built. C118 (an answer's ages;
/// retired, its rule and reason at the search crate's
/// `tests/seat_faults.rs`): the scope line names the types with the most
/// never fetched, counts the rest, and points at the list that exists.
///
/// Its list age names the set it is the oldest of, as the `scope` gloss
/// does (without it, `location list seen 57d ago` read as the stash
/// list's, 53 days old, where it was a character list's).
#[test]
fn the_scope_line_names_the_never_fetched_by_tab_type_and_the_lists_its_age_is_the_oldest_of() {
    let scratch = harness::scratch("seat-by-type");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                                  { "id": "m1", "name": "Maps", "type": "MapStash", "index": 1 },
                                  { "id": "m2", "name": "More maps", "type": "MapStash", "index": 2 },
                                  { "id": "m3", "name": "Old maps", "type": "MapStash", "index": 3 },
                                  { "id": "u1", "name": "Uniques", "type": "UniqueStash", "index": 4 },
                                  { "id": "u2", "name": "More uniques", "type": "UniqueStash", "index": 5 },
                                  { "id": "g1", "name": "Gems", "type": "GemStash", "index": 6 },
                                  { "id": "c1", "name": "Coin", "type": "CurrencyStash", "index": 7 },
                                  { "id": "e1", "name": "Essence", "type": "EssenceStash", "index": 8 } ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(
        &["search", "--realm", "pc", "league=Standard"],
        &[
            "MapStash 3 of 3",
            "2 more in 2 other types",
            " · location lists seen, the oldest ",
        ],
    ));
    // a store that holds no list says so
    let mock = base.join("store").join("mock");
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bare", false, harness::now())
        .unwrap();
    FactsWriter::open(&account_path(&mock, "Bob#5678"))
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-bare", "name": "Bob#5678" }),
            harness::now(),
        )
        .unwrap();
    t.run(
        &[
            "search",
            "--account",
            "Bob#5678",
            "--realm",
            "pc",
            "league=Standard",
        ],
        &[" · no location list seen"],
    );
    golden(file!(), "scope_line_by_tab_type", &t);
    // what the scope block's ages and counts are over, said for each
    // scope: a scope's places where it names some (C204), the realm-wide
    // rule otherwise
    let gloss = stdout(&acq(&base, &["search", "--describe=scope"]));
    for said in [
        "`list_seen` when the oldest of the lists the scope reads was last seen: under `places`, the lists naming them; else under a query fixing one league a list names, that league's tab list and the realm's character list, otherwise every list of the realm",
        "counted as `tabs` counts a type, over the scope's realm in every league, or its `places`, whatever the query asks",
    ] {
        assert!(gloss.contains(said), "{said}: {gloss}");
    }
    assert!(!shown.contains("--view locations"), "{shown}");
    // the pointer, parsed from the line and run as printed, lists the
    // never fetched of the league it names
    let line = shown
        .lines()
        .find(|l| l.contains("never fetched:"))
        .unwrap_or_else(|| panic!("{shown}"));
    let pointer = line
        .split(" · each tab: ")
        .nth(1)
        .unwrap_or_else(|| panic!("no pointer: {line}"));
    let out = run_as_printed(&base, pointer);
    assert!(out.status.success(), "`{pointer}`: {}", text(&out));
    let listed = stdout(&out);
    assert!(
        listed.contains("8 never-fetched tabs") && listed.contains("m3"),
        "`{pointer}` lists other than the never fetched:\n{listed}"
    );
}

/// The scope line's `tabs` pointer named no league, so it listed
/// Standard while the never fetched the scope counted sat in another
/// league, and a reader who followed it found none of them. C118: the
/// pointer names the league the query fixes, or, where it fixes none, the
/// league holding the most never-fetched tabs, with the others counted;
/// run as printed, it lists them.
#[test]
fn the_tabs_pointer_names_the_league_its_never_fetched_tabs_are_in() {
    let scratch = harness::scratch("seat-pointer-league");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    for (league, tabs) in [
        (
            "Standard",
            json!([ { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                             { "id": "a2", "name": "Never here", "type": "PremiumStash", "index": 1 } ]),
        ),
        (
            "Allflame",
            json!([ { "id": "b1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                             { "id": "b2", "name": "Maps", "type": "MapStash", "index": 1 },
                             { "id": "b3", "name": "Uniques", "type": "UniqueStash", "index": 2 } ]),
        ),
    ] {
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: league.into(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": tabs }),
                harness::now(),
            )
            .unwrap();
    }
    drop(store);
    let mut t = Transcript::new(&base);
    let mut pointer = |query: &str, facts: &[&str]| {
        let shown = stdout(&t.run(&["search", "--realm", "pc", query], facts));
        let line = shown
            .lines()
            .find(|l| l.contains("never fetched:"))
            .unwrap_or_else(|| panic!("{shown}"))
            .to_string();
        line[line
            .find(" · each tab: ")
            .unwrap_or_else(|| panic!("{line}"))..]
            .to_string()
    };
    const ALLFLAME: &str =
        " · each tab: acq tabs --account 'Alice#1234' --realm pc --league Allflame --never-fetched";
    assert_eq!(
        // a query fixed to Allflame still counts Standard's never-fetched
        // tab, and the line says why
        pointer(
            "league=Allflame",
            &[
                "--league Allflame --never-fetched",
                "PremiumStash 1 of 3, UniqueStash 1 of 1 (counted over every location in the realm, in every league, whatever the query asks, since what a never-fetched location holds is unknown)",
            ]
        ),
        ALLFLAME
    );
    pointer("league=Standard", &["--league Standard --never-fetched"]);
    // no league fixed: the league holding the most, the others counted
    assert_eq!(
        pointer(
            "rarity=normal",
            &["1 other league holds never-fetched tabs"]
        ),
        format!("{ALLFLAME} · 1 other league holds never-fetched tabs")
    );
    golden(file!(), "tabs_pointer_names_its_league", &t);
    // run as printed, the command lists the never-fetched tabs it points at
    let args: Vec<String> = ALLFLAME
        .trim_start_matches(" · each tab: acq ")
        .split(' ')
        .map(|w| w.trim_matches('\'').to_string())
        .collect();
    let args: Vec<&str> = ["--json"]
        .into_iter()
        .chain(args.iter().map(String::as_str))
        .collect();
    let listed = sole_json(&acq(&base, &args));
    let never: Vec<&str> = listed["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| t["fetched_at"].is_null())
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert_eq!(never, ["b2", "b3"], "{listed}");
}

/// A term's counts were read as the answer's: "26 matched" for the
/// totem line where the answer held one shield, a term's 168 beside a
/// total of 160. The terms block says each term is counted alone over the
/// scope and never over the matches.
#[test]
fn the_terms_block_says_it_is_never_over_the_matches() {
    let scratch = harness::scratch("seat-terms");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let shown = stdout(&acq(&base, &["search", "--realm", "pc", "league=Standard"]));
    assert!(
        shown.lines().any(|l| l
            == "terms   each term counted alone over all live pc items in all leagues, never over the matches"),
        "{shown}"
    );
}

/// A row sorted by a sum said `sorts by 78` beside the term's explicit
/// sum of 70, which read as the order of the filter's sum. The row names
/// the sort's own value before its number, so the sum over every source
/// and the term's over the explicit stand apart.
#[test]
fn a_row_sorted_by_a_value_no_field_names_says_which_value() {
    // the help says what a sum spans (without it, a sort by `sum("T")` was
    // taken for the filter's explicit figure)
    let help = stdout(&acq(
        &harness::scratch("seat-sort-help").0,
        &["search", "--help"],
    ));
    assert!(
        help.contains("A sum spans every source the line has"),
        "{help}"
    );
    assert!(help.contains("source=explicit).arg1)'"), "{help}");
    let scratch = harness::scratch("seat-sort");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "ring", "name": "Doom Loop", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring",
                  "rarity": "Rare", "frameTypeId": 2, "identified": true, "ilvl": 84, "x": 0, "y": 0,
                  "implicitMods": ["+8 to maximum Life"], "explicitMods": ["+70 to maximum Life"] } ] } }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let shown = stdout(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            r##"sum(line("# to maximum Life" source=explicit).arg1)>=30"##,
            "--sort",
            r##"sum("# to maximum Life")"##,
            "--desc",
        ],
    ));
    assert!(
        shown.contains(r##"sorts by sum(line("# to maximum Life").arg1) 78"##),
        "{shown}"
    );
    assert!(
        shown.contains(r##"sum(line("# to maximum Life" source=explicit).arg1) 70"##),
        "{shown}"
    );
}

/// A term's path as long as its column ran into the term:
/// `0.3.0pseudo.total_dex>=20`. The column is as wide as the longest path
/// and a space.
#[test]
fn a_long_term_path_never_runs_into_its_term() {
    let scratch = harness::scratch("seat-path");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let shown = stdout(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            "--",
            "(league=Standard -(stack>=1 ilvl>=1)) -has:tab",
        ],
    ));
    let paths: Vec<&str> = shown
        .lines()
        .skip_while(|l| !l.starts_with("terms   "))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .collect();
    assert!(
        paths.iter().any(|l| l.starts_with("  0.1.0.0 stack>=1")),
        "{shown}"
    );
    for l in &paths {
        let path = l.trim_start().split(' ').next().unwrap();
        assert!(path.chars().all(|c| c.is_ascii_digit() || c == '.'), "{l}");
    }
}

/// A row and `show` said where an item sits and never how old that is,
/// while `tabs` printed every tab's age, so "where do I pick it up" had
/// no age. C118: the place ends with its location's fetch age, in the
/// words `tabs` prints an age in.
#[test]
fn a_rows_place_says_how_long_ago_its_location_was_fetched() {
    let scratch = harness::scratch("seat-age");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    // a tab fetched three days ago
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let then = harness::now() - 3 * 86_400 - 60;
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "i-std", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            then,
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(
        &["search", "--realm", "pc", "league=Standard"],
        &["Standard / Gear · x 0, y 0 · fetched 3d ago"],
    ));
    // the total line ends after the matches' age, its one location named
    // once as a row's place names it: the row's place says its own age,
    // and the line repeating that read as an instruction; the scope line
    // carries its counts alone, the scope's newest fetch, Allflame's, kept
    // in its JSON
    let line = |starts: &str| {
        shown
            .lines()
            .find(|l| l.starts_with(starts))
            .unwrap_or_else(|| panic!("{shown}"))
    };
    assert!(
        line("total ").ends_with(" (fetched 3d ago, pc · Standard / Gear)"),
        "{shown}"
    );
    assert!(line("scope ").ends_with(" locations fetched"), "{shown}");
    let json = sole_json(&acq(
        &base,
        &["search", "--realm", "pc", "league=Standard", "--json"],
    ));
    assert_eq!(json["scope"]["newest_fetch_location"]["league"], "Allflame");
    assert_eq!(json["total"]["newest_fetch_location"]["league"], "Standard");
    t.run(
        &["show", "i-std"],
        &["Standard / Gear · x 0, y 0 · fetched 3d ago"],
    );
    golden(file!(), "place_and_its_age", &t);
}

/// A tab whose name is GGG's remove-only mark alone was named by its id
/// on a row and on the total line, and by the mark on the scope's oldest
/// fetch, the store's one rule then keeping the mark as a name: one tab,
/// two names. C53 (every nothing says which nothing): the four places
/// name it alike, by its id.
#[test]
fn a_tab_named_by_the_remove_only_mark_alone_is_named_by_its_id_everywhere() {
    let scratch = harness::scratch("seat-remove-only");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    // Standard's tab, listed under the mark alone and fetched three days
    // ago. The listing owns the name (C54), so the mark is staged where
    // GGG says it, on the listed tab; the fetch spells it too.
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let then = harness::now() - 3 * 86_400 - 60;
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "a1", "name": " (Remove-only)", "type": "PremiumStash", "index": 0 } ] }),
            harness::now(),
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": " (Remove-only)", "type": "PremiumStash", "items": [
                { "id": "i-std", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            then,
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    t.run(
        &["search", "--realm", "pc", "league=Standard"],
        &[
            "total   1 match (fetched 3d ago, pc · Standard / a1)",
            "rows    Chaos Orb · Standard / a1 · x 0, y 0 · fetched 3d ago",
        ],
    );
    let json = sole_json(&acq(
        &base,
        &["search", "--realm", "pc", "league=Standard", "--json"],
    ));
    let a1 =
        json!({ "kind": "stash", "id": "a1", "name": null, "realm": "pc", "league": "Standard" });
    assert_eq!(
        json["scope"]["oldest_fetch_location"], a1,
        "{}",
        json["scope"]
    );
    assert_eq!(
        json["total"]["oldest_fetch_location"], a1,
        "{}",
        json["total"]
    );
    assert_eq!(
        json["rows"][0]["place"]["name"],
        Value::Null,
        "{}",
        json["rows"][0]
    );
    golden(file!(), "remove_only_tab_by_its_id", &t);
}

/// The span named `Standard / gerwarshot (character)` for a poe2
/// character under `--realm all`, which read as pc's. A location named
/// on a span names its realm as a row's place does, on the scope's line
/// and the total's, and in the JSON beside its league.
#[test]
fn cli4_a_spans_location_names_its_realm() {
    let scratch = harness::scratch("seat-span-realm");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    // a poe2 character fetched a day before pc's two tabs
    let then = harness::now() - 86_400 - 60;
    store
        .record(
            &Endpoint::Characters {
                realm: "poe2".into(),
            },
            &json!({ "realm": "poe2" }),
            200,
            &json!({ "characters": [{ "id": "c1", "name": "Shot", "league": "Standard" }] }),
            then,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Character {
                realm: "poe2".into(),
                name: "Shot".into(),
            },
            &json!({ "realm": "poe2", "name": "Shot" }),
            200,
            &json!({ "character": { "id": "c1", "name": "Shot", "league": "Standard", "equipment": [
                { "id": "i-shot", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            then,
        )
        .unwrap();
    drop(store);
    let shown = text(&acq(
        &base,
        &["search", "--realm", "all", "base=\"Chaos Orb\""],
    ));
    let total = shown
        .lines()
        .find(|l| l.starts_with("total "))
        .unwrap_or_else(|| panic!("no total line:\n{shown}"));
    assert!(
        total.contains(" ago, poe2 · Standard / Shot (character); the newest "),
        "{shown}"
    );
    assert!(total.contains(" ago, pc · Allflame / Gear)"), "{shown}");
    let json = sole_json(&acq(
        &base,
        &["search", "--realm", "all", "base=\"Chaos Orb\"", "--json"],
    ));
    for at in ["scope", "total"] {
        assert_eq!(
            json[at]["oldest_fetch_location"]["realm"], "poe2",
            "{at}: {}",
            json[at]
        );
        assert_eq!(
            json[at]["newest_fetch_location"]["realm"], "pc",
            "{at}: {}",
            json[at]
        );
    }
}

/// `--count league,rarity` headed rarity `4 values` and printed five
/// lines, `(none)` among them. A count's heading counts the lines it
/// prints (C146, a count says what it counts), every special bucket among
/// them: `(none)` and `(undecided)` are lines, so values, in the heading
/// and in a limited view's `shown`. The JSON's `values` keeps its count of
/// the values the items carry. A table or a cross keyed by `league`
/// closes on the scope's leagues no match is in, the search crate's
/// `unmatched_leagues`.
#[test]
fn cli13_a_counts_heading_counts_every_line_it_prints() {
    let scratch = harness::scratch("seat-count-lines");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    // Standard's tab refetched with two rarities beside its orb (none) and
    // an item whose rarity does not read (undecided); the query holds that
    // one tab, so the total's span is one location whatever second the
    // refetch took
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let ring = |id: &str, rarity: Value| {
        json!({ "id": id, "name": "Doom Loop", "typeLine": "Ruby Ring", "baseType": "Ruby Ring",
                "rarity": rarity, "identified": true, "ilvl": 80, "x": 1, "y": 0 })
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "i-std", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 },
                ring("i-rare", json!("Rare")), ring("i-magic", json!("Magic")), ring("i-odd", json!(7)) ] } }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let count = |limit: Option<&'static str>| {
        let mut args = vec!["search", "--realm", "pc", "--count", "rarity"];
        if let Some(n) = limit {
            args.extend(["--limit", n]);
        }
        args.push("league=Standard");
        args
    };
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(&count(None), &["count   rarity · 4 values\n"]));
    let at = shown
        .lines()
        .position(|l| l.starts_with("count   rarity"))
        .unwrap_or_else(|| panic!("no rarity count:\n{shown}"));
    let lines: Vec<&str> = shown
        .lines()
        .skip(at + 1)
        .take_while(|l| {
            l.trim_start()
                .split_once("  ")
                .is_some_and(|(n, _)| n.parse::<u64>().is_ok())
        })
        .collect();
    assert_eq!(lines.len(), 4, "{shown}");
    for special in ["(none)", "(undecided)"] {
        assert!(lines.iter().any(|l| l.contains(special)), "{shown}");
    }
    // limited to one value: the two special lines print past the cut
    t.run(
        &count(Some("1")),
        &["count   rarity · 4 values · 3 shown: a larger --limit returns the rest"],
    );
    let mut json_args = count(None);
    json_args.push("--json");
    let json = sole_json(&acq(&base, &json_args));
    assert_eq!(json["view"]["counts"]["tables"][0]["values"], 2, "{json}");
    // keyed by `league`, a table and a cross name the scope's leagues no
    // match is in, Allflame's orb no rare
    let unmatched = "the scope's leagues no match is in have no bucket: Allflame\n";
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "--count",
            "league",
            "rarity=rare",
        ],
        &[unmatched],
    );
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "--cross",
            "league,rarity",
            "rarity=rare",
        ],
        &[unmatched],
    );
    golden(file!(), "count_heading_counts_every_line", &t);
}

/// `price status` counted three game-side `~skip` statements and its
/// route listed the invalid notes alone, so the skips were found only by
/// a search. A count a frontend prints names what the reader can do next
/// (C146): `price list --game-text skip` lists them, and the status
/// prints that route beside the count, which runs as printed and lists
/// the three.
#[test]
fn cli10_the_skip_count_names_the_list_that_holds_them() {
    let scratch = harness::scratch("seat-skip-route");
    let base = scratch.0.clone();
    // the refetch shares the seed's time, and the search tabs, fetched
    // earlier, are left unfetched: two times would print the facts line's
    // two-time form
    let at = harness::now();
    let mock = crate::price_json::world()
        .unfetched(&["t1", "t2"])
        .write(&base, at);
    // the public tab refetched with three `~skip` notes beside its two
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let orb = |id: &str, note: Option<&str>| {
        let mut v = json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                            "x": 0, "y": 0, "stackSize": 5 });
        if let Some(n) = note {
            v["note"] = json!(n);
        }
        v
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "c1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "items": [
                orb("i-noted", Some("~price 5 chaos")), orb("i-plain", None),
                orb("k1", Some("~skip")), orb("k2", Some("~skip")), orb("k3", Some("~skip")) ] } }),
            at,
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::offline(&base);
    let said = stdout(&t.run(
        &["price", "status", "--league", "Standard"],
        &[
            "3 items with a game-side ~skip statement in a public tab (a hand row nearer the item still applies; `acq price list --account 'Alice#1234' --realm pc --league Standard --game-text skip` lists them)",
        ],
    ));
    let route = said
        .split('`')
        .find(|c| c.ends_with("--game-text skip"))
        .unwrap_or_else(|| panic!("no skip route:\n{said}"));
    let out = harness::offline_printed(&base, &format!("{route} --json"))
        .output()
        .unwrap();
    assert!(out.status.success(), "`{route}`: {}", text(&out));
    let listed = sole_json(&out);
    assert_eq!(listed["total"], 3, "{listed}");
    let mut ids: Vec<&str> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["subject"]["target"]["id"].as_str())
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["k1", "k2", "k3"], "{listed}");
    t.run(
        &[
            "price",
            "list",
            "--league",
            "Standard",
            "--game-text",
            "skip",
        ],
        &[
            "3 items",
            "with a game-side ~skip statement in a public tab",
        ],
    );
    golden(file!(), "skip_count_names_its_list", &t);
}

/// C117: price text in a tab no listing was received for is neither the
/// statement nor residue: residue says the site does not see the text,
/// and whether that tab is public is not known. A tab known not public
/// beside it holds the residue `price list --game-text residue` lists.
/// The ring's note would decide were its tab public, so `price show`
/// says its price is unresolved by that, and the relation says whether
/// the game states its text is not known, where it said the game states
/// nothing; neither says the site cannot see it.
#[test]
fn price_text_in_a_tab_no_listing_was_received_for_is_no_residue() {
    let scratch = harness::scratch("seat-unlisted-residue");
    let base = scratch.0.clone();
    let at = harness::now();
    seed_two_leagues_at(&base, at);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let ring = |id: &str| {
        json!({ "id": id, "name": "", "typeLine": "Gold Ring", "baseType": "Gold Ring",
                                  "x": 0, "y": 0, "note": "~price 5 chaos" })
    };
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "n1", "name": "~price 4 chaos", "type": "PremiumStash", "index": 0, "metadata": { "public": false } } ] }),
            at,
        )
        .unwrap();
    for (id, item) in [("n1", "hidden"), ("x1", "unlisted")] {
        store
            .record(
                &Endpoint::Stash {
                    realm: "pc".into(),
                    league: "Standard".into(),
                    id: id.into(),
                    sub: None,
                },
                &json!({}),
                200,
                &json!({ "stash": { "id": id, "name": "~price 4 chaos", "type": "PremiumStash",
                                    "items": [ ring(item) ] } }),
                at,
            )
            .unwrap();
    }
    drop(store);
    let status = sole_json(&acq(
        &base,
        &["price", "status", "--league", "Standard", "--json"],
    ));
    assert_eq!(status["counts"]["residue"], 1, "{status}");
    let out = acq(
        &base,
        &[
            "price",
            "list",
            "--game-text",
            "residue",
            "--league",
            "Standard",
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    let listed = sole_json(&out);
    let ids: Vec<&str> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["subject"]["target"]["id"].as_str())
        .collect();
    assert_eq!(ids, ["hidden"], "{listed}");
    // the words are the golden's; the facts are what tells the state on
    // each line that speaks of the game's side
    let mut t = Transcript::new(&base);
    let shown = t.run(
        &["price", "show", "item/unlisted"],
        &[
            "relation none: ",
            "effective: unresolved",
            "in game: unresolved",
            "is not known",
        ],
    );
    t.run(
        &["price", "status", "--league", "Standard"],
        &["for 1 item whether the game states"],
    );
    let said = stdout(&shown);
    assert!(
        said.contains("\"~price 4 chaos\" reads 4 chaos, not known whether public"),
        "{said}"
    );
    golden(file!(), "price_show_in_a_tab_never_listed", &t);
    let grouped = stdout(&acq(
        &base,
        &["price", "list", "--in", "tab/pc/x1", "--relation", "none"],
    ));
    assert!(
        grouped.contains("(not known whether public: no listing of the tab was received)"),
        "{grouped}"
    );
    // nothing said of the ring claims the index does not see its text,
    // in either of the two ways a residue is said, nor that the game
    // states nothing
    for out in [&said, &grouped] {
        for claim in [
            "cannot see",
            "not where the index can see",
            "states nothing",
        ] {
            assert!(!out.contains(claim), "{claim}: {out}");
        }
    }
}

/// A public tab named `~b/o 5000/2 chaos` reads invalid, a ratio in a tab
/// name listing nothing, and `price status` counted it nowhere. A tab
/// name that starts like a price and does not read as one is counted as
/// an invalid note is, the tabs and the items in them, its route on the
/// same line; run as printed, the route lists the tab's items under their
/// tab.
#[test]
fn an_invalid_tab_name_is_counted_with_the_list_that_holds_its_items() {
    let scratch = harness::scratch("seat-invalid-tab-name");
    let base = scratch.0.clone();
    let at = harness::now();
    seed_two_leagues_at(&base, at);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let orb = |id: &str| json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 });
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                { "id": "r1", "name": "~b/o 5000/2 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "r1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "r1", "name": "~b/o 5000/2 chaos", "type": "PremiumStash",
                                "items": [ orb("v1"), orb("v2") ] } }),
            at,
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    let said = stdout(&t.run(
        &["price", "status", "--league", "Standard"],
        &[
            "1 tab name starts like a price and does not read as one, over 2 items (no price comes of such a name: a note or a hand row applies, where either does; `acq price list --account 'Alice#1234' --realm pc --league Standard --game-text invalid_tab_name` lists them)",
        ],
    ));
    let status = sole_json(&acq(
        &base,
        &["price", "status", "--league", "Standard", "--json"],
    ));
    assert_eq!(status["counts"]["invalid_tab_names"], 1, "{status}");
    assert_eq!(status["counts"]["invalid_tab_name_items"], 2, "{status}");
    assert_eq!(status["counts"]["invalid_notes"], 0, "{status}");
    let route = said
        .split('`')
        .find(|c| c.ends_with("--game-text invalid_tab_name"))
        .unwrap_or_else(|| panic!("no route:\n{said}"));
    let out = run_as_printed(&base, &format!("{route} --json"));
    assert!(out.status.success(), "`{route}`: {}", text(&out));
    let listed = sole_json(&out);
    assert_eq!(listed["total"], 2, "{listed}");
    let mut ids: Vec<&str> = listed["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["subject"]["target"]["id"].as_str())
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["v1", "v2"], "{listed}");
    t.run(
        &[
            "price",
            "list",
            "--game-text",
            "invalid_tab_name",
            "--league",
            "Standard",
        ],
        &[
            "with a tab name that starts like a price and does not read as one",
            "~b/o 5000/2 chaos (public)",
        ],
    );
    golden(file!(), "invalid_tab_name_counted", &t);
}

/// The scope's oldest fetch, quoted for 187 matches, is the age a person
/// would quote wrong: the total line says the matches' own oldest and
/// newest fetch, each with its location, and the scope line its counts
/// alone, though the scope holds a location older than every match's.
#[test]
fn the_total_says_how_old_the_matches_are_and_the_scope_its_counts() {
    const USER: &str = "Alice#1234";
    let scratch = harness::scratch("seat-matches-age");
    let base = scratch.0.clone();
    let mock = base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let now = harness::now();
    Index::load(&mock)
        .unwrap()
        .record_login(USER, "u-seat", false, now)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let mut record = |ep: Endpoint, body: Value, at: i64| {
        store.record(&ep, &json!({}), 200, &body, at).unwrap();
    };
    record(
        Endpoint::Profile,
        json!({ "uuid": "u-seat", "name": USER }),
        now,
    );
    // two matched tabs, three days and two old, and an unmatched one in
    // another league nine days old: the scope's oldest
    for (league, tabs) in [
        ("Standard", &[("a1", "Gear"), ("a2", "Dump")][..]),
        ("Allflame", &[("b1", "Old")][..]),
    ] {
        let listed: Vec<Value> = tabs
            .iter()
            .enumerate()
            .map(|(i, (id, name))| json!({ "id": id, "name": name, "type": "PremiumStash", "index": i }))
            .collect();
        record(
            Endpoint::Stashes {
                realm: "pc".into(),
                league: league.into(),
            },
            json!({ "stashes": listed }),
            now,
        );
    }
    for (league, tab, name, item, days) in [
        ("Standard", "a1", "Gear", "i-gear", 3),
        ("Standard", "a2", "Dump", "i-dump", 2),
        ("Allflame", "b1", "Old", "i-old", 9),
    ] {
        record(
            Endpoint::Stash {
                realm: "pc".into(),
                league: league.into(),
                id: tab.into(),
                sub: None,
            },
            json!({ "stash": { "id": tab, "name": name, "type": "PremiumStash", "items": [
                { "id": item, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            now - days * 86_400 - 60,
        );
    }
    drop(store);
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(
        &["search", "--realm", "pc", "league=Standard"],
        &[
            "total   2 matches (the oldest fetch 3d ago, pc · Standard / Gear; the newest 2d ago, pc · Standard / Dump)\n",
            "· 3 locations fetched\n        0 locations never fetched",
        ],
    ));
    assert!(!shown.contains("9d ago"), "{shown}");
    golden(file!(), "the_matches_age_on_the_total", &t);
}

/// `price show` refused the bare id every other verb prints, and the
/// refusal named the grammar alone. An item's id and a character's are
/// alike, so neither is guessed: the refusal offers both, the id filled
/// in.
#[test]
fn a_bare_id_as_a_price_target_is_offered_as_an_item_and_as_a_character() {
    let scratch = harness::scratch("seat-price-id");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let out = acq(&base, &["price", "show", "i-std"]);
    assert!(!out.status.success());
    let said = stderr(&out);
    assert!(
        said.contains("; as an item, item/i-std; as a character, character/i-std"),
        "{said}"
    );
}

/// `store status` printed `leagues 0` beside tabs in seven leagues, and
/// its tabs across every realm and league beside `tabs`'s count of one.
/// The line says what each counts: the account's league list, which this
/// store never fetched, and the tabs of every realm and league.
/// A count of none says which none and what to do (C146): `tabs --limit
/// 0` printed `the 0 with the most items:` over an empty table, and
/// `store events --summary` said `0 events in the last 24 h` on a store
/// whose newest event was 53 days old.
#[test]
fn a_count_of_none_says_which_none_and_what_to_do() {
    let scratch = harness::scratch("seat-none");
    let base = scratch.0.clone();
    seed_two_leagues_at(&base, harness::now() - 53 * 86_400);
    // a newer event outside the window, 40 days ago, so the line is the
    // newest's and never the oldest's
    let newer = harness::now() - 40 * 86_400;
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "i-std", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 },
                { "id": "i-new", "name": "", "typeLine": "Exalted Orb", "baseType": "Exalted Orb", "x": 1, "y": 0 } ] } }),
            newer,
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    let said = stdout(&t.run(
        &["tabs", "--league", "Standard", "--limit", "0"],
        &[
            "1 tabs in Standard: 1 fetched; 2 items in tabs",
            "lists all 1",
        ],
    ));
    let selected = stdout(&t.run(
        &[
            "tabs",
            "--league",
            "Standard",
            "--type",
            "PremiumStash",
            "--limit",
            "0",
        ],
        &["0 of 1 shown: "],
    ));
    for said in [said, selected] {
        assert!(
            !said.contains("with the most items") && !said.lines().any(|l| l.starts_with("name ")),
            "a header over no rows:\n{said}"
        );
    }
    t.run(
        &["store", "events", "--summary"],
        &["0 events in the last 24 h; the newest on record 40d ago (`--hours N` widens the window)"],
    );
    let doc = sole_json(&acq(&base, &["store", "events", "--summary", "--json"]));
    assert_eq!(
        doc["newest_on_record"],
        json!({ "at": newer, "at_age": "40d ago" }),
        "{doc}"
    );
    // a `limit` of 0 reads none over a window that holds some, and says
    // nothing of an empty window
    let cut = sole_json(&acq(
        &base,
        &[
            "store",
            "events",
            "--summary",
            "--hours",
            "100000",
            "--limit",
            "0",
            "--json",
        ],
    ));
    assert_eq!(
        (cut["events"].as_u64(), cut["limit_reached"].as_bool()),
        (Some(0), Some(true)),
        "{cut}"
    );
    assert!(cut.get("newest_on_record").is_none(), "{cut}");

    // a second account, its store holding no event at all
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-empty", false, harness::now())
        .unwrap();
    drop(FactsWriter::open(&account_path(&mock, "Bob#5678")).unwrap());
    t.run(
        &["store", "events", "--summary", "--account", "Bob#5678"],
        &["0 events in the last 24 h; none on record"],
    );
    golden(file!(), "counts_of_none", &t);
}

/// `store status` printed counts and no time, and `tabs` a row's age and
/// no league-wide oldest or newest. Each carries the facts block the
/// other answers carry, from the store's one derivation (C162): `store
/// status` over every realm and league, with the newest refused body's
/// age beside their count; `tabs` over the league's tabs. Fixed times,
/// two fetches an hour apart, so the oldest and the newest are told apart
/// (never `now()` twice).
/// Pc Maps listed with map tab m1 and tab k1, m1 fetched with its
/// substash s1, then listed again without m1: s1's row stays, its parent
/// retired (C54).
fn retired_parent(mock: &Path, at: i64) {
    let mut store = FactsWriter::open(&account_path(mock, "Alice#1234")).unwrap();
    let maps = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Maps".into(),
    };
    let mut record = |ep: &Endpoint, body: Value, at: i64| {
        store
            .record(ep, &json!({ "league": "Maps" }), 200, &body, at)
            .unwrap();
    };
    record(
        &maps,
        json!({ "stashes": [ { "id": "m1", "name": "Atlas", "type": "MapStash", "index": 0 },
                             { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 1 } ] }),
        at,
    );
    record(
        &Endpoint::Stash {
            realm: "pc".into(),
            league: "Maps".into(),
            id: "m1".into(),
            sub: None,
        },
        json!({ "stash": { "id": "m1", "name": "Atlas", "type": "MapStash", "items": [],
                 "children": [ { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                                 "metadata": { "items": 1 } } ] } }),
        at,
    );
    record(
        &maps,
        json!({ "stashes": [ { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 0 } ] }),
        at + 60,
    );
}

#[test]
fn cli172_store_status_and_tabs_say_how_old_their_facts_are() {
    let scratch = harness::scratch("seat-facts-block");
    let base = scratch.0.clone();
    let at = harness::now() - 7200;
    seed_two_leagues_at(&base, at);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                { "id": "a2", "name": "Spare", "type": "PremiumStash", "index": 1 } ] }),
            at,
        )
        .unwrap();
    let stash = |id: &str| Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.into(),
        sub: None,
    };
    store
        .record(
            &stash("a2"),
            &json!({}),
            200,
            &json!({ "stash": { "id": "a2", "name": "Spare", "type": "PremiumStash", "items": [
                { "id": "i-spare", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            at + 3600,
        )
        .unwrap();
    // an item with no id: a body refused, kept as evidence
    assert!(
        store
            .record(
                &stash("a1"),
                &json!({}),
                200,
                &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash",
                                    "items": [ { "typeLine": "Nameless" } ] } }),
                at + 1800,
            )
            .is_err()
    );
    drop(store);
    let mut t = Transcript::new(&base);
    t.run(
        &["store", "status"],
        &[
            "facts: 3 locations, 3 fetched (the oldest fetch ",
            ", pc · Allflame / Gear; the newest ",
            ", pc · Standard / Spare); location lists seen, the oldest ",
            "refused: 1 body the store would not ingest, kept verbatim as evidence, the newest ",
        ],
    );
    let status = sole_json(&acq(&base, &["store", "status", "--json"]));
    let facts = &status["facts"];
    assert_eq!(
        (
            &facts["oldest_fetch"],
            &facts["newest_fetch"],
            &facts["list_seen"]
        ),
        (&json!(at), &json!(at + 3600), &json!(at)),
        "{status}"
    );
    assert_eq!(
        facts["newest_fetch_location"]["name"],
        json!("Spare"),
        "{status}"
    );
    assert!(facts["oldest_fetch_age"].is_string(), "{status}");
    assert_eq!(status["refused_latest_at"], json!(at + 1800), "{status}");
    assert!(status["refused_latest_at_age"].is_string(), "{status}");
    t.run(
        &["tabs", "--league", "Standard"],
        &[
            "facts: 2 tabs, 2 fetched (the oldest fetch ",
            ", pc · Standard / Gear; the newest ",
            ", pc · Standard / Spare); stash listing ",
        ],
    );
    let tabs = sole_json(&acq(&base, &["tabs", "--league", "Standard", "--json"]));
    assert_eq!(
        (
            &tabs["oldest_fetch"],
            &tabs["newest_fetch"],
            &tabs["list_seen"]
        ),
        (&json!(at), &json!(at + 3600), &json!(at)),
        "{tabs}"
    );
    // a league with no tabs prints its facts line too, an empty listing
    // apart from one never seen
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Empty".into(),
            },
            &json!({ "league": "Empty" }),
            200,
            &json!({ "stashes": [] }),
            at,
        )
        .unwrap();
    drop(store);
    t.run(
        &["tabs", "--league", "Empty"],
        &["no tabs known for Empty", "facts: no tabs; stash listing "],
    );
    t.run(
        &["tabs", "--league", "Nowhere"],
        &[
            "no tabs known for Nowhere",
            "facts: no tabs; stash never listed",
        ],
    );
    // a map tab the listing retired leaves its substash's row, and no
    // count of the document holds it: not the rows, not the facts, not
    // the leagues held beside them
    retired_parent(&mock, at);
    t.run(
        &["tabs", "--league", "Maps"],
        &["facts: 1 tab, none fetched"],
    );
    t.run(&["tabs", "--league", "Standard"], &["Maps (1 tab, "]);
    let maps = sole_json(&acq(&base, &["tabs", "--league", "Maps", "--json"]));
    assert_eq!(
        (&maps["tabs"], &maps["leagues_held"]["leagues"][0]),
        (
            &json!(1),
            &json!({ "league": "Maps", "tabs": 1, "characters": 0, "named": false })
        ),
        "{maps}"
    );
    golden(file!(), "facts_block", &t);
}

#[test]
fn store_status_says_what_its_league_and_tab_counts_count() {
    let scratch = harness::scratch("seat-status");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mut t = Transcript::new(&base);
    t.run(
        &["store", "status"],
        &[
            "league ids seen across every league fetch: 0 (never fetched: `acq leagues --account 'Alice#1234'`)",
            "tabs 2 (every realm and league)",
        ],
    );
    // the kept count names its set beside the latest list: a union of two
    // fetches, the latest of one
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    for ids in [&["Standard", "Allflame"][..], &["Standard"]] {
        store
            .record(
                &Endpoint::Leagues,
                &json!({}),
                200,
                &json!({ "leagues": ids.iter().map(|id| json!({ "id": id, "realm": "pc" })).collect::<Vec<_>>() }),
                harness::now(),
            )
            .unwrap();
    }
    t.run(
        &["store", "status"],
        &["league ids seen across every league fetch: 2 (the latest fetch: 1 league, "],
    );
    let status = sole_json(&acq(&base, &["store", "status", "--json"]));
    assert_eq!(
        (
            &status["leagues"],
            &status["league_list"],
            &status["league_list_latest"]["count"]
        ),
        (&json!(2), &json!("fetched"), &json!(1)),
        "{status}"
    );
    golden(file!(), "store_status_counts", &t);
}

/// A sync policy as a newer build would write it: this build's parse
/// refuses the stamp.
#[derive(serde::Serialize)]
#[serde(transparent)]
struct NewerPolicy(Value);

impl IntentValue for NewerPolicy {
    const KIND: &'static str = acquisition_store::SYNC_POLICY_KIND;
    const VERSION: i64 = 99;
    fn parse(value: &Value) -> Result<Self, String> {
        Ok(NewerPolicy(value.clone()))
    }
}

/// [`seed_two_leagues`] and beside it, in pc, Rehearsal with tabs `r1`
/// to `r3` and two characters, and one character with no league; in
/// xbox, Standard with tab `x1`.
fn seed_held(base: &Path) {
    seed_two_leagues(base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let at = harness::now();
    let tab = |id: &str| json!({ "id": id, "name": id, "type": "PremiumStash", "index": 0 });
    for (realm, league, tabs) in [
        ("pc", "Rehearsal", json!([tab("r1"), tab("r2"), tab("r3")])),
        ("xbox", "Standard", json!([tab("x1")])),
    ] {
        store
            .record(
                &Endpoint::Stashes {
                    realm: realm.into(),
                    league: league.into(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": tabs }),
                at,
            )
            .unwrap();
    }
    store
        .record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({}),
            200,
            &json!({ "characters": [
                { "id": "c-r1", "name": "Rone", "class": "Witch", "level": 2, "league": "Rehearsal" },
                { "id": "c-r2", "name": "Rtwo", "class": "Witch", "level": 2, "league": "Rehearsal" },
                { "id": "c-none", "name": "Nobody", "class": "Witch", "level": 2 },
            ] }),
            at,
        )
        .unwrap();
}

/// An answer that takes one league says what else its realm holds
/// (#19). `price
/// status`, `shop render` and `tabs` print a `leagues:` line after their
/// facts line or their head, the policy's word on each league (no
/// policy, named, not named, unreadable), `none other` where the realm
/// holds one; `policy show` says every realm the store holds, a realm the
/// policy does not name among them; `leagues --stored` reads the stored
/// list with no daemon; a plan counts the league's tabs outside the
/// policy, in its document under `--json`; twelve leagues are ten and the rest
/// counted on every surface, `--expand` listing all.
#[test]
fn an_answer_about_one_league_says_what_else_the_store_holds() {
    let scratch = harness::scratch("seat-held");
    let base = scratch.0.clone();
    seed_held(&base);
    let mut t = Transcript::new(&base);
    t.run(
        &["price", "status", "--realm", "pc", "--league", "Standard"],
        &["leagues: Standard (this); also held: Allflame (1 tab, no policy), Rehearsal (3 tabs, 2 characters, no policy), no league (1 character)"],
    );
    t.run(
        &["leagues", "--stored"],
        &["no league list on record; `acq leagues --account 'Alice#1234'` fetches it"],
    );
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600},"Rehearsal":{"tabs":["r1"],"max_age_seconds":3600}}}}}"#,
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    t.run(
        &["price", "status", "--league", "Allflame"],
        &["leagues: Allflame (this); also held: Rehearsal (3 tabs, 2 characters, named), Standard (1 tab, named), no league (1 character)"],
    );
    t.run(
        &["shop", "render", "--realm", "pc", "--league", "Standard"],
        &[
            "nothing to paste for Standard",
            "leagues: Standard (this); also held: Allflame (1 tab, not named)",
        ],
    );
    t.run(
        &["tabs", "--realm", "pc", "--league", "Standard"],
        &[
            "1 tabs in Standard",
            "leagues: Standard (this); also held: Allflame (1 tab, not named)",
        ],
    );
    t.run(
        &["tabs", "--realm", "xbox", "--league", "Standard"],
        &["leagues: Standard (this); none other"],
    );
    t.run(
        &["policy", "show"],
        &["held: pc Allflame (not named), Rehearsal (named), Standard (named), characters with no league; xbox Standard (no policy for xbox)"],
    );
    t.run(
        &["refresh", "--plan", "--league", "Rehearsal"],
        &["outside the policy: 2 of 3 tabs (`acq policy set --account 'Alice#1234'` names them)"],
    );
    let out = acq(
        &base,
        &["refresh", "--plan", "--league", "Rehearsal", "--json"],
    );
    assert_eq!(
        sole_json(&out)["uncovered_tabs"],
        json!({ "count": 2, "of": 3 }),
        "{}",
        text(&out)
    );
    assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{}", text(&out));
    for args in [
        &[
            "price", "status", "--realm", "pc", "--league", "Standard", "--json",
        ][..],
        &[
            "shop", "render", "--realm", "pc", "--league", "Standard", "--json",
        ],
        &["tabs", "--realm", "pc", "--league", "Standard", "--json"],
    ] {
        let held = &sole_json(&acq(&base, args))["leagues_held"];
        assert_eq!(
            (&held["league"], &held["policy"], &held["leagues_total"]),
            (&json!("Standard"), &json!("set"), &json!(4)),
            "{args:?}: {held}"
        );
    }

    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": [
                { "id": "Standard", "realm": "pc" },
                { "id": "Rehearsal", "realm": "pc" },
                { "id": "Mirage", "realm": "pc" },
            ] }),
            harness::now(),
        )
        .unwrap();
    t.run(
        &["leagues", "--stored"],
        &["Standard (pc, no start given, named, 1 tab on disk), Rehearsal (pc, no start given, named, 3 tabs, 2 characters), Mirage (pc, no start given, not named, nothing on disk)"],
    );
    let listed = sole_json(&acq(&base, &["leagues", "--stored", "--json"]));
    // xbox's Standard, known from its tab alone, is the fourth
    assert_eq!(listed["leagues_total"], 4, "{listed}");

    // the newer build's policy, written as that build would
    Annotations::open_for(&mock, "u-seat")
        .unwrap()
        .put::<NewerPolicy>(
            acquisition_store::SYNC_POLICY_SCOPE,
            acquisition_store::SYNC_POLICY_KEY,
            &json!({ "version": 99, "realms": {} }),
            Some(1),
            &Provenance::via("future"),
        )
        .unwrap();
    t.run(
        &["tabs", "--realm", "pc", "--league", "Standard"],
        &["leagues: Standard (this); also held: Allflame (1 tab, policy unreadable)"],
    );

    // twelve leagues on disk (the no-league characters one of them): ten
    // named, the rest counted, `--expand` all
    for n in 1..=8 {
        let league = format!("Extra{n}");
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: league.clone(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": [ { "id": format!("e{n}"), "name": "Gear", "type": "PremiumStash", "index": 0 } ] }),
                harness::now(),
            )
            .unwrap();
    }
    t.run(
        &["tabs", "--realm", "pc", "--league", "Standard"],
        &["Extra8 (1 tab, policy unreadable) … and 2 more: `acq --account 'Alice#1234' tabs --league=Standard --realm=pc --expand` lists them"],
    );
    for (args, at) in [
        (
            &[
                "price", "status", "--realm", "pc", "--league", "Standard", "--json",
            ][..],
            "/leagues_held",
        ),
        (
            &[
                "shop", "render", "--realm", "pc", "--league", "Standard", "--json",
            ],
            "/leagues_held",
        ),
        (
            &["tabs", "--realm", "pc", "--league", "Standard", "--json"],
            "/leagues_held",
        ),
        (&["policy", "show", "--json"], "/leagues_held/0"),
    ] {
        let held = sole_json(&acq(&base, args));
        let held = held.pointer(at).unwrap();
        assert_eq!(
            (
                held["leagues"].as_array().unwrap().len(),
                &held["leagues_total"],
                &held["left_out"]
            ),
            (10, &json!(12), &json!(2)),
            "{args:?}: {held}"
        );
        let expanded = sole_json(&acq(&base, &[args, &["--expand"]].concat()));
        let expanded = expanded.pointer(at).unwrap();
        assert_eq!(
            expanded["leagues"].as_array().unwrap().len(),
            12,
            "{args:?}"
        );
    }
    golden(file!(), "leagues_held", &t);

    // a facts file a newer build stamped (SQLite's header keeps the
    // stamp at byte 60): the policy shown, its leagues held unknown and
    // why, never "none on disk"
    let facts = account_path(&mock, "Alice#1234");
    let mut bytes = std::fs::read(&facts).unwrap();
    bytes[60..64].copy_from_slice(&99u32.to_be_bytes());
    std::fs::write(&facts, bytes).unwrap();
    let out = acq(&base, &["policy", "show"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("held: unknown, the facts file could not be read: ") && said.contains("99"),
        "{said}"
    );
}

/// A unique tab's page with no name printed as its bare id after its tab,
/// which did not say the id was the tab's page. The text says `page`.
#[test]
fn a_tabs_page_with_no_name_is_said_to_be_its_page() {
    let scratch = harness::scratch("seat-page");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let at = harness::now();
    let sub = |sub: Option<&str>| Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: "a1".into(),
        sub: sub.map(str::to_string),
    };
    store
        .record(
            &sub(None),
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "UniqueStash", "items": [],
                                "children": [{ "id": "p1", "name": "", "type": "UniqueStash" }] } }),
            at,
        )
        .unwrap();
    store
        .record(
            &sub(Some("p1")),
            &json!({}),
            200,
            &json!({ "stash": { "id": "p1", "name": "", "type": "UniqueStash", "items": [
                { "id": "kaom", "name": "Kaom's Heart", "typeLine": "Glorious Plate", "baseType": "Glorious Plate",
                  "rarity": "Unique", "frameTypeId": 3, "identified": true, "x": 1, "y": 2 } ] } }),
            at,
        )
        .unwrap();
    drop(store);
    let shown = stdout(&acq(&base, &["search", "--realm", "pc", "rarity=unique"]));
    assert!(
        shown.contains("Standard / Gear / page p1 · x 1, y 2"),
        "{shown}"
    );
}

/// C115: the answer led with its basis and its terms block, and the
/// total stood below every term, so a reader scrolled for `total` and
/// re-read the terms block. The text says the query, the scope and the
/// total first, then the rows and how to go on, and only then the terms,
/// the routes and the basis; the JSON's keys come in the same order.
#[test]
fn the_answer_leads_with_its_total_and_ends_with_its_basis() {
    let scratch = harness::scratch("seat-order");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let shown = stdout(&acq(
        &base,
        &["search", "--realm", "pc", "league=Standard", "--limit", "0"],
    ));
    let at = |head: &str| {
        shown
            .lines()
            .position(|l| l.starts_with(head))
            .unwrap_or_else(|| panic!("no `{head}` line:\n{shown}"))
    };
    let order = [
        at("query "),
        at("scope "),
        at("total "),
        at("more "),
        at("terms "),
        at("basis "),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}\n{shown}");
    assert_eq!(at("basis "), shown.lines().count() - 1, "{shown}");

    let printed = stdout(&acq(
        &base,
        &["search", "--realm", "pc", "league=Standard", "--json"],
    ));
    let key = |k: &str| {
        printed
            .find(&format!("\n  \"{k}\":"))
            .unwrap_or_else(|| panic!("no top-level `{k}`:\n{printed}"))
    };
    let keys = [
        key("query"),
        key("scope"),
        key("total"),
        key("rows"),
        key("view"),
        key("terms"),
        key("basis"),
    ];
    assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}\n{printed}");
}

/// C115: `--routes` was the text's alone — the JSON held every count's
/// request whatever was asked, a third of an answer's bytes (13,693 bytes
/// for 17 numbers). The JSON now carries what the text prints: the routes
/// a next step hangs on, unasked; every count's under `--routes`, which a
/// continuation keeps and which asks the same beside `--next`.
#[test]
fn a_count_holds_its_request_only_where_the_routes_are_asked() {
    let scratch = harness::scratch("seat-routes");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let query = "league=Standard or league=Allflame";
    let shown = stdout(&acq(&base, &["search", "--realm", "pc", query]));
    assert!(
        shown
            .lines()
            .any(|l| l == "routes  each returns exactly the members counted (4 more: --routes)"),
        "{shown}"
    );
    // Which counts carry their route is the search crate's (C115,
    // `answer.rs`); here, the text lines and `--routes` read beside
    // `--next`.
    let plain = sole_json(&acq(
        &base,
        &["--json", "search", "--realm", "pc", query, "--limit", "1"],
    ));
    let shown = stdout(&acq(&base, &["search", "--realm", "pc", query, "--routes"]));
    assert!(
        shown
            .lines()
            .any(|l| l == "routes  each returns exactly the members counted"),
        "{shown}"
    );

    // beside a continuation, `--routes` asks them of the answer it runs
    let next: acquisition_search::answer::Request =
        serde_json::from_value(plain["view"]["rows"]["next"]["request"].clone()).unwrap();
    let token = &next.token();
    let next = sole_json(&acq(&base, &["--json", "search", "--next", token]));
    assert!(
        next["terms"][0]["failed"].get("request").is_none(),
        "{next}"
    );
    let next = sole_json(&acq(
        &base,
        &["--json", "search", "--next", token, "--routes"],
    ));
    assert!(next["terms"][0]["failed"]["request"].is_object(), "{next}");
}

/// C119: an ambiguous clause took three or four calls to measure by hand.
/// The clause's line says what its other reading adds and drops, and the
/// routes block carries the request for each it changes, unasked: here
/// Link Groups at a maximum of 0, read the other way with an item that
/// has no socket, beside a text two stats share, which has no other
/// reading. (A Blight-ravaged maps clause carries none: a Blight-ravaged
/// map reads as no blighted one.)
#[test]
fn an_ambiguous_clauses_line_says_what_its_other_reading_adds_and_drops() {
    let scratch = harness::scratch("seat-trade-stake");
    let base = scratch.0.clone();
    let mock = base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let at = harness::now();
    Index::load(&mock)
        .unwrap()
        .record_login("Alice#1234", "u-seat", false, at)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let mut record = |ep: Endpoint, params: Value, body: Value| {
        store.record(&ep, &params, 200, &body, at).unwrap();
    };
    record(
        Endpoint::Profile,
        json!({}),
        json!({ "uuid": "u-seat", "name": "Alice#1234" }),
    );
    let pc = || ("pc".to_string(), "Standard".to_string());
    record(
        Endpoint::Stashes {
            realm: pc().0,
            league: pc().1,
        },
        json!({ "league": "Standard" }),
        json!({ "stashes": [ { "id": "m1", "name": "Rings", "type": "PremiumStash", "index": 0 } ] }),
    );
    let ring = |id: &str, sockets: Value| json!({ "id": id, "name": "", "typeLine": "Iron Ring", "baseType": "Iron Ring", "frameTypeId": 2, "x": 0, "y": 0, "sockets": sockets, "explicitMods": ["Recover 2% of Mana on Kill"] });
    record(
        Endpoint::Stash {
            realm: pc().0,
            league: pc().1,
            id: "m1".into(),
            sub: None,
        },
        json!({}),
        json!({ "stash": { "id": "m1", "name": "Rings", "type": "PremiumStash", "items": [
            ring("one", json!([{ "group": 0, "attr": "S", "sColour": "R" }])),
            ring("none", json!([])) ] } }),
    );
    let mut t = Transcript::new(&base);
    let out = t.run_fed(
        &["search", "--realm", "pc", "--trade-file", "-"],
        Some(
            r#"{"query": {"filters": {"socket_filters": {"filters": {"links": {"max": 0}}}}, "stats": [{"type": "and", "filters": [{"id": "explicit.stat_1030153674"}]}]}}"#,
        ),
        &[
            " · read the other way: adds 1, drops 0",
            "  clause socket_filters.links read the other way, adds (1), over the scope:",
        ],
    );
    let shown = stdout(&out);
    assert!(out.status.success(), "{shown}");
    golden(file!(), "an_ambiguous_clause_adds_and_drops", &t);
    let line = |starts: &str| {
        shown
            .lines()
            .find(|l| l.trim_start().starts_with(starts))
            .unwrap_or_else(|| panic!("no line {starts}: {shown}"))
            .to_string()
    };
    // a clause with no other reading says nothing of one (C93)
    assert!(
        !line("ambiguous stats.0.0").contains("other way"),
        "{shown}"
    );
    // the route under that heading runs as printed, and adds `none`
    let routes: Vec<&str> = shown
        .lines()
        .skip_while(|l| !l.starts_with("routes"))
        .collect();
    let at = routes
        .iter()
        .position(|l| {
            *l == "  clause socket_filters.links read the other way, adds (1), over the scope:"
        })
        .unwrap_or_else(|| panic!("{shown}"));
    let route = run_as_printed(&base, routes[at + 1].trim());
    assert!(route.status.success(), "{}", text(&route));
    // the one item it returns is the socketless ring the reading adds
    let returned = stdout(&route);
    assert!(returned.contains("total   1 match"), "{}", text(&route));
    assert!(
        returned.lines().any(|l| l.trim() == "id none"),
        "{}",
        text(&route)
    );
    assert!(!shown.contains("read the other way, drops"), "{shown}");
}

/// `(Remove-only)` stood on tab names with nothing to say what it is.
/// C117: where tabs are listed, the mark is said once — GGG's, on a tab
/// whose items can only be taken out — and the field a search asks it by
/// is named; a list with no such tab says nothing of it.
#[test]
fn the_tabs_list_says_once_what_the_remove_only_mark_is() {
    let scratch = harness::scratch("seat-remove-only");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let said = "a name ending (Remove-only) is GGG's mark on a tab whose items can only be taken out; a search asks it as tab.remove_only";
    let plain = stdout(&acq(&base, &["tabs", "--league", "Standard"]));
    assert!(!plain.contains("Remove-only"), "{plain}");
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                { "id": "a2", "name": "Dump (Remove-only)", "type": "PremiumStash", "index": 1 },
                { "id": "a3", "name": "Gems (Remove-only)", "type": "GemStash", "index": 2 } ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let listed = stdout(&acq(&base, &["tabs", "--league", "Standard"]));
    assert_eq!(listed.matches(said).count(), 1, "{listed}");
    // and a search asks it by that field: both fetched tabs, `Gear` in
    // each league, carry no mark
    let found = sole_json(&acq(
        &base,
        &["--json", "search", "--realm", "pc", "tab.remove_only=false"],
    ));
    assert_eq!(found["total"]["matched"], 2, "{found}");
}

/// C117: a row's text says what the trade site's search of a seller's
/// items shows of its item once, on its head — `site: search`, or why it
/// is undecided — and nothing where the site does not show it.
#[test]
fn a_rows_text_says_once_what_the_trade_sites_item_search_shows() {
    let scratch = harness::scratch("seat-site");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    // `Gear` in Standard made public, holding a ring with no price and a
    // stack of divination cards; Allflame's tab stays as it was
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let standard = |sub: bool| {
        if sub {
            Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "a1".into(),
                sub: None,
            }
        } else {
            Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            }
        }
    };
    store
        .record(
            &standard(false),
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0,
                                    "metadata": { "public": true } } ] }),
            harness::now(),
        )
        .unwrap();
    store
        .record(
            &standard(true),
            &json!({}),
            200,
            &json!({ "stash": { "id": "a1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "ring", "name": "Loop", "typeLine": "Iron Ring", "baseType": "Iron Ring",
                  "rarity": "Rare", "identified": true, "x": 0, "y": 0 },
                { "id": "pile", "name": "", "typeLine": "A Chilling Wind", "baseType": "A Chilling Wind",
                  "stackSize": 3, "maxStackSize": 6, "x": 1, "y": 0 } ] } }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    let mut t = Transcript::new(&base);
    let out = t.run(
        &["search", "--realm", "pc"],
        &[
            "· site: search",
            "· site undecided: the item is a stack of a kind",
        ],
    );
    let shown = stdout(&out);
    // each once, on its item's head; Allflame's orb, in a tab that is not
    // public, says nothing of it
    let head = |id: &str| -> String {
        let lines: Vec<&str> = shown.lines().collect();
        let at = lines
            .iter()
            .position(|l| l.trim() == format!("id {id}"))
            .unwrap_or_else(|| panic!("no row {id}: {shown}"));
        lines[..at]
            .iter()
            .rev()
            .find(|l| l.starts_with("rows    ") || !l.starts_with("            "))
            .map(|l| l.to_string())
            .unwrap_or_default()
    };
    assert!(head("ring").ends_with(" · site: search"), "{shown}");
    assert!(head("pile").contains(" · site undecided: "), "{shown}");
    assert!(!head("i-all").contains("site"), "{shown}");
    assert_eq!(shown.matches("site").count(), 2, "{shown}");
    // the ring the site shows, unpriced: the price commands say it has no
    // price and leave what the site shows to `site`
    let listed = stdout(&t.run(
        &[
            "price",
            "list",
            "--relation",
            "none",
            "--league",
            "Standard",
        ],
        &["2 items listed in Standard with relation none: 2 unpriced; in 1 container"],
    ));
    let tab = listed
        .lines()
        .find(|l| l.ends_with("tab/pc/a1"))
        .unwrap_or_else(|| panic!("{listed}"));
    assert_eq!(
        tab, "Gear (public)  2 items: 2 unpriced  tab/pc/a1",
        "{listed}"
    );
    t.run(
        &["price", "show", "tab/pc/a1"],
        &["items here: 2 items — 2 unpriced\n"],
    );
    t.run(
        &["price", "show", "item/ring"],
        &["relation none: no row applies and the game states nothing\n"],
    );

    // every sentence the field says, whole: what `describe` says of it,
    // and each hint, beside its reason, on a stack of a base the class
    // table lacks, a note that cannot be read and a tab no listing named
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let a1 = json!([
        { "id": "pile", "typeLine": "A Chilling Wind", "baseType": "A Chilling Wind", "stackSize": 3, "x": 1, "y": 0 },
        { "id": "shard", "typeLine": "Made Up Shard", "baseType": "Made Up Shard", "stackSize": 3, "x": 2, "y": 0 },
        { "id": "noted", "typeLine": "Iron Ring", "baseType": "Iron Ring", "note": 5, "x": 3, "y": 0 } ]);
    let a9 = json!([{ "id": "hoard", "typeLine": "Iron Ring", "baseType": "Iron Ring", "x": 0, "y": 0 }]);
    for (id, name, items) in [("a1", "Gear", a1), ("a9", "Hoard", a9)] {
        let fetched =
            json!({ "stash": { "id": id, "name": name, "type": "PremiumStash", "items": items } });
        let (realm, league, id, sub) = ("pc".into(), "Standard".into(), id.into(), None);
        let at = Endpoint::Stash {
            realm,
            league,
            id,
            sub,
        };
        store
            .record(&at, &json!({}), 200, &fetched, harness::now())
            .unwrap();
    }
    drop(store);
    t.run(
        &["search", "--describe", "site"],
        &[
            "the reasons it can be undecided",
            "the item is a stack whose class is not established, and undecided(class) says why",
            "one such item was seen not listed, which does not establish what the item search shows of this one",
            "such a name was seen only as a bulk price, which lists nothing, so what the item search shows of this tab's items is not established",
            "the item is in Path of Exile 2, and no trade site for it was read",
        ],
    );
    t.run(
        &["search", "--realm", "pc", "undecided(site)"],
        &[
            "the rule reads a stack by its class, so what would establish the class comes first",
            "a refresh will not help: the captured evidence does not establish",
            "whether the item's tab is public, one fact the answer needs",
            "a refresh may help",
        ],
    );
    golden(file!(), "a_rows_text_says_what_the_site_shows", &t);
}

/// `--limit` beside `--count` showed a table and no rows without a word
/// why: the one flag is a table's length there. Where the two meet, the
/// answer says so; a count with no `--limit` typed says nothing of it.
#[test]
fn a_limit_beside_a_count_says_a_count_shows_no_rows() {
    let scratch = harness::scratch("seat-count-limit");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let said = "limit   5, the values a table lists: a count shows no rows";
    let counted = stdout(&acq(
        &base,
        &[
            "search", "--realm", "pc", "--count", "league", "--limit", "5",
        ],
    ));
    assert_eq!(counted.matches(said).count(), 1, "{counted}");
    let crossed = stdout(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            "--cross",
            "league,tab",
            "--limit",
            "5",
        ],
    ));
    assert!(crossed.contains(said), "{crossed}");
    let bare = stdout(&acq(
        &base,
        &["search", "--realm", "pc", "--count", "league"],
    ));
    assert!(!bare.contains("a count shows no rows"), "{bare}");
}

/// `show` printed an item's price, or `price none (none)`, and nothing of
/// the target form `price show` takes: `item/<id>` was learned only from
/// the refusal of a bare id. The price line ends with the command that
/// says why, which runs as printed — opening as every printed command
/// does, with the account the item was shown for and its realm, since a
/// bare `price show` would select another account where two are logged
/// in and read `pc` for an Xbox item.
#[test]
fn show_prints_the_price_show_command_for_its_item() {
    let scratch = harness::scratch("seat-show-target");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    // a second account, so no account is the default
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    // and an Xbox item of Alice's, whose realm is not the default
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    let at = harness::now();
    store
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "x1", "name": "Gear", "type": "PremiumStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "xbox".into(),
                league: "Standard".into(),
                id: "x1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "x1", "name": "Gear", "type": "PremiumStash", "items": [
                { "id": "i-xb", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
            at,
        )
        .unwrap();
    drop(store);
    for (id, realm) in [("i-std", "pc"), ("i-xb", "xbox")] {
        let shown = stdout(&acq(&base, &["show", "--account", "Alice", id]));
        let line = shown
            .lines()
            .find(|l| l.starts_with("price   "))
            .unwrap_or_else(|| panic!("{shown}"));
        let command = line
            .split(" · why: ")
            .nth(1)
            .unwrap_or_else(|| panic!("{line}"));
        // the account by its name, as every printed command names it,
        // never the basis's uuid, run as a person pastes it
        assert_eq!(
            command,
            format!("acq price show --account 'Alice#1234' --realm {realm} item/{id}"),
            "{line}"
        );
        let out = harness::printed(&base, command).output().unwrap();
        assert!(out.status.success(), "{}", stderr(&out));
        assert!(
            stdout(&out).starts_with(&format!("item/{id}")),
            "{}",
            stdout(&out)
        );
    }
}

/// The trade header said the search ran "over the items you hold, in
/// every place", which read as complete while 546 of 3,486 locations were
/// fetched. The words say the items the store has fetched and send the
/// reader to the scope, which counts the never fetched by type beside
/// them.
#[test]
fn the_trade_headers_over_line_never_reads_as_full_coverage() {
    let scratch = harness::scratch("seat-trade-coverage");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "a1", "name": "Gear", "type": "PremiumStash", "index": 0 },
                { "id": "m1", "name": "Maps", "type": "MapStash", "index": 1 } ] }),
            harness::now(),
        )
        .unwrap();
    drop(store);
    // the words name the field that says what the site's item search
    // shows: without them such a field was found, if at all, through a
    // refusal or a 20 KB describe
    let mut t = Transcript::new(&base);
    let shown = stdout(&t.run(
        &[
            "search",
            "--realm",
            "pc",
            "--trade",
            r#"{"query": {"type": "Chaos Orb"}}"#,
        ],
        &[
            "the items the store has fetched",
            "what the site's item search shows of each item is its site field\n",
            "never fetched: MapStash 1 of 1",
        ],
    ));
    let over = shown
        .lines()
        .find(|l| l.trim_start().starts_with("over "))
        .unwrap_or_else(|| panic!("{shown}"));
    assert!(!over.contains("every place"), "{over}");
    // a range that runs backwards matches nothing, as the site answers it,
    // and the text says which clause and why
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "--trade",
            r#"{"query": {"stats": [{"type": "if", "filters": [{"id": "implicit.stat_3299347043", "value": {"min": 5, "max": 0}}]}], "filters": {"misc_filters": {"filters": {"ilvl": {"min": 85, "max": 80}}}}}}"#,
        ],
        &[
            "misc_filters.ilvl",
            "its minimum 85 is above its maximum 80",
            "stats.0.0",
            "its minimum 5 is above its maximum 0",
            "0 matches",
        ],
    );
    golden(file!(), "trade_over_line", &t);
}

/// `--view locations` was refused by name as not built, and since the
/// scope line points at `tabs` nothing pointed at it; a reader who found
/// it met "not built". The list it stood for is `tabs` (C118), and the
/// never fetched by name is a park on `tabs`, not a search view: the
/// flag is gone, `describe` lists it nowhere, and the help names no view.
#[test]
fn the_locations_view_is_gone_since_tabs_is_the_list() {
    let scratch = harness::scratch("seat-no-view");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let refused = acq(&base, &["search", "--view", "locations"]);
    assert!(!refused.status.success());
    assert!(stderr(&refused).contains("--view"), "{}", stderr(&refused));
    assert!(
        !stderr(&refused).contains("not built"),
        "{}",
        stderr(&refused)
    );
    let help = stdout(&acq(&base, &["search", "--help"]));
    assert!(!help.contains("--view"), "{help}");
    let described = sole_json(&acq(&base, &["--json", "search", "--describe"]));
    let unbuilt: Vec<&str> = described["not_built"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["construct"].as_str().unwrap())
        .collect();
    assert!(
        !unbuilt.iter().any(|c| c.contains("locations")),
        "{unbuilt:?}"
    );
}

/// `acq version`'s text line named the build and its contract and not
/// the provider, so a person could not tell from it whether the real API
/// was in play; the JSON said it. The line names the provider.
#[test]
fn the_version_line_names_the_provider() {
    let scratch = harness::scratch("version");
    let out = acq(&scratch.0, &["version"]);
    // Stays a literal: no daemon backs the version line, and its build
    // and contract digests move with every edit.
    let first = text(&out).lines().next().unwrap_or_default().to_string();
    assert!(
        first.starts_with("acq ") && first.contains("provider mock"),
        "{first:?}"
    );
}

/// C3, the owner's ruling on #300: a job verb with no account known is
/// refused at the door as a reading verb is, and spawns none; one whose
/// account holds no session still spawns, the daemon the judge of a
/// session, and its refusal says a daemon started and how to see or end
/// it.
#[test]
fn a_job_verb_with_no_account_known_spawns_none_and_one_with_no_session_says_a_daemon_started() {
    let dir = harness::scratch("spawned-unsaid");
    let base = &dir.0;
    let running = || sole_json(&acq(base, &["daemon", "status", "--json"]))["running"].clone();
    let out = acq(base, &["profile", "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(sole_json(&out)["kind"], "not_logged_in");
    assert_eq!(running(), json!(false), "a daemon was spawned");
    harness::known(base, "Alice#1234");
    let out = acq(base, &["profile"]);
    assert!(!out.status.success());
    // Stays a literal: one refusal line, which a golden holds no better.
    let said = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(
        said.contains("not logged in") && said.contains("a daemon was started"),
        "{said}"
    );
    assert_eq!(running(), json!(true));
    let stopped = sole_json(&acq(base, &["daemon", "stop", "--json"]));
    assert_eq!(stopped["stopped"], json!(true), "{stopped}");
}

/// The commands a receipt's `next:` line prints between backticks.
fn printed_in_next(said: &str) -> Vec<String> {
    let line = said
        .lines()
        .find(|l| l.starts_with("next: "))
        .unwrap_or_else(|| panic!("no next line: {said}"));
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// A printed command, run as a person pastes it: through `sh`, in the
/// world, no account from the environment.
fn run_as_printed(base: &Path, command: &str) -> std::process::Output {
    harness::printed(base, command).output().unwrap()
}

/// `price list`'s empty answer said "none listed by hand or in game" under
/// `--effective game` beside a hand `skip`: its words asked two of the
/// selectors and not the third. With no selector the words say nothing
/// is priced on either side; with one, that nothing matches it. The
/// shop's pointer to the game's items, run as printed beside a hand skip
/// and no game price, finds none and says so, while the list with
/// no selector still lists the skipped item.
#[test]
fn an_empty_price_list_says_none_match_where_a_selector_was_given() {
    let scratch = harness::scratch("seat-empty-list");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let bare = stdout(&acq(&base, &["price", "list", "--league", "Standard"]));
    assert_eq!(
        bare.lines().next(),
        Some("1 items on record, none listed by hand or in game for Standard"),
        "{bare}"
    );
    let out = acq(&base, &["price", "set", "item/i-std", "skip"]);
    assert!(out.status.success(), "{}", text(&out));
    let shop = stdout(&acq(&base, &["shop", "render", "--league", "Standard"]));
    let route = shop
        .split('`')
        .find(|c| c.ends_with("--effective game"))
        .unwrap_or_else(|| panic!("no route to the game's items:\n{shop}"));
    let routed = run_as_printed(&base, route);
    assert!(routed.status.success(), "`{route}`: {}", text(&routed));
    assert_eq!(
        stdout(&routed).lines().next(),
        Some("1 items on record, none match for Standard decided by game"),
        "`{route}`"
    );
    let bare = stdout(&acq(&base, &["price", "list", "--league", "Standard"]));
    assert_eq!(
        bare.lines().next(),
        Some("1 item listed in Standard: 1 by hand only; in 1 container"),
        "{bare}"
    );
    assert!(
        bare.lines().any(|l| l.trim_end().ends_with("i-std")),
        "{bare}"
    );
}

/// The undo a price receipt printed was refused once a second account
/// was known, since it carried no `--account`; a first write printed no
/// undo though the help promised one; and a clear's undo said nothing of
/// why it names no revision. With two accounts on disk, every undo line
/// runs as printed and puts the row back: a create's is the clear naming
/// the revision it wrote, a replace's the prior value over the revision
/// it wrote, a clear's a create, which says so. The second account
/// has her name and an item of the same id (#479): each undo names her
/// by her id, and the twin's row is never written.
#[test]
fn every_undo_a_price_receipt_prints_runs_as_printed_with_a_second_account_known() {
    let scratch = harness::scratch("seat-undo");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    seed_twin(&base);
    let account = ["--account", "u-seat"];
    let price_of = |base: &Path, account: &str| -> Value {
        let args = [
            "price",
            "show",
            "item/i-std",
            "--json",
            "--account",
            account,
        ];
        sole_json(&acq(base, &args))["listing"]["manual"].clone()
    };
    let price = |base: &Path| price_of(base, "u-seat");
    let undo = |said: &str| -> String {
        let undo: Vec<String> = printed_in_next(said)
            .into_iter()
            .filter(|c| !c.starts_with("acq price show"))
            .collect();
        // the undo first; after a replace the clear that stays current
        // beside it
        let (undo, beside) = match &undo[..] {
            [undo] => (undo, None),
            [undo, clear] => (undo, Some(clear)),
            _ => panic!("one undo in the next line: {said}"),
        };
        assert!(
            beside.is_none_or(|c| c.starts_with("acq price clear ")),
            "{said}"
        );
        assert!(undo.contains("--account u-seat "), "{undo}");
        let out = run_as_printed(&base, undo);
        assert!(out.status.success(), "{undo}: {}", text(&out));
        undo.clone()
    };

    // A create: its undo clears what it wrote, by the revision it wrote.
    let mut args = vec!["price", "set", "item/i-std", "exact", "2", "divine"];
    args.extend(account);
    let out = acq(&base, &args);
    assert!(out.status.success(), "{}", text(&out));
    let printed = undo(&text(&out));
    assert!(
        printed.contains("price clear") && printed.contains("--if-revision 1"),
        "{printed}"
    );
    assert_eq!(price(&base), Value::Null);

    // A replace: its undo puts the prior back over the revision it wrote.
    let mut args = vec!["price", "set", "item/i-std", "exact", "2", "divine"];
    args.extend(account);
    assert!(acq(&base, &args).status.success());
    let mut args = vec![
        "price",
        "set",
        "item/i-std",
        "exact",
        "3",
        "divine",
        "--if-revision",
        "3",
    ];
    args.extend(account);
    let out = acq(&base, &args);
    assert!(out.status.success(), "{}", text(&out));
    undo(&text(&out));
    let now = price(&base);
    assert_eq!(now["value"]["amount"], json!("2"), "{now}");

    // A clear: its undo is a create, revision 0, and the line says so.
    let rev = now["revision"].as_i64().unwrap().to_string();
    let mut args = vec!["price", "clear", "item/i-std", "--if-revision", &rev];
    args.extend(account);
    let out = acq(&base, &args);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("which lands only where no price stands"),
        "{said}"
    );
    undo(&said);
    assert_eq!(price(&base)["value"]["amount"], json!("2"));
    assert_eq!(price_of(&base, "u-twin"), Value::Null);
}

/// A cleared row took a revision, and the next write's continued from it
/// (a create at 4 after a clear at 3), said nowhere, so the numbers read
/// as a fault. The two writes' help says it.
#[test]
fn the_price_writes_help_says_a_clear_takes_a_revision() {
    let scratch = harness::scratch("seat-clear-revision");
    for verb in ["set", "clear"] {
        let out = acq(&scratch.0, &["price", verb, "--help"]);
        let said = text(&out).split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            said.contains(
                "A clear takes a revision too, so the next write's revision continues from it"
            ),
            "price {verb} --help: {said}"
        );
    }
}

/// `price list`'s item lines had no header, so `conflict game 5 chaos 999
/// chaos` left the reader to infer which column was the hand price and
/// which the game's. A header line names the columns, once, above the
/// first item line.
#[test]
fn price_lists_columns_are_named_by_a_header_line() {
    let scratch = harness::scratch("seat-list-header");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let out = acq(
        &base,
        &["price", "set", "item/i-std", "exact", "5", "chaos"],
    );
    assert!(out.status.success(), "{}", text(&out));
    let out = acq(&base, &["price", "list", "--league", "Standard"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    let lines: Vec<&str> = said.lines().collect();
    let item = lines
        .iter()
        .position(|l| l.ends_with("i-std"))
        .unwrap_or_else(|| panic!("no item line: {said}"));
    let header = lines
        .iter()
        .position(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            words.starts_with(&["relation", "wins", "by", "hand", "in", "game", "item", "id"])
        })
        .unwrap_or_else(|| panic!("no header line: {said}"));
    assert!(header < item, "{said}");
    assert_eq!(said.matches("relation").count(), 1, "{said}");
}

/// One account logged in on the mock, with its index entry and an empty
/// facts file: enough for a price write on a target the facts do not
/// hold, which lands as the ruling has it.
fn seed_one_account(base: &Path, user: &str, uuid: &str) -> PathBuf {
    let mock = base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let mut index = Index::load(&mock).unwrap();
    index
        .record_login(user, uuid, false, harness::now())
        .unwrap();
    FactsWriter::open(&account_path(&mock, user)).unwrap();
    mock
}

/// An undo printed while one account was known named no account, so once
/// a second was known the pasted undo was refused as ambiguous. The undo
/// names the account the write ran as, whether given or implied.
#[test]
fn an_undo_names_the_account_the_write_ran_as_even_when_implied() {
    let dir = harness::scratch("undo-implied-account");
    let base = &dir.0;
    let mock = seed_one_account(base, "Alice#1234", "u-alice");
    let out = acq(
        base,
        &["price", "set", "item/i-undo", "exact", "1", "chaos"],
    );
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    let undo = printed_in_next(&said)
        .into_iter()
        .find(|c| c.contains("price clear"))
        .unwrap_or_else(|| panic!("no clear in the next line: {said}"));
    // A second account arrives after the write, before the undo is pasted.
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#1", "u-bob", false, harness::now())
        .unwrap();
    let run = run_as_printed(base, &undo);
    assert!(
        run.status.success(),
        "the undo `{undo}` was refused: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// A target with a space wrote fine and its printed undo split at the
/// space. Every word of a printed command is shell-quoted where a shell
/// would split or read it.
#[test]
fn an_undo_quotes_a_target_a_shell_would_split() {
    let dir = harness::scratch("undo-quoted-target");
    let base = &dir.0;
    seed_one_account(base, "Alice#1234", "u-alice");
    let out = acq(base, &["price", "set", "item/review test", "skip"]);
    assert!(out.status.success(), "{}", text(&out));
    let said = text(&out);
    let undo = printed_in_next(&said)
        .into_iter()
        .find(|c| c.contains("price clear"))
        .unwrap_or_else(|| panic!("no clear in the next line: {said}"));
    let run = run_as_printed(base, &undo);
    assert!(
        run.status.success(),
        "the undo `{undo}` was refused: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// `price status --league Allflame` ended with a next step that named no
/// league, so the printed command read Standard. The next step carries
/// the account it ran as and the league and realm where they are not the
/// defaults, and runs as printed.
#[test]
fn the_status_next_step_runs_as_printed_in_its_league() {
    let scratch = harness::scratch("status-next-league");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let out = acq(&base, &["price", "status", "--league", "Allflame"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    let next = printed_in_next(&said)
        .into_iter()
        .find(|c| c.contains("price list"))
        .unwrap_or_else(|| panic!("no list command in the next line: {said}"));
    assert!(next.contains("--league Allflame"), "{next}");
    let run = run_as_printed(&base, &next);
    assert!(
        run.status.success(),
        "`{next}`: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(
        String::from_utf8_lossy(&run.stdout).contains("Allflame"),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
}

/// The commands a line prints between backticks, the line the first of
/// `said`'s to hold `marker`.
fn printed_in_line(said: &str, marker: &str) -> Vec<String> {
    let line = said
        .lines()
        .find(|l| l.contains(marker))
        .unwrap_or_else(|| panic!("no line holding {marker:?}: {said}"));
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// With a second account known, the next steps `policy set`, `refresh
/// --plan`, `refresh --apply` and `tabs` printed named no account, and
/// `policy set`'s named no league, so as printed it planned Standard,
/// which the policy did not cover, and the rest were refused as
/// ambiguous. Each names the account the verb ran as and the scope it
/// resolved, and runs as printed in a world of one logged-in account and
/// one the index holds alone.
#[test]
fn every_printed_next_runs_as_printed_with_a_store_only_account_known() {
    let scratch = harness::scratch("seat-next-account");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "seat");
    seed_one_account(&base, "Other#1", "u-other");
    let run = |command: &str| -> String {
        let out = run_as_printed(&base, command);
        let said = text(&out);
        assert!(out.status.success(), "`{command}`: {said}");
        stdout(&out)
    };

    // a league whose name starts with `-` is spelled attached, so the
    // parser reads it as the value it is
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Rehearsal":{"tabs":"all","characters":"all","max_age_seconds":3600},"-L":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            policy,
            "--if-revision",
            "0",
            "--account",
            "seat",
        ],
    );
    let said = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    let previews = printed_in_line(&said, "preview the work with");
    assert_eq!(previews.len(), 2, "one plan per league written: {said}");
    let hyphen = previews
        .iter()
        .find(|p| p.contains("--league=-L"))
        .unwrap_or_else(|| panic!("`-L` spelled attached: {said}"));
    let out = run_as_printed(&base, hyphen);
    assert!(out.status.success(), "`{hyphen}`: {}", text(&out));
    assert!(
        stdout(&out).contains("refresh -L on mock"),
        "{}",
        text(&out)
    );
    let preview = previews
        .iter()
        .find(|p| p.contains("--league Rehearsal"))
        .unwrap_or_else(|| panic!("no Rehearsal plan: {said}"));

    // the plan, as printed; its apply, as printed
    let planned = run(preview);
    let apply = planned
        .lines()
        .find_map(|l| l.strip_prefix("next: "))
        .unwrap_or_else(|| panic!("no next line: {planned}"))
        .to_string();
    assert!(apply.contains("--account seat"), "{apply}");
    let applied = run(&apply);
    // the first round lists the tabs it then fetches, so more are planned
    let [again] = &printed_in_next(&applied)[..] else {
        panic!("one command in the apply's next line: {applied}");
    };
    run(again);

    // a league counted past one row prints its two next commands
    let listed = stdout(&acq(
        &base,
        &[
            "tabs",
            "--account",
            "seat",
            "--league",
            "Rehearsal",
            "--limit",
            "1",
        ],
    ));
    let next = printed_in_next(&listed);
    assert_eq!(next.len(), 2, "{listed}");
    for command in &next {
        assert!(command.contains("--account seat"), "{command}");
        run(command);
    }

    // a league with no tabs on record names the jobs that list them, as
    // the account and in the league asked
    let said = stdout(&acq(
        &base,
        &["tabs", "--account", "seat", "--league", "Hardcore"],
    ));
    let jobs = printed_in_line(&said, "no tabs known");
    assert_eq!(jobs.len(), 2, "{said}");
    for command in &jobs {
        assert!(
            command.contains("--account seat") && command.contains("--league Hardcore"),
            "{command}"
        );
        run(command);
    }
}

/// A plan of a league the policy does not cover said what was wrong and
/// not what to do. The refusal names the leagues the policy covers on the
/// realm, and its document offers the plan of each, which runs as
/// printed.
#[test]
fn a_plan_of_an_uncovered_league_names_and_offers_the_covered_ones() {
    let scratch = harness::scratch("seat-uncovered");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Allflame":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());

    // Stays a literal: one refusal line, which a golden holds no better.
    let out = acq(&base, &["refresh", "--plan", "--league", "Standard"]);
    assert!(!out.status.success());
    let said = text(&out);
    assert!(
        said.contains(
            "the sync policy covers Allflame on realm pc, not Standard: name one with `--league`"
        ),
        "{said}"
    );

    let out = acq(
        &base,
        &["refresh", "--plan", "--league", "Standard", "--json"],
    );
    assert!(!out.status.success());
    let refused = sole_json(&out);
    let offers = refused["offers"].as_array().cloned().unwrap_or_default();
    let [offer] = &offers[..] else {
        panic!("one offer, the covered league's plan: {refused}");
    };
    assert_eq!(
        offer["says"], "the plan of pc Allflame, which the policy covers",
        "{refused}"
    );
    let line = harness::offered_line(offer);
    let run = run_as_printed(&base, &line);
    assert!(run.status.success(), "`{line}`: {}", text(&run));
    assert!(stdout(&run).contains("in Allflame"), "{}", text(&run));

    // Eleven leagues: ten named
    // and offered, the rest counted, and what lists them all (C53).
    let leagues: Vec<String> = (1..=11)
        .map(|n| format!("\"L{n:02}\":{{\"tabs\":\"all\",\"max_age_seconds\":3600}}"))
        .collect();
    let policy = format!(
        r#"{{"version":3,"realms":{{"pc":{{"leagues":{{{}}}}}}}}}"#,
        leagues.join(",")
    );
    let out = acq(&base, &["policy", "set", &policy]);
    let said = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    let previews = printed_in_line(&said, "preview the work with");
    assert_eq!(
        previews.len(),
        11,
        "ten plans and what lists the rest: {said}"
    );
    assert!(
        said.contains(", and 1 more: `acq policy show --account 'Alice#1234'` lists them"),
        "{said}"
    );
    let out = acq(&base, &["refresh", "--plan", "--league", "Standard"]);
    let said = text(&out);
    assert!(
        said.contains(
            "covers L01, L02, L03, L04, L05, L06, L07, L08, L09, L10 and 1 more on realm pc, \
             not Standard: name one with `--league`; \
             `acq policy show --account 'Alice#1234'` lists them all"
        ),
        "{said}"
    );
    let refused = sole_json(&acq(
        &base,
        &[
            "refresh",
            "--plan",
            "--league",
            "Standard",
            "--max-requests",
            "5",
            "--json",
        ],
    ));
    // the ten plans, each under the budget asked, and the policy shown, which the words name
    assert_eq!(
        refused["offers"].as_array().map(Vec::len),
        Some(11),
        "{refused}"
    );
    let budgeted = refused["offers"].as_array().unwrap()[..10]
        .iter()
        .filter(|o| harness::offered_line(o).contains("--max-requests 5"))
        .count();
    assert_eq!(budgeted, 10, "{refused}");
    assert_eq!(
        (&refused["total"], &refused["left_out"]),
        (&json!(11), &json!(1)),
        "{refused}"
    );
    assert_eq!(
        refused["offers"][10]["request"], "acq policy show --account 'Alice#1234'",
        "{refused}"
    );
}

/// A price write refused for its revision named the revision and offered
/// nothing, and over a cleared row said "a new price names no revision"
/// where the clear's own receipt printed the create as `--if-revision 0`.
/// After a replace no printed command removed the row: the create's undo
/// was stale. The refusal offers the same write at the revision a write
/// names now: the live row's, or 0, the create, where none stands; the
/// stale undo recovers through the offer alone.
#[test]
fn a_price_conflict_offers_the_write_at_the_revision_it_names() {
    let scratch = harness::scratch("seat-conflict-offer");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    Index::load(&base.join("store").join("mock"))
        .unwrap()
        .record_login("Bob#9", "u-bob", false, harness::now())
        .unwrap();
    let manual = |base: &Path| -> Value {
        sole_json(&acq(
            base,
            &[
                "price",
                "show",
                "item/i-std",
                "--account",
                "Alice#1234",
                "--json",
            ],
        ))["listing"]["manual"]
            .clone()
    };
    let set = |args: &[&str]| -> std::process::Output {
        let mut all = vec!["price", "set", "item/i-std"];
        all.extend(args);
        all.extend(["--account", "Alice#1234"]);
        acq(&base, &all)
    };

    // a create, then a replace: the create's printed undo is stale
    let out = set(&["exact", "2", "divine"]);
    assert!(out.status.success(), "{}", text(&out));
    let stale = printed_in_next(&text(&out))
        .into_iter()
        .find(|c| c.contains("price clear"))
        .unwrap_or_else(|| panic!("no undo: {}", text(&out)));
    let out = set(&["exact", "3", "divine", "--if-revision", "1"]);
    assert!(out.status.success(), "{}", text(&out));

    // run as printed it is refused, naming the revision to write over
    let out = run_as_printed(&base, &stale);
    assert!(!out.status.success(), "{stale}");
    assert!(text(&out).contains("`if_revision` 2"), "{}", text(&out));
    // its document offers the clear at that revision, which lands, and
    // the read-back its words name
    let refused = sole_json(&run_as_printed(&base, &format!("{stale} --json")));
    assert_eq!(refused["kind"], "conflict", "{refused}");
    let [offer, shown] = &refused["offers"].as_array().cloned().unwrap_or_default()[..] else {
        panic!("two offers: {refused}");
    };
    assert_eq!(
        shown["request"], "acq price show item/i-std --account 'Alice#1234'",
        "{refused}"
    );
    assert!(
        offer["argv"]
            .as_array()
            .is_some_and(|w| w.ends_with(&[json!("--if-revision"), json!("2")])),
        "{refused}"
    );
    let line = harness::offered_line(offer);
    let run = run_as_printed(&base, &line);
    assert!(run.status.success(), "`{line}`: {}", text(&run));
    assert_eq!(manual(&base), Value::Null);

    // a set at a wrong revision over the cleared row: offered as a create
    let out = set(&["exact", "4", "divine", "--if-revision", "7", "--json"]);
    assert!(!out.status.success());
    let refused = sole_json(&out);
    assert_eq!(refused["kind"], "conflict", "{refused}");
    let [offer] = &refused["offers"].as_array().cloned().unwrap_or_default()[..] else {
        panic!("one offer: {refused}");
    };
    assert!(
        offer["argv"]
            .as_array()
            .is_some_and(|w| w.ends_with(&[json!("--if-revision"), json!("0")])),
        "{offer}"
    );
    let line = harness::offered_line(offer);
    let run = run_as_printed(&base, &line);
    assert!(run.status.success(), "`{line}`: {}", text(&run));
    assert_eq!(manual(&base)["value"]["amount"], json!("4"));
}

/// A price set on an item in a map tab's substash landed silently, and
/// only `shop render` said "blocked (substash)". The set's receipt says
/// so in the shop's own words, the row standing all the same (C69): a
/// `note` in JSON, a `note:` line in text, on an item the facts hold in a
/// substash and on a substash itself; nothing on an item in a tab.
#[test]
fn a_price_set_in_a_substash_says_the_shop_blocks_it() {
    let scratch = harness::scratch("seat-substash-note");
    let world = scratch.0.clone();
    crate::price_json::written(&world);
    let rule = "the shop blocks what this row prices (substash): the website's stash view \
                offers no link for an item in a map or unique substash";
    for target in ["item/i-map", "substash/pc/m1/s1"] {
        let receipt = sole_json(&harness::offline_acq(
            &world,
            &["price", "set", target, "skip", "--json"],
        ));
        assert!(
            receipt["note"]
                .as_str()
                .is_some_and(|n| n.starts_with(rule)),
            "{target}: {receipt}"
        );
        assert!(receipt["written"].is_object(), "the row stands: {receipt}");
        let out = harness::offline_acq(&world, &["price", "set", target, "exact", "1", "chaos"]);
        assert!(out.status.success(), "{}", text(&out));
        assert!(
            text(&out).contains(&format!("note: {rule}")),
            "{target}: {}",
            text(&out)
        );
    }
    let receipt = sole_json(&harness::offline_acq(
        &world,
        &["price", "set", "item/i-noted", "skip", "--json"],
    ));
    assert_eq!(receipt.get("note"), None, "{receipt}");
}

/// #479: in a world where a second account has the logged-in one's name,
/// with facts of its own, the plan's text prints its apply naming the
/// account by its id, and the apply, run as printed against the mock,
/// fetches into that account's facts and none of the twin's. The fetch
/// an empty league list offers, stored or in the status, names it too,
/// and run as printed lands that account's list alone.
#[test]
fn a_twins_refresh_plan_prints_an_apply_that_runs_as_its_account() {
    let scratch = harness::scratch("seat-twin-apply");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "seat");
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Rehearsal":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(&base, &["policy", "set", policy, "--account", "seat"]);
    assert!(out.status.success(), "{}", text(&out));
    let known = sole_json(&acq(&base, &["accounts", "--json"]));
    let uuid = known["accounts"][0]["uuid"].as_str().unwrap().to_string();
    let mock = base.join("store").join("mock");
    let mut index = Index::load(&mock).unwrap();
    index
        .record_login("seat", "u-twin", false, harness::now())
        .unwrap();
    FactsWriter::open(&index.resolve(Some("u-twin")).unwrap().facts_path(&mock))
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-twin", "name": "seat" }),
            harness::now(),
        )
        .unwrap();
    let tabs = |account: &str| {
        let args = [
            "tabs",
            "--realm",
            "pc",
            "--league",
            "Rehearsal",
            "--account",
            account,
            "--json",
        ];
        sole_json(&acq(&base, &args))["tabs"].clone()
    };
    assert_eq!(tabs(&uuid), json!(0));

    // an empty league list's fetch, as the stored list and the status
    // print it, names the account: `leagues` is a job that needs one
    let fetched = |account: &str| {
        let args = ["leagues", "--stored", "--account", account, "--json"];
        sole_json(&acq(&base, &args))["fetched_at"].clone()
    };
    let backticked = |args: &[&str]| {
        let out = acq(&base, args);
        assert!(out.status.success(), "{}", text(&out));
        let said = stdout(&out);
        said.split('`')
            .find(|part| part.starts_with("acq leagues"))
            .unwrap_or_else(|| panic!("no fetch offered: {said}"))
            .to_string()
    };
    let fetch = backticked(&["leagues", "--stored", "--account", &uuid]);
    assert_eq!(fetch, format!("acq leagues --account {uuid}"));
    assert_eq!(backticked(&["store", "status", "--account", &uuid]), fetch);
    let run = run_as_printed(&base, &fetch);
    assert!(run.status.success(), "`{fetch}`: {}", text(&run));
    assert!(fetched(&uuid).is_i64(), "{}", fetched(&uuid));
    assert_eq!(fetched("u-twin"), Value::Null);

    let out = acq(
        &base,
        &[
            "refresh",
            "--plan",
            "--league",
            "Rehearsal",
            "--account",
            &uuid,
        ],
    );
    let rendered = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    let apply = rendered
        .lines()
        .find_map(|l| l.strip_prefix("next: "))
        .unwrap_or_else(|| panic!("no next line: {rendered}"));
    assert!(
        apply.starts_with("acq refresh --apply") && apply.contains(&format!("--account {uuid} ")),
        "{apply}"
    );
    let run = run_as_printed(&base, apply);
    assert!(run.status.success(), "`{apply}`: {}", text(&run));
    assert_ne!(tabs(&uuid), json!(0));
    assert_eq!(tabs("u-twin"), json!(0));
}

/// #479: a saved plan's account is the entry carrying its id, printed by
/// what picks that entry alone. Beside `Alice#1` at `u-a`, an account
/// named `u-a#1` makes the id `u-a` ambiguous as words, so the render of
/// Alice's plan file names her `Alice#1`, which picks her alone. With a
/// second `Alice#1` known, nothing picks her alone, and no apply is
/// printed. In a world that knows no entry of her id, no command names
/// her at all, since `u-a` as words picks another there.
#[test]
fn a_saved_plans_account_is_found_by_its_id_and_printed_by_what_picks_it_alone() {
    let scratch = harness::scratch("seat-plan-by-id");
    let base = scratch.0.clone();
    let mock = seed_one_account(&base, "Alice#1", "u-a");
    FactsWriter::open(&account_path(&mock, "Alice#1"))
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-a", "name": "Alice#1" }),
            harness::now(),
        )
        .unwrap();
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(&base, &["policy", "set", policy, "--account", "u-a"]);
    assert!(out.status.success(), "{}", text(&out));
    let out = acq(&base, &["refresh", "--plan", "--account", "u-a", "--json"]);
    assert!(out.status.success(), "{}", text(&out));
    let document = serde_json::from_slice::<Value>(&out.stdout).unwrap();
    let plan = document["plan"].clone();
    assert_eq!(plan["account_uuid"], "u-a", "{plan}");
    let file = base.join("plan.json");
    std::fs::write(&file, plan.to_string()).unwrap();
    Index::load(&mock)
        .unwrap()
        .record_login("u-a#1", "u-b", false, harness::now())
        .unwrap();
    let out = acq(&base, &["refresh", &format!("--plan={}", file.display())]);
    let rendered = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    let next = rendered
        .lines()
        .find_map(|l| l.strip_prefix("next: "))
        .unwrap_or_else(|| panic!("no next line: {rendered}"));
    assert!(next.contains("--account 'Alice#1'"), "{next}");

    // a second `Alice#1` beside them: no words pick the plan's account
    // alone, so no apply is printed, its id least of all
    Index::load(&mock)
        .unwrap()
        .record_login("Alice#1", "u-c", false, harness::now())
        .unwrap();
    let out = acq(&base, &["refresh", &format!("--plan={}", file.display())]);
    let rendered = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!rendered.contains("acq refresh --apply"), "{rendered}");
    assert!(!rendered.contains("u-a"), "{rendered}");

    // the whole document, its league note beside it, read in a world
    // where the plan's account is not known: the only account is `u-a#1`
    // at `u-b`, whom `u-a` as words would pick. No command names `u-a`;
    // a world with no index knows no account and says the same; an
    // index that cannot be read is refused, never taken for none
    let mut document = document;
    document["notes"] = json!({ "league": {
        "realm": "pc",
        "league": "Standard",
        "list_fetched_at": null,
        "list_fetched_at_age": "never",
    } });
    let elsewhere = base.join("elsewhere");
    let theirs = seed_one_account(&elsewhere, "u-a#1", "u-b");
    let file = elsewhere.join("plan.json");
    std::fs::write(&file, document.to_string()).unwrap();
    let render = || {
        acq(
            &elsewhere,
            &["refresh", &format!("--plan={}", file.display())],
        )
    };
    let out = render();
    let rendered = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    assert!(rendered.contains("never fetched"), "{rendered}");
    assert!(!rendered.contains("--account"), "{rendered}");
    assert!(!rendered.contains("acq refresh --apply"), "{rendered}");
    let index = theirs.join("accounts.json");
    std::fs::remove_file(&index).unwrap();
    let out = render();
    assert!(out.status.success(), "{}", text(&out));
    assert!(!stdout(&out).contains("--account"), "{}", stdout(&out));
    std::fs::write(&index, "not an index").unwrap();
    assert!(!render().status.success());
}

/// A command printed from a plan spelled the plan's `account_name`, the
/// name it was compiled under, which a rename leaves stale while the uuid
/// stands. A printed command names the account the verb ran as, as the
/// index spells it at this run: a saved plan under an old name, applied
/// by uuid, prints its next step as the index's name, and the line runs
/// as printed; its render prints the apply the same way.
#[test]
fn a_saved_plans_next_step_names_the_account_as_the_index_spells_it_now() {
    let scratch = harness::scratch("seat-plan-rename");
    let base = scratch.0.clone();
    let (_daemon, _pid) = start_daemon(&base);
    let _login = login(&base, "seat");
    seed_one_account(&base, "Other#1", "u-other");
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Rehearsal":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            policy,
            "--if-revision",
            "0",
            "--account",
            "seat",
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    let out = acq(
        &base,
        &[
            "refresh",
            "--plan",
            "--league",
            "Rehearsal",
            "--account",
            "seat",
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", text(&out));
    let mut plan = serde_json::from_slice::<Value>(&out.stdout).unwrap()["plan"].clone();
    let uuid = plan["account_uuid"].as_str().unwrap().to_string();
    // compiled under the old name, with no daemon to quote it (a quote
    // projects the account it was asked for)
    plan["account_name"] = json!("Old#1");
    plan.as_object_mut().unwrap().shift_remove("quote");
    let file = base.join("renamed-plan.json");
    std::fs::write(&file, plan.to_string()).unwrap();
    let source = format!("--plan={}", file.display());
    let apply = format!("--apply={}", file.display());

    let out = acq(&base, &["refresh", &source]);
    assert!(out.status.success(), "{}", text(&out));
    // the header says the name the plan was compiled under; the command
    // the render prints names the account as the index spells it now
    let rendered = stdout(&out);
    let next = rendered
        .lines()
        .find_map(|l| l.strip_prefix("next: "))
        .unwrap_or_else(|| panic!("no next line: {rendered}"));
    assert!(
        next.contains("--account seat") && !next.contains("Old#1"),
        "{next}"
    );

    let out = acq(&base, &["refresh", &apply, "--account", &uuid]);
    let said = stdout(&out);
    assert!(out.status.success(), "{}", text(&out));
    let [next] = &printed_in_next(&said)[..] else {
        panic!("one command in the apply's next line: {said}");
    };
    assert!(
        next.contains("--account seat") && !next.contains("Old#1"),
        "{next}"
    );
    let run = run_as_printed(&base, next);
    assert!(run.status.success(), "`{next}`: {}", text(&run));
}

/// `policy show` with no policy stored offered `acq policy set '<json>'`,
/// with no account and no revision: refused with two accounts known, and
/// as typed with one a write that replaces whatever stands, the form the
/// README's "A new league" warns against. It offers the create-only
/// first write as the account it ran as, which runs as printed and lands
/// as revision 1, and run again is refused, a policy now standing. The
/// second account has her name (#479): each line names her by her id,
/// and the twin's policy is never written.
#[test]
fn the_first_policy_a_show_offers_is_the_create_as_its_account() {
    let scratch = harness::scratch("seat-first-policy");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    seed_twin(&base);
    let out = acq(&base, &["policy", "show", "--account", "u-seat"]);
    let said = text(&out);
    assert!(out.status.success(), "{said}");
    let [offered] = &printed_in_line(&said, "no sync policy is set")[..] else {
        panic!("one command offered: {said}");
    };
    assert!(
        offered.contains("--account u-seat --if-revision 0 "),
        "{offered}"
    );
    let run = run_as_printed(&base, offered);
    assert!(run.status.success(), "`{offered}`: {}", text(&run));
    let shown = sole_json(&acq(
        &base,
        &["policy", "show", "--account", "u-seat", "--json"],
    ));
    assert_eq!(shown["policy"]["revision"], json!(1), "{shown}");
    // the twin's files not made yet: the line a reader's refusal emits
    // for it (`Act::FirstRead`, taken whole from the verbs, its world
    // settings and all), run as printed from a terminal whose own
    // environment names another world holding the same twin, makes this
    // world's twin's files and none of the other's, and shows it no
    // policy: hers stands at 1
    let intent = acquisition_store::annotations_path(&base.join("store").join("mock"), "u-twin");
    assert!(!intent.exists(), "{}", intent.display());
    let frontend = acquisition_verbs::Frontend {
        via: "cli",
        door: acquisition_verbs::Door::Human,
        provider: "mock",
        root: base.join("store"),
        journal: acquisition_verbs::JournalKnob::Default,
    };
    let next = match frontend.account(Some("u-twin")).unwrap().open_read_only() {
        Err(acquisition_verbs::Fault::NotMadeYet { next, .. }) => next,
        other => panic!("not a file not made yet: {:?}", other.err()),
    };
    let line = next
        .split('`')
        .nth(1)
        .unwrap_or_else(|| panic!("no command: {next}"));
    let other = base.join("other");
    seed_two_leagues(&other);
    seed_twin(&other);
    let theirs = acquisition_store::annotations_path(&other.join("store").join("mock"), "u-twin");
    let mut cmd = harness::line_in_shell(
        acquisition_search::answer::Shell::of_environment(),
        line,
        &base,
    );
    harness::isolate(&mut cmd, &other);
    cmd.env("ACQ_NO_SPAWN", "1");
    let run = cmd.output().unwrap();
    assert!(run.status.success(), "`{line}`: {}", text(&run));
    assert!(intent.exists(), "{}", intent.display());
    assert!(!theirs.exists(), "{}", theirs.display());
    let twin = sole_json(&acq(
        &base,
        &["policy", "show", "--account", "u-twin", "--json"],
    ));
    assert_eq!(twin["policy"], Value::Null, "{twin}");
    let again = run_as_printed(&base, offered);
    assert!(
        !again.status.success(),
        "a create over a policy: {}",
        text(&again)
    );
    // the create-only form doing its job (the compare-and-swap's words),
    // the conflict's fields as they were
    let refused = sole_json(&run_as_printed(&base, &format!("{offered} --json")));
    assert_eq!(
        (&refused["kind"], &refused["revision"]),
        (&json!("conflict"), &json!(1)),
        "{refused}"
    );
    assert_eq!(refused["current"]["revision"], json!(1), "{refused}");
    // The two refusals' words, one golden (C122): the create over the
    // policy that stands in the create-only form's, a wrong nonzero
    // revision in the compare-and-swap's.
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}"#;
    let mut t = Transcript::new(&base);
    for (revision, fact) in [
        ("0", "a sync policy stands at revision 1"),
        ("7", "the sync policy is at revision 1"),
    ] {
        let out = t.run(
            &[
                "policy",
                "set",
                policy,
                "--if-revision",
                revision,
                "--account",
                "u-seat",
            ],
            &[fact],
        );
        assert!(!out.status.success(), "{}", text(&out));
    }
    // a clear's refusal offers the clear at the revision that stands, and
    // the clear prints the revision it left and the write that undoes it
    let out = t.run(
        &[
            "policy",
            "clear",
            "--if-revision",
            "7",
            "--account",
            "u-seat",
        ],
        &["acq policy clear --account u-seat --if-revision 1"],
    );
    assert!(!out.status.success(), "{}", text(&out));
    let out = t.run(
        &["policy", "clear", "--account", "u-seat"],
        &["sync policy cleared at revision 2", "--if-revision 0"],
    );
    assert!(out.status.success(), "{}", text(&out));
    // a clear with none stored says so, and when one was cleared
    let out = t.run(
        &["policy", "clear", "--account", "u-seat"],
        &["no sync policy is set", "cleared at revision 2"],
    );
    assert!(!out.status.success(), "{}", text(&out));
    golden(file!(), "a_policy_write_refused_for_its_revision", &t);
}

/// #479, the door judges whose request it is, by the index
/// (`Account::names`). Beside `--account`, a request read whole that
/// names another account is refused `account_mismatch`, and a
/// continuation naming it is refused so before its basis is compared,
/// though that basis is no store's; one naming the name the selected
/// account shares with its twin is answered as the selected one, and the
/// continuation it prints names the account by its id and runs as
/// printed. An
/// account renamed in the index since its facts were fetched answers a
/// request naming its new name, which the search, judging by the name
/// the facts hold, refused; and `--print-request` prints its request
/// named by the index's name, not the facts', which `--request` answers
/// as printed.
#[test]
fn a_request_read_whole_is_the_selected_accounts_by_the_index() {
    let scratch = harness::scratch("seat-request-door");
    let base = scratch.0.clone();
    seed_two_leagues(&base);
    seed_twin(&base);
    let first = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            "u-seat",
            "search",
            "",
            "--limit",
            "1",
        ],
    ));
    let mut next = first["view"]["rows"]["next"]["request"].clone();
    assert!(next.is_object(), "no continuation: {first}");
    next["scope"]["account"] = json!("u-twin");
    next["basis"]["store"] = json!("no store's");
    let token = serde_json::from_value::<acquisition_search::Request>(next)
        .unwrap()
        .token();
    let ask = |name: &str, account: &str| {
        let file = base.join(format!("{name}.json"));
        std::fs::write(
            &file,
            json!({ "scope": { "account": account, "realm": "pc" }, "query": { "text": "" } })
                .to_string(),
        )
        .unwrap();
        file.to_str().unwrap().to_string()
    };
    let twins = ask("twins", "u-twin");
    for args in [
        vec![
            "--json",
            "--account",
            "u-seat",
            "search",
            "--request",
            twins.as_str(),
        ],
        vec!["--json", "--account", "u-seat", "search", "--next", &token],
    ] {
        let out = acq(&base, &args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", text(&out));
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], "account_mismatch", "{args:?}: {doc}");
    }
    let shared = ask("shared", "Alice#1234");
    let answered = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            "u-twin",
            "search",
            "--request",
            shared.as_str(),
        ],
    ));
    assert_eq!(answered["scope"]["account"]["uuid"], "u-twin", "{answered}");
    // the other twin by its id, a page of one row: the continuation it
    // prints names the account by its id, the words that pick it alone,
    // not the shared name the request was admitted by, and runs as
    // printed as the same account
    let paged = base.join("paged.json");
    std::fs::write(
        &paged,
        json!({ "scope": { "account": "Alice#1234", "realm": "pc" }, "query": { "text": "" },
                "view": { "rows": { "limit": 1 } } })
        .to_string(),
    )
    .unwrap();
    let said = text(&acq(
        &base,
        &[
            "--account",
            "u-seat",
            "search",
            "--request",
            paged.to_str().unwrap(),
        ],
    ));
    let more = said
        .lines()
        .find(|l| l.starts_with("more "))
        .and_then(|l| l.split_once(": acq "))
        .map(|(_, command)| format!("acq --json {command}"))
        .unwrap_or_else(|| panic!("no continuation printed: {said}"));
    let run = run_as_printed(&base, &more);
    assert!(run.status.success(), "`{more}`: {}", text(&run));
    assert_eq!(
        sole_json(&run)["scope"]["account"]["uuid"],
        "u-seat",
        "{more}"
    );
    // renamed in the index; the facts still hold the name they were
    // fetched under
    Index::load(&base.join("store").join("mock"))
        .unwrap()
        .record_login("Alicia#99", "u-seat", false, harness::now())
        .unwrap();
    let renamed = ask("renamed", "Alicia#99");
    let out = acq(&base, &["--json", "search", "--request", renamed.as_str()]);
    let answered = sole_json(&out);
    assert!(out.status.success(), "{answered}");
    assert_eq!(
        (
            &answered["scope"]["account"]["uuid"],
            &answered["scope"]["account"]["name"]
        ),
        (&json!("u-seat"), &json!("Alice#1234")),
        "{answered}"
    );
    let printed = sole_json(&acq(
        &base,
        &[
            "--account",
            "u-seat",
            "search",
            "--realm",
            "pc",
            "",
            "--print-request",
        ],
    ));
    assert_eq!(printed["scope"]["account"], "Alicia#99", "{printed}");
    let file = base.join("printed.json");
    std::fs::write(&file, printed.to_string()).unwrap();
    let out = acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    );
    let answered = sole_json(&out);
    assert!(out.status.success(), "{answered}");
    assert_eq!(
        answered["scope"]["account"],
        json!({ "uuid": "u-seat", "name": "Alice#1234", "selector": "Alicia#99" }),
        "{answered}"
    );
}
