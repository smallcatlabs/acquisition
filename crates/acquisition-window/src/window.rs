//! The window: what it keeps, and the one function that answers a page.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;

use acquisition_search::SearchError;
use acquisition_search::answer::{Request, Scope, ScopePlace, Total};
use acquisition_search::corpus::{
    Basis, Corpus, Holder, ItemRef, PlaceRef, REALMS, Realm, moved, reread, shares_stash,
};
use acquisition_search::places::{Arrival, Kind, Reading, ToCome};
use acquisition_search::words::{
    league_named, left_out_words, plural, price_to_a_player, reason_to_a_player, site_to_a_player,
};
use acquisition_store::filter::{Standing, TabRows};
use acquisition_store::{Annotations, Revision, Store};

use crate::columns::{self, Values};
use crate::document::{
    Aged, Body, Card, Control, Copies, Document, Drawn, FormGroup, FormInput, FormLine,
    LeagueChoice, List, More, Refused, Row, SearchTab, StatGroup, StatSection,
};
use crate::form::{self, Asks, Folded, Meant, Refusal, Takes, Told};
use crate::kept::{Kept, Source};
use crate::outline::{
    self, Counted, Head, Items, Listing, Lying, Oldest, Outline, Segment, Stood, Stretch, Under,
};
use crate::state::{Act, Ask, At, By, League, Move, Search, SearchAct, State, Wanted};
use crate::stats;

/// The key of the places counted under a query: the corpus's basis, the
/// listing's key and the query's text.
type CountedKey = (Basis, (Basis, League), String);

/// The key of a list's values: the corpus's basis, the counted places'
/// key, the order's value and the ids and values of the columns a person
/// added.
type ValuesKey = (Basis, CountedKey, Option<String>, Vec<(String, String)>);

/// A resident window over one account's store. It holds what C206 lets a
/// window keep, each found only by the key of all it was made from
/// ([`crate::kept`]); rows are never kept.
#[derive(Debug, Default)]
pub struct Window {
    holder: Holder,
    listing: Kept<(Basis, League), Listing>,
    counted: Kept<CountedKey, Counted>,
    values: Kept<ValuesKey, Values>,
    leagues: Kept<(PathBuf, Revision), Vec<Offered>>,
}

impl Window {
    pub fn new() -> Window {
        Window::default()
    }

    /// The document that answers `ask` at `now`, over the account whose
    /// facts and intent are `store` and `intent`, opened read-only by
    /// the program that holds this window. A function of its arguments
    /// and of what the store holds: no clock is read here and no door
    /// opened. `no_league_held` is the sentence a document says of the
    /// store where it lists no league of the account's items
    /// ([`Document::notice`], decided once for every body): the
    /// program's words, as `now` is its time, since this crate names no
    /// verb.
    ///
    /// Each act is done in order on the state `ask.address` names
    /// ([`crate::state`]). A toggle flips a place of the list, and a move
    /// picks the item of the row it lands on and reveals it, over the list
    /// as the acts before left it: with no list, or a place it does not
    /// hold, each changes nothing. A move to the first reveals the list's
    /// top, the heads over its first item with it, and so does an order
    /// chosen. The document is then of the state the
    /// acts left ([`Body`]), every part of it at one basis.
    ///
    /// Rows wanted at the pick begin half the count above the row the acts
    /// reveal, else the pick's, and reveal it; rows wanted at a row begin
    /// there, or about the row revealed where that is none of them. At
    /// most [`crate::Wanted::MOST`] are drawn.
    ///
    /// Where the store moves while an ask reads it, the whole answer is
    /// made again (`corpus::reread`). A store that fails, or one that moves
    /// at every read (`basis_moved`), is the error.
    pub fn ask(
        &mut self,
        store: &Store,
        intent: &Annotations,
        ask: &Ask,
        now: i64,
        no_league_held: &str,
    ) -> Result<Document, SearchError> {
        reread(|| self.answer(store, intent, ask, now, no_league_held))
    }

