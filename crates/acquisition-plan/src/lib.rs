//! The planner: a refresh request compiled into a plan (C39). This crate
//! turns a neutral store snapshot ([`acquisition_store::RefreshSnapshot`],
//! facts alone, nothing derived) and a refresh request
//! ([`RefreshRequest`], C240) into a [`RefreshPlan`]: a serializable,
//! immutable authorization envelope, computable with the daemon down.
//!
//! Rulings: `decisions/plans.md`, `decisions/pricing.md`; the cross-cutting
//! ones are `AGENTS.md`'s.
//!
//! C39: the daemon never links this crate (`tools/arch-check.sh` refuses
//! the edge), so deciding what to fetch cannot reach the daemon by
//! construction.
//!
//! # Modules
//!
//! The refresh planner is this file. Pricing is the modules, each one's
//! doc the one place its text is kept:
//!
//! - [`mod@currency`]: the currency reference table (C68),
//!   `reference/currency-v1.toml` compiled into the binary.
//! - [`mod@price`]: the typed `buyout` value and its target (C67), and the
//!   one write path ([`price::set_buyout`], [`price::clear_buyout`]; C78),
//!   built once for every frontend.
//! - [`mod@game_side`]: what a note or a tab name says (C69).
//! - [`mod@listing`]: the listing state, [`listing::resolve`] over the
//!   store's [`acquisition_store::PricingSnapshot`] (C69, C70, C80), each
//!   item's asked of the one maker, [`listing::Frame`], which the search
//!   asks of the items it holds.
//! - [`mod@pricing`]: the pricing verbs as every frontend asks them (C46).
//! - [`mod@shop`]: `shop render` (C74, C72).
//! - [`mod@site`]: what the seller's item search shows of an item from
//!   its place (C117), which the search asks of each item it holds.
//!
//! # As built
//!
//! [`plan_request`] compiles a refresh request into a [`RefreshPlan`]: the
//! exact requests, each with its reason, and what was chosen and left out,
//! each with why. The request says who is chosen and how what is chosen
//! is judged (`Judge`), and [`plan_request_after`] compiles it again for
//! each later round.
//!
//! - **A plan acts only on facts on record** (C38). A league never listed,
//!   or a realm for characters, plans the listing alone; a tab, a substash
//!   or a character the facts do not hold yet waits for the next plan, and
//!   an id they lack is reported, never made into a request.
//! - **A count or an experience forces a fetch and never skips one** (C36):
//!   only a window skips, a request's `older_than`
//!   (`Evidence`). A request for the never fetched alone is the one
//!   compile a count forces nothing in: what was fetched is left, saying
//!   so (`Judge`).
//! - **A request reads nothing a person stored** (C240): it is given the
//!   store's facts (`Store::refresh_facts`), and its place is resolved over
//!   what the store holds ([`place::resolve_request`]).
//! - **The store owns liveness.** The planner reads a character's
//!   `fetched_at`, its listed entry and its fetched envelope, and restates
//!   no rule of when a fetch stands.
//! - **A character's league key is an opaque string** (C61): the league
//!   names on characters are not only those of `/account/leagues`.
//! - **Two league plans of one realm applied together each list its
//!   characters**: the list is the realm's and a plan is a league's, an
//!   accepted residual.
//! - A saved plan is read back by [`RefreshPlan::from_value`], held to the
//!   provider and the account it names by [`RefreshPlan::check_spendable`],
//!   and cut to what is still owed by [`RefreshPlan::unspent`] (C111).

// The lint ratchet (C47, "Panics are for broken internal invariants
// only"): the planner's production code panics on nothing external — a
// person's request or a store row is a structured error.
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod currency;
pub mod game_side;
pub mod listing;
pub mod place;
pub mod price;
#[cfg(test)]
#[path = "../unit/tests/price_notes_fixture.rs"]
pub(crate) mod price_notes_fixture;
pub mod pricing;

#[cfg(test)]
#[path = "../unit/tests/real_scale_fixture.rs"]
pub(crate) mod real_scale_fixture;
pub mod request;
pub mod shop;
pub mod site;

use std::collections::{BTreeSet, HashSet};
use std::num::NonZeroU64;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use acquisition_protocol::job::{JobId, JobInfo, MAX_429_RETRIES};
use acquisition_protocol::protocol::Quote;
use acquisition_protocol::realm::{Family, Realm};
// An age and the window's one boundary are the store's, where a list's
// age reads them too (C241, a list under a filter is its refresh).
use acquisition_store::age::Age;
pub(crate) use acquisition_store::age::past_window;
use acquisition_store::coverage::FetchedLocation;
use acquisition_store::filter::{Standing, TabRows};
use acquisition_store::{
    CharacterSnapshot, Endpoint, LeagueListings, ListingBasis, RefreshSnapshot, TabSnapshot,
};

pub use request::{Chosen, FacetWords, RefreshRequest, RequestError, RequestWords};

/// The plan envelope schema this build writes, and the only one it reads.
/// Any change of shape or wording in the envelope, the embedded [`Quote`]
/// and the wire estimate's prerequisites included, bumps it, so another
/// build's plan is refused by its stamp and not as malformed.
pub const REFRESH_PLAN_SCHEMA: i64 = 10;

/// A planner failure with a stable kind (C47: malformed external
/// input is a structured error, never a panic and never a bare string).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// The snapshot names a realm this build does not know. Facts are
    /// stamped with the request's realm, so this is a store written by a
    /// build with a wider table — refused, never guessed at.
    UnknownRealm { realm: String },
    /// A request names tabs under a realm the stash endpoints do not take
    /// (poe2): refused before a plan exists.
    TabsNotTaken { realm: Realm },
    /// The words given are no refresh request (C240): its own reading's
    /// refusal, the same on every surface that takes one.
    Request(RequestError),
    /// C42 (the request budget): a request's budget that its listings
    /// alone spend, so no run under it fetches a tab or a character.
    /// `listings` is how many the plan sends first.
    BudgetOnListings { budget: u64, listings: u64 },
    /// A serialized plan failed validation: unknown fields, a wrong
    /// operation, a league its envelope does not name, or derived counts
    /// that do not recompute. A plan that will not parse is a plan apply
    /// must not trust.
    MalformedPlan { detail: String },
    /// A serialized plan carries a schema stamp this build does not
    /// read. Refused, never guessed at.
    PlanSchemaUnsupported { found: i64, supported: i64 },
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::UnknownRealm { realm } => {
                write!(
                    f,
                    "the snapshot names realm {realm:?}, which this build does not know"
                )
            }
            PlanError::TabsNotTaken { realm } => write!(
                f,
                "tabs under realm {realm}: the stash endpoints do not take it (PoE1 only)"
            ),
            PlanError::Request(e) => write!(f, "{e}"),
            PlanError::BudgetOnListings { budget, listings } => {
                let spent_on = match listings {
                    1 => "the listing".to_string(),
                    n => format!("the {n} listings"),
                };
                write!(
                    f,
                    "a budget of {budget} is spent on {spent_on} this refresh sends first, and \
                     nothing is fetched: the smallest budget that fetches is {}",
                    listings.saturating_add(1)
                )
            }
            PlanError::MalformedPlan { detail } => {
                write!(f, "malformed refresh plan: {detail}")
            }
            PlanError::PlanSchemaUnsupported { found, supported } => write!(
                f,
                "refresh plan declares schema {found}, not this build's v{supported}"
            ),
        }
    }
}

impl std::error::Error for PlanError {}

impl From<RequestError> for PlanError {
    fn from(e: RequestError) -> PlanError {
        PlanError::Request(e)
    }
}

/// C126 — a league no listing names is a note: a plan's league that no
/// listing of its realm names ([`LeagueListings::names`]), with the list
/// whose fetch could name it ([`NotedList`]) and when that was fetched.
/// Nothing refuses on it: the list is stale on launch morning before the
/// user fetches it, and the note is what keeps a typo from spending a
/// request on a league that does not exist. It is said only where a
/// fetched list lacks the league, so a user who never asks for the list
/// does not meet it on every plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeagueNote {
    /// The realm the league is named under: a listing names a league in
    /// its own realm.
    pub realm: Realm,
    pub league: String,
    /// The list `list_fetched_at` is of; written only where it is not the
    /// league list.
    #[serde(default, skip_serializing_if = "NotedList::is_leagues")]
    pub list: NotedList,
    pub list_fetched_at: i64,
    pub list_fetched_at_age: String,
}

/// The list a [`LeagueNote`]'s league was read against: the league list
/// in a realm whose league list this build asks GGG for
/// ([`Family::Leagues`]), and the realm's character list in any other,
/// whose entries each name a league (ground truth N42).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NotedList {
    #[default]
    Leagues,
    Characters,
}

impl NotedList {
    fn is_leagues(&self) -> bool {
        *self == NotedList::Leagues
    }
}

