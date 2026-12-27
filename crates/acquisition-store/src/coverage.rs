//! C162 — coverage and age are one derivation over a set of places, held
//! once here: given places with their observations (each location's
//! kind, type, league and fetch, the item count at each, the listing
//! bases), how many were fetched and never, the never fetched by type and
//! by league, the oldest and newest fetch with their locations, and when
//! the lists were seen, aged at the answer's time by one method
//! ([`FetchSpan::aged`]). The fetch and list part is any set's
//! ([`FetchSpan`]), computed by [`span`] over the places and listing bases
//! a caller names: [`of`] folds a scope's through it, and an answer its
//! subject's.
//!
//! It lives in the store because every maker links it (C1). It reads no
//! body (C108) and holds no policy (C39): a caller passes the places it
//! answers about, and what membership adds to the result is the caller's.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::age;
use crate::corpus::{ListingSeen, LocationRow, RealmScope};
use crate::filter::{Standing, TabRows};

/// A location the scope names by its fetch: `stash` or `character`, its
/// id, its name as GGG gives it (none where it gives no text), its realm
/// and its league: a location is named with its realm as a row's place
/// is, so a poe2 character is never read as pc's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchedLocation {
    pub kind: String,
    pub id: String,
    pub name: Option<String>,
    pub realm: String,
    pub league: Option<String>,
}

impl FetchedLocation {
    fn of(l: &LocationRow) -> FetchedLocation {
        FetchedLocation {
            kind: l.kind.clone(),
            id: l.id.clone(),
            name: location_name(&l.name),
            realm: l.realm.clone(),
            league: l.league.clone(),
        }
    }
}

/// The mark GGG ends a remove-only tab's name with, a substash's too
/// (N47).
pub const REMOVE_ONLY: &str = "(Remove-only)";

/// A location's name as every answer names it, or none where GGG's holds
/// no text but the mark it adds to a remove-only tab's: a unique tab's
/// page comes with an empty name, or with the mark alone, and is shown by
/// its id (C53: every nothing says which nothing). The one rule, read by
/// the scope's span here and by a search row's place, so one tab has one
/// name on every line; whether a tab is remove-only is
/// read from the raw name, never from this (C117).
pub fn location_name(name: &str) -> Option<String> {
    let text = name.trim();
    let text = text.strip_suffix(REMOVE_ONLY).unwrap_or(text).trim();
    (!text.is_empty()).then(|| name.to_string())
}

/// What the scope block says was searched (C96).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    /// The live items in scope.
    pub items: usize,
    /// Under membership `all` and `removed`, the removed items: each is
    /// a row marked with when it left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed: Option<usize>,
    /// Every realm the store holds, whatever the scope.
    pub realms_held: Vec<String>,
    pub leagues: Vec<String>,
    /// Locations that hold items and have been fetched.
    pub fetched: usize,
    /// Locations a listing names and no fetch has filled, folders apart.
    pub never_fetched: usize,
    /// The types that have a location never fetched, the most never
    /// fetched first, each counted as `tabs` counts a type: its
    /// locations, how many were fetched and how many never were, and the
    /// live items at every location of the type, fetched or not (C118). A tab's
    /// type is GGG's, verbatim, as `tabs` gives it; a character's is
    /// `character`. Over the set of places the coverage is of: a
    /// search's realm in every league, or the places a search's scope
    /// names (C204), never narrowed by the query, since what a
    /// never-fetched location holds is unknown: the words are C146's.
    pub never_fetched_by_type: Vec<TabType>,
    /// The leagues holding a tab never fetched, the most first, each with
    /// what `acq tabs --never-fetched` says of it: so the league a `tabs`
    /// pointer names, how many tabs its list holds and how many other
    /// leagues there are follow from the answer (C118).
    pub never_fetched_leagues: Vec<LeagueNever>,
    pub folders: usize,
    /// The fetch and list ages of the scope's locations, flattened at
    /// their place in the scope's JSON.
    #[serde(flatten)]
    pub span: FetchSpan,
}

