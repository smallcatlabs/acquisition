//! The rate limiter's arithmetic ([`Limiter`]) and the header grammar
//! that reads a string ([`Policy::parse`], [`parse_retry_after`],
//! [`rate_words`]), with no I/O: every input is a value and every instant
//! is the caller's `now`. The daemon alone links this crate (C1): its
//! choke point calls the limiter under its own lock and on its own clock,
//! and its `ratelimit/policy.rs` reads an HTTP header map into these
//! types. The limiter's spec is this crate's simulation (`tests/sim/`,
//! and its runs drawn in `tests/timeline.rs`), judged by a model of the
//! server written from the claims (`tests/model/`), and the tables of the
//! daemon's `ratelimit/tests/spec.rs` (C33, the spec is tables and a
//! simulation).
//! [`interlock`] is a second judge of every start (C235), tried in the
//! same simulation by two adversaries; the daemon's step asks it after
//! the limiter.
//!
//! This crate links the protocol crate, whose status types the limiter's
//! views build ([`Limiter::statuses`], [`Limiter::project`]), and no other
//! workspace crate, no runtime and no HTTP crate (C15);
//! `tools/arch-check.sh` check 5 refuses each.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

// The lint ratchet (C47, "Panics are for broken internal invariants
// only"): a header GGG sent is external input, and a malformed one is a
// value-level error, never a panic.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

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