/// C126: the note on (`realm`, `league`), where no listing names it and
/// the list that could was fetched, that fetch said as an age at `now`,
/// the answer's time (C53).
fn league_note(
    realm: Realm,
    league: &str,
    listings: &LeagueListings,
    now: i64,
) -> Option<LeagueNote> {
    if listings.names(realm.as_str(), league) {
        return None;
    }
    let (list, fetched_at) = match Family::Leagues.accepts(realm) {
        true => (NotedList::Leagues, listings.list.as_ref()?.fetched_at),
        false => (
            NotedList::Characters,
            listings.realm(realm.as_str())?.characters_fetched_at?,
        ),
    };
    Some(LeagueNote {
        realm,
        league: league.to_string(),
        list,
        list_fetched_at: fetched_at,
        list_fetched_at_age: acquisition_store::age::ago(now, Some(fetched_at)),
    })
}

/// What a compile saw beside the plan it made: observations of the store
/// at the snapshot, never authorization, so they ride beside the envelope
/// (as the quote's note does) and never in it. Read back from a saved
/// plan document as it was recorded (`acquisition_verbs::refresh::read_plan`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanNotes {
    /// C126: the plan's league, when no listing names it and the list it
    /// was read against was fetched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<LeagueNote>,
    /// The request chooses this league's characters, the realm's character
    /// listing is on record, and it names none in the league: why the
    /// plan has no character work (a new league before its first
    /// character).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_characters_listed: bool,
    /// Beside `no_characters_listed`, when the realm's character listing
    /// that names none was fetched, measured before the plan's
    /// `generated_at` (`3m before generated_at`); the epoch is the plan's
    /// `basis.character_listing.fetched_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_listing_fetched_at_age: Option<String>,
}

impl PlanNotes {
    pub fn is_empty(&self) -> bool {
        self.league.is_none() && !self.no_characters_listed
    }
}

/// The notes of `request`'s compile over `snapshot` ([`PlanNotes`]). A
/// league note's age is said at `now`, the answer's time; the character
/// listing's is measured before the plan's `generated_at`, as the plan's
/// own listings are (C53).
pub fn plan_notes(
    snapshot: &RefreshSnapshot,
    request: &RefreshRequest,
    now: i64,
    generated_at: i64,
) -> PlanNotes {
    let Some(realm) = Realm::parse(&snapshot.realm) else {
        return PlanNotes::default();
    };
    let no_characters_listed = matches!(request.characters(), Some(Chosen::Filter(_)))
        && snapshot.character_listing.is_some()
        && snapshot.characters.is_empty();
    PlanNotes {
        league: league_note(realm, &snapshot.league, &snapshot.league_listings, now),
        no_characters_listed,
        character_listing_fetched_at_age: snapshot
            .character_listing
            .filter(|_| no_characters_listed)
            .map(|l| {
                acquisition_store::age::before("generated_at", generated_at, Some(l.fetched_at))
            }),
    }
}

/// Why the plan re-lists the league.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ListingReason {
    NeverListed,
    Stale {
        age_seconds: i64,
    },
    /// The listing of a request that gives no age (C76): what it selects is
    /// read from the listing, which every run refreshes, so a tab added since
    /// is seen.
    Selected,
}

/// Why the plan fetches a tab or a character. The first two arms are
/// facet-blind; the disagreement arms are each facet's own evidence that a
/// listing newer than our fetch proves change (never that nothing changed).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum FetchReason {
    NeverFetched,
    /// A request that gives no age selects it (C240): fetched however
    /// fresh.
    Selected,
    Stale {
        age_seconds: i64,
    },
    /// The tab arm: a listing newer than our fetch reported a different
    /// item count, which proves the tab changed (`listed` is the listing's
    /// count, `held` what the store holds from the last fetch).
    ListedCountDisagrees {
        listed: i64,
        held: i64,
    },
    /// The character arm: a listing newer than our fetch reported a
    /// different `experience` — monotone for a character's life, so a
    /// difference proves play since (`held` is the fetched body's).
    ListedExperienceDisagrees {
        listed: i64,
        held: i64,
    },
    /// The character arm's sibling: the listing's league differs from the
    /// fetched body's — a Hardcore death landing in Standard.
    ListedLeagueDisagrees {
        listed: String,
        held: String,
    },
}

/// Why a selected tab is not in the action set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SkipReason {
    /// Fetched within the request's `older_than`, and nothing proved a
    /// change.
    Fresh { age_seconds: i64 },
    /// Fetched once, and the request asks for the never fetched alone
    /// (C240): left whatever its age and whatever a listing says of it.
    Fetched { age_seconds: i64 },
    /// Folders hold tabs, never items, and are never fetched — their
    /// children are selected individually.
    Folder,
    /// The league has never been listed, so the plan is the listing
    /// alone: membership is unconfirmed, and every fetch waits for the
    /// facts the listing lands (C38: what is not on record waits for the
    /// next plan).
    AwaitingListing,
    /// The tab's recorded parent is no longer on record (the store keeps
    /// substash rows when a listing retires their parent), so the fetch
    /// path under it cannot be rendered with confidence. The next listing
    /// or parent re-fetch reconciles it.
    OrphanedParent { parent: String },
    /// A map/unique substash whose stub reports 0 items while the store
    /// holds none: there is nothing to fetch. A guard — GGG appears to list
    /// only non-empty substashes — not a freshness claim (a count never
    /// proves a tab unchanged; a held item against a 0 count is the
    /// disagreement arm, which fetches).
    EmptyStub,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkippedTab {
    pub id: String,
    pub name: String,
    pub reason: SkipReason,
}

/// Why a selected character is not in the action set. Its own enum: a
/// `folder` reason on a character is malformed, and the strict parse
/// should say so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CharacterSkipReason {
    /// Fetched within the request's `older_than`, and nothing proved a
    /// change.
    Fresh { age_seconds: i64 },
    /// Fetched once, and the request asks for the never fetched alone
    /// (C240).
    Fetched { age_seconds: i64 },
    /// The realm's characters were never listed, so the plan is the
    /// listing alone — membership and addresses are unconfirmed.
    AwaitingListing,
    /// The listing gave this character no league, so no league's
    /// refresh takes it: a filter never chooses it, and one named by its
    /// id is skipped so (C61: uncovered, never a failure).
    NoLeague,
    /// The listing flags it deleted: not fetched — a 404 hunt counts
    /// against the invalid-request threshold.
    Deleted,
    /// The listing flags it expired: not fetched, same reasoning.
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkippedCharacter {
    pub id: String,
    pub name: String,
    pub reason: CharacterSkipReason,
}

/// One authorized request. Self-contained on purpose: an action can be
/// rendered, reviewed, or turned into a daemon job without the envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum RefreshAction {
    ListStashes {
        realm: Realm,
        league: String,
        reason: ListingReason,
    },
    FetchTab {
        realm: Realm,
        league: String,
        id: String,
        name: String,
        tab_type: String,
        reason: FetchReason,
    },
    /// A map/unique substash, fetched under its parent tab. Its stub is
    /// already on record — a plan never fans out dynamically (C38).
    FetchSubstash {
        realm: Realm,
        league: String,
        parent: String,
        id: String,
        name: String,
        tab_type: String,
        reason: FetchReason,
    },
    /// The realm's character list — realm-wide (the endpoint has no
    /// league), so it carries none and sits in any league's plan.
    ListCharacters { realm: Realm, reason: ListingReason },
    /// One character: `id` is its identity (coverage, reasons, the store
    /// row), `name` the address the request takes — the listed name, the
    /// one combination guaranteed to fetch. A name that moved fails its
    /// child honestly or lands a different id; the next listing
    /// reconciles (C55).
    FetchCharacter {
        realm: Realm,
        league: String,
        id: String,
        name: String,
        reason: FetchReason,
    },
}

impl RefreshAction {
    /// The realm this action touches — validated against the envelope's
    /// on deserialization.
    pub fn realm(&self) -> Realm {
        match self {
            RefreshAction::ListStashes { realm, .. }
            | RefreshAction::FetchTab { realm, .. }
            | RefreshAction::FetchSubstash { realm, .. }
            | RefreshAction::ListCharacters { realm, .. }
            | RefreshAction::FetchCharacter { realm, .. } => *realm,
        }
    }

    /// The league this action touches — validated against the envelope's
    /// on deserialization. `None` for a realm-wide action (the character
    /// list), which is in-envelope for any league of its realm.
    pub fn league(&self) -> Option<&str> {
        match self {
            RefreshAction::ListStashes { league, .. }
            | RefreshAction::FetchTab { league, .. }
            | RefreshAction::FetchSubstash { league, .. }
            | RefreshAction::FetchCharacter { league, .. } => Some(league),
            RefreshAction::ListCharacters { .. } => None,
        }
    }

    /// The action in the daemon's job vocabulary: `(kind, params)` exactly
    /// as `Submit` wants them. The realm is always explicit — pc included
    /// — so a tuple says where it goes without a decode default; `deep`
    /// is always false — a plan's actions are the reviewed set, and a
    /// fetch that fanned out would expand it.
    pub fn job(&self) -> (&'static str, Value) {
        match self {
            RefreshAction::ListStashes { realm, league, .. } => {
                ("stashes", json!({ "realm": realm, "league": league }))
            }
            RefreshAction::ListCharacters { realm, .. } => {
                ("characters", json!({ "realm": realm }))
            }
            RefreshAction::FetchCharacter { realm, name, .. } => {
                ("character", json!({ "realm": realm, "name": name }))
            }
            RefreshAction::FetchTab {
                realm, league, id, ..
            } => (
                "stash",
                json!({ "realm": realm, "league": league, "id": id, "deep": false }),
            ),
            RefreshAction::FetchSubstash {
                realm,
                league,
                parent,
                id,
                ..
            } => (
                "stash",
                json!({ "realm": realm, "league": league, "id": parent, "sub": id, "deep": false }),
            ),
        }
    }
}

