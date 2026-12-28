//! The dispatcher on the wire. The scripted-server families (the 429
//! family, priority on a scheduling key, the headerless 503, Cloudflare's
//! blocks and 5xx, GGG's own 4xx and 5xx, a GET's 3xx, the HEAD 403) and
//! the wire twins of `responses.rs`'s classification table are rows of
//! the wire table through the door (C158, a scenario crosses the daemon's
//! frontend boundary only), at the foot. Through the door too: progress
//! beside an auth wait, malformed listings (the account's store read as
//! a frontend reads it) and declared route knowledge. The rest are
//! component tests, each saying the boundary it needs: progress beside
//! rate waits, the log's redaction, real mode's whoami, the cancels at
//! the choke point and the store that cannot record; and, on the door
//! with an internal reached through its daemon, an opening HEAD's 429
//! under a private login, a blocked HEAD (the pick) and the mark on disk.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::*;
use crate::ratelimit::{Clock, REQUEST_TIMEOUT, body_expired, send_expired};
use crate::transport::{Reply, Scripted, reply};
use acquisition_store::index::account_path;
use std::future::Future;
use std::pin::Pin;

/// Two probes answered saturated, `/character`'s then `/stash/Standard`'s,
/// each a window of one hit already spent; a request off that order is
/// refused in words that name it. The requests seen come back in
/// `seen`.
fn saturated_probe_server(seen: Arc<Mutex<Vec<String>>>) -> Server {
    let order = Arc::new(Mutex::new(std::collections::VecDeque::from([
        ("/character", "character-test-policy"),
        ("/stash/Standard", "stash-list-test-policy"),
    ])));
    Server::own(move |request: mockggg::HttpRequest| {
        seen.lock()
            .unwrap()
            .push(format!("{} {}", request.method, request.path));
        let next = order.lock().unwrap().pop_front();
        let answer = match next {
            Some((path, policy)) if request.method == "HEAD" && request.path == path => {
                let headers = format!(
                    "X-Rate-Limit-Policy: {policy}\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 1:1:60\r\nX-Rate-Limit-Account-State: 1:1:0\r\n"
                );
                reply("204 No Content", &headers, "")
            }
            _ => Reply::Failed(format!(
                "the probe server expected its two HEADs, and {} {} came",
                request.method, request.path
            )),
        };
        async move { answer }
    })
}

fn fetch_payload_marker(outcome: &Outcome) -> &str {
    let Outcome::Success { payload } = outcome else {
        panic!("expected successful fetch, got {outcome:?}")
    };
    payload["items"][0].as_str().unwrap()
}

/// `wait_ms` of every send the door's journal holds, in order.
fn journal_waits(door: &Door) -> Vec<u64> {
    door.journal()
        .iter()
        .map(|l| l["wait_ms"].as_u64().expect("wait_ms"))
        .collect()
}

/// The methods the door's scripted transport received, in order.
fn received_methods(door: &Door) -> Vec<String> {
    door.received().into_iter().map(|r| r.method).collect()
}

/// C21 (an auth wait occupies no dispatcher slot): two jobs held behind
/// the one token request the server has not answered are both Running,
/// and an independent job is picked and completes beside them; released,
/// both end Done on the one refresh. Through the door: the delayed token
/// server holds the refresh of `old-user`'s `rt-old` (a refresh-due
/// session of its own name, no keyring word), the jobs a client's
/// `whoami`s; once the refresh has arrived and the runtime is quiet, both
/// read Waiting through `Status` (C225), a zero-second sleep runs to its end,
/// and after the release the journal holds the one POST.
#[test]
fn dispatcher_auth_waits_do_not_cap_independent_job_progress() {
    let mut sessions = Sessions::with(AuthSession {
        refresh_token: Some("rt-old".into()),
        ..AuthSession::of(HARNESS_ID)
    });
    sessions.identify("uuid-old-user", "old-user");
    Door::open(
        Server::Token(Token::Delayed(
            "200 OK",
            token_body("at-new", "rt-rotated", "test-user"),
        )),
        Arc::new(ParkingClock::new()),
        Arc::new(NoopCredentialStore),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let first = door.submit("whoami", None).await;
        let second = door.submit("whoami", None).await;
        arrived.await.expect("the refresh reached the token server");
        door.quiet().await;
        for id in [first, second] {
            // C225: a job with no send of its own is waiting until it
            // holds its token.
            door.await_job(id, |job| job.state == JobState::Waiting)
                .await;
        }
        let sleep = Request::Submit {
            kind: "sleep".into(),
            params: json!({ "seconds": 0.0 }),
            priority: 0,
            submitted_by: "test".into(),
            account: None,
        };
        let independent = match door.request(sleep).await {
            Response::Submitted { id } => id,
            other => panic!("the sleep answered {other:?}"),
        };
        let (info, _) = door.await_terminal(independent).await;
        assert_eq!(info.state, JobState::Done);

        release
            .send(())
            .expect("the token server waits for the release");
        for id in [first, second] {
            let (info, outcome) = door.await_terminal(id).await;
            assert_eq!(info.state, JobState::Done, "job {id}: {outcome:?}");
        }
        assert_eq!(door.journal_methods(), ["POST"], "the one refresh");
        door.finish().await;
    });
}

/// Two rate waits on two different keys stay parked on the clock while
/// an independent job is picked and completes: a wait holds its own key,
/// never the dispatcher. Then the clock moves, deadline by deadline,
/// until both waits end. A component test on the door's runtime, its
/// boundary the parking clock: it reads `sleepers()`, a fact of the clock
/// no protocol answer carries (C158), so it is never a scenario. The two
/// waits are found parked once the runtime has settled, which resolves at
/// the first park that would move the clock: under a limiter that waits
/// for nothing, the jobs end, the runtime parks with nothing parked, and
/// the count fails at once. The scenario holds the clock while the
/// independent job runs, so no park moves time under it.
#[test]
fn dispatcher_rate_waits_do_not_cap_independent_job_progress() {
    let probes: Arc<Mutex<Vec<String>>> = Arc::default();
    let clock = Arc::new(ParkingClock::new());
    let parking = clock.clone();
    // C225: a job takes its token before its lane's wait, so the two
    // have a live session to wait with.
    let sessions = live_sessions(&clock);
    Door::open(
        saturated_probe_server(probes.clone()),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let clock = parking;
        let daemon = door.daemon().clone();
        let base = daemon.provider.api_base.clone();
        for (route, path) in [
            ("character-list", "character"),
            ("stash-list", "stash/Standard"),
        ] {
            daemon
                .choke
                .opening(
                    &crate::ratelimit::endpoint_key(route, Some(ALICE_ID)),
                    &format!("{base}/{path}"),
                    None,
                    daemon.choke.now(),
                    ALWAYS,
                )
                .await
                .unwrap();
        }
        assert_eq!(
            *probes.lock().unwrap(),
            ["HEAD /character", "HEAD /stash/Standard"],
            "the probe server answered both"
        );

        let alice = || Some(ALICE_ID.to_string());
        let characters = daemon
            .submit("characters".into(), json!({}), 0, "test".into(), alice())
            .unwrap();
        let stashes = daemon
            .submit(
                "stashes".into(),
                json!({ "league": "Standard" }),
                0,
                "test".into(),
                alice(),
            )
            .unwrap();
        door.settle().await;
        assert_eq!(
            clock.sleepers(),
            1,
            "the two jobs wait with no task, the dispatcher parked on the shorter wait"
        );
        for id in [characters, stashes] {
            assert_eq!(door.status(id).await.state, JobState::Waiting, "job {id}");
        }

        let hold = door.hold_clock();
        let independent = daemon
            .submit(
                "sleep".into(),
                json!({ "seconds": 0.0 }),
                0,
                "test".into(),
                None,
            )
            .unwrap();
        let (info, _) = door.await_terminal(independent).await;
        assert_eq!(info.state, JobState::Done);
        assert_eq!(clock.sleepers(), 1, "the rate waits stayed, one park");
        drop(hold);

        // The hook moves the clock deadline by deadline until both end.
        for id in [characters, stashes] {
            let (info, _) = door.await_terminal(id).await;
            assert_eq!(info.state, JobState::Failed, "job {id}");
        }
        door.finish().await;
    });
}

/// Malformed listings fail the *job*, not just the store: a 2xx with
/// no `stashes` array is refused by the job's own guard, and a listing
/// whose entries lack ids is refused by the store (`MalformedBody`)
/// and propagated through `record` — neither reports success, and
/// neither leaves a response row a snapshot could cite as a basis.
/// Through the door: a script of the probe and the two listings, a live
/// session for Alice, two client submits; the account's store read
/// through the store's read API, as a frontend reads it while the daemon
/// runs (C12), the journal held equal to the script's wire at the finish.
#[test]
fn malformed_listings_fail_the_job_not_just_the_store() {
    let policy = "X-Rate-Limit-Policy: stash-list-test\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
    let responses = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/stash/Standard",
            status: "204 No Content",
            headers: policy.into(),
            body: String::new(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/stash/Standard",
            status: "200 OK",
            headers: policy.replace("0:1:0", "1:1:0"),
            body: r#"{"error":"maintenance"}"#.into(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/stash/Standard",
            status: "200 OK",
            headers: policy.replace("0:1:0", "2:1:0"),
            body: r#"{"stashes":[{"name":"NoId","type":"PremiumStash"}]}"#.into(),
        },
    ];
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    let store_dir = TestPath::dir();
    let dir = store_dir.to_path_buf();
    Door::open(
        Server::Script(responses),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .store_dir(dir.clone())
    .sessions(sessions)
    .run(|mut door| async move {
        let first = door.submit("stashes", Some(ALICE_ID)).await;
        let (info, outcome) = door.await_terminal(first).await;
        assert_eq!(info.state, JobState::Failed);
        let Outcome::Failure { error, .. } = outcome else {
            panic!("missing array did not fail the job")
        };
        assert!(error.contains("stashes"), "{error}");
        let second = door.submit("stashes", Some(ALICE_ID)).await;
        let (info, outcome) = door.await_terminal(second).await;
        assert_eq!(info.state, JobState::Failed);
        let Outcome::Failure { error, .. } = outcome else {
            panic!("id-less entry did not fail the job")
        };
        assert!(error.contains("malformed stashes response"), "{error}");
        // Nothing recorded either way: no tabs retired, no false basis.
        let store = FactsWriter::open(&account_path(&dir, "Alice#1234")).unwrap();
        assert_eq!(store.status().unwrap().responses, 0);
        drop(store);
        door.finish().await;
    });
}

/// The route knowledge declared for `/profile` and `/account/leagues`
/// (N38, N39), held against the mock that mirrors GGG (C32): neither is
/// probed; `/profile`'s headerless 200 is accepted and the endpoint
/// becomes Policyless; `/account/leagues` teaches its policy from the
/// GET. Removing a declaration fails here, not live. Through the door: a
/// live session for Alice, her `profile` and `leagues` submitted as a
/// client submits them; the sends, the policyless endpoints and the
/// learned policies read from `Dashboard`, and the journal.
#[test]
fn declared_route_knowledge_holds_against_the_mock() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Mock,
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        for kind in ["profile", "leagues"] {
            let id = door.submit(kind, Some(ALICE_ID)).await;
            let (info, outcome) = door.await_terminal(id).await;
            assert_eq!(info.state, JobState::Done, "{kind}: {outcome:?}");
        }
        let Response::Dashboard {
            sends,
            policyless_endpoints,
            policies,
            ..
        } = door.request(Request::Dashboard {}).await
        else {
            panic!("the dashboard did not answer")
        };
        let sends: Vec<(String, String)> = sends
            .into_iter()
            .map(|send| (url_path(&send.url), send.method))
            .collect();
        assert!(
            !sends.iter().any(|(_, method)| method == "HEAD"),
            "no-probe routes must not be probed: {sends:?}"
        );
        assert!(
            sends.contains(&("/profile".into(), "GET".into())),
            "{sends:?}"
        );
        assert!(
            sends.contains(&("/account/leagues".into(), "GET".into())),
            "{sends:?}"
        );
        assert!(
            policyless_endpoints.contains(&format!("profile@{ALICE_ID}")),
            "{policyless_endpoints:?}"
        );
        assert!(
            policies.iter().any(|status| {
                status.policy.starts_with("league-request-limit")
                    && status.endpoints.contains(&format!("league@{ALICE_ID}"))
            }),
            "{policies:?}"
        );
        let journal: Vec<(String, String)> = door
            .journal()
            .iter()
            .map(|send| {
                (
                    send["method"].as_str().expect("a method").to_string(),
                    send["path"].as_str().expect("a path").to_string(),
                )
            })
            .collect();
        assert_eq!(
            journal,
            [
                ("GET".to_string(), "/profile".to_string()),
                ("GET".to_string(), "/account/leagues".to_string()),
            ],
            "each route's first send is its GET"
        );
        door.finish().await;
    });
}

#[tokio::test]
async fn whoami_is_refused_in_real_mode_without_a_token_request() {
    // Real in name only: every URL is the in-process token fixture's, so
    // nothing here can reach GGG. The session holds a refresh token
    // and no access token — a refresh is due, and without the refusal
    // whoami's first act is the token POST this fixture would answer.
    let (transport, record) = crate::transport::answering_token(&Hold::new(), vec!["200 OK"]);
    let requests = record.bodies;
    let provider = Provider {
        name: acquisition_protocol::provider::GGG,
        ..Provider::mock(BASE)
    };
    assert!(provider.is_real());
    let clock = Arc::new(ParkingClock::new());
    let (mut daemon, log_path) = test_daemon_with(
        Boundary::Function,
        provider,
        transport,
        clock,
        RailsConfig::default(),
    );
    logged_in(&mut daemon);
    waiting_fixture(&daemon, 1, "whoami");
    let pass = daemon.pass();
    let [(1, outcome)] = pass.failed() else {
        panic!("the pass fails whoami unsent, and starts nothing")
    };
    let outcome = outcome.clone();
    assert!(pass.started().is_empty());
    assert!(
        requests.lock().unwrap().is_empty(),
        "whoami in real mode cost a token request: {outcome:?}"
    );
    let Outcome::Failure { error, .. } = outcome else {
        panic!("whoami ran in real mode")
    };
    assert!(error.contains("mock-only"), "{error}");
    assert!(daemon.choke.recent_sends().is_empty());
    assert_journal_matches_wire(&log_path, &wire_posts(&requests));
    assert!(journal_sends(&log_path).is_empty());
    finish_harness(None, &log_path);
}

/// C223 (a route's opening) with C129: a route's opening HEAD that
/// Cloudflare answers fails its job, as a block's job fails (invariant 3),
/// and opens nothing. Two shapes, each with no GGG header (a HEAD has no
/// body, so no page marker counts): the 1015's 429 with `Retry-After: 30`
/// (N48), and a 403 carrying `cf-mitigated`. Either closes every route
/// (C216) for what it asked plus a minute, and is no halt; the route
/// learns no policy. A job submitted on the route then sends its route's
/// opening HEAD again, the closure's trial, once the closure ends, and
/// its GET after it. Through the door, a component test (C158): it reads,
/// on the door's daemon, the route's state and the ladder's closures,
/// neither of which crosses the protocol.
#[test]
fn c223_a_heads_block_fails_its_job_and_the_next_job_opens_the_route() {
    let head_1015 = ScriptedResponse {
        method: "HEAD",
        path: "/fetch",
        status: "429 Too Many Requests",
        headers: "Retry-After: 30\r\n".into(),
        body: String::new(),
    };
    let head_challenge = ScriptedResponse {
        method: "HEAD",
        body: String::new(),
        ..ScriptedResponse::cloudflare_403_challenge()
    };
    for (name, head, asked) in [("1015", head_1015, 30), ("challenge", head_challenge, 0)] {
        let script = vec![
            head,
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
        ];
        Door::open(
            Server::Script(script),
            Arc::new(ParkingClock::new()),
            Arc::new(RecordingCredentialStore::default()),
        )
        .run(|mut door| async move {
            let daemon = door.daemon().clone();
            let blocked = door.submit("fetch", None).await;
            let (info, outcome) = door.await_terminal(blocked).await;
            let Outcome::Failure { error, kind, .. } = outcome else {
                panic!("{name}: the job did not fail: {outcome:?}")
            };
            assert_eq!(kind, Some(FailureKind::Blocked), "{name}: {error}");
            assert_eq!(info.retries, 0, "{name}");
            assert!(error.contains("every route closed"), "{name}: {error}");
            assert_eq!(daemon.choke.rails().halted(), None, "{name}: no halt");
            let closures = daemon.choke.ladder().closures();
            assert!(
                matches!(closures.as_slice(), [closure] if closure.routes.is_empty()),
                "{name}: every route is closed: {closures:?}"
            );
            assert_eq!(
                daemon.choke.endpoint_state("fetch"),
                EndpointState::Unknown,
                "{name}: a block teaches the route nothing"
            );
            assert!(
                daemon.choke.lanes().head_due("fetch"),
                "{name}: and opens nothing"
            );
            assert_eq!(received_methods(&door), ["HEAD"], "{name}");

            // The hook moves the clock across the closure, which parks the
            // next job's HEAD, its trial.
            let next = door.submit("fetch", None).await;
            let (info, outcome) = door.await_terminal(next).await;
            assert_eq!(info.state, JobState::Done, "{name}");
            assert_eq!(fetch_payload_marker(&outcome), "after", "{name}");
            assert_eq!(received_methods(&door), ["HEAD", "HEAD", "GET"], "{name}");
            assert_eq!(
                journal_waits(&door),
                [0, closure_ms(asked), SPACING_MS],
                "{name}: the next HEAD waits out the closure, and only it; its GET \
                 the spacing"
            );
            door.finish().await;
        });
    }
}

/// C225 at the door, the two sides of a job's own send. A `profile` job
/// whose session is refresh-due: with its refresh held at the server it
/// is waiting, no start kept; with its own GET held it is running, its
/// start kept, and the log has its one start. Each a door of its own,
/// the account transport holding the request named.
#[test]
fn c225_a_job_is_waiting_through_its_refresh_and_running_from_its_own_request() {
    for (held, state) in [
        (("POST", "/token", 0), JobState::Waiting),
        (("GET", "/profile", 0), JobState::Running),
    ] {
        cancel_door(held).run(move |mut door| async move {
            let (arrived, release) = door.held();
            let id = door.submit("profile", Some(TEST_ID)).await;
            door.await_behind_own_holds("awaiting the held request at the server", arrived)
                .await
                .unwrap();
            let job = door.status(id).await;
            assert_eq!(job.state, state, "with its {} held: {job:?}", held.0);
            assert_eq!(
                job.times.started_at.is_some(),
                state == JobState::Running,
                "C165: its start is its own request's: {job:?}"
            );
            release.send(()).unwrap();
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(job.state, JobState::Done, "{outcome:?}");
            let log = door.log_text();
            assert_eq!(
                log.matches(&format!("job {id} -> running")).count(),
                1,
                "one start:\n{log}"
            );
            assert_eq!(door.journal_methods(), ["POST", "GET"]);
            door.finish().await;
        });
    }
}

