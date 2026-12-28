//! A league's places as the desktop window lists them: its stash tabs as
//! a tree in stash order and its characters in the store's order, each
//! place its store row whole, beside the league's counts; and, asked a
//! query, which of them are listed and how many of the query's matches
//! each holds.
//!
//! A frontend that holds the corpus holds a league's listing too
//! ([`HeldPlaces`]), read at the corpus's basis (C98), and is refused over
//! a corpus of any other, so no frontend sums a tree over a corpus the
//! listing is not of (C46).
//!
//! The tree is the store's listing order nested: a folder holds its tabs,
//! a map or unique tab its pages. A page whose tab the store does not
//! hold stands at the top, a page still. A parent counts the places it
//! holds and those of them never fetched (`holds`).
//!
//! A place that can hold items carries the request that lists them
//! (`request`), made by the function a `tab` count's bucket makes its
//! route with (`counts::place_terms`), so the two select the same items;
//! a folder carries none. No CLI flag and no MCP tool answer this
//! document: a `tab` count already gives an agent a place's request.
//! Nothing here is cut by the read economy's bound (C53).
//!
//! # Asked a query
//!
//! The document still lists every place; asked a query, each place says
//! whether it is `listed`, which it is where it holds a match or a listed
//! place, and each level counts what it `folded`, and of that the never
//! fetched. Unasked, none of these keys stands.
//!
//! Under a query a place's request is the query and its terms, and its
//! `matched` is that request's `total.matched`: a folder's is its places'
//! sum, the top level's sum is the document's `query.matched`, and a tab
//! with pages says the matches in the tab itself apart (`own`). The
//! matches in places of the other kind or of another league stand beside
//! it as `elsewhere`. The tests hold each count to its request's answer,
//! and `matched` and `elsewhere` to the query's `total`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use acquisition_store::coverage::FetchSpan;
use acquisition_store::filter::{ListedCharacter as _, Standing, TabRows, holds_pages};
use acquisition_store::{Annotations, CharacterRow, LeagueHeld, Store, TabRow};
use serde::Serialize;

use crate::answer::{Membership, QueryInput, Request, Rows, Scope, Shape, Total, View};
use crate::bind::Query;
use crate::corpus::{Basis, Corpus, Holder, Id, ItemRef, Realm, moved, reread};
use crate::error::SearchError;
use crate::tabs::TabCounts;
use crate::tree::{Node, grouped};

/// A league's places, counted, then listed whole.
#[derive(Debug, Clone, Serialize)]
pub struct Places {
    pub realm: String,
    pub league: String,
    /// The league's counts: a tabs document's as `tabs` counts them, a
    /// characters document's as `characters` does.
    #[serde(flatten)]
    pub counts: Counted,
    /// The query asked, where one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<Queried>,
    /// The basis the counts under a query were made at (C98).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<Basis>,
    /// The top level, in stash order or the store's.
    pub places: Vec<Place>,
    /// What the top level folds, where a query was asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folded: Option<Holds>,
}

/// The query a places document was asked: its canonical text, its own
/// request over the realm (every league's places) and that request's `total`, the matches in this league's places, and
/// where the rest stand.
#[derive(Debug, Clone, Serialize)]
pub struct Queried {
    pub text: String,
    pub request: Request,
    pub total: Total,
    /// The matches the league's places hold: the top level's sum.
    pub matched: usize,
    /// The query's matches in places of another kind or league than the
    /// document's, by kind and league (the module doc).
    pub elsewhere: Vec<Elsewhere>,
}

/// The query's matches in one kind of place of one league other than a
/// places document's own.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Elsewhere {
    /// `stash` or `character`, as the corpus names a place's kind.
    pub place: String,
    /// The league as the store spells it; none for characters the listing
    /// gave no league.
    pub league: Option<String>,
    /// The query's matches there.
    pub matched: usize,
}

/// The counts a places document stands beside.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Counted {
    Tabs(Box<TabCounts>),
    Characters(CharacterCounts),
}

/// Characters counted (C146, each count says what it counts): the
/// characters document's counts (`acquisition_verbs::Characters`) and
/// the places document's.
#[derive(Debug, Clone, Serialize)]
pub struct CharacterCounts {
    /// Every character the selection holds.
    pub characters: usize,
    /// Of them, those a full fetch (equipment and inventory) has filled.
    pub fetched: usize,
    /// Of the fetched, those whose last full fetch carried no items
    /// (`fetched_items` 0): fetched, and empty.
    pub empty_bodies: usize,
    /// Of them, those listed and never fetched: no answer says what they
    /// hold.
    pub never_fetched: usize,
    /// The live items the store holds at every one of them.
    pub items: i64,
}

