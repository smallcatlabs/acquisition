//! The stat vocabulary a form's picker lists: the totals the site names
//! as pseudo stats, then the stat table's entries, those that hold every
//! word asked, each with what the translation makes of it alone and
//! with a bound — so a page that offers a stat says its fate before it
//! is chosen, and never reads the captured JSON. Beside it, the values a
//! column can be added by, found by the same words.
//!
//! # As built
//!
//! - **An entry is a stat as a query names it**: `<category>.<id>`, its
//!   category (the group a picker lists it under) and its texts.
//! - **The groups come in the trade site's order, pseudo first.** The
//!   pseudo group is the totals table's totals and readings, each by the
//!   site's id and text, in that table's order; the stat table carries
//!   none of them. The rest are the stat table's, category by category
//!   ([`stats::StatTable::entries`]), but that the entries matched of one
//!   stat stand together at the place of the first of them, its implicit
//!   variant beside its explicit line, so a reader of the first screen
//!   meets both (#317).
//! - **The words are matched here, not in a page** (C46, shared semantics
//!   in Rust): each word of the ask, case aside, stands in one of the
//!   entry's texts or in its group's name, so a kind's word narrows to
//!   that kind (`pseudo life`, `frac life`); an empty ask matches every
//!   entry. One `~` before the ask is dropped: the site's mark for
//!   words in any order, which is how every ask is read here. The first
//!   `limit` are listed and the rest counted (C53).
//! - **The statuses are the translation's own** ([`translate`]), never a
//!   copy of its rules: the listed entries are put to it as one `and`
//!   group of filters, once with no value and once with a minimum of 1,
//!   as the translation's own test of every stat does, and each filter's
//!   clause status is read back. Only the listed entries are translated,
//!   so the cost is the limit's, never the table's.
//! - **The value listing** ([`values`], the finder's "Add a column") lists
//!   what a column can be added by, by the same words: the number fields
//!   first, each catalogue row the form renders as a number box by its
//!   label, under `filter`, then the stats in the order above. An entry is
//!   listed exactly where [`value_of`] answers a value for it: the value
//!   the translation compares for a bounded filter on that entry alone, of
//!   any kind, held once made (two asks at once may each make it, and
//!   agree: the translation is a pure function of the build's tables). A
//!   line's value (`show.rs`, `trade_value`) is made by the same function, keeping its
//!   own rule: a sum over the stat's lines, whose slot the line reads. No
//!   shape decides what is listed. Only the entries the words match are put
//!   to it; the first `limit` with a value are listed and the rest with one
//!   counted. An entry is found again by its id alone ([`value_entry`]):
//!   what a column a person added by it reads and is headed by.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde::Serialize;
use serde_json::{Value as Json, json};

use crate::corpus::Realm;
use crate::error::{ErrorKind, LanguageError};
use crate::totals;
use crate::values::Compared;

use super::catalogue;
use super::stats;
use super::translate::{Status, translate, translate_in};
use super::{Decoded, Source};

/// The most entries one listing translates.
pub const MAX_LISTED: usize = 200;

/// The group the totals are listed under: the category the site's query
/// names a pseudo stat by.
const PSEUDO: &str = "pseudo";

/// The group a number field is listed under: the site's filters, beside
/// its stats.
const FILTER: &str = "filter";

/// The entries of the table that hold the words asked.
#[derive(Debug, Clone)]
pub struct Vocabulary {
    /// The entries listed, at most the limit asked.
    pub entries: Vec<Entry>,
    /// Entries that matched past the limit.
    pub left_out: usize,
}

/// One stat as a query names it, and what a filter of it becomes.
#[derive(Debug, Clone, Serialize)]
pub struct Entry {
    /// `<category>.<id>`, as the site's query names it.
    pub id: String,
    /// The texts the site displays for it, in the capture's order.
    pub texts: Vec<String>,
    /// Its category, the group a picker lists it under.
    pub group: &'static str,
    /// Its clause's status as a filter with no value.
    pub alone: Status,
    /// Its clause's status as a filter with a minimum.
    pub bounded: Status,
}

