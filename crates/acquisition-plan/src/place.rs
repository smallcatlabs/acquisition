//! The place a request is answered in where it leaves the realm or the
//! league unnamed: one resolver (C46, shared semantics) and its refusal.
//!
//! C235, the unnamed place: a place is a realm and a league together.
//! What is named is read as named; what is unnamed is the only one held,
//! else the request is refused with each place that fits (`find`). What
//! a request asks for ([`Asks`]) says where it is held ([`resolve`]). No
//! default stands behind it. An offer names a place that was read, or
//! none; what no offer can fill, the refusal's words ask for.
//!
//! - A league named alone is read in the one place that holds it; held
//!   nowhere, in the only realm held, or refused with each realm held.
//! - A request that takes no league resolves over the distinct realms of
//!   what is held, each once.
//! - C236, where a place is held: the targets a request names narrow the
//!   places together, to those the facts hold every known one in, and
//!   narrow nothing where no place does, so naming a target never refuses
//!   a request that would have run without it.
//!
//! A character the listing gave no league is in no place of its own
//! (C61) and holds its realm; named, it is held in each league its realm
//! holds, since each league's report carries it.

use std::num::NonZeroU64;

use acquisition_protocol::realm::{Family, Realm};
use acquisition_store::{Selector, Store};
use anyhow::{Context as _, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::price::PriceTarget;
use crate::pricing::{Refused, RefusedKind, held_places};
use crate::{PlanSelection, Selection, SyncPolicy};

/// One place held, with what holds it: its live tabs and characters on
/// disk, and whether the sync policy covers it (C36).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub realm: Realm,
    /// None for a whole realm (a request that takes no league), and for a
    /// realm's characters with no league.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    pub tabs: i64,
    pub characters: i64,
    pub covered: bool,
}

impl Place {
    /// A place nothing is counted of yet.
    pub fn at(realm: Realm, league: Option<&str>) -> Place {
        Place {
            realm,
            league: league.map(str::to_string),
            tabs: 0,
            characters: 0,
            covered: false,
        }
    }

    pub(crate) fn same(&self, other: &Place) -> bool {
        (self.realm, &self.league) == (other.realm, &other.league)
    }

    /// `pc Standard`, or `pc` for a whole realm.
    pub fn said(&self) -> String {
        match &self.league {
            Some(league) => format!("{} {league}", self.realm),
            None => self.realm.to_string(),
        }
    }

