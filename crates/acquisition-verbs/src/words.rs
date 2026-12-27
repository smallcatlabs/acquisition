//! Words over a verb's document that take the protocol's or the
//! planner's types, which the search crate cannot name (C1, the crate
//! edges): a league's place in a message, the tabs' first line, the sync
//! policy a line a league, and every sentence an apply says before its
//! wait, while it waits and at its end, made once here for every door that
//! says them (C46, shared semantics in Rust; C53, text is a function of the JSON; C232, a click in the window
//! is a command typed at the terminal, its words included).
//!
//! A command a sentence names is an argument its caller spells (C143, a
//! shared text names no frontend's flag): given, the sentence names it as
//! the terminal does; with none, the clause that names it is left out and
//! the rest of the sentence stands.

use std::collections::{BTreeMap, BTreeSet};

use acquisition_plan::place::Place;
use acquisition_plan::{
    CharacterSkipReason, Chosen, PagesLeftOut, RefreshAction, RefreshPlan, RefreshRequest,
    Selection, SkipReason, SyncPolicy,
};
use acquisition_protocol::job::{Children, FailureKind, JobInfo, JobState, JobTimes, Outcome};
use acquisition_protocol::realm::Realm;
use acquisition_protocol::status::{Closure, ClosureKind};
use acquisition_search::words::plural;
use acquisition_store::age::{Age, window};
use acquisition_store::bound::bounded;
use acquisition_store::{Store, TabRow};

use crate::jobs::{ChildTally, JobResult, Progress, said};
use crate::refresh::{Apply, PlanSpans, StoreChanges, Submitted, spent_phrase};

/// `xbox/` before a league in a message; nothing for pc, as on the wire.
pub fn realm_prefix(realm: Realm) -> String {
    match realm.segment() {
        Some(seg) => format!("{seg}/"),
        None => String::new(),
    }
}

/// `tabs`' first line: the league's counts, the answer first (C53). Its
/// items are the tabs' alone and it says so, with `characters` the
/// command that counts the rest where the surface prints one: a league's
/// count elsewhere holds its characters' items too (C146, a count says
/// what it counts).
pub fn tabs_head(
    counts: &acquisition_search::tabs::TabCounts,
    realm: Realm,
    league: &str,
    characters: Option<&str>,
) -> String {
    let mut parts = vec![format!("{} fetched", counts.fetched)];
    if counts.never_fetched > 0 {
        parts.push(format!("{} never fetched", counts.never_fetched));
    }
    if counts.folders > 0 {
        let folders = plural(counts.folders, "folder", "folders");
        parts.push(format!("{folders} (never fetched)"));
    }
    format!(
        "{} tabs in {}{league}: {}; {} items in tabs (characters apart{})",
        counts.tabs,
        realm_prefix(realm),
        parts.join(", "),
        counts.items,
        characters
            .map(|line| format!(": `{line}`"))
            .unwrap_or_default()
    )
}

/// The line a failed apply ends with where the daemon reports its log:
/// `log`, the path the running daemon opened, as it reports it (C83).
pub fn daemon_log_line(log: &str) -> String {
    format!("daemon log: {log}")
}

// ---- a plan's words ---------------------------------------------------------

/// `1 request`, `3 requests`.
pub fn requests(n: u64) -> String {
    format!("{n} request{}", if n == 1 { "" } else { "s" })
}

/// A saturated age from the planner, human-shaped: "45s", "12m", "3h",
/// "9d" — the store's one vocabulary (C53), its bare span.
pub fn dur(seconds: i64) -> String {
    acquisition_store::age::span(seconds)
}

/// The sync policy as a player reads it, the one maker of its words
/// (C46): a line for each league it names, in realm and league order —
/// which stash tabs, which characters, and the age past which a refresh
/// fetches them again. A facet the entry leaves out is said, since it is
/// what the policy never fetches. `facts` names the listed tabs and
/// characters, and counts the tabs one covers with itself (C37); one they
/// do not hold, or cannot be read for, is said as its id and `unknown`, a
/// plan's word for it ([`render_skips`]). Ten leagues a realm and ten
/// names a list, the rest counted; every one under `expand` (C53).
pub fn policy_said(policy: &SyncPolicy, facts: Option<&Store>, expand: bool) -> Vec<String> {
    let mut lines = Vec::new();
    for (realm, covered) in &policy.realms {
        let (leagues, left_out) = bounded(covered.leagues.iter().collect(), None, expand);
        for (league, entry) in leagues {
            let tabs = selection_said(&entry.tabs, "stash tab", expand, || {
                let (listed, rows) = (entry.tabs.as_ref()?, facts?);
                let rows = rows.tabs(realm.as_str(), league).ok()?;
                let named = rows.iter().filter(|t| listed.covers_id(&t.id));
                Some(named.map(|t| (t.id.clone(), tab_said(t, &rows))).collect())
            });
            let characters = selection_said(&entry.characters, "character", expand, || {
                let rows = facts?.characters(Some(realm.as_str()), None).ok()?;
                // one the listing gave no league is known in each, as to a plan
                let here = rows
                    .into_iter()
                    .filter(|c| c.league.as_ref().is_none_or(|l| l == league));
                Some(
                    here.map(|c| (c.id.clone(), name_or_id(c.name, c.id)))
                        .collect(),
                )
            });
            lines.push(format!(
                "{}: {tabs} and {characters}, when older than {}",
                Place::at(*realm, Some(league)).said(),
                window(entry.max_age_seconds)
            ));
        }
        if left_out > 0 {
            lines.push(format!(
                "{}: {}",
                Place::at(*realm, None).said(),
                plural(left_out, "more league", "more leagues")
            ));
        }
    }
    if lines.is_empty() {
        lines.push("no league named: nothing is kept fresh".to_string());
    }
    lines
}

/// One facet of a league's entry: `every stash tab`, `no characters`, or
/// `2 stash tabs listed (Currency, Maps)`: the ids the entry lists, each
/// once, as `held` says it, and as `nope (unknown)` where it holds none —
/// a name typed where an id belongs must not read as a tab or a character
/// found.
fn selection_said(
    selection: &Option<Selection>,
    noun: &str,
    expand: bool,
    held: impl FnOnce() -> Option<BTreeMap<String, String>>,
) -> String {
    let ids = match selection {
        None => return format!("no {noun}s"),
        Some(Selection::All) => return format!("every {noun}"),
        Some(Selection::Ids(ids)) => ids,
    };
    let held = held().unwrap_or_default();
    let mut seen = BTreeSet::new();
    let ids: Vec<&String> = ids.iter().filter(|id| seen.insert(*id)).collect();
    let count = plural(ids.len(), noun, &format!("{noun}s"));
    let (listed, left_out) = bounded(ids, None, expand);
    let mut listed: Vec<String> = listed
        .into_iter()
        .map(|id| match held.get(id) {
            Some(said) => said.clone(),
            None => format!("{id} (unknown)"),
        })
        .collect();
    if left_out > 0 {
        listed.push(format!("and {left_out} more"));
    }
    format!("{count} listed ({})", listed.join(", "))
}

