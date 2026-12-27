//! C238 (a next step has one home) over MCP: what each tool's answer
//! offers next, and every offer sent back as printed. The CLI's table of
//! the same answers is `acquisition-cli/tests/offered.rs`; this one holds
//! that the server's spelling of a way is arguments a tool takes.

use crate::harness;

use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter};
use harness::seeded::{ALICE, SAVED_ID, Seeded};
use harness::{Mcp, scratch};
use serde_json::{Value, json};

/// The tools an answer's offers and its receipt's `undo` name,
/// each sent back and answered.
fn sent_back(mcp: &mut Mcp, tool: &str, args: &Value) -> Vec<String> {
    let result = mcp.result(tool, args.clone());
    let document = harness::document(&result);
    assert_ne!(result["isError"], json!(true), "{tool} {args}: {document}");
    taken(mcp, tool, args, &document)
}

/// The tools the offers of `document`, an answer or a refusal, name, each
/// sent back and answered.
fn taken(mcp: &mut Mcp, tool: &str, args: &Value, document: &Value) -> Vec<String> {
    // a replace's `clear`, beside its undo, is `pricing_tools.rs`' to send
    let receipt = document.get("undo");
    let offers = document["offers"].as_array().into_iter().flatten();
    let mut named = Vec::new();
    for offer in offers.chain(receipt) {
        let to = offer["tool"].as_str().unwrap_or(tool);
        let said = offer["request"].clone();
        let (answer, _) = mcp.exchange("tools/call", json!({ "name": to, "arguments": said }));
        let words = answer.to_string();
        let refused = answer.get("error").is_some() || answer["result"]["isError"] == json!(true);
        assert!(!refused, "{tool} {args}: {offer} is refused: {words}");
        named.push(to.to_string());
    }
    named
}

#[test]
fn c238_every_offer_an_answer_makes_is_taken_as_printed() {
    let scratch = scratch("offered");
    Seeded::owner()
        .alone(ALICE)
        .write(&scratch.0.join("store"), harness::now());
    let mut mcp = Mcp::start(&scratch.0, &[("ACQ_NO_SPAWN", "1")]);
    let place = |league: &str| json!({ "realm": "pc", "league": league });
    let with = |league: &str, more: Value| {
        let mut args = place(league);
        for (key, value) in more.as_object().unwrap() {
            args[key] = value.clone();
        }
        args
    };
    for (tool, args, offers) in [
        ("tabs", place("Standard"), &["characters"][..]),
        (
            "tabs",
            with("Standard", json!({ "never_fetched": true })),
            &["characters"],
        ),
        ("accounts", json!({}), &[]),
        ("sync_policy", json!({}), &[]),
        (
            "price_status",
            place("Standard"),
            &["price_list", "price_list"],
        ),
        ("price_status", place("Settlers"), &["refresh_plan"]),
        ("price_status", place("Hardcore"), &["price_list"]),
        (
            "price_list",
            with("Standard", json!({ "limit": 1 })),
            &["price_list"],
        ),
        ("price_list", place("Settlers"), &["price_status"]),
        (
            "price_show",
            with("Standard", json!({ "target": "tab/pc/c1", "limit": 1 })),
            &["price_show", "price_list"],
        ),
        ("shop_render", place("Standard"), &[]),
        ("shop_render", place("Hardcore"), &["price_list"]),
        (
            "refresh_plan",
            with("Standard", json!({ "request": { "characters": {} } })),
            &[],
        ),
        // one that leaves pages out names the request that fetches them
        (
            "refresh_plan",
            with("Standard", json!({ "max_requests": 3 })),
            &["refresh_plan"],
        ),
        // a request's plan: the plan is this answer, so no second is offered
        (
            "refresh_plan",
            with(
                "Standard",
                json!({ "request": { "tabs": {}, "pages": true }, "max_requests": 2 }),
            ),
            &[],
        ),
        ("saved_searches", json!({}), &[]),
        ("list_jobs", json!({}), &[]),
        ("daemon_status", json!({}), &[]),
        (
            "price_set",
            json!({ "target": "item/i-noted", "type": "exact", "amount": "4", "currency": "chaos" }),
            &["price_show", "price_clear"],
        ),
        (
            "price_clear",
            json!({ "target": "item/i-plain", "if_revision": 1 }),
            &["price_set"],
        ),
        (
            "set_sync_policy",
            json!({ "value": { "version": 3, "realms": { "pc": { "leagues": { "Hardcore": { "tabs": "all", "max_age_seconds": 3600 } } } } }, "if_revision": 1, "replace": true }),
            &["set_sync_policy"],
        ),
        (
            "saved_search_set",
            json!({ "id": SAVED_ID, "name": "Rings", "if_revision": 1 }),
            &["search", "saved_search_set"],
        ),
        (
            "saved_search_clear",
            json!({ "id": SAVED_ID, "if_revision": 3 }),
            &["saved_search_set"],
        ),
    ] {
        assert_eq!(sent_back(&mut mcp, tool, &args), offers, "{tool} {args}");
    }
}

