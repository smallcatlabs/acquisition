//! What the seller's item search on the trade site shows of an item from
//! its place (C117): `search`, `none`, or undecided with its reason, by
//! the rule the captured evidence establishes and by nothing else. One
//! pure function, [`of`], over a small struct of facts, [`Facts`], which
//! every caller fills from the listing state's reading of the item's
//! place ([`Facts::of`]) and from what it holds of the item itself: the
//! search fills it in both of its joins, the stack's class its own (the
//! class table is the search's, and this crate links no search).
//!
//! # Rulings held here
//!
//! - **C117** (`site` says what the seller's item search shows of an
//!   item, by the captured rule alone): the rule is [`RULES`], twelve rows
//!   in order, the first that speaks deciding; each names the claims of
//!   `docs/design/trade-ground-truth.md` it rests on in its doc, and a row
//!   where the claims are silent answers undecided with its reason
//!   ([`Undecided`]). The game's side of a listing is read, never a hand
//!   row and never the effective price, and a forum post is never seen
//!   (T6): nothing here carries one.
//!
//! # As built
//!
//! - **The rule was captured on PC's Standard**, from the site's search of
//!   one seller's items joined against the account's facts of the same
//!   days; it is applied to the tab's and the item's facts as they were
//!   last fetched, and to PoE1's three realms alike, one site serving them
//!   (T4). PoE2's site was not read.
//! - **A stack is told by its class**, which the caller supplies: a
//!   stack whose every class is [`STACKABLE_CURRENCY`] is on the bulk exchange and
//!   not the item search (T26); a stack of a class the committed capture
//!   shows on the item search ([`SHOWN_STACKS`]) is taken as any item from
//!   there on; any other stack is undecided (Q10). A stack whose class is
//!   not established ([`Stack::ClassOpen`]), where the rule reaches the
//!   stack rows, is undecided with one reason whatever the cause, an
//!   earlier row answering first (a tab that is not public is `none`):
//!   the class's own reason says why, and what may settle it, and this
//!   rule says neither.
//! - **A text is read once, as what it says to the site** ([`Said`]),
//!   where the facts are made: a ratio in a tab's name is told apart by
//!   type ([`game_side::tab_name_ratio`]), never by the words of an
//!   invalid reading, and only where its word reads; and a price is one
//!   the site acts on only in a word the site reads, a price in a word it
//!   is recorded not to read ([`SITE_UNREAD_WORDS`]) being a text that
//!   does not read. No row asks either question itself.
//! - **Where the listing state does not know whether the index sees a
//!   stash item's tab** ([`Visibility`]), no listing state covers its
//!   place: [`Facts::of`] gives no facts, and the caller says so as it
//!   says it of an item no listing state lists.

/// The realm a fact names, as the listing state types it: re-exported so
/// a caller fills [`Facts`] without linking the protocol crate.
pub use acquisition_protocol::realm::Realm;

use crate::currency::CurrencyTable;
use crate::game_side::{self, GamePrice, Source};
use crate::listing::{GameSide, Visibility};
use crate::price::{Amount, PriceTarget};

/// The currency words the game reads that the site is recorded not to
/// read, as the currency table tags them: T32, `~price 999 facetors`
/// listed as "No Price Set". A price in one is, for this rule, a text
/// that does not read.
pub const SITE_UNREAD_WORDS: [&str; 1] = ["facetors"];

/// The class of a stack the item search does not show: the bulk
/// exchange's (T26, the test tab's Scroll of Wisdom), as the class table
/// names it.
pub const STACKABLE_CURRENCY: &str = "Stackable Currency";

/// The classes of a stack the committed capture shows on the item search,
/// listed from a stash: `crates/acquisition-plan/reference/site-listings-2026-09-09.json`,
/// whose rows of base `Obscured Incubator` are the site's own, channel
/// `stash`. A class joins only with a capture that shows it.
pub const SHOWN_STACKS: [&str; 1] = ["Incubators"];

