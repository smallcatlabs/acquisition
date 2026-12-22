//! Process-level pin of the `--json` stdout contract for the pricing
//! surface (C53: text is a function of JSON — the documents `acq price
//! list|show --json` print are the [`ListView`] and [`ShowView`] the
//! text renderers read, whole; `status --json` is the report without
//! its listings). Facts and intent are seeded through the store crate,
//! as `plan_json.rs` does, so no daemon runs: `ACQ_NO_SPAWN=1` makes any
//! contact an error.

use std::path::{Path, PathBuf};
use std::process::Output;

use acquisition_plan::listing::{ListView, ListingReport, ShowView};
use acquisition_plan::price::{Buyout, PriceTarget, PriceWrite};
use acquisition_store::index::account_path;
use acquisition_store::{Annotations, Endpoint, FactsWriter, Index, IntentValue, Provenance};
use serde_json::{Value, json};

use crate::harness;
use harness::seeded::{
    ALICE, ALICE_PC_STANDARD_CONTAINERS, ALICE_PC_STANDARD_ITEMS, ALICE_UUID, Seeded,
};

use harness::{Transcript, golden, offline_acq as acq, shell_words, sole_json};

const USER: &str = ALICE;
const UUID: &str = ALICE_UUID;

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The words of the offer in a refusal document whose printed line
/// begins `starts`, without its `acq` (C143: a refusal's ways on are its
/// offers, never a command in its words): what a test runs as printed.
fn offered_words(doc: &Value, starts: &str) -> (String, Vec<String>) {
    let offer = doc["offers"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|o| o["request"].as_str().is_some_and(|l| l.starts_with(starts)))
        .unwrap_or_else(|| panic!("no `{starts} …` offer in {doc}"));
    let argv = offer["argv"]
        .as_array()
        .unwrap_or_else(|| panic!("no argv: {offer}"))
        .iter()
        .skip(1)
        .map(|w| w.as_str().unwrap().to_string())
        .collect();
    (offer["request"].as_str().unwrap().to_string(), argv)
}

/// The world these tests read: the seeded world's owner alone, her pc
/// Standard — a folder holding a public priced tab with two items (one
/// noted, one with a row), a map tab with a substash holding one item, a
/// character wearing one, the search's rings and a tab never fetched; a
/// row on the folder and one naming nothing here, and a sync policy.
pub(crate) fn world() -> Seeded {
    Seeded::home()
}

/// [`world`] written under `base` at the harness's instant.
pub(crate) fn written(base: &Path) -> PathBuf {
    world().write(base, harness::now())
}

