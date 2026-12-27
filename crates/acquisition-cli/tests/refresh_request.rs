//! `acq refresh tabs` and `acq refresh characters`, and the lists that take
//! the same words, over the CLI's own door: what the flags select reaches
//! GGG as the request it says, `--plan` reaches nothing, and the text says
//! the request in words. What a request selects, sends, and leaves out over
//! its rounds is the planner's and the verbs crate's
//! (`acquisition-verbs/tests/`, the `c240_` and `c241_` tests).

use std::path::Path;

use harness::seeded::{ALICE, EARLY, ELSEWHERE_WHOLE, MAGE_WHOLE, Seeded, assert_fetches_whole};
use harness::{Transcript, acq, golden, login_as_mock, offline_acq, scratch, sole_json};
use serde_json::{Value, json};

use crate::harness;

/// The paths GGG was asked for past the first `before` sends, in order.
fn asked_for(base: &Path, before: usize) -> Vec<String> {
    harness::sends(base)
        .into_iter()
        .skip(before)
        .filter(|send| send.method == "GET")
        .map(|send| send.path)
        .collect()
}

/// A transcript over `world` a few days after its facts, always the same
/// time, since a plan says ages no rule of the goldens normalises, and
/// for one declared shell (C156, a command runs as printed): a printed
/// command quotes an age for the shell it is pasted into, and PowerShell
/// reads a bare `2d` as a number, so the shell a machine detects would
/// give the goldens two forms.
fn at_one_time(world: &Path) -> Transcript {
    Transcript::offline(world)
        .knob("ACQ_NOW", Some("300000"))
        .knob("ACQ_SHELL", Some("posix"))
}

/// The lists under a filter and an age: the tabs or characters chosen, a
/// tab's pages counted apart, and a choice of none said as that, not as a
/// store that holds none.
#[test]
fn a_list_says_what_its_words_choose() {
    let world = scratch("request-list");
    Seeded::home().no_policy().write(&world.0, EARLY);
    let mut t = at_one_time(&world.0);
    t.run(
        &["tabs", "--type", "mapstash", "--type", "PremiumStash"],
        &["1 page of map and unique tabs counted apart"],
    );
    t.run(
        &["tabs", "--folder", "sale", "--name", "price"],
        &["1 tabs, name containing \"price\", in a folder whose name contains \"sale\""],
    );
    t.run(&["tabs", "--never-fetched"], &["1 never-fetched tabs\n"]);
    t.run(
        &["store", "characters", "--name", "exi", "--older-than", "2d"],
        &["chosen: characters fetched longer ago than 2d, or never"],
    );
    t.run(
        &["store", "characters", "--class", "Nobody"],
        &[
            "no Nobody characters in ",
            "none of the 1 known there is chosen",
        ],
    );
    golden(file!(), "a_list_under_its_words", &t);
}

/// C240 (a refresh fetches what its request selects): the bare `acq
/// refresh` is the league whole, what the MCP's `refresh_plan` with no
/// `request` plans over the same world: every tab but a folder, its pages
/// apart, and every character, in the league held and not the one a policy
/// names; and the characters alone where the league has no stash. Over two
/// leagues held it is refused with a command for each.
#[test]
fn c240_a_bare_refresh_is_the_league_whole() {
    let plan = ["refresh", "--plan", "--json"];
    for (name, seeded, whole) in [
        ("whole", Seeded::elsewhere(), ELSEWHERE_WHOLE),
        ("whole-poe2", Seeded::mage(), MAGE_WHOLE),
    ] {
        let world = scratch(name);
        seeded.write(&world.0, harness::now());
        assert_fetches_whole(&sole_json(&offline_acq(&world.0, &plan)), whole);
    }
    let world = scratch("whole-several");
    Seeded::owner().alone(ALICE).write(&world.0, harness::now());
    let refused = sole_json(&offline_acq(&world.0, &["refresh", "--json"]));
    assert_eq!(refused["kind"], "several_places", "{refused}");
    let offers = refused["offers"].as_array().unwrap();
    let offered: Vec<String> = offers.iter().map(harness::offered_line).collect();
    let each = [
        "pc --league Hardcore",
        "pc --league Standard",
        "poe2 --league Standard",
    ]
    .map(|at| format!("acq --account 'Alice#1234' --json refresh --realm {at}"));
    assert_eq!(offered, each, "{refused}");
}

