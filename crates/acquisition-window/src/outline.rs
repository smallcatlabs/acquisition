//! The list as one run of rows: a league's places counted under a
//! query, and the outline a search lays over them.
//!
//! [`Outline`] is the one value that says how many rows the list has,
//! what stands at each, and where an item's row is. The count a page
//! sizes its scroll by and the rows it is handed are both read from one
//! walk of it ([`Outline::stretches`]), so they cannot disagree: there
//! is no second count to keep in step.
//!
//! An outline is made of what is kept and what is asked, and is itself
//! never kept: [`Counted`], the league's places with how many matches
//! lie in each (kept, C206), and a search's layout and flips
//! ([`Outline::of`]). The items of a stretch are asked of the search
//! each time, scoped to the stretch's own places (C204, a scope of
//! places): rows are never kept.

use acquisition_search::SearchError;
use acquisition_search::answer::{
    PlaceKind, QueryInput, Request, Row, Rows, Scope, ScopePlace, Shape, View, ViewOut,
};
use acquisition_search::corpus::{Basis, Corpus, REALMS};
use acquisition_search::places::{Asking, HeldPlaces, Kind, Place, Reading, Row as PlaceRow};
use acquisition_store::Store;
use acquisition_store::coverage::location_name;

use crate::columns::Values;
use crate::form::Meant;
use crate::kept::Source;
use crate::state::{By, League, Order, Search};

/// The store as it stood when it gave `corpus`: the handles a listing
/// is read through, and the basis that says which state they are read
/// in. What is read through it is held to that basis by its maker.
#[derive(Clone, Copy)]
pub struct Stood<'a> {
    pub at: Reading<'a>,
    pub corpus: &'a Corpus,
}

impl Source for Stood<'_> {
    type Key = Basis;

    fn key(&self) -> Basis {
        self.corpus.basis.clone()
    }
}

/// A league's tabs and characters as the store lists them, and the
/// leagues it holds, read at a corpus's basis: the second thing a window
/// keeps (C206).
#[derive(Debug)]
pub struct Listing {
    league: League,
    places: HeldPlaces,
    held: Vec<League>,
}

impl Listing {
    /// The listing of `league` (`HeldPlaces::read`) and the leagues the
    /// store holds ([`held`]), read through `stood`. The leagues are read
    /// first and the places after: the search reads the places at the
    /// basis of the corpus it finds current, and where that is no longer
    /// `stood`'s corpus's, the store moved since `stood` was found
    /// current and this fails as a moving store does (`corpus::moved`),
    /// so neither is kept under a basis it was not read at. The time the
    /// read is handed is the basis's own (`basis.snapshot.at`): a listing
    /// holds no word of the time it was read.
    pub(crate) fn read((stood, league): (Stood<'_>, &League)) -> Result<Listing, SearchError> {
        let basis = &stood.corpus.basis;
        let held = held(stood.at.store)?;
        let places = HeldPlaces::read(stood.at, &league.realm, &league.name, basis.snapshot.at)?;
        if places.basis() != basis {
            return Err(acquisition_search::corpus::moved());
        }
        Ok(Listing {
            league: league.clone(),
            places,
            held,
        })
    }

    pub fn league(&self) -> &League {
        &self.league
    }

    /// The leagues the store held at the listing's basis ([`held`]).
    pub(crate) fn held(&self) -> &[League] {
        &self.held
    }
}

/// The leagues the store lists, a realm's after another's, each by its
/// name (`Store::leagues_held`; a realm's characters with no league are
/// none). The window reads them once a basis, with a listing, and again
/// only where no listing stands (`Window::ask`).
pub(crate) fn held(store: &Store) -> Result<Vec<League>, SearchError> {
    let mut leagues = Vec::new();
    for realm in REALMS {
        for held in store.leagues_held(realm).map_err(SearchError::Store)? {
            if let Some(name) = held.league {
                leagues.push(League {
                    realm: realm.to_string(),
                    name,
                });
            }
        }
    }
    Ok(leagues)
}

impl Source for &Listing {
    type Key = (Basis, League);

