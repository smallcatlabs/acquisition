//! Computed values (C94, C101): `pseudo.<name>`, one namespace for the
//! named totals of the table (`totals.rs`), the readings of them and the
//! derived fields — what a comparison, a sort, a sum or `undecided( … )`
//! consumes when it names one, and what a row shows of it.
//!
//! The rules that decide a computed value are this doc's and
//! `totals.rs`'s (C94, C101). `pseudo.<name>` means computed here, from
//! this definition; the translation report (C99) says where it
//! corresponds to one of the site's pseudo stats. The site's 298 pseudo
//! stats by the mechanism each needs, with the input that admits each, is
//! `search/pseudo-stats/README.md` (each unresolved one with the one read
//! that closes it).
//!
//! # Rulings held here
//!
//! **A sum's status.** One rule for computed totals and item sums, but
//! what nothing sums to:
//!
//! | Situation | Value | A comparison | `undecided(…)` |
//! | --- | --- | --- | --- |
//! | contributors complete, and something | the number | ordinary — matched or failed | false |
//! | contributors complete, and nothing — none, or lines that cancel | an item's `sum( … )`: zero. A total: lacked | a sum: ordinary. A total: lacked, false | false |
//! | a required contribution cannot be established | incomplete subtotal | undecided | true |
//! | the total has no definition for this realm | unavailable, with the reason | undecided | true |
//!
//! Absent is false and never zero for a *line or property* the item lacks
//! (C93), and for a *total* of nothing, which the trade site shows no
//! pseudo for; an item's own `sum( … )` of nothing is an honest zero.
//!
//! - **One namespace for every computed value, never a kind of line.** A
//!   line the item lacks is false and a sum of nothing is zero; a
//!   condition binds to one occurrence and a total has none (C92) — so
//!   the reuse is at the value, where the same `.<slot>` reads a line and
//!   a ranged computed value.
//! - **`has:` on a derived field** (`search/LEDGER.md`, T2), and on a total since a total of
//!   nothing is lacked (above).
//! - **C101** (the derived fields): listed with its definition under
//!   `pseudo.` by `--describe` (C97). Built here: `pseudo.dps`,
//!   `pseudo.pdps`, `pseudo.edps` and `pseudo.cdps`, each attacks per
//!   second times the mean of a damage range (S22), read from the
//!   properties as the game displays them — `Physical Damage: 59-88`,
//!   `Attacks per Second: 1.25` — quality applied as GGG has already
//!   applied it to what it displays. `pdps` is the physical range's mean
//!   times the attacks per second; `edps` the elemental ranges' means,
//!   summed, times it; `cdps` the chaos range's mean times it;
//!   `dps` is the sum of the physical, every elemental and the chaos
//!   range's means, times the attacks per second, so where all four are
//!   decided `dps` is `pdps + edps + cdps`, a part the item lacks adding
//!   nothing (`tests/trade_dps.rs`). An item with no
//!   `Attacks per Second` property, or none of the damage properties a
//!   field reads, *lacks* the field — known absence, false and never zero
//!   (C93) — where a property the field reads is unread, or is displayed
//!   as no number and no range, or its product needs more decimals than
//!   the units hold (`exact::Exact::times`), the field is undecided with
//!   that reason. The two at 20 % quality (`dps_q20`, `pdps_q20`) are
//!   undecided on a PoE2 item that displays what they read, their rule
//!   being the PoE1 site's (`properties.rs`). An unread element of `properties` leaves a field open
//!   only when it may be one the field reads: its name unread, or one of
//!   the field's (`derive::Unread::name`; rule 8 at the element's grain).
//!   `has:` asks a computed value's presence, a derived field's or a
//!   total's: `-has:pseudo.dps` is the lacked count's route (T2 in
//!   `search/LEDGER.md`), and `-has:pseudo.total_res` a total's, since a
//!   total of nothing is lacked (`totals.rs`, C94).
//! - **C101** (the base defence percentile, `pseudo.defence_pct`; V5, the
//!   trade site's Base Percentile): The item's defence against its base's
//!   range from reference data (C68, C106; `defences.rs`). It is the
//!   site's own stated rule — each base defence roll's percentile,
//!   averaged, rounded half up, a roll being any integer whose display is
//!   the item's — with one departure the definition prints: a display at
//!   an exact half admits both integers as rolls (J5: the stated rule
//!   reproduced 541 of 543 captured items and this reading all 543, each
//!   one value). A defence's display is (roll + the local flat additions)
//!   × (1 + the sum of the local increases) × (1 + the quality displayed),
//!   flat before increase and quality multiplying, as both community
//!   tools state; the `reduced` spelling of an increase is its stat below
//!   nothing. A roll's percentile is 100 × (roll − minimum) ÷ (maximum −
//!   minimum). The value is a whole number and takes no slot word.
//!   - *The shapes (J6).* Three defence types on one base
//!     are the average of three rolls; under the enchant that zeroes
//!     quality, `Quality does not increase Defences`, the quality term is
//!     dropped; ward is a roll as the others are; a defence the item
//!     displays and its base ranges none of is no base defence roll and
//!     is not read.
//!   - *A twin text, which a local stat and a global one both display,
//!     is told by the item's mark (J8).* An implicit twin on an eldritch
//!     item, `searing` or `tangled`, is the global stat and left out, 17
//!     of 17 captured; an explicit twin, and an implicit twin on a
//!     synthesised item, are the item's own, 442 of 442 and 10 of 10
//!     (`search/pseudo-stats/scripts/defence-twins.py`); an implicit twin
//!     on an item of neither mark, seen nowhere, cannot be established and
//!     the field is undecided there with that reason (C93). A text only a
//!     local stat displays is the item's own whatever its array, a
//!     crucible node's too (J33, below). The definition prints the counts
//!     each part rests on.
//!   - *A value only where the item fixes one (J33).* The
//!     field is a value only where what the item shows gives one value
//!     from lines whose side is established; anywhere else it is
//!     undecided, the reason saying which part failed: a twin text in another array
//!     J8 does not name; an implicit twin on an item eldritch and
//!     synthesised; a base ranging a defence the item does not display; a
//!     base whose minimum is its maximum; a display several rolls give at
//!     different values. Several rolls that give one value are that
//!     value.
//!   - *A roll out of the base's range still reads (J34).* An item above
//!     its base's current maximum reads over 100 % and one under its
//!     minimum below 0. It is the stated rule's and no capture's: the site
//!     lists no armour over 100. So a line misread shows a number out of
//!     range, and no reason.
//!   - *A realm with no table (J35)* is undecided with that reason, never
//!     zero, on every item of it, one displaying no defence among them.
//!     The realms are the class table's.
//!   - *Lacked* is an item, in a realm the table covers, that displays
//!     none of the four defences — known absence (C93), claimed only
//!     where everything that could display one was read.
//!   - A defence bound on the site is inexact (C102); the
//!     quality-normalised defences are fields of their own, `armour.q20`
//!     and its kin (`properties.rs`, C114).
//! - **C94** (what no total reads, J29): `totals.rs`'s, said there once:
//!   no total reads a line of `crucibleMods` or `utilityMods`, and neither
//!   array unread leaves a total open. A reading follows the totals it
//!   reads and has no rule of its own; a damage field reads properties,
//!   never lines. J29 is not the percentile's rule: it reads every array
//!   of lines, a defence line of `crucibleMods` the item's own since the
//!   site was asked (t54), and an array it reads that is no array leaves
//!   it open.
//! - **C101** (the readings of other totals): Four of the trade site's
//!   pseudos are no sum of lines and so no total: each reads totals, as
//!   the table names them (`totals::Reading`), and what it reads is each
//!   total as this search counts it — the rows the owner ruled counted
//!   where the site leaves them out among them. A *count*
//!   (`pseudo.count_res`, `pseudo.count_ele_res`) is how many of its
//!   totals the item shows: a total below nothing is shown and counts, a
//!   total of nothing is not, and a count of none is lacked, as the site
//!   shows no count there. A *least* (`pseudo.total_all_ele_res`,
//!   `pseudo.total_all_attributes`) is the smallest of its totals on an
//!   item that shows every one, with the line that names them all or
//!   without it, and lacked where one of them is nothing. What the
//!   captures hold of each is `search/pseudo-stats/README.md`.
//! - **C93, C94** (a reading where a total it reads is open; rule 8 of
//!   the crate: unknown of no more than was lost): A count of totals is a
//!   count of three-valued things, which C93 rules for at-least-N-of: the
//!   totals established are its floor and each open one widens its
//!   ceiling by one, a comparison is decided where the whole interval
//!   agrees, and `pseudo.count_res>=2` answers as `holds( … )>=2` over
//!   `has:` of its totals does. The count is had where one total is
//!   established, so `has:` of it is decided there; its value is
//!   established when the interval is one number, which is when it sorts
//!   and sums as a value and `undecided( … )` of it is false — a socket
//!   count's rule (`sockets.rs`). With no total established and one open
//!   the count may be none, and every term on it is undecided — where
//!   `holds` is false of a bound it cannot reach, the count's term is
//!   failed of a count and lacked of none, which is open as a link
//!   group's is (`eval.rs`). A least is
//!   a number read from sums: lacked where one of its totals is known to
//!   be nothing, whatever is open beside it; otherwise open while one is,
//!   with the least of those established as what was readable, and a
//!   comparison on it undecided whatever that already reaches, as a
//!   sum's is. In a realm the table does not cover a reading is
//!   unavailable as a total is, with the table's one reason.
//!
//! # As built
//!
//! - **A name is the table's — a total's or a reading's — or a derived
//!   field's**, matched in any case
//!   (B1); an unknown one is an authoring error with the near names
//!   offered, as a field's is, with a slot word or without one.
//!   A slot word on a total that is no range, on a reading or on a
//!   derived field, is an authoring error, and so is a slot word a range
//!   does not take — a total has no occurrence, so no `arg1` — which
//!   offers `avg`, `low` and `high`. `has:` asks presence and takes no
//!   slot word: one behind a ranged total there is refused as a slot word
//!   where none is taken (`ErrorKind::SlotUnknown`), offering `has:` of
//!   the total, never as an unknown name (`bind.rs`).
//! - **A ranged total with no slot word is its `avg`** (C94, the ranged
//!   family, `totals.rs`; the owner: "yes, bare means average"),
//!   wherever a computed value is asked: a comparison, `has:`, `--sort`,
//!   a count's sum. `low` and `high` stay. The bare name is bound and
//!   printed as written and read as `avg` ([`total_of`]). A ranged total
//!   is nothing, and so lacked, only where its low and its high both are
//!   (J31), so `has:` of it, which asks its `avg`, holds on a range whose
//!   average alone is 0.
//! - **A row that reads what the item is** (`totals.rs`, J7, J30) is
//!   asked here, where a total is summed ([`total_of`]) and nowhere
//!   else: `totals::Row::counts_on` is the category's answer, and where
//!   that is not established a line the row names is unread to the total
//!   — an incomplete subtotal of the other rows, undecided under a
//!   comparison and `has:`, open under `undecided( … )` — by the
//!   category's own reasons for the id asked (`category::unread`, the one
//!   maker a category term reads; [`unread_of`]). What a row shows of a
//!   total is the lines of the rows that count on the item.
//! - **A value has the sum's three statuses** ([`Valued`]; *A sum's
//!   status*, above): complete, an incomplete subtotal, or lacked — a
//!   derived field whose input the item lacks, a total whose lines sum
//!   to nothing. Unavailable, a total with no definition for the
//!   item's realm, is incomplete with nothing readable, as a field that
//!   could not be read is; its reason is the table's, made once. A value
//!   is open exactly when it would sort as incomplete, so `undecided( … )`,
//!   the sort scalar and a count's sum ask one function (`eval::scalar`).
//!   What a comparison and `has:` make of a value is said here once
//!   ([`compared`], [`present`]), a count left open among it.
//! - **A reading's totals are the table's own** ([`total_of`]): one maker
//!   of a total (rule 10 of the crate), so a reading and the totals it
//!   reads cannot disagree. It costs the rows of every total it reads —
//!   a least stops at the first that is nothing — which a totals batch
//!   would lower (`decisions/search.md`, "Not doing").
//! - **A total's arithmetic is the evaluator's sum** (`eval::Added`, what
//!   a line adds to a sum, or to a count for a row without a slot, which
//!   `eval::sum` adds over an item's lines too), weighted in halves
//!   (`exact::Exact::halved`), so a total and a `sum( … )` over the same
//!   lines cannot disagree (rule 10 of the crate); a ranged total's `avg` is
//!   the mean of its two totals, exact. What a line adds to a total is the
//!   line's alone, so an ask finds it once a line ([`line_in_total`]).
//! - **What a row shows** of a computed value: its value, then the lines
//!   the total's rows named on the item, the totals a reading read, each
//!   by its name with its value, or the properties the derived field
//!   read — and, of the percentile, the lines it took as the item's own
//!   — bounded as every term's evidence is (`eval::evidence`). A count
//!   left open prints its interval, `2..3`, as a socket count does. A
//!   row sorted by a reading shows it first by its own name
//!   ([`sorted_by`]).
//! - **The vocabulary lists a computed value beside the templates** whose
//!   name or definition its narrowing matches — a total's own
//!   definition, its rows and its limit, never the rule the table states
//!   of every total (J29), by a word of which every total would be
//!   listed, and the percentile's what it reads and answers, never the
//!   captured counts and the table's provenance its definition prints
//!   beside that — and none under `line` alone, where `--describe` names
//!   them (the owner, T5 in `search/LEDGER.md`; `counts.rs`), marked
//!   computed, with the count of the matches that
//!   have it, as `has:` of it asks ([`present`]): one whose value is
//!   established, and a count one of whose totals is — never one lacked,
//!   nor one left open with nothing established — routed by
//!   `has:pseudo.<name>`, exactly those.
//!   Why it is open is the open contributors' own reasons (rule 8): a
//!   source a row admits unread, an occurrence whose number or flag is,
//!   the property that could not be read; a reading's are those of the
//!   totals that leave it open.
//! - **The percentile is one reading, in stages** ([`percentile`]): the
//!   realm's table, the properties, the base, the arrays, the side of
//!   each line, the rolls — each answered before the next is read, so a
//!   reason is of the first thing that could not be established, and its
//!   value, its reasons and what a row shows of it cannot disagree (rule
//!   10 of the crate). What the deriver said unread is the deriver's
//!   reason, borrowed: `properties`, an array of lines, a line's number,
//!   the base, a mark under its own key. What only this field can say is
//!   one kind each (`defences::PercentileGap`): the realm has no table;
//!   the item has no base; the base is not in the table, is held more
//!   than once with nothing telling which, or no row of it has every
//!   defence it ranges displayed; an implicit twin on an item of neither
//!   mark, or of both; a twin text in an array no ruling names; no roll
//!   gives the display; the
//!   base's minimum is its maximum; several rolls give different values.
//!   A reason of a line whose side is open says what each reading would
//!   give, where both can be worked.
//! - **Unknown of no more than was lost** (rule 8 of the crate). A line of
//!   a type no roll of the base reads opens nothing, whatever stat it is,
//!   whatever its array and whether or not its number was read. A mark
//!   is asked only of an implicit twin text a roll reads, so a mark that
//!   is no yes or no opens the field there and nowhere else. A mark is
//!   three-valued — a yes where the deriver holds the flag, unknown where
//!   its own key is no yes or no, a no otherwise — and an item eldritch
//!   by one of its two marks is eldritch whatever the other says, so only
//!   a mark still needed and unknown opens it. What `influences` holds is
//!   not asked: on the owner's copy (2026-10-09) the three marks are
//!   their own keys on 92, 96 and 261 items and under `influences` on
//!   none. The enchant drops the quality wherever it sits, being no
//!   defence line; lines that take a defence to nothing or below leave
//!   the display fixing no roll, which is several values. A flag is
//!   never asked (J32): a line counts by its text. The quality is asked
//!   only of an item displaying a defence, and one not read opens the
//!   field only where the enchant does not drop it. A property the deriver read
//!   with no name is a property of no name and none of the field's; one
//!   whose name it could not read may be any.
//! - **A property is a whole number, once.** A defence is displayed as
//!   digits alone, and displayed otherwise, with other than one value, or
//!   more than once, is unread under `properties`, as a damage field's
//!   and a property field's are: which property is the one so named, and
//!   what was unread that may be it, are `properties.rs`'s one rule, which
//!   every reader asks. The quality is the `quality` field's one reading
//!   (`properties.rs`, C114), which the q20 fields read too: `+20%`, its
//!   sign and its `%` each read where written, one whole number of one
//!   property, or unread there by the same words. A base name the
//!   table holds on several rows is the one row all of whose defences the
//!   item displays.
//! - **The arithmetic is of whole numbers** (`exact::Ratio`; the record's
//!   shape of fault, arithmetic on floats): a displayed number, an
//!   increase and a quality are fractions, never floats — the run that
//!   wrote the expected answers found three items of the owner's copy a
//!   float read wrongly, a product at an exact half landing under it. The
//!   rolls of a display are an interval, both ends in (J5 is the upper
//!   end), and a percentile rises with its roll, so the least rolls and
//!   the most give the least value and the most: the display fixes the
//!   value exactly when the two are one, and no combination is walked.
//!   Numbers past what the whole numbers hold — no displayed item's —
//!   are unread to the field, never rounded.

