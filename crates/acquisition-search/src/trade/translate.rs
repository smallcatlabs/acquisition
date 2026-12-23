//! The translation (C113, C99, `decisions/trade.md`): a decoded site
//! search to the query text a person would have typed, and a report,
//! clause by clause, of what each became.
//!
//! # As built
//!
//! - **One maker of a clause's text: the catalogue's row** ([`catalogue`]).
//!   A clause's `lands` is filled as the catalogue's header states — a
//!   text through the printer's quoting, a number as the printer writes
//!   it, in one pass from the left so that what fills one placeholder is
//!   never read for another; a term holding a placeholder the clause lacks
//!   dropped, `true()` where the clause fills none, a key absent and one
//!   sent null alike; every bound made by one maker, `{bounds}`, as a
//!   person types it (`ilvl>=60`) — and the filled
//!   text is parsed and bound alone, so that no clause can
//!   reach into another's and a text the binder refuses (an option no
//!   closed set holds) is that clause unsupported by its name, with the
//!   binder's words (`query.unknown`), never an error of the whole.
//! - **A value read under its prefixes** (a row's `prefixes`): the row's
//!   one term written for the value and again with each prefix before
//!   it, one term of alternatives — a Base naming a map's tier, which the
//!   site reads under the map's blighted and blight-ravaged names too
//!   (T47, `query.type.map`); a Base that already begins with one is read
//!   as written, by `query.type`.
//! - **A site object is read where it stands** (`read`): each level names
//!   the keys it reads — a filter's value by its row's `shape`, a filter
//!   group, a stat group and its value, a stat filter and its value, the
//!   weight in a weighted sum alone — and the site's `disabled` is read
//!   before anything else of the clause, which it marks disabled whatever
//!   else it carries. Any other key, or a value that is no object, makes
//!   unsupported, by name, the clause it could change: a filter, every
//!   filter of its group and the group, a stat group whole, the envelope's
//!   own key. What the translation does not read it never drops unsaid.
//! - **A minimum above its maximum matches nothing** (`query.inverted`):
//!   the site answers such a pair with no results (T35), so the clause it
//!   bounds — a filter, a stat filter, a count's or a weighted sum's own
//!   value — is `false()`, exact (ambiguous on a filter whose maximum is
//!   a 0 its row does not read, below), its note naming the pair: text the
//!   reader accepts, which no item meets and none leaves undecided, a
//!   hidden number included. A stat filter's presence stands beside it,
//!   so `if` is the stat absent and `not` every item, each as the clause
//!   matching nothing makes it; a group matching nothing is `false()`
//!   whatever its filters, which it names and which write no node
//!   (`Own::Emptied`). `inverted` is the one test of a pair.
//! - **A group is composed here from its filters' texts**, whole or not at
//!   all, `and` excepted (C113): an unsupported filter of any other group
//!   puts the group and every filter of it in the remainder. Every node a
//!   group composes is bound alone, as a clause's text is: one the binder
//!   refuses is the group unsupported with the binder's words, never an
//!   error of the whole. `and` and
//!   `if` leave each filter a term of the query; `not` is `-(a or b …)`,
//!   `-a` for one; `count` is `holds(a, b …)` with the group's bounds, and
//!   with none `true()` for each filter (t37); a weighted sum is
//!   `sum(w1*V1, w2*V2 …)`, each filter's value at its weight, a weight
//!   left blank 1 (T52), against the group's bounds as sent (C99, C215),
//!   one of its stats present beside it where the bound admits zero, as
//!   beside a filter's own (`weighted`) — so a line two of its filters
//!   select counts in each, as the site counts it (T46, T49, T52) — and
//!   with none `(P1 or P2 …)`, one of its stats present (t38). Which
//!   weights refuse the group is `weights`' doc, and the order a weighted
//!   group is decided in is stated once, at `Translator::group`. `if` is,
//!   per stat, not the stat's
//!   presence or the stat with its bounds — `(-line(T) or line(T b))`,
//!   `(-has:pseudo.X or pseudo.X>=v)` — and `true()` for a stat with none,
//!   the site's own no-op; the presence is landed only for these two
//!   groups. The group
//!   rows' notes state each shape; this is its one maker.
//! - **A stat's line** is the site's text for its id (`stats.rs`), with
//!   its `(Local)` suffix dropped, and each of its forms (`forms.rs`), one
//!   group's alternatives, each read by the deriver's own scan of a
//!   displayed string (`template::fixed`): a number a display writes as a
//!   digit is a number of the line, the template has `#` there and its
//!   slot is open — the site's twenty Blight-ravaged maps of x01 and x03
//!   show `at 50% value` where its text writes 25 — and a bound compares
//!   the site's own `#`, never the digit (t30, t31). A text two ids share
//!   once its digits are `#` is the text two ids share
//!   (`stat.text.collision`). The row's `lands` is that line under the
//!   category's source or flag.
//! - **A stat filter with no bound is the stat's presence**: a line's is
//!   the line over every form, a pseudo's `has:pseudo.X` — the site shows
//!   no pseudo for a total of nothing, which the search reads as lacked
//!   (C94).
//! - **A stat filter has a value and a presence, made once** (`stat`):
//!   its presence is the above; its value is what a bound on it compares
//!   — a total's computed value, or a line's sum (`stat_value`) — and
//!   every reader of a stat's number takes it from there: the plain
//!   bound, the weighted sum, and `show`'s value of a line, which asks
//!   the translation (`show.rs`, `trade_value`).
//! - **A bound is a sum** (`stat.text.bounds`): over the line of the text
//!   and its plural forms, less the same over its forms below nothing,
//!   `sum(L.slot)` or `sum(L.slot, -1*R.slot)`, compared as the site's
//!   `min` and `max` say, the slot the text's own `#` — `avg` on a ranged
//!   pair of them or on a text of exactly two, the first pair's mean on a
//!   text of two `# to #` (`stat_value`), the first of several — and
//!   none where the text has no `#`, which is presence alone and drops the
//!   bound. Beside a maximum the line `L` itself, conjoined, since a sum
//!   of nothing is zero and meets it where the site's stat of nothing
//!   meets none — by the bound's side, so an edit of its number keeps the
//!   meaning — and beside a minimum at or below zero, which its number
//!   decides: a person editing such a minimum above zero leaves a guard
//!   that no longer changes the answer, and one editing a minimum down to
//!   zero must add it. A form below nothing is summed against the text
//!   (`stat_value`) where the text leaves one number open and the form
//!   that same one (`Shown::sums`), and the bound's guard is then the line
//!   of the text, its plurals and those forms, so a line of either word
//!   guards it; one turned in words no capture shows the site summing so,
//!   `reduced` and `increased` alone (`forms::captured`), labels the bound
//!   `stat.text.opposite`. A form no sum can hold — numberless, another
//!   wording, or below nothing where the text leaves several numbers open
//!   or the form hides its one — labels the bound `stat.text.forms`, a refused one
//!   the clause `stat.text.refused`, bounded or not, and another wording
//!   the game data gives the clause `stat.text.wording`, bounded or not:
//!   the line matches it, and that the site files it under the id is the
//!   generator's reading, which no capture shows. A wording the captures
//!   show is a row of the hand table, exact.
//! - **Statuses are read where the clause is read.** A filter's status is
//!   its category's row (five: exact, ambiguous, unsupported,
//!   listing-only, disabled), worsened by each line rule that applies to its
//!   text (a `(Local)` suffix, a text two ids share, several `#`, a form
//!   no sum holds under a bound, one below nothing in words no capture
//!   shows under a bound, a refused form) and, in a `not`, by an
//!   eldritch form's text — a `not` with a value excludes the bound's
//!   meeting, as the site does (t24): the site lets some items carrying
//!   that form through a `not` on its id, a fact of the captures
//!   (`search/pseudo-stats/README.md`, round four) the oracle meets
//!   (`tests/trade_oracle.rs`), so the exclusion is ambiguous, never
//!   exact. A group's is its row's. The site's `disabled` is `disabled`
//!   whatever the row says. A stat id the site lists with two texts in one
//!   category is unsupported. What no sitting has asked — which number a
//!   many-numbered template compares, and each row whose note leaves it to
//!   one — is ambiguous until one has.
//! - **Every number the site sends is held to the search's rule for a
//!   number** (`exact::reads`): one outside it is the clause unsupported,
//!   never rounded. A bound is written as the site sent it, so every
//!   number the text holds is one the site sent, a weight the language
//!   reads, or a pair's half (`stat_value`). A number the site sent is the
//!   number the pasted search's JSON decodes to, and every rule here is
//!   held to that number as it is printed (`serde_json`), never to the
//!   literal pasted: a whole number stays the digits sent, and a fraction
//!   with more digits than a float holds is the float it rounds to, so a
//!   weight written `1.00000000000000001` is the weight 1
//!   (`tests/trade-translate.toml`, the case of a weight past four
//!   decimals).
//! - **A field the site's filter reads past a lack** (`lacked =
//!   "meets_maximum"` on its row): with a maximum and no minimum, an item
//!   lacking the field meets the clause, `(F<=max or -has:F)` — no
//!   requirement meets any maximum (u061).
//! - **A `max` of 0 read as the site reads it on its filter** (its row's
//!   `max_zero`, [`MaxZero`], read before the bounds are read at all;
//!   T38, T43, T50, T51): `no_bound`, the Sockets filter's, drops it, so `min`
//!   2 with `max` 0 is `>=2` and never a range that runs backwards, and
//!   the clause's report says so ([`MAX_ZERO`]); the site sends body
//!   armour with six sockets under `max` 0 (zb14, zc02, #185).
//!   `maximum_alone`, Quality's, keeps it and leaves a `min` beside it
//!   out, which the report says ([`MAX_ZERO_ALONE`]): under `min` 20 with
//!   `max` 0 each item the site fetched shows no quality (zf01), and an
//!   item with none meets that maximum (T50, zh01), where any other
//!   maximum is compared as written. `unlinked`,
//!   Link Groups', is no two sockets linked ([`MAX_ZERO_UNLINKED`]): the
//!   `max` dropped from the row's text and `UNLINKED` beside it, so a
//!   `min` above one runs backwards (zf05) and a group of one socket,
//!   abyssal or not, meets it (zg02, zh04, zh08; T51). Where the `max`
//!   stands alone the clause is ambiguous and carries its other reading,
//!   `UNLINKED_OTHER`: whether an item with no socket meets it no
//!   capture shows ([`MAX_ZERO_UNLINKED_OPEN`]). A socket filter's keys
//!   are the socket words' (`sockets::SOCKET_WORDS`), `a` the abyssal
//!   count; `d`, a resonator's, is a key no row reads.
//! - **A `max` of 0 no row reads** (any other filter): compared as
//!   written, and the clause ambiguous by its row ([`MAX_ZERO_UNREAD`]):
//!   the site reads each filter asked its own way, where an inverted pair
//!   with no 0 in it finds nothing (zg01, zg03; T43, #309).
//! - **The text is the product.** The clauses' nodes are the conjuncts of
//!   the query in the report's order — the URL's league, then the query
//!   object's `status`, `term`, `name`, `type`, its filters in the
//!   catalogue's order of their rows, its stat groups in the site's order,
//!   any key no row names, then the envelope's sort — printed by the one
//!   printer, parsed and bound again by the one parser and binder, and
//!   refused as a build defect unless it reads back to the same tree
//!   (rule 5 of the crate: what the answer prints, the same build runs).
//! - **The oracle holds the meaning.** A change that alters what a
//!   site-returned item matches moves `tests/trade-oracle.toml`, and
//!   `tests/trade_oracle.rs` fails on a row new or gone: the row leaves
//!   or joins in the same commit, and the catalogue row's `note` and
//!   `says` follow it.
//! - **The guard** (every clause that runs owns one term path inside its
//!   group, a tautology its own, and every path is a clause's) is
//!   checked on every translation before it is returned (`guard`): each
//!   running clause owns one path of the tree (`tree::nodes`), none
//!   twice, a `not`'s or a `count`'s filter strictly under its group's;
//!   every path of the tree lies under a clause's; and the clauses that
//!   own none are exactly those the tree cannot give one — an `and` or
//!   an `if` group, a `count` with no bound (each filter its own `true()`),
//!   a weighted sum with no bound whose one stat is its presence alone,
//!   and a group with no filter the site leaves enabled, which write no
//!   node of their own, and a bounded weighted sum's filters, conditions
//!   inside `sum( … )`, which take no path. A query
//!   that is one clause owns the root, written `""`.
//! - **An ambiguous clause's other reading** (C119): its row's `other`,
//!   or a `max` of 0's that its row reads (`unlinked`), filled as `lands`
//!   is, `{term}` the text of the node it stands in
//!   for, once the clause stands in the query (`readings`). It applies
//!   where the clause has every property of the shape it was asked for,
//!   the review checklist's rule: that node a conjunct of the query whole,
//!   the clause's own, never one inside a `not`, a count, an `if` or a
//!   weighted sum; `{forms}` a minimum alone on a filter of an `and`
//!   group, every form no sum holds the opposite word, their line under
//!   the category's source — the forms below nothing the value does not
//!   sum (`Shown::sums`), never one it sums; and `{inside}` and
//!   `{outside}` a bound on a row landing one `.q20`
//!   field's bounds alone, the band of whole figures within one of it on
//!   an item whose figure the q20 rule converts (`band`): the defences at
//!   20 % quality, whose figure and the site's differ by one at most
//!   (S26, #47). A
//!   reading with a placeholder its clause leaves unfilled, or on a
//!   clause that states nothing, is none, never a reading equal to the
//!   clause. What it changes is the answer's to count (`answer.rs`).
//! - **Fidelity** is the worst status among the clauses with a stash
//!   meaning — `exact`, `ambiguous`, or `partial` when the remainder, the
//!   unsupported clauses, is not empty; listing-only and disabled clauses
//!   leave it alone. It promises the item predicate and nothing else.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::{Map, Value as Json};

use super::catalogue::{self, Catalogue, Disposition, MaxZero, Row};
use super::forms::{self, FormsTable, Kind, Summed};
use super::stats::{self, StatTable};
use super::{Decoded, Defences, Source};
use crate::corpus::Realm;
use crate::error::{ErrorKind, LanguageError};
use crate::exact::{self, Exact, Ratio};
use crate::properties;
use crate::sockets::SOCKET_WORDS;
use crate::totals::{self, TotalsTable};
use crate::tree::{self, Node, Number, Op, Value, ValueRef, Weighed};
use crate::{bind, print, template};