    /// What holds it, in words: `3 tabs, 1 character, covered by the sync
    /// policy`; empty where nothing does.
    pub fn holds(&self) -> String {
        let count = |n: i64, one: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {one}s")),
        };
        [
            count(self.tabs, "tab"),
            count(self.characters, "character"),
            self.covered
                .then(|| "covered by the sync policy".to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

/// `places` with those of one realm and league made one, their counts
/// summed, in the order each first stands.
fn distinct(places: impl IntoIterator<Item = Place>) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    for place in places {
        match out.iter_mut().find(|p| p.same(&place)) {
            Some(held) => {
                held.tabs += place.tabs;
                held.characters += place.characters;
                held.covered |= place.covered;
            }
            None => out.push(place),
        }
    }
    out
}

/// What resolving found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Found {
    /// The one place that fits, or the one named whole.
    One(Place),
    /// Those that fit, two or more; `narrowed` where they are the places
    /// that hold what the request names.
    Several { places: Vec<Place>, narrowed: bool },
    /// None: nothing is held, or nothing held agrees with what is named.
    Nothing,
}

/// C235 and C236, whole but for their words. `held` is every place the
/// request could be answered in, and each of `targets` the places the
/// facts hold one thing the request names in, empty for one they do not
/// know. A place in a realm `family` refuses is no candidate, whichever
/// list it is on. A request that takes no league leaves `league` none.
pub(crate) fn find(
    realm: Option<Realm>,
    league: Option<&str>,
    takes_a_league: bool,
    family: Family,
    held: &[Place],
    targets: &[Vec<Place>],
) -> Found {
    if let (Some(realm), true) = (realm, league.is_some() || !takes_a_league) {
        return Found::One(Place::at(realm, league));
    }
    let agrees = |p: &&Place| {
        realm.is_none_or(|r| r == p.realm) && league.is_none_or(|l| p.league.as_deref() == Some(l))
    };
    // held nowhere, the league stands as named and its realm is resolved
    let league_unheld = league.is_some() && !held.iter().any(|p| agrees(&p));
    // the places of a list that agree, as the request could name them
    let fitting = |places: &[Place]| -> Vec<Place> {
        let places = places.iter().filter(|p| family.accepts(p.realm));
        match (takes_a_league, league_unheld) {
            (false, _) => distinct(places.map(|p| Place {
                league: None,
                ..p.clone()
            })),
            (true, true) => distinct(places.map(|p| Place::at(p.realm, league))),
            (true, false) => distinct(
                places
                    .filter(|p| p.league.is_some())
                    .filter(agrees)
                    .cloned(),
            ),
        }
    };
    let wide = fitting(held);
    let mut known = targets.iter().filter(|t| !t.is_empty()).map(|t| fitting(t));
    let narrowed: Vec<Place> = known
        .next()
        .map(|first| {
            known.fold(first, |left, next| {
                left.into_iter()
                    .filter(|p| next.iter().any(|n| n.same(p)))
                    .collect()
            })
        })
        .unwrap_or_default()
        .into_iter()
        // as `held` counts it, not the target's own reading
        .map(|p| wide.iter().find(|w| w.same(&p)).cloned().unwrap_or(p))
        .collect();
    let (places, narrowed) = match narrowed.is_empty() {
        true => (wide, false),
        false => (narrowed, true),
    };
    match places.as_slice() {
        [] => Found::Nothing,
        [one] => Found::One(one.clone()),
        _ => Found::Several { places, narrowed },
    }
}

/// Every place the facts hold a live tab or character in, in realm and
/// league order, each beside whether `policy` covers it.
pub(crate) fn of_facts(store: &Store, policy: Option<&SyncPolicy>) -> Result<Vec<Place>> {
    let mut places = Vec::new();
    for realm in Realm::ALL {
        let held = store
            .leagues_held(realm.as_str())
            .context("reading the leagues the facts hold")?;
        places.extend(held.into_iter().map(|row| {
            Place {
                realm,
                covered: row
                    .league
                    .as_deref()
                    .is_some_and(|l| policy.is_some_and(|p| p.league(realm, l).is_some())),
                league: row.league,
                tabs: row.tabs,
                characters: row.characters,
            }
        }));
    }
    Ok(places)
}

/// What a job sent by hand has: the facts' places, then the policy's.
fn facts_and_policy(store: &Store, policy: Option<&SyncPolicy>) -> Result<Vec<Place>> {
    let mut held = of_facts(store, policy)?;
    held.extend(of_policy(policy));
    Ok(distinct(held))
}

/// The places `policy` covers, in realm and league order.
pub(crate) fn of_policy(policy: Option<&SyncPolicy>) -> Vec<Place> {
    policy
        .iter()
        .flat_map(|p| &p.realms)
        .flat_map(|(realm, held)| {
            held.leagues.keys().map(|league| Place {
                covered: true,
                ..Place::at(*realm, Some(league))
            })
        })
        .collect()
}

/// What a request that needs one place, a realm and a league together,
/// asks for, and so where its places are held (C236).
#[derive(Debug, Clone, Copy)]
pub enum Asks<'a> {
    /// A read of a league: the facts' places.
    League,
    /// A read of a league's stash tabs: the facts' places.
    Tabs,
    /// A plan of the stored policy, cut to `max_requests`: the policy's.
    Policy { max_requests: Option<NonZeroU64> },
    /// A plan of what is named here: the facts' and the policy's.
    Selection(&'a PlanSelection),
    /// A league's stash list, sent by hand: both.
    Stashes,
    /// One stash tab by its id, sent by hand: both.
    Stash(&'a str),
}

impl Asks<'_> {
    /// The endpoints that take it: a request on tabs has no place in a
    /// realm the stash endpoints refuse.
    fn family(&self) -> Family {
        match self {
            Asks::Tabs | Asks::Stashes | Asks::Stash(_) => Family::Stashes,
            Asks::Selection(selection) if selection.tabs.is_some() => Family::Stashes,
            Asks::League | Asks::Policy { .. } | Asks::Selection(_) => Family::Characters,
        }
    }

    /// Each thing it names, with the places the facts hold it in.
    fn targets(&self, store: &Store, league: Option<&str>) -> Result<Vec<(String, Vec<Place>)>> {
        let (tabs, characters): (&[String], &[String]) = match self {
            Asks::League | Asks::Tabs | Asks::Policy { .. } | Asks::Stashes => (&[], &[]),
            Asks::Stash(id) => (&[id.to_string()], &[]),
            Asks::Selection(selection) => (
                match &selection.tabs {
                    Some(Selection::Ids(ids)) => ids,
                    Some(Selection::All) | None => &[],
                },
                &selection.characters,
            ),
        };
        let mut targets = Vec::new();
        for id in tabs {
            let mut held = Vec::new();
            for realm in Realm::ALL.into_iter().filter(|r| self.family().accepts(*r)) {
                let tab = PriceTarget::Tab {
                    realm,
                    id: id.clone(),
                };
                held.extend(held_places(store, &tab, league)?);
            }
            targets.push((format!("tab {id}"), held));
        }
        for id in characters {
            let character = PriceTarget::Character { id: id.clone() };
            let held = held_places(store, &character, league)?;
            targets.push((format!("character {id}"), held));
        }
        Ok(targets)
    }
}

/// The place `asks` is answered in, `realm` and `league` as named (C235),
/// over the places C236 gives it; else its refusal. `policy` is none
/// where none is stored or this build cannot read it, and the facts'
/// places stand alone; a plan compiled from it is refused before this.
pub fn resolve(
    store: &Store,
    policy: Option<&SyncPolicy>,
    realm: Option<Realm>,
    league: Option<&str>,
    asks: &Asks<'_>,
    account: &Selector,
) -> Result<(Realm, String)> {
    if let (Some(realm), Some(league)) = (realm, league) {
        return Ok((realm, league.to_string()));
    }
    let family = asks.family();
    if let Some(realm) = realm {
        // a realm the endpoints refuse, in their one sentence
        family
            .realm_of(&json!({ "realm": realm }))
            .map_err(anyhow::Error::msg)?;
    }
    let mut held = match asks {
        Asks::Policy { .. } => of_policy(policy),
        Asks::League | Asks::Tabs => of_facts(store, policy)?,
        Asks::Selection(_) | Asks::Stashes | Asks::Stash(_) => facts_and_policy(store, policy)?,
    };
    let untaken = held.iter().any(|p| !family.accepts(p.realm));
    held.retain(|p| family.accepts(p.realm));
    let (named, held_in): (Vec<String>, Vec<Vec<Place>>) =
        asks.targets(store, league)?.into_iter().unzip();
    let found = find(realm, league, true, family, &held, &held_in);
    if let Found::One(place) = found {
        return Ok((place.realm, place.league.unwrap_or_default()));
    }
    if let Asks::Policy { max_requests } = asks
        && !held.iter().any(|p| {
            realm.is_none_or(|r| r == p.realm)
                && league.is_none_or(|l| p.league.as_deref() == Some(l))
        })
    {
        return Err(uncovered(realm, league, held, *max_requests, account));
    }
    let known: Vec<(String, Places)> = named
        .into_iter()
        .zip(held_in)
        .filter(|(_, places)| !places.is_empty())
        .map(|(target, places)| (target, Places(places)))
        .collect();
    Err(match found {
        Found::Several {
            narrowed: false, ..
        } if known.len() > 1 => apart(known, account),
        Found::Several { places, narrowed } => {
            let target = match known.as_slice() {
                [(target, _)] => target,
                _ => "everything named",
            };
            several(realm, league, narrowed.then_some(target), places, account)
        }
        Found::One(_) | Found::Nothing => match asks {
            Asks::League | Asks::Tabs | Asks::Policy { .. } => {
                let covered = of_policy(policy)
                    .into_iter()
                    .filter(|p| family.accepts(p.realm))
                    .collect();
                nothing(realm, league, &held, untaken, covered, account)
            }
            Asks::Selection(_) | Asks::Stashes | Asks::Stash(_) => {
                unsettled(realm, league, true, family, account)
            }
        },
    })
}

/// The realm a job on characters is sent in, sent by hand, `realm` as
/// named: over the distinct realms of the facts' places and the policy's,
/// `character` narrowing them to those the facts list one of that name in.
pub fn resolve_realm(
    store: &Store,
    policy: Option<&SyncPolicy>,
    realm: Option<Realm>,
    character: Option<&str>,
    account: &Selector,
) -> Result<Realm> {
    if let Some(realm) = realm {
        return Ok(realm);
    }
    let held = facts_and_policy(store, policy)?;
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
    Err(
        match find(None, None, false, Family::Characters, &held, &[listed]) {
            Found::One(place) => return Ok(place.realm),
            Found::Several { places, narrowed } => {
                let target = character.map(|name| format!("character {name}"));
                let target = target.as_deref().filter(|_| narrowed);
                several(None, None, target, places, account)
            }
            Found::Nothing => unsettled(None, None, false, Family::Characters, account),
        },
    )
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
    /// A place `make` offers nothing for, one with no league to read it
    /// in, is the words' to say (C235). No place writes no key.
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
        let (listed, left_out) = self.listed();
        let said = listed.iter().map(Place::said).collect::<Vec<_>>();
        match left_out {
            0 => said.join(", "),
            n => format!("{}, and {n} more", said.join(", ")),
        }
    }
}

