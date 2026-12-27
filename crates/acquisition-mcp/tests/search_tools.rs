//! The item search over MCP: `search`, `describe` and `show` are
//! adapters of `acquisition-search` as `acq search` and `acq show` are,
//! so what a tool returns is the document the CLI's `--json` prints —
//! the answer whole on success, `{"error", "kind", "readings",
//! "offers"}` in a result marked `isError` on a refusal — and every
//! request an answer or a refusal holds is sent back as it was printed.
//! The acceptance set's agent questions, AQ1–AQ5, are asked through the
//! tool over a fixture whose every count is worked by hand below. Facts are seeded through
//! the store crate; no daemon runs.

use crate::harness;

use std::path::{Path, PathBuf};

use acquisition_store::index::account_path;
use acquisition_store::{Endpoint, FactsWriter};
use harness::seeded::{
    ALICE, ALICE_PC_STANDARD_ITEMS, BOB, EARLY, EXPLICIT_LIFE_70, PC, STANDARD, Seeded,
};
use harness::{Mcp, acq, assert_spoken_as, no_daemon_appeared};
use harness::{Scratch, scratch};
use serde_json::{Value, json};

const USER: &str = ALICE;

/// A scratch world, a server over it, and the `acq` beside the server.
struct Seat {
    base: PathBuf,
    mcp: Mcp,
    files: usize,
    /// Removed last, after the server is gone.
    _scratch: Scratch,
}

/// Where the server and the `acq` beside it look for the mock's stores.
pub(crate) fn stores(base: &Path) -> PathBuf {
    base.join("store").join("mock")
}

fn item(id: &str, name: &str, base: &str, rarity: &str, more: Value) -> Value {
    let mut v = json!({ "id": id, "name": name, "typeLine": base, "baseType": base, "rarity": rarity,
                        "frameTypeId": rarity, "identified": true, "ilvl": 84, "x": 0, "y": 0 });
    for (k, value) in more.as_object().unwrap() {
        v[k] = value.clone();
    }
    v
}

fn record(store: &mut FactsWriter, ep: Endpoint, realm: &str, body: Value, at: i64) {
    store
        .record(
            &ep,
            &json!({ "realm": realm, "league": "Standard" }),
            200,
            &body,
            at,
        )
        .unwrap();
}

fn stash(realm: &str, id: &str) -> Endpoint {
    Endpoint::Stash {
        realm: realm.into(),
        league: "Standard".into(),
        id: id.into(),
        sub: None,
    }
}

/// The seeded world's [`Seeded::home`], written at [`EARLY`] under the
/// store root the server reads: beside the priced tabs and the character,
/// six pc items in two tabs of Standard and a third tab never fetched,
/// every count below worked from this list:
///
/// | id | tab | rarity | base | lines |
/// | --- | --- | --- | --- | --- |
/// | `r1` | Rings | rare | Two-Stone Ring | life 95, fire res 65 |
/// | `r2` | Rings | rare | Two-Stone Ring | life 20 (implicit) and 75, fire res 40 |
/// | `kaom` | Dump | unique | Glorious Plate | life 500 |
/// | `r3` | Dump | rare | Two-Stone Ring | implicit unread, life 40 |
/// | `plain` | Dump | rare | Iron Ring | mana 20 |
/// | `str` | Dump | rare | Iron Ring | strength 25 |
///
/// and four Chaos Orb stacks with no line: two in the priced tab, one in
/// the map substash, one on the character.
pub(crate) fn written(base: &Path) -> PathBuf {
    Seeded::home().write(&base.join("store"), EARLY)
}

/// [`written`] and Bob, a second account with items of his own, added to
/// the store `written` wrote.
pub(crate) fn add_bob(base: &Path) {
    Seeded::owner()
        .accounts(&[ALICE, BOB])
        .scopes(&[(PC, STANDARD)])
        .beyond(&Seeded::home())
        .write(&base.join("store"), EARLY);
}

