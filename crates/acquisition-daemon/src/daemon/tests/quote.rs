//! The quote: its projection per scope and the queued jobs ahead.
//!
//! Rulings: `decisions/plans.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::*;

/// C40 — `quote` is its own request: read-only, non-reserving, per scope, with observation age and named prerequisites.
/// The `quote` protocol request: a read-only, non-reserving
/// projection. A learned policy's scope carries per-window headroom and
/// a forward-simulated ETA; an unlearned route is unquotable and says so; opening HEADs, OAuth, 429s, and
/// non-sending jobs are named as not covered instead of silently
/// omitted. Nothing is sent, enqueued, or remembered. Through the door:
/// a client's `fetch` (open in mock mode) teaches the mock's
/// 5-per-10 s policy through its opening HEAD and its one GET, which counts
/// (N24: the HEAD does not); then the quote, with `List` and the journal
/// read unchanged across it.
#[test]
fn quote_projects_per_scope_reserves_nothing_and_names_what_it_cannot_see() {
    Door::open(
        Server::Mock,
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        // Teach the fetch route; `character-list` stays unlearned.
        let fetch = door.submit("fetch", None).await;
        let (info, outcome) = door.await_terminal(fetch).await;
        assert_eq!(info.state, JobState::Done, "{outcome:?}");
        let list = |jobs: Vec<JobInfo>| {
            jobs.into_iter()
                .map(|job| (job.id, job.state))
                .collect::<Vec<_>>()
        };
        let jobs_before = list(door.every_job().await);
        let journal_before = door.journal();

        let mut jobs: Vec<QuoteJob> = (0..8)
            .map(|_| QuoteJob {
                kind: "fetch".into(),
                params: json!({}),
            })
            .collect();
        jobs.push(QuoteJob {
            kind: "characters".into(),
            params: json!({}),
        });
        jobs.push(QuoteJob {
            kind: "sleep".into(),
            params: json!({ "seconds": 1.0 }),
        });
        let quote = match door
            .request(Request::Quote {
                jobs,
                account: None,
            })
            .await
        {
            Response::Quote { quote } => quote,
            other => panic!("{other:?}"),
        };

        assert_eq!(quote.provider, "mock");
        assert!(quote.halted.is_none());
        // The work is echoed verbatim, in order — the quote's verifiable
        // basis for any carrier (a plan checks it against its actions).
        assert_eq!(quote.work.len(), 10);
        assert_eq!(quote.work[0].kind, "fetch");
        assert_eq!(quote.work[8].kind, "characters");
        assert_eq!(quote.work[9].kind, "sleep");
        let [unknown, learned] = quote.scopes.as_slice() else {
            panic!("expected two scopes: {:?}", quote.scopes);
        };
        // The learned route is keyed by its policy and quotes per-window
        // headroom; 8 sends through 5-per-10s cannot be immediate.
        assert_eq!(learned.key, "mock-fetch-request-limit");
        assert_eq!(learned.policy.as_deref(), Some("mock-fetch-request-limit"));
        assert_eq!(learned.endpoints, ["fetch"]);
        assert_eq!((learned.requests, learned.queued_ahead), (8, 0));
        let windows: Vec<(u32, u32)> = learned
            .rules
            .iter()
            .flat_map(|r| r.windows.iter().map(|w| (w.hits, w.max_hits)))
            .collect();
        assert!(
            windows.contains(&(1, 5)),
            "per-window headroom, the GET counted and the HEAD not: {windows:?}"
        );
        assert!(
            learned.eta_seconds.is_some_and(|eta| eta >= 10),
            "{:?}",
            learned.eta_seconds
        );
        // The rules carry their own observation basis — they are as old
        // as the last send, not as fresh as the quote.
        assert!(learned.observed_seconds_ago.is_some());
        assert!(learned.notes.is_empty(), "{:?}", learned.notes);
        // The unlearned route is unquotable and says so, never guessed.
        // the key is the route and the account the quote is for, the
        // harness's one session
        assert_eq!(unknown.key, format!("character-list@{HARNESS_ID}"));
        assert_eq!(unknown.policy, None);
        assert_eq!(unknown.eta_seconds, None);
        assert_eq!(unknown.observed_seconds_ago, None);
        assert!(
            unknown.notes[0].contains("a HEAD (its own send) precedes"),
            "{:?}",
            unknown.notes
        );
        // What the quote does not cover is named.
        let nc = quote.not_covered.join("\n");
        assert!(nc.contains("character-list"), "{nc}");
        assert!(nc.contains("OAuth token refresh"), "{nc}");
        assert!(nc.contains("429 re-sends"), "{nc}");
        assert!(nc.contains("`sleep` job(s) send nothing"), "{nc}");
        // Read-only and non-reserving: no job was added, nothing was sent.
        assert_eq!(list(door.every_job().await), jobs_before);
        assert_eq!(door.journal(), journal_before);

        // C190: a route a run of invalid answers closed has no estimate,
        // and the note says why.
        close_route(&door, "fetch");
        let closed = match door
            .request(Request::Quote {
                jobs: vec![QuoteJob {
                    kind: "fetch".into(),
                    params: json!({}),
                }],
                account: None,
            })
            .await
        {
            Response::Quote { quote } => quote,
            other => panic!("{other:?}"),
        };
        let [scope] = closed.scopes.as_slice() else {
            panic!("{:?}", closed.scopes)
        };
        assert_closed(scope, "fetch");

        // C216: once the closure has run, its trial on the wire, the quote
        // gives no time: nothing says when the trial is answered nor
        // whether its answer reopens the route. The closure stands to a
        // whole second of the wall, and the sends before it start the
        // spacing apart (C222): a second more passes it.
        door.advance(crate::ladder::FLOOR + Duration::from_secs(1));
        let crate::ladder::Admit::Go(trial) = door
            .daemon()
            .choke
            .ladder()
            .admit(&crate::ladder::Lane::alone("fetch"))
        else {
            panic!("the closure's trial is due")
        };
        let on_the_wire = match door
            .request(Request::Quote {
                jobs: vec![QuoteJob {
                    kind: "fetch".into(),
                    params: json!({}),
                }],
                account: None,
            })
            .await
        {
            Response::Quote { quote } => quote,
            other => panic!("{other:?}"),
        };
        let [scope] = on_the_wire.scopes.as_slice() else {
            panic!("{:?}", on_the_wire.scopes)
        };
        assert_eq!(scope.eta_seconds, None, "{scope:?}");
        let [note] = scope.notes.as_slice() else {
            panic!("one note, the trial's: {:?}", scope.notes)
        };
        assert_trial_out(note, "fetch");
        drop(trial);
        door.finish().await;
    });

    // C216, two closures over one route: a block's trial is out on
    // another lane while the route's own lane has its closure to run.
    // The quote says what is known, the trial on the wire and no start
    // until it is answered, and nothing of what the answer does to this
    // route: the block's trial answered, the route is still closed.
    Door::open(
        Server::Mock,
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        use crate::ladder::{Admit, Heard, Lane};
        let ladder = door.daemon().choke.ladder().clone();
        let go = |route: &str| {
            let Admit::Go(ticket) = ladder.admit(&Lane::alone(route)) else {
                panic!("{route} is closed")
            };
            ticket
        };
        let blocked = go("character");
        let limited = go("fetch");
        ladder.answer(
            blocked,
            &Heard::of(Some(403), true, false, None, None),
            &Lane::alone("character"),
        );
        // a 429 asking 40 s: closed for 100 s
        ladder.answer(
            limited,
            &Heard::of(Some(429), false, false, Some(40), None),
            &Lane::alone("fetch"),
        );
        door.advance(crate::ladder::FLOOR);
        let trial = go("character");
        let covered = fetch_quote(&mut door).await;
        let [scope] = covered.scopes.as_slice() else {
            panic!("{:?}", covered.scopes)
        };
        assert_eq!(scope.eta_seconds, None, "{scope:?}");
        // beside the unlearned route's note, the trial's
        let Some(note) = scope.notes.iter().find(|note| note.contains(" is closed ")) else {
            panic!("the trial's note: {:?}", scope.notes)
        };
        assert_trial_out(note, "fetch");
        ladder.answer(
            trial,
            &Heard::of(Some(200), false, false, None, None),
            &Lane::alone("character"),
        );
        let after = fetch_quote(&mut door).await;
        let [scope] = after.scopes.as_slice() else {
            panic!("{:?}", after.scopes)
        };
        assert_closed(scope, "fetch");
        door.finish().await;
    });

    // C190, the closure rows beside a session: a scope has no estimate
    // when any one of its endpoints is closed, its sample or another, and
    // whatever the limiter knows of its route. The stash lists of two
    // realms answer under one policy, so once both are learned they are
    // one scope of two endpoints; `/profile` is declared policyless (C32),
    // paced by nothing else.
    Door::open(
        Server::Mock,
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(logged_in_sessions())
    .run(|mut door| async move {
        // By its id and by none, the sole session's: the profile route
        // learns its declared policyless state.
        for account in [Some(TEST_ID), None] {
            let profile = door.submit("profile", account).await;
            let (info, outcome) = door.await_terminal(profile).await;
            assert_eq!(info.state, JobState::Done, "{outcome:?}");
        }
        let lists = [json!({}), json!({ "realm": "xbox" })];
        for params in &lists {
            let submit = Request::Submit {
                kind: "stashes".into(),
                params: params.clone(),
                priority: 0,
                submitted_by: "test".into(),
                account: None,
            };
            let id = match door.request(submit).await {
                Response::Submitted { id } => id,
                other => panic!("{other:?}"),
            };
            let (info, outcome) = door.await_terminal(id).await;
            assert_eq!(info.state, JobState::Done, "{outcome:?}");
        }
        let mut work: Vec<QuoteJob> = lists
            .iter()
            .map(|params| QuoteJob {
                kind: "stashes".into(),
                params: params.clone(),
            })
            .collect();
        work.push(QuoteJob {
            kind: "profile".into(),
            params: json!({}),
        });
        let quote = || Request::Quote {
            jobs: work.clone(),
            account: None,
        };
        let scopes = |answer: Response| match answer {
            Response::Quote { quote } => quote.scopes,
            other => panic!("{other:?}"),
        };
        let open = scopes(door.request(quote()).await);
        let [profile, lists] = open.as_slice() else {
            panic!("a policyless scope and one of two lists: {open:?}")
        };
        assert_eq!(profile.eta_seconds, Some(0), "{profile:?}");
        // C222 on the policyless route: six starts there stand five
        // spacings apart, so the sixth is a second out at least.
        let six = vec![
            QuoteJob {
                kind: "profile".into(),
                params: json!({}),
            };
            6
        ];
        let sixth = match door
            .request(Request::Quote {
                jobs: six,
                account: None,
            })
            .await
        {
            Response::Quote { quote } => quote.scopes,
            other => panic!("{other:?}"),
        };
        let [sixth] = sixth.as_slice() else {
            panic!("the policyless scope alone: {sixth:?}")
        };
        assert!(
            sixth.eta_seconds.is_some_and(|eta| eta >= 1),
            "six policyless starts span a second: {sixth:?}"
        );
        assert_eq!(lists.endpoints.len(), 2, "{lists:?}");
        assert!(lists.eta_seconds.is_some(), "{lists:?}");
        // A closure naming one endpoint of the two, and the policyless route's.
        let (xbox, pc): (Vec<String>, Vec<String>) = lists
            .endpoints
            .iter()
            .cloned()
            .partition(|endpoint| endpoint.contains("xbox"));
        let ([xbox], [pc]) = (xbox.as_slice(), pc.as_slice()) else {
            panic!("{lists:?}")
        };
        close_route(&door, &profile.endpoints[0]);
        close_route(&door, xbox);
        let closed = scopes(door.request(quote()).await);
        let [profile, lists] = closed.as_slice() else {
            panic!("{closed:?}")
        };
        assert_closed(profile, &profile.endpoints[0]);
        // The closure names one of the lane's two routes, as one made
        // before the other joined does, and both are held (#601).
        assert_closed(lists, xbox);
        assert_closed(lists, pc);
        door.finish().await;
    });
}

