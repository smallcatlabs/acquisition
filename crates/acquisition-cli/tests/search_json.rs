//! Process-level pin of `acq search` and `acq show` (the crate's boundary,
//! `acquisition-search/src/lib.rs`, and the CLI's `--json`): the document
//! `--json` prints is the search crate's answer whole, the text is a function
//! of it (C53), a failure is structured on both paths (C11), a flag not built
//! is refused by its name, and every command an answer prints is one this
//! build runs. Facts are seeded through the store crate; no daemon runs —
//! `ACQ_NO_SPAWN=1` makes any contact an error.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};

use acquisition_search::answer::PLACE_ORDER_WORDS;
use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter, Index};
use serde_json::{Value, json};

use crate::harness;
use harness::seeded::{
    ALICE, ALICE_PC_STANDARD_ITEMS, ALICE_UUID, EARLY, EXPLICIT_LIFE_70, PC, POE2, STANDARD, Seeded,
};

use harness::{Transcript, golden, offline_acq as acq, offline_command as command, sole_json};

const USER: &str = ALICE;

fn text(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

/// The world these tests read, the seeded world's [`Seeded::home`]: Alice
/// alone in pc Standard. Beside the priced tabs and the character, two
/// fetched tabs and one never fetched: `kaom`, a unique whose name holds an
/// apostrophe, sockets `R-R-G B`; `r1` with 95 life; `r2` with 20 and 75;
/// `r3` whose implicit array is unread; `plain`, with no life line, so that
/// a route starting with the language's `-` is printed; `str`, strength.
/// Written at [`EARLY`], so that what a test records over it at an
/// instant of its own (40, 50 …) is the newer fetch.
fn written(base: &Path) -> PathBuf {
    Seeded::home().write(base, EARLY)
}

/// [`Seeded::home`] with a second realm, poe2's Standard: one ring in a
/// poe2 tab named as the pc one is, a ring there with two identical life
/// lines; and in pc's `t3` an item with more lines than a row shows.
fn two_realms() -> Seeded {
    Seeded::owner()
        .alone(USER)
        .scopes(&[(PC, STANDARD), (POE2, STANDARD)])
        .with_many_lines()
}

/// Under an all-realms scope a row says which realm its item is in, and a row
/// that shows part of what a term touched says how much it left out and where
/// the whole is.
#[test]
fn c96_c100_a_row_names_its_realm_under_all_and_says_what_it_left_out() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    two_realms().write(&base, EARLY);
    let shown = text(&acq(
        &base,
        &["search", "--realm", "all", "line(template:spirit)"],
    ));
    for needle in [
        "poe2 · Standard / Rings",
        "pc · Standard / Never",
        "2 more of term 0: acq show --account 'Alice#1234' many",
    ] {
        assert!(
            shown.contains(needle),
            "the text lacks `{needle}`:\n{shown}"
        );
    }
    // one realm in scope: the scope line has said it, and a row does not
    // repeat it; a fetch span's location names its realm on every scope
    let shown = text(&acq(
        &base,
        &["search", "--realm", "pc", "line(template:spirit)"],
    ));
    let row = shown
        .lines()
        .find(|l| l.starts_with("rows "))
        .unwrap_or_else(|| panic!("no rows line:\n{shown}"));
    assert!(row.contains(" · Standard / Never"), "{shown}");
    assert!(!row.contains("pc · Standard / Never"), "{shown}");
    let total = shown.lines().find(|l| l.starts_with("total ")).unwrap();
    assert!(total.contains(", pc · Standard / Never)"), "{shown}");
}

/// Every `acq …` a text prints, to the end of its line — but a hint that
/// names a flag this build refuses, which says so itself.
fn printed_commands(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| !line.contains("not built"))
        .filter_map(|line| line.find("acq ").map(|at| line[at..].trim().to_string()))
        .collect()
}

fn run_printed(base: &Path, command: &str) -> Output {
    harness::offline_printed(base, &command.replacen("acq ", "acq --json ", 1))
        .output()
        .unwrap()
}

/// C204 at a terminal: `--place` searches those places alone — a tab, and
/// a map tab whose item lies in its page — with matching items outside
/// them, and every command the answer prints, each route and the
/// continuation, runs as printed with the places it was printed from,
/// its scope theirs alone, and the sentences that say what a count
/// counts name the places; a word that is no place is refused before
/// the store is read.
#[test]
fn c204_a_search_of_places_prints_commands_that_keep_them() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let asked = [
        "--account",
        USER,
        "search",
        "--realm",
        "pc",
        "--place",
        "stash/Standard/t1",
        "--place",
        "stash/Standard/m1",
        "--routes",
        "--limit",
        "1",
        "ilvl>=1",
    ];
    let doc = sole_json(&acq(&base, &[&["--json"][..], &asked[..]].concat()));
    let places = json!([
        { "kind": "stash", "id": "t1", "league": STANDARD },
        { "kind": "stash", "id": "m1", "league": STANDARD },
    ]);
    assert_eq!(doc["scope"]["places"], places, "{doc}");
    let whole = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            USER,
            "search",
            "--realm",
            "pc",
            "ilvl>=1",
        ],
    ));
    let scoped = doc["total"]["matched"].as_u64().unwrap();
    assert!(scoped > 1, "a continuation: {doc}");
    assert!(
        whole["total"]["matched"].as_u64().unwrap() > scoped,
        "matching items outside the places: {whole}"
    );
    let shown = text(&acq(&base, &asked));
    assert!(
        shown.contains("searched in 2 places alone: tab t1 of Standard, tab m1 of Standard"),
        "{shown}"
    );
    // a count says what it counts (C146): the terms' denominator is the
    // places asked, and so is a never-fetched count's
    assert!(
        shown.contains(
            "each term counted alone over all live pc items in the 2 places asked, never over the matches"
        ),
        "{shown}"
    );
    let never = text(&acq(
        &base,
        &[
            "--account",
            USER,
            "search",
            "--realm",
            "pc",
            "--place",
            "stash/Standard/t3",
        ],
    ));
    assert!(
        never.contains(
            "never fetched: PremiumStash 1 of 1 (counted over the places asked and their pages, whatever the query asks"
        ),
        "{never}"
    );
    let commands = printed_commands(&shown);
    assert!(commands.iter().any(|c| c.contains("--next")), "{shown}");
    assert!(
        commands.iter().filter(|c| c.contains("--place")).count() > 1,
        "{shown}"
    );
    for command in commands {
        let ran = sole_json(&run_printed(&base, &command));
        assert_eq!(ran["scope"]["places"], places, "`{command}`: {ran}");
        assert_eq!(ran["scope"]["items"], doc["scope"]["items"], "`{command}`");
    }
    let refused = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            USER,
            "search",
            "--place",
            "t1",
            "ilvl>=1",
        ],
    ));
    assert_eq!(refused["kind"], "tree", "{refused}");
    assert!(
        refused["error"]
            .as_str()
            .unwrap()
            .contains("stash/<league>/<id>"),
        "{refused}"
    );
}

/// Rule 5 of the build plan, over everything and not only the routes: a
/// command the search prints — a route, where a cut block sends its
/// reader, what an error offers — runs as printed. With two accounts
/// known, which a command that drops its account does not survive.
#[test]
fn rule_5_every_command_printed_runs_with_a_second_account_known() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    two_realms().write(&base, EARLY);
    let mock = base.join("mock");
    let mut index = Index::load(&mock).unwrap();
    index.record_login("Bob#5678", "u-other", false, 2).unwrap();
    let mut other = FactsWriter::open(&account_path(&mock, "Bob#5678")).unwrap();
    other
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-other", "name": "Bob#5678" }),
            2,
        )
        .unwrap();
    drop(other);
    // the premise: with no account named, nothing runs
    assert!(!acq(&base, &["search", "--realm", "pc"]).status.success());

    let mut ran = 0;
    for query in [
        "line(template:spirit)",
        "line(template:life arg1>=90)",
        "is:corrupted",
        "linked(red>=2) sockets.blue>=1",
    ] {
        let shown = text(&acq(
            &base,
            &[
                "--account",
                USER,
                "search",
                "--realm",
                "all",
                query,
                "--routes",
            ],
        ));
        let commands = printed_commands(&shown);
        assert!(!commands.is_empty(), "{shown}");
        for command in commands {
            let out = run_printed(&base, &command);
            assert!(
                out.status.success(),
                "`{command}` was printed and does not run: {}",
                String::from_utf8_lossy(&out.stdout)
            );
            ran += 1;
        }
    }
    // an answer cut at its limit: the continuation it prints, and what a
    // continuation refused across a changed basis offers
    let shown = text(&acq(
        &base,
        &[
            "--account",
            USER,
            "search",
            "--realm",
            "all",
            "--limit",
            "2",
        ],
    ));
    let more: Vec<String> = printed_commands(&shown)
        .into_iter()
        .filter(|command| command.contains("--next"))
        .collect();
    assert_eq!(more.len(), 1, "{shown}");
    assert!(run_printed(&base, &more[0]).status.success(), "{}", more[0]);
    ran += 1;

    // what a zero answer offers, where the query starts with the
    // language's not and goes after `--`, the flags before it; and the
    // routes of an explained node's forced counts; the currency stacks are
    // unidentified, so a zero answer asks for a rare
    for args in [
        vec!["--routes", "--", "-is:identified rarity=rare"],
        vec![
            "--count",
            "tab",
            "--",
            "-is:identified -has:name rarity=rare",
        ],
        vec!["line(template:life arg1>=90)", "--explain", "0.1"],
    ] {
        let mut all = vec!["--account", USER, "search", "--realm", "pc"];
        all.extend(args);
        let shown = text(&acq(&base, &all));
        let commands = printed_commands(&shown);
        assert!(commands.len() >= 2, "{shown}");
        for command in commands {
            let out = run_printed(&base, &command);
            assert!(
                out.status.success(),
                "`{command}` was printed and does not run: {}",
                String::from_utf8_lossy(&out.stdout)
            );
            ran += 1;
        }
    }
    // an item shown: why its price, and the search that finds more like
    // it, which finds it; a name with an apostrophe is quoted for the shell
    for id in ["r2", "kaom"] {
        let shown = text(&acq(&base, &["--account", USER, "show", id]));
        let commands = printed_commands(&shown);
        let [why, more] = &commands[..] else {
            panic!("two commands: {shown}");
        };
        assert!(run_printed(&base, why).status.success(), "{why}");
        let found = sole_json(&run_printed(&base, more));
        assert_eq!(found["scope"]["account"]["selector"], USER, "{found}");
        let rows = found["rows"].as_array().unwrap();
        assert!(rows.iter().any(|row| row["id"] == id), "{more}: {found}");
        ran += 2;
    }
    // what `show` offers when the id is a tab's
    let refused = sole_json(&acq(&base, &["--account", USER, "--json", "show", "t1"]));
    for offered in refused["offers"].as_array().unwrap() {
        let offered = &offered["says"];
        let out = run_printed(&base, offered.as_str().unwrap());
        assert!(out.status.success(), "{offered}");
        ran += 1;
    }
    assert!(ran > 8, "{ran} commands ran");
}

/// The counts view at a terminal: `--count` spelled as its help spells it,
/// `line:` taking the rest of the list; the JSON is the crate's view whole; and
/// every route the text prints — a pattern that turns case back on, a name with
/// an apostrophe, a not after `--` — runs through a shell and returns exactly
/// the members counted.
#[test]
fn step_5_a_count_at_a_terminal_and_every_route_it_prints_returns_what_it_counted() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    // the tab never fetched, fetched: a fire line GGG spelled two ways
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let ring = |id: &str, line: &str| {
        json!({ "id": id, "name": "", "typeLine": "Ruby Ring", "baseType": "Ruby Ring", "rarity": "Magic",
                "frameTypeId": "Magic", "identified": true, "ilvl": 70, "x": 0, "y": 0, "explicitMods": [line] })
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t3".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": [
                ring("f1", "+10% to Fire Resistance"), ring("f2", "+12% to fire Resistance") ] } }),
            40,
        )
        .unwrap();
    drop(store);

    let count = "tab,name,line:life,~\"resist|^adds\"";
    let answer = sole_json(&acq(
        &base,
        &["--json", "search", "--count", count, "--sum", "ilvl"],
    ));
    let counts = &answer["view"]["counts"];
    let keys: Vec<&str> = counts["tables"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["tab", "name", "line:life", "line~resist|^adds"]);
    assert_eq!(answer["rows"], json!([]));
    // eight items at ilvl 84 and 70: 6 × 84 + 2 × 70; the currency stacks
    // carry no item level
    assert_eq!(counts["sum"]["value"], 644);
    // a sum of several values passes through the flag and the query whole:
    // each term counted alone, so 3 × 84 is six items' and 3 × 70 the rest
    let several = sole_json(&acq(
        &base,
        &[
            "--json",
            "search",
            "sum(ilvl, 2*ilvl)>=252",
            "--count",
            "tab",
            "--sum",
            "sum(ilvl, 2*ilvl)",
        ],
    ));
    assert_eq!(several["total"]["matched"], 6, "{several}");
    assert_eq!(
        several["view"]["counts"]["sum"]["value"],
        6 * 252,
        "{several}"
    );
    // every value the `--sort` and `--sum` help gives runs as printed:
    // read from the rendered help, each `…` span one shell argument — a
    // bare word, or a single-quoted one, both quotes present and none
    // inside — passed as the shell passes it
    let help = text(&acq(&base, &["search", "--help"]));
    for flag in ["--sort", "--sum"] {
        let entry = help
            .lines()
            .find(|line| line.trim_start().starts_with(&format!("{flag} <VALUE>")))
            .unwrap_or_else(|| panic!("{flag} in the help: {help}"));
        let values: Vec<&str> = entry
            .split('`')
            .skip(1)
            .step_by(2)
            .map(
                |span| match span.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
                    Some(inner) => {
                        assert!(!inner.contains('\''), "{flag}: one argument: {span}");
                        inner
                    }
                    None => {
                        assert!(
                            span.chars()
                                .all(|c| c.is_ascii_alphanumeric() || "._".contains(c)),
                            "{flag}: one argument: {span}"
                        );
                        span
                    }
                },
            )
            .collect();
        assert!(values.len() >= 5, "{flag}: {values:?}");
        for value in values {
            let argv = match flag {
                "--sort" => vec!["--json", "search", "--sort", value],
                _ => vec!["--json", "search", "--count", "tab", "--sum", value],
            };
            let out = acq(&base, &argv);
            assert!(out.status.success(), "{argv:?}: {}", text(&out));
        }
    }

    let shown = text(&acq(
        &base,
        &["search", "--count", count, "--sum", "ilvl", "--routes"],
    ));
    assert!(shown.contains("count   tab · 6 values"), "{shown}");
    assert!(
        shown.contains("sum     ilvl over every match: 644"),
        "{shown}"
    );
    // each route's heading says what it counted; the line after it is the
    // command, which must return that many
    let lines: Vec<&str> = shown.lines().collect();
    let mut ran = 0;
    for pair in lines.windows(2) {
        let Some(counted) = pair[0]
            .strip_suffix("), over the scope:")
            .and_then(|head| head.rsplit_once('('))
            .and_then(|(_, n)| n.parse::<u64>().ok())
        else {
            continue;
        };
        let command = pair[1].trim();
        let out = run_printed(&base, command);
        assert!(out.status.success(), "`{command}` does not run");
        assert_eq!(
            sole_json(&out)["total"]["matched"],
            counted,
            "`{command}` under `{}`",
            pair[0]
        );
        ran += 1;
    }
    assert!(ran >= 12, "{ran} routes ran:\n{shown}");
    // a not prints after a space inside its quotes, no `--` (C156); the
    // apostrophe as the platform's shell reads it
    let kaom = if cfg!(windows) {
        "'name=\"Kaom''s Heart\"'"
    } else {
        "'name=\"Kaom'\\''s Heart\"'"
    };
    for printed in [kaom, "(?-i)^", "' -has:name'"] {
        assert!(shown.contains(printed), "`{printed}` in:\n{shown}");
    }

    let crossed = text(&acq(&base, &["search", "--cross", "tab,rarity"]));
    assert!(
        crossed.contains("cross   tab × rarity · 7 cells"),
        "{crossed}"
    );
}