/// What the CLI's `--json` printed: the document, and whether it exited 0.
fn cli(base: &Path, args: &[&str]) -> (Value, bool) {
    let out = acq(base, &[&["--json"], args].concat());
    let stdout = String::from_utf8(out.stdout.clone()).unwrap();
    let doc = serde_json::from_str(&stdout).unwrap_or_else(|e| {
        panic!(
            "acq {args:?} printed no one JSON document ({e}):\n{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (doc, out.status.success())
}

impl Seat {
    /// The seeded fixture and a server over it.
    fn new() -> Seat {
        let scratch = scratch("mcp-search");
        written(&scratch.0);
        Seat::over(scratch)
    }

    /// A server over `world`, written at [`EARLY`].
    fn of(world: Seeded) -> Seat {
        let scratch = scratch("mcp-search");
        world.write(&scratch.0.join("store"), EARLY);
        Seat::over(scratch)
    }

    fn over(scratch: Scratch) -> Seat {
        let base = scratch.0.clone();
        let mcp = Mcp::start(&base, &[]);
        Seat {
            base,
            mcp,
            files: 0,
            _scratch: scratch,
        }
    }

    /// One tool call: the document, and whether the result was marked an
    /// error: the JSON whole and no text — the result's one content
    /// block is the document, and nothing else stands beside it.
    fn call(&mut self, tool: &str, args: &Value) -> (Value, bool) {
        let result = self.mcp.result(tool, args.clone());
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 1, "{tool} {args}: {result}");
        let doc = harness::document(&result);
        assert!(doc.is_object(), "{tool} {args}: {result}");
        (doc, result["isError"] == json!(true))
    }

    /// A request through `search`: the document, and whether it was a
    /// refusal. That it is `acq search --request`'s is one test,
    /// `the_search_tool_is_acq_search_request`; both doors call the same
    /// functions (C46), so the rest ask the tool alone.
    fn search(&mut self, request: &Value) -> (Value, bool) {
        self.call("search", request)
    }

    /// A request through `search` held equal to the same request through
    /// `acq search --request`: one document, and a refusal on both or on
    /// neither.
    fn search_beside_the_cli(&mut self, request: &Value) -> (Value, bool) {
        self.files += 1;
        let file = self.base.join(format!("request-{}.json", self.files));
        std::fs::write(&file, request.to_string()).unwrap();
        let (printed, ok) = cli(&self.base, &["search", "--request", file.to_str().unwrap()]);
        let (doc, refused) = self.call("search", request);
        assert_spoken_as(&doc, &printed, &format!("search {request}"));
        assert_eq!(refused, !ok, "search {request}: {doc}");
        (doc, refused)
    }

    fn answer(&mut self, request: &Value) -> Value {
        let (doc, refused) = self.search(request);
        assert!(!refused, "search {request} was refused: {doc}");
        doc
    }

    fn refusal(&mut self, request: &Value) -> Value {
        let (doc, refused) = self.search(request);
        assert!(refused, "search {request} answered: {doc}");
        doc
    }
}

/// What `describe` with names [`name`] sends, as an agent reads it: the
/// result's text. The anatomy of an answer and a translation's report
/// are read here on demand, never in the tool list.
fn described(seat: &mut Seat, name: &str) -> String {
    let result = seat.mcp.result("describe", json!({ "names": [name] }));
    assert!(result["isError"] != json!(true), "{name}: {result}");
    result["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn ids(answer: &Value) -> Vec<&str> {
    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect()
}

/// AQ3's adapter part: `show` forwards `against`, a query as a request
/// holds one, and the outcome is read back (r2's two life lines are 20
/// and 75: no one occurrence reaches 90). What a row names and a zero
/// answer offers are the search crate's (`answer.rs`).
#[test]
fn aq3_show_forwards_against_and_says_why_not() {
    let mut seat = Seat::new();
    let text = "\"+# to maximum Life\">=90";
    let (shown, refused) = seat.call("show", &json!({ "id": "r2", "against": { "text": text } }));
    assert!(!refused, "{shown}");
    assert_eq!(shown["against"]["outcome"], "no_match", "{shown}");
    assert_eq!(
        shown["against"]["query"]["text"], "line(\"# to maximum Life\" arg1>=90)",
        "{shown}"
    );
}

/// AQ4's adapter part: `show` with `body: true` is `acq show --body`,
/// the stored body verbatim.
#[test]
fn aq4_show_with_its_body_is_the_clis() {
    let mut seat = Seat::new();
    let (with_body, refused) = seat.call("show", &json!({ "id": "kaom", "body": true }));
    assert!(!refused, "{with_body}");
    assert!(
        with_body["body"].as_str().unwrap().contains("Kaom's Heart"),
        "{with_body}"
    );
    assert_eq!(with_body, cli(&seat.base, &["show", "kaom", "--body"]).0);
}

/// C109, C47: four hundred nested parentheses would abort the server,
/// which is resident — a stack overflow, every later call unanswered. A query
/// nested past the limit is an authoring error like any other, the tree
/// as the text, and the server answers the next call.
#[test]
fn a_query_nested_too_deep_is_refused_and_the_server_answers_the_next_call() {
    let mut seat = Seat::new();
    for text in [
        format!("{}rarity=rare{}", "(".repeat(400), ")".repeat(400)),
        format!("{}ilvl>=3{}", "undecided(".repeat(102), ")".repeat(102)),
        format!("{}rarity=rare", "-".repeat(33)),
    ] {
        let e = seat.refusal(&json!({ "query": { "text": text } }));
        assert_eq!(e["kind"], "too_deep", "{e}");
        assert_eq!(
            ids(&seat.answer(&json!({ "query": { "text": "id:r1" } }))),
            ["r1"]
        );
    }
    let tree = (0..33).fold(
        json!({ "field": "rarity", "op": "=", "value": "rare" }),
        |inner, _| json!({ "not": inner }),
    );
    let e = seat.refusal(&json!({ "query": { "tree": tree } }));
    assert_eq!(e["kind"], "too_deep", "{e}");
    assert_eq!(
        ids(&seat.answer(&json!({ "query": { "text": "id:r1" } }))),
        ["r1"]
    );
}

/// An authoring error is the CLI's document in a result marked an error,
/// never a protocol error: its readings are what an agent reads next. One
/// on `search` and one on `show`; the kinds themselves are the search
/// crate's (`refusal.rs`).
#[test]
fn an_authoring_error_is_a_result_with_its_kind_and_readings() {
    let mut seat = Seat::new();
    let (e, is_error) = seat.search(&json!({ "query": { "text": "ring" } }));
    assert!(is_error, "{e}");
    assert_eq!(e["kind"], "bare_word", "{e}");
    assert!(!e["readings"].as_array().unwrap().is_empty(), "{e}");
    let (e, is_error) = seat.call(
        "show",
        &json!({ "id": "r1", "against": { "text": "ring" } }),
    );
    assert!(is_error, "{e}");
    assert_eq!(e["kind"], "bare_word", "{e}");
    assert!(!e["readings"].as_array().unwrap().is_empty(), "{e}");
}

/// A malformed `against`, one that is no query as a request holds one, is
/// refused before any store is read: `tree`, as the request's own
/// malformed query is, in a result marked an error.
#[test]
fn a_malformed_against_is_refused_as_a_tree() {
    let mut seat = Seat::new();
    for against in [
        json!({ "txt": "rarity=rare" }),
        json!(5),
        json!("rarity=rare"),
    ] {
        let (e, is_error) = seat.call("show", &json!({ "id": "r1", "against": against }));
        assert!(is_error, "{against}: {e}");
        assert_eq!(e["kind"], "tree", "{against}: {e}");
        assert!(
            e["error"]
                .as_str()
                .unwrap()
                .starts_with("`against` is a query as a request holds one"),
            "{against}: {e}"
        );
    }
}

/// `describe` is `acq search --describe`: the index where nothing is
/// named, everything whole under `all` (C53), or the entries
/// named, with no store read — it answers over an empty world.
#[test]
fn describe_is_the_clis_and_reads_no_store() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let (index, refused) = seat.call("describe", &json!({}));
    assert!(!refused, "{index}");
    let (whole, refused) = seat.call("describe", &json!({ "names": ["all"] }));
    assert!(!refused, "{whole}");
    // the language is the CLI's; this tool's own sections, what the
    // pricing and job tools answer, stand beside it: in the index
    // each own entry at the search crate's one line, under `all` whole
    for (answer, asked, cut) in [
        (&index, vec!["search", "--describe"], true),
        (&whole, vec!["search", "--describe", "all"], false),
    ] {
        let mut language = answer.clone();
        let fields = language.as_object_mut().unwrap();
        let mut long = 0;
        for own in ["pricing", "daemon", "store"] {
            let entries = fields
                .shift_remove(own)
                .unwrap_or_else(|| panic!("{own}: {answer}"));
            let entries = entries.as_array().unwrap();
            assert!(!entries.is_empty(), "{own}");
            long += entries
                .iter()
                .filter(|e| e["what"].as_str().unwrap().contains(": "))
                .count();
        }
        assert_eq!(
            long == 0,
            cut,
            "{asked:?}: {long} own entries past one line"
        );
        assert_spoken_as(&language, &cli(&seat.base, &asked).0, &asked.join(" "));
    }
    let (some, _) = seat.call("describe", &json!({ "names": ["league", "total_res"] }));
    assert_spoken_as(
        &some,
        &cli(&seat.base, &["search", "--describe", "league,total_res"]).0,
        "describe league, total_res",
    );
    assert_ne!(some, whole);
    let (e, is_error) = seat.call("describe", &json!({ "names": ["leauge"] }));
    assert!(is_error, "{e}");
    assert_eq!(e["kind"], "unknown_name");
    // the CLI's refusal, every name this tool knows after its own
    let printed = cli(&seat.base, &["search", "--describe", "leauge"]).0;
    // the names, then this server's spelling of the flags among them
    let said = e["error"].as_str().unwrap();
    let said = said.split(" — here, ").next().unwrap();
    let own = format!(
        "{}, pricing, daemon, store, ",
        printed["error"].as_str().unwrap()
    );
    assert!(said.starts_with(&own), "{said}");
    assert!(
        said.ends_with(
            ", wedged, store counts, tab counts, character counts, refresh request, event counts, leagues held, league list, ages"
        ),
        "{said}"
    );
    assert_eq!(e["readings"], printed["readings"]);
}

/// A pattern is the CLI's slice, the documents one — no own
/// section stands in a pattern's answer — whole at ten or fewer and at
/// one line past them; the pattern is echoed as sent, never spelled;
/// nothing matched is refused with one offer, `describe` with `{}`,
/// which sent back is the index.
#[test]
fn describe_slices_by_pattern_as_the_cli_does() {
    let mut seat = Seat::over(scratch("mcp-search"));
    for pattern in ["~resist", "~a", "~^.{1,20}$"] {
        let (slice, refused) = seat.call("describe", &json!({ "names": [pattern] }));
        assert!(!refused, "{pattern}: {slice}");
        for own in ["pricing", "daemon", "store"] {
            assert!(slice.get(own).is_none(), "{pattern}: {own}");
        }
        assert_spoken_as(
            &slice,
            &cli(&seat.base, &["search", "--describe", pattern]).0,
            pattern,
        );
    }
    // an entry the CLI spells as a flag is named by the request's word,
    // and a pattern finds it by that word
    let (flagged, _) = seat.call("describe", &json!({ "names": ["~^count$"] }));
    assert_eq!(flagged["patterns"][0]["pattern"], "~^count$", "{flagged}");
    assert_eq!(flagged["counts"][0]["name"], "count", "{flagged}");

    let (e, refused) = seat.call("describe", &json!({ "names": ["~qqqqq"] }));
    assert!(refused, "{e}");
    assert_eq!(e["kind"], "unknown_name", "{e}");
    assert!(e.get("readings").is_none(), "{e}");
    assert!(
        e["error"]
            .as_str()
            .unwrap()
            .contains("pricing, daemon and store are read by name alone"),
        "{e}"
    );
    let offers = e["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 1, "{e}");
    assert_eq!(offers[0]["request"], json!({}), "{e}");
    let (index, refused) = seat.call("describe", &offers[0]["request"]);
    assert!(!refused, "{index}");
    let (bare, _) = seat.call("describe", &json!({}));
    assert_eq!(index, bare);
    assert!(index["next"].is_string(), "{index}");
}

/// What the pricing tools and the job tools answer is read once, by
/// name, through the one door for reading on demand: `describe` with
/// names [`pricing`] or [`daemon`] answers that section alone, beside a
/// language section when one is named too, and an unknown name's refusal
/// lists both.
#[test]
fn describe_answers_the_pricing_model_and_the_daemon_by_name() {
    let mut seat = Seat::over(scratch("mcp-search"));
    for (section, entry) in [("pricing", "revision"), ("daemon", "no daemon")] {
        let (one, refused) = seat.call("describe", &json!({ "names": [section] }));
        assert!(!refused, "{one}");
        let keys: Vec<&String> = one.as_object().unwrap().keys().collect();
        assert_eq!(keys, [section], "{one}");
        assert!(
            one[section]
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["name"] == entry && e["what"].as_str().is_some_and(|w| w.len() > 40)),
            "{one}"
        );
    }
    let (both, _) = seat.call("describe", &json!({ "names": ["answer", "PRICING"] }));
    assert!(
        both["answer"].as_array().is_some_and(|a| !a.is_empty()),
        "{both}"
    );
    assert!(
        both["pricing"].is_array() && both.get("daemon").is_none(),
        "{both}"
    );
    let (e, refused) = seat.call("describe", &json!({ "names": ["pricng"] }));
    assert!(refused, "{e}");
    let said = e["error"].as_str().unwrap();
    assert!(
        said.contains("answer")
            && said.contains(", pricing, daemon, store, ")
            && said.contains("revision"),
        "{said}"
    );
}

/// Where no account is listed the refusal names the directory it looked
/// in, on `search` and on `show`.
#[test]
fn a_missing_store_names_the_directory_it_looked_in() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let looked = stores(&seat.base);
    for (tool, args) in [("search", json!({})), ("show", json!({ "id": "r1" }))] {
        let (e, is_error) = seat.call(tool, &args);
        assert!(is_error, "{tool}: {e}");
        assert_eq!(e["kind"], "not_logged_in", "{tool}: {e}");
        assert_eq!(e["accounts"], json!([]), "{tool}: {e}");
        assert!(
            e["error"]
                .as_str()
                .unwrap()
                .contains(looked.to_str().unwrap()),
            "{tool}: {e}"
        );
        // and names no login for an agent to run: that is a human's
        assert!(!e["error"].as_str().unwrap().contains("acq auth"), "{e}");
    }
    // the older store tools say the same of it: the refusal document,
    // decoded before the path is looked for in it — serialised, a
    // Windows path's backslashes are doubled, and a search of the text
    // misses the directory it names
    let message = seat.mcp.expect_err("store_status", json!({}));
    let e: Value = serde_json::from_str(&message).unwrap_or_else(|_| panic!("{message}"));
    assert_eq!(e["kind"], "not_logged_in", "{e}");
    let error = e["error"].as_str().unwrap();
    assert!(error.contains(looked.to_str().unwrap()), "{e}");
    assert!(!error.contains("acq auth"), "{e}");
}

/// The account selector's mapping. `scope.account` selects the store
/// a search reads, a continuation carries it, and `show`'s `account`
/// selects by name or uuid. What an account that cannot be picked is
/// refused as is the verbs crate's (C121; `tool_refusals.rs` for this
/// surface's).
#[test]
fn the_requests_account_selects_the_store() {
    let scratch = scratch("mcp-search");
    let base = scratch.0.clone();
    written(&base);
    add_bob(&base);
    let mut seat = Seat::over(scratch);
    let (bob, refused) = seat.call("search", &json!({ "scope": { "account": "bob" } }));
    assert!(!refused, "{bob}");
    assert_eq!(ids(&bob), ["bob1", "bob2", "bob3"]);
    let (alice, _) = seat.call(
        "search",
        &json!({ "scope": { "account": USER }, "view": { "rows": { "limit": 2 } } }),
    );
    assert_eq!(ids(&alice), ["i-worn", "i-noted"]);
    // every request an answer holds names the account it was answered for
    let (second, refused) = seat.call("search", &alice["view"]["rows"]["next"]);
    assert!(!refused, "{second}");
    assert_eq!(ids(&second), ["i-plain", "i-map"]);
    let (shown, refused) = seat.call("show", &json!({ "id": "bob1", "account": "u-bob" }));
    assert!(!refused, "{shown}");
    assert_eq!(shown["item"]["facts"]["id"], "bob1");
    // a name no login made is its own kind (C121), on the
    // search's scope and on `show` alike
    let (typo, refused) = seat.call("search", &json!({ "scope": { "account": "carol" } }));
    assert!(refused, "{typo}");
    assert_eq!(typo["kind"], "unknown_account", "{typo}");
    let (typo, refused) = seat.call("show", &json!({ "id": "bob1", "account": "carol" }));
    assert!(refused, "{typo}");
    assert_eq!(typo["kind"], "unknown_account", "{typo}");
}

/// C98 through one server: the corpus is held across calls and
/// checked before every answer, so a tab recorded while the server runs
/// is in the next answer, at a higher snapshot, and a price written
/// through the server moves the next answer's intent revision. The
/// server opens the store per call and holds no handle between, so the
/// test writes the facts through the store crate beside it.
#[test]
fn a_held_corpus_is_loaded_again_when_a_tab_or_a_price_is_written() {
    let mut seat = Seat::new();
    let first = seat.answer(&json!({}));
    assert_eq!(
        first["total"]["matched"],
        json!(ALICE_PC_STANDARD_ITEMS),
        "{first}"
    );

    let mut store = FactsWriter::open(&account_path(&stores(&seat.base), USER)).unwrap();
    record(
        &mut store,
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        "pc",
        json!({ "stashes": [
            { "id": "t1", "name": "Rings", "type": "PremiumStash" },
            { "id": "t2", "name": "Dump", "type": "PremiumStash" },
            { "id": "t3", "name": "Late", "type": "PremiumStash" } ] }),
        40,
    );
    record(
        &mut store,
        stash("pc", "t3"),
        "pc",
        json!({ "stash": { "id": "t3", "name": "Late", "type": "PremiumStash", "items": [
            item("late", "Late Loop", "Iron Ring", "Rare", json!({})),
        ] } }),
        50,
    );
    drop(store);
    // the listing keeps Rings and Dump (six items) and adds the late ring;
    // the character's item stays
    let fetched = seat.answer(&json!({}));
    assert_eq!(fetched["total"]["matched"], json!(8), "{fetched}");
    let response = |a: &Value| a["basis"]["snapshot"]["response"].as_i64().unwrap();
    assert!(response(&fetched) > response(&first), "{fetched}");

    let (set, refused) = seat.call(
        "price_set",
        &json!({ "target": "item/r1", "type": "exact", "amount": "5", "currency": "chaos" }),
    );
    assert!(!refused, "{set}");
    let priced = seat.answer(&json!({}));
    let intent = |a: &Value| a["basis"]["intent"].as_i64().unwrap();
    assert!(intent(&priced) > intent(&fetched), "{priced}");
    assert_eq!(response(&priced), response(&fetched), "{priced}");
}

/// No daemon is started by any of the three: none bound a socket in the
/// scratch world. (That none was reached for is the crate's edges: the
/// search links no client, `tools/arch-check.sh`.)
#[test]
fn no_tool_of_the_search_starts_a_daemon() {
    let mut seat = Seat::new();
    seat.answer(&json!({ "query": { "text": "rarity=rare" } }));
    seat.call("describe", &json!({}));
    seat.call("show", &json!({ "id": "r1" }));
    assert!(no_daemon_appeared(&seat.base));
}

/// Arguments a tool does not take are refused in the same document as
/// any refusal — `error` and `kind` in a result marked an error — and
/// a key it does not know is never read past.
#[test]
fn arguments_a_tool_does_not_take_are_refused_as_a_document() {
    let mut seat = Seat::new();
    for (tool, args) in [
        ("show", json!({})),
        ("show", json!({ "id": 5 })),
        ("show", json!({ "id": "r1", "body": "yes" })),
        (
            "show",
            json!({ "id": "r1", "query": { "text": "rarity=rare" } }),
        ),
        ("describe", json!({ "names": "league" })),
        ("describe", json!({ "name": ["league"] })),
    ] {
        let (e, is_error) = seat.call(tool, &args);
        assert!(is_error, "{tool} {args}: {e}");
        assert_eq!(e["kind"], "arguments", "{tool} {args}: {e}");
        assert!(e["error"].is_string(), "{tool} {args}: {e}");
    }
    // no arguments at all is every tool's empty object
    let (reply, _) = seat
        .mcp
        .exchange("tools/call", json!({ "name": "describe" }));
    let result = &reply["result"];
    assert!(result["isError"] != json!(true), "{reply}");
    assert!(harness::document(result)["fields"].is_array(), "{reply}");
}

/// `describe`'s text says how large the whole language is and which
/// sections are small: each size it states is measured here, from one
/// table of the phrases it states them in, so that the text is changed
/// when a section outgrows its number (#367). The sections are `names`'
/// own list, the answer's keys (`describe::SECTIONS`, pinned against the
/// answer in the search crate), so every section is measured here.
#[test]
fn describe_is_as_large_as_its_text_says() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let tools = seat.mcp.list_tools();
    let text = tools
        .iter()
        .find(|t| t["name"] == "describe")
        .and_then(|t| t["description"].as_str())
        .unwrap();
    // the sizes are of the compact JSON the tool returns, which `acq
    // search --describe all --json` prints larger, pretty (C53)
    let mut size = |args: Value| {
        let (doc, refused) = seat.call("describe", &args);
        assert!(!refused, "{args}: {doc}");
        doc.to_string().len()
    };
    // each phrase the text states a size in, and what it is the size of:
    // the index (no names), or a section; the stated `N KB` is the
    // measure to the nearest KB
    let stated = [
        (
            None,
            "the index, each entry's name and one line, some 41 KB",
        ),
        (Some("computed"), "computed some 84 KB"),
        (Some("trade"), "trade 27 KB"),
        (Some("fields"), "fields 26 KB"),
        (Some("categories"), "categories 12 KB"),
        (Some("pricing"), "pricing 9 KB"),
        (Some("answer"), "answer 11 KB"),
        (Some("store"), "store 8 KB"),
        (Some("daemon"), "daemon 7 KB"),
    ];
    let mut off = Vec::new();
    for (section, phrase) in stated {
        assert!(text.contains(phrase), "{phrase}: {text}");
        let kb: usize = phrase
            .trim_end_matches(" KB")
            .rsplit(' ')
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("no size in {phrase}"));
        let args = section.map_or(json!({}), |s| json!({ "names": [s] }));
        let bytes = size(args);
        if (bytes + 500) / 1_000 != kb {
            off.push(format!("{phrase}: {bytes} bytes"));
        }
    }
    assert!(off.is_empty(), "the text states: {off:#?}");
    assert!(text.contains("or all: over 150 KB"), "{text}");
    assert!(size(json!({ "names": ["all"] })) > 150_000);
    assert!(text.contains("the rest under 4 KB"), "{text}");
    // the pricing model and the daemon's entries are this tool's own
    // sections beside the language's
    for section in acquisition_search::describe::SECTIONS
        .into_iter()
        .chain(["pricing", "daemon", "store"])
    {
        if !stated.iter().any(|(s, _)| *s == Some(section)) {
            assert!(size(json!({ "names": [section] })) < 4_000, "{section}");
        }
    }
}