/// C225 with C223: a route's opening HEAD is its lane's, and the job
/// waits through it. A `characters` job whose HEAD is held at the server
/// reads waiting; cancelled then, it ends cancelled at once, by the
/// protocol, while its HEAD is still out. Released, the HEAD's answer is
/// recorded as any send's, and no GET follows it.
#[test]
fn c225_a_cancel_during_its_routes_head_ends_the_job_at_once_and_sends_no_get() {
    cancel_door(("HEAD", "/character", 0)).run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("characters", Some(TEST_ID)).await;
        door.await_behind_own_holds("awaiting the HEAD held at the server", arrived)
            .await
            .unwrap();
        let job = door.status(id).await;
        assert_eq!(job.state, JobState::Waiting, "through its HEAD: {job:?}");
        cancel(&mut door, id).await;
        let job = door.status(id).await;
        assert_eq!(job.state, JobState::Cancelled, "at once: {job:?}");
        release.send(()).unwrap();
        door.settle().await;
        door.advance(crate::ratelimit::SPACING);
        door.settle().await;
        let wire = [sent("test-user", "POST"), sent("test-user", "HEAD")];
        assert_eq!(door.sent(), wire, "no GET follows the HEAD");
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
}

/// A server for the mock's `fetch` route whose HEAD reads its window
/// full (two of two per ten seconds) and whose every GET reports one:
/// the requests it saw come back in `seen`.
fn full_window_server(seen: Arc<Mutex<Vec<String>>>) -> Server {
    let headers = |hits: u8| {
        format!(
            "X-Rate-Limit-Policy: c225-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 2:10:60\r\nX-Rate-Limit-Account-State: {hits}:10:0\r\n"
        )
    };
    Server::own(move |request: mockggg::HttpRequest| {
        seen.lock().unwrap().push(request.method.clone());
        let answer = match request.method.as_str() {
            "HEAD" => reply("204 No Content", &headers(2), ""),
            _ => reply("200 OK", &headers(1), r#"{"items":[]}"#),
        };
        async move { answer }
    })
}

/// C225, the waits for a lane: a job that waits for its lane is waiting,
/// and what happens to it there needs no undo. Doors over
/// [`full_window_server`] and a script.
///
/// - Each wait a send can meet before it leaves, as a row: the window
///   its route's HEAD read full; the spacing after another job's GET; the
///   closure its own 429 made (re-queued as ever, its retry spent, C216).
///   In each the job reads waiting; cancelled there, it ends cancelled at
///   once, and nothing more is sent however far the clock then moves.
/// - A job of higher priority submitted in the wait is sent first: the
///   lane takes its waiting job of the highest priority at the step, so
///   the later job's start is the log's first. One of the same priority
///   is sent second, and the waiting job, whose lane its HEAD's report
///   renamed under it, has one task and one GET.
#[test]
fn c225_a_job_waiting_for_its_lane_is_cancelled_or_outranked_with_nothing_to_undo() {
    let window = || full_window_server(Arc::default());
    let closing = || {
        Server::Script(vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::full("GET", "429 Too Many Requests", Some(30), "{}"),
        ])
    };
    // The wait, the jobs that end before the one that waits, and the
    // wire when it is cancelled.
    let rows: [(&str, usize, &[&str]); 3] = [
        ("its window", 0, &["HEAD"]),
        ("the spacing", 1, &["HEAD", "GET"]),
        ("its closure", 0, &["HEAD", "GET"]),
    ];
    for (wait, before, wire) in rows {
        let server = if wait == "its closure" {
            closing()
        } else {
            window()
        };
        Door::open(
            server,
            Arc::new(ParkingClock::new()),
            Arc::new(RecordingCredentialStore::default()),
        )
        .run(move |mut door| async move {
            for _ in 0..before {
                let earlier = door.submit("fetch", None).await;
                door.await_terminal(earlier).await;
            }
            let id = door.submit("fetch", None).await;
            // The closure's wait begins once its 429 has re-queued it.
            let spent = u32::from(wait == "its closure");
            door.await_job(id, |job| job.retries == spent).await;
            door.settle().await;
            let job = door.status(id).await;
            assert_eq!(job.state, JobState::Waiting, "behind {wait}: {job:?}");
            assert_eq!(
                job.times.started_at.is_some(),
                wait == "its closure",
                "C165: only a request of its own starts it, {wait}: {job:?}\n{}",
                door.log_text()
            );
            cancel(&mut door, id).await;
            let job = door.status(id).await;
            assert_eq!(job.state, JobState::Cancelled, "in {wait}: {job:?}");
            door.advance(Duration::from_secs(200));
            door.settle().await;
            assert_eq!(door.journal_methods(), wire, "cancelled in {wait}");
            door.finish().await;
        });
    }

    // The job submitted in the wait: of higher priority it goes first,
    // of the same it goes second, and either way each job is sent once.
    for priority in [5, 0] {
        let seen: Arc<Mutex<Vec<String>>> = Arc::default();
        let wire = seen.clone();
        Door::open(
            full_window_server(seen),
            Arc::new(ParkingClock::new()),
            Arc::new(RecordingCredentialStore::default()),
        )
        .run(move |mut door| async move {
            let first = door.submit("fetch", None).await;
            door.settle().await;
            // Its HEAD's report renamed its lane under it and filled its
            // window: it waits with no task, and a pass starts nothing
            // for it.
            assert!(
                door.daemon().pass().started().is_empty(),
                "a waiting job behind its window is not started"
            );
            let later = Request::Submit {
                kind: "fetch".into(),
                params: json!({}),
                priority,
                submitted_by: "test".into(),
                account: None,
            };
            let Response::Submitted { id: later } = door.request(later).await else {
                panic!("the later submit was not taken")
            };
            for id in [later, first] {
                let (job, outcome) = door.await_terminal(id).await;
                assert_eq!(job.state, JobState::Done, "job {id}: {outcome:?}");
            }
            door.settle().await;
            let log = door.log_text();
            let started = |id: JobId| {
                log.find(&format!("job {id} -> running"))
                    .unwrap_or_else(|| panic!("job {id} never started:\n{log}"))
            };
            assert_eq!(
                started(later) < started(first),
                priority > 0,
                "the job of higher priority is sent first, priority {priority}:\n{log}"
            );
            let sent = ["HEAD", "GET", "GET"];
            assert_eq!(*wire.lock().unwrap(), sent, "priority {priority}:\n{log}");
            assert_eq!(door.journal_methods(), sent);
            door.finish().await;
        });
    }
}

/// C217, the closure on disk: a component case of the closures' file,
/// which no frontend reads (a restart's report of a closure is the wire
/// table's second lifetime), read through the door once the job has
/// ended. For each block shape the file holds the closure over every
/// route, and none of the page's fragments and neither header the
/// response carried.
#[test]
fn a_cloudflare_blocks_closure_on_disk_keeps_no_page_or_header() {
    for (name, block, _, _) in cloudflare_blocks() {
        let body = block.body.clone();
        let script = vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            block,
        ];
        let state = TestPath::dir();
        let path = state.join("closures.json");
        Door::open(
            Server::Script(script),
            Arc::new(ParkingClock::new()),
            Arc::new(RecordingCredentialStore::default()),
        )
        .closures(path.clone())
        .run(|mut door| async move {
            let id = door.submit("fetch", None).await;
            assert_eq!(
                door.await_terminal(id).await.0.state,
                JobState::Failed,
                "{name}"
            );
            let persisted = std::fs::read_to_string(&path).unwrap();
            assert!(
                persisted.contains(r#""kind":"block""#),
                "{name}: the closure is on disk: {persisted}"
            );
            for fragment in PAGE_FRAGMENTS
                .into_iter()
                .filter(|fragment| body.contains(fragment))
            {
                assert!(
                    !persisted.contains(fragment),
                    "{name}: the closure kept the body's {fragment:?}: {persisted}"
                );
            }
            for header in BLOCK_HEADERS {
                assert!(
                    !persisted.contains(header),
                    "{name}: the closure kept {header:?}: {persisted}"
                );
            }
            door.finish().await;
        });
    }
}

/// `Dashboard.errors`, newest first, each its message.
async fn logged(door: &mut Door) -> Vec<String> {
    match door.request(Request::Dashboard {}).await {
        Response::Dashboard { errors, .. } => errors.into_iter().map(|e| e.message).collect(),
        other => panic!("the dashboard answered {other:?}"),
    }
}

/// C217, a start over the file a daemon leaves that ended with a trial
/// out: the closure stands closed again from that trial's start, and
/// nothing is sent until it has run: the job's probe, its trial, waits
/// what is left of it.
#[test]
fn c217_a_start_over_a_closure_on_file_sends_nothing_until_it_has_run() {
    let dir = TestPath::dir();
    let path = dir.join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let now = clock
        .wall()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::fs::write(
        &path,
        format!(
            r#"{{"closures":[{{"kind":"block","since":{},"secs":120,"until":{}}}]}}"#,
            now - 7,
            now + 113
        ),
    )
    .unwrap();
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
    ];
    Door::open(
        Server::Script(script),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .closures(path.to_path_buf())
    .run(|mut door| async move {
        let id = door.submit("fetch", None).await;
        let (info, outcome) = door.await_terminal(id).await;
        assert_eq!(info.state, JobState::Done, "{outcome:?}");
        assert_eq!(journal_waits(&door), [113_000, SPACING_MS]);
        door.finish().await;
    });
}

/// C243: a start over the store's fixture, a file as a daemon wrote it,
/// holds each closure in it, no trial out, and leaves its bytes as they
/// were.
#[test]
fn c243_a_start_over_a_file_a_daemon_wrote_holds_its_closures() {
    use acquisition_protocol::status::{Closure, ClosureKind};
    const FILE: &str =
        include_str!("../../../../acquisition-store/unit/tests/fixtures/closures.json");
    let dir = TestPath::dir();
    let path = dir.join("closures.json");
    std::fs::write(&path, FILE).unwrap();
    let closure = |kind, routes: &[&str], since, secs| Closure {
        kind,
        routes: routes.iter().map(|route| route.to_string()).collect(),
        since,
        secs,
        until: since + secs as i64,
        trial_out: false,
    };
    Door::open(
        Server::Script(vec![]),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .closures(path.to_path_buf())
    .run(|mut door| async move {
        let held = match door.request(Request::DaemonStatus {}).await {
            Response::DaemonStatus { rails, .. } => rails.closures,
            other => panic!("the daemon's status reads {other:?}"),
        };
        assert_eq!(
            held,
            [
                closure(
                    ClosureKind::Limited,
                    &["stash-list@id-1", "stash@id-1"],
                    946_684_800,
                    300,
                ),
                closure(ClosureKind::Run, &["character@id-1"], 946_684_860, 60),
                closure(ClosureKind::Block, &[], 946_684_860, 60),
            ]
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), FILE);
        door.finish().await;
    });
}

/// C217: a closures' file that cannot be read is said in the log and read
/// as holding none, so the daemon sends: a fault of the file is never a
/// stop of its own.
#[test]
fn c217_over_a_file_that_cannot_be_read_the_daemon_logs_and_sends() {
    let dir = TestPath::dir();
    // A directory where the file would be: no platform reads it as one.
    let path = dir.join("closures.json");
    std::fs::create_dir(&path).unwrap();
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["sent"]}"#),
    ];
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .closures(path.to_path_buf())
    .run(|mut door| async move {
        // Said in the log of the daemon that opened it, as the read finds
        // it, before any request.
        let log = door.log_text();
        assert!(log.contains("CLOSURES NOT READ at "), "{log}");
        let id = door.submit("fetch", None).await;
        let (info, outcome) = door.await_terminal(id).await;
        assert_eq!(info.state, JobState::Done, "{outcome:?}");
        assert_eq!(journal_waits(&door), [0, SPACING_MS]);
        let logged = logged(&mut door).await;
        assert!(
            logged
                .iter()
                .any(|line| line.starts_with("CLOSURES NOT READ at ")),
            "{logged:?}"
        );
        door.finish().await;
    });
}

/// C217: a trial is written out before it starts, so a trial whose write
/// fails starts no transport: after a block's closure has ended over a
/// file that cannot be written, the next job's probe asks again and
/// again, the failure said once in the log, and nothing more reaches the
/// wire.
#[test]
fn c217_a_trial_whose_write_fails_starts_no_transport() {
    let dir = TestPath::dir();
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, b"").unwrap();
    let (_, challenge, status, shape) = cloudflare_blocks().into_iter().nth(1).unwrap();
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        challenge,
    ];
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .closures(blocker.join("closures.json"))
    .run(|mut door| async move {
        let first = door.submit("fetch", None).await;
        assert_eq!(door.await_terminal(first).await.0.state, JobState::Failed);
        let second = door.submit("fetch", None).await;
        door.settle().await;
        door.advance(crate::ladder::FLOOR * 2);
        door.settle().await;
        let job = door.await_job(second, |_| true).await;
        assert!(!job.state.is_terminal(), "{job:?}");
        assert_eq!(
            journal_projection(&door.journal()),
            [
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, true
                ]),
            ],
            "no trial reached the wire"
        );
        let logged = logged(&mut door).await;
        assert!(
            logged
                .iter()
                .any(|line| line.starts_with("CLOSURES NOT WRITTEN at ")),
            "{logged:?}"
        );
        door.finish().await;
    });
}

/// C130, the daemon log: a component case of the log file, which no
/// frontend reads through the protocol (the job's failure, the journal
/// and `Dashboard.errors` are the wire table's row
/// `a_get_3xx_fails_its_job_with_the_target_redacted_and_no_body`). A
/// GET's 302 whose body and `Location` carry the sentinel leaves none of
/// it in the log.
#[tokio::test]
async fn a_get_3xx_keeps_its_target_out_of_the_daemon_log() {
    let (transport, requests, ends) = scripted_transport(vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        c130_redirect(),
    ]);
    let (daemon, log_path) =
        test_daemon(Boundary::Function, transport, Arc::new(ParkingClock::new()));
    let dispatcher = tokio::spawn(daemon.clone().dispatcher());
    let id = daemon
        .submit("fetch".into(), json!({}), 0, "test".into(), None)
        .unwrap();
    assert_eq!(wait_terminal(&daemon, id).await.0.state, JobState::Failed);
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("302 Found"), "the log names the 302: {log}");
    assert!(
        !log.contains(C130_SENTINEL),
        "the daemon log kept it: {log}"
    );
    assert_whole(&ends);
    finish_harness_wire(dispatcher, &log_path, &requests);
}

// ---- C226: a job's request starts in the dispatcher's pass ----------------

