//! The plan→apply→replan loop at process level: a real daemon over the
//! in-process mock provider, a scripted browserless login, and the CLI as the
//! only interface — the loop must *close*: each apply executes exactly its
//! plan's actions (C38, C43: one child per tuple, `children.done` equals
//! `requests`), discovery (substash stubs) waits for the next plan instead of
//! expanding the current one, a budget given where a plan is compiled keeps its
//! first N and its next step carries the budget, while a plan file refuses one
//! (C42, the cut where compiled), and after a bootstrap listing plus two
//! reconciliation cycles the plan is empty. The policy names tabs and
//! characters together: both listings in the bootstrap cycle, both facets'
//! fetches in the next, and the character facts on record at the end.
//!
//! Slow-ish on purpose (one daemon, ~21 mock sends, real waits): this is
//! the one test that proves the whole slice through the real binaries.

use std::path::{Path, PathBuf};

use acquisition_plan::{RefreshAction, RefreshPlan};
use serde_json::{Value, json};

use crate::harness;

use harness::{Transcript, acq, golden, login_as_mock, sole_json};

/// `refresh --plan --json`'s `plan` as the planner's own validated
/// envelope — what stdout carries is what apply can trust.
fn plan(base: &Path) -> RefreshPlan {
    let out = acq(base, &["refresh", "--plan", "--json"]);
    assert!(out.status.success(), "{out:?}");
    RefreshPlan::from_value(&sole_json(&out)["plan"]).expect("stdout's `plan` is a valid envelope")
}

/// Apply and return the parent job's successful payload.
fn apply(base: &Path, args: &[&str]) -> Value {
    let out = acq(base, args);
    assert!(out.status.success(), "{out:?}");
    let outcome = sole_json(&out);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    outcome["payload"].clone()
}

