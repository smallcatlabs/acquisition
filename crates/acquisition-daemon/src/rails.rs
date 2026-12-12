//! The rails: the stops and the record around every send. The send
//! ceiling is armed for a live run (the live-run skill's rule); the rest
//! hold every daemon.
//!
//! The rails never add a send and never delay a halt; they only refuse or
//! record. `ChokePoint` consults them in each send's step, before its start
//! (C222), and reports every completed exchange to them afterward. A
//! closure is no halt of theirs: it is the ladder's
//! (`ladder.rs`, C216), which no verb ends. Only the ceiling and the exit
//! halt the daemon, each for the lifetime (C25); an answer halts it only
//! under a ceiling, as the ceiling's (C218).
//!
//! - **Dead-token stop** (C24, every daemon): a 4xx other than 429 that
//!   is not a block on a `refresh_token` grant marks the account
//!   refresh-failed; later refreshes fail fast without sending until
//!   login or logout. The mark persists across restarts in the world
//!   (`<root>/<provider>/rails.json`, C83), where a reboot cannot clear
//!   it; the daemon reads the file once, strictly, before the rails are
//!   built from what it read ([`read_state`], `Rails::restored`), and
//!   refuses to start over one it cannot read.
//! - **Send ceiling** (`ACQ_MAX_SENDS=<n>`, ladder-only): after `n` real
//!   sends in this daemon lifetime the daemon halts with cause `ceiling`.
//!   Per-lifetime and never persisted. C218: under a ceiling, the first
//!   answer that is a 429 or a block (the verdict's [`Verdict::block`])
//!   meets it at once, so a live run sends nothing after its first
//!   surprise; with no ceiling, an answer halts nothing and the ladder's
//!   closure alone answers it.
//! - **Send journal** (`ACQ_JOURNAL=<path>`, permanent): one JSON line per
//!   actual send, flushed per line, never containing a token or body.
//!   The default path is the world's `sends.jsonl` under the log
//!   directory (`acquisition_store::world`; `acq daemon status` prints
//!   it), bounded by the daemon at its start like the log; `0`
//!   disables; the directory is created on demand, and a journal that
//!   cannot be opened is reported in `daemon status`, never silently
//!   dropped: its path in the status's `journal_path`, and the words of
//!   why in `journal`, which name no path (C152). Each daemon lifetime
//!   opens with a header line (`Rails::journal_header`), and each send
//!   is one line whose fields `Rails::journal_line` lists.
//! - A misunderstood value (`ACQ_MAX_SENDS=ten`) is logged at startup as
//!   a `RAILS CONFIG` error and the rail stays off. The retired knob
//!   that halted on an answer, set at all, is logged the same way: it
//!   arms nothing ([`RETIRED_KNOB`]).
//!
//! An earlier build's persisted halt, block mark and closed routes in
//! the same file are read by no daemon and dropped at its next write
//! (`acquisition_store::world::RailsState`): a closure is the ladder's
//! file's now.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C25** (a halt leaves jobs waiting): the dispatcher's pass starts no
//!   network job while halted, and a waiting job has no task for a halt
//!   to turn away (C226). No halt persists: the ceiling is per
//!   lifetime, so a queue it halted resumes under the next daemon —
//!   `acq jobs` and `acq cancel` before respawning.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use acquisition_protocol::status::RailsStatus;

use crate::news::News;
use crate::ratelimit::Clock;
#[cfg(test)]
use crate::ratelimit::SystemClock;

use acquisition_store::world::{RailsState, RailsStateUnread};
use serde_json::{Value, json};

/// How the rails are configured for one daemon lifetime.
#[derive(Clone, Debug, Default)]
pub struct RailsConfig {
    pub max_sends: Option<u64>,
    pub journal_path: Option<PathBuf>,
    /// Where the refresh-failed marks persist. `None` keeps them in
    /// memory only (tests).
    pub state_path: Option<PathBuf>,
    /// Environment values that were not understood, for the startup log.
    /// A rail the operator believed armed must not fail open silently.
    pub warnings: Vec<String>,
    /// What the journal header names as `daemon`: the SHA-256 of the
    /// executable this daemon runs from (C84), set by `daemon::run` after
    /// it identifies itself. `None` in the in-process harness, whose
    /// daemons have no executable of their own.
    pub daemon_artifact: Option<String>,
}

/// The journal `ACQ_JOURNAL` names (`knob`): empty or `0` is none, unset
/// is `default_journal`, and a path is made absolute against this
/// process's working directory, the one it opens against, so the status's
/// `journal_path` and the log name the file as any reader can find it
/// (C152; a relative path is no needle the diagnosis can take). A
/// working directory that cannot be read leaves the path as given.
fn journal_path_from(knob: Option<&str>, default_journal: &Path) -> Option<PathBuf> {
    match knob {
        Some(p) if p.trim().is_empty() || p.trim() == "0" => None,
        Some(p) => Some(std::path::absolute(p).unwrap_or_else(|_| PathBuf::from(p))),
        None => Some(default_journal.to_path_buf()),
    }
}

/// The knob that once halted the daemon on an answer, its halt on file.
/// It is read only to warn that it arms nothing: a person who sets it
/// believes a rail is armed, and a rail believed armed must not fail open
/// silently (C25, no halt outlives its lifetime; C218, the ceiling stops
/// at the first 429 or block in its place).
pub const RETIRED_KNOB: &str = "ACQ_TRIPWIRE";

impl RailsConfig {
    /// Read the environment. `state_path` is where the refresh-failed
    /// marks persist — the world's `rails.json` for the provider (C83) —
    /// and `default_journal` where the journal goes when `ACQ_JOURNAL`
    /// says nothing.
    pub fn from_env(state_path: &Path, default_journal: &Path) -> RailsConfig {
        let mut warnings = Vec::new();
        if std::env::var_os(RETIRED_KNOB).is_some() {
            warnings.push(format!(
                "{RETIRED_KNOB} is set and arms nothing: a send ceiling stops at the first 429 or block"
            ));
        }
        let max_sends = match std::env::var("ACQ_MAX_SENDS") {
            Ok(v) => match v.trim().parse::<u64>() {
                Ok(n) => Some(n),
                Err(_) => {
                    warnings.push(format!("ACQ_MAX_SENDS={v:?} is not a number; no ceiling"));
                    None
                }
            },
            Err(_) => None,
        };
        let journal_path = journal_path_from(
            std::env::var("ACQ_JOURNAL").ok().as_deref(),
            default_journal,
        );
        let state_path = Some(state_path.to_path_buf());
        RailsConfig {
            max_sends,
            journal_path,
            state_path,
            warnings,
            daemon_artifact: None,
        }
    }
}

/// What persists across daemon restarts: the refresh-failed marks alone;
/// the ceiling is per lifetime by decision. The format is the store's,
/// which the diagnosis reads too, linking no daemon (C1).
pub type Persisted = RailsState;

/// Why the world's rails state could not be carried into this lifetime:
/// the store's strict read, refused (`RailsStateUnread`). The daemon
/// refuses to start on it (fail closed: a dead grant's mark, C24, must
/// never be absent from a lifetime for want of a read), naming the cause
/// and its remedy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateError(pub RailsStateUnread);

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "rails: {} — the daemon does not start over rails state it cannot read; {}",
            self.0,
            self.0.remedy()
        )
    }
}

impl std::error::Error for StateError {}

/// The persisted state at `path`, read strictly and once
/// ([`RailsState::read`]): `None` when there is no file, the state when
/// it reads, an error when it does not. The daemon calls this before the
/// rails are built and builds them from what it returns
/// (`Rails::restored`), so no second read can find less; it refuses to
/// start on an error (fail closed).
pub fn read_state(path: &Path) -> Result<Option<Persisted>, StateError> {
    RailsState::read(path).map_err(StateError)
}

