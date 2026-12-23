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
//! - **One account, one write of its intent**: it is resolved once at
//!   the start, as every human frontend resolves one
//!   (`Frontend::window`, `Frontend::account`, `--account`), opened once
//!   by the verbs' writing door, which brings a file an older build wrote
//!   to this build's format (C124, C193), and read through their
//!   read-only door (`Account::open_read_only`).
//!   A refusal is printed before anything is bound; no account on disk,
//!   several with none named, and one whose file of prices and sync policy
//!   is missing, are none to stand in, and the window opens on Sign in
//!   (`Frontend::window_opens`). The
//!   account is set once, at the start or by the first login that
//!   succeeds, and never changes: the list, the bar and what Update is for
//!   read it from one value ([`Shared::stood`]). The program writes
//!   to the store in two places more, each through the verbs: where a
//!   login it made ends, the account opened once by that door, which
//!   makes the files a reader needs; and at a click on a league of a first
//!   run, which adds it to the sync policy.
//! - **Sign in is `acq auth`** (C13, a person's act; C232): a login the
//!   daemon makes and holds (`acquisition_verbs::SignIn`), its link handed
//!   once to the person's own browser, never to the window's and to none
//!   under `--no-window`. No answer of the daemon's carries a token, so
//!   the program holds none (invariant 5), and it sends GGG nothing. A
//!   login that succeeds stands a window with no account in the one it
//!   signed in, the address kept; a window that stands in one says who
//!   signed in and changes nothing. The bar names the account the window
//!   stands in, so whose items these are is never the login's to say.
//! - **Update is `acq refresh --apply --to-end`** (C232, a click in the
//!   window is a command typed at the terminal): the league the window
//!   stands in refreshed under the account's stored sync policy, round
//!   after round (`acquisition_verbs::Round`), in the terminal's
//!   sentences. A round after the first is submitted by a reading, which
//!   the page asks for, so a window closed starts no other.
//! - **A new account's first league is picked here**
//!   (`acquisition_verbs::FirstRun`), while its store holds no tab and no
//!   fetched character: its leagues and characters are looked up as `acq
//!   leagues` and `acq characters` do, once a login in this window signs
//!   in the account it stands in, or at a click; and a click on a league
//!   is `acq policy keep` and then Update. It is the one write of intent a
//!   page makes (C168, a page writes intent as the verbs do), at the
//!   revision the league was offered at; refused, it starts no Update.
//! - **A refresh started elsewhere is shown** beside the window's own, by
//!   an agent, a terminal or the window before it was started again, with
//!   its Stop, and at its end its report until it is dismissed
//!   (`acquisition_verbs::Refreshes`). The window contacts the daemon at a
//!   click, to follow an open refresh or a pending login, and to look for
//!   a refresh as it opens and when the facts move; at no other time, so
//!   it never keeps a daemon from its idle exit (C3); a first run's
//!   look-up is followed as a login is. Every contact is through the window's
//!   door (`Frontend::window`, C233): `acq`'s use door whole, which starts
//!   `acqd` where none runs, unless the `acqd` beside the program is no longer
//!   the file it was when the window opened, which is said and reaches none.
//!   The program holds no connection, and closing the window stops no job
//!   already submitted (C27).
//! - **Thirteen routes under the token** (C138, the listener; C207, its one
//!   guard): `GET /` the page, `GET /assets/<name>` its files, compiled
//!   in ([`page`]), `POST /ask`, an [`Ask`] in and a
//!   [`acquisition_window::Document`] out, `POST /find`, a finder's
//!   words in and its entries out ([`acquisition_window::find`]),
//!   `POST /here` and `POST /bye`, which the page sends as its script
//!   starts and as it leaves ([`launch::Presence`]), and the bar's seven:
//!   `POST /login` (Sign in) and `POST /first` (the first run's look-up),
//!   whose bodies are not read, `POST /keep`, a league of the first run,
//!   its realm and the revision it was offered at in, and the refreshes'
//!   four, each one call of theirs: `POST /update`, the window's
//!   address in (Update), `GET /update`, one reading, and `POST
//!   /update/stop` and `POST /update/dismiss`, a refresh's job in (Stop,
//!   and Dismiss of one started elsewhere that is over). One reading reads
//!   all of them. Each answers one shape, all that the page draws of them
//!   ([`answered`]): `account`, the name of the one the window stands in,
//!   null with none; `login`, a login's document
//!   (`acquisition_verbs::SignInDocument`), where there is one; the
//!   refreshes' document (`acquisition_verbs::RefreshesDocument`: `round`,
//!   `others` and `again`, the seconds to the next reading, the login's
//!   where that is sooner); `first`, the first run's document
//!   (`acquisition_verbs::FirstRunDocument`), while it stands; `stands`,
//!   that the league last picked was set up before, until the next click;
//!   `refused`, what the last click was refused for, its `kind` and its
//!   words, `error`, and for a league's click the verbs' refusal whole
//!   (C168; `acquisition_verbs::refusal::document`), until one is
//!   accepted or a login succeeds; and `basis`, the one the store stands
//!   at, the feed line that says only that a basis moved (C16).
//!   The ask and the find are POSTs for their bodies and write
//!   nothing. A body that is no ask, no find or no click, or an ask or a
//!   find that fails, answers `{"kind", "words"}` with a failing
//!   status; an ask while no account stands is answered 204, with nothing,
//!   the bar saying why. The window, the facts and the intent stand behind one lock,
//!   and an ask runs on a blocking thread at `acquisition_store::now()`;
//!   a find reads none of them and takes no lock. The refresh stands behind
//!   a lock of its own, which no ask takes, and its answer waits for no
//!   ask: while one holds the window, the basis is left out.
//! - **The address is the URL's fragment** (C16, a page's identity is its
//!   URL): the page sends it unread and writes each answer's back.
//!   `--league` makes the address the window opens at, by asking the
//!   window itself to stand there, its realm where `--realm` names none
//!   settled as a read's is (C235, `Opened::read_place`); with none, or
//!   with no account to settle its realm over, the window opens on the
//!   leagues to choose from (no league is remembered:
//!   `decisions/frontends.md`, "Not doing").
//! - **What the store holds is said** (#480): where the store lists no
//!   league of the account's items, every document carries one sentence
//!   ([`NOTHING_YET`], `acquisition_window::Document::notice`), handed to
//!   every ask, as its time is.
//! - **The tables are loaded as the program starts**
//!   (`acquisition_window::find::warm`), on a thread beside the
//!   opening of the account: the first ask of a finder waits for none.
//! - **The launch** ([`launch`]): the URL is the first line on stdout.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, TryLockError};

