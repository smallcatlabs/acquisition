//! The effective price, joined read-only (C81, C100): what an item is
//! priced as, as the pricing area's listing state resolves it, made
//! once there and read here — never a second reading of a note, a tab
//! name or a row (rule 10 of the crate).
//!
//! # Rulings held here
//!
//! - **C100** (`priced`, joined read-only): The search asks
//!   `acquisition-plan`'s one maker of an item's listing state
//!   ([`acquisition_plan::listing::Frame`], which `listing::resolve`
//!   asks too) of each item it holds, over the store's pricing frame of
//!   each (realm, league) the corpus covers, and keeps only its effective
//!   price ([`acquisition_plan::listing::Effective`]) and its tab's
//!   visibility ([`acquisition_plan::listing::Visibility`]), as the plan's
//!   one function reads it: the search writes no intent, parses no note
//!   for itself, and has no rule of its own for which statement wins.
//!   What the join needs of the store is each frame — the pricing CLI's
//!   read but its items — each item's raw note, which the corpus read
//!   hands over beside its body, and the intent file's revision
//!   (`Annotations::revision`).
//! - **C81** (read here): A statement that carries a price — `exact` or
//!   `negotiable`, the game's or the owner's — is the item's price:
//!   `has:priced` holds, and `price.amount`, `price.currency` and
//!   `price.lot` are its parts. A listing resolved to `none`, `no_price`
//!   or `skip` is known absence (C93): `-has:priced` finds it, and every
//!   `price.*` term is lacked. `unresolved` — a statement that could
//!   decide is not known: a row or a note that cannot be read, or a text
//!   the game would state were its tab public, in a tab no listing says
//!   is public or not — is undecided with that reason, the plan's
//!   `Obstacle` read, said once here at the item's grain (rule 8). A
//!   price's number is read under the crate's one rule for
//!   numbers (`exact::reads`: ten whole digits and four decimals): an
//!   amount or a lot the intent file holds beyond it is unread at that
//!   part — `has:priced` holds, `price.amount` is undecided — never a
//!   float that drops its last digits.
//!
//! # As built
//!
//! - **The join is over every (realm, league) the corpus's locations
//!   name**, one frame each, in their order; an item is priced by the
//!   first frame whose pricing read would have listed it — its realm the
//!   frame's, and a stash item's league the frame's and its tab among the
//!   frame's tabs, or a character item's character among the frame's — and
//!   an item no frame takes is uncovered. A reference read reads each
//!   frame whole and makes it into the maker, so one that cannot be
//!   refuses as the whole snapshot of its league would, then asks it of
//!   the items no earlier one took and releases it before the next is
//!   read; a live read reads it narrowed to what it prices (below). A
//!   league-less character is
//!   carried by the frame of every league of its realm, each answering
//!   alike; where its realm names no league at all, one frame under the
//!   empty league name — which no tab has — carries it, so its rows decide
//!   as they would. The frames are reads of their own, after the corpus's
//!   one transaction, so the facts revision and the intent revision are
//!   read again after them (`corpus.rs`): a corpus whose facts or intent
//!   moved between is read again, never labelled with a basis its prices
//!   do not belong to (C98). A join of whole pricing snapshots, one
//!   `resolve` each, stands beside it as the reference the tests hold a
//!   corpus to (C98; `join_by_snapshots`, `Corpus::derived_fresh`).
//! - **A live corpus is priced a location at a time** (`join_blocks`): a
//!   location's items are taken by one frame, read there as one container
//!   (`listing::Container`), and each priced through it. What a location's
//!   prices rested on — the frame and what that reading is a function of,
//!   its tab's row and its parent's, read as digests without the frame —
//!   is handed back with the intent's rows, and a location the next corpus
//!   would carry keeps its prices where all three stand, since an item's
//!   price is a function of its id, its note, the reading and the rows
//!   alone (the plan's property, `Frame::item_in`). Every other location
//!   is priced from the frame narrowed to it and its parent tab
//!   (`Store::narrow_pricing_frame`), a batch of locations a frame, the
//!   rest of the frame read once a league (`Store::pricing_frame_head`),
//!   so a landing reads the frame of what it prices again, a load reads
//!   a league's head once, and a load holds a batch's frame beside the
//!   corpus, never the league's.
//! - **`price.amount` is the number the price states**: a decimal price's
//!   decimal, a bulk ratio's `wanted` (C67); `price.lot` is the ratio's
//!   lot, and a decimal price lacks it — what the owner or the game wrote,
//!   never a lot of one invented (P2: 5 and 5/1 stay two spellings, as the
//!   game keeps them). `price.currency` is the tag of the currency table
//!   (C68), a closed set whose legal values the table's rows are.
//! - **What a row shows** of a price term: the price as the listing state
//!   prints it, the side that decided it, and the target it came from
//!   where that is above the item — its own note or row is the row's.
//! - **The basis** carries the intent revision and the versions the
//!   listing state was resolved under — the currency table's and the note
//!   parser's — beside the class and totals tables' (C98).
//! - **What the seller's item search shows of an item** (C117, `site`)
//!   is the plan's rule's answer (`acquisition_plan::site`), asked once an
//!   item is priced, in both joins alike: the listing state's reading of
//!   the item's place and its game side, and the item's own facts as the
//!   search holds them — socketed or not, and its stack with the class
//!   table's word for it (`stack_of`). The search decides none of it, and
//!   of a stack whose class is not established says only that: the class's
//!   own reason and hint, on `undecided(class)`, say why and what may
//!   settle it.
//!   An item no listing state covers is undecided as its price is, a
//!   removed one lacks it, and a stash item whose tab's visibility the
//!   listing state does not know is uncovered with that reason.
//! - **Whether an item's tab is public** (`tab.public`) is the listing
//!   state's visibility of its place: where no listing says, it is
//!   undecided with the cause and the stash list's hint, never the
//!   absence a character's item has (C93, `eval.rs`).

use std::collections::{BTreeSet, HashMap, HashSet};

use acquisition_plan::listing::{
    Container, Effective, Frame, GameSide, Listing, ListingError, Obstacle, Visibility, resolve,
};
use acquisition_plan::price::PriceTarget;
use acquisition_plan::site::{self, Classes, Site, Stack, Undecided};
use acquisition_store::corpus::LocationRow;
use acquisition_store::{AnnotationRow, Annotations, PricingFrame, Store, UnreadableRow};
use serde::Serialize;

pub use acquisition_plan::currency::CURRENCY_TABLE_VERSION;
pub use acquisition_plan::game_side::NOTE_PARSER_VERSION;

