//! The account index: `store/<provider>/accounts.json`, a small non-secret
//! list of the accounts this machine has logged into (GGG username,
//! `name#discriminator`), maintained by the daemon at login/logout and
//! read by frontends to resolve `--account` without a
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
//! has; else a uuid-less entry's under that username; else what the
//! username gives; else, where another entry's file
//! already has that name, one made from the uuid. The daemon binds each
//! account it meets, by its id, to its file for its lifetime
//! ([`FactsBinding`]), so a job in flight across a rename lands in the
//! one file.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(from = "StoredEntry")]
pub struct AccountEntry {
    /// GGG username as the token response reports it: `name#discriminator`.
    pub username: String,
    /// Unix seconds of the most recent sign-in or token refresh: a login
    /// ([`Index::record_login`]) and a refresh's persist ([`Index::upsert`])
    /// both write it.
    pub last_login: i64,
    /// A refresh token for this account is in the keyring. False for
    /// one-off sessions (`ACQ_NO_KEYRING`, a failed keyring save) and after
    /// logout; the account stays listed because its store file remains.
    pub persisted: bool,
    /// From `GET /profile`; stable across name changes. Required at login
    /// (`record_login`) and the key that names the account's annotation
    /// file. An entry written before it was required may lack it: one
    /// re-auth fixes that, no migration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    /// C144 (no keyring entry out of the index's reach): every name a
    /// keyring entry for this account may be held under. A name enters
    /// when a credential is saved under it, in the same write that
    /// records the username ([`Index::record_login`]), and leaves only
    /// when a clear under it succeeds ([`Index::settle_keyring_names`]);
    /// a failed clear never drops one. Logout and forget clear every name
    /// here and the username; restore tries them when the username's
    /// entry cannot be read. Absent when empty, so a file written before
    /// it reads and writes unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyring_names: Vec<String>,
    /// C201: the name of the account's facts file in the store directory,
    /// where it differs from what the username gives: the file an
    /// account renamed at GGG already had, or one made from its uuid where
    /// another entry's file has its username's name. Absent otherwise, so
    /// an index of accounts never renamed is written as before. An entry
    /// that has a file never changes it ([`AccountEntry::facts_name`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub facts_file: Option<String>,
}

/// An entry as a file may hold it: files an earlier build wrote carry
/// the single `keyring_name`, read once into `keyring_names` and
/// never written again.
#[derive(Deserialize)]
struct StoredEntry {
    username: String,
    last_login: i64,
    persisted: bool,
    #[serde(default)]
    uuid: Option<String>,
    #[serde(default)]
    keyring_names: Vec<String>,
    #[serde(default)]
    keyring_name: Option<String>,
    #[serde(default)]
    facts_file: Option<String>,
}

impl From<StoredEntry> for AccountEntry {
    fn from(e: StoredEntry) -> AccountEntry {
        let mut names = e.keyring_names;
        if let Some(name) = e.keyring_name
            && !names.contains(&name)
        {
            names.push(name);
        }
        AccountEntry {
            username: e.username,
            last_login: e.last_login,
            persisted: e.persisted,
            uuid: e.uuid,
            keyring_names: names,
            facts_file: e.facts_file,
        }
    }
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

    /// Add each of `names` the entry does not carry yet, in order.
    fn hold(&mut self, names: &[String]) {
        for name in names {
            if !name.is_empty() && !self.keyring_names.contains(name) {
                self.keyring_names.push(name.clone());
            }
        }
    }

