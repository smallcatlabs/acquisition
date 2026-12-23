//! The account index: `store/<provider>/accounts.json`, a small non-secret
//! list of the accounts this machine has logged into and not forgotten
//! (GGG username, `name#discriminator`), maintained by the daemon at login,
//! logout and forget and read by frontends to resolve `--account` without a
//! daemon. It is also how the daemon knows which keyring entries to load
//! at start (the keyring crate cannot enumerate). Secrets never live here.
//!
//! C50 (the stable account key): `accounts.json` maps username,
//! discriminator and provider to the uuid; annotation files are named by
//! uuid (`annotations_path`, `annotations.rs`).
//!
//! C201 (the history in an account's facts is kept state): a facts file
//! is never moved or copied, since SQLite's file, `-wal` and `-shm`
//! cannot be renamed safely while a process holds them. So an account
//! keeps the file it has across a rename at GGG: the entry names its
//! file ([`AccountEntry::facts_file`]) wherever it differs from what its
//! username gives ([`account_path`]), and every door opens the file its
//! entry names ([`AccountEntry::facts_path`]). One function says which
//! file an account has ([`Index::facts_for`]): the one the uuid's entry
//! has, or had when the account was forgotten; else a uuid-less entry's
//! under that username; else what the username gives; else, where another
//! account's file, listed or forgotten, already has that name, one made
//! from the uuid. The daemon binds each account it meets, by its id, to
//! its file for its lifetime ([`FactsBinding`]), so a job in flight
//! across a rename lands in the one file.
//!
//! C237 (a forget deletes none of the account's files): a forgotten
//! account leaves the list and its facts file stands, so the index keeps
//! whose file it is on a second list, `forgotten`. Three functions read
//! it and no other does: [`Index::facts_for`], [`Index::record_login`],
//! and [`Index::forgotten`], which a diagnosis takes the account's name
//! out of a public report by. No door, no restore and no verb's answer
//! learns of an account there.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// C224 (a keyring entry is filed under its account's id): an entry
/// names no keyring item, since the item is found by the entry's
/// `uuid`. A file an earlier build wrote may carry `keyring_name` or
/// `keyring_names`; both are read and ignored, and the next write drops
/// them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccountEntry {
    /// GGG username as the token response reports it: `name#discriminator`.
    pub username: String,
    /// Unix seconds of the most recent sign-in or token refresh: a login
    /// and a refresh's persist both write it, through
    /// [`Index::record_login`].
    pub last_login: i64,
    /// A refresh token for this account is in the keyring, under its
    /// `uuid` (C224). False for
    /// one-off sessions (`ACQ_NO_KEYRING`, a failed keyring save) and after
    /// logout; a logout leaves the account listed, and a forget
    /// ([`Index::forget`]) takes it off.
    pub persisted: bool,
    /// From `GET /profile`; stable across name changes. Required at login
    /// (`record_login`) and the key that names the account's annotation
    /// file. An entry written before it was required may lack it: one
    /// re-auth fixes that, no migration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    /// C201: the name of the account's facts file in the store directory,
    /// where it differs from what the username gives: the file an
    /// account renamed at GGG already had, or one made from its uuid where
    /// another entry's file has its username's name. Absent otherwise, so
    /// an index of accounts never renamed is written as before. An entry
    /// that has a file never changes it ([`AccountEntry::facts_name`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts_file: Option<String>,
}

impl AccountEntry {
    /// The name of the facts file this entry has: the one it names, else
    /// what its username gives.
    pub fn facts_name(&self) -> String {
        self.facts_file
            .clone()
            .unwrap_or_else(|| facts_name_of(&self.username))
    }

    /// C201: the account's facts file under the store directory `dir`,
    /// the one file every door opens for it, kept across a rename.
    pub fn facts_path(&self, dir: &Path) -> PathBuf {
        dir.join(self.facts_name())
    }

    /// The entry's file recorded as `file`: named only where its username
    /// gives another.
    fn keep_facts(&mut self, file: String) {
        self.facts_file = (file != facts_name_of(&self.username)).then_some(file);
    }
}

