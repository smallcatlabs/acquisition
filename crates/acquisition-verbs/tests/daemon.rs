//! The layer against a daemon, or against its absence (C10, C45, C111,
//! C23): the quote with no daemon and with a wedged peer, the ledger's
//! answers when no daemon runs, and the apply flow over the mock daemon —
//! applied twice, held by a queued job, a parent whose child failed; a
//! refresh read by a frontend that does not wait (C232); and
//! the diagnosis with and without a daemon.
//!
//! The harness is the one every crate's process tests share (C122),
//! `acquisition-client/tests/harness/mod.rs`, included by `#[path]`: one
//! lock and the one isolation list applied to this process (`session`),
//! the `acqd` the gate built linked beside this test executable
//! (`acqd_built`, `start_daemon_in_process`), and a login through the
//! mock's approve page. This file sets the process environment, so it is
//! its own test binary beside `documents.rs`. Run `cargo build
//! --workspace` first: a test run that leaves out the daemon's package
//! does not build the daemon. Nothing here reaches GGG: the daemon runs
//! the mock provider.

#[path = "../../acquisition-client/tests/harness/mod.rs"]
mod harness;

/// The seeded world (C122, the process tests share one harness), for the
/// backup tests' worlds and the counts of a league's places over an
/// owner-shaped store.
#[path = "../../acquisition-client/tests/harness/seeded.rs"]
mod seeded;

use std::path::Path;
use std::time::{Duration, Instant};

use acquisition_client::client::{Client, ConnectError, Observed};
use acquisition_client::locator::ACQD;
use acquisition_plan::pricing::Expect;
use acquisition_plan::{After, RefreshAction, RefreshPlan, pricing};
use acquisition_protocol::artifact::FileIdentity;
use acquisition_protocol::job::Outcome;
use acquisition_protocol::protocol::{ListState, Request, Response};
use acquisition_protocol::realm::Realm;
use acquisition_store::age::Age;
use acquisition_store::jobs::{JobDb, JobRow, daemon_db_path};
use acquisition_store::world::{World, default_root, intended_root};
use acquisition_verbs::fault::{FactsWrite, Unmade};
use acquisition_verbs::frontend::Account;
use acquisition_verbs::jobs::{NO_RESULT, every, submit, wait};
use acquisition_verbs::onward;
use acquisition_verbs::refresh::{Requested, Sent, quote, quote_within, read_plan};
use acquisition_verbs::refusal::Way;
use acquisition_verbs::ways::{fault_words, login_spelled};
use acquisition_verbs::{
    Apply, Beside, Click, Command, Door, Fault, Fetch, Frontend, Job, NoAccount, Opened, Opens,
    Refreshes, Round, RoundDocument, SignIn, SignInDocument, WindowAccount,
};
use harness::{
    Proc, Session, acqd_built, login_in_process, session, start_daemon_in_process,
    start_daemon_in_process_with,
};
use serde_json::json;

// ---- the fixtures -------------------------------------------------------

/// A daemon with `alice` logged in and her stash listing fetched: the
/// account opened, and a client.
async fn world(s: &Session) -> (Proc, Frontend, Opened, Client) {
    world_with(s, &[]).await
}

/// [`world`], its daemon started with `env` set on its own command.
async fn world_with(s: &Session, env: &[(&str, &str)]) -> (Proc, Frontend, Opened, Client) {
    let daemon = start_daemon_in_process_with(s, &acqd_built(), env).await;
    let frontend = Frontend::agent("test").expect("the scratch environment");
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    let id = submit(
        &frontend,
        &mut client,
        "stashes",
        json!({ "realm": "pc", "league": "Standard" }),
        0,
        None,
    )
    .await
    .expect("a submit");
    let listed = wait(&mut client, id, None, None)
        .await
        .expect("the listing");
    assert!(matches!(listed, Outcome::Success { .. }), "{listed:?}");
    let account = frontend.account(None).expect("alice");
    let opened = account.open().expect("the stores");
    (daemon, frontend, opened, client)
}

fn row(id: u64, state: &str, outcome: Option<serde_json::Value>) -> JobRow {
    JobRow {
        id,
        kind: "stash".into(),
        state: state.into(),
        priority: 0,
        submitted_by: "test".into(),
        parent: None,
        retries: 0,
        account: Some("Alice#1234".into()),
        params: json!({ "league": "Standard", "id": format!("tab{id}") }),
        outcome,
        deferred: None,
        cancel_requested: false,
        submitted_at: 1_700_000_000,
        updated_at: 1_700_000_010,
        started_at: None,
        finished_at: None,
    }
}

/// The ledger under the session's world, as the daemon's writer leaves it.
fn ledger(s: &Session, rows: &[JobRow]) {
    let dir = s.base.join("store").join("mock");
    let db = JobDb::open(&daemon_db_path(&dir)).unwrap();
    for r in rows {
        db.upsert(r).unwrap();
    }
    db.checkpoint().unwrap();
}

// ---- no daemon ----------------------------------------------------------

/// The quote's absent-daemon note is one sentence on every surface.
#[tokio::test]
async fn a_quote_with_no_daemon_is_the_one_note() {
    let _s = session("quote");
    let frontend = Frontend::agent("test").unwrap();
    let dir = frontend.dir();
    // A plan to quote: the documents test's fixture, in the session's world.
    acquisition_store::Index::load(&dir)
        .unwrap()
        .record_login("Alice#1234", "u-q", false, 1)
        .unwrap();
    acquisition_store::FactsWriter::open(&acquisition_store::index::account_path(
        &dir,
        "Alice#1234",
    ))
    .unwrap()
    .record(
        &acquisition_store::Endpoint::Profile,
        &json!({}),
        200,
        &json!({ "uuid": "u-q", "name": "Alice#1234" }),
        1,
    )
    .unwrap();
    let account = frontend.account(None).unwrap();
    let mut opened = account.open().unwrap();
    let asked = account
        .requested(Some(Realm::Pc), Some("Standard"), Default::default(), None)
        .unwrap();
    let planned = opened.plan_requested(&asked).await.unwrap();
    assert_eq!(
        planned.quote_note,
        Some(acquisition_verbs::QuoteNote::NoDaemon)
    );
}

/// A socket that accepts and never answers the handshake: the bounded
/// quote hands back the offline plan with the timeout named.
#[tokio::test]
async fn a_wedged_daemon_cannot_block_the_offline_plan() {
    let s = session("wedged");
    let sock = acquisition_store::world::World::observe()
        .unwrap()
        .socket_path()
        .unwrap();
    let _listener = acquisition_client::endpoint::Listener::bind(&sock).unwrap();
    // The plan: compiled from a hand-built snapshot.
    let snapshot = acquisition_store::RefreshSnapshot {
        account_uuid: "u-w".into(),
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
    let whole = acquisition_plan::RefreshRequest::whole(Realm::Pc, None);
    let plan = acquisition_plan::plan_request("mock", &snapshot, &whole, 2_000, None).unwrap();
    // The outer watchdog outlives the tested bound: if the production
    // timeout is ever removed, this fails instead of hanging the gate.
    let planned = tokio::time::timeout(
        Duration::from_secs(10),
        quote_within(
            &s.base.join("store"),
            plan.clone(),
            Duration::from_millis(200),
        ),
    )
    .await
    .expect("the bounded quote attempt itself never returned");
    assert_eq!(planned.plan, plan, "the compiled plan comes back untouched");
    let note = planned.quote_note.expect("a timed-out quote says why");
    assert_eq!(
        note,
        acquisition_verbs::QuoteNote::Timeout(Duration::from_millis(200))
    );
    drop(_listener);
    let _ = std::fs::remove_file(&sock);
    drop(s);
}

/// C45 (with no daemon, the ledger on disk; retired, its reason is this
/// comment): with no daemon to ask, an observer reads the queue from the
/// ledger on disk — what waits, what was recorded running, when it was
/// last written — and never answers "no outstanding work": `jobs` and
/// `daemon` answer `running: false` with the persisted queue beside it,
/// `status` with the job's row, and `result` gives a finished job's
/// outcome from disk; none of them reads the ledger while a daemon
/// answers, and none spawns. The CLI's text and the MCP's tools over it are held by each
/// binary's `tests/persisted_queue.rs`. A halted daemon idles out with its
/// queue on disk (C25, a halt leaves jobs waiting), and an observer never
/// spawns (C10, single-version handshake).
///
/// Here: with no daemon a job's status is the ledger's row with `next`,
/// a job the ledger does not hold is `unknown_job` with `next`, and a
/// finished job's result is its outcome from disk.
#[tokio::test]
async fn with_no_daemon_a_job_is_answered_from_the_ledger() {
    let s = session("ledger");
    ledger(
        &s,
        &[
            row(1, "waiting", None),
            row(
                2,
                "done",
                Some(json!({ "outcome": "success", "payload": { "n": 1 } })),
            ),
        ],
    );
    let frontend = Frontend::agent("test").unwrap();
    let Job::Absent { persisted, next } = frontend.job(1).await.unwrap() else {
        panic!("a live answer with no daemon")
    };
    assert_eq!(persisted.state, "waiting");
    assert!(next.contains("acq auth check"), "{next}");

    let fault = frontend.job(9).await.unwrap_err();
    assert!(matches!(fault, Fault::NoJobOnDisk { id: 9, .. }), "{fault}");
    assert_eq!(fault.kind(), "unknown_job");
    assert!(fault.fields()["next"].is_string());

    // the ledger's result carries the job's times in the keys a live
    // one does (C165, C45), each with its words; a row with no start or
    // finish recorded has neither
    // its age said at the harness's one instant, this process's now
    let result = frontend.result(2).await.unwrap();
    assert_eq!(
        serde_json::to_value(&result).unwrap(),
        json!({ "job_id": 2, "account": "Alice#1234", "outcome": "success", "payload": { "n": 1 },
                "submitted_at": 1_700_000_000,
                "submitted_at_age": acquisition_store::age::ago(harness::now(), Some(1_700_000_000)) })
    );
    let fault = frontend.result(1).await.unwrap_err();
    assert!(matches!(fault, Fault::Unfinished { id: 1, .. }), "{fault}");
    assert_eq!(fault.kind(), "wrong_state");

    // and an observer spawned nothing
    assert!(matches!(frontend.observe().await, Ok(None)));
}

/// C45: with no daemon the queue is the ledger's: `jobs` lists the open
/// rows as the last daemon left them (two waiting, one a child, and one
/// recorded running; a finished and a cancelled row left out), their bulk
/// columns unread, and `daemon` counts them, the picture's age the newest
/// write of any row; neither spawns, and a world with no ledger yet is
/// `persisted: null`, not an empty queue.
#[tokio::test]
async fn with_no_daemon_the_queue_and_its_counts_are_the_ledgers() {
    let s = session("queue");
    let frontend = Frontend::agent("test").unwrap();
    assert_eq!(
        serde_json::to_value(frontend.jobs(ListState::All, false).await.unwrap()).unwrap(),
        json!({ "running": false, "persisted": null })
    );
    ledger(
        &s,
        &[
            JobRow {
                updated_at: 1_700_000_010,
                ..row(1, "waiting", None)
            },
            JobRow {
                updated_at: 1_700_000_030,
                ..row(2, "running", None)
            },
            JobRow {
                parent: Some(2),
                updated_at: 1_700_000_020,
                ..row(3, "waiting", None)
            },
            JobRow {
                updated_at: 1_700_000_005,
                ..row(
                    4,
                    "done",
                    Some(json!({ "outcome": "success", "payload": {} })),
                )
            },
            JobRow {
                updated_at: 1_700_000_040,
                ..row(5, "cancelled", None)
            },
        ],
    );
    let jobs = serde_json::to_value(frontend.jobs(ListState::All, false).await.unwrap()).unwrap();
    assert_eq!(jobs["running"], json!(false), "{jobs}");
    assert_eq!(
        jobs["persisted"]["written_at"],
        json!(1_700_000_040),
        "{jobs}"
    );
    let listed = jobs["persisted"]["jobs"].as_array().unwrap();
    let ids: Vec<u64> = listed.iter().map(|j| j["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [1, 2, 3], "{jobs}");
    assert_eq!(listed[1]["state"], "running");
    assert_eq!(listed[2]["parent"], 2);
    assert_eq!(listed[0]["params"]["id"], "tab1");
    assert!(
        listed[0].get("deferred").is_none(),
        "bulk columns are not read: {jobs}"
    );

    // the ledger's age in words (C53) is made at the answer's time, the
    // harness's one instant
    let report = serde_json::to_value(frontend.daemon().await.unwrap()).unwrap();
    assert_eq!(
        report,
        json!({
            "running": false,
            "persisted": { "waiting": 2, "recorded_running": 1, "written_at": 1_700_000_040,
                           "written_at_age": acquisition_store::age::ago(harness::now(), Some(1_700_000_040)) }
        })
    );
    assert!(matches!(frontend.observe().await, Ok(None)));
}

// ---- the apply flow over the mock (C38, C111, C23) -----------------------

/// The plan of pc Standard's tabs older than an hour, compiled now.
fn hour_plan(opened: &Opened) -> RefreshPlan {
    let hour = json!({ "tabs": {}, "older_than": 3_600 });
    let asked = requested(&opened.account, hour, None);
    opened.compile_requested(&asked, harness::now()).unwrap()
}

/// The account's item `i1`, held or not, priced by hand at `amount` chaos
/// over the price that stands: a write of the intent alone.
fn price(account: &Account, amount: &str) {
    let mut opened = account.open().expect("the stores");
    pricing::set(
        &opened.facts,
        &mut opened.intent,
        "item/i1",
        "exact",
        Some(amount),
        Some("chaos"),
        Expect::Current,
        &acquisition_store::Provenance::via("test"),
        account.selector(),
    )
    .expect("the price");
}

/// The refresh request `request` of pc Standard, as a surface's JSON
/// gives it, its place left unnamed.
fn requested(account: &Account, request: serde_json::Value, budget: Option<u64>) -> Requested {
    let words = serde_json::from_value(request).unwrap();
    let budget = budget.and_then(std::num::NonZeroU64::new);
    account.requested(None, None, words, budget).unwrap()
}

/// The tabs of pc Standard an hour old or never fetched, the pages of its
/// map and unique tabs with them: a request whose first round, over a
/// league listed and not fetched, reveals the second's.
fn paged(account: &Account) -> Requested {
    let request = json!({ "tabs": {}, "pages": true, "older_than": 3_600 });
    requested(account, request, None)
}

/// How many requests the first plan of `asked` holds now.
fn planned(opened: &Opened, asked: &Requested) -> usize {
    let plan = opened.compile_requested(asked, harness::now()).unwrap();
    plan.actions.len()
}

/// `asked` begun as a click begins it, over the account opened read-only.
async fn begun(account: &Account, asked: &Requested) -> Round {
    let opened = account.open_read_only().unwrap();
    let first = opened.round_requested(asked, &Sent::default()).unwrap();
    let (After::Next(plan) | After::Spent(plan) | After::Done(plan)) = &first;
    opened.begin(asked.clone(), plan).await.unwrap()
}

/// A click on Update in the league `league` of `realm`.
fn update_in<'a>(realm: &'a str, league: &'a str) -> Result<Click<'a>, Fault> {
    Ok(Click::Command {
        realm,
        league,
        command: Command::Update,
    })
}

/// `asked` applied as its command applies it, round after round: the plan
/// each round sent, and what ended it.
async fn run(opened: &mut Opened, asked: &Requested) -> (Vec<RefreshPlan>, After) {
    let mut slot = None;
    let mut sent = Sent::default();
    let mut rounds = Vec::new();
    loop {
        let plan = match opened.round_requested(asked, &sent).unwrap() {
            After::Next(plan) => plan,
            end => return (rounds, end),
        };
        let applied = opened.apply_next(&plan, &mut slot, &mut sent).await;
        let Apply::Submitted(submitted) = applied.unwrap() else {
            panic!("a round sent nothing: {plan:?}")
        };
        let client = slot.as_mut().expect("the submit's connection");
        let landed = opened.landed(client, submitted, None, None);
        let landed = landed.await.unwrap();
        assert!(
            matches!(landed.result.outcome, Outcome::Success { .. }),
            "{landed:?}"
        );
        assert_eq!(landed.remaining_requests, None, "its rounds say it");
        rounds.push(plan);
    }
}

/// The map tabs of the mock's pc Standard, as they are fetched.
const MAP_TABS: [&str; 2] = ["/stash/Standard/maps", "/stash/Standard/mape"];

/// The paths GGG was asked for past the first `before` sends, in order.
fn asked_for(s: &Session, before: usize) -> Vec<String> {
    let sends = harness::sends(&s.base).into_iter().skip(before);
    let gets = sends.filter(|send| send.method == "GET");
    gets.map(|send| send.path).collect()
}

/// C240, a command's budget over its rounds: on a league never listed a
/// budget of 3 sends the listing and two tabs, over two rounds and no
/// request twice, and says what is left; the command its end offers is the
/// one that was run, and run again it sends two tabs it had not.
#[tokio::test]
async fn c240_a_budget_bounds_a_requests_rounds_and_the_same_command_goes_on() {
    let s = session("request-budget");
    let (knob, journal) = harness::journal_on(&s.base);
    let env = [(knob, journal.as_str())];
    let _daemon = start_daemon_in_process_with(&s, &acqd_built(), &env).await;
    let frontend = Frontend::agent("test").expect("the scratch environment");
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let mut opened = account.open().unwrap();
    let words = serde_json::from_value(json!({ "tabs": {} })).unwrap();
    let three = std::num::NonZeroU64::new(3);
    let standard = Some("Standard");
    let asked = account
        .requested(Some(Realm::Pc), standard, words, three)
        .unwrap();

    let before = harness::sends(&s.base).len();
    let (rounds, end) = run(&mut opened, &asked).await;
    let sizes: Vec<usize> = rounds.iter().map(|plan| plan.actions.len()).collect();
    assert_eq!(sizes, [1, 2], "the listing, then what it revealed");
    let first = asked_for(&s, before);
    assert_eq!(first.len(), 3, "{first:?}");
    assert_eq!(first[0], "/stash/Standard");
    assert_ne!(first[1], first[2]);
    let After::Spent(left) = end else {
        panic!("the budget is not spent: {end:?}")
    };
    assert!(left.logical_requests > 0, "{left:?}");

    let selector = account.selector();
    let ways = onward::requested(&asked, left.logical_requests, &[], selector);
    let [
        (
            Way::Refresh {
                asked: offered,
                plan: false,
                ..
            },
            _,
        ),
    ] = &ways[..]
    else {
        panic!("{ways:?}")
    };
    assert_eq!(**offered, asked);
    let before = harness::sends(&s.base).len();
    run(&mut opened, offered).await;
    let second = asked_for(&s, before);
    assert_eq!(second.len(), 3, "{second:?}");
    assert_eq!(second[0], "/stash/Standard");
    assert!(
        second[1..].iter().all(|path| !first.contains(path)),
        "{first:?} then {second:?}"
    );
}

/// C240: a request's age sends nothing the second time, and its pages are
/// sent where it asks for them, each on record, none a second time by an
/// age.
#[tokio::test]
async fn c240_a_request_runs_by_age_and_pages() {
    let s = session("request-age");
    let (knob, journal) = harness::journal_on(&s.base);
    let (_daemon, frontend, mut opened, client) = world_with(&s, &[(knob, &journal)]).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let hour = |tabs: serde_json::Value, pages: bool| json!({ "tabs": tabs, "pages": pages, "older_than": 3_600 });
    let maps = json!({ "type": "MapStash" });
    let asked = requested(&account, hour(maps.clone(), false), None);
    assert_eq!(asked.league, "Standard");
    let before = harness::sends(&s.base).len();
    let (rounds, end) = run(&mut opened, &asked).await;
    assert_eq!(rounds.len(), 1);
    assert_eq!(asked_for(&s, before), MAP_TABS);
    let After::Done(end) = end else {
        panic!("{end:?}")
    };
    let revealed: u64 = end.pages_left_out.iter().map(|tab| tab.pages).sum();
    assert!(revealed > 0, "{end:?}");

    let before = harness::sends(&s.base).len();
    let (rounds, _) = run(&mut opened, &asked).await;
    assert!(rounds.is_empty(), "sent the second time: {rounds:?}");
    assert_eq!(asked_for(&s, before), [""; 0]);

    let pages = requested(&account, hour(maps, true), None);
    let (rounds, end) = run(&mut opened, &pages).await;
    let sent = asked_for(&s, before);
    assert_eq!(sent.len() as u64, revealed, "{sent:?}");
    let a_page = |path: &String| {
        MAP_TABS
            .iter()
            .any(|tab| path.starts_with(&format!("{tab}/")))
    };
    assert!(sent.iter().all(a_page), "alone, its tab fresh: {sent:?}");
    assert_eq!(rounds.len(), 1);
    assert!(matches!(end, After::Done(_)), "{end:?}");
}

/// C240 and C38: a request's plan compiled for review sends nothing and
/// submits no job; its document applied as a file is one round, exactly as
/// it was reviewed; applied again it is spent, sends nothing and is not
/// compiled again.
#[tokio::test]
async fn c240_a_reviewed_request_is_applied_as_one_round_and_once() {
    let s = session("request-file");
    let (knob, journal) = harness::journal_on(&s.base);
    let (_daemon, frontend, mut opened, mut client) = world_with(&s, &[(knob, &journal)]).await;
    let account = frontend.account(None).unwrap();
    let asked = requested(
        &account,
        json!({ "tabs": { "type": "MapStash" }, "pages": true }),
        None,
    );
    let before = harness::sends(&s.base).len();
    let jobs = every(&mut client, ListState::All).await.unwrap().len();
    let planned = opened.plan_requested(&asked).await.unwrap();
    assert!(planned.plan.quote.is_some(), "{:?}", planned.quote_note);
    assert_eq!(asked_for(&s, before), [""; 0]);
    assert_eq!(
        every(&mut client, ListState::All).await.unwrap().len(),
        jobs
    );

    let document = serde_json::to_value(&planned).unwrap();
    let plan = read_plan(&document).unwrap().plan;
    let mut slot = None;
    let Apply::Submitted(submitted) = opened.apply(&plan, &mut slot).await.unwrap() else {
        panic!("the file sent nothing")
    };
    opened
        .landed(&mut client, submitted, None, None)
        .await
        .unwrap();
    let sent = asked_for(&s, before);
    assert_eq!(sent, [&["/stash/Standard"], &MAP_TABS[..]].concat());

    let again = opened.apply(&plan, &mut slot).await.unwrap();
    let Apply::Spent { spent, .. } = &again else {
        panic!("{again:?}")
    };
    assert_eq!(spent.len(), plan.actions.len());
    assert_eq!(asked_for(&s, before), sent, "the pages it revealed are not");
}

/// C111: a plan whose every request a queued apply holds is spent with
/// the job named.
#[tokio::test]
async fn a_plan_held_whole_by_a_queued_job_names_it() {
    let s = session("held");
    let (_daemon, _frontend, mut opened, _client) = world(&s).await;
    let plan = hour_plan(&opened);
    let mut slot = None;
    let first = opened.apply(&plan, &mut slot).await.unwrap();
    let Apply::Submitted(submitted) = first else {
        panic!("{first:?}")
    };
    let again = opened.apply(&plan, &mut slot).await.unwrap();
    let Apply::Spent { spent, note, .. } = &again else {
        panic!("{again:?}")
    };
    assert_eq!(spent.len(), plan.actions.len(), "{again:?}");
    assert!(
        note.contains(&format!("job {}", submitted.job_id)),
        "{note}"
    );
}

// ---- one round of a refresh, read by a frontend that does not wait (C232) --

/// The sends a [`world`]'s setup takes (the login's three and the stash
/// listing): a daemon started under this ceiling halts on the listing's
/// send, and every job after it waits (C25), held whole.
const SETUP_SENDS: &str = "4";

/// Those of them that are the login's.
const LOGIN_SENDS: usize = 3;

/// A spelling for a fault's words with no command of any surface's: a
/// way is never spelled, and a person's act is said without the line
/// that takes it, whose shell and world vary by run.
struct Plain;

impl acquisition_verbs::ways::Spelling for Plain {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        // the one way a round's own text names (a refresh found)
        matches!(way, acquisition_verbs::refusal::Way::Refresh { .. }).then(|| "Update".into())
    }

    fn field(&self, _: &acquisition_verbs::ways::Field) -> Option<String> {
        Some("the league".into())
    }

    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            Act::ResumeJob { .. } => "a daemon started resumes it".into(),
            _ => " (a person's act)".into(),
        }
    }
}

/// The daemon's halt, as its status says it.
async fn halt(client: &mut Client) -> Option<String> {
    match client
        .request(&acquisition_protocol::protocol::Request::DaemonStatus {})
        .await
        .expect("the status")
    {
        acquisition_protocol::protocol::Response::DaemonStatus { rails, .. } => rails.halted,
        other => panic!("{other:?}"),
    }
}

