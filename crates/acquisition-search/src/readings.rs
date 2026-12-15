//! What an ask makes of a value, found once (`roadmap/briefs/layout-5.md`).
//!
//! The corpus holds each distinct value once and an item names it by
//! its number (`corpus::form`), so what a term makes of a value alone
//! can be found the first time an item of the ask has it and read by the
//! number after. Which readings are found so is the record's
//! (`audits/corpus-layout-2026-12/reports/evaluation.md`).
//!
//! - **One evaluator.** A reading is asked where the evaluation asks
//!   the value, by the function it always asked; what is the item's is
//!   decided above it as before. Nothing chooses a path by the query's
//!   shape.
//! - **A reading dies with its ask** (C48, there is no cached search
//!   service): it is held by one worker of one evaluation, and no
//!   corpus, holder or process keeps one.
//! - **Afresh is the other answer.** Read afresh, every value is asked
//!   again wherever an item has it, as before this module: the answer
//!   the tests hold the crate's own to, whole (`answer::answer_afresh`,
//!   for the tests and the measurement alone).

use std::borrow::{Borrow, Cow};
use std::collections::HashMap;
use std::marker::PhantomData;

use crate::bind::TextTest;
use crate::corpus::{Fx, LineRef, Shown};
use crate::eval::Added;
use crate::group::{Group, LowerBound, Truth};
use crate::pseudo::RowRead;
use crate::totals::Total;

/// How an ask reads what a term makes of a value (the module doc).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reading {
    /// Found the first time an item asks, and read by number after: the
    /// crate's own.
    Once,
    /// Asked again wherever an item has the value.
    Afresh,
}

/// What one worker of an ask has found (the module doc), each reading by
/// who reads it and the value's number. Every reader is borrowed for
/// `'q`, so each outlives the readings and none is a temporary ([`who`]).
pub(crate) struct Readings<'q> {
    reading: Reading,
    /// What a line adds to a total, by the total and the line
    /// (`pseudo::line_in_total`).
    totals: Found<[(usize, RowRead)]>,
    /// Whether a pattern holds on a displayed string, by the pattern and
    /// the string (`corpus::Shown`).
    patterns: Found<bool>,
    /// What a group's whole and its selector make of a line, by the group
    /// and the line (`group::Asked::of`).
    lines: Found<OnLine>,
    /// What a line adds to a group's lower bound on its selector's slot,
    /// by the bound and the line (`eval::together`).
    together: Found<Added>,
    /// What each row of a total reads of one item, lent to each item in
    /// turn (`pseudo::total_of`).
    rows: Vec<RowRead>,
    readers: PhantomData<&'q ()>,
}

/// One kind of reading, found: by who reads (the module doc, [`who`]) and
/// the value's number.
type Found<V> = HashMap<(usize, u64), <V as ToOwned>::Owned, Fx>;

impl<'q> Readings<'q> {
    pub(crate) fn new(reading: Reading) -> Readings<'q> {
        Readings {
            reading,
            totals: HashMap::default(),
            patterns: HashMap::default(),
            lines: HashMap::default(),
            together: HashMap::default(),
            rows: Vec::new(),
            readers: PhantomData,
        }
    }

    /// For a reader outside an answer's scan (what a row shows, why an
    /// item is undecided, a count's bucket), which asks of an item or a
    /// few: each value read afresh, and nothing held.
    pub(crate) fn afresh() -> Readings<'q> {
        Readings::new(Reading::Afresh)
    }

    /// What `line` adds to `total`, each row's part (`pseudo.rs`), found
    /// by `read` once.
    pub(crate) fn total_line(
        &mut self,
        total: &'q Total,
        line: LineRef<'_>,
        read: impl FnOnce() -> Vec<(usize, RowRead)>,
    ) -> Cow<'_, [(usize, RowRead)]> {
        found(
            self.reading,
            &mut self.totals,
            (who(total), u64::from(line.number())),
            read,
        )
    }

    /// What `group` makes of `line`, found once.
    pub(crate) fn line(&mut self, group: &'q Group, line: LineRef<'_>) -> OnLine {
        *found(
            self.reading,
            &mut self.lines,
            (who(group), u64::from(line.number())),
            || OnLine {
                whole: group.whole.of(line),
                selector: group.selector.of(line),
            },
        )
    }

    /// The buffer of what each row of a total reads of an item: empty.
    pub(crate) fn rows(&mut self) -> Vec<RowRead> {
        std::mem::take(&mut self.rows)
    }

    /// The buffer [`Readings::rows`] lent, cleared for the next item.
    pub(crate) fn rows_back(&mut self, mut rows: Vec<RowRead>) {
        rows.clear();
        self.rows = rows;
    }

    /// What `line` adds toward `lower`, found by `read` once.
    pub(crate) fn together(
        &mut self,
        lower: &'q LowerBound,
        line: LineRef<'_>,
        read: impl FnOnce() -> Added,
    ) -> Added {
        *found(
            self.reading,
            &mut self.together,
            (who(lower), u64::from(line.number())),
            read,
        )
    }

    /// Whether `test` holds on a row of `shown`, found once.
    pub(crate) fn pattern(&mut self, test: &'q TextTest, shown: Shown<'_>) -> bool {
        *found(
            self.reading,
            &mut self.patterns,
            (who(test), shown.key),
            || shown.rows().any(|row| test.holds(row)),
        )
    }
}

/// What a group makes of a line: its whole, and its selector.
#[derive(Debug, Clone, Copy)]
pub(crate) struct OnLine {
    pub(crate) whole: Truth,
    pub(crate) selector: Truth,
}

/// Who reads a value: a part of the ask's bound query, or of a shipped
/// table it names, by its address. A reader is borrowed for the readings'
/// `'q`, which they cannot outlive, so every reader they key is alive
/// while any is read, and two live readers of one kind have two
/// addresses: none is zero-sized (refused here at compile time), and
/// each kind is held by its own map, so a reader and its first field
/// never share one.
fn who<T>(reader: &T) -> usize {
    const { assert!(size_of::<T>() != 0, "a reader has an address of its own") };
    std::ptr::from_ref(reader).addr()
}

/// The reading of `key` in `found`, made by `read` the first time it is
/// asked; made again each time, and kept nowhere, read afresh.
fn found<'f, V: ?Sized + ToOwned>(
    reading: Reading,
    found: &'f mut Found<V>,
    key: (usize, u64),
    read: impl FnOnce() -> V::Owned,
) -> Cow<'f, V> {
    match reading {
        Reading::Once => Cow::Borrowed(Borrow::borrow(&*found.entry(key).or_insert_with(read))),
        Reading::Afresh => Cow::Owned(read()),
    }
}
