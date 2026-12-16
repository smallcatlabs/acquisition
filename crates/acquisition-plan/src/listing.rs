//! The listing state (C69, C70, C80): what every item, tab, substash and
//! character in one (realm, league) is listed as — the manual side, the
//! game side, and their relation — resolved by one pure function,
//! [`resolve`], over a [`PricingSnapshot`]. Nothing here reads a
//! store or writes anything; every frontend renders the report through
//! `pricing.rs` (C46), under C53.
//!
//! # Rulings held here
//!
//! Each is retired, its rule and reason the comment under its id at the
//! test in `unit/tests/listing.rs` that holds it.
//!
//! - **C69** (a listing's two sides).
//! - **C70** (a priced tab covers its children).
//! - **C81** (the most specific statement wins): [`PricingSnapshot`]
//!   carries no forum post, so none is a side (T6).
//! - **C80** (the nameable tab): a map or unique substash has the game's
//!   own name and no `public`, so an item in one reads its note, then the
//!   parent's name and `public`, the substash's name reported verbatim
//!   beside it.
//!
//! # As built
//!
//! **One subject per row of the facts.** Every live tab (folders and
//! substash stubs included), every live character of the league, and
//! every live item at them gets a [`Listing`]; containers come first in
//! the snapshot's order, then items. A listing is its [`Subject`] (the
//! [`PriceTarget`] it would be priced at, plus what a line needs: name,
//! type line, stack, tab type, the container an item sits in), the two
//! sides, the relation with a sentence naming both sides, and the
//! [`Basis`] the facts came from (the fetch that last saw an item; the
//! listing that last named a tab or character). The report stamps the
//! parser and reference versions every reading was made under
//! ([`NOTE_PARSER_VERSION`], [`CURRENCY_TABLE_VERSION`]) and the snapshot's
//! bases, so a later reading of the same text can be told from a later
//! fact.
//!
//! **The manual side walks the specificity chain (C70)** and stops at the
//! first row it meets: an item's own row, then its substash's, then the
//! tab's, then the folder the tab sits in (a folder is a grouping, but a
//! row on it covers the tabs it groups the way a policy id does, C37); a
//! character item's own row, then its character's. A row on a target is
//! any `buyout` value, `skip` and `no_price` included — coverage is the
//! row's existence, never its type. The side names the row it took
//! (`from`, with `inherited` set when that is not the subject's own
//! target), its revision, when it was written and through what (C65), so
//! a `set` can cite the revision it read. A row that cannot be read (a
//! newer value schema, a malformed address) never yields to a less
//! specific one: the walk stops, `manual` is empty and `manual_problem`
//! says why — the report's `rows.unreadable` lists every such row once.
//! Rows whose realm is not the snapshot's are counted `other_realm`; valid
//! rows naming nothing in these facts (another league's item, a removed
//! tab) are listed `unmatched` — every nothing says which nothing (C53) —
//! each whole, in the manual side's shape with `from` the row's own
//! target, since an orphan is intent to look at (C35) and no listing
//! carries it; a caller holding the facts moves the first kind to
//! `other_league`, by address ([`ListingReport::place_other_leagues`]).
//!
//! **The game side is a statement only where the trade index can see it
//! (C81, T1).** For a subject in a public tab, [`game_side::read`] reads
//! the note, then the tab name C80 chooses (a top-level tab or a folder
//! child its own; a substash its parent's, its own name carried in
//! `substash_name`; a folder never), and the statement is the first that
//! reads as a price or `skip`: a note that reads as anything else — free
//! text, the dialog's empty-amount residue, an unknown word, a ratio the
//! site would refuse — has no effect and the tab applies (T18; the C++
//! app substituted the tab for a broken note, and so does the site).
//! Where there is no tab known public — a non-public tab, a character's
//! items, a tab no listing was received for, a folder, a substash whose
//! parent is not on record — the statement is `none` whatever the texts
//! say. A text that would have read as a price or `skip` is marked
//! `residue` where the site is known not to see it — a tab known not
//! public, a character — so a remove-only tab's old price is shown but
//! never a side; where that is not known it is neither. Both texts ride verbatim with their parser
//! readings beside the statement. `public` is the listing's
//! `metadata.public` being exactly `true` (absent from a listing received
//! means not public); it is `None` where there is no stash to publish,
//! and where no listing of the tab was received, so not known is never
//! read as not public (C117). [`Visibility::of`] tells those states apart
//! from what the report serializes, and every reader matches it. A note
//! the store could not read — the body carries one that is no string
//! (`ItemSnapshot::note_unread`) — is a statement of unknown content at
//! the most specific level there is, so where the game side can speak —
//! a public tab — or whether it can is not known, the effective price is
//! `unresolved` whatever the rows and the tab say, as an unreadable row
//! leaves it (C81); where it cannot — a non-public tab, a character's
//! items — the note is residue at most whatever it says, and the rows
//! decide as they would. The game side states nothing from it either way
//! and says so (`note_unread`).
//!
//! **The relation is over the two sides' presence and content.** `none`:
//! no row applies and the game states nothing, or, where a text would
//! speak and whether its tab is public is not known, that whether the
//! game states its text is not known. `manual_only` and
//! `game_only`: one side speaks. `agree`: both do and say the same thing —
//! the same price under the same prefix, or `skip` beside `~skip`.
//! `conflict`: both speak and differ. A row the walk could not read is
//! named in the sentence where "no row applies" would otherwise stand.
//! The relation describes; the effective price decides — and `list`'s
//! default selection is every relation but `none` plus every unresolved
//! item, so an unreadable row is never hidden by the relation word.
//!
//! **The effective price (C81)** is the more specific of the two
//! statements, the game's on a tie. A statement's level is its position
//! on the subject's chain: the manual side's is the row's target (an
//! item's own row is level 0, its substash's 1, its tab's 2, its folder's
//! 3; a character item's character is 1); the game's is 0 for a note and
//! the C80 tab's position for a tab name. So an item row beats a game tab
//! price, a substash row beats its parent's game name, a game note beats
//! an item row, a game tab price beats a tab row or a folder row.
//! [`Effective`] names the winner, its side, the target it came from and
//! why. A row the walk stopped at because it cannot be read is a
//! statement of unknown content: when it sits at a level that could beat
//! the game's (or there is no game statement) the effective price is
//! `unresolved`, naming the row — never the game's by default, since that
//! is the fall-through C++ had; when the game's statement is at least as
//! specific, the game decides as it would against any row there.
//!
//! **A text the game may state is no default either way.** The game's
//! candidate is the statement it would make were the tab public: a note
//! that speaks or cannot be read, at the item's level, or else a tab name
//! that speaks, at its tab's (C80). It is certain only where the tab is
//! public and the note was read; the level comparison runs on it as on a
//! statement, the game's on a tie, and an uncertain candidate that wins
//! leaves the price `unresolved`, `from` naming where it sits — a tab no
//! listing says is public or not is never taken for one that is not, nor
//! for one that is. A more specific readable row still decides, and a
//! more specific unreadable one leaves the price unresolved by itself.
//! Which uncertainty decided is [`Obstacle::of`], a function of what the
//! report already says: the row (`manual_problem`), the note of a public
//! tab, or the tab's visibility, whose words name its cause and the
//! refresh of the stash list that may settle it — where the list names
//! the tab — and add, where the note is
//! also unread, that a public tab would not make it readable. What a page
//! does with the winner — omit an item whose game price wins — is the
//! render's (C74).
//!
//! **League unknown.** The store carries a character the listing gave no
//! league under every league of its realm (the planner's rule, so every
//! plan can report it as outside coverage); the pricing snapshot inherits
//! that read. Here such a character and its items are flagged
//! `league_unknown` and counted, in every league's report: the report is
//! not evidence they belong to its league, and a render blocks them by
//! name rather than placing them on a page. None of the owner's
//! characters is one; the flag exists for the store's rule,
//! not for a case in hand.
//!
//! **Two item sets per container, and the views.** Every listing carries
//! its manual chain, so a container has two sets: the items physically in
//! it ([`ListingReport::items_in`]) and the items a row on it would cover
//! ([`ListingReport::items_covered_by`]) — the same for an ordinary tab,
//! different for a folder (nothing here, its tabs' items covered) and for
//! a map or unique tab (its own items here, its substashes' covered too).
//! [`ListView`] and [`ShowView`] are `list`'s and `show`'s JSON contracts
//! and everything their text is a function of (C53): the header, the
//! selection, the containers the selected items sit in, both item sets.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use acquisition_protocol::realm::Realm;
use acquisition_store::age;
use acquisition_store::bound::bounded;
use acquisition_store::corpus::ListingSeen;
use acquisition_store::coverage::{self, FetchSpan, FetchedLocation, location_name};
use acquisition_store::{
    AnnotationRow, CharacterSnapshot, ItemSnapshot, ListingBasis, PricingFrame, PricingSnapshot,
    PricingTab, TabSnapshot, UnreadableRow, ValueError, check_value,
};
use serde::{Deserialize, Serialize};

use crate::currency::{self, CURRENCY_TABLE_VERSION, CurrencyTable, CurrencyTableError};
use crate::game_side::{self, GamePrice, NOTE_PARSER_VERSION, Source};
use crate::price::{Buyout, Price, PriceTarget};

/// The report's JSON shape, stamped on every [`ListingReport`] and view;
/// changes are additive (C53) until they are not, and then this moves: a
/// renamed or replaced field is a bump, never a compatibility shim nobody
/// would read. The shape is pinned by
/// `reference/listing-report-schema-3.json`
/// (`the_report_json_matches_the_committed_fixture`); a change that fails
/// it is either additive (regenerate the fixture) or a bump. Version 3:
/// the counts `by_game_statement` and `game_priced`; `rows.unmatched`
/// lists each row whole (the manual side's shape); beside an epoch a
/// view's text says as an age, its words under the epoch's name and
/// `_age` (C53's ages); the report's `facts`, its non-folder containers'
/// fetches and lists, where `list` and `show` carry the header alone
/// (C162); and every age every view says, made where the view is (C163;
/// [`ListingReport::aged`], [`ListView::aged`], [`ShowView::aged`]) — the
/// header's snapshot and its two listings (the flattened header's
/// `taken_at_age`, `stash_listing_fetched_at_age`,
/// `character_listing_fetched_at_age`), each listing's
/// `manual.updated_at_age` and `basis.at_age`, the unmatched rows'
/// `updated_at_age`; [`resolve`] makes the report unaged.
pub const LISTING_SCHEMA: u32 = 3;

