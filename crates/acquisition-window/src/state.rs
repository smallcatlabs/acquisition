//! What a window asks: the state, the one text it is written as, and
//! what a person did to it.
//!
//! **The state is the page's address** (C16, a page's identity is its
//! URL). [`State::address`] writes it as one text and [`State::read`]
//! reads that text back; that pair is the only codec the state has. A
//! document hands the page the address, the page writes it into its URL
//! and sends it back whole with its next ask, and never looks inside it:
//! there is no second spelling of the state for a page and the program
//! to disagree over.
//!
//! **A state names only what its tables hold.** Every field is private
//! and [`State::read`] is the one way in from outside: a text of an
//! input the form ([`crate::form::groups`]) has not, a group it has not,
//! an order the search cannot take ([`orderable`]), a realm that is
//! none, a search shown that is not there, a column the value listing
//! gives no value, one whose value an earlier column reads and one past
//! the room a search has ([`crate::columns::ROOM`]), are each dropped
//! there, once. Whatever reads a state
//! afterwards meets no such case.
//!
//! **Every act leaves a state.** An act is never refused: an edit lands
//! as typed, whatever it reads as, and an act that names what the window
//! has not changes nothing. What the state then means is the fold's to
//! say ([`crate::form::fold`]).
//!
//! **A search has a key of its own** ([`SearchKey`]): a number from a
//! count the state keeps, made as the search is added and never again,
//! as a stat line's is ([`crate::stats`]). The state shows a
//! search by its key, and four acts name one by it: a search added,
//! shown, named or closed (`State::add_search` and the rest). Named by
//! its place instead, the search after a closed one would take its
//! name, and an act sent before the close would land on another
//! search.
//!
//! **An act on a search names the search** ([`Act::On`]). Every act but
//! the window's own (the league, and the four above) is made on what one
//! search holds, and carries the key of the search the page had drawn
//! as a person made it: the types hold no such act without one. It is
//! done only where that search is the one shown as its turn comes, and
//! is otherwise not done, so keys typed as a search is added, or a click
//! made as one is closed, never land on another search. The acts after
//! it are done as ever.
//!
//! **Which places stand open** is a default and a flip
//! ([`Search::is_open`]; the user guide's page on searching, at
//! `acquisition-qt@da7b3cd4`, "Item list", as claims). The flips made
//! under a filter belong to that filter: `Search::edit` is the one way
//! a form's text changes, and it lets them go, so no act can change the
//! form and keep them. A flip names a place by its id and is read only
//! where the league shown lists that id, so another league's flips wait
//! there untouched and nothing clears them.
//!
//! **Which groups of the form stand open** is what holds a text and what
//! a person opened ([`Search::shows`]). A group that holds a text is
//! open whatever was clicked, so a filter in force is never hidden; and
//! an edit in a group opens it as a click does, so no edit closes the
//! group it was typed in. The stat section is one more such group,
//! which holds what keeps it open where it holds a stat or a text in
//! one of its lines ([`Search::shows_stats`]).
//!
//! **The columns a person added** ([`crate::columns::Added`]) are held
//! by the ids of the value listing's entries, in the order added, and
//! changed by two acts: one adds a column, one removes it. Neither is a
//! change of the form: no text and no flip goes.
//!
//! **A search's stat lines** ([`crate::stats`]) are changed by four
//! acts, and each that changes them is a change of the form as an edit
//! is: one private step follows every one (`Search::lines_changed`),
//! which drops the texts no input takes any longer and lets go the
//! flips made under the filter as it stood.

use std::collections::{BTreeMap, BTreeSet};

use acquisition_search::corpus::Realm;
use serde::{Deserialize, Serialize};

use acquisition_search::answer::{PLACE_ORDER, Request, Rows, Shape, View, order_word};

use crate::columns::{Added, read_in};
use crate::form::{self, Group, Texts};
use crate::kept::Source;
use crate::stats::{self, Stats, WireGroup};

/// A realm's league: where a window stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct League {
    pub realm: String,
    pub name: String,
}

impl League {
    /// The league `name` of `realm`, the realm spelled as the search
    /// spells it; none where the word is no one realm or the name is
    /// blank.
    pub fn read(realm: &str, name: &str) -> Option<League> {
        match Realm::parse(realm) {
            Ok(Realm::One(realm)) if !name.trim().is_empty() => Some(League {
                realm,
                name: name.to_string(),
            }),
            _ => None,
        }
    }
}

impl Source for &League {
    type Key = League;

    fn key(&self) -> League {
        (*self).clone()
    }
}

/// How the list is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    /// Under the tab or the character each item lies in.
    #[default]
    Tab,
    /// One list under one head.
    Item,
}

/// The order of the items inside each stretch of the list: by an order
/// word, the name's or the price's, or a value, or as they lie in their
/// place.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Order {
    /// The `sort` a rows view takes ([`orderable`]).
    sort: Option<String>,
    desc: bool,
}

impl Order {
    /// The `sort` a rows view takes, where the list is ordered: an order
    /// word or a value's canonical text.
    pub fn sort(&self) -> Option<&str> {
        self.sort.as_deref()
    }

    /// Largest first, or an order word the other way from its first.
    pub fn desc(&self) -> bool {
        self.desc
    }

    /// A click on the head of the column ordered by `sort`: a first
    /// click orders by it, a value's largest first and an order word the
    /// way its row in the search's table says (the name's from A, the
    /// price's smallest first); a second turns the order round; a third
    /// lets the items stand as they lie again.
    fn click(&mut self, sort: String) {
        let first = order_word(&sort).is_none_or(|word| word.first_desc);
        *self = match &self.sort {
            Some(by) if *by == sort && self.desc == first => Order {
                sort: Some(sort),
                desc: !first,
            },
            Some(by) if *by == sort => Order::default(),
            _ => Order {
                sort: Some(sort),
                desc: first,
            },
        };
    }
}

/// An order's list of values is its value's ([`crate::columns::Values`]):
/// which way it runs changes no column.
impl Source for &Order {
    type Key = Option<String>;

    fn key(&self) -> Option<String> {
        self.sort.clone()
    }
}