use crate::class::Classed;
use crate::corpus::{Split, timed};
use crate::derive::{Facts, Part, Unread};
use crate::error::SearchError;

/// C93's closed list of reasons: the kind a count tallies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceGap {
    /// A row that cannot be read sits where it could decide (C81).
    Unresolved,
    /// The item's note is no string, where the index could see one.
    NoteUnread,
    /// The game's text would decide were its tab public, and no listing
    /// says whether it is.
    Visibility,
    /// No listing state covered the item's place.
    Uncovered,
    /// The price's amount or lot is written longer than the search reads.
    NumberUnread,
}

impl PriceGap {
    /// What was unread, as a reason and a tally name it (`eval::reason`).
    pub fn unread(self) -> &'static str {
        match self {
            PriceGap::Unresolved => "the price: a row that could decide cannot be read",
            PriceGap::NoteUnread => "the price: the note cannot be read",
            PriceGap::Visibility => "the price: whether the game states its text is not known",
            PriceGap::Uncovered => "the price: no listing state covers the item's league",
            PriceGap::NumberUnread => "the price's number",
        }
    }

    /// What might resolve it — never a guarantee (C93): the intent file
    /// for a row, the body for a note, and for a number the search's own
    /// rule, which no refresh and no rewrite of the row within the rule
    /// changes. Said in the request's words, the read by its name, which
    /// each surface spells (C143).
    pub fn hint(self) -> &'static str {
        match self {
            PriceGap::Unresolved => {
                "a refresh will not help; the item's price show names the row, and a build that reads it or a rewrite of it resolves the price"
            }
            PriceGap::NoteUnread => crate::eval::UNREAD_HINT,
            PriceGap::Visibility => TAB_PUBLIC_HINT,
            PriceGap::Uncovered => {
                "a refresh of the realm's stash list would give its leagues a listing state; the item's price show resolves it meanwhile"
            }
            PriceGap::NumberUnread => {
                "the search reads at most ten whole digits and four decimals; a price within them is read"
            }
        }
    }
}

/// Why what the item search shows of an item is not established (C117,
/// C93's closed list): the plan's rule's reasons, and an item no listing
/// state covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SiteGap {
    Realm,
    Stack,
    StackUnread,
    StackClassUnread,
    NoteUnread,
    NoteRatio,
    NoteSkip,
    TabRatio,
    TabSkip,
    TabInvalid,
    Substash,
    /// No listing state covers the item's place.
    Uncovered,
}

impl SiteGap {
    /// The rule's reason as the search's kind of one.
    fn of(why: Undecided) -> SiteGap {
        match why {
            Undecided::Realm => SiteGap::Realm,
            Undecided::Stack => SiteGap::Stack,
            Undecided::StackUnread => SiteGap::StackUnread,
            Undecided::StackClassUnread => SiteGap::StackClassUnread,
            Undecided::NoteUnread => SiteGap::NoteUnread,
            Undecided::NoteRatio => SiteGap::NoteRatio,
            Undecided::NoteSkip => SiteGap::NoteSkip,
            Undecided::TabRatio => SiteGap::TabRatio,
            Undecided::TabSkip => SiteGap::TabSkip,
            Undecided::TabInvalid => SiteGap::TabInvalid,
            Undecided::Substash => SiteGap::Substash,
        }
    }

    /// What was unread, as a reason and a tally name it (`eval::reason`).
    pub fn unread(self) -> &'static str {
        "what the trade site's item search shows"
    }

    /// What might resolve it — never a guarantee (C93): the body for what
    /// it could not read; for a place no listing state covers, the one
    /// fact a stash list supplies, whether the tab is public, with no
    /// verdict promised; for a stack whose class is not established, the
    /// class's own hint, never one of its own; and for the rest nothing
    /// the store holds.
    pub fn hint(self) -> &'static str {
        match self {
            SiteGap::StackUnread | SiteGap::NoteUnread => crate::eval::UNREAD_HINT,
            SiteGap::StackClassUnread => {
                "the rule reads a stack by its class, so what would establish the class comes first"
            }
            SiteGap::Uncovered => {
                "a refresh of the realm's stash list may say whether the item's tab is public, one fact the answer needs; the rest of the rule still decides"
            }
            SiteGap::Realm
            | SiteGap::Stack
            | SiteGap::NoteRatio
            | SiteGap::NoteSkip
            | SiteGap::TabRatio
            | SiteGap::TabSkip
            | SiteGap::TabInvalid
            | SiteGap::Substash => {
                "a refresh will not help: the captured evidence does not establish what the site's item search shows of such an item"
            }
        }
    }
}

/// What might say whether an item's tab is public, where no listing
/// does: the price's hint where that decides it, and `tab.public`'s.
pub(crate) const TAB_PUBLIC_HINT: &str =
    "a refresh of the realm's stash list may say whether the item's tab is public";

/// Why `site` is undecided where no listing state covers the item: no
/// frame takes its place, or no listing of its tab was received, so
/// whether the tab is public is not known.
const UNCOVERED: &str = "no stash or character list received lists where the item lies, so whether its tab is public is not known";

/// What the seller's item search on the trade site shows of an item
/// (C117), as the plan's rule answered: `search`, `none`, undecided with
/// its reason, or nothing, where the item is no longer in the stash.
#[derive(Debug, Clone, PartialEq)]
pub enum Sited {
    Search,
    None,
    Open(Unread),
    Removed,
}

impl Sited {
    /// The field's value: `search` or `none`; none where undecided or
    /// removed.
    pub fn word(&self) -> Option<&'static str> {
        match self {
            Sited::Search => Site::Search.word(),
            Sited::None => Site::None.word(),
            Sited::Open(_) | Sited::Removed => None,
        }
    }

    /// Why it is not established, when it is not.
    pub fn unread(&self) -> Option<&Unread> {
        match self {
            Sited::Open(unread) => Some(unread),
            Sited::Search | Sited::None | Sited::Removed => None,
        }
    }

    fn open(gap: SiteGap, problem: &str) -> Sited {
        Sited::Open(Unread {
            part: Part::Site(gap),
            problem: problem.to_string(),
            line: None,
            name: None,
            socket: None,
        })
    }

    /// An item no listing state covers.
    pub(crate) fn uncovered() -> Sited {
        Sited::open(SiteGap::Uncovered, UNCOVERED)
    }

    /// The plan's rule over `facts`, or uncovered where the listing state
    /// gave none.
    fn of(facts: Option<site::Facts<'_>>) -> Sited {
        match facts.map(|facts| site::of(&facts).site) {
            Some(Site::Search) => Sited::Search,
            Some(Site::None) => Sited::None,
            Some(Site::Undecided(why)) => Sited::open(SiteGap::of(why), why.reason()),
            None => Sited::uncovered(),
        }
    }
}

