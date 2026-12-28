//! The refresh flow as every frontend asks it (C46): compile a refresh
//! request ([`Requested`], C240) into a plan (C39, offline), quote it if a
//! daemon runs (C10, an observation that never spawns), apply it once
//! (C38, plans are binding; C44 and C111, the spend gates) and say what
//! landed. Each answer is one type both surfaces serialise: the CLI's
//! `--json` prints it, the MCP returns it, the CLI's text is a function of
//! it.

use std::collections::BTreeSet;
use std::num::NonZeroU64;
use std::path::Path;
use std::time::{Duration, Instant};

use acquisition_client::client::{Client, Observed};
use acquisition_plan::place;
use acquisition_plan::{
    After, Chosen, FacetWords, PlanError, PlanNotes, RefreshPlan, RefreshRequest, RequestWords,
    Spent, SpentBy, apply_params_of, plan_notes, plan_request, plan_request_after,
};
use acquisition_protocol::job::{JobInfo, Outcome};
use acquisition_protocol::protocol::{ErrorKind, ListState, QuoteJob};
use acquisition_protocol::realm::{Family, Realm};
use acquisition_protocol::status::Closure;
use acquisition_store::age::Age;
use acquisition_store::{Mark, RefreshSnapshot, Selector, Store};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::fault::Fault;
use crate::frontend::{Frontend, Opened};
use crate::jobs::{ChildTally, JobResult, Progress, Watch, final_tally, result_live, submit, wait};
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
    /// lacks; a league with no character listed): as recorded for a plan
    /// document read from a file, empty for a bare envelope, which records
    /// none.
    #[serde(skip_serializing_if = "PlanNotes::is_empty")]
    pub notes: PlanNotes,
}

/// C53 (an age the text prints stands in words beside its epoch) for a
/// plan: the envelope is strict, so the words for its epochs stand beside
/// it, each named for the epoch's path in the envelope and `_age`. Empty,
/// and absent, until [`Planned::aged`].
#[derive(Clone, Debug, Default, Serialize)]
pub struct PlanAges {
    /// `plan.generated_at` at the answer's time: how old the plan is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at_age: Option<String>,
    /// `plan.basis.snapshot_taken_at` measured from the plan's own
    /// `generated_at`, as the listings' are (C163).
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
    /// `plan.head.oldest_fetch` measured from the plan's own
    /// `generated_at`, as the listings' are; absent where its selection
    /// holds nothing fetched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_oldest_fetch_age: Option<String>,
    /// `plan.head.newest_fetch`, the same way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_newest_fetch_age: Option<String>,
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

/// The spans a plan's ages are said from, in seconds (C53): the one
/// derivation of the plan's epochs, which [`PlanAges`]' words and every
/// frontend's text read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanSpans {
    /// `now` less `generated_at`, saturating.
    pub plan: i64,
    /// `generated_at` less the stash listing's `fetched_at`; none where
    /// the stashes were never listed.
    pub stash_listing: Option<i64>,
    /// The same for the character listing.
    pub character_listing: Option<i64>,
    /// `generated_at` less the oldest fetch of the selection; none where it
    /// holds nothing fetched.
    pub oldest_fetch: Option<i64>,
    /// The same for the newest.
    pub newest_fetch: Option<i64>,
}

impl PlanSpans {
    /// `plan`'s spans at `now`.
    pub fn of(plan: &RefreshPlan, now: i64) -> PlanSpans {
        let since = |at: i64| plan.generated_at.saturating_sub(at);
        let before = |l: Option<&acquisition_store::ListingBasis>| l.map(|l| since(l.fetched_at));
        PlanSpans {
            plan: now.saturating_sub(plan.generated_at),
            stash_listing: before(plan.basis.stash_listing.as_ref()),
            character_listing: before(plan.basis.character_listing.as_ref()),
            oldest_fetch: plan.head.oldest_fetch.map(since),
            newest_fetch: plan.head.newest_fetch.map(since),
        }
    }
}

impl Planned {
    /// `plan` with nothing else observed of it, and no age said.
    fn of(plan: RefreshPlan, quote_note: Option<QuoteNote>) -> Planned {
        Planned {
            plan,
            ages: PlanAges::default(),
            quote_note,
            notes: PlanNotes::default(),
        }
    }