/// A clause's status in the report (C113): the four a catalogue row gives,
/// and `disabled`, the site's own mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Exact,
    Ambiguous,
    Unsupported,
    ListingOnly,
    Disabled,
}

impl Status {
    fn of(d: Disposition) -> Status {
        match d {
            Disposition::Exact => Status::Exact,
            Disposition::Ambiguous => Status::Ambiguous,
            Disposition::Unsupported => Status::Unsupported,
            Disposition::ListingOnly => Status::ListingOnly,
        }
    }

    /// Whether a clause of this status writes a term.
    pub fn runs(self) -> bool {
        matches!(self, Status::Exact | Status::Ambiguous)
    }

    /// The worse of two statuses of a clause with a stash meaning.
    fn worse(self, other: Status) -> Status {
        let rank = |s: Status| match s {
            Status::Exact => 0,
            Status::Ambiguous => 1,
            Status::Unsupported => 2,
            Status::ListingOnly | Status::Disabled => 3,
        };
        if rank(other) > rank(self) {
            other
        } else {
            self
        }
    }
}

/// How far the text promises the site's item predicate (C113).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fidelity {
    Exact,
    Ambiguous,
    Partial,
}

/// One clause of the site's search, as the report prints it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Clause {
    /// Where it stands in the site's request: `url.league`, `status`,
    /// `term`, `name`, `type`, `<group>.<filter>`, `stats.<n>` a stat
    /// group, `stats.<n>.<m>` a filter of it, `sort`, or a key no row
    /// names.
    pub at: String,
    /// What the site wrote for it.
    pub site: Json,
    /// The catalogue's rows read for it, the deciding one first.
    pub rows: Vec<String>,
    pub status: Status,
    /// The text written for it, as the canonical text prints it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    /// The path of its term in the query (`tree.rs`); `""` the root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The clause's other reading (C119), where its row carries one and
    /// the clause has the shape it was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<Reading>,
}

/// The catalogue row of a clause that matches nothing, a range that runs
/// backwards: what tells such a clause apart, never its term.
pub const INVERTED: &str = "query.inverted";

/// The catalogue row of a Base naming a map's tier (`tier_of`), which
/// reads it in place of `query.type`.
const MAP_BASE: &str = "query.type.map";

/// What the report says of a clause whose `max` of 0 its row reads as no
/// bound (the module doc).
pub const MAX_ZERO: &str =
    "a maximum of 0 is no bound, as the site reads it on this filter: no maximum is compared";

/// What the report says of a clause whose `max` of 0 its row reads as
/// leaving a `min` beside it out (the module doc), where one was there.
pub const MAX_ZERO_ALONE: &str = "a maximum of 0 leaves the minimum beside it out, as the site reads it on this filter: the maximum alone is compared";

/// What the report says of a clause whose `max` of 0 its row reads as no
/// two sockets linked (the module doc).
pub const MAX_ZERO_UNLINKED: &str = "a maximum of 0 is no two sockets linked, as the site reads it on this filter: an item whose largest link group is one socket meets it";

/// What the report says beside [`MAX_ZERO_UNLINKED`] where the `max` of 0
/// stands alone, and an item with no socket is the one the site has not
/// been asked about.
pub const MAX_ZERO_UNLINKED_OPEN: &str = "whether an item with no socket meets a maximum of 0 the site has not shown: read the other way, it does";

/// What a `max` of 0 its row reads as no two sockets linked writes beside
/// the rest of the clause: the item's largest link group one socket at
/// most (T51, `sockets.rs`: `links`), which an item with none lacks.
const UNLINKED: &str = "links<=1";

/// Its other reading where the `max` of 0 stands alone (C119): an item
/// with no link group meets it too, which no capture shows either way.
const UNLINKED_OTHER: &str = "(({term}) or -has:links)";

/// What the report says of a clause with a `max` of 0 on a filter whose
/// row gives no reading of it (the module doc): compared as written, and
/// ambiguous, since the site reads such a maximum its own way on each
/// filter asked (T38, T43; #309).
pub const MAX_ZERO_UNREAD: &str = "a maximum of 0 is compared as written; the site reads a maximum of 0 its own way on each filter asked, and how it reads this one is not known";

/// A clause with a `max` of 0 its row does not read ([`MAX_ZERO_UNREAD`]):
/// ambiguous, its matching unchanged. A clause that does not run keeps
/// its status.
fn unread_zero(landed: &mut Landed) {
    if landed.status == Status::Exact {
        landed.status = Status::Ambiguous;
    }
    landed.notes.push(MAX_ZERO_UNREAD.to_string());
}

impl Clause {
    /// Whether the clause matches nothing ([`INVERTED`]).
    pub fn matches_nothing(&self) -> bool {
        self.rows.iter().any(|r| r == INVERTED)
    }
}

/// An ambiguous clause's other reading (C119): the fragment the clause
/// would be read as the other way, and the path of the conjunct of the
/// query it stands in for, the clause's own.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reading {
    /// The fragment, as the canonical text prints it.
    pub text: String,
    /// The path of the conjunct it replaces; `""` the root.
    pub path: String,
    #[serde(skip)]
    pub node: Node,
}

/// A site search translated: the query text and its tree, the report, and
/// the scope the URL carried.
#[derive(Debug, Clone, Serialize)]
pub struct Translation {
    pub source: Source,
    /// The realm a URL names, which is the search's scope (C96); none for
    /// an id or JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// The canonical text, parsed and bound by this build.
    pub text: String,
    #[serde(serialize_with = "tree_json")]
    pub tree: Node,
    pub clauses: Vec<Clause>,
    /// The `at` of every unsupported clause.
    pub remainder: Vec<String>,
    pub fidelity: Fidelity,
    /// The catalogue's version, the stat table's and the forms table's,
    /// for the basis (C98).
    pub catalogue: u32,
    pub stats: String,
    pub forms: u32,
    /// The site search as it was read, nulls and all: what its link asks
    /// the site (C195, `trade::link`), never what the text says.
    #[serde(skip)]
    pub asked: Decoded,
}

/// Whether a clause's `at` is the query object's, not a key beside it or
/// the league: where a clause of it did not run here, it runs at the
/// site, which its link asks the query as it was asked (C195).
pub fn of_query(at: &str) -> bool {
    !at.starts_with(ENVELOPE) && !at.starts_with("url.")
}

/// The `at` of a key beside the query object: `envelope.<key>`.
const ENVELOPE: &str = "envelope.";

fn tree_json<S: serde::Serializer>(tree: &Node, s: S) -> Result<S::Ok, S::Error> {
    crate::json::to_json(tree).serialize(s)
}

fn trade(message: impl Into<String>) -> LanguageError {
    LanguageError::new(ErrorKind::Trade, message)
}

/// The site stats an item's line under one hash category displays as:
/// each stat whose group a bound on it sums selects the line — its one
/// text, its ` (Local)` dropped, or a form of it the bound sums, with the
/// text or against it (`Shown::sums`) — each display read as a clause reads it
/// ([`Shown::of`]: a digit its text writes a number of the line)
/// and compared as the group compares a template, the sign before a `#`
/// dropped (`template::unsigned`) and case aside (`bind::folded`); in the
/// stat table's order. A stat of several texts is none: the translation
/// lands no line for it (`stat.text.two`). What `show` asks the
/// translation of, so a line on an item and a filter on its stat name one
/// value. Made once in a process from the texts, a fast finder: building
/// it from every stat's translated group took some 9 s in a release
/// build, so instead `show.rs`'s
/// `a_lines_value_is_the_translations_for_every_stat_it_displays_as`
/// holds it to the translation's own trees over the whole table.
pub(crate) fn displayed_as(category: &str, template: &str) -> Vec<&'static str> {
    type Index = HashMap<(&'static str, String), Vec<&'static str>>;
    static INDEX: std::sync::LazyLock<Option<Index>> = std::sync::LazyLock::new(|| {
        let stats = stats::table().ok()?;
        let forms = forms::table().ok()?;
        let key = |text: &str| -> Option<String> {
            let fixed = template::unsigned(&Shown::of(text).template).ok()?;
            Some(crate::bind::folded(&fixed))
        };
        let mut index: Index = HashMap::new();
        for (category, id, texts) in stats.entries() {
            let [site_text] = texts else {
                continue;
            };
            let own = site_text.strip_suffix(forms::LOCAL).unwrap_or(site_text);
            let shown = Shown::of(own);
            let summed = forms
                .of(site_text)
                .known
                .into_iter()
                .filter(|form| shown.sums(form) != Summed::Not)
                .map(|form| form.text);
            let mut keys: Vec<String> = std::iter::once(own.to_string())
                .chain(summed)
                .filter_map(|text| key(&text))
                .collect();
            keys.dedup();
            for k in keys {
                let ids = index.entry((category, k)).or_default();
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        Some(index)
    });
    INDEX
        .as_ref()
        .and_then(|index| {
            let category = stats::HASH_CATEGORIES.iter().find(|c| **c == category)?;
            index.get(&(*category, crate::bind::folded(template)))
        })
        .cloned()
        .unwrap_or_default()
}

/// A decoded site search to its translation. An error is a table this
/// build ships that does not load, or a translation that broke its own
/// guard — a build defect, said, never a partial answer.
pub fn translate(decoded: &Decoded) -> Result<Translation, LanguageError> {
    translate_in(decoded, None)
}

/// [`translate`], for a search that runs in `realm`: whoever runs the
/// text it writes says where. In PoE2 a filter the site reads at 20 %
/// quality lands the value at the item's own quality (`Translator::land`);
/// elsewhere, over every realm and where none is stated, the realm changes
/// nothing.
pub fn translate_in(
    decoded: &Decoded,
    realm: Option<&Realm>,
) -> Result<Translation, LanguageError> {
    let asked = decoded.clone();
    // a key a site object sends null is absent (u059), said once, here,
    // before anything reads a key: every reader below meets the query as if
    // the key were never sent
    let decoded = &Decoded {
        query: absent_nulls(&decoded.query),
        sort: decoded
            .sort
            .as_ref()
            .filter(|s| !s.is_null())
            .map(absent_nulls),
        beside: decoded
            .beside
            .iter()
            .filter(|(_, v)| !v.is_null())
            .map(|(k, v)| (k.clone(), absent_nulls(v)))
            .collect(),
        ..decoded.clone()
    };
    let catalogue = catalogue::catalogue().map_err(|e| trade(e.to_string()))?;
    let stats = stats::table().map_err(|e| trade(e.to_string()))?;
    let totals = totals::table().map_err(|e| trade(e.to_string()))?;
    let forms = forms::table().map_err(|e| trade(e.to_string()))?;
    let mut t = Translator {
        catalogue,
        stats,
        totals,
        forms,
        clauses: Vec::new(),
        own: Vec::new(),
        pieces: Vec::new(),
        pending: Vec::new(),
        defences: decoded.defences,
        poe2: realm.is_some_and(|realm| properties::is_poe2(realm.as_str())),
    };
    if let Some(league) = &decoded.league {
        t.input("url.league", "url.league", &Json::String(league.clone()))?;
    }
    let Json::Object(query) = &decoded.query else {
        return Err(trade("the query is not an object"));
    };
    for key in ["status", "term", "name", "type"] {
        if let Some(value) = query.get(key) {
            t.top(key, value)?;
        }
    }
    if let Some(filters) = query.get("filters") {
        t.filters(filters)?;
    }
    if let Some(groups) = query.get("stats") {
        match groups {
            Json::Array(groups) => {
                for (n, group) in groups.iter().enumerate() {
                    t.group(n, group)?;
                }
            }
            other => t.unknown("stats", other, "its value is no list of groups")?,
        }
    }
    for (key, value) in query {
        if !matches!(
            key.as_str(),
            "status" | "term" | "name" | "type" | "filters" | "stats"
        ) {
            t.unknown(key, value, "no row names this key")?;
        }
    }
    if let Some(sort) = &decoded.sort {
        t.reported("sort", sort, "query.sort", None)?;
    }
    for (key, value) in &decoded.beside {
        t.unknown(
            &format!("{ENVELOPE}{key}"),
            value,
            "no row names this key beside the query",
        )?;
    }
    t.finish(
        decoded,
        asked,
        catalogue.version(),
        stats.version(),
        forms.version(),
    )
}

/// A site object with every key sent null taken out, at every depth; an
/// array's elements are kept where they stand, a null among them read as
/// what it is.
fn absent_nulls(value: &Json) -> Json {
    match value {
        Json::Object(o) => Json::Object(
            o.iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k.clone(), absent_nulls(v)))
                .collect(),
        ),
        Json::Array(a) => Json::Array(a.iter().map(absent_nulls).collect()),
        other => other.clone(),
    }
}

/// What a clause owns of the tree, for the guard.
#[derive(Debug, Clone, PartialEq)]
enum Own {
    /// A path, once the root is laid out; `parent` the group clause it
    /// lies strictly under, if any.
    Path { parent: Option<usize> },
    /// A group that writes no node of its own: `and`, `if`, and any group
    /// with no filter the site leaves enabled.
    Conjuncts,
    /// A condition inside `sum( … )`, which takes no path.
    InsideSum,
    /// A filter of a group that matches nothing whatever it holds
    /// (`query.inverted`): it runs, and writes no node of its own.
    Emptied,
    /// A clause that does not run.
    Nothing,
}

/// A conjunct of the query, and the clauses that own its nodes, each at a
/// path relative to it (`""` the piece itself).
struct Piece {
    node: Node,
    owners: Vec<(usize, String)>,
}

/// A clause as its row reads it, before it is placed.
struct Landed {
    status: Status,
    rows: Vec<String>,
    notes: Vec<String>,
    node: Option<Node>,
    /// Its row's other reading, as far as the clause fills it (C119).
    reading: Option<Pending>,
}

/// An other reading as a row writes it (C119), with what the clause has
/// filled of it so far; `{term}` is filled once the clause's node stands
/// in the query (`finish`).
#[derive(Debug, Clone)]
struct Pending {
    template: String,
    fills: HashMap<String, String>,
}

