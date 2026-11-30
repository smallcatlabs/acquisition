//! The window: what it keeps, and the one function that answers a page.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use acquisition_search::SearchError;
use acquisition_search::answer::{Request, Row as SearchRow, Scope};
use acquisition_search::corpus::{Basis, Corpus, Held, Holder, REALMS, Realm, reread};
use acquisition_search::places::{Kind, Reading};
use acquisition_search::show::Part;
use acquisition_store::{Annotations, Store};

use crate::columns::{self, COLUMNS, Shows};
use crate::document::{
    Body, Card, ColumnHead, Control, Document, Drawn, FormGroup, FormInput, FormLine, LeagueChoice,
    List, Ordered, Row, SearchTab, Section,
};
use crate::form::{self, Asks, Folded, Meant, Takes, Told, fold};
use crate::kept::Kept;
use crate::outline::{self, Counted, Items, Listing, Outline, Segment, Stood, Stretch};
use crate::state::{Act, Ask, At, By, League, Move, Order, Search, State, Wanted};

/// A resident window over one account's store. It holds the three
/// things C206 lets a window keep, and nothing else between asks: the
/// corpus (the search's own holder, checked current before every
/// answer, C98), the league's listing, and the league's places counted
/// under the query on screen. Each of the last two is found only by a
/// key equal to all it was made from ([`Kept`]); rows are never kept.
#[derive(Debug, Default)]
pub struct Window {
    holder: Holder,
    listing: Kept<(Basis, League), Listing>,
    counted: Kept<(Basis, (Basis, League), String), Counted>,
}

impl Window {
    pub fn new() -> Window {
        Window::default()
    }

    /// The document that answers `ask` at `now`, over the account whose
    /// facts and intent are `store` and `intent`, opened read-only by
    /// the program that holds this window. A function of its arguments
    /// and of what the store holds: no clock is read here and no door
    /// opened.
    ///
    /// 1. The state is the one `ask.address` names ([`crate::State::read`]).
    /// 2. Each act is applied in order (below). Every act leaves a
    ///    state, and none is refused.
    /// 3. The document is of the state the acts left
    ///    ([`Document`], [`crate::document::Body`]): with no league,
    ///    `Choose`; with a form that makes no query, `Refused`; else
    ///    `Drawn` at the basis of the corpus the holder finds current,
    ///    every part of it from that one corpus. An ask whose state is
    ///    refused throughout reads no corpus.
    ///
    /// **An act.** `Edit`, `Heading`, `Order`, `By`, `League` and `Pick`
    /// change the search shown or where the window stands, by the
    /// state's own mutators. `Toggle` flips a place of the list as the acts before
    /// it left it: whether it is a folder is the counted places' to say
    /// ([`Counted::spot`]), whether a filter is in hand the fold's
    /// (`Folded::filters`). A place that list does not hold changes
    /// nothing, and with no league or a form that makes no query a
    /// toggle changes nothing, as a move: there is no list for it to
    /// change, and the rows a page still shows are another query's.
    /// `Move` picks the item whose
    /// row the move lands on, over the outline of the state as the acts
    /// before it left it (`Move`'s own doc), and its row is the
    /// document's `reveal`; with no league, a refused form or no item
    /// row, it changes nothing.
    ///
    /// **Drawn.** The corpus is the holder's for the league's realm, the
    /// live items. The listing is kept under that corpus and the league,
    /// the counted places under the corpus, the listing and the query
    /// ([`Kept::of`]). The outline is made of the counted places and the
    /// search shown; `list.rows` is its count and `list.drawn` its rows
    /// wanted, each item stretch asked of the search
    /// (`outline::rows`), at most [`crate::Wanted::MOST`] rows.
    /// Rows wanted at the pick begin half the count above the pick's row
    /// and reveal it. A cell is made from the item as `show` gives it,
    /// by id from the corpus (`Corpus::shown`), or from the row's own
    /// value where its column is computed; the card from the same.
    ///
    /// **A moving store.** Where the store moves while an ask
    /// reads it, the whole answer is made again, as the search reads
    /// again (`corpus::reread`): an answer is a function of its
    /// arguments, and nothing is kept of the read that failed. A store
    /// that fails, or one that moves at every read (`basis_moved`), is
    /// the error.
    pub fn ask(
        &mut self,
        store: &Store,
        intent: &Annotations,
        ask: &Ask,
        now: i64,
    ) -> Result<Document, SearchError> {
        reread(|| self.answer(store, intent, ask, now))
    }

