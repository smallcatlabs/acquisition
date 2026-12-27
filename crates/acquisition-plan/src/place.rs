//! The place a request is answered in where it leaves the realm or the
//! league unnamed: one resolver (C46, shared semantics) and its refusal.
//!
//! C235, the unnamed place: a place is a realm and a league together.
//! What is named is read as named; what is unnamed is the only one of the
//! request's candidates, else the request is refused with them (`find`).
//! C236, a request's places: the candidates are the places the store
//! holds a live tab, listed or fetched, or a fetched character in
//! (`Store::places_held`), whatever the verb: a read, a job sent by hand
//! and a refresh (`held`). An offer names a place that was read, or
//! none; what no offer can fill, the refusal's words ask for.
//!
//! - A league named alone is read in the one candidate that has it; where
//!   none does, in their only realm, or refused with each realm.
//! - A request that takes no league resolves over the candidates' distinct
//!   realms, each once.
//! - The targets a request names narrow the places together, to those the
//!   facts hold every known one in, a candidate or not, and narrow nothing
//!   where no place does, so naming a target never refuses a request that
//!   would have run without it.
//!
//! A read of a league's stash tabs in a realm GGG serves no stash for is
//! refused whether or not its league is named, with the characters of each
//! place it could mean, since the items there are on them (`no_tabs`).
//!
//! A character the listing gave no league is in no place of its own
//! (C61) and holds its realm; named, it is held in each league its realm
//! holds, since each league's report carries it. A character listed and
//! never fetched makes its league no candidate, and is a target all the
//! same.

use acquisition_protocol::realm::{Family, Realm};
use acquisition_store::{Selector, Store};
use anyhow::{Context as _, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::price::PriceTarget;
use crate::pricing::{Refused, RefusedKind, held_places};
use crate::{Chosen, RefreshRequest};

/// One place, with what holds it: its live tabs on disk, and its live
/// characters whose fetch stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub realm: Realm,
    /// None for a whole realm (a request that takes no league), and for a
    /// realm's characters with no league.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    pub tabs: i64,
    pub characters: i64,
}

impl Place {
    /// A place nothing is counted of yet.
    pub fn at(realm: Realm, league: Option<&str>) -> Place {
        Place {
            realm,
            league: league.map(str::to_string),
            tabs: 0,
            characters: 0,
        }
    }

    fn same(&self, other: &Place) -> bool {
        (self.realm, &self.league) == (other.realm, &other.league)
    }

    /// `pc Standard`, or `pc` for a whole realm.
    pub fn said(&self) -> String {
        match &self.league {
            Some(league) => format!("{} {league}", self.realm),
            None => self.realm.to_string(),
        }
    }