/// Wait until job `id` holds its `children` requests whole: every child
/// listed and waiting, none sent, the parent running for them. The stage
/// a held round is read in, asserted before it is read.
async fn held(client: &mut Client, id: u64, children: usize) {
    let deadline = Instant::now() + harness::HANG;
    loop {
        let jobs = harness::every_job(client).await;
        let parent = jobs
            .iter()
            .find(|job| job.id == id)
            .expect("the round's job");
        let kids: Vec<_> = jobs.iter().filter(|job| job.parent == Some(id)).collect();
        assert!(
            kids.iter()
                .all(|job| job.state == acquisition_protocol::job::JobState::Waiting),
            "a child of job {id} moved under the halt: {kids:?}"
        );
        if kids.len() == children {
            assert_eq!(
                parent.state,
                acquisition_protocol::job::JobState::Running,
                "{parent:?}"
            );
            return;
        }
        assert!(Instant::now() < deadline, "job {id} did not fan out");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Stop the daemon running and wait until none answers.
async fn stopped(frontend: &Frontend) {
    Client::stop_any()
        .await
        .expect("a stop")
        .expect("a daemon acknowledged it");
    let deadline = Instant::now() + harness::HANG;
    while !matches!(frontend.observe().await, Ok(None)) {
        assert!(Instant::now() < deadline, "the daemon did not stop");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Read `round` until it is over, each reading without a fault.
async fn to_its_end(round: &mut Round) -> RoundDocument {
    let deadline = Instant::now() + harness::HANG;
    loop {
        round.read().await;
        let said = round.document(&Plain);
        assert_eq!(said.fault, None, "{said:?}");
        if !said.open {
            return said;
        }
        assert_eq!(said.again, Some(1), "{said:?}");
        assert!(Instant::now() < deadline, "the round did not end: {said:?}");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// C232: a refresh over an account it opens read-only lands as `acq
/// refresh` does: submitted, read while open, then the job's report and
/// this submitter's landing (the changes, and after a success what its
/// budget left), and nothing more to read.
#[tokio::test]
async fn a_round_over_a_read_only_account_lands() {
    let s = session("round-lands");
    let (_daemon, frontend, _opened, client) = world(&s).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let asked = requested(&account, json!({ "tabs": {} }), Some(3));
    let mut round = begun(&account, &asked).await;
    let started = round.document(&Plain);
    let id = started.job_id.expect("the round submitted its plan");
    assert_eq!(
        (started.open, started.again),
        (true, Some(1)),
        "{started:?}"
    );
    assert!(
        started.applied.contains(&format!("job {id}")),
        "{started:?}"
    );

    let end = to_its_end(&mut round).await;
    assert_eq!(end.job_id, Some(id), "{end:?}");
    assert_eq!(end.again, None, "{end:?}");
    assert!(end.progress.is_some() && end.report.is_some(), "{end:?}");
    let landed = end.landed.as_deref().expect("the landing");
    assert_eq!(
        landed.lines().count(),
        2,
        "the changes, then what is left: {end:?}"
    );
    assert!(
        landed.ends_with(", the budget of 3 requests spent"),
        "{end:?}"
    );
    let result = frontend.result(id).await.unwrap();
    assert!(
        matches!(result.outcome, Outcome::Success { .. }),
        "{result:?}"
    );
}

/// C111 and C232: while a first round's job holds its requests, a second
/// round is spent, names the first's job and has none of its own; its
/// Stop stops nothing, the first's job open as it was.
#[tokio::test]
async fn a_second_round_while_the_first_holds_its_requests_is_spent_and_stops_nothing() {
    let s = session("round-spent");
    let (_daemon, frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the setup met the ceiling"
    );
    let account = frontend.account(None).unwrap();
    let asked = paged(&account);
    let requests = planned(&opened, &asked);
    let mut first = begun(&account, &asked).await;
    let id = first
        .document(&Plain)
        .job_id
        .expect("the first round submitted");
    held(&mut client, id, requests).await;
    first.read().await;
    let reading = first.document(&Plain);
    assert!(reading.open && reading.fault.is_none(), "{reading:?}");

    let mut second = begun(&account, &asked).await;
    let spent = second.document(&Plain);
    assert_eq!(
        (spent.job_id, spent.open, spent.again),
        (None, false, None),
        "{spent:?}"
    );
    assert!(spent.applied.contains(&format!("job {id}")), "{spent:?}");
    second.stop().await;
    assert_eq!(second.document(&Plain), spent);
    held(&mut client, id, requests).await;
}

/// C232: a refresh to its end goes on past its first round, to the pages
/// its map and unique tabs reveal, and ends where every fact is stale as
/// it lands, each of its requests sent once: its age is nothing, and the daemon's one instant, which its facts are stamped with, is a
/// minute before this process's.
#[tokio::test]
async fn a_refresh_to_its_end_sends_what_each_round_reveals_and_each_request_once() {
    let s = session("round-to-end");
    let (knob, journal) = harness::journal_on(&s.base);
    let earlier = (harness::now() - 60).to_string();
    let env = [(knob, journal.as_str()), ("ACQ_NOW", &earlier)];
    let (_daemon, frontend, _opened, client) = world_with(&s, &env).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let whatever_its_age = json!({ "tabs": {}, "pages": true, "older_than": 0 });
    let asked = requested(&account, whatever_its_age, None);
    let before = harness::sends(&s.base).len();
    let mut round = begun(&account, &asked).await;
    let first = round.job_id().expect("the refresh submitted its plan");
    let end = to_its_end(&mut round).await;
    assert_ne!(end.job_id, Some(first), "it went on: {end:?}");
    assert!(round.is_of(first), "{end:?}");

    let mut sent: Vec<String> = harness::sends(&s.base)
        .into_iter()
        .skip(before)
        .filter(|send| send.method == "GET")
        .map(|send| send.path)
        .collect();
    let all = sent.len();
    sent.sort();
    sent.dedup();
    assert_eq!(sent.len(), all, "a request sent twice: {sent:?}");
    for path in [
        "/stash/Standard",
        "/stash/Standard/cur1",
        "/stash/Standard/maps",
        "/stash/Standard/maps/m001",
        "/stash/Standard/uniq/u003",
    ] {
        assert!(sent.iter().any(|sent| sent == path), "{path}: {sent:?}");
    }
}

/// C111 and C232: a refresh to its end counts as sent what it submitted
/// alone, so a request another job holds is still its to send.
#[tokio::test]
async fn a_request_another_job_holds_is_not_sent_by_a_refresh_to_its_end() {
    let s = session("round-unsent");
    let (_daemon, frontend, mut opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the setup met the ceiling"
    );
    let account = opened.account.clone();
    let asked = requested(&account, json!({ "tabs": {} }), None);
    let mut sent = Sent::default();
    let After::Next(plan) = opened.round_requested(&asked, &sent).unwrap() else {
        panic!("nothing to send")
    };
    let held = plan.actions.last().expect("a plan of several requests");
    let (kind, params) = held.job();
    submit(&frontend, &mut client, kind, params, 0, None)
        .await
        .expect("another's job");

    let applied = opened
        .apply_next(&plan, &mut Some(client), &mut sent)
        .await
        .unwrap();
    let Apply::Submitted(submitted) = applied else {
        panic!("{applied:?}")
    };
    assert_eq!(submitted.requests, plan.actions.len() - 1);
    assert_eq!(sent.unsent(&plan).collect::<Vec<_>>(), [held]);
    let After::Next(next) = opened.round_requested(&asked, &sent).unwrap() else {
        panic!("the refresh is not at its end")
    };
    assert!(next.actions.contains(held), "{next:?}");
}

/// C232: a refresh to its end says how it ended beside what its rounds
/// changed: why its last apply submitted nothing, another job holding all
/// the first round revealed, in the words of that apply made alone.
#[tokio::test]
async fn a_refresh_to_its_end_says_why_its_last_apply_submitted_nothing() {
    let s = session("round-ends");
    // the setup's sends and the first round's, as the round's golden has it
    let (_daemon, frontend, _opened, client) = world_with(&s, &[("ACQ_MAX_SENDS", "12")]).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let landed = async |id: u64| {
        let deadline = Instant::now() + harness::HANG;
        while !matches!(
            frontend.result(id).await.map(|result| result.outcome),
            Ok(Outcome::Success { .. })
        ) {
            assert!(Instant::now() < deadline, "job {id} did not land");
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };

    let asked = paged(&account);
    let mut round = begun(&account, &asked).await;
    let first = round.job_id().expect("the refresh submitted");
    landed(first).await;
    let others = begun(&account, &asked).await;
    let holder = others
        .job_id()
        .expect("another's apply of what it revealed");
    let alone = begun(&account, &asked).await;
    let why = alone.document(&Plain).applied;
    assert!(why.contains(&format!("job {holder}")), "{why}");
    round.read().await;
    let end = round.document(&Plain);
    assert_eq!(
        (end.open, end.job_id, end.fault.as_deref()),
        (false, Some(first), None),
        "{end:?}"
    );
    let said = end.landed.expect("its end");
    let (changes, last) = said.split_once('\n').expect("the changes, then the end");
    assert!(changes.starts_with("changed: +"), "{said}");
    assert_eq!(last, why);
}

/// C232 (Stop is `acq cancel` of the round's job): a round whose job
/// reads open is stopped and ends cancelled, its end said; a round
/// stopped after its end contacts nothing and says its end again. A
/// refresh to its end is stopped in a later round by an earlier round's
/// job, and no round follows.
#[tokio::test]
async fn a_stopped_round_ends_cancelled_and_one_stopped_after_its_end_says_its_end() {
    let s = session("round-stop");
    let (_daemon, frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the setup met the ceiling"
    );
    let account = frontend.account(None).unwrap();
    let asked = paged(&account);
    let requests = planned(&opened, &asked);
    let mut round = begun(&account, &asked).await;
    let id = round.document(&Plain).job_id.expect("the round submitted");
    held(&mut client, id, requests).await;
    round.read().await;
    assert!(round.document(&Plain).open, "{:?}", round.document(&Plain));
    let children = |job: Job| serde_json::to_value(job).unwrap()["children"].clone();
    let counted = |waiting: usize, cancelled: usize| {
        json!({ "total": requests, "done": 0, "failed": 0, "cancelled": cancelled,
                "skipped": 0, "running": 0, "waiting": waiting })
    };
    assert_eq!(
        children(frontend.job(id).await.unwrap()),
        counted(requests, 0),
        "a parent's document counts its children"
    );
    assert!(children(frontend.job(id + 1).await.unwrap()).is_null());

    round.stop().await;
    assert_eq!(
        children(frontend.job(id).await.unwrap()),
        counted(0, requests)
    );
    let end = round.document(&Plain);
    assert_eq!(
        (end.open, end.again, end.fault.as_deref()),
        (false, None, None),
        "{end:?}"
    );
    assert!(end.report.is_some() && end.landed.is_some(), "{end:?}");
    let result = frontend.result(id).await.unwrap();
    // the document says it too, from the daemon and from the ledger; a
    // request of the refresh, cancelled with it, does not
    let kept = |result: &acquisition_verbs::JobResult| {
        serde_json::to_value(result).unwrap()["kept"].clone()
    };
    let on_disk = frontend.result_on_disk(id).unwrap();
    assert!(
        kept(&result)
            .as_str()
            .is_some_and(|said| said.starts_with("what had arrived is kept")),
        "{result:?}"
    );
    assert_eq!(kept(&on_disk), kept(&result));
    assert!(kept(&frontend.result(id + 1).await.unwrap()).is_null());
    assert!(matches!(result.outcome, Outcome::Cancelled), "{result:?}");

    round.stop().await;
    assert_eq!(round.document(&Plain), end);

    // a daemon that lets the login and one round through, no more: its
    // requests, and the limiter's first look at the characters' policy
    stopped(&frontend).await;
    let update = Requested::whole(Realm::Pc, "Standard", Some(Age::OlderThan(86_400)));
    let ceiling = (LOGIN_SENDS + planned(&opened, &update) + 1).to_string();
    let _again =
        start_daemon_in_process_with(&s, &acqd_built(), &[("ACQ_MAX_SENDS", &ceiling)]).await;
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    let mut shown = account.refreshes().unwrap();
    shown
        .click(update_in("pc", "Standard"))
        .await
        .expect("the click");
    let own = |shown: &Refreshes| shown.document(&Plain).round.expect("the refresh");
    let first = own(&shown).job_id.expect("the refresh submitted");
    let deadline = Instant::now() + harness::HANG;
    while own(&shown).job_id == Some(first) {
        assert!(
            own(&shown).open && Instant::now() < deadline,
            "no later round"
        );
        shown.read().await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let later = own(&shown).job_id.expect("the later round's job");
    assert!(!shown.stop(id).await, "a job of no refresh shown");
    assert!(shown.stop(first).await, "a page that shows the first round");
    let end = own(&shown);
    assert_eq!((end.open, end.job_id), (false, Some(later)), "{end:?}");
    let result = frontend.result(later).await.unwrap();
    assert!(matches!(result.outcome, Outcome::Cancelled), "{result:?}");
}

/// C45 (the ledger answers) and C27: with the daemon stopped and the
/// round's job unfinished, a reading says the ledger's words and the
/// round stays open, read again in five seconds, so a daemon that is
/// being replaced loses it nothing: once one runs again, a reading has no
/// fault. A daemon still gone a poll later ends the round, and an absence
/// a daemon has answered since counts toward none. A daemon after that
/// changes nothing of a round that is over.
#[tokio::test]
async fn a_round_outlives_a_daemon_absent_once_and_ends_where_it_stays_gone() {
    let s = session("round-ledger");
    let (_daemon, frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the setup met the ceiling"
    );
    let account = frontend.account(None).unwrap();
    let asked = Requested::whole(Realm::Pc, "Standard", Some(Age::OlderThan(86_400)));
    let requests = planned(&opened, &asked);
    let mut round = begun(&account, &asked).await;
    let id = round.document(&Plain).job_id.expect("the round submitted");
    held(&mut client, id, requests).await;
    round.read().await;
    assert!(round.document(&Plain).open, "{:?}", round.document(&Plain));
    drop(client);
    stopped(&frontend).await;
    let unfinished = match frontend.result_on_disk(id) {
        Err(fault @ Fault::Unfinished { .. }) => fault,
        other => panic!(
            "the ledger holds job {id} finished: {:?}",
            other.map(|r| r.outcome)
        ),
    };

    round.read().await;
    let said = round.document(&Plain);
    assert_eq!((said.open, said.again), (true, Some(5)), "{said:?}");
    assert_eq!(
        said.fault,
        Some(acquisition_verbs::ways::fault_words(&unfinished, &Plain))
    );

    // a daemon that sends nothing, so the job it goes on with stays open
    let held_whole = [("ACQ_MAX_SENDS", "0")];
    let again = start_daemon_in_process_with(&s, &acqd_built(), &held_whole).await;
    round.read().await;
    let said = round.document(&Plain);
    assert_eq!((said.open, said.fault.as_deref()), (true, None), "{said:?}");

    stopped(&frontend).await;
    drop(again);
    past_a_poll().await;
    round.read().await;
    let said = round.document(&Plain);
    assert_eq!((said.open, said.again), (true, Some(5)), "{said:?}");
    past_a_poll().await;
    round.read().await;
    let over = round.document(&Plain);
    assert_eq!((over.open, over.again), (false, None), "{over:?}");
    assert_eq!(over.progress, said.progress, "the last line stands");
    assert!(
        over.fault
            .as_deref()
            .is_some_and(|said| said.contains("choose Standard (Path of Exile 1) and click Update")),
        "{over:?}"
    );

    let _again = start_daemon_in_process_with(&s, &acqd_built(), &held_whole).await;
    round.read().await;
    round.stop().await;
    assert_eq!(round.document(&Plain), over, "a round that is over");
    held(&mut frontend.connect().await.unwrap(), id, requests).await;
}

/// Wait until a reading now is a poll after any before it.
async fn past_a_poll() {
    tokio::time::sleep(Duration::from_millis(600)).await;
}

/// C45: a round whose job ended, then whose daemon stopped before the
/// round read it, has its end from the ledger at its first reading; and
/// the daemon after it answers for that job from the record with no
/// children, whose jobs it does not list.
#[tokio::test]
async fn a_round_whose_job_ended_before_its_daemon_stopped_reads_its_end_from_the_ledger() {
    let s = session("round-ended");
    let (_daemon, frontend, _opened, mut client) = world(&s).await;
    let account = frontend.account(None).unwrap();
    let asked = requested(&account, json!({ "tabs": {} }), None);
    let mut round = begun(&account, &asked).await;
    let id = round.document(&Plain).job_id.expect("the round submitted");
    let outcome = wait(&mut client, id, None, None).await.expect("the apply");
    assert!(matches!(outcome, Outcome::Success { .. }), "{outcome:?}");
    drop(client);
    stopped(&frontend).await;

    round.read().await;
    let end = round.document(&Plain);
    assert_eq!(
        (end.open, end.again, end.fault.as_deref()),
        (false, None, None),
        "{end:?}"
    );
    assert!(end.report.is_some() && end.landed.is_some(), "{end:?}");
    // counted by its end, though no reading saw one of its requests done
    let Outcome::Success { payload } = &outcome else {
        unreachable!("a success")
    };
    let done = format!("Done: {} downloaded.", payload["children"]["done"]);
    let says = end.says.as_deref().unwrap_or_default();
    assert!(says.starts_with(&done), "{done} {end:?}");

    let _again = start_daemon_in_process(&s, &acqd_built()).await;
    let job = frontend.job(id).await.expect("the record's job");
    assert!(
        matches!(&job, Job::Live { job, children: None } if job.state == acquisition_protocol::job::JobState::Done),
        "{job:?}"
    );
}

/// C58 (the realm above the league): a word that names no realm is
/// refused in the sentence every frontend's reader says, kind `refused`,
/// before anything is opened or any daemon started.
#[tokio::test]
async fn a_click_refuses_a_word_that_names_no_realm() {
    let _s = session("round-realm");
    let frontend = Frontend::agent("test").unwrap();
    acquisition_store::Index::load(&frontend.dir())
        .unwrap()
        .record_login("Alice#1234", "u-r", false, 1)
        .unwrap();
    let account = frontend.account(None).unwrap();
    account.open().expect("the files");
    let mut shown = account.refreshes().unwrap();
    let fault = shown.click(update_in("ps5", "Standard")).await.unwrap_err();
    assert_eq!(fault.kind(), "refused", "{fault}");
    assert_eq!(
        fault.to_string(),
        acquisition_verbs::realm("ps5").unwrap_err()
    );
    assert!(matches!(frontend.observe().await, Ok(None)), "no daemon");
}

/// C3 and C233: a round that is over contacts no daemon, so one whose
/// idle exit is a few seconds leaves by that exit while the round is read
/// and stopped again and again, each reading the same end. A round that
/// kept reaching it would hold it past any deadline; one whose reading
/// broke it would leave it by another way than its idle exit.
#[tokio::test]
async fn a_daemon_exits_idle_while_a_round_that_is_over_is_read() {
    let s = session("round-idle");
    let (mut daemon, frontend, _opened, client) =
        world_with(&s, &[("ACQ_IDLE_SHUTDOWN", "3")]).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let asked = requested(&account, json!({ "tabs": {} }), None);
    let mut round = begun(&account, &asked).await;
    let end = to_its_end(&mut round).await;
    exits_idle(&s, &mut daemon, async || {
        round.read().await;
        round.stop().await;
        assert_eq!(round.document(&Plain), end);
    })
    .await;
}

/// Read by `reading` again and again, `daemon` exits by its idle exit,
/// after at least one reading while it ran.
async fn exits_idle(s: &Session, daemon: &mut Proc, mut reading: impl AsyncFnMut()) {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut readings = 0;
    let exit = loop {
        let running = daemon.0.try_wait().unwrap().is_none();
        reading().await;
        if running {
            readings += 1;
        } else if readings > 0 {
            break daemon.0.try_wait().unwrap().expect("the daemon's exit");
        }
        assert!(readings > 0, "the daemon left before anything was read");
        assert!(
            Instant::now() < deadline,
            "the daemon did not exit idle while a frontend that watches nothing was read"
        );
        tokio::time::sleep(Duration::from_millis(250)).await;
    };
    let log = daemon_log(&s.base.join("logs")).expect("the daemon wrote its log");
    let said = std::fs::read_to_string(&log).unwrap_or_default();
    assert_eq!(exit.code(), Some(0), "the daemon left by its exit:\n{said}");
    assert!(
        said.contains("idle timeout; exiting"),
        "the daemon left by its idle exit:\n{said}"
    );
}

// ---- a window's login (C13, C232, C233) -------------------------------------

/// [`Plain`], on a surface with a login of its own, as the window spells it.
struct SignsIn;

impl acquisition_verbs::ways::Spelling for SignsIn {
    fn way(&self, way: &acquisition_verbs::refusal::Way) -> Option<String> {
        Plain.way(way)
    }
    fn field(&self, field: &acquisition_verbs::ways::Field) -> Option<String> {
        Plain.field(field)
    }
    fn act(&self, act: &acquisition_verbs::ways::Act<'_>) -> String {
        use acquisition_verbs::ways::Act;
        match act {
            Act::FirstLogin { .. } | Act::LoginAgain { .. } => " — click Sign in".into(),
            _ => Plain.act(act),
        }
    }
    fn login(&self) -> Option<String> {
        Some("click Sign in".into())
    }
}

/// A click on Sign in, its link handed to an opener that says `handed`:
/// the link, handed once.
async fn sign_in(login: &mut SignIn, handed: Option<bool>) -> String {
    let mut links = Vec::new();
    login
        .start(|link| {
            links.push(link.to_string());
            handed
        })
        .await
        .expect("a login started");
    assert_eq!(links.len(), 1, "{links:?}");
    links.remove(0)
}

/// The login read until it is over, by a window that `shows` an account
/// or none: the account it answers for the window to stand in.
async fn login_over(login: &mut SignIn, shows: Option<&Account>) -> Option<WindowAccount> {
    let deadline = Instant::now() + harness::HANG;
    loop {
        let stands = login.read(shows).await;
        if !login.pending() {
            return stands;
        }
        assert!(Instant::now() < deadline, "the login did not end");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Why a window with no account named opens on Sign in.
fn on_sign_in(window: &Frontend) -> String {
    match window.window_opens(None) {
        Opens::OnSignIn(NoAccount::Refused(refused)) => panic!("it was refused: {refused}"),
        Opens::OnSignIn(why) => why.words(&SignsIn),
        Opens::In(stands) => panic!("it opened in {}", stands.account.username()),
    }
}

/// What no server gives back, in the files of `account`: an item its tab
/// held at one fetch and not at the next, and a price set on it. Answered
/// as [`history`] reads them.
fn a_history(account: &Account) -> (serde_json::Value, serde_json::Value) {
    use acquisition_plan::pricing;
    let opened = account.open().expect("the account's files");
    let mut facts = acquisition_store::FactsWriter::open(&account.facts_path()).expect("the facts");
    let tab = |items: serde_json::Value| json!({ "stash": { "id": "t1", "name": "One", "type": "PremiumStash", "items": items } });
    let ring = json!({ "id": "i1", "name": "", "typeLine": "Iron Ring", "baseType": "Iron Ring",
        "frameType": 0, "identified": true, "ilvl": 1, "x": 0, "y": 0 });
    let listing =
        json!({ "stashes": [{ "id": "t1", "name": "One", "type": "PremiumStash", "index": 0 }] });
    let (realm, league) = ("pc".to_string(), "Standard".to_string());
    let listed = acquisition_store::Endpoint::Stashes {
        realm: realm.clone(),
        league: league.clone(),
    };
    let fetched = acquisition_store::Endpoint::Stash {
        realm,
        league,
        id: "t1".into(),
        sub: None,
    };
    let at = harness::now() - 60;
    for (endpoint, body, at) in [
        (&listed, listing, at),
        (&fetched, tab(json!([ring])), at + 1),
        (&fetched, tab(json!([])), at + 2),
    ] {
        facts
            .record(endpoint, &json!({ "league": "Standard" }), 200, &body, at)
            .expect("a landing");
    }
    drop(facts);
    let mut intent = opened.intent;
    pricing::set(
        &opened.facts,
        &mut intent,
        "item/i1",
        "exact",
        Some("5"),
        Some("chaos"),
        Expect::Create,
        &acquisition_store::Provenance::via("test"),
        account.selector(),
    )
    .expect("the price");
    let told = history(account);
    assert!(told.0["removed_at"].is_i64(), "{told:?}");
    told
}

/// The item and the price [`a_history`] left, as the account's files hold
/// them now.
fn history(account: &Account) -> (serde_json::Value, serde_json::Value) {
    let opened = account.open_read_only().expect("the account's files");
    let item = opened.facts.item("i1").expect("a read").expect("the item");
    let intent = opened.intent.list(None, None).expect("a read");
    (
        json!({ "first_seen": item.first_seen, "removed_at": item.removed_at, "json": item.json }),
        json!(intent.rows),
    )
}

/// A window's login at each state, and why a window opens on Sign in, one
/// golden (`tests/fixtures/login.txt`), through the window's door from a
/// world with no account. A window opens on Sign in over a store with no
/// account or several, where none was named, and over an account whose
/// login ended with no frontend left to make its files: nothing is written, and every
/// other reader is refused as before. Over an account with its files it
/// opens in it. A login: waiting, its link handed to a browser, to none
/// that started and to none at all; denied in the browser; signed in,
/// which answers the account to a window that shows none, its files made;
/// signed in as the account the window shows, which reads the same, and as
/// another, neither answering one; where the account's files do not open,
/// which answers none; waiting on a daemon that stopped; signed in as
/// another account under the name of the one the window shows, told apart
/// by their ids (C210); and past the daemon's deadline. A click while one
/// waits starts and opens nothing. Between them, one of two accounts
/// forgotten (C237), whose answer is in the golden too: a window with none
/// named then opens in the other, and the forgotten one's history and
/// price are what they were once it signs in again. Regenerate with
/// `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-verbs --test
/// daemon a_windows_login_at_each_state`, then read the diff.
#[tokio::test]
async fn a_windows_login_at_each_state() {
    let s = session("login-golden");
    let _daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let window = window_door();
    let mut opens: Vec<(&str, String)> = Vec::new();
    let store = window.dir().display().to_string();
    opens.push((
        "opened over no account",
        on_sign_in(&window).replace(&store, "<store>"),
    ));
    match window.window_opens(Some("alice")) {
        Opens::OnSignIn(NoAccount::Refused(Fault::UnknownAccount { selector, known })) => {
            assert_eq!((selector.as_str(), known.len()), ("alice", 0));
        }
        Opens::OnSignIn(other) => panic!("an account named that no store holds: {other:?}"),
        Opens::In(_) => panic!("it opened in an account no store holds"),
    }

    // a login whose page is approved with no frontend left to end it
    let mut client = window.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    drop(client);
    opens.push((
        "opened over an account with no file of prices",
        on_sign_in(&window),
    ));
    let refused = window.account(None).unwrap().open_read_only().err();
    assert!(
        matches!(
            refused,
            Some(Fault::NotMadeYet {
                file: Unmade::Intent,
                ..
            })
        ),
        "opening the window made the file, or a reader is refused no more: {refused:?}"
    );

    let mut login = window.sign_in();
    assert_eq!(login.document(&SignsIn), None);
    let mut states: Vec<(&str, SignInDocument)> = Vec::new();
    let said = |login: &SignIn, link: &str| {
        let mut said = login.document(&SignsIn).expect("a login to say");
        if let Some(shown) = &mut said.link {
            assert!(shown.contains(link), "{shown}");
            *shown = shown.replace(link, "<link>");
        }
        said
    };

    let link = sign_in(&mut login, Some(true)).await;
    states.push(("waiting", said(&login, &link)));
    login
        .start(|again| panic!("a second login was started: {again}"))
        .await
        .expect("the one that waits stands");
    assert!(login.read(None).await.is_none());
    assert_eq!(said(&login, &link), states[0].1);
    harness::deny(&link);
    assert!(login_over(&mut login, None).await.is_none());
    states.push(("denied in the browser", said(&login, &link)));
    login.clear();
    assert_eq!(login.document(&SignsIn), None);

    let link = sign_in(&mut login, Some(false)).await;
    states.push(("waiting, no browser started", said(&login, &link)));
    harness::approve(&link, Some("alice"));
    let stands = login_over(&mut login, None).await.expect("the account");
    let alice = stands.account;
    assert_eq!(alice.username(), "alice");
    assert_eq!(stands.opened.account.username(), "alice");
    states.push(("signed in", said(&login, &link)));
    assert!(
        matches!(window.window_opens(None), Opens::In(stands) if stands.account.username() == "alice"),
        "the login made the file"
    );

    let link = sign_in(&mut login, None).await;
    states.push(("waiting, none opened", said(&login, &link)));
    harness::approve(&link, Some("alice"));
    assert!(login_over(&mut login, Some(&alice)).await.is_none());
    let plain = states.iter().find(|(name, _)| *name == "signed in");
    assert_eq!(plain.map(|(_, plain)| plain), Some(&said(&login, &link)));

    let link = sign_in(&mut login, Some(true)).await;
    harness::approve(&link, Some("bob"));
    assert!(login_over(&mut login, Some(&alice)).await.is_none());
    states.push(("signed in as another", said(&login, &link)));
    let bob = window.account(Some("bob")).unwrap();
    bob.open_read_only()
        .expect("bob's files, made by the login");
    // the forget's command names the machine's world in its shell, and a
    // shell that keeps what the command set has that said after it: the
    // table of acts holds the command's spelling, and the golden the line
    // it stands in
    let forget = window.act(acquisition_verbs::frontend::Act::Forget);
    let several = || {
        let words = on_sign_in(&window);
        let (said, line) = words.rsplit_once('\n').expect("the forget's own line");
        assert_eq!(line, forget);
        let parts: Vec<&str> = line.split('`').collect();
        let [before, _, after] = parts[..] else {
            panic!("one command: {line}");
        };
        let after = after.replace(", which leaves the variables it sets in that window", "");
        (said.to_string(), format!("{before}`<forget>`{after}"))
    };
    opens.push(("opened over several accounts", {
        let (said, line) = several();
        assert!(
            said.contains("alice, bob") && said.ends_with("click Sign in"),
            "{said}"
        );
        assert!(line.starts_with("to stop listing an account"), "{line}");
        format!("{said}\n{line}")
    }));

    // bob forgotten, the facts holding an item its tab's listing no longer
    // does and the intent a price, neither of which a login makes
    let told = a_history(&bob);
    let mut client = window.connect().await.expect("the daemon");
    let forgot = acquisition_verbs::login::forget(&bob, &mut client)
        .await
        .expect("the forget");
    drop(client);
    let bobs = [
        bob.facts_path(),
        acquisition_store::annotations_path(&window.dir(), bob.id().unwrap()),
    ];
    assert_eq!(
        [&forgot.kept.facts, &forgot.kept.intent],
        [&Some(bobs[0].clone()), &Some(bobs[1].clone())]
    );
    assert_eq!(forgot.forgot.uuid, bob.id().unwrap());
    let mut forgot = serde_json::to_value(&forgot).expect("a document");
    forgot["forgot"]["uuid"] = json!("<bob's id>");
    forgot["kept"] = json!({ "facts": "<bob's facts>", "intent": "<bob's intent>" });
    assert!(
        matches!(window.window_opens(None), Opens::In(stands) if stands.account.username() == "alice"),
        "one account is left to pick"
    );
    assert!(
        matches!(
            window.account(Some("bob")),
            Err(Fault::UnknownAccount { .. })
        ),
        "bob is listed no more"
    );
    assert_eq!(
        history(&bob),
        told,
        "the forget left bob's files as they were"
    );
    let link = sign_in(&mut login, Some(true)).await;
    harness::approve(&link, Some("bob"));
    assert!(login_over(&mut login, Some(&alice)).await.is_none());
    let bob = window.account(Some("bob")).expect("listed again");
    assert_eq!(history(&bob), told, "the login is over the files bob had");

    // the files of the account that signs in not opening: who signed in,
    // and that the window shows another, are said all the same
    let world = bob.facts_path().parent().expect("the world").to_path_buf();
    let file = acquisition_store::annotations_path(&world, bob.id().unwrap());
    for left in acquisition_store::backup::standing(&file) {
        std::fs::remove_file(left).expect("removing the file");
    }
    opens.push((
        "opened over several accounts, one with no file of prices",
        {
            let (said, line) = several();
            format!("{said}\n{line}")
        },
    ));
    std::fs::write(&file, [b'x'; 4096]).expect("a file that is no store");
    for (name, shows) in [
        ("signed in, its files not opened", None),
        ("signed in as another, its files not opened", Some(&alice)),
    ] {
        let link = sign_in(&mut login, Some(true)).await;
        harness::approve(&link, Some("bob"));
        assert!(login_over(&mut login, shows).await.is_none(), "{name}");
        states.push((name, said(&login, &link)));
    }

    let link = sign_in(&mut login, Some(true)).await;
    stopped(&window).await;
    assert!(login_over(&mut login, None).await.is_none());
    states.push(("the daemon stopped", said(&login, &link)));

    // an account another login left under the name of the next to sign in
    acquisition_store::Index::load(&world)
        .and_then(|mut index| index.record_login("carol", "u-twin", false, harness::now()))
        .expect("the first of the two");
    let twin = window.account(Some("u-twin")).expect("known by its id");
    let _again = start_daemon_in_process(&s, &acqd_built()).await;
    let link = sign_in(&mut login, Some(true)).await;
    harness::approve(&link, Some("carol"));
    assert!(login_over(&mut login, Some(&twin)).await.is_none());
    states.push((
        "signed in as another of the shown one's name",
        said(&login, &link),
    ));
    assert!(
        matches!(
            window.window_opens(Some("carol")),
            Opens::OnSignIn(NoAccount::Refused(Fault::AmbiguousAccount { .. }))
        ),
        "a name two accounts have is refused"
    );
    stopped(&window).await;

    let _hasty =
        start_daemon_in_process_with(&s, &acqd_built(), &[("ACQ_LOGIN_WITHIN", "0")]).await;
    let link = sign_in(&mut login, Some(true)).await;
    assert!(login_over(&mut login, None).await.is_none());
    states.push(("past the daemon's deadline", said(&login, &link)));

    // the facts a reader must find, so a blind regeneration fails
    let doc = |name: &str| &states.iter().find(|(n, _)| *n == name).unwrap().1;
    let ended = |name: &str| doc(name).ended.as_deref().unwrap_or_default();
    assert!(opens[0].1.contains("click Sign in"));
    assert!(opens[1].1.contains("of alice were not found") && opens[1].1.contains("empty"));
    let lost = &opens[3].1;
    assert!(
        lost.contains("of bob were not found") && !lost.contains("of alice"),
        "{lost}"
    );
    for (name, user, another, opened) in [
        ("signed in", "alice", false, true),
        ("signed in as another", "bob", true, true),
        ("signed in, its files not opened", "bob", false, false),
        (
            "signed in as another, its files not opened",
            "bob",
            true,
            false,
        ),
        (
            "signed in as another of the shown one's name",
            "carol",
            true,
            true,
        ),
    ] {
        let ended = ended(name);
        let note = doc(name).note.as_deref().unwrap_or_default();
        assert!(ended.contains(&format!("{user} signed in")), "{name}");
        assert_eq!(ended.contains("still shows"), another, "{name}: {ended}");
        assert_eq!(note.contains("was not opened"), !opened, "{name}: {note}");
        assert_eq!(note.contains("click Sign in again"), !opened, "{name}");
        assert!(!note.contains("run the command"), "{name}: {note}");
    }
    for name in ["denied in the browser", "past the daemon's deadline"] {
        assert!(ended(name).contains("start the sign-in again"), "{name}");
    }
    for (name, said) in &states {
        let waits = name.starts_with("waiting");
        assert_eq!(
            (said.pending, said.link.is_some(), said.again.is_some()),
            (waits, waits, waits),
            "{name}: {said:?}"
        );
        let whole = serde_json::to_string(said).unwrap();
        assert!(!whole.contains("acq auth"), "{name}: {whole}");
    }
    let opens = opens.iter().map(|(name, words)| (name, words.clone()));
    let states = states
        .iter()
        .map(|(name, said)| (name, serde_json::to_string_pretty(said).unwrap()));
    let actual: String = opens
        .chain(states)
        .chain([(&"forgotten", serde_json::to_string_pretty(&forgot).unwrap())])
        .map(|(name, said)| format!("== {name} ==\n{said}\n"))
        .collect();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/login.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    harness::same_text(
        &expected,
        &actual,
        "crates/acquisition-verbs/tests/fixtures/login.txt",
        "ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-verbs --test daemon a_windows_login_at_each_state",
    );
}

/// C233 and C3: a login nobody finishes, read at its pace by a window
/// that stands open, ends by the daemon's own deadline; from then on no
/// reading contacts the daemon, and it exits idle.
#[tokio::test]
async fn a_daemon_exits_idle_while_a_window_whose_login_was_abandoned_is_read() {
    let s = session("login-idle");
    let env = [("ACQ_IDLE_SHUTDOWN", "3"), ("ACQ_LOGIN_WITHIN", "1")];
    let mut daemon = start_daemon_in_process_with(&s, &acqd_built(), &env).await;
    let mut login = window_door().sign_in();
    sign_in(&mut login, Some(true)).await;
    exits_idle(&s, &mut daemon, async || {
        assert!(login.read(None).await.is_none());
    })
    .await;
    assert!(!login.pending(), "the login outlived its daemon");
}

/// C143: where the daemon's refusals name the terminal's command to sign
/// in, a window shows its own way in that command's place: three from a
/// daemon with no session, as the daemon says them. For those a mock is
/// not brought to (a refresh token refused) the daemon's source is read,
/// and what is found is the command written whole on one line: one split
/// across lines, or made of parts, is not.
#[tokio::test]
async fn a_daemon_text_that_names_the_login_is_spelled() {
    let s = session("login-spelled");
    let _daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let window = window_door();
    let mut client = window.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    let id = window.account(None).unwrap().id().unwrap().to_string();
    drop(client);
    // a daemon again, with no session of the account it knows
    stopped(&window).await;
    let _again = start_daemon_in_process(&s, &acqd_built()).await;
    let mut client = window.connect().await.expect("the daemon");
    let mut texts = Vec::new();
    for request in [
        Request::AuthCheck { account: None },
        Request::AuthCheck {
            account: Some(id.clone()),
        },
        Request::Submit {
            kind: "stashes".into(),
            params: json!({ "realm": "pc", "league": "Standard" }),
            priority: 0,
            submitted_by: "test".into(),
            account: Some(id),
        },
    ] {
        match client.request(&request).await.expect("an answer") {
            Response::Error { message, .. } => texts.push((format!("{request:?}"), message)),
            other => panic!("{request:?} answered {other:?}"),
        }
    }
    for (from, text) in &texts {
        let spelled = login_spelled(text, &SignsIn);
        assert!(
            spelled.contains("click Sign in") && !spelled.contains("acq auth"),
            "{from}: {text:?} reads {spelled:?}"
        );
        assert_eq!(&login_spelled(text, &Plain), text, "whole elsewhere");
    }

    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../acquisition-daemon/src");
    let mut dirs = vec![source];
    let mut named = 0;
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("the daemon's source") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "tests") {
                    dirs.push(path);
                }
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a source file");
            let lines = text.lines().enumerate().filter(|(_, line)| {
                !line.trim_start().starts_with("//") && line.contains("acq auth")
            });
            for (at, line) in lines {
                // the logout's own command is no login
                let line = line.replace("acq auth logout", "");
                if !line.contains("acq auth") {
                    continue;
                }
                named += 1;
                let spelled = login_spelled(&line, &SignsIn);
                assert!(
                    !spelled.contains("acq auth"),
                    "{}:{} names the login's command in a form a window would show: {line}",
                    path.display(),
                    at + 1
                );
            }
        }
    }
    assert!(named > 0, "the daemon names the command nowhere");
}

// ---- the refreshes a window shows, those started elsewhere too (C233) ------

/// An apply of two of the mock's tabs in Standard, submitted as `account`
/// as another frontend submits one, and held whole: its id.
async fn elsewhere(frontend: &Frontend, client: &mut Client, account: &str) -> u64 {
    let tab = |id: &str| json!({ "kind": "stash", "params": { "league": "Standard", "realm": "pc", "id": id } });
    let jobs = json!({ "jobs": [tab("cur1"), tab("dump")] });
    let id = submit(frontend, client, "apply", jobs, 0, Some(account))
        .await
        .expect("the apply");
    held(client, id, 2).await;
    id
}

/// A response recorded in the facts of `opened`'s account, as one landing.
fn landing(opened: &Opened) {
    acquisition_store::FactsWriter::open(&opened.account.facts_path())
        .expect("the facts")
        .record(
            &acquisition_store::Endpoint::Stashes {
                realm: "pc".into(),
                league: "Hardcore".into(),
            },
            &json!({ "league": "Hardcore" }),
            200,
            &json!({ "stashes": [] }),
            harness::now(),
        )
        .expect("a landing");
}

/// No refresh started elsewhere ([`others`]).
const NONE: Vec<u64> = Vec::new();

/// The jobs of the refreshes started elsewhere that `shown` shows.
fn others(shown: &Refreshes) -> Vec<u64> {
    let said = shown.document(&Plain).others;
    said.iter().filter_map(|round| round.job_id).collect()
}

/// C233, each of the times a window looks for a refresh started
/// elsewhere, and none beside them: at its first reading; once the facts
/// move; and at each reading while it watches one. A reading at another
/// time, though a refresh is open and intent was written since, finds
/// nothing. Another account's is never shown, and is not stopped.
#[tokio::test]
async fn a_refresh_started_elsewhere_is_found_at_a_windows_moments_and_at_no_other() {
    let s = session("others-found");
    // the setup's sends, and a second login's two
    let (_daemon, frontend, opened, mut client) = world_with(&s, &[("ACQ_MAX_SENDS", "6")]).await;
    let account = opened.account.clone();
    let alice = account.id().expect("her id").to_string();
    login_in_process(&mut client, Some("bob")).await;
    assert!(halt(&mut client).await.is_some(), "the ceiling was met");
    let bob = frontend.account(Some("bob")).unwrap();
    let bobs = elsewhere(&frontend, &mut client, bob.id().unwrap()).await;

    let mut shown = account.refreshes().unwrap();
    shown.read().await;
    assert_eq!(others(&shown), NONE, "another account's is not shown");
    assert_eq!(shown.document(&Plain).again, None);

    let first = elsewhere(&frontend, &mut client, &alice).await;
    price(&account, "1");
    shown.read().await;
    assert_eq!(others(&shown), NONE, "the facts did not move");
    landing(&opened);
    shown.read().await;
    assert_eq!(others(&shown), [first], "the facts moved");
    assert_eq!(shown.document(&Plain).again, Some(1));

    let second = elsewhere(&frontend, &mut client, &alice).await;
    shown.read().await;
    assert_eq!(others(&shown), [first, second], "the first was watched");

    let mut opening = account.refreshes().unwrap();
    opening.read().await;
    assert_eq!(others(&opening), [first, second], "as the window opens");

    assert!(!opening.stop(bobs).await, "a job not shown");
    held(&mut client, bobs, 2).await;
}

/// C232 and C233: a click on Update shows a refresh started elsewhere,
/// whether the click is accepted or refused, and never the window's own
/// round as one. Stop ends one started elsewhere as it does the window's;
/// dismissed or not by a click on it, it stands while it is open, and is
/// gone once it is over; an accepted click clears one that is over too.
#[tokio::test]
async fn a_click_shows_a_refresh_started_elsewhere_which_is_stopped_dismissed_and_cleared() {
    let s = session("others-click");
    let (_daemon, frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    let account = opened.account.clone();
    let alice = account.id().expect("her id").to_string();
    let mut shown = account.refreshes().unwrap();
    shown.read().await;
    let first = elsewhere(&frontend, &mut client, &alice).await;

    let refused = shown.click(Ok(Click::Offer(1))).await.unwrap_err();
    assert_eq!(refused.kind(), "refused", "{refused:?}");
    let said = shown.document(&Plain);
    assert!(said.round.is_none(), "{said:?}");
    assert_eq!(others(&shown), [first], "a click refused");

    shown.dismiss(first);
    assert_eq!(others(&shown), [first], "an open one stands");
    assert!(shown.stop(first).await);
    let end = shown.document(&Plain);
    assert_eq!(
        (end.others[0].open, end.again),
        (false, None),
        "stopped: {end:?}"
    );
    let result = frontend.result(first).await.unwrap();
    assert!(matches!(result.outcome, Outcome::Cancelled), "{result:?}");
    shown.dismiss(first);
    assert_eq!(others(&shown), NONE, "dismissed");

    let second = elsewhere(&frontend, &mut client, &alice).await;
    let third = elsewhere(&frontend, &mut client, &alice).await;
    landing(&opened);
    shown.read().await;
    assert!(shown.stop(second).await);
    shown
        .click(update_in("pc", "Standard"))
        .await
        .expect("the click");
    let said = shown.document(&Plain);
    let own = said.round.and_then(|round| round.job_id).expect("a round");
    assert_eq!(others(&shown), [third], "the one over is cleared");

    // the window's own round open: a click starts nothing
    shown
        .click(update_in("pc", "Standard"))
        .await
        .expect("the click");
    let said = shown.document(&Plain);
    assert_eq!(said.round.and_then(|round| round.job_id), Some(own));
}

/// C232: an offer's click starts what was offered where its count stands,
/// and ends the offer. While that refresh is open every click is answered
/// by it: nothing more is started, and nothing offered.
#[tokio::test]
async fn an_offers_click_starts_it_and_an_open_refresh_answers_every_click() {
    let s = session("offer-click");
    let (_daemon, _frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    let mut shown = opened.account.refreshes().unwrap();
    let pages = || {
        Ok(Click::Command {
            realm: "pc",
            league: "Standard",
            command: Command::Place {
                id: "maps",
                fetch: Fetch::Pages,
            },
        })
    };
    assert!(shown.click(pages()).await.unwrap());
    let said = shown.document(&Plain);
    let offer = said.offers.first().cloned().expect("the offer");
    assert_eq!((offer.requests, said.round), (2, None), "{offer:?}");

    assert!(shown.click(Ok(Click::Offer(offer.number))).await.unwrap());
    let said = shown.document(&Plain);
    let own = said.round.and_then(|round| round.job_id).expect("a round");
    assert_eq!(said.offers, vec![]);
    // the league's list, and the tab
    held(&mut client, own, 2).await;
    let download = Click::Command {
        realm: "pc",
        league: "Standard",
        command: Command::Download,
    };
    let clicks = [update_in("pc", "Standard"), pages(), Ok(download)];
    for click in clicks {
        assert!(!shown.click(click).await.unwrap(), "answered by its own");
        let said = shown.document(&Plain);
        assert_eq!(said.round.and_then(|round| round.job_id), Some(own));
        assert_eq!((said.offers, said.others), (vec![], vec![]));
    }

    // stopped, it names the button on the tab's row, its offer gone
    assert!(shown.stop(own).await);
    let said = shown.document(&Plain);
    assert_eq!(said.offers, vec![]);
    assert_eq!(
        said.round.and_then(|round| round.says).as_deref(),
        Some("Stopped: 0 of 2 done. What arrived is kept: click Refresh on its row to go on.")
    );
}

/// C232 and C233: with the daemon stopped under the window's own round and
/// a refresh started elsewhere, readings end both and start no daemon. A
/// click then starts one, as any click does; it goes on with both, and
/// each is shown once, as a refresh the window did not start, beside the
/// click's own answer. A daemon started elsewhere is found as the facts
/// move, and the same comes of it with no click.
#[tokio::test]
async fn refreshes_whose_daemon_stopped_are_shown_again_once_one_goes_on_with_them() {
    let s = session("others-stopped");
    let (_daemon, frontend, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    let account = opened.account.clone();
    let alice = account.id().expect("her id").to_string();
    let theirs = elsewhere(&frontend, &mut client, &alice).await;
    let mut shown = account.refreshes().unwrap();
    shown
        .click(update_in("pc", "Standard"))
        .await
        .expect("the click");
    let own = |shown: &Refreshes| shown.document(&Plain).round.and_then(|round| round.job_id);
    let mine = own(&shown).expect("a round");
    assert_eq!(others(&shown), [theirs]);
    drop(client);
    // each daemon after this one sends nothing, a click's too
    s.set_knob("ACQ_MAX_SENDS", Some("0"));

    let gone = async |shown: &mut Refreshes| {
        stopped(&frontend).await;
        shown.read().await;
        assert_eq!(shown.document(&Plain).again, Some(5), "absent once");
        past_a_poll().await;
        shown.read().await;
        let said = shown.document(&Plain);
        let open = said.round.iter().chain(&said.others).any(|r| r.open);
        assert_eq!((open, said.again), (false, None), "{said:?}");
        landing(&opened);
        shown.read().await;
        assert_eq!(shown.document(&Plain), said, "no daemon to look at");
        assert!(
            matches!(frontend.observe().await, Ok(None)),
            "a reading started a daemon"
        );
    };
    gone(&mut shown).await;
    assert_eq!((own(&shown), others(&shown)), (Some(mine), vec![theirs]));

    let open = |shown: &Refreshes| {
        let said = shown.document(&Plain).others;
        said.iter().all(|r| r.open && r.fault.is_none())
    };
    shown
        .click(update_in("pc", "Standard"))
        .await
        .expect("the click");
    let said = shown.document(&Plain).round.expect("the click's answer");
    assert!(
        said.job_id.is_none() && said.applied.contains(&format!("in jobs {theirs}, {mine}")),
        "{said:?}"
    );
    assert_eq!(shown.document(&Plain).offers, vec![], "held, not empty");
    assert_eq!(others(&shown), [theirs, mine]);
    assert!(open(&shown), "{:?}", shown.document(&Plain));

    gone(&mut shown).await;
    let _again = start_daemon_in_process_with(&s, &acqd_built(), &[("ACQ_MAX_SENDS", "0")]).await;
    shown.read().await;
    assert!(!open(&shown), "the facts did not move");
    landing(&opened);
    shown.read().await;
    assert_eq!(others(&shown), [theirs, mine]);
    assert!(open(&shown), "{:?}", shown.document(&Plain));
}

/// C232: a refresh the window did not start is read to its end and never
/// gone on with, though its league has more to fetch by then: no apply but
/// the terminal's is on the daemon's list. The window's own, which does go
/// on, is
/// `a_stopped_round_ends_cancelled_and_one_stopped_after_its_end_says_its_end`.
#[tokio::test]
async fn a_refresh_started_elsewhere_is_read_to_its_end_and_never_gone_on_with() {
    let s = session("others-end");
    let (_daemon, frontend, opened, mut client) = world(&s).await;
    let account = opened.account.clone();
    let alice = account.id().expect("her id").to_string();
    // several sends, each 200 ms after the one before, so it is open as
    // the window first reads; the maps' pages are what is left to send
    let tab = |id: &str| json!({ "kind": "stash", "params": { "league": "Standard", "realm": "pc", "id": id } });
    let tabs = ["cur1", "dump", "old1", "old2", "maps"].map(tab);
    let jobs = json!({ "jobs": tabs });
    let theirs = submit(&frontend, &mut client, "apply", jobs, 0, Some(&alice))
        .await
        .expect("the apply");
    let mut shown = account.refreshes().unwrap();
    shown.read().await;
    assert_eq!(others(&shown), [theirs], "found while it was open");
    let deadline = Instant::now() + harness::HANG;
    while shown.document(&Plain).again.is_some() {
        assert!(Instant::now() < deadline, "it did not end");
        tokio::time::sleep(Duration::from_millis(50)).await;
        shown.read().await;
    }
    shown.read().await;
    assert!(
        planned(&opened, &paged(&account)) > 0,
        "nothing was left to go on to"
    );
    let applies: Vec<u64> = harness::every_job(&mut client)
        .await
        .iter()
        .filter(|job| job.kind == "apply")
        .map(|job| job.id)
        .collect();
    assert_eq!(applies, [theirs]);
}

/// C3 and C233: a window that watches no refresh never keeps a daemon
/// from its idle exit: one whose idle exit is a few seconds leaves by it
/// while the window is read again and again and intent is written before
/// each reading.
#[tokio::test]
async fn a_daemon_exits_idle_while_a_window_that_watches_nothing_is_read() {
    let s = session("others-idle");
    let (mut daemon, _frontend, opened, client) =
        world_with(&s, &[("ACQ_IDLE_SHUTDOWN", "3")]).await;
    drop(client);
    let mut shown = opened.account.refreshes().unwrap();
    let mut amount = 0;
    exits_idle(&s, &mut daemon, async || {
        amount += 1;
        price(&opened.account, &amount.to_string());
        shown.read().await;
        assert_eq!(others(&shown), NONE);
    })
    .await;
}

/// An apply of `children` fetches of the mock's tab `dump`, as
/// `audits/simpler-daemon-2026-12/memory-run.py` submits one, and the
/// wait until it holds them whole: every child listed and the parent
/// running for them.
async fn fanned_out(frontend: &Frontend, client: &mut Client, children: usize) -> u64 {
    let jobs = vec![json!({ "kind": "stash", "params": { "id": "dump" } }); children];
    let id = submit(frontend, client, "apply", json!({ "jobs": jobs }), 0, None)
        .await
        .expect("the apply");
    let deadline = Instant::now() + harness::HANG;
    loop {
        let every = harness::every_job(client).await;
        let listed = every.iter().filter(|job| job.parent == Some(id)).count();
        let parent = every.iter().find(|job| job.id == id).expect("the apply");
        if listed == children && parent.state == acquisition_protocol::job::JobState::Running {
            return id;
        }
        assert!(Instant::now() < deadline, "job {id} did not fan out");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Twenty readings of the open job `id` as `Round::read` makes one, a
/// connection each through `frontend`'s door, its progress line made,
/// stranded where the daemon is `halted`: the median and the largest in
/// milliseconds; then the bytes of its status and of the list's rows one
/// reading pages through, newest first until a page reaches below it, as
/// JSON, and how many rows, summed over the reading's walks of the list:
/// one, and a second where the daemon is halted, to see the job
/// stranded.
async fn twenty_readings(frontend: &Frontend, id: u64, halted: bool) -> String {
    let mut took = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        let mut client = frontend
            .observe()
            .await
            .expect("an observation")
            .expect("the daemon");
        let mut line = None;
        let mut keep = |p: &acquisition_verbs::jobs::Progress| {
            line = Some(acquisition_verbs::words::progress_line(p, harness::now()));
        };
        let read = acquisition_verbs::jobs::reading(&mut client, id, Some(&mut keep))
            .await
            .expect("a reading");
        drop(client);
        took.push(started.elapsed().as_secs_f64() * 1000.0);
        assert!(
            read.outcome.is_none() && read.stranded.is_some() == halted && line.is_some(),
            "job {id} is open and its daemon halted only where said: {read:?}"
        );
    }
    took.sort_by(f64::total_cmp);
    let median = (took[9] + took[10]) / 2.0;
    let largest = took[19];
    let mut client = frontend
        .observe()
        .await
        .expect("an observation")
        .expect("the daemon");
    let status = serde_json::to_vec(&client.status(id).await.expect("the status"))
        .expect("JSON")
        .len();
    let (mut rows, mut bytes, mut after) = (0, 0, None);
    loop {
        let list = acquisition_protocol::protocol::Request::List {
            state: ListState::All,
            limit: acquisition_protocol::protocol::LIST_LIMIT_MAX,
            after,
        };
        let (page, next) = match client.request(&list).await.expect("a page") {
            acquisition_protocol::protocol::Response::Jobs { jobs, next, .. } => (jobs, next),
            other => panic!("{other:?}"),
        };
        rows += page.len();
        bytes += page
            .iter()
            .map(|job| serde_json::to_vec(job).expect("JSON").len())
            .sum::<usize>();
        match next {
            Some(next) if page.last().is_none_or(|job| job.id >= id) => after = Some(next),
            _ => break,
        }
    }
    let walks = if halted { 2 } else { 1 };
    let (bytes, rows) = (bytes * walks, rows * walks);
    format!("{median:>8.1} {largest:>8.1} {status:>10} {bytes:>10} {rows:>6}")
}

/// A window's door over the session's world, beside the build's `acqd`,
/// as the desktop reads a round: each observation compares the `acqd`
/// beside the program with the one it opened beside (C233).
fn window_door() -> Frontend {
    harness::link_beside_this_test(&acqd_built());
    let window = Frontend::window("test").expect("the scratch environment");
    assert!(
        matches!(
            window.door,
            Door::Window {
                sibling: Beside::File(_)
            }
        ),
        "the window found no acqd beside it: {:?}",
        window.door
    );
    window
}

/// What one reading of a large refresh costs, which the desktop window
/// makes of an open round once a second (#578), through the window's
/// door as the desktop makes it: over the mock at GGG's pace, a parent
/// of 1,000 children, one of 3,000, and a parent of one child under
/// 5,000 newer jobs, each open, its children waiting their turn; then
/// the last shape under a daemon halted by its ceiling (C25), where a
/// reading pages the list again to see the job stranded. A measurement,
/// printed, run alone on the machine after `cargo build --workspace
/// --release`:
/// `cargo test --release -p acquisition-verbs --test daemon what_one_reading_of_a_large_refresh_costs -- --ignored --nocapture`.
/// It requires nothing of the numbers.
#[tokio::test]
#[ignore = "a measurement, printed: run by hand with --release --ignored --nocapture, alone on the machine"]
async fn what_one_reading_of_a_large_refresh_costs() {
    let s = session("reading");
    let (daemon, frontend, _opened, mut client) = world(&s).await;
    let window = window_door();
    let mut said = vec![format!(
        "{:<46} {:>8} {:>8} {:>10} {:>10} {:>6}",
        "shape", "median", "largest", "status B", "rows B", "rows"
    )];
    let thousand = fanned_out(&frontend, &mut client, 1_000).await;
    said.push(format!(
        "{:<46} {}",
        "a parent of 1,000 children",
        twenty_readings(&window, thousand, false).await
    ));
    let three = fanned_out(&frontend, &mut client, 3_000).await;
    said.push(format!(
        "{:<46} {}",
        "a parent of 3,000 children",
        twenty_readings(&window, three, false).await
    ));
    // its child waits behind the 4,000 before it
    let one = fanned_out(&frontend, &mut client, 1).await;
    fanned_out(&frontend, &mut client, 4_999).await;
    said.push(format!(
        "{:<46} {}",
        "a parent of one child under 5,000 newer jobs",
        twenty_readings(&window, one, false).await
    ));
    drop((client, daemon, s));

    // the setup's four sends (the login's three and the listing) are the
    // ceiling: the daemon halts on the last, and every job after waits
    let s = session("reading-halted");
    let (_daemon, frontend, _opened, mut client) = world_with(&s, &[("ACQ_MAX_SENDS", "4")]).await;
    let window = window_door();
    let one = fanned_out(&frontend, &mut client, 1).await;
    fanned_out(&frontend, &mut client, 4_999).await;
    said.push(format!(
        "{:<46} {}",
        "the same, its daemon halted",
        twenty_readings(&window, one, true).await
    ));
    println!(
        "one reading, twenty times (ms), and what one reading reads (bytes, as JSON; rows \
         summed over its walks of the list, two where the daemon is halted):"
    );
    for line in said {
        println!("{line}");
    }
}

/// The daemon log under `dir`, wherever the world's id put it.
fn daemon_log(dir: &Path) -> Option<std::path::PathBuf> {
    for entry in std::fs::read_dir(dir).ok()?.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = daemon_log(&path) {
                return Some(found);
            }
        } else if path.file_name().is_some_and(|n| n == "daemon.log") {
            return Some(path);
        }
    }
    None
}

/// Replace the session's `daemon` with a peer at its socket that answers
/// one connection's handshake as the daemon answered it, then each
/// request in turn with the next of `answers`: a response, or `None`,
/// which holds the connection and never answers. Past the last answer it
/// closes the connection.
async fn scripted(daemon: Proc, answers: Vec<Option<acquisition_protocol::protocol::Response>>) {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

    let world = World::observe().unwrap();
    let socket = world.socket_path().unwrap();
    let mut hello = serde_json::to_string(&acquisition_protocol::protocol::Bootstrap::Hello {
        version: acquisition_protocol::VERSION.to_string(),
        contract: acquisition_protocol::CONTRACT_REVISION.to_string(),
        world: world.name(),
    })
    .unwrap();
    hello.push('\n');
    // the setup's own bound: a daemon that never answers its handshake is
    // a failed setup, said as one, never a wait the runner ends
    let reply = tokio::time::timeout(harness::HANG, async {
        let stream = acquisition_client::endpoint::connect(&socket)
            .await
            .unwrap();
        let (read, mut write) = tokio::io::split(stream);
        write.write_all(hello.as_bytes()).await.unwrap();
        let mut reply = String::new();
        BufReader::new(read).read_line(&mut reply).await.unwrap();
        reply
    })
    .await
    .unwrap_or_else(|_| {
        panic!(
            "the scripted peer's setup: the session's daemon did not answer its handshake \
             within {:?}",
            harness::HANG
        )
    });
    drop(daemon);
    let mut listener = acquisition_client::endpoint::Listener::bind(&socket).unwrap();
    tokio::spawn(async move {
        let stream = listener.accept().await.unwrap();
        let (read, mut write) = tokio::io::split(stream);
        let mut lines = BufReader::new(read).lines();
        let _hello = lines.next_line().await.unwrap();
        write.write_all(reply.as_bytes()).await.unwrap();
        for answer in answers {
            let _asked = lines.next_line().await.unwrap();
            let Some(answer) = answer else {
                std::future::pending::<()>().await;
                return;
            };
            let mut line = serde_json::to_string(&answer).unwrap();
            line.push('\n');
            write.write_all(line.as_bytes()).await.unwrap();
        }
    });
}

/// A job's status as a daemon answers it: `kind` in `state`, submitted,
/// started and, where it ended, finished at the harness's now.
fn status_of(
    id: u64,
    kind: &str,
    state: acquisition_protocol::job::JobState,
) -> acquisition_protocol::protocol::Response {
    let at = harness::now();
    acquisition_protocol::protocol::Response::Status {
        job: acquisition_protocol::job::JobInfo {
            id,
            kind: kind.into(),
            state,
            priority: Default::default(),
            submitted_by: "test".into(),
            eta_seconds: None,
            parent: None,
            retries: 0,
            account: None,
            params: json!({}),
            times: acquisition_protocol::job::JobTimes {
                submitted_at: Some(at),
                started_at: Some(at),
                finished_at: state.is_terminal().then_some(at),
                ..Default::default()
            },
        },
    }
}

/// C4 and C165: a terminal reading's line, its times included, reaches
/// the wait's callback before the request for the outcome is sent, so a
/// result request that fails after it leaves the line drawn and returns
/// the failure.
#[tokio::test]
async fn a_wait_draws_the_last_line_before_a_result_request_that_fails() {
    let s = session("wait-last-line");
    let daemon = start_daemon_in_process(&s, &acqd_built()).await;
    scripted(
        daemon,
        vec![Some(status_of(
            7,
            "sleep",
            acquisition_protocol::job::JobState::Done,
        ))],
    )
    .await;
    let frontend = Frontend::agent("test").unwrap();
    let mut client = frontend.attach().await.expect("the peer");
    let mut lines = Vec::new();
    let mut kept = |p: &acquisition_verbs::Progress| {
        lines.push(acquisition_verbs::words::progress_line(p, harness::now()));
    };
    let fault = wait(&mut client, 7, Some(&mut kept), None)
        .await
        .expect_err("the result request met a closed connection");
    assert_eq!(fault.kind(), "transport", "{fault}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains("done") && lines[0].contains("finished 0s ago"),
        "{lines:?}"
    );
}

/// C233: a reading whose daemon answers the job and then stalls on its
/// own status is that reading's fault, in the stall's words: the round
/// stays open, read again in five seconds, and judges no halt from it.
#[tokio::test]
async fn a_rounds_reading_whose_daemon_stalls_on_its_status_says_the_stall() {
    let s = session("round-stall");
    let (daemon, frontend, _opened, client) = world(&s).await;
    drop(client);
    let account = frontend.account(None).unwrap();
    let mut round = begun(&account, &paged(&account)).await;
    let id = round.document(&Plain).job_id.expect("the round submitted");
    scripted(
        daemon,
        vec![
            Some(status_of(
                id,
                "apply",
                acquisition_protocol::job::JobState::Waiting,
            )),
            None,
        ],
    )
    .await;
    s.set_knob("ACQ_HELLO_WITHIN", Some("1"));

    round.read().await;
    let said = round.document(&Plain);
    assert_eq!((said.open, said.again), (true, Some(5)), "{said:?}");
    let fault = said.fault.as_deref().expect("the stall, said");
    assert!(fault.contains("its status"), "{said:?}");
    assert!(
        said.progress.is_some(),
        "the job's own line stands: {said:?}"
    );
}

/// C4 and C165: the wait hands its callback the terminal reading, the
/// line that says the job's times, before it returns the outcome.
#[tokio::test]
async fn the_wait_hands_its_callback_the_terminal_reading_before_its_end() {
    let s = session("wait-terminal");
    let _daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let frontend = Frontend::agent("test").unwrap();
    let mut client = frontend.connect().await.expect("the daemon");
    let id = submit(
        &frontend,
        &mut client,
        "sleep",
        json!({ "seconds": 0.0 }),
        0,
        None,
    )
    .await
    .expect("a submit");
    let mut readings = Vec::new();
    let mut kept = |p: &acquisition_verbs::Progress| readings.push(p.job.state);
    let outcome = wait(&mut client, id, Some(&mut kept), None).await.unwrap();
    assert!(matches!(outcome, Outcome::Success { .. }), "{outcome:?}");
    assert!(
        readings.last().is_some_and(|state| state.is_terminal()),
        "{readings:?}"
    );
}

/// C25: however soon a wait reads again, the two readings that end it on
/// a halt are half a second apart, so a job between its last answer and
/// its end is never called stranded.
#[tokio::test]
async fn a_wait_ends_on_a_halt_no_sooner_than_a_poll_after_its_first_reading() {
    let s = session("wait-halt");
    let ceiling = [("ACQ_MAX_SENDS", "1")];
    let _daemon = start_daemon_in_process_with(&s, &acqd_built(), &ceiling).await;
    let frontend = Frontend::agent("test").unwrap();
    let mut client = frontend.connect().await.expect("the daemon");
    // its route's opening send meets the ceiling, and it waits behind it
    let id = submit(&frontend, &mut client, "fetch", json!({}), 0, None)
        .await
        .expect("a submit");
    let deadline = Instant::now() + harness::HANG;
    while halt(&mut client).await.is_none() {
        assert!(Instant::now() < deadline, "the ceiling was never met");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let asked = Instant::now();
    let fault = wait(&mut client, id, None, None)
        .await
        .expect_err("the halt strands the job");
    assert_eq!(fault.kind(), "upstream", "{fault}");
    let took = asked.elapsed();
    assert!(took >= Duration::from_millis(500), "{took:?}");
}

/// Job `id` as the daemon lists it.
async fn listed(client: &mut Client, id: u64) -> acquisition_protocol::job::JobInfo {
    let every = harness::every_job(client).await;
    every.into_iter().find(|job| job.id == id).expect("the job")
}

/// The round's document at each state, one golden
/// (`tests/fixtures/round.txt`), over one daemon whose ceiling lets the
/// setup and a first round land and halts every send after: submitted;
/// landed; a held job read; a second round spent; the held round
/// stopped; a round over on the halt; a window's round read once the
/// `acqd` beside the window is another build's (C233, run from an
/// installation of its own, [`installed`]); the landed, the held and the
/// stopped as a window that did not start them shows them; a round whose daemon stopped
/// with its job unfinished, read once, and as two windows that did not
/// start it show it once the daemon stays gone, one that cannot name its
/// league; that round failed under a daemon with no session;
/// and an empty plan. Regenerate with `ACQ_UPDATE_FIXTURES=1
/// cargo nextest run -p acquisition-verbs --test daemon
/// the_rounds_document_at_each_state`, then read the diff.
#[tokio::test]
async fn the_rounds_document_at_each_state() {
    if !installed("the_rounds_document_at_each_state") {
        return;
    }
    let s = session("round-golden");
    // the setup's sends, and the first round's: its requests and the
    // limiter's first look at their policy
    let (_daemon, frontend, opened, mut client) = world_with(&s, &[("ACQ_MAX_SENDS", "12")]).await;
    assert_eq!(
        halt(&mut client).await,
        None,
        "the setup left the first round its sends"
    );
    let account = frontend.account(None).unwrap();
    let mut states: Vec<(&str, RoundDocument)> = Vec::new();

    // the league listed and its tabs fetched, their pages left
    let tabs = requested(&account, json!({ "tabs": {}, "older_than": 3_600 }), None);
    let asked = paged(&account);
    let mut first = begun(&account, &tabs).await;
    let a = first.document(&Plain);
    let a_id = a.job_id.expect("the first round submitted");
    states.push(("submitted", a));
    let end = to_its_end(&mut first).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the first round met the ceiling"
    );
    assert!(
        matches!(
            frontend.result(a_id).await.unwrap().outcome,
            Outcome::Success { .. }
        ),
        "the first round landed whole"
    );
    states.push(("landed", end));
    let mut seen = Round::found(&account, &listed(&mut client, a_id).await);
    states.push(("started elsewhere, landed", to_its_end(&mut seen).await));

    // what the first revealed, held whole under the halt
    let requests = planned(&opened, &asked);
    let mut held_round = begun(&account, &asked).await;
    let b_id = held_round
        .document(&Plain)
        .job_id
        .expect("the second round submitted");
    held(&mut client, b_id, requests).await;
    held_round.read().await;
    states.push(("open, read", held_round.document(&Plain)));
    let mut seen = Round::found(&account, &listed(&mut client, b_id).await);
    seen.read().await;
    states.push(("started elsewhere, open", seen.document(&Plain)));

    let mut spent = begun(&account, &asked).await;
    states.push(("spent", spent.document(&Plain)));
    spent.stop().await;
    assert_eq!(spent.document(&Plain), states.last().unwrap().1);

    held_round.stop().await;
    states.push(("stopped", held_round.document(&Plain)));
    seen.read().await;
    states.push(("started elsewhere, stopped", seen.document(&Plain)));

    let mut halted = begun(&account, &asked).await;
    let d_id = halted
        .document(&Plain)
        .job_id
        .expect("a round after the stop submitted");
    held(&mut client, d_id, requests).await;
    halted.read().await;
    assert!(
        halted.document(&Plain).open,
        "one stranded reading ends nothing"
    );
    tokio::time::sleep(Duration::from_millis(600)).await;
    halted.read().await;
    states.push(("over on the halt", halted.document(&Plain)));

    // the halted round's job freed, so the next submits: a window's,
    // read once the acqd beside it is another build's, and its job freed
    frontend.cancel(d_id).await.expect("the cancel");
    let window = Frontend::window("test").expect("the scratch environment");
    let mut stale = begun(&window.account(None).unwrap(), &asked).await;
    let w_id = stale
        .document(&Plain)
        .job_id
        .expect("the window's round submitted");
    held(&mut client, w_id, requests).await;
    stale.read().await;
    let update = Update::made();
    stale.read().await;
    states.push(("a window from before an update", stale.document(&Plain)));
    update.undo();
    frontend.cancel(w_id).await.expect("the cancel");
    let mut unfinished = begun(&account, &asked).await;
    let e_id = unfinished
        .document(&Plain)
        .job_id
        .expect("a round after the cancel submitted");
    held(&mut client, e_id, requests).await;
    unfinished.read().await;
    let job = listed(&mut client, e_id).await;
    let mut seen = Round::found(&account, &job);
    let mut unplaced = Round::found(
        &account,
        &acquisition_protocol::job::JobInfo {
            params: json!({ "jobs": [{ "kind": "character", "params": { "name": "Hero" } }] }),
            ..job
        },
    );
    drop(client);
    stopped(&frontend).await;
    unfinished.read().await;
    states.push(("no daemon, the job unfinished", unfinished.document(&Plain)));
    for round in [&mut seen, &mut unplaced] {
        round.read().await;
    }
    past_a_poll().await;
    for (name, round) in [
        ("started elsewhere, the daemon gone", &mut seen),
        ("of no league, the daemon gone", &mut unplaced),
    ] {
        round.read().await;
        states.push((name, round.document(&Plain)));
    }

    // a daemon again, with no session: the restored job sends nothing as
    // an account that is not logged in, and fails
    let _again = start_daemon_in_process(&s, &acqd_built()).await;
    let failed = to_its_end(&mut unfinished).await;
    // where the surface has a login of its own, its way is said (C143)
    let spelled = unfinished.document(&SignsIn).report.expect("a report");
    assert_eq!(
        Some(spelled.replace("click Sign in", "run `acq auth`")),
        failed.report
    );
    assert!(spelled.contains("no session for account"), "{spelled}");
    assert!(!spelled.contains("acq auth"), "{spelled}");
    let failure = frontend.result(e_id).await.unwrap();
    assert!(
        matches!(failure.outcome, Outcome::Failure { .. }),
        "the restored job failed: {failed:?}"
    );
    let child = failure
        .failed_children
        .first()
        .expect("a failed child, detailed");
    states.push(("failed", failed));

    // one tab, which the first round fetched: nothing to do
    let fetched = json!({ "tabs": { "ids": ["cur1"] }, "older_than": 3_600 });
    let nothing = begun(&account, &requested(&account, fetched, None)).await;
    states.push(("nothing to do", nothing.document(&Plain)));

    // the facts a reader must find, so a blind regeneration fails
    let doc = |name: &str| &states.iter().find(|(n, _)| *n == name).unwrap().1;
    let has = |text: &Option<String>, words: &str| {
        text.as_deref().is_some_and(|text| text.contains(words))
    };
    assert!(doc("submitted").applied.contains(&format!("as job {a_id}")));
    assert!(has(&doc("landed").report, &format!("job {a_id} done")));
    assert!(has(&doc("landed").landed, "changed: "));
    assert!(
        !has(&doc("landed").landed, "left: "),
        "nothing its request selects is left"
    );
    assert!(has(
        &doc("open, read").progress,
        &format!("{requests} waiting")
    ));
    assert!(doc("spent").applied.contains(&format!("job {b_id}")));
    assert!(has(
        &doc("stopped").report,
        &format!("job {b_id} was cancelled")
    ));
    // a refresh started elsewhere says who started it, and nothing of what
    // its submitter alone knows
    let seen = doc("started elsewhere, landed");
    assert!(
        seen.applied.contains(&format!(
            "in Standard, submitted by test:{}",
            std::process::id()
        )),
        "{seen:?}"
    );
    assert_eq!(seen.report, doc("landed").report);
    assert_eq!(
        seen.landed.as_deref(),
        Some(
            "left: this window cannot say, as it did not start this refresh; to refresh what is left, choose Standard (Path of Exile 1) and click Update"
        )
    );
    let seen = doc("started elsewhere, open");
    assert_eq!(seen.progress, doc("open, read").progress);
    let seen = doc("started elsewhere, stopped");
    assert_eq!(
        (&seen.report, &seen.landed),
        (&doc("stopped").report, &None)
    );
    assert!(has(
        &doc("over on the halt").fault,
        &format!("job {d_id} waits")
    ));
    let stale = doc("a window from before an update");
    assert_eq!((stale.open, stale.again), (false, None), "{stale:?}");
    assert!(has(&stale.fault, "close it and open it again"), "{stale:?}");
    assert!(has(
        &doc("no daemon, the job unfinished").fault,
        &format!("job {e_id} is recorded")
    ));
    for (name, on) in [
        ("started elsewhere, the daemon gone", "click Update"),
        ("of no league, the daemon gone", "starts a daemon"),
    ] {
        let gone = doc(name);
        assert_eq!((gone.open, gone.again), (false, None), "{gone:?}");
        assert!(
            has(&gone.fault, &format!("stopped before job {e_id} ended")) && has(&gone.fault, on),
            "{gone:?}"
        );
    }
    let failed = doc("failed");
    assert!(has(&failed.report, &format!("job {e_id} failed: ")));
    assert!(
        failed
            .report
            .as_deref()
            .is_some_and(|report| report.lines().any(|row| {
                row.contains(&format!("job {}", child.job_id))
                    && row.contains(&child.target)
                    && row.contains("no session for account")
            })),
        "a failed child's row names its target and why: {failed:?}"
    );
    assert!(has(
        &failed.report,
        "each failed child's own result says why"
    ));
    assert!(
        has(&failed.landed, "changed: ") && !has(&failed.landed, "left: "),
        "a failure's landing says no left line: {failed:?}"
    );
    let nothing = doc("nothing to do");
    assert_eq!((nothing.job_id, nothing.open), (None, false));
    assert!(nothing.applied.starts_with("nothing to do in Standard: "));

    let actual: String = states
        .iter()
        .map(|(name, said)| {
            format!(
                "== {name} ==\n{}\n",
                serde_json::to_string_pretty(said).unwrap()
            )
        })
        .collect::<String>()
        .replace(&format!("test:{}", std::process::id()), "test:<pid>");
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/round.txt");
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    harness::same_text(
        &expected,
        &actual,
        "crates/acquisition-verbs/tests/fixtures/round.txt",
        "ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-verbs --test daemon \
         the_rounds_document_at_each_state",
    );
}

// ---- a window from before an update (C233) --------------------------------

/// Names the installation a test runs from, when it runs from one of
/// its own ([`installed`]).
const OWN_INSTALLATION: &str = "ACQUISITION_TEST_OWN_INSTALLATION";

/// Whether this process runs the test `name` from an installation of its
/// own, where an update can be made: true where it does, and the caller
/// goes on; false once this process has run it there and the run passed,
/// and the caller returns. An update replaces the `acqd` beside the
/// program, and the one beside this test executable is the build's,
/// beside which every test executable of the build runs; so the test
/// runs again from this executable linked (or copied, where a link
/// cannot be made) into `<installation>/deps/`, beside the build's
/// `acqd` at `<installation>/acqd`, the layout the harness reads a test
/// executable's daemon from (`acqd_built`, `link_beside_this_test`). The
/// installation is a directory beside the build's `acqd`, on the build's
/// disk, removed after the run.
fn installed(name: &str) -> bool {
    if own_installation().is_some() {
        return true;
    }
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let built = acqd_built();
    let dir = built
        .parent()
        .expect("the build's directory")
        .join("own-installations")
        .join(format!(
            "{}-{}",
            std::process::id(),
            N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
    let _ = std::fs::remove_dir_all(&dir);
    let installation = harness::Scratch(dir);
    let deps = installation.0.join("deps");
    std::fs::create_dir_all(&deps).expect("the installation's directory");
    let place = |from: &Path, to: &Path| {
        if std::fs::hard_link(from, to).is_err() {
            std::fs::copy(from, to).unwrap_or_else(|e| panic!("{}: {e}", to.display()));
        }
    };
    let this = std::env::current_exe().expect("this test executable");
    let exe = deps.join(this.file_name().expect("its name"));
    place(&this, &exe);
    place(&built, &installation.0.join(ACQD));
    // the harness's spawner of a workspace binary, which applies the one
    // isolation list (C122); the run's own session applies it again,
    // under a scratch of its own, and keeps the golden switch, which the
    // list removes from a child and this run hands on. The run is a test
    // process, whose scratch sits under its temp directory: it is handed
    // this process's own, since a scratch nested in this one's puts a
    // daemon's socket path past its cap under macOS's temp directory
    let scratch = harness::scratch("install");
    let mut run = harness::daemon_command(&exe, &scratch.0);
    for key in harness::TEMP_VARS {
        run.env(key, harness::original_temp_dir());
    }
    if let Some(update) = std::env::var_os("ACQ_UPDATE_FIXTURES") {
        run.env("ACQ_UPDATE_FIXTURES", update);
    }
    let out = run
        .args(["--exact", name, "--test-threads=1"])
        .env(OWN_INSTALLATION, &installation.0)
        .stdout(std::process::Stdio::piped())
        .output()
        .expect("running the installation's test");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && said.contains("test result: ok. 1 passed"),
        "{name}, run from an installation of its own:\n{said}"
    );
    false
}

/// The installation this process runs from, where [`installed`] made
/// one: none where the variable is unset, and a setup failure where it
/// names a directory this executable does not run from, so nothing is
/// ever renamed beside the build.
fn own_installation() -> Option<std::path::PathBuf> {
    let named = std::env::var_os(OWN_INSTALLATION)?;
    let dir = acquisition_store::world::canonical(Path::new(&named)).unwrap_or_else(|e| {
        panic!("setup: {OWN_INSTALLATION} names {named:?}, no installation: {e}")
    });
    let exe =
        acquisition_store::world::canonical(&std::env::current_exe().expect("this executable"))
            .expect("this executable, resolved");
    assert!(
        exe.starts_with(&dir),
        "setup: {OWN_INSTALLATION} names the installation {}, and this executable runs from {}",
        dir.display(),
        exe.display()
    );
    Some(dir)
}

/// An update as an installer makes one, in a test's own installation
/// ([`installed`]): the `acqd` beside this executable moved aside and a
/// later build put in its place (this one's bytes and one more, so it
/// runs and is another artifact), while a daemon started from it runs
/// on. Undone, the file it was stands there again.
struct Update {
    sibling: std::path::PathBuf,
    aside: std::path::PathBuf,
}

impl Update {
    fn made() -> Update {
        let dir = own_installation().expect(
            "setup: an update is made in a test's own installation, never beside the build",
        );
        let sibling = acquisition_client::locator::acqd().expect("the acqd beside this test");
        assert!(
            sibling.starts_with(&dir),
            "setup: the acqd beside this test, {}, is outside its installation {}",
            sibling.display(),
            dir.display()
        );
        let aside = sibling.with_file_name("acqd-before-the-update");
        std::fs::rename(&sibling, &aside).expect("the acqd moved aside");
        std::fs::copy(acqd_built(), &sibling).expect("a later build in its place");
        std::io::Write::write_all(
            &mut std::fs::OpenOptions::new()
                .append(true)
                .open(&sibling)
                .expect("the later build"),
            b"\0",
        )
        .expect("the later build's one byte more");
        Update { sibling, aside }
    }

    fn undo(self) {
        std::fs::remove_file(&self.sibling).expect("the later build removed");
        std::fs::rename(&self.aside, &self.sibling).expect("the acqd put back");
    }
}

/// What a window from before an update meets at its two doors, and what
/// it leaves: the acqd beside it is no longer the file `kept`; its use
/// door and its observation are each the update's one sentence and kind,
/// which name no id and carry no remedy but their own; and the daemon
/// `pid` runs on, now another artifact than the `acqd` beside the window,
/// so a door that reached it would have replaced it, or said to stop it.
async fn refused_before_contact(window: &Frontend, kept: &FileIdentity, pid: u32) {
    let beside = acquisition_client::artifact::sibling()
        .expect("the later build")
        .identity;
    assert!(
        !kept.same_file_as(&beside),
        "the acqd beside the window changed since it opened"
    );
    let used = window.connect().await.err();
    let observed = window.observe().await.err();
    for fault in [used, observed] {
        let fault = fault.expect("a door a window from before an update opened");
        assert!(matches!(fault, Fault::Updated), "{fault:?}");
        assert_eq!(fault.kind(), "incompatible");
        let words = fault_words(&fault, &Plain);
        assert_eq!(words, fault.to_string());
        assert!(!words.chars().any(|c| c.is_ascii_digit()), "{words}");
    }
    match Client::observe().await.expect("an observation") {
        Observed::Incompatible(found) => assert_eq!(found.pid(), pid, "{found}"),
        Observed::Compatible(client) => panic!(
            "daemon {} is this build's, so no update was staged",
            client.daemon().pid()
        ),
        Observed::Absent => panic!("the daemon is gone"),
        Observed::Unresponsive(found) => panic!("{found}"),
    }
}

/// Job `id` as the daemon running holds it, unfinished.
async fn still_open(window: &Frontend, id: u64) {
    let job = window
        .observe()
        .await
        .expect("the window's door")
        .expect("the daemon")
        .status(id)
        .await
        .expect("the job");
    assert!(
        matches!(
            job.state,
            acquisition_protocol::job::JobState::Running
                | acquisition_protocol::job::JobState::Waiting
        ),
        "{job:?}"
    );
}

/// C233 (a window from before an update opens no door) and C27 (a
/// client that disappears leaves its jobs running): a window that opened
/// beside this build reaches the daemon running as `acq` does. Once the
/// `acqd` beside it is another build's, while the daemon of its own build
/// holds the window's job, each door the window opens says the one
/// sentence before any contact: its use door, its observation, an open
/// round read and one stopped, each round over with nothing to read
/// again. The same daemon runs on with the job open, nothing started or
/// stopped; and with the file it opened beside put back, the same window
/// reaches the same daemon again. A window opened after the update
/// replaces that daemon, as `acq` would, where an agent's door refuses
/// it (C13, the MCP never replaces a daemon). Staged so that a check after contact
/// fails: after the update the daemon running is another artifact than
/// the `acqd` beside the window, so a use door would replace it and an
/// observer would say to stop it.
#[tokio::test]
async fn a_window_from_before_an_update_replaces_nothing() {
    if !installed("a_window_from_before_an_update_replaces_nothing") {
        return;
    }
    let s = session("stale");
    let (mut daemon, agent, opened, mut client) =
        world_with(&s, &[("ACQ_MAX_SENDS", SETUP_SENDS)]).await;
    assert!(
        halt(&mut client).await.is_some(),
        "the setup met the ceiling"
    );
    let pid = client.daemon().pid();
    let asked = paged(&opened.account);
    let requests = planned(&opened, &asked);

    let window = Frontend::window("test").expect("the scratch environment");
    let Door::Window {
        sibling: Beside::File(kept),
    } = window.door.clone()
    else {
        panic!("the window found no acqd beside it: {:?}", window.door)
    };
    let runs = client.daemon().artifact().expect("the daemon's file");
    assert!(
        kept.same_file_as(&runs.file),
        "the window opened beside the daemon's build"
    );
    let used = window.connect().await.expect("the window's door");
    assert_eq!(
        (used.daemon().pid(), used.spawned()),
        (pid, false),
        "the daemon running, used"
    );
    drop(used);
    let account = window.account(None).unwrap();

    // an open round, read across an update
    let mut read = begun(&account, &asked).await;
    let read_id = read.document(&Plain).job_id.expect("the round submitted");
    held(&mut client, read_id, requests).await;
    read.read().await;
    assert!(read.document(&Plain).open, "{:?}", read.document(&Plain));
    let update = Update::made();
    refused_before_contact(&window, &kept, pid).await;
    read.read().await;
    let over = read.document(&Plain);
    assert_eq!(
        (over.job_id, over.open, over.again),
        (Some(read_id), false, None),
        "{over:?}"
    );
    assert_eq!(over.fault, Some(Fault::Updated.to_string()), "{over:?}");
    read.read().await;
    read.stop().await;
    assert_eq!(read.document(&Plain), over, "a round that is over");
    update.undo();
    still_open(&window, read_id).await;

    // an open round, stopped across an update
    window.cancel(read_id).await.expect("the cancel");
    let mut stopped = begun(&account, &asked).await;
    let stopped_id = stopped
        .document(&Plain)
        .job_id
        .expect("the round submitted");
    held(&mut client, stopped_id, requests).await;
    stopped.read().await;
    assert!(
        stopped.document(&Plain).open,
        "{:?}",
        stopped.document(&Plain)
    );
    let update = Update::made();
    stopped.stop().await;
    let over = stopped.document(&Plain);
    assert_eq!(
        (over.job_id, over.open, over.again),
        (Some(stopped_id), false, None),
        "{over:?}"
    );
    assert_eq!(over.fault, Some(Fault::Updated.to_string()), "{over:?}");
    refused_before_contact(&window, &kept, pid).await;
    update.undo();
    still_open(&window, stopped_id).await;
    assert_eq!(client.daemon().pid(), pid);
    assert!(daemon.0.try_wait().unwrap().is_none(), "the daemon runs on");
    drop(client);

    // a window opened since an update reaches the daemon of the build
    // before it as `acq` does, by replacing it, where an agent's door
    // refuses it and leaves it running
    let _update = Update::made();
    let fresh = Frontend::window("test").expect("the scratch environment");
    let refused = agent
        .connect()
        .await
        .err()
        .expect("an agent's door refused");
    assert!(
        matches!(refused, Fault::Door(ConnectError::Incompatible { .. })),
        "{refused:?}"
    );
    match Client::observe().await.expect("an observation") {
        Observed::Incompatible(found) => assert_eq!(found.pid(), pid, "{found}"),
        _ => panic!("the daemon of the build before is not left running"),
    }
    let used = fresh.connect().await.expect("the fresh window's door");
    assert!(
        used.spawned() && used.daemon().pid() != pid,
        "the daemon of the build before was not replaced: {}",
        used.daemon().pid()
    );
    drop(used);
    Client::stop_any()
        .await
        .expect("a stop")
        .expect("the replacement acknowledged it");
}

/// C23 (a parent job submits child jobs; retired, its rule and reason at
/// `crates/acquisition-daemon/src/daemon/tests/parents.rs`): a parent
/// whose child failed carries the tally as a field, read back as the
/// daemon wrote it. The failure is one GGG gave: the plan's fetch of the
/// plain tab `dump` becomes one of a substash under it, which the stored
/// rows cannot refuse (a plain tab names none) and the mock answers 404.
#[tokio::test]
async fn a_parent_whose_child_failed_carries_its_childrens_tally() {
    let s = session("children");
    let (_daemon, frontend, mut opened, mut client) = world(&s).await;
    let mut plan = hour_plan(&opened);
    let total = plan.actions.len() as u64;
    let tab = plan
        .actions
        .iter_mut()
        .find(|a| matches!(a, RefreshAction::FetchTab { id, .. } if id == "dump"))
        .expect("the plain tab's fetch");
    let RefreshAction::FetchTab {
        realm,
        league,
        id,
        name,
        tab_type,
        reason,
    } = tab.clone()
    else {
        unreachable!("found above")
    };
    *tab = RefreshAction::FetchSubstash {
        realm,
        league,
        parent: id,
        id: "no-such-substash".into(),
        name,
        tab_type,
        reason,
    };
    // The quote names each job it priced; a plan edited after it carries
    // none.
    plan.quote = None;
    let mut slot = None;
    let Apply::Submitted(submitted) = opened.apply(&plan, &mut slot).await.unwrap() else {
        panic!("nothing sent")
    };
    let landed = opened
        .landed(&mut client, submitted, None, None)
        .await
        .unwrap();
    let Outcome::Failure { children, .. } = &landed.result.outcome else {
        panic!("{landed:?}")
    };
    let children = children.as_ref().expect("the tally as a field");
    assert_eq!((children.failed, children.failed_ids.len()), (1, 1));
    assert_eq!(children.done + children.failed + children.cancelled, total);

    // The failed child, detailed in the one answer: live, with its kind,
    // target and own error ...
    let child = children.failed_ids[0];
    assert_eq!(landed.result.failed_children.len(), 1, "{landed:?}");
    let live = frontend.result(landed.result.job_id).await.unwrap();
    assert_eq!(live.failed_children, landed.result.failed_children);
    // the landing is the shared result (C165): its times, the failure's
    // kind and its way on, the failed child's result, as `result` gives
    // them
    assert_eq!(
        landed.result.way_on.as_ref().map(|w| w.ways.clone()),
        Some(vec![(
            acquisition_verbs::refusal::Way::Result {
                id: child,
                wait: false
            },
            format!("failed child {child}'s own result")
        )]),
        "{landed:?}"
    );
    assert!(landed.result.times.finished_at_age.is_some(), "{landed:?}");
    assert_eq!(landed.result.way_on, live.way_on);
    let row = &live.failed_children[0];
    assert_eq!((row.job_id, row.kind.as_str()), (child, "stash"), "{row:?}");
    assert!(row.target.contains("dump/no-such-substash"), "{row:?}");
    assert!(row.error.contains("404"), "GGG's answer, sent: {row:?}");
    // ... and from the ledger once the daemon has stopped, the same (C45:
    // the ledger prints as the daemon would).
    stopped(&frontend).await;
    let from_disk = frontend.result(landed.result.job_id).await.unwrap();
    assert_eq!(from_disk.failed_children, live.failed_children);
}

/// A cancel is one document on both frontends, `job_id` and
/// `cancel_requested`, from the one function they call; a finished job's
/// cancel is the daemon's refusal in its closed kind (C85), and with no
/// daemon running it is [`Fault::NoDaemon`].
#[tokio::test]
async fn a_cancel_is_one_document_and_a_finished_jobs_is_refused() {
    let s = session("cancel");
    let (_daemon, frontend, _opened, mut client) = world(&s).await;
    let sleeping = submit(
        &frontend,
        &mut client,
        "sleep",
        json!({ "seconds": 60.0 }),
        0,
        None,
    )
    .await
    .expect("a submit");
    let asked = frontend.cancel(sleeping).await.unwrap();
    assert_eq!(
        serde_json::to_value(&asked).unwrap(),
        json!({ "job_id": sleeping, "cancel_requested": true })
    );
    let done = submit(
        &frontend,
        &mut client,
        "sleep",
        json!({ "seconds": 0.0 }),
        0,
        None,
    )
    .await
    .expect("a submit");
    wait(&mut client, done, None, None)
        .await
        .expect("the sleep");
    let fault = frontend.cancel(done).await.unwrap_err();
    assert_eq!(fault.kind(), "wrong_state", "{fault}");

    stopped(&frontend).await;
    let fault = frontend.cancel(sleeping).await.unwrap_err();
    assert!(matches!(fault, Fault::NoDaemon { .. }), "{fault}");
}

/// The quote over a running daemon is the daemon's: no note.
#[tokio::test]
async fn a_running_daemon_quotes_the_plan() {
    let s = session("quoted");
    let (_daemon, frontend, opened, _client) = world(&s).await;
    let plan = hour_plan(&opened);
    let planned = quote(&frontend.root, plan).await;
    assert_eq!(planned.quote_note, None, "{:?}", planned.quote_note);
    assert!(planned.plan.quote.is_some());
}

/// C210 (an account is its id on the socket): a plan's quote and its apply
/// are asked for its own account, whoever is signed in. With Alice logged
/// out and Bob the daemon's one session, her plan carries no quote, its
/// note the daemon's words for her, and its apply is refused as
/// `not_logged_in`, no job made; with Alice back beside Bob, it is hers.
#[tokio::test]
async fn c210_a_plan_is_never_quoted_or_applied_as_the_account_signed_in_instead() {
    let s = session("whose-plan");
    let (_daemon, frontend, mut opened, mut client) = world(&s).await;
    let plan = hour_plan(&opened);
    let alice = plan.account_uuid.clone();
    client
        .request(&Request::AuthLogout {
            account: Some(alice.clone()),
        })
        .await
        .unwrap();
    login_in_process(&mut client, Some("bob")).await;

    let planned = quote(&frontend.root, plan.clone()).await;
    assert!(planned.plan.quote.is_none());
    let note = planned.quote_note.expect("a refused quote says why");
    let said = note.to_string();
    assert!(
        said.starts_with("no quote: ") && said.contains(&alice) && said.contains("not logged in"),
        "{said}"
    );
    let applies = async |client: &mut Client| {
        let mut held = every(client, ListState::All).await.unwrap();
        held.retain(|job| job.kind == "apply");
        held
    };
    let mut slot = None;
    let refused = opened.apply(&plan, &mut slot).await.unwrap_err();
    assert_eq!(refused.kind(), "not_logged_in", "{refused}");
    assert!(applies(&mut client).await.is_empty());

    login_in_process(&mut client, Some("alice")).await;
    let Apply::Submitted(_) = opened.apply(&plan, &mut slot).await.unwrap() else {
        panic!("Alice's plan sent nothing with her signed in")
    };
    let made = applies(&mut client).await;
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0].account.as_deref(), Some(alice.as_str()));
}

/// A parent's failure with its children's tally, as the daemon writes one.
fn parent_failed(id: u64, failed_ids: &[u64]) -> JobRow {
    JobRow {
        kind: "apply".into(),
        params: json!({ "jobs": [] }),
        outcome: Some(json!({ "outcome": "failure",
            "error": format!("{} of {} child jobs failed, 0 done", failed_ids.len(), failed_ids.len()),
            "children": { "done": 0, "failed": failed_ids.len(), "cancelled": 0, "failed_ids": failed_ids } })),
        ..row(id, "failed", None)
    }
}

/// "No result retained" is said of confirmed absence alone: from the
/// ledger, a child with no row is absent, one whose row records no
/// outcome or an outcome that does not parse says so, and each keeps
/// its handle.
#[tokio::test]
async fn a_failed_childs_unreadable_result_says_why_and_absence_alone_is_no_result() {
    let s = session("child-reads");
    ledger(
        &s,
        &[
            parent_failed(10, &[11, 12, 13]),
            // 11: no row at all
            JobRow {
                parent: Some(10),
                ..row(12, "failed", None)
            },
            JobRow {
                parent: Some(10),
                ..row(13, "failed", Some(json!({ "outcome": "nonsense" })))
            },
        ],
    );
    let frontend = Frontend::agent("test").unwrap();
    let result = frontend.result(10).await.unwrap();
    let rows: Vec<(u64, &str)> = result
        .failed_children
        .iter()
        .map(|c| (c.job_id, c.error.as_str()))
        .collect();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0], (11, NO_RESULT), "{rows:?}");
    assert_eq!(
        rows[1],
        (12, "its row on disk records no outcome yet"),
        "{rows:?}"
    );
    assert_eq!(rows[2].0, 13, "{rows:?}");
    assert!(
        rows[2]
            .1
            .starts_with("its outcome on disk does not parse: ")
            && rows[2].1.len() > 36,
        "{rows:?}"
    );
}

/// C231 (a moot job ends skipped) under the read economy's bound: a done
/// apply whose tally counts more skipped children than a result details
/// keeps the count and every id whole, and details the first ten, each
/// with its target and its own reason; a child whose row is gone keeps
/// its handle. Read from the ledger, as with no daemon.
#[tokio::test]
async fn skipped_children_past_the_bound_are_counted_whole_and_detailed_to_it() {
    let s = session("child-skips");
    let ids: Vec<u64> = (11..=22).collect();
    let reason = |id: u64| format!("not sent: the stash listing names no tab \"tab{id}\"");
    let mut rows = vec![JobRow {
        kind: "apply".into(),
        params: json!({ "jobs": [] }),
        outcome: Some(json!({ "outcome": "success", "payload": { "requests": 13,
            "children": { "done": 1, "failed": 0, "cancelled": 0, "failed_ids": [],
                          "skipped": ids.len(), "skipped_ids": ids } } })),
        ..row(10, "done", None)
    }];
    // 11 has no row
    rows.extend(ids[1..].iter().map(|&id| JobRow {
        parent: Some(10),
        ..row(
            id,
            "skipped",
            Some(json!({ "outcome": "skipped", "reason": reason(id) })),
        )
    }));
    ledger(&s, &rows);
    let frontend = Frontend::agent("test").unwrap();
    let result = frontend.result(10).await.unwrap();
    let Outcome::Success { payload } = &result.outcome else {
        panic!("{result:?}")
    };
    assert_eq!(payload["children"]["skipped"], json!(12), "{payload}");
    assert_eq!(payload["children"]["skipped_ids"], json!(ids), "{payload}");
    let detailed = acquisition_verbs::jobs::FAILED_CHILDREN_DETAILED;
    assert_eq!(result.skipped_children.len(), detailed, "{result:?}");
    let rows: Vec<(u64, &str, &str)> = result
        .skipped_children
        .iter()
        .map(|c| (c.job_id, c.target.as_str(), c.reason.as_str()))
        .collect();
    assert_eq!(rows[0], (11, "", NO_RESULT), "{rows:?}");
    for (row, &id) in rows[1..].iter().zip(&ids[1..detailed]) {
        assert_eq!(
            *row,
            (
                id,
                format!("Standard/tab{id}").as_str(),
                reason(id).as_str()
            )
        );
    }
    assert!(result.failed_children.is_empty(), "{result:?}");
    assert_eq!(result.way_on, None, "a done apply offers no way on");
}

/// Live, the daemon's word for an id it does not know is confirmed
/// absence; the child keeps its handle.
#[tokio::test]
async fn a_failed_child_the_daemon_does_not_know_is_no_result_live() {
    let s = session("child-unknown");
    let (_daemon, _frontend, _opened, mut client) = world(&s).await;
    let outcome = Outcome::Failure {
        error: "1 of 1 child jobs failed, 0 done".into(),
        kind: None,
        children: Some(acquisition_protocol::job::Children {
            done: 0,
            failed: 1,
            cancelled: 0,
            failed_ids: vec![987_654],
            ..Default::default()
        }),
        payload: None,
    };
    let rows = acquisition_verbs::jobs::children_live(&mut client, &outcome)
        .await
        .0;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].job_id, rows[0].error.as_str()),
        (987_654, NO_RESULT)
    );
    assert_eq!((rows[0].kind.as_str(), rows[0].target.as_str()), ("", ""));
}

// ---- the frontend's world ----------------------------------------------

/// C147, the printed start command names the frontend's world: a mock
/// frontend over the default root, built while the environment names
/// another world (the session's scratch world), prints a command that
/// names the default root as `ACQ_STORE_DIR`. Copied into that
/// environment it starts the daemon in the frontend's world, not the
/// environment's. The default provider is named as the default root is:
/// a real-mode frontend's person's acts say `ACQ_PROVIDER=ggg` beside an
/// environment that names the mock.
#[test]
fn c147_the_printed_start_command_names_the_default_world_too() {
    let s = session("printed-world");
    let a = s.base.join("store");
    assert_eq!(
        intended_root(),
        a,
        "the environment names the scratch world"
    );
    let frontend = Frontend {
        via: "test",
        door: acquisition_verbs::Door::Agent,
        provider: "mock",
        root: default_root(),
        journal: acquisition_verbs::frontend::JournalKnob::Default,
    };
    // the world the line names, in a POSIX shell's spelling (C156's
    // other shells are pinned through themselves, the CLI's `c156_`)
    use acquisition_search::answer::Shell;
    let command = frontend.command_in(Shell::Posix, "acq auth check");
    let root = Shell::Posix.quoted(&default_root().display().to_string());
    assert!(
        command.starts_with(&format!("ACQ_PROVIDER=mock ACQ_STORE_DIR={root} ")),
        "the command does not name the frontend's world: {command}"
    );
    // the default provider is named too: a real-mode frontend's person's
    // acts, made while this terminal's environment exports
    // `ACQ_PROVIDER=mock`, name the real provider, or pasted here they
    // would act on the mock world under that root. Words only: nothing is
    // run in real mode.
    assert_eq!(std::env::var("ACQ_PROVIDER").as_deref(), Ok("mock"));
    let real = Frontend {
        provider: acquisition_protocol::provider::GGG,
        ..frontend
    };
    let start = real.command_in(Shell::Posix, "acq auth check");
    assert!(
        start.starts_with(&format!("ACQ_PROVIDER=ggg ACQ_STORE_DIR={root} ")),
        "{start}"
    );
    // each act in the shell this environment declares, as it sets the
    // whole world: PowerShell's `$env:ACQ_PROVIDER = 'ggg'; …` on
    // Windows, `ACQ_PROVIDER=ggg …` here
    let shell = Shell::of_environment();
    let root_text = default_root().display().to_string();
    // an account whose name opens with a hyphen is its option's value in
    // one word, never a flag of the line
    let hyphened = format!("acq leagues --stored {}", shell.quoted("--account=-Alice"));
    // the words an act names its account by, typed: no index stands here
    let (alice, minus) = (
        acquisition_store::Selector::typed("Alice"),
        acquisition_store::Selector::typed("-Alice"),
    );
    for (act, command) in [
        (
            acquisition_verbs::frontend::Act::StartDaemon,
            "acq auth check",
        ),
        (acquisition_verbs::frontend::Act::LogIn, "acq auth"),
        (
            acquisition_verbs::frontend::Act::Forget,
            "acq accounts forget",
        ),
        (
            acquisition_verbs::frontend::Act::StopDaemon,
            "acq daemon stop",
        ),
        (
            acquisition_verbs::frontend::Act::FirstRead { account: &alice },
            "acq leagues --stored --account Alice",
        ),
        (
            acquisition_verbs::frontend::Act::FirstRead { account: &minus },
            hyphened.as_str(),
        ),
    ] {
        let said = real.act(act);
        let line = shell.with_environment(
            &[("ACQ_PROVIDER", "ggg"), ("ACQ_STORE_DIR", &root_text)],
            command,
        );
        assert!(said.contains(&format!("`{line}`")), "{act:?}: {said}");
    }
}

/// C147, a door and a ledger read take the world they act on: a
/// frontend built over world B while the environment names world A
/// spawns its daemon in B, and reads the facts, the intent, the quote,
/// the daemon's report and the ledger there; A is never created, and the
/// environment's own door finds no daemon in it.
#[tokio::test]
async fn c147_a_frontend_over_another_world_acts_in_its_world_not_the_environments() {
    let s = session("two-worlds");
    harness::link_beside_this_test(&acqd_built());
    let a = s.base.join("store");
    std::fs::remove_dir_all(&a).expect("the session's world, emptied of its root");
    let b = s.base.join("b");
    let frontend = Frontend {
        via: "test",
        door: acquisition_verbs::Door::Agent,
        provider: "mock",
        root: b.clone(),
        journal: acquisition_verbs::frontend::JournalKnob::Default,
    };

    // The door spawns the daemon in B, and the daemon serves B.
    let mut client = frontend.connect().await.expect("the use door over B");
    assert!(client.spawned(), "the door started the daemon");
    // B as `hello` carries it (C83): the store's canonical root, the
    // verbatim prefix dropped on Windows, never a bare `canonicalize()`.
    let world_b = World::observe_at(&b).expect("the door created B");
    assert_eq!(client.daemon().world(), world_b.name());
    login_in_process(&mut client, Some("alice")).await;
    let id = submit(
        &frontend,
        &mut client,
        "stashes",
        json!({ "realm": "pc", "league": "Standard" }),
        0,
        None,
    )
    .await
    .expect("a submit");
    let listed = wait(&mut client, id, None, None)
        .await
        .expect("the listing");
    assert!(matches!(listed, Outcome::Success { .. }), "{listed:?}");

    // Facts and intent in B.
    let account = frontend.account(None).expect("alice, in B's index");
    price(&account, "1");
    let mut opened = account.open().expect("B's stores");
    let snapshot = opened
        .facts
        .refresh_facts("pc", "Standard", &opened.intent)
        .unwrap();
    assert!(
        snapshot.stash_listing.is_some(),
        "the listing B's daemon fetched"
    );
    let priced = opened.intent.list(None, None).unwrap().rows;
    assert_eq!(priced.len(), 1, "the price written to B");
    // The quote asks B's daemon.
    let asked = requested(&account, json!({}), None);
    let planned = opened.plan_requested(&asked).await.unwrap();
    assert_eq!(planned.quote_note, None, "{:?}", planned.quote_note);
    // The daemon's report is B's daemon.
    match frontend.daemon().await.expect("the report") {
        acquisition_verbs::DaemonReport::Running { identity, .. } => {
            assert_eq!(identity.pid(), client.daemon().pid())
        }
        other => panic!("B's daemon is running: {other:?}"),
    }
    // The environment's world holds nothing: no daemon, no root.
    assert!(
        matches!(
            Client::observe().await.expect("observe A"),
            Observed::Absent
        ),
        "a daemon answered in the environment's world"
    );
    assert!(!a.exists(), "the environment's world was created");

    // Stopped, B's ledger answers from disk, and B's log is named.
    drop(client);
    Client::stop_any_at(&b)
        .await
        .expect("a stop")
        .expect("B's daemon acknowledged it");
    let deadline = Instant::now() + Duration::from_secs(60);
    while !matches!(frontend.observe().await, Ok(None)) {
        assert!(Instant::now() < deadline, "the daemon did not stop");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let from_disk = frontend
        .result_on_disk(id)
        .expect("the listing, in B's ledger");
    assert!(
        matches!(from_disk.outcome, Outcome::Success { .. }),
        "{from_disk:?}"
    );
    assert!(frontend.persisted().expect("B's ledger").is_some());
    match frontend.daemon().await.expect("the report") {
        acquisition_verbs::DaemonReport::Absent { persisted, log } => {
            assert!(persisted.is_some(), "B's ledger counted");
            let log = log.expect("B's daemon log");
            let world = acquisition_store::world::World::observe_at(&b).unwrap();
            assert_eq!(log, world.log_path("mock"));
        }
        other => panic!("nothing runs: {other:?}"),
    }
    assert!(!a.exists(), "the environment's world was created");
}

// ---- the diagnosis ------------------------------------------------------

/// What the redaction test plants, each a string no printed diagnosis may
/// hold: an account's name and uuid, a second account the index holds
/// under the same name (its own uuid and its own facts file), two tokens
/// in the log, and a third account the index never knew, named only by
/// the journal's route key. Beside them, an account forgotten after a
/// rename: its name, its uuid and its facts file, which its older name
/// gave. The first account and the forgotten one were renamed, and the
/// log still says the name each had before.
const PLANTED_USER: &str = "Alice#1234";
const PLANTED_EARLIER: &str = "Alma#1234";
const PLANTED_UUID: &str = "u-diagnose-7d1e";
const PLANTED_TWIN_UUID: &str = "u-diagnose-twin-2a9c";
const PLANTED_OTHER: &str = "Bob#5678";
const PLANTED_FORGOTTEN: &str = "Carol#9012";
const PLANTED_FORGOTTEN_EARLIER: &str = "Carla#9012";
const PLANTED_FORGOTTEN_UUID: &str = "u-diagnose-gone-4b3f";
const PLANTED_ACCESS: &str = "sentinel-access-55d0";
const PLANTED_BEARER: &str = "sentinel-bearer-91c4";
/// A quoted value after `=`, and a JSON body's spacing.
const PLANTED_QUOTED: &str = "sentinel-refresh-q1";
const PLANTED_SPACED: &str = "sentinel-code-q2";
/// Their twins with tabs.
const PLANTED_TABBED: &str = "sentinel-code-t1";
const PLANTED_TABBED_BEARER: &str = "sentinel-bearer-t2";

/// With no daemon, every section still reads — the ledger's picture,
/// the store's counts read-only, the world's rails file, the journal
/// and the log the last daemon left — and nothing planted survives into
/// the document: the account's name in the index, the store file and
/// the log, the journal's route keys (each account its own
/// placeholder), the uuid and the facts file of a second account under
/// the first's name (C210: two accounts can hold one name, and each is
/// taken out), the facts file of the account the journal alone names
/// (it has no index row, and its file is the one its name gives), the
/// name, uuid and facts file of an account forgotten (C237), which the
/// log alone still names, the name a listed and a forgotten account each
/// had before a rename, which the index no longer holds and each one's
/// facts file does, the store root and the home directory written into the
/// log, and six tokens, four of them quoted, spaced or tabbed. A torn
/// last journal line is reported, never pasted.
#[tokio::test]
async fn a_diagnosis_with_no_daemon_reads_every_section_and_holds_nothing_planted() {
    let s = session("diagnose-absent");
    // The isolation list turns journals off; unset, the world's default
    // journal is the one read.
    s.set_knob("ACQ_JOURNAL", None);
    let frontend = Frontend::agent("test").unwrap();
    let mock = s.base.join("store").join("mock");
    acquisition_store::Index::load(&mock)
        .unwrap()
        .record_login(PLANTED_USER, PLANTED_UUID, false, 1_000)
        .unwrap();
    // the same name under another id: an entry and a facts file of its own
    let mut index = acquisition_store::Index::load(&mock).unwrap();
    index
        .record_login(PLANTED_USER, PLANTED_TWIN_UUID, false, 500)
        .unwrap();
    let twin_file = index.facts_for(PLANTED_TWIN_UUID, PLANTED_USER);
    let twin_file = twin_file.trim_end_matches(".db").to_string();
    assert_ne!(twin_file, "Alice_1234", "the twin has a file of its own");
    // an account renamed, its file the one its older name gave, and then
    // forgotten
    for name in [PLANTED_FORGOTTEN_EARLIER, PLANTED_FORGOTTEN] {
        index
            .record_login(name, PLANTED_FORGOTTEN_UUID, false, 400)
            .unwrap();
    }
    index.forget(PLANTED_FORGOTTEN_UUID).unwrap();
    let store_file = acquisition_store::index::account_path(&mock, PLANTED_USER);
    // the profile each login of the two renamed accounts recorded
    let forgotten_file = acquisition_store::index::account_path(&mock, PLANTED_FORGOTTEN_EARLIER);
    for (file, uuid, names) in [
        (&store_file, PLANTED_UUID, [PLANTED_EARLIER, PLANTED_USER]),
        (
            &forgotten_file,
            PLANTED_FORGOTTEN_UUID,
            [PLANTED_FORGOTTEN_EARLIER, PLANTED_FORGOTTEN],
        ),
    ] {
        let mut facts = acquisition_store::FactsWriter::open(file).unwrap();
        for name in names {
            facts
                .record(
                    &acquisition_store::Endpoint::Profile,
                    &json!({}),
                    200,
                    &json!({ "uuid": uuid, "name": name }),
                    1_000,
                )
                .unwrap();
        }
    }
    let world = World::observe_at(&s.base.join("store")).unwrap();
    let home = std::env::home_dir().expect("a home directory");
    let log = world.log_path("mock");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(
        &log,
        format!(
            "[    0s] world: {}\n[    5s] store: {} opened for {PLANTED_USER}\n\
             [    5s] logged in as {PLANTED_USER} ({PLANTED_UUID})\n\
             [    6s] GET /oauth/token?access_token={PLANTED_ACCESS} -> 403\n\
             [    6s] Authorization: Bearer {PLANTED_BEARER}\n\
             [    6s] refresh_token=\"{PLANTED_QUOTED}\"\n\
             [    6s] body {{\"code\": \"{PLANTED_SPACED}\"}}\n\
             [    6s] body {{\"code\":\t\"{PLANTED_TABBED}\"}}\n\
             [    6s] Authorization: Bearer\t{PLANTED_TABBED_BEARER}\n\
             [    7s] config read from {}\n\
             [    8s] store: {} checkpointed on exit\n\
             [    9s] logged in as {PLANTED_USER} ({PLANTED_TWIN_UUID}), facts in {twin_file}.db\n\
             [   10s] logged in as {PLANTED_FORGOTTEN} ({PLANTED_FORGOTTEN_UUID}), facts in Carla_9012.db\n\
             [   11s] forgot {PLANTED_FORGOTTEN} (keyring entry cleared)\n\
             [   12s] access token refreshed for {PLANTED_EARLIER}\n\
             [   13s] logged in as {PLANTED_FORGOTTEN_EARLIER} ({PLANTED_FORGOTTEN_UUID})\n",
            world.root().display(),
            store_file.display(),
            home.join(".config").display(),
            acquisition_store::index::account_path(&mock, PLANTED_OTHER).display(),
        ),
    )
    .unwrap();
    let send = |account: &str| {
        json!({ "method": "GET", "route": format!("stash@{account}"), "path": "/stash/Standard/a1",
                "status": 200, "counted": true, "wait_ms": 0 })
        .to_string()
    };
    std::fs::write(
        world.journal_path("mock"),
        format!(
            "{}\n{}\n{}\n{{\"route\":\"stash@{PLANTED_USER}",
            send(PLANTED_USER),
            send(PLANTED_OTHER),
            send(PLANTED_EARLIER)
        ),
    )
    .unwrap();

    let diagnosis = frontend.diagnose(acquisition_verbs::Tails::DEFAULT).await;
    let document = diagnosis.document();
    let printed = document.to_string();
    let (text, _) = diagnosis.redact_text(&std::fs::read_to_string(&log).unwrap());
    let bare_home = home.display().to_string();
    for planted in [
        PLANTED_USER,
        "Alice",
        "Alice_1234",
        PLANTED_UUID,
        PLANTED_TWIN_UUID,
        &twin_file,
        PLANTED_OTHER,
        "Bob_5678",
        PLANTED_FORGOTTEN,
        "Carol",
        "Carla",
        "Alma",
        PLANTED_FORGOTTEN_UUID,
        PLANTED_ACCESS,
        PLANTED_BEARER,
        PLANTED_QUOTED,
        PLANTED_SPACED,
        PLANTED_TABBED,
        PLANTED_TABBED_BEARER,
        &world.root().display().to_string(),
        &bare_home,
    ] {
        assert!(
            !printed.contains(planted) && !text.contains(planted),
            "the diagnosis holds {planted:?}, which the test planted in the index, the store \
             file's name, the log (the world root, the store file, the home directory, an \
             access token, a bearer token, a quoted refresh token, a JSON body's code, and \
             the last two again with tabs) and the journal's route keys: {document:#}\n{text}"
        );
    }

    assert_eq!(document["daemon"]["running"], json!(false), "{document:#}");
    assert_eq!(document["store"][0]["account"], json!("<account 1>"));
    assert_eq!(document["store"][0]["status"]["responses"], json!(2));
    assert_eq!(
        (
            document["rails"]["from"].clone(),
            document["rails"]["state"].clone()
        ),
        (json!("disk"), json!(null)),
        "no rails file is nothing held: {document:#}"
    );
    assert_eq!(document["journal"]["from"], json!("world"), "{document:#}");
    let journal = &document["journal"]["lines"];
    assert_eq!(
        (
            journal[0]["route"].clone(),
            journal[1]["route"].clone(),
            journal[2]["route"].clone(),
            journal[0]["path"].clone()
        ),
        (
            json!("stash@<account 1>"),
            json!("stash@<account 4>"),
            json!("stash@<account 1>"),
            json!("/stash/Standard/a1")
        ),
        "each account its own placeholder, the rest of the line kept: {document:#}"
    );
    assert!(
        journal[3]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("not JSON")),
        "the torn line reported: {document:#}"
    );
    let log_lines = document["log"]["lines"].as_array().unwrap();
    assert_eq!(log_lines.len(), 16, "{document:#}");
    // A path is read with forward slashes: the log writes the platform's
    // separator, and Windows' is `\`.
    let shown = |line: &serde_json::Value| line.as_str().unwrap_or("").replace('\\', "/");
    assert_eq!(
        shown(&log_lines[1]),
        "[    5s] store: <store>/mock/<account 1>.db opened for <account 1>"
    );
    assert_eq!(
        log_lines[2],
        json!("[    5s] logged in as <account 1> (<account 1 uuid>)")
    );
    assert_eq!(log_lines[5], json!(r#"[    6s] refresh_token="<token 3>""#));
    assert_eq!(
        log_lines[6],
        json!(r#"[    6s] body {"code": "<token 4>"}"#)
    );
    assert_eq!(
        log_lines[7],
        json!("[    6s] body {\"code\":\t\"<token 5>\"}")
    );
    assert_eq!(
        log_lines[8],
        json!("[    6s] Authorization: Bearer\t<token 6>")
    );
    assert_eq!(shown(&log_lines[9]), "[    7s] config read from ~/.config");
    // an account with no index row (met only in the journal) still has
    // the file its name gives, and that spelling is taken out too
    assert_eq!(
        shown(&log_lines[10]),
        "[    8s] store: <store>/mock/<account 4>.db checkpointed on exit"
    );
    // the second account under the first's name: the name is the first's
    // placeholder, its id and its facts file its own
    assert_eq!(
        log_lines[11],
        json!("[    9s] logged in as <account 1> (<account 2 uuid>), facts in <account 2>.db")
    );
    // the forgotten account is one account wherever the log names it
    assert_eq!(
        log_lines[12],
        json!("[   10s] logged in as <account 3> (<account 3 uuid>), facts in <account 3>.db")
    );
    assert_eq!(
        log_lines[13],
        json!("[   11s] forgot <account 3> (keyring entry cleared)")
    );
    // each under the name it had before
    assert_eq!(
        log_lines[14],
        json!("[   12s] access token refreshed for <account 1>")
    );
    assert_eq!(
        log_lines[15],
        json!("[   13s] logged in as <account 3> (<account 3 uuid>)")
    );
    assert_eq!(
        document["redactions"]["tokens"],
        json!(6),
        "the six planted tokens: {document:#}"
    );
}

/// With this client's daemon running, the daemon section is its status
/// document, the rails are its report, the log is the one it opened,
/// and the journal it does not keep (the isolation list's
/// `ACQ_JOURNAL=0`) says so in its place; the logged-in name is in
/// none.
#[tokio::test]
async fn a_diagnosis_with_the_daemon_running_reads_its_report() {
    let s = session("diagnose-running");
    let _daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let frontend = Frontend::agent("test").unwrap();
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;

    let document = frontend
        .diagnose(acquisition_verbs::Tails::both(5))
        .await
        .document();
    assert_eq!(
        (
            document["daemon"]["running"].clone(),
            document["daemon"]["compatible"].clone(),
            document["rails"]["from"].clone()
        ),
        (json!(true), json!(true), json!("daemon")),
        "{document:#}"
    );
    assert!(
        document["journal"]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("ACQ_JOURNAL=0")),
        "{document:#}"
    );
    let log = document["log"]["lines"]
        .as_array()
        .expect("the daemon's log");
    assert!(!log.is_empty() && log.len() <= 5, "{document:#}");
    assert_eq!(document["store"][0]["account"], json!("<account 1>"));
    assert!(
        !document.to_string().contains("alice"),
        "the logged-in name `alice` is in the diagnosis: {document:#}"
    );
}

/// Ids of accounts the index never held, one keying a dead grant's mark
/// and one a closure's route.
const PLANTED_MARKED: &str = "u-diagnose-marked-1c5a";
const PLANTED_CLOSED: &str = "u-diagnose-closed-8e2d";

/// Panics where the document or `text`, redacted, holds one of `planted`.
fn holds_none(
    diagnosis: &acquisition_verbs::Diagnosis,
    text: &str,
    planted: &[&str],
) -> serde_json::Value {
    let document = diagnosis.document();
    let (text, _) = diagnosis.redact_text(text);
    for planted in planted {
        assert!(
            !document.to_string().contains(planted) && !text.contains(planted),
            "the diagnosis holds {planted:?}: {document:#}\n{text}"
        );
    }
    document
}

/// With a daemon running, a mark and a closure for accounts the index
/// lacks are taken out, each its own placeholder, with the index whole
/// and with one that does not read. Then the names come from the facts
/// files, and where one does not open, from the daemon's sessions.
#[tokio::test]
async fn a_diagnosis_with_a_daemon_names_no_account_its_index_lacks_or_cannot_give() {
    let s = session("diagnose-running-lacks");
    let mock = s.base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    std::fs::write(
        mock.join("rails.json"),
        json!({ "refresh_failed_by_id": {
            PLANTED_MARKED: "refresh token rejected with HTTP 400" } })
        .to_string(),
    )
    .unwrap();
    let now = harness::now();
    std::fs::write(
        mock.join("closures.json"),
        json!({ "closures": [{ "kind": "limited", "since": now, "secs": 3600,
            "until": now + 3600, "routes": [format!("stash@{PLANTED_CLOSED}")] }] })
        .to_string(),
    )
    .unwrap();
    let _daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let frontend = Frontend::agent("test").unwrap();
    let mut client = frontend.connect().await.expect("the daemon");
    for user in ["alice", "robert"] {
        login_in_process(&mut client, Some(user)).await;
    }
    let ids = ["alice", "robert"].map(|user| harness::indexed_id(&s.base, user));
    let log = World::observe().unwrap().log_path("mock");
    let log = std::fs::read_to_string(log).unwrap();
    for (user, id) in ["alice", "robert"].iter().zip(&ids) {
        assert!(
            log.contains(&format!("logged in as {user}")) && log.contains(id.as_str()),
            "{log}"
        );
    }
    let planted = [
        "alice",
        "robert",
        &ids[0],
        &ids[1],
        PLANTED_MARKED,
        PLANTED_CLOSED,
    ];
    let tails = acquisition_verbs::Tails::both(500);
    // the mark's and the closure's placeholders, and that they are two
    let told_apart = |document: &serde_json::Value| {
        for rails in [&document["rails"], &document["daemon"]["rails"]] {
            let marked = rails["refresh_failed"].as_str().unwrap_or("");
            let marked = marked.split_once(": ").expect("a mark").0;
            let closed = rails["closures"][0]["routes"][0].as_str().unwrap_or("");
            let closed = closed.strip_prefix("stash@").expect("the route kept");
            assert!(marked.starts_with("<account "), "{document:#}");
            assert!(closed.starts_with("<account "), "{document:#}");
            assert_ne!(marked, closed, "{document:#}");
        }
    };

    told_apart(&holds_none(&frontend.diagnose(tails).await, &log, &planted));

    // Each account is one, its name and its id under one number, though
    // its intent file, which gives the id alone, is listed first.
    std::fs::write(mock.join("accounts.json"), "{torn").unwrap();
    for id in &ids {
        let intent = acquisition_store::annotations::annotations_path(&mock, id);
        std::fs::write(intent, "no database").unwrap();
    }
    let document = holds_none(&frontend.diagnose(tails).await, &log, &planted);
    assert!(document["store"]["unread"].is_string(), "{document:#}");
    told_apart(&document);
    let lines = document["log"]["lines"].to_string();
    for one in [
        "logged in as <account 1> (<account 1 uuid>)",
        "logged in as <account 2> (<account 2 uuid>)",
    ] {
        assert!(lines.contains(one), "{one:?}: {document:#}");
    }

    // Neither the index nor a facts file gives an id: the sessions do.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        for user in ["alice", "robert"] {
            let facts = acquisition_store::index::account_path(&mock, user);
            std::fs::set_permissions(&facts, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        told_apart(&holds_none(&frontend.diagnose(tails).await, &log, &planted));
    }
}

/// With no daemon and an index that does not read, is gone or gives no
/// id, the accounts are those of the files that stand: a facts file's ids and
/// names, the one before a rename too, and for one that does not open its
/// own name and its intent file's. A mark is its own account's, and a
/// rails field this build does not know is said by its name alone.
#[tokio::test]
async fn a_diagnosis_with_no_daemon_and_no_index_names_no_account_whose_files_stand() {
    const UNOPENED: &str = "Dora_Lee#3456";
    const UNOPENED_ID: &str = "u-diagnose-unopened-6f70";
    const UNDER_A_NAME: &str = "Edgar#7890";
    let s = session("diagnose-absent-lacks");
    let mock = s.base.join("store").join("mock");
    let file = acquisition_store::index::account_path(&mock, PLANTED_EARLIER);
    let mut facts = acquisition_store::FactsWriter::open(&file).unwrap();
    for name in [PLANTED_EARLIER, PLANTED_USER] {
        let profile = json!({ "uuid": PLANTED_UUID, "name": name });
        facts
            .record(
                &acquisition_store::Endpoint::Profile,
                &json!({}),
                200,
                &profile,
                1_000,
            )
            .unwrap();
    }
    drop(facts);
    let unopened = acquisition_store::index::account_path(&mock, UNOPENED);
    std::fs::write(&unopened, "no database").unwrap();
    std::fs::write(
        acquisition_store::annotations::annotations_path(&mock, UNOPENED_ID),
        "no database",
    )
    .unwrap();
    std::fs::write(
        mock.join("rails.json"),
        json!({ "refresh_failed_by_id": { PLANTED_MARKED: "refresh token rejected" },
                "refresh_failed_by_account": { UNDER_A_NAME: "400" } })
        .to_string(),
    )
    .unwrap();
    let now = harness::now();
    std::fs::write(
        mock.join("closures.json"),
        json!({ "closures": [{ "kind": "limited", "since": now, "secs": 60,
            "until": now + 60, "routes": [format!("stash@{PLANTED_CLOSED}")] }] })
        .to_string(),
    )
    .unwrap();
    let world = World::observe().unwrap();
    let log = world.log_path("mock");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let said = format!(
        "[    1s] logged in as {PLANTED_EARLIER} ({PLANTED_UUID})\n\
         [    2s] logged in as {PLANTED_USER} ({PLANTED_UUID})\n\
         [    3s] logged in as {UNOPENED} ({UNOPENED_ID}), facts in {}\n\
         [    4s] AUTH: Dora_Lee: refresh token rejected; {PLANTED_MARKED}\n\
         [    5s] CLOSED: stash@{PLANTED_CLOSED}\n",
        unopened.display()
    );
    std::fs::write(&log, &said).unwrap();
    let frontend = Frontend::agent("test").unwrap();
    let index = mock.join("accounts.json");
    // an entry an index file from before ids holds, its file named
    let without_id = json!({ "accounts": [{ "username": PLANTED_USER, "last_login": 1,
        "persisted": false, "facts_file": "Alma_1234.db" }] })
    .to_string();
    for text in [Some("{torn"), None, Some(&without_id)] {
        match text {
            Some(text) => std::fs::write(&index, text).unwrap(),
            None => std::fs::remove_file(&index).unwrap(),
        }
        let diagnosis = frontend.diagnose(acquisition_verbs::Tails::DEFAULT).await;
        let document = holds_none(
            &diagnosis,
            &said,
            &[
                "Alice",
                "Alma",
                PLANTED_UUID,
                "Dora",
                UNOPENED_ID,
                PLANTED_MARKED,
                PLANTED_CLOSED,
                "Edgar",
            ],
        );
        let shown = |line: &serde_json::Value| line.as_str().unwrap_or("").replace('\\', "/");
        let lines = &document["log"]["lines"];
        // Read by name: `Alma_1234.db`, `Dora_Lee_3456.db`, the intent.
        assert_eq!(
            [&lines[0], &lines[1], &lines[2], &lines[3], &lines[4]].map(shown),
            [
                "[    1s] logged in as <account 1> (<account 1 uuid>)",
                "[    2s] logged in as <account 1> (<account 1 uuid>)",
                "[    3s] logged in as <account 2> (<account 3>), facts in <store>/mock/<account 2>.db",
                "[    4s] AUTH: <account 2>: refresh token rejected; <account 4>",
                "[    5s] CLOSED: stash@<account 5>",
            ],
            "{document:#}"
        );
        assert_eq!(
            document["rails"]["state"]["refresh_failed_by_id"],
            json!({ "<account 4>": "refresh token rejected" }),
            "{document:#}"
        );
        assert!(
            document["rails"]["state"]["refresh_failed_by_account"].is_string(),
            "{document:#}"
        );
        assert_eq!(
            document["rails"]["closures"][0]["routes"],
            json!(["stash@<account 5>"]),
            "{document:#}"
        );
    }
}

/// C243: with no daemon, the document holds each closure on disk in the
/// wire's shape, an end and a length past the hour held to the bound a
/// daemon would hold them to; none is an empty list; and of the rails'
/// file and the closures', one that does not read says why and the other
/// is still there.
#[tokio::test]
async fn c243_a_diagnosis_with_no_daemon_holds_the_closures_on_disk() {
    let s = session("diagnose-closures");
    let mock = s.base.join("store").join("mock");
    std::fs::create_dir_all(&mock).unwrap();
    let (rails, closures) = (mock.join("rails.json"), mock.join("closures.json"));
    let frontend = Frontend::agent("test").unwrap();
    let read = async || {
        let diagnosis = frontend.diagnose(acquisition_verbs::Tails::both(0)).await;
        diagnosis.document()["rails"].clone()
    };
    let marks = json!({ "refresh_failed_by_id": { "u-marked": "rejected" } });
    std::fs::write(&rails, marks.to_string()).unwrap();
    assert_eq!(read().await["closures"], json!([]), "no file is none");

    let now = harness::now();
    let block = json!({ "kind": "block", "since": now, "secs": 120, "until": now + 120 });
    let run = json!({ "kind": "run", "routes": ["league@u-a"], "since": now - 100, "secs": 60,
        "until": now - 40 });
    let far = json!({ "kind": "limited", "routes": ["stash@u-a"], "since": now,
        "secs": 90_000, "until": now + 90_000 });
    let file = json!({ "closures": [block, run, far] });
    std::fs::write(&closures, file.to_string()).unwrap();
    std::fs::write(&rails, "{torn").unwrap();
    let held = read().await;
    assert!(
        held["unread"]
            .as_str()
            .is_some_and(|why| why.contains("rails.json is not the format this build reads")),
        "{held:#}"
    );
    let until = held["closures"][2]["until"].as_i64().unwrap();
    assert!((now + 3600..now + 3600 + 600).contains(&until), "{held:#}");
    assert_eq!(
        held["closures"],
        json!([
            { "kind": "block", "since": now, "secs": 120, "until": now + 120, "trial_out": false },
            { "kind": "run", "routes": ["league@<account 1>"], "since": now - 100, "secs": 60,
              "until": now - 40, "trial_out": false },
            { "kind": "limited", "routes": ["stash@<account 1>"], "since": now, "secs": 3600,
              "until": until, "trial_out": false },
        ])
    );

    std::fs::write(&rails, marks.to_string()).unwrap();
    std::fs::write(&closures, "{torn").unwrap();
    let held = read().await;
    assert_eq!(
        held["state"]["refresh_failed_by_id"],
        json!({ "<account 1>": "rejected" })
    );
    assert!(
        held["closures"]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("closures.json is not readable (")),
        "{held:#}"
    );
}

/// An index entry with an empty uuid makes an empty needle, which would
/// match at every position and advance none, so the diagnosis would
/// never end. It ends, and an empty string is replaced nowhere. The
/// work runs on a thread watched from here: a scan that does not end is
/// a busy loop no async timeout can interrupt.
#[tokio::test]
async fn an_index_entry_with_an_empty_uuid_does_not_stall_the_diagnosis() {
    let s = session("diagnose-empty-uuid");
    let mock = s.base.join("store").join("mock");
    acquisition_store::Index::load(&mock)
        .unwrap()
        .record_login(PLANTED_USER, "", false, 1_000)
        .unwrap();
    let diagnosis = Frontend::agent("test")
        .unwrap()
        .diagnose(acquisition_verbs::Tails::DEFAULT)
        .await;
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let document = diagnosis.document();
        let (text, _) = diagnosis.redact_text("\nfirst line\n");
        let _ = sent.send((document, text));
    });
    let (document, text) = received
        .recv_timeout(Duration::from_secs(60))
        .expect("the redaction of a diagnosis whose index holds an empty uuid never ended");
    assert_eq!(text, "\nfirst line\n");
    assert_eq!(document["store"][0]["account"], json!("<account 1>"));
}

/// A peer that answers the handshake as this world's daemon and then
/// never its status would hold the diagnosis forever, every section
/// behind it. The status request is bounded by the client under the
/// handshake's deadline (`ACQ_HELLO_WITHIN`, here 1 s); its expiry is
/// forced by a peer that never answers (C137, the deadline's contract
/// is its expiry behaviour), and the rest is read from disk. The peer
/// replays the hello a real daemon of this world gave, so the observe
/// door finds it compatible. What this pins is the diagnosis's part:
/// the section carries the refusal and the rest is read; the bound
/// itself is the client crate's (`contract.rs`).
#[tokio::test]
async fn a_peer_that_answers_hello_and_not_its_status_leaves_the_rest_to_the_disk() {
    use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};

    let s = session("diagnose-stalled");
    let daemon = start_daemon_in_process(&s, &acqd_built()).await;
    let world = World::observe().unwrap();
    let socket = world.socket_path().unwrap();
    let hello = {
        let mut line = serde_json::to_string(&acquisition_protocol::protocol::Bootstrap::Hello {
            version: acquisition_protocol::VERSION.to_string(),
            contract: acquisition_protocol::CONTRACT_REVISION.to_string(),
            world: world.name(),
        })
        .unwrap();
        line.push('\n');
        line
    };
    let reply = {
        let stream = acquisition_client::endpoint::connect(&socket)
            .await
            .unwrap();
        let (read, mut write) = tokio::io::split(stream);
        write.write_all(hello.as_bytes()).await.unwrap();
        let mut reply = String::new();
        BufReader::new(read).read_line(&mut reply).await.unwrap();
        reply
    };
    drop(daemon);

    let mut listener = acquisition_client::endpoint::Listener::bind(&socket).unwrap();
    tokio::spawn(async move {
        let stream = listener.accept().await.unwrap();
        let (read, mut write) = tokio::io::split(stream);
        let mut lines = BufReader::new(read).lines();
        let _hello = lines.next_line().await.unwrap();
        write.write_all(reply.as_bytes()).await.unwrap();
        let _status = lines.next_line().await.unwrap();
        // Holds the connection, and never answers.
        std::future::pending::<()>().await;
        drop(write);
    });
    s.set_knob("ACQ_HELLO_WITHIN", Some("1"));
    let frontend = Frontend::agent("test").unwrap();

    // The watchdog outlives the tested bound: without the bound this
    // fails instead of hanging the gate.
    let document = tokio::time::timeout(
        Duration::from_secs(60),
        frontend.diagnose(acquisition_verbs::Tails::DEFAULT),
    )
    .await
    .expect("the diagnosis waited on a peer that never answers its status")
    .document();
    assert!(
        document["daemon"]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("answered the handshake and then not its status")),
        "{document:#}"
    );
    assert_eq!(document["rails"]["from"], json!("disk"), "{document:#}");
    assert!(
        document["log"]["lines"]
            .as_array()
            .is_some_and(|lines| !lines.is_empty()),
        "the last daemon's log, read from disk: {document:#}"
    );
}

