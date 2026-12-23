//! The item list's columns: Name, Price, and each value the search in
//! hand compares, so the columns follow the search (the owner's
//! direction: never the C++ app's columns copied).
//!
//! **The values are the search's default list** (`acquisition_search`'s
//! `values.rs`): what the query compares, in its order, then `stack`
//! where a match carries one, at most [`VALUES`] with the order's value
//! among them. The window names no list of its own: a value stands
//! because the query compares it, because the list is ordered by it, or
//! because a person added it.
//!
//! **A column a person adds is an entry of the value listing, by its id**
//! ([`Added`]; `trade::vocabulary::value_entry`). A search holds the ids
//! in the order added, each once by the value it reads, at most
//! [`ROOM`]: so the address holds no value's spelling and no label, and
//! an added value has one id and one head. They stand after the default
//! list, each it lacks; where that passes [`VALUES`], the query's own
//! values are cut from their end and the order's value and the added
//! kept (a person's own choice outlasts what the query happens to
//! compare). A filter's entry reads what the filter compares in the
//! realm of the league shown (`Added::in_realm`), so a column and the
//! filter it is named for are one value in every league. An added value
//! the list is ordered by stands at its place
//! among the added, and the default list is asked without that order: a
//! click on its head moves no column.
//!
//! **One list for the whole window.** Each stretch of rows is asked of
//! the search scoped to its own places, and the default list holds
//! `stack` only where a match in scope has one, so two stretches left to
//! the default could answer two lists, and the columns would change as
//! the list scrolls. So the list is asked once (`Values::of`): of the
//! query and the order in hand, over every place the league holds,
//! naming no values, and it is what every stretch's ask names. A rows
//! view that names its values carries those and no others, and joins
//! no `stack` to them; the list holds the order's value already, so no
//! sort joins it either.
//!
//! **What a column shows and what it orders by are one word.** A
//! value's column is keyed by the value's canonical text: its cells are
//! that value of each row, and a click on its head orders by that text.
//! The name's column and the price's are keyed by their order words
//! (`acquisition_search::answer::ORDER_WORDS`), and a click on either
//! orders by its word; the standing order of either is said in the
//! search's words for it.
//!
//! **A head is said by one rule** ([`heads`]): the label of the form line
//! that compares the value, else the text of a stat line the search
//! holds that reads it, else the text of the entry a person added it by,
//! else the value's own text. A head a person added carries the id that
//! removes it, and a column both added and compared stays when the add
//! is removed.
//!
//! A cell's text is made here, never on the page (C46, semantics in
//! Rust): the words the CLI's row gives the same item
//! (`words::Line::of`).

use std::collections::HashMap;
use std::sync::LazyLock;

use acquisition_search::SearchError;
use acquisition_search::answer::{
    NAME_ORDER, PRICE_ORDER, QueryInput, Request, Row, Rows, Scope, Shape, VALUES, View, ViewOut,
    order_word,
};
use acquisition_search::corpus::{Corpus, REALMS, Realm};
use acquisition_search::price::Priced;
use acquisition_search::trade::vocabulary::{ValueEntry, Valued, value_entry, value_in, value_of};
use acquisition_search::words::Line;

use crate::document::{ColumnHead, Ordered};
use crate::form::{self, Asks};
use crate::kept::Source;
use crate::outline::Counted;
use crate::state::{Order, Search};
use crate::stats;
use crate::window::undecided_says;

/// The key of the name's column: the name's order.
pub const NAME: &str = NAME_ORDER;

/// The key of the price's column: the price's order.
pub const PRICE: &str = PRICE_ORDER;

/// The most columns a search holds added: a row carries [`VALUES`], the
/// order's value among them, so every added value is drawn whatever the
/// query compares.
pub const ROOM: usize = VALUES - 1;

/// A column a person added: the entry of the value listing its id names,
/// with the value it reads and its first text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    id: String,
    value: String,
    text: String,
}

impl Column {
    /// The column the listing's entry `id` adds: none where the listing
    /// lacks it or gives it no value.
    fn of(id: &str) -> Option<Column> {
        let entry = value_entry(id).ok().flatten()?;
        Some(Column {
            text: text_of(&entry),
            id: entry.id,
            value: entry.value,
        })
    }

    /// The id it was added by, which its remove control names.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The value it reads, by its canonical text.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// The entry's first text.
    pub fn text(&self) -> &str {
        &self.text
    }
}

/// The columns a person added to a search, in the order added (the
/// module doc). Every act leaves them true to the listing: the two
/// mutators add nothing else, and an address is read through the same
/// test (`Added::read`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Added {
    columns: Vec<Column>,
}

