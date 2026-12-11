//! The dead bearer: an access token the provider rejects is refreshed
//! before the account's next send made after it, and no send reads it
//! once its 401 has landed (one that read it before may still go).
//!
//! C158, a scenario crosses the daemon's frontend boundary only: every
//! scenario here is a door facing a server the scenario builds itself
//! ([`Server::own`]), each as its own doc says: the bearer-aware server
//! answers by the bearer sent and records nothing, the recording server
//! answers by path and bearer and records every request, the Cloudflare
//! server answers its first GET with a 401 by arrival, the renaming
//! server answers every refresh with the account under a new name (C201)
//! and holds a refresh and a GET; the session the
//! provider will reject is seeded through the door's sessions with its
//! expiry on the clock's wall, as an install writes it; a job is a
//! client's submit awaited through the protocol; a restart is a second
//! door that restores as a start does ([`DoorBuilder::restore`]). What a
//! scenario reads is the protocol's answers, the journal, its server's
//! record and its own credential store.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::*;
use crate::transport::{Reply, reply};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tokio::sync::{mpsc, oneshot};

/// The bearer a request carried, without `Bearer `; empty for none.
fn bearer_of(request: &mockggg::HttpRequest) -> String {
    request
        .headers
        .get("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("")
        .to_string()
}

/// The token route's answer to any grant: the fresh bearer, rotated.
fn rotated(fresh_bearer: &str) -> (&'static str, String, String) {
    (
        "200 OK",
        TOKEN_HEADERS.to_string(),
        token_body(fresh_bearer, "rt-rotated", "scenario-user"),
    )
}

/// An API answer's rate headers under `policy`.
fn api_headers(policy: &str) -> String {
    format!(
        "X-Rate-Limit-Policy: {policy}\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n"
    )
}

/// A server that answers by *what was sent*, not by position in a
/// script: a stale bearer gets 401 on any route (on GETs only when
/// `probe_checks_bearer` is false — whether GGG's HEAD checks the
/// bearer is unobserved, so both shapes are driven), the token
/// endpoint rotates to a fresh one, everything else succeeds. The
/// scenario's own transport ([`Server::own`]). Scenario tests assert
/// invariants over the journal, so the server must not encode the
/// expected sequence.
fn bearer_aware_server(
    stale_bearer: &'static str,
    fresh_bearer: &'static str,
    probe_checks_bearer: bool,
) -> Server {
    Server::own(move |request: mockggg::HttpRequest| {
        let bearer = bearer_of(&request);
        let api = api_headers("scenario-policy");
        let (status, headers, body) = if request.path == "/token" {
            rotated(fresh_bearer)
        } else if bearer == stale_bearer && (probe_checks_bearer || request.method != "HEAD") {
            (
                "401 Unauthorized",
                api,
                r#"{"error":"expired"}"#.to_string(),
            )
        } else if request.method == "HEAD" {
            ("204 No Content", api, String::new())
        } else {
            ("200 OK", api, r#"{"characters":[]}"#.to_string())
        };
        let answer = reply(status, &headers, &body);
        async move { answer }
    })
}

/// `scenario-user` holding `at-old`, issued an hour before it expires on
/// `clock`'s wall (as an install writes the expiry), beside `rt-old`.
fn stale_session(clock: &ParkingClock) -> Sessions {
    let mut sessions = Sessions::with(AuthSession {
        access_token: Some("at-old".into()),
        access_expires_at: Some(clock.wall() + Duration::from_secs(3600)),
        refresh_token: Some("rt-old".into()),
        keyring: "ok".into(),
        ..AuthSession::of(HARNESS_ID)
    });
    sessions.identify("uuid-scenario-user", "scenario-user");
    sessions
}

/// Seconds since midnight from a journal `ts`; enough to reason about a
/// scenario that starts the day at the manual wall origin.
fn ts_seconds(line: &Value) -> u64 {
    let ts = line["ts"].as_str().expect("ts is a string");
    assert!(ts.starts_with("2000-01-01T"), "manual-clock stamp: {ts}");
    let hms: Vec<u64> = ts[11..19].split(':').map(|p| p.parse().unwrap()).collect();
    hms[0] * 3600 + hms[1] * 60 + hms[2]
}

/// A client's submit of `kind` with `params`, as a frontend sends it.
async fn submit_with(door: &mut Door, kind: &str, params: Value) -> JobId {
    let submit = Request::Submit {
        kind: kind.into(),
        params,
        priority: 0,
        submitted_by: "test".into(),
        account: None,
    };
    match door.request(submit).await {
        Response::Submitted { id } => id,
        other => panic!("a submit of {kind} answered {other:?}"),
    }
}

/// A client's `characters` job, submitted and awaited to its end.
async fn characters_job(door: &mut Door) -> (JobInfo, Outcome) {
    let id = door.submit("characters", None).await;
    door.await_terminal(id).await
}

/// The methods of a journal's sends, in order.
fn methods_of(sends: &[Value]) -> Vec<&str> {
    sends
        .iter()
        .map(|l| l["method"].as_str().unwrap())
        .collect()
}

/// A daemon holding a token the wall clock says is valid, which the
/// provider rejects (C87): one job meets the 401, and the journal
/// after it must read refresh, then sends under the new bearer — never
/// the rejected bearer again. `probe_checks_bearer` picks which send
/// meets the 401: the HEAD probe, or the GET behind a probe that
/// passed; the journal's methods are `methods`.
fn rejected_access_token_scenario(probe_checks_bearer: bool, methods: [&str; 4]) {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    Door::open(
        bearer_aware_server("at-old", "at-new", probe_checks_bearer),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let first = characters_job(&mut door).await;
        // The degraded route's cooldown (`PROBE_COOLDOWN`): a failed probe
        // closes the route that long, and nothing parks on its end, so the
        // hand crosses it; the second job is then decided by the session,
        // not by the closed route. Where the GET met the 401 the probe
        // passed, and the move crosses nothing the second job meets.
        door.advance(crate::ratelimit::PROBE_COOLDOWN + Duration::from_secs(1));
        let second = characters_job(&mut door).await;
        let sends = door.journal();
        assert_rejected_bearer_refreshed(&sends, &first, &second);
        assert_eq!(methods_of(&sends), methods, "{sends:?}");
        door.finish().await;
    });
}

/// What both shapes must show (C87), past the journal oracles the
/// scenario's finish runs: exactly one 401 in the whole run (the rejected
/// bearer is never sent again), the send after it the refresh, the first
/// job failed saying so, the second job finished under the refreshed
/// bearer.
fn assert_rejected_bearer_refreshed(
    sends: &[Value],
    first: &(JobInfo, Outcome),
    second: &(JobInfo, Outcome),
) {
    let unauthorized: Vec<usize> = sends
        .iter()
        .enumerate()
        .filter(|(_, l)| l["status"] == 401)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(unauthorized.len(), 1, "exactly one 401: {sends:?}");
    let after = &sends[unauthorized[0] + 1];
    assert!(
        after["method"] == "POST" && after["route"] == "oauth-token",
        "the send after the 401 is the refresh: {sends:?}"
    );
    assert_eq!(first.0.state, JobState::Failed, "{sends:?}");
    let Outcome::Failure { error, .. } = &first.1 else {
        panic!("the job that met the 401 has a failure outcome")
    };
    assert!(
        error.contains("401") && error.contains("rejected") && error.contains("refreshes"),
        "the failure names the rejection: {error}"
    );
    assert_eq!(second.0.state, JobState::Done, "{:?}\n{sends:?}", second.1);
}

/// C87 on the probe: the HEAD carries the rejected bearer and lands
/// 401. Breaker: drop `reject_access_token` from the probe job's
/// failure arm and the second job's probe re-sends the same bearer — a
/// second 401, and the journal rule fails on it.
#[test]
fn rejected_access_token_on_the_probe_is_refreshed_before_the_next_send() {
    rejected_access_token_scenario(true, ["HEAD", "POST", "HEAD", "GET"]);
}

/// C87 on the GET: the probe passes without checking the bearer and
/// the GET behind it lands 401. Breaker: drop `reject_access_token`
/// from `api_get` and the second job's GET re-sends the same bearer — a
/// second 401, and the journal rule fails.
#[test]
fn rejected_access_token_on_the_get_is_refreshed_before_the_next_send() {
    rejected_access_token_scenario(false, ["HEAD", "GET", "POST", "GET"]);
}

/// One arrival at [`bearer_recording_server`] in its held phase: the
/// method, the bearer, and whether the server had already *answered* a
/// 401 by then.
type Arrival = (String, String, bool);

/// What the scenario holds of [`bearer_recording_server`]: its arrivals
/// in the held phase, the switch into that phase, a message per held GET
/// as it arrives (the arrival barrier) and the release of the held GETs.
struct Recording {
    arrivals: Arc<Mutex<Vec<Arrival>>>,
    holding: Arc<AtomicBool>,
    held: mpsc::UnboundedReceiver<()>,
    release: watch::Sender<bool>,
}

/// A server for the concurrent shape of C87: HEAD always 204, one
/// policy per path's first segment, so `/character` and `/character/x`
/// share a lane (C222, a send's start) and `/stash` has its own, every
/// GET answered. Until `holding` is set it records
/// nothing and holds nothing: the jobs that learn the routes run
/// through it. Once set, every HEAD and GET is recorded on arrival —
/// method, bearer, and whether this server had already *answered* a 401
/// by then — and a GET carrying the stale bearer is announced on `held`
/// and held until `release`, then answered 401. The token endpoint
/// rotates to the fresh bearer. The scenario's own transport; its halves
/// come back through `recording`.
fn bearer_recording_server(
    stale_bearer: &'static str,
    fresh_bearer: &'static str,
    recording: oneshot::Sender<Recording>,
) -> Server {
    let arrivals: Arc<Mutex<Vec<Arrival>>> = Arc::default();
    let holding = Arc::new(AtomicBool::new(false));
    let (held_tx, held) = mpsc::unbounded_channel();
    let answered_401 = Arc::new(AtomicBool::new(false));
    let (release, released) = watch::channel(false);
    let _ = recording.send(Recording {
        arrivals: arrivals.clone(),
        holding: holding.clone(),
        held,
        release,
    });
    Server::own(move |request: mockggg::HttpRequest| {
        let bearer = bearer_of(&request);
        let segment = request.path.split('/').nth(1).unwrap_or_default();
        let api = api_headers(&format!("scenario-{segment}"));
        let held_phase = holding.load(Ordering::SeqCst);
        if request.path != "/token" && held_phase {
            arrivals.lock().unwrap().push((
                request.method.clone(),
                bearer.clone(),
                answered_401.load(Ordering::SeqCst),
            ));
        }
        let held = request.path != "/token"
            && request.method != "HEAD"
            && held_phase
            && bearer == stale_bearer;
        if held {
            let _ = held_tx.send(());
        }
        let (answered_401, mut released) = (answered_401.clone(), released.clone());
        let method = request.method.clone();
        let path = request.path.clone();
        async move {
            let (status, headers, body) = if path == "/token" {
                rotated(fresh_bearer)
            } else if method == "HEAD" {
                ("204 No Content", api, String::new())
            } else if held {
                while !*released.borrow_and_update() {
                    if released.changed().await.is_err() {
                        return Reply::Failed("the held request's release was dropped".into());
                    }
                }
                answered_401.store(true, Ordering::SeqCst);
                (
                    "401 Unauthorized",
                    api,
                    r#"{"error":"expired"}"#.to_string(),
                )
            } else {
                (
                    "200 OK",
                    api,
                    r#"{"characters":[],"stashes":[]}"#.to_string(),
                )
            };
            reply(status, &headers, &body)
        }
    })
}

/// C87 across a send's start (C222). Three jobs on three routes hold the
/// same valid token; the first two, on two lanes, start 200 ms apart and
/// are held by the server, and the third waits, holding what it
/// learned: queued behind the first's lane when its route was learned
/// up front, or with its HEAD probe on the spacing when it was not, the
/// clock standing still under the held two. The held two are
/// then answered 401. The rejection is published before the rejecting
/// send ends, and the waiter reads the session at each try at its step:
/// it finds no token, refreshes, and sends the new one. A session
/// cleared after the rejecting send had ended would let the waiter send
/// its copy of the rejected bearer. The routes are learned by jobs of
/// their own, answered before the server holds anything. Returns the
/// server's arrivals in the held phase, the journal's sends from it and
/// the three jobs' outcomes.
fn rejected_bearer_at_the_start(
    learn_third_route: bool,
    assert: impl FnOnce(&[Arrival], &[Value], &[(JobInfo, Outcome)]) + 'static,
) {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    let (recording, recorded) = oneshot::channel();
    Door::open(
        bearer_recording_server("at-old", "at-new", recording),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let Recording {
            arrivals,
            holding,
            mut held,
            release,
        } = recorded
            .await
            .expect("the door built the scenario's server");
        let jobs = [
            ("characters", json!({})),
            ("stashes", json!({})),
            ("character", json!({"name": "x"})),
        ];
        // The first two routes are always learned first, so their GETs
        // are what the server holds; the third is learned too, onto the
        // first's lane, or left for its job's probe to wait out the
        // spacing. A route is learned by a job of its own, its probe and
        // its GET answered.
        let learned = if learn_third_route { 3 } else { 2 };
        for (kind, params) in &jobs[..learned] {
            let id = submit_with(&mut door, kind, params.clone()).await;
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(
                job.state,
                JobState::Done,
                "{kind} learns its route: {outcome:?}"
            );
        }
        let before = door.journal().len();

        holding.store(true, Ordering::SeqCst);
        let mut ids = Vec::new();
        for (kind, params) in jobs {
            ids.push(submit_with(&mut door, kind, params).await);
        }
        // The arrival barrier: two GETs held at the server, the second
        // let go by the spacing the scenario's hand waits out, as the
        // clock stands still under a held request; then the runtime
        // quiet, every task parked on what it waits for (the third job
        // queued behind its lane, or its probe on the spacing).
        for k in 0..2 {
            door.await_behind_own_holds("awaiting two GETs held at the server", held.recv())
                .await
                .expect("the server announces each held GET");
            if k == 0 {
                door.advance(crate::ratelimit::SPACING);
            }
        }
        door.quiet().await;
        let gets = |arrivals: &[Arrival]| arrivals.iter().filter(|(m, _, _)| m == "GET").count();
        assert_eq!(
            gets(&arrivals.lock().unwrap()),
            2,
            "the third send must be waiting, not on the wire"
        );
        assert!(
            arrivals.lock().unwrap().iter().all(|(m, _, _)| m == "GET"),
            "the third route's probe must be waiting, not on the wire"
        );
        release.send(true).unwrap();
        let mut outcomes = Vec::new();
        for id in ids {
            outcomes.push(door.await_terminal(id).await);
        }
        let sends = door.journal().split_off(before);
        let arrivals = arrivals.lock().unwrap().clone();
        assert(&arrivals, &sends, &outcomes);
        door.finish().await;
    });
}

