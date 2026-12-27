//! The refresh plan at process level: the MCP server is the plan's
//! second consumer. Against a real daemon over the mock provider (the
//! `acqd` beside `acq-mcp`, the one it would lazily spawn, started by
//! the harness so the test owns the pid — two processes across the
//! socket, C82; login is driven over the protocol the way `acq auth`
//! drives it), the tool
//! surface must carry the whole loop — declare intent, compile the plan,
//! spend it, replan — and every gate must fire through it: the
//! create-only CAS on a blind policy write (C52), the per-realm merge
//! of a policy write (C36), a budget given where the plan is compiled
//! and applied as cut (C42), and the staleness refusal (C44). The offline
//! claims are proven offline (C41 — reads and plans never initiate
//! traffic): the daemon is stopped before the staleness and empty-plan
//! assertions, and the socket is checked afterwards so a regression that
//! contacted (or spawned) a daemon cannot pass.
//!
//! Loop *closure* (bootstrap listing + two reconciliation cycles) is
//! already pinned by the CLI's `apply_loop.rs`; this test pins the MCP
//! boundary, not the loop again.

mod harness;

use std::time::{Duration, Instant};

use acquisition_client::client::{Client, ConnectOptions};
use acquisition_plan::{RefreshAction, RefreshPlan};
use harness::Mcp;
use serde_json::{Value, json};

const POLICY: &str = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;

/// A valid policy whose one id the facts lack (reported as unknown, never
/// fetched): the replan against it is an empty plan, which is how the
/// no-op branch gets exercised with no daemon. (An empty id list is not a
/// policy — it names no work and is refused at policy version 3.)
const EMPTY_POLICY: &str = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":["no-such-tab"],"max_age_seconds":3600}}}}}"#;

/// Extract and re-validate the envelope a `refresh_plan` call returned:
/// what crosses the MCP boundary must be the planner's own self-validating
/// plan, not a lookalike.
fn validated_plan(result: &Value) -> RefreshPlan {
    RefreshPlan::from_value(&result["plan"]).expect("refresh_plan returned an invalid envelope")
}

