//! What a page draws: one document for every ask.
//!
//! A page holds no rule (C16, C46): it draws what a document says, so a
//! document says everything a page would otherwise work out.
//!
//! **A refused form draws no rows, by its type.** [`Body`] is one of
//! three things, and only [`Body::Drawn`] has rows or a count.
//! A form that makes no query answers [`Body::Refused`]: the address
//! still moves on (every act leaves a state), the form still says each
//! text as typed, and there is nothing a page could draw in the list's
//! place, so it keeps what it shows until a text that binds draws, and
//! says beside it the one sentence the refusal carries ([`Refused::says`]).
//! It keeps it within one search: a document for another search than
//! the one a page holds ([`Document::search`]) lets go all it held.
//!
//! Every document carries its basis, whatever its body (C98, one basis
//! per answer): what a page compares with the basis that stands, to know
//! that the store has moved past what it shows (C16).

use acquisition_search::corpus::Basis;
pub use acquisition_search::panel::{Block, Drawn as CardLine};
use acquisition_search::places::Kind;
use serde::Serialize;

use crate::form::{Refusal, Told};
use crate::state::{By, League};

/// The answer to one ask.
#[derive(Debug, Clone, Serialize)]
pub struct Document {
    /// The state the acts left, as its address: the page writes it into
    /// its URL and sends it back with its next ask, unread.
    pub address: String,
    /// The basis everything here was made at: the corpus's where the body
    /// is a league's, else the store's as it stood.
    pub basis: Basis,
    /// The league the window stands in, listed by the store or not; absent
    /// in none. What a page shows a league's own lines by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<League>,
    /// What a person chooses where the window stands from: the leagues the
    /// store lists something of, a realm's after another's, each in name
    /// order (`Store::leagues_held`); then the others the account's league
    /// list names (`Store::league_list`), the newest first.
    pub leagues: Vec<LeagueChoice>,
    /// What the store says of itself, whatever stands in the list's
    /// place: where it lists no league of the account's items, the one
    /// sentence the program that holds the window gives
    /// ([`crate::Window::ask`]), which a page draws in place of the
    /// leagues to choose from, or first in the notice of a list or a refused
    /// search.
    /// Absent where the store lists something of a league. It is the document's, not a
    /// body's, so no body can be drawn without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    /// How much of the league shown the store holds, in one sentence that
    /// always stands, whatever the query, the layout or the body: what is
    /// not updated yet, what was never looked up, or that all is here.
    /// Absent where no league is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    /// How old what the store holds of that league is; none where no
    /// league is shown, or nothing of it was fetched.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ages: Vec<Aged>,
    /// The searches, in order.
    pub searches: Vec<SearchTab>,
    /// The key of the search shown. All a page holds between documents
    /// is that search's: one drawn for another search lets go the rows,
    /// the heads, the card and the stat lines it held.
    pub search: String,
    /// The form, group by group in the order drawn, each input with its
    /// text as the state holds it.
    pub form: Vec<FormGroup>,
    /// How the list is laid out.
    pub by: By,
    pub body: Body,
}

/// What stands in the list's place.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    /// The window stands in no league: nothing is listed until one is
    /// chosen.
    Choose,
    /// The form makes no query.
    Refused(Refused),
    /// The list.
    Drawn(Box<Drawn>),
}

/// A form that makes no query: why, and what the list says of itself
/// while it stands.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Refused {
    /// The input whose text cannot be read, and why: a page draws the
    /// words under that input's line.
    #[serde(flatten)]
    pub refusal: Refusal,
    /// The one sentence a page draws in the list's notice, as it draws a
    /// drawn list's (`Drawn::says`): that this search is not run until
    /// the input can be read, by the label the form draws the input's
    /// line under and the input's part where it has one (a stat group's
    /// own bound by the group's kind's words), then the refusal's words.
    pub says: String,
}

/// A moment, and what it was: a page draws the words, then how long ago
/// that is by its own clock, since a document stands on a page for hours.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Aged {
    pub says: &'static str,
    /// Seconds since 1970.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LeagueChoice {
    pub realm: String,
    pub name: String,
    /// The league in words, the window's one name for it
    /// (`acquisition_search::words::league_named`): what a page draws.
    pub says: String,
    /// How many tabs and characters the store lists of it, in words: a
    /// folder and a page are no tab to a player.
    pub holds: String,
    /// When the oldest of its tabs and characters was fetched; none before
    /// one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oldest: Option<Aged>,
    /// The one the window stands in.
    pub shown: bool,
}

/// One search's tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchTab {
    /// What an act names the search by: its show, its name, its close.
    pub key: String,
    pub name: String,
    pub shown: bool,
}