    /// One reading of [`Window::ask`]'s answer.
    fn answer(
        &mut self,
        store: &Store,
        intent: &Annotations,
        ask: &Ask,
        now: i64,
        no_league_held: &str,
    ) -> Result<Document, SearchError> {
        let mut state = State::read(&ask.address);
        let mut reveal = None;
        // an act's row is revealed while no later act changes the state
        for act in &ask.acts {
            let before = state.clone();
            let mut reveals = None;
            match act {
                Act::On { search, act } if *search == state.shown().to_string() => {
                    reveals = self.act(store, intent, &mut state, act)?;
                }
                // made on a search not shown as its turn comes: not done
                Act::On { .. } => {}
                Act::League(league) => state.stand_in(league),
                Act::AddSearch => state.add_search(),
                Act::MoreLike { item, query } => state.more_like(item, query),
                Act::ShowSearch { search } => state.show_search(search),
                Act::NameSearch { search, name } => state.name_search(search, name),
                Act::CloseSearch { search } => state.close_search(search),
            }
            if reveals.is_some() || before != state {
                reveal = reveals;
            }
        }
        // the one fold of the form: the query the list is asked under, the
        // form drawn and what the list says of itself are all made of it
        let folded = state.fold();
        let drawn_form = form(state.search(), &folded);
        // the league's corpus's, else the store's as it stands
        let (basis, updated, oldest) = match state.league() {
            Some(league) => {
                let (corpus, listing) =
                    stands(&self.holder, &mut self.listing, store, intent, league)?;
                let said = updated_says(&league.realm, listing.arrival());
                (corpus.basis.clone(), Some(said), listing.oldest())
            }
            None => (Basis::standing(store, intent)?, None, Oldest::default()),
        };
        let listed = self.listed(store, intent, &state, &folded)?;
        // one document is of one state of the store
        if let Some(listed) = &listed
            && listed.corpus.basis != basis
        {
            return Err(moved());
        }
        let body = match (listed, &folded.meant) {
            (Some(listed), _) => {
                let mut drawn = listed.drawn(store, ask.rows, reveal, now)?;
                drawn.says = says(
                    &drawn_form,
                    drawn.items,
                    listed.counted.filled(),
                    listed.values.undecided(),
                );
                Body::Drawn(Box::new(drawn))
            }
            (None, Err(refusal)) if state.league().is_some() => Body::Refused(Refused {
                says: refused_says(&drawn_form, refusal),
                refusal: refusal.clone(),
            }),
            (None, _) => Body::Choose,
        };
        let revision = basis.snapshot;
        let held = self.leagues.of(Facts { store, revision }, Facts::leagues)?;
        let leagues = choices(held, state.league());
        // what the store says of itself, whatever body stands
        let none_held = held.iter().all(|league| !league.held);
        let notice = none_held.then(|| no_league_held.to_string());
        Ok(Document {
            address: state.address(),
            basis,
            league: state.league().cloned(),
            leagues,
            notice,
            updated,
            ages: ages(oldest),
            searches: state
                .searches()
                .iter()
                .map(|search| SearchTab {
                    key: search.key().to_string(),
                    name: search.name().to_string(),
                    shown: search.key() == state.shown(),
                })
                .collect(),
            search: state.shown().to_string(),
            form: drawn_form,
            by: state.search().by(),
            body,
        })
    }

    /// `act` done on the search `state` shows, and the row it reveals: the
    /// one a move lands on, or the list's top.
    fn act(
        &mut self,
        store: &Store,
        intent: &Annotations,
        state: &mut State,
        act: &SearchAct,
    ) -> Result<Option<usize>, SearchError> {
        let search = state.search_mut();
        match act {
            SearchAct::Edit { input, text } => search.edit(input, text),
            SearchAct::Heading { group } => search.heading(group),
            SearchAct::Group { kind } => search.change_lines(|lines| lines.add_group(kind)),
            SearchAct::Stat { id, group } => {
                search.change_lines(|lines| lines.add_stat(id, group.as_deref()));
            }
            SearchAct::Kind { group, kind } => {
                search.change_lines(|lines| lines.set_kind(group, kind));
            }
            SearchAct::Remove { line } => search.change_lines(|lines| lines.remove(line)),
            // the head of the order's own column turns the order as held
            SearchAct::Order { column } => {
                let realm = state.league().map_or("", |league| &league.realm);
                let held = state.search().order().sort();
                let held = held.filter(|held| columns::read_in(realm, held) == *column);
                let column = held.unwrap_or(column).to_string();
                state.search_mut().order_by(&column);
                return Ok(Some(0));
            }
            SearchAct::AddColumn { id } => search.add_column(id),
            SearchAct::RemoveColumn { id } => search.remove_column(id),
            SearchAct::By(by) => search.lay_out(*by),
            SearchAct::Pick { item } => search.pick_item(Some(item.clone())),
            SearchAct::Toggle { place } => {
                if let Some(listed) = self.listed(store, intent, state, &state.fold())?
                    && let Some(spot) = listed.counted.spot(place)
                {
                    let (folder, filtered) = (spot.kind == Kind::Folder, listed.meant.filters());
                    state.search_mut().toggle(place, folder, filtered);
                }
            }
            SearchAct::Move(by) => {
                if let Some(listed) = self.listed(store, intent, state, &state.fold())? {
                    let row = listed.moved(*by)?.map(|(row, id)| {
                        state.search_mut().pick_item(Some(id));
                        row
                    });
                    return Ok(match by {
                        Move::First => Some(0),
                        Move::Last | Move::By(_) => row,
                    });
                }
            }
        }
        Ok(None)
    }

