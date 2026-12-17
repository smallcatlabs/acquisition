//! The rate-limit kernel: GGG's `X-Rate-Limit-*` grammar ([`Policy::parse`])
//! and the limiter ([`Limiter`]), with no I/O. Every method takes the
//! caller's `now`; the choke point that calls them is the daemon's.
//!
//! Rulings: `decisions/network.md` (C18, C219, C222, C223).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use acquisition_protocol::status::{PolicyStatus, RuleStatus, WindowStatus};

pub mod interlock;
mod limiter;
mod policy;

pub use limiter::*;
pub use policy::*;

/// C216: how long a window full by its unanswered sends alone asks again
/// (the ladder's `ASK_AGAIN`, which re-exports this).
pub const ASK_AGAIN: Duration = Duration::from_secs(1);

/// C216: a lane as the ladder reads it: the key its run is counted under
/// and the endpoint keys it maps.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Lane {
    pub key: String,
    pub routes: Vec<String>,
}

impl Lane {
    /// A route no report has put on a shared lane: a lane of its own.
    pub fn alone(route: &str) -> Lane {
        Lane {
            key: route.to_string(),
            routes: vec![route.to_string()],
        }
    }
}