    fn key(&self) -> (Basis, League) {
        (self.places.basis().clone(), self.league.clone())
    }
}

/// A league's places with what lies in each under one query: the third
/// thing a window keeps (C206). It holds counts and facts, no row and
/// no word of time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Counted {
    /// What it was counted from: the corpus's basis, the listing's key
    /// and the query's text ([`Kept::of`](crate::kept::Kept::of)'s key).
    key: (Basis, (Basis, League), String),
    spots: Vec<Spot>,
    items: usize,
    /// Every place of the league as a scope names it, listed under the
    /// query or not: what the list of values is asked over
    /// ([`crate::columns::Values::of`]).
    every: Vec<ScopePlace>,
}

/// Places counted are what they were counted from.
impl Source for &Counted {
    type Key = (Basis, (Basis, League), String);

    fn key(&self) -> Self::Key {
        self.key.clone()
    }
}

/// One place of a league as the list draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spot {
    /// The place's id: what a flip and a toggle name it by.
    pub id: String,
    pub name: String,
    pub kind: Kind,
    /// The place as a scope names it (C204); none for a folder, which
    /// holds tabs and no items.
    pub place: Option<ScopePlace>,
    /// The items lying in the place itself that the query matches: every
    /// item of it under the empty query. A tab's pages' are not its own.
    pub own: usize,
    /// Its own and those of every place it holds: what its head counts.
    pub all: usize,
    /// Listed, and no fetch has filled it.
    pub never_fetched: bool,
    /// The places it holds, in the store's order: a folder's tabs, a
    /// tab's pages.
    pub holds: Vec<Spot>,
}

impl Spot {
    /// The spot of a place the documents list, none where they do not:
    /// its own the store's count of the items lying in it, or under a
    /// query (`queried`) the matches lying in it, a tab's beside its
    /// pages' apart (`Place::own`); its whole its own and its listed
    /// places' wholes.
    fn of(place: &Place, queried: bool) -> Option<Spot> {
        if !place.is_listed() {
            return None;
        }
        let holds: Vec<Spot> = place
            .places
            .iter()
            .filter_map(|held| Spot::of(held, queried))
            .collect();
        let own = match place.place {
            Kind::Folder => 0,
            _ if queried => place.own.or(place.matched).unwrap_or(0),
            _ => usize::try_from(place.item_count()).unwrap_or(0),
        };
        Some(Spot {
            id: place.id().to_string(),
            // the store's one rule, so a place has one name on every line
            // (an unnamed page by its id)
            name: location_name(place.name()).unwrap_or_else(|| place.id().to_string()),
            kind: place.place,
            place: scope_place(place),
            own,
            all: own + holds.iter().map(|spot| spot.all).sum::<usize>(),
            never_fetched: place.never_fetched(),
            holds,
        })
    }

    /// The places a scope names to cover every item under this one: the
    /// place itself, which covers its pages, or a folder's tabs.
    fn scope(&self) -> Vec<ScopePlace> {
        match &self.place {
            Some(place) => vec![place.clone()],
            None => self.holds.iter().flat_map(Spot::scope).collect(),
        }
    }
}

/// A place as a scope names it (C204): a tab, which covers its pages,
/// or a character; none for a folder, which holds tabs and no items.
fn scope_place(place: &Place) -> Option<ScopePlace> {
    if place.place == Kind::Folder {
        return None;
    }
    Some(match &place.row {
        PlaceRow::Tab(tab) => ScopePlace {
            realm: None,
            kind: PlaceKind::Stash,
            id: tab.id.clone(),
            league: Some(tab.league.clone()),
        },
        PlaceRow::Character(character) => ScopePlace {
            realm: None,
            kind: PlaceKind::Character,
            id: character.id.clone(),
            league: None,
        },
    })
}

impl Counted {
    /// The places of `listing` counted under `meant` over `corpus`: the
    /// league's two places documents asked that query
    /// (`HeldPlaces::asked`, one evaluation), the stash's places and
    /// then the characters, each place the documents list
    /// (`Place::is_listed`) a [`Spot`], the rest left out. Under the
    /// empty query a place's own is the items the store counts in it;
    /// under any other, the matches lying in it. The time the documents
    /// are asked at is the basis's own, and none of their ages is read.
    pub(crate) fn of(
        (corpus, listing, meant): (&Corpus, &Listing, &Meant),
    ) -> Result<Counted, SearchError> {
        let asking = Asking {
            query: meant.filters().then(|| meant.text().to_string()),
            ..Asking::default()
        };
        let league = listing
            .places
            .asked(corpus, &asking, corpus.basis.snapshot.at)?;
        let places = [league.tabs.places, league.characters.places];
        let spots: Vec<Spot> = places
            .iter()
            .flatten()
            .filter_map(|place| Spot::of(place, meant.filters()))
            .collect();
        let every = places
            .iter()
            .flatten()
            .flat_map(|place| match place.place {
                Kind::Folder => place.places.iter().filter_map(scope_place).collect(),
                _ => scope_place(place).into_iter().collect::<Vec<_>>(),
            })
            .collect();
        Ok(Counted {
            key: (corpus, listing, meant).key(),
            items: spots.iter().map(|spot| spot.all).sum(),
            spots,
            every,
        })
    }

