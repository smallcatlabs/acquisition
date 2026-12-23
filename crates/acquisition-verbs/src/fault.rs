//! The one fault every verb fails with (C11, the failure document; C85,
//! the closed kinds; C121, an account that cannot be picked).
//!
//! A [`Fault`] says what is wrong and knows the two things a failure
//! document carries beside its words on every surface: its wire `kind`
//! (the protocol's word where the protocol has one) and its fields
//! (`accounts`, `next`). Its words with their remedy are made once, by
//! [`crate::ways::fault_words`], one match over this enum, each surface
//! supplying only its spellings (the CLI's `--account`, the MCP's
//! `account` argument). A cause added here later cannot be printed
//! without a kind and a remedy, because that match will not compile.
//!
//! `Display` is the cause in plain words, and the human's command where
//! the remedy is a human's act alone (a login). No id stands in it
//! (C116). A fault is the end of its chain: `source` is none, and an
//! inner error's whole chain is in the words already, so a frontend that
//! prints the chain above it prints this once.

use std::fmt;
use std::path::PathBuf;

use acquisition_client::client::{ConnectError, DaemonError, DaemonId, NotSpawned, Unresponsive};
use acquisition_plan::{PlanError, PutPolicyError, SpendError};
use acquisition_store::Selector;
use serde_json::{Map, Value, json};

use crate::frontend::AccountRow;