/// C190: five failed answers in a row on `route`, its lane alone, which
/// close it (C216, the ladder's run).
fn close_route(door: &Door, route: &str) {
    use crate::ladder::{Admit, Heard, Lane};
    let ladder = door.daemon().choke.ladder();
    let lane = Lane {
        key: route.to_string(),
        routes: vec![route.to_string()],
    };
    for _ in 0..crate::ladder::RUN_TO_CLOSE {
        let Admit::Go(ticket) = ladder.admit(&Lane::alone(route)) else {
            panic!("{route} is closed before its fifth failed answer")
        };
        ladder.answer(
            ticket,
            &Heard::of(Some(400), false, false, None, None),
            &lane,
        );
    }
}

/// The quote of one fetch.
async fn fetch_quote(door: &mut Door) -> acquisition_protocol::protocol::Quote {
    let request = Request::Quote {
        jobs: vec![QuoteJob {
            kind: "fetch".into(),
            params: json!({}),
        }],
        account: None,
    };
    match door.request(request).await {
        Response::Quote { quote } => quote,
        other => panic!("{other:?}"),
    }
}

/// C216: the note of a scope over `endpoint` while a trial over it is on
/// the wire says only what is known: the trial is out, and no start is
/// estimated until it is answered; no number, and no word of what the
/// answer does to the route, which another closure may still hold.
fn assert_trial_out(note: &str, endpoint: &str) {
    assert!(
        note.starts_with(endpoint)
            && note.contains("a closure over it has its trial on the wire")
            && note.contains("no start is estimated here until that is answered")
            && !note.contains("reopen")
            && !note.chars().any(|c| c.is_ascii_digit()),
        "{note}"
    );
}