/// At the terminal: a quoted key is the text as written and a quote that never
/// closes is an error; the count that lists what a selector resolved to past
/// the listed is printed as a command and lists them; a count with no route
/// says why, in a crossed cell and beneath a vocabulary row.
#[test]
fn keys_are_parsed_strictly_and_text_says_why_a_count_has_no_route() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let stash = |id: &str| Endpoint::Stash {
        realm: "pc".into(),
        league: "Standard".into(),
        id: id.into(),
        sub: None,
    };
    // twelve ring bases, a rarity outside the list, a flag outside the list
    let mut items: Vec<Value> = (0..12)
        .map(|n| {
            json!({ "id": format!("b{n}"), "name": "", "typeLine": format!("Ring {}", "abcdefghijkl".chars().nth(n).unwrap()),
                "baseType": format!("Ring {}", "abcdefghijkl".chars().nth(n).unwrap()), "rarity": "Rare", "frameTypeId": "Rare",
                "identified": true, "ilvl": 84, "x": 0, "y": 0 })
        })
        .collect();
    items.push(json!({ "id": "relic", "name": "New", "typeLine": "Ring", "baseType": "Ring", "rarity": "Relic",
        "frameTypeId": "Relic", "identified": true, "ilvl": 84, "x": 0, "y": 0,
        "explicitMods": [{ "description": "+7 to maximum Life", "flags": { "Weird": true } }] }));
    store
        .record(
            &stash("t3"),
            &json!({}),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": items } }),
            50,
        )
        .unwrap();
    drop(store);

    // 2: a quote that never closes, an escape the language lacks
    for bad in ["line:\"Life", "line:\"Life\\q\"", "line:\"Life\\"] {
        let out = acq(&base, &["--json", "search", "--count", bad]);
        assert_eq!(out.status.code(), Some(1), "{bad:?}");
        assert_eq!(sole_json(&out)["kind"], "view", "{bad:?}");
    }
    // 2: quoted, a `~` is text and no pattern; unquoted, it is one
    let literal = sole_json(&acq(
        &base,
        &["--json", "search", "--count", "line:\"~Life\""],
    ));
    let table = &literal["view"]["counts"]["tables"][0];
    assert_eq!(
        (&table["key"], &table["values"]),
        (&json!("line:~Life"), &json!(0))
    );
    let pattern = sole_json(&acq(&base, &["--json", "search", "--count", "line:~Life"]));
    assert_eq!(pattern["view"]["counts"]["tables"][0]["values"], 1);

    // 3: the continuation printed is a command, and it lists every base
    let shown = text(&acq(&base, &["search", "base:ring rarity=unique"]));
    let continuation = shown
        .lines()
        .find(|l| l.contains(" more: acq "))
        .unwrap_or_else(|| panic!("no continuation in:\n{shown}"));
    let command = &continuation[continuation.find("acq ").unwrap()..];
    let listed = sole_json(&run_printed(&base, command));
    assert_eq!(
        listed["view"]["counts"]["tables"][0]["values"], 15,
        "{command}"
    );
    assert!(shown.contains("--count base"), "{shown}");

    // 6: a cell with no route says why, and so does a kind
    let crossed = text(&acq(
        &base,
        &["search", "--cross", "rarity,base", "--routes"],
    ));
    assert!(crossed.contains("Relic × Ring"), "{crossed}");
    assert!(
        crossed.contains("Relic: a value outside the closed list of `rarity`"),
        "{crossed}"
    );
    let vocabulary = text(&acq(&base, &["search", "id:relic", "--count", "line"]));
    assert!(
        vocabulary.contains("Weird: outside the closed list of a line's flags"),
        "{vocabulary}"
    );
}

/// A continuation whose key holds a comma, a quote or a backslash is printed in
/// the count list's own grammar and runs; a quoted text keeps its trailing
/// space through the binder.
#[test]
fn step_5_review_a_continuations_key_is_encoded_and_a_quoted_text_is_kept_whole() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    // twelve templates a pattern with a comma selects, each with a comma
    // and a backslash of its own
    let items: Vec<Value> = (0..12)
        .map(|n| {
            let k = "abcdefghijkl".chars().nth(n).unwrap();
            json!({ "id": format!("m{n}"), "name": "", "typeLine": "Ring", "baseType": "Ring", "rarity": "Rare",
                "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 0,
                "explicitMods": [format!("+1 to Marker {k}{k}, half \\ {k}")] })
        })
        .collect();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t3".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": items } }),
            50,
        )
        .unwrap();
    drop(store);
    let mut ran = 0;
    for query in [
        r#"line(template~"Marker [a-z]{1,2}")"#,
        r#"line(template:", half")"#,
        r#"line(template:"\\")"#,
    ] {
        let shown = text(&acq(&base, &["search", query]));
        let continuation = shown
            .lines()
            .find(|l| l.contains(" more: acq "))
            .unwrap_or_else(|| panic!("no continuation for `{query}` in:\n{shown}"));
        let command = &continuation[continuation.find("acq ").unwrap()..];
        let out = run_printed(&base, command);
        assert!(
            out.status.success(),
            "`{command}`: {}",
            String::from_utf8_lossy(&out.stdout)
        );
        let listed = sole_json(&out);
        assert_eq!(
            listed["view"]["counts"]["tables"][0]["values"], 12,
            "`{command}`"
        );
        ran += 1;
    }
    assert_eq!(ran, 3);
    // a quoted text's trailing space is the text's: nothing ends in `Life `
    let kept = sole_json(&acq(
        &base,
        &["--json", "search", "--count", "line:\"Life \""],
    ));
    let table = &kept["view"]["counts"]["tables"][0];
    assert_eq!(
        (&table["key"], &table["values"]),
        (&json!("line:Life "), &json!(0))
    );
}

const LIFE: &str = r##""+# to maximum Life">=90"##;

/// Values on rows at a terminal: the values a query compares are on each row,
/// and the rows stand as they lie in their place, said so; `--value` names the
/// values, in order, a sort outside them joining them; `--sort none` names
/// that order, and `--desc` beside it is refused.
#[test]
fn values_on_rows_at_a_terminal() {
    let scratch = harness::scratch("search-values");
    let base = scratch.0.clone();
    written(&base);
    let out = acq(&base, &["--json", "search", "--realm", "pc", LIFE]);
    let a = sole_json(&out);
    let rows = &a["view"]["rows"];
    assert!(rows.get("sort").is_none(), "{rows}");
    assert_eq!(
        rows["values"],
        json!(["line(\"# to maximum Life\").arg1"]),
        "{rows}"
    );
    let mut t = Transcript::offline(&base);
    t.run(
        &["search", "--realm", "pc", LIFE, "--limit", "1"],
        &[&format!("{PLACE_ORDER_WORDS} (no sort asked)")],
    );
    // every row shown: the order said still
    t.run(
        &["search", "--realm", "pc", &format!("{LIFE} ilvl>=1")],
        &[&format!(
            "order   rows 1–2 of 2 shown, {PLACE_ORDER_WORDS} (no sort asked)"
        )],
    );
    // the query's values past the twelve a row carries, counted
    let twelve: Vec<String> = ('a'..='l')
        .map(|word| format!("sum(\"# to maximum {word}\")>=0"))
        .collect();
    t.run(
        &["search", "--realm", "pc", &format!("ilvl>=1 or ({})", twelve.join(" "))],
        &["1 more value the query compares is not carried: a row carries at most 12, the sort among them"],
    );
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            LIFE,
            "--value",
            "ilvl",
            "--value",
            "sum(\"+# to maximum Life\")",
            "--sort",
            "stack",
        ],
        &["sorts last: no satisfying occurrence (stack)", "ilvl 84"],
    );
    t.run(
        &[
            "search", "--realm", "pc", LIFE, "--sort", "none", "--limit", "1",
        ],
        &[&format!("{PLACE_ORDER_WORDS}, as asked")],
    );
    // `--sort`'s help says that order in the same words
    let help = text(&acq(&base, &["search", "--help"]));
    assert!(help.contains(PLACE_ORDER_WORDS), "{help}");
    t.run(
        &["search", "--realm", "pc", LIFE, "--sort", "none", "--desc"],
        &["`desc` puts a value's largest first"],
    );
    // a currency tab, its ids against its cells: its items as they lie,
    // each stack's count the value `stack`, and the gear row's rarity
    currency_tab(&base);
    t.run(
        &["search", "--realm", "pc", "tab:Currency"],
        &[
            "Chaos Orb · Standard / Currency · x 0, y 0",
            "stack 40",
            "Exalted Orb · Standard / Currency · x 1, y 0",
            "Pyre Coil Two-Stone Ring · rare · Standard / Currency · x 0, y 1",
        ],
    );
    golden(file!(), "values_on_rows", &t);
}