/// A listed tab by its name, and `Sales (and the 12 tabs in it)` where
/// listing it covers others of `rows`, its league's tabs, by the
/// planner's own rule ([`Selection::covers_tab`]).
fn tab_said(tab: &TabRow, rows: &[TabRow]) -> String {
    let alone = Selection::Ids(vec![tab.id.clone()]);
    let within = rows
        .iter()
        .filter(|t| t.id != tab.id && alone.covers_tab(&t.id, t.parent.as_deref()))
        .count();
    let name = name_or_id(tab.name.clone(), tab.id.clone());
    match within {
        0 => name,
        n => format!("{name} (and the {} in it)", plural(n, "tab", "tabs")),
    }
}

fn name_or_id(name: String, id: String) -> String {
    if name.is_empty() { id } else { name }
}

/// The plan's facts line: how old each listing it reads was when it was
/// planned, and the plan's own age at `now`, the answer's time (C53, one
/// clock per age, named where it is not the answer's).
pub fn facts_line(plan: &RefreshPlan, now: i64) -> String {
    // what a request asks for is what its facts are of, however little of
    // it the store holds
    let request = plan.basis.request.as_ref();
    let has_tabs = request.is_some_and(|r| r.tabs().is_some())
        || plan.actions.iter().any(|a| {
            matches!(
                a,
                RefreshAction::ListStashes { .. }
                    | RefreshAction::FetchTab { .. }
                    | RefreshAction::FetchSubstash { .. }
            )
        })
        || !plan.skipped_tabs.is_empty()
        || !plan.unknown_tabs.is_empty();
    let has_characters = request.is_some_and(|r| r.characters().is_some())
        || plan.actions.iter().any(|a| {
            matches!(
                a,
                RefreshAction::ListCharacters { .. } | RefreshAction::FetchCharacter { .. }
            )
        })
        || !plan.skipped_characters.is_empty()
        || !plan.unknown_characters.is_empty();
    let spans = PlanSpans::of(plan, now);
    let parts: Vec<String> = [
        (has_tabs, "stash", spans.stash_listing),
        (has_characters, "characters", spans.character_listing),
    ]
    .into_iter()
    .filter(|(has, ..)| *has)
    .map(|(_, what, age)| format!("{what} {}", basis_age(age)))
    .collect();
    let facts = match parts.is_empty() {
        true => "no covered facts".into(),
        false => parts.join("; "),
    };
    format!(
        "facts: {facts}; plan made {}\n",
        acquisition_store::age::span_ago(spans.plan)
    )
}

fn basis_age(age: Option<i64>) -> String {
    age.map_or_else(
        || "never listed".into(),
        |age| format!("listed {} before the plan", dur(age)),
    )
}

/// The skip and unknown-id lines, one per facet — counts by reason; the
/// per-entity detail is in the envelope. `reasons`, where given, is the
/// caller's way to the envelope's per-entity reasons, which the audit
/// view's lines name.
pub fn render_skips(plan: &RefreshPlan, audit: bool, reasons: Option<&str>) -> String {
    let named_by = match plan.basis.request {
        Some(_) => ("selected", "the request"),
        None => ("covered", "policy"),
    };
    let tabs = skip_lines(
        named_by,
        "tab",
        plan.skipped_tabs.len(),
        &tab_reasons(plan),
        &plan.unknown_tabs,
        audit,
        reasons,
    );
    let characters = skip_lines(
        named_by,
        "character",
        plan.skipped_characters.len(),
        &character_reasons(plan),
        &plan.unknown_characters,
        audit,
        reasons,
    );
    tabs + &characters
}

/// One facet's lines: what it skipped, one line of counts by reason (a
/// real account skips hundreds of fresh entries), and the ids the facts
/// lack; `chosen` what its things are to the plan, and `by` what named
/// them.
fn skip_lines(
    (chosen, by): (&str, &str),
    noun: &str,
    skipped: usize,
    counted: &str,
    unknown: &[String],
    audit: bool,
    reasons: Option<&str>,
) -> String {
    let mut out = String::new();
    if skipped > 0 {
        let what = match audit {
            true => format!("{skipped} {chosen} {noun}(s)"),
            false => plural(skipped, noun, &format!("{noun}s")),
        };
        let detail = match reasons.filter(|_| audit) {
            Some(reasons) => format!(" (per-{noun} reasons in {reasons})"),
            None => String::new(),
        };
        out.push_str(&format!("skipped {what}: {counted}{detail}\n"));
    }
    if !unknown.is_empty() {
        let what = match audit {
            true => format!(
                "{by} names {} {noun} id(s) the facts lack (reported, never fetched)",
                unknown.len()
            ),
            false => format!("unknown {noun}s (not fetched)"),
        };
        out.push_str(&format!("{what}: {}\n", unknown.join(", ")));
    }
    out
}

fn tab_reasons(plan: &RefreshPlan) -> String {
    let (mut fresh, mut folders, mut awaiting, mut orphaned, mut empty) = (0, 0, 0, 0, 0);
    let mut fetched = 0;
    for tab in &plan.skipped_tabs {
        match tab.reason {
            SkipReason::Fresh { .. } => fresh += 1,
            SkipReason::Fetched { .. } => fetched += 1,
            SkipReason::Folder => folders += 1,
            SkipReason::AwaitingListing => awaiting += 1,
            SkipReason::OrphanedParent { .. } => orphaned += 1,
            SkipReason::EmptyStub => empty += 1,
        }
    }
    let containers = match folders {
        1 => "1 folder — container only".to_string(),
        n => format!("{n} folders — containers only"),
    };
    nonzero([
        (fresh, format!("{fresh} fresh")),
        (fetched, format!("{fetched} already fetched")),
        (folders, containers),
        (awaiting, format!("{awaiting} awaiting the listing")),
        (orphaned, format!("{orphaned} with an off-record parent")),
        (
            empty,
            format!("{empty} empty substash stub(s) — nothing to fetch"),
        ),
    ])
}

fn character_reasons(plan: &RefreshPlan) -> String {
    let (mut fresh, mut awaiting, mut no_league, mut deleted, mut expired) = (0, 0, 0, 0, 0);
    let mut fetched = 0;
    for c in &plan.skipped_characters {
        match c.reason {
            CharacterSkipReason::Fresh { .. } => fresh += 1,
            CharacterSkipReason::Fetched { .. } => fetched += 1,
            CharacterSkipReason::AwaitingListing => awaiting += 1,
            CharacterSkipReason::NoLeague => no_league += 1,
            CharacterSkipReason::Deleted => deleted += 1,
            CharacterSkipReason::Expired => expired += 1,
        }
    }
    nonzero([
        (fresh, format!("{fresh} fresh")),
        (fetched, format!("{fetched} already fetched")),
        (awaiting, format!("{awaiting} awaiting the listing")),
        (
            no_league,
            format!("{no_league} with no league — outside every league's coverage"),
        ),
        (
            deleted,
            format!("{deleted} listed as deleted — never fetched"),
        ),
        (
            expired,
            format!("{expired} listed as expired — never fetched"),
        ),
    ])
}

