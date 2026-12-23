//! Evaluation (C92, C93): one bound term asked of one held item, and the
//! tree composed over the answers.
//!
//! The rules that decide an answer are this doc's (C92 — slots, the sort
//! scalar, the together count; C93 — composition and witnesses; C95 — a
//! sum's status, whose table is `pseudo.rs`'s).
//!
//! # Rulings held here
//!
//! - **C93** (composition): `true or undecided` is true; `false and
//!   undecided` is false; `not undecided` is undecided; at-least-N-of with
//!   `t` true and `u` undecided children has the count interval `[t, t+u]`:
//!   true when wholly inside the bound, false when disjoint, otherwise
//!   undecided, an omitted upper bound unbounded (`truth`, below). The four
//!   counts are taken per atomic term before outer composition, over the
//!   fixed item scope, before any limit, with no short-circuit omission;
//!   root matches and root undecided are separate answer counts
//!   (`answer.rs`).
//! - **C93** (`undecided(x)`): `x` a thing or a term, is true when its
//!   value or its truth cannot be established. Always decided itself;
//!   known absence does not satisfy it. A reason says why and what might
//!   help — *a refresh will not help, a reference update may*; *a refresh
//!   may help* — and these are hints, never guarantees.
//! - **C92** (the together count): a diagnostic beside C93's counts,
//!   never a fifth bucket: for a lower bound on a one-slot line selector,
//!   an item counts once when no occurrence meets the bound and the
//!   complete sum of its occurrences does — 20 + 75 counts for ≥ 90, 95 + 5
//!   does not; an unreadable possible contributor cannot establish it, nor
//!   does an item none of whose occurrences counts; upper bounds, equality
//!   and compound terms are not applicable, never zero (`group.rs`, the
//!   together bound).
//!
//! # As built
//!
//! - **An atomic term has four outcomes**: matched, failed (the item has
//!   the thing and the comparison is false), lacked (known absence), and
//!   undecided. The tree sees three values: failed and lacked are both
//!   false.
//! - **A readable hit is a witness; absence needs everything readable
//!   that could have held the thing — and nothing else.** A term is
//!   undecided only when it found no witness *and* the evidence it needs
//!   is unread: for a field, its own key or the body; for an item's flag,
//!   its key, and `influences` for the flags that live there; for a
//!   phrase, what holds a displayed string; for a line's group, the body,
//!   a source of lines the group admits, `hybrid` when it admits that
//!   source, and — where the group asks a flag — an occurrence whose own
//!   flags are unread. Which sources a group admits, what it selects and
//!   what it says of one occurrence are the group's own (`group.rs`), read
//!   here and never worked out again.
//! - **A line's group is three-valued on each occurrence** (`group.rs`). A
//!   sum over occurrences that may or may
//!   not be selected is incomplete, and they establish no together count —
//!   where they name the slot: one that does not cannot contribute
//!   whichever way its flag falls, and leaves nothing open.
//! - **A slot's number is what the group named** (`group::Asked::parts`):
//!   a row's, where a quoted template names a row of a mod displayed over
//!   several, so a sum, a largest and the together count add and compare
//!   the number the comparison read, and a number unread in another row
//!   leaves none of them open (rule 8 of the crate). An occurrence has a
//!   number for each place an alternative that holds reads — two, where
//!   two templates under an or name two rows of one mod; one, where a
//!   row's number is read by the row and by the mod in order — and a sum
//!   adds each.
//! - **A value is open exactly when it would sort as incomplete**:
//!   `undecided(sum( … ))`, `undecided(line(P).<slot>)` and `--sort` ask
//!   one function.
//! - **The class is the table's** (`class.rs`): what it gave is the item's
//!   one value of `class`, and what stopped it is one reason beside the
//!   deriver's unread parts — shown, tallied and hinted as they are, its
//!   hint the table's. A base the table lists under several classes keeps
//!   them, and `class:X` on it is undecided only where a candidate
//!   satisfies `X`, failed otherwise: the class is
//!   not established, but the term's truth is. `reqlevel` is the
//!   deriver's number.
//! - **A category term asks the ids it picked** (`category.rs`): matched
//!   where one holds, undecided where none holds and one is open, lacked
//!   where the item has no category at all, failed otherwise; its
//!   reasons are those of the ids it picked. `has:category` is an id
//!   holding, and `undecided(category)` no id holding with one open — so
//!   an item listed under an id has a category whatever stays open beside
//!   it, the one field whose `undecided( … )` is not "something it reads
//!   was unread". A row shows the ids a count lists the item under.
//! - **Outcomes are computed for every term on every item, and nothing
//!   else is**: what a row shows ([`evidence`]) is worked out only for the
//!   items an answer prints, and why an item is undecided at the root
//!   ([`distinct_reasons`]) only for the undecided ones, folded to one
//!   entry per kind of reason (V8). An `undecided( … )` that matched shows
//!   the reasons of what it asked about ([`why`]), so an undecided count's
//!   route returns its members with why.
//! - **An item's outcomes are made in one place** ([`asked`]): every term
//!   in the order it was bound, for an answer's counts and for `show
//!   --against` alike. What `--against` shows of a term ([`against`]) is
//!   what a row shows of it where it matched ([`evidence`]), why where it
//!   is undecided ([`why`]), and where it failed what the item has that
//!   failed — the occurrences a line's group selected, the value a
//!   comparison read — bounded as a row is; a term lacked shows nothing.
//! - **A sum** adds the named slot — as decimals, exactly and the same in
//!   any order (`exact.rs`) — over the occurrences that satisfy its
//!   group; an occurrence that names no such slot adds nothing; a sum of
//!   nothing is zero; with a possible contributor unread it is an
//!   incomplete subtotal, and a comparison on it is undecided whatever
//!   the subtotal already reaches.
//! - **A sum of several values** (C215; [`weighed`]) adds each term's own
//!   value as that term's sort scalar reads it — a line's sum, a field, a
//!   computed value, a sum inside it first — under its weight, exactly in
//!   units: a term the item lacks adds nothing, so the sum is lacked only
//!   where every term is, and incomplete, at what was read, where one is.
//!   A weighed sum is a number a query reads (`exact::query_reads`, ten
//!   whole digits) or the item is undecided: a product the units cannot
//!   hold, or a product or a sum past ten whole digits, leaves it so with
//!   a reason of its own (`Part::Weight`), never a rounded number, and so
//!   a float compares what is decided as `exact.rs`'s doc says. Its
//!   comparison is decided from that scalar (`Atom::Scalar`), so its four
//!   outcomes, a sort, a row's value and `--sum` are one judgement; a row
//!   names it by its own text, then shows each term's value and what it
//!   read, an occurrence an earlier term showed once.
//! - **The sort scalar** of `line(P).<slot>` is the largest value of the
//!   slot over the occurrences that satisfy `P`, in either direction; an
//!   item with none has no scalar and sorts last either way. So does one
//!   whose largest is not established — a source `P` admits is unread, or
//!   an occurrence `P` may select holds a larger number — with what was
//!   readable shown and its status beside it, as an incomplete sum is.
//! - **A socket count** (`sockets.rs`; C101) is an interval of what was
//!   read: a comparison on it is decided where the whole interval agrees
//!   and undecided otherwise, so a socket whose colour could not be read
//!   leaves `sockets.red>=2` open only where it could turn it; the value
//!   is established when the interval is one number, which is when it
//!   sorts as a value and its probe is false. `linked( … )` is asked of
//!   each link group the item may have, three-valued (`group::Linked`):
//!   a group that holds is a witness; none known and none possible is
//!   lacked; a group known and none holding is failed.
//! - **A computed value** (`pseudo.rs`; C94, C101) is asked as a sum is:
//!   complete, its comparison is decided; an incomplete subtotal, or a
//!   total with no definition for the realm, is undecided; a derived
//!   field whose input the item lacks is lacked. What a comparison and
//!   `has:` make of one is `pseudo.rs`'s, a count of totals left open
//!   among it. Its sort scalar and its
//!   reasons are the same functions', and a total's arithmetic is this
//!   module's own sum over each row's group.
//! - **The price** (`price.rs`; C81, C100) is read as the listing state
//!   answered it: `has:priced` is a witness where the effective statement
//!   carries a price, known absence where it resolved to none, no price
//!   or skip, and undecided — with the listing state's own reason — where
//!   a statement that could decide is not known; `price.amount`,
//!   `price.currency` and `price.lot` are that price's parts, lacked with
//!   it, and open with it. A price term shows the price as printed, the
//!   side that decided and the target it came from.

use std::borrow::Cow;

use acquisition_plan::listing::Visibility;
use serde::Serialize;

use crate::bind::{Atom, BProbe, Bound, NumTest, SortKey, Term, Thing, WeighedKey};
use crate::category::Holds;
use crate::corpus::{ItemRef, LineRef, Where};
use crate::derive::{NumberAt, Part, Slot, Unread};
use crate::exact::Exact;
pub(crate) use crate::group::Truth;
use crate::group::{Asked, Group};
use crate::price::TabPublic;
use crate::pseudo::{self, Valued};
use crate::readings::Readings;
use crate::sockets::{self, Counted};
use crate::tree::Number;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Matched,
    Failed,
    Lacked,
    Undecided,
}

impl Outcome {
    pub fn truth(self) -> Truth {
        match self {
            Outcome::Matched => Truth::True,
            Outcome::Failed | Outcome::Lacked => Truth::False,
            Outcome::Undecided => Truth::Undecided,
        }
    }
}