    /// What holds it, in words: `3 tabs, 1 fetched character`; empty where
    /// nothing does.
    pub fn holds(&self) -> String {
        let count = |n: i64, one: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {one}s")),
        };
        [
            count(self.tabs, "tab"),
            count(self.characters, "fetched character"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// `places`, those of one realm and league once, in the order each first
/// stands.
fn distinct(places: impl IntoIterator<Item = Place>) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for place in places {
        if !out.iter().any(|p| p.same(&place)) {
            out.push(place);
        }
    }
    out
}

/// The one list every request is settled over (C236): the places the store
/// holds a live tab or a fetched character in, of the realms `takes`
/// picks, in realm and league order.
fn held_in(store: &Store, takes: impl Fn(Realm) -> bool) -> Result<Vec<Place>> {
    let mut held = Vec::new();
    for realm in Realm::ALL.into_iter().filter(|r| takes(*r)) {
        let places = store
            .places_held(realm.as_str())
            .context("reading the places the facts hold")?;
        held.extend(places.into_iter().map(|row| Place {
            realm,
            league: row.league,
            tabs: row.tabs,
            characters: row.fetched_characters,
        }));
    }
    Ok(held)
}

/// [`held_in`] over the realms `family`'s endpoints take: a request's
/// candidates.
pub(crate) fn held(store: &Store, family: Family) -> Result<Vec<Place>> {
    held_in(store, |realm| family.accepts(realm))
}

/// `place`, or a whole realm, with what `list` holds there.
pub(crate) fn counted(list: &[Place], place: Place) -> Place {
    let there = list
        .iter()
        .filter(|p| p.realm == place.realm && (place.league.is_none() || p.league == place.league));
    there.fold(Place::at(place.realm, place.league.as_deref()), |sum, p| {
        Place {
            tabs: sum.tabs + p.tabs,
            characters: sum.characters + p.characters,
            ..sum
        }
    })
}

/// What resolving found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Found {
    /// The one place that fits, or the one named whole.
    One(Place),
    /// Those that fit, two or more. `narrowed`: they are the places the
    /// facts hold what the request names in. `unheld`: the league named is
    /// in none of the places they were chosen from, and the realms are the
    /// choice.
    Several {
        places: Vec<Place>,
        narrowed: bool,
        unheld: bool,
    },
    /// None: no candidate, or none that agrees with what is named.
    Nothing,
}

/// C235 and C236, whole but for their words: each of `targets` is the
/// places the facts hold one thing the request names in, empty for one
/// they do not know. A request that takes no league leaves `league` none.
pub(crate) fn find(
    realm: Option<Realm>,
    league: Option<&str>,
    takes_a_league: bool,
    list: &[Place],
    targets: &[Vec<Place>],
) -> Found {
    if let (Some(realm), true) = (realm, league.is_some() || !takes_a_league) {
        return Found::One(Place::at(realm, league));
    }
    let agrees = |p: &&Place| {
        realm.is_none_or(|r| r == p.realm) && league.is_none_or(|l| p.league.as_deref() == Some(l))
    };
    // in none of them, the league stands as named and its realm is resolved
    let unheld = league.is_some() && !list.iter().any(|p| agrees(&p));
    // the places of a list that agree, as the request could name them
    let fitting = |places: &[Place]| -> Vec<Place> {
        match (takes_a_league, unheld) {
            (false, _) => distinct(places.iter().map(|p| Place::at(p.realm, None))),
            (true, true) => distinct(places.iter().map(|p| Place::at(p.realm, league))),
            (true, false) => distinct(
                places
                    .iter()
                    .filter(|p| p.league.is_some())
                    .filter(agrees)
                    .cloned(),
            ),
        }
    };
    let mut known = targets.iter().filter(|t| !t.is_empty()).map(|t| fitting(t));
    let together = known.next().map(|first| {
        known.fold(first, |left, next| {
            left.into_iter()
                .filter(|p| next.iter().any(|n| n.same(p)))
                .collect()
        })
    });
    let (places, narrowed) = match together {
        Some(places) if !places.is_empty() => (places, true),
        _ => (fitting(list), false),
    };
    match places.as_slice() {
        [] => Found::Nothing,
        [one] => Found::One(one.clone()),
        _ => Found::Several {
            places,
            narrowed,
            unheld,
        },
    }
}

/// What a request that needs one place, a realm and a league together,
/// asks for: the endpoints that take it, the things it names, and whether
/// it is a job sent by hand, which is offered the realms it takes where
/// it has no candidate.
#[derive(Debug, Clone, Copy)]
pub enum Asks<'a> {
    /// A read of a league.
    League,
    /// A read of a league's stash tabs.
    Tabs,
    /// A league's stash list, sent by hand.
    Stashes,
    /// One stash tab by its id, sent by hand.
    Stash(&'a str),
}

impl Asks<'_> {
    /// The endpoints that take it: a request on tabs has no place in a
    /// realm the stash endpoints refuse.
    fn family(&self) -> Family {
        match self {
            Asks::Tabs | Asks::Stashes | Asks::Stash(_) => Family::Stashes,
            Asks::League => Family::Characters,
        }
    }

    /// Whether it reads stash tabs in a realm GGG serves none for.
    fn has_no_tabs(&self, realm: Option<Realm>) -> bool {
        matches!(self, Asks::Tabs) && realm.is_some_and(|r| !self.family().accepts(r))
    }

    /// The place it names whole, which is read as named with no file read;
    /// none where [`resolve`] has a place to find or a refusal to make.
    pub fn named_whole(
        &self,
        realm: Option<Realm>,
        league: Option<&str>,
    ) -> Option<(Realm, String)> {
        let place = (realm?, league?.to_string());
        (!self.has_no_tabs(realm)).then_some(place)
    }

    /// The places the facts hold each thing it names in that the endpoints
    /// take: none for one held only where they do not.
    fn targets(&self, store: &Store, league: Option<&str>) -> Result<Vec<Vec<Place>>> {
        let tabs: &[String] = match self {
            Asks::League | Asks::Tabs | Asks::Stashes => &[],
            Asks::Stash(id) => &[id.to_string()],
        };
        targets_of(store, self.family(), tabs, &[], league)
    }
}