/// A refresh request in words (C240): what it selects of each facet, the
/// pages it asks for, and its age. `never-fetched tabs, not MapStash or
/// UniqueStash`, `2 tabs named by id, with their pages`.
pub fn request_said(request: &RefreshRequest) -> String {
    use acquisition_search::chosen::{characters_said, tabs_said};
    let age = request.age();
    // ids are named whatever their age, so the age stands beside them
    let named = |ids: &[String], one: &str, many: &str| {
        let count = plural(ids.len(), one, many);
        match age {
            None => format!("{count} named by id"),
            Some(Age::OlderThan(seconds)) => format!(
                "{count} named by id, where fetched longer ago than {}, or never",
                window(seconds)
            ),
            Some(Age::NeverFetched) => format!("{count} named by id, where never fetched"),
        }
    };
    let every = |said: String, noun: &str| match said == noun {
        true => format!("every {}", noun.trim_end_matches('s')),
        false => said,
    };
    let tabs = request.tabs().map(|chosen| {
        let said = match chosen {
            Chosen::Ids(ids) => named(ids, "tab", "tabs"),
            Chosen::Filter(filter) => every(tabs_said(filter, age), "tabs"),
        };
        match request.pages() {
            true => format!("{said}, with their pages"),
            false => said,
        }
    });
    let characters = request.characters().map(|chosen| match chosen {
        Chosen::Ids(ids) => named(ids, "character", "characters"),
        Chosen::Filter(filter) => every(characters_said(filter, age), "characters"),
    });
    let facets: Vec<String> = tabs.into_iter().chain(characters).collect();
    facets.join("; ")
}

/// What a request's plan says of its whole selection, whatever its age
/// then fetches of it: how many it selects, how many were never fetched,
/// and how long before the plan the oldest and the newest of the rest were
/// (C53, the plan's one clock for its facts; the epochs and these ages
/// stand in its document). None for a plan of a policy or a selection.
pub fn head_said(plan: &RefreshPlan) -> Option<String> {
    let head = plan.head.as_ref()?;
    let spans = PlanSpans::of(plan, plan.generated_at);
    let never = match head.never_fetched {
        0 => String::new(),
        n => format!(", {n} never fetched"),
    };
    let fetched = match (spans.oldest_fetch, spans.newest_fetch) {
        (Some(oldest), Some(newest)) if oldest == newest => {
            format!(", fetched {} before the plan", dur(oldest))
        }
        (Some(oldest), Some(newest)) => format!(
            ", the oldest fetch {} before the plan and the newest {}",
            dur(oldest),
            dur(newest)
        ),
        _ => String::new(),
    };
    Some(format!("selected: {}{never}{fetched}", head.selected))
}

/// The pages of map and unique tabs a request's plan leaves out, since it
/// asked for none: a line for them all with the items GGG counts in them,
/// then one a tab, the most items first, ten and the rest counted, every
/// one under `expand` (C53). `pages`, where given, is the surface's own
/// word that fetches them (C143). Empty where none is left out.
pub fn pages_left_out_said(plan: &RefreshPlan, expand: bool, pages: Option<&str>) -> String {
    if plan.pages_left_out.is_empty() {
        return String::new();
    }
    let counted = |n: u64, items: i64| {
        let of = |n: i64, one: &str| match n {
            1 => format!("1 {one}"),
            n => format!("{n} {one}s"),
        };
        let pages = i64::try_from(n).unwrap_or(i64::MAX);
        format!("{}, {}", of(pages, "page"), of(items, "item"))
    };
    let mut tabs: Vec<&PagesLeftOut> = plan.pages_left_out.iter().collect();
    tabs.sort_by_key(|tab| std::cmp::Reverse(tab.items));
    let (all, items) = tabs.iter().fold((0u64, 0i64), |(pages, items), tab| {
        (
            pages.saturating_add(tab.pages),
            items.saturating_add(tab.items),
        )
    });
    let fetches = pages
        .map(|word| format!("; `{word}` fetches them"))
        .unwrap_or_default();
    let mut out = format!(
        "pages left out: {} by GGG's count, of {}{fetches}\n",
        counted(all, items),
        plural(tabs.len(), "tab", "tabs")
    );
    let (listed, more) = bounded(tabs, None, expand);
    for tab in listed {
        out.push_str(&format!(
            "  {}: {}\n",
            name_or_id(tab.name.clone(), tab.parent.clone()),
            counted(tab.pages, tab.items)
        ));
    }
    if more > 0 {
        out.push_str(&format!(
            "  and {}\n",
            plural(more, "more tab", "more tabs")
        ));
    }
    out
}

/// What a request's command says is left at its end: `left` requests its
/// budget left out, and `command`, the same command again, where the
/// surface prints it. `spent` is the budget where all of it was sent; a
/// command that sent less, because what it planned was fetched already or
/// is held by another job, says no budget is spent. None where nothing is
/// left.
pub fn request_left_said(
    left: u64,
    spent: Option<std::num::NonZeroU64>,
    command: Option<&str>,
) -> Option<String> {
    if left == 0 {
        return None;
    }
    let budget = spent.map(|budget| requests(budget.get()));
    let left = requests(left);
    Some(match command {
        Some(command) => {
            let budget = budget.map(|budget| format!("the budget of {budget} is spent and "));
            format!(
                "next: `{command}` — {}{left} left; the same command goes on to what is left",
                budget.unwrap_or_default()
            )
        }
        None => {
            let budget = budget.map(|budget| format!(", the budget of {budget} spent"));
            format!("left: {left}{}", budget.unwrap_or_default())
        }
    })
}

/// The words of each count that is not zero, in order.
fn nonzero<const N: usize>(counts: [(usize, String); N]) -> String {
    let said: Vec<String> = counts
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(_, words)| words)
        .collect();
    said.join(", ")
}

// ---- before the wait --------------------------------------------------------

/// Why `applied`, an apply of `plan`, submitted nothing: a spent plan's
/// note, `hint` after it (the caller's way to wait for the job it names),
/// then what is left as [`remaining_said`] says it with `command`; an
/// empty plan's words. None for one that submitted.
pub fn unsubmitted_said(
    applied: &Apply,
    plan: &RefreshPlan,
    now: i64,
    hint: &str,
    command: Option<&str>,
) -> Option<String> {
    let said = match applied {
        Apply::Submitted(_) => return None,
        Apply::Nothing { .. } => render_nothing_to_do(plan, now, true),
        Apply::Spent {
            note,
            remaining_requests,
            ..
        } => {
            let left = remaining_said(*remaining_requests, plan, command);
            let left = left.map(|left| format!("\n{left}")).unwrap_or_default();
            format!("{note}{hint}{left}")
        }
    };
    Some(said.trim_end().to_string())
}

/// What a plan with no actions says, the facts line under its first
/// line where `facts` (every path but the audit view, whose header says
/// its basis).
pub fn render_nothing_to_do(plan: &RefreshPlan, now: i64, facts: bool) -> String {
    let said = nothing_to_do(plan, now);
    match said.split_once('\n') {
        Some((first, rest)) if facts => format!("{first}\n{}{rest}", facts_line(plan, now)),
        _ => said,
    }
}

