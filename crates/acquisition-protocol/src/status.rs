//! The status documents the daemon reports on the wire — inside
//! `Response::DaemonStatus`, `Response::Dashboard` and a `Quote` — as a
//! frontend reads them. Documents, not state: the daemon builds each one
//! from its limiter, its rails and its ladder (the pacing crate's
//! `rule_statuses`, `ChokePoint::policy_statuses`, `Rails::status`,
//! `Ladder::closures`), and nothing here knows
//! how. The fixtures under `tests/fixtures/wire/` pin their shape through
//! the responses that carry them.

use serde::{Deserialize, Serialize};

/// The live-test rails and the closures (C216), for `daemon status` and
/// the dashboard (the live-run skill, "The rails").
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RailsStatus {
    /// Why sends are refused, if they are: the ceiling met, which holds
    /// for the lifetime. A closure is no halt: it is a wait, in
    /// `closures`.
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
    /// C216: the closures, each its kind, its routes,
    /// when it last closed, how long, until when, and whether its trial
    /// is out. Additive: absent from a status that holds none, and read
    /// as none from a daemon that never sends it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub closures: Vec<Closure>,
}

/// C216: what made a closure, and so what ends it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ClosureKind {
    /// Cloudflare answered in GGG's place (C129): over every route, and
    /// ended by any answer of GGG's own.
    Block,
    /// A 429 of GGG's own, or a report of a restriction: over its lane,
    /// and ended by a 2xx that reports none.
    Limited,
    /// Five sends in a row on a lane that failed, answered as failed or
    /// not at all (C190): over its lane, and
    /// ended by a 2xx.
    Run,
}

/// C216: one closure, as the daemon holds it. Facts, never words: a
/// frontend says them. Times are unix seconds on the daemon's wall clock.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Closure {
    pub kind: ClosureKind,
    /// The limiter's endpoint keys it is over (`stash@<account id>`,
    /// C211), the routes on its lane when it was made; empty: every
    /// route.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub routes: Vec<String>,
    /// When it last closed.
    pub since: i64,
    /// How long it lasts from `since`: twice as long after a trial
    /// answered as the one that made it, up to an hour.
    pub secs: u64,
    /// When one send goes as its trial.
    pub until: i64,
    /// Its trial has started and is not answered yet. Read as false from
    /// a status that leaves it out.
    #[serde(default)]
    pub trial_out: bool,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleStatus {
    pub name: String,
    pub windows: Vec<WindowStatus>,
}

/// One count the limiter keeps: a policy's, or where the policy mixes
/// scopes an account's own `Account` rules or the rest (C18, limiter
/// state).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyStatus {
    pub policy: String,
    pub endpoints: Vec<String>,
    pub rules: Vec<RuleStatus>,
    pub next_safe_in_seconds: f64,
    pub last_observed_seconds_ago: f64,
    /// The sends this count has taken since its last report (C219, a
    /// lane's count), which it adds to the report's.
    pub sends_since: usize,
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