/// Why something could not be established on an item (C93), with a hint
/// of what might resolve it — never a guarantee.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reason {
    /// What was unread: `the body`, `implicit lines`, `` `ilvl` ``.
    pub unread: String,
    pub problem: String,
    pub hint: &'static str,
    /// The part unread: what `words::reason_to_a_player` words it by. No
    /// answer carries it, whose word for it is `unread`.
    #[serde(skip)]
    pub part: Part,
}

/// What may help a product a sum of several values could not hold
/// (`Part::Weight`): the arithmetic is the query's, never the item's.
pub(crate) const WEIGHT_HINT: &str = "a refresh will not help: the query's weights make the number; a smaller weight, or one of fewer decimals, gives one the search holds";

pub(crate) const UNREAD_HINT: &str =
    "a refresh may help; a body GGG really gives this way needs a build that reads it";

/// What a row shows of a term that matched (C100: the lines the query
/// touched, the string a phrase hit, the value compared).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    Line {
        source: String,
        /// The line's flags, absent where it carries none.
        #[serde(skip_serializing_if = "Vec::is_empty")]
        flags: Vec<String>,
        text: String,
    },
    Shown {
        part: String,
        text: String,
    },
    Value {
        name: String,
        value: serde_json::Value,
    },
    /// Why the term an `undecided( … )` asked about is open on this item.
    Undecided {
        path: String,
        term: String,
        #[serde(flatten)]
        reason: Reason,
    },
}

pub(crate) fn number_json(n: f64) -> serde_json::Value {
    match Number::from_f64(n) {
        Number::Int(i) => serde_json::Value::from(i),
        Number::Float(f) => serde_json::Value::from(f),
    }
}

// ---- an item's things ----------------------------------------------------------------

/// The body's key a thing is read from; `None` for place, which is the
/// store's and is never unread.
fn body_key(thing: Thing) -> Option<&'static str> {
    Some(match thing {
        Thing::Name => "name",
        Thing::Typeline => "typeLine",
        Thing::Base => "baseType",
        Thing::Note => "note",
        Thing::Rarity => "rarity",
        Thing::Frame => "frameTypeId",
        Thing::Ilvl => "ilvl",
        Thing::Stack => "stackSize",
        Thing::Text
        | Thing::Class
        | Thing::Category
        | Thing::ReqLevel
        | Thing::Sockets
        | Thing::Links
        | Thing::SocketColour(_)
        | Thing::Price
        | Thing::PriceAmount
        | Thing::PriceCurrency
        | Thing::PriceLot
        | Thing::PriceSide
        | Thing::League
        | Thing::Tab
        | Thing::TabType
        | Thing::TabPublic
        | Thing::TabRemoveOnly
        | Thing::Site
        | Thing::Character
        | Thing::Container
        | Thing::Id
        | Thing::Property(_) => {
            return None;
        }
    })
}

/// Whether a thing is the price or one of its parts (`price.rs`).
fn is_price_thing(thing: Thing) -> bool {
    matches!(
        thing,
        Thing::Price
            | Thing::PriceAmount
            | Thing::PriceCurrency
            | Thing::PriceLot
            | Thing::PriceSide
    )
}

/// Whether a thing is a count over the sockets (`sockets.rs`).
fn is_socket_thing(thing: Thing) -> bool {
    matches!(
        thing,
        Thing::Sockets | Thing::Links | Thing::SocketColour(_)
    )
}

/// A socket count as far as it was read: absent where the item has no
/// such count.
fn counted(held: ItemRef<'_>, thing: Thing) -> Counted {
    let Some(groups) = sockets::groups_of(held.body()) else {
        return Counted::Absent;
    };
    match thing {
        Thing::Sockets => groups.count(),
        Thing::Links => groups.links(),
        Thing::SocketColour(letter) => groups.colour(letter),
        _ => Counted::Absent,
    }
}

fn unread_for(held: ItemRef<'_>, thing: Thing) -> Vec<Cow<'_, Unread>> {
    // a property field's reasons are its reader's, made where it reads
    // (`properties.rs`): one of them may be its own, the property shown
    // as other than its row reads
    if let Thing::Property(field) = thing {
        return match crate::properties::read(field, held.body()) {
            crate::properties::FieldRead::Unread(unread) => unread,
            crate::properties::FieldRead::Value { .. } | crate::properties::FieldRead::Lacked => {
                Vec::new()
            }
        };
    }
    // a stash item's tab is public or not as the listing state reads it:
    // where it says that is not known, undecided by that alone (C117,
    // C93); where no listing state lists a stash item, its price says why
    // where it is open, and that is this field's reason too; a
    // character's item, a removed one and a folder's lack it
    if let Thing::TabPublic = thing {
        return match held.place().tab_public() {
            TabPublic::Listed(
                Visibility::Public
                | Visibility::NotPublic
                | Visibility::NoStash
                | Visibility::Folder,
            )
            | TabPublic::Removed => Vec::new(),
            TabPublic::Listed(Visibility::NotKnown(why)) => vec![Cow::Owned(Unread {
                part: Part::TabPublic,
                problem: format!("{}, so whether it is public is not known", why.words()),
                line: None,
                name: None,
                socket: None,
            })],
            // an item no listing state covers on a character lacks it,
            // as a covered one does
            TabPublic::Uncovered if held.place().kind() == "stash" => held
                .price()
                .unread()
                .map(Cow::Borrowed)
                .into_iter()
                .collect(),
            TabPublic::Uncovered => Vec::new(),
        };
    }
    let unread: Vec<&Unread> = match (thing, body_key(thing)) {
        // a phrase may sit in any displayed string: what holds one leaves
        // it open, and a flag or a stack size holds none
        (Thing::Text, _) => held
            .unread()
            .filter(|u| match &u.part {
                Part::Body | Part::Properties(_) | Part::Lines(_) => true,
                Part::Field(key) => {
                    matches!(
                        key.as_str(),
                        "name" | "typeLine" | "baseType" | "ilvl" | "hybrid"
                    )
                }
                Part::Flags(_)
                | Part::Numbers(_)
                | Part::Sockets
                | Part::SocketGroup
                | Part::SocketColour
                | Part::Class(_)
                | Part::Total(_)
                | Part::Price(_)
                | Part::Site(_)
                | Part::TabType
                | Part::TabPublic
                | Part::Colour
                | Part::Percentile(_)
                | Part::Weight
                | Part::Poe2 => false,
            })
            .collect(),
        // the base, the bestiary line or the body unread leaves the class
        // open; the table's own reason is the class's; the frame's unread
        // is the class's where the frame decides (an invitation's, V2):
        // one maker, `class::unread`
        (Thing::Class, _) => crate::class::unread(held.body(), held.class()).collect(),
        // what leaves an id open is the class's reason or the colour's
        // (`category.rs`)
        (Thing::Category, _) => {
            crate::category::unread(held.body(), held.class(), held.category(), None)
        }
        // the store's read gave a stash tab no type: unread, said where the
        // place was read (`corpus::tab_type_unread`)
        (Thing::TabType, _) => held
            .unread()
            .filter(|u| matches!(u.part, Part::TabType))
            .collect(),
        // the collection, or an element that may be any socket, leaves
        // every count open; a socket's colour only the colour counts, its
        // group only what places sockets in groups (rule 8 of the crate)
        (Thing::Sockets | Thing::Links | Thing::SocketColour(_), _) => held
            .unread()
            .filter(|u| match &u.part {
                Part::Body | Part::Sockets => true,
                Part::SocketColour => matches!(thing, Thing::SocketColour(_)),
                Part::SocketGroup => thing == Thing::Links,
                _ => false,
            })
            .collect(),
        // the price is the listing state's, never the body's: what left it
        // open is its own reason, made once there (`price.rs`); a number of
        // it past the search's rule leaves that part open alone
        (Thing::Price | Thing::PriceCurrency | Thing::PriceSide, _) => {
            held.price().unread().into_iter().collect()
        }
        // what the item search shows is the plan's rule's, joined with the
        // price: what left it open is its own reason, made once there
        // (`price.rs`)
        (Thing::Site, _) => held.site().unread().into_iter().collect(),
        (Thing::PriceAmount, _) => held
            .price()
            .unread()
            .into_iter()
            .chain(held.price().price().and_then(|p| p.amount_unread.as_ref()))
            .collect(),
        (Thing::PriceLot, _) => held
            .price()
            .unread()
            .into_iter()
            .chain(held.price().price().and_then(|p| p.lot_unread.as_ref()))
            .collect(),
        // the deriver says under `reqlevel` when the Level row may have
        // been lost, so a sibling that could not be read leaves it closed
        (Thing::ReqLevel, _) => held
            .unread()
            .filter(|u| match &u.part {
                Part::Body => true,
                Part::Field(key) => key == "reqlevel",
                _ => false,
            })
            .collect(),
        (_, Some(key)) => held
            .unread()
            .filter(|u| match &u.part {
                Part::Body => true,
                Part::Field(field) => field == key,
                _ => false,
            })
            .collect(),
        (_, None) => Vec::new(),
    };
    unread.into_iter().map(Cow::Borrowed).collect()
}

/// The text values a thing has on this item: none when it lacks it, two
/// for an item in a substash (the substash's name and its tab's).
pub(crate) fn texts(held: ItemRef<'_>, thing: Thing) -> Vec<&str> {
    let item = held.body();
    let place = held.place();
    fn one(value: Option<&str>) -> Vec<&str> {
        value.into_iter().collect()
    }
    match thing {
        Thing::Name => one(item.name()),
        Thing::Typeline => one(item.typeline()),
        Thing::Base => one(item.base()),
        Thing::Note => one(item.note()),
        Thing::Rarity => one(item.rarity()),
        Thing::Frame => one(item.frame()),
        Thing::Class => held.class().names(),
        // the ids a count lists the item under (`category.rs`)
        Thing::Category => held.category().listed().to_vec(),
        Thing::League => one(place.league()),
        Thing::Container => one(place.container()),
        Thing::Tab if place.kind() == "stash" => place
            .name()
            .into_iter()
            .chain(place.parent().and_then(|p| p.name))
            .collect(),
        Thing::TabType if place.kind() == "stash" => one(place.tab_type()),
        // GGG's yes or no, as the closed set spells it (C117)
        Thing::TabPublic => match place.tab_public() {
            TabPublic::Listed(Visibility::Public) => vec![yes_no(true)],
            TabPublic::Listed(Visibility::NotPublic) => vec![yes_no(false)],
            TabPublic::Listed(
                Visibility::NoStash | Visibility::Folder | Visibility::NotKnown(_),
            )
            | TabPublic::Removed
            | TabPublic::Uncovered => Vec::new(),
        },
        Thing::TabRemoveOnly => place.remove_only().map(yes_no).into_iter().collect(),
        // the plan's rule's word (C117); a removed item lacks it
        Thing::Site => held.site().word().into_iter().collect(),
        Thing::PriceSide => held.price().price().map(|p| p.side).into_iter().collect(),
        Thing::Character if place.kind() == "character" => one(place.name()),
        Thing::PriceCurrency => held
            .price()
            .price()
            .map(|p| p.currency.as_str())
            .into_iter()
            .collect(),
        Thing::Tab
        | Thing::TabType
        | Thing::Character
        | Thing::Text
        | Thing::Ilvl
        | Thing::ReqLevel
        | Thing::Stack
        | Thing::Sockets
        | Thing::Links
        | Thing::SocketColour(_)
        | Thing::Price
        | Thing::PriceAmount
        | Thing::PriceLot
        | Thing::Id
        | Thing::Property(_) => Vec::new(),
    }
}

/// A yes-or-no fact as `bind::BOOLEANS` spells it.
fn yes_no(fact: bool) -> &'static str {
    if fact { "true" } else { "false" }
}

