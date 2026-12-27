//! Who is asking, in what world, and for which account: the values every
//! verb takes in place of process statics (C46). A frontend builds one
//! [`Frontend`] per process or server, resolves an [`Account`] from it
//! per verb (C121), and opens the facts and intent through the account,
//! so a long-lived server holding several accounts fits the same shape
//! as a one-shot CLI.
//!
//! A `Frontend`'s fields are public: a test builds one by hand over a
//! fixture store with no environment; the environment-reading
//! constructors are for the binaries. An `Account`'s are the crate's:
//! [`Frontend::account`] and [`Frontend::every_account`] make one from
//! the world's index, a test as a program does, and the rest of the
//! workspace reads it through its methods.
//!
//! C147, a door and a ledger read take the world they act on: the
//! environment is read once, when [`Frontend::human`],
//! [`Frontend::agent`] or [`Frontend::window`] builds the frontend, and
//! every door, ledger read and log path after that is given the
//! frontend's [`Frontend::root`].
//! A frontend over a chosen world — a long-lived server holding more
//! than one — reads its facts, intent, ledger and daemon there, whatever
//! the environment names.

use acquisition_search::answer::Shell;
use std::path::PathBuf;

use acquisition_client::artifact::SiblingError;
use acquisition_client::client::{Client, ConnectError, ConnectOptions, Observed};
use acquisition_client::locator::LocateError;
use acquisition_plan::place::{self, Asks};
use acquisition_protocol::protocol::ListState;
use acquisition_protocol::realm::Realm;
use acquisition_store::world::intended_root;
use acquisition_store::{
    AccountEntry, AnnotationError, Annotations, Index, Resolve, Selector, Store, User,
};
use serde::Serialize;
use serde_json::json;

use crate::fault::{Fault, Unmade};
use crate::leagues::LeagueListShown;
use crate::refusal::Pointed;

/// The connect policy a frontend's verbs use (C10, the doors; C13, the
/// MCP never replaces a daemon). Every door starts a daemon into an
/// empty socket, in either mode (C88, no rule on who starts one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Door {
    /// A human at a terminal: a use verb spawns, and replaces a daemon of
    /// another contract, artifact or provider (C84).
    Human,
    /// An agent's server: spawns into an empty socket and never replaces
    /// a daemon, which may be a person's run in flight (C13).
    Agent,
    /// A person's click in the desktop window (C232, a click is a command
    /// typed at the terminal): the human's door. `acq` may replace a daemon
    /// because it is always the installed build; a window stays open across
    /// an update, so it checks that before each contact ([`Beside::still`]),
    /// and is otherwise [`Fault::Updated`] (C233).
    Window { sibling: Beside },
}

/// The `acqd` beside this program at one look (C82, a frontend starts
/// only the `acqd` beside it): what a window's door keeps when it opens
/// and compares at each contact (C233).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beside {
    /// A file, as the filesystem identifies it.
    File(acquisition_protocol::artifact::FileIdentity),
    /// No file of that name.
    Missing,
    /// One the look could not identify: unreadable, or this program's own
    /// path unresolved. Never taken for missing, so a look that changed in
    /// kind is told from one that did not ([`Beside::still`]).
    Unreadable,
}

impl Beside {
    /// The `acqd` beside this program now.
    pub fn now() -> Beside {
        match acquisition_client::artifact::sibling() {
            Ok(found) => Beside::File(found.identity),
            Err(SiblingError::Absent(LocateError { io: None, .. })) => Beside::Missing,
            Err(_) => Beside::Unreadable,
        }
    }

    /// C233: whether a window that opened beside `self` may open the door
    /// beside `now`: the same file, or two looks of one kind with no file to
    /// compare. An unreadable pair goes on, to whatever the client's door
    /// does with an `acqd` it cannot read, as `acq` would (C232).
    pub fn still(&self, now: &Beside) -> bool {
        match (self, now) {
            (Beside::File(then), Beside::File(now)) => then.same_file_as(now),
            (Beside::Missing, Beside::Missing) | (Beside::Unreadable, Beside::Unreadable) => true,
            _ => false,
        }
    }
}