    /// One reading of [`Window::ask`]'s answer.
    fn answer(
        &mut self,
        store: &Store,
        intent: &Annotations,
        ask: &Ask,
        now: i64,
    ) -> Result<Document, SearchError> {
        let Window {
            holder,
            listing,
            counted,
        } = self;
        let mut lists = Lists {
            at: Reading {
                store,
                intent,
                holder,
            },
            listing,
            counted,
        };
        let mut state = State::read(&ask.address);
        let mut reveal = None;
        // a move's row is revealed while no later act changes the state
        for act in &ask.acts {
            let before = (!matches!(act, Act::Move(_))).then(|| state.clone());
            match act {
                Act::Edit { input, text } => state.search_mut().edit(input, text),
                Act::Heading { group } => state.search_mut().heading(group),
                Act::Order { column } => state.search_mut().order_by(column),
                Act::By(by) => state.search_mut().lay_out(*by),
                Act::League(league) => state.stand_in(league),
                Act::Pick { item } => state.search_mut().pick_item(Some(item.clone())),
                Act::Toggle { place } => {
                    if let Some(listed) = lists.listed(&state)?
                        && let Some(spot) = listed.counted.spot(place)
                    {
                        let (folder, filtered) =
                            (spot.kind == Kind::Folder, listed.meant.filters());
                        state.search_mut().toggle(place, folder, filtered);
                    }
                }
                Act::Move(by) => {
                    if let Some(listed) = lists.listed(&state)?
                        && let Some((row, id)) = listed.moved(state.search(), *by)?
                    {
                        state.search_mut().pick_item(Some(id));
                        reveal = Some(row);
                    }
                }
            }
            if before.is_some_and(|before| before != state) {
                reveal = None;
            }
        }
        let folded = fold(state.search().texts());
        let body = match (state.league(), &folded.meant) {
            (None, _) => Body::Choose,
            (Some(_), Err(refusal)) => Body::Refused(refusal.clone()),
            (Some(_), Ok(_)) => match lists.listed(&state)? {
                Some(listed) => Body::Drawn(Box::new(listed.drawn(&state, ask.rows, reveal, now)?)),
                None => Body::Choose,
            },
        };
        Ok(Document {
            address: state.address(),
            leagues: leagues(store, state.league())?,
            searches: state
                .searches()
                .iter()
                .enumerate()
                .map(|(at, search)| SearchTab {
                    name: search.name().to_string(),
                    shown: at == state.shown(),
                })
                .collect(),
            form: form(state.search(), &folded),
            by: state.search().by(),
            columns: heads(state.search().order()),
            body,
        })
    }
}

/// What a window reads a list through: the store's handles and the
/// holder, and the two slots a list's parts are kept in.
struct Lists<'w> {
    at: Reading<'w>,
    listing: &'w mut Kept<(Basis, League), Listing>,
    counted: &'w mut Kept<(Basis, (Basis, League), String), Counted>,
}

impl Lists<'_> {
    /// The list of `state` as it stands: none with no league or a form
    /// that makes no query. The corpus is the holder's for the league's
    /// realm, the listing kept under it and the league, the counted
    /// places under the corpus, the listing and the query.
    fn listed(&mut self, state: &State) -> Result<Option<Listed<'_>>, SearchError> {
        let Some(league) = state.league() else {
            return Ok(None);
        };
        let Ok(meant) = fold(state.search().texts()).meant else {
            return Ok(None);
        };
        let live = Request {
            scope: Scope {
                realm: Some(Realm::One(league.realm.clone())),
                ..Scope::default()
            },
            ..Request::default()
        };
        let corpus = self
            .at
            .holder
            .corpus(&live, self.at.store, self.at.intent)?;
        let stood = Stood {
            at: self.at,
            corpus: &corpus,
        };
        let listing = self.listing.of((stood, league), Listing::read)?;
        let counted = self
            .counted
            .of((corpus.as_ref(), listing, &meant), Counted::of)?;
        Ok(Some(Listed {
            corpus: Arc::clone(&corpus),
            league: league.clone(),
            meant,
            counted,
        }))
    }
}