/// What an order keeps of `text`, a column's key or an address's sort:
/// an order word, by the search's own test of one, or a value the search
/// takes as a rows view's sort, by its canonical text (`Request::check`,
/// which binds it: `typeline` parses as a value and orders nothing). Any
/// other text, the order the items lie in among them, is none.
pub fn orderable(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(word) = order_word(text) {
        return Some(word.word.to_string());
    }
    if text.eq_ignore_ascii_case(PLACE_ORDER) {
        return None;
    }
    let canonical = acquisition_search::print_value(&acquisition_search::parse_value(text).ok()?);
    let asked = Request {
        view: View::from(Shape::Rows(Rows {
            sort: Some(canonical.clone()),
            ..Rows::default()
        })),
        ..Request::default()
    };
    asked.check().is_ok().then_some(canonical)
}

/// A search's key: the count of keys its window had made as this one
/// was made, from 1, and never made again, as a stat line's key is
/// ([`crate::stats::Key`]). Written as its digits wherever a text names
/// it: an act names a search by it, and the document's tab says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SearchKey(u32);

impl std::fmt::Display for SearchKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

/// One search: its key and name, a form, how its list is laid out and
/// ordered, which places a person opened or closed, and the item picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    key: SearchKey,
    name: String,
    texts: Texts,
    /// The stat lines a person added, whose inputs' texts lie in
    /// `texts`.
    stats: Stats,
    /// The groups of the form a person opened, by id: a headed group of
    /// the form's or the stat section, and no other.
    groups: BTreeSet<String>,
    /// The places flipped under the form's texts as they stand.
    under: BTreeSet<String>,
    /// The places flipped for good: a folder, always; any other place,
    /// with no filter in hand.
    kept: BTreeSet<String>,
    by: By,
    order: Order,
    /// The columns a person added.
    columns: Added,
    pick: Option<String>,
}

impl Search {
    /// A search as it is added: empty, under the default name.
    pub(crate) fn new(key: SearchKey) -> Search {
        Search {
            key,
            name: default_name(key),
            texts: Texts::default(),
            stats: Stats::default(),
            groups: BTreeSet::new(),
            under: BTreeSet::new(),
            kept: BTreeSet::new(),
            by: By::default(),
            order: Order::default(),
            columns: Added::default(),
            pick: None,
        }
    }

    /// What an act names it by.
    pub fn key(&self) -> SearchKey {
        self.key
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn texts(&self) -> &Texts {
        &self.texts
    }

    /// The stat lines a person added.
    pub fn stats(&self) -> &Stats {
        &self.stats
    }

    /// The search as a list in `realm` is made from it: what its order and
    /// its added columns read is what the filters they are named for ask
    /// there (`columns::read_in`). It is never the search a state holds.
    pub(crate) fn in_realm(&self, realm: &str) -> Search {
        let mut read = self.clone();
        read.columns = self.columns.in_realm(realm);
        read.order.sort = self.order.sort().map(|sort| read_in(realm, sort));
        read
    }

    pub fn by(&self) -> By {
        self.by
    }

    pub fn order(&self) -> &Order {
        &self.order
    }

    /// The columns a person added.
    pub fn columns(&self) -> &Added {
        &self.columns
    }

    /// The id of the item picked.
    pub fn pick(&self) -> Option<&str> {
        self.pick.as_deref()
    }

    /// Whether `place` stands open: its default, flipped where a person
    /// flipped it. A folder's default is open, and its flip is kept
    /// under every filter. Any other place is closed with no filter in
    /// hand and open under one, each with flips of its own: the ones
    /// made under a filter are that filter's.
    pub fn is_open(&self, place: &str, folder: bool, filtered: bool) -> bool {
        if folder {
            !self.kept.contains(place)
        } else if filtered {
            !self.under.contains(place)
        } else {
            self.kept.contains(place)
        }
    }

    /// `place` flipped, in the set [`Search::is_open`] reads it from.
    pub(crate) fn toggle(&mut self, place: &str, folder: bool, filtered: bool) {
        let flips = if folder || !filtered {
            &mut self.kept
        } else {
            &mut self.under
        };
        if !flips.remove(place) {
            flips.insert(place.to_string());
        }
    }

    /// Whether `group` of the form stands open: it has no heading to
    /// close it by, it holds a text, or a person opened it.
    pub fn shows(&self, group: &Group) -> bool {
        group.title.is_none() || self.texts.held_in(group) || self.groups.contains(&group.id)
    }

    /// Whether the stat section stands open: it holds what keeps it
    /// open (`Search::stats_held`), or a person opened it.
    pub fn shows_stats(&self) -> bool {
        self.stats_held() || self.groups.contains(stats::SECTION)
    }

    /// Whether the stat section holds what keeps it open: a stat, or a
    /// text in an input of one of its lines, as a text keeps a group of
    /// the form's open. So every input that holds a text is drawn, and a
    /// slip's refusal stands by its input wherever it is.
    fn stats_held(&self) -> bool {
        self.stats.holds_a_stat() || self.texts.iter().any(|(name, _)| self.stats.takes(name))
    }

    /// Whether the headed group `id` holds what keeps it open: a group
    /// of the form's a text, the stat section a stat or a text. None for
    /// a name that is neither.
    fn holds(&self, id: &str) -> Option<bool> {
        if id == stats::SECTION {
            return Some(self.stats_held());
        }
        headed(id).map(|group| self.texts.held_in(group))
    }

    /// A click on the heading of the group `group`: a closed group
    /// opens, and an open one closes unless it holds what keeps it open
    /// (a text; the stat section, a stat or a text), whatever is
    /// clicked. A name that is no headed group of the form, nor the stat
    /// section, changes nothing.
    pub(crate) fn heading(&mut self, group: &str) {
        if self.holds(group) == Some(false) && !self.groups.remove(group) {
            self.groups.insert(group.to_string());
        }
    }

    /// The input `input` holds `text`. The one way a form's text
    /// changes: the flips made under the texts as they stood go with
    /// them, and the input's group is one a person opened from here on,
    /// so blanking its last text does not close it. An input is the
    /// form's own or a stat line's the search holds, in that order
    /// (`crate::stats`, a name is never two things); a name that is
    /// neither changes nothing.
    pub(crate) fn edit(&mut self, input: &str, text: &str) {
        let group = if self.texts.set(input, text) {
            form::input(input)
                .filter(|(group, ..)| group.title.is_some())
                .map(|(group, ..)| group.id.as_str())
        } else if self.stats.takes(input) {
            self.texts.put(input, text);
            Some(stats::SECTION)
        } else {
            return;
        };
        self.under.clear();
        if let Some(group) = group {
            self.groups.insert(group.to_string());
        }
    }

    /// A stat group of `kind` added (`Stats::add_group`).
    pub(crate) fn add_group(&mut self, kind: &str) {
        if self.stats.add_group(kind) {
            self.lines_changed();
        }
    }

    /// The stat `id` added to the group whose key is written `group`,
    /// or with none to a group made to hold it (`Stats::add_stat`).
    pub(crate) fn add_stat(&mut self, id: &str, group: Option<&str>) {
        if self.stats.add_stat(id, group) {
            self.lines_changed();
        }
    }

    /// The stat group whose key is written `group` is of `kind`
    /// (`Stats::set_kind`): the texts its new kind takes no input for
    /// go.
    pub(crate) fn set_kind(&mut self, group: &str, kind: &str) {
        if self.stats.set_kind(group, kind) {
            self.lines_changed();
        }
    }

    /// The stat line whose key is written `line` removed, a group with
    /// its stats or one stat, and its texts with it (`Stats::remove`).
    pub(crate) fn remove(&mut self, line: &str) {
        if self.stats.remove(line) {
            self.lines_changed();
        }
    }

    /// What follows every change of the stat lines, as it follows an
    /// edit: the texts keep only what an input still takes, the flips
    /// made under the filter as it stood go, and the stat section is
    /// one a person opened from here on, so removing its last stat does
    /// not close it.
    fn lines_changed(&mut self) {
        let lines = &self.stats;
        self.texts
            .keep(|name| form::input(name).is_some() || lines.takes(name));
        self.under.clear();
        self.groups.insert(stats::SECTION.to_string());
    }

    pub(crate) fn lay_out(&mut self, by: By) {
        self.by = by;
    }

    /// A click on the head of the column `column`, by its key
    /// ([`Order`]'s three clicks): a key no order keeps ([`orderable`])
    /// changes nothing.
    pub(crate) fn order_by(&mut self, column: &str) {
        if let Some(sort) = orderable(column) {
            self.order.click(sort);
        }
    }

    /// The column the value listing's entry `id` adds (`Added::add`).
    pub(crate) fn add_column(&mut self, id: &str) {
        self.columns.add(id);
    }

    /// The column added by `id` removed (`Added::remove`).
    pub(crate) fn remove_column(&mut self, id: &str) {
        self.columns.remove(id);
    }

    pub(crate) fn pick_item(&mut self, item: Option<String>) {
        self.pick = item;
    }
}

/// A search's name where none is given: "Search" and its key.
fn default_name(key: SearchKey) -> String {
    format!("Search {key}")
}

/// The name `name` gives a search: the text as typed, a blank one the
/// default name.
fn name_of(key: SearchKey, name: &str) -> String {
    if name.trim().is_empty() {
        default_name(key)
    } else {
        name.to_string()
    }
}

/// The group of the form a heading names: one with a heading.
fn headed(id: &str) -> Option<&'static Group> {
    form::groups()
        .iter()
        .find(|group| group.title.is_some() && group.id == id)
}