/// TRADE_ID of the CLI's `tests/search_json.rs`, the same search: the
/// status listing-only, the explicit life lines' sum at 70 or more, and a
/// crucible tree path in the remainder (a `count` with no bound, the
/// site's no-op).
pub(crate) const TRADE_ID: &str = "H4sIAAAAAAAA_5XM0QrCMAyF4XfJdZFhB2N7FRlSuwiB2JYtFUfJu5speO9t_pyvwSZB6gZTg1yEcoIJcmJKCOo-0dqlgewFLYW0gIM7seD6DbTYGV-FKZKcjsHVn8fR90PXe_t9Bq548A8ye-hUZ3U_L6410o3xL9SEWd8TZHM0ugAAAA";

/// C113: `show`'s `against` takes a site search as a query, its report
/// beside the text, its link in the report (C195), and only in the item's realm (C113: else an xbox URL
/// would show a pc item a match). The request-level rules (a continuation keeps
/// the site search, an edited text, a realm beside a URL, a trade that is none)
/// are the search crate's (`next.rs`).
#[test]
fn a_site_search_is_a_query_and_its_report_stands_in_the_answer() {
    let mut seat = Seat::new();
    let url = format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}");
    let (first, refused) = seat.search(&json!({ "query": { "trade": url } }));
    assert!(!refused, "{first}");
    assert_eq!(first["total"]["matched"], EXPLICIT_LIFE_70);
    // the link back to the site is the report's, handed on whole (C195)
    let link = &first["query"]["trade"]["link"];
    assert!(
        link["url"]
            .as_str()
            .is_some_and(|u| u.starts_with("https://www.pathofexile.com/trade/search/Standard/")),
        "{link}"
    );
    let (shown, refused) = seat.call(
        "show",
        &json!({ "id": "plain", "against": { "trade": url } }),
    );
    assert!(!refused, "{shown}");
    assert_eq!(shown["against"]["query"]["text"], first["query"]["text"]);
    assert_eq!(shown["against"]["query"]["trade"], first["query"]["trade"]);
    assert_eq!(shown["against"]["outcome"], "no_match");
    let xbox = url.replace("/search/", "/search/xbox/");
    let (e, refused) = seat.call("show", &json!({ "id": "r1", "against": { "trade": xbox } }));
    assert!(refused, "{e}");
    assert_eq!(e["kind"], "trade", "{e}");
}