/// A currency tab beside the seeded ones, its ids against its cells: a
/// stack of chaos at the first cell, exalts beside it, and a rare ring on
/// the row below.
fn currency_tab(base: &Path) {
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let mut record = |ep: Endpoint, body: Value, at: i64| {
        store
            .record(
                &ep,
                &json!({ "realm": "pc", "league": "Standard" }),
                200,
                &body,
                at,
            )
            .unwrap();
    };
    record(
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        json!({ "stashes": [
            { "id": "t1", "name": "Rings", "type": "PremiumStash" },
            { "id": "t2", "name": "Dump", "type": "PremiumStash" },
            { "id": "t3", "name": "Never", "type": "PremiumStash" },
            { "id": "c1", "name": "Currency", "type": "CurrencyStash" } ] }),
        70,
    );
    let orb = |id: &str, base: &str, stack: i64, x: i64| {
        json!({ "id": id, "name": "", "typeLine": base, "baseType": base, "frameTypeId": "Currency",
                "identified": true, "ilvl": 0, "stackSize": stack, "x": x, "y": 0 })
    };
    record(
        Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "c1".into(),
            sub: None,
        },
        json!({ "stash": { "id": "c1", "name": "Currency", "type": "CurrencyStash", "items": [
            json!({ "id": "c-a", "name": "Pyre Coil", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring",
                    "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 1 }),
            orb("c-b", "Exalted Orb", 3, 1),
            orb("c-z", "Chaos Orb", 40, 0),
        ] } }),
        71,
    );
}

#[test]
fn c53_search_json_is_the_answer_whole_and_the_text_is_a_function_of_it() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let out = acq(
        &base,
        &[
            "--json",
            "search",
            "--realm",
            "pc",
            LIFE,
            "--sort",
            "line(\"+# to maximum Life\").arg1",
            "--desc",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let a = sole_json(&out);
    assert_eq!(a["query"]["text"], "line(\"# to maximum Life\" arg1>=90)");
    assert!(a["query"]["tree"].is_object());
    assert_eq!(
        a["scope"]["account"],
        json!({ "uuid": ALICE_UUID, "name": USER, "selector": USER })
    );
    assert_eq!(
        (&a["scope"]["items"], &a["scope"]["never_fetched"]),
        (&json!(ALICE_PC_STANDARD_ITEMS), &json!(1))
    );
    let term = &a["terms"][0];
    // kaom and r1; r2 holds 20 and 75; r3's 40 sits beside an unread array;
    // `plain`, `str` and the four currency stacks carry no life line
    assert_eq!(
        (
            &term["matched"]["count"],
            &term["failed"]["count"],
            &term["lacked"]["count"],
            &term["undecided"]["count"],
            &term["together"]["count"]
        ),
        (&json!(2), &json!(1), &json!(6), &json!(1), &json!(1))
    );
    let ids: Vec<&str> = a["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["kaom", "r1"]);
    assert_eq!(a["total"]["undecided_reasons"][0]["example"]["id"], "r3");

    // the text says what the JSON says: every block, every nonzero count,
    // every id, the basis's digests among them
    let mut t = Transcript::offline(&base);
    let shown = text(&t.run(
        &["search", "--realm", "pc", LIFE, "--routes"],
        &["2 matched · 1 failed · 6 lacked · 1 undecided · 1 reaches 90 only together"],
    ));
    assert!(
        harness::normalise(&shown, &base).contains(
            "\ntotal   2 matches (the oldest fetch <age> ago, pc · Standard / Rings; the newest <age> ago, pc · Standard / Dump) · 1 undecided\n"
        ),
        "{shown}"
    );
    for digest in [&a["basis"]["store"], &a["basis"]["build"]] {
        assert!(
            shown.contains(digest.as_str().unwrap()),
            "{digest}: {shown}"
        );
    }
    // a route read back with the count it was printed with, which has
    // moved: the answer says what the route said
    let route = base.join("route.json");
    std::fs::write(
        &route,
        json!({ "count": 99, "denominator": "scope", "request": {
            "scope": { "account": USER, "realm": "pc" },
            "query": { "text": "rarity=rare" },
            "view": { "rows": {} } } })
        .to_string(),
    )
    .unwrap();
    t.run(
        &["search", "--request", route.to_str().unwrap()],
        &["then    99 matches where this route was printed"],
    );
    golden(file!(), "answer_with_routes", &t);

    // the route property at a terminal: every command the answer
    // prints runs, and returns as many as it counted
    let mut routed = 0;
    let lines: Vec<&str> = shown.lines().collect();
    for (i, line) in lines.iter().enumerate() {
        let Some(command) = line.trim().strip_prefix("acq ") else {
            continue;
        };
        let counted: u64 = lines[i - 1]
            .split(['(', ')'])
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let out = harness::offline_printed(&base, &format!("acq --json {command}"))
            .output()
            .unwrap();
        assert_eq!(sole_json(&out)["total"]["matched"], counted, "{command}");
        routed += 1;
    }
    assert_eq!(
        routed, 6,
        "matched, failed, lacked, undecided, together, and the root's undecided:\n{shown}"
    );
    // the lacked route starts with the language's not, which a terminal
    // reads as a flag: it is printed after a space inside its quotes, no
    // `--` (C156), and it ran above
    assert!(
        shown.contains(r##"--realm pc ' -line("# to maximum Life")'"##),
        "{shown}"
    );
}

/// The text at a terminal (`tests/seat_faults.rs` holds the JSON): a row
/// says what it sorts by, a partial id is said to find nothing because an
/// id is whole, the terms header under every realm says so, and a closed
/// set's refusal is near names and not the list.
#[test]
fn first_seat_the_text_says_what_sorted_what_an_id_is_and_of_every_realm() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    two_realms().write(&base, EARLY);
    let mut t = Transcript::offline(&base);
    t.run(
        &["search", "--realm", "all", "is:corrupted"],
        &["over all live items of every realm in all leagues"],
    );
    t.run(
        &[
            "search", "--realm", "pc", "--sort", "ilvl", "--desc", "--limit", "1",
        ],
        &["sorts by ilvl 84"],
    );
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "rarity=rare",
            "--sort",
            "line(\"# to maximum Life\").arg1",
            "--desc",
            "--limit",
            "1",
        ],
        &["sorts by line(\"# to maximum Life\").arg1 95 · +95 to maximum Life (explicit)"],
    );
    // a line the sort and a term both show is printed once, with another
    // term's evidence between them
    let shown = text(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            "class:ring \"# to maximum Life\">=90",
            "--sort",
            "line(\"# to maximum Life\").arg1",
            "--desc",
            "--limit",
            "1",
        ],
    ));
    assert!(shown.contains("class Rings"), "{shown}");
    assert_eq!(
        shown.matches("+95 to maximum Life (explicit)").count(),
        1,
        "{shown}"
    );
    // two identical lines are two, whatever an earlier part of the row showed —
    // a sum of 40 shows 10, 20 and 10
    let shown = text(&acq(
        &base,
        &[
            "search",
            "--realm",
            "poe2",
            "sum(\"# to maximum Life\")>=40",
            "--sort",
            "sum(\"# to maximum Life\")",
        ],
    ));
    assert!(
        shown.contains("sorts by sum(line(\"# to maximum Life\").arg1) 40"),
        "{shown}"
    );
    assert_eq!(
        shown.matches("+10 to maximum Life (explicit)").count(),
        2,
        "{shown}"
    );
    assert_eq!(
        shown.matches("+20 to maximum Life (explicit)").count(),
        1,
        "{shown}"
    );
    // a sort that shows one of the two identical lines hides neither from a
    // later total, and the terms' order changes no count
    let counts = |query: &str, sort: &str| -> (usize, usize) {
        let shown = text(&acq(
            &base,
            &["search", "--realm", "poe2", query, "--sort", sort],
        ));
        assert!(shown.contains("id twin"), "{shown}");
        (
            shown.matches("+10 to maximum Life (explicit)").count(),
            shown.matches("+20 to maximum Life (explicit)").count(),
        )
    };
    let one_of_the_twins = "line(\"# to maximum Life\" arg1<=10).arg1";
    assert_eq!(
        counts("sum(\"# to maximum Life\")>=40", one_of_the_twins),
        (2, 1)
    );
    assert_eq!(
        counts(
            "sum(\"# to maximum Life\")>=40 \"# to maximum Life\"",
            one_of_the_twins
        ),
        (2, 1)
    );
    assert_eq!(
        counts(
            "\"# to maximum Life\" sum(\"# to maximum Life\")>=40",
            one_of_the_twins
        ),
        (2, 1)
    );
    // a row that sorts last names what it was sorted by — r3's implicit array
    // is unread, so its 40 is no largest, and `plain` has no life line at all
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "rarity=rare",
            "--sort",
            "line(\"# to maximum Life\").arg1",
        ],
        &[
            "sorts last: incomplete at 40 (line(\"# to maximum Life\").arg1)",
            "sorts last: no satisfying occurrence (line(\"# to maximum Life\").arg1)",
        ],
    );
    t.run(
        &["search", "--realm", "pc", "id:r"],
        &["an id is matched whole"],
    );
    let out = t.run(
        &["search", "--realm", "pc", "class:staff"],
        &["near it", "class=Staves"],
    );
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(!err.contains("Abyss Jewels"), "{err}");
    // a row that leaves out what its sort and its term touched past what
    // it shows says how much, each with the command that shows the item
    // whole
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "line(template:spirit)",
            "--sort",
            "sum(line(template:spirit).arg1)",
        ],
        &[
            " more sorted: acq show --account 'Alice#1234' many",
            " more of term 0: acq show --account 'Alice#1234' many",
        ],
    );
    // carrying the item, the row prints it whole and says no "more"
    let whole = text(&t.run(
        &[
            "search",
            "--realm",
            "pc",
            "line(template:spirit)",
            "--sort",
            "sum(line(template:spirit).arg1)",
            "--fields",
            "item",
        ],
        &["+8 to Spirit"],
    ));
    assert!(!whole.contains(" more "), "{whole}");
    golden(file!(), "first_seat_sort_lines_and_ids", &t);
}

#[test]
fn c11_a_failure_is_structured_and_a_later_steps_flag_is_refused_by_name() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    for (args, kind) in [
        (vec!["search", "rare"], "bare_word"),
        (vec!["search", "class:staff"], "unknown_value"),
        (vec!["search", "--fields", "name"], "unknown_name"),
        (vec!["search", "--rebind"], "not_built"),
        (vec!["search", "--fields", ","], "unknown_name"),
        (
            vec!["search", "--count", "tab", "--fields", ""],
            "unknown_name",
        ),
        (vec!["search", "--count", "tab", "--fields", "item"], "view"),
        (vec!["search", "--count", "rarty"], "unknown_name"),
        (vec!["search", "--sum", "stack"], "view"),
        (vec!["search", "--count", "tab", "--sort", "ilvl"], "view"),
        (
            vec!["search", "--count", "tab", "--cross", "tab,league"],
            "view",
        ),
        (vec!["search", "--realm", "ps4"], "realm_unknown"),
        (vec!["search", "--sort", "typeline"], "operator_mismatch"),
        (vec!["search", "--describe", "clas"], "unknown_name"),
        // a query the binder refuses is that error
        (vec!["show", "r1", "--against", "rare"], "bare_word"),
        (vec!["show", "r1", "--basis", "x"], "not_built"),
        (vec!["show", "t1"], "not_an_item"),
        (
            vec!["search", "rarity=rare", "--explain", "0", "--count", "tab"],
            "view",
        ),
        (
            vec!["search", "rarity=rare", "--explain", "0", "--sort", "ilvl"],
            "view",
        ),
        (
            vec!["search", "rarity=rare", "--explain", "1"],
            "no_such_path",
        ),
        // a continuation is whole, and a token is one
        (vec!["search", "--explain", "0", "--next", "x"], "view"),
        (vec!["search", "rarity=rare", "--next", "x"], "view"),
        (vec!["search", "--next", "x"], "token"),
        (vec!["search", "--request", "-", "--limit", "3"], "view"),
        (vec!["search", "--request", "-", "--realm", "pc"], "view"),
        (vec!["search", "--request", "-", "--describe"], "view"),
        (vec!["search", "--next", "x", "--describe"], "view"),
        (vec!["search", "--print-request", "--describe"], "view"),
        (vec!["search", "--context", "nowhere"], "view"),
        (vec!["search", "rare", "--context", "corpus"], "bare_word"),
    ] {
        let mut with_json = vec!["--json"];
        with_json.extend(&args);
        let out = acq(&base, &with_json);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let failure = sole_json(&out);
        assert_eq!(failure["kind"], kind, "{args:?}: {failure}");
        assert!(failure["error"].is_string());
        let out = acq(&base, &args);
        assert_eq!(out.status.code(), Some(1));
        assert!(
            out.stdout.is_empty() && String::from_utf8_lossy(&out.stderr).starts_with("Error: "),
            "{args:?}"
        );
    }
    let bare = sole_json(&acq(&base, &["--json", "search", "rare"]));
    assert_eq!(
        bare["readings"],
        json!([
            "rarity=rare",
            "name:rare",
            "\"rare\"",
            "line(template:rare)"
        ])
    );
}

/// The command runs on a stack of its own (`COMMAND_STACK`, `main.rs`), so
/// it answers whatever the program's first thread was given: here half a
/// megabyte, half of what a Windows program starts with and less than the
/// frame of the function that builds the command tree, unoptimised. A
/// refusal under `--json` is the deepest path, the tree built again
/// beneath the verb that refuses.
#[cfg(unix)]
#[test]
fn a_refusal_is_answered_on_a_first_thread_with_half_a_megabyte_of_stack() {
    let scratch = harness::scratch("search-stack");
    let base = scratch.0.clone();
    written(&base);
    let out = harness::offline_command_on_stack(&base, &["--json", "search", "rare"], 512)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{out:?}: the refusal, and no end by a signal"
    );
    assert_eq!(sole_json(&out)["kind"], "bare_word");
}

/// At a terminal, one `--json` smoke for each of the three flags, and the text
/// a function of it (C53): `--explain`, `--context corpus`, `show --against`,
/// and a zero answer's offers printed as the commands they are.
#[test]
fn step_10_explain_context_and_against_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);

    // kaom and r1 reach 90; r2 holds 20 and 75; r3's 40 sits beside an
    // unread array; `plain` has no life line. The bound forced true asks
    // the line alone: kaom, r1, r2 and r3, whose 40 is then a witness
    let out = acq(
        &base,
        &[
            "--json",
            "search",
            "--realm",
            "pc",
            LIFE,
            "--explain",
            "0.1",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let a = sole_json(&out);
    let explain = &a["view"]["explain"];
    assert_eq!(
        (&explain["path"], &explain["node"]),
        (&json!("0.1"), &json!("arg1>=90"))
    );
    assert_eq!(explain["given"], json!({ "matched": 2, "undecided": 1 }));
    assert_eq!(
        explain["forced_true"]["query"]["text"],
        "line(\"# to maximum Life\" true())"
    );
    assert_eq!(
        (
            &explain["forced_true"]["matched"]["count"],
            &explain["forced_true"]["undecided"]["count"]
        ),
        (&json!(4), &json!(0))
    );
    assert_eq!(
        (
            &explain["forced_false"]["matched"]["count"],
            &explain["forced_false"]["undecided"]["count"]
        ),
        (&json!(0), &json!(0))
    );
    assert_eq!(a["rows"], json!([]));
    let mut t = Transcript::offline(&base);
    let shown = text(&t.run(
        &["search", "--realm", "pc", LIFE, "--explain", "0.1"],
        &[
            "as given      2 matches · 1 undecided",
            "forced true   4 matches",
        ],
    ));
    assert!(!shown.contains("rows    "), "{shown}");

    // the corpus context: the empty query, and the typed one set aside
    let out = acq(
        &base,
        &[
            "--json",
            "search",
            "--realm",
            "pc",
            LIFE,
            "--context",
            "corpus",
            "--count",
            "rarity",
        ],
    );
    assert!(out.status.success());
    let a = sole_json(&out);
    assert_eq!(a["query"]["text"], "");
    assert_eq!(
        a["set_aside"]["text"],
        "line(\"# to maximum Life\" arg1>=90)"
    );
    assert_eq!(a["total"]["matched"], ALICE_PC_STANDARD_ITEMS);
    assert_eq!(a["view"]["counts"]["tables"][0]["key"], "rarity");
    t.run(
        &["search", "--realm", "pc", LIFE, "--context", "corpus"],
        &["aside   line(\"# to maximum Life\" arg1>=90) — set aside under --context corpus, counted nowhere"],
    );
    // `matches` is what every answer is
    let plain = sole_json(&acq(&base, &["--json", "search", "--realm", "pc", LIFE]));
    let matches = sole_json(&acq(
        &base,
        &[
            "--json",
            "search",
            "--realm",
            "pc",
            LIFE,
            "--context",
            "matches",
        ],
    ));
    assert_eq!(plain, matches);

    // the why-not: r2 holds 20 and 75, neither reaching 90
    let out = acq(&base, &["--json", "show", "r2", "--against", LIFE]);
    assert!(out.status.success());
    let shown = sole_json(&out);
    assert_eq!(shown["item"]["facts"]["id"], "r2");
    let against = &shown["against"];
    assert_eq!(
        against["query"]["text"],
        "line(\"# to maximum Life\" arg1>=90)"
    );
    assert_eq!(against["outcome"], "no_match");
    assert_eq!(against["nodes"][0]["outcome"], "failed");
    assert_eq!(against["nodes"][0]["shows"].as_array().unwrap().len(), 2);
    t.run(
        &["show", "r2", "--against", LIFE],
        &["0    line(\"# to maximum Life\" arg1>=90)  failed"],
    );
    // an undecided item says why
    t.run(
        &["show", "r3", "--against", LIFE],
        &["implicit lines unread"],
    );

    // a zero answer prints its offers as commands: explain of each part,
    // fewest matched first, then the corpus
    let shown = text(&t.run(
        &["search", "--realm", "pc", "rarity=rare rarity=unique"],
        &["--limit 10 --context corpus"],
    ));
    // past ten parts, the rest of the offers to explain counted
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            "ilvl>=1 ilvl>=2 ilvl>=3 ilvl>=4 ilvl>=5 ilvl>=6 ilvl>=7 ilvl>=8 ilvl>=9 ilvl>=10 ilvl>=99",
        ],
        &["1 part more: --explain <path>, a part's path as the terms block numbers it"],
    );
    golden(file!(), "explain_aside_and_against", &t);
    let commands = printed_commands(&shown);
    let offered: Vec<&String> = commands
        .iter()
        .filter(|c| c.contains("--explain") || c.contains("--context"))
        .collect();
    assert_eq!(
        offered,
        [
            "acq search --account 'Alice#1234' --realm pc 'rarity=rare rarity=unique' --explain 1",
            "acq search --account 'Alice#1234' --realm pc 'rarity=rare rarity=unique' --explain 0",
            "acq search --account 'Alice#1234' --realm pc 'rarity=rare rarity=unique' --limit 10 --context corpus",
        ],
        "{shown}"
    );
    assert!(!shown.contains("not built: --explain"), "{shown}");
    for command in offered {
        let out = run_printed(&base, command);
        assert!(out.status.success(), "{command}");
    }
}