/// What a listing is about, and what a line about it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    /// The address a row on this subject itself would have.
    pub target: PriceTarget,
    /// The item's name (empty for most non-unique items), the tab's, or
    /// the character's.
    pub name: String,
    /// Items: the type line. Empty for a container.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub type_line: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_size: Option<i64>,
    /// Tabs and substashes: the GGG type (`PremiumStash`, `MapStash`,
    /// `Folder`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_type: Option<String>,
    /// Items: the container they sit in — a tab, substash or character.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<PriceTarget>,
    /// Items: the array they came from (`items`, `equipment`, …).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<String>,
    /// Items: the item this one is socketed in; such an item has no
    /// position of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub socketed_in: Option<String>,
    /// Items: the position in the tab or the character slot, as fetched;
    /// absent on a socketed item (T13). A forum link names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i64>,
    /// Items: the `inventoryId` verbatim — a character item's slot
    /// (`BodyArmour`, `MainInventory`, …), the literal `Stash1` for every
    /// stash item (T13). A forum link to a character item is addressed
    /// by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inventory_id: Option<String>,
    /// Tabs and substashes: the listing's `index`, from which a forum
    /// link's `Stash<n>` is derived (T13, T15: `index + 1`). `None` when
    /// the tab was fetched directly and never listed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<i64>,
    /// A character the listing gave no league, and its items: the store
    /// carries them under every league of the realm, so this report is
    /// not evidence they belong to its league (module doc, "League
    /// unknown").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub league_unknown: bool,
}

impl Subject {
    /// An item, as opposed to a container.
    pub fn is_item(&self) -> bool {
        matches!(self.target, PriceTarget::Item { .. })
    }

    /// The name a line shows: the name, else the type line, else the
    /// address.
    pub fn label(&self) -> String {
        if !self.name.is_empty() {
            self.name.clone()
        } else if !self.type_line.is_empty() {
            self.type_line.clone()
        } else {
            self.target.to_string()
        }
    }
}

/// The manual side: the row that applies, by specificity (C70).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualSide {
    pub value: Buyout,
    /// The row's own target — the subject's, or the container's it
    /// inherits from.
    pub from: PriceTarget,
    pub inherited: bool,
    pub revision: i64,
    pub updated_at: i64,
    /// C53: `updated_at` in words at the answer's time, on the target
    /// `show` shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at_age: Option<String>,
    pub written_via: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<String>,
}

impl ManualSide {
    /// C163: the row's last write in words at `now`, the answer's time.
    pub fn aged(&mut self, now: i64) {
        self.updated_at_age = Some(age::ago(now, Some(self.updated_at)));
    }
}

/// One text the game side read, verbatim, and what it read as.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub text: String,
    pub reading: GamePrice,
}

/// The game side: what the note, then the tab name, says (C69), with
/// both texts verbatim, the tab C80 chose, and whether it is public.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSide {
    /// The reading that applies: the note's unless it is `none`, else
    /// the tab name's, else `none`.
    pub reading: GamePrice,
    /// Where `reading` came from; absent when it is `none`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// The item's note, verbatim, with its own reading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Reading>,
    /// The tab whose name and `public` were read (C80): the subject's own
    /// tab, or a substash's parent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab: Option<String>,
    /// That tab's name, verbatim, with its own reading.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tab_name: Option<Reading>,
    /// A substash's own name, verbatim, beside the parent's (C80).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substash_name: Option<String>,
    /// The listing's `metadata.public`, exactly `true`; `None` where
    /// there is no stash to publish, and where no listing of the tab was
    /// received (a tab fetched before it was ever listed). Read through
    /// [`Visibility::of`], which tells those apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public: Option<bool>,
    /// A note or tab name that reads as a price or `skip` where the
    /// index cannot see it (no public tab): shown, never a statement
    /// (C81).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub residue: bool,
    /// The item's note is there and could not be read: the effective
    /// price is unresolved by it (the module doc).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub note_unread: bool,
}

/// Whether the trade index can see a place's tab (C81, C117): the one
/// reading of a game side's `public`, whose `None` stands for several
/// states, told apart by [`Visibility::of`] from what the report already
/// serializes. A reader matches it, never `public` itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    /// The tab whose name was read is public, as its listing gave it.
    Public,
    /// The tab whose name was read is not public, as its listing gave it.
    NotPublic,
    /// A character: there is no stash to publish.
    NoStash,
    /// A folder, whose name is never a price and which no index lists.
    Folder,
    /// Whether the index sees the place is not known: why.
    NotKnown(NotKnown),
}

/// Why a place's [`Visibility`] is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotKnown {
    /// The tab's name was read and no listing of the tab was received (a
    /// tab fetched before it was ever listed), so it carries no flag.
    NotListed,
    /// A substash whose parent tab is not on record: no name was read.
    ParentNotOnRecord,
    /// A tab the frame does not hold, or an item's own target given as a
    /// place: no name was read.
    NotHeld,
}

impl NotKnown {
    /// The cause in words, as every reason that names it says it.
    pub fn words(self) -> &'static str {
        match self {
            NotKnown::NotListed => "no listing of the tab was received",
            NotKnown::ParentNotOnRecord => "the parent tab is not on record",
            NotKnown::NotHeld => "the tab is not on record",
        }
    }
}

impl Visibility {
    /// The visibility of `place` from its `game` side and, where the
    /// subject is a tab, its `tab_type`: a character's is
    /// [`Visibility::NoStash`]; an item's own target given as a place is
    /// not held, whatever its side says; a folder's is
    /// [`Visibility::Folder`]; where a tab name was read, its listing's
    /// flag, or not known without one; where none was, not known, the
    /// parent missing at a substash and the tab not held elsewhere. An
    /// item's subject carries no tab type, so for an item a folder is not
    /// told from a tab the frame does not hold; neither is a place a live
    /// item has, the planner never fetching a folder and a snapshot's
    /// items sitting at its tabs ([`Frame::container`]).
    pub fn of(place: &PriceTarget, game: &GameSide, tab_type: Option<&str>) -> Visibility {
        let folder = tab_type.is_some_and(acquisition_store::is_folder_type);
        match (place, folder, &game.tab_name, game.public) {
            (PriceTarget::Character { .. }, _, _, _) => Visibility::NoStash,
            (PriceTarget::Item { .. }, _, _, _) => Visibility::NotKnown(NotKnown::NotHeld),
            (_, true, _, _) => Visibility::Folder,
            (_, false, Some(_), Some(true)) => Visibility::Public,
            (_, false, Some(_), Some(false)) => Visibility::NotPublic,
            (_, false, Some(_), None) => Visibility::NotKnown(NotKnown::NotListed),
            (PriceTarget::Substash { .. }, false, None, _) => {
                Visibility::NotKnown(NotKnown::ParentNotOnRecord)
            }
            (PriceTarget::Tab { .. }, false, None, _) => Visibility::NotKnown(NotKnown::NotHeld),
        }
    }
}

/// What the relation, and a frontend's line of the game's side, say where
/// a text would speak and whether its tab is public is not known: never
/// that the game states nothing.
pub const GAME_NOT_KNOWN: &str = "whether the game states its text is not known";

/// What left an effective price `unresolved` (the module doc, "A text
/// the game may state is no default either way"): a function of what the
/// report already says, never a field of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Obstacle {
    /// A row that cannot be read could decide: `manual_problem` names it.
    Row,
    /// The note cannot be read, in a public tab, and would decide.
    Note,
    /// The game's text would decide if its tab were public, and whether it
    /// is is not known: why.
    Visibility(NotKnown),
}

impl Obstacle {
    /// What left `effective` unresolved, the subject's own target `own`,
    /// its `game` side and its place's `visibility` given; none where the
    /// price is resolved. The game's candidate decided where `from` is its
    /// target: a row decides over it only from a more specific target, so
    /// the two never share one.
    pub fn of(
        own: &PriceTarget,
        game: &GameSide,
        effective: &Effective,
        visibility: Visibility,
    ) -> Option<Obstacle> {
        if effective.kind != "unresolved" {
            return None;
        }
        let from = effective.from.as_ref();
        let at_candidate = match candidate(game) {
            Some(Source::Note) => from == Some(own),
            Some(Source::TabName) => matches!(
                from,
                Some(PriceTarget::Tab { id, .. }) if Some(id) == game.tab.as_ref()
            ),
            None => false,
        };
        Some(match visibility {
            Visibility::NotKnown(why) if at_candidate => Obstacle::Visibility(why),
            Visibility::Public if game.note_unread && from == Some(own) => Obstacle::Note,
            Visibility::Public
            | Visibility::NotPublic
            | Visibility::NoStash
            | Visibility::Folder
            | Visibility::NotKnown(_) => Obstacle::Row,
        })
    }
}

/// How the two sides stand to each other (C69).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    None,
    ManualOnly,
    GameOnly,
    Agree,
    Conflict,
}

impl Relation {
    pub const ALL: [Relation; 5] = [
        Relation::None,
        Relation::ManualOnly,
        Relation::GameOnly,
        Relation::Agree,
        Relation::Conflict,
    ];

    /// The word, as in JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Relation::None => "none",
            Relation::ManualOnly => "manual_only",
            Relation::GameOnly => "game_only",
            Relation::Agree => "agree",
            Relation::Conflict => "conflict",
        }
    }

    pub fn parse(s: &str) -> Option<Relation> {
        Relation::ALL.into_iter().find(|r| r.as_str() == s)
    }
}

impl fmt::Display for Relation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Whose statement the effective price is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Game,
    Manual,
}

impl Side {
    pub fn as_str(self) -> &'static str {
        match self {
            Side::Game => "game",
            Side::Manual => "manual",
        }
    }
}

/// What applies (C81): the more specific statement, the game's on a tie.
/// A consumer reads `side` and `kind` together — `none` and `unresolved`
/// both carry no side, and a manual `skip` is not a price to post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Effective {
    /// `exact`, `negotiable`, `no_price`, `skip`, `none`, or `unresolved`
    /// (a statement that could decide is not known; `from` names where it
    /// sits, [`Listing::obstacle`] what is not known of it).
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub price: Option<Price>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// Where the winning statement sits: the row's target, or the item
    /// whose note or the tab whose name the game read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<PriceTarget>,
    /// One sentence naming the winner and the rule that chose it.
    pub why: String,
}

impl Effective {
    /// The side word `Counts::by_effective` and `ListFilter::effective`
    /// use: `game`, `manual`, `none` or `unresolved`.
    pub fn side_word(&self) -> &'static str {
        match (self.side, self.kind.as_str()) {
            (Some(side), _) => side.as_str(),
            (None, "unresolved") => "unresolved",
            (None, _) => "none",
        }
    }
}

