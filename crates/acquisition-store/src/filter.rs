//! C241 (a list under a filter is its refresh): the one choice of tabs
//! and characters by what a listing carries, held here because every
//! reader that chooses links the store (C1): a list verb over the store's
//! rows and the planner over a snapshot's. Each gives its rows as a view
//! ([`ListedTab`], [`ListedCharacter`]) and gets back its own rows, so
//! what a list counts under a filter is what a refresh under it selects.
//!
//! Beside the choice stands what of a league waits for its first fetch
//! ([`TabRows::still_to_come`], [`ListedCharacter::still_to_come`]), read
//! from the same rows. What the planner never fetches, whatever is asked,
//! does not wait: a folder, a page listed empty
//! ([`TabRows::is_empty_page`], which the planner reads here), a page whose
//! tab has no row, and a character listed as deleted or expired.
//!
//! Neutral (C39): no policy, no plan and no request in it. An age, which
//! a list applies beside a filter, is [`crate::age::Age`].
//!
//! - A tab is judged by its type, its name and the name of the folder it
//!   is in. Type matches whole, name and folder where the text is
//!   contained, each in any case.
//! - Several values of one word are alternatives, different words all
//!   hold, and a `not_` word excludes last.
//! - A folder is chosen by nothing. A page takes its tab's verdict, the
//!   tab judged whole, its folder included, and is answered apart. A row
//!   whose parent has no row is chosen by nothing.
//! - A character is judged by its class and its name, the same way. One
//!   with no class fails `class` and passes `not_class`; one the listing
//!   gave no league is chosen by nothing.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One filter word's values, alternatives of each other. Where a document
/// says them, one is a string and several are a list, and a word with
/// none is absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Words(Vec<String>);

impl Words {
    pub fn new(values: impl IntoIterator<Item = impl Into<String>>) -> Words {
        Words(values.into_iter().map(Into::into).collect())
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn values(&self) -> &[String] {
        &self.0
    }

    /// Whether one of the values is `text` whole, in any case.
    fn names(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.0.iter().any(|value| value.to_lowercase() == text)
    }

    /// Whether `text` contains one of the values, in any case.
    fn within(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.0
            .iter()
            .any(|value| text.contains(&value.to_lowercase()))
    }

    /// A word that is given holds where `holds` does; one not given holds.
    fn asks(&self, holds: impl FnOnce(&Words) -> bool) -> bool {
        self.is_empty() || holds(self)
    }
}

impl Serialize for Words {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self.0.as_slice() {
            [one] => s.serialize_str(one),
            values => values.serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Words {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged, expecting = "a string, or a list of strings")]
        enum Given {
            One(String),
            Several(Vec<String>),
        }
        Ok(match Given::deserialize(d)? {
            Given::One(value) => Words(vec![value]),
            // no value is said by leaving the word out: read as that, a
            // list meant to narrow would choose every one
            Given::Several(values) if values.is_empty() => {
                return Err(serde::de::Error::custom(
                    "a filter word is given a list of none: give it a value, or leave the word out",
                ));
            }
            Given::Several(values) => Words(values),
        })
    }
}

/// A tab as a filter reads it, whichever row holds it.
pub trait ListedTab {
    fn id(&self) -> &str;
    /// The id its row names as its parent: a folder's, or the tab a page
    /// is of.
    fn parent(&self) -> Option<&str>;
    fn name(&self) -> &str;
    /// GGG's type, verbatim.
    fn tab_type(&self) -> &str;
    /// The items GGG's listing counts at it: only a page's entry carries a
    /// count.
    fn listed_items(&self) -> Option<i64>;
    /// The live items the store holds at it.
    fn item_count(&self) -> i64;
    fn fetched_at(&self) -> Option<i64>;
}

