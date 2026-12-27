//! The store's reads as the CLI answers them, one document each (C149,
//! every answer one object, its lists counted beside their rows; C53, the
//! read economy): what the adapter adds to the verbs' documents — the
//! text read from the document's counts, and the printed command that
//! lists every row, which runs as printed. The documents' counts and
//! bounds are pinned once, in the verbs crate.
//!
//! Facts are seeded through the store crate directly, so no daemon runs
//! (`ACQ_NO_SPAWN` makes any contact an error).

use std::path::{Path, PathBuf};

use acquisition_store::bound::LISTED;
use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter, Index, Store};
use serde_json::{Value, json};

use crate::harness;

use harness::{golden, offline_acq as acq, shell_words, sole_json};

const USER: &str = "Alice#1234";
const UUID: &str = "u-answers";

/// A world with one account whose facts `seed` writes.
fn world(base: &Path, seed: impl FnOnce(&mut FactsWriter, i64)) -> PathBuf {
    let mock = base.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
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
    seed(&mut store, at);
    mock
}

/// The text's commands between backticks that start with `acq `, each
/// run as a shell would split it, its JSON returned.
fn run_printed(base: &Path, text: &str) -> Vec<Value> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|c| c.starts_with("acq "))
        .map(|c| {
            let mut words = shell_words(c);
            words.remove(0);
            words.push("--json".into());
            let words: Vec<&str> = words.iter().map(String::as_str).collect();
            let out = acq(base, &words);
            assert!(out.status.success(), "`{c}`: {out:?}");
            sole_json(&out)
        })
        .collect()
}

/// A reader of a bare array counts its characters by eye (C149): the
/// text lists ten and reads its footer from the document's counts, made
/// over all of them, and the command it prints to list every one carries
/// the account and the selection and lists every one, as printed.
#[test]
fn store_characters_lists_ten_beside_its_counts_and_prints_the_command_for_all() {
    let scratch = harness::scratch("store-characters");
    let base = scratch.0.clone();
    world(&base, |store, at| {
        let characters: Vec<Value> = (0..13)
            .map(|n| {
                json!({ "id": format!("c{n:02}"), "name": format!("Exile{n:02}"),
                             "league": "Standard", "class": "Witch", "level": 90 - n })
            })
            .collect();
        store
            .record(
                &Endpoint::Characters { realm: "pc".into() },
                &json!({ "realm": "pc" }),
                200,
                &json!({ "characters": characters }),
                at,
            )
            .unwrap();
    });
    let out = acq(&base, &["store", "characters", "--league", "Standard"]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let rows = text.lines().filter(|l| l.starts_with("Exile")).count();
    assert_eq!(rows, LISTED, "{text}");
    assert!(
        text.contains("13 characters: 0 fetched, 13 never fetched; 0 items\n"),
        "{text}"
    );
    assert!(
        text.ends_with(
            "10 of 13 listed: `acq --account 'Alice#1234' store characters --league=Standard --expand` lists every one\n"
        ),
        "{text}"
    );
    let every = run_printed(&base, &text);
    assert_eq!(every.len(), 1, "{text}");
    assert_eq!(every[0]["characters"], 13, "{}", every[0]);
    assert_eq!(every[0]["rows"].as_array().map(Vec::len), Some(13));
    assert_eq!(every[0]["left_out"], 0);

    let json = sole_json(&acq(&base, &["store", "characters", "--json"]));
    assert_eq!(json["characters"], 13, "{json}");
    assert_eq!(json["never_fetched"], 13, "{json}");
    assert_eq!(json["rows"].as_array().map(Vec::len), Some(LISTED));
    assert_eq!(json["left_out"], 3, "{json}");
    let two = sole_json(&acq(
        &base,
        &["store", "characters", "--limit", "2", "--json"],
    ));
    assert_eq!(two["rows"][1]["id"], "c01", "{two}");
    assert_eq!(two["left_out"], 11, "{two}");
}

/// The summary's line reads its counts from the document, made over
/// every location before the ten are cut, and the command it prints to
/// list every location carries the account, the window and the limit
/// exactly as asked — a fractional window too, never its rounded words —
/// and lists every one as printed.
/// The event list is ten by default, its limit said reached.
#[test]
fn store_events_summary_counts_every_location_and_prints_the_command_for_all() {
    let scratch = harness::scratch("store-events");
    let base = scratch.0.clone();
    world(&base, |store, at| {
        for n in 0..12 {
            let tab = format!("t{n:02}");
            store
                .record(
                    &Endpoint::Stash {
                        realm: "pc".into(),
                        league: "Standard".into(),
                        id: tab.clone(),
                        sub: None,
                    },
                    &json!({ "league": "Standard" }),
                    200,
                    &json!({ "stash": { "id": tab, "name": tab, "type": "PremiumStash", "items": [
                        { "id": format!("i{n:02}"), "typeLine": "Iron Ring", "baseType": "Iron Ring",
                          "frameType": 0, "identified": true, "ilvl": 1, "x": 0, "y": 0 } ] } }),
                    // twelve seconds old or less, so the 324 s window below
                    // (`--hours 0.09`) holds every event past CI's 240 s
                    // test ceiling
                    at - 12 + n,
                )
                .unwrap();
        }
    });
    let out = acq(&base, &["store", "events", "--limit", "20"]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.starts_with("12 events at 12 locations in the last 24 h: +12 added\n"),
        "{text}"
    );
    assert_eq!(
        text.lines().filter(|l| l.contains("stash/pc/")).count(),
        LISTED,
        "{text}"
    );
    assert!(
        text.contains(
            "10 of 12 locations listed: `acq store events --account 'Alice#1234' --hours 24 --limit 20 --summary --expand` lists every one\n"
        ),
        "{text}"
    );
    let every = run_printed(&base, &text);
    assert_eq!(every.len(), 1, "{text}");
    assert_eq!(every[0]["locations"], 12, "{}", every[0]);
    assert_eq!(every[0]["rows"].as_array().map(Vec::len), Some(12));
    assert_eq!(every[0]["by_kind"]["added"], 12);

    // a fractional window: the words round it, the printed command
    // carries it exactly and reads the same twelve (a command printing
    // `--hours 0.0` would read an empty window)
    let out = acq(
        &base,
        &["store", "events", "--hours", "0.09", "--limit", "20"],
    );
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.starts_with("12 events at 12 locations in the last 0.1 h: +12 added\n"),
        "{text}"
    );
    assert!(
        text.contains("--hours 0.09 --limit 20 --summary --expand`"),
        "{text}"
    );
    let every = run_printed(&base, &text);
    assert_eq!(every.len(), 1, "{text}");
    assert_eq!(every[0]["locations"], 12, "{}", every[0]);
    assert_eq!(every[0]["rows"].as_array().map(Vec::len), Some(12));

    let listed = sole_json(&acq(&base, &["store", "events", "--json"]));
    assert_eq!(listed["limit"], LISTED, "{listed}");
    assert_eq!(listed["returned"], LISTED, "{listed}");
    assert_eq!(listed["limit_reached"], true, "{listed}");
    assert_eq!(listed["rows"].as_array().map(Vec::len), Some(LISTED));

    // C146 (a count says what it counts): a limit met is not proof of
    // more, so the counts are the returned events', the newest, said as
    // such, with what reads more; an answer that lists every location the
    // returned events touched prints no command
    let text = |args: &[&str]| String::from_utf8_lossy(&acq(&base, args).stdout).to_string();
    let reached = "(the window may hold more; a larger `--limit` reads more events)";
    let default = text(&["store", "events"]);
    assert!(
        default.starts_with(&format!(
            "the newest 10 events at 10 locations in the last 24 h {reached}: +10 added\n"
        )),
        "{default}"
    );
    assert!(!default.contains("`acq "), "{default}");
    // a window of exactly the limit's events sets it too: the words say
    // "may"
    let exactly = text(&["store", "events", "--limit", "12"]);
    assert!(
        exactly.starts_with(&format!(
            "the newest 12 events at 12 locations in the last 24 h {reached}: +12 added\n"
        )),
        "{exactly}"
    );
    // a non-default limit and window
    let five = text(&["store", "events", "--hours", "0.09", "--limit", "5"]);
    assert!(
        five.starts_with(&format!(
            "the newest 5 events at 5 locations in the last 0.1 h {reached}: +5 added\n"
        )),
        "{five}"
    );
    // where some are left out, the command that lists every one carries
    // the request's account, window and limit
    let eleven = text(&["store", "events", "--hours", "0.09", "--limit", "11"]);
    assert!(
        eleven.ends_with(
            "10 of 11 locations listed: `acq store events --account 'Alice#1234' --hours 0.09 --limit 11 --summary --expand` lists every one\n"
        ),
        "{eleven}"
    );
    let every = run_printed(&base, &eleven);
    assert_eq!(every.len(), 1, "{eleven}");
    assert_eq!(every[0]["events"], 11, "{}", every[0]);
    assert_eq!(every[0]["rows"].as_array().map(Vec::len), Some(11));
    // a limit of zero reads none, and the window is not said empty
    let zero = text(&["store", "events", "--limit", "0"]);
    assert_eq!(
        zero,
        format!("the newest 0 events in the last 24 h {reached}\n"),
        "{zero}"
    );
    // the raw list says the same of its own count
    let raw = text(&["store", "events", "--expand"]);
    assert!(
        raw.ends_with(
            "10 event(s) (limit reached: the window may hold more; a larger `--limit` reads more events)\n"
        ),
        "{raw}"
    );
}