/// What the plan was derived from — enough for apply-time checks (the
/// snapshot carries the revision so the comparison is possible) and for a
/// human to see how old the inputs were.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanBasis {
    /// When the snapshot was taken (facts as of this read).
    pub snapshot_taken_at: i64,
    /// The highest response the snapshot was read under (C111): an action
    /// is spent by a fetch that landed in a later response, never by the
    /// clock.
    pub snapshot_response: i64,
    /// The stash listing the tab set derives from; `None` when the league
    /// was never listed (then the listing is the tab facet's only action).
    /// Carried whenever the snapshot had one, whether or not the request
    /// selects tabs — the basis is the facts as of the read.
    pub stash_listing: Option<ListingBasis>,
    /// The realm's character listing the character set derives from;
    /// `None` when the realm was never listed. Same carrying rule.
    pub character_listing: Option<ListingBasis>,
    /// The refresh request the plan was compiled from (C240): its
    /// authorization, and what each round of a command compiles again.
    pub request: RefreshRequest,
}

/// The coarse wire projection: the authorized requests and their bounded
/// 429 retries as a range, and the sends the range deliberately does not
/// count as `prerequisites`. Never a precise accounting, which would be
/// false here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WireEstimate {
    pub min: u64,
    pub max: u64,
    pub prerequisites: Vec<String>,
}

/// The one place the wire projection is computed: the compiler builds it
/// here and the parse recomputes it, prerequisites included, so the two
/// cannot drift. Any change to it is a [`REFRESH_PLAN_SCHEMA`] bump.
fn wire_estimate(logical_requests: u64) -> WireEstimate {
    WireEstimate {
        min: logical_requests,
        max: logical_requests * (1 + u64::from(MAX_429_RETRIES)),
        prerequisites: if logical_requests == 0 {
            Vec::new()
        } else {
            vec![
                "a HEAD on first contact with each route this daemon lifetime".into(),
                "an OAuth token refresh if the access token has expired".into(),
            ]
        },
    }
}

/// C42 (a plan is cut to its budget where it is compiled): the budget a
/// plan was compiled under, a count of requests, and how many actions of
/// the plan it was cut from it left out. A plan given no budget carries
/// none. The parse holds the two to the actions: never more actions than
/// `max_requests`, and a plan that left any out holds exactly
/// `max_requests`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanBudget {
    /// The most requests the plan may hold, as given to its compile: at
    /// least one.
    pub max_requests: NonZeroU64,
    /// The actions past the first `max_requests` of the plan compiled
    /// without the budget, which this one does not hold.
    pub left_out: u64,
}

/// A refresh authorization: the bounded work the user reviewed, derived
/// from one snapshot of facts and one request. Immutable by convention — new
/// facts produce a new plan, never an edit — and serializable so it can
/// cross a socket, land in a journal, or be read back by apply.
///
/// Every path that reads one goes through `TryFrom<RefreshPlanWire>`,
/// which with [`RefreshPlan::from_value`]'s check of the spelling is the
/// whole list of what is refused. The parse checks that the envelope is
/// consistent, not that it is the one compiled: an envelope edited or
/// built by hand that keeps it consistent parses, whatever its names
/// (`account_name`, a tab's `name`) say. What it authorizes is checked at
/// the apply, before any send ([`RefreshPlan::check_spendable`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RefreshPlanWire")]
pub struct RefreshPlan {
    /// [`REFRESH_PLAN_SCHEMA`].
    pub plan_schema: i64,
    /// Always `"refresh"`; the envelope names its operation so a reader
    /// of the serialized form needs no out-of-band context.
    pub operation: String,
    /// Bound by the caller from the provider directory it opened — the
    /// snapshot deliberately does not carry it.
    pub provider: String,
    pub account_uuid: String,
    pub account_name: Option<String>,
    /// The coordinate above league; every action is on this realm.
    pub realm: Realm,
    pub league: String,
    pub generated_at: i64,
    pub basis: PlanBasis,
    /// The freshness assumption applied: facts younger than this (with no
    /// count disagreement) were left alone: the span of the request's
    /// `older_than`, and 0 where it gives none.
    pub max_age_seconds: u32,
    /// What the plan says of its selection before its actions
    /// ([`PlanHead`], C240).
    pub head: PlanHead,
    /// The explicit action set, likeliest changed first (C42, `ranked`).
    /// Applying executes exactly this or a strict subset.
    pub actions: Vec<RefreshAction>,
    /// Selected tabs left out, each with why — the plan shows its
    /// reasoning, not just its conclusions.
    pub skipped_tabs: Vec<SkippedTab>,
    /// Tab ids the request names that the facts on record do not: vanished
    /// tabs (or typos). Reported, never invented into actions.
    pub unknown_tabs: Vec<String>,
    /// The pages left out because the request did not ask for pages, per
    /// tab ([`PagesLeftOut`], C240); empty, and absent, where it left none
    /// out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages_left_out: Vec<PagesLeftOut>,
    /// Selected characters left out, each with why.
    pub skipped_characters: Vec<SkippedCharacter>,
    /// Character ids the request names that the facts on record do not.
    pub unknown_characters: Vec<String>,
    /// Exact for a refresh: one logical request per action.
    pub logical_requests: u64,
    pub wire_sends: WireEstimate,
    /// The budget the plan was cut to where it was compiled, and what it
    /// left out ([`PlanBudget`], C42); none for a plan given no budget.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget: Option<PlanBudget>,
    /// The daemon's quote for this plan's actions, with its own
    /// observation time inside: carried, never recomputed, and held to the
    /// plan by `check_quote_matches`. Compiling never fills it (a plan
    /// needs no daemon); [`RefreshPlan::with_quote`] attaches one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<Quote>,
}

/// C240: what a plan says of its selection, whatever its age then fetches of
/// it: how many things it selects, how many of those were never fetched, a
/// page with nothing to fetch apart (it is said among the skips,
/// [`SkipReason::EmptyStub`], and no refresh ever fetches it), and the oldest
/// and the newest fetch among the rest, each with its location, under the
/// names every document says them by (C162, coverage and age are the store's
/// one derivation). The selection is every tab, page and character the request
/// selects, a folder apart, before any is skipped and before the budget.
/// Epochs alone: the words for them stand beside the envelope, as the plan's
/// other ages do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanHead {
    pub selected: u64,
    pub never_fetched: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_fetch: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_fetch_location: Option<FetchedLocation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest_fetch: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest_fetch_location: Option<FetchedLocation>,
}

/// C240 (a page of a map or unique tab is fetched only where the request
/// asks for pages or names it): the pages on record of one selected tab
/// that a plan does not fetch, because the request neither
/// asked for pages nor named them. A page left as it is either way, empty
/// ([`SkipReason::EmptyStub`]) or not taken by the request's age, is not
/// counted, so `pages` is the requests that asking for pages would add
/// for this tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PagesLeftOut {
    /// The tab's id, and its name as listed.
    pub parent: String,
    pub name: String,
    /// How many of its pages on record are left out.
    pub pages: u64,
    /// The items GGG counts in them, by each page's own stub.
    pub items: i64,
}

/// What a carried quote must have in common with its envelope, so that it
/// is *about* this plan: the provider; the account by its id (C210; an
/// accountless quote, or one under a name, speaks of someone else's
/// limiter state); its echoed `work`, exactly the plan's actions as job
/// tuples, in order, since matching totals alone would let a quote for
/// other work of the same size stand in; and scope totals that sum,
/// checked for overflow, to the plan's requests.
fn check_quote_matches(
    quote: &Quote,
    provider: &str,
    account_uuid: &str,
    actions: &[RefreshAction],
) -> Result<(), String> {
    if quote.provider != provider {
        return Err(format!(
            "the quote projects provider {:?}, but the plan is for {provider:?}",
            quote.provider
        ));
    }
    if quote.account.as_deref() != Some(account_uuid) {
        return Err(format!(
            "the quote projects account {:?}, but the plan is for the account with the id {:?}",
            quote.account, account_uuid
        ));
    }
    if quote.work.len() != actions.len() {
        return Err(format!(
            "the quote projects {} job(s), but the plan authorizes {} action(s)",
            quote.work.len(),
            actions.len()
        ));
    }
    for (i, (job, action)) in quote.work.iter().zip(actions).enumerate() {
        let (kind, params) = action.job();
        if job.kind != kind || job.params != params {
            return Err(format!(
                "quoted action {i} ({} {}) is not the plan's action {i} ({kind} {params})",
                job.kind, job.params
            ));
        }
    }
    let quoted = quote
        .scopes
        .iter()
        .try_fold(0u64, |sum, s| sum.checked_add(s.requests))
        .ok_or_else(|| "the quote's scope request total overflows".to_string())?;
    if quoted != actions.len() as u64 {
        return Err(format!(
            "the quote's scopes project {quoted} request(s), but the plan authorizes {}",
            actions.len()
        ));
    }
    Ok(())
}