/// One list: the corpus it stands at, the league, the query and the
/// places counted under it.
struct Listed<'k> {
    corpus: Arc<Corpus>,
    league: League,
    meant: Meant,
    counted: &'k Counted,
}

impl Listed<'_> {
    fn outline(&self, search: &Search) -> Outline {
        Outline::of(self.counted, search, self.meant.filters())
    }

    /// The row of the picked item in `outline`, where it lies in the
    /// league shown and in a stretch the outline holds.
    fn pick_row(&self, search: &Search, outline: &Outline) -> Result<Option<usize>, SearchError> {
        let Some(held) = self.picked(search) else {
            return Ok(None);
        };
        let lies = [
            Some(&held.place.id),
            held.place.parent.as_ref().map(|p| &p.id),
        ];
        for segment in outline.segments() {
            let Segment::Items(items) = segment else {
                continue;
            };
            if !items
                .scope
                .iter()
                .any(|place| lies.contains(&Some(&place.id)))
            {
                continue;
            }
            if let Some(nth) = outline::nth_of(
                &self.corpus,
                &self.meant,
                search.order(),
                items,
                &held.item.facts.id,
            )? {
                return Ok(outline.row_of(items, nth));
            }
        }
        Ok(None)
    }

    /// The picked item, where it lies in the league shown.
    fn picked(&self, search: &Search) -> Option<&Held> {
        search
            .pick()
            .and_then(|id| self.corpus.held(id))
            .filter(|held| {
                held.place.realm == self.league.realm
                    && held.place.league.as_deref() == Some(self.league.name.as_str())
            })
    }

    /// The row `by` lands on from the pick's, and the id of the item
    /// there; none where the list has no item's row.
    fn moved(&self, search: &Search, by: Move) -> Result<Option<(usize, String)>, SearchError> {
        let outline = self.outline(search);
        let ranges: Vec<(std::ops::Range<usize>, &Items)> = item_rows(&outline);
        if ranges.is_empty() {
            return Ok(None);
        }
        let rows = outline.rows();
        let from = self.pick_row(search, &outline)?;
        let (target, down) = match by {
            Move::First => (0, true),
            Move::Last => (rows - 1, false),
            Move::By(step) => {
                let from = from.map_or(-1, |row| i64::try_from(row).unwrap_or(i64::MAX));
                let to = from
                    .saturating_add(step)
                    .clamp(0, i64::try_from(rows - 1).unwrap_or(0));
                (usize::try_from(to).unwrap_or(0), step >= 0)
            }
        };
        let after = || {
            ranges
                .iter()
                .find(|(range, _)| range.end > target)
                .map(|(range, _)| range.start.max(target))
        };
        let before = || {
            ranges
                .iter()
                .rev()
                .find(|(range, _)| range.start <= target)
                .map(|(range, _)| (range.end - 1).min(target))
        };
        let Some(row) = (if down {
            after().or_else(before)
        } else {
            before().or_else(after)
        }) else {
            return Ok(None);
        };
        let Some((range, items)) = ranges.iter().find(|(range, _)| range.contains(&row)) else {
            return Ok(None);
        };
        let nth = row - range.start;
        let found = outline::rows(&self.corpus, &self.meant, search.order(), items, nth, 1)?;
        Ok(found.into_iter().next().map(|item| (row, item.id)))
    }

    /// The list drawn for `wanted` (`Window::ask`'s doc, "Drawn").
    fn drawn(
        &self,
        state: &State,
        wanted: Wanted,
        reveal: Option<usize>,
        now: i64,
    ) -> Result<Drawn, SearchError> {
        let search = state.search();
        let outline = self.outline(search);
        let count = wanted.count.min(Wanted::MOST);
        let (from, reveal) = match wanted.at {
            At::Row(row) => (row, reveal),
            At::Pick => match self.pick_row(search, &outline)? {
                Some(row) => (row.saturating_sub(count / 2), Some(row)),
                None => (0, reveal),
            },
        };
        let mut drawn = Vec::new();
        for (row, part) in outline.stretches(from, count) {
            match part {
                Stretch::Head(head) => drawn.push(Row::Head {
                    row,
                    depth: head.depth,
                    place: head.place.clone(),
                    name: head.name.clone(),
                    kind: head.kind,
                    count: head.count,
                    open: head.open,
                    never_fetched: head.never_fetched,
                }),
                Stretch::Items { of, nth, count } => {
                    let found =
                        outline::rows(&self.corpus, &self.meant, search.order(), of, nth, count)?;
                    for (at, item) in found.into_iter().enumerate() {
                        drawn.push(Row::Item {
                            row: row + at,
                            depth: of.depth,
                            cells: self.cells(&item, now)?,
                            id: item.id,
                            rarity: item.rarity,
                        });
                    }
                }
            }
        }
        let picked = self.picked(search);
        Ok(Drawn {
            basis: self.corpus.basis.clone(),
            query: self.meant.text().to_string(),
            items: self.counted.items(),
            list: List {
                key: self.key(search, &outline),
                rows: outline.rows(),
                drawn,
                reveal,
            },
            pick: picked.map(|held| held.item.facts.id.clone()),
            card: picked
                .map(|held| self.card(held, now))
                .transpose()?
                .flatten(),
        })
    }

    /// The list's key (`List::key`): a digest of the basis, the league,
    /// the query, the order, the layout and each head's place and
    /// whether it stands open.
    fn key(&self, search: &Search, outline: &Outline) -> String {
        let mut hasher = DefaultHasher::new();
        serde_json::to_string(&self.corpus.basis)
            .unwrap_or_default()
            .hash(&mut hasher);
        (&self.league.realm, &self.league.name, self.meant.text()).hash(&mut hasher);
        let order = search.order();
        (order.sort(), order.desc(), search.by() == By::Item).hash(&mut hasher);
        for segment in outline.segments() {
            if let Segment::Head(head) = segment {
                (&head.place, head.open).hash(&mut hasher);
            }
        }
        format!("{:016x}", hasher.finish())
    }

    /// A text for each column of `item`'s row (`columns::Shows`).
    fn cells(&self, item: &SearchRow, now: i64) -> Result<Vec<String>, SearchError> {
        let computed = columns::computed();
        let mut shown = None;
        let mut cells = Vec::with_capacity(COLUMNS.len());
        for column in COLUMNS {
            cells.push(match column.shows {
                Shows::Name => names(&item.name, &item.typeline).join(" "),
                Shows::Displayed(field) => {
                    if shown.is_none() {
                        shown = Some(self.corpus.shown(&item.id, now)?);
                    }
                    shown
                        .as_ref()
                        .and_then(Option::as_ref)
                        .and_then(|shown| shown.number_fields.get(field))
                        .and_then(serde_json::Value::as_f64)
                        .map(number)
                        .unwrap_or_default()
                }
                Shows::Computed(value) => computed
                    .iter()
                    .position(|v| *v == value)
                    .and_then(|at| item.values.get(at))
                    .and_then(|valued| valued.value.as_ref())
                    .and_then(serde_json::Value::as_f64)
                    .map(number)
                    .unwrap_or_default(),
                Shows::Mark(flag) => match self
                    .corpus
                    .held(&item.id)
                    .is_some_and(|held| held.item.flags.iter().any(|f| f == flag))
                {
                    true => MARK.to_string(),
                    false => String::new(),
                },
            });
        }
        Ok(cells)
    }

    /// The picked item's card: its sections, none empty, and where it
    /// lies (`Card`).
    fn card(&self, held: &Held, now: i64) -> Result<Option<Card>, SearchError> {
        let Some(shown) = self.corpus.shown(&held.item.facts.id, now)? else {
            return Ok(None);
        };
        let displays = shown.displays();
        let joined = |parts: Vec<Part>| parts.into_iter().map(|p| p.text).collect::<String>();
        let mut sections = Vec::new();
        let mut section = |kind: &str, line: String| {
            if line.is_empty() {
                return;
            }
            match sections.last_mut() {
                Some(Section { kind: last, lines }) if last == kind => lines.push(line),
                _ => sections.push(Section {
                    kind: kind.to_string(),
                    lines: vec![line],
                }),
            }
        };
        for at in 0..shown.item.properties.len() {
            section("property", joined(displays.property_row(at)));
        }
        section("item_level", joined(displays.item_level_row()));
        section("requirement", joined(displays.requires_row()));
        for line in &shown.lines {
            section(&line.line.source, line.line.text.clone());
        }
        let item = &shown.item;
        if let Some(note) = &item.note {
            section("note", note.clone());
        }
        Ok(Some(Card {
            id: item.facts.id.clone(),
            name: names(&item.name, &item.typeline),
            rarity: item.rarity.clone(),
            icon: item.icon.clone(),
            sections,
            lies: lies(&held.place),
        }))
    }
}