use std::borrow::Cow;
use std::sync::LazyLock;

use crate::bind::NumTest;
use crate::category;
use crate::corpus::{BodyRef, ItemRef, LineRef, PropRef};
use crate::defences::{self, Base, Defence, Does, PercentileGap};
use crate::derive::{Part, Unread};
use crate::describe::Named as Entry;
use crate::error::{ErrorKind, LanguageError};
use crate::eval::{self, Evidence, Outcome, Truth};
use crate::exact::{self, Exact, Ratio};
use crate::properties::{self, FieldRead};
use crate::readings::Readings;
use crate::sockets::Counted;
use crate::totals::{self, Reading, ReadingKind, Total, TotalsTable};
use crate::tree::{Node, Op, Value};

/// A computed value, bound by name.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Named {
    Total {
        table: &'static TotalsTable,
        total: &'static Total,
    },
    /// A reading of other totals (`totals::Reading`).
    Reading {
        table: &'static TotalsTable,
        reading: &'static Reading,
    },
    Derived(Derived),
}

/// The derived fields (C101): each a named pure function of the item. A
/// sum of lines answered as a value of its own is a total, and only the
/// totals table defines one (C94, `totals.rs`); a derived field may add
/// lines on the way to its own value, as the percentile adds an item's
/// local defence modifiers (`rolled`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Derived {
    Dps,
    Pdps,
    /// Elemental damage per second.
    Edps,
    /// Chaos damage per second.
    Cdps,
    /// `dps` and `pdps` at 20 % quality, as the trade site's filters state
    /// them (t41, t42).
    DpsQ20,
    PdpsQ20,
    /// The base defence percentile ([`percentile`]).
    DefencePct,
}

impl Derived {
    const ALL: [Derived; 7] = [
        Derived::Dps,
        Derived::Pdps,
        Derived::Edps,
        Derived::Cdps,
        Derived::DpsQ20,
        Derived::PdpsQ20,
        Derived::DefencePct,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Derived::Dps => "dps",
            Derived::Pdps => "pdps",
            Derived::Edps => "edps",
            Derived::Cdps => "cdps",
            Derived::DpsQ20 => "dps_q20",
            Derived::PdpsQ20 => "pdps_q20",
            Derived::DefencePct => "defence_pct",
        }
    }

    pub fn definition(self) -> String {
        match self {
            Derived::Dps => {
                "damage per second: the attacks per second times the mean of every damage range the item displays — physical, each elemental, chaos — as `Physical Damage`, `Elemental Damage`, `Chaos Damage` and `Attacks per Second` show them, and on a PoE2 item with one element `Fire Damage`, `Cold Damage` or `Lightning Damage`, quality already applied by the game; an item with no attacks per second, or no damage range, lacks it".to_string()
            }
            Derived::Pdps => {
                "physical damage per second: the attacks per second times the mean of `Physical Damage`; an item lacking either property lacks it".to_string()
            }
            Derived::Edps => {
                "elemental damage per second: the attacks per second times the mean of `Elemental Damage`, each of its ranges' means summed, or on a PoE2 item with one element of `Fire Damage`, `Cold Damage` or `Lightning Damage`; an item lacking either property lacks it".to_string()
            }
            Derived::Cdps => {
                "chaos damage per second: the attacks per second times the mean of `Chaos Damage`, which quality does not raise; an item lacking either property lacks it".to_string()
            }
            Derived::DpsQ20 => {
                "damage per second at 20 % quality, as the trade site's Damage per Second states it: `pseudo.dps` with the physical range as `pseudo.pdps_q20` reads it — elemental and chaos damage, which quality does not raise, as displayed; undecided on a PoE2 item that displays them".to_string()
            }
            Derived::PdpsQ20 => {
                "physical damage per second at 20 % quality, as the trade site's Physical DPS states it: each end of `Physical Damage` with the item's quality taken out and 20 % put in — the display × 120 ÷ (100 + the quality), rounded half up, and the display at 20 % or more — its mean times the attacks per second; under the enchant `Quality does not increase Physical Damage`, the display. Not the site's own figure, which works from the roll the display has rounded: on the listings captured from it, the mean damage per hit has differed from the site's, rounded to the nearest half point, by one at most. Undecided on a PoE2 item that displays them, since the rule was read from the PoE1 site alone".to_string()
            }
            Derived::DefencePct => format!(
                "{} Of the captured lines whose side the site's id names, each part holds on all: 442 of 442 explicit, 17 of 17 implicit on an eldritch item, 10 of 10 implicit on a synthesised item. {}",
                self.own_definition(),
                match defences::table() {
                    Ok(table) => table.provenance(),
                    Err(e) => format!("the defence table this build ships does not load: {e}"),
                }
            ),
        }
    }

    /// What a vocabulary narrowing is matched against ([`OWN`]): what the
    /// field reads and answers, without the bookkeeping its definition
    /// prints beside that — the captured lines a part rests on, the
    /// table's version, sources and counts — which names no line and no
    /// value, and by a word of which the field would be listed under a
    /// text it does not read (T5: a narrowing lists those it matches).
    /// One text, which [`Derived::definition`] prints whole and adds to.
    pub fn own_definition(self) -> String {
        match self {
            Derived::Dps
            | Derived::Pdps
            | Derived::Edps
            | Derived::Cdps
            | Derived::DpsQ20
            | Derived::PdpsQ20 => self.definition(),
            Derived::DefencePct => format!(
                "the trade site's Base Percentile, by the site's own rule — \"{SITE_TIP}\": each of `Armour`, `Evasion Rating`, `Energy Shield` and `Ward` that the item's base ranges is worked back from the number displayed to the roll behind it, a roll being any whole number whose display is the item's — (the roll + what the item's own lines add) × (1 + the item's own increases) × (1 + the quality displayed), rounded half up — and the value is each roll's place in the base's range as a percentage, averaged over the defences and rounded half up to a whole number. One departure from the site's words: a display at an exact half admits both whole numbers as rolls. Under `Quality does not increase Defences` the quality is dropped. A line whose text a global stat displays too, a twin text, is told by where it sits: an explicit is the item's own; an implicit on an eldritch item, `searing` or `tangled`, is the global stat and left out; an implicit on a synthesised item is the item's own; a crucible node's line is the item's own, as the site reads it. A roll out of the base's range still reads, over 100 above its maximum and below 0 under its minimum, which no capture has shown: a line misread can show a number out of range. An item displaying none of the four defences lacks it. It is undecided, with the reason, wherever what the item shows does not give one value from lines whose side is established: in a realm with no table, on every item; a base the table lacks, holds more than once with nothing telling which, or no row of which fits what is displayed; a property, an array or a line unread; a twin implicit on an item of neither mark, of both, or whose mark is unread; a twin text in any other array; no roll giving the display; a base whose minimum is its maximum; several rolls giving different values. A defence bound on the trade site is inexact."
            ),
        }
    }

    /// The bound a printed example compares the field with.
    fn example(self) -> u32 {
        match self {
            Derived::Dps
            | Derived::Pdps
            | Derived::Edps
            | Derived::Cdps
            | Derived::DpsQ20
            | Derived::PdpsQ20 => 300,
            Derived::DefencePct => 80,
        }
    }
}