/// C216: a scope over the closed `endpoint` gives no estimate, and its
/// note names the closure and the trial after it.
fn assert_closed(scope: &QuoteScope, endpoint: &str) {
    assert_eq!(scope.eta_seconds, None, "{scope:?}");
    assert!(
        scope.notes.iter().any(|note| note.starts_with(endpoint)
            && note.contains(" is closed for another ")
            && note.contains("one job goes as the trial")),
        "{:?}",
        scope.notes
    );
}

/// C40 — the projection counts the queue ahead and keys the same scopes a submit would.
#[tokio::test]
async fn quote_counts_queued_jobs_ahead_and_keys_scopes_per_account() {
    let clock = Arc::new(ParkingClock::new());
    let (transport, _mock) = crate::transport::mock(&Hold::new(), clock.clone());
    let base = BASE;
    let (daemon, log_path) = test_daemon(Boundary::Function, transport, clock);
    daemon
        .shared
        .lock()
        .unwrap()
        .auth
        .identify(ALICE_ID, "Alice#1234");
    daemon
        .choke
        .opening(
            "fetch",
            &format!("{base}/fetch"),
            None,
            daemon.choke.now(),
            ALWAYS,
        )
        .await
        .unwrap();
    // Three fetch jobs sit waiting (no dispatcher runs here).
    for _ in 0..3 {
        daemon
            .submit("fetch".into(), json!({}), 0, "test".into(), None)
            .unwrap();
    }
    // A deep stash parent that already made its own request and now
    // holds its deferred result while waiting for its pages: on the stash
    // scope, but no longer a future send.
    let parent = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "t1", "deep": true }),
            0,
            "test".into(),
            Some(ALICE_ID.into()),
        )
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        let e = s.jobs.get_mut(&parent).unwrap();
        e.start(daemon.unix_now());
        e.hold(Some(Outcome::Success { payload: json!({}) }));
    }
    let quote = match daemon
        .handle_request(
            Request::Quote {
                jobs: vec![
                    QuoteJob {
                        kind: "fetch".into(),
                        params: json!({}),
                    },
                    QuoteJob {
                        kind: "stash".into(),
                        params: json!({ "league": "Standard", "id": "t2" }),
                    },
                ],
                account: None,
            },
            &mut None,
        )
        .await
    {
        Response::Quote { quote } => quote,
        other => panic!("{other:?}"),
    };
    // The queue competes: waiting jobs on the scope go ahead of the
    // quoted work.
    let fetch = quote
        .scopes
        .iter()
        .find(|s| s.key == "mock-fetch-request-limit")
        .unwrap();
    assert_eq!((fetch.requests, fetch.queued_ahead), (1, 3));
    // An account-holding job keys its scope per account, exactly as
    // the limiter and dispatcher would — and the deferred parent on
    // that scope is not counted ahead: its own send already happened.
    let listing = quote
        .scopes
        .iter()
        .find(|s| s.key == format!("stash@{ALICE_ID}"))
        .unwrap_or_else(|| panic!("{:?}", quote.scopes));
    assert_eq!(listing.queued_ahead, 0);
    assert_eq!(quote.account.as_deref(), Some(ALICE_ID));
    // A selector naming no live session refuses the quote whole — the
    // same rules as Submit, so a quote never keys the wrong state.
    // Even an empty job list judges its selector: a zero-action quote
    // must not launder an unknown account into `account: null`.
    match daemon
        .handle_request(
            Request::Quote {
                jobs: Vec::new(),
                account: Some("Bob".into()),
            },
            &mut None,
        )
        .await
    {
        Response::Error { message, .. } => assert!(message.contains("Bob"), "{message}"),
        other => panic!("{other:?}"),
    }
    // Omitted with several sessions live is ambiguous too — even an
    // empty quote never guesses its headline account.
    daemon.shared.lock().unwrap().auth.replace(AuthSession {
        username: Some("Bob#9".into()),
        ..AuthSession::of("uuid-Bob#9")
    });
    match daemon
        .handle_request(
            Request::Quote {
                jobs: Vec::new(),
                account: None,
            },
            &mut None,
        )
        .await
    {
        Response::Error { message, .. } => assert!(message.contains("several"), "{message}"),
        other => panic!("{other:?}"),
    }
    finish_harness_mock(None, &log_path);
}