/// Why a verb did not answer. One variant per cause the layer knows;
/// `Other` is the escape hatch for what it does not name yet.
#[derive(Debug)]
pub enum Fault {
    /// `ACQ_PROVIDER` names no provider, or a retired knob is set (C88);
    /// or `ACQ_SHELL` names no shell (C156).
    /// Kind `refused`.
    Environment(String),
    /// The index under `dir` knows no account at all. Kind
    /// `not_logged_in`, `accounts: []` (C121), with `next`, a login in
    /// this frontend's world ([`crate::Frontend::act`]).
    NoAccounts {
        dir: PathBuf,
        provider: String,
        next: String,
    },
    /// The selector names no account the index holds: a typo, or an
    /// account forgotten (C237). Kind `unknown_account`, `accounts` the
    /// accounts known, each the row the accounts listing answers (C121).
    UnknownAccount {
        selector: String,
        known: Vec<AccountRow>,
    },
    /// No selector among several accounts, or one naming several. Kind
    /// `ambiguous_account`, `accounts` the accounts to pick from, each the
    /// row the accounts listing answers (C121).
    AmbiguousAccount { candidates: Vec<AccountRow> },
    /// The index entry predates uuid-at-login, so no intent file can be
    /// bound to it (C50). Kind `refused`, with `next`, a login in this
    /// frontend's world.
    NoUuid { username: String, next: String },
    /// The account's index entry has no id, so no daemon holds a session
    /// for it and no request can name it (C210, an account is its id on
    /// the socket): the entry predates uuid-at-login. Kind
    /// `not_logged_in`, with `next`, a login in this frontend's world,
    /// which gives the entry its id.
    NoSession { username: String, next: String },
    /// A facts, intent or index file would not open. Kind `store`.
    Unopened(anyhow::Error),
    /// C124 (a reader makes no file): the read-only door found no file
    /// of `file` for the account, which a writing door makes when it
    /// opens one: this store holds nothing fetched for it, or no prices
    /// and no sync policy, whatever it held before. Kind `store`, with
    /// `next`, the account read once from a terminal in this frontend's
    /// world, which makes each file it lacks
    /// ([`crate::frontend::Act::FirstRead`]).
    NotMadeYet {
        username: String,
        file: Unmade,
        next: String,
    },
    /// C193 (a frontend's writes of the facts go through one door, which
    /// refuses where a daemon could be hurt): a write of the facts found
    /// this world's lock held, and wrote nothing ([`crate::facts_door`],
    /// [`crate::backup::restore`]). `holder` is the pid the lock's holder
    /// recorded, where it had; the words say what the lock shows of it and
    /// no more ([`WorldHeld`]). Kind `store` where a read was asked for
    /// and the account's file was to be made or migrated first, `refused`
    /// for a rebuild and a restore; with `next`, both ways on
    /// ([`crate::frontend::Act::FreeStore`]).
    Held {
        write: FactsWrite,
        username: String,
        holder: Option<u32>,
        next: String,
    },
    /// The account has no sync policy to compile. Kind `refused`. Its
    /// words name the account by `username` and show the first policy's
    /// write as `selector` (#479: a printed command runs as printed).
    NoSyncPolicy {
        username: String,
        selector: Selector,
    },
    /// A malformed plan or policy. Kind `refused`.
    Plan(PlanError),
    /// A plan handed over that is no envelope this build reads (its
    /// words), whose account and scope are readable all the same: the
    /// remedy is the plan compiled again there, under the budget it
    /// names, if any (C42). Kind `refused`.
    UnreadPlan {
        error: PlanError,
        selector: Selector,
        realm: acquisition_protocol::realm::Realm,
        league: String,
        max_requests: Option<std::num::NonZeroU64>,
    },
    /// The policy covers no such league on the realm a plan was asked
    /// for ([`PlanError::LeagueNotCovered`], its words), as the account
    /// it was asked for: the refusal offers the plan of each league the
    /// policy covers there (`refusal::document`), each as `selector` and
    /// under the budget it was asked under, if any (C42). Kind `refused`.
    NotCovered {
        username: String,
        selector: Selector,
        realm: acquisition_protocol::realm::Realm,
        league: String,
        covered: Vec<String>,
        max_requests: Option<std::num::NonZeroU64>,
    },
    /// A plan that may not be spent here: its policy gone or moved, the
    /// wrong provider or account (C44). Kind `refused`.
    Spend(SpendError),
    /// A plan whose policy is gone or moved since it was compiled
    /// ([`SpendError::PolicyGone`], [`SpendError::PolicyMoved`], their
    /// words), as the account and the scope it was applied in: the remedy
    /// is the plan compiled again there, which a surface names in its own
    /// spelling, under the budget the plan was compiled under, if any
    /// (C42: a next step of a budgeted plan carries its budget), as
    /// `selector`. Kind `refused`.
    Replan {
        error: Box<SpendError>,
        username: String,
        selector: Selector,
        realm: acquisition_protocol::realm::Realm,
        league: String,
        max_requests: Option<std::num::NonZeroU64>,
    },
    /// The policy write refused: invalid, unmergeable, or the store's
    /// compare-and-swap. Kind `refused`; the compare-and-swap's is
    /// `conflict`, with `revision` and `current`, in the one refusal
    /// shape (`refusal::document`, C11).
    Policy(PutPolicyError),
    /// A write that names no revision over a stored policy this build
    /// cannot read: never replaced blind (C35, intent is irreplaceable).
    /// Kind `refused`. `username` is the account it was refused for, and
    /// `selector` what the read-back each frontend prints names it by.
    UnreadablePolicy {
        username: String,
        selector: Selector,
        revision: i64,
        detail: String,
    },
    /// No daemon answers, and this door does not start one: `because` is
    /// the use door's reason, `None` for an observation. Kind
    /// `no_daemon`, with `next` (C10, C13).
    NoDaemon {
        because: Option<NotSpawned>,
        next: String,
    },
    /// No daemon to ask and the ledger on disk holds no such job. Kind
    /// `unknown_job` (the daemon's word for an id it does not remember),
    /// with `next` (C45).
    NoJobOnDisk { id: u64, next: String },
    /// No daemon to ask, and the ledger records the job unfinished: it
    /// has no outcome until a daemon runs it. Kind `wrong_state` (the
    /// daemon's word for a result asked too early), with `next` (C45).
    Unfinished {
        id: u64,
        state: String,
        next: String,
    },
    /// The use door did not open (C10): a mismatch it may not resolve, a
    /// spawn that failed, the transport. Its kind is the door's word.
    Door(ConnectError),
    /// An observation found a daemon that is not this client's: never
    /// replaced by an observer (C10). Kind `incompatible`, or
    /// `other_world` for a daemon on another world (C83), with `next`, the
    /// daemon stopped from this frontend's world.
    AnotherDaemon { found: Box<DaemonId>, next: String },
    /// C233 (a window from before an update opens no door): the `acqd`
    /// beside the desktop window is no longer the file it was when the
    /// window opened, so the window may be another build than the daemon
    /// it would start or replace, and no daemon was contacted. Its words
    /// are its remedy, an act a person at the window takes and no
    /// command. Kind `incompatible`, as a daemon of another build is: the
    /// window can no longer tell that it and the `acqd` beside it are one
    /// build.
    Updated,
    /// An observation found a peer that never answered `hello` (C86).
    /// Kind `unresponsive`.
    Unresponsive(Unresponsive),
    /// The daemon's own refusal, its closed kind (C85).
    Daemon(DaemonError),
    /// The conversation with the daemon failed: a closed socket, an
    /// answer of the wrong shape. Kind `transport`.
    Transport(anyhow::Error),
    /// What the layer does not name yet: a store read that failed, the
    /// rest. Kind `refused`.
    Other(anyhow::Error),
}