/// Who is asking, and in what world (C46). Built once per process or
/// server, after the environment is final.
#[derive(Clone, Debug)]
pub struct Frontend {
    /// The provenance channel every intent write is stamped with (C65),
    /// one per frontend (`cli`, `mcp`, …).
    pub via: &'static str,
    /// The connect policy (C10, C13).
    pub door: Door,
    /// The provider this process wants (C88), checked at construction.
    pub provider: &'static str,
    /// The world's root as named at construction (C83, C147): the store
    /// root above the provider directories, not yet canonicalised (a use
    /// door creates it). Every door, ledger read and log path of this
    /// frontend acts on it.
    pub root: PathBuf,
    /// `ACQ_JOURNAL` as this frontend's environment named it, read once
    /// with the rest (C147): which journal a daemon started from here
    /// writes, for a reader with no daemon to ask (the diagnosis).
    pub journal: JournalKnob,
}

/// What `ACQ_JOURNAL` says, in the daemon's reading of it (`rails.rs`):
/// unset (or not UTF-8), the world's default journal; empty or `0`, no
/// journal; anything else, that path, made absolute against the working
/// directory as the daemon makes it (C152).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JournalKnob {
    Default,
    Off,
    At(PathBuf),
}

impl JournalKnob {
    /// This process's `ACQ_JOURNAL`.
    pub fn from_environment() -> JournalKnob {
        match std::env::var("ACQ_JOURNAL") {
            Ok(p) if p.trim().is_empty() || p.trim() == "0" => JournalKnob::Off,
            Ok(p) => JournalKnob::At(std::path::absolute(&p).unwrap_or_else(|_| PathBuf::from(p))),
            Err(_) => JournalKnob::Default,
        }
    }
}

/// The index listing, every account with its store file (C12: the
/// store's non-secret index, no daemon), as one document counted beside
/// its rows (C149): `total` every account the index knows, `accounts`
/// those listed — every one as [`Frontend::accounts`] reads them, ten
/// once [`Accounts::bounded`] (C53, the read economy; no exemption for a
/// handful of names) — and `left_out` the rest.
#[derive(Clone, Debug, Serialize)]
pub struct Accounts {
    pub provider: String,
    /// Every account the index knows.
    pub total: usize,
    pub accounts: Vec<AccountRow>,
    /// The accounts not in `accounts`.
    pub left_out: usize,
    /// What lists them all: the request's `expand`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out_needs: Option<&'static str>,
}

impl Accounts {
    /// The listing as a frontend answers it: ten accounts in the index's
    /// order, every one under `expand`, the count whole.
    pub fn bounded(mut self, expand: bool) -> Accounts {
        let (kept, left_out) =
            acquisition_store::bound::bounded(std::mem::take(&mut self.accounts), None, expand);
        self.accounts = kept;
        self.left_out += left_out;
        self.left_out_needs = (self.left_out > 0).then_some("expand");
        self
    }
}

/// One account the index knows.
#[derive(Clone, Debug, Serialize)]
pub struct AccountRow {
    pub username: String,
    /// The last sign-in or token refresh (C146: a login and a refresh's
    /// persist both write it; the name is the contract and stays).
    pub last_login: i64,
    pub last_login_age: String,
    /// The account's login is kept in the keyring; false where it lived
    /// in a daemon alone (no keyring, a failed save) or was logged out.
    pub persisted: bool,
    pub uuid: Option<String>,
    /// The account's facts file, whether or not it exists yet.
    pub store: PathBuf,
    /// What a command names the account by ([`Index::selector`], #479):
    /// none for an entry no words pick alone, which a refusal offers no
    /// retry. Not part of the document, whose `username` and `uuid`
    /// already say it.
    #[serde(skip)]
    pub selector: Option<Selector>,
}

impl AccountRow {
    /// One account as `index` knows it, its store's path under `dir`,
    /// its last sign-in or token refresh said as an age at `now`, the
    /// answer's time (C53).
    pub fn of(index: &Index, entry: &AccountEntry, dir: &std::path::Path, now: i64) -> AccountRow {
        AccountRow {
            username: entry.username.clone(),
            last_login: entry.last_login,
            last_login_age: acquisition_store::age::ago(now, Some(entry.last_login)),
            persisted: entry.persisted,
            uuid: entry.uuid.clone(),
            store: entry.facts_path(dir),
            selector: index.selector(entry),
        }
    }
}

impl Frontend {
    /// C88 (the provider knob checked once) and C10: a human's frontend,
    /// from this process's environment.
    pub fn human(via: &'static str) -> Result<Frontend, Fault> {
        Frontend::from_environment(via, Door::Human)
    }

    /// C88 and C13: an agent's frontend, from this process's environment.
    pub fn agent(via: &'static str) -> Result<Frontend, Fault> {
        Frontend::from_environment(via, Door::Agent)
    }

