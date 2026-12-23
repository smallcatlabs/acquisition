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
//! - [`fault`]: the one closed [`Fault`] every verb fails with, its wire
//!   kind and fields; each frontend words the remedy in one match.
//! - [`first`]: a new account's first league in a window: its look-up and
//!   the click that keeps it (C168, C232).
//! - [`frontend`]: [`Frontend`] (the channel, the door, the world),
//!   [`Account`] (C121, resolved per verb) and [`Opened`] (the facts and
//!   intent), the doors (C10, C13) and the policy read and write (C52).
//! - [`keep`]: one league added to the policy, all of it (C232).
//! - [`refresh`]: compile, quote, apply and what landed (C38, C44, C111),
//!   what a refresh to its end sends and what it leaves ([`refresh::Sent`]),
//!   and a [`Round`] of either for a frontend that does not wait (C232).
//! - [`refreshes`]: every refresh of one account a window shows, its own
//!   round and those started elsewhere, and when a daemon is asked (C233).
//! - [`jobs`]: submit, wait and its one reading, and the queue's reads,
//!   live or from the ledger on disk (C45).
//! - [`daemon`]: the daemon's four observed states, one document.
//! - [`diagnose`]: one redacted document for a bug report, composed of
//!   the others.
//! - [`events`]: the item events by location (C53).
//! - [`leagues`]: what the store holds beyond the league an answer took,
//!   and the stored league list, each league beside the policy's word.
//! - [`characters`]: the characters on record, counted beside their
//!   rows (C149, C53).
//! - [`refusal`]: the one refusal shape every frontend prints, its
//!   offers spelled by each surface (C11, C149).
//! - [`refused`]: the bodies the store refused, listed and counted
//!   (C149).
//! - [`receipt`]: the one receipt shape every write answers, its `undo`
//!   an offer each surface spells (C78).
//! - [`ways`]: an answer's ways on, in its document as a refusal's are
//!   (`offers`, `next`), each surface spelling them.
//! - [`saved`]: the saved search in the world's user file (C167): its
//!   list, its show, its one write shape and its clear, and the request
//!   a `--saved` runs.
//! - [`backup`]: an account's files and the world's saved searches
//!   copied out and put back (C35, C201).
//! - [`facts_door`]: the frontends' writes of the facts, a file made,
//!   migrated or rebuilt, through the one door that opens the writer
//!   (C193).
//! - [`words`]: words over a document that take the protocol's realm.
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
    ShownPolicy, list_state, realm,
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
pub use refreshes::{Refreshes, RefreshesDocument};
pub use refused::RefusedBodies;