/// C146 (a count says what it counts and what the reader can do next):
/// a refused list shorter than the bodies on record says it shows part
/// of a whole and prints the command that lists them all, carrying the
/// account it read, run here as printed over a store with two accounts,
/// where a command with no selector is refused as ambiguous.
#[test]
fn a_refused_list_shorter_than_the_whole_says_so_and_how_to_list_them_all() {
    let scratch = harness::scratch("store-refused");
    let base = scratch.0.clone();
    let mock = world(&base, |store, at| {
        let endpoint = Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t1".into(),
            sub: None,
        };
        for n in 0..3 {
            // an item with no `id`: refused, its body kept
            let body = json!({ "stash": { "id": "t1", "name": "t1", "type": "PremiumStash",
                "items": [ { "typeLine": format!("Nameless {n}") } ] } });
            assert!(
                store
                    .record(&endpoint, &json!({ "league": "Standard" }), 200, &body, at)
                    .is_err()
            );
        }
    });
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#9", "u-bob", false, 1)
        .unwrap();
    let out = acq(
        &base,
        &["store", "refused", "--account", USER, "--limit", "2"],
    );
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.ends_with(
            "2 refused bodies shown of 3 on record; `acq store refused --account 'Alice#1234' --limit 3` lists them all — `acq store refused --account 'Alice#1234' <id>` prints one in full\n"
        ),
        "{text}"
    );
    // the continuation, run as printed; the one-body action after it
    // names a placeholder, and filled in runs as printed too (#479: it
    // names the account, with a second known)
    let (continuation, one) = text.split_once(" — ").unwrap();
    let one = run_printed(&base, &one.replace("<id>", "3"));
    assert_eq!(one.len(), 1, "{text}");
    let all = run_printed(&base, continuation);
    assert_eq!(all.len(), 1, "{text}");
    assert_eq!(
        (&all[0]["returned"], &all[0]["total"]),
        (&json!(3), &json!(3)),
        "{}",
        all[0]
    );
    let out = acq(&base, &["store", "refused", "--account", USER]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.ends_with(
            "3 refused bodies on record — `acq store refused --account 'Alice#1234' <id>` prints one in full\n"
        ),
        "{text}"
    );
}

/// C149: `accounts --json` and the MCP's `accounts` both print the layer's
/// document, never its inner array alone: ten accounts beside the count of all,
/// and the text says what it left out with the flag that lists every one.
#[test]
fn accounts_json_is_the_layers_document_and_the_text_counts_what_it_left_out() {
    let scratch = harness::scratch("store-accounts");
    let base = scratch.0.clone();
    let mock = world(&base, |_, _| {});
    for n in 0..11 {
        Index::load(&mock)
            .unwrap()
            .record_login(&format!("Exile{n:02}"), &format!("u-{n}"), false, 1)
            .unwrap();
    }
    let listed = sole_json(&acq(&base, &["accounts", "--json"]));
    assert!(listed.is_object(), "{listed}");
    assert_eq!(listed["provider"], "mock", "{listed}");
    assert_eq!(listed["total"], 12, "{listed}");
    assert_eq!(listed["accounts"].as_array().map(Vec::len), Some(LISTED));
    assert_eq!(listed["left_out"], 2, "{listed}");
    let all = sole_json(&acq(&base, &["accounts", "--expand", "--json"]));
    assert_eq!(all["accounts"].as_array().map(Vec::len), Some(12), "{all}");
    let text = String::from_utf8_lossy(&acq(&base, &["accounts"]).stdout).to_string();
    assert!(
        text.ends_with("10 of 12 accounts listed: `acq accounts --expand` lists every one\n"),
        "{text}"
    );
    // C146: the time is written by a sign-in and by a token refresh's
    // persist alike, so an account whose last write was a refresh says
    // both writers
    let refreshed = harness::now() - 19 * 86_400;
    Index::load(&mock)
        .unwrap()
        .record_login("Exile00", "u-0", false, refreshed)
        .unwrap();
    let text = String::from_utf8_lossy(&acq(&base, &["accounts", "--expand"]).stdout).to_string();
    let row = text
        .lines()
        .find(|l| l.starts_with("Exile00 "))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        row.contains(" last sign-in or token refresh 19d ago "),
        "{row}"
    );
}