/// A reader can take a trade answer's `fidelity: exact` for "the site
/// would show me the same", reading "partial … the answer then not the
/// site's" as its converse. The trade section's report, read by name,
/// says what fidelity measures and that the items are the store's, never
/// the site's listings.
#[test]
fn a_trade_fidelity_is_never_said_to_be_the_sites_items() {
    let mut seat = Seat::new();
    let query = described(&mut seat, "trade");
    // the fact words; the entry whole is `describe`'s
    for said in [
        "how far the text is the site's search",
        "Never how far the items are the site's",
    ] {
        assert!(query.contains(said), "{said}: {query}");
    }
}

/// `scope.never_fetched` is printed beside every answer, and a reader
/// must be able to say what it counts and that an answer is blind to it:
/// the answer section says it, read by name.
#[test]
fn the_never_fetched_count_says_what_it_counts_and_what_no_answer_sees() {
    let mut seat = Seat::new();
    let text = described(&mut seat, "answer");
    for said in [
        "`never_fetched` counts the tabs, their pages and the characters",
        "no answer says what they hold",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

/// A pattern term's `resolved` values can be read as the answer's tier
/// breakdown, tier 13 and other leagues among them, and `scope.items` as
/// the matches' base. The answer section says each term is alone over the
/// scope, never over the matches, what `resolved` is, and what `items`
/// counts.
#[test]
fn a_terms_counts_and_resolved_values_are_said_to_be_over_the_scope() {
    let mut seat = Seat::new();
    let text = described(&mut seat, "answer");
    for said in [
        "never over the matches, which are `total`",
        "`resolved` is what it matched there",
        "`items` every live item in scope before any term",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

/// `against` gives `match` for a group and `matched` for each term, two
/// words a reader can take for one outcome. By design a term counts and a group
/// is true or false; `against`'s entry in the language, read by name, names
/// both vocabularies.
#[test]
fn show_names_a_terms_outcomes_and_a_groups() {
    let mut seat = Seat::new();
    let text = described(&mut seat, "against");
    for said in [
        "a term's `matched`, `failed`, `lacked` or `undecided`",
        "a group's `match`, `no_match` or `undecided`",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

/// The keys of the JSON object a text opens with, in the order the text
/// writes them: what an agent reading the result as text meets first.
fn keys_in_order(text: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let (mut depth, mut in_string, mut escaped) = (0usize, false, false);
    let mut word = String::new();
    let mut after_word = false;
    for c in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
                after_word = depth == 1;
                continue;
            }
            if depth == 1 {
                word.push(c);
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                word.clear();
            }
            ':' if depth == 1 && after_word => keys.push(word.clone()),
            '{' | '[' => depth += 1,
            '}' | ']' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ => {}
        }
        if c != '"' && !c.is_whitespace() {
            after_word = false;
        }
    }
    keys
}

/// C115: in alphabetical order — basis, query, rows, scope, terms, total,
/// view — the answer's keys put the terms block and the basis before the
/// total, and a reader scrolled for `total`. The text holds them in the
/// order a reader needs: the query, the scope, the total, the rows and
/// the view with its way on, then the terms and the basis, the basis's
/// time in words after it (C163); a site search's report opens the query,
/// as it opens the terminal's answer.
#[test]
fn the_answers_text_leads_with_its_total_never_with_its_terms() {
    let mut seat = Seat::new();
    let text_of = |seat: &mut Seat, args: Value| -> String {
        let result = seat.mcp.result("search", args);
        result["content"][0]["text"].as_str().unwrap().to_string()
    };
    let text = text_of(&mut seat, json!({ "query": { "text": "class:ring" } }));
    assert_eq!(
        keys_in_order(&text),
        [
            "query",
            "scope",
            "total",
            "rows",
            "view",
            "terms",
            "basis",
            "snapshot_at_age"
        ],
        "{text}"
    );
    let url = format!("https://www.pathofexile.com/trade/search/Standard/{TRADE_ID}");
    let text = text_of(&mut seat, json!({ "query": { "trade": url } }));
    let query = text
        .strip_prefix("{\"query\":")
        .unwrap_or_else(|| panic!("{text}"));
    assert_eq!(keys_in_order(query), ["trade", "text", "tree"], "{text}");
    let counted = text_of(
        &mut seat,
        json!({ "view": { "counts": { "keys": ["tab"] } } }),
    );
    assert_eq!(
        keys_in_order(&counted),
        [
            "query",
            "scope",
            "total",
            "rows",
            "view",
            "terms",
            "basis",
            "snapshot_at_age"
        ],
        "{counted}"
    );
}

/// C115: with no limit, `tabs` answered one Standard league in 745,672
/// bytes, which the door cut to its head. The listing rule is the search
/// crate's (`tabs.rs`); here, the adapter's part over 41 tabs: the answer's
/// size, the counts first in its text, `limit` and `expand` mapped, and the
/// document `acq tabs --json` prints; and over a league of thirty or fewer,
/// the same ten (C53, the one rule).
#[test]
fn tabs_counts_first_and_lists_the_ten_with_the_most_items() {
    let mut seat = Seat::new();
    forty_one_tabs(&seat.base, "QuadStash");
    let result = seat.mcp.result("tabs", json!({ "league": "Standard" }));
    let text = result["content"][0]["text"].as_str().unwrap().to_string();
    assert!(text.len() < 10_000, "{} bytes", text.len());
    assert!(
        text.starts_with(
            r#"{"realm":"pc","league":"Standard","tabs":41,"fetched":2,"never_fetched":39,"#
        ),
        "{text}"
    );
    let (tabs, refused) = seat.call("tabs", &json!({ "league": "Standard" }));
    assert!(!refused, "{tabs}");
    assert_eq!(tabs["rows"].as_array().unwrap().len(), 10);
    let (printed, ok) = cli(&seat.base, &["tabs", "--league", "Standard"]);
    assert!(ok);
    assert_spoken_as(&tabs, &printed, "tabs");
    // the league's facts block over its tabs, and the store's over
    // every realm and league, alike on both surfaces
    for key in ["oldest_fetch", "newest_fetch_location", "list_seen"] {
        assert!(!tabs[key].is_null(), "{key}: {tabs}");
    }
    let (status, refused) = seat.call("store_status", &json!({}));
    assert!(!refused, "{status}");
    // the two tabs the listing keeps, and the character
    assert_eq!(status["facts"]["fetched"], json!(3), "{status}");
    assert!(
        status["facts"]["oldest_fetch_location"].is_object(),
        "{status}"
    );
    let (printed, _) = cli(&seat.base, &["store", "status"]);
    assert_eq!(printed, status);

    let (all, _) = seat.call("tabs", &json!({ "league": "Standard", "expand": true }));
    assert_eq!(all["rows"].as_array().unwrap().len(), 41);
    let (printed, _) = cli(&seat.base, &["tabs", "--league", "Standard", "--expand"]);
    assert_spoken_as(&all, &printed, "tabs expanded");

    let (more, _) = seat.call("tabs", &json!({ "league": "Standard", "limit": 25 }));
    assert_eq!(more["rows"].as_array().unwrap().len(), 25, "{more}");
    assert_eq!(more["left_out"], 16);
    let (printed, _) = cli(
        &seat.base,
        &["tabs", "--league", "Standard", "--limit", "25"],
    );
    assert_spoken_as(&more, &printed, "tabs cut");

    // twenty tabs of another league: ten listed, ten counted
    let mut store = FactsWriter::open(&account_path(&stores(&seat.base), USER)).unwrap();
    let stashes: Vec<Value> = (0..20)
        .map(|i| json!({ "id": format!("s{i}"), "name": format!("S {i}"), "type": "QuadStash" }))
        .collect();
    record(
        &mut store,
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Small".into(),
        },
        "pc",
        json!({ "stashes": stashes }),
        40,
    );
    drop(store);
    let (small, _) = seat.call("tabs", &json!({ "league": "Small" }));
    assert_eq!(
        (
            &small["tabs"],
            small["rows"].as_array().unwrap().len(),
            &small["left_out"]
        ),
        (&json!(20), 10, &json!(10)),
        "{small}"
    );
    let (printed, _) = cli(&seat.base, &["tabs", "--league", "Small"]);
    assert_spoken_as(&small, &printed, "tabs");

    // a map tab the listing retired leaves its substash's row (C54), and
    // the leagues held beside the rows count it out as the rows do
    let mut store = FactsWriter::open(&account_path(&stores(&seat.base), USER)).unwrap();
    let maps = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Maps".into(),
    };
    record(
        &mut store,
        maps.clone(),
        "pc",
        json!({ "stashes": [ { "id": "m1", "name": "Atlas", "type": "MapStash", "index": 0 },
                             { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 1 } ] }),
        50,
    );
    record(
        &mut store,
        Endpoint::Stash {
            realm: "pc".into(),
            league: "Maps".into(),
            id: "m1".into(),
            sub: None,
        },
        "pc",
        json!({ "stash": { "id": "m1", "name": "Atlas", "type": "MapStash", "items": [],
                 "children": [ { "id": "s1", "name": "", "type": "MapStash", "parent": "m1",
                                 "metadata": { "items": 1 } } ] } }),
        51,
    );
    record(
        &mut store,
        maps,
        "pc",
        json!({ "stashes": [ { "id": "k1", "name": "Keep", "type": "PremiumStash", "index": 0 } ] }),
        52,
    );
    drop(store);
    let (held, _) = seat.call("tabs", &json!({ "league": "Maps" }));
    assert_eq!(
        (&held["tabs"], &held["leagues_held"]["leagues"][0]),
        (
            &json!(1),
            &json!({ "league": "Maps", "tabs": 1, "characters": 0 })
        ),
        "{held}"
    );
    let (printed, _) = cli(&seat.base, &["tabs", "--league", "Maps"]);
    assert_spoken_as(&held, &printed, "tabs");
}

/// Pc Standard listed again as 41 tabs: Rings and Dump, and 39 of `kind`
/// never fetched.
fn forty_one_tabs(base: &Path, kind: &str) {
    let mut store = FactsWriter::open(&account_path(&stores(base), USER)).unwrap();
    let mut stashes = vec![
        json!({ "id": "t1", "name": "Rings", "type": "PremiumStash" }),
        json!({ "id": "t2", "name": "Dump", "type": "PremiumStash" }),
    ];
    stashes.extend(
        (0..39).map(|i| json!({ "id": format!("q{i}"), "name": format!("Q {i}"), "type": kind })),
    );
    record(
        &mut store,
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Standard".into(),
        },
        "pc",
        json!({ "stashes": stashes }),
        40,
    );
}