impl RefreshPlan {
    /// C40: the plan with the daemon's quote on it, refused where the quote
    /// is not about this plan. Consuming on purpose: the enriched plan is a
    /// new value, not an edit of a reviewed one.
    pub fn with_quote(mut self, quote: Quote) -> Result<RefreshPlan, PlanError> {
        check_quote_matches(&quote, &self.provider, &self.account_uuid, &self.actions)
            .map_err(|detail| PlanError::MalformedPlan { detail })?;
        self.quote = Some(quote);
        Ok(self)
    }
}

/// Why a plan must not be spent (C44): it is for another identity.
/// A fact that moved since refuses none: the
/// authorization is the bounded action set reviewed, not a claim about
/// the world, and the next plan reconciles.
#[derive(Debug)]
pub enum SpendError {
    /// The plan names a different provider than this frontend runs against.
    WrongProvider { plan: String, running: String },
    /// The plan names a different account uuid than the selected account
    /// (`None`: the selected account has no recorded uuid at all).
    WrongAccount {
        plan_uuid: String,
        selected_uuid: Option<String>,
    },
}

impl std::fmt::Display for SpendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SpendError::WrongProvider { plan, running } => write!(
                f,
                "the plan is for provider {plan:?}, but this frontend runs against {running:?}"
            ),
            SpendError::WrongAccount {
                plan_uuid,
                selected_uuid,
            } => write!(
                f,
                "the plan is for account uuid {plan_uuid}, but the selected account is {} — \
                 replan as the right account",
                selected_uuid.as_deref().unwrap_or("unmapped")
            ),
        }
    }
}

impl std::error::Error for SpendError {}

impl RefreshPlan {
    /// The apply-time gate, run by the frontend immediately before submit:
    /// the provider the plan names and the account it was derived for.
    pub fn check_spendable(
        &self,
        provider: &str,
        selected_uuid: Option<&str>,
    ) -> Result<(), SpendError> {
        if self.provider != provider {
            return Err(SpendError::WrongProvider {
                plan: self.provider.clone(),
                running: provider.into(),
            });
        }
        if selected_uuid != Some(self.account_uuid.as_str()) {
            return Err(SpendError::WrongAccount {
                plan_uuid: self.account_uuid.clone(),
                selected_uuid: selected_uuid.map(String::from),
            });
        }
        Ok(())
    }

    /// C111: the actions an apply may still send, and the ones already
    /// spent, in the plan's order. An action is spent when its target's
    /// latest fetch in `snapshot` landed in a response after
    /// `basis.snapshot_response` — by response, never the clock, so a
    /// replay within one second sends nothing — or when `live` holds a
    /// waiting or running job of the plan's account for the same
    /// [`Endpoint`], however the job spells it. A waiting apply holds what
    /// its `params.jobs` lists before its fan-out submits them; the child
    /// itself is named first. A target never fetched since the snapshot is
    /// unspent even where the snapshot no longer holds it: its fetch fails
    /// its own child honestly (C44).
    pub fn unspent(
        &self,
        snapshot: &RefreshSnapshot,
        live: &[JobInfo],
    ) -> (Vec<RefreshAction>, Vec<Spent>) {
        let account = self.account_uuid.as_str();
        let since = self.basis.snapshot_response;
        let mut unspent = Vec::new();
        let mut spent = Vec::new();
        for action in &self.actions {
            let (kind, params) = action.job();
            let request = Endpoint::from_job(kind, &params);
            // a fetch's from the response rows, never the target's current
            // location, which a retired row no longer carries
            let landed = match action {
                RefreshAction::ListStashes { .. } => snapshot.stash_listing,
                RefreshAction::ListCharacters { .. } => snapshot.character_listing,
                RefreshAction::FetchTab { .. }
                | RefreshAction::FetchSubstash { .. }
                | RefreshAction::FetchCharacter { .. } => {
                    request.as_ref().and_then(|e| snapshot.fetched_in(e))
                }
            };
            let fetched = landed
                .filter(|f| f.response_id > since)
                .map(|f| f.fetched_at);
            let open = || {
                live.iter().filter(|job| {
                    request.is_some()
                        && !job.state.is_terminal()
                        && job.account.as_deref() == Some(account)
                })
            };
            let holds = |job: &&JobInfo| Endpoint::from_job(&job.kind, &job.params) == request;
            let lists = |job: &&JobInfo| {
                job.kind == "apply"
                    && job.params["jobs"].as_array().is_some_and(|jobs| {
                        jobs.iter().any(|child| {
                            child["kind"].as_str().is_some_and(|kind| {
                                Endpoint::from_job(kind, &child["params"]) == request
                            })
                        })
                    })
            };
            let queued = || open().find(holds).or_else(|| open().find(lists));
            let by = match fetched {
                Some(fetched_at) => Some(SpentBy::Fetched {
                    fetched_at,
                    fetched_at_age: None,
                }),
                None => queued().map(|job| SpentBy::Queued {
                    job_id: job.id,
                    parent: job.parent,
                }),
            };
            match by {
                Some(by) => spent.push(Spent {
                    action: action.clone(),
                    by,
                }),
                None => unspent.push(action.clone()),
            }
        }
        (unspent, spent)
    }
}

/// An action of a plan that an apply did not send, and what spent it
/// (C111). Serialized as the action's own object beside `fetched_at`, or
/// beside `job_id` (and `parent`, the apply that queued it).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spent {
    pub action: RefreshAction,
    #[serde(flatten)]
    pub by: SpentBy,
}