/// A thing's number, where it is established: a socket count's is its
/// interval's one value (`sockets.rs`).
pub(crate) fn number(held: ItemRef<'_>, thing: Thing) -> Option<f64> {
    match thing {
        Thing::Ilvl => held.body().ilvl().map(|n| n as f64),
        Thing::ReqLevel => held.body().reqlevel().map(|n| n as f64),
        Thing::Stack => held.body().stack().map(|n| n as f64),
        Thing::Sockets | Thing::Links | Thing::SocketColour(_) => {
            counted(held, thing).value().map(|n| n as f64)
        }
        Thing::PriceAmount => held.price().price().and_then(|p| p.amount),
        Thing::PriceLot => held.price().price().and_then(|p| p.lot).map(|n| n as f64),
        Thing::Property(field) => crate::properties::read(field, held.body())
            .value()
            .map(Exact::as_f64),
        _ => None,
    }
}

/// Whether the item has the thing (C93): a socket count is had while the
/// collection is — a count of zero is a count — and `links` while a link
/// group is known.
fn present(held: ItemRef<'_>, thing: Thing) -> bool {
    match thing {
        Thing::Sockets | Thing::SocketColour(_) => held.body().has_sockets(),
        Thing::Links => sockets::groups_of(held.body()).is_some_and(|g| g.has_group()),
        Thing::Price => held.price().price().is_some(),
        _ => number(held, thing).is_some() || !texts(held, thing).is_empty(),
    }
}

/// Whether the thing's value is not established on the item, as
/// `undecided( … )` asks and the sort marks incomplete: evidence it needs
/// unread — for a socket count, exactly when its interval is more than
/// one number or its collection could not be read (`sockets.rs`).
fn open(held: ItemRef<'_>, thing: Thing) -> bool {
    if is_socket_thing(thing) {
        // a socket whose group is unread need not leave `links` open: alone
        // it is a group of one (`sockets.rs`)
        return match counted(held, thing) {
            Counted::Range { low, high } => low != high,
            Counted::Absent => !unread_for(held, thing).is_empty(),
        };
    }
    // a category is not established where no id holds and one is open: an
    // item listed under an id has one, whatever stays open beside it
    // (`category.rs`; J15, J21)
    if thing == Thing::Category {
        return held.category().undecided();
    }
    !unread_for(held, thing).is_empty()
}

/// What a count's bucket reads of a thing on an item: lacked, open, or
/// had, with its number or its first text where it has one.
pub(crate) enum Bucketed<'a> {
    Lacked,
    /// `has:` of it is undecided, or it is had and `undecided( … )` of it
    /// holds: its value is not established.
    Open,
    Number(f64),
    Text(&'a str),
    /// Had, with no number and no text: a price's own presence.
    Bare,
}

/// [`Bucketed`] of `thing` on the item, in one evaluation: the outcome of
/// `has:` of it, and where it is had, whether `undecided( … )` of it
/// holds, as the two terms answer each ([`outcome`]).
pub(crate) fn bucketed(held: ItemRef<'_>, thing: Thing) -> Bucketed<'_> {
    let number = number(held, thing);
    let text = match (number, thing, held.class()) {
        (Some(_), ..) => None,
        // the class read where it lies, not listed
        (None, Thing::Class, crate::class::Classed::Is(name)) => Some(name.as_str()),
        (None, Thing::Class, crate::class::Classed::All(names)) => {
            names.first().map(String::as_str)
        }
        (None, ..) => texts(held, thing).first().copied(),
    };
    let had = match thing {
        Thing::Sockets | Thing::SocketColour(_) | Thing::Links | Thing::Price => {
            present(held, thing)
        }
        _ => number.is_some() || text.is_some(),
    };
    if !had {
        return match unread_for(held, thing).is_empty() {
            true => Bucketed::Lacked,
            false => Bucketed::Open,
        };
    }
    if open(held, thing) {
        return Bucketed::Open;
    }
    match (number, text) {
        (Some(n), _) => Bucketed::Number(n),
        (None, Some(text)) => Bucketed::Text(text),
        (None, None) => Bucketed::Bare,
    }
}

/// What leaves a `linked( … )` open: the collection, a socket's group,
/// and a socket's colour where the group asks a colour.
fn unread_links<'a>(held: ItemRef<'a>, linked: &crate::group::Linked) -> Vec<&'a Unread> {
    held.unread()
        .filter(|u| match &u.part {
            Part::Body | Part::Sockets | Part::SocketGroup => true,
            Part::SocketColour => linked.asks_colour(),
            _ => false,
        })
        .collect()
}

fn shown_part(shown: Where<'_>) -> String {
    match shown {
        Where::Name => "name".to_string(),
        Where::Typeline => "typeline".to_string(),
        Where::Base => "base".to_string(),
        Where::Property(p) => p.array().to_string(),
        Where::ItemLevel => "item level".to_string(),
        Where::Requires => "requirements".to_string(),
        Where::Line(line) => format!("{} line", line.source()),
    }
}

// ---- a line's group ---------------------------------------------------------------------

/// What stops this group claiming an absence on this item: the body, a
/// source of lines the group admits, and `hybrid` — a vaal gem's base
/// skill, whose lines are the source `hybrid` — when it admits that.
fn unread_lines<'a>(held: ItemRef<'a>, group: &Group) -> Vec<&'a Unread> {
    held.unread()
        .filter(|u| leaves_lines_unread(u, group))
        .collect()
}

/// Whether `unread` is one [`unread_lines`] lists.
fn leaves_lines_unread(unread: &Unread, group: &Group) -> bool {
    match &unread.part {
        Part::Body => true,
        Part::Lines(source) => group.admits(source),
        Part::Field(key) => key == "hybrid" && group.admits("hybrid"),
        // a line's flags and numbers: the occurrence itself says so
        // (`Asked::of`)
        Part::Flags(_)
        | Part::Numbers(_)
        | Part::Properties(_)
        | Part::Sockets
        | Part::SocketGroup
        | Part::SocketColour
        | Part::Class(_)
        | Part::Total(_)
        | Part::Price(_)
        | Part::Site(_)
        | Part::TabType
        | Part::TabPublic
        | Part::Colour
        | Part::Percentile(_)
        | Part::Weight
        | Part::Poe2 => false,
    }
}

fn satisfying<'a>(held: ItemRef<'a>, asked: &'a Asked) -> impl Iterator<Item = LineRef<'a>> {
    held.body().lines().filter(move |l| asked.holds(*l))
}

/// What a slot is on the occurrences weighed, under what is asked
/// (`group::Asked::parts`), each occurrence weighed once.
#[derive(Default)]
struct Read {
    /// The slot's number at each place an alternative that holds reads,
    /// a place once: the mod's first number and its first row's first are
    /// one number, however many alternatives read it.
    added: Vec<f64>,
    /// The slot at each place that leaves its contribution open: a place
    /// an alternative that holds reads, whose number could not be read;
    /// and one read by an alternative that may or may not hold, and by
    /// none that does — a number added already is added no more. A part
    /// that does not name the slot cannot contribute whichever way its
    /// flag falls, so it leaves no sum, no largest and no together count
    /// open (C93's known absence).
    open: Vec<Slot>,
}