/// An item's name and its type line, each where it has one: a name
/// cell joins them, a card lists them.
fn names(name: &Option<String>, typeline: &Option<String>) -> Vec<String> {
    [name, typeline]
        .into_iter()
        .flatten()
        .filter(|word| !word.is_empty())
        .cloned()
        .collect()
}

/// The mark a cell of a column of marks shows where the flag stands.
const MARK: &str = "\u{2713}";

/// A number as a cell shows it: whole as its digits, else to one
/// decimal.
fn number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{n:.0}")
    } else {
        format!("{n:.1}")
    }
}

/// Where an item lies, in words: its place's name with its tab's, and
/// its cell where it has one.
fn lies(place: &acquisition_search::corpus::Place) -> String {
    let name = place.name.clone().unwrap_or_else(|| place.id.clone());
    let mut words = match &place.parent {
        Some(tab) => format!("{} / {name}", tab.name.as_deref().unwrap_or(&tab.id)),
        None => name,
    };
    if let Some(cell) = &place.cell {
        words.push_str(&format!(", x {}, y {}", cell.x, cell.y));
    }
    words
}

/// Each run of item rows of `outline`, with the stretch it is of.
fn item_rows(outline: &Outline) -> Vec<(std::ops::Range<usize>, &Items)> {
    let mut at = 0;
    let mut runs = Vec::new();
    for segment in outline.segments() {
        if let Segment::Items(items) = segment {
            runs.push((at..at + items.count, items));
        }
        at += segment.rows();
    }
    runs
}