    /// C232 and C233: the desktop window's frontend, from this process's
    /// environment, its door keeping the `acqd` beside this program as one
    /// look finds it now. A window builds it once, when it opens.
    pub fn window(via: &'static str) -> Result<Frontend, Fault> {
        Frontend::from_environment(
            via,
            Door::Window {
                sibling: Beside::now(),
            },
        )
    }

    fn from_environment(via: &'static str, door: Door) -> Result<Frontend, Fault> {
        acquisition_protocol::provider::check_environment().map_err(Fault::Environment)?;
        // C156: the declared shell, checked once with the provider, so a
        // mistyped value is refused before any command is printed
        acquisition_search::answer::Shell::declared().map_err(Fault::Environment)?;
        // A clock fixed to a value that is not whole seconds is refused
        // before any age is said against it
        acquisition_store::check_now().map_err(Fault::Environment)?;
        let provider = acquisition_protocol::provider::wanted();
        Ok(Frontend {
            via,
            door,
            provider,
            root: intended_root(),
            journal: JournalKnob::from_environment(),
        })
    }

    /// The provider's store directory in this frontend's world:
    /// `<root>/<provider>`, where the index, the facts and the intent
    /// live.
    pub fn dir(&self) -> PathBuf {
        self.root.join(self.provider)
    }

    /// C167 (user-scoped intent in a file of its own): the world's user
    /// file, `user.db` beside the account files, opened as
    /// [`Account::intent`] opens an account's. It needs no account and no
    /// login, but a world: a provider directory that does not exist is
    /// `not_logged_in` naming it, as a store read answers (C121). A
    /// `user.db` holding an account's facts from a build before the
    /// account path's escape is the refusal `user_file_holds_account`,
    /// its field the file, its words the move that frees it.
    pub fn user(&self) -> anyhow::Result<User> {
        let dir = self.dir();
        if !dir.is_dir() {
            return Err(Fault::NoAccounts {
                dir,
                provider: self.provider.to_string(),
                next: self.act(Act::LogIn),
            }
            .into());
        }
        User::open_for(&dir).map_err(|e| match e {
            AnnotationError::HoldsAccountFacts(found) => {
                let mut fields = serde_json::Map::new();
                fields.insert("file".into(), json!(found.file.display().to_string()));
                Pointed {
                    kind: "user_file_holds_account",
                    message: found.to_string(),
                    ways: Vec::new(),
                    fields,
                }
                .into()
            }
            other => Fault::Unopened(other.into()).into(),
        })
    }

    pub(crate) fn index(&self) -> Result<Index, Fault> {
        Index::load(&self.dir()).map_err(Fault::Unopened)
    }

    /// Every account the index knows: for a verb that asks something of
    /// the world over every account, never of one (a saved search's
    /// realm, C167). Each carries the maker's selector, or none for an
    /// entry no words pick alone: such a read prints no command.
    pub fn every_account(&self) -> Result<Vec<Account<Option<Selector>>>, Fault> {
        let index = self.index()?;
        Ok(index
            .entries()
            .iter()
            .map(|entry| Account {
                frontend: self.clone(),
                entry: entry.clone(),
                selector: index.selector(entry),
            })
            .collect())
    }

    /// C12: every account the index knows, each with its store path; an
    /// empty listing is an answer, never a fault.
    pub fn accounts(&self) -> Result<Accounts, Fault> {
        Ok(self.accounts_of(&self.index()?))
    }

    /// [`Self::accounts`] of an index already read.
    pub(crate) fn accounts_of(&self, index: &Index) -> Accounts {
        let now = acquisition_store::now();
        let accounts: Vec<AccountRow> = index
            .entries()
            .iter()
            .map(|e| AccountRow::of(index, e, &self.dir(), now))
            .collect();
        Accounts {
            provider: self.provider.to_string(),
            total: accounts.len(),
            accounts,
            left_out: 0,
            left_out_needs: None,
        }
    }