    /// The plan's ages said at `now`, the answer's time; the snapshot's
    /// and the listings' from the plan's own `generated_at`, as its text
    /// measures the listings' ([`PlanSpans`]); and the league note's list
    /// fetch at `now` too, so a note recorded in a saved document is said
    /// at its reading, never at its compile.
    /// The envelope is untouched.
    pub fn aged(mut self, now: i64) -> Planned {
        if let Some(note) = &mut self.notes.league {
            note.list_fetched_at_age = acquisition_store::age::ago(now, Some(note.list_fetched_at));
        }
        use acquisition_store::age::{ago, before, span, span_ago};
        let plan = &self.plan;
        let spans = PlanSpans::of(plan, now);
        let measured = |s: i64| format!("{} before generated_at", span(s));
        let listing = |s: Option<i64>| s.map_or_else(|| "never".into(), measured);
        self.ages = PlanAges {
            generated_at_age: Some(span_ago(spans.plan)),
            snapshot_taken_at_age: Some(before(
                "generated_at",
                plan.generated_at,
                Some(plan.basis.snapshot_taken_at),
            )),
            stash_listing_fetched_at_age: Some(listing(spans.stash_listing)),
            character_listing_fetched_at_age: Some(listing(spans.character_listing)),
            head_oldest_fetch_age: spans.oldest_fetch.map(measured),
            head_newest_fetch_age: spans.newest_fetch.map(measured),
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
const AGES: [&str; 7] = [
    "generated_at_age",
    "snapshot_taken_at_age",
    "stash_listing_fetched_at_age",
    "character_listing_fetched_at_age",
    "head_oldest_fetch_age",
    "head_newest_fetch_age",
    "quote_observed_at_age",
];

/// C38 (a plan is a strict, binding envelope) and C46 (one reader for
/// every door): a serialized plan as an apply or a review takes it, the
/// document [`Planned`] serializes or its envelope alone. The form is told
/// by its shape, never by a parse tried and fallen back from, so a
/// malformed plan is refused in the words of the form it was read as; the
/// envelope refuses a field it does not know, so none has a `plan` of its
/// own. A member beside `plan` is accepted only as exactly what a plan
/// document writes there, and authorizes nothing: an apply takes the
/// returned `plan` alone. The ages are not read, since a reading says them
/// again ([`Planned::aged`]).
pub fn read_plan(value: &Value) -> Result<Planned, Fault> {
    let (Some(envelope), Some(document)) = (value.get("plan"), value.as_object()) else {
        let plan = RefreshPlan::from_value(value).map_err(|e| unread(e, value))?;
        return Ok(Planned::of(plan, None));
    };
    // a member is what a document writes there, exactly: read by its type
    // and written back as given, so no other form serde would read (a
    // struct as a list, a field spelled otherwise) passes
    fn recorded<T: serde::de::DeserializeOwned + Serialize>(
        key: &str,
        member: &Value,
    ) -> Result<T, Fault> {
        let read = T::deserialize(member).map_err(|e| not_written(key, &format!(" ({e})")))?;
        match serde_json::to_value(&read) {
            Ok(written) if written == *member => Ok(read),
            _ => Err(not_written(key, "")),
        }
    }
    // the envelope first, so a document whose `plan` is not one is refused
    // for that in the planner's words, whatever lies beside it
    let plan = RefreshPlan::from_value(envelope).map_err(|e| match e {
        PlanError::MalformedPlan { detail } => unread(
            PlanError::MalformedPlan {
                detail: format!("the plan document's `plan`, the envelope it carries: {detail}"),
            },
            envelope,
        ),
        other => unread(other, envelope),
    })?;
    let mut planned = Planned::of(plan, None);
    for (key, member) in document {
        match key.as_str() {
            "plan" => {}
            "quote_note" => planned.quote_note = Some(QuoteNote::Recorded(recorded(key, member)?)),
            "notes" => {
                planned.notes = recorded(key, member)?;
                if planned.notes.is_empty() {
                    return Err(document_refused(
                        "the plan document's `notes` notes nothing, which a plan document never \
                         writes"
                            .into(),
                    ));
                }
            }
            // an age is words, never read: a reading says it again
            age if AGES.contains(&age) => {
                if !member.is_string() {
                    return Err(not_written(age, " (an age in words)"));
                }
            }
            // what the answer offered next, never read
            "offers" => {
                if !member.is_array() {
                    return Err(not_written("offers", " (a list of requests)"));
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
    Ok(planned)
}

/// An envelope this build does not read, refused with the plan compiled
/// again from the refresh request it was made from, where the envelope
/// names its account, realm and league as one does; in the planner's words
/// alone where it does not, or where it carries no request that reads:
/// there is none to send again.
fn unread(error: PlanError, envelope: &Value) -> Fault {
    let word = |key: &str| envelope[key].as_str();
    let scope = word("account_name")
        .or_else(|| word("account_uuid"))
        .zip(word("realm").and_then(Realm::parse))
        .zip(word("league"));
    let Some(((account, realm), league)) = scope else {
        return Fault::Plan(error);
    };
    let (account, league) = (Selector::typed(account), league.to_string());
    let max_requests = envelope["budget"]["max_requests"]
        .as_u64()
        .and_then(NonZeroU64::new);
    let Ok(request) = RefreshRequest::deserialize(&envelope["basis"]["request"]) else {
        return Fault::Plan(error);
    };
    let again = Way::Refresh {
        account,
        asked: Box::new(Requested {
            request,
            realm,
            league,
            max_requests,
        }),
        plan: true,
    };
    Fault::UnreadPlan {
        error,
        again: Box::new(again),
    }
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

/// The refusal of the member `key`, which is not what a document writes.
fn not_written(key: &str, why: &str) -> Fault {
    document_refused(format!(
        "the plan document's `{key}` is not what a plan document writes there{why}"
    ))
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
/// frontend's renderer matches it whole.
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
    /// compiled, or held by a job.
    Spent {
        applied: bool,
        requests: u64,
        note: String,
        spent: Vec<Spent>,
        skipped: Skipped,
        #[serde(skip_serializing_if = "Option::is_none")]
        left_out: Option<u64>,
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
    /// Where the store stood just before the submit, which the changes
    /// said at its end are measured from ([`StoreChanges::since`]).
    #[serde(skip)]
    pub since: Mark,
}

/// The requests a refresh to its end has submitted, over its applies: the
/// one rule of what it sends and what is left, for the terminal, which
/// waits, and a [`Round`], which is read.
/// Each is submitted once, so the refresh ends however short its age is;
/// one another job holds was not submitted here, and is left. The
/// planner holds it, since a request's compile leaves out what was sent
/// before it cuts (`acquisition_plan::plan_request_after`).
pub use acquisition_plan::Sent;

/// C240 (a refresh fetches what its request selects): a refresh request as
/// one command holds it over its rounds: what it asks, where, and the
/// whole of its budget, which a later round's plan no longer says (its
/// envelope holds what was left of it). Made by
/// [`Account::requested`](crate::frontend::Account::requested), or from a
/// reviewed plan ([`Requested::of`]); what its offers repeat, the place
/// resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct Requested {
    pub request: RefreshRequest,
    pub realm: Realm,
    pub league: String,
    /// The command's `--max-requests`, in logical requests over all its
    /// rounds (C42); none for no budget.
    pub max_requests: Option<NonZeroU64>,
}

impl Requested {
    /// The league whole ([`RefreshRequest::whole`]) by `age`, under no
    /// budget: what the offers that refresh a league ask.
    pub fn whole(realm: Realm, league: &str, age: Option<Age>) -> Requested {
        Requested {
            request: RefreshRequest::whole(realm, age),
            realm,
            league: league.to_string(),
            max_requests: None,
        }
    }

    /// The command whose first plan `plan` is. Never of a later round's,
    /// whose budget is what the rounds before it left.
    pub fn of(plan: &RefreshPlan) -> Requested {
        Requested {
            request: plan.basis.request.clone(),
            realm: plan.realm,
            league: plan.league.clone(),
            max_requests: plan.budget.map(|b| b.max_requests),
        }
    }

    /// The request that fetches the pages of map and unique tabs `plan`
    /// left out: its own request's tabs with their pages, at its place, by
    /// its age and under its budget. Never its characters, which a
    /// terminal's one command does not ask beside pages. None where it left
    /// no page out.
    pub fn of_pages_left_out(plan: &RefreshPlan) -> Option<Requested> {
        if plan.pages_left_out.is_empty() {
            return None;
        }
        let asked = Requested::of(plan);
        let words = RequestWords {
            characters: None,
            pages: true,
            ..asked.request.words()
        };
        let request = RefreshRequest::read(words).ok()?;
        Some(Requested { request, ..asked })
    }
}

/// What an apply did once its job finished: its job's result
/// (`jobs::result_live`, C165), the store's changes since the submit, and
/// what is left (C53: the next action), which the command that drives the
/// rounds counts and one apply alone does not know.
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

    /// The landing with `next`, what its apply offers beside its result's
    /// way on, after it in the one `offers`.
    pub fn followed(mut self, next: &crate::onward::Offers) -> Landed {
        self.result.offers.extend(next.sent.iter().cloned());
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
    /// Whether any item changed, so the item events hold one of this apply.
    pub fn items_changed(&self) -> bool {
        self.added + self.changed + self.moved + self.removed > 0
    }

    /// C34 (facts through the store): the difference between `before`
    /// and the store now, and the item events committed after `before`
    /// was taken: by its event watermark, never by the clock, whose whole
    /// seconds let two applies in one second count each other's events.
    pub fn since(store: &Store, before: Mark) -> Result<StoreChanges, Fault> {
        let after = store.mark().map_err(Fault::Other)?;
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
            QuoteNote::Other(why)
        })
    };
    let miss = match tokio::time::timeout(limit, attempt).await {
        Err(_) => QuoteNote::Timeout(limit),
        Ok(Err(miss)) => miss,
        Ok(Ok(quote)) => match plan.clone().with_quote(quote) {
            Ok(enriched) => return Planned::of(enriched, None),
            // The daemon answered about something other than this plan —
            // a planner/daemon disagreement worth seeing, not hiding.
            Err(e) => QuoteNote::Rejected(e.to_string()),
        },
    };
    Planned::of(plan, Some(miss))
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
    /// Another daemon, an unresponsive peer, a failed conversation, a
    /// daemon that holds no session for the plan's account: its words.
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
            QuoteNote::Other(why) => {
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
    let queued = spent.len() - fetched.len();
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

impl crate::frontend::Account {
    /// The refresh request `words` say (C240), in the place it is answered
    /// in: `realm` and `league` as named, and what is unnamed the only
    /// place the store holds a live tab or a fetched character in, which
    /// the things the request names by id narrow. `words` that are no
    /// request are refused before any file is read, and a place named
    /// whole reads none. It contacts no daemon.
    ///
    /// Words that name neither tabs nor characters ask for the league
    /// whole. Which of the two that is the realm says, so the place is
    /// resolved first, over every realm that has characters, and the
    /// request made after it: both, or the characters alone in a realm
    /// with no stash tabs.
    pub fn requested(
        &self,
        realm: Option<Realm>,
        league: Option<&str>,
        words: RequestWords,
        max_requests: Option<NonZeroU64>,
    ) -> anyhow::Result<Requested> {
        let read = |words: RequestWords| {
            RefreshRequest::read(words).map_err(|e| Fault::Plan(PlanError::Request(e)))
        };
        let placed = |request: &RefreshRequest| match (realm, league) {
            (Some(realm), Some(league)) => Ok((realm, league.to_string())),
            _ => {
                let selector = self.selector();
                place::resolve_request(&self.facts()?, realm, league, request, selector)
            }
        };
        let every = Some(FacetWords::default());
        let (request, (realm, league)) = match (&words.tabs, &words.characters) {
            (None, None) => {
                let both = read(RequestWords {
                    tabs: every.clone(),
                    characters: every.clone(),
                    ..words.clone()
                })?;
                // the characters alone: every realm has them
                let characters = RefreshRequest::whole(Realm::Poe2, None);
                let place = placed(&characters)?;
                let request = match Family::Stashes.accepts(place.0) {
                    true => both,
                    false => read(RequestWords {
                        characters: every,
                        ..words
                    })?,
                };
                (request, place)
            }
            _ => {
                let request = read(words)?;
                let place = placed(&request)?;
                (request, place)
            }
        };
        Ok(Requested {
            request,
            realm,
            league,
            max_requests,
        })
    }
}

impl Opened {
    /// C240: what a request's plan is compiled from and every plan is spent
    /// against: the facts, and nothing a person set.
    fn facts_alone(&self, realm: Realm, league: &str) -> Result<RefreshSnapshot, Fault> {
        self.facts
            .refresh_facts(realm.as_str(), league, &self.intent)
            .map_err(Fault::Other)
    }

    /// C240: a request's one plan, offline, cut to its budget: what
    /// `--plan` prints and the MCP returns, and what a command sends first.
    pub fn compile_requested(&self, asked: &Requested, now: i64) -> Result<RefreshPlan, Fault> {
        let snapshot = self.facts_alone(asked.realm, &asked.league)?;
        self.compiled(&snapshot, asked, now)
    }

    /// [`Opened::compile_requested`]'s plan, then a running daemon's quote,
    /// which is of the plan cut (C10, C42), and the compile's notes (C126)
    /// from the same snapshot.
    pub async fn plan_requested(&mut self, asked: &Requested) -> Result<Planned, Fault> {
        let snapshot = self.facts_alone(asked.realm, &asked.league)?;
        // One read of the clock: the plan's `generated_at`, its notes and
        // its ages all say one instant (a fresh plan read twice could say
        // `1s ago`).
        let now = acquisition_store::now();
        let plan = self.compiled(&snapshot, asked, now)?;
        let mut planned = quote(&self.account.frontend.root, plan).await;
        let generated_at = planned.plan.generated_at;
        planned.notes = plan_notes(&snapshot, &asked.request, now, generated_at);
        Ok(planned.aged(now))
    }

    fn compiled(
        &self,
        snapshot: &RefreshSnapshot,
        asked: &Requested,
        now: i64,
    ) -> Result<RefreshPlan, Fault> {
        let provider = self.account.frontend.provider;
        plan_request(provider, snapshot, &asked.request, now, asked.max_requests)
            .map_err(Fault::from)
    }

    /// C240: what a command that applies a request to its end does next,
    /// its first round and each after a round that landed: the request
    /// compiled now less what the command has `sent`, under its whole
    /// budget less that count. [`After::Next`] is applied by
    /// [`Opened::apply_next`] with the same `sent`, which it adds to;
    /// [`After::Spent`] holds what is left and is never sent; and
    /// [`After::Done`] is the end.
    pub fn round_requested(&self, asked: &Requested, sent: &Sent) -> Result<After, Fault> {
        let snapshot = self.facts_alone(asked.realm, &asked.league)?;
        let now = acquisition_store::now();
        let provider = self.account.frontend.provider;
        let (request, budget) = (&asked.request, asked.max_requests);
        plan_request_after(provider, &snapshot, request, now, sent, budget).map_err(Fault::from)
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
        self.apply_next(plan, client, &mut Sent::default()).await
    }

    /// [`Opened::apply`], one apply of a refresh to its end: of `plan`,
    /// what `sent` does not hold (a subset, C38), and what was submitted
    /// added to it.
    pub async fn apply_next(
        &mut self,
        plan: &RefreshPlan,
        client: &mut Option<Client>,
        sent: &mut Sent,
    ) -> Result<Apply, Fault> {
        let frontend = self.account.frontend.clone();
        plan.check_spendable(frontend.provider, self.account.entry.uuid.as_deref())?;
        let skipped = Skipped::of(plan);
        if plan.actions.is_empty() {
            // A strict subset of zero actions is satisfied by doing
            // nothing; the plan's own skipped and unknown reporting says
            // why it is empty.
            return Ok(Apply::Nothing {
                applied: false,
                requests: 0,
                note: NOTHING_TO_DO.into(),
                skipped,
                left_out: left_out(plan),
            });
        }
        let facts = self.facts_alone(plan.realm, &plan.league)?;
        let (mut unspent, mut spent) = plan.unspent(&facts, &[]);
        unspent.retain(|action| !sent.holds(action));
        if !unspent.is_empty() {
            if client.is_none() {
                *client = Some(frontend.connect().await?);
            }
            if let Some(connected) = client.as_mut() {
                let jobs = crate::jobs::every(connected, ListState::Open).await?;
                let facts = self.facts_alone(plan.realm, &plan.league)?;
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
                return Ok(Apply::Spent {
                    applied: false,
                    requests: 0,
                    note: format!(
                        "nothing to do: every request of this plan is spent — {}",
                        spent_phrase(&spent, now)
                    ),
                    spent,
                    skipped,
                    left_out: left_out(plan),
                });
            }
        };
        let since = self.facts.mark().map_err(Fault::Other)?;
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
        sent.add(&unspent);
        Ok(Apply::Submitted(Submitted {
            job_id,
            account: plan.account_uuid.clone(),
            requests: unspent.len(),
            spent,
            skipped,
            left_out: left_out(plan),
            since,
        }))
    }

    /// C53 (the next action) and C34: wait for a submitted apply, then
    /// say what landed: the outcome and the store's changes since the
    /// submit. `jobs` is the caller's command that lists jobs, which a halt's refusal
    /// names ([`wait`]).
    pub async fn landed(
        &mut self,
        client: &mut Client,
        submitted: Submitted,
        progress: Option<&mut (dyn FnMut(&Progress) + Send)>,
        jobs: Option<&str>,
    ) -> Result<Landed, Fault> {
        wait(client, submitted.job_id, progress, jobs).await?;
        let result = result_live(client, submitted.job_id)
            .await?
            .acted(&self.account.frontend);
        self.landing(&submitted, result)
    }

    /// What follows the wait in [`Opened::landed`], for a caller that read
    /// the end itself (a [`Round`]): `result`, the submitted apply's end
    /// as the daemon or the ledger gave it, said as the account it was
    /// submitted as, then the store's changes since its mark.
    pub fn landing(&self, submitted: &Submitted, mut result: JobResult) -> Result<Landed, Fault> {
        // the account the apply was submitted as, whatever the status says
        result.account = Some(submitted.account.clone());
        let store_changes = StoreChanges::since(&self.facts, submitted.since)?;
        Ok(Landed {
            result,
            store_changes,
            remaining_requests: None,
            spent: aged(submitted.spent.clone(), acquisition_store::now()),
            left_out: submitted.left_out,
        })
    }
}

// ---- a refresh, for a frontend that does not wait --------------------------

/// A refresh request's command for a frontend that does not wait on it
/// (C232, a click in the desktop window is a command typed at the
/// terminal): started ([`Opened::begin`]), read, stopped and its end read,
/// each one call, in the terminal's sentences.
///
/// It goes on to its end as the command does: the reading that finds its
/// job a success submits the next round, the same request compiled again
/// less what it has sent ([`Opened::round_requested`]), which takes its
/// place. Any other end is the refresh's, a success read from the ledger
/// with no daemon to submit to among them. It goes on only as it is read,
/// so a window closed starts no other. A daemon that took the place of the
/// one a round was submitted to, unseen between two readings, answers for
/// the same job, and the next round follows there.
///
/// It holds no connection between calls (C233): a reading observes the
/// daemon, never starts one, and a round that is over, or that submitted
/// nothing, contacts none. Its job is the daemon's, which outlives the
/// round (C27). One it did not submit ([`Round::found`]) leaves out what
/// only its submitter knows.
pub struct Round {
    frontend: Frontend,
    /// The league it refreshes; none of one found that names several or
    /// none.
    league: Option<RoundLeague>,
    /// What the terminal prints before it waits; of a refresh found, the
    /// job it is ([`crate::words::found_line`]).
    applied: String,
    /// The round's job, whatever came of it.
    job_id: Option<u64>,
    /// The jobs of the rounds before this one.
    earlier: Vec<u64>,
    /// While the round's job is open: what its end is said from.
    watched: Option<Watched>,
    /// The last progress line a daemon gave.
    progress: Option<String>,
    /// What a person is told of it, beside the terminal's lines.
    plain: Plain,
    /// The last reading's fault alone; a halt the wait would end on, once
    /// the round is over.
    fault: Option<Fault>,
    /// The job's report and its way on, at its end.
    report: Option<String>,
    /// This submitter's: the changes, and after a success what is left,
    /// where anything is.
    landed: Option<String>,
    /// Of a refresh found that ended in a success, or of one whose daemon
    /// stopped before it ended: what fetches what is left, where a click on
    /// Update does.
    left: Option<(Way, String)>,
    /// The round is over with its job unfinished, no daemon running it.
    unfinished: bool,
    /// The round is over, its last job a success.
    succeeded: bool,
}

/// Where a refresh stands, for the plain words of it
/// ([`crate::words::download_said`]).
pub(crate) struct Plain {
    pub stands: Stands,
    /// The button that goes on with it once it is stopped; none where
    /// another program submitted it.
    pub again: Option<&'static str>,
    /// The requests the rounds before this one landed.
    pub before: usize,
    /// The round's, as the daemon last counted them.
    pub tally: Option<ChildTally>,
    /// What held it at that reading.
    pub closures: Vec<Closure>,
}

pub(crate) enum Stands {
    /// Nothing was submitted, and why, in plain words.
    Nothing(String),
    /// No end of its job was read: it is open, or the round is over and
    /// the fault beside it says why.
    Going,
    Landed {
        changes: Option<StoreChanges>,
        /// Whether the request would still fetch something.
        left: bool,
    },
    Stopped,
    /// The first failure's words.
    Failed(String),
}

/// What a round watching its job holds.
struct Watched {
    job_id: u64,
    watch: Watch,
    /// Since when each reading found no daemon running and the job
    /// unfinished; none where the last to look found a daemon.
    absent: Option<Instant>,
    origin: Origin,
}

/// What a round says its end from.
enum Origin {
    /// The round submitted its job: what the changes are measured from.
    Submitted(Box<Began>),
    /// The job was found: the way to what is left in its one league, and
    /// that league as a window's chooser names it, its realm always said:
    /// the way acts on the league chosen, which may be another.
    Found(Option<(Way, String)>),
}

/// What only the submitter of a job knows of it.
struct Began {
    opened: Opened,
    asked: Requested,
    /// The round's, its mark the first round's, whatever round this is.
    submitted: Submitted,
    /// What the refresh has submitted over its rounds.
    sent: Sent,
    /// Whether a round follows one that succeeds: not once it is stopped.
    goes_on: bool,
}

impl Began {
    /// What the request would still fetch, in the terminal's words; none
    /// where nothing is left, or where that cannot be read, the round's own
    /// end standing without it.
    fn left_said(&self) -> Option<String> {
        let (left, spent) = match self.opened.round_requested(&self.asked, &self.sent).ok()? {
            After::Next(plan) => (plan, None),
            After::Spent(plan) => (plan, self.asked.max_requests),
            After::Done(_) => return None,
        };
        crate::words::request_left_said(left.logical_requests, spent, None)
    }
}

/// What a refresh does once a round's job succeeded.
enum Onward {
    /// The next round's job is submitted.
    Submitted,
    /// That round was the last; what the apply after it says, where one was
    /// made and submitted nothing.
    Last(Option<String>),
}

/// The seconds to a round's next reading while its job is open, as the
/// terminal's wait reads on.
const AGAIN: u64 = 1;
/// The seconds to the next reading after one that met a fault: no
/// daemon, another daemon, a stalled peer.
const AGAIN_AFTER_A_FAULT: u64 = 5;

/// The one league a round is of, as a window's address holds the league it
/// stands in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RoundLeague {
    pub realm: Realm,
    pub name: String,
}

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
    /// The league it is of, where it is of one: what a page shows a round
    /// that is over by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<RoundLeague>,
    /// That league's name, the window's one
    /// (`acquisition_search::words::league_named`), over the other texts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headed: Option<String>,
    /// Where it stands in plain words: how much of it is downloaded and
    /// what it waits on, or how it ended. Absent where only the fault does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub says: Option<String>,
    /// Of the window's own while it is open: that no other starts
    /// meanwhile ([`crate::Refreshes::document`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alone: Option<&'static str>,
    /// The last reading's fault, in the spelling's words; or, the round
    /// over, that its daemon stopped before the job ended, and the way on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    /// What the terminal prints before it waits: the line of the job
    /// submitted, a spent plan's note, or the empty plan's words. It and
    /// the texts after it are the terminal's, for who wants the whole of it.
    pub applied: String,
    /// The last progress line a daemon gave, which stays above the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<String>,
    /// The job's report and its way on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report: Option<String>,
    /// What changed since the click, and after a success, what is left
    /// where anything is; of a refresh found, after a success, the way to
    /// what is left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landed: Option<String>,
    /// The seconds to the next reading, while the round is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<u64>,
}

impl Opened {
    /// C232: the request `asked` started as its command starts it, for a
    /// frontend that does not wait: `plan`, its first round as
    /// [`Opened::round_requested`] compiled it with nothing sent, submitted
    /// as one job through the use door, or the nothing a spent or empty
    /// plan says, an empty one contacting no daemon. What it goes on with
    /// is [`Round`]'s. The connection the submit took is dropped before
    /// this returns.
    pub async fn begin(mut self, asked: Requested, plan: &RefreshPlan) -> Result<Round, Fault> {
        let frontend = self.account.frontend.clone();
        let league = Some(RoundLeague {
            realm: asked.realm,
            name: asked.league.clone(),
        });
        // Update goes on with every refresh a filter chose, or offers its
        // rest; a place's is its own row's
        let request = &asked.request;
        let again = match (request.tabs(), request.characters()) {
            (Some(Chosen::Filter(_)), _) | (_, Some(Chosen::Filter(_))) => "Update",
            _ => "Refresh on its row",
        };
        let mut slot = None;
        let mut sent = Sent::default();
        let applied = self.apply_next(plan, &mut slot, &mut sent).await?;
        drop(slot);
        let now = acquisition_store::now();
        let unsubmitted = crate::words::unsubmitted_said(&applied, plan, now, "");
        let Apply::Submitted(submitted) = applied else {
            let said = unsubmitted.unwrap_or_default();
            let mut round = Round::of(frontend, league, said, None);
            round.plain.again = Some(again);
            round.plain.stands = Stands::Nothing(crate::words::nothing_said(&applied, plan, now));
            return Ok(round);
        };
        let said = crate::words::applying_line(&submitted, plan, now, "");
        let watched = Watched {
            job_id: submitted.job_id,
            watch: Watch::default(),
            absent: None,
            origin: Origin::Submitted(Box::new(Began {
                opened: self,
                asked,
                submitted,
                sent,
                goes_on: true,
            })),
        };
        let mut round = Round::of(frontend, league, said, Some(watched));
        round.plain.again = Some(again);
        Ok(round)
    }
}

impl Round {
    fn of(
        frontend: Frontend,
        league: Option<RoundLeague>,
        applied: String,
        watched: Option<Watched>,
    ) -> Round {
        Round {
            frontend,
            league,
            applied,
            job_id: watched.as_ref().map(|w| w.job_id),
            earlier: Vec::new(),
            watched,
            progress: None,
            plain: Plain {
                stands: Stands::Going,
                again: None,
                before: 0,
                tally: None,
                closures: Vec::new(),
            },
            fault: None,
            report: None,
            landed: None,
            left: None,
            unfinished: false,
            succeeded: false,
        }
    }

    /// The refresh `job` is, an open `apply` of `account` that this round
    /// did not submit: another frontend's, or this one's from before it
    /// was started again. What was already spent of its plan, what changed
    /// since its submit and what is left are its submitter's, and the
    /// round says none of them.
    pub fn found(account: &crate::frontend::Account, job: &JobInfo) -> Round {
        let leagues = crate::words::leagues_of(job);
        let league = match leagues.as_slice() {
            [(realm, league)] => Some(RoundLeague {
                realm: *realm,
                name: league.clone(),
            }),
            _ => None,
        };
        let left = league
            .as_ref()
            .map(|of| way_to_what_is_left(account, of.realm, &of.name));
        let watched = Watched {
            job_id: job.id,
            watch: Watch::default(),
            absent: None,
            origin: Origin::Found(left),
        };
        let found = crate::words::found_line(job);
        Round::of(account.frontend.clone(), league, found, Some(watched))
    }

    /// The job this round is of, whatever came of it; none where it
    /// submitted nothing.
    pub fn job_id(&self) -> Option<u64> {
        self.job_id
    }

    /// Whether `id` is this round's job, or that of a round before it in
    /// the same refresh, which a page drawn since may still name.
    pub fn is_of(&self, id: u64) -> bool {
        self.job_id == Some(id) || self.earlier.contains(&id)
    }

    /// Whether the round still watches its job.
    pub fn open(&self) -> bool {
        self.watched.is_some()
    }

    /// Whether the refresh is over and landed whole.
    pub(crate) fn succeeded(&self) -> bool {
        self.succeeded
    }

    /// Whether the refresh is of `league` of `realm` alone.
    pub(crate) fn is_in(&self, realm: Realm, league: &str) -> bool {
        let of = self.league.as_ref();
        of.is_some_and(|of| of.realm == realm && of.name == league)
    }

    /// Whether the round is over with its job unfinished, no daemon running
    /// it: a daemon started since goes on with the job, unwatched here.
    pub fn unfinished(&self) -> bool {
        self.unfinished
    }

    /// One reading of the round's job, on a connection of its own that is
    /// dropped before this returns: the daemon observed, never started
    /// (C10), and the job read as the wait reads it, its progress asked.
    /// Its end, by the daemon or, with none running, by the ledger, is
    /// said and the round is over, or the next one submitted (the type's
    /// doc); so is a halt the wait would end on, a
    /// daemon gone with the job unfinished at two readings a poll apart
    /// (one being replaced is absent for a moment, which ends nothing), and
    /// a window from before an update (C233). Any other fault is this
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
        let observed = self.frontend.observe().await;
        if !matches!(observed, Ok(None))
            && let Some(watched) = &mut self.watched
        {
            watched.absent = None;
        }
        let Some(mut client) = observed? else {
            return match self.frontend.result_on_disk(id) {
                Err(fault @ Fault::Unfinished { .. }) => self.absent(fault),
                read => self.ended(read?, None),
            };
        };
        let mut line = None;
        let mut keep = |p: &Progress| {
            let said = crate::words::progress_line(p, acquisition_store::now());
            line = Some((said, p.children.clone(), p.closures.clone()));
        };
        let read = crate::jobs::reading(&mut client, id, Some(&mut keep)).await;
        // the line the daemon gave stands, whatever failed after it
        if let Some((line, tally, closures)) = line {
            self.progress = Some(line);
            self.plain.tally = tally.or(self.plain.tally.take());
            self.plain.closures = closures;
        }
        let read = read?;
        if read.outcome.is_some() {
            let result = result_live(&mut client, id).await?;
            self.plain.tally = final_tally(&result.outcome, self.plain.tally.take());
            let next = match result.outcome {
                Outcome::Success { .. } => self.go_on(client).await,
                _ => Ok(Onward::Last(None)),
            };
            return match next {
                Ok(Onward::Submitted) => Ok(()),
                Ok(Onward::Last(why)) => self.ended(result, why),
                // this round landed all the same: its end, and why no
                // other followed
                Err(fault) => self.ended(result, None).and(Err(fault)),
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

    /// The next round submitted on `client`, in place of this one, whose
    /// job succeeded, or that this one is the last.
    async fn go_on(&mut self, client: Client) -> Result<Onward, Fault> {
        let last = Ok(Onward::Last(None));
        let Some(watched) = &mut self.watched else {
            return last;
        };
        let Origin::Submitted(began) = &mut watched.origin else {
            return last;
        };
        if !began.goes_on {
            return last;
        }
        let next = began.opened.round_requested(&began.asked, &began.sent)?;
        let After::Next(plan) = next else {
            return last;
        };
        let slot = &mut Some(client);
        let sent = &mut began.sent;
        let applied = began.opened.apply_next(&plan, slot, sent).await?;
        let now = acquisition_store::now();
        let mut submitted = match applied {
            Apply::Submitted(submitted) => submitted,
            nothing => {
                let why = crate::words::unsubmitted_said(&nothing, &plan, now, "");
                return Ok(Onward::Last(why));
            }
        };
        self.applied = crate::words::applying_line(&submitted, &plan, now, "");
        self.progress = None;
        self.plain.before += self.plain.tally.take().map_or(0, |tally| tally.done);
        self.earlier.push(watched.job_id);
        self.job_id = Some(submitted.job_id);
        watched.job_id = submitted.job_id;
        watched.watch = Watch::default();
        // the changes said are of every round, so from the first one's mark
        submitted.since = began.submitted.since;
        began.submitted = submitted;
        Ok(Onward::Submitted)
    }

    /// No daemon runs and the ledger holds the job unfinished, as `fault`
    /// says: this reading's fault, or the round over where the readings
    /// have found so for a poll or longer.
    fn absent(&mut self, fault: Fault) -> Result<(), Fault> {
        let Some(watched) = &mut self.watched else {
            return Ok(());
        };
        if watched.absent.get_or_insert_with(Instant::now).elapsed() < crate::jobs::POLL {
            return Err(fault);
        }
        self.left = match &watched.origin {
            Origin::Submitted(began) => {
                let asked = &began.asked;
                let update = Requested::whole(asked.realm, &asked.league, Some(UPDATED_WITHIN));
                (*asked == update)
                    .then(|| way_to_what_is_left(&began.opened.account, asked.realm, &asked.league))
            }
            Origin::Found(left) => left.clone(),
        };
        self.unfinished = true;
        self.watched = None;
        Ok(())
    }

    /// The round's end, said from `result` as the terminal says it with
    /// no command and the result never offered, and the round over. `why`,
    /// what an apply after it that submitted nothing says, stands in place
    /// of what is left, as it does at the terminal.
    fn ended(&mut self, result: JobResult, why: Option<String>) -> Result<(), Fault> {
        let Some(watched) = &self.watched else {
            return Ok(());
        };
        self.plain.tally = final_tally(&result.outcome, self.plain.tally.take());
        let succeeded = matches!(result.outcome, Outcome::Success { .. });
        let mut changes = None;
        let mut some_left = false;
        let result = match &watched.origin {
            Origin::Submitted(began) => {
                let landed = began.opened.landing(&began.submitted, result)?;
                let mut said = crate::words::changes_line(&landed.store_changes, None);
                let left = || succeeded.then(|| began.left_said()).flatten();
                if let Some(last) = why.or_else(left) {
                    said = format!("{said}\n{last}");
                    some_left = true;
                }
                changes = Some(landed.store_changes);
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
        self.succeeded = succeeded;
        self.plain.stands = match &result.outcome {
            Outcome::Success { .. } => Stands::Landed {
                changes,
                left: some_left,
            },
            Outcome::Cancelled => Stands::Stopped,
            Outcome::Failure { error, .. } => {
                let first = result.failed_children.first().map(|child| &child.error);
                // the account by its id is the terminal's to name
                let account = result.account.as_deref().unwrap_or_default();
                let named = format!(" for account {account:?}");
                Stands::Failed(first.unwrap_or(error).replace(&named, ""))
            }
            Outcome::Skipped { reason } => Stands::Failed(reason.clone()),
        };
        self.watched = None;
        Ok(())
    }

    /// Stop the round's job, as `acq cancel` of it, then one reading: only
    /// a job this round still watches. No round is submitted after it,
    /// whatever the cancel met. The job ended
    /// between the last reading and the cancel (the daemon's
    /// `wrong_state`), or no daemon running, is no fault of the stop: the
    /// reading says what stands; any other fault is the stop's, and a
    /// window from before an update ends the round as a reading does.
    /// Anything else (nothing submitted, a spent plan, whose note can
    /// name another's job, a round that is over) contacts nothing and
    /// leaves the round as it stands.
    pub async fn stop(&mut self) {
        let Some(watched) = &mut self.watched else {
            return;
        };
        let id = watched.job_id;
        if let Origin::Submitted(began) = &mut watched.origin {
            began.goes_on = false;
        }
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
    /// fault's words, the way to what a refresh left and how to sign in
    /// where the report says to, every other text being made with no
    /// command.
    pub fn document(&self, spelling: &dyn crate::ways::Spelling) -> RoundDocument {
        let open = self.watched.is_some();
        let choose = self.left.as_ref().and_then(|(way, league)| {
            let way = spelling.way(way)?;
            Some(format!(
                "to refresh what is left, choose {league} and click {way}"
            ))
        });
        let stopped = match self.job_id {
            // true once a daemon runs again too, whatever came of the job
            Some(id) if self.unfinished => Some(format!(
                "the daemon stopped before job {id} ended: {}",
                choose.as_deref().unwrap_or(
                    "the next refresh started here starts a daemon, which goes on with the job"
                )
            )),
            _ => None,
        };
        RoundDocument {
            job_id: self.job_id,
            open,
            league: self.league.clone(),
            headed: self
                .league
                .as_ref()
                .map(|of| acquisition_search::words::league_named(of.realm.as_str(), &of.name)),
            says: crate::words::download_said(&self.plain, open)
                .map(|said| crate::ways::login_spelled(&said, spelling)),
            alone: None,
            fault: self
                .fault
                .as_ref()
                .map(|fault| crate::ways::fault_words(fault, spelling))
                .or(stopped),
            applied: self.applied.clone(),
            progress: self.progress.clone(),
            report: self
                .report
                .as_ref()
                .map(|report| crate::ways::login_spelled(report, spelling)),
            landed: self.landed.clone().or_else(|| {
                let choose = choose.filter(|_| !self.unfinished)?;
                Some(format!(
                    "left: this window cannot say, as it did not start this refresh; {choose}"
                ))
            }),
            again: open.then_some(match self.fault {
                Some(_) => AGAIN_AFTER_A_FAULT,
                None => AGAIN,
            }),
        }
    }
}

/// The age a click on Update refreshes its league by: a day.
pub(crate) const UPDATED_WITHIN: Age = Age::OlderThan(86_400);

/// The way to what a refresh of `league` left, and that league as a
/// window names it.
fn way_to_what_is_left(
    account: &crate::frontend::Account,
    realm: Realm,
    league: &str,
) -> (Way, String) {
    (
        Way::Refresh {
            account: account.selector.clone(),
            asked: Box::new(Requested::whole(realm, league, Some(UPDATED_WITHIN))),
            plan: false,
        },
        acquisition_search::words::league_named(realm.as_str(), league),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round stands behind a lock a server's handler holds across its
    /// calls, so the round and each call's future move between threads.
    #[test]
    fn a_round_and_its_calls_are_send() {
        fn send<T: Send>(_: &T) {}
        let _ = |opened: Opened, asked: Requested, plan: &RefreshPlan, round: &mut Round| {
            send(&opened.begin(asked, plan));
            send(&round.read());
            send(&round.stop());
            send(round);
        };
    }
}
