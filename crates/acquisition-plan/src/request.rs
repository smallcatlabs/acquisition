//! C240 (a refresh fetches what its request selects, and nothing stored
//! says what to fetch): the request a refresh is asked by, and its one
//! reading.
//!
//! A request has two facets, tabs and characters. Each is absent, names
//! its things by id, or chooses them by a filter over what a listing
//! carries (`acquisition_store::filter`, C241), where a filter with no
//! word chooses every one. It may ask for the pages of the map and unique
//! tabs it selects, and may give one age.
//!
//! [`RequestWords`] is a request as a surface gives it: a command's flags,
//! the MCP's `request`, a saved plan's `basis.request`. [`RefreshRequest`]
//! is made from one by [`RefreshRequest::read`] alone, which refuses what
//! no request means ([`RequestError`]), so every surface refuses alike and
//! a compile is never handed a request that says two things.

use acquisition_protocol::realm::{Family, Realm};
use acquisition_store::age::Age;
use acquisition_store::filter::{CharacterFilter, TabFilter, Words};
use serde::{Deserialize, Deserializer, Serialize};

/// A request as its words are given, before they are read: every word a
/// surface can say, those no request means among them, so that the
/// reading refuses them in its own words and never a parser's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct RequestWords {
    /// The tabs: absent, none are asked for.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    pub tabs: Option<FacetWords>,
    /// The characters, the same way.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    pub characters: Option<FacetWords>,
    /// The pages on record of each map or unique tab selected, with it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub pages: bool,
    /// An age: what was never fetched, or was fetched longer ago than
    /// this many seconds.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    pub older_than: Option<u32>,
    /// The other age: what was never fetched, alone.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub never_fetched: bool,
}

/// One facet's words: ids, or the words of a filter. The words of both
/// kinds stand here, a tab's and a character's, and the reading refuses
/// the other kind's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, remote = "Self")]
pub struct FacetWords {
    /// The things named, each by its GGG id. Absent, the filter chooses.
    #[serde(
        default,
        deserialize_with = "given",
        skip_serializing_if = "Option::is_none"
    )]
    pub ids: Option<Vec<String>>,
    #[serde(default, rename = "type", skip_serializing_if = "Words::is_empty")]
    pub kind: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub name: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub folder: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub class: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_type: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_name: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_folder: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_class: Words,
}

/// What is read from an object and from nothing else. Serde's derive
/// reads a struct from a list too, its fields in order and the missing
/// ones their defaults, so `[{}]` would say every tab and `[]` no word,
/// which chooses every one.
trait FromObject: Sized {
    /// What to write in its place, as a refusal says it.
    const OBJECT: &'static str;
    /// The derive's own reading.
    fn derived<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error>;
}

fn from_object<'de, T: FromObject, D: Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    struct Object<T>(std::marker::PhantomData<T>);
    impl<'de, T: FromObject> serde::de::Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(T::OBJECT)
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<T, A::Error> {
            T::derived(serde::de::value::MapAccessDeserializer::new(map))
        }
    }
    d.deserialize_any(Object(std::marker::PhantomData))
}

/// `remote = "Self"` leaves the derive's readings and writings as the
/// type's own functions, for the traits here to call.
macro_rules! read_from_an_object {
    ($words:ty, $object:literal) => {
        impl FromObject for $words {
            const OBJECT: &'static str = $object;
            fn derived<'de, D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                <$words>::deserialize(d)
            }
        }
        impl<'de> Deserialize<'de> for $words {
            fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                from_object(d)
            }
        }
        impl Serialize for $words {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                <$words>::serialize(self, s)
            }
        }
    };
}

read_from_an_object!(
    RequestWords,
    "an object naming `tabs`, `characters` or both, each an object, {} for every one"
);
read_from_an_object!(
    FacetWords,
    "an object holding `ids` or filter words, {} for every one"
);