impl Pending {
    /// A row's reading, what fills its placeholders so far beside it.
    fn of(row: &Row, fills: impl IntoIterator<Item = (&'static str, String)>) -> Option<Pending> {
        Some(Pending {
            template: row.other.clone()?,
            fills: fills.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
        })
    }
}

/// A stat filter, read: what each group takes of it.
struct StatRead {
    at: String,
    site: Json,
    landed: Landed,
    /// The stat on the item at all — its line over every form, `has:` a
    /// value — for `if` and a weighted sum.
    presence: Option<Node>,
    /// The stat's value, as a bound on it compares it (`stat_value`; a
    /// total's computed value); none for a text with no `#`.
    value: Option<ValueRef>,
    /// What stands beside a bound that admits zero, since a sum of
    /// nothing is zero and the site's stat of nothing meets no bound: the
    /// line its value sums, a total's `has:`.
    guard: Option<Node>,
    /// Its name in a note ([`filter_named`]), read whether it
    /// runs or not; none where its id has no one text. A note names it by
    /// [`Other`] alone.
    named: Option<String>,
    bounded: bool,
    /// The weight as the site sent it, read in a weighted group alone and
    /// there by [`weights`], where `Translator::group` orders it.
    weight: Option<Json>,
}

/// Another clause of the search, as a note names it (#421): a filter by
/// its text and category, and as a filter of its group where its id has
/// no one text; a group, from one of its own filters, as its group. Never
/// by its place in the site's query, which a frontend that draws the
/// search as lines of its own has no way to find, and which is not its
/// line's where an empty group stands before it; nor by its id, which can
/// be shaped like a place. Every note that speaks of another clause takes
/// its words from here. A note never names a clause's place: one about its
/// own clause says "this filter", "this key" or "its value", its place
/// printed on its line, and may echo a value the site sent in that same
/// clause (a stat's id, a total's name, a text), which is the reader's
/// own input and what they need to act on.
enum Other<'r> {
    Filter(&'r StatRead),
    Group,
}

impl Other<'_> {
    fn named(&self) -> String {
        match self {
            Other::Filter(StatRead {
                named: Some(named), ..
            }) => format!("its filter {named}"),
            Other::Filter(_) => "a filter of it".to_string(),
            Other::Group => "its group".to_string(),
        }
    }
}

/// A stat filter's name in a note ([`Other`]), read from its id's entry
/// alone (`Translator::stat` looks it up once), whatever else the filter
/// carries and whether it runs or not: the site's one text for it, quoted,
/// and its category (`pseudo` the totals table's text); none where its id
/// has no one text.
fn filter_named(
    id: Option<&str>,
    total: Option<&(String, Option<String>)>,
    texts: Option<&[String]>,
) -> Option<String> {
    let (category, _) = id?.split_once('.')?;
    let text = match category {
        "pseudo" => total?.1.as_ref()?,
        _ => match texts? {
            [text] => text,
            _ => return None,
        },
    };
    Some(format!("{} ({category})", print::quoted_text(text)))
}

/// How a line's two eldritch forms open: the line under an eldritch
/// influence, which the site counts as the line and which a `not` on its
/// id does not always exclude (`search/pseudo-stats/README.md`, round
/// four).
const ELDRITCH: [&str; 2] = [
    "While a Unique Enemy is in your Presence, ",
    "While a Pinnacle Atlas Boss is in your Presence, ",
];

/// Whether a group of `kind` reads its filters' presence beside them.
fn presence_too(kind: &str) -> bool {
    matches!(kind, "if" | "weight" | "weight2")
}

/// A stat filter's own keys and its value's, read (C113): the value, or none
/// where it is absent or null.
fn read_stat<'j>(filter: &'j Json, kind: &str) -> Result<Option<&'j Map<String, Json>>, String> {
    read(Some(filter), &STAT_FILTER)?;
    read(filter.get("value"), stat_value_keys(kind)).map_err(|why| format!("its value: {why}"))
}

struct Translator<'a> {
    catalogue: &'a Catalogue,
    stats: &'a StatTable,
    totals: &'a TotalsTable,
    forms: &'a FormsTable,
    clauses: Vec<Clause>,
    own: Vec<Own>,
    pieces: Vec<Piece>,
    /// Each clause's other reading, as its row reads it (C119).
    pending: Vec<Option<Pending>>,
    /// The envelope's reading of the four defence filters (C142).
    defences: Defences,
    /// Whether the search runs in PoE2, where no value at 20 % quality is
    /// known (C93).
    poe2: bool,
}

/// The site's four defence filters, whose reading the envelope names
/// (C142): each lands its `.q20` field, or under `displayed` the field of
/// the same name without it.
const DEFENCE_ROWS: [&str; 4] = [
    "armour_filters.ar",
    "armour_filters.ev",
    "armour_filters.es",
    "armour_filters.ward",
];

/// The field that reads `field`'s value at the item's own quality, where
/// `field` reads it at 20 %: `armour` of `armour.q20`, `pseudo.dps` of
/// `pseudo.dps_q20`.
fn at_own_quality(field: &str) -> Option<&str> {
    field
        .strip_suffix(".q20")
        .or_else(|| field.strip_suffix("_q20"))
}

/// What a filter the site reads at 20 % quality says of itself in PoE2, in
/// a player's words: the window draws it by the filter.
const POE2_OWN_QUALITY: &str = "In Path of Exile 2 this asks the value at the item's own quality: what 20% quality would make it is not known.";

/// What fills a placeholder (the catalogue's header).
enum Fill {
    Text(String),
    Number(Number),
    Name(String),
    Made(String),
    /// `{bounds}` on a value a stat filter names with no bound: the term
    /// `X{bounds}` is `has:X`, the value's presence (C113, C94).
    Presence,
}

impl Fill {
    fn written(&self) -> String {
        match self {
            Fill::Text(t) => print::quoted_text(t),
            Fill::Number(n) => print::number_text(*n),
            Fill::Name(n) | Fill::Made(n) => n.clone(),
            Fill::Presence => String::new(),
        }
    }
}

/// A row's `lands` filled: the text, or none where the clause fills none
/// of the row's placeholders and so states nothing.
fn fill(lands: &str, get: &dyn Fn(&str) -> Option<Fill>) -> Option<String> {
    let mut seen = 0;
    let mut filled = 0;
    let text = fill_sequence(lands, get, &mut seen, &mut filled);
    (seen == 0 || filled > 0).then_some(text)
}

/// The terms of a sequence, split where whitespace stands outside quotes
/// and parentheses; a call's inside, `linked( … )` or `line( … )`, filled
/// as a sequence of its own.
fn fill_sequence(
    text: &str,
    get: &dyn Fn(&str) -> Option<Fill>,
    seen: &mut usize,
    filled: &mut usize,
) -> String {
    let mut out: Vec<String> = Vec::new();
    for token in terms(text) {
        let call = token
            .find('(')
            .filter(|open| {
                *open > 0
                    && token[..*open].bytes().all(|b| b.is_ascii_alphabetic())
                    && token.ends_with(')')
            })
            .map(|open| (&token[..open], &token[open + 1..token.len() - 1]));
        if let Some((name, inside)) = call {
            let inside = fill_sequence(inside, get, seen, filled);
            if !inside.is_empty() {
                out.push(format!("{name}({inside})"));
            }
            continue;
        }
        let names = placeholders(token);
        if names.is_empty() {
            out.push(token.to_string());
            continue;
        }
        *seen += names.len();
        let values: Vec<Option<Fill>> = names.iter().map(|n| get(n)).collect();
        let present = values.iter().filter(|v| v.is_some()).count();
        *filled += present;
        // a term needs all it names
        if present < names.len() {
            continue;
        }
        let presence = values.iter().any(|v| matches!(v, Some(Fill::Presence)));
        let written = if presence {
            format!("has:{token}")
        } else {
            token.to_string()
        };
        out.push(substituted(&written, &|name| {
            names
                .iter()
                .position(|n| *n == name)
                .and_then(|at| values[at].as_ref())
                .map(Fill::written)
                .unwrap_or_default()
        }));
    }
    out.join(" ")
}

/// A term with each placeholder replaced by what fills it, in one pass
/// from the left, so that what fills one is never read for another.
fn substituted(term: &str, with: &dyn Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(term.len());
    let mut rest = term;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&with(&rest[open + 1..open + close]));
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}

/// The whitespace-separated terms of a text at its own level: quotes and
/// parentheses hold what is inside them.
fn terms(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut quoted, mut escaped) = (0i32, false, false);
    let mut start = None;
    for (at, c) in text.char_indices() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            '(' => depth += 1,
            ')' => depth -= 1,
            c if c.is_whitespace() && depth == 0 => {
                if let Some(s) = start.take() {
                    out.push(&text[s..at]);
                }
                continue;
            }
            _ => {}
        }
        if start.is_none() {
            start = Some(at);
        }
    }
    if let Some(s) = start {
        out.push(&text[s..]);
    }
    out
}

/// The placeholders a term writes, `{bounds}` and its kin, in order.
fn placeholders(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        out.push(&after[..close]);
        rest = &after[close + 1..];
    }
    out
}

/// A number the site sent, as the search reads one written
/// (`exact::read_number`, over the literal the JSON holds): none for a
/// value absent or null. A text in quotes that would be a number the rule
/// reads (`"80"`) is refused by [`quoted`], which says to write it
/// without them; any other value outside the rule, a number or not, by
/// one error naming what was sent and saying the rule. A form's box the
/// rule refuses is sent as its text (the window's fold), so a person meets
/// the rule beside what they typed.
fn number(value: Option<&Map<String, Json>>, key: &str) -> Result<Option<Number>, String> {
    let sent = match value.and_then(|v| v.get(key)) {
        None | Some(Json::Null) => return Ok(None),
        Some(Json::String(text)) if exact::read_number(text).is_some() => {
            return Err(quoted(&format!("`{key}` is"), text));
        }
        Some(Json::Number(n)) => {
            let literal = n.to_string();
            if let Some(read) = exact::read_number(&literal) {
                return Ok(Some(read));
            }
            literal
        }
        Some(other) => other.to_string(),
    };
    Err(format!(
        "`{key}` is {sent}, no number the search reads: {}",
        exact::NUMBER_RULE
    ))
}

/// The refusal of a number the site's JSON holds in quotes, `text`, after
/// `what` (`` `min` is ``): the remedy, the number written without them.
fn quoted(what: &str, text: &str) -> String {
    format!("{what} \"{text}\", a number in quotes: write it as {text}, without them")
}

/// `{bounds}`, the one maker of a bound's text: `>=min`, `<=max` or
/// `=min..max`, as a person types it, or none where the clause has neither.
fn bounds(min: Option<Number>, max: Option<Number>) -> Option<String> {
    let n = print::number_text;
    match (min, max) {
        (None, None) => None,
        (Some(a), None) => Some(format!(">={}", n(a))),
        (None, Some(b)) => Some(format!("<={}", n(b))),
        (Some(a), Some(b)) => Some(format!("={}..{}", n(a), n(b))),
    }
}

/// What a bound compares a value with: `>=min`, `<=max` or `=min..max`,
/// none where the clause has neither — the one maker of a comparison from
/// the site's bounds, a stat's sum's and a weighted sum's.
fn bounds_of(min: Option<Number>, max: Option<Number>) -> Option<(Op, Value)> {
    match (min, max) {
        (None, None) => None,
        (Some(a), None) => Some((Op::Ge, Value::Number(a))),
        (None, Some(b)) => Some((Op::Le, Value::Number(b))),
        (from, to) => Some((Op::Eq, Value::Range { from, to })),
    }
}

