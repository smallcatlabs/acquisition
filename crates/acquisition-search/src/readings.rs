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

/// How an ask reads what a term makes of a value (the module doc).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reading {
    /// Found the first time an item asks, and read by number after: the
    /// crate's own.
    Once,
    /// Asked again wherever an item has the value.
    Afresh,
}