/// What a request's plan with no actions says in place of the policy's
/// sentence: why, in the request's terms, and the skips where a count of
/// one reason does not say it all.
fn nothing_requested(plan: &RefreshPlan, age: i64, request: &RefreshRequest) -> (String, bool) {
    let selected = plan.head.as_ref().map_or(0, |head| head.selected);
    let skipped = plan.skipped_tabs.len() + plan.skipped_characters.len();
    let unknown = plan.unknown_tabs.len() + plan.unknown_characters.len();
    let what = match (request.tabs(), request.characters()) {
        (Some(_), None) => ("tab", "tabs"),
        (None, Some(_)) => ("character", "characters"),
        _ => ("tab or character", "tabs and characters"),
    };
    let taken = |tab: fn(&SkipReason) -> bool, character: fn(&CharacterSkipReason) -> bool| {
        let tabs = plan.skipped_tabs.iter().filter(|t| tab(&t.reason));
        let characters = plan.skipped_characters.iter();
        tabs.count() + characters.filter(|c| character(&c.reason)).count()
    };
    let fresh = taken(
        |t| matches!(t, SkipReason::Fresh { .. }),
        |c| matches!(c, CharacterSkipReason::Fresh { .. }),
    );
    let fetched = taken(
        |t| matches!(t, SkipReason::Fetched { .. }),
        |c| matches!(c, CharacterSkipReason::Fetched { .. }),
    );
    let whole = |n: usize| n > 0 && n == skipped && unknown == 0;
    let every = |n: usize| match n {
        1 => format!("the one {} the request selects is", what.0),
        n => format!("all {n} {} the request selects are", what.1),
    };
    let (said, skips) = if whole(fresh) {
        let under = window(plan.max_age_seconds);
        (format!("{} fresh (under {under})", every(fresh)), false)
    } else if whole(fetched) {
        (format!("{} fetched already", every(fetched)), false)
    } else if selected == 0 && skipped + unknown == 0 {
        (format!("the request selects no {}", what.0), false)
    } else {
        let said = "nothing the request selects needs a fetch".to_string();
        (said, true)
    };
    let said = match age >= 90 {
        true => format!("this {}-old plan found that {said}", dur(age)),
        false => said,
    };
    (said, skips)
}

/// The no-op apply's text: what is fresh and for how long, then the claim.
fn nothing_to_do(plan: &RefreshPlan, now: i64) -> String {
    // the league the claim is about, as every line about its work names it
    let head = format!(
        "nothing to do in {}{}",
        realm_prefix(plan.realm),
        plan.league
    );
    if let Some(request) = &plan.basis.request {
        let age = PlanSpans::of(plan, now).plan;
        let (said, skips) = nothing_requested(plan, age, request);
        let skips = match skips {
            true => render_skips(plan, false, None),
            false => String::new(),
        };
        return format!("{head}: {said}\n{skips}");
    }
    let fresh_tabs = plan
        .skipped_tabs
        .iter()
        .filter(|t| matches!(t.reason, SkipReason::Fresh { .. }))
        .count();
    let fresh_characters = plan
        .skipped_characters
        .iter()
        .filter(|c| matches!(c.reason, CharacterSkipReason::Fresh { .. }))
        .count();
    let mut fresh = Vec::new();
    if fresh_tabs > 0 {
        fresh.push(plural(fresh_tabs, "tab", "tabs"));
    }
    if fresh_characters > 0 {
        fresh.push(plural(fresh_characters, "character", "characters"));
    }
    let only_fresh = fresh_tabs == plan.skipped_tabs.len()
        && fresh_characters == plan.skipped_characters.len()
        && plan.unknown_tabs.is_empty()
        && plan.unknown_characters.is_empty();
    let only_fresh = only_fresh && !fresh.is_empty();
    let covered = !plan.skipped_tabs.is_empty() || !plan.skipped_characters.is_empty();
    let age = PlanSpans::of(plan, now).plan;
    let old = (age >= 90).then(|| format!("this {}-old plan", dur(age)));
    let under = format!("(under {})", window(plan.max_age_seconds));
    let said = match (old, covered) {
        (Some(plan), _) if only_fresh => {
            format!("{plan} found {} fresh {under}", fresh.join(" and "))
        }
        (None, _) if only_fresh => {
            let are = match fresh_tabs + fresh_characters {
                1 => "is",
                _ => "are",
            };
            format!("{} {are} fresh {under}", fresh.join(" and "))
        }
        (Some(plan), true) if fresh.is_empty() => {
            format!("{plan} found covered entries that did not need fetching")
        }
        (Some(plan), true) => {
            format!("{plan} found covered entries fresh {under} or not needing a fetch")
        }
        (Some(plan), false) => format!("{plan} authorizes no requests"),
        (None, true) if fresh.is_empty() => "covered entries do not need fetching".to_string(),
        (None, true) => format!("covered entries are fresh {under} or do not need fetching"),
        (None, false) => "no requests authorized".to_string(),
    };
    let skips = match only_fresh {
        true => String::new(),
        false => render_skips(plan, false, None),
    };
    format!("{head}: {said}\n{skips}")
}

/// The line an apply the daemon admitted says before its wait: what it
/// sends, what the plan's budget left out (C42, said before the job's id,
/// so no count stands beside an id), the job, and what of `plan` was
/// already spent (C111) at `now`, `wait` after it: the caller's own way
/// to wait for the job holding a spent request, empty where it has none.
pub fn applying_line(submitted: &Submitted, plan: &RefreshPlan, now: i64, wait: &str) -> String {
    let id = submitted.job_id;
    let sending = requests(submitted.requests as u64);
    let left = match submitted.left_out {
        Some(n) if n > 0 => format!(" ({n} more left out by the budget)"),
        _ => String::new(),
    };
    if submitted.spent.is_empty() {
        format!("applying {sending}{left} as job {id}")
    } else {
        format!(
            "applying {sending}{left} as job {id} ({} of the plan's {} already spent: {}{wait})",
            submitted.spent.len(),
            plan.actions.len(),
            spent_phrase(&submitted.spent, now),
        )
    }
}

/// The line of a refresh found on the daemon's list, in place of its
/// submitter's [`applying_line`]: the job, how many requests it holds, the
/// leagues they are of, and who submitted it, as the job list names them.
/// It says nothing of what its plan had already spent or left out, which
/// the job does not carry.
pub fn found_line(job: &JobInfo) -> String {
    let count = job.params["jobs"].as_array().map_or(0, Vec::len);
    let leagues: Vec<String> = leagues_of(job)
        .iter()
        .map(|(realm, league)| format!("{}{league}", realm_prefix(*realm)))
        .collect();
    let of = match leagues.is_empty() {
        true => String::new(),
        false => format!(" in {}", leagues.join(", ")),
    };
    format!(
        "job {}: {}{of}, submitted by {}",
        job.id,
        requests(count as u64),
        job.submitted_by
    )
}

/// The leagues an `apply` job's requests name, each once, in their order.
/// A character's fetch names none.
pub(crate) fn leagues_of(job: &JobInfo) -> Vec<(Realm, String)> {
    let mut leagues = Vec::new();
    for request in job.params["jobs"].as_array().into_iter().flatten() {
        let params = &request["params"];
        let realm = match params["realm"].as_str() {
            Some(realm) => Realm::parse(realm),
            None => Some(Realm::Pc),
        };
        if let (Some(realm), Some(league)) = (realm, params["league"].as_str()) {
            let named = (realm, league.to_string());
            if !leagues.contains(&named) {
                leagues.push(named);
            }
        }
    }
    leagues
}

// ---- while it waits ---------------------------------------------------------

/// C216: one closure in words, at the answer's `now`: what it is over
/// (every route, or its routes), what made it, since when and for how
/// long, and its trial: out now, due with the next send, or when. The one
/// renderer `daemon status` and a progress line share.
pub fn closure_words(closure: &Closure, now: i64) -> String {
    use acquisition_store::age::{ago, span};
    let scope = if closure.routes.is_empty() {
        "every route".to_string()
    } else {
        closure.routes.join(", ")
    };
    let cause = match closure.kind {
        ClosureKind::Block => "a block: Cloudflare answered in GGG's place",
        ClosureKind::Limited => "a limit: GGG answered 429 or reported a restriction",
        ClosureKind::Run => {
            "a run: five sends on it in a row failed, answered as failed or not at all"
        }
    };
    let trial = if closure.trial_out {
        "its trial is out: one send is on the wire, and its answer ends the closure or closes it again".to_string()
    } else if closure.until > now {
        format!(
            "until ~{} from now, when one send goes as its trial",
            span(closure.until - now)
        )
    } else {
        "ended: the next send on it is its trial".to_string()
    };
    format!(
        "{scope} — {cause}; closed {} for {}; {trial}",
        ago(now, Some(closure.since)),
        span(i64::try_from(closure.secs).unwrap_or(i64::MAX)),
    )
}