/// A server for C226's waits. Every route's HEAD reads its window full
/// (one per `period` seconds) and every GET reports the one; the token
/// endpoint rotates to `at-new`; a GET carrying `at-old` is answered
/// 401, any other GET answered. Each request's method and bearer come
/// back in `seen`.
fn one_a_window_server(period: u64, seen: Arc<Mutex<Vec<(String, String)>>>) -> Server {
    let headers = format!(
        "X-Rate-Limit-Policy: c226-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 1:{period}:60\r\nX-Rate-Limit-Account-State: 1:{period}:0\r\n"
    );
    Server::own(move |request: mockggg::HttpRequest| {
        let bearer = request
            .headers
            .get("authorization")
            .cloned()
            .unwrap_or_default();
        let answer = if request.path == "/token" {
            let grant = token_body("at-new", "rt-rotated", "test-user");
            reply("200 OK", TOKEN_HEADERS, &grant)
        } else if request.method == "HEAD" {
            reply("204 No Content", &headers, "")
        } else if bearer == "Bearer at-old" {
            reply("401 Unauthorized", &headers, r#"{"error":"expired"}"#)
        } else {
            reply("200 OK", &headers, r#"{"items":[],"characters":[]}"#)
        };
        seen.lock().unwrap().push((request.method.clone(), bearer));
        async move { answer }
    })
}

/// `test-user` holding `at-old` with `life` left on `clock`'s wall,
/// beside its refresh token.
fn session_with_life(clock: &ParkingClock, life: Duration) -> Sessions {
    let mut sessions = logged_in_sessions();
    let session = sessions.one_mut();
    session.access_token = Some("at-old".into());
    session.access_expires_at = Some(clock.wall() + life);
    sessions
}

/// C226 at the door: a job whose token has no more life than a send's
/// deadline sends its account's refresh before its GET, and reads
/// waiting through it, no start kept. The account transport holds the
/// refresh; the GET that follows carries the token it granted. (A token
/// with a second more is sent on: `refresh.rs`,
/// `a_restored_session_refreshes_within_the_margin_of_expiry`.)
#[test]
fn c226_a_token_with_no_more_life_than_a_sends_deadline_is_refreshed_first_its_job_waiting() {
    let clock = Arc::new(ParkingClock::new());
    let mut sessions = two_accounts();
    let session = sessions.find_mut(TEST_ID).expect("test-user's session");
    session.access_token = Some("at-old".into());
    session.access_expires_at = Some(clock.wall() + REQUEST_TIMEOUT);
    Door::open(
        Server::Account(("POST", "/token", 0)),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        door.await_behind_own_holds("awaiting the refresh at the server", arrived)
            .await
            .unwrap();
        let job = door.status(id).await;
        assert_eq!(job.state, JobState::Waiting, "through its refresh: {job:?}");
        assert_eq!(job.times.started_at, None, "{job:?}");
        release.send(()).unwrap();
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let wire = door.sent();
        assert_eq!(
            wire,
            [sent("test-user", "POST"), sent("test-user", "GET")],
            "the refresh, then the GET on the token it granted"
        );
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
}

/// C226 at the door: a token that expires while its job waits out a full
/// window costs no 401. The token has seventy seconds when the route's
/// HEAD carries it; the window the HEAD reports holds the job ninety,
/// waiting, so the token has expired by twenty seconds when the pass
/// takes the job's step: the refresh goes first and the GET carries the
/// new token. Breaker:
/// read the token when the job is first taken and keep it across the
/// wait, and the GET carries `at-old`, answered 401.
#[test]
fn c226_a_token_that_expires_while_its_job_waits_out_a_window_costs_no_401() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = session_with_life(&clock, Duration::from_secs(70));
    let seen: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let wire = seen.clone();
    Door::open(
        one_a_window_server(90, seen),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(move |mut door| async move {
        let id = door.submit("characters", Some(TEST_ID)).await;
        door.settle().await;
        {
            let _hold = door.hold_clock();
            assert_eq!(door.status(id).await.state, JobState::Waiting);
            assert_eq!(
                *wire.lock().unwrap(),
                [("HEAD".to_string(), "Bearer at-old".to_string())],
                "the HEAD went on the token it had; the window holds the GET"
            );
        }
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        assert_eq!(door.journal_methods(), ["HEAD", "POST", "GET"]);
        let statuses: Vec<u64> = door
            .journal()
            .iter()
            .filter_map(|line| line["status"].as_u64())
            .collect();
        assert_eq!(statuses, [204, 200, 200], "no 401");
        assert_eq!(
            wire.lock().unwrap().last(),
            Some(&("GET".to_string(), "Bearer at-new".to_string()))
        );
        door.finish().await;
    });
}

/// C226 at the door: a refresh that grants a token with no more life
/// than a send's deadline fails its job in words that give both numbers,
/// and nothing loops: one POST in the journal, no GET, however far the
/// clock then moves. Breaker: leave the job waiting after such a grant,
/// and every pass asks for another refresh.
#[test]
fn c226_a_refresh_granting_no_more_than_a_sends_deadline_fails_its_job_unsent() {
    let grant = json!({
        "access_token": "at-short",
        "refresh_token": "rt-rotated",
        "expires_in": REQUEST_TIMEOUT.as_secs(),
        "username": "test-user",
    })
    .to_string();
    Door::open(
        Server::Script(vec![token_answer("200 OK", TOKEN_HEADERS, Some(&grant))]),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(logged_in_sessions())
    .run(|mut door| async move {
        let id = door.submit("profile", Some(TEST_ID)).await;
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Failed, "{outcome:?}");
        let Outcome::Failure { error, kind, .. } = outcome else {
            panic!("the job failed")
        };
        assert_eq!(
            error,
            "the token refresh for test-user granted an access token with 60 s of life, and a \
             send needs one that outlives its deadline of 60 s; nothing was sent for this job"
        );
        assert_eq!(kind, Some(FailureKind::Upstream));
        door.settle().await;
        door.advance(Duration::from_secs(120));
        door.settle().await;
        assert_eq!(door.journal_methods(), ["POST"], "one refresh, no GET");
        door.finish().await;
    });
}

/// C226: a waiting job costs no wake. Nothing runs for it until it can
/// send: it has no task, the dispatcher is the one thing parked on the
/// clock for it, to the instant its wait ends, and no log line is
/// written meanwhile. A component test on the door's runtime (C158): it
/// reads the clock's sleepers and their deadline.
///
/// - Behind a window of a minute, which its route's HEAD read full: the
///   one park is the dispatcher's, for the whole of the wait. Breaker:
///   slice the dispatcher's wait to a second, and the park is due in one.
/// - Behind another lane's trial of a block, held at the server: nothing
///   says when the trial is answered, so the dispatcher parks on no
///   clock for it and its answer's end wakes the pass; the one park is
///   the held send's deadline. Breaker: answer a trial that is out with
///   a wait to ask again, and the dispatcher's park is a second one.
#[test]
fn c226_a_waiting_job_costs_no_wake() {
    // Behind its window.
    let clock = Arc::new(ParkingClock::new());
    let parking = clock.clone();
    Door::open(
        one_a_window_server(60, Arc::default()),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        let clock = parking;
        let id = door.submit("fetch", None).await;
        door.settle().await;
        let hold = door.hold_clock();
        assert_eq!(door.status(id).await.state, JobState::Waiting);
        assert_eq!(clock.sleepers(), 1, "the dispatcher's park, and no other");
        let due = clock.next_deadline().expect("its deadline") - clock.now();
        assert!(
            due > Duration::from_secs(59),
            "parked for the whole of the window's wait, not a slice of it: {due:?}"
        );
        let log = door.log_text();
        door.advance(Duration::from_secs(30));
        door.quiet().await;
        assert_eq!(clock.sleepers(), 1);
        assert_eq!(door.status(id).await.state, JobState::Waiting);
        assert_eq!(door.log_text(), log, "no log line till it sends");
        drop(hold);
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        door.finish().await;
    });

    // Behind another lane's held trial.
    let clock = Arc::new(ParkingClock::new());
    let parking = clock.clone();
    let sessions = live_sessions(&clock);
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let wire = seen.clone();
    let (arrived_tx, arrived) = tokio::sync::oneshot::channel::<()>();
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let barriers = Mutex::new(Some((arrived_tx, released)));
    let server = Server::own(move |request: mockggg::HttpRequest| {
        let headers = format!(
            "X-Rate-Limit-Policy: c226-{}\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n",
            request.path.trim_start_matches('/')
        );
        let line = format!("{} {}", request.method, request.path);
        let fetches = {
            let mut seen = seen.lock().unwrap();
            seen.push(line.clone());
            seen.iter().filter(|seen| *seen == "GET /fetch").count()
        };
        let challenge = ScriptedResponse::cloudflare_403_challenge();
        let (answer, held) = match (line.as_str(), fetches) {
            ("GET /fetch", 1) => (
                reply(challenge.status, &challenge.headers, &challenge.body),
                None,
            ),
            ("GET /fetch", _) => (
                reply("200 OK", &headers, r#"{"items":["the trial"]}"#),
                barriers.lock().unwrap().take(),
            ),
            _ if request.method == "HEAD" => (reply("204 No Content", &headers, ""), None),
            _ => (reply("200 OK", &headers, r#"{"characters":[]}"#), None),
        };
        async move {
            if let Some((arrived, released)) = held {
                let _ = arrived.send(());
                let _ = released.await;
            }
            answer
        }
    });
    Door::open(server, clock, Arc::new(RecordingCredentialStore::default()))
        .sessions(sessions)
        .run(move |mut door| async move {
            let clock = parking;
            let blocked = door.submit("fetch", None).await;
            let (job, outcome) = door.await_terminal(blocked).await;
            assert_eq!(job.state, JobState::Failed, "{outcome:?}");
            door.advance(crate::ladder::FLOOR + Duration::from_secs(1));
            let trial = door.submit("fetch", None).await;
            door.await_behind_own_holds("awaiting the trial held at the server", arrived)
                .await
                .unwrap();
            // The clock stands under the held trial: the spacing after its
            // start passes by the scenario's hand.
            door.advance(crate::ratelimit::SPACING);
            let behind = door.submit("characters", Some(ALICE_ID)).await;
            door.quiet().await;
            let sent_so_far = wire.lock().unwrap().len();
            assert_eq!(sent_so_far, 3, "{:?}", wire.lock().unwrap());
            assert_eq!(door.status(behind).await.state, JobState::Waiting);
            assert_eq!(
                clock.sleepers(),
                1,
                "the held trial's deadline, and no park of the dispatcher's"
            );
            let due = clock.next_deadline().expect("its deadline") - clock.now();
            assert!(
                due > Duration::from_secs(50),
                "the one park is the trial's deadline: {due:?}"
            );
            let log = door.log_text();
            door.advance(Duration::from_secs(5));
            door.quiet().await;
            assert_eq!(clock.sleepers(), 1);
            assert_eq!(door.status(behind).await.state, JobState::Waiting);
            assert_eq!(door.log_text(), log, "no log line till it sends");
            assert_eq!(wire.lock().unwrap().len(), sent_so_far);
            release.send(()).unwrap();
            for id in [trial, behind] {
                let (job, outcome) = door.await_terminal(id).await;
                assert_eq!(job.state, JobState::Done, "job {id}: {outcome:?}");
            }
            assert_eq!(
                *wire.lock().unwrap(),
                [
                    "HEAD /fetch",
                    "GET /fetch",
                    "GET /fetch",
                    "HEAD /character",
                    "GET /character"
                ]
            );
            door.finish().await;
        });
}

/// C226 with C216 (a closure ends by the wall clock): a wait at a start
/// ends on either face. A block's closure stands on file for two minutes
/// and a job waits on it, the dispatcher parked. The lid closes past the
/// closure's end, the monotonic face unmoved and the clock held, and the
/// trial (the route's opening HEAD) goes with no other wake. Breaker:
/// sleep the dispatcher's wait on the monotonic face alone, and nothing
/// is sent until the clock moves.
#[test]
fn c226_a_lid_closed_past_a_closures_end_lets_its_trial_go_on_waking() {
    let dir = TestPath::dir();
    let path = dir.join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let now = clock
        .wall()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    std::fs::write(
        &path,
        format!(
            r#"{{"closures":[{{"kind":"block","since":{now},"secs":120,"until":{},"trial_out":false}}]}}"#,
            now + 120
        ),
    )
    .unwrap();
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
    ];
    let parking = clock.clone();
    Door::open(
        Server::Script(script),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .closures(path.to_path_buf())
    .run(|mut door| async move {
        let clock = parking;
        let id = door.submit("fetch", None).await;
        door.settle().await;
        let hold = door.hold_clock();
        assert_eq!(clock.sleepers(), 1, "the dispatcher's park");
        let at = clock.now();
        door.laptop_sleep(Duration::from_secs(121));
        door.quiet().await;
        assert_eq!(clock.now(), at, "the monotonic face never moved");
        let methods: Vec<_> = door
            .journal()
            .iter()
            .map(|line| line["method"].clone())
            .collect();
        assert_eq!(methods, [json!("HEAD")], "the trial went on waking");
        drop(hold);
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        door.finish().await;
    });
}

/// C226 with invariant 1: the spacing is between two requests' reaching
/// the transport, however late a send's task is run after the pass that
/// started it. A component test (C158): the dispatcher's own loop body is
/// called by hand, and the clock moves on 50 ms before the runtime runs
/// the job's task: its HEAD, then its GET. Breaker: leave the start at the step's instant,
/// and the second request comes 150 ms after the first.
#[tokio::test]
async fn c226_the_spacing_counts_from_a_request_reaching_the_transport() {
    let clock = Arc::new(ParkingClock::new());
    let reached: Arc<Mutex<Vec<(String, Instant)>>> = Arc::default();
    let transport = {
        let (reached, clock) = (reached.clone(), clock.clone());
        InProcess::new(&Hold::new(), move |request: mockggg::HttpRequest| {
            reached
                .lock()
                .unwrap()
                .push((format!("{} {}", request.method, request.path), clock.now()));
            let headers = format!(
                "X-Rate-Limit-Policy: c226-{}\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n",
                request.path.trim_start_matches('/').replace('/', "-")
            );
            async move { reply("204 No Content", &headers, "") }
        })
    };
    let (daemon, log_path) = test_daemon_at(
        Boundary::Clock,
        Provider::mock(BASE),
        transport,
        clock.clone(),
        RailsConfig::default(),
        test_log_path(),
        live_sessions(&clock),
    );
    daemon
        .submit(
            "characters".into(),
            json!({}),
            0,
            "test".into(),
            Some(ALICE_ID.into()),
        )
        .unwrap();
    let first = clock.now();
    let spacing = crate::ratelimit::SPACING;
    let short = Duration::from_millis(1);
    let late = Duration::from_millis(50);

    assert_eq!(daemon.dispatch(), None, "a send is out");
    clock.advance(late);
    let ended = || async {
        tokio::time::timeout(HANG, async {
            while !daemon.shared.lock().unwrap().active_jobs.is_empty() {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the send ends");
    };
    ended().await;
    assert_eq!(daemon.dispatch(), Some(spacing));
    clock.advance(spacing - short);
    assert_eq!(daemon.dispatch(), Some(short));
    clock.advance(short);
    daemon.dispatch();
    ended().await;
    assert_eq!(
        *reached.lock().unwrap(),
        [
            ("HEAD /character".to_string(), first + late),
            ("GET /character".to_string(), first + late + spacing),
        ],
        "the spacing after the first reached the transport"
    );
    assert_journal_matches_wire(&log_path, &["HEAD".to_string(), "GET".to_string()]);
    finish_harness(None, &log_path);
}

// ---- C25: a cancel reaches a job parked at the choke point ----------------

/// The cancel family's door: the account server holding the request
/// `hold` names, the two accounts' sessions.
fn cancel_door(hold: (&'static str, &'static str, usize)) -> DoorBuilder {
    Door::open(
        Server::Account(hold),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(two_accounts())
}

/// `Request::Cancel` of job `id`, acknowledged.
async fn cancel(door: &mut Door, id: JobId) {
    match door.request(Request::Cancel { id }).await {
        Response::Ack { .. } => {}
        other => panic!("the cancel of job {id} answered {other:?}"),
    }
}

/// Job `id`'s outcome, its end awaited through the protocol.
async fn outcome_of(door: &mut Door, id: JobId) -> Outcome {
    door.await_terminal(id).await.1
}

/// C25: a cancel reaches a job waiting on its refresh's wait on the
/// token route. `other` refreshes once, so the route's policy is
/// learned; the clock moves past the token that refresh installed, so
/// `other`'s second job refreshes again, and that POST is held on the
/// wire, holding the token's lane (C222, a send's start); `test-user`'s
/// job, waiting, owns its own refresh flight and waits for the
/// lane (the runtime quiet under the held send). The job is cancelled and
/// the POST released: the job's refresh is turned away at its next try at
/// its start, nothing is sent for it, and it concludes cancelled. The next job
/// for the same account refreshes and goes out.
#[test]
fn a_cancel_reaches_a_job_waiting_on_the_token_route() {
    cancel_door(("POST", "/token", 1)).run(|mut door| async move {
        let (arrived, release) = door.held();
        let warm = door.submit("profile", Some(OTHER_ID)).await;
        assert!(matches!(
            outcome_of(&mut door, warm).await,
            Outcome::Success { .. }
        ));
        // Past the hour the account server's grant installs.
        door.advance(Duration::from_secs(3600));
        let first = door.submit("profile", Some(OTHER_ID)).await;
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("other's second refresh reached the server")
            .unwrap();
        // The clock stands still under the held POST: the spacing a
        // send beside it waits (C222) passes by the scenario's hand.
        door.advance(crate::ratelimit::SPACING);
        let parked = door.submit("profile", Some(TEST_ID)).await;
        door.quiet().await;
        let warmed = [
            sent("other", "POST"),
            sent("other", "GET"),
            sent("other", "POST"),
        ];
        assert_eq!(door.sent(), warmed, "the parked refresh has sent nothing");
        cancel(&mut door, parked).await;
        release.send(()).unwrap();

        let outcome = outcome_of(&mut door, parked).await;
        assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}");
        assert!(matches!(
            outcome_of(&mut door, first).await,
            Outcome::Success { .. }
        ));
        let mut expected = warmed.to_vec();
        expected.push(sent("other", "GET"));
        assert_eq!(
            door.sent(),
            expected,
            "nothing was sent for the cancelled job"
        );
        let next = door.submit("profile", Some(TEST_ID)).await;
        assert!(matches!(
            outcome_of(&mut door, next).await,
            Outcome::Success { .. }
        ));
        expected.extend([sent("test-user", "POST"), sent("test-user", "GET")]);
        assert_eq!(door.sent(), expected);
        assert_eq!(door.journal_methods(), wire_methods_of(&expected));
        door.finish().await;
    });
}

/// C25 and C226: a refresh waiting at its start on the token endpoint's
/// rate limit leaves as soon as what it waits on changes, the clock not
/// moved: called off when its job is cancelled, halted when the exit
/// begins. A component test (C158): the refresh is called as a job's task
/// calls it, on a clock nothing moves, so only a wake can end its wait;
/// the first refresh's answer spends the endpoint's window of one.
/// Breaker: leave the cancel or the exit untold, or sleep out the step's
/// wait, and the refresh is still waiting at the hang ceiling.
#[tokio::test]
async fn c226_a_refresh_waiting_at_its_start_leaves_at_a_cancel_or_the_exit() {
    for exit in [false, true] {
        let clock = Arc::new(ParkingClock::new());
        let transport = InProcess::new(&Hold::new(), |_: mockggg::HttpRequest| async {
            reply(
                "200 OK",
                "X-Rate-Limit-Policy: c226-token\r\nX-Rate-Limit-Rules: Ip\r\n\
X-Rate-Limit-Ip: 1:60:60\r\nX-Rate-Limit-Ip-State: 1:60:0\r\n",
                &token_body("at-new", "rt-rotated", "test-user"),
            )
        });
        let (daemon, log_path) = test_daemon_at(
            Boundary::Clock,
            Provider::mock(BASE),
            transport,
            clock.clone(),
            RailsConfig::default(),
            test_log_path(),
            logged_in_sessions(),
        );
        daemon
            .valid_access_token(None, true, None)
            .await
            .expect("the first refresh lands");
        let id = daemon
            .submit(
                "profile".into(),
                json!({}),
                0,
                "test".into(),
                Some(TEST_ID.into()),
            )
            .unwrap();
        let refresh = tokio::spawn({
            let daemon = daemon.clone();
            async move { daemon.valid_access_token(None, true, Some(id)).await }
        });
        tokio::time::timeout(HANG, async {
            while clock.sleepers() == 0 {
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("the refresh waits at its start");
        let at = clock.now();
        if exit {
            assert!(daemon.begin_exit("test: exit"));
        } else {
            daemon.cancel(id).unwrap();
        }
        let refusal = tokio::time::timeout(HANG, refresh)
            .await
            .expect("the refresh left its wait")
            .unwrap()
            .expect_err("nothing was sent for it");
        match exit {
            true => assert!(refusal.halted, "{}", refusal.message),
            false => assert!(refusal.cancelled, "{}", refusal.message),
        }
        assert_eq!(clock.now(), at, "the clock never moved");
        let posts = read_journal(&journal_of(&log_path))
            .iter()
            .filter(|line| line["method"] == "POST")
            .count();
        assert_eq!(posts, 1, "nothing sent for the refresh that waited");
        finish_harness(None, &log_path);
    }
}

/// C25: a cancel reaches a job before its own send. The job is cancelled
/// while its refresh's POST is on the wire and concludes cancelled, as a
/// waiting job does; the POST, already admitted, lands and its tokens
/// are kept; no pass takes the ended job, so its GET never starts. The
/// next
/// job goes out on the kept token, with no second refresh.
#[test]
fn a_cancel_during_the_refresh_turns_the_jobs_send_away() {
    cancel_door(("POST", "/token", 0)).run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the refresh reached the server")
            .unwrap();
        cancel(&mut door, id).await;
        release.send(()).unwrap();

        let outcome = outcome_of(&mut door, id).await;
        assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}");
        assert_eq!(
            door.sent(),
            [sent("test-user", "POST")],
            "the admitted refresh landed; the job's own GET was never sent"
        );
        let next = door.submit("profile", Some(TEST_ID)).await;
        assert!(matches!(
            outcome_of(&mut door, next).await,
            Outcome::Success { .. }
        ));
        let wire = door.sent();
        assert_eq!(wire, [sent("test-user", "POST"), sent("test-user", "GET")]);
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
}

/// C25 stops at admission: a cancel that lands while the job's GET is on
/// the wire un-sends nothing. The GET lands and is journaled, and the job
/// concludes as a running job cancelled at its end always has: cancelled.
#[test]
fn a_cancel_after_admission_leaves_the_send_landed() {
    cancel_door(("GET", "/profile", 0)).run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the GET reached the server")
            .unwrap();
        cancel(&mut door, id).await;
        release.send(()).unwrap();

        let outcome = outcome_of(&mut door, id).await;
        assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}");
        let wire = door.sent();
        assert_eq!(wire, [sent("test-user", "POST"), sent("test-user", "GET")]);
        let journal = door.journal();
        assert_eq!(journal.len(), 2);
        assert_eq!(journal[1]["method"], "GET");
        assert_eq!(
            journal[1]["ok"], true,
            "the admitted GET landed: {journal:?}"
        );
        assert_eq!(door.journal_methods(), wire_methods_of(&wire));
        door.finish().await;
    });
}

/// C25 on a shared refresh: a cancel of one job never cancels the refresh
/// for another. `test-user`'s profile job owns the flight and its
/// `whoami` waits on it, both behind `other`'s POST on the token route
/// (each read joined by the runtime gone quiet under that held POST).
/// Cancelling the owner, the waiter, or both: one POST goes out while
/// either job still wants it (a cancelled owner's flight is called off and
/// the waiter asks again), the job still wanted goes out, the cancelled
/// one concludes cancelled with no send of its own, and when both are
/// cancelled the POST is never sent.
#[test]
fn a_cancel_of_one_job_on_a_shared_refresh_keeps_it_for_the_other() {
    for (cancel_owner, cancel_waiter) in [(true, false), (false, true), (true, true)] {
        let case = format!("owner cancelled {cancel_owner}, waiter cancelled {cancel_waiter}");
        cancel_door(("POST", "/token", 0)).run(move |mut door| async move {
            let (arrived, release) = door.held();
            let first = door.submit("profile", Some(OTHER_ID)).await;
            tokio::time::timeout(HANG, arrived)
                .await
                .expect("other's refresh reached the server")
                .unwrap();
            // The clock stands still under the held POST: the spacing a
            // send beside it waits (C222) passes by the scenario's hand.
            door.advance(crate::ratelimit::SPACING);
            let owner = door.submit("profile", Some(TEST_ID)).await;
            door.quiet().await;
            let waiter = door.submit("whoami", Some(TEST_ID)).await;
            door.quiet().await;
            if cancel_owner {
                cancel(&mut door, owner).await;
            }
            if cancel_waiter {
                cancel(&mut door, waiter).await;
            }
            release.send(()).unwrap();

            for (id, cancelled) in [(owner, cancel_owner), (waiter, cancel_waiter)] {
                let outcome = outcome_of(&mut door, id).await;
                if cancelled {
                    assert!(
                        matches!(outcome, Outcome::Cancelled),
                        "{case}: job {id}: {outcome:?}"
                    );
                } else {
                    assert!(
                        matches!(outcome, Outcome::Success { .. }),
                        "{case}: job {id}: {outcome:?}"
                    );
                }
            }
            outcome_of(&mut door, first).await;
            let wire = door.sent();
            let mut test_user: Vec<String> = wire
                .iter()
                .filter(|(_, account)| account == "test-user")
                .map(|(method, _)| method.clone())
                .collect();
            test_user.sort();
            let sent: &[&str] = match (cancel_owner, cancel_waiter) {
                (true, true) => &[],
                (true, false) => &["POST"],
                (false, _) => &["GET", "POST"],
            };
            assert_eq!(test_user, sent, "{case}");
            // `other`'s GET and `test-user`'s POST may cross on the wire,
            // so the journal is held to the wire as a count of each
            // method.
            let mut wire = wire_methods_of(&wire);
            let mut journal = door.journal_methods();
            wire.sort();
            journal.sort();
            assert_eq!(journal, wire, "{case}");
            door.finish().await;
        });
    }
}

// ---- C144: a store that cannot record fails the job, keeping the body ---

/// A facts file a newer daemon wrote: its schema version past this one's.
fn schema_too_new(dir: &std::path::Path, account: &str) {
    let conn =
        rusqlite::Connection::open(acquisition_store::index::account_path(dir, account)).unwrap();
    conn.pragma_update(None, "user_version", 9_999).unwrap();
}

fn kept_failure(outcome: &Outcome) -> (&str, &Value) {
    let Outcome::Failure {
        error,
        kind: Some(FailureKind::NotRecorded),
        payload: Some(payload),
        ..
    } = outcome
    else {
        panic!("a not_recorded failure keeping its body (C165): {outcome:?}")
    };
    (error, payload)
}

/// C144 (the daemon reports no success it did not earn): a job whose
/// response cannot be recorded after its send fails, never logged and
/// reported done — a facts file with a schema newer than this daemon's, a
/// store that refuses the write after it opened — and the failure names
/// the store's fault and keeps the params and the fetched body as its
/// payload, so the send is not wasted.
#[test]
fn c144_a_store_that_cannot_record_fails_the_job_and_keeps_the_body() {
    let (mut daemon, log_path) =
        test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let dir = TestPath::dir();
    Arc::get_mut(&mut daemon).unwrap().store_dir = Some(dir.to_path_buf());
    let params = json!({ "league": "Standard" });
    let body = json!({ "stashes": [ { "id": "t1", "name": "T", "type": "PremiumStash" } ] });

    // the accounts' ids, bound to the files their names give (C201)
    {
        let mut s = daemon.shared.lock().unwrap();
        s.auth.facts.bind_unbound("u-a", "A#1");
        s.auth.facts.bind_unbound("u-b", "B#2");
    }

    // Unopenable: a schema newer than this daemon's.
    schema_too_new(&dir, "A#1");
    let failed = daemon
        .record(Some("u-a"), "stashes", &params, &body)
        .unwrap_err();
    let (error, payload) = kept_failure(&failed);
    assert!(
        error.contains("fetched, but the store could not record it")
            && error.contains("could not open"),
        "{error}"
    );
    assert_eq!(payload, &json!({ "params": params, "body": body }));

    // Unwritable after the open: the daemon holds the account's store
    // open, and its file then refuses the ingest's first write (a trigger
    // set through a second connection, as `break_queue` breaks the queue).
    let path = acquisition_store::index::account_path(&dir, "B#2");
    *daemon.store.lock().unwrap() = Some((path.clone(), FactsWriter::open(&path).unwrap()));
    let second = rusqlite::Connection::open(&path).unwrap();
    second
        .execute_batch(
            "CREATE TRIGGER staged BEFORE INSERT ON responses
             BEGIN SELECT RAISE(ABORT, 'staged: this file takes no response'); END;",
        )
        .unwrap();
    let failed = daemon
        .record(Some("u-b"), "stashes", &params, &body)
        .unwrap_err();
    let (error, payload) = kept_failure(&failed);
    assert!(error.contains("recording failed"), "{error}");
    assert_eq!(payload["body"], body);
    second.execute_batch("DROP TRIGGER staged;").unwrap();
    drop(second);

    // A malformed body stays the store's refusal, its evidence in `refused`.
    *daemon.store.lock().unwrap() = None;
    let refused = daemon
        .record(Some("u-b"), "stashes", &params, &json!({ "stashes": {} }))
        .unwrap_err();
    assert!(
        matches!(&*refused, Outcome::Failure { payload: None, error, .. } if error.contains("malformed")),
        "{refused:?}"
    );
    drop(daemon);
    finish_harness(None, &log_path);
}

/// C144 (the daemon reports no success it did not earn): a kind the store
/// knows no place for (`Endpoint::from_job` answers `None`) fails the job
/// naming the kind, never returns `Ok` with the job ended done and
/// nothing stored. No kind a client can submit reaches this arm today
/// (every caller of `record` is a kind the store knows), so the pin is a
/// direct call with a test-only kind, as the test above is. The failure
/// keeps the params and the body, and no account file is created for a
/// response nothing can be recorded under.
#[test]
fn c144_a_kind_the_store_cannot_place_fails_the_job_naming_the_kind() {
    let (mut daemon, log_path) =
        test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let dir = TestPath::dir();
    Arc::get_mut(&mut daemon).unwrap().store_dir = Some(dir.to_path_buf());
    let params = json!({ "league": "Standard", "id": "t1" });
    let body = json!({ "items": [] });

    daemon
        .shared
        .lock()
        .unwrap()
        .auth
        .facts
        .bind_unbound("u-a", "A#1");
    let failed = daemon
        .record(Some("u-a"), "test-only-kind", &params, &body)
        .unwrap_err();
    let (error, payload) = kept_failure(&failed);
    assert!(
        error.contains("fetched, but the store could not record it")
            && error.contains("no place for a test-only-kind response"),
        "{error}"
    );
    assert_eq!(payload, &json!({ "params": params, "body": body }));
    assert!(
        !acquisition_store::index::account_path(&dir, "A#1").exists(),
        "no account file for a kind nothing can be recorded under"
    );
    assert!(daemon.store.lock().unwrap().is_none(), "no store opened");
    drop(daemon);
    finish_harness(None, &log_path);
}

/// C144 end to end: the job a store cannot record for ends failed, never
/// done, its outcome carrying the body GGG answered.
#[test]
fn c144_a_job_whose_store_cannot_open_ends_failed_with_its_body() {
    let store_dir = TestPath::dir();
    schema_too_new(&store_dir, "test-user");
    Door::open(
        Server::Account(("GET", "/never", 0)),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(logged_in_sessions())
    .store_dir(store_dir.to_path_buf())
    .run(|mut door| async move {
        let id = door.submit("profile", Some(TEST_ID)).await;
        let (info, outcome) = door.await_terminal(id).await;
        assert_eq!(info.state, JobState::Failed, "{outcome:?}");
        let (_, payload) = kept_failure(&outcome);
        assert_eq!(payload["body"]["uuid"], "uuid-test-user");
        assert_eq!(
            door.sent(),
            [sent("test-user", "POST"), sent("test-user", "GET")]
        );
        door.finish().await;
    });
}

/// C144 (the daemon reports no success it did not earn): a restart after
/// a failed write. A daemon on a file-backed `daemon.db` whose account's
/// facts file is newer than it fails the profile job with the body kept
/// (the test above, end to end); a second lifetime on the same
/// `daemon.db`, its queue restored as a start restores it, restores no
/// open job, since the table holds the row as failed (C6: terminal rows
/// are history, not the queue), answers the id from the table as that
/// failure with its body, lists no job and so has nothing to replay: it
/// journals nothing, and the account server's record at the end is
/// lifetime 1's two sends and nothing more, read from the server, never
/// from a daemon's report of itself.
#[test]
fn c144_a_restart_after_a_failed_record_keeps_the_failure_and_replays_nothing() {
    let db = test_db_path();
    let store_dir = TestPath::dir();
    schema_too_new(&store_dir, "test-user");
    let clock = Arc::new(ParkingClock::new());
    let parking = clock.clone();
    let dir = store_dir.to_path_buf();
    let path = db.to_path_buf();
    Door::open(
        Server::Account(("GET", "/never", 0)),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(logged_in_sessions())
    .store_dir(store_dir.to_path_buf())
    .jobs_db(JobDb::open(&db).unwrap())
    .restore_jobs(Retention::default())
    .run(|mut door| async move {
        // Lifetime 1: the job fails after its send, its row written failed.
        let id = door.submit("profile", Some(TEST_ID)).await;
        let (info, outcome) = door.await_terminal(id).await;
        assert_eq!(info.state, JobState::Failed, "{outcome:?}");

        // Lifetime 2: restored from the same file, its dispatcher running.
        let mut restarted = Door::open(
            Server::None,
            parking,
            Arc::new(RecordingCredentialStore::default()),
        )
        .sessions(logged_in_sessions())
        .store_dir(dir)
        .jobs_db(JobDb::open(&path).unwrap())
        .restore_jobs(Retention::default())
        .beside(&door)
        .await;
        let jobs = restarted.every_job().await;
        assert!(jobs.is_empty(), "no job restored: {jobs:?}");
        let stored = match restarted.request(Request::Result { id }).await {
            Response::Result { outcome, .. } => outcome,
            other => panic!("the failed job is answered from the table: {other:?}"),
        };
        let (error, payload) = kept_failure(&stored);
        assert!(error.contains("could not record it"), "{error}");
        assert_eq!(payload["body"]["uuid"], "uuid-test-user");
        assert!(restarted.journal().is_empty(), "the restart sent nothing");
        restarted.finish().await;

        assert_eq!(
            door.sent(),
            [sent("test-user", "POST"), sent("test-user", "GET")],
            "the server saw lifetime 1's sends and nothing more"
        );
        door.finish().await;
    });
}

// ---- C158: the wire table, through the door ----

/// One row of the wire table: a script the server answers, the steps a
/// frontend takes through the door in order, and what crosses the
/// boundary back. Every job the daemon lists at the row's end, in id
/// order (as `Request::List` lists them under `all`), ends as [`Job`]
/// says; the journal's sends
/// are the row's as [`journal_projection`] reads them; each fragment of
/// `forbids` is absent from every surface it names; and the parking
/// clock moved at most `virtual_at_most` over the row. A step of the
/// script `quiet` names answers in one of the scripted transport's quiet
/// forms ([`Quiet`]). What the daemon's
/// status and dashboard answer mid-row is asserted by the step that reads
/// it ([`Step`]).
#[derive(Default)]
struct Row {
    /// What the row pins: where a ruling's *Pinned* names the test the
    /// row replaced, that test's name, then the case.
    name: String,
    script: Vec<ScriptedResponse>,
    /// The script's steps, by place, answered quietly.
    quiet: Vec<(usize, Quiet)>,
    /// The daemon starts with `test-user`'s session
    /// ([`logged_in_sessions`]), else with one empty session.
    logged_in: bool,
    steps: Vec<Step>,
    jobs: Vec<Job>,
    journal: Vec<Value>,
    forbids: Vec<Forbid>,
    virtual_at_most: Option<Duration>,
}

/// How a step of a row's script answers when it does not answer at once
/// (C161: the send's deadline cuts it on the door's clock).
enum Quiet {
    /// Silent before its headers (`Scripted::Silent`).
    Silent,
    /// Its head after this long on the door's clock, then a silent body
    /// (`Scripted::Delayed`).
    Delayed(Duration),
    /// The whole answer after this long on the door's clock: a send held
    /// open on the wire, then answered (`Scripted::Late`).
    Late(Duration),
}

/// One step of a row, through the door, as a frontend takes it.
enum Step {
    /// Submits sent one after another, none awaited: jobs queued
    /// together. A submitted job is named after by its place among the
    /// row's submits.
    Send(Vec<Request>),
    /// The submitted jobs named, each awaited to the state given: a
    /// terminal one through `await_terminal`; a waiting one once the
    /// runtime has settled ([`Door::settle`]: the daemon has done all it
    /// can without time moving), through `await_job`.
    Await(Vec<(usize, JobState)>),
    /// `Request::Cancel` of the submitted job named, acknowledged.
    Cancel(usize),
    /// The clock moves this long by the scenario's hand
    /// ([`Door::advance`]), every sleeper due waking.
    Advance(Duration),
    /// The daemon has done all it can without time moving
    /// ([`Door::settle`]): what an advance woke has gone as far as it can.
    Settle,
    /// `Request::DaemonStatus {}`: its `rails.halted` carries these words,
    /// or is `None`.
    DaemonStatus { halted: Option<String> },
    /// `Request::DaemonStatus {}`: its `rails.closures` are these, each
    /// its kind and its routes as [`closed_of`] reads it (C216).
    Closed(Vec<&'static str>),
    /// `Request::Dashboard {}`: its `errors`, the daemon log's lines that
    /// a person reads, carry each fragment (C216: a close, each trial and
    /// a reopen, said as it is made).
    Logged(Vec<&'static str>),
    /// The daemon's log file as it stands ([`Door::log_text`]), read with
    /// no request, so nothing a request does can have said its lines:
    /// one line carries every fragment.
    InLog(Vec<&'static str>),
    /// A second lifetime while this one is live: a door opened beside
    /// this one on the same rails state and closures' file, facing no
    /// server, whose `DaemonStatus` `rails.halted` carries these words or
    /// is `None`, and whose `rails.closures` are `closed` as
    /// [`closed_of`] reads them; when halted or under a closure, a
    /// `fetch` submitted there stays waiting and its journal holds no
    /// send; then finished. With `other_lane`, the door beside is logged
    /// in and faces one token answer, the rotated grant: a `whoami`
    /// submitted there after the `fetch` lands, its refresh the one send
    /// its journal holds, on the token's lane, which no closure is over.
    SecondLifetime {
        halted: Option<String>,
        closed: Vec<&'static str>,
        other_lane: bool,
    },
}

/// What a row expects of one job the daemon lists.
struct Job {
    kind: &'static str,
    end: JobState,
    retries: u32,
    /// The first item of its success's payload ([`fetch_payload_marker`]).
    marker: Option<&'static str>,
    /// Words its failure's error carries.
    carries: Vec<String>,
    /// Words its failure's error does not carry.
    lacks: Vec<String>,
    /// C165: its failure's kind; every row that ends a job failed names
    /// one.
    fails: Option<FailureKind>,
}

impl Job {
    /// A `fetch` the row submitted, ending `end` with no retry.
    fn fetch(end: JobState) -> Job {
        Job {
            kind: "fetch",
            end,
            retries: 0,
            marker: None,
            carries: Vec::new(),
            lacks: Vec::new(),
            fails: None,
        }
    }

    fn kind(self, kind: &'static str) -> Job {
        Job { kind, ..self }
    }

    fn retries(self, retries: u32) -> Job {
        Job { retries, ..self }
    }

    fn marker(self, marker: &'static str) -> Job {
        Job {
            marker: Some(marker),
            ..self
        }
    }

    fn carries(mut self, words: &[&str]) -> Job {
        self.carries.extend(words.iter().map(|w| w.to_string()));
        self
    }

    fn lacks(mut self, words: &[&str]) -> Job {
        self.lacks.extend(words.iter().map(|w| w.to_string()));
        self
    }

    fn fails(self, kind: FailureKind) -> Job {
        Job {
            fails: Some(kind),
            ..self
        }
    }
}

/// A fragment that must be absent from each surface it names.
struct Forbid {
    fragment: String,
    from: &'static [Surface],
}

/// A surface a [`Forbid`] names.
#[derive(Debug)]
enum Surface {
    /// The journal file the daemon wrote, its whole text, header
    /// included ([`Door::journal_text`]).
    Journal,
    /// `Dashboard.errors`, read at the row's end.
    DashboardErrors,
    /// Every listed job's failure words.
    JobErrors,
    /// Every `rails.halted` the row read, of either lifetime.
    Halts,
    /// The ladder's lines among `Dashboard.errors` (C216: a closure made,
    /// closed again or ended), read at the row's end.
    ClosureNews,
}

fn forbid(fragment: &str, from: &'static [Surface]) -> Forbid {
    Forbid {
        fragment: fragment.into(),
        from,
    }
}

/// A client's submit of `kind` with empty params, as a frontend sends it.
fn submit(kind: &str) -> Request {
    submit_at(kind, 0)
}

/// [`submit`] at `priority`.
fn submit_at(kind: &str, priority: Priority) -> Request {
    Request::Submit {
        kind: kind.into(),
        params: json!({}),
        priority,
        submitted_by: "test".into(),
        account: None,
    }
}

/// A client's submit of `kind` with `params` as `account`.
fn submit_as(kind: &str, params: Value, account: &str) -> Request {
    Request::Submit {
        kind: kind.into(),
        params,
        priority: 0,
        submitted_by: "test".into(),
        account: Some(account.into()),
    }
}

/// One `fetch` submitted and awaited to `end`.
fn fetched(end: JobState) -> Vec<Step> {
    vec![
        Step::Send(vec![submit("fetch")]),
        Step::Await(vec![(0, end)]),
    ]
}

/// One `fetch` submitted and awaited failed, the daemon not halted, and
/// a second `fetch` submitted and awaited landed.
fn not_halted_then_after() -> Vec<Step> {
    vec![
        Step::Send(vec![submit("fetch")]),
        Step::Await(vec![(0, JobState::Failed)]),
        Step::DaemonStatus { halted: None },
        Step::Send(vec![submit("fetch")]),
        Step::Await(vec![(1, JobState::Done)]),
    ]
}

/// Each send as a row compares it: method, path, status, ok, counted,
/// `wait_ms`, the body's shape and whether it was a block (each `null`
/// where the journal names none: a 2xx, a send that never landed).
fn journal_projection(sends: &[Value]) -> Vec<Value> {
    sends
        .iter()
        .map(|l| {
            json!([
                l["method"],
                l["path"],
                l["status"],
                l["ok"],
                l["counted"],
                l["wait_ms"],
                l["shape"],
                l["block"]
            ])
        })
        .collect()
}

/// C129's three block shapes, each with the status and the shape the
/// journal names: Cloudflare's documented 1015 (its one marker past the
/// body's first 300 characters), a challenge carrying `cf-mitigated`, and
/// a 429 with no header and no marker at all (N49).
fn cloudflare_blocks() -> [(&'static str, ScriptedResponse, u16, &'static str); 3] {
    let markerless_429 = ScriptedResponse {
        method: "GET",
        path: "/fetch",
        status: "429 Too Many Requests",
        headers: String::new(),
        body: "Too many requests from this client".into(),
    };
    [
        (
            "1015",
            ScriptedResponse::cloudflare_1015_429(),
            429,
            "cloudflare",
        ),
        (
            "challenge",
            ScriptedResponse::cloudflare_403_challenge(),
            403,
            "unclassified",
        ),
        ("markerless 429", markerless_429, 429, "unclassified"),
    ]
}

/// Fragments of Cloudflare's pages that no failure, halt or mark keeps:
/// the page is Cloudflare's, no word of GGG's (C129).
const PAGE_FRAGMENTS: [&str; 6] = [
    "Ray ID",
    "<html",
    "<!DOCTYPE",
    "Just a moment",
    "rate limited",
    "Too many requests",
];

/// The headers a block's response carried, which no halt or mark keeps;
/// the journal keeps them as evidence on purpose (C129).
const BLOCK_HEADERS: [&str; 2] = ["challenge", "Retry-After"];

/// What C130's GET 302 echoes in its body and its `Location`'s query.
const C130_SENTINEL: &str = "c130-get-sentinel";

/// C130: a GET's 302 whose body and `Location` carry [`C130_SENTINEL`]
/// in the target's query.
fn c130_redirect() -> ScriptedResponse {
    let target = format!("https://www.pathofexile.com/login?code={C130_SENTINEL}");
    let mut redirect = ScriptedResponse::full(
        "GET",
        "302 Found",
        None,
        &format!(r#"<html><a href="{target}">Found</a></html>"#),
    );
    redirect
        .headers
        .push_str(&format!("Location: {target}\r\n"));
    redirect
}

/// C216 at the ladder, which keeps a closure's instants in whole seconds
/// of the wall: a closure made the spacing into a second, as a GET's
/// answer is the spacing after its probe (C222), stands to that second's
/// end before its length.
const ROUNDED: u64 = 1000 - SPACING_MS;

/// The opening HEAD every `/fetch` row's first job sends (C223), landed
/// at once.
fn opening_sent() -> Value {
    json!(["HEAD", "/fetch", 204, true, false, 0, null, null])
}

/// The rows, each written from the ruling it pins and the assertions of
/// the test it replaced, never from a run of the door.
fn wire_rows() -> Vec<Row> {
    use JobState::{Cancelled, Done, Failed, Waiting};
    // C216: the closure a 429 with `Retry-After: 0` makes, a minute.
    let hold = closure_ms(0);
    let mut rows = vec![
        // C216, a limited closure: one fetch; its probe; its GET answered
        // 429 with GGG's headers and `Retry-After: 0`, which closes its
        // lane for what it asked plus a minute; its GET again as the
        // trial at the closure's end, landing, which ends it.
        Row {
            name: "the 429's closure".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after the closure"]}"#),
            ],
            steps: fetched(Done),
            jobs: vec![Job::fetch(Done).retries(1).marker("after the closure")],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, hold + ROUNDED, null, null]),
            ],
            ..Row::default()
        },
        // C26: two 429s with GGG's headers re-queue the job, each retry
        // behind its lane's closure (C216), and the third answer lands it,
        // once. The first closes for a minute; its trial, answered a 429
        // again, closes it for twice as long (the longer of that and what
        // the second asked plus a minute); the next trial's 200 ends it.
        Row {
            name: "dispatcher_retries_429_429_success_exactly_three_times_and_completes_once"
                .into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(5), "{}"),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["done"]}"#),
            ],
            steps: fetched(Done),
            jobs: vec![Job::fetch(Done).retries(MAX_429_RETRIES).marker("done")],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    hold + ROUNDED,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, 2 * hold, null, null]),
            ],
            ..Row::default()
        },
        // C26: after `MAX_429_RETRIES` the third 429 fails the job with
        // the evidence; no fourth send, and the third's closure is not
        // slept out first: the clock moves the two closures the retries
        // waited, the second twice the first (C216).
        Row {
            name: "dispatcher_exhausts_on_third_429_without_a_fourth_send_or_final_sleep".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
            ],
            steps: fetched(Failed),
            jobs: vec![
                Job::fetch(Failed)
                    .fails(FailureKind::RateLimited)
                    .retries(MAX_429_RETRIES)
                    .carries(&["rate limited (429) 3 times; giving up"]),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    hold + ROUNDED,
                    "unclassified",
                    false
                ]),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    2 * hold,
                    "unclassified",
                    false
                ]),
            ],
            virtual_at_most: Some(Duration::from_millis(3 * hold + SPACING_MS + ROUNDED)),
            ..Row::default()
        },
        // C26: a re-queued job keeps its place; two queued together land
        // in submission order, each with its own answer. C216: the
        // re-queued job goes as the trial, and the other after its answer
        // ended the closure; the two share a lane, so the order shows no
        // more than that (a trial alone across lanes is the row "a block's
        // trial goes alone").
        Row {
            name: "dispatcher_requeue_preserves_fifo_job_identity".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["first"]}"#),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["second"]}"#),
            ],
            steps: vec![
                Step::Send(vec![submit("fetch"), submit("fetch")]),
                Step::Await(vec![(0, Done), (1, Done)]),
            ],
            jobs: vec![
                Job::fetch(Done).retries(1).marker("first"),
                Job::fetch(Done).marker("second"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, hold + ROUNDED, null, null]),
                json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
            ],
            ..Row::default()
        },
        // C216 for a route's opening HEAD (C223): a HEAD's 429 with GGG's
        // full headers and an acceptable `Retry-After` establishes the
        // route and closes its lane; the job ends with no retry (C26: a
        // HEAD's 429 re-queues nothing), and its GET waits the whole
        // closure, its trial.
        Row {
            name: "full_acceptable_head_429_establishes_under_its_closure_without_job_retry".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "429 Too Many Requests", Some(0), ""),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after-head"]}"#),
            ],
            steps: fetched(Done),
            jobs: vec![Job::fetch(Done).marker("after-head")],
            journal: vec![
                json!([
                    "HEAD",
                    "/fetch",
                    429,
                    false,
                    false,
                    0,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, hold, null, null]),
            ],
            ..Row::default()
        },
    ];
    // C223 with C216: a route's opening HEAD answered a 429 of GGG's own
    // closes its lane for what its `Retry-After` carried plus a minute,
    // however unusable its report or its `Retry-After`, and opens its
    // route: it re-queues nothing and spends no retry (C26), and the
    // job's GET waits out the closure as its trial.
    let full_missing = || ScriptedResponse::full("HEAD", "429 Too Many Requests", None, "");
    for (case, head, closure) in [
        ("Full, missing", full_missing(), closure_ms(0)),
        (
            "Full, over the cap",
            full_missing().with_raw_retry_after("901"),
            closure_ms(901),
        ),
        (
            "non-Full",
            ScriptedResponse::malformed_head_429(),
            closure_ms(0),
        ),
    ] {
        rows.push(Row {
            name: format!("c223_a_heads_429_closes_its_lane_and_its_get_goes_after: {case}"),
            script: vec![
                head,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            // The closure is read while the GET waits on it: its news is
            // in the daemon log as the HEAD's answer lands, before any
            // request reads it, and in the dashboard's errors, before the
            // GET can start.
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Settle,
                Step::InLog(vec!["CLOSED at", "fetch closed for"]),
                Step::Closed(vec!["limited fetch"]),
                Step::Logged(vec!["CLOSED at", "fetch closed for"]),
                Step::Await(vec![(0, Done)]),
            ],
            jobs: vec![Job::fetch(Done).marker("after")],
            journal: vec![
                json!([
                    "HEAD",
                    "/fetch",
                    429,
                    false,
                    false,
                    0,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, closure, null, null]),
            ],
            ..Row::default()
        });
    }
    // C216 over a header GGG sends twice: the daemon reads the first of
    // its fields, and its journal keeps what it read, so the pacing
    // oracle that reads the journal hears the answer as the ladder did.
    // A 429 asking `Retry-After: 0` and then 120, or reporting no
    // restriction and then one of 300 s, closes for a minute, the first
    // field's: its trial goes at the minute, never at the second's three
    // or six.
    for (name, second) in [
        (
            "two Retry-After fields: the first is read",
            "Retry-After: 120\r\n",
        ),
        (
            "two state fields of one rule: the first is read",
            "X-Rate-Limit-Account-State: 1:1:300\r\n",
        ),
    ] {
        let mut twice = ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}");
        twice.headers.push_str(second);
        rows.push(Row {
            name: name.into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                twice,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after the closure"]}"#),
            ],
            steps: fetched(Done),
            jobs: vec![Job::fetch(Done).retries(1).marker("after the closure")],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, hold + ROUNDED, null, null]),
            ],
            ..Row::default()
        });
    }
    // C216: a landed GET 429 of GGG's own closes its lane for what its
    // `Retry-After` carried plus a minute, at most an hour, whatever the
    // header carried. Such a 429 is not retried (C26), so a second job's
    // send, the trial, shows the closure: a minute after a missing,
    // garbled or negative value, an hour after one past the cap.
    let missing = || ScriptedResponse::full("GET", "429 Too Many Requests", None, "{}");
    for (case, rejected, held) in [
        ("missing", missing(), hold),
        ("garbled", missing().with_raw_retry_after("soon"), hold),
        ("negative", missing().with_raw_retry_after("-1"), hold),
        (
            "over the cap",
            missing().with_raw_retry_after("5000"),
            closure_ms(5000),
        ),
    ] {
        rows.push(Row {
            name: format!("a_get_429_without_a_usable_retry_after_closes_its_lane: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                rejected,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Failed)]),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(1, Done)]),
            ],
            jobs: vec![
                Job::fetch(Failed).fails(FailureKind::RateLimited),
                Job::fetch(Done).marker("after"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    false
                ]),
                json!(["GET", "/fetch", 200, true, true, held + ROUNDED, null, null]),
            ],
            ..Row::default()
        });
    }
    // Invariant 3 and C216: a response Cloudflare gave in GGG's place
    // fails its job for good (no re-queue, whatever its `Retry-After`), in
    // the words of the closure its answer made over every route, which is
    // no halt; it admits no further send on any route (a second account's
    // job, whose session would need a refresh first and whose route
    // needs no probe, submitted only after the block landed, since a
    // send on another lane could start beside it, stays waiting with
    // nothing on the wire for it,
    // and nothing is made for it); and the closure is on file, so a later
    // daemon reads it and sends nothing either. No fragment of the page
    // reaches the job's failure or the log, and no header the response
    // carried reaches the log (the journal keeps the headers as evidence
    // on purpose). The closure's file on disk is the component case
    // `a_cloudflare_blocks_closure_on_disk_keeps_no_page_or_header`. The
    // three shapes: Cloudflare's documented 1015 (its one marker past the
    // body's first 300 characters), a challenge carrying `cf-mitigated`,
    // and a 429 with no header and no marker at all (N49). Once the
    // sibling is cancelled, a further fetch waits out the closure (the
    // 1015's `Retry-After` of 30 s and a minute) and goes as its trial,
    // the blocked job never sent again.
    for (case, block, status, shape) in cloudflare_blocks() {
        let mut forbids: Vec<Forbid> = PAGE_FRAGMENTS
            .into_iter()
            .filter(|fragment| block.body.contains(fragment))
            .map(|fragment| {
                forbid(
                    fragment,
                    &[Surface::JobErrors, Surface::DashboardErrors, Surface::Halts],
                )
            })
            .collect();
        forbids.extend(
            BLOCK_HEADERS.map(|header| forbid(header, &[Surface::Halts, Surface::ClosureNews])),
        );
        let mut row = Row {
            name: format!("a_cloudflare_block_admits_nothing_and_survives_a_restart: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                block,
            ],
            logged_in: true,
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Failed)]),
                Step::Send(vec![submit_as("profile", json!({}), TEST_ID)]),
                Step::Await(vec![(1, Waiting)]),
                Step::DaemonStatus { halted: None },
                Step::Closed(vec!["block"]),
                Step::SecondLifetime {
                    halted: None,
                    closed: vec!["block"],
                    other_lane: false,
                },
            ],
            jobs: vec![
                Job::fetch(Failed)
                    .fails(FailureKind::Blocked)
                    .carries(&["Cloudflare answered in GGG's place", "every route closed"])
                    .lacks(&["acq daemon"]),
                Job::fetch(Waiting).kind("profile"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, true
                ]),
            ],
            forbids,
            ..Row::default()
        };
        if case == "1015" {
            row.steps.extend([
                Step::Cancel(1),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(2, Done)]),
                Step::Closed(vec![]),
            ]);
            row.script.push(ScriptedResponse::full(
                "GET",
                "200 OK",
                None,
                r#"{"items":["after the block"]}"#,
            ));
            row.jobs[1] = Job::fetch(Cancelled).kind("profile");
            row.jobs.push(Job::fetch(Done).marker("after the block"));
            row.journal.push(json!([
                "GET",
                "/fetch",
                200,
                true,
                true,
                closure_ms(30) + ROUNDED,
                null,
                null
            ]));
        }
        rows.push(row);
    }
    // C129 and C190: a 5xx Cloudflare gave for an origin it could not
    // reach, by its status alone (the 522 with its page and with no body
    // at all, a 530) or by carrying Cloudflare's page with no GGG policy
    // header (a 503), fails its job at once as GGG not answering, never
    // retried (C26), and with none of the page. It is no halt and no
    // block: one failed answer of a lane's run, it closes nothing, nothing
    // is on file for a second lifetime, and the next job's GET goes out.
    let cloudflare_503 = ScriptedResponse {
        status: "503 Service Unavailable",
        ..ScriptedResponse::cloudflare_522()
    };
    let empty_522 = ScriptedResponse {
        body: String::new(),
        ..ScriptedResponse::cloudflare_522()
    };
    let empty_530 = ScriptedResponse {
        status: "530 Origin Unreachable",
        body: String::new(),
        ..ScriptedResponse::cloudflare_522()
    };
    for (case, unreachable, status, shape) in [
        ("522", ScriptedResponse::cloudflare_522(), 522, "cloudflare"),
        (
            "503 with Cloudflare's page",
            cloudflare_503,
            503,
            "cloudflare",
        ),
        ("522 with no body", empty_522, 522, "unclassified"),
        ("530 with no body", empty_530, 530, "unclassified"),
    ] {
        rows.push(Row {
            name: format!("a_cloudflare_5xx_fails_its_job_and_halts_nothing: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                unreachable,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            steps: not_halted_then_after()
                .into_iter()
                .chain([
                    Step::Closed(vec![]),
                    Step::SecondLifetime {
                        halted: None,
                        closed: vec![],
                        other_lane: false,
                    },
                ])
                .collect(),
            jobs: vec![
                Job::fetch(Failed)
                    .fails(FailureKind::Upstream)
                    .carries(&["Cloudflare could not reach GGG", "NOT retrying"])
                    .lacks(&["acq daemon", "this daemon lifetime"]),
                Job::fetch(Done).marker("after"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, false
                ]),
                json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
            ],
            forbids: vec![
                forbid("Ray ID", &[Surface::JobErrors, Surface::DashboardErrors]),
                forbid("DOCTYPE", &[Surface::JobErrors]),
            ],
            ..Row::default()
        });
    }
    // C129's 5xx without Cloudflare's shape halts nothing: GGG's origin
    // 503 (N35's openresty page, no marker, no rate header) and a 5xx whose
    // body holds a marker beside GGG's policy header (GGG's JSON echoing a
    // name the user chose; a page Cloudflare serves in GGG's place cannot
    // carry GGG's headers) each fail their job, never retried, and the
    // next job's GET goes out.
    for (case, unshaped, status, shape, fails) in [
        (
            "origin 503",
            ScriptedResponse::origin_503(),
            503,
            "origin",
            FailureKind::NotRetried,
        ),
        (
            "GGG's 500 echoing CloudflareFan",
            ScriptedResponse::full(
                "GET",
                "500 Internal Server Error",
                None,
                r#"{"error":{"code":0,"message":"Internal error for CloudflareFan, Ray ID: 8a1"}}"#,
            ),
            500,
            "cloudflare",
            FailureKind::Upstream,
        ),
    ] {
        rows.push(Row {
            name: format!("a_5xx_without_cloudflares_shape_halts_nothing: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                unshaped,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            steps: not_halted_then_after(),
            jobs: vec![
                Job::fetch(Failed)
                    .fails(fails)
                    .lacks(&["Cloudflare could not"]),
                Job::fetch(Done).marker("after"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, false
                ]),
                json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
            ],
            ..Row::default()
        });
    }
    // C129's false positives: GGG's own 4xx is no block. A JSON 404 with
    // GGG's headers (its message saying "array id", which holds "ray id"
    // inside a word), a 403 that names its own auth error in
    // `WWW-Authenticate` and carries no `cf-mitigated` (its body mentioning
    // Cloudflare), and GGG's JSON echoing a name the user chose that holds
    // a page marker ("CloudflareFan", a league "Error 1015 SSF") beside
    // GGG's policy header, each fail their job and leave the daemon
    // sending: the next job's GET goes out.
    let auth_error = {
        let mut response = ScriptedResponse::full(
            "GET",
            "403 Forbidden",
            None,
            r#"{"error":"insufficient_scope","error_description":"see the Cloudflare-fronted docs"}"#,
        );
        response.headers.push_str(
            "WWW-Authenticate: Bearer realm=\"pathofexile:production\", error=\"insufficient_scope\"\r\n",
        );
        response
    };
    for (case, rejected, status, shape, fails) in [
        (
            "GGG's 404",
            ScriptedResponse::full(
                "GET",
                "404 Not Found",
                None,
                r#"{"error":{"code":1,"message":"Resource not found: unknown array id"}}"#,
            ),
            404,
            "unclassified",
            FailureKind::NotFound,
        ),
        // never retried (invariant 3), whatever its body says, and no
        // block: it sets no mark
        (
            "an auth error",
            auth_error,
            403,
            "cloudflare",
            FailureKind::NotRetried,
        ),
        (
            "GGG's 404 echoing CloudflareFan",
            ScriptedResponse::full(
                "GET",
                "404 Not Found",
                None,
                r#"{"error":{"code":1,"message":"Character not found: CloudflareFan"}}"#,
            ),
            404,
            "cloudflare",
            FailureKind::NotFound,
        ),
        (
            "GGG's 400 echoing a league",
            ScriptedResponse::full(
                "GET",
                "400 Bad Request",
                None,
                r#"{"error":{"code":2,"message":"Invalid league: Error 1015 SSF"}}"#,
            ),
            400,
            "cloudflare",
            FailureKind::Upstream,
        ),
    ] {
        rows.push(Row {
            name: format!("ggg_4xx_answers_are_not_cloudflare_blocks: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                rejected,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            steps: not_halted_then_after(),
            jobs: vec![
                Job::fetch(Failed)
                    .fails(fails)
                    .lacks(&["Cloudflare answered"]),
                Job::fetch(Done).marker("after"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, false
                ]),
                json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
            ],
            ..Row::default()
        });
    }
    // C130: a GET's 302 fails its job with the status and the redirect's
    // target shown only redacted. The body, which echoes the target with
    // its query, is not kept: the sentinel reaches neither the job's
    // failure, the journal nor the daemon's recent errors. The daemon log
    // is the component case `a_get_3xx_keeps_its_target_out_of_the_daemon_log`.
    rows.push(Row {
        name: "a_get_3xx_fails_its_job_with_the_target_redacted_and_no_body".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            c130_redirect(),
        ],
        steps: fetched(Failed),
        jobs: vec![
            Job::fetch(Failed)
                .fails(FailureKind::Upstream)
                .carries(&["302 Found", "https://www.pathofexile.com/login?…"]),
        ],
        journal: vec![
            opening_sent(),
            json!([
                "GET",
                "/fetch",
                302,
                false,
                true,
                SPACING_MS,
                "unclassified",
                false
            ]),
        ],
        forbids: vec![forbid(
            C130_SENTINEL,
            &[
                Surface::Journal,
                Surface::DashboardErrors,
                Surface::JobErrors,
            ],
        )],
        ..Row::default()
    });
    // C219: a 503 with no rate headers (N35's origin
    // page) fails its job, never retried (C26), and stays counted: the
    // next job's send finds its window full and waits the 10 s period and
    // the margin, measured from the 503's end.
    let policy = "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 1:10:60\r\nX-Rate-Limit-Account-State: 0:10:0\r\n";
    rows.push(Row {
        name: "headerless_503_fails_its_job_and_paces_the_next_send".into(),
        script: vec![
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
                status: "503 Service Unavailable",
                headers: String::new(),
                body: "<html><center>openresty</center></html>".into(),
            },
            ScriptedResponse {
                method: "GET",
                path: "/fetch",
                status: "200 OK",
                headers: policy.replace("0:10:0", "1:10:0"),
                body: r#"{"items":["done"]}"#.into(),
            },
        ],
        steps: vec![
            Step::Send(vec![submit("fetch"), submit("fetch")]),
            Step::Await(vec![(0, Failed), (1, Done)]),
        ],
        jobs: vec![
            Job::fetch(Failed)
                .fails(FailureKind::NotRetried)
                .carries(&["origin error page"]),
            Job::fetch(Done).marker("done"),
        ],
        journal: vec![
            opening_sent(),
            json!([
                "GET", "/fetch", 503, false, true, SPACING_MS, "origin", false
            ]),
            json!(["GET", "/fetch", 200, true, true, 10_100, null, null]),
        ],
        ..Row::default()
    });
    // C161: a send's deadline is the choke point's, on the door's clock,
    // one instant REQUEST_TIMEOUT from the send's dispatch, over its answer
    // and its body; the hook moves the clock to it, so its expiry is a row.
    // C219 for the first: a GET silent before its headers is cut at its
    // dispatch plus 60 s and fails its job in the deadline's words, a send
    // lost in transport, with no status; it stays counted on the probe's
    // established policy (`1:10:60`), so the next job, picked at the cut
    // (one job per route at a time), finds the window full from the cut,
    // its end, and waits the 10 s period and the margin, as the headerless
    // 503's next does from the 503's end.
    rows.push(Row {
        name: "a_send_silent_before_its_headers_is_cut_at_its_deadline_and_paced_as_lost".into(),
        script: vec![
            ScriptedResponse {
                method: "HEAD",
                path: "/fetch",
                status: "204 No Content",
                headers: policy.into(),
                body: String::new(),
            },
            ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["never"]}"#),
            ScriptedResponse {
                method: "GET",
                path: "/fetch",
                status: "200 OK",
                headers: policy.replace("0:10:0", "1:10:0"),
                body: r#"{"items":["done"]}"#.into(),
            },
        ],
        quiet: vec![(1, Quiet::Silent)],
        steps: vec![
            Step::Send(vec![submit("fetch"), submit("fetch")]),
            Step::Await(vec![(0, Failed), (1, Done)]),
        ],
        jobs: vec![
            Job::fetch(Failed).fails(FailureKind::Upstream).carries(&[
                "GET http://",
                "/fetch failed: ",
                &send_expired(),
            ]),
            Job::fetch(Done).marker("done"),
        ],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", null, false, true, SPACING_MS, null, null]),
            json!(["GET", "/fetch", 200, true, true, 10_100, null, null]),
        ],
        virtual_at_most: Some(REQUEST_TIMEOUT + Duration::from_millis(10_100 + SPACING_MS)),
        ..Row::default()
    });
    // C161: one instant for the whole exchange, no fresh budget for the
    // body. The GET's head comes 20 s after its dispatch on the door's
    // clock (the transport holds nothing while it waits, so the hook moves
    // to it), then its body never completes: the send is cut at its
    // dispatch plus 60 s, not 80, keeps its status, and fails its job in
    // the body's words. The bound refuses a cut at 80 s.
    rows.push(Row {
        name: "a_body_silent_after_a_late_head_is_cut_at_the_sends_one_deadline".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["never"]}"#),
        ],
        quiet: vec![(1, Quiet::Delayed(Duration::from_secs(20)))],
        steps: fetched(Failed),
        jobs: vec![Job::fetch(Failed).fails(FailureKind::Upstream).carries(&[
            "GET http://",
            "/fetch failed: ",
            &body_expired(),
        ])],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 200, false, true, SPACING_MS, null, null]),
        ],
        virtual_at_most: Some(REQUEST_TIMEOUT + crate::ratelimit::SPACING),
        ..Row::default()
    });
    // C26: a 403 or a 503 is never retried and never waited on (invariant
    // 3). The third case is GGG's origin 503 (N35), an origin page, named
    // as such and still never retried.
    const ORIGIN_503: &str = "<html><head><title>503 Service Temporarily Unavailable</title></head><body><center><h1>503 Service Temporarily Unavailable</h1></center><hr><center>openresty</center></body></html>";
    for (case, status_line, status, body, shape, words) in [
        (
            "403",
            "403 Forbidden",
            403,
            "{}",
            "unclassified",
            "unclassified body, possibly a Cloudflare block",
        ),
        (
            "503",
            "503 Service Unavailable",
            503,
            "{}",
            "unclassified",
            "unclassified body, possibly a Cloudflare block",
        ),
        (
            "an origin 503 (N35)",
            "503 Service Unavailable",
            503,
            ORIGIN_503,
            "origin",
            "origin error page, not Cloudflare-shaped",
        ),
    ] {
        rows.push(Row {
            name: format!("dispatcher_never_retries_403_or_503: {case}"),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                ScriptedResponse::full("GET", status_line, None, body),
            ],
            steps: fetched(Failed),
            jobs: vec![
                Job::fetch(Failed)
                    .fails(FailureKind::NotRetried)
                    .carries(&["NOT retrying", words]),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET", "/fetch", status, false, true, SPACING_MS, shape, false
                ]),
            ],
            ..Row::default()
        });
    }
    // C5 (the job queue is a priority queue; retired, its reason is this
    // comment): waiting jobs are ordered by priority, higher first, so a
    // reorder is a field write, never a data-structure migration. A client
    // submits at the level it names and `set-priority` moves a waiting
    // job's; the daemon's own login takes the level one below the top.
    // Here: on one scheduling key the higher priority goes out first,
    // whatever the order of submission: two jobs queued together, the later
    // at the higher priority, which holds the server's first answer.
    let policy = "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
    let answer = |marker: &str| ScriptedResponse {
        method: "GET",
        path: "/fetch",
        status: "200 OK",
        headers: policy.into(),
        body: format!(r#"{{"items":["{marker}"]}}"#),
    };
    rows.push(Row {
        name: "the_higher_priority_job_on_a_scheduling_key_reaches_the_wire_first".into(),
        script: vec![
            ScriptedResponse {
                method: "HEAD",
                path: "/fetch",
                status: "204 No Content",
                headers: policy.into(),
                body: String::new(),
            },
            answer("first"),
            answer("second"),
        ],
        steps: vec![
            Step::Send(vec![submit_at("fetch", 1), submit_at("fetch", 9)]),
            Step::Await(vec![(1, Done), (0, Done)]),
        ],
        jobs: vec![
            Job::fetch(Done).marker("second"),
            Job::fetch(Done).marker("first"),
        ],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
            json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
        ],
        ..Row::default()
    });
    // C223 (a route's opening): a HEAD answered by anything but a block or
    // a 401 opens its route, and its job's GET goes after it, held by
    // what the HEAD's report says (C219, a report whatever its status).
    // A full report of a full window holds the GET till the window frees;
    // a HEAD that taught nothing, a 204 with a policy's name alone (N20)
    // or a 403 with no GGG header, lets it go the spacing behind. The
    // narrow HEAD rule (C129, the owner's choice): a HEAD 403 with no
    // `cf-mitigated` is no block, even with no GGG header (`/profile`'s
    // HEAD is answered so, N38), and a HEAD 503 with no page of
    // Cloudflare's the same. Nothing is halted.
    let full_window = "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 2:10:60\r\nX-Rate-Limit-Account-State: 2:10:0\r\n";
    let partial = "X-Rate-Limit-Policy: dispatcher-test-policy\r\n";
    let unclassified = json!("unclassified");
    for (case, status, code, headers, head_line, wait) in [
        (
            "a full report",
            "204 No Content",
            204,
            full_window,
            [json!(true), Value::Null, Value::Null],
            10_100,
        ),
        (
            "partial headers",
            "204 No Content",
            204,
            partial,
            [json!(false), Value::Null, Value::Null],
            SPACING_MS,
        ),
        (
            "a 403",
            "403 Forbidden",
            403,
            "",
            [json!(false), unclassified.clone(), json!(false)],
            SPACING_MS,
        ),
        (
            "a 503 with a full report",
            "503 Service Unavailable",
            503,
            full_window,
            [json!(false), unclassified.clone(), json!(false)],
            10_100,
        ),
    ] {
        let [ok, shape, block] = head_line;
        rows.push(Row {
            name: format!("c223_a_heads_answer_opens_its_route: {case}"),
            script: vec![
                ScriptedResponse {
                    method: "HEAD",
                    path: "/fetch",
                    status,
                    headers: headers.into(),
                    body: String::new(),
                },
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["opened"]}"#),
            ],
            steps: fetched(Done)
                .into_iter()
                .chain([Step::DaemonStatus { halted: None }])
                .collect(),
            jobs: vec![Job::fetch(Done).marker("opened")],
            journal: vec![
                json!(["HEAD", "/fetch", code, ok, false, 0, shape, block]),
                json!(["GET", "/fetch", 200, true, true, wait, null, null]),
            ],
            ..Row::default()
        });
    }
    // The wire twins of `responses.rs`, the classification's component
    // table: three of its judgements
    // staged at the boundary, each GET carrying GGG's headers. A twin
    // carries its cause's words, never the server's port.
    let ggg = ScriptedResponse::full("GET", "200 OK", None, "").headers;
    // A 200 whose body is cut short of its `Content-Length` is a transport
    // failure, in the transport's words, never bad JSON: the body is read
    // before anything classifies it
    // (`body_read_transport_failure_is_not_recast_as_bad_json`). The send
    // is journaled not ok, with its status. The words are the test
    // transport's (C161: no scenario's exchange is real I/O); reqwest's
    // own words for a cut body are held where reqwest runs, by the spec's
    // real-wiring `truncated_429_and_500_keep_status_and_record_transfer_evidence`.
    rows.push(Row {
        name: "a_200_cut_short_is_a_transport_failure_not_bad_json".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::raw(&format!(
                "HTTP/1.1 200 OK\r\n{ggg}Content-Type: application/json\r\nContent-Length: 64\r\n\r\n{{\"items\":[\"cut"
            )),
        ],
        steps: fetched(Failed),
        jobs: vec![
            Job::fetch(Failed).fails(FailureKind::Upstream)
                .carries(&["GET http://", "/fetch failed: ", crate::transport::SHORT_BODY])
                .lacks(&["bad JSON"]),
        ],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 200, false, true, SPACING_MS, null, null]),
        ],
        ..Row::default()
    });
    // A 500 whose body is cut short keeps its status first and names the
    // body's failure beside it
    // (`http_status_keeps_precedence_over_error_body_transport_failure`).
    rows.push(Row {
        name: "a_500_cut_short_keeps_its_status_and_names_the_body_read_failure".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::raw(&format!(
                "HTTP/1.1 500 Internal Server Error\r\n{ggg}Content-Type: application/json\r\nContent-Length: 64\r\n\r\n{{\"error\""
            )),
        ],
        steps: fetched(Failed),
        jobs: vec![
            Job::fetch(Failed).fails(FailureKind::Upstream).carries(&[
                "returned 500",
                &format!(
                    "a body read transport failure: {}",
                    crate::transport::SHORT_BODY
                ),
            ]),
        ],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 500, false, true, SPACING_MS, "unclassified", false]),
        ],
        ..Row::default()
    });
    // A 200 whose body is not JSON, with GGG's headers so the rate-limit
    // protocol arm does not fire first, is bad JSON
    // (`malformed_success_body_remains_a_json_failure`); the send landed.
    rows.push(Row {
        name: "a_200_whose_body_is_not_json_is_bad_json".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse::full("GET", "200 OK", None, "not json"),
        ],
        steps: fetched(Failed),
        jobs: vec![
            Job::fetch(Failed)
                .fails(FailureKind::Upstream)
                .carries(&["bad JSON"]),
        ],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
        ],
        ..Row::default()
    });
    // C220 (a body stands): a 200 whose rate-limit headers are malformed
    // delivers its body to its job, which is done, while its journal line
    // names the failure, not ok.
    rows.push(Row {
        name: "c220_a_200_with_malformed_rate_headers_delivers_its_body".into(),
        script: vec![
            ScriptedResponse::full("HEAD", "204 No Content", None, ""),
            ScriptedResponse {
                method: "GET",
                path: "/fetch",
                status: "200 OK",
                headers: "X-Rate-Limit-Policy: dispatcher-test-policy\r\n".into(),
                body: r#"{"items":["kept"]}"#.into(),
            },
        ],
        steps: fetched(Done),
        jobs: vec![Job::fetch(Done).marker("kept")],
        journal: vec![
            opening_sent(),
            json!(["GET", "/fetch", 200, false, true, SPACING_MS, null, null]),
        ],
        ..Row::default()
    });

    // C190 and C216: a run of five failed answers on a lane closes it,
    // and its trial reopens it. GGG's 400 (N60's shape: its policy headers,
    // error code 2), on the mock's `fetch` route, the lane's one route.
    let invalid = || {
        ScriptedResponse::full(
            "GET",
            "400 Bad Request",
            None,
            r#"{"error":{"code":2,"message":"Invalid query"}}"#,
        )
    };
    let landed = || ScriptedResponse::full("GET", "200 OK", None, r#"{"items":[]}"#);
    let sent = |status: u16, wait_ms: u64| match status {
        200 => json!(["GET", "/fetch", 200, true, true, wait_ms, null, null]),
        _ => json!([
            "GET",
            "/fetch",
            status,
            false,
            true,
            wait_ms,
            "unclassified",
            false
        ]),
    };
    let fetches = |n: usize| Step::Send((0..n).map(|_| submit("fetch")).collect());
    let each = |range: std::ops::Range<usize>, state: JobState| {
        Step::Await(range.map(|submit| (submit, state)).collect())
    };
    let failed = || Job::fetch(Failed).fails(FailureKind::Upstream);
    let closing = |words: &[&str]| {
        failed()
            .carries(words)
            .carries(&["list the league again", "may be older than GGG's state"])
    };
    // The fifth invalid answer in a row closes the route, and the sixth
    // job waits unsent. The journal is the assertion invariant 3's
    // neighbour asks for: each job that drew an invalid answer was sent
    // once, and nothing is sent between the fifth and the trial.
    let five = || {
        let mut five = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
        five.extend((0..5).map(|_| invalid()));
        five
    };
    let five_sent: Vec<Value> = std::iter::once(opening_sent())
        .chain((0..5).map(|_| sent(400, SPACING_MS)))
        .collect();
    let five_failed = || {
        let mut jobs: Vec<Job> = (0..4).map(|_| failed()).collect();
        jobs.push(closing(&[
            "GGG error code 2",
            "fetch closed for 60 s after 5 sends in a row failed (answered as failed, or not at all)",
            "one send goes as the trial",
        ]));
        jobs
    };
    rows.push(Row {
        name:
            "c190: the fifth invalid answer in a row closes the route; the sixth job waits unsent"
                .into(),
        script: five(),
        steps: vec![
            fetches(6),
            each(0..5, Failed),
            Step::Await(vec![(5, Waiting)]),
            Step::Closed(vec!["run fetch"]),
            Step::DaemonStatus { halted: None },
        ],
        jobs: [five_failed(), vec![Job::fetch(Waiting)]]
            .into_iter()
            .flatten()
            .collect(),
        journal: five_sent.clone(),
        ..Row::default()
    });
    // After the cooldown one job goes as the trial; answered 200, the
    // route is open and the queue drains.
    rows.push(Row {
        name: "c190: a trial answered 2xx reopens the route and the queue drains".into(),
        script: [five(), vec![landed(), landed()]].into_iter().flatten().collect(),
        steps: vec![
            fetches(7),
            each(0..5, Failed),
            Step::Await(vec![(5, Done), (6, Done)]),
            Step::Closed(vec![]),
            Step::Logged(vec![
                "CLOSED at 2000-01-01T00:00:01.000Z: fetch closed for 60 s after 5 sends in a row failed (answered as failed, or not at all)",
                "REOPENED at 2000-01-01T00:01:01.000Z: fetch, its trial answered 200; list the league again",
            ]),
        ],
        jobs: [
            five_failed(),
            vec![Job::fetch(Done), Job::fetch(Done)],
        ]
        .into_iter().flatten().collect(),
        journal: [five_sent.clone(), vec![sent(200, 60_000), sent(200, SPACING_MS)]].into_iter().flatten().collect(),
        ..Row::default()
    });
    // Answered with a failed answer, the trial closes the lane for twice
    // as long.
    rows.push(Row {
        name: "c190: a trial answered invalid closes the route for twice as long".into(),
        script: [five(), vec![invalid(), landed()]]
            .into_iter()
            .flatten()
            .collect(),
        steps: vec![fetches(7), each(0..6, Failed), Step::Await(vec![(6, Done)])],
        jobs: [
            five_failed(),
            vec![
                closing(&["fetch closed for 120 s after 5 sends in a row failed (answered as failed, or not at all)"]),
                Job::fetch(Done),
            ],
        ]
        .into_iter()
        .flatten()
        .collect(),
        journal: [
            five_sent.clone(),
            vec![sent(400, 60_000), sent(200, 120_000)],
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..Row::default()
    });
    // A 2xx between failed answers ends the run: four, a 200, four more
    // close nothing.
    let mut broken = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
    broken.extend((0..4).map(|_| invalid()));
    broken.push(landed());
    broken.extend((0..4).map(|_| invalid()));
    rows.push(Row {
        name: "c190: a 2xx between invalid answers ends the run".into(),
        script: broken,
        steps: vec![
            fetches(9),
            each(0..4, Failed),
            Step::Await(vec![(4, Done)]),
            each(5..9, Failed),
            Step::Closed(vec![]),
        ],
        jobs: [
            (0..4).map(|_| failed()).collect::<Vec<_>>(),
            vec![Job::fetch(Done)],
            (0..4).map(|_| failed().lacks(&["closed for"])).collect(),
        ]
        .into_iter()
        .flatten()
        .collect(),
        journal: std::iter::once(opening_sent())
            .chain((0..4).map(|_| sent(400, SPACING_MS)))
            .chain(std::iter::once(sent(200, SPACING_MS)))
            .chain((0..4).map(|_| sent(400, SPACING_MS)))
            .collect(),
        ..Row::default()
    });
    // GGG's own answers that are not failed ones end a run: a 401
    // between four failed answers and a fifth closes nothing. GGG's own
    // 403 and 404 are failed answers, and the fifth closes the lane.
    {
        let mut script = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
        script.extend((0..4).map(|_| invalid()));
        script.push(ScriptedResponse::full(
            "GET",
            "401 Unauthorized",
            None,
            "{}",
        ));
        script.push(invalid());
        let mut journal = vec![opening_sent()];
        journal.extend((0..4).map(|_| sent(400, SPACING_MS)));
        journal.push(sent(401, SPACING_MS));
        journal.push(sent(400, SPACING_MS));
        rows.push(Row {
            name: "c190: GGG's 401 ends a run".into(),
            script,
            steps: vec![fetches(6), each(0..6, Failed), Step::Closed(vec![])],
            jobs: [(0..6)
                .map(|_| failed().lacks(&["closed for"]))
                .collect::<Vec<_>>()]
            .into_iter()
            .flatten()
            .collect(),
            journal,
            ..Row::default()
        });
    }
    for (case, fifth, code, kind) in [
        ("403", "403 Forbidden", 403, FailureKind::NotRetried),
        ("404", "404 Not Found", 404, FailureKind::NotFound),
    ] {
        let mut script = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
        script.extend((0..4).map(|_| invalid()));
        script.push(ScriptedResponse::full("GET", fifth, None, "{}"));
        let mut journal = vec![opening_sent()];
        journal.extend((0..4).map(|_| sent(400, SPACING_MS)));
        journal.push(sent(code, SPACING_MS));
        rows.push(Row {
            name: format!("c190: a {case} of GGG's own counts toward a run"),
            script,
            steps: vec![
                fetches(5),
                each(0..5, Failed),
                Step::Closed(vec!["run fetch"]),
            ],
            jobs: [
                (0..4).map(|_| failed()).collect::<Vec<_>>(),
                vec![
                    Job::fetch(Failed)
                        .fails(kind)
                        .carries(&["fetch closed for 60 s after 5 sends in a row failed (answered as failed, or not at all)"]),
                ],
            ]
            .into_iter()
            .flatten()
            .collect(),
            journal,
            ..Row::default()
        });
    }
    // GGG's 429 is its own answer and no failed one: it ends the run, and
    // closes its lane (C216). Its job is re-queued (C26) behind that
    // closure and goes as the trial; answered 400, a failed answer, the
    // closure stands again as long, and the run is one.
    {
        let mut script = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
        script.extend((0..4).map(|_| invalid()));
        script.push(ScriptedResponse::full(
            "GET",
            "429 Too Many Requests",
            Some(0),
            "{}",
        ));
        script.push(invalid());
        let mut journal = vec![opening_sent()];
        journal.extend((0..4).map(|_| sent(400, SPACING_MS)));
        journal.push(json!([
            "GET",
            "/fetch",
            429,
            false,
            true,
            SPACING_MS,
            "unclassified",
            false
        ]));
        journal.push(sent(400, hold));
        rows.push(Row {
            name: "c216: GGG's 429 ends a run and closes its lane; a trial answered otherwise closes it again as long".into(),
            script,
            steps: vec![
                fetches(5),
                each(0..5, Failed),
                Step::Closed(vec!["limited fetch"]),
            ],
            jobs: [
                (0..4).map(|_| failed()).collect::<Vec<_>>(),
                vec![
                    failed()
                        .retries(1)
                        .carries(&["fetch closed for 60 s after GGG limited it"])
                        .lacks(&["sends in a row failed"]),
                ],
            ]
            .into_iter()
            .flatten()
            .collect(),
            journal,
            ..Row::default()
        });
    }
    // Cloudflare's block is no answer of GGG's: it neither joins a run nor
    // ends it, and closes every route.
    {
        let (_, block, status, shape) = cloudflare_blocks().into_iter().next().unwrap();
        let mut script = vec![ScriptedResponse::full("HEAD", "204 No Content", None, "")];
        script.extend((0..4).map(|_| invalid()));
        script.push(block);
        let mut journal = vec![opening_sent()];
        journal.extend((0..4).map(|_| sent(400, SPACING_MS)));
        journal.push(json!([
            "GET", "/fetch", status, false, true, SPACING_MS, shape, true
        ]));
        rows.push(Row {
            name: "c190: a block is no failed answer and closes every route".into(),
            script,
            steps: vec![
                fetches(5),
                each(0..5, Failed),
                Step::Closed(vec!["block"]),
                Step::DaemonStatus { halted: None },
            ],
            jobs: [
                (0..4).map(|_| failed()).collect::<Vec<_>>(),
                vec![
                    Job::fetch(Failed)
                        .fails(FailureKind::Blocked)
                        .lacks(&["sends in a row failed"]),
                ],
            ]
            .into_iter()
            .flatten()
            .collect(),
            journal,
            ..Row::default()
        });
    }
    // The closure outlives the daemon: a second lifetime reads it, and a
    // job given to it there waits, unsent.
    rows.push(Row {
        name: "c190: a closed route is closed in the next lifetime".into(),
        script: five(),
        steps: vec![
            fetches(5),
            each(0..5, Failed),
            Step::SecondLifetime {
                halted: None,
                closed: vec!["run fetch"],
                other_lane: false,
            },
        ],
        jobs: five_failed(),
        journal: five_sent.clone(),
        ..Row::default()
    });
    // The cap: each failed trial doubles the closure to an hour, where it
    // stays: the trial after an hour's closure, answered invalid, closes
    // the route for an hour again, and the trial after that hour is sent,
    // answered 200, and the route opens. No closure waits for a person.
    {
        let cooldowns = [
            60_000, 120_000, 240_000, 480_000, 960_000, 1_920_000, 3_600_000, 3_600_000,
        ];
        let mut script = five();
        script.extend(cooldowns.iter().map(|_| invalid()));
        script.push(landed());
        let mut journal = five_sent.clone();
        journal.extend(cooldowns.iter().map(|&wait| sent(400, wait)));
        journal.push(sent(200, 3_600_000));
        let mut jobs = five_failed();
        jobs.extend(
            [120, 240, 480, 960, 1920, 3600, 3600]
                .map(|secs| failed().carries(&[&format!("fetch closed for {secs} s")])),
        );
        jobs.push(closing(&[
            "fetch closed for 3600 s after 5 sends in a row failed (answered as failed, or not at all)",
        ]));
        jobs.push(Job::fetch(Done));
        rows.push(Row {
            name: "c190: at the cap the cooldown stays an hour, and the next trial is sent".into(),
            script,
            steps: vec![
                fetches(14),
                each(0..13, Failed),
                Step::Await(vec![(13, Done)]),
                Step::Closed(vec![]),
                Step::DaemonStatus { halted: None },
                Step::Logged(vec![
                    "CLOSED AGAIN at 2000-01-01T02:03:01.000Z: fetch closed for 3600 s after 5 sends in a row failed (answered as failed, or not at all)",
                    "CLOSED AGAIN at 2000-01-01T03:03:01.000Z: fetch closed for 3600 s after 5 sends in a row failed (answered as failed, or not at all)",
                    "its trial was answered 400",
                    "fetch, its trial answered 200; list the league again",
                ]),
            ],
            jobs,
            journal,
            ..Row::default()
        });
    }

    // C216: a 2xx that reports a restriction is an answer of GGG's own
    // and a limited one at once: its job is done with its body, and its
    // lane is closed for the restriction plus a minute. The limiter paces
    // by the count alone, which holds nothing here, so the next job's GET,
    // the trial, waits the closure exactly; its 200 reporting none ends
    // it.
    {
        let mut restricted =
            ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["restricted"]}"#);
        restricted.headers = restricted.headers.replace(
            "X-Rate-Limit-Account-State: 0:1:0",
            "X-Rate-Limit-Account-State: 0:1:30",
        );
        rows.push(Row {
            name: "c216: a 2xx reporting a restriction keeps its body and closes its lane".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                restricted,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Done)]),
                Step::Closed(vec!["limited fetch"]),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(1, Done)]),
                Step::Closed(vec![]),
            ],
            jobs: vec![
                Job::fetch(Done).marker("restricted"),
                Job::fetch(Done).marker("after"),
            ],
            journal: vec![
                opening_sent(),
                json!(["GET", "/fetch", 200, true, true, SPACING_MS, null, null]),
                json!([
                    "GET",
                    "/fetch",
                    200,
                    true,
                    true,
                    closure_ms(30) + ROUNDED,
                    null,
                    null
                ]),
            ],
            ..Row::default()
        });
    }
    // C216: a block's trial goes alone over every route. Its answer held
    // open on the wire twenty seconds, a send offered meanwhile on another
    // lane, the token's (a `whoami`'s refresh), whose own closure there
    // is none, waits for that answer; GGG's 200 ends the block, and only
    // then does the token's send go, at that answer's end (C226, no ask
    // of the ladder on a timer while a trial is out), having waited the
    // twenty seconds.
    {
        let (_, challenge, _, _) = cloudflare_blocks().into_iter().nth(1).unwrap();
        let late = Duration::from_secs(20);
        rows.push(Row {
            name: "c216: a block's trial goes alone, a send on another lane waiting for its answer"
                .into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                challenge,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["the trial"]}"#),
                token_answer("200 OK", TOKEN_HEADERS, None),
            ],
            quiet: vec![(2, Quiet::Late(late))],
            logged_in: true,
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Failed)]),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(1, Waiting)]),
                Step::Advance(crate::ladder::FLOOR + Duration::from_millis(ROUNDED)),
                Step::Settle,
                Step::Send(vec![submit("whoami")]),
                Step::Settle,
                Step::Closed(vec!["block"]),
                Step::Await(vec![(1, Done), (2, Done)]),
                Step::Closed(vec![]),
            ],
            jobs: vec![
                Job::fetch(Failed).fails(FailureKind::Blocked),
                Job::fetch(Done).marker("the trial"),
                Job::fetch(Done).kind("whoami"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    403,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    true
                ]),
                json!(["GET", "/fetch", 200, true, true, hold + ROUNDED, null, null]),
                json!([
                    "POST",
                    "/token",
                    200,
                    true,
                    true,
                    late.as_millis() as u64,
                    null,
                    null
                ]),
            ],
            ..Row::default()
        });
    }
    // C216: a 2xx whose body never arrives is no answer. A block's trial
    // whose head is GGG's 200 and whose body is then silent is cut at its
    // deadline, its job failing in the body's words, and the ladder hears
    // it as nothing landed: the block stands again as long, never ended
    // by the head alone.
    {
        let (_, challenge, _, _) = cloudflare_blocks().into_iter().nth(1).unwrap();
        rows.push(Row {
            name: "c216: a block's trial whose 2xx body never arrives leaves the block standing"
                .into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                challenge,
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["never"]}"#),
            ],
            quiet: vec![(2, Quiet::Delayed(Duration::ZERO))],
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Failed)]),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(1, Failed)]),
                Step::Closed(vec!["block"]),
            ],
            jobs: vec![
                Job::fetch(Failed).fails(FailureKind::Blocked),
                Job::fetch(Failed).fails(FailureKind::Upstream).carries(&[
                    "GET http://",
                    "/fetch failed: ",
                    &body_expired(),
                ]),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    403,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    true
                ]),
                json!([
                    "GET",
                    "/fetch",
                    200,
                    false,
                    true,
                    hold + ROUNDED,
                    null,
                    null
                ]),
            ],
            ..Row::default()
        });
    }
    // C216: a block's trial answered a 429 of GGG's own ends the block,
    // which opens every other lane, and closes its own lane, limited; a
    // second lifetime reads the limited closure alone. A send on another
    // lane, the token's (a `whoami`'s refresh), goes at once while the
    // answering lane waits, in this lifetime and in the second. The job
    // re-queued (C26) goes as the limited closure's trial, and its 200
    // ends it.
    {
        let (_, challenge, _, _) = cloudflare_blocks().into_iter().nth(1).unwrap();
        rows.push(Row {
            name: "c216: a block's trial answered GGG's own 429 closes its lane alone".into(),
            script: vec![
                ScriptedResponse::full("HEAD", "204 No Content", None, ""),
                challenge,
                ScriptedResponse::full("GET", "429 Too Many Requests", Some(0), "{}"),
                token_answer("200 OK", TOKEN_HEADERS, None),
                ScriptedResponse::full("GET", "200 OK", None, r#"{"items":["after"]}"#),
            ],
            logged_in: true,
            steps: vec![
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(0, Failed)]),
                Step::Closed(vec!["block"]),
                Step::Send(vec![submit("fetch")]),
                Step::Await(vec![(1, Waiting)]),
                Step::Closed(vec!["block"]),
                Step::Advance(crate::ladder::FLOOR + Duration::from_millis(ROUNDED)),
                Step::Await(vec![(1, Waiting)]),
                Step::Logged(vec![
                    "REOPENED at 2000-01-01T00:01:01.000Z: every route, its trial answered 429",
                ]),
                Step::Closed(vec!["limited fetch"]),
                Step::Send(vec![submit("whoami")]),
                Step::Await(vec![(1, Waiting), (2, Done)]),
                Step::Closed(vec!["limited fetch"]),
                Step::SecondLifetime {
                    halted: None,
                    closed: vec!["limited fetch"],
                    other_lane: true,
                },
                Step::Await(vec![(1, Done)]),
                Step::Closed(vec![]),
            ],
            jobs: vec![
                Job::fetch(Failed).fails(FailureKind::Blocked),
                Job::fetch(Done).retries(1).marker("after"),
                Job::fetch(Done).kind("whoami"),
            ],
            journal: vec![
                opening_sent(),
                json!([
                    "GET",
                    "/fetch",
                    403,
                    false,
                    true,
                    SPACING_MS,
                    "unclassified",
                    true
                ]),
                json!([
                    "GET",
                    "/fetch",
                    429,
                    false,
                    true,
                    hold + ROUNDED,
                    "unclassified",
                    false
                ]),
                json!(["POST", "/token", 200, true, true, SPACING_MS, null, null]),
                json!(["GET", "/fetch", 200, true, true, hold, null, null]),
            ],
            ..Row::default()
        });
    }

    rows
}