impl Added {
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The ids, in the order added: what the address holds.
    pub fn ids(&self) -> Vec<String> {
        self.columns.iter().map(|c| c.id.clone()).collect()
    }

    /// The added column that reads `value`, where one does.
    pub fn reads(&self, value: &str) -> Option<&Column> {
        self.columns.iter().find(|c| c.value == value)
    }

    /// The column the listing's entry `id` adds, after the others. An id
    /// the listing gives no value, one whose value a column held already
    /// reads (the same id, or another of the same value), and one past
    /// [`ROOM`] change nothing. Whether it changed them.
    pub(crate) fn add(&mut self, id: &str) -> bool {
        if self.columns.len() >= ROOM || self.columns.iter().any(|c| c.id == id) {
            return false;
        }
        match Column::of(id) {
            Some(column) if self.reads(&column.value).is_none() => {
                self.columns.push(column);
                true
            }
            _ => false,
        }
    }

    /// The column added by `id` taken; an id it holds none by changes
    /// nothing. Whether it changed them.
    pub(crate) fn remove(&mut self, id: &str) -> bool {
        let before = self.columns.len();
        self.columns.retain(|c| c.id != id);
        self.columns.len() != before
    }

    /// The columns as `realm` reads them (`read_in`).
    pub(crate) fn in_realm(&self, realm: &str) -> Added {
        let columns = self.columns.iter().cloned().map(|column| Column {
            value: read_in(realm, &column.value),
            ..column
        });
        Added {
            columns: columns.collect(),
        }
    }

    /// The columns an address names, by their ids in order, each added as
    /// [`Added::add`] adds it: an id the listing lacks is dropped, and of
    /// two that read one value the first is kept.
    pub(crate) fn read(ids: Vec<String>) -> Added {
        let mut added = Added::default();
        for id in ids {
            added.add(&id);
        }
        added
    }
}

/// What an entry of the value listing is drawn by, in the finder and in
/// its column's head: its first text, or its value where it has none.
pub(crate) fn text_of(entry: &ValueEntry) -> String {
    entry
        .texts
        .iter()
        .find(|text| !text.trim().is_empty())
        .unwrap_or(&entry.value)
        .clone()
}

/// Added columns are their ids and what each reads, which is the realm's
/// too (`Added::in_realm`); what each is headed by is the build's
/// listing's.
impl Source for &Added {
    type Key = Vec<(String, String)>;

    fn key(&self) -> Vec<(String, String)> {
        let of = |c: &Column| (c.id.clone(), c.value.clone());
        self.columns.iter().map(of).collect()
    }
}

/// The values every row of one list carries, in order, by their
/// canonical texts: the fourth thing a window keeps (C206), found by
/// the key of the places counted under the query, and the order's
/// value. Beside them stands what the one answer they are read from says
/// it could not decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Values {
    texts: Vec<String>,
    undecided: Option<String>,
}

impl Values {
    pub fn texts(&self) -> &[String] {
        &self.texts
    }

    /// What the list says of the league's items the query left undecided
    /// (`window::undecided_says`); none where it decided every one.
    pub fn undecided(&self) -> Option<&str> {
        self.undecided.as_deref()
    }

    /// The list of the query `counted` was counted under, in `order`,
    /// over `corpus`, with the columns `added` (the module doc): the
    /// values a rows view carries where it names none
    /// (`RowsOut::values`), asked once over every place of the league,
    /// for no row (`limit` 0, which orders nothing), and in `order` but
    /// where an added column reads its value; then each added value that
    /// list lacks, in the order added, the query's own cut from their end
    /// where the list passes [`VALUES`]. A league that holds no place has
    /// no row and is asked nothing: a scope that names no place is the
    /// realm whole, whose stacks are other leagues'. Its list is the
    /// order's value alone, then the added.
    pub(crate) fn of(
        (corpus, counted, order, added): (&Corpus, &Counted, &Order, &Added),
    ) -> Result<Values, SearchError> {
        let (queried, undecided) = Values::queried(corpus, counted, order, added)?;
        let kept = |text: &str| order.sort() == Some(text) || added.reads(text).is_some();
        let mut texts = queried.clone();
        texts.extend(
            added
                .columns()
                .iter()
                .map(|c| c.value.clone())
                .filter(|value| !queried.contains(value)),
        );
        // the query's own, cut from their end: an added value and the
        // order's are never cut, and there are at most `VALUES` of them
        let mut at = queried.len();
        while texts.len() > VALUES && at > 0 {
            at -= 1;
            if !kept(&texts[at]) {
                texts.remove(at);
            }
        }
        debug_assert!(texts.len() <= VALUES, "{texts:?}");
        Ok(Values { texts, undecided })
    }