    /// The list of `state` as it stands, whose form folds to `folded`:
    /// none with no league or a form that makes no query.
    fn listed(
        &mut self,
        store: &Store,
        intent: &Annotations,
        state: &State,
        folded: &Folded,
    ) -> Result<Option<Listed<'_>>, SearchError> {
        let Some(league) = state.league() else {
            return Ok(None);
        };
        let Ok(meant) = folded.meant.clone() else {
            return Ok(None);
        };
        let (corpus, listing) = stands(&self.holder, &mut self.listing, store, intent, league)?;
        let counted = self
            .counted
            .of((corpus.as_ref(), listing, &meant), Counted::of)?;
        let search = state.search().in_realm(&league.realm);
        let values = self.values.of(
            (corpus.as_ref(), counted, search.order(), search.columns()),
            Values::of,
        )?;
        Ok(Some(Listed {
            corpus: Arc::clone(&corpus),
            league: league.clone(),
            meant,
            search,
            listing,
            counted,
            values,
        }))
    }
}

/// The corpus of `league`'s realm as the store stands, and the league's
/// listing at its basis: what the league's sentence and its list are both
/// read of, a form that makes no query or not.
fn stands<'k>(
    holder: &Holder,
    listing: &'k mut Kept<(Basis, League), Listing>,
    store: &Store,
    intent: &Annotations,
    league: &League,
) -> Result<(Arc<Corpus>, &'k Listing), SearchError> {
    let live = Request {
        scope: Scope {
            realm: Some(Realm::One(league.realm.clone())),
            ..Scope::default()
        },
        ..Request::default()
    };
    let at = Reading {
        store,
        intent,
        holder,
    };
    let corpus = holder.corpus(&live, store, intent)?;
    let stood = Stood {
        at,
        corpus: &corpus,
    };
    let listing = listing.of((stood, league), Listing::read)?;
    Ok((corpus, listing))
}

/// One list: the corpus it stands at, the league, the query, the
/// places counted under it and the values its rows carry.
struct Listed<'k> {
    corpus: Arc<Corpus>,
    league: League,
    meant: Meant,
    /// The search as the league's realm reads it.
    search: Search,
    listing: &'k Listing,
    counted: &'k Counted,
    values: &'k Values,
}

