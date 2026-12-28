//! Words over a verb's document that take the protocol's or the
//! planner's types, which the search crate cannot name (C1, the crate
//! edges): a league's place in a message, the tabs' first line, and every sentence an apply says before its
//! wait, while it waits and at its end, made once here for every door that
//! says them (C46, shared semantics in Rust; C53, text is a function of the JSON; C232, a click in the window
//! is a command typed at the terminal, its words included).
//!
//! A command a sentence names is an argument its caller spells (C143, a
//! shared text names no frontend's flag): given, the sentence names it as
//! the terminal does; with none, the clause that names it is left out and
//! the rest of the sentence stands.

use acquisition_plan::{
    CharacterSkipReason, Chosen, PagesLeftOut, RefreshAction, RefreshPlan, RefreshRequest,
    SkipReason,
};
use acquisition_protocol::job::{Children, FailureKind, JobInfo, JobState, JobTimes, Outcome};
use acquisition_protocol::realm::Realm;
use acquisition_protocol::status::{Closure, ClosureKind};
use acquisition_search::words::{league_named, plural};
use acquisition_store::age::{Age, window};
use acquisition_store::bound::bounded;

use crate::jobs::{ChildTally, JobResult, Progress, said};
use crate::refresh::{
    Apply, Plain, PlanSpans, Requested, Stands, StoreChanges, Submitted, spent_phrase,
};

/// `xbox/` before a league in a message; nothing for pc, as on the wire.
pub fn realm_prefix(realm: Realm) -> String {
    match realm.segment() {
        Some(seg) => format!("{seg}/"),
        None => String::new(),
    }
}

