//! `acquisition-window` — a resident window's rules: what it asks, what
//! a person did, and the document a page draws (C208). No listener and
//! no page are here; the desktop program (C202) links this crate, serves
//! its documents and draws them.
//!
//! Rulings: `decisions/frontends.md` (C16, C202, C206, C208, C209),
//! `decisions/search.md` (C98, C204); the cross-cutting ones are
//! `AGENTS.md`'s.
//!
//! # The shape
//!
//! A window is one function. A page sends an [`Ask`]: the address it
//! holds, what a person did since, and the rows it wants. It is answered
//! a [`Document`]: the address to hold next, and everything to draw.
//! [`Window::ask`] is that function, of its arguments and the store, and
//! [`Window`] holds only what C206 lets a window keep.
//!
//! Read in this order:
//!
//! 1. [`state`]: the state, its one codec (the address) and the acts.
//! 2. [`form`]: the form, made of the trade site's filters and the
//!    window's own lines, and the fold that makes a query of its texts
//!    or says why they make none.
//! 3. [`stats`]: the stat lines a person adds, each with a name of its
//!    own, and [`find`], the finder a stat is picked from.
//! 4. [`columns`]: the columns: Name, Price, the values the search in
//!    hand compares and the columns a person added, one list for the
//!    whole window.
//! 5. [`kept`]: what may be kept between asks, and why a stale thing
//!    cannot be found.
//! 6. [`outline`]: a league's places counted, and the list as one run of
//!    rows.
//! 7. [`document`]: what a page is handed.
//! 8. [`window`]: the function.
//!
//! # What cannot be written here
//!
//! Each module says what it rules out. Four of them span modules, each held
//! by a type or a dependency edge:
//!
//! - **Rows for a query the search refuses.** Only a [`form::Meant`] asks
//!   for a row, and a refused form's document has no list
//!   ([`document::Body`]).
//! - **A list run wider than was asked for.** A text an input cannot read
//!   is a refusal naming the input, never left out ([`form::fold`]).
//! - **An act or an edit that lands on another search or line.** Each has a
//!   key made once and never again ([`state::SearchKey`], [`stats::Stats`]).
//! - **A listener, a send, a door or a clock.** The crate links the
//!   search and the store's read API alone, opens no file and reads no
//!   clock: the program hands it the handles and the time
//!   (`tools/arch-check.sh`, the edges and the two greps of this
//!   crate's sources).

// The lint ratchet (C47, panics are for broken internal invariants
// only): an address, an ask and a store's rows are external input, and
// each is read without a panic.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod columns;
pub mod document;
pub mod find;
pub mod form;
pub mod kept;
pub mod outline;
pub mod state;
pub mod stats;
pub mod window;

pub use document::{Document, Fetch};
pub use state::{Act, Ask, At, By, League, Move, SearchAct, SearchKey, State, Wanted};
pub use window::Window;