/// The search tool's words on a site search name the field that says
/// what the site's item search shows of an item (`site`), the three
/// values `fidelity` takes, and a sum as a sort value spanning every
/// source.
#[test]
fn the_search_tools_words_name_site_every_fidelity_and_a_sums_sources() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let query = described(&mut seat, "trade");
    for said in [
        "what the site's item search shows of each item is its `site`",
        "exact, ambiguous where a clause ran as the site may not read it",
        "partial where the remainder is not empty",
    ] {
        assert!(query.contains(said), "{said}: {query}");
    }
    let view = described(&mut seat, "answer");
    assert!(
        view.contains("spanning every source unless `source=` names one"),
        "{view}"
    );
}

/// The never fetched by name (an agent's first or second ask): `type` and
/// `never_fetched` map to the selection, held equal to `acq tabs --type …
/// --never-fetched --json`, and `expand` lists the selection whole; what
/// the selection holds is the search crate's (`tabs.rs`).
#[test]
fn tabs_lists_the_never_fetched_of_one_type() {
    let mut seat = Seat::new();
    forty_one_tabs(&seat.base, "UniqueStash");
    let (tabs, refused) = seat.call(
        "tabs",
        &json!({ "league": "Standard", "type": "UniqueStash", "never_fetched": true }),
    );
    assert!(!refused, "{tabs}");
    assert_eq!(
        tabs["selection"],
        json!({ "type": "UniqueStash", "never_fetched": true })
    );
    let (printed, ok) = cli(
        &seat.base,
        &[
            "tabs",
            "--league",
            "Standard",
            "--type",
            "UniqueStash",
            "--never-fetched",
        ],
    );
    assert!(ok);
    assert_spoken_as(&tabs, &printed, "tabs");
    let (all, _) = seat.call(
        "tabs",
        &json!({ "league": "Standard", "type": "UniqueStash", "never_fetched": true, "expand": true }),
    );
    assert_eq!(all["rows"].as_array().unwrap().len(), 39, "{all}");
    // `limit` cuts the selection as it cuts the league
    let (more, _) = seat.call(
        "tabs",
        &json!({ "league": "Standard", "type": "UniqueStash", "never_fetched": true, "limit": 20 }),
    );
    assert_eq!(
        (more["rows"].as_array().unwrap().len(), &more["left_out"]),
        (20, &json!(19)),
        "{more}"
    );
    let (printed, _) = cli(
        &seat.base,
        &[
            "tabs",
            "--league",
            "Standard",
            "--type",
            "UniqueStash",
            "--never-fetched",
            "--limit",
            "20",
        ],
    );
    assert_spoken_as(&more, &printed, "tabs cut");
}