/// The unique tab's GGG type: a priced public one lists its pages'
/// uniques at its price (T30).
pub const UNIQUE_TAB: &str = "UniqueStash";

/// What the seller's item search shows of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    /// The item search shows it, priced or not.
    Search,
    /// The item search does not show it.
    None,
    /// The captured evidence is silent: why.
    Undecided(Undecided),
}

impl Site {
    /// The value's word, as the field spells it; none where undecided.
    pub fn word(self) -> Option<&'static str> {
        match self {
            Site::Search => Some("search"),
            Site::None => Some("none"),
            Site::Undecided(_) => None,
        }
    }
}

/// Why what the item search shows of an item is not established: one
/// reason for each row of [`RULES`] that answers undecided, and the stack
/// whose size could not be read beside the stack of an unread kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Undecided {
    /// The item is in PoE2, for which no trade site was read (T4).
    Realm,
    /// A stack of an established class the item search was not seen to
    /// show or leave out.
    Stack,
    /// The item's stack size could not be read, so whether it is a stack
    /// is not known.
    StackUnread,
    /// A stack whose class is not established, for any cause, where the
    /// rule reaches the stack rows: the class's own reason says which.
    StackClassUnread,
    /// The item's note could not be read.
    NoteUnread,
    /// The item's note is a bulk ratio: one such item was seen not listed
    /// (T19), which does not establish this one.
    NoteRatio,
    /// The item's note is `~skip`.
    NoteSkip,
    /// The tab's name is a ratio and the item's note is one the site
    /// reads as no price.
    TabRatio,
    /// The tab's name is `~skip`.
    TabSkip,
    /// The tab's name starts as a price and does not read, and is no
    /// ratio.
    TabInvalid,
    /// The item is in a substash whose tab is not a unique tab with a
    /// valid price in its name.
    Substash,
}

impl Undecided {
    /// Every reason, in the order of the rows that give them.
    pub const ALL: [Undecided; 11] = [
        Undecided::Realm,
        Undecided::Stack,
        Undecided::StackUnread,
        Undecided::StackClassUnread,
        Undecided::NoteUnread,
        Undecided::NoteRatio,
        Undecided::NoteSkip,
        Undecided::TabRatio,
        Undecided::TabSkip,
        Undecided::TabInvalid,
        Undecided::Substash,
    ];

    /// The reason in a player's words.
    pub fn reason(self) -> &'static str {
        match self {
            Undecided::Realm => "the item is in Path of Exile 2, and no trade site for it was read",
            Undecided::Stack => {
                "the item is a stack of a kind the item search was never seen to show or leave out"
            }
            Undecided::StackUnread => "the item's stack size cannot be read",
            Undecided::StackClassUnread => {
                "the item is a stack whose class is not established, and undecided(class) says why"
            }
            Undecided::NoteUnread => "the item's note cannot be read",
            Undecided::NoteRatio => {
                "the item's note is a bulk price; one such item was seen not listed, which does not establish what the item search shows of this one"
            }
            Undecided::NoteSkip => {
                "the item's note is ~skip, and what the item search shows of such an item was never read"
            }
            Undecided::TabRatio => {
                "the tab's name is a bulk price, which lists nothing, and the item's note is one the site reads as no price"
            }
            Undecided::TabSkip => {
                "the tab's name is ~skip, and what the item search shows of its items was never read"
            }
            Undecided::TabInvalid => {
                "the tab's name starts as a price the site cannot read; such a name was seen only as a bulk price, which lists nothing, so what the item search shows of this tab's items is not established"
            }
            Undecided::Substash => {
                "the item is in a page of a special tab, and the item search was read only for a unique tab priced in its name"
            }
        }
    }
}

/// Where the item lies, as the listing state reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place<'a> {
    /// On a character.
    Character,
    /// In a stash tab, or a substash: the `public` and the name of the tab
    /// the game side reads (a substash's is its tab's), and a substash's
    /// tab's GGG type.
    Tab {
        public: bool,
        name: Said,
        substash_of: Option<&'a str>,
    },
}

