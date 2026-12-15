//! `acq-desktop` — the desktop window (C202): one account's items in a
//! browser's app window, laid out as the C++ app is, the search form, the
//! places as one scrolled list and the picked item's card side by side.
//! The program holds the account's corpus in memory and serves one page
//! that draws what the window's rules answer (C208); the page evaluates,
//! sorts, filters and composes nothing (C16, C46).
//!
//! Rulings: `decisions/frontends.md` (C16, C202, C206, C207, C208,
//! C209); the cross-cutting ones are `AGENTS.md`'s.
//!
//! # As built
//!
//! - **One account, opened read-only** (C124, a reader never migrates): the
//!   account is resolved once at the start, as every human frontend
//!   resolves one (`Frontend::human`, `Frontend::account`, `--account`),
//!   and opened by the verbs' read-only door (`Account::open_read_only`).
//!   A refusal is printed before anything is bound. The program connects
//!   to no daemon and writes nothing to the store.
//! - **Six routes under the token** (C138, the listener; C207, its one
//!   guard): `GET /` the page, `GET /assets/<name>` its files, compiled
//!   in ([`page`]), `POST /ask`, an [`Ask`] in and a
//!   [`acquisition_window::Document`] out, `POST /find`, a finder's
//!   words in and its entries out ([`acquisition_window::find`]), and
//!   `POST /here` and `POST /bye`, which the page sends as its script
//!   starts and as it leaves ([`launch::Presence`]). The ask and the
//!   find are POSTs for their bodies and write nothing. A body that is
//!   no ask or no find, or one that fails, answers `{"kind", "words"}`
//!   with a failing status. The window, the facts and the intent stand
//!   behind one lock, and an ask runs on a blocking thread at
//!   `acquisition_store::now()`; a find reads none of them and takes no
//!   lock.
//! - **The address is the URL's fragment** (C16, a page's identity is its
//!   URL): the page sends it unread and writes each answer's back.
//!   `--league` makes the address the window opens at, by asking the
//!   window itself to stand there; with none it opens on the leagues to
//!   choose from (no league is remembered: `decisions/frontends.md`, "Not
//!   doing").
//! - **What the store holds is said** (#480): where the store lists no
//!   league of the account's items, every document carries one sentence
//!   (`acquisition_window::Document::notice`), made once at the start by
//!   the verbs in this program's world
//!   (`acquisition_verbs::frontend::Frontend::no_league_held`): what the
//!   store holds, what fills it in words, and the one command that shows
//!   the account's sync policy, the first step, run as printed from a
//!   terminal as a refusal's `next` is. It prints no argument the program
//!   does not know (no league, realm or policy). It is handed to every
//!   ask, as its time is.
//! - **The tables are loaded as the program starts**
//!   (`acquisition_window::find::warm`), on a thread beside the
//!   opening of the account: the first ask of a finder waits for none.
//! - **The launch** ([`launch`]): the URL is the first line on stdout.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use acquisition_verbs::frontend::{Frontend, Opened};
use acquisition_window::find::Find;
use acquisition_window::{Act, Ask, League, Wanted, Window};
use anyhow::{Context as _, Result};
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use clap::Parser;

mod launch;
mod page;

/// The provenance channel of this program's door (C65); the window
/// writes no intent.
const VIA: &str = "desktop";

/// Your items in a window of their own: search, browse and read them,
/// reading this computer's store and sending nothing to Path of Exile.
#[derive(Parser)]
#[command(name = "acq-desktop", version)]
struct Args {
    /// The account whose items the window shows, by its name or uuid:
    /// needed where more than one account has signed in.
    #[arg(long)]
    account: Option<String>,
    /// The league the window opens in. With none, it opens on the leagues
    /// the store holds, to choose from.
    #[arg(long)]
    league: Option<String>,
    /// The realm of --league: pc, xbox, sony or poe2.
    #[arg(long, default_value = "pc", requires = "league")]
    realm: String,
    /// The browser to open the window in, by its executable, one of the
    /// Chromium family (Chrome, Brave, Edge or Chromium). With none, the
    /// first this program finds where it looks on this system.
    #[arg(long, value_name = "PATH")]
    browser: Option<PathBuf>,
    /// Open no window: print the window's address, serve it until
    /// Ctrl-C, and open it in a browser of your own.
    #[arg(long, conflicts_with = "browser")]
    no_window: bool,
}

