//! The counts view (C95, C105) and the vocabulary read (C97): the matching
//! items of an answer grouped by a key, one table for each key or one
//! crossed table of two, with one summed value beside each count.
//!
//! The rules that decide a count are this doc's (C95, C105); the flags
//! are the clap help's. The totals table a sum may name is `totals.rs`
//! (C94).
//!
//! # Rulings held here
//!
//! - **C95** (two count views, one sum): choose `--count` or `--cross`,
//!   never both. `--cross` takes exactly two fields; `line` is counted in
//!   its own vocabulary table. `--sort` orders item rows and is an error
//!   with either count view; tables are ranked by their counts. `--sum`
//!   requires one of those count views: no standalone grand total. It adds
//!   one number per item: a numeric field or an explicit item `sum( … )`.
//!   A raw line projection is an error offering the item sum, never an
//!   implicit choice of its largest occurrence. For example, `--sum
//!   'sum("# to maximum Life")'` adds all matching life lines on each item
//!   before adding the items' totals. A computed value (`pseudo.<name>`;
//!   C94, C101) defines its own contributors and is summed as a numeric
//!   field is; a ranged one with no slot word is its `avg` (`pseudo.rs`).
//!   `--limit` bounds rows or each table's values (a crossed table's
//!   cells), while `none` and `undecided` remain visible.
//! - **C105** (every match accounted for): the bucket selectors and the
//!   vocabulary's presence-based `undecided` are defined below, under "As
//!   built"; zero undecided does not assert that every line was readable.
//! - **C97** (the vocabulary read): computed values are in it.
//!
//! # As built
//!
//! - **A bucket is a term.** Its count is how many of the answer's matches
//!   that term matches, and its route is the query and that term — a
//!   request under the query, over the scope (invariant 4). A value's is
//!   `<key>=<value>`, `none` is `-has:<key>` and `undecided` is
//!   `undecided(<key>)` (C105). Which of the three an item falls in is the
//!   evaluator's own outcome of `has:<key>` on it, and what the value is
//!   comes from the same read its term makes, so a bucket and its route
//!   have one maker (rule 10 of the crate) and cannot disagree. Counted are
//!   the matches: an item undecided at the root is no match, and is in no
//!   table.
//! - **A key is a field `has:` can be asked of, or `line`.** Every field
//!   has at most one value on an item, so its buckets sum exactly to the
//!   total (C105's second invariant); `line` puts an item in a bucket for
//!   each template it carries, and `class` an item that is each of
//!   several classes (`class.rs`) in a bucket for each, and only the
//!   first invariant holds for those. `category` puts an item under the
//!   most specific id that holds on it (J11) — under each of two leaves
//!   not nested (J16) — and a bucket's term says exactly that: the id,
//!   and none beneath it known to hold (`category::Tables::listed_under`).
//! - **A place value is one realm's under an all-realms scope** (else
//!   pc's Standard and poe2's are one `Standard`, and its route returns
//!   both): a league, a character, a container, a
//!   tab's type is keyed by realm as a tab and a vocabulary row are,
//!   labelled with it, and its route is scoped to it (C96, C97). Under
//!   one realm the value alone is the key.
//! - **A league the matches are not in has no bucket, and the table
//!   names it** (else three buckets beside eight leagues in scope say
//!   nothing of the other five). A bucket is a value an item holds, so a
//!   table keyed by `league`, or a cross with `league` among its keys,
//!   lists in `unmatched_leagues` the scope's leagues (`scope.leagues`)
//!   that no match is in, under any realm, and is silent where every one
//!   has a bucket. Counted over every value, the cut ones too.
//! - **`tab` is counted by the tab, never by its name.** An item in a
//!   substash is in its tab's bucket. A name is no identity — two leagues
//!   each have a `Dump` — and `tab=` tests a substash's name beside its
//!   tab's, so a name's term would return what other buckets counted. Nor
//!   is an id alone: a tab is its full coordinate, realm, league and id
//!   (C54, C58), and the store has held one id under two realms. The
//!   bucket is that coordinate, its route `id:<id> league=<league>` over
//!   its realm, and its label carries all three.
//! - **`=` is any-case, so a value spelled two ways is two buckets with two
//!   terms.** Where the corpus holds another spelling of a value the term
//!   is a pattern that turns case back on, `name~"(?-i)^…$"`, which selects
//!   that spelling alone (the owner, on templates; one rule for every
//!   text). Spellings are told apart by the matcher's own fold
//!   (`bind::folded`), over the whole held corpus and not only the matches,
//!   so a term pasted into another query still selects its row. A closed
//!   set is counted by its legal value, which its `=` matches in any case.
//! - **A value outside a closed list has a count and no route**, and says
//!   what it needs: a rarity, a source or a flag GGG adds is derived and
//!   counted the day it appears and cannot be asked for until the list
//!   gains it (rule 5 of the crate; `bind.rs`).
//! - **A table is bounded** (invariant 5): its values ranked by how many
//!   items carry each, then by the value, the first `limit` listed and the
//!   rest counted — in values, the unit cut. `none` and `undecided` are
//!   never cut. The order follows the data and never the query (rule 9 of
//!   the crate); a larger limit returns the rest.
//! - **The vocabulary** is the key `line`: a row for each template the
//!   matching items carry — by realm under an all-realms scope, where the
//!   row's route is scoped to its realm (C96, C97) — with the term that
//!   selects it, the range of each of its numbers over the occurrences
//!   counted, and beneath it how many items carry it from each source and
//!   under each flag, each with its own term. `line:text` and
//!   `line~pattern` narrow it as `template:` and `template~` would. A
//!   row's count is its term's matched count: an item counted under a
//!   template it could be read to carry. A mod displayed over several
//!   rows is listed by its whole text, and counted beside that under each
//!   listed template that names it by a row (C90), as
//!   that template's term matches it — with the row's numbers, and the
//!   mod's source and flags — whatever the narrowing makes of its whole
//!   text; a row no mod displays alone, a wrapped sentence's, is no row of
//!   the vocabulary. A template spelled two ways is routed by a pattern,
//!   which tests whole texts, and counts none by a row. Its `undecided`
//!   bucket is
//!   `undecided(line( … ))` of the narrowing — no line read that it selects
//!   and a part unread that could hold one — so an item with a line read
//!   *and* an array unread is in its rows and not in `undecided`: the
//!   language has no term for "its lines could not all be read" (C105;
//!   E3 accepted, `search/LEDGER.md`). A source or flag beneath a row is counted by
//!   its legal spelling, which the evaluator matches in any case (B2), so
//!   the kind's route returns what it counted; a spelling outside the list
//!   is counted and has no route. The vocabulary lists beside its
//!   templates the computed values whose name or own definition its
//!   narrowing matches — a total's rows and its limit, never the rule
//!   every total's definition prints of what no total reads (J29; the
//!   owner: "i approve your recommendation") — none under
//!   `line` alone (T5, `search/LEDGER.md`,
//!   "Holes ruled"; `pseudo::matching`), marked computed,
//!   each with the count of the
//!   matches carrying it — its value established, as `has:` of it asks —
//!   its route, and the sum beside it; ranked by that count, then by
//!   name, and cut by the same limit, the rest counted apart from the
//!   templates (`computed`, `computed_left_out`), since a computed value
//!   is no value the items carry.
//! - **The sum** (C95) adds one number of each item of a bucket, exactly
//!   (`exact.rs`): an item lacking the thing adds nothing and is counted as
//!   lacking; one whose number could not be read adds what was readable of
//!   it and marks the subtotal incomplete, never a total; nothing sums to
//!   zero.
//! - **Beneath `undecided`, a tally by what was unread** — a diagnostic,
//!   never a partition: an item unread twice counts twice (C105). A
//!   crossed table gains at most one `none` and one `undecided` row or
//!   column per key, and the tally once per table; a part that left both
//!   keys open is one part.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Serialize;
use serde_json::Value as Json;