/// What a note or a tab's name says to the site, as the rule reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// A price the site reads: a plain amount in a word it reads.
    Price,
    /// A lot ratio in a word the site reads; in a tab's name it lists
    /// nothing (T11).
    Ratio,
    /// `~skip`.
    Skip,
    /// A text that starts as a price and does not read: the game's
    /// invalid reading, a ratio whose word does not read, or a price in a
    /// word the site is recorded not to read ([`SITE_UNREAD_WORDS`]).
    Unreadable,
    /// No price at all: no leading `~`.
    Plain,
}

impl Said {
    /// What `text`, read by the game side as `reading` from `source`, says
    /// to the site: the one place a price's word and a ratio are asked.
    pub fn of(source: Source, text: &str, reading: &GamePrice, table: &CurrencyTable) -> Said {
        let read = |currency: &str| !SITE_UNREAD_WORDS.contains(&currency);
        match reading {
            GamePrice::Exact(price) | GamePrice::Negotiable(price) => {
                match (read(&price.currency), &price.amount) {
                    (false, _) => Said::Unreadable,
                    (true, Amount::Ratio { .. }) => Said::Ratio,
                    (true, _) => Said::Price,
                }
            }
            GamePrice::Skip => Said::Skip,
            GamePrice::None => Said::Plain,
            // a tab's name is the one source the game calls a ratio
            // invalid in: told apart by type, where its word reads
            GamePrice::Invalid { .. } => match source {
                Source::TabName => match game_side::tab_name_ratio(text, table) {
                    Some(price) if read(&price.currency) => Said::Ratio,
                    Some(_) | None => Said::Unreadable,
                },
                Source::Note => Said::Unreadable,
            },
        }
    }
}

/// The item's note as the game side read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The item has none.
    Absent,
    /// The body carries one that could not be read.
    Unread,
    Read(Said),
}

/// Whether the item is a stack, and of what class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stack<'a> {
    /// The item carries no stack size.
    No,
    /// Its stack size could not be read.
    Unread,
    /// A stack whose class is not established, whatever the cause: never
    /// taken for a class, and the causes never told apart here. The rows
    /// before the stack rows read it as any stack.
    ClassOpen,
    /// A stack of the classes the item is.
    Of(Classes<'a>),
}

/// The classes a stack is, at least one: an empty list is no state of a
/// stack, so none is built ([`Classes::new`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classes<'a>(Vec<&'a str>);

impl<'a> Classes<'a> {
    /// The classes, none where `classes` is empty.
    pub fn new(classes: Vec<&'a str>) -> Option<Classes<'a>> {
        (!classes.is_empty()).then_some(Classes(classes))
    }

    /// Whether every class is one `f` holds of.
    pub fn all(&self, f: impl Fn(&str) -> bool) -> bool {
        self.0.iter().all(|class| f(class))
    }
}

/// What the rule reads of one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts<'a> {
    pub realm: Realm,
    pub place: Place<'a>,
    /// The item is socketed in another item.
    pub socketed: bool,
    pub stack: Stack<'a>,
    pub note: Note,
}