/// C237 (a person forgets an account), as the terminal says it, one golden
/// and none of the store's work, which the verbs' tests hold: over several
/// accounts the bare command prints a line that forgets each; an entry no
/// request can name is refused; neither starts a daemon. A forget names
/// the files that stand and the one the store never had, as text and as
/// `--json`, and the name asked again is refused. After the last one the
/// refusal says none is listed, which is true over the files that stand,
/// and how to sign in.
#[test]
fn accounts_forget_says_who_was_forgotten_and_which_files_stand() {
    let scratch = harness::scratch("forget");
    let base = scratch.0.clone();
    let mock = world(&base.join("store"), |_, _| {});
    let mut index = Index::load(&mock).unwrap();
    index
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    // an entry a build before ids wrote, which none writes now
    let path = acquisition_store::index::index_path(&mock);
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let old = json!({ "username": "Old#9", "last_login": 1, "persisted": false });
    doc["accounts"].as_array_mut().unwrap().push(old);
    std::fs::write(&path, doc.to_string()).unwrap();
    // the first's store has facts and no intent, the second's the reverse
    let facts = account_path(&mock, USER);
    let intent = acquisition_store::annotations_path(&mock, "u-bob");
    drop(acquisition_store::Annotations::open_for(&mock, "u-bob").unwrap());

    let mut t = harness::Transcript::new(&base);
    let forget = ["accounts", "forget"];
    let as_one = |name| ["--account", name, "accounts", "forget"];
    t.run(
        &forget,
        &[
            "3 accounts are known and one is to be picked",
            "  `acq --account 'Alice#1234' accounts forget`\n",
            "  `acq --account 'Bob#5678' accounts forget`\n",
        ],
    );
    t.run(&as_one("Old#9"), &["account Old#9 is not logged in"]);
    assert!(harness::no_daemon_appeared(&base), "a refusal started one");

    let (_daemon, _pid) = harness::start_daemon(&base);
    let out = t.run(
        &as_one(USER),
        &[
            "forgot Alice#1234 (keyring off, nothing cleared): no longer listed on this computer, and nothing it held was deleted\n",
            "\n  its items and their history: ",
            "  its prices: none in this store\n",
            "it is listed again, over these files, when it signs in again\n",
        ],
    );
    let named = format!(" history: {}\n", facts.display());
    assert!(harness::text(&out).contains(&named), "{out:?}");
    t.run(
        &as_one(USER),
        &["no account listed here is named `Alice#1234`"],
    );
    // the entry no forget can name taken out by hand, so Bob is the last
    let mut doc: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let listed = doc["accounts"].as_array_mut().unwrap();
    listed.retain(|entry| entry["username"] != "Old#9");
    std::fs::write(&path, doc.to_string()).unwrap();
    let args = [&["--json"][..], &as_one("Bob#5678")].concat();
    assert_eq!(
        sole_json(&harness::acq(&base, &args)),
        json!({
            "forgot": { "username": "Bob#5678", "uuid": "u-bob" },
            "keyring": "off",
            "kept": { "facts": null, "intent": intent },
        })
    );
    assert!(facts.exists() && intent.exists());
    t.run(&forget, &["Error: no account is listed in ", "`acq auth`"]);
    golden(file!(), "accounts_forget", &t);
}

/// The one test clock: two runs in one test read one instant, the
/// harness's, so a stored time's age is the same words in both and their
/// documents compare whole, never with the ages set aside. The time sits
/// 89 seconds before that instant, where one second more is `1m ago`.
#[test]
fn two_runs_in_one_test_say_one_age_and_their_documents_are_equal_whole() {
    let scratch = harness::scratch("store-one-clock");
    let base = scratch.0.clone();
    let mock = world(&base, |_, _| {});
    Index::load(&mock)
        .unwrap()
        .record_login(USER, UUID, false, harness::now() - 89)
        .unwrap();
    let first = sole_json(&acq(&base, &["accounts", "--json"]));
    let second = sole_json(&acq(&base, &["accounts", "--json"]));
    assert_eq!(first["accounts"][0]["last_login_age"], "89s ago", "{first}");
    assert_eq!(first, second);
}

/// C149, the CLI's pin: each `--json` answer listed here is one object, never a
/// bare array or a bare null, read in a world where each would have been one —
/// the store's lists empty, the job list live: `store characters`,
/// `store events` and its `--summary`, `jobs` (and `--all`), `accounts`,
/// `store refused`, each with the counts its text prints.
#[test]
fn c149_every_json_answer_the_step_wrapped_is_one_object() {
    let scratch = harness::scratch("store-c149");
    let base = scratch.0.clone();
    let (_daemon, _pid) = harness::start_daemon(&base);
    let _login = harness::login(&base, "alice");
    let answer = |args: &[&str]| -> Value {
        let out = harness::acq(&base, &[args, &["--json"]].concat());
        assert!(out.status.success(), "{args:?}: {out:?}");
        let doc = sole_json(&out);
        assert!(doc.is_object(), "{args:?}: {doc}");
        doc
    };
    let characters = answer(&["store", "characters"]);
    for key in [
        "characters",
        "fetched",
        "empty_bodies",
        "never_fetched",
        "items",
        "left_out",
    ] {
        assert!(characters[key].is_number(), "{key}: {characters}");
    }
    assert!(characters["rows"].is_array(), "{characters}");
    let events = answer(&["store", "events"]);
    assert_eq!(events["limit"], LISTED, "{events}");
    assert!(events["limit_reached"].is_boolean(), "{events}");
    let summary = answer(&["store", "events", "--summary"]);
    for key in ["events", "locations", "left_out"] {
        assert!(summary[key].is_number(), "{key}: {summary}");
    }
    assert!(summary["by_kind"].is_object(), "{summary}");
    for args in [&["jobs"][..], &["jobs", "--all"]] {
        let jobs = answer(args);
        assert_eq!(jobs["running"], true, "{jobs}");
        assert!(jobs["total"].is_number(), "{jobs}");
        assert!(jobs["by_state"]["done"].is_number(), "{jobs}");
        assert!(jobs["rows"].is_array(), "{jobs}");
    }
    let accounts = answer(&["accounts"]);
    assert_eq!(accounts["total"], 1, "{accounts}");
    let refused = answer(&["store", "refused"]);
    assert_eq!(
        refused,
        json!({ "limit": 10, "returned": 0, "total": 0, "rows": [] }),
        "{refused}"
    );
}

