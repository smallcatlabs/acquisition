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
//!   resolves one (`Frontend::window`, `Frontend::account`, `--account`),
//!   and opened by the verbs' read-only door (`Account::open_read_only`).
//!   A refusal is printed before anything is bound. The program writes
//!   nothing to the store.
//! - **Update is `acq refresh --apply`** (C232, a click in the window is a
//!   command typed at the terminal): the league the window stands in
//!   refreshed under the account's stored sync policy, one round a click
//!   (`acquisition_verbs::Round`), in the terminal's sentences.
//! - **A refresh started elsewhere is shown** beside the window's own, by
//!   an agent, a terminal or the window before it was started again, with
//!   its Stop, and at its end its report until it is dismissed
//!   (`acquisition_verbs::Refreshes`). The window contacts the daemon at a
//!   click, to follow an open refresh, and to look for one as it opens and
//!   when the facts move; at no other time, so it never keeps a daemon
//!   from its idle exit (C3). Every contact is through the window's door
//!   (`Frontend::window`, C233): `acq`'s use door whole, which starts
//!   `acqd` where none runs, unless the `acqd` beside the program is no
//!   longer the file it was when the window opened, which is said and
//!   reaches none. The program holds no connection, and closing the
//!   window stops no refresh (C27).
//! - **Ten routes under the token** (C138, the listener; C207, its one
//!   guard): `GET /` the page, `GET /assets/<name>` its files, compiled
//!   in ([`page`]), `POST /ask`, an [`Ask`] in and a
//!   [`acquisition_window::Document`] out, `POST /find`, a finder's
//!   words in and its entries out ([`acquisition_window::find`]),
//!   `POST /here` and `POST /bye`, which the page sends as its script
//!   starts and as it leaves ([`launch::Presence`]), and the refreshes'
//!   four, each one call of theirs: `POST /update`, the window's
//!   address in (Update), `GET /update`, one reading, and `POST
//!   /update/stop` and `POST /update/dismiss`, a refresh's job in (Stop,
//!   and Dismiss of one started elsewhere that is over). Each answers one
//!   shape, all that the page draws of them ([`answered`]): the
//!   refreshes' document (`acquisition_verbs::RefreshesDocument`: `round`,
//!   `others` and `again`, the seconds to the next reading);
//!   `refused`, what the last click was refused for, until one is
//!   accepted; and `basis`, the one the store stands at, the feed line
//!   that says only that a basis moved (C16).
//!   The ask and the find are POSTs for their bodies and write
//!   nothing. A body that is no ask, no find or no click, or an ask or a
//!   find that fails, answers `{"kind", "words"}` with a failing
//!   status. The window, the facts and the intent stand behind one lock,
//!   and an ask runs on a blocking thread at `acquisition_store::now()`;
//!   a find reads none of them and takes no lock. The refresh stands behind
//!   a lock of its own, which no ask takes, and its answer waits for no
//!   ask: while one holds the window, the basis is left out.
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
use std::sync::{Arc, Mutex, PoisonError, TryLockError};

use acquisition_search::corpus::Basis;
use acquisition_verbs::Refreshes;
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

/// The name of the button that is `acq refresh --apply` (C232), as a
/// refusal names it.
const UPDATE: &str = "Update";

/// A click on Update in a window that stands in no league.
const NO_LEAGUE: &str = "Update refreshes the league the window stands in: choose a league first";

/// Your items in a window of their own: search, browse and read them from
/// this computer's store, and bring the league on screen up to date with
/// Update, as `acq refresh --apply` does.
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
/// (`acquisition_verbs::ways::fault_words`, C11, C116), which leaves out a
/// clause this window has no word for:
///
/// - its one button, Update, for the refresh it is (C232);
/// - `--account`, the one field it is asked for at its start, said on the
///   terminal that launched it; no field asked at a click (a league the
///   policy does not cover, a policy written whole), which no control of
///   the window fills;
/// - where the window has no way of its own, a person's act at a
///   terminal, the CLI's command, which the person who has this program
///   has too (C143): a login until the window signs in (#581); a policy
///   written until the window edits one (#302); a daemon started or
///   stopped while a round stays open, which Update answers with the open
///   round and Stop with a cancel, neither starting one (C10, #588).
struct Spelled;