/// A name with an apostrophe, from stdin, and the route
/// that carries it printed so that a shell reads it back.
#[test]
fn a_query_with_an_apostrophe_is_read_from_stdin_and_routed_shell_quoted() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut child = command(&base, &["--json", "search", "--query-file", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"name=\"Kaom's Heart\"\n")
        .unwrap();
    let a = sole_json(&child.wait_with_output().unwrap());
    assert_eq!(a["rows"][0]["id"], "kaom");
    // `/dev/stdin` names the empty stdin on Unix; Windows has no such path.
    #[cfg(unix)]
    {
        let shown = text(&acq(
            &base,
            &["search", "--query-file", "/dev/stdin", "--routes"],
        ));
        let total = format!("total   {ALICE_PC_STANDARD_ITEMS} matches");
        assert!(shown.contains(&total), "{shown}");
    }
    let shown = {
        let mut child = command(&base, &["search", "--query-file", "-", "--routes"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"name=\"Kaom's Heart\"")
            .unwrap();
        text(&child.wait_with_output().unwrap())
    };
    // a quote inside is the declared shell's (C156): POSIX `'\''`, or
    // PowerShell's doubled quote on Windows
    let quote = if cfg!(windows) { "''" } else { r"'\''" };
    assert!(
        shown.contains(&format!(
            r#"acq search --account 'Alice#1234' --realm pc 'name="Kaom{quote}s Heart"'"#
        )),
        "{shown}"
    );

    // Under Git Bash (MSYSTEM set, C156) the route is quoted for a POSIX
    // shell on every platform, and `sh` runs it as printed to the one
    // item: PowerShell's doubled quote there would read `Kaoms Heart`.
    let shown = {
        let mut child = command(&base, &["search", "--query-file", "-", "--routes"])
            .env("MSYSTEM", "MINGW64")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"name=\"Kaom's Heart\"")
            .unwrap();
        text(&child.wait_with_output().unwrap())
    };
    let route = r#"acq search --account 'Alice#1234' --realm pc 'name="Kaom'\''s Heart"'"#;
    assert!(shown.contains(route), "{shown}");
    let out = harness::offline_printed_in_sh(&base, &route.replacen("acq ", "acq --json ", 1))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["rows"][0]["id"], "kaom", "{out:?}");
}

/// At a terminal: a price set through `acq price set` is what `acq search
/// 'has:priced'` finds and `acq show` prints, the basis names the intent
/// revision, and the text is a function of the JSON (C53).
#[test]
fn oq6_a_price_set_by_hand_is_found_shown_and_named_in_the_basis() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let set = acq(
        &base,
        &["price", "set", "item/r1", "exact", "12.5", "chaos"],
    );
    assert!(
        set.status.success(),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    let mut t = Transcript::offline(&base);
    t.run(
        &["search", "--realm", "pc", "has:priced"],
        &[
            "price 12.5 chaos · price.side manual",
            // the world's intent stands at revision 4: three rows and an old
            // policy's
            "· prices revision 5 ·",
        ],
    );
    t.run(
        &["show", "r1"],
        // the why line names the account as the person does, never by
        // the basis's uuid
        &["price   12.5 chaos · manual · why: acq price show --account 'Alice#1234' --realm pc item/r1"],
    );
    t.run(&["show", "r2"], &["price   none (nothing applies)"]);
    // a price from the tab's row, and one a note that cannot be read
    // leaves undecided in a public tab
    let set = acq(&base, &["price", "set", "tab/pc/t1", "exact", "5", "chaos"]);
    assert!(set.status.success(), "{set:?}");
    t.run(
        &["show", "r2"],
        &["price   5 chaos · manual · from tab/pc/t1"],
    );
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let pc = json!({ "realm": "pc", "league": "Standard" });
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &pc,
            200,
            &json!({ "stashes": [
                { "id": "t1", "name": "Rings", "type": "PremiumStash" },
                { "id": "t2", "name": "Dump", "type": "PremiumStash" },
                { "id": "t3", "name": "Never", "type": "PremiumStash" },
                { "id": "s1", "name": "Sale", "type": "PremiumStash", "metadata": { "public": true } } ] }),
            40,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "s1".into(),
                sub: None,
            },
            &pc,
            200,
            &json!({ "stash": { "id": "s1", "name": "Sale", "type": "PremiumStash", "items": [
                { "id": "odd", "name": "Numbered Loop", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring",
                  "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 0,
                  "omenMods": ["A line of a source the search has no word for"], "note": 5 } ] } }),
            41,
        )
        .unwrap();
    drop(store);
    t.run(
        &["show", "odd"],
        &[
            "price   undecided: the note cannot be read",
            // a line the search takes no term for is left out of the search
            // for more like it, and said to be
            "1 part of this item is left out: the search does not match the item by it",
        ],
    );
    golden(file!(), "a_price_set_by_hand", &t);
}

/// C53: bare `--describe` at a terminal is the index, and its last lines say
/// how to go on — in the document's words, then this terminal's spelling of
/// them. A pattern's slice opens with what it matched, whole at ten or fewer
/// and at one line past them, and ends on how to go on; one that matches
/// nothing is refused with the index offered as the command it is, which runs
/// as printed. The describe words' one golden.
#[test]
fn describe_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    let mut t = Transcript::new(&base);
    t.run(
        &["search", "--describe"],
        &[
            "more: This is the index, each entry by its name and one line",
            "~ and a pattern for the entries whose name or definition it matches (~resist)",
            "`--describe=~<pattern>` a pattern",
            "`--describe all` everything",
            "pseudo.total_life",
            "accessory.ring",
            // the set the key names, exactly: never-fetched characters
            // may sit in other leagues
            "the leagues holding a never-fetched tab or page of a map or unique tab, the most of both first; characters never fetched are counted by type under `never_fetched_by_type`",
        ],
    );
    t.run(
        &["search", "--describe", "~^sockets"],
        &[
            "pattern ~^sockets — 2 entries, each whole",
            "how many sockets the item has, of every kind",
            "abyssal A",
            "more: Each entry a pattern matched is whole here",
        ],
    );
    t.run(
        &["search", "--describe", "~resist"],
        &[
            "pattern ~resist — 11 entries, one line each",
            "name one for it whole, or narrow the pattern to 10 or fewer",
        ],
    );
    t.run(
        &["search", "--describe", "~qqqqq"],
        &[
            "`~qqqqq` matches nothing describe holds",
            "the index, every entry by its name and one line: acq search --describe",
        ],
    );
    golden(file!(), "describe_at_a_terminal", &t);

    // the refusal's offer runs as printed, through the shell and with no
    // shell, and answers the index
    let e = sole_json(&acq(&base, &["--json", "search", "--describe", "~qqqqq"]));
    assert_eq!(e["kind"], "unknown_name", "{e}");
    assert!(e.get("readings").is_none(), "{e}");
    let offers = e["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 1, "{e}");
    let line = harness::offered_line(&offers[0]);
    let index = sole_json(&run_printed(&base, &line));
    let bare = sole_json(&acq(&base, &["--json", "search", "--describe"]));
    assert_eq!(index, bare);
    assert_eq!(harness::run_argv(&base, &offers[0], &["--json"]), index);

    // a pattern takes the rest of its value, its commas its own; a name
    // after it is given by `--describe` again, which adds a list
    let comma = sole_json(&acq(
        &base,
        &["--json", "search", "--describe", "~^.{1,20}$"],
    ));
    assert_eq!(comma["patterns"][0]["pattern"], "~^.{1,20}$", "{comma}");
    let twice = sole_json(&acq(
        &base,
        &[
            "--json",
            "search",
            "--describe",
            "league",
            "--describe",
            "~life",
        ],
    ));
    assert_eq!(twice["fields"][0]["name"], "league", "{twice}");
    assert_eq!(twice["patterns"][0]["pattern"], "~life", "{twice}");
    let listed = sole_json(&acq(
        &base,
        &["--json", "search", "--describe", "league,~life"],
    ));
    assert_eq!(listed, twice);
}

#[test]
fn describe_and_show_print_json_whole_and_text_from_it() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let d = sole_json(&acq(&base, &["--json", "search", "--describe"]));
    let fields: Vec<&str> = d["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        fields,
        [
            "text",
            "name",
            "typeline",
            "base",
            "note",
            "rarity",
            "frame",
            "class",
            "category",
            "ilvl",
            "reqlevel",
            "stack",
            "sockets",
            "links",
            "priced",
            "price.amount",
            "price.currency",
            "price.lot",
            "price.side",
            "league",
            "tab",
            "tab.type",
            "tab.public",
            "tab.remove_only",
            "site",
            "character",
            "container",
            "id",
            // the property table's fields, in its order (C114)
            "attacks_per_second",
            "critical_strike_chance",
            "chance_to_block",
            "armour.q20",
            "evasion_rating.q20",
            "energy_shield.q20",
            "ward.q20",
            "armour",
            "evasion_rating",
            "energy_shield",
            "ward",
            "str",
            "dex",
            "int",
            "map_tier",
            "area_level",
            "monster_pack_size",
            "item_quantity",
            "atlas_drops",
            "item_rarity",
            "memory_strands",
            "wings_revealed",
            "wings_revealed.of",
            "escape_routes_revealed",
            "escape_routes_revealed.of",
            "reward_rooms_revealed",
            "reward_rooms_revealed.of",
            "lockpicking",
            "brute_force",
            "perception",
            "demolition",
            "counter_thaumaturgy",
            "trap_disarmament",
            "agility",
            "deception",
            "engineering",
            "resolve",
            "resolve.of",
            "inspiration",
            "aureus",
            "quality",
            "level",
            "experience",
            "stored_experience",
            "pseudo.<total>",
            "sockets.<word>",
            "is",
            "has"
        ]
    );
    let shown = text(&acq(&base, &["search", "--describe"]));
    for n in d["not_built"].as_array().unwrap() {
        assert!(shown.contains(n["construct"].as_str().unwrap()), "{shown}");
    }
    let one = sole_json(&acq(
        &base,
        &["--json", "search", "--describe", "league,line"],
    ));
    assert_eq!(
        (
            one["fields"].as_array().unwrap().len(),
            one["line"].as_array().unwrap().len()
        ),
        (1, 3)
    );

    let s = sole_json(&acq(&base, &["--json", "show", "r3", "--body"]));
    assert_eq!(s["item"]["unread"][0]["part"], "lines");
    assert!(s["body"].as_str().unwrap().contains("unreadable"));
    let mut t = Transcript::offline(&base);
    t.quoted_one_way(
        r##"name="Kaom's Heart" base="Glorious Plate" line("# to maximum Life" source=explicit arg1>=500)"##,
    );
    let shown = text(&t.run(
        &["show", "r2"],
        &["\"# to maximum Life\"   arg1 20", "unread  nothing"],
    ));
    assert!(
        !shown.contains("sockets"),
        "a ring has no sockets line:\n{shown}"
    );
    // the sockets as the game shows them, and the largest link group
    t.run(&["show", "kaom"], &["sockets R-R-G B · links 3"]);
    t.run(
        &["search", "--realm", "pc", "linked(red>=2)"],
        &["R-R-G (link group)"],
    );
    // a row carrying the item prints it as `show` does, under its head
    t.run(
        &[
            "search",
            "--realm",
            "pc",
            LIFE,
            "--fields",
            "icon,item",
            "--limit",
            "2",
        ],
        &["            icon ", "class   Rings", "lines   explicit"],
    );
    golden(file!(), "an_items_detail", &t);
}

/// A row sorted by a reading of other totals says so by the reading's own
/// name, never by the first total it read (`sorts by
/// pseudo.total_fire_res 17`): the text must not take the first named
/// value a sort shows as the sort's own.
#[test]
fn step_9c3_a_row_sorted_by_a_reading_says_so_by_its_own_name() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    let mock = base.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let mut index = Index::load(&mock).unwrap();
    index.record_login(USER, "u-search", false, 1).unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let mut record = |ep: Endpoint, body: Value, at: i64| {
        store
            .record(
                &ep,
                &json!({ "realm": "pc", "league": "Standard" }),
                200,
                &body,
                at,
            )
            .unwrap();
    };
    record(
        Endpoint::Profile,
        json!({ "uuid": "u-search", "name": USER }),
        1,
    );
    record(
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        json!({ "stashes": [{ "id": "t1", "name": "Read", "type": "PremiumStash" }] }),
        10,
    );
    let item = |id: &str, name: &str, base: &str, mods: Value| {
        json!({ "id": id, "name": name, "typeLine": base, "baseType": base, "rarity": "Unique",
                "frameTypeId": "Unique", "identified": true, "ilvl": 84, "x": 0, "y": 0,
                "explicitMods": mods })
    };
    record(
        Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t1".into(),
            sub: None,
        },
        json!({ "stash": { "id": "t1", "name": "Read", "type": "PremiumStash", "items": [
            item("crest", "Geofri's Crest", "Great Crown", json!([
                "+17% to Fire Resistance", "+20% to Cold Resistance",
                "+17% to Lightning Resistance", "+22% to Chaos Resistance"])),
            item("long", "Long", "Iron Ring", json!([
                "+20% to Fire Resistance", "+20% to Cold Resistance",
                "+10000000000% to Chaos Resistance"])),
            item("plain", "Plain", "Iron Ring", json!(["+20 to maximum Mana"])),
        ] } }),
        20,
    );
    drop(store);
    let sorted = |by: &str| {
        text(&acq(
            &base,
            &["search", "--realm", "pc", "--sort", by, "--desc"],
        ))
    };
    let shown = sorted("pseudo.total_all_ele_res");
    assert!(
        shown.contains(
            "sorts by pseudo.total_all_ele_res 17 · pseudo.total_fire_res 17 · pseudo.total_cold_res 20 · pseudo.total_lightning_res 17"
        ),
        "{shown}"
    );
    let shown = sorted("pseudo.count_res");
    assert!(
        shown.contains(
            "sorts by pseudo.count_res 4 · pseudo.total_fire_res 17 · pseudo.total_cold_res 20 · pseudo.total_lightning_res 17 · pseudo.total_chaos_res 22"
        ),
        "{shown}"
    );
    // a count left open sorts last, with what was established and the
    // totals that are
    assert!(
        shown.contains(
            "sorts last: incomplete at 2 (pseudo.count_res) · pseudo.total_fire_res 20 · pseudo.total_cold_res 20"
        ),
        "{shown}"
    );
    assert!(
        shown.contains("sorts last: no satisfying occurrence (pseudo.count_res)"),
        "{shown}"
    );
}