/// What both waiting shapes must show, at the server where dispatch
/// order is visible and over the journal: no send carrying the
/// rejected bearer arrives after a 401 has been answered; the two
/// held GETs carried it; the refresh reached the wire; a send under
/// the refreshed bearer followed; the two held jobs failed on their
/// 401 (one of them, and only one, saying the token was cleared) and
/// the third job never met one.
fn assert_rejected_bearer_not_dispatched(
    arrivals: &[Arrival],
    sends: &[Value],
    outcomes: &[(JobInfo, Outcome)],
) {
    assert!(
        !arrivals
            .iter()
            .any(|(_, bearer, after_401)| bearer == "at-old" && *after_401),
        "a send carried the rejected bearer after a 401 had been answered: {arrivals:?}"
    );
    assert_eq!(
        arrivals
            .iter()
            .filter(|(m, b, _)| m == "GET" && b == "at-old")
            .count(),
        2,
        "the two held GETs carried the old bearer: {arrivals:?}"
    );
    assert!(
        arrivals
            .iter()
            .any(|(m, b, after)| m == "GET" && b == "at-new" && *after),
        "the waiting job's GET went out under the refreshed bearer: {arrivals:?}"
    );
    assert!(
        sends
            .iter()
            .any(|l| l["method"] == "POST" && l["route"] == "oauth-token"),
        "the refresh reached the wire: {sends:?}"
    );
    // Whatever this server's body does to the third job afterwards is
    // not the point.
    let errors: Vec<&str> = outcomes
        .iter()
        .map(|(_, outcome)| match outcome {
            Outcome::Failure { error, .. } => error.as_str(),
            _ => "",
        })
        .collect();
    assert_eq!(
        errors.iter().filter(|e| e.contains("401")).count(),
        2,
        "the two held jobs failed on their 401: {errors:?}"
    );
    assert!(
        !errors[2].contains("401"),
        "the waiting job never met a 401: {}",
        errors[2]
    );
    // One 401 cleared the token; the other met it cleared already, and
    // only the first says so. Killed mutant:
    // `SessionBearer::cleared_at` answering `Some` for every send, and
    // both held jobs say their 401 cleared it.
    assert_eq!(
        errors
            .iter()
            .filter(|e| e.contains("the next send refreshes"))
            .count(),
        1,
        "only the job whose 401 cleared the token says so: {errors:?}"
    );
}