/// C237: a forgotten account's facts file, kept so that a login as the
/// account finds it and no other account is given it, and the name the
/// account had, which the daemon's log still holds.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Forgotten {
    uuid: String,
    /// [`AccountEntry::username`] as the account was forgotten.
    username: String,
    /// [`AccountEntry::facts_name`] as the account was forgotten.
    facts_file: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    accounts: Vec<AccountEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    forgotten: Vec<Forgotten>,
}

#[derive(Debug)]
pub struct Index {
    path: PathBuf,
    entries: Vec<AccountEntry>,
    forgotten: Vec<Forgotten>,
    /// A test's crash: the writes that still land; past them every save
    /// fails, as a process stopped there writes nothing more.
    #[cfg(test)]
    saves_left: std::cell::Cell<Option<usize>>,
}

/// How a selector failed to pick exactly one account.
#[derive(Debug, PartialEq, Eq)]
pub enum Resolve {
    /// No accounts are known at all.
    Empty,
    /// The selector matched nothing.
    NotFound(String),
    /// No selector and more than one account known, or a selector more
    /// than one entry matches: the entries it could mean, each whole.
    Ambiguous(Vec<AccountEntry>),
}

/// A selector's failure in the request's words (C143): the field that
/// picks, never a frontend's flag. No frontend prints these words: the
/// verbs crate meets each as its account fault and the daemon as its own
/// refusal, each with its surface's way on.
impl std::fmt::Display for Resolve {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Resolve::Empty => write!(f, "no accounts known (run `acq auth`)"),
            Resolve::NotFound(s) => write!(f, "no account matches {s:?}"),
            Resolve::Ambiguous(entries) => {
                let names: Vec<&str> = entries.iter().map(|e| e.username.as_str()).collect();
                write!(
                    f,
                    "several accounts are known; `account` names one: {}",
                    names.join(", ")
                )
            }
        }
    }
}

impl std::error::Error for Resolve {}

/// `<dir>/<username>.db`, with the username made filename-safe
/// (`GERWARIC#7694` → `GERWARIC_7694.db`), and a stem that would name a
/// file the world keeps beside the accounts escaped (`ESCAPE`): `user`
/// (`user.db`, C167's user file), `daemon` (`daemon.db`, the queue) and a
/// stem ending `.annotations` (an account's intent file), compared
/// without case, since a filesystem may fold it. The escape puts `~`
/// before the stem, a character `filename_safe` never emits, so an
/// escaped name can meet no username's file and two stems never meet in
/// one escaped name. What a username gives, not the file an account has:
/// a door opens the file its entry names ([`AccountEntry::facts_path`]),
/// kept across a rename (C201).
pub fn account_path(dir: &Path, username: &str) -> PathBuf {
    dir.join(facts_name_of(username))
}

/// The facts file's name `username` gives: [`account_path`]'s, without
/// a directory.
fn facts_name_of(username: &str) -> String {
    let stem = filename_safe(username);
    let lower = stem.to_ascii_lowercase();
    let reserved = RESERVED_STEMS.contains(&lower.as_str()) || lower.ends_with(".annotations");
    match reserved {
        true => format!("{ESCAPE}{stem}.db"),
        false => format!("{stem}.db"),
    }
}

/// The stem of the facts file `username` gives: how the name is spelled
/// in a file name, for recognising it in text (a diagnosis's redaction).
/// Never a file to open: an account's file is the one its entry names
/// ([`AccountEntry::facts_path`]), which a rename leaves under an older
/// name (C201).
pub fn facts_stem_of(username: &str) -> String {
    let name = facts_name_of(username);
    name.strip_suffix(".db").unwrap_or(&name).to_string()
}

/// C201: the facts file's name made from an account's uuid, for a
/// username whose file another account already has. `~`, the escape, is
/// outside [`filename_safe`]'s alphabet and starts no reserved stem with
/// `facts-`, so it meets no username's file.
fn uuid_facts_name(uuid: &str) -> String {
    format!("{ESCAPE}facts-{}.db", filename_safe(uuid))
}

/// C201: which facts file each account a daemon met has, by the account's
/// id (C211, what a daemon remembers is filed under the id), for the
/// daemon's lifetime. Bound at its restore (each entry that has an id to
/// its file, [`FactsBinding::of`]), at a login's profile landing (the id
/// its answer carries to the file [`Index::facts_for`] gives) and, for an
/// id neither bound, where its session is registered
/// ([`FactsBinding::bind_unbound`]); never unbound. A landing asks this,
/// never the index, and the id is the one a job was submitted under, so a
/// job in flight across a rename lands in the account's one file with
/// nothing moved.
#[derive(Debug, Default, Clone)]
pub struct FactsBinding {
    files: std::collections::HashMap<String, String>,
}