/// The place a document says it answers, a plan's and a page's where each
/// holds it.
fn place_said(doc: &Value) -> (String, String) {
    let at = [&doc["plan"], &doc["listing"], doc]
        .into_iter()
        .find(|at| at["realm"].is_string())
        .unwrap_or_else(|| panic!("no place said: {doc}"));
    let word = |key: &str| at[key].as_str().unwrap_or_default().to_string();
    (word("realm"), word("league"))
}

/// C236 (a request's places): over facts that hold one place, not pc
/// Standard, a bare verb answers the one held, as the same verb with that place named whole does. (A job's
/// is `characters_wire.rs`'s, which has a daemon.)
#[test]
fn c236_a_bare_verb_answers_the_place_the_store_holds() {
    use harness::seeded::{CAROL, HARDCORE, Seeded};
    let scratch = harness::scratch("split-places");
    let base = scratch.0.clone();
    Seeded::hardcore().write(&base, harness::now());
    let whole = ["--realm", "pc", "--league", HARDCORE];
    for args in [&["tabs"][..], &["price", "status"], &["shop", "render"]] {
        let answer = |at: &[&str], json: &[&str]| acq(&base, &[args, at, json].concat());
        let bare = answer(&[], &["--json"]);
        assert!(bare.status.success(), "{bare:?}");
        let doc = sole_json(&bare);
        assert_eq!(place_said(&doc), ("pc".into(), HARDCORE.into()), "{args:?}");
        assert_eq!(doc, sole_json(&answer(&whole, &["--json"])), "{args:?}");
        let text = |out: std::process::Output| String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            text(answer(&[], &[])),
            text(answer(&whole, &[])),
            "{args:?}"
        );
    }
    let bare = sole_json(&acq(&base, &["price", "--json"]));
    assert_eq!(place_said(&bare), ("pc".into(), HARDCORE.into()));

    // nothing held: a job on characters is refused with the
    // four realms, by the rule and before a daemon, which it may start
    let scratch = harness::scratch("no-places");
    let base = scratch.0.clone();
    Seeded::owner()
        .alone(CAROL)
        .write(&base.join("store"), harness::now());
    let refused = sole_json(&harness::acq(&base, &["characters", "--json"]));
    assert_eq!(refused["kind"], "refused", "{refused}");
    let offered: Vec<String> = refused["offers"]
        .as_array()
        .unwrap()
        .iter()
        .map(harness::offered_line)
        .collect();
    let realms = ["pc", "xbox", "sony", "poe2"];
    let each = realms.map(|r| format!("acq --account 'Carol#77' --json characters --realm {r}"));
    assert_eq!(offered, each, "{refused}");
    let status = sole_json(&harness::acq(&base, &["daemon", "status", "--json"]));
    assert_eq!(status["running"], json!(false), "{status}");
}

/// C235 (the unnamed place): each verb left without a place, over an
/// account that holds several beside two others, is refused with the
/// command of each, and each, run as printed, answers there as that
/// account with the filters and the budget the refused one carried. A
/// PoE2 league is no candidate of a verb on tabs.
#[test]
fn c235_each_place_a_bare_verb_is_offered_answers_there_as_it_was_asked() {
    use harness::seeded::{ALICE, Seeded};
    let scratch = harness::scratch("offered-places");
    let base = scratch.0.clone();
    // more prices on things held nowhere than a status lists unasked
    let mut owner = Seeded::owner();
    owner.add(&format!("as {ALICE}"));
    for n in 0..10 {
        owner.add(&format!(
            r#"price item/i-nowhere-{n} {{"version":1,"type":"skip"}}"#
        ));
    }
    owner.write(&base, harness::now());
    // what an offer that dropped one of the request's flags would not
    // answer: pc Standard holds other types, and four tabs of this one
    type Kept = fn(&Value) -> bool;
    fn unmatched(doc: &Value) -> Option<usize> {
        doc["rows"]["unmatched"].as_array().map(Vec::len)
    }
    let held = ["pc Hardcore", "pc Standard", "poe2 Standard"];
    let cases: [(&[&str], &[&str], Kept); 5] = [
        (
            &["tabs", "--type", "PremiumStash", "--limit", "1"],
            &held[..2],
            |doc| {
                doc["rows"].as_array().map(Vec::len) == Some(1)
                    && doc["selection"] == json!({ "type": "PremiumStash" })
            },
        ),
        (&["price"], &held, |doc| unmatched(doc) == Some(10)),
        (&["price", "status", "--expand"], &held, |doc| {
            unmatched(doc) > Some(10)
        }),
        (&["shop", "render", "--size", "2000"], &held, |doc| {
            doc["size"] == 2000
        }),
        (
            &["refresh", "--plan", "--max-requests", "3"],
            &held,
            |doc| doc["plan"]["budget"]["max_requests"] == 3,
        ),
    ];
    for (args, places, kept) in cases {
        let refused = [&["--account", ALICE], args, &["--json"]].concat();
        let refused = sole_json(&acq(&base, &refused));
        assert_eq!(refused["kind"], "several_places", "{args:?}: {refused}");
        let offers = refused["offers"].as_array().unwrap();
        let answered: Vec<String> = offers
            .iter()
            .map(|offer| {
                assert!(harness::offered_line(offer).contains("--account 'Alice#1234'"));
                let doc = harness::run_argv(&base, offer, &[]);
                assert!(kept(&doc), "{offer}: {doc}");
                let (realm, league) = place_said(&doc);
                format!("{realm} {league}")
            })
            .collect();
        assert_eq!(answered, places, "{args:?}: {refused}");
    }
}