impl Read {
    fn of(&mut self, asked: &Asked, slot: &str, line: LineRef<'_>) {
        let parts = asked.parts(line);
        // what each part reads, where it names the slot: the number, and
        // its place where it has one — a number that is either of two
        // rows' has none, and is known to be no number read elsewhere
        let read = |held: Truth| {
            parts
                .iter()
                .filter(move |(truth, _)| *truth == held)
                .map(|(_, numbers)| (numbers.slot(slot), numbers.place(slot)))
                .filter(|(named, _)| *named != Slot::Absent)
        };
        let mut holds: Vec<NumberAt> = Vec::new();
        for (named, place) in read(Truth::True) {
            if place.is_some_and(|place| holds.contains(&place)) {
                continue;
            }
            holds.extend(place);
            match named {
                Slot::Is(n) => self.added.push(n),
                Slot::Unread | Slot::Absent => self.open.push(named),
            }
        }
        let mut may: Vec<NumberAt> = Vec::new();
        for (named, place) in read(Truth::Undecided) {
            if place.is_some_and(|place| holds.contains(&place) || may.contains(&place)) {
                continue;
            }
            may.extend(place);
            self.open.push(named);
        }
    }

    fn line(asked: &Asked, slot: &str, line: LineRef<'_>) -> Read {
        let mut read = Read::default();
        read.of(asked, slot, line);
        read
    }

    fn item(held: ItemRef<'_>, asked: &Asked, slot: &str) -> Read {
        let mut read = Read::default();
        for line in held.body().lines() {
            read.of(asked, slot, line);
        }
        read
    }
}

fn leaves_the_slot_open(asked: &Asked, slot: &str, line: LineRef<'_>) -> bool {
    !Read::line(asked, slot, line).open.is_empty()
}

/// A sum, in units, and whether every possible contributor was readable.
pub(crate) fn sum(held: ItemRef<'_>, group: &Group, slot: &str) -> (Exact, bool) {
    held.body()
        .lines()
        .map(|line| Added::of_line(group, Some(slot), line))
        .fold(Added::default(), Added::with)
        .of(sources_read(held, group))
}

/// Whether every source of lines the group admits was read on the item:
/// what a sum and a count of it are complete beside.
pub(crate) fn sources_read(held: ItemRef<'_>, group: &Group) -> bool {
    !held.unread().any(|u| leaves_lines_unread(u, group))
}

/// What occurrences add to a sum of a group's slot, or to its count: the
/// sum in units — a count's a unit for each occurrence that satisfies the
/// group — and whether one leaves it open. What one line adds is the
/// line's alone, so a sum over an item is its lines' added, in any order
/// (`exact.rs`), and a total finds each line's once an ask
/// (`pseudo::line_in_total`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Added {
    units: Exact,
    open: bool,
    /// Whether an occurrence added a number: a sum of none reaches no
    /// bound ([`together`]).
    read: bool,
}

impl Added {
    /// What `line` adds to the sum of `slot` over the occurrences that
    /// satisfy the group, or with no slot to their count — a total's row
    /// with no slot (`totals.rs`, C94), which an occurrence whose flag
    /// leaves it open leaves open.
    pub(crate) fn of_line(group: &Group, slot: Option<&str>, line: LineRef<'_>) -> Added {
        match slot {
            Some(slot) => Added::read(&group.whole, slot, line),
            None => match group.whole.of(line) {
                Truth::True => Added {
                    units: Exact::of(1.0),
                    open: false,
                    read: true,
                },
                Truth::Undecided => Added {
                    open: true,
                    ..Added::default()
                },
                Truth::False => Added::default(),
            },
        }
    }

    /// What `line` adds to the sum of `slot` over the occurrences
    /// `asked` holds on (`Read::of`).
    pub(crate) fn read(asked: &Asked, slot: &str, line: LineRef<'_>) -> Added {
        let read = Read::line(asked, slot, line);
        Added {
            read: !read.added.is_empty(),
            units: Exact::sum(read.added.into_iter().map(Exact::of)),
            open: !read.open.is_empty(),
        }
    }

    pub(crate) fn and(&mut self, other: Added) {
        self.units = Exact::sum([self.units, other.units]);
        self.open |= other.open;
        self.read |= other.read;
    }

    fn with(mut self, other: Added) -> Added {
        self.and(other);
        self
    }

    /// Adds nothing and leaves nothing open.
    pub(crate) fn is_nothing(self) -> bool {
        self.units == Exact::default() && !self.open
    }

    /// The sum, and whether it is complete: nothing left open by an
    /// occurrence, and every source read (`sources_read`).
    pub(crate) fn of(self, sources_read: bool) -> (Exact, bool) {
        (self.units, sources_read && !self.open)
    }
}

/// C92's together count, asked of an item the group failed on: no
/// occurrence meets the lower bound and the sum of the selected ones does.
/// An occurrence that may or may not be selected establishes nothing.
pub(crate) fn together<'q>(
    held: ItemRef<'_>,
    group: &'q Group,
    readings: &mut Readings<'q>,
) -> bool {
    let Some(lower) = &group.together else {
        return false;
    };
    let read = held
        .body()
        .lines()
        .map(|line| {
            readings.together(lower, line, || {
                Added::read(&group.selector, &lower.slot, line)
            })
        })
        .fold(Added::default(), Added::with);
    // a sum of no occurrence is zero, which is at least any bound of zero
    // or less — and is nothing reaching it: only occurrences that count
    // reach a bound together
    !read.open
        && read.read
        && NumTest::Cmp(lower.op, lower.bound.as_f64()).holds(read.units.as_f64())
}

/// The occurrences a group's selector picks on this item: what the
/// selector resolved to here, whatever its comparisons then made of them.
pub(crate) fn selected<'a>(
    held: ItemRef<'a>,
    group: &'a Group,
) -> impl Iterator<Item = LineRef<'a>> {
    satisfying(held, &group.selector)
}

/// [`selected`], what the selector makes of each line read from
/// `readings`.
pub(crate) fn selected_in<'a, 'r, 'q>(
    held: ItemRef<'a>,
    group: &'q Group,
    readings: &'r mut Readings<'q>,
) -> impl Iterator<Item = LineRef<'a>> + use<'a, 'r, 'q> {
    held.body()
        .lines()
        .filter(move |l| readings.line(group, *l).selector == Truth::True)
}

// ---- outcomes ---------------------------------------------------------------------------------

fn decided(hit: bool, has: bool, unread: bool) -> Outcome {
    match (hit, unread, has) {
        (true, _, _) => Outcome::Matched,
        (false, true, _) => Outcome::Undecided,
        (false, false, true) => Outcome::Failed,
        (false, false, false) => Outcome::Lacked,
    }
}

