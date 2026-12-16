//! The refresh flow as every frontend asks it (C46): compile the stored
//! policy into a plan (C39, offline), quote it if a daemon runs (C10, an
//! observation that never spawns), apply it once (C38, plans are
//! binding; C44 and C111, the spend gates) and say what landed. Each
//! answer is one type both surfaces serialise: the CLI's `--json` prints
//! it, the MCP returns it, the CLI's text is a function of it.

use std::collections::BTreeSet;
use std::num::NonZeroU64;
use std::path::Path;
use std::time::Duration;

use acquisition_client::client::{Client, DaemonError, Observed};
use acquisition_plan::{
    PlanError, PlanNotes, PlanSelection, RefreshPlan, Spent, SpentBy, SyncPolicy, apply_params_of,
    plan_notes, plan_refresh, plan_selection,
};
use acquisition_protocol::protocol::{ErrorKind, ListState, QuoteJob};
use acquisition_protocol::realm::Realm;
use acquisition_store::{RefreshSnapshot, Selector, Status, Store};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fault::Fault;
use crate::frontend::Opened;
use crate::jobs::{JobResult, Progress, result_live, submit, wait};

/// The quote attempt's bound: the plan in hand is the deliverable, and a
/// wedged daemon or socket peer must not keep an offline plan from
/// returning.
pub const QUOTE_TIMEOUT: Duration = Duration::from_secs(5);

/// A compiled plan, with why the daemon's quote is absent when it is
/// (C10): the plan is the deliverable, the quote decoration. Serialized
/// only: a saved document is read back by [`read_plan`] alone.
#[derive(Clone, Debug, Serialize)]
pub struct Planned {
    pub plan: RefreshPlan,
    /// The ages the plan's text prints, in words at the answer's time
    /// (C53), beside the envelope and never in it ([`PlanAges`]).
    #[serde(flatten)]
    pub ages: PlanAges,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_note: Option<QuoteNote>,
    /// What the compile saw beside the plan (C126, a league the list
    /// lacks; a covered league with no character listed): as recorded
    /// for a plan document read from a file, empty for a bare envelope,
    /// which records none.
    #[serde(skip_serializing_if = "PlanNotes::is_empty")]
    pub notes: PlanNotes,
    /// The league's non-folder tabs the policy's entry does not cover,
    /// against all of them, from the snapshot the policy plan compiled
    /// over; the verbs' own observation beside the envelope (C38),
    /// absent on a selection plan and on a bare envelope read from a
    /// file, as recorded for a plan document read from one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uncovered_tabs: Option<UncoveredTabs>,
}

/// The league's tabs outside the policy ([`Planned::uncovered_tabs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UncoveredTabs {
    /// The league's non-folder tabs on disk the policy's entry does not
    /// cover (C37: a tab is covered when its id or its parent's is named;
    /// none is where the entry names no tabs).
    pub count: usize,
    /// The league's non-folder tabs on disk.
    pub of: usize,
}