/// A word that is given holds a value. Serde reads a null as the word
/// left out: no `ids` chooses by a filter of no word, so every one, and no
/// age fetches however fresh.
fn given<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<T>, D::Error> {
    match Option::deserialize(d)? {
        Some(value) => Ok(Some(value)),
        None => Err(serde::de::Error::custom(
            "null is no value: write one, or leave the word out",
        )),
    }
}

/// Which things of a facet a request selects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen<F> {
    /// Those named, each by its id: at least one.
    Ids(Vec<String>),
    /// Those a filter chooses; with no word, every one.
    Filter(F),
}

impl<F> Chosen<F> {
    /// The ids it names; none where a filter chooses.
    pub fn ids(&self) -> &[String] {
        match self {
            Chosen::Ids(ids) => ids,
            Chosen::Filter(_) => &[],
        }
    }
}

/// A facet of a request, as its refusals name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacetName {
    Tabs,
    Characters,
}

impl FacetName {
    fn said(self) -> &'static str {
        match self {
            FacetName::Tabs => "tabs",
            FacetName::Characters => "characters",
        }
    }
}

/// Why a request's words are not a request ([`RefreshRequest::read`]).
/// Each says what is wrong and what to change, in the words a document
/// names them by, or as a surface spells them ([`RequestError::said`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    /// Neither tabs nor characters.
    Nothing,
    /// A facet names its things by id beside these filter words.
    IdsBesideFilter {
        facet: FacetName,
        words: Vec<&'static str>,
    },
    /// A facet's `ids` is a list of none.
    NoIds { facet: FacetName },
    /// A word of the other kind: a character's among the tabs', or a
    /// tab's among the characters'.
    OtherKind {
        facet: FacetName,
        word: &'static str,
    },
    /// A filter word given an empty value, which says nothing to choose
    /// by: text every name contains, or a type or class no thing has.
    EmptyValue {
        facet: FacetName,
        word: &'static str,
    },
    /// Pages asked for, and no tabs.
    PagesWithoutTabs,
    /// Both ages.
    BothAges,
}

impl std::fmt::Display for RequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.said(&|word| format!("`{word}`")))
    }
}

impl RequestError {
    /// The refusal, each of the request's words in it as `word` spells it
    /// from its name in a document (`not_folder`): the one sentence for a
    /// document, which names it so, and for a command, whose flag it is.
    pub fn said(&self, word: &dyn Fn(&str) -> String) -> String {
        match self {
            RequestError::Nothing => format!(
                "a refresh request selects tabs, characters or both, and this one names \
                 neither: give {} or {}",
                word("tabs"),
                word("characters")
            ),
            RequestError::IdsBesideFilter { facet, words } => {
                let words: Vec<String> = words.iter().map(|w| word(w)).collect();
                format!(
                    "the request names its {0} by id and chooses {0} by {1}: a request does one \
                     or the other, so leave out the ids or the filter words",
                    facet.said(),
                    words.join(", ")
                )
            }
            RequestError::NoIds { facet } => format!(
                "the request's {0} of {1} is a list of none: name at least one, or leave \
                 {0} out and a filter chooses them, every one where it has no word",
                word("ids"),
                facet.said()
            ),
            RequestError::OtherKind { facet, word: given } => {
                let (theirs, ours) = match facet {
                    FacetName::Tabs => (
                        "characters",
                        format!("{}, {} and {}", word("type"), word("name"), word("folder")),
                    ),
                    FacetName::Characters => {
                        ("tabs", format!("{} and {}", word("class"), word("name")))
                    }
                };
                format!(
                    "{} chooses {theirs}, and it is given for the request's {1}, which \
                     are chosen by {ours}: give it for the {theirs}, or leave it out",
                    word(given),
                    facet.said()
                )
            }
            RequestError::EmptyValue { facet, word: given } => format!(
                "{} is given an empty value for the request's {1}: give it text to choose \
                 the {1} by, or leave it out",
                word(given),
                facet.said()
            ),
            RequestError::PagesWithoutTabs => format!(
                "{0} asks for the pages of the map and unique tabs a request selects, and \
                 this one selects no tabs: select tabs, or leave {0} out",
                word("pages")
            ),
            RequestError::BothAges => acquisition_store::age::BothAges.said(word),
        }
    }
}

