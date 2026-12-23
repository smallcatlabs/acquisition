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
    PlanError, PlanNotes, PlanSelection, RefreshAction, RefreshPlan, Spent, SpentBy, SyncPolicy,
    apply_params_of, plan_notes, plan_refresh, plan_selection,
};
use acquisition_protocol::job::{JobInfo, Outcome};
use acquisition_protocol::protocol::{ErrorKind, ListState, QuoteJob};
use acquisition_protocol::realm::Realm;
use acquisition_store::{RefreshSnapshot, Selector, Status, Store};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fault::Fault;
use crate::frontend::{Frontend, Opened};
use crate::jobs::{JobResult, Progress, Watch, result_live, submit, wait};
use crate::refusal::Way;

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

/// The requests a refresh to its end has sent, over its rounds: each is
/// sent once, so it ends however short the policy's age is, and whatever
/// a listing goes on disputing.
#[derive(Debug, Default)]
pub struct Sent(BTreeSet<String>);

impl Sent {
    fn key(action: &RefreshAction) -> String {
        let (kind, params) = action.job();
        format!("{kind} {params}")
    }

    fn holds(&self, action: &RefreshAction) -> bool {
        self.0.contains(&Sent::key(action))
    }

    /// Whether `plan` holds a request not sent yet: whether there is a
    /// round after this one.
    pub fn leaves(&self, plan: &RefreshPlan) -> bool {
        plan.actions.iter().any(|action| !self.holds(action))
    }
}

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
            max_requests: budget,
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
        Ok(self
            .applying(plan, client, false, &Sent::default())
            .await?
            .0)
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
        self.applying(plan, client, true, &Sent::default()).await
    }

    /// [`Opened::apply_to_land`] of one round of a refresh that goes on to
    /// its end: the actions of `plan` that no round before it sent, a
    /// subset (C38), added to `sent` once submitted.
    pub async fn apply_next(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
        sent: &mut Sent,
    ) -> Result<(Apply, Option<Watermark>), Fault> {
        let applied = self.applying(plan, client, true, sent).await?;
        if matches!(applied.0, Apply::Submitted(_)) {
            sent.0.extend(plan.actions.iter().map(Sent::key));
        }
        Ok(applied)
    }

    async fn applying(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
        watch: bool,
        sent: &Sent,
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
        unspent.retain(|action| !sent.holds(action));
        if !unspent.is_empty() {
            if client.is_none() {
                *client = Some(frontend.connect().await?);
            }
            if let Some(connected) = client.as_mut() {
                let jobs = crate::jobs::every(connected, ListState::Open).await?;
                let facts = self.snapshot(plan.realm, &plan.league)?;
                (unspent, spent) = plan.unspent(&facts, &jobs);
                unspent.retain(|action| !sent.holds(action));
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
    /// submit, and what the plan's (realm, league) still wants. `jobs`
    /// is the caller's command that lists jobs, which a halt's refusal
    /// names ([`wait`]).
    pub async fn landed(
        &mut self,
        client: &mut Client,
        plan: &RefreshPlan,
        submitted: Submitted,
        before: Watermark,
        progress: Option<&mut (dyn FnMut(&Progress) + Send)>,
        jobs: Option<&str>,
    ) -> Result<Landed, Fault> {
        wait(client, submitted.job_id, progress, jobs).await?;
        let result = result_live(client, submitted.job_id).await?;
        self.landing(plan, &submitted, &before, result)
    }

    /// What follows the wait in [`Opened::landed`], for a caller that read
    /// the end itself (a [`Round`]): `result`, the submitted apply's end
    /// as the daemon or the ledger gave it, said as the account it was
    /// submitted as, then the store's changes since `before` and what the
    /// plan's (realm, league) still wants.
    pub fn landing(
        &self,
        plan: &RefreshPlan,
        submitted: &Submitted,
        before: &Watermark,
        mut result: JobResult,
    ) -> Result<Landed, Fault> {
        // the account the apply was submitted as, whatever the status says
        result.account = Some(submitted.account.clone());
        let store_changes = StoreChanges::since(&self.facts, &before.0)?;
        Ok(Landed {
            result,
            store_changes,
            remaining_requests: self.remaining(plan),
            spent: aged(submitted.spent.clone(), acquisition_store::now()),
            left_out: submitted.left_out,
        })
    }
}

// ---- one round of a refresh, for a frontend that does not wait -------------

/// One round of `acq refresh --apply` for a frontend that does not wait
/// on it (C232, a click in the desktop window is a command typed at the
/// terminal), or every round of it to the end, each in the last one's
/// place ([`crate::frontend::Account::round_to_end`]): started, read,
/// stopped and its end read, each one call, in the terminal's sentences.
/// It computes
/// nothing the apply, the wait and the cancel do not: it calls them.
///
/// It holds no connection between calls (C233, a window holds none): a
/// reading observes the daemon, never starts one, and a round that is
/// over, or that submitted nothing, contacts none; when a window looks for
/// a round it did not submit is [`crate::refreshes`]'s. Its job is the
/// daemon's, which outlives the round (C27, a client that disappears
/// leaves its jobs running).
///
/// One it did not submit ([`Round::found`]) is read, stopped and ended the
/// same, and leaves out what only its submitter knows.
pub struct Round {
    frontend: Frontend,
    /// What the terminal prints before it waits; of a refresh found, the
    /// job it is ([`crate::words::found_line`]).
    applied: String,
    /// The round's job, whatever came of it.
    job_id: Option<u64>,
    /// While the round's job is open: what its end is said from.
    watched: Option<Watched>,
    /// The last progress line a daemon gave.
    progress: Option<String>,
    /// The last reading's fault alone; a halt the wait would end on, once
    /// the round is over.
    fault: Option<Fault>,
    /// The job's report and its way on, at its end.
    report: Option<String>,
    /// This submitter's: the changes, and what is left after a success.
    landed: Option<String>,
    /// Of a refresh found that ended in a success: what says what is left,
    /// where it was all of one league.
    left: Option<(Way, String)>,
    /// Of a refresh that goes on to its end: what its next round needs;
    /// none for one round alone, for one found, and once it is stopped.
    onward: Option<Onward>,
    /// The jobs of the rounds before this one.
    before: Vec<u64>,
}

/// A refresh that goes on: a round is the league's plan as it stands once
/// the round before it landed, less what was sent.
struct Onward {
    realm: Realm,
    league: String,
    sent: Sent,
}

/// What a round watching its job holds.
struct Watched {
    job_id: u64,
    watch: Watch,
    origin: Origin,
}

/// What a round says its end from.
enum Origin {
    /// The round submitted its job: what the changes and what is left are
    /// measured from.
    Submitted(Box<Began>),
    /// The job was found: the way to what is left in its one league, and
    /// that league as a window's chooser names it, its realm always said:
    /// the way acts on the league chosen, which may be another.
    Found(Option<(Way, String)>),
}

/// What only the submitter of a job knows of it.
struct Began {
    opened: Opened,
    plan: RefreshPlan,
    submitted: Submitted,
    before: Watermark,
}

/// The seconds to a round's next reading while its job is open, as the
/// terminal's wait reads on.
const AGAIN: u64 = 1;
/// The seconds to the next reading after one that met a fault: no
/// daemon, another daemon, a stalled peer.
const AGAIN_AFTER_A_FAULT: u64 = 5;

/// All a page is handed of a [`Round`] ([`Round::document`]): each key
/// absent where it has nothing to say, the texts in the order a page
/// draws them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RoundDocument {
    /// The job the round is of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<u64>,
    /// Whether the round still watches its job.
    pub open: bool,
    /// What the terminal prints before it waits: the line of the job
    /// submitted, a spent plan's note and what is left, or the empty
    /// plan's words.
    pub applied: String,
    /// The last progress line a daemon gave, which stays above the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<String>,
    /// The last reading's fault, in the spelling's words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    /// The job's report and its way on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<String>,
    /// What changed since the click, and after a success, what is left;
    /// of a refresh found, after a success, the way to what is left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landed: Option<String>,
    /// The seconds to the next reading, while the round is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<u64>,
}

impl crate::frontend::Account {
    /// C232: one round of `acq refresh --apply` for the league `league`
    /// on the realm the word `realm` names, as the terminal starts one
    /// with no plan file: the stored policy compiled now, its unspent
    /// requests submitted as one job through the use door, or the
    /// nothing a spent or empty plan says. A word that names no realm is
    /// refused in the one sentence every frontend's reader says, kind
    /// `refused`, before anything is opened. The account is opened
    /// read-only, so no ask of a frontend waits behind it, and the
    /// connection the submit took is dropped before this returns.
    pub async fn round(&self, realm: &str, league: &str) -> Result<Round, Fault> {
        self.rounds(realm, league, false).await
    }

    /// `acq refresh --apply --to-end`: [`Account::round`], and as each
    /// round's job succeeds the next one, submitted by the reading that
    /// found the end, on the connection it was read on, until a plan holds
    /// nothing not sent yet. A round that fails, is stopped, or whose end
    /// is read from the ledger with no daemon running is the last. The
    /// changes said at the end are of every round.
    ///
    /// [`Account::round`]: crate::frontend::Account::round
    pub async fn round_to_end(&self, realm: &str, league: &str) -> Result<Round, Fault> {
        self.rounds(realm, league, true).await
    }

    async fn rounds(&self, realm: &str, league: &str, to_end: bool) -> Result<Round, Fault> {
        let realm = crate::frontend::realm(realm).map_err(|e| Fault::Other(anyhow::anyhow!(e)))?;
        let mut opened = self.open_read_only()?;
        let plan = opened.compile(realm, league, acquisition_store::now(), None)?;
        let mut slot = None;
        let mut sent = Sent::default();
        let (applied, before) = opened.apply_next(&plan, &mut slot, &mut sent).await?;
        drop(slot);
        let now = acquisition_store::now();
        let (said, submitted) = match (applied, before) {
            (Apply::Submitted(submitted), Some(before)) => (
                crate::words::applying_line(&submitted, &plan, now, ""),
                Some((submitted, before)),
            ),
            (Apply::Submitted(_), None) => {
                return Err(Fault::Other(anyhow::anyhow!(
                    "the apply was submitted with no store watermark to say what landed from"
                )));
            }
            (
                Apply::Spent {
                    note,
                    remaining_requests,
                    ..
                },
                _,
            ) => {
                let left = crate::words::remaining_said(remaining_requests, &plan, None);
                (
                    [Some(note), left]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join("\n"),
                    None,
                )
            }
            (Apply::Nothing { .. }, _) => {
                (crate::words::render_nothing_to_do(&plan, now, true), None)
            }
        };
        let watched = submitted.map(|(submitted, before)| Watched {
            job_id: submitted.job_id,
            watch: Watch::default(),
            origin: Origin::Submitted(Box::new(Began {
                opened,
                plan,
                submitted,
                before,
            })),
        });
        let mut round = Round::of(self.frontend.clone(), said.trim_end().to_string(), watched);
        round.onward = to_end.then(|| Onward {
            realm,
            league: league.to_string(),
            sent,
        });
        Ok(round)
    }
}

impl Round {
    fn of(frontend: Frontend, applied: String, watched: Option<Watched>) -> Round {
        Round {
            frontend,
            applied,
            job_id: watched.as_ref().map(|w| w.job_id),
            watched,
            progress: None,
            fault: None,
            report: None,
            landed: None,
            left: None,
            onward: None,
            before: Vec::new(),
        }
    }

    /// The refresh `job` is, an open `apply` of `account` that this round
    /// did not submit: another frontend's, or this one's from before it
    /// was started again. What was already spent of its plan, what changed
    /// since its submit and what is left are its submitter's, and the
    /// round says none of them.
    pub fn found(account: &crate::frontend::Account, job: &JobInfo) -> Round {
        let leagues = crate::words::leagues_of(job);
        let left = match leagues.as_slice() {
            [(realm, league)] => Some((
                Way::RefreshApply {
                    account: account.selector.clone(),
                    realm: *realm,
                    league: league.clone(),
                    plan: None,
                    max_requests: None,
                },
                format!("{league} ({})", realm.as_str()),
            )),
            _ => None,
        };
        let watched = Watched {
            job_id: job.id,
            watch: Watch::default(),
            origin: Origin::Found(left),
        };
        Round::of(
            account.frontend.clone(),
            crate::words::found_line(job),
            Some(watched),
        )
    }

    /// The job this round is of, whatever came of it; none where it
    /// submitted nothing.
    pub fn job_id(&self) -> Option<u64> {
        self.job_id
    }

    /// Whether `id` is this round's job, or of a round before it.
    pub fn is_of(&self, id: u64) -> bool {
        self.job_id == Some(id) || self.before.contains(&id)
    }

    /// Whether the round still watches its job.
    pub fn open(&self) -> bool {
        self.watched.is_some()
    }

    /// One reading of the round's job, on a connection of its own that is
    /// dropped before this returns: the daemon observed, never started
    /// (C10), and the job read as the wait reads it, its progress asked.
    /// Its end, by the daemon or, with none running, by the ledger, is
    /// said and the round is over; so is a halt the wait would end on,
    /// and a window from before an update (C233). Any other fault is this
    /// reading's, and the round stays open. A round that is over, or that
    /// submitted nothing, contacts nothing.
    pub async fn read(&mut self) {
        if self.watched.is_none() {
            return;
        }
        let fault = self.reading().await.err();
        self.met(fault);
    }

    /// What the last reading or stop met. C233 (a window from before an
    /// update opens no door): an update ends the round, its job left to
    /// the daemon (C27, a client that disappears leaves its jobs
    /// running): the file the window opened beside does not come back,
    /// so no later reading through its door could say more.
    fn met(&mut self, fault: Option<Fault>) {
        if matches!(fault, Some(Fault::Updated)) {
            self.watched = None;
        }
        self.fault = fault;
    }

    async fn reading(&mut self) -> Result<(), Fault> {
        let Some(id) = self.watched.as_ref().map(|w| w.job_id) else {
            return Ok(());
        };
        let Some(mut client) = self.frontend.observe().await? else {
            let result = self.frontend.result_on_disk(id)?;
            return self.ended(result);
        };
        let mut line = None;
        let mut keep = |p: &Progress| {
            line = Some(crate::words::progress_line(p, acquisition_store::now()));
        };
        let read = crate::jobs::reading(&mut client, id, Some(&mut keep)).await;
        // the line the daemon gave stands, whatever failed after it
        if let Some(line) = line {
            self.progress = Some(line);
        }
        let read = read?;
        if read.outcome.is_some() {
            let result = result_live(&mut client, id).await?;
            let succeeded = matches!(result.outcome, Outcome::Success { .. });
            let next = match succeeded {
                true => self.next(client).await,
                false => Ok(false),
            };
            // a next round refused is the refresh's end, and says why
            return match next {
                Ok(true) => Ok(()),
                Ok(false) => self.ended(result),
                Err(fault) => self.ended(result).and(Err(fault)),
            };
        }
        // a status the reading went on without is this reading's fault:
        // no halt is judged from it, and the round is read again later
        if let Some(unread) = read.unread {
            return Err(unread);
        }
        let halt = self
            .watched
            .as_mut()
            .and_then(|w| w.watch.read(read.stranded, std::time::Instant::now()));
        if let Some(halt) = halt {
            self.watched = None;
            // the halt's refusal names no command that reads the job here
            return Err(crate::jobs::halted(id, &halt, None));
        }
        Ok(())
    }

    /// The next round of a refresh that goes on to its end, submitted on
    /// `client`, whose job has ended in success; false where this round is
    /// the last. The watermark stays the first round's.
    async fn next(&mut self, client: Client) -> Result<bool, Fault> {
        let (Some(onward), Some(watched)) = (&mut self.onward, &mut self.watched) else {
            return Ok(false);
        };
        let Origin::Submitted(began) = &mut watched.origin else {
            return Ok(false);
        };
        let now = acquisition_store::now();
        let plan = began
            .opened
            .compile(onward.realm, &onward.league, now, None)?;
        if !onward.sent.leaves(&plan) {
            return Ok(false);
        }
        let applied = began
            .opened
            .apply_next(&plan, &mut Some(client), &mut onward.sent)
            .await?;
        let (Apply::Submitted(submitted), _) = applied else {
            return Ok(false);
        };
        self.before.extend(self.job_id);
        self.job_id = Some(submitted.job_id);
        self.applied = format!(
            "round {}: {}",
            self.before.len() + 1,
            crate::words::applying_line(&submitted, &plan, now, "")
        );
        self.progress = None;
        watched.job_id = submitted.job_id;
        watched.watch = Watch::default();
        began.plan = plan;
        began.submitted = submitted;
        Ok(true)
    }

    /// The round's end, said from `result` as the terminal says it with
    /// no command and the result never offered, and the round over.
    fn ended(&mut self, result: JobResult) -> Result<(), Fault> {
        let Some(watched) = &self.watched else {
            return Ok(());
        };
        let succeeded = matches!(result.outcome, Outcome::Success { .. });
        let result = match &watched.origin {
            Origin::Submitted(began) => {
                let landed =
                    began
                        .opened
                        .landing(&began.plan, &began.submitted, &began.before, result)?;
                let mut said = crate::words::changes_line(&landed.store_changes, None);
                if succeeded
                    && let Some(left) =
                        crate::words::remaining_said(landed.remaining_requests, &began.plan, None)
                {
                    said = format!("{said}\n{left}");
                }
                self.landed = Some(said);
                landed.result
            }
            Origin::Found(left) => {
                self.left = left.clone().filter(|_| succeeded);
                result
            }
        };
        let report = crate::words::job_report(&result, None) + &crate::words::way_on_said(&result);
        self.report = Some(report.trim_end().to_string());
        self.watched = None;
        Ok(())
    }

    /// Stop the round's job, as `acq cancel` of it, then one reading: only
    /// a job this round still watches. The job ended
    /// between the last reading and the cancel (the daemon's
    /// `wrong_state`), or no daemon running, is no fault of the stop: the
    /// reading says what stands; any other fault is the stop's, and a
    /// window from before an update ends the round as a reading does.
    /// Anything else (nothing submitted, a spent plan, whose note can
    /// name another's job, a round that is over) contacts nothing and
    /// leaves the round as it stands.
    pub async fn stop(&mut self) {
        let Some(id) = self.watched.as_ref().map(|w| w.job_id) else {
            return;
        };
        // before the cancel, which may find the job just ended
        self.onward = None;
        match self.frontend.cancel(id).await {
            Ok(_) | Err(Fault::NoDaemon { .. }) => {}
            Err(Fault::Daemon(refused)) if refused.kind == ErrorKind::WrongState => {}
            Err(fault) => {
                self.met(Some(fault));
                return;
            }
        }
        self.read().await;
    }

    /// The round as it stands, all a page is handed: `spelling` makes the
    /// fault's words, the way to what a found refresh left and how to
    /// sign in where the report says to, every other text being made with
    /// no command.
    pub fn document(&self, spelling: &dyn crate::ways::Spelling) -> RoundDocument {
        let open = self.watched.is_some();
        RoundDocument {
            job_id: self.job_id,
            open,
            applied: self.applied.clone(),
            progress: self.progress.clone(),
            fault: self
                .fault
                .as_ref()
                .map(|fault| crate::ways::fault_words(fault, spelling)),
            report: self
                .report
                .as_ref()
                .map(|report| crate::ways::login_spelled(report, spelling)),
            landed: self.landed.clone().or_else(|| {
                let (way, league) = self.left.as_ref()?;
                let way = spelling.way(way)?;
                Some(format!(
                    "left: this window cannot say, as it did not start this refresh; \
                     to refresh what is left, choose {league} and click {way}"
                ))
            }),
            again: open.then_some(match self.fault {
                Some(_) => AGAIN_AFTER_A_FAULT,
                None => AGAIN,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round stands behind a lock a server's handler holds across its
    /// calls, so the round and each call's future move between threads.
    #[test]
    fn a_round_and_its_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |account: &crate::frontend::Account, round: &mut Round| {
            send(&account.round("pc", "Standard"));
            send(&account.round_to_end("pc", "Standard"));
            send(&round.read());
            send(&round.stop());
            send(round);
        };
    }
}