use crate::answer::{self, Count, Router};
use crate::bind::{self, Atom, FieldDef, Key, LINE_FLAGS, SOURCES, SortKey, Thing};
use crate::class::Classed;
use crate::corpus::{Corpus, Fx, ItemRef, Realm};
use crate::error::{ErrorKind, LanguageError};
use crate::eval::{self, Outcome, Scalar};
use crate::exact::Exact;
use crate::group::{self, Group, LineKind};
use crate::readings::Readings;
use crate::tree::{Node, Number, Op, Probe, Value, ValueRef};
use crate::{parse, print};

// ---- the view, bound ----------------------------------------------------------------------------

pub(crate) struct BoundCounts {
    keys: Vec<BoundKey>,
    sum: Option<(String, SortKey)>,
    limit: usize,
}

struct BoundKey {
    text: String,
    kind: BoundKind,
}

enum BoundKind {
    Field(&'static FieldDef),
    /// The narrowing as a term, and that term bound.
    Line(Box<(Node, Group)>),
}

/// Bind a counts view: its keys, and what it sums. `crossed` is one table
/// of exactly two fields.
pub(crate) fn bind(
    keys: &[String],
    crossed: bool,
    sum: Option<&str>,
    limit: Option<usize>,
) -> Result<BoundCounts, LanguageError> {
    let view_error = |message: String| LanguageError::new(ErrorKind::View, message);
    if keys.is_empty() {
        return Err(view_error(
            "a count takes a key: a field, or `line` for the vocabulary".to_string(),
        ));
    }
    let mut bound: Vec<BoundKey> = Vec::new();
    for key in keys {
        let (text, kind) = match bind::bind_key(key)? {
            Key::Field(def) => (def.name.to_string(), BoundKind::Field(def)),
            Key::Line(narrow) => {
                let text = match &narrow {
                    None => "line".to_string(),
                    Some((Op::Match, pattern)) => format!("line~{pattern}"),
                    Some((_, words)) => format!("line:{words}"),
                };
                let (term, group) = group::narrowing(narrow.as_ref())?;
                (text, BoundKind::Line(Box::new((term, group))))
            }
        };
        if bound.iter().any(|b| b.text == text) {
            return Err(view_error(format!("`{text}` is named twice")));
        }
        bound.push(BoundKey { text, kind });
    }
    if crossed {
        if bound.len() != 2 {
            return Err(view_error(format!(
                "a crossed table is one key against another: two keys, and this names {}",
                bound.len()
            )));
        }
        if let Some(line) = bound.iter().find(|b| matches!(b.kind, BoundKind::Line(_))) {
            return Err(view_error(format!(
                "`{}` is counted in a table of its own: a crossed table takes two fields",
                line.text
            )));
        }
    }
    let sum = match sum {
        Some(text) => {
            let value = parse::parse_value(text)?;
            Some((print::print_value(&value), bind::bind_sum(&value)?))
        }
        None => None,
    };
    Ok(BoundCounts {
        keys: bound,
        sum,
        limit: limit.unwrap_or(acquisition_store::bound::LISTED),
    })
}

// ---- what an answer carries ---------------------------------------------------------------

/// What lists the values a table left out: the request's own field,
/// never a terminal's flag, since the JSON is every surface's (C115:
/// else the MCP's answer says `left_out_needs: "--limit"`, a flag it
/// has not). A terminal's text says `--limit` in its own words.
const TABLE_LIMIT: &str = "view.counts.limit";
const CROSS_LIMIT: &str = "view.cross.limit";

#[derive(Debug, Clone, Serialize)]
pub struct CountsOut {
    pub limit: usize,
    /// What is summed, and its sum over every match.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<SumOf>,
    pub tables: Vec<Table>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CrossOut {
    pub keys: Vec<String>,
    pub limit: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<SumOf>,
    /// How many cells hold an item.
    pub cells_in_all: usize,
    /// With `league` a key: the scope's leagues no match is in, which
    /// have no cell, since a bucket is a value an item holds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmatched_leagues: Vec<String>,
    /// The cells that hold one, ranked; a cell is a bucket of each key.
    pub cells: Vec<Cell>,
    pub left_out: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
    /// Each key's `none` and `undecided`, which the cut never hides.
    pub margins: Vec<Margin>,
    /// Beneath `undecided`, by what was unread: once for the table.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tally: Vec<Tallied>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SumOf {
    pub name: String,
    #[serde(flatten)]
    pub total: Summed,
}

/// One summed value over a bucket's items (C95).
#[derive(Debug, Clone, Serialize)]
pub struct Summed {
    pub value: Json,
    /// Items that lack the thing: they add nothing, so `value` is the sum
    /// over the items that have it (C146, a count says what it counts).
    pub lacking: usize,
    /// A subtotal, never a total: an item's number could not be read.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub incomplete: bool,
    #[serde(skip_serializing_if = "is_zero")]
    pub unread: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Serialize)]
pub struct Table {
    pub key: String,
    /// How many values the matching items carry.
    pub values: usize,
    /// Keyed by `league`: the scope's leagues no match is in, which have
    /// no bucket, since a bucket is a value an item holds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unmatched_leagues: Vec<String>,
    /// The values, ranked and cut; then `none`, then `undecided`, each only
    /// when it holds an item.
    pub buckets: Vec<Bucket>,
    /// Values past the limit.
    pub left_out: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
    /// A vocabulary's computed values the narrowing matched, and those
    /// past the limit.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub computed: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub computed_left_out: usize,
}

/// What a bucket is of: a value, `none` or `undecided` — a word of its own,
/// since a tab may be named `none`.
#[derive(Debug, Clone, Serialize)]
pub struct Label {
    /// `value`, `computed` (a value the vocabulary works out, C94),
    /// `none` or `undecided`.
    pub bucket: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<Json>,
    /// A tab's id and league: its name is no identity.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    /// A vocabulary row's realm, under an all-realms scope (C97).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// The term that selects it, ready to paste; none where the language
    /// cannot say it yet, and `needs` says why.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Bucket {
    #[serde(flatten)]
    pub label: Label,
    #[serde(flatten)]
    pub count: Count,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<Summed>,
    /// A vocabulary row's numbers, over the occurrences counted.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slots: Vec<SlotRange>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<OfKind>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<OfKind>,
    /// Beneath `undecided`, by what was unread.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tally: Vec<Tallied>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SlotRange {
    pub slot: String,
    pub min: Option<Json>,
    pub max: Option<Json>,
    /// An occurrence's number could not be read: the range is of the rest.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub incomplete: bool,
}

/// How many items carry a template from one source, or under one flag.
#[derive(Debug, Clone, Serialize)]
pub struct OfKind {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<String>,
    #[serde(flatten)]
    pub count: Count,
}

#[derive(Debug, Clone, Serialize)]
pub struct Tallied {
    pub unread: String,
    pub items: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Cell {
    pub of: Vec<Label>,
    #[serde(flatten)]
    pub count: Count,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum: Option<Summed>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Margin {
    pub key: String,
    pub none: Count,
    pub undecided: Count,
}

// ---- piles ------------------------------------------------------------------------------------------

/// A bucket's items, and what they add to the sum.
#[derive(Debug, Clone, Default)]
struct Pile {
    items: usize,
    /// In units, added again exactly (`exact.rs`).
    total: Exact,
    lacking: usize,
    unread: usize,
}

impl Pile {
    fn add(&mut self, scalar: Option<Scalar>) {
        self.items += 1;
        match scalar {
            None => {}
            Some(Scalar::Value(n)) => self.total = Exact::sum([self.total, n]),
            Some(Scalar::None) => self.lacking += 1,
            Some(Scalar::Incomplete(readable)) => {
                self.unread += 1;
                if let Some(n) = readable {
                    self.total = Exact::sum([self.total, n]);
                }
            }
        }
    }

    /// Another pile of the same bucket's added to this one.
    fn with(&mut self, other: Pile) {
        self.items += other.items;
        self.total = Exact::sum([self.total, other.total]);
        self.lacking += other.lacking;
        self.unread += other.unread;
    }

    fn summed(&self) -> Summed {
        Summed {
            value: eval::number_json(self.total.as_f64()),
            lacking: self.lacking,
            incomplete: self.unread > 0,
            unread: self.unread,
        }
    }
}

fn tallied(tally: BTreeMap<String, usize>) -> Vec<Tallied> {
    tally
        .into_iter()
        .map(|(unread, items)| Tallied { unread, items })
        .collect()
}

/// The folds more than one spelling shares, of the values `of` reads over
/// the items in scope (the module doc).
fn twins<'a>(matches: &Matches<'a>, of: impl Fn(ItemRef<'a>) -> Vec<&'a str>) -> HashSet<String> {
    twins_of(spellings(matches, of))
}

fn twins_of(spellings: HashMap<String, Vec<&str>>) -> HashSet<String> {
    spellings
        .into_iter()
        .filter(|(_, spelled)| spelled.len() > 1)
        .map(|(fold, _)| fold)
        .collect()
}

/// Every spelling of each fold, of the values `of` reads over the items
/// in scope (C204: the places a scope names, or every item).
fn spellings<'a>(
    matches: &Matches<'a>,
    of: impl Fn(ItemRef<'a>) -> Vec<&'a str>,
) -> HashMap<String, Vec<&'a str>> {
    let corpus: &'a Corpus = matches.corpus;
    let spelled: HashSet<&str> = matches
        .scope
        .iter()
        .map(|at| corpus.item(*at))
        .flat_map(of)
        .collect();
    folded(spelled)
}

/// Each spelling of `spelled` under its fold.
fn folded(spelled: HashSet<&str>) -> HashMap<String, Vec<&str>> {
    let mut folds: HashMap<String, Vec<&str>> = HashMap::new();
    for spelling in spelled {
        folds
            .entry(bind::folded(spelling))
            .or_default()
            .push(spelling);
    }
    folds
}

// ---- a field's buckets ---------------------------------------------------------------------------

/// A bucket's key, borrowed from the items it counts, or a number: its
/// words are made once a bucket, when the table is printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Of<'a> {
    Text(&'a str),
    /// A value of a closed list as an item spells it, before its legal
    /// spelling is read ([`settled`]): counted so, and made a `Text` or an
    /// `Unlisted` once a bucket.
    Spelled(&'a str),
    /// A place value under an all-realms scope, keyed by its realm.
    Placed {
        realm: &'a str,
        value: &'a str,
    },
    /// A value outside its closed list.
    Unlisted(&'a str),
    /// A number, in units: a price's decimals kept (`exact.rs`).
    Number(Exact),
    /// A tab, by its full coordinate (C54).
    Tab(TabAt<'a>),
    None,
    Undecided,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct TabAt<'a> {
    realm: &'a str,
    league: Option<&'a str>,
    id: &'a str,
}

/// Where a tab's bucket gets its name: the first item met in it.
type Tabs<'a> = HashMap<TabAt<'a>, Option<&'a str>>;

/// What selects a bucket: its terms, under the query, over one realm where
/// the bucket is one realm's.
struct Selects {
    terms: Vec<Node>,
    realm: Option<String>,
}

/// Whether a field is the item's place, which under an all-realms scope
/// is keyed by realm: a league is one realm's, a character too.
fn is_place(thing: Thing) -> bool {
    matches!(
        thing,
        Thing::League | Thing::Character | Thing::Container | Thing::TabType
    )
}

/// The buckets an item is in under a key, each handed to `each`: one, or
/// — for `class`, where the item is each of several classes (`class.rs`)
/// — one for each.
fn buckets_of<'a>(
    def: &'static FieldDef,
    held: ItemRef<'a>,
    tabs: &mut Tabs<'a>,
    by_realm: bool,
    mut each: impl FnMut(Of<'a>),
) {
    if def.thing == Thing::Class
        && let Classed::All(names) = held.class()
        && names.len() > 1
    {
        return names.iter().for_each(|n| each(Of::Text(n)));
    }
    // each id the item is listed under (`category.rs`: the most specific
    // that hold, J11; two leaves not nested, J16), or `none`, or
    // `undecided`, as `has:category` answers
    if def.thing == Thing::Category {
        return match eval::outcome(&Atom::Has(def.thing), held, &[], &mut Readings::afresh()) {
            Outcome::Undecided => each(Of::Undecided),
            Outcome::Failed | Outcome::Lacked => each(Of::None),
            Outcome::Matched => held
                .category()
                .listed()
                .iter()
                .for_each(|id| each(Of::Text(id))),
        };
    }
    each(bucket_of(def, held, tabs, by_realm));
}

/// The one bucket of an item under a key, from one evaluation of it
/// ([`eval::valued`]): `undecided` where `has:<key>` is, or where it is
/// had and its value not established — a socket count with an element
/// unread (`sockets.rs`), `undecided(<key>)`, the bucket's own route.
fn bucket_of<'a>(
    def: &'static FieldDef,
    held: ItemRef<'a>,
    tabs: &mut Tabs<'a>,
    by_realm: bool,
) -> Of<'a> {
    let value = match eval::bucketed(held, def.thing) {
        eval::Bucketed::Lacked | eval::Bucketed::Bare => return Of::None,
        eval::Bucketed::Open => return Of::Undecided,
        eval::Bucketed::Number(_) | eval::Bucketed::Text(_) if def.thing == Thing::Tab => {
            let place = held.place();
            let (id, name) = match place.parent() {
                Some(tab) => (tab.id, tab.name),
                None => (place.id(), place.name()),
            };
            let at = TabAt {
                realm: place.realm(),
                league: place.league(),
                id,
            };
            tabs.entry(at).or_insert_with(|| name);
            return Of::Tab(at);
        }
        eval::Bucketed::Number(n) => return Of::Number(Exact::of(n)),
        eval::Bucketed::Text(value) => value,
    };
    match def.kind {
        bind::Kind::Closed(_) => Of::Spelled(value),
        _ if by_realm && is_place(def.thing) => Of::Placed {
            realm: held.place().realm(),
            value,
        },
        _ => Of::Text(value),
    }
}

/// A closed list's value as its legal spelling, or outside the list;
/// every other bucket as it stands.
fn settled<'a>(def: &'static FieldDef, of: Of<'a>) -> Of<'a> {
    match (of, def.kind) {
        (Of::Spelled(value), bind::Kind::Closed(list)) => match bind::legal(list(), value) {
            Some(legal) => Of::Text(legal),
            None => Of::Unlisted(value),
        },
        (of, _) => of,
    }
}

/// A bucket's label and what selects it — none where the language cannot
/// say it, and the label says why.
fn label_of(
    def: &'static FieldDef,
    of: &Of<'_>,
    twins: &HashSet<String>,
    leagues: &HashSet<String>,
    tabs: &Tabs<'_>,
) -> (Label, Option<Selects>) {
    let test = |field: &str, op: Op, value: Value| Node::Test {
        field: field.to_string(),
        op,
        value,
    };
    let field = ValueRef::Field(def.name.to_string());
    let (bucket, value, term): (&'static str, Option<Json>, Option<Node>) = match of {
        Of::None => (
            "none",
            None,
            Some(Node::Not(Box::new(Node::Has(def.name.to_string())))),
        ),
        Of::Undecided => (
            "undecided",
            None,
            Some(Node::Undecided(Probe::Thing(field))),
        ),
        Of::Number(n) => (
            "value",
            Some(eval::number_json(n.as_f64())),
            Some(test(
                def.name,
                Op::Eq,
                Value::Number(Number::from_f64(n.as_f64())),
            )),
        ),
        Of::Tab(at) => (
            "value",
            tabs.get(at).copied().flatten().map(Json::from),
            // the id's term alone; its league joins below
            place_terms(at.id, None, false).pop(),
        ),
        Of::Unlisted(value) => ("value", Some(Json::from(*value)), None),
        Of::Text(value) | Of::Spelled(value) | Of::Placed { value, .. } => {
            let term = if twins.contains(&bind::folded(value)) {
                test(def.name, Op::Match, Value::Text(bind::exact_pattern(value)))
            } else {
                test(def.name, Op::Eq, Value::Text(value.to_string()))
            };
            ("value", Some(Json::from(*value)), Some(term))
        }
    };
    // a tab is its coordinate: the id, and the league the tab is listed
    // under, over its realm; a place value under every realm is one
    // realm's, and routes over it
    let (tab, realm, selects) = match (of, term) {
        (Of::Tab(at), Some(_)) => {
            let league = at.league;
            let twinned = league.is_some_and(|l| leagues.contains(&bind::folded(l)));
            let terms = place_terms(at.id, league, twinned);
            (
                Some(*at),
                Some(at.realm.to_string()),
                Some(Selects {
                    terms,
                    realm: Some(at.realm.to_string()),
                }),
            )
        }
        (Of::Placed { realm, .. }, Some(term)) => (
            None,
            Some(realm.to_string()),
            Some(Selects {
                terms: vec![term],
                realm: Some(realm.to_string()),
            }),
        ),
        (_, term) => (
            None,
            None,
            term.map(|term| Selects {
                terms: vec![term],
                realm: None,
            }),
        ),
    };
    // a category's bucket lists what holds with nothing beneath it
    // holding, and its terms say so (`category::Tables::listed_under`)
    let selects = match (def.thing, of, selects) {
        (Thing::Category, Of::Text(id), Some(selects)) => Some(Selects {
            terms: crate::category::tables()
                .map(|tables| tables.listed_under(id))
                .unwrap_or(selects.terms),
            realm: selects.realm,
        }),
        (_, _, selects) => selects,
    };
    let label = Label {
        bucket,
        value,
        id: tab.map(|at| at.id.to_string()),
        league: tab.and_then(|at| at.league.map(str::to_string)),
        realm,
        term: selects.as_ref().map(|s| match s.terms.as_slice() {
            [one] => print::print(one),
            many => print::print(&Node::All(many.to_vec())),
        }),
        needs: selects.is_none().then(|| {
            format!(
                "a value outside the closed list of `{}`: it is counted, and cannot be asked for until the list gains it",
                def.name
            )
        }),
    };
    (label, selects)
}

/// The terms that select one place's items, a `tab` bucket's and the
/// places document's (`places.rs`) alike: `id:<id>`, which an item in
/// the place or in a page of it holds, and for a tab or a page the
/// league it is listed under. `=` is any-case, so where another spelling
/// of the league folds to this one (`twinned`) the term names this
/// spelling alone (else one id held under `Standard` and `standard` is
/// two buckets, each route returning both). The twins are the caller's:
/// a bucket reads them from the items its corpus holds, a place from its
/// realm's listings. Where a spelling is listed and holds no item, the
/// two texts differ and select the same items, since the spelling the
/// place sets apart holds none (`seat_faults.rs` pins it).
pub(crate) fn place_terms(id: &str, league: Option<&str>, twinned: bool) -> Vec<Node> {
    let test = |field: &str, op: Op, value: Value| Node::Test {
        field: field.to_string(),
        op,
        value,
    };
    let mut terms = vec![test("id", Op::Contains, Value::Text(id.to_string()))];
    if let Some(league) = league {
        terms.push(if twinned {
            test(
                "league",
                Op::Match,
                Value::Text(bind::exact_pattern(league)),
            )
        } else {
            test("league", Op::Eq, Value::Text(league.to_string()))
        });
    }
    terms
}

/// How a bucket is ordered among those that hold as many items: a value
/// before `none` before `undecided`; a number by its size, a text by its
/// spelling, a tab by its name, then its league, realm and id. The order
/// follows the data, never the query (rule 9 of the crate).
fn spelled<'a>(of: &Of<'a>, tabs: &Tabs<'a>) -> (u8, Exact, &'a str, String) {
    let none = Exact::default();
    match *of {
        Of::Number(n) => (0, n, "", String::new()),
        Of::Text(v) | Of::Spelled(v) | Of::Unlisted(v) => (0, none, v, String::new()),
        Of::Placed { realm, value } => (0, none, value, realm.to_string()),
        Of::Tab(at) => (
            0,
            none,
            tabs.get(&at).copied().flatten().unwrap_or_default(),
            format!("{} {} {}", at.league.unwrap_or_default(), at.realm, at.id),
        ),
        Of::None => (1, none, "", String::new()),
        Of::Undecided => (2, none, "", String::new()),
    }
}

/// The folds more than one spelling of a league shares: what a tab's
/// route tests its league by.
fn league_twins(matches: &Matches<'_>) -> HashSet<String> {
    let corpus = matches.corpus;
    let mut spelled: HashSet<&str> = HashSet::new();
    // read once a location: a tab's items are of the league of its
    // coordinate; a character's each of its own, a removed one of the
    // league it left in
    for (number, run) in corpus.table.by_location(matches.scope) {
        let read = match corpus.table.rows[number].row.kind.as_str() {
            "stash" => &run[..1],
            _ => run,
        };
        spelled.extend(
            read.iter()
                .filter_map(|&at| corpus.item(at).place().league()),
        );
    }
    twins_of(folded(spelled))
}

fn field_twins(matches: &Matches<'_>, def: &'static FieldDef) -> HashSet<String> {
    match def.kind {
        bind::Kind::Text if def.thing != Thing::Tab => {
            twins(matches, |held| eval::texts(held, def.thing))
        }
        _ => HashSet::new(),
    }
}

// ---- answering ----------------------------------------------------------------------------------------

/// A count under the query, by what selects it; with nothing the language
/// can say, a count and no route.
fn routed(matches: &Matches<'_>, n: usize, selects: Option<Selects>) -> Count {
    match selects {
        Some(s) => matches.router.under(n, s.terms, s.realm.as_deref()),
        None => Count {
            count: n,
            route: None,
        },
    }
}

/// The matches an answer counted, and what each adds to the sum.
pub(crate) struct Matches<'a> {
    pub corpus: &'a Corpus,
    /// The matching items, by their place in the corpus.
    pub at: &'a [usize],
    /// The items in scope, by their place in the corpus (C204: the
    /// places a scope names, or every item): what a value's spellings
    /// are read over.
    pub scope: &'a [usize],
    pub router: &'a Router<'a>,
    /// The workers the matches were found on: a count's are the same.
    pub workers: Option<usize>,
}

impl Matches<'_> {
    fn held(&self) -> impl Iterator<Item = ItemRef<'_>> {
        self.at.iter().map(|at| self.corpus.item(*at))
    }

    fn scalars(&self, sum: &Option<(String, SortKey)>) -> Option<Vec<Scalar>> {
        sum.as_ref().map(|(_, key)| {
            self.held()
                .map(|held| eval::scalar(key, held, &mut Readings::afresh()))
                .collect()
        })
    }

    fn sum_of(
        &self,
        sum: &Option<(String, SortKey)>,
        scalars: &Option<Vec<Scalar>>,
    ) -> Option<SumOf> {
        let ((name, _), scalars) = sum.as_ref().zip(scalars.as_ref())?;
        let mut all = Pile::default();
        scalars.iter().for_each(|s| all.add(Some(*s)));
        Some(SumOf {
            name: name.clone(),
            total: all.summed(),
        })
    }
}

