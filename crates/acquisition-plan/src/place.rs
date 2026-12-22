//! The place a request is answered in where it leaves the realm or the
//! league unnamed: one resolver (C46, shared semantics) and its refusal.
//!
//! C235, the unnamed place: a place is a realm and a league together.
//! What is named is read as named; what is unnamed is the only one held,
//! else the request is refused with each place that fits (`find`). No
//! default stands behind it. An offer is made only where it would be
//! answered; what no offer can fill, the refusal's words ask for.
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

use acquisition_protocol::realm::Realm;
use acquisition_store::{Selector, Store};
use anyhow::{Context as _, Result};
use serde::Serialize;
use serde_json::{Value, json};

use crate::SyncPolicy;
use crate::pricing::{Refused, RefusedKind};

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
/// know. A request that takes no league leaves `league` none.
pub(crate) fn find(
    realm: Option<Realm>,
    league: Option<&str>,
    takes_a_league: bool,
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
        match (takes_a_league, league_unheld) {
            (false, _) => distinct(places.iter().map(|p| Place {
                league: None,
                ..p.clone()
            })),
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

/// The places `policy` covers, in realm and league order.
fn of_policy(policy: Option<&SyncPolicy>) -> Vec<Place> {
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

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// The places listed, and how many are left out. Another crate has
    /// them through [`Places::each`] alone, which keeps the count.
    pub(crate) fn listed(&self) -> (Vec<Place>, usize) {
        acquisition_store::bound::bounded(self.0.clone(), None, false)
    }

    /// What `make` makes for each place listed: the one maker of a
    /// refusal's offers over places. A place it makes nothing of, one with
    /// no league for a request that needs it, is the words' to say (C235).
    pub fn each<T>(&self, make: impl Fn(&Place) -> Option<T>) -> PerPlace<T> {
        let (listed, left_out) = self.listed();
        PerPlace {
            made: listed.iter().filter_map(make).collect(),
            total: self.len(),
            left_out,
        }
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

    /// `places`, `total` and `left_out`; no field where there are none.
    pub(crate) fn fields(&self) -> serde_json::Map<String, Value> {
        let mut out = serde_json::Map::new();
        if !self.is_empty() {
            let (listed, left_out) = self.listed();
            out.insert("places".into(), json!(listed));
            out.insert("total".into(), json!(self.0.len()));
            out.insert("left_out".into(), json!(left_out));
        }
        out
    }
}

/// One thing for each of a refusal's places, ten at most (C53). What it
/// holds is had by [`PerPlace::counted`] alone, so no refusal lists some
/// of its places and is silent about the rest.
#[must_use]
pub struct PerPlace<T> {
    made: Vec<T>,
    total: usize,
    left_out: usize,
}

impl<T> PerPlace<T> {
    /// What was made, its `total` and `left_out` written into the
    /// refusal's `doc`, and past the bound `rest` after it, the request
    /// that lists every place. No place, no count.
    pub fn counted(
        self,
        doc: &mut serde_json::Map<String, Value>,
        rest: impl FnOnce() -> T,
    ) -> Vec<T> {
        let mut made = self.made;
        if self.total > 0 {
            doc.insert("total".into(), json!(self.total));
            doc.insert("left_out".into(), json!(self.left_out));
        }
        if self.left_out > 0 {
            made.push(rest());
        }
        made
    }
}

/// A request refused for the realm or the league it leaves unnamed, whose
/// ways on the verbs make: the same request in each of `places`, or where
/// none fits the refresh plan of each of `plans`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceNeeded {
    /// What a command names the account by (#479), which each way carries.
    pub account: Selector,
    /// The places that fit, two or more; none under `refused`.
    pub places: Places,
    /// The places the policy covers that agree with what is named, where
    /// none held fits.
    pub plans: Places,
}

impl PlaceNeeded {
    /// `several_places` where several fit, `refused` where none does.
    pub fn kind(&self) -> &'static str {
        match self.places.is_empty() {
            true => "refused",
            false => "several_places",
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
        _ if whole_realms => format!("several realms are held ({})", places.said()),
        _ => format!("several places are held ({})", places.said()),
    };
    let names = match (realm, league) {
        (Some(_), _) => "`league` names one",
        (None, None) if !whole_realms => "`realm` and `league` name one",
        (None, _) => "`realm` names one",
    };
    let needed = PlaceNeeded {
        account: account.clone(),
        places,
        plans: Places::default(),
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
    let needed = PlaceNeeded {
        account: account.clone(),
        places: Places::default(),
        plans: Places::default(),
    };
    needed.refused(format!(
        "no one place holds every target named: {}",
        held.join("; ")
    ))
}

/// The refusal of a read that no place held fits: `realm` holds no league,
/// or nothing does. It says what is held and what the policy covers; the
/// plans it offers are of places that agree with what is named.
pub(crate) fn nothing(
    realm: Option<Realm>,
    league: Option<&str>,
    held: &[Place],
    policy: Option<&SyncPolicy>,
    account: &Selector,
) -> anyhow::Error {
    let held = Places(
        held.iter()
            .filter(|p| p.league.is_some())
            .cloned()
            .collect(),
    );
    let covered = of_policy(policy);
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
        places: Places::default(),
        plans: Places(plans),
    };
    needed.refused(format!("{none}; {fetched}"))
}

#[cfg(test)]
#[path = "../unit/tests/place.rs"]
mod tests;