impl fmt::Display for Effective {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.price, self.kind.as_str()) {
            (Some(p), "negotiable") => write!(f, "{p} b/o"),
            (Some(p), _) => write!(f, "{p}"),
            (None, "no_price") => f.write_str("no price"),
            (None, kind) => f.write_str(kind),
        }
    }
}

/// The fact the subject's texts came from: the fetch that last saw an
/// item, or the listing that last named a tab or character.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Basis {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<i64>,
    /// C53: `at` in words at the answer's time (`never` where none), on
    /// the target `show` shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_age: Option<String>,
}

/// One subject's listing state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub subject: Subject,
    /// The manual side's walk (C70), most specific first: the subject's
    /// own target, then each container whose row would cover it. A row
    /// on any of these is what `manual` reports; a target's coverage is
    /// every listing whose chain holds it ([`ListingReport::items_covered_by`]).
    pub chain: Vec<PriceTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual: Option<ManualSide>,
    /// A row that would apply could not be read; the walk stopped there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manual_problem: Option<String>,
    pub game: GameSide,
    pub relation: Relation,
    /// One sentence naming both sides.
    pub why: String,
    /// What applies (C81).
    pub effective: Effective,
    pub basis: Basis,
}

impl Listing {
    /// C53 and C163: the hand row's last write and the fact the texts
    /// came from, in words at `now` (`never` where no fact stands).
    pub fn aged(&mut self, now: i64) {
        if let Some(manual) = &mut self.manual {
            manual.aged(now);
        }
        self.basis.at_age = Some(age::ago(now, self.basis.at));
    }

    /// Whether the index can see the place the subject's texts were read
    /// at ([`Visibility::of`]): an item's location, else the subject
    /// itself, with its tab type.
    pub fn visibility(&self) -> Visibility {
        let place = self
            .subject
            .location
            .as_ref()
            .unwrap_or(&self.subject.target);
        Visibility::of(place, &self.game, self.subject.tab_type.as_deref())
    }

    /// The game side's statement as `Counts::by_game_statement` counts
    /// it: the reading's kind (`exact`, `negotiable`, `skip`, `none`), or
    /// `unresolved` where a note or tab name speaks at a place whose
    /// visibility is not known, so whether the game states it is not
    /// known — whatever decides the effective price.
    pub fn game_statement(&self) -> &'static str {
        match self.visibility() {
            Visibility::NotKnown(_) if any_speaks(&self.game) => "unresolved",
            Visibility::Public
            | Visibility::NotPublic
            | Visibility::NoStash
            | Visibility::Folder
            | Visibility::NotKnown(_) => self.game.reading.kind(),
        }
    }

    /// What left the effective price unresolved ([`Obstacle::of`]); none
    /// where it is resolved.
    pub fn obstacle(&self) -> Option<Obstacle> {
        Obstacle::of(
            &self.subject.target,
            &self.game,
            &self.effective,
            self.visibility(),
        )
    }
}

/// A `buyout` row the state could not use.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowProblem {
    pub scope: String,
    pub key: String,
    pub revision: i64,
    pub why: String,
}

/// Where every `buyout` row of the account went.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RowAccounting {
    pub total: usize,
    /// Rows whose target is a subject of these facts.
    pub applied: usize,
    /// Tab and substash rows of another realm.
    pub other_realm: usize,
    /// Readable rows naming nothing in this league's facts, each whole: no
    /// listing carries them, so this is where they are read. The status
    /// lists ten unless expanded ([`ListingReport::status`]).
    pub unmatched: Vec<ManualSide>,
    /// How many rows name nothing in this league's facts, `unmatched` whole.
    #[serde(default)]
    pub unmatched_total: usize,
    /// Rows that cannot be read, each with why — a value the buyout kind
    /// refuses, or one the store could not parse at all (C151; the one
    /// kind of unreadable, whichever parse failed): the status lists ten
    /// unless expanded.
    pub unreadable: Vec<RowProblem>,
    /// How many rows cannot be read, `unreadable` whole.
    #[serde(default)]
    pub unreadable_total: usize,
    /// Rows the facts hold in another league of this realm: taken out of
    /// `unmatched`, by address, by [`ListingReport::place_other_leagues`], which a
    /// caller holding the facts runs (the snapshot is one league's and
    /// cannot say); empty until then. The status lists ten unless
    /// expanded.
    #[serde(default)]
    pub other_league: Vec<PriceTarget>,
    /// How many rows the facts hold in another league, `other_league`
    /// whole.
    #[serde(default)]
    pub other_league_total: usize,
}

impl RowAccounting {
    /// Each list's whole count, from the lists as they stand.
    fn counted(&mut self) {
        self.unmatched_total = self.unmatched.len();
        self.unreadable_total = self.unreadable.len();
        self.other_league_total = self.other_league.len();
    }

    /// C53, the read economy: each list cut to the store's
    /// bound of ten unless `expand`, its whole count standing beside it.
    fn bounded(mut self, expand: bool) -> RowAccounting {
        self.unmatched = bounded(std::mem::take(&mut self.unmatched), None, expand).0;
        self.unreadable = bounded(std::mem::take(&mut self.unreadable), None, expand).0;
        self.other_league = bounded(std::mem::take(&mut self.other_league), None, expand).0;
        self
    }
}

/// Counts over the items (containers are not items), so `status` needs
/// no listing to say its line.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Counts {
    pub items: usize,
    pub containers: usize,
    /// Items by relation word.
    pub by_relation: BTreeMap<String, usize>,
    /// Items by the game side's statement (`exact`, `negotiable`, `skip`,
    /// `none`) — a statement exists only in a public tab (C81); a note's
    /// raw reading is `invalid_notes` and `residue`. `unresolved`, present
    /// only where it counts an item, is a note or tab name that speaks in
    /// a tab no listing says is public or not; plain text there is `none`.
    /// Additive.
    pub by_game_statement: BTreeMap<String, usize>,
    /// Items whose note starts like a price (`~price`, `~b/o`, `~skip`)
    /// and does not read as one: no effect, a hand row or its tab's name
    /// applies, where either does.
    pub invalid_notes: usize,
    /// Tabs (folders and substashes excluded) whose own name starts like
    /// a price and does not read as one, public or not: no price comes
    /// of such a name, an item's note or a hand row applies, where either
    /// does (`~b/o 5000/2 chaos`, a ratio in a tab name, was counted
    /// nowhere).
    /// Additive.
    #[serde(default)]
    pub invalid_tab_names: usize,
    /// The items whose tab name (their own tab's, or a substash's
    /// parent's, C80) is such a name: `--game-text invalid_tab_name`
    /// lists them.
    #[serde(default)]
    pub invalid_tab_name_items: usize,
    /// Items with a game-side price statement (exact or negotiable);
    /// public by construction.
    pub game_priced: usize,
    /// Tabs (folders and substashes excluded) whose own name reads as a
    /// price, public or not; `priced_tabs_public` are the statements.
    pub priced_tabs: usize,
    pub priced_tabs_public: usize,
    /// Items whose manual side is inherited.
    pub inherited: usize,
    /// Items of a character the listing gave no league.
    pub league_unknown: usize,
    /// Items by the effective price's side: `game`, `manual`, `none`,
    /// `unresolved` (a statement that could decide is not known).
    pub by_effective: BTreeMap<String, usize>,
    /// Items carrying price text the trade site cannot see (C81): a note
    /// on a character's item, which decides no price until the item is
    /// moved into a public stash tab, or a note or tab name in a tab that
    /// is not public, which decides none until the tab is made public;
    /// the field's name is the contract (C53), its words are these
    /// (C146).
    pub residue: usize,
}

/// What every view of the state says first: whose facts, which
/// (realm, league), when, on which bases, under which versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportHeader {
    pub schema: u32,
    pub account_uuid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_name: Option<String>,
    pub realm: Realm,
    pub league: String,
    pub taken_at: i64,
    /// C53: `taken_at` in words at the answer's time, on a view whose
    /// text says it (`status`, `show`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken_at_age: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stash_listing: Option<ListingBasis>,
    /// C53: `stash_listing.fetched_at` in words at the answer's time
    /// (`never` where none), on `status`, whose text says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stash_listing_fetched_at_age: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character_listing: Option<ListingBasis>,
    /// C53: `character_listing.fetched_at`, the same way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character_listing_fetched_at_age: Option<String>,
    pub note_parser_version: u32,
    pub currency_table_version: u32,
}

/// The listing state of one (realm, league): every subject, the row
/// accounting, the counts, and the bases and versions it was resolved
/// under.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListingReport {
    #[serde(flatten)]
    pub header: ReportHeader,
    pub counts: Counts,
    pub rows: RowAccounting,
    /// How old the facts are (C162): the report's non-folder containers,
    /// the locations the facts were read from, each with its last fetch,
    /// never its listing time. Built by [`resolve`] unaged; [`status`]
    /// says its ages (C53). `list` and `show` carry the header alone.
    ///
    /// [`status`]: ListingReport::status
    pub facts: Facts,
    /// Containers first (tabs in listing order, then characters), then
    /// items in the snapshot's order.
    pub listings: Vec<Listing>,
}

/// How old the facts an answer rests on are, over its own set of places
/// (C162, one derivation over any set): how many places, how many of them
/// tabs and characters, how many fetched, and the store's span over them
/// — the oldest and newest last fetch with its location, and the oldest
/// of the lists naming them ([`acquisition_store::coverage::span`]). A
/// set of posted entries has no never-fetched half to name by type, so
/// this is the count and the span, not a whole coverage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Facts {
    /// The places the answer rests on.
    pub places: usize,
    /// How many of `places` are stash tabs (substashes among them) and
    /// how many characters: the stash listing names the first, the
    /// character listing the second, so the text names a listing where
    /// its kind is among the places.
    pub tabs: usize,
    pub characters: usize,
    /// How many of `places` have been fetched.
    pub fetched: usize,
    #[serde(flatten)]
    pub span: FetchSpan,
}

impl Facts {
    /// The facts of `places`, each its location and its last fetch, in
    /// the caller's order (the first on a tie), and `bases` the listings
    /// the answer read: `list_seen` is the oldest of those whose kind is
    /// among the places.
    pub fn of(places: &[(FetchedLocation, Option<i64>)], bases: &[ListingSeen]) -> Facts {
        let count = |kind: &str| places.iter().filter(|(l, _)| l.kind == kind).count();
        let fetched: Vec<(i64, FetchedLocation)> = places
            .iter()
            .filter_map(|(l, at)| Some(((*at)?, l.clone())))
            .collect();
        let named: Vec<ListingSeen> = bases
            .iter()
            .filter(|b| places.iter().any(|(l, _)| l.kind == b.kind))
            .cloned()
            .collect();
        Facts {
            places: places.len(),
            tabs: count("stash"),
            characters: count("character"),
            fetched: fetched.len(),
            span: coverage::span(&fetched, &named),
        }
    }

