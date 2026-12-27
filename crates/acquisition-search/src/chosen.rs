//! What a list or a refresh was asked to choose by, said: a filter's
//! words and an age, as one object in a document and as one phrase in a
//! line of text. One maker for the tabs' list ([`crate::tabs`]), the
//! characters' list and a refresh request's words, whose filters are the
//! store's one (`acquisition_store::filter`, C241), so each says the same
//! choice alike.

use acquisition_store::age::{Age, window};
use acquisition_store::filter::{CharacterFilter, TabFilter, Words};
use serde::Serialize;

/// A filter and an age as a document says them: the filter's words, one
/// value a string and several a list, then `older_than` in seconds or
/// `never_fetched`, each absent where it was not asked.
#[derive(Serialize)]
pub struct Chosen<'a, F> {
    #[serde(flatten)]
    filter: &'a F,
    #[serde(skip_serializing_if = "Option::is_none")]
    older_than: Option<u32>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    never_fetched: bool,
}

impl<'a, F> Chosen<'a, F> {
    pub fn new(filter: &'a F, age: Option<Age>) -> Chosen<'a, F> {
        let (older_than, never_fetched) = Age::words(age);
        Chosen {
            filter,
            older_than,
            never_fetched,
        }
    }
}

/// The tabs a filter and an age choose: `never-fetched UniqueStash tabs`,
/// `tabs, not MapStash or UniqueStash, name containing "sale"`.
pub fn tabs_said(filter: &TabFilter, age: Option<Age>) -> String {
    let texts = [
        ("name containing", &filter.name),
        ("in a folder whose name contains", &filter.folder),
        ("name not containing", &filter.not_name),
        ("not in a folder whose name contains", &filter.not_folder),
    ];
    said("tabs", &filter.kind, &filter.not_type, &texts, age)
}

/// The characters they choose: `Witch characters fetched longer ago than
/// 6h, or never`.
pub fn characters_said(filter: &CharacterFilter, age: Option<Age>) -> String {
    let texts = [
        ("name containing", &filter.name),
        ("name not containing", &filter.not_name),
    ];
    said("characters", &filter.class, &filter.not_class, &texts, age)
}

/// `kinds`, matched whole, stand as they were typed; a contained text is
/// quoted.
fn said(
    noun: &str,
    kinds: &Words,
    not_kinds: &Words,
    texts: &[(&str, &Words)],
    age: Option<Age>,
) -> String {
    let mut out = String::new();
    if age == Some(Age::NeverFetched) {
        out.push_str("never-fetched ");
    }
    if !kinds.is_empty() {
        out.push_str(&format!("{} ", kinds.values().join(" or ")));
    }
    out.push_str(noun);
    if let Some(Age::OlderThan(seconds)) = age {
        let older = window(seconds);
        out.push_str(&format!(" fetched longer ago than {older}, or never"));
    }
    if !not_kinds.is_empty() {
        out.push_str(&format!(", not {}", not_kinds.values().join(" or ")));
    }
    for (what, texts) in texts.iter().filter(|(_, texts)| !texts.is_empty()) {
        let quoted: Vec<String> = texts.values().iter().map(|t| format!("{t:?}")).collect();
        out.push_str(&format!(", {what} {}", quoted.join(" or ")));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each word a filter or an age has is said, once, and none that was
    /// not asked.
    #[test]
    fn a_choice_is_said_by_every_word_it_has() {
        let words = |values: &[&str]| Words::new(values.iter().copied());
        let every = TabFilter {
            kind: words(&["QuadStash", "PremiumStash"]),
            name: words(&["sale"]),
            folder: words(&["old", "new"]),
            not_type: words(&["MapStash", "UniqueStash"]),
            not_name: words(&["dump"]),
            not_folder: words(&["x"]),
        };
        assert_eq!(
            tabs_said(&every, Some(Age::OlderThan(5_400))),
            "QuadStash or PremiumStash tabs fetched longer ago than 90m, or never, \
             not MapStash or UniqueStash, name containing \"sale\", \
             in a folder whose name contains \"old\" or \"new\", \
             name not containing \"dump\", not in a folder whose name contains \"x\""
        );
        assert_eq!(tabs_said(&TabFilter::default(), None), "tabs");
        let some = CharacterFilter {
            class: words(&["Witch"]),
            not_class: words(&["Ranger"]),
            name: words(&["a"]),
            not_name: words(&["b"]),
        };
        assert_eq!(
            characters_said(&some, Some(Age::NeverFetched)),
            "never-fetched Witch characters, not Ranger, name containing \"a\", \
             name not containing \"b\""
        );
    }
}