impl FactsBinding {
    /// Each of the index's entries that has an id, bound to its file.
    pub fn of(index: &Index) -> FactsBinding {
        FactsBinding {
            files: index
                .entries
                .iter()
                .filter_map(|e| Some((e.uuid.clone()?, e.facts_name())))
                .collect(),
        }
    }

    /// The account `id` bound to `file`, the one [`Index::facts_for`]
    /// gave.
    pub fn bind(&mut self, id: &str, file: String) {
        self.files.insert(id.to_string(), file);
    }

    /// The account `id`, where nothing bound it (no index was read for
    /// it), bound to what `username` gives, as an account never renamed
    /// has. A bound id keeps its file.
    pub fn bind_unbound(&mut self, id: &str, username: &str) {
        self.files
            .entry(id.to_string())
            .or_insert_with(|| facts_name_of(username));
    }

    /// The name of the facts file the account `id` has; `None` for an id
    /// this daemon never bound.
    pub fn name(&self, id: &str) -> Option<&str> {
        self.files.get(id).map(String::as_str)
    }

    /// The facts file the account `id` has under the store directory
    /// `dir`; `None` for an id this daemon never bound.
    pub fn path(&self, dir: &Path, id: &str) -> Option<PathBuf> {
        self.name(id).map(|name| dir.join(name))
    }
}

/// The stems of the world's own `.db` files beside the account files:
/// the user file (`user.rs`) and the daemon's queue (`jobs.rs`).
const RESERVED_STEMS: [&str; 2] = ["user", "daemon"];

/// A world file (`user.db`, `daemon.db`) that holds an account's facts: a
/// build before [`account_path`]'s escape kept an account named `user`
/// or `daemon` there. Nothing is moved: the opener refuses in one
/// sentence naming the move that frees the file, what the next refresh
/// fetches and the history it does not, which the moved file is the only
/// copy of (C201). The case is a mock world's: a real username carries its
/// discriminator, so a real account's file is never a world file's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldsAccountFacts {
    /// The world file as found.
    pub file: PathBuf,
    /// The account name the file's stem is.
    pub account: &'static str,
}

impl HoldsAccountFacts {
    /// Whether the open connection `conn` to the world file `file` (stem
    /// `account`) holds a facts file — the `account` and `items` tables
    /// the facts schema has and no world file does — read from
    /// `sqlite_master` alone, so nothing is written.
    pub(crate) fn probe(
        conn: &rusqlite::Connection,
        file: &Path,
        account: &'static str,
    ) -> rusqlite::Result<Option<HoldsAccountFacts>> {
        let n: i64 = conn.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN ('account', \
             'items')",
            [],
            |r| r.get(0),
        )?;
        Ok((n == 2).then(|| HoldsAccountFacts {
            file: file.to_path_buf(),
            account,
        }))
    }
}

impl std::fmt::Display for HoldsAccountFacts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} holds the facts of an account named {} from an earlier build: with no \
             Acquisition process running, move it and its -wal and -shm files aside, and keep \
             them: the next refresh fetches what the account holds now, but not the history the \
             file held (when each item was first seen, its events and the items since removed), \
             and the moved file is its only copy",
            self.file.display(),
            self.account
        )
    }
}

impl std::error::Error for HoldsAccountFacts {}

/// What an account's reserved stem is prefixed with: outside
/// [`filename_safe`]'s alphabet, and a name every platform's filesystem
/// takes.
const ESCAPE: char = '~';