/// What a window asks (the module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    league: Option<League>,
    /// Never empty.
    searches: Vec<Search>,
    /// The key of the search shown: always one a search holds.
    shown: SearchKey,
    /// The count of search keys made: no key at or under it is made
    /// again, whatever was closed meanwhile.
    made: u32,
}

impl Default for State {
    fn default() -> State {
        let key = SearchKey(1);
        State {
            league: None,
            searches: vec![Search::new(key)],
            shown: key,
            made: 1,
        }
    }
}

impl State {
    /// Where the window stands: none until a league is chosen.
    pub fn league(&self) -> Option<&League> {
        self.league.as_ref()
    }

    /// Every search, in order, at least one.
    pub fn searches(&self) -> &[Search] {
        &self.searches
    }

    /// The key of the search shown.
    pub fn shown(&self) -> SearchKey {
        self.shown
    }

    /// Where the search shown stands among [`State::searches`].
    fn at_shown(&self) -> usize {
        self.searches
            .iter()
            .position(|search| search.key == self.shown)
            .unwrap_or_default()
    }

    /// The search shown.
    pub fn search(&self) -> &Search {
        &self.searches[self.at_shown()]
    }

    /// What the form of the search shown means in the league the window
    /// stands in: its texts and its stat lines, folded ([`form::fold`]).
    pub fn fold(&self) -> form::Folded {
        let search = self.search();
        let realm = self
            .league
            .as_ref()
            .map(|league| Realm::One(league.realm.clone()));
        form::fold(&search.texts, &search.stats, realm.as_ref())
    }

    pub(crate) fn search_mut(&mut self) -> &mut Search {
        let at = self.at_shown();
        &mut self.searches[at]
    }

    /// The next key: one this window has never made. None where the
    /// count stands at the end of its number, so no key is made twice.
    fn next_key(&mut self) -> Option<SearchKey> {
        self.made = self.made.checked_add(1)?;
        Some(SearchKey(self.made))
    }

    /// Where the search whose key is written `search` stands.
    fn at(&self, search: &str) -> Option<usize> {
        self.searches
            .iter()
            .position(|held| held.key.to_string() == search)
    }

    /// A search added: a new one, after the last, under the default
    /// name, and shown. Nothing is added where the count has no room
    /// for its key.
    pub(crate) fn add_search(&mut self) {
        if let Some(key) = self.next_key() {
            self.searches.push(Search::new(key));
            self.shown = key;
        }
    }