/// What a refusal's places are, and so what each is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listed {
    /// Those that fit, two or more: the same request in each.
    Fit,
    /// None fits; those the policy covers that agree with what is named,
    /// if any: the refresh plan of each, cut as the request's was (C42).
    Covered { max_requests: Option<NonZeroU64> },
    /// None is held; the realms a job sent by hand takes: the same request
    /// in each.
    Taken,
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
            Listed::Covered { .. } | Listed::Taken => "refused",
        }
    }

    fn refused(self, message: String) -> anyhow::Error {
        anyhow::Error::new(Refused {
            kind: RefusedKind::Place(Box::new(self)),
            message,
        })
    }
}

/// The refusal of a request that several places fit, in the request's own
/// words (C143): the places, and the field that names one. `target` is
/// what they hold, where it narrowed them.
pub(crate) fn several(
    realm: Option<Realm>,
    league: Option<&str>,
    target: Option<&str>,
    places: Vec<Place>,
    account: &Selector,
) -> anyhow::Error {
    let whole_realms = places.iter().all(|p| p.league.is_none());
    let league_unheld = places.iter().all(|p| p.holds().is_empty());
    // a place the policy alone names is covered and not held
    let unheld = |p: &Place| p.covered && p.tabs + p.characters == 0;
    let are = match places.iter().any(unheld) {
        true => "held or covered by the sync policy",
        false => "held",
    };
    let covered_alone = places.iter().all(unheld);
    let places = Places(places);
    let held = match (target, league) {
        (Some(target), _) => format!("{target} is held in several places ({})", places.said()),
        // held nowhere, the league is each one's: the realms are the choice
        (None, Some(league)) if league_unheld => {
            let realms = places.0.iter().map(|p| Place::at(p.realm, None));
            format!(
                "no realm held has the league {league}, and several realms are held ({})",
                Places(realms.collect()).said()
            )
        }
        _ if covered_alone => {
            format!("the sync policy covers several places ({})", places.said())
        }
        _ if whole_realms => format!("several realms are {are} ({})", places.said()),
        _ => format!("several places are {are} ({})", places.said()),
    };
    let names = match (realm, league) {
        (Some(_), _) => "`league` names one",
        (None, None) if !whole_realms => "`realm` and `league` name one",
        (None, _) => "`realm` names one",
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Fit,
        places,
    };
    needed.refused(format!("{held}: {names}"))
}