/// The values a column can be added by, those that hold the words asked.
#[derive(Debug, Clone)]
pub struct Values {
    /// The entries listed, at most the limit asked.
    pub entries: Vec<ValueEntry>,
    /// Entries with a value that matched past the limit.
    pub left_out: usize,
}

/// One entry of the value listing: what names it and the value it reads.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValueEntry {
    /// The stat as a query names it, or the number field's catalogue key.
    pub id: String,
    /// The site's names for it: a stat's texts, a field's catalogue label.
    pub texts: Vec<String>,
    /// The group a finder lists it under: a stat's category, or `filter`
    /// for a number field.
    pub group: &'static str,
    /// The value it reads ([`value_of`]), the text a sort takes.
    pub value: String,
}

/// The stats that match `ask` (the module doc), the first `limit` (at most
/// [`MAX_LISTED`]) with their statuses and the rest counted. An error is a
/// table this build ships that does not load or a translation that broke
/// its own guard: a build defect, said.
pub fn vocabulary(ask: &str, limit: usize) -> Result<Vocabulary, LanguageError> {
    let mut listed = matched(ask, false)?;
    let limit = limit.min(MAX_LISTED);
    let left_out = listed.len().saturating_sub(limit);
    listed.truncate(limit);
    Ok(Vocabulary {
        entries: with_statuses(&listed)?,
        left_out,
    })
}

/// Each id as an entry, in the order given, with the statuses a listing
/// gives it: a filled form's row says its text and fate as a pick's does.
/// An id no table holds, a total's or the stat table's, is none. An error
/// is [`vocabulary`]'s.
pub fn entries(ids: &[&str]) -> Result<Vec<Option<Entry>>, LanguageError> {
    let found: Vec<Option<&Asked>> = ids
        .iter()
        .map(|id| Ok(asked_by(id)?.filter(|(group, _, _)| *group != FILTER)))
        .collect::<Result<_, LanguageError>>()?;
    let listed: Vec<&Asked> = found.iter().copied().flatten().collect();
    let mut made = with_statuses(&listed)?.into_iter();
    Ok(found.iter().map(|f| f.and_then(|_| made.next())).collect())
}

/// The entries a column can be added by that match `ask` (the module doc),
/// the first `limit` listed and the rest counted. An error is a table this
/// build ships that does not load: a build defect, said.
pub fn values(ask: &str, limit: usize) -> Result<Values, LanguageError> {
    let mut entries: Vec<ValueEntry> = matched(ask, true)?.into_iter().filter_map(valued).collect();
    let left_out = entries.len().saturating_sub(limit);
    entries.truncate(limit);
    Ok(Values { entries, left_out })
}

/// The entry of the value listing whose id is `id`: none where no entry
/// has that id or it has no value. An error is [`values`]'.
pub fn value_entry(id: &str) -> Result<Option<ValueEntry>, LanguageError> {
    Ok(asked_by(id)?.and_then(valued))
}

