//! `acq diagnose`: one document for a bug report, composed of the
//! documents the verbs already produce (C12, two surfaces: nothing here
//! opens a third door) and redacted by one function,
//! [`Redactor::redact`].
//!
//! The sections, each its own verb's document: the build (`acq version
//! --json`'s document and the platform), the daemon (`daemon status`'s,
//! through the observe door: never a spawn, C10), the store (`store
//! status`'s counts for every account the index knows, opened read-only:
//! a diagnosis migrates nothing, C124's door), the rails (the daemon's
//! report when this client's daemon runs, else the world's files: the
//! rails' and the closures', C243), and the tails of the send journal and
//! the daemon log. A section that could not
//! be read says why in its place (C146), and the document is total: a
//! diagnosis that fails is no diagnosis, so building one never fails.
//!
//! What it never prints (`SECURITY.md`): a refresh or access token. The
//! journal holds none by construction (`rails.rs`), and neither does the
//! log: every token the daemon holds is its `auth::Secret`, whose text no
//! log line can format, and the log has one writer. The token redaction here
//! is a belt over both, never the one line; it also takes out what a public
//! issue should not carry: the account names and uuids, the store root,
//! this world's log directory and the home directory. Each is replaced by
//! a placeholder that tells instances apart (`<account 1>`, `<account 2>`,
//! `<token 1>`), so a reader can still see that two sends were one
//! account's. Character, league and tab names are kept: they are what a
//! fault is usually about.
//!
//! The accounts are those the index lists and those a person had it
//! forget; those of the account files that stand in the world, each by
//! the ids and the names its profiles record and by the file's name, so
//! an index that is gone or damaged hides no less than a whole one;
//! those the running daemon has a session for; and those the journal's
//! routes, the rails' marks and the closures' routes are keyed by.
//!
//! What it cannot know, and so leaves in the log's tail: a name no
//! profile was read under (a token refresh brought it, and the account
//! was renamed again before a login); and, where an account's facts file
//! is gone or does not open, what neither the index nor the daemon
//! says: its earlier names, its id where it has no intent file, and a
//! name whose file name spells it otherwise (a letter outside ASCII).

use std::collections::BTreeMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use acquisition_protocol::protocol::{Request, Response};
use acquisition_protocol::status::{Closure, ClosureKind, RailsStatus};
use acquisition_store::closures::{Closures, Kind as ClosureOnDisk, bounded};
use acquisition_store::index::{AccountFile, username_of_stem};
use acquisition_store::world::{RailsState, World};
use acquisition_store::{Status, Store};
use serde::Serialize;
use serde_json::{Value, json};

use crate::daemon::DaemonReport;
use crate::frontend::{Frontend, JournalKnob};
use crate::jobs::owner_of;

/// How many lines of each file's end the document carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tails {
    pub journal: usize,
    pub log: usize,
}

impl Tails {
    /// The defaults: a refresh's worth of sends, and the log lines around
    /// them.
    pub const DEFAULT: Tails = Tails {
        journal: 50,
        log: 100,
    };

    /// Both tails at `n` lines (`--lines N`).
    pub fn both(n: usize) -> Tails {
        Tails { journal: n, log: n }
    }
}

/// The end of one file: its last lines, and whether earlier ones were
/// left out.
#[derive(Clone, Debug, Serialize)]
pub struct Tail<T> {
    pub path: PathBuf,
    /// Whose file it is: `daemon`, the running daemon's report; `world`,
    /// the world's default; `override`, the journal `ACQ_JOURNAL` names
    /// in this frontend's environment.
    pub from: &'static str,
    pub lines: Vec<T>,
    pub earlier_left_out: bool,
}

/// One line of the journal's tail: a send's JSON line as written, or why
/// a line is not one (a line torn by a daemon that died mid-write). A
/// line that is not JSON is reported, never pasted.
#[derive(Clone, Debug, Serialize)]
#[serde(untagged)]
pub enum JournalLine {
    Send(Value),
    Unread { unread: String },
}

/// The rails as one look found them.
#[derive(Clone, Debug)]
pub enum Rails {
    /// This client's daemon runs: its report (`daemon status`'s rails).
    Daemon(RailsStatus),
    /// No daemon of this client's runs: what the last one left on disk,
    /// each file read or why not.
    Disk {
        path: PathBuf,
        /// The world's rails file at `path`, `None` when there is none
        /// (nothing held).
        state: Result<Option<RailsState>, String>,
        /// The closures the world keeps (C243), as a daemon started now
        /// would hold them; empty where none stands.
        closures: Result<Vec<Closure>, String>,
    },
}

/// One account's store counts, or why they were not read.
#[derive(Clone, Debug)]
pub struct StoreRow {
    pub username: String,
    pub status: Result<Status, String>,
}

/// The diagnosis, unredacted: each section a verb's document or why it
/// was not read. Printed only through [`Diagnosis::document`] (JSON) or
/// [`Diagnosis::redact_text`] (a frontend's text), both redacted.
pub struct Diagnosis {
    /// `acq version --json`'s document with the platform beside it.
    pub version: Value,
    pub daemon: Result<DaemonReport, String>,
    pub store: Result<Vec<StoreRow>, String>,
    pub rails: Result<Rails, String>,
    pub journal: Result<Tail<JournalLine>, String>,
    pub log: Result<Tail<String>, String>,
    redactor: Redactor,
}