impl Listed<'_> {
    /// What each stretch of the list is asked under.
    fn under(&self) -> Under<'_> {
        Under {
            corpus: &self.corpus,
            meant: &self.meant,
            order: self.search.order(),
            values: self.values,
        }
    }

    fn outline(&self) -> Outline {
        Outline::of(self.counted, &self.search, self.meant.filters())
    }

    /// The row of the picked item in `outline`, where it lies in the
    /// league shown and in a stretch the outline holds.
    fn pick_row(&self, outline: &Outline) -> Result<Option<usize>, SearchError> {
        let Some(held) = self.picked() else {
            return Ok(None);
        };
        let lies = [Some(held.place().id()), held.place().parent().map(|p| p.id)];
        for (at, items) in outline.items() {
            let holds = |place: &ScopePlace| lies.contains(&Some(place.id.as_str()));
            if items.scope.iter().any(holds)
                && let Some(nth) = outline::nth_of(self.under(), items, &held.id().text())?
            {
                return Ok(Some(at + nth));
            }
        }
        Ok(None)
    }

    /// The picked item, where it lies in the league shown.
    fn picked(&self) -> Option<ItemRef<'_>> {
        self.search
            .pick()
            .and_then(|id| self.corpus.held(id))
            .filter(|held| {
                held.place().realm() == self.league.realm
                    && held.place().league() == Some(self.league.name.as_str())
            })
    }

    /// The row `by` lands on from the pick's, and the id of the item
    /// there; none where the list has no item's row.
    fn moved(&self, by: Move) -> Result<Option<(usize, String)>, SearchError> {
        let outline = self.outline();
        let items = outline.items();
        let last = outline.rows().saturating_sub(1);
        let (target, down) = match by {
            Move::First => (0, true),
            Move::Last => (last, false),
            Move::By(step) => {
                let from = self
                    .pick_row(&outline)?
                    .map_or(-1, |row| i64::try_from(row).unwrap_or(i64::MAX));
                let to = from
                    .saturating_add(step)
                    .clamp(0, i64::try_from(last).unwrap_or(0));
                (usize::try_from(to).unwrap_or(0), step >= 0)
            }
        };
        let after = || {
            let mut runs = items.iter();
            let (at, of) = runs.find(|(at, of)| at + of.count > target)?;
            Some((target.max(*at), at, of))
        };
        let before = || {
            let mut runs = items.iter().rev();
            let (at, of) = runs.find(|(at, _)| *at <= target)?;
            Some((target.min(at + of.count - 1), at, of))
        };
        let Some((row, at, of)) = (match down {
            true => after().or_else(before),
            false => before().or_else(after),
        }) else {
            return Ok(None);
        };
        let found = outline::rows(self.under(), of, row - at, 1)?;
        Ok(found.into_iter().next().map(|item| (row, item.id)))
    }

    /// The list drawn for `wanted`.
    fn drawn(
        &self,
        store: &Store,
        wanted: Wanted,
        reveal: Option<usize>,
        now: i64,
    ) -> Result<Drawn, SearchError> {
        let outline = self.outline();
        let count = wanted.count.min(Wanted::MOST);
        let (from, reveal) = match wanted.at {
            At::Row(row) => match reveal {
                Some(at) if at < row || at >= row.saturating_add(count) => {
                    (at.saturating_sub(count / 2), reveal)
                }
                _ => (row, reveal),
            },
            At::Pick => {
                let reveal = match reveal {
                    Some(row) => Some(row),
                    None => self.pick_row(&outline)?,
                };
                let from = reveal.map_or(0, |row| row.saturating_sub(count / 2));
                (from, reveal)
            }
        };
        let mut drawn = Vec::new();
        for (row, part) in outline.stretches(from, count) {
            match part {
                Stretch::Head(head) => drawn.push(Row::Head {
                    row,
                    depth: head.depth,
                    place: head.place.clone(),
                    name: head.called.name.clone(),
                    beside: head.called.beside.clone(),
                    hint: head.called.hint.clone(),
                    kind: head.kind,
                    count: head.count,
                    open: head.open,
                    counted: counted_says(head),
                    fetched: head.fetched,
                    never_fetched: head.never_fetched,
                    control: head.fetch.map(Into::into),
                }),
                Stretch::Items { of, nth, count } => {
                    let found = outline::rows(self.under(), of, nth, count)?;
                    for (at, mut item) in found.into_iter().enumerate() {
                        item.shown = self.corpus.shown(&item.id, now)?;
                        drawn.push(Row::Item {
                            row: row + at,
                            depth: of.depth,
                            cells: columns::cells(&item, now),
                            id: item.id,
                            rarity: item.rarity,
                        });
                    }
                }
            }
        }
        let picked = self.picked();
        let card = match picked {
            Some(held) => Some(card(held, self.listing, self.copies(store, held)?)),
            None => None,
        };
        Ok(Drawn {
            query: self.meant.text().to_string(),
            items: self.counted.items(),
            says: Vec::new(),
            list: List {
                key: self.key(&outline),
                columns: columns::heads(self.values, &self.search, &self.league.realm),
                rows: outline.rows(),
                drawn,
                reveal,
            },
            pick: picked.map(|held| held.id().to_string()),
            card,
            unlisted: match picked {
                Some(held) if !self.lists(held)? => {
                    Some("This search leaves this item out of its list.".to_string())
                }
                _ => None,
            },
        })
    }

    /// Whether the query's answer holds the item `held`, its place open in
    /// the list or closed.
    fn lists(&self, held: ItemRef<'_>) -> Result<bool, SearchError> {
        if !self.meant.filters() {
            return Ok(true);
        }
        // a place the query left no item in is no spot of the count
        let spot = self.counted.spot(held.place().id());
        let Some(place) = spot.and_then(|spot| spot.place.clone()) else {
            return Ok(false);
        };
        let items = Items {
            scope: vec![place],
            lying: Lying::Anywhere,
            depth: 0,
            count: 0,
        };
        Ok(outline::nth_of(self.under(), &items, &held.id().text())?.is_some())
    }

    /// What a card's button copies of `held`: written of its stored body,
    /// which no corpus keeps, read here at the corpus's own state of the
    /// store. A store that moved since fails as a moving one does.
    fn copies(&self, store: &Store, held: ItemRef<'_>) -> Result<Option<Copies>, SearchError> {
        let read = store
            .read_corpus_item(&held.id().text())
            .map_err(SearchError::Store)?;
        let at = match read.found {
            Ok(at) if read.revision == self.corpus.basis.snapshot => at,
            _ => return Err(moved()),
        };
        let text = acquisition_search::game_text(held.place().realm(), &at.item.body, held.class());
        Ok(text.map(|text| match text {
            Ok(text) => Copies::Text(text),
            Err(why) => Copies::Not(format!("This item cannot be copied: {why}")),
        }))
    }

    /// The list's key (`List::key`): a digest of the basis, the league,
    /// the query, the order, the layout, each head's place and whether it
    /// stands open, and the values the rows carry.
    fn key(&self, outline: &Outline) -> String {
        let mut hasher = DefaultHasher::new();
        serde_json::to_string(&self.corpus.basis)
            .unwrap_or_default()
            .hash(&mut hasher);
        (&self.league.realm, &self.league.name, self.meant.text()).hash(&mut hasher);
        let order = self.search.order();
        (order.sort(), order.desc(), self.search.by() == By::Item).hash(&mut hasher);
        self.values.texts().hash(&mut hasher);
        for segment in outline.segments() {
            if let Segment::Head(head) = segment {
                (&head.place, head.open).hash(&mut hasher);
            }
        }
        format!("{:016x}", hasher.finish())
    }
}