#[derive(Debug, Default)]
struct State {
    /// The ceiling's halt, in the words it was met with (this lifetime
    /// only): its count reached, or C218's first 429 or block under it.
    ceiling_halt: Option<String>,
    /// C133: the daemon is on its way out (this lifetime only, never
    /// persisted).
    stopping: bool,
    /// Accounts whose refresh grant the provider rejected, by the
    /// account's id (C211, what a daemon remembers is filed under the
    /// id), each with its cause (persisted).
    refresh_failed: HashMap<String, String>,
    /// The state file's fields this build does not know: held only to be
    /// written back unchanged, so a later build's state survives this
    /// daemon's writes.
    unknown: std::collections::BTreeMap<String, Value>,
    sends: u64,
}

/// What a non-2xx body looked like: evidence [`Verdict::of`] weighs, and
/// the journal's `shape`. A `Cloudflare` page in an answer with no GGG
/// policy header is a block or Cloudflare's 5xx (C129); an `Origin`
/// page (openresty, no rate headers, N35) is GGG's own failure, and its
/// shape makes it neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockShape {
    /// Cloudflare's own error page: ground truth N3 (error 1015) and N28
    /// (a 403 challenge page); "Ray ID" appears on every Cloudflare page.
    Cloudflare,
    /// An origin error page that reached us through Cloudflare unchanged
    /// (N35).
    Origin,
    /// Nothing recognisable (empty body, JSON, transport failure reading it).
    Unclassified,
}

impl BlockShape {
    pub fn of(body: &str) -> BlockShape {
        let lower = body.to_ascii_lowercase();
        // "Ray ID" as a whole phrase, as Cloudflare's footer shows it
        // ("Ray ID: <hex>"): "array id", "x ray identity" and "X-Ray ID"
        // are prose, and a marker can set a persisted mark (C129).
        let joined = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        let ray_id = lower.match_indices("ray id").any(|(at, phrase)| {
            !lower[..at].chars().next_back().is_some_and(joined)
                && !lower[at + phrase.len()..]
                    .chars()
                    .next()
                    .is_some_and(joined)
        });
        if lower.contains("cloudflare") || ray_id || lower.contains("error 1015") {
            BlockShape::Cloudflare
        } else if lower.contains("openresty") || lower.contains("nginx") {
            BlockShape::Origin
        } else {
            BlockShape::Unclassified
        }
    }

    /// The phrase that goes in error text and the journal.
    pub fn describe(self) -> &'static str {
        match self {
            BlockShape::Cloudflare => "Cloudflare-shaped block",
            BlockShape::Origin => "origin error page, not Cloudflare-shaped",
            BlockShape::Unclassified => "unclassified body, possibly a Cloudflare block",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            BlockShape::Cloudflare => "cloudflare",
            BlockShape::Origin => "origin",
            BlockShape::Unclassified => "unclassified",
        }
    }
}

/// C129: the 5xx statuses only Cloudflare sends (its 52x for an origin it
/// cannot reach or read, and 530 with its 1xxx errors). The status alone
/// is the evidence: no GGG server sends one.
pub const CLOUDFLARE_5XX: [u16; 9] = [520, 521, 522, 523, 524, 525, 526, 527, 530];

/// C129 — what a landed non-2xx was, decided once by the choke point from
/// three inputs and nothing else: the status, the response headers (as
/// `response_headers_snapshot` keeps them) and the whole body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    /// What the body looked like (a HEAD's, which has none, is unclassified).
    pub shape: BlockShape,
    /// Cloudflare answered in GGG's place: a 4xx that is not GGG's. It
    /// carries `cf-mitigated` (which beats `www-authenticate`), or a 429
    /// with no `X-Rate-Limit-Policy` (GGG's own carry the full set, N25,
    /// N33; Cloudflare's rate limit carries none, N48, N49), or a page
    /// marker in an answer with no `X-Rate-Limit-Policy` that names no
    /// auth error of its own. A page Cloudflare serves in GGG's place
    /// cannot carry GGG's headers, and GGG's JSON may echo a name the user
    /// chose ("CloudflareFan"). `WWW-Authenticate` still counts: GGG's
    /// auth errors carry no rate-limit header at all (N34). `server` and
    /// `cf-ray` are never evidence.
    pub block: bool,
    /// Cloudflare answered for an origin it could not reach: a 5xx in
    /// Cloudflare's own set ([`CLOUDFLARE_5XX`]: 520–527 and 530), whatever
    /// its body, empty, unread or a HEAD's absent one included; or any
    /// other 5xx whose body carries a page marker in an answer with no
    /// `X-Rate-Limit-Policy`, under the block's own narrowing (a page
    /// Cloudflare made cannot carry GGG's headers; GGG's JSON may echo a
    /// marker). It is no answer of GGG's own and joins its lane's run
    /// (C190). GGG's origin 5xx (N35's openresty page) carries no marker,
    /// and is GGG's own failed answer.
    pub unreachable: bool,
}

impl Verdict {
    pub fn of(status: u16, headers: &Value, body: Option<&str>) -> Verdict {
        Verdict::judged(
            status,
            headers,
            body.map_or(BlockShape::Unclassified, BlockShape::of),
        )
    }

    /// The verdict from the body's shape, read once: what [`Verdict::of`]
    /// judges once it has read the body, and what a reader of the journal,
    /// which keeps the shape and never the body, judges by.
    pub fn judged(status: u16, headers: &Value, shape: BlockShape) -> Verdict {
        let has = |name: &str| headers.get(name).is_some();
        let block = (400..500).contains(&status)
            && (has("cf-mitigated")
                || (status == 429 && !has("x-rate-limit-policy"))
                || (shape == BlockShape::Cloudflare
                    && !has("x-rate-limit-policy")
                    && !has("www-authenticate")));
        let unreachable = CLOUDFLARE_5XX.contains(&status)
            || ((500..600).contains(&status)
                && shape == BlockShape::Cloudflare
                && !has("x-rate-limit-policy"));
        Verdict {
            shape,
            block,
            unreachable,
        }
    }
}

/// One completed exchange, as the choke point reports it. Never carries a
/// token, an Authorization header, or a body.
pub struct SendReport<'a> {
    pub method: &'a str,
    pub route: &'a str,
    pub url_path: &'a str,
    pub status: Option<u16>,
    pub error: Option<&'a str>,
    pub ok: bool,
    pub counted: bool,
    /// The `X-Rate-Limit-*` and `Retry-After` snapshot (an object), or Null.
    pub rate: &'a Value,
    /// The response headers of a non-2xx (`response_headers_snapshot`), or
    /// Null. A HEAD has no body, so for its non-2xx this is the evidence.
    pub headers: &'a Value,
    /// For a landed non-2xx, the choke point's verdict on it (C129): the
    /// journal's `shape` and `block` are both written from it, so the two
    /// cannot disagree. `None` for a 2xx and for a send that never landed.
    pub verdict: Option<Verdict>,
    /// C222: when the send started, its handoff to the transport, on the
    /// clock's wall face: the journal's `start`.
    pub start: SystemTime,
    /// When its headers came, on the clock's wall face, where the choke
    /// point hears them: the journal's `heard`. `None` for a send whose
    /// answer never landed.
    pub heard: Option<SystemTime>,
    /// How long the send was held before it reached the transport: from
    /// the moment it was ready (a job first taken by a pass of the
    /// dispatcher as its lane's first, a token refresh entering the
    /// choke) to its start, on the monotonic clock.
    /// Pacing made observable without recording reasons.
    pub wait: Duration,
    /// C205: the reply set GGG's anonymous session (`Set-Cookie:
    /// POESESSID`). The line says so as `"session": "set"`, and never the
    /// value.
    pub session_set: bool,
}

pub struct Rails {
    config: RailsConfig,
    state: Mutex<State>,
    journal: Mutex<Option<File>>,
    /// Why the journal could not be opened, if it could not: the
    /// reason alone, never the path (C152: the path is the status's own
    /// field).
    journal_error: Option<String>,
    /// Stamps journal lines. Under a manual clock the timestamps are the
    /// scenario's, not the machine's — which is what makes "finished within
    /// N virtual seconds" a real assertion instead of one that cannot fail.
    clock: Arc<dyn Clock>,
    /// Where a halt and a failed write of the state are said, as each is
    /// made: the daemon's log and its recent errors.
    news: Arc<News>,
}

