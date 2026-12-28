//! The query an item gives: what finds more like the one in hand, for a
//! person or an agent to edit and ask (#30). One maker, for `show`
//! ([`crate::show::Shown`]) and for the desktop window's card.
//!
//! # As built
//!
//! It is a tree of the language as it stands, printed by its one printer
//! ([`mod@crate::print`]), so its text parses to that tree (C104). Its terms,
//! joined by and, are the item's name where it is a unique, its base, and
//! one `line( … )` a line in the item's order: the line's template and
//! its source, with the line's own numbers as minimums, as the trade
//! site's button makes them.
//!
//! **Which number is bound** is the line's value's to say
//! (`show::line_value`), so the query compares what a trade filter on the
//! line's stat does: where that value reads one slot of the line, that
//! slot. Where it reads several, or the line has no value, each number of
//! the line has its own bound. A line with no number, or with one unread
//! and no value, is its template and its source.
//!
//! **Nothing else of the item enters**: its id, its place and its price
//! narrow to this item, and a flag, a socket or a property says nothing
//! of the lines a person looks for.
//!
//! **A term that does not hold of its own item is left out, and counted**
//! ([`Like::left_out`]). Whether it holds is asked of the evaluator, on
//! the item, each term alone, and no kind of term is known here to fail:
//! a query whose every term holds finds the item it was made from.

use crate::corpus::ItemRef;
use crate::derive::{Item, Line};
use crate::eval::{self, Truth};
use crate::group::line_at_least;
use crate::show::{line_value, slots_summed};
use crate::tree::{Node, Op, Value, arg_index, grouped};

/// An item's query (the module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Like {
    /// Its canonical text, one term at least.
    pub query: String,
    /// The terms left out, as the search does not match the item by them.
    pub left_out: usize,
}

/// The query of a held item, or none where no term of it holds.
pub fn like(held: ItemRef<'_>) -> Option<Like> {
    let made = terms(&held.document());
    let all = made.len();
    let kept: Vec<Node> = made.into_iter().filter(|term| holds(term, held)).collect();
    let left_out = all - kept.len();
    (!kept.is_empty()).then(|| Like {
        query: crate::print::print(&grouped(kept, Node::All)),
        left_out,
    })
}

/// Every term the item's facts make, in order, two equal ones once.
fn terms(item: &Item) -> Vec<Node> {
    let is = |field: &str, text: &Option<String>| {
        text.as_ref().map(|text| Node::Test {
            field: field.to_string(),
            op: Op::Eq,
            value: Value::Text(text.clone()),
        })
    };
    let unique = item
        .rarity
        .as_deref()
        .is_some_and(|rarity| rarity.eq_ignore_ascii_case("unique"));
    let name = if unique { is("name", &item.name) } else { None };
    let mut terms: Vec<Node> = Vec::new();
    for term in name
        .into_iter()
        .chain(is("base", &item.base))
        .chain(item.lines.iter().map(line_term))
    {
        if !terms.contains(&term) {
            terms.push(term);
        }
    }
    terms
}

/// One line's term: its template, its source and its minimums.
fn line_term(line: &Line) -> Node {
    line_at_least(&line.template, &line.source, minimums(line))
}

/// The slots a line's term bounds, each with the line's number there (the
/// module doc).
fn minimums(line: &Line) -> Vec<(String, f64)> {
    let slots = line.slots();
    if let Some(value) = line_value(line) {
        let mut read = slots_summed(&value).unwrap_or_default();
        read.dedup();
        if let [one] = read.as_slice() {
            return slots
                .iter()
                .filter_map(|(slot, n)| (slot == one).then_some((slot.clone(), (*n)?)))
                .collect();
        }
    }
    slots
        .into_iter()
        .filter(|(slot, _)| arg_index(slot).is_some())
        .map(|(slot, n)| Some((slot, n?)))
        .collect::<Option<_>>()
        .unwrap_or_default()
}

/// Whether the search takes the term and finds it true of the item.
fn holds(term: &Node, held: ItemRef<'_>) -> bool {
    let Ok(query) = crate::bind::bind(term) else {
        return false;
    };
    let mut outcomes = Vec::new();
    eval::asked(
        &query.terms,
        held,
        &mut crate::readings::Readings::afresh(),
        &mut outcomes,
    );
    eval::truth(&query.bound, &outcomes) == Truth::True
}