    /// C121 (an account that cannot be picked): the one account a
    /// selector names — an exact username, a name without its
    /// discriminator, or a uuid, else a name the account holds for its
    /// keyring, whole ([`Index::resolve`]) — or the sole one known. This
    /// is the one place a name a person types is matched (C210): what
    /// goes to the daemon is the account's id ([`Account::id`]).
    /// Refused as `not_logged_in` (none known), `unknown_account` (a
    /// name the index does not hold) or `ambiguous_account`, each with the
    /// accounts as [`Frontend::accounts`] lists them.
    pub fn account(&self, selector: Option<&str>) -> Result<Account, Fault> {
        let index = self.index()?;
        let now = acquisition_store::now();
        match index.resolve(selector) {
            Ok(entry) => Ok(Account {
                frontend: self.clone(),
                entry: entry.clone(),
                // what a command names it by: the maker's, else the words
                // that picked it (with none typed, the sole entry is
                // picked, and its username picks it too)
                selector: index.selector(entry).unwrap_or_else(|| {
                    Selector::typed(selector.unwrap_or(entry.username.as_str()))
                }),
            }),
            Err(Resolve::Empty) => Err(Fault::NoAccounts {
                dir: self.dir(),
                provider: self.provider.to_string(),
                next: self.act(Act::LogIn),
            }),
            Err(Resolve::NotFound(selector)) => Err(Fault::UnknownAccount {
                selector,
                known: self.accounts_of(&index).accounts,
            }),
            Err(Resolve::Ambiguous(entries)) => Err(Fault::AmbiguousAccount {
                candidates: entries
                    .iter()
                    .map(|e| AccountRow::of(&index, e, &self.dir(), now))
                    .collect(),
            }),
        }
    }

    /// The account whose id is `id`, by the index's ids alone: a name that
    /// reads as an id is never met ([`Frontend::account`] matches both).
    pub(crate) fn account_by_id(&self, id: &str) -> Result<Account, Fault> {
        let index = self.index()?;
        let Some(entry) = index.by_id(id) else {
            return Err(Fault::UnknownAccount {
                selector: id.to_string(),
                known: self.accounts()?.accounts,
            });
        };
        Ok(Account {
            frontend: self.clone(),
            entry: entry.clone(),
            selector: index.selector(entry).unwrap_or_else(|| Selector::typed(id)),
        })
    }

    /// C10 and C13: the use door under this frontend's [`Door`]. A human
    /// door and a window's spawn and replace; an agent door spawns and
    /// never replaces. Absence this door may not fill is
    /// [`Fault::NoDaemon`]; the caller reads [`Client::spawned`]. A window
    /// from before an update is [`Fault::Updated`], before any contact
    /// (C233).
    pub async fn connect(&self) -> Result<Client, Fault> {
        self.same_build()?;
        let options = match self.door {
            Door::Human | Door::Window { .. } => ConnectOptions::interactive(true),
            Door::Agent => ConnectOptions::autonomous(true),
        };
        match Client::connect_at(&self.root, options).await {
            Ok(client) => Ok(client),
            Err(ConnectError::Absent { because }) => Err(Fault::NoDaemon {
                because: Some(because),
                next: self.act(Act::StartDaemon),
            }),
            Err(door) => Err(Fault::Door(door)),
        }
    }

    /// C10 (an observer never spawns or replaces): this world's daemon if
    /// it is this client's, `None` when nothing listens, and a fault for
    /// another daemon or an unresponsive peer. A window from before an
    /// update is [`Fault::Updated`], before any contact (C233).
    pub async fn observe(&self) -> Result<Option<Client>, Fault> {
        self.same_build()?;
        match Client::observe_at(&self.root)
            .await
            .map_err(Fault::Transport)?
        {
            Observed::Compatible(client) => Ok(Some(client)),
            Observed::Absent => Ok(None),
            Observed::Incompatible(found) => Err(Fault::AnotherDaemon {
                found: Box::new(found),
                next: self.act(Act::StopDaemon),
            }),
            Observed::Unresponsive(found) => Err(Fault::Unresponsive(found)),
        }
    }

    /// C233 (a window from before an update opens no door): a window's door
    /// goes on while the `acqd` beside it is still what it kept
    /// ([`Beside::still`]). The sibling is identified at each call, never
    /// cached, and by its identity alone, never its hash: a reinstall of
    /// the same bytes costs one reopen. It contacts no daemon, so it stands
    /// first in [`Frontend::connect`] and [`Frontend::observe`].
    fn same_build(&self) -> Result<(), Fault> {
        match &self.door {
            Door::Window { sibling: kept } if !kept.still(&Beside::now()) => Err(Fault::Updated),
            _ => Ok(()),
        }
    }

    /// C10: the observation door for a verb that acts on the daemon
    /// running (a cancel, a priority): absence is [`Fault::NoDaemon`].
    pub async fn attach(&self) -> Result<Client, Fault> {
        self.observe().await?.ok_or_else(|| Fault::NoDaemon {
            because: None,
            next: self.act(Act::StartDaemon),
        })
    }