/// The site's own words for its Base Percentile: the tip of its filter
/// (`search/trade-query/data/grammar.json`, the armour filters).
const SITE_TIP: &str = "The percentile of all base defence rolls, averaged (0-100%)";

impl Named {
    pub fn ranged(self) -> bool {
        matches!(self, Named::Total { total, .. } if total.ranged)
    }

    /// The name after `pseudo.`, as the table or the field spells it.
    pub fn name(self) -> &'static str {
        match self {
            Named::Total { total, .. } => &total.name,
            Named::Reading { reading, .. } => &reading.name,
            Named::Derived(derived) => derived.name(),
        }
    }
}

/// A computed value by name, in any case; none for a name nothing defines.
/// A build whose table does not load says so rather than knowing no total.
pub(crate) fn lookup(name: &str) -> Result<Option<Named>, LanguageError> {
    if let Some(derived) = Derived::ALL
        .into_iter()
        .find(|d| d.name().eq_ignore_ascii_case(name))
    {
        return Ok(Some(Named::Derived(derived)));
    }
    let table = table()?;
    if let Some(total) = table.get(name) {
        return Ok(Some(Named::Total { table, total }));
    }
    Ok(table
        .reading(name)
        .map(|reading| Named::Reading { table, reading }))
}

fn table() -> Result<&'static TotalsTable, LanguageError> {
    totals::table().map_err(|e| {
        LanguageError::new(
            ErrorKind::Tree,
            format!("the totals table this build ships does not load: {e}"),
        )
    })
}

/// Every name, the totals in the table's order, its readings, then the
/// derived fields: what a near-name suggestion is scored against. Leaked
/// once from the shipped table, as the class names are (`class::names`).
static NAMES: LazyLock<&'static [&'static str]> = LazyLock::new(|| {
    let mut names: Vec<&'static str> = totals::table()
        .map(|t| {
            t.totals()
                .iter()
                .map(|t| &t.name)
                .chain(t.readings().iter().map(|r| &r.name))
                .map(|name| &*Box::leak(name.clone().into_boxed_str()))
                .collect()
        })
        .unwrap_or_default();
    names.extend(Derived::ALL.iter().map(|d| d.name()));
    Box::leak(names.into_boxed_slice())
});

pub(crate) fn names() -> &'static [&'static str] {
    &NAMES
}

/// The value of a computed value on one item (the module doc).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Valued {
    Value(Exact),
    /// A subtotal, never a total; none readable where the total is
    /// unavailable or a derived field's input could not be read.
    Incomplete(Option<Exact>),
    /// Known absence: a derived field whose input the item lacks, a
    /// total whose lines sum to nothing — no line a row names, or lines
    /// that cancel (C94) — a count of no total, a least one of whose
    /// totals is nothing.
    Lacked,
}