    /// C53: the span's ages said at `now`, the answer's time.
    pub fn aged(&mut self, now: i64) {
        self.span.aged(now);
    }
}

impl ReportHeader {
    /// The listing bases the header names, as the store's span reads
    /// them: the stash listing names the league's tabs, the character
    /// listing the realm's characters.
    pub fn bases(&self) -> Vec<ListingSeen> {
        let seen = |b: Option<ListingBasis>, kind: &str, league: Option<&str>| {
            b.map(|b| ListingSeen {
                realm: self.realm.as_str().to_string(),
                league: league.map(str::to_string),
                kind: kind.to_string(),
                response_id: b.response_id,
                fetched_at: b.fetched_at,
            })
        };
        [
            seen(self.stash_listing, "stash", Some(&self.league)),
            seen(self.character_listing, "character", None),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// C53: the snapshot's and the listings' ages in words at `now`, the
    /// answer's time.
    pub fn aged(&mut self, now: i64) {
        self.taken_at_age = Some(age::ago(now, Some(self.taken_at)));
        self.listings_aged(now);
    }

    /// C53: the two listings' ages in words at `now`, `never` for a
    /// listing that does not exist: what a text naming the lists says.
    pub fn listings_aged(&mut self, now: i64) {
        let listing = |l: Option<ListingBasis>| Some(age::ago(now, l.map(|l| l.fetched_at)));
        self.stash_listing_fetched_at_age = listing(self.stash_listing);
        self.character_listing_fetched_at_age = listing(self.character_listing);
    }
}

/// Which items `list` selects: by relation, by the effective price's
/// side or by game-side text (when none is given, [`ListFilter::is_default`]:
/// every relation but `none`, plus every unresolved item whatever its
/// relation), physically in one container,
/// or covered by a row on one target (C70) — the two are different sets
/// for a folder or a parent tab — and the first ten of them in listing
/// order (C53, the read economy), `limit` naming how many, `expand` every
/// one.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ListFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relation: Option<Relation>,
    /// The effective price's side: `game`, `manual`, `none` or
    /// `unresolved`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effective: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#in: Option<PriceTarget>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub covered_by: Option<PriceTarget>,
    /// Only items whose game-side text is of one kind, the members of a
    /// count `price status` prints: [`GameText`] says each kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_text: Option<GameText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Every item of the selection, whatever `limit` says.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub expand: bool,
}

impl ListFilter {
    /// Whether the selection is `list`'s default, no selector of what
    /// decides an item given — no relation, no effective side, no
    /// game-side text: every relation but `none` is then listed, and every
    /// unresolved item, whatever its relation. A place (`in`,
    /// `covered_by`) narrows the default without replacing it, and `limit`
    /// and `expand` bound what is listed of it. Every field is named, so a
    /// selector added later is decided here.
    pub fn is_default(&self) -> bool {
        let ListFilter {
            relation,
            effective,
            r#in: _,
            covered_by: _,
            game_text,
            limit: _,
            expand: _,
        } = self;
        relation.is_none() && effective.is_none() && game_text.is_none()
    }
}

/// The game-side text `list` selects: the items `price status`
/// counts and no other verb listed, the price text that decides nothing
/// and the game's `~skip` statements. The words are the counts' (C146).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameText {
    /// A note or tab name that reads as a price or `skip` where the trade
    /// site cannot see it: `Counts::residue`, `game.residue` on the item.
    Residue,
    /// A note that starts like a price and does not read as one:
    /// `Counts::invalid_notes`, `game.note.reading` invalid on the item.
    InvalidNote,
    /// A tab name that starts like a price and does not read as one:
    /// `Counts::invalid_tab_name_items`, `game.tab_name.reading` invalid
    /// on the item.
    InvalidTabName,
    /// The game side's `~skip` statement in a public tab:
    /// `Counts::by_game_statement`'s `skip`, `game.reading` skip on the
    /// item (without it the status counted them and offered no route).
    Skip,
}

impl GameText {
    pub const ALL: [GameText; 4] = [
        GameText::Residue,
        GameText::InvalidNote,
        GameText::InvalidTabName,
        GameText::Skip,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            GameText::Residue => "residue",
            GameText::InvalidNote => "invalid_note",
            GameText::InvalidTabName => "invalid_tab_name",
            GameText::Skip => "skip",
        }
    }

    pub fn parse(word: &str) -> Option<GameText> {
        GameText::ALL.into_iter().find(|t| t.as_str() == word)
    }

    /// Whether an item's game side holds this text.
    fn holds(self, game: &GameSide) -> bool {
        match self {
            GameText::Residue => game.residue,
            GameText::InvalidNote => game
                .note
                .as_ref()
                .is_some_and(|n| matches!(n.reading, GamePrice::Invalid { .. })),
            GameText::InvalidTabName => game
                .tab_name
                .as_ref()
                .is_some_and(|n| matches!(n.reading, GamePrice::Invalid { .. })),
            GameText::Skip => matches!(game.reading, GamePrice::Skip),
        }
    }
}

/// `list`'s contract: everything its text is a function of (C53) — the
/// header, the filter, the containers on the listed items' chains (the
/// one each sits in and those above it, in the report's order, each with
/// its own listing), and the items: `total` selected, `listed` of them
/// here — ten by default, the filter's `limit`, or all under its
/// `expand` — and `counts`, the whole selection counted; its ages in
/// words where [`pricing::list`] makes it ([`ListView::aged`]).
///
/// [`pricing::list`]: crate::pricing::list
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListView {
    #[serde(flatten)]
    pub header: ReportHeader,
    pub filter: ListFilter,
    /// How many items the report holds, so an empty selection can say
    /// which nothing it is.
    pub items_on_record: usize,
    /// How many items the selection holds, before any limit.
    pub total: usize,
    /// How many of them `items` lists.
    pub listed: usize,
    /// The whole selection counted, before the bound (C53): `total`,
    /// `returned` (`listed`), `left_out`, `by_relation`, `unresolved`.
    #[serde(default)]
    pub counts: SetCounts,
    pub containers: Vec<Listing>,
    pub items: Vec<Listing>,
}

impl ListView {
    /// C53 and C163 (every time a document carries has its words beside
    /// it): the snapshot's and the listings' ages, and each container's
    /// and item's listing, said at `now`, the answer's time.
    pub fn aged(mut self, now: i64) -> ListView {
        self.header.aged(now);
        for listing in self.containers.iter_mut().chain(&mut self.items) {
            listing.aged(now);
        }
        self
    }
}

/// `show`'s contract: the listing, the container an item sits in, and
/// for a container both item sets — physically here, and covered by a
/// row on it (C70) — each counted whole beside the rows it lists (C53,
/// the read economy: ten by default, more on `limit`, all on `expand`;
/// [`ShowView::bounded`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowView {
    #[serde(flatten)]
    pub header: ReportHeader,
    pub listing: Listing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container: Option<Listing>,
    /// A container's items, as many as the bound lists; empty for an
    /// item.
    pub items_here: Vec<Listing>,
    /// `items_here` counted whole, before the bound.
    #[serde(default)]
    pub items_here_counts: SetCounts,
    /// Items whose chain holds this target but that do not sit in it: a
    /// folder's, through its tabs; a parent tab's, through its substashes.
    /// As many as the bound lists; empty for an item.
    pub items_covered_below: Vec<Listing>,
    /// `items_covered_below` counted whole, before the bound.
    #[serde(default)]
    pub items_covered_below_counts: SetCounts,
}

/// C53 — one item set of a `show`, counted whole before it is cut, so a
/// reader never takes the rows listed for the set. The words are the
/// search answer's
/// (`returned`, `left_out`) and `price_list`'s (`total`); the field's
/// name is the contract (C146).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SetCounts {
    /// Every item the set holds.
    pub total: usize,
    /// How many of them the set lists.
    pub returned: usize,
    /// How many it does not list: `expand` lists them.
    pub left_out: usize,
    /// The whole set by relation word, zeros left out, an item whose
    /// price is unresolved (a statement that could decide is not known)
    /// never counted as `none`.
    pub by_relation: BTreeMap<String, usize>,
    /// The whole set's items whose price is unresolved, whatever their
    /// relation.
    pub unresolved: usize,
}

impl SetCounts {
    /// A whole set's counts, every item listed.
    fn of(items: &[Listing]) -> SetCounts {
        let unresolved = |l: &Listing| l.effective.kind == "unresolved";
        let mut by_relation = BTreeMap::new();
        for l in items {
            if l.relation == Relation::None && unresolved(l) {
                continue;
            }
            *by_relation
                .entry(l.relation.as_str().to_string())
                .or_insert(0) += 1;
        }
        SetCounts {
            total: items.len(),
            returned: items.len(),
            left_out: 0,
            by_relation,
            unresolved: items.iter().filter(|l| unresolved(l)).count(),
        }
    }
}

impl ShowView {
    /// C53 (an age the text prints stands in words beside its epoch,
    /// made at the answer's own time) and C163 (every time a document
    /// carries has its words beside it): the snapshot's and the listings'
    /// ages, and each listing's — the target's, its container's and both
    /// item sets' — said at `now`.
    pub fn aged(mut self, now: i64) -> ShowView {
        self.header.aged(now);
        self.listing.aged(now);
        let sets = [&mut self.items_here, &mut self.items_covered_below];
        for listing in self.container.iter_mut().chain(sets.into_iter().flatten()) {
            listing.aged(now);
        }
        self
    }

    /// The view under the read economy's one rule (C53): each set cut to
    /// the request's `limit`, else ten, every item under `expand`, its
    /// counts standing whole beside it.
    pub fn bounded(mut self, limit: Option<usize>, expand: bool) -> ShowView {
        for (set, counts) in [
            (&mut self.items_here, &mut self.items_here_counts),
            (
                &mut self.items_covered_below,
                &mut self.items_covered_below_counts,
            ),
        ] {
            let (kept, left_out) = bounded(std::mem::take(set), limit, expand);
            counts.returned = kept.len();
            counts.left_out = left_out;
            *set = kept;
        }
        self
    }
}