    /// The search whose key is written `search` shown. A key no search
    /// holds changes nothing.
    pub(crate) fn show_search(&mut self, search: &str) {
        if let Some(at) = self.at(search) {
            self.shown = self.searches[at].key;
        }
    }

    /// The search whose key is written `search` named `name`, as typed:
    /// a blank name gives the default one. A key no search holds
    /// changes nothing.
    pub(crate) fn name_search(&mut self, search: &str, name: &str) {
        if let Some(at) = self.at(search) {
            let held = &mut self.searches[at];
            held.name = name_of(held.key, name);
        }
    }

    /// The search whose key is written `search` closed. Where it was
    /// shown, the one after it is, else the one before. The only search
    /// closed leaves a new one, as one added, where the count has room
    /// for its key, and is kept where it has none. A key no search holds
    /// changes nothing.
    pub(crate) fn close_search(&mut self, search: &str) {
        let Some(at) = self.at(search) else {
            return;
        };
        if self.searches.len() == 1 {
            if let Some(key) = self.next_key() {
                self.searches = vec![Search::new(key)];
                self.shown = key;
            }
            return;
        }
        let closed = self.searches.remove(at);
        if closed.key == self.shown {
            self.shown = self.searches[at.min(self.searches.len() - 1)].key;
        }
    }

    /// The window stands in `league`. Nothing else changes: a place's
    /// flip and the item picked are read only where the league shown
    /// holds them.
    pub(crate) fn stand_in(&mut self, league: &League) {
        if let Some(league) = League::read(&league.realm, &league.name) {
            self.league = Some(league);
        }
    }

    /// The state an address names. Total: a text no build wrote names
    /// the window as it opens, and whatever a table no longer holds is
    /// dropped (the module doc).
    ///
    /// The searches' keys: each key an address gives is kept first, the
    /// first search to carry one keeping it; the count is raised to the
    /// highest key kept; then each search with no key, or a key an
    /// earlier one keeps, takes the next key from the count, in order,
    /// so no key read from any address is one made before. A search the
    /// count has no room for is dropped. A key shown that no search
    /// holds shows the first.
    pub fn read(address: &str) -> State {
        let Wire {
            league,
            shown,
            made,
            searches,
        } = serde_json::from_str(address).unwrap_or_default();
        let mut kept = BTreeSet::new();
        let keyed: Vec<(Option<u32>, WireSearch)> = searches
            .into_iter()
            .map(|wire| {
                (
                    Some(wire.key).filter(|key| *key > 0 && kept.insert(*key)),
                    wire,
                )
            })
            .collect();
        let mut state = State {
            league: league.and_then(|l| League::read(&l.realm, &l.name)),
            searches: Vec::new(),
            shown: SearchKey(shown),
            made: made.max(kept.last().copied().unwrap_or_default()),
        };
        for (key, wire) in keyed {
            let Some(key) = key.map(SearchKey).or_else(|| state.next_key()) else {
                continue;
            };
            state.searches.push(Search::read(key, wire));
        }
        if state.searches.is_empty() {
            let Some(key) = state.next_key() else {
                return State::default();
            };
            state.searches.push(Search::new(key));
        }
        if !state
            .searches
            .iter()
            .any(|search| search.key == state.shown)
        {
            state.shown = state.searches[0].key;
        }
        state
    }

    /// The state as its address: [`State::read`] gives it back, equal.
    pub fn address(&self) -> String {
        let wire = Wire {
            league: self.league.clone(),
            shown: self.shown.0,
            made: self.made,
            searches: self.searches.iter().map(WireSearch::from).collect(),
        };
        serde_json::to_string(&wire).unwrap_or_default()
    }
}

/// The address's own shape: every key optional, so an address written
/// before a key existed still reads.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Wire {
    #[serde(skip_serializing_if = "Option::is_none")]
    league: Option<League>,
    /// The key of the search shown.
    shown: u32,
    /// The count of search keys made.
    made: u32,
    searches: Vec<WireSearch>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct WireSearch {
    /// Its key; none (0) in an address written before searches had one.
    key: u32,
    name: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    form: BTreeMap<String, String>,
    /// The stat groups, in order, and the count of keys made
    /// (`Stats::wire`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stats: Vec<WireGroup>,
    #[serde(skip_serializing_if = "is_zero_keys")]
    made: u32,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    groups: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    under: BTreeSet<String>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    kept: BTreeSet<String>,
    #[serde(skip_serializing_if = "is_by_tab")]
    by: By,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    desc: bool,
    /// The columns a person added, by the ids of the value listing's
    /// entries, in the order added.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    columns: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pick: Option<String>,
}

fn is_zero_keys(n: &u32) -> bool {
    *n == 0
}

fn is_by_tab(by: &By) -> bool {
    *by == By::Tab
}

impl Search {
    /// The search `key` an address's `wire` names (`State::read`).
    fn read(key: SearchKey, wire: WireSearch) -> Search {
        // the lines first: a text is read under the name of an input
        // the form has or a line read has, as an edit is
        let lines = Stats::read(wire.stats, wire.made);
        let mut texts = Texts::default();
        for (input, text) in &wire.form {
            if !texts.set(input, text) && lines.takes(input) {
                texts.put(input, text);
            }
        }
        let sort = wire.sort.as_deref().and_then(orderable);
        Search {
            key,
            name: name_of(key, &wire.name),
            texts,
            stats: lines,
            groups: wire
                .groups
                .into_iter()
                .filter(|id| id == stats::SECTION || headed(id).is_some())
                .collect(),
            under: wire.under,
            kept: wire.kept,
            by: wire.by,
            order: Order {
                desc: sort.is_some() && wire.desc,
                sort,
            },
            columns: Added::read(wire.columns),
            pick: wire.pick.filter(|id| !id.is_empty()),
        }
    }
}

impl From<&Search> for WireSearch {
    fn from(search: &Search) -> WireSearch {
        let (stats, made) = search.stats.wire();
        WireSearch {
            key: search.key.0,
            name: search.name.clone(),
            stats,
            made,
            form: search
                .texts
                .iter()
                .map(|(input, text)| (input.to_string(), text.to_string()))
                .collect(),
            groups: search.groups.clone(),
            under: search.under.clone(),
            kept: search.kept.clone(),
            by: search.by,
            sort: search.order.sort.clone(),
            desc: search.order.desc,
            columns: search.columns.ids(),
            pick: search.pick.clone(),
        }
    }
}

