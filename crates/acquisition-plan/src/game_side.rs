//! The game side of a listing (C69): what an item's `note` or a tab's
//! name says, read as one pure function. Nothing here reads a
//! store; the listing state (`listing.rs`) calls [`read`]
//! once per note and once per tab name and keeps the raw text beside
//! the result.
//!
//! # Rulings held here
//!
//! - **C69** (a listing's two sides): [`read`] is the game side — a price
//!   (exact or negotiable; a ratio too, T2) or `skip` (T10); free text, an
//!   empty amount or an unknown word has no effect, and a ratio in a tab
//!   name is no price (T11, T16, T18, T19).
//!
//! # As built
//!
//! **The grammar is the game's** (T10). `~price <amount> <word>` is
//! [`GamePrice::Exact`], `~b/o <amount> <word>` is
//! [`GamePrice::Negotiable`], `~skip` is [`GamePrice::Skip`]. The amount
//! is [`Amount`]'s grammar; the word is any the currency table resolves
//! (C68), and the price carries the row's **tag**, so `~price 5 exa` and
//! `~price 5 exalted` are one price. A retired word still reads: the
//! consumer decides what that means.
//!
//! Text with no leading `~` is [`GamePrice::None`]. A `~` text outside the
//! grammar is [`GamePrice::Invalid`] naming why: an empty amount (what the
//! game's dialog leaves after an invalid entry, T10), an amount refused, a
//! word the table does not know (the indexer's looser matching, T16, is not
//! modelled; an alias row is the fix), a prefix the game does not write
//! (`~c/o`, `~gb/o`). A misread is one more fixture line
//! (`reference/price-notes-2026-09-04.txt`), never a special case.
//!
//! Text after the word is tolerated, not read: a tab's `(Remove-only)`
//! (T11), what a person typed after a note's price (T17). Trailing
//! whitespace is trimmed (the game writes `~skip `); leading is not.
//!
//! **The two sources differ in one rule** ([`Source`]): a ratio is a
//! price in a note (T2) and invalid in a tab name (T11).
//!
//! Whether a reading has any effect is the consumer's rule (the listing
//! state, the render's policy table, [`crate::site`]), which cites
//! [`NOTE_PARSER_VERSION`] beside it (C74).

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::currency::CurrencyTable;
use crate::price::{Amount, Price};

/// The version of this grammar, cited by every result that carries a
/// game-side reading (C69). Bumped when a reading of the same text
/// changes.
pub const NOTE_PARSER_VERSION: u32 = 2;

/// Where a text came from; the two sources read under one differing rule
/// (module doc, "The two sources differ in one rule").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// An item's `note`, as the API returns it.
    Note,
    /// A stash tab's `name`.
    TabName,
}

/// What a note or a tab name says about a price: C69's four outcomes,
/// the price split by its prefix.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GamePrice {
    /// `~price <amount> <word>`.
    Exact(Price),
    /// `~b/o <amount> <word>`.
    Negotiable(Price),
    /// `~skip`: the dialog's "Do not index" (T10).
    Skip,
    /// A `~` text that is not the grammar; `why` names the reason.
    Invalid { why: String },
    /// Not a price note: no leading `~`.
    #[default]
    None,
}

impl GamePrice {
    /// The price, for the two outcomes that carry one.
    pub fn price(&self) -> Option<&Price> {
        match self {
            GamePrice::Exact(p) | GamePrice::Negotiable(p) => Some(p),
            GamePrice::Skip | GamePrice::Invalid { .. } | GamePrice::None => None,
        }
    }

    /// The outcome word: `exact`, `negotiable`, `skip`, `invalid`, `none`.
    pub fn kind(&self) -> &'static str {
        match self {
            GamePrice::Exact(_) => "exact",
            GamePrice::Negotiable(_) => "negotiable",
            GamePrice::Skip => "skip",
            GamePrice::Invalid { .. } => "invalid",
            GamePrice::None => "none",
        }
    }
}

impl fmt::Display for GamePrice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GamePrice::Exact(p) => write!(f, "{p}"),
            GamePrice::Negotiable(p) => write!(f, "{p} b/o"),
            GamePrice::Skip => write!(f, "skip"),
            GamePrice::Invalid { why } => write!(f, "invalid: {why}"),
            GamePrice::None => write!(f, "none"),
        }
    }
}

