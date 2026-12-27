//! Pricing over MCP: `price_status`, `price_list`, `price_show`,
//! `shop_render`, `reference_currency`, `price_set` and `price_clear`
//! are adapters of `acquisition-plan`'s pricing verbs, as `acq price`,
//! `acq shop render` and `acq reference currency` are (C46), so what a tool
//! returns is the document the CLI's `--json` prints for the same request — a
//! refusal included, in a result marked `isError` (C11, C53). The one rule the
//! surfaces differ on is the MCP's: a write over a row of the target's own
//! names the revision it replaces (C52's create-only form), where the CLI's
//! default replaces whatever is stored. Facts and intent are seeded through the
//! store crate; no daemon runs, and none appears.

use crate::harness;

use std::path::{Path, PathBuf};

use acquisition_plan::price::Buyout;
use acquisition_store::index::account_path;
use acquisition_store::{
    Annotations, Endpoint, FactsWriter, Index, Provenance, SYNC_POLICY_KEY, SYNC_POLICY_KIND,
    SYNC_POLICY_SCOPE,
};
use harness::seeded::{ALICE, ALICE_UUID, Seeded};
use harness::{Mcp, acq, assert_spoken_as, no_daemon_appeared, scratch};
use serde_json::{Value, json};

const USER: &str = ALICE;
const UUID: &str = ALICE_UUID;

/// The world `price_json.rs` reads for the CLI, the seeded world's
/// [`Seeded::home`], under the store root the server and the `acq` beside
/// it read: a folder holding a public priced tab with two items (one
/// noted, one with a row), a map tab with a substash holding one item, a
/// character wearing one, the search's tabs; a row on the folder and one
/// naming nothing here; and a sync policy, so the render reports its
/// coverage.
fn written(base: &Path) -> PathBuf {
    Seeded::home().write(&base.join("store"), harness::now())
}