/// The band a bound on a defence at 20 % quality puts at stake (C119):
/// `{inside}`, the items the bound holds that the site's figure may put
/// outside it, and `{outside}`, those it leaves out that the site's may
/// put in. The site's figure and the field are whole numbers, one apart at
/// most, and equal where the q20 rule reads the display — at 20 % quality
/// or more, or under the enchant that takes quality out of defences
/// (`properties.rs`, S26) — so the band is the whole figures that can meet
/// the bound, on an item whose figure is converted: a minimum `m` holds
/// `ceil(m)` inside and `ceil(m)-1` outside, a maximum `M` `floor(M)` and
/// `floor(M)+1`; where no whole figure meets the bounds (`min` 100.2 with
/// `max` 100.8) nothing is at stake, and both are `false()`. None where the
/// clause has no bound, or where a step of one would leave the search's
/// rule for a number.
fn band(field: &str, min: Option<Number>, max: Option<Number>) -> Option<(String, String)> {
    let whole = |n: Number, up: bool| {
        let r = Ratio::of(Exact::of(n.as_f64()));
        if up { r.ceil() } else { r.floor() }
    };
    let (low, high) = (min.map(|m| whole(m, true)), max.map(|m| whole(m, false)));
    if low.is_none() && high.is_none() {
        return None;
    }
    if matches!((low, high), (Some(a), Some(b)) if a > b) {
        return Some(("false()".to_string(), "false()".to_string()));
    }
    let mut inside: Vec<i128> = low.into_iter().chain(high).collect();
    inside.dedup();
    let outside: Vec<i128> = low
        .map(|a| a - 1)
        .into_iter()
        .chain(high.map(|b| b + 1))
        .collect();
    let equal = |values: &[i128]| -> Option<String> {
        let terms = values
            .iter()
            .map(|v| {
                let text = v.to_string();
                exact::reads(&text).then(|| format!("{field}={text}"))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(terms.join(" or "))
    };
    // converted: under 20 % quality, and under no enchant that drops it
    let mut converted = vec![format!("-quality>={}", crate::properties::Q20)];
    // the enchant as the q20 rule finds it, by its one spelling
    converted.extend(crate::defences::quality_droppers().into_iter().map(|text| {
        let line = crate::group::line_exactly(text, true, crate::group::LineKind::Any);
        format!("-{}", print::print(&line))
    }));
    let converted = converted.join(" ");
    Some((
        format!("({converted} ({}))", equal(&inside)?),
        format!("({converted} ({}))", equal(&outside)?),
    ))
}

/// Whether a pair runs backwards: a minimum above its maximum, which the
/// site answers with no results (`query.inverted`, T35).
fn inverted(min: Option<Number>, max: Option<Number>) -> bool {
    matches!((min, max), (Some(a), Some(b)) if a.as_f64() > b.as_f64())
}

/// What the report says of a pair that runs backwards, after its row's
/// sentence: the pair.
fn backwards(min: Option<Number>, max: Option<Number>) -> String {
    let n = |b: Option<Number>| b.map(print::number_text).unwrap_or_default();
    format!("its minimum {} is above its maximum {}", n(min), n(max))
}

/// A value bounded by a pair as a ranged filter of the site bounds the
/// value its row lands (`{bounds}`), for a ranged line that is no filter
/// of the site, a window's own, so that it bounds as the site's lines do.
#[derive(Debug, Clone, PartialEq)]
pub struct Between {
    /// The term, bound: `field>=min`, `field<=max` or `field=min..max`,
    /// and `false()` where the pair runs backwards (`inverted`).
    pub node: Node,
    /// What is said of the line: nothing, or, where the pair runs
    /// backwards, [`MATCHES_NOTHING`] and the pair. Never the site's
    /// sentence for such a pair, which the site has no filter to say.
    pub notes: Vec<String>,
}

/// What [`between`] says of a pair that runs backwards, before the pair:
/// the line's own, which claims nothing of the site.
pub const MATCHES_NOTHING: &str = "A minimum above its maximum matches nothing.";

/// `field` between `min` and `max` ([`Between`]): none where the pair has
/// neither. A comparison of the field is bound first, whatever the pair —
/// the minimum's as `{bounds}` writes it, else the maximum's, else one
/// with 0 — so a field is taken exactly where an ordered comparison of
/// it is, and one the language does not compare is that comparison's
/// error, a backwards pair's and an empty one's too; the term is the
/// text `{bounds}` writes after the field, parsed and bound as a
/// clause's is.
pub fn between(
    field: &str,
    min: Option<Number>,
    max: Option<Number>,
) -> Result<Option<Between>, LanguageError> {
    let compared = bounds(min, None)
        .or_else(|| bounds(None, max))
        .unwrap_or_else(|| ">=0".to_string());
    bind::parse_query(&format!("{field}{compared}"))?;
    if inverted(min, max) {
        return Ok(Some(Between {
            node: Node::Const(false),
            notes: vec![MATCHES_NOTHING.to_string(), backwards(min, max)],
        }));
    }
    let Some(bounds) = bounds(min, max) else {
        return Ok(None);
    };
    let query = bind::parse_query(&format!("{field}{bounds}"))?;
    Ok(Some(Between {
        node: query.tree().clone(),
        notes: Vec::new(),
    }))
}

/// One display of a stat, as a line's group names it: its template, a
/// number its text writes as a digit a `#` of it like any other
/// (`stat.text.numbers`: a written digit is a number of the line), and the
/// slots of the `#`s the site's text has, counting from 1 — the numbers a
/// bound compares.
#[derive(Clone)]
struct Shown {
    template: String,
    open: Vec<usize>,
}

impl Shown {
    fn of(text: &str) -> Shown {
        let (template, fixed) = template::fixed(text);
        let open = (1..=fixed.len())
            .filter(|n| fixed[n - 1].is_none())
            .collect();
        Shown { template, open }
    }

    /// Whether the text writes a number as a digit (`stat.text.numbers`).
    fn writes_a_digit(&self) -> bool {
        self.open.len() < template::slots(&self.template).count
    }

    /// How a bound on the stat whose text this is sums `form`: as its
    /// kind says ([`Kind::summed`]), but a form below nothing is summed
    /// against the text only where the text leaves one number open and
    /// the form leaves open that same one. Which of several numbers a
    /// word turns below nothing the forms table does not say, nor what a
    /// form that hides the number stands for: there the form is one no
    /// sum holds, as a numberless one is. The one reading of it, for a
    /// stat's value (`Translator::stat`) and for the displays `show` finds
    /// a stat by (`displayed_as`).
    fn sums(&self, form: &forms::Form) -> Summed {
        match form.kind.summed() {
            Summed::Against if self.open.len() != 1 || Shown::of(&form.text).open != self.open => {
                Summed::Not
            }
            how => how,
        }
    }

    /// Displays as the conditions of one line's group: the one alone,
    /// `"T"`, or each an alternative, `("T" or "F")`.
    fn alternatives(all: &[Shown]) -> String {
        let one = |s: &Shown| print::quoted_text(&s.template);
        match all {
            [only] => one(only),
            _ => format!("({})", all.iter().map(one).collect::<Vec<_>>().join(" or ")),
        }
    }
}

/// A site object where it stands, read: a key it carries that no list
/// here names is unsupported by name (C113), but one sent null, which is
/// absent (u059), and so is anything but an object; a value absent or null
/// is an empty one.
fn read<'j>(
    value: Option<&'j Json>,
    keys: &[&str],
) -> Result<Option<&'j Map<String, Json>>, String> {
    match value {
        None | Some(Json::Null) => Ok(None),
        Some(Json::Object(o)) => {
            // a key sent null is absent, whatever its name (u059: the site
            // posts a socket filter's unset `a` and `d` null)
            let strays: Vec<String> = o
                .iter()
                .filter(|(k, v)| !v.is_null() && !keys.contains(&k.as_str()))
                .map(|(k, _)| format!("`{k}`"))
                .collect();
            if strays.is_empty() {
                Ok(Some(o))
            } else {
                Err(format!(
                    "it carries {}, which no row reads",
                    strays.join(", ")
                ))
            }
        }
        Some(other) => Err(format!("{other} is no object")),
    }
}

/// The site's `disabled` mark, read before anything else of its clause:
/// a clause it marks is disabled whatever else it carries.
fn disabled(value: &Json) -> Result<bool, String> {
    match value.get("disabled") {
        None | Some(Json::Null) | Some(Json::Bool(false)) => Ok(false),
        Some(Json::Bool(true)) => Ok(true),
        Some(other) => Err(format!("its `disabled` is {other}, no yes or no")),
    }
}

/// The keys each site object reads (C113): a filter group's, a filter's by
/// its row's shape, a stat group's and its value's, a stat filter's and
/// its value's, the weight only in a weighted sum.
const FILTER_GROUP: [&str; 2] = ["filters", "disabled"];
const STAT_GROUP: [&str; 4] = ["type", "filters", "value", "disabled"];
const GROUP_VALUE: [&str; 2] = ["min", "max"];
const STAT_FILTER: [&str; 3] = ["id", "value", "disabled"];

/// The keys a socket filter's value reads: its bounds, then each socket
/// word's key in the table's order (`sockets.rs`).
const SOCKET_BOUNDS: [&str; 2 + SOCKET_WORDS.len()] = {
    let mut out = [""; 2 + SOCKET_WORDS.len()];
    out[0] = "min";
    out[1] = "max";
    let mut i = 0;
    while i < SOCKET_WORDS.len() {
        out[2 + i] = SOCKET_WORDS[i].key;
        i += 1;
    }
    out
};
const SOCKET_FILTER: [&str; 3 + SOCKET_WORDS.len()] = {
    let mut out = [""; 3 + SOCKET_WORDS.len()];
    let mut i = 0;
    while i < SOCKET_BOUNDS.len() {
        out[i] = SOCKET_BOUNDS[i];
        i += 1;
    }
    out[SOCKET_BOUNDS.len()] = "disabled";
    out
};

fn filter_keys(shape: &str) -> &'static [&'static str] {
    match shape {
        "option" => &["option", "disabled"],
        "minmax" => &["min", "max", "disabled"],
        "sockets" => &SOCKET_FILTER,
        "minmax_option" => &["min", "max", "option", "disabled"],
        _ => &["disabled"],
    }
}

/// The keys a stat group's own value takes, by its `kind`: the bounds only
/// a count or a weighted sum reads. Public, as [`stat_value_keys`] is, so
/// a form's fold drops a bound its group's type does not take by this list.
pub fn group_value_keys(kind: &str) -> &'static [&'static str] {
    match kind {
        "count" | "weight" | "weight2" => &GROUP_VALUE,
        _ => &[],
    }
}

/// The keys a stat filter's value takes in a group of `kind`: the weight
/// only in a weighted sum. Public so a form's fold drops what a group's
/// type does not take by this list, never a copy of it.
pub fn stat_value_keys(kind: &str) -> &'static [&'static str] {
    match kind {
        "weight" | "weight2" => &["min", "max", "option", "weight"],
        _ => &["min", "max", "option"],
    }
}