impl ListingReport {
    /// Move the unmatched rows the facts hold in another league into
    /// `rows.other_league`, so that "names nothing" is left meaning it:
    /// an orphan is a row to look at (C35), another league's row is
    /// intent in its place. `elsewhere` answers for one target whether
    /// the facts hold it live outside this report's league.
    pub fn place_other_leagues<E>(
        &mut self,
        mut elsewhere: impl FnMut(&PriceTarget) -> Result<bool, E>,
    ) -> Result<(), E> {
        for row in std::mem::take(&mut self.rows.unmatched) {
            if elsewhere(&row.from)? {
                self.rows.other_league.push(row.from);
            } else {
                self.rows.unmatched.push(row);
            }
        }
        self.rows.counted();
        Ok(())
    }

    /// The listing of one target, if it is a subject of these facts.
    pub fn find(&self, target: &PriceTarget) -> Option<&Listing> {
        self.listings.iter().find(|l| &l.subject.target == target)
    }

    /// The item listings sitting in one container.
    pub fn items_in<'a>(&'a self, location: &'a PriceTarget) -> impl Iterator<Item = &'a Listing> {
        self.listings
            .iter()
            .filter(move |l| l.subject.location.as_ref() == Some(location))
    }

    /// The item listings a row on `target` would cover (C70): every item
    /// whose chain holds it, its own items and its children's.
    pub fn items_covered_by<'a>(
        &'a self,
        target: &'a PriceTarget,
    ) -> impl Iterator<Item = &'a Listing> {
        self.listings
            .iter()
            .filter(move |l| l.subject.is_item() && l.chain.contains(target))
    }

    /// The report without its listings.
    pub fn summary(&self) -> ListingReport {
        ListingReport {
            listings: Vec::new(),
            ..self.clone()
        }
    }

    /// What `status` is: the report without its listings, each list of
    /// its row accounting ten unless `expand`, beside its whole count
    /// (C53, the read economy), its ages in words at `now`, the answer's
    /// time ([`ListingReport::aged`]).
    pub fn status(&self, expand: bool, now: i64) -> ListingReport {
        let mut status = self.summary();
        status.rows = status.rows.bounded(expand);
        status.aged(now)
    }

    /// C53 and C163 (every time a document carries has its words beside
    /// it): the snapshot's, the listings' and the facts' ages, each
    /// unmatched row's last write, and each listing's, said at `now`.
    pub fn aged(mut self, now: i64) -> ListingReport {
        self.header.aged(now);
        self.facts.aged(now);
        for row in &mut self.rows.unmatched {
            row.aged(now);
        }
        for listing in &mut self.listings {
            listing.aged(now);
        }
        self
    }

    /// `list`'s view under a filter. `None` when the filter names a
    /// container that is not a subject of these facts — a refusal, never
    /// an empty selection.
    pub fn list_view(&self, filter: ListFilter) -> Option<ListView> {
        for named in [&filter.r#in, &filter.covered_by].into_iter().flatten() {
            self.find(named)?;
        }
        let items: Vec<Listing> = self
            .listings
            .iter()
            .filter(|l| l.subject.is_item())
            // The default suppression of `none` applies only when no
            // selector of a side was given: `--effective none` must be able
            // to select exactly the items nothing applies to, and a text
            // that decides nothing mostly sits on such an item.
            .filter(|l| match filter.relation {
                Some(rel) => l.relation == rel,
                None if filter.is_default() => {
                    l.relation != Relation::None || l.effective.kind == "unresolved"
                }
                None => true,
            })
            .filter(|l| filter.game_text.is_none_or(|t| t.holds(&l.game)))
            .filter(|l| {
                filter
                    .effective
                    .as_deref()
                    .is_none_or(|side| l.effective.side_word() == side)
            })
            .filter(|l| {
                filter
                    .r#in
                    .as_ref()
                    .is_none_or(|loc| l.subject.location.as_ref() == Some(loc))
            })
            .filter(|l| {
                filter
                    .covered_by
                    .as_ref()
                    .is_none_or(|t| l.chain.contains(t))
            })
            .cloned()
            .collect();
        let total = items.len();
        let mut counts = SetCounts::of(&items);
        let (items, left_out) = bounded(items, filter.limit, filter.expand);
        counts.returned = items.len();
        counts.left_out = left_out;
        // Every container on a listed item's chain — the one it sits
        // in and the ones above it — so a substash's parent, whose name
        // is the one read (C80), is in the document the text renders.
        let containers: Vec<Listing> = self
            .listings
            .iter()
            .filter(|c| !c.subject.is_item())
            .filter(|c| items.iter().any(|l| l.chain.contains(&c.subject.target)))
            .cloned()
            .collect();
        Some(ListView {
            header: self.header.clone(),
            filter,
            items_on_record: self.counts.items,
            total,
            listed: items.len(),
            counts,
            containers,
            items,
        })
    }

    /// `show`'s view of one target, if it is a subject of these facts.
    pub fn show_view(&self, target: &PriceTarget) -> Option<ShowView> {
        let listing = self.find(target)?.clone();
        let container = listing
            .subject
            .location
            .as_ref()
            .and_then(|loc| self.find(loc))
            .cloned();
        // The two sets belong to a container; an item has neither.
        let (items_here, items_covered_below) = if listing.subject.is_item() {
            (Vec::new(), Vec::new())
        } else {
            (
                self.items_in(target).cloned().collect(),
                self.items_covered_by(target)
                    .filter(|l| l.subject.location.as_ref() != Some(target))
                    .cloned()
                    .collect(),
            )
        };
        Some(ShowView {
            header: self.header.clone(),
            listing,
            container,
            items_here_counts: SetCounts::of(&items_here),
            items_here,
            items_covered_below_counts: SetCounts::of(&items_covered_below),
            items_covered_below,
        })
    }
}

/// Why a snapshot could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListingError {
    /// The shipped currency table is not usable.
    Currency(CurrencyTableError),
    /// The snapshot's realm is not a word [`Realm`] knows.
    UnknownRealm { realm: String },
}

impl fmt::Display for ListingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListingError::Currency(e) => write!(f, "currency table: {e}"),
            ListingError::UnknownRealm { realm } => write!(f, "{realm:?} is not a realm"),
        }
    }
}

impl std::error::Error for ListingError {}

/// A stored row, read through the typed door (C66).
struct ManualRow {
    value: Buyout,
    revision: i64,
    updated_at: i64,
    written_via: String,
    actor: Option<String>,
}

impl ManualRow {
    /// The row as a manual side: on `from`, inherited or its own.
    fn side(&self, from: &PriceTarget, inherited: bool) -> ManualSide {
        ManualSide {
            value: self.value.clone(),
            from: from.clone(),
            inherited,
            revision: self.revision,
            updated_at: self.updated_at,
            updated_at_age: None,
            written_via: self.written_via.clone(),
            actor: self.actor.clone(),
        }
    }
}

/// The rows, by target, with what could not be indexed.
struct Rows {
    by_target: BTreeMap<PriceTarget, ManualRow>,
    /// Targets whose row exists but could not be read, with why.
    unreadable: BTreeMap<PriceTarget, String>,
    accounting: RowAccounting,
}

fn index_rows(
    rows: &[AnnotationRow],
    unparsed: &[acquisition_store::UnreadableRow],
    realm: Realm,
) -> Rows {
    let mut out = Rows {
        by_target: BTreeMap::new(),
        unreadable: BTreeMap::new(),
        accounting: RowAccounting {
            total: rows.len() + unparsed.len(),
            ..RowAccounting::default()
        },
    };
    // C151: a row the store could not parse is unreadable as a row the
    // kind refuses is — one path: its target's manual side is a problem
    // (the item resolves unresolved, C81, never falls through to the next
    // row up), and the accounting lists it with the parse fault as why.
    for row in unparsed {
        let problem = RowProblem {
            scope: row.scope.clone(),
            key: row.key.clone(),
            revision: row.revision,
            why: row.fault.clone(),
        };
        match PriceTarget::from_address(&row.scope, &row.key) {
            Err(_) => out.accounting.unreadable.push(problem),
            Ok(PriceTarget::Tab { realm: r, .. } | PriceTarget::Substash { realm: r, .. })
                if r != realm =>
            {
                out.accounting.other_realm += 1;
            }
            Ok(target) => {
                out.accounting.unreadable.push(problem);
                out.unreadable.insert(target, row.fault.clone());
            }
        }
    }
    for row in rows {
        let problem = |why: String| RowProblem {
            scope: row.scope.clone(),
            key: row.key.clone(),
            revision: row.revision,
            why,
        };
        let target = match PriceTarget::from_address(&row.scope, &row.key) {
            Ok(t) => t,
            Err(e) => {
                out.accounting.unreadable.push(problem(e.to_string()));
                continue;
            }
        };
        match &target {
            PriceTarget::Tab { realm: r, .. } | PriceTarget::Substash { realm: r, .. }
                if *r != realm =>
            {
                out.accounting.other_realm += 1;
                continue;
            }
            _ => {}
        }
        match check_value::<Buyout>(&row.value) {
            Ok(value) => {
                out.by_target.insert(
                    target,
                    ManualRow {
                        value,
                        revision: row.revision,
                        updated_at: row.updated_at,
                        written_via: row.written_via.clone(),
                        actor: row.actor.clone(),
                    },
                );
            }
            Err(e) => {
                let why = match &e {
                    ValueError::VersionUnsupported { .. } => {
                        format!("{e} — a newer build wrote it")
                    }
                    _ => e.to_string(),
                };
                out.accounting.unreadable.push(problem(why.clone()));
                out.unreadable.insert(target, why);
            }
        }
    }
    out
}

/// How a tab sits in the stash (the store's rule: a parent that is a
/// folder makes a folder child; any other parent makes a substash).
#[derive(Clone, Copy, PartialEq, Eq)]
enum TabKind {
    Folder,
    Top,
    FolderChild,
    Substash,
}

struct TabInfo<'a> {
    tab: &'a PricingTab,
    kind: TabKind,
    target: PriceTarget,
    /// The manual side's walk from this tab up (C70): itself, then its
    /// parent tab (a substash), then the folder.
    chain: Vec<PriceTarget>,
    /// The tab half of the game side of the tab and of every item in it,
    /// made once: the name and `public` of the tab C80 chooses.
    game: GameSide,
    /// A substash's: its tab's GGG type, where its tab is on record.
    parent_type: Option<String>,
}