impl CharacterCounts {
    pub fn of(rows: &[CharacterRow]) -> CharacterCounts {
        let characters = rows.len();
        let fetched = rows.iter().filter(|c| c.fetched_at.is_some()).count();
        CharacterCounts {
            characters,
            fetched,
            empty_bodies: rows
                .iter()
                .filter(|c| c.fetched_at.is_some() && c.fetched_items == Some(0))
                .count(),
            never_fetched: characters - fetched,
            items: rows.iter().map(|c| c.item_count).sum(),
        }
    }
}

/// What a place is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A stash folder: it holds tabs and no items, and is never fetched.
    Folder,
    /// A stash tab, a map or unique tab among them.
    Tab,
    /// A page of a map or unique tab, fetched with its tab.
    Page,
    Character,
}

/// One place: its store row whole, aged at the answer's time, what it
/// holds where it holds places, and the request that lists its items;
/// under a query, its matches, whether it is listed and what it folds.
#[derive(Debug, Clone, Serialize)]
pub struct Place {
    pub place: Kind,
    #[serde(flatten)]
    pub row: Row,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds: Option<Holds>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<Request>,
    /// Under a query: whether the place holds a match or a listed place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed: Option<bool>,
    /// Under a query: its request's `total.matched`; a folder's, its
    /// places' sum.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched: Option<usize>,
    /// Under a query, a tab that holds pages: the matches in the tab
    /// itself, beside its pages'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub own: Option<usize>,
    /// Under a query, a parent: the places it holds that are not listed,
    /// and of them those never fetched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folded: Option<Holds>,
    /// The places it holds, in their order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<Place>,
    /// Whether what it holds is still to come, by the store's one reading
    /// of a tab and of a character (`acquisition_store::filter`). No
    /// document says it.
    #[serde(skip)]
    pub still_to_come: bool,
}

/// A place's store row.
#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum Row {
    Tab(TabRow),
    Character(CharacterRow),
}

/// Places counted, and of them those never fetched: what a parent holds,
/// or what a level folds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Holds {
    pub places: usize,
    pub never_fetched: usize,
}

impl Holds {
    fn of<'a>(places: impl Iterator<Item = &'a Place>) -> Holds {
        let mut holds = Holds {
            places: 0,
            never_fetched: 0,
        };
        for place in places {
            holds.places += 1;
            holds.never_fetched +=
                usize::from(place.place != Kind::Folder && place.fetched_at().is_none());
        }
        holds
    }
}

/// Places counted whose items are still to come ([`Place::still_to_come`]),
/// each kind on its own: a page is no tab to a player, and Update fetches
/// none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToCome {
    pub tabs: usize,
    pub pages: usize,
    pub characters: usize,
}

impl ToCome {
    fn add(&mut self, kind: Kind) {
        match kind {
            Kind::Folder => {}
            Kind::Tab => self.tabs += 1,
            Kind::Page => self.pages += 1,
            Kind::Character => self.characters += 1,
        }
    }

    /// What `places` hold still to come, themselves and every place under
    /// them, listed under a query or not.
    pub fn of(places: &[Place]) -> ToCome {
        fn walk(places: &[Place], to_come: &mut ToCome) {
            for place in places {
                if place.still_to_come {
                    to_come.add(place.place);
                }
                walk(&place.places, to_come);
            }
        }
        let mut to_come = ToCome::default();
        walk(places, &mut to_come);
        to_come
    }
}

/// A league's two listings and what they name that is still to come: what
/// says how much of the league the store holds, whatever is asked of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    /// Whether a listing of its stash was ever seen. One never seen is
    /// unknown, and no count of it says it is empty.
    pub stash_seen: bool,
    /// Whether a listing of its realm's characters was ever seen.
    pub characters_seen: bool,
    /// The tabs its rows name, no folder and no page.
    pub tabs: usize,
    pub characters: usize,
    /// Of the characters, those never fetched that no fetch fills: GGG
    /// lists them as deleted or expired.
    pub gone: usize,
    pub to_come: ToCome,
}

impl Place {
    pub fn id(&self) -> &str {
        match &self.row {
            Row::Tab(t) => &t.id,
            Row::Character(c) => &c.id,
        }
    }