/// The waiting job is on the first's lane, so the dispatcher keeps it
/// queued until that lane's send ends (one job per lane), and it reads
/// the session when it is picked. Breakers: make `SessionBearer::token`
/// return `expected` regardless, or end the send in the limiter before
/// the choke's `rejected` call — the third arrival carries the rejected
/// bearer and this fails. A send that read its token before waiting on
/// its lane is
/// `c222_a_send_waiting_on_its_lane_reads_the_cleared_token_at_its_next_try`.
#[test]
fn rejected_access_token_is_not_dispatched_by_a_job_queued_on_its_lane_after_its_401() {
    rejected_bearer_at_the_start(true, assert_rejected_bearer_not_dispatched);
}

/// C87 at a send's start (C222), the mechanism itself: a send that read
/// the token and waits on its busy lane reads it afresh at its next try.
/// Two sends on one lane are started as the dispatcher never starts two
/// (it keeps one job per lane), through the component's own door to a
/// job's work: the first, under `at-old`, is held at the server; the
/// second has its token and waits for the lane. The first is answered
/// 401; its rejection is published before its send ends, so the second,
/// woken by that end, finds the session cleared, refreshes, and its GET
/// carries `at-new`. Breaker: read the bearer's token once, before the
/// start's loop, and the second GET carries the rejected `at-old`.
#[test]
fn c222_a_send_waiting_on_its_lane_reads_the_cleared_token_at_its_next_try() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    let (recording, recorded) = oneshot::channel();
    Door::open(
        bearer_recording_server("at-old", "at-new", recording),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let Recording {
            arrivals,
            holding,
            mut held,
            release,
        } = recorded
            .await
            .expect("the door built the scenario's server");
        let jobs = [
            ("characters", json!({})),
            ("character", json!({"name": "x"})),
        ];
        for (kind, params) in &jobs {
            let id = submit_with(&mut door, kind, params.clone()).await;
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(
                job.state,
                JobState::Done,
                "{kind} learns its route: {outcome:?}"
            );
        }
        holding.store(true, Ordering::SeqCst);
        let daemon = door.daemon().clone();
        // The account `stale_session` identifies.
        const ACCOUNT: &str = "uuid-scenario-user";
        let run = |id: JobId, (kind, params): (&'static str, Value)| {
            let daemon = daemon.clone();
            tokio::spawn(async move {
                let (route, _) = daemon
                    .keyed_route_for(kind, &params, Some(ACCOUNT))
                    .expect("a network kind");
                let ready = daemon.choke.now();
                daemon
                    .execute_inner(id, kind, params, Some(route), Some(ACCOUNT), ready)
                    .await
            })
        };
        let [first, second] = jobs;
        let first = run(9_001, first);
        door.await_behind_own_holds("awaiting the first GET held", held.recv())
            .await
            .expect("the server announces the held GET");
        // The clock stands under the held GET: the spacing passes by the
        // scenario's hand, and the second waits on its lane alone.
        door.advance(crate::ratelimit::SPACING);
        let second = run(9_002, second);
        door.quiet().await;
        assert_eq!(
            *arrivals.lock().unwrap(),
            [("GET".to_string(), "at-old".to_string(), false)],
            "the second waits for its lane, its token read"
        );
        release.send(true).unwrap();
        let second = tokio::time::timeout(HANG, second)
            .await
            .expect("the second send lands")
            .unwrap();
        assert!(matches!(second, Ok(Outcome::Success { .. })), "{second:?}");
        let _ = tokio::time::timeout(HANG, first).await;
        let arrivals = arrivals.lock().unwrap().clone();
        assert_eq!(
            arrivals,
            [
                ("GET".to_string(), "at-old".to_string(), false),
                ("GET".to_string(), "at-new".to_string(), true),
            ],
            "the second GET carries the refreshed bearer, never the rejected one"
        );
        door.finish().await;
    });
}