/// The refusal of a request whose targets no one place holds: each with
/// where it is held. The same request in any of those would find one
/// target and miss another, so none is offered.
pub(crate) fn apart(targets: Vec<(String, Places)>, account: &Selector) -> anyhow::Error {
    let held = targets
        .iter()
        .map(|(target, places)| format!("{target} is held in {}", places.said()))
        .collect::<Vec<_>>();
    // a selection names any number (C53)
    let (held, left_out) = acquisition_store::bound::bounded(held, None, false);
    let more = match left_out {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Covered { max_requests: None },
        places: Places::default(),
    };
    needed.refused(format!(
        "no one place holds every target named: {}{more}",
        held.join("; ")
    ))
}

/// The refusal of a plan of the stored policy where it covers nothing that
/// agrees with what is named: the leagues it covers, in the realm named
/// where one is, as a league it does not cover is refused.
fn uncovered(
    realm: Option<Realm>,
    league: Option<&str>,
    covered: Vec<Place>,
    max_requests: Option<NonZeroU64>,
    account: &Selector,
) -> anyhow::Error {
    let covers = match covered.is_empty() {
        true => "no league".to_string(),
        false => Places(covered.clone()).said(),
    };
    let asked = match (league, realm) {
        (Some(league), _) => format!(", not {league}"),
        (None, Some(realm)) if !covered.is_empty() => format!(", and no league of {realm}"),
        (None, _) => String::new(),
    };
    let plans = covered
        .into_iter()
        .filter(|p| realm.is_none_or(|r| r == p.realm))
        .collect();
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Covered { max_requests },
        places: Places(plans),
    };
    needed.refused(format!("the sync policy covers {covers}{asked}"))
}