/// C165: a client's job whose token refresh, asked for before its
/// opening HEAD, GGG answers `400 invalid_grant` fails `not_logged_in`,
/// never `upstream` in its place: a login is its way on, not a resubmit.
#[test]
fn c165_a_job_whose_grant_was_rejected_before_its_head_fails_not_logged_in() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = Sessions::with(AuthSession {
        access_token: Some("at-expired".into()),
        access_expires_at: Some(clock.wall()),
        refresh_token: Some("rt-old".into()),
        username: Some("test-user".into()),
        keyring: "ok".into(),
        ..AuthSession::of(TEST_ID)
    });
    Door::open(
        Server::Script(vec![token_answer(
            "400 Bad Request",
            TOKEN_HEADERS,
            Some(r#"{"error":"invalid_grant"}"#),
        )]),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let id = door.submit("characters", Some(TEST_ID)).await;
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Failed, "{outcome:?}");
        let Outcome::Failure { kind, error, .. } = &outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(*kind, Some(FailureKind::NotLoggedIn), "{error}");
        door.finish().await;
    });
}

/// C165: a job whose token refresh is answered 503 takes the kind a GET's
/// 503 takes, decided by the choke point's verdict (C129, what a block
/// is): GGG's own 503 is `not_retried`, nothing offered sends the refresh
/// again and a person looks first; a 503 whose page is Cloudflare's, no
/// policy header, is Cloudflare unable to reach GGG, `upstream`, in words
/// that quote none of its page.
#[test]
fn c165_a_refresh_answered_503_fails_its_job_by_the_verdict() {
    let cloudflare_page = "<html><head><title>503 Service Unavailable</title></head><body><p>Cloudflare could not reach the origin.</p><p>Ray ID: 8a1f2c3d4e5f6a7b</p></body></html>";
    for (case, headers, body, want) in [
        (
            "GGG's own 503",
            TOKEN_HEADERS,
            r#"{"error":"temporarily_unavailable"}"#,
            FailureKind::NotRetried,
        ),
        (
            "Cloudflare's page on a 503",
            "",
            cloudflare_page,
            FailureKind::Upstream,
        ),
    ] {
        let clock = Arc::new(ParkingClock::new());
        let sessions = Sessions::with(AuthSession {
            access_token: Some("at-expired".into()),
            access_expires_at: Some(clock.wall()),
            refresh_token: Some("rt-old".into()),
            username: Some("test-user".into()),
            keyring: "ok".into(),
            ..AuthSession::of(TEST_ID)
        });
        Door::open(
            Server::Script(vec![token_answer(
                "503 Service Unavailable",
                headers,
                Some(body),
            )]),
            clock,
            Arc::new(RecordingCredentialStore::default()),
        )
        .sessions(sessions)
        .run(|mut door| async move {
            let id = door.submit("whoami", Some(TEST_ID)).await;
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(job.state, JobState::Failed, "{case}: {outcome:?}");
            let Outcome::Failure { kind, error, .. } = &outcome else {
                panic!("{case}: {outcome:?}")
            };
            assert_eq!(*kind, Some(want), "{case}: {error}");
            assert!(!error.contains("Ray ID"), "{case}: {error}");
            door.finish().await;
        });
    }
}