    /// The top places, the stash's and then the characters.
    pub fn spots(&self) -> &[Spot] {
        &self.spots
    }

    /// Every item counted: the top places' sum.
    pub fn items(&self) -> usize {
        self.items
    }

    /// The query counted under, as the search prints it.
    pub fn query(&self) -> &str {
        &self.key.2
    }

    /// Every place of the league as a scope names it, listed under the
    /// query or not.
    pub fn every(&self) -> &[ScopePlace] {
        &self.every
    }

    /// The place of that id, wherever it is held.
    pub fn spot(&self, id: &str) -> Option<&Spot> {
        fn find<'a>(spots: &'a [Spot], id: &str) -> Option<&'a Spot> {
            spots.iter().find_map(|spot| {
                (spot.id == id)
                    .then_some(spot)
                    .or_else(|| find(&spot.holds, id))
            })
        }
        find(&self.spots, id)
    }
}

/// A place's head: one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Head {
    /// The place's id; empty for the one head of a list laid out by
    /// item.
    pub place: String,
    pub name: String,
    /// What the place is; none for the head of every item.
    pub kind: Option<Kind>,
    pub depth: usize,
    /// The items under it ([`Spot::all`]).
    pub count: usize,
    /// Whether it stands open; none where it cannot be closed.
    pub open: Option<bool>,
    pub never_fetched: bool,
}

/// The items of one stretch: as many rows as its count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Items {
    /// The places the search is scoped to for these rows.
    pub scope: Vec<ScopePlace>,
    /// Which rows of that scope are this stretch's.
    pub lying: Lying,
    pub depth: usize,
    pub count: usize,
}

/// Which rows of a scope a stretch holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lying {
    /// Every row: the stretch is the scope's whole answer, and its
    /// `nth` row is that answer's.
    Anywhere,
    /// The rows lying in this place itself: a tab's own beside its
    /// pages', which a scope of the tab also answers.
    In(ScopePlace),
}

/// One stretch of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Head(Head),
    Items(Items),
}

impl Segment {
    /// How many rows it is.
    pub fn rows(&self) -> usize {
        match self {
            Segment::Head(_) => 1,
            Segment::Items(items) => items.count,
        }
    }
}

/// A part of a segment that a run of rows covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stretch<'a> {
    Head(&'a Head),
    /// `count` items of `of`, from its `nth` on.
    Items {
        of: &'a Items,
        nth: usize,
        count: usize,
    },
}

/// The list as one run of rows (the module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outline {
    segments: Vec<Segment>,
}