impl Rails {
    /// Everything off and nothing persisted: the default for unit tests.
    #[cfg(test)]
    pub(crate) fn disabled() -> Rails {
        Rails::with_config(RailsConfig::default())
    }

    /// The rails over `config`, their state read from its `state_path`
    /// leniently: for the tests and the harness, whose state is theirs to
    /// stage, a path no state reads from among them (a write that fails
    /// is staged so). The daemon's start reads the state strictly
    /// ([`read_state`]) and builds with `Rails::restored`, refusing to
    /// start where it cannot. Its news is said in a ring of its own
    /// ([`News::scratch`]).
    #[cfg(test)]
    pub(crate) fn with_config(config: RailsConfig) -> Rails {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        Rails::with_config_and_clock(config, clock.clone(), News::scratch(clock))
    }

    /// The rails over `config`, its state read leniently as
    /// `Rails::with_config` reads it, on `clock`, saying its news in `news`.
    pub(crate) fn with_config_and_clock(
        config: RailsConfig,
        clock: Arc<dyn Clock>,
        news: Arc<News>,
    ) -> Rails {
        let persisted = config
            .state_path
            .as_deref()
            .and_then(|path| read_state(path).ok().flatten());
        Rails::restored(config, clock, news, persisted)
    }

    /// The rails over `config`, holding `persisted`, the state read from
    /// the world before them ([`read_state`]): the file is not read
    /// again, so the marks the strict read found are the marks this
    /// lifetime holds. Each halt and each failed write of the state is
    /// said in `news` as it is made.
    pub(crate) fn restored(
        config: RailsConfig,
        clock: Arc<dyn Clock>,
        news: Arc<News>,
        persisted: Option<Persisted>,
    ) -> Rails {
        let mut state = State::default();
        if let Some(persisted) = persisted {
            // The refresh-failed mark is product behavior (C24: a
            // rejected grant is terminal) and is honored by every daemon.
            state.refresh_failed = persisted.refresh_failed_by_id;
            state.unknown = persisted.unknown;
        }
        let (journal, journal_error) = match &config.journal_path {
            None => (None, None),
            // The journal's directory is created on demand: a run directory
            // that does not exist yet must not cost the run its evidence.
            Some(path) => match path
                .parent()
                .filter(|dir| !dir.as_os_str().is_empty())
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| OpenOptions::new().create(true).append(true).open(path))
            {
                Ok(file) => (Some(file), None),
                Err(error) => (None, Some(format!("could not be opened: {error}"))),
            },
        };
        let rails = Rails {
            config,
            state: Mutex::new(state),
            journal: Mutex::new(journal),
            journal_error,
            clock,
            news,
        };
        rails.journal_header();
        rails
    }

    /// One line per daemon lifetime, before any send:
    /// `{"event":"open","ts","pid","contract","daemon","clock"}`, which
    /// process, which code (the contract it was compiled against and the
    /// executable it ran from, C84), and which clock. A reader that finds
    /// `"clock":"manual"` is looking at a scenario, not at GGG; one that finds a `daemon` that is not the `acqd` its
    /// run record hashed is looking at a daemon the run did not start.
    fn journal_header(&self) {
        let mut guard = self.journal.lock().unwrap();
        let Some(file) = guard.as_mut() else { return };
        let line = json!({
            "event": "open",
            "ts": iso_utc(self.clock.wall()),
            "pid": std::process::id(),
            "contract": acquisition_protocol::CONTRACT_REVISION,
            "daemon": self.config.daemon_artifact,
            "clock": self.clock.kind(),
        });
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }

    /// Startup diagnostics the daemon should log: misunderstood environment
    /// values and a journal that is not being written.
    pub fn startup_warnings(&self) -> Vec<String> {
        let mut warnings = self.config.warnings.clone();
        // The log is the local reader's, so its warning names the path;
        // a diagnosis redacts its tail from the status's field (C152).
        if let (Some(error), Some(path)) = (&self.journal_error, &self.config.journal_path) {
            warnings.push(format!("journal {} {error}", path.display()));
        }
        warnings
    }

    /// Why a send must be refused right now, if it must: the ceiling met,
    /// or the exit begun, each the lifetime's. Consulted in each send's
    /// step, under the limiter's lock (C222).
    pub fn halted(&self) -> Option<String> {
        let s = self.state.lock().unwrap();
        if let Some(cause) = self.ceiling_met(&s) {
            return Some(format!("halted by live-test rails: {cause}"));
        }
        s.stopping.then(|| STOPPING.to_string())
    }

    /// C133: the daemon's exit has begun. From here the choke point admits
    /// nothing more, as under any halt, so a job before its send is turned
    /// away, waiting as it was (C25), and what is already on the wire lands.
    /// Held for the rest of the lifetime, and nothing persists it. It is
    /// the choke point's alone: the status's `halted` never carries it
    /// (its words name a remedy, and an exit has none), and the status's
    /// `stopping` is the daemon's to say, from its one predicate, which
    /// also holds the idle exit's claim before this flag is set
    /// (`Daemon::stopping`).
    pub fn begin_stopping(&self) {
        self.state.lock().unwrap().stopping = true;
    }

    /// The ceiling holds on the count: the lifetime's bound is the
    /// lifetime's, and only the next daemon starts fresh.
    fn ceiling_met(&self, s: &State) -> Option<String> {
        let max = self.config.max_sends?;
        if let Some(halt) = &s.ceiling_halt {
            return Some(halt.clone());
        }
        if max == 0 {
            return Some("ceiling: 0 sends allowed".to_string());
        }
        (s.sends >= max).then(|| {
            s.ceiling_halt.clone().unwrap_or_else(|| {
                format!(
                    "ceiling: {} of {max} sends used this daemon lifetime",
                    s.sends
                )
            })
        })
    }

    /// Journal the exchange and count it toward the ceiling. Returns the
    /// cause if this report met the ceiling. The choke point calls this
    /// before the send ends and frees its lane, so no send started after
    /// the ceiling is met can pass the halt check. With no ceiling, no
    /// answer halts anything: what GGG says makes a closure, the ladder's
    /// (C216). Under one, C218: a 429 or a block meets it.
    pub fn record(&self, report: &SendReport<'_>) -> Option<String> {
        self.journal_line(report);
        let mut s = self.state.lock().unwrap();
        s.sends = s.sends.saturating_add(1);
        let max = self.config.max_sends?;
        if s.ceiling_halt.is_some() {
            return None;
        }
        let surprise = if report.verdict.is_some_and(|v| v.block) {
            Some("a block (Cloudflare answered in GGG's place)")
        } else if report.status == Some(429) {
            Some("a 429")
        } else {
            None
        };
        let cause = match surprise {
            Some(what) => format!(
                "{what} at send {} of {max}: under a send ceiling, a daemon sends nothing after its first 429 or block",
                s.sends
            ),
            None if s.sends < max => return None,
            None => format!(
                "ceiling: {} of {max} sends used this daemon lifetime",
                s.sends
            ),
        };
        s.ceiling_halt = Some(cause.clone());
        // Said once: the ceiling is met once in a lifetime.
        self.news.error(&format!(
            "LIVE-TEST RAILS HALTED: {cause} — sends refused for the rest of this daemon's lifetime"
        ));
        Some(cause)
    }

    /// Where the rails say their news: the daemon's builder holds the
    /// daemon's to it.
    pub(crate) fn news(&self) -> &Arc<News> {
        &self.news
    }

    /// Mark the account's grant dead. `cause` is persisted to disk:
    /// callers pass a status and a fixed reason, never a response body
    /// (`AGENTS.md` invariant 5). A rejected `refresh_token` grant is
    /// terminal by decision (C24), on every daemon. Returns whether the
    /// mark was newly set.
    pub fn mark_refresh_failed(&self, account: &str, cause: &str) -> bool {
        let mut s = self.state.lock().unwrap();
        if s.refresh_failed.contains_key(account) {
            return false;
        }
        s.refresh_failed
            .insert(account.to_string(), cause.to_string());
        self.persist_locked(&mut s);
        true
    }

    pub fn refresh_failed(&self, account: &str) -> Option<String> {
        self.state
            .lock()
            .unwrap()
            .refresh_failed
            .get(account)
            .cloned()
    }

    pub fn clear_refresh_failed(&self, account: &str) {
        let mut s = self.state.lock().unwrap();
        if s.refresh_failed.remove(account).is_some() {
            self.persist_locked(&mut s);
        }
    }

    /// The rails' part of the status. `stopping` is false here and
    /// `closures` empty: the daemon says them, from a predicate and a
    /// ladder the rails never see (`Daemon::rails_status`).
    pub fn status(&self) -> RailsStatus {
        let s = self.state.lock().unwrap();
        RailsStatus {
            halted: self.ceiling_met(&s),
            stopping: false,
            refresh_failed: (!s.refresh_failed.is_empty()).then(|| {
                let mut v: Vec<String> = s
                    .refresh_failed
                    .iter()
                    .map(|(a, c)| format!("{a}: {c}"))
                    .collect();
                v.sort();
                v.join("; ")
            }),
            sends: s.sends,
            max_sends: self.config.max_sends,
            journal: match (&self.journal_error, &self.config.journal_path) {
                (Some(error), _) => Some(format!("NOT WRITTEN — {error}")),
                (None, Some(path)) => Some(path.display().to_string()),
                (None, None) => None,
            },
            // C152: the configured path on its own, written or not.
            journal_path: self
                .config
                .journal_path
                .as_ref()
                .map(|path| path.display().to_string()),
            closures: Vec::new(),
        }
    }

    /// Write what persists. A write that fails is said as an error: this
    /// lifetime keeps what it marked, and a restart would not.
    fn persist_locked(&self, s: &mut State) {
        if let Err(error) = self.write(&Self::persisted(s)) {
            self.news.error(&format!(
                "RAILS STATE NOT WRITTEN: {error}; what a restart keeps differs from what this daemon holds"
            ));
        }
    }

    fn persisted(s: &State) -> Persisted {
        Persisted {
            refresh_failed_by_id: s.refresh_failed.clone(),
            unknown: s.unknown.clone(),
        }
    }

    fn write(&self, persisted: &Persisted) -> Result<(), String> {
        let Some(path) = &self.config.state_path else {
            return Ok(());
        };
        persisted.write(path).map_err(|error| {
            format!(
                "rails: the world's state {} could not be written ({error})",
                path.display()
            )
        })
    }

    /// Write and flush one send's line. The daemon exits via
    /// `process::exit`, so nothing may be left in a buffer. Its fields:
    ///
    /// - `ts` (the clock's wall face when the line is written, at the
    ///   send's end, UTC to the millisecond), `start` (its wall face at the
    ///   send's start, its handoff, in `ts`'s form, C222), `heard` (its
    ///   wall face when its headers came, in `ts`'s form; `null` for a
    ///   send that never landed), `pid`,
    ///   `method`, `path`, `status` (`null` for a send that never landed),
    ///   `error` (a transport failure's words), `ok` and `counted`;
    /// - `route`, the limiter's endpoint key, so the journal names the
    ///   account of every send by its id (C211): `stash@<account id>`,
    ///   `oauth-token` for the account-blind token endpoint, a realm other
    ///   than pc as a suffix (`stash-list/xbox@<account id>`);
    /// - `rate`, the `X-Rate-Limit-*` and `Retry-After` headers;
    /// - `wait_ms`, how long the send was held from ready to its start;
    /// - for a landed non-2xx, `shape` ([`BlockShape::as_str`]), `block`
    ///   (C129: Cloudflare answered in GGG's place, the verdict's
    ///   [`Verdict::block`], which a live run's driver stops on, C218) and
    ///   `headers`, those `response_headers_snapshot` keeps: for a HEAD's
    ///   non-2xx, the whole of the evidence;
    /// - `"session": "set"` where the reply set GGG's session, never its
    ///   value (C205).
    ///
    /// No token and no body is ever written.
    fn journal_line(&self, report: &SendReport<'_>) {
        let mut guard = self.journal.lock().unwrap();
        let Some(file) = guard.as_mut() else { return };
        let line = json!({
            "ts": iso_utc(self.clock.wall()),
            "start": iso_utc(report.start),
            "heard": report.heard.map(iso_utc),
            "pid": std::process::id(),
            "method": report.method,
            "route": report.route,
            "path": report.url_path,
            "status": report.status,
            "error": report.error,
            "ok": report.ok,
            "counted": report.counted,
            "rate": report.rate,
            "wait_ms": report.wait.as_millis() as u64,
        });
        let mut line = line;
        if let Some(verdict) = report.verdict {
            line["shape"] = Value::String(verdict.shape.as_str().to_string());
            line["block"] = Value::Bool(verdict.block);
        }
        if report.session_set {
            line["session"] = Value::String("set".into());
        }
        if !report.headers.is_null() {
            line["headers"] = report.headers.clone();
        }
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }
}