impl UncoveredTabs {
    /// Over `snapshot`, whose policy names its league: none where the
    /// snapshot has no policy this build reads, or the policy does not
    /// name the league (the compile refuses those first).
    pub fn of(snapshot: &RefreshSnapshot) -> Option<UncoveredTabs> {
        let policy = SyncPolicy::from_value(&snapshot.policy.as_ref()?.value).ok()?;
        let entry = policy.league(Realm::parse(&snapshot.realm)?, &snapshot.league)?;
        let tabs: Vec<_> = snapshot
            .tabs
            .iter()
            .filter(|t| !acquisition_store::is_folder_type(&t.r#type))
            .collect();
        let count = tabs
            .iter()
            .filter(|t| {
                !entry
                    .tabs
                    .as_ref()
                    .is_some_and(|s| s.covers_tab(&t.id, t.parent.as_deref()))
            })
            .count();
        Some(UncoveredTabs {
            count,
            of: tabs.len(),
        })
    }
}

/// C53 (an age the text prints stands in words beside its epoch, made at
/// the answer's own time), for a plan: the envelope is strict and its
/// shape a plan-schema event (`protocol.rs`, `Quote`; a parsed plan must
/// reserialize byte for byte), so the words for its epochs stand on the
/// verbs' presentation beside it, each named for the epoch's path in the
/// envelope and `_age`. Empty, and absent, until [`Planned::aged`].
#[derive(Clone, Debug, Default, Serialize)]
pub struct PlanAges {
    /// `plan.generated_at` at the answer's time: how old the plan is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at_age: Option<String>,
    /// `plan.basis.snapshot_taken_at` measured from the plan's own
    /// `generated_at`, as the listings' are (C163: every time a document
    /// carries has its words beside it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_taken_at_age: Option<String>,
    /// `plan.basis.stash_listing.fetched_at` measured from the plan's own
    /// `generated_at`, as its text says the facts' age (`3h before
    /// generated_at`), `never` where the stashes were never listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stash_listing_fetched_at_age: Option<String>,
    /// `plan.basis.character_listing.fetched_at`, the same way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_listing_fetched_at_age: Option<String>,
    /// `plan.quote.observed_at` at the answer's time, where a quote
    /// stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_observed_at_age: Option<String>,
    /// The answer's time these words were said at, the one instant every
    /// frontend renders the plan at (a text that read the clock again
    /// after the quote would say another age than the words beside it).
    /// None until [`Planned::aged`]; never serialized.
    #[serde(skip)]
    pub at: Option<i64>,
}

/// The spans a plan's ages are said from, in seconds (C53): the plan's
/// own age at `now`, the answer's time, and each listing's age before
/// the plan's `generated_at`. One derivation of the plan's epochs, which
/// [`PlanAges`]' words and every frontend's text read, never derived a
/// second time; each frontend keeps its own words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanSpans {
    /// `now` less `generated_at`, saturating.
    pub plan: i64,
    /// `generated_at` less the stash listing's `fetched_at`; none where
    /// the stashes were never listed.
    pub stash_listing: Option<i64>,
    /// The same for the character listing.
    pub character_listing: Option<i64>,
}

impl PlanSpans {
    /// `plan`'s spans at `now`.
    pub fn of(plan: &RefreshPlan, now: i64) -> PlanSpans {
        let before = |l: Option<&acquisition_store::ListingBasis>| {
            l.map(|l| plan.generated_at.saturating_sub(l.fetched_at))
        };
        PlanSpans {
            plan: now.saturating_sub(plan.generated_at),
            stash_listing: before(plan.basis.stash_listing.as_ref()),
            character_listing: before(plan.basis.character_listing.as_ref()),
        }
    }
}

impl Planned {
    /// The plan's ages said at `now`, the answer's time; the snapshot's
    /// and the listings' from the plan's own `generated_at`, as its text
    /// measures the listings' ([`PlanSpans`]); and the league note's list
    /// fetch at `now` too, so a note recorded in a saved document is said
    /// at its reading, never at its compile.
    /// The envelope is untouched.
    pub fn aged(mut self, now: i64) -> Planned {
        if let Some(note) = &mut self.notes.league {
            note.list_fetched_at_age = acquisition_store::age::ago(now, note.list_fetched_at);
        }
        use acquisition_store::age::{ago, before, span, span_ago};
        let plan = &self.plan;
        let spans = PlanSpans::of(plan, now);
        let listing = |s: Option<i64>| {
            s.map_or_else(
                || "never".into(),
                |s| format!("{} before generated_at", span(s)),
            )
        };
        self.ages = PlanAges {
            generated_at_age: Some(span_ago(spans.plan)),
            snapshot_taken_at_age: Some(before(
                "generated_at",
                plan.generated_at,
                Some(plan.basis.snapshot_taken_at),
            )),
            stash_listing_fetched_at_age: Some(listing(spans.stash_listing)),
            character_listing_fetched_at_age: Some(listing(spans.character_listing)),
            quote_observed_at_age: plan.quote.as_ref().map(|q| ago(now, Some(q.observed_at))),
            at: Some(now),
        };
        self
    }
}

/// The members of [`PlanAges`] as a plan document writes them: words for
/// a reader at the answer's time, accepted in a saved document and never
/// read, since a reading says them again ([`Planned::aged`]). Held to
/// the type by `the_reader_knows_every_member_a_plan_document_writes`,
/// which reads back a document with every member present.
const AGES: [&str; 5] = [
    "generated_at_age",
    "snapshot_taken_at_age",
    "stash_listing_fetched_at_age",
    "character_listing_fetched_at_age",
    "quote_observed_at_age",
];

/// C38 (a plan is a strict, binding envelope) and C46 (one reader for
/// every door): a serialized plan as an apply or a review takes it, the
/// document [`Planned`] serializes (what `refresh_plan`, the plan page
/// and `acq refresh --plan --json` answer) or its envelope alone. The
/// form is told by its shape, never by a parse tried and fallen back
/// from: a top level holding the document's `plan` is the document;
/// anything else is read as a bare envelope. So a malformed plan is
/// refused in the words of the form it was read as. The envelope refuses
/// a field it does not know, so no envelope has a `plan` of its own and
/// the two shapes never overlap.
///
/// A document is read in one pass, each member alone and named by its key
/// in a refusal, and a member beside `plan` is accepted only as exactly
/// what a plan document writes there: `plan` first, strictly as the
/// envelope; then each observation its compile recorded (`quote_note`,
/// `notes`, `uncovered_tabs`) read by its own type and written back equal
/// to the member as given, returned as recorded for a review to say
/// again; each age accepted as words and not read, since a reading says
/// them again ([`Planned::aged`]); any other member refused, one of the
/// envelope's own at the top (a second action set beside the reviewed
/// one) naming the set under `plan`. Nothing beside the envelope
/// authorizes anything: an apply takes the returned `plan` alone.
pub fn read_plan(value: &Value) -> Result<Planned, Fault> {
    let (Some(envelope), Some(document)) = (value.get("plan"), value.as_object()) else {
        return Ok(Planned {
            plan: RefreshPlan::from_value(value).map_err(Fault::from)?,
            ages: PlanAges::default(),
            quote_note: None,
            notes: PlanNotes::default(),
            uncovered_tabs: None,
        });
    };
    // a member is what a document writes there, exactly: read by its type
    // and written back as given, so no other form serde would read (a
    // struct as a list, a field spelled otherwise) passes
    fn recorded<T: serde::de::DeserializeOwned + Serialize>(
        key: &str,
        member: &Value,
    ) -> Result<T, Fault> {
        let not_written = |why: String| {
            document_refused(format!(
                "the plan document's `{key}` is not what a plan document writes there{why}"
            ))
        };
        let read = T::deserialize(member).map_err(|e| not_written(format!(" ({e})")))?;
        match serde_json::to_value(&read) {
            Ok(written) if written == *member => Ok(read),
            _ => Err(not_written(String::new())),
        }
    }
    // the envelope first, so a document whose `plan` is not one is refused
    // for that in the planner's words, whatever lies beside it
    let plan = RefreshPlan::from_value(envelope).map_err(|e| match e {
        PlanError::MalformedPlan { detail } => Fault::Plan(PlanError::MalformedPlan {
            detail: format!("the plan document's `plan`, the envelope it carries: {detail}"),
        }),
        other => Fault::Plan(other),
    })?;
    let mut quote_note = None;
    let mut notes = PlanNotes::default();
    let mut uncovered_tabs = None;
    for (key, member) in document {
        match key.as_str() {
            "plan" => {}
            "quote_note" => quote_note = Some(QuoteNote::Recorded(recorded(key, member)?)),
            "notes" => {
                notes = recorded(key, member)?;
                if notes.is_empty() {
                    return Err(document_refused(
                        "the plan document's `notes` notes nothing, which a plan document never \
                         writes"
                            .into(),
                    ));
                }
            }
            "uncovered_tabs" => uncovered_tabs = Some(recorded(key, member)?),
            // an age is words, never read: a reading says it again
            age if AGES.contains(&age) => {
                if !member.is_string() {
                    return Err(document_refused(format!(
                        "the plan document's `{age}` is not what a plan document writes there \
                         (an age in words)"
                    )));
                }
            }
            stray if envelope.get(stray).is_some() => {
                return Err(document_refused(format!(
                    "the plan document carries `{stray}` beside its `plan`, a second copy of the \
                     envelope's own, and the one reviewed is `plan.{stray}`"
                )));
            }
            stray => {
                return Err(document_refused(format!(
                    "the plan document carries `{stray}`, which a plan document does not write"
                )));
            }
        }
    }
    Ok(Planned {
        plan,
        ages: PlanAges::default(),
        quote_note,
        notes,
        uncovered_tabs,
    })
}

/// The one refusal of a member beside a plan document's `plan`
/// ([`read_plan`]): what is wrong, then always the way on. A `plan` that
/// is no envelope is refused in the planner's own words instead, since
/// handing it alone would not help.
fn document_refused(what: String) -> Fault {
    Fault::Plan(PlanError::MalformedPlan {
        detail: format!("{what}: hand the document as it was answered, or its `plan` alone"),
    })
}

/// How many tabs and characters the plan skipped: every apply answer
/// says so, so an empty or spent plan's nothing says which nothing (C53).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Skipped {
    pub tabs: usize,
    pub characters: usize,
}