/// The fetches an empty store's answers offer, submitted to a mock daemon.
#[test]
fn c238_an_offered_fetch_is_submitted_as_printed() {
    let scratch = scratch("offered-fetch");
    let base = &scratch.0;
    let (_daemon, _) = harness::start_daemon_with(base, &[]);
    harness::login_as_mock(base);
    let mut mcp = Mcp::start(base, &[]);
    let place = json!({ "realm": "pc", "league": "Standard" });
    for (tool, args, offers) in [
        ("tabs", &place, &["submit_job", "refresh_plan"][..]),
        ("characters", &place, &["submit_job"]),
        ("store_status", &json!({}), &["submit_job"]),
        ("leagues", &json!({ "stored": true }), &["submit_job"]),
    ] {
        assert_eq!(sent_back(&mut mcp, tool, args), offers, "{tool} {args}");
    }
}

/// A refusal over more places than its ten offers the call in each of the
/// ten, then every league on disk, and each is taken.
#[test]
fn every_offer_of_a_refusal_past_its_ten_places_is_taken_as_printed() {
    let scratch = scratch("offered-places");
    let mock = Seeded::home().write(&scratch.0.join("store"), harness::now());
    let mut store = FactsWriter::open(&account_path(&mock, ALICE)).unwrap();
    for n in 0..11 {
        let league = format!("L{n:02}");
        let tab = json!({ "id": format!("l{n}"), "name": "Gear", "type": "QuadStash" });
        let endpoint = Endpoint::Stashes {
            realm: "pc".into(),
            league: league.clone(),
        };
        let params = json!({ "league": league });
        store
            .record(&endpoint, &params, 200, &json!({ "stashes": [tab] }), 40)
            .unwrap();
    }
    let mut mcp = Mcp::start(&scratch.0, &[("ACQ_NO_SPAWN", "1")]);
    let args = json!({});
    let result = mcp.result("price_status", args.clone());
    let document = harness::document(&result);
    assert_eq!(result["isError"], json!(true), "{document}");
    let mut offers = vec!["price_status"; 10];
    offers.push("leagues");
    assert_eq!(
        taken(&mut mcp, "price_status", &args, &document),
        offers,
        "{document}"
    );
}

/// Over a Path of Exile 2 league, which has no stash tabs and no item the
/// shop lists, each answer and each refusal offers only what is taken.
#[test]
fn every_offer_over_a_poe2_league_is_taken_as_printed() {
    let scratch = scratch("offered-poe2");
    Seeded::read("poe2").write(&scratch.0.join("store"), harness::now());
    let mut mcp = Mcp::start(&scratch.0, &[("ACQ_NO_SPAWN", "1")]);
    let place = json!({ "realm": "poe2", "league": "Standard" });
    for (tool, args, refused, offers) in [
        ("tabs", json!({}), true, &["characters"][..]),
        ("tabs", json!({ "realm": "poe2" }), true, &["characters"]),
        ("tabs", place.clone(), true, &["characters"]),
        (
            "price_show",
            json!({ "target": "item/nope", "league": "Standard" }),
            true,
            &["search", "characters"],
        ),
        ("shop_render", place, false, &["price_status"]),
    ] {
        let result = mcp.result(tool, args.clone());
        let document = harness::document(&result);
        assert_eq!(result["isError"] == json!(true), refused, "{document}");
        let sent = taken(&mut mcp, tool, &args, &document);
        assert_eq!(sent, offers, "{tool} {args}");
    }
}