/// A write's receipt with the keys `keys` taken out, at any depth: what
/// each surface says by design, apart from what both must say alike.
/// Its times and their ages are not among them: every process of a test
/// reads one instant as now (the harness's `ACQ_NOW`), so two
/// receipts made a second apart still say the same.
pub(crate) fn steady(mut doc: Value, keys: &[&str]) -> Value {
    fn strip(v: &mut Value, keys: &[&str]) {
        match v {
            Value::Object(map) => {
                for key in keys {
                    map.shift_remove(*key);
                }
                for child in map.values_mut() {
                    strip(child, keys);
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|c| strip(c, keys)),
            _ => {}
        }
    }
    strip(&mut doc, keys);
    doc
}

/// A write's channel, and `undo`, compared apart: one offer each surface
/// spells.
pub(crate) const RECEIPT: &[&str] = &["written_via", "undo", "clear", "counts_unavailable"];

/// Two refusals of one write offer the same ways, each spelled by its
/// surface and saying the same (a conflict's offer among them), and say
/// the same words, the server's spelling of the CLI they speak after them
/// (C143): both handed back with `offers` taken out and the tool's words
/// the CLI's, for the rest to compare whole.
pub(crate) fn offers_alike(mut by_tool: Value, mut by_cli: Value) -> (Value, Value) {
    let says = |doc: &Value| -> Vec<Value> {
        doc["offers"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|o| o["says"].clone())
            .collect()
    };
    assert_eq!(says(&by_tool), says(&by_cli), "{by_tool}\n{by_cli}");
    for doc in [&mut by_tool, &mut by_cli] {
        if let Some(map) = doc.as_object_mut() {
            map.shift_remove("offers");
        }
    }
    if let (Some(tool), Some(cli)) = (by_tool["error"].as_str(), by_cli["error"].as_str()) {
        assert!(
            tool.starts_with(cli),
            "the tool's words are the CLI's, spelled after them:\n{tool}\n{cli}"
        );
        by_tool["error"] = by_cli["error"].clone();
    }
    (by_tool, by_cli)
}

/// A price refusal's offers as this surface sends them, what each `says`
/// left out: those words are the verbs' golden's (`fixtures/place.txt`).
fn sent(refusal: &Value) -> Value {
    let mut offers = refusal["offers"].clone();
    for offer in offers.as_array_mut().into_iter().flatten() {
        let says = offer.as_object_mut().unwrap().shift_remove("says");
        assert!(says.is_some_and(|s| s.is_string()), "{refusal}");
    }
    offers
}

/// Two receipts for one write offer one undo, each spelled by its surface
/// — the tool's a request naming the tool it goes to where another's, the
/// CLI's a command line — saying the same, or both none, `no_undo` then
/// compared with the rest; and so the clear a replace offers beside it.
/// The CLI's undo is a command line starting `prefix` (`acq price `,
/// `acq saved `).
pub(crate) fn undo_alike(by_tool: &Value, by_cli: &Value, prefix: &str) {
    for key in ["undo", "clear"] {
        match (by_tool.get(key), by_cli.get(key)) {
            (None, None) => {}
            (Some(tool), Some(cli)) => {
                assert_eq!(tool["says"], cli["says"], "{by_tool}\n{by_cli}");
                assert!(tool["request"].is_object(), "{by_tool}");
                assert!(
                    cli["request"]
                        .as_str()
                        .is_some_and(|l| l.starts_with(prefix)),
                    "{by_cli}"
                );
            }
            _ => panic!("one surface offers a {key}, the other none:\n{by_tool}\n{by_cli}"),
        }
    }
}

/// What the CLI prints under `--json`, with whether it succeeded.
pub(crate) fn cli(base: &Path, args: &[&str]) -> (bool, Value) {
    let mut args = args.to_vec();
    args.push("--json");
    let out = acq(base, &args);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let doc = serde_json::from_str(&stdout).unwrap_or_else(|e| {
        panic!(
            "acq {args:?} printed no one JSON document ({e}):\n{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (out.status.success(), doc)
}

/// What the tool returns: its document, with whether it succeeded (a
/// result not marked `isError`).
pub(crate) fn tool(mcp: &mut Mcp, name: &str, args: Value) -> (bool, Value) {
    let result = mcp.result(name, args);
    let ok = result["isError"] != json!(true);
    (ok, harness::document(&result))
}

/// The place a document says it answers, a plan's and a page's where each
/// holds it.
fn place_said(doc: &Value) -> (&Value, &Value) {
    let at = [&doc["plan"], &doc["listing"], doc]
        .into_iter()
        .find(|at| at["realm"].is_string())
        .unwrap_or_else(|| panic!("no place said: {doc}"));
    (&at["realm"], &at["league"])
}

/// C236 (a request's places): over facts that hold one place and a policy
/// that names another, neither pc Standard, a tool sent no place answers
/// the one held, as the same call with that place named whole does.
#[test]
fn c236_a_tool_sent_no_place_answers_the_one_the_store_holds() {
    use harness::seeded::{HARDCORE, PC};
    let dir = scratch("mcp-split");
    Seeded::split().write(&dir.0.join("store"), harness::now());
    let mut mcp = Mcp::start(&dir.0, &[]);
    for name in ["tabs", "price_status", "shop_render"] {
        let doc = mcp.expect_ok(name, json!({}));
        assert_eq!(place_said(&doc), (&json!(PC), &json!(HARDCORE)), "{name}");
        let whole = json!({ "realm": PC, "league": HARDCORE });
        assert_eq!(doc, mcp.expect_ok(name, whole), "{name}");
    }
}

/// C240 (a refresh fetches what its request selects): `refresh_plan` with
/// no `request` is the league whole, what the bare `acq refresh` fetches
/// over the same world: every tab but a
/// folder, its pages apart, and every character, in the league held and not
/// the one a policy names; and the characters alone where the league has no
/// stash.
#[test]
fn c240_a_plan_asked_nothing_is_the_league_whole() {
    use harness::seeded::{ELSEWHERE_WHOLE, MAGE_WHOLE, assert_fetches_whole};
    for (name, world, whole) in [
        ("mcp-whole", Seeded::elsewhere(), ELSEWHERE_WHOLE),
        ("mcp-whole-poe2", Seeded::mage(), MAGE_WHOLE),
    ] {
        let dir = scratch(name);
        world.write(&dir.0.join("store"), harness::now());
        let mut mcp = Mcp::start(&dir.0, &[]);
        assert_fetches_whole(&mcp.expect_ok("refresh_plan", json!({})), whole);
    }
}

/// C235 (the unnamed place): over several places held, each
/// tool sent none is refused with the same call in each, and each offer,
/// sent back as printed, answers there with every other argument kept. A
/// PoE2 league is no candidate of `tabs`.
#[test]
fn c235_each_place_a_tool_is_offered_answers_there_as_it_was_called() {
    let dir = scratch("mcp-offered-places");
    Seeded::owner()
        .no_policy()
        .write(&dir.0.join("store"), harness::now());
    let mut mcp = Mcp::start(&dir.0, &[]);
    type Kept = fn(&Value) -> bool;
    let cases: [(&str, Value, usize, Kept); 4] = [
        (
            "tabs",
            json!({ "type": "PremiumStash", "limit": 1 }),
            2,
            |doc| doc["selected"].is_u64() && doc["rows"].as_array().map(Vec::len) == Some(1),
        ),
        ("price_status", json!({ "expand": true }), 3, |doc| {
            doc["rows"].is_object()
        }),
        ("shop_render", json!({ "size": 2000 }), 3, |doc| {
            doc["size"] == 2000
        }),
        ("refresh_plan", json!({ "max_requests": 3 }), 3, |doc| {
            doc["plan"]["budget"]["max_requests"] == 3
        }),
    ];
    for (name, mut args, places, kept) in cases {
        args["account"] = json!(ALICE);
        let (ok, refused) = tool(&mut mcp, name, args.clone());
        assert!(!ok && refused["kind"] == "several_places", "{refused}");
        let offers = refused["offers"].as_array().unwrap();
        assert_eq!(offers.len(), places, "{name}: {refused}");
        for offer in offers {
            assert_eq!(offer.get("tool"), None, "the same tool: {offer}");
            let request = &offer["request"];
            for (key, sent) in args.as_object().unwrap() {
                assert_eq!(&request[key], sent, "{offer}");
            }
            let doc = mcp.expect_ok(name, request.clone());
            let named = (&request["realm"], &request["league"]);
            assert_eq!(place_said(&doc), named, "{name}: {offer}");
            assert!(kept(&doc), "{name} {offer}: {doc}");
        }
    }
}

/// C46, C11 — for every read the seven tools serve, and the refresh plan
/// the status offers, the tool's document is the CLI's `--json` for the
/// same request: the answer whole, and a refusal's `{"error": …}` word
/// for word.
#[test]
fn each_pricing_read_is_the_document_the_cli_prints() {
    let dir = scratch("mcp-price-read");
    let base = &dir.0;
    written(base);
    let mut mcp = Mcp::start(base, &[]);
    let cases: &[(&str, Value, &[&str], bool)] = &[
        // no place named, over the one held: read alike; and a realm that
        // holds nothing, refused alike
        ("price_status", json!({}), &["price", "status"], true),
        (
            "price_status",
            json!({ "realm": "xbox" }),
            &["price", "status", "--realm", "xbox"],
            false,
        ),
        (
            "price_status",
            json!({ "league": "Standard" }),
            &["price", "status", "--league", "Standard"],
            true,
        ),
        (
            "price_status",
            json!({ "league": "Standard", "expand": true }),
            &["price", "status", "--league", "Standard", "--expand"],
            true,
        ),
        (
            "price_status",
            json!({ "league": "Hardcore" }),
            &["price", "status", "--league", "Hardcore"],
            true,
        ),
        // a league the facts hold nothing of: its
        // refresh plan offered on each surface, saying the same
        (
            "price_status",
            json!({ "league": "Settlers" }),
            &["price", "status", "--league", "Settlers"],
            true,
        ),
        // the plan document, one on both surfaces: the envelope under
        // `plan` and its words beside it, no quote and why, with no
        // daemon; a league held, and the league the Settlers status offers
        // the plan of
        (
            "refresh_plan",
            json!({ "league": "Standard" }),
            &["refresh", "--plan", "--league", "Standard"],
            true,
        ),
        (
            "refresh_plan",
            json!({ "league": "Settlers" }),
            &["refresh", "--plan", "--league", "Settlers"],
            true,
        ),
        (
            "price_list",
            json!({ "league": "Standard" }),
            &["price", "list", "--league", "Standard"],
            true,
        ),
        (
            "price_list",
            json!({ "league": "Standard", "effective": "none" }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--effective",
                "none",
            ],
            true,
        ),
        (
            "price_list",
            json!({ "league": "Standard", "effective": "none", "limit": 1 }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--effective",
                "none",
                "--limit",
                "1",
            ],
            true,
        ),
        (
            "price_list",
            json!({ "covered_by": "tab/pc/f1" }),
            &["price", "list", "--covered-by", "tab/pc/f1"],
            true,
        ),
        (
            "price_list",
            json!({ "in": "tab/pc/m1" }),
            &["price", "list", "--in", "tab/pc/m1"],
            true,
        ),
        (
            "price_list",
            json!({ "in": "tab/pc/gone" }),
            &["price", "list", "--in", "tab/pc/gone"],
            false,
        ),
        (
            "price_list",
            json!({ "league": "Standard", "relation": "maybe" }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--relation",
                "maybe",
            ],
            false,
        ),
        // the price text that decides nothing, in the words of the
        // status's counts, one word on both surfaces
        (
            "price_list",
            json!({ "league": "Standard", "game_text": "residue" }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--game-text",
                "residue",
            ],
            true,
        ),
        (
            "price_list",
            json!({ "league": "Standard", "game_text": "invalid_note" }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--game-text",
                "invalid_note",
            ],
            true,
        ),
        (
            "price_list",
            json!({ "league": "Standard", "game_text": "residues" }),
            &[
                "price",
                "list",
                "--league",
                "Standard",
                "--game-text",
                "residues",
            ],
            false,
        ),
        (
            "price_show",
            json!({ "target": "item/i-plain" }),
            &["price", "show", "item/i-plain"],
            true,
        ),
        (
            "price_show",
            json!({ "target": "tab/pc/m1" }),
            &["price", "show", "tab/pc/m1"],
            true,
        ),
        (
            "price_show",
            json!({ "target": "tab/pc/m1", "limit": 0 }),
            &["price", "show", "tab/pc/m1", "--limit", "0"],
            true,
        ),
        (
            "price_show",
            json!({ "target": "tab/pc/m1", "limit": 0, "expand": true }),
            &["price", "show", "tab/pc/m1", "--limit", "0", "--expand"],
            true,
        ),
        (
            "price_show",
            json!({ "target": "i-plain" }),
            &["price", "show", "i-plain"],
            false,
        ),
        (
            "price_show",
            json!({ "target": "item/i-nowhere" }),
            &["price", "show", "item/i-nowhere"],
            false,
        ),
        (
            "shop_render",
            json!({ "league": "Standard" }),
            &["shop", "render", "--league", "Standard"],
            true,
        ),
        (
            "shop_render",
            json!({ "league": "Standard", "expand": true }),
            &["shop", "render", "--league", "Standard", "--expand"],
            true,
        ),
        (
            "shop_render",
            json!({ "league": "Standard", "size": 2000, "page": 1 }),
            &[
                "shop", "render", "--league", "Standard", "--size", "2000", "--page", "1",
            ],
            true,
        ),
        (
            "shop_render",
            json!({ "league": "Standard", "page": 9 }),
            &["shop", "render", "--league", "Standard", "--page", "9"],
            false,
        ),
        (
            "reference_currency",
            json!({}),
            &["reference", "currency"],
            true,
        ),
        (
            "reference_currency",
            json!({ "word": "chaos" }),
            &["reference", "currency", "chaos"],
            true,
        ),
        (
            "reference_currency",
            json!({ "word": "Chaos" }),
            &["reference", "currency", "Chaos"],
            false,
        ),
    ];
    for (name, args, verb, succeeds) in cases {
        let (tool_ok, by_tool) = tool(&mut mcp, name, args.clone());
        let (cli_ok, mut by_cli) = cli(base, verb);
        // a plan is what the tool answers, so it offers no apply of it,
        // which the CLI offers first
        if *name == "refresh_plan" {
            let offers = by_cli["offers"].as_array_mut().expect("the CLI's offers");
            let apply = offers.remove(0).to_string();
            assert!(apply.contains("applied to its end"), "{apply}");
            if offers.is_empty() {
                by_cli.as_object_mut().unwrap().shift_remove("offers");
            }
        }
        assert_eq!(
            (tool_ok, cli_ok),
            (*succeeds, *succeeds),
            "{name} {args} / acq {verb:?}: {by_tool}\n{by_cli}"
        );
        assert_spoken_as(
            &by_tool,
            &by_cli,
            &format!("{name} {args} is not what acq {verb:?} --json prints"),
        );
    }

    // An answer's way on is sent back as printed (C143): the status of a
    // league the facts hold nothing of offers its refresh plan, which
    // refresh_plan accepts.
    let (_, status) = tool(&mut mcp, "price_status", json!({ "league": "Settlers" }));
    let offers = status["offers"]
        .as_array()
        .expect("the status offers its way on");
    assert_eq!(offers.len(), 1, "{status}");
    assert_eq!(offers[0]["tool"], json!("refresh_plan"), "{status}");
    let (planned, plan) = tool(
        &mut mcp,
        offers[0]["tool"].as_str().unwrap(),
        offers[0]["request"].clone(),
    );
    assert!(planned, "the offer is accepted: {plan}");
    assert_eq!(plan["plan"]["league"], json!("Settlers"), "{plan}");

    // A page's answer is the page's own fields and beside them the
    // render's context, every key the whole render carries but `pages`:
    // freshness, left_out, counts and policy stand as for the whole
    // render, and the page's text stands once (never twice, under `text`
    // and `pages[0].text`).
    let (_, whole) = tool(&mut mcp, "shop_render", json!({ "league": "Standard" }));
    let (_, page) = tool(
        &mut mcp,
        "shop_render",
        json!({ "league": "Standard", "page": 1 }),
    );
    for key in [
        "freshness",
        "left_out",
        "left_out_total",
        "counts",
        "policy",
        "leagues_held",
    ] {
        assert_eq!(page[key], whole[key], "{key}: {page}");
    }
    assert_eq!(page.get("pages"), None, "{page}");
    assert_eq!(page["number"], json!(1), "{page}");
    assert_eq!(page["text"], whole["pages"][0]["text"], "{page}");
    let text = serde_json::to_string(&page["text"]).unwrap();
    assert_eq!(page.to_string().matches(&text).count(), 1, "{page}");
    let keys = |doc: &Value| -> Vec<String> { doc.as_object().unwrap().keys().cloned().collect() };
    let mut expected: Vec<String> = keys(&whole)
        .into_iter()
        .filter(|k| k != "pages")
        .chain(keys(&whole["pages"][0]))
        .collect();
    expected.sort();
    let mut said = keys(&page);
    said.sort();
    assert_eq!(said, expected, "{page}");

    // The residue the status counts is the list's total, and its items:
    // the character's noted item, which carries `game.residue`.
    let (_, status) = tool(&mut mcp, "price_status", json!({ "league": "Standard" }));
    let (_, residue) = tool(
        &mut mcp,
        "price_list",
        json!({ "league": "Standard", "game_text": "residue" }),
    );
    assert_eq!(residue["total"], status["counts"]["residue"], "{residue}");
    assert_eq!(residue["total"], json!(1), "{residue}");
    assert_eq!(
        residue["items"][0]["subject"]["target"]["id"],
        json!("i-worn"),
        "{residue}"
    );
    assert_eq!(
        residue["items"][0]["game"]["residue"],
        json!(true),
        "{residue}"
    );

    // A tab name that starts like a price and does not read as one is
    // counted, the tabs and their items, and the list of `game_text`
    // `invalid_tab_name` holds them, alike on both surfaces: a public tab
    // named `~b/o 5000/2 chaos` recorded beside the seeded ones.
    {
        let mock = base.join("store").join("mock");
        let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
        let at = harness::now();
        let stash = |id: &str| Endpoint::Stash {
            realm: "pc".into(),
            league: "Standard".into(),
            id: id.into(),
            sub: None,
        };
        // the seed's listing, the tab added
        let listing = json!({ "stashes": [
            { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
              "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
            { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
            { "id": "r1", "name": "~b/o 5000/2 chaos", "type": "PremiumStash", "index": 3, "metadata": { "public": true } } ] });
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: "Standard".into(),
                },
                &json!({ "league": "Standard" }),
                200,
                &listing,
                at,
            )
            .unwrap();
        store
            .record(
                &stash("r1"),
                &json!({}),
                200,
                &json!({ "stash": { "id": "r1", "name": "~b/o 5000/2 chaos", "type": "PremiumStash", "items": [
                    { "id": "i-ratio-1", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 } ] } }),
                at,
            )
            .unwrap();
    }
    let (_, status) = tool(&mut mcp, "price_status", json!({ "league": "Standard" }));
    assert_eq!(status["counts"]["invalid_tab_names"], json!(1), "{status}");
    assert_eq!(
        status["counts"]["invalid_tab_name_items"],
        json!(1),
        "{status}"
    );
    let (ok, by_tool) = tool(
        &mut mcp,
        "price_list",
        json!({ "league": "Standard", "game_text": "invalid_tab_name" }),
    );
    assert!(ok, "{by_tool}");
    assert_eq!(by_tool["total"], json!(1), "{by_tool}");
    assert_eq!(
        by_tool["items"][0]["subject"]["target"]["id"],
        json!("i-ratio-1"),
        "{by_tool}"
    );
    let (_, by_cli) = cli(
        base,
        &[
            "price",
            "list",
            "--league",
            "Standard",
            "--game-text",
            "invalid_tab_name",
        ],
    );
    assert_spoken_as(
        &by_tool,
        &by_cli,
        "price_list invalid_tab_name is not what acq price list --json prints",
    );

    // The template is text to the tool and a file to the CLI: one page.
    let template = "[spoiler=\"shop\"]\n[items]\n[/spoiler]";
    std::fs::write(base.join("template.txt"), template).unwrap();
    let path = base.join("template.txt");
    let (ok, by_tool) = tool(
        &mut mcp,
        "shop_render",
        json!({ "league": "Standard", "template": template }),
    );
    assert!(ok, "{by_tool}");
    let (_, by_cli) = cli(
        base,
        &[
            "shop",
            "render",
            "--league",
            "Standard",
            "--template",
            path.to_str().unwrap(),
        ],
    );
    assert_spoken_as(&by_tool, &by_cli, "shop_render with a template");
    assert!(no_daemon_appeared(base), "a pricing read reached a daemon");
}

/// C46, C53 — listed whole, the items the shop document leaves off for a
/// reason reached 160 KB on one league, and `page` drops the counts. With
/// 60 items the game prices added to the seeded world, the default
/// document, the tool's and the CLI's the same, bounds the list
/// and counts them all in `left_out_total`; `expand` is `--expand`, and
/// both then list every one. The bound is the shop's (`acquisition-plan`).
/// With the policy cleared, both documents say how old the posted
/// items' facts are all the same (a missing policy is no reason to say
/// nothing of them).
#[test]
fn the_shop_document_bounds_what_it_leaves_out_alike_on_both_surfaces() {
    let dir = scratch("mcp-price-left-out");
    let base = &dir.0;
    written(base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let at = harness::now();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
                  "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
                { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
                { "id": "b1", "name": "Bulk", "type": "PremiumStash", "index": 3, "metadata": { "public": true } } ] }),
            at,
        )
        .unwrap();
    let bulk: Vec<Value> = (0..60)
        .map(|n| {
            json!({ "id": format!("i-bulk-{n}"), "name": "", "typeLine": "Chaos Orb",
                    "baseType": "Chaos Orb", "x": n % 12, "y": n / 12, "stackSize": 1,
                    "note": "~price 1 chaos" })
        })
        .collect();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "b1".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "b1", "name": "Bulk", "type": "PremiumStash", "items": bulk } }),
            at,
        )
        .unwrap();
    drop(store);
    let mut a = Annotations::open_for(&mock, UUID).unwrap();
    let policy = a
        .get(SYNC_POLICY_SCOPE, SYNC_POLICY_KEY, SYNC_POLICY_KIND)
        .unwrap()
        .expect("the seeded policy");
    a.delete(
        SYNC_POLICY_SCOPE,
        SYNC_POLICY_KEY,
        SYNC_POLICY_KIND,
        policy.revision,
        &Provenance::via("test"),
    )
    .unwrap();
    drop(a);

    let mut mcp = Mcp::start(base, &[]);
    let mut totals = Vec::new();
    for (args, verb) in [
        (json!({}), &["shop", "render"][..]),
        (
            json!({ "expand": true }),
            &["shop", "render", "--expand"][..],
        ),
    ] {
        let (tool_ok, by_tool) = tool(&mut mcp, "shop_render", args.clone());
        let (cli_ok, by_cli) = cli(base, verb);
        assert!(tool_ok && cli_ok, "{by_tool}\n{by_cli}");
        assert_spoken_as(
            &by_tool,
            &by_cli,
            &format!("shop_render {args} is not what acq {verb:?} --json prints"),
        );
        // the posted item's one tab, fetched, under no policy (C162)
        let freshness = &by_tool["freshness"];
        assert_eq!(freshness["policy"], "not_set", "{freshness}");
        let facts = &freshness["facts"];
        assert_eq!(facts["places"], 1, "{facts}");
        assert_eq!(facts["fetched"], 1, "{facts}");
        assert_eq!(facts["oldest_fetch_location"]["id"], "c1", "{facts}");
        assert!(facts["list_seen"].is_i64(), "{facts}");
        let listed = by_tool["left_out"].as_array().map_or(0, Vec::len);
        let total = by_tool["left_out_total"].as_u64().unwrap_or_default() as usize;
        totals.push((listed, total));
    }
    // `expand` is the CLI's `--expand`: the default bounds the list (the
    // bound itself is the shop's, `acquisition-plan`), expanded it is whole
    let [(listed, total), (all_listed, all_total)] = totals[..] else {
        unreachable!()
    };
    assert!(listed < total, "the default listed all {total}");
    assert_eq!(all_listed, all_total, "expanded, every one is listed");
    assert!(no_daemon_appeared(base));
}

