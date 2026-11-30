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
//! none, a search shown that is not there, are each dropped there, once. Whatever reads a state
//! afterwards meets no such case.
//!
//! **Every act leaves a state.** An act is never refused: an edit lands
//! as typed, whatever it reads as, and an act that names what the window
//! has not changes nothing. What the state then means is the fold's to
//! say ([`crate::form::fold`]).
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
//! group it was typed in.

use std::collections::{BTreeMap, BTreeSet};

use acquisition_search::corpus::Realm;
use serde::{Deserialize, Serialize};

use acquisition_search::answer::{NAME_ORDER, PLACE_ORDER, Request, Rows, Shape, View};

use crate::form::{self, Group, Texts};
use crate::kept::Source;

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

/// The order of the items inside each stretch of the list: by the name
/// or a value, or as they lie in their place.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Order {
    /// The `sort` a rows view takes ([`orderable`]).
    sort: Option<String>,
    desc: bool,
}

impl Order {
    /// The `sort` a rows view takes, where the list is ordered: the
    /// name's order or a value's canonical text.
    pub fn sort(&self) -> Option<&str> {
        self.sort.as_deref()
    }

    /// Largest first, or from Z.
    pub fn desc(&self) -> bool {
        self.desc
    }

    /// A click on the head of the column ordered by `sort`: a first
    /// click orders by it, a value's largest first and the name's from
    /// A; a second turns the order round; a third lets the items stand
    /// as they lie again.
    fn click(&mut self, sort: String) {
        let first = sort != NAME_ORDER;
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
/// the name's order, or a value the search takes as a rows view's sort,
/// by its canonical text (`Request::check`, which binds it: `typeline`
/// parses as a value and orders nothing). Any other text, the order the
/// items lie in among them, is none.
pub fn orderable(text: &str) -> Option<String> {
    let text = text.trim();
    if text.eq_ignore_ascii_case(NAME_ORDER) {
        return Some(NAME_ORDER.to_string());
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

/// One search: a form, how its list is laid out and ordered, which
/// places a person opened or closed, and the item picked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    name: String,
    texts: Texts,
    /// The groups of the form a person opened, by id: a headed group of
    /// the form's, and no other.
    groups: BTreeSet<String>,
    /// The places flipped under the form's texts as they stand.
    under: BTreeSet<String>,
    /// The places flipped for good: a folder, always; any other place,
    /// with no filter in hand.
    kept: BTreeSet<String>,
    by: By,
    order: Order,
    pick: Option<String>,
}

impl Default for Search {
    fn default() -> Search {
        Search {
            name: "Search".to_string(),
            texts: Texts::default(),
            groups: BTreeSet::new(),
            under: BTreeSet::new(),
            kept: BTreeSet::new(),
            by: By::default(),
            order: Order::default(),
            pick: None,
        }
    }
}

impl Search {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn texts(&self) -> &Texts {
        &self.texts
    }

    pub fn by(&self) -> By {
        self.by
    }

    pub fn order(&self) -> &Order {
        &self.order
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

    /// A click on the heading of the group `group`: a closed group
    /// opens, and an open one closes unless it holds a text, which keeps
    /// it open whatever is clicked. A name that is no headed group of
    /// the form changes nothing.
    pub(crate) fn heading(&mut self, group: &str) {
        let Some(group) = headed(group) else {
            return;
        };
        if self.texts.held_in(group) {
            return;
        }
        if !self.groups.remove(&group.id) {
            self.groups.insert(group.id.clone());
        }
    }

    /// The input `input` holds `text`. The one way a form's text
    /// changes: the flips made under the texts as they stood go with
    /// them, and the input's group is one a person opened from here on,
    /// so blanking its last text does not close it. An input the form
    /// has not changes nothing.
    pub(crate) fn edit(&mut self, input: &str, text: &str) {
        if self.texts.set(input, text) {
            self.under.clear();
            if let Some((group, ..)) = form::input(input)
                && group.title.is_some()
            {
                self.groups.insert(group.id.clone());
            }
        }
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

    pub(crate) fn pick_item(&mut self, item: Option<String>) {
        self.pick = item;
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
    searches: Vec<Search>,
    shown: usize,
}

impl Default for State {
    fn default() -> State {
        State {
            league: None,
            searches: vec![Search::default()],
            shown: 0,
        }
    }
}

impl State {
    /// Where the window stands: none until a league is chosen.
    pub fn league(&self) -> Option<&League> {
        self.league.as_ref()
    }

    /// Every search, at least one.
    pub fn searches(&self) -> &[Search] {
        &self.searches
    }

    /// Which search is shown: an index into [`State::searches`].
    pub fn shown(&self) -> usize {
        self.shown
    }

    /// The search shown.
    pub fn search(&self) -> &Search {
        &self.searches[self.shown]
    }

    pub(crate) fn search_mut(&mut self) -> &mut Search {
        &mut self.searches[self.shown]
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
    pub fn read(address: &str) -> State {
        let Wire {
            league,
            shown,
            searches,
        } = serde_json::from_str(address).unwrap_or_default();
        let mut searches: Vec<Search> = searches.into_iter().map(Search::from).collect();
        if searches.is_empty() {
            searches.push(Search::default());
        }
        State {
            league: league.and_then(|l| League::read(&l.realm, &l.name)),
            shown: shown.min(searches.len() - 1),
            searches,
        }
    }

    /// The state as its address: [`State::read`] gives it back, equal.
    pub fn address(&self) -> String {
        let wire = Wire {
            league: self.league.clone(),
            shown: self.shown,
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
    #[serde(skip_serializing_if = "is_zero")]
    shown: usize,
    searches: Vec<WireSearch>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct WireSearch {
    name: String,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    form: BTreeMap<String, String>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pick: Option<String>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

fn is_by_tab(by: &By) -> bool {
    *by == By::Tab
}

impl From<WireSearch> for Search {
    fn from(wire: WireSearch) -> Search {
        let mut texts = Texts::default();
        for (input, text) in &wire.form {
            texts.set(input, text);
        }
        let sort = wire.sort.as_deref().and_then(orderable);
        Search {
            name: if wire.name.trim().is_empty() {
                Search::default().name
            } else {
                wire.name
            },
            texts,
            groups: wire
                .groups
                .into_iter()
                .filter(|id| headed(id).is_some())
                .collect(),
            under: wire.under,
            kept: wire.kept,
            by: wire.by,
            order: Order {
                desc: sort.is_some() && wire.desc,
                sort,
            },
            pick: wire.pick.filter(|id| !id.is_empty()),
        }
    }
}

impl From<&Search> for WireSearch {
    fn from(search: &Search) -> WireSearch {
        WireSearch {
            name: search.name.clone(),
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
            pick: search.pick.clone(),
        }
    }
}

/// What a person did.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Act {
    /// Typed in an input of the form, or chose one of its list: the
    /// input's whole text from here on.
    Edit { input: String, text: String },
    /// Clicked the heading of a group of the form, by the group's id.
    Heading { group: String },
    /// Clicked the head of a place, by the place's id.
    Toggle { place: String },
    /// Clicked a column's head, by the column's key: the name's order or
    /// a value's text ([`orderable`]).
    Order { column: String },
    /// Chose how the list is laid out.
    By(By),
    /// Chose where the window stands.
    League(League),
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
    use super::{Act, Ask, At, By, League, Move, Search, State, Wanted};
    use crate::form;

    #[test]
    fn a_place_stands_open_by_its_default_flipped_where_a_person_flipped_it() {
        let mut search = Search::default();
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
        let mut search = Search::default();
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
        let mut search = Search::default();
        assert!(search.shows(top), "the top row has no heading to close");
        assert!(!search.shows(misc) && !search.shows(req));

        // a heading clicked opens its group, and clicked again closes it
        search.heading("req_filters");
        assert!(search.shows(req) && !search.shows(misc));
        search.heading("req_filters");
        assert_eq!(search, Search::default());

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
        let mut opened = Search::default();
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
        let mut search = Search::default();
        search.edit("name", "tabula");
        search.edit("name", "");
        for name in ["", "no_such_group", "trade_filters"] {
            search.heading(name);
        }
        assert_eq!(search, Search::default());
    }

    #[test]
    fn a_head_clicked_orders_then_turns_then_lets_the_items_lie() {
        let mut search = Search::default();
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
        // the price, a text field, the order items lie in and a text that
        // is no value order nothing
        for nothing in ["price", "typeline", "none", "no_such_column", ""] {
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
        search.toggle("t1", false, true);
        search.toggle("f1", true, false);
        search.lay_out(By::Item);
        search.order_by("ilvl");
        search.order_by("ilvl");
        search.pick_item(Some("r1".to_string()));
        state
    }

    #[test]
    fn c16_a_state_read_from_its_own_address_is_the_state() {
        for state in [State::default(), busy()] {
            let address = state.address();
            assert_eq!(State::read(&address), state, "{address}");
            assert_eq!(State::read(&address).address(), address);
        }
        assert_eq!(
            busy().league(),
            Some(&League {
                realm: "pc".to_string(),
                name: "Standard".to_string()
            }),
            "a realm is spelled as the search spells it"
        );
    }

    #[test]
    fn an_address_no_build_wrote_opens_the_window_as_new() {
        for address in ["", "not json", "[]", "{\"searches\": 7}", "{\"shown\": -1}"] {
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
                              "sort": "typeline", "desc": true, "pick": ""}]}"#,
        );
        assert_eq!(read.league(), None, "a realm that is none");
        assert_eq!(read.shown(), 0, "a search that is not there");
        let search = read.search();
        assert_eq!(search.name(), "Search");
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
    }

    #[test]
    fn an_ask_reads_from_the_json_a_page_sends() {
        let ask: Ask = serde_json::from_str(
            r#"{"address": "{}", "rows": {"at": {"row": 120}, "count": 40}, "acts": [
                {"edit": {"input": "name", "text": "tabula"}},
                {"toggle": {"place": "t1"}},
                {"heading": {"group": "misc_filters"}},
                {"order": {"column": "quality"}},
                {"by": "item"},
                {"league": {"realm": "pc", "name": "Standard"}},
                {"pick": {"item": "r1"}},
                {"move": {"by": -1}},
                {"move": "last"}]}"#,
        )
        .unwrap();
        assert_eq!(ask.address, "{}");
        assert_eq!(
            ask.rows,
            Wanted {
                at: At::Row(120),
                count: 40
            }
        );
        assert_eq!(ask.acts.len(), 9);
        assert_eq!(ask.acts[7], Act::Move(Move::By(-1)));
        assert_eq!(ask.acts[8], Act::Move(Move::Last));
        let opening: Ask =
            serde_json::from_str(r#"{"rows": {"at": "pick", "count": 30}}"#).unwrap();
        assert_eq!((opening.address.as_str(), opening.rows.at), ("", At::Pick));
        assert!(serde_json::from_str::<Ask>(r#"{"adress": ""}"#).is_err());
    }
}