impl<'a> Facts<'a> {
    /// The facts of an item from the listing state's reading of it: the
    /// realm, its place's target (`Subject::location`), a substash's tab's
    /// type, and its game side, its texts read by `table` as the listing
    /// state read them; with what the caller holds of the item itself.
    /// The place is its [`Visibility`]'s, mapped onto [`Place`]. None
    /// where that is not known, or a folder, or a substash's tab's type is
    /// not on record: no listing state covers its place (the module doc).
    pub fn of(
        realm: Realm,
        location: &PriceTarget,
        parent_type: Option<&'a str>,
        game: &GameSide,
        table: &CurrencyTable,
        socketed: bool,
        stack: Stack<'a>,
    ) -> Option<Facts<'a>> {
        // a tab's visibility is read from its name, so where it is known
        // the name is there
        let tab = |public: bool| -> Option<Place<'a>> {
            let name = game.tab_name.as_ref()?;
            let substash_of = match location {
                PriceTarget::Substash { .. } => Some(parent_type?),
                PriceTarget::Tab { .. }
                | PriceTarget::Item { .. }
                | PriceTarget::Character { .. } => None,
            };
            Some(Place::Tab {
                public,
                name: Said::of(Source::TabName, &name.text, &name.reading, table),
                substash_of,
            })
        };
        let place = match Visibility::of(location, game, None) {
            Visibility::NoStash => Place::Character,
            Visibility::Public => tab(true)?,
            Visibility::NotPublic => tab(false)?,
            Visibility::Folder | Visibility::NotKnown(_) => return None,
        };
        let note = match (game.note_unread, &game.note) {
            (true, _) => Note::Unread,
            (false, Some(note)) => {
                Note::Read(Said::of(Source::Note, &note.text, &note.reading, table))
            }
            (false, None) => Note::Absent,
        };
        Some(Facts {
            realm,
            place,
            socketed,
            stack,
            note,
        })
    }
}

/// One row of the rule ([`RULES`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// 1. Realm `poe2`: undecided; the site read was PoE1's (T4).
    Realm,
    /// 2. On a character, or the tab not public: `none` (T1, T25).
    NotPublic,
    /// 3. Socketed in another item: `none` (T26).
    Socketed,
    /// 4. A stack whose every class is Stackable Currency: `none` (T26,
    ///    the Scroll of Wisdom). A stack that is another class too goes
    ///    on, to the other stacks' row.
    CurrencyStack,
    /// 5. A stack of a class the capture shows on the item search: taken
    ///    as an item by the rows below.
    ShownStack,
    /// 6. Any other stack: undecided (Q10).
    OtherStack,
    /// 7. The item's note unread: undecided.
    NoteUnread,
    /// 8. The item's note a ratio, or `~skip`: undecided.
    NoteRatioOrSkip,
    /// 9. The tab's name a ratio: `none` where the item has no note,
    ///    undecided where it has one the site shows as no price (T11).
    TabRatio,
    /// 10. The tab's name `~skip`, or a price that does not read and is
    ///     no ratio: undecided, whatever the item's note (T11's invalid
    ///     tab price was seen for a ratio alone).
    TabSkipOrInvalid,
    /// 11. A substash whose tab is not a unique tab with a valid price in
    ///     its name: undecided.
    Substash,
    /// 12. Otherwise: `search`, priced or not (T30, T18, T11, T29).
    Otherwise,
}

/// The rule, its rows in order: the first that speaks decides.
pub const RULES: [Rule; 12] = [
    Rule::Realm,
    Rule::NotPublic,
    Rule::Socketed,
    Rule::CurrencyStack,
    Rule::ShownStack,
    Rule::OtherStack,
    Rule::NoteUnread,
    Rule::NoteRatioOrSkip,
    Rule::TabRatio,
    Rule::TabSkipOrInvalid,
    Rule::Substash,
    Rule::Otherwise,
];

/// What one row says of an item: an answer, or that the rows below take
/// the stack as an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Is(Site),
    AsItem,
}

