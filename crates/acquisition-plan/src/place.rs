//! The place a request is answered in where it leaves the realm or the
//! league unnamed: one resolver (C46, shared semantics) and its refusal.
//!
//! C235, the unnamed place: a place is a realm and a league together.
//! What is named is read as named and never changed by an offer; what is
//! unnamed is the only one held, else the request is refused with each
//! place that fits (`find`). No default stands behind it.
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
//! A character the listing gave no league is in no place (C61), and still
//! holds its realm.

use acquisition_protocol::realm::Realm;
use acquisition_store::{Selector, Store};
use anyhow::{Context as _, Result};
use serde::Serialize;

use crate::SyncPolicy;
use crate::pricing::{Refused, RefusedKind};

/// One place held, with what holds it: its live tabs and characters on
/// disk, and whether the sync policy names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Place {
    pub realm: Realm,
    /// None for a whole realm (a request that takes no league), and for a
    /// realm's characters with no league.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    pub tabs: i64,
    pub characters: i64,
    pub named: bool,
}

impl Place {
    /// A place nothing is counted of yet.
    pub(crate) fn at(realm: Realm, league: Option<&str>) -> Place {
        Place {
            realm,
            league: league.map(str::to_string),
            tabs: 0,
            characters: 0,
            named: false,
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

    /// What holds it, in words: `3 tabs, 1 character, named by the sync
    /// policy`; empty where nothing does.
    fn holds(&self) -> String {
        let count = |n: i64, one: &str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {one}s")),
        };
        [
            count(self.tabs, "tab"),
            count(self.characters, "character"),
            self.named.then(|| "named by the sync policy".to_string()),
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
                held.named |= place.named;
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
/// league order, each beside whether `policy` names it.
pub(crate) fn of_facts(store: &Store, policy: Option<&SyncPolicy>) -> Result<Vec<Place>> {
    let mut places = Vec::new();
    for realm in Realm::ALL {
        let held = store
            .leagues_held(realm.as_str())
            .context("reading the leagues the facts hold")?;
        places.extend(held.into_iter().map(|row| {
            Place {
                realm,
                named: row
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

/// A request refused for the realm or the league it leaves unnamed: the
/// places that fit and its ways on, which the verbs spell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceNeeded {
    /// `several_places` where several fit, `refused` where none does.
    pub kind: &'static str,
    /// What a command names the account by (#479), which each way carries.
    pub account: Selector,
    /// Every place that fits, uncut; none under `refused`.
    pub places: Vec<Place>,
    pub ways: Vec<(PlaceWay, String)>,
}

/// A way on from [`PlaceNeeded`]; its words stand beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceWay {
    /// The same request with this realm, and this league where it takes
    /// one, filled in.
    Fill(Realm, Option<String>),
    /// The refresh plan of a place the policy names.
    Plan(Realm, String),
    /// The sync policy shown, with every league on disk under `every`.
    Policy { every: bool },
}

/// `places` as words list them (C53): the first ten, the rest counted.
pub(crate) fn listed(places: &[Place]) -> String {
    let said = places.iter().map(Place::said).collect();
    let (shown, left) = acquisition_store::bound::bounded(said, None, false);
    match left {
        0 => shown.join(", "),
        n => format!("{}, and {n} more", shown.join(", ")),
    }
}

/// The refusal of a request that several places fit, in the request's own
/// words (C143): the places, and the field that names one. `target` is
/// what they hold, where it narrowed them. Ten are offered, then the
/// listing that has the rest (C53).
pub(crate) fn several(
    realm: Option<Realm>,
    league: Option<&str>,
    target: Option<&str>,
    places: Vec<Place>,
    account: &Selector,
) -> anyhow::Error {
    let whole_realms = places.iter().all(|p| p.league.is_none());
    let league_unheld = places.iter().all(|p| p.holds().is_empty());
    let held = match (target, league) {
        (Some(target), _) => format!("{target} is held in several places"),
        // each is that league in a realm held: the realms are the choice
        (None, Some(league)) if league_unheld => {
            format!("no realm held has the league {league}, and several are held")
        }
        _ if whole_realms => "several realms are held".to_string(),
        _ => "several places are held".to_string(),
    };
    let names = match (realm, league) {
        (Some(_), _) => "`league` names one",
        (None, None) if !whole_realms => "`realm` and `league` name one",
        (None, _) => "`realm` names one",
    };
    let message = format!("{held} ({}): {names}", listed(&places));
    let (offered, left_out) = acquisition_store::bound::bounded(places.clone(), None, false);
    let mut ways: Vec<(PlaceWay, String)> = offered
        .into_iter()
        .map(|place| {
            let says = match place.holds() {
                held if held.is_empty() => format!("the same request in {}", place.said()),
                held => format!("the same request in {} ({held})", place.said()),
            };
            (PlaceWay::Fill(place.realm, place.league), says)
        })
        .collect();
    if left_out > 0 {
        ways.push((
            PlaceWay::Policy { every: true },
            "every league on disk, by realm, beside the sync policy".into(),
        ));
    }
    anyhow::Error::new(Refused {
        kind: RefusedKind::Place(Box::new(PlaceNeeded {
            kind: "several_places",
            account: account.clone(),
            places,
            ways,
        })),
        message,
    })
}

/// The refusal of a read that no place held fits. Where places are held,
/// what is named agrees with none: they are said, and no request that
/// changes it is offered. Where none is, what fills the store is: the
/// refresh plan of each place `policy` names, or the policy.
pub(crate) fn nothing(
    realm: Option<Realm>,
    held: &[Place],
    policy: Option<&SyncPolicy>,
    account: &Selector,
) -> anyhow::Error {
    let held: Vec<Place> = held
        .iter()
        .filter(|p| p.league.is_some())
        .cloned()
        .collect();
    let (message, ways) = match (realm, held.is_empty()) {
        (Some(realm), false) => (
            format!(
                "no league is held in {realm} (held: {}): `league` names one to read there",
                listed(&held)
            ),
            Vec::new(),
        ),
        _ => {
            let named: Vec<(PlaceWay, String)> = policy
                .iter()
                .flat_map(|p| &p.realms)
                .filter(|(r, _)| realm.is_none_or(|named| named == **r))
                .flat_map(|(realm, held)| held.leagues.keys().map(|league| (*realm, league)))
                .map(|(realm, league)| {
                    (
                        PlaceWay::Plan(realm, league.clone()),
                        format!("the plan of {realm} {league}, which the policy covers"),
                    )
                })
                .collect();
            let (mut ways, left_out) = acquisition_store::bound::bounded(named, None, false);
            if ways.is_empty() || left_out > 0 {
                ways.push((
                    PlaceWay::Policy { every: false },
                    "the sync policy, which names the leagues to keep".into(),
                ));
            }
            (
                "the store holds no league to read: the sync policy names the leagues to keep, \
                 and a refresh of a league it names fetches it"
                    .to_string(),
                ways,
            )
        }
    };
    anyhow::Error::new(Refused {
        kind: RefusedKind::Place(Box::new(PlaceNeeded {
            kind: "refused",
            account: account.clone(),
            places: Vec::new(),
            ways,
        })),
        message,
    })
}

#[cfg(test)]
#[path = "../unit/tests/place.rs"]
mod tests;