impl Spent {
    pub fn aged(mut self, now: i64) -> Spent {
        if let SpentBy::Fetched {
            fetched_at,
            fetched_at_age,
        } = &mut self.by
        {
            *fetched_at_age = Some(acquisition_store::age::ago(now, Some(*fetched_at)));
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum SpentBy {
    /// The target was fetched after the plan's snapshot; `fetched_at_age`
    /// says it in words at the answer's time ([`Spent::aged`], C53).
    Fetched {
        fetched_at: i64,
        #[serde(skip_serializing_if = "Option::is_none")]
        fetched_at_age: Option<String>,
    },
    /// The same request is waiting or running in the daemon.
    Queued {
        job_id: JobId,
        #[serde(skip_serializing_if = "Option::is_none")]
        parent: Option<JobId>,
    },
}

/// Actions rendered as the `apply` parent's params — the explicit
/// `(kind, params)` child tuples the daemon admits or refuses whole at
/// submit. One rendering for every frontend, over the plan's unspent
/// actions (C111), so what apply submits cannot drift from what the plan
/// authorized. It carries no `max_requests`: a budget cuts a plan where
/// it is compiled (C42), and an apply cuts nothing.
pub fn apply_params_of(actions: &[RefreshAction]) -> Value {
    let jobs: Vec<Value> = actions
        .iter()
        .map(|action| {
            let (kind, params) = action.job();
            json!({ "kind": kind, "params": params })
        })
        .collect();
    json!({ "jobs": jobs })
}

impl RefreshPlan {
    /// Parse a serialized plan back into a checked envelope
    /// ([`RefreshPlan`]). The schema stamp is read before the shape, so
    /// another build's plan reports [`PlanError::PlanSchemaUnsupported`]
    /// and not an unknown field.
    pub fn from_value(value: &Value) -> Result<RefreshPlan, PlanError> {
        let found = value
            .get("plan_schema")
            .and_then(Value::as_i64)
            .ok_or_else(|| PlanError::MalformedPlan {
                detail: "missing integer `plan_schema`".into(),
            })?;
        if found != REFRESH_PLAN_SCHEMA {
            return Err(PlanError::PlanSchemaUnsupported {
                found,
                supported: REFRESH_PLAN_SCHEMA,
            });
        }
        let plan: RefreshPlan =
            serde_json::from_value(value.clone()).map_err(|e| PlanError::MalformedPlan {
                detail: e.to_string(),
            })?;
        // Serde ignores extra fields beside an internally tagged *unit*
        // variant's `kind` (`never_fetched`, `folder`, `deleted`, …),
        // `deny_unknown_fields` or not, so the parsed plan must re-serialize
        // to exactly the input. The quote stands aside: it is an
        // observation with its own strict shape.
        let mut given = value.clone();
        if let Some(o) = given.as_object_mut() {
            o.shift_remove("quote");
        }
        let expected = serde_json::to_value(RefreshPlan {
            quote: None,
            ..plan.clone()
        })
        .map_err(|e| PlanError::MalformedPlan {
            detail: e.to_string(),
        })?;
        if given != expected {
            return Err(PlanError::MalformedPlan {
                detail: "the envelope carries content this build would not write (a field on a \
                         reason or skip entry this build does not know, or a field it always \
                         writes left out)"
                    .into(),
            });
        }
        Ok(plan)
    }
}

/// The raw JSON shape of a plan; deserialization validates through the
/// `TryFrom` below on every path.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RefreshPlanWire {
    plan_schema: i64,
    operation: String,
    provider: String,
    account_uuid: String,
    account_name: Option<String>,
    realm: Realm,
    league: String,
    generated_at: i64,
    basis: PlanBasis,
    max_age_seconds: u32,
    head: PlanHead,
    actions: Vec<RefreshAction>,
    skipped_tabs: Vec<SkippedTab>,
    unknown_tabs: Vec<String>,
    #[serde(default)]
    pages_left_out: Vec<PagesLeftOut>,
    skipped_characters: Vec<SkippedCharacter>,
    unknown_characters: Vec<String>,
    logical_requests: u64,
    wire_sends: WireEstimate,
    #[serde(default)]
    budget: Option<PlanBudget>,
    #[serde(default)]
    quote: Option<Quote>,
}

impl TryFrom<RefreshPlanWire> for RefreshPlan {
    type Error = String;
    fn try_from(wire: RefreshPlanWire) -> Result<Self, String> {
        if wire.plan_schema != REFRESH_PLAN_SCHEMA {
            return Err(format!(
                "refresh plan declares schema {}, not this build's v{REFRESH_PLAN_SCHEMA}",
                wire.plan_schema
            ));
        }
        if wire.operation != "refresh" {
            return Err(format!(
                "a RefreshPlan's operation must be \"refresh\", not {:?}",
                wire.operation
            ));
        }
        // C240: the plan's window is its request's
        let window = match wire.basis.request.age() {
            Some(Age::OlderThan(seconds)) => seconds,
            Some(Age::NeverFetched) | None => 0,
        };
        if wire.max_age_seconds != window {
            return Err(format!(
                "max_age_seconds says {}, but the plan's request gives {window}",
                wire.max_age_seconds
            ));
        }
        // Every action is on the envelope's realm, and every league-bearing
        // action on its league; a realm-wide action (the character list)
        // carries no league and is in-envelope for any league of its realm.
        if let Some(stray) = wire
            .actions
            .iter()
            .find(|a| a.realm() != wire.realm || a.league().is_some_and(|l| l != wire.league))
        {
            return Err(format!(
                "action for {}/{:?} inside a plan for {}/{:?}",
                stray.realm(),
                stray.league().unwrap_or("<realm-wide>"),
                wire.realm,
                wire.league
            ));
        }
        // The derived quantities are recomputed, never taken on faith: the
        // budget's check below (C42) trusts `logical_requests`, and a forged
        // range would mislead the review the plan exists for.
        let logical = wire.actions.len() as u64;
        if wire.logical_requests != logical {
            return Err(format!(
                "logical_requests says {} but the plan lists {logical} actions",
                wire.logical_requests
            ));
        }
        let expected = wire_estimate(logical);
        if wire.wire_sends != expected {
            return Err(format!(
                "wire_sends does not recompute from {logical} actions \
                 (got {}..{} with {} prerequisites, expected {}..{} with {})",
                wire.wire_sends.min,
                wire.wire_sends.max,
                wire.wire_sends.prerequisites.len(),
                expected.min,
                expected.max,
                expected.prerequisites.len()
            ));
        }
        // C42: a budget holds the actions to it — never more than its
        // count, and all of it where any was left out
        if let Some(budget) = &wire.budget {
            if logical > budget.max_requests.get() {
                return Err(format!(
                    "the plan lists {logical} actions, over its budget of {}",
                    budget.max_requests
                ));
            }
            if budget.left_out > 0 && logical < budget.max_requests.get() {
                return Err(format!(
                    "the plan says its budget of {} left {} out, but it lists {logical} actions",
                    budget.max_requests, budget.left_out
                ));
            }
        }
        if let Some(quote) = &wire.quote {
            check_quote_matches(quote, &wire.provider, &wire.account_uuid, &wire.actions)?;
        }
        Ok(RefreshPlan {
            plan_schema: wire.plan_schema,
            operation: wire.operation,
            provider: wire.provider,
            account_uuid: wire.account_uuid,
            account_name: wire.account_name,
            realm: wire.realm,
            league: wire.league,
            generated_at: wire.generated_at,
            basis: wire.basis,
            max_age_seconds: wire.max_age_seconds,
            head: wire.head,
            actions: wire.actions,
            skipped_tabs: wire.skipped_tabs,
            unknown_tabs: wire.unknown_tabs,
            pages_left_out: wire.pages_left_out,
            skipped_characters: wire.skipped_characters,
            unknown_characters: wire.unknown_characters,
            logical_requests: wire.logical_requests,
            wire_sends: wire.wire_sends,
            budget: wire.budget,
            quote: wire.quote,
        })
    }
}

/// C240 — a plan compiled from a refresh request over the store's facts
/// (`Store::refresh_facts`). The first plan of a command, and the one
/// plan of a surface that sends no round of its own (`--plan`, the MCP):
/// [`plan_request_after`] with nothing sent.
///
/// - **Who is chosen.** A facet's ids name its things: a folder and a page
///   whose parent is off the record are skipped saying so, and an id the facts
///   lack is unknown. A filter chooses by the store's one predicate (C241),
///   which chooses neither, so neither is skipped. A page is fetched where it
///   is named by its own id, or where the request asks for pages and selects
///   its tab, never by its tab's selection alone; the pages so left out are
///   said per tab ([`PagesLeftOut`]).
/// - **How it is judged.** With no age, everything selected is fetched
///   however fresh, the listing it is read from first. Under
///   `older_than`, what was never fetched, is older, or is disputed
///   by a newer listing, and a listing never fetched or older. Under
///   `never_fetched`, the never fetched alone, and a listing only where
///   none is on record. Each selected thing is judged alone, a page
///   apart from its tab.
/// - **What it says.** Its `basis.request`, its authority; its `head`, over
///   the whole selection ([`PlanHead`]).
///
/// `budget` cuts it as it cuts any plan (C42), and one that its listings
/// alone would spend is refused ([`PlanError::BudgetOnListings`]): every
/// run of a request sends its listings first, so no run under that budget
/// would fetch anything.
pub fn plan_request(
    provider: &str,
    snapshot: &RefreshSnapshot,
    request: &RefreshRequest,
    now: i64,
    budget: Option<NonZeroU64>,
) -> Result<RefreshPlan, PlanError> {
    let nothing_sent = Sent::default();
    let (After::Next(plan) | After::Spent(plan) | After::Done(plan)) =
        plan_request_after(provider, snapshot, request, now, &nothing_sent, budget)?;
    Ok(plan)
}

/// What a command that applies a request round after round does next
/// ([`plan_request_after`]). Each carries the request's plan compiled
/// now, less what the command has sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum After {
    /// A round to send: requests the command has not sent, cut to what
    /// its budget has left.
    Next(RefreshPlan),
    /// The command's budget is spent and requests are left: the plan
    /// holds them all, under no budget, to say what is left. Nothing
    /// sends it.
    Spent(RefreshPlan),
    /// Nothing the request selects is unsent: the plan holds no action,
    /// and what it skipped says why.
    Done(RefreshPlan),
}

/// C240 — a request authorizes its rounds: each is the same request
/// compiled again over the facts as they now stand, less what the command
/// has sent, which is left out before the cut (C42, a plan is cut where it
/// is compiled). `budget` is the command's, in logical requests, over all
/// its rounds: a round is cut to `budget` less the count of `sent`, and
/// its envelope's budget says that remainder. So no request is sent twice
/// by one command, and its rounds together send at most `budget`.
///
/// With nothing sent this is the command's first plan, and the one place
/// a budget is refused ([`PlanError::BudgetOnListings`]); a later round
/// refuses none, since a refusal there would follow a send.
pub fn plan_request_after(
    provider: &str,
    snapshot: &RefreshSnapshot,
    request: &RefreshRequest,
    now: i64,
    sent: &Sent,
    budget: Option<NonZeroU64>,
) -> Result<After, PlanError> {
    let realm = realm_of(snapshot)?;
    if request.tabs().is_some() && !Family::Stashes.accepts(realm) {
        return Err(PlanError::TabsNotTaken { realm });
    }
    let judge = match request.age() {
        None => Judge::Named,
        Some(Age::OlderThan(seconds)) => Judge::Window(seconds),
        Some(Age::NeverFetched) => Judge::NeverFetched,
    };
    let compile = Compile::of(realm, snapshot, judge, now);
    let selected = compile.selected(request);
    let tabs = match request.tabs() {
        Some(chosen) => compile.tabs(|tab| selected.holds_tab(tab), chosen.ids()),
        None => Facet::empty(),
    };
    let characters = match request.characters() {
        Some(chosen) => compile.characters(|c| selected.holds_character(c), chosen.ids()),
        None => Facet::empty(),
    };
    let said = compile.said(&selected);
    // C111: of two fetches of one second the response tells the earlier,
    // so the same command run again takes what the last run did not
    let landed = |action: &RefreshAction| {
        let (kind, params) = action.job();
        let target = Endpoint::from_job(kind, &params)?;
        snapshot.fetched_in(&target).map(|f| f.response_id)
    };
    let compiled = Compiled::of(tabs, characters, landed);
    if let Some(budget) = budget
        && sent.is_empty()
        && budget.get() <= compiled.listings
    {
        return Err(PlanError::BudgetOnListings {
            budget: budget.get(),
            listings: compiled.listings,
        });
    }
    let unsent = |action: &&RefreshAction| !sent.holds(action);
    let unsent: Vec<RefreshAction> = compiled.actions.iter().filter(unsent).cloned().collect();
    // what the budget has left for this round; none where there is none
    let left = budget.map(|budget| budget.get().saturating_sub(sent.count()));
    let plan =
        |actions, budget| compile.plan(provider, request.clone(), compiled, said, actions, budget);
    Ok(match left {
        Some(0) if !unsent.is_empty() => After::Spent(plan(unsent, None)),
        left => {
            let goes_on = !unsent.is_empty();
            let (actions, budget) = cut(unsent, left.and_then(NonZeroU64::new));
            let plan = plan(actions, budget);
            if goes_on {
                After::Next(plan)
            } else {
                After::Done(plan)
            }
        }
    })
}

/// The requests a command has sent over its rounds, each once: the one
/// rule of what a refresh applied to its end sends and what is left. A
/// request is told by the job it is sent as ([`RefreshAction::job`]), so
/// the same fetch planned again for another reason is the same request.
/// A request's compile leaves these out before it cuts
/// ([`plan_request_after`], C42), and counts them against its budget.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sent(BTreeSet<String>);

impl Sent {
    fn key(action: &RefreshAction) -> String {
        let (kind, params) = action.job();
        format!("{kind} {params}")
    }