/// What a person did: an act of the window's own, or one made on what a
/// search holds, which names that search (the module doc).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Act {
    /// An act made on the search whose key is `search`, the one the page
    /// had drawn as the person made it: done only where that search is
    /// the one shown as its turn comes.
    On { search: String, act: SearchAct },
    /// Chose where the window stands.
    League(League),
    /// Clicked the control that adds a search.
    AddSearch,
    /// Clicked a search's tab, by the search's key.
    ShowSearch { search: String },
    /// Named a search in its tab, by its key: the name as typed.
    NameSearch { search: String, name: String },
    /// Clicked the control that closes a search, by its key.
    CloseSearch { search: String },
}

/// What a person did to what one search holds ([`Act::On`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum SearchAct {
    /// Typed in an input of the form, or chose one of its list: the
    /// input's whole text from here on.
    Edit { input: String, text: String },
    /// Clicked the heading of a group of the form, by the group's id.
    Heading { group: String },
    /// Added a stat group, of a kind as the site's query spells it.
    Group { kind: String },
    /// Picked a stat in a finder, by its id: into the stat group whose
    /// key is `group`, or with none into an And group made to hold it.
    Stat {
        id: String,
        #[serde(default)]
        group: Option<String>,
    },
    /// Chose the kind of the stat group whose key is `group`.
    Kind { group: String, kind: String },
    /// Removed a stat line, a group with its stats or one stat, by its
    /// key.
    Remove { line: String },
    /// Clicked the head of a place, by the place's id.
    Toggle { place: String },
    /// Clicked a column's head, by the column's key: the name's order or
    /// a value's text ([`orderable`]).
    Order { column: String },
    /// Picked an entry in the columns' finder, by its id in the value
    /// listing: the column it adds.
    AddColumn { id: String },
    /// Clicked the control that removes a column a person added, by the
    /// id it was added by.
    RemoveColumn { id: String },
    /// Chose how the list is laid out.
    By(By),
    /// Clicked an item's row, by the item's id.
    Pick { item: String },
    /// Pressed a key that moves the pick.
    Move(Move),
}

/// Where a key moves the pick, over the rows as they are laid out. The
/// pick is always an item's row: a move lands on the nearest one in its
/// direction and stops at the list's ends. With nothing picked, a move
/// starts from above the first row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    /// This many rows down, or up where it is less than nothing: an
    /// arrow is one, a page key the rows the page shows.
    By(i64),
    /// To the first item's row.
    First,
    /// To the last item's row.
    Last,
}

/// Which rows of the list a page wants drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wanted {
    #[serde(default)]
    pub at: At,
    /// How many rows: at most [`Wanted::MOST`], whatever is asked. None
    /// is an answer too, for a page that holds the rows it shows.
    #[serde(default)]
    pub count: usize,
}

impl Wanted {
    /// The most rows one document draws.
    pub const MOST: usize = 500;
}

/// Where the rows wanted begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    /// At this row of the list.
    Row(usize),
    /// Around the picked item's row, wherever it is: what a page asks as
    /// it opens, so its address holds no scroll position. With nothing
    /// picked, or the pick's row not in the list, the first rows.
    Pick,
}

impl Default for At {
    fn default() -> At {
        At::Row(0)
    }
}

/// One ask of a page: the address it holds, what a person did since the
/// document that gave it, in order, and the rows it wants drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// The address as a document gave it, or as the page's URL holds it
    /// when it opens: the empty text for a window not yet anywhere.
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub acts: Vec<Act>,
    #[serde(default)]
    pub rows: Wanted,
}

#[cfg(test)]
mod tests {
    use super::{Act, Ask, At, By, League, Move, Search, SearchAct, SearchKey, State, Wanted};
    use crate::form;

    #[test]
    fn a_place_stands_open_by_its_default_flipped_where_a_person_flipped_it() {
        let mut search = Search::new(SearchKey(1));
        // (place, folder, filtered) → open, with nothing flipped
        assert!(search.is_open("f", true, false));
        assert!(search.is_open("f", true, true));
        assert!(!search.is_open("t", false, false));
        assert!(search.is_open("t", false, true));

        // with no filter a tab's flip is kept, and a filter's default
        // stands over it
        search.toggle("t", false, false);
        assert!(search.is_open("t", false, false));
        assert!(search.is_open("t", false, true));

        // under a filter a tab's flip is the filter's, and the kept one
        // is as it was
        search.toggle("t", false, true);
        assert!(!search.is_open("t", false, true));
        assert!(search.is_open("t", false, false));

        // a folder's flip is kept under a filter and with none
        search.toggle("f", true, true);
        assert!(!search.is_open("f", true, true));
        assert!(!search.is_open("f", true, false));
        search.toggle("f", true, false);
        assert!(search.is_open("f", true, true));
    }

    #[test]
    fn an_edit_of_the_form_lets_go_the_flips_made_under_it_and_keeps_the_rest() {
        let mut search = Search::new(SearchKey(1));
        search.edit("name", "tab");
        search.toggle("t", false, true);
        search.toggle("u", false, false);
        search.toggle("f", true, true);
        search.edit("name", "tabu");
        assert!(
            search.is_open("t", false, true),
            "the filter's flip is gone"
        );
        assert!(search.is_open("u", false, false), "the kept flip stays");
        assert!(!search.is_open("f", true, true), "a folder's flip stays");
        assert_eq!(search.texts().get("name"), "tabu");

        // an input the form has not is no edit
        search.toggle("t", false, true);
        search.edit("no_such_input", "x");
        assert!(!search.is_open("t", false, true));
    }

