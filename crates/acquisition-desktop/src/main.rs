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
//! - **One account, and no write of its intent**: it is resolved once at
//!   the start, as every human frontend resolves one
//!   (`Frontend::window`, `Frontend::account`, `--account`), opened once
//!   by the verbs' writing door, which brings a file an older build wrote
//!   to this build's format (C124, C193), and read through their
//!   read-only door (`Account::open_read_only`).
//!   No account on disk, several with none named, one whose file of
//!   prices is missing and one that does not open are none to stand in,
//!   and the window opens on Sign in, saying why
//!   (`Frontend::window_opens`). The
//!   account is set once, at the start, by the first login that
//!   succeeds or by a click on Try again, and never changes: the list, the
//!   bar and what Update is for
//!   read it from one value ([`Shared::stood`]). The program writes
//!   to the store in one place more, through the verbs: where a login it
//!   made ends, the account opened once by that door, which makes the
//!   files a reader needs.
//! - **An account that did not open is said in the window** (C242), on
//!   the terminal too, with one button, [`TRY_AGAIN`]
//!   (`Frontend::window_opens_again`, which says when it contacts a
//!   daemon). What ends the program at its start instead is a flag's
//!   refusal, or what leaves no page to say it on.
//! - **Sign in is `acq auth`** (C13, a person's act; C232;
//!   `acquisition_verbs::SignIn`): the link goes to the person's own
//!   browser, never to the window's and to none under `--no-window`. The
//!   program holds no token (invariant 5) and sends GGG nothing. A login
//!   stands a window with no account in the one it signed in, the address
//!   kept, and changes nothing of a window that stands in one.
//! - **A click that fetches is one `acq refresh`** (C232, a click in the
//!   window is a command typed at the terminal), which request each is
//!   said in `acquisition_verbs::Command`: Update the league the window
//!   stands in, by a day's age; the control on a head its one tab, page or
//!   character. A map or unique tab with its pages, and a league Update
//!   finds nothing old in, are offered with their count and fetched by the
//!   offer's own button. It goes on to its end
//!   (`acquisition_verbs::Round`): a round after the first is
//!   submitted by a reading, which the page asks for, so a window closed
//!   starts no other; and closing it stops no job already submitted (C27).
//! - **A new account's first league is picked here**
//!   (`acquisition_verbs::FirstRun`): a click on a league downloads it
//!   whole, whatever its age, and the page then stands in it; refused, it
//!   starts nothing and the leagues stand to pick from again.
//! - **A refresh started elsewhere is shown** beside the window's own
//!   (`acquisition_verbs::Refreshes`, which says when a daemon is
//!   contacted). Every contact is through the window's door
//!   (`Frontend::window`, C233), and the program holds no connection.
//! - **Thirteen routes under the token** (C138, the listener; C207, its one
//!   guard), each said at its handler: the page and its files ([`page`]),
//!   the ask, the find, a page's coming and leaving ([`launch::Presence`]),
//!   and the bar's seven, which all answer one shape ([`answered`]).
//!   The window, the facts and the intent stand behind one lock, and an ask
//!   runs on a blocking thread at `acquisition_store::now()`. The bar
//!   stands behind a lock of its own, which no ask takes, and its answer
//!   waits for no ask: while one holds the window, the basis is left out.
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
    Click, Command, Fault, Fetch, FirstRun, NoAccount, Opens, Refreshes, SignIn, WindowAccount,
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

/// The provenance channel of this program's door (C65).
const VIA: &str = "desktop";

/// The name of the button that is `acq refresh --older-than 1d` (C232), as
/// a refusal names it.
const UPDATE: &str = "Update";

/// How the window's reader signs in (C143, a way on is a value each
/// surface spells): its button, by the words the page writes on it with no
/// account in the window, and once one stands.
const SIGN_IN: &str = "click Sign in";
const SIGN_IN_AGAIN: &str = "click Sign in again";