impl std::error::Error for RequestError {}

impl FacetWords {
    /// The filter words given, in a document's order: each with its name
    /// there, its values and the one facet it chooses, none for a word of
    /// both.
    fn given(&self) -> Vec<(&'static str, &Words, Option<FacetName>)> {
        let (tabs, characters) = (Some(FacetName::Tabs), Some(FacetName::Characters));
        let words = [
            ("type", &self.kind, tabs),
            ("name", &self.name, None),
            ("folder", &self.folder, tabs),
            ("class", &self.class, characters),
            ("not_type", &self.not_type, tabs),
            ("not_name", &self.not_name, None),
            ("not_folder", &self.not_folder, tabs),
            ("not_class", &self.not_class, characters),
        ];
        let given = words.into_iter();
        given.filter(|(_, values, _)| !values.is_empty()).collect()
    }

    /// What these words select of `facet`, `filter` making its filter of
    /// them: ids, or a filter, never both, no word of the other kind and
    /// none with an empty value.
    fn read<F>(
        &self,
        facet: FacetName,
        filter: impl FnOnce() -> F,
    ) -> Result<Chosen<F>, RequestError> {
        let given = self.given();
        for (word, _, of) in &given {
            if of.is_some_and(|of| of != facet) {
                return Err(RequestError::OtherKind { facet, word });
            }
        }
        for (word, values, _) in &given {
            if values.values().iter().any(String::is_empty) {
                return Err(RequestError::EmptyValue { facet, word });
            }
        }
        let words: Vec<&'static str> = given.into_iter().map(|(word, ..)| word).collect();
        match &self.ids {
            Some(ids) if ids.is_empty() => Err(RequestError::NoIds { facet }),
            Some(ids) if words.is_empty() => Ok(Chosen::Ids(ids.clone())),
            Some(_) => Err(RequestError::IdsBesideFilter { facet, words }),
            None => Ok(Chosen::Filter(filter())),
        }
    }

    fn tabs(&self) -> Result<Chosen<TabFilter>, RequestError> {
        self.read(FacetName::Tabs, || TabFilter {
            kind: self.kind.clone(),
            name: self.name.clone(),
            folder: self.folder.clone(),
            not_type: self.not_type.clone(),
            not_name: self.not_name.clone(),
            not_folder: self.not_folder.clone(),
        })
    }

    fn characters(&self) -> Result<Chosen<CharacterFilter>, RequestError> {
        self.read(FacetName::Characters, || CharacterFilter {
            class: self.class.clone(),
            name: self.name.clone(),
            not_class: self.not_class.clone(),
            not_name: self.not_name.clone(),
        })
    }

    fn of_tabs(chosen: &Chosen<TabFilter>) -> FacetWords {
        match chosen.clone() {
            Chosen::Ids(ids) => FacetWords {
                ids: Some(ids),
                ..FacetWords::default()
            },
            Chosen::Filter(filter) => FacetWords {
                kind: filter.kind,
                name: filter.name,
                folder: filter.folder,
                not_type: filter.not_type,
                not_name: filter.not_name,
                not_folder: filter.not_folder,
                ..FacetWords::default()
            },
        }
    }

    fn of_characters(chosen: &Chosen<CharacterFilter>) -> FacetWords {
        match chosen.clone() {
            Chosen::Ids(ids) => FacetWords {
                ids: Some(ids),
                ..FacetWords::default()
            },
            Chosen::Filter(filter) => FacetWords {
                class: filter.class,
                name: filter.name,
                not_class: filter.not_class,
                not_name: filter.not_name,
                ..FacetWords::default()
            },
        }
    }
}

