//! A league's tabs as `tabs` gives them on both surfaces (C115, C53):
//! counted first — how many, how many fetched and never, how many items,
//! and the same by tab type — then the tabs listed under the read
//! economy's one rule (C53): the ten with the most items, more where
//! `limit` names more, every one under `expand`, and the rest counted.
//!
//! # As built
//!
//! One maker for both surfaces: `acq tabs` prints its text from this
//! document and `--json` prints it, and the MCP's `tabs` returns it, so
//! the JSON never lists whole where the text counts first. The rows are
//! the store's own (`TabRow`), whole, and the number listed is the store's
//! (`acquisition_store::bound::LISTED`).
//!
//! The counter by type ([`by_type`]) is the store's, beside the coverage
//! it counts for (C162), and a search's scope names the never fetched by
//! it too, so the two say one thing (C118).
//!
//! A [`Selection`] narrows `rows`, so a reader learns which tabs a refresh
//! should read; the counts stay the league's, so the selection is seen
//! against the whole. The same listing rule cuts it (a never-fetched tab
//! has no items, so the ten are by id). Its filter is the store's one
//! ([`TabFilter`]), which a refresh request reads too, so what `selected`
//! counts under a filter is what a refresh under it selects (C241).

use std::collections::BTreeSet;

use acquisition_store::TabRow;
use acquisition_store::age::Age;
use acquisition_store::bound::bounded;
use acquisition_store::coverage::{FetchSpan, TabType, by_type};
use acquisition_store::filter::TabFilter;
use serde::Serialize;

/// A league's tabs, counted and then listed.
#[derive(Debug, Clone, Serialize)]
pub struct Tabs {
    pub realm: String,
    pub league: String,
    /// The league's counts, the places document's too (`places.rs`).
    #[serde(flatten)]
    pub counts: TabCounts,
    /// The selection `rows` is cut from, where one was asked, and how
    /// many tabs it holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<Selection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<usize>,
    /// Where the selection has a filter word: the pages on record of the
    /// map and unique tabs its filter chooses, those its age takes, a page
    /// judged apart from its tab. They are counted here alone, no part of
    /// `selected` and never in `rows`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected_pages: Option<usize>,
    /// Which of the selected tabs `rows` holds: `all`, in the listing's
    /// order, or `most_items`, those with the most items, as many as the
    /// request's `limit` or ten.
    pub listed: &'static str,
    pub rows: Vec<TabRow>,
    /// Tabs not in `rows`.
    pub left_out: usize,
    /// What lists them all: the request's `expand` (its `limit` lists
    /// more).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
}

/// A league's tabs counted: how many, how many fetched and never, its
/// folders and items, how old its facts are, and the same by tab type.
/// One counter for `tabs` and the places document (`places.rs`), so the
/// two say one thing.
#[derive(Debug, Clone, Serialize)]
pub struct TabCounts {
    /// Every live tab the league's listing names, its substashes among
    /// them.
    pub tabs: usize,
    pub fetched: usize,
    /// Never fetched, folders apart: a folder holds tabs and no items,
    /// and is never fetched.
    pub never_fetched: usize,
    pub folders: usize,
    /// The live items in the league's tabs.
    pub items: i64,
    /// How old the league's tab facts are (C162, the store's one
    /// derivation): the oldest and newest fetch of its tabs with their
    /// locations, and when its stash listing was seen, each age in words
    /// at the answer's time, under the keys a search's scope names them
    /// by. Filled where the store is read ([`Tabs::read`],
    /// [`crate::places::HeldPlaces::read`]); none on a document made from
    /// rows alone.
    #[serde(flatten)]
    pub span: FetchSpan,
    /// The same counts by GGG's tab type, the most items first.
    pub by_type: Vec<TabType>,
}