/// C241 (a list under a filter is its refresh): every filter word and
/// each age of the two list tools is the CLI's flag of its name, an age
/// in seconds, a word one value or a list: one document on both, which
/// says the words back. What they choose is the store's and the verbs
/// crate's to hold; the counts here say that a row chose something.
#[test]
fn c241_the_list_tools_take_the_filter_and_the_ages_the_cli_takes() {
    let mut seat = Seat::new();
    for (tool, args, flags, chosen) in [
        (
            "tabs",
            json!({ "type": "mapstash" }),
            &["--type", "mapstash"][..],
            json!({ "selected": 1, "selected_pages": 1 }),
        ),
        (
            "tabs",
            json!({ "type": ["PremiumStash", "QuadStash"], "name": "price", "folder": "sale",
                    "not_type": "MapStash", "not_name": ["rings", "dump"], "not_folder": "old",
                    "older_than": 3600 }),
            &[
                "--type",
                "PremiumStash",
                "--type",
                "QuadStash",
                "--name",
                "price",
                "--folder",
                "sale",
                "--not-type",
                "MapStash",
                "--not-name",
                "rings",
                "--not-name",
                "dump",
                "--not-folder",
                "old",
                "--older-than",
                "1h",
            ],
            json!({ "selected": 1, "selected_pages": 0 }),
        ),
        (
            "characters",
            json!({ "name": "exi", "not_class": ["Nobody", "None"], "not_name": "mule",
                    "older_than": 3600 }),
            &[
                "--name",
                "exi",
                "--not-class",
                "Nobody",
                "--not-class",
                "None",
                "--not-name",
                "mule",
                "--older-than",
                "1h",
            ],
            json!({ "characters": 1 }),
        ),
        (
            "characters",
            json!({ "class": "Nobody", "never_fetched": true }),
            &["--class", "Nobody", "--never-fetched"],
            json!({ "characters": 0 }),
        ),
    ] {
        let mut asked = args.clone();
        asked["league"] = json!("Standard");
        let (listed, refused) = seat.call(tool, &asked);
        assert!(!refused, "{tool} {args}: {listed}");
        assert_eq!(listed["selection"], args, "{tool}: {listed}");
        for (count, wanted) in chosen.as_object().unwrap() {
            assert_eq!(&listed[count], wanted, "{tool} {args}: {listed}");
        }
        let verb: &[&str] = match tool {
            "tabs" => &["tabs"],
            _ => &["store", "characters"],
        };
        let place = ["--league", "Standard"];
        let (printed, ok) = cli(&seat.base, &[verb, &place, flags].concat());
        assert!(ok, "{flags:?}: {printed}");
        assert_spoken_as(&listed, &printed, &format!("{tool} {args}"));
    }
}

/// C118: a row's place carries its location's `fetched_at`, and the
/// answer section names it; C53: beside it the age in words, as the CLI's row
/// prints it, so no agent subtracts an epoch from a clock it has to ask for.
#[test]
fn a_rows_place_carries_when_its_location_was_fetched() {
    let mut seat = Seat::new();
    let text = described(&mut seat, "answer");
    assert!(
        text.contains("(`place.fetched_at`, in words `place.fetched_at_age`)"),
        "{text}"
    );
    // C53: the words stand beside the epoch, in the store's vocabulary
    // (pinned at the store; here the shape an agent reads)
    let answer = seat.answer(&json!({ "query": { "text": "rarity=rare" } }));
    let place = &answer["rows"][0]["place"];
    assert!(place["fetched_at"].is_i64(), "{place}");
    let words = place["fetched_at_age"].as_str().unwrap_or_default();
    let span = words.strip_suffix(" ago").unwrap_or_default();
    assert!(
        span.len() > 1
            && span[..span.len() - 1].bytes().all(|b| b.is_ascii_digit())
            && span.ends_with(['s', 'm', 'h', 'd']),
        "{place}"
    );
}