/// The leagues the store lists, a realm's after another's, each by its
/// name (`Store::leagues_held`), the one the window stands in shown.
fn leagues(store: &Store, shown: Option<&League>) -> Result<Vec<LeagueChoice>, SearchError> {
    let mut leagues = Vec::new();
    for realm in REALMS {
        for held in store.leagues_held(realm).map_err(SearchError::Store)? {
            let Some(name) = held.league else {
                continue;
            };
            leagues.push(LeagueChoice {
                shown: shown.is_some_and(|l| l.realm == realm && l.name == name),
                realm: realm.to_string(),
                name,
            });
        }
    }
    Ok(leagues)
}

/// The form, group by group ([`form::groups`]): a group's lines where
/// it stands open (`Search::shows`), each input with its text, each
/// line with what the fold tells of it, or, for a filter with no input,
/// with its row's sentence.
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
    };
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
            }
        })
        .collect()
}

/// The columns' heads, the one the list is ordered by saying how.
fn heads(order: Order) -> Vec<ColumnHead> {
    COLUMNS
        .iter()
        .map(|column| ColumnHead {
            name: column.name,
            head: column.head,
            orders: column.orders().is_some(),
            ordered: (order.column() == Some(column)).then_some(if order.desc() {
                Ordered::Desc
            } else {
                Ordered::Asc
            }),
        })
        .collect()
}