/// The button that opens again an account that did not open (C242): the
/// page draws it in this word, and a refusal names it by it.
const TRY_AGAIN: &str = "Try again";

/// A click on Update in a window that stands in no league.
const NO_LEAGUE: &str = "Update refreshes the league the window stands in: choose a league first";

/// What a document says where the store lists no league of the account's
/// items.
const NOTHING_YET: &str = "None of this account's leagues has been updated yet.";

/// What is said of the window's own refresh while it is open, in whichever
/// league the window stands: the lines are headed by the refresh's own.
const MEANWHILE: &str = "This can take a while: what has arrived is in that league's list, and the \
                         download goes on to its end only while this window is open.";

/// Your items in a window of their own: search, browse and read them from
/// this computer's store, and bring the league on screen up to date with
/// Update, as `acq refresh --older-than 1d` does, or one tab or character
/// with the button on its row. A new account picks its first league here,
/// which the window then downloads whole. Sign in logs an account in through your own
/// browser, as `acq auth` does; with no account on this computer, or with
/// several and none named, the window opens on it and shows the one that signs
/// in. A window shows one account for as long as it is open.
#[derive(Parser)]
#[command(name = "acq-desktop", version)]
struct Args {
    /// The account whose items the window shows, by its name or uuid.
    /// With none, the one on this computer; where there are several, the
    /// window opens on Sign in and shows the one that signs in. Where the
    /// account does not open, the window says why and has a button that
    /// tries again.
    #[arg(long)]
    account: Option<String>,
    /// The league the window opens in. With none, it opens on the leagues
    /// the store holds, to choose from.
    #[arg(long)]
    league: Option<String>,
    /// The realm of --league: pc, xbox, sony or poe2. With none, the one
    /// the store holds the league in, or the only one it holds. Where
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
        // nothing here is an account's refusal, so none has a way on to
        // spell
        Err(e) => {
            eprintln!("acq-desktop: {e:#}");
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
///   terminal that launched it;
/// - where the window has no way of its own, a person's act at a
///   terminal, the CLI's command, which the person who has this program
///   has too (C143): another build's daemon stopped while a round stays
///   open, which Update answers with the open round and Stop with a
///   cancel, neither replacing it (C10); but no daemon running needs no act of a terminal's: the
///   round is over once it is seen to be gone, and Update starts one;
/// - a login, by its button;
/// - a held store, by the button on the page whose click opens the use
///   door, which replaces an older release's daemon (C233): Try again
///   while it is there, else Sign in.
struct Spelled {
    /// An account stands in the window.
    stands: bool,
    /// [`TRY_AGAIN`] is on the page.
    tries: bool,
}

impl acquisition_verbs::ways::Spelling for Spelled {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        use acquisition_verbs::refusal::Way;
        match way {
            Way::Accounts => Some("`acq accounts`".into()),
            // the button that refreshes the league on screen (C232)
            Way::Refresh { .. } => Some(UPDATE.into()),
            _ => None,
        }
    }

    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        use acquisition_verbs::ways::Field;
        match field {
            Field::Account => Some("--account".into()),
        }
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            Act::FirstLogin { next } | Act::LoginAgain { next } => {
                format!(" — {}", self.login().as_deref().unwrap_or(next))
            }
            Act::MakeFile { next } => format!(" — {next}"),
            Act::StartDaemon { next } => format!(" ({next})"),
            Act::FreeStore { .. } => {
                let click = self.again().or_else(|| self.login()).unwrap_or_default();
                format!(
                    "\nAn older Acquisition may still be running in the background: {click}, \
                     which replaces it. If a command is using the store instead, let it finish \
                     first"
                )
            }
            // each as its fault places it: before the fault, after its
            // colon, after its semicolon
            Act::DaemonAbsent { next, .. } => format!("no daemon running ({next}): "),
            Act::ResumeJob { .. } => "the next daemon resumes it".into(),
            Act::ReplaceDaemon { next, .. } => (*next).to_string(),
        }
    }

    fn login(&self) -> Option<String> {
        Some(match self.stands {
            false => SIGN_IN.into(),
            true => SIGN_IN_AGAIN.into(),
        })
    }

    fn again(&self) -> Option<String> {
        self.tries.then(|| format!("click {TRY_AGAIN}"))
    }
}

