//! The characters on record as one document (C149, every answer one
//! object, its lists counted beside their rows; C53, the read economy):
//! the counts the CLI's footer prints, made over every character the
//! selection holds, then the rows the request asked for — ten, more or
//! fewer on `limit`, every one on `expand` — and how many it left out.
//! One maker for `acq store characters` (its text and `--json`), the
//! MCP's `characters` (C46); its counts are the places document's too
//! (`acquisition_search::places`).
//!
//! The rows are the store's own (`CharacterRow`), in the store's order
//! (by realm, then league, then level, highest first, then name), so the
//! ten are the highest-level characters of the first league listed. A
//! count's words are C146's: each says what it counts, on every surface
//! (the CLI's footer, these fields' docs, and the MCP's `describe` entry
//! `character counts`).
//!
//! A [`Selection`] cuts the characters before they are counted, as the
//! realm and the league do. Its filter is the store's one, which a refresh
//! request reads too, so what is counted under a filter is what a refresh
//! under it selects (C241).

use acquisition_search::places::CharacterCounts;
use std::collections::BTreeSet;

use acquisition_store::CharacterRow;
use acquisition_store::age::Age;
use acquisition_store::bound::bounded;
use acquisition_store::filter::CharacterFilter;
use serde::Serialize;

/// Which characters of the realm and league asked are counted and listed:
/// those a filter chooses, of an age, or both; empty, every one. Under
/// either, a character of no league is in none
/// ([`CharacterFilter::choose`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    pub filter: CharacterFilter,
    pub age: Option<Age>,
}

/// The filter's words and the age's two, as the request gives them, each
/// absent where it is not given.
impl Serialize for Selection {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        acquisition_search::chosen::Chosen::new(&self.filter, self.age).serialize(s)
    }
}

impl Selection {
    pub fn is_empty(&self) -> bool {
        self.filter.is_empty() && self.age.is_none()
    }

    fn keep(&self, rows: Vec<CharacterRow>, now: i64) -> Vec<CharacterRow> {
        if self.is_empty() {
            return rows;
        }
        // an id is one character's in one realm
        let key = |c: &CharacterRow| (c.realm.clone(), c.id.clone());
        let chosen: BTreeSet<_> = self
            .filter
            .choose(&rows)
            .into_iter()
            .filter(|c| self.age.is_none_or(|age| age.takes(c.fetched_at, now)))
            .map(key)
            .collect();
        rows.into_iter()
            .filter(|c| chosen.contains(&key(c)))
            .collect()
    }

    /// The selection in words, for a line of text: `never-fetched Witch
    /// characters`.
    pub fn words(&self) -> String {
        acquisition_search::chosen::characters_said(&self.filter, self.age)
    }
}

/// The characters a selection holds, counted, then listed.
#[derive(Clone, Debug, Serialize)]
pub struct Characters {
    /// The realm asked about, when one was; every realm otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub realm: Option<String>,
    /// The league asked about, when one was; every league otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    /// The filter and the age asked, where one was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection: Option<Selection>,
    /// The counts, over every character the selection holds
    /// (`acquisition_search::places::CharacterCounts`, the places
    /// document's counter too).
    #[serde(flatten)]
    pub counts: CharacterCounts,
    /// The characters listed: ten, the request's `limit`, or every one
    /// under its `expand`, in the store's order.
    pub rows: Vec<CharacterRow>,
    /// The characters not in `rows`.
    pub left_out: usize,
    /// What lists them all: the request's `expand` (its `limit` lists
    /// more).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
}

