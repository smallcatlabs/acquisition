//! The one reader of a count's route (invariant 4 of the surface; C105,
//! a count accounts for every matching item; C93, a term's four counts
//! split its scope): a count's route returns exactly what it counted.
//! A test that wants a count's items, or their number, follows its route
//! here, read back as the crate reads one
//! (`acquisition_search::answer::Asked`, through [`read_back`]) and asked
//! for every row, its limit its count; one that reads more of the
//! route's answer than its ids asks the request itself.
//!
//! The rule is held where a test calls this and in the generated
//! properties, never in the tests' door (`common::answer`). Two counts
//! cannot be read from there: under all realms a vocabulary row's route
//! names one realm, which the door's corpus of every realm refuses
//! ([`members`] loads the realm a route names), and a kind outside a
//! closed list is counted with no route and says what it `needs`. And a
//! followed route is an answer held to its fresh reading in its turn:
//! with every route of every answer followed, the time summed over the
//! crate's tests was more than a third longer.

use std::collections::{BTreeSet, HashMap};

use acquisition_search::Corpus;
use acquisition_search::answer::{Asked, Shape};
use acquisition_store::{Annotations, FactsWriter, Store};
use serde_json::Value;

use super::{load, load_with, read_back};

pub type Ids = BTreeSet<String>;

/// The routes already followed, by the request each was read as.
pub type Followed = HashMap<String, Ids>;

pub const FOUR: [&str; 4] = ["matched", "failed", "lacked", "undecided"];

/// The ids a count's route returns, every row of it; none for a count of
/// none that carries no route. An error names the route: one that does
/// not read or is refused, one that returns other than its count (what
/// the crate's own reading says `before`), a count with no route.
pub fn followed(corpus: &Corpus, counted: &Value, seen: &mut Followed) -> Result<Ids, String> {
    let Some((n, _)) = expected(counted)? else {
        return Ok(Ids::new());
    };
    if counted["denominator"] != "scope" {
        return Err(format!("a route counts a part of no scope: {counted}"));
    }
    let mut asked = Asked::read(counted).map_err(|e| format!("route refused: {counted}: {e:?}"))?;
    let Shape::Rows(rows) = &mut asked.request.view.shape else {
        return Err(format!("a route that asks for no rows: {counted}"));
    };
    rows.limit = Some(n);
    let key = serde_json::to_string(&asked.request).map_err(|e| e.to_string())?;
    if let Some(ids) = seen.get(&key) {
        return Ok(ids.clone());
    }
    let routed = read_back(corpus, &asked)
        .map_err(|e| format!("route refused: {counted}: {}", e.to_json()))?;
    let ids: Ids = routed.rows.iter().map(|row| row.id.clone()).collect();
    let returned = [routed.total.matched, routed.rows.len(), ids.len()];
    if routed.before.is_some() || returned != [n; 3] {
        return Err(format!(
            "route count mismatch: {} matched and {} rows of {} items, where it counted {n}: {counted}",
            routed.total.matched,
            routed.rows.len(),
            ids.len(),
        ));
    }
    seen.insert(key, ids.clone());
    Ok(ids)
}

/// The number a count's route is to return, and the realm it names, as
/// every route does; none for a count of none, which carries no route.
fn expected(counted: &Value) -> Result<Option<(usize, &str)>, String> {
    let n = counted["count"]
        .as_u64()
        .ok_or_else(|| format!("not a count: {counted}"))? as usize;
    match (counted.get("request"), n) {
        (Some(_), 0) => Err(format!("a count of none with a route: {counted}")),
        (Some(request), n) => match request["scope"]["realm"].as_str() {
            Some(realm) => Ok(Some((n, realm))),
            None => Err(format!("a route that names no realm: {counted}")),
        },
        (None, 0) => Ok(None),
        (None, _) => Err(format!("a count with no route: {counted}")),
    }
}

/// Each term's four routes ([`FOUR`]), followed ([`followed`]) and apart
/// from one another.
pub fn fours(
    corpus: &Corpus,
    answer: &Value,
    seen: &mut Followed,
) -> Result<Vec<[Ids; 4]>, String> {
    let terms = answer["terms"].as_array().ok_or("no terms block")?;
    let mut fours = Vec::new();
    for term in terms {
        let mut four = FOUR.map(|_| Ids::new());
        for (at, kind) in FOUR.into_iter().enumerate() {
            four[at] = followed(corpus, &term[kind], seen)?;
            if four[..at].iter().any(|other| !other.is_disjoint(&four[at])) {
                return Err(format!("term routes overlap at {kind}: {term}"));
            }
        }
        fours.push(four);
    }
    Ok(fours)
}