/// C118: which tabs `scope.never_fetched` counts can be learned, so a
/// count of tabs is never read as one of items: the answer section says
/// the scope counts the never fetched by tab type as `tabs` counts a type,
/// and names `tabs` as the list.
#[test]
fn the_scope_counts_the_never_fetched_by_tab_type_and_names_the_list() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let text = described(&mut seat, "answer");
    for said in [
        "`never_fetched_by_type` is the same by tab type",
        // what each type row counts, `never` among them
        "`fetched` how many of them were and `never` how many were not",
        "`items` the live items at every location of the type, fetched or not",
        "`tabs` lists a league's tabs",
        "`never_fetched_leagues`",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

/// The equality the frontends rest on, once (C46): a request through the
/// `search` tool is the document `acq search --request` prints, a refusal
/// on both or on neither, over the four kinds of request an agent sends:
/// one it wrote, one refused, a continuation and an offer, each sent back
/// as printed; and a sum of several values, compared and sorted.
#[test]
fn the_search_tool_is_acq_search_request() {
    let mut seat = Seat::new();
    let (answer, refused) = seat.search_beside_the_cli(
        &json!({ "query": { "text": "rarity=rare" }, "view": { "rows": { "limit": 2 } } }),
    );
    assert!(!refused, "{answer}");
    assert_eq!(ids(&answer), ["r1", "r2"]);
    let (e, refused) = seat.search_beside_the_cli(&json!({ "query": { "text": "ring" } }));
    assert!(refused, "{e}");
    assert_eq!(e["kind"], "bare_word", "{e}");
    let (next, refused) = seat.search_beside_the_cli(&answer["view"]["rows"]["next"]);
    assert!(!refused, "{next}");
    assert_eq!(ids(&next), ["plain", "r3"]);
    let (zero, _) = seat.search(&json!({ "query": { "text": "rarity=rare name:kaom" } }));
    assert_eq!(zero["total"]["matched"], 0, "{zero}");
    let (offered, refused) = seat.search_beside_the_cli(&zero["zero"]["offers"]["context"]);
    assert!(!refused, "{offered}");
    assert_eq!(
        offered["total"]["matched"], ALICE_PC_STANDARD_ITEMS,
        "{offered}"
    );
    // a sum of several values passes whole, compared and sorted: an
    // item's level less itself is 0 wherever it has one
    let (several, refused) = seat.search_beside_the_cli(&json!({
        "query": { "text": "sum(ilvl, -1*ilvl)=0" },
        "view": { "rows": { "sort": "sum(ilvl, 2*ilvl)", "desc": true } },
    }));
    assert!(!refused, "{several}");
    let (levelled, _) = seat.search(&json!({ "query": { "text": "has:ilvl" } }));
    assert_eq!(several["total"]["matched"], levelled["total"]["matched"]);
    assert!(
        several["total"]["matched"].as_u64().unwrap() > 0,
        "{several}"
    );
}

/// The matches' fetch span survives the tool's serialization whole:
/// on a match every key of `total`'s span, beside the CLI's same
/// document; on none, `places` 0 and no other.
#[test]
fn the_totals_fetch_span_reaches_the_tool_whole() {
    let mut seat = Seat::new();
    let span = [
        "oldest_fetch",
        "oldest_fetch_age",
        "oldest_fetch_location",
        "newest_fetch",
        "newest_fetch_age",
        "newest_fetch_location",
        "list_seen",
        "list_seen_age",
    ];
    let (a, refused) = seat.search_beside_the_cli(&json!({ "query": { "text": "rarity=rare" } }));
    assert!(!refused, "{a}");
    let total = &a["total"];
    assert!(total["places"].as_u64().unwrap() > 0, "{total}");
    for key in span {
        assert!(!total[key].is_null(), "{key}: {total}");
    }
    for location in ["oldest_fetch_location", "newest_fetch_location"] {
        for key in ["kind", "id", "league"] {
            assert!(
                total[location][key].is_string(),
                "{location}.{key}: {total}"
            );
        }
    }
    let (zero, _) = seat.search(&json!({ "query": { "text": "rarity=rare name:kaom" } }));
    let total = &zero["total"];
    assert_eq!(total["places"], 0, "{total}");
    for key in span {
        assert!(total.get(key).is_none(), "{key}: {total}");
    }
}

/// `item_events`' window: `hours` how far back, 24 by default, and
/// `limit` how many of the newest. Beside the fixture's five events from
/// 1970, two tabs fetched 23 and 25 hours ago add an item each, so the
/// day's edge is seen from both sides: the default window holds the
/// 23-hour event alone (a 12-hour default misses it, a 48-hour one adds
/// the other), 72 hours both and none of 1970's, and a window back to
/// then all seven, newest first.
#[test]
fn item_events_reads_back_its_hours_and_defaults_to_a_day() {
    let scratch = scratch("mcp-search");
    written(&scratch.0);
    let now = harness::now();
    {
        let mut store = FactsWriter::open(&account_path(&stores(&scratch.0), USER)).unwrap();
        for (tab, id, at) in [
            ("t8", "inside", now - 23 * 3600),
            ("t9", "outside", now - 25 * 3600),
        ] {
            record(
                &mut store,
                stash("pc", tab),
                "pc",
                json!({ "stash": { "id": tab, "name": tab, "type": "PremiumStash", "items": [
                    item(id, "", "Iron Ring", "Rare", json!({})) ] } }),
                at,
            );
        }
    }
    let mut seat = Seat::over(scratch);
    // one document (C149): the events under `rows`, beside `returned`
    let at_of = |events: &Value| -> Vec<i64> {
        assert_eq!(
            events["returned"].as_u64().map(|n| n as usize),
            events["rows"].as_array().map(Vec::len),
            "{events}"
        );
        events["rows"]
            .as_array()
            .unwrap_or_else(|| panic!("{events}"))
            .iter()
            .map(|e| e["at"].as_i64().unwrap())
            .collect()
    };
    let day = seat.mcp.expect_ok("item_events", json!({}));
    assert_eq!(at_of(&day), [now - 23 * 3600], "{day}");
    let three = seat.mcp.expect_ok("item_events", json!({ "hours": 72 }));
    assert_eq!(at_of(&three), [now - 23 * 3600, now - 25 * 3600], "{three}");
    // every event: each of the world's items added once, and the two
    // above, more than the default ten
    let all = seat
        .mcp
        .expect_ok("item_events", json!({ "hours": 1.0e9, "limit": 20 }));
    let at = at_of(&all);
    assert_eq!(at.len(), ALICE_PC_STANDARD_ITEMS + 2, "{all}");
    assert!(at.windows(2).all(|w| w[0] >= w[1]), "newest first: {at:?}");
    let one = seat
        .mcp
        .expect_ok("item_events", json!({ "hours": 1.0e9, "limit": 1 }));
    assert_eq!(one["rows"].as_array().unwrap().len(), 1, "{one}");
    assert_eq!(one["rows"][0].clone(), all["rows"][0].clone());
    assert_eq!(one["limit_reached"], true, "{one}");
    assert_eq!(all["limit_reached"], false, "{all}");
    // the same events by location: counted apart from the events
    let by = seat.mcp.expect_ok(
        "item_events",
        json!({ "hours": 1.0e9, "summary": true, "expand": true, "limit": 20 }),
    );
    assert_eq!(by["events"], ALICE_PC_STANDARD_ITEMS + 2, "{by}");
    assert_eq!(
        by["locations"].as_u64().map(|n| n as usize),
        by["rows"].as_array().map(Vec::len),
        "{by}"
    );
}

/// `names` says a name within a section answers alone, so an own
/// section's entry must too, or `revision`, an entry of `pricing`, is
/// sent to the language and refused. An own entry
/// answers to its name, alone in its section, as the language's do; and
/// no own name is one the language knows, so a name has one reading.
#[test]
fn an_own_sections_entry_answers_to_its_name() {
    let mut seat = Seat::over(scratch("mcp-search"));
    for (name, section) in [
        ("revision", "pricing"),
        ("WEDGED", "daemon"),
        ("tab counts", "store"),
    ] {
        let (one, refused) = seat.call("describe", &json!({ "names": [name] }));
        assert!(!refused, "{name}: {one}");
        let keys: Vec<&String> = one.as_object().unwrap().keys().collect();
        assert_eq!(keys, [section], "{name}: {one}");
        let entries = one[section].as_array().unwrap();
        assert_eq!(entries.len(), 1, "{name}: {one}");
        assert!(
            entries[0]["name"]
                .as_str()
                .unwrap()
                .eq_ignore_ascii_case(name)
        );
    }
    let (whole, _) = seat.call("describe", &json!({}));
    for section in ["pricing", "daemon", "store"] {
        let names = std::iter::once(section).chain(
            whole[section]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["name"].as_str().unwrap()),
        );
        for name in names {
            let known = acquisition_search::describe(&[name.to_string()]);
            assert!(known.is_err(), "the language knows `{name}` too");
        }
    }
}