use acquisition_search::corpus::Basis;
use acquisition_verbs::frontend::{Account, Frontend, Opened};
use acquisition_verbs::{
    Fault, FirstRun, Kept, NoAccount, Opens, Refreshes, SignIn, WindowAccount,
};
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

/// The provenance channel of this program's door (C65), and of the one
/// intent it writes, a first league kept.
const VIA: &str = "desktop";

/// The name of the button that is `acq refresh --apply --to-end` (C232), as a
/// refusal names it.
const UPDATE: &str = "Update";

/// How the window's reader signs in (C143, a way on is a value each
/// surface spells): its button, whose words the page writes.
const SIGN_IN: &str = "click Sign in";

/// A click on Update in a window that stands in no league.
const NO_LEAGUE: &str = "Update refreshes the league the window stands in: choose a league first";

/// What a document says where the store lists no league of the account's
/// items.
const NOTHING_YET: &str = "None of this account's leagues has been updated yet.";

/// What a click on a league offered before the sync policy changed is
/// refused for, in place of the write's own words, which are the
/// terminal's: the answer offers the leagues again as they now stand.
const CHANGED_ELSEWHERE: &str = "The leagues this account keeps were changed somewhere else since \
                                 this list was made, so nothing was saved and nothing was \
                                 started: click the league again";

/// What is said of the window's own refresh while it is open.
const MEANWHILE: &str = "This can take a while: what has arrived is in the list below, and the \
                         download goes on to its end only while this window is open.";