/// With no daemon, the journal read is the one a daemon started from
/// this frontend's environment writes — the path `ACQ_JOURNAL` names,
/// or none when it is `0` — read once when the frontend is built
/// (C147), never the world's default in their place.
#[tokio::test]
async fn with_no_daemon_the_journal_read_is_the_one_acq_journal_names() {
    let s = session("diagnose-journal-knob");
    let elsewhere = s.base.join("runs").join("sends.jsonl");
    std::fs::create_dir_all(elsewhere.parent().unwrap()).unwrap();
    std::fs::write(
        &elsewhere,
        "{\"method\":\"GET\",\"route\":\"leagues@Alice#1234\",\"status\":200}\n",
    )
    .unwrap();
    let world = World::observe_at(&s.base.join("store")).unwrap();
    std::fs::create_dir_all(world.log_dir("mock")).unwrap();
    std::fs::write(
        world.journal_path("mock"),
        "{\"route\":\"stash@Other#1\"}\n",
    )
    .unwrap();

    s.set_knob("ACQ_JOURNAL", Some(elsewhere.to_str().unwrap()));
    let document = Frontend::agent("test")
        .unwrap()
        .diagnose(acquisition_verbs::Tails::DEFAULT)
        .await
        .document();
    assert_eq!(
        (
            document["journal"]["from"].clone(),
            document["journal"]["lines"][0]["route"].clone()
        ),
        (json!("override"), json!("leagues@<account 1>")),
        "the journal ACQ_JOURNAL names, not the world's default: {document:#}"
    );

    s.set_knob("ACQ_JOURNAL", Some("0"));
    let document = Frontend::agent("test")
        .unwrap()
        .diagnose(acquisition_verbs::Tails::DEFAULT)
        .await
        .document();
    assert!(
        document["journal"]["unread"]
            .as_str()
            .is_some_and(|why| why.contains("ACQ_JOURNAL=0") && why.contains("journals are off")),
        "journals off in this shell, and the world's default left unread: {document:#}"
    );
}