/// The prefixes the game writes (T10), with the outcome each opens.
const EXACT: &str = "~price";
const NEGOTIABLE: &str = "~b/o";
const SKIP: &str = "~skip";

/// The grammar: a price and whether it is negotiable, or the outcome of a
/// text that names none — not a price note, `skip`, or invalid naming why.
fn parse(source: Source, text: &str, table: &CurrencyTable) -> Result<(bool, Price), GamePrice> {
    let text = text.trim_end();
    if !text.starts_with('~') {
        return Err(GamePrice::None);
    }
    let invalid = |why: String| Err(GamePrice::Invalid { why });

    // The prefix is the text up to the first space (or all of it).
    let (prefix, rest) = match text.split_once(' ') {
        Some((p, r)) => (p, Some(r)),
        None => (text, None),
    };
    if prefix == SKIP {
        return match rest {
            None => Err(GamePrice::Skip),
            Some(more) => match source {
                Source::TabName => Err(GamePrice::Skip),
                Source::Note => invalid(format!("`{SKIP}` takes nothing; found {more:?} after it")),
            },
        };
    }
    let negotiable = match prefix {
        EXACT => false,
        NEGOTIABLE => true,
        other => {
            return invalid(format!(
                "{other:?} is not a prefix the game writes ({EXACT}, {NEGOTIABLE}, {SKIP})"
            ));
        }
    };

    // `<amount> <word>`, then nothing (a note) or anything (a tab name).
    let Some(rest) = rest else {
        return invalid(format!(
            "`{prefix}` takes `<amount> <word>`; found nothing after it"
        ));
    };
    let Some((amount_text, after_amount)) = rest.split_once(' ') else {
        return invalid(format!(
            "`{prefix}` takes `<amount> <word>`; found only {rest:?} after it"
        ));
    };
    if amount_text.is_empty() {
        return invalid(
            "the amount is empty — what the dialog leaves after an invalid entry".into(),
        );
    }
    let amount = match amount_text.parse::<Amount>() {
        Ok(amount) => amount,
        Err(e) => return invalid(e.to_string()),
    };
    // The suffix after the word is tolerated, not read, under both
    // sources (module doc); the word is what stands before the first
    // whitespace.
    let word = after_amount
        .split_once(char::is_whitespace)
        .map_or(after_amount, |(word, _suffix)| word);
    if word.is_empty() {
        return invalid(format!("`{prefix} {amount_text}` names no currency word"));
    }
    let Some(row) = table.resolve(word) else {
        return invalid(format!(
            "{word:?} is not a word of currency table v{} (tag, emit or alias)",
            table.version()
        ));
    };
    Ok((
        negotiable,
        Price {
            amount,
            currency: row.tag.clone(),
        },
    ))
}

/// A tab name's lot ratio as a price, where its word is one the currency
/// table reads (T11), told apart by type where [`GamePrice::Invalid`]
/// carries it as words. None for any other name, a ratio whose word the
/// table does not read among them.
pub fn tab_name_ratio(text: &str, table: &CurrencyTable) -> Option<Price> {
    let (_, price) = parse(Source::TabName, text, table).ok()?;
    matches!(price.amount, Amount::Ratio { .. }).then_some(price)
}

/// Read one note or tab name. Pure: the text, its source and the shipped
/// currency table in; one [`GamePrice`] out. Never fails — a text this
/// cannot read is an outcome, not an error.
pub fn read(source: Source, text: &str, table: &CurrencyTable) -> GamePrice {
    match parse(source, text, table) {
        Err(outcome) => outcome,
        // a ratio in a tab's name is read for its word first, so a word that
        // does not read is said as for any price; one that reads is said to
        // be no price a tab's name takes. What the site lists is the site
        // rule's to say (`crate::site`), never the parser's.
        Ok((_, price))
            if source == Source::TabName && matches!(price.amount, Amount::Ratio { .. }) =>
        {
            GamePrice::Invalid {
                why: format!("a tab's name takes no ratio ({})", price.amount),
            }
        }
        Ok((true, price)) => GamePrice::Negotiable(price),
        Ok((false, price)) => GamePrice::Exact(price),
    }
}

#[cfg(test)]
#[path = "../unit/tests/game_side.rs"]
mod tests;