/// C46, C52 — a write's receipt is the CLI's for the same write, the
/// revision named: two worlds seeded alike, one written through the
/// tools and one through `acq`, step for step — a create, a replace, a
/// clear, and a stale revision refused with the CLI's words.
#[test]
fn each_pricing_write_is_the_receipt_the_cli_prints() {
    let (by_mcp, by_acq) = (
        scratch("mcp-price-write-mcp"),
        scratch("mcp-price-write-cli"),
    );
    written(&by_mcp.0);
    written(&by_acq.0);
    let mut mcp = Mcp::start(&by_mcp.0, &[]);
    let steps: &[(&str, Value, &[&str], bool)] = &[
        (
            "price_set",
            json!({ "target": "item/i-map", "type": "exact", "amount": "12.50", "currency": "chaos" }),
            &["price", "set", "item/i-map", "exact", "12.50", "chaos"],
            true,
        ),
        (
            "price_set",
            json!({ "target": "item/i-map", "type": "b/o", "amount": "1/5", "currency": "divine", "if_revision": 1 }),
            &[
                "price",
                "set",
                "item/i-map",
                "b/o",
                "1/5",
                "divine",
                "--if-revision",
                "1",
            ],
            true,
        ),
        (
            "price_set",
            json!({ "target": "item/i-map", "type": "skip", "if_revision": 1 }),
            &["price", "set", "item/i-map", "skip", "--if-revision", "1"],
            false,
        ),
        (
            "price_set",
            json!({ "target": "tab/pc/nope", "type": "skip" }),
            &["price", "set", "tab/pc/nope", "skip"],
            true,
        ),
        (
            "price_set",
            json!({ "target": "item/i-noted", "type": "exact", "amount": "1", "currency": "exa" }),
            &["price", "set", "item/i-noted", "exact", "1", "exa"],
            false,
        ),
        (
            "price_clear",
            json!({ "target": "item/i-map", "if_revision": 2 }),
            &["price", "clear", "item/i-map", "--if-revision", "2"],
            true,
        ),
        (
            "price_set",
            json!({ "target": "item/i-map", "type": "skip", "if_revision": 2 }),
            &["price", "set", "item/i-map", "skip", "--if-revision", "2"],
            false,
        ),
        (
            "price_clear",
            json!({ "target": "item/i-plain", "if_revision": 1 }),
            &["price", "clear", "item/i-plain", "--if-revision", "1"],
            true,
        ),
        // a tab's row over a tab whose name prices its items: what they
        // resolve to after the write, and after the clear
        (
            "price_set",
            json!({ "target": "tab/pc/c1", "type": "exact", "amount": "7", "currency": "chaos" }),
            &["price", "set", "tab/pc/c1", "exact", "7", "chaos"],
            true,
        ),
        (
            "price_clear",
            json!({ "target": "tab/pc/c1", "if_revision": 1 }),
            &["price", "clear", "tab/pc/c1", "--if-revision", "1"],
            true,
        ),
    ];
    let mut told = Vec::new();
    for (name, args, verb, succeeds) in steps {
        let (tool_ok, by_tool) = tool(&mut mcp, name, args.clone());
        told.push(by_tool.clone());
        let (cli_ok, by_cli) = cli(&by_acq.0, verb);
        assert_eq!(
            (tool_ok, cli_ok),
            (*succeeds, *succeeds),
            "{name} {args} / acq {verb:?}: {by_tool}\n{by_cli}"
        );
        undo_alike(&by_tool, &by_cli, "acq price ");
        let (by_tool, by_cli) = offers_alike(by_tool, by_cli);
        assert_eq!(
            steady(by_tool, RECEIPT),
            steady(by_cli, RECEIPT),
            "{name} {args} is not what acq {verb:?} --json prints"
        );
    }
    // a tab row's receipt counts the tab's items as `price show` does,
    // after the write and after the clear; an item's carries no such count
    let (tab_set, tab_clear) = (&told[told.len() - 2], &told[told.len() - 1]);
    assert_eq!(
        tab_set["items_here_counts"]["by_relation"],
        json!({ "conflict": 2 }),
        "{tab_set}"
    );
    assert_eq!(tab_set["items_here_counts"]["total"], json!(2), "{tab_set}");
    // the folder's row still covers both once the tab's is cleared
    assert_eq!(
        tab_clear["items_here_counts"]["by_relation"],
        json!({ "conflict": 2 }),
        "{tab_clear}"
    );
    assert!(told[0].get("items_here_counts").is_none(), "{}", told[0]);

    // The tool's rows are stamped as the server's, and a row on a target
    // the facts do not hold is read through the surface: `price_status`
    // lists it whole, and `price_show` refuses it saying so (C35).
    let (_, shown) = tool(&mut mcp, "price_show", json!({ "target": "tab/pc/nope" }));
    assert!(
        shown["error"]
            .as_str()
            .is_some_and(|e| e.contains("at revision 1")),
        "{shown}"
    );
    let (_, status) = tool(&mut mcp, "price_status", json!({ "league": "Standard" }));
    let unmatched = status["rows"]["unmatched"].as_array().unwrap();
    let row = unmatched
        .iter()
        .find(|m| m["from"] == json!({ "scope": "tab", "realm": "pc", "id": "nope" }))
        .unwrap_or_else(|| panic!("the row is not listed whole: {status}"));
    assert_eq!(
        (&row["value"], &row["revision"], &row["written_via"]),
        (
            &json!({ "version": 1, "type": "skip" }),
            &json!(1),
            &json!("mcp")
        ),
        "{status}"
    );
    assert!(
        no_daemon_appeared(&by_mcp.0),
        "a pricing write reached a daemon"
    );
}