pub(crate) fn tables(bound: &BoundCounts, matches: &Matches<'_>) -> CountsOut {
    let scalars = matches.scalars(&bound.sum);
    CountsOut {
        limit: bound.limit,
        sum: matches.sum_of(&bound.sum, &scalars),
        tables: bound
            .keys
            .iter()
            .map(|key| match &key.kind {
                BoundKind::Field(def) => {
                    field_table(&key.text, def, bound.limit, matches, &scalars)
                }
                BoundKind::Line(line) => {
                    let (term, group) = line.as_ref();
                    vocabulary(&key.text, term, group, bound.limit, matches, &scalars)
                }
            })
            .collect(),
    }
}

fn field_table(
    key: &str,
    def: &'static FieldDef,
    limit: usize,
    matches: &Matches<'_>,
    scalars: &Option<Vec<Scalar>>,
) -> Table {
    let corpus = matches.corpus;
    let by_realm = corpus.realm == Realm::All;
    // each run's piles, its tabs' names and its unread, on the matches'
    // workers (`answer::on_runs`)
    let runs = answer::on_runs(
        matches.at,
        matches.workers,
        || (),
        |(), start, run| {
            let mut piles: HashMap<Of, Pile, Fx> = HashMap::default();
            let mut tabs = Tabs::new();
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            for (m, at) in (start..).zip(run) {
                let held = corpus.item(*at);
                buckets_of(def, held, &mut tabs, by_realm, |of| {
                    if of == Of::Undecided {
                        for kind in eval::unread_kinds(&Atom::Has(def.thing), held) {
                            *tally.entry(kind).or_default() += 1;
                        }
                    }
                    piles
                        .entry(of)
                        .or_default()
                        .add(scalars.as_ref().map(|s| s[m]));
                });
            }
            (piles, tabs, tally)
        },
    );
    // joined in the runs' order, so a tab is named by the first item met
    // in it; a closed list's spellings read once a bucket, the piles of
    // one legal spelling made one
    let mut piles: HashMap<Of<'_>, Pile> = HashMap::new();
    let mut tabs = Tabs::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (run_piles, run_tabs, run_tally) in runs {
        for (of, pile) in run_piles {
            piles.entry(settled(def, of)).or_default().with(pile);
        }
        for (at, name) in run_tabs {
            tabs.entry(at).or_insert(name);
        }
        for (kind, items) in run_tally {
            *tally.entry(kind).or_default() += items;
        }
    }
    let twins = field_twins(matches, def);
    // what a tab's route tests its league by, asked of a tab's buckets
    let leagues = match def.thing {
        Thing::Tab => league_twins(matches),
        _ => HashSet::new(),
    };
    let bucket = |of: &Of, pile: &Pile, tally: Vec<Tallied>| {
        let (label, selects) = label_of(def, of, &twins, &leagues, &tabs);
        Bucket {
            label,
            count: routed(matches, pile.items, selects),
            sum: scalars.as_ref().map(|_| pile.summed()),
            slots: Vec::new(),
            sources: Vec::new(),
            flags: Vec::new(),
            tally,
        }
    };
    let none = piles.remove(&Of::None);
    let undecided = piles.remove(&Of::Undecided);
    let mut values: Vec<(Of, Pile)> = piles.into_iter().collect();
    // each bucket's words made once
    values.sort_by_cached_key(|(of, pile)| (std::cmp::Reverse(pile.items), spelled(of, &tabs)));
    let in_all = values.len();
    let unmatched_leagues = match def.thing {
        Thing::League => unmatched(matches.corpus, values.iter().map(|(of, _)| of)),
        _ => Vec::new(),
    };
    let mut buckets: Vec<Bucket> = values
        .iter()
        .take(limit)
        .map(|(of, pile)| bucket(of, pile, Vec::new()))
        .collect();
    buckets.extend(none.map(|pile| bucket(&Of::None, &pile, Vec::new())));
    buckets.extend(undecided.map(|pile| bucket(&Of::Undecided, &pile, tallied(tally))));
    let left_out = in_all.saturating_sub(limit);
    Table {
        key: key.to_string(),
        values: in_all,
        unmatched_leagues,
        buckets,
        left_out,
        left_out_needs: (left_out > 0).then_some(TABLE_LIMIT),
        computed: 0,
        computed_left_out: 0,
    }
}