impl Skipped {
    /// C53 (every nothing says which nothing): the plan's skipped tabs
    /// and characters, counted.
    pub fn of(plan: &RefreshPlan) -> Skipped {
        Skipped {
            tabs: plan.skipped_tabs.len(),
            characters: plan.skipped_characters.len(),
        }
    }
}

/// C42: how many actions the budget a plan was compiled under left out,
/// said beside `skipped` in every answer that says it; none for a plan
/// given no budget.
fn left_out(plan: &RefreshPlan) -> Option<u64> {
    plan.budget.map(|b| b.left_out)
}

/// What applying a plan did (C38, C111), one arm per outcome; each
/// frontend's renderer matches it whole. Every arm that says what the
/// plan skipped says what its budget left out beside it, where it was
/// compiled under one (C42).
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Apply {
    /// The plan authorizes no requests: no daemon was contacted.
    Nothing {
        applied: bool,
        requests: u64,
        note: String,
        skipped: Skipped,
        #[serde(skip_serializing_if = "Option::is_none")]
        left_out: Option<u64>,
    },
    /// Every request of the plan is spent (C111): fetched after it was
    /// compiled, or held by a job. `remaining_requests` is what a plan
    /// compiled now would fetch, `None` while a queued request has not
    /// landed (or the compile failed).
    Spent {
        applied: bool,
        requests: u64,
        note: String,
        spent: Vec<Spent>,
        skipped: Skipped,
        #[serde(skip_serializing_if = "Option::is_none")]
        left_out: Option<u64>,
        remaining_requests: Option<u64>,
    },
    /// The unspent actions went to the daemon as one `apply` job.
    Submitted(Submitted),
}