/// Which of an account's two files a reader found missing
/// ([`Fault::NotMadeYet`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmade {
    /// The facts: what the store holds fetched for the account.
    Facts,
    /// The intent: the prices and the sync policy the store holds for it.
    Intent,
}

/// What was to be written of an account's facts when the world was
/// found held ([`Fault::Held`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactsWrite {
    /// Make the file, where none stands.
    Make,
    /// Make the tables of a file that stands and holds nothing.
    Fill,
    /// Migrate the file from an older format to this build's.
    Migrate,
    /// Re-extract its item columns.
    Rebuild,
    /// Put back from a backup each file the store lacks.
    Restore,
}

/// C193: what a held world lock shows of its holder, and no more:
/// another process, by the pid the lock's file gives where it gives one,
/// which is a daemon or a command that writes the store, since those are
/// what take the lock (a daemon's start, a restore, a rebuild, and a
/// command making or migrating an account's file).
/// Which of them it is, the lock does not say, and so no sentence does.
///
/// The one maker of those words: every refusal a frontend gives because
/// the world's lock is held is written over it ([`Fault::Held`]), so
/// none says a daemon runs where a
/// command may hold the store. The daemon's start says the same of the
/// same lock in its own words (`take_locks`): it links no frontend's
/// crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldHeld {
    /// The pid the holder wrote into the lock's file, where it had.
    pub holder: Option<u32>,
}

impl std::fmt::Display for WorldHeld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let pid = self
            .holder
            .map(|pid| format!(" (pid {pid})"))
            .unwrap_or_default();
        write!(
            f,
            "held by another process{pid}, a daemon or a command that writes the store (a \
             restore, a rebuild, or one making or migrating an account's file)"
        )
    }
}

impl Fault {
    /// The wire word for this fault: the protocol's [`ErrorKind`] word
    /// for the daemon's own refusals and for the causes the daemon names
    /// the same way (C85, C121), the use door's word for a door.
    ///
    /// [`ErrorKind`]: acquisition_protocol::protocol::ErrorKind
    pub fn kind(&self) -> &'static str {
        match self {
            Fault::Environment(_)
            | Fault::NoUuid { .. }
            | Fault::NoSyncPolicy { .. }
            | Fault::Plan(_)
            | Fault::NotCovered { .. }
            | Fault::Spend(_)
            | Fault::Replan { .. }
            | Fault::UnreadPlan { .. }
            | Fault::Policy(_)
            | Fault::UnreadablePolicy { .. }
            | Fault::Other(_) => "refused",
            Fault::NoAccounts { .. } | Fault::NoSession { .. } => "not_logged_in",
            Fault::UnknownAccount { .. } => "unknown_account",
            Fault::AmbiguousAccount { .. } => "ambiguous_account",
            Fault::Unopened(_) | Fault::NotMadeYet { .. } => "store",
            Fault::Held {
                write: FactsWrite::Rebuild | FactsWrite::Restore,
                ..
            } => "refused",
            Fault::Held { .. } => "store",
            Fault::NoDaemon { .. } => "no_daemon",
            Fault::NoJobOnDisk { .. } => "unknown_job",
            Fault::Unfinished { .. } => "wrong_state",
            Fault::Door(door) => door_word(door),
            Fault::AnotherDaemon { found, .. } if !found.world_matches() => "other_world",
            Fault::AnotherDaemon { .. } | Fault::Updated => "incompatible",
            Fault::Unresponsive(_) => "unresponsive",
            Fault::Daemon(refused) => refused.kind.as_str(),
            Fault::Transport(_) => "transport",
        }
    }

    /// The fields a failure document carries beside `error`: `kind`, and
    /// `accounts` or `next` where the variant has them (C11, C121): `next`
    /// wherever the remedy is a person's act (a daemon started, a login,
    /// another daemon stopped), made in the frontend's world when the
    /// fault was ([`crate::Frontend::act`]).
    pub fn fields(&self) -> Map<String, Value> {
        let mut out = Map::new();
        out.insert("kind".into(), json!(self.kind()));
        match self {
            Fault::NoAccounts { .. } => {
                out.insert("accounts".into(), json!([]));
            }
            Fault::UnknownAccount { known, .. } => {
                out.insert("accounts".into(), json!(known));
            }
            Fault::AmbiguousAccount { candidates } => {
                out.insert("accounts".into(), json!(candidates));
            }
            Fault::NoDaemon { next, .. }
            | Fault::NoJobOnDisk { next, .. }
            | Fault::Unfinished { next, .. }
            | Fault::NoUuid { next, .. }
            | Fault::NoSession { next, .. }
            | Fault::NotMadeYet { next, .. }
            | Fault::Held { next, .. }
            | Fault::AnotherDaemon { next, .. } => {
                out.insert("next".into(), json!(next));
            }
            _ => {}
        }
        if let Fault::NoAccounts { next, .. } = self {
            out.insert("next".into(), json!(next));
        }
        out
    }

    /// A client call's failure: the daemon's own refusal when the chain
    /// holds one (C85), the conversation's failure otherwise.
    pub fn from_client(e: anyhow::Error) -> Fault {
        match DaemonError::find(&e) {
            Some(refused) => Fault::Daemon(refused.clone()),
            None => Fault::Transport(e),
        }
    }
}