impl Translator<'_> {
    fn row(&self, key: &str) -> Result<&Row, LanguageError> {
        self.catalogue
            .row(key)
            .ok_or_else(|| trade(format!("the trade catalogue has no row `{key}`")))
    }

    fn note_of(&self, key: &str) -> Result<Vec<String>, LanguageError> {
        Ok(self.row(key)?.says.iter().cloned().collect())
    }

    /// A clause whose pair runs backwards (`query.inverted`): `false()`
    /// beside what the clause still reads — `kept`, its status, rows and
    /// notes, which under `if` are its presence's, so a text two ids share
    /// stays ambiguous — with the row's
    /// sentence and the pair. Its other reading, if it had one, is gone:
    /// nothing is at stake where nothing matches.
    fn nothing(
        &self,
        kept: Landed,
        min: Option<Number>,
        max: Option<Number>,
    ) -> Result<Landed, LanguageError> {
        let Landed {
            status,
            mut rows,
            notes: mut kept_notes,
            ..
        } = kept;
        kept_notes.extend(self.note_of(INVERTED)?);
        let mut notes = kept_notes;
        notes.push(backwards(min, max));
        rows.push(INVERTED.to_string());
        Ok(Landed {
            status,
            rows,
            notes,
            node: Some(Node::Const(false)),
            reading: None,
        })
    }

    /// What a clause that matches nothing keeps of `rows` alone: exact,
    /// none of their sentences, since nothing they read is in play.
    fn bare(rows: Vec<String>) -> Landed {
        Landed {
            status: Status::Exact,
            rows,
            notes: Vec::new(),
            node: None,
            reading: None,
        }
    }

    /// A clause, recorded: its index.
    fn push(&mut self, at: &str, site: &Json, landed: &Landed, own: Own) -> usize {
        self.clauses.push(Clause {
            at: at.to_string(),
            site: site.clone(),
            rows: landed.rows.clone(),
            status: landed.status,
            term: None,
            path: None,
            notes: landed.notes.clone(),
            other: None,
        });
        self.own.push(own);
        // a reading stands in for a node the clause writes; a clause that
        // does not run, or writes none, has none
        self.pending.push(landed.reading.clone().filter(|_| {
            landed.status.runs() && landed.node.as_ref().is_some_and(|n| !is_const(n))
        }));
        self.clauses.len() - 1
    }

    /// A clause that is a conjunct of the query alone.
    fn conjunct(&mut self, at: &str, site: &Json, landed: Landed) {
        let own = if landed.node.is_some() {
            Own::Path { parent: None }
        } else {
            Own::Nothing
        };
        let i = self.push(at, site, &landed, own);
        if let Some(node) = landed.node {
            self.pieces.push(Piece {
                node,
                owners: vec![(i, String::new())],
            });
        }
    }

    /// Unsupported by name (`query.unknown`).
    fn unknown_landed(&self, why: &str) -> Result<Landed, LanguageError> {
        let mut notes = self.note_of("query.unknown")?;
        notes.push(why.to_string());
        Ok(Landed {
            status: Status::Unsupported,
            rows: vec!["query.unknown".to_string()],
            notes,
            node: None,
            reading: None,
        })
    }

    fn unknown(&mut self, at: &str, site: &Json, why: &str) -> Result<(), LanguageError> {
        let landed = self.unknown_landed(why)?;
        self.conjunct(at, site, landed);
        Ok(())
    }

    /// A clause whose row does not run, or one the site disabled: reported.
    fn reported(
        &mut self,
        at: &str,
        site: &Json,
        key: &str,
        status: Option<Status>,
    ) -> Result<(), LanguageError> {
        let row = self.row(key)?;
        let landed = Landed {
            status: status.unwrap_or(Status::of(row.disposition)),
            rows: vec![key.to_string()],
            notes: row.says.iter().cloned().collect(),
            node: None,
            reading: None,
        };
        self.conjunct(at, site, landed);
        Ok(())
    }

    /// A row's text filled and read: the row's status, or unsupported with
    /// the binder's words where the text it makes is refused.
    fn land(&self, key: &str, get: &dyn Fn(&str) -> Option<Fill>) -> Result<Landed, LanguageError> {
        let row = self.row(key)?;
        let mut landed = Landed {
            status: Status::of(row.disposition),
            rows: vec![key.to_string()],
            notes: row.says.iter().cloned().collect(),
            node: None,
            reading: None,
        };
        if !landed.status.runs() {
            return Ok(landed);
        }
        let Some(lands) = &row.lands else {
            return Ok(landed);
        };
        // a value at 20 % quality is asked at the item's own instead where
        // the envelope says so of the defences (C142), exact; and in PoE2,
        // where every item that displays it would be undecided (C93), the
        // row's status kept, since that is not the site's question
        let displayed = self.defences == Defences::Displayed && DEFENCE_ROWS.contains(&key);
        let own = match row.fields.as_slice() {
            [field] if displayed || self.poe2 => at_own_quality(field).map(|own| (field, own)),
            _ => None,
        };
        let lands = match own {
            Some((field, own)) => {
                landed.notes = vec![if displayed {
                    landed.status = Status::Exact;
                    format!(
                        "`{own}` as the item stands, at its own quality: the envelope asks the displayed defences, not the site's reading at 20 %"
                    )
                } else {
                    POE2_OWN_QUALITY.to_string()
                }];
                lands.replace(field.as_str(), own)
            }
            None => lands.clone(),
        };
        let text = fill(&lands, get).unwrap_or_else(|| "true()".to_string());
        // the row's other reading, its placeholders the clause fills as
        // it fills `lands`'s; `{term}` waits for the clause's node (C119)
        landed.reading = row
            .other
            .as_ref()
            .filter(|_| own.is_none())
            .and_then(|template| {
                Pending::of(
                    row,
                    catalogue::PLACEHOLDERS
                        .iter()
                        .filter(|name| template.contains(&format!("{{{name}}}")))
                        .filter_map(|name| get(name).map(|f| (*name, f.written()))),
                )
            });
        match bind::parse_query(&text) {
            Ok(q) => landed.node = Some(q.tree().clone()),
            Err(e) => {
                let mut unknown =
                    self.unknown_landed(&format!("`{text}` is refused: {}", e.message))?;
                unknown.rows.insert(0, key.to_string());
                return Ok(unknown);
            }
        }
        Ok(landed)
    }

    /// The URL's league, a query's `term`, `name` or `type`: a text, or
    /// null, which fills nothing.
    fn input(&mut self, at: &str, key: &str, value: &Json) -> Result<(), LanguageError> {
        let text = match value {
            Json::String(text) => Some(text.clone()),
            Json::Null => None,
            _ => return self.unknown(at, value, &format!("its value is {value}, not a text")),
        };
        // a Base naming a map's tier, and none of its prefixes: the site
        // reads it under the map's prefixed names too (T47), which the
        // row's `prefixes` write
        let key = match &text {
            Some(base) if at == "type" && crate::properties::tier_of(base).is_some() => {
                let map = self.row(MAP_BASE)?;
                if map.prefixes.iter().any(|p| base.starts_with(p.as_str())) {
                    key
                } else {
                    MAP_BASE
                }
            }
            _ => key,
        };
        let mut landed = self.land(key, &|name| match name {
            "value" => text.clone().map(Fill::Text),
            _ => None,
        })?;
        // each prefix the row reads the value under: its text again, the
        // prefix written before the value, one term of alternatives
        let prefixes = self.row(key)?.prefixes.clone();
        if let (Some(text), Some(first)) = (&text, landed.node.clone())
            && landed.status.runs()
            && !prefixes.is_empty()
        {
            let mut nodes = vec![first];
            for prefix in &prefixes {
                let named = self.land(key, &|name| match name {
                    "value" => Some(Fill::Text(format!("{prefix}{text}"))),
                    _ => None,
                })?;
                if !named.status.runs() {
                    self.conjunct(at, value, named);
                    return Ok(());
                }
                nodes.extend(named.node);
            }
            landed.node = Some(Node::Any(nodes));
        }
        self.conjunct(at, value, landed);
        Ok(())
    }

    fn top(&mut self, key: &str, value: &Json) -> Result<(), LanguageError> {
        match key {
            "status" => self.reported("status", value, "query.status", None),
            "term" => self.input("term", "query.term", value),
            _ => {
                let row = format!("query.{key}");
                match value {
                    Json::Object(o) => {
                        if let Err(why) = read(Some(value), &["option", "discriminator"]) {
                            return self.unknown(key, value, &why);
                        }
                        let option = o.get("option").cloned().unwrap_or(Json::Null);
                        self.input(key, &row, &option)?;
                        if let Some(d) = o.get("discriminator").filter(|d| !d.is_null()) {
                            self.reported(
                                &format!("{key}.discriminator"),
                                d,
                                "query.name.discriminator",
                                None,
                            )?;
                        }
                        Ok(())
                    }
                    other => self.input(key, &row, other),
                }
            }
        }
    }

    // ---- filters ---------------------------------------------------------------------------

    fn filters(&mut self, filters: &Json) -> Result<(), LanguageError> {
        let Json::Object(groups) = filters else {
            return self.unknown("filters", filters, "its value is no object of groups");
        };
        // each filter in the catalogue's order of its row; one no row names
        // after every one a row names, by its key
        let order = |key: &str| {
            self.catalogue
                .rows()
                .iter()
                .position(|r| r.key == key)
                .unwrap_or(usize::MAX)
        };
        // a filter, or a group no filter of which can be read: by its key
        // alone, unsupported, its filters beside it
        enum Entry {
            Filter { disabled: bool, why: Option<String> },
            Group(String),
        }
        let mut all: Vec<(usize, String, Json, Entry)> = Vec::new();
        for (group_id, group) in groups {
            // the site's mark first: a disabled group's filters are
            // disabled whatever else it carries
            let (off, why) = match disabled(group) {
                Ok(true) => (true, None),
                Ok(false) => match read(Some(group), &FILTER_GROUP) {
                    Ok(_) => match group.get("filters") {
                        None | Some(Json::Null | Json::Object(_)) => (false, None),
                        Some(other) => {
                            (false, Some(format!("its `filters` is {other}, no object")))
                        }
                    },
                    Err(why) => (false, Some(why)),
                },
                Err(why) => (false, Some(why)),
            };
            if let Some(why) = &why {
                all.push((
                    usize::MAX,
                    group_id.clone(),
                    group.clone(),
                    Entry::Group(why.clone()),
                ));
            }
            if let Some(Json::Object(each)) = group.get("filters") {
                for (id, value) in each {
                    let key = format!("{group_id}.{id}");
                    let why = why
                        .as_ref()
                        .map(|why| format!("{} is unread: {why}", Other::Group.named()));
                    all.push((
                        order(&key),
                        key,
                        value.clone(),
                        Entry::Filter { disabled: off, why },
                    ));
                }
            }
        }
        all.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
        for (_, key, value, entry) in all {
            match entry {
                Entry::Filter { disabled, why } => self.filter(&key, &value, disabled, why)?,
                Entry::Group(why) => self.unknown(&key, &value, &why)?,
            }
        }
        Ok(())
    }

    /// One filter: the site's `disabled` read first, then its group's
    /// reading, its row, and its value by the keys its row's shape reads.
    fn filter(
        &mut self,
        key: &str,
        value: &Json,
        group_disabled: bool,
        group_why: Option<String>,
    ) -> Result<(), LanguageError> {
        let known = self.catalogue.row(key).is_some();
        let off = disabled(value);
        if group_disabled || off == Ok(true) {
            let mut rows = vec!["stats.filter.disabled".to_string()];
            if known {
                rows.insert(0, key.to_string());
            }
            let mut landed = Landed {
                status: Status::Disabled,
                rows,
                notes: self.note_of("stats.filter.disabled")?,
                node: None,
                reading: None,
            };
            landed
                .notes
                .insert(0, "the site sends it disabled".to_string());
            self.conjunct(key, value, landed);
            return Ok(());
        }
        if !known {
            return self.unknown(key, value, "no row names this filter");
        }
        if let Some(why) = group_why {
            return self.unknown_beside(key, value, &why);
        }
        if let Err(why) = off {
            return self.unknown_beside(key, value, &why);
        }
        let row = self.row(key)?;
        if !Status::of(row.disposition).runs() {
            return self.reported(key, value, key, None);
        }
        let shape = row.shape.clone().unwrap_or_default();
        let fields = match read(Some(value), filter_keys(&shape)) {
            Ok(fields) => fields,
            Err(why) => return self.unknown_beside(key, value, &format!("its value: {why}")),
        };
        if shape == "option" {
            return self.option(key, value, fields.and_then(|f| f.get("option")));
        }
        let mut numbers: Vec<(&str, Option<Number>)> = Vec::new();
        let names: &[&str] = if shape == "sockets" {
            &SOCKET_BOUNDS
        } else {
            &["min", "max"]
        };
        for name in names {
            match number(fields, name) {
                Ok(n) => numbers.push((name, n)),
                Err(why) => return self.unknown_beside(key, value, &why),
            }
        }
        // a `max` of 0 read as the row says the site reads it (`max_zero`),
        // before any other reading of the bounds; on any other filter it
        // is compared as written, and the clause is not called the site's
        // ([`MAX_ZERO_UNREAD`])
        let zero = numbers
            .iter()
            .any(|(name, n)| *name == "max" && n.is_some_and(|n| n.as_f64() == 0.0));
        let read_zero = row.max_zero.filter(|_| zero);
        let zero_unread = zero && row.max_zero.is_none();
        let mut zero_notes: Vec<&str> = Vec::new();
        match read_zero {
            Some(MaxZero::NoBound) => {
                numbers.retain(|(name, _)| *name != "max");
                zero_notes.push(MAX_ZERO);
            }
            Some(MaxZero::MaximumAlone) => {
                let before = numbers.len();
                numbers.retain(|(name, n)| *name != "min" || n.is_none());
                if numbers.len() < before {
                    zero_notes.push(MAX_ZERO_ALONE);
                }
            }
            Some(MaxZero::Unlinked) => {
                numbers.retain(|(name, _)| *name != "max");
                zero_notes.push(MAX_ZERO_UNLINKED);
            }
            None => {}
        }
        let n = |name: &str| {
            numbers
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, v)| *v)
        };
        // no two sockets linked is a largest group of one at most, so a
        // `min` above one beside it runs backwards (zf05: 5 and 0, none)
        let unlinked = read_zero == Some(MaxZero::Unlinked);
        let ceiling = if unlinked {
            Some(Number::Int(1))
        } else {
            n("max")
        };
        if inverted(n("min"), ceiling) {
            let shown = if unlinked {
                Some(Number::Int(0))
            } else {
                n("max")
            };
            let mut landed = self.nothing(Self::bare(vec![key.to_string()]), n("min"), shown)?;
            if unlinked {
                landed.notes.push(MAX_ZERO_UNLINKED.to_string());
            }
            if zero_unread {
                unread_zero(&mut landed);
            }
            self.conjunct(key, value, landed);
            return Ok(());
        }
        let made = bounds(n("min"), n("max"));
        let mut landed = self.land(key, &|name| match name {
            "bounds" => made.clone().map(Fill::Made),
            _ => n(name).map(Fill::Number),
        })?;
        landed
            .notes
            .extend(zero_notes.iter().map(|note| note.to_string()));
        if unlinked && landed.status.runs() {
            let largest = bind::parse_query(UNLINKED)
                .map_err(|e| trade(format!("`{UNLINKED}` is refused: {}", e.message)))?
                .tree()
                .clone();
            landed.node = Some(match landed.node.take() {
                None | Some(Node::Const(true)) => largest,
                Some(rest) => Node::All(vec![rest, largest]),
            });
            // nothing beside the `max` of 0 asks for a socket — no `min` and
            // no count of one or more: an item with no socket is the one
            // case no capture shows (T51), which the other reading counts
            if numbers
                .iter()
                .all(|(_, n)| n.is_none_or(|n| n.as_f64() <= 0.0))
            {
                landed.status = landed.status.worse(Status::Ambiguous);
                landed.notes.push(MAX_ZERO_UNLINKED_OPEN.to_string());
                landed.reading = Some(Pending {
                    template: UNLINKED_OTHER.to_string(),
                    fills: HashMap::new(),
                });
            }
        }
        if zero_unread {
            unread_zero(&mut landed);
        }
        // `{inside}` and `{outside}`, on a row landing one `.q20` field's
        // bounds alone with no lack read past: the band a bound puts at
        // stake (C119, `band`)
        if let (Some(reading), [field]) = (landed.reading.as_mut(), row.fields.as_slice())
            && (reading.template.contains("{inside}") || reading.template.contains("{outside}"))
            && field.ends_with(".q20")
            && !row.lacked_meets_maximum
            && row.lands.as_deref() == Some(format!("{field}{{bounds}}").as_str())
            && let Some((inside, outside)) = band(field, n("min"), n("max"))
        {
            reading.fills.insert("inside".to_string(), inside);
            reading.fills.insert("outside".to_string(), outside);
        }
        // an item lacking the field meets a maximum alone: any maximum,
        // where the row's `lacked` says so (u061: no requirement meets any
        // maximum), and a `max` of 0 its row reads as the maximum alone
        // (T50: an item showing no quality meets it); a minimum as ever
        if (row.lacked_meets_maximum || read_zero == Some(MaxZero::MaximumAlone))
            && n("min").is_none()
            && n("max").is_some()
            && let (Some(node), [field]) = (landed.node.take(), row.fields.as_slice())
        {
            landed.node = Some(Node::Any(vec![
                node,
                Node::Not(Box::new(Node::Has(field.clone()))),
            ]));
        }
        self.conjunct(key, value, landed);
        Ok(())
    }

    /// A clause of a row this build reads, unsupported by a value no row
    /// reads: the row named beside `query.unknown`.
    fn unknown_beside(&mut self, key: &str, value: &Json, why: &str) -> Result<(), LanguageError> {
        let mut landed = self.unknown_landed(why)?;
        landed.rows.insert(0, key.to_string());
        self.conjunct(key, value, landed);
        Ok(())
    }

    /// An option filter: an option with a row of its own lands that row;
    /// a row writing `{option}` lands the option; any other row reads
    /// `true` as its text and `false` as the not of it.
    fn option(
        &mut self,
        key: &str,
        value: &Json,
        option: Option<&Json>,
    ) -> Result<(), LanguageError> {
        let option = match option {
            // no option, or the site's "Any": the clause fills nothing and
            // so states nothing, whatever its row writes for an option
            None | Some(Json::Null) => {
                let mut landed = self.land(key, &|_| None)?;
                landed.node = landed.node.map(|_| Node::Const(true));
                self.conjunct(key, value, landed);
                return Ok(());
            }
            Some(Json::String(s)) => s.clone(),
            Some(Json::Bool(b)) => b.to_string(),
            Some(Json::Number(n)) => n.to_string(),
            Some(other) => {
                return self.unknown_beside(key, value, &format!("the option {other} is no word"));
            }
        };
        let own = format!("{key}={option}");
        if self.catalogue.row(&own).is_some() {
            let landed = self.land(&own, &|_| None)?;
            self.conjunct(key, value, landed);
            return Ok(());
        }
        let row = self.row(key)?;
        let writes_option = row.lands.as_deref().is_some_and(|l| l.contains("{option}"));
        if writes_option {
            let landed = self.land(key, &|name| {
                (name == "option").then(|| Fill::Text(option.clone()))
            })?;
            self.conjunct(key, value, landed);
            return Ok(());
        }
        let negated = match option.as_str() {
            "true" => false,
            "false" => true,
            other => {
                return self.unknown_beside(
                    key,
                    value,
                    &format!("the option `{other}` is neither `true` nor `false`"),
                );
            }
        };
        let mut landed = self.land(key, &|_| None)?;
        if negated {
            landed.node = landed.node.map(|n| Node::Not(Box::new(n)));
        }
        self.conjunct(key, value, landed);
        Ok(())
    }

    // ---- stats ---------------------------------------------------------------------------

    /// One stat filter of a group of `kind`, read alone, with its presence:
    /// the stat on the item at all, which it is where it has no bound;
    /// `in_a_sum` where a weighted sum's bound is read on it.
    fn stat(
        &self,
        at: String,
        filter: &Json,
        kind: &str,
        in_a_sum: bool,
    ) -> Result<StatRead, LanguageError> {
        // the id's entry, looked up once, before anything returns: its
        // name in a note whether it runs or not, and its translation
        let sent = filter.get("id").and_then(Json::as_str);
        let total = sent
            .and_then(|id| id.strip_prefix("pseudo."))
            .and_then(|rest| self.total_named(rest));
        let texts = sent.and_then(|id| self.stats.texts(id));
        let mut read = StatRead {
            at,
            site: filter.clone(),
            landed: Landed {
                status: Status::Unsupported,
                rows: Vec::new(),
                notes: Vec::new(),
                node: None,
                reading: None,
            },
            presence: None,
            value: None,
            guard: None,
            named: filter_named(sent, total.as_ref(), texts),
            bounded: false,
            weight: None,
        };
        // the site's mark first, then the keys the filter and its value read
        match disabled(filter) {
            Ok(true) => {
                read.landed = Landed {
                    status: Status::Disabled,
                    rows: vec!["stats.filter.disabled".to_string()],
                    notes: self.note_of("stats.filter.disabled")?,
                    node: None,
                    reading: None,
                };
                return Ok(read);
            }
            Ok(false) => {}
            Err(why) => {
                read.landed = self.unknown_landed(&why)?;
                return Ok(read);
            }
        }
        let value = match read_stat(filter, kind) {
            Ok(value) => value,
            Err(why) => {
                read.landed = self.unknown_landed(&why)?;
                return Ok(read);
            }
        };
        let Some(Json::String(id)) = filter.get("id") else {
            read.landed = self.unknown_landed("a stat filter with no id")?;
            return Ok(read);
        };
        if value
            .and_then(|v| v.get("option"))
            .is_some_and(|o| !o.is_null())
        {
            read.landed = Landed {
                status: Status::Unsupported,
                rows: vec!["stats.filter.option".to_string()],
                notes: self.note_of("stats.filter.option")?,
                node: None,
                reading: None,
            };
            return Ok(read);
        }
        // a weight is the weighted group's to read (`weights`), by the
        // weight's rule and never the number's; elsewhere it is a number
        let weighted_group = matches!(kind, "weight" | "weight2");
        let weight = if weighted_group {
            Ok(None)
        } else {
            number(value, "weight")
        };
        let (min, max) = match (number(value, "min"), number(value, "max"), weight) {
            (Ok(min), Ok(max), Ok(_)) => (min, max),
            (Err(why), _, _) | (_, Err(why), _) | (_, _, Err(why)) => {
                read.landed = self.unknown_landed(&why)?;
                return Ok(read);
            }
        };
        read.bounded = min.is_some() || max.is_some();
        if weighted_group {
            read.weight = value
                .and_then(|v| v.get("weight"))
                .filter(|w| !w.is_null())
                .cloned();
        }
        let backwards = inverted(min, max);
        // a pair that runs backwards bounds nothing a text can say: the
        // stat's presence is landed as with no bound, and the clause is
        // then `false()` beside it (`nothing`)
        let made = if backwards { None } else { bounds(min, max) };
        // matching nothing, the clause needs no line of its id, unless its
        // group reads the stat's presence beside it (`if`; a weighted sum
        // refuses any stat's own bound whatever it is)
        if backwards && !presence_too(kind) {
            read.landed = self.nothing(Self::bare(Vec::new()), min, max)?;
            return Ok(read);
        }
        let Some((category, rest)) = id.split_once('.') else {
            read.landed = self.stat_unknown(id)?;
            return Ok(read);
        };
        if category == "pseudo" {
            let Some((total, _)) = total else {
                let mut notes = self.note_of("stat.pseudo")?;
                notes.push(format!(
                    "no total or reading of the search is the site's `{rest}`"
                ));
                read.landed = Landed {
                    status: Status::Unsupported,
                    rows: vec!["stat.pseudo".to_string()],
                    notes,
                    node: None,
                    reading: None,
                };
                return Ok(read);
            };
            let with = |b: Fill| {
                let total = total.clone();
                move |name: &str| match name {
                    "total" => Some(Fill::Name(total.clone())),
                    "bounds" => Some(match &b {
                        Fill::Made(m) => Fill::Made(m.clone()),
                        _ => Fill::Presence,
                    }),
                    _ => None,
                }
            };
            read.landed = self.land(
                "stat.pseudo",
                &with(made.clone().map_or(Fill::Presence, Fill::Made)),
            )?;
            // the computed value the row's `pseudo.{total}` names, and its
            // presence, which is its guard
            read.value = Some(ValueRef::Pseudo {
                name: total.clone(),
                slot: None,
            });
            if presence_too(kind) && read.landed.status.runs() {
                read.presence = self.land("stat.pseudo", &with(Fill::Presence))?.node;
                read.guard = read.presence.clone();
            }
            if backwards && read.landed.status.runs() {
                let kept = std::mem::replace(&mut read.landed, Self::bare(Vec::new()));
                read.landed = self.nothing(kept, min, max)?;
            }
            return Ok(read);
        }
        let key = format!("stat.{category}");
        let Some(row) = self.catalogue.row(&key) else {
            read.landed = self.stat_unknown(id)?;
            return Ok(read);
        };
        if !Status::of(row.disposition).runs() {
            read.landed = Landed {
                status: Status::of(row.disposition),
                rows: vec![key],
                notes: row.says.iter().cloned().collect(),
                node: None,
                reading: None,
            };
            return Ok(read);
        }
        let Some(texts) = texts else {
            read.landed = self.stat_unknown(id)?;
            return Ok(read);
        };
        let mut status = Status::of(row.disposition);
        let mut rows = vec![key.clone()];
        let mut notes: Vec<String> = row.says.iter().cloned().collect();
        let rule = |rows: &mut Vec<String>,
                    notes: &mut Vec<String>,
                    status: &mut Status,
                    rule: &str|
         -> Result<(), LanguageError> {
            let r = self.row(rule)?;
            rows.push(rule.to_string());
            notes.extend(r.says.iter().cloned());
            *status = status.worse(Status::of(r.disposition));
            Ok(())
        };
        if texts.len() > 1 {
            rule(&mut rows, &mut notes, &mut status, "stat.text.two")?;
            notes.push(format!(
                "its texts: {}",
                texts
                    .iter()
                    .map(|t| print::quoted_text(t))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            read.landed = Landed {
                status,
                rows,
                notes,
                node: None,
                reading: None,
            };
            return Ok(read);
        }
        let site_text = &texts[0];
        let mut text = site_text.as_str();
        if let Some(stripped) = text.strip_suffix(forms::LOCAL) {
            text = stripped;
            rule(&mut rows, &mut notes, &mut status, "stat.text.local")?;
        }
        let shared = self.stats.ids_of(category, site_text);
        if shared.len() > 1 {
            rule(&mut rows, &mut notes, &mut status, "stat.text.collision")?;
            let others: Vec<String> = shared
                .iter()
                .filter(|other| format!("{category}.{other}") != *id)
                .map(|other| format!("{category}.{other}"))
                .collect();
            notes.push(format!("the text's other id: {}", others.join(", ")));
        }
        if text.contains('\n') {
            rule(&mut rows, &mut notes, &mut status, "stat.text.rows")?;
        }
        if kind == "not" && ELDRITCH.iter().any(|form| text.starts_with(form)) {
            rule(&mut rows, &mut notes, &mut status, "stat.text.eldritch")?;
        }
        // a number the site's text writes as a digit is a number of the
        // line: the template has `#` there, its slot open, and the bounds
        // compare the site's own `#` (t30, t31; x01, x03)
        let own = Shown::of(text);
        if own.writes_a_digit() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.numbers")?;
        }
        // the mean of a ranged pair of the site's `#` (S47), or of its two
        // `#`, a template of two numbers: the site compares that line by
        // their average (x14 at 1250 to 1253, x15 none at 1254 to 2400)
        let slot = template::compared_slot(&own.template, &own.open);
        // several numbers and no mean of them: the first (T48); a text of
        // two `# to #` compares its first pair's mean (y07, `stat_value`)
        let pair = template::first_pair(&own.template, &own.open);
        if own.open.len() > 1 && slot.as_deref() != Some("avg") && pair.is_none() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.many")?;
        }
        if slot.is_none() && read.bounded {
            rule(&mut rows, &mut notes, &mut status, "stat.text.bounds")?;
            notes.push("a bound on a text with no `#` is dropped: presence alone".to_string());
        }
        // the stat's other displays (`forms.rs`): every one is its
        // presence; its plurals are summed with the text and its forms
        // below nothing against it (`Shown::sums`)
        let compared = own.clone();
        let mut every = vec![own.clone()];
        let mut summed = vec![own];
        let mut against: Vec<Shown> = Vec::new();
        let mut unsummed: Vec<String> = Vec::new();
        // the forms summed below nothing in words no capture shows the
        // site summing so (`forms::captured`)
        let mut uncaptured: Vec<String> = Vec::new();
        // the forms no sum holds, where every one is the opposite word: the
        // other reading's line (C119)
        let mut opposite: Option<Vec<Shown>> = Some(Vec::new());
        let forms = self.forms.of(site_text);
        if !forms.refused.is_empty() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.refused")?;
        }
        for refused in &forms.refused {
            notes.push(match &refused.form {
                Some(form) => format!(
                    "{} by the `{}` rule displays as {}, a text the site lists too",
                    print::quoted_text(&refused.text),
                    refused.rule,
                    print::quoted_text(form)
                ),
                None => format!(
                    "{} carries both words of a pair, and which is its number's sign is not said",
                    print::quoted_text(&refused.text)
                ),
            });
        }
        // another wording the game data gives and no capture or sitting has
        // read: matched, and never vouched for
        let inferred: Vec<String> = forms
            .known
            .iter()
            .filter(|f| f.kind == Kind::Other && f.by == "game")
            .map(|f| print::quoted_text(&f.text))
            .collect();
        if !inferred.is_empty() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.wording")?;
            notes.push(format!(
                "its wordings the game data gives: {}",
                inferred.join(", ")
            ));
        }
        for form in forms.known {
            let shown = Shown::of(&form.text);
            match compared.sums(&form) {
                Summed::With => summed.push(shown.clone()),
                Summed::Against => {
                    if !forms::captured(site_text, &form.text) {
                        uncaptured.push(print::quoted_text(&form.text));
                    }
                    against.push(shown.clone());
                }
                Summed::Not => {
                    opposite = opposite
                        .filter(|_| form.kind == Kind::Opposite)
                        .map(|mut o| {
                            o.push(shown.clone());
                            o
                        });
                    unsummed.push(format!(
                        "{} ({})",
                        print::quoted_text(&form.text),
                        form.kind.word()
                    ));
                }
            }
            every.push(shown);
        }
        // a bound read on a stat a form of which no sum can hold, or one
        // summed below nothing in words no capture shows: the filter's
        // own, or a weighted sum's over it
        let bound_read = slot.is_some() && (read.bounded || in_a_sum);
        if bound_read && !unsummed.is_empty() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.forms")?;
            notes.push(format!(
                "the bound counts every form of the stat but {}",
                unsummed.join(", ")
            ));
        }
        if bound_read && !uncaptured.is_empty() {
            rule(&mut rows, &mut notes, &mut status, "stat.text.opposite")?;
            notes.push(format!(
                "the bound counts as negative its forms {}",
                uncaptured.join(", ")
            ));
        }
        let line = |alternatives: &[Shown]| {
            self.land(&key, &|name| match name {
                "text" => Some(Fill::Made(Shown::alternatives(alternatives))),
                _ => None,
            })
        };
        let presence = line(&every)?;
        if presence.status == Status::Unsupported {
            // the binder refused the text: its words, beside the row
            read.landed = presence;
            return Ok(read);
        }
        // the value's lines, and its guard the line of every form it reads:
        // a line of either word stands beside a bound that admits zero
        let below = match against.as_slice() {
            [] => None,
            forms => line(forms)?.node,
        };
        let guard = match against.as_slice() {
            [] => None,
            forms => line(&[summed.as_slice(), forms].concat())?.node,
        };
        let summed = line(&summed)?.node;
        read.presence = presence.node.clone();
        read.value = summed.as_ref().and_then(|lines| {
            stat_value(lines, below.as_ref(), &compared.template, &compared.open)
        });
        read.guard = guard.or(summed);
        if backwards {
            let kept = Landed {
                status,
                rows,
                notes,
                node: None,
                reading: None,
            };
            read.landed = self.nothing(kept, min, max)?;
            return Ok(read);
        }
        let node = match (&read.value, bounds_of(min, max), &read.guard) {
            (Some(value), Some((op, rhs)), Some(guard)) => {
                let compare = Node::Compare {
                    value: value.clone(),
                    op,
                    rhs,
                };
                // a sum of nothing is zero (C95): where the bound admits
                // zero, the line's presence beside it
                if admits_zero(min, max) {
                    Some(Node::All(vec![guard.clone(), compare]))
                } else {
                    Some(compare)
                }
            }
            _ => presence.node,
        };
        // the node made here is bound alone, as a row's text and a group's
        // node are: one the binder refuses is this clause unsupported with
        // its words, never the whole translation's defect; a bound that
        // runs backwards never reaches it (`nothing`)
        if let Some(Err(why)) = node.as_ref().map(alone) {
            let mut unknown = self.unknown_landed(&why)?;
            unknown.rows.insert(0, key.clone());
            read.landed = unknown;
            return Ok(read);
        }
        // the other reading of a bound the opposite word may move (C119):
        // the shape it was asked for, a minimum alone on a filter of
        // an `and` group, every form no sum holds the opposite word — an
        // item carrying one the site may put below the bound
        let reading = match opposite {
            Some(forms)
                if kind == "and"
                    && bound_read
                    && !forms.is_empty()
                    && min.is_some()
                    && max.is_none() =>
            {
                match line(&forms)?.node {
                    Some(forms) => Pending::of(
                        self.row("stat.text.forms")?,
                        [("forms", print::print(&forms))],
                    ),
                    None => None,
                }
            }
            _ => None,
        };
        read.landed = Landed {
            status,
            rows,
            notes,
            node,
            reading,
        };
        Ok(read)
    }

    fn stat_unknown(&self, id: &str) -> Result<Landed, LanguageError> {
        let mut notes = self.note_of("stat.unknown")?;
        notes.push(format!("no row of the stat table is `{id}`"));
        Ok(Landed {
            status: Status::Unsupported,
            rows: vec!["stat.unknown".to_string()],
            notes,
            node: None,
            reading: None,
        })
    }

    /// The total or reading the totals table names by the site's pseudo,
    /// and the site's text for it where the table has one.
    fn total_named(&self, site: &str) -> Option<(String, Option<String>)> {
        let site = Some(site);
        self.totals
            .totals()
            .iter()
            .find(|t| t.site.as_deref() == site)
            .map(|t| (t.name.clone(), t.text.clone()))
            .or_else(|| {
                self.totals
                    .readings()
                    .iter()
                    .find(|r| r.site.as_deref() == site)
                    .map(|r| (r.name.clone(), r.text.clone()))
            })
    }

    fn group(&mut self, n: usize, group: &Json) -> Result<(), LanguageError> {
        let at = format!("stats.{n}");
        let Json::Object(object) = group else {
            return self.unknown(&at, group, &format!("{group} is no group"));
        };
        let kind = object.get("type").and_then(Json::as_str).unwrap_or("");
        let group_key = format!("stats.{kind}");
        let site = Json::Object(
            object
                .iter()
                .filter(|(k, _)| k.as_str() != "filters")
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect::<Map<_, _>>(),
        );
        // the site's mark first, before anything else the group carries: a
        // disabled group is disabled, and so is each filter of it
        let off = disabled(group);
        if off == Ok(true) {
            let notes = self.note_of("stats.filter.disabled")?;
            let landed = |rows: Vec<String>| Landed {
                status: Status::Disabled,
                rows,
                notes: notes.clone(),
                node: None,
                reading: None,
            };
            let disabled = "stats.filter.disabled".to_string();
            self.push(
                &at,
                &site,
                &landed(vec![group_key.clone(), disabled.clone()]),
                Own::Nothing,
            );
            if let Some(Json::Array(filters)) = object.get("filters") {
                for (m, filter) in filters.iter().enumerate() {
                    self.push(
                        &format!("{at}.{m}"),
                        filter,
                        &landed(vec![disabled.clone()]),
                        Own::Nothing,
                    );
                }
            }
            return Ok(());
        }
        // why the group, read whole, cannot be: its mark, a key no row
        // reads, its filters no list, its value; the bounds only a count
        // or a sum reads
        let mut why: Option<String> = off.err();
        let filters: &[Json] = match object.get("filters") {
            Some(Json::Array(f)) => f,
            None | Some(Json::Null) => &[],
            Some(other) => {
                why.get_or_insert(format!("its `filters` is {other}, no list"));
                &[]
            }
        };
        let value_keys = group_value_keys(kind);
        let group_value = match read(Some(group), &STAT_GROUP).and_then(|_| {
            read(object.get("value"), value_keys).map_err(|w| format!("its value: {w}"))
        }) {
            Ok(value) => value,
            Err(w) => {
                why.get_or_insert(w);
                None
            }
        };
        // a weighted sum's bound is read on its stats only where the group
        // has one: with none it sums nothing (t38)
        let bound =
            |key: &str| group_value.is_some_and(|v| v.get(key).is_some_and(|b| !b.is_null()));
        let summed = matches!(kind, "weight" | "weight2") && (bound("min") || bound("max"));
        let reads: Vec<StatRead> = filters
            .iter()
            .enumerate()
            .map(|(m, f)| self.stat(format!("{at}.{m}"), f, kind, summed))
            .collect::<Result<_, _>>()?;
        let row = match self.catalogue.row(&group_key) {
            Some(row) if Status::of(row.disposition).runs() => row,
            found => {
                let landed = match found {
                    Some(row) => Landed {
                        status: Status::of(row.disposition),
                        rows: vec![group_key.clone()],
                        notes: row.says.iter().cloned().collect(),
                        node: None,
                        reading: None,
                    },
                    None => {
                        self.unknown_landed(&format!("no row names the group type `{kind}`"))?
                    }
                };
                return self.refuse_group(&at, &site, landed, reads);
            }
        };
        let group_status = Status::of(row.disposition);
        let group_rows = vec![group_key.clone()];
        let group_notes: Vec<String> = row.says.iter().cloned().collect();
        let group_landed = || Landed {
            status: group_status,
            rows: group_rows.clone(),
            notes: group_notes.clone(),
            node: None,
            reading: None,
        };
        let active: Vec<&StatRead> = reads
            .iter()
            .filter(|r| r.landed.status != Status::Disabled)
            .collect();
        // a group's filters are those the site leaves enabled; with none,
        // `and`, `not` and `if` restrict nothing and write no node — and no
        // clause where none was posted, the page's own empty group — and a
        // count or a sum of none is unasked
        if active.is_empty() && why.is_none() {
            if matches!(kind, "and" | "not" | "if") {
                if !reads.is_empty() {
                    self.push(&at, &site, &group_landed(), Own::Conjuncts);
                    for read in reads {
                        self.conjunct(&read.at, &read.site, read.landed);
                    }
                }
                return Ok(());
            }
            why = Some(
                "no filter of it is enabled, and what the site makes of a group of none is unasked"
                    .to_string(),
            );
        }
        if kind == "and" && why.is_none() {
            self.push(&at, &site, &group_landed(), Own::Conjuncts);
            for read in reads {
                self.conjunct(&read.at, &read.site, read.landed);
            }
            return Ok(());
        }
        // a count's or a weighted sum's own pair that runs backwards: the
        // group matches nothing whatever its filters hold, read or not
        if why.is_none()
            && matches!(kind, "count" | "weight" | "weight2")
            && let (Ok(min), Ok(max)) = (number(group_value, "min"), number(group_value, "max"))
            && inverted(min, max)
        {
            let landed = self.nothing(Self::bare(vec![group_key.clone()]), min, max)?;
            return self.emptied(&at, &site, landed, reads);
        }
        // the order a weighted group is decided in, stated here alone: a
        // group with no enabled filter has its note above; one whose own
        // bounds run backwards matches nothing above, whatever its filters
        // hold, their weights among them; then the weights are read, once,
        // before the presence branch and the bound, and one refused is the
        // group unsupported, bounded or not. The weights are those of the
        // enabled filters that read; a filter whose own bound is malformed
        // is reported for that bound, as before
        let weights = if matches!(kind, "weight" | "weight2") {
            match weights(&active) {
                Ok(weights) => weights,
                Err(refused) => {
                    why.get_or_insert(refused);
                    Vec::new()
                }
            }
        } else {
            Vec::new()
        };
        if why.is_none() {
            why = active
                .iter()
                .find(|r| r.landed.status == Status::Unsupported)
                .map(|r| format!("{} is unsupported", Other::Filter(r).named()));
        }
        let (gmin, gmax) = match (number(group_value, "min"), number(group_value, "max")) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                why.get_or_insert(e);
                (None, None)
            }
        };
        // a group with no bound of its own reads as the sitting found it: a
        // count restricts nothing (t37), each stat the site's no-op as an
        // `if` writes one; a weighted sum needs one of its stats present
        // (t38), the stats' presences one or the other
        let kind = match (kind, gmin.is_none() && gmax.is_none()) {
            ("count", true) => "count_none",
            // only where no stat carries a bound of its own: a guarded
            // stat in a sum of no bound is no shape a sitting has asked,
            // and stays refused (C99)
            ("weight" | "weight2", true) if !active.iter().any(|r| r.bounded) => "present",
            (kind, _) => kind,
        };
        // what the group writes, each node bound alone as a filter's text
        // is: one the binder refuses is the group unsupported, its words
        let composed = match why {
            Some(why) => Err(why),
            None => compose(kind, &active, &weights, gmin, gmax)?
                .and_then(|nodes| nodes.iter().try_for_each(alone).map(|()| nodes)),
        };
        let mut nodes = match composed {
            Ok(nodes) => nodes,
            Err(why) => {
                let mut landed = group_landed();
                landed.status = Status::Unsupported;
                landed.notes.push(format!("unsupported whole: {why}"));
                return self.refuse_group(&at, &site, landed, reads);
            }
        };
        match kind {
            // one stat present is that stat's presence, a term of its own
            "present" if active.len() == 1 => {
                self.push(&at, &site, &group_landed(), Own::Conjuncts);
                let mut nodes = nodes.into_iter();
                for read in &reads {
                    let mut landed = clone_landed(&read.landed);
                    if read.landed.status != Status::Disabled {
                        landed.node = nodes.next();
                        self.conjunct(&read.at, &read.site, landed);
                    } else {
                        self.push(&read.at, &read.site, &landed, Own::Nothing);
                    }
                }
            }
            "not" | "count" | "present" => {
                let mut filters = Vec::new();
                for read in &active {
                    let mut landed = clone_landed(&read.landed);
                    landed.node = None;
                    filters.push(landed);
                }
                let g = self.push(&at, &site, &group_landed(), Own::Path { parent: None });
                let mut owners = vec![(g, String::new())];
                let one = active.len() == 1;
                self.place(&reads, filters, g, &mut owners, |m| match (kind, one) {
                    ("not", true) => "0".to_string(),
                    ("not", false) => format!("0.{m}"),
                    _ => m.to_string(),
                });
                self.pieces.push(Piece {
                    node: nodes.remove(0),
                    owners,
                });
            }
            "if" | "count_none" => {
                self.push(&at, &site, &group_landed(), Own::Conjuncts);
                let mut nodes = nodes.into_iter();
                for read in &reads {
                    let mut landed = clone_landed(&read.landed);
                    if read.landed.status == Status::Disabled {
                        self.push(&read.at, &read.site, &landed, Own::Nothing);
                        continue;
                    }
                    landed.node = nodes.next();
                    self.conjunct(&read.at, &read.site, landed);
                }
            }
            _ => {
                let g = self.push(&at, &site, &group_landed(), Own::Path { parent: None });
                for read in &reads {
                    let own = if read.landed.status == Status::Disabled {
                        Own::Nothing
                    } else {
                        Own::InsideSum
                    };
                    let mut landed = clone_landed(&read.landed);
                    landed.reading = None;
                    self.push(&read.at, &read.site, &landed, own);
                }
                self.pieces.push(Piece {
                    node: nodes.remove(0),
                    owners: vec![(g, String::new())],
                });
            }
        }
        Ok(())
    }

    /// Each filter of a group that writes a node, placed under it; a
    /// disabled one reported alone.
    fn place(
        &mut self,
        reads: &[StatRead],
        filters: Vec<Landed>,
        group: usize,
        owners: &mut Vec<(usize, String)>,
        path: impl Fn(usize) -> String,
    ) {
        let mut filters = filters.into_iter();
        let mut m = 0;
        for read in reads {
            if read.landed.status == Status::Disabled {
                let landed = clone_landed(&read.landed);
                self.push(&read.at, &read.site, &landed, Own::Nothing);
                continue;
            }
            let Some(mut landed) = filters.next() else {
                break;
            };
            landed.node = read.landed.node.clone();
            let i = self.push(
                &read.at,
                &read.site,
                &landed,
                Own::Path {
                    parent: Some(group),
                },
            );
            owners.push((i, path(m)));
            m += 1;
        }
    }

    /// A group that matches nothing (`query.inverted`): its node
    /// `false()`, its filters each as read, running ones owning no node.
    fn emptied(
        &mut self,
        at: &str,
        site: &Json,
        group: Landed,
        reads: Vec<StatRead>,
    ) -> Result<(), LanguageError> {
        let node = group.node.clone().unwrap_or(Node::Const(false));
        let g = self.push(at, site, &group, Own::Path { parent: None });
        self.pieces.push(Piece {
            node,
            owners: vec![(g, String::new())],
        });
        for read in reads {
            let mut landed = read.landed;
            landed.node = None;
            landed.reading = None;
            let own = if landed.status.runs() {
                landed.notes.push(format!(
                    "{} matches nothing, whatever this filter holds",
                    Other::Group.named()
                ));
                Own::Emptied
            } else {
                Own::Nothing
            };
            self.push(&read.at, &read.site, &landed, own);
        }
        Ok(())
    }

    /// A group in the remainder, every filter of it beside it: a filter
    /// unsupported for itself keeps its own words, every other one says its
    /// group's.
    fn refuse_group(
        &mut self,
        at: &str,
        site: &Json,
        group: Landed,
        reads: Vec<StatRead>,
    ) -> Result<(), LanguageError> {
        self.push(at, site, &group, Own::Nothing);
        for read in reads {
            let mut landed = read.landed;
            landed.node = None;
            if landed.status.runs() {
                landed.status = Status::Unsupported;
                landed.notes = vec![format!(
                    "{} translates whole or not at all, and is unsupported",
                    Other::Group.named()
                )];
            }
            self.push(&read.at, &read.site, &landed, Own::Nothing);
        }
        Ok(())
    }

    // ---- the whole ----------------------------------------------------------------------

    fn finish(
        mut self,
        decoded: &Decoded,
        asked: Decoded,
        catalogue: u32,
        stats: &str,
        forms: u32,
    ) -> Result<Translation, LanguageError> {
        let pieces = std::mem::take(&mut self.pieces);
        let single = pieces.len() == 1;
        let mut nodes = Vec::with_capacity(pieces.len());
        for (k, piece) in pieces.into_iter().enumerate() {
            let at = match (single, &piece.node) {
                (true, Node::All(_)) => String::new(),
                (true, _) => tree::sole_path(""),
                (false, _) => tree::child_path("", k),
            };
            for (i, rel) in &piece.owners {
                let path = match (at.is_empty(), rel.is_empty()) {
                    (_, true) => at.clone(),
                    (true, false) => rel.clone(),
                    (false, false) => format!("{at}.{rel}"),
                };
                self.clauses[*i].path = Some(path);
            }
            nodes.push(piece.node);
        }
        let root = match nodes.len() {
            1 => nodes.remove(0),
            _ => Node::All(nodes),
        };
        let text = print::print(&root);
        let read = bind::parse_query(&text).map_err(|e| {
            trade(format!(
                "the translation wrote `{text}`, which this build refuses: {}",
                e.message
            ))
        })?;
        if read.tree() != &root {
            return Err(trade(format!(
                "the translation wrote `{text}`, which does not read back as the tree it printed"
            )));
        }
        // each running clause's term: its node, as the text prints it
        let printed: HashMap<String, String> = tree::nodes(&root)
            .into_iter()
            .map(|p| (p.path, p.text))
            .collect();
        for clause in &mut self.clauses {
            clause.term = match &clause.path {
                Some(p) if p.is_empty() => Some(text.clone()),
                Some(p) => printed.get(p).cloned(),
                None => None,
            };
        }
        self.readings(&printed, &text)?;
        guard(&root, &self.clauses, &self.own).map_err(|why| {
            trade(format!(
                "the translation of `{text}` breaks its guard: {why}"
            ))
        })?;
        let remainder: Vec<String> = self
            .clauses
            .iter()
            .filter(|c| c.status == Status::Unsupported)
            .map(|c| c.at.clone())
            .collect();
        let fidelity = if !remainder.is_empty() {
            Fidelity::Partial
        } else if self.clauses.iter().any(|c| c.status == Status::Ambiguous) {
            Fidelity::Ambiguous
        } else {
            Fidelity::Exact
        };
        Ok(Translation {
            source: decoded.source,
            realm: decoded.realm.clone(),
            text,
            tree: root,
            clauses: self.clauses,
            remainder,
            fidelity,
            catalogue,
            stats: stats.to_string(),
            forms,
            asked,
        })
    }
}