    #[test]
    fn a_group_stands_open_where_it_holds_a_text_or_a_person_opened_it() {
        let group = |id: &str| {
            form::groups()
                .iter()
                .find(|group| group.id == id)
                .unwrap_or_else(|| panic!("the form has no group {id}"))
        };
        let (top, misc, req) = (group(""), group("misc_filters"), group("req_filters"));
        let mut search = Search::new(SearchKey(1));
        assert!(search.shows(top), "the top row has no heading to close");
        assert!(!search.shows(misc) && !search.shows(req));

        // a heading clicked opens its group, and clicked again closes it
        search.heading("req_filters");
        assert!(search.shows(req) && !search.shows(misc));
        search.heading("req_filters");
        assert_eq!(search, Search::new(SearchKey(1)));

        // a group holding a text is open whatever was clicked: a text
        // that came with the address, with no click
        let held = State::read(
            r#"{"searches": [{"form": {"misc_filters.quality.min": "5", "priced": "true"}}]}"#,
        );
        let mut search = held.search().clone();
        assert!(search.shows(misc), "an own line's text holds its group too");
        // its heading clicked changes nothing, so no click changes the
        // state and leaves the form as it was
        let before = search.clone();
        search.heading("misc_filters");
        assert_eq!(search, before);
        // nor where a person opened it before typing there
        let mut opened = Search::new(SearchKey(1));
        opened.heading("misc_filters");
        opened.edit("misc_filters.quality.min", "5");
        let before = opened.clone();
        opened.heading("misc_filters");
        assert_eq!(opened, before);
        // and no edit closes the group it is typed in: blanked, it
        // stands open until its heading is clicked
        search.edit("misc_filters.quality.min", "");
        search.edit("priced", "");
        assert!(search.texts().iter().next().is_none());
        assert!(search.shows(misc));
        search.heading("misc_filters");
        assert!(!search.shows(misc));

        // the top row's lines open nothing, and a name that is no headed
        // group changes nothing
        let mut search = Search::new(SearchKey(1));
        search.edit("name", "tabula");
        search.edit("name", "");
        for name in ["", "no_such_group", "trade_filters"] {
            search.heading(name);
        }
        assert_eq!(search, Search::new(SearchKey(1)));
    }

    #[test]
    fn a_head_clicked_orders_then_turns_then_lets_the_items_lie() {
        let mut search = Search::new(SearchKey(1));
        let sorts = |search: &Search| {
            (
                search.order().sort().map(str::to_string),
                search.order().desc(),
            )
        };
        let by = |text: &str| Some(text.to_string());
        assert_eq!(sorts(&search), (None, false));
        search.order_by("quality");
        assert_eq!(
            sorts(&search),
            (by("quality"), true),
            "a value, largest first"
        );
        search.order_by("quality");
        assert_eq!(sorts(&search), (by("quality"), false));
        search.order_by("quality");
        assert_eq!(sorts(&search), (None, false));
        search.order_by("name");
        assert_eq!(sorts(&search), (by("name"), false), "a name, from A");
        search.order_by("  QUALITY ");
        assert_eq!(
            sorts(&search),
            (by("quality"), true),
            "another column starts anew, by the value's canonical text"
        );
        search.order_by("quality");
        assert_eq!(
            sorts(&search),
            (by("quality"), false),
            "a value's two spellings are one column"
        );
        // the price: its word, smallest first, then turned round
        search.order_by(" Price ");
        assert_eq!(
            sorts(&search),
            (by("price"), false),
            "the price, smallest first"
        );
        search.order_by("price");
        assert_eq!(sorts(&search), (by("price"), true));
        search.order_by("quality");
        search.order_by("quality");
        // a text field, the order items lie in and a text that is no
        // value order nothing
        for nothing in ["typeline", "none", "no_such_column", ""] {
            search.order_by(nothing);
            assert_eq!(sorts(&search), (by("quality"), false), "{nothing}");
        }
    }

    fn busy() -> State {
        let mut state = State::default();
        state.stand_in(&League {
            realm: "PC".to_string(),
            name: "Standard".to_string(),
        });
        let search = state.search_mut();
        search.edit("misc_filters.quality.min", "1,5");
        search.edit("query", "rarity=unique il");
        search.heading("req_filters");
        // two stat groups, the first emptied of the last line made, so
        // the count of keys made is more than the highest key held
        search.add_stat(LIFE, None);
        search.add_group("weight");
        search.add_stat(FIRE, Some("3"));
        search.add_stat(LIFE, Some("3"));
        search.edit("3.min", "100");
        search.edit("4.weight", "2");
        search.edit("2.min", " 70");
        search.remove("5");
        search.toggle("t1", false, true);
        search.toggle("f1", true, false);
        search.lay_out(By::Item);
        search.order_by("ilvl");
        search.order_by("ilvl");
        // two columns added, one of them twice
        search.add_column(LIFE);
        search.add_column("misc_filters.ilvl");
        search.add_column(LIFE);
        search.pick_item(Some("r1".to_string()));
        state
    }

    /// Two stats of the site's, by the ids its query names them by.
    const LIFE: &str = "explicit.stat_3299347043";
    const FIRE: &str = "explicit.stat_3372524247";

    /// [`busy`] and two searches more, the second shown, named and
    /// holding a text, the first renamed, and one closed before them.
    fn three() -> State {
        let mut state = busy();
        state.add_search();
        state.add_search();
        state.close_search("2");
        state.add_search();
        state.name_search("1", "Rings");
        state.show_search("3");
        state.search_mut().edit("name", "bulk");
        state.name_search("3", "Bulk");
        state
    }