/// An apply the daemon admitted as a job.
#[derive(Debug, Serialize)]
pub struct Submitted {
    pub job_id: u64,
    pub account: String,
    pub requests: usize,
    pub spent: Vec<Spent>,
    pub skipped: Skipped,
    /// What the plan's budget left out (C42); none for a plan given no
    /// budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<u64>,
}

/// The store's status just before an apply's submit, its event watermark
/// included: what [`Opened::landed`] measures the apply's changes from,
/// since what changed is a difference of two statuses. Taken only by
/// [`Opened::apply_to_land`], for the caller that will ask what landed
/// (#214: a full status read on every apply would serve no surface but
/// the CLI's); its one reader is `landed`.
#[derive(Debug)]
pub struct Watermark(Box<Status>);

/// What an apply did once its job finished: its job's result, made by
/// the one derivation every result is (`jobs::result_live`: the outcome,
/// `job_id` and `account`, the times, a failure's kind, its first failed
/// children and the way on, spelled per surface by [`Landed::offered`];
/// C165), then the store's changes since the submit and what a plan
/// compiled now would still fetch (C53: the next action), and what the
/// plan's budget left out (C42), which a selection's answer has no
/// `remaining_requests` to say.
#[derive(Debug, Serialize)]
pub struct Landed {
    #[serde(flatten)]
    pub result: JobResult,
    pub store_changes: StoreChanges,
    pub remaining_requests: Option<u64>,
    pub spent: Vec<Spent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<u64>,
}

impl Landed {
    /// The landing with its result's way on spelled by `surface`
    /// ([`JobResult::offered`]).
    pub fn offered(mut self, surface: &dyn crate::refusal::Surface) -> Landed {
        self.result = self.result.offered(surface);
        self
    }
}

/// What the store recorded between an apply's submit and its end: the
/// answer to "what changed", read from the facts rather than inferred
/// from the job.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct StoreChanges {
    pub responses: i64,
    pub added: usize,
    pub changed: usize,
    pub moved: usize,
    pub removed: usize,
    pub locations: usize,
}

impl StoreChanges {
    /// C34 (facts through the store): the difference between `before`
    /// and the store now, and the item events committed after `before`
    /// was taken: by its event watermark, never by the clock, whose whole
    /// seconds let two applies in one second count each other's events.
    pub fn since(store: &Store, before: &Status) -> Result<StoreChanges, Fault> {
        let after = store.status().map_err(Fault::Other)?;
        let events = store
            .events_after(before.last_event, 1_000_000)
            .map_err(Fault::Other)?;
        let mut out = StoreChanges {
            responses: after.responses - before.responses,
            ..Default::default()
        };
        let mut locations = BTreeSet::new();
        for e in &events {
            match e.kind.as_str() {
                "added" => out.added += 1,
                "changed" => out.changed += 1,
                "moved" => out.moved += 1,
                "removed" => out.removed += 1,
                _ => {}
            }
            for loc in [&e.from_location, &e.to_location].into_iter().flatten() {
                locations.insert(loc.clone());
            }
        }
        out.locations = locations.len();
        Ok(out)
    }
}