impl Outline {
    /// The outline `search` lays over `counted`, `filtered` saying
    /// whether a filter is in hand (`Folded::filters`).
    ///
    /// By tab: each place a head, in order; under an open head, the
    /// items lying in the place itself, then the places it holds, each
    /// one level deeper. By item: one head that cannot be closed, and
    /// under it every item in one stretch.
    pub fn of(counted: &Counted, search: &Search, filtered: bool) -> Outline {
        fn lay(
            spots: &[Spot],
            depth: usize,
            search: &Search,
            filtered: bool,
            out: &mut Vec<Segment>,
        ) {
            for spot in spots {
                let open = search.is_open(&spot.id, spot.kind == Kind::Folder, filtered);
                out.push(Segment::Head(Head {
                    place: spot.id.clone(),
                    name: spot.name.clone(),
                    kind: Some(spot.kind),
                    depth,
                    count: spot.all,
                    open: Some(open),
                    never_fetched: spot.never_fetched,
                }));
                if !open {
                    continue;
                }
                if let Some(place) = &spot.place
                    && spot.own > 0
                {
                    out.push(Segment::Items(Items {
                        scope: vec![place.clone()],
                        lying: if spot.holds.is_empty() {
                            Lying::Anywhere
                        } else {
                            Lying::In(place.clone())
                        },
                        depth: depth + 1,
                        count: spot.own,
                    }));
                }
                lay(&spot.holds, depth + 1, search, filtered, out);
            }
        }
        let mut segments = Vec::new();
        match search.by() {
            By::Tab => lay(&counted.spots, 0, search, filtered, &mut segments),
            By::Item => {
                segments.push(Segment::Head(Head {
                    place: String::new(),
                    name: "All Items".to_string(),
                    kind: None,
                    depth: 0,
                    count: counted.items,
                    open: None,
                    never_fetched: false,
                }));
                if counted.items > 0 {
                    segments.push(Segment::Items(Items {
                        scope: counted.spots.iter().flat_map(Spot::scope).collect(),
                        lying: Lying::Anywhere,
                        depth: 1,
                        count: counted.items,
                    }));
                }
            }
        }
        Outline { segments }
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// How many rows the list has.
    pub fn rows(&self) -> usize {
        self.segments.iter().map(Segment::rows).sum()
    }

    /// What stands at the rows from `from`, `count` of them at most:
    /// each part with the row it begins at, in order. The parts' rows
    /// are exactly the list's rows in that run, so what is drawn from
    /// them is as many rows as [`Outline::rows`] counts there.
    pub fn stretches(&self, from: usize, count: usize) -> Vec<(usize, Stretch<'_>)> {
        let to = from.saturating_add(count);
        let mut at = 0;
        let mut out = Vec::new();
        for segment in &self.segments {
            let rows = segment.rows();
            let (first, last) = (at.max(from), (at + rows).min(to));
            if first < last {
                out.push((
                    first,
                    match segment {
                        Segment::Head(head) => Stretch::Head(head),
                        Segment::Items(of) => Stretch::Items {
                            of,
                            nth: first - at,
                            count: last - first,
                        },
                    },
                ));
            }
            at += rows;
            if at >= to {
                break;
            }
        }
        out
    }

    /// What stands at one row.
    pub fn at(&self, row: usize) -> Option<Stretch<'_>> {
        self.stretches(row, 1).into_iter().next().map(|(_, at)| at)
    }

    /// The row the `nth` item of `items` stands at, where `items` is a
    /// stretch of this outline.
    pub fn row_of(&self, items: &Items, nth: usize) -> Option<usize> {
        let mut at = 0;
        for segment in &self.segments {
            if matches!(segment, Segment::Items(of) if of == items) {
                return (nth < items.count).then_some(at + nth);
            }
            at += segment.rows();
        }
        None
    }
}

/// What every stretch of one list is asked under: the query, the order
/// and the list's values ([`crate::columns::Values`]), over one corpus.
#[derive(Clone, Copy)]
pub(crate) struct Under<'a> {
    pub corpus: &'a Corpus,
    pub meant: &'a Meant,
    pub order: &'a Order,
    pub values: &'a Values,
}

/// The search's rows for `count` items of `items` from its `nth` on,
/// `under` the list's query, order and values: one answer scoped to
/// `items.scope` (C204), each row carrying the list's values, which
/// the ask names, so every stretch carries one list.
///
/// Where the stretch is the scope's whole answer ([`Lying::Anywhere`])
/// the answer is asked from `nth` for `count` rows, as a continuation at
/// the corpus's basis. Where it is a tab's own rows beside its pages'
/// ([`Lying::In`]) the scope's every row is asked and those lying in the
/// place taken, `nth` on: a scope cannot name a tab without its pages.
pub(crate) fn rows(
    under: Under<'_>,
    items: &Items,
    nth: usize,
    count: usize,
) -> Result<Vec<Row>, SearchError> {
    if count == 0 {
        return Ok(Vec::new());
    }
    match &items.lying {
        Lying::Anywhere => {
            let mut asked = request(under, items, Some(count));
            if let Shape::Rows(rows) = &mut asked.view.shape
                && nth > 0
            {
                rows.after = Some(nth);
                asked.basis = Some(under.corpus.basis.clone());
            }
            Ok(answered(under, &asked)?.rows)
        }
        Lying::In(place) => Ok(lying_in(under, items, place)?
            .into_iter()
            .skip(nth)
            .take(count)
            .collect()),
    }
}

