//! The rails: the stops and the record around every send. The tripwire
//! and the send ceiling are armed for a live run (the live-run skill's
//! rule); the rest hold every daemon.
//!
//! The rails never add a send and never delay a halt; they only refuse or
//! record. `ChokePoint` consults them immediately before acquiring any gate
//! permit and reports every completed exchange to them afterward.
//!
//! - **Tripwire** (`ACQ_TRIPWIRE=1`, ladder-only): the first landed 429 on
//!   any route — HEAD and token included — or any 401/403/503 halts every later
//!   send until an explicit `reset_tripwire`. Persisted per provider so a
//!   respawned daemon stays tripped — in the world
//!   (`<root>/<provider>/rails.json`, C83), where a reboot cannot clear
//!   it; the daemon reads it strictly before the rails are built
//!   ([`verify_state`]) and refuses to start over a state it cannot carry.
//! - **Dead-token stop** (C24, every daemon, tripwire on or off): a 4xx
//!   other than 429 that is not a block on a `refresh_token` grant marks
//!   the account refresh-failed; later refreshes fail fast without
//!   sending until login or logout. The mark persists across restarts in
//!   the same file, and no reset clears it.
//! - **Cloudflare block mark** (C129, every daemon, tripwire on or off):
//!   a landed 4xx that is not GGG's ([`Verdict::of`]) refuses every later
//!   send until `reset_tripwire`. The mark carries the status, method,
//!   route and time, never a body or another header, and persists in the
//!   same file, loaded whatever the tripwire says.
//! - **Closed routes** (C190, every daemon, tripwire on or off): a run of
//!   five invalid answers on one route (an endpoint key, `stash@<account id>`)
//!   closes it for a cooldown. An invalid answer is a landed GET's or
//!   POST's 4xx other than 401, 403 and 429 that is not a block; a HEAD
//!   counts for nothing (a failed probe closes its route already), and so
//!   does every other answer, while any 2xx ends the run and reopens the
//!   route. The choke point reads a closure as a hold
//!   ([`Rails::closed_for`]): its jobs wait, and the first send after the
//!   cooldown is the trial. A trial answered invalid closes the route again
//!   for twice as long, to a cap of an hour, where it stays: one trial an
//!   hour while jobs wait, and no closure waits for a person, though
//!   `reset_tripwire` opens every one. Persisted in the same file with its
//!   time, so a restart spends no second run; the run before a closure is
//!   the lifetime's. Each close and reopen is announced for the daemon log.
//! - **Unreachable origin** (C129, every daemon, tripwire on or off): a
//!   landed 5xx that is Cloudflare's, by its status alone (520–527, 530)
//!   or by its own page ([`Verdict::of`]), Cloudflare answering for an
//!   origin it cannot reach, refuses every
//!   later send for the rest of this daemon lifetime. Never persisted: a
//!   restart or `reset_tripwire` clears it.
//! - **Send ceiling** (`ACQ_MAX_SENDS=<n>`, ladder-only): after `n` real
//!   sends in this daemon lifetime the daemon halts with cause `ceiling`.
//!   Per-lifetime and never persisted.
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
//! - Misunderstood values (`ACQ_TRIPWIRE=maybe`, `ACQ_MAX_SENDS=ten`) are
//!   logged at startup as `RAILS CONFIG` errors and the rail stays off; a
//!   persisted trip is honored only by a daemon started with the tripwire.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! # Rulings held here
//!
//! - **C25** (a halt leaves jobs waiting): the dispatcher does not pick a
//!   network job while halted, a job that finds the halt after being
//!   picked gives its key back, and `reset-tripwire` wakes the queue. A
//!   halted daemon's successor holds the queue only under a persisted
//!   halt: the block mark, which every daemon honours, or a trip, which
//!   only a daemon started with the tripwire honours. The ceiling and the
//!   unreachable origin are per lifetime, so a queue they halted resumes
//!   under the next daemon — `acq jobs` and `acq cancel` before
//!   respawning.

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use acquisition_protocol::status::RailsStatus;

use crate::ratelimit::{Clock, SystemClock};

use acquisition_protocol::status::ClosedRoute;
use acquisition_store::world::{RailsState, RouteClosure};
use serde_json::{Value, json};

/// How the rails are configured for one daemon lifetime.
#[derive(Clone, Debug, Default)]
pub struct RailsConfig {
    pub tripwire: bool,
    pub max_sends: Option<u64>,
    pub journal_path: Option<PathBuf>,
    /// Where the tripwire and refresh-failed marks persist. `None` keeps
    /// them in memory only (tests).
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

impl RailsConfig {
    /// Read the environment. `state_path` is where the tripwire and
    /// refresh-failed marks persist — the world's `rails.json` for the
    /// provider (C83) — and `default_journal` where the journal goes
    /// when `ACQ_JOURNAL` says nothing.
    pub fn from_env(state_path: &Path, default_journal: &Path) -> RailsConfig {
        let mut warnings = Vec::new();
        let tripwire = match std::env::var("ACQ_TRIPWIRE") {
            Ok(v) if matches!(v.trim(), "1" | "true" | "yes" | "on") => true,
            Ok(v) if matches!(v.trim(), "" | "0" | "false" | "no" | "off") => false,
            Ok(v) => {
                warnings.push(format!(
                    "ACQ_TRIPWIRE={v:?} not understood; tripwire is OFF"
                ));
                false
            }
            Err(_) => false,
        };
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
            tripwire,
            max_sends,
            journal_path,
            state_path,
            warnings,
            daemon_artifact: None,
        }
    }
}

/// What persists across daemon restarts. Only violation-class trips, the
/// Cloudflare block mark and the refresh-failed mark; the ceiling is per
/// lifetime by decision. The format is the store's, shared with the
/// offline reset, which links no daemon (C1).
type Persisted = RailsState;

/// Why the world's rails state could not be carried into this lifetime.
/// The daemon refuses to start on it (fail closed: a persisted trip must
/// never be absent from a lifetime); the message names the remedy — with
/// no daemon running, `acq daemon reset-tripwire` removes the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateError(pub String);

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} — the daemon does not start over rails state it cannot carry; with no daemon running, `acq daemon reset-tripwire` clears it (a file or an empty directory; anything else it names for removal by hand)",
            self.0
        )
    }
}

impl std::error::Error for StateError {}

/// The persisted state at `path`, read strictly: `None` when there is no
/// file, an error when there is one that cannot be read or parsed. The
/// daemon calls this before the rails are built, and refuses to start on
/// an error (fail closed); [`Rails::with_config`] itself reads leniently,
/// for the harness and the tests.
pub fn verify_state(path: &Path) -> Result<Option<()>, StateError> {
    match std::fs::read_to_string(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(StateError(format!(
            "rails: the world's state {} could not be read ({e})",
            path.display()
        ))),
        Ok(text) => serde_json::from_str::<Persisted>(&text)
            .map(|_| Some(()))
            .map_err(|e| {
                StateError(format!(
                    "rails: the world's state {} is not readable ({e})",
                    path.display()
                ))
            }),
    }
}

