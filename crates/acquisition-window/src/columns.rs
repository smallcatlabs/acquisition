//! The item list's columns: one table.
//!
//! A row of [`COLUMNS`] is a column: its head, what a cell of it shows,
//! and the order a click on its head asks. The cell and the order are
//! read from one word of the row ([`Shows`]), so a column cannot show
//! one value and order by another.
//!
//! A cell's text is made here, never on the page (C46, semantics in
//! Rust). Most cells are read from the item as `show` gives it
//! (`acquisition_search::show::ShownItem`, by id from the held corpus),
//! so the table may grow past the values one answer carries
//! (`acquisition_search::answer::VALUES`); only a [`Shows::Computed`]
//! column asks the search for a value, and the table's test holds their
//! count under that bound with room for an order's value beside them.

use acquisition_search::answer::NAME_ORDER;

/// One column of the item list.
#[derive(Debug, PartialEq, Eq)]
pub struct Column {
    /// Its key in the address and in an order act.
    pub name: &'static str,
    /// What its head says.
    pub head: &'static str,
    pub shows: Shows,
}

/// What a column's cells show, and with it what orders the column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    /// The item's name and its base. Ordered by name.
    Name,
    /// A number the item displays, by the text of the field that reads
    /// it (`ShownItem::number_fields`): blank where the item displays
    /// none. Ordered by that field.
    Displayed(&'static str),
    /// A value the search computes for each row, by its text: one of the
    /// view's values. Ordered by that value.
    Computed(&'static str),
    /// A mark where the item's body says this yes (`is:<flag>`). A
    /// column of marks orders nothing.
    Mark(&'static str),
}

impl Column {
    /// The `sort` a rows view takes for this column, where a click on
    /// its head orders the list: a value's text, or the name's order.
    pub fn orders(&self) -> Option<&'static str> {
        match self.shows {
            Shows::Name => Some(NAME_ORDER),
            Shows::Displayed(value) | Shows::Computed(value) => Some(value),
            Shows::Mark(_) => None,
        }
    }

    /// Whether the first click orders the largest first: a number's
    /// column does, the name's runs from A.
    pub fn largest_first(&self) -> bool {
        !matches!(self.shows, Shows::Name)
    }
}

const fn column(name: &'static str, head: &'static str, shows: Shows) -> Column {
    Column { name, head, shows }
}

/// The columns, in the order drawn. One row of each shape stands here;
/// the rest of the C++ app's columns are rows added to this table
/// (the user guide's page on searching, at `acquisition-qt@da7b3cd4`, "Item table
/// columns", read as claims).
pub static COLUMNS: &[Column] = &[
    column("name", "Name", Shows::Name),
    column("q", "Q", Shows::Displayed("quality")),
    column("stack", "Stack", Shows::Computed("stack")),
    column("corr", "Corr", Shows::Mark("corrupted")),
    column("lvl", "Lvl", Shows::Displayed("level")),
    column("ilvl", "ilvl", Shows::Displayed("ilvl")),
];

/// The column of that name, where the table has one.
pub fn named(name: &str) -> Option<&'static Column> {
    COLUMNS.iter().find(|column| column.name == name)
}

/// The values every row is asked with: each [`Shows::Computed`]
/// column's, once, in the table's order.
pub fn computed() -> Vec<&'static str> {
    let mut values = Vec::new();
    for column in COLUMNS {
        if let Shows::Computed(value) = column.shows
            && !values.contains(&value)
        {
            values.push(value);
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use acquisition_search::answer::VALUES;

    use super::{COLUMNS, Shows, computed, named};

    #[test]
    fn the_columns_ask_fewer_values_than_a_row_carries_with_room_for_an_order() {
        // an order by a displayed number joins the view's values at
        // their end, so one place is left for it
        assert!(computed().len() < VALUES, "{:?}", computed());
    }

    #[test]
    fn every_column_has_one_name_and_every_value_it_names_is_one_the_search_reads() {
        for column in COLUMNS {
            assert_eq!(named(column.name), Some(column), "{}", column.name);
            if let Shows::Displayed(value) | Shows::Computed(value) = column.shows {
                acquisition_search::parse_value(value)
                    .unwrap_or_else(|e| panic!("{}: {value} is no value: {e}", column.name));
            }
        }
    }
}