fn tab_infos<'a>(tabs: &'a [PricingTab], realm: Realm, table: &CurrencyTable) -> Vec<TabInfo<'a>> {
    let by_id: HashMap<&str, &PricingTab> = tabs.iter().map(|t| (t.id.as_str(), t)).collect();
    let tab_target = |id: &str| PriceTarget::Tab {
        realm,
        id: id.into(),
    };
    tabs.iter()
        .map(|tab| {
            let parent = tab.parent.as_deref().map(|p| (p, by_id.get(p).copied()));
            let kind = if acquisition_store::is_folder_type(&tab.r#type) {
                TabKind::Folder
            } else {
                match parent {
                    None => TabKind::Top,
                    Some((_, Some(p))) if acquisition_store::is_folder_type(&p.r#type) => {
                        TabKind::FolderChild
                    }
                    Some(_) => TabKind::Substash,
                }
            };
            let (target, chain, game_tab) = match kind {
                TabKind::Substash => {
                    let (parent_id, parent_tab) = parent.unwrap_or(("", None));
                    let target = PriceTarget::Substash {
                        realm,
                        parent: parent_id.into(),
                        id: tab.id.clone(),
                    };
                    let mut chain = vec![target.clone(), tab_target(parent_id)];
                    if let Some(folder) = parent_tab.and_then(|p| p.parent.as_deref()) {
                        chain.push(tab_target(folder));
                    }
                    (target, chain, parent_tab)
                }
                TabKind::FolderChild => {
                    let target = tab_target(&tab.id);
                    let mut chain = vec![target.clone()];
                    if let Some((folder, _)) = parent {
                        chain.push(tab_target(folder));
                    }
                    (target, chain, Some(tab))
                }
                TabKind::Top => (tab_target(&tab.id), vec![tab_target(&tab.id)], Some(tab)),
                TabKind::Folder => (tab_target(&tab.id), vec![tab_target(&tab.id)], None),
            };
            TabInfo {
                tab,
                kind,
                target,
                chain,
                game: tab_game_side(kind, tab, game_tab, table),
                parent_type: (kind == TabKind::Substash)
                    .then(|| game_tab.map(|p| p.r#type.clone()))
                    .flatten(),
            }
        })
        .collect()
}

fn is_public(tab: &PricingTab) -> bool {
    tab.metadata
        .get("public")
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

/// Whether a text's reading is a statement the site would act on: a
/// price or `skip`.
fn speaks(reading: &GamePrice) -> bool {
    matches!(
        reading,
        GamePrice::Exact(_) | GamePrice::Negotiable(_) | GamePrice::Skip
    )
}

/// Whether the note or the tab name speaks, as read, whatever the place.
fn any_speaks(game: &GameSide) -> bool {
    [&game.note, &game.tab_name]
        .into_iter()
        .flatten()
        .any(|text| speaks(&text.reading))
}

/// Why a text that speaks is no statement, by the place's `visibility`:
/// none at a public tab, where one that speaks is the statement; residue,
/// which the index is known not to see, at a tab known not public or a
/// character; and elsewhere a text left aside, whether the index sees it
/// not being known either. None where no text is left aside.
fn unseen(visibility: Visibility, game: &GameSide) -> Option<&'static str> {
    match visibility {
        Visibility::Public => None,
        Visibility::NotPublic | Visibility::NoStash => game
            .residue
            .then_some("the price text in game is not where the index can see it"),
        Visibility::Folder | Visibility::NotKnown(_) => any_speaks(game).then_some(
                "no listing of the tab was received, so whether the index sees its price text is not known",
            ),
    }
}

/// The game's candidate: the text it would state if the tab were public —
/// a note that speaks or cannot be read, else a tab name that speaks.
/// Where the tab is public and the note was read, it is the statement.
fn candidate(game: &GameSide) -> Option<Source> {
    let speaking = |text: &Option<Reading>| text.as_ref().is_some_and(|t| speaks(&t.reading));
    if game.note_unread || speaking(&game.note) {
        Some(Source::Note)
    } else if speaking(&game.tab_name) {
        Some(Source::TabName)
    } else {
        None
    }
}

/// The tab half of a game side: the C80 tab's name read as a tab name,
/// and its `public`, not known where no listing of the tab was received
/// (a tab fetched directly carries no flag to read). A name that speaks
/// is the statement where the tab is known public (C81), residue where
/// it is known not public, and neither where that is not known: residue
/// says the site does not see the text, which is not known either.
fn tab_game_side(
    kind: TabKind,
    tab: &PricingTab,
    game_tab: Option<&PricingTab>,
    table: &CurrencyTable,
) -> GameSide {
    let substash_name = (kind == TabKind::Substash).then(|| tab.name.clone());
    let mut side = GameSide {
        reading: GamePrice::None,
        source: None,
        note: None,
        tab: None,
        tab_name: None,
        substash_name,
        public: None,
        residue: false,
        note_unread: false,
    };
    if let Some(t) = game_tab {
        let reading = game_side::read(Source::TabName, &t.name, table);
        let public = (t.listed_at.is_some() || t.listed_response.is_some()).then(|| is_public(t));
        if speaks(&reading) {
            match public {
                Some(true) => {
                    side.reading = reading.clone();
                    side.source = Some(Source::TabName);
                }
                Some(false) => side.residue = true,
                None => {}
            }
        }
        side.tab = Some(t.id.clone());
        side.tab_name = Some(Reading {
            text: t.name.clone(),
            reading,
        });
        side.public = public;
    }
    side
}

/// The note in front of the tab half (C69): a note that reads as a price
/// or `skip` is the statement where the site is known to see it (`seen`,
/// a known public tab); any other note has no effect and the tab applies
/// (T18). Where the site is known not to see it — a tab known not
/// public, a character — the note is residue at most; where that is not
/// known it is neither. A note the store could not read states nothing
/// here and is marked, so the effective price can say it is unresolved
/// by it (the module doc).
fn with_note(
    mut side: GameSide,
    seen: Option<bool>,
    note: Option<&str>,
    note_unread: bool,
    table: &CurrencyTable,
) -> GameSide {
    side.note_unread = note_unread;
    if let Some(text) = note {
        let reading = game_side::read(Source::Note, text, table);
        if speaks(&reading) {
            match seen {
                Some(true) => {
                    side.reading = reading.clone();
                    side.source = Some(Source::Note);
                }
                Some(false) => side.residue = true,
                None => {}
            }
        }
        side.note = Some(Reading {
            text: text.into(),
            reading,
        });
    }
    side
}

/// A game side with nothing to read: a character's, or an item's at a
/// character or at a tab the frame does not hold, before its note.
fn no_game_side() -> GameSide {
    GameSide {
        reading: GamePrice::None,
        source: None,
        note: None,
        tab: None,
        tab_name: None,
        substash_name: None,
        public: None,
        residue: false,
        note_unread: false,
    }
}

/// A row the walk stopped at because it cannot be read: where it sits
/// and why.
struct Unreadable {
    target: PriceTarget,
    why: String,
}

/// The manual side's walk (C70): the first row on the chain, or the
/// row that stopped it.
fn manual_side(chain: &[PriceTarget], rows: &Rows) -> (Option<ManualSide>, Option<Unreadable>) {
    for (i, target) in chain.iter().enumerate() {
        if let Some(row) = rows.by_target.get(target) {
            return (Some(row.side(target, i > 0)), None);
        }
        if let Some(why) = rows.unreadable.get(target) {
            return (
                None,
                Some(Unreadable {
                    target: target.clone(),
                    why: why.clone(),
                }),
            );
        }
    }
    (None, None)
}

/// The relation and its sentence (module doc, "The relation"). A row the
/// walk could not read is named in the sentence: "no row applies" would
/// be false, and the effective price says what the row could do. Where
/// the game would state a text if its tab were public and whether it is
/// is not known (`unknown`), the sentence says so where it would say the
/// game states nothing.
fn relate(
    manual: Option<&Buyout>,
    unreadable: Option<&Unreadable>,
    game: &GamePrice,
    unknown: bool,
) -> (Relation, String) {
    let unread = |tail: &str| match unreadable {
        Some(u) => format!("the row on {} cannot be read{tail}", u.target),
        None => format!("no row applies{tail}"),
    };
    let nothing = if unknown {
        GAME_NOT_KNOWN
    } else {
        "the game states nothing"
    };
    match (manual, game) {
        (None, GamePrice::None) => (Relation::None, unread(&format!(" and {nothing}"))),
        (Some(m), GamePrice::None) => (Relation::ManualOnly, format!("by hand: {m}; {nothing}")),
        (None, g) => (Relation::GameOnly, format!("in game: {g}; {}", unread(""))),
        (Some(m), g) => {
            let agree = match (m, g) {
                (Buyout::Exact(a), GamePrice::Exact(b)) => a == b,
                (Buyout::Negotiable(a), GamePrice::Negotiable(b)) => a == b,
                (Buyout::Skip, GamePrice::Skip) => true,
                _ => false,
            };
            if agree {
                (Relation::Agree, format!("by hand and in game: {g}"))
            } else {
                (Relation::Conflict, format!("by hand: {m}; in game: {g}"))
            }
        }
    }
}

/// The effective price (C81): the more specific statement, the game's on
/// a tie, each statement's level being its target's position on the
/// chain. The game's is its candidate ([`candidate`]) where its place's
/// `visibility` lets the game speak or leaves it not known; a candidate
/// that is not a statement — its tab's visibility not known, or its note
/// unread — leaves the price unresolved where it would win.
fn effective(
    chain: &[PriceTarget],
    manual: Option<&ManualSide>,
    unreadable: Option<&Unreadable>,
    game: &GameSide,
    subject: &PriceTarget,
    visibility: Visibility,
) -> Effective {
    let level_of = |t: &PriceTarget| chain.iter().position(|c| c == t).unwrap_or(chain.len());
    let (candidate, certain) = match visibility {
        Visibility::Public => (candidate(game), !game.note_unread),
        Visibility::NotKnown(_) => (candidate(game), false),
        Visibility::NotPublic | Visibility::NoStash | Visibility::Folder => (None, true),
    };
    let game_from: Option<PriceTarget> = match candidate {
        None => None,
        Some(Source::Note) => Some(subject.clone()),
        Some(Source::TabName) => {
            let id = game.tab.clone().unwrap_or_default();
            chain
                .iter()
                .find(|t| matches!(t, PriceTarget::Tab { id: i, .. } if *i == id))
                .cloned()
        }
    };
    let game_level = game_from.as_ref().map(level_of);
    let from_manual = |m: &ManualSide, why: String| Effective {
        kind: m.value.kind().into(),
        price: m.value.price().cloned(),
        side: Some(Side::Manual),
        from: Some(m.from.clone()),
        why,
    };
    let from_game = |why: String| Effective {
        kind: game.reading.kind().into(),
        price: game.reading.price().cloned(),
        side: Some(Side::Game),
        from: game_from.clone(),
        why,
    };
    let level_word = |t: &PriceTarget| match t {
        PriceTarget::Item { .. } => "item",
        PriceTarget::Substash { .. } => "substash",
        PriceTarget::Tab { .. } => "tab",
        PriceTarget::Character { .. } => "character",
    };
    // A row that cannot be read is a statement of unknown content: if it
    // could beat the game's statement, nothing is decided here.
    if let Some(u) = unreadable {
        let ul = level_of(&u.target);
        let could_decide = match game_level {
            None => true,
            Some(gl) => ul < gl,
        };
        if could_decide {
            return Effective {
                kind: "unresolved".into(),
                price: None,
                side: None,
                from: Some(u.target.clone()),
                why: format!(
                    "unresolved: the row on {} cannot be read ({}) and would decide{}",
                    u.target,
                    u.why,
                    match (game_level, certain) {
                        (Some(_), true) => " over the game's less specific statement",
                        (None, _) | (Some(_), false) => "",
                    }
                ),
            };
        }
    }
    // The candidate wins where no readable row is more specific; one that
    // is not a statement decides nothing then.
    if !certain
        && let Some(gl) = game_level
        && manual.is_none_or(|m| gl <= level_of(&m.from))
    {
        let what = match (candidate, &game_from) {
            (Some(Source::TabName), Some(tab)) => format!("the name of {tab}"),
            _ => format!("the note on {subject}"),
        };
        let why = match visibility {
            Visibility::NotKnown(why) => format!(
                "unresolved: {}, so whether the game states {what} is not known; a refresh of the realm's stash list may say whether the tab is public{}",
                why.words(),
                if game.note_unread {
                    "; if it is, the note still cannot be read (it is no string)"
                } else {
                    ""
                }
            ),
            // a public tab's candidate is uncertain only by its note
            Visibility::Public
            | Visibility::NotPublic
            | Visibility::NoStash
            | Visibility::Folder => {
                format!(
                    "unresolved: the note on {subject} cannot be read (it is no string) and would decide"
                )
            }
        };
        return Effective {
            kind: "unresolved".into(),
            price: None,
            side: None,
            from: game_from,
            why,
        };
    }
    let game_level = game_level.filter(|_| certain);
    match (manual, game_level) {
        (None, None) => Effective {
            kind: "none".into(),
            price: None,
            side: None,
            from: None,
            why: match unseen(visibility, game) {
                Some(unseen) => format!("nothing applies: {unseen}"),
                None => "nothing applies".into(),
            },
        },
        (Some(m), None) => from_manual(
            m,
            if let Some(unseen) = unseen(visibility, game) {
                format!("{} by hand (row on {}); {unseen}", m.value, m.from)
            } else {
                format!(
                    "{} by hand (row on {}); the game states nothing",
                    m.value, m.from
                )
            },
        ),
        (None, Some(_)) => from_game(match unreadable {
            Some(u) => format!(
                "{} in game: the game wins against the row on {}, readable or not, at its level",
                game.reading, u.target
            ),
            None => format!("{} in game; no row applies", game.reading),
        }),
        (Some(m), Some(gl)) => {
            let ml = level_of(&m.from);
            let gf = game_from.clone().unwrap_or_else(|| subject.clone());
            if ml < gl {
                from_manual(
                    m,
                    format!(
                        "{} by hand: the row on the {} is more specific than the game's {} name",
                        m.value,
                        level_word(&m.from),
                        level_word(&gf)
                    ),
                )
            } else if gl < ml {
                from_game(format!(
                    "{} in game: the {} is more specific than the row on the {}",
                    game.reading,
                    match game.source {
                        Some(Source::Note) => "note".to_string(),
                        _ => format!("{} name", level_word(&gf)),
                    },
                    level_word(&m.from)
                ))
            } else {
                from_game(format!(
                    "{} in game: the game wins a tie with the row on the {}",
                    game.reading,
                    level_word(&m.from)
                ))
            }
        }
    }
}

fn listing(
    subject: Subject,
    chain: &[PriceTarget],
    rows: &Rows,
    game: GameSide,
    basis: Basis,
) -> Listing {
    let visibility = Visibility::of(&subject.target, &game, subject.tab_type.as_deref());
    judged(&subject.target, chain.to_vec(), rows, game, visibility).listing(subject, basis)
}

/// A subject's listing but the subject and its basis, from its own
/// target, its chain, the rows, its game side and its place's
/// visibility: the one maker of the manual side, the relation and the
/// effective price.
fn judged(
    own: &PriceTarget,
    chain: Vec<PriceTarget>,
    rows: &Rows,
    game: GameSide,
    visibility: Visibility,
) -> Judged {
    let (manual, unreadable) = manual_side(&chain, rows);
    let unknown = match visibility {
        Visibility::NotKnown(_) => candidate(&game).is_some(),
        Visibility::Public | Visibility::NotPublic | Visibility::NoStash | Visibility::Folder => {
            false
        }
    };
    let (relation, why) = relate(
        manual.as_ref().map(|m| &m.value),
        unreadable.as_ref(),
        &game.reading,
        unknown,
    );
    let effective = effective(
        &chain,
        manual.as_ref(),
        unreadable.as_ref(),
        &game,
        own,
        visibility,
    );
    let why = if game.note_unread {
        format!("{why}; the note cannot be read")
    } else {
        why
    };
    let manual_problem =
        unreadable.map(|u| format!("the row on {} cannot be read: {}", u.target, u.why));
    Judged {
        chain,
        manual,
        manual_problem,
        game,
        relation,
        why,
        effective,
    }
}

/// A [`Listing`] but its subject and its basis: what the listing state
/// says of a subject from its place in the frame alone. Each field is the
/// listing's of the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub chain: Vec<PriceTarget>,
    pub manual: Option<ManualSide>,
    pub manual_problem: Option<String>,
    pub game: GameSide,
    pub relation: Relation,
    pub why: String,
    pub effective: Effective,
}