/// C165: a job whose token refresh GGG answers with its own
/// policy-bearing 429 ends `rate_limited`, the refresh's typed cause
/// carried through the refusal to the job, never the refusal's broad
/// `upstream`. A `whoami`, whose one send is the refresh: an expired
/// session, the token endpoint's 429.
#[test]
fn c165_a_refresh_ended_by_gggs_429_fails_its_job_rate_limited() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = Sessions::with(AuthSession {
        access_token: Some("at-expired".into()),
        access_expires_at: Some(clock.wall()),
        refresh_token: Some("rt-old".into()),
        username: Some("test-user".into()),
        keyring: "ok".into(),
        ..AuthSession::of(TEST_ID)
    });
    let headers = format!("{}Retry-After: 0\r\n", TOKEN_HEADERS);
    Door::open(
        Server::Script(vec![token_answer(
            "429 Too Many Requests",
            &headers,
            Some(r#"{"error":"slow_down"}"#),
        )]),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let id = door.submit("whoami", Some(TEST_ID)).await;
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Failed, "{outcome:?}");
        let Outcome::Failure { kind, error, .. } = &outcome else {
            panic!("{outcome:?}")
        };
        assert_eq!(*kind, Some(FailureKind::RateLimited), "{error}");
        door.finish().await;
    });
}

