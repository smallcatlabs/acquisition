//! The window: what it keeps, and the one function that answers a page.

use acquisition_search::SearchError;
use acquisition_search::corpus::{Basis, Holder};
use acquisition_store::{Annotations, Store};

use crate::document::Document;
use crate::kept::Kept;
use crate::outline::{Counted, Listing};
use crate::state::{Ask, League};

/// A resident window over one account's store. It holds the three
/// things C206 lets a window keep, and nothing else between asks: the
/// corpus (the search's own holder, checked current before every
/// answer, C98), the league's listing, and the league's places counted
/// under the query on screen. Each of the last two is found only by a
/// key equal to all it was made from ([`Kept`]); rows are never kept.
#[derive(Debug, Default)]
pub struct Window {
    holder: Holder,
    listing: Kept<(Basis, League), Listing>,
    counted: Kept<(Basis, (Basis, League), String), Counted>,
}

impl Window {
    pub fn new() -> Window {
        Window::default()
    }

    /// The document that answers `ask` at `now`, over the account whose
    /// facts and intent are `store` and `intent`, opened read-only by
    /// the program that holds this window. A function of its arguments
    /// and of what the store holds: no clock is read here and no door
    /// opened.
    ///
    /// 1. The state is the one `ask.address` names ([`crate::State::read`]).
    /// 2. Each act is applied in order (below). Every act leaves a
    ///    state, and none is refused.
    /// 3. The document is of the state the acts left
    ///    ([`Document`], [`crate::document::Body`]): with no league,
    ///    `Choose`; with a form that makes no query, `Refused`; else
    ///    `Drawn` at the basis of the corpus the holder finds current,
    ///    every part of it from that one corpus. An ask whose state is
    ///    refused throughout reads no corpus.
    ///
    /// **An act.** `Edit`, `Order`, `By`, `League` and `Pick` change the
    /// search shown or where the window stands, by the state's own
    /// mutators. `Toggle` flips a place of the list as the acts before
    /// it left it: whether it is a folder is the counted places' to say
    /// ([`Counted::spot`]), whether a filter is in hand the fold's
    /// (`Folded::filters`). A place that list does not hold changes
    /// nothing, and with no league or a form that makes no query a
    /// toggle changes nothing, as a move: there is no list for it to
    /// change, and the rows a page still shows are another query's.
    /// `Move` picks the item whose
    /// row the move lands on, over the outline of the state as the acts
    /// before it left it (`Move`'s own doc), and its row is the
    /// document's `reveal`; with no league, a refused form or no item
    /// row, it changes nothing.
    ///
    /// **Drawn.** The corpus is the holder's for the league's realm, the
    /// live items. The listing is kept under that corpus and the league,
    /// the counted places under the corpus, the listing and the query
    /// ([`Kept::of`]). The outline is made of the counted places and the
    /// search shown; `list.rows` is its count and `list.drawn` its rows
    /// wanted, each item stretch asked of the search
    /// (`outline::rows`), at most [`crate::Wanted::MOST`] rows.
    /// Rows wanted at the pick begin half the count above the pick's row
    /// and reveal it. A cell is made from the item as `show` gives it,
    /// by id from the corpus (`Corpus::shown`), or from the row's own
    /// value where its column is computed; the card from the same.
    ///
    /// A store that fails, or one that moves faster than it can be read
    /// (`basis_moved`), is the error, and nothing is kept of it.
    pub fn ask(
        &mut self,
        store: &Store,
        intent: &Annotations,
        ask: &Ask,
        now: i64,
    ) -> Result<Document, SearchError> {
        todo!("not built: roadmap/briefs/desktop-window-w1.md")
    }
}