    /// `command` as it runs in this frontend's whole world from a terminal
    /// of `shell`: its provider and its store root, each always, the
    /// defaults included, set in the shell's own syntax (C147, C156),
    /// whatever that terminal's own environment names (a terminal that
    /// exports `ACQ_PROVIDER=mock` repairs the real world all the same).
    pub fn command_in(&self, shell: Shell, command: &str) -> String {
        let root = self.root.display().to_string();
        let env = [
            (acquisition_protocol::provider::KNOB, self.provider),
            ("ACQ_STORE_DIR", root.as_str()),
        ];
        shell.with_environment(&env, command)
    }

    /// The person's acts an answer asks for as its one `next`, or none.
    pub fn acts(&self, acts: impl IntoIterator<Item = Act<'static>>) -> Option<String> {
        let said: Vec<String> = acts.into_iter().map(|act| self.act(act)).collect();
        (!said.is_empty()).then(|| said.join("; and "))
    }

    /// A person's act as a refusal's `next` says it: the one maker of the
    /// sentence for every act only a person may take, its command run in
    /// this frontend's world (the provider and store root it was given, so
    /// a terminal whose own environment names another world repairs this
    /// one), and where the shell keeps what it set.
    pub fn act(&self, act: Act<'_>) -> String {
        let shell = Shell::of_environment();
        let kept = if shell.keeps_environment() {
            ", which leaves the variables it sets in that window"
        } else {
            ""
        };
        let (lead, who, command, after) = match act {
            // files, and no command moves them
            Act::MoveAside => {
                return "with no Acquisition process running, a person moves each file left \
                        standing aside, its -wal and -shm with it where they stand; then the \
                        same restore puts back what it left"
                    .to_string();
            }
            Act::StartDaemon => (
                "",
                "starts one",
                "acq auth check".to_string(),
                " (the README, \"Your agent\")",
            ),
            Act::LogIn => ("", "logs in", "acq auth".to_string(), ""),
            Act::StopDaemon => ("", "stops it", "acq daemon stop".to_string(), ""),
            // both ways on, in an order true whichever holds the store
            Act::FreeStore => (
                "if a daemon is running, ",
                "stops it",
                "acq daemon stop".to_string(),
                "; otherwise the other command is left to finish",
            ),
            // the account named always, so the line runs as printed in a
            // world of several accounts
            Act::FirstRead { account } => (
                "",
                "makes it",
                first_read_line(shell, account),
                " (listing the leagues on disk makes each of the account's files that is missing)",
            ),
            // no account named: the reader has several, and the command
            // named alone answers with a line for each; an account
            // forgotten since leaves one, which it forgets
            Act::Forget => (
                "to stop listing an account that is not used here, ",
                "forgets it",
                "acq accounts forget".to_string(),
                ", which over several accounts lists them and the line for each one a name or an \
                 id picks, and over a single account forgets it",
            ),
        };
        format!(
            "{lead}a person {who} from a terminal: `{}`{kept}{after}",
            self.command_in(shell, &command)
        )
    }
}

/// `acq leagues --stored` as `account`, the line [`Act::FirstRead`]
/// prints, each word quoted for `shell`: the account through
/// [`option_words`], so a name that opens with a hyphen is the option's
/// value and never a flag.
fn first_read_line(shell: Shell, account: &str) -> String {
    [
        vec!["acq".to_string(), "leagues".into(), "--stored".into()],
        option_words("--account", account),
    ]
    .concat()
    .iter()
    .map(|w| shell.quoted(w))
    .collect::<Vec<_>>()
    .join(" ")
}

/// `name` and `value` as a command line's words: one word, `=` joined,
/// where the value opens with a hyphen, so it is never read as a flag.
pub fn option_words(name: &str, value: &str) -> Vec<String> {
    match value.starts_with('-') {
        true => vec![format!("{name}={value}")],
        false => vec![name.to_string(), value.to_string()],
    }
}

/// An act only a person may take, which a refusal's `next` says
/// ([`Frontend::act`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act<'a> {
    /// A daemon started in this world.
    StartDaemon,
    /// A login in this world.
    LogIn,
    /// The daemon standing in this world's place stopped.
    StopDaemon,
    /// C193: this world's store let go by whatever holds its lock, which
    /// the lock does not tell apart (`fault::WorldHeld`): a daemon, if
    /// one is running, stopped; otherwise the command that holds it left
    /// to finish.
    FreeStore,
    /// C124 (a reader makes no file): the account `account` names opened
    /// once in this world through the writing door, which makes each of
    /// its files that is missing: `acq leagues --stored`
    /// ([`Account::league_list`]), which needs no daemon.
    FirstRead { account: &'a Selector },
    /// The files a restore left standing moved aside, which frees each
    /// for the same restore run again.
    MoveAside,
    /// C237: an account of this world forgotten, which one left to the
    /// person: `acq accounts forget`, whose refusal over several accounts
    /// lists them and prints the line that forgets each.
    Forget,
}