/// C39 (the planner, offline) and C46: the one compile every frontend
/// calls, from a snapshot, cut to `budget` where one is given (C42). A
/// snapshot with no policy is [`Fault::NoSyncPolicy`] naming the account
/// `username`; a league the policy does not cover is [`Fault::NotCovered`]
/// as the account, whose refusal offers the leagues it does. Each way
/// names it by `selector` (#479).
pub fn compile(
    provider: &str,
    snapshot: &RefreshSnapshot,
    username: &str,
    selector: &Selector,
    now: i64,
    budget: Option<NonZeroU64>,
) -> Result<RefreshPlan, Fault> {
    plan_refresh(provider, snapshot, now, budget).map_err(|e| match e {
        acquisition_plan::PlanError::NoSyncPolicy => Fault::NoSyncPolicy {
            username: username.to_string(),
            selector: selector.clone(),
        },
        acquisition_plan::PlanError::LeagueNotCovered {
            realm,
            league,
            covered,
        } => Fault::NotCovered {
            username: username.to_string(),
            selector: selector.clone(),
            realm,
            league,
            covered,
        },
        other => Fault::from(other),
    })
}

/// C10 (an observation never spawns) and C46: ask the daemon running in
/// the world at `world` (C147, the frontend's) to quote the plan, within
/// [`QUOTE_TIMEOUT`]. Never fails: the plan is the deliverable, and
/// `quote_note` says why a quote is absent.
pub async fn quote(world: &Path, plan: RefreshPlan) -> Planned {
    quote_within(world, plan, QUOTE_TIMEOUT).await
}

/// C10 (an observation never spawns): [`quote`] under another bound,
/// for a test that stages a wedged peer.
pub async fn quote_within(world: &Path, plan: RefreshPlan, limit: Duration) -> Planned {
    // C210 (an account is its id on the socket): the quote is asked for
    // under the plan's account id, which `with_quote` requires it to name
    let account = plan.account_uuid.clone();
    let jobs: Vec<QuoteJob> = plan
        .actions
        .iter()
        .map(|action| {
            let (kind, params) = action.job();
            QuoteJob {
                kind: kind.into(),
                params,
            }
        })
        .collect();
    let attempt = async {
        let mut client = match Client::observe_at(world).await {
            Ok(Observed::Compatible(client)) => client,
            Ok(Observed::Absent) => return Err(QuoteNote::NoDaemon),
            Ok(Observed::Incompatible(found)) => return Err(QuoteNote::Other(found.to_string())),
            Ok(Observed::Unresponsive(found)) => return Err(QuoteNote::Other(found.to_string())),
            Err(e) => return Err(QuoteNote::Other(format!("{e:#}"))),
        };
        client.quote(jobs, Some(account)).await.map_err(|e| {
            let why = format!("{e:#}");
            // The daemon observed no session for the account; every other
            // miss observed none and says none
            match DaemonError::find(&e) {
                Some(refused) if refused.kind == ErrorKind::NotLoggedIn => {
                    QuoteNote::NotLoggedIn(why)
                }
                _ => QuoteNote::Other(why),
            }
        })
    };
    let miss = match tokio::time::timeout(limit, attempt).await {
        Err(_) => QuoteNote::Timeout(limit),
        Ok(Err(miss)) => miss,
        Ok(Ok(quote)) => match plan.clone().with_quote(quote) {
            Ok(enriched) => {
                return Planned {
                    plan: enriched,
                    ages: PlanAges::default(),
                    quote_note: None,
                    notes: PlanNotes::default(),
                    uncovered_tabs: None,
                };
            }
            // The daemon answered about something other than this plan —
            // a planner/daemon disagreement worth seeing, not hiding.
            Err(e) => QuoteNote::Rejected(e.to_string()),
        },
    };
    Planned {
        plan,
        ages: PlanAges::default(),
        quote_note: Some(miss),
        notes: PlanNotes::default(),
        uncovered_tabs: None,
    }
}