impl Judged {
    /// The listing, given the subject and the basis.
    pub fn listing(self, subject: Subject, basis: Basis) -> Listing {
        let Judged {
            chain,
            manual,
            manual_problem,
            game,
            relation,
            why,
            effective,
        } = self;
        Listing {
            subject,
            chain,
            manual,
            manual_problem,
            game,
            relation,
            why,
            effective,
            basis,
        }
    }
}

/// The listing state's reading of the container an item sits in
/// ([`Frame::container`]): everything an item's listing takes from where
/// it sits, so that two items of one id, one note and one note read or
/// not, in containers of equal readings, are listed alike under equal
/// rows ([`Frame::item_in`]). A caller that holds an item's listing
/// compares this and the rows to know it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container {
    /// The subject's `location`: the tab or substash, the character, or
    /// the tab an item's row names where the frame holds none of that id.
    pub location: PriceTarget,
    /// The chain above the item: its container's target, then what the
    /// manual side walks to from there (C70).
    pub chain: Vec<PriceTarget>,
    /// The tab half of the game side, before the item's note: the name
    /// and `public` of the tab C80 chooses, none at a character.
    pub game: GameSide,
    /// A subject's `league_unknown`: a character whose listing gave no
    /// league.
    pub league_unknown: bool,
    /// A substash's: its tab's GGG type (`UniqueStash`, `MapStash`, …),
    /// where its tab is on record; none elsewhere. What the site shows of
    /// an item in it turns on it ([`crate::site`]).
    pub parent_type: Option<String>,
}

impl Container {
    /// Whether the site sees an item's note here: known at a tab whose
    /// listing gave its flag, known not at a character (no stash to
    /// publish), and not known at a tab no listing was received for, a
    /// folder, a substash whose parent is not on record or a tab the frame
    /// does not hold.
    fn seen(&self) -> Option<bool> {
        match self.visibility() {
            Visibility::Public => Some(true),
            Visibility::NotPublic | Visibility::NoStash => Some(false),
            Visibility::Folder | Visibility::NotKnown(_) => None,
        }
    }

    /// Whether the index can see this container's tab, by its location
    /// and its tab half ([`Visibility::of`]); an item's, so with no tab
    /// type.
    pub fn visibility(&self) -> Visibility {
        Visibility::of(&self.location, &self.game, None)
    }
}

/// What the listing state says of one item ([`Frame::item`]): where it
/// sits and whether its character has no league, which its subject
/// carries, and all its listing says but the subject and the basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemListing {
    /// The container it sits in, a subject's `location`: its tab or
    /// substash, its character, or the tab its row names where the frame
    /// holds none of that id.
    pub location: PriceTarget,
    /// A subject's `league_unknown`: its character's listing gave no
    /// league.
    pub league_unknown: bool,
    pub judged: Judged,
}

/// The listing state of one (realm, league) but its items: the one maker
/// of what it says of an item (C46), made once from a pricing snapshot's
/// everything but its items — the realm, the tabs with each one's game
/// side, the characters and the rows indexed by target — and asked of
/// each item. [`resolve`] asks it of the snapshot's items; a caller that
/// holds its items already (the search) asks it of those, over a
/// [`PricingFrame`]. An item's answer depends on its id, its note,
/// whether the note was read, the reading of its container
/// ([`Container`]) and the frame's rows alone ([`Frame::item_in`]).
pub struct Frame<'a> {
    realm: Realm,
    table: &'static CurrencyTable,
    rows: Rows,
    /// In the snapshot's order of tabs.
    tabs: Vec<TabInfo<'a>>,
    /// Each tab's place in `tabs` by its id, the last where an id is
    /// held twice.
    tab_by_id: HashMap<&'a str, usize>,
    characters: HashMap<&'a str, &'a CharacterSnapshot>,
}

impl<'a> Frame<'a> {
    /// The realm the frame is of.
    pub fn realm(&self) -> Realm {
        self.realm
    }