/// The picked item's card: its panel, of the corpus's item as a
/// document (`ItemRef::document`), so no shown item is asked of the
/// corpus; its name, its frame and its art; what its button `copies`; the
/// query it gives; its price and what the trade site shows of it; and
/// where it lies.
fn card(held: ItemRef<'_>, listing: &Listing, copies: Option<Copies>) -> Card {
    let item = held.document();
    Card {
        id: item.facts.id.clone(),
        name: columns::names(&item.name, &item.typeline),
        frame: item.frame.clone(),
        icon: item.icon.clone(),
        copies,
        more: acquisition_search::like(held).map(|like| More {
            label: "Find more like this",
            query: like.query,
            left_out: (like.left_out > 0).then(|| left_out_words(like.left_out)),
        }),
        priced: price_to_a_player(held)
            .into_iter()
            .chain(site_to_a_player(held).map(str::to_string))
            .collect(),
        blocks: acquisition_search::panel::panel(&item),
        lies: lies(held.place(), listing),
    }
}

/// Where an item lies, in words: its tab, where it lies in a page of one,
/// and its place, each as its head in the list says it ([`Listing::called`]),
/// and its cell where it has one.
fn lies(place: PlaceRef<'_>, listing: &Listing) -> String {
    let called = |id: &str, name: Option<&str>| match listing.called(id) {
        Some(called) => called.words(),
        None => name.unwrap_or(id).to_string(),
    };
    let mut words = called(place.id(), place.name());
    if let Some(tab) = place.parent() {
        words = format!("{} / {words}", called(tab.id, tab.name));
    }
    if let Some(cell) = place.cell() {
        words.push_str(&format!(", x {}, y {}", cell.x, cell.y));
    }
    words
}

/// The store at a facts revision: the state the leagues it holds are
/// read in and kept under, the facts half of every basis (C98). A
/// window in no league stands at no corpus, so the revision is the
/// window's one word of the store's state on every ask.
#[derive(Clone, Copy)]
struct Facts<'a> {
    store: &'a Store,
    revision: Revision,
}

impl Source for Facts<'_> {
    type Key = (PathBuf, Revision);

    fn key(&self) -> (PathBuf, Revision) {
        (self.store.path().to_path_buf(), self.revision)
    }
}

impl Facts<'_> {
    /// The leagues the store lists something of, a realm's after another's,
    /// each by its name (`Store::leagues_held`; a realm's characters with
    /// no league are none), then the others the account's league list
    /// names, so one nothing was fetched of can be chosen. Where the store no longer stands at the
    /// revision after the read, it moved between the two and this fails
    /// as a moving store does (`corpus::moved`), so the leagues are never
    /// kept under a revision they were not read at.
    fn leagues(self) -> Result<Vec<Offered>, SearchError> {
        let mut leagues = Vec::new();
        for realm in REALMS {
            for held in self.store.leagues_held(realm).map_err(SearchError::Store)? {
                if let Some(name) = held.league {
                    let characters = usize::try_from(held.characters).unwrap_or_default();
                    let (tabs, oldest) = self.tabs(realm, &name, characters)?;
                    leagues.push(Offered {
                        held: true,
                        holds: holds(tabs, characters),
                        oldest,
                        league: League {
                            realm: realm.to_string(),
                            name,
                        },
                    });
                }
            }
        }
        let listed = self.store.league_list().map_err(SearchError::Store)?;
        let mut listed = listed.map(|list| list.entries).unwrap_or_default();
        listed.retain(|entry| {
            let known = |one: &Offered| entry.holds(&one.league.realm, &one.league.name);
            REALMS.contains(&entry.realm.as_str()) && !leagues.iter().any(known)
        });
        listed.sort_by_key(|entry| std::cmp::Reverse(entry.started_at));
        leagues.extend(listed.into_iter().map(|entry| Offered {
            held: false,
            holds: "nothing downloaded yet".to_string(),
            oldest: None,
            league: League {
                realm: entry.realm,
                name: entry.id,
            },
        }));
        if self.store.revision().map_err(SearchError::Store)? != self.revision {
            return Err(moved());
        }
        Ok(leagues)
    }

    /// The tabs of a league as a player counts them: the store's own count
    /// is of its rows, a folder's and each page's among them. And the
    /// oldest fetch of those tabs and of its `characters`.
    fn tabs(
        self,
        realm: &str,
        league: &str,
        characters: usize,
    ) -> Result<(usize, Option<i64>), SearchError> {
        let rows = self.store.tabs(realm, league).map_err(SearchError::Store)?;
        let among = TabRows::of(&rows);
        let tabs: Vec<_> = rows
            .iter()
            .filter(|row| matches!(among.standing(row), Standing::Tab { .. }))
            .collect();
        let characters = match characters {
            0 => Vec::new(),
            _ => self
                .store
                .characters(Some(realm), Some(league))
                .map_err(SearchError::Store)?,
        };
        let fetched = tabs.iter().filter_map(|row| row.fetched_at);
        let oldest = fetched.chain(characters.iter().filter_map(|row| row.fetched_at));
        Ok((tabs.len(), outline::oldest_of(oldest)))
    }
}