/// An item's stack as the plan's rule reads it: none where the body gives
/// no stack size, unread where the size could not be read; and else a
/// stack of the classes the table gives it, or, where the class is not
/// established for any cause, of no class, the causes never told apart.
pub(crate) fn stack_of<'a>(
    mut unread: impl Iterator<Item = &'a Unread>,
    stack: Option<i64>,
    class: &'a Classed,
) -> Stack<'a> {
    let stack_size = |part: &Part| matches!(part, Part::Field(field) if field == "stackSize");
    if unread.any(|u| u.part == Part::Body || stack_size(&u.part)) {
        return Stack::Unread;
    }
    if stack.is_none() {
        return Stack::No;
    }
    // the class's own names: an empty list, which no table answer gives,
    // is no class either
    let classes = match class {
        Classed::Is(_) | Classed::All(_) => Classes::new(class.names()),
        Classed::Among { .. }
        | Classed::Open(_)
        | Classed::BaseUnread
        | Classed::FrameUnread { .. }
        | Classed::BestiaryUnread { .. } => None,
    };
    classes.map_or(Stack::ClassOpen, Stack::Of)
}

/// What an item is priced as (C81), as the listing state answered.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Priced {
    /// The effective statement carries a price.
    Is(Box<PriceOf>),
    /// Resolved, and no price: `none`, `no_price` or `skip`.
    None { kind: String, why: String },
    /// Not established: why, in the deriver's shape of a reason.
    Open(Unread),
}

/// A price an item carries.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PriceOf {
    /// `exact` or `negotiable`.
    pub kind: String,
    /// The number the price states — a decimal, or a ratio's `wanted` —
    /// where it is within the search's rule for numbers; none where it is
    /// not, and `amount_unread` says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_unread: Option<Unread>,
    /// A ratio's lot, within the rule; a decimal price has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lot_unread: Option<Unread>,
    /// The currency table's tag (C68).
    pub currency: String,
    /// The price as the listing state prints it: `5 chaos`, `2/3 divine b/o`.
    pub text: String,
    /// `game` or `manual`.
    pub side: &'static str,
    /// The target the statement came from: `item/<id>`, `tab/pc/<id>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The listing state's sentence naming the winner and the rule.
    pub why: String,
    /// What the order `price` compares of it, kept from the typed amount
    /// where the price is joined ([`Priced::read`]); none where its amount
    /// or its lot is past the search's rule for numbers, and the price is
    /// unread to the order as to `price.amount`. Out of every answer, and
    /// a function of the amount `text` prints, so two prices are equal
    /// or not as they were without it.
    #[serde(skip)]
    pub(crate) order: Option<PriceOrder>,
}

/// A price as the order `price` compares it (`answer.rs`,
/// [`crate::answer::ORDER_WORDS`]): its currency's place among the
/// currency table's rows, then the amount for one item as a fraction of
/// whole numbers — a decimal's ten-thousandths over ten thousand, a
/// lot's `wanted` over its `lot` — so `1.5` and `3/2` are one amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PriceOrder {
    currency: usize,
    num: u64,
    den: u64,
}

impl PriceOrder {
    /// The currency's place among the currency table's rows, past every
    /// row where the table lacks it.
    pub(crate) fn currency(&self) -> usize {
        self.currency
    }

    /// The two amounts for one item compared by cross-products. A price
    /// is ordered only within the search's rule for numbers
    /// (`exact::reads`: ten whole digits and four decimals), so a
    /// numerator is under 10^14 and a denominator under 10^10, and each
    /// product under 10^24; any two `u64` multiply within `u128` all the
    /// same, so no product wraps.
    pub(crate) fn amount_cmp(&self, other: &PriceOrder) -> std::cmp::Ordering {
        (u128::from(self.num) * u128::from(other.den))
            .cmp(&(u128::from(other.num) * u128::from(self.den)))
    }
}

/// What an item gives the order `price`: its price as compared, none, or
/// one not read — a price not established, or an amount or a lot past
/// the rule for numbers.
pub(crate) enum PriceRank {
    Read(PriceOrder),
    Unpriced,
    Unread,
}

fn unread(gap: PriceGap, problem: impl Into<String>) -> Unread {
    Unread {
        part: Part::Price(gap),
        problem: problem.into(),
        line: None,
        name: None,
        socket: None,
    }
}

/// A price's number under the crate's rule (`exact::reads`): the float
/// the parser reads a typed bound as, or why it is not one.
fn number(text: &str, what: &str) -> (Option<f64>, Option<Unread>) {
    if crate::exact::reads(text) {
        (text.parse().ok(), None)
    } else {
        (
            None,
            Some(unread(
                PriceGap::NumberUnread,
                format!("the {what} `{text}` is written longer than the search reads a number"),
            )),
        )
    }
}

impl Priced {
    pub(crate) fn open(gap: PriceGap, problem: impl Into<String>) -> Priced {
        Priced::Open(unread(gap, problem))
    }

    /// A removed item's: resolved, and no price — an item not in the
    /// stash has no listing state (`corpus.rs`).
    pub(crate) fn removed() -> Priced {
        Priced::None {
            kind: "removed".to_string(),
            why: "the item is no longer where it was, so no listing state prices it".to_string(),
        }
    }

    pub(crate) fn uncovered() -> Priced {
        Priced::open(
            PriceGap::Uncovered,
            "no listing state covers this item's league, so its price was not resolved",
        )
    }

    /// The listing state's effective price read as the search's answer:
    /// an item listing's, its own target the subject's.
    fn of(listing: &Listing) -> Priced {
        Priced::read(
            &listing.subject.target,
            &listing.effective,
            &listing.game,
            listing.visibility(),
            listing.manual_problem.as_deref(),
        )
    }