/// One term asked of one item. `earlier` holds the outcomes of the terms
/// bound before this one, which is every term an `undecided( … )` asks
/// about.
pub(crate) fn outcome<'q>(
    atom: &'q Atom,
    held: ItemRef<'_>,
    earlier: &[Outcome],
    readings: &mut Readings<'q>,
) -> Outcome {
    match atom {
        Atom::Const(value) => decided(*value, true, false),
        Atom::Text {
            thing: Thing::Text,
            test,
        } => decided(
            held.body()
                .shown()
                .any(|shown| readings.pattern(test, shown)),
            true,
            !unread_for(held, Thing::Text).is_empty(),
        ),
        Atom::Text { thing, test } => {
            let values = texts(held, *thing);
            decided(
                values.iter().any(|v| test.holds(v)),
                !values.is_empty(),
                !unread_for(held, *thing).is_empty(),
            )
        }
        Atom::Closed { thing, values, ids } => {
            // a category's ids hold, fail or stay open each on its own
            // (`category.rs`): the term holds where a picked id does, is
            // open where none does and one is open, and fails otherwise —
            // lacked where the item has no category at all
            if *thing == Thing::Category {
                return match held.category().asked(*ids) {
                    Holds::Yes => Outcome::Matched,
                    Holds::Open => Outcome::Undecided,
                    Holds::No if held.category().bucket() == "none" => Outcome::Lacked,
                    Holds::No => Outcome::Failed,
                };
            }
            // a base under several classes keeps its candidates (`class.rs`),
            // whether the table, an unread frame or an unread bestiary
            // line left it there: the term is open only where one of them
            // satisfies it
            let candidates = held.class().candidates();
            if *thing == Thing::Class && !candidates.is_empty() {
                let possible = candidates
                    .iter()
                    .any(|c| values.iter().any(|legal| legal.eq_ignore_ascii_case(c)));
                return if possible {
                    Outcome::Undecided
                } else {
                    Outcome::Failed
                };
            }
            let has = texts(held, *thing);
            decided(
                has.iter()
                    .any(|v| values.iter().any(|legal| legal.eq_ignore_ascii_case(v))),
                !has.is_empty(),
                !unread_for(held, *thing).is_empty(),
            )
        }
        // a count over the sockets is an interval: decided where the whole
        // interval agrees (`sockets.rs`)
        Atom::Number { thing, test } if is_socket_thing(*thing) => {
            match counted(held, *thing).truth(test) {
                Truth::True => Outcome::Matched,
                Truth::Undecided => Outcome::Undecided,
                Truth::False if present(held, *thing) => Outcome::Failed,
                // absent, or the collection unread
                Truth::False => decided(false, false, open(held, *thing)),
            }
        }
        Atom::Number { thing, test } => {
            let n = number(held, *thing);
            decided(
                n.is_some_and(|n| test.holds(n)),
                n.is_some(),
                !unread_for(held, *thing).is_empty(),
            )
        }
        Atom::Links(linked) => {
            let Some(groups) = sockets::groups_of(held.body()) else {
                return decided(false, false, !unread_links(held, linked).is_empty());
            };
            // a group GGG numbered is a witness where it holds whatever its
            // unread sockets turn out to be; the group that unplaced sockets
            // may make of their own (`GroupCounts::members` empty) may not
            // exist, so it is never a witness — it leaves the term open
            // where it could hold (the completion property)
            let each = groups.each();
            let known = |truth: Truth| {
                each.iter()
                    .any(|g| !g.members.is_empty() && linked.of(g) == truth)
            };
            let possible = each
                .iter()
                .any(|g| g.members.is_empty() && linked.of(g) != Truth::False);
            if known(Truth::True) {
                Outcome::Matched
            } else if known(Truth::Undecided) || possible {
                Outcome::Undecided
            } else if groups.has_group() {
                Outcome::Failed
            } else if groups.may_have_group() {
                // no group can hold, and whether there is one is not
                // established: failed or lacked, which is open
                Outcome::Undecided
            } else {
                Outcome::Lacked
            }
        }
        Atom::Id(id) => {
            let place = held.place();
            let hit = held.id() == *id
                || place.id() == *id
                || place.parent().is_some_and(|p| p.id == *id);
            decided(hit, true, false)
        }
        Atom::Has(thing) => decided(
            present(held, *thing),
            false,
            !unread_for(held, *thing).is_empty(),
        ),
        Atom::HasComputed(named) => pseudo::present(*named, held, readings),
        Atom::Is(flag) => decided(
            // GGG's spelling in any case, as the word was bound (B2)
            held.body().flags().any(|f| f.eq_ignore_ascii_case(flag)),
            true,
            !unread_flag(held, flag).is_empty(),
        ),
        Atom::Lines(group) => {
            // what the whole makes of each line: one that holds is a hit,
            // and one left open (its flags unread, and the group asks
            // about one) leaves the item open; one its selector may pick
            // is no known absence
            let (mut hit, mut open, mut may) = (false, false, false);
            for line in held.body().lines() {
                let read = readings.line(group, line);
                match read.whole {
                    Truth::True => hit = true,
                    Truth::Undecided => open = true,
                    Truth::False => {}
                }
                may |= read.selector != Truth::False;
            }
            decided(
                hit,
                may && !group.selects_only,
                open || !sources_read(held, group),
            )
        }
        Atom::Sum { group, slot, test } => match sum(held, group, slot) {
            (total, true) => decided(test.holds(total.as_f64()), true, false),
            (_, false) => Outcome::Undecided,
        },
        Atom::Pseudo {
            named, slot, test, ..
        } => pseudo::compared(*named, slot.as_deref(), test, held, readings),
        // one judgement with the sort's
        Atom::Scalar { key, test, .. } => match scalar(key, held, readings) {
            Scalar::Value(n) => decided(test.holds(n.as_f64()), true, false),
            Scalar::None => Outcome::Lacked,
            Scalar::Incomplete(_) => Outcome::Undecided,
        },
        Atom::Undecided(probe) => {
            let open = match probe {
                BProbe::Field(thing) => open(held, *thing),
                // one judgement with the sort's: a value is open exactly
                // when it would sort as incomplete
                BProbe::Value(key) => matches!(scalar(key, held, readings), Scalar::Incomplete(_)),
                BProbe::Term(inner) => truth(inner, earlier) == Truth::Undecided,
            };
            decided(open, true, false)
        }
    }
}

/// Every term asked of one item, in the order they were bound: the one
/// way an item's outcomes are made, for an answer's counts and for `show
/// --against` alike.
pub(crate) fn asked<'q>(
    terms: &'q [Term],
    held: ItemRef<'_>,
    readings: &mut Readings<'q>,
    outcomes: &mut Vec<Outcome>,
) {
    outcomes.clear();
    for term in terms {
        let outcome = outcome(&term.atom, held, outcomes, readings);
        outcomes.push(outcome);
    }
}

/// The query's parts: the children of the root, and a root that is no
/// and its one part — what a zero answer offers to explain.
pub(crate) fn parts(bound: &Bound) -> Vec<&Bound> {
    match bound {
        Bound::All(children) => children.iter().collect(),
        other => vec![other],
    }
}

/// What stops an item's flag being a no: its own key, and for the flags
/// that live in `influences`, that object or the flag's own key in it —
/// never a sibling's, and never `influences` for `corrupted`.
fn unread_flag<'a>(held: ItemRef<'a>, flag: &str) -> Vec<&'a Unread> {
    held.unread()
        .filter(|u| match &u.part {
            Part::Body => true,
            Part::Field(key) => {
                key.eq_ignore_ascii_case(flag)
                    // the vaal mark is read from the hybrid object
                    || (flag.eq_ignore_ascii_case("vaal")
                        && (key == "hybrid" || key == "hybrid.isVaalGem"))
                    || (crate::derive::INFLUENCES.contains(&flag)
                        && (key == "influences"
                            || key
                                .strip_prefix("influences.")
                                .is_some_and(|k| k.eq_ignore_ascii_case(flag))))
            }
            _ => false,
        })
        .collect()
}

/// The tree over its terms' outcomes (C93): three-valued and, or, not,
/// and at-least-N-of as a count interval.
pub(crate) fn truth(bound: &Bound, outcomes: &[Outcome]) -> Truth {
    match bound {
        Bound::Term(i) => outcomes.get(*i).map_or(Truth::Undecided, |o| o.truth()),
        Bound::Not(inner) => match truth(inner, outcomes) {
            Truth::True => Truth::False,
            Truth::False => Truth::True,
            Truth::Undecided => Truth::Undecided,
        },
        Bound::All(children) => {
            let each: Vec<Truth> = children.iter().map(|c| truth(c, outcomes)).collect();
            if each.contains(&Truth::False) {
                Truth::False
            } else if each.contains(&Truth::Undecided) {
                Truth::Undecided
            } else {
                Truth::True
            }
        }
        Bound::Any(children) => {
            let each: Vec<Truth> = children.iter().map(|c| truth(c, outcomes)).collect();
            if each.contains(&Truth::True) {
                Truth::True
            } else if each.contains(&Truth::Undecided) {
                Truth::Undecided
            } else {
                Truth::False
            }
        }
        Bound::Holds { of, min, max } => {
            let each: Vec<Truth> = of.iter().map(|c| truth(c, outcomes)).collect();
            let sure = each.iter().filter(|t| **t == Truth::True).count() as u64;
            let open = each.iter().filter(|t| **t == Truth::Undecided).count() as u64;
            let (min, max) = (min.map_or(0, u64::from), max.map_or(u64::MAX, u64::from));
            if sure >= min && sure + open <= max {
                Truth::True
            } else if sure + open < min || sure > max {
                Truth::False
            } else {
                Truth::Undecided
            }
        }
    }
}

/// The undecided terms an undecided node rests on.
pub(crate) fn blame(bound: &Bound, outcomes: &[Outcome], out: &mut Vec<usize>) {
    if truth(bound, outcomes) != Truth::Undecided {
        return;
    }
    match bound {
        Bound::Term(i) => out.push(*i),
        Bound::Not(inner) => blame(inner, outcomes, out),
        Bound::All(children) | Bound::Any(children) | Bound::Holds { of: children, .. } => {
            children.iter().for_each(|c| blame(c, outcomes, out));
        }
    }
}

/// The matched terms a matching item's row shows: those no `-` negates.
pub(crate) fn touched(bound: &Bound, outcomes: &[Outcome], positive: bool, out: &mut Vec<usize>) {
    match bound {
        Bound::Term(i) => {
            if positive && outcomes.get(*i) == Some(&Outcome::Matched) {
                out.push(*i);
            }
        }
        Bound::Not(inner) => touched(inner, outcomes, !positive, out),
        Bound::All(children) | Bound::Any(children) | Bound::Holds { of: children, .. } => {
            children
                .iter()
                .for_each(|c| touched(c, outcomes, positive, out));
        }
    }
}

// ---- what an answer prints of one item --------------------------------------------------

pub(crate) fn line_evidence(line: LineRef<'_>) -> Evidence {
    Evidence::Line {
        source: line.source().to_string(),
        flags: line.flags().map(str::to_string).collect(),
        text: line.text().to_string(),
    }
}

/// What a row shows of a term that matched on its item. The header and
/// the place are on every row already, so a term on them shows nothing.
/// An `undecided( … )` that matched shows why — the reasons of what it
/// asked about — so the route of an undecided count returns its members
/// with their reasons. Bounded, with what was left out counted: the item
/// whole is `show <id>`. What is kept follows the item — its lines in its
/// order, its unread parts in theirs — and never the order the terms were
/// written in, which a rewrite that changes no meaning may change
/// (invariant 7).
pub(crate) fn evidence(
    terms: &[Term],
    term: &Term,
    held: ItemRef<'_>,
    outcomes: &[Outcome],
) -> (Vec<Evidence>, usize) {
    let blamed = match &term.atom {
        Atom::Undecided(BProbe::Term(inner)) => {
            let mut blamed = Vec::new();
            blame(inner, outcomes, &mut blamed);
            blamed
        }
        Atom::Undecided(_) => terms
            .iter()
            .position(|t| t.path == term.path)
            .into_iter()
            .collect(),
        _ => {
            let mut all = everything(term, held);
            let keep = SHOWN + usize::from(matches!(all.first(), Some(Evidence::Value { .. })));
            let left_out = all.len().saturating_sub(keep);
            all.truncate(keep);
            return (all, left_out);
        }
    };
    let (pairs, left_out) = why(terms, &blamed, held);
    let shows = pairs
        .into_iter()
        .map(|(asked, reason)| Evidence::Undecided {
            path: asked.path.clone(),
            term: crate::print::print(&asked.node),
            reason,
        })
        .collect();
    (shows, left_out)
}