/// How much is listed of a league, in words: each kind there is one of.
fn holds(tabs: usize, characters: usize) -> String {
    let kinds = [
        (tabs, "tab", "tabs"),
        (characters, "character", "characters"),
    ];
    let said = kinds.into_iter().filter(|(count, ..)| *count > 0);
    let said: Vec<String> = said.map(|(n, one, many)| plural(n, one, many)).collect();
    match said.is_empty() {
        true => "no tabs".to_string(),
        false => said.join(", "),
    }
}

/// What a page says before how long ago the oldest fetch of tabs and
/// characters was.
const OLDEST: &str = "oldest download";

/// How old what is held of a league is, as a page draws it.
fn ages(oldest: Oldest) -> Vec<Aged> {
    let aged = |says, at: Option<i64>| at.map(|at| Aged { says, at });
    let pages = "oldest page of a map or unique tab";
    let all = [aged(OLDEST, oldest.whole), aged(pages, oldest.pages)];
    all.into_iter().flatten().collect()
}

/// A league a window offers, and how many tabs and characters the store
/// lists of it, in words.
#[derive(Debug)]
struct Offered {
    /// Whether the store lists anything of it, not its name alone.
    held: bool,
    oldest: Option<i64>,
    league: League,
    holds: String,
}

/// The leagues the store holds ([`Facts::leagues`]) as a window offers
/// them, the one it stands in shown.
fn choices(held: &[Offered], shown: Option<&League>) -> Vec<LeagueChoice> {
    held.iter()
        .map(
            |Offered {
                 league,
                 holds,
                 oldest,
                 ..
             }| LeagueChoice {
                oldest: oldest.map(|at| Aged { says: OLDEST, at }),
                shown: shown == Some(league),
                holds: holds.clone(),
                says: league_named(&league.realm, &league.name),
                realm: league.realm.clone(),
                name: league.name.clone(),
            },
        )
        .collect()
}

/// What a drawn list says of itself (`Drawn::says`), in order, read off
/// the form as drawn (`drawn`, made of the fold the list's query is): for
/// each line that holds a text, and each stat group a person added or a
/// stat of one whose group runs, that the search does not run it, by the
/// label the form draws it under and with what it is told; then what the
/// search left undecided (`undecided`), or, where it decided every item
/// and the list holds none (`items`), that no item matches, but not where
/// nothing of the league is filled yet (`filled`): absent, undecided and
/// not fetched are never one word (C93), and the last is the document's to
/// say (`updated_says`).
fn says(drawn: &[FormGroup], items: usize, filled: bool, undecided: Option<&str>) -> Vec<String> {
    let not_run = |label: &str, told: &Told| {
        let words = told.words.join(" ");
        match words.is_empty() {
            true => format!("{label} is not run, so this list leaves it out."),
            false => format!("{label} is not run, so this list leaves it out: {words}"),
        }
    };
    fn off(told: &Option<Told>) -> Option<&Told> {
        told.as_ref().filter(|told| !told.runs)
    }
    let mut says = Vec::new();
    for group in drawn {
        for line in &group.lines {
            let holds = line
                .inputs
                .iter()
                .any(|input| !input.text.trim().is_empty());
            if let Some(told) = off(&line.told).filter(|_| holds) {
                says.push(not_run(&line.label, told));
            }
        }
        let Some(section) = &group.stats else {
            continue;
        };
        for held in &section.groups {
            // a group not run says it for its stats, whose own words say
            // only that their group is not run
            if let Some(told) = off(&held.told) {
                says.push(not_run(kind_words(section, held.kind), told));
                continue;
            }
            for line in &held.lines {
                if let Some(told) = off(&line.told) {
                    says.push(not_run(&line.label, told));
                }
            }
        }
    }
    match undecided {
        Some(undecided) => says.push(undecided.to_string()),
        None if items == 0 && filled => says.push(NO_MATCH.to_string()),
        None => {}
    }
    says
}