/// C213 — this program allocates through mimalloc, as `acq` does: it
/// holds a corpus and replaces it, and macOS's allocator keeps the large
/// blocks a replaced corpus frees where mimalloc uses them again. A
/// global allocator is a program's, and no library crate links one. It
/// reads the `MIMALLOC_*` variables of the environment.
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> ExitCode {
    match run(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let words = acquisition_verbs::fault::failure_words_by(&e, |fault| {
                acquisition_verbs::ways::fault_words(fault, &Spelled)
            });
            eprintln!("acq-desktop: {words}");
            ExitCode::FAILURE
        }
    }
}

/// The program's spellings for the one maker of a fault's words
/// (`acquisition_verbs::ways::fault_words`, C11, C116): its own flags, and
/// for what only a terminal does, the CLI's command, which the person who
/// has this program has too.
struct Spelled;

impl acquisition_verbs::ways::Spelling for Spelled {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        match way {
            acquisition_verbs::refusal::Way::Accounts => Some("`acq accounts`".into()),
            _ => None,
        }
    }

    fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
        use acquisition_verbs::ways::Verb;
        match verb {
            Verb::PolicySet | Verb::FirstPolicy { .. } => " with `acq policy set`".into(),
        }
    }

    fn field(&self, field: &acquisition_verbs::ways::Field) -> String {
        use acquisition_verbs::ways::Field;
        match field {
            Field::League => "--league".into(),
            Field::Account => "--account".into(),
            Field::ReplaceAt { .. } => "a write, which this window never makes".into(),
        }
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            Act::FirstLogin { next } | Act::LoginAgain { next } | Act::MakeFile { next } => {
                format!(" — {next}")
            }
            Act::StartDaemon { next }
            | Act::DaemonAbsent { next, .. }
            | Act::ResumeJob { next }
            | Act::ReplaceDaemon { next, .. }
            | Act::FreeStore { next } => format!(" ({next})"),
        }
    }
}

/// What every ask reads and keeps: the window and the account's handles,
/// behind one lock.
struct Held {
    window: Window,
    opened: Opened,
}

/// What the routes share: what every ask reads, whether a page is there
/// ([`launch::Presence`]), and what a document says of the store where it
/// lists no league of the account's items, made once at the start
/// (`Frontend::no_league_held`).
struct Shared {
    held: Mutex<Held>,
    presence: launch::Presence,
    no_league_held: String,
}

type Desk = Arc<Shared>;

async fn run(args: Args) -> Result<()> {
    // what a finder's first ask and a stat line's first fold would load
    // is loaded now, on a thread of its own: a person's first keystroke
    // in a finder waits for no table
    tokio::task::spawn_blocking(acquisition_window::find::warm);
    let frontend = Frontend::human(VIA)?;
    let account = frontend.account(args.account.as_deref())?;
    let opened = account.open_read_only()?;
    let no_league_held = frontend.no_league_held(account.username());
    let league = match &args.league {
        Some(name) => Some(League::read(&args.realm, name).with_context(|| {
            format!(
                "no league {name:?} of the realm {:?}: a realm is pc, xbox, sony or poe2, \
                 and a league's name is not blank",
                args.realm
            )
        })?),
        None => None,
    };
    let opener = launch::Opener::chosen(args.no_window, args.browser.as_deref())?;
    let mut window = Window::new();
    // the address the window opens at: the window's own, after it is
    // asked to stand in the league
    let address = match league {
        Some(league) => {
            let ask = Ask {
                address: String::new(),
                acts: vec![Act::League(league)],
                rows: Wanted::default(),
            };
            window
                .ask(
                    &opened.facts,
                    &opened.intent,
                    &ask,
                    acquisition_store::now(),
                    &no_league_held,
                )?
                .address
        }
        None => String::new(),
    };
    let desk: Desk = Arc::new(Shared {
        held: Mutex::new(Held { window, opened }),
        presence: launch::Presence::new(),
        no_league_held,
    });
    let presence = desk.presence.clone();
    let listener = acquisition_loopback::bind().await?;
    let url = format!("{}{}", listener.url(), fragment(&address));
    let app = listener
        .routes()
        .route("/", get(home))
        .route("/assets/{name}", get(asset))
        .route("/ask", post(ask))
        .route("/find", post(find))
        .route("/here", post(here))
        .route("/bye", post(bye))
        .guarded(desk);
    launch::serve(app, &url, opener, presence).await
}