pub(crate) fn filename_safe(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn index_path(dir: &Path) -> PathBuf {
    dir.join("accounts.json")
}

/// Whether a selector names this account: the exact username, the name
/// without its `#discriminator` (both case-insensitive), or the uuid.
/// Never a prefix.
pub fn account_matches(selector: &str, username: &str, uuid: Option<&str>) -> bool {
    let sel = selector.to_lowercase();
    let u = username.to_lowercase();
    same_name(selector, username)
        || u.split_once('#').is_some_and(|(name, _)| name == sel)
        || uuid == Some(selector)
}

/// The words a printed command names one account by (#479): what
/// `--account` and a request's `account` take, which [`Index::resolve`]
/// reads. It serializes as the string it holds, so a document that
/// carries one has the shape a username had.
///
/// It has two makers, so the compiler lists every place a command's
/// account is named. [`Index::selector`] makes one for an account the
/// index holds: the words that resolve to that account alone. And
/// [`Selector::typed`] carries words a person or a request typed, or a
/// job's account as the daemon reports it, which name what they name
/// and are repeated as given. A site with the account's entry in hand
/// takes the first; the second is for words no index stands behind.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Selector(String);

impl Selector {
    /// Words a person or a request typed, carried as typed: repeated as
    /// given, never checked against an index (that is
    /// [`Index::selector`]'s).
    pub fn typed(words: impl Into<String>) -> Selector {
        Selector(words.into())
    }

    /// The words, to read.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for Selector {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

/// Read as the string it holds, as it serializes.
impl std::fmt::Debug for Selector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.0, f)
    }
}

