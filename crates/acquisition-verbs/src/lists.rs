//! What a list verb's filter and age words ask, read once for every
//! frontend (C241, a list under a filter is its refresh): a list takes the
//! words a refresh request takes and refuses what a request refuses, in
//! the request's own sentences, so an agent that turns one into the other
//! meets no second rule.

use acquisition_plan::{FacetWords, PlanError, RefreshRequest, RequestWords};
use acquisition_search::tabs;
use acquisition_store::filter::{CharacterFilter, TabFilter};

use crate::characters;
use crate::fault::Fault;

/// Which tabs `acq tabs` lists: `filter` and the two age words as they
/// were given. An empty value of a word and both ages at once are refused
/// as a refresh request's are ([`acquisition_plan::RequestError`]).
pub fn tabs_asked(
    filter: TabFilter,
    older_than: Option<u32>,
    never_fetched: bool,
) -> Result<tabs::Selection, Fault> {
    let words = filter.clone();
    let words = FacetWords {
        kind: words.kind,
        name: words.name,
        folder: words.folder,
        not_type: words.not_type,
        not_name: words.not_name,
        not_folder: words.not_folder,
        ..FacetWords::default()
    };
    let request = read(RequestWords {
        tabs: Some(words),
        older_than,
        never_fetched,
        ..RequestWords::default()
    })?;
    let age = request.age();
    Ok(tabs::Selection { filter, age })
}

/// Which characters `acq store characters` lists, the same way.
pub fn characters_asked(
    filter: CharacterFilter,
    older_than: Option<u32>,
    never_fetched: bool,
) -> Result<characters::Selection, Fault> {
    let words = filter.clone();
    let words = FacetWords {
        class: words.class,
        name: words.name,
        not_class: words.not_class,
        not_name: words.not_name,
        ..FacetWords::default()
    };
    let request = read(RequestWords {
        characters: Some(words),
        older_than,
        never_fetched,
        ..RequestWords::default()
    })?;
    let age = request.age();
    Ok(characters::Selection { filter, age })
}

fn read(words: RequestWords) -> Result<RefreshRequest, Fault> {
    RefreshRequest::read(words).map_err(|refused| Fault::Plan(PlanError::Request(refused)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_store::age::Age;
    use acquisition_store::filter::Words;

    /// A list's words are read as a request's: every filter word is kept
    /// as it was given, and what a request refuses a list refuses in the
    /// request's words.
    #[test]
    fn a_lists_words_are_a_requests() {
        let word = |value: &str| Words::new([value]);
        let filter = TabFilter {
            kind: word("a"),
            name: word("b"),
            folder: word("c"),
            not_type: word("d"),
            not_name: word("e"),
            not_folder: word("f"),
        };
        let asked = tabs_asked(filter.clone(), Some(60), false).unwrap();
        assert_eq!(asked.filter, filter);
        assert_eq!(asked.age, Some(Age::OlderThan(60)));
        let filter = CharacterFilter {
            class: word("a"),
            name: word("b"),
            not_class: word("c"),
            not_name: word("d"),
        };
        let asked = characters_asked(filter.clone(), None, true).unwrap();
        assert_eq!(asked.filter, filter);
        assert_eq!(asked.age, Some(Age::NeverFetched));
        assert!(
            tabs_asked(TabFilter::default(), None, false)
                .unwrap()
                .is_empty()
        );

        let empties = |name: &str| TabFilter {
            kind: Words::new((name == "type").then_some("")),
            name: Words::new((name == "name").then_some("")),
            folder: Words::new((name == "folder").then_some("")),
            not_type: Words::new((name == "not_type").then_some("")),
            not_name: Words::new((name == "not_name").then_some("")),
            not_folder: Words::new((name == "not_folder").then_some("")),
        };
        for name in [
            "type",
            "name",
            "folder",
            "not_type",
            "not_name",
            "not_folder",
        ] {
            let refused = tabs_asked(empties(name), None, false).unwrap_err();
            assert!(
                refused.to_string().contains(&format!("`{name}`")),
                "{refused}"
            );
        }
        let empties = |name: &str| CharacterFilter {
            class: Words::new((name == "class").then_some("")),
            name: Words::new((name == "name").then_some("")),
            not_class: Words::new((name == "not_class").then_some("")),
            not_name: Words::new((name == "not_name").then_some("")),
        };
        for name in ["class", "name", "not_class", "not_name"] {
            let refused = characters_asked(empties(name), None, false).unwrap_err();
            assert!(
                refused.to_string().contains(&format!("`{name}`")),
                "{refused}"
            );
        }
        let both = tabs_asked(TabFilter::default(), Some(60), true).unwrap_err();
        assert_eq!(both.kind(), "refused");
        let both = both.to_string();
        assert!(
            both.contains("`older_than`") && both.contains("`never_fetched`"),
            "{both}"
        );
    }
}