    /// An item's effective price read as the search's answer, from its
    /// own target, the parts of its listing that say it and its place's
    /// visibility. The reason an item is unresolved is worded here from
    /// the listing's parts, never copied from its sentence, which names
    /// the item's own address: a row shows the same reason on an item and
    /// on its copy (the cross-checks, transformation 10).
    fn read(
        own: &PriceTarget,
        effective: &Effective,
        game: &GameSide,
        visibility: Visibility,
        manual_problem: Option<&str>,
    ) -> Priced {
        match Obstacle::of(own, game, effective, visibility) {
            Some(Obstacle::Note) => {
                return Priced::open(
                    PriceGap::NoteUnread,
                    "the note cannot be read: it is no string, and a note would decide",
                );
            }
            Some(Obstacle::Visibility(why)) => {
                let what = match &effective.from {
                    Some(from) if from != own => "its tab's name",
                    _ => "its note",
                };
                let unread = if game.note_unread {
                    "; if the tab is public, the note still cannot be read"
                } else {
                    ""
                };
                return Priced::open(
                    PriceGap::Visibility,
                    format!(
                        "{}, so whether the game states {what} is not known{unread}",
                        why.words()
                    ),
                );
            }
            Some(Obstacle::Row) => {
                let place = match &effective.from {
                    Some(from) if from != own => from.to_string(),
                    _ => "the item".to_string(),
                };
                // the listing says `the row on <target> cannot be read: <why>`;
                // the why is what a reader needs beside the place
                let detail = manual_problem
                    .and_then(|p| p.split_once("cannot be read: "))
                    .map(|(_, why)| format!(" ({why})"))
                    .unwrap_or_default();
                return Priced::open(
                    PriceGap::Unresolved,
                    format!("the row on {place} cannot be read{detail} and would decide"),
                );
            }
            None => {}
        }
        let Some(price) = &effective.price else {
            return Priced::None {
                kind: effective.kind.clone(),
                why: effective.why.clone(),
            };
        };
        use acquisition_plan::price::Amount;
        // the canonical text, read as the parser reads a typed bound: one
        // float for one decimal (`exact.rs`), and none past the rule
        let ((amount, amount_unread), (lot, lot_unread)) = match price.amount {
            Amount::Decimal { .. } => (number(&price.amount.to_string(), "amount"), (None, None)),
            Amount::Ratio { wanted, lot } => (
                number(&wanted.to_string(), "amount"),
                match number(&lot.to_string(), "lot") {
                    (Some(_), None) => (Some(lot), None),
                    (_, unread) => (None, unread),
                },
            ),
        };
        // the order's key, from the typed amount and within the rule alone
        let (num, den) = match price.amount {
            Amount::Decimal { ten_thousandths } => (ten_thousandths, 10_000),
            Amount::Ratio { wanted, lot } => (wanted, lot),
        };
        let order = (amount_unread.is_none() && lot_unread.is_none()).then(|| PriceOrder {
            currency: currency_tags()
                .iter()
                .position(|tag| *tag == price.currency)
                .unwrap_or(usize::MAX),
            num,
            den,
        });
        Priced::Is(Box::new(PriceOf {
            kind: effective.kind.clone(),
            amount,
            amount_unread,
            lot,
            lot_unread,
            currency: price.currency.clone(),
            text: effective.to_string(),
            side: effective.side_word(),
            from: effective.from.as_ref().map(ToString::to_string),
            why: effective.why.clone(),
            order,
        }))
    }

    pub fn price(&self) -> Option<&PriceOf> {
        match self {
            Priced::Is(price) => Some(price.as_ref()),
            Priced::None { .. } | Priced::Open(_) => None,
        }
    }

    /// What the order `price` compares of the item ([`PriceRank`]).
    pub(crate) fn rank(&self) -> PriceRank {
        match self {
            Priced::Is(price) => match price.order {
                Some(order) => PriceRank::Read(order),
                None => PriceRank::Unread,
            },
            Priced::None { .. } => PriceRank::Unpriced,
            Priced::Open(_) => PriceRank::Unread,
        }
    }

    /// Why the price is not established, when it is not.
    pub fn unread(&self) -> Option<&Unread> {
        match self {
            Priced::Open(unread) => Some(unread),
            Priced::Is(_) | Priced::None { .. } => None,
        }
    }
}

/// The (realm, league) pairs a set of locations names: every stash tab's,
/// and every character's that has one. A league-less character is carried
/// by the snapshot of every league of its realm, so it needs no pair of
/// its own — unless its realm names none, and then one snapshot under the
/// empty league name, which no tab has, carries the realm's league-less
/// characters and nothing else (the module doc).
pub(crate) type Leagues = BTreeSet<(String, String)>;

pub(crate) fn leagues<'a>(locations: impl IntoIterator<Item = &'a LocationRow> + Clone) -> Leagues {
    let mut leagues: Leagues = locations
        .clone()
        .into_iter()
        .filter_map(|l| l.league.clone().map(|league| (l.realm.clone(), league)))
        .collect();
    for l in locations
        .into_iter()
        .filter(|l| l.kind == "character" && l.league.is_none())
    {
        if !leagues.iter().any(|(realm, _)| *realm == l.realm) {
            leagues.insert((l.realm.clone(), String::new()));
        }
    }
    leagues
}

/// The (realm, league) pairs one item's price is read for: its league,
/// or, where it has none, every league its realm holds, as [`leagues`]
/// gives them over that realm's locations.
pub(crate) fn leagues_of_one(
    store: &Store,
    realm: &str,
    league: Option<&str>,
) -> Result<Leagues, SearchError> {
    let named: Vec<String> = match league {
        Some(league) => vec![league.to_string()],
        None => {
            let held = store.leagues_held(realm).map_err(SearchError::store)?;
            let named: Vec<String> = held.into_iter().filter_map(|l| l.league).collect();
            if named.is_empty() {
                vec![String::new()]
            } else {
                named
            }
        }
    };
    Ok(named.into_iter().map(|l| (realm.to_string(), l)).collect())
}

/// What the listing state says of one item: its price; whether its tab
/// is public — GGG's `metadata.public` as the listing state reads it, a
/// substash's its tab's (C80), none on a character's item (C117); and
/// what the seller's item search shows of it (C117).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Joined {
    pub(crate) price: Priced,
    pub(crate) public: TabPublic,
    pub(crate) site: Sited,
}

/// Whether an item's tab is public, as the join found it: its place's
/// visibility where a listing state lists the item, or why none does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TabPublic {
    /// The listing state's visibility of the item's place.
    Listed(Visibility),
    /// The item is no longer in the stash: no listing state lists it.
    Removed,
    /// No listing state covers the item.
    Uncovered,
}