/// The one refusal sentence for a word that names no realm (C58, the
/// realm above league), for every frontend's argument reader.
pub fn realm(word: &str) -> Result<Realm, String> {
    Realm::parse(word).ok_or_else(|| {
        format!(
            "unknown realm {word:?} (one of {})",
            Realm::ALL.map(Realm::as_str).join(", ")
        )
    })
}

/// C166: the one refusal sentence for a word that names no state of the
/// job list, for every frontend's argument reader: `open` (waiting or
/// running), `finished` (done, failed, cancelled or skipped) or `all`.
pub fn list_state(word: &str) -> Result<ListState, String> {
    ListState::ALL
        .into_iter()
        .find(|state| state.as_str() == word)
        .ok_or_else(|| format!("unknown job state {word:?} (one of open, finished, all)"))
}

/// A resolved account (C121): an entry of the world's index, the
/// frontend that resolved it, and `S`, what a command names it by. Its
/// fields are the crate's, so only [`Frontend::account`] and
/// [`Frontend::every_account`] make one, from the index as it stands, and
/// nothing outside the crate changes one after it is made. The first
/// always has a [`Selector`]; the second's, which print nothing, carry the
/// maker's or none.
#[derive(Clone, Debug)]
pub struct Account<S = Selector> {
    pub(crate) frontend: Frontend,
    pub(crate) entry: AccountEntry,
    pub(crate) selector: S,
}

impl<S> Account<S> {
    /// The account's name as the index holds it: what a text, a page and
    /// a refusal call the account by.
    pub fn username(&self) -> &str {
        &self.entry.username
    }

    /// The account's facts file in its frontend's world, whether or not it
    /// exists yet: the file its index entry names, kept across a rename
    /// (C201).
    pub fn facts_path(&self) -> PathBuf {
        self.entry.facts_path(&self.frontend.dir())
    }

    /// C12: the account's facts, read through the store's own API: the
    /// file its index entry names, kept across a rename (C201). C193 (a
    /// frontend reads the facts through a type that cannot write them):
    /// the handle reads and has no method that alters the file. A file at
    /// this build's format is opened read-only and nothing else is done
    /// to it; one the writer would make or migrate is handed to the
    /// writing door first ([`crate::facts_door::make_current`]); and one
    /// the writer refuses is refused in the writer's words.
    pub fn facts(&self) -> Result<Store, Fault> {
        crate::facts_door::make_current(self)?;
        self.own_facts()
    }

    /// The one place the verbs open an account's facts to read them, and so
    /// the one check that they are its own (#479). The ids are compared,
    /// never the names, so a rename passes; a file that records no account
    /// yet is its own, and so is any file of an entry with no id to
    /// compare. A copied file's present is fetched again by a refresh and
    /// its history is not (C201), and the account's prices are in its
    /// intent file (C35), untouched: the words say both.
    fn own_facts(&self) -> Result<Store, Fault> {
        let path = self.facts_path();
        let facts = Store::open_read_only(&path).map_err(Fault::Unopened)?;
        let Some(id) = self.entry.uuid.as_deref() else {
            return Ok(facts);
        };
        let recorded = facts.account_uuids().map_err(Fault::Unopened)?;
        match recorded.iter().find(|recorded| *recorded != id) {
            None => Ok(facts),
            Some(other) => Err(Fault::Unopened(anyhow::anyhow!(
                "the account selected is `{}` (id {id}), and its facts file {} records another account's facts (id {other}): the store's files do not match its index. Move that file aside and put the account's own facts back from a backup; that file holds none of the account's prices, and a refresh fetches what the account holds now but none of its history",
                self.entry.username,
                path.display()
            ))),
        }
    }
}

impl Account {
    /// What a printed command names the account by (#479): its username
    /// where that picks it alone in the index it was resolved from, else
    /// its id, else the words that picked it ([`Index::selector`]). What
    /// words say is [`Account::username`].
    pub fn selector(&self) -> &Selector {
        &self.selector
    }

    /// The account's facts opened read-only, never made nor migrated, or
    /// why they could not be, in words: for a verb that needs no facts and
    /// counts from them where it can (a price clear's receipt), and says
    /// why where it cannot.
    pub fn facts_read(&self) -> Result<Store, String> {
        self.own_facts().map_err(|e| format!("{e:#}"))
    }