/// The words of what is still to come, a kind at a time in the order a
/// window lists them; none where nothing is.
fn to_come_words(to_come: ToCome) -> Option<String> {
    let kinds = [
        (to_come.tabs, "tab", "tabs"),
        (to_come.pages, "page", "pages"),
        (to_come.characters, "character", "characters"),
    ];
    let said: Vec<String> = kinds
        .into_iter()
        .filter(|(count, ..)| *count > 0)
        .map(|(count, one, many)| plural(count, one, many))
        .collect();
    let (last, before) = said.split_last()?;
    Some(match before {
        [] => last.clone(),
        _ => format!("{} and {last}", before.join(", ")),
    })
}

/// What stands beside a head's name (`Row::Head`'s `counted`).
fn counted_says(head: &Head) -> String {
    if head.never_fetched {
        return "not updated yet".to_string();
    }
    match to_come_words(head.to_come) {
        Some(words) => format!("{} · {words} not updated yet", head.count),
        None => head.count.to_string(),
    }
}

/// How much of a league the store holds ([`Document::updated`]), of its two
/// listings. One never seen is unknown and never said to be empty, so
/// nothing is then said to be all here. The pages of map and unique tabs
/// are told apart, as Update leaves them out, and so are the characters
/// that went before they were ever fetched, which nothing brings. Where GGG shares no stash
/// (`shares_stash`) the characters alone are spoken of.
fn updated_says(realm: &str, arrival: &Arrival) -> String {
    let stash = shares_stash(realm);
    let unseen = match (stash && !arrival.stash_seen, !arrival.characters_seen) {
        (true, true) => Some("tabs and characters"),
        (true, false) => Some("tabs"),
        (false, true) => Some("characters"),
        (false, false) => None,
    };
    let mut said = Vec::new();
    if let Some(unseen) = unseen {
        said.push(format!("the {unseen} are not looked up yet"));
    }
    let not_updated = |to_come: ToCome, of: &str| {
        let one = to_come.tabs + to_come.pages + to_come.characters == 1;
        let are = if one { "is" } else { "are" };
        to_come_words(to_come).map(|words| format!("{words}{of} {are} not updated yet"))
    };
    let whole = ToCome {
        pages: 0,
        ..arrival.to_come
    };
    match not_updated(whole, "") {
        Some(words) => said.push(words),
        None if unseen.is_none() => {
            let all = match (arrival.tabs > 0, arrival.characters > 0) {
                (true, true) => "every tab and character has been updated",
                (true, false) => "every tab has been updated",
                (false, true) => "every character has been updated",
                (false, false) if stash => "there is no tab and no character here",
                (false, false) => "there is no character here",
            };
            said.push(match arrival.gone {
                0 => all.to_string(),
                gone => format!(
                    "{all}, except {} deleted or expired before {} could be",
                    plural(gone, "character", "characters"),
                    if gone == 1 { "it" } else { "they" }
                ),
            });
        }
        None => {}
    }
    let pages = ToCome {
        pages: arrival.to_come.pages,
        ..ToCome::default()
    };
    said.extend(not_updated(pages, " of map and unique tabs"));
    let mut said = said.join("; ");
    // a sentence begins with a capital, or with a count
    if let Some(first) = said.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    said.push('.');
    said
}

/// What a list says of the items its search left undecided, true of a
/// list that holds others and of an empty one: how many, and why in a
/// player's words. Where the reasons are several to a player, one is
/// given as one of them. None where the search decided every item.
pub(crate) fn undecided_says(total: &Total) -> Option<String> {
    let count = total.undecided.count;
    if count == 0 {
        return None;
    }
    let left_out = format!(
        "{} could not be checked against this search, so this list leaves {} out",
        plural(count, "item", "items"),
        if count == 1 { "it" } else { "them" },
    );
    let mut whys = total
        .undecided_reasons
        .iter()
        .map(|why| reason_to_a_player(&why.reason));
    let Some(first) = whys.next() else {
        return Some(format!("{left_out}."));
    };
    Some(
        match total.reasons_left_out == 0 && whys.all(|why| why == first) {
            true => format!("{left_out}: {first}."),
            false => format!("{left_out}. One of the reasons: {first}."),
        },
    )
}

/// What a list that holds no item says, where its search decided every
/// one.
pub const NO_MATCH: &str = "No item matches this search.";