    /// Every name a keyring entry for this account may be under: the
    /// username first, then the held names.
    pub fn keyring_reach(&self) -> Vec<String> {
        let mut names = vec![self.username.clone()];
        for name in &self.keyring_names {
            if !names.contains(name) {
                names.push(name.clone());
            }
        }
        names
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    accounts: Vec<AccountEntry>,
}

#[derive(Debug)]
pub struct Index {
    path: PathBuf,
    entries: Vec<AccountEntry>,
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
/// Never a prefix. When no entry matches so, [`Index::resolve`] tries
/// the names entries hold for their keyrings, exactly.
pub fn account_matches(selector: &str, username: &str, uuid: Option<&str>) -> bool {
    let sel = selector.to_lowercase();
    let u = username.to_lowercase();
    same_name(selector, username)
        || u.split_once('#').is_some_and(|(name, _)| name == sel)
        || uuid == Some(selector)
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
        let entries = match std::fs::read_to_string(&path) {
            Ok(text) => {
                serde_json::from_str::<File>(&text)
                    .with_context(|| format!("parsing {}", path.display()))?
                    .accounts
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
        };
        Ok(Index {
            path,
            entries,
            #[cfg(test)]
            saves_left: std::cell::Cell::new(None),
        })
    }

    pub fn entries(&self) -> &[AccountEntry] {
        &self.entries
    }

    pub fn get(&self, username: &str) -> Option<&AccountEntry> {
        self.entries.iter().find(|e| e.username == username)
    }

    /// The entry of the account `id` (C50, the stable account key): the
    /// one carrying it as its uuid, compared whole.
    pub fn by_id(&self, id: &str) -> Option<&AccountEntry> {
        self.entries.iter().find(|e| e.uuid.as_deref() == Some(id))
    }

    /// The account's entry by its stable key (C50): the entry carrying
    /// `uuid` when there is one, otherwise the one named `username`. A
    /// session's username can run ahead of the index (a rename whose
    /// index write failed), its uuid cannot. An entry named `username`
    /// under another uuid is another account's (C210, an account is its
    /// id on the socket) and is never the answer for `uuid`.
    pub fn find(&self, uuid: Option<&str>, username: &str) -> Option<&AccountEntry> {
        self.position(uuid, username).map(|i| &self.entries[i])
    }

    fn position(&self, uuid: Option<&str>, username: &str) -> Option<usize> {
        uuid.and_then(|uuid| {
            self.entries
                .iter()
                .position(|e| e.uuid.as_deref() == Some(uuid))
        })
        .or_else(|| {
            self.entries
                .iter()
                .position(|e| e.username == username && (uuid.is_none() || e.uuid.is_none()))
        })
    }

    /// C201: the name of the facts file the account `uuid`, known as
    /// `username` now, has: the one the uuid's entry has; else the one a
    /// uuid-less entry wearing `username` has (the same account, before
    /// uuids, which [`Self::record_login`] adopts); else what the username
    /// gives, unless another entry's file already has that name, case
    /// aside (an account renamed away from it keeps it, and a filesystem
    /// that folds case holds `Old_1.db` and `old_1.db` as one file), and
    /// then one made from the uuid. A pure function of the index: an
    /// entry that has a file is never given another.
    pub fn facts_for(&self, uuid: &str, username: &str) -> String {
        if let Some(e) = self
            .entries
            .iter()
            .find(|e| e.uuid.as_deref() == Some(uuid))
            .or_else(|| {
                self.entries
                    .iter()
                    .find(|e| e.uuid.is_none() && e.username == username)
            })
        {
            return e.facts_name();
        }
        let given = facts_name_of(username);
        match self
            .entries
            .iter()
            .any(|e| e.facts_name().eq_ignore_ascii_case(&given))
        {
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
    /// C144: `hold` is every name a keyring entry for the account may now be under —
    /// the name just saved and the old names not yet cleared — added to
    /// the entry in this same write, so no stop between two writes leaves
    /// a name the index does not reach.
    pub fn record_login(
        &mut self,
        username: &str,
        uuid: &str,
        persisted: bool,
        at: i64,
        hold: &[String],
    ) -> Result<()> {
        // C201: the file the account has, read before the entry moves.
        let file = self.facts_for(uuid, username);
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
            e.hold(hold);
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
                e.hold(hold);
                e.keep_facts(file);
            }
            None => {
                let mut e = AccountEntry {
                    username: username.to_string(),
                    last_login: at,
                    persisted,
                    uuid: Some(uuid.to_string()),
                    keyring_names: Vec::new(),
                    facts_file: None,
                };
                e.hold(hold);
                e.keep_facts(file);
                self.entries.push(e);
            }
        }
        self.save()
    }

    /// C144 — the index knows a name before the keyring does: `username`,
    /// about to hold a credential for the account, joins the held names of
    /// the account's entry (found by `uuid`, else by `username`, else by
    /// `old_name`, the name a rename leaves) in one write, made before the
    /// save; an account the index does not list yet gets a not-persisted
    /// entry holding it. A name already in the entry's reach needs no
    /// write. A failed write is the caller's cue not to save.
    pub fn hold_keyring_name(
        &mut self,
        uuid: Option<&str>,
        username: &str,
        old_name: Option<&str>,
        at: i64,
    ) -> Result<()> {
        let name = [username.to_string()];
        // C201: a new entry for a known uuid takes the file it would have
        let file = uuid.map(|uuid| self.facts_for(uuid, username));
        let found = self.position(uuid, username).or_else(|| {
            old_name.and_then(|old| self.entries.iter().position(|e| e.username == old))
        });
        match found {
            Some(i) => {
                let e = &mut self.entries[i];
                if e.keyring_reach().iter().any(|n| n == username) {
                    return Ok(());
                }
                e.hold(&name);
            }
            None => {
                let mut e = AccountEntry {
                    username: username.to_string(),
                    last_login: at,
                    persisted: false,
                    uuid: uuid.map(str::to_string),
                    keyring_names: Vec::new(),
                    facts_file: None,
                };
                e.hold(&name);
                if let Some(file) = file {
                    e.keep_facts(file);
                }
                self.entries.push(e);
            }
        }
        self.save()
    }

    /// Refresh-path bookkeeping (last login / keyring state) for an entry a
    /// completed login already created. Never invents a uuid. `hold` as
    /// [`Self::record_login`] takes it, in the same write.
    pub fn upsert(
        &mut self,
        username: &str,
        persisted: bool,
        at: i64,
        hold: &[String],
    ) -> Result<()> {
        match self.entries.iter_mut().find(|e| e.username == username) {
            Some(e) => {
                e.last_login = at;
                e.persisted = persisted;
                e.hold(hold);
            }
            None => {
                let mut e = AccountEntry {
                    username: username.to_string(),
                    last_login: at,
                    persisted,
                    uuid: None,
                    keyring_names: Vec::new(),
                    facts_file: None,
                };
                e.hold(hold);
                self.entries.push(e);
            }
        }
        self.save()
    }

    /// Logout or a dead grant: the keyring no longer holds this account.
    pub fn set_persisted(&mut self, username: &str, persisted: bool) -> Result<()> {
        if let Some(e) = self.entries.iter_mut().find(|e| e.username == username) {
            e.persisted = persisted;
            self.save()?;
        }
        Ok(())
    }

    /// C144 — what a pass of keyring clears did, for the account's entry
    /// found by [`Self::find`], in one write: each name whose clear
    /// failed is held (it may still hold a credential), each whose clear
    /// succeeded is released, and `persisted`, when given, is set. A name
    /// never leaves on a failed clear. No entry, nothing to write.
    pub fn settle_keyring_names(
        &mut self,
        uuid: Option<&str>,
        username: &str,
        failed: &[String],
        cleared: &[String],
        persisted: Option<bool>,
    ) -> Result<()> {
        let Some(i) = self.position(uuid, username) else {
            return Ok(());
        };
        let e = &mut self.entries[i];
        let before = e.clone();
        e.hold(failed);
        e.keyring_names.retain(|name| !cleared.contains(name));
        if let Some(persisted) = persisted {
            e.persisted = persisted;
        }
        if *e != before {
            self.save()?;
        }
        Ok(())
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
    /// prefix. Only when no entry matches so does it try the names
    /// entries hold for their keyrings, and a held name matches only
    /// whole (case-insensitive), never without its discriminator (the
    /// retry a failed logout prints names the session in full,
    /// which a rename the index could not record left only as a held
    /// name; a current username always wins over another entry's held
    /// name). A selector two entries match is ambiguous. No selector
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
                let mut hits: Vec<&AccountEntry> = self
                    .entries
                    .iter()
                    .filter(|e| account_matches(sel, &e.username, e.uuid.as_deref()))
                    .collect();
                if hits.is_empty() {
                    let sel = sel.to_lowercase();
                    hits = self
                        .entries
                        .iter()
                        .filter(|e| {
                            e.keyring_names
                                .iter()
                                .any(|held| held.to_lowercase() == sel)
                        })
                        .collect();
                }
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