    /// The search's default list, under the order but where an added
    /// column reads the order's value ([`Values::of`]), and what the same
    /// answer left undecided.
    fn queried(
        corpus: &Corpus,
        counted: &Counted,
        order: &Order,
        added: &Added,
    ) -> Result<(Vec<String>, Option<String>), SearchError> {
        let sort = order
            .sort()
            .filter(|sort| added.reads(sort).is_none())
            .map(str::to_string);
        // an order word is no value, and heads no column of its own
        if counted.every().is_empty() {
            let texts = sort
                .into_iter()
                .filter(|sort| order_word(sort).is_none())
                .collect();
            return Ok((texts, None));
        }
        let asked = Request {
            scope: Scope {
                realm: Some(corpus.realm.clone()),
                places: counted.every().to_vec(),
                ..Scope::default()
            },
            query: QueryInput {
                text: Some(counted.query().to_string()),
                ..QueryInput::default()
            },
            view: View::from(Shape::Rows(Rows {
                limit: Some(0),
                sort,
                ..Rows::default()
            })),
            ..Request::default()
        };
        let answer = acquisition_search::answer(corpus, &asked)?;
        let undecided = undecided_says(&answer.total);
        let texts = match answer.view {
            ViewOut::Rows(rows) => rows.values,
            _ => Vec::new(),
        };
        debug_assert!(texts.len() <= VALUES, "{texts:?}");
        Ok((texts, undecided))
    }
}

/// What a value's head says, by the module doc's one rule, of its four
/// sources in order: `label`, the form line that compares a value;
/// `lines`, each stat line the search holds as the value it reads and
/// its text, in order; `added`, the columns a person added; and last the
/// value's own text.
fn head_of(
    value: &str,
    label: impl Fn(&str) -> Option<String>,
    lines: &[(String, String)],
    added: &Added,
) -> String {
    label(value)
        .or_else(|| {
            lines
                .iter()
                .find(|(read, _)| read == value)
                .map(|(_, text)| text.clone())
        })
        .or_else(|| added.reads(value).map(|c| c.text.clone()))
        .unwrap_or_else(|| value.to_string())
}

/// The label of the form's line that compares `value` in `realm`, where
/// one does (`value_in` of the site filter's key is the value's text).
fn label(realm: &str, value: &str) -> Option<String> {
    LABELS.get(realm)?.get(value).cloned()
}

/// What the value `held` by a search reads in `realm`: where a site filter
/// compares it, the value that filter compares there; any other, itself.
pub(crate) fn read_in(realm: &str, held: &str) -> String {
    let lines = form::groups().iter().flat_map(|group| &group.lines);
    let mut filters = lines.map(|line| Valued::Field(&line.name));
    let filter = filters.find(|filter| value_of(*filter).as_deref() == Some(held));
    let read = filter.and_then(|filter| value_in(filter, &Realm::One(realm.to_string())));
    read.unwrap_or_else(|| held.to_string())
}

/// Each stat line `search` holds, in order, as the value it reads and the
/// text it is drawn by (`stats::label`): a stat that reads no value is
/// none of them.
fn stat_lines(search: &Search) -> Vec<(String, String)> {
    let ids: Vec<&str> = search
        .stats()
        .groups()
        .iter()
        .flat_map(|group| group.stats())
        .map(|stat| stat.id())
        .collect();
    ids.iter()
        .zip(stats::offered(&ids))
        .filter_map(|(id, entry)| Some((value_of(Valued::Stat(id))?, stats::label(&entry?))))
        .collect()
}

/// By realm, each value a site line of the form compares there, with the
/// line's label: the first line in the form's order where two compare one.
static LABELS: LazyLock<HashMap<&str, HashMap<String, String>>> = LazyLock::new(|| {
    REALMS
        .into_iter()
        .map(|realm| (realm, labels(realm)))
        .collect()
});

fn labels(realm: &str) -> HashMap<String, String> {
    let realm = Realm::One(realm.to_string());
    let mut labels = HashMap::new();
    for group in form::groups() {
        for line in &group.lines {
            if !matches!(line.asks, Asks::Site { .. }) || line.inputs.is_empty() {
                continue;
            }
            if let Some(value) = value_in(Valued::Field(&line.name), &realm) {
                labels.entry(value).or_insert_with(|| line.label.clone());
            }
        }
    }
    labels
}