/// C52 — the MCP never replaces or clears a row it has not read: a set
/// or a clear naming no revision, over a row of the target's own, is
/// refused naming the current revision, and the row stands; with no row
/// of its own a clear says so, and a set creates. The same requests
/// through the CLI's default land — the MCP is the stricter.
#[test]
fn a_blind_replace_and_a_blind_clear_are_refused_naming_the_current_revision() {
    let dir = scratch("mcp-price-blind");
    let base = &dir.0;
    written(base);
    let mut mcp = Mcp::start(base, &[]);
    let shown = |mcp: &mut Mcp| {
        let (ok, view) = tool(mcp, "price_show", json!({ "target": "item/i-plain" }));
        assert!(ok, "{view}");
        view["listing"]["manual"].clone()
    };
    let names_revision_1 = |refusal: &Value| {
        let said = refusal["error"].as_str().unwrap_or_default();
        assert_eq!(refusal["revision"], json!(1), "{refusal}");
        assert!(said.contains("`if_revision` 1"), "{refusal}");
    };
    let before = shown(&mut mcp);
    assert_eq!(before["revision"], json!(1), "{before}");
    assert_eq!(
        before["from"],
        json!({ "scope": "item", "id": "i-plain" }),
        "{before}"
    );

    let (ok, refusal) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-plain", "type": "skip" }),
    );
    assert!(!ok, "a blind replace landed: {refusal}");
    names_revision_1(&refusal);
    assert_eq!(
        shown(&mut mcp),
        before,
        "the refused replace changed the row"
    );

    let (ok, refusal) = tool(&mut mcp, "price_clear", json!({ "target": "item/i-plain" }));
    assert!(!ok, "a blind clear landed: {refusal}");
    names_revision_1(&refusal);
    assert_eq!(shown(&mut mcp), before, "the refused clear changed the row");

    // A target with no row of its own: a clear says which nothing, as the
    // CLI's does; a set creates with no revision named.
    let (ok, refusal) = tool(&mut mcp, "price_clear", json!({ "target": "item/i-map" }));
    assert!(!ok);
    let (_, by_cli) = cli(base, &["price", "clear", "item/i-map"]);
    assert_spoken_as(&refusal, &by_cli, "price_clear item/i-map");
    let (ok, receipt) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "no_price" }),
    );
    assert!(ok, "{receipt}");
    assert_eq!(receipt["prior"], Value::Null, "{receipt}");

    // The CLI's default is the blind form, over the same row.
    let (ok, receipt) = cli(base, &["price", "set", "item/i-plain", "skip"]);
    assert!(ok, "{receipt}");
    assert_eq!(receipt["prior"]["revision"], json!(1), "{receipt}");
    assert!(no_daemon_appeared(base));
}