/// C166 (a quote is bounded at the door by its work count; retired, its
/// rule and reason at `list.rs`): a quote of
/// `APPLY_MAX_ACTIONS` jobs is projected, and one more is refused before
/// anything is judged, in an apply's words and kind, naming the count
/// and saying nothing was quoted.
#[tokio::test]
async fn c166_a_quote_over_the_action_bound_is_refused_at_the_door() {
    let (daemon, log) = test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let work = |n: usize| -> Vec<QuoteJob> {
        (0..n)
            .map(|_| QuoteJob {
                kind: "sleep".into(),
                params: json!({}),
            })
            .collect()
    };
    let at = daemon.quote(&work(APPLY_MAX_ACTIONS), None).unwrap();
    assert_eq!(at.work.len(), APPLY_MAX_ACTIONS);
    let over = daemon
        .quote(&work(APPLY_MAX_ACTIONS + 1), None)
        .unwrap_err();
    assert_eq!(over.kind, ErrorKind::Refused);
    assert_eq!(
        over.message,
        format!(
            "a quote of {} jobs exceeds the bound of {APPLY_MAX_ACTIONS} jobs — nothing was quoted; \
a sync policy that covers fewer tabs or characters plans fewer actions",
            APPLY_MAX_ACTIONS + 1
        )
    );
    finish_harness(None, &log);
}