/// How many replacements of each kind a printed document carries.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Redactions {
    /// Account names and uuids.
    pub accounts: usize,
    /// The store root, this world's log directory and the home directory.
    pub paths: usize,
    /// Token-shaped strings.
    pub tokens: usize,
}

/// `acq version --json`'s document: what this build is, and the sibling
/// `acqd` a job command would start, as found on disk (C84: the
/// candidate, not the daemon running).
pub fn version_document() -> Value {
    let sibling = acquisition_client::artifact::sibling();
    let mut report = json!({
        "version": acquisition_protocol::VERSION,
        "contract": acquisition_protocol::CONTRACT_REVISION,
        "provider": acquisition_protocol::provider::wanted(),
        "acqd": sibling.as_ref().ok().map(|s| json!({
            "path": s.identity.path,
            "len": s.identity.len,
            "mtime_ns": s.identity.mtime_ns,
        })),
    });
    if let Err(e) = &sibling {
        report["acqd_absent"] = json!(e.to_string());
    }
    report
}

impl Frontend {
    /// Everything a bug report needs, in one look that never spawns or
    /// replaces a daemon (C10) and never writes the store (C124's
    /// read-only door). Never fails: a section that could not be read
    /// carries why.
    pub async fn diagnose(&self, tails: Tails) -> Diagnosis {
        let mut version = version_document();
        version["platform"] = json!(format!(
            "{} {}",
            std::env::consts::OS,
            std::env::consts::ARCH
        ));

        // A peer that answers `hello` and then never its status must not
        // hold the rest of the diagnosis: the client bounds the request,
        // and the section says where the rest was read from.
        let daemon = self
            .daemon()
            .await
            .map_err(|fault| format!("{fault}; the sections below are read from disk"));
        let world = World::observe_at(&self.root);

        // one read: the accounts listed and those forgotten (C237)
        let index = self.index().map_err(|f| f.to_string());
        let known = index
            .as_ref()
            .map(|index| self.accounts_of(index))
            .map_err(Clone::clone);
        let store = known.as_ref().map_err(Clone::clone).map(|known| {
            known
                .accounts
                .iter()
                .map(|row| StoreRow {
                    status: Store::open_read_only(&row.store)
                        .and_then(|store| store.status())
                        .map_err(|e| format!("{e:#}")),
                    username: row.username.clone(),
                })
                .collect()
        });

        // The running daemon reports its own rails, journal and log
        // (never recomputed from this shell's environment, which may
        // differ); with none, the world's own files.
        let running = match &daemon {
            Ok(DaemonReport::Running { status, .. }) => match status.as_ref() {
                Response::DaemonStatus { rails, log, .. } => Some((rails.clone(), log.clone())),
                _ => None,
            },
            _ => None,
        };
        let no_world = |e: &acquisition_store::world::WorldError| {
            format!("no world to read at {}: {}", e.intended.display(), e.io)
        };
        // The journal the running daemon was configured with, by its
        // path alone (C152), written or not: a needle below whatever the
        // shell's own knob says.
        let reported_journal = running
            .as_ref()
            .and_then(|(rails, _)| rails.journal_path.as_ref())
            .map(PathBuf::from);
        let (rails, journal_path, log_path) = match running {
            Some((rails, log)) => (
                Ok(Rails::Daemon(rails.clone())),
                match (&rails.journal_path, &rails.journal) {
                    (None, _) | (_, None) => Err(
                        "the daemon running keeps no journal: it was started with ACQ_JOURNAL=0"
                            .to_string(),
                    ),
                    // A journal the daemon could not open is reported in
                    // its words, never opened; the path is the field's,
                    // not the words'.
                    (Some(path), Some(words)) if words.starts_with(JOURNAL_NOT_WRITTEN) => {
                        Err(format!("the daemon running reports {path}: {words}"))
                    }
                    (Some(path), Some(_)) => Ok((PathBuf::from(path), "daemon")),
                },
                log.map(|path| (PathBuf::from(path), "daemon"))
                    .ok_or_else(|| "the daemon running reports no log file".to_string()),
            ),
            None => match &world {
                Ok(world) => (
                    Ok(Rails::Disk {
                        path: world.rails_state_path(self.provider),
                        state: rails_on_disk(&world.rails_state_path(self.provider)),
                        closures: closures_on_disk(&world.closures_path(self.provider)),
                    }),
                    // The journal a daemon started from this frontend's
                    // environment writes: the world's default, the
                    // override, or none.
                    match &self.journal {
                        JournalKnob::Default => Ok((world.journal_path(self.provider), "world")),
                        JournalKnob::At(path) => Ok((path.clone(), "override")),
                        JournalKnob::Off => Err(
                            "this shell sets ACQ_JOURNAL=0, so journals are off here: a daemon started from it writes none, and none is read"
                                .to_string(),
                        ),
                    },
                    Ok((world.log_path(self.provider), "world")),
                ),
                Err(e) => (Err(no_world(e)), Err(no_world(e)), Err(no_world(e))),
            },
        };
        // The files the document prints as diagnostic locations, and the
        // journal the daemon reports, kept for the path needles below.
        let printed: Vec<(PathBuf, &str)> = [
            log_path
                .as_ref()
                .ok()
                .map(|(path, _)| (path.clone(), "<logs>")),
            journal_path
                .as_ref()
                .ok()
                .map(|(path, _)| (path.clone(), "<journal>")),
            reported_journal.map(|path| (path, "<journal>")),
        ]
        .into_iter()
        .flatten()
        .collect();
        let journal = journal_path.and_then(|(path, from)| {
            let (lines, earlier_left_out) = tail(&path, tails.journal)?;
            let lines = lines
                .iter()
                .enumerate()
                .map(|(at, line)| match serde_json::from_str::<Value>(line) {
                    Ok(send) => JournalLine::Send(send),
                    Err(e) => JournalLine::Unread {
                        unread: format!(
                            "line {} of this tail is not JSON ({e}), so it is left out: a daemon that stopped mid-write leaves its last line torn",
                            at + 1
                        ),
                    },
                })
                .collect();
            Ok(Tail {
                path,
                from,
                lines,
                earlier_left_out,
            })
        });
        let log = log_path.and_then(|(path, from)| {
            let (lines, earlier_left_out) = tail(&path, tails.log)?;
            Ok(Tail {
                path,
                from,
                lines,
                earlier_left_out,
            })
        });

        // Every account the document can carry: each index row, listed or
        // forgotten (C237), an account of its own whatever name it shares
        // (C210); then what no row holds, from each place that can name
        // it: the account files that stand in the world, the running
        // daemon's sessions, and the ids the journal's routes, the rails'
        // marks and the closures are keyed by (C211; a name in a journal
        // line an earlier build wrote).
        let listed = known.iter().flat_map(|known| &known.accounts);
        let listed = listed.map(|row| (&*row.username, row.uuid.as_deref(), row.store.clone()));
        let forgotten = index.iter().flat_map(|index| index.forgotten());
        let forgotten = forgotten.map(|(name, id, file)| (name, Some(id), self.dir().join(file)));
        let mut met = Met::default();
        let mut claimed = Vec::new();
        for (name, id, facts) in listed.chain(forgotten) {
            match name.is_empty() {
                true => id.into_iter().for_each(|id| met.key(id)),
                false => met.row(name, id, &facts),
            }
            claimed.push(facts);
        }
        let mut intents = Vec::new();
        for file in acquisition_store::index::account_files(&self.dir()) {
            match file {
                AccountFile::Facts(facts) if !claimed.contains(&facts) => met.file(&facts),
                AccountFile::Facts(_) => {}
                AccountFile::Intent { id } => intents.push(id),
            }
        }
        if matches!(&rails, Ok(Rails::Daemon(_))) {
            for (name, id) in self.sessions().await {
                met.account(Some(&id), vec![name], None);
            }
        }
        // An id alone, so after each place that says whose it is.
        intents.iter().for_each(|id| met.key(id));
        for line in journal.iter().flat_map(|tail| &tail.lines) {
            if let JournalLine::Send(send) = line
                && let Some(owner) = send["route"].as_str().and_then(owner_of)
            {
                met.key(owner);
            }
        }
        let closures = match &rails {
            Ok(Rails::Daemon(status)) => {
                marked(status).for_each(|id| met.key(id));
                status.closures.as_slice()
            }
            Ok(Rails::Disk {
                state, closures, ..
            }) => {
                let marks = state
                    .iter()
                    .flatten()
                    .map(|held| &held.refresh_failed_by_id);
                let mut ids: Vec<&String> = marks.flat_map(|marks| marks.keys()).collect();
                ids.sort();
                ids.into_iter().for_each(|id| met.key(id));
                closures.as_deref().unwrap_or_default()
            }
            Err(_) => &[],
        };
        let routes = closures.iter().flat_map(|closure| &closure.routes);
        routes
            .filter_map(|route| owner_of(route))
            .for_each(|id| met.key(id));

        // Absolute paths alone: a relative root (`ACQ_STORE_DIR=store`)
        // would take the word wherever it stands.
        let mut paths = vec![(self.root.clone(), "<store>")];
        if let Ok(world) = &world {
            paths.push((world.root().to_path_buf(), "<store>"));
            if let Some(dir) = world.log_dir(self.provider).parent() {
                paths.push((dir.to_path_buf(), "<logs>"));
            }
        }
        // Every location printed, by its directory: the running daemon's
        // log and journal may sit under another base than this shell's,
        // written or not (C152). A directory named for the provider is a
        // world's log directory, and its parent is the needle.
        for (file, placeholder) in printed {
            let Some(dir) = file.parent() else { continue };
            let dir = match dir.file_name() {
                Some(name) if name == self.provider => dir.parent().unwrap_or(dir),
                _ => dir,
            };
            paths.push((dir.to_path_buf(), placeholder));
        }
        // This shell's own journal knob too: the log spans lifetimes and may
        // name a journal the running daemon does not report.
        if let JournalKnob::At(path) = &self.journal
            && let Some(dir) = path.parent()
        {
            paths.push((dir.to_path_buf(), "<journal>"));
        }
        if let Some(home) = std::env::home_dir() {
            paths.push((home, "~"));
        }

        Diagnosis {
            version,
            daemon,
            store,
            rails,
            journal,
            log,
            redactor: Redactor::new(&met.0, &paths),
        }
    }