#[test]
fn price_json_documents_are_the_views_the_text_reads() {
    let scratch = harness::scratch("price-json");
    let base = scratch.0.clone();
    written(&base);

    // status: the report without listings, re-read exactly.
    let out = acq(&base, &["price", "status", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let report: ListingReport = serde_json::from_value(sole_json(&out)).unwrap();
    assert!(report.listings.is_empty());
    assert_eq!(report.counts.items, ALICE_PC_STANDARD_ITEMS);
    assert_eq!(report.counts.containers, ALICE_PC_STANDARD_CONTAINERS);
    assert_eq!(report.rows.total, 3);
    assert_eq!(report.rows.applied, 2);
    assert_eq!(report.rows.unmatched.len(), 1);

    // list: the view carries the containers its text names.
    let out = acq(&base, &["price", "list", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let view: ListView = serde_json::from_value(sole_json(&out)).unwrap();
    // The unpriced map item and the character's noted item are relation
    // `none` (a character's items are not indexed, C81): left out by default.
    assert_eq!(view.items.len(), 2);
    // The containers on the selected items' chains, in the report's
    // order: the folder (on the chain), the tab, the character.
    let containers: Vec<&str> = view
        .containers
        .iter()
        .map(|c| c.subject.name.as_str())
        .collect();
    assert_eq!(containers, ["Sale", "~price 3 chaos"]);
    assert_eq!(view.items_on_record, ALICE_PC_STANDARD_ITEMS);
    // The same selection in text names the same containers, in order.
    let out = acq(&base, &["price", "list"]);
    let text = String::from_utf8_lossy(&out.stdout);
    let pos = |s: &str| {
        text.find(s)
            .unwrap_or_else(|| panic!("{s:?} not in\n{text}"))
    };
    assert!(
        pos("~price 3 chaos (3 chaos, public)") < pos("next:"),
        "{text}"
    );
    assert!(!text.contains("Sale  "), "{text}");
    // The residue items under `--relation none`: a substash labelled under
    // its parent's name, which the view carries; the character last.
    let out = acq(&base, &["price", "list", "--relation", "none"]);
    let text = String::from_utf8_lossy(&out.stdout);
    let pos = |s: &str| {
        text.find(s)
            .unwrap_or_else(|| panic!("{s:?} not in\n{text}"))
    };
    assert!(
        pos("Maps / 1 (not public)  1 item: 1 unpriced  substash/pc/m1/s1")
            < pos("Exile  1 item: 1 unpriced"),
        "{text}"
    );

    // --covered-by a folder: its tab's items, through the chain (C70);
    // --in the folder: nothing physically there.
    let out = acq(
        &base,
        &["price", "list", "--covered-by", "tab/pc/f1", "--json"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let view: ListView = serde_json::from_value(sole_json(&out)).unwrap();
    let ids: Vec<String> = view
        .items
        .iter()
        .map(|l| l.subject.target.to_string())
        .collect();
    assert_eq!(ids, ["item/i-noted", "item/i-plain"]);
    let mut t = Transcript::offline(&base);
    t.run(
        &["price", "list", "--in", "tab/pc/f1", "--relation", "none"],
        &["none match for Standard with relation none in tab/pc/f1"],
    );

    // show: an item's view carries its container; a folder's carries the
    // covered set; both re-read exactly.
    let out = acq(&base, &["price", "show", "item/i-noted", "--json"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let view: ShowView = serde_json::from_value(sole_json(&out)).unwrap();
    assert_eq!(
        view.container.as_ref().map(|c| c.subject.name.as_str()),
        Some("~price 3 chaos")
    );
    assert_eq!(
        view.listing.game.note.as_ref().map(|n| n.text.as_str()),
        Some("~price 5 chaos")
    );
    assert_eq!(
        view.listing.manual.as_ref().map(|m| m.from.to_string()),
        Some("tab/pc/f1".into())
    );
    // C81: the note beats the folder's row; the site's view of it is the price.
    assert_eq!(
        view.listing.effective.side,
        Some(acquisition_plan::listing::Side::Game)
    );
    assert_eq!(view.listing.effective.to_string(), "5 chaos");
    let out = acq(&base, &["price", "show", "tab/pc/f1", "--json"]);
    let view: ShowView = serde_json::from_value(sole_json(&out)).unwrap();
    assert!(view.items_here.is_empty());
    assert_eq!(view.items_covered_below.len(), 2);
    t.run(
        &["price", "show", "tab/pc/f1"],
        &["items covered through children: 2 items"],
    );
    // No row on it or above it: the read-back names the revision the next
    // write names, a create's.
    t.run(
        &["price", "show", "item/i-map"],
        &["by hand: nothing (no row on it or above it: a first price names revision 0)"],
    );

    // A container not on record, or another realm's address, is a
    // refusal naming the facts — never an empty selection.
    for (args, said) in [
        (
            &["price", "list", "--in", "tab/pc/nope"][..],
            "tab/pc/nope is not in the facts for Standard",
        ),
        (
            &["price", "list", "--in", "tab/xbox/c1", "--realm", "pc"][..],
            "tab/xbox/c1 is a xbox address; pc was given",
        ),
        (
            &["price", "list", "--in", "tab/xbox/c1"][..],
            "tab/xbox/c1 is not in the facts for xbox; ",
        ),
    ] {
        let out = t.run(args, &[said]);
        assert!(!out.status.success(), "{args:?}");
    }

    // An answer carries its way on (C53): a league the policy covers and
    // the facts hold nothing of offers its refresh plan in the document,
    // the text's `next:` line is that offer's request, and the offer runs
    // as printed.
    let out = acq(
        &base,
        &["price", "status", "--league", "Settlers", "--json"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let status = sole_json(&out);
    let offers = status["offers"]
        .as_array()
        .expect("the status offers its way on");
    assert_eq!(offers.len(), 1, "{status}");
    let request = offers[0]["request"].as_str().unwrap();
    let text = acq(&base, &["price", "status", "--league", "Settlers"]);
    assert!(
        String::from_utf8_lossy(&text.stdout).contains(&format!(
            "next: `{request}` shows what a refresh would fetch\n"
        )),
        "{}",
        String::from_utf8_lossy(&text.stdout)
    );
    let argv: Vec<&str> = offers[0]["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    assert_eq!(argv[0], "acq", "{status}");
    let planned = acq(&base, &argv[1..]);
    assert!(
        planned.status.success(),
        "the offer is accepted: {}",
        stderr(&planned)
    );

    // A league with no facts still shows the intent rows (C35).
    t.run(
        &["price", "status", "--league", "Hardcore"],
        &[
            "no items on record for Hardcore",
            "facts: no locations; characters listed ",
            "2 for other leagues",
        ],
    );
    golden(file!(), "list_show_and_refusals", &t);
}

/// The write receipt (C78): `set --json` and `clear --json` print the
/// [`PriceWrite`] — the row written and the row it replaced — `show`
/// reads the write back, a stale `--if-revision` is a conflict naming the
/// current revision with nothing landed, a target with no row refuses a
/// clear by saying so, and a new price never names a retired tag.
#[test]
fn price_set_and_clear_print_the_receipt_and_show_reads_it_back() {
    let scratch = harness::scratch("price-write");
    let base = scratch.0.clone();
    written(&base);
    let receipt = |out: &Output| -> PriceWrite {
        assert!(out.status.success(), "{}", stderr(out));
        serde_json::from_value(sole_json(out)).unwrap()
    };
    let manual = |out: &Output| -> Option<(Buyout, i64)> {
        assert!(out.status.success(), "{}", stderr(out));
        let view: ShowView = serde_json::from_value(sole_json(out)).unwrap();
        view.listing.manual.map(|m| (m.value, m.revision))
    };

    // A create: the amount lands canonical, the channel is the CLI's.
    let out = acq(
        &base,
        &[
            "price",
            "set",
            "item/i-map",
            "exact",
            "12.50",
            "chaos",
            "--json",
        ],
    );
    let w = receipt(&out);
    assert_eq!(w.target.to_string(), "item/i-map");
    assert!(w.prior.is_none());
    let written = w.written.unwrap();
    // The receipt says whether the facts hold the target (`in_facts`); a
    // target they do not is noted and lands all the same (C64): true on
    // the seeded item above, false on a typo'd id, in JSON and as the
    // text's note line.
    assert_eq!(sole_json(&out)["in_facts"], json!(true));
    let out = acq(
        &base,
        &[
            "price",
            "set",
            "item/i-typo",
            "exact",
            "1",
            "chaos",
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(sole_json(&out)["in_facts"], json!(false));
    let out = acq(&base, &["price", "clear", "item/i-typo"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let out = acq(
        &base,
        &["price", "set", "item/i-typo", "exact", "1", "chaos"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("item/i-typo: 1 chaos (revision "),
        "{text}"
    );
    assert!(
        text.ends_with(
            "), was unset\n\
             note: the facts hold no item/i-typo (not fetched yet, or a typo); the row stands, \
             and `acq price status --account 'Alice#1234'` counts it under \"name nothing in this league's facts\"\n\
             next: `acq price show --account 'Alice#1234' item/i-typo` reads it beside the game side; \
             `acq price clear --account 'Alice#1234' item/i-typo --if-revision 3` undoes it\n"
        ),
        "{text}"
    );
    let out = acq(&base, &["price", "clear", "item/i-typo"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!((written.revision, written.written_via.as_str()), (1, "cli"));
    assert_eq!(
        written.value,
        json!({ "version": 1, "type": "exact", "amount": "12.5", "currency": "chaos" })
    );
    let (value, revision) =
        manual(&acq(&base, &["price", "show", "item/i-map", "--json"])).unwrap();
    assert_eq!((value.to_string(), revision), ("12.5 chaos".into(), 1));

    // A replacement at the reviewed revision returns the prior row.
    let w = receipt(&acq(
        &base,
        &[
            "price",
            "set",
            "item/i-map",
            "b/o",
            "1/5",
            "divine",
            "--if-revision",
            "1",
            "--json",
        ],
    ));
    assert_eq!(w.prior.as_ref().map(|r| r.revision), Some(1));
    assert_eq!(w.prior.unwrap().value, written.value);
    assert_eq!(w.written.as_ref().map(|r| r.revision), Some(2));

    // A stale revision conflicts, naming the current one; nothing landed.
    let mut t = Transcript::offline(&base);
    let out = t.run(
        &["price", "set", "item/i-map", "skip", "--if-revision", "1"],
        &["item/i-map has a price at revision 2, not the revision named: `if_revision` 2 writes over it as it stands"],
    );
    assert!(!out.status.success());
    let (value, revision) =
        manual(&acq(&base, &["price", "show", "item/i-map", "--json"])).unwrap();
    assert_eq!((value.to_string(), revision), ("1/5 divine b/o".into(), 2));

    // A retired tag is refused for a new price, in words.
    let out = t.run(
        &["price", "set", "item/i-map", "exact", "1", "chisel"],
        &["currency \"chisel\" is retired"],
    );
    assert!(!out.status.success());

    // The text receipt of a clear ends with the command that puts it back.
    let out = t.run(
        &["price", "clear", "item/i-map"],
        &[
            "item/i-map: cleared, was 1/5 divine b/o (revision 2)",
            "puts it back",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(manual(&acq(&base, &["price", "show", "item/i-map", "--json"])).is_none());
    let out = t.run(
        &["price", "clear", "item/i-map"],
        &["item/i-map's price was cleared (revision 3): nothing to clear"],
    );
    assert!(!out.status.success());
    // A tab's row: the receipt says what its items resolve to after the write,
    // as `price show` counts them, and after the clear: i-plain keeps its own
    // row, which agrees with the tab's name, and i-noted's note conflicts with
    // the tab's row, then with the folder's once the tab's is cleared.
    t.run(
        &["price", "set", "tab/pc/c1", "exact", "7", "chaos"],
        &["items here: 2 items — 1 agree, 1 conflict\n"],
    );
    t.run(
        &["price", "clear", "tab/pc/c1"],
        &["items here: 2 items — 1 agree, 1 conflict\n"],
    );
    let out = acq(
        &base,
        &["price", "set", "tab/pc/c1", "exact", "7", "chaos", "--json"],
    );
    assert_eq!(
        sole_json(&out)["items_here_counts"]["by_relation"],
        json!({ "agree": 1, "conflict": 1 })
    );
    let out = acq(&base, &["price", "clear", "tab/pc/c1"]);
    assert!(out.status.success(), "{}", stderr(&out));
    golden(file!(), "a_write_walk_refused", &t);
    let out = acq(&base, &["price", "status", "--json"]);
    let report: ListingReport = serde_json::from_value(sole_json(&out)).unwrap();
    assert_eq!(
        report.rows.total, 3,
        "the seed's rows, the cleared one gone"
    );

    // Putting it back is a create over the tombstone: the revision carries on.
    let w = receipt(&acq(
        &base,
        &[
            "price",
            "set",
            "item/i-map",
            "negotiable",
            "1/5",
            "divine",
            "--json",
        ],
    ));
    assert!(w.prior.is_none());
    assert_eq!(w.written.map(|r| r.revision), Some(4));
}

/// Unbounded, `price list` of a league's conflicts reached 49 to 67 KB, cut by
/// a harness after the first item. `--limit N` holds the first N in listing
/// order, the document saying how many the selection holds (`total`) and how
/// many it lists (`listed`), the text "N of M", and the containers are the
/// listed items' alone.
#[test]
fn price_list_is_bounded_by_a_limit_and_says_how_many_of_how_many() {
    let scratch = harness::scratch("price-limit");
    let base = scratch.0.clone();
    written(&base);
    let whole = sole_json(&acq(
        &base,
        &["price", "list", "--effective", "none", "--json"],
    ));
    let all = whole["items"].as_array().unwrap().len();
    assert!(all >= 2, "{whole}");
    // the seed's selection is within the default, the store's bound (C53),
    // so the unlimited answer is the whole of it
    assert!(all <= acquisition_store::bound::LISTED, "{whole}");
    assert_eq!(whole["total"], json!(all));
    let out = acq(
        &base,
        &[
            "price",
            "list",
            "--effective",
            "none",
            "--limit",
            "1",
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let limited = sole_json(&out);
    assert_eq!(limited["items"].as_array().unwrap().len(), 1, "{limited}");
    assert_eq!(limited["items"][0], whole["items"][0]);
    assert_eq!(
        (&limited["total"], &limited["listed"]),
        (&json!(all), &json!(1))
    );
    assert_eq!(limited["filter"]["limit"], json!(1));
    let first_chain = limited["items"][0]["chain"].as_array().unwrap().clone();
    for c in limited["containers"].as_array().unwrap() {
        assert!(first_chain.contains(&c["subject"]["target"]), "{c}");
    }
    let view: ListView = serde_json::from_value(limited).unwrap();
    assert_eq!(view.items.len(), 1);

    let out = acq(
        &base,
        &["price", "list", "--effective", "none", "--limit", "1"],
    );
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(
        said.starts_with(&format!("1 of {all} items listed in Standard")),
        "{said}"
    );
    assert!(
        said.contains(&format!("`--limit {all}` lists every one")),
        "{said}"
    );
}

/// A write refused for its revision is no bare prose in the store's
/// words — `annotation item/…/buyout is at revision 4`, and on a cleared
/// row `annotation no longer exists`, which hides the clear and the
/// revision it still counts. Staged twice: a stale revision over a live
/// row, and a revision named over a cleared one; each is `kind:
/// "conflict"` with the current `revision`, in the verb's words, and over
/// the live row its `current`, the stored row as it stands — `price
/// show`'s `manual` less the age words an answer adds. A target the facts
/// do not hold is `kind: "not_found"`.
#[test]
fn a_write_refused_for_its_revision_is_a_conflict_naming_it_in_the_verbs_words() {
    let scratch = harness::scratch("price-conflict");
    let base = scratch.0.clone();
    written(&base);
    let ok = |args: &[&str]| {
        let out = acq(&base, args);
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
    };
    let refused = |args: &[&str]| -> Value {
        let out = acq(&base, args);
        assert!(!out.status.success(), "{args:?} landed");
        let doc = sole_json(&out);
        let said = doc["error"].as_str().unwrap_or_default().to_string();
        for word in ["annotation", "buyout", "item/i-map/"] {
            assert!(!said.contains(word), "{said}");
        }
        doc
    };
    ok(&["price", "set", "item/i-map", "exact", "2", "divine"]);
    ok(&[
        "price",
        "set",
        "item/i-map",
        "exact",
        "3",
        "divine",
        "--if-revision",
        "1",
    ]);
    let mut doc = refused(&[
        "price",
        "set",
        "item/i-map",
        "exact",
        "7",
        "divine",
        "--if-revision",
        "1",
        "--json",
    ]);
    let shown = sole_json(&acq(&base, &["price", "show", "item/i-map", "--json"]));
    // the row `show` prints, each side's words beside its `updated_at`
    // (C163) set aside: made at each answer's own time, and pinned where
    // they are made, the verbs' documents test
    assert_eq!(
        doc["current"].clone(),
        shown["listing"]["manual"].clone(),
        "{doc}"
    );
    doc.as_object_mut().unwrap().shift_remove("current");
    assert_eq!(
        doc,
        json!({
            "error": "item/i-map has a price at revision 2, not the revision named: \
                      `if_revision` 2 writes over it as it stands (its show reads it)",
            "kind": "conflict",
            "revision": 2,
            "places": [{ "realm": "pc", "league": "Standard", "tabs": 7, "characters": 1,
                         "covered": true }],
            "total": 1,
            "left_out": 0,
            "offers": [{
                "request": "acq price set --account 'Alice#1234' item/i-map exact 7 divine --if-revision 2",
                "argv": ["acq", "price", "set", "--account", "Alice#1234", "item/i-map", "exact",
                         "7", "divine", "--if-revision", "2"],
                "says": "the same price over revision 2, the row as it stands",
            }, {
                "request": "acq price show item/i-map --account 'Alice#1234' --realm pc --league Standard",
                "argv": ["acq", "price", "show", "item/i-map", "--account", "Alice#1234",
                         "--realm", "pc", "--league", "Standard"],
                "says": "the show of item/i-map in pc Standard, its row and what covers it",
            }],
        })
    );
    let doc = refused(&[
        "price",
        "clear",
        "item/i-map",
        "--if-revision",
        "1",
        "--json",
    ]);
    assert_eq!(
        (&doc["kind"], &doc["revision"]),
        (&json!("conflict"), &json!(2))
    );

    ok(&["price", "clear", "item/i-map", "--if-revision", "2"]);
    let doc = refused(&[
        "price",
        "set",
        "item/i-map",
        "exact",
        "1",
        "divine",
        "--if-revision",
        "99",
        "--json",
    ]);
    assert_eq!(
        doc,
        json!({
            "error": "item/i-map's price was cleared (revision 3); a new price names revision 0, or none",
            "kind": "conflict",
            "revision": 3,
            "offers": [{
                "request": "acq price set --account 'Alice#1234' item/i-map exact 1 divine --if-revision 0",
                "argv": ["acq", "price", "set", "--account", "Alice#1234", "item/i-map", "exact",
                         "1", "divine", "--if-revision", "0"],
                "says": "the same price as a create, which lands only where no price stands",
            }],
        })
    );
    let doc = refused(&["price", "clear", "item/i-map", "--json"]);
    assert_eq!(
        (&doc["kind"], &doc["revision"]),
        (&json!("conflict"), &json!(3))
    );
    assert!(
        doc["error"]
            .as_str()
            .unwrap()
            .starts_with("item/i-map's price was cleared (revision 3)"),
        "{doc}"
    );
    let doc = refused(&["price", "show", "item/i-nowhere", "--json"]);
    assert_eq!(doc["kind"], json!("not_found"), "{doc}");
}

/// A `buyout` row as a newer build would write it: this build's parse
/// refuses the stamp, the listing state reports it unreadable, and the
/// blind `set` and `clear` must refuse to touch it.
#[derive(serde::Serialize)]
#[serde(transparent)]
struct NewerBuyout(Value);

impl IntentValue for NewerBuyout {
    const KIND: &'static str = "buyout";
    const VERSION: i64 = 99;
    fn parse(value: &Value) -> Result<Self, String> {
        Ok(NewerBuyout(value.clone()))
    }
}

/// A row this build cannot read is never replaced or cleared blind: both
/// refuse naming the revision and the reviewed path, and the row is
/// untouched; `--if-revision` replaces it deliberately, and the receipt
/// then shows the prior as its JSON and promises no undo.
#[test]
fn price_set_and_clear_refuse_a_row_this_build_cannot_read_unless_the_revision_is_named() {
    let scratch = harness::scratch("price-newer");
    let base = scratch.0.clone();
    let mock = written(&base);
    let newer = json!({ "version": 2, "type": "auction", "reserve": "5 chaos" });
    {
        let mut a = Annotations::open_for(&mock, UUID).unwrap();
        a.put::<NewerBuyout>("item", "i-map", &newer, None, &Provenance::via("future"))
            .unwrap();
    }
    let out = acq(&base, &["price", "status", "--json"]);
    let report: ListingReport = serde_json::from_value(sole_json(&out)).unwrap();
    assert_eq!(report.rows.unreadable.len(), 1);

    let mut t = Transcript::offline(&base);
    for blind in [
        &["price", "set", "item/i-map", "skip"][..],
        &["price", "clear", "item/i-map"][..],
    ] {
        let out = t.run(
            blind,
            &[
                "item/i-map holds a value this build cannot read (revision 1: buyout declares version 2, newer than this build's v1)",
                "`if_revision` 1 replaces it deliberately",
            ],
        );
        assert!(!out.status.success(), "{blind:?} must refuse");
    }
    let a = Annotations::open_for(&mock, UUID).unwrap();
    let row = a.get("item", "i-map", "buyout").unwrap().unwrap();
    assert_eq!((row.revision, &row.value), (1, &newer), "untouched");
    drop(a);

    // The reviewed path: the receipt shows the JSON and promises no undo.
    let out = t.run(
        &["price", "set", "item/i-map", "skip", "--if-revision", "1"],
        &[
            &format!("was an unreadable value {newer} (revision 1)"),
            "the prior cannot be put back: this build cannot read it",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    golden(file!(), "an_unreadable_row_refused_blind", &t);
    let out = acq(
        &base,
        &[
            "price",
            "set",
            "item/i-map",
            "skip",
            "--if-revision",
            "2",
            "--json",
        ],
    );
    let w: PriceWrite = serde_json::from_value(sole_json(&out)).unwrap();
    assert_eq!(w.prior.map(|r| r.revision), Some(2));
}

/// C35, C53 — a row on a target the facts do not hold is intent to look
/// at, so `status` lists it whole, in the manual side's shape (the value,
/// the row's own target, its revision, when and through what it was
/// written) where it once listed the bare address; the text prints the
/// value and revision on the row's line; and `show`, a subject of the
/// facts, refuses the target saying it has a row of its own and naming
/// the command that prints the row — run here as the refusal types it,
/// with the realm the target carries, since `status` reads pc without
/// one and counts an xbox row under `other_realm`; `list --in` refuses
/// such a container the same way.
#[test]
fn a_row_on_a_target_the_facts_do_not_hold_is_listed_whole_and_show_says_where() {
    let scratch = harness::scratch("price-orphan");
    let base = scratch.0.clone();
    let mock = written(&base);
    Annotations::open_for(&mock, UUID)
        .unwrap()
        .put::<Buyout>(
            "tab",
            "xbox/orphan",
            &json!({ "version": 1, "type": "skip" }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();

    let report = sole_json(&acq(&base, &["price", "status", "--json"]));
    let unmatched = &report["rows"]["unmatched"];
    let updated_at = unmatched[0]["updated_at"].as_i64();
    assert!(updated_at.is_some(), "{unmatched}");
    // C163: its time's words beside it, said at the harness's one instant
    let updated_at_age = acquisition_store::age::ago(harness::now(), updated_at);
    assert_eq!(
        unmatched,
        &json!([{
            "value": { "version": 1, "type": "skip" },
            "from": { "scope": "item", "id": "i-elsewhere" },
            "inherited": false,
            "revision": 1,
            "updated_at": updated_at,
            "updated_at_age": updated_at_age,
            "written_via": "test",
        }]),
        "{report}"
    );

    // The refusal's offer, run as printed, prints the row's line.
    for (target, line) in [
        ("item/i-elsewhere", "  item/i-elsewhere: skip, revision 1\n"),
        ("tab/xbox/orphan", "  tab/xbox/orphan: skip, revision 1\n"),
    ] {
        let out = acq(&base, &["price", "show", target, "--json"]);
        assert!(!out.status.success());
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], "not_found", "{doc}");
        let (command, words) = offered_words(&doc, "acq price status");
        let out = acq(&base, &words.iter().map(String::as_str).collect::<Vec<_>>());
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success()
                && text.contains("rows naming nothing in this league's facts:\n")
                && text.contains(line),
            "`{command}` printed:\n{text}"
        );
    }
    // `list` refuses a container with a row of its own as `show` does,
    // naming the read that prints the row and offering it (C146; C143)
    let out = acq(
        &base,
        &["price", "list", "--in", "tab/xbox/orphan", "--json"],
    );
    assert!(!out.status.success());
    let doc = sole_json(&out);
    assert_eq!(doc["kind"], "not_found", "{doc}");
    assert_eq!(
        offered_words(&doc, "acq price status").0,
        "acq price status --expand --account 'Alice#1234' --realm xbox --league Standard"
    );
    // A target with no row of its own is refused as before.
    let out = acq(&base, &["price", "show", "item/i-nowhere", "--json"]);
    let doc = sole_json(&out);
    assert_eq!(doc["kind"], "not_found", "{doc}");
    assert!(
        !doc["offers"].to_string().contains("acq price status"),
        "{doc}"
    );
}

/// With two accounts known, the command a refusal names for a row of
/// the target's own carries the account the verb ran as, without which
/// it would itself be refused as ambiguous. Both callers of the shared
/// refusal, `show` and `list --in`, name it, and the command runs as
/// printed (C121, an account that cannot be picked is refused; C146, a
/// count says what it counts).
#[test]
fn a_rows_refusal_names_the_account_it_ran_as_so_its_command_runs_with_two_known() {
    let scratch = harness::scratch("price-two-accounts");
    let base = scratch.0.clone();
    let mock = written(&base);
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    Annotations::open_for(&mock, UUID)
        .unwrap()
        .put::<Buyout>(
            "tab",
            "xbox/orphan",
            &json!({ "version": 1, "type": "skip" }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();
    // Naming no account is ambiguous, as a command that dropped it would be.
    let out = acq(&base, &["price", "status", "--expand", "--realm", "xbox"]);
    assert!(!out.status.success(), "{}", stderr(&out));

    for args in [
        &["price", "show", "tab/xbox/orphan"][..],
        &["price", "list", "--in", "tab/xbox/orphan"][..],
    ] {
        let mut args = args.to_vec();
        args.extend(["--account", USER, "--json"]);
        let out = acq(&base, &args);
        assert!(!out.status.success());
        let (command, words) = offered_words(&sole_json(&out), "acq price status");
        assert_eq!(
            command,
            "acq price status --expand --account 'Alice#1234' --realm xbox --league Standard",
            "{args:?}"
        );
        let out = acq(&base, &words.iter().map(String::as_str).collect::<Vec<_>>());
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && text.contains("  tab/xbox/orphan: skip, revision 1\n"),
            "{args:?}: `{command}` printed:\n{text}{}",
            stderr(&out)
        );
    }
}

/// A row on a target another league's facts hold is never refused with `status
/// --expand` in the league asked, which counts the row under "other league" and
/// never displays it. Both callers of the shared refusal name that league and
/// print a `show` there, as the account the verb ran as, and the command
/// displays the row as printed (C146, a count says what it counts; C121, an
/// account that cannot be picked is refused).
#[test]
fn a_rows_refusal_in_another_league_prints_the_show_that_displays_it() {
    let scratch = harness::scratch("price-other-league");
    let base = scratch.0.clone();
    let mock = written(&base);
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Allflame".into(),
            },
            &json!({ "league": "Allflame" }),
            200,
            &json!({ "stashes": [ { "id": "t", "name": "Box", "type": "PremiumStash", "index": 0 } ] }),
            harness::now(),
        )
        .unwrap();
    Annotations::open_for(&mock, UUID)
        .unwrap()
        .put::<Buyout>(
            "tab",
            "xbox/t",
            &json!({ "version": 1, "type": "skip" }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();

    for args in [
        &["price", "show", "tab/xbox/t"][..],
        &["price", "list", "--in", "tab/xbox/t"][..],
    ] {
        let mut args = args.to_vec();
        args.extend(["--account", "Alice", "--league", "Standard", "--json"]);
        let out = acq(&base, &args);
        assert!(!out.status.success());
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], "not_found", "{args:?}: {doc}");
        assert_eq!(doc["places"][0]["league"], "Allflame", "{args:?}: {doc}");
        let (command, words) = offered_words(&doc, "acq price show");
        assert_eq!(
            command,
            "acq price show tab/xbox/t --account 'Alice#1234' --realm xbox --league Allflame",
            "{args:?}"
        );
        assert!(
            !doc["offers"].to_string().contains("acq price status"),
            "{args:?}: {doc}"
        );
        let out = acq(&base, &words.iter().map(String::as_str).collect::<Vec<_>>());
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success()
                && text.starts_with("tab/xbox/t: Box (PremiumStash)\n")
                && text.contains("by hand: skip (own row, revision 1, "),
            "{args:?}: `{command}` printed:\n{text}{}",
            stderr(&out)
        );
    }
}

/// C146, a count says what it counts: an item asked for in the wrong
/// realm is refused with the realm and league the facts hold it in, not
/// the league alone, and the read they name shows the item.
#[test]
fn an_item_asked_for_in_the_wrong_realm_is_shown_where_the_refusal_says() {
    let scratch = harness::scratch("price-wrong-realm");
    let base = scratch.0.clone();
    written(&base);

    let out = acq(
        &base,
        &["price", "show", "item/i-plain", "--realm", "xbox", "--json"],
    );
    assert!(!out.status.success());
    let doc = sole_json(&out);
    let held = &doc["places"][0];
    let (realm, league) = (&held["realm"], &held["league"]);
    let (realm, league) = (realm.as_str().unwrap(), league.as_str().unwrap());
    assert_eq!((realm, league), ("pc", "Standard"), "{doc}");

    let out = acq(
        &base,
        &[
            "price",
            "show",
            "item/i-plain",
            "--realm",
            realm,
            "--league",
            league,
            "--json",
        ],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let view: ShowView = serde_json::from_value(sole_json(&out)).unwrap();
    assert_eq!(view.listing.subject.target.to_string(), "item/i-plain");
    assert_eq!(view.listing.effective.to_string(), "3 chaos");
}

/// `price list --limit 0` never says "none listed by hand or in game"
/// where the JSON says `total: 3, listed: 0`. The text says none of how
/// many, and why.
#[test]
fn price_list_with_a_limit_of_zero_says_none_of_the_total() {
    let scratch = harness::scratch("price-limit-zero");
    let base = scratch.0.clone();
    written(&base);
    let doc = sole_json(&acq(&base, &["price", "list", "--limit", "0", "--json"]));
    let total = doc["total"].as_u64().unwrap_or(0);
    assert!(total > 0 && doc["listed"] == json!(0), "{doc}");
    let out = acq(&base, &["price", "list", "--limit", "0"]);
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        text.contains(&format!("0 of {total} items")) && !text.contains("none listed by hand"),
        "{text}"
    );
}

/// A `buyout` as an older build wrote it, the writer's rule not run: how
/// a row citing a since-retired tag got there (C67 exempts a stored row).
#[derive(serde::Serialize)]
#[serde(transparent)]
struct LegacyBuyout(Value);

impl IntentValue for LegacyBuyout {
    const KIND: &'static str = "buyout";
    const VERSION: i64 = 1;
    fn parse(value: &Value) -> std::result::Result<Self, String> {
        Buyout::parse(value)?;
        Ok(LegacyBuyout(value.clone()))
    }
}

/// A replaced prior naming a retired currency is never promised back by
/// the receipt's undo line, since the write refuses it (C67). The line
/// promises no undo and says why, as it does for a value this build
/// cannot read.
#[test]
fn a_prior_naming_a_retired_currency_promises_no_undo() {
    let scratch = harness::scratch("price-retired");
    let base = scratch.0.clone();
    let mock = written(&base);
    Annotations::open_for(&mock, UUID)
        .unwrap()
        .put::<LegacyBuyout>(
            "item",
            "i-map",
            &json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chisel" }),
            None,
            &Provenance::via("old-build"),
        )
        .unwrap();
    let out = acq(
        &base,
        &["price", "set", "item/i-map", "exact", "2", "chaos"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        !text.contains("3 chisel --if-revision") && text.contains("retired"),
        "{text}"
    );
}

/// A named `--limit` of twelve never prints the group's header alone,
/// though a group over ten is counted. A limit is the person's own bound:
/// the items it keeps are listed.
#[test]
fn a_named_limit_lists_the_items_it_bounds() {
    let scratch = harness::scratch("price-limit-lists");
    let base = scratch.0.clone();
    let mock = written(&base);
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let at = harness::now();
    let item = |n: usize| {
        json!({ "id": format!("i-big-{n:02}"), "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                "x": n, "y": 0, "stackSize": 1, "note": "~price 1 chaos" })
    };
    store
        .record(
            &Endpoint::Stashes { realm: "pc".into(), league: "Standard".into() },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [
                { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
                  "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
                { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
                { "id": "big", "name": "Big", "type": "PremiumStash", "index": 3, "metadata": { "public": true } } ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "big".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "big", "name": "Big", "type": "PremiumStash",
                                "items": (0..12).map(item).collect::<Vec<_>>() } }),
            at,
        )
        .unwrap();
    drop(store);
    let out = acq(
        &base,
        &["price", "list", "--in", "tab/pc/big", "--limit", "12"],
    );
    assert!(out.status.success(), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let lines = text.lines().filter(|l| l.contains("i-big-")).count();
    assert_eq!(lines, 12, "{text}");
}

/// The league Big beside the seed's Standard: a map tab `b1` of thirteen
/// items of its own over a substash `s9` of fourteen, every item unpriced
/// — two sets past the read economy's bound of ten (C53).
fn big_league(mock: &Path) {
    let at = harness::now();
    let mut store = FactsWriter::open(&account_path(mock, USER)).unwrap();
    let record = |store: &mut FactsWriter, ep: Endpoint, body: Value| {
        store.record(&ep, &json!({}), 200, &body, at).unwrap();
    };
    let items = |prefix: &str, n: usize| -> Vec<Value> {
        (0..n)
            .map(|i| json!({ "id": format!("{prefix}{i:02}"), "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": i, "y": 0, "stackSize": 1 }))
            .collect()
    };
    record(
        &mut store,
        Endpoint::Stashes {
            realm: "pc".into(),
            league: "Big".into(),
        },
        json!({ "stashes": [ { "id": "b1", "name": "Many", "type": "MapStash", "index": 0 } ] }),
    );
    let stash = |sub: Option<&str>| Endpoint::Stash {
        realm: "pc".into(),
        league: "Big".into(),
        id: "b1".into(),
        sub: sub.map(str::to_string),
    };
    record(
        &mut store,
        stash(None),
        json!({ "stash": { "id": "b1", "name": "Many", "type": "MapStash", "items": items("i-b", 13),
                            "children": [ { "id": "s9", "name": "9", "type": "MapStash", "metadata": { "items": 14 } } ] } }),
    );
    record(
        &mut store,
        stash(Some("s9")),
        json!({ "stash": { "id": "s9", "name": "9", "type": "MapStash", "items": items("i-s", 14) } }),
    );
}

/// C53, the read economy: `price show` of a container whose two sets are past
/// ten lists ten of each beside the sets' whole counts, `--limit` lists that
/// many, and `--expand`, the route the text names first, lists every item the
/// default left out; the text counts from the document's counts, never from the
/// rows it lists.
#[test]
fn price_show_lists_ten_of_each_set_beside_the_whole_counts_and_expand_lists_every_one() {
    use acquisition_store::bound::LISTED;
    let scratch = harness::scratch("price-show-bound");
    let base = scratch.0.clone();
    let mock = written(&base);
    big_league(&mock);
    let shown = |args: &[&str]| -> ShowView {
        let out = acq(
            &base,
            &[&["price", "show", "tab/pc/b1", "--json"], args].concat(),
        );
        assert!(out.status.success(), "{}", stderr(&out));
        serde_json::from_value(sole_json(&out)).unwrap()
    };
    let ids = |set: &[acquisition_plan::listing::Listing]| -> Vec<String> {
        set.iter().map(|l| l.subject.target.to_string()).collect()
    };
    let view = shown(&[]);
    assert_eq!(view.header.league, "Big");
    assert_eq!(
        (view.items_here.len(), view.items_covered_below.len()),
        (LISTED, LISTED)
    );
    let (here, below) = (&view.items_here_counts, &view.items_covered_below_counts);
    assert_eq!(
        (here.total, here.returned, here.left_out),
        (13, LISTED, 13 - LISTED)
    );
    assert_eq!(
        (below.total, below.returned, below.left_out),
        (14, LISTED, 14 - LISTED)
    );
    assert_eq!(here.by_relation.get("none"), Some(&13), "{here:?}");

    let more = shown(&["--limit", "12"]);
    assert_eq!(
        (more.items_here.len(), more.items_covered_below.len()),
        (12, 12)
    );

    let all = shown(&["--expand"]);
    for (default, every) in [
        (&view.items_here, &all.items_here),
        (&view.items_covered_below, &all.items_covered_below),
    ] {
        let every = ids(every);
        let omitted: Vec<String> = every
            .iter()
            .filter(|id| !ids(default).contains(id))
            .cloned()
            .collect();
        assert!(!omitted.is_empty());
        assert!(omitted.iter().all(|id| every.contains(id)));
    }
    assert_eq!(
        (all.items_here.len(), all.items_covered_below.len()),
        (13, 14)
    );

    // the text: the whole sets' counts, and the audit route first
    let mut t = Transcript::offline(&base);
    t.run(
        &["price", "show", "tab/pc/b1"],
        &[
            "items here: 13 items — 13 unpriced",
            "items covered through children: 14 items — 14 unpriced",
            "next: `acq price show --account 'Alice#1234' --realm pc --league Big tab/pc/b1 --expand` lists every item of both sets; `acq price list --account 'Alice#1234' --realm pc --league Big --in tab/pc/b1 --expand` is the filtered route",
        ],
    );
    let out = acq(&base, &["price", "show", "tab/pc/b1", "--expand"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(text.matches("Chaos Orb x1 ").count(), 27, "{text}");
}

/// C53, the read economy: `price list` lists ten of a selection past ten
/// and counts the whole, and `--expand` reaches the planner, so `--json`
/// returns every item, never the text alone widened.
#[test]
fn price_list_lists_ten_and_expand_returns_every_item_of_a_selection_past_ten() {
    use acquisition_store::bound::LISTED;
    let scratch = harness::scratch("price-list-bound");
    let base = scratch.0.clone();
    let mock = written(&base);
    big_league(&mock);
    let listed = |args: &[&str]| -> ListView {
        let out = acq(
            &base,
            &[
                &[
                    "price",
                    "list",
                    "--league",
                    "Big",
                    "--effective",
                    "none",
                    "--json",
                ],
                args,
            ]
            .concat(),
        );
        assert!(out.status.success(), "{}", stderr(&out));
        serde_json::from_value(sole_json(&out)).unwrap()
    };
    let view = listed(&[]);
    assert_eq!(
        (view.total, view.listed, view.items.len()),
        (27, LISTED, LISTED)
    );
    assert_eq!((view.counts.total, view.counts.left_out), (27, 27 - LISTED));
    assert_eq!(view.counts.by_relation.get("none"), Some(&27));
    let all = listed(&["--expand"]);
    assert_eq!((all.total, all.listed, all.items.len()), (27, 27, 27));
    assert!(all.filter.expand);
    assert_eq!(&all.items[..LISTED], &view.items[..]);

    let out = acq(
        &base,
        &["price", "list", "--league", "Big", "--effective", "none"],
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("10 of 27 items listed in Big decided by none: 27 unpriced; the 10 listed in 1 container\n"),
        "{text}"
    );
    assert!(
        text.ends_with("next: `--expand` lists every item; `acq price show --account 'Alice#1234' --realm pc --league Big item/<id>` is one\n"),
        "{text}"
    );
}

/// Every `acq price …` command a text prints between backticks, each
/// placeholder filled with a value of the world under test (`fills`, the
/// placeholder word to its value), so a command the reader completes is
/// run as they would complete it.
fn printed_price_commands(text: &str, fills: &[(&str, &str)]) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|c| c.starts_with("acq price "))
        .map(|c| {
            c.split(' ')
                .map(|w| {
                    fills.iter().fold(w.to_string(), |w, (from, to)| {
                        if *from == "N" {
                            if w == "N" { to.to_string() } else { w }
                        } else {
                            w.replace(from, to)
                        }
                    })
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// A printed command run as printed, offline, under `--json`, with its
/// document.
fn run_printed(base: &Path, command: &str) -> Value {
    let words = shell_words(command);
    assert_eq!(words[0], "acq", "{command}");
    let mut args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    args.push("--json");
    let out = acq(base, &args);
    assert!(
        out.status.success(),
        "`{command}` does not run as printed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        stderr(&out)
    );
    sole_json(&out)
}

/// A printed `acq price` read carries the account it ran as and the realm and
/// league the answer resolved, always; a write carries the account alone; a
/// read that promises each or every item adds `--expand`, since the default
/// lists ten (C53). Staged with two accounts known, over the league Big (a map
/// tab of 13 over a substash of 14), an xbox tab of 12, a tab `tw` live in both
/// Standard and Big with twelve game-priced items in each, the league Clash
/// (eleven items whose hand price conflicts with the game's) and the league
/// Murk (eleven items under a row this build cannot read). Each audit route and
/// remedy returns its whole set, and every printed price command of these
/// answers runs as printed, its placeholders filled with this world's values.
#[test]
fn every_printed_price_command_carries_its_scope_and_runs_as_printed() {
    let scratch = harness::scratch("price-printed");
    let base = scratch.0.clone();
    let mock = written(&base);
    big_league(&mock);
    let at = harness::now();
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, at)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let item = |id: String, x: usize, note: Option<&str>| {
        let mut v = json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": x, "y": 0, "stackSize": 1 });
        if let Some(n) = note {
            v["note"] = json!(n);
        }
        v
    };
    let items = |prefix: &str, n: usize, note: Option<&str>| -> Vec<Value> {
        (0..n)
            .map(|i| item(format!("{prefix}{i:02}"), i, note))
            .collect()
    };
    let mut record = |realm: &str, league: &str, id: Option<&str>, body: Value| {
        let params = json!({ "realm": realm, "league": league });
        let ep = match id {
            None => Endpoint::Stashes {
                realm: realm.into(),
                league: league.into(),
            },
            Some(id) => Endpoint::Stash {
                realm: realm.into(),
                league: league.into(),
                id: id.into(),
                sub: None,
            },
        };
        store.record(&ep, &params, 200, &body, at).unwrap();
    };
    let tab = |id: &str, name: &str, index: i64| json!({ "id": id, "name": name, "type": "PremiumStash", "index": index, "metadata": { "public": true } });
    let fetched = |id: &str, name: &str, items: Vec<Value>| json!({ "stash": { "id": id, "name": name, "type": "PremiumStash", "items": items } });
    record(
        "xbox",
        "Standard",
        None,
        json!({ "stashes": [ { "id": "x1", "name": "Box", "type": "PremiumStash", "index": 0 } ] }),
    );
    record(
        "xbox",
        "Standard",
        Some("x1"),
        fetched("x1", "Box", items("i-x", 12, None)),
    );
    // `tw` beside the seed's Standard tabs, and beside Big's `b1`
    record(
        "pc",
        "Standard",
        None,
        json!({ "stashes": [
            { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
              "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
            { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
            tab("tw", "Twice", 3) ] }),
    );
    record(
        "pc",
        "Standard",
        Some("tw"),
        fetched("tw", "Twice", items("i-ws", 12, Some("~price 2 chaos"))),
    );
    record(
        "pc",
        "Big",
        None,
        json!({ "stashes": [ { "id": "b1", "name": "Many", "type": "MapStash", "index": 0 }, tab("tw", "Twice", 1) ] }),
    );
    record(
        "pc",
        "Big",
        Some("tw"),
        fetched("tw", "Twice", items("i-wb", 12, Some("~price 2 chaos"))),
    );
    record(
        "pc",
        "Clash",
        None,
        json!({ "stashes": [ tab("k1", "Clash", 0) ] }),
    );
    record(
        "pc",
        "Clash",
        Some("k1"),
        fetched("k1", "Clash", items("i-k", 11, Some("~price 5 chaos"))),
    );
    record(
        "pc",
        "Murk",
        None,
        json!({ "stashes": [ tab("u1", "Murk", 0) ] }),
    );
    record(
        "pc",
        "Murk",
        Some("u1"),
        fetched("u1", "Murk", items("i-u", 11, None)),
    );
    drop(store);
    let mut a = Annotations::open_for(&mock, UUID).unwrap();
    for i in 0..11 {
        a.put::<Buyout>(
            "item",
            &format!("i-k{i:02}"),
            &json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chaos" }),
            None,
            &Provenance::via("test"),
        )
        .unwrap();
    }
    // a row on the tab this build cannot read: each item under it unresolved
    a.put::<NewerBuyout>(
        "tab",
        "pc/u1",
        &json!({ "version": 2, "type": "auction", "reserve": "5 chaos" }),
        None,
        &Provenance::via("future"),
    )
    .unwrap();
    drop(a);

    let text = |args: &[&str]| -> String {
        let out = acq(
            &base,
            &[&["price"][..], args, &["--account", USER]].concat(),
        );
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let shop = |league: &str| -> String {
        let out = acq(
            &base,
            &["shop", "render", "--league", league, "--account", USER],
        );
        assert!(out.status.success(), "{}", stderr(&out));
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    // each answer beside an item of its own place, which fills its
    // placeholders
    let answered = [
        (text(&["show", "tab/pc/b1"]), "item/i-b00"),
        (text(&["show", "tab/xbox/x1"]), "item/i-x00"),
        (
            text(&["show", "tab/pc/tw", "--league", "Standard"]),
            "item/i-ws00",
        ),
        (text(&["show", "item/i-b00"]), "item/i-b01"),
        (text(&["status", "--league", "Clash"]), "item/i-k00"),
        (text(&["status", "--league", "Murk"]), "item/i-u00"),
        (text(&["status"]), "item/i-noted"),
        (
            text(&["list", "--league", "Big", "--relation", "agree"]),
            "item/i-b02",
        ),
        (shop("Big"), "item/i-b03"),
        (shop("Murk"), "item/i-u01"),
    ];
    let answers: Vec<&String> = answered.iter().map(|(text, _)| text).collect();
    let read =
        |realm: &str, league: &str| format!("--account '{USER}' --realm {realm} --league {league}");

    // the show's two audit routes: both whole sets, in the league shown
    let audit = format!("acq price show {} tab/pc/b1 --expand", read("pc", "Big"));
    assert!(answers[0].contains(&audit), "{}", answers[0]);
    let doc = run_printed(&base, &audit);
    assert_eq!(
        (
            doc["items_here"].as_array().unwrap().len(),
            doc["items_covered_below"].as_array().unwrap().len()
        ),
        (13, 14),
        "{doc}"
    );
    let filtered = format!(
        "acq price list {} --in tab/pc/b1 --expand",
        read("pc", "Big")
    );
    assert!(answers[0].contains(&filtered), "{}", answers[0]);
    // a realm not the default
    let audit = format!(
        "acq price show {} tab/xbox/x1 --expand",
        read("xbox", "Standard")
    );
    assert!(answers[1].contains(&audit), "{}", answers[1]);
    let doc = run_printed(&base, &audit);
    assert_eq!(doc["items_here"].as_array().unwrap().len(), 12, "{doc}");
    // a tab live in two leagues, shown in the default one named: both
    // routes name it, and each returns Standard's twelve whole
    let audit = format!(
        "acq price show {} tab/pc/tw --expand",
        read("pc", "Standard")
    );
    let filtered = format!(
        "acq price list {} --in tab/pc/tw --expand",
        read("pc", "Standard")
    );
    for route in [&audit, &filtered] {
        assert!(
            answers[2].contains(route.as_str()),
            "{route}: {}",
            answers[2]
        );
    }
    let doc = run_printed(&base, &audit);
    assert_eq!(doc["items_here_counts"]["total"], 12, "{doc}");
    assert_eq!(doc["items_here"].as_array().unwrap().len(), 12, "{doc}");
    let doc = run_printed(&base, &filtered);
    assert_eq!(
        (&doc["total"], doc["items"].as_array().unwrap().len()),
        (&json!(12), 12),
        "{doc}"
    );

    // eleven conflicts, and eleven unresolved: each remedy names all
    for (answer, remedy) in [
        (
            &answers[4],
            format!(
                "acq price list {} --relation conflict --expand",
                read("pc", "Clash")
            ),
        ),
        (
            &answers[5],
            format!(
                "acq price list {} --effective unresolved --expand",
                read("pc", "Murk")
            ),
        ),
    ] {
        assert!(answer.contains(&remedy), "{remedy}: {answer}");
        let doc = run_printed(&base, &remedy);
        assert_eq!(
            (&doc["total"], doc["items"].as_array().unwrap().len()),
            (&json!(11), 11),
            "{doc}"
        );
    }

    // the sweep: every printed price command of these answers, its
    // placeholders filled, carries the account and runs as printed; a
    // write carries nothing else
    let mut ran = 0;
    let mut writes = 0;
    for (answer, item) in &answered {
        let fills = [
            ("item/<id>", *item),
            ("<target>", *item),
            ("<amount>", "1"),
            ("<tag>", "chaos"),
            ("N", "1"),
        ];
        for command in printed_price_commands(answer, &fills) {
            assert!(
                command.contains(&format!("--account '{USER}'")),
                "`{command}` drops the account"
            );
            if command.starts_with("acq price set") || command.starts_with("acq price clear") {
                assert!(
                    !command.contains("--realm") && !command.contains("--league"),
                    "`{command}`: a write takes the account alone"
                );
                writes += 1;
            }
            run_printed(&base, &command);
            ran += 1;
        }
    }
    assert!(
        ran >= 12 && writes >= 1,
        "{ran} printed commands run, {writes} writes"
    );
}

/// An offer's command line, run as printed: its words as a shell splits
/// them, nothing added.
fn run_offered(base: &Path, command: &str) -> Value {
    let words = shell_words(command);
    assert_eq!(words[0], "acq", "{command}");
    let args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
    let out = acq(base, &args);
    assert!(
        out.status.success(),
        "`{command}` does not run as printed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        stderr(&out)
    );
    sole_json(&out)
}

/// The refusal shape, at a terminal: a refusal's offers are command
/// lines a shell runs as printed, and a search's the request `acq search --request`
/// reads. With two accounts known, an account typed wrong offers the
/// command typed again as each name; a target the facts do not hold
/// offers the search of its realm and its league's tabs, and the commands
/// its words print run too; an item looked for where the facts do not
/// hold it, whether the realm was named alone or with a league,
/// offers its show where they do; and a list naming no place, over two
/// held, is offered in each, its account and its filters kept, and
/// answers there (C235, the unnamed place). With a second account of her name
/// known, each offer names her by what picks her alone (#479), and runs
/// as her.
#[test]
fn every_offer_a_refusal_prints_runs_as_printed() {
    let scratch = harness::scratch("price-offers");
    let base = scratch.0.clone();
    let mock = written(&base);
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let at = harness::now();
    store
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Allflame".into(),
            },
            &json!({ "league": "Allflame" }),
            200,
            &json!({ "stashes": [ { "id": "tx", "name": "Box", "type": "PremiumStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "xbox".into(),
                league: "Allflame".into(),
                id: "tx".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "tx", "name": "Box", "type": "PremiumStash", "items": [
                { "id": "ix", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                  "x": 0, "y": 0, "stackSize": 5 } ] } }),
            at,
        )
        .unwrap();
    drop(store);
    let refused = |args: &[&str], kind: &str| -> Value {
        let out = acq(&base, args);
        assert!(!out.status.success(), "{args:?} answered");
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], kind, "{args:?}: {doc}");
        doc
    };

    // a typo'd account: the command typed, as each name (C121 kept)
    let doc = refused(
        &[
            "--json",
            "--account",
            "Alicia#1234",
            "tabs",
            "--realm",
            "xbox",
            "--league",
            "Allflame",
        ],
        "unknown_account",
    );
    let offers = doc["offers"].as_array().unwrap();
    // the command as each name, then the accounts' list the words name
    assert_eq!(offers.len(), 3, "{doc}");
    assert_eq!(
        offers[0]["request"],
        "acq --account 'Alice#1234' --json tabs --league=Allflame --realm=xbox"
    );
    assert_eq!(offers[2]["request"], "acq accounts", "{doc}");
    for offer in &offers[..2] {
        let line = harness::offered_line(offer);
        let printed = run_offered(&base, &line);
        // C156: the words beside the line answer the same with no shell
        assert_eq!(harness::run_argv(&base, offer, &[]), printed, "{offer}");
    }
    // the accounts' list, as the words name it: a text answer, run as
    // printed
    let listed = acq(&base, &["accounts"]);
    assert_eq!(harness::offered_line(&offers[2]), "acq accounts");
    assert!(listed.status.success(), "{}", stderr(&listed));

    // #479: a second account of Alice's name, with facts of its own, one
    // tab `tt`. Her name picks neither, so each is offered by its id,
    // and each offer, run, answers with the tab only its account holds;
    // every command below names her by her id, and prints it
    let mut index = Index::load(&mock).unwrap();
    index
        .record_login(USER, "u-twin", false, harness::now())
        .unwrap();
    FactsWriter::open(&index.resolve(Some("u-twin")).unwrap().facts_path(&mock))
        .unwrap()
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Allflame".into(),
            },
            &json!({ "league": "Allflame" }),
            200,
            &json!({ "stashes": [ { "id": "tt", "name": "Twin", "type": "PremiumStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    let doc = refused(
        &[
            "--json",
            "--account",
            USER,
            "tabs",
            "--realm",
            "xbox",
            "--league",
            "Allflame",
        ],
        "ambiguous_account",
    );
    let held: Vec<(String, Value)> = doc["offers"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|offer| offer["request"] != "acq accounts")
        .map(|offer| {
            let line = harness::offered_line(offer);
            (
                line.clone(),
                run_offered(&base, &line)["rows"][0]["id"].clone(),
            )
        })
        .collect();
    assert_eq!(
        held,
        [
            (
                format!("acq --account {UUID} --json tabs --league=Allflame --realm=xbox"),
                json!("tx")
            ),
            (
                "acq --account u-twin --json tabs --league=Allflame --realm=xbox".to_string(),
                json!("tt")
            ),
        ],
        "{doc}"
    );

    // a target held nowhere: the search of the realm, a request, and the
    // league's tabs, a command line
    let doc = refused(
        &[
            "--json",
            "price",
            "show",
            "tab/xbox/nope",
            "--account",
            UUID,
            "--realm",
            "xbox",
            "--league",
            "Allflame",
        ],
        "not_found",
    );
    let offers = doc["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 2, "{doc}");
    let file = base.join("offer.json");
    std::fs::write(&file, offers[0]["request"].to_string()).unwrap();
    let found = run_offered(
        &base,
        &format!("acq --json search --request {}", file.display()),
    );
    assert_eq!(found["rows"][0]["id"], "ix", "{found}");
    assert_eq!(
        offers[1]["request"],
        format!("acq tabs --account {UUID} --realm xbox --league Allflame")
    );
    let line = harness::offered_line(&offers[1]);
    assert_eq!(
        harness::run_argv(&base, &offers[1], &["--json"]),
        run_offered(&base, &format!("{line} --json"))
    );
    // the words say each way on in the request's words, and print none
    // (C143): the offers are the commands
    let words = doc["error"].as_str().unwrap();
    assert!(!words.contains("acq "), "{words}");

    // an item where the facts do not hold it, the scope named whole and
    // in part (the realm taken, pc); named not at all, `show` reads where
    // the facts hold it, and answers
    let bare = sole_json(&acq(
        &base,
        &["--json", "price", "show", "item/ix", "--account", UUID],
    ));
    assert_eq!(
        (&bare["realm"], &bare["league"]),
        (&json!("xbox"), &json!("Allflame")),
        "{bare}"
    );
    for args in [
        &["--realm", "pc", "--league", "Allflame"][..],
        &["--realm", "pc"][..],
    ] {
        let mut asked = vec!["--json", "price", "show", "item/ix", "--account", UUID];
        asked.extend(args);
        let doc = refused(&asked, "not_found");
        let offers = doc["offers"].as_array().unwrap();
        assert_eq!(offers.len(), 1, "{args:?}: {doc}");
        assert_eq!(
            offers[0]["request"],
            format!("acq price show item/ix --account {UUID} --realm xbox --league Allflame")
        );
        let shown = run_offered(
            &base,
            &format!("{} --json", harness::offered_line(&offers[0])),
        );
        assert_eq!(harness::run_argv(&base, &offers[0], &["--json"]), shown);
        assert_eq!(shown["listing"]["subject"]["target"]["id"], "ix", "{shown}");
    }

    // a row on an item no place holds, over two held: the pricing state of
    // each lists it, at its revision; and a tab's, its own realm's alone
    for (target, places) in [
        ("item/gone", &[("pc", "Standard"), ("xbox", "Allflame")][..]),
        ("tab/xbox/gone-tab", &[("xbox", "Allflame")]),
    ] {
        let out = acq(&base, &["price", "set", target, "skip", "--account", UUID]);
        assert!(out.status.success(), "{}", stderr(&out));
        let asked = ["--json", "price", "show", target, "--account", UUID];
        let doc = refused(&asked, "not_found");
        let offers = doc["offers"].as_array().unwrap();
        let statuses: Vec<String> = offers
            .iter()
            .filter(|offer| offer["argv"][2] == "status")
            .map(harness::offered_line)
            .collect();
        assert_eq!(statuses.len(), places.len(), "{doc}");
        for (line, (realm, league)) in statuses.iter().zip(places) {
            let status = run_offered(&base, &format!("{line} --json"));
            assert_eq!(
                (&status["realm"], &status["league"]),
                (&json!(realm), &json!(league)),
                "{line}"
            );
            let rows = status["rows"]["unmatched"].as_array().unwrap();
            // the whole address: the other orphan's row is listed too
            let of = |row: &&Value| {
                let from = serde_json::from_value::<PriceTarget>(row["from"].clone());
                from.unwrap().to_string() == target
            };
            let row = rows.iter().find(of).unwrap_or_else(|| {
                panic!("{line}: {status}");
            });
            assert_eq!(row["revision"], 1, "{line}: {status}");
        }
    }

    // no place named, over two held: the list again in each, as her and
    // under its own filters
    let doc = refused(
        &[
            "--json",
            "price",
            "list",
            "--account",
            UUID,
            "--relation",
            "none",
            "--limit",
            "3",
        ],
        "several_places",
    );
    let listed = |view: &Value| {
        let filter = &view["filter"];
        json!([
            view["account_uuid"],
            view["realm"],
            view["league"],
            filter["relation"],
            filter["limit"]
        ])
    };
    let offers = doc["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 2, "{doc}");
    for (offer, (realm, league)) in offers
        .iter()
        .zip([("pc", "Standard"), ("xbox", "Allflame")])
    {
        let view = run_offered(&base, &harness::offered_line(offer));
        assert_eq!(
            listed(&view),
            json!([UUID, realm, league, "none", 3]),
            "{offer}"
        );
        assert_eq!(listed(&harness::run_argv(&base, offer, &[])), listed(&view));
    }

    // a league her facts hold nothing of: the status offers its refresh
    // plan as her, which compiles her policy
    let policy = r#"{"version":3,"realms":{"xbox":{"leagues":{"Hardcore":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let out = acq(&base, &["policy", "set", "--account", UUID, policy]);
    assert!(out.status.success(), "{}", stderr(&out));
    let status = run_offered(
        &base,
        &format!("acq --json price status --account {UUID} --realm xbox --league Hardcore"),
    );
    let offer = &status["offers"][0];
    assert_eq!(
        offer["request"],
        format!("acq refresh --plan --account {UUID} --realm xbox --league Hardcore"),
        "{status}"
    );
    let planned = harness::run_argv(&base, offer, &["--json"]);
    assert_eq!(planned["plan"]["account_uuid"], UUID, "{planned}");
    // its text, the plan's render, prints the apply as her: the apply
    // itself, which needs a daemon, is replayed in the seat's twin world
    // (`a_twins_refresh_plan_prints_an_apply_that_runs_as_its_account`)
    let argv: Vec<&str> = offer["argv"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w.as_str().unwrap())
        .collect();
    let out = acq(&base, &argv[1..]);
    let rendered = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{rendered}{}", stderr(&out));
    let apply = rendered
        .lines()
        .find_map(|l| l.strip_prefix("next: "))
        .unwrap_or_else(|| panic!("no next line: {rendered}"));
    let words = shell_words(apply);
    let named = words
        .iter()
        .position(|w| w == "--account")
        .map(|at| words[at + 1].as_str());
    assert_eq!(
        (words.get(1).map(String::as_str), named),
        (Some("refresh"), Some(UUID)),
        "{apply}"
    );

    // her tabs read: the characters' command it prints names her, and
    // runs as printed (her name would be refused, the two holding it),
    // listing the character only she holds
    for (path, id) in [
        (account_path(&mock, USER), "c-alice"),
        (
            Index::load(&mock)
                .unwrap()
                .resolve(Some("u-twin"))
                .unwrap()
                .facts_path(&mock),
            "c-twin",
        ),
    ] {
        FactsWriter::open(&path)
            .unwrap()
            .record(
                &Endpoint::Characters {
                    realm: "xbox".into(),
                },
                &json!({ "realm": "xbox" }),
                200,
                &json!({ "characters": [{ "id": id, "name": id, "league": "Allflame",
                                          "class": "Witch", "level": 90 }] }),
                at,
            )
            .unwrap();
    }
    let out = acq(
        &base,
        &[
            "tabs",
            "--account",
            UUID,
            "--realm",
            "xbox",
            "--league",
            "Allflame",
        ],
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{said}{}", stderr(&out));
    let characters =
        format!("acq store characters --account {UUID} --realm xbox --league Allflame");
    assert!(said.contains(&format!("`{characters}`")), "{said}");
    let listed = run_printed(&base, &characters);
    assert_eq!(
        (&listed["characters"], &listed["rows"][0]["id"]),
        (&json!(1), &json!("c-alice")),
        "{listed}"
    );

    // a league her characters are not in: the listing's remedy, a fetch
    // of her realm's characters, names her and the realm asked
    let out = acq(
        &base,
        &[
            "store",
            "characters",
            "--account",
            UUID,
            "--realm",
            "xbox",
            "--league",
            "Hardcore",
        ],
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{said}{}", stderr(&out));
    assert!(
        said.contains(&format!("`acq characters --account {UUID} --realm xbox`")),
        "{said}"
    );
}

/// A folder's child addressed as a substash of the folder is never found
/// "held" in the folder's league with an offer, its show there, that the
/// pricing resolver, reading the row only as a tab, refuses again. The
/// store classifies a stash tab's address once: the child is no
/// substash, so the refusal offers the search of the realm and the
/// league's tabs, each of which runs.
#[test]
fn a_folders_child_asked_as_a_substash_is_offered_what_runs() {
    let scratch = harness::scratch("price-folder-child");
    let base = scratch.0.clone();
    written(&base);
    let out = acq(
        &base,
        &[
            "--json",
            "price",
            "show",
            "substash/pc/f1/c1",
            "--league",
            "Hardcore",
        ],
    );
    assert!(!out.status.success());
    let doc = sole_json(&out);
    assert_eq!(doc["kind"], "not_found", "{doc}");
    let offers = doc["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 2, "{doc}");
    let file = base.join("offer.json");
    std::fs::write(&file, offers[0]["request"].to_string()).unwrap();
    run_offered(
        &base,
        &format!("acq --json search --request {}", file.display()),
    );
    run_offered(
        &base,
        &format!("{} --json", offers[1]["request"].as_str().unwrap()),
    );
}

/// Alice's facts hold one tab `tx` with one item `ix` in xbox's
/// Allflame, and Bob is known beside her: a command naming no account is
/// ambiguous, and every offer must name one.
fn two_accounts_and_xbox(base: &Path) {
    let mock = written(base);
    Index::load(&mock)
        .unwrap()
        .record_login("Bob#5678", "u-bob", false, harness::now())
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&mock, USER)).unwrap();
    let at = harness::now();
    store
        .record(
            &Endpoint::Stashes {
                realm: "xbox".into(),
                league: "Allflame".into(),
            },
            &json!({ "league": "Allflame" }),
            200,
            &json!({ "stashes": [ { "id": "tx", "name": "Box", "type": "PremiumStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "xbox".into(),
                league: "Allflame".into(),
                id: "tx".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "tx", "name": "Box", "type": "PremiumStash", "items": [
                { "id": "ix", "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                  "x": 0, "y": 0, "stackSize": 5 } ] } }),
            at,
        )
        .unwrap();
}

/// A repeat offer made of the words typed with the account swapped would offer
/// a command that read its input from stdin without it, to wait or fail. It is
/// made from the command as parsed: a value read from stdin (`-`) gets no
/// repeat offer (the names stand in `accounts`), and one given whole is
/// repeated, an option as `--name=value`, and runs with stdin closed.
#[test]
fn a_refused_command_is_repeated_from_its_parse_and_one_that_read_stdin_is_not() {
    let scratch = harness::scratch("price-repeat");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    let policy = r#"{"version":3,"realms":{"xbox":{"leagues":{"Allflame":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let mut fed = harness::offline_command(
        &base,
        &["--json", "--account", "Alicia#1234", "policy", "set", "-"],
    );
    fed.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
    let mut child = fed.spawn().unwrap();
    {
        use std::io::Write;
        child
            .stdin
            .take()
            .unwrap()
            .write_all(policy.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let doc = sole_json(&out);
    assert_eq!(doc["kind"], "unknown_account", "{doc}");
    assert_eq!(
        harness::usernames(&doc["accounts"]),
        [USER, "Bob#5678"],
        "{doc}"
    );
    // no command repeated without its stdin: the accounts' list alone
    assert_eq!(
        doc["offers"],
        json!([{
            "request": "acq accounts",
            "argv": ["acq", "accounts"],
            "says": "the accounts this machine has logged into",
        }]),
        "an offer without its stdin: {doc}"
    );

    let out = acq(
        &base,
        &[
            "--json",
            "--account",
            "Alicia#1234",
            "policy",
            "set",
            policy,
        ],
    );
    let doc = sole_json(&out);
    let offers = doc["offers"].as_array().unwrap();
    // the command as each name, then the accounts' list
    assert_eq!(offers.len(), 3, "{doc}");
    let repeated = offers[0]["request"].as_str().unwrap();
    assert_eq!(
        repeated,
        format!("acq --account 'Alice#1234' --json policy set '{policy}'")
    );
    // `acq` runs with stdin closed (`Command::output`); the write
    // replaces the world's policy, its revision 1
    let written = run_offered(&base, repeated);
    assert_eq!(written["revision"], json!(2), "{written}");
}

/// A request read whole, offered as the words typed, would offer nothing for
/// `--request <file>`, and for `--request=<file>` a command that selected
/// another store and was refused as bound to the typo. A request read whole —
/// either spelling, or a continuation's `--next` — is offered as the parsed
/// request with `scope.account` set, which `acq search --request` reads and
/// answers.
#[test]
fn a_request_read_whole_is_offered_as_itself_with_its_account_set() {
    let scratch = harness::scratch("price-repeat-request");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    let file = base.join("typo.json");
    std::fs::write(
        &file,
        json!({ "scope": { "account": "Alicia", "realm": "xbox" }, "query": { "text": "" } })
            .to_string(),
    )
    .unwrap();
    let path = file.to_str().unwrap();
    // a continuation's token, as `--next` reads one, bound to the typo:
    // an answer's own `next`, its account changed
    let first = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            USER,
            "search",
            "--realm",
            "pc",
            "",
            "--limit",
            "1",
        ],
    ));
    let mut next = first["view"]["rows"]["next"]["request"].clone();
    assert!(next.is_object(), "no continuation: {first}");
    next["scope"]["account"] = json!("Alicia");
    let next: acquisition_search::Request = serde_json::from_value(next).unwrap();
    let token = next.token();
    let equals = format!("--request={path}");
    for args in [
        vec!["--json", "search", "--request", path],
        vec!["--json", "search", &equals],
        vec!["--json", "search", "--next", &token],
    ] {
        let out = acq(&base, &args);
        assert!(!out.status.success(), "{args:?}");
        let doc = sole_json(&out);
        assert_eq!(doc["kind"], "unknown_account", "{args:?}: {doc}");
        let offers = doc["offers"].as_array().unwrap();
        // the request as each name, then the accounts' list
        assert_eq!(offers.len(), 3, "{args:?}: {doc}");
        let request = &offers[0]["request"];
        assert_eq!(request["scope"]["account"], USER, "{args:?}: {doc}");
        assert!(request["scope"]["realm"].is_string(), "{args:?}: {doc}");
        let sent = base.join("offer.json");
        std::fs::write(&sent, request.to_string()).unwrap();
        let found = run_offered(
            &base,
            &format!("acq --json search --request {}", sent.display()),
        );
        assert_eq!(found["scope"]["account"]["name"], USER, "{args:?}: {found}");
    }
}

/// Bob's facts beside Alice's: pc Standard's tab `bt` with two items, so
/// both stores hold items and a request answered over either holds rows.
fn bob_holds_items(base: &Path) {
    let mock = base.join("mock");
    let at = harness::now();
    let mut store = FactsWriter::open(&account_path(&mock, "Bob#5678")).unwrap();
    store
        .record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-bob", "name": "Bob#5678" }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "bt", "name": "Bob's", "type": "PremiumStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    let item = |id: &str, x: i64| {
        json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb",
                "x": x, "y": 0, "stackSize": 5 })
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "bt".into(),
                sub: None,
            },
            &json!({}),
            200,
            &json!({ "stash": { "id": "bt", "name": "Bob's", "type": "PremiumStash",
                                "items": [ item("ib1", 0), item("ib2", 1) ] } }),
            at,
        )
        .unwrap();
}

/// A route read whole under a typo'd account is offered, as the MCP's
/// repeat offers it, as the envelope as read, the account inside it
/// alone changed, so replayed it still says the count it was printed
/// with; every offer, Alice's and Bob's, runs.
#[test]
fn a_route_offered_as_another_account_keeps_its_count_at_a_terminal() {
    let scratch = harness::scratch("price-repeat-route");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    bob_holds_items(&base);
    let route = json!({
        "request": { "scope": { "account": "Alicia", "realm": "pc" }, "query": { "text": "" } },
        "count": 12,
    });
    let file = base.join("route.json");
    std::fs::write(&file, route.to_string()).unwrap();
    let out = acq(
        &base,
        &["--json", "search", "--request", file.to_str().unwrap()],
    );
    let doc = sole_json(&out);
    assert_eq!(doc["kind"], "unknown_account", "{doc}");
    let offers = doc["offers"].as_array().unwrap();
    // the route as each name, then the accounts' list
    assert_eq!(offers.len(), 3, "{doc}");
    for (offer, name) in offers.iter().zip([USER, "Bob#5678"]) {
        // the route as the command ran it: its request read (defaults
        // said), its count kept, its account the name
        let sent = &offer["request"];
        assert_eq!(sent["count"], 12, "{doc}");
        assert_eq!(sent["request"]["scope"]["account"], name, "{doc}");
        assert_eq!(sent["request"]["scope"]["realm"], "pc", "{doc}");
        assert_eq!(sent["request"]["query"], route["request"]["query"], "{doc}");
        assert_eq!(
            offer["says"],
            format!("the same request as {name}"),
            "{doc}"
        );
        let sent = base.join("offer.json");
        std::fs::write(&sent, offer["request"].to_string()).unwrap();
        let found = run_offered(
            &base,
            &format!("acq --json search --request {}", sent.display()),
        );
        assert_eq!(found["scope"]["account"]["name"], name, "{found}");
        assert_eq!(found["before"]["count"], 12, "{found}");
    }
}

/// A continuation offered as another account that kept Alice's basis and place
/// would have Bob's offer refused as `basis_changed`. The repeat drops the
/// place and says it is the request from its start; with both stores holding
/// items every offer runs, each answering one row as its account.
#[test]
fn a_continuation_offered_as_another_account_restarts_at_a_terminal() {
    let scratch = harness::scratch("price-repeat-next");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    bob_holds_items(&base);
    let first = sole_json(&acq(
        &base,
        &[
            "--json",
            "--account",
            USER,
            "search",
            "--realm",
            "pc",
            "",
            "--limit",
            "1",
        ],
    ));
    let mut next = first["view"]["rows"]["next"]["request"].clone();
    assert!(next.is_object(), "no continuation: {first}");
    next["scope"]["account"] = json!("Alicia");
    let next: acquisition_search::Request = serde_json::from_value(next).unwrap();
    let token = next.token();
    let doc = sole_json(&acq(&base, &["--json", "search", "--next", &token]));
    assert_eq!(doc["kind"], "unknown_account", "{doc}");
    let offers = doc["offers"].as_array().unwrap();
    // the request from its start as each name, then the accounts' list
    assert_eq!(offers.len(), 3, "{doc}");
    for (offer, name) in offers.iter().zip([USER, "Bob#5678"]) {
        assert_eq!(
            offer["says"],
            format!("the same request from its start, as {name}"),
            "{doc}"
        );
        let request = &offer["request"];
        assert!(request.get("basis").is_none(), "{offer}");
        assert!(request["view"]["rows"].get("after").is_none(), "{offer}");
        let sent = base.join("offer.json");
        std::fs::write(&sent, request.to_string()).unwrap();
        let found = run_offered(
            &base,
            &format!("acq --json search --request {}", sent.display()),
        );
        assert_eq!(found["scope"]["account"]["name"], name, "{found}");
        assert_eq!(found["view"]["rows"]["returned"], 1, "{found}");
    }
}

/// The repeat of `--request` is never the envelope as read alone, which loses
/// what the command line added to it. The same request is the request as the
/// refused command would have run it: `--routes` stands in the offer, and the
/// replay prints its routes.
#[test]
fn a_request_offered_again_keeps_the_command_lines_routes() {
    let scratch = harness::scratch("price-repeat-routes");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    let route = json!({
        "request": { "scope": { "account": "Alicia", "realm": "pc" }, "query": { "text": "class:currency" } },
        "count": 12,
    });
    let file = base.join("route.json");
    std::fs::write(&file, route.to_string()).unwrap();
    let doc = sole_json(&acq(
        &base,
        &[
            "--json",
            "search",
            "--request",
            file.to_str().unwrap(),
            "--routes",
        ],
    ));
    assert_eq!(doc["kind"], "unknown_account", "{doc}");
    let offer = &doc["offers"][0];
    assert_eq!(offer["request"]["count"], 12, "{offer}");
    assert_eq!(
        offer["request"]["request"]["view"]["routes"], true,
        "{offer}"
    );
    let sent = base.join("offer.json");
    std::fs::write(&sent, offer["request"].to_string()).unwrap();
    let found = run_offered(
        &base,
        &format!("acq --json search --request {}", sent.display()),
    );
    assert_eq!(found["before"]["count"], 12, "{found}");
    // the counts carry their routes as the same request run with
    // `--routes` does, and not as it does without
    let alice = base.join("alice.json");
    let mut as_alice = route.clone();
    as_alice["request"]["scope"]["account"] = json!(USER);
    std::fs::write(&alice, as_alice.to_string()).unwrap();
    let alice = alice.to_str().unwrap();
    let routed = sole_json(&acq(
        &base,
        &["--json", "search", "--request", alice, "--routes"],
    ));
    let bare = sole_json(&acq(&base, &["--json", "search", "--request", alice]));
    assert_ne!(routed["terms"], bare["terms"], "--routes adds nothing here");
    assert_eq!(found["terms"], routed["terms"], "{found}");
}

/// Places held in more than one way, added to [`world`]: `tab/pc/tw`
/// held live in Standard and in Big, each holding one item; `character/ch2`, a
/// poe2 character in Standard wearing one; `character/ch3`, a pc character the
/// listing gave no league, wearing one. Recorded at the seed's time.
fn held_elsewhere(mock: &Path) {
    let at = harness::now();
    let mut store = FactsWriter::open(&account_path(mock, USER)).unwrap();
    let mut record = |ep: Endpoint, params: Value, body: Value| {
        store.record(&ep, &params, 200, &body, at).unwrap();
    };
    let orb = |id: &str| json!({ "id": id, "name": "", "typeLine": "Chaos Orb", "baseType": "Chaos Orb", "x": 0, "y": 0 });
    for league in ["Standard", "Big"] {
        let stashes = if league == "Standard" {
            json!([
                { "id": "f1", "name": "Sale", "type": "Folder", "index": 0,
                  "children": [ { "id": "c1", "name": "~price 3 chaos", "type": "PremiumStash", "index": 1, "metadata": { "public": true } } ] },
                { "id": "m1", "name": "Maps", "type": "MapStash", "index": 2 },
                { "id": "tw", "name": "Twice", "type": "PremiumStash", "index": 3 } ])
        } else {
            json!([ { "id": "tw", "name": "Twice", "type": "PremiumStash", "index": 0 } ])
        };
        record(
            Endpoint::Stashes {
                realm: "pc".into(),
                league: league.into(),
            },
            json!({ "league": league }),
            json!({ "stashes": stashes }),
        );
        record(
            Endpoint::Stash {
                realm: "pc".into(),
                league: league.into(),
                id: "tw".into(),
                sub: None,
            },
            json!({}),
            json!({ "stash": { "id": "tw", "name": "Twice", "type": "PremiumStash",
                                "items": [ orb(&format!("i-tw-{league}")) ] } }),
        );
    }
    record(
        Endpoint::Characters { realm: "pc".into() },
        json!({ "realm": "pc" }),
        json!({ "characters": [ { "id": "ch1", "name": "Exile", "league": "Standard" },
                                 { "id": "ch3", "name": "Wanderer" } ] }),
    );
    record(
        Endpoint::Character {
            realm: "pc".into(),
            name: "Wanderer".into(),
        },
        json!({ "realm": "pc", "name": "Wanderer" }),
        json!({ "character": { "id": "ch3", "name": "Wanderer",
                                "equipment": [ orb("i-wanderer") ], "inventory": [] } }),
    );
    record(
        Endpoint::Characters {
            realm: "poe2".into(),
        },
        json!({ "realm": "poe2" }),
        json!({ "characters": [ { "id": "ch2", "name": "Mage", "league": "Standard" } ] }),
    );
    record(
        Endpoint::Character {
            realm: "poe2".into(),
            name: "Mage".into(),
        },
        json!({ "realm": "poe2", "name": "Mage" }),
        json!({ "character": { "id": "ch2", "name": "Mage", "league": "Standard",
                                "equipment": [ orb("i-mage") ], "inventory": [] } }),
    );
}

/// A receipt's counts never fail the write, and the receipt never guesses the
/// scope its follow-up read needs. Every read it offers is the bare `price
/// show` of the target, which reads where the facts hold it when it runs.
///
/// - A tab held in two leagues: the set and the clear stand whole, their
///   `counts_unavailable` names why and offers the bare read, which
///   refuses with one command per place, each running as printed; the
///   text's `next:` read is the same command.
/// - A poe2 character wearing one item: its set and clear count it. A pc
///   character the listing gave no league is held in each league pc
///   holds, two, so its set is the tab's case.
/// - Recovery: a clear while the facts cannot be read offers
///   the bare read; run once the facts are back, it counts the poe2
///   character's item, and refuses the tab per place as above.
#[test]
fn a_receipts_read_is_the_bare_price_show_and_runs_after_recovery() {
    let scratch = harness::scratch("price-receipt-reads");
    let base = scratch.0.clone();
    let mock = written(&base);
    held_elsewhere(&mock);
    let write = |args: &[&str]| -> Value {
        let mut args = args.to_vec();
        args.push("--json");
        let out = acq(&base, &args);
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        sole_json(&out)
    };
    // the receipt's one read, bare: no realm, no league
    let read_of = |doc: &Value| -> String {
        let reads = doc["counts_unavailable"]["reads"]
            .as_array()
            .unwrap_or_else(|| panic!("{doc}"));
        assert_eq!(reads.len(), 1, "{doc}");
        let line = harness::offered_line(&reads[0]);
        assert!(
            !line.contains("--league") && !line.contains("--realm"),
            "{line}"
        );
        line
    };
    // a read run as printed: the counts, or the per-place refusal whose
    // every command runs as printed and counts its place's item
    let counted_through = |line: &str| -> usize {
        let words = shell_words(&format!("{line} --json"));
        let args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
        let doc = sole_json(&acq(&base, &args));
        match doc["kind"].as_str() {
            Some("several_places") => {
                let offers = doc["offers"].as_array().unwrap();
                for offer in offers {
                    let read =
                        run_offered(&base, &format!("{} --json", harness::offered_line(offer)));
                    assert_eq!(read["items_here_counts"]["total"], json!(1), "{read}");
                }
                offers.len()
            }
            _ => {
                assert_eq!(doc["items_here_counts"]["total"], json!(1), "{line}: {doc}");
                1
            }
        }
    };

    let set = write(&["price", "set", "tab/pc/tw", "exact", "4", "chaos"]);
    assert!(
        set["counts_unavailable"]["why"]
            .as_str()
            .is_some_and(|w| w == "tab/pc/tw is held in several places (pc Big, pc Standard)"),
        "{set}"
    );
    assert_eq!(counted_through(&read_of(&set)), 2);
    let cleared = write(&["price", "clear", "tab/pc/tw", "--if-revision", "1"]);
    assert_eq!(cleared["prior"]["revision"], json!(1), "{cleared}");
    assert!(cleared["undo"].is_object(), "{cleared}");
    assert_eq!(counted_through(&read_of(&cleared)), 2);
    // the text: the not-counted line and the `next:` read, the same bare
    // command, each running to the per-place refusal
    let mut t = Transcript::offline(&base);
    let out = t.run(
        &[
            "price",
            "set",
            "tab/pc/tw",
            "exact",
            "4",
            "chaos",
            "--if-revision",
            "0",
        ],
        &["items here: not counted: tab/pc/tw is held in several places (pc Big, pc Standard); "],
    );
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let shows: Vec<&str> = said
        .split('`')
        .filter(|c| c.starts_with("acq price show"))
        .collect();
    assert_eq!(shows.len(), 2, "{said}");
    for show in shows {
        assert_eq!(counted_through(show), 2, "{show}");
    }
    golden(file!(), "a_receipt_uncounted", &t);

    // one place: the counts, in the facts' realm (poe2)
    let target = "character/ch2";
    let set = write(&["price", "set", target, "exact", "1", "chaos"]);
    assert_eq!(set["items_here_counts"]["total"], json!(1), "{set}");
    let cleared = write(&["price", "clear", target, "--if-revision", "1"]);
    assert_eq!(cleared["items_here_counts"]["total"], json!(1), "{cleared}");
    // a character with no league is in both its realm holds, as the tab is
    let set = write(&["price", "set", "character/ch3", "exact", "1", "chaos"]);
    assert_eq!(counted_through(&read_of(&set)), 2);

    // recovery: clears while the facts cannot be read, their reads run
    // once the facts are back
    // over the clears above: a create for the character (its row at the
    // clear's revision 2), a replace of the tab's (3, the text's create)
    write(&[
        "price",
        "set",
        "character/ch2",
        "exact",
        "1",
        "chaos",
        "--if-revision",
        "0",
    ]);
    write(&[
        "price",
        "set",
        "tab/pc/tw",
        "exact",
        "5",
        "chaos",
        "--if-revision",
        "3",
    ]);
    let facts = account_path(&mock, USER);
    let aside = facts.with_extension("aside");
    std::fs::rename(&facts, &aside).unwrap();
    std::fs::write(&facts, "not a database").unwrap();
    let mut reads = Vec::new();
    for (target, at) in [("character/ch2", "3"), ("tab/pc/tw", "4")] {
        let cleared = write(&["price", "clear", target, "--if-revision", at]);
        assert!(
            cleared["counts_unavailable"]["why"]
                .as_str()
                .is_some_and(|w| w.starts_with("the facts could not be read")),
            "{cleared}"
        );
        reads.push(read_of(&cleared));
    }
    std::fs::rename(&aside, &facts).unwrap();
    assert_eq!(counted_through(&reads[0]), 1);
    assert_eq!(counted_through(&reads[1]), 2);
}

/// The rule beneath the receipts' reads: `price show <target>` with neither
/// `--realm` nor `--league` reads where the facts hold the target live, by the
/// one reader the receipts count with. Held in one place it answers there: a
/// poe2 character in poe2. Held in several, as a pc character the listing
/// gave no league is in every league pc holds (C236), it refuses with one
/// command per place, each running as printed. Named, a scope reads as
/// named.
#[test]
fn a_bare_price_show_reads_where_the_facts_hold_its_target() {
    let scratch = harness::scratch("price-show-bare");
    let base = scratch.0.clone();
    held_elsewhere(&written(&base));
    let shown = |target: &str| sole_json(&acq(&base, &["price", "show", target, "--json"]));
    let poe2 = shown("character/ch2");
    assert_eq!(
        (&poe2["realm"], &poe2["league"]),
        (&json!("poe2"), &json!("Standard")),
        "{poe2}"
    );
    assert_eq!(poe2["items_here_counts"]["total"], json!(1), "{poe2}");
    // held in two leagues: one command per place, each run as printed
    for target in ["tab/pc/tw", "character/ch3"] {
        let refused = shown(target);
        assert_eq!(refused["kind"], json!("several_places"), "{refused}");
        let offers = refused["offers"]
            .as_array()
            .unwrap_or_else(|| panic!("{refused}"));
        assert_eq!(offers.len(), 2, "{refused}");
        for (offer, league) in offers.iter().zip(["Big", "Standard"]) {
            let line = harness::offered_line(offer);
            let read = run_offered(&base, &format!("{line} --json"));
            assert_eq!(read["league"], league, "{line}: {read}");
            assert_eq!(read["items_here_counts"]["total"], json!(1), "{read}");
        }
    }
    // a scope named reads as before
    let named = sole_json(&acq(
        &base,
        &["price", "show", "tab/pc/tw", "--league", "Big", "--json"],
    ));
    assert_eq!(named["league"], json!("Big"), "{named}");
}

/// The receipt shape: every write's `--json` receipt carries `revision`,
/// the one the next write names — a clear's its tombstone's, from the
/// delete itself — and `undo`, the command line that puts `prior` back,
/// which runs as printed with two accounts known: a create's the clear
/// naming the revision written, a clear's a create naming none, a
/// replace's the prior's value naming the revision written. Where nothing
/// puts the prior back (a currency since retired) `no_undo` says why and
/// `undo` is absent: one of the two on every receipt, never both.
#[test]
fn every_json_receipts_undo_runs_as_printed_and_its_revision_is_the_next_writes() {
    let scratch = harness::scratch("price-receipts");
    let base = scratch.0.clone();
    two_accounts_and_xbox(&base);
    let write = |args: &[&str]| -> Value {
        let mut args = args.to_vec();
        args.extend(["--account", USER, "--json"]);
        let out = acq(&base, &args);
        assert!(out.status.success(), "{args:?}: {}", stderr(&out));
        let doc = sole_json(&out);
        assert!(
            doc.get("undo").is_some() != doc.get("no_undo").is_some(),
            "undo or no_undo, one of them: {doc}"
        );
        doc
    };
    let undone = |doc: &Value| -> Value {
        let undo = &doc["undo"];
        assert_eq!(undo.get("tool"), None, "a terminal names no tool: {doc}");
        let line = harness::offered_line(undo);
        assert!(line.contains("--account 'Alice#1234'"), "{line}");
        // run as printed, `--json` added as a refusal's offers are run
        // (the text receipt's line is run bare by `seat_faults.rs`)
        let back = run_offered(&base, &format!("{line} --json"));
        assert!(
            back.get("undo").is_some() != back.get("no_undo").is_some(),
            "{back}"
        );
        back
    };
    let manual = || -> Value {
        run_offered(
            &base,
            "acq price show --account 'Alice#1234' item/i-map --json",
        )["listing"]["manual"]
            .clone()
    };
    let at = |doc: &Value| doc["revision"].as_i64().unwrap_or_else(|| panic!("{doc}"));

    // A create: its revision is the row's, its undo the clear naming it.
    let created = write(&["price", "set", "item/i-map", "exact", "12.5", "chaos"]);
    assert_eq!(created["revision"], created["written"]["revision"]);
    assert_eq!(
        created["undo"]["request"],
        json!(format!(
            "acq price clear --account 'Alice#1234' item/i-map --if-revision {}",
            at(&created)
        ))
    );
    // The clear the undo ran: written null, its revision the tombstone's.
    let cleared = undone(&created);
    assert_eq!(manual(), Value::Null);
    assert_eq!(
        (&cleared["written"], at(&cleared)),
        (&Value::Null, at(&created) + 1)
    );
    assert_eq!(cleared["prior"].clone(), created["written"].clone());
    // Its undo is a create, revision 0 at a terminal, which says so, and
    // lands at the revision after the tombstone's.
    let line = cleared["undo"]["request"].as_str().unwrap();
    assert!(line.ends_with("--if-revision 0"), "{line}");
    assert!(
        cleared["undo"]["says"]
            .as_str()
            .is_some_and(|s| s.contains("a create, which lands only where no price stands")),
        "{cleared}"
    );
    let recreated = undone(&cleared);
    assert_eq!(
        (&recreated["prior"], at(&recreated)),
        (&Value::Null, at(&cleared) + 1)
    );
    assert_eq!(manual()["value"], created["written"]["value"]);

    // A replace naming the receipt's revision: its undo puts the prior
    // back over the revision it wrote.
    let rev = at(&recreated).to_string();
    let replaced = write(&[
        "price",
        "set",
        "item/i-map",
        "b/o",
        "1/5",
        "divine",
        "--if-revision",
        &rev,
    ]);
    assert_eq!(replaced["prior"].clone(), recreated["written"].clone());
    let restored = undone(&replaced);
    assert_eq!(restored["prior"].clone(), replaced["written"].clone());
    assert_eq!(manual()["value"], created["written"]["value"]);
    assert_eq!(manual()["revision"], json!(at(&restored)));
    // beside a replace's undo, the clear of the row at the revision it wrote; a
    // create's undo is that clear, and it offers none beside it
    assert_eq!(created.get("clear"), None, "{created}");
    assert_eq!(cleared.get("clear"), None, "{cleared}");
    assert_eq!(
        replaced["clear"]["request"],
        json!(format!(
            "acq price clear --account 'Alice#1234' item/i-map --if-revision {}",
            at(&replaced)
        ))
    );
    assert_eq!(
        replaced["clear"]["says"],
        json!("clears it: no price by hand")
    );

    // C156: the undo's words run with no shell from the same state put back the
    // same row as its printed line did. The same replace again, its undo by
    // `argv`: the prior value back, at the revision the receipt named plus one,
    // as the line's run above.
    let rev = at(&restored).to_string();
    let again = write(&[
        "price",
        "set",
        "item/i-map",
        "b/o",
        "1/5",
        "divine",
        "--if-revision",
        &rev,
    ]);
    harness::offered_line(&again["undo"]);
    // the clear beside it, run as printed: no row is left
    let line = harness::offered_line(&again["clear"]);
    let gone = run_offered(&base, &format!("{line} --json"));
    assert_eq!(gone["written"], Value::Null, "{gone}");
    assert_eq!(manual(), Value::Null);
    // the price set again, then the same replace, for the words below
    let again = write(&[
        "price",
        "set",
        "item/i-map",
        "exact",
        "12.5",
        "chaos",
        "--if-revision",
        "0",
    ]);
    let again = write(&[
        "price",
        "set",
        "item/i-map",
        "b/o",
        "1/5",
        "divine",
        "--if-revision",
        &at(&again).to_string(),
    ]);
    let by_words = harness::run_argv(&base, &again["undo"], &["--json"]);
    assert_eq!(by_words["prior"].clone(), again["written"].clone());
    assert_eq!(by_words["revision"], json!(at(&again) + 1), "{by_words}");
    assert_eq!(manual()["value"], created["written"]["value"]);
    assert_eq!(manual()["revision"], json!(at(&by_words)));

    // A prior naming a retired currency: nothing puts it back, and why.
    Annotations::open_for(&base.join("mock"), UUID)
        .unwrap()
        .put::<LegacyBuyout>(
            "item",
            "i-plain",
            &json!({ "version": 1, "type": "exact", "amount": "3", "currency": "chisel" }),
            Some(1),
            &Provenance::via("old-build"),
        )
        .unwrap();
    let over = write(&["price", "set", "item/i-plain", "skip", "--if-revision", "2"]);
    assert_eq!(over.get("undo"), None, "{over}");
    assert!(
        over["no_undo"].as_str().is_some_and(
            |s| s.starts_with("the prior cannot be put back: ") && s.contains("retired")
        ),
        "{over}"
    );
}

/// Another process holding the account's annotation file past the
/// wait (`ACQ_ANNOTATION_WAIT=0`, the expiry forced) reaches a user of
/// `price set` and of `policy set` in the store's one rule (C116, C143):
/// the file named by what it keeps, never by the store's name, that
/// nothing was written, and what to do next. The words are the golden's;
/// `--json` carries them under the kind `store`.
#[test]
fn a_busy_intent_file_is_said_as_the_user_knows_it_and_says_run_again() {
    let scratch = harness::scratch("price-busy");
    let base = scratch.0.clone();
    let mock = written(&base);
    let holder =
        rusqlite::Connection::open(acquisition_store::annotations_path(&mock, UUID)).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE").unwrap();
    let policy = r#"{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","max_age_seconds":3600}}}}}"#;
    let mut t = Transcript::offline(&base).knob("ACQ_ANNOTATION_WAIT", Some("0"));
    let facts = [
        "the file that keeps what you set by hand",
        "is busy: another process held it past 0 s, and nothing was written",
        "run the command again",
    ];
    for args in [
        &["price", "set", "item/i-map", "exact", "2", "divine"][..],
        &["policy", "set", policy],
    ] {
        let out = t.run(args, &facts);
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        let said = stderr(&out);
        assert!(!said.contains("annotation"), "{said}");
        let json = [args, &["--json"]].concat();
        let doc = sole_json(
            &harness::offline_command(&base, &json)
                .env("ACQ_ANNOTATION_WAIT", "0")
                .output()
                .unwrap(),
        );
        assert_eq!(doc["kind"], "store", "{doc}");
        assert_eq!(
            format!("Error: {}\n", doc["error"].as_str().unwrap_or_default()),
            said,
            "the text and the JSON say one sentence"
        );
    }
    holder.execute_batch("ROLLBACK").unwrap();
    drop(holder);
    // a file that is no database at all is said the same way, by what it
    // keeps, with the step after a retry
    std::fs::write(
        acquisition_store::annotations_path(&mock, UUID),
        "not a database",
    )
    .unwrap();
    let out = t.run(
        &["price", "set", "item/i-map", "exact", "2", "divine"],
        &[
            "the file that keeps what you set by hand",
            "could not be read or written",
            "run the command again, and if it fails the same way, keep the file as it is and report it",
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(!stderr(&out).contains("annotation"), "{}", stderr(&out));
    golden(file!(), "a_busy_intent_file", &t);
}