/// Were the path needles this shell's own log directory alone, a daemon
/// started under another `ACQ_LOG_DIR` and with `ACQ_JOURNAL` elsewhere
/// would have both reported paths printed whole. Every diagnostic
/// location the document prints is a needle by its directory: the log as
/// `<logs>`, the journal as `<journal>`.
#[tokio::test]
async fn a_daemon_logging_elsewhere_has_its_reported_paths_replaced() {
    let s = session("diagnose-elsewhere");
    let private_logs = s.base.join("private-logs");
    let private_runs = s.base.join("private-runs");
    std::fs::create_dir_all(&private_runs).unwrap();
    let journal = private_runs.join("sends.jsonl");
    let acqd = acqd_built();
    harness::link_beside_this_test(&acqd);
    let mut cmd = harness::daemon_command(&acqd, &s.base);
    cmd.env("ACQ_LOG_DIR", &private_logs)
        .env("ACQ_JOURNAL", &journal);
    let (_daemon, said) = harness::spawn_drained(cmd, &acqd);
    let frontend = Frontend::agent("test").unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut client = loop {
        if let Ok(Some(client)) = frontend.observe().await {
            break client;
        }
        assert!(
            Instant::now() < deadline,
            "the daemon did not come up: {}",
            String::from_utf8_lossy(&said.lock().unwrap())
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    login_in_process(&mut client, Some("alice")).await;

    let document = frontend
        .diagnose(acquisition_verbs::Tails::both(5))
        .await
        .document();
    let printed = document.to_string();
    for planted in [&private_logs, &private_runs] {
        let spellings = [
            planted.display().to_string(),
            planted.canonicalize().unwrap().display().to_string(),
        ];
        for spelling in spellings {
            assert!(
                !printed.contains(&spelling),
                "the diagnosis prints {spelling}, where the test started the daemon's log \
                 (ACQ_LOG_DIR) or its journal (ACQ_JOURNAL): {document:#}"
            );
        }
    }
    let shown = |path: &serde_json::Value| path.as_str().unwrap().replace('\\', "/");
    assert_eq!(shown(&document["log"]["path"]), "<logs>/mock/daemon.log");
    assert_eq!(shown(&document["journal"]["path"]), "<journal>/sends.jsonl");
    assert_eq!(document["log"]["from"], json!("daemon"));
}

/// C152 (the journal's path a field of its own; retired, its rule and
/// reason at `crates/acquisition-daemon/src/rails.rs`), the diagnosis's
/// part: the daemon reports its configured journal by its path in a
/// field of its own, and the diagnosis redacts the journal's directory
/// from that field. Were the path named only inside the failure's words
/// of a daemon that could not open its journal, the diagnosis would
/// replace the directory only when this shell's own `ACQ_JOURNAL` named
/// it. Here the daemon is started under an unwritable journal and the
/// diagnosing frontend has the knob unset: the field, the journal
/// section's words and the log tail (its startup warning names the path)
/// all carry `<journal>`, and neither spelling of the directory appears
/// anywhere. The journal's directory is a file, so no platform can
/// create it.
#[tokio::test]
async fn c152_a_journal_the_daemon_could_not_open_is_redacted_from_another_shell() {
    let s = session("diagnose-not-written");
    let blocked = s.base.join("private-runs");
    std::fs::write(&blocked, "a file where the journal's directory would be").unwrap();
    let acqd = acqd_built();
    harness::link_beside_this_test(&acqd);
    // The daemon's knob is relative, as an operator may type it: it reports
    // the path absolute, against the directory it was started in.
    let mut cmd = harness::daemon_command(&acqd, &s.base);
    cmd.current_dir(&s.base)
        .env("ACQ_JOURNAL", Path::new("private-runs").join("sends.jsonl"));
    let (_daemon, said) = harness::spawn_drained(cmd, &acqd);
    // The diagnosing shell's knob differs from the daemon's: unset, the
    // world's default.
    s.set_knob("ACQ_JOURNAL", None);
    let frontend = Frontend::agent("test").unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    while !matches!(frontend.observe().await, Ok(Some(_))) {
        assert!(
            Instant::now() < deadline,
            "the daemon did not come up: {}",
            String::from_utf8_lossy(&said.lock().unwrap())
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // The directory lies under no needle the diagnosis held before the
    // field: not the store root, not the log base. (On Windows the temp
    // directory sits under the home, whose `~` would hide the absence;
    // the `<journal>` assertions below see it there, because the longer
    // needle wins.)
    for known in [s.base.join("store"), s.base.join("logs")] {
        assert!(
            !blocked.starts_with(&known),
            "{} is under {}, a needle the diagnosis already holds",
            blocked.display(),
            known.display()
        );
    }

    let document = frontend
        .diagnose(acquisition_verbs::Tails::DEFAULT)
        .await
        .document();
    let shown = |value: &serde_json::Value| value.as_str().unwrap_or("").replace('\\', "/");
    assert_eq!(
        shown(&document["daemon"]["rails"]["journal_path"]),
        "<journal>/sends.jsonl",
        "the daemon reports the journal it was configured with, redacted: {document:#}"
    );
    let words = shown(&document["daemon"]["rails"]["journal"]);
    assert!(
        words.starts_with("NOT WRITTEN") && !words.contains("<journal>"),
        "the failure's words name no path: {document:#}"
    );
    let unread = shown(&document["journal"]["unread"]);
    assert!(
        unread.starts_with("the daemon running reports <journal>/sends.jsonl: NOT WRITTEN"),
        "the journal section is the daemon's words with its path, nothing opened: {document:#}"
    );
    let printed = document.to_string();
    for spelling in [
        blocked.display().to_string(),
        blocked.canonicalize().unwrap().display().to_string(),
    ] {
        assert!(
            !printed.contains(&spelling),
            "the diagnosis prints {spelling}, the directory the daemon's ACQ_JOURNAL named \
             from another shell: {document:#}"
        );
    }
    assert!(
        !printed.contains("private-runs"),
        "the relative spelling's directory is printed: {document:#}"
    );
}

/// The log is appended across lifetimes, so it may name a journal an
/// earlier daemon was configured with while the one running reports none.
/// A daemon started from this shell under an unwritable `ACQ_JOURNAL`
/// logs its startup warning and goes; the next runs with journals off;
/// the diagnosis from the first shell still replaces that directory in
/// the log tail, from this shell's own knob beside the daemon's field
/// (C152).
#[tokio::test]
async fn c152_a_journal_an_earlier_daemon_logged_is_redacted_by_this_shells_knob() {
    let s = session("diagnose-earlier");
    let blocked = s.base.join("private-runs");
    std::fs::write(&blocked, "a file where the journal's directory would be").unwrap();
    let journal = blocked.join("sends.jsonl");
    s.set_knob("ACQ_JOURNAL", Some(journal.to_str().unwrap()));
    let acqd = acqd_built();
    harness::link_beside_this_test(&acqd);
    let frontend = Frontend::agent("test").unwrap();
    let up = |said: &std::sync::Arc<std::sync::Mutex<Vec<u8>>>| {
        String::from_utf8_lossy(&said.lock().unwrap()).into_owned()
    };
    {
        let mut cmd = harness::daemon_command(&acqd, &s.base);
        cmd.env("ACQ_JOURNAL", &journal);
        let (earlier, said) = harness::spawn_drained(cmd, &acqd);
        let deadline = Instant::now() + Duration::from_secs(120);
        while !matches!(frontend.observe().await, Ok(Some(_))) {
            assert!(
                Instant::now() < deadline,
                "the first daemon did not come up: {}",
                up(&said)
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        drop(earlier);
    }
    let mut cmd = harness::daemon_command(&acqd, &s.base);
    cmd.env("ACQ_JOURNAL", "0");
    let (_daemon, said) = harness::spawn_drained(cmd, &acqd);
    let deadline = Instant::now() + Duration::from_secs(120);
    let document = loop {
        let document = frontend
            .diagnose(acquisition_verbs::Tails::DEFAULT)
            .await
            .document();
        if document["daemon"]["running"] == json!(true) {
            break document;
        }
        assert!(
            Instant::now() < deadline,
            "the second daemon did not come up: {}",
            up(&said)
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert_eq!(
        document["daemon"]["rails"]["journal_path"],
        json!(null),
        "the daemon running keeps no journal: {document:#}"
    );
    let log = document["log"]["lines"].to_string().replace("\\\\", "/");
    assert!(
        log.contains("RAILS CONFIG: journal <journal>/sends.jsonl could not be opened"),
        "the earlier lifetime's warning is in the tail, its directory replaced: {document:#}"
    );
    let printed = document.to_string();
    for spelling in [
        blocked.display().to_string(),
        blocked.canonicalize().unwrap().display().to_string(),
    ] {
        assert!(
            !printed.contains(&spelling),
            "the diagnosis prints {spelling}, the directory this shell's ACQ_JOURNAL named \
             for an earlier daemon: {document:#}"
        );
    }
}

// ---- the facts' writing door (C193) ------------------------------------------

/// What an account's facts file is when its facts are asked for: each
/// state the store's one reading names (`acquisition_store::FactsFile`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Found {
    /// No file stands.
    Absent,
    /// A file of no bytes: no stamp and no table.
    Empty,
    /// A table and no stamp.
    Unstamped,
    /// Stamped below the released format.
    BelowFloor,
    /// Stamped at the released format, the oldest this build migrates.
    Migratable,
    /// Stamped at this build's version.
    Current,
    /// Stamped one version ahead.
    Newer,
    /// A directory where the file belongs: no file, and not absent.
    Directory,
    /// A link whose target is missing: something at the name, and no
    /// file. Planted on Unix alone, where a test may make a link.
    LinkToNothing,
}

/// Who holds the world when the facts are asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holder {
    /// No one.
    None,
    /// A daemon of this build, started by the test: the world lock, and
    /// the lock named for the build.
    ThisBuildsDaemon,
    /// The world lock alone, held by the test: as a daemon of another
    /// build holds it, or a restore or a rebuild.
    WorldLockAlone,
}

/// What `Account::facts()` answers, and so whether the file changed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    /// Read; the file's bytes as found.
    Read,
    /// Made, then read: a file at this build's version where none stood,
    /// or over the empty one.
    Made,
    /// Migrated to this build's version, then read; its bytes changed.
    Migrated,
    /// Refused in the writer's words, which hold these; the file as
    /// found.
    Writer(&'static str),
    /// Refused by the door for the world's holder; the file as found, an
    /// absent one absent.
    Held(FactsWrite),
}

/// C193's table of the facts read through `Account::facts()`: a state of
/// the file, and the answer under no holder, under this build's daemon,
/// and under the world lock held alone.
const FACTS_TABLE: [(Found, [Answer; 3]); 9] = {
    use Answer::{Held, Made, Migrated, Read, Writer};
    [
        (Found::Absent, [Made, Made, Held(FactsWrite::Make)]),
        (Found::Empty, [Made, Made, Held(FactsWrite::Fill)]),
        (
            Found::Unstamped,
            [Writer("has content but no schema version"); 3],
        ),
        (
            Found::BelowFloor,
            [Writer("older than the released format"); 3],
        ),
        (
            Found::Migratable,
            [Migrated, Migrated, Held(FactsWrite::Migrate)],
        ),
        (Found::Current, [Read; 3]),
        (Found::Newer, [Writer("newer than this build's"); 3]),
        (Found::Directory, [Writer("is a directory"); 3]),
        (Found::LinkToNothing, [Writer("is a link to nothing"); 3]),
    ]
};

/// What the read-only door says of each state, whoever holds the world:
/// nothing of a current file, which it reads.
fn read_only_says(found: Found) -> Option<&'static str> {
    match found {
        Found::Absent => Some("this store holds nothing fetched for Alice#1234"),
        Found::Empty => Some("carries no schema version"),
        Found::Unstamped => Some("has content but no schema version"),
        Found::BelowFloor => Some("a development build wrote it"),
        Found::Migratable => Some("a read-only open never migrates it"),
        Found::Current => None,
        Found::Newer => Some("newer than this build's version"),
        Found::Directory => Some("is a directory"),
        Found::LinkToNothing => Some("is a link to nothing"),
    }
}

/// C193 (a frontend reads the facts through a type that cannot write
/// them, and its writes of them go through one door that refuses where a
/// daemon could be hurt): [`FACTS_TABLE`], row by row under each holder.
/// A current file is read under every holder, as found. A file to be
/// made or migrated is, with no holder and beside this build's daemon,
/// whose own open would do the same; under the world lock alone it is
/// refused for the holder, in words that say what the two locks show and
/// no more (a process by its pid, a daemon or a command that writes the
/// store, not known to be this build's daemon), that call a file missing
/// only where none stands, that lead with no path and name no ruling,
/// and whose `next` names both ways on, the daemon's stop first; and the
/// file is as found, an absent one absent. A file the writer refuses is
/// refused in the writer's words whoever holds the world, and so is what
/// stands there and is no file, a directory or a link whose target is
/// missing, which no door takes for an absent file: no holder is named
/// for it and nothing is made, the link's target least of all. The read-only
/// doors (`open_read_only`, `facts_read`) answer each state as they did
/// before there was a writing door, under every holder, and change
/// nothing. A window opens in the account where its facts are read, and
/// is refused in the same words where they are not (#639). No row starts a daemon or ends the test's own.
#[tokio::test]
async fn c193_the_facts_are_read_made_migrated_or_refused_by_what_the_file_is_and_who_holds_the_world()
 {
    use acquisition_store::world::Lock;
    let s = session("facts-door");
    let frontend = Frontend::agent("test").unwrap();
    acquisition_store::Index::load(&frontend.dir())
        .unwrap()
        .record_login("Alice#1234", "u-door", false, 1)
        .unwrap();
    let account = frontend.account(None).unwrap();
    // the intent file made, so the read-only door's answer is the facts'
    drop(account.intent().expect("the intent file"));
    let path = account.facts_path();
    let version = || -> i64 {
        rusqlite::Connection::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    };
    drop(acquisition_store::FactsWriter::open(&path).unwrap());
    let current = version();
    let nowhere = path.with_file_name("nowhere.db");
    let plant = |found: Found| {
        for file in acquisition_store::backup::sqlite_files(&path) {
            let _ = std::fs::remove_file(file);
        }
        let _ = std::fs::remove_dir(&path);
        let stamped = |stamp: i64| {
            drop(acquisition_store::FactsWriter::open(&path).unwrap());
            rusqlite::Connection::open(&path)
                .unwrap()
                .pragma_update(None, "user_version", stamp)
                .unwrap();
        };
        match found {
            Found::Absent => {}
            Found::Empty => std::fs::write(&path, b"").unwrap(),
            Found::Unstamped => rusqlite::Connection::open(&path)
                .unwrap()
                .execute_batch("CREATE TABLE tabs (id TEXT);")
                .unwrap(),
            Found::BelowFloor => stamped(7),
            Found::Migratable => stamped(8),
            Found::Current => stamped(current),
            Found::Newer => stamped(current + 1),
            Found::Directory => std::fs::create_dir(&path).unwrap(),
            Found::LinkToNothing => {
                #[cfg(unix)]
                std::os::unix::fs::symlink(&nowhere, &path).unwrap();
            }
        }
    };
    let bytes = || std::fs::read(&path).ok();
    let is_link = || {
        path.symlink_metadata()
            .is_ok_and(|found| found.file_type().is_symlink())
    };
    let world = World::observe().expect("the session's world");
    let root = world.name();

    for (column, holder) in [
        (0, Holder::None),
        (2, Holder::WorldLockAlone),
        (1, Holder::ThisBuildsDaemon),
    ] {
        let lock = (holder == Holder::WorldLockAlone)
            .then(|| Lock::acquire(&world.lock_path()).expect("the world lock"));
        let daemon = match holder {
            Holder::ThisBuildsDaemon => Some(start_daemon_in_process(&s, &acqd_built()).await),
            _ => None,
        };
        let holder_pid = match &daemon {
            Some(daemon) => daemon.id(),
            None => std::process::id(),
        };
        for (found, answers) in FACTS_TABLE {
            let row = format!("{found:?} under {holder:?}");
            if found == Found::LinkToNothing && !cfg!(unix) {
                continue;
            }

            plant(found);
            let before = bytes();
            match (account.open_read_only(), read_only_says(found)) {
                (Ok(_), None) => {}
                (Err(fault), Some(says)) => {
                    assert_eq!(fault.kind(), "store", "{row}: {fault}");
                    assert!(fault.to_string().contains(says), "{row}: {fault}");
                }
                (Ok(_), Some(says)) => panic!("{row}: read, where the door said `{says}`"),
                (Err(fault), None) => panic!("{row}: {fault}"),
            }
            assert_eq!(
                account.facts_read().is_ok(),
                found == Found::Current,
                "{row}"
            );
            assert_eq!(bytes(), before, "{row}: a read-only door changed the file");

            let answered = account.facts();
            let refused = answered.as_ref().err().map(ToString::to_string);
            let after = bytes();
            match answers[column] {
                Answer::Read => {
                    answered
                        .unwrap_or_else(|fault| panic!("{row}: {fault}"))
                        .status()
                        .unwrap();
                    assert_eq!(after, before, "{row}: a read changed the file");
                }
                Answer::Made | Answer::Migrated => {
                    answered
                        .unwrap_or_else(|fault| panic!("{row}: {fault}"))
                        .status()
                        .unwrap();
                    assert_ne!(after, before, "{row}: nothing was made or migrated");
                    assert_eq!(version(), current, "{row}");
                }
                Answer::Writer(says) => {
                    let fault = answered.err().unwrap_or_else(|| panic!("{row}: read"));
                    assert!(matches!(fault, Fault::Unopened(_)), "{row}: {fault:?}");
                    assert!(fault.to_string().contains(says), "{row}: {fault}");
                    assert_eq!(after, before, "{row}: a refused file changed");
                    assert_eq!(path.is_dir(), found == Found::Directory, "{row}");
                    assert_eq!(is_link(), found == Found::LinkToNothing, "{row}");
                    assert!(!nowhere.exists(), "{row}: a link's target was made");
                }
                Answer::Held(write) => {
                    let fault = answered.err().unwrap_or_else(|| panic!("{row}: read"));
                    assert!(
                        matches!(&fault, Fault::Held { write: asked, holder, .. }
                            if *asked == write && *holder == Some(holder_pid)),
                        "{row}: {fault:?}"
                    );
                    assert_eq!(fault.kind(), "store", "{row}");
                    let words = fault.to_string();
                    let untouched = match write {
                        FactsWrite::Make => "none was made",
                        _ => "the file was left as found",
                    };
                    // the holder in the one maker's words, whole
                    let held = acquisition_verbs::fault::WorldHeld {
                        holder: Some(holder_pid),
                    }
                    .to_string();
                    let pid = format!("(pid {holder_pid})");
                    // what the two locks show and no more: a process by
                    // its pid, a daemon or a command that writes the
                    // store, not known to be this build's daemon
                    for said in [
                        untouched,
                        pid.as_str(),
                        held.as_str(),
                        "Alice#1234",
                        "a daemon or a command that writes the store",
                        "not known to be a daemon of this build",
                    ] {
                        assert!(words.contains(said), "{row}: {said:?} is not in: {words}");
                    }
                    // a file is missing only where none stands
                    assert_eq!(
                        words.contains("has no file"),
                        found == Found::Absent,
                        "{row}: {words}"
                    );
                    for unsaid in [
                        root.as_str(),
                        "daemon.lock",
                        ".db",
                        "C193",
                        "a daemon of another",
                    ] {
                        assert!(!words.contains(unsaid), "{row}: {unsaid:?} is in: {words}");
                    }
                    let fields = fault.fields();
                    // both ways on, in an order true whichever holds it
                    let next = fields["next"].as_str().unwrap();
                    let (daemon, command) = (
                        next.find("if a daemon is running").expect(next),
                        next.find("otherwise the other command").expect(next),
                    );
                    assert!(daemon < command, "{row}: {next}");
                    assert!(next.contains("acq daemon stop"), "{row}: {next}");
                    assert_eq!(after, before, "{row}: a refusal changed the file");
                    assert_eq!(path.exists(), found != Found::Absent, "{row}");
                }
            }

            // a window as it opens: in the account where the facts are
            // read, and else refused in the same words
            plant(found);
            let before = bytes();
            match (frontend.window_opens(None), refused) {
                (Opens::In(stands), None) => {
                    stands.opened.facts.status().unwrap();
                    assert_eq!(version(), current, "{row}: a window");
                }
                (Opens::OnSignIn(NoAccount::Refused(fault)), Some(words)) => {
                    assert_eq!(fault.to_string(), words, "{row}: a window");
                    assert_eq!(bytes(), before, "{row}: a refused window wrote");
                }
                (Opens::In(_), refused) => panic!("{row}: a window opened: {refused:?}"),
                (Opens::OnSignIn(why), _) => panic!("{row}: a window: {why:?}"),
            }
        }
        match &daemon {
            None => assert!(
                harness::no_daemon_appeared(&s.base),
                "a daemon started under {holder:?}"
            ),
            Some(daemon) => match Client::observe().await.expect("observe") {
                Observed::Compatible(client) => {
                    assert_eq!(client.daemon().pid(), daemon.id(), "another daemon")
                }
                _ => panic!("the test's daemon is gone"),
            },
        }
        drop(lock);
    }
}

/// C242, over the case met most: an older release's daemon still running
/// after an update, on a store in an older format. The window opens on the refusal for the holder, and that daemon
/// has heard nothing and the file is as found. A click whose door does not
/// open (the daemon not answering in time: its deadline at zero) answers
/// the door's refusal in place of the store's and ends nothing; the next,
/// the refusal shown being the door's, looks at the store again, replaces
/// the daemon with this build's and opens the account, its file migrated.
/// A click on a store no longer held contacts no daemon.
#[tokio::test]
async fn a_click_replaces_an_older_releases_daemon_and_opens_the_account_it_held() {
    let s = session("older");
    let window = window_door();
    acquisition_store::Index::load(&window.dir())
        .unwrap()
        .record_login("Alice#1234", "u-older", false, 1)
        .unwrap();
    let account = window.account(None).unwrap();
    drop(account.intent().expect("the intent file"));
    let path = account.facts_path();
    let version = |to: Option<i64>| -> i64 {
        let facts = rusqlite::Connection::open(&path).unwrap();
        if let Some(to) = to {
            facts.pragma_update(None, "user_version", to).unwrap();
        }
        facts
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap()
    };
    drop(acquisition_store::FactsWriter::open(&path).unwrap());
    let current = version(None);
    version(Some(8));
    let found = std::fs::read(&path).unwrap();
    let world = World::observe().expect("the session's world");
    let older = harness::Older::start(world.root(), &world.socket_path().expect("its socket"));
    let held = |opens: Opens| match opens {
        Opens::OnSignIn(NoAccount::Refused(Fault::Held { write, holder, .. })) => {
            assert_eq!(
                (write, holder),
                (FactsWrite::Migrate, Some(std::process::id()))
            );
        }
        Opens::OnSignIn(why) => panic!("refused for another cause: {why:?}"),
        Opens::In(_) => panic!("opened beside an older daemon"),
    };

    held(window.window_opens(None));
    assert_eq!(older.heard(), [""; 0], "the start contacted the daemon");
    assert_eq!(std::fs::read(&path).unwrap(), found);

    s.set_knob("ACQ_HELLO_WITHIN", Some("0"));
    match window.window_opens_again(None).await {
        Opens::OnSignIn(NoAccount::Refused(Fault::Door(ConnectError::Unresponsive(_)))) => {}
        Opens::OnSignIn(why) => panic!("not the door's refusal: {why:?}"),
        Opens::In(_) => panic!("opened with no door"),
    }
    assert!(!older.heard().contains(&"daemon_stop".to_string()));
    assert_eq!(std::fs::read(&path).unwrap(), found);
    held(window.window_opens(None));

    s.set_knob("ACQ_HELLO_WITHIN", Some("60"));
    match window.window_opens_again(None).await {
        Opens::In(stands) => assert_eq!(stands.account.username(), "Alice#1234"),
        Opens::OnSignIn(why) => panic!("the click did not open it: {why:?}"),
    }
    assert_eq!(
        older.heard().last().map(String::as_str),
        Some("daemon_stop")
    );
    assert_eq!(version(None), current);
    let client = harness::compatible_client().await;
    assert_ne!(client.daemon().pid(), std::process::id());
    drop(client);
    stopped(&window).await;

    // let go before the click: this build's writing door migrates it alone
    version(Some(8));
    assert!(matches!(
        window.window_opens_again(None).await,
        Opens::In(_)
    ));
    assert_eq!(version(None), current);
    assert!(
        harness::no_daemon_appeared(&s.base),
        "a click on a store nothing holds started a daemon"
    );
}

// ---- backup and restore (C201, C35, C193) ------------------------------------

/// Backup and restore over the seeded world, with no daemon: the layer's
/// documents read whole, and the world lock a daemon's start takes held
/// against a restore. Each test writes its own world under a scratch root
/// at a fixed clock, and builds its frontend by hand: no environment read.
mod kept {
    use std::path::{Path, PathBuf};

    use acquisition_store::backup::sqlite_files;
    use acquisition_store::corpus::{Membership, RealmScope};
    use acquisition_store::index::account_path;
    use acquisition_store::{Annotations, FactsWriter, Index, Store};
    use acquisition_verbs::backup::{self as kept, Held};
    use acquisition_verbs::{Account, Door, Frontend};
    use serde_json::{Value, json};

    use super::seeded;

    /// A scratch world's mock provider directory, `<root>/mock`; the root
    /// goes when the test ends.
    pub(super) struct Scratch {
        pub(super) mock: PathBuf,
        _root: tempfile::TempDir,
    }

    pub(super) fn scratch() -> Scratch {
        let root = tempfile::tempdir().unwrap();
        let mock = root.path().join("mock");
        std::fs::create_dir_all(&mock).unwrap();
        Scratch { mock, _root: root }
    }

    /// A frontend over the world `dir` is the mock directory of, by hand.
    pub(super) fn frontend(dir: &Path) -> Frontend {
        Frontend {
            via: "test",
            door: Door::Agent,
            provider: "mock",
            root: dir.parent().unwrap().to_path_buf(),
            journal: acquisition_verbs::frontend::JournalKnob::Default,
        }
    }

    /// The fixed clock every backup test writes and reads at.
    const KEPT_AT: i64 = 1_800_000_000;

    /// The seeded world written under a scratch root, and Alice's account
    /// over it.
    fn seeded_world(table: seeded::Seeded) -> (Scratch, Account) {
        let s = scratch();
        let root = s.mock.parent().unwrap().to_path_buf();
        table.write(&root, KEPT_AT);
        let account = frontend(&s.mock).account(Some(seeded::ALICE)).unwrap();
        (s, account)
    }

    /// What the three files hold, as documents: every intent row, every saved
    /// search, every item the facts hold (live and removed, with when each was
    /// first seen and when it left) and every event, with no limit and no
    /// window. `null` for a file that is not there.
    fn held_now(mock: &Path) -> Value {
        let facts = account_path(mock, seeded::ALICE);
        let items = facts.exists().then(|| {
            Store::open_read_only(&facts)
                .unwrap()
                .read_corpus_of(RealmScope::All, Membership::All, |_, items| {
                    Ok(items
                        .map(|i| {
                            let i = i.unwrap();
                            json!([
                                i.id,
                                i.realm,
                                i.location_id,
                                i.first_seen,
                                i.last_seen,
                                i.removed_at,
                                i.body
                            ])
                        })
                        .collect::<Vec<_>>())
                })
                .unwrap()
        });
        let events = facts.exists().then(|| {
            serde_json::to_value(
                Store::open_read_only(&facts)
                    .unwrap()
                    .events_since(i64::MIN, usize::MAX)
                    .unwrap(),
            )
            .unwrap()
        });
        let intent = acquisition_store::annotations_path(mock, seeded::ALICE_UUID);
        let intent = intent.exists().then(|| {
            serde_json::to_value(
                Annotations::open_read_only_for(mock, seeded::ALICE_UUID)
                    .unwrap()
                    .list(None, None)
                    .unwrap(),
            )
            .unwrap()
        });
        let saved = acquisition_store::user_path(mock).exists().then(|| {
            serde_json::to_value(
                acquisition_store::User::open_read_only_for(mock)
                    .unwrap()
                    .list(None, None)
                    .unwrap()
                    .list,
            )
            .unwrap()
        });
        json!({ "items": items, "events": events, "intent": intent, "saved": saved })
    }

    /// The file at `path` with its `-wal` and `-shm`, removed.
    fn remove_with_logs(path: &Path) {
        for file in sqlite_files(path) {
            let _ = std::fs::remove_file(file);
        }
    }

    /// The three files a backup holds, in the store `mock`.
    fn kept_files(mock: &Path) -> [PathBuf; 3] {
        [
            account_path(mock, seeded::ALICE),
            acquisition_store::annotations_path(mock, seeded::ALICE_UUID),
            acquisition_store::user_path(mock),
        ]
    }

    /// C201 — the store-backup rehearsal: a seeded world backed up, its three
    /// files removed with their logs, then restored, holds what it held, as
    /// documents: the prices and an old sync policy, the saved searches, every item
    /// with its first-seen time and the items since removed, and every event.
    #[test]
    fn c201_a_backup_puts_back_the_facts_history_with_the_intent() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let before = held_now(&s.mock);
        assert!(
            before["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| !i[5].is_null()),
            "the seeded world holds a removed item: {before}"
        );
        assert!(!before["events"].as_array().unwrap().is_empty(), "{before}");
        let dir = s.mock.parent().unwrap().join("backup");
        let made = kept::backup(&alice, &dir, KEPT_AT).unwrap();
        let m = &made.manifest;
        assert_eq!(m.format, kept::FORMAT);
        assert_eq!(
            (m.account.name.as_str(), m.account.uuid.as_str(), m.made_at),
            (seeded::ALICE, seeded::ALICE_UUID, KEPT_AT)
        );
        let facts = m.facts.as_ref().unwrap();
        let items = before["items"].as_array().unwrap();
        let removed = items.iter().filter(|i| !i[5].is_null()).count() as i64;
        assert_eq!(
            (facts.items, facts.removed_items, facts.events),
            (
                items.len() as i64 - removed,
                removed,
                before["events"].as_array().unwrap().len() as i64
            )
        );
        let intent = m.intent.as_ref().unwrap();
        assert!(intent.policy && intent.prices > 0, "{intent:?}");
        assert_eq!(m.saved.as_ref().unwrap().saved_searches, 1);
        let on_disk: kept::Manifest =
            serde_json::from_str(&std::fs::read_to_string(dir.join(kept::MANIFEST)).unwrap())
                .unwrap();
        assert_eq!(on_disk, made.manifest);

        for file in kept_files(&s.mock) {
            remove_with_logs(&file);
        }
        assert_eq!(
            held_now(&s.mock),
            json!({ "items": null, "events": null, "intent": null, "saved": null })
        );
        let restored = kept::restore(&alice, &dir, KEPT_AT + 60).unwrap();
        assert_eq!(
            restored.restored.iter().map(|p| p.file).collect::<Vec<_>>(),
            [Held::Facts, Held::Intent, Held::Saved]
        );
        assert!(restored.standing.is_empty() && restored.absent.is_empty());
        assert_eq!(restored.made_at_age, "60s ago");
        assert_eq!(held_now(&s.mock), before);
    }

    /// A facts file taken back to what a v9 build left (the store's own
    /// tests' `AS_V9`): no record of what a change replaced, no digest
    /// triggers, no note columns, no digests.
    const AS_V9: &str = "
        ALTER TABLE item_events DROP COLUMN replaced;
        DROP TRIGGER items_digest_on_insert; DROP TRIGGER items_digest_on_update;
        DROP TRIGGER items_digest_on_delete; DROP TRIGGER tabs_digest_on_place;
        DROP TRIGGER characters_digest_on_place; DROP TRIGGER items_digest_on_displace;
        DROP TRIGGER items_digest_on_displace_by_id; DROP TRIGGER items_note_on_body;
        DROP INDEX items_unmade;
        ALTER TABLE items DROP COLUMN note; ALTER TABLE items DROP COLUMN note_unread;
        ALTER TABLE items DROP COLUMN inventory_id; ALTER TABLE items DROP COLUMN inventory_id_unread;
        ALTER TABLE tabs DROP COLUMN items_digest; ALTER TABLE characters DROP COLUMN items_digest;
        PRAGMA user_version = 9;";

    /// Every file in `dir` with its bytes, by name.
    fn files_in(dir: &Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                (e.file_name(), std::fs::read(e.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }

    /// C201 — a backup an earlier build made (facts v9) restores under
    /// this build: its facts file is checked and put back at its own
    /// version, the backup's own files are left byte for byte as they
    /// were, and the restored file, migrated at its first open, holds the
    /// history the world held.
    #[test]
    fn c201_a_backup_an_earlier_build_made_restores_with_its_history_and_is_left_as_made() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let before = held_now(&s.mock);
        let dir = s.mock.parent().unwrap().join("backup");
        let made = kept::backup(&alice, &dir, KEPT_AT).unwrap();
        let file = &made.manifest.facts.as_ref().unwrap().file;
        rusqlite::Connection::open(dir.join(file))
            .unwrap()
            .execute_batch(AS_V9)
            .unwrap();
        let version = |path: &Path| -> i64 {
            rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap()
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap()
        };
        assert_eq!(version(&dir.join(file)), 9);
        let as_made = files_in(&dir);
        for file in kept_files(&s.mock) {
            remove_with_logs(&file);
        }
        let restored = kept::restore(&alice, &dir, KEPT_AT + 60).unwrap();
        assert_eq!(
            restored.restored.iter().map(|p| p.file).collect::<Vec<_>>(),
            [Held::Facts, Held::Intent, Held::Saved]
        );
        assert_eq!(files_in(&dir), as_made, "the restore wrote to the backup");
        let facts = account_path(&s.mock, seeded::ALICE);
        assert_eq!(version(&facts), 9, "put back as it was made");
        drop(FactsWriter::open(&facts).unwrap());
        assert_eq!(held_now(&s.mock), before);
    }

    /// A backup whose facts file lacks a table is refused before anything
    /// is put back, though its account, its counts and SQLite's own check
    /// all still pass: a restore never leaves a store its next read fails
    /// on.
    #[test]
    fn a_backup_whose_facts_file_lacks_a_table_is_refused_and_nothing_is_put_back() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let dir = s.mock.parent().unwrap().join("backup");
        let made = kept::backup(&alice, &dir, KEPT_AT).unwrap();
        let file = &made.manifest.facts.as_ref().unwrap().file;
        rusqlite::Connection::open(dir.join(file))
            .unwrap()
            .execute_batch("DROP TABLE responses")
            .unwrap();
        for file in kept_files(&s.mock) {
            remove_with_logs(&file);
        }
        let refused = format!(
            "{:#}",
            kept::restore(&alice, &dir, KEPT_AT + 60).unwrap_err()
        );
        assert!(
            refused.contains("cannot be restored") && refused.contains("`responses`"),
            "{refused}"
        );
        assert!(kept_files(&s.mock).iter().all(|f| !f.exists()));
    }

    /// A world with no intent and no saved search: the manifest says the store
    /// had neither, and a restore makes neither file.
    #[test]
    fn a_file_the_store_lacks_is_none_in_the_backup_and_none_is_made() {
        let (s, alice) = seeded_world(seeded::Seeded::owner().without_intent().without_saved());
        let [facts, intent, user] = kept_files(&s.mock);
        assert!(!intent.exists() && !user.exists());
        let dir = s.mock.parent().unwrap().join("backup");
        let made = kept::backup(&alice, &dir, KEPT_AT).unwrap();
        assert!(made.manifest.facts.is_some());
        assert_eq!(
            (&made.manifest.intent, &made.manifest.saved),
            (&None, &None)
        );
        let manifest: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(kept::MANIFEST)).unwrap())
                .unwrap();
        assert_eq!(
            (&manifest["intent"], &manifest["saved"]),
            (&Value::Null, &Value::Null)
        );
        remove_with_logs(&facts);
        let restored = kept::restore(&alice, &dir, KEPT_AT).unwrap();
        assert_eq!(restored.restored.len(), 1);
        assert_eq!(restored.absent, [Held::Intent, Held::Saved]);
        assert!(facts.exists() && !intent.exists() && !user.exists());
    }

    /// One file standing and two lacking: the two are put back, the one is
    /// named with the three files to move aside, and it is left as it was.
    #[test]
    fn a_mixed_restore_puts_back_what_lacks_and_names_what_stands() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let dir = s.mock.parent().unwrap().join("backup");
        kept::backup(&alice, &dir, KEPT_AT).unwrap();
        let [facts, intent, user] = kept_files(&s.mock);
        remove_with_logs(&facts);
        remove_with_logs(&user);
        let standing_before = std::fs::read(&intent).unwrap();
        let restored = kept::restore(&alice, &dir, KEPT_AT).unwrap();
        assert_eq!(
            restored.restored.iter().map(|p| p.file).collect::<Vec<_>>(),
            [Held::Facts, Held::Saved]
        );
        let [left] = restored.standing.as_slice() else {
            panic!("one file stands: {:?}", restored.standing)
        };
        assert_eq!(left.file, Held::Intent);
        assert_eq!(
            left.move_aside,
            acquisition_store::backup::standing(&intent)
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(std::fs::read(&intent).unwrap(), standing_before);
    }

    /// A lacking file beside a `-wal` or `-shm` left by the file moved aside
    /// stands: a copy written there would take that log at its next open. So
    /// it is named as standing, with the log that stands to move aside, and
    /// nothing is written; the same for each of the three files.
    #[test]
    fn a_lacking_file_beside_its_own_log_stands_and_nothing_is_written() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let dir = s.mock.parent().unwrap().join("backup");
        kept::backup(&alice, &dir, KEPT_AT).unwrap();
        for (n, file) in kept_files(&s.mock).iter().enumerate() {
            remove_with_logs(file);
            let log = &sqlite_files(file)[1 + n % 2];
            std::fs::write(log, b"").unwrap();
        }
        let restored = kept::restore(&alice, &dir, KEPT_AT).unwrap();
        assert!(restored.restored.is_empty(), "{:?}", restored.restored);
        assert_eq!(
            restored.standing.iter().map(|l| l.file).collect::<Vec<_>>(),
            [Held::Facts, Held::Intent, Held::Saved]
        );
        for (n, (left, file)) in restored
            .standing
            .iter()
            .zip(kept_files(&s.mock))
            .enumerate()
        {
            // the log that stands, named to be moved; the lacking file not
            assert_eq!(
                left.move_aside,
                [sqlite_files(&file)[1 + n % 2].display().to_string()],
                "{left:?}"
            );
            assert!(!file.exists(), "{} was written", file.display());
        }
    }

    /// Each refusal, with what it says and nothing written: a backup into a
    /// directory that exists, a restore from one with no manifest, and a
    /// restore of another account's backup.
    #[test]
    fn a_backup_refuses_a_directory_that_exists_and_a_restore_one_that_is_no_backup() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let root = s.mock.parent().unwrap().to_path_buf();
        let kind = |e: &anyhow::Error| {
            e.downcast_ref::<acquisition_verbs::refusal::Pointed>()
                .unwrap()
                .kind
        };

        let there = root.join("there");
        std::fs::create_dir(&there).unwrap();
        let e = kept::backup(&alice, &there, KEPT_AT).unwrap_err();
        assert_eq!(kind(&e), "backup_exists");
        assert!(
            e.to_string().contains("name one that does not exist"),
            "{e}"
        );
        assert_eq!(std::fs::read_dir(&there).unwrap().count(), 0);

        let interrupted = root.join("interrupted");
        kept::backup(&alice, &interrupted, KEPT_AT).unwrap();
        std::fs::remove_file(interrupted.join(kept::MANIFEST)).unwrap();
        let [facts, ..] = kept_files(&s.mock);
        remove_with_logs(&facts);
        let e = kept::restore(&alice, &interrupted, KEPT_AT).unwrap_err();
        assert_eq!(kind(&e), "not_a_backup");
        assert!(e.to_string().contains("interrupted"), "{e}");
        assert!(!facts.exists());

        let bob = frontend(&s.mock).account(Some(seeded::BOB)).unwrap();
        let bobs = root.join("bobs");
        kept::backup(&bob, &bobs, KEPT_AT).unwrap();
        let e = kept::restore(&alice, &bobs, KEPT_AT).unwrap_err();
        assert_eq!(kind(&e), "backup_of_another_account");
        assert!(e.to_string().contains(seeded::BOB), "{e}");
        assert!(!facts.exists());
    }

    /// C193 — a restore holds the world lock a daemon's start takes, so it
    /// refuses while one is held, and writes nothing. Its words say what
    /// the lock shows of its holder, a daemon or a command that writes
    /// the store, by its pid and with no path, never that a daemon runs;
    /// its `next` names both ways on.
    #[test]
    fn c193_a_restore_under_a_held_world_lock_refuses_and_writes_nothing() {
        use acquisition_verbs::Fault;
        use acquisition_verbs::fault::{FactsWrite, WorldHeld};
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let dir = s.mock.parent().unwrap().join("backup");
        kept::backup(&alice, &dir, KEPT_AT).unwrap();
        let [facts, ..] = kept_files(&s.mock);
        remove_with_logs(&facts);
        let world = acquisition_store::world::World::observe_at(s.mock.parent().unwrap()).unwrap();
        let held = acquisition_store::world::Lock::acquire(&world.lock_path()).unwrap();
        let e = kept::restore(&alice, &dir, KEPT_AT).unwrap_err();
        let fault = e.downcast_ref::<Fault>().expect("a fault");
        let holder = Some(std::process::id());
        assert!(
            matches!(fault, Fault::Held { write: FactsWrite::Restore, holder: by, .. }
                if *by == holder),
            "{fault:?}"
        );
        assert_eq!(fault.kind(), "refused");
        let next = fault.fields()["next"].as_str().unwrap().to_string();
        assert!(
            next.contains("if a daemon is running") && next.contains("otherwise the other command"),
            "{next}"
        );
        let words = e.to_string();
        for said in [
            format!("(pid {})", std::process::id()),
            WorldHeld { holder }.to_string(),
            "a daemon or a command that writes the store".into(),
            "nothing was restored".into(),
        ] {
            assert!(words.contains(&said), "{said:?} is not in: {words}");
        }
        for unsaid in ["a daemon runs", "daemon.lock"] {
            assert!(!words.contains(unsaid), "{unsaid:?} is in: {words}");
        }
        assert!(!facts.exists());
        drop(held);
        assert_eq!(
            kept::restore(&alice, &dir, KEPT_AT).unwrap().restored.len(),
            1
        );
    }

    /// C193 — a rebuild holds the world lock too, and refuses while anyone
    /// holds it, this build's daemon among them (the lock named for the
    /// build held as well): a file one version behind is left byte for
    /// byte, neither migrated nor rebuilt, and the refusal names the
    /// holder by its pid and carries the line that stops a daemon. With
    /// the world free it migrates the file and rebuilds it.
    #[test]
    fn c193_a_rebuild_under_a_held_world_lock_refuses_and_leaves_the_file() {
        use acquisition_store::world::{BuildLock, Lock, World};
        use acquisition_verbs::fault::FactsWrite;
        use acquisition_verbs::{Fault, facts_door};
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let [facts, ..] = kept_files(&s.mock);
        let version = |path: &Path| -> i64 {
            rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .unwrap()
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap()
        };
        let current = version(&facts);
        rusqlite::Connection::open(&facts)
            .unwrap()
            .pragma_update(None, "user_version", current - 1)
            .unwrap();
        let before = std::fs::read(&facts).unwrap();
        let world = World::observe_at(s.mock.parent().unwrap()).unwrap();
        let held = Lock::acquire(&world.lock_path()).unwrap();
        let refused = |under: &str| {
            let e = facts_door::rebuild(&alice).unwrap_err();
            let fault = e.downcast_ref::<Fault>().expect("a fault");
            assert!(
                matches!(fault, Fault::Held { write: FactsWrite::Rebuild, holder, .. }
                    if *holder == Some(std::process::id())),
                "{under}: {fault:?}"
            );
            assert_eq!(fault.kind(), "refused", "{under}");
            let words = fault.to_string();
            let held = acquisition_verbs::fault::WorldHeld {
                holder: Some(std::process::id()),
            }
            .to_string();
            for said in [
                "nothing was rebuilt",
                held.as_str(),
                "a daemon or a command that writes the store",
            ] {
                assert!(words.contains(said), "{under}: {words}");
            }
            let next = fault.fields()["next"].as_str().unwrap().to_string();
            assert!(
                next.contains("if a daemon is running")
                    && next.contains("otherwise the other command"),
                "{under}: {next}"
            );
            assert!(
                fault.fields()["next"]
                    .as_str()
                    .unwrap()
                    .contains("acq daemon stop"),
                "{under}: {fault:?}"
            );
            assert_eq!(
                std::fs::read(&facts).unwrap(),
                before,
                "{under}: the file changed"
            );
        };
        refused("the world lock alone");
        let build = world
            .build_lock_path(acquisition_protocol::CONTRACT_REVISION)
            .expect("a revision names a lock");
        let build = BuildLock::acquire(&build).unwrap();
        refused("this build's daemon");
        drop(build);
        drop(held);
        assert!(facts_door::rebuild(&alice).unwrap() > 0);
        assert_eq!(version(&facts), current, "migrated as it was opened");
        assert_ne!(std::fs::read(&facts).unwrap(), before);
    }

    /// C146, C151 — a row the verbs cannot read is in the backup, so it is
    /// in the manifest's count, said apart from the readable ones, and never
    /// read as absence: a price, an old sync policy and a saved search whose stored
    /// values no longer parse are counted, that policy is still there, and a
    /// restore's check, reading the same counts, passes.
    #[test]
    fn a_row_the_verbs_cannot_read_is_counted_apart_never_as_absence() {
        let (s, alice) = seeded_world(seeded::Seeded::owner());
        let [_, intent, user] = kept_files(&s.mock);
        let spoil = |file: &Path, sql: &str| {
            let changed = rusqlite::Connection::open(file)
                .unwrap()
                .execute(sql, [])
                .unwrap();
            assert!(changed > 0, "{sql}");
        };
        spoil(
            &intent,
            "UPDATE annotations SET value = '{' WHERE rowid = \
             (SELECT rowid FROM annotations WHERE kind = 'buyout' AND deleted_at IS NULL LIMIT 1)",
        );
        spoil(
            &intent,
            "UPDATE annotations SET value = '{' WHERE kind = 'sync-policy'",
        );
        spoil(
            &user,
            "UPDATE annotations SET value = '{' WHERE scope = 'search'",
        );
        let dir = s.mock.parent().unwrap().join("backup");
        let m = kept::backup(&alice, &dir, KEPT_AT).unwrap().manifest;
        let i = m.intent.as_ref().unwrap();
        assert_eq!(
            (i.prices, i.policy, i.rows, i.unreadable),
            (3, true, 4, 2),
            "{i:?}"
        );
        let saved = m.saved.as_ref().unwrap();
        assert_eq!(
            (saved.saved_searches, saved.unreadable),
            (1, 1),
            "{saved:?}"
        );
        remove_with_logs(&intent);
        remove_with_logs(&user);
        let restored = kept::restore(&alice, &dir, KEPT_AT).unwrap();
        assert_eq!(
            restored.restored.iter().map(|p| p.file).collect::<Vec<_>>(),
            [Held::Intent, Held::Saved]
        );
    }

    /// A format-1 manifest as this build writes it, committed: what a
    /// backup made by this build holds, read by every later build. A
    /// change to the manifest that such a backup cannot survive fails here,
    /// and is a new format whose reader still reads format 1.
    #[test]
    fn a_format_1_manifest_this_build_wrote_still_reads() {
        let text = include_str!("fixtures/backup/manifest-format-1.json");
        let m: kept::Manifest = serde_json::from_str(text).unwrap();
        assert_eq!(m.format, 1);
        assert_eq!(
            kept::FORMAT,
            1,
            "a new format still reads format 1: say how, then pin it here"
        );
        assert_eq!(
            (
                m.facts.unwrap().events,
                m.intent.unwrap().rows,
                m.saved.unwrap().saved_searches
            ),
            (15, 4, 1)
        );
    }

    /// C201 — a renamed account's backup and restore: the seeded owner's
    /// account renamed at GGG (`Alicia#9`, the same uuid) keeps the facts
    /// file it had, and its backup holds that file, history and all; with
    /// the three files removed, the restore puts the facts back into the
    /// file the entry names, never one the new name gives, and the
    /// documents read as they did before.
    #[test]
    fn c201_a_renamed_accounts_backup_round_trips_its_history() {
        let (s, _) = seeded_world(seeded::Seeded::owner());
        Index::load(&s.mock)
            .unwrap()
            .record_login("Alicia#9", seeded::ALICE_UUID, false, KEPT_AT)
            .unwrap();
        let alicia = frontend(&s.mock).account(Some("Alicia#9")).unwrap();
        let file = account_path(&s.mock, seeded::ALICE);
        assert_eq!(alicia.facts_path(), file);
        let before = held_now(&s.mock);
        let dir = s.mock.parent().unwrap().join("backup");
        let made = kept::backup(&alicia, &dir, KEPT_AT).unwrap();
        assert_eq!(made.manifest.account.name, "Alicia#9");
        assert_eq!(made.manifest.facts.as_ref().unwrap().file, "Alice_1234.db");
        for file in kept_files(&s.mock) {
            remove_with_logs(&file);
        }
        let restored = kept::restore(&alicia, &dir, KEPT_AT).unwrap();
        assert_eq!(restored.restored.len(), 3, "{:?}", restored.standing);
        assert_eq!(restored.restored[0].path, file.display().to_string());
        assert!(!account_path(&s.mock, "Alicia#9").exists());
        assert_eq!(held_now(&s.mock), before);
    }
}

// ---- a league's places over the seeded world -----------------------------

/// Over the seeded world, for each query of a table and each league it
/// holds: each place counts as its own the query's matches the search
/// answers there, each answered match of the league is counted at one
/// place, and a place is listed where it holds a match or a listed place
/// (`places.rs`).
#[test]
fn over_the_seeded_world_each_place_counts_the_matches_lying_in_it() {
    use acquisition_search::answer::{Request, Rows, Scope, Shape, View};
    use acquisition_search::places::{HeldPlaces, Kind, Reading, every};
    use acquisition_search::{Holder, Realm};
    use acquisition_store::index::account_path;
    use acquisition_store::{Annotations, FactsWriter};
    let root = tempfile::tempdir().unwrap();
    let mock = seeded::Seeded::owner().write(root.path(), 1_000_000);
    let store = FactsWriter::open(&account_path(&mock, seeded::ALICE)).unwrap();
    let intent = Annotations::open_for(&mock, seeded::ALICE_UUID).unwrap();
    let holder = Holder::new();
    let at = Reading {
        store: &store,
        intent: &intent,
        holder: &holder,
    };
    let queries = [
        "rarity=rare",
        "rarity=unique",
        "class:rings",
        "pseudo.total_life>=20",
        "ilvl>=1",
        "rarity=normal",
    ];
    let leagues = [
        (seeded::PC, seeded::STANDARD),
        (seeded::PC, seeded::HARDCORE),
        (seeded::POE2, seeded::STANDARD),
    ];
    let mut checked = 0;
    for (realm, league) in leagues {
        let held = HeldPlaces::read(at, realm, league).unwrap();
        let mut request = Request {
            scope: Scope {
                realm: Some(Realm::One(realm.to_string())),
                ..Scope::default()
            },
            view: View::from(Shape::Rows(Rows {
                limit: Some(10_000),
                ..Rows::default()
            })),
            ..Request::default()
        };
        let corpus = holder.corpus(&request, &store, &intent).unwrap();
        for query in queries {
            request.query.text = Some(query.to_string());
            let answered = acquisition_search::answer(&corpus, &request).unwrap();
            assert_eq!(answered.rows.len(), answered.total.matched);
            let mut lying: Vec<_> = answered.rows.iter().map(|row| &row.place).collect();
            lying.retain(|at| at.league.as_deref() == Some(league));
            let places = held.asked(&corpus, Some(query)).unwrap();
            let every = every(&places);
            for place in &every {
                let kind = match place.place {
                    Kind::Character => "character",
                    Kind::Folder | Kind::Tab | Kind::Page => "stash",
                };
                let here = lying.iter().filter(|at| at.kind == kind);
                let own = here.filter(|at| at.id == place.id()).count();
                let said = format!("{realm} {league} {query} {}", place.id());
                assert_eq!(place.own, own, "{said}");
                let listed = own > 0 || place.places.iter().any(|held| held.listed);
                assert_eq!(place.listed, listed, "{said}");
                checked += 1;
            }
            let own: usize = every.iter().map(|place| place.own).sum();
            assert_eq!(own, lying.len(), "{realm} {league} {query}");
        }
    }
    assert!(
        checked > 50,
        "the table reached the world's places: {checked}"
    );
}

// ---- a new account's first league (C232, C233) ------------------------------

/// C232: one job of the look-up cancelled while the others wait is said at
/// every reading after, beside the others while they are open, though the
/// daemon has no more to tell of it, until the next look-up. With none
/// open, a reading contacts no daemon: one that is not running is not
/// said.
#[tokio::test]
async fn a_look_up_cancelled_while_others_wait_is_said_until_the_next() {
    let s = session("first-look-up");
    // the login's two sends and no other: every job of the look-up waits
    let _daemon = start_daemon_in_process_with(&s, &acqd_built(), &[("ACQ_MAX_SENDS", "2")]).await;
    let frontend = Frontend::agent("test").expect("the scratch environment");
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    let deadline = Instant::now() + harness::HANG;
    while halt(&mut client).await.is_none() {
        assert!(
            Instant::now() < deadline,
            "the login's sends met no ceiling"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // opened once by the owner door, as a login in a window opens it
    let account = frontend.account(None).unwrap();
    account.open().expect("the files");
    let mut first = account.first_run().unwrap();
    first.look_up(false).await;
    let asked: Vec<_> = harness::every_job(&mut client)
        .await
        .into_iter()
        .filter(|job| job.state == acquisition_protocol::job::JobState::Waiting)
        .collect();
    assert_eq!(asked.len(), 3, "{asked:?}");
    let leagues = asked
        .iter()
        .find(|job| job.kind == "leagues")
        .expect("the leagues' job");
    frontend.cancel(leagues.id).await.expect("the cancel");

    let said = "The look-up of your leagues was cancelled.".to_string();
    first.read().await;
    let doc = first.document(&Plain).expect("it stands");
    assert_eq!((doc.faults, doc.again), (vec![said.clone()], Some(1)));
    past_a_poll().await;
    for _ in 0..2 {
        first.read().await;
        let doc = first.document(&Plain).expect("it stands");
        assert!(doc.faults.contains(&said), "{doc:?}");
        // the others are held by the ceiling, which a wait gives up on
        assert_eq!((doc.faults.len(), doc.again), (3, None), "{doc:?}");
        assert!(doc.look_up.is_some(), "{doc:?}");
    }

    drop(client);
    stopped(&frontend).await;
    let before = first.document(&Plain);
    first.read().await;
    assert_eq!(first.document(&Plain), before, "nothing was open to read");

    s.set_knob("ACQ_MAX_SENDS", Some("0"));
    first.look_up(true).await;
    let doc = first.document(&Plain).expect("it stands");
    assert!(!doc.faults.contains(&said), "{doc:?}");
    // the click's door started a daemon no handle here holds: stopped, or
    // it holds the scratch open past the test
    stopped(&frontend).await;
}

/// C232: a click on a league of a first run downloads it whole and ends
/// the first run; a click refused leaves it standing, one while that
/// download is open is answered by it, and one once both are over is
/// refused.
#[tokio::test]
async fn a_click_on_a_league_of_a_first_run_downloads_it_and_ends_the_run() {
    let s = session("first-pick");
    // the login's two sends and no other, so what is started stays open
    let _daemon = start_daemon_in_process_with(&s, &acqd_built(), &[("ACQ_MAX_SENDS", "2")]).await;
    let frontend = Frontend::agent("test").expect("the scratch environment");
    let mut client = frontend.connect().await.expect("the daemon");
    login_in_process(&mut client, Some("alice")).await;
    let account = frontend.account(None).unwrap();
    account.open().expect("the files");
    let mut first = account.first_run().unwrap();
    let mut shown = account.refreshes().unwrap();

    first.pick(&mut shown, "ps5", "Standard").await.unwrap_err();
    assert!(first.document(&Plain).is_some(), "a refusal ends nothing");
    assert!(shown.document(&Plain).round.is_none());

    assert!(first.pick(&mut shown, "pc", "Standard").await.unwrap());
    assert!(first.document(&Plain).is_none(), "the first run is over");
    let own = |shown: &Refreshes| shown.document(&Plain).round.and_then(|round| round.job_id);
    let job = own(&shown).expect("the download");
    // both lists: the league whole, whatever its age
    held(&mut client, job, 2).await;

    // open, it answers a second click, the first run over or not
    let second = first.pick(&mut shown, "pc", "Hardcore").await;
    assert!(!second.expect("answered by the refresh open"));
    assert_eq!(own(&shown), Some(job));
    assert_eq!(shown.document(&Plain).offers, vec![]);

    assert!(shown.stop(job).await);
    let deadline = Instant::now() + harness::HANG;
    while shown.document(&Plain).again.is_some() {
        let said = shown.document(&Plain);
        assert!(Instant::now() < deadline, "it did not stop: {said:?}");
        shown.read().await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let refused = first.pick(&mut shown, "pc", "Hardcore").await.unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("picked in this window already"),
        "{refused}"
    );
    assert_eq!(own(&shown), Some(job));
}

// ---- which request a click is, and the offer (C232, C240) --------------------

/// A window's clicks over the seeded world with no daemon: what each asks,
/// and what is offered and not started. A click that started one would
/// find no `acqd` to start, and each test sees that none runs.
mod clicks {
    use acquisition_plan::RequestWords;
    use acquisition_protocol::realm::Realm;
    use acquisition_store::{Endpoint, FactsWriter};
    use acquisition_verbs::{Account, Click, Command, Fetch, OfferDocument, Refreshes};
    use serde_json::{Value, json};

    use super::kept::{Scratch, frontend, scratch};
    use super::seeded::{self, Seeded};
    use super::{Plain, harness};

    fn world(table: Seeded) -> (Scratch, Account) {
        let s = scratch();
        table.write(s.mock.parent().unwrap(), harness::now());
        let account = frontend(&s.mock).account(Some(seeded::ALICE)).unwrap();
        (s, account)
    }

    const fn place(id: &str, fetch: Fetch) -> Command<'_> {
        Command::Place { id, fetch }
    }

    /// C232 (a click is a command typed at the terminal) and C240 (a
    /// refresh fetches what its request selects): each click, and the
    /// request its command's words read to: the row's first words are the
    /// command, `acq refresh` with the place named. A page is asked as a
    /// tab is, though its type is its tab's.
    #[test]
    fn each_click_is_the_request_its_commands_words_read_to() {
        const DAY: u32 = 86_400;
        let named = |id: &str| json!({ "ids": [id] });
        let table: [(&str, Realm, &str, Command, Value); 9] = [
            (
                "--older-than 1d",
                Realm::Pc,
                "Standard",
                Command::Update,
                json!({ "older_than": DAY }),
            ),
            (
                "--older-than 1d",
                Realm::Pc,
                "Hardcore",
                Command::Update,
                json!({ "older_than": DAY }),
            ),
            (
                "--older-than 1d",
                Realm::Poe2,
                "Standard",
                Command::Update,
                json!({ "older_than": DAY }),
            ),
            ("", Realm::Pc, "Standard", Command::Download, json!({})),
            ("", Realm::Poe2, "Standard", Command::Download, json!({})),
            (
                "tabs t1",
                Realm::Pc,
                "Standard",
                place("t1", Fetch::Tab),
                json!({ "tabs": named("t1") }),
            ),
            (
                "tabs m1 --pages",
                Realm::Pc,
                "Standard",
                place("m1", Fetch::Pages),
                json!({ "tabs": named("m1"), "pages": true }),
            ),
            (
                "tabs s1",
                Realm::Pc,
                "Standard",
                place("s1", Fetch::Tab),
                json!({ "tabs": named("s1") }),
            ),
            (
                "characters ch1",
                Realm::Pc,
                "Standard",
                place("ch1", Fetch::Character),
                json!({ "characters": named("ch1") }),
            ),
        ];
        let (_s, account) = world(Seeded::home());
        for (line, realm, league, command, words) in table {
            let words: RequestWords = serde_json::from_value(words).unwrap();
            let typed = account
                .requested(Some(realm), Some(league), words, None)
                .unwrap();
            let clicked = command.request(realm, league).unwrap();
            assert_eq!(clicked, typed, "acq refresh {line}: {realm} {league}");
        }
    }

    /// What a map tab's click and its page's fetch: the tab with its page,
    /// and the page alone.
    #[test]
    fn a_map_tab_is_fetched_with_its_page_and_the_page_alone() {
        let (_s, account) = world(Seeded::home());
        let opened = account.open_read_only().unwrap();
        let fetched = |id: &str, fetch: Fetch| -> Vec<(String, String)> {
            let asked = place(id, fetch)
                .request(Realm::Pc, seeded::STANDARD)
                .unwrap();
            let plan = opened.compile_requested(&asked, harness::now()).unwrap();
            let actions = serde_json::to_value(&plan.actions).unwrap();
            let actions = actions.as_array().unwrap().iter();
            actions
                .filter(|a| a["id"].is_string())
                .map(|a| {
                    (
                        a["action"].as_str().unwrap().into(),
                        a["id"].as_str().unwrap().into(),
                    )
                })
                .collect()
        };
        let tab = ("fetch_tab".to_string(), "m1".to_string());
        let page = ("fetch_substash".to_string(), "s1".to_string());
        assert_eq!(fetched("m1", Fetch::Pages), [tab.clone(), page.clone()]);
        assert_eq!(fetched("m1", Fetch::Tab), [tab]);
        assert_eq!(fetched("s1", Fetch::Tab), [page]);
    }

    /// C240: the window's download of a league whole is what every door's
    /// is over the same worlds.
    #[test]
    fn c240_a_league_downloaded_is_the_league_whole() {
        for (table, realm, whole) in [
            (Seeded::home(), Realm::Pc, seeded::HOME_WHOLE),
            (Seeded::mage(), Realm::Poe2, seeded::MAGE_WHOLE),
        ] {
            let (_s, account) = world(table);
            let asked = Command::Download.request(realm, seeded::STANDARD).unwrap();
            let opened = account.open_read_only().unwrap();
            let plan = opened.compile_requested(&asked, harness::now()).unwrap();
            seeded::assert_fetches_whole(&json!({ "plan": plan }), whole);
        }
    }

    fn on(realm: &'static str, league: &'static str, command: Command<'static>) -> Click<'static> {
        Click::Command {
            realm,
            league,
            command,
        }
    }

    fn offer(shown: &Refreshes) -> OfferDocument {
        let offers = shown.document(&Plain).offers;
        offers.into_iter().next().expect("an offer")
    }

    /// `league` listed and its one tab, a map tab of three pages, fetched
    /// now: an Update there has nothing to fetch.
    fn charted(account: &Account, league: &str) {
        let params = json!({ "realm": "pc", "league": league });
        let listed = Endpoint::Stashes {
            realm: "pc".into(),
            league: league.into(),
        };
        let tab = json!({ "id": "c1", "name": "Charts", "type": "MapStash" });
        landed(account, listed, params.clone(), json!({ "stashes": [tab] }));
        let fetched = Endpoint::Stash {
            realm: "pc".into(),
            league: league.into(),
            id: "c1".into(),
            sub: None,
        };
        let page = |id: &str| json!({ "id": id, "name": id, "type": "MapStash", "metadata": { "items": 1 } });
        let body = json!({ "stash": { "id": "c1", "name": "Charts", "type": "MapStash", "items": [],
                                      "children": [page("s1"), page("s2"), page("s3")] } });
        landed(account, fetched, params, body);
    }

    /// A league's Update leaves the pages of its map and unique tabs out,
    /// so once it has nothing left to fetch those never fetched are offered
    /// in one command, beside the league whole; a click ends both.
    #[tokio::test]
    async fn a_leagues_update_offers_the_pages_it_leaves_out_in_one_command() {
        let (_s, account) = world(Seeded::home());
        charted(&account, "Fresh");
        let mut shown = account.refreshes().unwrap();
        let update = on("pc", "Fresh", Command::Update);
        assert!(shown.click(Ok(update)).await.unwrap());
        let said = shown.document(&Plain);
        let offers: Vec<&str> = said.offers.iter().map(|one| one.says.as_str()).collect();
        assert_eq!(offers.len(), 2, "{said:?}");
        assert!(
            offers[0].starts_with("Every tab and character in"),
            "{offers:?}"
        );
        assert_eq!(
            offers[1],
            "The pages of the map and unique tabs in Fresh (Path of Exile 1) that were not \
             downloaded in the last day: 3 requests."
        );
        assert_ne!(said.offers[0].number, said.offers[1].number);
        shown.click(Ok(Click::Offer(0))).await.unwrap_err();
        assert_eq!(shown.document(&Plain).offers, vec![]);
    }

    /// How a refresh ended stays its league's: a click in another keeps it,
    /// and the next in its own takes its place.
    #[tokio::test]
    async fn an_end_is_kept_until_its_own_league_is_clicked_again() {
        let (_s, account) = world(Seeded::home());
        charted(&account, "Fresh");
        charted(&account, "Other");
        let mut shown = account.refreshes().unwrap();
        let leagues = |shown: &Refreshes| -> (Option<String>, Vec<String>) {
            let said = shown.document(&Plain);
            let of = |round: acquisition_verbs::RoundDocument| round.league.unwrap().name;
            (said.round.map(of), said.ended.into_iter().map(of).collect())
        };
        let update = |league| Ok(on("pc", league, Command::Update));
        shown.click(update("Fresh")).await.unwrap();
        assert_eq!(leagues(&shown), (Some("Fresh".into()), vec![]));
        shown.click(update("Other")).await.unwrap();
        assert_eq!(
            leagues(&shown),
            (Some("Other".into()), vec!["Fresh".into()])
        );
        shown.click(update("Fresh")).await.unwrap();
        assert_eq!(
            leagues(&shown),
            (Some("Fresh".into()), vec!["Other".into()])
        );
        // an offer takes the place of its own league's end alone
        let maps = on("pc", "Fresh", place("c1", Fetch::Pages));
        shown.click(Ok(maps)).await.unwrap();
        assert_eq!(leagues(&shown), (None, vec!["Other".into()]));
    }

    /// `body` recorded as the answer of `endpoint`, now.
    fn landed(account: &Account, endpoint: Endpoint, params: Value, body: Value) {
        FactsWriter::open(&account.facts_path())
            .unwrap()
            .record(&endpoint, &params, 200, &body, harness::now())
            .unwrap();
    }

    /// C232: a map tab's click offers it with its pages, the count and the
    /// league said, and starts nothing. The offer stands through readings
    /// and a store that moved; the next click that asks for a refresh ends
    /// it, one refused too; and its own click, where its count has moved,
    /// starts nothing and offers it again.
    #[tokio::test]
    async fn an_offer_stands_until_the_next_click_and_a_count_that_moved_is_offered_again() {
        let (s, account) = world(Seeded::home());
        let maps = on("pc", "Standard", place("m1", Fetch::Pages));
        let mut shown = account.refreshes().unwrap();
        assert!(shown.click(Ok(maps)).await.unwrap());
        let first = offer(&shown);
        assert_eq!(
            (first.requests, first.says.as_str()),
            (
                // the league's list, the tab and its page
                3,
                "Maps and its pages in Standard (Path of Exile 1), however recently fetched: 3 requests, as last listed."
            )
        );
        assert_eq!(
            (first.realm, first.league.as_str()),
            (Realm::Pc, "Standard")
        );

        shown.read().await;
        let maps_listed =
            json!({ "stashes": [{ "id": "mm", "name": "Charts", "type": "MapStash" }] });
        let hardcore = Endpoint::Stashes {
            realm: "pc".into(),
            league: "Hardcore".into(),
        };
        landed(
            &account,
            hardcore,
            json!({ "league": "Hardcore" }),
            maps_listed,
        );
        shown.read().await;
        assert_eq!(offer(&shown), first, "no reading ends it");

        let refused = shown
            .click(Ok(Click::Offer(first.number + 1)))
            .await
            .unwrap_err();
        assert!(refused.to_string().contains("offered no more"), "{refused}");
        assert_eq!(shown.document(&Plain).offers, vec![], "a click refused");
        shown
            .click(Ok(Click::Offer(first.number)))
            .await
            .unwrap_err();

        shown.click(Ok(maps)).await.unwrap();
        let again = offer(&shown);
        assert_ne!(again.number, first.number);
        let page = |id: &str| json!({ "id": id, "name": id, "type": "MapStash", "metadata": { "items": 1 } });
        landed(
            &account,
            Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "m1".into(),
                sub: None,
            },
            json!({ "realm": "pc", "league": "Standard" }),
            json!({ "stash": { "id": "m1", "name": "Maps", "type": "MapStash", "items": [],
                               "children": [page("s1"), page("s2")] } }),
        );
        assert!(shown.click(Ok(Click::Offer(again.number))).await.unwrap());
        let moved = offer(&shown);
        assert_eq!(moved.requests, 4);
        assert!(moved.number != again.number, "{moved:?}");
        assert!(
            moved.says.starts_with(
                "Nothing was started: this was offered as 3 requests, and has changed since. Maps "
            ),
            "{moved:?}"
        );
        assert!(shown.document(&Plain).round.is_none());

        // a tab never fetched, in another league
        shown
            .click(Ok(on("pc", "Hardcore", place("mm", Fetch::Pages))))
            .await
            .unwrap();
        assert_eq!(
            offer(&shown).says,
            "Charts and its pages in Hardcore (Path of Exile 1), however recently fetched: 2 requests, \
             as last listed. None of its pages is known here yet: those it has follow, and are not counted."
        );
        assert!(
            matches!(frontend(&s.mock).observe().await, Ok(None)),
            "no daemon"
        );
    }

    /// C232: Update of a league with nothing a day old says so and offers
    /// the league whole, whatever its age.
    #[tokio::test]
    async fn an_update_with_nothing_to_fetch_offers_the_league_whole() {
        let (s, account) = world(Seeded::mage());
        let mut shown = account.refreshes().unwrap();
        shown
            .click(Ok(on("poe2", "Standard", Command::Update)))
            .await
            .unwrap();
        let said = shown.document(&Plain);
        let round = said.round.expect("the click's answer");
        assert_eq!((round.job_id, round.open), (None, false));
        assert!(
            round
                .applied
                .starts_with("nothing to do in poe2/Standard: "),
            "{round:?}"
        );
        assert_eq!(
            offer(&shown).says,
            "Every character in Standard (Path of Exile 2), however recently fetched: 2 requests, \
             as last listed."
        );
        assert!(
            matches!(frontend(&s.mock).observe().await, Ok(None)),
            "no daemon"
        );
    }
}