/// Your items in a window of their own: search, browse and read them from
/// this computer's store, and bring the league on screen up to date with
/// Update, as `acq refresh --apply --to-end` does. A new account picks its
/// first league here, which the window then downloads whole, or what its
/// sync policy names of it already. Sign in logs an account in through your own
/// browser, as `acq auth` does; with no account on this computer, or with
/// several and none named, the window opens on it and shows the one that signs
/// in. A window shows one account for as long as it is open.
#[derive(Parser)]
#[command(name = "acq-desktop", version)]
struct Args {
    /// The account whose items the window shows, by its name or uuid.
    /// With none, the one on this computer; where there are several, the
    /// window opens on Sign in and shows the one that signs in.
    #[arg(long)]
    account: Option<String>,
    /// The league the window opens in. With none, it opens on the leagues
    /// the store holds, to choose from.
    #[arg(long)]
    league: Option<String>,
    /// The realm of --league: pc, xbox, sony or poe2. With none, the one
    /// the sync policy names the league in, or the only one it names;
    /// where it names none, the same of the realms the store holds. Where
    /// there are several or none, name one. A window that opens on Sign
    /// in needs it, and with none opens on the leagues to choose from.
    #[arg(long, requires = "league")]
    realm: Option<String>,
    /// The browser to open the window in, by its executable, one of the
    /// Chromium family (Chrome, Brave, Edge or Chromium). With none, the
    /// first this program finds where it looks on this system.
    #[arg(long, value_name = "PATH")]
    browser: Option<PathBuf>,
    /// Open no window: print the window's address, serve it until
    /// Ctrl-C, and open it in a browser of your own. A login's link is
    /// shown and opened nowhere.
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
                acquisition_verbs::ways::fault_words(fault, &Spelled::Start)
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
///   has too (C143): a policy written, but for a first league's, until the
///   window edits one (#302);
///   another build's daemon stopped while a round stays open, which Update
///   answers with the open round and Stop with a cancel, neither replacing
///   it (C10); but no daemon running needs no act of a terminal's: the
///   round is over once it is seen to be gone, and Update starts one;
/// - a login, by its button in the window; at the start, where a refusal
///   leaves no window to click in, by the CLI's command.
enum Spelled {
    /// A refusal at the start, read on the terminal.
    Start,
    Window,
}

impl acquisition_verbs::ways::Spelling for Spelled {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        use acquisition_verbs::refusal::Way;
        match way {
            Way::Accounts => Some("`acq accounts`".into()),
            // the button that is `acq refresh --apply --to-end` (C232)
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
            Act::FirstLogin { next } | Act::LoginAgain { next } => {
                format!(" — {}", self.login().as_deref().unwrap_or(next))
            }
            Act::MakeFile { next } => format!(" — {next}"),
            Act::StartDaemon { next } | Act::FreeStore { next } => format!(" ({next})"),
            // each as its fault places it: before the fault, after its
            // colon, after its semicolon
            Act::DaemonAbsent { next, .. } => format!("no daemon running ({next}): "),
            Act::ResumeJob { .. } => "the next daemon resumes it".into(),
            Act::ReplaceDaemon { next, .. } => (*next).to_string(),
        }
    }

    fn login(&self) -> Option<String> {
        matches!(self, Spelled::Window).then(|| SIGN_IN.into())
    }
}

/// The account the window stands in, whole: what an ask reads, what the
/// bar shows of it and what Update is for, so none of them can be of
/// another.
struct Stood {
    account: Account,
    /// What every ask reads and keeps, behind one lock.
    held: Mutex<Held>,
    /// The refresh the last accepted Update started and those started
    /// elsewhere, taken under the bar's lock alone.
    refreshes: tokio::sync::Mutex<Refreshes>,
    /// The account's first run, taken under the bar's lock alone.
    first: tokio::sync::Mutex<FirstRun>,
}

struct Held {
    window: Window,
    opened: Opened,
}

impl Stood {
    fn of(stands: WindowAccount) -> Stood {
        let WindowAccount {
            account,
            opened,
            refreshes,
            first,
        } = stands;
        Stood {
            held: Mutex::new(Held {
                window: Window::new(),
                opened,
            }),
            refreshes: tokio::sync::Mutex::new(refreshes),
            first: tokio::sync::Mutex::new(first),
            account,
        }
    }

    /// The realm the league `name` is read in where none is named (C235),
    /// or its refusal behind the flag that names one, which the shared
    /// words do not say (C143).
    fn realm_of(&self, name: &str) -> Result<String> {
        let held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let read = held.opened.read_place(None, Some(name));
        let (realm, _) =
            read.context("`--realm` beside `--league` names the realm to open it in")?;
        Ok(realm.to_string())
    }