/// C158: every row of the wire table through the door on a parking
/// clock, the runtime's park hook moving virtual time whenever nothing
/// the scenario started can run. The runner subscribes to the job events
/// once, before any submit, as a frontend does: every job a row ends
/// published exactly one terminal event, and a job it leaves waiting
/// none; a subscription that lost events fails the row. It reads nothing
/// but the protocol's answers, the journal, the daemon's log where a row
/// asks what it says, and its own clock. What the hook did prints under
/// `--no-capture`, asserted by nothing.
#[test]
fn c158_the_wire_table_through_the_door() {
    for row in wire_rows() {
        let Row {
            name,
            script,
            quiet,
            logged_in,
            steps,
            jobs,
            journal,
            forbids,
            virtual_at_most,
        } = row;
        let clock = Arc::new(ParkingClock::new());
        let origin = clock.now();
        let parking = clock.clone();
        // A row that reads a second lifetime gives both the same rails
        // state, where a restart finds a dead grant; every row's closures are
        // on file (C217), where a restart finds them.
        let state = TestPath::dir();
        let state_path = steps
            .iter()
            .any(|step| matches!(step, Step::SecondLifetime { .. }))
            .then(|| state.join("rails.json"));
        let closures = state.join("closures.json");
        let script = script
            .into_iter()
            .enumerate()
            .map(|(place, response)| {
                match quiet.iter().find(|(at, _)| *at == place).map(|(_, q)| q) {
                    None => response.into(),
                    Some(Quiet::Silent) => Scripted::Silent(response.method, response.path),
                    Some(Quiet::Delayed(after)) => Scripted::Delayed(*after, response),
                    Some(Quiet::Late(after)) => Scripted::Late(*after, response),
                }
            })
            .collect();
        let mut door = Door::open(
            Server::Steps(script),
            clock,
            Arc::new(RecordingCredentialStore::default()),
        )
        .rails(RailsConfig {
            state_path: state_path.clone(),
            ..RailsConfig::default()
        })
        .closures(closures.clone());
        if logged_in {
            door = door.sessions(logged_in_sessions());
        }
        let row = name.clone();
        let hook = door.run(|mut door| async move {
            let mut events = door.subscribe().await;
            let mut submitted = Vec::new();
            let mut halts = Vec::new();
            for step in steps {
                match step {
                    Step::Send(requests) => {
                        for request in requests {
                            match door.request(request).await {
                                Response::Submitted { id } => submitted.push(id),
                                other => panic!("{name}: a submit answered {other:?}"),
                            }
                        }
                    }
                    Step::Await(wanted) => {
                        for (submit, state) in wanted {
                            let id = submitted[submit];
                            let reached = if state.is_terminal() {
                                door.await_terminal(id).await.0.state
                            } else {
                                door.settle().await;
                                door.await_job(id, |job| job.state != JobState::Running)
                                    .await
                                    .state
                            };
                            assert_eq!(reached, state, "{name}: submit {submit} (job {id})");
                        }
                    }
                    Step::Cancel(submit) => {
                        let id = submitted[submit];
                        let answer = door.request(Request::Cancel { id }).await;
                        assert!(matches!(answer, Response::Ack { .. }), "{name}: {answer:?}");
                    }
                    Step::Advance(by) => door.advance(by),
                    Step::Settle => door.settle().await,
                    Step::DaemonStatus { halted } => {
                        let read = halted_of(door.request(Request::DaemonStatus {}).await);
                        assert_halted(&name, "this lifetime", read.as_deref(), halted.as_deref());
                        halts.extend(read);
                    }
                    Step::Logged(fragments) => {
                        let Response::Dashboard { errors, .. } =
                            door.request(Request::Dashboard {}).await
                        else {
                            panic!("{name}: the dashboard did not answer")
                        };
                        let logged: Vec<&str> =
                            errors.iter().map(|error| error.message.as_str()).collect();
                        for fragment in fragments {
                            assert!(
                                logged.iter().any(|line| line.contains(fragment)),
                                "{name}: the log lacks {fragment:?}: {logged:#?}"
                            );
                        }
                    }
                    Step::InLog(fragments) => {
                        let log = door.log_text();
                        assert!(
                            log.lines()
                                .any(|line| fragments.iter().all(|f| line.contains(f))),
                            "{name}: no line of the daemon log carries {fragments:?}:\n{log}"
                        );
                    }
                    Step::Closed(routes) => {
                        let read = closed_of(door.request(Request::DaemonStatus {}).await);
                        assert_eq!(read, routes, "{name}: the closed routes");
                    }
                    Step::SecondLifetime {
                        halted,
                        closed,
                        other_lane,
                    } => {
                        let server = if other_lane {
                            Server::Script(vec![token_answer("200 OK", TOKEN_HEADERS, None)])
                        } else {
                            Server::None
                        };
                        let mut second = Door::open(
                            server,
                            door.clock(),
                            Arc::new(RecordingCredentialStore::default()),
                        )
                        .rails(RailsConfig {
                            state_path: state_path.clone(),
                            ..RailsConfig::default()
                        })
                        .closures(closures.clone());
                        if other_lane {
                            second = second.sessions(logged_in_sessions());
                        }
                        let mut second = second.beside(&door).await;
                        let read = halted_of(second.request(Request::DaemonStatus {}).await);
                        let read_closed = closed_of(second.request(Request::DaemonStatus {}).await);
                        assert_eq!(read_closed, closed, "{name}: a second lifetime's closures");
                        // A halt the second lifetime reports admits no
                        // send there either: a job it is given waits, and
                        // its journal stays empty. A closure it reads
                        // holds its job the same way (C217).
                        if halted.is_some() || !closed.is_empty() {
                            let id = second.submit("fetch", None).await;
                            second.settle().await;
                            let state = second
                                .every_job()
                                .await
                                .into_iter()
                                .find(|job| job.id == id)
                                .map(|job| job.state);
                            assert_eq!(
                                state,
                                Some(JobState::Waiting),
                                "{name}: a job in a second lifetime under the closure"
                            );
                            assert_eq!(
                                second.journal(),
                                Vec::<Value>::new(),
                                "{name}: a second lifetime under the closure sent"
                            );
                        }
                        if other_lane {
                            let id = second.submit("whoami", None).await;
                            let (job, outcome) = second.await_terminal(id).await;
                            assert_eq!(
                                job.state,
                                JobState::Done,
                                "{name}: a second lifetime's send on another lane: {outcome:?}"
                            );
                            let sends = second.journal();
                            assert_eq!(
                                journal_projection(&sends)
                                    .iter()
                                    .map(|send| (send[0].clone(), send[1].clone(), send[2].clone()))
                                    .collect::<Vec<_>>(),
                                vec![(json!("POST"), json!("/token"), json!(200))],
                                "{name}: a second lifetime's journal"
                            );
                        }
                        second.finish().await;
                        assert_halted(
                            &name,
                            "a second lifetime",
                            read.as_deref(),
                            halted.as_deref(),
                        );
                        halts.extend(read);
                    }
                }
            }

            // Every job the daemon lists, against the row's, with the
            // terminal events the subscription carried.
            let listed = door.every_job().await;
            let mut ended: HashMap<JobId, usize> = HashMap::new();
            loop {
                match events.try_recv() {
                    Ok(job) if job.state.is_terminal() => *ended.entry(job.id).or_default() += 1,
                    Ok(_) => {}
                    Err(broadcast::error::TryRecvError::Empty) => break,
                    Err(error) => panic!("{name}: the subscription lost events: {error:?}"),
                }
            }
            assert_eq!(
                listed.len(),
                jobs.len(),
                "{name}: the jobs listed: {listed:?}"
            );
            let mut errors = Vec::new();
            for (job, want) in listed.iter().zip(&jobs) {
                let id = job.id;
                assert_eq!(
                    (job.kind.as_str(), job.state, job.retries),
                    (want.kind, want.end, want.retries),
                    "{name}: job {id}"
                );
                assert_eq!(
                    ended.remove(&id).unwrap_or(0),
                    usize::from(job.state.is_terminal()),
                    "{name}: job {id}'s terminal events"
                );
                if !job.state.is_terminal() {
                    assert!(
                        want.marker.is_none() && want.carries.is_empty() && want.lacks.is_empty(),
                        "{name}: job {id} has no outcome to read"
                    );
                    continue;
                }
                let outcome = match door.request(Request::Result { id }).await {
                    Response::Result { outcome, .. } => outcome,
                    other => panic!("{name}: job {id}'s result reads {other:?}"),
                };
                if let Some(marker) = want.marker {
                    assert_eq!(fetch_payload_marker(&outcome), marker, "{name}: job {id}");
                }
                match &outcome {
                    Outcome::Failure { error, kind, .. } => {
                        assert!(
                            want.fails.is_some(),
                            "{name}: job {id} names no failure kind"
                        );
                        assert_eq!(*kind, want.fails, "{name}: job {id}: {error}");
                        for words in &want.carries {
                            assert!(
                                error.contains(words.as_str()),
                                "{name}: job {id} lacks {words:?}: {error}"
                            );
                        }
                        for words in &want.lacks {
                            assert!(
                                !error.contains(words.as_str()),
                                "{name}: job {id} carries {words:?}: {error}"
                            );
                        }
                        errors.push(error.clone());
                    }
                    _ => assert!(
                        want.carries.is_empty() && want.lacks.is_empty(),
                        "{name}: job {id} has no failure's words to read: {outcome:?}"
                    ),
                }
            }
            assert!(
                ended.is_empty(),
                "{name}: terminal events of jobs not listed: {ended:?}"
            );

            let sends = door.journal();
            assert_eq!(journal_projection(&sends), journal, "{name}: the journal");
            let (dashboard_errors, closure_news) = match door.request(Request::Dashboard {}).await {
                Response::Dashboard { errors, .. } => (
                    serde_json::to_string(&errors).unwrap(),
                    errors
                        .into_iter()
                        .map(|error| error.message)
                        .filter(|line| {
                            ["CLOSED at ", "CLOSED AGAIN at ", "REOPENED at "]
                                .iter()
                                .any(|head| line.starts_with(head))
                        })
                        .collect::<Vec<_>>(),
                ),
                other => panic!("{name}: the dashboard reads {other:?}"),
            };
            let journal_text = door.journal_text();
            for Forbid { fragment, from } in &forbids {
                for surface in *from {
                    let texts: Vec<&str> = match surface {
                        Surface::Journal => vec![&journal_text],
                        Surface::DashboardErrors => vec![&dashboard_errors],
                        Surface::JobErrors => errors.iter().map(String::as_str).collect(),
                        Surface::Halts => halts.iter().map(String::as_str).collect(),
                        Surface::ClosureNews => closure_news.iter().map(String::as_str).collect(),
                    };
                    for text in texts {
                        assert!(
                            !text.contains(fragment.as_str()),
                            "{name}: {surface:?} keeps {fragment:?}: {text}"
                        );
                    }
                }
            }
            if let Some(bound) = virtual_at_most {
                let moved = parking.now() - origin;
                assert!(
                    moved <= bound,
                    "{name}: the clock moved {moved:?}, past {bound:?}"
                );
            }
            door.finish().await;
        });
        drop(state);
        eprintln!("{row}: the park hook: {hook:?}");
    }
}