    /// Whether the command has sent this request.
    pub fn holds(&self, action: &RefreshAction) -> bool {
        self.0.contains(&Sent::key(action))
    }

    /// The requests of `plan` the command has not sent, in its order:
    /// with none, it is at its end.
    pub fn unsent<'a>(&'a self, plan: &'a RefreshPlan) -> impl Iterator<Item = &'a RefreshAction> {
        plan.actions.iter().filter(|action| !self.holds(action))
    }

    /// `actions` are sent: each is held from here on.
    pub fn add(&mut self, actions: &[RefreshAction]) {
        self.0.extend(actions.iter().map(Sent::key));
    }

    /// How many requests the command has sent.
    pub fn count(&self) -> u64 {
        self.0.len() as u64
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// The realm a snapshot names, as this build knows it.
fn realm_of(snapshot: &RefreshSnapshot) -> Result<Realm, PlanError> {
    Realm::parse(&snapshot.realm).ok_or_else(|| PlanError::UnknownRealm {
        realm: snapshot.realm.clone(),
    })
}

/// Both facets of a compile in the plan's one order ([`ranked`]), uncut,
/// with how many of its actions are listings, and what it left out.
struct Compiled {
    actions: Vec<RefreshAction>,
    listings: u64,
    skipped_tabs: Vec<SkippedTab>,
    unknown_tabs: Vec<String>,
    skipped_characters: Vec<SkippedCharacter>,
    unknown_characters: Vec<String>,
}

impl Compiled {
    /// `landed` is [`ranked`]'s.
    fn of(
        tabs: Facet<SkippedTab>,
        characters: Facet<SkippedCharacter>,
        landed: impl Fn(&RefreshAction) -> Option<i64>,
    ) -> Compiled {
        let listings: Vec<RefreshAction> =
            tabs.listing.into_iter().chain(characters.listing).collect();
        Compiled {
            listings: listings.len() as u64,
            actions: ranked(
                listings,
                tabs.fetches.into_iter().chain(characters.fetches).collect(),
                landed,
            ),
            skipped_tabs: tabs.skipped,
            unknown_tabs: tabs.unknown,
            skipped_characters: characters.skipped,
            unknown_characters: characters.unknown,
        }
    }
}

/// What a plan says of its selection beside its actions.
struct Said {
    head: PlanHead,
    pages_left_out: Vec<PagesLeftOut>,
}

/// One facet's compiled output: its listing, its fetches each with its
/// [`Rank`], the selected things it left out with why, and the
/// ids named that the facts lack.
struct Facet<S> {
    listing: Option<RefreshAction>,
    fetches: Vec<(Rank, RefreshAction)>,
    skipped: Vec<S>,
    unknown: Vec<String>,
}

impl<S> Facet<S> {
    fn empty() -> Facet<S> {
        Facet {
            listing: None,
            fetches: Vec::new(),
            skipped: Vec::new(),
            unknown: Vec::new(),
        }
    }
}

/// C42 (a plan's actions are in one order, likeliest changed first): a plan's
/// actions are the stash listing, then the character listing, then every fetch
/// of both facets together, ranked: first those a listing newer than their
/// fetch disputes, then those never fetched, then the rest; within each, the
/// oldest fetch first; then, of fetches of one second, the one that `landed`
/// in the earlier response; then as `fetches` has them, tabs before characters
/// and each in the snapshot's order, for the sort is stable. A disputed target
/// is proof of change, and one never fetched holds nothing at all; the oldest
/// fetch has had the longest to drift. A budget keeps the first actions of
/// this order, so what it keeps is what most likely changed.
fn ranked(
    listings: impl IntoIterator<Item = RefreshAction>,
    mut fetches: Vec<(Rank, RefreshAction)>,
    landed: impl Fn(&RefreshAction) -> Option<i64>,
) -> Vec<RefreshAction> {
    // what holds no fetch is told by none, a revived target's old one
    // among them
    fetches.sort_by_cached_key(|(rank, action)| (*rank, rank.1.and_then(|_| landed(action))));
    listings
        .into_iter()
        .chain(fetches.into_iter().map(|(_, action)| action))
        .collect()
}

/// C42: a plan cut to its budget, made where it is compiled and before
/// any quote: the first `budget` actions of [`ranked`]'s order, a listing
/// counted like any other, and the count of the rest. What is skipped or
/// unknown is said as without a budget. No budget, no cut, and no
/// [`PlanBudget`].
fn cut(
    mut actions: Vec<RefreshAction>,
    budget: Option<NonZeroU64>,
) -> (Vec<RefreshAction>, Option<PlanBudget>) {
    let Some(max_requests) = budget else {
        return (actions, None);
    };
    let kept = usize::try_from(max_requests.get())
        .unwrap_or(usize::MAX)
        .min(actions.len());
    let left_out = (actions.len() - kept) as u64;
    actions.truncate(kept);
    (
        actions,
        Some(PlanBudget {
            max_requests,
            left_out,
        }),
    )
}

/// Where a fetch stands in [`ranked`]'s order: disputed, never fetched or
/// fetched at a time, then the fetch its target's facts hold.
type Rank = (u8, Option<i64>);

/// C42: the one reading of the evidence that gives a fetch its reason and its
/// rank, of a tab or a character the checks before it let through (a folder,
/// an empty page, a character deleted, expired or of no league stand first). A
/// listing newer than the target's fetch (one as old, or of the same second,
/// says nothing of it) disagrees with it (a tab's count; a character's
/// experience, else its league), or it was never fetched, or it was fetched at
/// a time. A window fetches the first two and judges the third
/// ([`Evidence::by_window`]); what is named fetches all three, ranked the
/// same; a request for the never fetched takes the second alone (`Judge`).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Evidence {
    Disputed {
        fetched_at: i64,
        reason: FetchReason,
    },
    NeverFetched,
    FetchedAt(i64),
}

impl Evidence {
    /// A tab's: a listing newer than our fetch counting differently is
    /// proof of change. An agreeing count proves nothing either way.
    fn of_tab(tab: &TabSnapshot) -> Evidence {
        let Some(fetched_at) = tab.fetched_at else {
            return Evidence::NeverFetched;
        };
        if tab.listed_at.is_some_and(|at| at > fetched_at)
            && let Some(listed) = tab.metadata.get("items").and_then(Value::as_i64)
            && listed != tab.item_count
        {
            return Evidence::Disputed {
                fetched_at,
                reason: FetchReason::ListedCountDisagrees {
                    listed,
                    held: tab.item_count,
                },
            };
        }
        Evidence::FetchedAt(fetched_at)
    }

    /// A character's (C62): a listing newer than our fetch reporting a
    /// different `experience` proves play since — judged only when both
    /// the entry and the fetched body carry it; else the listing's league
    /// (the row's, listing-owned) differing from the fetched body's.
    fn of_character(c: &CharacterSnapshot) -> Evidence {
        let Some(fetched_at) = c.fetched_at else {
            return Evidence::NeverFetched;
        };
        if c.listed_at.is_some_and(|at| at > fetched_at) {
            if let (Some(listed), Some(held)) = (
                c.listed.get("experience").and_then(Value::as_i64),
                c.fetched.get("experience").and_then(Value::as_i64),
            ) && listed != held
            {
                return Evidence::Disputed {
                    fetched_at,
                    reason: FetchReason::ListedExperienceDisagrees { listed, held },
                };
            }
            if let (Some(listed), Some(held)) = (
                c.league.as_deref(),
                c.fetched.get("league").and_then(Value::as_str),
            ) && listed != held
            {
                return Evidence::Disputed {
                    fetched_at,
                    reason: FetchReason::ListedLeagueDisagrees {
                        listed: listed.into(),
                        held: held.into(),
                    },
                };
            }
        }
        Evidence::FetchedAt(fetched_at)
    }

    fn rank(&self) -> Rank {
        match self {
            Evidence::Disputed { fetched_at, .. } => (0, Some(*fetched_at)),
            Evidence::NeverFetched => (1, None),
            Evidence::FetchedAt(at) => (2, Some(*at)),
        }
    }