pub(crate) fn crossed(bound: &BoundCounts, matches: &Matches<'_>) -> CrossOut {
    let defs: Vec<&'static FieldDef> = bound
        .keys
        .iter()
        .filter_map(|key| match &key.kind {
            BoundKind::Field(def) => Some(*def),
            BoundKind::Line(_) => None,
        })
        .collect();
    let scalars = matches.scalars(&bound.sum);
    let mut cells: HashMap<Vec<Of>, Pile, Fx> = HashMap::default();
    let mut tabs = Tabs::new();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut margins: Vec<[usize; 2]> = vec![[0, 0]; defs.len()];
    let by_realm = matches.corpus.realm == Realm::All;
    for (m, held) in matches.held().enumerate() {
        let per_key: Vec<Vec<Of>> = defs
            .iter()
            .map(|def| {
                let mut of = Vec::new();
                buckets_of(def, held, &mut tabs, by_realm, |each| {
                    of.push(settled(def, each));
                });
                of
            })
            .collect();
        let mut kinds: Vec<String> = Vec::new();
        for (k, (def, of)) in defs.iter().zip(&per_key).enumerate() {
            if of.contains(&Of::None) {
                margins[k][0] += 1;
            }
            if of.contains(&Of::Undecided) {
                margins[k][1] += 1;
                kinds.extend(eval::unread_kinds(&Atom::Has(def.thing), held));
            }
        }
        // once for the table: a part that left both keys open is one part
        kinds.sort();
        kinds.dedup();
        for kind in kinds {
            *tally.entry(kind).or_default() += 1;
        }
        // an item in each of several classes is in a cell for each
        let mut combos: Vec<Vec<Of>> = vec![Vec::new()];
        for options in &per_key {
            combos = combos
                .into_iter()
                .flat_map(|combo| {
                    options.iter().map(move |o| {
                        let mut combo = combo.clone();
                        combo.push(*o);
                        combo
                    })
                })
                .collect();
        }
        for of in combos {
            cells
                .entry(of)
                .or_default()
                .add(scalars.as_ref().map(|s| s[m]));
        }
    }
    let twins: Vec<HashSet<String>> = defs.iter().map(|def| field_twins(matches, def)).collect();
    let leagues = match defs.iter().any(|def| def.thing == Thing::Tab) {
        true => league_twins(matches),
        false => HashSet::new(),
    };
    let mut ranked_cells: Vec<(Vec<Of>, Pile)> = cells.into_iter().collect();
    // most carried first, then each key's value in turn
    ranked_cells.sort_by_cached_key(|(of, pile)| {
        let spelled: Vec<_> = of.iter().map(|of| spelled(of, &tabs)).collect();
        (std::cmp::Reverse(pile.items), spelled)
    });
    let in_all = ranked_cells.len();
    let left_out = in_all.saturating_sub(bound.limit);
    let unmatched_leagues = defs
        .iter()
        .position(|def| def.thing == Thing::League)
        .map(|k| unmatched(matches.corpus, ranked_cells.iter().map(|(of, _)| &of[k])))
        .unwrap_or_default();
    let cells = ranked_cells
        .iter()
        .take(bound.limit)
        .map(|(of, pile)| {
            let (labels, selects): (Vec<Label>, Vec<Option<Selects>>) = of
                .iter()
                .enumerate()
                .map(|(k, of)| label_of(defs[k], of, &twins[k], &leagues, &tabs))
                .unzip();
            // a cell's route carries both keys, and is none where one cannot
            // be said; a tab's names its realm, and no cross holds two tabs
            let selects = selects
                .into_iter()
                .collect::<Option<Vec<Selects>>>()
                .map(|each| Selects {
                    realm: each.iter().find_map(|s| s.realm.clone()),
                    terms: each.into_iter().flat_map(|s| s.terms).collect(),
                });
            Cell {
                of: labels,
                count: routed(matches, pile.items, selects),
                sum: scalars.as_ref().map(|_| pile.summed()),
            }
        })
        .collect();
    let empty = HashSet::new();
    CrossOut {
        keys: bound.keys.iter().map(|key| key.text.clone()).collect(),
        limit: bound.limit,
        sum: matches.sum_of(&bound.sum, &scalars),
        cells_in_all: in_all,
        cells,
        left_out,
        left_out_needs: (left_out > 0).then_some(CROSS_LIMIT),
        margins: defs
            .iter()
            .zip(&margins)
            .map(|(def, [none, undecided])| {
                let route = |n: usize, of: Of| {
                    let (_, selects) = label_of(def, &of, &empty, &empty, &tabs);
                    routed(matches, n, selects)
                };
                Margin {
                    key: def.name.to_string(),
                    none: route(*none, Of::None),
                    undecided: route(*undecided, Of::Undecided),
                }
            })
            .collect(),
        unmatched_leagues,
        tally: tallied(tally),
    }
}