/// The seeded world (`acquisition-client/tests/harness/seeded.rs`) read
/// through every leaf that answers from the store, with no daemon: each
/// is given its account, realm and league by name, exits 0, and answers
/// what the world holds — the three accounts, the realms and leagues, the
/// never-fetched tab, both prices, the saved search and the league held
/// nowhere; the hostile tab name and note come back as
/// written. A leaf that needs a daemon (a fetch, `auth check`, `dash`),
/// writes (a set, a clear, `store rebuild`) or reads nothing
/// the world wrote (`version`, `reference currency`, `jobs` and
/// `daemon status`, which read only a daemon's queue and rails) is not
/// read here.
#[test]
fn every_read_leaf_answers_over_the_seeded_world_with_no_daemon() {
    use harness::seeded::{
        ALICE, BOB, CAROL, HARDCORE, HOSTILE_ITEM, HOSTILE_NOTE, HOSTILE_TAB_NAME,
        NEVER_FETCHED_NAME, NEVER_FETCHED_TAB, POE2, PRICED_ITEM, PRICED_TAB, SAVED_ID, SAVED_NAME,
        SAVED_TEXT, STANDARD, Seeded,
    };
    let scratch = harness::scratch("seeded-reads");
    let base = scratch.0.clone();
    Seeded::owner().write(&base, harness::now());
    let pc = ["--realm", "pc"];
    let standard = ["--league", STANDARD];
    let as_ = |account: &'static str, leaf: &[&'static str]| -> Vec<&'static str> {
        [&["--account", account][..], leaf].concat()
    };
    let price_tab = format!("tab/{PRICED_TAB}");
    let price_item = format!("item/{PRICED_ITEM}");
    let reads: Vec<(Vec<&str>, Vec<&str>)> = vec![
        (vec!["accounts"], vec![ALICE, BOB, CAROL]),
        (
            vec!["auth", "status"],
            vec![ALICE, BOB, CAROL, "not persisted"],
        ),
        // names are redacted, a tab's name is kept
        (
            as_(ALICE, &["diagnose"]),
            vec!["responses 15 ", HOSTILE_TAB_NAME],
        ),
        (
            as_(ALICE, &["leagues", "--stored"]),
            vec![
                "Standard (pc",
                "Hardcore (pc",
                "Standard (poe2",
                "Settlers (pc, no start given, nothing on disk)",
            ],
        ),
        (
            [
                as_(ALICE, &["tabs"]),
                pc.to_vec(),
                standard.to_vec(),
                vec!["--never-fetched"],
            ]
            .concat(),
            vec![NEVER_FETCHED_NAME, NEVER_FETCHED_TAB, "never"],
        ),
        (
            [
                as_(ALICE, &["tabs"]),
                pc.to_vec(),
                vec!["--league", HARDCORE],
            ]
            .concat(),
            vec![HOSTILE_TAB_NAME],
        ),
        (
            [as_(BOB, &["tabs"]), pc.to_vec(), standard.to_vec()].concat(),
            vec!["Bobs"],
        ),
        (
            [as_(CAROL, &["tabs"]), pc.to_vec(), standard.to_vec()].concat(),
            vec!["no tabs known"],
        ),
        (
            [as_(ALICE, &["search"]), pc.to_vec(), vec!["rarity=unique"]].concat(),
            vec!["Kaom's Heart"],
        ),
        (
            [as_(
                ALICE,
                &["search", "--realm", POE2, "line(template:spirit)"],
            )]
            .concat(),
            vec!["poe2 · live"],
        ),
        (
            [as_(BOB, &["search"]), pc.to_vec()].concat(),
            vec!["3 matches"],
        ),
        (
            as_(ALICE, &["show", HOSTILE_ITEM]),
            vec![HOSTILE_TAB_NAME, HOSTILE_NOTE],
        ),
        (as_(ALICE, &["store", "status"]), vec!["tabs 9"]),
        (
            [
                as_(ALICE, &["store", "characters"]),
                pc.to_vec(),
                standard.to_vec(),
            ]
            .concat(),
            vec!["Exile"],
        ),
        (as_(ALICE, &["store", "events"]), vec!["events"]),
        (as_(ALICE, &["store", "refused"]), vec!["0 refused bodies"]),
        (as_(CAROL, &["store", "status"]), vec!["responses 1 "]),
        (
            [
                as_(ALICE, &["refresh", "--plan"]),
                pc.to_vec(),
                standard.to_vec(),
            ]
            .concat(),
            vec!["every tab; every character"],
        ),
        (
            [
                as_(ALICE, &["price", "status"]),
                pc.to_vec(),
                standard.to_vec(),
            ]
            .concat(),
            vec!["1 decided by hand"],
        ),
        (
            [
                as_(ALICE, &["price", "list"]),
                pc.to_vec(),
                standard.to_vec(),
            ]
            .concat(),
            vec![PRICED_ITEM, "3 chaos"],
        ),
        (
            [
                as_(ALICE, &["price", "show"]),
                pc.to_vec(),
                standard.to_vec(),
                vec![price_item.as_str()],
            ]
            .concat(),
            vec!["3 chaos"],
        ),
        (
            [
                as_(ALICE, &["price", "show"]),
                pc.to_vec(),
                standard.to_vec(),
                vec![price_tab.as_str()],
            ]
            .concat(),
            vec!["by hand: skip"],
        ),
        (vec!["saved", "list"], vec![SAVED_NAME, SAVED_ID]),
        (
            vec!["saved", "show", SAVED_ID],
            vec![SAVED_NAME, SAVED_TEXT],
        ),
        (
            [
                as_(ALICE, &["shop", "render"]),
                pc.to_vec(),
                standard.to_vec(),
            ]
            .concat(),
            vec!["1 item to post"],
        ),
    ];
    for (args, holds) in &reads {
        let out = acq(&base, args);
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success(),
            "acq {args:?}: {stdout}{}",
            String::from_utf8_lossy(&out.stderr)
        );
        for held in holds {
            assert!(
                stdout.contains(held),
                "acq {args:?} lacks `{held}`:\n{stdout}"
            );
        }
    }
    assert!(harness::no_daemon_appeared(&base));
}

/// The file at `path` with its `-wal` and `-shm`, each moved into `aside`.
fn move_aside(path: &Path, aside: &Path) {
    std::fs::create_dir_all(aside).unwrap();
    for file in acquisition_store::backup::sqlite_files(path) {
        if file.exists() {
            std::fs::rename(&file, aside.join(file.file_name().unwrap())).unwrap();
        }
    }
}