    fn ask(
        &self,
        ask: &Ask,
    ) -> Result<acquisition_window::Document, acquisition_search::SearchError> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let Held { window, opened } = &mut *held;
        window.ask(
            &opened.facts,
            &opened.intent,
            ask,
            acquisition_store::now(),
            NOTHING_YET,
        )
    }
}

/// What the routes share: the account the window stands in, set once and
/// never changed, none until then; whether a page is there
/// ([`launch::Presence`]); and the bar, behind a lock that a reading holds
/// across its contact with the daemon.
struct Shared {
    stood: OnceLock<Stood>,
    presence: launch::Presence,
    bar: tokio::sync::Mutex<Bar>,
    /// Whether a login's link is opened in the person's browser: not under
    /// `--no-window`.
    opens: bool,
}

/// What the program keeps of the login and of the last click, and every
/// answer about them says: the page keeps none of it, so a page that lost
/// an answer, or is loaded again, reads the same.
struct Bar {
    login: SignIn,
    /// What the last click was refused for: its `kind` and its text,
    /// `error`, and for a league's click the verbs' refusal whole
    /// ([`keep`]); none once a click is accepted or a login succeeds.
    refused: Option<serde_json::Value>,
    /// That the league last picked was set up before, and how; none once
    /// another click is accepted.
    stands: Option<String>,
    /// Why no account stands, said while none does and no login waits;
    /// none where the window opened in one.
    nobody: Option<NoAccount>,
}

type Desk = Arc<Shared>;

/// The league `name` of `realm`, or why there is none to stand in.
fn league_named(realm: &str, name: &str) -> Result<League> {
    League::read(realm, name).with_context(|| {
        format!(
            "no league {name:?} of the realm {realm:?}: a realm is pc, xbox, sony or poe2, \
             and a league's name is not blank"
        )
    })
}

async fn run(args: Args) -> Result<()> {
    // what a finder's first ask and a stat line's first fold would load
    // is loaded now, on a thread of its own: a person's first keystroke
    // in a finder waits for no table
    tokio::task::spawn_blocking(acquisition_window::find::warm);
    let frontend = Frontend::window(VIA)?;
    let (stood, nobody) = match frontend.window_opens(args.account.as_deref())? {
        Opens::In(stands) => (OnceLock::from(Stood::of(*stands)), None),
        Opens::OnSignIn(nobody) => (OnceLock::new(), Some(nobody)),
    };
    let league = match (&args.league, &args.realm, stood.get()) {
        (Some(name), Some(realm), _) => Some(league_named(realm, name)?),
        (Some(name), None, Some(stood)) => Some(league_named(&stood.realm_of(name)?, name)?),
        (Some(_), None, None) => {
            eprintln!(
                "the window opens on Sign in, and then on the leagues to choose from: \
                 `--realm` beside `--league` opens it in that league"
            );
            None
        }
        (None, ..) => None,
    };
    let opener = launch::Opener::chosen(args.no_window, args.browser.as_deref())?;
    // the address the window opens at: the window's own, after it is
    // asked to stand in the league; with no account to ask over, the
    // league alone, which the first ask over one stands in
    let address = match (league, stood.get()) {
        (Some(league), Some(stood)) => {
            stood
                .ask(&Ask {
                    address: String::new(),
                    acts: vec![Act::League(league)],
                    rows: Wanted::default(),
                })?
                .address
        }
        (Some(league), None) => {
            let league = serde_json::json!({ "league": league }).to_string();
            acquisition_window::State::read(&league).address()
        }
        (None, _) => String::new(),
    };
    let desk: Desk = Arc::new(Shared {
        stood,
        presence: launch::Presence::new(),
        bar: tokio::sync::Mutex::new(Bar {
            login: frontend.sign_in(),
            refused: None,
            stands: None,
            nobody,
        }),
        opens: !args.no_window,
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
        .route("/login", post(login))
        .route("/first", post(look_up))
        .route("/keep", post(keep))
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
/// wrong as a kind and words; with no account to ask over, no content,
/// which is no failure: the bar says why, and the page asks again once an
/// account stands ([`answered`]'s `basis`).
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
    let answered =
        tokio::task::spawn_blocking(move || desk.stood.get().map(|stood| stood.ask(&ask))).await;
    match answered.map(Option::transpose) {
        Ok(Ok(None)) => StatusCode::NO_CONTENT.into_response(),
        Ok(Ok(Some(document))) => match serde_json::to_vec(&document) {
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

/// The bar's `work` done whole and answered: on a task of its own, since a
/// request's is dropped where its page goes or its connection falls, and a
/// login started, or an account signed in, and not recorded would be
/// neither the daemon's nor the window's to say.
async fn whole(work: impl Future<Output = Response> + Send + 'static) -> Response {
    tokio::spawn(work).await.unwrap_or_else(|e| {
        failed(
            StatusCode::INTERNAL_SERVER_ERROR,
            "broken",
            &format!("the window broke answering the bar: {e}"),
        )
    })
}

/// `POST /login`, a click on Sign in (C232: `acq auth`): a login started,
/// its link handed to the person's own browser, and answered at once, as
/// waiting; one that waits already stands, and nothing is opened again.
async fn login(State(desk): State<Desk>) -> Response {
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let opens = desk.opens;
        let started = bar
            .login
            .start(|link| opens.then(|| acquisition_loopback::open_browser(link)))
            .await;
        match started {
            Ok(()) => bar.refused = None,
            Err(fault) => bar.refuse_for(&fault),
        }
        answered(&desk, &bar).await
    })
    .await
}

/// `POST /update`, a click on Update (C232: `acq refresh --apply --to-end`
/// for the league the window stands in, the address in the body's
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
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let state = acquisition_window::State::read(&address);
        let league = state
            .league()
            .map(|league| (league.realm.as_str(), league.name.as_str()))
            .ok_or_else(|| Fault::Other(anyhow::anyhow!(NO_LEAGUE)));
        match desk.stood.get() {
            Some(stood) => {
                if bar.updated(stood, league).await {
                    bar.stands = None;
                }
            }
            None => {
                let nobody = bar.nobody_words().unwrap_or_default();
                bar.refuse("not_logged_in", &nobody);
            }
        }
        answered(&desk, &bar).await
    })
    .await
}

