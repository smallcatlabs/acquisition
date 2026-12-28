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
//! login says who signed in, and one fixed clause where that is another
//! account, and moves nothing. An account that did not open leaves the
//! window with none, and a person's click opens it again
//! ([`Frontend::window_opens_again`]).
//!
//! C237 (a person forgets an account): a login's undoing is [`forget`],
//! and what it left behind is in its answer.

use std::path::PathBuf;

use acquisition_client::client::{Client, DaemonError};
use acquisition_protocol::protocol::{KeyringOutcome, Request, Response};
use anyhow::{Result, bail};
use serde::Serialize;

use crate::AccountRow;
use crate::fault::{Fault, Unmade, named};
use crate::first::FirstRun;
use crate::frontend::{Account, Act, Frontend, Opened};
use crate::refreshes::Refreshes;
use crate::ways::{RERUN, Spelling, login_spelled, rerun_spelled};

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
    /// It succeeded: the account's name and its id, the keyring's word,
    /// and the daemon's whole answer.
    Done {
        user: String,
        id: String,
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
            ref login_uuid,
            ref login_error,
            ref keyring,
            ..
        } = status
        else {
            bail!("unexpected response: {status:?}");
        };
        Ok(match (pending, login_error, login_ok) {
            (true, _, _) => Standing::Pending,
            (_, Some(error), _) => Standing::Failed(format!("sign-in failed: {error}")),
            (_, None, Some(user)) => Standing::Done {
                user: user.clone(),
                id: match login_uuid {
                    Some(id) => id.clone(),
                    None => bail!("the login's answer names {user} and gives no id: {status:?}"),
                },
                keyring: keyring.clone(),
                status: Box::new(status),
            },
            (_, None, None) => {
                Standing::Failed("the sign-in did not complete (see daemon log)".into())
            }
        })
    }
}

impl Frontend {
    /// Where every login ends, the account it logged in, by the `id` its
    /// answer gives, opened once through the writing door, which makes each
    /// of its two files that is missing (#480): the daemon's login makes the
    /// facts and not the intent, and a window's start makes no intent
    /// ([`Frontend::window_opens`]).
    pub fn open_once(&self, id: &str) -> Result<Account, Fault> {
        let account = self.account_by_id(id)?;
        account.open()?;
        Ok(account)
    }

    /// Where a window over the account `selector` names, or the sole one,
    /// opens: in it, or on Sign in (C202, what a window opens on) where
    /// there is none, there are several and none was named, its file of
    /// prices is missing, or anything else kept it from opening
    /// ([`NoAccount::Refused`]), so a window always opens. That file is
    /// never made here,
    /// since the store does not tell one lost from one never made
    /// ([`Frontend::open_once`] makes it at a login). An account whose file
    /// stands is opened once through the writing door ([`Account::open`]),
    /// which brings an older build's file to this one's format, and is then
    /// read as every window reads one. It contacts no daemon.
    ///
    /// C242: whatever is met on the way is the account's refusal, sorted by
    /// where it arose and never by its kind, so a cause added later is said
    /// in the window too.
    pub fn window_opens(&self, selector: Option<&str>) -> Opens {
        self.window_stands(selector)
            .unwrap_or_else(|refused| Opens::OnSignIn(NoAccount::Refused(refused)))
    }

    /// C242: a person's click on the refusal a window opened with. The
    /// start is run again; where the store is still held against it
    /// ([`Fault::Held`]), the use door is opened once, which replaces a
    /// daemon of another build (C233), and the start is run once more,
    /// beside this build's own daemon (`facts_door`). What stood refused
    /// before the click decides nothing, and no other refusal contacts a
    /// daemon. A door that does not open is the refusal answered.
    pub async fn window_opens_again(&self, selector: Option<&str>) -> Opens {
        let opens = self.window_opens_aside(selector).await;
        let Opens::OnSignIn(NoAccount::Refused(Fault::Held { .. })) = opens else {
            return opens;
        };
        match self.connect().await {
            Ok(client) => drop(client),
            Err(door) => return Opens::OnSignIn(NoAccount::Refused(door)),
        }
        self.window_opens_aside(selector).await
    }