impl std::fmt::Display for Selector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Whether two usernames are one name to a selector: equal, case aside.
/// The comparison [`account_matches`] makes of a whole name, so two
/// entries it finds equal are told apart by their ids alone (C210, an
/// account is its id on the socket).
pub fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl Index {
    /// A missing file is an empty index.
    pub fn load(dir: &Path) -> Result<Index> {
        let path = index_path(dir);
        let file = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str::<File>(&text)
                .with_context(|| format!("parsing {}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => File::default(),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        Ok(Index {
            path,
            entries: file.accounts,
            forgotten: file.forgotten,
            #[cfg(test)]
            saves_left: std::cell::Cell::new(None),
        })
    }

    pub fn entries(&self) -> &[AccountEntry] {
        &self.entries
    }

    /// The entry of the account `id` (C50, the stable account key): the
    /// one carrying it as its uuid, compared whole.
    pub fn by_id(&self, id: &str) -> Option<&AccountEntry> {
        self.entries.iter().find(|e| e.uuid.as_deref() == Some(id))
    }

    /// The entry of the account `uuid`, known as `username` now (C50,
    /// the stable account key): the one carrying the uuid; else one
    /// named `username` that carries none, which an index file written
    /// before ids holds for the same account and [`Self::record_login`]
    /// adopts. An entry named `username` under another uuid is another
    /// account's (C210, an account is its id on the socket) and is never
    /// the answer, and no entry is found by its name alone.
    pub fn find(&self, uuid: &str, username: &str) -> Option<&AccountEntry> {
        self.position(uuid, username).map(|i| &self.entries[i])
    }

    fn position(&self, uuid: &str, username: &str) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.uuid.as_deref() == Some(uuid))
            .or_else(|| {
                self.entries
                    .iter()
                    .position(|e| e.username == username && e.uuid.is_none())
            })
    }

    /// C201: the name of the facts file the account `uuid`, known as
    /// `username` now, has: the one the uuid's entry has; else the one it
    /// had when it was forgotten (C237); else the one a
    /// uuid-less entry wearing `username` has (the same account, before
    /// uuids, which [`Self::record_login`] adopts); else what the username
    /// gives, unless another account's file already has that name, case
    /// aside (an account renamed away from it keeps it, one forgotten
    /// keeps it too, and a filesystem that folds case holds `Old_1.db`
    /// and `old_1.db` as one file), and then one made from the uuid. A pure function of the index: an
    /// account that has a file is never given another.
    pub fn facts_for(&self, uuid: &str, username: &str) -> String {
        if let Some(e) = self.by_id(uuid) {
            return e.facts_name();
        }
        if let Some(f) = self.forgotten.iter().find(|f| f.uuid == uuid) {
            return f.facts_file.clone();
        }
        if let Some(e) = self
            .entries
            .iter()
            .find(|e| e.uuid.is_none() && e.username == username)
        {
            return e.facts_name();
        }
        let given = facts_name_of(username);
        let mut taken = self
            .entries
            .iter()
            .map(AccountEntry::facts_name)
            .chain(self.forgotten.iter().map(|f| f.facts_file.clone()));
        match taken.any(|file| file.eq_ignore_ascii_case(&given)) {
            true => uuid_facts_name(uuid),
            false => given,
        }
    }

    /// Record a completed login. The uuid is required at login (C50): a
    /// login only reaches the index once the profile fetch delivered it.
    /// If the uuid is already listed under a different username, the
    /// account was renamed — the entry follows the new name (a mapping
    /// update; the uuid-named annotation file is untouched) and keeps the
    /// facts file it had, named in the entry ([`Self::facts_for`], C201).
    /// The keyring item is the uuid's, so a rename moves none (C224). An
    /// account that was forgotten is listed again with the file it had
    /// (C237).
    pub fn record_login(
        &mut self,
        username: &str,
        uuid: &str,
        persisted: bool,
        at: i64,
    ) -> Result<()> {
        // C201: the file the account has, read before the entry moves.
        let file = self.facts_for(uuid, username);
        self.forgotten.retain(|f| f.uuid != uuid);
        // A rename would otherwise leave two entries for one uuid, which no
        // selector could tell apart.
        if let Some(e) = self
            .entries
            .iter_mut()
            .find(|e| e.uuid.as_deref() == Some(uuid))
        {
            e.username = username.to_string();
            e.last_login = at;
            e.persisted = persisted;
            e.keep_facts(file);
            // A uuid-less entry already wearing this name is a pre-uuid
            // leftover for the same account: drop it rather than leave an
            // ambiguous twin. Entries with another uuid keep their row —
            // they point at a different account's annotations.
            self.entries
                .retain(|e| e.username != username || e.uuid.is_some());
            return self.save();
        }
        // C210: only an entry with no uuid is adopted. One wearing this
        // name under another uuid is another account's, kept beside this
        // one: the two are told apart by their ids.
        match self
            .entries
            .iter_mut()
            .find(|e| e.username == username && e.uuid.is_none())
        {
            Some(e) => {
                e.last_login = at;
                e.persisted = persisted;
                e.uuid = Some(uuid.to_string());
                e.keep_facts(file);
            }
            None => {
                let mut e = AccountEntry {
                    username: username.to_string(),
                    last_login: at,
                    persisted,
                    uuid: Some(uuid.to_string()),
                    facts_file: None,
                };
                e.keep_facts(file);
                self.entries.push(e);
            }
        }
        self.save()
    }

    /// C144 with C224 — the index lists an account before the keyring
    /// holds an entry under its id: the account `uuid`, known as
    /// `username` now, is recorded not persisted ([`Self::record_login`])
    /// where no entry carries its id, in one write made before the save;
    /// an account listed needs no write, whatever name its entry wears.
    /// A failed write is the caller's cue not to save.
    pub fn list_account(&mut self, uuid: &str, username: &str, at: i64) -> Result<()> {
        match self.by_id(uuid) {
            Some(_) => Ok(()),
            None => self.record_login(username, uuid, false, at),
        }
    }

    /// C144 — a logout's mark, and a forget's whose keyring clear was
    /// refused: the account's entry, found by [`Self::find`], is no longer
    /// persisted, so no start tries to restore it. No entry, or one
    /// already marked, needs no write.
    pub fn mark_not_persisted(&mut self, uuid: &str, username: &str) -> Result<()> {
        let Some(i) = self.position(uuid, username) else {
            return Ok(());
        };
        match std::mem::replace(&mut self.entries[i].persisted, false) {
            true => self.save(),
            false => Ok(()),
        }
    }

    /// C237 — a forget: the entry that carries the id is taken off the
    /// list, and its name and which facts file is the account's are kept,
    /// in one write. No entry needs no write. No file of the account is
    /// touched.
    pub fn forget(&mut self, uuid: &str) -> Result<()> {
        let Some(i) = self
            .entries
            .iter()
            .position(|e| e.uuid.as_deref() == Some(uuid))
        else {
            return Ok(());
        };
        let entry = self.entries.remove(i);
        self.forgotten.push(Forgotten {
            uuid: uuid.to_string(),
            facts_file: entry.facts_name(),
            username: entry.username,
        });
        self.save()
    }

    /// C237 — what a diagnosis takes out of a report for each account
    /// forgotten and not signed in since: its name, its id and its facts
    /// file's name, each as the account was forgotten; the file is read
    /// for the names the account had before ([`crate::Store::profile_names`]).
    /// For the redaction alone: whatever picks, lists or restores an account reads
    /// [`Self::entries`].
    pub fn forgotten(&self) -> impl Iterator<Item = (&str, &str, &str)> {
        self.forgotten
            .iter()
            .map(|f| (f.username.as_str(), f.uuid.as_str(), f.facts_file.as_str()))
    }

    /// Accounts with a keyring entry, most recent login first: the order
    /// a daemon restores them in.
    pub fn persisted(&self) -> Vec<&AccountEntry> {
        let mut v: Vec<&AccountEntry> = self.entries.iter().filter(|e| e.persisted).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.last_login));
        v
    }

    /// Pick one account. A selector matches the exact username, the
    /// username without its `#discriminator`, or the exact uuid — never a
    /// prefix. A selector two entries match is ambiguous. No selector
    /// picks the sole account, or fails as ambiguous.
    pub fn resolve(&self, selector: Option<&str>) -> Result<&AccountEntry, Resolve> {
        if self.entries.is_empty() {
            return Err(Resolve::Empty);
        }
        match selector {
            None => match self.entries.as_slice() {
                [only] => Ok(only),
                _ => Err(Resolve::Ambiguous(self.entries.clone())),
            },
            Some(sel) => {
                let hits: Vec<&AccountEntry> = self
                    .entries
                    .iter()
                    .filter(|e| account_matches(sel, &e.username, e.uuid.as_deref()))
                    .collect();
                match hits.as_slice() {
                    [one] => Ok(one),
                    [] => Err(Resolve::NotFound(sel.to_string())),
                    many => Err(Resolve::Ambiguous(
                        many.iter().map(|e| (*e).clone()).collect(),
                    )),
                }
            }
        }
    }

    /// The words a printed command names `entry` by (#479, C51: an
    /// account is selected exactly): its username where [`Self::resolve`]
    /// gives that entry for it, else its id where resolving the id gives
    /// that entry, else none, for an entry no words pick alone (one with
    /// no id whose name another entry's name matches). Asked of the
    /// resolver, so it repeats none of its comparisons, and true of the
    /// index as it stands: a later login can make a printed name match
    /// two, which is then refused with each account's own words.
    pub fn selector(&self, entry: &AccountEntry) -> Option<Selector> {
        [Some(entry.username.as_str()), entry.uuid.as_deref()]
            .into_iter()
            .flatten()
            .find(|words| self.resolve(Some(words)).is_ok_and(|found| found == entry))
            .map(|words| Selector(words.to_string()))
    }

    /// C144 (the account index is written atomically, synced): the whole
    /// file to a temporary name no other writer shares, synced, then
    /// renamed over the index and the directory synced, so a reader finds
    /// the old index or the new one, never a torn one, whatever stops the
    /// writer between. The daemon serialises its writers under its one
    /// lock; this is what keeps a crash, or a second process, from
    /// tearing the file.
    fn save(&self) -> Result<()> {
        #[cfg(test)]
        if let Some(left) = self.saves_left.get() {
            anyhow::ensure!(left > 0, "the test's crash: no write lands past here");
            self.saves_left.set(Some(left - 1));
        }
        let tmp = self.write_temp()?;
        let renamed = std::fs::rename(&tmp, &self.path)
            .with_context(|| format!("replacing {}", self.path.display()));
        if renamed.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        renamed?;
        crate::sync_dir(self.path.parent())
            .with_context(|| format!("syncing {}", self.path.display()))
    }

    /// The first half of [`Self::save`]: the whole file written and synced
    /// under a name of its own beside the index. Returns that name.
    fn write_temp(&self) -> Result<PathBuf> {
        use std::io::Write;
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = self.path.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        let file = File {
            accounts: self.entries.clone(),
            forgotten: self.forgotten.clone(),
        };
        let tmp = dir.join(format!(
            ".accounts.json.{}.{}.tmp",
            std::process::id(),
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let written = (|| -> Result<()> {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(serde_json::to_string_pretty(&file)?.as_bytes())?;
            f.sync_all()?;
            Ok(())
        })()
        .with_context(|| format!("writing {}", tmp.display()));
        if written.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        written.map(|()| tmp)
    }
}

#[cfg(test)]
#[path = "../unit/tests/index.rs"]
mod tests;
