//! The idle verdict: the clock, the connections, the queue and the
//! limiter's history.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::harness::*;
use crate::daemon::*;

#[tokio::test]
async fn a_halted_daemon_with_only_waiting_jobs_is_idle() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let id = daemon
        .submit("fetch".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    {
        let s = daemon.shared.lock().unwrap();
        assert!(
            Daemon::has_live_jobs(&s, false, &|_| false),
            "a waiting job keeps an unhalted daemon up"
        );
        assert!(
            !Daemon::has_live_jobs(&s, true, &|_| false),
            "…but not a halted one: the queue is on disk"
        );
    }
    daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get_mut(&id)
        .unwrap()
        .start(daemon.unix_now());
    assert!(
        Daemon::has_live_jobs(&daemon.shared.lock().unwrap(), true, &|_| false),
        "a running job keeps even a halted daemon up"
    );
    finish_harness(None, &log);
}

/// C3's idle verdict, read on the daemon's clock: a fresh daemon is
/// not idle until the knob elapses; a connection, a waiting job and
/// any activity each hold it; a rails halt lets a daemon idle out over
/// its waiting queue, which stays on disk (C25).
#[test]
fn idle_verdict_follows_the_clock_the_connections_and_the_queue() {
    let clock = Arc::new(ParkingClock::new());
    let (daemon, log) = test_daemon_with(
        Boundary::Clock,
        Provider::mock(BASE),
        refused(),
        clock.clone(),
        tripwire_config(),
    );
    let knob = IDLE_SHUTDOWN;
    assert!(!daemon.is_idle(knob), "a fresh daemon's activity is now");
    clock.advance(knob - Duration::from_secs(1));
    assert!(!daemon.is_idle(knob), "one second short of the knob");
    clock.advance(Duration::from_secs(1));
    assert!(daemon.is_idle(knob), "the knob elapsed on the clock");

    daemon.connections.store(1, Ordering::SeqCst);
    assert!(!daemon.is_idle(knob), "a connection holds the daemon");
    daemon.connections.store(0, Ordering::SeqCst);
    assert!(daemon.is_idle(knob));

    let id = daemon
        .submit("fetch".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    assert!(!daemon.is_idle(knob), "a waiting job holds the daemon");
    daemon.cancel(id).unwrap();
    assert!(
        !daemon.is_idle(knob),
        "the submit was activity: the knob starts over"
    );
    clock.advance(knob);
    assert!(daemon.is_idle(knob), "nothing live, the knob elapsed again");

    let waiting = daemon
        .submit("fetch".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    clock.advance(knob);
    assert!(
        !daemon.is_idle(knob),
        "the waiting job holds an unhalted daemon"
    );
    // GGG's 429 (it names its policy): a ladder trip, not a block (C129).
    let ggg = json!({ "x-rate-limit-policy": "dispatcher-test-policy" });
    daemon.choke.rails().record(&crate::rails::SendReport {
        method: "HEAD",
        route: "fetch",
        url_path: "/fetch",
        status: Some(429),
        error: None,
        ok: false,
        counted: false,
        rate: &Value::Null,
        shape: None,
        headers: &ggg,
        wait: Duration::ZERO,
        session_set: false,
    });
    assert!(daemon.rails().halted().is_some(), "the tripwire tripped");
    assert!(
        daemon.is_idle(knob),
        "a halted daemon idles out over its waiting queue"
    );
    assert_eq!(
        daemon.shared.lock().unwrap().jobs[&waiting].info().state,
        JobState::Waiting,
        "the queue is still there for the successor"
    );
    finish_harness(None, &log);
}

/// The verdict's fourth clause: a counted hit inside a policy window
/// holds an otherwise idle daemon until the window passes on the clock
/// (C3: "stays up to 300 s"), so a successor never has to assume the
/// worst about hits it cannot see.
#[tokio::test]
async fn idle_verdict_waits_for_limiter_history_to_leave_the_window() {
    let policy = "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:300:60\r\nX-Rate-Limit-Account-State: 0:300:0\r\n";
    let responses = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/fetch",
            status: "204 No Content",
            headers: policy.into(),
            body: String::new(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "200 OK",
            headers: policy.replace("0:300:0", "1:300:0"),
            body: r#"{"items":["done"]}"#.into(),
        },
    ];
    let (transport, requests, ends) = scripted_transport(responses);
    let clock = Arc::new(ParkingClock::new());
    let (daemon, log_path) = test_daemon(Boundary::Clock, transport, clock.clone());
    let dispatcher = tokio::spawn(daemon.clone().dispatcher());
    let id = daemon
        .submit("fetch".into(), json!({}), 0, "test".into(), None)
        .unwrap();
    let (info, _) = wait_terminal(&daemon, id).await;
    assert_eq!(info.state, JobState::Done);
    assert_whole(&ends);

    // A knob shorter than the window: the default hour outlasts every
    // policy window, so the clause this test stages shows only under a
    // knob a person set short.
    let knob = Duration::from_secs(60);
    clock.advance(knob);
    assert!(
        daemon.choke.is_live() && !daemon.is_idle(knob),
        "a hit inside the 300 s window holds the daemon past the knob"
    );
    clock.advance(Duration::from_secs(300));
    assert!(
        !daemon.choke.is_live() && daemon.is_idle(knob),
        "the window passed on the clock: nothing left to keep"
    );
    finish_harness_wire(dispatcher, &log_path, &requests);
}

/// C3: the default idle exit is an hour, and a live job holds
/// the daemon past it however long the job waits. A job running under a
/// manual clock advanced two hours keeps the daemon up, its submit two
/// hours gone and no connection since. The hour runs from the last
/// connection, submit or job's end: the job's end starts it again, so
/// the daemon is still there an hour less a second after the job and
/// leaves at the hour, never at the job's end (leaving at once would
/// have the next command's fresh daemon probe every route again). A
/// cancel's end is the same. The stamp is made under the lock that makes
/// the job terminal, which the verdict reads it under, so no verdict
/// sees the job ended with the hour spent; that place is held by
/// reading, as no seam opens the instant between them.
#[test]
fn idle_verdict_a_live_job_holds_the_daemon_past_the_hour() {
    let clock = Arc::new(ParkingClock::new());
    let (daemon, log) = test_daemon(Boundary::Clock, refused(), clock.clone());
    assert_eq!(
        IDLE_SHUTDOWN,
        Duration::from_secs(3600),
        "the default is the hour"
    );
    let id = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get_mut(&id)
        .unwrap()
        .start(daemon.unix_now());
    clock.advance(2 * IDLE_SHUTDOWN);
    assert!(
        !daemon.is_idle(IDLE_SHUTDOWN),
        "a running job two hours on holds the daemon"
    );
    daemon.finish(id, Outcome::Success { payload: json!({}) });
    assert!(
        !daemon.is_idle(IDLE_SHUTDOWN),
        "the job's end is activity: the daemon stays"
    );
    clock.advance(IDLE_SHUTDOWN - Duration::from_secs(1));
    assert!(
        !daemon.is_idle(IDLE_SHUTDOWN),
        "a second short of an hour after the job's end"
    );
    clock.advance(Duration::from_secs(1));
    assert!(
        daemon.is_idle(IDLE_SHUTDOWN),
        "an hour after the job's end, nothing holds the daemon"
    );

    // A cancel's end too: a job waiting two hours, then cancelled with no
    // other activity, leaves the daemon its hour.
    let waiting = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    clock.advance(2 * IDLE_SHUTDOWN);
    daemon.cancel(waiting).unwrap();
    assert!(
        !daemon.is_idle(IDLE_SHUTDOWN),
        "the cancel ended a job: the daemon stays"
    );
    clock.advance(IDLE_SHUTDOWN);
    assert!(
        daemon.is_idle(IDLE_SHUTDOWN),
        "an hour after the cancel, nothing holds the daemon"
    );
    finish_harness(None, &log);
}

/// C3 (the idle default, an hour): the protocol's field doc says the
/// default the daemon starts with, read from the daemon's own constant,
/// so the doc a frontend's author reads cannot drift from it again (it
/// said 60 after the default became 3600).
#[test]
fn the_protocols_idle_doc_says_the_daemons_default() {
    let protocol = include_str!("../../../../acquisition-protocol/src/protocol.rs");
    let said = format!("default {}, one hour", IDLE_SHUTDOWN.as_secs());
    assert!(
        protocol.contains(&said),
        "the protocol's `idle_shutdown_seconds` doc does not say `{said}`"
    );
}

/// C217: a daemon whose only work waits under a closure at the cap, an
/// hour, its trial not out, idles out over it: the closure is on file
/// and the next daemon holds the job. Under a shorter closure, or one at
/// the cap whose trial is out, the job holds the daemon still.
#[test]
fn a_daemon_whose_work_waits_under_a_closure_at_the_cap_idles_out() {
    use crate::ladder::{Admit, Heard, Lane};
    let clock = Arc::new(ParkingClock::new());
    let (daemon, log) = test_daemon(Boundary::Clock, refused(), clock.clone());
    let knob = IDLE_SHUTDOWN;
    let waiting = daemon
        .submit("fetch".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    clock.advance(knob);
    assert!(!daemon.is_idle(knob), "the waiting job holds the daemon");

    let ladder = daemon.choke.ladder();
    let lane = Lane {
        key: "fetch".into(),
        routes: vec!["fetch".into()],
    };
    let limited = |asked| Heard::of(Some(429), false, false, Some(asked), None);
    let Admit::Go(ticket) = ladder.admit("fetch") else {
        panic!("no closure yet")
    };
    ladder.answer(ticket, &limited(0), &lane);
    assert!(
        !daemon.is_idle(knob),
        "under a minute's closure the job holds the daemon"
    );

    clock.advance(crate::ladder::FLOOR);
    let Admit::Go(trial) = ladder.admit("fetch") else {
        panic!("the closure's trial is due")
    };
    ladder.answer(trial, &limited(3600), &lane);
    assert!(ladder.at_cap("fetch"), "closed again for the cap");
    assert!(
        daemon.is_idle(knob),
        "under a closure at the cap the waiting job holds nothing"
    );
    assert_eq!(
        daemon.shared.lock().unwrap().jobs[&waiting].info().state,
        JobState::Waiting,
        "the job is still there for the successor"
    );

    clock.advance(crate::ladder::CAP);
    let Admit::Go(out) = ladder.admit("fetch") else {
        panic!("the closure's trial is due")
    };
    assert!(
        !daemon.is_idle(knob),
        "a trial out is a send on the wire, which holds the daemon"
    );
    drop(out);
    finish_harness(None, &log);
}

/// C217 through a fan-out: a client's parent holding its result runs no
/// task of its own, so it holds the daemon only through its children. With
/// every unfinished child waiting under a closure at the cap, the daemon
/// idles out over the tree, all of it still there for the successor; a
/// child not under it holds the daemon. While the parent's own task still
/// holds its slot (it is concluding), the parent holds the daemon.
#[test]
fn a_fan_out_whose_unfinished_children_wait_at_the_cap_idles_out() {
    use crate::ladder::{Admit, Heard, Lane};
    let clock = Arc::new(ParkingClock::new());
    let (daemon, log) = test_daemon(Boundary::Clock, refused(), clock.clone());
    let knob = IDLE_SHUTDOWN;
    let parent = daemon
        .submit("fetch".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get_mut(&parent)
        .unwrap()
        .start(daemon.unix_now());
    let done = daemon.submit_child(parent, "fetch", json!({})).unwrap();
    let waiting = daemon.submit_child(parent, "fetch", json!({})).unwrap();
    daemon.finish(done, Outcome::Success { payload: json!({}) });
    daemon.conclude(parent, Outcome::Success { payload: json!({}) });
    clock.advance(knob);
    assert!(!daemon.is_idle(knob), "the waiting child holds the daemon");

    let ladder = daemon.choke.ladder();
    let lane = Lane {
        key: "fetch".into(),
        routes: vec!["fetch".into()],
    };
    let Admit::Go(ticket) = ladder.admit("fetch") else {
        panic!("no closure yet")
    };
    ladder.answer(
        ticket,
        &Heard::of(Some(429), false, false, Some(3600), None),
        &lane,
    );
    assert!(ladder.at_cap("fetch"), "closed for the cap");
    assert!(
        daemon.is_idle(knob),
        "a parent holding its result, its one unfinished child under a closure at the cap, holds nothing"
    );
    {
        let s = daemon.shared.lock().unwrap();
        assert!(
            s.jobs[&parent].deferred().is_some(),
            "the parent holds its result"
        );
        assert_eq!(s.jobs[&waiting].info().state, JobState::Waiting);
    }

    daemon
        .shared
        .lock()
        .unwrap()
        .active_jobs
        .insert(parent, "fetch".into());
    assert!(
        !daemon.is_idle(knob),
        "a parent whose own task still holds its slot holds the daemon"
    );
    daemon.shared.lock().unwrap().active_jobs.remove(&parent);

    daemon.submit_child(parent, "sleep", json!({})).unwrap();
    clock.advance(knob);
    assert!(
        !daemon.is_idle(knob),
        "a child not under the closure holds the daemon"
    );
    finish_harness(None, &log);
}