/// The rows request for `items` `under` a list: its scope, the live
/// items of the corpus's realm, `limit` rows at most (every row where
/// none), each carrying the list's values.
fn request(under: Under<'_>, items: &Items, limit: Option<usize>) -> Request {
    Request {
        scope: Scope {
            realm: Some(under.corpus.realm.clone()),
            places: items.scope.clone(),
            ..Scope::default()
        },
        query: QueryInput {
            text: Some(under.meant.text().to_string()),
            ..QueryInput::default()
        },
        view: View::from(Shape::Rows(Rows {
            limit: Some(limit.unwrap_or(usize::MAX)),
            sort: under.order.sort().map(str::to_string),
            desc: under.order.desc(),
            values: under.values.texts().to_vec(),
            ..Rows::default()
        })),
        ..Request::default()
    }
}

/// The search's answer to a stretch's request: its rows carry the list's
/// values, which the request names (the column module's doc, "One list
/// for the whole window").
fn answered(under: Under<'_>, asked: &Request) -> Result<acquisition_search::Answer, SearchError> {
    let answer = acquisition_search::answer(under.corpus, asked)?;
    debug_assert!(
        matches!(&answer.view, ViewOut::Rows(rows) if rows.values == under.values.texts()),
        "a stretch answered another list than the window's"
    );
    Ok(answer)
}

/// Every row of `items`' scope that lies in `place` itself, in order:
/// a tab's own beside its pages'.
fn lying_in(under: Under<'_>, items: &Items, place: &ScopePlace) -> Result<Vec<Row>, SearchError> {
    let asked = request(under, items, None);
    Ok(answered(under, &asked)?
        .rows
        .into_iter()
        .filter(|row| lies_in(&row.place, place))
        .collect())
}

/// Whether an item's place is `place` itself, by its coordinate.
fn lies_in(at: &acquisition_search::corpus::Place, place: &ScopePlace) -> bool {
    at.kind == place.kind.as_str()
        && at.id == place.id
        && (place.kind == PlaceKind::Character || at.league == place.league)
}

/// Which of `items`' rows the item `id` is, under `meant` in `order`:
/// the search's own index of it in the scope's order
/// (`acquisition_search::indices`), or for a tab's own rows beside its
/// pages' its place among them. None where the stretch holds no such
/// item.
pub(crate) fn nth_of(
    under: Under<'_>,
    items: &Items,
    id: &str,
) -> Result<Option<usize>, SearchError> {
    match &items.lying {
        Lying::Anywhere => {
            let asked = request(under, items, None);
            Ok(acquisition_search::indices(under.corpus, &asked, &[id])?
                .into_iter()
                .next()
                .flatten())
        }
        Lying::In(place) => Ok(lying_in(under, items, place)?
            .iter()
            .position(|row| row.id == id)),
    }
}

#[cfg(test)]
mod tests {
    use acquisition_search::answer::{PlaceKind, ScopePlace};
    use acquisition_search::places::Kind;

    use super::{Counted, Lying, Outline, Segment, Spot, Stretch};
    use crate::state::{By, Search};

    fn place(id: &str) -> ScopePlace {
        ScopePlace {
            realm: None,
            kind: PlaceKind::Stash,
            id: id.to_string(),
            league: Some("Standard".to_string()),
        }
    }

    fn spot(id: &str, kind: Kind, own: usize, holds: Vec<Spot>) -> Spot {
        Spot {
            id: id.to_string(),
            name: id.to_uppercase(),
            kind,
            place: (kind != Kind::Folder).then(|| place(id)),
            own,
            all: own + holds.iter().map(|s| s.all).sum::<usize>(),
            never_fetched: false,
            holds,
        }
    }

    /// A folder of one tab, a tab of pages with an item of its own, a
    /// plain tab and an empty one.
    fn counted() -> Counted {
        let spots = vec![
            spot("f", Kind::Folder, 0, vec![spot("c", Kind::Tab, 2, vec![])]),
            spot("m", Kind::Tab, 1, vec![spot("s", Kind::Page, 3, vec![])]),
            spot("t", Kind::Tab, 4, vec![]),
            spot("e", Kind::Tab, 0, vec![]),
        ];
        let basis: acquisition_search::corpus::Basis = serde_json::from_value(serde_json::json!({
            "store": "s", "account": "a", "build": "b",
            "snapshot": { "response": 0, "at": 0, "facts_version": 0 },
            "derivation": 0, "classes": 0, "categories": 0, "beast_colours": 0, "totals": 0,
            "defences": 0, "properties": 0, "intent": 0, "currency": 0, "notes": 0 }))
        .unwrap();
        let league = crate::state::League {
            realm: "pc".to_string(),
            name: "Standard".to_string(),
        };
        Counted {
            key: (basis.clone(), (basis, league), String::new()),
            items: spots.iter().map(|s| s.all).sum(),
            every: spots.iter().flat_map(Spot::scope).collect(),
            spots,
        }
    }