/// C46 — the MCP opens for a verb what the CLI opens for it: a clear
/// reads and writes intent alone, so a facts database the CLI's clear
/// never opens cannot refuse the tool's. With the facts removed after
/// seeding, a revisioned clear lands on both surfaces alike and leaves no
/// facts file behind; with a file in their place that is no database, it
/// lands alike again and the file is left as it was.
#[test]
fn a_clear_lands_alike_on_both_surfaces_without_the_facts() {
    let (by_mcp, by_acq) = (
        scratch("mcp-price-clear-mcp"),
        scratch("mcp-price-clear-cli"),
    );
    written(&by_mcp.0);
    written(&by_acq.0);
    let facts = |base: &Path| account_path(&base.join("store").join("mock"), USER);
    let remove = |base: &Path| {
        let path = facts(base);
        for suffix in ["", "-wal", "-shm"] {
            let mut p = path.clone().into_os_string();
            p.push(suffix);
            let _ = std::fs::remove_file(PathBuf::from(p));
        }
        path
    };
    let mut mcp = Mcp::start(&by_mcp.0, &[]);
    let clear = |mcp: &mut Mcp, target: &str| {
        let (tool_ok, by_tool) = tool(
            mcp,
            "price_clear",
            json!({ "target": target, "if_revision": 1 }),
        );
        let (cli_ok, by_cli) = cli(&by_acq.0, &["price", "clear", target, "--if-revision", "1"]);
        assert!(tool_ok && cli_ok, "{by_tool}\n{by_cli}");
        undo_alike(&by_tool, &by_cli, "acq price ");
        assert_eq!(
            steady(by_tool.clone(), RECEIPT),
            steady(by_cli.clone(), RECEIPT)
        );
        (by_tool, by_cli)
    };

    let (gone_mcp, gone_acq) = (remove(&by_mcp.0), remove(&by_acq.0));
    clear(&mut mcp, "item/i-plain");
    assert!(
        !gone_mcp.exists() && !gone_acq.exists(),
        "a clear made a facts file"
    );

    for base in [&by_mcp.0, &by_acq.0] {
        std::fs::write(facts(base), "not a database").unwrap();
    }
    // the folder's row cleared with no facts to count its items in: the
    // receipt says why, alike on both surfaces, and names the `price show` that
    // counts them
    let (by_tool, by_cli) = clear(&mut mcp, "tab/pc/f1");
    for doc in [&by_tool, &by_cli] {
        let unavailable = &doc["counts_unavailable"];
        assert!(
            unavailable["why"]
                .as_str()
                .is_some_and(|w| w.contains("the facts could not be read")),
            "{doc}"
        );
        assert_eq!(
            unavailable["reads"].as_array().map(Vec::len),
            Some(1),
            "{doc}"
        );
    }
    assert_eq!(
        by_tool["counts_unavailable"]["why"],
        by_cli["counts_unavailable"]["why"]
    );
    assert_eq!(
        by_tool["counts_unavailable"]["reads"][0]["tool"],
        json!("price_show")
    );
    assert_eq!(
        std::fs::read_to_string(facts(&by_mcp.0)).unwrap(),
        "not a database"
    );
    assert!(no_daemon_appeared(&by_mcp.0));
}