    /// The currency table the frame read its texts by.
    pub fn table(&self) -> &'static CurrencyTable {
        self.table
    }

    /// The frame of a [`PricingFrame`]: fails only on a currency table this
    /// build cannot load and a realm word it does not know.
    pub fn of(frame: &'a PricingFrame) -> Result<Frame<'a>, ListingError> {
        Frame::new(
            &frame.realm,
            &frame.tabs,
            &frame.characters,
            &frame.buyouts,
            &frame.unreadable_buyouts,
        )
    }

    fn new(
        realm: &str,
        tabs: &'a [PricingTab],
        characters: &'a [CharacterSnapshot],
        buyouts: &[AnnotationRow],
        unreadable: &[UnreadableRow],
    ) -> Result<Frame<'a>, ListingError> {
        let table = currency::table().map_err(ListingError::Currency)?;
        let realm = Realm::parse(realm).ok_or_else(|| ListingError::UnknownRealm {
            realm: realm.into(),
        })?;
        let rows = index_rows(buyouts, unreadable, realm);
        let tabs = tab_infos(tabs, realm, table);
        let tab_by_id = tabs
            .iter()
            .enumerate()
            .map(|(at, info)| (info.tab.id.as_str(), at))
            .collect();
        let characters = characters.iter().map(|c| (c.id.as_str(), c)).collect();
        Ok(Frame {
            realm,
            table,
            rows,
            tabs,
            tab_by_id,
            characters,
        })
    }

    /// What the listing state says of the item `id` at `location_kind`
    /// (`stash` or `character`) `location_id`, its raw note and whether
    /// the store could read it: [`Frame::item_in`] its container's
    /// reading.
    pub fn item(
        &self,
        id: &str,
        location_kind: &str,
        location_id: &str,
        note: Option<&str>,
        note_unread: bool,
    ) -> ItemListing {
        self.item_in(
            id,
            &self.container(location_kind, location_id),
            note,
            note_unread,
        )
    }

    /// The reading of the container `location_kind` (`stash` or
    /// `character`) `location_id`: what every item in it takes from it.
    pub fn container(&self, location_kind: &str, location_id: &str) -> Container {
        let (location, chain, game, parent_type) = if location_kind == "character" {
            let location = PriceTarget::Character {
                id: location_id.into(),
            };
            (location.clone(), vec![location], no_game_side(), None)
        } else {
            match self.tab_by_id.get(location_id).map(|&at| &self.tabs[at]) {
                Some(info) => (
                    info.target.clone(),
                    info.chain.clone(),
                    info.game.clone(),
                    info.parent_type.clone(),
                ),
                // The snapshot's items are at its tabs by construction;
                // an item that is not is reported, never dropped.
                None => {
                    let location = PriceTarget::Tab {
                        realm: self.realm,
                        id: location_id.into(),
                    };
                    (location.clone(), vec![location], no_game_side(), None)
                }
            }
        };
        let league_unknown = location_kind == "character"
            && self
                .characters
                .get(location_id)
                .is_some_and(|c| c.league.is_none());
        Container {
            location,
            chain,
            game,
            league_unknown,
            parent_type,
        }
    }

    /// What the listing state says of the item `id` in `container`, its
    /// raw note and whether the store could read it: its chain is its own
    /// target then its container's; its game side is its note in front of
    /// its tab's. A function of these and the frame's rows alone, so two
    /// frames that read a container alike and hold equal rows say the
    /// same of every item in it.
    pub fn item_in(
        &self,
        id: &str,
        container: &Container,
        note: Option<&str>,
        note_unread: bool,
    ) -> ItemListing {
        let own = PriceTarget::Item { id: id.into() };
        let mut chain = Vec::with_capacity(container.chain.len() + 1);
        chain.push(own.clone());
        chain.extend(container.chain.iter().cloned());
        let game = with_note(
            container.game.clone(),
            container.seen(),
            note,
            note_unread,
            self.table,
        );
        ItemListing {
            location: container.location.clone(),
            league_unknown: container.league_unknown,
            judged: judged(&own, chain, &self.rows, game, container.visibility()),
        }
    }
}

fn character_subject(c: &CharacterSnapshot) -> Subject {
    Subject {
        target: PriceTarget::Character { id: c.id.clone() },
        name: c.name.clone(),
        type_line: String::new(),
        stack_size: None,
        tab_type: None,
        location: None,
        container: None,
        socketed_in: None,
        x: None,
        y: None,
        inventory_id: None,
        index: None,
        league_unknown: c.league.is_none(),
    }
}

fn item_subject(item: &ItemSnapshot, location: PriceTarget, league_unknown: bool) -> Subject {
    Subject {
        target: PriceTarget::Item {
            id: item.id.clone(),
        },
        name: item.name.clone(),
        type_line: item.type_line.clone(),
        stack_size: item.stack_size,
        tab_type: None,
        location: Some(location),
        container: item.container.clone(),
        socketed_in: item.socketed_in.clone(),
        x: item.x,
        y: item.y,
        inventory_id: item.inventory_id.clone(),
        index: None,
        league_unknown,
    }
}

/// Resolve the listing state of one snapshot: every subject's two sides
/// and relation, the row accounting, the counts. Pure — the snapshot and
/// the shipped currency table in, the report out; the only failures are
/// a table this build cannot load and a realm word it does not know.
/// Each item's listing is its [`Frame`]'s, the subject and basis added.
pub fn resolve(snapshot: &PricingSnapshot) -> Result<ListingReport, ListingError> {
    let uncounted: Vec<PricingTab> = snapshot.tabs.iter().map(TabSnapshot::uncounted).collect();
    let frame = Frame::new(
        &snapshot.realm,
        &uncounted,
        &snapshot.characters,
        &snapshot.buyouts,
        &snapshot.unreadable_buyouts,
    )?;
    let realm = frame.realm;
    let rows = &frame.rows;
    let tabs = &frame.tabs;

    let mut listings =
        Vec::with_capacity(tabs.len() + snapshot.characters.len() + snapshot.items.len());
    let mut counts = Counts::default();
    for info in tabs {
        let subject = Subject {
            target: info.target.clone(),
            name: info.tab.name.clone(),
            type_line: String::new(),
            stack_size: None,
            tab_type: Some(info.tab.r#type.clone()),
            location: None,
            container: None,
            socketed_in: None,
            x: None,
            y: None,
            inventory_id: None,
            index: info.tab.idx,
            league_unknown: false,
        };
        let game = info.game.clone();
        // A name that reads as a price, public or not: the owner's
        // remove-only tabs are the case, and the public
        // count beside it says how many the index can see.
        if info.kind != TabKind::Folder
            && info.kind != TabKind::Substash
            && game
                .tab_name
                .as_ref()
                .is_some_and(|t| t.reading.price().is_some())
        {
            counts.priced_tabs += 1;
            match Visibility::of(&info.target, &game, Some(&info.tab.r#type)) {
                Visibility::Public => counts.priced_tabs_public += 1,
                Visibility::NotPublic
                | Visibility::NoStash
                | Visibility::Folder
                | Visibility::NotKnown(_) => {}
            }
        }
        if info.kind != TabKind::Folder
            && info.kind != TabKind::Substash
            && game
                .tab_name
                .as_ref()
                .is_some_and(|t| matches!(t.reading, GamePrice::Invalid { .. }))
        {
            counts.invalid_tab_names += 1;
        }
        let basis = Basis {
            response: info.tab.listed_response,
            at: info.tab.listed_at,
            at_age: None,
        };
        listings.push(listing(subject, &info.chain, rows, game, basis));
    }
    for c in &snapshot.characters {
        let subject = character_subject(c);
        let chain = [subject.target.clone()];
        let basis = Basis {
            response: c.listed_response,
            at: c.listed_at,
            at_age: None,
        };
        listings.push(listing(subject, &chain, rows, no_game_side(), basis));
    }
    counts.containers = listings.len();
    for item in &snapshot.items {
        let ItemListing {
            location,
            league_unknown,
            judged,
        } = frame.item(
            &item.id,
            &item.location_kind,
            &item.location_id,
            item.note.as_deref(),
            item.note_unread,
        );
        let subject = item_subject(item, location, league_unknown);
        let basis = Basis {
            response: item.seen_response,
            at: Some(item.last_seen),
            at_age: None,
        };
        let l = judged.listing(subject, basis);
        counts.items += 1;
        if league_unknown {
            counts.league_unknown += 1;
        }
        *counts
            .by_relation
            .entry(l.relation.to_string())
            .or_default() += 1;
        *counts
            .by_game_statement
            .entry(l.game_statement().to_string())
            .or_default() += 1;
        if l.game
            .note
            .as_ref()
            .is_some_and(|n| matches!(n.reading, GamePrice::Invalid { .. }))
        {
            counts.invalid_notes += 1;
        }
        if GameText::InvalidTabName.holds(&l.game) {
            counts.invalid_tab_name_items += 1;
        }
        if l.game.reading.price().is_some() {
            counts.game_priced += 1;
        }
        if l.manual.as_ref().is_some_and(|m| m.inherited) {
            counts.inherited += 1;
        }
        *counts
            .by_effective
            .entry(l.effective.side_word().to_string())
            .or_default() += 1;
        if l.game.residue {
            counts.residue += 1;
        }
        listings.push(l);
    }
    for relation in Relation::ALL {
        counts.by_relation.entry(relation.to_string()).or_default();
    }
    for side in ["game", "manual", "none", "unresolved"] {
        counts.by_effective.entry(side.into()).or_default();
    }

    // C162: the report's non-folder containers, each with its own last
    // fetch (a container's basis is its listing, never its fetch)
    let places: Vec<(FetchedLocation, Option<i64>)> = tabs
        .iter()
        .filter(|info| info.kind != TabKind::Folder)
        .map(|info| {
            let at = FetchedLocation {
                kind: "stash".into(),
                id: info.tab.id.clone(),
                name: location_name(&info.tab.name),
                realm: snapshot.realm.clone(),
                league: Some(snapshot.league.clone()),
            };
            (at, info.tab.fetched_at)
        })
        .chain(snapshot.characters.iter().map(|c| {
            let at = FetchedLocation {
                kind: "character".into(),
                id: c.id.clone(),
                name: location_name(&c.name),
                realm: snapshot.realm.clone(),
                league: c.league.clone(),
            };
            (at, c.fetched_at)
        }))
        .collect();

    let mut accounting = rows.accounting.clone();
    let subjects: std::collections::BTreeSet<&PriceTarget> =
        listings.iter().map(|l| &l.subject.target).collect();
    for (target, row) in &rows.by_target {
        if subjects.contains(target) {
            accounting.applied += 1;
        } else {
            accounting.unmatched.push(row.side(target, false));
        }
    }
    accounting.counted();

    let header = ReportHeader {
        schema: LISTING_SCHEMA,
        account_uuid: snapshot.account_uuid.clone(),
        account_name: snapshot.account_name.clone(),
        realm,
        league: snapshot.league.clone(),
        taken_at: snapshot.taken_at,
        taken_at_age: None,
        stash_listing_fetched_at_age: None,
        character_listing_fetched_at_age: None,
        stash_listing: snapshot.stash_listing,
        character_listing: snapshot.character_listing,
        note_parser_version: NOTE_PARSER_VERSION,
        currency_table_version: CURRENCY_TABLE_VERSION,
    };
    Ok(ListingReport {
        facts: Facts::of(&places, &header.bases()),
        header,
        counts,
        rows: accounting,
        listings,
    })
}

#[cfg(test)]
#[path = "../unit/tests/listing.rs"]
mod tests;

#[cfg(test)]
#[path = "../unit/tests/listing_before.rs"]
mod before;