/// An entry asked: its group, its id, its names.
type Asked = (&'static str, String, Vec<String>);

/// Every entry, in the listing's order: the number fields first, each
/// catalogue row the form renders as a number box (`minmax`,
/// `minmax_option`, `sockets`) by its label, then the stats, the pseudo
/// group first. Made once in a process and held.
fn asked() -> Result<&'static [Asked], LanguageError> {
    static ASKED: LazyLock<Result<Vec<Asked>, String>> = LazyLock::new(|| {
        let table = stats::table().map_err(|e| e.to_string())?;
        let totals = totals::table().map_err(|e| e.to_string())?;
        let catalogue = catalogue::catalogue().map_err(|e| e.to_string())?;
        let mut asked: Vec<Asked> = Vec::new();
        for row in catalogue.rows() {
            let boxed = row
                .shape
                .as_deref()
                .is_some_and(|s| s.starts_with("minmax") || s == "sockets");
            if let (true, Some(text)) = (boxed, &row.text) {
                asked.push((FILTER, row.key.clone(), vec![text.clone()]));
            }
        }
        let pseudo = totals
            .totals()
            .iter()
            .map(|total| (&total.site, &total.text))
            .chain(totals.readings().iter().map(|r| (&r.site, &r.text)))
            .filter_map(|(site, text)| Some((site.as_deref()?, text.clone()?)));
        for (site, text) in pseudo {
            asked.push((PSEUDO, format!("{PSEUDO}.{site}"), vec![text]));
        }
        for (category, id, texts) in table.entries() {
            asked.push((category, format!("{category}.{id}"), texts.to_vec()));
        }
        Ok(asked)
    });
    ASKED.as_deref().map_err(|e| defect(e.clone()))
}

/// The entry whose id is `id`: an id asked twice is at its first place.
fn asked_by(id: &str) -> Result<Option<&'static Asked>, LanguageError> {
    type Held = HashMap<&'static str, &'static Asked>;
    static BY_ID: LazyLock<Result<Held, LanguageError>> = LazyLock::new(|| {
        let mut by_id = HashMap::new();
        for entry in asked()? {
            by_id.entry(entry.1.as_str()).or_insert(entry);
        }
        Ok(by_id)
    });
    let by_id = BY_ID.as_ref().map_err(Clone::clone)?;
    Ok(by_id.get(id).copied())
}

/// The entries that match `ask`, in the listing's order but that a stat's
/// stand together (the module doc): the number fields among them where
/// `fields` says so.
fn matched(ask: &str, fields: bool) -> Result<Vec<&'static Asked>, LanguageError> {
    let words = words(ask);
    let matched = asked()?
        .iter()
        .filter(|(group, _, texts)| (fields || *group != FILTER) && holds(&words, group, texts));
    Ok(beside(matched.collect()))
}

/// Each entry with its clause's statuses: alone, and with a minimum.
fn with_statuses(listed: &[&Asked]) -> Result<Vec<Entry>, LanguageError> {
    let alone = statuses(listed, &json!({}))?;
    let bounded = statuses(listed, &json!({ "min": 1 }))?;
    Ok(listed
        .iter()
        .zip(alone.into_iter().zip(bounded))
        .map(|((group, id, texts), (alone, bounded))| Entry {
            id: id.clone(),
            texts: texts.clone(),
            group,
            alone,
            bounded,
        })
        .collect())
}

/// The entry with the value it reads: none where it reads none.
fn valued((group, id, texts): &'static Asked) -> Option<ValueEntry> {
    Some(ValueEntry {
        value: value_of(id)?,
        id: id.clone(),
        texts: texts.clone(),
        group,
    })
}

/// Each listed entry's clause status as a filter with `value`, read from
/// one translation of them all as an `and` group.
fn statuses(listed: &[&Asked], value: &Json) -> Result<Vec<Status>, LanguageError> {
    if listed.is_empty() {
        return Ok(Vec::new());
    }
    let filters: Vec<Json> = listed
        .iter()
        .map(|(_, id, _)| json!({ "id": id, "value": value }))
        .collect();
    let decoded = Decoded {
        source: Source::Json,
        realm: None,
        league: None,
        query: json!({ "stats": [{ "type": "and", "filters": filters }] }),
        defences: Default::default(),
        sort: None,
        beside: serde_json::Map::new(),
    };
    let translation = translate(&decoded)?;
    (0..listed.len())
        .map(|n| {
            let at = format!("stats.0.{n}");
            translation
                .clauses
                .iter()
                .find(|c| c.at == at)
                .map(|c| c.status)
                .ok_or_else(|| defect(format!("the translation reported no clause at `{at}`")))
        })
        .collect()
}

