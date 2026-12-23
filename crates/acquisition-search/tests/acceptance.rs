//! What the acceptance set (`search/DIGEST.md`, "The acceptance set") says
//! that a row cannot: a property of every id, and two answers compared
//! whole. Its questions are the rows of `tests/cases/acceptance.cases`
//! (`cases.rs`), over the same worlds.

use crate::cases::Held;
use crate::common::*;
use serde_json::json;

/// AQ4: every id an answer printed is accepted back (S198), by `id:` and
/// by `show`.
#[test]
fn aq4_every_printed_id_is_accepted_back() {
    let s = Held::of("acceptance").store;
    let corpus = load(&s, Some("pc"));
    let a = as_json(&ask(&corpus, "").unwrap());
    assert_eq!(a["total"]["matched"], 12);
    for id in ids(&a) {
        let found = as_json(&ask(&corpus, &format!("id:{id}")).unwrap());
        assert_eq!(ids(&found), [id.as_str()]);
        let shown = json!(show(&s, &id, false).unwrap());
        assert_eq!(shown["item"]["facts"]["id"], id);
    }
}

/// OQ5 (C106): spelled by category, the answer's total is the class
/// spelling's whole, but for the route's own text. What each finds is its
/// row's.
#[test]
fn oq5_the_category_spellings_total_is_the_class_spellings_whole() {
    let s = Held::of("leveling").store;
    let corpus = load(&s, Some("pc"));
    let total = |wearable: &str| {
        let query = format!(
            "({wearable}) (reqlevel=..30 or -has:reqlevel) \
             (line(template:resistance) or line(template:life) or line(template:damage))"
        );
        let mut total = as_json(&ask(&corpus, &query).unwrap())["total"].clone();
        let text = total["undecided"]["request"]["query"]["text"].take();
        assert!(text.is_string(), "{total}");
        total
    };
    assert_eq!(
        total("category=armour or category=accessory"),
        total("class:boots or class:gloves or class:helmet or class:ring")
    );
}