    fn open(places: &[&str]) -> Search {
        let mut search = crate::State::default().search().clone();
        for place in places {
            search.toggle(place, false, false);
        }
        search
    }

    /// Each row as a letter: a head's id, an item's `.`.
    fn drawn(outline: &Outline, from: usize, count: usize) -> String {
        outline
            .stretches(from, count)
            .into_iter()
            .map(|(_, part)| match part {
                Stretch::Head(head) => head.place.clone(),
                Stretch::Items { count, .. } => ".".repeat(count),
            })
            .collect()
    }

    #[test]
    fn every_row_the_outline_counts_is_one_row_of_one_stretch() {
        for search in [open(&[]), open(&["c"]), open(&["c", "m", "s", "t", "e"])] {
            let outline = Outline::of(&counted(), &search, false);
            let whole = drawn(&outline, 0, usize::MAX);
            assert_eq!(whole.chars().count(), outline.rows());
            // any run of rows is that run of the whole
            for from in 0..=outline.rows() {
                for count in 0..=outline.rows() + 1 {
                    let run: String = whole.chars().skip(from).take(count).collect();
                    assert_eq!(
                        drawn(&outline, from, count),
                        run,
                        "{from}+{count} of {whole}"
                    );
                }
            }
            // each part begins at the row it says
            let mut next = 0;
            for (row, part) in outline.stretches(0, usize::MAX) {
                assert_eq!(row, next);
                next += match part {
                    Stretch::Head(_) => 1,
                    Stretch::Items { count, .. } => count,
                };
            }
            assert_eq!(outline.at(outline.rows()), None);
        }
    }

    #[test]
    fn a_place_is_a_head_and_under_it_open_its_own_items_then_the_places_it_holds() {
        let closed = Outline::of(&counted(), &open(&[]), false);
        assert_eq!(
            drawn(&closed, 0, usize::MAX),
            "fcmte",
            "a folder stands open"
        );
        let all = Outline::of(&counted(), &open(&["c", "m", "s", "t", "e"]), false);
        assert_eq!(drawn(&all, 0, usize::MAX), "fc..m.s...t....e");
        // under a filter every place stands open
        assert_eq!(
            drawn(&Outline::of(&counted(), &open(&[]), true), 0, usize::MAX),
            "fc..m.s...t....e"
        );
        let depths: Vec<usize> = all
            .segments()
            .iter()
            .map(|s| match s {
                Segment::Head(head) => head.depth,
                Segment::Items(items) => items.depth,
            })
            .collect();
        assert_eq!(depths, [0, 1, 2, 0, 1, 1, 2, 0, 1, 0]);
        // a head counts its own and what it holds; a tab's own beside
        // its pages are the rows lying in the tab itself
        let Segment::Head(m) = &all.segments()[3] else {
            panic!("m's head")
        };
        assert_eq!((m.place.as_str(), m.count, m.open), ("m", 4, Some(true)));
        let Segment::Items(own) = &all.segments()[4] else {
            panic!("m's own items")
        };
        assert_eq!((own.count, &own.lying), (1, &Lying::In(place("m"))));
        let Segment::Items(page) = &all.segments()[6] else {
            panic!("s's items")
        };
        assert_eq!((page.count, &page.lying), (3, &Lying::Anywhere));
        assert_eq!(all.row_of(page, 2), Some(9));
        assert_eq!(all.row_of(page, 3), None);
    }

    #[test]
    fn by_item_the_list_is_one_head_and_every_item_in_one_stretch() {
        let mut search = open(&[]);
        search.lay_out(By::Item);
        let outline = Outline::of(&counted(), &search, false);
        assert_eq!(outline.rows(), 1 + 10);
        let [Segment::Head(head), Segment::Items(items)] = outline.segments() else {
            panic!("one head and one stretch")
        };
        assert_eq!((head.count, head.open, head.kind), (10, None, None));
        // a folder's tabs, and each tab once: a tab covers its pages
        assert_eq!(
            items.scope,
            [place("c"), place("m"), place("t"), place("e")]
        );
    }
}