/// The part of a coverage any set of places with their observations has:
/// the oldest and newest fetch of its fetched places, each with its
/// location, and when the lists that name it were seen ([`span`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchSpan {
    /// The earliest and the latest of the fetched locations' last
    /// fetches, each one location's; a row's place carries its own.
    pub oldest_fetch: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oldest_fetch_age: Option<String>,
    /// The location whose last fetch is `oldest_fetch`, the first in the
    /// store's order on a tie.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oldest_fetch_location: Option<FetchedLocation>,
    pub newest_fetch: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newest_fetch_age: Option<String>,
    /// The location whose last fetch is `newest_fetch`, as for the oldest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub newest_fetch_location: Option<FetchedLocation>,
    /// When the oldest of the location lists the scope reads was last
    /// seen: under a scope that names places (C204), the lists that name
    /// them; else under a query that fixes one league a list names, that
    /// league's tab list and the realm's character list; otherwise every
    /// list of the realm.
    pub list_seen: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_seen_age: Option<String>,
}

impl FetchSpan {
    /// C53: the span's ages said at `now`, the answer's time — the oldest
    /// and newest fetch where there are fetches, and when the lists were
    /// seen, `never` where none was.
    pub fn aged(&mut self, now: i64) {
        self.oldest_fetch_age = self.oldest_fetch.map(|at| age::ago(now, Some(at)));
        self.newest_fetch_age = self.newest_fetch.map(|at| age::ago(now, Some(at)));
        self.list_seen_age = Some(age::ago(now, self.list_seen));
    }
}

/// One tab type's counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabType {
    #[serde(rename = "type")]
    pub kind: String,
    /// Every location of the type.
    pub tabs: usize,
    /// How many of them were fetched.
    pub fetched: usize,
    /// How many of them were never fetched, `tabs` less `fetched`.
    pub never: usize,
    /// The live items at every location of the type, fetched or not.
    pub items: i64,
}

/// One league's never-fetched tabs, and its never-fetched pages of map and
/// unique tabs apart, as the filter of tabs reads which is which
/// ([`TabRows::standing`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueNever {
    pub league: String,
    pub tabs: usize,
    pub pages: usize,
}

/// `locations`' leagues with a never-fetched tab, the most first and by
/// name on a tie. A league whose never fetched are all pages is none, and
/// a retired tab is no list's.
fn never_fetched_leagues(locations: &[(&LocationRow, i64)]) -> Vec<LeagueNever> {
    // a tab's id is its realm and league's alone
    let mut by_place: BTreeMap<(&str, &str), Vec<&LocationRow>> = BTreeMap::new();
    for (l, _) in locations.iter().filter(|(l, _)| l.kind == "stash") {
        if let Some(league) = l.league.as_deref() {
            by_place.entry((league, &l.realm)).or_default().push(l);
        }
    }
    let mut leagues: Vec<LeagueNever> = Vec::new();
    for ((league, _), rows) in by_place {
        let never = |l: &&&LocationRow| l.fetched_at.is_none() && l.removed_at.is_none();
        let mut never = rows.iter().filter(never).peekable();
        if never.peek().is_none() {
            continue;
        }
        let among = TabRows::of(&rows);
        let (mut tabs, mut pages) = (0, 0);
        for row in never {
            match among.standing(row) {
                Standing::Tab { .. } => tabs += 1,
                Standing::Page { .. } => pages += 1,
                Standing::Folder | Standing::Orphan => {}
            }
        }
        match leagues.last_mut().filter(|last| last.league == league) {
            Some(last) => {
                last.tabs += tabs;
                last.pages += pages;
            }
            None => leagues.push(LeagueNever {
                league: league.to_string(),
                tabs,
                pages,
            }),
        }
    }
    leagues.retain(|l| l.tabs > 0);
    // the map gave them by name, which the stable sort keeps on a tie
    leagues.sort_by_key(|l| Reverse(l.tabs));
    leagues
}

pub fn is_folder(location: &LocationRow) -> bool {
    location
        .tab_type
        .as_deref()
        .is_some_and(crate::is_folder_type)
}