/// A cleared row takes a revision, and the next write's continues from
/// it. The pricing model says so, read once by name (`describe` with
/// names [`pricing`]).
#[test]
fn the_price_write_tools_say_a_clear_takes_a_revision() {
    let dir = scratch("mcp-price-clear-revision");
    let mut mcp = Mcp::start(&dir.0, &[]);
    let result = mcp.result("describe", json!({ "names": ["pricing"] }));
    let said = result["content"][0]["text"].as_str().unwrap_or_default();
    assert!(
        said.contains(
            "A clear takes a revision too, so the next write's revision continues from it"
        ),
        "{said}"
    );
}

/// A game note on an item beats the hand row on its tab, as the item's
/// `why` says, and `describe`'s pricing model says it too: the
/// `effective` entry says who decides: the most specific statement, the
/// game's on a tie (C69, C81).
#[test]
fn the_pricing_model_says_the_most_specific_statement_decides() {
    let dir = scratch("mcp-price-decides");
    let mut mcp = Mcp::start(&dir.0, &[]);
    let (ok, doc) = tool(&mut mcp, "describe", json!({ "names": ["effective"] }));
    assert!(ok, "{doc}");
    let said = doc["pricing"][0]["what"].as_str().unwrap_or_default();
    assert!(
        said.contains("The most specific statement decides, the game's on a tie")
            && said.contains("an item's note before a hand row on its tab"),
        "{doc}"
    );
}

/// A pricing refusal speaks the request's words (C143), never a CLI flag
/// a tool text must translate ("--league is `league`, --in is `in`"), so
/// nothing is spelled after them: the
/// conflict over a row the target already has names `if_revision`, its
/// read-back the `price_show` call it offers; a container argument given
/// an item names `in`.
#[test]
fn a_pricing_refusal_names_each_argument_in_the_requests_words() {
    let dir = scratch("mcp-price-spelled");
    let base = &dir.0;
    written(base);
    let mut mcp = Mcp::start(base, &[]);
    let (ok, refusal) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-plain", "type": "skip" }),
    );
    assert!(!ok, "{refusal}");
    assert_eq!(refusal["kind"], "conflict", "{refusal}");
    let said = refusal["error"].as_str().unwrap_or_default();
    assert!(said.contains("`if_revision` 1"), "{refusal}");
    assert_eq!(
        sent(&refusal)[1],
        json!({
            "request": { "target": "item/i-plain", "account": USER },
            "tool": "price_show",
        }),
        "{refusal}"
    );
    let (ok, refusal) = tool(&mut mcp, "price_list", json!({ "in": "item/i-plain" }));
    assert!(!ok, "{refusal}");
    assert_eq!(
        refusal["error"], "`in` takes a container (tab, substash or character), not an item",
        "{refusal}"
    );
}

/// C53, the read economy: past ten, `price_list` and
/// `price_show` list ten beside the whole counts and `expand` returns
/// every item, each the document `acq price … --json` prints for the same
/// request — over a league Big of one map tab with thirteen unpriced
/// items, which only `effective: "none"` selects. The listing rule is
/// the planner's (`listing.rs`); here, the adapter's mapping of `limit`
/// and `expand` past ten.
#[test]
fn price_list_and_price_show_list_ten_and_expand_returns_every_item_past_ten() {
    let dir = scratch("mcp-price-bound");
    let base = &dir.0;
    written(base);
    let mock = base.join("store").join("mock");
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let at = harness::now();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Big".into(),
            },
            &json!({ "league": "Big" }),
            200,
            &json!({ "stashes": [ { "id": "b1", "name": "Many", "type": "MapStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    let items: Vec<Value> = (0..13)
        .map(|i| json!({ "id": format!("i-b{i:02}"), "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": i, "y": 0, "stackSize": 1 }))
        .collect();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Big".into(),
                id: "b1".into(),
                sub: None,
            },
            &json!({ "league": "Big" }),
            200,
            &json!({ "stash": { "id": "b1", "name": "Many", "type": "MapStash", "items": items } }),
            at,
        )
        .unwrap();
    drop(store);
    let mut mcp = Mcp::start(base, &[]);
    let listed = |doc: &Value, key: &str| doc[key].as_array().unwrap().len();
    for (args, verb, key, n) in [
        (
            json!({ "league": "Big", "effective": "none" }),
            &["price", "list", "--league", "Big", "--effective", "none"][..],
            "items",
            10,
        ),
        (
            json!({ "league": "Big", "effective": "none", "expand": true }),
            &[
                "price",
                "list",
                "--league",
                "Big",
                "--effective",
                "none",
                "--expand",
            ][..],
            "items",
            13,
        ),
    ] {
        let (ok, by_tool) = tool(&mut mcp, "price_list", args.clone());
        assert!(ok, "{by_tool}");
        assert_eq!(listed(&by_tool, key), n, "{args}");
        assert_eq!(by_tool["total"], 13);
        assert_eq!(by_tool["counts"]["left_out"], 13 - n);
        let (_, by_cli) = cli(base, verb);
        assert_spoken_as(
            &by_tool,
            &by_cli,
            &format!("price_list {args} is not what acq {verb:?} --json prints"),
        );
    }
    for (args, verb, n) in [
        (
            json!({ "target": "tab/pc/b1" }),
            &["price", "show", "tab/pc/b1"][..],
            10,
        ),
        (
            json!({ "target": "tab/pc/b1", "expand": true }),
            &["price", "show", "tab/pc/b1", "--expand"][..],
            13,
        ),
    ] {
        let (ok, by_tool) = tool(&mut mcp, "price_show", args.clone());
        assert!(ok, "{by_tool}");
        assert_eq!(listed(&by_tool, "items_here"), n, "{args}");
        assert_eq!(by_tool["items_here_counts"]["total"], 13);
        let (_, by_cli) = cli(base, verb);
        assert_spoken_as(
            &by_tool,
            &by_cli,
            &format!("price_show {args} is not what acq {verb:?} --json prints"),
        );
    }
    assert!(no_daemon_appeared(base));
}

/// A conflict's `current` is the stored row, data, never this server's
/// prose, or a row whose actor names a command would come back spelled.
/// Over such a row a set at a stale revision is
/// `conflict`, its `current` exactly the stored row `price_show` prints
/// as `manual`, less the age words an answer adds.
#[test]
fn a_conflicts_current_is_the_row_price_show_prints_verbatim() {
    let dir = scratch("mcp-price-current");
    let base = &dir.0;
    written(base);
    Annotations::open_for(&base.join("store").join("mock"), UUID)
        .unwrap()
        .put::<Buyout>(
            "item",
            "i-map",
            &json!({ "version": 1, "type": "skip" }),
            None,
            &Provenance {
                written_via: "test".into(),
                actor: Some("acq search --count tab".into()),
            },
        )
        .unwrap();
    let mut mcp = Mcp::start(base, &[]);
    let (ok, view) = tool(&mut mcp, "price_show", json!({ "target": "item/i-map" }));
    assert!(ok, "{view}");
    let manual = view["listing"]["manual"].clone();
    assert_eq!(manual["actor"], "acq search --count tab", "{view}");
    assert!(manual.get("updated_at_age").is_some(), "{view}");
    let (ok, refusal) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "no_price", "if_revision": 9 }),
    );
    assert!(!ok, "{refusal}");
    assert_eq!(refusal["kind"], "conflict", "{refusal}");
    assert_eq!(refusal["current"].clone(), manual, "{refusal}");
}