impl TabCounts {
    /// The league's rows counted, with no facts block.
    pub fn of(rows: &[TabRow]) -> TabCounts {
        let folders = rows
            .iter()
            .filter(|t| acquisition_store::is_folder_type(&t.r#type))
            .count();
        let fetched = rows.iter().filter(|t| t.fetched_at.is_some()).count();
        let tabs = rows.len();
        TabCounts {
            tabs,
            fetched,
            never_fetched: tabs.saturating_sub(fetched + folders),
            folders,
            items: rows.iter().map(|t| t.item_count).sum(),
            span: FetchSpan::default(),
            by_type: by_type(
                rows.iter()
                    .map(|t| (t.r#type.as_str(), t.fetched_at.is_some(), t.item_count)),
            ),
        }
    }
}

/// Which of a league's tabs `rows` may hold: those a filter chooses, of
/// an age, or both; empty, every tab. A filter with a word chooses tabs
/// alone, no folder, no page and no row whose parent is off the record
/// ([`TabFilter::choose`]); an age alone keeps every row of that age but a
/// folder, which is never fetched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    pub filter: TabFilter,
    pub age: Option<Age>,
}

/// The filter's words and the age's two, as the request gives them, each
/// absent where it is not given.
impl Serialize for Selection {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        crate::chosen::Chosen::new(&self.filter, self.age).serialize(s)
    }
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        self.filter.is_empty() && self.age.is_none()
    }

    /// The rows it keeps of a league's rows whole, in their order, and how
    /// many pages its filter chooses beside them, where it has a word.
    fn keep(&self, rows: Vec<TabRow>, now: i64) -> (Vec<TabRow>, Option<usize>) {
        let of_age = |tab: &TabRow| self.age.is_none_or(|age| age.takes(tab.fetched_at, now));
        if self.filter.is_empty() {
            let kept = |tab: &TabRow| {
                self.age.is_none()
                    || (of_age(tab) && !acquisition_store::is_folder_type(&tab.r#type))
            };
            return (rows.into_iter().filter(kept).collect(), None);
        }
        let chosen = self.filter.choose(&rows);
        let pages = chosen.pages.iter().filter(|page| of_age(page)).count();
        let tabs: BTreeSet<String> = chosen
            .tabs
            .iter()
            .filter(|tab| of_age(tab))
            .map(|tab| tab.id.clone())
            .collect();
        let kept = rows.into_iter().filter(|tab| tabs.contains(&tab.id));
        (kept.collect(), Some(pages))
    }

    /// The selection in words, for a line of text: `never-fetched
    /// UniqueStash tabs`.
    pub fn words(&self) -> String {
        crate::chosen::tabs_said(&self.filter, self.age)
    }
}

impl Tabs {
    /// The league's tabs, as the store lists them, counted and listed
    /// under the one rule (C53), each listed row's fetch said as an age at
    /// `now`, the answer's time: the selection's rows whole, in the
    /// listing's order, where `expand` is asked or where they fit the
    /// bound (`limit`, else ten); else those with the most items, as many
    /// as the bound, the rest counted.
    pub fn of(
        realm: &str,
        league: &str,
        rows: Vec<TabRow>,
        select: &Selection,
        limit: Option<usize>,
        expand: bool,
        now: i64,
    ) -> Tabs {
        let counts = TabCounts::of(&rows);
        let (rows, selected_pages) = select.keep(rows, now);
        let selected = rows.len();
        // the most items first, then by id, cut by the one bound; where
        // nothing is cut, the listing's own order
        let mut most: Vec<(usize, TabRow)> = rows.into_iter().enumerate().collect();
        most.sort_by(|(_, a), (_, b)| {
            b.item_count
                .cmp(&a.item_count)
                .then_with(|| a.id.cmp(&b.id))
        });
        let (mut kept, left_out) = bounded(most, limit, expand);
        let whole = left_out == 0;
        if whole {
            kept.sort_by_key(|(at, _)| *at);
        }
        let rows: Vec<TabRow> = kept.into_iter().map(|(_, row)| row.aged(now)).collect();
        Tabs {
            realm: realm.to_string(),
            league: league.to_string(),
            counts,
            selection: (!select.is_empty()).then(|| select.clone()),
            selected: (!select.is_empty()).then_some(selected),
            selected_pages,
            listed: if whole { "all" } else { "most_items" },
            rows,
            left_out,
            left_out_needs: (left_out > 0).then_some("expand"),
        }
    }

    /// [`Tabs::of`] the league's tabs as `store` holds them, with the
    /// facts block over them, and what the store holds of each of
    /// the realm's leagues, for the wrapper beside it (`leagues_held`),
    /// all from one read snapshot (`Store::tabs_document`): the one read
    /// `acq tabs` and the MCP's `tabs` make, and the places document
    /// (`places.rs`) makes the same.
    pub fn read(
        store: &acquisition_store::Store,
        realm: &str,
        league: &str,
        select: &Selection,
        limit: Option<usize>,
        expand: bool,
        now: i64,
    ) -> anyhow::Result<(Tabs, Vec<acquisition_store::LeagueHeld>)> {
        // the rows, their facts and the holdings from one read snapshot
        let (rows, coverage, held) = store.tabs_document(realm, league, now)?;
        let mut tabs = Tabs::of(realm, league, rows, select, limit, expand, now);
        tabs.counts.span = coverage.span;
        Ok((tabs, held))
    }
}