/// One line of progress at `now`: a parent reports its children (`30/112
/// done, 82 waiting, next in ~343s (stash waits)`), any other job its
/// own state and ETA; then each closure that can hold it; and a terminal
/// reading ends with the job's times (C165, a job's end says its times).
pub fn progress_line(p: &Progress, now: i64) -> String {
    let job = &p.job;
    // the account, so a caller with several sees which was read (C51)
    let id = match &job.account {
        Some(account) => format!("{} ({account})", job.id),
        None => job.id.to_string(),
    };
    let line = match &p.children {
        Some(t) => children_line(&id, t),
        None => job_line(&id, job),
    };
    let line = p.closures.iter().fold(line, |line, closure| {
        format!("{line}; closed: {}", closure_words(closure, now))
    });
    if job.state.is_terminal()
        && let Some(words) = times_said(&said(job.times.clone(), now))
    {
        return format!("{line}; {words}");
    }
    line
}

/// A job's own line, its state and ETA.
fn job_line(id: &str, job: &JobInfo) -> String {
    match (job.state, job.eta_seconds) {
        (JobState::Waiting, Some(eta)) if eta > 0 && job.retries > 0 => {
            format!("job {id}: got a 429, retry {} in ~{eta}s...", job.retries)
        }
        (JobState::Waiting, Some(eta)) if eta > 0 => {
            format!("job {id}: rate limited, starting in ~{eta}s...")
        }
        (state, _) => format!("job {id}: {state}"),
    }
}

/// A parent's line, `id` its words for the job: its children counted, and
/// the kind of the next to start, which waits on GGG's pace or a closure
/// (C216). A progress line and `acq status` print it.
pub fn children_line(id: &str, t: &ChildTally) -> String {
    let mut line = format!("job {id}: {}/{} done", t.done, t.total);
    for (n, what) in [
        (t.failed, "failed"),
        (t.cancelled, "cancelled"),
        (t.skipped, "skipped"),
        (t.running, "running"),
        (t.waiting, "waiting"),
    ] {
        if n > 0 {
            line.push_str(&format!(", {n} {what}"));
        }
    }
    if let Some(next) = &t.next {
        line.push_str(&format!(
            ", next in ~{}s ({} waits)",
            next.starts_in_seconds, next.kind
        ));
    }
    line
}

/// C165: a job's times in words, as its document says them (C53, text a
/// function of JSON): `submitted 3s ago, started 2s ago, finished 0s
/// ago`, each that happened; `None` where none is said.
pub fn times_said(times: &JobTimes) -> Option<String> {
    let said: Vec<String> = [
        ("submitted", &times.submitted_at_age),
        ("started", &times.started_at_age),
        ("finished", &times.finished_at_age),
    ]
    .into_iter()
    .filter_map(|(what, age)| Some(format!("{what} {}", age.as_deref()?)))
    .collect();
    (!said.is_empty()).then(|| said.join(", "))
}

// ---- at its end -------------------------------------------------------------

/// A finished job in text (C53), the one renderer every text path calls.
/// No count is composed beyond the tally's and nothing is fetched: the
/// sentence is the daemon's, the rows (failed children, C23; skipped ones
/// with their reasons, C231) the layer's. `command`, where given, is the
/// command that shows the job's whole result: a failure that kept what it
/// fetched says it shows it (C144), and a count of rows left out says it
/// lists every id.
pub fn job_report(result: &JobResult, command: Option<&str>) -> String {
    let id = result.job_id;
    let skipped = result.skipped_children.iter().map(|r| {
        (
            r.job_id,
            r.kind.as_str(),
            r.target.as_str(),
            r.reason.as_str(),
        )
    });
    match &result.outcome {
        Outcome::Success { payload } => {
            let sent = requests(payload["requests"].as_u64().unwrap_or(0));
            let done = payload["children"]["done"].as_u64().unwrap_or(0);
            let ids: Vec<u64> = payload["child_jobs"]
                .as_array()
                .map(|a| a.iter().filter_map(serde_json::Value::as_u64).collect())
                .unwrap_or_default();
            let range = match (ids.iter().min(), ids.iter().max()) {
                (Some(a), Some(b)) if a == b => format!(" (job {a})"),
                (Some(a), Some(b)) => format!(" (jobs {a}–{b})"),
                _ => String::new(),
            };
            let all = payload["children"]["skipped"].as_u64().unwrap_or(0);
            let why = match all {
                0 => String::new(),
                n => format!("; {n} skipped, which the account's stored listing does not name:"),
            };
            let mut out = format!("job {id} done: {sent}{range}, {done} done{why}\n");
            let all = usize::try_from(all).unwrap_or(usize::MAX);
            out.push_str(&child_rows(skipped, all, "skipped", command));
            out
        }
        Outcome::Failure {
            error,
            children,
            payload,
            ..
        } => {
            let mut out = format!("job {id} failed: {error}\n");
            // C144: a failure that kept what its job fetched says where.
            if payload.is_some() {
                out.push_str("  what it fetched is kept with the result");
                if let Some(command) = command {
                    out.push_str(&format!(": `{command}` shows it"));
                }
                out.push('\n');
            }
            let failed = result.failed_children.iter().map(|r| {
                (
                    r.job_id,
                    r.kind.as_str(),
                    r.target.as_str(),
                    r.error.as_str(),
                )
            });
            let all = |ids: fn(&Children) -> usize| children.as_ref().map_or(0, ids);
            out.push_str(&child_rows(
                failed,
                all(|c| c.failed_ids.len()),
                "failed",
                command,
            ));
            out.push_str(&child_rows(
                skipped,
                all(|c| c.skipped_ids.len()),
                "skipped",
                command,
            ));
            out
        }
        Outcome::Cancelled => format!("job {id} was cancelled\n"),
        Outcome::Skipped { reason } => format!("job {id} skipped: {reason}\n"),
    }
}

/// One row per child a parent's result detailed — its id, kind and
/// target, then its words — and, where the tally holds more ids (`all`)
/// than rows, the rest counted, with `command`, where given, as where
/// every id is listed.
fn child_rows<'a>(
    rows: impl Iterator<Item = (u64, &'a str, &'a str, &'a str)>,
    all: usize,
    what: &str,
    command: Option<&str>,
) -> String {
    let rows: Vec<(String, String, &str)> = rows
        .map(|(job, kind, target, words)| {
            let label = format!("{kind} {target}").trim().to_string();
            (format!("job {job}"), label, words)
        })
        .collect();
    let w1 = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    let w2 = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0);
    let mut out = String::new();
    for (job, label, words) in &rows {
        out.push_str(&format!("  {job:<w1$}  {label:<w2$}  {words}\n"));
    }
    if all > rows.len() {
        out.push_str(&format!("  and {} more {what}", all - rows.len()));
        if let Some(command) = command {
            out.push_str(&format!("; `{command}` lists every id"));
        }
        out.push('\n');
    }
    out
}