/// An entry that answers alone never points at a sibling by position:
/// `status counts` saying `by_effective` and `by_relation` count "by the
/// two words above" points at what an agent asking for it alone never
/// sees; read alone, it says each count's words.
#[test]
fn the_status_counts_entry_reads_alone() {
    let mut seat = Seat::over(scratch("mcp-search"));
    let text = described(&mut seat, "status counts");
    for said in [
        "`counts.by_effective` says who decides each item's price (game, manual, none, unresolved",
        "`counts.by_relation` how the two sides stand (none, manual_only, game_only, agree, conflict)",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
    assert!(!text.contains("above"), "{text}");
}

/// C149, the MCP's pin: every answer listed here is one object
/// carrying the counts its text prints — `characters`, `item_events` and
/// its summary, `accounts`, `sync_policy` with no policy, and `list_jobs`
/// with no daemon — and the server's one door for answers refuses any
/// other shape (`told_as`), so no tool answers a bare array.
#[test]
fn c149_every_answer_the_step_wrapped_is_one_object() {
    let mut seat = Seat::of(Seeded::home().without_intent());
    let mut answer = |tool: &str, args: Value| -> Value {
        let (doc, refused) = seat.call(tool, &args);
        assert!(!refused, "{tool}: {doc}");
        assert!(doc.is_object(), "{tool}: {doc}");
        doc
    };
    let characters = answer("characters", json!({}));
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
    let events = answer("item_events", json!({ "hours": 1.0e9 }));
    assert_eq!(events["limit"], 10, "{events}");
    assert!(events["returned"].is_number(), "{events}");
    let summary = answer("item_events", json!({ "hours": 1.0e9, "summary": true }));
    assert!(summary["locations"].is_number(), "{summary}");
    assert!(summary["by_kind"]["added"].is_number(), "{summary}");
    let accounts = answer("accounts", json!({}));
    assert_eq!(accounts["total"], 1, "{accounts}");
    assert_eq!(
        answer("sync_policy", json!({})),
        json!({
            "policy": null,
            "leagues_held": [{
                "realm": "pc", "leagues_total": 1, "left_out": 0,
                "leagues": [{ "league": "Standard", "tabs": 7, "characters": 1 }],
            }],
        })
    );
    let jobs = answer("list_jobs", json!({}));
    assert_eq!(jobs["running"], false, "{jobs}");
}

/// The `leagues` tool reads the
/// stored league list with no daemon, `stored: true` required, the same
/// document `acq leagues --stored --json` prints; never fetched says so;
/// a list of twelve is ten with the rest counted and `expand` all, as is
/// `leagues_held` on price_status, shop_render, tabs and sync_policy over
/// twelve leagues on disk; with a second account known, naming none is
/// the standard ambiguity refusal and naming one answers.
#[test]
fn the_leagues_tool_reads_the_stored_list_and_each_one_league_tool_says_what_else_is_held() {
    let scratch = scratch("mcp-leagues");
    let base = scratch.0.clone();
    // no list fetched yet: the answer says never, and lists what is held
    Seeded::home()
        .without_league_list()
        .without_intent()
        .write(&base.join("store"), EARLY);
    let mut seat = Seat::over(scratch);
    let (never, refused) = seat.call("leagues", &json!({ "stored": true }));
    assert!(!refused, "{never}");
    // with none fetched, the job that fetches it
    assert_eq!(
        never,
        json!({ "offers": [ { "tool": "submit_job",
                              "request": { "account": USER, "kind": "leagues", "params": {} },
                              "says": "the league list, fetched" } ],
                "fetched_at": null, "fetched_at_age": "never", "leagues_total": 1,
                "leagues": [ { "id": "Standard", "realm": "pc", "known_from": "disk",
                               "started_at": null, "started_at_age": "never",
                               "held": { "tabs": 7, "characters": 1 } } ],
                "left_out": 0 })
    );
    let (e, refused) = seat.call("leagues", &json!({ "stored": false }));
    assert!(refused, "{e}");
    assert_eq!(e["kind"], "arguments", "{e}");

    let mut store = FactsWriter::open(&account_path(&stores(&base), USER)).unwrap();
    for n in 1..=11 {
        let league = format!("L{n:02}");
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: league.clone(),
                },
                &json!({ "league": league }),
                200,
                &json!({ "stashes": [ { "id": format!("l{n}"), "name": "Gear", "type": "PremiumStash" } ] }),
                40,
            )
            .unwrap();
    }
    let ids: Vec<Value> = std::iter::once("Standard".to_string())
        .chain((1..=11).map(|n| format!("L{n:02}")))
        .map(|id| json!({ "id": id, "realm": "pc" }))
        .collect();
    store
        .record(
            &Endpoint::Leagues,
            &json!({}),
            200,
            &json!({ "leagues": ids }),
            50,
        )
        .unwrap();
    let (listed, refused) = seat.call("leagues", &json!({ "stored": true }));
    assert!(!refused, "{listed}");
    assert_eq!(
        (
            listed["leagues"].as_array().unwrap().len(),
            &listed["leagues_total"],
            &listed["left_out"],
            &listed["left_out_needs"]
        ),
        (10, &json!(12), &json!(2), &json!("expand")),
        "{listed}"
    );
    assert_eq!(
        listed["leagues"][0],
        json!({ "id": "Standard", "realm": "pc", "started_at": null, "started_at_age": "never",
                "held": { "tabs": 7, "characters": 1 } })
    );
    let (printed, ok) = cli(&base, &["leagues", "--stored"]);
    assert!(ok, "{printed}");
    assert_eq!(printed["leagues"], listed["leagues"]);
    let (all, _) = seat.call("leagues", &json!({ "stored": true, "expand": true }));
    assert_eq!(all["leagues"].as_array().unwrap().len(), 12, "{all}");

    let standard = json!({ "realm": "pc", "league": "Standard" });
    for (tool, args, at) in [
        ("price_status", &standard, "/leagues_held"),
        ("shop_render", &standard, "/leagues_held"),
        ("tabs", &standard, "/leagues_held"),
        ("sync_policy", &json!({}), "/leagues_held/0"),
    ] {
        let (doc, refused) = seat.call(tool, args);
        assert!(!refused, "{tool}: {doc}");
        let held = doc.pointer(at).unwrap();
        assert_eq!(
            (
                held["leagues"].as_array().unwrap().len(),
                &held["leagues_total"],
                &held["left_out"]
            ),
            (10, &json!(12), &json!(2)),
            "{tool}: {held}"
        );
        let mut args = args.clone();
        args["expand"] = json!(true);
        let (doc, _) = seat.call(tool, &args);
        let held = doc.pointer(at).unwrap();
        assert_eq!(held["leagues"].as_array().unwrap().len(), 12, "{tool}");
    }

    add_bob(&base);
    let (e, refused) = seat.call("leagues", &json!({ "stored": true }));
    assert!(refused, "{e}");
    assert_eq!(e["kind"], "ambiguous_account", "{e}");
    // in the tool's own terms (C143): one request per
    // account, the same call as each, sent back as printed
    let offers = e["offers"].as_array().unwrap_or_else(|| panic!("{e}"));
    assert_eq!(offers.len(), 2, "{e}");
    for offer in offers {
        assert_eq!(offer.get("tool"), None, "the same tool: {offer}");
        let (back, refused) = seat.call("leagues", &offer["request"]);
        assert!(!refused, "{offer}: {back}");
    }
    let (alice, refused) = seat.call("leagues", &json!({ "stored": true, "account": USER }));
    assert!(!refused, "{alice}");
    assert_eq!(alice["leagues_total"], 12, "{alice}");
}
