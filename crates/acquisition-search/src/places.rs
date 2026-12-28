//! A league's places as the desktop window lists them: its stash tabs as
//! a tree in stash order, then its characters in the store's order, each
//! with its store row, the items lying in it and whether what it holds is
//! still to come.
//!
//! A frontend that holds the corpus holds a league's places too
//! ([`HeldPlaces`]), read at the corpus's basis (C98), and is refused over
//! a corpus of any other, so no frontend sums a tree over a corpus the
//! places are not of (C46).
//!
//! The tree is the store's listing order nested: a folder holds its tabs,
//! a map or unique tab its pages. A page whose tab the store does not
//! hold stands at the top, a page still.
//!
//! Asked a query, every place still stands in the tree, its `own` the
//! query's matches lying in it and `listed` where it holds a match or a
//! listed place. A tab's own are beside its pages', which are theirs.

use std::collections::HashMap;
use std::sync::Arc;

use acquisition_plan::shop::{StashNumber, numbered};
use acquisition_store::filter::{ListedCharacter as _, Standing, TabRows, holds_pages};
use acquisition_store::{Annotations, CharacterRow, Store, TabRow};
use serde::Serialize;

use crate::answer::{Membership, QueryInput, Request, Rows, Scope, Shape, View};
use crate::corpus::{Basis, Corpus, Holder, Realm, moved, reread};
use crate::error::SearchError;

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

/// One place of a league.
#[derive(Debug, Clone)]
pub struct Place {
    pub place: Kind,
    pub row: Row,
    /// The items lying in the place itself, a tab's pages' not among
    /// them: the store's count, or under a query its matches.
    pub own: usize,
    /// Whether it holds a match or a listed place: unasked, every place.
    pub listed: bool,
    /// Whether what it holds is still to come, by the store's one reading
    /// of a tab and of a character (`acquisition_store::filter`).
    pub still_to_come: bool,
    /// A tab's number in the stash, from 1, as the website's stash view
    /// counts its tabs (`acquisition_plan::shop::numbered`); none for any
    /// other place, or a tab no listing gave an index.
    pub number: Option<usize>,
    /// The places it holds, in their order.
    pub places: Vec<Place>,
}

/// A place's store row.
#[derive(Debug, Clone)]
pub enum Row {
    Tab(TabRow),
    Character(CharacterRow),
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
}