/// C165: a failed job's way on as one line of text, from its document
/// (C53): the words, and the first offer's command line, where the
/// surface that offered the result spells one ([`JobResult::offered`]);
/// the words alone for a result never offered. Nothing for a body not
/// recorded, whose line [`job_report`] prints already, or a failure with
/// no kind. The offers past the first are the caller's to count.
pub fn way_on_said(result: &JobResult) -> String {
    let Some(way) = &result.way_on else {
        return String::new();
    };
    if matches!(
        result.outcome,
        Outcome::Failure {
            kind: Some(FailureKind::NotRecorded),
            ..
        }
    ) {
        return String::new();
    }
    match result.offers.first().and_then(|o| o["request"].as_str()) {
        Some(line) => format!("  {}: `{line}`\n", way.words),
        None => format!("  {}\n", way.words),
    }
}

/// `changed: +98 items added, 3 changed at 5 locations; 112 responses
/// recorded (acq store events --account a)` — nonzero kinds only;
/// `events`, where given, the command that lists the events.
pub fn changes_line(changes: &StoreChanges, events: Option<&str>) -> String {
    let parts: Vec<String> = [
        ('+', changes.added, "added"),
        ('~', changes.changed, "changed"),
        ('>', changes.moved, "moved"),
        ('-', changes.removed, "removed"),
    ]
    .into_iter()
    .filter(|(_, n, _)| *n > 0)
    .map(|(sign, n, what)| format!("{sign}{n} {what}"))
    .collect();
    let responses = format!(
        "{} response{} recorded",
        changes.responses,
        if changes.responses == 1 { "" } else { "s" }
    );
    if parts.is_empty() {
        format!("changed: no items — {responses}, nothing added, changed, moved, or removed")
    } else {
        format!(
            "changed: {} at {} since the apply started; {responses}{}",
            parts.join(", "),
            plural(changes.locations, "location", "locations"),
            events.map(|e| format!(" ({e})")).unwrap_or_default()
        )
    }
}