    pub fn name(&self) -> &str {
        match &self.row {
            Row::Tab(t) => &t.name,
            Row::Character(c) => &c.name,
        }
    }

    pub fn fetched_at(&self) -> Option<i64> {
        match &self.row {
            Row::Tab(t) => t.fetched_at,
            Row::Character(c) => c.fetched_at,
        }
    }

    pub fn item_count(&self) -> i64 {
        match &self.row {
            Row::Tab(t) => t.item_count,
            Row::Character(c) => c.item_count,
        }
    }

    /// Whether it is listed: unasked, every place.
    pub fn is_listed(&self) -> bool {
        self.listed != Some(false)
    }
}

/// Where a places document reads: the store, the intent its corpus is
/// priced by, and the holder of the corpus a query is answered over.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub store: &'a Store,
    pub intent: &'a Annotations,
    pub holder: &'a Holder,
}

impl Places {
    /// Every place, each before the places it holds, in order.
    pub fn every(&self) -> Vec<&Place> {
        fn walk<'a>(places: &'a [Place], out: &mut Vec<&'a Place>) {
            for place in places {
                out.push(place);
                walk(&place.places, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.places, &mut out);
        out
    }

    /// The places marked under the query asked (the module doc): each
    /// place's matches tallied from the one answer the query's own request
    /// was given ([`Asked::answered`]), then each place listed or folded
    /// and each level's fold counted. Asked none, the document as it is.
    /// `terms` gives a place's own terms, its request's without the query.
    fn marked(
        mut self,
        asked: Option<&Asked>,
        terms: &dyn Fn(&Row) -> Vec<Node>,
        now: i64,
    ) -> Result<Places, SearchError> {
        if let Some(asked) = asked {
            let answered = asked.answer.clone().aged(now);
            let matches: Vec<ItemRef<'_>> =
                asked.at.iter().map(|at| asked.corpus.item(*at)).collect();
            let matched = tallied(&matches, &mut self.places, terms)?;
            let kind = match self.counts {
                Counted::Tabs(_) => "stash",
                Counted::Characters(_) => "character",
            };
            let elsewhere = elsewhere(&matches, kind, &self.league);
            let mut request = asked.request.clone();
            request.query.text = Some(answered.query.text.clone());
            self.query = Some(Queried {
                text: answered.query.text,
                request,
                total: answered.total,
                matched,
                elsewhere,
            });
            self.basis = Some(asked.corpus.basis.clone());
            self.folded = Some(fold(&mut self.places));
        }
        Ok(self)
    }
}

/// A league's places as the store lists them — its stash tabs and its
/// characters — read at a corpus's basis (`steady`) and held, so a
/// holder of the corpus has both places documents counted under any
/// query with no read of the store ([`HeldPlaces::asked`]). Of
/// one realm and of live items, as both documents are; both listings and
/// the basis they were read at are one state.
#[derive(Debug, Clone)]
pub struct HeldPlaces {
    realm: String,
    league: String,
    basis: Basis,
    tabs: Listing,
    characters: Listing,
    arrival: Arrival,
}

/// A league's two places documents, asked one query at one time.
#[derive(Debug, Clone, Serialize)]
pub struct LeaguePlaces {
    pub tabs: Places,
    pub characters: Places,
}

impl HeldPlaces {
    /// The league's stash tabs and its characters, at the basis of the
    /// holder's corpus of the realm's live items.
    pub fn read(
        at: Reading,
        realm: &str,
        league: &str,
        now: i64,
    ) -> Result<HeldPlaces, SearchError> {
        let (corpus, (tabs, characters)) = steady(at, &live(realm, None), || {
            Ok((
                Listing::tabs(at.store, realm, league, now)?,
                Listing::characters(at.store, realm, league)?,
            ))
        })?;
        let seen = |kind: &str, of: Option<&str>| {
            let mut listings = corpus.listings.iter();
            listings.any(|seen| {
                seen.realm == realm && seen.kind == kind && seen.league.as_deref() == of
            })
        };
        let ((held, stash), (named, worn)) = (tabs.arrived(), characters.arrived());
        let gone = match &characters {
            Listing::Characters(rows) => {
                let never = rows.iter().filter(|row| row.fetched_at.is_none());
                never.filter(|row| !row.still_to_come()).count()
            }
            Listing::Tabs { .. } => 0,
        };
        let arrival = Arrival {
            gone,
            stash_seen: seen("stash", Some(league)),
            characters_seen: seen("character", None),
            tabs: held,
            characters: named,
            to_come: ToCome {
                characters: worn.characters,
                ..stash
            },
        };
        Ok(HeldPlaces {
            arrival,
            realm: realm.to_string(),
            league: league.to_string(),
            basis: corpus.basis.clone(),
            tabs,
            characters,
        })
    }