/// One group of the form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormGroup {
    /// What a click on its heading names it by.
    pub group: String,
    /// Its heading. A group with none cannot be closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub open: bool,
    /// Its lines, where it stands open: a closed group draws none.
    pub lines: Vec<FormLine>,
    /// The stat groups a person added, where this is the stat section
    /// and it stands open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats: Option<StatSection>,
}

/// The stat section's own: its groups in order, and what a person adds
/// to it by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatSection {
    pub groups: Vec<StatGroup>,
    /// The kinds a group may be, in the order offered, each the kind an
    /// act carries and the words drawn: what a group's own choice lists,
    /// and what the choice after the groups adds a group by.
    pub kinds: Vec<(&'static str, &'static str)>,
    /// Whether a finder stands after the groups whose pick names no
    /// group: where the search holds none. Every group has a finder of
    /// its own, whose pick names it.
    pub finder: bool,
}

/// One stat group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatGroup {
    /// What an act names it by: the choice of its kind, its remove, and
    /// a pick of its finder.
    pub key: String,
    /// Its kind, one of the section's `kinds`.
    pub kind: &'static str,
    /// Its own inputs: the bounds a count or a sum takes.
    pub inputs: Vec<FormInput>,
    /// What its clause says of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub told: Option<Told>,
    /// Its stats, in order, each with what a remove names it by and the
    /// vocabulary's group it is of.
    pub lines: Vec<FormLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormLine {
    pub label: String,
    /// Where a person types. A line with none is a filter the search
    /// does not run, and `told` says why.
    pub inputs: Vec<FormInput>,
    /// What the line says of itself: of the text it holds, or of having
    /// no input. Where it does not run, its texts filter nothing while
    /// this stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub told: Option<Told>,
    /// What a remove names it by, where a person added it: a stat's key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The group the vocabulary lists a stat under (`explicit`,
    /// `pseudo`), which tells two stats of one text apart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormInput {
    /// What an edit names it by.
    pub name: String,
    /// Its own word beside it, where its line has several: `min`, `r`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<&'static str>,
    pub control: Control,
    /// The choices of a [`Control::Choice`], each the value an edit
    /// carries and the words drawn.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<(String, String)>,
    /// Its text as the state holds it.
    pub text: String,
}

/// How an input is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    Text,
    Number,
    Choice,
    Query,
}

/// One column of the list: Name, Price, or a value its rows carry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ColumnHead {
    /// What an order act names it by: the name's order, `price`, or the
    /// value's canonical text.
    pub name: String,
    /// What its head says ([`crate::columns`]).
    pub head: String,
    /// Whether a click on it orders the list.
    pub orders: bool,
    /// The order the list stands in by this column, where it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordered: Option<Ordered>,
    /// What a pointer resting on it says: the order the list stands in by
    /// it, in the search's words where the column is an order word's
    /// (`OrderWord::said`: the price's says its currency comes first), or
    /// what its head says; and by tab, that its order is within each place.
    pub said: String,
    /// Where a person added it, the id of the entry it was added by: what
    /// its control that removes it sends.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ordered {
    Asc,
    Desc,
}

/// The list, and the item picked.
#[derive(Debug, Clone, Serialize)]
pub struct Drawn {
    /// The query the form means, as the search prints it: empty where
    /// nothing filters.
    pub query: String,
    /// The items the list holds under the query, in every place of the
    /// league, open or not.
    pub items: usize,
    /// What the list says of itself, in order, which a page draws as one
    /// notice beside the list, after the store's ([`Document::notice`]):
    /// each line or stat group of the form that holds a text or a stat
    /// and is not run, by the label the form draws it under and with what
    /// it is told, so a list drawn without it says so; then how many items
    /// the search could not decide and why, or, where it decided every one
    /// and the list holds none, that no item matches, but where nothing of
    /// the league has been updated yet, which [`Document::updated`] says.
    /// Empty for a list that is the whole answer and holds an item.
    pub says: Vec<String>,
    pub list: List,
    /// The id of the item picked, where it lies in the league shown,
    /// in a place open or not: the page marks the row of that id. A row
    /// says nothing of the pick, so rows a page keeps stay true when the
    /// pick moves. The address holds what was picked wherever it lies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick: Option<String>,
    /// The picked item's card, wherever `pick` stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    /// What a page says over the card where the search leaves its item out,
    /// so the card is of no row of the list. An item whose place is only
    /// closed is not left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlisted: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct List {
    /// Equal for two documents exactly where a row index means the same
    /// row in both, drawn with the same cells: the same basis, league,
    /// query, order, layout, open places and values, whatever is picked. A
    /// page may keep rows it was handed under an equal key, and holds none
    /// under another.
    pub key: String,
    /// The columns, in order: Name, Price, then the values every row of
    /// the list carries, one list however it is scrolled. A refused form
    /// draws no list, so a page keeps the heads of the rows it keeps.
    pub columns: Vec<ColumnHead>,
    /// How many rows the list has.
    pub rows: usize,
    /// The rows drawn: those wanted that the list has, in order.
    pub drawn: Vec<Row>,
    /// A row to bring into view: the pick's, where a key moved it or the
    /// page asked for the rows around it, or the first, where a key asked
    /// for the top or an order was chosen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reveal: Option<usize>,
}