/// The refusal of a job sent by hand that nothing held or covered settles:
/// the realms it takes, each the same request there where the realm is all
/// it lacks. A league it leaves unnamed is the words' to ask for.
fn unsettled(
    realm: Option<Realm>,
    league: Option<&str>,
    takes_a_league: bool,
    family: Family,
    account: &Selector,
) -> anyhow::Error {
    let lacks_a_league = takes_a_league && league.is_none();
    let taken = Realm::ALL
        .into_iter()
        .filter(|r| family.accepts(*r))
        .map(|r| Place::at(r, league))
        .collect::<Vec<_>>();
    let said = Places(taken.iter().map(|p| Place::at(p.realm, None)).collect()).said();
    let a_league = match family {
        Family::Stashes => "a league with stash tabs",
        _ => "a league",
    };
    let neither = "neither the store nor the sync policy has";
    let words = match (realm, league) {
        (Some(realm), _) => format!("{neither} a league of {realm}: name one as `league`"),
        (None, Some(league)) => {
            format!("{neither} a league {league}: name its `realm`, one of {said}")
        }
        (None, None) if takes_a_league => {
            format!("{neither} {a_league}: name one as `league`, and its `realm`, one of {said}")
        }
        (None, None) => format!(
            "nothing in the store or the sync policy says which realm: name it as `realm`, one of {said}"
        ),
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Taken,
        places: match lacks_a_league {
            true => Places::default(),
            false => Places(taken),
        },
    };
    needed.refused(words)
}

/// The refusal of a read that no place held fits: `realm` holds no league,
/// or nothing does. It says what is held and what the policy covers; the
/// plans it offers are of places that agree with what is named. `untaken`
/// says a league is held in a realm the request does not take, which
/// `held` and `covered` leave out.
pub(crate) fn nothing(
    realm: Option<Realm>,
    league: Option<&str>,
    held: &[Place],
    untaken: bool,
    covered: Vec<Place>,
    account: &Selector,
) -> anyhow::Error {
    let held = Places(
        held.iter()
            .filter(|p| p.league.is_some())
            .cloned()
            .collect(),
    );
    let plans = covered
        .iter()
        .filter(|p| realm.is_none_or(|r| r == p.realm))
        .filter(|p| league.is_none_or(|l| p.league.as_deref() == Some(l)))
        .cloned()
        .collect();
    let none = match realm {
        Some(realm) => format!(
            "no league is held in {realm}{}: `league` names one to read there",
            match held.is_empty() {
                true => String::new(),
                false => format!(" (held: {})", held.said()),
            }
        ),
        None if untaken => "the store holds no league of a realm with stash tabs to read".into(),
        None => "the store holds no league to read".into(),
    };
    let fetched = match covered.is_empty() {
        true => "the sync policy says which leagues a refresh fetches".to_string(),
        false => format!(
            "a refresh fetches what the sync policy covers ({})",
            Places(covered).said()
        ),
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        listed: Listed::Covered { max_requests: None },
        places: Places(plans),
    };
    needed.refused(format!("{none}; {fetched}"))
}

#[cfg(test)]
#[path = "../unit/tests/place.rs"]
mod tests;