    #[test]
    fn c16_a_state_read_from_its_own_address_is_the_state() {
        let tabs = |state: &State| {
            state
                .searches()
                .iter()
                .map(|search| format!("{} {}", search.key(), search.name()))
                .collect::<Vec<_>>()
        };
        assert_eq!(tabs(&three()), ["1 Rings", "3 Bulk", "4 Search 4"]);
        assert_eq!(three().shown(), SearchKey(3));
        for state in [State::default(), busy(), three()] {
            let address = state.address();
            assert_eq!(State::read(&address), state, "{address}");
            assert_eq!(State::read(&address).address(), address);
        }
        // the state read back holds the lines, their texts and the count
        // of keys made: the next line takes a key never made, though the
        // last one made is gone
        let mut read = State::read(&busy().address());
        let search = read.search_mut();
        // each group as its key and kind, then its stats' keys and ids
        let lines: Vec<String> = search
            .stats()
            .groups()
            .iter()
            .map(|group| {
                let stats: Vec<String> = group
                    .stats()
                    .iter()
                    .map(|stat| format!("{} {}", stat.key(), stat.id()))
                    .collect();
                format!("{} {}: {}", group.key(), group.kind(), stats.join(", "))
            })
            .collect();
        assert_eq!(
            lines,
            [format!("1 and: 2 {LIFE}"), format!("3 weight: 4 {FIRE}")]
        );
        let held: Vec<(&str, &str)> = search
            .texts()
            .iter()
            .filter(|(name, _)| search.stats().takes(name))
            .collect();
        assert_eq!(
            held,
            [("2.min", " 70"), ("3.min", "100"), ("4.weight", "2")]
        );
        search.add_group("not");
        assert_eq!(search.stats().groups()[2].key().to_string(), "6");
        assert_eq!(search.columns().ids(), [LIFE, "misc_filters.ilvl"]);
        assert_eq!(
            busy().league(),
            Some(&League {
                realm: "pc".to_string(),
                name: "Standard".to_string()
            }),
            "a realm is spelled as the search spells it"
        );
    }