    /// A window's verdict, a request's `older_than`: the disputed and the
    /// never fetched are fetched, saying so, whatever their age; a fetch at a
    /// time is fetched past the window (`Stale`), and inside it is `Err(age)`.
    /// `fetched_at` is the store's word: `None` covers a location a listing
    /// revived, whose old facts went with the retirement.
    fn by_window(self, max_age: i64, now: i64) -> Result<FetchReason, i64> {
        match self {
            Evidence::Disputed { reason, .. } => Ok(reason),
            Evidence::NeverFetched => Ok(FetchReason::NeverFetched),
            Evidence::FetchedAt(at) => {
                past_window(at, max_age, now).map(|age| FetchReason::Stale { age_seconds: age })
            }
        }
    }
}

/// Whether a facet's listing is wanted, and whether the facet is the
/// listing **alone**: with no basis on record the plan has no membership
/// authority, so every fetch defers to the next plan (C38, binding plans)
/// — even entities on record from direct fetches.
fn listing_verdict(basis: Option<&ListingBasis>, max_age: i64, now: i64) -> Option<ListingReason> {
    match basis {
        None => Some(ListingReason::NeverListed),
        Some(basis) => past_window(basis.fetched_at, max_age, now)
            .ok()
            .map(|age| ListingReason::Stale { age_seconds: age }),
    }
}

/// How a compile judges what its caller chose: the one place a listing
/// and a fetch are given their reason, or a chosen thing is left as it
/// is.
enum Judge {
    /// What is asked for by name is fetched however fresh, and the
    /// listing it is read from on every run (C76): a request that gives
    /// no age.
    Named,
    /// A window of seconds, a request's `older_than`:
    /// the disputed, the never fetched and what is past it are fetched,
    /// and a listing never fetched or past it ([`Evidence::by_window`],
    /// [`listing_verdict`]).
    Window(u32),
    /// A request's `never_fetched` (C240): the never fetched alone, and
    /// a listing only where none is on record.
    NeverFetched,
}

/// Why a judge fetches nothing of a chosen thing the checks let through,
/// with the age of its fetch: inside the window, or fetched at all under
/// a request for the never fetched.
enum Kept {
    Fresh(i64),
    Fetched(i64),
}

impl Judge {
    fn listing(&self, basis: Option<&ListingBasis>, now: i64) -> Option<ListingReason> {
        match self {
            Judge::Named => Some(match basis {
                None => ListingReason::NeverListed,
                Some(_) => ListingReason::Selected,
            }),
            Judge::Window(max_age) => listing_verdict(basis, i64::from(*max_age), now),
            Judge::NeverFetched => basis.is_none().then_some(ListingReason::NeverListed),
        }
    }

    fn fetch(&self, evidence: Evidence, now: i64) -> Result<FetchReason, Kept> {
        match (self, evidence) {
            (Judge::Named, _) => Ok(FetchReason::Selected),
            (Judge::Window(max_age), evidence) => evidence
                .by_window(i64::from(*max_age), now)
                .map_err(Kept::Fresh),
            (Judge::NeverFetched, Evidence::NeverFetched) => Ok(FetchReason::NeverFetched),
            (
                Judge::NeverFetched,
                Evidence::Disputed { fetched_at, .. } | Evidence::FetchedAt(fetched_at),
            ) => {
                // the age alone is read: either side of any window
                let (Ok(age) | Err(age)) = past_window(fetched_at, 0, now);
                Err(Kept::Fetched(age))
            }
        }
    }
}

/// One compile of a request (C240): a snapshot at a time, under one
/// judge. The checks that stand before any reading of freshness, the verdicts,
/// and the envelope are here once.
struct Compile<'a> {
    realm: Realm,
    snapshot: &'a RefreshSnapshot,
    /// The snapshot's tabs by id: which row is a page is the store's
    /// reading (`TabRows::standing`), the one a filter chooses by.
    rows: TabRows<'a, TabSnapshot>,
    judge: Judge,
    now: i64,
}

impl<'a> Compile<'a> {
    fn of(realm: Realm, snapshot: &'a RefreshSnapshot, judge: Judge, now: i64) -> Compile<'a> {
        Compile {
            realm,
            snapshot,
            rows: TabRows::of(&snapshot.tabs),
            judge,
            now,
        }
    }

    /// Whether `tab` is a page: its parent on record is a map or unique
    /// tab.
    fn is_page(&self, tab: &TabSnapshot) -> bool {
        matches!(self.rows.standing(tab), Standing::Page { .. })
    }

    /// Whether a list of ids names `tab`: by its own id, or, for a page
    /// where `pages` are asked for, by its tab's. A page is never named
    /// by its tab's id alone.
    fn names(&self, ids: &[String], pages: bool, tab: &TabSnapshot) -> bool {
        let own = ids.contains(&tab.id);
        match self.rows.standing(tab) {
            Standing::Page { parent } => own || pages && ids.contains(&parent.id),
            Standing::Folder | Standing::Orphan | Standing::Tab { .. } => own,
        }
    }

    /// A page whose stub counts 0 items while the store holds none at
    /// it. Only a page's stub carries the count; a listing entry or a
    /// folder child never trips this.
    fn is_empty_page(&self, tab: &TabSnapshot) -> bool {
        self.is_page(tab)
            && tab.metadata.get("items").and_then(Value::as_i64) == Some(0)
            && tab.item_count == 0
    }

    /// The tab facet: the stash listing as the judge wants it, and of
    /// each tab `chosen` a fetch or why not. `named` are the ids the
    /// caller named, reported where the facts lack them.
    fn tabs(&self, chosen: impl Fn(&TabSnapshot) -> bool, named: &[String]) -> Facet<SkippedTab> {
        let snapshot = self.snapshot;
        let mut facet = Facet::empty();
        let listing_alone = snapshot.stash_listing.is_none();
        let listing = self
            .judge
            .listing(snapshot.stash_listing.as_ref(), self.now);
        facet.listing = listing.map(|reason| RefreshAction::ListStashes {
            realm: self.realm,
            league: snapshot.league.clone(),
            reason,
        });
        for tab in &snapshot.tabs {
            if !chosen(tab) {
                continue;
            }
            let verdict = if listing_alone {
                Err(SkipReason::AwaitingListing)
            } else if acquisition_store::is_folder_type(&tab.r#type) {
                Err(SkipReason::Folder)
            } else if self.is_empty_page(tab) {
                Err(SkipReason::EmptyStub)
            } else {
                // C42: whatever the judge, a fetch is ranked by the one
                // reading of its evidence
                let evidence = Evidence::of_tab(tab);
                let rank = evidence.rank();
                self.judge
                    .fetch(evidence, self.now)
                    .map_err(|kept| match kept {
                        Kept::Fresh(age) => SkipReason::Fresh { age_seconds: age },
                        Kept::Fetched(age) => SkipReason::Fetched { age_seconds: age },
                    })
                    .and_then(|reason| self.fetch_action(tab, reason))
                    .map(|action| (rank, action))
            };
            match verdict {
                Ok(fetch) => facet.fetches.push(fetch),
                Err(reason) => facet.skipped.push(SkippedTab {
                    id: tab.id.clone(),
                    name: tab.name.clone(),
                    reason,
                }),
            }
        }
        facet.unknown = named
            .iter()
            .filter(|w| self.rows.row(w).is_none())
            .cloned()
            .collect();
        facet
    }

    /// The character facet, as [`Compile::tabs`] is the tabs'.
    fn characters(
        &self,
        chosen: impl Fn(&CharacterSnapshot) -> bool,
        named: &[String],
    ) -> Facet<SkippedCharacter> {
        let snapshot = self.snapshot;
        let mut facet = Facet::empty();
        let listing_alone = snapshot.character_listing.is_none();
        let listing = self
            .judge
            .listing(snapshot.character_listing.as_ref(), self.now);
        facet.listing = listing.map(|reason| RefreshAction::ListCharacters {
            realm: self.realm,
            reason,
        });
        for c in &snapshot.characters {
            if !chosen(c) {
                continue;
            }
            let verdict = if listing_alone {
                Err(CharacterSkipReason::AwaitingListing)
            } else if c.league.is_none() {
                Err(CharacterSkipReason::NoLeague)
            } else if listed_flag(c, "deleted") {
                Err(CharacterSkipReason::Deleted)
            } else if listed_flag(c, "expired") {
                Err(CharacterSkipReason::Expired)
            } else {
                let evidence = Evidence::of_character(c);
                let rank = evidence.rank();
                self.judge
                    .fetch(evidence, self.now)
                    .map_err(|kept| match kept {
                        Kept::Fresh(age) => CharacterSkipReason::Fresh { age_seconds: age },
                        Kept::Fetched(age) => CharacterSkipReason::Fetched { age_seconds: age },
                    })
                    .map(|reason| {
                        (
                            rank,
                            RefreshAction::FetchCharacter {
                                realm: self.realm,
                                league: snapshot.league.clone(),
                                id: c.id.clone(),
                                name: c.name.clone(),
                                reason,
                            },
                        )
                    })
            };
            match verdict {
                Ok(fetch) => facet.fetches.push(fetch),
                Err(reason) => facet.skipped.push(SkippedCharacter {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    reason,
                }),
            }
        }
        facet.unknown = named
            .iter()
            .filter(|w| !snapshot.characters.iter().any(|c| &c.id == *w))
            .cloned()
            .collect();
        facet
    }

    /// A fetch action for `tab`: under its parent when it is a page, by
    /// its own id when its parent is anything else on record (a folder
    /// child — folders group, they don't contain) or absent entirely (a
    /// top-level tab). `Err` is the one unrenderable case: a recorded
    /// parent that is no longer on record — the store keeps substash rows
    /// when a listing retires their parent, so guessing an endpoint here
    /// would fetch the wrong path.
    fn fetch_action(
        &self,
        tab: &TabSnapshot,
        reason: FetchReason,
    ) -> Result<RefreshAction, SkipReason> {
        let (realm, league) = (self.realm, self.snapshot.league.clone());
        Ok(match (self.rows.standing(tab), tab.parent.as_deref()) {
            (Standing::Orphan, Some(parent)) => {
                return Err(SkipReason::OrphanedParent {
                    parent: parent.into(),
                });
            }
            (Standing::Page { parent }, _) => RefreshAction::FetchSubstash {
                realm,
                league,
                parent: parent.id.clone(),
                id: tab.id.clone(),
                name: tab.name.clone(),
                tab_type: tab.r#type.clone(),
                reason,
            },
            (Standing::Folder | Standing::Tab { .. } | Standing::Orphan, _) => {
                RefreshAction::FetchTab {
                    realm,
                    league,
                    id: tab.id.clone(),
                    name: tab.name.clone(),
                    tab_type: tab.r#type.clone(),
                    reason,
                }
            }
        })
    }

    /// What `request` selects of the snapshot, before any verdict (C240,
    /// C241): by id as [`Compile::names`] reads a list of ids, or by the
    /// store's filter, whose pages are selected only where the request
    /// asks for pages.
    fn selected(&self, request: &RefreshRequest) -> Selected<'a> {
        let snapshot = self.snapshot;
        let tabs: Vec<&TabSnapshot> = match request.tabs() {
            None => Vec::new(),
            Some(Chosen::Ids(ids)) => {
                let named = |tab: &&TabSnapshot| self.names(ids, request.pages(), tab);
                snapshot.tabs.iter().filter(named).collect()
            }
            Some(Chosen::Filter(filter)) => {
                let chosen = filter.choose(&snapshot.tabs);
                let pages = chosen.pages.iter().filter(|_| request.pages());
                let ids: HashSet<&str> = chosen
                    .tabs
                    .iter()
                    .chain(pages)
                    .map(|t| t.id.as_str())
                    .collect();
                let held = |tab: &&TabSnapshot| ids.contains(tab.id.as_str());
                snapshot.tabs.iter().filter(held).collect()
            }
        };
        let characters: Vec<&CharacterSnapshot> = match request.characters() {
            None => Vec::new(),
            Some(Chosen::Ids(ids)) => {
                let named = |c: &&CharacterSnapshot| ids.contains(&c.id);
                snapshot.characters.iter().filter(named).collect()
            }
            Some(Chosen::Filter(filter)) => filter.choose(&snapshot.characters),
        };
        Selected {
            tab_ids: tabs.iter().map(|t| t.id.as_str()).collect(),
            character_ids: characters.iter().map(|c| c.id.as_str()).collect(),
            tabs,
            characters,
        }
    }