/// C90: a mod displayed over several rows is found by a row of it at a
/// terminal, shown whole, and `show` prints each row as a name with its own
/// numbers — Thread of Hope's resistance, the second of three rows, and its
/// counts as the trade site shows them.
#[test]
fn step_9c4_a_mod_is_found_by_a_row_and_show_prints_its_rows() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    let mock = base.join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let mut index = Index::load(&mock).unwrap();
    index.record_login(USER, "u-search", false, 1).unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let mut record = |ep: Endpoint, body: Value, at: i64| {
        store
            .record(
                &ep,
                &json!({ "realm": "pc", "league": "Standard" }),
                200,
                &body,
                at,
            )
            .unwrap();
    };
    record(
        Endpoint::Profile,
        json!({ "uuid": "u-search", "name": USER }),
        1,
    );
    record(
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        json!({ "stashes": [{ "id": "t1", "name": "Rows", "type": "PremiumStash" }] }),
        10,
    );
    record(
        Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: "t1".into(),
            sub: None,
        },
        json!({ "stash": { "id": "t1", "name": "Rows", "type": "PremiumStash", "items": [
            { "id": "thread", "name": "Thread of Hope", "typeLine": "Crimson Jewel",
              "baseType": "Crimson Jewel", "rarity": "Unique", "frameTypeId": "Unique",
              "identified": true, "ilvl": 84, "x": 0, "y": 0,
              "explicitMods": [
                "Only affects Passives in Small Ring",
                "Passive Skills in Radius can be Allocated without being connected to your tree\n-17% to all Elemental Resistances\nPassage" ] },
            { "id": "ring", "name": "Ring", "typeLine": "Iron Ring", "baseType": "Iron Ring",
              "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84,
              "x": 1, "y": 0, "explicitMods": ["+12% to all Elemental Resistances"] },
        ] } }),
        20,
    );
    drop(store);
    let said = text(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            r##""#% to all Elemental Resistances"<0"##,
        ],
    ));
    // the row shows the mod whole, its rows on one line
    assert!(
        said.contains(
            "Passive Skills in Radius can be Allocated without being connected to your tree / -17% to all Elemental Resistances / Passage"
        ),
        "{said}"
    );
    let shown = text(&acq(&base, &["show", "thread"]));
    for line in [
        r##""Passive Skills in Radius can be Allocated without being connected to your tree\n#% to all Elemental Resistances\nPassage"   arg1 -17"##,
        r##"row "Passive Skills in Radius can be Allocated without being connected to your tree""##,
        r##"row "#% to all Elemental Resistances"   arg1 -17"##,
        r##"row "Passage""##,
    ] {
        assert!(shown.contains(line), "{line}\n{shown}");
    }
    // a mod of one row prints no row
    assert_eq!(shown.matches("row \"").count(), 3, "{shown}");
    let described = text(&acq(&base, &["search", "--describe", "template"]));
    assert!(
        described.contains("or by any one of its rows"),
        "{described}"
    );
}

/// At a terminal (C106, category): OQ5 spelled by category, a beast found by
/// its category and shown, the count by category with every route it prints
/// returning what it counted, and `--describe category`. Tab `t3` gains a pair
/// of boots, a gem with a damage line, a captured Dune Hellion (yellow by the
/// colour table), a captured Bleached Crustacean (unknown there) and a
/// breachstone with no frame.
#[test]
fn step_9d_category_at_a_terminal_oq5_a_beast_the_count_and_the_help() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    Seeded::home().with_categories().write(&base, EARLY);

    // OQ5 by category: the seed's plate and three rings with a life line,
    // and the boots; the gem's damage line and the plain ring's mana stay out
    let oq5 = "(category=armour or category=accessory) (reqlevel=..30 or -has:reqlevel) \
               (line(template:resistance) or line(template:life) or line(template:damage))";
    let mut t = Transcript::offline(&base);
    t.run(
        &["search", oq5],
        &["category armour.boots", "categories v1 · beast colours v1"],
    );

    // the beast, by its category and by its colour
    t.run(
        &["show", "crab"],
        &["open monster.yellowbeast, monster.redbeast:"],
    );
    t.run(&["show", "hellion"], &["category monster.yellowbeast"]);
    t.run(&["show", "fire"], &["category gem.activegem"]);

    // counted: every route printed returns what its heading counted, the
    // breachstone's among them — under `map`, its leaf open (J21)
    let shown = text(&t.run(
        &["search", "--count", "category", "--routes"],
        &["count   category · 8 values"],
    ));
    golden(file!(), "categories_at_a_terminal", &t);
    let lines: Vec<&str> = shown.lines().collect();
    let mut ran = 0;
    for pair in lines.windows(2) {
        let Some(n) = pair[0]
            .strip_suffix("), over the scope:")
            .and_then(|head| head.rsplit_once('('))
            .and_then(|(_, n)| n.parse::<u64>().ok())
        else {
            continue;
        };
        let command = pair[1].trim();
        let out = run_printed(&base, command);
        assert!(out.status.success(), "`{command}` does not run");
        assert_eq!(
            sole_json(&out)["total"]["matched"],
            n,
            "`{command}` under `{}`",
            pair[0]
        );
        ran += 1;
    }
    assert!(ran >= 7, "{ran} routes ran:\n{shown}");
    let crossed = text(&acq(&base, &["search", "--cross", "category,tab"]));
    assert!(crossed.contains("cross   category × tab"), "{crossed}");

    // the help: the field, and every id with the site's text for it
    let shown = text(&acq(&base, &["search", "--describe", "category"]));
    for needle in [
        "monster.yellowbeast",
        "Yellow Beast",
        "Maven's Invitation",
        "categories v1",
    ] {
        assert!(
            shown.contains(needle),
            "the help lacks `{needle}`:\n{shown}"
        );
    }
    // a word that is no id is refused, structured (C11)
    let out = acq(&base, &["--json", "search", "category=beasts"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(sole_json(&out)["kind"], "unknown_value");
}

/// A block cut with no route to the rest (every pick of a category term is
/// printed). Cut at five, as the text cuts what a selector resolved to, a
/// category term, which has no count that lists the rest, hides a pick
/// (`map.breachstone` behind "· 1 more"). Here the pattern picks every id
/// and the store's items carry eleven of them, the currency stacks' among
/// them: each is printed, with its count, and nothing is left behind a
/// "more".
#[test]
fn every_pick_of_a_category_term_is_printed_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    Seeded::home().with_categories().write(&base, EARLY);
    let a = sole_json(&acq(&base, &["--json", "search", "category~\".\""]));
    let picks: Vec<(String, u64)> = a["terms"][0]["resolved"]["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| {
            (
                v["value"].as_str().unwrap().to_string(),
                v["items"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(picks.len(), 11, "{picks:?}");
    assert_eq!(a["terms"][0]["resolved"]["more"], 0);
    let shown = text(&acq(&base, &["search", "category~\".\""]));
    let resolved = shown
        .lines()
        .find(|line| line.trim_start().starts_with('→'))
        .unwrap_or_else(|| panic!("no resolved line:\n{shown}"));
    for (id, items) in &picks {
        assert!(
            resolved.contains(&format!("{id} ({items})")),
            "`{id}` is not printed: {resolved}"
        );
    }
    assert!(!resolved.contains("more"), "{resolved}");
    // another field's selector is cut as it was, with its route
    let bases = text(&acq(&base, &["search", "base:e"]));
    assert!(bases.contains("more"), "{bases}");
}

/// At a terminal (C94, J7, J29): `Adds # to # Fire Damage` on a weapon counted
/// toward the attacks' total alone, a flask's own line counted by no total, and
/// `--describe` of a ranged total. Tab `t3` gains `wand`, a Driftwood Wand, and
/// `ruby`, a Ruby Ring, each with `Adds 10 to 21 Fire Damage` (15.5 by hand);
/// `flask`, a Quicksilver Flask whose own line is `40% increased Movement
/// Speed`; and `greaves`, with that line as an explicit.
#[test]
fn step_9d_c_the_ranged_family_and_a_flask_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let item = |id: &str, base: &str, rarity: &str, more: Value| {
        let mut v = json!({ "id": id, "name": "", "typeLine": base, "baseType": base,
                            "rarity": rarity, "frameTypeId": rarity,
                            "identified": true, "ilvl": 0, "x": 0, "y": 0 });
        for (k, value) in more.as_object().unwrap() {
            v[k] = value.clone();
        }
        v
    };
    let fire = json!({ "explicitMods": ["Adds 10 to 21 Fire Damage"] });
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t3".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": [
                item("wand", "Driftwood Wand", "Rare", fire.clone()),
                item("ruby", "Ruby Ring", "Rare", fire),
                item("flask", "Quicksilver Flask", "Magic", json!({
                    "utilityMods": ["40% increased Movement Speed"] })),
                item("greaves", "Iron Greaves", "Rare", json!({
                    "explicitMods": ["40% increased Movement Speed"] })),
            ] } }),
            40,
        )
        .unwrap();
    drop(store);
    // What each total matches is the search crate's (`ranged.rs`); here,
    // the text lines.
    let sorted = text(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            "has:pseudo.adds_fire_to_attacks",
            "--sort",
            "pseudo.adds_fire",
        ],
    ));
    assert!(
        sorted.contains("sorts by pseudo.adds_fire 15.5 · Adds 10 to 21 Fire Damage (explicit)"),
        "{sorted}"
    );
    assert!(
        sorted.contains("sorts last: no satisfying occurrence (pseudo.adds_fire)"),
        "{sorted}"
    );
    let shown = text(&acq(&base, &["search", "--describe", "adds_fire"]));
    assert!(
        shown.contains("pseudo.adds_fire") && shown.contains("`utilityMods`"),
        "{shown}"
    );
}

/// At a terminal (C101, V5): the base defence percentile of a captured hybrid —
/// the table's `e002[3]`, Ambush Mitts as the trade site listed them, which the
/// site showed at 90 — of an item that lacks the field, and `--describe` of it.
/// Tab `t3` gains `mitts`: quality 6, Evasion Rating 212 and Energy Shield 45
/// under `125% increased Evasion and Energy Shield`, on a base ranging evasion
/// 81–91 and energy shield 17–19. By hand: the display is the roll × 2.25 ×
/// 1.06 = roll × 2.385; evasion 89 gives 212.265, shown 212, and 88 and 90 give
/// 209.88 and 214.65; energy shield 19 gives 45.315, shown 45, and 18 gives
/// 42.93. 100 × 8 / 10 = 80 and 100 × 2 / 2 = 100: their average 90. And
/// `ruby`, a Ruby Ring, which displays no defence.
#[test]
fn step_9d_a_the_percentile_of_a_captured_hybrid_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let property =
        |name: &str, value: &str| json!({ "name": name, "values": [[value, 0]], "displayMode": 0 });
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t3".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": [
                { "id": "mitts", "name": "", "typeLine": "Ambush Mitts", "baseType": "Ambush Mitts",
                  "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 0,
                  "x": 0, "y": 0, "searing": true,
                  "properties": [property("Quality", "+6%"), property("Evasion Rating", "212"),
                                 property("Energy Shield", "45")],
                  "explicitMods": ["125% increased Evasion and Energy Shield"] },
                { "id": "ruby", "name": "", "typeLine": "Ruby Ring", "baseType": "Ruby Ring",
                  "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 0,
                  "x": 1, "y": 0 },
            ] } }),
            40,
        )
        .unwrap();
    drop(store);
    // What the percentile matches, and an item that lacks it, are the
    // search crate's (`percentile.rs`); here, the text lines.
    let shown = text(&acq(
        &base,
        &["search", "--realm", "pc", "pseudo.defence_pct>=80"],
    ));
    assert!(shown.contains("pseudo.defence_pct 90"), "{shown}");
    assert!(shown.contains("defences v1"), "{shown}");

    let shown = text(&acq(&base, &["search", "--describe", "defence_pct"]));
    assert!(
        shown.contains("pseudo.defence_pct") && shown.contains("exact half"),
        "{shown}"
    );
}