/// The account the window stands in, whole: what an ask reads, what the
/// bar shows of it and what Update is for, so none of them can be of
/// another.
struct Stood {
    account: Account,
    /// What every ask reads and keeps, behind one lock.
    held: Mutex<Held>,
    /// The refresh the last accepted click started, the one offered and
    /// those started elsewhere, taken under the bar's lock alone.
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

/// What the routes share: who asks and the account named at the start, for
/// a click that opens it again; the account the window stands in, set once and
/// never changed, none until then; whether a page is there
/// ([`launch::Presence`]); and the bar, behind a lock that a reading holds
/// across its contact with the daemon.
struct Shared {
    frontend: Frontend,
    named: Option<String>,
    stood: OnceLock<Stood>,
    presence: launch::Presence,
    bar: tokio::sync::Mutex<Bar>,
    /// Whether a login's link is opened in the person's browser: not under
    /// `--no-window`.
    opens: bool,
}

impl Shared {
    /// A window with no account stands in this one: under the bar's lock,
    /// by a login's success or a click on Try again, and once.
    fn stand(&self, stands: WindowAccount) {
        let _ = self.stood.set(Stood::of(stands));
    }

    /// How the window spells a way on as it stands, `bar` with it.
    fn spelled(&self, bar: &Bar) -> Spelled {
        let stands = self.stood.get().is_some();
        Spelled {
            stands,
            tries: !stands && !bar.login.pending() && bar.did_not_open(),
        }
    }
}

/// What the program keeps of the login and of the last click, and every
/// answer about them says: the page keeps none of it, so a page that lost
/// an answer, or is loaded again, reads the same.
struct Bar {
    login: SignIn,
    /// What the last click was refused for: its `kind`, its text, `error`,
    /// and where it is shown ([`Bar::refuse`]); none once a click is
    /// accepted or a login succeeds.
    refused: Option<serde_json::Value>,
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
    let (stood, nobody) = match frontend.window_opens(args.account.as_deref()) {
        Opens::In(stands) => (OnceLock::from(Stood::of(*stands)), None),
        Opens::OnSignIn(nobody) => (OnceLock::new(), Some(nobody)),
    };
    let bar = Bar {
        login: frontend.sign_in(),
        refused: None,
        nobody,
    };
    if bar.did_not_open()
        && let Some(why) = bar.nobody_words()
    {
        eprintln!("acq-desktop: {why}");
    }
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
        frontend,
        named: args.account,
        stood,
        presence: launch::Presence::new(),
        bar: tokio::sync::Mutex::new(bar),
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
        .route("/retry", post(retry))
        .route("/first", post(look_up))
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
    format!("#{}", acquisition_search::trade::percent_encoded(address))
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
            Err(e) => fault("unwritten", &e.to_string()),
        },
        Ok(Err(e)) => fault(&e.kind(), &e.to_string()),
        Err(e) => broke("the ask", &e),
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
            Err(e) => fault("unwritten", &e.to_string()),
        },
        Ok(Err(e)) => fault("broken", &e.to_string()),
        Err(e) => broke("the finder", &e),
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
async fn whole(work: impl Future<Output = serde_json::Value> + Send + 'static) -> Response {
    match tokio::spawn(work).await {
        Ok(said) => {
            let json = [(header::CONTENT_TYPE, "application/json")];
            (json, said.to_string()).into_response()
        }
        Err(e) => broke("the bar", &e),
    }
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
            Err(fault) => {
                let spelled = desk.spelled(&bar);
                bar.refuse_for(&fault, &spelled, Shown::Everywhere);
            }
        }
        answered(&desk, &bar).await
    })
    .await
}

