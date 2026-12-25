//! C53 — the read economy's bound, held once: how many like entities a
//! list in an answer holds when the request names no number, and the one
//! arithmetic every maker applies to it.
//!
//! It lives here because the store is the one crate every maker links
//! (C1: the search links the store and the planner, the planner the
//! protocol crate and the store, the verbs all of them). The store itself
//! cuts nothing with it: a store read returns what its caller asked for,
//! and the maker that answers a frontend bounds the list it answers.

/// C53 — how many like entities a list holds by default, on every
/// surface: the rows a search returns where no limit is given, the tabs
/// `tabs` lists, and every other list an answer carries beside its
/// counts. A request's `limit` names more or fewer, its `expand` the
/// whole.
pub const LISTED: usize = 10;

/// C53 — how many rows a search answer holds when its rows carry the item
/// whole (`fields: ["item"]`), whatever its `limit` names: the rest are its
/// continuation, and the answer says the limit it applied (C53). A
/// count, never a byte measure: 200 rows are 0.57 MB of compact JSON as
/// measured (`search/MEASUREMENTS.md`, M9); a smaller limit stands as
/// asked, and an item is never cut.
pub const ITEM_ROWS: usize = 200;

/// C53 — a list cut to what the request asked: the whole where `expand`
/// is asked (whatever `limit` says), else the first `limit` rows, else
/// the first [`LISTED`]. Returns the rows kept, in the order given, and
/// how many it left out. The caller orders the list first: the cut keeps
/// its head.
pub fn bounded<T>(mut rows: Vec<T>, limit: Option<usize>, expand: bool) -> (Vec<T>, usize) {
    if expand {
        return (rows, 0);
    }
    let keep = limit.unwrap_or(LISTED);
    let left_out = rows.len().saturating_sub(keep);
    rows.truncate(keep);
    (rows, left_out)
}

/// C53 — names in a sentence: the first [`LISTED`], the rest counted.
pub fn named(names: Vec<String>) -> String {
    let (shown, left_out) = bounded(names, None, false);
    match left_out {
        0 => shown.join(", "),
        n => format!("{}, and {n} more", shown.join(", ")),
    }
}

#[cfg(test)]
#[path = "../unit/tests/bound.rs"]
mod tests;