impl Rule {
    /// What the row says of `facts`; none where it does not speak.
    pub fn applies(self, facts: &Facts<'_>) -> Option<Step> {
        let undecided = |why| Some(Step::Is(Site::Undecided(why)));
        let none = Some(Step::Is(Site::None));
        match self {
            Rule::Realm => match facts.realm {
                Realm::Poe2 => undecided(Undecided::Realm),
                Realm::Pc | Realm::Xbox | Realm::Sony => None,
            },
            Rule::NotPublic => match facts.place {
                Place::Character | Place::Tab { public: false, .. } => none,
                Place::Tab { public: true, .. } => None,
            },
            Rule::Socketed => facts.socketed.then_some(Step::Is(Site::None)),
            Rule::CurrencyStack => match &facts.stack {
                Stack::Of(classes) if classes.all(|c| c == STACKABLE_CURRENCY) => none,
                Stack::Of(_) | Stack::No | Stack::Unread | Stack::ClassOpen => None,
            },
            Rule::ShownStack => match &facts.stack {
                Stack::Of(classes) if classes.all(|c| SHOWN_STACKS.contains(&c)) => {
                    Some(Step::AsItem)
                }
                Stack::Of(_) | Stack::No | Stack::Unread | Stack::ClassOpen => None,
            },
            Rule::OtherStack => match facts.stack {
                Stack::No => None,
                Stack::Unread => undecided(Undecided::StackUnread),
                Stack::ClassOpen => undecided(Undecided::StackClassUnread),
                Stack::Of(_) => undecided(Undecided::Stack),
            },
            Rule::NoteUnread => match facts.note {
                Note::Unread => undecided(Undecided::NoteUnread),
                Note::Absent | Note::Read(_) => None,
            },
            Rule::NoteRatioOrSkip => match facts.note {
                Note::Read(Said::Skip) => undecided(Undecided::NoteSkip),
                Note::Read(Said::Ratio) => undecided(Undecided::NoteRatio),
                Note::Read(Said::Price | Said::Unreadable | Said::Plain)
                | Note::Absent
                | Note::Unread => None,
            },
            Rule::TabRatio => match (&facts.place, facts.note) {
                (
                    Place::Tab {
                        name: Said::Ratio, ..
                    },
                    note,
                ) => match note {
                    // T11: a ratio-named tab lists nothing of its own
                    Note::Absent => none,
                    // T11: an item's own valid note lists it there
                    Note::Read(Said::Price) => None,
                    // T32: a price in a word the site does not read is
                    // one it shows as no price
                    Note::Read(Said::Ratio | Said::Skip | Said::Unreadable | Said::Plain)
                    | Note::Unread => undecided(Undecided::TabRatio),
                },
                (Place::Tab { .. } | Place::Character, _) => None,
            },
            Rule::TabSkipOrInvalid => match facts.place {
                Place::Tab {
                    name: Said::Skip, ..
                } => undecided(Undecided::TabSkip),
                // a ratio whose word reads is typed apart (`Said::Ratio`),
                // so what does not read here is no such ratio
                Place::Tab {
                    name: Said::Unreadable,
                    ..
                } => undecided(Undecided::TabInvalid),
                Place::Tab { .. } | Place::Character => None,
            },
            Rule::Substash => match &facts.place {
                Place::Tab {
                    substash_of: Some(parent),
                    name,
                    ..
                } => {
                    let priced = *name == Said::Price;
                    (!(*parent == UNIQUE_TAB && priced))
                        .then_some(Step::Is(Site::Undecided(Undecided::Substash)))
                }
                Place::Tab { .. } | Place::Character => None,
            },
            Rule::Otherwise => Some(Step::Is(Site::Search)),
        }
    }
}

/// What the rule says of an item, and the row that said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ruled {
    pub site: Site,
    pub rule: Rule,
}

/// What the seller's item search shows of an item (C117): [`RULES`]
/// walked in order over `facts`, the first row that answers deciding. A
/// stack the capture shows is taken as an item from its row on.
pub fn of(facts: &Facts<'_>) -> Ruled {
    match of_by(&RULES, facts) {
        Some(ruled) => ruled,
        // the last row answers every item that reaches it: a table that
        // lets one through is this crate's fault, not the item's (C47)
        None => unreachable!("the rule's last row answers every item"),
    }
}

/// [`of`] over any rows in any order, none where no row answers: the
/// tests' way to see that each row, and its place, is what decides.
pub(crate) fn of_by(rules: &[Rule], facts: &Facts<'_>) -> Option<Ruled> {
    let mut facts = facts.clone();
    for &rule in rules {
        match rule.applies(&facts) {
            Some(Step::Is(site)) => return Some(Ruled { site, rule }),
            Some(Step::AsItem) => facts.stack = Stack::No,
            None => {}
        }
    }
    None
}

#[cfg(test)]
#[path = "../unit/tests/site.rs"]
mod tests;
