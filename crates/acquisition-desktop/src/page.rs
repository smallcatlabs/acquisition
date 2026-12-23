//! The page and its files, compiled in (C202, one page that draws). The
//! page is presentation (C16, C46): it draws the documents the window's
//! rules answer and decides nothing from them, so a field, a column or a
//! card's section the rules gain is drawn with no change here.
//!
//! Each script owns one thing, and a test reads the served files for it
//! (`tests/served.rs`):
//!
//! - `ask.js` asks: the one script that sends (`fetch(`, and
//!   `sendBeacon` as its script starts and as the page leaves) and writes
//!   the address into the URL (`history.`). It holds the address, the acts
//!   not yet sent and the one ask in flight; acts made meanwhile ride the
//!   next ask, sent as the answer lands, so no answer arrives out of order
//!   and none is discarded, and edits of one input waiting side by side
//!   are one. A failed ask's acts wait for the next ask: an act's, or that
//!   of the Try again the drawer puts beside the failure's words. By
//!   itself it asks where the store stands at another basis than the last
//!   answer's, an ask the program did not answer leaving none, and for
//!   nothing else. A finder's ask goes beside them, the
//!   newest of one finder alone answered, and so do the bar's.
//! - `draw.js` draws: a document in, the DOM out, by `textContent` and
//!   attributes, never markup, a storage or a cookie. What an answer does
//!   not change stays the node it was.
//! - `find.js` is the finder: the box, its list, the mark and the keys,
//!   wherever the drawer builds one (a stat finder in the stat section,
//!   the column finder after the list's heads). It asks through the
//!   asker, and its pick is an act.
//! - `listen.js` listens: an event in, an act or the rows wanted out.
//! - `update.js` is the bar's login and refreshes (C232, Update is `acq
//!   refresh --apply --to-end`, Sign in `acq auth`) and an account's first
//!   run, its leagues to pick from: the program's last answer
//!   drawn, and nothing else kept of it. The login's lines are its
//!   document's texts, its link a text and no control, and its button,
//!   Sign in, is off while it waits; the bar names the account the
//!   window stands in, and with none that button is all there is to
//!   click. A
//!   refresh's lines are its document's texts in its order, whatever they
//!   are, the window's own round's first with what the last click was
//!   refused for; the bar's button is Update, or Stop while that round is
//!   open, and each refresh started elsewhere has its own, Stop or, once
//!   it is over, Dismiss; and the page's one timer reads again when the
//!   program says, else at the idle pace, which is the script's. It asks
//!   through the asker, and hands it the basis.

/// The page, at `GET /`. Its files are named relative to it, so each
/// resolves under the token.
pub const PAGE: &str = include_str!("page/index.html");

/// Each file the page names: its name under `assets/`, its type and its
/// text.
const FILES: &[(&str, &str, &str)] = &[
    (
        "page.css",
        "text/css; charset=utf-8",
        include_str!("page/page.css"),
    ),
    (
        "draw.js",
        "text/javascript; charset=utf-8",
        include_str!("page/draw.js"),
    ),
    (
        "ask.js",
        "text/javascript; charset=utf-8",
        include_str!("page/ask.js"),
    ),
    (
        "find.js",
        "text/javascript; charset=utf-8",
        include_str!("page/find.js"),
    ),
    (
        "listen.js",
        "text/javascript; charset=utf-8",
        include_str!("page/listen.js"),
    ),
    (
        "update.js",
        "text/javascript; charset=utf-8",
        include_str!("page/update.js"),
    ),
];

/// The file `name`, with its type; none for a name the page has not.
pub fn asset(name: &str) -> Option<(&'static str, &'static str)> {
    FILES
        .iter()
        .find(|(file, _, _)| *file == name)
        .map(|(_, kind, text)| (*kind, *text))
}
