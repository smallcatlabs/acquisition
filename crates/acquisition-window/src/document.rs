//! What a page draws: one document for every ask.
//!
//! A page holds no rule (C16, C46): it draws what a document says and
//! decides nothing from it. So a document says everything a page would
//! otherwise work out: each group of the form with whether it stands
//! open, each input with the text it holds, each line with what it says
//! of that text, each stat group a person added with the kinds it may
//! be and where a finder stands, each column of the list with its head,
//! whether it orders and is ordered by and whether a person added it,
//! each row with its
//! index, its depth and its cells as text, the row to bring into view,
//! and a key that says whether rows a page already holds are still rows
//! of this list.
//!
//! **A refused form draws no rows, by its type.** [`Body`] is one of
//! three things, and only [`Body::Drawn`] has rows, a count or a basis.
//! A form that makes no query answers [`Body::Refused`]: the address
//! still moves on (every act leaves a state), the form still says each
//! text as typed, and there is nothing a page could draw in the list's
//! place, so it keeps what it shows until a text that binds draws. It
//! keeps it within one search: a document for another search than the
//! one a page holds ([`Document::search`]) lets go all it held.
//!
//! Every [`Body::Drawn`] carries its basis (C98, one basis per answer);
//! the other two are derived from no corpus and carry none.

use acquisition_search::corpus::Basis;
use acquisition_search::places::Kind;
use serde::Serialize;

use crate::form::{Refusal, Told};
use crate::state::By;

/// The answer to one ask.
#[derive(Debug, Clone, Serialize)]
pub struct Document {
    /// The state the acts left, as its address: the page writes it into
    /// its URL and sends it back with its next ask, unread.
    pub address: String,
    /// The leagues the store lists, a realm's after another's, each in
    /// name order (`Store::leagues_held`): what a person chooses where
    /// the window stands from.
    pub leagues: Vec<LeagueChoice>,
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
    Refused(Refusal),
    /// The list.
    Drawn(Box<Drawn>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LeagueChoice {
    pub realm: String,
    pub name: String,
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
    /// What its head says: a value's is the label of the form's line that
    /// compares it, else the text of a stat line the search holds that
    /// reads it, else the text of the entry a person added it by, else
    /// its text (`crate::columns`).
    pub head: String,
    /// Whether a click on it orders the list.
    pub orders: bool,
    /// The order the list stands in by this column, where it does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordered: Option<Ordered>,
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
    /// The basis every row, count and card here was made at.
    pub basis: Basis,
    /// The query the form means, as the search prints it: empty where
    /// nothing filters.
    pub query: String,
    /// The items the list holds under the query, in every place of the
    /// league, open or not.
    pub items: usize,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct List {
    /// Equal for two documents exactly where a row index means the same
    /// row in both, drawn with the same cells: the same basis, league,
    /// query, order, layout, open places and values, whatever is picked. A page may keep rows it was
    /// handed under an equal key, and holds none under another.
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
    /// page asked for the rows around it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reveal: Option<usize>,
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
        #[serde(skip_serializing_if = "Option::is_none")]
        kind: Option<Kind>,
        count: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        open: Option<bool>,
        never_fetched: bool,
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

/// An item as its panel draws it: sections of lines, the properties, the
/// item level and the requirements first, then the item's lines by their
/// source in the order the search reads them (`ShownItem::lines`), and
/// last its note where it has one; the order the game's panel draws them
/// in is not known to this crate. Each line is text and nothing else.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Card {
    pub id: String,
    /// The item's name and type line, each where it has one.
    pub name: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rarity: Option<String>,
    /// The URL of the item's art, which the browser fetches and the
    /// program never does (C140, item art is the browser's).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub sections: Vec<Section>,
    /// Where it lies, in words.
    pub lies: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Section {
    /// What the lines are, for the page's colours: `property`,
    /// `item_level`, `requirement`, a line's source as the search names
    /// it (`implicit`, `explicit`, `crafted`, …), or `note`. A section
    /// holds a line at least.
    pub kind: String,
    pub lines: Vec<String>,
}
