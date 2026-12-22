//! The acceptance set's one property; its questions are rows of
//! `tests/cases/acceptance.cases` (`cases.rs`), over the same world.

use crate::cases::Held;
use crate::common::*;

/// AQ4: every id an answer printed is accepted back (S198) — by `id:` and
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
        assert_eq!(show(&s, &id, false).unwrap().item.facts.id, id);
    }
}