/// Every count an answer carries, followed ([`followed`]), and each
/// term's four routes apart ([`fours`]); with a `scope`, each route
/// inside it and each term's four the whole of it, of one term at least.
pub fn held(
    corpus: &Corpus,
    answer: &Value,
    scope: Option<&Ids>,
    seen: &mut Followed,
) -> Result<(), String> {
    fn walk(
        corpus: &Corpus,
        value: &Value,
        scope: Option<&Ids>,
        seen: &mut Followed,
    ) -> Result<(), String> {
        if value.get("count").is_some() {
            let ids = followed(corpus, value, seen)?;
            if scope.is_some_and(|scope| !ids.is_subset(scope)) {
                return Err(format!("route leaves scope: {value}: {ids:?}"));
            }
        }
        match value {
            Value::Object(fields) => fields
                .values()
                .try_for_each(|child| walk(corpus, child, scope, seen)),
            Value::Array(children) => children
                .iter()
                .try_for_each(|child| walk(corpus, child, scope, seen)),
            _ => Ok(()),
        }
    }
    walk(corpus, answer, scope, seen)?;
    let fours = fours(corpus, answer, seen)?;
    let Some(scope) = scope else { return Ok(()) };
    // a scope no term splits is a scope unchecked: the property is never
    // held of nothing
    if fours.is_empty() {
        return Err(format!("no terms split the scope: {answer}"));
    }
    for (four, term) in fours
        .iter()
        .zip(answer["terms"].as_array().into_iter().flatten())
    {
        let all: Ids = four.iter().flatten().cloned().collect();
        if all != *scope {
            return Err(format!(
                "term routes do not cover scope: {term}: {all:?} != {scope:?}"
            ));
        }
    }
    Ok(())
}

/// Where a route is read: a corpus, or a store — with the intent beside
/// it where a test wrote one — loaded over the realm the route names.
pub trait Read {
    fn read<T>(&self, realm: Option<&str>, then: impl FnOnce(&Corpus) -> T) -> T;
}

impl Read for Corpus {
    fn read<T>(&self, _: Option<&str>, then: impl FnOnce(&Corpus) -> T) -> T {
        then(self)
    }
}

impl Read for Store {
    fn read<T>(&self, realm: Option<&str>, then: impl FnOnce(&Corpus) -> T) -> T {
        then(&load(self, realm))
    }
}

impl Read for FactsWriter {
    fn read<T>(&self, realm: Option<&str>, then: impl FnOnce(&Corpus) -> T) -> T {
        Store::read(self, realm, then)
    }
}

impl Read for (&FactsWriter, &Annotations) {
    fn read<T>(&self, realm: Option<&str>, then: impl FnOnce(&Corpus) -> T) -> T {
        then(&load_with(self.0, self.1, realm))
    }
}

/// [`followed`] where a test holds it: the ids, or the test fails.
pub fn members(at: &impl Read, counted: &Value) -> Ids {
    // no route, nothing to read: a store of two realms loads over neither
    let Some((_, realm)) = expected(counted).unwrap_or_else(|e| panic!("{e}")) else {
        return Ids::new();
    };
    at.read(Some(realm), |corpus| {
        followed(corpus, counted, &mut Followed::new()).unwrap_or_else(|e| panic!("{e}"))
    })
}

/// [`fours`] of one term where a test holds it: its four, or the test
/// fails.
pub fn split(at: &impl Read, term: &Value) -> [Ids; 4] {
    let realm = FOUR
        .iter()
        .find_map(|kind| term[kind]["request"]["scope"]["realm"].as_str());
    let terms = serde_json::json!({ "terms": [term] });
    at.read(realm, |corpus| fours(corpus, &terms, &mut Followed::new()))
        .unwrap_or_else(|e| panic!("{e}"))
        .remove(0)
}

/// [`held`] of an answer whose scope a test knows: every route inside
/// `scope`, and each term's four the whole of it, or the test fails.
pub fn partitioned(at: &impl Read, answer: &Value, scope: &[&str]) {
    at.read(answer["scope"]["realm"].as_str(), |corpus| {
        held(corpus, answer, Some(&set(scope)), &mut Followed::new())
            .unwrap_or_else(|e| panic!("{e}"))
    })
}

pub fn set(ids: &[&str]) -> Ids {
    ids.iter().map(|id| id.to_string()).collect()
}