/// The waiting send is the third route's HEAD probe, waiting out the
/// spacing behind the two GETs. Once they land 401 it reads the cleared
/// session, refreshes and probes under the new bearer: the probe on the
/// wire carries `at-new`, and in the journal it follows the token POST.
/// Breaker: read the bearer's token once, before the start's loop — the
/// probe carries the rejected bearer after the 401.
#[test]
fn rejected_access_token_is_not_dispatched_by_a_waiting_probe_after_its_401() {
    rejected_bearer_at_the_start(false, |arrivals, sends, outcomes| {
        assert_rejected_bearer_not_dispatched(arrivals, sends, outcomes);
        assert!(
            arrivals
                .iter()
                .any(|(m, b, after)| m == "HEAD" && b == "at-new" && *after),
            "the waiting probe went out under the refreshed bearer: {arrivals:?}"
        );
        let refresh = sends
            .iter()
            .position(|l| l["method"] == "POST" && l["route"] == "oauth-token")
            .expect("the refresh is journaled");
        let probe = sends
            .iter()
            .position(|l| {
                l["method"] == "HEAD"
                    && crate::ratelimit::split_endpoint_key(l["route"].as_str().unwrap()).0
                        == "character"
            })
            .expect("the third route's probe is journaled");
        assert!(
            probe > refresh,
            "the waiting probe went out after the refresh, not before: {sends:?}"
        );
    });
}

/// What a scenario holds of [`twice_stale_server`]: the switch into its
/// held phase, a message per held GET as it arrives, carrying the bearer
/// it carried, a release per bearer it holds, each held refresh's
/// arrival, and the permits that release them, one a refresh.
struct TwiceStale {
    holding: Arc<AtomicBool>,
    held: mpsc::UnboundedReceiver<String>,
    release_old: watch::Sender<bool>,
    release_new: watch::Sender<bool>,
    refreshing: mpsc::UnboundedReceiver<()>,
    release_refresh: Arc<tokio::sync::Semaphore>,
}

/// A server for C87's one retry: HEAD always 204, one policy per path.
/// Until `holding` is set it holds nothing and answers every GET. Once
/// set, a GET carrying `at-old` or `at-new` is announced on `held` with
/// its bearer and held until that bearer's release, then answered 401;
/// a GET carrying any other bearer is answered. The token endpoint hands
/// out `at-old` first, `at-new` second and `at-newer` after, so a third
/// refresh hands out a bearer this server takes; in the held phase the
/// first two refreshes are announced on `refreshing` and each held until
/// a permit releases it, so the scenario submits the job that joins it
/// while it stands.
fn twice_stale_server(recording: oneshot::Sender<TwiceStale>) -> Server {
    let holding = Arc::new(AtomicBool::new(false));
    let (held_tx, held) = mpsc::unbounded_channel();
    let (release_old, old_released) = watch::channel(false);
    let (release_new, new_released) = watch::channel(false);
    let (refreshing_tx, refreshing) = mpsc::unbounded_channel();
    let release_refresh = Arc::new(tokio::sync::Semaphore::new(0));
    let refreshes = Arc::new(Mutex::new(0));
    let _ = recording.send(TwiceStale {
        holding: holding.clone(),
        held,
        release_old,
        release_new,
        refreshing,
        release_refresh: release_refresh.clone(),
    });
    Server::own(move |request: mockggg::HttpRequest| {
        let bearer = bearer_of(&request);
        let api = api_headers(&format!("scenario{}", request.path.replace('/', "-")));
        let release = match bearer.as_str() {
            "at-old" => Some(old_released.clone()),
            "at-new" => Some(new_released.clone()),
            _ => None,
        };
        let held = request.path != "/token"
            && request.method != "HEAD"
            && holding.load(Ordering::SeqCst)
            && release.is_some();
        if held {
            let _ = held_tx.send(bearer.clone());
        }
        let fresh = (request.path == "/token").then(|| {
            let mut n = refreshes.lock().unwrap();
            *n += 1;
            match *n {
                1 => "at-old",
                2 => "at-new",
                _ => "at-newer",
            }
        });
        let hold_refresh =
            fresh.is_some_and(|fresh| fresh != "at-newer") && holding.load(Ordering::SeqCst);
        if hold_refresh {
            let _ = refreshing_tx.send(());
        }
        let release_refresh = release_refresh.clone();
        let method = request.method.clone();
        async move {
            if hold_refresh {
                match release_refresh.acquire().await {
                    Ok(permit) => permit.forget(),
                    Err(_) => return Reply::Failed("the held refresh's release was closed".into()),
                }
            }
            let (status, headers, body) = if let Some(fresh) = fresh {
                rotated(fresh)
            } else if method == "HEAD" {
                ("204 No Content", api, String::new())
            } else if held {
                let mut released = release.expect("a held GET has its release");
                while !*released.borrow_and_update() {
                    if released.changed().await.is_err() {
                        return Reply::Failed("the held request's release was dropped".into());
                    }
                }
                (
                    "401 Unauthorized",
                    api,
                    r#"{"error":"expired"}"#.to_string(),
                )
            } else {
                (
                    "200 OK",
                    api,
                    r#"{"characters":[],"stashes":[]}"#.to_string(),
                )
            };
            reply(status, &headers, &body)
        }
    })
}

/// A keyring of the scenario's own for [`bearer_stale_twice`]: it holds
/// each save carrying `at-old` or `at-new` beside the refresh token
/// (C135), the two refreshes' landings, until the scenario releases it,
/// announcing it on `saving`, and keeps nothing; a save a 401's clear
/// makes carries no access token and goes on. A refresh's owner publishes the new bearer to the jobs that
/// joined it before that save and returns only after it, both from a
/// blocking thread; held here, the joined job starts before the owner
/// whatever the machine's load.
struct HeldRefreshSave {
    saving: mpsc::UnboundedSender<()>,
    release: Mutex<std::sync::mpsc::Receiver<()>>,
}

impl CredentialStore for HeldRefreshSave {
    fn save(&self, _service: &str, secret: &auth::Secret, _username: &str) -> Result<(), String> {
        let entry: Value = serde_json::from_str(secret.exposed_for_test()).unwrap_or_default();
        if matches!(entry["access_token"].as_str(), Some("at-old" | "at-new")) {
            let _ = self.saving.send(());
            let _ = self.release.lock().unwrap().recv();
        }
        Ok(())
    }

