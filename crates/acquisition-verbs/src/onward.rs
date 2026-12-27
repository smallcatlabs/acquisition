//! What each answer offers next (C238, a next step has one home): one
//! function per answer, from the answer's own document, so the CLI's
//! `--json`, its text and the MCP carry the same ways on. A request the
//! reader sends as printed is an offer; a person's act is `next`
//! ([`crate::frontend::Frontend::act`]); a step with a value left to
//! choose is each surface's words, and no function here makes one.
//!
//! An answer that leaves rows out offers itself again with every row
//! ([`Way::Whole`]), beside its counts.

use acquisition_plan::listing::{GameText, ListView, ListingReport, Relation, ShowView};
use acquisition_plan::price::{PriceTarget, PriceWrite};
use acquisition_plan::shop::{ShopRender, lists_realm};
use acquisition_plan::{LeagueNote, NotedList, PlanNotes, RefreshPlan, Spent, SyncPolicy};
use acquisition_protocol::protocol::Response;
use acquisition_protocol::realm::Realm;
use acquisition_search::answer::{Counts, QueryInput, Request, Scope, Shape};
use acquisition_search::corpus;
use acquisition_search::tabs::Tabs;
use acquisition_search::tree::{Node, Op, Value as Term};
use acquisition_store::{Selector, Status};
use serde::Serialize;
use serde_json::{Value, json};

use crate::daemon::DaemonReport;
use crate::events::EventSummary;
use crate::frontend::{Accounts, Act, PolicyShown, PolicyWritten};
use crate::jobs::Jobs;
use crate::leagues::{PolicyRead, PolicyState};
use crate::refresh::{Apply, Requested, holding_jobs};
use crate::refusal::{Only, Surface, Way, offer};
use crate::saved::{SavedRow, SavedSearches, SavedWritten};
use crate::{Characters, LeagueListShown, LeaguesHeld, RefusedBodies};

/// A way on and what its offer says it is.
pub type Said = (Way, String);

/// An answer's offers as a surface sends them: the document's `offers`,
/// each `{request, says}`, and the way each was made from, by which a
/// text finds the command it prints. So a text prints no command its
/// document does not offer.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Offers {
    #[serde(rename = "offers", skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<Value>,
    #[serde(skip)]
    ways: Vec<Way>,
}

impl Offers {
    /// `ways` as `surface` sends them; a way it sends no request for is
    /// left out, as a refusal's is.
    pub fn of(ways: Vec<Said>, surface: &dyn Surface) -> Offers {
        let mut offers = Offers::default();
        for (way, says) in ways {
            if let Some(sent) = offer(&way, &says, surface) {
                offers.sent.push(sent);
                offers.ways.push(way);
            }
        }
        offers
    }

    /// The request of the first offer whose way `is` picks, where it is a
    /// printed line.
    pub fn line(&self, is: impl Fn(&Way) -> bool) -> Option<&str> {
        self.lines(is).next()
    }

    /// The printed line of each offer whose way `is` picks.
    pub fn lines(&self, is: impl Fn(&Way) -> bool) -> impl Iterator<Item = &str> {
        self.ways
            .iter()
            .zip(&self.sent)
            .filter(move |(way, _)| is(way))
            .filter_map(|(_, sent)| sent["request"].as_str())
    }

    /// The ways sent, for a text that prints one the document holds as a
    /// request object: a search, whose command its surface spells.
    pub fn ways(&self) -> impl Iterator<Item = &Way> {
        self.ways.iter()
    }

    /// The line that lists every row of this answer.
    pub fn whole(&self) -> Option<&str> {
        self.line(|way| matches!(way, Way::Whole { .. }))
    }
}

/// An answer with its ways on beside its own keys: `offers`, each spelled
/// by the surface that answers, and `next`, a person's act; each absent
/// where the answer has none.
#[derive(Clone, Debug, Serialize)]
pub struct Offered<T> {
    #[serde(flatten)]
    pub answer: T,
    #[serde(flatten)]
    pub offers: Offers,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

impl<T> Offered<T> {
    /// `answer` with `ways` as `surface` sends them.
    pub fn with(answer: T, ways: Vec<Said>, surface: &dyn Surface) -> Offered<T> {
        Offered {
            answer,
            offers: Offers::of(ways, surface),
            next: None,
        }
    }