/// The address as a URL's fragment: `#` and every byte but the URL's
/// unreserved ones escaped, so the page's `decodeURIComponent` gives it
/// back whole; nothing for the empty address.
fn fragment(address: &str) -> String {
    if address.is_empty() {
        return String::new();
    }
    let mut out = String::from("#");
    for b in address.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(b))
            }
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

async fn home(State(desk): State<Desk>) -> Response {
    desk.presence.fetched();
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        page::PAGE,
    )
        .into_response()
}

async fn asset(Path(name): Path<String>) -> Response {
    match page::asset(&name) {
        Some((kind, body)) => ([(header::CONTENT_TYPE, kind)], body).into_response(),
        None => acquisition_loopback::refused(StatusCode::NOT_FOUND, "no such page"),
    }
}

/// `POST /ask`: the document that answers the body's ask, or what went
/// wrong as a kind and words.
async fn ask(State(desk): State<Desk>, body: Bytes) -> Response {
    let ask: Ask = match serde_json::from_slice(&body) {
        Ok(ask) => ask,
        Err(e) => {
            return failed(
                StatusCode::BAD_REQUEST,
                "not_an_ask",
                &format!("the page sent something that is no ask of the window: {e}"),
            );
        }
    };
    let answered = tokio::task::spawn_blocking(move || {
        let mut held = desk.held.lock().unwrap_or_else(PoisonError::into_inner);
        let Held { window, opened } = &mut *held;
        window.ask(
            &opened.facts,
            &opened.intent,
            &ask,
            acquisition_store::now(),
            &desk.no_league_held,
        )
    })
    .await;
    match answered {
        Ok(Ok(document)) => match serde_json::to_vec(&document) {
            Ok(json) => ([(header::CONTENT_TYPE, "application/json")], json).into_response(),
            Err(e) => failed(
                StatusCode::INTERNAL_SERVER_ERROR,
                "unwritten",
                &e.to_string(),
            ),
        },
        Ok(Err(e)) => failed(StatusCode::INTERNAL_SERVER_ERROR, &e.kind(), &e.to_string()),
        Err(e) => failed(
            StatusCode::INTERNAL_SERVER_ERROR,
            "broken",
            &format!("the window broke answering the ask: {e}"),
        ),
    }
}

/// `POST /find`: the entries that answer the body's ask of a finder, or
/// what went wrong as a kind and words. It reads no state of the
/// window's and takes no lock: an answer is of the words and the build
/// (`acquisition_window::find`).
async fn find(body: Bytes) -> Response {
    let ask: Find = match serde_json::from_slice(&body) {
        Ok(ask) => ask,
        Err(e) => {
            return failed(
                StatusCode::BAD_REQUEST,
                "not_a_find",
                &format!("the page sent something that is no ask of a finder: {e}"),
            );
        }
    };
    let found = tokio::task::spawn_blocking(move || acquisition_window::find::find(&ask)).await;
    match found {
        Ok(Ok(found)) => match serde_json::to_vec(&found) {
            Ok(json) => ([(header::CONTENT_TYPE, "application/json")], json).into_response(),
            Err(e) => failed(
                StatusCode::INTERNAL_SERVER_ERROR,
                "unwritten",
                &e.to_string(),
            ),
        },
        Ok(Err(e)) => failed(StatusCode::INTERNAL_SERVER_ERROR, "broken", &e.to_string()),
        Err(e) => failed(
            StatusCode::INTERNAL_SERVER_ERROR,
            "broken",
            &format!("the window broke answering the finder: {e}"),
        ),
    }
}

/// `POST /here`: a page's script has started, so the page is there. It
/// is answered with nothing, and what it means is the launch's to say
/// ([`launch::Presence`]).
async fn here(State(desk): State<Desk>) -> StatusCode {
    desk.presence.loaded();
    StatusCode::NO_CONTENT
}

/// `POST /bye`: the page is leaving. It is answered with nothing, and
/// what it means is the launch's to say ([`launch::Presence`]).
async fn bye(State(desk): State<Desk>) -> StatusCode {
    desk.presence.left();
    StatusCode::NO_CONTENT
}

/// A failed ask's answer: its kind and its words as JSON.
fn failed(status: StatusCode, kind: &str, words: &str) -> Response {
    let body = serde_json::json!({ "kind": kind, "words": words }).to_string();
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_fragment_escapes_all_but_the_unreserved_bytes() {
        assert_eq!(super::fragment(""), "");
        assert_eq!(
            super::fragment(r#"{"a":"b c/é"}"#),
            "#%7B%22a%22%3A%22b%20c%2F%C3%A9%22%7D"
        );
    }
}