impl Translator<'_> {
    /// Each running clause's other reading (C119), its `{term}` the text
    /// of the node it stands in for: where that node is a conjunct of the
    /// query whole — the root's child, or the root — and every placeholder
    /// fills; any other clause has none. A reading this build's binder
    /// refuses is a table defect, said.
    fn readings(
        &mut self,
        printed: &HashMap<String, String>,
        text: &str,
    ) -> Result<(), LanguageError> {
        for i in 0..self.clauses.len() {
            let Some(pending) = self.pending[i].take() else {
                continue;
            };
            let Some(path) = self.clauses[i].path.clone().filter(|p| !p.contains('.')) else {
                continue;
            };
            let term = if path.is_empty() {
                text.to_string()
            } else {
                match printed.get(&path) {
                    Some(t) => t.clone(),
                    None => continue,
                }
            };
            let mut fills = pending.fills;
            fills.insert("term".to_string(), term);
            if placeholders(&pending.template)
                .iter()
                .any(|name| !fills.contains_key(*name))
            {
                continue;
            }
            let written = substituted(&pending.template, &|name| {
                fills.get(name).cloned().unwrap_or_default()
            });
            let node = bind::parse_query(&written)
                .map(|q| q.tree().clone())
                .map_err(|e| {
                    trade(format!(
                        "the other reading of `{}` wrote `{written}`, which this build refuses: {}",
                        self.clauses[i].at, e.message
                    ))
                })?;
            self.clauses[i].other = Some(Reading {
                text: print::print(&node),
                path,
                node,
            });
        }
        Ok(())
    }
}