/// `GET /update`: one reading of a pending login, whose success stands a
/// window with no account in the one it signed in and is a later answer
/// than what a click was refused for, which it takes away; then one of the
/// refreshes, and of the first run's look-up, or that look-up begun where
/// the login just signed in the account the window stands in, and no other
/// (C232); and the bar as it stands; which readings contact a daemon is
/// [`SignIn::read`]'s, [`Refreshes::read`]'s and [`FirstRun::read`]'s.
async fn read(State(desk): State<Desk>) -> Response {
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let shows = desk.stood.get().map(|stood| &stood.account);
        let waited = bar.login.pending();
        if let Some(stands) = bar.login.read(shows).await {
            // under the bar's lock, and answered only where none stood
            let _ = desk.stood.set(Stood::of(stands));
        }
        if waited && bar.login.succeeded() {
            bar.refused = None;
        }
        if let Some(stood) = desk.stood.get() {
            stood.refreshes.lock().await.read().await;
            let mut first = stood.first.lock().await;
            match waited && bar.login.signed_in_the_one_shown() {
                true => first.look_up(false).await,
                false => first.read().await,
            }
        }
        answered(&desk, &bar).await
    })
    .await
}

/// `POST /first`, a click on the first run's look-up (C232: `acq leagues`
/// and `acq characters`), answered as submitted; nothing once the first
/// run is over, whose answer then has no `first`.
async fn look_up(State(desk): State<Desk>) -> Response {
    whole(async move {
        let mut bar = desk.bar.lock().await;
        if let Some(stood) = desk.stood.get() {
            stood.first.lock().await.look_up(true).await;
        }
        bar.refused = None;
        answered(&desk, &bar).await
    })
    .await
}

/// The league picked and the revision it was offered at, of a body that is
/// those three fields alone.
fn picked(body: &[u8]) -> Option<(League, i64)> {
    let body: serde_json::Value = serde_json::from_slice(body).ok()?;
    let body = body.as_object().filter(|fields| fields.len() == 3)?;
    let text = |name: &str| body.get(name)?.as_str();
    let league = League::read(text("realm")?, text("league")?)?;
    Some((league, body.get("revision")?.as_i64()?))
}