/// Why a plan's quote is absent (C10: the plan is the deliverable, the
/// quote decoration). Each frontend reads the cause from the variant and
/// words its own view; `Display` is the note's one sentence per cause,
/// and the JSON `quote_note` is that sentence on every surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuoteNote {
    /// No daemon runs: the common case, without an OS error — a plan
    /// never spawns a daemon, so whether spawning is allowed is beside
    /// the point.
    NoDaemon,
    /// The daemon did not answer within the bound.
    Timeout(Duration),
    /// The daemon answered about something other than this plan.
    Rejected(String),
    /// The daemon refused the quote `not_logged_in`: it holds no session
    /// for the plan's account. Its sentence is [`QuoteNote::Other`]'s,
    /// so the JSON and the CLI's text say it as any other miss; a page
    /// reads the variant.
    NotLoggedIn(String),
    /// Another daemon, an unresponsive peer, a failed conversation: its
    /// words.
    Other(String),
    /// The note a saved plan document recorded at its compile, read back
    /// whole ([`read_plan`]): its sentence as written, whatever its cause.
    Recorded(String),
}

impl std::fmt::Display for QuoteNote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuoteNote::NoDaemon => f.write_str(
                "no quote: no daemon running (the plan needs none; a running daemon adds its ETA)",
            ),
            QuoteNote::Timeout(limit) => write!(
                f,
                "no quote: the daemon did not answer within {limit:?} — plan compiled offline"
            ),
            QuoteNote::Rejected(e) => write!(f, "daemon quote rejected: {e}"),
            QuoteNote::NotLoggedIn(why) | QuoteNote::Other(why) => {
                write!(f, "no quote: {why} — plan compiled offline")
            }
            QuoteNote::Recorded(said) => f.write_str(said),
        }
    }
}

impl Serialize for QuoteNote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// C111, in words both readers accept: how many of a plan's requests
/// were spent before this apply and by what — fetched since (with the
/// latest's age), or held by the daemon (naming the jobs). No command:
/// each frontend adds its own way to wait.
pub fn spent_phrase(spent: &[Spent], now: i64) -> String {
    let fetched: Vec<i64> = spent
        .iter()
        .filter_map(|s| match s.by {
            SpentBy::Fetched { fetched_at, .. } => Some(fetched_at),
            SpentBy::Queued { .. } => None,
        })
        .collect();
    let owners = holding_jobs(spent);
    let queued = spent
        .iter()
        .filter(|s| matches!(s.by, SpentBy::Queued { .. }))
        .count();
    let mut parts = Vec::new();
    if let Some(latest) = fetched.iter().max() {
        parts.push(format!(
            "{} fetched after it was compiled, the latest {} ago",
            fetched.len(),
            acquisition_store::age::span(now - latest)
        ));
    }
    if !owners.is_empty() {
        let names: Vec<String> = owners.iter().map(u64::to_string).collect();
        parts.push(format!(
            "{queued} waiting or running in {} {}",
            if owners.len() == 1 { "job" } else { "jobs" },
            names.join(", ")
        ));
    }
    parts.join(", ")
}

/// C53: the spent requests' fetches said as ages at `now`, the
/// answer's time.
fn aged(spent: Vec<Spent>, now: i64) -> Vec<Spent> {
    spent.into_iter().map(|s| s.aged(now)).collect()
}

/// C111 (a request spent once): the jobs holding a plan's queued
/// requests, a parent in its children's place, sorted — what a frontend
/// names as the job to wait for.
pub fn holding_jobs(spent: &[Spent]) -> Vec<u64> {
    let mut owners: Vec<u64> = spent
        .iter()
        .filter_map(|s| match s.by {
            SpentBy::Queued { job_id, parent } => Some(parent.unwrap_or(job_id)),
            SpentBy::Fetched { .. } => None,
        })
        .collect();
    owners.sort_unstable();
    owners.dedup();
    owners
}

/// The note of an apply with nothing to send.
pub const NOTHING_TO_DO: &str = "nothing to do: the plan authorizes no requests";

impl Opened {
    fn snapshot(&self, realm: Realm, league: &str) -> Result<RefreshSnapshot, Fault> {
        self.facts
            .refresh_snapshot(realm.as_str(), league, &self.intent)
            .map_err(Fault::Other)
    }