/// `--plan`: the request in words, how old its selection is, the pages it
/// leaves out a tab, and the command that applies it; one that selects
/// nothing to fetch; each line per action under `--expand`. No daemon is
/// started. The lists' words and the command's are one set, and the
/// document's place is the store's.
#[test]
fn a_requests_plan_says_it_in_words_and_starts_no_daemon() {
    let world = scratch("request-plan");
    Seeded::home().write(&world.0, EARLY);
    let mut t = at_one_time(&world.0);
    t.run(
        &["refresh", "tabs", "--plan"],
        &[
            "every tab",
            "selected: 5, 1 never fetched",
            "pages left out: 1 page",
            "next: acq refresh tabs --account",
        ],
    );
    t.run(
        &[
            "refresh",
            "tabs",
            "--type",
            "MapStash",
            "--pages",
            "--never-fetched",
            "--plan",
        ],
        &[
            "nothing to do in Standard",
            "request: never-fetched MapStash tabs, with their pages",
        ],
    );
    t.run(
        &[
            "refresh",
            "tabs",
            "--not-type",
            "MapStash",
            "--max-requests",
            "3",
            "--plan",
            "--expand",
        ],
        &[
            "tabs, not MapStash",
            "2 more left out",
            "--not-type MapStash --max-requests 3",
        ],
    );
    t.run(
        &["refresh", "characters", "--older-than", "2d", "--plan"],
        &["characters fetched longer ago than 2d, or never"],
    );
    golden(file!(), "a_requests_plan", &t);
    assert!(harness::no_daemon_appeared(&world.0));

    let ids = |document: Value, rows: &str| -> Vec<String> {
        let rows = document.pointer(rows).and_then(Value::as_array);
        let mut ids: Vec<String> = rows
            .expect("rows")
            .iter()
            .filter_map(|row| row["id"].as_str().map(str::to_string))
            .collect();
        ids.sort();
        ids
    };
    let words = ["--not-name", "rings", "--not-type", "mapstash", "--json"];
    let listed = sole_json(&offline_acq(
        &world.0,
        &[&["tabs", "--expand", "--league", "Standard"], &words[..]].concat(),
    ));
    let planned = offline_acq(
        &world.0,
        &[&["refresh", "tabs", "--plan"], &words[..]].concat(),
    );
    let planned = sole_json(&planned);
    assert_eq!(planned["plan"]["league"], "Standard");
    assert_eq!(ids(listed, "/rows"), ids(planned, "/plan/actions"));
}

/// What a request refuses, as one document under `--json`: its own
/// refusals in the flags typed, kind `refused`, exit 1; what the parser
/// refuses, kind `usage`, exit 2, a budget before the subcommand among it,
/// which would otherwise be dropped. A place is refused with this command
/// again for each.
#[test]
fn a_request_that_is_none_is_refused_in_the_flags_typed() {
    let world = scratch("request-refused");
    Seeded::home().write(&world.0, EARLY);
    for (args, kind, code, said) in [
        (
            &["refresh", "tabs", "t1", "--not-type", "MapStash"][..],
            "refused",
            1,
            "chooses tabs by `--not-type`",
        ),
        (
            &[
                "refresh",
                "characters",
                "--older-than",
                "6h",
                "--never-fetched",
            ],
            "refused",
            1,
            "`--older-than` and `--never-fetched` are both given",
        ),
        (
            &["tabs", "--older-than", "6h", "--never-fetched"],
            "refused",
            1,
            "`--older-than` and `--never-fetched` are both given",
        ),
        (
            &["store", "characters", "--not-class", ""],
            "refused",
            1,
            "`--not-class` is given an empty value",
        ),
        (
            &["refresh", "tabs", "--max-requests", "1", "--plan"],
            "refused",
            1,
            "the smallest budget that fetches is 2",
        ),
        (
            &["refresh", "characters", "--pages"],
            "usage",
            2,
            "unexpected argument '--pages'",
        ),
        (
            &["refresh", "--max-requests", "5", "tabs"],
            "usage",
            2,
            "'tabs' cannot be used with '--max-requests <N>'",
        ),
        (
            &["refresh", "tabs", "--older-than", "6"],
            "usage",
            2,
            "write a whole number and m, h or d",
        ),
    ] {
        let out = offline_acq(&world.0, &[&["--json"], args].concat());
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        let refused = sole_json(&out);
        assert_eq!(refused["kind"], kind, "{args:?}: {refused}");
        let error = refused["error"].as_str().unwrap();
        assert!(error.contains(said), "{args:?}: {error}");
    }

    let several = scratch("request-places");
    Seeded::owner()
        .alone(harness::seeded::ALICE)
        .write(&several.0, EARLY);
    let out = offline_acq(
        &several.0,
        &["refresh", "tabs", "--name", "a b", "--plan", "--json"],
    );
    let refused = sole_json(&out);
    assert_eq!(refused["kind"], "several_places", "{refused}");
    let offer = harness::offered_line(&refused["offers"][0]);
    assert!(offer.contains("refresh tabs"), "{offer}");
    let named = harness::run_argv(&several.0, &refused["offers"][0], &[]);
    assert_eq!(
        named["plan"]["basis"]["request"],
        json!({ "tabs": { "name": "a b" } }),
        "{named}"
    );
}