impl TabPublic {
    /// GGG's flag as the place says it (`Place::public`): true at a
    /// public tab, false at one that is not, none otherwise.
    pub(crate) fn flag(self) -> Option<bool> {
        match self {
            TabPublic::Listed(Visibility::Public) => Some(true),
            TabPublic::Listed(Visibility::NotPublic) => Some(false),
            TabPublic::Listed(
                Visibility::NoStash | Visibility::Folder | Visibility::NotKnown(_),
            )
            | TabPublic::Removed
            | TabPublic::Uncovered => None,
        }
    }
}

/// Whether two joins say the same, bit for bit: equal, and their price's
/// amount the same bits, which `==` on a number is not where it is
/// `-0.0` or a NaN. Where a location holds each distinct join once.
pub(crate) fn exactly(a: &Joined, b: &Joined) -> bool {
    let amount = |joined: &Joined| match &joined.price {
        Priced::Is(price) => price.amount.map(f64::to_bits),
        _ => None,
    };
    a == b && amount(a) == amount(b)
}

impl Joined {
    /// An item no listing state covers.
    pub(crate) fn uncovered() -> Joined {
        Joined {
            price: Priced::uncovered(),
            public: TabPublic::Uncovered,
            site: Sited::uncovered(),
        }
    }

    /// An item no longer in the stash: no listing state prices it.
    pub(crate) fn removed() -> Joined {
        Joined {
            price: Priced::removed(),
            public: TabPublic::Removed,
            site: Sited::Removed,
        }
    }
}

/// One item as the join asks it: its id, whether it is removed and
/// whether it is socketed in an item, its raw note and whether the store
/// could read it, and its stack as the plan's rule reads it
/// ([`stack_of`]).
#[derive(Debug, Clone)]
pub(crate) struct Asked<'a> {
    pub(crate) id: crate::corpus::IdText<'a>,
    pub(crate) removed: bool,
    pub(crate) socketed: bool,
    pub(crate) note: Option<&'a str>,
    pub(crate) note_unread: bool,
    pub(crate) stack: Stack<'a>,
}

/// The price, tab `public` and what the site shows of one item at the
/// location `block` names (its range that item alone), asked as `asked`
/// says: [`join_blocks`] over the one block, none carried.
pub(crate) fn join_one(
    store: &Store,
    intent: &Annotations,
    leagues: &Leagues,
    block: Block<'_>,
    asked: Asked<'_>,
) -> Result<Joined, SearchError> {
    let mut joined = None;
    join_blocks(
        store,
        intent,
        leagues,
        std::slice::from_ref(&block),
        None,
        |_| asked.clone(),
        |_, column| joined = column.and_then(|c| c.distinct.into_iter().next()),
        &mut None,
    )?;
    // a block that was no candidate is never carried
    Ok(joined.unwrap_or_else(Joined::uncovered))
}

/// One location's prices, as its placement holds them: each distinct
/// join once, and each item's by its place there.
#[derive(Debug, Default)]
pub(crate) struct Column {
    pub(crate) distinct: Vec<Joined>,
    pub(crate) of: Box<[u32]>,
}

impl Column {
    /// How many of the last distinct joins a join is compared with
    /// before it is held as another: a location's items share few prices,
    /// and one held twice is the same answer.
    const LOOKED_BACK: usize = 8;

    /// The column of `joined`, in order: a join that is the same, bit for
    /// bit ([`exactly`]), as one of the last few held is that one.
    pub(crate) fn of(joined: impl ExactSizeIterator<Item = Joined>) -> Column {
        let mut distinct: Vec<Joined> = Vec::new();
        let mut of = Vec::with_capacity(joined.len());
        for one in joined {
            let from = distinct.len().saturating_sub(Self::LOOKED_BACK);
            let at = match distinct[from..].iter().rposition(|d| exactly(d, &one)) {
                Some(at) => from + at,
                None => {
                    distinct.push(one);
                    distinct.len() - 1
                }
            };
            of.push(at as u32);
        }
        distinct.shrink_to_fit();
        Column {
            distinct,
            of: of.into_boxed_slice(),
        }
    }

    /// The join of the item at `at`.
    #[inline]
    pub(crate) fn get(&self, at: u32) -> &Joined {
        &self.distinct[self.of[at as usize] as usize]
    }
}

/// What a location's prices rested on (`corpus.rs`, how each holding was
/// made): the frame that took it, by its realm and league, and what the
/// plan's reading of its container there is a function of
/// (`Frame::container`): a tab's row and its parent tab's, every column
/// the frame reads of each, as the store digests them
/// (`Store::pricing_tabs_digested`); a character's id and whether it has
/// a league. An item's price is a function of its id, its note, its
/// container's reading and the frame's rows alone (`Frame::item_in`), so
/// where this and the rows stand its prices do, and no frame is read to
/// say so (`roadmap/briefs/layout-4t.md`, decision 2). Held as the
/// SHA-256 of its parts, so a corpus keeps 32 bytes a location of it and
/// no allocation (the corpus layout's decision 11): two that differ are
/// told apart but where the digest collides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rested([u8; 32]);

impl Rested {
    fn of(realm: &str, league: &str, parts: &[&[u8]]) -> Rested {
        use sha2::Digest as _;
        let mut hasher = sha2::Sha256::new();
        // each part by its length, so no two run together
        for part in [realm.as_bytes(), league.as_bytes()].iter().chain(parts) {
            hasher.update((part.len() as u64).to_le_bytes());
            hasher.update(part);
        }
        Rested(hasher.finalize().into())
    }

    /// A tab's, of its row's digest and its parent's, none where it has
    /// no parent tab live in the frame.
    fn tab(realm: &str, league: &str, row: &[u8; 32], parent: Option<&[u8; 32]>) -> Rested {
        Rested::of(
            realm,
            league,
            &[b"stash", row, parent.map_or(&b""[..], |p| &p[..])],
        )
    }

    /// A character's, of its id and whether its listing gave a league.
    fn character(realm: &str, league: &str, id: &str, leagueless: bool) -> Rested {
        Rested::of(
            realm,
            league,
            &[b"character", id.as_bytes(), &[u8::from(leagueless)]],
        )
    }
}

/// The intent's rows a join priced with, as values: every buyout the
/// account holds, which every frame reads whole (`PricingFrame`), read
/// once a join. Its revision is no evidence that they stand, since two
/// intent files can share one.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct FrameRows {
    buyouts: Vec<AnnotationRow>,
    unreadable: Vec<UnreadableRow>,
}