/// Whether a node is a constant: a clause that states nothing.
fn is_const(node: &Node) -> bool {
    matches!(node, Node::Const(_))
}

/// What a group other than `and` writes (C113; the group rows' notes): `not`
/// and `count` one node over its filters' nodes, a weighted sum one
/// comparison, `if` one node per filter; why it cannot be written, or a
/// build defect.
fn compose(
    kind: &str,
    active: &[&StatRead],
    weights: &[Number],
    min: Option<Number>,
    max: Option<Number>,
) -> Result<Result<Vec<Node>, String>, LanguageError> {
    let each = || {
        active
            .iter()
            .map(|r| written(r))
            .collect::<Result<Vec<_>, _>>()
    };
    Ok(match kind {
        "not" => {
            let mut nodes = each()?;
            let inner = if nodes.len() == 1 {
                nodes.remove(0)
            } else {
                Node::Any(nodes)
            };
            Ok(vec![Node::Not(Box::new(inner))])
        }
        "count" => match count_bounds(min, max) {
            Ok((lo, hi)) => Ok(vec![Node::Holds {
                of: each()?,
                min: lo,
                max: hi,
            }]),
            Err(why) => Err(why),
        },
        "count_none" => Ok(active.iter().map(|_| Node::Const(true)).collect()),
        "present" => {
            let mut presences = active
                .iter()
                .map(|r| {
                    r.presence
                        .clone()
                        .ok_or_else(|| trade(format!("`{}` runs and writes no presence", r.at)))
                })
                .collect::<Result<Vec<_>, _>>()?;
            Ok(vec![if presences.len() == 1 {
                presences.remove(0)
            } else {
                Node::Any(presences)
            }])
        }
        // per stat: not on the item, or on it within its bounds; a stat
        // with none is the site's own no-op
        "if" => Ok(active
            .iter()
            .map(|read| match (&read.presence, &read.landed.node) {
                _ if !read.bounded => Ok(Node::Const(true)),
                (Some(presence), Some(bounded)) => Ok(Node::Any(vec![
                    Node::Not(Box::new(presence.clone())),
                    bounded.clone(),
                ])),
                _ => Err(trade(format!("`{}` runs and writes no presence", read.at))),
            })
            .collect::<Result<Vec<_>, _>>()?),
        _ => weighted(active, weights, min, max)?.map(|node| vec![node]),
    })
}