    fn load(&self, _service: &str, _username: &str) -> Result<Option<auth::Secret>, String> {
        Ok(None)
    }

    fn clear(&self, _service: &str, _username: &str) -> Result<(), auth::NotCleared> {
        Ok(())
    }
}

/// C87's one retry, at the door: a bearer cleared twice under one send.
/// The routes are learned by jobs of their own first, `stashes`'s too
/// when `learn_stashes` (left unlearned, the waiter is its HEAD probe),
/// and the access token is then dropped. The waiter, a `stashes` job,
/// owns the refresh that hands out `at-old`; a holder submitted while
/// it stands joins it, is handed `at-old` before the owner's held save
/// lands, and is sent and held. Released, the waiter reaches its start
/// the spacing behind the holder's (C222, a send's start), the clock
/// frozen by the held send; the holder's release lands 401 and clears
/// `at-old`, and the waiter's next try reads the cleared session: stale
/// once, it refreshes again, owning the refresh that hands out `at-new`,
/// and a second holder repeats the round, so the waiter reads a cleared
/// session a second time. Returns the held phase's jobs, in order of
/// id, and its sends.
fn bearer_stale_twice(
    learn_stashes: bool,
    assert: impl FnOnce(&[(JobInfo, Outcome)], &[Value]) + 'static,
) {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    let (recording, recorded) = oneshot::channel();
    let (saving_tx, mut saving) = mpsc::unbounded_channel();
    let (release_save, release_rx) = std::sync::mpsc::channel();
    let keyring = HeldRefreshSave {
        saving: saving_tx,
        release: Mutex::new(release_rx),
    };
    Door::open(twice_stale_server(recording), clock, Arc::new(keyring))
        .sessions(sessions)
        .run(|mut door| async move {
            let TwiceStale {
                holding,
                mut held,
                release_old,
                release_new,
                mut refreshing,
                release_refresh,
            } = recorded
                .await
                .expect("the door built the scenario's server");
            let routes = [
                ("characters", json!({})),
                ("character", json!({"name": "x"})),
                ("stashes", json!({})),
            ];
            let learned = if learn_stashes { 3 } else { 2 };
            for (kind, params) in &routes[..learned] {
                let id = submit_with(&mut door, kind, params.clone()).await;
                let (job, outcome) = door.await_terminal(id).await;
                assert_eq!(
                    job.state,
                    JobState::Done,
                    "{kind} learns its route: {outcome:?}"
                );
            }
            door.daemon()
                .shared
                .lock()
                .unwrap()
                .auth
                .one_mut()
                .access_token = None;
            let first = door.every_job().await.len();
            let before = door.journal().len();
            holding.store(true, Ordering::SeqCst);
            let mut ids = vec![submit_with(&mut door, "stashes", json!({})).await];
            // From here to the second holder's release no job ends but the
            // holders; one that does has left the script (a retry the code
            // did not make), and the scenario fails naming it, rather than
            // wait behind a held refresh or save for arrivals that cannot
            // come.
            let mut events = door.subscribe().await;
            let mut holders = Vec::new();
            for ((kind, params), (bearer, release)) in routes[..2]
                .iter()
                .zip([("at-old", &release_old), ("at-new", &release_new)])
            {
                door.await_behind_own_holds(
                    "awaiting the waiter's refresh",
                    on_script(&mut events, &holders, refreshing.recv()),
                )
                .await
                .expect("the server announces the refresh");
                // The clock stands under the held refresh: the spacing
                // after its start passes by the scenario's hand, so the
                // holder is picked and joins the refresh.
                door.advance(crate::ratelimit::SPACING);
                let holder = submit_with(&mut door, kind, params.clone()).await;
                holders.push(holder);
                ids.push(holder);
                door.quiet().await;
                release_refresh.add_permits(1);
                door.await_behind_own_holds(
                    "awaiting the refresh's held save",
                    on_script(&mut events, &holders, saving.recv()),
                )
                .await
                .expect("the keyring announces the refresh's save");
                let carried = door
                    .await_behind_own_holds(
                        "awaiting the holder's GET held at the server",
                        on_script(&mut events, &holders, held.recv()),
                    )
                    .await
                    .expect("the server announces the held GET");
                assert_eq!(carried, bearer, "the holder carries {bearer}");
                release_save.send(()).unwrap();
                door.quiet().await;
                release.send(true).unwrap();
            }
            for id in ids {
                door.await_terminal(id).await;
            }
            let mut jobs = Vec::new();
            for job in door.every_job().await.into_iter().skip(first) {
                let outcome = match door.request(Request::Result { id: job.id }).await {
                    Response::Result { outcome, .. } => outcome,
                    other => panic!("job {} answered {other:?}", job.id),
                };
                jobs.push((job, outcome));
            }
            let sends = door.journal().split_off(before);
            assert(&jobs, &sends);
            door.finish().await;
        });
}

/// `arrival`, unless a job ends first that is not one of `holders`: in
/// [`bearer_stale_twice`] no other does until the second phase's release,
/// so one that ends has left the script, and the scenario fails naming
/// it (under a retry the code does not make, the arrivals awaited never
/// come, and the held refresh or save would hold the wait to its
/// backstop).
async fn on_script<T>(
    events: &mut tokio::sync::broadcast::Receiver<JobInfo>,
    holders: &[JobId],
    arrival: impl std::future::Future<Output = T>,
) -> T {
    let ended = async {
        loop {
            match events.recv().await {
                Ok(job) if job.state.is_terminal() && !holders.contains(&job.id) => return job,
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => {
                    std::future::pending::<()>().await;
                }
            }
        }
    };
    tokio::select! {
        arrived = arrival => arrived,
        job = ended => panic!("job {} ({}) ended off the script: {:?}", job.id, job.kind, job.state),
    }
}

/// A job's failure words, or none.
fn error_of(outcome: &Outcome) -> &str {
    match outcome {
        Outcome::Failure { error, .. } => error,
        _ => "",
    }
}

/// C87 on the GET: a send whose bearer is cleared twice while it waits
/// retries once and then gives up, "twice; giving up", with two
/// refreshes on the wire, the one it began with and its one retry's.
/// Killed mutant: `!retried` in `api_get` replaced with `true`, the
/// send refreshes a third time and lands under the third bearer.
#[test]
fn a_get_whose_bearer_is_cleared_twice_retries_once_and_gives_up() {
    bearer_stale_twice(true, |jobs, sends| {
        let gave_up: Vec<&str> = jobs
            .iter()
            .map(|(_, outcome)| error_of(outcome))
            .filter(|error| error.contains("twice; giving up"))
            .collect();
        assert_eq!(gave_up.len(), 1, "one send gave up: {jobs:#?}");
        assert!(gave_up[0].starts_with("GET "), "{}", gave_up[0]);
        let refreshes = sends
            .iter()
            .filter(|l| l["method"] == "POST" && l["route"] == "oauth-token")
            .count();
        assert_eq!(refreshes, 2, "two refreshes, never a third: {sends:?}");
        assert!(
            jobs.iter().all(|(job, _)| job.state == JobState::Failed),
            "no job got past two cleared bearers: {jobs:#?}"
        );
    });
}