/// A weapon's chaos damage per second at a terminal:
/// `acq search 'pseudo.cdps>=1'` finds the sword that shows
/// chaos damage, its row showing the value and what it read in the text
/// and in `--json`; the sword that shows none lacks it, and is what
/// `-has:pseudo.cdps has:pseudo.dps` finds. What the value is is the
/// search crate's (`properties.rs`, `trade_dps.rs`); here, the command.
#[test]
fn the_chaos_damage_per_second_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut store = FactsWriter::open(&account_path(&base.join("mock"), USER)).unwrap();
    let property =
        |name: &str, value: &str| json!({ "name": name, "values": [[value, 0]], "displayMode": 0 });
    let sword = |id: &str, x: u32, chaos: bool| {
        let mut properties = vec![property("Physical Damage", "59-88")];
        if chaos {
            properties.push(property("Chaos Damage", "10-21"));
        }
        properties.push(property("Attacks per Second", "1.25"));
        json!({ "id": id, "name": "", "typeLine": "Rusted Sword", "baseType": "Rusted Sword",
                "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 0,
                "x": x, "y": 0, "properties": properties })
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t3".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t3", "name": "Never", "type": "PremiumStash", "items": [
                sword("venom", 0, true), sword("plain_edge", 2, false) ] } }),
            40,
        )
        .unwrap();
    drop(store);
    // 1.25 × the mean of 10-21, 15.5: 19.375
    let out = acq(&base, &["search", "pseudo.cdps>=1"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let shown = text(&out);
    let row: Vec<&str> = shown
        .lines()
        .filter(|line| line.trim_start().starts_with("pseudo.cdps "))
        .collect();
    assert_eq!(
        row,
        [
            "            pseudo.cdps 19.375 · Chaos Damage: 10-21 (properties) · Attacks per Second: 1.25 (properties)"
        ],
        "{shown}"
    );
    assert!(shown.contains("id venom"), "{shown}");
    let answer = sole_json(&acq(&base, &["--json", "search", "pseudo.cdps>=1"]));
    let ids: Vec<&str> = answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["venom"], "{answer}");
    assert_eq!(
        answer["rows"][0]["values"][0]["value"],
        json!(19.375),
        "{answer}"
    );
    assert_eq!(
        answer["rows"][0]["matched"][0]["shows"][0],
        json!({ "value": { "name": "pseudo.cdps", "value": 19.375 } }),
        "{answer}"
    );
    // the sword with no chaos damage lacks it, a weapon all the same
    let lacking = sole_json(&acq(
        &base,
        &["--json", "search", " -has:pseudo.cdps has:pseudo.dps"],
    ));
    let ids: Vec<&str> = lacking["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["plain_edge"], "{lacking}");
}

/// A query that starts with the language's not is taken after
/// `--against` as it is typed: a zero answer's query, printed after `--`,
/// is what a reader carries to `show --against`.
#[test]
fn show_against_takes_a_query_that_starts_with_a_not() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let out = acq(
        &base,
        &["--json", "show", "r1", "--against", "-rarity=magic"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(sole_json(&out)["against"]["query"]["text"], "-rarity=magic");
}

/// At a terminal: an answer cut at its limit prints the command that goes on,
/// and the pages are the whole; `--print-request` prints what `--request`
/// reads, the one answering as the search typed does; a count's route read back
/// from an answer's `--json` runs.
#[test]
fn step_10_next_request_and_print_request_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let rows = |a: &Value| a["rows"].as_array().unwrap().clone();

    // the pages, each by the command the one before printed
    let whole = sole_json(&acq(
        &base,
        &["--json", "search", "--realm", "pc", "--limit", "100"],
    ));
    let total = whole["total"]["matched"].as_u64().unwrap();
    assert!(total >= 5, "{total}");
    let shown = text(&acq(&base, &["search", "--realm", "pc", "--limit", "2"]));
    let more = shown
        .lines()
        .find(|line| line.starts_with("more    "))
        .unwrap_or_else(|| panic!("no more line:\n{shown}"));
    assert!(
        more.starts_with(&format!(
            "more    rows 1–2 of {total} shown, {PLACE_ORDER_WORDS} (no sort asked): acq search --account 'Alice#1234' --next acq1."
        )),
        "{more}"
    );
    let mut command = printed_commands(more).remove(0);
    // the command printed is the token behind the account, so the later
    // pages below, spelled so from each answer's token, are as printed
    assert_eq!(
        command,
        format!(
            "acq search --account '{USER}' --next {}",
            next_token(&sole_json(&acq(
                &base,
                &["--json", "search", "--realm", "pc", "--limit", "2"]
            )))
            .unwrap()
        )
    );
    let first = sole_json(&acq(
        &base,
        &["--json", "search", "--realm", "pc", "--limit", "2"],
    ));
    let mut paged = rows(&first);
    loop {
        let out = run_printed(&base, &command);
        assert!(out.status.success(), "{command}");
        let page = sole_json(&out);
        paged.extend(rows(&page));
        match next_token(&page).as_deref() {
            Some(token) => command = format!("acq search --account '{USER}' --next {token}"),
            None => break,
        }
    }
    assert_eq!(paged, rows(&whole));
    // `--limit` alone stands beside a token, and the place is kept
    let token = next_token(&first).unwrap();
    let token = token.as_str();
    let wide = sole_json(&acq(
        &base,
        &["--json", "search", "--next", token, "--limit", "100"],
    ));
    assert_eq!(rows(&wide), rows(&whole)[2..].to_vec());
    assert!(wide["view"]["rows"].get("next").is_none());

    // `--print-request` prints what `--request` reads: the answer is the
    // one the same words typed give
    let dir = base.join("requests");
    std::fs::create_dir_all(&dir).unwrap();
    for (n, args) in [
        vec!["search", "--realm", "pc", LIFE],
        vec![
            "search",
            "rarity=rare",
            "--sort",
            "ilvl",
            "--desc",
            "--limit",
            "3",
        ],
        vec!["search", "--realm", "pc", "--count", "rarity,tab"],
        vec![
            "search",
            "rarity=rare",
            "--cross",
            "rarity,tab",
            "--sum",
            "ilvl",
        ],
        vec!["search", LIFE, "--explain", "0.1"],
        vec!["search", LIFE, "--context", "corpus", "--count", "rarity"],
        vec!["search", "--", "-rarity=rare"],
        vec!["search", "--realm", "pc", LIFE, "--fields", "icon,item"],
    ]
    .into_iter()
    .enumerate()
    {
        let mut printing = vec!["search", "--print-request"];
        printing.extend(&args[1..]);
        let out = acq(&base, &printing);
        assert!(out.status.success(), "{args:?}");
        let request = sole_json(&out);
        // resolved, though the words typed named neither
        assert_eq!(request["scope"]["realm"], "pc", "{args:?}");
        assert_eq!(request["scope"]["account"], USER, "{args:?}");
        assert!(request.get("basis").is_none());
        if args.contains(&"--fields") {
            assert_eq!(
                request["view"]["rows"]["fields"],
                json!(["icon", "item"]),
                "{args:?}"
            );
        }
        let file = dir.join(format!("{n}.json"));
        std::fs::write(&file, &out.stdout).unwrap();
        let mut direct = vec!["--json"];
        direct.extend(&args);
        assert_eq!(
            sole_json(&acq(
                &base,
                &["--json", "search", "--request", file.to_str().unwrap()]
            )),
            sole_json(&acq(&base, &direct)),
            "{args:?}"
        );
    }

    // a count's route, as an answer's `--json --routes` holds it, is a
    // request file: on the basis it was counted at it says nothing more
    let a = sole_json(&acq(
        &base,
        &["--json", "search", "rarity=rare", "--routes"],
    ));
    let route = &a["terms"][0]["matched"];
    let file = dir.join("route.json");
    std::fs::write(&file, route.to_string()).unwrap();
    let routed = sole_json(&acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    ));
    assert_eq!(routed["total"]["matched"], route["count"]);
    assert!(routed.get("before").is_none());
    // and a continuation's request is one too
    let file = dir.join("next.json");
    std::fs::write(&file, first["view"]["rows"]["next"]["request"].to_string()).unwrap();
    let next = sole_json(&acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    ));
    assert_eq!(rows(&next), rows(&whole)[2..4].to_vec());
}

/// At a terminal: `--membership all` adds the removed, each row marked, the
/// scope block counting the two apart; an id that left says so and prints the
/// command that finds it, which runs; `acq show` shows a removed item, marked.
#[test]
fn step_10_membership_all_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    // a fetch of Rings that no longer has r2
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
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "Rings", "type": "PremiumStash", "items": [
                { "id": "r1", "name": "Doom Loop", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring",
                  "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 0,
                  "explicitMods": ["+95 to maximum Life"] } ] } }),
            40,
        )
        .unwrap();
    drop(store);
    let ids = |a: &Value| -> Vec<String> {
        a["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect()
    };

    // What each membership holds is the search crate's (`membership.rs`);
    // here, the text lines and every printed command run.
    // The terms are counted over both, and the block says so.
    let live = format!(
        " · all · {} items live · 1 removed · ",
        ALICE_PC_STANDARD_ITEMS - 1
    );
    let mut t = Transcript::offline(&base);
    let shown = text(&t.run(
        &[
            "search",
            "--realm",
            "pc",
            "rarity=rare",
            "--membership",
            "all",
            "--routes",
        ],
        &[
            &live,
            // the matches' oldest and newest fetch on the total line, each
            // with its place
            "each term counted alone over all live and removed pc items",
        ],
    ));
    assert!(
        harness::normalise(&shown, &base).contains(
            "\ntotal   5 matches (the oldest fetch <age> ago, pc · Standard / Dump; the newest <age> ago, pc · Standard / Rings)\n"
        ),
        "{shown}"
    );
    assert!(
        shown
            .lines()
            .any(|l| l.contains("Rune Coil") && l.contains(" · removed ")),
        "{shown}"
    );
    // every command printed under all runs, and stays under all
    let commands = printed_commands(&shown);
    assert!(!commands.is_empty());
    for command in &commands {
        if command.starts_with("acq search") {
            assert!(command.contains(" --membership all"), "{command}");
        }
        assert!(run_printed(&base, command).status.success(), "{command}");
    }

    // an id that left: said on the term, with the command that finds it
    let gone = text(&t.run(
        &["search", "--realm", "pc", "id:r2"],
        &[
            "id:r2 — it left the scope, as its term says",
            // nothing matched, so no fetch is the matches'
            "total   0 matches\n",
        ],
    ));
    // the scope line carries its counts, the ages the matches' alone
    assert!(
        gone.lines()
            .any(|l| l.starts_with("scope ") && l.ends_with(" locations fetched")),
        "{gone}"
    );
    assert!(!gone.contains("the oldest fetch"), "{gone}");
    let said = gone
        .lines()
        .find(|l| l.contains("this id is an item that left the scope"))
        .unwrap_or_else(|| panic!("{gone}"));
    let command = printed_commands(said).remove(0);
    assert_eq!(
        command,
        format!("acq search --account '{USER}' --realm pc id:r2 --membership all")
    );
    assert_eq!(ids(&sole_json(&run_printed(&base, &command))), ["r2"]);
    assert!(!gone.contains("a part of one finds nothing"), "{gone}");
    assert!(!gone.contains("never fuzzy-matched"), "{gone}");

    // `acq show` shows it, marked
    let shown = text(&t.run(&["show", "r2"], &["removed "]));
    assert!(shown.lines().any(|l| l.starts_with("removed ")), "{shown}");
    // a tab that left the listing having held nothing: its id under all
    // says so, with no route
    FactsWriter::open(&account_path(&mock, USER))
        .unwrap()
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "t1", "name": "Rings", "type": "PremiumStash" },
                { "id": "t2", "name": "Dump", "type": "PremiumStash" } ] }),
            50,
        )
        .unwrap();
    t.run(
        &["search", "--realm", "pc", "--membership", "all", "id:t3"],
        &["this id is a tab that left the scope", " and held no item"],
    );
    golden(file!(), "membership_all", &t);
    assert!(!text(&acq(&base, &["show", "r1"])).contains("\nremoved "));

    // a word that is no membership, and a membership beside a token
    for (args, kind) in [
        (
            vec!["--json", "search", "--membership", "gone"],
            "membership_unknown",
        ),
        (
            vec!["--json", "search", "--next", "x", "--membership", "all"],
            "view",
        ),
    ] {
        assert_eq!(sole_json(&acq(&base, &args))["kind"], kind, "{args:?}");
    }
}

/// `--membership removed` at a terminal: what has left and nothing
/// live, the scope block saying which were searched and counting both;
/// every command printed runs and stays under `removed`; a word that is
/// no membership names the three.
#[test]
fn membership_removed_at_a_terminal() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    // a fetch of Rings that no longer has r2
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
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "Rings", "type": "PremiumStash", "items": [
                { "id": "r1", "name": "Doom Loop", "typeLine": "Two-Stone Ring", "baseType": "Two-Stone Ring",
                  "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 0,
                  "explicitMods": ["+95 to maximum Life"] } ] } }),
            40,
        )
        .unwrap();
    drop(store);

    // What `removed` holds is the search crate's (`membership.rs`); here,
    // the text lines and every printed command run.
    let shown = text(&acq(
        &base,
        &[
            "search",
            "--realm",
            "pc",
            "rarity=rare",
            "--membership",
            "removed",
            "--routes",
        ],
    ));
    assert!(
        shown.contains(&format!(
            " · removed · 1 removed · {} items live not searched · ",
            ALICE_PC_STANDARD_ITEMS - 1
        )),
        "{shown}"
    );
    assert!(
        shown.contains("each term counted alone over all removed pc items"),
        "{shown}"
    );
    assert!(
        shown
            .lines()
            .any(|l| l.contains("Rune Coil") && l.contains(" · removed ")),
        "{shown}"
    );
    assert!(!shown.contains("Doom Loop"), "{shown}");
    let commands = printed_commands(&shown);
    assert!(!commands.is_empty());
    for command in &commands {
        if command.starts_with("acq search") {
            assert!(command.contains(" --membership removed"), "{command}");
        }
        assert!(run_printed(&base, command).status.success(), "{command}");
    }

    let e = sole_json(&acq(&base, &["--json", "search", "--membership", "gone"]));
    assert_eq!(e["kind"], "membership_unknown");
    // the search crate's words, which a request read whole says too
    // (C143, the request's words)
    assert_eq!(
        e["error"],
        acquisition_search::answer::Membership::unknown("gone"),
        "{e}"
    );
}

/// A command printed for a count view is the view it was printed for
/// (it runs as printed): a request may name a field
/// after a narrowed vocabulary, which one `--count` list cannot say —
/// after `line:` the rest of a list are texts — so the printer opens a
/// second list. Printed as `--count 'line:life,rarity'`, `["line:life",
/// "rarity"]` would read as the vocabulary narrowed twice, and both
/// commands run.
#[test]
fn a_printed_count_command_names_the_keys_it_was_printed_for() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let dir = base.join("requests");
    std::fs::create_dir_all(&dir).unwrap();
    for (n, keys) in [
        json!(["line:life", "rarity"]),
        json!(["line:life", "line", "tab", "line~^adds", "league", "rarity"]),
        json!(["tab", "line:life", "league"]),
        json!(["line:life, or more", "rarity", "line:~odd"]),
        // a prefix in another case, and a text that reads as a key of its own
        json!(["LINE:life", "rarity"]),
        json!(["line:life", "line:line:foo"]),
        json!(["Line~^adds", "TAB", "line:LINE~x", "line"]),
    ]
    .into_iter()
    .enumerate()
    {
        // nothing is unique and magic at once: a zero answer, whose corpus
        // offer keeps the view
        let file = dir.join(format!("keys-{n}.json"));
        std::fs::write(
            &file,
            json!({ "scope": { "realm": "pc" },
                    "query": { "text": "rarity=unique rarity=magic" },
                    "view": { "counts": { "keys": keys } } })
            .to_string(),
        )
        .unwrap();
        let args = ["search", "--request", file.to_str().unwrap()];
        let offered = sole_json(&acq(&base, &[&["--json"], &args[..]].concat()))["zero"]["offers"]
            ["context"]["request"]
            .clone();
        let shown = text(&acq(&base, &args));
        let command = printed_commands(&shown)
            .into_iter()
            .find(|c| c.contains("--context corpus"))
            .unwrap_or_else(|| panic!("{shown}"));
        let ran = run_printed(&base, &command);
        assert!(ran.status.success(), "{command}");
        let by_command = sole_json(&ran);
        // the same view, table for table, as the offer's own request gives
        let offer = dir.join(format!("offer-{n}.json"));
        std::fs::write(&offer, offered.to_string()).unwrap();
        let by_request = sole_json(&acq(
            &base,
            &["--json", "search", "--request", offer.to_str().unwrap()],
        ));
        let tables: Vec<Value> = by_command["view"]["counts"]["tables"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["key"].clone())
            .collect();
        // each table's key as the binder names it: a name in its own
        // case, the text after it as written
        let named: Vec<Value> = by_request["view"]["counts"]["tables"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["key"].clone())
            .collect();
        assert_eq!(named.len(), keys.as_array().unwrap().len(), "{keys}");
        assert_eq!(tables, named, "{keys}: {command}");
        assert!(
            by_command["view"] == by_request["view"],
            "{keys}: the views differ: {command}"
        );
    }
}