/// How this program answers a write and its refusal in the verbs' one
/// shape: it holds no request a page could send back, so neither offers
/// one.
struct Receipt;

impl acquisition_verbs::refusal::Surface for Receipt {
    fn words(&self, e: &anyhow::Error) -> String {
        let pointed = e.downcast_ref::<acquisition_verbs::refusal::Pointed>();
        if pointed.is_some_and(|refused| refused.kind == "conflict") {
            return CHANGED_ELSEWHERE.into();
        }
        acquisition_verbs::fault::failure_words_by(e, |fault| {
            acquisition_verbs::ways::fault_words(fault, &Spelled::Window)
        })
    }

    fn request(
        &self,
        _: &acquisition_verbs::refusal::Way,
    ) -> Option<(serde_json::Value, Option<&'static str>)> {
        None
    }
}

/// `POST /keep`, a click on a league of the first run (C232: `acq policy
/// keep`, then Update for that league). C168: the write is the verbs', at
/// the revision the league was offered at ([`FirstRun::keep`]). Refused,
/// nothing is written, no Update starts, and the bar's `refused` is the
/// verbs' refusal whole. Else this one answer has,
/// beside the bar's, `kept`, the write's receipt or that the league stands
/// as it was, and `league`, where the page then stands, whatever the
/// Update was refused for.
async fn keep(State(desk): State<Desk>, body: Bytes) -> Response {
    let Some((league, revision)) = picked(&body) else {
        return failed(
            StatusCode::BAD_REQUEST,
            "not_a_click",
            "the page sent something that is no click on a league: it carries the league, its \
             realm and the revision it was offered at alone",
        );
    };
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let Some(stood) = desk.stood.get() else {
            let nobody = bar.nobody_words().unwrap_or_default();
            bar.refuse("not_logged_in", &nobody);
            return answered(&desk, &bar).await;
        };
        let kept = match acquisition_verbs::realm(&league.realm) {
            Ok(realm) => stood.first.lock().await.keep(realm, &league.name, revision),
            Err(unknown) => Err(anyhow::anyhow!(unknown)),
        };
        let kept = match kept {
            Ok(kept) => kept,
            Err(e) => {
                bar.refused = Some(acquisition_verbs::refusal::document(&e, &Receipt));
                return answered(&desk, &bar).await;
            }
        };
        let (receipt, stands) = match &kept {
            Kept::Written(written) => {
                let receipt = acquisition_verbs::receipt::policy(written, &Receipt);
                (serde_json::json!(receipt), None)
            }
            Kept::Stood(stood) => {
                let words = format!(
                    "{} was set up for this account before, and stays as it was: {}",
                    league.name,
                    stood.said.join("; ")
                );
                (serde_json::json!(stood), Some(words))
            }
        };
        bar.stands = stands;
        let stand = (league.realm.as_str(), league.name.as_str());
        bar.updated(stood, Ok(stand)).await;
        let more = [("kept", receipt), ("league", serde_json::json!(league))];
        answered_with(&desk, &bar, more).await
    })
    .await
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
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let stopped = match desk.stood.get() {
            Some(stood) => stood.refreshes.lock().await.stop(job).await,
            None => false,
        };
        if stopped {
            bar.refused = None;
        } else {
            bar.refuse(
                "refused",
                &format!("this window shows no refresh as job {job}: nothing was stopped"),
            );
        }
        answered(&desk, &bar).await
    })
    .await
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
    whole(async move {
        let mut bar = desk.bar.lock().await;
        if let Some(stood) = desk.stood.get() {
            stood.refreshes.lock().await.dismiss(job);
        }
        bar.refused = None;
        answered(&desk, &bar).await
    })
    .await
}

/// The one field `name` of a body that is a JSON object of that field
/// alone; none for any other body.
fn field(body: &[u8], name: &str) -> Option<serde_json::Value> {
    match serde_json::from_slice(body).ok()? {
        serde_json::Value::Object(mut object) if object.len() == 1 => object.shift_remove(name),
        _ => None,
    }
}