/// What `show --against` shows of one term on its item, whatever the
/// term's outcome: matched, what a row shows of it ([`evidence`]);
/// undecided, why ([`why`]); failed, what the item has that failed — the
/// occurrences a line's group selected, the value where a row would show
/// one (a number, a class, a computed value), and nothing for a field the
/// item's own header carries, a rarity or a place — bounded as a row is;
/// lacked, nothing, which is what the item has.
pub(crate) fn against(
    terms: &[Term],
    at: usize,
    held: ItemRef<'_>,
    outcomes: &[Outcome],
) -> (Vec<Evidence>, usize) {
    let Some(term) = terms.get(at) else {
        return (Vec::new(), 0);
    };
    match outcomes.get(at) {
        Some(Outcome::Matched) => evidence(terms, term, held, outcomes),
        Some(Outcome::Undecided) => {
            let (pairs, left_out) = why(terms, &[at], held);
            let shows = pairs
                .into_iter()
                .map(|(asked, reason)| Evidence::Undecided {
                    path: asked.path.clone(),
                    term: crate::print::print(&asked.node),
                    reason,
                })
                .collect();
            (shows, left_out)
        }
        Some(Outcome::Failed) => {
            let mut all = match &term.atom {
                Atom::Lines(group) => selected(held, group).map(line_evidence).collect(),
                _ => everything(term, held),
            };
            let keep = SHOWN + usize::from(matches!(all.first(), Some(Evidence::Value { .. })));
            let left_out = all.len().saturating_sub(keep);
            all.truncate(keep);
            (all, left_out)
        }
        Some(Outcome::Lacked) | None => (Vec::new(), 0),
    }
}

/// How much of one term a row shows, a sum's value beside it, and how many
/// of an item's unread parts are given as why it is undecided.
const SHOWN: usize = 6;

/// Why these terms are open on an item: each term with each unread part
/// it rests on. The bound is on the parts, the first [`SHOWN`] in the
/// item's own order — a reason made beyond the item's parts (the class
/// table's, a total's, a derived field's) is a part of its own, told from
/// another by what it says, after the item's and ordered by what it
/// says — its part, then its problem — never by the term that met it
/// first, which a rewrite that changes no meaning may reorder (rule 9
/// of the crate) — every term's pair with each kept, how many terms a
/// query has being its author's, and the parts past the bound are
/// counted.
pub(crate) fn why<'a>(
    terms: &'a [Term],
    blamed: &[usize],
    held: ItemRef<'_>,
) -> (Vec<(&'a Term, Reason)>, usize) {
    let pairs = ordered(terms, blamed, held);
    let mut parts: Vec<usize> = pairs.iter().map(|(part, _, _)| *part).collect();
    parts.dedup();
    let left_out = parts.len().saturating_sub(SHOWN);
    let last = parts.get(SHOWN.saturating_sub(1)).copied();
    let shown = pairs
        .into_iter()
        .filter(|(part, _, _)| last.is_none_or(|last| *part <= last))
        .map(|(_, term, unread)| (term, reason(&unread)))
        .collect();
    (shown, left_out)
}

/// The distinct reasons an item is undecided under these terms, by what
/// was unread — the kind a count tallies beneath `undecided` (C105) — the
/// first part met of each kind carrying its problem, in the order [`why`]
/// gives: what the answer's undecided block is made of (V8; `answer.rs`).
/// No term is named: a reason is the item's, however many terms met it.
pub(crate) fn distinct_reasons(terms: &[Term], blamed: &[usize], held: ItemRef<'_>) -> Vec<Reason> {
    let mut out: Vec<Reason> = Vec::new();
    for (_, _, unread) in ordered(terms, blamed, held) {
        let reason = reason(&unread);
        if !out.iter().any(|seen| seen.unread == reason.unread) {
            out.push(reason);
        }
    }
    out
}

/// Every unread part the blamed terms rest on, each with the term that
/// met it, in the order [`why`] describes: the part's place in that order
/// first.
fn ordered<'a, 'h>(
    terms: &'a [Term],
    blamed: &[usize],
    held: ItemRef<'h>,
) -> Vec<(usize, &'a Term, Cow<'h, Unread>)> {
    let met: Vec<(usize, Cow<'h, Unread>)> = blamed
        .iter()
        .filter_map(|i| terms.get(*i).map(|term| (*i, term)))
        .flat_map(|(i, term)| {
            unread_of(&term.atom, held)
                .into_iter()
                .map(move |unread| (i, unread))
        })
        .collect();
    let own = |unread: &Unread| held.unread().position(|u| std::ptr::eq(u, unread));
    let key = |unread: &Unread| {
        (
            serde_json::to_string(&unread.part).unwrap_or_default(),
            unread.problem.clone(),
        )
    };
    let mut beyond: Vec<(String, String)> = met
        .iter()
        .filter(|(_, u)| own(u).is_none())
        .map(|(_, u)| key(u))
        .collect();
    beyond.sort();
    beyond.dedup();
    let parts = held.unread().count();
    let at = |unread: &Unread| match own(unread) {
        Some(i) => i,
        None => parts + beyond.binary_search(&key(unread)).unwrap_or(beyond.len()),
    };
    let mut pairs: Vec<(usize, usize, Cow<'h, Unread>)> = met
        .into_iter()
        .map(|(i, unread)| (at(&unread), i, unread))
        .collect();
    pairs.sort_by_key(|(part, term, _)| (*part, *term));
    pairs
        .into_iter()
        .map(|(part, i, unread)| (part, &terms[i], unread))
        .collect()
}

fn everything(term: &Term, held: ItemRef<'_>) -> Vec<Evidence> {
    match &term.atom {
        Atom::Text {
            thing: Thing::Text,
            test,
        } => held
            .body()
            .displayed()
            .filter(|(_, row)| test.holds(row))
            .map(|(shown, row)| Evidence::Shown {
                part: shown_part(shown),
                text: row.to_string(),
            })
            .collect(),
        Atom::Text {
            thing: Thing::Note,
            test,
        } => texts(held, Thing::Note)
            .into_iter()
            .filter(|v| test.holds(v))
            .map(|v| Evidence::Shown {
                part: "note".to_string(),
                text: v.to_string(),
            })
            .collect(),
        // a price term shows the price as the listing state prints it
        Atom::Number { thing, .. } | Atom::Closed { thing, .. } | Atom::Has(thing)
            if is_price_thing(*thing) =>
        {
            crate::price::evidence(held)
        }
        // a socket count shows its layout beside the number
        Atom::Number { thing, .. } if is_socket_thing(*thing) => {
            let name = match &term.node {
                crate::tree::Node::Test { field, .. } => field.clone(),
                other => crate::print::print(other),
            };
            let value = match counted(held, *thing) {
                Counted::Absent => None,
                Counted::Range { low, high } if low == high => Some(number_json(low as f64)),
                Counted::Range { low, high } => {
                    Some(serde_json::Value::from(format!("{low}..{high}")))
                }
            };
            value
                .map(|value| Evidence::Value { name, value })
                .into_iter()
                .chain(
                    sockets::groups_of(held.body())
                        .map(|g| g.layout())
                        .map(|text| Evidence::Shown {
                            part: "sockets".to_string(),
                            text,
                        }),
                )
                .collect()
        }
        // a property field shows its value, then what it read: the
        // properties, and the enchant a q20 field found
        Atom::Number {
            thing: Thing::Property(field),
            ..
        } => match crate::properties::read(field, held.body()) {
            crate::properties::FieldRead::Value {
                value,
                shown,
                lines,
            } => std::iter::once(Evidence::Value {
                name: match &term.node {
                    crate::tree::Node::Test { field, .. } => field.clone(),
                    other => crate::print::print(other),
                },
                value: number_json(value.as_f64()),
            })
            .chain(shown.into_iter().map(|p| Evidence::Shown {
                part: p.array().to_string(),
                text: p.text().to_string(),
            }))
            .chain(lines.into_iter().map(line_evidence))
            .collect(),
            crate::properties::FieldRead::Lacked | crate::properties::FieldRead::Unread(_) => {
                Vec::new()
            }
        },
        Atom::Number { thing, .. } => number(held, *thing)
            .map(|n| Evidence::Value {
                name: match &term.node {
                    crate::tree::Node::Test { field, .. } => field.clone(),
                    other => crate::print::print(other),
                },
                value: number_json(n),
            })
            .into_iter()
            .collect(),
        // the link groups that hold, as the game shows each
        Atom::Links(linked) => match sockets::groups_of(held.body()) {
            Some(groups) => groups
                .each()
                .iter()
                .filter(|g| linked.of(g) == Truth::True && !g.members.is_empty())
                .map(|g| Evidence::Shown {
                    part: "link group".to_string(),
                    text: groups.group_text(&g.members),
                })
                .collect(),
            None => Vec::new(),
        },
        // the class is not on the row's header: a term on it shows it
        Atom::Closed {
            thing: Thing::Class,
            ..
        } => texts(held, Thing::Class)
            .into_iter()
            .map(|class| Evidence::Value {
                name: "class".to_string(),
                value: serde_json::Value::from(class),
            })
            .collect(),
        // nor is the category: the id or ids a count lists the item under
        Atom::Closed {
            thing: Thing::Category,
            ..
        } => texts(held, Thing::Category)
            .into_iter()
            .map(|id| Evidence::Value {
                name: crate::category::FIELD.to_string(),
                value: serde_json::Value::from(id),
            })
            .collect(),
        // nor are GGG's flags on the tab (C117): a term on one shows it
        Atom::Closed {
            thing: thing @ (Thing::TabPublic | Thing::TabRemoveOnly),
            ..
        } => texts(held, *thing)
            .into_iter()
            .map(|fact| Evidence::Value {
                name: crate::bind::field_name(*thing).to_string(),
                value: serde_json::Value::from(fact),
            })
            .collect(),
        Atom::Lines(group) => satisfying(held, &group.whole).map(line_evidence).collect(),
        Atom::Sum { group, slot, .. } => {
            let (total, _) = sum(held, group, slot);
            let name = match &term.node {
                crate::tree::Node::Compare { value, .. } => crate::print::print_value(value),
                other => crate::print::print(other),
            };
            std::iter::once(Evidence::Value {
                name,
                value: number_json(total.as_f64()),
            })
            .chain(satisfying(held, &group.whole).map(line_evidence))
            .collect()
        }
        Atom::Pseudo {
            named, name, slot, ..
        } => std::iter::once(Evidence::Value {
            name: name.clone(),
            value: pseudo::printed(*named, slot.as_deref(), held),
        })
        .chain(pseudo::evidence(*named, held))
        .collect(),
        // what the field read, as its comparison shows it
        Atom::HasComputed(named) => pseudo::evidence(*named, held),
        // the value by its text, then its terms (C215), whole: the
        // comparison's own limit cuts it once and counts what it left out
        Atom::Scalar { key, .. } => sorted_whole(key, held),
        _ => Vec::new(),
    }
}

/// One piece of what a row shows: an occurrence of the item, kept as the
/// occurrence it is until it is shown, or any other evidence.
pub(crate) enum Piece<'a> {
    Line(LineRef<'a>),
    Other(Evidence),
}

impl Piece<'_> {
    pub(crate) fn evidence(self) -> Evidence {
        match self {
            Piece::Line(line) => line_evidence(line),
            Piece::Other(evidence) => evidence,
        }
    }
}

/// What a row shows of a sum of several values (C215): the sum by its
/// own text, then each term in its order, where the item has it, its
/// value by its own text, then what it read — a line's sum the
/// occurrences it selects, a computed value its inputs, a sum inside it
/// its own terms. An occurrence an earlier term showed is shown once; two
/// identical occurrences one term reads are two.
fn weighed_shown(text: &str, terms: &[WeighedKey], held: ItemRef<'_>) -> Vec<Evidence> {
    fn each<'a>(
        terms: &[WeighedKey],
        held: ItemRef<'a>,
        shown: &mut Vec<LineRef<'a>>,
        out: &mut Vec<Evidence>,
    ) {
        // every term of every level is visited: a term's value is
        // printed where it has one, and its pieces shown whether or not
        for term in terms {
            if let Scalar::Value(n) | Scalar::Incomplete(Some(n)) =
                scalar(&term.key, held, &mut Readings::afresh())
            {
                out.push(Evidence::Value {
                    name: term.text.clone(),
                    value: number_json(n.as_f64()),
                });
            }
            let pieces: Vec<Piece<'a>> = match &term.key {
                SortKey::Sum { group, .. } => held
                    .body()
                    .lines()
                    .filter(|line| group.whole.holds(*line))
                    .map(Piece::Line)
                    .collect(),
                SortKey::Pseudo { named, .. } => pseudo::pieces(*named, held),
                SortKey::WeighedSum { terms, .. } => {
                    each(terms, held, shown, out);
                    Vec::new()
                }
                // a field's value is its evidence; a projection is no term
                // (`tree::check`)
                SortKey::Number(_) | SortKey::Projection { .. } => Vec::new(),
            };
            // what earlier terms showed, never what this one shows twice
            let before = shown.len();
            for piece in pieces {
                match piece {
                    Piece::Line(line) if shown[..before].iter().any(|met| met.is(line)) => {}
                    Piece::Line(line) => {
                        shown.push(line);
                        out.push(line_evidence(line));
                    }
                    Piece::Other(evidence) => out.push(evidence),
                }
            }
        }
    }
    let mut out = match scalar_of_weighed(text, terms, held, &mut Readings::afresh()) {
        Scalar::Value(n) | Scalar::Incomplete(Some(n)) => vec![Evidence::Value {
            name: text.to_string(),
            value: number_json(n.as_f64()),
        }],
        Scalar::None | Scalar::Incomplete(None) => Vec::new(),
    };
    each(terms, held, &mut Vec::new(), &mut out);
    out
}

