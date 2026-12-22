//! A login as every frontend makes one (C46, shared semantics live in
//! Rust; C13, a person's act): the daemon asked to start one, the link
//! handed to the person's own browser, and the daemon asked how it stands
//! until it ends. `acq auth` waits through it on one connection; the
//! desktop window holds a [`SignIn`], one call a click or a reading
//! (C232, a click is a command typed at the terminal).
//!
//! The daemon holds the login: its page's answer, its tokens, its
//! deadline. No answer of the daemon's carries a token, so nothing here
//! meets one; the link holds a challenge and no secret. Opening the link
//! is the frontend's, and nothing here sends to GGG.
//!
//! C233, when a window's login contacts a daemon: at the click that starts
//! it, and at each reading while it is pending. It is over once the daemon
//! says so, its own deadline among the reasons, once the daemon that
//! waited is gone; one that is over, or was never started, contacts none,
//! so an abandoned login never keeps a daemon from its idle exit (C3).
//! There is no giving one up: the daemon has no cancel for one, and its
//! page works until the deadline whatever a frontend shows.
//!
//! A window's account is set once: as it opens ([`Frontend::window_opens`])
//! or by the first login that succeeds where it opened with none. A later
//! login says who signed in, and one fixed clause where that is known to be
//! another account, and moves nothing.

use acquisition_client::client::{Client, DaemonError};
use acquisition_protocol::protocol::{Request, Response};
use anyhow::{Result, bail};
use serde::Serialize;

use crate::AccountRow;
use crate::fault::{Fault, Unmade, named};
use crate::frontend::{Account, Frontend, Opened};
use crate::refreshes::Refreshes;
use crate::ways::{Spelling, login_spelled, rerun_spelled};

/// Ask the daemon to start a login: the link a person opens.
pub async fn start(client: &mut Client) -> Result<String> {
    match client.request(&Request::AuthStart {}).await? {
        Response::AuthUrl { authorize_url } => Ok(authorize_url),
        Response::Error { kind, message } => Err(DaemonError { kind, message }.into()),
        other => bail!("unexpected response: {other:?}"),
    }
}

/// The id of the account `user` that a login signed in, by the `status`
/// that says it did: the account that status is headed by, which is the
/// last to sign in for as long as its session lives. None where it is
/// headed by an account of another name, or by none. A name is no id: two
/// accounts can have one (C210). Of two that do, one logged out between
/// its login and this status leaves the other to head it where that is
/// the sole session, and is taken for it: the status does not say.
fn signed_in_id(user: &str, status: Response) -> Option<String> {
    match status {
        Response::Auth { username, uuid, .. } if username.as_deref() == Some(user) => uuid,
        _ => None,
    }
}

/// Whether the account a window shows is known to be another than the one
/// that `signed` in: only where both ids are known, and differ. A name
/// does not tell: two accounts can have one (C210).
fn is_another(shown: Option<&str>, signed: Option<&str>) -> bool {
    matches!((shown, signed), (Some(shown), Some(signed)) if shown != signed)
}

/// How the daemon's most recent login stands.
#[derive(Debug)]
pub enum Standing {
    /// It waits: on the browser, or on what follows its answer.
    Pending,
    /// It failed: why, as the terminal says it.
    Failed(String),
    /// It succeeded: the account's name, the keyring's word, and the
    /// daemon's whole answer.
    Done {
        user: String,
        keyring: String,
        status: Box<Response>,
    },
}

/// Ask the daemon how its login stands.
pub async fn standing(client: &mut Client) -> Result<Standing> {
    Standing::of(client.request(&Request::AuthStatus {}).await?)
}