/// The owner's line, every tab but the map and unique tabs, is one command:
/// on a league never listed it lists, then fetches each other tab once,
/// one document over its rounds. Under a budget its text says what is
/// left, and the command it prints runs as printed and fetches what it had
/// not.
#[test]
fn every_tab_but_map_and_unique_tabs_is_one_command_and_a_budget_goes_on() {
    let world = scratch("request-run");
    let base = world.0.clone();
    let (knob, journal) = harness::journal_on(&base);
    let _daemon = login_as_mock(&base, &[(knob, journal.as_str())]);
    let but = [
        "refresh",
        "tabs",
        "--not-type",
        "MapStash",
        "--not-type",
        "UniqueStash",
    ];
    let place = ["--realm", "pc", "--league", "Standard"];

    let before = harness::sends(&base).len();
    let budget = ["--max-requests", "3"];
    let out = acq(&base, &[&but[..], &place, &budget].concat());
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let first = asked_for(&base, before);
    assert_eq!(first.len(), 3, "{first:?}");
    let next = text
        .lines()
        .last()
        .and_then(|line| line.strip_prefix("next: `"))
        .and_then(|line| line.split_once('`'))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        next.1.contains("the budget of 3 requests is spent"),
        "{text}"
    );
    let before = harness::sends(&base).len();
    let out = harness::printed(&base, next.0).output().unwrap();
    assert!(out.status.success(), "{next:?}: {out:?}");
    let second = asked_for(&base, before);
    assert_eq!(second.len(), 3, "{second:?}");
    assert!(
        second[1..].iter().all(|path| !first.contains(path)),
        "{first:?} then {second:?}"
    );

    // whole, on a league never listed
    let hardcore = ["--realm", "pc", "--league", "Hardcore"];
    let before = harness::sends(&base).len();
    let out = acq(&base, &[&but[..], &hardcore, &["--json"]].concat());
    assert!(out.status.success(), "{out:?}");
    let ran = sole_json(&out);
    assert_eq!(ran["total"], 2, "{ran}");
    assert_eq!(ran["league"], "Hardcore", "{ran}");
    let sent = asked_for(&base, before);
    let listed = sole_json(&acq(
        &base,
        &[&["tabs", "--expand", "--json"], &hardcore[..]].concat(),
    ));
    let mut wanted = vec!["/stash/Hardcore".to_string()];
    let mut left = 0;
    for tab in listed["rows"].as_array().unwrap() {
        match tab["type"].as_str().unwrap() {
            "Folder" => {}
            "MapStash" | "UniqueStash" => left += 1,
            _ => wanted.push(format!("/stash/Hardcore/{}", tab["id"].as_str().unwrap())),
        }
    }
    assert!(left > 0, "{listed}");
    let mut sorted = sent.clone();
    sorted.sort();
    wanted.sort();
    assert_eq!(sorted, wanted, "each once, and no map or unique tab");
    assert_eq!(ran["rounds"][1]["remaining_requests"], 0, "{ran}");

    // an age: run again at once it sends nothing, and its document says so
    let before = harness::sends(&base).len();
    let out = acq(
        &base,
        &[&but[..], &hardcore, &["--older-than", "1h", "--json"]].concat(),
    );
    assert!(out.status.success(), "{out:?}");
    let nothing = sole_json(&out);
    assert_eq!(nothing["total"], 1, "{nothing}");
    assert_eq!(nothing["rounds"][0]["applied"], false, "{nothing}");
    assert_eq!(asked_for(&base, before), [""; 0]);
}