/// C240: an old sync policy, a readable one, a newer build's or one that
/// is no JSON, changes no answer. A world holding it answers each bare
/// read, a refresh's plan, its prices and a price written as the same
/// world with none does, and a backup and its restore, the counts of the
/// intent file's rows aside; and the row, in the file and in the one put
/// back, is as it was, byte for byte.
#[test]
fn c240_an_old_sync_policy_changes_no_answer_and_stays_as_it_was() {
    use harness::seeded::{ALICE_UUID, Seeded};
    type Row = (String, i64, i64, String);
    let row = |dir: &Path| -> Option<Row> {
        rusqlite::Connection::open(acquisition_store::annotations_path(dir, ALICE_UUID))
            .unwrap()
            .query_row(
                "SELECT value, revision, updated_at, written_via FROM annotations \
                 WHERE kind = 'sync-policy'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .ok()
    };
    // every answer over a world, the backup's removed and put back
    let answers = |base: &Path, mock: &Path| -> Vec<(String, Value)> {
        let mut said = Vec::new();
        let mut ask = |args: &[&str]| {
            let out = harness::offline_command(base, &[args, &["--json"]].concat())
                .current_dir(base)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
            let root = json!(base.display().to_string()).to_string();
            let doc = sole_json(&out).to_string();
            let doc = doc.replace(root.trim_matches('"'), "<base>");
            said.push((args.join(" "), serde_json::from_str(&doc).unwrap()));
        };
        ask(&["tabs"]);
        ask(&["store", "characters"]);
        ask(&["leagues", "--stored"]);
        ask(&["refresh", "--plan"]);
        ask(&["refresh", "tabs", "--older-than", "1h", "--plan"]);
        ask(&["price", "status", "--expand"]);
        ask(&["price", "list", "--expand"]);
        ask(&["shop", "render"]);
        ask(&["price", "set", "item/i-map", "exact", "2", "divine"]);
        ask(&["store", "backup", "backup"]);
        let intent = acquisition_store::annotations_path(mock, ALICE_UUID);
        move_aside(&intent, &base.join("aside"));
        ask(&["store", "restore", "backup"]);
        ask(&["price", "list", "--expand"]);
        said
    };
    let without = harness::scratch("old-policy-none");
    let mock = Seeded::home().no_policy().write(&without.0, harness::now());
    assert_eq!(row(&mock), None);
    let expected = answers(&without.0, &mock);
    for (n, value) in [None, Some("{\"version\":99}"), Some("{nope")]
        .into_iter()
        .enumerate()
    {
        let with = harness::scratch(&format!("old-policy-{n}"));
        let mock = Seeded::home().write(&with.0, harness::now());
        if let Some(value) = value {
            rusqlite::Connection::open(acquisition_store::annotations_path(&mock, ALICE_UUID))
                .unwrap()
                .execute(
                    "UPDATE annotations SET value = ?1 WHERE kind = 'sync-policy'",
                    [value],
                )
                .unwrap();
        }
        let before = row(&mock);
        assert!(before.is_some(), "the world holds an old policy");
        let said = answers(&with.0, &mock);
        for ((asked, said), (_, expected)) in said.iter().zip(&expected) {
            let mut said = said.clone();
            if let Some(kept) = said.pointer_mut("/manifest/intent") {
                let none = &expected["manifest"]["intent"];
                let rows = none["rows"].as_i64().unwrap();
                assert_eq!(
                    json!([kept["policy"], kept["rows"], kept["unreadable"]]),
                    json!([true, rows + 1, i64::from(value == Some("{nope"))]),
                    "{value:?}"
                );
                for count in ["policy", "rows", "unreadable"] {
                    kept[count] = none[count].clone();
                }
            }
            assert_eq!(&said, expected, "`acq {asked}` over {value:?}");
        }
        for kept in [&mock, &with.0.join("aside")] {
            assert_eq!(row(kept), before, "{value:?}: {}", kept.display());
        }
    }
}

/// C201 — the backup and restore texts, read from their documents (C53):
/// a backup says what it kept, counted, what no backup holds and the
/// command that puts it back, which runs as printed; a restore says what
/// it put back, counted, and each file left standing with the three files
/// to move aside; a lacking file beside its own `-wal` stands; and the two
/// refusals a person meets in words, a directory that exists and one that
/// holds no manifest.
#[test]
fn backup_and_restore_say_what_they_kept_put_back_and_left_standing() {
    use harness::seeded::{ALICE, ALICE_UUID, BOB, Seeded};
    let scratch = harness::scratch("backup-text");
    let base = scratch.0.clone();
    let mock = Seeded::owner().write(&base, harness::now());
    // the directories named relative to the world, where each command
    // runs, so the restore line a text prints reads the same in every shell
    let dir_word = "backup";
    let mut t = harness::Transcript::offline(&base).run_in_base();
    let out = t.run(
        &["--account", ALICE, "store", "backup", dir_word],
        &[
            "backed up Alice#1234 to backup: ",
            "its facts (",
            "item events",
            "and an old sync policy, which nothing reads",
            "the world's saved searches (1)",
            "a backup holds no login and no job queue",
            "it puts back what a store lacks: acq store restore --account 'Alice#1234' backup",
        ],
    );
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let restore_line = text
        .lines()
        .find_map(|l| l.strip_prefix("it puts back what a store lacks: "))
        .expect("the restore command")
        .to_string();
    t.run(
        &["--account", ALICE, "store", "backup", dir_word],
        &["backup exists", "name one that does not exist"],
    );
    let aside = base.join("aside");
    move_aside(&account_path(&mock, ALICE), &aside);
    move_aside(&acquisition_store::user_path(&mock), &aside);
    std::fs::write(
        acquisition_store::backup::sqlite_files(&acquisition_store::user_path(&mock))[1].clone(),
        b"",
    )
    .unwrap();
    t.run(
        &["--account", ALICE, "store", "restore", dir_word],
        &[
            "put back 1 of 3 files from the backup of Alice#1234",
            "its facts (",
            "left standing 2",
            "move each aside, its -wal and -shm with it where they stand",
            "its intent:",
            "user.db-wal",
        ],
    );
    std::fs::create_dir(base.join("interrupted")).unwrap();
    t.run(
        &["--account", ALICE, "store", "restore", "interrupted"],
        &["holds no manifest", "interrupted", "removed and made again"],
    );
    // a price whose stored value no longer parses is in the backup, so it
    // is counted, and said apart
    rusqlite::Connection::open(acquisition_store::annotations_path(&mock, ALICE_UUID))
        .unwrap()
        .execute(
            "UPDATE annotations SET value = '{' WHERE rowid = (SELECT rowid FROM annotations \
             WHERE kind = 'buyout' AND deleted_at IS NULL LIMIT 1)",
            [],
        )
        .unwrap();
    t.run(
        &["--account", ALICE, "store", "backup", "spoiled"],
        &["3 prices and an old sync policy, which nothing reads, 4 rows in all, 1 of them unreadable by this build"],
    );
    // a facts file a development build wrote, below the released format:
    // no backup is made of it, and the refusal says what a move costs and
    // that the moved file is the history's only copy
    let bobs = account_path(&mock, BOB);
    rusqlite::Connection::open(&bobs)
        .unwrap()
        .pragma_update(None, "user_version", 7)
        .unwrap();
    t.run(
        &["--account", BOB, "store", "backup", "below"],
        &[
            "a development build wrote it",
            "move it and its -wal and -shm files aside",
            "the next refresh fetches what the account holds now",
            "but not the history the file held",
            "the moved file is its only copy",
        ],
    );
    assert!(
        !base.join("below").exists(),
        "a failed backup left its directory"
    );
    golden(file!(), "backup_and_restore", &t);
    // the restore line runs as printed: the facts now stand, the rest too
    let ran = harness::offline_printed(&base, &restore_line)
        .current_dir(&base)
        .output()
        .expect("the printed restore");
    assert!(ran.status.success(), "{restore_line}: {ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stdout).starts_with("put back none of 3 files"),
        "{ran:?}"
    );
}

/// What a store's three files hold, as documents, read through their
/// read-only doors from wherever they stand (a store, or a backup's
/// directory): every item the facts hold, live and removed, with when it
/// was first and last seen, where, when it left and its body; every event,
/// with no limit and no window; every intent row and every saved search,
/// the unreadable named among them.
fn held_documents(facts: &Path, intent: &Path, user_dir: &Path) -> Value {
    use acquisition_store::corpus::{Membership, RealmScope};
    let store = Store::open_read_only(facts).unwrap();
    let items = store
        .read_corpus_of(RealmScope::All, Membership::All, |_, items| {
            Ok(items
                .map(|i| {
                    let i = i.unwrap();
                    json!([
                        i.id,
                        i.realm,
                        i.location_kind,
                        i.location_id,
                        i.first_seen,
                        i.last_seen,
                        i.removed_at,
                        i.body
                    ])
                })
                .collect::<Vec<_>>())
        })
        .unwrap();
    let events = serde_json::to_value(store.events_since(i64::MIN, usize::MAX).unwrap()).unwrap();
    let intent = serde_json::to_value(
        acquisition_store::Annotations::open_read_only_at(intent)
            .unwrap()
            .list(None, None)
            .unwrap(),
    )
    .unwrap();
    let saved = serde_json::to_value(
        acquisition_store::User::open_read_only_for(user_dir)
            .unwrap()
            .list(None, None)
            .unwrap()
            .list,
    )
    .unwrap();
    json!({ "items": items, "events": events, "intent": intent, "saved": saved })
}

/// The open apply job's id, and how many of its children are done and how
/// many still wait, from the daemon's list of every job.
fn apply_in_flight(base: &Path) -> Option<(u64, usize, usize)> {
    let out = harness::acq(base, &["--json", "jobs", "--all"]);
    assert!(out.status.success(), "{out:?}");
    let rows = sole_json(&out)["rows"].as_array().unwrap().clone();
    let apply = rows
        .iter()
        .filter(|r| r["kind"] == "apply" && r["state"] == "running")
        .filter_map(|r| r["id"].as_u64())
        .max()?;
    let of = |state: &str| {
        rows.iter()
            .filter(|r| r["parent"].as_u64() == Some(apply) && r["state"] == state)
            .count()
    };
    Some((apply, of("done"), of("waiting")))
}

/// C201, C193 — a store whose files are all gone, in a mock world with its
/// daemon. A backup is taken while a refresh ingests: the refresh's apply
/// is running with children landed and children waiting when the backup
/// starts, and still running when it ends (the mock's stash policy, 15
/// fetches in 10 s, holds the second refresh's later fetches). A restore
/// under the live daemon is refused, nothing written. Then the person's
/// sequence: log in, stop the daemon, a restore that puts back the saved
/// searches and names the two files the login made, the facts and the
/// intent (#480), as standing, those files moved aside, and the restore
/// again, which puts both back. The restored store's documents are then the backup's own, read
/// from its files: every item with its first-seen time, the removed items,
/// every event, the intent and the saved searches.
#[test]
fn a_store_whose_files_are_gone_is_logged_into_and_restored() {
    let scratch = harness::scratch("backup-mock");
    let base = scratch.0.clone();
    let daemon = harness::login(&base, "alice");
    let mock = base.join("store").join("mock");
    // the listing, the tabs and the substashes they name; the second refresh
    // fetches them all again, more than the stash policy's window admits
    let every = ["refresh", "tabs", "--pages"];
    let place = ["--realm", "pc", "--league", "Standard"];
    let fetched = harness::acq(&base, &[&every[..], &place].concat());
    assert!(fetched.status.success(), "{fetched:?}");
    let saved = harness::acq(
        &base,
        &["saved", "set", "--name", "uniques", "rarity=unique"],
    );
    assert!(saved.status.success(), "{saved:?}");
    let mut ingesting = harness::command(&base, &every)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("a refresh");
    let started = std::time::Instant::now();
    let (apply, before) = loop {
        if let Some((apply, done, waiting)) = apply_in_flight(&base)
            && done > 0
            && waiting > 0
        {
            break (apply, done);
        }
        assert!(
            started.elapsed() < std::time::Duration::from_secs(30),
            "the second refresh never had children landed and children waiting"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let dir = base.join("backup");
    let made = harness::acq(
        &base,
        &["--json", "store", "backup", &dir.display().to_string()],
    );
    assert!(made.status.success(), "{made:?}");
    let (still, after, waiting) =
        apply_in_flight(&base).expect("the refresh still running after the backup");
    assert_eq!(still, apply);
    assert!(
        waiting > 0 && after >= before,
        "{before} done before, {after} after, {waiting} waiting"
    );
    assert!(ingesting.wait().expect("the refresh").success());
    let manifest = sole_json(&made)["manifest"].clone();
    assert!(
        manifest["facts"]["items"].as_i64().unwrap() > 0,
        "{manifest}"
    );
    assert!(manifest["saved"].is_object(), "{manifest}");

    let restore = |base: &Path| {
        harness::acq(
            base,
            &["--json", "store", "restore", &dir.display().to_string()],
        )
    };
    let refused = restore(&base);
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    let doc = sole_json(&refused);
    assert_eq!(doc["kind"], "refused", "{doc}");
    assert!(
        doc["error"]
            .as_str()
            .unwrap()
            .contains("if a daemon is running, stop it with `acq daemon stop`"),
        "{doc}"
    );

    // the whole store gone: the three files and their logs
    let stopped = harness::acq(&base, &["daemon", "stop"]);
    assert!(stopped.status.success(), "{stopped:?}");
    drop(daemon);
    let gone = base.join("gone");
    let uuid = manifest["account"]["uuid"].as_str().unwrap().to_string();
    let name = manifest["account"]["name"].as_str().unwrap().to_string();
    let facts = account_path(&mock, &name);
    let intent = acquisition_store::annotations_path(&mock, &uuid);
    for file in [
        facts.clone(),
        intent.clone(),
        acquisition_store::user_path(&mock),
    ] {
        move_aside(&file, &gone);
    }
    // log in, stop the daemon: the login made both of the account's files
    let daemon = harness::login(&base, "alice");
    let stopped = harness::acq(&base, &["daemon", "stop"]);
    assert!(stopped.status.success(), "{stopped:?}");
    drop(daemon);
    assert!(facts.exists(), "the login made the facts file");
    assert!(intent.exists(), "the login made the intent file");
    let first = restore(&base);
    assert!(first.status.success(), "{first:?}");
    let first = sole_json(&first);
    // the files left standing are a person's to move, then the restore
    // is offered again
    assert!(
        first["next"]
            .as_str()
            .is_some_and(|next| next.contains("moves each file left standing aside")),
        "{first}"
    );
    let again = harness::offered_line(&first["offers"][0]);
    assert!(again.starts_with("acq store restore "), "{first}");
    assert_eq!(
        first["restored"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["file"].clone())
            .collect::<Vec<_>>(),
        [json!("saved")],
        "{first}"
    );
    let standing = first["standing"].as_array().unwrap();
    assert_eq!(standing.len(), 2, "{first}");
    for (stands, (file, path)) in standing
        .iter()
        .zip([("facts", &facts), ("intent", &intent)])
    {
        assert_eq!(stands["file"], file, "{first}");
        assert_eq!(
            stands["move_aside"],
            json!(
                acquisition_store::backup::standing(path)
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
            ),
            "{first}"
        );
        move_aside(path, &base.join("login"));
    }
    let second = restore(&base);
    assert!(second.status.success(), "{second:?}");
    let second = sole_json(&second);
    assert_eq!(
        second["restored"],
        json!([
            { "file": "facts", "path": facts.display().to_string() },
            { "file": "intent", "path": intent.display().to_string() },
        ]),
        "{second}"
    );

    // whole: the restored store's documents are the backup's own
    let restored = held_documents(&facts, &intent, &mock);
    let kept = held_documents(
        &dir.join(manifest["facts"]["file"].as_str().unwrap()),
        &dir.join(manifest["intent"]["file"].as_str().unwrap()),
        &dir,
    );
    assert!(
        !restored["events"].as_array().unwrap().is_empty(),
        "{restored}"
    );
    assert_eq!(restored, kept);
}

/// C156 — the restore command a backup prints runs as printed for every
/// directory the verb took, one whose name opens with a hyphen among them:
/// the options before `--` and the directory after it, as the terminal
/// reprints any command whose word opens so.
#[test]
fn a_backup_into_a_directory_opening_with_a_hyphen_prints_a_restore_that_runs() {
    use harness::seeded::{ALICE, Seeded};
    let scratch = harness::scratch("backup-hyphen");
    let base = scratch.0.clone();
    Seeded::owner().write(&base, harness::now());
    let made = harness::offline_command(
        &base,
        &["--account", ALICE, "store", "backup", "--", "-backup"],
    )
    .current_dir(&base)
    .output()
    .expect("acq");
    assert!(made.status.success(), "{made:?}");
    assert!(base.join("-backup").join("manifest.json").exists());
    let text = String::from_utf8_lossy(&made.stdout).into_owned();
    let line = text
        .lines()
        .find_map(|l| l.strip_prefix("it puts back what a store lacks: "))
        .expect("the restore command")
        .to_string();
    let ran = harness::offline_printed(&base, &line)
        .current_dir(&base)
        .output()
        .expect("the printed restore");
    assert!(ran.status.success(), "{line}: {ran:?}");
    assert!(
        String::from_utf8_lossy(&ran.stdout).starts_with("put back none of 3 files"),
        "{line}: {ran:?}"
    );
}

/// A Path of Exile 2 league as a terminal reads it: its stash tabs are
/// refused in one sentence, the league named or not, and the shop says
/// that nothing of it can be posted, an item priced by hand or none.
#[test]
fn a_poe2_league_has_no_stash_tabs_and_no_shop() {
    let scratch = harness::scratch("poe2-league");
    let base = scratch.0.clone();
    harness::seeded::Seeded::read("poe2").write(&base, harness::now());
    let mut t = harness::Transcript::offline(&base);
    let none = "GGG offers no stash tabs for Path of Exile 2, whose items are on its characters";
    let characters = "the characters of poe2 Standard (1 fetched character): acq store characters ";
    for args in [
        &["tabs", "--realm", "poe2", "--league", "Standard"][..],
        &["tabs", "--realm", "poe2"],
        &["tabs"],
    ] {
        let out = t.run(args, &[none, characters]);
        assert!(!out.status.success(), "{out:?}");
    }
    t.run(
        &["price", "show", "item/nope", "--league", "Standard"],
        &["the characters of poe2 Standard a character's"],
    );
    let unlisted = "the forum shop lists no Path of Exile 2 items, so nothing of poe2/Standard can be posted: ";
    let next = "` says what is on record";
    t.run(&["shop", "render"], &[unlisted, next]);
    t.run(&["price", "set", "item/cold", "exact", "3", "chaos"], &[]);
    t.run(
        &["shop", "render"],
        &[
            unlisted,
            "1 blocked (1 a realm the site does not list)",
            next,
        ],
    );
    t.run(
        &["shop", "render", "--league", "New"],
        &["so nothing of poe2/New can be posted: no items on record"],
    );
    golden(file!(), "a_poe2_league", &t);
}