/// `DaemonStatus`'s `rails.halted`.
fn halted_of(answer: Response) -> Option<String> {
    match answer {
        Response::DaemonStatus { rails, .. } => rails.halted,
        other => panic!("the daemon's status reads {other:?}"),
    }
}

/// `DaemonStatus`'s `rails.closures` (C216), each as its kind and the
/// routes it is over, space-separated: `block` over every route,
/// `limited fetch`, `run fetch`.
fn closed_of(answer: Response) -> Vec<String> {
    use acquisition_protocol::status::ClosureKind;
    match answer {
        Response::DaemonStatus { rails, .. } => rails
            .closures
            .into_iter()
            .map(|closure| {
                let kind = match closure.kind {
                    ClosureKind::Block => "block",
                    ClosureKind::Limited => "limited",
                    ClosureKind::Run => "run",
                };
                std::iter::once(kind.to_string())
                    .chain(closure.routes)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect(),
        other => panic!("the daemon's status reads {other:?}"),
    }
}

/// A lifetime's halt as a row expects it: carrying `want`'s words, or none.
fn assert_halted(name: &str, lifetime: &str, read: Option<&str>, want: Option<&str>) {
    match want {
        Some(words) => assert!(
            read.is_some_and(|halted| halted.contains(words)),
            "{name}: {lifetime}'s halt lacks {words:?}: {read:?}"
        ),
        None => assert_eq!(read, None, "{name}: {lifetime} is halted"),
    }
}

/// C158, the blocking count's handoff: a blocking task stays counted
/// until a runtime task has observed its completion, so the park hook
/// leaves the clock while that completion is in hand and not yet observed
/// through. The test holds the observing task after it has seen the
/// closure's end (the daemon's `blocking_probe`), with a sleeper parked
/// on the clock, and waits for the runtime to park: the hook counts the
/// park as held by a blocking task and moves nothing. Released, the count
/// drops on the runtime, the handle answers the closure's value, and the
/// next park moves the clock to the sleeper. A component test of the
/// hook's rule (`door.daemon()`), on the door's runtime.
#[test]
fn c158_a_blocking_task_holds_the_clock_until_the_runtime_observes_its_end() {
    let clock = Arc::new(ParkingClock::new());
    let origin = clock.now();
    let parking = clock.clone();
    Door::open(
        Server::None,
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|door| async move {
        let clock = parking;
        let daemon = door.daemon().clone();
        let (observed_tx, observed) = tokio::sync::oneshot::channel();
        let (go, go_rx) = tokio::sync::oneshot::channel();
        *daemon.blocking_probe.lock().unwrap() = Some((observed_tx, go_rx));
        let sleeper = {
            let clock = clock.clone();
            tokio::spawn(async move { clock.sleep(Duration::from_secs(10)).await })
        };
        let (release, released) = std::sync::mpsc::channel::<()>();
        let handle = daemon.blocking(move || {
            released.recv().unwrap();
            7
        });
        release.send(()).unwrap();
        tokio::time::timeout(HANG, observed)
            .await
            .expect("the completion was observed on the runtime")
            .unwrap();
        assert_eq!(
            daemon
                .blocking_in_flight
                .load(std::sync::atomic::Ordering::SeqCst),
            1,
            "the closure has returned and the count is still held"
        );

        // Wait, off the runtime, for the runtime's next park.
        let counters = door.counters();
        let before = *counters.lock().unwrap();
        let (parked_tx, parked) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let ceiling = std::time::Instant::now() + HANG;
            while counters.lock().unwrap().held_by_blocking == before.held_by_blocking {
                assert!(
                    std::time::Instant::now() < ceiling,
                    "the runtime never parked"
                );
                std::thread::yield_now();
            }
            let _ = parked_tx.send(());
        });
        tokio::time::timeout(HANG, parked)
            .await
            .expect("the runtime parked")
            .unwrap();
        let held = *door.counters().lock().unwrap();
        assert_eq!(
            held.advances, before.advances,
            "no advance while the count is held: {held:?}"
        );
        assert_eq!(clock.now(), origin, "the clock stayed");
        assert_eq!(clock.sleepers(), 1, "the sleeper is still parked");

        go.send(()).unwrap();
        let value = tokio::time::timeout(HANG, handle)
            .await
            .expect("the handle answered")
            .unwrap();
        assert_eq!(value, 7);
        assert_eq!(
            daemon
                .blocking_in_flight
                .load(std::sync::atomic::Ordering::SeqCst),
            0
        );
        tokio::time::timeout(HANG, sleeper)
            .await
            .expect("the sleeper woke")
            .unwrap();
        assert_eq!(clock.now() - origin, Duration::from_secs(10));
        door.finish().await;
    });
}