impl ListedTab for crate::TabRow {
    fn id(&self) -> &str {
        &self.id
    }
    fn parent(&self) -> Option<&str> {
        self.parent.as_deref()
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn tab_type(&self) -> &str {
        &self.r#type
    }
    fn listed_items(&self) -> Option<i64> {
        self.listed_items
    }
    fn item_count(&self) -> i64 {
        self.item_count
    }
    fn fetched_at(&self) -> Option<i64> {
        self.fetched_at
    }
}

impl ListedTab for crate::TabSnapshot {
    fn id(&self) -> &str {
        &self.id
    }
    fn parent(&self) -> Option<&str> {
        self.parent.as_deref()
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn tab_type(&self) -> &str {
        &self.r#type
    }
    fn listed_items(&self) -> Option<i64> {
        self.metadata.get("items").and_then(Value::as_i64)
    }
    fn item_count(&self) -> i64 {
        self.item_count
    }
    fn fetched_at(&self) -> Option<i64> {
        self.fetched_at
    }
}

/// A character as a filter reads it, whichever row holds it.
pub trait ListedCharacter {
    fn name(&self) -> &str;
    /// The store's own class column.
    fn class(&self) -> Option<&str>;
    fn league(&self) -> Option<&str>;
    fn fetched_at(&self) -> Option<i64>;
    /// Whether its listing entry flags it deleted or expired.
    fn gone(&self) -> bool;

    /// Whether what it holds is still to come: it was never fetched, and a
    /// fetch would fill it.
    fn still_to_come(&self) -> bool {
        self.fetched_at().is_none() && !self.gone()
    }
}

impl ListedCharacter for crate::CharacterRow {
    fn name(&self) -> &str {
        &self.name
    }
    fn class(&self) -> Option<&str> {
        self.class.as_deref()
    }
    fn league(&self) -> Option<&str> {
        self.league.as_deref()
    }
    fn fetched_at(&self) -> Option<i64> {
        self.fetched_at
    }
    fn gone(&self) -> bool {
        self.gone
    }
}

impl ListedCharacter for crate::CharacterSnapshot {
    fn name(&self) -> &str {
        &self.name
    }
    fn class(&self) -> Option<&str> {
        self.class.as_deref()
    }
    fn league(&self) -> Option<&str> {
        self.league.as_deref()
    }
    fn fetched_at(&self) -> Option<i64> {
        self.fetched_at
    }
    fn gone(&self) -> bool {
        self.flagged("deleted") || self.flagged("expired")
    }
}

/// Whether a tab of this GGG type holds pages (substashes), each fetched
/// under it: a map tab and a unique tab. The store's one spelling of the
/// two, as [`crate::is_folder_type`] is of a folder's.
pub fn holds_pages(tab_type: &str) -> bool {
    matches!(tab_type, "MapStash" | "UniqueStash")
}

/// What a row is among the rows of its league ([`TabRows::standing`]).
#[derive(Debug)]
pub enum Standing<'a, T> {
    /// A page: its parent on record is a tab that holds pages.
    Page { parent: &'a T },
    /// A folder, which holds tabs and no items.
    Folder,
    /// Its row names a parent that has no row: the page of a tab a
    /// listing retired, or of one never held.
    Orphan,
    /// A tab, in `folder` where its parent on record is one.
    Tab { folder: Option<&'a T> },
}

/// One league's rows, found by id: the one reading of which row is a
/// page, said here for the filter and for the planner's compile.
pub struct TabRows<'a, T> {
    by_id: HashMap<&'a str, &'a T>,
}

impl<'a, T: ListedTab> TabRows<'a, T> {
    /// `rows` is one league's rows whole: a row's standing is read
    /// against the others, its parent's above all.
    pub fn of(rows: &'a [T]) -> TabRows<'a, T> {
        TabRows {
            by_id: rows.iter().map(|row| (row.id(), row)).collect(),
        }
    }

    /// The row of `id`, where the rows hold one.
    pub fn row(&self, id: &str) -> Option<&'a T> {
        self.by_id.get(id).copied()
    }

    /// What `row` is among them. A page is told by its parent's type
    /// alone, then a folder by its own.
    pub fn standing(&self, row: &T) -> Standing<'a, T> {
        let parent = row.parent().map(|id| self.row(id));
        match parent {
            Some(Some(parent)) if holds_pages(parent.tab_type()) => Standing::Page { parent },
            _ if crate::is_folder_type(row.tab_type()) => Standing::Folder,
            Some(None) => Standing::Orphan,
            Some(Some(parent)) => Standing::Tab {
                folder: crate::is_folder_type(parent.tab_type()).then_some(parent),
            },
            None => Standing::Tab { folder: None },
        }
    }

    /// Whether `row` is a page GGG's listing counts empty while the store
    /// holds nothing at it: there is nothing to fetch, so it waits for no
    /// fetch. A page with no count is not one, nor any tab or folder.
    pub fn is_empty_page(&self, row: &T) -> bool {
        matches!(self.standing(row), Standing::Page { .. })
            && row.listed_items() == Some(0)
            && row.item_count() == 0
    }