    /// What the plan says of `selected` beside its actions: the
    /// pages left out per tab, each of which the same request with pages
    /// would fetch, and the head.
    fn said(&self, selected: &Selected<'a>) -> Said {
        let mut pages_left_out: Vec<PagesLeftOut> = Vec::new();
        for page in &self.snapshot.tabs {
            let Standing::Page { parent } = self.rows.standing(page) else {
                continue;
            };
            if !selected.holds_tab(parent) || selected.holds_tab(page) || self.is_empty_page(page) {
                continue;
            }
            // judged as it would be if it were selected
            if self.judge.fetch(Evidence::of_tab(page), self.now).is_err() {
                continue;
            }
            let counted = page.metadata.get("items").and_then(Value::as_i64);
            let items = counted.unwrap_or(0).max(0);
            match pages_left_out.iter_mut().find(|p| p.parent == parent.id) {
                Some(left) => {
                    left.pages += 1;
                    left.items = left.items.saturating_add(items);
                }
                None => pages_left_out.push(PagesLeftOut {
                    parent: parent.id.clone(),
                    name: parent.name.clone(),
                    pages: 1,
                    items,
                }),
            }
        }
        // C162: the span is the store's derivation, over the selection's
        // fetched places in the snapshot's order, tabs before characters
        let tabs = selected.tabs.iter().copied();
        let tabs = tabs.filter(|t| !acquisition_store::is_folder_type(&t.r#type));
        let places: Vec<(Option<i64>, Thing<'a>)> = tabs
            .map(|t| (t.fetched_at, Thing::Tab(t)))
            .chain(
                selected
                    .characters
                    .iter()
                    .map(|c| (c.fetched_at, Thing::Character(c))),
            )
            .collect();
        // an empty page waits for no fetch
        let empty = selected.tabs.iter().copied();
        let empty = empty.filter(|t| t.fetched_at.is_none() && self.is_empty_page(t));
        let fetched: Vec<(i64, Thing<'a>)> = places
            .iter()
            .filter_map(|(at, place)| Some(((*at)?, *place)))
            .collect();
        let span = acquisition_store::coverage::span_of(&fetched, &[], |place| match place {
            Thing::Tab(tab) => FetchedLocation {
                kind: "stash".into(),
                id: tab.id.clone(),
                name: acquisition_store::coverage::location_name(&tab.name),
                realm: self.snapshot.realm.clone(),
                league: Some(self.snapshot.league.clone()),
            },
            Thing::Character(c) => FetchedLocation {
                kind: "character".into(),
                id: c.id.clone(),
                name: acquisition_store::coverage::location_name(&c.name),
                realm: self.snapshot.realm.clone(),
                league: c.league.clone(),
            },
        });
        Said {
            head: PlanHead {
                selected: places.len() as u64,
                never_fetched: (places.len() - fetched.len() - empty.count()) as u64,
                oldest_fetch: span.oldest_fetch,
                oldest_fetch_location: span.oldest_fetch_location,
                newest_fetch: span.newest_fetch,
                newest_fetch_location: span.newest_fetch_location,
            },
            pages_left_out,
        }
    }

    /// The envelope: `actions` are `compiled`'s, cut or not, and `budget`
    /// what cut them.
    fn plan(
        &self,
        provider: &str,
        request: RefreshRequest,
        compiled: Compiled,
        said: Said,
        actions: Vec<RefreshAction>,
        budget: Option<PlanBudget>,
    ) -> RefreshPlan {
        let snapshot = self.snapshot;
        let max_age_seconds = match self.judge {
            Judge::Window(seconds) => seconds,
            Judge::Named | Judge::NeverFetched => 0,
        };
        let logical_requests = actions.len() as u64;
        RefreshPlan {
            plan_schema: REFRESH_PLAN_SCHEMA,
            operation: "refresh".into(),
            provider: provider.into(),
            account_uuid: snapshot.account_uuid.clone(),
            account_name: snapshot.account_name.clone(),
            realm: self.realm,
            league: snapshot.league.clone(),
            generated_at: self.now,
            basis: PlanBasis {
                snapshot_taken_at: snapshot.taken_at,
                snapshot_response: snapshot.response_watermark,
                stash_listing: snapshot.stash_listing,
                character_listing: snapshot.character_listing,
                request,
            },
            max_age_seconds,
            head: said.head,
            actions,
            skipped_tabs: compiled.skipped_tabs,
            unknown_tabs: compiled.unknown_tabs,
            pages_left_out: said.pages_left_out,
            skipped_characters: compiled.skipped_characters,
            unknown_characters: compiled.unknown_characters,
            logical_requests,
            wire_sends: wire_estimate(logical_requests),
            budget,
            quote: None,
        }
    }
}

/// What a request selects of a snapshot ([`Compile::selected`]), in the
/// snapshot's order.
struct Selected<'a> {
    tabs: Vec<&'a TabSnapshot>,
    characters: Vec<&'a CharacterSnapshot>,
    tab_ids: HashSet<&'a str>,
    character_ids: HashSet<&'a str>,
}

impl Selected<'_> {
    fn holds_tab(&self, tab: &TabSnapshot) -> bool {
        self.tab_ids.contains(tab.id.as_str())
    }

    fn holds_character(&self, character: &CharacterSnapshot) -> bool {
        self.character_ids.contains(character.id.as_str())
    }
}

/// A selected thing a head is said over.
#[derive(Clone, Copy)]
enum Thing<'a> {
    Tab(&'a TabSnapshot),
    Character(&'a CharacterSnapshot),
}

/// A listing-entry flag (`deleted`, `expired`): documented as "always
/// `true` if present", read as exactly that.
fn listed_flag(c: &CharacterSnapshot, key: &str) -> bool {
    c.listed.get(key).and_then(Value::as_bool) == Some(true)
}

#[cfg(test)]
#[path = "../unit/tests/lib.rs"]
mod tests;

#[cfg(test)]
#[path = "../unit/tests/ages.rs"]
mod ages;
