//! `acquisition-window` — a resident window's rules: what it asks, what
//! a person did, and the document a page draws (C208). No listener and
//! no page are here; the desktop program (C202) links this crate, serves
//! its documents and draws them.
//!
//! Rulings: `decisions/frontends.md` (C16, C202, C206, C208),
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
//! Each of these is held by a type, a private field or a dependency
//! edge, and each names the mistake it rules out.
//!
//! - **A second spelling of the state.** The state's fields are private
//!   and its only codec is the address, a text the page never reads
//!   ([`State::read`], [`State::address`]).
//! - **A field in the page that the query does not know, or the
//!   reverse.** An input exists because a line of [`form::groups`] has
//!   it; the texts hold no other key, the document's form is made from
//!   the lines and so is the fold.
//! - **A filter of the trade site that means one thing here and another
//!   under `acq search --trade`.** A site line is made from the capture
//!   the search ships and means what the search's translation makes of
//!   it; no filter of the site is written in this crate ([`form::fold`]).
//! - **An edit that lands on another line than the one typed in.** A
//!   line a person adds has a key its search makes once and never
//!   again, and its inputs are named by it ([`stats::Stats`]).
//! - **An act that lands on another search than the one it names.** A
//!   search has a key the state makes once and never again, and shows
//!   a search by it ([`state::SearchKey`]).
//! - **A stat group that means one thing here and another on the
//!   site.** The groups are written as the site's `stats` and the
//!   search's translation reads them; a kind's inputs are the keys the
//!   translation takes for it ([`stats`]).
//! - **A finder that changes what is asked.** It is a function of the
//!   words and the build, and is handed no state ([`find::find`]).
//! - **A column that shows one value and orders by another.** A value's
//!   column is keyed by the value's text, which its cells show and a
//!   click on its head orders by ([`columns`]).
//! - **A column a person added that names a value's spelling or a label
//!   in the address.** It is held by the id of the value listing's entry,
//!   and what it reads and is headed by is the listing's
//!   ([`columns::Added`]).
//! - **Columns that change as the list scrolls.** The list of values is
//!   asked once, over every place of the league, and every stretch's ask
//!   names it ([`columns::Values`]).
//! - **Rows for a query the search refuses.** Only a [`form::Meant`]
//!   asks for a count or a row, and only the fold makes one, of a query
//!   the search bound. A refused form's document has no list
//!   ([`document::Body`]).
//! - **A list run wider than was asked for.** A text an input cannot read
//!   as its kind is no value to leave out: every text is read as its
//!   input's kind, in one place, before the fold writes anything, and one
//!   that is not is a refusal naming the input (`form::read`).
//! - **A row count that disagrees with the rows.** Both come from one
//!   walk of the [`outline::Outline`].
//! - **A kept thing found under a partial key, or dropped by hand.** A
//!   maker is a plain function of its sources, whose key is theirs; a
//!   slot has no way to be cleared ([`kept::Kept`]).
//! - **A flip of a place that outlives the filter it was made under.**
//!   The one way to change a form's text lets those flips go
//!   (`Search::edit`).
//! - **A listener, a send, a door or a clock.** The crate links the
//!   search and the store's read API alone, opens no file and reads no
//!   clock: the program hands it the handles and the time
//!   (`tools/arch-check.sh`, the edges and the two greps of this
//!   crate's sources).
//!
//! # C208 (verbatim)
//!
//! A resident window's rules are a crate of their own, which links the
//! search and the store alone. It serves nothing, sends nothing, opens
//! no file and reads no clock: the frontend that links it gives it the
//! handles it reads through and the time of each ask.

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

pub use document::Document;
pub use state::{Act, Ask, At, By, League, Move, SearchAct, SearchKey, State, Wanted};
pub use window::Window;