/// The coverage of a set of places over `realm`: `locations` each paired
/// with the live items at it, in the store's order (the oldest and the
/// newest fetch are the first in that order on a tie), the listing bases
/// `listings`, the realms the store holds and the live item total, both
/// passed through as given. `removed` is none and `leagues` the
/// locations'; what membership makes of either is the caller's.
pub fn of(
    realm: RealmScope<'_>,
    locations: &[(&LocationRow, i64)],
    listings: &[ListingSeen],
    realms_held: &[String],
    items: usize,
) -> Coverage {
    let holds_items: Vec<(&LocationRow, i64)> = locations
        .iter()
        .copied()
        .filter(|(l, _)| !is_folder(l))
        .collect();
    let fetches = || holds_items.iter().filter_map(|(l, _)| l.fetched_at);
    let mut never_fetched_by_type = by_type(holds_items.iter().map(|(l, here)| {
        let kind = match l.kind.as_str() {
            "character" => "character",
            _ => l.tab_type.as_deref().unwrap_or_default(),
        };
        (kind, l.fetched_at.is_some(), *here)
    }));
    never_fetched_by_type.retain(|t| t.never > 0);
    never_fetched_by_type.sort_by(|a, b| b.never.cmp(&a.never).then_with(|| a.kind.cmp(&b.kind)));
    let mut leagues: Vec<&str> = locations
        .iter()
        .filter_map(|(l, _)| l.league.as_deref())
        .collect();
    leagues.sort_unstable();
    leagues.dedup();
    Coverage {
        items,
        removed: None,
        realms_held: realms_held.to_vec(),
        leagues: leagues.into_iter().map(str::to_string).collect(),
        fetched: fetches().count(),
        never_fetched: holds_items.len() - fetches().count(),
        never_fetched_by_type,
        never_fetched_leagues: never_fetched_leagues(locations),
        folders: locations.len() - holds_items.len(),
        span: span_of(
            &holds_items
                .iter()
                .filter_map(|(l, _)| Some((l.fetched_at?, *l)))
                .collect::<Vec<_>>(),
            &listings
                .iter()
                .filter(|l| match realm {
                    RealmScope::One(only) => l.realm == only,
                    RealmScope::All => true,
                })
                .cloned()
                .collect::<Vec<_>>(),
            |l| FetchedLocation::of(l),
        ),
    }
}

/// The fetch span of a set of places: `fetched` its fetched places, each
/// with its last fetch, in the caller's order (the oldest and the newest
/// are the first in that order on a tie), and `listings` the listing
/// bases that name the set, which the caller chooses (C162: a set's
/// observations are its caller's to name); `list_seen` is the oldest of
/// them. Unaged: [`FetchSpan::aged`] says it at the answer's time.
pub fn span(fetched: &[(i64, FetchedLocation)], listings: &[ListingSeen]) -> FetchSpan {
    span_of(fetched, listings, FetchedLocation::clone)
}

/// [`span`] of places each said as `L`, of which only the oldest and the
/// newest are made a [`FetchedLocation`], by `located`: a set of many
/// places makes two.
pub fn span_of<L>(
    fetched: &[(i64, L)],
    listings: &[ListingSeen],
    located: impl Fn(&L) -> FetchedLocation,
) -> FetchSpan {
    // the first on a tie, both ways: `min_by_key` keeps the first,
    // `max_by_key` the last, so the newest reads the reversed order
    let oldest = fetched.iter().min_by_key(|(at, _)| *at);
    let newest = fetched.iter().rev().max_by_key(|(at, _)| *at);
    FetchSpan {
        oldest_fetch: oldest.map(|(at, _)| *at),
        oldest_fetch_age: None,
        oldest_fetch_location: oldest.map(|(_, l)| located(l)),
        newest_fetch: newest.map(|(at, _)| *at),
        newest_fetch_age: None,
        newest_fetch_location: newest.map(|(_, l)| located(l)),
        list_seen: listings.iter().map(|l| l.fetched_at).min(),
        list_seen_age: None,
    }
}

/// The counts by type, the most items first, of locations each given as
/// its type, whether it was fetched, and its items: the one counter of
/// `tabs` and of a search's scope, which names the never fetched by the
/// same types (C118).
pub fn by_type<'a>(locations: impl IntoIterator<Item = (&'a str, bool, i64)>) -> Vec<TabType> {
    let mut by_type: BTreeMap<&str, TabType> = BTreeMap::new();
    for (kind, fetched, items) in locations {
        let counted = by_type.entry(kind).or_default();
        counted.tabs += 1;
        counted.fetched += usize::from(fetched);
        counted.never += usize::from(!fetched);
        counted.items += items;
    }
    // by type from the map, which the stable sort keeps on a tie
    let mut by_type: Vec<TabType> = by_type
        .into_iter()
        .map(|(kind, counted)| TabType {
            kind: kind.to_string(),
            ..counted
        })
        .collect();
    by_type.sort_by_key(|t| Reverse(t.items));
    by_type
}

#[cfg(test)]
#[path = "../unit/tests/coverage.rs"]
mod tests;