/// What a sum over a group's occurrences rests on that was unread: a
/// source the group admits, and what an occurrence itself left open,
/// explained by that occurrence and by what was asked of it — its flags
/// where a flag is asked, its numbers where a number is (`slot`), or
/// where the group is more than a selector.
pub(crate) fn unread_of_sum<'a>(
    held: ItemRef<'a>,
    group: &Group,
    slot: Option<&str>,
) -> Vec<&'a Unread> {
    let mut unread = unread_lines(held, group);
    let open: Vec<usize> = held
        .body()
        .lines()
        .enumerate()
        .filter(|(_, l)| match slot {
            Some(slot) => leaves_the_slot_open(&group.whole, slot, *l),
            None => group.whole.of(*l) == Truth::Undecided,
        })
        .map(|(at, _)| at)
        .collect();
    unread.extend(held.unread().filter(|u| {
        let asked = match &u.part {
            Part::Flags(_) => group.asks_a_flag,
            Part::Numbers(_) => slot.is_some() || !group.selects_only,
            _ => false,
        };
        asked && u.line.is_some_and(|at| open.contains(&at))
    }));
    unread
}

/// What left a term open on an item: the item's own unread parts, borrowed,
/// and a reason made where the evidence is read — a total with no
/// definition for the realm, a property displayed as no number
/// (`pseudo.rs`).
fn unread_of<'a>(atom: &Atom, held: ItemRef<'a>) -> Vec<Cow<'a, Unread>> {
    let borrowed = |unread: Vec<&'a Unread>| unread.into_iter().map(Cow::Borrowed).collect();
    match atom {
        // a category term rests on what left the ids it picked open, and
        // on nothing an id it did not pick was left open by
        Atom::Closed {
            thing: Thing::Category,
            ids,
            ..
        } => borrowed(crate::category::unread(
            held.body(),
            held.class(),
            held.category(),
            Some(*ids),
        )),
        Atom::Text { thing, .. }
        | Atom::Closed { thing, .. }
        | Atom::Number { thing, .. }
        | Atom::Has(thing)
        | Atom::Undecided(BProbe::Field(thing)) => unread_for(held, *thing),
        Atom::Is(flag) => borrowed(unread_flag(held, flag)),
        Atom::Links(linked) => borrowed(unread_links(held, linked)),
        Atom::Lines(group) => borrowed(unread_of_sum(held, group, None)),
        Atom::Sum { group, slot, .. } => borrowed(unread_of_sum(held, group, Some(slot.as_str()))),
        Atom::Pseudo { named, .. } | Atom::HasComputed(named) => pseudo::unread_of(*named, held),
        Atom::Undecided(BProbe::Value(key)) => unread_of_key(key, held),
        Atom::Scalar { key, .. } => unread_of_key(key, held),
        Atom::Id(_) | Atom::Const(_) | Atom::Undecided(BProbe::Term(_)) => Vec::new(),
    }
}

/// What left a value open on an item, as `--sort` takes it: of a sum of
/// several (C215), what each term left open that is open, and each
/// product the units could not hold, a reason of its own.
fn unread_of_key<'a>(key: &SortKey, held: ItemRef<'a>) -> Vec<Cow<'a, Unread>> {
    match key {
        SortKey::Projection { group, slot } | SortKey::Sum { group, slot } => {
            unread_of_sum(held, group, Some(slot.as_str()))
                .into_iter()
                .map(Cow::Borrowed)
                .collect()
        }
        SortKey::Number(thing) => unread_for(held, *thing),
        SortKey::Pseudo { named, .. } => pseudo::unread_of(*named, held),
        SortKey::WeighedSum { text, terms } => {
            let mut out: Vec<Cow<'a, Unread>> = Vec::new();
            for term in terms {
                if !matches!(
                    scalar(&term.key, held, &mut Readings::afresh()),
                    Scalar::Incomplete(_)
                ) {
                    continue;
                }
                for unread in unread_of_key(&term.key, held) {
                    let seen = out.iter().any(|met| match (met, &unread) {
                        (Cow::Borrowed(a), Cow::Borrowed(b)) => std::ptr::eq(*a, *b),
                        (a, b) => a == b,
                    });
                    if !seen {
                        out.push(unread);
                    }
                }
            }
            out.extend(
                weighed(text, terms, held, &mut Readings::afresh())
                    .unheld
                    .into_iter()
                    .map(Cow::Owned),
            );
            out
        }
    }
}

/// A sum of several values on one item (C215): what its terms read,
/// weighed and added in units.
struct WeighedRead {
    total: Exact,
    /// Whether any term read a number, complete or not.
    read: bool,
    /// Whether every term is lacked.
    lacked: bool,
    /// Whether a term is open, or a product or the sum is no number the
    /// language reads.
    open: bool,
    /// Each product, or the sum, that is no number the language reads:
    /// the item's reason, made here.
    unheld: Vec<Unread>,
}