/// `daemon status`'s count: the sends started whose answer is not yet
/// heard (C222), which `DaemonStatus` and `Dashboard` report as
/// `in_flight` (`server.rs`'s two reads), is zero at rest and one under
/// a held send: `ChokePoint::in_flight` on the daemon's choke point, at
/// rest and while the account transport holds a profile `GET`. The
/// door's park hook does not read it (it reads the transports' hold:
/// C160, retired, its rule and reason in `door.rs`'s module doc), so a
/// mutant that replaces the count with a send always in flight fails
/// these assertions at rest at once and stalls nothing; the weekly
/// mutants run does not list them. A component test of the count
/// (`door.daemon()`), on the door's runtime.
#[test]
fn c160_the_hooks_count_is_zero_at_rest_and_one_under_a_held_send() {
    Door::open(
        Server::Account(("GET", "/profile", 0)),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(logged_in_sessions())
    .run(|mut door| async move {
        let daemon = door.daemon().clone();
        assert_eq!(daemon.choke.in_flight(), 0, "nothing in flight at rest");
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the GET reached the server")
            .unwrap();
        assert_eq!(daemon.choke.in_flight(), 1, "one send held at the server");
        release.send(()).unwrap();
        door.await_terminal(id).await;
        assert_eq!(daemon.choke.in_flight(), 0, "the send landed");
        door.finish().await;
    });
}

// ---- C158: the clock a door scenario runs on ----

/// C158, the parking clock: each sleeper wakes at its own deadline, in
/// deadline order, never a summed overshoot; `advance` moves both
/// faces, the monotonic and the wall; a dropped sleep is not counted
/// among the sleepers. A component test: the test clock itself, no
/// daemon built.
#[tokio::test]
async fn the_parking_clock_wakes_each_sleeper_at_its_own_deadline() {
    let clock = Arc::new(ParkingClock::new());
    let origin = clock.now();
    let order = Arc::new(Mutex::new(Vec::new()));
    let mut tasks = Vec::new();
    for secs in [3u64, 1, 2] {
        let (clock, order) = (clock.clone(), order.clone());
        tasks.push(tokio::spawn(async move {
            clock.sleep(Duration::from_secs(secs)).await;
            order.lock().unwrap().push((secs, clock.now() - origin));
        }));
    }
    tokio::time::timeout(HANG, async {
        while clock.sleepers() < 3 {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the three sleepers parked");
    {
        let mut cancelled = clock.sleep_until(origin + Duration::from_secs(10));
        assert!(futures_poll_once(cancelled.as_mut()).is_pending());
        assert_eq!(clock.sleepers(), 4);
    }
    assert_eq!(clock.sleepers(), 3, "a dropped sleep is not counted");
    tokio::time::timeout(HANG, async {
        while clock.advance_to_next().is_some() {
            while clock.sleepers() + order.lock().unwrap().len() < 3 {
                tokio::task::yield_now().await;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("every sleeper woke");
    tokio::time::timeout(HANG, async {
        for task in tasks {
            task.await.unwrap();
        }
    })
    .await
    .expect("every sleeper's task ended");
    assert_eq!(
        order.lock().unwrap().as_slice(),
        [
            (1, Duration::from_secs(1)),
            (2, Duration::from_secs(2)),
            (3, Duration::from_secs(3))
        ]
    );
    let wall = clock.wall();
    clock.advance(Duration::from_secs(5));
    assert_eq!(clock.now() - origin, Duration::from_secs(8));
    assert_eq!(clock.wall(), wall + Duration::from_secs(5));
}

/// Poll `future` once with a waker that does nothing.
fn futures_poll_once<F: Future + ?Sized>(future: Pin<&mut F>) -> std::task::Poll<F::Output> {
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    future.poll(&mut cx)
}