    /// Whether what `row` holds is still to come: it was never fetched,
    /// and a fetch would fill it, as none does a folder, a page listed
    /// empty or a page whose tab has no row.
    pub fn still_to_come(&self, row: &T) -> bool {
        row.fetched_at().is_none()
            && match self.standing(row) {
                Standing::Tab { .. } => true,
                Standing::Page { .. } => !self.is_empty_page(row),
                Standing::Folder | Standing::Orphan => false,
            }
    }
}

/// The tabs a filter chooses of one league's rows, and their pages.
#[derive(Debug)]
pub struct ChosenTabs<'a, T> {
    /// The tabs chosen, in the rows' order: no folder and no page.
    pub tabs: Vec<&'a T>,
    /// The pages on record of the chosen tabs, in the rows' order.
    pub pages: Vec<&'a T>,
}

/// Which tabs of a league a filter chooses; with no word, every tab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TabFilter {
    /// GGG's tab type, whole.
    #[serde(default, rename = "type", skip_serializing_if = "Words::is_empty")]
    pub kind: Words,
    /// Text the tab's name contains.
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub name: Words,
    /// Text the name of the folder the tab is in contains; a tab in no
    /// folder fails it.
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub folder: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_type: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_name: Words,
    /// A tab in no folder passes it.
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_folder: Words,
}

impl TabFilter {
    /// Whether it has no word, and so chooses every tab.
    pub fn is_empty(&self) -> bool {
        *self == TabFilter::default()
    }

    /// The tabs of `rows` it chooses, and apart the pages on record of
    /// those tabs. `rows` is a league's rows whole ([`TabRows::of`]).
    pub fn choose<'a, T: ListedTab>(&self, rows: &'a [T]) -> ChosenTabs<'a, T> {
        let among = TabRows::of(rows);
        let chosen = |tab: &T| match among.standing(tab) {
            Standing::Tab { folder } => self.holds(tab, folder.map(ListedTab::name)),
            Standing::Page { .. } | Standing::Folder | Standing::Orphan => false,
        };
        let (mut tabs, mut pages) = (Vec::new(), Vec::new());
        for row in rows {
            match among.standing(row) {
                Standing::Page { parent } if chosen(parent) => pages.push(row),
                Standing::Tab { .. } if chosen(row) => tabs.push(row),
                _ => {}
            }
        }
        ChosenTabs { tabs, pages }
    }

    /// The verdict on one tab, in the folder of that name where it is in
    /// one.
    fn holds<T: ListedTab>(&self, tab: &T, folder: Option<&str>) -> bool {
        let in_folder = |words: &Words| folder.is_some_and(|name| words.within(name));
        self.kind.asks(|w| w.names(tab.tab_type()))
            && self.name.asks(|w| w.within(tab.name()))
            && self.folder.asks(in_folder)
            && !self.not_type.names(tab.tab_type())
            && !self.not_name.within(tab.name())
            && !in_folder(&self.not_folder)
    }
}

/// Which characters a filter chooses; with no word, every character the
/// listing gave a league.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterFilter {
    /// The character's class, whole.
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub class: Words,
    /// Text the character's name contains.
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub name: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_class: Words,
    #[serde(default, skip_serializing_if = "Words::is_empty")]
    pub not_name: Words,
}

impl CharacterFilter {
    /// Whether it has no word.
    pub fn is_empty(&self) -> bool {
        *self == CharacterFilter::default()
    }

    /// The characters of `rows` it chooses, in their order.
    pub fn choose<'a, T: ListedCharacter>(&self, rows: &'a [T]) -> Vec<&'a T> {
        rows.iter().filter(|row| self.holds(*row)).collect()
    }

    fn holds<T: ListedCharacter>(&self, character: &T) -> bool {
        let of_class = |words: &Words| character.class().is_some_and(|class| words.names(class));
        character.league().is_some()
            && self.class.asks(of_class)
            && self.name.asks(|w| w.within(character.name()))
            && !of_class(&self.not_class)
            && !self.not_name.within(character.name())
    }
}

#[cfg(test)]
#[path = "../unit/tests/filter.rs"]
mod tests;