    /// The basis the listings were read at: the corpus
    /// [`HeldPlaces::asked`] takes is of it.
    pub fn basis(&self) -> &Basis {
        &self.basis
    }

    /// How much of the league the store holds.
    pub fn arrival(&self) -> &Arrival {
        &self.arrival
    }

    /// The league's two documents asked `query`'s text (none or blank, no
    /// query), their ages said at `now`, counted over `corpus` with no
    /// read of the store, the query evaluated once for both. A corpus of
    /// another basis than the listings', of another realm, or holding more
    /// than the live items is refused, as an answer refuses a request
    /// naming them; so is a query the search refuses, as it refuses it.
    pub fn asked(
        &self,
        corpus: &Corpus,
        query: Option<&str>,
        now: i64,
    ) -> Result<LeaguePlaces, SearchError> {
        if corpus.membership != Membership::Live {
            return Err(SearchError::scope(
                "membership_mismatch",
                format!(
                    "a places document counts the live items, and this corpus holds membership `{}`",
                    corpus.membership.as_str()
                ),
            ));
        }
        if corpus.realm != Realm::One(self.realm.clone()) {
            return Err(SearchError::scope(
                "realm_mismatch",
                format!(
                    "these places are of `{}` and this corpus holds `{}`",
                    self.realm,
                    corpus.realm.as_str()
                ),
            ));
        }
        if corpus.basis != self.basis {
            return Err(SearchError::scope(
                "basis_changed",
                format!(
                    "these places were read at another basis than this corpus's — {}: read them again",
                    self.basis.against(&corpus.basis)
                ),
            ));
        }
        let queried = queried(&self.realm, query)?;
        let asked = queried
            .as_ref()
            .map(|(request, query)| Asked::answered(request, query, corpus))
            .transpose()?;
        let placed = |listing: &Listing| {
            listing
                .clone()
                .placed(&self.realm, &self.league, asked.as_ref(), now)
        };
        Ok(LeaguePlaces {
            tabs: placed(&self.tabs)?,
            characters: placed(&self.characters)?,
        })
    }
}

/// What a places document reads of the store: a league's tabs — the
/// rows, their fetch span unaged, and the realm's leagues held — or its
/// characters.
#[derive(Debug, Clone)]
enum Listing {
    Tabs {
        rows: Vec<TabRow>,
        span: Box<FetchSpan>,
        held: Vec<LeagueHeld>,
    },
    Characters(Vec<CharacterRow>),
}

impl Listing {
    /// One read snapshot of the league's tabs (`Store::tabs_document`).
    fn tabs(store: &Store, realm: &str, league: &str, now: i64) -> Result<Listing, SearchError> {
        let (rows, coverage, held) = store
            .tabs_document(realm, league, now)
            .map_err(SearchError::Store)?;
        Ok(Listing::Tabs {
            rows,
            span: Box::new(coverage.span),
            held,
        })
    }

    fn characters(store: &Store, realm: &str, league: &str) -> Result<Listing, SearchError> {
        store
            .characters(Some(realm), Some(league))
            .map(Listing::Characters)
            .map_err(SearchError::Store)
    }

    /// The tabs or the characters its rows name, no folder and no page,
    /// and what of them is still to come.
    fn arrived(&self) -> (usize, ToCome) {
        let mut to_come = ToCome::default();
        let named = match self {
            Listing::Tabs { rows, .. } => {
                let among = TabRows::of(rows);
                let mut tabs = 0;
                for row in rows {
                    let kind = match among.standing(row) {
                        Standing::Tab { .. } => Kind::Tab,
                        Standing::Folder => Kind::Folder,
                        // the tree stands a page whose tab is not held as
                        // a page still
                        Standing::Page { .. } | Standing::Orphan => Kind::Page,
                    };
                    tabs += usize::from(kind == Kind::Tab);
                    if among.still_to_come(row) {
                        to_come.add(kind);
                    }
                }
                tabs
            }
            Listing::Characters(rows) => {
                to_come.characters = rows.iter().filter(|c| c.still_to_come()).count();
                rows.len()
            }
        };
        (named, to_come)
    }