/// What a refresh fetches (C240): the tabs and the characters it selects,
/// whether the pages of the map and unique tabs among them come too, and
/// the age it fetches by, or none. Made by [`RefreshRequest::read`]
/// alone, a document's included, and written as the words that read back
/// to it. A plan compiled from one carries it as its authority
/// ([`crate::PlanBasis::request`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RequestWords", into = "RequestWords")]
pub struct RefreshRequest {
    tabs: Option<Chosen<TabFilter>>,
    characters: Option<Chosen<CharacterFilter>>,
    pages: bool,
    age: Option<Age>,
}

impl RefreshRequest {
    /// The league whole in `realm`, by `age` where one is given: every tab
    /// and every character, or the characters alone in a realm the stash
    /// endpoints refuse. What a surface's request that names neither facet
    /// means once its realm is known; a document that names neither is
    /// still none ([`RequestError::Nothing`]).
    pub fn whole(realm: Realm, age: Option<Age>) -> RefreshRequest {
        let tabs = Family::Stashes.accepts(realm);
        RefreshRequest {
            tabs: tabs.then(|| Chosen::Filter(TabFilter::default())),
            characters: Some(Chosen::Filter(CharacterFilter::default())),
            pages: false,
            age,
        }
    }

    /// The request `words` say, or why they say none: neither facet; ids
    /// beside filter words in one facet, or a list of no id; a word of
    /// the other kind, or one with an empty value; pages with no tabs;
    /// both ages.
    pub fn read(words: RequestWords) -> Result<RefreshRequest, RequestError> {
        let age =
            Age::of(words.older_than, words.never_fetched).map_err(|_| RequestError::BothAges)?;
        let tabs = words.tabs.as_ref().map(FacetWords::tabs).transpose()?;
        let characters = words.characters.as_ref().map(FacetWords::characters);
        let characters = characters.transpose()?;
        if tabs.is_none() && characters.is_none() {
            return Err(RequestError::Nothing);
        }
        if words.pages && tabs.is_none() {
            return Err(RequestError::PagesWithoutTabs);
        }
        Ok(RefreshRequest {
            tabs,
            characters,
            pages: words.pages,
            age,
        })
    }

    /// The tabs it selects; none where it asks for no tab.
    pub fn tabs(&self) -> Option<&Chosen<TabFilter>> {
        self.tabs.as_ref()
    }

    /// The characters it selects; none where it asks for no character.
    pub fn characters(&self) -> Option<&Chosen<CharacterFilter>> {
        self.characters.as_ref()
    }

    /// Whether the pages on record of each map or unique tab it selects
    /// are fetched with the tab. Without it a page is fetched only where
    /// it is named by its own id.
    pub fn pages(&self) -> bool {
        self.pages
    }

    /// The age it fetches by; none, everything selected is fetched
    /// however fresh.
    pub fn age(&self) -> Option<Age> {
        self.age
    }

    /// The words that read back to it: [`RefreshRequest::read`]'s
    /// inverse, and what a document writes.
    pub fn words(&self) -> RequestWords {
        let (older_than, never_fetched) = Age::words(self.age);
        RequestWords {
            tabs: self.tabs.as_ref().map(FacetWords::of_tabs),
            characters: self.characters.as_ref().map(FacetWords::of_characters),
            pages: self.pages,
            older_than,
            never_fetched,
        }
    }

    /// The endpoints that take it: one that asks for tabs has no place in
    /// a realm the stash endpoints refuse.
    pub fn family(&self) -> Family {
        match self.tabs {
            Some(_) => Family::Stashes,
            None => Family::Characters,
        }
    }
}

impl TryFrom<RequestWords> for RefreshRequest {
    type Error = RequestError;
    fn try_from(words: RequestWords) -> Result<RefreshRequest, RequestError> {
        RefreshRequest::read(words)
    }
}

impl From<RefreshRequest> for RequestWords {
    fn from(request: RefreshRequest) -> RequestWords {
        request.words()
    }
}

#[cfg(test)]
#[path = "../unit/tests/request.rs"]
mod tests;