    /// The searches' keys as an address gives them: those it gives kept
    /// first, the first search to carry one keeping it; then each with
    /// none, or one an earlier search keeps, takes the next from the
    /// count raised to the highest kept; a key shown that no search
    /// holds shows the first.
    #[test]
    fn an_address_keeps_the_keys_it_gives_and_makes_new_ones_for_the_rest() {
        let read = |address: &str| {
            let state = State::read(address);
            let keys: Vec<String> = state
                .searches()
                .iter()
                .map(|search| format!("{} {}", search.key(), search.name()))
                .collect();
            let mut next = state.clone();
            next.add_search();
            (keys, state.shown().to_string(), next.shown().to_string())
        };
        let owned = |keys: &[&str], shown: &str, next: &str| {
            (
                keys.iter().map(|key| key.to_string()).collect::<Vec<_>>(),
                shown.to_string(),
                next.to_string(),
            )
        };
        // no key at all: each in order, the first shown
        assert_eq!(
            read(r#"{"searches":[{"name":"a"},{"name":"b"}]}"#),
            owned(&["1 a", "2 b"], "1", "3")
        );
        // two that carry one key: the first keeps it
        assert_eq!(
            read(r#"{"shown":3,"searches":[{"key":3,"name":"a"},{"key":3,"name":"b"}]}"#),
            owned(&["3 a", "4 b"], "3", "5")
        );
        // a key shown that no search holds, and a count above the keys
        assert_eq!(
            read(r#"{"shown":7,"made":5,"searches":[{"key":2},{"key":0}]}"#),
            owned(&["2 Search 2", "6 Search 6"], "2", "7")
        );
        // a key given is kept before one is made for a search with none
        assert_eq!(
            read(r#"{"shown":1,"searches":[{},{"key":1}]}"#),
            owned(&["2 Search 2", "1 Search 1"], "1", "3")
        );
        // a count under the highest key is raised to it
        assert_eq!(
            read(r#"{"made":1,"searches":[{"key":5}]}"#),
            owned(&["5 Search 5"], "5", "6")
        );
        // a count at the end of its number makes no key: a search with
        // none is dropped, nothing is added and the only one is kept
        let full = format!(r#"{{"made":{},"searches":[{{"key":9}},{{}}]}}"#, u32::MAX);
        assert_eq!(read(&full), owned(&["9 Search 9"], "9", "9"));
        let mut kept = State::read(&full);
        kept.close_search("9");
        assert_eq!(kept, State::read(&full));
    }

    #[test]
    fn an_address_no_build_wrote_opens_the_window_as_new() {
        for address in [
            "",
            "not json",
            "[]",
            "{}",
            "{\"searches\": 7}",
            "{\"shown\": -1}",
            "{\"searches\": [{\"key\": -1}]}",
        ] {
            assert_eq!(State::read(address), State::default(), "{address:?}");
        }
    }

    #[test]
    fn an_address_names_only_what_the_tables_hold() {
        let read = State::read(
            r#"{"league": {"realm": "moon", "name": "Standard"}, "shown": 9, "later_key": 1,
                "searches": [{"name": " ", "form": {"misc_filters.quality.min": "5", "gone": "x",
                              "quality.min": "5", "trade_filters.fee.min": "1", "name": "  "},
                              "groups": ["req_filters", "trade_filters", "", "gone"],
                              "sort": "typeline", "desc": true, "pick": "",
                              "columns": ["explicit.stat_0", "explicit.stat_3484657501", "",
                                          "explicit.stat_809229260", "explicit.stat_3484657501",
                                          "explicit.stat_1145451936", "misc_filters.ilvl"]}]}"#,
        );
        // a stat the vocabulary lacks, one that runs neither way (`Area
        // contains The Sacred Grove`), a group of a kind that is not
        // run, with its stat, and a line whose key is another's before
        // it or nothing are dropped, each with its texts; a count of
        // keys under the highest held is raised to it
        let lined = State::read(
            r#"{"searches": [{"made": 1, "stats": [
                {"key": 1, "kind": "and", "stats": [
                    {"key": 2, "id": "explicit.stat_3299347043"},
                    {"key": 3, "id": "explicit.stat_0"},
                    {"key": 4, "id": "explicit.stat_1145451936"},
                    {"key": 2, "id": "explicit.stat_3372524247"},
                    {"key": 0, "id": "explicit.stat_3372524247"},
                    {"key": 9, "id": "explicit.stat_3372524247"}]},
                {"key": 5, "kind": "crucible", "stats": [{"key": 6, "id": "explicit.stat_3299347043"}]},
                {"key": 9, "kind": "count"},
                {"key": 7, "kind": "count"}],
              "form": {"2.min": "1", "3.min": "1", "4.min": "1", "5.min": "1", "6.min": "1",
                       "7.min": "2", "7.weight": "1", "9.max": "3", "1.min": "1", "8.min": "1"}}]}"#,
        );
        assert_eq!(
            lined.address(),
            concat!(
                r#"{"shown":1,"made":1,"searches":[{"key":1,"name":"Search 1","#,
                r#""form":{"2.min":"1","7.min":"2","9.max":"3"},"#,
                r#""stats":[{"key":1,"kind":"and","stats":[{"key":2,"id":"explicit.stat_3299347043"},"#,
                r#"{"key":9,"id":"explicit.stat_3372524247"}]},{"key":7,"kind":"count"}],"made":9}]}"#
            )
        );
        assert_eq!(State::read(&lined.address()), lined);
        assert_eq!(read.league(), None, "a realm that is none");
        assert_eq!(read.shown(), SearchKey(1), "a search that is not there");
        let search = read.search();
        assert_eq!(search.name(), "Search 1", "a blank name");
        assert_eq!(
            search.texts().iter().collect::<Vec<_>>(),
            [("misc_filters.quality.min", "5")],
            "an input the form has not, one of a filter that does not run, and a blank text"
        );
        assert_eq!(
            State::read(&read.address()).address(),
            read.address(),
            "what is left reads back"
        );
        assert!(
            read.address().contains(r#""groups":["req_filters"]"#),
            "a group the form does not draw, the top row and a name that is none: {}",
            read.address()
        );
        assert_eq!(
            (search.order().sort(), search.order().desc()),
            (None, false),
            "a sort the search cannot take"
        );
        assert_eq!(search.pick(), None);
        assert_eq!(
            search.columns().ids(),
            ["explicit.stat_3484657501", "misc_filters.ilvl"],
            "an id the listing lacks or gives no value, and the second of two of one value"
        );
    }

    #[test]
    fn an_ask_reads_from_the_json_a_page_sends() {
        let on = |act: &str| format!(r#"{{"on": {{"search": "1", "act": {act}}}}}"#);
        let acts = [
            r#"{"edit": {"input": "name", "text": "tabula"}}"#,
            r#"{"toggle": {"place": "t1"}}"#,
            r#"{"heading": {"group": "misc_filters"}}"#,
            r#"{"group": {"kind": "count"}}"#,
            r#"{"stat": {"id": "explicit.stat_3299347043", "group": "1"}}"#,
            r#"{"stat": {"id": "explicit.stat_3299347043"}}"#,
            r#"{"kind": {"group": "1", "kind": "not"}}"#,
            r#"{"remove": {"line": "2"}}"#,
            r#"{"order": {"column": "quality"}}"#,
            r#"{"add_column": {"id": "misc_filters.ilvl"}}"#,
            r#"{"remove_column": {"id": "misc_filters.ilvl"}}"#,
            r#"{"by": "item"}"#,
            r#"{"pick": {"item": "r1"}}"#,
            r#"{"move": {"by": -1}}"#,
            r#"{"move": "last"}"#,
        ]
        .map(on);
        let own = [
            r#"{"league": {"realm": "pc", "name": "Standard"}}"#,
            r#""add_search""#,
            r#"{"show_search": {"search": "2"}}"#,
            r#"{"name_search": {"search": "2", "name": "Rings"}}"#,
            r#"{"close_search": {"search": "2"}}"#,
        ];
        let text = format!(
            r#"{{"address": "{{}}", "rows": {{"at": {{"row": 120}}, "count": 40}}, "acts": [{}, {}]}}"#,
            acts.join(", "),
            own.join(", ")
        );
        let ask: Ask = serde_json::from_str(&text).unwrap();
        assert_eq!(ask.address, "{}");
        assert_eq!(
            ask.rows,
            Wanted {
                at: At::Row(120),
                count: 40
            }
        );
        assert_eq!(ask.acts.len(), 20);
        let on = |act: SearchAct| Act::On {
            search: "1".to_string(),
            act,
        };
        assert_eq!(
            ask.acts[5],
            on(SearchAct::Stat {
                id: "explicit.stat_3299347043".to_string(),
                group: None
            })
        );
        assert_eq!(
            ask.acts[9],
            on(SearchAct::AddColumn {
                id: "misc_filters.ilvl".to_string()
            })
        );
        assert_eq!(ask.acts[13], on(SearchAct::Move(Move::By(-1))));
        assert_eq!(ask.acts[14], on(SearchAct::Move(Move::Last)));
        assert_eq!(ask.acts[16], Act::AddSearch);
        assert_eq!(
            ask.acts[18],
            Act::NameSearch {
                search: "2".to_string(),
                name: "Rings".to_string()
            }
        );
        let opening: Ask =
            serde_json::from_str(r#"{"rows": {"at": "pick", "count": 30}}"#).unwrap();
        assert_eq!((opening.address.as_str(), opening.rows.at), ("", At::Pick));
        assert!(serde_json::from_str::<Ask>(r#"{"adress": ""}"#).is_err());
    }

    /// An act made on what a search holds names the search, or it is no
    /// act: written bare, with no key, with a key beside it rather than
    /// around it, or around an act of the window's own, the ask is
    /// malformed.
    #[test]
    fn an_act_on_a_search_with_no_key_is_malformed() {
        for acts in [
            r#"[{"edit": {"input": "name", "text": "b"}}]"#,
            r#"[{"pick": {"item": "r1"}}]"#,
            r#"[{"move": "last"}]"#,
            r#"[{"by": "item"}]"#,
            r#"[{"on": {"act": {"edit": {"input": "name", "text": "b"}}}}]"#,
            r#"[{"on": {"search": "1"}}]"#,
            r#"[{"on": {"search": "1", "act": {"edit": {"input": "name", "text": "b"}}, "more": 1}}]"#,
            r#"[{"search": "1", "edit": {"input": "name", "text": "b"}}]"#,
            r#"[{"on": {"search": "1", "act": "add_search"}}]"#,
            r#"[{"on": {"search": "1", "act": {"league": {"realm": "pc", "name": "Standard"}}}}]"#,
        ] {
            let ask = format!(r#"{{"acts": {acts}}}"#);
            assert!(serde_json::from_str::<Ask>(&ask).is_err(), "{acts}");
        }
    }
}