/// C87 on the probe: a HEAD probe whose bearer is cleared while it
/// waits for its start retries once; cleared again, it gives up and
/// fails, and its route's job is served by the probe queued after it. Killed mutants: the probe's `!retried` replaced with
/// `true`, the one probe retries a second time and no probe fails; with
/// `false`, or its `!` deleted, the probe never retries, fails at the
/// first clear, and the job it served fails too.
#[test]
fn a_probe_whose_bearer_is_cleared_twice_retries_once_and_gives_up() {
    bearer_stale_twice(false, |jobs, sends| {
        let probes: Vec<&(JobInfo, Outcome)> =
            jobs.iter().filter(|(job, _)| job.kind == "probe").collect();
        assert_eq!(
            probes.len(),
            2,
            "the probe that gave up, and its successor: {jobs:#?}"
        );
        assert_eq!(probes[0].0.state, JobState::Failed, "{jobs:#?}");
        assert!(
            error_of(&probes[0].1).contains("rejected before the send started"),
            "{:?}",
            probes[0].1
        );
        assert_eq!(probes[1].0.state, JobState::Done, "{jobs:#?}");
        let (stashes, outcome) = jobs
            .iter()
            .find(|(job, _)| job.kind == "stashes")
            .expect("the stashes job");
        assert_eq!(stashes.state, JobState::Done, "{outcome:?}\n{sends:?}");
    });
}

/// A laptop asleep past expiry, as a scenario (TESTING-NOTES, the
/// journal's table). The token was
/// issued for 3600 s; the lid closed for 1800 s and then 2000 s passed
/// normally. On the wall it is 3800 s later and the token is dead; on a
/// stopwatch only 2000 s have passed and it looks fine. The invariant is
/// over the journal, not the sequence: no send is answered 401, the
/// refresh happened on the wire, and the whole job finished within a
/// minute of virtual time.
///
/// Breaker: measure expiry from `self.choke.now()` instead of `wall()`
/// in `install_tokens_locked` / `valid_access_token` and this fails on
/// the 401 assertion.
#[test]
fn expired_token_after_laptop_sleep_is_refreshed_before_any_send() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    Door::open(
        bearer_aware_server("at-old", "at-new", true),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        // The access token's expiry on the wall (an hour past the
        // origin): the lid closes 1800 s, the wall moving alone, then
        // 2000 s pass on both faces. The wall is 3800 s on, past the
        // expiry; the monotonic face 2000 s. Nothing parks on the expiry.
        door.laptop_sleep(Duration::from_secs(1800));
        door.advance(Duration::from_secs(2000));
        let scenario_start = 3800;

        let (info, _) = characters_job(&mut door).await;
        let text = door.journal_text();
        let header: Value =
            serde_json::from_str(text.lines().next().expect("the journal's header"))
                .expect("the header is JSON");
        assert_eq!(header["event"], "open");
        assert_eq!(header["clock"], "manual");
        assert_eq!(header["contract"], acquisition_protocol::CONTRACT_REVISION);
        assert_eq!(
            header["daemon"],
            Value::Null,
            "the harness runs from no executable"
        );
        assert_eq!(header["ts"], "2000-01-01T00:00:00.000Z");
        let sends = door.journal();

        assert!(
            sends.iter().all(|l| l["status"] != 401),
            "no send may be answered 401: {sends:?}"
        );
        assert_eq!(info.state, JobState::Done, "{sends:?}");
        assert!(
            sends
                .iter()
                .any(|l| l["method"] == "POST" && l["path"] == "/token"),
            "the refresh must reach the wire: {sends:?}"
        );
        for line in &sends {
            let at = ts_seconds(line);
            assert!(
                (scenario_start..scenario_start + 60).contains(&at),
                "send outside the scenario's minute: {line}"
            );
        }
        door.finish().await;
    });
}

/// A server whose first GET is Cloudflare's 401 in GGG's place (it
/// carries `cf-mitigated`, and no GGG header) and every later GET a
/// 200; HEAD 204, the token endpoint rotating. It records each request's
/// method and bearer into `wire`. The scenario's own transport.
fn cloudflare_401_server(wire: Arc<Mutex<Vec<(String, String)>>>) -> Server {
    let gets = Arc::new(Mutex::new(0));
    Server::own(move |request: mockggg::HttpRequest| {
        wire.lock()
            .unwrap()
            .push((request.method.clone(), bearer_of(&request)));
        let api = api_headers("scenario-policy");
        let (status, headers, body) = if request.path == "/token" {
            rotated("at-new")
        } else if request.method == "HEAD" {
            ("204 No Content", api, String::new())
        } else {
            let mut gets = gets.lock().unwrap();
            *gets += 1;
            if *gets == 1 {
                (
                    "401 Unauthorized",
                    "cf-mitigated: challenge\r\n".to_string(),
                    "<!DOCTYPE html><html><head><title>Just a moment...</title></head><body></body></html>".to_string(),
                )
            } else {
                ("200 OK", api, r#"{"characters":[]}"#.to_string())
            }
        };
        let answer = reply(status, &headers, &body);
        async move { answer }
    })
}

/// C129 over C87: a 401 that Cloudflare gave in GGG's place (it carries
/// `cf-mitigated`, and no GGG header) is no rejection of the bearer. The
/// block closes every route (C216, `DaemonStatus.rails.closures`); once
/// the closure ends, the account's next send, its trial, carries the same
/// token, and no refresh is spent on a token GGG never judged. Breaker:
/// report every 401 to the bearer in `get_bearer` and the next send is a
/// refresh POST, which rotates the refresh token for nothing.
#[test]
fn a_cloudflare_401_on_the_get_keeps_the_access_token() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    let wire: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let recorded = wire.clone();
    Door::open(
        cloudflare_401_server(recorded),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let (info, _) = characters_job(&mut door).await;
        assert_eq!(info.state, JobState::Failed);
        let rails = match door.request(Request::DaemonStatus {}).await {
            Response::DaemonStatus { rails, .. } => rails,
            other => panic!("the daemon's status reads {other:?}"),
        };
        assert_eq!(rails.halted, None, "a block is no halt");
        assert!(
            matches!(rails.closures.as_slice(), [closure] if closure.routes.is_empty()),
            "the block closes every route: {rails:?}"
        );
        let (info, outcome) = characters_job(&mut door).await;
        let sends = door.journal();
        assert!(
            sends.iter().all(|l| l["method"] != "POST"),
            "no refresh is spent after a block's 401: {sends:?}"
        );
        let wire = wire.lock().unwrap().clone();
        let gets: Vec<&str> = wire
            .iter()
            .filter(|(method, _)| method == "GET")
            .map(|(_, bearer)| bearer.as_str())
            .collect();
        assert_eq!(gets, ["at-old", "at-old"], "{wire:?}");
        assert_eq!(info.state, JobState::Done, "{outcome:?}\n{sends:?}");
        door.finish().await;
    });
}