    /// C39 and C46: the stored policy and the facts on record compiled
    /// into a plan for one (realm, league), offline, cut to `budget`
    /// where one is given (C42).
    pub fn compile(
        &self,
        realm: Realm,
        league: &str,
        now: i64,
        budget: Option<NonZeroU64>,
    ) -> Result<RefreshPlan, Fault> {
        let snapshot = self.snapshot(realm, league)?;
        compile(
            self.account.frontend.provider,
            &snapshot,
            &self.account.entry.username,
            &self.account.selector,
            now,
            budget,
        )
    }

    /// C39 then C10: compile, cut to `budget` where one is given (C42:
    /// before the quote, so the quote is of the plan cut), then ask a
    /// running daemon's quote; the compile's notes (C126) from the same
    /// snapshot.
    pub async fn plan(
        &mut self,
        realm: Realm,
        league: &str,
        budget: Option<NonZeroU64>,
    ) -> Result<Planned, Fault> {
        let snapshot = self.snapshot(realm, league)?;
        // One read of the clock: the plan's `generated_at`, its notes and
        // its ages all say one instant (a fresh plan read twice could say
        // `1s ago`).
        let now = acquisition_store::now();
        let plan = compile(
            self.account.frontend.provider,
            &snapshot,
            &self.account.entry.username,
            &self.account.selector,
            now,
            budget,
        )?;
        let mut planned = quote(&self.account.frontend.root, plan).await;
        planned.notes = plan_notes(&snapshot, now, planned.plan.generated_at);
        planned.uncovered_tabs = UncoveredTabs::of(&snapshot);
        Ok(planned.aged(now))
    }

    /// C44: an explicit selection compiled into a plan for one
    /// (realm, league) over the same snapshot, with no stored policy, cut
    /// to `budget` where one is given (C42).
    pub fn compile_selection(
        &self,
        realm: Realm,
        league: &str,
        selection: &PlanSelection,
        now: i64,
        budget: Option<NonZeroU64>,
    ) -> Result<RefreshPlan, Fault> {
        let snapshot = self.snapshot(realm, league)?;
        plan_selection(
            self.account.frontend.provider,
            &snapshot,
            selection,
            now,
            budget,
        )
        .map_err(Fault::from)
    }

    /// The selection compiled, then a running daemon's quote, as
    /// [`Opened::plan`] is for the policy: the page's "Refresh selected"
    /// and the CLI's `refresh --tabs` land here.
    pub async fn plan_selection(
        &mut self,
        realm: Realm,
        league: &str,
        selection: &PlanSelection,
        budget: Option<NonZeroU64>,
    ) -> Result<Planned, Fault> {
        let now = acquisition_store::now();
        let plan = self.compile_selection(realm, league, selection, now, budget)?;
        Ok(quote(&self.account.frontend.root, plan).await.aged(now))
    }

    /// What a plan compiled now over the facts would fetch, under no
    /// budget (C42: what is left, not what one apply would send): `None` when
    /// the compile fails, the apply's own answer standing without it, and
    /// for a selection plan, whose own selection would fetch it all again
    /// by name, so no count of it says what is left.
    fn remaining(&self, plan: &RefreshPlan) -> Option<u64> {
        if plan.basis.selection.is_some() {
            return None;
        }
        self.snapshot(plan.realm, &plan.league)
            .ok()
            .and_then(|snapshot| {
                plan_refresh(
                    self.account.frontend.provider,
                    &snapshot,
                    acquisition_store::now(),
                    None,
                )
                .ok()
            })
            .map(|next| next.logical_requests)
    }

    /// C38 (plans are binding), C44 (the spend gate) and C111 (a request
    /// spent once): apply a reviewed plan's unspent actions as one
    /// `apply` job. The gate runs before any daemon contact and an empty
    /// plan contacts none. What was fetched after the plan's snapshot is
    /// read from the store; only when something is left is the daemon
    /// asked what it holds, on the connection the submit needs, and the
    /// facts read again after that list, so a fetch finishing between the
    /// two reads is in one of them.
    ///
    /// `client` is the connection: one the caller holds is used, and one
    /// this verb opens through the frontend's use door is left there, so
    /// the caller can say a daemon was started (C3) and wait on it.
    ///
    /// It takes no budget: a plan is cut where it is compiled (C42), and
    /// applying cuts nothing.
    pub async fn apply(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
    ) -> Result<Apply, Fault> {
        Ok(self.applying(plan, client, false).await?.0)
    }

    /// [`Opened::apply`], for a caller that will wait and say what landed:
    /// the store's [`Watermark`] is read just before the submit and
    /// returned beside an [`Apply::Submitted`], for [`Opened::landed`];
    /// none beside the other arms, which submit nothing.
    pub async fn apply_to_land(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
    ) -> Result<(Apply, Option<Watermark>), Fault> {
        self.applying(plan, client, true).await
    }