/// The apply's last line (C53: the next action): what a plan compiled
/// now would still fetch, or that nothing is left; none where that is
/// not known. `remaining` is what is left in all, under no budget.
/// `command`, where given, is the command that plans the league just
/// applied, cut to the plan's budget (C42) as this one was: the line
/// names it, says how many of them it plans where it carries a budget,
/// and how to go on.
pub fn remaining_said(
    remaining: Option<u64>,
    plan: &RefreshPlan,
    command: Option<&str>,
) -> Option<String> {
    let max_requests = plan.budget.map(|b| b.max_requests);
    let n = remaining?;
    if n == 0 {
        return Some("left: nothing — every covered entry is fresh".into());
    }
    let (planned, why) = match max_requests {
        None => (
            format!("{} more are planned now", requests(n)),
            "what this apply revealed, such as a map or unique tab's substashes, what it left \
             undone, or what went stale since",
        ),
        Some(_) => (
            format!("{} more are planned now in all", requests(n)),
            "what this apply revealed, such as a map or unique tab's substashes, what its \
             budget left out, what it left undone, or what went stale since",
        ),
    };
    let Some(command) = command else {
        return Some(format!("left: {planned} ({why})"));
    };
    let plans = match max_requests {
        None => String::new(),
        Some(max) => format!(
            ", and that command plans {}",
            match max.get() {
                max if max < n => format!("the first {max} of them"),
                _ => "them all".to_string(),
            }
        ),
    };
    Some(format!(
        "next: `{command}` — {planned}{plans} ({why}); plan and apply until the plan says \
         nothing to do"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_plan::{PlanBudget, Spent, SpentBy};
    use acquisition_store::{
        AnnotationRow, ListingBasis, RefreshSnapshot, SYNC_POLICY_KEY, SYNC_POLICY_KIND,
        SYNC_POLICY_SCOPE, Selector,
    };
    use serde_json::{Value, json};

    use crate::FailedChild;
    use crate::refusal::{Surface, Way};

    /// A plan with no store behind it, compiled through the layer from
    /// the example policy: Standard's tabs and characters, under 1h.
    fn plan() -> RefreshPlan {
        let snapshot = RefreshSnapshot {
            account_uuid: "u-verbs".into(),
            account_name: Some("Alice#1234".into()),
            realm: "pc".into(),
            league: "Standard".into(),
            taken_at: 1_000,
            stash_listing: None,
            tabs: Vec::new(),
            character_listing: None,
            characters: Vec::new(),
            league_listings: Default::default(),
            policy: Some(AnnotationRow {
                scope: SYNC_POLICY_SCOPE.into(),
                key: SYNC_POLICY_KEY.into(),
                kind: SYNC_POLICY_KIND.into(),
                value: serde_json::from_str(crate::frontend::POLICY_EXAMPLE).unwrap(),
                revision: 1,
                created_at: 1_000,
                created_at_age: None,
                updated_at: 1_000,
                updated_at_age: None,
                written_via: "test".into(),
                actor: None,
            }),
            response_watermark: 0,
            fetches: Default::default(),
        };
        crate::refresh::compile(
            "mock",
            &snapshot,
            "Alice#1234",
            &Selector::typed("Alice#1234"),
            2_000,
            None,
        )
        .unwrap()
    }

    fn job(state: JobState) -> JobInfo {
        JobInfo {
            id: 7,
            kind: "stash".into(),
            state,
            priority: 0,
            submitted_by: "t".into(),
            eta_seconds: Some(40),
            parent: None,
            retries: 0,
            account: Some("A#1".into()),
            params: json!({}),
            times: JobTimes {
                submitted_at: Some(1_000),
                started_at: Some(1_002),
                finished_at: Some(1_010),
                ..JobTimes::default()
            },
        }
    }

    /// C216: a progress line carries each closure that can hold its job
    /// in the status's words ([`closure_words`], which the status's
    /// golden holds), after what it said before.
    #[test]
    fn c216_the_progress_line_says_a_closure() {
        let closure = Closure {
            kind: ClosureKind::Run,
            routes: vec!["stash@A#1".into()],
            since: 0,
            secs: 60,
            until: 0,
            trial_out: false,
        };
        let line = progress_line(
            &Progress {
                job: job(JobState::Waiting),
                children: None,
                closures: vec![closure.clone()],
            },
            1_020,
        );
        let words = closure_words(&closure, 1_020);
        assert_eq!(
            line,
            format!("job 7 (A#1): rate limited, starting in ~40s...; closed: {words}")
        );
    }

    /// C165 (a job's end says its times): the line of a terminal reading
    /// ends with the job's times, said at the reading's `now`; a reading
    /// of a job still running says none.
    #[test]
    fn c165_a_terminal_readings_progress_line_ends_with_its_times() {
        let reading = |state| Progress {
            job: job(state),
            children: None,
            closures: Vec::new(),
        };
        assert_eq!(
            progress_line(&reading(JobState::Done), 1_020),
            "job 7 (A#1): done; submitted 20s ago, started 18s ago, finished 10s ago"
        );
        assert_eq!(
            progress_line(&reading(JobState::Running), 1_020),
            "job 7 (A#1): running"
        );
    }

    /// A parent's result as the layer gives it: the daemon's sentence,
    /// a tally of `ids` failed, and one detailed child.
    fn parent_failed(error: &str, ids: Vec<u64>) -> JobResult {
        JobResult {
            job_id: 4,
            account: None,
            outcome: Outcome::Failure {
                error: error.into(),
                kind: None,
                children: Some(Children {
                    done: 2,
                    failed: ids.len() as u64,
                    cancelled: 0,
                    failed_ids: ids,
                    ..Default::default()
                }),
                payload: None,
            },
            times: Default::default(),
            failed_children: vec![FailedChild {
                job_id: 7,
                kind: "stash".into(),
                target: "Standard/t9".into(),
                error: "GET /stash/Standard/t9 returned 404".into(),
            }],
            skipped_children: Vec::new(),
            offers: Vec::new(),
            next: None,
            way_on: None,
            kind: None,
        }
    }

    fn text_of(r: &JobResult) -> String {
        job_report(r, Some("acq result 4 --json"))
    }

    /// A restart's deferred failure (the sentence the daemon installs mid
    /// fan-out) with a failed child keeps its warning and its remedy, and
    /// the child's row follows it.
    #[test]
    fn a_deferred_parent_failure_keeps_its_words_beside_a_failed_childs_row() {
        let error = "interrupted by a daemon restart mid fan-out: the children submitted \
                     before the restart ran (their responses are in the store), but the full \
                     child set is unknown — resubmit to complete it";
        let text = text_of(&parent_failed(error, vec![7]));
        assert!(
            text.starts_with(&format!("job 4 failed: {error}\n")),
            "{text}"
        );
        assert!(text.contains("resubmit"), "{text}");
        assert!(
            text.contains("job 7  stash Standard/t9  GET /stash/Standard/t9 returned 404"),
            "{text}"
        );
    }

    /// The ordinary case: the daemon's count sentence once, then the rows;
    /// no count of the renderer's own.
    #[test]
    fn a_failed_apply_prints_the_daemons_sentence_once_and_the_rows() {
        let text = text_of(&parent_failed("1 of 3 child jobs failed, 2 done", vec![7]));
        assert_eq!(
            text,
            "job 4 failed: 1 of 3 child jobs failed, 2 done\n  \
             job 7  stash Standard/t9  GET /stash/Standard/t9 returned 404\n"
        );
        assert_eq!(text.matches("child jobs failed").count(), 1);
    }

    /// More failed ids than detailed rows: the rest are counted, and the
    /// line names where every id is listed — the JSON's tally, which a
    /// ledger read has too, never a live-only listing; with no command,
    /// the count ends the line.
    #[test]
    fn failed_children_past_the_rows_are_counted_with_where_every_id_is() {
        let result = parent_failed("3 of 5 child jobs failed, 2 done", vec![7, 8, 9]);
        let text = text_of(&result);
        assert!(
            text.ends_with("  and 2 more failed; `acq result 4 --json` lists every id\n"),
            "{text}"
        );
        let bare = job_report(&result, None);
        assert!(bare.ends_with("  and 2 more failed\n"), "{bare}");
    }

    /// C144 and C165: a failure whose body was not recorded kept what it
    /// fetched with its result. With the command that shows the result,
    /// the report names it; with none, the report still says what it
    /// fetched is kept, since the way on stays silent for this kind and
    /// the fact would otherwise be said nowhere.
    #[test]
    fn c144_a_body_not_recorded_is_said_once_with_its_command_and_with_none() {
        let mut outcome = Outcome::failure(
            FailureKind::NotRecorded,
            "the store could not record the body of GET /stash/Standard/t1",
        );
        if let Outcome::Failure { payload, .. } = &mut outcome {
            *payload = Some(json!({ "stash": { "id": "t1" } }));
        }
        let params = json!({ "league": "Standard", "id": "t1" });
        let way_on = crate::jobs::way_on(&outcome, 4, None, Some(("stash", &params)), &[]);
        assert!(way_on.is_some(), "a body not recorded has a way on");
        let result = JobResult {
            job_id: 4,
            account: None,
            outcome,
            times: Default::default(),
            failed_children: Vec::new(),
            skipped_children: Vec::new(),
            offers: Vec::new(),
            next: None,
            way_on,
            kind: None,
        };
        let head = "job 4 failed: the store could not record the body of GET /stash/Standard/t1\n";
        for result in [result.clone(), result.offered(&Results)] {
            let said = |command| job_report(&result, command) + &way_on_said(&result);
            assert_eq!(
                said(Some("acq result 4 --json")),
                format!(
                    "{head}  what it fetched is kept with the result: `acq result 4 --json` \
                     shows it\n"
                )
            );
            assert_eq!(
                said(None),
                format!("{head}  what it fetched is kept with the result\n")
            );
        }
    }

    /// The audit view's skip lines name the caller's way to the
    /// per-entity reasons, and with none, no way; the decision view's
    /// name none.
    #[test]
    fn the_audit_skip_lines_name_the_callers_way_to_the_reasons() {
        let mut plan = plan();
        plan.skipped_tabs = vec![acquisition_plan::SkippedTab {
            id: "folder".into(),
            name: "Container".into(),
            reason: SkipReason::Folder,
        }];
        plan.skipped_characters = vec![acquisition_plan::SkippedCharacter {
            id: "c1".into(),
            name: String::new(),
            reason: CharacterSkipReason::Deleted,
        }];
        assert_eq!(
            render_skips(&plan, true, Some("--json")),
            "skipped 1 covered tab(s): 1 folder — container only (per-tab reasons in --json)\n\
             skipped 1 covered character(s): 1 listed as deleted — never fetched \
             (per-character reasons in --json)\n"
        );
        assert_eq!(
            render_skips(&plan, true, None),
            "skipped 1 covered tab(s): 1 folder — container only\n\
             skipped 1 covered character(s): 1 listed as deleted — never fetched\n"
        );
        assert_eq!(
            render_skips(&plan, false, Some("--json")),
            "skipped 1 tab: 1 folder — container only\n\
             skipped 1 character: 1 listed as deleted — never fetched\n"
        );
    }

    /// A surface that spells a job's result as a request, and nothing
    /// else.
    struct Results;

    impl Surface for Results {
        fn words(&self, e: &anyhow::Error) -> String {
            e.to_string()
        }

        fn request(&self, way: &Way) -> Option<(Value, Option<&'static str>)> {
            match way {
                Way::Result { id, .. } => Some((json!(format!("result {id}")), None)),
                _ => None,
            }
        }
    }

    /// C165 and C143: a failure with several ways on, offered by a
    /// surface that spells them, says its reason and the first's command
    /// line and counts none of the rest (that count is a surface's own);
    /// never offered, it says its reason alone.
    #[test]
    fn c165_a_failures_way_on_says_its_reason_offered_or_not() {
        let child = |job_id: u64| FailedChild {
            job_id,
            kind: "stash".into(),
            target: format!("Standard/t{job_id}"),
            error: "returned 404".into(),
        };
        let failed = vec![child(7), child(8), child(9)];
        let outcome = Outcome::failure(FailureKind::Children, "3 of 5 child jobs failed, 2 done");
        let way_on = crate::jobs::way_on(&outcome, 4, None, None, &failed);
        let result = JobResult {
            job_id: 4,
            account: None,
            outcome,
            times: Default::default(),
            failed_children: failed,
            skipped_children: Vec::new(),
            offers: Vec::new(),
            next: None,
            way_on,
            kind: None,
        };
        let reason = "its children failed; each failed child's own result says why";
        assert_eq!(way_on_said(&result), format!("  {reason}\n"));
        let offered = result.offered(&Results);
        assert_eq!(offered.offers.len(), 3);
        assert_eq!(way_on_said(&offered), format!("  {reason}: `result 7`\n"));
    }

    /// C111: the line an admitted apply says before its wait, with the
    /// caller's way to wait for the job holding a spent request and with
    /// none; what the budget left out before the job's id (C42).
    #[test]
    fn the_applying_line_says_the_spent_and_the_callers_wait() {
        let plan = plan();
        let spent = Spent {
            action: plan.actions[0].clone(),
            by: SpentBy::Queued {
                job_id: 9,
                parent: None,
            },
        };
        let submitted = |spent: Vec<Spent>, left_out| Submitted {
            job_id: 12,
            account: "Alice#1234".into(),
            requests: 3,
            spent,
            skipped: crate::Skipped::of(&plan),
            left_out,
            since: Default::default(),
        };
        assert_eq!(
            applying_line(&submitted(Vec::new(), Some(4)), &plan, 2_000, ""),
            "applying 3 requests (4 more left out by the budget) as job 12"
        );
        let held = submitted(vec![spent], None);
        let total = plan.actions.len();
        assert_eq!(
            applying_line(&held, &plan, 2_000, " (`acq result 9 --wait`)"),
            format!(
                "applying 3 requests as job 12 (1 of the plan's {total} already spent: \
                 1 waiting or running in job 9 (`acq result 9 --wait`))"
            )
        );
        assert_eq!(
            applying_line(&held, &plan, 2_000, ""),
            format!(
                "applying 3 requests as job 12 (1 of the plan's {total} already spent: \
                 1 waiting or running in job 9)"
            )
        );
    }

    #[test]
    fn store_changes_render_nonzero_kinds_only() {
        let none = StoreChanges {
            responses: 3,
            ..Default::default()
        };
        assert_eq!(
            changes_line(&none, Some("acq store events --account a")),
            "changed: no items — 3 responses recorded, nothing added, changed, moved, or removed"
        );
        let some = StoreChanges {
            responses: 112,
            added: 98,
            changed: 0,
            moved: 2,
            removed: 0,
            locations: 5,
        };
        assert_eq!(
            changes_line(&some, Some("acq store events --account a")),
            "changed: +98 added, >2 moved at 5 locations since the apply started; 112 responses recorded (acq store events --account a)"
        );
        assert_eq!(
            changes_line(&some, None),
            "changed: +98 added, >2 moved at 5 locations since the apply started; 112 responses recorded"
        );
    }

    /// C53 (the next action): what is left, with the command that plans
    /// it and with none, under no budget and under one (C42); nothing
    /// left reads the same either way.
    #[test]
    fn what_is_left_is_said_with_its_command_and_with_none() {
        let mut plan = plan();
        let command = Some("acq refresh --plan --account a");
        assert_eq!(
            remaining_said(Some(0), &plan, command).as_deref(),
            Some("left: nothing — every covered entry is fresh")
        );
        assert_eq!(
            remaining_said(Some(0), &plan, None).as_deref(),
            Some("left: nothing — every covered entry is fresh")
        );
        assert_eq!(remaining_said(None, &plan, command), None);
        assert_eq!(
            remaining_said(Some(3), &plan, command).as_deref(),
            Some(
                "next: `acq refresh --plan --account a` — 3 requests more are planned now (what \
                 this apply revealed, such as a map or unique tab's substashes, what it left \
                 undone, or what went stale since); plan and apply until the plan says nothing \
                 to do"
            )
        );
        assert_eq!(
            remaining_said(Some(3), &plan, None).as_deref(),
            Some(
                "left: 3 requests more are planned now (what this apply revealed, such as a map \
                 or unique tab's substashes, what it left undone, or what went stale since)"
            )
        );
        plan.budget = Some(PlanBudget {
            max_requests: std::num::NonZeroU64::new(2).unwrap(),
            left_out: 0,
        });
        assert_eq!(
            remaining_said(Some(3), &plan, command).as_deref(),
            Some(
                "next: `acq refresh --plan --account a` — 3 requests more are planned now in all, \
                 and that command plans the first 2 of them (what this apply revealed, such as a \
                 map or unique tab's substashes, what its budget left out, what it left undone, \
                 or what went stale since); plan and apply until the plan says nothing to do"
            )
        );
        assert_eq!(
            remaining_said(Some(3), &plan, None).as_deref(),
            Some(
                "left: 3 requests more are planned now in all (what this apply revealed, such as \
                 a map or unique tab's substashes, what its budget left out, what it left undone, \
                 or what went stale since)"
            )
        );
    }

    /// The facts line names each listing's age, so two
    /// listings in one second and two a second apart read one shape; a
    /// fold on equal ages made the line hang on the clock.
    #[test]
    fn the_facts_line_reads_one_shape_whether_the_listings_share_a_second() {
        let read = |stash_at: i64, characters_at: i64| {
            let mut plan = plan();
            plan.basis.stash_listing = Some(ListingBasis {
                response_id: 1,
                fetched_at: stash_at,
            });
            plan.basis.character_listing = Some(ListingBasis {
                response_id: 2,
                fetched_at: characters_at,
            });
            facts_line(&plan, plan.generated_at)
        };
        let at = plan().generated_at;
        assert_eq!(
            read(at - 5, at - 5),
            "facts: stash listed 5s before the plan; characters listed 5s before the plan; plan made 0s ago\n"
        );
        assert_eq!(
            read(at - 5, at - 6),
            "facts: stash listed 5s before the plan; characters listed 6s before the plan; plan made 0s ago\n"
        );
    }

    #[test]
    fn an_empty_plan_says_what_is_fresh() {
        let mut plan = plan();
        plan.skipped_tabs = (0..69)
            .map(|i| acquisition_plan::SkippedTab {
                id: format!("t{i}"),
                name: String::new(),
                reason: SkipReason::Fresh { age_seconds: 60 },
            })
            .collect();
        plan.skipped_characters = (0..41)
            .map(|i| acquisition_plan::SkippedCharacter {
                id: format!("c{i}"),
                name: String::new(),
                reason: CharacterSkipReason::Fresh { age_seconds: 60 },
            })
            .collect();
        plan.actions.clear();
        plan.logical_requests = 0;
        let text = render_nothing_to_do(&plan, plan.generated_at, false);
        assert_eq!(
            text,
            "nothing to do in Standard: 69 tabs and 41 characters are fresh (under 1h)\n"
        );
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at + 7_200, false),
            "nothing to do in Standard: this 2h-old plan found 69 tabs and 41 characters fresh (under 1h)\n"
        );

        plan.skipped_tabs.push(acquisition_plan::SkippedTab {
            id: "folder".into(),
            name: "Container".into(),
            reason: SkipReason::Folder,
        });
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at, false),
            concat!(
                "nothing to do in Standard: covered entries are fresh (under 1h) or do not need fetching\n",
                "skipped 70 tabs: 69 fresh, 1 folder — container only\n",
                "skipped 41 characters: 41 fresh\n",
            )
        );

        plan.skipped_tabs.retain(|tab| tab.id == "folder");
        plan.skipped_characters.clear();
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at, false),
            concat!(
                "nothing to do in Standard: covered entries do not need fetching\n",
                "skipped 1 tab: 1 folder — container only\n",
            )
        );
    }
}