/// C111 under a budget: a command whose whole cut another job holds sends
/// nothing and ends, and says what happened, by its text and by its
/// document: the job that holds it and how to wait, how many requests are
/// left, and the same command to go on to them. It says no budget is
/// spent, having sent none of it.
///
/// The job is held by the daemon's halt and by no pace: the login's three
/// sends and the listing's are the ceiling, so the daemon starts no job
/// after them (C25), however long the commands take. Its idle exit is
/// widened from the isolation list's, since a halted daemon idles out.
#[test]
fn a_command_whose_cut_another_job_holds_says_so_and_spends_no_budget() {
    let world = scratch("request-held");
    let base = world.0.clone();
    let halts = [("ACQ_MAX_SENDS", "4"), ("ACQ_IDLE_SHUTDOWN", "3600")];
    let _daemon = login_as_mock(&base, &halts);
    let place = ["--realm", "pc", "--league", "Standard"];
    let ok = |args: &[&str]| {
        let out = acq(&base, args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out
    };
    ok(&[&["stashes"][..], &place].concat());
    let status = sole_json(&ok(&["daemon", "status", "--json"]));
    assert!(status["rails"]["halted"].is_string(), "{status}");
    let one = [
        &["refresh", "tabs", "--never-fetched", "--max-requests", "1"][..],
        &place,
    ]
    .concat();
    let planned = sole_json(&ok(&[&one[..], &["--plan", "--json"]].concat()));
    let left = planned["plan"]["budget"]["left_out"].as_u64().unwrap();
    assert!(left > 1, "{planned}");
    let cut = planned["plan"]["actions"][0]["id"].as_str().unwrap();

    let params = json!({ "realm": "pc", "league": "Standard", "id": cut, "deep": false });
    let params = params.to_string();
    let submit = ["submit", "stash", "--params", &params, "--detach", "--json"];
    let holding = sole_json(&ok(&submit))["job_id"].as_u64().unwrap();

    let text = String::from_utf8_lossy(&ok(&one).stdout).into_owned();
    assert!(
        text.contains(&format!("in job {holding} (`acq result {holding} --wait")),
        "{text}"
    );
    assert!(
        text.lines().last().is_some_and(|line| {
            line.starts_with("next: `acq refresh tabs --never-fetched --max-requests 1 ")
                && line.contains(&format!(
                    "` — {left} requests left; the same command goes on"
                ))
        }),
        "{text}"
    );

    let ran = sole_json(&ok(&[&one[..], &["--json"]].concat()));
    assert_eq!(ran["total"], 1, "{ran}");
    let round = &ran["rounds"][0];
    assert_eq!(
        (&round["applied"], &round["requests"]),
        (&json!(false), &json!(0))
    );
    assert_eq!(round["spent"][0]["job_id"], holding, "{ran}");
    assert_eq!(round["left_out"], left, "{ran}");
    let offers = round["offers"].as_array().unwrap();
    let again = harness::offered_line(offers.last().unwrap());
    assert!(again.contains("refresh tabs --never-fetched"), "{again}");
    let holding = sole_json(&ok(&["status", &holding.to_string(), "--json"]));
    assert_eq!(holding["state"], "waiting", "{holding}");
}

/// C38: `--plan --json` sends nothing, and its document applied through
/// `acq refresh --apply=FILE` is exactly its requests, in one round;
/// applied again it sends nothing new, and is never compiled again, so the
/// pages its first apply revealed stay unasked for. Cut by a budget, its
/// apply offers the request's command.
#[test]
fn a_requests_plan_file_is_one_round_and_is_applied_once() {
    let world = scratch("request-file");
    let base = world.0.clone();
    let (knob, journal) = harness::journal_on(&base);
    let _daemon = login_as_mock(&base, &[(knob, journal.as_str())]);
    let listed = acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"]);
    assert!(listed.status.success(), "{listed:?}");
    let before = harness::sends(&base).len();
    let saved = |name: &str, args: &[&str]| {
        let out = acq(
            &base,
            &[&["refresh", "tabs", "--plan", "--json"], args].concat(),
        );
        assert!(out.status.success(), "{out:?}");
        let file = base.join(name);
        std::fs::write(&file, &out.stdout).unwrap();
        let planned = sole_json(&out);
        let requests = planned["plan"]["logical_requests"].as_u64().unwrap();
        (format!("--apply={}", file.display()), requests)
    };
    let (whole, requests) = saved("maps.json", &["--type", "MapStash", "--pages"]);
    let (cut, _) = saved("cut.json", &["--name", "old", "--max-requests", "2"]);
    assert_eq!(asked_for(&base, before), [""; 0], "a plan sends nothing");

    let applied = sole_json(&acq(&base, &["refresh", &whole, "--json"]));
    assert_eq!(applied["outcome"], "success", "{applied}");
    let sent = asked_for(&base, before);
    assert_eq!(sent.len() as u64, requests, "{sent:?}");
    assert!(
        sent.contains(&"/stash/Standard/maps".to_string()),
        "{sent:?}"
    );

    let again = sole_json(&acq(&base, &["refresh", &whole, "--json"]));
    assert_eq!(again["applied"], false, "{again}");
    assert_eq!(again["spent"].as_array().map(Vec::len), Some(sent.len()));
    assert_eq!(asked_for(&base, before), sent, "nothing new");

    let out = acq(&base, &["refresh", &cut]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{out:?}");
    assert!(
        text.contains("applying 1 request (1 more left out by the budget)")
            && text.contains("next: `acq refresh tabs --name old --max-requests 2 --account"),
        "{text}"
    );
    // it sent one of the two its budget allows, and says no budget is spent
    assert!(!text.contains("requests is spent"), "{text}");
}