/// One location's items as a join is asked of them: the location by its
/// coordinate, its items' place in the join's items, and, where an
/// earlier corpus's items stand for it (`corpus.rs`, a candidate), what
/// their prices rested on there.
pub(crate) struct Block<'a> {
    pub(crate) realm: &'a str,
    pub(crate) kind: &'a str,
    pub(crate) id: &'a str,
    pub(crate) league: Option<&'a str>,
    pub(crate) range: std::ops::Range<usize>,
    pub(crate) was: Option<Option<Rested>>,
}

/// What a join made beside the prices it put: what each block's prices
/// rest on now, none where no frame takes it; whether each was carried;
/// and the intent's rows it priced with.
pub(crate) struct Joining {
    pub(crate) rested: Vec<Option<Rested>>,
    pub(crate) carried: Vec<bool>,
    pub(crate) rows: FrameRows,
}

/// How many blocks one narrowed frame is read for: a frame of so many
/// tabs, with their parents, is a batch beside the corpus, never the
/// league (`roadmap/briefs/layout-4t.md`, decision 4).
const BATCH: usize = 1024;

/// The price and tab `public` of each item of `blocks`, a block at a
/// time (the module doc), each asked of through `asked` by its place
/// among the blocks' ranges, and each block's put through `put` as the
/// column its placement holds: none where it was carried.
///
/// A block is taken by one frame of `leagues`, the one the store's
/// pricing read would list it in: a tab by its realm and league, where it
/// is a live tab there; a character by its realm and league, or by the
/// first league of its realm where it has none, where it is live. The
/// intent's buyout rows are read once. Each tab of a league a block is
/// taken in is read as its digest (`Store::pricing_tabs_digested`), and
/// what a block's prices rest on is made from it ([`Rested`]). A
/// candidate block whose earlier prices rested on the same, the rows
/// equal to `earlier`, is carried and none of its items asked; every
/// other taken block is priced, its live items each asked of a frame
/// narrowed to it (`Store::narrow_pricing_frame`), [`BATCH`] blocks a
/// frame, made into the plan's maker and released before the next: so a
/// frame is read for what is priced again (`roadmap/briefs/layout-4t.md`,
/// decision 2). What a frame is but its locations, the listings' bases,
/// is read once a league (`Store::pricing_frame_head`), never once a
/// batch. Every league is read once at least, so a frame that cannot be read
/// or made refuses the join as the whole snapshot of its league would; a
/// damaged tab row refuses at its digest. A block no frame takes is
/// uncovered, and carried where it was so before. A removed item's price
/// is removed. The reads are added to `split` where one is held as
/// `pricing_read`, every price made and every reading compared as
/// `pricing_resolve`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn join_blocks<'a>(
    store: &Store,
    intent: &Annotations,
    leagues: &Leagues,
    blocks: &[Block<'_>],
    earlier: Option<&FrameRows>,
    asked: impl Fn(usize) -> Asked<'a>,
    mut put: impl FnMut(usize, Option<Column>),
    split: &mut Option<&mut Split>,
) -> Result<Joining, SearchError> {
    let leagues: Vec<&(String, String)> = leagues.iter().collect();
    let mut joining = Joining {
        rested: vec![None; blocks.len()],
        carried: vec![false; blocks.len()],
        rows: FrameRows::default(),
    };
    let list = timed(
        split,
        |s| &mut s.pricing_read,
        || intent.list(None, Some(acquisition_store::BUYOUT_KIND)),
    )
    .map_err(|e| SearchError::store(e.into()))?;
    joining.rows = FrameRows {
        buyouts: list.rows,
        unreadable: list.unreadable,
    };
    let stand = earlier.is_some_and(|rows| *rows == joining.rows);
    // each live character's league as the store holds it, which says the
    // frames that list it: its league's, or every one of its realm's
    let mut realms: Vec<&str> = blocks
        .iter()
        .filter(|b| b.kind == "character")
        .map(|b| b.realm)
        .collect();
    realms.sort_unstable();
    realms.dedup();
    let mut characters: HashMap<(String, String), Option<String>> = HashMap::new();
    for realm in realms {
        let rows = timed(
            split,
            |s| &mut s.pricing_read,
            || store.characters(Some(realm), None),
        )
        .map_err(SearchError::store)?;
        characters.extend(rows.into_iter().map(|c| ((c.realm, c.id), c.league)));
    }
    // the frame each block is taken by, by its place in `leagues`: the
    // first that lists it
    let taken_in = |block: &Block<'_>| -> Option<usize> {
        leagues.iter().position(|(realm, league)| {
            *realm == block.realm
                && match block.kind {
                    "stash" => block.league == Some(league.as_str()),
                    "character" => characters
                        .get(&(block.realm.to_owned(), block.id.to_owned()))
                        .is_some_and(|of| of.as_ref().is_none_or(|of| of == league)),
                    _ => false,
                }
        })
    };
    let leagueless = |block: &Block<'_>| {
        characters
            .get(&(block.realm.to_owned(), block.id.to_owned()))
            .is_some_and(Option::is_none)
    };
    let mut by_league: Vec<Vec<usize>> = vec![Vec::new(); leagues.len()];
    let mut open: Vec<usize> = Vec::new();
    for (b, block) in blocks.iter().enumerate() {
        match taken_in(block) {
            Some(l) => by_league[l].push(b),
            None => open.push(b),
        }
    }
    for (l, (realm, league)) in leagues.iter().enumerate() {
        let mine = std::mem::take(&mut by_league[l]);
        // each tab block's row digest and its parent's id, and the
        // digests of the live tabs no block is, which a parent may be
        let mut row: Vec<Option<[u8; 32]>> = vec![None; mine.len()];
        let mut parent: Vec<Option<Box<str>>> = vec![None; mine.len()];
        let mut others: HashMap<Box<str>, [u8; 32]> = HashMap::new();
        {
            // sized once, never grown by its inserts (`transients.md`)
            let mut at: HashMap<&str, usize> = HashMap::with_capacity(mine.len());
            at.extend(
                mine.iter()
                    .enumerate()
                    .filter(|(_, b)| blocks[**b].kind == "stash")
                    .map(|(n, b)| (blocks[*b].id, n)),
            );
            timed(
                split,
                |s| &mut s.pricing_read,
                || {
                    store.pricing_tabs_digested(realm, league, |id, of, digest| match at.get(id) {
                        Some(&n) => {
                            row[n] = Some(digest);
                            parent[n] = of.map(Box::from);
                        }
                        None => {
                            others.insert(Box::from(id), digest);
                        }
                    })
                },
            )
            .map_err(SearchError::store)?;
            // what each taken block's prices rest on now
            for (n, &b) in mine.iter().enumerate() {
                let block = &blocks[b];
                joining.rested[b] = match block.kind {
                    "stash" => row[n].map(|digest| {
                        let parent = parent[n].as_deref().and_then(|p| {
                            at.get(p)
                                .and_then(|&m| row[m].as_ref())
                                .or_else(|| others.get(p))
                        });
                        Rested::tab(realm, league, &digest, parent)
                    }),
                    _ => Some(Rested::character(
                        realm,
                        league,
                        block.id,
                        leagueless(block),
                    )),
                };
            }
        }
        drop((row, parent, others));
        // a block no frame takes is uncovered; a candidate whose prices
        // rest on what they rested on, under rows that stand, is carried
        let mut wanted: Vec<usize> = Vec::new();
        for b in mine {
            let block = &blocks[b];
            match joining.rested[b] {
                None => open.push(b),
                Some(now) if stand && block.was == Some(Some(now)) => {
                    joining.carried[b] = true;
                    put(b, None);
                }
                Some(_) => wanted.push(b),
            }
        }
        // every league is read once at least, so one that cannot be read
        // or made refuses the join
        let batches: Vec<&[usize]> = if wanted.is_empty() {
            vec![&[]]
        } else {
            wanted.chunks(BATCH).collect()
        };
        // what the frame is but its locations, read once a league
        let mut frame = timed(
            split,
            |s| &mut s.pricing_read,
            || store.pricing_frame_head(realm, league, intent),
        )
        .map_err(SearchError::store)?;
        frame.buyouts = std::mem::take(&mut joining.rows.buyouts);
        frame.unreadable_buyouts = std::mem::take(&mut joining.rows.unreadable);
        for batch in batches {
            let (tabs, characters): (Vec<&str>, Vec<&str>) = {
                let mut tabs = Vec::with_capacity(batch.len());
                let mut characters = Vec::new();
                for &b in batch {
                    match blocks[b].kind {
                        "stash" => tabs.push(blocks[b].id),
                        _ => characters.push(blocks[b].id),
                    }
                }
                (tabs, characters)
            };
            timed(
                split,
                |s| &mut s.pricing_read,
                || store.narrow_pricing_frame(&mut frame, &tabs, &characters),
            )
            .map_err(SearchError::store)?;
            timed(
                split,
                |s| &mut s.pricing_resolve,
                || -> Result<(), SearchError> {
                    let taker = Taker::of(&frame)?;
                    for &b in batch {
                        let block = &blocks[b];
                        if !taker.takes_at(block.realm, block.kind, block.league, block.id) {
                            joining.rested[b] = None;
                            open.push(b);
                            continue;
                        }
                        let container = taker.maker.container(block.kind, block.id);
                        put(
                            b,
                            Some(Column::of(block.range.clone().map(|at| {
                                let asked = asked(at);
                                // an item not in the stash has no listing state
                                if asked.removed {
                                    Joined::removed()
                                } else {
                                    taker.price(asked, &container)
                                }
                            }))),
                        );
                    }
                    Ok(())
                },
            )?;
        }
        joining.rows.buyouts = std::mem::take(&mut frame.buyouts);
        joining.rows.unreadable = std::mem::take(&mut frame.unreadable_buyouts);
    }
    timed(
        split,
        |s| &mut s.pricing_resolve,
        || {
            for b in open {
                let block = &blocks[b];
                // uncovered before, and uncovered now
                joining.carried[b] = matches!(block.was, Some(None));
                if joining.carried[b] {
                    put(b, None);
                    continue;
                }
                put(
                    b,
                    Some(Column::of(block.range.clone().map(|at| {
                        if asked(at).removed {
                            Joined::removed()
                        } else {
                            Joined::uncovered()
                        }
                    }))),
                );
            }
        },
    );
    Ok(joining)
}