    /// C35 (intent is irreplaceable, one file per account uuid): the
    /// account's intent file, or [`Fault::NoUuid`] for an entry that
    /// predates uuid-at-login.
    pub fn intent(&self) -> Result<Annotations, Fault> {
        Annotations::open_for(&self.frontend.dir(), self.uuid()?)
            .map_err(|e| Fault::Unopened(e.into()))
    }

    /// The uuid the account's intent file is named by, or
    /// [`Fault::NoUuid`] for an entry that predates uuid-at-login.
    pub(crate) fn uuid(&self) -> Result<&str, Fault> {
        self.entry.uuid.as_deref().ok_or_else(|| Fault::NoUuid {
            username: self.entry.username.clone(),
            next: self.frontend.act(Act::LogIn),
        })
    }

    /// C210 (an account is its id on the socket): the id a request names
    /// this account to the daemon by, its profile uuid, or
    /// [`Fault::NoSession`] for an entry that has none: no daemon holds a
    /// session for it, and a login gives it one.
    pub fn id(&self) -> Result<&str, Fault> {
        self.entry.uuid.as_deref().ok_or_else(|| Fault::NoSession {
            username: self.entry.username.clone(),
            next: self.frontend.act(Act::LogIn),
        })
    }

    /// Whether `request` is this account's to answer, and the request named
    /// by the words that pick this account alone ([`Index::selector`]), or
    /// by none where no words do, for the search to fill with the id (#479,
    /// C46). Its own are no words, and words the index resolves to its
    /// entry or finds ambiguous among entries that include it; any other is
    /// the search's `account_mismatch`. Entries are compared within the one
    /// index loaded here, never with the entry this `Account` holds, whose
    /// `last_login` a refresh rewrites; an index that no longer holds this
    /// id is [`Fault::UnknownAccount`] (C237). A door calls it before the
    /// corpus is loaded, so a refusal of the load repeats these words too.
    pub fn names(&self, request: &mut acquisition_search::Request) -> anyhow::Result<()> {
        let id = self.id()?;
        let index = self.frontend.index()?;
        let Some(current) = index.by_id(id) else {
            return Err(Fault::UnknownAccount {
                selector: id.to_string(),
                known: self.frontend.accounts_of(&index).accounts,
            }
            .into());
        };
        let selector = index.selector(current);
        if let Some(words) = request.scope.account.as_deref() {
            match index.resolve(Some(words)) {
                Ok(found) if found == current => {}
                Err(Resolve::Ambiguous(entries)) if entries.contains(current) => {}
                _ => {
                    return Err(acquisition_search::SearchError::Scope {
                        kind: "account_mismatch",
                        message: format!(
                            "this request names account `{words}`, and the account selected is `{}`: a request is answered for the account it names, so select that account, or remove the request's account to ask the selected one",
                            selector.as_ref().map_or(id, |selector| selector.as_str())
                        ),
                        offers: Vec::new(),
                    }
                    .into());
                }
            }
        }
        request.scope.account = selector.map(|selector| selector.as_str().to_string());
        Ok(())
    }

    /// C12: both, intent first (an entry without a uuid is refused before
    /// a facts file is opened), the facts its own ([`Account::facts`]).
    pub fn open(&self) -> Result<Opened, Fault> {
        let intent = self.intent()?;
        let facts = self.facts()?;
        Ok(Opened {
            account: self.clone(),
            facts,
            intent,
        })
    }

    /// C124 (a read never migrates): both for a frontend that only reads,
    /// intent first as [`Account::open`] has them, each through the
    /// store's read-only door ([`Annotations::open_read_only_for`],
    /// [`Store::open_read_only`]). Neither file is made, migrated or
    /// written, and a write through the intent handle is refused: a file
    /// this build would migrate is refused until a writing door has
    /// opened it.
    /// A file that is not there is [`Fault::NotMadeYet`], judged as each is
    /// opened, so the intent's own refusal is never hidden behind a missing
    /// facts file: the act `next` names would meet it first.
    pub fn open_read_only(&self) -> Result<Opened, Fault> {
        let dir = self.frontend.dir();
        self.intent_made()?;
        let intent = Annotations::open_read_only_for(&dir, self.uuid()?)
            .map_err(|e| Fault::Unopened(e.into()))?;
        self.made(&self.facts_path(), Unmade::Facts)?;
        let facts = self.own_facts()?;
        Ok(Opened {
            account: self.clone(),
            facts,
            intent,
        })
    }

    /// [`Account::made`] of the file of prices.
    pub(crate) fn intent_made(&self) -> Result<(), Fault> {
        let file = acquisition_store::annotations_path(&self.frontend.dir(), self.uuid()?);
        self.made(&file, Unmade::Intent)
    }