impl Standing {
    /// What `status` says of the login. Only the flow's own terminal
    /// result counts: `logged_in` is aggregate state, and another
    /// account's live session must not be mistaken for this login
    /// succeeding.
    fn of(status: Response) -> Result<Standing> {
        let Response::Auth {
            pending,
            ref login_ok,
            ref login_error,
            ref keyring,
            ..
        } = status
        else {
            bail!("unexpected response: {status:?}");
        };
        Ok(match (pending, login_error, login_ok) {
            (true, _, _) => Standing::Pending,
            (_, Some(error), _) => Standing::Failed(format!("login failed: {error}")),
            (_, None, Some(user)) => Standing::Done {
                user: user.clone(),
                keyring: keyring.clone(),
                status: Box::new(status),
            },
            (_, None, None) => Standing::Failed("login did not complete (see daemon log)".into()),
        })
    }
}

impl Frontend {
    /// Where a login ends, the account it logged in, by the id in the
    /// login's own answer or, where that gave none, by the name, opened once through the writing door,
    /// which makes each of its two files that is missing (#480): the
    /// daemon's login makes the facts file with its profile and not the
    /// file of prices and the sync policy, and a reader (the desktop
    /// window) makes neither, so a login alone would leave a reader
    /// refused. Every login ends here, so this is the one place it is made.
    pub fn open_once(&self, user: &str, id: Option<&str>) -> Result<Account, Fault> {
        let account = match id {
            Some(id) => self.account_by_id(id)?,
            None => self.account(Some(user))?,
        };
        account.open()?;
        Ok(account)
    }

    /// Where a window over the account `selector` names, or the sole one,
    /// opens: in it, or on Sign in where there is no account to stand in,
    /// which is a store that holds none or several, where none was named
    /// (C202, what a window opens on), and an account whose file of prices
    /// and sync policy is missing. That file
    /// is made by the login that ends ([`Frontend::open_once`]), so one
    /// approved after its frontend had gone leaves none, and the store
    /// does not tell that from a file lost: either way a login makes it,
    /// empty, as `acq auth` does. Nothing is written here. Any other
    /// refusal stands, an account named that an empty store does not hold
    /// and a name that two accounts have among them.
    pub fn window_opens(&self, selector: Option<&str>) -> Result<Opens, Fault> {
        let account = match (self.account(selector), selector) {
            (Err(none @ Fault::NoAccounts { .. }), None) => {
                return Ok(Opens::OnSignIn(NoAccount::Empty(none)));
            }
            (Err(Fault::AmbiguousAccount { candidates }), None) => {
                let unmade = candidates.iter().filter(|row| {
                    let file = row.uuid.as_deref();
                    let file = file.map(|id| acquisition_store::annotations_path(&self.dir(), id));
                    file.is_some_and(|f| matches!(acquisition_store::file_stands(&f), Ok(false)))
                });
                return Ok(Opens::OnSignIn(NoAccount::Several {
                    unmade: unmade.map(|row| row.username.clone()).collect(),
                    accounts: candidates,
                }));
            }
            (Err(Fault::NoAccounts { .. }), Some(named)) => {
                return Err(Fault::UnknownAccount {
                    selector: named.to_string(),
                    known: Vec::new(),
                });
            }
            (account, _) => account?,
        };
        let user = account.username().to_string();
        match WindowAccount::of(account) {
            Ok(stands) => Ok(Opens::In(Box::new(stands))),
            Err(Fault::NotMadeYet {
                file: Unmade::Intent,
                ..
            }) => Ok(Opens::OnSignIn(NoAccount::Unmade { user })),
            Err(refused) => Err(refused),
        }
    }

    /// The desktop window's login, none started.
    pub fn sign_in(&self) -> SignIn {
        SignIn {
            frontend: self.clone(),
            state: State::None,
        }
    }
}

/// What a login says while it waits.
pub const WAITING: &str = "waiting for login to complete...";

/// What a login says after handing its link to the browser opener: that
/// it was handed, never that a page opened, since the opener starting is
/// all that is known, and the link printed above it is the way by hand.
pub fn handed_words(started: bool) -> &'static str {
    if started {
        "(asked your system to open it in your default browser; if no page appears, open the link above yourself)"
    } else {
        "(no browser could be started: open the link above in your browser)"
    }
}