/// The receipt shape: a write's receipt on this server carries
/// `revision`, the one the next write names, and `undo`, a request in the
/// refusal's offer shape, naming the tool it goes to where another's;
/// sent back as printed it puts `prior` back — price_set's
/// create by price_clear naming the revision written, price_clear's by
/// price_set naming none (a create, landing past the tombstone), a
/// replace's by price_set naming the revision written.
#[test]
fn every_receipts_undo_sent_back_as_printed_puts_the_prior_back() {
    let dir = scratch("mcp-price-undo");
    written(&dir.0);
    let mut mcp = Mcp::start(&dir.0, &[]);
    let sent = |mcp: &mut Mcp, called: &str, doc: &Value| -> (String, Value) {
        let undo = &doc["undo"];
        let to = undo["tool"].as_str().unwrap_or(called).to_string();
        assert_ne!(undo.get("tool"), Some(&json!(called)), "{doc}");
        let (ok, back) = tool(mcp, &to, undo["request"].clone());
        assert!(ok, "{to} {}: {back}", undo["request"]);
        (to, back)
    };
    let manual = |mcp: &mut Mcp| {
        tool(mcp, "price_show", json!({ "target": "item/i-map" })).1["listing"]["manual"].clone()
    };

    let (ok, created) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "exact", "amount": "12.5", "currency": "chaos" }),
    );
    assert!(ok, "{created}");
    assert_eq!(created["revision"], json!(1));
    assert_eq!(
        created["undo"],
        json!({
            "request": { "target": "item/i-map", "if_revision": 1, "account": USER },
            "says": "undoes it",
            "tool": "price_clear",
        })
    );
    let (to, cleared) = sent(&mut mcp, "price_set", &created);
    assert_eq!(to, "price_clear");
    assert_eq!(manual(&mut mcp), Value::Null);
    assert_eq!(
        (&cleared["written"], &cleared["revision"]),
        (&Value::Null, &json!(2))
    );
    assert_eq!(cleared["undo"]["tool"], json!("price_set"));
    assert_eq!(
        cleared["undo"]["request"],
        json!({ "target": "item/i-map", "type": "exact", "amount": "12.5",
                "currency": "chaos", "account": USER }),
        "a create names no revision"
    );
    let (_, recreated) = sent(&mut mcp, "price_clear", &cleared);
    assert_eq!(
        (&recreated["prior"], &recreated["revision"]),
        (&Value::Null, &json!(3))
    );
    assert_eq!(manual(&mut mcp)["value"], created["written"]["value"]);

    let (ok, replaced) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "skip", "if_revision": 3 }),
    );
    assert!(ok, "{replaced}");
    assert_eq!(
        replaced["undo"].get("tool"),
        None,
        "the same tool: {replaced}"
    );
    // a create's clear goes stale once a replace moves the row, and the
    // replace's undo puts the prior back, never "no price". Beside its
    // undo a replace offers the clear of the row at the revision it
    // wrote; a create offers none, its undo the clear.
    assert_eq!(created.get("clear"), None, "{created}");
    assert_eq!(cleared.get("clear"), None, "{cleared}");
    assert_eq!(
        replaced["clear"],
        json!({
            "request": { "target": "item/i-map", "if_revision": 4, "account": USER },
            "says": "clears it: no price by hand",
            "tool": "price_clear",
        })
    );
    let (_, restored) = sent(&mut mcp, "price_set", &replaced);
    assert_eq!(restored["prior"].clone(), replaced["written"].clone());
    assert_eq!(manual(&mut mcp)["value"], created["written"]["value"]);
    // sent back as printed, the restore's clear leaves no row
    let (ok, gone) = tool(
        &mut mcp,
        "price_clear",
        restored["clear"]["request"].clone(),
    );
    assert!(ok, "{gone}");
    assert_eq!(manual(&mut mcp), Value::Null);
    assert!(no_daemon_appeared(&dir.0));
}

/// `price_set` on an item in a map tab's substash does not land silently
/// (the CLI's twin is `seat_faults.rs`'s): the receipt's `note` says the shop
/// blocks it, in the shop's own words, and the row stands; an item in a tab has
/// none.
#[test]
fn a_price_set_in_a_substash_says_the_shop_blocks_it() {
    let dir = scratch("mcp-substash-note");
    written(&dir.0);
    let mut mcp = Mcp::start(&dir.0, &[]);
    let (ok, receipt) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "skip" }),
    );
    assert!(ok, "{receipt}");
    assert_eq!(
        receipt["note"],
        json!(acquisition_plan::pricing::substash_note()),
        "{receipt}"
    );
    let (ok, receipt) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-noted", "type": "skip" }),
    );
    assert!(ok, "{receipt}");
    assert_eq!(receipt.get("note"), None, "{receipt}");
}

