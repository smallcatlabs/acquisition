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
//! waited is gone, or once the person stops waiting; one that is over, or
//! was never started, contacts none, so an abandoned login never keeps a
//! daemon from its idle exit (C3).

use acquisition_client::client::{Client, DaemonError};
use acquisition_protocol::protocol::{Request, Response};
use anyhow::{Result, bail};
use serde::Serialize;

use crate::fault::Fault;
use crate::frontend::{Account, Frontend, Opened};
use crate::refreshes::Refreshes;
use crate::ways::{Spelling, login_spelled};

/// Ask the daemon to start a login: the link a person opens.
pub async fn start(client: &mut Client) -> Result<String> {
    match client.request(&Request::AuthStart {}).await? {
        Response::AuthUrl { authorize_url } => Ok(authorize_url),
        Response::Error { kind, message } => Err(DaemonError { kind, message }.into()),
        other => bail!("unexpected response: {other:?}"),
    }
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
    /// Where a login ends, the account it logged in, named by the login's
    /// own answer, opened once through the writing door, which makes each
    /// of its two files that is missing (#480): the daemon's login makes
    /// the facts file with its profile and not the file of prices and the
    /// sync policy, and a reader (the desktop window) makes neither, so a
    /// login alone would leave a reader refused. Every login ends here, so
    /// this is the one place it is made.
    pub fn open_once(&self, user: &str) -> Result<Account, Fault> {
        let account = self.account(Some(user))?;
        account.open()?;
        Ok(account)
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

/// The login of a frontend that does not wait on it: started, read and
/// given up, each one call. It holds no connection between calls and no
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
        warning: Option<String>,
        /// Why the account was not opened.
        unopened: Option<Fault>,
    },
    Failed(String),
    /// The daemon that waited for it is gone, or is no longer the
    /// window's to ask.
    Lost(Option<Fault>),
    GivenUp,
}

/// An account a login just signed in, opened as a window reads one.
pub struct SignedIn {
    pub account: Account,
    pub opened: Opened,
    pub shown: Refreshes,
}

/// The seconds to the next reading of a pending login, and after one that
/// met a fault.
const AGAIN: u64 = 1;
const AGAIN_AFTER_A_FAULT: u64 = 5;

/// All a page is handed of a [`SignIn`]: each key absent where it has
/// nothing to say, the texts in the order a page draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignInDocument {
    /// Whether the login still waits, so whether a click stops the waiting.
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
    /// daemon observed, never started (C10): the account it signed in,
    /// where this reading finds it succeeded and the account opens. A
    /// login not pending contacts nothing.
    pub async fn read(&mut self) -> Option<SignedIn> {
        if !self.pending() {
            return None;
        }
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
            Ok(Standing::Done { user, keyring, .. }) => {
                let (signed, unopened) = match self.stand(&user) {
                    Ok(signed) => (Some(signed), None),
                    Err(fault) => (None, Some(fault)),
                };
                self.state = State::Over(End::Done {
                    user,
                    warning: keyring_warning(&keyring),
                    unopened,
                });
                signed
            }
            Err(fault) => self.met(Some(fault)),
        }
    }

    /// The account `user` made whole by the writing door, then opened
    /// read-only, as a window reads one (C124).
    fn stand(&self, user: &str) -> Result<SignedIn, Fault> {
        let account = self.frontend.open_once(user)?;
        Ok(SignedIn {
            opened: account.open_read_only()?,
            shown: account.refreshes()?,
            account,
        })
    }

    fn met(&mut self, met: Option<Fault>) -> Option<SignedIn> {
        if let State::Pending { fault, .. } = &mut self.state {
            *fault = met;
        }
        None
    }

    fn over(&mut self, end: End) -> Option<SignedIn> {
        self.state = State::Over(end);
        None
    }

    /// A click on Stop waiting: a pending login is asked after no more,
    /// and nothing is contacted. The daemon has no cancel for one, so its
    /// page works until the daemon stops waiting too, which the words say.
    pub fn stop(&mut self) {
        if self.pending() {
            self.state = State::Over(End::GivenUp);
        }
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
                warning,
                unopened,
            }) => {
                // who signed in, never that they still are: the line
                // stands on a page after the session may have gone
                said.ended = Some(format!("the login succeeded: {user} signed in"));
                let unopened = unopened
                    .as_ref()
                    .map(|fault| unopened_note(user, &words(fault)));
                let notes: Vec<String> = warning.iter().cloned().chain(unopened).collect();
                said.note = (!notes.is_empty()).then(|| notes.join("\n"));
            }
            State::Over(End::Failed(why)) => {
                said.ended = Some(login_spelled(why, spelling));
            }
            State::Over(End::Lost(fault)) => {
                said.fault = fault.as_ref().map(words);
                said.ended = Some(
                    "login did not complete: the daemon that waited for it is gone".to_string(),
                );
            }
            State::Over(End::GivenUp) => {
                let again = spelling
                    .login()
                    .map(|way| format!("; {way} to start another"))
                    .unwrap_or_default();
                said.ended = Some(format!(
                    "stopped waiting for the login. A page already open for it still works until \
                     the daemon stops waiting too, and this window will not say how it \
                     ends{again}"
                ));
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

    /// It stands behind a lock a server's handler holds across its calls,
    /// so it and each call's future move between threads.
    #[test]
    fn a_sign_in_and_its_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |login: &mut SignIn| {
            send(&login.start(|_| None));
            send(&login.read());
            send(login);
        };
    }
}