/// The places the facts hold each of `tabs` and `characters` in, ids
/// all, that `family`'s endpoints take: none for one held only where they
/// do not.
fn targets_of(
    store: &Store,
    family: Family,
    tabs: &[String],
    characters: &[String],
    league: Option<&str>,
) -> Result<Vec<Vec<Place>>> {
    let mut targets = Vec::new();
    for id in tabs {
        let mut held = Vec::new();
        for realm in Realm::ALL.into_iter().filter(|r| family.accepts(*r)) {
            let tab = PriceTarget::Tab {
                realm,
                id: id.clone(),
            };
            held.extend(held_places(store, &tab, league)?);
        }
        targets.push(held);
    }
    for id in characters {
        let character = PriceTarget::Character { id: id.clone() };
        let mut held = held_places(store, &character, league)?;
        held.retain(|p| family.accepts(p.realm));
        targets.push(held);
    }
    Ok(targets)
}

/// What settling a request over its candidates found, beside them: the
/// realm and the league as named, the places the facts hold each thing it
/// names in. A realm `family`'s endpoints refuse is refused in their one
/// sentence.
fn settled(
    store: &Store,
    family: Family,
    realm: Option<Realm>,
    league: Option<&str>,
    targets: &[Vec<Place>],
) -> Result<(Vec<Place>, Found)> {
    if let Some(realm) = realm {
        family
            .realm_of(&json!({ "realm": realm }))
            .map_err(anyhow::Error::msg)?;
    }
    let list = held(store, family)?;
    let found = find(realm, league, true, &list, targets);
    Ok((list, found))
}

/// The place `asks` is answered in, `realm` and `league` as named, over
/// the request's candidates; else its refusal.
pub fn resolve(
    store: &Store,
    realm: Option<Realm>,
    league: Option<&str>,
    asks: &Asks<'_>,
    account: &Selector,
) -> Result<(Realm, String)> {
    let family = asks.family();
    // the places in the realms its endpoints refuse
    let refused = || held_in(store, |r| !family.accepts(r));
    if asks.has_no_tabs(realm) {
        return Err(no_tabs(realm, league, &refused()?, account));
    }
    if let Some(place) = asks.named_whole(realm, league) {
        return Ok(place);
    }
    let targets = asks.targets(store, league)?;
    match settled(store, family, realm, league, &targets)? {
        (_, Found::One(place)) => Ok((place.realm, place.league.unwrap_or_default())),
        (list, found) => {
            if matches!(asks, Asks::Tabs) && realm.is_none() && found == Found::Nothing {
                let refused = refused()?;
                if !refused.is_empty() {
                    return Err(no_tabs(realm, league, &refused, account));
                }
            }
            let by_hand = matches!(asks, Asks::Stashes | Asks::Stash(_));
            let taken = by_hand.then_some(family);
            Err(unnamed(realm, league, true, &list, found, taken, account))
        }
    }
}

/// C240 — the place a refresh request is answered in, `realm` and
/// `league` as named, settled as every request's is: the things it names
/// by id are its targets, so a character listed and never fetched is
/// refreshed by its id, or in its place named whole.
pub fn resolve_request(
    store: &Store,
    realm: Option<Realm>,
    league: Option<&str>,
    request: &RefreshRequest,
    account: &Selector,
) -> Result<(Realm, String)> {
    if let (Some(realm), Some(league)) = (realm, league) {
        return Ok((realm, league.to_string()));
    }
    let family = request.family();
    let ids = |chosen: Option<&[String]>| chosen.unwrap_or_default().to_vec();
    let tabs = ids(request.tabs().map(Chosen::ids));
    let characters = ids(request.characters().map(Chosen::ids));
    let targets = targets_of(store, family, &tabs, &characters, league)?;
    match settled(store, family, realm, league, &targets)? {
        (_, Found::One(place)) => Ok((place.realm, place.league.unwrap_or_default())),
        (list, found) => Err(unnamed(
            realm,
            league,
            true,
            &list,
            found,
            Some(family),
            account,
        )),
    }
}