/// C10 (the doors): the use door's word for why it did not open, the
/// vocabulary the MCP's JSON-RPC errors carry as `data.connect`.
pub fn door_word(door: &ConnectError) -> &'static str {
    match door {
        ConnectError::Absent { .. } => "absent",
        ConnectError::Incompatible { .. } => "incompatible",
        ConnectError::OtherWorld { .. } => "other_world",
        ConnectError::SpawnFailed { .. } => "spawn_failed",
        ConnectError::Unresponsive(_) => "unresponsive",
        ConnectError::Transport(_) => "transport",
    }
}

/// Accounts as a refusal's sentence names them: the first of the
/// store's bound (`acquisition_store::bound::LISTED`), the rest
/// counted; the document's `accounts` lists them all.
pub(crate) fn named(rows: &[AccountRow]) -> String {
    let names = rows.iter().map(|row| row.username.clone()).collect();
    let (shown, left) = acquisition_store::bound::bounded(names, None, false);
    match left {
        0 => shown.join(", "),
        n => format!("{}, and {n} more", shown.join(", ")),
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Environment(why) => f.write_str(why),
            Fault::NoAccounts { dir, provider, .. } => write!(
                f,
                "no account is listed in {} (provider {provider})",
                dir.display()
            ),
            // true of a typo and of an account forgotten (C237), and the
            // names an offer sends the request as (C121, kept)
            Fault::UnknownAccount { selector, known } => write!(
                f,
                "no account listed here is named `{selector}`; the names known: {}",
                match known.is_empty() {
                    true => "none".to_string(),
                    false => named(known),
                }
            ),
            Fault::AmbiguousAccount { candidates } => write!(
                f,
                "{} accounts are known and one is to be picked: {}",
                candidates.len(),
                named(candidates)
            ),
            Fault::NoUuid { username, .. } => write!(
                f,
                "account {username} has no recorded uuid (a login predating uuid-at-login)"
            ),
            Fault::NoSession { username, .. } => write!(
                f,
                "account {username} is not logged in: it has no recorded uuid (a login predating uuid-at-login), and a session is held by one"
            ),
            Fault::Unopened(e) | Fault::Transport(e) | Fault::Other(e) => write!(f, "{e:#}"),
            // what this store holds now, in the account's terms, never
            // its past (a file set and then lost reads the same), nor the
            // file's path; and no retry: reading again finds it missing
            Fault::NotMadeYet {
                username,
                file: Unmade::Facts,
                ..
            } => write!(
                f,
                "this store holds nothing fetched for {username}, so there is no file of its \
                 items to read, and a reader makes none"
            ),
            Fault::NotMadeYet {
                username,
                file: Unmade::Intent,
                ..
            } => write!(
                f,
                "this store holds no prices and no sync policy for {username}, so there is no \
                 file of them to read, and a reader makes none"
            ),
            // what the lock shows of its holder ([`WorldHeld`]), never its
            // path, and what was left untouched. A file is made or migrated
            // beside a daemon of this build alone, and the lock named for
            // the build, not held, shows only that the holder is not known
            // to be one.
            Fault::Held {
                write,
                username,
                holder,
                ..
            } => {
                let held = WorldHeld { holder: *holder };
                let unknown = "and the holder is not known to be a daemon of this build, the \
                               only one";
                match write {
                    FactsWrite::Rebuild => write!(
                        f,
                        "this store is {held}, and a rebuild writes only where none runs; \
                         nothing was rebuilt"
                    ),
                    FactsWrite::Restore => write!(
                        f,
                        "this store is {held}, and a restore writes only where none runs; \
                         nothing was restored"
                    ),
                    FactsWrite::Make => write!(
                        f,
                        "this store has no file of {username}'s items, and one is made before \
                         it is read, but the store is {held}, {unknown} a file is made beside; \
                         none was made"
                    ),
                    FactsWrite::Fill => write!(
                        f,
                        "the file of {username}'s items holds nothing yet, and its tables are \
                         made before it is read, but this store is {held}, {unknown} they are \
                         made beside; the file was left as found"
                    ),
                    FactsWrite::Migrate => write!(
                        f,
                        "the file of {username}'s items is in an older format, and is migrated \
                         before it is read, but this store is {held}, {unknown} a file is \
                         migrated beside; the file was left as found"
                    ),
                }
            }
            Fault::NoSyncPolicy { username, .. } => {
                write!(f, "no sync policy is set for {username}")
            }
            Fault::Plan(e) => write!(f, "{e}"),
            Fault::NotCovered {
                realm,
                league,
                covered,
                ..
            } => write!(
                f,
                "{}",
                PlanError::LeagueNotCovered {
                    realm: *realm,
                    league: league.clone(),
                    covered: covered.clone(),
                }
            ),
            Fault::Spend(e) => write!(f, "{e}"),
            Fault::Replan { error, .. } => write!(f, "{error}"),
            Fault::UnreadPlan { error, .. } => write!(f, "{error}; compile it again"),
            Fault::Policy(e) => write!(f, "{e}"),
            Fault::UnreadablePolicy {
                revision, detail, ..
            } => write!(
                f,
                "the stored sync policy holds a value this build cannot read (revision \
                 {revision}: {detail}); not replaced blind"
            ),
            Fault::NoDaemon { because: None, .. } => f.write_str("daemon is not running"),
            Fault::NoDaemon {
                because: Some(because),
                ..
            } => write!(f, "{}", ConnectError::Absent { because: *because }),
            Fault::NoJobOnDisk { id, .. } => {
                write!(f, "no job {id} on disk, and the daemon is not running")
            }
            Fault::Unfinished { id, state, .. } => write!(
                f,
                "job {id} is recorded {state} on disk and the daemon is not running"
            ),
            Fault::Door(door) => write!(f, "{door}"),
            Fault::AnotherDaemon { found, .. } => write!(f, "{found}"),
            Fault::Updated => f.write_str(
                "Acquisition was updated since this window opened: close it and open it again",
            ),
            Fault::Unresponsive(found) => write!(f, "{found}"),
            Fault::Daemon(refused) => write!(f, "{refused}"),
        }
    }
}