    /// [`Account::open_read_only`]'s look before it opens `path`, the
    /// store's one look ([`acquisition_store::file_stands`]), which the
    /// writing door's reading of a facts file takes too:
    /// [`Fault::NotMadeYet`] for a file absent for certain, and for what
    /// stands there and is no file, or a path that could not be looked
    /// at, the look's own refusal, which says what was found.
    fn made(&self, path: &std::path::Path, file: Unmade) -> Result<(), Fault> {
        match acquisition_store::file_stands(path) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Fault::NotMadeYet {
                username: self.entry.username.clone(),
                file,
                next: self.frontend.act(Act::FirstRead {
                    account: &self.selector,
                }),
            }),
            Err(e) => Err(Fault::Unopened(e)),
        }
    }

    /// C235 (the unnamed place): the realm and the league a request that
    /// takes both is answered in, `realm` and `league` as it named them:
    /// named whole, as named, with no file read, but for a read of stash
    /// tabs in a realm that has none, which is refused; else the one place of
    /// its candidates (C236, a request's places), or its refusal.
    /// It contacts no daemon, so a frontend calls it before it reaches
    /// one.
    pub fn place(
        &self,
        realm: Option<Realm>,
        league: Option<&str>,
        asks: &Asks<'_>,
    ) -> anyhow::Result<(Realm, String)> {
        if let Some(place) = asks.named_whole(realm, league) {
            return Ok(place);
        }
        let facts = self.facts()?;
        place::resolve(&facts, realm, league, asks, &self.selector)
    }

    /// [`Account::place`] for a job on characters, which takes a realm and
    /// no league: `character` is the one it names, if it names one.
    pub fn realm(&self, realm: Option<Realm>, character: Option<&str>) -> anyhow::Result<Realm> {
        if let Some(realm) = realm {
            return Ok(realm);
        }
        let facts = self.facts()?;
        place::resolve_realm(&facts, realm, character, &self.selector)
    }

    /// The stored league list and every league on disk, each beside what
    /// the store holds of it, no daemon: ten unless `expand`. The facts
    /// answer alone, and this is the command a reader's refusal names to
    /// make the account's missing files ([`Act::FirstRead`]): an intent
    /// file that is missing is made, and one that stands is not opened, so
    /// a damaged one refuses nothing here.
    pub fn league_list(&self, expand: bool) -> Result<LeagueListShown, Fault> {
        if let Err(Fault::NotMadeYet { .. }) = self.intent_made() {
            self.intent()?;
        }
        LeagueListShown::read(&self.facts()?, expand, acquisition_store::now())
            .map_err(Fault::Other)
    }
}

/// An account's facts and intent, open together (C12): what the refresh
/// flow reads. The facts are a reader's through either opener (C193, a
/// frontend reads the facts through a type that cannot write them);
/// [`Account::open`]'s intent handle writes, and
/// [`Account::open_read_only`]'s refuses every write.
pub struct Opened {
    pub account: Account,
    pub facts: Store,
    pub intent: Annotations,
}

impl Opened {
    /// [`Account::place`] for a read, over the files already open: what a
    /// window asks, whose files neither this nor any other read may make
    /// or migrate (C124).
    pub fn read_place(
        &self,
        realm: Option<Realm>,
        league: Option<&str>,
    ) -> anyhow::Result<(Realm, String)> {
        let account = self.account.selector();
        place::resolve(&self.facts, realm, league, &Asks::League, account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_protocol::artifact::FileIdentity;

    /// C233, the whole rule: each pair of looks, the window's at its start
    /// and the click's, and whether the click opens the door.
    #[test]
    fn a_window_opens_the_door_beside_what_it_opened_beside() {
        let file = |ino: u64| {
            Beside::File(FileIdentity {
                path: "/install/acqd".into(),
                len: 7,
                mtime_ns: 1,
                dev: 1,
                ino,
            })
        };
        let (missing, unreadable) = (Beside::Missing, Beside::Unreadable);
        for (then, now, opens) in [
            (file(1), file(1), true),
            (file(1), file(2), false),
            (missing.clone(), missing.clone(), true),
            (unreadable.clone(), unreadable.clone(), true),
            (file(1), missing.clone(), false),
            (file(1), unreadable.clone(), false),
            (missing.clone(), file(1), false),
            (missing.clone(), unreadable.clone(), false),
            (unreadable.clone(), file(1), false),
            (unreadable.clone(), missing.clone(), false),
        ] {
            assert_eq!(then.still(&now), opens, "{then:?} then {now:?}");
        }
    }
}