impl Bar {
    /// A click refused: what the bar shows is left as it stands.
    fn refuse(&mut self, kind: &str, words: &str) {
        self.refused = Some(serde_json::json!({ "error": words, "kind": kind }));
    }

    fn refuse_for(&mut self, fault: &Fault) {
        self.refuse(
            fault.kind(),
            &acquisition_verbs::ways::fault_words(fault, &Spelled::Window),
        );
    }

    /// Update of `league` asked of `stood`'s refreshes
    /// ([`Refreshes::update`]), and whether it was accepted.
    async fn updated(&mut self, stood: &Stood, league: Result<(&str, &str), Fault>) -> bool {
        match stood.refreshes.lock().await.update(league).await {
            Ok(()) => {
                self.refused = None;
                self.login.clear();
                true
            }
            Err(fault) => {
                self.refuse_for(&fault);
                false
            }
        }
    }

    fn nobody_words(&self) -> Option<String> {
        self.nobody
            .as_ref()
            .map(|nobody| nobody.words(&Spelled::Window))
    }
}

/// What each of the bar's routes answers, a refused click too, whole, so
/// that an answer takes the place of the one before, all that the page
/// draws of the bar: the refreshes' document
/// ([`acquisition_verbs::RefreshesDocument`]); `account`, the name of the
/// one the window stands in, null with none; `login`
/// ([`acquisition_verbs::SignInDocument`]), absent where there is nothing
/// to say of one; `nobody`, why no account stands, while none does and no
/// login waits; `first`, the account's first run while it stands
/// ([`acquisition_verbs::FirstRunDocument`]); `stands`, that the league
/// last picked was set up before; and `refused`, what the last click was
/// refused for, absent once a click is accepted or a login succeeds. The
/// window's own round says while it is open that it can take a while
/// ([`MEANWHILE`]). `again` is the soonest of the login's, the first run's
/// and the refreshes'. And `basis`, the one the store stands at,
/// read after them, so a refresh's end is never told ahead of its last
/// landing; null where the store cannot be read, the basis of no answer,
/// so the page asks and that ask's refusal says why; absent where an ask
/// holds the window, whose own answer carries one, and where no account
/// stands.
async fn answered(desk: &Desk, bar: &Bar) -> Response {
    answered_with(desk, bar, []).await
}

/// [`answered`], with what one click alone is answered beside it.
async fn answered_with<const N: usize>(
    desk: &Desk,
    bar: &Bar,
    more: [(&str, serde_json::Value); N],
) -> Response {
    let stood = desk.stood.get();
    let mut said = match stood {
        Some(stood) => {
            serde_json::json!(stood.refreshes.lock().await.document(&Spelled::Window))
        }
        None => serde_json::json!({}),
    };
    said["account"] = serde_json::json!(stood.map(|stood| stood.account.username()));
    if said["round"]["open"] == true {
        said["round"]["meanwhile"] = MEANWHILE.into();
    }
    let login = bar.login.document(&Spelled::Window);
    let first = match stood {
        Some(stood) => stood.first.lock().await.document(&Spelled::Window),
        None => None,
    };
    let asked = [
        said["again"].as_u64(),
        login.as_ref().and_then(|login| login.again),
        first.as_ref().and_then(|first| first.again),
    ];
    if let Some(again) = asked.into_iter().flatten().min() {
        said["again"] = again.into();
    }
    if let Some(login) = login {
        said["login"] = serde_json::json!(login);
    }
    if let Some(first) = first {
        said["first"] = serde_json::json!(first);
    }
    if let Some(stands) = &bar.stands {
        said["stands"] = stands.as_str().into();
    }
    for (key, value) in more {
        said[key] = value;
    }
    if stood.is_none()
        && !bar.login.pending()
        && let Some(why) = bar.nobody_words()
    {
        said["nobody"] = why.into();
    }
    if let Some(refused) = &bar.refused {
        said["refused"] = refused.clone();
    }
    let desk = Arc::clone(desk);
    let basis = tokio::task::spawn_blocking(move || {
        let held = match desk.stood.get()?.held.try_lock() {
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
            let words = acquisition_verbs::ways::fault_words(&fault, &super::Spelled::Window);
            assert!(!words.contains("  "), "{words:?}");
            // how to sign in is the window's own way (C143)
            assert!(!words.contains("acq auth"), "{words:?}");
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