#[derive(Debug, Default)]
struct State {
    /// Violation/Cloudflare trip cause (persisted).
    tripped: Option<String>,
    /// A persisted ladder trip this daemon does not honour (it runs
    /// without the tripwire): held only to be written back unchanged, so
    /// its own writes never erase the ladder's state. A reset clears it
    /// with the trip.
    dormant_trip: Option<String>,
    /// C129: Cloudflare answered in GGG's place (persisted, honoured with
    /// the tripwire on or off).
    blocked: Option<String>,
    /// C129: Cloudflare could not reach GGG (this lifetime only, never
    /// persisted; `reset_tripwire` clears it).
    unreachable: Option<String>,
    /// Ceiling trip cause (this lifetime only).
    ceiling_tripped: Option<String>,
    /// C133: the daemon is on its way out (this lifetime only, never
    /// persisted, and no reset clears it).
    stopping: bool,
    /// Accounts whose refresh grant the provider rejected, by the
    /// account's id (C211, what a daemon remembers is filed under the
    /// id), each with its cause (persisted).
    refresh_failed: HashMap<String, String>,
    /// C190: per endpoint key, the invalid answers in a row since its last
    /// 2xx, this lifetime's alone.
    runs: HashMap<String, u32>,
    /// C190: the routes a run closed, by endpoint key (persisted).
    closed: std::collections::BTreeMap<String, RouteClosure>,
    /// C190: closes and reopens nobody has logged yet, in order; drained
    /// by the daemon's `announce_trip`.
    route_news: Vec<String>,
    /// The state file's fields this build does not know: held only to be
    /// written back unchanged, so a later build's state survives this
    /// daemon's writes as the ladder's trip does.
    unknown: std::collections::BTreeMap<String, Value>,
    sends: u64,
    /// A trip nobody has logged yet; drained by the daemon's `announce_trip`.
    unannounced: Option<String>,
    /// Writes of the persisted state that failed, nobody has logged yet;
    /// drained by the daemon's `announce_trip` as the trip is.
    unwritten: Vec<String>,
}

/// What a non-2xx body looked like: evidence [`Verdict::of`] weighs, and
/// the journal's `shape`. A `Cloudflare` page in an answer with no GGG
/// policy header is a block or an unreachable origin (C129); an `Origin`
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

    /// The phrase that goes in error text, the trip cause, and the journal.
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
    /// marker). It halts this daemon lifetime and leaves no mark. GGG's
    /// origin 5xx (N35's openresty page) carries no marker and is no halt.
    pub unreachable: bool,
}

impl Verdict {
    pub fn of(status: u16, headers: &Value, body: Option<&str>) -> Verdict {
        let shape = body.map_or(BlockShape::Unclassified, BlockShape::of);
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
    /// Null. A HEAD has no body, so for a failed probe this is the evidence.
    pub headers: &'a Value,
    /// For a landed non-2xx, what the body looked like; `None` for a 2xx
    /// and for a send that never landed.
    pub shape: Option<BlockShape>,
    /// C129: the choke point judged this response Cloudflare's in GGG's
    /// place ([`Verdict`]); recording it sets the block mark.
    pub block: bool,
    /// C129: Cloudflare could not reach GGG ([`Verdict`]); recording it
    /// halts this daemon lifetime.
    pub unreachable: bool,
    /// How long the send was held before it reached the transport: from
    /// the moment it was ready (a job picked by the dispatcher, a token
    /// refresh entering the choke) to dispatch, on the monotonic clock.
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
}

impl Rails {
    /// Everything off and nothing persisted: the default for unit tests.
    pub fn disabled() -> Rails {
        Rails::with_config(RailsConfig::default())
    }

    pub fn with_config(config: RailsConfig) -> Rails {
        Rails::with_config_and_clock(config, Arc::new(SystemClock))
    }