/// One frame's listing state, the plan's maker over it with the tabs and
/// characters it holds: what prices an item the frame takes.
struct Taker<'a> {
    frame: &'a PricingFrame,
    maker: Frame<'a>,
    tabs: HashSet<&'a str>,
    characters: HashSet<&'a str>,
}

impl<'a> Taker<'a> {
    fn of(frame: &'a PricingFrame) -> Result<Taker<'a>, SearchError> {
        Ok(Taker {
            maker: Frame::of(frame).map_err(listing_error)?,
            tabs: frame.tabs.iter().map(|t| t.id.as_str()).collect(),
            characters: frame.characters.iter().map(|c| c.id.as_str()).collect(),
            frame,
        })
    }

    /// Whether the frame's pricing read would list an item at the
    /// location `kind` `id` of `realm` and `league`: its realm the
    /// frame's, and a tab's league the frame's and the tab among the
    /// frame's tabs, or the character among the frame's characters.
    fn takes_at(&self, realm: &str, kind: &str, league: Option<&str>, id: &str) -> bool {
        realm == self.frame.realm
            && match kind {
                "stash" => league == Some(self.frame.league.as_str()) && self.tabs.contains(id),
                "character" => self.characters.contains(id),
                _ => false,
            }
    }

    /// A live item's price, its tab's `public` and what the item search
    /// shows of it, asked of its id, its container's reading, its raw note
    /// and its stack.
    fn price(&self, asked: Asked<'_>, container: &Container) -> Joined {
        let id: &str = &asked.id;
        let listed = self
            .maker
            .item_in(id, container, asked.note, asked.note_unread);
        let judged = &listed.judged;
        let own = PriceTarget::Item { id: id.to_string() };
        let visibility = container.visibility();
        Joined {
            price: Priced::read(
                &own,
                &judged.effective,
                &judged.game,
                visibility,
                judged.manual_problem.as_deref(),
            ),
            public: TabPublic::Listed(visibility),
            site: Sited::of(site::Facts::of(
                self.maker.realm(),
                &container.location,
                container.parent_type.as_deref(),
                &judged.game,
                self.maker.table(),
                asked.socketed,
                asked.stack,
            )),
        }
    }
}

/// What the reference join holds of one item the listing state lists:
/// its price and tab's `public`, and the listing's reading of its place
/// and game side, from which what the item search shows of it is asked
/// once the item's own facts are beside it ([`of_item`]).
pub(crate) struct Listed {
    price: Priced,
    /// Its place's visibility ([`Listing::visibility`]).
    visibility: Visibility,
    realm: site::Realm,
    location: Option<PriceTarget>,
    parent_type: Option<String>,
    game: GameSide,
    /// The currency table the listing state read its texts by.
    table: &'static acquisition_plan::currency::CurrencyTable,
}

/// The reference the tests hold a corpus to (C98, `Corpus::derived_fresh`):
/// the prices of every item the listing state of these leagues covers, by
/// item id, each with its tab's `public` and its listing's reading of its
/// place, from one whole pricing snapshot and one `resolve` per pair, read
/// as the pricing CLI reads them. An item two snapshots list — a
/// league-less character's — keeps the first answer, which is the same
/// answer.
pub(crate) fn join_by_snapshots(
    store: &Store,
    intent: &Annotations,
    leagues: &Leagues,
) -> Result<HashMap<String, Listed>, SearchError> {
    let mut prices = HashMap::new();
    let table = acquisition_plan::currency::table()
        .map_err(|e| listing_error(ListingError::Currency(e)))?;
    for (realm, league) in leagues {
        let snapshot = store
            .pricing_snapshot(realm, league, intent)
            .map_err(SearchError::store)?;
        let report = resolve(&snapshot).map_err(listing_error)?;
        // a substash's tab's type, by the tab's target, from the report's
        // own listing of each tab
        let types: std::collections::BTreeMap<&PriceTarget, &str> = report
            .listings
            .iter()
            .filter_map(|l| Some((&l.subject.target, l.subject.tab_type.as_deref()?)))
            .collect();
        for listing in report.listings.iter().filter(|l| l.subject.is_item()) {
            let PriceTarget::Item { id } = &listing.subject.target else {
                continue;
            };
            let location = listing.subject.location.clone();
            let parent_type = match &location {
                Some(PriceTarget::Substash { realm, parent, .. }) => types
                    .get(&PriceTarget::Tab {
                        realm: *realm,
                        id: parent.clone(),
                    })
                    .map(|t| t.to_string()),
                _ => None,
            };
            prices.entry(id.clone()).or_insert_with(|| Listed {
                price: Priced::of(listing),
                visibility: listing.visibility(),
                realm: report.header.realm,
                location,
                parent_type,
                game: listing.game.clone(),
                table,
            });
        }
    }
    Ok(prices)
}

/// An item's price from the reference join, or the reason it has none,
/// with its tab's `public` where the listing state lists it and what the
/// item search shows of it, asked of the item's own facts and stack.
pub(crate) fn of_item(
    prices: &mut HashMap<String, Listed>,
    facts: &Facts,
    stack: Stack<'_>,
) -> Joined {
    let Some(listed) = prices.remove(facts.id.as_str()) else {
        return Joined::uncovered();
    };
    let site = Sited::of(listed.location.as_ref().and_then(|location| {
        site::Facts::of(
            listed.realm,
            location,
            listed.parent_type.as_deref(),
            &listed.game,
            listed.table,
            facts.socketed_in.is_some(),
            stack,
        )
    }));
    Joined {
        price: listed.price,
        public: TabPublic::Listed(listed.visibility),
        site,
    }
}

/// The intent file's revision, as the basis names it (C98).
pub(crate) fn intent_revision(intent: &Annotations) -> Result<i64, SearchError> {
    intent.revision().map_err(|e| {
        SearchError::store(anyhow::Error::new(e).context("reading your prices and policy"))
    })
}

fn listing_error(e: ListingError) -> SearchError {
    match e {
        ListingError::Currency(e) => SearchError::scope(
            "currency_table",
            format!("the currency table this build ships does not load: {e}"),
        ),
        ListingError::UnknownRealm { realm } => SearchError::scope(
            "realm_unknown",
            format!("`{realm}` is no realm the pricing area knows"),
        ),
    }
}

/// The legal values of `price.currency`: the currency table's tags, in the
/// table's order; empty where the table does not load, which `bind.rs`
/// says instead of offering nothing.
pub(crate) fn currency_tags() -> &'static [&'static str] {
    static TAGS: std::sync::LazyLock<Vec<&'static str>> = std::sync::LazyLock::new(|| {
        acquisition_plan::currency::table()
            .map(|table| table.rows().iter().map(|c| c.tag.as_str()).collect())
            .unwrap_or_default()
    });
    &TAGS
}