/// The words a stat group of `kind` is drawn by: the kind's words the
/// section offers it under, else the kind as the site spells it.
fn kind_words(section: &StatSection, kind: &'static str) -> &'static str {
    section
        .kinds
        .iter()
        .find(|(offered, _)| *offered == kind)
        .map_or(kind, |(_, words)| *words)
}

/// What a refused search says of its list (`Refused::says`), read off
/// the form as drawn: that it is not run until the input refused can be
/// read, by its line's label and its part, then the refusal's words. A
/// refused input always stands drawn, since a group that holds a text
/// stands open; one that did not would be named as the form.
fn refused_says(drawn: &[FormGroup], refusal: &Refusal) -> String {
    let named = |inputs: &[FormInput], label: &str| {
        let input = inputs.iter().find(|input| input.name == refusal.input)?;
        Some(match input.part {
            Some(part) => format!("{label} {part}"),
            None => label.to_string(),
        })
    };
    let label = drawn.iter().find_map(|group| {
        let lines = |lines: &[FormLine]| {
            lines
                .iter()
                .find_map(|line| named(&line.inputs, &line.label))
        };
        lines(&group.lines).or_else(|| {
            let section = group.stats.as_ref()?;
            section.groups.iter().find_map(|held| {
                named(&held.inputs, kind_words(section, held.kind)).or_else(|| lines(&held.lines))
            })
        })
    });
    format!(
        "This search is not run until {} can be read: {}",
        label.as_deref().unwrap_or("the form"),
        refusal.error.message
    )
}

/// The form, group by group ([`form::groups`]): a group's lines where
/// it stands open (`Search::shows`), each input with its text, each
/// line with what the fold tells of it, or, for a filter with no input,
/// with its row's sentence. After them stands the stat section
/// ([`stat_section`]).
fn form(search: &Search, folded: &Folded) -> Vec<FormGroup> {
    let line = |line: &form::Line| FormLine {
        label: line.label.clone(),
        inputs: line
            .inputs
            .iter()
            .map(|input| FormInput {
                name: input.name.clone(),
                part: input.key.filter(|_| line.inputs.len() > 1),
                control: match input.takes {
                    Takes::Text => Control::Text,
                    Takes::Number => Control::Number,
                    Takes::OneOf(_) => Control::Choice,
                    Takes::Query => Control::Query,
                },
                choices: match &input.takes {
                    Takes::OneOf(choices) => choices
                        .iter()
                        .map(|choice| (choice.value.clone(), choice.label.clone()))
                        .collect(),
                    _ => Vec::new(),
                },
                text: search.texts().get(&input.name).to_string(),
            })
            .collect(),
        told: match &line.asks {
            Asks::Site { says, .. } if line.inputs.is_empty() => Some(Told {
                runs: false,
                words: says.iter().cloned().collect(),
            }),
            _ => folded.told.get(&line.name).cloned(),
        },
        key: None,
        category: None,
    };
    let stats_open = search.shows_stats();
    form::groups()
        .iter()
        .map(|group| {
            let open = search.shows(group);
            FormGroup {
                group: group.id.clone(),
                title: group.title.clone(),
                open,
                lines: match open {
                    true => group.lines.iter().map(line).collect(),
                    false => Vec::new(),
                },
                stats: None,
            }
        })
        .chain([FormGroup {
            group: stats::SECTION.to_string(),
            title: Some(stats::SECTION_TITLE.to_string()),
            open: stats_open,
            lines: Vec::new(),
            stats: stats_open.then(|| stat_section(search, folded)),
        }])
        .collect()
}

/// The stat section of `search` (`crate::stats`): each group with its
/// kind, its own inputs and what its clause says, and each stat of it
/// by the vocabulary's text and group, with its inputs and what its
/// clause says. An input is a part its line's kind takes, a number's
/// box named by the line's key and the part. A finder with no group
/// stands where the search holds no group.
fn stat_section(search: &Search, folded: &Folded) -> StatSection {
    let inputs = |key: stats::Key, parts: &mut dyn Iterator<Item = &'static str>| {
        parts
            .map(|part| {
                let name = stats::input_name(key, part);
                FormInput {
                    text: search.texts().get(&name).to_string(),
                    name,
                    part: Some(part),
                    control: Control::Number,
                    choices: Vec::new(),
                }
            })
            .collect::<Vec<FormInput>>()
    };
    let told = |key: stats::Key| folded.told.get(&key.to_string()).cloned();
    let held = search.stats().groups();
    let ids: Vec<&str> = held
        .iter()
        .flat_map(|group| group.stats())
        .map(|stat| stat.id())
        .collect();
    let mut entries = stats::offered(&ids).into_iter();
    let groups = held
        .iter()
        .map(|group| StatGroup {
            key: group.key().to_string(),
            kind: group.kind(),
            inputs: inputs(group.key(), &mut stats::group_parts(group.kind())),
            told: told(group.key()),
            lines: group
                .stats()
                .iter()
                .map(|stat| {
                    let entry = entries.next().flatten();
                    FormLine {
                        label: entry
                            .as_ref()
                            .map_or_else(|| stat.id().to_string(), stats::label),
                        inputs: inputs(stat.key(), &mut stats::stat_parts(group.kind())),
                        told: told(stat.key()),
                        key: Some(stat.key().to_string()),
                        category: entry.map(|entry| entry.group),
                    }
                })
                .collect(),
        })
        .collect();
    StatSection {
        groups,
        kinds: stats::KINDS.to_vec(),
        finder: held.is_empty(),
    }
}