#[test]
fn the_mcp_tools_carry_the_plan_slice_and_its_gates() {
    // The in-process protocol client below reads the world from the
    // environment: the harness's session applies the one isolation list
    // to this process, and this file is its own test binary (C122). The
    // daemon is started directly, the `acqd` beside `acq-mcp`, the one it
    // would lazily spawn, so the test owns the pid; login is driven over
    // the protocol the way `acq auth` drives it.
    let session = harness::session("m8");
    let base = session.base.clone();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let _daemon = rt.block_on(async {
        let daemon =
            harness::start_daemon_in_process(&session, &harness::acqd_beside(harness::exe())).await;
        let mut client = harness::compatible_client().await;
        harness::login_in_process(&mut client, None).await;
        daemon
    });

    let mut mcp = Mcp::start(&base, &[]);

    // Intent: no policy yet; the first write creates revision 1; a second
    // blind write is refused naming the revision to review — an agent
    // never replaces intent it has not read. With the reviewed revision
    // named, the CAS admits the replacement.
    let shown = mcp.expect_ok("sync_policy", json!({}));
    assert_eq!(shown["policy"], Value::Null, "{shown}");
    let policy: Value = serde_json::from_str(POLICY).unwrap();
    let row = mcp.expect_ok("set_sync_policy", json!({ "value": policy }));
    assert_eq!(row["revision"], json!(1), "{row}");
    // C65: the row names the channel that wrote it.
    assert_eq!(row["written_via"], json!("mcp"), "{row}");
    let msg = mcp.expect_err("set_sync_policy", json!({ "value": policy }));
    assert!(msg.contains("revision 1"), "{msg}");
    // the create-only refusal, an omitted revision or 0 alike: the
    // conflict's fields, the row that stands; its words are the CLI's
    // golden (seat_faults/a_policy_write_refused_for_its_revision)
    for create in [
        json!({ "value": policy }),
        json!({ "value": policy, "if_revision": 0 }),
    ] {
        let refused = harness::document(&mcp.result("set_sync_policy", create));
        assert_eq!(
            (
                &refused["kind"],
                &refused["revision"],
                &refused["current"]["revision"]
            ),
            (&json!("conflict"), &json!(1), &json!(1)),
            "{refused}"
        );
    }

    // Derivation: the never-listed league plans the listing alone, and the
    // returned envelope is the planner's own validated plan — carrying the
    // running daemon's quote (the mock-mode enrichment path).
    let planned = mcp.expect_ok("refresh_plan", json!({}));
    let first = validated_plan(&planned);
    assert!(
        matches!(first.actions[..], [RefreshAction::ListStashes { .. }]),
        "{:?}",
        first.actions
    );
    assert!(
        first.quote.is_some(),
        "a running mock daemon should have quoted: {:?}",
        planned["quote_note"]
    );

    // Effect: apply returns the parent job id (the MCP idiom is
    // submit-then-poll, unlike the CLI's blocking apply), and the parent
    // reports exactly the plan's one request.
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": planned["plan"] }));
    assert_eq!(applied["requests"], json!(1), "{applied}");
    // The plan's place, which an apply names and never resolves (C38).
    let place = (&planned["plan"]["realm"], &planned["plan"]["league"]);
    assert_eq!((&applied["realm"], &applied["league"]), place, "{applied}");
    // The one apply document both surfaces share: what was skipped, and
    // whose job it is, beside the id (C46).
    assert!(applied["skipped"]["tabs"].is_u64(), "{applied}");
    assert!(applied["account"].is_string(), "{applied}");
    let outcome = harness::finish_job(&mut mcp, &applied["job_id"]);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    assert_eq!(
        outcome["payload"]["children"]["done"],
        json!(1),
        "{outcome}"
    );
    // C149: the live job list is one object, every job counted beside the
    // rows, the apply and its child among them under `expand`
    let listed = mcp.expect_ok("list_jobs", json!({ "expand": true }));
    assert_eq!(listed["running"], true, "{listed}");
    let rows = listed["rows"].as_array().expect("rows");
    assert_eq!(
        listed["total"].as_u64(),
        Some(rows.len() as u64),
        "{listed}"
    );
    assert!(
        rows.iter().any(|j| j["id"] == applied["job_id"]),
        "{listed}"
    );
    assert!(listed["by_state"]["done"].as_u64() >= Some(2), "{listed}");

    // C111: the same plan handed back sends nothing — its one request is
    // spent, and the answer says by what.
    let replayed = mcp.expect_ok("apply_plan", json!({ "plan": planned["plan"] }));
    assert_eq!(replayed["applied"], json!(false), "{replayed}");
    assert_eq!(replayed["requests"], json!(0), "{replayed}");
    assert_eq!(
        (&replayed["realm"], &replayed["league"]),
        place,
        "{replayed}"
    );
    assert_eq!(
        replayed["spent"][0]["action"], planned["plan"]["actions"][0],
        "{replayed}"
    );
    assert!(replayed["spent"][0]["fetched_at"].is_i64(), "{replayed}");
    // All spent, nothing queued: what a plan compiled now would fetch,
    // and the skipped counts every apply answer carries.
    assert_eq!(replayed["remaining_requests"], json!(7), "{replayed}");
    assert!(replayed["skipped"]["characters"].is_u64(), "{replayed}");

    // Replan: the listing is on record, so every listed tab owes its first
    // fetch (5 top-level + 2 folder children in the mock's league).
    let planned = mcp.expect_ok("refresh_plan", json!({}));
    let second = validated_plan(&planned);
    assert_eq!(second.logical_requests, 7, "{:?}", second.actions);

    // C42: a budget is given where the plan is compiled. Under 3 the
    // plan is the first 3 of those 7 and counts the 4 it left out; its
    // envelope, handed to apply_plan, applies as cut and says what was
    // left out, and the job, polled to its end, did the 3.
    let budgeted = mcp.expect_ok("refresh_plan", json!({ "max_requests": 3 }));
    let cut = validated_plan(&budgeted);
    assert_eq!(cut.actions, second.actions[..3], "{budgeted}");
    assert_eq!(
        budgeted["plan"]["budget"],
        json!({ "max_requests": 3, "left_out": 4 }),
        "{budgeted}"
    );
    assert_eq!(budgeted["plan"]["logical_requests"], json!(3), "{budgeted}");
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": budgeted["plan"] }));
    assert_eq!(applied["requests"], json!(3), "{applied}");
    assert_eq!(applied["left_out"], json!(4), "{applied}");
    let outcome = harness::finish_job(&mut mcp, &applied["job_id"]);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    assert_eq!(
        outcome["payload"]["children"]["done"],
        json!(3),
        "{outcome}"
    );
    // …and apply_plan takes none: a plan is cut where it is compiled.
    let msg = mcp.expect_err(
        "apply_plan",
        json!({ "plan": planned["plan"], "max_requests": 1 }),
    );
    assert!(msg.contains("max_requests"), "{msg}");

    // A daemon refusal reaches the agent with its closed kind in `data`
    // and a code chosen by the kind (C85): a refused submit is invalid
    // params, an unknown job is a missing resource.
    let error = mcp.expect_rpc_error("submit_job", json!({ "kind": "refresh" }));
    assert_eq!(error["data"]["kind"], "refused", "{error}");
    assert_eq!(error["code"], -32602, "{error}");
    let error = mcp.expect_rpc_error("job_status", json!({ "id": 999 }));
    assert_eq!(error["data"]["kind"], "unknown_job", "{error}");
    assert_eq!(error["code"], -32002, "{error}");
    assert_eq!(error["message"], "no job 999", "{error}");

    // C76 (one door) and C44 (a selection plan carries no policy
    // revision): `selection` compiles a named tab into a plan in place of
    // the policy, and apply_plan takes it as it takes any plan — the
    // listing it selects from and the tab, however fresh, both done.
    // Handed refresh_plan's answer whole, apply_plan reads its `plan` as
    // it reads the envelope alone above.
    let tab = second
        .actions
        .iter()
        .find_map(|a| match a {
            RefreshAction::FetchTab { id, .. } => Some(id.clone()),
            _ => None,
        })
        .expect("the policy plan fetches a tab");
    let selected = mcp.expect_ok("refresh_plan", json!({ "selection": { "tabs": [tab] } }));
    let chosen = validated_plan(&selected);
    assert_eq!(chosen.basis.policy_revision, None);
    // the notes are a policy plan's, as the description says
    assert_eq!(selected.get("notes"), None, "{selected}");
    assert_eq!(
        selected["plan"]["basis"]["selection"],
        json!({ "tabs": [tab] })
    );
    assert!(
        matches!(
            &chosen.actions[..],
            [RefreshAction::ListStashes { .. }, RefreshAction::FetchTab { id, .. }] if *id == tab
        ),
        "{:?}",
        chosen.actions
    );
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": selected }));
    assert_eq!(applied["requests"], json!(2), "{applied}");
    let outcome = harness::finish_job(&mut mcp, &applied["job_id"]);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    assert_eq!(
        outcome["payload"]["children"]["done"],
        json!(2),
        "{outcome}"
    );
    // C231 (a moot job ends skipped): the same plan edited to name a tab
    // the account's stored listing does not name applies, its listing
    // spent by the apply above, and its fetch of that tab is skipped,
    // not sent: the apply ends done, and job_result names the skipped
    // child with its reason beside the tally that counts it
    let mut edited = selected["plan"].clone();
    edited["actions"][1]["id"] = json!("no-such-tab");
    edited.as_object_mut().unwrap().shift_remove("quote");
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": edited }));
    assert_eq!(applied["requests"], json!(1), "{applied}");
    let outcome = harness::finish_job(&mut mcp, &applied["job_id"]);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    let tally = &outcome["payload"]["children"];
    assert_eq!(
        (&tally["done"], &tally["skipped"]),
        (&json!(0), &json!(1)),
        "{outcome}"
    );
    let skipped = outcome["skipped_children"]
        .as_array()
        .expect("skipped_children");
    assert_eq!(skipped.len(), 1, "{outcome}");
    assert_eq!(skipped[0]["job_id"], tally["skipped_ids"][0], "{outcome}");
    assert_eq!(
        skipped[0]["target"],
        json!("Standard/no-such-tab"),
        "{outcome}"
    );
    let reason = skipped[0]["reason"].as_str().expect("a reason");
    assert!(reason.starts_with("not sent: "), "{reason}");
    assert_eq!(outcome.get("failed_children"), None, "{outcome}");
    // a selection the tool cannot read is refused as its arguments
    let msg = mcp.expect_err("refresh_plan", json!({ "selection": { "tabs": "some" } }));
    assert!(msg.contains("all"), "{msg}");

    // C240 (a refresh fetches what its request selects): `request` plans
    // what `acq refresh tabs` plans under the same words, its age in
    // seconds: the planner's one document, the quote apart, which each
    // asked of the daemon for itself.
    let request = json!({ "tabs": { "not_type": "UniqueStash" },
                          "older_than": 3600 });
    let asked = json!({ "realm": "pc", "league": "Standard", "request": request,
                        "max_requests": 1 });
    let of_request = mcp.expect_ok("refresh_plan", asked);
    let printed = harness::sole_json(&harness::acq(
        &base,
        &[
            "refresh",
            "tabs",
            "--not-type",
            "UniqueStash",
            "--older-than",
            "1h",
            "--max-requests",
            "1",
            "--realm",
            "pc",
            "--league",
            "Standard",
            "--plan",
            "--json",
        ],
    ));
    let unquoted = |document: &Value| {
        let mut plan = document["plan"].clone();
        plan.as_object_mut().unwrap().shift_remove("quote");
        plan
    };
    assert_eq!(unquoted(&of_request), unquoted(&printed));
    let chosen = validated_plan(&of_request);
    assert_eq!(
        of_request["plan"]["basis"]["request"], request,
        "{of_request}"
    );
    assert_eq!(chosen.basis.policy_revision, None);
    let fetched = |plan: &RefreshPlan| match &plan.actions[..] {
        [RefreshAction::FetchTab { id, .. }] => id.clone(),
        actions => panic!("one tab under the budget: {actions:?}"),
    };
    let first = fetched(&chosen);
    // apply_plan is one round of it, and what its budget left out is
    // offered as the same request, which goes back as printed and plans
    // the next.
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": of_request }));
    assert_eq!(applied["requests"], json!(1), "{applied}");
    let outcome = harness::finish_job(&mut mcp, &applied["job_id"]);
    assert_eq!(outcome["outcome"], json!("success"), "{outcome}");
    let again = applied["offers"]
        .as_array()
        .and_then(|offers| offers.iter().find(|o| o["tool"] == "refresh_plan"))
        .unwrap_or_else(|| panic!("the request again: {applied}"));
    assert_eq!(again["request"]["request"], request, "{applied}");
    assert_eq!(again["request"]["max_requests"], json!(1), "{applied}");
    let next = mcp.expect_ok("refresh_plan", again["request"].clone());
    assert_ne!(fetched(&validated_plan(&next)), first, "{next}");

    // Everything below is claimed to happen with no daemon contact, so
    // prove it with no daemon: stop it and wait for the socket to die.
    rt.block_on(async {
        Client::stop_any()
            .await
            .expect("daemon should still be up")
            .expect("a daemon acknowledged the stop");
        let deadline = Instant::now() + Duration::from_secs(120);
        while Client::connect(ConnectOptions::autonomous(false))
            .await
            .is_ok()
        {
            assert!(Instant::now() < deadline, "daemon never stopped");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    });

    // Intent moves to revision 2 — coverage now names only an id the facts
    // lack (reported, never fetched), so the honest
    // replan (compiled with the daemon down; the note says why there is
    // no quote) authorizes nothing.
    let empty_policy: Value = serde_json::from_str(EMPTY_POLICY).unwrap();
    let row = mcp.expect_ok(
        "set_sync_policy",
        json!({ "value": empty_policy, "if_revision": 1 }),
    );
    assert_eq!(row["revision"], json!(2), "{row}");
    let replanned = mcp.expect_ok("refresh_plan", json!({}));
    let third = validated_plan(&replanned);
    assert!(third.actions.is_empty(), "{:?}", third.actions);
    assert!(third.quote.is_none());
    let note = replanned["quote_note"].as_str().unwrap_or_default();
    assert!(note.contains("no quote"), "{replanned}");
    assert!(note.contains("no daemon running"), "{replanned}");
    assert!(!note.contains("os error"), "{replanned}");

    // The empty plan applies as a no-op with no daemon at all…
    let applied = mcp.expect_ok("apply_plan", json!({ "plan": replanned["plan"] }));
    assert_eq!(applied["applied"], json!(false), "{applied}");
    assert_eq!(applied["requests"], json!(0), "{applied}");
    assert!(applied["skipped"].is_object(), "{applied}");

    // …and the staleness gate refuses the revision-1 plan with the
    // remedy named, before any daemon contact.
    let msg = mcp.expect_err("apply_plan", json!({ "plan": planned["plan"] }));
    assert!(
        msg.contains("revision 1") && msg.contains("revision 2") && msg.contains("replan"),
        "{msg}"
    );

    // C36 (the sync policy; retired, its rule and reason at
    // `acquisition-plan/unit/tests/lib.rs`): a poe2 policy written alone
    // leaves the pc one standing; a realm named with no leagues is removed;
    // `replace` writes the whole — and every write over a live policy still
    // names its revision (C52), `replace` or not, so nothing lands blind.
    let poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard":
        { "characters": "all", "max_age_seconds": 600 } } } } });
    for blind in [
        json!({ "value": poe2 }),
        json!({ "value": poe2, "replace": true }),
    ] {
        let msg = mcp.expect_err("set_sync_policy", blind);
        assert!(msg.contains("revision 2"), "{msg}");
    }
    let row = mcp.expect_ok(
        "set_sync_policy",
        json!({ "value": poe2, "if_revision": 2 }),
    );
    assert_eq!(row["revision"], json!(3), "{row}");
    let pc = &row["value"]["realms"]["pc"]["leagues"]["Standard"];
    assert_eq!(pc["tabs"], json!(["no-such-tab"]), "{row}");
    assert!(row["value"]["realms"]["poe2"].is_object(), "{row}");
    let row = mcp.expect_ok(
        "set_sync_policy",
        json!({ "value": { "version": 3, "realms": { "poe2": { "leagues": {} } } },
                "if_revision": 3 }),
    );
    assert_eq!(row["revision"], json!(4), "{row}");
    assert!(row["value"]["realms"].get("poe2").is_none(), "{row}");
    assert!(row["value"]["realms"]["pc"].is_object(), "{row}");
    let row = mcp.expect_ok(
        "set_sync_policy",
        json!({ "value": poe2, "if_revision": 4, "replace": true }),
    );
    assert_eq!(row["value"], poe2, "{row}");

    // Neither offline path may have contacted a daemon — which in mock
    // mode would have lazy-spawned one. The socket must still be dead.
    rt.block_on(async {
        assert!(
            Client::connect(ConnectOptions::autonomous(false))
                .await
                .is_err(),
            "an offline path raised a daemon"
        );
    });

    // The harness's `Mcp` and `Proc` kill and wait on drop, then the
    // session removes the directory.
    drop(mcp);
}