/// The realm a job on characters is sent in, sent by hand, `realm` as
/// named: over the distinct realms of its candidates, `character`
/// narrowing them to those the facts list one of that name in.
pub fn resolve_realm(
    store: &Store,
    realm: Option<Realm>,
    character: Option<&str>,
    account: &Selector,
) -> Result<Realm> {
    if let Some(realm) = realm {
        return Ok(realm);
    }
    let family = Family::Characters;
    let list = held(store, family)?;
    let listed = match character {
        None => Vec::new(),
        Some(name) => store
            .characters(None, None)
            .context("reading the characters the facts hold")?
            .iter()
            .filter(|row| row.name == name)
            .filter_map(|row| Realm::parse(&row.realm))
            .map(|realm| Place::at(realm, None))
            .collect(),
    };
    match find(None, None, false, &list, &[listed]) {
        Found::One(place) => Ok(place.realm),
        found => Err(unnamed(
            None,
            None,
            false,
            &list,
            found,
            Some(family),
            account,
        )),
    }
}

/// Places as a refusal lists them, in its words, its fields and its
/// offers alike (C53): the first ten, the rest counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places(Vec<Place>);

impl Places {
    pub fn new(places: Vec<Place>) -> Places {
        Places(places)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether one is a realm's alone: a character with no league, in a
    /// realm that holds none to read it in until a request names one.
    pub(crate) fn unread(&self) -> bool {
        self.0.iter().any(|p| p.league.is_none())
    }

    fn listed(&self) -> (Vec<Place>, usize) {
        acquisition_store::bound::bounded(self.0.clone(), None, false)
    }

    /// The list written into a refusal's `doc`, its `places`, `total` and
    /// `left_out` together, and what `make` offers for each place listed;
    /// past the bound `rest` after them, the request that lists every
    /// place. The one door to a refusal's list, so no document counts
    /// places it does not name or names some and is silent about the rest.
    /// A place `make` offers nothing for, one that does not fit what is
    /// named or has no league to read it in, is the words' to say (C235). No place writes no key.
    pub fn told<T>(
        &self,
        doc: &mut serde_json::Map<String, Value>,
        make: impl Fn(&Place) -> Option<T>,
        rest: impl FnOnce() -> T,
    ) -> Vec<T> {
        if self.is_empty() {
            return Vec::new();
        }
        let (listed, left_out) = self.listed();
        doc.insert("places".into(), json!(listed));
        doc.insert("total".into(), json!(self.0.len()));
        doc.insert("left_out".into(), json!(left_out));
        let mut offers: Vec<T> = listed.iter().filter_map(make).collect();
        if left_out > 0 {
            offers.push(rest());
        }
        offers
    }

    /// `pc Standard, xbox Standard, and 3 more`.
    pub fn said(&self) -> String {
        acquisition_store::bound::named(self.0.iter().map(Place::said).collect())
    }
}

/// What a refusal's places are, and so whether each is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listed {
    /// Those that fit, two or more: the same request in each.
    Fit,
    /// No candidate; the realms a job sent by hand takes: the same request
    /// in each.
    Taken,
    /// The candidates, none of which fits: no request in any.
    Unfit,
    /// Those a read of stash tabs could mean, in a realm that has none:
    /// the characters of each.
    Tabless,
}

/// A request refused for the realm or the league it leaves unnamed, whose
/// ways on the verbs make over the one list it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceNeeded {
    /// What a command names the account by (#479), which each way carries.
    pub account: Selector,
    pub listed: Listed,
    pub places: Places,
}

impl PlaceNeeded {
    /// `several_places` where several fit, `refused` where none does.
    pub fn kind(&self) -> &'static str {
        match self.listed {
            Listed::Fit => "several_places",
            Listed::Taken | Listed::Unfit | Listed::Tabless => "refused",
        }
    }

    fn refused(self, message: String) -> anyhow::Error {
        anyhow::Error::new(Refused {
            kind: RefusedKind::Place(Box::new(self)),
            message,
        })
    }
}