    /// The document of these places, each place's request made under
    /// `asked`'s query, its rows' ages said at `now`.
    fn placed(
        self,
        realm: &str,
        league: &str,
        asked: Option<&Asked>,
        now: i64,
    ) -> Result<Places, SearchError> {
        let query = asked.map(|a| a.query);
        // whether another listed league folds to this one's name
        let twinned = match &self {
            Listing::Tabs { held, .. } => {
                let folded = crate::bind::folded(league);
                held.iter()
                    .filter_map(|h| h.league.as_deref())
                    .any(|other| other != league && crate::bind::folded(other) == folded)
            }
            Listing::Characters(_) => false,
        };
        let terms = |row: &Row| match row {
            Row::Tab(tab) => crate::counts::place_terms(&tab.id, Some(&tab.league), twinned),
            Row::Character(character) => crate::counts::place_terms(&character.id, None, false),
        };
        // read over the league's rows whole, before the tree takes them
        let to_come: HashSet<String> = match &self {
            Listing::Tabs { rows, .. } => {
                let among = TabRows::of(rows);
                rows.iter()
                    .filter(|row| among.still_to_come(row))
                    .map(|row| row.id.clone())
                    .collect()
            }
            Listing::Characters(rows) => rows
                .iter()
                .filter(|row| row.still_to_come())
                .map(|row| row.id.clone())
                .collect(),
        };
        let stand = |place: Kind, row: Row, places: Vec<Place>| Place {
            place,
            holds: (!places.is_empty()).then(|| Holds::of(places.iter())),
            request: (place != Kind::Folder).then(|| request(realm, query, terms(&row))),
            listed: None,
            matched: None,
            own: None,
            folded: None,
            places,
            still_to_come: to_come.contains(match &row {
                Row::Tab(tab) => &tab.id,
                Row::Character(character) => &character.id,
            }),
            row,
        };
        let (counts, places) = match self {
            Listing::Tabs { rows, span, .. } => {
                let mut counts = TabCounts::of(&rows);
                counts.span = *span;
                counts.span.aged(now);
                let places = tab_tree(rows, &|kind, row, places| {
                    stand(kind, Row::Tab(row.aged(now)), places)
                });
                (Counted::Tabs(Box::new(counts)), places)
            }
            Listing::Characters(rows) => (
                Counted::Characters(CharacterCounts::of(&rows)),
                rows.into_iter()
                    .map(|row| stand(Kind::Character, Row::Character(row.aged(now)), Vec::new()))
                    .collect(),
            ),
        };
        Places {
            realm: realm.to_string(),
            league: league.to_string(),
            counts,
            query: None,
            basis: None,
            places,
            folded: None,
        }
        .marked(asked, &terms, now)
    }
}

/// A query asked of places documents: its own request, bound, the corpus
/// the documents stand at, and that request's one answer with where each
/// of its matches lies, which every document asked it tallies its places
/// from.
struct Asked<'a> {
    request: &'a Request,
    query: &'a Query,
    corpus: &'a Corpus,
    answer: crate::answer::Answer,
    at: Vec<usize>,
}

impl<'a> Asked<'a> {
    /// The query's own request answered over `corpus`, once
    /// ([`crate::answer::matched_at`]): its total alone, no row and no
    /// order, and where each match lies.
    fn answered(
        request: &'a Request,
        query: &'a Query,
        corpus: &'a Corpus,
    ) -> Result<Asked<'a>, SearchError> {
        let mut own = request.clone();
        own.view = View::from(Shape::Rows(Rows {
            limit: Some(0),
            sort: Some(crate::answer::PLACE_ORDER.to_string()),
            ..Rows::default()
        }));
        let (answer, at) = crate::answer::matched_at(corpus, &own)?;
        Ok(Asked {
            request,
            query,
            corpus,
            answer,
            at,
        })
    }
}