/// What a login says where the keyring did not keep it; none where it did.
pub fn keyring_warning(keyring: &str) -> Option<String> {
    (keyring != "ok")
        .then(|| format!("warning: keyring {keyring}; session will not survive a daemon restart"))
}

/// What a login says where its account was not opened: the login stands,
/// and the refusal in the surface's words.
pub fn unopened_note(user: &str, refused: &str) -> String {
    format!(
        "note: the login stands, but the store of {user} was not opened to make its files: {refused}"
    )
}

/// Where a window opens ([`Frontend::window_opens`]).
pub enum Opens {
    In(Box<WindowAccount>),
    OnSignIn(NoAccount),
}

/// Why a window opens on Sign in.
#[derive(Debug)]
pub enum NoAccount {
    /// The store holds no account: [`Fault::NoAccounts`].
    Empty(Fault),
    /// The store holds several, and none was named.
    Several {
        accounts: Vec<AccountRow>,
        /// Those whose file of prices and sync policy is missing.
        unmade: Vec<String>,
    },
    /// The account's file of prices and sync policy is missing.
    Unmade { user: String },
}

impl NoAccount {
    /// Why, and the way on.
    pub fn words(&self, spelling: &dyn Spelling) -> String {
        let way = |then: &str| {
            let way = spelling.login();
            way.map(|way| format!("; {way}{then}")).unwrap_or_default()
        };
        // what a login as `user` does to a file that may be a lost one
        let starts_empty = |user: &String| {
            format!(
                "the prices and the sync policy of {user} were not found in this store. If you \
                 have a backup of them, put it back before signing in: signing in as {user} \
                 starts them empty"
            )
        };
        match self {
            NoAccount::Empty(none) => crate::ways::fault_words(none, spelling),
            NoAccount::Several { accounts, unmade } => {
                let opens = format!(
                    "{} accounts are in this store: {}. This window shows the one that signs in{}",
                    accounts.len(),
                    named(accounts),
                    way("")
                );
                let lines: Vec<String> = std::iter::once(opens)
                    .chain(unmade.iter().map(starts_empty))
                    .collect();
                lines.join("\n")
            }
            NoAccount::Unmade { user } => format!("{}{}", starts_empty(user), way(" to do that")),
        }
    }
}

/// An account opened as a window reads one (C124): its handles, and its
/// refreshes, none yet known.
pub struct WindowAccount {
    pub account: Account,
    pub opened: Opened,
    pub refreshes: Refreshes,
}

impl WindowAccount {
    fn of(account: Account) -> Result<WindowAccount, Fault> {
        Ok(WindowAccount {
            opened: account.open_read_only()?,
            refreshes: account.refreshes()?,
            account,
        })
    }
}

/// The login of a frontend that does not wait on it: started and read,
/// each one call. It holds no connection between calls and no
/// token at any time (the module doc).
pub struct SignIn {
    frontend: Frontend,
    state: State,
}

enum State {
    /// None started, or the last one's end no longer shown.
    None,
    Pending {
        link: String,
        /// Whether the opener started; none where the frontend opens
        /// nothing.
        handed: Option<bool>,
        /// The last reading's fault.
        fault: Option<Fault>,
    },
    Over(End),
}

/// How a login ended.
enum End {
    Done {
        user: String,
        /// Whether the window shows an account known to be another.
        other: bool,
        warning: Option<String>,
        /// Why the account was not opened.
        unopened: Option<Fault>,
    },
    Failed(String),
    /// The daemon that waited for it is gone, or is no longer the
    /// window's to ask.
    Lost(Option<Fault>),
}

/// The seconds to the next reading of a pending login, and after one that
/// met a fault.
const AGAIN: u64 = 1;
const AGAIN_AFTER_A_FAULT: u64 = 5;