    /// The accounts the running daemon has a session for, each its name
    /// and its id, and the one its last login registered: what an index
    /// that is damaged, or was never written, does not say. None where it
    /// does not answer, which the client bounds.
    async fn sessions(&self) -> Vec<(String, String)> {
        let Ok(Some(mut client)) = self.observe().await else {
            return Vec::new();
        };
        match client.request(&Request::AuthStatus {}).await {
            Ok(Response::Auth {
                accounts,
                login_ok,
                login_uuid,
                ..
            }) => accounts
                .into_iter()
                .map(|session| (session.username, session.uuid))
                .chain(login_ok.zip(login_uuid))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// What the document carries under a rails field this build does not know.
const UNKNOWN_FIELD: &str =
    "kept for the build that wrote it, and left out here: this build does not know what it holds";

/// How the daemon's rails report a journal it could not open (`rails.rs`,
/// the status's `journal`): its words, which name no path (C152).
const JOURNAL_NOT_WRITTEN: &str = "NOT WRITTEN";

/// The world's rails file as the store's one format reads it (C1: the
/// daemon's own reader); none is nothing held.
fn rails_on_disk(path: &Path) -> Result<Option<RailsState>, String> {
    RailsState::read(path).map_err(|unread| {
        format!(
            "{unread}; a daemon refuses to start over it: {}",
            unread.remedy()
        )
    })
}

/// The world's closures as the store's one format reads them (C243), each
/// end held to the bound a daemon started now would hold it to, in the
/// wire's type, so a frontend says them as it says a running daemon's.
fn closures_on_disk(path: &Path) -> Result<Vec<Closure>, String> {
    let file = Closures::read(path).map_err(|unread| {
        format!("{unread}; a daemon that starts reads it as holding none, and sends")
    })?;
    let now = acquisition_store::now();
    let held = file.unwrap_or_default().closures.into_iter();
    Ok(held
        .map(|closure| {
            let (until, secs) = bounded(closure.until, closure.secs, now);
            Closure {
                kind: match closure.kind {
                    ClosureOnDisk::Block => ClosureKind::Block,
                    ClosureOnDisk::Limited => ClosureKind::Limited,
                    ClosureOnDisk::Run => ClosureKind::Run,
                },
                routes: closure.routes,
                since: closure.since,
                secs,
                until,
                trial_out: false,
            }
        })
        .collect())
}

/// The ids a running daemon's report says a mark for: its words are
/// `<id>: <cause>`, joined by `; ` (`rails.rs`, the status's
/// `refresh_failed`). An id holds no space, so no part of a cause is
/// taken for one.
fn marked(status: &RailsStatus) -> impl Iterator<Item = &str> {
    let words = status.refresh_failed.iter().flat_map(|all| all.split("; "));
    words
        .filter_map(|mark| mark.split_once(": "))
        .map(|(id, _)| id)
        .filter(|id| !id.contains(char::is_whitespace))
}

/// The accounts met so far, each once, in the order their placeholders
/// number them.
#[derive(Default)]
struct Met(Vec<Named>);

impl Met {
    /// An index row's account. Its facts file, the one its entry names,
    /// which a rename left under an older name (C201), gives the names it
    /// had before, and its id where the row has none.
    fn row(&mut self, name: &str, id: Option<&str>, facts: &Path) {
        let (ids, earlier) = recorded(facts);
        self.0.push(Named {
            name: name.to_string(),
            id: id.map(str::to_string).or_else(|| ids.first().cloned()),
            file: stem_of(facts),
            earlier,
        });
        ids.iter().for_each(|id| self.key(id));
    }

    /// The account of a facts file no index row names.
    fn file(&mut self, facts: &Path) {
        let (ids, names) = recorded(facts);
        self.account(ids.first().map(String::as_str), names, stem_of(facts));
        ids.iter().for_each(|id| self.key(id));
    }

    /// An account by its id and its names, the present one last: joined to
    /// the one met under that id, or under one of those names with no id.
    fn account(&mut self, id: Option<&str>, mut names: Vec<String>, file: Option<String>) {
        let id = id.filter(|id| !id.is_empty());
        let same = |known: &Named| match (id, known.id.as_deref()) {
            (Some(id), Some(of)) => id == of,
            _ => names.contains(&known.name),
        };
        if let Some(known) = self.0.iter_mut().find(|known| same(known)) {
            known.id = known.id.take().or(id.map(str::to_string));
            known.earlier.extend(names.into_iter().chain(file));
            return;
        }
        let Some(name) = names.pop() else { return };
        self.0.push(Named {
            name,
            id: id.map(str::to_string),
            file,
            earlier: names,
        });
    }

    /// An account known by one key alone, an id or a name.
    fn key(&mut self, key: &str) {
        let held = |known: &Named| {
            known.name == key
                || known.id.as_deref() == Some(key)
                || known.earlier.iter().any(|earlier| earlier == key)
        };
        if !key.is_empty() && !self.0.iter().any(held) {
            self.0.push(Named {
                name: key.to_string(),
                ..Named::default()
            });
        }
    }
}

fn stem_of(facts: &Path) -> Option<String> {
    facts.file_stem().map(|s| s.to_string_lossy().into_owned())
}

/// The ids and the names of the account whose facts file is `facts`, the
/// names earliest first: the one its file's name reads as, then those its
/// profiles record. The first alone where the file is gone, or another
/// build's format: a diagnosis reads what it can and migrates nothing
/// (C124, a read never migrates).
fn recorded(facts: &Path) -> (Vec<String>, Vec<String>) {
    let mut names: Vec<String> = stem_of(facts)
        .map(|stem| username_of_stem(&stem))
        .into_iter()
        .collect();
    let Ok(store) = Store::open_read_only(facts) else {
        return (Vec::new(), names);
    };
    names.extend(store.profile_names().unwrap_or_default());
    (store.account_uuids().unwrap_or_default(), names)
}

/// The last `n` lines of the file at `path`, read from its end so a
/// journal `ACQ_JOURNAL` keeps unbounded costs no more than its tail, and
/// whether earlier lines were left out.
fn tail(path: &Path, n: usize) -> Result<(Vec<String>, bool), String> {
    let mut file = std::fs::File::open(path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            format!("no file at {} yet: nothing has written it", path.display())
        } else {
            format!("{} could not be read: {e}", path.display())
        }
    })?;
    let read = |e: std::io::Error| format!("{} could not be read: {e}", path.display());
    let len = file.metadata().map_err(read)?.len();
    const CHUNK: u64 = 64 * 1024;
    let mut start = len;
    let mut bytes: Vec<u8> = Vec::new();
    // Back a chunk at a time until the bytes hold more than `n` line
    // ends (the extra one starts the first line kept) or the file's start.
    while start > 0 && bytes.iter().filter(|b| **b == b'\n').count() <= n {
        let from = start.saturating_sub(CHUNK);
        let mut chunk = vec![0; (start - from) as usize];
        file.seek(SeekFrom::Start(from)).map_err(read)?;
        file.read_exact(&mut chunk).map_err(read)?;
        chunk.extend_from_slice(&bytes);
        bytes = chunk;
        start = from;
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut lines: Vec<&str> = text.lines().collect();
    // A partial first line, when the read began mid-file, is not a line.
    let mut earlier_left_out = start > 0;
    if start > 0 && !lines.is_empty() {
        lines.remove(0);
    }
    if lines.len() > n {
        lines.drain(..lines.len() - n);
        earlier_left_out = true;
    }
    Ok((
        lines.into_iter().map(str::to_string).collect(),
        earlier_left_out,
    ))
}

impl Diagnosis {
    /// The whole document as JSON, every string and key redacted, with
    /// the count of what was replaced.
    pub fn document(&self) -> Value {
        let section = |read: Result<Value, &String>| match read {
            Ok(value) => value,
            Err(why) => json!({ "unread": why }),
        };
        let store = self.store.as_ref().map(|rows| {
            json!(
                rows.iter()
                    .map(|row| match &row.status {
                        Ok(status) => json!({ "account": row.username, "status": status }),
                        Err(why) => json!({ "account": row.username, "unread": why }),
                    })
                    .collect::<Vec<_>>()
            )
        });
        let rails = self.rails.as_ref().map(|rails| match rails {
            Rails::Daemon(status) => {
                let mut doc = json!(status);
                doc["from"] = json!("daemon");
                doc
            }
            Rails::Disk {
                path,
                state,
                closures,
            } => {
                let mut doc = json!({
                    "from": "disk",
                    "path": path,
                    "closures": section(closures.as_ref().map(|held| json!(held))),
                });
                match state {
                    Ok(state) => {
                        doc["state"] = json!(state);
                        // Said by its name alone, as the text does: what is
                        // under a field this build does not know may name an
                        // account where nothing here can tell.
                        for field in state.iter().flat_map(|state| state.unknown.keys()) {
                            doc["state"][field] = json!(UNKNOWN_FIELD);
                        }
                    }
                    Err(why) => doc["unread"] = json!(why),
                }
                doc
            }
        });
        let mut document = json!({
            "version": self.version,
            "daemon": section(self.daemon.as_ref().map(DaemonReport::document)),
            "store": section(store),
            "rails": section(rails),
            "journal": section(self.journal.as_ref().map(|t| json!(t))),
            "log": section(self.log.as_ref().map(|t| json!(t))),
        });
        let mut redactor = self.redactor.clone();
        redactor.redact_value(&mut document);
        document["redactions"] = json!(redactor.made);
        document
    }

    /// A frontend's text of this diagnosis, redacted whole, and the count
    /// of what was replaced in it.
    pub fn redact_text(&self, text: &str) -> (String, Redactions) {
        let mut redactor = self.redactor.clone();
        let text = redactor.redact(text);
        (text, redactor.made)
    }
}

/// The names a token is carried under: the OAuth exchange's query and
/// form fields, the headers, the game's session cookie. A token is the
/// value after one of them, wherever it stands: the name bare or quoted,
/// optional whitespace within the line, `=` or `:`, optional whitespace,
/// then the value, to its closing quote when quoted, else to the next
/// delimiter
/// (`refresh_token=…`, `refresh_token="…"`, `{"code": "…"}`). The same
/// list is the JSON keys whose string value is a token whatever it looks
/// like. Digits under `code` after `:`, unquoted, are no token (a GGG
/// error's `"code": 2`),
/// nor a scheme word before its token (`Authorization: Bearer …`), nor a
/// challenge's parameter (`is_parameter`).
const TOKEN_KEYS: [&str; 10] = [
    "access_token",
    "refresh_token",
    "code",
    "code_verifier",
    "client_secret",
    "poesessid",
    "authorization",
    "cookie",
    "set-cookie",
    "x-access-token",
];

/// The scheme a token follows after whitespace within the line
/// (`Bearer <token>`).
const TOKEN_SCHEME: &str = "bearer";

/// Where `rest` holds a token, when it starts one at a word's start: the
/// length of what is kept before it (the name and separator, or the
/// scheme) and of the token itself.
fn token_at(rest: &str) -> Option<(usize, usize)> {
    let starts = |text: &str, word: &str| {
        text.get(..word.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(word))
    };
    // Whitespace within a line, tabs included: a line end is never crossed.
    let spaces = |text: &str| {
        text.len()
            - text
                .trim_start_matches(|c: char| c.is_whitespace() && c != '\n' && c != '\r')
                .len()
    };
    if starts(rest, TOKEN_SCHEME) {
        let gap = spaces(&rest[TOKEN_SCHEME.len()..]);
        if gap > 0 {
            let head = TOKEN_SCHEME.len() + gap;
            let value = unquoted_len(&rest[head..]);
            let next = rest[head + value..].chars().next();
            return is_token(&rest[head..head + value], next, false).then_some((head, value));
        }
    }
    let quote = rest.chars().next().filter(|c| matches!(c, '"' | '\''));
    let body = &rest[quote.map_or(0, char::len_utf8)..];
    let key = TOKEN_KEYS.iter().find(|key| {
        starts(body, key)
            && match quote {
                Some(q) => body[key.len()..].starts_with(q),
                None => !body[key.len()..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-'),
            }
    })?;
    let mut head = rest.len() - body.len() + key.len() + quote.map_or(0, char::len_utf8);
    head += spaces(&rest[head..]);
    let colon = rest[head..].starts_with(':');
    if !colon && !rest[head..].starts_with('=') {
        return None;
    }
    head += 1;
    head += spaces(&rest[head..]);
    let (value, quoted) = match rest[head..].chars().next() {
        Some(q @ ('"' | '\'')) => {
            head += 1;
            (rest[head..].find(q).unwrap_or(rest.len() - head), true)
        }
        _ => (unquoted_len(&rest[head..]), false),
    };
    let next = rest[head + value..].chars().next();
    // Digits alone stand only as an error body's code, under `code`,
    // after `:` and unquoted: `"code": 2` (`refresh_token="123456"` and
    // `refresh_token: 123456` are tokens).
    let number_kept = *key == "code" && colon && !quoted;
    is_token(&rest[head..head + value], next, number_kept).then_some((head, value))
}

/// An unquoted value's length: to the first delimiter.
fn unquoted_len(text: &str) -> usize {
    text.chars()
        .take_while(|c| !ends_token(*c))
        .map(char::len_utf8)
        .sum()
}

/// Whether a value after a mark is a token: not empty, not digits alone
/// where `digits_kept` (a JSON number's shape), not a scheme word, not a
/// challenge's parameter.
fn is_token(value: &str, next: Option<char>, digits_kept: bool) -> bool {
    !value.is_empty()
        && !(digits_kept && value.chars().all(|c| c.is_ascii_digit()))
        && !value.eq_ignore_ascii_case(TOKEN_SCHEME)
        && !is_parameter(value, next)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Account,
    Path,
}

/// One string to replace wherever it stands.
#[derive(Clone, Debug)]
struct Needle {
    text: String,
    placeholder: String,
    kind: Kind,
}

/// One account the redaction takes out.
#[derive(Clone, Debug, Default)]
pub struct Named {
    /// The name it has now.
    pub name: String,
    pub id: Option<String>,
    /// Its facts file's stem, where the index names the file.
    pub file: Option<String>,
    /// The names it had before, where its facts file records them.
    pub earlier: Vec<String>,
}

/// The one redaction: its needles, the tokens met so far and the count of
/// what it replaced.
#[derive(Clone, Debug)]
pub struct Redactor {
    needles: Vec<Needle>,
    tokens: BTreeMap<String, usize>,
    made: Redactions,
}

impl Redactor {
    /// Over `accounts` (in the order the placeholders number them) and
    /// `paths` (each with its placeholder). An account is matched as its
    /// name, the name as a file name spells it, its facts file's stem
    /// where the index names one (a rename leaves it under an older name,
    /// C201), the name without its `#discriminator` (three characters or
    /// more), each earlier name in the same spellings, and its uuid, each
    /// a whole word. A path is matched wherever it stands. The longest
    /// needle is tried first, so a path under another goes to the nearer
    /// placeholder.
    pub fn new(accounts: &[Named], paths: &[(PathBuf, &str)]) -> Redactor {
        let mut needles = Vec::new();
        // The spellings of a name: whole, as a file name (an account met
        // only in the journal or the rails has no entry, and its file is
        // still the one its name gives), and bare.
        let spellings = |name: &str| {
            let bare = name.split_once('#').map(|(bare, _)| bare.to_string());
            [
                Some(name.to_string()),
                Some(acquisition_store::index::facts_stem_of(name)),
                bare.filter(|b| b.chars().count() >= 3),
            ]
            .into_iter()
            .flatten()
        };
        let mut push = |at: usize, text: String, what: &str| {
            needles.push(Needle {
                text,
                placeholder: format!("<account {}{what}>", at + 1),
                kind: Kind::Account,
            });
        };
        for (at, account) in accounts.iter().enumerate() {
            for text in spellings(&account.name).chain(account.file.clone()) {
                push(at, text, "");
            }
            if let Some(id) = &account.id {
                push(at, id.clone(), " uuid");
            }
        }
        // After every account's own: the first pushed of equal texts is
        // the one kept.
        for (at, account) in accounts.iter().enumerate() {
            for text in account.earlier.iter().flat_map(|name| spellings(name)) {
                push(at, text, "");
            }
        }
        for (path, placeholder) in paths.iter().filter(|(p, _)| p.is_absolute()) {
            let mut spellings = vec![path.clone()];
            if let Ok(canonical) = path.canonicalize() {
                spellings.push(canonical);
            }
            for spelling in spellings {
                let text = spelling.display().to_string();
                // A root is never a placeholder's worth: `/` alone would
                // take every separator.
                if text.len() < 2 {
                    continue;
                }
                // A Windows path inside a JSON string in a log line.
                if text.contains('\\') {
                    needles.push(Needle {
                        text: text.replace('\\', r"\\"),
                        placeholder: placeholder.to_string(),
                        kind: Kind::Path,
                    });
                }
                needles.push(Needle {
                    text,
                    placeholder: placeholder.to_string(),
                    kind: Kind::Path,
                });
            }
        }
        // An empty needle matches everywhere and advances nowhere: the
        // scan would never end (an index entry's empty uuid makes one).
        // None is built.
        needles.retain(|n| !n.text.is_empty());
        // The longest first; equal texts side by side, the first pushed
        // kept, so a dedup leaves each text once.
        needles.sort_by(|a, b| {
            b.text
                .len()
                .cmp(&a.text.len())
                .then_with(|| a.text.cmp(&b.text))
        });
        needles.dedup_by(|later, kept| later.text == kept.text);
        Redactor {
            needles,
            tokens: BTreeMap::new(),
            made: Redactions::default(),
        }
    }

    /// The redaction: `text` with every account name and uuid, every path
    /// this redactor holds and every token-shaped string replaced by its
    /// placeholder, in one pass from the left, so a placeholder is never
    /// matched again.
    pub fn redact(&mut self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        'scan: while at < text.len() {
            let rest = &text[at..];
            let starts_word = word_edge(text[..at].chars().next_back());
            for needle in &self.needles {
                if !rest.starts_with(&needle.text) {
                    continue;
                }
                if needle.kind == Kind::Account
                    && !(starts_word && word_edge(rest[needle.text.len()..].chars().next()))
                {
                    continue;
                }
                out.push_str(&needle.placeholder);
                match needle.kind {
                    Kind::Account => self.made.accounts += 1,
                    Kind::Path => self.made.paths += 1,
                }
                at += needle.text.len();
                continue 'scan;
            }
            if starts_word && let Some((head, value)) = token_at(rest) {
                out.push_str(&rest[..head]);
                let token = &rest[head..head + value];
                out.push_str(&self.token(token));
                at += head + value;
                continue 'scan;
            }
            let Some(c) = rest.chars().next() else { break };
            out.push(c);
            at += c.len_utf8();
        }
        out
    }

    /// The placeholder for one token, numbered by first appearance.
    fn token(&mut self, token: &str) -> String {
        self.made.tokens += 1;
        let next = self.tokens.len() + 1;
        let n = *self.tokens.entry(token.to_string()).or_insert(next);
        format!("<token {n}>")
    }

    /// [`Redactor::redact`] over every string and key of a JSON value; a
    /// string under a token's key is a token whatever it looks like.
    pub fn redact_value(&mut self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.redact(text),
            Value::Array(items) => items.iter_mut().for_each(|v| self.redact_value(v)),
            Value::Object(map) => {
                let entries = std::mem::take(map);
                for (key, mut v) in entries {
                    match &v {
                        Value::String(token)
                            if !token.is_empty()
                                && TOKEN_KEYS.contains(&key.to_ascii_lowercase().as_str()) =>
                        {
                            let token = token.clone();
                            v = Value::String(self.token(&token));
                        }
                        _ => self.redact_value(&mut v),
                    }
                    map.insert(self.redact(&key), v);
                }
            }
            _ => {}
        }
    }
}

/// Whether the character beside a match leaves it a whole word: none, or
/// one that is not a letter, a digit, `_` or `-`. A hyphen joins a word
/// as an underscore does, so `seat-worlds` is no use of the account
/// `seat` (else a path prints as `~/<account 2>-worlds/…`).
fn word_edge(c: Option<char>) -> bool {
    !c.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// A challenge's parameter after a scheme (`Bearer error=…`, which a
/// 401's `www-authenticate` carries and the journal keeps as evidence):
/// a name of letters and `_`, `=`, and a value, quoted or not (`next` is
/// the character after the run). A token's base64 padding ends it, so
/// `abc==` before a delimiter is a token still.
fn is_parameter(text: &str, next: Option<char>) -> bool {
    text.split_once('=').is_some_and(|(name, value)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphabetic() || c == '_')
            && (!value.trim_start_matches('=').is_empty() || next == Some('"'))
    })
}