/// `POST /retry`, a click on Try again (C242): the account opened again,
/// through the use door where the store is held against it, and the window
/// stood in it as a login's success stands it, or the reason it still does
/// not open in place of the one before
/// ([`Frontend::window_opens_again`]). A window that stands in an account
/// is left as it is, so a click that waited here for another's success
/// does nothing more.
async fn retry(State(desk): State<Desk>) -> Response {
    whole(async move {
        let mut bar = desk.bar.lock().await;
        if desk.stood.get().is_none() {
            bar.refused = None;
            bar.login.clear();
            let named = desk.named.as_deref();
            match desk.frontend.window_opens_again(named).await {
                Opens::In(stands) => desk.stand(*stands),
                Opens::OnSignIn(nobody) => bar.nobody = Some(nobody),
            }
        }
        answered(&desk, &bar).await
    })
    .await
}

/// A click that asks for a refresh, as a page sends it: each body whole,
/// so one of another shape is no click.
#[derive(serde::Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum Clicked {
    /// Update, the window's address with it.
    Update { address: String },
    /// A head's control: its `place` and `fetch` as its row carried them.
    Place {
        address: String,
        place: String,
        fetch: Fetch,
    },
    /// A league of the first run.
    League { realm: String, name: String },
    /// The offer standing, by its number, and the window's address.
    Offer { address: String, offer: u64 },
}