    /// [`Frontend::window_opens`] off the async threads: a migration may
    /// take seconds.
    async fn window_opens_aside(&self, selector: Option<&str>) -> Opens {
        let (frontend, selector) = (self.clone(), selector.map(str::to_string));
        tokio::task::spawn_blocking(move || frontend.window_opens(selector.as_deref()))
            .await
            .unwrap_or_else(|e| {
                let broke = anyhow::anyhow!("opening the account broke: {e}");
                Opens::OnSignIn(NoAccount::Refused(Fault::Other(broke)))
            })
    }

    fn window_stands(&self, selector: Option<&str>) -> Result<Opens, Fault> {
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
                    forget: self.act(Act::Forget),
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
        let opened = account.intent_made().and_then(|()| account.open());
        match opened.and_then(|_| WindowAccount::of(account)) {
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

/// What a forget answers (C237): who was forgotten, what the keyring did,
/// and the files that still stand.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Forgotten {
    pub forgot: Who,
    pub keyring: KeyringOutcome,
    pub kept: Kept,
}

/// The account forgotten.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Who {
    pub username: String,
    pub uuid: String,
}

/// The files of a forgotten account, where they stood and stand: none
/// where the store certainly has no such file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Kept {
    /// Its items and their history.
    pub facts: Option<PathBuf>,
    /// Its prices.
    pub intent: Option<PathBuf>,
}

/// C237 (a person forgets an account): the daemon asked to log `account`
/// out and list it no more, and what still stands on this computer. No
/// file is opened, moved or deleted, here or by the daemon.
pub async fn forget(account: &Account, client: &mut Client) -> Result<Forgotten, Fault> {
    let uuid = account.id()?.to_string();
    let request = Request::AuthForget {
        account: uuid.clone(),
    };
    let keyring = match client.request(&request).await.map_err(Fault::from_client)? {
        Response::Ack {
            keyring: Some(keyring),
        } => keyring,
        Response::Error { kind, message } => {
            return Err(Fault::Daemon(DaemonError { kind, message }));
        }
        other => return Err(crate::jobs::unexpected(other)),
    };
    // what could not be looked at is named, never called absent
    let kept = |file: PathBuf| {
        let absent = matches!(acquisition_store::file_stands(&file), Ok(false));
        (!absent).then_some(file)
    };
    let intent = acquisition_store::annotations_path(&account.frontend.dir(), &uuid);
    Ok(Forgotten {
        kept: Kept {
            facts: kept(account.facts_path()),
            intent: kept(intent),
        },
        forgot: Who {
            username: account.username().to_string(),
            uuid,
        },
        keyring,
    })
}

/// What stands before a login's link.
pub const OPEN: &str = "To sign in, open:";

/// What a login says while it waits, with the daemon's bound on the
/// person's part in the browser, as it stands where nobody widened it
/// (`ACQ_LOGIN_WITHIN`); what the daemon does after that part has bounds
/// of its own, and the keyring's none (C148).
pub fn waiting() -> String {
    format!(
        "waiting for you to sign in there; if that is not done in {} minutes it ends, and you can start again",
        acquisition_protocol::provider::LOGIN_WITHIN_MINUTES
    )
}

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
        "note: the sign-in stands, but the store of {user} was not opened to make its files: {refused}"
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
        /// Those whose file of prices is missing.
        unmade: Vec<String>,
        /// A person's way to have fewer ([`Act::Forget`]).
        forget: String,
    },
    /// The account's file of prices is missing.
    Unmade { user: String },
    /// The account did not open, or on a click its door did not
    /// ([`Frontend::window_opens_again`]).
    Refused(Fault),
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
                "the prices of {user} were not found in this store. If you \
                 have a backup of them, put it back before signing in: signing in as {user} \
                 starts them empty"
            )
        };
        match self {
            // the first words a player reads, so what this is and where it
            // keeps things, where the surface signs in itself
            NoAccount::Empty(none) => match (none, spelling.login()) {
                (Fault::NoAccounts { dir, .. }, Some(way)) => format!(
                    "Nobody is signed in yet: {way}. You sign in on the game's own site, in \
                     your browser, then choose a league to download. Your items are kept on \
                     this computer, in {}, and nothing in the game is changed.",
                    dir.display()
                ),
                _ => crate::ways::fault_words(none, spelling),
            },
            NoAccount::Several {
                accounts,
                unmade,
                forget,
            } => {
                let opens = format!(
                    "{} accounts are in this store: {}. This window shows the one that signs in{}",
                    accounts.len(),
                    named(accounts),
                    way("")
                );
                let lines: Vec<String> = std::iter::once(opens)
                    .chain(unmade.iter().map(starts_empty))
                    .chain([forget.clone()])
                    .collect();
                lines.join("\n")
            }
            NoAccount::Unmade { user } => format!("{}{}", starts_empty(user), way(" to do that")),
            NoAccount::Refused(refused) => {
                let said = crate::ways::fault_words(refused, spelling);
                let Some(again) = spelling.again() else {
                    return said;
                };
                // the way on first, as a player reads it: what was found
                // of the holder is for whom it did not help
                if let Fault::Held { username, next, .. } = refused {
                    let way = spelling.act(&crate::ways::Act::FreeStore { next });
                    let way = way.trim();
                    return format!("{username}'s items are not open yet. {way}.\n{refused}");
                }
                let said = said.replace(RERUN, &again);
                // a door's words are of the daemon alone: what became of
                // the account, and the way on, where they name none
                match refused {
                    Fault::Door(_) if !said.contains(&again) => format!(
                        "{said}\nThe account was left as it is: once that is settled, {again}"
                    ),
                    _ => said,
                }
            }
        }
    }
}