    /// `answer` with no request to send after it.
    pub fn plain(answer: T) -> Offered<T> {
        Offered {
            answer,
            offers: Offers::default(),
            next: None,
        }
    }

    /// The answer with a person's act, where it has one.
    pub fn next(mut self, next: Option<String>) -> Offered<T> {
        self.next = next;
        self
    }
}

/// The answer's own request with every row listed, where it left any out.
fn whole(left_out: usize, account: Option<&Selector>) -> Vec<Said> {
    if left_out == 0 {
        return Vec::new();
    }
    vec![(
        Way::Whole {
            account: account.cloned(),
        },
        "this request with every row listed".to_string(),
    )]
}

/// One league's refresh plan, cut to `max_requests` where the plan before
/// it was (C42, a next step carries the budget).
fn plan(
    account: &Selector,
    realm: Realm,
    league: &str,
    max_requests: Option<std::num::NonZeroU64>,
) -> Said {
    (
        Way::RefreshPlan {
            account: account.clone(),
            realm,
            league: league.to_string(),
            max_requests,
        },
        format!("what a refresh of {realm} {league} would fetch"),
    )
}

/// The fetch of the account's league list.
fn league_list(account: &Selector) -> Said {
    (
        Way::Submit {
            account: Some(account.clone()),
            kind: "leagues".into(),
            params: json!({}),
        },
        "the league list, fetched".to_string(),
    )
}

/// The fetch of a realm's character list: with no realm, the one the
/// request resolves.
fn character_list(account: &Selector, realm: Option<&str>) -> Said {
    (
        Way::Submit {
            account: Some(account.clone()),
            kind: "characters".into(),
            params: match realm {
                Some(realm) => json!({ "realm": realm }),
                None => json!({}),
            },
        },
        "the character list, fetched".to_string(),
    )
}

fn price_list(report: &acquisition_plan::listing::ReportHeader, account: &Selector) -> ListOf {
    ListOf {
        account: account.clone(),
        realm: report.realm,
        league: report.league.clone(),
    }
}

/// The place a price answer's lists are of.
struct ListOf {
    account: Selector,
    realm: Realm,
    league: String,
}

impl ListOf {
    fn only(&self, only: Option<Only>, expand: bool, says: &str) -> Said {
        (
            Way::PriceList {
                account: self.account.clone(),
                realm: self.realm,
                league: self.league.clone(),
                only,
                expand,
            },
            says.to_string(),
        )
    }