/// A refusal's way on that is a search is a request too, under `offers`
/// saying what it is (`search/LEDGER.md`, H5): over two realms a
/// search naming none offers itself in each, typed or read from a file,
/// and each offer runs as `--request` reads it.
#[test]
fn a_refusal_offers_requests_each_saying_its_realm() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    two_realms().write(&base, EARLY);
    let file = base.join("no-realm.json");
    std::fs::write(
        &file,
        json!({ "query": { "text": "rarity=rare" }, "view": { "rows": { "limit": 2 } } })
            .to_string(),
    )
    .unwrap();
    let typed = ["--json", "search", "rarity=rare", "--limit", "2"];
    let read = ["--json", "search", "--request", file.to_str().unwrap()];
    for args in [&typed[..], &read[..]] {
        let out = acq(&base, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let refused = sole_json(&out);
        assert_eq!(refused["kind"], "realm_needed", "{refused}");
        // the request's words, this terminal's flag after them (C143),
        // said by each offer: a scope refusal has no readings
        assert!(refused.get("readings").is_none(), "{refused}");
        let says: Vec<&Value> = refused["offers"]
            .as_array()
            .unwrap_or_else(|| panic!("{refused}"))
            .iter()
            .map(|o| &o["says"])
            .collect();
        assert_eq!(
            says,
            [
                "realm pc (--realm pc)",
                "realm poe2 (--realm poe2)",
                "realm all (--realm all)"
            ]
        );
        let offers = refused["offers"]
            .as_array()
            .unwrap_or_else(|| panic!("{refused}"));
        assert_eq!(offers.len(), 3, "{refused}");
        for (offer, realm) in offers.iter().zip(["pc", "poe2", "all"]) {
            assert_eq!(offer["request"]["scope"]["realm"], realm);
            assert_eq!(offer["request"]["query"]["text"], "rarity=rare");
            // named for the account as the door named the request, by the
            // words that pick it alone in the index, as a route is
            assert_eq!(offer["request"]["scope"]["account"], USER);
            let offered = base.join(format!("offer-{realm}.json"));
            std::fs::write(&offered, offer.to_string()).unwrap();
            let ran = acq(
                &base,
                &["--json", "search", "--request", offered.to_str().unwrap()],
            );
            assert!(ran.status.success(), "{offer}");
            let a = sole_json(&ran);
            assert_eq!(a["scope"]["realm"], realm);
            assert_eq!(a["view"]["rows"]["limit"], 2);
        }
    }
    // the text prints the readings, as the JSON holds them
    let shown = acq(&base, &["search", "rarity=rare"]);
    let err = String::from_utf8(shown.stderr).unwrap();
    assert!(
        err.contains("    realm pc (--realm pc)\n    realm poe2 (--realm poe2)\n"),
        "{err}"
    );
}

/// A league's name that opens with a hyphen is the option's value in the
/// tabs command a search prints, which runs as printed and lists the tab
/// never fetched there.
#[test]
fn the_printed_tabs_command_runs_for_a_league_that_opens_with_a_hyphen() {
    const LEAGUE: &str = "-HC (PL1)";
    let scratch = harness::scratch("search-hyphen-league");
    let base = scratch.0.clone();
    let mock = two_realms().write(&base, EARLY);
    FactsWriter::open(&account_path(&mock, USER))
        .unwrap()
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: LEAGUE.into(),
            },
            &json!({ "league": LEAGUE }),
            200,
            &json!({ "stashes": [ { "id": "h1", "name": "Hers", "type": "QuadStash" } ] }),
            EARLY,
        )
        .unwrap();
    let said = text(&acq(
        &base,
        &["search", "--realm", "pc", &format!("league=\"{LEAGUE}\"")],
    ));
    let tabs = printed_commands(&said)
        .into_iter()
        .find(|command| command.starts_with("acq tabs "))
        .unwrap_or_else(|| panic!("{said}"));
    let run = run_printed(&base, &tabs);
    assert!(run.status.success(), "`{tabs}`: {run:?}");
    let listed = sole_json(&run);
    assert_eq!(listed["league"], LEAGUE, "{listed}");
    assert!(listed.to_string().contains("\"h1\""), "{tabs}: {listed}");
}

/// #479: every command and request a search answer hands on names the
/// account by the words that pick it alone in the index, as the door
/// named the request. Alone, a route and the tabs command name Alice by
/// her name. A second account logged in under her name, each names her by
/// her id — a route, the continuation, a realm-needed offer, the tabs
/// command, the `show` command, a row's `price show` line and
/// `--print-request`'s request — and each, run as printed, answers as
/// she: her id in the answer, or what she alone holds (`t1`, never
/// fetched; `many`; `kaom`).
#[test]
fn every_command_an_answer_hands_on_selects_its_account_alone_with_a_twin_known() {
    let scratch = harness::scratch("search-twin");
    let base = scratch.0.clone();
    let mock = two_realms().unfetched(&["t1"]).write(&base, EARLY);
    let command = |said: &str, opening: &str| -> String {
        printed_commands(said)
            .into_iter()
            .find(|command| command.starts_with(opening))
            .unwrap_or_else(|| panic!("no `{opening}`: {said}"))
    };
    let alone = text(&acq(
        &base,
        &["search", "--realm", "pc", "rarity=rare", "--routes"],
    ));
    for opening in [
        "acq search --account 'Alice#1234' --realm pc ",
        "acq tabs --account 'Alice#1234' ",
    ] {
        command(&alone, opening);
    }

    let mut index = Index::load(&mock).unwrap();
    index.record_login(USER, "u-twin", false, EARLY).unwrap();
    let theirs = index.resolve(Some("u-twin")).unwrap().facts_path(&mock);
    FactsWriter::open(&theirs)
        .unwrap()
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-twin", "name": USER }),
            EARLY,
        )
        .unwrap();
    let as_alice = |args: &[&str]| {
        let mut all = vec!["--account", ALICE_UUID];
        all.extend(args);
        acq(&base, &all)
    };
    let hers = |command: &str| -> Value {
        let run = run_printed(&base, command);
        assert!(run.status.success(), "`{command}`: {run:?}");
        sole_json(&run)
    };
    let opening = format!("acq search --account {ALICE_UUID} ");
    let said = text(&as_alice(&[
        "search",
        "--realm",
        "pc",
        "rarity=rare",
        "--routes",
        "--limit",
        "1",
    ]));
    let route = command(&said, &format!("{opening}--realm pc "));
    let next = command(&said, &format!("{opening}--next "));
    for command in [&route, &next] {
        assert_eq!(
            hers(command)["scope"]["account"]["uuid"],
            ALICE_UUID,
            "{command}"
        );
    }
    let tabs = command(
        &said,
        &format!("acq tabs --account {ALICE_UUID} --realm pc "),
    );
    assert!(hers(&tabs).to_string().contains("\"t1\""), "{tabs}");
    let said = text(&as_alice(&[
        "search",
        "--realm",
        "pc",
        "line(template:spirit)",
        "--sort",
        "sum(line(template:spirit).arg1)",
    ]));
    let show = command(&said, &format!("acq show --account {ALICE_UUID} "));
    assert_eq!(hers(&show)["item"]["facts"]["id"], "many", "{show}");
    let said = text(&as_alice(&[
        "search", "--realm", "pc", "id:kaom", "--fields", "item",
    ]));
    let price = command(
        &said,
        &format!("acq price show --account {ALICE_UUID} --realm pc "),
    );
    assert_eq!(
        hers(&price)["listing"]["subject"]["target"]["id"],
        "kaom",
        "{price}"
    );

    let refused = sole_json(&as_alice(&["--json", "search", "rarity=rare"]));
    assert_eq!(refused["kind"], "realm_needed", "{refused}");
    let printed = sole_json(&as_alice(&[
        "search",
        "--realm",
        "pc",
        "rarity=rare",
        "--print-request",
    ]));
    let mut requests: Vec<Value> = refused["offers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|offer| offer["request"].clone())
        .collect();
    requests.push(printed);
    for (n, request) in requests.iter().enumerate() {
        assert_eq!(request["scope"]["account"], ALICE_UUID, "{request}");
        let file = base.join(format!("request-{n}.json"));
        std::fs::write(&file, request.to_string()).unwrap();
        let ran = acq(
            &base,
            &["--json", "search", "--request", file.to_str().unwrap()],
        );
        assert!(ran.status.success(), "{request}: {ran:?}");
        assert_eq!(sole_json(&ran)["scope"]["account"]["uuid"], ALICE_UUID);
    }
}

/// A site search composed for these tests in the site's own form — its
/// query object gzipped and base64url-encoded (S56) — over the fixture:
/// `{"status":{"option":"online"},"stats":[{"type":"and","filters":[{"id":"explicit.stat_3299347043","value":{"min":70}}]},{"type":"crucible","filters":[{"id":"explicit.stat_3299347043"}]}]}`:
/// the status listing-only, the life line with its bound exact, and a
/// crucible tree path, unsupported — so the translation is partial.
pub(crate) const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";

pub(crate) fn trade_url() -> String {
    format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}")
}

/// What TRADE_ID translates to under its URL, worked by hand from the
/// catalogue: the league a term, the status reported, the life lines of the
/// explicit id summed against its bound, the count in the remainder whole.
pub(crate) const TRADE_TEXT: &str =
    r##"league=Standard sum(line("# to maximum Life" source=explicit).arg1)>=70"##;

/// Each clause's place and status, as the report gives them.
fn statuses(trade: &Value) -> Vec<(String, String)> {
    trade["clauses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["at"].as_str().unwrap().to_string(),
                c["status"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// C113: a site search URL in place of a query is run over the store and
/// labelled — the answer's query carries the report, the text opens with the
/// fidelity and every clause that did not run — and the request
/// `--print-request` prints, the site search beside the text it translates to,
/// reads back as the same answer. Over the fixture, worked by hand:
/// `league=Standard` holds of all five items; the explicit life lines' sum at
/// 70 or more holds of r1 (95), r2 (75 explicit, the 20 implicit not of the
/// explicit id), kaom (500), fails r3 (40) and plain (a sum of nothing, zero) —
/// 3 matches.
#[test]
fn c113_a_site_search_url_runs_labelled_and_its_printed_request_reads_back() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let url = trade_url();
    let answer = sole_json(&acq(&base, &["--json", "search", "--trade", &url]));
    assert_eq!(answer["query"]["text"], TRADE_TEXT);
    assert_eq!(answer["scope"]["realm"], "pc");
    assert_eq!(answer["total"]["matched"], EXPLICIT_LIFE_70);
    let trade = &answer["query"]["trade"];
    assert_eq!(trade["source"], "url");
    assert_eq!(trade["fidelity"], "partial");
    assert_eq!(trade["remainder"], json!(["stats.1", "stats.1.0"]));
    assert_eq!(trade["catalogue"], 1);
    assert_eq!(trade["stats"], "2026-11-17");
    assert_eq!(trade["forms"], 1);
    assert_eq!(
        statuses(trade),
        [
            ("url.league", "exact"),
            ("status", "listing_only"),
            ("stats.0", "exact"),
            ("stats.0.0", "exact"),
            ("stats.1", "unsupported"),
            ("stats.1.0", "unsupported"),
        ]
        .map(|(at, s)| (at.to_string(), s.to_string()))
    );
    // the basis is the corpus's: the tables the translation read are the
    // report's, the build that digests them the basis's
    assert!(
        answer["basis"].get("trade").is_none(),
        "{}",
        answer["basis"]
    );

    // the text opens with the translation, its remainder loud, each
    // clause with the reason for its status, and only then the query
    let mut t = Transcript::offline(&base);
    t.run(
        &["search", "--trade", &url],
        &[
            "trade   from a URL: PARTIAL — 2 clauses not run, so this is not the site's search",
            "NOT RUN   stats.1    A crucible tree path is not read; not run.",
        ],
    );
    // past ten clauses of one status, the rest counted
    let unknown: Vec<Value> = (0..11)
        .map(|n| json!({ "id": format!("explicit.stat_99999999{n:02}") }))
        .collect();
    t.run_fed(
        &["search", "--realm", "pc", "--trade-file", "-"],
        Some(&json!({ "query": { "stats": [{ "type": "and", "filters": unknown }] } }).to_string()),
        &["… and 1 more: the JSON's query.trade.clauses"],
    );
    // a group's words to its stats name the stat at fault by its text or
    // none, never a place (#421), and each clause's own place stands on
    // its line: a weighted sum with a bound on one stat is not run; a
    // count whose own bounds run backwards matches nothing, its stats
    // running and so not listed here
    let (life, fire) = ("explicit.stat_3299347043", "explicit.stat_3372524247");
    t.run_fed(
        &["search", "--realm", "pc", "--limit", "1", "--trade-file", "-"],
        Some(
            &json!({ "query": { "stats": [{ "type": "weight", "value": { "min": 10 }, "filters": [
                { "id": life, "value": { "weight": 1, "min": 5 } },
                { "id": fire, "value": { "weight": 1 } },
            ] }] } })
            .to_string(),
        ),
        &[
            "stats.0    unsupported whole: its filter \"+# to maximum Life\" (explicit) carries a bound of its own",
            "stats.0.1  its group translates whole or not at all, and is unsupported",
        ],
    );
    let backwards = json!({ "query": { "stats": [{ "type": "count", "value": { "min": 2, "max": 1 }, "filters": [
        { "id": life }, { "id": fire },
    ] }] } })
    .to_string();
    t.run_fed(
        &["search", "--realm", "pc", "--trade-file", "-"],
        Some(&backwards),
        &["nothing   stats.0  its minimum 2 is above its maximum 1"],
    );
    golden(file!(), "a_site_search_url_labelled", &t);
    // the count's stats run, so the text leaves them out: the JSON's
    // report carries each at its own place, beside the words the
    // translation gives it, that its group matches nothing (their
    // wording the search's fixture)
    let report = sole_json(&acq(
        &base,
        &["--json", "search", "--realm", "pc", "--trade", &backwards],
    ));
    let translated =
        acquisition_search::translate(&acquisition_search::decode(&backwards).unwrap()).unwrap();
    for at in ["stats.0.0", "stats.0.1"] {
        let clause = report["query"]["trade"]["clauses"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["at"] == at)
            .unwrap_or_else(|| panic!("no clause at {at}: {report}"));
        let words = &translated
            .clauses
            .iter()
            .find(|c| c.at == at)
            .unwrap()
            .notes;
        assert!(
            words.iter().any(|w| w.contains("matches nothing")),
            "{at}: {words:?}"
        );
        assert_eq!(clause["notes"], json!(words), "{at}: {report}");
    }

    // --print-request: the site search beside the text it translates to,
    // the realm the URL's
    let printed = sole_json(&acq(&base, &["search", "--trade", &url, "--print-request"]));
    assert_eq!(
        printed["query"],
        json!({ "text": TRADE_TEXT, "trade": url }),
        "{printed}"
    );
    assert_eq!(printed["scope"]["realm"], "pc");
    let file = base.join("request.json");
    std::fs::write(&file, printed.to_string()).unwrap();
    let again = sole_json(&acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    ));
    assert_eq!(again["query"], answer["query"]);
    assert_eq!(again["rows"].clone(), answer["rows"].clone());

    // an edit beside the site search is refused, never run under its
    // label; the translation is the reading, and dropping `trade` runs
    // the edit as a query of one's own, unlabelled
    let mut edited = printed.clone();
    edited["query"]["text"] = json!(format!("{TRADE_TEXT} rarity=rare"));
    std::fs::write(&file, edited.to_string()).unwrap();
    let out = acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    let refused = sole_json(&out);
    assert_eq!(refused["kind"], "trade", "{refused}");
    assert_eq!(refused["readings"], json!([TRADE_TEXT]), "{refused}");
    edited["query"]
        .as_object_mut()
        .unwrap()
        .shift_remove("trade");
    std::fs::write(&file, edited.to_string()).unwrap();
    let own = sole_json(&acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    ));
    assert!(own["query"].get("trade").is_none(), "{own}");
    // r1 and r2; kaom is unique
    assert_eq!(own["total"]["matched"], 2);
}