/// The site's query holding one filter on the entry `id`, bounded by a
/// minimum of 1, as the site sends a filled box: a stat as a query names it
/// (`<category>.<id>`, a pseudo total's among them), or a number field by
/// its catalogue key (`<group>.<field>`).
fn bounded(id: &str) -> Option<Json> {
    let (group, field) = id.split_once('.')?;
    Some(
        if group == PSEUDO || stats::HASH_CATEGORIES.contains(&group) {
            json!({ "stats": [{ "type": "and", "filters": [
                { "id": id, "value": { "min": 1 } } ] }] })
        } else {
            json!({ "filters": { group: { "filters": { field: { "min": 1 } } } } })
        },
    )
}

/// The value the translation compares for a bounded filter on the entry
/// `id` alone, by its canonical text. None where it compares no value of
/// it: a stat with no number, a clause that does not run, an entry no
/// table holds.
pub fn value_of(id: &str) -> Option<String> {
    compared_of(id).map(|one| one.text)
}

/// [`value_of`] with the value itself, held once made.
pub(crate) fn compared_of(id: &str) -> Option<Compared> {
    static HELD: LazyLock<Mutex<HashMap<String, Option<Compared>>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    if let Some(held) = HELD.lock().ok().and_then(|held| held.get(id).cloned()) {
        return held;
    }
    let compared = first_compared(id, None);
    if let Ok(mut held) = HELD.lock() {
        held.insert(id.to_string(), compared.clone());
    }
    compared
}

/// [`value_of`] of a filter asked in `realm`, not held: PoE2's reading of
/// a filter may compare another value ([`translate_in`]).
pub fn value_in(id: &str, realm: &Realm) -> Option<String> {
    first_compared(id, Some(realm)).map(|one| one.text)
}

/// The first value the translation of the filter on `id` alone compares.
fn first_compared(id: &str, realm: Option<&Realm>) -> Option<Compared> {
    let decoded = Decoded {
        source: Source::Json,
        realm: None,
        league: None,
        query: bounded(id)?,
        defences: Default::default(),
        sort: None,
        beside: serde_json::Map::new(),
    };
    let translation = translate_in(&decoded, realm).ok()?;
    crate::values::compared(&translation.tree)
        .into_iter()
        .next()
}

/// Each stat's entries of every category together, at the place of the
/// first of them (the module doc); a total and a form's field keep theirs.
fn beside(matched: Vec<&'static Asked>) -> Vec<&'static Asked> {
    let mut first: HashMap<&str, usize> = HashMap::new();
    let mut placed: Vec<(usize, &Asked)> = matched
        .into_iter()
        .enumerate()
        .map(|(at, entry)| {
            let place = match (entry.0, entry.1.split_once('.')) {
                (PSEUDO | FILTER, _) | (_, None) => at,
                (_, Some((_, stat))) => *first.entry(stat).or_insert(at),
            };
            (place, entry)
        })
        .collect();
    placed.sort_by_key(|(at, _)| *at);
    placed.into_iter().map(|(_, entry)| entry).collect()
}

/// An ask's words, lower case, one `~` before it dropped: the site's mark
/// for words in any order, which is how every ask is read here.
fn words(ask: &str) -> Vec<String> {
    let ask = ask.trim_start();
    let ask = ask.strip_prefix('~').unwrap_or(ask);
    ask.split_whitespace().map(str::to_lowercase).collect()
}

/// Whether every word, case aside, stands in one of the texts or in the
/// group's name.
fn holds(words: &[String], group: &str, texts: &[String]) -> bool {
    words.iter().all(|word| {
        group.contains(word.as_str())
            || texts
                .iter()
                .any(|text| text.to_lowercase().contains(word.as_str()))
    })
}

fn defect(message: String) -> LanguageError {
    LanguageError::new(ErrorKind::Trade, message)
}