/// C236: the one refusal of a request that no one place settles, in the
/// request's own words (C143): where the list is from, the list, the realm
/// named where none of it is there, and the field that names one, with
/// nothing of why. The list is the places that
/// fit, else every candidate; with no candidate, the realms `taken` takes,
/// for a job sent by hand that lacks its realm alone.
pub(crate) fn unnamed(
    realm: Option<Realm>,
    league: Option<&str>,
    takes_a_league: bool,
    list: &[Place],
    found: Found,
    taken: Option<Family>,
    account: &Selector,
) -> anyhow::Error {
    let none = "the store holds no tab and no fetched character in any league";
    let lacks_a_league = takes_a_league && league.is_none();
    let (listed, places, unheld) = match found {
        Found::Several { places, unheld, .. } => (Listed::Fit, places, unheld),
        Found::One(_) | Found::Nothing => {
            let with_a_league = list.iter().filter(|p| p.league.is_some());
            (Listed::Unfit, with_a_league.cloned().collect(), false)
        }
    };
    let (listed, places) = match taken {
        Some(family) if places.is_empty() && realm.is_none() && !lacks_a_league => {
            let realms = Realm::ALL.into_iter().filter(|r| family.accepts(*r));
            (
                Listed::Taken,
                realms.map(|r| Place::at(r, league)).collect(),
            )
        }
        _ => (listed, places),
    };
    // one realm throughout, the league alone names a place
    let one_realm = places.first().map(|p| p.realm);
    let one_realm = one_realm.filter(|r| places.iter().all(|p| p.realm == *r));
    let names = match (realm.or(one_realm), lacks_a_league) {
        (Some(_), _) => "`league` names one",
        (None, true) => "`realm` and `league` name one",
        (None, false) => "`realm` names one",
    };
    let realms = Places(places.iter().map(|p| Place::at(p.realm, None)).collect()).said();
    let none_in = realm
        .filter(|r| places.iter().all(|p| p.realm != *r))
        .map(|r| format!(", none in {r}"))
        .unwrap_or_default();
    let places = Places(places.into_iter().map(|p| counted(list, p)).collect());
    let message = match (listed, league) {
        (Listed::Taken, _) => format!("{none}: {names} of {realms}"),
        _ if places.is_empty() => format!("{none}: {names}"),
        (Listed::Fit, Some(league)) if unheld => format!(
            "no realm held has the league {league}, and several realms are held ({realms}): {names}"
        ),
        _ => format!("the store holds {}{none_in}: {names}", places.said()),
    };
    PlaceNeeded {
        account: account.clone(),
        listed,
        places,
    }
    .refused(message)
}

/// The refusal of a read of stash tabs where GGG serves none, which is
/// Path of Exile 2 alone (`Family::accepts`). `list` is the candidates in
/// such realms, and the places are those of them the request could mean,
/// found as any request's are, else the realm whole: a caller names a
/// realm or brings a list that is not empty, so there is always one. Where
/// it names no realm, the words say what settled it on one.
fn no_tabs(
    realm: Option<Realm>,
    league: Option<&str>,
    list: &[Place],
    account: &Selector,
) -> anyhow::Error {
    let places = match find(realm, league, true, list, &[]) {
        Found::One(place) => vec![place],
        Found::Several { places, .. } => places,
        // no league there to read: the realm named, whole, else each the
        // list is in, so the refusal is never without a place to read
        Found::Nothing => {
            let realms: Vec<Realm> = match realm {
                Some(realm) => vec![realm],
                None => list.iter().map(|p| p.realm).collect(),
            };
            distinct(realms.into_iter().map(|r| Place::at(r, None)))
        }
    };
    let settled = match realm {
        Some(_) => String::new(),
        None => format!(
            "; the store holds {}: {} another",
            Places(list.to_vec()).said(),
            match league {
                Some(_) => "`realm` names",
                None => "`realm` and `league` name",
            }
        ),
    };
    PlaceNeeded {
        account: account.clone(),
        listed: Listed::Tabless,
        places: Places(places.into_iter().map(|p| counted(list, p)).collect()),
    }
    .refused(format!(
        "GGG offers no stash tabs for Path of Exile 2, whose items are on its characters{settled}"
    ))
}

/// The refusal of a request whose targets no one place holds: each with
/// where it is held. The same request in any of those would find one
/// target and miss another, so none is offered.
pub(crate) fn apart(targets: Vec<(String, Places)>, account: &Selector) -> anyhow::Error {
    let held = targets
        .iter()
        .map(|(target, places)| format!("{target} is held in {}", places.said()))
        .collect::<Vec<_>>();
    // a request names any number (C53)
    let (held, left_out) = acquisition_store::bound::bounded(held, None, false);
    let more = match left_out {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Unfit,
        places: Places::default(),
    };
    needed.refused(format!(
        "no one place holds every target named: {}{more}",
        held.join("; ")
    ))
}

#[cfg(test)]
#[path = "../unit/tests/place.rs"]
mod tests;