impl acquisition_verbs::ways::Spelling for Spelled {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        use acquisition_verbs::refusal::Way;
        match way {
            Way::Accounts => Some("`acq accounts`".into()),
            // the button that is `acq refresh --apply` (C232)
            Way::RefreshPlan { .. } | Way::RefreshApply { .. } => Some(UPDATE.into()),
            _ => None,
        }
    }

    fn verb(&self, verb: &acquisition_verbs::ways::Verb) -> String {
        use acquisition_verbs::ways::Verb;
        match verb {
            // each as its fault places it: the subject after a colon, a
            // clause after "declare one first"
            Verb::PolicySet { .. } => "a policy set with `acq policy set`".into(),
            Verb::FirstPolicy { .. } => " with `acq policy set`".into(),
        }
    }

    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        use acquisition_verbs::ways::Field;
        match field {
            Field::Account => Some("--account".into()),
            Field::League | Field::ReplaceAt { .. } => None,
        }
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            Act::FirstLogin { next } | Act::LoginAgain { next } | Act::MakeFile { next } => {
                format!(" — {next}")
            }
            Act::StartDaemon { next } | Act::FreeStore { next } => format!(" ({next})"),
            // each as its fault places it: before the fault, after its
            // colon, after its semicolon
            Act::DaemonAbsent { next, .. } => format!("no daemon running ({next}): "),
            Act::ResumeJob { next } => format!("a daemon resumes it ({next})"),
            Act::ReplaceDaemon { next, .. } => (*next).to_string(),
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
/// ([`launch::Presence`]), what a document says of the store where it
/// lists no league of the account's items, made once at the start
/// (`Frontend::no_league_held`), and the refreshes, behind a lock of
/// their own that a reading holds across its contact with the daemon.
struct Shared {
    held: Mutex<Held>,
    presence: launch::Presence,
    no_league_held: String,
    refresh: tokio::sync::Mutex<Refresh>,
}

/// What the program keeps of the account's refreshes, and every answer
/// about them says: the page keeps none of it, so a page that lost an
/// answer, or is loaded again, reads the same.
struct Refresh {
    /// The round the last accepted Update started, and the refreshes
    /// started elsewhere.
    shown: Refreshes,
    /// What the last click was refused for, its `kind` and its `words`;
    /// none once a click is accepted.
    refused: Option<serde_json::Value>,
}

type Desk = Arc<Shared>;