pub(crate) fn value(
    named: Named,
    slot: Option<&str>,
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> Valued {
    read(named, slot, held, readings).0
}

/// A computed value on one item, and the interval a count lies in where
/// it is had and not established: at least one total shown, and more
/// that may be.
fn read(
    named: Named,
    slot: Option<&str>,
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> (Valued, Option<(usize, usize)>) {
    match named {
        Named::Total { table, total } => (total_of(table, total, slot, held, readings), None),
        Named::Reading { table, reading } => match reading.kind {
            ReadingKind::Count => count_of(table, reading, held, readings),
            ReadingKind::Least => (least_of(table, reading, held, readings), None),
        },
        Named::Derived(derived) => (derived_of(derived, held), None),
    }
}

/// A comparison on a computed value (the module doc): decided on a value,
/// undecided on one left open — but a count, decided where the whole of
/// its interval agrees — and lacked where the item lacks it.
pub(crate) fn compared(
    named: Named,
    slot: Option<&str>,
    test: &NumTest,
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> Outcome {
    match read(named, slot, held, readings) {
        (_, Some((low, high))) => match (Counted::Range { low, high }).truth(test) {
            Truth::True => Outcome::Matched,
            Truth::False => Outcome::Failed,
            Truth::Undecided => Outcome::Undecided,
        },
        (Valued::Value(n), _) if test.holds(n.as_f64()) => Outcome::Matched,
        (Valued::Value(_), _) => Outcome::Failed,
        (Valued::Incomplete(_), _) => Outcome::Undecided,
        (Valued::Lacked, _) => Outcome::Lacked,
    }
}

/// Whether the item has the computed value, as `has:` of it asks: its
/// value established — a derived field's inputs read and displayed as
/// numbers (T2), a total's lines summing to something (C94) — or a count
/// one of whose totals is; what is unread leaves it open.
pub(crate) fn present(named: Named, held: ItemRef<'_>, readings: &mut Readings) -> Outcome {
    match read(named, named.ranged().then_some("avg"), held, readings) {
        (Valued::Value(_), _) | (_, Some(_)) => Outcome::Matched,
        (Valued::Incomplete(_), _) => Outcome::Undecided,
        (Valued::Lacked, _) => Outcome::Lacked,
    }
}

/// A computed value as a row prints it beside its name: the number, what
/// was readable of one left open — a count's interval, `2..3` — or
/// nothing.
pub(crate) fn printed(named: Named, slot: Option<&str>, held: ItemRef<'_>) -> serde_json::Value {
    match read(named, slot, held, &mut Readings::afresh()) {
        (_, Some((low, high))) => serde_json::Value::from(format!("{low}..{high}")),
        (Valued::Value(n) | Valued::Incomplete(Some(n)), _) => eval::number_json(n.as_f64()),
        (Valued::Incomplete(None) | Valued::Lacked, _) => serde_json::Value::Null,
    }
}

/// What leaves a computed value open on this item, each contributor's own
/// reason (rule 8 of the crate).
pub(crate) fn unread_of(named: Named, held: ItemRef<'_>) -> Vec<Cow<'_, Unread>> {
    match named {
        Named::Total { table, total } => {
            if let Some(reason) = table.unavailable(held.body().realm()) {
                return vec![Cow::Borrowed(reason)];
            }
            let mut unread: Vec<&Unread> = Vec::new();
            unread_of_total(total, held, &mut unread);
            unread.into_iter().map(Cow::Borrowed).collect()
        }
        // what leaves its totals open, and nothing where it is decided
        // all the same: a least one of whose totals is nothing
        Named::Reading { table, reading } => {
            if let Some(reason) = table.unavailable(held.body().realm()) {
                return vec![Cow::Borrowed(reason)];
            }
            if !matches!(
                value(named, None, held, &mut Readings::afresh()),
                Valued::Incomplete(_)
            ) {
                return Vec::new();
            }
            let mut unread: Vec<&Unread> = Vec::new();
            for total in table.read_by(reading) {
                unread_of_total(total, held, &mut unread);
            }
            unread.into_iter().map(Cow::Borrowed).collect()
        }
        Named::Derived(Derived::DefencePct) => match percentile(held) {
            Ok(_) | Err(Inputs::Lacked) => Vec::new(),
            Err(Inputs::Unread(unread)) => unread,
        },
        Named::Derived(derived) => match inputs(derived, held) {
            Ok(_) | Err(Inputs::Lacked) => Vec::new(),
            Err(Inputs::Unread(unread)) => unread,
        },
    }
}

/// What leaves a total open on this item, each part once: what each row
/// that counts on the item could not read, and — under a row that reads
/// the item's category, where that is not established and the row names
/// a line of the item — the category's own reasons, made where a
/// category term's are (`category::unread`; rule 10 of the crate), and
/// those alone: such a row is not summed, so a number or an array it
/// would have read is no second reason for the one contribution lost
/// (rule 8). A row that does not count on the item reads nothing of it.
fn unread_of_total<'a>(total: &Total, held: ItemRef<'a>, unread: &mut Vec<&'a Unread>) {
    let mut push = |u: &'a Unread| {
        if !unread.iter().any(|seen| std::ptr::eq(*seen, u)) {
            unread.push(u);
        }
    };
    for row in &total.rows {
        match row.counts_on(held.category()) {
            Truth::False => continue,
            Truth::Undecided if names_a_line(row, held) => {
                category::unread(held.body(), held.class(), held.category(), row.asks())
                    .into_iter()
                    .for_each(&mut push);
                // said once (rule 8): the row was not summed
                // ([`total_of`]), so nothing else of it was asked
                continue;
            }
            Truth::Undecided | Truth::True => {}
        }
        let slots: &[Option<&str>] = if total.ranged {
            &[Some("low"), Some("high")]
        } else {
            &[row.slot.as_deref()]
        };
        for slot in slots {
            eval::unread_of_sum(held, &row.group, *slot)
                .into_iter()
                .for_each(&mut push);
        }
    }
}

/// Whether the row's selector picks a line of the item: what a row that
/// reads the item's category leaves unread where the category cannot say
/// whether the row counts it.
fn names_a_line(row: &totals::Row, held: ItemRef<'_>) -> bool {
    eval::selected(held, &row.group).next().is_some()
}

/// What a row shows of a computed value that matched: the lines the
/// total's rows named on the item, the totals a reading read that the
/// item shows, or the properties the derived field read.
pub(crate) fn evidence(named: Named, held: ItemRef<'_>) -> Vec<Evidence> {
    pieces(named, held)
        .into_iter()
        .map(eval::Piece::evidence)
        .collect()
}

/// What [`evidence`] gives, each line as the occurrence it is, so that a
/// sum of several values shows an occurrence two terms read once (C215).
pub(crate) fn pieces(named: Named, held: ItemRef<'_>) -> Vec<eval::Piece<'_>> {
    use eval::Piece;
    match named {
        Named::Total { total, .. } => {
            let mut lines: Vec<LineRef<'_>> = Vec::new();
            // the lines of the rows that count on the item: a weapon's
            // own line is no line of a row that means the other twin
            for row in total
                .rows
                .iter()
                .filter(|row| row.counts_on(held.category()) == Truth::True)
            {
                for line in eval::selected(held, &row.group) {
                    if !lines.iter().any(|seen| seen.is(line)) {
                        lines.push(line);
                    }
                }
            }
            lines.sort_by_key(|line| held.body().lines().position(|l| l.is(*line)));
            lines.into_iter().map(Piece::Line).collect()
        }
        Named::Reading { table, reading } => table
            .read_by(reading)
            .filter_map(
                |total| match total_of(table, total, None, held, &mut Readings::afresh()) {
                    Valued::Value(n) => Some(Piece::Other(Evidence::Value {
                        name: format!("pseudo.{}", total.name),
                        value: eval::number_json(n.as_f64()),
                    })),
                    Valued::Incomplete(_) | Valued::Lacked => None,
                },
            )
            .collect(),
        // the properties read, then the lines taken as the item's own
        Named::Derived(Derived::DefencePct) => match percentile(held) {
            Ok(read) => read
                .shown
                .into_iter()
                .map(|shown| Piece::Other(shown_evidence(shown)))
                .chain(read.lines.into_iter().map(Piece::Line))
                .collect(),
            Err(_) => Vec::new(),
        },
        Named::Derived(derived) => match inputs(derived, held) {
            Ok(read) => read
                .shown
                .into_iter()
                .map(|shown| Piece::Other(shown_evidence(shown)))
                .collect(),
            Err(_) => Vec::new(),
        },
    }
}

fn shown_evidence(property: PropRef<'_>) -> Evidence {
    Evidence::Shown {
        part: property.array().to_string(),
        text: property.text().to_string(),
    }
}

/// What a row shows of a computed value it is sorted by: what
/// [`evidence`] gives — and a reading first by its own name with its
/// value, as a field is, since what it read is named values too and the
/// first of a sort's is taken for the sort's own. One that has nothing
/// to print shows nothing.
pub(crate) fn sorted_by(named: Named, slot: Option<&str>, held: ItemRef<'_>) -> Vec<Evidence> {
    let Named::Reading { reading, .. } = named else {
        return evidence(named, held);
    };
    match printed(named, slot, held) {
        serde_json::Value::Null => Vec::new(),
        value => std::iter::once(Evidence::Value {
            name: format!("pseudo.{}", reading.name),
            value,
        })
        .chain(evidence(named, held))
        .collect(),
    }
}

// ---- totals ---------------------------------------------------------------------------------------

fn total_of<'q>(
    table: &TotalsTable,
    total: &'q Total,
    slot: Option<&str>,
    held: ItemRef<'_>,
    readings: &mut Readings<'q>,
) -> Valued {
    if table.unavailable(held.body().realm()).is_some() {
        return Valued::Incomplete(None);
    }
    // what each row reads of the item's lines, each line's part found
    // once an ask (`readings.rs`), in the worker's buffer; nothing where
    // no line is any row's
    let mut read = readings.rows();
    for line in held.body().lines() {
        for (at, part) in readings
            .total_line(total, line, || line_in_total(total, line))
            .iter()
        {
            if read.is_empty() {
                read.resize(total.rows.len(), RowRead::default());
            }
            read[*at].and(part);
        }
    }
    let mut complete = true;
    let nothing = Exact::default();
    let none = RowRead::default();
    // the item's, asked once for every row: its category, and whether it
    // left anything unread, which no row's sources are where it left none
    let category = held.category();
    let all_read = held.unread().next().is_none();
    let mut row_sum = |part: usize, at: usize, row: &totals::Row| -> Exact {
        let read = read.get(at).unwrap_or(&none);
        // a row that reads what the item is (`totals.rs`): where its id
        // holds the row counts nothing and reads nothing of the item;
        // where the category cannot say, a line the row names is a
        // contribution unread — and with no such line there is none
        match row.counts_on(category) {
            Truth::False => return nothing,
            Truth::Undecided if read.picked => {
                complete = false;
                return nothing;
            }
            Truth::Undecided | Truth::True => {}
        }
        let sources_read = all_read || eval::sources_read(held, &row.group);
        let (value, whole) = read.parts[part].of(sources_read);
        complete &= whole;
        value.halved(row.halves)
    };
    let (value, is_nothing) = if total.ranged {
        let low = Exact::sum(
            total
                .rows
                .iter()
                .enumerate()
                .map(|(at, row)| row_sum(0, at, row)),
        );
        let high = Exact::sum(
            total
                .rows
                .iter()
                .enumerate()
                .map(|(at, row)| row_sum(1, at, row)),
        );
        let value = match slot {
            Some("low") => low,
            Some("high") => high,
            _ => low.mid(high),
        };
        (value, low == nothing && high == nothing)
    } else {
        let value = Exact::sum(
            total
                .rows
                .iter()
                .enumerate()
                .map(|(at, row)| row_sum(0, at, row)),
        );
        (value, value == nothing)
    };
    readings.rows_back(read);
    if !complete {
        // what could not be read may be what makes it something
        Valued::Incomplete(Some(value))
    } else if is_nothing {
        Valued::Lacked
    } else {
        Valued::Value(value)
    }
}

/// What one row of a total reads of the lines of an item: whether its
/// selector picks one ([`names_a_line`]), and what each slot the total
/// sums adds of them — a ranged total's `low`, then its `high`; another
/// total's row's slot, or for a row with no slot its count
/// (`eval::Added`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RowRead {
    picked: bool,
    parts: [eval::Added; 2],
}

impl RowRead {
    fn and(&mut self, other: &RowRead) {
        self.picked |= other.picked;
        for (mine, theirs) in self.parts.iter_mut().zip(&other.parts) {
            mine.and(*theirs);
        }
    }
}

/// What one line adds to a total: each row that reads anything of it, by
/// its place among the total's rows, with what it reads. A function of
/// the total and the line alone, so an ask finds it once a line
/// (`readings.rs`).
fn line_in_total(total: &Total, line: LineRef<'_>) -> Vec<(usize, RowRead)> {
    total
        .rows
        .iter()
        .enumerate()
        .filter_map(|(at, row)| {
            if cut(row, line) {
                return None;
            }
            let selector = row.group.selector.of(line);
            // a row that compares no slot has its whole for its selector,
            // and of a line displayed whole each reads one truth
            // (`group::Asked::parts`): where it is no, nothing is read
            if selector == Truth::False && row.group.selects_only && !line.has_rows() {
                return None;
            }
            let part = |slot: Option<&str>| eval::Added::of_line(&row.group, slot, line);
            let parts = if total.ranged {
                [part(Some("low")), part(Some("high"))]
            } else {
                [part(row.slot.as_deref()), eval::Added::default()]
            };
            let read = RowRead {
                picked: selector == Truth::True,
                parts,
            };
            (read.picked || read.parts.iter().any(|p| !p.is_nothing())).then_some((at, read))
        })
        .collect()
}

/// Whether a row of a total is left out of what `line` adds before it is
/// asked anything: a row that compares no slot and names no template of
/// the line reads nothing of it, read whole or by row
/// (`group::Asked::may_hold`). Held by [`cut_reads_nothing`].
fn cut(row: &totals::Row, line: LineRef<'_>) -> bool {
    row.group.selects_only && !row.group.selector.may_hold(line)
}

/// Over every line of `corpus` and every row of every shipped total, a
/// row `line_in_total` leaves out (`cut`) reads nothing of the line
/// asked as if it were not: its selector is a no and each slot it sums
/// adds nothing. The cut sits below both readings (`readings.rs`), so the
/// answer read afresh cannot see it; this is what holds it. How many cuts
/// were held, or the first that reads something. For the tests alone.
pub fn cut_reads_nothing(corpus: &crate::Corpus) -> Result<usize, String> {
    let table = table().map_err(|e| e.to_string())?;
    let mut held = 0;
    for item in corpus.items() {
        for line in item.body().lines() {
            for total in table.totals() {
                for row in total.rows.iter().filter(|row| cut(row, line)) {
                    held += 1;
                    // the slots `line_in_total` reads
                    let (ranged, own) = ([Some("low"), Some("high")], [row.slot.as_deref()]);
                    let slots: &[Option<&str>] = if total.ranged { &ranged } else { &own };
                    let reads = row.group.selector.of(line) != Truth::False
                        || slots.iter().any(|slot| {
                            !eval::Added::of_line(&row.group, *slot, line).is_nothing()
                        });
                    if reads {
                        return Err(format!(
                            "a row of {} left out of {}'s line `{}` reads it",
                            total.name,
                            item.id(),
                            line.names().next().unwrap_or_default()
                        ));
                    }
                }
            }
        }
    }
    Ok(held)
}

// ---- readings of other totals -------------------------------------------------------------------------

/// A count (the module doc): how many of its totals the item shows, and
/// the interval it lies in where one is shown and another is open.
fn count_of(
    table: &'static TotalsTable,
    reading: &'static Reading,
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> (Valued, Option<(usize, usize)>) {
    if table.unavailable(held.body().realm()).is_some() {
        return (Valued::Incomplete(None), None);
    }
    let (mut low, mut high) = (0, 0);
    for total in table.read_by(reading) {
        match total_of(table, total, None, held, readings) {
            Valued::Value(_) => {
                low += 1;
                high += 1;
            }
            // what could not be read may be what makes it something
            Valued::Incomplete(_) => high += 1,
            Valued::Lacked => {}
        }
    }
    let shown = Exact::of(low as f64);
    match (low, high) {
        (_, 0) => (Valued::Lacked, None),
        (low, high) if low == high => (Valued::Value(shown), None),
        // none established: the count may be none
        (0, _) => (Valued::Incomplete(None), None),
        (low, high) => (Valued::Incomplete(Some(shown)), Some((low, high))),
    }
}

/// A least (the module doc): the smallest of its totals where the item
/// shows every one. A total of nothing decides it, so the reading stops
/// there.
fn least_of(
    table: &'static TotalsTable,
    reading: &'static Reading,
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> Valued {
    if table.unavailable(held.body().realm()).is_some() {
        return Valued::Incomplete(None);
    }
    let mut least: Option<Exact> = None;
    let mut complete = true;
    for total in table.read_by(reading) {
        match total_of(table, total, None, held, readings) {
            Valued::Value(n) => least = Some(least.map_or(n, |least| least.min(n))),
            Valued::Incomplete(_) => complete = false,
            Valued::Lacked => return Valued::Lacked,
        }
    }
    match (complete, least) {
        (true, Some(least)) => Valued::Value(least),
        (true, None) => Valued::Lacked,
        (false, least) => Valued::Incomplete(least),
    }
}

// ---- derived fields -----------------------------------------------------------------------------------

/// The properties a derived field reads, by the name the game displays.
const ATTACKS_PER_SECOND: &str = "Attacks per Second";
const PHYSICAL: &str = "Physical Damage";
/// Several elements under one name, as every PoE1 weapon displays its
/// own. A PoE2 weapon with one element displays it under that element's
/// name instead (N64): `Cold Damage` and `Fire Damage` were seen, and
/// `Lightning Damage` is presumed from them, as `Chaos Damage` is from
/// PoE1. Were GGG to name one otherwise, a name ending in ` Damage`, as
/// every damage name seen does, leaves the damage open
/// (`properties::strange_in_poe2`); one ending otherwise is not caught.
const ELEMENTAL: [&str; 4] = [
    "Elemental Damage",
    "Fire Damage",
    "Cold Damage",
    "Lightning Damage",
];
/// The enchant under which quality raises no physical damage, so the q20
/// damage is the display.
const NO_QUALITY: &str = "Quality does not increase Physical Damage";
/// The quality at and past which the display is the damage at 20 %.
const Q20: i128 = 20;
const CHAOS: &str = "Chaos Damage";

/// What a derived field read on an item.
struct Read<'a> {
    value: Exact,
    /// The properties read, in the item's order.
    shown: Vec<PropRef<'a>>,
}

/// Why a derived field has no value.
enum Inputs<'a> {
    Lacked,
    Unread(Vec<Cow<'a, Unread>>),
}

fn derived_of(derived: Derived, held: ItemRef<'_>) -> Valued {
    let read = match derived {
        Derived::DefencePct => percentile(held).map(|read| read.value),
        Derived::Dps
        | Derived::Pdps
        | Derived::Edps
        | Derived::Cdps
        | Derived::DpsQ20
        | Derived::PdpsQ20 => inputs(derived, held).map(|read| read.value),
    };
    match read {
        Ok(value) => Valued::Value(value),
        Err(Inputs::Lacked) => Valued::Lacked,
        Err(Inputs::Unread(_)) => Valued::Incomplete(None),
    }
}

/// The damage a damage field reads, beside the attack speed; the
/// percentile's properties are its own ([`percentile`]).
fn damage_names(derived: Derived) -> &'static [&'static str] {
    match derived {
        Derived::Pdps | Derived::PdpsQ20 => &[PHYSICAL],
        Derived::Edps => &ELEMENTAL,
        Derived::Cdps => &[CHAOS],
        Derived::Dps | Derived::DpsQ20 => &[
            PHYSICAL,
            ELEMENTAL[0],
            ELEMENTAL[1],
            ELEMENTAL[2],
            ELEMENTAL[3],
            CHAOS,
        ],
        Derived::DefencePct => &[],
    }
}

/// The one reading of a damage field's inputs. What was unread of the
/// properties leaves the field open where it may be a property the field
/// reads (`properties::unread_under`); each property is the one so named
/// (`properties::one`), and the attack speed is the `attacks_per_second`
/// field's own reading, so the field and this cannot disagree (rule 10).
/// A property displayed more than once, as no number and no range, or
/// whose product the units cannot hold, is unread under `properties`.
fn inputs(derived: Derived, held: ItemRef<'_>) -> Result<Read<'_>, Inputs<'_>> {
    let item = held.body();
    let names = damage_names(derived);
    let unread = properties::unread_under(item, "properties", &|name| {
        name.eq_ignore_ascii_case(ATTACKS_PER_SECOND)
            || names.iter().any(|n| n.eq_ignore_ascii_case(name))
    });
    if !unread.is_empty() {
        return Err(Inputs::Unread(unread));
    }
    let mut problems: Vec<Cow<'_, Unread>> = Vec::new();
    let mut damage: Vec<PropRef<'_>> = Vec::new();
    for name in names {
        match properties::one(item, "properties", name) {
            Ok(None) => {}
            Ok(Some(property)) => damage.push(property),
            Err(unread) => problems.push(unread),
        }
    }
    let speed = properties::attacks_per_second(item);
    // a PoE2 weapon's damage under a name not known may be any but the
    // physical, whose name is
    let strange = match derived {
        Derived::Pdps | Derived::PdpsQ20 => Vec::new(),
        _ => properties::strange_in_poe2(item, "properties", &|name| {
            name.to_ascii_lowercase().ends_with(" damage")
                && !damage_names(Derived::Dps)
                    .iter()
                    .any(|n| n.eq_ignore_ascii_case(name))
        }),
    };
    if matches!(speed, FieldRead::Lacked)
        || (damage.is_empty() && problems.is_empty() && strange.is_empty())
    {
        return Err(Inputs::Lacked);
    }
    let q20 = matches!(derived, Derived::DpsQ20 | Derived::PdpsQ20);
    if q20 && properties::is_poe2(item.realm()) {
        let displayed = match derived {
            Derived::PdpsQ20 => Derived::Pdps,
            _ => Derived::Dps,
        };
        return Err(Inputs::Unread(vec![properties::q20_in_poe2(
            &format!("pseudo.{}", derived.name()),
            &format!("pseudo.{}", displayed.name()),
        )]));
    }
    if !strange.is_empty() {
        return Err(Inputs::Unread(strange));
    }
    let (speed, aps) = match speed {
        FieldRead::Value { value, shown, .. } => (Some(value), shown.first().copied()),
        FieldRead::Unread(unread) => {
            problems.extend(unread);
            (None, None)
        }
        FieldRead::Lacked => (None, None),
    };
    // at 20 % quality, the physical range alone: the item's quality as
    // the `quality` row reads it (rule 10), none displayed none
    let physical = |p: PropRef<'_>| p.name().eq_ignore_ascii_case(PHYSICAL);
    let mut quality_shown: Option<PropRef<'_>> = None;
    let quality: Option<i128> = if q20 && damage.iter().any(|p| physical(*p)) {
        // the quality and the enchant read before either decides, as the
        // q20 defences read theirs (`properties::q20`): one unread leaves
        // the value open only where the other does not settle it
        let quality = properties::quality(item);
        if let Ok(Some((_, property))) = quality {
            quality_shown = Some(property);
        }
        let enchant = properties::lines_named(item, &|t| t.eq_ignore_ascii_case(NO_QUALITY));
        match (quality, enchant) {
            (Ok(q), _) if q.is_some_and(|(n, _)| n >= Q20) => q.map(|(n, _)| n),
            // the enchant: quality raises no physical damage, so the
            // display stands, as it does at 20 % (`at_twenty`); the site's
            // own figure is unaugmented under it (n03, n05, u100)
            (_, Ok(lines)) if !lines.is_empty() => Some(Q20),
            (Ok(q), Ok(_)) => Some(q.map_or(0, |(n, _)| n)),
            (quality, enchant) => {
                problems.extend(quality.err().into_iter().chain(enchant.err()).flatten());
                None
            }
        }
    } else {
        None
    };
    // the mean of a damage property: the sum of its ranges' means
    let mean_of = |p: PropRef<'_>, problems: &mut Vec<Cow<'_, Unread>>| -> Option<Exact> {
        let mut means = Vec::with_capacity(p.values().len());
        for value in p.values() {
            match range(value) {
                Some((low, high)) if q20 && physical(p) => {
                    match quality.map(|q| (at_twenty(low, q), at_twenty(high, q))) {
                        Some((Some(low), Some(high))) => means.push(low.mid(high)),
                        // the quality unread is said where it was read
                        None => means.push(low.mid(high)),
                        Some(_) => {
                            problems.push(properties::problem(
                                p,
                                "no whole numbers to put 20 % quality in",
                            ));
                            return None;
                        }
                    }
                }
                Some((low, high)) => means.push(low.mid(high)),
                None => {
                    problems.push(properties::problem(
                        p,
                        "no number and no range of two the search reads",
                    ));
                    return None;
                }
            }
        }
        if means.is_empty() {
            problems.push(properties::problem(p, "no value"));
            return None;
        }
        Some(Exact::sum(means))
    };
    let means: Vec<Option<Exact>> = damage.iter().map(|p| mean_of(*p, &mut problems)).collect();
    let product = match (speed, means.into_iter().collect::<Option<Vec<Exact>>>()) {
        (Some(speed), Some(means)) => {
            let mean = Exact::sum(means);
            let product = mean.times(speed);
            if let (None, Some(aps)) = (product, aps) {
                problems.push(properties::problem(
                    aps,
                    &format!(
                        "times the damage's mean {}, a product of more decimals than the search reads",
                        mean.as_f64()
                    ),
                ));
            }
            product
        }
        _ => None,
    };
    if !problems.is_empty() {
        return Err(Inputs::Unread(problems));
    }
    let Some(value) = product else {
        return Err(Inputs::Unread(Vec::new()));
    };
    let mut shown: Vec<PropRef<'_>> = aps.into_iter().chain(damage).chain(quality_shown).collect();
    shown.sort_by_key(|p| item.properties().position(|q| q.is(*p)));
    Ok(Read { value, shown })
}

/// A damage range's end at 20 % quality (S26's rule, as the q20 defences
/// are: `properties.rs`): the display × 120 ÷ (100 + the quality), rounded
/// half up, and the display where the quality is 20 % or more; none for an
/// end that is no whole number.
fn at_twenty(end: Exact, quality: i128) -> Option<Exact> {
    let n = end.as_whole()?;
    if quality >= Q20 {
        return Some(end);
    }
    Ratio::new(n * 120, 100 + quality)
        .and_then(Ratio::half_up)
        .and_then(Exact::whole)
}

// ---- the base defence percentile -------------------------------------------------------------------

/// The item's marks J8 reads: an eldritch item's, and a synthesised one's.
const ELDRITCH: [&str; 2] = ["searing", "tangled"];
const SYNTHESISED: &str = "synthesised";

/// What the percentile read on an item.
struct Percentile<'a> {
    value: Exact,
    /// The properties read, in the item's order.
    shown: Vec<PropRef<'a>>,
    /// The lines taken as the item's own, the enchant among them, in the
    /// item's order.
    lines: Vec<LineRef<'a>>,
}