/// A write refused for its revision offers a way on (the CLI's twin is
/// `seat_faults.rs`'s), so a printed request removes a row after a
/// replace: the refusal offers the same write at the revision it names
/// now, sent back as printed to the same tool: the live row's, for a
/// clear and for a price, or `if_revision: 0`, the create, over a
/// cleared row.
#[test]
fn a_price_conflict_offers_the_write_at_the_revision_it_names() {
    let dir = scratch("mcp-conflict-offer");
    written(&dir.0);
    let mut mcp = Mcp::start(&dir.0, &[]);
    let manual = |mcp: &mut Mcp| {
        tool(mcp, "price_show", json!({ "target": "item/i-map" })).1["listing"]["manual"].clone()
    };
    let (ok, created) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "exact", "amount": "2", "currency": "divine" }),
    );
    assert!(ok, "{created}");
    let (ok, replaced) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "exact", "amount": "3", "currency": "divine",
                "if_revision": 1 }),
    );
    assert!(ok, "{replaced}");

    // the create's undo, now stale: refused, offering the clear at 2
    let (ok, refused) = tool(&mut mcp, "price_clear", created["undo"]["request"].clone());
    assert!(!ok, "{refused}");
    assert_eq!(
        sent(&refused),
        json!([{
            "request": { "target": "item/i-map", "if_revision": 2, "account": USER },
        }, {
            "request": { "target": "item/i-map", "account": USER },
            "tool": "price_show",
        }]),
        "{refused}"
    );
    let (ok, cleared) = tool(
        &mut mcp,
        "price_clear",
        refused["offers"][0]["request"].clone(),
    );
    assert!(ok, "{cleared}");
    assert_eq!(manual(&mut mcp), Value::Null);

    // a set at a wrong revision over the cleared row: offered as a create
    let (ok, refused) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "exact", "amount": "4", "currency": "divine",
                "if_revision": 7 }),
    );
    assert!(!ok, "{refused}");
    assert_eq!(
        sent(&refused),
        json!([{
            "request": { "target": "item/i-map", "type": "exact", "amount": "4",
                         "currency": "divine", "if_revision": 0, "account": USER },
        }]),
        "{refused}"
    );
    let (ok, landed) = tool(
        &mut mcp,
        "price_set",
        refused["offers"][0]["request"].clone(),
    );
    assert!(ok, "{landed}");
    assert_eq!(manual(&mut mcp)["value"]["amount"], json!("4"));

    // and at a wrong revision over the row that stands: offered over it
    let (ok, refused) = tool(
        &mut mcp,
        "price_set",
        json!({ "target": "item/i-map", "type": "exact", "amount": "5", "currency": "divine",
                "if_revision": 7 }),
    );
    assert!(!ok, "{refused}");
    let again = &refused["offers"][0]["request"];
    assert_eq!(again["if_revision"], landed["revision"], "{refused}");
    let (ok, landed) = tool(&mut mcp, "price_set", again.clone());
    assert!(ok, "{landed}");
    assert_eq!(manual(&mut mcp)["value"]["amount"], json!("5"));
    assert!(no_daemon_appeared(&dir.0));
}

/// The receipt shape: `set_sync_policy` answers the shape every write
/// answers, its `undo` a request to the same tool — the prior written
/// back whole (`replace`) over the revision this write left — which, sent
/// back as printed, lands; a first policy's is `policy_clear` at the
/// revision it wrote, and a clear's undo, `set_sync_policy` as a create,
/// sent back as printed, puts the policy back.
#[test]
fn a_policy_receipts_undo_sent_back_as_printed_puts_the_prior_back() {
    let dir = scratch("mcp-policy-undo");
    let mock = dir.0.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    Index::load(&mock)
        .unwrap()
        .record_login(USER, UUID, false, harness::now())
        .unwrap();
    let mut mcp = Mcp::start(&dir.0, &[]);
    let pc = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
        { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let poe2 = json!({ "version": 3, "realms": { "poe2": { "leagues": { "Standard":
        { "characters": "all", "max_age_seconds": 600 } } } } });
    let (ok, first) = tool(&mut mcp, "set_sync_policy", json!({ "value": pc }));
    assert!(ok, "{first}");
    assert_eq!(
        (&first["prior"], &first["revision"]),
        (&Value::Null, &json!(1))
    );
    assert_eq!(
        first["target"],
        json!({ "account": USER, "realms": ["pc"] })
    );
    assert_eq!(
        first["undo"],
        json!({ "request": { "if_revision": 1, "account": USER }, "says": "undoes it",
                "tool": "policy_clear" }),
        "{first}"
    );
    let (ok, merged) = tool(
        &mut mcp,
        "set_sync_policy",
        json!({ "value": poe2, "if_revision": 1 }),
    );
    assert!(ok, "{merged}");
    assert_eq!(merged["prior"]["value"], pc);
    // the policy in words, the same lines on the receipt, the read and
    // the CLI's; their wording is the verbs' golden
    let said = &merged["said"];
    assert_eq!(said.as_array().map(Vec::len), Some(2), "{merged}");
    let (_, shown) = tool(&mut mcp, "sync_policy", json!({}));
    let out = harness::acq_with(&dir.0, &["policy", "show", "--json"], &[]);
    let by_cli: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((&shown["said"], &by_cli["said"]), (said, said));
    assert_eq!(
        merged["undo"],
        json!({
            "request": { "value": pc, "if_revision": 2, "replace": true, "account": USER },
            "says": "puts the prior policy back, whole",
        }),
        "the same tool, so no `tool`"
    );
    let (ok, back) = tool(
        &mut mcp,
        "set_sync_policy",
        merged["undo"]["request"].clone(),
    );
    assert!(ok, "{back}");
    assert_eq!((&back["revision"], &back["value"]), (&json!(3), &pc));
    assert_eq!(back["prior"].clone(), merged["written"].clone());
    let (ok, cleared) = tool(&mut mcp, "policy_clear", json!({ "if_revision": 3 }));
    assert!(ok, "{cleared}");
    assert_eq!(
        (
            &cleared["written"],
            &cleared["revision"],
            &cleared["undo"]["tool"]
        ),
        (&Value::Null, &json!(4), &json!("set_sync_policy")),
        "{cleared}"
    );
    let (ok, again) = tool(
        &mut mcp,
        "set_sync_policy",
        cleared["undo"]["request"].clone(),
    );
    assert!(ok, "{again}");
    assert_eq!((&again["revision"], &again["value"]), (&json!(5), &pc));
}

/// A price write and a policy write over an annotation file another
/// process holds past the wait (`ACQ_ANNOTATION_WAIT=0`) are refused, kind
/// `store`, in the same sentence `acq` prints for each, held by its
/// golden (`acquisition-cli/tests/goldens/price_json/a_busy_intent_file.txt`):
/// no store name, nothing written, run it again.
#[test]
fn a_busy_intent_file_is_refused_in_the_clis_sentence() {
    let dir = scratch("mcp-price-busy");
    let base = &dir.0;
    written(base);
    let mock = base.join("store").join("mock");
    let holder =
        rusqlite::Connection::open(acquisition_store::annotations_path(&mock, UUID)).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let mut mcp = Mcp::start(base, &[("ACQ_ANNOTATION_WAIT", "0")]);
    let policy = json!({ "version": 3, "realms": { "pc": { "leagues": { "Standard":
        { "tabs": "all", "max_age_seconds": 3600 } } } } });
    let policy_text = policy.to_string();
    for (name, args, cli_args) in [
        (
            "price_set",
            json!({ "target": "item/i-map", "type": "exact", "amount": "2", "currency": "divine" }),
            vec!["price", "set", "item/i-map", "exact", "2", "divine"],
        ),
        (
            "set_sync_policy",
            json!({ "value": policy }),
            vec!["policy", "set", policy_text.as_str()],
        ),
    ] {
        let (ok, doc) = tool(&mut mcp, name, args);
        assert!(!ok, "{name} landed: {doc}");
        assert_eq!(doc["kind"], "store", "{doc}");
        let said = doc["error"].as_str().unwrap_or_default();
        assert!(!said.contains("annotation"), "{said}");
        let out = harness::acq_with(
            base,
            &[cli_args.as_slice(), &["--json"]].concat(),
            &[("ACQ_ANNOTATION_WAIT", "0")],
        );
        let by_cli: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(doc["error"], by_cli["error"], "{name}: {doc}\n{by_cli}");
    }
    holder.execute_batch("ROLLBACK").unwrap();
}
