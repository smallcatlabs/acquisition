//! The verbs every frontend asks, built once (C46: every frontend is an
//! adapter): what needs the daemon and the store together, and what
//! every verb shares — who is asking, the account, the opener, the world.
//! Every frontend calls these and renders or serialises what it gets
//! back. In `pricing.rs`'s image: typed
//! inputs, typed documents out, nothing printed, no account resolved
//! inside a verb.
//!
//! Rulings: `decisions/frontends.md`, `decisions/plans.md`,
//! `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s. C1
//! places the crate: it links the client, the protocol crate, the store,
//! the planner and the search, never the daemon, and nothing below it
//! links it (`tools/arch-check.sh`). A verb whose semantics is one
//! crate's stays in that crate — pricing in the planner (C75), the
//! search's verbs in the search crate; their openers come through
//! [`Account`].
//!
//! Every field of a value a verb takes is public, so a test builds one
//! over a fixture store with no environment.

// The lint ratchet (C47, "Panics are for broken internal invariants
// only"): malformed input from a store, a daemon or a caller is a
// structured fault, never a panic.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod backup;
pub mod characters;
pub mod daemon;
pub mod diagnose;
pub mod events;
pub mod facts_door;
pub mod fault;
pub mod first;
pub mod frontend;
pub mod jobs;
pub mod keep;
pub mod leagues;
pub mod lists;
pub mod login;
pub mod onward;
pub mod receipt;
pub mod refresh;
pub mod refreshes;
pub mod refusal;
pub mod refused;
pub mod saved;
pub mod ways;
pub mod words;

pub use acquisition_plan::place::Asks;
pub use characters::Characters;
pub use daemon::{DaemonReport, PersistedSummary};
pub use diagnose::{Diagnosis, Redactions, Tails};
pub use fault::Fault;
pub use first::{FirstRun, FirstRunDocument, Offer};
pub use frontend::{
    Account, AccountRow, Accounts, Beside, Door, Frontend, JournalKnob, Opened, PolicyShown,
    list_state, realm,
};
pub use jobs::{
    ByState, ChildTally, FailedChild, Job, JobCounts, JobResult, Jobs, Listed, PersistedJobs,
    Progress, SkippedChild,
};
pub use keep::{Kept, PolicyStood};
pub use leagues::{At, Held, LeagueListShown, LeaguesHeld};
pub use login::{NoAccount, Opens, SignIn, SignInDocument, WindowAccount};
pub use refresh::{
    Apply, Landed, Planned, QuoteNote, Round, RoundDocument, Skipped, StoreChanges, Submitted,
    UncoveredTabs,
};
pub use refreshes::{Click, Command, Fetch, OfferDocument, Refreshes, RefreshesDocument};
pub use refused::RefusedBodies;