/// C223 (a route's opening) at the door: a job's route's opening HEAD is
/// the job's own step, not a job of its own. Its HEAD reads a full window,
/// which its GET waits out: through that wait the job is waiting, with
/// its ETA, since a job is running only once its own request has started
/// (C225), and the queue lists it alone. A quote then, after a headerless
/// HEAD and a headerless GET on another route, names no HEAD due there:
/// the route is opened, though it taught nothing.
#[test]
fn c223_a_jobs_head_is_its_own_step_and_a_quote_after_one_names_none_due() {
    let full_window = "X-Rate-Limit-Policy: dispatcher-test-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 2:10:60\r\nX-Rate-Limit-Account-State: 2:10:0\r\n";
    let script = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/fetch",
            status: "204 No Content",
            headers: full_window.into(),
            body: String::new(),
        },
        ScriptedResponse::full("GET", "200 OK", None, r#"{"items":[]}"#),
    ];
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        let id = door.submit("fetch", None).await;
        door.settle().await;
        let jobs = door.every_job().await;
        let [job] = jobs.as_slice() else {
            panic!("the queue lists the job alone: {jobs:?}")
        };
        assert_eq!((job.id, job.state), (id, JobState::Waiting));
        assert_eq!(
            job.eta_seconds,
            Some(10),
            "C225: it waits out the window its HEAD read, and says how long"
        );
        let methods: Vec<String> = door
            .journal()
            .iter()
            .map(|send| send["method"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(methods, ["HEAD"], "its GET waits out the window");
        let (info, outcome) = door.await_terminal(id).await;
        assert_eq!(info.state, JobState::Done, "{outcome:?}");
        door.finish().await;
    });

    let script = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/fetch",
            status: "204 No Content",
            headers: String::new(),
            body: String::new(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/fetch",
            status: "200 OK",
            headers: String::new(),
            body: r#"{"items":[]}"#.into(),
        },
    ];
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        let id = door.submit("fetch", None).await;
        door.await_terminal(id).await;
        let quote = match door
            .request(Request::Quote {
                jobs: vec![QuoteJob {
                    kind: "fetch".into(),
                    params: json!({}),
                }],
                account: None,
            })
            .await
        {
            Response::Quote { quote } => quote,
            other => panic!("{other:?}"),
        };
        let [scope] = quote.scopes.as_slice() else {
            panic!("one scope: {:?}", quote.scopes)
        };
        assert_eq!(scope.policy, None, "the route taught nothing");
        assert!(
            scope.notes.iter().all(|note| !note.contains("HEAD")),
            "{:?}",
            scope.notes
        );
        assert!(
            scope
                .notes
                .iter()
                .any(|note| note.contains("when its answer reports the rate limit")),
            "the GET teaches only when its answer reports: {:?}",
            scope.notes
        );
        let not_covered = quote.not_covered.join("\n");
        assert!(!not_covered.contains("HEAD"), "{not_covered}");
        door.finish().await;
    });
}