/// `places` and every place under them, each before those it holds.
pub fn every(places: &[Place]) -> Vec<&Place> {
    places
        .iter()
        .flat_map(|place| [vec![place], every(&place.places)].concat())
        .collect()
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
    /// What `places` hold still to come, themselves and every place under
    /// them, listed under a query or not.
    pub fn of(places: &[Place]) -> ToCome {
        let mut to_come = ToCome::default();
        for place in every(places).iter().filter(|place| place.still_to_come) {
            match place.place {
                Kind::Folder => {}
                Kind::Tab => to_come.tabs += 1,
                Kind::Page => to_come.pages += 1,
                Kind::Character => to_come.characters += 1,
            }
        }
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

/// Where a league's places are read: the store, the intent its corpus is
/// priced by, and the holder of the corpus a query is answered over.
#[derive(Clone, Copy)]
pub struct Reading<'a> {
    pub store: &'a Store,
    pub intent: &'a Annotations,
    pub holder: &'a Holder,
}

/// A league's places as the store lists them, read at a corpus's basis
/// (`steady`) and held, so a holder of the corpus has them counted under
/// any query with no read of the store ([`HeldPlaces::asked`]). Of one
/// realm and of live items; the places and the basis they were read at
/// are one state.
#[derive(Debug, Clone)]
pub struct HeldPlaces {
    realm: String,
    basis: Basis,
    places: Vec<Place>,
    arrival: Arrival,
}

impl HeldPlaces {
    /// The league's stash tabs and its characters, at the basis of the
    /// holder's corpus of the realm's live items.
    pub fn read(at: Reading, realm: &str, league: &str) -> Result<HeldPlaces, SearchError> {
        let (corpus, (tabs, characters)) = steady(at, &live(realm), || {
            let tabs = at.store.tabs(realm, league);
            let characters = at.store.characters(Some(realm), Some(league));
            Ok((
                tabs.map_err(SearchError::Store)?,
                characters.map_err(SearchError::Store)?,
            ))
        })?;
        let mut places = tab_tree(&tabs);
        places.extend(characters.into_iter().map(|row| Place {
            place: Kind::Character,
            own: held(row.item_count),
            listed: true,
            still_to_come: row.still_to_come(),
            number: None,
            places: Vec::new(),
            row: Row::Character(row),
        }));
        let seen = |kind: &str, of: Option<&str>| {
            let mut listings = corpus.listings.iter();
            listings.any(|seen| {
                seen.realm == realm && seen.kind == kind && seen.league.as_deref() == of
            })
        };
        let every = every(&places);
        let of = |kind: Kind| every.iter().filter(move |place| place.place == kind);
        let arrival = Arrival {
            stash_seen: seen("stash", Some(league)),
            characters_seen: seen("character", None),
            tabs: of(Kind::Tab).count(),
            characters: of(Kind::Character).count(),
            gone: of(Kind::Character)
                .filter(|place| place.fetched_at().is_none() && !place.still_to_come)
                .count(),
            to_come: ToCome::of(&places),
        };
        Ok(HeldPlaces {
            realm: realm.to_string(),
            basis: corpus.basis.clone(),
            places,
            arrival,
        })
    }

    /// The basis the places were read at: the corpus
    /// [`HeldPlaces::asked`] takes is of it.
    pub fn basis(&self) -> &Basis {
        &self.basis
    }

    /// The league's places, the stash's and then the characters, asked
    /// nothing.
    pub fn places(&self) -> &[Place] {
        &self.places
    }

    /// How much of the league the store holds.
    pub fn arrival(&self) -> &Arrival {
        &self.arrival
    }

    /// The league's places, the stash's and then the characters, asked
    /// `query`'s text where there is one, counted over `corpus` with no
    /// read of the store by one evaluation of the query. A corpus of
    /// another basis than the places', of another realm, or holding more
    /// than the live items is refused, as an answer refuses a request
    /// naming them; so is a query the search refuses, as it refuses it.
    pub fn asked(&self, corpus: &Corpus, query: Option<&str>) -> Result<Vec<Place>, SearchError> {
        if corpus.membership != Membership::Live {
            return Err(SearchError::scope(
                "membership_mismatch",
                format!(
                    "a league's places count the live items, and this corpus holds membership `{}`",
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
        let mut places = self.places.clone();
        if let Some(text) = query {
            // where each match lies is all that is read of the answer: no
            // row and no order
            let request = Request {
                query: QueryInput {
                    text: Some(text.to_string()),
                    ..QueryInput::default()
                },
                view: View::from(Shape::Rows(Rows {
                    limit: Some(0),
                    sort: Some(crate::answer::PLACE_ORDER.to_string()),
                    ..Rows::default()
                })),
                ..live(&self.realm)
            };
            let (_, matches) = crate::answer::matched_at(corpus, &request)?;
            let mut lying: HashMap<At, usize> = HashMap::new();
            for at in matches {
                let place = corpus.item(at).place();
                let league = (place.kind() == "stash").then(|| place.league().unwrap_or(""));
                *lying.entry((place.id(), league)).or_default() += 1;
            }
            count(&mut places, &lying);
        }
        Ok(places)
    }
}

/// Where an item lies: the place's id, and a stash place's league as the
/// store spells it, none for a character's.
type At<'a> = (&'a str, Option<&'a str>);

/// Each place's `own` the matches `lying` in it, and each `listed` where
/// it holds one or a listed place.
fn count(places: &mut [Place], lying: &HashMap<At, usize>) {
    for place in places {
        count(&mut place.places, lying);
        let at: At = match &place.row {
            Row::Tab(tab) => (&tab.id, Some(&tab.league)),
            Row::Character(character) => (&character.id, None),
        };
        place.own = lying.get(&at).copied().unwrap_or(0);
        place.listed = place.own > 0 || place.places.iter().any(|held| held.listed);
    }
}

/// The store's count of the live items at a place.
fn held(item_count: i64) -> usize {
    usize::try_from(item_count).unwrap_or(0)
}

/// A request of `realm`'s live items.
fn live(realm: &str) -> Request {
    Request {
        scope: Scope {
            realm: Some(Realm::One(realm.to_string())),
            ..Scope::default()
        },
        ..Request::default()
    }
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

/// The tabs nested, each what the store's one reading of a league's rows
/// says it is ([`TabRows::standing`]): a row stands under its parent where
/// that is a listed folder or a tab that holds pages, else at the top.
fn tab_tree(rows: &[TabRow]) -> Vec<Place> {
    let among = TabRows::of(rows);
    let numbers = numbered(rows.iter().filter_map(|row| match among.standing(row) {
        Standing::Page { .. } | Standing::Orphan => None,
        standing => Some((
            row.idx?,
            row.id.as_str(),
            matches!(standing, Standing::Folder),
        )),
    }));
    let mut top = Vec::new();
    let mut under: HashMap<&str, Vec<Place>> = HashMap::new();
    for row in rows {
        let place = Place {
            place: match among.standing(row) {
                Standing::Folder => Kind::Folder,
                Standing::Tab { .. } => Kind::Tab,
                // a page whose tab is gone from the listing is a page still
                Standing::Page { .. } | Standing::Orphan => Kind::Page,
            },
            own: held(row.item_count),
            listed: true,
            still_to_come: among.still_to_come(row),
            number: match numbers.get(&row.id) {
                Some(StashNumber::Rank(number)) => Some(*number),
                Some(StashNumber::Invalid) | None => None,
            },
            places: Vec::new(),
            row: Row::Tab(row.clone()),
        };
        let parent = row.parent.as_deref().filter(|id| *id != row.id);
        match parent.filter(|id| {
            among.row(id).is_some_and(|parent| {
                holds_pages(&parent.r#type) || acquisition_store::is_folder_type(&parent.r#type)
            })
        }) {
            Some(parent) => under.entry(parent).or_default().push(place),
            None => top.push(place),
        }
    }
    fn nest(places: &mut [Place], under: &mut HashMap<&str, Vec<Place>>) {
        for place in places {
            place.places = under.remove(place.id()).unwrap_or_default();
            nest(&mut place.places, under);
        }
    }
    nest(&mut top, &mut under);
    top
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

    /// A league's tabs and characters are counted from one evaluation of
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
        let held = HeldPlaces::read(at, "pc", "Standard").unwrap();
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
            let league = held.asked(&corpus, query).unwrap();
            assert_eq!(
                EVALUATIONS.with(std::cell::Cell::get),
                evaluations,
                "{query:?}"
            );
            let own: Vec<_> = league.iter().map(|p| (p.id(), p.own)).collect();
            assert_eq!(own, [("t1", 2), ("c1", 0)], "{query:?}");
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
            let listing = reader.tabs("pc", "Standard").map_err(SearchError::Store)?;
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
            listing[0].item_count, 2,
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