    pub(crate) fn with_config_and_clock(config: RailsConfig, clock: Arc<dyn Clock>) -> Rails {
        let mut state = State::default();
        if let Some(path) = &config.state_path
            && let Ok(text) = std::fs::read_to_string(path)
            && let Ok(persisted) = serde_json::from_str::<Persisted>(&text)
        {
            // A persisted trip belongs to the tripwire: a daemon started
            // without it (the post-baseline default) neither honors nor
            // deletes it, and writes it back unchanged with its own marks.
            // The refresh-failed mark is product behavior (C24: a
            // rejected grant is terminal) and is honored by every daemon.
            if config.tripwire {
                state.tripped = persisted.tripped;
            } else {
                state.dormant_trip = persisted.tripped;
            }
            // The block mark is product behaviour (C129): every daemon
            // honours it.
            state.blocked = persisted.blocked;
            state.refresh_failed = persisted.refresh_failed_by_id;
            // C190: a closed route holds every daemon, as the block mark does.
            state.closed = persisted.closed_routes;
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

    /// Why a send must be refused right now, if it must. Consulted before
    /// any gate permit is acquired. A persisted cause is named before the
    /// lifetime's, as in [`Rails::status`]: a Cloudflare 503 with the
    /// tripwire on sets both the unreachable-origin halt and a trip, and
    /// the halt's "a restart clears it" would be untrue of the trip. A
    /// ceiling met beside another halt is named with it: `reset-tripwire`
    /// lifts the others and never the ceiling, so a remedy that names the
    /// reset alone would be untrue of it.
    pub fn halted(&self) -> Option<String> {
        let s = self.state.lock().unwrap();
        let ceiling = self.ceiling_met(&s);
        let with_ceiling = |words: String| match &ceiling {
            Some(ceiling) => format!("{words}; and {ceiling}, which a reset does not lift"),
            None => words,
        };
        if let Some(cause) = &s.blocked {
            return Some(with_ceiling(format!("halted: {cause}; {BLOCK_REMEDY}")));
        }
        if let Some(cause) = &s.tripped {
            return Some(with_ceiling(format!("halted by live-test rails: {cause}")));
        }
        if let Some(cause) = &s.unreachable {
            return Some(match &ceiling {
                Some(ceiling) => format!(
                    "halted: {cause}; and {ceiling}; nothing more is sent this daemon lifetime, and only a restart clears both"
                ),
                None => format!("halted: {cause}; {UNREACHABLE_REMEDY}"),
            });
        }
        if let Some(cause) = ceiling {
            return Some(format!("halted by live-test rails: {cause}"));
        }
        s.stopping.then(|| STOPPING.to_string())
    }

    /// C190: how long `route`'s closure holds a send on it yet, on the
    /// wall clock; `None` when it is open, or its trial is due.
    pub fn closed_for(&self, route: &str) -> Option<Duration> {
        let s = self.state.lock().unwrap();
        let until = s.closed.get(route)?.until;
        let until = UNIX_EPOCH + Duration::from_secs(until.max(0) as u64);
        until
            .duration_since(self.clock.wall())
            .ok()
            .filter(|left| !left.is_zero())
    }

    /// C190: the closes and reopens not logged yet, once.
    pub fn take_route_news(&self) -> Vec<String> {
        std::mem::take(&mut self.state.lock().unwrap().route_news)
    }

    /// C133: the daemon's exit has begun. From here the choke point admits
    /// nothing more, as under any halt, so a job parked before its send is
    /// turned away to waiting (C25) and what is already on the wire lands.
    /// Held for the rest of the lifetime: `reset-tripwire` does not lift
    /// it and nothing persists it. It is the choke point's alone: the
    /// status's `halted` never carries it (its words name a remedy, and
    /// an exit has none), and the status's `stopping` is the daemon's to
    /// say, from its one predicate, which also holds the idle exit's
    /// claim before this flag is set (`Daemon::stopping`).
    pub fn begin_stopping(&self) {
        self.state.lock().unwrap().stopping = true;
    }

    /// The ceiling holds on the count, not on a flag a reset could clear:
    /// a flag would let `reset-tripwire` on a daemon past its ceiling send
    /// one more per reset. The lifetime's bound is the lifetime's; only
    /// the next daemon starts fresh.
    fn ceiling_met(&self, s: &State) -> Option<String> {
        let max = self.config.max_sends?;
        if max == 0 {
            return Some("ceiling: 0 sends allowed".to_string());
        }
        (s.sends >= max).then(|| {
            s.ceiling_tripped.clone().unwrap_or_else(|| {
                format!(
                    "ceiling: {} of {max} sends used this daemon lifetime",
                    s.sends
                )
            })
        })
    }

    /// Journal the exchange, count it toward the ceiling, set the block
    /// mark on a block (C129), and trip on a violation or
    /// Cloudflare-shaped status when the tripwire is enabled. Returns the
    /// cause if this report halted anything. The choke point calls this
    /// while the send's permit is still held, so no send admitted after
    /// the block has landed can pass the halt check.
    pub fn record(&self, report: &SendReport<'_>) -> Option<String> {
        self.record_send(report).halted
    }

    /// [`Rails::record`], with the closure this report made on its route
    /// (C190), for the job whose answer it was.
    pub(crate) fn record_send(&self, report: &SendReport<'_>) -> Recorded {
        self.journal_line(report);
        let mut s = self.state.lock().unwrap();
        s.sends = s.sends.saturating_add(1);
        let closed = self.judge_route(&mut s, report);
        let halted = self.record_halts(&mut s, report);
        Recorded { halted, closed }
    }

    /// C190: one answer's part in its route's run. See the module doc.
    fn judge_route(&self, s: &mut State, report: &SendReport<'_>) -> Option<RouteClosure> {
        let answer = route_answer(report)?;
        let route = report.route;
        let now = wall_secs(self.clock.wall());
        if answer == RouteAnswer::Valid {
            s.runs.remove(route);
            if let Some(closure) = s.closed.remove(route) {
                self.persist_locked(s);
                s.route_news.push(format!(
                    "ROUTE REOPENED at {}: {route} answered {} to the trial after {} invalid answers in a row; {RELIST}",
                    iso_utc(self.clock.wall()),
                    report.status.unwrap_or_default(),
                    closure.invalid
                ));
            }
            return None;
        }
        let status = report.status.unwrap_or_default();
        let run = {
            let run = s.runs.entry(route.to_string()).or_default();
            *run = run.saturating_add(1);
            *run
        };
        let closure = match s.closed.get(route) {
            // Landed while the route was closed: counted, nothing more.
            Some(held) if held.until > now => return None,
            // The trial failed: closed again for twice as long, to the cap,
            // where it stays.
            Some(held) => {
                let cooldown = held
                    .cooldown_secs
                    .saturating_mul(2)
                    .min(LONGEST_COOLDOWN.as_secs());
                RouteClosure {
                    invalid: held.invalid.saturating_add(1),
                    status,
                    closed_at: now,
                    cooldown_secs: cooldown,
                    until: now.saturating_add(cooldown as i64),
                }
            }
            None if run >= RUN_TO_CLOSE => RouteClosure {
                invalid: run,
                status,
                closed_at: now,
                cooldown_secs: FIRST_COOLDOWN.as_secs(),
                until: now.saturating_add(FIRST_COOLDOWN.as_secs() as i64),
            },
            None => return None,
        };
        s.route_news.push(format!(
            "ROUTE CLOSED at {}: {}",
            iso_utc(self.clock.wall()),
            closure_words(route, &closure)
        ));
        s.closed.insert(route.to_string(), closure.clone());
        self.persist_locked(s);
        Some(closure)
    }

    /// The halts one report sets: the block mark, the unreachable origin,
    /// the tripwire's trip and the ceiling.
    fn record_halts(&self, s: &mut State, report: &SendReport<'_>) -> Option<String> {
        let mut newly = None;
        if report.block && s.blocked.is_none() {
            let cause = self.cloudflare_cause("Cloudflare answered in GGG's place", report);
            s.blocked = Some(cause.clone());
            self.persist_locked(s);
            newly = Some(cause);
        }
        if report.unreachable && s.unreachable.is_none() {
            // Held in memory alone, so the next daemon starts clear.
            let cause = self.cloudflare_cause("Cloudflare could not reach GGG", report);
            s.unreachable = Some(cause.clone());
            newly.get_or_insert(cause);
        }
        if self.config.tripwire && s.tripped.is_none() {
            let cause = match report.status {
                Some(429) => Some(format!(
                    "429 on {} {} (rate headers {})",
                    report.method, report.url_path, report.rate
                )),
                // A 403 that names its own cause (`WWW-Authenticate` with
                // `insufficient_scope`, an invalid token…) is an auth
                // error, not a block; say what the server said.
                Some(403) if report.headers.get("www-authenticate").is_some() => Some(format!(
                    "403 on {} {} — auth error: {}",
                    report.method, report.url_path, report.headers["www-authenticate"]
                )),
                // A HEAD has no body to classify; say so rather than
                // reporting an "unclassified body", and carry the headers.
                Some(status @ (403 | 503)) if report.method == "HEAD" => Some(format!(
                    "{status} on HEAD {} — no body to classify (HEAD); response headers {}",
                    report.url_path, report.headers
                )),
                Some(status @ (403 | 503)) => Some(format!(
                    "{status} on {} {} — {}{}",
                    report.method,
                    report.url_path,
                    report.shape.unwrap_or(BlockShape::Unclassified).describe(),
                    if report.headers.is_null() {
                        String::new()
                    } else {
                        format!("; response headers {}", report.headers)
                    }
                )),
                // An unauthorized request repeating on a timer (a token the
                // daemon wrongly believes valid) is not a violation, but it
                // is traffic GGG should never see twice.
                Some(401) => Some(format!(
                    "401 on {} {} — token rejected",
                    report.method, report.url_path
                )),
                _ => None,
            };
            if let Some(cause) = cause {
                s.tripped = Some(cause.clone());
                newly.get_or_insert(cause);
                self.persist_locked(s);
            }
        }
        if let Some(max) = self.config.max_sends
            && s.sends >= max
            && s.ceiling_tripped.is_none()
        {
            let cause = format!(
                "ceiling: {} of {max} sends used this daemon lifetime",
                s.sends
            );
            s.ceiling_tripped = Some(cause.clone());
            if newly.is_none() {
                newly = Some(cause);
            }
        }
        if let Some(cause) = &newly
            && s.unannounced.is_none()
        {
            s.unannounced = Some(cause.clone());
        }
        newly
    }

    /// A C129 halt's cause: `what` (the prefix the CLI and the daemon's
    /// announcement read), then the status, method, route and time. Never
    /// a body or a header value, for the block mark's is written to disk.
    fn cloudflare_cause(&self, what: &str, report: &SendReport<'_>) -> String {
        format!(
            "{what}: {} on {} {} at {}",
            report
                .status
                .map_or_else(|| "no status".to_string(), |status| status.to_string()),
            report.method,
            report.route,
            iso_utc(self.clock.wall())
        )
    }

    /// The most recent trip that has not been logged yet, once.
    pub fn take_unannounced_trip(&self) -> Option<String> {
        self.state.lock().unwrap().unannounced.take()
    }

    /// The failed writes of the persisted state not logged yet, once.
    pub fn take_unwritten(&self) -> Vec<String> {
        std::mem::take(&mut self.state.lock().unwrap().unwritten)
    }

    /// Clear the violation trip (honoured or dormant), the block mark
    /// (C129: the explicit verb is `reset-tripwire`) and the lifetime's
    /// unreachable-origin halt; the persisted ones are what
    /// [`RailsState::reset`] clears offline. A met ceiling stands
    /// (`ceiling_met`): it is the lifetime's. The refresh-failed mark is
    /// not a trip; it clears on login or logout. A halt nobody announced
    /// is forgotten with it: its cause is no longer current, and held, it
    /// would hide the next halt's (`record` queues one at a time).
    ///
    /// The reset is written before it is made: a write that fails leaves
    /// every halt standing, in memory as on disk, and is the error.
    pub fn reset_tripwire(&self) -> Result<(), String> {
        let mut s = self.state.lock().unwrap();
        self.write(&Persisted {
            tripped: None,
            blocked: None,
            closed_routes: Default::default(),
            ..Self::persisted(&s)
        })?;
        // C190: the verb opens every closed route, said as each opens.
        let at = iso_utc(self.clock.wall());
        let opened: Vec<String> = s
            .closed
            .iter()
            .map(|(route, closure)| {
                format!(
                    "ROUTE REOPENED at {at}: {route} by `reset-tripwire`, after {} invalid answers in a row; {RELIST}",
                    closure.invalid
                )
            })
            .collect();
        s.route_news.extend(opened);
        s.closed.clear();
        s.runs.clear();
        s.tripped = None;
        s.dormant_trip = None;
        s.blocked = None;
        s.unreachable = None;
        s.ceiling_tripped = None;
        s.unannounced = None;
        Ok(())
    }

    /// Active only with the tripwire. Returns whether the mark was set.
    /// `cause` is persisted to disk: callers pass a status and a fixed
    /// reason, never a response body (`AGENTS.md` invariant 5). Not gated on
    /// the tripwire: a rejected `refresh_token` grant is terminal by
    /// decision (C24), so this is product behavior
    /// rather than a ladder rail. Returns whether the mark was newly set.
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

    /// The rails' part of the status. `stopping` is false here: the
    /// daemon says it, from a predicate the rails never see
    /// (`Daemon::rails_status`).
    pub fn status(&self) -> RailsStatus {
        let s = self.state.lock().unwrap();
        RailsStatus {
            tripwire_enabled: self.config.tripwire,
            // What a restart keeps first (the block mark, the trip), so
            // the words a frontend prints for the cause are true of every
            // halt held.
            halted: s
                .blocked
                .clone()
                .or_else(|| s.tripped.clone())
                .or_else(|| s.unreachable.clone())
                .or_else(|| self.ceiling_met(&s)),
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
            closed_routes: s
                .closed
                .iter()
                .map(|(route, closure)| ClosedRoute {
                    route: route.clone(),
                    invalid: closure.invalid,
                    status: closure.status,
                    closed_at: closure.closed_at,
                    cooldown_secs: closure.cooldown_secs,
                    until: closure.until,
                })
                .collect(),
        }
    }

    /// Write what persists. A write that fails is held for the daemon's
    /// error log (`take_unwritten`): this lifetime keeps what it marked,
    /// and a restart would not.
    fn persist_locked(&self, s: &mut State) {
        if let Err(error) = self.write(&Self::persisted(s)) {
            s.unwritten.push(format!(
                "{error}; what a restart keeps differs from what this daemon holds"
            ));
        }
    }

    fn persisted(s: &State) -> Persisted {
        Persisted {
            tripped: s.tripped.clone().or_else(|| s.dormant_trip.clone()),
            blocked: s.blocked.clone(),
            refresh_failed_by_id: s.refresh_failed.clone(),
            closed_routes: s.closed.clone(),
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
    /// - `ts` (the clock's wall face, UTC to the millisecond), `pid`,
    ///   `method`, `path`, `status` (`null` for a send that never landed),
    ///   `error` (a transport failure's words), `ok` and `counted`;
    /// - `route`, the limiter's endpoint key, so the journal names the
    ///   account of every send by its id (C211): `stash@<account id>`,
    ///   `oauth-token` for the account-blind token endpoint, a realm other
    ///   than pc as a suffix (`stash-list/xbox@<account id>`);
    /// - `rate`, the `X-Rate-Limit-*` and `Retry-After` headers;
    /// - `wait_ms`, how long the send was held from ready to dispatch;
    /// - for a landed non-2xx, `shape` ([`BlockShape::as_str`]) and
    ///   `headers`, those `response_headers_snapshot` keeps: for a failed
    ///   HEAD probe, the whole of the evidence;
    /// - `"session": "set"` where the reply set GGG's session, never its
    ///   value (C205).
    ///
    /// No token and no body is ever written.
    fn journal_line(&self, report: &SendReport<'_>) {
        let mut guard = self.journal.lock().unwrap();
        let Some(file) = guard.as_mut() else { return };
        let line = json!({
            "ts": iso_utc(self.clock.wall()),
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
        if let Some(shape) = report.shape {
            line["shape"] = Value::String(shape.as_str().to_string());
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

/// C190: the invalid answers in a row that close a route.
pub(crate) const RUN_TO_CLOSE: u32 = 5;
/// C190: a route's first closure; each failed trial doubles it.
pub(crate) const FIRST_COOLDOWN: Duration = Duration::from_secs(60);
/// C190: the cap: a trial that fails after it closes the route for as
/// long again, one trial an hour while jobs wait.
pub(crate) const LONGEST_COOLDOWN: Duration = Duration::from_secs(3600);

/// C190: what a closure leaves to do once the route reopens.
pub(crate) const RELIST: &str =
    "list the league again: what was fetched just before the closure may be older than GGG's state";

/// What one report did, for the choke point: the halt it set, and the
/// closure it made on its route (C190).
pub(crate) struct Recorded {
    pub(crate) halted: Option<String>,
    pub(crate) closed: Option<RouteClosure>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RouteAnswer {
    Valid,
    Invalid,
}

/// C190: a landed GET's or POST's 2xx ends a run; its 4xx other than 401,
/// 403 and 429 that is not a block extends it; nothing else counts, a HEAD
/// included.
fn route_answer(report: &SendReport<'_>) -> Option<RouteAnswer> {
    if report.method == "HEAD" {
        return None;
    }
    match report.status? {
        200..=299 => Some(RouteAnswer::Valid),
        401 | 403 | 429 => None,
        400..=499 if !report.block => Some(RouteAnswer::Invalid),
        _ => None,
    }
}

/// Unix seconds of `at`, rounded up: a closure computed from it lasts at
/// least its cooldown.
fn wall_secs(at: SystemTime) -> i64 {
    let since = at.duration_since(UNIX_EPOCH).unwrap_or_default();
    let secs = since.as_secs() + u64::from(since.subsec_nanos() > 0);
    i64::try_from(secs).unwrap_or(i64::MAX)
}

/// C190: a closure `closure` made on `route`, in the words its log line
/// and the failure of the job whose answer made it carry: the run, the
/// cooldown and when the trial goes.
pub(crate) fn closure_words(route: &str, closure: &RouteClosure) -> String {
    let made = if closure.invalid > RUN_TO_CLOSE {
        format!(
            "the trial after its closure was answered {} too, {} invalid answers in a row",
            closure.status, closure.invalid
        )
    } else {
        format!(
            "{} invalid answers in a row, the last {}",
            closure.invalid, closure.status
        )
    };
    format!(
        "{route} closed after {made}: for {} s, and one waiting job goes as the trial at {}; {RELIST} once it reopens",
        closure.cooldown_secs,
        iso_utc(UNIX_EPOCH + Duration::from_secs(closure.until.max(0) as u64))
    )
}

/// The exit's halt, in the words a turned-away job's log line carries.
pub(crate) const STOPPING: &str = "halted: the daemon is stopping";

/// What lifts a block's halt, in the halt's own words.
pub(crate) const BLOCK_REMEDY: &str =
    "nothing more is sent until `acq daemon reset-tripwire` clears the mark";

/// What lifts the unreachable-origin halt, in the halt's own words.
pub(crate) const UNREACHABLE_REMEDY: &str =
    "nothing more is sent this daemon lifetime; `acq daemon reset-tripwire` or a restart clears it";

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
    /// GGG's and no block (C129), which is what `block: false` claims.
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
            shape: None,
            block: false,
            unreachable: false,
            headers: if status == Some(429) {
                &GGG_429
            } else {
                &Value::Null
            },
            wait: Duration::ZERO,
            session_set: false,
        }
    }

    /// C190, answer by answer on one route (an endpoint key): what counts
    /// toward a run and what ends one, the close at the fifth, the hold,
    /// the trial and its doubling to the cap of an hour, where it stays,
    /// the reset that opens it, and every close and reopen said for the
    /// log. The clock moves; nothing sleeps.
    #[test]
    fn c190_a_run_of_invalid_answers_closes_a_route_until_a_trial_reopens_it() {
        use crate::testing::ParkingClock;
        const ROUTE: &str = "stash@u-a";
        let clock = Arc::new(ParkingClock::new());
        let rails = Rails::with_config_and_clock(RailsConfig::default(), clock.clone());
        let on = |method: &'static str, status: Option<u16>| SendReport {
            method,
            route: ROUTE,
            url_path: "/stash/Standard/t1",
            ..report(status)
        };
        // Cloudflare's block on a status that would count were it GGG's.
        let block = SendReport {
            block: true,
            ..on("GET", Some(400))
        };
        let closes = |sent: SendReport<'_>| rails.record_send(&sent).closed;
        let held = || rails.closed_for(ROUTE);
        // A 2xx ends a run: four, a 200, four more close nothing.
        for _ in 0..4 {
            assert_eq!(closes(on("GET", Some(400))), None);
        }
        assert_eq!(closes(on("GET", Some(200))), None);
        for _ in 0..4 {
            assert_eq!(closes(on("GET", Some(400))), None);
        }
        // Answers that count for nothing and end nothing: GGG's 401, 403
        // and 429, a 3xx, a 5xx, a send that never landed, a HEAD's 400
        // and a HEAD's 200, and Cloudflare's block (which halts, C129).
        for (what, sent) in [
            ("401", on("GET", Some(401))),
            ("403", on("GET", Some(403))),
            ("429", on("GET", Some(429))),
            ("307", on("GET", Some(307))),
            ("503", on("GET", Some(503))),
            ("lost", on("GET", None)),
            ("HEAD 400", on("HEAD", Some(400))),
            ("HEAD 200", on("HEAD", Some(200))),
        ] {
            assert_eq!(closes(sent), None, "{what}");
            assert_eq!(held(), None, "{what}");
        }
        // The run stands at four, and the block's 400 is no fifth.
        let blocked = rails.record_send(&block);
        assert!(blocked.halted.is_some(), "a block halts");
        assert_eq!(blocked.closed, None, "a block is no invalid answer");
        assert_eq!(held(), None, "a block");
        rails.reset_tripwire().unwrap();
        // The reset forgot the run of four: four 400s and a 404 (which
        // counts) close it at the fifth, for a minute.
        for _ in 0..4 {
            assert_eq!(closes(on("GET", Some(400))), None);
        }
        let closure = closes(on("POST", Some(404))).expect("the fifth closes");
        assert_eq!(
            (closure.invalid, closure.status, closure.cooldown_secs),
            (5, 404, 60)
        );
        assert_eq!(held(), Some(Duration::from_secs(60)));
        assert_eq!(rails.halted(), None, "a closure is a hold, never a halt");
        assert_eq!(rails.closed_for("stash@B#2"), None, "one route");
        // Landed while closed: nothing more.
        assert_eq!(closes(on("GET", Some(400))), None);
        // Each failed trial doubles the closure, to the cap of an hour,
        // and the cap stays: the trial after an hour's closure, answered
        // invalid, closes it for an hour again. No time is a halt.
        for cooldown in [120, 240, 480, 960, 1920, 3600, 3600, 3600] {
            clock.advance(held().expect("closed"));
            assert_eq!(held(), None, "the trial is due");
            let closure = closes(on("GET", Some(400))).expect("a failed trial closes");
            assert_eq!(closure.cooldown_secs, cooldown);
            assert_eq!(held(), Some(Duration::from_secs(cooldown)));
            assert_eq!(rails.halted(), None);
        }
        assert_eq!(rails.status().closed_routes[0].invalid, 13);
        // The reset opens it at once.
        rails.reset_tripwire().unwrap();
        assert_eq!(held(), None);
        assert!(rails.status().closed_routes.is_empty());
        // A trial's 2xx reopens: close again, wait, answer 200.
        for _ in 0..5 {
            closes(on("GET", Some(400)));
        }
        clock.advance(Duration::from_secs(60));
        assert_eq!(closes(on("GET", Some(200))), None);
        assert_eq!(held(), None);
        // The log's lines, each with its route and count: the first close,
        // each trial's (two at the cap), the reset's reopen, the last close
        // and the trial's reopen.
        let news = rails.take_route_news();
        assert_eq!(news.len(), 12, "{news:#?}");
        assert!(news[0].starts_with("ROUTE CLOSED at 2000-01-01T00:00:00.000Z: stash@u-a closed after 5 invalid answers in a row, the last 404: for 60 s, and one waiting job goes as the trial at 2000-01-01T00:01:00.000Z"), "{}", news[0]);
        assert!(
            news[1].contains(
                "the trial after its closure was answered 400 too, 6 invalid answers in a row"
            ),
            "{}",
            news[1]
        );
        assert!(
            news[8].contains("13 invalid answers in a row: for 3600 s"),
            "{}",
            news[8]
        );
        assert!(
            news[9].contains("stash@u-a by `reset-tripwire`, after 13 invalid answers"),
            "{}",
            news[9]
        );
        assert!(
            news[11]
                .contains("stash@u-a answered 200 to the trial after 5 invalid answers in a row"),
            "{}",
            news[11]
        );
        assert!(news[11].contains("list the league again"), "{}", news[11]);
        // C24 beside it: a rejected grant is one invalid answer on the
        // token route, one rule with no exception. C24 sends no refresh
        // after the first (the refresh table's
        // `rejected_refresh_grant_disables_further_refreshes_until_logout`,
        // one POST in its journal), so five come only from five exchanges
        // a client asked for.
        let token = |status| SendReport {
            method: "POST",
            route: crate::ratelimit::TOKEN_ROUTE,
            url_path: "/oauth/token",
            ..report(Some(status))
        };
        for _ in 0..4 {
            assert_eq!(rails.record_send(&token(400)).closed, None);
        }
        assert!(rails.record_send(&token(400)).closed.is_some());
        assert_eq!(
            rails.refresh_failed("u-a"),
            None,
            "no grant is marked dead here"
        );
    }

    /// C190: a closed route outlives the daemon, every daemon honours it,
    /// tripwire or not, and its persisted time is the wall clock's, so a
    /// successor holds what remains of it. The time is kept in whole
    /// seconds, rounded up: a closure made part-way through a second
    /// lasts its cooldown and never less. The reset's opening is written
    /// too, so the lifetime after it finds the route open.
    #[test]
    fn c190_a_closed_route_holds_the_next_lifetime() {
        use crate::testing::ParkingClock;
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails.json");
        let clock = Arc::new(ParkingClock::new());
        let config = RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        };
        let first = Rails::with_config_and_clock(config.clone(), clock.clone());
        clock.advance(Duration::from_millis(250));
        for _ in 0..5 {
            first.record(&SendReport {
                route: "stash@u-a",
                ..report(Some(400))
            });
        }
        assert_eq!(
            first.closed_for("stash@u-a"),
            Some(Duration::from_millis(60_750)),
            "the minute, and the rest of the second it was made in"
        );
        clock.advance(Duration::from_secs(20));
        let second = Rails::with_config_and_clock(config.clone(), clock.clone());
        assert_eq!(
            second.closed_for("stash@u-a"),
            Some(Duration::from_millis(40_750))
        );
        let status = second.status().closed_routes;
        assert_eq!(status.len(), 1);
        assert_eq!((status[0].invalid, status[0].status), (5, 400));
        second.reset_tripwire().unwrap();
        let third = Rails::with_config_and_clock(config, clock.clone());
        assert_eq!(third.closed_for("stash@u-a"), None, "the reset was written");
        assert!(third.status().closed_routes.is_empty());
    }

    /// A ceiling met beside another halt is named with it, for a reset
    /// lifts the other halt and never the ceiling: no words held while
    /// both stand say the reset sends again.
    #[test]
    fn a_ceiling_met_beside_another_halt_is_named_with_it() {
        let unreachable = SendReport {
            unreachable: true,
            ..report(Some(522))
        };
        let block = SendReport {
            block: true,
            ..report(Some(403))
        };
        for (name, sent, tripwire) in [
            ("unreachable", unreachable, false),
            ("trip", report(Some(429)), true),
            ("block", block, false),
        ] {
            let rails = Rails::with_config(RailsConfig {
                tripwire,
                max_sends: Some(1),
                ..RailsConfig::default()
            });
            rails.record(&sent);
            let words = rails.halted().expect("halted");
            assert!(
                words.contains("ceiling: 1 of 1 sends used"),
                "{name}: {words}"
            );
            assert!(
                !words.contains("reset-tripwire` or a restart clears it"),
                "{name}: {words}"
            );
            rails.reset_tripwire().unwrap();
            let after = rails.halted().expect("the ceiling outlives the reset");
            assert!(after.contains("ceiling"), "{name}: {after}");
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

    /// C129: the block mark is set by a report the choke point judged a
    /// block, persists beside the other marks, holds a daemon started
    /// without the tripwire, carries no body or header value, and clears
    /// on `reset_tripwire`, which rewrites the file without it.
    #[test]
    fn a_block_mark_is_honoured_without_the_tripwire() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-block.json");
        let config = RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        };
        let headers = json!({ "cf-mitigated": "challenge", "retry-after": "30" });
        {
            let rails = Rails::with_config(config.clone());
            assert!(rails.mark_refresh_failed("u-a", "400"));
            let cause = rails
                .record(&SendReport {
                    route: "stash@u-a",
                    url_path: "/stash/Standard",
                    status: Some(403),
                    headers: &headers,
                    shape: Some(BlockShape::Unclassified),
                    block: true,
                    unreachable: false,
                    ..report(Some(403))
                })
                .expect("a block halts with the tripwire off");
            assert!(
                cause.starts_with("Cloudflare answered in GGG's place: 403 on GET stash@u-a at "),
                "{cause}"
            );
            assert!(rails.halted().unwrap().contains(&cause));
            assert_eq!(rails.status().halted.as_deref(), Some(cause.as_str()));
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("challenge"), "no header value: {text}");
        assert_eq!(verify_state(&path), Ok(Some(())));
        {
            let rails = Rails::with_config(config.clone());
            let halted = rails.halted().expect("the mark survives the lifetime");
            assert!(halted.contains("403 on GET stash@u-a"), "{halted}");
            assert!(halted.contains("reset-tripwire"), "{halted}");
            assert!(!halted.contains("live-test rails"), "{halted}");
            rails.reset_tripwire().unwrap();
            assert_eq!(rails.halted(), None);
        }
        let persisted: Persisted =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(persisted.blocked, None, "the reset rewrote the file");
        assert_eq!(
            persisted
                .refresh_failed_by_id
                .get("u-a")
                .map(String::as_str),
            Some("400")
        );
        assert_eq!(Rails::with_config(config).halted(), None);
        // Strict over the new field: a mark that is not a cause refuses.
        std::fs::write(&path, r#"{"blocked":7}"#).unwrap();
        assert!(verify_state(&path).is_err());
    }

    /// A reset forgets a halt nobody announced: its cause is no longer
    /// current, and the next halt's own cause is the one announced.
    #[test]
    fn a_reset_forgets_an_unannounced_halt() {
        let rails = Rails::disabled();
        let block = |route| SendReport {
            route,
            status: Some(403),
            shape: Some(BlockShape::Unclassified),
            block: true,
            ..report(Some(403))
        };
        let stale = rails.record(&block("oauth-token")).expect("a block halts");
        assert!(stale.contains("on GET oauth-token"), "{stale}");
        rails.reset_tripwire().unwrap();
        assert_eq!(rails.take_unannounced_trip(), None, "the reset forgot it");
        let next = rails.record(&block("stash@u-a")).expect("a block halts");
        assert_eq!(rails.take_unannounced_trip(), Some(next));
    }

    #[test]
    fn trip_cause_names_the_shape() {
        let rails = Rails::with_config(RailsConfig {
            tripwire: true,
            ..RailsConfig::default()
        });
        let cause = rails
            .record(&SendReport {
                shape: Some(BlockShape::Origin),
                headers: &Value::Null,
                ..report(Some(503))
            })
            .expect("trips");
        assert_eq!(
            cause,
            "503 on GET /character — origin error page, not Cloudflare-shaped"
        );
        rails.reset_tripwire().unwrap();
        let cause = rails.record(&report(Some(403))).expect("trips");
        assert!(
            cause.ends_with("unclassified body, possibly a Cloudflare block"),
            "{cause}"
        );
    }

    /// C129 beside the tripwire: a Cloudflare 503 with the tripwire on
    /// sets the lifetime's unreachable-origin halt and a persisted trip.
    /// The words name the trip, which a restart keeps, and never say a
    /// restart clears what holds; the next daemon is still halted on it.
    #[test]
    fn a_cloudflare_503_under_the_tripwire_is_named_by_its_trip() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-unreachable-trip.json");
        let config = RailsConfig {
            tripwire: true,
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        };
        let headers = json!({});
        {
            let rails = Rails::with_config(config.clone());
            rails.record(&SendReport {
                headers: &headers,
                shape: Some(BlockShape::Cloudflare),
                unreachable: true,
                ..report(Some(503))
            });
            let halted = rails.halted().expect("halted");
            assert!(
                halted.starts_with("halted by live-test rails: 503 on GET /character"),
                "{halted}"
            );
            assert!(!halted.contains("restart"), "{halted}");
            let status = rails.status().halted.expect("halted");
            assert!(status.starts_with("503 on GET /character"), "{status}");
        }
        let next = Rails::with_config(config);
        assert!(
            next.halted()
                .is_some_and(|halted| halted.contains("503 on GET /character")),
            "the trip outlives the lifetime: {:?}",
            next.halted()
        );
        drop(next);
    }

    #[test]
    fn tripwire_off_never_halts() {
        let rails = Rails::disabled();
        assert!(rails.record(&report(Some(429))).is_none());
        assert!(rails.record(&report(Some(503))).is_none());
        assert_eq!(rails.halted(), None);
        // The dead-grant mark is not a rail: it holds with the tripwire off.
        assert!(rails.mark_refresh_failed("u-a", "400"));
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        assert!(!rails.mark_refresh_failed("u-a", "400 again"), "set once");
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        assert_eq!(rails.refresh_failed("B#2"), None, "per account");
    }

    #[test]
    fn tripwire_trips_on_first_violation_and_resets_explicitly() {
        let rails = Rails::with_config(RailsConfig {
            tripwire: true,
            ..RailsConfig::default()
        });
        assert!(rails.record(&report(Some(200))).is_none());
        assert_eq!(rails.halted(), None);
        let cause = rails.record(&report(Some(429))).expect("trips");
        assert!(cause.starts_with("429 on GET /character"));
        assert!(rails.halted().unwrap().contains("429 on GET /character"));
        // A second violation does not replace the recorded cause.
        assert!(rails.record(&report(Some(403))).is_none());
        assert!(rails.halted().unwrap().contains("429"));
        rails.reset_tripwire().unwrap();
        assert_eq!(rails.halted(), None);
        assert!(rails.record(&report(Some(503))).is_some());
        rails.reset_tripwire().unwrap();
        assert!(rails.record(&report(Some(401))).unwrap().contains("401"));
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
        assert!(rails.halted().unwrap().contains("ceiling"));
        assert_eq!(rails.status().sends, 2);
        // A reset does not reopen it, or each reset would let one more
        // send out.
        rails.reset_tripwire().unwrap();
        assert!(rails.halted().unwrap().contains("ceiling: 2 of 2"));
        assert!(rails.status().halted.unwrap().contains("ceiling"));
    }

    #[test]
    fn violation_trip_and_refresh_mark_persist_but_ceiling_does_not() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails.json");
        let config = RailsConfig {
            tripwire: true,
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
            assert!(rails.halted().is_some());
        }
        {
            let rails = Rails::with_config(config.clone());
            assert!(rails.halted().unwrap().contains("429"));
            assert_eq!(
                rails.refresh_failed("u-a").as_deref(),
                Some("400 invalid_grant")
            );
            assert_eq!(rails.status().sends, 0);
            rails.reset_tripwire().unwrap();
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
        let rails = Rails::with_config(config);
        assert_eq!(rails.halted(), None, "ceiling trips never persist");
    }

    /// C83: the world's rails state is read strictly before a lifetime
    /// builds its rails — no file is a clean start, a well-formed file is
    /// carried, and one that cannot be read or parsed refuses the start
    /// naming the remedy (fail closed).
    #[test]
    fn c83_the_worlds_rails_state_is_verified_strictly_before_a_lifetime() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().to_path_buf();
        let current = dir.join("rails.json");
        assert_eq!(verify_state(&current), Ok(None), "no file is a clean start");
        std::fs::write(
            &current,
            r#"{"tripped":"429 on GET /stash","refresh_failed_by_id":{"u-a":"400"}}"#,
        )
        .unwrap();
        assert_eq!(verify_state(&current), Ok(Some(())));
        let config = RailsConfig {
            tripwire: true,
            state_path: Some(current.clone()),
            ..RailsConfig::default()
        };
        let rails = Rails::with_config(config);
        assert!(rails.halted().unwrap().contains("429 on GET /stash"));
        assert_eq!(rails.refresh_failed("u-a").as_deref(), Some("400"));
        drop(rails);
        std::fs::write(&current, "{corrupt").unwrap();
        let err = verify_state(&current).unwrap_err();
        assert!(err.0.contains("not readable"), "{err}");
        assert!(err.to_string().contains("reset-tripwire"), "{err}");
        // A state that is there but cannot be read is no clean start: a
        // mark it may hold (a Cloudflare block's, invariant 3) is never
        // dropped from a lifetime for want of a read.
        let unreadable = dir.join("rails-dir.json");
        std::fs::create_dir(&unreadable).unwrap();
        let err = verify_state(&unreadable).unwrap_err();
        assert!(err.0.contains("could not be read"), "{err}");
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
            shape: Some(BlockShape::of(&body)),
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
        const KEYS: [&str; 14] = [
            "ts", "pid", "method", "route", "path", "status", "error", "ok", "counted", "rate",
            "wait_ms", "shape", "headers", "session",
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
    /// build's: the daemon carries it through its own writes unchanged,
    /// as it carries the ladder's trip, and a reset keeps it.
    #[test]
    fn a_later_builds_field_survives_this_daemons_writes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-later.json");
        std::fs::write(
            &path,
            r#"{"blocked":"Cloudflare answered in GGG's place: 403 on GET x at t","later_build_mark":{"cause":"a later halt"}}"#,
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
        rails.reset_tripwire().unwrap();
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
    /// account names marks no login dead and closes no route, under the
    /// name or anything else, and its fields are written back as they
    /// were found, beside what this build files.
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
            verify_state(&path),
            Ok(Some(())),
            "the file starts a daemon"
        );
        let rails = Rails::with_config(RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        assert_eq!(rails.refresh_failed("Alice#1"), None);
        assert_eq!(rails.closed_for("stash@Alice#1"), None);
        let status = rails.status();
        assert!(status.closed_routes.is_empty(), "{status:?}");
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

    #[test]
    fn persisted_trip_is_ignored_without_the_tripwire() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-off.json");
        std::fs::write(
            &path,
            r#"{"tripped":"429 on GET /x","refresh_failed_by_id":{"u-a":"400"}}"#,
        )
        .unwrap();
        let rails = Rails::with_config(RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        assert_eq!(rails.halted(), None);
        assert_eq!(
            rails.refresh_failed("u-a").as_deref(),
            Some("400"),
            "the dead-grant mark is product behavior and survives rails-off"
        );
        assert!(
            path.exists(),
            "a rails-off daemon does not delete the ladder's state"
        );
        let armed = Rails::with_config(RailsConfig {
            tripwire: true,
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        });
        assert!(armed.halted().is_some());
    }

    /// Each owner's state survives every other owner's writes. A
    /// tripwire-off daemon that records a dead grant (C24) and a block
    /// (C129) writes the file; the ladder's trip in it is not its own,
    /// so it neither honours it nor erases it. A reset, armed or not,
    /// clears the trip and the mark.
    #[test]
    fn a_tripwire_off_daemon_keeps_the_ladders_trip_through_its_own_writes() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("rails-owners.json");
        std::fs::write(&path, r#"{"tripped":"429 on GET /x (the ladder's)"}"#).unwrap();
        let config = RailsConfig {
            state_path: Some(path.clone()),
            ..RailsConfig::default()
        };
        let read = || -> Persisted {
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
        };
        let rails = Rails::with_config(config.clone());
        assert!(rails.mark_refresh_failed("u-a", "400"));
        assert_eq!(rails.halted(), None, "an unarmed daemon honours no trip");
        assert_eq!(
            read().tripped.as_deref(),
            Some("429 on GET /x (the ladder's)")
        );
        rails.clear_refresh_failed("u-a");
        assert!(path.exists(), "the ladder's trip keeps the file");
        assert_eq!(
            read().tripped.as_deref(),
            Some("429 on GET /x (the ladder's)")
        );
        let headers = json!({ "cf-mitigated": "challenge" });
        rails.record(&SendReport {
            headers: &headers,
            block: true,
            unreachable: false,
            ..report(Some(403))
        });
        let held = read();
        assert_eq!(
            held.tripped.as_deref(),
            Some("429 on GET /x (the ladder's)")
        );
        assert!(held.blocked.is_some(), "{held:?}");
        assert!(
            !rails.halted().unwrap().contains("live-test rails"),
            "the block halts, the dormant trip does not"
        );
        drop(rails);
        let armed = Rails::with_config(RailsConfig {
            tripwire: true,
            ..config.clone()
        });
        armed.reset_tripwire().unwrap();
        assert_eq!(armed.halted(), None);
        assert!(!path.exists(), "a reset clears the trip and the mark");
        drop(armed);
        // A reset by the unarmed daemon clears the trip it holds dormant.
        std::fs::write(&path, r#"{"tripped":"429 on GET /x"}"#).unwrap();
        Rails::with_config(config).reset_tripwire().unwrap();
        assert!(!path.exists(), "the reset cleared the dormant trip");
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
    #[test]
    fn a_head_trip_reports_headers_not_a_body() {
        let rails = Rails::with_config(RailsConfig {
            tripwire: true,
            ..RailsConfig::default()
        });
        let headers = json!({ "cf-ray": "8a1-SJC", "content-type": "text/html" });
        let cause = rails
            .record(&SendReport {
                method: "HEAD",
                url_path: "/profile",
                counted: false,
                headers: &headers,
                ..report(Some(403))
            })
            .expect("a 403 trips");
        assert!(cause.contains("no body to classify (HEAD)"), "{cause}");
        assert!(cause.contains("cf-ray"), "{cause}");
        assert!(!cause.contains("unclassified body"), "{cause}");
    }
    #[test]
    fn a_403_with_www_authenticate_is_named_an_auth_error() {
        let rails = Rails::with_config(RailsConfig {
            tripwire: true,
            ..RailsConfig::default()
        });
        let headers = json!({
            "www-authenticate": "Bearer realm=\"pathofexile:production\", error=\"insufficient_scope\""
        });
        let cause = rails
            .record(&SendReport {
                method: "HEAD",
                url_path: "/league",
                headers: &headers,
                ..report(Some(403))
            })
            .expect("a 403 still trips");
        assert!(
            cause.starts_with("403 on HEAD /league — auth error: "),
            "{cause}"
        );
        assert!(cause.contains("insufficient_scope"), "{cause}");
    }
}