impl std::error::Error for Fault {}

/// The planner's own words carry no account: the compile that meets a
/// missing policy or a league not covered names one (`refresh::compile`).
impl From<PlanError> for Fault {
    fn from(e: PlanError) -> Fault {
        Fault::Plan(e)
    }
}

impl From<SpendError> for Fault {
    fn from(e: SpendError) -> Fault {
        Fault::Spend(e)
    }
}

impl From<PutPolicyError> for Fault {
    fn from(e: PutPolicyError) -> Fault {
        Fault::Policy(e)
    }
}

/// The CLI's `failure_words` with a layer fault in `words`: a surface
/// that spells some faults' remedies otherwise.
pub fn failure_words_by(e: &anyhow::Error, words: impl Fn(&Fault) -> String) -> String {
    let mut parts = Vec::new();
    for link in e.chain() {
        if let Some(fault) = link.downcast_ref::<Fault>() {
            parts.push(words(fault));
            return parts.join(": ");
        }
        // a daemon's refusal no verb wrapped (a login, the dashboard)
        if let Some(refused) = link.downcast_ref::<DaemonError>() {
            parts.push(words(&Fault::Daemon(refused.clone())));
            return parts.join(": ");
        }
        parts.push(link.to_string());
    }
    format!("{e:#}")
}
