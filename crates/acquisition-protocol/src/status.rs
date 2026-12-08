//! The status documents the daemon reports on the wire — inside
//! `Response::DaemonStatus`, `Response::Dashboard` and a `Quote` — as a
//! frontend reads them. Documents, not state: the daemon builds each one
//! from its limiter and rails (`ratelimit/limiter.rs`'s `rule_statuses`,
//! `ChokePoint::policy_statuses`, `Rails::status`), and nothing here knows
//! how. The fixtures under `tests/fixtures/wire/` pin their shape through
//! the responses that carry them.

use serde::{Deserialize, Serialize};

/// The live-test rails and the Cloudflare block mark (C129), for
/// `daemon status` and the dashboard (the live-run skill, "The rails").
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RailsStatus {
    pub tripwire_enabled: bool,
    /// Why sends are refused, if they are: a Cloudflare block's mark
    /// first (held by every daemon, tripwire or not), then the rails'
    /// trip or ceiling.
    pub halted: Option<String>,
    /// C133, the one exit: true once the daemon has begun to exit; it
    /// sends nothing new and refuses new work until it is gone; ask
    /// again then. A stop is no halt: `halted` never carries it, and
    /// nothing clears it. Additive: read as false from a daemon that
    /// never sends it.
    #[serde(default)]
    pub stopping: bool,
    pub refresh_failed: Option<String>,
    /// The sends since this daemon started: never persisted, so a
    /// journal that spans lifetimes holds more.
    pub sends: u64,
    pub max_sends: Option<u64>,
    /// The send journal: its path when it opened, the words of why not
    /// when it did not (`NOT WRITTEN — …`, naming no path), `None` when
    /// journals are off.
    pub journal: Option<String>,
    /// C152: the journal this daemon was configured with, by its path
    /// alone, written or not; `None` when journals are off. A frontend
    /// that prints or redacts the journal's location reads this, never
    /// `journal`'s words.
    pub journal_path: Option<String>,
    /// C190: the routes a run of invalid answers closed, by endpoint key.
    /// Additive: absent from a status that holds none, and read as none
    /// from a daemon that never sends it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closed_routes: Vec<ClosedRoute>,
}

/// C190: one route a run of invalid answers closed — a 4xx of GGG's own
/// other than 401, 403 and 429. Facts, never words: a frontend says them.
/// Times are unix seconds on the daemon's wall clock.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClosedRoute {
    /// The limiter's endpoint key: the route and the id of the account it
    /// is for (`stash@<account id>`, C211), so one closure holds every tab
    /// and substash of that account in every league, whatever the account
    /// is named.
    pub route: String,
    /// The invalid answers in a row when it last closed: five at the
    /// first closure, one more for each trial that failed.
    pub invalid: u32,
    /// The last invalid answer's status.
    pub status: u16,
    pub closed_at: i64,
    /// How long this closure lasts; the next one after a failed trial is
    /// twice as long, to a cap of an hour, where it stays.
    pub cooldown_secs: u64,
    /// When one waiting job goes as the trial.
    pub until: i64,
}

/// A degraded endpoint (N20), for the dashboard.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DegradedEndpoint {
    pub endpoint: String,
    pub seconds_left: f64,
    pub reason: String,
}

// `WindowStatus`/`RuleStatus` also travel inside a `Quote`, which a
// `RefreshPlan` may embed — so they are `Eq` and parse strictly, like
// everything else a serialized plan carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowStatus {
    pub hits: u32,
    pub max_hits: u32,
    pub period_secs: u64,
    pub restriction_secs: u64,
    pub restricted_secs: u64,
    pub bucket_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleStatus {
    pub name: String,
    pub windows: Vec<WindowStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyStatus {
    pub policy: String,
    pub endpoints: Vec<String>,
    pub rules: Vec<RuleStatus>,
    pub next_safe_in_seconds: f64,
    pub last_observed_seconds_ago: f64,
    pub history_len: usize,
    pub retry_after_secs: Option<u64>,
    /// The raw `x-rate-limit-*` / `retry-after` headers last seen.
    pub headers: serde_json::Value,
}

/// One HTTP request the choke point actually sent (there is no other way to
/// send one), for the dashboard's recent sends.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendRecord {
    pub seconds_ago: f64,
    pub endpoint: String,
    pub method: String,
    pub url: String,
    /// HTTP status ("200 OK") or the transport error.
    pub outcome: String,
    pub ok: bool,
}