/// What the window says of a refresh it offers before it is started:
/// `plan` its first round, `asked` the request, the league and the game
/// named, the count GGG's lists as last fetched give, and what that count
/// does not hold.
pub(crate) fn offered_said(asked: &Requested, plan: &RefreshPlan) -> String {
    let place = league_named(asked.realm.as_str(), &asked.league);
    let whole = Requested::whole(asked.realm, &asked.league, None).request;
    if asked.request.pages() && asked.request.tabs() == whole.tabs() {
        return format!(
            "The pages of the map and unique tabs in {place} that were not downloaded in the \
             last day: {}.",
            requests(plan.logical_requests)
        );
    }
    let what = match asked.request.pages() {
        true => {
            let named = plan.actions.iter().find_map(|action| match action {
                RefreshAction::FetchTab { name, id, .. } => {
                    Some(name_or_id(name.clone(), id.clone()))
                }
                _ => None,
            });
            format!("{} and its pages", named.as_deref().unwrap_or("The tab"))
        }
        false if asked.request.tabs().is_none() => "Every character".into(),
        false => "Every tab and character".into(),
    };
    let count = requests(plan.logical_requests);
    let paged = |a: &RefreshAction| matches!(a, RefreshAction::FetchSubstash { .. });
    let apart = if !plan.pages_left_out.is_empty() {
        " The pages of map and unique tabs are not among them."
    } else if asked.request.pages()
        && plan.skipped_tabs.is_empty()
        && !plan.actions.iter().any(paged)
    {
        " None of its pages is known here yet: those it has follow, and are not counted."
    } else {
        ""
    };
    format!("{what} in {place}, however recently fetched: {count}, as last listed.{apart}")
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

fn name_or_id(name: String, id: String) -> String {
    if name.is_empty() { id } else { name }
}

/// The plan's facts line: how old each listing it reads was when it was
/// planned, and the plan's own age at `now`, the answer's time (C53, one
/// clock per age, named where it is not the answer's).
pub fn facts_line(plan: &RefreshPlan, now: i64) -> String {
    // what a request asks for is what its facts are of, however little of
    // it the store holds
    let request = &plan.basis.request;
    let spans = PlanSpans::of(plan, now);
    let parts: Vec<String> = [
        (request.tabs().is_some(), "stash", spans.stash_listing),
        (
            request.characters().is_some(),
            "characters",
            spans.character_listing,
        ),
    ]
    .into_iter()
    .filter(|(has, ..)| *has)
    .map(|(_, what, age)| format!("{what} {}", basis_age(age)))
    .collect();
    format!(
        "facts: {}; plan made {}\n",
        parts.join("; "),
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
    let tabs = skip_lines(
        "tab",
        plan.skipped_tabs.len(),
        &tab_reasons(plan),
        &plan.unknown_tabs,
        audit,
        reasons,
    );
    let characters = skip_lines(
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
/// lack.
fn skip_lines(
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
            true => format!("{skipped} selected {noun}(s)"),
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
                "the request names {} {noun} id(s) the facts lack (reported, never fetched)",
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

/// What a plan says of its whole selection, whatever its age
/// then fetches of it: how many it selects, how many were never fetched,
/// and how long before the plan the oldest and the newest of the rest were
/// (C53, the plan's one clock for its facts; the epochs and these ages
/// stand in its document).
pub fn head_said(plan: &RefreshPlan) -> String {
    let head = &plan.head;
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
    format!("selected: {}{never}{fetched}", head.selected)
}

/// The pages of map and unique tabs a plan leaves out, since it
/// asked for none: a line for them all with the items GGG counts in them,
/// then one a tab, the most items first, ten and the rest counted, every
/// one under `expand` (C53). `pages`, where given, is the surface's own
/// word that fetches them (C143), under the plan's own budget where it has
/// one. Empty where none is left out.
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
        .map(|word| match plan.budget {
            Some(_) => format!("; `{word}` fetches them as far as its budget goes"),
            None => format!("; `{word}` fetches them"),
        })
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
/// note, `hint` after it (the caller's way to wait for the job it names);
/// an empty plan's words. None for one that submitted.
pub fn unsubmitted_said(
    applied: &Apply,
    plan: &RefreshPlan,
    now: i64,
    hint: &str,
) -> Option<String> {
    let said = match applied {
        Apply::Submitted(_) => return None,
        Apply::Nothing { .. } => render_nothing_to_do(plan, now, true),
        Apply::Spent { note, .. } => format!("{note}{hint}"),
    };
    Some(said.trim_end().to_string())
}

/// Seconds as a sentence says them, no finer than a person waits.
fn about(seconds: i64) -> String {
    match seconds.max(0) {
        1 => "a second".to_string(),
        s if s < 90 => format!("{s} seconds"),
        s if s < 5_400 => format!("{} minutes", s / 60),
        s => format!("{} hours", s / 3_600),
    }
}

/// Why a refresh submitted nothing, in plain words: the terminal's are
/// [`unsubmitted_said`]'s.
pub(crate) fn nothing_said(applied: &Apply, plan: &RefreshPlan, now: i64) -> String {
    if matches!(applied, Apply::Spent { .. }) {
        return "Nothing was started: another download has all of it in hand.".to_string();
    }
    let age = PlanSpans::of(plan, now).plan;
    match (freshest(plan, age), plan.max_age_seconds) {
        (Some((_, oldest)), under) => format!(
            "Nothing to download: all of it was downloaded less than {} ago, the oldest {} ago.",
            match under {
                86_400 => "a day".to_string(),
                3_600 => "an hour".to_string(),
                under => about(i64::from(under)),
            },
            about(oldest)
        ),
        (None, _) => "Nothing to download.".to_string(),
    }
}

/// Where a refresh stands, in plain words, for a person who never typed
/// it: no job, no id and no word of the plan's. `open`, whether its job is
/// still watched. None for one over before anything was counted, whose fault says it.
pub(crate) fn download_said(at: &Plain, open: bool) -> Option<String> {
    let (done, total, failed) = at
        .tally
        .as_ref()
        .map_or((0, 0, 0), |tally| (tally.done, tally.total, tally.failed));
    let of = match (total, at.before) {
        (0, _) => String::new(),
        (_, 0) => format!("{done} of {total} done"),
        (_, before) => format!("{done} of {total} more done, after the first {before}"),
    };
    // the rest of one started elsewhere is not this window's to click for
    let kept = "What arrived is kept";
    let rest = match at.again {
        None => kept.to_string(),
        Some(button) => format!("{kept}: click {button} to go on"),
    };
    let said = match &at.stands {
        Stands::Nothing(why) => why.clone(),
        Stands::Going if !open && total == 0 => return None,
        Stands::Going if !open => format!("Not finished: {of} at the last count. {kept}."),
        Stands::Going => {
            let mut said = match total {
                0 => "Downloading.".to_string(),
                _ => format!("Downloading: {of}."),
            };
            if failed > 0 {
                said.push_str(&format!(" {failed} could not be downloaded."));
            }
            if let Some(why) = waits_on(at) {
                said.push_str(&format!(" {why}"));
            }
            said
        }
        Stands::Landed { changes, left } => {
            let mut said = match total {
                0 => "Done.".to_string(),
                _ => format!("Done: {} downloaded.", at.before + done),
            };
            if let Some(changes) = changes {
                said.push_str(&format!(" {}", items_changed_said(changes)));
            }
            if *left {
                let more = at.again.map(|button| format!(": click {button} to go on"));
                said.push_str(&format!(
                    " Some is still to come{}.",
                    more.unwrap_or_default()
                ));
            }
            said
        }
        Stands::Stopped if total == 0 => {
            format!("Stopped. {rest}.")
        }
        Stands::Stopped => format!("Stopped: {of}. {rest}."),
        Stands::Failed(why) if failed > 0 => {
            format!(
                "{failed} of {total} could not be downloaded: {}. {kept}.",
                why.trim_end_matches('.')
            )
        }
        Stands::Failed(why) => format!(
            "The download failed: {}. {kept}.",
            why.trim_end_matches('.')
        ),
    };
    Some(match at.again {
        None => format!("Started outside this window. {said}"),
        Some(_) => said,
    })
}

/// What an open refresh waits on, where it waits: a closure over every
/// route, which holds it whatever it fetches, else the start its next
/// request is given, whatever holds that. A closure over some routes may
/// be another request's, so it is never given as the reason.
fn waits_on(at: &Plain) -> Option<String> {
    if let Some(closure) = at.closures.iter().find(|one| one.routes.is_empty()) {
        let why = match closure.kind {
            ClosureKind::Block => "The game's site is blocking Acquisition for now",
            ClosureKind::Limited => "The game asked for a pause",
            ClosureKind::Run => "The game's site is not answering",
        };
        let left = closure.until.saturating_sub(acquisition_store::now());
        return Some(match closure.trial_out || left <= 0 {
            true => format!("{why}: it is being tried again."),
            false => format!("{why}: it is tried again in about {}.", about(left)),
        });
    }
    let tally = at.tally.as_ref().filter(|tally| tally.running == 0)?;
    let next = i64::try_from(tally.next.as_ref()?.starts_in_seconds).unwrap_or(i64::MAX);
    let why = match at.closures.is_empty() {
        true => "The game limits how fast this goes",
        false => "Waiting on the game",
    };
    (next > 1).then(|| format!("{why}: the next starts in about {}.", about(next)))
}

/// What a download changed, in items.
fn items_changed_said(changes: &StoreChanges) -> String {
    let parts: Vec<String> = [
        (changes.added, "new"),
        (changes.changed, "changed"),
        (changes.moved, "moved"),
        (changes.removed, "gone"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, what)| format!("{n} {what}"))
    .collect();
    match parts.is_empty() {
        true => "No item changed.".to_string(),
        false => format!("Items: {}.", parts.join(", ")),
    }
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

/// Where fresh is all a plan skipped and it knows every thing it names:
/// how many, and how long ago the oldest was fetched. A skip's age is of
/// the plan's moment, so the plan's own `age` is added.
fn freshest(plan: &RefreshPlan, age: i64) -> Option<(usize, i64)> {
    let tabs = plan.skipped_tabs.iter().filter_map(|t| match t.reason {
        SkipReason::Fresh { age_seconds } => Some(age_seconds),
        _ => None,
    });
    let characters = plan.skipped_characters.iter();
    let characters = characters.filter_map(|c| match c.reason {
        CharacterSkipReason::Fresh { age_seconds } => Some(age_seconds),
        _ => None,
    });
    let ages: Vec<i64> = tabs.chain(characters).collect();
    let skipped = plan.skipped_tabs.len() + plan.skipped_characters.len();
    let unknown = plan.unknown_tabs.len() + plan.unknown_characters.len();
    let oldest = *ages.iter().max()?;
    let whole = ages.len() == skipped && unknown == 0;
    whole.then(|| (skipped, oldest.saturating_add(age.max(0))))
}

/// Why a plan has no actions, in the request's terms, and the skips where a count of
/// one reason does not say it all.
fn nothing_requested(plan: &RefreshPlan, age: i64) -> (String, bool) {
    let request = &plan.basis.request;
    let selected = plan.head.selected;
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
        // how old, since fresh to the request may be old to its reader
        let oldest = freshest(plan, age).map_or(0, |(_, oldest)| oldest);
        let oldest = match fresh {
            1 => format!("fetched {} ago", dur(oldest)),
            _ => format!("the oldest fetched {} ago", dur(oldest)),
        };
        let every = every(fresh);
        (format!("{every} fresh (under {under}), {oldest}"), false)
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
    let (said, skips) = nothing_requested(plan, PlanSpans::of(plan, now).plan);
    let skips = match skips {
        true => render_skips(plan, false, None),
        false => String::new(),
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
        Outcome::Cancelled => {
            let kept = result.kept.map(|kept| format!("{kept}\n"));
            let kept = kept.unwrap_or_default();
            format!("job {id} was cancelled\n{kept}")
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use acquisition_plan::{Spent, SpentBy};
    use acquisition_store::{ListingBasis, RefreshSnapshot};
    use serde_json::{Value, json};

    use crate::FailedChild;
    use crate::refusal::{Surface, Way};

    /// A plan with no store behind it: Standard's tabs and characters,
    /// those older than 1h, none of them listed.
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
            response_watermark: 0,
            fetches: Default::default(),
        };
        let request = RefreshRequest::whole(Realm::Pc, Some(Age::OlderThan(3_600)));
        acquisition_plan::plan_request("mock", &snapshot, &request, 2_000, None).unwrap()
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

    /// The search says which realms share a stash, for the window's rules,
    /// which do not link the protocol; the protocol's table is the one a
    /// route is refused by.
    #[test]
    fn the_searchs_realms_with_a_stash_are_those_the_protocol_asks_for_one() {
        use acquisition_protocol::realm::Family;
        for realm in Realm::ALL {
            assert_eq!(
                acquisition_search::corpus::shares_stash(realm.as_str()),
                Family::Stashes.accepts(realm),
                "{realm}"
            );
        }
    }

    /// The plain words of an open refresh give a closure as its reason only
    /// where that closes every route: one over a route another request
    /// fetches by leaves the wait its next request is given.
    #[test]
    fn a_refresh_is_never_said_to_wait_on_anothers_closure() {
        let closure = |kind, routes: &[&str]| Closure {
            kind,
            routes: routes.iter().map(|route| route.to_string()).collect(),
            since: 0,
            secs: 60,
            until: 0,
            trial_out: false,
        };
        let at = |running: usize, starts: Option<u64>, closures: Vec<Closure>| {
            let next = starts.map(|starts_in_seconds| crate::jobs::NextChild {
                kind: "character".into(),
                starts_in_seconds,
            });
            let plain = Plain {
                stands: Stands::Going,
                again: Some("Update"),
                before: 0,
                tally: Some(ChildTally {
                    total: 3,
                    done: 1,
                    failed: 0,
                    cancelled: 0,
                    skipped: 0,
                    running,
                    waiting: 2 - running,
                    next,
                }),
                closures,
            };
            download_said(&plain, true).unwrap()
        };
        let stash = || vec![closure(ClosureKind::Limited, &["stash@u-a"])];
        assert_eq!(at(1, Some(40), stash()), "Downloading: 1 of 3 done.");
        assert_eq!(
            at(0, Some(40), stash()),
            "Downloading: 1 of 3 done. Waiting on the game: the next starts in about 40 seconds."
        );
        assert_eq!(
            at(0, Some(300), vec![]),
            "Downloading: 1 of 3 done. The game limits how fast this goes: the next starts in \
             about 5 minutes."
        );
        assert_eq!(
            at(0, None, vec![closure(ClosureKind::Block, &[])]),
            "Downloading: 1 of 3 done. The game's site is blocking Acquisition for now: it is \
             being tried again."
        );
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
            kept: None,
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
            kept: None,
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
            "skipped 1 selected tab(s): 1 folder — container only (per-tab reasons in --json)\n\
             skipped 1 selected character(s): 1 listed as deleted — never fetched \
             (per-character reasons in --json)\n"
        );
        assert_eq!(
            render_skips(&plan, true, None),
            "skipped 1 selected tab(s): 1 folder — container only\n\
             skipped 1 selected character(s): 1 listed as deleted — never fetched\n"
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
            kept: None,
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
            "nothing to do in Standard: all 110 tabs and characters the request selects are fresh (under 1h), the oldest fetched 60s ago\n"
        );
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at + 7_200, false),
            "nothing to do in Standard: this 2h-old plan found that all 110 tabs and characters the request selects are fresh (under 1h), the oldest fetched 2h ago\n"
        );
        // a plan's moment is a file's to say, so any number is met
        let made = std::mem::replace(&mut plan.generated_at, i64::MIN);
        assert!(render_nothing_to_do(&plan, made, false).starts_with("nothing to do"));
        plan.generated_at = made;

        plan.skipped_tabs.push(acquisition_plan::SkippedTab {
            id: "folder".into(),
            name: "Container".into(),
            reason: SkipReason::Folder,
        });
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at, false),
            concat!(
                "nothing to do in Standard: nothing the request selects needs a fetch\n",
                "skipped 70 tabs: 69 fresh, 1 folder — container only\n",
                "skipped 41 characters: 41 fresh\n",
            )
        );

        plan.skipped_tabs.retain(|tab| tab.id == "folder");
        plan.skipped_characters.clear();
        assert_eq!(
            render_nothing_to_do(&plan, plan.generated_at, false),
            concat!(
                "nothing to do in Standard: nothing the request selects needs a fetch\n",
                "skipped 1 tab: 1 folder — container only\n",
            )
        );
    }
}