/// A node a group composes, bound alone as a filter's text is (`land`):
/// the binder's words where it refuses it.
fn alone(node: &Node) -> Result<(), String> {
    let text = print::print(node);
    bind::parse_query(&text)
        .map(|_| ())
        .map_err(|e| format!("`{text}` is refused: {}", e.message))
}

/// A running filter's node: every running stat row lands a text, so one
/// with none is a build defect, said, never a term made up for it.
fn written(read: &StatRead) -> Result<Node, LanguageError> {
    read.landed
        .node
        .clone()
        .ok_or_else(|| trade(format!("`{}` runs and writes no text", read.at)))
}

fn clone_landed(l: &Landed) -> Landed {
    Landed {
        status: l.status,
        rows: l.rows.clone(),
        notes: l.notes.clone(),
        node: l.node.clone(),
        reading: l.reading.clone(),
    }
}

/// A count's bounds: whole numbers, none below nothing, one at least.
fn count_bounds(
    min: Option<Number>,
    max: Option<Number>,
) -> Result<(Option<u32>, Option<u32>), String> {
    let whole = |n: Option<Number>| -> Result<Option<u32>, String> {
        match n {
            None => Ok(None),
            Some(Number::Int(i)) => u32::try_from(i)
                .map(Some)
                .map_err(|_| format!("its bound {i} is no count")),
            Some(Number::Float(f)) => Err(format!("its bound {f} is no whole count")),
        }
    };
    match (whole(min)?, whole(max)?) {
        (None, None) => Err(
            "it has no bound, and what the site makes of a count with none is unasked".to_string(),
        ),
        bounds => Ok(bounds),
    }
}

/// Whether a bound admits zero — a maximum, or a minimum at or below
/// it — so that a sum of nothing meets it where the site's stat of
/// nothing meets none: such a bound has its stat's guard beside it.
fn admits_zero(min: Option<Number>, max: Option<Number>) -> bool {
    max.is_some() || min.is_some_and(|m| m.as_f64() <= 0.0)
}

/// A stat's value as a bound on it compares it (`stat.text.bounds`), the
/// one maker of it for a line: the sum over `line`, the line its text and
/// its plural forms select, at the slot its text's own `#` gives
/// (`template::compared_slot`) — or, on a text of two `# to #`, its first
/// pair's mean, `sum(0.5*line(T).argN, 0.5*line(T).argM)`
/// (`template::first_pair`) — less the same sum over `below`, the line
/// of its forms below nothing where it has any (`Shown::sums`):
/// `sum(line(T).arg1, -1*line(R).arg1)`. One sum of one level, each
/// weight multiplied into its terms, `-0.5` a half below nothing, so the
/// value is one term however it is weighed after (C215: a sum inside a
/// sum, one level deep); none where the text leaves no number open. What
/// a plain bound compares, each term of a weighted sum, and the value
/// `show` gives a line (`show.rs`, `line_value`), which reaches it
/// through the translation where the line displays as a site stat.
pub(crate) fn stat_value(
    line: &Node,
    below: Option<&Node>,
    template: &str,
    open: &[usize],
) -> Option<ValueRef> {
    let slots = match template::first_pair(template, open) {
        Some((low, high)) => vec![(HALF, format!("arg{low}")), (HALF, format!("arg{high}"))],
        None => vec![(Weighed::ONE, template::compared_slot(template, open)?)],
    };
    let mut terms = Vec::with_capacity(slots.len() * 2);
    for (lines, sign) in std::iter::once((line, 1.0)).chain(below.map(|b| (b, -1.0))) {
        for (weight, slot) in &slots {
            terms.push(Weighed {
                weight: Number::from_f64(sign * weight.as_f64()),
                value: tree::line_sum(lines, slot)?,
            });
        }
    }
    Some(tree::sum_of(terms))
}

/// The weight of each number of a pair whose mean is compared.
const HALF: Number = Number::Float(0.5);

/// A weighted group's weights, in order, of the enabled filters that read
/// (a filter whose own bound is malformed is reported for that bound, and
/// its weight is not read), read once, where `Translator::group` orders
/// it: a weight the site leaves blank is 1 (T52); one of 0 or below is
/// refused, what the site makes of it unasked, and one outside the
/// weight's rule (`exact::WEIGHT_RULE`), by its whole digits or its
/// decimals, is refused. The rule is held to the number the pasted
/// search's JSON decodes to, as that number is printed (the module doc):
/// a weight written `1.00000000000000001` decodes to 1, and so is the
/// weight 1. That text is read by the weight's rule alone, never the
/// number's first. A refusal names the filter by its
/// text (#421), and is the group unsupported.
fn weights(filters: &[&StatRead]) -> Result<Vec<Number>, String> {
    filters
        .iter()
        .map(|read| {
            let named = Other::Filter(read).named();
            let literal = match &read.weight {
                None => return Ok(Weighed::ONE),
                Some(Json::Number(n)) => n.to_string(),
                Some(Json::String(text)) if exact::weight_reads(text) => {
                    return Err(quoted(&format!("{named} is weighted"), text));
                }
                Some(other) => other.to_string(),
            };
            if literal.parse::<f64>().is_ok_and(|w| w <= 0.0) {
                return Err(format!(
                    "{named} is weighted {literal}, and what the site makes of a weight of 0 or below is unasked"
                ));
            }
            match exact::weight_reads(&literal)
                .then(|| exact::read_number(&literal))
                .flatten()
            {
                Some(weight) => Ok(weight),
                None => Err(format!(
                    "{named} is weighted {literal}, and a weight has {}",
                    exact::WEIGHT_RULE
                )),
            }
        })
        .collect()
}

/// What a bounded weighted sum compares (C99, C215; T52): the sum of
/// each filter's value at its weight (`weights`, read before), against
/// the group's `min` and `max` as sent; where the bound admits zero, one
/// of its stats present beside it, each by its guard. Why it cannot be
/// written: a filter with a bound of its own, or a filter with no number;
/// a build defect where a running filter writes no guard, or the weights
/// are not one per filter.
fn weighted(
    filters: &[&StatRead],
    weights: &[Number],
    min: Option<Number>,
    max: Option<Number>,
) -> Result<Result<Node, String>, LanguageError> {
    if weights.len() != filters.len() {
        return Err(trade(format!(
            "{} weights for {} filters",
            weights.len(),
            filters.len()
        )));
    }
    let mut terms = Vec::with_capacity(filters.len());
    let mut guards = Vec::with_capacity(filters.len());
    for (read, &weight) in filters.iter().zip(weights) {
        let named = Other::Filter(read).named();
        if read.bounded {
            return Ok(Err(format!(
                "{named} carries a bound of its own, a guard with no representation"
            )));
        }
        let Some(value) = &read.value else {
            return Ok(Err(format!("{named} has no number to sum")));
        };
        terms.push(Weighed {
            weight,
            value: value.clone(),
        });
        guards.push(
            read.guard
                .clone()
                .ok_or_else(|| trade(format!("`{}` runs and writes no guard", read.at)))?,
        );
    }
    let Some((op, rhs)) = bounds_of(min, max) else {
        return Ok(Err(
            "it has no bound, and what the site makes of a sum with none is unasked".to_string(),
        ));
    };
    if terms.is_empty() {
        return Ok(Err("it has no filter".to_string()));
    }
    let compare = Node::Compare {
        value: tree::sum_of(terms),
        op,
        rhs,
    };
    if !admits_zero(min, max) {
        return Ok(Ok(compare));
    }
    let guard = if guards.len() == 1 {
        guards.remove(0)
    } else {
        Node::Any(guards)
    };
    Ok(Ok(Node::All(vec![guard, compare])))
}

/// C113's guard over a translation (the module doc).
fn guard(root: &Node, clauses: &[Clause], own: &[Own]) -> Result<(), String> {
    let paths: Vec<String> = tree::nodes(root).into_iter().map(|p| p.path).collect();
    let known: HashSet<&str> = paths.iter().map(String::as_str).collect();
    let under = |path: &str, owner: &str| {
        owner.is_empty() || path == owner || path.starts_with(&format!("{owner}."))
    };
    let mut owned: HashSet<&str> = HashSet::new();
    for (clause, own) in clauses.iter().zip(own) {
        let runs = clause.status.runs();
        match (own, &clause.path) {
            (Own::Path { parent }, Some(path)) if runs => {
                if !path.is_empty() && !known.contains(path.as_str()) {
                    return Err(format!(
                        "`{}` owns {path:?}, no path of the tree",
                        clause.at
                    ));
                }
                if !owned.insert(path) {
                    return Err(format!("{path:?} is owned twice"));
                }
                if let Some(g) = parent {
                    let gp = clauses[*g].path.as_deref().unwrap_or("-");
                    if path == gp || !under(path, gp) {
                        return Err(format!(
                            "`{}` at {path:?} is not inside its group's {gp:?}",
                            clause.at
                        ));
                    }
                }
            }
            (Own::Conjuncts | Own::InsideSum | Own::Emptied, None) if runs => {}
            (Own::Nothing, None) if !runs => {}
            _ => {
                return Err(format!(
                    "`{}` ({:?}) owns {:?}",
                    clause.at, clause.status, clause.path
                ));
            }
        }
    }
    // a path is a clause's when it or a path above it is owned, the root
    // `""` above every one
    let owner_of = |path: &str| {
        owned.contains("")
            || owned.contains(path)
            || path
                .match_indices('.')
                .any(|(at, _)| owned.contains(&path[..at]))
    };
    if let Some(stray) = paths.iter().find(|p| !owner_of(p)) {
        return Err(format!("{stray:?} is no clause's"));
    }
    Ok(())
}