/// All a page is handed of a [`SignIn`]: each key absent where it has
/// nothing to say, the texts in the order a page draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignInDocument {
    /// Whether the login still waits, so whether a click starts one.
    pub pending: bool,
    /// The link, while it waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// What became of the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handed: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<&'static str>,
    /// The last reading's fault, or the one that ended it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    /// How it ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// What a login that succeeded could not do.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The seconds to the next reading, while it waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<u64>,
}

impl SignIn {
    pub fn pending(&self) -> bool {
        matches!(self.state, State::Pending { .. })
    }

    /// A click on Sign in: the use door opened, a login started, and its
    /// link handed to `open`, which says whether an opener started, or
    /// none where the frontend opens nothing. With one pending already,
    /// that one stands and nothing is started. Refused, what stood stands.
    pub async fn start(&mut self, open: impl FnOnce(&str) -> Option<bool>) -> Result<(), Fault> {
        if self.pending() {
            return Ok(());
        }
        let mut client = self.frontend.connect().await?;
        let link = start(&mut client).await.map_err(Fault::from_client)?;
        drop(client);
        let handed = open(&link);
        self.state = State::Pending {
            link,
            handed,
            fault: None,
        };
        Ok(())
    }

    /// One reading of a pending login, on a connection of its own to the
    /// daemon observed, never started (C10), by a window that `shows` an
    /// account or none. Where this reading finds that the login succeeded,
    /// the account it signed in is made whole by the writing door; and
    /// where the window shows none, it is answered, for the window to
    /// stand in. Nothing is awaited between the login's end kept here and
    /// that answer. A login not pending contacts nothing.
    pub async fn read(&mut self, shows: Option<&Account>) -> Option<WindowAccount> {
        if !self.pending() {
            return None;
        }
        let stands_in_none = shows.is_none();
        let read = match self.frontend.observe().await {
            Ok(Some(mut client)) => standing(&mut client).await.map_err(Fault::from_client),
            Ok(None) => return self.over(End::Lost(None)),
            // the daemon that waited is not the one there now, or not
            // this window's to ask: no later reading could say more
            Err(gone @ (Fault::Updated | Fault::AnotherDaemon { .. })) => {
                return self.over(End::Lost(Some(gone)));
            }
            Err(fault) => Err(fault),
        };
        match read {
            Ok(Standing::Pending) => self.met(None),
            Ok(Standing::Failed(words)) => self.over(End::Failed(words)),
            Ok(Standing::Done {
                user,
                keyring,
                status,
            }) => {
                let id = signed_in_id(&user, *status);
                let other = is_another(shows.and_then(|shown| shown.id().ok()), id.as_deref());
                let opened = self.frontend.open_once(&user, id.as_deref());
                let opened = match stands_in_none {
                    true => opened.and_then(WindowAccount::of).map(Some),
                    false => opened.map(|_| None),
                };
                let (stands, unopened) = match opened {
                    Ok(stands) => (stands, None),
                    Err(fault) => (None, Some(fault)),
                };
                self.over(End::Done {
                    user,
                    other,
                    warning: keyring_warning(&keyring),
                    unopened,
                });
                stands
            }
            Err(fault) => self.met(Some(fault)),
        }
    }

    fn met(&mut self, met: Option<Fault>) -> Option<WindowAccount> {
        if let State::Pending { fault, .. } = &mut self.state {
            *fault = met;
        }
        None
    }

    fn over(&mut self, end: End) -> Option<WindowAccount> {
        self.state = State::Over(end);
        None
    }

    /// Whether the last login ended, and succeeded.
    pub fn succeeded(&self) -> bool {
        matches!(self.state, State::Over(End::Done { .. }))
    }

    /// How the last login ended, shown no more.
    pub fn clear(&mut self) {
        if !self.pending() {
            self.state = State::None;
        }
    }

