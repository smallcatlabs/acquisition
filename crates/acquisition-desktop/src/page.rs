//! The page and its files, compiled in (C202, one page that draws). The
//! page is presentation (C16, C46): it draws the documents the window's
//! rules answer and decides nothing from them, so a field, a column or a
//! card's section the rules gain is drawn with no change here.
//!
//! Each script owns one thing, and `tests/served.rs` reads the served files
//! for it; each says the rest in its own header:
//!
//! - `ask.js` asks: it alone sends, and writes the address into the URL.
//! - `draw.js` draws: a document in, the DOM out, by `textContent` and
//!   attributes, never markup, a storage or a cookie.
//! - `find.js` is the finder, wherever the drawer builds one.
//! - `listen.js` listens: an event in, an act or the rows wanted out.
//! - `update.js` is the bar: the login, the refreshes and a first run.
//!
//! A file that fails to load leaves the page's own words standing: each
//! script marks the page once it has run, and the stylesheet hides the
//! words where every script has.

/// The page, at `GET /`. Its files are named relative to it, so each
/// resolves under the token.
pub const PAGE: &str = include_str!("page/index.html");

const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";

/// Each file the page names: its name under `assets/`, its type and its
/// text.
const FILES: &[(&str, &str, &str)] = &[
    ("page.css", CSS, include_str!("page/page.css")),
    ("draw.js", JS, include_str!("page/draw.js")),
    ("ask.js", JS, include_str!("page/ask.js")),
    ("find.js", JS, include_str!("page/find.js")),
    ("listen.js", JS, include_str!("page/listen.js")),
    ("update.js", JS, include_str!("page/update.js")),
];

/// The file `name`, with its type; none for a name the page has not.
pub fn asset(name: &str) -> Option<(&'static str, &'static str)> {
    FILES
        .iter()
        .find(|(file, _, _)| *file == name)
        .map(|(_, kind, text)| (*kind, *text))
}