    fn status(&self) -> Said {
        (
            Way::PriceStatus {
                account: self.account.clone(),
                realm: self.realm,
                league: self.league.clone(),
                expand: false,
            },
            "what is on record for the league".to_string(),
        )
    }
}

/// The accounts' list.
pub fn accounts(listed: &Accounts) -> Vec<Said> {
    whole(listed.left_out, None)
}

/// `tabs`: with no tab on record, the two requests that would list them;
/// else the league's characters, every tab where some are left out, and,
/// over the whole league, what a query matches by tab. A realm GGG serves
/// no stash for never gets here: `Asks::Tabs` refuses it.
pub fn tabs(
    listed: &Tabs,
    held: &LeaguesHeld,
    account: &Selector,
    realm: Realm,
    league: &str,
) -> Vec<Said> {
    if listed.counts.tabs == 0 {
        let mut ways = vec![
            (
                Way::Submit {
                    account: Some(account.clone()),
                    kind: "stashes".into(),
                    params: json!({ "realm": realm.as_str(), "league": league }),
                },
                format!("the tab list of {realm} {league}, fetched"),
            ),
            (
                Way::RefreshAll {
                    account: account.clone(),
                    realm,
                    league: league.to_string(),
                },
                format!("a refresh of {realm} {league}: its tab list and every tab in it"),
            ),
        ];
        ways.extend(whole(held.left_out, Some(account)));
        return ways;
    }
    let mut ways = whole(listed.left_out + held.left_out, Some(account));
    ways.push((
        Way::Characters {
            account: account.clone(),
            realm: Some(realm),
            league: Some(league.to_string()),
        },
        "the league's characters, whose items are counted apart".to_string(),
    ));
    if listed.left_out > 0 && listed.selection.is_none() {
        let term = Node::Test {
            field: "league".into(),
            op: Op::Eq,
            value: Term::Text(league.into()),
        };
        ways.push((
            Way::Search(Box::new(Request {
                scope: Scope {
                    account: Some(account.to_string()),
                    realm: Some(corpus::Realm::One(realm.as_str().into())),
                    ..Scope::default()
                },
                query: QueryInput {
                    text: Some(acquisition_search::print::print(&term)),
                    tree: None,
                    trade: None,
                },
                view: Shape::Counts(Counts {
                    keys: vec!["tab".into()],
                    sum: None,
                    limit: None,
                })
                .into(),
                ..Request::default()
            })),
            "what a query matches, counted by tab".to_string(),
        ));
    }
    ways
}

/// The stored characters: with none in the selection, the fetch of their
/// list; else every one where some are left out.
pub fn characters(listed: &Characters, account: &Selector) -> Vec<Said> {
    if listed.counts.characters > 0 {
        return whole(listed.left_out, Some(account));
    }
    vec![character_list(account, listed.realm.as_deref())]
}

/// `store status`: the league list where none was fetched, the characters
/// whose next fetch reads items this build now knows, and the refused
/// bodies.
pub fn store_status(status: &Status, account: &Selector) -> Vec<Said> {
    let mut ways = Vec::new();
    if status.league_list_latest.count.is_none() {
        ways.push(league_list(account));
    }
    if status.next_fetch_items > 0 {
        ways.push((
            Way::Characters {
                account: account.clone(),
                realm: None,
                league: None,
            },
            "the characters, each with its id".to_string(),
        ));
    }
    if status.refused_bodies > 0 {
        ways.push((
            Way::RefusedBodies {
                account: account.clone(),
                limit: None,
            },
            "the refused bodies, each with its id".to_string(),
        ));
    }
    ways
}

/// The refused bodies: all of them where some are left out.
pub fn refused_bodies(listed: &RefusedBodies, account: &Selector) -> Vec<Said> {
    if listed.returned >= listed.total {
        return Vec::new();
    }
    vec![(
        Way::RefusedBodies {
            account: account.clone(),
            limit: Some(listed.total),
        },
        "every refused body on record".to_string(),
    )]
}

/// The events by location: every location the same events touched, where
/// some are left out.
pub fn event_summary(listed: &EventSummary, account: &Selector) -> Vec<Said> {
    if listed.left_out == 0 {
        return Vec::new();
    }
    vec![(
        Way::Events {
            account: account.clone(),
            hours: Some(listed.hours),
            limit: Some(listed.limit),
            summary: true,
            expand: true,
        },
        "every location these events touched".to_string(),
    )]
}

/// The stored league list: its fetch where it holds no league, whatever
/// is known from disk beside it, and every league where some are left out.
pub fn league_list_shown(listed: &LeagueListShown, account: &Selector) -> Vec<Said> {
    let mut ways = Vec::new();
    if listed.leagues.iter().all(|l| l.known_from.is_some()) {
        ways.push(league_list(account));
    }
    ways.extend(whole(listed.left_out, Some(account)));
    ways
}

/// The sync policy shown: every league on disk where some are left out.
pub fn policy_shown(shown: &PolicyShown, account: &Selector) -> Vec<Said> {
    let left_out = shown.leagues_held.iter().map(|held| held.left_out).sum();
    whole(left_out, Some(account))
}

/// A policy's write: the plan of each league the realms it wrote cover,
/// ten of them and past them the policy, which names every one; and the
/// fetch of the list each league no listing names was read against.
pub fn policy_written(written: &PolicyWritten) -> Vec<Said> {
    let account = &written.target.selector;
    let mut ways = Vec::new();
    if let Ok(policy) = SyncPolicy::from_value(&written.row.value) {
        let plans: Vec<Said> = written
            .target
            .realms
            .iter()
            .filter_map(|realm| Some((*realm, policy.realms.get(realm)?)))
            .flat_map(|(realm, covered)| {
                covered
                    .leagues
                    .keys()
                    .map(move |league| plan(account, realm, league, None))
            })
            .collect();
        let (plans, more) = acquisition_store::bound::bounded(plans, None, false);
        ways = plans;
        if more > 0 {
            ways.push((
                Way::PolicyShow {
                    account: account.clone(),
                    expand: false,
                },
                "the sync policy, every league it names".to_string(),
            ));
        }
    }
    ways.extend(league_notes(&written.league_notes, account));
    ways
}

/// A league the policy named before it was kept: its plan.
pub fn league_stood(account: &Selector, realm: Realm, league: &str) -> Vec<Said> {
    vec![plan(account, realm, league, None)]
}

/// C126 (a league no listing names is a note): the fetch of each list a
/// note was read against, once.
fn league_notes(notes: &[LeagueNote], account: &Selector) -> Vec<Said> {
    let mut lists = Vec::new();
    for note in notes {
        let list = match note.list {
            NotedList::Leagues => league_list(account),
            NotedList::Characters => character_list(account, Some(note.realm.as_str())),
        };
        if !lists.contains(&list) {
            lists.push(list);
        }
    }
    lists
}

/// The way on of what a compile saw beside its plan: the fetch of the
/// list its league was read against, where no listing names it.
pub fn noted(notes: &PlanNotes, account: Option<&Selector>) -> Option<Said> {
    league_notes(notes.league.as_slice(), account?).pop()
}

/// Where a plan's text was read from, which decides how it is applied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlanFrom<'a> {
    /// Compiled for this answer: applied by compiling it again under its
    /// own budget.
    Compiled,
    /// A file, which an apply reads again.
    File(&'a str),
    /// Input that is spent once read, so no request applies it.
    Spent,
}

/// A refresh plan: its apply, as `account`, where it holds work and
/// something can apply it, and the fetch its league note asks for; with no `account` known for it here, the accounts.
pub fn planned(
    plan: &RefreshPlan,
    notes: &PlanNotes,
    account: Option<&Selector>,
    from: PlanFrom<'_>,
) -> Vec<Said> {
    let mut ways: Vec<Said> = noted(notes, account).into_iter().collect();
    if plan.actions.is_empty() {
        return ways;
    }
    let Some(account) = account else {
        ways.push((
            Way::Accounts,
            "the accounts known, each with its id".to_string(),
        ));
        return ways;
    };
    if let (PlanFrom::Compiled, Some(asked)) = (from, Requested::of(plan)) {
        let says = "the request compiled again as things then stand, and applied to its end";
        ways.push(refresh(asked, account, says));
        return ways;
    }
    // the league's apply compiles again as the facts and the policy then
    // stand, so only a file's is the plan as reviewed
    let (file, max_requests, says) = match from {
        PlanFrom::File(path) => (Some(path.to_string()), None, "this plan, applied"),
        // a selection is applied by the request that compiled it
        PlanFrom::Compiled if plan.basis.policy_revision.is_some() => (
            None,
            plan.budget.map(|b| b.max_requests),
            "the league's plan compiled again as things then stand, and applied",
        ),
        PlanFrom::Compiled | PlanFrom::Spent => return ways,
    };
    ways.push((
        Way::RefreshApply {
            account: account.clone(),
            realm: plan.realm,
            league: plan.league.clone(),
            plan: file,
            max_requests,
        },
        says.to_string(),
    ));
    ways
}

/// A refresh request's command, applied to its end.
fn refresh(asked: Requested, account: &Selector, says: &str) -> Said {
    let way = Way::Refresh {
        account: account.clone(),
        asked: Box::new(asked),
        plan: false,
    };
    (way, says.to_string())
}

/// A round of a refresh request's command that sent nothing new, or the
/// command's end: the job that holds a request `spent` says is held,
/// waited on, and the same command, under its whole budget, where `left`
/// says that budget left requests out.
pub fn requested(asked: &Requested, left: u64, spent: &[Spent], account: &Selector) -> Vec<Said> {
    let mut ways: Vec<Said> = held(spent).into_iter().collect();
    if left > 0 {
        ways.push(refresh(asked.clone(), account, SAME_REQUEST));
    }
    ways
}

/// What the same command again fetches: each run sends its listings, then
/// what most likely changed first (C42), so what a run before it fetched
/// comes last.
const SAME_REQUEST: &str =
    "the same request under the same budget, which goes on to what was left out";

/// The job that holds a request `spent` says is held, waited on.
fn held(spent: &[Spent]) -> Option<Said> {
    let way = Way::Result {
        id: *holding_jobs(spent).first()?,
        wait: true,
    };
    let says = "the result of the job that holds the plan's requests, once it ends";
    Some((way, says.to_string()))
}

/// An apply that sent nothing new or has ended: the job that holds a
/// request of the plan, waited on, and the league's plan again under the
/// same budget where `remaining` says work is left; for a request's plan,
/// reviewed and applied alone, what [`requested`] offers for what its
/// budget left out.
pub fn applied(
    plan_applied: &RefreshPlan,
    spent: &[Spent],
    remaining: Option<u64>,
    account: &Selector,
) -> Vec<Said> {
    if let Some(asked) = Requested::of(plan_applied) {
        let left = plan_applied.budget.map_or(0, |b| b.left_out);
        return requested(&asked, left, spent, account);
    }
    let mut ways: Vec<Said> = held(spent).into_iter().collect();
    if remaining.is_some_and(|n| n > 0) {
        ways.push(plan(
            account,
            plan_applied.realm,
            &plan_applied.league,
            plan_applied.budget.map(|b| b.max_requests),
        ));
    }
    ways
}

/// An apply answered before its job ends: that job's state and result
/// where one was submitted, and after it the request again where its
/// budget left any of a request's plan out; else what [`applied`] offers.
pub fn apply_answered(plan: &RefreshPlan, answer: &Apply, account: &Selector) -> Vec<Said> {
    match answer {
        Apply::Nothing { .. } => Vec::new(),
        Apply::Spent {
            spent,
            remaining_requests,
            ..
        } => applied(plan, spent, *remaining_requests, account),
        Apply::Submitted(job) => {
            let mut ways = submitted(job.job_id);
            if job.left_out.is_some_and(|n| n > 0)
                && let Some(asked) = Requested::of(plan)
            {
                let says = format!("once the job has ended, {SAME_REQUEST}");
                ways.push(refresh(asked, account, &says));
            }
            ways
        }
    }
}

/// The item events, newest first, after an apply that changed items.
pub fn landed_events(account: &Selector) -> Said {
    (
        Way::Events {
            account: account.clone(),
            hours: None,
            limit: None,
            summary: false,
            expand: false,
        },
        "the item events".to_string(),
    )
}

/// The queue: every job where some are left out.
pub fn jobs(jobs: &Jobs) -> Vec<Said> {
    let left_out = match jobs {
        Jobs::Live(listed) => listed.open_left_out + listed.finished_left_out,
        Jobs::Absent { persisted } => persisted.as_ref().map_or(0, |p| p.left_out),
    };
    whole(left_out, None)
}

/// A job submitted and not waited on: its state, and its result once it
/// has ended.
pub fn submitted(id: u64) -> Vec<Said> {
    vec![
        (Way::Job { id }, "the job's state".to_string()),
        (
            Way::Result { id, wait: true },
            "its result, once it ends".to_string(),
        ),
    ]
}

/// A command that names the daemon running: its status.
pub fn daemon() -> Vec<Said> {
    vec![(Way::Daemon, "the daemon as it stands".to_string())]
}

/// A cancel asked for: the job's result once it has stopped.
pub fn cancelled(id: u64) -> Vec<Said> {
    vec![(
        Way::Result { id, wait: true },
        "its result, once it has stopped".to_string(),
    )]
}

/// A backup made, or one put back in part: the restore of `dir`.
pub fn backed_up(account: &Selector, dir: &str) -> Vec<Said> {
    vec![(
        Way::StoreRestore {
            account: account.clone(),
            dir: dir.to_string(),
        },
        "puts back what a store lacks".to_string(),
    )]
}

/// A daemon at its ceiling: the jobs, which the next daemon resumes.
pub fn daemon_ways(report: &DaemonReport) -> Vec<Said> {
    match report {
        DaemonReport::Running { status, .. } => match status.as_ref() {
            Response::DaemonStatus { rails, .. } if rails.halted.is_some() => {
                vec![(
                    Way::Jobs,
                    "the queued jobs, which resume under the next daemon".to_string(),
                )]
            }
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

/// The person's acts a daemon's standing asks for: a daemon this client
/// will not use, one that does not answer and one at its ceiling are
/// stopped, and one whose saved login no longer refreshes logs in again.
pub fn daemon_acts(report: &DaemonReport) -> Vec<Act<'static>> {
    match report {
        DaemonReport::Absent { .. } => Vec::new(),
        DaemonReport::Incompatible(_) | DaemonReport::Unresponsive(_) => vec![Act::StopDaemon],
        DaemonReport::Running { status, .. } => match status.as_ref() {
            Response::DaemonStatus { rails, .. } => {
                let halted = rails.halted.is_some().then_some(Act::StopDaemon);
                let ended = rails.refresh_failed.is_some().then_some(Act::LogIn);
                halted.into_iter().chain(ended).collect()
            }
            _ => Vec::new(),
        },
    }
}

/// The person's act a session's standing asks for: a login where there is
/// no session, none is under way and none is being restored.
pub fn auth_act(status: &Response) -> Option<Act<'static>> {
    match status {
        Response::Auth {
            logged_in: false,
            pending: false,
            keyring,
            ..
        } if keyring != "restoring" => Some(Act::LogIn),
        _ => None,
    }
}

/// The person's act an absent daemon's queue asks for: one started.
pub fn jobs_act(jobs: &Jobs) -> Option<Act<'static>> {
    match jobs {
        Jobs::Live(_) => None,
        Jobs::Absent { .. } => Some(Act::StartDaemon),
    }
}

/// The saved searches: every one where some are left out.
pub fn saved_searches(listed: &SavedSearches) -> Vec<Said> {
    if listed.left_out == 0 {
        return Vec::new();
    }
    vec![(
        Way::SavedSearches { expand: true },
        "every saved search".to_string(),
    )]
}

fn saved_run(id: &str, account: Option<&Selector>) -> Said {
    (
        Way::SavedSearchRun {
            id: id.to_string(),
            account: account.cloned(),
        },
        "runs it".to_string(),
    )
}

/// One saved search: its run where this build reads it, as `account`
/// where the request named one, and its clear.
pub fn saved_search(row: &SavedRow, account: Option<&Selector>) -> Vec<Said> {
    let (id, revision, reads) = match row {
        SavedRow::Read(row) => (&row.id, row.revision, true),
        SavedRow::Unreadable(row) => (&row.id, row.revision, false),
    };
    let mut ways = Vec::new();
    if reads {
        ways.push(saved_run(id, account));
    }
    ways.push((
        Way::SavedSearchClear {
            id: id.clone(),
            if_revision: revision,
        },
        "clears it".to_string(),
    ));
    ways
}

/// A saved search's write: its run, where a row now stands.
pub fn saved_written(written: &SavedWritten, account: Option<&Selector>) -> Vec<Said> {
    written
        .written
        .iter()
        .map(|_| saved_run(&written.target.id, account))
        .collect()
}

/// `price status`, as `account`: the list of each count that has one, and
/// the answer's next step last; for a league whose facts hold no items and
/// whose rows all read, its refresh plan where `policy` covers it, or the
/// policy itself where this build cannot read what it covers. The clear of
/// each row that cannot be read is offered where `expand` lists them.
pub fn price_status(
    report: &ListingReport,
    held: &LeaguesHeld,
    account: &Selector,
    policy: &PolicyRead,
    expand: bool,
) -> Vec<Said> {
    let (h, c, rows) = (&report.header, &report.counts, &report.rows);
    let list = price_list(h, account);
    let mut ways = Vec::new();
    if expand {
        for row in &rows.unreadable {
            // only an address a write can name: `clear` refuses another
            if PriceTarget::from_address(&row.scope, &row.key).is_ok() {
                ways.push((
                    Way::PriceClear {
                        target: format!("{}/{}", row.scope, row.key),
                        account: account.clone(),
                        if_revision: row.revision,
                    },
                    "clears a row that cannot be read".to_string(),
                ));
            }
        }
    }
    let unlisted = match expand {
        true => 0,
        false => rows.unreadable_total + held.left_out,
    };
    if c.items == 0 {
        ways.extend(whole(unlisted, Some(account)));
        if rows.unreadable_total == 0 {
            if policy.names(h.realm, &h.league) {
                ways.push(plan(account, h.realm, &h.league, None));
            } else if policy.state == PolicyState::Unreadable {
                ways.push((
                    Way::PolicyShow {
                        account: account.clone(),
                        expand: false,
                    },
                    "the sync policy, which this build cannot read".to_string(),
                ));
            }
        }
        return ways;
    }
    let skipped = c.by_game_statement.get("skip").copied().unwrap_or(0);
    for (count, text, says) in [
        (
            c.residue,
            GameText::Residue,
            "the items whose price text the trade site cannot see",
        ),
        (
            skipped,
            GameText::Skip,
            "the items the game's own ~skip leaves out",
        ),
        (
            c.invalid_notes,
            GameText::InvalidNote,
            "the items whose note starts like a price and does not read as one",
        ),
        (
            c.invalid_tab_names,
            GameText::InvalidTabName,
            "the items in tabs whose name starts like a price and does not read as one",
        ),
    ] {
        if count > 0 {
            ways.push(list.only(Some(Only::GameText(text)), false, says));
        }
    }
    ways.extend(whole(unlisted, Some(account)));
    let of = |relation: Relation| c.by_relation.get(relation.as_str()).copied().unwrap_or(0);
    if c.by_effective.get("unresolved").copied().unwrap_or(0) > 0 {
        ways.push(list.only(
            Some(Only::Effective("unresolved")),
            true,
            "each unresolved item and what is not known of it",
        ));
    } else if of(Relation::Conflict) > 0 {
        ways.push(list.only(
            Some(Only::Relation(Relation::Conflict)),
            true,
            "each item whose price by hand conflicts with the game's",
        ));
    } else if rows.unreadable_total == 0 {
        ways.push(list.only(None, false, "the listed items by tab"));
    }
    ways
}

/// `price list`: the league's status where it lists nothing, every item
/// where some are left out.
pub fn price_listed(view: &ListView, account: &Selector) -> Vec<Said> {
    if view.total == 0 {
        return vec![price_list(&view.header, account).status()];
    }
    whole(view.total - view.listed.min(view.total), Some(account))
}

/// `price show`: for a container that left items out, every item and the
/// list of those in it; else the list of what shares its place.
pub fn price_shown(view: &ShowView, account: &Selector) -> Vec<Said> {
    let subject = &view.listing.subject;
    let list = price_list(&view.header, account);
    let left_out = view.items_here_counts.left_out + view.items_covered_below_counts.left_out;
    if left_out > 0 {
        let mut ways = whole(left_out, Some(account));
        ways.push(list.only(
            Some(Only::In(subject.target.to_string())),
            true,
            "every item in it that a price applies to",
        ));
        return ways;
    }
    match &subject.location {
        Some(place) => vec![list.only(
            Some(Only::In(place.to_string())),
            false,
            "the priced items beside it",
        )],
        None => Vec::new(),
    }
}

/// A price's write: its target read beside the game's side, where a row
/// now stands and the facts hold the target `live`, since a show of one
/// they do not is refused.
pub fn price_written(write: &PriceWrite, live: bool, account: &Selector) -> Vec<Said> {
    write
        .written
        .iter()
        .filter(|_| live)
        .map(|_| {
            (
                Way::PriceShow {
                    target: write.target.to_string(),
                    account: account.clone(),
                    realm: None,
                    league: None,
                },
                "reads it beside the game side".to_string(),
            )
        })
        .collect()
}

/// A shop render or one of its pages: the league's status where it has no
/// item or its realm is one the site does not list, the refresh plan where a posted item's facts are past the
/// policy's window, and the items the game decides where nothing is posted
/// or blocked.
pub fn shop(render: &ShopRender, held: &LeaguesHeld, account: &Selector) -> Vec<Said> {
    let list = price_list(&render.listing, account);
    let c = &render.counts;
    let mut ways = Vec::new();
    if c.items == 0 || !lists_realm(list.realm) {
        ways.push(list.status());
    } else if c.posted > 0 && render.freshness.stale_total > 0 {
        ways.push(plan(account, list.realm, &list.league, None));
    } else if c.posted == 0 && c.blocked == 0 {
        ways.push(list.only(
            Some(Only::Effective("game")),
            false,
            "the items the game decides, which a page leaves out",
        ));
    }
    ways.extend(whole(held.left_out, Some(account)));
    ways
}
