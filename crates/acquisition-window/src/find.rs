//! A finder: words in, entries out.
//!
//! One exchange beside the ask. A page sends which finder it asks and
//! the words typed in it ([`Find`]) and is answered the entries that
//! hold them ([`Found`]). [`find`] is a function of that and of the
//! tables this build ships: it reads no state, no store and no address,
//! and changes nothing. What a pick does is an act like any other
//! (`SearchAct::Stat`, `SearchAct::AddColumn`), which names where the picked entry
//! goes; the finder never learns it.
//!
//! The value finder lists what the search's value listing lists for the
//! same words, in its order (`trade::vocabulary::values`), each entry by
//! its first text and its group: what a column is added by
//! (`SearchAct::AddColumn`). A pick that would add nothing, a value a column
//! holds already, is the act's to drop: the finder reads no state.
//!
//! The stat finder lists what the search's stat vocabulary lists for
//! the same words, in its order (`trade::vocabulary::vocabulary`: the
//! words are matched there, never in a page). An entry whose pick would
//! add nothing, a stat that runs neither alone nor with a bound
//! (`stats::runs_either_way`, the test the act itself applies), is
//! listed all the same, with why, and cannot be picked.

use acquisition_search::LanguageError;
use acquisition_search::trade::translate::Status;
use acquisition_search::trade::vocabulary::{self, Entry, ValueEntry};
use serde::{Deserialize, Serialize};

use crate::stats;

/// The most entries one answer lists; the rest are counted.
pub const MOST: usize = 50;

/// Which finder is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finder {
    /// The stats a stat line is picked from.
    Stat,
    /// The values a column is added by.
    Value,
}

/// One ask of a finder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Find {
    pub finder: Finder,
    /// The words typed, as typed.
    #[serde(default)]
    pub words: String,
}

/// A finder's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    /// The entries that hold the words, in the finder's order, at most
    /// [`MOST`].
    pub entries: Vec<FoundEntry>,
    /// How many more matched.
    pub more: usize,
}

/// One entry of a finder's answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoundEntry {
    /// What a pick's act names it by.
    pub id: String,
    /// What it is drawn by.
    pub label: String,
    /// The group the finder lists it under, which tells two entries of
    /// one label apart.
    pub category: &'static str,
    /// Why it cannot be picked, where it cannot: a pick of it would add
    /// nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What answers `ask` (the module doc). An error is a table this build
/// ships that does not load: a build defect, said.
pub fn find(ask: &Find) -> Result<Found, LanguageError> {
    match ask.finder {
        Finder::Stat => {
            let listed = vocabulary::vocabulary(&ask.words, MOST)?;
            Ok(Found {
                entries: listed.entries.iter().map(stat).collect(),
                more: listed.left_out,
            })
        }
        Finder::Value => {
            let listed = vocabulary::values(&ask.words, MOST)?;
            Ok(Found {
                entries: listed.entries.into_iter().map(value).collect(),
                more: listed.left_out,
            })
        }
    }
}

fn value(entry: ValueEntry) -> FoundEntry {
    FoundEntry {
        label: crate::columns::text_of(&entry),
        id: entry.id,
        category: entry.group,
        why: None,
    }
}

fn stat(entry: &Entry) -> FoundEntry {
    FoundEntry {
        id: entry.id.clone(),
        label: stats::label(entry),
        category: entry.group,
        why: (!stats::runs_either_way(entry)).then(|| not_run(entry)),
    }
}

/// Why a stat that runs neither way cannot be picked: what a filter of
/// it would be, alone and with a bound, in the statuses' own words.
fn not_run(entry: &Entry) -> String {
    let words = |status: Status| match status {
        Status::Exact => "exact",
        Status::Ambiguous => "ambiguous",
        Status::Unsupported => "not read",
        Status::ListingOnly => "the market's alone",
        Status::Disabled => "turned off",
    };
    let (alone, bounded) = (words(entry.alone), words(entry.bounded));
    if alone == bounded {
        format!("Not run here: a filter of this stat is {alone}.")
    } else {
        format!("Not run here: a filter of this stat is {alone} alone and {bounded} with a bound.")
    }
}

/// Everything a first ask of a finder or a first fold of a stat line
/// would load, loaded: the tables the vocabulary, the value listing and
/// the translation read are parsed on first use, which a program asks
/// for here as it starts, off the path of a person's first keystroke.
/// The value listing's values are each made once and held
/// (`vocabulary::value_of`), and a first ask of the value finder puts
/// every entry its words match to the translation: two letters match
/// most of them, so every one is made here.
pub fn warm() {
    let _ = find(&Find {
        finder: Finder::Stat,
        words: String::new(),
    });
    let _ = vocabulary::values("", 0);
    let _ = crate::form::groups();
}