/// C113: a URL's realm is the scope, so `--realm` beside one is a conflict
/// — the same realm included, the flag having nothing to say — and a
/// request whose scope names another realm than its URL is refused; an id
/// names none, takes `--realm` as a query does and lands no league term.
/// `--trade` stands in place of a query, never beside one, and a request
/// read whole takes none beside it.
#[test]
fn c113_a_realm_beside_a_url_conflicts_and_an_id_takes_one() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let url = trade_url();
    // the URL's own realm again is the terminal's conflict; another realm
    // is the request's, in the words a request read whole gets below and
    // the MCP's search gets (C143, the request's words); a realm's
    // spelling is the parsed realm's, so capitals are no way around either
    for (realm, said) in [
        ("pc", "says its realm again: the URL's realm, `pc`"),
        ("PC", "says its realm again: the URL's realm, `pc`"),
        (
            "XBOX",
            "URL names the realm `pc`, and this is asked in `xbox`",
        ),
        (
            "xbox",
            "URL names the realm `pc`, and this is asked in `xbox`",
        ),
    ] {
        let out = acq(
            &base,
            &["--json", "search", "--trade", &url, "--realm", realm],
        );
        assert_eq!(out.status.code(), Some(1), "--realm {realm}");
        let e = sole_json(&out);
        assert_eq!(e["kind"], "trade", "{e}");
        assert!(e["error"].as_str().unwrap().contains(said), "{e}");
    }
    // an id names no realm, so the one asked is the search's, a console's
    // among them: the store holds nothing there, and nothing of pc's is
    // answered
    let console = sole_json(&acq(
        &base,
        &["--json", "search", "--trade", TRADE_ID, "--realm", "xbox"],
    ));
    assert_eq!(console["query"]["trade"]["source"], "id", "{console}");
    assert_eq!(console["scope"]["realm"], "xbox", "{console}");
    assert_eq!(console["total"]["matched"], 0, "{console}");
    let by_id = sole_json(&acq(
        &base,
        &["--json", "search", "--trade", TRADE_ID, "--realm", "pc"],
    ));
    assert_eq!(by_id["query"]["trade"]["source"], "id");
    assert_eq!(
        by_id["query"]["text"],
        r##"sum(line("# to maximum Life" source=explicit).arg1)>=70"##
    );
    assert_eq!(by_id["total"]["matched"], EXPLICIT_LIFE_70);

    let file = base.join("request.json");
    std::fs::write(
        &file,
        json!({ "scope": { "realm": "xbox" }, "query": { "trade": url } }).to_string(),
    )
    .unwrap();
    let out = acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    );
    assert_eq!(out.status.code(), Some(1));
    let e = sole_json(&out);
    assert_eq!(e["kind"], "trade", "{e}");
    assert!(
        e["error"]
            .as_str()
            .unwrap()
            .contains("URL names the realm `pc`, and this is asked in `xbox`"),
        "{e}"
    );

    // in place of a query: the parser refuses the two together (C11's
    // usage arm), and a request read whole takes neither
    for args in [
        vec!["--json", "search", "rarity=rare", "--trade", TRADE_ID],
        vec!["--json", "search", "--query-file", "-", "--trade", TRADE_ID],
        vec!["--json", "search", "--trade", TRADE_ID, "--trade-file", "-"],
    ] {
        let out = acq(&base, &args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(sole_json(&out)["kind"], "usage", "{args:?}");
    }
    for flag in ["--trade", "--trade-file"] {
        let out = acq(
            &base,
            &[
                "--json",
                "search",
                "--request",
                file.to_str().unwrap(),
                flag,
                TRADE_ID,
            ],
        );
        assert_eq!(out.status.code(), Some(1), "{flag}");
        let e = sole_json(&out);
        assert!(
            e["error"]
                .as_str()
                .unwrap()
                .contains(&format!("{flag} has nowhere to stand")),
            "{e}"
        );
    }
}

/// `--trade-file -`: the site's query JSON from stdin, its envelope's
/// sort reported and never applied, a name with an apostrophe written as
/// the printer quotes it. Fills no scope: over a store of one realm the
/// realm resolves as a query's does.
#[test]
fn c113_the_query_json_is_read_from_stdin_and_its_sort_is_reported() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let mut child = command(&base, &["--json", "search", "--trade-file", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            br#"{"query": {"status": {"option": "online"}, "name": "Kaom's Heart"}, "sort": {"price": "asc"}}"#,
        )
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let answer = sole_json(&out);
    assert_eq!(answer["query"]["text"], r#"name="Kaom's Heart""#);
    assert_eq!(answer["scope"]["realm"], "pc");
    let trade = &answer["query"]["trade"];
    assert_eq!(trade["source"], "json");
    assert_eq!(trade["fidelity"], "exact");
    assert_eq!(
        statuses(trade),
        [
            ("status", "listing_only"),
            ("name", "exact"),
            ("sort", "listing_only")
        ]
        .map(|(at, s)| (at.to_string(), s.to_string()))
    );
    assert_eq!(ids_of(&answer), ["kaom"]);
}

fn ids_of(answer: &Value) -> Vec<&str> {
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect()
}

/// Rule 5 over a translated search: every command its answers print runs
/// as printed — a continuation that keeps the label, the routes, which
/// are queries of their own and carry none, what a zero answer offers, a
/// realm offered for an id over two realms and for the query JSON, and
/// the search from its start across a changed basis, each carrying the
/// site search where it is the site's.
#[test]
fn rule_5_every_command_a_translated_answer_prints_runs() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    written(&base);
    let url = trade_url();

    // the continuation: the token carries the site search, page 2 its label
    let shown = text(&acq(&base, &["search", "--trade", &url, "--limit", "1"]));
    let more = printed_commands(
        shown
            .lines()
            .find(|line| line.starts_with("more    "))
            .unwrap_or_else(|| panic!("{shown}")),
    )
    .remove(0);
    let page = run_printed(&base, &more);
    assert!(page.status.success(), "{more}");
    let page = sole_json(&page);
    assert_eq!(page["query"]["trade"]["fidelity"], "partial", "{page}");
    assert_eq!(page["view"]["rows"]["after"], 1);

    // the routes: each a query of its own, unlabelled
    let routes = text(&acq(&base, &["search", "--trade", &url, "--routes"]));
    // the league's matched, the sum's matched and failed: a sum of nothing
    // fails and is never lacked (C95), so the line's lacked route is gone
    // the scope line's pointer at `tabs` is no route: it runs in
    // `seat_faults.rs` (C118)
    let commands: Vec<String> = printed_commands(&routes)
        .into_iter()
        .filter(|c| !c.starts_with("acq tabs"))
        .collect();
    assert_eq!(commands.len(), 3, "{routes}");
    for command in &commands {
        let out = run_printed(&base, command);
        assert!(out.status.success(), "{command}");
        assert!(sole_json(&out)["query"].get("trade").is_none(), "{command}");
    }

    // a zero answer: its offers run
    let hardcore = url.replace("/Standard/", "/Hardcore/");
    let zero = text(&acq(&base, &["search", "--trade", &hardcore]));
    assert!(zero.contains("total   0 matches"), "{zero}");
    let offered = printed_commands(&zero);
    assert!(!offered.is_empty(), "{zero}");
    for command in &offered {
        assert!(run_printed(&base, command).status.success(), "{command}");
    }

    // across a changed basis, the way on is the site search from its
    // start: a URL's with no realm, the URL naming it; the query JSON an
    // agent sends as an object, as its text, shell-quoted round its
    // apostrophe, with the realm the answer resolved
    let token = |args: &[&str]| {
        next_token(&sole_json(&acq(&base, args))).unwrap_or_else(|| panic!("no next: {args:?}"))
    };
    let by_url = token(&["--json", "search", "--trade", &url, "--limit", "1"]);
    let file = base.join("request.json");
    std::fs::write(
        &file,
        json!({ "query": { "trade": { "query": { "name": "Kaom's Heart" }, "sort": { "price": "asc" } } },
                "view": { "rows": { "limit": 0 } } })
        .to_string(),
    )
    .unwrap();
    let kaom = sole_json(&acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    ));
    assert_eq!(kaom["query"]["trade"]["source"], "json");
    // a continuation at its start, as an answer's `next` is made: the
    // request resolved, the query JSON and its text, the basis and a place
    let by_json: acquisition_search::answer::Request = serde_json::from_value(json!({
        "scope": { "account": USER, "realm": "pc", "membership": "live" },
        "query": { "text": kaom["query"]["text"],
                   "trade": { "query": { "name": "Kaom's Heart" }, "sort": { "price": "asc" } } },
        "view": { "rows": { "limit": 1, "after": 0 } },
        "basis": kaom["basis"],
    }))
    .unwrap();
    let by_json = by_json.token();
    two_realms()
        .beyond(&Seeded::home())
        .write(&base, harness::now());
    for (token, source, quoted) in [
        (&by_url, "url", format!("--trade {url} ")),
        (
            &by_json,
            "json",
            // a quote inside is the platform shell's (#16)
            format!(
                r#"--realm pc --trade '{{"query":{{"name":"Kaom{}s Heart"}},"sort":{{"price":"asc"}}}}'"#,
                if cfg!(windows) { "''" } else { r"'\''" }
            ),
        ),
    ] {
        let out = acq(&base, &["search", "--next", token]);
        assert_eq!(out.status.code(), Some(1));
        let said = String::from_utf8_lossy(&out.stderr).to_string();
        let start = printed_commands(&said);
        assert_eq!(start.len(), 1, "{said}");
        assert!(start[0].contains(&quoted), "{said}");
        let out = run_printed(&base, &start[0]);
        assert!(out.status.success(), "{}", start[0]);
        assert_eq!(sole_json(&out)["query"]["trade"]["source"], source);
    }

    // an id over two realms (the second realm added poe2): each realm offered
    // as the site search in it, and all of them, sent back as printed
    let out = acq(&base, &["--json", "search", "--trade", TRADE_ID]);
    assert_eq!(out.status.code(), Some(1));
    let e = sole_json(&out);
    assert_eq!(e["kind"], "realm_needed", "{e}");
    let offers = e["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 3, "{e}");
    for offer in offers.iter().map(|o| &o["request"]) {
        assert_eq!(offer["query"]["trade"], TRADE_ID, "{offer}");
        std::fs::write(&file, offer.to_string()).unwrap();
        let out = acq(
            &base,
            &["--json", "search", "--request", file.to_str().unwrap()],
        );
        assert!(out.status.success(), "{offer}");
        assert_eq!(sole_json(&out)["query"]["trade"]["source"], "id", "{offer}");
    }
}

/// `--describe trade` is the catalogue: every row, its status and what it
/// lands as; the bare index names it in one line; the JSON whole holds it.
#[test]
fn describe_trade_is_the_catalogue() {
    let scratch = harness::scratch("search-cli");
    let base = scratch.0.clone();
    let named = sole_json(&acq(&base, &["--json", "search", "--describe", "trade"]));
    let rows = named["trade"]["rows"].as_array().unwrap();
    let catalogue = acquisition_search::trade::catalogue::catalogue().unwrap();
    assert_eq!(rows.len(), catalogue.rows().len());
    assert_eq!(named["trade"]["version"], catalogue.version());
    let league = rows.iter().find(|r| r["key"] == "url.league").unwrap();
    assert_eq!(league["status"], "exact");
    assert_eq!(league["lands"], "league={value}");
    assert!(named["fields"].as_array().unwrap().is_empty());

    let shown = text(&acq(&base, &["search", "--describe", "trade"]));
    assert!(
        shown.starts_with("trade — the catalogue v1, the site's stats of 2026-11-17"),
        "{shown}"
    );
    assert!(shown.contains("\n  url.league "), "{shown}");

    let index = text(&acq(&base, &["search", "--describe"]));
    let line = format!(
        "trade — what `--trade` makes of each clause a site search can carry, {} rows: `--describe trade`",
        rows.len()
    );
    assert!(index.lines().any(|l| l == line), "{index}");
    assert!(
        !index.contains("\n  url.league "),
        "the index names the block only"
    );
    let whole = sole_json(&acq(&base, &["--json", "search", "--describe", "all"]));
    assert_eq!(whole["trade"], named["trade"]);
    // the index names the catalogue by its count of rows, in JSON as in text
    let bare = sole_json(&acq(&base, &["--json", "search", "--describe"]));
    assert!(bare.get("trade").is_none(), "{bare}");
    assert_eq!(bare["trade_rows"], rows.len());
    // a named entry elsewhere leaves the catalogue out
    let league_only = sole_json(&acq(&base, &["--json", "search", "--describe", "league"]));
    assert!(league_only.get("trade").is_none(), "{league_only}");

    // the sizes `--describe`'s help states are the ones measured here:
    // the index's is the measure to the nearest KB, read from the help, so
    // a help that says another number fails
    let help = text(&acq(&base, &["search", "--help"]));
    let stated: usize = help
        .split("(about ")
        .nth(1)
        .and_then(|rest| rest.split(" KB)").next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("no index size in {help}"));
    assert_eq!(
        (index.len() + 500) / 1_000,
        stated,
        "the index: {} bytes",
        index.len()
    );
    let all = text(&acq(&base, &["search", "--describe", "all"]));
    assert!(all.len() > 150_000, "{}", all.len());
    // `--json` pretty-prints, about a fifth larger than the compact JSON
    // the MCP's describe states its sizes in
    let pretty = acq(&base, &["--json", "search", "--describe", "all"]).stdout;
    let compact = sole_json(&acq(&base, &["--json", "search", "--describe", "all"]))
        .to_string()
        .len();
    let ratio = pretty.len() as f64 / compact as f64;
    assert!((1.1..1.3).contains(&ratio), "{ratio}");
    assert!(help.contains("over 150 KB"), "{help}");
}

/// The token a terminal carries for an answer's `next`: its request,
/// encoded — the JSON holds the request alone (C115).
fn next_token(answer: &Value) -> Option<String> {
    let request = answer["view"]["rows"]["next"].get("request")?;
    let request: acquisition_search::answer::Request =
        serde_json::from_value(request.clone()).unwrap();
    Some(request.token())
}