/// One row of the restart table: which send meets the 401, and whether
/// the index cannot be read while it lands.
struct Restart {
    /// The test the row replaced, by name.
    name: &'static str,
    probe_checks_bearer: bool,
    frozen_index: bool,
}

/// C87 across a restart, with C135: a restored access token the
/// provider rejects is cleared from the keyring entry as from the
/// session, so the next lifetime restores the refresh token alone and
/// refreshes before any send; the rejected bearer is never sent again.
/// Two doors in sequence on one store directory and one credential
/// store, each restoring as a start does. The first restores `at-kept`,
/// unexpired, and its first job meets the 401 (on the probe or the GET,
/// by `probe_checks_bearer`): its journal holds exactly that one 401,
/// and the store's entry keeps `rt-kept` with no access token. The
/// second's journal reads the refresh first, then the probe and the
/// GET, and no 401. With `frozen_index`, the index cannot be read until
/// the first lifetime is done: bytes that are no index stand in
/// `accounts.json` while the 401 lands, and the index is put back for
/// the second; the index-first hold guards a name, and this rewrite adds
/// none.
#[test]
fn a_token_rejected_is_not_restored_after_a_restart() {
    let rows = [
        Restart {
            name: "a_token_rejected_on_the_probe_is_not_restored_after_a_restart",
            probe_checks_bearer: true,
            frozen_index: false,
        },
        Restart {
            name: "a_token_rejected_on_the_get_is_not_restored_after_a_restart",
            probe_checks_bearer: false,
            frozen_index: false,
        },
        Restart {
            name: "a_token_rejected_under_an_unreadable_index_is_not_restored_after_a_restart",
            probe_checks_bearer: false,
            frozen_index: true,
        },
    ];
    for Restart {
        name,
        probe_checks_bearer,
        frozen_index,
    } in rows
    {
        let clock = Arc::new(ParkingClock::new());
        let store_dir = TestPath::dir();
        Index::load(&store_dir)
            .unwrap()
            .record_login("scenario-user", "u-1", true, 1, &[])
            .unwrap();
        let index_path = store_dir.join("accounts.json");
        let index_bytes = std::fs::read(&index_path).unwrap();
        let kept = auth::KeyringEntry::new(
            "rt-kept".into(),
            Some(("at-kept".into(), clock.wall() + Duration::from_secs(3600))),
        );
        let store = Arc::new(RecordingCredentialStore::default());
        store.entries.lock().unwrap().insert(
            "scenario-user".into(),
            kept.to_secret().exposed_for_test().to_string(),
        );
        let lifetime = |clock: &Arc<ParkingClock>| {
            Door::open(
                bearer_aware_server("at-kept", "at-new", probe_checks_bearer),
                clock.clone(),
                store.clone(),
            )
            .store_dir(store_dir.to_path_buf())
            .restore()
        };

        let (read, wall, dir) = (store.clone(), clock.clone(), store_dir.to_path_buf());
        lifetime(&clock).run(|mut door| async move {
            if frozen_index {
                std::fs::write(dir.join("accounts.json"), b"not an index").unwrap();
                assert!(
                    Index::load(&dir).is_err(),
                    "{name}: the index is unreadable"
                );
            }
            let (info, _) = characters_job(&mut door).await;
            assert_eq!(info.state, JobState::Failed, "{name}: the job met the 401");
            let entry = auth::KeyringEntry::from_secret(
                &read.entries.lock().unwrap()["scenario-user"]
                    .as_str()
                    .into(),
                wall.wall(),
            );
            assert_eq!(entry.refresh_token, "rt-kept", "{name}");
            assert_eq!(
                entry.access_token, None,
                "{name}: the rejected token left the entry"
            );
            let sends = door.journal();
            assert_eq!(
                sends.iter().filter(|l| l["status"] == 401).count(),
                1,
                "{name}: {sends:?}"
            );
            door.finish().await;
        });
        std::fs::write(&index_path, &index_bytes).unwrap();

        lifetime(&clock).run(|mut door| async move {
            // What the job files is not this scenario's: the sends are.
            characters_job(&mut door).await;
            let sends = door.journal();
            assert_eq!(
                methods_of(&sends),
                ["POST", "HEAD", "GET"],
                "{name}: the restarted daemon refreshes before any send: {sends:?}"
            );
            assert_eq!(sends[0]["route"], "oauth-token", "{name}: {sends:?}");
            assert!(
                sends.iter().all(|l| l["status"] != 401),
                "{name}: the rejected bearer is never sent again: {sends:?}"
            );
            door.finish().await;
        });
    }
}

/// What a scenario holds of [`renaming_server`]: every GET it received
/// (its path and bearer), the switch into its held phase, the held GETs'
/// arrivals and their release, and the refresh's arrival and release.
struct Renaming {
    gets: Arc<Mutex<Vec<(String, String)>>>,
    holding: Arc<AtomicBool>,
    held: mpsc::UnboundedReceiver<()>,
    release_get: watch::Sender<bool>,
    refreshing: mpsc::UnboundedReceiver<()>,
    release_refresh: watch::Sender<bool>,
}

/// A server whose token endpoint renames the account: HEAD always 204,
/// one policy per path, every GET recorded and answered, and every
/// refresh answered with `at-new` for `New#2`. Until `holding` is set it
/// holds nothing. Once set, the refresh is announced on `refreshing` and
/// held until its release, and the first GET is announced on `held` and
/// held until its release.
fn renaming_server(recording: oneshot::Sender<Renaming>) -> Server {
    let gets: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let holding = Arc::new(AtomicBool::new(false));
    let held_gets = Arc::new(AtomicUsize::new(0));
    let (held_tx, held) = mpsc::unbounded_channel();
    let (release_get, get_released) = watch::channel(false);
    let (refreshing_tx, refreshing) = mpsc::unbounded_channel();
    let (release_refresh, refresh_released) = watch::channel(false);
    let _ = recording.send(Renaming {
        gets: gets.clone(),
        holding: holding.clone(),
        held,
        release_get,
        refreshing,
        release_refresh,
    });
    Server::own(move |request: mockggg::HttpRequest| {
        let bearer = bearer_of(&request);
        let api = api_headers(&format!("scenario{}", request.path.replace('/', "-")));
        let held_phase = holding.load(Ordering::SeqCst);
        let token = request.path == "/token";
        let get = request.method == "GET" && !token;
        if get {
            gets.lock()
                .unwrap()
                .push((request.path.clone(), bearer.clone()));
        }
        let release = match () {
            _ if token && held_phase => {
                let _ = refreshing_tx.send(());
                Some(refresh_released.clone())
            }
            _ if get && held_phase && held_gets.fetch_add(1, Ordering::SeqCst) < 1 => {
                let _ = held_tx.send(());
                Some(get_released.clone())
            }
            _ => None,
        };
        let head = request.method == "HEAD";
        async move {
            if let Some(mut released) = release {
                while !*released.borrow_and_update() {
                    if released.changed().await.is_err() {
                        return Reply::Failed("the held request's release was dropped".into());
                    }
                }
            }
            let (status, headers, body) = if token {
                (
                    "200 OK",
                    TOKEN_HEADERS.to_string(),
                    token_body("at-new", "rt-new", "New#2"),
                )
            } else if head {
                ("204 No Content", api, String::new())
            } else {
                (
                    "200 OK",
                    api,
                    r#"{"characters":[],"character":{},"stashes":[]}"#.to_string(),
                )
            };
            reply(status, &headers, &body)
        }
    })
}