/// What J8 reads of the item: which kind of item it is.
enum Mark<'a> {
    Eldritch,
    Synthesised,
    Both,
    Neither,
    /// A mark is no yes or no: the deriver's own unread, under its key.
    Unread(Vec<&'a Unread>),
}

fn mark_of(item: BodyRef<'_>) -> Mark<'_> {
    // a mark is three-valued: a yes where the deriver holds the flag,
    // unknown where its own key is no yes or no, a no otherwise; and an
    // item is eldritch by either of its two marks. Only a mark still
    // needed and unknown leaves the item's kind open (rule 8).
    let has = |mark: &str| item.flags().any(|flag| flag == mark);
    let (eldritch, synthesised) = (ELDRITCH.into_iter().any(has), has(SYNTHESISED));
    let unread: Vec<&Unread> = item
        .unread()
        .filter(|u| {
            matches!(&u.part, Part::Field(key)
                if (!eldritch && ELDRITCH.contains(&key.as_str()))
                    || (!synthesised && key == SYNTHESISED))
        })
        .collect();
    if !unread.is_empty() {
        return Mark::Unread(unread);
    }
    match (eldritch, synthesised) {
        (true, true) => Mark::Both,
        (true, false) => Mark::Eldritch,
        (false, true) => Mark::Synthesised,
        (false, false) => Mark::Neither,
    }
}

/// A line the item's own stat made: what it does, to which of the
/// defences the base ranges, and its number.
#[derive(Clone)]
struct Local {
    does: Does,
    to: Vec<Defence>,
    number: Ratio,
}

/// What the rolls behind a display give.
enum Rolled {
    Value(i128),
    /// What the display does not fix, each with its words.
    Open(Vec<(PercentileGap, String)>),
    /// Whole numbers past what the search computes with.
    TooLarge,
}

/// The field left open, by these reasons.
fn open<'a, T>(reasons: Vec<Cow<'a, Unread>>) -> Result<T, Inputs<'a>> {
    Err(Inputs::Unread(reasons))
}

fn gap(gap: PercentileGap, problem: String) -> Cow<'static, Unread> {
    Cow::Owned(Unread {
        part: Part::Percentile(gap),
        problem,
        line: None,
        name: None,
        socket: None,
    })
}

