//! The item list's columns: Name, Price, and each value the search in
//! hand compares, as `acq web`'s columns follow its search (the owner's
//! direction: never the C++ app's columns copied).
//!
//! **The values are the search's default list** (`acquisition_search`'s
//! `values.rs`): what the query compares, in its order, then `stack`
//! where a match carries one, at most [`VALUES`] with the order's value
//! among them. The window names no list of its own: a value stands
//! because the query compares it, or because the list is ordered by it.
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
//! The name's column is keyed by the name's order. The price's orders
//! nothing.
//!
//! A cell's text is made here, never on the page (C46, semantics in
//! Rust): the words the CLI's row and `acq web` give the same item
//! (`words::Line::of`).

use std::collections::HashMap;
use std::sync::LazyLock;

use acquisition_search::SearchError;
use acquisition_search::answer::{
    NAME_ORDER, QueryInput, Request, Row, Rows, Scope, Shape, VALUES, View, ViewOut,
};
use acquisition_search::corpus::Corpus;
use acquisition_search::trade::vocabulary::{Valued, value_of};
use acquisition_search::words::Line;

use crate::document::{ColumnHead, Ordered};
use crate::form::{self, Asks};
use crate::outline::Counted;
use crate::state::Order;

/// The key of the name's column: the name's order.
pub const NAME: &str = NAME_ORDER;

/// The key of the price's column, which orders nothing: no rows view
/// takes it as a sort.
pub const PRICE: &str = "price";

/// The values every row of one list carries, in order, by their
/// canonical texts: the fourth thing a window keeps (C206), found by
/// the key of the places counted under the query, and the order's
/// value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Values {
    texts: Vec<String>,
}

impl Values {
    pub fn texts(&self) -> &[String] {
        &self.texts
    }

    /// The list of the query `counted` was counted under, in `order`,
    /// over `corpus`: the values a rows view carries where it names
    /// none (`RowsOut::values`), asked once over every place of the
    /// league, for no row (`limit` 0, which orders nothing). A league
    /// that holds no place has no row and is asked nothing: a scope that
    /// names no place is the realm whole, whose stacks are other
    /// leagues'. Its list is the order's value alone.
    pub(crate) fn of(
        (corpus, counted, order): (&Corpus, &Counted, &Order),
    ) -> Result<Values, SearchError> {
        let sort = order.sort().map(str::to_string);
        if counted.every().is_empty() {
            return Ok(Values {
                texts: sort.into_iter().filter(|sort| sort != NAME).collect(),
            });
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
        let texts = match answer.view {
            ViewOut::Rows(rows) => rows.values,
            _ => Vec::new(),
        };
        debug_assert!(texts.len() <= VALUES, "{texts:?}");
        Ok(Values { texts })
    }
}

/// What a value's head says: the label of the form's line that compares
/// it, where one does (`value_of` of the site filter's key is the
/// value's text), else the value's text as spelled.
pub fn head(value: &str) -> String {
    LABELS
        .get(value)
        .cloned()
        .unwrap_or_else(|| value.to_string())
}

/// Each value a site line of the form compares, with the line's label:
/// the first line in the form's order where two compare one.
static LABELS: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    let mut labels = HashMap::new();
    for group in form::groups() {
        for line in &group.lines {
            if !matches!(line.asks, Asks::Site { .. }) || line.inputs.is_empty() {
                continue;
            }
            if let Some(value) = value_of(Valued::Field(&line.name)) {
                labels.entry(value).or_insert_with(|| line.label.clone());
            }
        }
    }
    labels
});

/// The columns of a list of `values` in `order`, as drawn: Name, Price,
/// then each value, each with whether a click orders by it and whether
/// the list stands in its order.
pub fn heads(values: &Values, order: &Order) -> Vec<ColumnHead> {
    let ordered = |key: &str| {
        (order.sort() == Some(key)).then_some(if order.desc() {
            Ordered::Desc
        } else {
            Ordered::Asc
        })
    };
    let mut heads = vec![
        ColumnHead {
            name: NAME.to_string(),
            head: "Name".to_string(),
            orders: true,
            ordered: ordered(NAME),
        },
        ColumnHead {
            name: PRICE.to_string(),
            head: "Price".to_string(),
            orders: false,
            ordered: None,
        },
    ];
    heads.extend(values.texts().iter().map(|value| ColumnHead {
        name: value.clone(),
        head: head(value),
        orders: true,
        ordered: ordered(value),
    }));
    heads
}

/// A text for each column of `row`'s, in the order [`heads`] gives: its
/// name and type line; its price in the words the CLI's row gives a row
/// that carries its item, so an open or absent price says so; and each
/// value's cell, blank where the item lacks the value. `row.shown` is the
/// item as `show` gives it, where the corpus holds it.
pub fn cells(row: &Row, now: i64) -> Vec<String> {
    let Line { price, values, .. } = Line::of(row, now);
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
    use super::{PRICE, head};
    use crate::state::orderable;

    #[test]
    fn the_name_orders_and_the_price_orders_nothing() {
        assert_eq!(orderable(super::NAME).as_deref(), Some(super::NAME));
        assert_eq!(orderable(PRICE), None);
    }

    #[test]
    fn a_value_a_site_line_compares_is_headed_by_its_label_and_any_other_by_its_text() {
        let ilvl = acquisition_search::trade::vocabulary::value_of(
            acquisition_search::trade::vocabulary::Valued::Field("misc_filters.ilvl"),
        )
        .expect("the item level filter compares a value");
        assert_ne!(head(&ilvl), ilvl, "headed by the line's label");
        assert_eq!(
            head("sum(\"# to maximum Life\")"),
            "sum(\"# to maximum Life\")"
        );
    }
}