    /// The login as it stands, all a page is handed; none where there is
    /// nothing to say.
    pub fn document(&self, spelling: &dyn Spelling) -> Option<SignInDocument> {
        let mut said = SignInDocument {
            pending: self.pending(),
            link: None,
            handed: None,
            waiting: None,
            fault: None,
            ended: None,
            note: None,
            again: None,
        };
        let words = |fault: &Fault| crate::ways::fault_words(fault, spelling);
        match &self.state {
            State::None => return None,
            State::Pending {
                link,
                handed,
                fault,
            } => {
                said.link = Some(format!("To log in, open: {link}"));
                said.handed = Some(match handed {
                    Some(started) => handed_words(*started),
                    None => "(this window opens no browser: open the link above in your browser)",
                });
                said.waiting = Some(WAITING);
                said.fault = fault.as_ref().map(words);
                said.again = Some(match fault {
                    Some(_) => AGAIN_AFTER_A_FAULT,
                    None => AGAIN,
                });
            }
            State::Over(End::Done {
                user,
                other,
                warning,
                unopened,
            }) => {
                // who signed in, never that they still are: the line
                // stands on a page after the session may have gone
                let stays = match other {
                    true => ". This window still shows the account named in its bar",
                    false => "",
                };
                said.ended = Some(format!("the login succeeded: {user} signed in{stays}"));
                let unopened = unopened
                    .as_ref()
                    .map(|fault| unopened_note(user, &rerun_spelled(&words(fault), spelling)));
                let notes: Vec<String> = warning.iter().cloned().chain(unopened).collect();
                said.note = (!notes.is_empty()).then(|| notes.join("\n"));
            }
            State::Over(End::Failed(why)) => {
                // the profile's fetch can fail in the daemon's words for no session
                said.ended = Some(login_spelled(why, spelling));
            }
            State::Over(End::Lost(fault)) => {
                said.fault = fault.as_ref().map(words);
                said.ended = Some(
                    "login did not complete: the daemon that waited for it is gone".to_string(),
                );
            }
        }
        Some(said)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A login says it handed its link to the system to open, never that a
    /// page opened, and either way says to open the link above where no
    /// page appears (#408).
    #[test]
    fn a_login_says_it_asked_for_a_browser_never_that_one_opened() {
        let (started, failed) = (handed_words(true), handed_words(false));
        assert!(started.contains("asked your system"), "{started}");
        for words in [started, failed] {
            assert!(!words.contains("opened"), "{words}");
            assert!(words.contains("open the link above"), "{words}");
        }
    }

    /// The id a login signed in is the one its answer is headed by, and
    /// none where another account heads it: the one that signed in was
    /// logged out before the reading. Without both ids nothing is said of
    /// whose window it is, and with both the ids decide.
    #[test]
    fn an_account_is_another_only_where_both_ids_are_known_and_differ() {
        let headed = |name: &str| -> Response {
            serde_json::from_value(serde_json::json!({
                "resp": "auth", "logged_in": true, "pending": false,
                "login_ok": "alice", "username": name, "uuid": "u-1",
                "access_expires_in_seconds": null, "keyring": "ok", "provider": "mock",
            }))
            .expect("the daemon's answer")
        };
        let signed = signed_in_id("alice", headed("alice"));
        assert_eq!(signed.as_deref(), Some("u-1"));
        assert_eq!(signed_in_id("alice", headed("carol")), None);
        for (shown, signed, another) in [
            (Some("u-2"), Some("u-1"), true),
            (Some("u-1"), Some("u-1"), false),
            (Some("u-2"), None, false),
            (None, Some("u-1"), false),
        ] {
            assert_eq!(is_another(shown, signed), another, "{shown:?} {signed:?}");
        }
    }

    /// It stands behind a lock a server's handler holds across its calls,
    /// so it and each call's future move between threads.
    #[test]
    fn a_sign_in_and_its_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |login: &mut SignIn| {
            send(&login.start(|_| None));
            send(&login.read(None));
            send(login);
        };
    }
}