/// The scope's leagues that none of these buckets is: a league counts as
/// held when any realm's bucket is it.
fn unmatched<'a, 'b: 'a>(
    corpus: &Corpus,
    buckets: impl Iterator<Item = &'a Of<'b>>,
) -> Vec<String> {
    let held: HashSet<&str> = buckets
        .filter_map(|of| match of {
            Of::Text(value) | Of::Placed { value, .. } => Some(*value),
            _ => None,
        })
        .collect();
    corpus
        .coverage
        .leagues
        .iter()
        .filter(|league| !held.contains(league.as_str()))
        .cloned()
        .collect()
}

// ---- the vocabulary -------------------------------------------------------------------------------

#[derive(Default)]
struct Row {
    /// Whether the narrowing selected a mod of this whole text: what
    /// lists the row.
    listed: bool,
    pile: Pile,
    sources: BTreeMap<String, usize>,
    flags: BTreeMap<String, usize>,
    /// Each number's smallest and largest, and whether one went unread.
    slots: Vec<(Option<f64>, Option<f64>, bool)>,
}

/// The words a template's numbers go by, in order: `low` and `high` for a
/// ranged pair, `arg<N>` for the rest (`template.rs`).
fn slot_names(template: &str) -> Vec<String> {
    let slots = crate::template::slots(template);
    (1..=slots.count)
        .map(|n| match slots.ranged {
            Some((low, _)) if n == low => "low".to_string(),
            Some((_, high)) if n == high => "high".to_string(),
            _ => format!("arg{n}"),
        })
        .collect()
}

