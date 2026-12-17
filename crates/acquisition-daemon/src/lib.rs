//! The daemon of the Acquisition Rust rewrite, as its own artifact (C1,
//! C82; the binary is `acqd`, `main.rs`): the choke point in front of
//! the header-driven rate limiter (`ratelimit.rs` with its children under
//! `ratelimit/`; the limiter itself is the pacing crate's), the ladder of
//! closures (`ladder.rs`), the
//! live-test rails and the send journal (`rails.rs`), the daemon's log
//! and recent errors, which each of them says its news in (`news.rs`), the OAuth client mechanics (`auth.rs`), the provider (`provider.rs`),
//! the mock provider (`mockggg.rs`), the daemon's own executable identified
//! and hashed at startup (`artifact.rs`, C84), and the daemon itself
//! (`daemon.rs` with its children under `daemon/`: queue, dispatcher, socket or
//! named-pipe server, the lifecycle (`daemon/life.rs`), and the sessions — `daemon.rs`'s
//! `Sessions`, logged in by `daemon/login.rs` and refreshed by
//! `daemon/refresh.rs`). The only GGG
//! sender. It links the protocol crate, the store, the transport crate and
//! the pacing crate (C1, C161), never the client crate, the planner or a frontend — `tools/arch-check.sh` refuses the
//! edges — and no package but this one names it, so "never in-process
//! with the daemon" (C13) is a Cargo fact.
//!
//! Rulings: `decisions/daemon.md`, `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.
//!
//! The daemon serves the real provider, a released build's default
//! (C88) — real OAuth against the existing "acquisition" registration
//! and the real API — behind the single rate-limit choke point;
//! `ACQ_PROVIDER=mock`, a development build's default, starts it
//! against the in-process mock instead, where job kinds are fakes and
//! nothing talks to GGG: the test double and the rehearsal stage.
//!
//! `frame.rs`, the bounded reader both sides need, is one copy here and one
//! in `acquisition-client`, because the protocol crate stays serde-only and
//! the daemon never links the client.

pub mod artifact;
pub mod auth;
pub mod daemon;
pub mod frame;
#[cfg(test)]
#[path = "tests/generated.rs"]
mod generated;
pub(crate) mod ladder;
pub mod mockggg;
pub(crate) mod news;
pub mod provider;
pub mod rails;
pub mod ratelimit;
#[cfg(test)]
#[path = "tests/testing.rs"]
pub(crate) mod testing;
#[cfg(test)]
#[path = "tests/transport.rs"]
pub(crate) mod transport;