    async fn applying(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
        watch: bool,
    ) -> Result<(Apply, Option<Watermark>), Fault> {
        let frontend = self.account.frontend.clone();
        let username = self.account.entry.username.clone();
        plan.check_spendable(
            frontend.provider,
            self.account.entry.uuid.as_deref(),
            &self.intent,
        )
        .map_err(|error| match error {
            acquisition_plan::SpendError::PolicyGone { .. }
            | acquisition_plan::SpendError::PolicyMoved { .. } => Fault::Replan {
                error: Box::new(error),
                username: username.clone(),
                selector: self.account.selector.clone(),
                realm: plan.realm,
                league: plan.league.clone(),
                max_requests: plan.budget.map(|b| b.max_requests),
            },
            other => Fault::Spend(other),
        })?;
        let skipped = Skipped::of(plan);
        if plan.actions.is_empty() {
            // A strict subset of zero actions is satisfied by doing
            // nothing; the plan's own skipped and unknown reporting says
            // why it is empty.
            return Ok((
                Apply::Nothing {
                    applied: false,
                    requests: 0,
                    note: NOTHING_TO_DO.into(),
                    skipped,
                    left_out: left_out(plan),
                },
                None,
            ));
        }
        let facts = self.snapshot(plan.realm, &plan.league)?;
        let (mut unspent, mut spent) = plan.unspent(&facts, &[]);
        if !unspent.is_empty() {
            if client.is_none() {
                *client = Some(frontend.connect().await?);
            }
            if let Some(connected) = client.as_mut() {
                let jobs = crate::jobs::every(connected, ListState::Open).await?;
                let facts = self.snapshot(plan.realm, &plan.league)?;
                (unspent, spent) = plan.unspent(&facts, &jobs);
            }
        }
        // C53: each fetch that spent a request said as an age at the
        // answer's time, as the text says the latest
        let now = acquisition_store::now();
        let spent = aged(spent, now);
        let connected = match client.as_mut() {
            Some(connected) if !unspent.is_empty() => connected,
            _ => {
                // Queued requests have not landed, so what a plan compiled
                // now would fetch still counts them: no remaining count.
                let queued = spent.iter().any(|s| matches!(s.by, SpentBy::Queued { .. }));
                let remaining_requests = if queued { None } else { self.remaining(plan) };
                return Ok((
                    Apply::Spent {
                        applied: false,
                        requests: 0,
                        note: format!(
                            "nothing to do: every request of this plan is spent — {}",
                            spent_phrase(&spent, now)
                        ),
                        spent,
                        skipped,
                        left_out: left_out(plan),
                        remaining_requests,
                    },
                    None,
                ));
            }
        };
        let before = if watch {
            Some(Watermark(Box::new(
                self.facts.status().map_err(Fault::Other)?,
            )))
        } else {
            None
        };
        let job_id = submit(
            &frontend,
            connected,
            "apply",
            apply_params_of(&unspent),
            0,
            // C210: the job is submitted under the plan's account id,
            // which `check_spendable` found to be this door's account
            Some(&plan.account_uuid),
        )
        .await?;
        Ok((
            Apply::Submitted(Submitted {
                job_id,
                account: plan.account_uuid.clone(),
                requests: unspent.len(),
                spent,
                skipped,
                left_out: left_out(plan),
            }),
            before,
        ))
    }

    /// C53 (the next action) and C34: wait for a submitted apply, then
    /// say what landed — the outcome, the store's changes since the
    /// submit, and what the plan's (realm, league) still wants.
    pub async fn landed(
        &mut self,
        client: &mut Client,
        plan: &RefreshPlan,
        submitted: Submitted,
        before: Watermark,
        progress: Option<&mut (dyn FnMut(&Progress) + Send)>,
    ) -> Result<Landed, Fault> {
        wait(client, submitted.job_id, progress).await?;
        let mut result = result_live(client, submitted.job_id).await?;
        // the account the apply was submitted as, whatever the status says
        result.account = Some(submitted.account);
        let store_changes = StoreChanges::since(&self.facts, &before.0)?;
        Ok(Landed {
            result,
            store_changes,
            remaining_requests: self.remaining(plan),
            spent: aged(submitted.spent, acquisition_store::now()),
            left_out: submitted.left_out,
        })
    }
}