/// What a place's own control fetches, the word a page sends back with
/// the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fetch {
    /// A tab, or one page of a map or unique tab, alone.
    Tab,
    /// A map or unique tab with its pages.
    Pages,
    Character,
}

/// A place's own control: what it fetches, and what its button says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Fetches {
    pub fetch: Fetch,
    pub label: &'static str,
}

impl From<Fetch> for Fetches {
    fn from(fetch: Fetch) -> Fetches {
        let label = match fetch {
            Fetch::Tab | Fetch::Character => "Refresh",
            // its click offers first, the count said
            Fetch::Pages => "Refresh with pages…",
        };
        Fetches { fetch, label }
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Row {
    Head {
        row: usize,
        depth: usize,
        /// What a toggle names it by; empty where it cannot be closed.
        place: String,
        name: String,
        /// What tells it from the others where its name does not, drawn
        /// beside the name: that a character is one, or a tab's or a
        /// page's place where another has its name.
        #[serde(skip_serializing_if = "Option::is_none")]
        beside: Option<String>,
        /// What a pointer resting on it says: the id of a page not
        /// called by the name GGG gave it.
        #[serde(skip_serializing_if = "Option::is_none")]
        hint: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<Kind>,
        /// The items under it that the query matches, of those here.
        count: usize,
        /// What a page draws beside the name: the count, and beside it what
        /// under the head is not updated yet, or, of a place whose own items
        /// are still to come, that it is not.
        counted: String,
        /// When the oldest under it was fetched, seconds since 1970; none
        /// before anything was, and on the head of every item.
        #[serde(skip_serializing_if = "Option::is_none")]
        fetched: Option<i64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        open: Option<bool>,
        never_fetched: bool,
        /// The button that fetches this place alone; absent on a folder and
        /// on the head of every item.
        #[serde(skip_serializing_if = "Option::is_none")]
        control: Option<Fetches>,
    },
    Item {
        row: usize,
        depth: usize,
        /// What a pick names it by.
        id: String,
        /// The item's rarity as GGG says it, for the page's colours.
        #[serde(skip_serializing_if = "Option::is_none")]
        rarity: Option<String>,
        /// A text for each column, in the columns' order: blank where
        /// the item has nothing to show there.
        cells: Vec<String>,
    },
}

/// The query an item gives (`acquisition_search::like`), as a card's
/// button asks it: in a search added for it (`Act::MoreLike`), so what the
/// form held stays in its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct More {
    /// What the button says.
    pub label: &'static str,
    pub query: String,
    /// What of the item the query is without, in words, where it is
    /// without any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<String>,
}

/// What the card's button "Copy item" copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Copies {
    /// The item as the game writes it (`acquisition_search::game_text`).
    Text(String),
    /// Why there is no text and no button, in words.
    Not(String),
}

/// An item as the game's panel draws it: its name, its frame, its art,
/// and its panel (`acquisition_search::panel`), the blocks of lines in
/// the order and blocks of GGG's own item template, every string the
/// item displays once. Each line is a kind and a text and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Card {
    pub id: String,
    /// The item's name and type line, each where it has one.
    pub name: Vec<String>,
    /// GGG's `frameTypeId`, for the head's colour: a gem, a currency and
    /// a card have no rarity, and every item has a frame.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<String>,
    /// The URL of the item's art, which the browser fetches and the
    /// program never does (C140, item art is the browser's).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The item as the game's own text; absent of a poe2 item, whose text
    /// is not known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copies: Option<Copies>,
    /// The button that finds more like it; absent where nothing it
    /// displays can be searched by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more: Option<More>,
    /// What it is priced at and where the price comes from, or why the
    /// price is not known, then whether the trade site shows it: a line
    /// each, in words, and none for what there is nothing to say of.
    pub priced: Vec<String>,
    /// The panel's blocks, none empty: a page draws a rule between two.
    pub blocks: Vec<Block>,
    /// Where it lies, in words: each place as its head in the list says it.
    pub lies: String,
}