/// The legal values of `price.side` (C117): who set the effective price,
/// as the listing state words it (`Effective::side_word`).
pub(crate) fn sides() -> &'static [&'static str] {
    &["game", "manual"]
}

/// The legal values of `site` (C117): what the seller's item search shows
/// of an item, as the plan's rule words it (`Site::word`).
pub(crate) fn sites() -> &'static [&'static str] {
    &["search", "none"]
}

/// Every reason `site` is undecided, as a row says it: the plan's rule's,
/// then an item no listing state covers.
pub(crate) fn site_reasons() -> Vec<&'static str> {
    Undecided::ALL
        .iter()
        .map(|why| why.reason())
        .chain([UNCOVERED])
        .collect()
}

/// Whether the currency table loads, said as `bind.rs` says it of a closed
/// set whose list is a table's.
pub(crate) fn currency_table() -> Result<(), String> {
    acquisition_plan::currency::table()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// What a row shows of a price term (C100): the price as printed, the side
/// that decided it and — where the statement sits above the item, on its
/// tab, substash or character — where; the item's own note or row is the
/// row's, which its id already names.
pub(crate) fn evidence(held: crate::corpus::ItemRef<'_>) -> Vec<crate::eval::Evidence> {
    use crate::eval::Evidence;
    let Some(price) = held.price().price() else {
        return Vec::new();
    };
    let own = format!("item/{}", held.id());
    let value = |name: &str, value: serde_json::Value| Evidence::Value {
        name: name.to_string(),
        value,
    };
    let mut shows = vec![
        value("price", serde_json::Value::from(price.text.as_str())),
        value("price.side", serde_json::Value::from(price.side)),
    ];
    if let Some(from) = price.from.as_ref().filter(|from| **from != own) {
        shows.push(value("price.from", serde_json::Value::from(from.as_str())));
    }
    shows
}

// ---- the kept form (`kept.rs`) ------------------------------------------------------------------

crate::kept::keep_enum!(PriceGap {
    Unresolved = 0,
    NoteUnread = 1,
    Uncovered = 2,
    NumberUnread = 3,
    Visibility = 4,
});

crate::kept::keep_enum!(SiteGap {
    Realm = 0,
    Stack = 1,
    StackUnread = 2,
    NoteUnread = 3,
    NoteRatio = 4,
    NoteSkip = 5,
    TabRatio = 6,
    TabSkip = 7,
    Substash = 8,
    Uncovered = 9,
    TabInvalid = 10,
    StackClassUnread = 11,
});