#[test]
fn the_plan_apply_replan_loop_closes_against_the_mock() {
    let scratch = harness::scratch("al");
    let base = scratch.0.clone();

    let _daemon = login_as_mock(&base, &[]);
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}"#,
            "--json",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["revision"], json!(1));

    // Cycle 1 — never listed on either route: the plan is the two
    // listings alone (no membership authority without a basis), and
    // applying it runs exactly two requests.
    let first = plan(&base);
    assert!(
        matches!(
            first.actions[..],
            [
                RefreshAction::ListStashes { .. },
                RefreshAction::ListCharacters { .. }
            ]
        ),
        "{:?}",
        first.actions
    );
    let payload = apply(&base, &["refresh", "--apply", "--json"]);
    assert_eq!(payload["requests"], json!(2));
    assert_eq!(payload["children"]["done"], json!(2));

    // The plan names its account by its id on the socket: its quote was
    // asked and answered under the plan's id, and the apply's parent and
    // each fetch it submitted carry that id as their account.
    let id = first.account_uuid.as_str();
    assert_eq!(id, harness::indexed_id(&base, "ExileTester"));
    let quoted = first.quote.as_ref().expect("the daemon quoted the plan");
    assert_eq!(quoted.account.as_deref(), Some(id));
    let listed = sole_json(&acq(&base, &["jobs", "--all", "--json"]));
    let applied: Vec<&Value> = listed["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|job| job["kind"] == "apply" || job["parent"].is_u64())
        .collect();
    assert_eq!(applied.len(), 3, "the parent and its two fetches: {listed}");
    for job in applied {
        assert_eq!(job["account"], id, "{job}");
    }

    // Cycle 2 — both listings are on record: every listed tab wants its
    // first fetch (the mock lists 5 top-level tabs plus 2 folder children;
    // the folder itself is skipped, never fetched), so does each of the
    // mock's 2 pc characters, and nothing re-lists.
    let second = plan(&base);
    assert_eq!(second.logical_requests, 9, "{:?}", second.actions);
    let (tabs, characters): (Vec<_>, Vec<_>) = second
        .actions
        .iter()
        .partition(|a| matches!(a, RefreshAction::FetchTab { .. }));
    assert_eq!(tabs.len(), 7, "{:?}", second.actions);
    assert!(
        characters
            .iter()
            .all(|a| matches!(a, RefreshAction::FetchCharacter { .. }))
            && characters.len() == 2,
        "{:?}",
        second.actions
    );

    // The reviewed-envelope path: apply the exact plan that was printed.
    // A file's budget was given where it was compiled, so a budget beside
    // a file is refused, to plan and to apply alike, before anything runs.
    let reviewed = base.join("cycle2.json");
    std::fs::write(&reviewed, serde_json::to_vec(&second).unwrap()).unwrap();
    let plan_arg = format!("--plan={}", reviewed.display());
    let apply_arg = format!("--apply={}", reviewed.display());
    let mut refusals = Transcript::new(&base);
    for file_arg in [&plan_arg, &apply_arg] {
        let out = refusals.run(
            &["refresh", file_arg, "--max-requests", "1"],
            &["given where it was compiled"],
        );
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
    }
    let out = refusals.run(
        &["refresh", &apply_arg, "--to-end"],
        &["a plan file is applied exactly as it is"],
    );
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    golden(
        file!(),
        "what_a_plan_file_is_applied_without_is_refused",
        &refusals,
    );
    assert_eq!(plan(&base).logical_requests, 9);
    let payload = apply(&base, &["refresh", &apply_arg, "--json"]);
    assert_eq!(payload["requests"], json!(9));
    assert_eq!(payload["children"]["done"], json!(9));

    // The character facts landed under the id-keyed rows: both fetched,
    // with items, readable with no daemon.
    let out = acq(&base, &["store", "characters", "--realm", "pc", "--json"]);
    assert!(out.status.success(), "{out:?}");
    // one document (C149): the counts beside the rows
    let listed = sole_json(&out);
    assert_eq!(listed["characters"], 2, "{listed}");
    assert_eq!(listed["fetched"], 2, "{listed}");
    let rows = listed["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2, "{rows:?}");
    for row in rows {
        assert!(row["fetched_at"].is_i64(), "{row}");
        assert!(row["item_count"].as_i64().unwrap() > 0, "{row}");
    }

    // Cycle 3 — fetching the map/unique parents landed their substash
    // stubs, so discovery arrives one plan later (never as an expansion of
    // the plan that discovered it): 7 substashes, fetched under their
    // parents.
    let third = plan(&base);
    assert_eq!(third.logical_requests, 7, "{:?}", third.actions);
    assert!(
        third
            .actions
            .iter()
            .all(|a| matches!(a, RefreshAction::FetchSubstash { .. })),
        "{:?}",
        third.actions
    );

    // C42: a budget given to the compile keeps the plan's first N. Under
    // 3, the plan says it kept 3 and left 4 out, and its next step,
    // run as printed, carries the budget and sends 3.
    let mut budgeted = Transcript::new(&base);
    let out = budgeted.run(
        &["refresh", "--plan", "--max-requests", "3"],
        &["3 requests:", "4 more left out", "--max-requests 3"],
    );
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let next = stdout
        .lines()
        .find_map(|line| line.strip_prefix("next: "))
        .expect("the plan prints its next step");
    let out = harness::printed(&base, next).output().unwrap();
    assert!(out.status.success(), "{next}: {out:?}");
    let applied = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        applied.contains("applying 3 requests (4 more left out by the budget) as job")
            && applied.contains("3 requests (jobs ")
            && applied.contains("), 3 done")
            // the apply's own next step plans again under the budget
            && applied.contains("`acq refresh --plan --max-requests 3 --account ExileTester"),
        "{next}: {applied}"
    );
    // A bare apply under 1 sends the first of the 4 left, and its last
    // line counts the 3 left in all beside a command that plans the
    // first 1 of them.
    let out = budgeted.run(
        &["refresh", "--apply", "--max-requests", "1"],
        &[
            "applying 1 request (3 more left out by the budget) as job",
            "3 requests more are planned now in all, and that command plans the first 1 of them",
            "`acq refresh --plan --max-requests 1 --account ExileTester",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    // A bare apply under 2 compiles the 3 left and sends their first 2,
    // its answer saying the 1 it left out beside what it skipped.
    let out = acq(
        &base,
        &["refresh", "--apply", "--max-requests", "2", "--json"],
    );
    assert!(out.status.success(), "{out:?}");
    let doc = sole_json(&out);
    assert_eq!(doc["outcome"], json!("success"), "{doc}");
    assert_eq!(doc["payload"]["requests"], json!(2), "{doc}");
    assert_eq!(doc["payload"]["children"]["done"], json!(2), "{doc}");
    assert_eq!(doc["left_out"], json!(1), "{doc}");
    assert_eq!(doc["remaining_requests"], json!(1), "{doc}");
    // A budget over what is left leaves nothing out, and says so.
    let out = budgeted.run(
        &["refresh", "--plan", "--max-requests", "5"],
        &["1 request:", "budget: up to 5 requests; nothing left out"],
    );
    assert!(out.status.success(), "{out:?}");
    // A reviewed plan compiled under a budget, whose policy then moved,
    // is refused, and the plan it offers again carries its budget, in
    // the words and in the document's offer.
    let out = acq(
        &base,
        &["refresh", "--plan", "--max-requests", "1", "--json"],
    );
    assert!(out.status.success(), "{out:?}");
    let budgeted_file = base.join("budgeted.json");
    std::fs::write(&budgeted_file, sole_json(&out).to_string()).unwrap();
    let out = acq(
        &base,
        &[
            "policy",
            "set",
            r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}"#,
            "--json",
        ],
    );
    assert_eq!(sole_json(&out)["revision"], json!(2), "{out:?}");
    let budgeted_arg = format!("--apply={}", budgeted_file.display());
    let again =
        "acq refresh --plan --max-requests 1 --account ExileTester --realm pc --league Standard";
    let out = budgeted.run(&["refresh", &budgeted_arg], &[again]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let out = acq(&base, &["refresh", &budgeted_arg, "--json"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let refused = sole_json(&out);
    assert_eq!(
        harness::offered_line(&refused["offers"][0]),
        again,
        "{refused}"
    );
    golden(file!(), "a_plan_under_a_budget", &budgeted);
    let payload = apply(&base, &["refresh", "--apply", "--json"]);
    assert_eq!(payload["children"]["done"], json!(1));

    // Cycle 4 — closed: everything covered is fresh on both facets, and
    // the no-op apply spends nothing.
    let fourth = plan(&base);
    assert!(fourth.actions.is_empty(), "{:?}", fourth.actions);
    assert_eq!(
        fourth.skipped_characters.len(),
        2,
        "{:?}",
        fourth.skipped_characters
    );
    let out = acq(&base, &["refresh", "--apply", "--json"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(sole_json(&out)["requests"], json!(0));

    // `--characters` is a selection too (C76, one door: retired, its rule
    // and reason at `acquisition-plan/unit/tests/lib.rs`): the realm's
    // character listing and the one character named by its id, fresh as it
    // is, applied through the same apply kind
    let id = rows[0]["id"].as_str().expect("a character's id");
    let payload = apply(&base, &["refresh", "--characters", id, "--json"]);
    assert_eq!(payload["requests"], json!(2));
    assert_eq!(payload["children"]["done"], json!(2));
    // …and under a budget of 1 it keeps the listing, which ranks first,
    // and says it left the character out: a selection's answer has no
    // `remaining_requests` to say it (C42).
    let out = acq(
        &base,
        &[
            "refresh",
            "--characters",
            id,
            "--max-requests",
            "1",
            "--json",
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let doc = sole_json(&out);
    assert_eq!(doc["outcome"], json!("success"), "{doc}");
    assert_eq!(doc["payload"]["requests"], json!(1), "{doc}");
    assert_eq!(doc["payload"]["children"]["done"], json!(1), "{doc}");
    assert_eq!(doc["left_out"], json!(1), "{doc}");

    let out = acq(&base, &["daemon", "stop"]);
    assert!(out.status.success(), "{out:?}");
}

/// A failed apply prints in the daemon's own words, its count sentence,
/// and the rows of the failed children its tally lists (C23), through
/// the real pair of binaries. The failure is one GGG gave, sent and in
/// the journal: the plan's fetch of the plain tab `dump` is edited into
/// one of a substash under it, which the stored rows cannot refuse (a
/// plain tab names none, C164) and the mock answers 404.
#[test]
fn a_failed_apply_counts_its_failed_requests_from_the_daemons_own_words() {
    let scratch = harness::scratch("af");
    let base = scratch.0.clone();

    let (knob, journal) = harness::journal_on(&base);
    let _daemon = login_as_mock(&base, &[(knob, journal.as_str())]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    assert!(
        acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );
    let mut plan = sole_json(&acq(&base, &["refresh", "--plan", "--json"]))["plan"].clone();
    let planned = plan["logical_requests"].as_u64().expect("a count");
    assert!(planned > 1, "{plan}");
    let dump = plan["actions"]
        .as_array_mut()
        .expect("actions")
        .iter_mut()
        .find(|action| action["id"] == "dump")
        .expect("the plain tab's fetch");
    dump["action"] = json!("fetch_substash");
    dump["parent"] = json!("dump");
    dump["id"] = json!("no-such-substash");
    // The quote names each job it priced, and a plan whose actions no
    // longer match it is refused as malformed: it goes with the edit.
    plan.as_object_mut().unwrap().shift_remove("quote");
    let file = base.join("plan.json");
    std::fs::write(&file, plan.to_string()).unwrap();

    // Stays a literal: a failed apply prints the daemon log's path, whose
    // directory is the world's hash, which no golden rule normalises.
    // The failure's report is on stderr, as `acq result` prints it below
    // (one stream for a failed job's report on both verbs); stdout
    // keeps the submission and what the store took.
    let out = acq(&base, &["refresh", &format!("--apply={}", file.display())]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stop = acq(&base, &["daemon", "stop"]);
    assert_eq!(out.status.code(), Some(1), "{stdout}{said}");
    assert!(
        said.contains(&format!(
            "failed: 1 of {planned} child jobs failed, {} done\n",
            planned - 1
        )),
        "stdout: {stdout}\nstderr: {said}"
    );
    assert!(said.contains("daemon log: "), "{said}");
    assert!(!stdout.contains("failed"), "{stdout}");
    assert!(stop.status.success(), "{stop:?}");
    // The failed child's row, under the daemon's sentence: GGG's 404,
    // the one request the journal holds for it.
    assert!(said.contains("dump/no-such-substash"), "{said}");
    let sent: Vec<_> = harness::sends(&base)
        .into_iter()
        .filter(|send| send.method == "GET" && send.path.ends_with("/dump/no-such-substash"))
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(sent[0].status, Some(404), "{sent:?}");

    // With the daemon stopped, the parent's result read from the ledger
    // prints the same: the daemon's sentence and the failed child's row
    // (C45), and its JSON details the child (C23).
    let parent = stdout
        .split("as job ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .expect("the applying line names the job")
        .to_string();
    let read_back = format!(
        "failed: 1 of {planned} child jobs failed, {} done",
        planned - 1
    );
    let mut t = Transcript::new(&base);
    let out = t.run(&["result", &parent], &[&read_back, "dump/no-such-substash"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let told = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        told.contains(&format!(
            "job {parent} failed: 1 of {planned} child jobs failed, {} done",
            planned - 1
        )),
        "{told}"
    );
    assert!(told.contains("dump/no-such-substash"), "{told}");
    golden(file!(), "a_failed_applys_result_from_the_ledger", &t);
    let doc = sole_json(&acq(&base, &["result", &parent, "--json"]));
    let failed = doc["failed_children"].as_array().expect("failed_children");
    assert_eq!(failed.len(), 1, "{doc}");
    assert_eq!(
        failed[0]["job_id"], doc["children"]["failed_ids"][0],
        "{doc}"
    );
    assert!(failed[0]["error"].is_string(), "{doc}");
}

/// C38 (a plan is binding): a saved plan carries its place, so its text and
/// its apply run unasked where the facts and the policy hold several, and
/// the apply's document says the place. The same verbs with no file are
/// refused there.
#[test]
fn c235_a_saved_plan_is_read_and_applied_in_its_own_place_among_several() {
    let scratch = harness::scratch("ps");
    let base = scratch.0.clone();
    let _daemon = login_as_mock(&base, &[]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600},"Hardcore":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    for league in ["Standard", "Hardcore"] {
        let listed = acq(&base, &["stashes", "--league", league]);
        assert!(listed.status.success(), "{listed:?}");
    }
    let facts = sole_json(&acq(&base, &["tabs", "--json"]));
    assert_eq!(facts["kind"], "several_places", "the facts: {facts}");
    let plan = acq(
        &base,
        &[
            "refresh",
            "--plan",
            "--league",
            "Hardcore",
            "--max-requests",
            "2",
            "--json",
        ],
    );
    assert!(plan.status.success(), "{plan:?}");
    let saved = base.join("hardcore.json");
    std::fs::write(&saved, &plan.stdout).unwrap();

    for verb in ["--plan", "--apply"] {
        let bare = sole_json(&acq(&base, &["refresh", verb, "--json"]));
        assert_eq!(bare["kind"], "several_places", "{verb}: {bare}");
    }
    let file = |verb: &str| format!("{verb}={}", saved.display());
    let read = sole_json(&acq(&base, &["refresh", &file("--plan"), "--json"]));
    assert_eq!(read["plan"]["league"], "Hardcore", "{read}");
    // a place named beside the file is checked against its own
    for verb in ["--plan", "--apply"] {
        for (flag, other) in [("--league", "Standard"), ("--realm", "xbox")] {
            let out = acq(&base, &["refresh", &file(verb), flag, other, "--json"]);
            let said = sole_json(&out);
            assert!(
                said["error"].as_str().is_some_and(|e| {
                    e.starts_with(&format!("{flag} {other} conflicts with the plan's"))
                }),
                "{verb} {flag}: {said}"
            );
        }
    }
    // applied, then met spent: each document says the place
    for key in ["applied", "spent"] {
        let out = acq(&base, &["refresh", &file("--apply"), "--json"]);
        assert!(out.status.success(), "{key}: {out:?}");
        let doc = sole_json(&out);
        assert_eq!(
            (&doc["realm"], &doc["league"]),
            (&json!("pc"), &json!("Hardcore")),
            "{key}: {doc}"
        );
        let spent = doc["spent"].as_array().map(Vec::len);
        match key {
            "applied" => assert!(doc["job_id"].is_u64() && spent == Some(0), "{doc}"),
            _ => assert!(doc["applied"] == false && spent == Some(2), "{doc}"),
        }
    }
}

/// An apply whose daemon is halted ends naming the halt (C25, C218), and
/// at the terminal the command that reads the job it leaves on disk: the
/// apply's own wait, beside `submit`'s (`world.rs`). The setup's four
/// sends (the login's three and the listing) are the daemon's ceiling, so
/// it halts on the last and the apply's fetches wait.
#[test]
fn an_apply_under_a_halted_daemon_ends_naming_the_halt_and_jobs() {
    let scratch = harness::scratch("ah");
    let base = scratch.0.clone();
    let _daemon = login_as_mock(&base, &[("ACQ_MAX_SENDS", "4")]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    assert!(
        acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );

    let out = acq(&base, &["refresh", "--apply"]);
    let said = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        said.contains("the daemon halted (ceiling: 4 of 4")
            && said.contains("waits on disk for it, and `jobs` reads it"),
        "{said}"
    );

    // the parent it leaves, its requests counted in both densities
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let parent = stdout
        .split("as job ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .expect("the applying line names the job");
    let doc = sole_json(&acq(&base, &["status", parent, "--json"]));
    let waiting = &doc["children"]["waiting"];
    assert!(
        doc["id"] == json!(parent.parse::<u64>().unwrap())
            && waiting.as_u64() > Some(0)
            && *waiting == doc["children"]["total"],
        "{doc}"
    );
    let status = acq(&base, &["status", parent]);
    let text = String::from_utf8_lossy(&status.stdout).into_owned();
    assert!(
        text.contains(&format!(
            "job {parent}: 0/{waiting} done, {waiting} waiting\n"
        )),
        "{text}"
    );
    assert!(acq(&base, &["daemon", "stop"]).status.success());
}

/// C231's world for [`c231_an_apply_whose_stored_facts_dropped_a_tab_and_a_substash_ends_done_naming_them`]:
/// a logged-in mock account, its daemon journaling, whose saved plan
/// names a tab `gone` and a substash `m-gone` under the map tab, which
/// an old listing and an old body of the map tab, seeded through the
/// store crate, named when it was compiled. The listing and the map tab
/// are then fetched again from the mock, which serves neither. The
/// scratch, its base, the daemon's guard and the plan's file.
fn a_world_whose_saved_plan_names_a_dropped_tab_and_substash(
    tag: &str,
) -> (harness::Scratch, PathBuf, harness::StopOnDrop, PathBuf) {
    use acquisition_store::{Endpoint, FactsWriter};
    let scratch = harness::scratch(tag);
    let base = scratch.0.clone();
    let (knob, journal) = harness::journal_on(&base);
    let daemon = login_as_mock(&base, &[(knob, journal.as_str())]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());

    // what the account's facts said weeks ago
    let dir = base.join("store").join("mock");
    let mut store =
        FactsWriter::open(&acquisition_store::index::account_path(&dir, "ExileTester")).unwrap();
    let at = harness::now() - 23 * 86_400;
    let tab = |id: &str, kind: &str, index: usize| json!({ "id": id, "name": id, "type": kind, "index": index });
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ tab("cur1", "CurrencyStash", 0), tab("maps", "MapStash", 1),
                                  tab("gone", "PremiumStash", 2) ] }),
            at,
        )
        .unwrap();
    let sub = |id: &str| json!({ "id": id, "name": "", "type": "MapStash", "parent": "maps", "metadata": { "items": 1 } });
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "maps".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "maps" }),
            200,
            &json!({ "stash": { "id": "maps", "name": "Maps", "type": "MapStash", "items": [],
                                "children": [sub("m001"), sub("m-gone")] } }),
            at,
        )
        .unwrap();
    drop(store);

    // the saved plan names both
    let plan = sole_json(&acq(&base, &["refresh", "--plan", "--json"]))["plan"].clone();
    let named = |id: &str| {
        plan["actions"]
            .as_array()
            .expect("actions")
            .iter()
            .any(|action| action["id"] == id)
    };
    assert!(named("gone") && named("m-gone"), "{plan}");
    let file = base.join("plan.json");
    std::fs::write(&file, plan.to_string()).unwrap();

    // the listing and the map tab fetched again: GGG names neither now
    let out = acq(&base, &["refresh", "--tabs", "maps", "--json"]);
    assert!(out.status.success(), "{out:?}");
    (scratch, base, daemon, file)
}

/// C231 (a moot job ends skipped), through the real pair of binaries
/// over the ordinary mock, in two worlds whose saved plan names a tab
/// and a substash the account's stored facts no longer name
/// ([`a_world_whose_saved_plan_names_a_dropped_tab_and_substash`]). The
/// saved plan applies: its fetches of the two are skipped, never sent,
/// and the apply ends done, exit 0, its report naming both with why
/// (the golden); `refresh --apply --json`, in the second world, carries
/// them as `skipped_children` beside the tally that counts and names
/// them. `acq jobs` counts them skipped, and `acq result`, of the apply
/// and of a skipped child, reads the same once the daemon stops.
#[test]
fn c231_an_apply_whose_stored_facts_dropped_a_tab_and_a_substash_ends_done_naming_them() {
    // the apply's own JSON, field by field
    let (_scratch, base, _daemon, file) =
        a_world_whose_saved_plan_names_a_dropped_tab_and_substash("skj");
    let apply = format!("--apply={}", file.display());
    let out = acq(&base, &["refresh", &apply, "--json"]);
    assert!(out.status.success(), "{out:?}");
    let doc = sole_json(&out);
    assert_eq!(doc["outcome"], json!("success"), "{doc}");
    let tally = &doc["payload"]["children"];
    assert_eq!(
        (&tally["done"], &tally["skipped"]),
        (&json!(2), &json!(2)),
        "{doc}"
    );
    let rows = doc["skipped_children"]
        .as_array()
        .expect("skipped_children");
    let ids: Vec<Value> = rows.iter().map(|row| row["job_id"].clone()).collect();
    assert_eq!(Value::Array(ids), tally["skipped_ids"], "{doc}");
    let mut targets: Vec<&str> = rows
        .iter()
        .filter_map(|row| row["target"].as_str())
        .collect();
    targets.sort_unstable();
    assert_eq!(targets, ["Standard/gone", "Standard/maps/m-gone"], "{doc}");
    assert!(
        rows.iter().all(|row| row["kind"] == "stash"
            && row["reason"]
                .as_str()
                .is_some_and(|r| r.starts_with("not sent: ") && r.contains("that stands"))),
        "{doc}"
    );
    assert_eq!(doc.get("failed_children"), None, "{doc}");

    let (_scratch, base, daemon, file) =
        a_world_whose_saved_plan_names_a_dropped_tab_and_substash("sk");
    let mut t = Transcript::new(&base);
    let reason = "names no tab \"gone\" that stands";
    let apply = format!("--apply={}", file.display());
    let out = t.run(
        &["refresh", &apply],
        &[
            "2 skipped, which the account's stored listing does not name",
            "Standard/gone",
            "Standard/maps/m-gone",
            reason,
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let parent = stdout
        .split("as job ")
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .expect("the applying line names the job")
        .to_string();
    // the table names each client's pid, so it is read here, not held
    // by the golden
    let jobs = acq(&base, &["jobs"]);
    assert!(jobs.status.success(), "{jobs:?}");
    let table = String::from_utf8_lossy(&jobs.stdout);
    assert!(table.contains(" done, 2 skipped\n"), "{table}");

    // the listing landed, and nothing was asked of either target
    let sends = harness::sends(&base);
    assert!(
        sends.iter().any(|send| send.method == "GET"
            && send.path.ends_with("/stash/Standard")
            && send.status == Some(200)),
        "{sends:?}"
    );
    for unsent in ["/gone", "/m-gone"] {
        assert!(
            sends.iter().all(|send| !send.path.ends_with(unsent)),
            "{unsent} was sent: {sends:?}"
        );
    }

    // the JSON: the tally counts and names them, and `skipped_children`
    // details each with its reason
    let doc = sole_json(&acq(&base, &["result", &parent, "--json"]));
    assert_eq!(doc["outcome"], json!("success"), "{doc}");
    let tally = &doc["payload"]["children"];
    assert_eq!(tally["skipped"], json!(2), "{doc}");
    let skipped = doc["skipped_children"]
        .as_array()
        .expect("skipped_children");
    let ids: Vec<&Value> = skipped.iter().map(|row| &row["job_id"]).collect();
    assert_eq!(
        Value::Array(ids.into_iter().cloned().collect()),
        tally["skipped_ids"],
        "{doc}"
    );
    let gone = skipped
        .iter()
        .find(|row| row["target"] == "Standard/gone")
        .expect("the tab's row");
    assert!(gone["reason"].as_str().unwrap().contains(reason), "{doc}");
    let child = gone["job_id"].to_string();
    let listed = sole_json(&acq(&base, &["jobs", "--json"]));
    assert_eq!(listed["by_state"]["skipped"], json!(2), "{listed}");

    // a skipped child's own result: its reason, exit 0
    let own = t.run(&["result", &child], &["skipped: not sent: ", reason]);
    assert!(own.status.success(), "{own:?}");
    let child_doc = sole_json(&acq(&base, &["result", &child, "--json"]));
    assert_eq!(child_doc["outcome"], json!("skipped"), "{child_doc}");
    assert!(
        child_doc["reason"].as_str().unwrap().contains(reason),
        "{child_doc}"
    );

    // read the same from the ledger once the daemon has stopped
    let live = [
        acq(&base, &["result", &parent]),
        acq(&base, &["result", &child]),
    ];
    let stop = acq(&base, &["daemon", "stop"]);
    assert!(stop.status.success(), "{stop:?}");
    drop(daemon);
    for (args, live) in [[&parent], [&child]].iter().zip(live) {
        let read = acq(&base, &["result", args[0]]);
        assert_eq!(read.status.code(), Some(0), "{read:?}");
        assert_eq!(read.stdout, live.stdout, "acq result {}", args[0]);
    }
    golden(
        file!(),
        "an_apply_that_skipped_a_dropped_tab_and_substash",
        &t,
    );
}

/// C190 (a run of failed answers closes its lane) with C216 (the ladder):
/// an apply over a route closed at the cap waits, its progress line saying
/// the closure in the status's words and when the trial goes, and the
/// status lists it. The closure is staged in the world's closures file at
/// the cap, its trial an hour off, where a daemon keeps it across
/// lifetimes. That nothing but its trial's answer opens it is the
/// daemon's to hold (`only_the_trials_answer_changes_a_closure`); the apply is
/// ended by the test. The test waits on the apply's own output under the
/// harness's deadline, never on a sleep's length.
#[test]
fn c190_an_apply_over_a_route_closed_at_the_cap_waits_saying_the_closure() {
    use std::io::BufRead as _;
    let scratch = harness::scratch("acl");
    let base = scratch.0.clone();
    let login = login_as_mock(&base, &[]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    assert!(
        acq(&base, &["stashes", "--realm", "pc", "--league", "Standard"])
            .status
            .success()
    );
    assert!(acq(&base, &["daemon", "stop"]).status.success());
    while sole_json(&acq(&base, &["daemon", "status", "--json"]))["running"] != false {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // The daemon the login started is stopped; the next is this test's.
    drop(login);
    let now = harness::now();
    // the route is filed under the account's id, as every key is
    let id = harness::indexed_id(&base, "ExileTester");
    std::fs::write(
        base.join("store").join("mock").join("closures.json"),
        format!(
            r#"{{"closures":[{{"kind":"run","routes":["stash@{id}"],"since":{now},"secs":3600,"until":{}}}]}}"#,
            now + 3600
        ),
    )
    .unwrap();
    // A login again, its daemon reading the staged state at its start.
    let _daemon = login_as_mock(&base, &[]);

    // The harness's guard: killed and reaped on any way out, a failed
    // deadline's included.
    let mut apply = harness::Proc(
        harness::command(&base, &["refresh", "--apply"])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawning the apply"),
        harness::acq_exe().to_path_buf(),
    );
    let stderr = apply.0.stderr.take().expect("piped stderr");
    let (lines, read) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stderr)
            .lines()
            .map_while(Result::ok)
        {
            if lines.send(line).is_err() {
                return;
            }
        }
    });
    let closed = loop {
        let line = read
            .recv_timeout(harness::HANG)
            .expect("the apply drew a progress line naming the closure");
        if line.contains("; closed: ") {
            break line;
        }
    };
    let closure = format!("closed: stash@{id} — a run: ");
    for words in [
        closure.as_str(),
        " for 60m; until ~",
        "m from now, when one send goes as its trial",
    ] {
        assert!(closed.contains(words), "lacks {words:?}: {closed}");
    }
    // Still waiting: the apply has not ended, and its fetches wait.
    assert!(
        apply.0.try_wait().expect("the apply's state").is_none(),
        "the apply ended over a closed route"
    );
    let status = sole_json(&acq(&base, &["daemon", "status", "--json"]));
    assert!(
        status["jobs_waiting"].as_u64().is_some_and(|n| n > 0),
        "its fetches wait: {status}"
    );
    let closures = &status["rails"]["closures"];
    assert_eq!(closures[0]["kind"], json!("run"), "{status}");
    assert_eq!(
        closures[0]["routes"],
        json!([format!("stash@{id}")]),
        "{status}"
    );
    assert_eq!(closures[0]["until"], json!(now + 3600), "{status}");
    drop(apply);
    assert!(acq(&base, &["daemon", "stop"]).status.success());
}

/// C149 and C232: `refresh --apply --to-end` answers one document, each
/// apply's own under `rounds` and counted, the last alone offering what is
/// left; its exit is the last apply's.
#[test]
fn a_refresh_to_its_end_is_one_document_of_its_applies() {
    let scratch = harness::scratch("te");
    let base = scratch.0.clone();
    // a daemon whose one instant is before the commands', under a policy
    // whose age is nothing: every fact is stale, so something is always left
    let earlier = (harness::now() - 60).to_string();
    let _daemon = login_as_mock(&base, &[("ACQ_NOW", &earlier)]);
    // the mock holds no Nope
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":0},"Nope":{"tabs":"all","max_age_seconds":0}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    let to_end = |league: &str| {
        let out = acq(
            &base,
            &[
                "refresh", "--apply", "--to-end", "--league", league, "--json",
            ],
        );
        let document = sole_json(&out);
        let rounds = document["rounds"].as_array().expect("rounds").clone();
        assert_eq!(document["total"], json!(rounds.len()), "{document}");
        assert_eq!(
            (&document["realm"], &document["league"]),
            (&json!("pc"), &json!(league)),
            "{document}"
        );
        (out.status.code(), rounds)
    };

    let (exit, rounds) = to_end("Standard");
    assert_eq!(exit, Some(0));
    assert!(rounds.len() > 1, "{rounds:?}");
    let last = rounds.len() - 1;
    for (n, round) in rounds.iter().enumerate() {
        assert_eq!(round["outcome"], json!("success"), "{round}");
        let plans = round["offers"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|offer| harness::offered_line(offer).starts_with("acq refresh --plan"));
        assert_eq!(plans, n == last, "round {n} of {last}: {round}");
    }

    let (exit, rounds) = to_end("Nope");
    assert_eq!(exit, Some(1), "{rounds:?}");
    assert_eq!(rounds.len(), 1, "{rounds:?}");
    assert_eq!(rounds[0]["outcome"], json!("failure"), "{rounds:?}");
}

/// C11 and C232: a refresh to its end that meets a fault after a round has
/// landed answers one failure document, its `error` and `kind` as any
/// other's, which holds the rounds that ran, counted; its exit is a
/// failure's. The fault is staged as the daemon's ceiling: the login's
/// sends and the tab list's, and the second round is held.
#[test]
fn a_refresh_to_its_end_that_meets_a_fault_keeps_the_rounds_that_ran() {
    let scratch = harness::scratch("tef");
    let base = scratch.0.clone();
    let _daemon = login_as_mock(&base, &[("ACQ_MAX_SENDS", "4")]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    let out = acq(&base, &["refresh", "--apply", "--to-end", "--json"]);
    let document = sole_json(&out);
    assert_eq!(out.status.code(), Some(1), "{document}");
    assert!(document["error"].is_string(), "{document}");
    assert!(document["kind"].is_string(), "{document}");
    assert_eq!(
        (&document["total"], &document["realm"], &document["league"]),
        (&json!(1), &json!("pc"), &json!("Standard")),
        "{document}"
    );
    assert_eq!(
        document["rounds"].as_array().map(Vec::len),
        Some(1),
        "{document}"
    );
    assert_eq!(
        document["rounds"][0]["outcome"],
        json!("success"),
        "{document}"
    );
    assert!(
        document["rounds"][0]["store_changes"].is_object(),
        "{document}"
    );
}

/// C11 and C232: a refresh to its end whose next plan is refused after a
/// round has landed answers one failure document that holds the rounds
/// that ran, counted. The policy is cleared once the first apply's job
/// exists: whichever round the clear lands in, the plan after it is
/// refused, so how many ran is not asserted. It takes about 1.1 s.
#[test]
fn a_refresh_to_its_end_whose_next_plan_is_refused_keeps_the_rounds_that_ran() {
    let scratch = harness::scratch("ter");
    let base = scratch.0.clone();
    let _daemon = login_as_mock(&base, &[]);
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    assert!(acq(&base, &["policy", "set", policy]).status.success());
    let mut refresh = harness::Proc(
        harness::command(&base, &["refresh", "--apply", "--to-end", "--json"])
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("spawning the refresh"),
        harness::acq_exe().to_path_buf(),
    );
    let deadline = std::time::Instant::now() + harness::HANG;
    loop {
        let listed = sole_json(&acq(&base, &["jobs", "--all", "--json"]));
        let jobs = listed["rows"].as_array().expect("the jobs");
        if jobs.iter().any(|job| job["kind"] == json!("apply")) {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "no apply: {listed}");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(acq(&base, &["policy", "clear"]).status.success());

    let mut stdout = refresh.0.stdout.take().expect("piped stdout");
    let mut printed = String::new();
    std::io::Read::read_to_string(&mut stdout, &mut printed).expect("the refresh's stdout");
    let exit = refresh.0.wait().expect("the refresh's exit");
    let document: Value = serde_json::from_str(&printed).expect("one document");
    assert_eq!(exit.code(), Some(1), "{document}");
    assert!(document["error"].is_string(), "{document}");
    assert_eq!(document["kind"], json!("refused"), "{document}");
    let rounds = document["rounds"].as_array().expect("the rounds");
    assert!(!rounds.is_empty(), "{document}");
    assert_eq!(document["total"], json!(rounds.len()), "{document}");
}