/// The exit's halt, in the words a turned-away job's log line carries.
pub(crate) const STOPPING: &str = "halted: the daemon is stopping";

/// ISO 8601 UTC with milliseconds, without pulling in a date crate.
pub(crate) fn iso_utc(at: SystemTime) -> String {
    let now = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs();
    let millis = now.subsec_millis();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}.{millis:03}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 429's headers as GGG sends them: it names its policy, so it is
    /// GGG's and no block (C129).
    static GGG_429: std::sync::LazyLock<Value> = std::sync::LazyLock::new(
        || json!({ "x-rate-limit-policy": "character-list-request-limit" }),
    );

    fn report(status: Option<u16>) -> SendReport<'static> {
        SendReport {
            method: "GET",
            route: "character-list",
            url_path: "/character",
            status,
            error: None,
            ok: status.is_some_and(|s| (200..300).contains(&s)),
            counted: true,
            rate: &Value::Null,
            verdict: None,
            headers: if status == Some(429) {
                &GGG_429
            } else {
                &Value::Null
            },
            start: UNIX_EPOCH,
            heard: None,
            wait: Duration::ZERO,
            session_set: false,
        }
    }

    #[test]
    fn block_shape_separates_cloudflare_from_origin() {
        // GGG's origin 503 body (N35: openresty, no Cloudflare markers).
        let origin = "<html>\r\n<head><title>503 Service Temporarily Unavailable</title></head>\r\n<body>\r\n<center><h1>503 Service Temporarily Unavailable</h1></center>\r\n<hr><center>openresty</center>";
        assert_eq!(BlockShape::of(origin), BlockShape::Origin);
        // N28's shape: a Cloudflare challenge/block page.
        assert_eq!(
            BlockShape::of("<title>Attention Required! | Cloudflare</title> Ray ID: 8a1"),
            BlockShape::Cloudflare
        );
        assert_eq!(
            BlockShape::of("Error 1015 — you are being rate limited"),
            BlockShape::Cloudflare
        );
        assert_eq!(BlockShape::of(""), BlockShape::Unclassified);
        assert_eq!(BlockShape::of("{}"), BlockShape::Unclassified);
        // "Ray ID" is a phrase, not a substring of a word.
        assert_eq!(
            BlockShape::of(r#"{"error":{"message":"unknown array id"}}"#),
            BlockShape::Unclassified
        );
        assert_eq!(BlockShape::of("ray id: 8a1"), BlockShape::Cloudflare);
        // A whole phrase at both ends: neither a word that runs on past
        // it nor a hyphenated "X-Ray" is Cloudflare's footer.
        for prose in ["x ray identity", "X-Ray ID: 4", "stray idol"] {
            assert_eq!(BlockShape::of(prose), BlockShape::Unclassified, "{prose}");
        }
        // What Cloudflare's error page footer actually shows.
        assert_eq!(
            BlockShape::of(
                r#"<span class="cf-footer-item">Cloudflare Ray ID: <strong class="font-semibold">8a1f2c3d4e5f6a7b</strong></span>"#
            ),
            BlockShape::Cloudflare
        );
        assert_eq!(
            BlockShape::of("<p>Ray ID: 8a1f2c3d4e5f6a7b</p>"),
            BlockShape::Cloudflare
        );
    }

    /// C129: a block is a 4xx that is not GGG's, judged from the status,
    /// the headers and the whole body alone.
    #[test]
    fn a_block_is_a_4xx_that_is_not_gggs() {
        let ggg = json!({ "x-rate-limit-policy": "stash-list-request-limit" });
        let page = "<html><title>Attention Required! | Cloudflare</title></html>";
        let auth = json!({ "www-authenticate": "Bearer error=\"insufficient_scope\"" });
        let challenged = json!({
            "cf-mitigated": "challenge",
            "www-authenticate": "Bearer error=\"invalid_token\""
        });
        let cloudflare_ish = json!({ "server": "cloudflare", "cf-ray": "8a1-SJC" });
        // GGG's own JSON echoing a name the user chose: a page marker
        // under GGG's policy header is GGG's answer, not Cloudflare's page.
        let fan = r#"{"error":{"code":1,"message":"Character not found: CloudflareFan"}}"#;
        let league = r#"{"error":{"code":2,"message":"Invalid league: Error 1015 SSF"}}"#;
        for (status, headers, body, block) in [
            (429, json!({}), None, true),
            (429, json!({ "retry-after": "30" }), Some("{}"), true),
            (429, ggg.clone(), Some("{}"), false),
            (403, json!({ "cf-mitigated": "challenge" }), None, true),
            (403, challenged, Some("{}"), true),
            (403, auth.clone(), Some(page), false),
            // A marker beside GGG's policy header is GGG's (C129).
            (403, ggg.clone(), Some(page), false),
            (404, ggg.clone(), Some(fan), false),
            (400, ggg.clone(), Some(league), false),
            (404, json!({}), Some(fan), true),
            (400, json!({}), Some(league), true),
            (
                403,
                ggg.clone(),
                Some("<p>Ray ID: 8a1f2c3d4e5f6a7b</p>"),
                false,
            ),
            (
                403,
                json!({}),
                Some("<p>Ray ID: 8a1f2c3d4e5f6a7b</p>"),
                true,
            ),
            (404, json!({}), Some("x ray identity"), false),
            (401, json!({}), Some(page), true),
            (404, json!({}), Some(page), true),
            (404, ggg.clone(), Some(r#"{"error":{"code":1}}"#), false),
            (403, cloudflare_ish.clone(), Some("{}"), false),
            (
                503,
                json!({ "cf-mitigated": "challenge" }),
                Some(page),
                false,
            ),
            (522, json!({}), Some(page), false),
            (200, json!({}), Some(page), false),
        ] {
            let verdict = Verdict::of(status, &headers, body);
            assert_eq!(verdict.block, block, "{status} {headers} {body:?}");
        }
        assert_eq!(
            Verdict::of(404, &json!({}), Some(page)).shape,
            BlockShape::Cloudflare
        );
        assert_eq!(
            Verdict::of(403, &json!({}), None).shape,
            BlockShape::Unclassified
        );
    }

    /// C129: a 5xx is Cloudflare's for an origin it could not reach when
    /// its status is one only Cloudflare sends (520–527, 530), whatever
    /// its body or headers, or when its body carries a page marker and it
    /// carries no GGG policy header (the block's narrowing); never a
    /// block, and no 4xx is one.
    #[test]
    fn an_unreachable_origin_is_cloudflares_5xx_status_or_page() {
        let ggg = json!({ "x-rate-limit-policy": "stash-list-request-limit" });
        let page =
            "<html><title>522: Connection timed out</title><p>Cloudflare Ray ID: 8a1</p></html>";
        let openresty = "<html><center>503 Service Temporarily Unavailable</center><hr><center>openresty</center></html>";
        let nginx = "<html><center>502 Bad Gateway</center><hr><center>nginx</center></html>";
        let fan = r#"{"error":{"message":"Internal error for CloudflareFan"}}"#;
        for (status, headers, body, unreachable) in [
            (522, json!({}), Some(page), true),
            (503, json!({}), Some(page), true),
            (
                500,
                json!({}),
                Some("<p>Ray ID: 8a1f2c3d4e5f6a7b</p>"),
                true,
            ),
            (500, ggg.clone(), Some(fan), false),
            (503, json!({}), Some(openresty), false),
            (502, json!({}), Some(nginx), false),
            (503, json!({}), Some("{}"), false),
            // Cloudflare's own statuses: the status alone, so an empty
            // body, an unread one (`None`, as a HEAD's) and a body of
            // GGG's shape all halt.
            (522, json!({}), None, true),
            (522, json!({}), Some(""), true),
            (522, ggg.clone(), Some(page), true),
            (520, json!({}), Some("{}"), true),
            (521, json!({}), None, true),
            (523, json!({}), None, true),
            (524, json!({}), Some(openresty), true),
            (525, json!({}), None, true),
            (526, json!({}), None, true),
            (527, json!({}), None, true),
            (530, json!({}), None, true),
            (530, ggg.clone(), Some(fan), true),
            // Its neighbours are not in the set, and no other 5xx halts
            // without a page.
            (519, json!({}), None, false),
            (528, json!({}), None, false),
            (529, json!({}), None, false),
            (531, json!({}), None, false),
            (500, json!({}), None, false),
            (503, json!({}), None, false),
            (504, json!({}), Some(""), false),
            (404, json!({}), Some(page), false),
            (429, json!({}), Some(page), false),
            (200, json!({}), Some(page), false),
        ] {
            let verdict = Verdict::of(status, &headers, body);
            assert_eq!(
                verdict.unreachable, unreachable,
                "{status} {headers} {body:?}"
            );
            if status >= 500 {
                assert!(!verdict.block, "{status} {headers} {body:?}");
            }
        }
    }

    /// C216 and C25 (no halt outlives its lifetime): an earlier build's
    /// block mark and its persisted halt hold nothing: no daemon honours
    /// either, a start over them is no refusal and sends, and the next
    /// write leaves them out. A dead grant beside them stays dead (C24),
    /// through the write and into the next lifetime.
    #[test]
    fn an_earlier_builds_halt_and_block_mark_hold_nothing_and_a_dead_grant_stays_dead() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-block.json");
        std::fs::write(
            &path,
            r#"{"tripped":"429 on GET /stash","blocked":"Cloudflare answered in GGG's place: 403 on GET x at t","refresh_failed_by_id":{"u-a":"400"}}"#,
        )
        .unwrap();
        assert_eq!(
            read_state(&path).map(|state| state.is_some()),
            Ok(true),
            "the file starts a daemon"
        );
        let config = RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        };
        let rails = Rails::with_config(config.clone());
        assert_eq!(rails.halted(), None, "neither mark halts");
        assert_eq!(rails.status().halted, None);
        assert_eq!(
            rails.record(&report(Some(200))),
            None,
            "a send halts nothing"
        );
        assert_eq!(rails.halted(), None, "nor does a send's record");
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        // A write: another grant dies beside the first.
        assert!(rails.mark_refresh_failed("u-b", "401"));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("blocked"), "the write left it out: {text}");
        assert!(!text.contains("tripped"), "the write left it out: {text}");
        drop(rails);
        let next = Rails::with_config(config);
        assert_eq!(next.halted(), None);
        assert_eq!(
            next.refresh_failed("u-a").as_deref(),
            Some("400"),
            "the dead grant stays dead"
        );
    }

    /// C25 (no halt outlives its lifetime): with no ceiling, no answer
    /// halts the rails, whatever its status, its shape or its method,
    /// under the knob that once armed a halt on one or not; what GGG says
    /// makes a closure, the ladder's (C216). The dead-grant mark is set
    /// once per account.
    #[test]
    fn no_answer_halts_the_rails_without_a_ceiling() {
        let rails = Rails::with_config(RailsConfig {
            warnings: vec![format!("{RETIRED_KNOB} is set")],
            ..RailsConfig::default()
        });
        let cloudflare = json!({ "cf-mitigated": "challenge" });
        for status in [429, 401, 403, 503, 522, 400, 404] {
            for (method, body) in [
                (
                    "GET",
                    Some("<title>Attention Required! | Cloudflare</title>"),
                ),
                ("GET", Some("<center>openresty</center>")),
                ("HEAD", None),
                ("POST", Some("")),
            ] {
                let answer = SendReport {
                    method,
                    verdict: Some(Verdict::of(status, &cloudflare, body)),
                    headers: &cloudflare,
                    ..report(Some(status))
                };
                assert_eq!(rails.record(&answer), None, "{method} {status}");
            }
        }
        assert_eq!(rails.record(&report(None)), None, "no answer");
        assert_eq!(rails.halted(), None);
        assert_eq!(rails.status().halted, None);
        assert_eq!(rails.news.said(), Vec::<String>::new(), "no halt is said");
        assert!(rails.mark_refresh_failed("u-a", "400"));
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        assert!(!rails.mark_refresh_failed("u-a", "400 again"), "set once");
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        assert_eq!(rails.refresh_failed("B#2"), None, "per account");
    }

    /// C218: under a ceiling, a 429 (GGG's own or Cloudflare's) or a
    /// block meets it at the answer, whatever its method and however many
    /// sends are left; every other answer, and no answer, counts as one
    /// send. Once met, the halt is the first surprise's for the lifetime,
    /// said once.
    #[test]
    fn c218_under_a_ceiling_the_first_429_or_block_meets_it() {
        let cloudflare = json!({ "cf-mitigated": "challenge" });
        let ggg = json!({ "x-rate-limit-policy": "p", "www-authenticate": "Bearer" });
        let challenge = Some("<title>Attention Required! | Cloudflare</title>");
        let origin = Some("<center>openresty</center>");
        // (what, method, status, headers, body, the halt's words or none)
        let rows = [
            (
                "GGG's 429",
                "GET",
                429,
                &*GGG_429,
                Some("{}"),
                Some("a 429 at send 1 of 10"),
            ),
            (
                "Cloudflare's 1015",
                "GET",
                429,
                &Value::Null,
                challenge,
                Some("a block"),
            ),
            (
                "a challenge on a HEAD",
                "HEAD",
                403,
                &cloudflare,
                None,
                Some("a block"),
            ),
            (
                "a challenge on the token",
                "POST",
                403,
                &cloudflare,
                Some(""),
                Some("a block"),
            ),
            (
                "a 429 on a HEAD",
                "HEAD",
                429,
                &*GGG_429,
                None,
                Some("a 429"),
            ),
            ("GGG's 401", "GET", 401, &ggg, Some("{}"), None),
            ("GGG's 403", "GET", 403, &ggg, Some("{}"), None),
            ("GGG's 503", "GET", 503, &Value::Null, origin, None),
            (
                "Cloudflare's 522",
                "GET",
                522,
                &Value::Null,
                challenge,
                None,
            ),
            ("a 404", "GET", 404, &ggg, Some("{}"), None),
        ];
        for (what, method, status, headers, body, halt) in rows {
            let rails = Rails::with_config(RailsConfig {
                max_sends: Some(10),
                ..RailsConfig::default()
            });
            let answer = SendReport {
                method,
                verdict: Some(Verdict::of(status, headers, body)),
                headers,
                ..report(Some(status))
            };
            let met = rails.record(&answer);
            match halt {
                Some(words) => {
                    let met = met.unwrap_or_else(|| panic!("{what}: met no ceiling"));
                    assert!(met.starts_with(words), "{what}: {met}");
                    assert!(met.contains("first 429 or block"), "{what}: {met}");
                    assert_eq!(
                        rails.halted().as_deref(),
                        Some(&*format!("halted by live-test rails: {met}")),
                        "{what}"
                    );
                    assert_eq!(rails.status().halted.as_deref(), Some(&*met), "{what}");
                    assert_eq!(rails.status().sends, 1, "{what}");
                    let said = [format!(
                        "LIVE-TEST RAILS HALTED: {met} — sends refused for the rest of this daemon's lifetime"
                    )];
                    assert_eq!(rails.news.said(), said, "{what}: said");
                    assert_eq!(rails.record(&report(Some(200))), None, "{what}: met once");
                    assert_eq!(rails.news.said(), said, "{what}: said once");
                    assert_eq!(
                        rails.status().halted.as_deref(),
                        Some(&*met),
                        "{what}: the first surprise's"
                    );
                }
                None => {
                    assert_eq!(met, None, "{what}");
                    assert_eq!(rails.halted(), None, "{what}");
                }
            }
        }
        // No answer at all is no surprise.
        let rails = Rails::with_config(RailsConfig {
            max_sends: Some(10),
            ..RailsConfig::default()
        });
        assert_eq!(rails.record(&report(None)), None, "no answer");
        assert_eq!(rails.halted(), None, "no answer");
    }

    /// That the ceiling is per lifetime is the next test's: a second
    /// `Rails` over the same state starts at zero.
    #[test]
    fn the_ceiling_counts_every_method_and_halts_at_its_number() {
        let rails = Rails::with_config(RailsConfig {
            max_sends: Some(2),
            ..RailsConfig::default()
        });
        assert!(rails.record(&report(Some(200))).is_none());
        let second = SendReport {
            method: "HEAD",
            counted: false,
            ..report(Some(200))
        };
        assert!(
            rails
                .record(&second)
                .unwrap()
                .starts_with("ceiling: 2 of 2")
        );
        assert!(rails.halted().unwrap().contains("ceiling: 2 of 2"));
        assert!(rails.status().halted.unwrap().contains("ceiling"));
        assert_eq!(rails.status().sends, 2);
        // Said once, and never met again in the lifetime.
        let said = rails.news.said();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].starts_with("LIVE-TEST RAILS HALTED: ceiling: 2 of 2"),
            "{said:?}"
        );
        assert_eq!(rails.record(&report(Some(200))), None, "met once");
        assert_eq!(rails.news.said(), said, "said once");
        assert!(rails.halted().unwrap().contains("ceiling: 2 of 2"));
    }

    #[test]
    fn the_refresh_mark_persists_and_the_ceiling_does_not() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails.json");
        let config = RailsConfig {
            max_sends: Some(1),
            journal_path: None,
            state_path: Some(path.clone()),
            warnings: Vec::new(),
            daemon_artifact: None,
        };
        {
            let rails = Rails::with_config(config.clone());
            assert!(rails.mark_refresh_failed("u-a", "400 invalid_grant"));
            rails.record(&report(Some(429)));
            assert!(rails.halted().unwrap().contains("ceiling"));
        }
        {
            let rails = Rails::with_config(config.clone());
            assert_eq!(rails.halted(), None, "the ceiling is the lifetime's");
            assert_eq!(
                rails.refresh_failed("u-a").as_deref(),
                Some("400 invalid_grant")
            );
            assert_eq!(rails.status().sends, 0);
            rails.clear_refresh_failed("u-a");
        }
        {
            let rails = Rails::with_config(config.clone());
            assert_eq!(rails.halted(), None);
            assert_eq!(rails.refresh_failed("u-a"), None);
            assert!(!path.exists(), "an all-clear state removes the file");
            rails.record(&report(Some(200)));
            assert!(rails.halted().unwrap().contains("ceiling"));
        }
        let rails = Rails::with_config(config.clone());
        assert_eq!(rails.halted(), None, "ceiling trips never persist");
        // A write that fails is said as it fails, and the mark stands in
        // memory: a restart would not keep it.
        let blocker = temp.path().join("blocker");
        std::fs::write(&blocker, b"").unwrap();
        let rails = Rails::with_config(RailsConfig {
            state_path: Some(blocker.join("rails.json")),
            ..config
        });
        assert!(rails.mark_refresh_failed("u-a", "400 invalid_grant"));
        assert_eq!(
            rails.refresh_failed("u-a").as_deref(),
            Some("400 invalid_grant")
        );
        let said = rails.news.said();
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(
            said[0].starts_with("RAILS STATE NOT WRITTEN: ")
                && said[0].ends_with("; what a restart keeps differs from what this daemon holds"),
            "{said:?}"
        );
    }

    /// C83: the world's rails state is read strictly, once, before a
    /// lifetime builds its rails: no file is a clean start, a well-formed
    /// file is carried, and the rails hold what that read found, reading
    /// nothing again. A state the read refuses refuses the start, naming
    /// the cause and the store's remedy for it (fail closed, C24); which
    /// remedy for which failure, and its words, are the store's
    /// (`c83_a_rails_state_read_tells_a_failed_read_from_bytes_not_the_format`).
    #[test]
    fn c83_the_worlds_rails_state_is_read_strictly_once_before_a_lifetime() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().to_path_buf();
        let current = dir.join("rails.json");
        assert_eq!(read_state(&current), Ok(None), "no file is a clean start");
        std::fs::write(
            &current,
            r#"{"tripped":"429 on GET /stash","refresh_failed_by_id":{"u-a":"400"}}"#,
        )
        .unwrap();
        let read = read_state(&current).unwrap();
        let config = RailsConfig {
            state_path: Some(current.clone()),
            ..RailsConfig::default()
        };
        // The rails hold what the strict read found, and read nothing
        // again: the file spoiled after the read costs no mark.
        std::fs::write(&current, "{corrupt").unwrap();
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let rails = Rails::restored(config, clock.clone(), News::scratch(clock), read);
        assert_eq!(rails.halted(), None);
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        drop(rails);
        let err = read_state(&current).unwrap_err();
        let said = err.to_string();
        assert!(said.contains(&current.display().to_string()), "{said}");
        assert!(
            said.contains("the daemon does not start over rails state it cannot read"),
            "{said}"
        );
        assert!(said.ends_with(err.0.remedy()), "{said}");
    }

    /// The journal never carries a token or a body. Two things hold
    /// that, and both are held here. [`SendReport`] has no field for a
    /// token, a request header or a body, and the writer adds none: a
    /// line's keys are the report's. What the report's free fields do
    /// carry the writer copies whole — `path`, `rate`, `headers`,
    /// `shape` — so the exchange below is secret-bearing where a real
    /// one is (a query, the response's headers, a token response's
    /// body) and reaches the report the way the choke point builds one:
    /// through `url_path`, the two header snapshots and
    /// [`BlockShape::of`]. No sentinel may reach the journal's bytes.
    #[test]
    fn journal_writes_one_flushed_line_without_secrets() {
        use crate::ratelimit::{rate_limit_snapshot, response_headers_snapshot, url_path};
        use reqwest::header::{HeaderMap, HeaderValue};

        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("journal-test.jsonl");
        let rails = Rails::with_config(RailsConfig {
            journal_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        let rate = json!({ "X-Rate-Limit-Policy": "character-list-request-limit" });
        rails.record(&SendReport {
            rate: &rate,
            ..report(Some(200))
        });
        rails.record(&SendReport {
            status: None,
            error: Some("connection reset"),
            ok: false,
            ..report(None)
        });

        // A 403 on the token route whose every secret-capable part holds
        // a sentinel, beside the evidence the journal does keep.
        const SENTINELS: [&str; 5] = [
            "sentinel-code-7f3a",
            "sentinel-bearer-91c4",
            "sentinel-cookie-2be8",
            "sentinel-access-55d0",
            "sentinel-refresh-c6a1",
        ];
        let [code, bearer, cookie, access, refresh] = SENTINELS;
        let url = format!(
            "http://127.0.0.1:1/oauth/token?code={code}&refresh_token={refresh}&access_token={access}"
        );
        let mut response = HeaderMap::new();
        for (name, value) in [
            ("authorization", format!("Bearer {bearer}")),
            ("set-cookie", format!("POESESSID={cookie}; HttpOnly")),
            ("x-access-token", access.to_string()),
            ("x-rate-limit-policy", "token-request-limit".to_string()),
            ("retry-after", "7".to_string()),
            (
                "www-authenticate",
                "Bearer error=\"invalid_token\"".to_string(),
            ),
        ] {
            response.insert(name, HeaderValue::from_str(&value).unwrap());
        }
        let body = json!({ "access_token": access, "refresh_token": refresh, "server": "nginx" })
            .to_string();
        let url_path = url_path(&url);
        let rate = rate_limit_snapshot(&response);
        let headers = response_headers_snapshot(&response);
        rails.record(&SendReport {
            method: "POST",
            route: "oauth-token",
            url_path: &url_path,
            counted: true,
            rate: &rate,
            headers: &headers,
            verdict: Some(Verdict::of(403, &headers, Some(&body))),
            session_set: crate::ratelimit::sets_session(&response),
            ..report(Some(403))
        });
        // A 302 whose `Location` carries a sentinel in its user
        // information, its query and its fragment (C130): the target is
        // kept as origin and path, the rest only as marks.
        let mut redirect = HeaderMap::new();
        redirect.insert(
            "location",
            HeaderValue::from_str(&format!(
                "https://u:{cookie}@evil.example/cb?code={code}#access_token={access}"
            ))
            .unwrap(),
        );
        let headers = response_headers_snapshot(&redirect);
        rails.record(&SendReport {
            method: "POST",
            route: "oauth-token",
            url_path: &url_path,
            counted: true,
            headers: &headers,
            verdict: Some(Verdict::of(302, &headers, None)),
            ..report(Some(302))
        });

        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 5, "header plus four sends");
        assert_eq!(lines[0]["event"], "open");
        assert_eq!(lines[0]["clock"], "system");
        assert_eq!(
            lines[0]["contract"],
            acquisition_protocol::CONTRACT_REVISION
        );
        assert_eq!(lines[0]["daemon"], Value::Null, "no executable of its own");
        assert_eq!(lines[0]["pid"], std::process::id());
        assert_eq!(lines[1]["status"], 200);
        assert_eq!(
            lines[1]["rate"]["X-Rate-Limit-Policy"],
            "character-list-request-limit"
        );
        assert_eq!(lines[1]["counted"], true);
        assert_eq!(lines[2]["status"], Value::Null);
        assert_eq!(lines[2]["error"], "connection reset");
        assert!(lines[1]["ts"].as_str().unwrap().ends_with('Z'));

        // The evidence survives the reduction, so the scan below is not
        // passing over an emptied line.
        assert_eq!(lines[3]["path"], "/oauth/token");
        assert_eq!(lines[3]["shape"], "origin");
        // C218: the verdict's block beside its shape, on every landed
        // non-2xx and on no other line: GGG's own 403 (it names its policy
        // and its auth error) is none.
        assert_eq!(lines[3]["block"], false);
        assert_eq!(lines[4]["block"], false);
        assert_eq!(lines[1].get("block"), None, "a 2xx");
        assert_eq!(lines[2].get("block"), None, "a send that never landed");
        assert_eq!(lines[3]["rate"]["retry-after"], "7");
        assert_eq!(
            lines[3]["headers"]["x-rate-limit-policy"],
            "token-request-limit"
        );
        assert!(lines[3]["headers"]["www-authenticate"].is_string());
        // C205: the session the reply set is marked, its value nowhere.
        assert_eq!(lines[3]["session"], "set");
        assert_eq!(lines[1]["session"], Value::Null);
        assert_eq!(lines[4]["status"], 302);
        assert_eq!(
            lines[4]["headers"]["location"],
            "https://evil.example/cb?…#…"
        );

        // A line's keys are the report's: the writer names nothing else.
        const KEYS: [&str; 17] = [
            "ts", "start", "heard", "pid", "method", "route", "path", "status", "error", "ok",
            "counted", "rate", "wait_ms", "shape", "block", "headers", "session",
        ];
        for line in &lines[1..] {
            for key in line.as_object().unwrap().keys() {
                assert!(KEYS.contains(&key.as_str()), "journal names {key}: {line}");
            }
        }
        let lower = text.to_lowercase();
        for sentinel in SENTINELS {
            assert!(
                !lower.contains(sentinel),
                "journal leaked {sentinel}: {text}"
            );
        }
        for key in [
            "authorization",
            "cookie",
            "access_token",
            "refresh_token",
            "x-access-token",
            "body",
        ] {
            assert!(!lower.contains(key), "journal leaked {key}: {text}");
        }
    }

    /// A field of the state file this build does not know is a later
    /// build's: the daemon carries it through its own writes unchanged.
    #[test]
    fn a_later_builds_field_survives_this_daemons_writes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-later.json");
        std::fs::write(
            &path,
            r#"{"tripped":"429 on GET x","later_build_mark":{"cause":"a later halt"}}"#,
        )
        .unwrap();
        let later = |path: &std::path::Path| {
            let text = std::fs::read_to_string(path).unwrap();
            serde_json::from_str::<Value>(&text).unwrap()["later_build_mark"].clone()
        };
        let rails = Rails::with_config(RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        assert!(rails.mark_refresh_failed("u-a", "400"));
        assert_eq!(later(&path), json!({ "cause": "a later halt" }));
        rails.clear_refresh_failed("u-a");
        assert_eq!(
            later(&path),
            json!({ "cause": "a later halt" }),
            "the file holds the later field alone, and is kept"
        );
    }

    /// C211 (what a daemon remembers is filed under the id), with the
    /// owner's word on what an earlier build filed under a name: a
    /// `rails.json` whose dead-grant marks and closed routes are under
    /// account names marks no login dead and closes no route (a closure
    /// is the ladder's file's, C216), and its fields are written back as
    /// they were found, beside what this build files.
    #[test]
    fn c211_a_rails_file_filed_under_names_closes_no_route_and_marks_no_login_dead() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails.json");
        let far = 4_000_000_000_i64;
        std::fs::write(
            &path,
            format!(
                r#"{{"refresh_failed_by_account":{{"Alice#1":"400"}},"closed_routes":{{"stash@Alice#1":{{"invalid":5,"status":400,"closed_at":1,"cooldown_secs":60,"until":{far}}}}}}}"#
            ),
        )
        .unwrap();
        assert_eq!(
            read_state(&path).map(|state| state.is_some()),
            Ok(true),
            "the file starts a daemon"
        );
        let rails = Rails::with_config(RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        assert_eq!(rails.refresh_failed("Alice#1"), None);
        let status = rails.status();
        assert!(status.closures.is_empty(), "{status:?}");
        assert_eq!(rails.halted(), None);
        // this build's mark, under the id, joins the file; the earlier
        // build's fields ride as they were
        assert!(rails.mark_refresh_failed("u-a", "400 invalid_grant"));
        let written: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(written["refresh_failed_by_id"]["u-a"], "400 invalid_grant");
        assert_eq!(written["refresh_failed_by_account"]["Alice#1"], "400");
        assert_eq!(written["closed_routes"]["stash@Alice#1"]["until"], far);
        assert!(written.get("closed_routes_by_id").is_none(), "{written}");
    }

    /// C152 (the journal's path a field of its own; retired, its reason
    /// is this comment): the rails status names the configured journal by
    /// its path in a field of its own, apart from whether it was written
    /// and why not. `journal_path` is present whenever a journal is
    /// configured, written or not; `journal` is the path when the journal
    /// opened, the words of why not when it did not, and absent when
    /// journals are off; those words carry no path. A frontend that
    /// prints or redacts the journal's location reads the field, never
    /// the words: the diagnosis's redaction is held in the verbs crate's
    /// `tests/daemon.rs`, the CLI's rails line in its `tests/diagnose.rs`.
    /// A path held only inside error prose is one no reader can find, and
    /// a diagnosis from another shell pasted it whole.
    ///
    /// Here: the status names the configured journal by its path in a
    /// field of its own, whether or not it was written, and the words of
    /// a journal that could not be opened carry no path; the startup
    /// warning, the local log's, names it. An unopenable journal sits
    /// under a regular file, which no platform opens as a directory (a
    /// missing root directory is one a Windows user may create).
    #[test]
    fn c152_the_journal_is_reported_by_its_path_apart_from_whether_it_was_written() {
        let off = Rails::with_config(RailsConfig::default()).status();
        assert_eq!((off.journal, off.journal_path), (None, None));

        let temp = tempfile::tempdir().unwrap();
        let opened = temp.path().join("acq.jsonl");
        let status = Rails::with_config(RailsConfig {
            journal_path: Some(opened.clone()),
            ..RailsConfig::default()
        })
        .status();
        let path = opened.display().to_string();
        assert_eq!(
            (status.journal.as_deref(), status.journal_path.as_deref()),
            (Some(path.as_str()), Some(path.as_str()))
        );
        // A run directory that does not exist yet is made, so the run
        // keeps its evidence.
        let nested = temp.path().join("runs").join("first").join("acq.jsonl");
        let status = Rails::with_config(RailsConfig {
            journal_path: Some(nested.clone()),
            ..RailsConfig::default()
        })
        .status();
        assert!(nested.is_file(), "the journal's directory was not made");
        assert_eq!(status.journal, Some(nested.display().to_string()));

        let file = temp.path().join("not-a-dir");
        std::fs::write(&file, b"").unwrap();
        let unopenable = file.join("acq.jsonl");
        let rails = Rails::with_config(RailsConfig {
            journal_path: Some(unopenable.clone()),
            ..RailsConfig::default()
        });
        let status = rails.status();
        let path = unopenable.display().to_string();
        assert_eq!(status.journal_path.as_deref(), Some(path.as_str()));
        let words = status.journal.unwrap();
        assert!(
            words.starts_with("NOT WRITTEN — could not be opened: "),
            "{words}"
        );
        assert!(
            !words.contains(&file.display().to_string()),
            "the failure's words name no path: {words}"
        );
        let warnings = rails.startup_warnings();
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].starts_with(&format!("journal {path} could not be opened: ")),
            "{warnings:?}"
        );

        // A relative `ACQ_JOURNAL` is reported absolute, against the
        // working directory the daemon opens it in; off and unset are as
        // before.
        let default = temp.path().join("default.jsonl");
        let relative = journal_path_from(Some("private-runs/sends.jsonl"), &default).unwrap();
        assert!(relative.is_absolute(), "{}", relative.display());
        assert_eq!(
            relative,
            std::env::current_dir()
                .unwrap()
                .join("private-runs")
                .join("sends.jsonl")
        );
        assert_eq!(journal_path_from(Some("0"), &default), None);
        assert_eq!(journal_path_from(Some(" "), &default), None);
        assert_eq!(journal_path_from(None, &default), Some(default.clone()));
    }

    #[test]
    fn zero_ceiling_refuses_before_the_first_send() {
        let rails = Rails::with_config(RailsConfig {
            max_sends: Some(0),
            ..RailsConfig::default()
        });
        assert!(rails.halted().unwrap().contains("0 sends"));
    }

    #[test]
    fn iso_timestamp_is_the_utc_instant_to_the_millisecond() {
        let at = |secs: u64, millis: u64| UNIX_EPOCH + Duration::from_millis(secs * 1000 + millis);
        assert_eq!(iso_utc(at(0, 0)), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_utc(at(1_700_000_000, 123)), "2023-11-14T22:13:20.123Z");
        // A leap day, and the last second before a year turns.
        assert_eq!(iso_utc(at(1_709_164_800, 0)), "2024-02-29T00:00:00.000Z");
        assert_eq!(iso_utc(at(1_735_689_599, 999)), "2024-12-31T23:59:59.999Z");
        // The calendar's century terms: the last day of a 400-year era, a
        // century that is no leap year, and the day after it.
        assert_eq!(iso_utc(at(951_782_400, 0)), "2000-02-29T00:00:00.000Z");
        assert_eq!(iso_utc(at(4_107_456_000, 0)), "2100-02-28T00:00:00.000Z");
        assert_eq!(iso_utc(at(4_107_542_400, 0)), "2100-03-01T00:00:00.000Z");
    }
}