/// A term the item lacks adds nothing; the sum is lacked only where every
/// term is, and open where any is, its subtotal what was read. A product
/// the units cannot hold, or a product or a sum past ten whole digits,
/// leaves the item open with a reason that says so — never a rounded
/// number, and never one a float compares past what it tells apart.
fn weighed(
    text: &str,
    terms: &[WeighedKey],
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> WeighedRead {
    let mut read = WeighedRead {
        total: Exact::default(),
        read: false,
        lacked: true,
        open: false,
        unheld: Vec::new(),
    };
    for term in terms {
        let value = match scalar(&term.key, held, readings) {
            Scalar::None => continue,
            Scalar::Value(n) => Some(n),
            Scalar::Incomplete(n) => {
                read.open = true;
                n
            }
        };
        read.lacked = false;
        let Some(value) = value else {
            continue;
        };
        let product = term.weight.times(value);
        // a product within the rule, added: within `i128` by the weight's
        // rule (`exact::weight_reads`)
        match product
            .filter(|p| p.within_rule())
            .and_then(|p| read.total.plus(p))
        {
            Some(total) => {
                read.total = total;
                read.read = true;
            }
            None => {
                let product_text = format!(
                    "{} is {}, and {} times it",
                    term.text,
                    number_text(value),
                    number_text(term.weight)
                );
                read.open = true;
                read.unheld.push(unheld(match product {
                    None => format!("{product_text} is a number the search does not hold exactly"),
                    Some(_) => format!("{product_text} is {PAST_THE_RULE}"),
                }));
            }
        }
    }
    if read.read && !read.total.within_rule() {
        read.open = true;
        read.read = false;
        read.unheld
            .push(unheld(format!("{text} is {PAST_THE_RULE}")));
    }
    read
}

/// Why a weighed sum, or a product inside one, is past what a sum may
/// hold (C215).
const PAST_THE_RULE: &str = "past ten whole digits, the most a sum of several values may have";

fn number_text(n: Exact) -> String {
    crate::print::number_text(Number::from_f64(n.as_f64()))
}

/// The item's reason where a weighed sum's arithmetic leaves no number
/// the search reads: made where the sum is evaluated.
fn unheld(problem: String) -> Unread {
    Unread {
        part: Part::Weight,
        problem,
        line: None,
        name: None,
        socket: None,
    }
}

/// What left a term open on an item, by what was unread: the kinds the
/// counts view tallies beneath an `undecided` bucket (C105). The reasons
/// themselves stay on the item.
pub(crate) fn unread_kinds(atom: &Atom, held: ItemRef<'_>) -> Vec<String> {
    let mut kinds: Vec<String> = unread_of(atom, held)
        .into_iter()
        .map(|unread| reason(&unread).unread)
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

fn reason(unread: &Unread) -> Reason {
    Reason {
        unread: match &unread.part {
            Part::Body => "the body".to_string(),
            Part::Field(key) => format!("`{key}`"),
            Part::Properties(array) => format!("`{array}`"),
            Part::Lines(source) => format!("{source} lines"),
            Part::Flags(source) => format!("the flags of {source} lines"),
            Part::Numbers(source) => format!("the numbers of {source} lines"),
            Part::Sockets => "the sockets".to_string(),
            Part::SocketGroup => "a socket's group".to_string(),
            Part::SocketColour => "a socket's colour".to_string(),
            Part::Class(gap) => gap.unread().to_string(),
            Part::Total(gap) => gap.unread().to_string(),
            Part::Price(gap) => gap.unread().to_string(),
            Part::Site(gap) => gap.unread().to_string(),
            Part::TabType => "the tab's type".to_string(),
            Part::TabPublic => "whether the tab is public".to_string(),
            Part::Colour => crate::category::COLOUR_UNREAD.to_string(),
            Part::Percentile(gap) => gap.unread().to_string(),
            Part::Weight => "a weighed sum's arithmetic".to_string(),
            Part::Poe2 => "the value: not known for the realm".to_string(),
        },
        problem: unread.problem.clone(),
        hint: match &unread.part {
            Part::Class(gap) => gap.hint(),
            Part::Total(_) => crate::totals::TOTAL_HINT,
            Part::Price(gap) => gap.hint(),
            Part::Site(gap) => gap.hint(),
            Part::Colour => crate::category::COLOUR_HINT,
            Part::Percentile(gap) => gap.hint(),
            Part::Weight => WEIGHT_HINT,
            Part::Poe2 => crate::properties::POE2_HINT,
            Part::TabPublic => crate::price::TAB_PUBLIC_HINT,
            _ => UNREAD_HINT,
        },
        part: unread.part.clone(),
    }
}

/// What a row shows of its sort: the field by its name with its
/// number, the occurrence whose slot is the largest — the first of them
/// where several tie — a sum's contributors, a computed value's inputs;
/// bounded as a term's evidence is, the rest counted.
pub(crate) fn sorted_by(key: &SortKey, held: ItemRef<'_>) -> (Vec<Evidence>, usize) {
    let mut all = sorted_whole(key, held);
    let left_out = all.len().saturating_sub(SHOWN);
    all.truncate(SHOWN);
    (all, left_out)
}

/// What [`sorted_by`] shows before its bound: what a comparison on the
/// value cuts by its own.
fn sorted_whole(key: &SortKey, held: ItemRef<'_>) -> Vec<Evidence> {
    match key {
        SortKey::Number(thing) => number(held, *thing)
            .map(|n| Evidence::Value {
                name: crate::bind::field_name(*thing).to_string(),
                value: number_json(n),
            })
            .into_iter()
            .collect(),
        SortKey::Projection { group, slot } => {
            let largest = Read::item(held, &group.whole, slot)
                .added
                .into_iter()
                .reduce(f64::max);
            held.body()
                .lines()
                .filter(|line| {
                    largest.is_some_and(|most| {
                        Read::line(&group.whole, slot, *line).added.contains(&most)
                    })
                })
                .take(1)
                .map(line_evidence)
                .collect()
        }
        SortKey::Sum { group, .. } => satisfying(held, &group.whole).map(line_evidence).collect(),
        SortKey::Pseudo { named, slot } => pseudo::sorted_by(*named, slot.as_deref(), held),
        SortKey::WeighedSum { text, terms } => weighed_shown(text, terms, held),
    }
}

/// What an item sorts by, and what a count sums (`counts.rs`): in units,
/// so that a total is added again exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Scalar {
    Value(Exact),
    /// No satisfying occurrence, or the item lacks the field.
    None,
    /// What was readable, which is not the answer: a field that could not
    /// be read; a sum with a possible
    /// contributor unread is a subtotal, never a total, and a largest
    /// occurrence is not the largest while an unread source the group
    /// admits, or an occurrence it may select, could hold a larger one. No
    /// place in the order.
    Incomplete(Option<Exact>),
}

pub(crate) fn scalar(key: &SortKey, held: ItemRef<'_>, readings: &mut Readings) -> Scalar {
    match key {
        SortKey::Number(thing) if is_socket_thing(*thing) => match counted(held, *thing) {
            Counted::Absent if open(held, *thing) => Scalar::Incomplete(None),
            Counted::Absent => Scalar::None,
            Counted::Range { low, high } if low == high => Scalar::Value(Exact::of(low as f64)),
            // what was read, which is not the answer
            Counted::Range { low, .. } => Scalar::Incomplete(Some(Exact::of(low as f64))),
        },
        SortKey::Number(thing) => match number(held, *thing) {
            Some(n) => Scalar::Value(Exact::of(n)),
            // unread is not absent (C93): `undecided(ilvl)` says the same
            None if !unread_for(held, *thing).is_empty() => Scalar::Incomplete(None),
            None => Scalar::None,
        },
        SortKey::Projection { group, slot } => {
            let read = Read::item(held, &group.whole, slot);
            let largest = read.added.iter().copied().reduce(f64::max);
            // an unread number may be any number
            let could_be_larger = read.open.iter().any(|open| match open {
                Slot::Is(n) => largest.is_none_or(|most| *n > most),
                Slot::Unread | Slot::Absent => true,
            });
            let largest = largest.map(Exact::of);
            if could_be_larger || !unread_lines(held, group).is_empty() {
                Scalar::Incomplete(largest)
            } else {
                largest.map_or(Scalar::None, Scalar::Value)
            }
        }
        SortKey::Sum { group, slot } => match sum(held, group, slot) {
            (total, true) => Scalar::Value(total),
            (subtotal, false) => Scalar::Incomplete(Some(subtotal)),
        },
        SortKey::Pseudo { named, slot, .. } => {
            match pseudo::value(*named, slot.as_deref(), held, readings) {
                Valued::Value(n) => Scalar::Value(n),
                Valued::Incomplete(n) => Scalar::Incomplete(n),
                Valued::Lacked => Scalar::None,
            }
        }
        // each term's own scalar, an inner sum's first (`weighed`)
        SortKey::WeighedSum { text, terms } => scalar_of_weighed(text, terms, held, readings),
    }
}

/// A sum of several values' scalar (C215; [`weighed`]).
fn scalar_of_weighed(
    text: &str,
    terms: &[WeighedKey],
    held: ItemRef<'_>,
    readings: &mut Readings,
) -> Scalar {
    match weighed(text, terms, held, readings) {
        WeighedRead { lacked: true, .. } => Scalar::None,
        WeighedRead {
            open: true,
            read,
            total,
            ..
        } => Scalar::Incomplete(read.then_some(total)),
        WeighedRead { total, .. } => Scalar::Value(total),
    }
}