/// The base defence percentile of an item (the module doc, C101): the
/// one reading of it, which its value, its reasons and what a row shows
/// of it all ask. Each stage answers before the next is read, so a
/// reason is of the first thing that could not be established: the
/// realm's table, the properties, the base, the arrays, the side of each
/// line and the quality where the enchant does not drop it, the rolls.
fn percentile(held: ItemRef<'_>) -> Result<Percentile<'_>, Inputs<'_>> {
    let item = held.body();
    let table = match defences::table() {
        Ok(table) => table,
        // no corpus is loaded over a table that does not load (`corpus.rs`)
        Err(e) => return open(vec![gap(PercentileGap::NoTableForRealm, e.to_string())]),
    };
    // J35: a realm with no table, on every item of it
    if let Some(reason) = table.unavailable(item.realm()) {
        return open(vec![Cow::Borrowed(reason)]);
    }

    // the properties: the four defences, and the quality
    let properties = Part::Properties("properties".to_string());
    let is_defence = |name: &str| {
        Defence::ALL
            .iter()
            .any(|d| d.property().eq_ignore_ascii_case(name))
    };
    // each defence the one so named, and read as the q20 fields read it
    // (`properties.rs`): one reading of a displayed defence
    let mut reasons = properties::unread_under(item, "properties", &is_defence);
    let mut displayed: Vec<(Defence, i128, PropRef<'_>)> = Vec::new();
    for defence in Defence::ALL {
        match properties::one(item, "properties", defence.property()) {
            Ok(None) => {}
            Ok(Some(property)) => match properties::defence(property, None) {
                Ok(number) => displayed.push((defence, number, property)),
                Err(reason) => reasons.push(reason),
            },
            Err(reason) => reasons.push(reason),
        }
    }
    if !reasons.is_empty() {
        return open(reasons);
    }
    // known absence (C93): none of the four is displayed, and everything
    // that could hold one was read
    if displayed.is_empty() {
        return Err(Inputs::Lacked);
    }
    // the quality is asked only of an item displaying a defence (rule 8),
    // by the `quality` field's own reading (`properties.rs`), which the
    // q20 fields read too; whether it is needed is the enchant's, below
    let quality = properties::quality(item);

    // the base: the one row of the table all of whose defences the item
    // displays
    let Some(name) = item.base() else {
        let unread: Vec<Cow<'_, Unread>> = item
            .unread()
            .filter(|u| matches!(&u.part, Part::Field(key) if key == "baseType"))
            .map(Cow::Borrowed)
            .collect();
        return open(if unread.is_empty() {
            vec![gap(
                PercentileGap::NoBase,
                format!(
                    "the item has no base to look up in the defence table (defences v{})",
                    table.version()
                ),
            )]
        } else {
            unread
        });
    };
    let rows = table.bases(name);
    if rows.is_empty() {
        return open(vec![gap(
            PercentileGap::BaseNotInTable,
            format!(
                "`{name}` is not in the defence table (defences v{})",
                table.version()
            ),
        )]);
    }
    let shows = |defence: Defence| displayed.iter().any(|(d, _, _)| *d == defence);
    let fits: Vec<&Base> = rows
        .iter()
        .filter(|base| !base.is_empty() && base.ranges().all(|(defence, _)| shows(defence)))
        .collect();
    let base = match fits.as_slice() {
        [base] => *base,
        [] => {
            return open(vec![gap(
                PercentileGap::BaseDefenceNotDisplayed,
                if rows.iter().all(|base| base.is_empty()) {
                    format!(
                        "`{name}` ranges no defence in the defence table (defences v{})",
                        table.version()
                    )
                } else {
                    format!(
                        "no row of `{name}` in the defence table has every defence it ranges displayed (defences v{})",
                        table.version()
                    )
                },
            )]);
        }
        fits => {
            return open(vec![gap(
                PercentileGap::BaseHeldMoreThanOnce,
                format!(
                    "the defence table holds `{name}` {} times, and the defences displayed are those of {} of its rows (defences v{})",
                    rows.len(),
                    fits.len(),
                    table.version()
                ),
            )]);
        }
    };

    // the arrays: one that is no array, or an element that is no line,
    // may hold a line the field reads (rule 8) — a crucible node's too,
    // J29 being the totals' rule and not this field's
    let reasons: Vec<Cow<'_, Unread>> = item
        .unread()
        .filter(|u| match &u.part {
            Part::Lines(_) => true,
            Part::Field(key) => key == "hybrid",
            _ => false,
        })
        .map(Cow::Borrowed)
        .collect();
    if !reasons.is_empty() {
        return open(reasons);
    }

    // the lines: which are the item's own (J8, J33)
    let mark = mark_of(item);
    let mut own: Vec<Local> = Vec::new();
    // a line whose side is not established: its reason, and the line as
    // it would count were it the item's own
    let mut sides: Vec<(Option<PercentileGap>, LineRef<'_>, Option<Local>)> = Vec::new();
    let mut reasons: Vec<Cow<'_, Unread>> = Vec::new();
    let mut taken: Vec<LineRef<'_>> = Vec::new();
    let mut quality_dropped = false;
    for (at, line) in item.lines().enumerate() {
        // a mod displayed over several rows is read row by row
        let names: Vec<(&str, &[Option<f64>])> = if line.has_rows() {
            line.rows()
                .map(|row| (row.template(), row.read()))
                .collect()
        } else {
            let whole = line.whole();
            vec![(whole.template(), whole.read())]
        };
        for (template, numbers) in names {
            let Some(row) = table.line(template) else {
                continue;
            };
            if row.does == Does::DropQuality {
                // J6: under the enchant the quality term is dropped —
                // wherever it sits: it is no defence line, and is not
                // asked whose it is
                quality_dropped = true;
                taken.push(line);
                continue;
            }
            // a line of a type no roll reads changes no roll, whatever
            // stat it is (rule 8): it opens nothing
            let to: Vec<Defence> = row
                .to
                .iter()
                .copied()
                .filter(|defence| base.ranged(*defence))
                .collect();
            if to.is_empty() {
                continue;
            }
            // whose the line is; `None` where it is the global stat's
            let side: Option<Result<(), Option<PercentileGap>>> = match line.source() {
                // a crucible node's line is the item's own, as the site
                // reads it (t54; J33's "until the site is asked", asked)
                "crucible" => Some(Ok(())),
                _ if !row.twin => Some(Ok(())),
                "explicit" => Some(Ok(())),
                "implicit" => match &mark {
                    Mark::Eldritch => None,
                    Mark::Synthesised => Some(Ok(())),
                    Mark::Neither => Some(Err(Some(PercentileGap::TwinOfNeitherMark))),
                    Mark::Both => Some(Err(Some(PercentileGap::TwinOfBothMarks))),
                    Mark::Unread(_) => Some(Err(None)),
                },
                _ => Some(Err(Some(PercentileGap::TwinInAnotherArray))),
            };
            let Some(side) = side else {
                continue;
            };
            // the `reduced` spelling is its stat below nothing
            let local = numbers.first().copied().flatten().map(|number| {
                let number = Ratio::of(Exact::of(match row.does {
                    Does::Reduce => -number.abs(),
                    Does::Add | Does::Increase | Does::DropQuality => number,
                }));
                Local {
                    does: row.does,
                    to: to.clone(),
                    number,
                }
            });
            match (side, local) {
                (Ok(()), Some(local)) => {
                    own.push(local);
                    taken.push(line);
                }
                // the item's own line, its number unread: the deriver's
                // own reason, of this occurrence
                (Ok(()), None) => {
                    let before = reasons.len();
                    reasons.extend(
                        item.unread()
                            .filter(|u| u.line == Some(at) && matches!(u.part, Part::Numbers(_)))
                            .map(Cow::Borrowed),
                    );
                    if reasons.len() == before {
                        reasons.push(Cow::Owned(Unread {
                            part: Part::Numbers(line.source().to_string()),
                            problem: format!(
                                "`{}`: a number the search does not read",
                                line.text()
                            ),
                            line: Some(at),
                            name: None,
                            socket: None,
                        }));
                    }
                }
                (Err(why), local) => sides.push((why, line, local)),
            }
        }
    }
    // the quality, where the enchant does not drop it: one not read is a
    // reason only then, and the reasons stop the rolls before the term is
    // used
    let quality_term = match (&quality, quality_dropped) {
        (_, true) | (Ok(None), false) => 0,
        (Ok(Some((number, _))), false) => *number,
        (Err(unread), false) => {
            reasons.extend(unread.iter().cloned());
            0
        }
    };
    let shown_of = |defence: Defence| {
        displayed
            .iter()
            .find(|(d, _, _)| *d == defence)
            .map(|(_, number, _)| *number)
    };
    if !sides.is_empty() {
        // what each reading would give, where both can be worked
        let said = |rolled: Rolled| match rolled {
            Rolled::Value(value) => value.to_string(),
            Rolled::Open(_) | Rolled::TooLarge => "no value".to_string(),
        };
        let readings = if reasons.is_empty() && sides.iter().all(|(_, _, local)| local.is_some()) {
            let without = said(rolled(base, &shown_of, quality_term, &own));
            let with: Vec<Local> = own
                .iter()
                .chain(sides.iter().filter_map(|(_, _, local)| local.as_ref()))
                .cloned()
                .collect();
            format!(
                ": {} were it the item's own, {without} were it left out",
                said(rolled(base, &shown_of, quality_term, &with))
            )
        } else {
            String::new()
        };
        for (why, line, _) in &sides {
            let text = line.text().replace('\n', " / ");
            match why {
                Some(PercentileGap::TwinInAnotherArray) => reasons.push(gap(
                    PercentileGap::TwinInAnotherArray,
                    format!(
                        "`{text}` is a text a local stat and a global one both display, among the item's {} lines, where no ruling says which it is{readings}",
                        line.source()
                    ),
                )),
                Some(PercentileGap::TwinOfBothMarks) => reasons.push(gap(
                    PercentileGap::TwinOfBothMarks,
                    format!(
                        "the implicit `{text}` is a text a local stat and a global one both display, on an item both eldritch and synthesised{readings}"
                    ),
                )),
                Some(why) => reasons.push(gap(
                    *why,
                    format!(
                        "the implicit `{text}` is a text a local stat and a global one both display, on an item neither eldritch nor synthesised{readings}"
                    ),
                )),
                // the mark is the deriver's to say unread, once
                None => {
                    if let Mark::Unread(unread) = &mark {
                        for u in unread {
                            if !reasons.iter().any(|seen| std::ptr::eq(seen.as_ref(), *u)) {
                                reasons.push(Cow::Borrowed(*u));
                            }
                        }
                    }
                }
            }
        }
    }
    if !reasons.is_empty() {
        return open(reasons);
    }

    // the rolls
    let value = match rolled(base, &shown_of, quality_term, &own) {
        Rolled::Value(value) => value,
        Rolled::Open(gaps) => {
            return open(
                gaps.into_iter()
                    .map(|(why, problem)| gap(why, problem))
                    .collect(),
            );
        }
        Rolled::TooLarge => return open(vec![too_large(&properties)]),
    };
    let Some(value) = Exact::whole(value) else {
        return open(vec![too_large(&properties)]);
    };
    let mut shown: Vec<PropRef<'_>> = displayed
        .iter()
        .filter(|(defence, _, _)| base.ranged(*defence))
        .map(|(_, _, property)| *property)
        .chain(quality.ok().flatten().map(|(_, property)| property))
        .collect();
    shown.sort_by_key(|p| item.properties().position(|q| q.is(*p)));
    let mut lines: Vec<LineRef<'_>> = Vec::new();
    for line in taken {
        if !lines.iter().any(|seen| seen.is(line)) {
            lines.push(line);
        }
    }
    Ok(Percentile {
        value,
        shown,
        lines,
    })
}

/// The reason of whole numbers past what the search computes with: no
/// displayed item's, said as a product the units cannot hold is said
/// (`exact.rs`) — unread to what asked it, never rounded.
fn too_large(properties: &Part) -> Cow<'static, Unread> {
    Cow::Owned(Unread {
        part: properties.clone(),
        problem: "the defences displayed and the lines beside them give a roll of more digits than the search computes with".to_string(),
        line: None,
        name: None,
        socket: None,
    })
}

/// The value the rolls behind a display give (the module doc, C101, J5,
/// J33, J34), in whole numbers alone. A defence displays (roll + flat) ×
/// (1 + increase) × (1 + quality), rounded half up, so the rolls of a
/// display `d` are the whole numbers from (d − ½) ÷ mult − flat up to
/// (d + ½) ÷ mult − flat, both ends in: the upper end is the display at
/// an exact half, which J5 admits. Each roll's percentile rises with the
/// roll, so the least rolls give the least value and the most the most,
/// and the display fixes the value exactly when the two are one.
fn rolled(
    base: &Base,
    shown: &dyn Fn(Defence) -> Option<i128>,
    quality: i128,
    own: &[Local],
) -> Rolled {
    let work = || -> Option<Rolled> {
        let hundred = Ratio::whole(100);
        let one = Ratio::whole(1);
        let half = Ratio::new(1, 2)?;
        let quality = one.plus(Ratio::whole(quality).over(hundred)?)?;
        let mut open: Vec<(PercentileGap, String)> = Vec::new();
        let (mut least, mut most) = (Ratio::whole(0), Ratio::whole(0));
        let mut defences: i128 = 0;
        for (defence, (low, high)) in base.ranges() {
            // every defence the base ranges is displayed: the base was
            // chosen so
            let display = Ratio::whole(shown(defence)?);
            let (mut flat, mut increase) = (Ratio::whole(0), Ratio::whole(0));
            for local in own.iter().filter(|local| local.to.contains(&defence)) {
                match local.does {
                    Does::Add => flat = flat.plus(local.number)?,
                    Does::Increase | Does::Reduce => increase = increase.plus(local.number)?,
                    Does::DropQuality => {}
                }
            }
            let mult = one.plus(increase.over(hundred)?)?.times(quality)?;
            if !mult.positive() {
                // the lines take the defence to nothing or below, and
                // every roll displays the same: the display does not fix
                // the value
                open.push((
                    PercentileGap::SeveralValues,
                    format!(
                        "the item's lines take `{}` to nothing, whatever its roll",
                        defence.property()
                    ),
                ));
                continue;
            }
            let from = display.minus(half)?.over(mult)?.minus(flat)?.ceil();
            let to = display.plus(half)?.over(mult)?.minus(flat)?.floor();
            let rolls = (from <= to).then_some((from, to));
            let Some((from, to)) = rolls else {
                open.push((
                    PercentileGap::NoRoll,
                    format!(
                        "no whole number is a roll that displays `{}` {}",
                        defence.property(),
                        display.floor()
                    ),
                ));
                continue;
            };
            if low == high {
                open.push((
                    PercentileGap::MinimumIsMaximum,
                    format!(
                        "the base's minimum `{}` is its maximum, {low}: a roll has no place in such a range",
                        defence.property()
                    ),
                ));
                continue;
            }
            let (low, width) = (i128::from(low), i128::from(high) - i128::from(low));
            let place = |roll: i128| -> Option<Ratio> {
                Ratio::new(roll.checked_sub(low)?.checked_mul(100)?, width)
            };
            least = least.plus(place(from)?)?;
            most = most.plus(place(to)?)?;
            defences += 1;
        }
        if !open.is_empty() {
            return Some(Rolled::Open(open));
        }
        let count = Ratio::whole(defences);
        let (least, most) = (least.over(count)?.half_up()?, most.over(count)?.half_up()?);
        Some(if least == most {
            Rolled::Value(least)
        } else {
            Rolled::Open(vec![(
                PercentileGap::SeveralValues,
                format!(
                    "more than one roll gives what is displayed, and they give values from {least} to {most}"
                ),
            )])
        })
    };
    work().unwrap_or(Rolled::TooLarge)
}

// ---- the vocabulary -----------------------------------------------------------------------------------

/// The computed values a vocabulary narrowing matches by name or by
/// their own definition ([`OWN`]), never by the rule every total's
/// definition prints — none when it narrows by nothing (the module doc)
/// — each with the term that selects the items carrying it.
pub(crate) fn matching(
    narrow: Option<&(Op, String)>,
) -> Result<Vec<(String, Named, Node)>, LanguageError> {
    let Some((op, text)) = narrow else {
        return Ok(Vec::new());
    };
    let test = crate::bind::text_test("line", *op, &Value::Text(text.clone()))?;
    let mut out = Vec::new();
    for (entry, own) in DESCRIBED.iter().zip(OWN.iter()) {
        if !(test.holds(&entry.name) || test.holds(own)) {
            continue;
        }
        let name = entry.name.trim_start_matches("pseudo.");
        let Some(named) = lookup(name)? else {
            continue;
        };
        out.push((entry.name.clone(), named, Node::Has(entry.name.clone())));
    }
    Ok(out)
}

/// Whether the item carries the computed value, as `has:` of it asks.
pub(crate) fn carried(named: Named, held: ItemRef<'_>) -> bool {
    present(named, held, &mut Readings::afresh()) == Outcome::Matched
}

/// A displayed number the search reads, or none.
fn number(text: &str) -> Option<Exact> {
    let text = text.trim();
    if !exact::reads(text) {
        return None;
    }
    text.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .map(Exact::of)
}

/// A displayed range, `59-88`, or one number standing for both ends; the
/// dash is the range's, since a displayed damage is never negative.
fn range(text: &str) -> Option<(Exact, Exact)> {
    let text = text.trim();
    let (low, high) = text.split_once('-').unwrap_or((text, text));
    Some((number(low)?, number(high)?))
}

// ---- the help -----------------------------------------------------------------------------------------

static DESCRIBED: LazyLock<Vec<Entry>> = LazyLock::new(|| {
    let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
    let mut out: Vec<Entry> = Vec::new();
    if let Ok(table) = totals::table() {
        for total in table.totals() {
            let name = format!("pseudo.{}", total.name);
            let examples = if total.ranged {
                vec![
                    leak(format!("{name}>=30")),
                    leak(format!("{name}.low>=10 {name}.high<=60")),
                    leak(format!("-has:{name}")),
                    leak(format!("undecided({name})")),
                ]
            } else {
                vec![
                    leak(format!("{name}>=60")),
                    leak(format!("-has:{name}")),
                    leak(format!("undecided({name})")),
                ]
            };
            out.push(Entry {
                name,
                kind: if total.ranged {
                    "ranged total"
                } else {
                    "total"
                },
                what: total.definition(),
                values: Vec::new(),
                examples,
            });
        }
        // a reading is a derived field (C101), defined by the table
        for reading in table.readings() {
            let name = format!("pseudo.{}", reading.name);
            let bound = match reading.kind {
                ReadingKind::Count => 3,
                ReadingKind::Least => 10,
            };
            out.push(Entry {
                examples: vec![
                    leak(format!("{name}>={bound}")),
                    leak(format!("-has:{name}")),
                    leak(format!("undecided({name})")),
                ],
                name,
                kind: "derived",
                what: reading.definition(),
                values: Vec::new(),
            });
        }
    }
    for derived in Derived::ALL {
        let name = format!("pseudo.{}", derived.name());
        out.push(Entry {
            examples: vec![
                leak(format!("{name}>={}", derived.example())),
                leak(format!("-has:{name}")),
                leak(format!("undecided({name})")),
            ],
            name,
            kind: "derived",
            what: derived.definition(),
            values: Vec::new(),
        });
    }
    out
});

/// What a narrowing is matched against of each computed value, in
/// [`DESCRIBED`]'s order: its definition as printed — but a total's own
/// (`Total::own_definition`), without the rule the table states of every
/// total (J29), which names no total and would list every one under a
/// word of it (T5: a narrowing lists those it matches).
/// A derived field's is its own too (`Derived::own_definition`): the
/// percentile's without the bookkeeping its definition prints.
static OWN: LazyLock<Vec<String>> = LazyLock::new(|| {
    let totals = totals::table().ok();
    DESCRIBED
        .iter()
        .map(|entry| {
            let name = entry.name.trim_start_matches("pseudo.");
            if let Some(derived) = Derived::ALL.into_iter().find(|d| d.name() == name) {
                return derived.own_definition();
            }
            totals
                .and_then(|table| table.get(name))
                .map_or_else(|| entry.what.clone(), Total::own_definition)
        })
        .collect()
});

/// The computed values as `--describe` lists them (C97): every total with
/// its definition, the readings of them, then the derived fields.
pub(crate) fn described() -> Vec<Entry> {
    DESCRIBED.clone()
}

/// What `--describe` says of the totals table as a whole: its version and
/// source (C106's clause (c)), or why it does not load.
pub(crate) fn provenance() -> String {
    match totals::table() {
        Ok(table) => table.provenance(),
        Err(e) => format!("the totals table this build ships does not load: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Derived, Named, Valued};
    use crate::class::Classed;
    use crate::corpus::Lone;
    use crate::derive::{Facts, derive};
    use crate::readings::Readings;
    use crate::totals::TotalsTable;

    /// The value, each line read afresh.
    fn value(named: Named, slot: Option<&str>, held: crate::corpus::ItemRef<'_>) -> Valued {
        super::value(named, slot, held, &mut Readings::afresh())
    }

    fn held(realm: &str, body: &str) -> Lone {
        let facts = Facts {
            id: "i".to_string(),
            realm: realm.to_string(),
            league: Some("Standard".to_string()),
            location_kind: "stash".to_string(),
            location_id: "t".to_string(),
            container: None,
            socketed_in: None,
            first_seen: 0,
            first_seen_age: None,
            last_seen: 0,
            last_seen_age: None,
            removed_at: None,
            removed_at_age: None,
        };
        crate::corpus::tests::lone_of(
            derive(facts, body),
            Classed::BaseUnread,
            crate::price::Priced::None {
                kind: "none".to_string(),
                why: String::new(),
            },
        )
    }

    fn table(totals: &str) -> &'static TotalsTable {
        let text = format!(
            "version = 6\nrealms = [\"pc\"]\nsource = \"s\"\ngenerated_by = \"t\"\nleaves_out = []\nleaves_out_rule = \"\"\n{totals}"
        );
        Box::leak(Box::new(TotalsTable::parse(&text).unwrap()))
    }

    fn named(table: &'static TotalsTable, name: &str) -> Named {
        Named::Total {
            table,
            total: table.get(name).unwrap(),
        }
    }

    fn f64_of(valued: Valued) -> Option<f64> {
        match valued {
            Valued::Value(n) | Valued::Incomplete(Some(n)) => Some(n.as_f64()),
            _ => None,
        }
    }

    /// The site's own answer, `+94.5 total maximum Life` over `+90` life
    /// and `+9` Strength (the fetch capture q4): a half
    /// weight, and a total never rounded.
    #[test]
    fn a_half_weight_is_exact_and_a_total_is_never_rounded() {
        let t = table(
            "[[total]]\nname = \"total_life\"\nrows = [\n  { template = \"# to maximum Life\", slot = \"arg1\", weight = 1 },\n  { template = \"# to Strength\", slot = \"arg1\", weight = 0.5 },\n]\n",
        );
        let plate = held(
            "pc",
            r#"{"explicitMods": ["+9 to Strength", "+90 to maximum Life"]}"#,
        );
        assert_eq!(
            value(named(t, "total_life"), None, plate.item()),
            Valued::Value(crate::exact::Exact::of(94.5))
        );
        // a total of nothing is lacked, no line a row names or lines that
        // cancel; a realm the table does not cover has no total, never zero
        let bare = held("pc", r#"{"explicitMods": ["+20 to maximum Mana"]}"#);
        assert_eq!(
            value(named(t, "total_life"), None, bare.item()),
            Valued::Lacked
        );
        let cancels = held(
            "pc",
            r#"{"implicitMods": ["+30 to maximum Life"], "explicitMods": ["-30 to maximum Life"]}"#,
        );
        assert_eq!(
            value(named(t, "total_life"), None, cancels.item()),
            Valued::Lacked
        );
        let poe2 = held("poe2", r#"{"explicitMods": ["+90 to maximum Life"]}"#);
        assert_eq!(
            value(named(t, "total_life"), None, poe2.item()),
            Valued::Incomplete(None)
        );
        assert_eq!(
            super::unread_of(named(t, "total_life"), poe2.item())[0].problem,
            "no totals table for realm poe2 (totals v6 covers pc)"
        );
        // a contributor unread: a subtotal, marked incomplete
        let open = held(
            "pc",
            r#"{"implicitMods": "no", "explicitMods": ["+90 to maximum Life"]}"#,
        );
        assert_eq!(
            value(named(t, "total_life"), None, open.item()),
            Valued::Incomplete(Some(crate::exact::Exact::of(90.0)))
        );
        assert_eq!(
            super::unread_of(named(t, "total_life"), open.item())[0].problem,
            "`implicitMods` is a string, not an array"
        );
    }

    /// A reading's reasons are those of the totals that leave it open,
    /// each part once, and none where it is decided with a total open
    /// beside it — which no answer asks for, a reason being given of an
    /// undecided term alone.
    #[test]
    fn a_reading_gives_reasons_only_where_it_is_open() {
        let t = table(
            "[[total]]\nname = \"fire\"\nrows = [\n  { template = \"#% to Fire Resistance\", slot = \"arg1\", weight = 1 },\n]\n[[total]]\nname = \"cold\"\nrows = [\n  { template = \"#% to Cold Resistance\", slot = \"arg1\", weight = 1 },\n]\n[[reading]]\nname = \"both\"\nkind = \"least\"\nof = [\"fire\", \"cold\"]\n[[reading]]\nname = \"either\"\nkind = \"count\"\nof = [\"fire\", \"cold\"]\n",
        );
        let reading = |name: &str| Named::Reading {
            table: t,
            reading: t.reading(name).unwrap(),
        };
        // fire open, cold nothing: no least, and one resistance or none
        let open = held(
            "pc",
            r#"{"explicitMods": ["+10000000000% to Fire Resistance"]}"#,
        );
        assert_eq!(value(reading("both"), None, open.item()), Valued::Lacked);
        assert!(super::unread_of(reading("both"), open.item()).is_empty());
        assert_eq!(
            value(reading("either"), None, open.item()),
            Valued::Incomplete(None)
        );
        let why = super::unread_of(reading("either"), open.item());
        assert_eq!(why.len(), 1);
        assert!(why[0].problem.contains("a number with more digits"));
        // both open by one unread array: one reason, not one a total
        let unread = held("pc", r#"{"explicitMods": "no"}"#);
        assert_eq!(
            value(reading("both"), None, unread.item()),
            Valued::Incomplete(None)
        );
        assert_eq!(super::unread_of(reading("both"), unread.item()).len(), 1);
        let poe2 = held("poe2", r#"{"explicitMods": ["+9% to Fire Resistance"]}"#);
        for name in ["both", "either"] {
            assert_eq!(
                value(reading(name), None, poe2.item()),
                Valued::Incomplete(None)
            );
            assert_eq!(
                super::unread_of(reading(name), poe2.item())[0].problem,
                "no totals table for realm poe2 (totals v6 covers pc)"
            );
        }
    }

    /// A ranged total sums low with low and high with high, and takes
    /// low, high and avg; a row without a slot counts occurrences.
    #[test]
    fn a_ranged_total_and_a_counting_row() {
        let t = table(
            "[[total]]\nname = \"cold\"\nranged = true\nrows = [\n  { template = \"Adds # to # Cold Damage\", weight = 1 },\n  { template = \"Adds # to # Cold Damage to Attacks\", weight = 2 },\n]\n[[total]]\nname = \"sockets\"\nrows = [\n  { template = \"Has # Abyssal Sockets\", weight = 1 },\n  { template = \"# to maximum Life\", weight = 3 },\n]\n",
        );
        let item = held(
            "pc",
            r#"{"implicitMods": ["Adds 1 to 4 Cold Damage"], "explicitMods": ["Adds 10 to 20 Cold Damage to Attacks", "Has 2 Abyssal Sockets", "+90 to maximum Life", "+5 to maximum Life"]}"#,
        );
        let cold = named(t, "cold");
        assert_eq!(f64_of(value(cold, Some("low"), item.item())), Some(21.0));
        assert_eq!(f64_of(value(cold, Some("high"), item.item())), Some(44.0));
        assert_eq!(f64_of(value(cold, Some("avg"), item.item())), Some(32.5));
        assert_eq!(
            f64_of(value(named(t, "sockets"), None, item.item())),
            Some(7.0)
        );
    }

    /// C101: dps and pdps as the properties display them; an item lacking
    /// the property lacks the field, one whose property is no number is
    /// undecided with that reason.
    #[test]
    fn dps_and_pdps_read_the_displayed_properties() {
        let sword = held(
            "pc",
            r#"{"properties": [
                {"name": "One Handed Sword", "values": [], "displayMode": 0},
                {"name": "Physical Damage", "values": [["59-88", 1]], "displayMode": 0, "type": 9},
                {"name": "Elemental Damage", "values": [["38-71", 4], ["57-108", 5]], "displayMode": 0, "type": 10},
                {"name": "Chaos Damage", "values": [["10-20", 7]], "displayMode": 0, "type": 11},
                {"name": "Attacks per Second", "values": [["1.25", 0]], "displayMode": 0, "type": 13}]}"#,
        );
        // 73.5 × 1.25; (73.5 + 54.5 + 82.5 + 15) × 1.25
        assert_eq!(
            f64_of(value(Named::Derived(Derived::Pdps), None, sword.item())),
            Some(91.875)
        );
        assert_eq!(
            f64_of(value(Named::Derived(Derived::Dps), None, sword.item())),
            Some(281.875)
        );
        let shown: Vec<String> = super::evidence(Named::Derived(Derived::Dps), sword.item())
            .into_iter()
            .map(|e| match e {
                crate::eval::Evidence::Shown { text, .. } => text,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            shown,
            [
                "Physical Damage: 59-88",
                "Elemental Damage: 38-71, 57-108",
                "Chaos Damage: 10-20",
                "Attacks per Second: 1.25"
            ]
        );
        let ring = held("pc", r#"{"explicitMods": ["+90 to maximum Life"]}"#);
        assert_eq!(
            value(Named::Derived(Derived::Dps), None, ring.item()),
            Valued::Lacked
        );
        let wand = held(
            "pc",
            r#"{"properties": [
                {"name": "Attacks per Second", "values": [["1.4", 0]], "displayMode": 0},
                {"name": "Elemental Damage", "values": [["38-71", 4]], "displayMode": 0}]}"#,
        );
        assert_eq!(
            value(Named::Derived(Derived::Pdps), None, wand.item()),
            Valued::Lacked
        );
        assert_eq!(
            f64_of(value(Named::Derived(Derived::Dps), None, wand.item())),
            Some(76.3)
        );
        // a number the game never displays, and a product the units cannot
        // hold, are unread to the field — never a panic, never a rounding
        // (`1e34` would overflow, 0.000025 would read 0.00003)
        for (aps, phys, problem) in [
            (
                "1e34",
                "1",
                "`Attacks per Second` is `1e34`: no number the search reads",
            ),
            (
                "0.25",
                "0.0001",
                "`Attacks per Second` is `0.25`: times the damage's mean 0.0001, a product of more decimals than the search reads",
            ),
        ] {
            let odd = held(
                "pc",
                &format!(
                    r#"{{"properties": [
                        {{"name": "Attacks per Second", "values": [["{aps}", 0]], "displayMode": 0}},
                        {{"name": "Physical Damage", "values": [["{phys}", 1]], "displayMode": 0}}]}}"#
                ),
            );
            assert_eq!(
                value(Named::Derived(Derived::Pdps), None, odd.item()),
                Valued::Incomplete(None)
            );
            assert_eq!(
                super::unread_of(Named::Derived(Derived::Pdps), odd.item())[0].problem,
                problem
            );
        }
        // an unread element leaves a field open only when it may be one
        // the field reads
        let quality = held(
            "pc",
            r#"{"properties": [
                {"name": "Quality", "values": 7, "displayMode": 0},
                {"name": "Elemental Damage", "values": "no", "displayMode": 0},
                {"name": "Attacks per Second", "values": [["2", 0]], "displayMode": 0},
                {"name": "Physical Damage", "values": [["10-20", 1]], "displayMode": 0}]}"#,
        );
        assert_eq!(
            f64_of(value(Named::Derived(Derived::Pdps), None, quality.item())),
            Some(30.0)
        );
        assert_eq!(
            value(Named::Derived(Derived::Dps), None, quality.item()),
            Valued::Incomplete(None)
        );
        let nameless = held(
            "pc",
            r#"{"properties": [7,
                {"name": "Attacks per Second", "values": [["2", 0]], "displayMode": 0},
                {"name": "Physical Damage", "values": [["10-20", 1]], "displayMode": 0}]}"#,
        );
        assert_eq!(
            value(Named::Derived(Derived::Pdps), None, nameless.item()),
            Valued::Incomplete(None)
        );
        let odd = held(
            "pc",
            r#"{"properties": [
                {"name": "Attacks per Second", "values": [["fast", 0]], "displayMode": 0},
                {"name": "Physical Damage", "values": [["59-88", 1]], "displayMode": 0}]}"#,
        );
        assert_eq!(
            value(Named::Derived(Derived::Pdps), None, odd.item()),
            Valued::Incomplete(None)
        );
        assert_eq!(
            super::unread_of(Named::Derived(Derived::Pdps), odd.item())[0].problem,
            "`Attacks per Second` is `fast`: no number the search reads"
        );
        let unread = held("pc", r#"{"properties": 7}"#);
        assert_eq!(
            value(Named::Derived(Derived::Dps), None, unread.item()),
            Valued::Incomplete(None)
        );
        assert_eq!(
            super::unread_of(Named::Derived(Derived::Dps), unread.item())[0].problem,
            "`properties` is a number, not an array"
        );
    }
}