async fn run(args: Args) -> Result<()> {
    // what a finder's first ask and a stat line's first fold would load
    // is loaded now, on a thread of its own: a person's first keystroke
    // in a finder waits for no table
    tokio::task::spawn_blocking(acquisition_window::find::warm);
    let frontend = Frontend::window(VIA)?;
    let account = frontend.account(args.account.as_deref())?;
    let opened = account.open_read_only()?;
    let shown = account.refreshes()?;
    let no_league_held = frontend.no_league_held(&account);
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
        refresh: tokio::sync::Mutex::new(Refresh {
            shown,
            refused: None,
        }),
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
        .route("/update", get(read).post(update))
        .route("/update/stop", post(stop))
        .route("/update/dismiss", post(dismiss))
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

/// `POST /update`, a click on Update (C232: `acq refresh --apply` for
/// the league the window stands in, the address in the body's
/// `address`; refused where it stands in none), and, whatever comes of it,
/// a look for the refreshes started elsewhere ([`Refreshes::update`]).
/// Answered as submitted, with no reading.
async fn update(State(desk): State<Desk>, body: Bytes) -> Response {
    let Some(address) = field(&body, "address").and_then(|v| v.as_str().map(str::to_string)) else {
        return failed(
            StatusCode::BAD_REQUEST,
            "not_a_click",
            "the page sent something that is no click on Update: it carries the window's address \
             alone",
        );
    };
    let mut refresh = desk.refresh.lock().await;
    let state = acquisition_window::State::read(&address);
    let league = state
        .league()
        .map(|league| (league.realm.as_str(), league.name.as_str()))
        .ok_or_else(|| acquisition_verbs::Fault::Other(anyhow::anyhow!(NO_LEAGUE)));
    match refresh.shown.update(league).await {
        Ok(()) => refresh.refused = None,
        Err(fault) => refresh.refuse(
            fault.kind(),
            &acquisition_verbs::ways::fault_words(&fault, &Spelled),
        ),
    }
    answered(&desk, refresh.said()).await
}

/// `GET /update`: one reading of the refreshes, then they as they stand;
/// which readings contact a daemon is [`Refreshes::read`]'s.
async fn read(State(desk): State<Desk>) -> Response {
    let mut refresh = desk.refresh.lock().await;
    refresh.shown.read().await;
    answered(&desk, refresh.said()).await
}

/// `POST /update/stop`, a click on Stop (`acq cancel` of a refresh's job,
/// named in the body's `job_id`): a refresh the window shows, whoever
/// started it, is stopped while it is open and otherwise answered as it
/// stands, its end, contacting nothing; any other job is refused and
/// nothing is cancelled ([`Refreshes::stop`]).
async fn stop(State(desk): State<Desk>, body: Bytes) -> Response {
    let Some(job) = field(&body, "job_id").and_then(|v| v.as_u64()) else {
        return failed(
            StatusCode::BAD_REQUEST,
            "not_a_click",
            "the page sent something that is no click on Stop: it carries the job's number alone",
        );
    };
    let mut refresh = desk.refresh.lock().await;
    if refresh.shown.stop(job).await {
        refresh.refused = None;
    } else {
        refresh.refuse(
            "refused",
            &format!("this window shows no refresh as job {job}: nothing was stopped"),
        );
    }
    answered(&desk, refresh.said()).await
}

/// `POST /update/dismiss`, a click on Dismiss under a refresh started
/// elsewhere that is over, named in the body's `job_id`: it is shown no
/// more, and nothing is contacted ([`Refreshes::dismiss`]).
async fn dismiss(State(desk): State<Desk>, body: Bytes) -> Response {
    let Some(job) = field(&body, "job_id").and_then(|v| v.as_u64()) else {
        return failed(
            StatusCode::BAD_REQUEST,
            "not_a_click",
            "the page sent something that is no click on Dismiss: it carries the job's number \
             alone",
        );
    };
    let mut refresh = desk.refresh.lock().await;
    refresh.shown.dismiss(job);
    refresh.refused = None;
    answered(&desk, refresh.said()).await
}

/// The one field `name` of a body that is a JSON object of that field
/// alone; none for any other body.
fn field(body: &[u8], name: &str) -> Option<serde_json::Value> {
    match serde_json::from_slice(body).ok()? {
        serde_json::Value::Object(mut object) if object.len() == 1 => object.shift_remove(name),
        _ => None,
    }
}

impl Refresh {
    /// A click refused: the refreshes are left as they stand.
    fn refuse(&mut self, kind: &str, words: &str) {
        self.refused = Some(serde_json::json!({ "kind": kind, "words": words }));
    }

    /// The refreshes as they stand, all that the page draws of them: their
    /// document ([`acquisition_verbs::RefreshesDocument`]), and `refused`,
    /// what the last click was refused for, absent once a click is
    /// accepted.
    fn said(&self) -> serde_json::Value {
        let mut said = serde_json::json!(self.shown.document(&Spelled));
        if let Some(refused) = &self.refused {
            said["refused"] = refused.clone();
        }
        said
    }
}

/// What each of the refresh's routes answers, a refused click too, whole,
/// so that an answer takes the place of the one before: the refreshes as
/// `said` ([`Refresh::said`]), and `basis`, the one the store stands at,
/// read after them, so a refresh's end is never told ahead of its last
/// landing; null where the store cannot be read, the basis of no answer,
/// so the page asks and that ask's refusal says why; absent where an ask
/// holds the window, whose own answer carries one.
async fn answered(desk: &Desk, mut said: serde_json::Value) -> Response {
    let desk = Arc::clone(desk);
    let basis = tokio::task::spawn_blocking(move || {
        let held = match desk.held.try_lock() {
            Ok(held) => held,
            Err(TryLockError::Poisoned(held)) => held.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        Some(Basis::standing(&held.opened.facts, &held.opened.intent).ok())
    })
    .await
    .unwrap_or(Some(None));
    if let Some(basis) = basis {
        said["basis"] = serde_json::json!(basis);
    }
    let json = [(header::CONTENT_TYPE, "application/json")];
    (json, said.to_string()).into_response()
}

/// A failed ask's answer: its kind and its words as JSON.
fn failed(status: StatusCode, kind: &str, words: &str) -> Response {
    let body = serde_json::json!({ "kind": kind, "words": words }).to_string();
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

#[cfg(test)]
mod tests {
    /// Every fault's words in this program's spelling, over the verbs'
    /// one table of them, read as a sentence: no space doubled, none at
    /// either end. A league the policy does not cover is refused at a
    /// click, where the window has no league to name but the one it
    /// stands in: a row that covers one says the cause alone.
    #[test]
    fn every_faults_words_are_spaced_as_one_sentence() {
        use acquisition_verbs::fault::Fault;
        for fault in acquisition_verbs::ways::remedy_rows() {
            let words = acquisition_verbs::ways::fault_words(&fault, &super::Spelled);
            assert!(!words.contains("  "), "{words:?}");
            assert_eq!(words.trim(), words, "{words:?}");
            if let Fault::NotCovered { covered, .. } = &fault
                && !covered.is_empty()
            {
                assert_eq!(words, fault.to_string());
            }
        }
    }

    #[test]
    fn a_fragment_escapes_all_but_the_unreserved_bytes() {
        assert_eq!(super::fragment(""), "");
        assert_eq!(
            super::fragment(r#"{"a":"b c/é"}"#),
            "#%7B%22a%22%3A%22b%20c%2F%C3%A9%22%7D"
        );
    }
}