/// What ends a token after its mark.
fn ends_token(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '&' | '"' | '\'' | ';' | ',' | '#' | ')' | '}' | ']' | '<' | '>'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `path` made absolute on this platform: a path without a drive is
    /// relative on Windows, and the redactor holds absolute paths
    /// alone. The text redacted carries the same drive.
    fn abs(path: &str) -> String {
        if cfg!(windows) {
            format!("C:{path}")
        } else {
            path.to_string()
        }
    }

    /// An account known by its name alone.
    fn named(name: &str) -> Named {
        Named {
            name: name.into(),
            ..Named::default()
        }
    }

    fn redactor() -> Redactor {
        Redactor::new(
            &[
                Named {
                    name: "Alice#1234".into(),
                    id: Some("u-alice-uuid".into()),
                    // the file its entry names, kept from an older name
                    file: Some("Alicia_9".into()),
                    earlier: vec!["Alys#77".into(), "Bob#1".into()],
                },
                named("Bob#5678"),
            ],
            &[
                (PathBuf::from(abs("/srv/acq/store")), "<store>"),
                (PathBuf::from(abs("/home/al")), "~"),
            ],
        )
    }

    /// An account is a whole word: its name inside another word stays,
    /// and each file name's spelling of it goes: the one its name gives,
    /// and the one its index entry names after a rename (C201); an
    /// account with no entry (Bob) has the first. A name it had before
    /// goes in the same spellings, but for one another account has now,
    /// which is that account's.
    #[test]
    fn an_account_is_replaced_as_a_whole_word_in_each_spelling() {
        let mut r = redactor();
        assert_eq!(
            r.redact("route stash@Alice#1234 and stash@Bob#5678; Alicex stays; Alice goes"),
            "route stash@<account 1> and stash@<account 2>; Alicex stays; <account 1> goes"
        );
        assert_eq!(
            r.redact(&format!(
                "{}/mock/Alice_1234.db opened (u-alice-uuid)",
                abs("/srv/acq/store")
            )),
            "<store>/mock/<account 1>.db opened (<account 1 uuid>)"
        );
        assert_eq!(
            r.redact("Alicia_9.db and Bob_5678.db"),
            "<account 1>.db and <account 2>.db"
        );
        assert_eq!(
            r.redact("Alys#77, Alys_77.db, Alys and Bob#1; Bob"),
            "<account 1>, <account 1>.db, <account 1> and <account 1>; <account 2>"
        );
        assert_eq!(
            r.made,
            Redactions {
                accounts: 12,
                paths: 1,
                tokens: 0
            }
        );
    }

    /// A name inside a hyphenated word is not replaced: `~/seat-worlds/…`
    /// never prints as `~/<account 1>-worlds/…`. A hyphen joins a word; a
    /// dot, an `@` and a quote do not.
    #[test]
    fn a_hyphenated_word_holding_an_account_name_stays_whole() {
        let mut r = Redactor::new(&[named("seat")], &[]);
        assert_eq!(
            r.redact("~/seat-worlds/league stays; seat.db, stash@seat and \"seat\" go"),
            "~/seat-worlds/league stays; <account 1>.db, stash@<account 1> and \"<account 1>\" go"
        );
    }

    /// The nearer path wins, and a placeholder is never matched again.
    #[test]
    fn a_path_under_another_takes_the_nearer_placeholder() {
        let mut r = Redactor::new(
            &[named("store#1")],
            &[
                (PathBuf::from(abs("/home/al/s")), "<store>"),
                (PathBuf::from(abs("/home/al")), "~"),
            ],
        );
        assert_eq!(
            r.redact(&format!(
                "{}/x and {}/y",
                abs("/home/al/s"),
                abs("/home/al")
            )),
            "<store>/x and ~/y"
        );
    }

    /// Each token-shaped string is replaced after its mark, one number per
    /// distinct value; a mark with nothing after it is left.
    #[test]
    fn a_token_after_its_mark_is_numbered_by_value() {
        let mut r = redactor();
        assert_eq!(
            r.redact("GET /x?code=abc&state=s Authorization: Bearer xyz; again code=abc; code=&x"),
            "GET /x?code=<token 1>&state=s Authorization: Bearer <token 2>; again code=<token 1>; code=&x"
        );
        assert_eq!(
            r.redact("Bearer error=\"invalid_token\" and Bearer pad==; done"),
            "Bearer error=\"invalid_token\" and Bearer <token 3>; done"
        );
        // A quoted value after `=`, and JSON's spacing; a GGG error's
        // numeric code stays, and the cookie's name inside a header's value
        // is still found.
        assert_eq!(
            r.redact(r#"refresh_token="q1" then {"code": "q2"} and {"error":{"code": 2}}"#),
            r#"refresh_token="<token 4>" then {"code": "<token 5>"} and {"error":{"code": 2}}"#
        );
        // Digits are a token unless they are a JSON number after `:`.
        assert_eq!(
            redactor().redact(
                r#"refresh_token="123456" and code=7788 and refresh_token: 654321 beside {"code": 2}"#
            ),
            r#"refresh_token="<token 1>" and code=<token 2> and refresh_token: <token 3> beside {"code": 2}"#
        );
        // Their twins with tabs.
        assert_eq!(
            r.redact("{\"code\":\t\"q2\"} and Authorization: Bearer\tq3"),
            "{\"code\":\t\"<token 5>\"} and Authorization: Bearer\t<token 6>"
        );
        assert_eq!(
            r.redact("set-cookie: POESESSID=c1; HttpOnly"),
            "set-cookie: POESESSID=<token 7>; HttpOnly"
        );
        let mut value =
            json!({ "access_token": "plain", "nested": [{ "Alice#1234": "refresh_token=r1" }] });
        r.redact_value(&mut value);
        assert_eq!(
            value,
            json!({ "access_token": "<token 8>", "nested": [{ "<account 1>": "refresh_token=<token 9>" }] })
        );
    }

    /// The tail keeps the last lines whole and says when earlier ones were
    /// left out, across a chunk's edge.
    #[test]
    fn a_tail_keeps_the_last_lines_and_says_what_it_left_out() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("log");
        let text: String = (0..20_000).map(|i| format!("line {i}\n")).collect();
        std::fs::write(&path, text).unwrap();
        let (lines, left) = tail(&path, 3).unwrap();
        assert_eq!(
            (lines, left),
            (
                vec![
                    "line 19997".into(),
                    "line 19998".into(),
                    "line 19999".into()
                ],
                true
            )
        );
        let (lines, left) = tail(&path, 30_000).unwrap();
        assert_eq!((lines.len(), left), (20_000, false));
        let (lines, left) = tail(&path, 0).unwrap();
        assert_eq!((lines.len(), left), (0, true));
        assert!(
            tail(&dir.path().join("none"), 3)
                .unwrap_err()
                .contains("no file at")
        );
    }
}