fn vocabulary(
    key: &str,
    narrowing: &Node,
    group: &Group,
    limit: usize,
    matches: &Matches<'_>,
    scalars: &Option<Vec<Scalar>>,
) -> Table {
    let atom = &Atom::Lines(group.clone());
    // every spelling of a whole text the corpus holds: a template spelled
    // once is routed by `=`, which names a mod by a row too, and one
    // spelled twice by a pattern, which does not
    let spelled = spellings(matches, |held| {
        held.body().lines().map(|l| l.template()).collect()
    });
    let twins: HashSet<&String> = spelled
        .iter()
        .filter(|(_, spelled)| spelled.len() > 1)
        .map(|(fold, _)| fold)
        .collect();
    let mut rows: HashMap<(String, String), Row> = HashMap::new();
    let (mut none, mut undecided) = (Pile::default(), Pile::default());
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (m, held) in matches.held().enumerate() {
        let scalar = scalars.as_ref().map(|s| s[m]);
        match eval::outcome(atom, held, &[], &mut Readings::afresh()) {
            Outcome::Undecided => {
                for kind in eval::unread_kinds(atom, held) {
                    *tally.entry(kind).or_default() += 1;
                }
                undecided.add(scalar);
            }
            Outcome::Failed | Outcome::Lacked => none.add(scalar),
            Outcome::Matched => {}
        }
        // an item is counted once under a template however many
        // occurrences of it it carries
        let mut seen: HashSet<(&str, Option<(bool, String)>)> = HashSet::new();
        for line in held.body().lines() {
            // under its whole text where the narrowing selects it, and
            // under each template spelled once that names it by a row
            let whole = group
                .selector
                .holds(line)
                .then_some((line.template(), line.whole(), true));
            let by_a_row = line.rows().filter_map(|row| {
                match spelled.get(&bind::folded(row.template()))?.as_slice() {
                    [once] => Some((*once, row, false)),
                    _ => None,
                }
            });
            for (template, numbers, selected) in whole.into_iter().chain(by_a_row) {
                let row = rows
                    .entry((held.place().realm().to_string(), template.to_string()))
                    .or_default();
                row.listed |= selected;
                if seen.insert((template, None)) {
                    row.pile.add(scalar);
                }
                // by the legal spelling, which `=` and `is:` match in any
                // case; a spelling outside the list stands as it is
                let spelled = |list: &'static [&'static str], word: &str| {
                    bind::legal(list, word).map_or_else(|| word.to_string(), str::to_string)
                };
                let source = spelled(SOURCES, line.source());
                if seen.insert((template, Some((true, source.clone())))) {
                    *row.sources.entry(source).or_default() += 1;
                }
                for flag in line.flags() {
                    let flag = spelled(LINE_FLAGS, flag);
                    if seen.insert((template, Some((false, flag.clone())))) {
                        *row.flags.entry(flag).or_default() += 1;
                    }
                }
                // what is named names its numbers only while they are its
                // template's `#`s (`Numbers::slot`)
                let numbers = numbers.read();
                if numbers.len() == crate::template::slots(template).count {
                    row.slots.resize(numbers.len(), (None, None, false));
                    for (range, number) in row.slots.iter_mut().zip(numbers) {
                        match number {
                            Some(n) => {
                                range.0 = Some(range.0.map_or(*n, |min| min.min(*n)));
                                range.1 = Some(range.1.map_or(*n, |max| max.max(*n)));
                            }
                            None => range.2 = true,
                        }
                    }
                }
            }
        }
    }
    // the templates listed: the whole texts the narrowing selects
    rows.retain(|_, row| row.listed);
    // by realm under an all-realms scope: a template is another line in
    // another game (C90), and its row's route is scoped to its realm (C97)
    let by_realm = matches.corpus.realm == Realm::All;
    let mut ranked: Vec<((String, String), Row)> = rows.into_iter().collect();
    ranked.sort_by(|((ra, ta), a), ((rb, tb), b)| {
        b.pile
            .items
            .cmp(&a.pile.items)
            .then_with(|| ta.cmp(tb))
            .then_with(|| ra.cmp(rb))
    });
    let in_all = ranked.len();
    let mut buckets: Vec<Bucket> = ranked
        .iter()
        .take(limit)
        .map(|((realm, template), row)| {
            let twin = twins.contains(&bind::folded(template));
            let realm = by_realm.then_some(realm.as_str());
            let kinds = |counted: &BTreeMap<String, usize>, source: bool| -> Vec<OfKind> {
                let mut kinds: Vec<OfKind> = counted
                    .iter()
                    .map(|(kind, items)| {
                        let listed = bind::legal(if source { SOURCES } else { LINE_FLAGS }, kind);
                        let term = listed.map(|kind| {
                            group::line_exactly(
                                template,
                                twin,
                                if source {
                                    LineKind::Source(kind)
                                } else {
                                    LineKind::Flag(kind)
                                },
                            )
                        });
                        OfKind {
                            kind: kind.clone(),
                            term: term.as_ref().map(print::print),
                            needs: term.is_none().then(|| {
                                format!(
                                    "outside the closed list of a line's {}: it is counted, and cannot be asked for until the list gains it",
                                    if source { "sources" } else { "flags" }
                                )
                            }),
                            count: routed(
                                matches,
                                *items,
                                term.map(|term| Selects {
                                    terms: vec![term],
                                    realm: realm.map(str::to_string),
                                }),
                            ),
                        }
                    })
                    .collect();
                kinds.sort_by(|a, b| {
                    b.count
                        .count
                        .cmp(&a.count.count)
                        .then_with(|| a.kind.cmp(&b.kind))
                });
                kinds
            };
            let term = group::line_exactly(template, twin, LineKind::Any);
            Bucket {
                label: Label {
                    bucket: "value",
                    value: Some(Json::from(template.as_str())),
                    id: None,
                    league: None,
                    realm: realm.map(str::to_string),
                    term: Some(print::print(&term)),
                    needs: None,
                },
                count: matches.router.under(row.pile.items, vec![term], realm),
                sum: scalars.as_ref().map(|_| row.pile.summed()),
                slots: slot_names(template)
                    .into_iter()
                    .zip(&row.slots)
                    .map(|(slot, (min, max, incomplete))| SlotRange {
                        slot,
                        min: min.map(eval::number_json),
                        max: max.map(eval::number_json),
                        incomplete: *incomplete,
                    })
                    .collect(),
                sources: kinds(&row.sources, true),
                flags: kinds(&row.flags, false),
                tally: Vec::new(),
            }
        })
        .collect();
    // the computed values the narrowing matches, marked computed: ranked
    // by the matches carrying each, cut by the limit, counted apart
    let narrow = group.sole_template_test();
    let mut computed: Vec<(String, Pile, Node)> = crate::pseudo::matching(narrow.as_ref())
        .unwrap_or_default()
        .into_iter()
        .map(|(name, named, term)| {
            let mut pile = Pile::default();
            for (m, held) in matches.held().enumerate() {
                if crate::pseudo::carried(named, held) {
                    pile.add(scalars.as_ref().map(|s| s[m]));
                }
            }
            (name, pile, term)
        })
        .collect();
    computed.sort_by(|(a, x, _), (b, y, _)| y.items.cmp(&x.items).then_with(|| a.cmp(b)));
    let computed_in_all = computed.len();
    buckets.extend(
        computed
            .into_iter()
            .take(limit)
            .map(|(name, pile, term)| Bucket {
                label: Label {
                    bucket: "computed",
                    value: Some(Json::from(name)),
                    id: None,
                    league: None,
                    realm: None,
                    term: Some(print::print(&term)),
                    needs: None,
                },
                count: matches.router.under(pile.items, vec![term], None),
                sum: scalars.as_ref().map(|_| pile.summed()),
                slots: Vec::new(),
                sources: Vec::new(),
                flags: Vec::new(),
                tally: Vec::new(),
            }),
    );
    let computed_left_out = computed_in_all.saturating_sub(limit);
    let apart = |bucket: &'static str, term: Node, pile: &Pile, tally: Vec<Tallied>| Bucket {
        label: Label {
            bucket,
            value: None,
            id: None,
            league: None,
            realm: None,
            term: Some(print::print(&term)),
            needs: None,
        },
        count: matches.router.under(pile.items, vec![term], None),
        sum: scalars.as_ref().map(|_| pile.summed()),
        slots: Vec::new(),
        sources: Vec::new(),
        flags: Vec::new(),
        tally,
    };
    if none.items > 0 {
        let term = Node::Not(Box::new(narrowing.clone()));
        buckets.push(apart("none", term, &none, Vec::new()));
    }
    if undecided.items > 0 {
        let term = Node::Undecided(Probe::Term(Box::new(narrowing.clone())));
        buckets.push(apart("undecided", term, &undecided, tallied(tally)));
    }
    let left_out = in_all.saturating_sub(limit);
    Table {
        key: key.to_string(),
        values: in_all,
        unmatched_leagues: Vec::new(),
        buckets,
        left_out,
        left_out_needs: (left_out > 0 || computed_left_out > 0).then_some(TABLE_LIMIT),
        computed: computed_in_all,
        computed_left_out,
    }
}