/// The query's matches outside places of `kind` in `league`, counted by
/// each place's kind and league: the league's other kind first, then
/// each other league in name order, the characters with no league last;
/// within a league, stash before character.
fn elsewhere(matches: &[ItemRef<'_>], kind: &str, league: &str) -> Vec<Elsewhere> {
    let mut by: std::collections::BTreeMap<(bool, bool, Option<String>, String), usize> =
        std::collections::BTreeMap::new();
    for held in matches {
        let place = held.place();
        let here = place.league() == Some(league);
        if here && place.kind() == kind {
            continue;
        }
        *by.entry((
            !here,
            place.league().is_none(),
            place.league().map(str::to_string),
            place.kind().to_string(),
        ))
        .or_default() += 1;
    }
    by.into_iter()
        .map(|((_, _, league, place), matched)| Elsewhere {
            place,
            league,
            matched,
        })
        .collect()
}

/// Each place's `matched` and a tab's `own` (the module doc), tallied
/// from the query's matches by the location each lies in: a place's
/// matches are those lying in it and, for a tab, in its pages — what its
/// terms select (`counts::place_terms`) — and a folder's its places'
/// sum. An `id:` term also holds on an item whose own id it names, so a
/// match whose id is a place's is tried against that place's own terms,
/// where it lies elsewhere. The matches the top level holds.
fn tallied(
    matches: &[ItemRef<'_>],
    places: &mut [Place],
    terms: &dyn Fn(&Row) -> Vec<Node>,
) -> Result<usize, SearchError> {
    // by the location's kind, id and league, and a page's by its tab's
    type At<'a> = (&'a str, &'a str, Option<&'a str>);
    let mut lying: HashMap<At, usize> = HashMap::new();
    let mut paged: HashMap<At, usize> = HashMap::new();
    let mut named: HashMap<Id<'_>, Vec<ItemRef<'_>>> = HashMap::new();
    for held in matches {
        let place = held.place();
        let league = (place.kind() == "stash").then_some(place.league().unwrap_or(""));
        *lying.entry((place.kind(), place.id(), league)).or_default() += 1;
        if let Some(tab) = place.parent() {
            *paged.entry((place.kind(), tab.id, league)).or_default() += 1;
        }
        named.entry(held.id()).or_default().push(*held);
    }
    fn walk(
        places: &mut [Place],
        lying: &HashMap<At, usize>,
        paged: &HashMap<At, usize>,
        named: &HashMap<Id<'_>, Vec<ItemRef<'_>>>,
        terms: &dyn Fn(&Row) -> Vec<Node>,
    ) -> Result<usize, SearchError> {
        let mut sum = 0;
        for place in places {
            let inner = walk(&mut place.places, lying, paged, named, terms)?;
            let matched = match place.place {
                Kind::Folder => inner,
                _ => {
                    let id = place.id();
                    let at: At = match &place.row {
                        Row::Tab(tab) => ("stash", id, Some(tab.league.as_str())),
                        Row::Character(_) => ("character", id, None),
                    };
                    let here = lying.get(&at).copied().unwrap_or(0);
                    let below = paged.get(&at).copied().unwrap_or(0);
                    // an item whose own id is the place's, lying elsewhere
                    let mut by_id = 0;
                    if let Some(items) = named.get(&Id::Text(id)) {
                        let bound = crate::bind::bind(&grouped(terms(&place.row), Node::All))?;
                        by_id = items
                            .iter()
                            .filter(|held| {
                                held.place().id() != id
                                    && held.place().parent().is_none_or(|p| p.id != id)
                            })
                            .filter(|held| crate::answer::is_true(&bound, **held))
                            .count();
                    }
                    if place.place == Kind::Tab && place.holds.is_some() {
                        place.own = Some(here);
                    }
                    here + below + by_id
                }
            };
            place.matched = Some(matched);
            sum += matched;
        }
        Ok(sum)
    }
    walk(places, &lying, &paged, &named, terms)
}

/// Each place marked listed or folded, deepest first (the module doc),
/// each parent's fold counted: what this level folds.
fn fold(places: &mut [Place]) -> Holds {
    for place in places.iter_mut() {
        let inner = fold(&mut place.places);
        if place.holds.is_some() {
            place.folded = Some(inner);
        }
        let own = place.matched.unwrap_or(0) > 0;
        place.listed = Some(own || place.places.iter().any(Place::is_listed));
    }
    Holds::of(places.iter().filter(|p| !p.is_listed()))
}

/// A request of `realm`'s live items, asked `text`.
fn live(realm: &str, text: Option<String>) -> Request {
    Request {
        scope: Scope {
            realm: Some(Realm::One(realm.to_string())),
            ..Scope::default()
        },
        query: QueryInput {
            text,
            ..QueryInput::default()
        },
        ..Request::default()
    }
}

/// The query `text` asks of a places document over `realm`, where it
/// asks one (blank, none): its own request, checked (refused as the search refuses
/// it), and bound.
fn queried(realm: &str, text: Option<&str>) -> Result<Option<(Request, Query)>, SearchError> {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    let request = live(realm, Some(text.to_string()));
    request.check()?;
    let query = request.bind()?;
    Ok(Some((request, query)))
}

/// A read made at the basis of the holder's corpus for `request`'s scope
/// (C98): the corpus, then `read`, then [`Corpus::is_current`]; where the
/// store moved between, both again (`corpus::reread`), then the error a
/// moving store is.
fn steady<T>(
    at: Reading,
    request: &Request,
    mut read: impl FnMut() -> Result<T, SearchError>,
) -> Result<(Arc<Corpus>, T), SearchError> {
    reread(|| {
        let corpus = at.holder.corpus(request, at.store, at.intent)?;
        let listed = read()?;
        if corpus.is_current(at.store, at.intent)? {
            Ok((corpus, listed))
        } else {
            Err(moved())
        }
    })
}

/// The request that lists a place's items: its terms over its realm, the
/// live items; under a query, the query's terms and the place's, and-ed.
fn request(realm: &str, query: Option<&Query>, terms: Vec<Node>) -> Request {
    let node = match query.map(|q| q.tree().clone()) {
        None => grouped(terms, Node::All),
        Some(Node::All(mut and)) => {
            and.extend(terms);
            Node::All(and)
        }
        Some(root) => Node::All([vec![root], terms].concat()),
    };
    live(realm, Some(crate::print::print(&node)))
}

/// The tabs nested: a row whose parent is a listed map or unique tab is
/// a page under it, a row whose parent is a listed folder a tab in it,
/// and a row whose parent the store does not hold a page at the top.
/// `stand` makes each place of its row and the places under it.
fn tab_tree(rows: Vec<TabRow>, stand: &dyn Fn(Kind, TabRow, Vec<Place>) -> Place) -> Vec<Place> {
    let types: HashMap<String, String> = rows
        .iter()
        .map(|r| (r.id.clone(), r.r#type.clone()))
        .collect();
    let mut top: Vec<(Kind, TabRow)> = Vec::new();
    let mut under: HashMap<String, Vec<(Kind, TabRow)>> = HashMap::new();
    for row in rows {
        let parent = row.parent.clone().filter(|p| *p != row.id);
        let kind = if acquisition_store::is_folder_type(&row.r#type) {
            Kind::Folder
        } else {
            match parent.as_deref().map(|p| types.get(p)) {
                Some(Some(t)) if holds_pages(t) => Kind::Page,
                // a parent the store does not hold: a page whose tab is
                // gone from the listing
                Some(None) => Kind::Page,
                _ => Kind::Tab,
            }
        };
        match parent.filter(|p| {
            types
                .get(p)
                .is_some_and(|t| holds_pages(t) || acquisition_store::is_folder_type(t))
        }) {
            Some(p) => under.entry(p).or_default().push((kind, row)),
            None => top.push((kind, row)),
        }
    }
    fn build(
        (kind, row): (Kind, TabRow),
        under: &mut HashMap<String, Vec<(Kind, TabRow)>>,
        stand: &dyn Fn(Kind, TabRow, Vec<Place>) -> Place,
    ) -> Place {
        let places = under
            .remove(&row.id)
            .unwrap_or_default()
            .into_iter()
            .map(|child| build(child, under, stand))
            .collect();
        stand(kind, row, places)
    }
    top.into_iter()
        .map(|place| build(place, &mut under, stand))
        .collect()
}

#[cfg(test)]
mod tests {
    use acquisition_store::{Annotations, Endpoint, FactsWriter};
    use serde_json::{Value, json};

    use super::{Reading, steady};
    use crate::answer::{QueryInput, Request};
    use crate::corpus::Holder;
    use crate::error::SearchError;

    /// A tab of pc Standard fetched holding `items`, at `at`.
    fn fetched(s: &mut FactsWriter, items: &[&str], at: i64) {
        let items: Vec<Value> = items
            .iter()
            .map(|id| {
                json!({ "id": id, "name": "Doom Loop", "typeLine": "Iron Ring", "baseType": "Iron Ring",
                        "rarity": "Rare", "frameTypeId": "Rare", "identified": true, "ilvl": 84, "x": 0, "y": 0 })
            })
            .collect();
        s.record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "t1".into(),
                sub: None,
            },
            &json!({ "realm": "pc", "league": "Standard", "id": "t1" }),
            200,
            &json!({ "stash": { "id": "t1", "name": "Rings", "type": "PremiumStash", "items": items } }),
            at,
        )
        .unwrap();
    }

    /// A league held is asked both its documents from one evaluation of
    /// a query (`HeldPlaces::asked`), and from none where no query is
    /// asked.
    #[test]
    fn a_league_held_counts_its_tabs_and_characters_from_one_evaluation() {
        use super::HeldPlaces;
        use crate::answer::EVALUATIONS;
        let mut s = FactsWriter::open_memory().unwrap();
        s.record(
            &Endpoint::Profile,
            &json!({}),
            200,
            &json!({ "uuid": "u-1", "name": "A" }),
            1,
        )
        .unwrap();
        s.record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "realm": "pc", "league": "Standard" }),
            200,
            &json!({ "stashes": [{ "id": "t1", "name": "Rings", "type": "PremiumStash" }] }),
            2,
        )
        .unwrap();
        fetched(&mut s, &["a", "b"], 3);
        s.record(
            &Endpoint::Characters { realm: "pc".into() },
            &json!({ "realm": "pc" }),
            200,
            &json!({ "characters": [{ "id": "c1", "name": "Low", "league": "Standard", "level": 1 }] }),
            4,
        )
        .unwrap();
        let intent = Annotations::open_memory_for("u-1").unwrap();
        let holder = Holder::new();
        let at = Reading {
            store: &s,
            intent: &intent,
            holder: &holder,
        };
        let held = HeldPlaces::read(at, "pc", "Standard", 10).unwrap();
        let live = Request {
            scope: crate::answer::Scope {
                realm: Some(crate::corpus::Realm::One("pc".to_string())),
                ..crate::answer::Scope::default()
            },
            ..Request::default()
        };
        let corpus = holder.corpus(&live, &s, &intent).unwrap();
        for (query, evaluations) in [(None, 0), (Some("rarity=rare"), 1)] {
            EVALUATIONS.with(|n| n.set(0));
            let league = held.asked(&corpus, query, 20).unwrap();
            assert_eq!(
                EVALUATIONS.with(std::cell::Cell::get),
                evaluations,
                "{query:?}"
            );
            let matched = |places: &super::Places| places.query.as_ref().map(|q| q.matched);
            assert_eq!(matched(&league.tabs), query.map(|_| 2));
            assert_eq!(matched(&league.characters), query.map(|_| 0));
        }
    }

    /// C98: a write between the listing's read and the
    /// check reads both again, so the listing and the corpus stand at
    /// one basis; a store that moves at every read is an error after
    /// three, as a corpus's read is.
    #[test]
    fn a_write_between_the_listing_and_the_check_reads_both_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("facts.db");
        let mut writer = FactsWriter::open(&path).unwrap();
        writer
            .record(
                &Endpoint::Profile,
                &json!({}),
                200,
                &json!({ "uuid": "u-1", "name": "A" }),
                1,
            )
            .unwrap();
        writer
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: "Standard".into(),
                },
                &json!({ "realm": "pc", "league": "Standard" }),
                200,
                &json!({ "stashes": [{ "id": "t1", "name": "Rings", "type": "PremiumStash" }] }),
                2,
            )
            .unwrap();
        fetched(&mut writer, &["a"], 3);
        let reader = FactsWriter::open(&path).unwrap();
        let intent = Annotations::open_memory_for("u-1").unwrap();
        let holder = Holder::new();
        let at = Reading {
            store: &reader,
            intent: &intent,
            holder: &holder,
        };
        let request = Request {
            query: QueryInput {
                text: Some("rarity=rare".to_string()),
                ..QueryInput::default()
            },
            ..Request::default()
        };
        let mut reads = 0;
        let (corpus, listing) = steady(at, &request, || {
            reads += 1;
            let listing = reader
                .tabs_document("pc", "Standard", 10)
                .map_err(SearchError::Store)?;
            if reads == 1 {
                fetched(&mut writer, &["a", "b"], 4 + reads);
            }
            Ok(listing)
        })
        .unwrap();
        assert_eq!(reads, 2, "read again after the write");
        assert!(corpus.is_current(&reader, &intent).unwrap());
        assert_eq!(corpus.items().len(), 2);
        assert_eq!(
            listing.0[0].item_count, 2,
            "the listing at the corpus's basis"
        );

        let mut reads = 0;
        let moving = steady(at, &request, || {
            reads += 1;
            fetched(&mut writer, &["a"], 10 + reads);
            Ok(())
        });
        assert_eq!(moving.unwrap_err().kind(), "basis_moved");
        assert_eq!(usize::try_from(reads).unwrap(), crate::corpus::REREADS);
    }
}