/// The columns of a list of `values` of `search`, as `realm` reads it
/// (`Search::in_realm`), as drawn: Name, Price, then each value headed by
/// the module doc's rule, each with whether a click orders by it, whether
/// the list stands in its order, and the id that removes it where a person
/// added it.
pub fn heads(values: &Values, search: &Search, realm: &str) -> Vec<ColumnHead> {
    let order = search.order();
    let added = search.columns();
    let lines = stat_lines(search);
    let ordered = |key: &str| {
        (order.sort() == Some(key)).then_some(if order.desc() {
            Ordered::Desc
        } else {
            Ordered::Asc
        })
    };
    // the standing order in the search's words, where it is a word's
    let said = |key: &str| {
        order_word(key)
            .filter(|_| order.sort() == Some(key))
            .map(|word| word.said(order.desc()).to_string())
    };
    let mut heads = vec![
        ColumnHead {
            name: NAME.to_string(),
            head: "Name".to_string(),
            orders: true,
            ordered: ordered(NAME),
            said: said(NAME),
            added: None,
        },
        ColumnHead {
            name: PRICE.to_string(),
            head: "Price".to_string(),
            orders: true,
            ordered: ordered(PRICE),
            said: said(PRICE),
            added: None,
        },
    ];
    heads.extend(values.texts().iter().map(|value| ColumnHead {
        name: value.clone(),
        head: head_of(value, |value| label(realm, value), &lines, added),
        orders: true,
        ordered: ordered(value),
        said: None,
        added: added.reads(value).map(|c| c.id.clone()),
    }));
    heads
}

/// A text for each column of `row`'s, in the order [`heads`] gives: its
/// name and type line; its price in the words the CLI's row gives a row
/// that carries its item, a price set and one not established
/// (`Priced::Is`, `Priced::Open`) alike, with what the trade site's item
/// search shows of the item after it; where the item is known to have no
/// price (`Priced::None`), the most rows of a list, whose words would
/// fill the column with one sentence, that mark alone, blank where it
/// says nothing; and each value's cell, blank where the item lacks the
/// value. `row.shown` is the item as `show` gives it, where the corpus
/// holds it.
pub fn cells(row: &Row, now: i64) -> Vec<String> {
    let Line {
        price,
        site,
        values,
        ..
    } = Line::of(row, now);
    let none = row
        .shown
        .as_ref()
        .is_some_and(|shown| matches!(shown.price, Priced::None { .. }));
    let price = match none {
        true => site,
        false => price,
    };
    let mut cells = vec![
        names(&row.name, &row.typeline).join(" "),
        price.unwrap_or_default(),
    ];
    cells.extend(values);
    cells
}

/// An item's name and its type line, each where it has one: a name
/// cell joins them, a card lists them.
pub(crate) fn names(name: &Option<String>, typeline: &Option<String>) -> Vec<String> {
    [name, typeline]
        .into_iter()
        .flatten()
        .filter(|word| !word.is_empty())
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Added, PRICE, head_of, label};
    use crate::state::orderable;

    #[test]
    fn the_name_and_the_price_each_order_by_its_word() {
        assert_eq!(orderable(super::NAME).as_deref(), Some(super::NAME));
        assert_eq!(orderable(PRICE).as_deref(), Some(PRICE));
    }

    #[test]
    fn a_value_a_site_line_compares_is_headed_by_its_label_and_any_other_by_its_text() {
        let ilvl = acquisition_search::trade::vocabulary::value_of(
            acquisition_search::trade::vocabulary::Valued::Field("misc_filters.ilvl"),
        )
        .expect("the item level filter compares a value");
        assert!(
            label("pc", &ilvl).is_some_and(|l| l != ilvl),
            "headed by the line's label"
        );
        assert_eq!(label("pc", "sum(\"# to maximum Life\")"), None);
    }

    /// The head's four sources in their order, case by case. No stat of
    /// this build reads a value a form line compares (the value listing:
    /// no field and stat share one), so the first case is held here, of
    /// a form line made to: each source stands over every one after it.
    #[test]
    fn a_head_is_its_form_line_else_its_stat_line_else_its_added_entry_else_its_text() {
        const LIFE: &str = "explicit.stat_3299347043";
        let mut added = Added::default();
        assert!(added.add(LIFE));
        let value = added.columns()[0].value().to_string();
        let text = added.columns()[0].text().to_string();
        let form = |v: &str| (v == value).then(|| "Form".to_string());
        let none = |_: &str| None;
        let lines = vec![(value.clone(), "Stat line".to_string())];
        assert_eq!(head_of(&value, form, &lines, &added), "Form");
        assert_eq!(head_of(&value, none, &lines, &added), "Stat line");
        assert_eq!(head_of(&value, none, &[], &added), text);
        assert_eq!(text, "+# to maximum Life");
        assert_eq!(head_of(&value, none, &[], &Added::default()), value);
    }
}