/// `POST /update`, a click that asks for a refresh ([`Clicked`]), which
/// request it is said in the verbs ([`Command`]): one in the league the
/// address stands in is refused where it stands in none. Whatever comes of
/// it, a look for the refreshes started elsewhere ([`Refreshes::click`]).
/// Answered as submitted, with no reading. A league picked has beside the
/// bar's answer `league`, where the page then stands.
async fn update(State(desk): State<Desk>, body: Bytes) -> Response {
    let Ok(clicked) = serde_json::from_slice::<Clicked>(&body) else {
        return no_click(
            "a refresh",
            "a league, or the window's address, with an offer's number, a place and what to \
             fetch of it, or",
        );
    };
    whole(async move {
        let mut bar = desk.bar.lock().await;
        let Some(stood) = desk.stood.get() else {
            let nobody = bar.nobody_words().unwrap_or_default();
            bar.refuse("not_logged_in", &nobody, Shown::Everywhere);
            return answered(&desk, &bar).await;
        };
        let mut refreshes = stood.refreshes.lock().await;
        let in_league = async |refreshes: &mut Refreshes, address: &str, command: Command<'_>| {
            let state = acquisition_window::State::read(address);
            let click = state.league().map(|league| Click::Command {
                realm: &league.realm,
                league: &league.name,
                command,
            });
            let click = click.ok_or_else(|| Fault::Other(anyhow::anyhow!(NO_LEAGUE)));
            refreshes.click(click).await
        };
        let mut stands = None;
        let taken = match &clicked {
            Clicked::Update { address } => {
                in_league(&mut refreshes, address, Command::Update).await
            }
            Clicked::Place {
                address,
                place,
                fetch,
            } => {
                let command = Command::Place {
                    id: place,
                    fetch: *fetch,
                };
                in_league(&mut refreshes, address, command).await
            }
            Clicked::League { realm, name } => {
                let mut first = stood.first.lock().await;
                let taken = first.pick(&mut refreshes, realm, name).await;
                if let Ok(true) = taken {
                    stands = League::read(realm, name);
                }
                taken
            }
            Clicked::Offer { offer, .. } => refreshes.click(Ok(Click::Offer(*offer))).await,
        };
        drop(refreshes);
        // a click made in a league is that league's; one that wants a league
        // is said while there is none; a league of the first run is picked
        // in none, and is said wherever the page stands
        let shown = match &clicked {
            Clicked::Update { address } | Clicked::Place { address, .. } => {
                match acquisition_window::State::read(address).league() {
                    Some(league) => Shown::In(league.clone()),
                    None => Shown::InNone,
                }
            }
            Clicked::Offer { address, .. } => acquisition_window::State::read(address)
                .league()
                .map_or(Shown::Everywhere, |league| Shown::In(league.clone())),
            Clicked::League { .. } => Shown::Everywhere,
        };
        let spelled = desk.spelled(&bar);
        bar.answers(&taken, &spelled, shown);
        let mut said = answered(&desk, &bar).await;
        if let Some(league) = stands {
            said["league"] = serde_json::json!(league);
        }
        said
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
            desk.stand(stands);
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

/// `POST /update/stop`, a click on Stop (`acq cancel` of a refresh's job,
/// named in the body's `job_id`): a refresh the window shows, whoever
/// started it, is stopped while it is open and otherwise answered as it
/// stands, its end, contacting nothing; any other job is refused and
/// nothing is cancelled ([`Refreshes::stop`]).
async fn stop(State(desk): State<Desk>, body: Bytes) -> Response {
    let Some(job) = field(&body, "job_id").and_then(|v| v.as_u64()) else {
        return no_click("Stop", "the job's number");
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
                Shown::Everywhere,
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
        return no_click("Dismiss", "the job's number");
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

/// Where a page shows what a click was refused for.
enum Shown {
    /// In the league the click was made in, and in no other.
    In(League),
    /// While the window stands in no league: what was refused is a click
    /// that wants one.
    InNone,
    Everywhere,
}

impl Bar {
    /// A click refused: what the bar shows is left as it stands. `league`
    /// says where it is shown: that league, null for none, and absent for
    /// everywhere.
    fn refuse(&mut self, kind: &str, words: &str, shown: Shown) {
        let mut refused = serde_json::json!({ "error": words, "kind": kind });
        match shown {
            Shown::In(league) => refused["league"] = serde_json::json!(league),
            Shown::InNone => refused["league"] = serde_json::Value::Null,
            Shown::Everywhere => {}
        }
        self.refused = Some(refused);
    }

    fn refuse_for(&mut self, fault: &Fault, spelled: &Spelled, shown: Shown) {
        self.refuse(
            fault.kind(),
            &acquisition_verbs::ways::fault_words(fault, spelled),
            shown,
        );
    }

    /// What came of a click that asks for a refresh, recorded.
    fn answers(&mut self, clicked: &Result<bool, Fault>, spelled: &Spelled, shown: Shown) {
        match clicked {
            Ok(_) => {
                self.refused = None;
                self.login.clear();
            }
            Err(fault) => self.refuse_for(fault, spelled, shown),
        }
    }

    /// Why no account stands, as the page says it: with the button there
    /// that the words name.
    fn nobody_words(&self) -> Option<String> {
        let spelled = Spelled {
            stands: false,
            tries: self.did_not_open(),
        };
        self.nobody.as_ref().map(|nobody| nobody.words(&spelled))
    }

    /// Whether no account stands because one did not open.
    fn did_not_open(&self) -> bool {
        matches!(self.nobody, Some(NoAccount::Refused(_)))
    }
}

/// What each of the bar's routes answers, a refused click too, whole, so
/// that an answer takes the place of the one before, all that the page
/// draws of the bar: the refreshes' document
/// ([`acquisition_verbs::RefreshesDocument`]); `account`, the name of the
/// one the window stands in, null with none; `login`
/// ([`acquisition_verbs::SignInDocument`]), absent where there is nothing
/// to say of one; `nobody`, why no account stands, while none does and no
/// login waits, and beside it `retry`, the word of the button that opens
/// the account again, where one did not open; `first`, the account's first run while it stands
/// ([`acquisition_verbs::FirstRunDocument`]); and `refused`, what the last click was
/// refused for and where that is shown ([`Bar::refuse`]), absent once a
/// click is accepted or a login succeeds. The
/// window's own round says while it is open that it can take a while
/// ([`MEANWHILE`]). `again` is the soonest of the login's, the first run's
/// and the refreshes'. And `basis`, the one the store stands at,
/// read after them, so a refresh's end is never told ahead of its last
/// landing; null where the store cannot be read, the basis of no answer,
/// so the page asks and that ask's refusal says why; absent where an ask
/// holds the window, whose own answer carries one, and where no account
/// stands.
async fn answered(desk: &Desk, bar: &Bar) -> serde_json::Value {
    let stood = desk.stood.get();
    let spelled = desk.spelled(bar);
    let mut said = match stood {
        Some(stood) => {
            serde_json::json!(stood.refreshes.lock().await.document(&spelled))
        }
        None => serde_json::json!({}),
    };
    said["account"] = serde_json::json!(stood.map(|stood| stood.account.username()));
    if said["round"]["open"] == true {
        said["round"]["meanwhile"] = MEANWHILE.into();
    }
    let login = bar.login.document(&spelled);
    let first = match stood {
        Some(stood) => stood.first.lock().await.document(&spelled),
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
    if stood.is_none()
        && !bar.login.pending()
        && let Some(why) = bar.nobody_words()
    {
        said["nobody"] = why.into();
        if spelled.tries {
            said["retry"] = TRY_AGAIN.into();
        }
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
    said
}

/// A failed ask's answer: its kind and its words as JSON.
fn failed(status: StatusCode, kind: &str, words: &str) -> Response {
    let body = serde_json::json!({ "kind": kind, "words": words }).to_string();
    (status, [(header::CONTENT_TYPE, "application/json")], body).into_response()
}

/// A failure that is the program's.
fn fault(kind: &str, words: &str) -> Response {
    failed(StatusCode::INTERNAL_SERVER_ERROR, kind, words)
}

/// What answered `what` panicked.
fn broke(what: &str, e: &tokio::task::JoinError) -> Response {
    fault("broken", &format!("the window broke answering {what}: {e}"))
}

/// A body that is no click on `on`, which `carries` one thing alone.
fn no_click(on: &str, carries: &str) -> Response {
    let words =
        format!("the page sent something that is no click on {on}: it carries {carries} alone");
    failed(StatusCode::BAD_REQUEST, "not_a_click", &words)
}

#[cfg(test)]
mod tests {
    /// Every fault's words in this program's spelling, over the verbs'
    /// one table of them, read as a sentence: no space doubled, none at
    /// either end.
    #[test]
    fn every_faults_words_are_spaced_as_one_sentence() {
        for (stands, tries) in [(false, false), (false, true), (true, false)] {
            let spelled = super::Spelled { stands, tries };
            for fault in acquisition_verbs::ways::remedy_rows() {
                let words = acquisition_verbs::ways::fault_words(&fault, &spelled);
                assert!(!words.contains("  "), "{words:?}");
                // how to sign in is the window's own way (C143), by the
                // words its button then has
                assert!(!words.contains("acq auth"), "{words:?}");
                // a held store's way on is a button that is on the page
                let held = matches!(fault, super::Fault::Held { .. });
                assert!(!held || !words.contains("acq daemon stop"), "{words:?}");
                let tried = words.contains("click Try again");
                assert_eq!(tried, held && tries, "{words:?}");
                let named = words.contains("click Sign in");
                let again = words.contains("click Sign in again");
                assert!(!named || again == stands, "{words:?}");
                assert_eq!(words.trim(), words, "{words:?}");
                // no command was run, so where Try again stands no refusal
                // of the account says to run one again
                let refused = acquisition_verbs::NoAccount::Refused(fault).words(&spelled);
                let command = refused.contains("run the command again");
                assert!(!tries || !command, "{refused:?}");
            }
            // told to do it once more, a way that says again says it once
            assert_eq!(
                acquisition_verbs::ways::rerun_spelled("run the command again", &spelled),
                "click Sign in again"
            );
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