/// A count's keys as a list spells them, the one parse of it: the CLI's
/// `--count` and `--cross`, and the web UI's count control, call it; the
/// MCP's `keys` array takes each key whole and has no list to read. A
/// comma list, where `line:` takes the rest of the list as its texts —
/// `line:resist,life` is the vocabulary narrowed twice, a table each
/// (`line[:text,…]`) — and a text is a pattern after `~`. A text with a
/// comma, or a `~` of its own, is quoted, `"…"`, with the language's
/// three escapes (`\"`, `\\`, `\n`) and no other; what is quoted is the
/// text as written, never syntax, and a quote that does not close is an
/// error, as it is in a query.
pub fn count_keys(raw: &str) -> Result<Vec<String>, String> {
    // each part as characters, each marked quoted or not: what was quoted
    // is text as written, and only an unquoted character is syntax
    let mut parts: Vec<Vec<(char, bool)>> = vec![Vec::new()];
    let (mut quoted, mut escaped) = (false, false);
    for c in raw.chars() {
        let Some(part) = parts.last_mut() else {
            continue;
        };
        match c {
            _ if escaped => {
                part.push((
                    match c {
                        '"' | '\\' => c,
                        'n' => '\n',
                        other => {
                            return Err(format!(
                                "`\\{other}` is no escape a quoted text takes: \\\" \\\\ and \\n are the only ones"
                            ));
                        }
                    },
                    true,
                ));
                escaped = false;
            }
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ',' if !quoted => parts.push(Vec::new()),
            _ => part.push((c, quoted)),
        }
    }
    if quoted || escaped {
        return Err(format!(
            "a quoted text in `{raw}` never closes: a text with a comma or a ~ of its own is written \"…\", the language's escapes inside"
        ));
    }
    let mut narrowing = false;
    Ok(parts
        .into_iter()
        .map(|mut part| {
            // unquoted whitespace at the ends is none of the text
            while part.first().is_some_and(|(c, q)| !q && c.is_whitespace()) {
                part.remove(0);
            }
            while part.last().is_some_and(|(c, q)| !q && c.is_whitespace()) {
                part.pop();
            }
            let text = |part: &[(char, bool)]| part.iter().map(|(c, _)| *c).collect::<String>();
            let unquoted_prefix = |part: &[(char, bool)], word: &str| {
                part.len() >= word.len()
                    && part[..word.len()]
                        .iter()
                        .zip(word.chars())
                        .all(|((c, q), w)| !q && c.eq_ignore_ascii_case(&w))
            };
            let pattern_marked = |part: &[(char, bool)]| part.first() == Some(&('~', false));
            if unquoted_prefix(&part, "line:") || unquoted_prefix(&part, "line~") {
                narrowing = true;
                let pattern = part[4].0 == '~';
                let rest = &part[5..];
                // `line:~pattern` is `line~pattern`
                return if pattern {
                    format!("line~{}", text(rest))
                } else if pattern_marked(rest) {
                    format!("line~{}", text(&rest[1..]))
                } else {
                    format!("line:{}", text(rest))
                };
            }
            if !narrowing {
                text(&part)
            } else if pattern_marked(&part) {
                format!("line~{}", text(&part[1..]))
            } else {
                format!("line:{}", text(&part))
            }
        })
        .collect())
}