/// An account opened as a window reads one (C124): its handles, its
/// refreshes, none yet known, and its first run, nothing looked up.
pub struct WindowAccount {
    pub account: Account,
    pub opened: Opened,
    pub refreshes: Refreshes,
    pub first: FirstRun,
}

impl WindowAccount {
    fn of(account: Account) -> Result<WindowAccount, Fault> {
        Ok(WindowAccount {
            opened: account.open_read_only()?,
            refreshes: account.refreshes()?,
            first: account.first_run()?,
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
        /// Whether the window shows another account.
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
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SignInDocument {
    /// Whether the login still waits, so whether a click starts one.
    pub pending: bool,
    /// What stands before the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<&'static str>,
    /// The link alone, while it waits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// What became of the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub handed: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<String>,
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
                id,
                keyring,
                status: _,
            }) => {
                let other = shows.is_some_and(|shown| shown.id().is_ok_and(|shown| shown != id));
                let opened = self.frontend.open_once(&id);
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

    /// Whether the last login ended, and signed in the account the window
    /// showed as it was read, or stood in from then on.
    pub fn signed_in_the_one_shown(&self) -> bool {
        matches!(self.state, State::Over(End::Done { other: false, .. }))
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
            ..SignInDocument::default()
        };
        let words = |fault: &Fault| crate::ways::fault_words(fault, spelling);
        match &self.state {
            State::None => return None,
            State::Pending {
                link,
                handed,
                fault,
            } => {
                said.open = Some(OPEN);
                said.link = Some(link.clone());
                said.handed = Some(match handed {
                    Some(started) => handed_words(*started),
                    None => "(this window opens no browser: open the link above in your browser)",
                });
                said.waiting = Some(waiting());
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
                said.ended = Some(format!("{user} signed in{stays}"));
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
                    "the sign-in did not complete: the daemon that waited for it is gone"
                        .to_string(),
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

    /// The daemon gives the id of who signed in beside the name; an answer
    /// with the name alone is broken, never a login to word.
    #[test]
    fn a_login_answered_without_its_accounts_id_is_an_error() {
        let mut answer = serde_json::json!({
            "resp": "auth", "logged_in": true, "pending": false,
            "login_ok": "alice", "login_uuid": "u-1", "username": "alice", "uuid": "u-2",
            "access_expires_in_seconds": null, "keyring": "ok", "provider": "mock",
        });
        let of = |answer: &serde_json::Value| {
            Standing::of(serde_json::from_value(answer.clone()).expect("the daemon's answer"))
        };
        let whole = of(&answer);
        assert!(
            matches!(&whole, Ok(Standing::Done { id, .. }) if id == "u-1"),
            "{whole:?}"
        );
        answer.as_object_mut().unwrap().shift_remove("login_uuid");
        let broken = of(&answer);
        assert!(broken.is_err(), "{broken:?}");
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