impl Characters {
    /// The selection's characters, as the store lists them, counted whole
    /// and then cut by the read economy's one rule (C53), each listed
    /// row's listing and fetch said as ages at `now`, the answer's time.
    pub fn of(
        realm: Option<&str>,
        league: Option<&str>,
        rows: Vec<CharacterRow>,
        select: &Selection,
        limit: Option<usize>,
        expand: bool,
        now: i64,
    ) -> Characters {
        let rows = select.keep(rows, now);
        let counts = CharacterCounts::of(&rows);
        let (rows, left_out) = bounded(rows, limit, expand);
        let rows = rows.into_iter().map(|row| row.aged(now)).collect();
        Characters {
            realm: realm.map(str::to_string),
            league: league.map(str::to_string),
            selection: (!select.is_empty()).then(|| select.clone()),
            counts,
            rows,
            left_out,
            left_out_needs: (left_out > 0).then_some("expand"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_store::bound::LISTED;

    /// The answer's time the documents here are made at (C53: an age
    /// under test is made from a time given, never the clock).
    const NOW: i64 = 2 * 3600 + 1;

    fn character(n: usize, fetched: bool, items: i64) -> CharacterRow {
        CharacterRow {
            id: format!("c{n:02}"),
            name: format!("Exile{n}"),
            realm: "pc".into(),
            league: Some("Standard".into()),
            class: None,
            level: Some(90),
            listed_at: Some(1),
            listed_at_age: None,
            fetched_at: fetched.then_some(2),
            fetched_at_age: None,
            item_count: items,
            fetched_items: fetched.then_some(items),
            gone: false,
        }
    }

    /// Counts made by eye from a bare array of 65 rows go wrong (C149): the
    /// counts stand whole beside the ten rows, the ones the footer prints.
    #[test]
    fn c149_characters_are_counted_whole_beside_ten_rows() {
        // 65 characters: 50 fetched, 45 of them with 3 items each and 5
        // fetched empty, and 15 never fetched
        let rows: Vec<CharacterRow> = (0..65)
            .map(|n| match n {
                0..45 => character(n, true, 3),
                45..50 => character(n, true, 0),
                _ => character(n, false, 0),
            })
            .collect();
        let every = Selection::default();
        let listed = Characters::of(
            None,
            Some("Standard"),
            rows.clone(),
            &every,
            None,
            false,
            NOW,
        );
        assert_eq!(listed.counts.characters, 65);
        assert_eq!(listed.counts.fetched, 50);
        assert_eq!(listed.counts.empty_bodies, 5);
        assert_eq!(listed.counts.never_fetched, 15);
        assert_eq!(listed.counts.items, 135);
        assert_eq!(listed.rows.len(), LISTED);
        assert_eq!(listed.rows[0].id, "c00", "the store's order, its head kept");
        assert_eq!(listed.left_out, 65 - LISTED);
        assert_eq!(listed.left_out_needs, Some("expand"));
        let doc = serde_json::to_value(&listed).unwrap();
        assert!(doc.is_object(), "{doc}");
        assert_eq!(doc["league"], "Standard");
        assert!(
            doc.get("realm").is_none(),
            "an unasked realm is absent: {doc}"
        );

        let more = Characters::of(None, None, rows.clone(), &every, Some(20), false, NOW);
        assert_eq!((more.rows.len(), more.left_out), (20, 45));
        let none = Characters::of(None, None, rows.clone(), &every, Some(0), false, NOW);
        assert_eq!(
            (none.rows.len(), none.left_out, none.counts.characters),
            (0, 65, 65)
        );
        let all = Characters::of(None, None, rows, &every, None, true, NOW);
        assert_eq!((all.rows.len(), all.left_out), (65, 0));
        assert_eq!(all.left_out_needs, None);
    }

    /// C53 (an age the text prints stands in words beside its epoch,
    /// made at the answer's own time): a listed character says its
    /// listing and its fetch as the CLI's columns do, `never` beside a
    /// null, under each epoch's name and `_age`.
    #[test]
    fn c53_a_listed_character_says_its_listing_and_fetch_as_ages() {
        let rows = vec![character(0, true, 3), character(1, false, 0)];
        let every = Selection::default();
        let listed = Characters::of(None, None, rows, &every, None, false, NOW);
        let doc = serde_json::to_value(&listed).unwrap();
        let fetched = &doc["rows"][0];
        assert_eq!(fetched["listed_at"], 1);
        assert_eq!(fetched["listed_at_age"], "2h ago", "{doc}");
        assert_eq!(fetched["fetched_at"], 2);
        assert_eq!(fetched["fetched_at_age"], "1h ago", "{doc}");
        let never = &doc["rows"][1];
        assert_eq!(never["fetched_at"], serde_json::Value::Null);
        assert_eq!(never["fetched_at_age"], "never", "{doc}");
    }

    /// C241: a filter and an age cut the characters before they are
    /// counted, the document says them, and one of no league is in none.
    #[test]
    fn a_choice_of_characters_is_counted_whole_and_said() {
        let of_class = |n: usize, class: Option<&str>, league: Option<&str>| CharacterRow {
            class: class.map(str::to_string),
            league: league.map(str::to_string),
            ..character(n, n.is_multiple_of(2), 1)
        };
        let league = Some("Standard");
        let rows = vec![
            of_class(0, Some("Witch"), league),
            of_class(1, Some("Witch"), league),
            of_class(2, Some("Ranger"), league),
            of_class(3, None, league),
            of_class(4, Some("Witch"), None),
        ];
        let of = |filter: CharacterFilter, age: Option<Age>| {
            let select = Selection { filter, age };
            let rows = rows.clone();
            let listed = Characters::of(None, None, rows, &select, Some(0), false, NOW);
            let doc = serde_json::to_value(&listed).unwrap();
            (listed.counts.characters, doc["selection"].clone())
        };
        let witches = || CharacterFilter {
            class: acquisition_store::filter::Words::new(["witch"]),
            ..CharacterFilter::default()
        };
        assert_eq!(
            of(witches(), None),
            (2, (serde_json::json!({ "class": "witch" })))
        );
        assert_eq!(
            of(witches(), Some(Age::NeverFetched)),
            (
                1,
                (serde_json::json!({ "class": "witch", "never_fetched": true }))
            )
        );
        let all = CharacterFilter::default();
        assert_eq!(
            of(all.clone(), Some(Age::OlderThan(60))),
            (4, (serde_json::json!({ "older_than": 60 })))
        );
        assert_eq!(of(all, None), (5, serde_json::Value::Null));
    }
}