/// A client's submit of `kind` with `params` for `account`, as a
/// frontend sends it.
async fn submit_as(door: &mut Door, kind: &str, params: Value, account: &str) -> JobId {
    let submit = Request::Submit {
        kind: kind.into(),
        params,
        priority: 0,
        submitted_by: "test".into(),
        account: Some(account.into()),
    };
    match door.request(submit).await {
        Response::Submitted { id } => id,
        other => panic!("a submit of {kind} answered {other:?}"),
    }
}

/// C210 and C211 with C87 — a rename while jobs of the account are sent
/// or wait: each is sent once, under the key its route had before, since
/// a job names its account by its id and a rename moves nothing the
/// daemon holds. A forced refresh whose answer renames `scenario-user`
/// to `New#2` is held on the wire beside a held GET, started 200 ms
/// after it by the scenario's hand; queued behind them on the spacing
/// (C222, a send's start), as the clock stands still under the held
/// two, an unauthenticated `fetch`, so the rename lands while the jobs
/// below wait. Then:
/// - a job that took the old bearer before the rename waits for its
///   start; started after it, it finds its session by its id and is
///   sent once, under the new bearer;
/// - a job on that job's key is picked only after the rename, and is
///   sent once under the new bearer;
/// - a job that joined the refresh in flight (the bearer spent, seeded
///   under `shared` as the stress test seeds it) is sent once, under the
///   new bearer.
///
/// The held GET, on the wire when the rename lands, ends as sent. Every
/// job is listed under the account's id, and every send after the rename
/// is journaled under a key a send before it had: an apply's spent check,
/// which matches open jobs by that id, counts each of them, so the
/// rename opens no window in which a request is sent twice.
#[test]
fn at_a_rename_every_job_of_the_account_is_sent_once_under_its_one_key() {
    const ID: &str = "uuid-scenario-user";
    let clock = Arc::new(ParkingClock::new());
    let sessions = stale_session(&clock);
    let (recording, recorded) = oneshot::channel();
    let wall = clock.clone();
    Door::open(
        renaming_server(recording),
        clock,
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let Renaming {
            gets,
            holding,
            mut held,
            release_get,
            mut refreshing,
            release_refresh,
        } = recorded
            .await
            .expect("the door built the scenario's server");
        let routes = [
            ("characters", json!({})),
            ("character", json!({"name": "x"})),
            ("stashes", json!({})),
            ("fetch", json!({"sequence": 0})),
        ];
        for (kind, params) in &routes {
            let id = submit_as(&mut door, kind, params.clone(), ID).await;
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(
                job.state,
                JobState::Done,
                "{kind} learns its route: {outcome:?}"
            );
        }
        let paths: Vec<String> = gets.lock().unwrap().drain(..).map(|(p, _)| p).collect();
        let before = door.journal().len();

        holding.store(true, Ordering::SeqCst);
        let check = door.spawn_request(Request::AuthCheck { account: None });
        door.await_behind_own_holds("awaiting the refresh", refreshing.recv())
            .await
            .expect("the server announces the refresh");
        let blocker = submit_as(&mut door, routes[0].0, routes[0].1.clone(), ID).await;
        door.quiet().await;
        door.advance(crate::ratelimit::SPACING);
        door.await_behind_own_holds("awaiting the first held GET", held.recv())
            .await
            .expect("the server announces the held GET");
        let fetch = submit_as(&mut door, routes[3].0, routes[3].1.clone(), ID).await;
        door.quiet().await;
        let waiting = submit_as(&mut door, routes[1].0, routes[1].1.clone(), ID).await;
        door.quiet().await;
        door.daemon()
            .shared
            .lock()
            .unwrap()
            .auth
            .find_mut(ID)
            .expect("the session under its id")
            .access_expires_at = Some(wall.wall());
        let member = submit_as(&mut door, routes[2].0, routes[2].1.clone(), ID).await;
        let picked_after = submit_as(&mut door, routes[1].0, routes[1].1.clone(), ID).await;
        door.quiet().await;
        let on_the_wire = gets.lock().unwrap().clone();
        assert_eq!(
            on_the_wire.len(),
            1,
            "only the held GET is on the wire before the refresh ends: {on_the_wire:?}"
        );

        release_refresh.send(true).unwrap();
        match check.await.expect("the check's task ran to its end") {
            Response::Auth { username, .. } => {
                assert_eq!(username.as_deref(), Some("New#2"), "the rename landed")
            }
            other => panic!("the check answered {other:?}"),
        }
        release_get.send(true).unwrap();
        for (row, id) in [
            ("on the wire", blocker),
            ("the fetch", fetch),
            ("in the flight", member),
            ("waiting for its start", waiting),
            ("picked after", picked_after),
        ] {
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(job.state, JobState::Done, "{row}: {outcome:?}");
            assert_eq!(job.account.as_deref(), Some(ID), "{row}");
        }

        let mut received = gets.lock().unwrap().clone();
        // the four sent after the rename start in no order across lanes
        received[1..].sort();
        let mut after = vec![
            (paths[3].clone(), String::new()),
            (paths[1].clone(), "at-new".to_string()),
            (paths[1].clone(), "at-new".to_string()),
            (paths[2].clone(), "at-new".to_string()),
        ];
        after.sort();
        assert_eq!(
            received,
            [vec![(paths[0].clone(), "at-old".to_string())], after].concat(),
            "the held GET, then the fetch and each job once under the new bearer"
        );
        let journal = door.journal();
        let gets_of = |lines: &[Value]| -> Vec<String> {
            let mut routes: Vec<String> = lines
                .iter()
                .filter(|l| l["method"] == "GET")
                .map(|l| l["route"].as_str().unwrap().to_string())
                .collect();
            routes.sort();
            routes
        };
        let learned = gets_of(&journal[..before]);
        let sent = gets_of(&journal[before..]);
        assert_eq!(
            sent,
            [
                format!("character-list@{ID}"),
                format!("character@{ID}"),
                format!("character@{ID}"),
                format!("fetch@{ID}"),
                format!("stash-list@{ID}")
            ],
            "each send under the account's id"
        );
        assert!(
            sent.iter().all(|key| learned.contains(key)),
            "a send after the rename is under a key a send before it had: {learned:?}"
        );
        door.finish().await;
    });
}
