//! The queue: what a client may submit, a restart, a restore, and a
//! queue write that fails. Through the door (C158): the admission table
//! and its positive twins, the restored rows that never passed the
//! client's door, the queue file failing, the cancel and the priority
//! after a failed write, and the restores; a scenario's disk read is an
//! observer's once its door's run has returned (C45). The component
//! tests each say in their doc which boundary they need.
//!
//! Rulings: `decisions/daemon.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::door::*;
use super::harness::*;
use crate::daemon::queue::{
    APPLY_MAX_ACTIONS, KINDS, PARAMS_MAX_BYTES, SEGMENT_MAX_BYTES, SUBMITTER_MAX_BYTES, Unreadable,
};
use crate::daemon::*;
use crate::transport::reply;
use acquisition_store::index::account_path;
use acquisition_store::jobs::daemon_db_path;

// ---- admission (C127) ------------------------------------------------

/// The response is a refusal of `kind` whose words carry every one of
/// `carries` and none of `lacks`, quoted within a bounded preview (C127,
/// a refused value is described, never echoed whole); its message, for a
/// row that compares it.
fn assert_refused(
    response: Response,
    what: &str,
    kind: ErrorKind,
    carries: &[String],
    lacks: &[String],
) -> String {
    let Response::Error {
        kind: answered,
        message,
    } = response
    else {
        panic!("{what} was admitted: {response:?}")
    };
    assert_eq!(answered, kind, "{what}: {message}");
    assert!(
        message.len() <= 1024,
        "{what}: the refusal quotes a bounded preview, not {} bytes",
        message.len()
    );
    for words in carries {
        assert!(
            message.contains(words.as_str()),
            "{what}: the refusal says {words:?}: {message}"
        );
    }
    for words in lacks {
        assert!(
            !message.contains(words.as_str()),
            "{what}: the refusal says {words:?}: {message}"
        );
    }
    message
}

/// `Request::Submit` as a frontend sends it.
fn submit_of(
    kind: &str,
    params: Value,
    priority: Priority,
    submitted_by: &str,
    account: Option<&str>,
) -> Request {
    Request::Submit {
        kind: kind.into(),
        params,
        priority,
        submitted_by: submitted_by.into(),
        account: account.map(str::to_string),
    }
}

/// The id a submit was answered with; anything else fails the scenario.
fn submitted(answer: Response, what: &str) -> JobId {
    match answer {
        Response::Submitted { id } => id,
        other => panic!("{what} answered {other:?}"),
    }
}

/// Every job `List` answers, page by page under `all`, by id.
async fn listed(door: &mut Door) -> Vec<JobInfo> {
    door.every_job().await
}

/// The account server's hold that no request matches: it records every
/// well-formed send and holds none, so its record is the wire and an
/// empty record is nothing sent.
const NO_HOLD: (&str, &str, usize) = ("GET", "/never", 0);

/// The bait's rule (the account server, [`NO_HOLD`]): a recording fixture
/// records a request before it interprets it, so one the daemon should
/// never send is on its record rather than lost in a panicked task. Token
/// requests whose grant it cannot read (an empty body; a refresh grant
/// with no token) are each answered and recorded, the account unread. A
/// component test of the account transport alone, called directly: no
/// daemon sends such a request.
#[tokio::test]
async fn the_account_bait_records_a_request_it_cannot_read() {
    use acquisition_transport::{Prepared, Transport};
    let (bait, record) = account_transport(NO_HOLD);
    let sent_log = record.sent;
    for form in [
        None,
        Some(vec![("grant_type".into(), "refresh_token".into())]),
    ] {
        let mut post = Prepared::new(http::Method::POST, &format!("{BASE}/token"), "the-bait");
        post.form = form;
        let answer = tokio::time::timeout(HANG, bait.send(post))
            .await
            .expect("the bait answered")
            .expect("the bait's answer arrived");
        assert!(answer.status.is_success(), "{}", answer.status);
    }
    assert_eq!(
        sent_log.lock().unwrap().as_slice(),
        [sent(UNREAD_ACCOUNT, "POST"), sent(UNREAD_ACCOUNT, "POST")],
        "each request the bait could not read is on its record"
    );
}

/// The provider an admission row's daemon runs as.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    /// The mock's name.
    Mock,
    /// The real provider's name on the fixture's base
    /// ([`DoorBuilder::real_named`]).
    RealNamed,
}

/// The sessions a row's daemon starts with.
#[derive(Clone, Copy, Debug)]
enum Session {
    /// One empty session, the door's default.
    None,
    /// `Alice#1234`, its access token fresh ([`live_sessions`]): a job
    /// admitted for it sends at once.
    Live,
    /// `test-user`, its refresh due ([`logged_in_sessions`]): a job
    /// admitted for it refreshes first.
    RefreshDue,
}

impl Session {
    fn on(self, clock: &ParkingClock) -> Sessions {
        match self {
            Session::None => Sessions::with(AuthSession::of(HARNESS_ID)),
            Session::Live => live_sessions(clock),
            Session::RefreshDue => logged_in_sessions(),
        }
    }
}

/// C127, a row of the admission table: a provider mode, the sessions, a
/// client's submit (kind, params, priority, submitter, account) as
/// `Request::Submit` carries it, and the refusal it is answered with:
/// its kind, words it carries and words it must not. Named for the test
/// it replaced and its case.
struct Admission {
    name: String,
    mode: Mode,
    session: Session,
    submit: Request,
    refused: ErrorKind,
    carries: Vec<String>,
    lacks: Vec<String>,
}

impl Admission {
    /// A row refused with the refused-work kind, on the mock with one
    /// empty session, carrying `carries`.
    fn new(name: String, submit: Request, carries: &[&str]) -> Admission {
        Admission {
            name,
            mode: Mode::Mock,
            session: Session::None,
            submit,
            refused: ErrorKind::Refused,
            carries: carries.iter().map(|words| words.to_string()).collect(),
            lacks: Vec::new(),
        }
    }

    fn mode(self, mode: Mode) -> Admission {
        Admission { mode, ..self }
    }

    fn session(self, session: Session) -> Admission {
        Admission { session, ..self }
    }

    fn answered(self, refused: ErrorKind) -> Admission {
        Admission { refused, ..self }
    }

    fn lacking(self, lacks: &[&str]) -> Admission {
        Admission {
            lacks: lacks.iter().map(|words| words.to_string()).collect(),
            ..self
        }
    }
}

/// The admission table's rows, each written from the submits and the
/// words of the test it replaced.
fn admission_rows() -> Vec<Admission> {
    let mut rows = Vec::new();
    let client = |kind: &str, params: Value, account: Option<&str>| {
        submit_of(kind, params, 0, "client", account)
    };

    // C127 (a path param is one segment), through `Submit` and through an
    // `apply` tuple, for a live session whose admitted job would send at
    // once. The first case is the shape that steered a character fetch
    // onto `/account/leagues` with the bearer: `..` to climb, `?` to cut
    // the rest of the path off as a query.
    let name = "c127_a_path_param_that_is_not_one_segment_is_refused_and_sends_nothing";
    for (kind, params, param) in [
        (
            "character",
            json!({ "name": "../../account/leagues?x=" }),
            "`name`",
        ),
        ("character", json!({ "name": "a/b" }), "`name`"),
        (
            "stashes",
            json!({ "league": "../../character" }),
            "`league`",
        ),
        ("stashes", json!({ "league": ".." }), "`league`"),
        ("stashes", json!({ "league": "" }), "`league`"),
        ("stashes", json!({ "league": "\t.." }), "`league`"),
        ("stashes", json!({ "league": "a\\b" }), "`league`"),
        ("stashes", json!({ "league": 7 }), "`league`"),
        (
            "stash",
            json!({ "league": "Standard", "id": "../../profile" }),
            "`id`",
        ),
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": ".." }),
            "`sub`",
        ),
        (
            "stash",
            json!({ "league": "../Standard", "id": "t1", "deep": true }),
            "`league`",
        ),
    ] {
        let account = Some(ALICE_ID);
        rows.push(
            Admission::new(
                format!("{name}: {kind} {params}"),
                client(kind, params.clone(), account),
                &[param, "one path segment"],
            )
            .session(Session::Live),
        );
        // The same tuple as a plan's action, where the vocabulary takes it.
        if matches!(kind, "character" | "stash") && params.get("deep").is_none() {
            let apply = json!({ "jobs": [{ "kind": kind, "params": params }] });
            rows.push(
                Admission::new(
                    format!("{name}: apply of {kind} {params}"),
                    client("apply", apply, account),
                    &["action 0", param, "one path segment"],
                )
                .session(Session::Live),
            );
        }
    }

    // C127 (a path param is one segment, as a server may read it): a
    // server that strips `;` path parameters (Tomcat, Jetty) reads `..;x`
    // as `..`, and one that trims trailing dots and spaces (IIS) reads
    // `.. .` as `..`: a segment whose head, the part before any `;`, is
    // only dots and spaces.
    for league in [
        "..;",
        ";..",
        "..;x=1",
        ".;",
        ";",
        ";Standard",
        ".. .",
        "...",
        " ",
        " .. ",
    ] {
        let params = json!({ "league": league });
        rows.push(Admission::new(
            format!(
                "c127_a_dot_segment_behind_a_semicolon_or_a_space_is_refused: stashes {params}"
            ),
            client("stashes", params, None),
            &["`league`", "one path segment"],
        ));
    }

    // C127 (a path param is bounded): longer than the bound in UTF-8
    // bytes, multi-byte characters counted as bytes, since each goes out
    // as its percent-encoded bytes; described by its head, type and size,
    // never echoed whole.
    let bound = format!("at most {SEGMENT_MAX_BYTES} bytes");
    for (kind, params) in [
        (
            "stashes",
            json!({ "league": "a".repeat(SEGMENT_MAX_BYTES + 1) }),
        ),
        (
            "character",
            json!({ "name": "é".repeat(SEGMENT_MAX_BYTES / 2 + 1) }),
        ),
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": "f".repeat(100_000) }),
        ),
    ] {
        rows.push(Admission::new(
            format!(
                "c127_a_path_param_longer_than_the_bound_is_refused: {kind} of {} bytes",
                params.to_string().len()
            ),
            client(kind, params, None),
            &[
                "one path segment",
                &bound,
                "… (a string of",
                "bytes) is not one path segment",
            ],
        ));
    }

    // C127 (a required segment is judged at the door): a `stash` without
    // an id, with or without a `sub`, and a `character` without a name,
    // as an `apply` tuple already was.
    for (kind, params, said) in [
        (
            "stash",
            json!({ "league": "Standard", "sub": "s1" }),
            "stash needs an id",
        ),
        (
            "stash",
            json!({ "league": "Standard" }),
            "stash needs an id",
        ),
        (
            "stash",
            json!({ "id": null, "sub": "s1" }),
            "stash needs an id",
        ),
        (
            "character",
            json!({ "realm": "pc" }),
            "character needs a name",
        ),
    ] {
        rows.push(Admission::new(
            format!("c127_a_stash_without_an_id_is_refused_at_submit: {kind} {params}"),
            client(kind, params, None),
            &[said],
        ));
    }

    // C127 and the 4b sitting round: the ad-hoc `refresh` kind is retired
    // (a selection is a plan, applied as `apply`), refused as any kind the
    // table does not list, for a session whose refresh is due.
    for params in [
        json!({ "league": "Standard", "all": true }),
        json!({ "league": "Standard", "tabs": ["t1"] }),
    ] {
        rows.push(
            Admission::new(
                format!("c127_the_retired_refresh_kind_is_refused_at_submit: refresh {params}"),
                client("refresh", params, Some(TEST_ID)),
                &["unknown job kind"],
            )
            .session(Session::RefreshDue),
        );
    }

    // C127 (a mock-only kind is the mock's): in real mode a client's
    // `sleep`, `fetch` and `whoami`. Real in name only: every URL is the
    // fixture's.
    for kind in ["sleep", "fetch", "whoami"] {
        rows.push(
            Admission::new(
                format!("c127_a_mock_only_kind_is_refused_in_real_mode: {kind}"),
                client(kind, json!({ "seconds": 3600 }), None),
                &[kind, "mock-only", "real mode"],
            )
            .mode(Mode::RealNamed),
        );
    }

    // C127 (a sleep is bounded): seconds that are negative, beyond the
    // bound or not a number.
    for seconds in [
        json!(-1),
        json!(1e300),
        json!(3601),
        json!("5"),
        json!(true),
    ] {
        rows.push(Admission::new(
            format!("c127_a_sleep_with_bad_seconds_is_refused_at_submit: sleep {seconds}"),
            client("sleep", json!({ "seconds": seconds }), None),
            &["sleep", "`seconds`", "from 0 to 3600"],
        ));
    }

    // C127 (the kind table): a kind the daemon does not run names only
    // the kinds a client may submit in this provider mode: in real mode
    // none of the mock-only kinds.
    let name = "c127_an_unknown_kind_is_refused_naming_only_client_kinds";
    rows.push(Admission::new(
        format!("{name}: bogus in mock mode"),
        client("bogus", json!({}), None),
        &[
            "unknown job kind \"bogus\"",
            "profile",
            "stash",
            "apply",
            "sleep",
            "fetch",
            "whoami",
        ],
    ));
    rows.push(
        Admission::new(
            format!("{name}: bogus in real mode"),
            client("bogus", json!({}), None),
            &["unknown job kind \"bogus\"", "profile", "stash", "apply"],
        )
        .mode(Mode::RealNamed)
        .lacking(&["sleep", "fetch", "whoami"]),
    );

    // C127 (a refused value is described, never echoed whole): each value
    // here fits a request frame, and each is 20 MiB of backslashes, which
    // every escape doubles: quoted whole, its refusal would exceed the
    // response frame and be lost.
    let name = "c127_a_refused_value_is_described_by_its_type_and_size_within_the_response_bound";
    let huge = "\\".repeat(20 << 20);
    let huge_len = huge.len().to_string();
    for (what, submit, said) in [
        (
            "a league array",
            client("stashes", json!({ "league": [huge] }), None),
            vec![
                "`league` must be a string",
                "(an array of",
                "bytes as JSON)",
            ],
        ),
        (
            "a sleep's array seconds",
            client("sleep", json!({ "seconds": [huge] }), None),
            vec![
                "`seconds` must be a number",
                "(an array of",
                "bytes as JSON)",
            ],
        ),
        (
            "a substash id that is no segment",
            client("stash", json!({ "id": "t1", "sub": huge }), None),
            vec!["not one path segment", "(a string of", &huge_len],
        ),
        (
            "an unknown kind",
            client(&huge, json!({}), None),
            vec!["unknown job kind", "(a string of", &huge_len],
        ),
        (
            "an apply's budget",
            client(
                "apply",
                json!({ "jobs": [{ "kind": "stashes", "params": {} }], "max_requests": [huge] }),
                None,
            ),
            vec!["max_requests must be", "(an array of", "bytes as JSON)"],
        ),
        (
            "an apply's kind",
            client(
                "apply",
                json!({ "jobs": [{ "kind": huge, "params": {} }] }),
                None,
            ),
            vec!["not in the plan vocabulary", "(a string of", &huge_len],
        ),
        (
            "a realm",
            client("stashes", json!({ "realm": huge }), None),
            vec!["realm must be a string", "(a string of", &huge_len],
        ),
    ] {
        rows.push(Admission::new(format!("{name}: {what}"), submit, &said));
    }
    rows.push(
        Admission::new(
            format!("{name}: an account selector"),
            client("profile", json!({}), Some(&huge)),
            &["account", "not logged in", "(a string of", &huge_len],
        )
        .answered(ErrorKind::NotLoggedIn),
    );

    // C127 (a submit's params have a bound): params one byte over
    // `PARAMS_MAX_BYTES` as JSON, named by their size and the bound and not
    // their value; a submitter over `SUBMITTER_MAX_BYTES`, described.
    let name = "c127_params_over_their_bound_are_refused_and_a_large_plan_is_admitted";
    let over = pad(PARAMS_MAX_BYTES + 1);
    assert_eq!(
        serde_json::to_vec(&over).unwrap().len(),
        PARAMS_MAX_BYTES + 1
    );
    rows.push(
        Admission::new(
            format!("{name}: params over the bound"),
            client("sleep", over, None),
            &[
                &(PARAMS_MAX_BYTES + 1).to_string(),
                &PARAMS_MAX_BYTES.to_string(),
            ],
        )
        .session(Session::Live)
        .lacking(&["xxxx"]),
    );
    rows.push(
        Admission::new(
            format!("{name}: a submitter over its bound"),
            submit_of("sleep", json!({}), 0, &"y".repeat(20 << 20), None),
            &[
                "submitted_by must be at most",
                &SUBMITTER_MAX_BYTES.to_string(),
                "(a string of 20971520 bytes)",
            ],
        )
        .session(Session::Live),
    );

    // C127 (an apply's actions have a bound): one action over
    // `APPLY_MAX_ACTIONS`, though its tiny tuples sit far under
    // `PARAMS_MAX_BYTES`; the bound wins over a `max_requests` the plan
    // also exceeds.
    let over = APPLY_MAX_ACTIONS + 1;
    let actions = vec![json!({ "kind": "stashes", "params": {} }); over];
    let carries = [
        format!("an apply of {over} actions"),
        format!("bound of {APPLY_MAX_ACTIONS} actions"),
        "nothing was submitted".to_string(),
        "covers fewer tabs or characters".to_string(),
    ];
    let carries: Vec<&str> = carries.iter().map(String::as_str).collect();
    for (what, plan) in [
        ("an apply over its action bound", json!({ "jobs": actions })),
        (
            "an apply over its action bound and its budget",
            json!({ "jobs": actions, "max_requests": 1 }),
        ),
    ] {
        assert!(serde_json::to_vec(&plan).unwrap().len() < PARAMS_MAX_BYTES);
        rows.push(
            Admission::new(
                format!("c127_an_apply_over_its_action_bound_is_refused_and_one_at_it_is_admitted: {what}"),
                client("apply", plan, None),
                &carries,
            )
            .session(Session::Live),
        );
    }

    // C43 (an apply's admission is vocabulary, not meaning, at submit
    // before a job id exists) and C42 (a logical bound over
    // `max_requests` refuses whole): an apply is refused whole, for a
    // live session whose admitted children would send at once; nothing is
    // admitted and no id is spent (the table's `List` and id-1 reads).
    // The whole vocabulary: a character list under poe2 is a legal tuple,
    // the character family takes it.
    let name = "apply_admission_refuses_bad_vocabulary_and_blown_budgets_whole";
    let ok_jobs = json!([
        { "kind": "stashes", "params": { "league": "Standard" } },
        { "kind": "stash", "params": { "league": "Standard", "id": "t1", "deep": false } },
        { "kind": "characters", "params": { "realm": "poe2" } },
        { "kind": "character", "params": { "realm": "pc", "name": "Exile" } },
    ]);
    for (params, said) in [
        // The tuple list itself is required and non-empty.
        (json!({}), "needs a `jobs` array"),
        (json!({ "jobs": [] }), "empty"),
        // Only single-request kinds: a nested parent (apply), the retired
        // ad-hoc refresh, or any other kind would expand or sidestep the
        // reviewed set.
        (
            json!({ "jobs": [{ "kind": "refresh", "params": { "all": true } }] }),
            "not in the plan vocabulary",
        ),
        (
            json!({ "jobs": [{ "kind": "apply", "params": { "jobs": [] } }] }),
            "not in the plan vocabulary",
        ),
        (
            json!({ "jobs": [{ "kind": "sleep", "params": {} }] }),
            "not in the plan vocabulary",
        ),
        // A stash fetch that fans out expands the set; one without an id
        // could not have come from a plan.
        (
            json!({ "jobs": [{ "kind": "stash", "params": { "league": "Standard", "id": "m1", "deep": true } }] }),
            "never fans out",
        ),
        (
            json!({ "jobs": [{ "kind": "stash", "params": { "league": "Standard" } }] }),
            "needs an id",
        ),
        // A character fetch without a name could not have come from a
        // plan either.
        (
            json!({ "jobs": [{ "kind": "character", "params": { "realm": "pc" } }] }),
            "needs a name",
        ),
        // The budget: a bound under the tuple count refuses; a misread
        // bound refuses too, never "the limit was ignored".
        (
            json!({ "jobs": ok_jobs.clone(), "max_requests": 1 }),
            "exceeds the budget",
        ),
        (
            json!({ "jobs": ok_jobs.clone(), "max_requests": "ten" }),
            "non-negative integer",
        ),
    ] {
        rows.push(
            Admission::new(
                format!("{name}: apply {params}"),
                client("apply", params, None),
                &[said],
            )
            .session(Session::Live),
        );
    }

    // C136 (the submitter `daemon` is the daemon's own): a client's
    // profile fetch for a live session, which, admitted, would send at
    // once.
    rows.push(
        Admission::new(
            "c136_a_client_submit_as_the_daemon_is_refused_and_sends_nothing".into(),
            submit_of("profile", json!({}), 0, "daemon", None),
            &["reserved for the daemon's own work", "a client cannot"],
        )
        .session(Session::Live),
    );
    rows
}

/// Params of exactly `len` bytes as JSON: `{"pad":"…"}` is ten bytes
/// around the string.
fn pad(len: usize) -> Value {
    json!({ "pad": "x".repeat(len - 10) })
}

/// C127, admission through the door: each row's daemon faces the account
/// server holding nothing, so any send the daemon made is on its record,
/// and is sent the row's submit as a frontend's frame (the request
/// itself within a frame). The answer is the row's refusal, within the
/// response frame; then nothing is admitted (`List` answers no job) and,
/// once the runtime has settled, nothing is on the wire or in the
/// journal. On the mock a sleep is then admitted as job 1: the refusal
/// spent no id. A real-named daemon refuses a client's `sleep`, so its
/// rows read the list and the wire alone.
#[test]
fn c127_admission_through_the_door() {
    for row in admission_rows() {
        let Admission {
            name,
            mode,
            session,
            submit,
            refused,
            carries,
            lacks,
        } = row;
        let clock = Arc::new(ParkingClock::new());
        let sessions = session.on(&clock);
        let mut builder = Door::open(
            Server::Account(NO_HOLD),
            clock,
            Arc::new(RecordingCredentialStore::default()),
        )
        .sessions(sessions);
        if mode == Mode::RealNamed {
            builder = builder.real_named();
        }
        let name = &name;
        builder.run(|mut door| async move {
            let request_bytes = serde_json::to_vec(&submit).unwrap().len() + 1;
            assert!(
                request_bytes <= MAX_FRAME_BYTES,
                "{name}: the request fits its frame ({request_bytes} bytes)"
            );
            let answer = door.request(submit).await;
            let response_bytes = serde_json::to_vec(&answer).unwrap().len() + 1;
            assert!(
                response_bytes <= MAX_FRAME_BYTES,
                "{name}: the refusal fits the response frame ({response_bytes} bytes)"
            );
            assert_refused(answer, name, refused, &carries, &lacks);
            assert!(
                listed(&mut door).await.is_empty(),
                "{name}: a refused submit admits no job"
            );
            door.settle().await;
            assert!(door.sent().is_empty(), "{name}: nothing reached the wire");
            assert!(door.journal().is_empty(), "{name}: nothing was journaled");
            if mode == Mode::Mock {
                let sleep = submit_of("sleep", json!({ "seconds": 0 }), 0, "client", None);
                let answer = door.request(sleep).await;
                assert_eq!(
                    submitted(answer, "the sleep after the refusal"),
                    1,
                    "{name}: a refused submit spent a job id"
                );
                let (job, _) = door.await_terminal(1).await;
                assert_eq!(job.state, JobState::Done, "{name}");
            }
            door.finish().await;
        });
    }
}

/// C136, the admission table's row of this name beside it: the same
/// profile fetch a client may not submit as the daemon, submitted under a
/// frontend's name for a live session, is admitted as job 1 and sends its
/// one GET, which the journal records.
#[test]
fn c136_a_frontends_submit_of_the_same_fetch_is_admitted_and_sends_once() {
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Account(NO_HOLD),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let answer = door
            .request(submit_of("profile", json!({}), 0, "cli:1", None))
            .await;
        assert_eq!(submitted(answer, "a frontend's profile fetch"), 1);
        let (job, outcome) = door.await_terminal(1).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let wire = wire_methods_of(&door.sent());
        assert_eq!(wire, ["GET"], "the admitted fetch sends once");
        assert_eq!(door.journal_methods(), wire);
        door.finish().await;
    });
}

/// C164 (without it, a stash job for a tab its listing never named would
/// be sent and fail on the 404): a client's stash job is judged against
/// the account's stored listing of its realm and league. Alice's store
/// lists A, B and map tab M (its substash S1 on record from M's fetch) in
/// pc Standard, after a listing that named G too. Through the door,
/// Alice's session live: a tab the listing does not name, one it names as
/// gone, and a substash of M its rows do not name are each refused in
/// words that name the listing, its age and the `stashes` job that
/// fetches it again, the tab quoted bounded; nothing is admitted and
/// nothing reaches the wire. Then A, M's S1, a substash of B (no substash
/// of B on record), a tab of a league and of a realm no listing of which
/// is stored are admitted, and the refused tabs are on no send the
/// journal holds.
#[test]
fn c164_a_stash_job_for_a_tab_the_stored_listing_does_not_name_is_refused_and_sends_nothing() {
    let store_dir = TestPath::dir();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    let tab = |id: &str, kind: &str, index: usize| json!({ "id": id, "name": id, "type": kind, "index": index });
    let at = acquisition_store::now() - 7200;
    store
        .record(
            &listing,
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ tab("A", "PremiumStash", 0), tab("B", "PremiumStash", 1),
                                  tab("M", "MapStash", 2), tab("G", "PremiumStash", 3) ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "M".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "M" }),
            200,
            &json!({ "stash": { "id": "M", "name": "M", "type": "MapStash", "items": [],
                     "children": [ { "id": "S1", "name": "", "type": "MapStash", "parent": "M",
                                     "metadata": { "items": 1 } } ] } }),
            at,
        )
        .unwrap();
    store
        .record(
            &listing,
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ tab("A", "PremiumStash", 0), tab("B", "PremiumStash", 1),
                                  tab("M", "MapStash", 2) ] }),
            at + 60,
        )
        .unwrap();
    // a league longer than a refusal's preview (C127): a valid segment,
    // quoted bounded
    let long = format!("League {}", "w".repeat(193));
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: long.clone(),
            },
            &json!({ "league": long }),
            200,
            &json!({ "stashes": [ tab("A", "PremiumStash", 0) ] }),
            at,
        )
        .unwrap();
    drop(store);
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Account(NO_HOLD),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .store_dir(store_dir.to_path_buf())
    .run(|mut door| async move {
        let stash = |params: Value| submit_of("stash", params, 0, "client", Some(ALICE_ID));
        let tab_again = r#"a stashes job for pc "Standard" fetches the listing again"#;
        let sub_again = r#"a stash job for tab "M" fetches its substashes again"#;
        for (params, quoted, again) in [
            (
                json!({ "league": "Standard", "id": "C" }),
                r#""C""#,
                tab_again,
            ),
            (
                json!({ "realm": "pc", "league": "Standard", "id": "G" }),
                r#""G""#,
                tab_again,
            ),
            (
                json!({ "league": "Standard", "id": "M", "sub": "S9" }),
                r#""S9""#,
                sub_again,
            ),
        ] {
            let what = format!("c164: stash {params}");
            assert_refused(
                door.request(stash(params)).await,
                &what,
                ErrorKind::Refused,
                &[
                    quoted.to_string(),
                    r#"pc "Standard""#.to_string(),
                    " ago".to_string(),
                    again.to_string(),
                ],
                &[],
            );
            assert!(listed(&mut door).await.is_empty(), "{what}: admitted");
        }
        let what = "c164: a tab of a league longer than the preview";
        assert_refused(
            door.request(stash(json!({ "league": long, "id": "C" })))
                .await,
            what,
            ErrorKind::Refused,
            &[long[..40].to_string(), r#""C""#.to_string()],
            std::slice::from_ref(&long),
        );
        assert!(listed(&mut door).await.is_empty(), "{what}: admitted");
        door.settle().await;
        assert!(
            door.sent().is_empty(),
            "a refused stash job reached the wire"
        );
        assert!(
            door.journal().is_empty(),
            "a refused stash job was journaled"
        );

        for params in [
            json!({ "league": "Standard", "id": "A" }),
            json!({ "league": "Standard", "id": "M", "sub": "S1" }),
            json!({ "league": "Standard", "id": "B", "sub": "X" }),
            json!({ "league": "Other", "id": "Z" }),
            json!({ "realm": "xbox", "league": "Standard", "id": "Z" }),
        ] {
            let what = format!("c164: stash {params}");
            let id = submitted(door.request(stash(params)).await, &what);
            door.await_terminal(id).await;
        }
        let paths: Vec<String> = door
            .journal()
            .iter()
            .filter_map(|send| send["path"].as_str().map(str::to_string))
            .collect();
        for refused in ["/C", "/G", "/S9"] {
            assert!(
                paths.iter().all(|path| !path.ends_with(refused)),
                "{refused} was sent: {paths:?}"
            );
        }
        assert!(
            paths.iter().any(|path| path.ends_with("/Standard/A")),
            "the admitted tab was sent: {paths:?}"
        );
        door.finish().await;
    });
}

/// C227 (without it, an apply spends a request and a 404 on each tab its
/// own listing has just dropped): a landing judges the account's waiting
/// stash fetches. Alice's store lists A, G and map tab M, with M's
/// substashes S1 and S2, from fetches weeks old. A plan made from it
/// asks for the listing, G, A, M, S1 and S2, queued together as an
/// apply's children, which pass no door at submit. GGG now lists A and M
/// alone, and M's body names S1 alone. G is its lane's first job, so the
/// store is asked about it while it still names G, and G then waits out
/// the spacing behind the listing's requests: the listing lands on a
/// fetch already judged and waiting. M lands before its substashes are
/// asked about. G and S2 end skipped (C231, a moot job ends skipped), in
/// the door's words and saying nothing was sent, and no request for
/// either is in the journal; A, M and S1 are fetched, and the apply ends
/// done, its tally counting and naming the two skipped. Then the plan's
/// fetch of G applied again, with no listing ahead of it: the store no
/// longer names G, and the fetch ends the same way, A beside it fetched.
/// Breaker: let a landing leave the
/// waiting fetches judged, and G is sent and answered 404; let the pass
/// take a stash job the store was not asked about, and S2 and the
/// second G are.
#[test]
fn c227_a_landing_ends_the_waiting_fetches_the_store_no_longer_names_unsent() {
    let store_dir = TestPath::dir();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    let tab = |id: &str, kind: &str, index: usize| json!({ "id": id, "name": id, "type": kind, "index": index });
    let sub = |id: &str| json!({ "id": id, "name": "", "type": "MapStash", "parent": "M", "metadata": { "items": 1 } });
    let map = |subs: Vec<Value>| json!({ "stash": { "id": "M", "name": "M", "type": "MapStash", "items": [], "children": subs } });
    let at = acquisition_store::now() - 23 * 86_400;
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ tab("A", "PremiumStash", 0), tab("G", "PremiumStash", 1),
                                  tab("M", "MapStash", 2) ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "M".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "M" }),
            200,
            &map(vec![sub("S1"), sub("S2")]),
            at,
        )
        .unwrap();
    drop(store);
    let listing = json!({ "stashes": [ tab("A", "PremiumStash", 0), tab("M", "MapStash", 1) ] });
    let fresh_map = map(vec![sub("S1")]);
    let server = Server::own(move |request: mockggg::HttpRequest| {
        let list = request.path == "/stash/Standard";
        let headers = format!(
            "X-Rate-Limit-Policy: c227-{}\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n",
            if list { "list" } else { "tab" }
        );
        let body = match request.path.as_str() {
            "/stash/Standard" => Some(listing.to_string()),
            "/stash/Standard/A" => Some(
                json!({ "stash": { "id": "A", "name": "A", "type": "PremiumStash", "items": [] } })
                    .to_string(),
            ),
            "/stash/Standard/M" => Some(fresh_map.to_string()),
            "/stash/Standard/M/S1" => Some(
                json!({ "stash": { "id": "S1", "name": "", "type": "MapStash", "parent": "M", "items": [] } })
                    .to_string(),
            ),
            _ => None,
        };
        let answer = match body {
            _ if request.method == "HEAD" => reply("204 No Content", &headers, ""),
            Some(body) => reply("200 OK", &headers, &body),
            None => reply(
                "404 Not Found",
                &headers,
                r#"{"error":{"code":1,"message":"Resource not found"}}"#,
            ),
        };
        async move { answer }
    });
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(server, clock, Arc::new(RecordingCredentialStore::default()))
        .sessions(sessions)
        .store_dir(store_dir.to_path_buf())
        .run(|mut door| async move {
            let stash = |id: &str, sub: Option<&str>| {
                let mut params = json!({ "league": "Standard", "id": id });
                if let Some(sub) = sub {
                    params["sub"] = json!(sub);
                }
                json!({ "kind": "stash", "params": params })
            };
            let plan = json!({ "jobs": [
                { "kind": "stashes", "params": { "league": "Standard" } },
                stash("G", None), stash("A", None), stash("M", None),
                stash("M", Some("S1")), stash("M", Some("S2")),
            ] });
            let apply = submit_of("apply", plan, 0, "client", Some(ALICE_ID));
            let parent = submitted(door.request(apply).await, "the apply");
            let (job, outcome) = door.await_terminal(parent).await;
            // the children, in the plan's order, after their parent
            let child = |n: u64| parent + n;
            assert_eq!(job.state, JobState::Done, "{outcome:?}");
            let Outcome::Success { payload } = &outcome else {
                panic!("the apply ended done: {outcome:?}")
            };
            let tally: Children = serde_json::from_value(payload["children"].clone()).unwrap();
            assert_eq!(
                tally,
                Children {
                    done: 4,
                    skipped: 2,
                    skipped_ids: vec![child(2), child(6)],
                    ..Children::default()
                },
                "{payload}"
            );
            for (id, quoted, again) in [
                (
                    child(2),
                    r#""G""#,
                    "a stashes job for pc \"Standard\" fetches the listing again",
                ),
                (
                    child(6),
                    r#""S2""#,
                    "a stash job for tab \"M\" fetches its substashes again",
                ),
            ] {
                let (job, outcome) = door.await_terminal(id).await;
                assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
                let Outcome::Skipped { reason } = outcome else {
                    panic!("job {id} was skipped")
                };
                assert!(reason.starts_with("not sent: "), "{reason}");
                for words in [quoted, again] {
                    assert!(reason.contains(words), "{words:?} in {reason:?}");
                }
            }
            let again = json!({ "jobs": [stash("G", None), stash("A", None)] });
            let again = submit_of("apply", again, 0, "client", Some(ALICE_ID));
            let second = submitted(door.request(again).await, "the plan's fetches again");
            let (job, outcome) = door.await_terminal(second).await;
            assert_eq!(job.state, JobState::Done, "{outcome:?}");
            let (job, outcome) = door.await_terminal(second + 1).await;
            assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
            assert!(
                matches!(&outcome, Outcome::Skipped { reason }
                    if reason.starts_with("not sent: ") && reason.contains(r#""G""#)),
                "{outcome:?}"
            );
            for id in [child(1), child(3), child(4), child(5), second + 2] {
                let (job, outcome) = door.await_terminal(id).await;
                assert_eq!(job.state, JobState::Done, "job {id}: {outcome:?}");
            }
            let paths: Vec<String> = door
                .journal()
                .iter()
                .filter_map(|send| send["path"].as_str().map(str::to_string))
                .collect();
            for unsent in ["/G", "/S2"] {
                assert!(
                    paths.iter().all(|path| !path.ends_with(unsent)),
                    "{unsent} was sent: {paths:?}"
                );
            }
            for sent in ["/Standard", "/Standard/A", "/Standard/M", "/M/S1"] {
                assert!(
                    paths.iter().any(|path| path.ends_with(sent)),
                    "{sent} was not sent: {paths:?}"
                );
            }
            door.finish().await;
        });
}

/// C227 at a tab's landing: a waiting fetch the store has already been
/// asked about is asked again when a tab's fetch lands that could change
/// its answer, whichever tab of the league it names. Alice's store lists
/// A and map tab M, whose substashes S1 and S2 its rows name. Her fetch
/// of A fills the lane's count for a minute. Her fetch of S2 by its own
/// id (as a tab: the stored rows name it) is judged then, while the
/// store still names it, and waits out the count. Her fetch of M,
/// queued at a higher priority, goes first when the count frees, and
/// M's body now names S1 alone. The fetch of S2 ends skipped (C231, a
/// moot job ends skipped), in the door's words and saying nothing was
/// sent, and no request for it is in the journal. Breaker: let a tab's landing unjudge only the
/// fetches of its own substashes, and S2 is sent and answered 404.
#[test]
fn c227_a_tabs_landing_judges_again_every_waiting_fetch_of_its_league() {
    let store_dir = TestPath::dir();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    let tab = |id: &str, kind: &str, index: usize| json!({ "id": id, "name": id, "type": kind, "index": index });
    let sub = |id: &str| json!({ "id": id, "name": "", "type": "MapStash", "parent": "M", "metadata": { "items": 1 } });
    let map = |subs: Vec<Value>| json!({ "stash": { "id": "M", "name": "M", "type": "MapStash", "items": [], "children": subs } });
    let at = acquisition_store::now() - 3600;
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ tab("A", "PremiumStash", 0), tab("M", "MapStash", 1) ] }),
            at,
        )
        .unwrap();
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "M".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "M" }),
            200,
            &map(vec![sub("S1"), sub("S2")]),
            at,
        )
        .unwrap();
    drop(store);
    let fresh_map = map(vec![sub("S1")]);
    let server = Server::own(move |request: mockggg::HttpRequest| {
        // the count's one hit a minute, which A's fetch takes
        let hits = if request.method == "HEAD" { 0 } else { 1 };
        let headers = format!(
            "X-Rate-Limit-Policy: c227-tab\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 1:60:60\r\nX-Rate-Limit-Account-State: {hits}:60:0\r\n"
        );
        let body = match request.path.as_str() {
            "/stash/Standard/A" => Some(
                json!({ "stash": { "id": "A", "name": "A", "type": "PremiumStash", "items": [] } })
                    .to_string(),
            ),
            "/stash/Standard/M" => Some(fresh_map.to_string()),
            _ => None,
        };
        let answer = match body {
            _ if request.method == "HEAD" => reply("204 No Content", &headers, ""),
            Some(body) => reply("200 OK", &headers, &body),
            None => reply(
                "404 Not Found",
                &headers,
                r#"{"error":{"code":1,"message":"Resource not found"}}"#,
            ),
        };
        async move { answer }
    });
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(server, clock, Arc::new(RecordingCredentialStore::default()))
        .sessions(sessions)
        .store_dir(store_dir.to_path_buf())
        .run(|mut door| async move {
            let fetch = |id: &str, priority| {
                submit_of(
                    "stash",
                    json!({ "league": "Standard", "id": id }),
                    priority,
                    "client",
                    Some(ALICE_ID),
                )
            };
            let a = submitted(door.request(fetch("A", 0)).await, "the fetch of A");
            let (job, outcome) = door.await_terminal(a).await;
            assert_eq!(job.state, JobState::Done, "{outcome:?}");
            // the count full, and time held while the two are queued
            let hold = door.hold_clock();
            let s2 = submitted(door.request(fetch("S2", 0)).await, "the fetch of S2");
            door.quiet().await;
            let m = submitted(door.request(fetch("M", 1)).await, "the fetch of M");
            door.quiet().await;
            drop(hold);
            let (job, outcome) = door.await_terminal(m).await;
            assert_eq!(job.state, JobState::Done, "{outcome:?}");
            let (job, outcome) = door.await_terminal(s2).await;
            assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
            let Outcome::Skipped { reason } = outcome else {
                panic!("the fetch of S2 was skipped")
            };
            assert!(reason.starts_with("not sent: "), "{reason}");
            for words in [
                r#""S2""#,
                "a stashes job for pc \"Standard\" fetches the listing again",
            ] {
                assert!(reason.contains(words), "{words:?} in {reason:?}");
            }
            let paths: Vec<String> = door
                .journal()
                .iter()
                .filter_map(|send| send["path"].as_str().map(str::to_string))
                .collect();
            assert!(
                paths.iter().all(|path| !path.ends_with("/S2")),
                "S2 was sent: {paths:?}"
            );
            for sent in ["/Standard/A", "/Standard/M"] {
                assert!(
                    paths.iter().any(|path| path.ends_with(sent)),
                    "{sent} was not sent: {paths:?}"
                );
            }
            door.finish().await;
        });
}

/// C227 at a 429's retry: a fetch that was judged, sent and answered a
/// recoverable 429 is asked about again before it is sent again. Alice's
/// store names G, and her fetch of it is answered 429. While that
/// request is out the store comes to name A alone, written by the
/// fixture as it answers: what a landing that passed the running fetch
/// over leaves. The
/// retry ends skipped (C231, a moot job ends skipped), in the door's
/// words and saying it was not sent again, which is no claim that
/// nothing went: the journal holds the one GET for G that was answered
/// 429, and no other. Breaker: leave a re-queued fetch judged, and G is
/// sent again and answered 404.
#[test]
fn c227_a_fetch_put_back_by_a_429_is_judged_again_before_its_retry() {
    let store_dir = TestPath::dir();
    let path = account_path(&store_dir, "Alice#1234");
    let listing = Endpoint::Stashes {
        realm: "pc".into(),
        league: "Standard".into(),
    };
    let tabs = |ids: &[&str]| {
        let tabs: Vec<Value> = ids
            .iter()
            .enumerate()
            .map(|(index, id)| json!({ "id": id, "name": id, "type": "PremiumStash", "index": index }))
            .collect();
        json!({ "stashes": tabs })
    };
    let at = acquisition_store::now() - 3600;
    FactsWriter::open(&path)
        .unwrap()
        .record(
            &listing,
            &json!({ "league": "Standard" }),
            200,
            &tabs(&["A", "G"]),
            at,
        )
        .unwrap();
    let headers = "X-Rate-Limit-Policy: c227-tab\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
    let limited = format!("{headers}Retry-After: 0\r\n");
    let gets = Arc::new(AtomicUsize::new(0));
    let server = {
        let (gets, path, listing) = (gets.clone(), path.clone(), listing.clone());
        let fresh = tabs(&["A"]);
        Server::own(move |request: mockggg::HttpRequest| {
            let answer = if request.method == "HEAD" {
                reply("204 No Content", headers, "")
            } else if gets.fetch_add(1, Ordering::SeqCst) == 0 {
                FactsWriter::open(&path)
                    .unwrap()
                    .record(
                        &listing,
                        &json!({ "league": "Standard" }),
                        200,
                        &fresh,
                        at + 60,
                    )
                    .unwrap();
                reply("429 Too Many Requests", &limited, "{}")
            } else {
                reply(
                    "404 Not Found",
                    headers,
                    r#"{"error":{"code":1,"message":"Resource not found"}}"#,
                )
            };
            async move { answer }
        })
    };
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(server, clock, Arc::new(RecordingCredentialStore::default()))
        .sessions(sessions)
        .store_dir(store_dir.to_path_buf())
        .run(move |mut door| async move {
            let fetch = submit_of(
                "stash",
                json!({ "league": "Standard", "id": "G" }),
                0,
                "client",
                Some(ALICE_ID),
            );
            let id = submitted(door.request(fetch).await, "the fetch of G");
            let (job, outcome) = door.await_terminal(id).await;
            assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
            assert!(
                matches!(&outcome, Outcome::Skipped { reason }
                    if reason.starts_with("not sent again after a 429: ")
                        && reason.contains(r#""G""#)),
                "{outcome:?}"
            );
            assert_eq!(gets.load(Ordering::SeqCst), 1, "{:?}", door.journal());
            let gets: Vec<Value> = door
                .journal()
                .into_iter()
                .filter(|send| send["method"] == "GET")
                .collect();
            assert_eq!(gets.len(), 1, "one GET for G, and no retry: {gets:?}");
            assert_eq!(gets[0]["status"], 429, "{gets:?}");
            door.finish().await;
        });
}

/// C227 at a start: a stash fetch the last lifetime left waiting is
/// judged before it is sent, as one queued now is. The row is seeded as
/// a daemon killed after its listing landed leaves it: the store names
/// A alone, and the queue holds a waiting fetch of G. It ends skipped
/// (C231, a moot job ends skipped), and nothing is sent.
#[test]
fn c227_a_restored_stash_fetch_is_judged_before_it_is_sent() {
    let dir = TestPath::dir();
    let store_dir = TestPath::dir();
    Index::load(&store_dir)
        .unwrap()
        .record_login("Alice#1234", ALICE_ID, false, 1)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "A", "name": "A", "type": "PremiumStash", "index": 0 } ] }),
            acquisition_store::now() - 60,
        )
        .unwrap();
    drop(store);
    let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
    seed.upsert(&JobRow {
        id: 1,
        kind: "stash".into(),
        state: "waiting".into(),
        priority: 0,
        submitted_by: "client".into(),
        parent: None,
        retries: 0,
        account: Some(ALICE_ID.into()),
        params: json!({ "league": "Standard", "id": "G" }),
        outcome: None,
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    })
    .unwrap();
    drop(seed);
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Script(Vec::new()),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .store_dir(store_dir.to_path_buf())
    .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
    .restore_jobs(Retention::default())
    .run(|mut door| async move {
        let (job, outcome) = door.await_terminal(1).await;
        assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
        assert!(
            matches!(&outcome, Outcome::Skipped { reason }
                if reason.starts_with("not sent: ") && reason.contains(r#""G""#)),
            "{outcome:?}"
        );
        assert!(door.journal().is_empty(), "{:?}", door.journal());
        door.finish().await;
    });
}

/// C231 (a moot job ends skipped) with C227: a judgment a landing made
/// stale ends nothing. The store names A alone, and a fetch of G is
/// judged; the test holds the store, so the judgment, marked judged,
/// waits to read it, and the job is unjudged then, as a landing of G's
/// league unjudges it. The read still finds no G, and the fetch is left
/// waiting, unjudged, for the pass. A listing naming G then lands, and
/// the judgment the pass makes again admits it. Breaker: end the skip
/// on a waiting row alone, and the fetch ends skipped on the stale read.
#[test]
fn c231_a_judgment_a_landing_made_stale_ends_nothing() {
    let store_dir = TestPath::dir();
    let listing = |tabs: &[&str]| {
        let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
        let tabs: Vec<Value> = tabs
            .iter()
            .enumerate()
            .map(|(index, id)| json!({ "id": id, "name": id, "type": "PremiumStash", "index": index }))
            .collect();
        store
            .record(
                &Endpoint::Stashes {
                    realm: "pc".into(),
                    league: "Standard".into(),
                },
                &json!({ "league": "Standard" }),
                200,
                &json!({ "stashes": tabs }),
                acquisition_store::now(),
            )
            .unwrap();
    };
    listing(&["A"]);
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    let (daemon, _log) = test_daemon_over_store(clock, sessions, store_dir.to_path_buf());
    let id = daemon
        .submit(
            "stash".into(),
            json!({ "league": "Standard", "id": "G" }),
            0,
            "t".into(),
            Some(ALICE_ID.into()),
        )
        .unwrap();
    let judged = |daemon: &Daemon| !daemon.shared.lock().unwrap().jobs[&id].unjudged();
    assert!(!judged(&daemon), "a stash job is made unjudged");

    let store = daemon.store.lock().unwrap();
    let judging = std::thread::spawn({
        let daemon = daemon.clone();
        move || daemon.judge_listed_job(id)
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while !judged(&daemon) {
        assert!(
            std::time::Instant::now() < deadline,
            "the judgment never began"
        );
        std::thread::yield_now();
    }
    daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get_mut(&id)
        .unwrap()
        .unjudge();
    drop(store);
    judging.join().unwrap();
    let (info, outcome) = held(&daemon, id).unwrap();
    assert_eq!(info.state, JobState::Waiting, "{outcome:?}");
    assert!(outcome.is_none(), "{outcome:?}");
    assert!(!judged(&daemon), "left for the pass to judge again");

    listing(&["A", "G"]);
    daemon.judge_listed_job(id);
    let (info, outcome) = held(&daemon, id).unwrap();
    assert_eq!(info.state, JobState::Waiting, "{outcome:?}");
    assert!(outcome.is_none(), "{outcome:?}");
    assert!(judged(&daemon), "judged, and the store names G");
}

/// C231 (a moot job ends skipped) across a restart: the ledger keeps a
/// skipped row as it keeps a done one, and the next lifetime reads it.
/// The queue holds an apply held running, as a killed daemon leaves it:
/// one child skipped before the kill, and one fetch of G still waiting,
/// which the store no longer names. The restore reads the skipped row,
/// the waiting fetch is judged and skipped too, and the apply ends done,
/// its tally counting and naming both. Once the tree has left memory,
/// the table answers for the skipped row by id and in the list, which
/// counts it skipped. Nothing is sent.
#[test]
fn c231_a_skipped_row_reads_back_from_the_ledger_after_a_restart() {
    let dir = TestPath::dir();
    let store_dir = TestPath::dir();
    Index::load(&store_dir)
        .unwrap()
        .record_login("Alice#1234", ALICE_ID, false, 1)
        .unwrap();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "A", "name": "A", "type": "PremiumStash", "index": 0 } ] }),
            acquisition_store::now() - 60,
        )
        .unwrap();
    drop(store);
    let reason = "not sent: the stash listing stored for pc \"Standard\" names no tab \"F\"";
    let alices = |row: JobRow| JobRow {
        account: Some(ALICE_ID.into()),
        ..row
    };
    {
        let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
        for row in [
            alices(JobRow {
                deferred: Some(json!({ "outcome": "success", "payload": {} })),
                ..disk_row(1, "apply", "running", None)
            }),
            alices(JobRow {
                params: json!({ "league": "Standard", "id": "F" }),
                outcome: Some(json!({ "outcome": "skipped", "reason": reason })),
                ..disk_row(2, "stash", "skipped", Some(1))
            }),
            alices(JobRow {
                params: json!({ "league": "Standard", "id": "G" }),
                ..disk_row(3, "stash", "waiting", Some(1))
            }),
        ] {
            seed.upsert(&row).unwrap();
        }
    }
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Script(Vec::new()),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .store_dir(store_dir.to_path_buf())
    .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
    .restore_jobs(Retention::default())
    .run(move |mut door| async move {
        let (job, outcome) = door.await_terminal(3).await;
        assert_eq!(job.state, JobState::Skipped, "{outcome:?}");
        let (job, outcome) = door.await_terminal(1).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let Outcome::Success { payload } = &outcome else {
            panic!("the apply ended done: {outcome:?}")
        };
        assert_eq!(
            payload["children"],
            json!({ "done": 0, "failed": 0, "cancelled": 0, "failed_ids": [],
                    "skipped": 2, "skipped_ids": [2, 3] }),
            "{payload}"
        );
        match door.request(Request::Status { id: 2 }).await {
            Response::Status { job } => assert_eq!(job.state, JobState::Skipped),
            other => panic!("the skipped row's status answered {other:?}"),
        }
        match door.request(Request::Result { id: 2 }).await {
            Response::Result {
                outcome: Outcome::Skipped { reason: read },
                ..
            } => assert_eq!(read, reason),
            other => panic!("the skipped row's result answered {other:?}"),
        }
        let Response::Jobs { jobs, counts, .. } = door
            .request(Request::List {
                state: ListState::Finished,
                limit: LIST_LIMIT_MAX,
                after: None,
            })
            .await
        else {
            panic!("the list did not answer")
        };
        let mut listed: Vec<(JobId, JobState)> = jobs.iter().map(|j| (j.id, j.state)).collect();
        listed.sort_unstable_by_key(|(id, _)| *id);
        assert_eq!(
            listed,
            [
                (1, JobState::Done),
                (2, JobState::Skipped),
                (3, JobState::Skipped)
            ]
        );
        assert_eq!(
            (counts.done, counts.skipped, counts.total),
            (1, 2, 3),
            "{counts:?}"
        );
        assert!(door.journal().is_empty(), "{:?}", door.journal());
        door.finish().await;
    });
}

/// C164: a substash's refusal names the fetch that makes the retry pass.
/// Its parent's stored rows are what left it out, and a `stashes` job
/// keeps them; so the refusal names a `stash` job for the parent, and the
/// recovery runs as a client follows it: M's rows name S1, S9 is asked
/// for and refused, M is fetched (the server lists S1 and S9 now), and S9
/// is then admitted and fetched.
#[test]
fn c164_a_refused_substash_names_its_parents_fetch_which_lets_it_through() {
    let store_dir = TestPath::dir();
    let mut store = FactsWriter::open(&account_path(&store_dir, "Alice#1234")).unwrap();
    let at = acquisition_store::now() - 7200;
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "M", "name": "M", "type": "MapStash", "index": 0 } ] }),
            at,
        )
        .unwrap();
    let parent = |subs: &[&str]| {
        json!({ "stash": { "id": "M", "name": "M", "type": "MapStash", "items": [],
                 "children": subs.iter().map(|id| json!({ "id": id, "name": "", "type": "MapStash",
                     "parent": "M", "metadata": { "items": 1 } })).collect::<Vec<_>>() } })
    };
    store
        .record(
            &Endpoint::Stash {
                realm: "pc".into(),
                league: "Standard".into(),
                id: "M".into(),
                sub: None,
            },
            &json!({ "league": "Standard", "id": "M" }),
            200,
            &parent(&["S1"]),
            at,
        )
        .unwrap();
    drop(store);
    let policy = "X-Rate-Limit-Policy: stash-request-limit\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
    let script = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/stash/Standard/M",
            status: "204 No Content",
            headers: policy.into(),
            body: String::new(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/stash/Standard/M",
            status: "200 OK",
            headers: policy.replace("0:1:0", "1:1:0"),
            body: parent(&["S1", "S9"]).to_string(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/stash/Standard/M/S9",
            status: "200 OK",
            headers: policy.replace("0:1:0", "2:1:0"),
            body: json!({ "stash": { "id": "S9", "name": "", "type": "MapStash", "parent": "M", "items": [] } })
                .to_string(),
        },
    ];
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Script(script),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .store_dir(store_dir.to_path_buf())
    .run(|mut door| async move {
        let stash = |params: Value| submit_of("stash", params, 0, "client", Some(ALICE_ID));
        let s9 = json!({ "league": "Standard", "id": "M", "sub": "S9" });
        let refusal = assert_refused(
            door.request(stash(s9.clone())).await,
            "c164: S9 before M is fetched again",
            ErrorKind::Refused,
            &[
                r#"no substash "S9""#.to_string(),
                r#"a stash job for tab "M" fetches its substashes again"#.to_string(),
            ],
            &["a stashes job".to_string()],
        );
        assert!(listed(&mut door).await.is_empty(), "{refusal}");
        let id = submitted(
            door.request(stash(json!({ "league": "Standard", "id": "M" })))
                .await,
            "the parent's fetch the refusal names",
        );
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let id = submitted(door.request(stash(s9)).await, "S9 after M's fetch");
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        door.finish().await;
    });
}

/// C164: a store whose presence cannot be told is refused as an
/// unreadable one is, never taken for absent. Alice's store, its listing
/// naming A alone, sits in a store directory that has lost its search
/// permission, so asking whether the file is there fails; a stash job for
/// a tab that listing does not name is refused, nothing admitted and
/// nothing sent. The permission is put back when the test ends, failure
/// included, so the directory can go.
#[cfg(unix)]
#[test]
fn c164_a_store_whose_presence_cannot_be_told_is_refused_and_sends_nothing() {
    use std::os::unix::fs::PermissionsExt as _;
    /// Puts the directory's permission back on drop.
    struct Searchable<'a>(&'a std::path::Path);
    impl Drop for Searchable<'_> {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(self.0, std::fs::Permissions::from_mode(0o700));
        }
    }
    let store_dir = TestPath::dir();
    let file = account_path(&store_dir, "Alice#1234");
    let mut store = FactsWriter::open(&file).unwrap();
    store
        .record(
            &Endpoint::Stashes {
                realm: "pc".into(),
                league: "Standard".into(),
            },
            &json!({ "league": "Standard" }),
            200,
            &json!({ "stashes": [ { "id": "A", "name": "A", "type": "PremiumStash", "index": 0 } ] }),
            acquisition_store::now() - 7200,
        )
        .unwrap();
    drop(store);
    std::fs::set_permissions(&*store_dir, std::fs::Permissions::from_mode(0o600)).unwrap();
    let _searchable = Searchable(&store_dir);
    assert!(
        file.try_exists().is_err(),
        "the seam holds: whether the store is there cannot be told"
    );
    Door::open(
        Server::Account(NO_HOLD),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(live_sessions(&ParkingClock::new()))
    .store_dir(store_dir.to_path_buf())
    .run(|mut door| async move {
        let submit = submit_of(
            "stash",
            json!({ "league": "Standard", "id": "C" }),
            0,
            "client",
            Some(ALICE_ID),
        );
        let what = "c164: a stash job beside a store that cannot be told present";
        assert_refused(
            door.request(submit).await,
            what,
            ErrorKind::Refused,
            &["could not be read".to_string()],
            &[],
        );
        // the league as the refusal quotes it: bounded
        let long = format!("League {}", "w".repeat(193));
        let submit = submit_of(
            "stash",
            json!({ "league": long, "id": "C" }),
            0,
            "client",
            Some(ALICE_ID),
        );
        assert_refused(
            door.request(submit).await,
            what,
            ErrorKind::Refused,
            &[long[..40].to_string(), "could not be read".to_string()],
            std::slice::from_ref(&long),
        );
        // a realm outside the closed set is judged before any refusal
        // quotes it: refused as an unknown realm, never echoed whole
        // (C127)
        let realm = "r".repeat(200);
        let submit = submit_of(
            "stash",
            json!({ "realm": realm, "league": "Standard", "id": "C" }),
            0,
            "client",
            Some(ALICE_ID),
        );
        assert_refused(
            door.request(submit).await,
            what,
            ErrorKind::Refused,
            &["realm must be a string naming one of".to_string()],
            &[realm.clone(), "could not be read".to_string()],
        );
        assert!(listed(&mut door).await.is_empty(), "{what}: admitted");
        door.settle().await;
        assert!(door.sent().is_empty(), "{what}: sent");
        assert!(door.journal().is_empty(), "{what}: journaled");
        door.finish().await;
    });
}

/// C127 (a sleep is bounded), the admission table's rows of
/// `c127_a_sleep_with_bad_seconds_is_refused_at_submit` beside it: a
/// sleep within the bound, zero seconds, is admitted as job 1 and runs to
/// its end.
#[test]
fn c127_a_sleep_within_the_bound_is_admitted_and_done() {
    Door::open(
        Server::None,
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .run(|mut door| async move {
        let sleep = submit_of("sleep", json!({ "seconds": 0 }), 0, "client", None);
        assert_eq!(
            submitted(door.request(sleep).await, "a zero-second sleep"),
            1
        );
        let (job, outcome) = door.await_terminal(1).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        door.finish().await;
    });
}

/// C127, the admissions at the bounds whose refusals are the admission
/// table's rows: an `apply` the size of the largest plan observed, the
/// owner's Standard (3,347 tabs, 3,009 of them substashes, and 59
/// characters, N47), params at `PARAMS_MAX_BYTES`, and an `apply` of
/// exactly `APPLY_MAX_ACTIONS`, each admitted with the next id. A
/// component test, its boundary `handle_request` with no dispatcher: an
/// admitted job here must not run, and through the door it would or its
/// submit would never be answered (an `apply` needs an account, so its
/// submit waits on the start's restore before the account is resolved,
/// and a restore held unlanded holds it forever; landed, the `sleep`
/// runs on real time and an `apply`'s children reach the wire).
#[tokio::test]
async fn c127_a_large_plan_and_params_and_actions_at_their_bounds_are_admitted() {
    let (daemon, log_path) =
        test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    let mut jobs = vec![
        json!({ "kind": "stashes", "params": { "realm": "pc", "league": "Standard" } }),
        json!({ "kind": "characters", "params": { "realm": "pc" } }),
    ];
    for i in 0..338 {
        jobs.push(json!({ "kind": "stash", "params": {
            "realm": "pc", "league": "Standard", "id": format!("{i:010x}"), "deep": false,
        } }));
    }
    for i in 0..3009 {
        jobs.push(json!({ "kind": "stash", "params": {
            "realm": "pc", "league": "Standard", "id": format!("{:010x}", i % 14),
            "sub": format!("{i:010x}"), "deep": false,
        } }));
    }
    for i in 0..59 {
        jobs.push(json!({ "kind": "character", "params": {
            "realm": "pc", "name": format!("ACharacterName{i}"),
        } }));
    }
    let at_bound = vec![json!({ "kind": "stashes", "params": {} }); APPLY_MAX_ACTIONS];
    for (id, what, kind, params) in [
        (
            1,
            "the largest plan observed",
            "apply",
            json!({ "jobs": jobs, "max_requests": 3408 }),
        ),
        (2, "params at the bound", "sleep", pad(PARAMS_MAX_BYTES)),
        (
            3,
            "an apply at its action bound",
            "apply",
            json!({ "jobs": at_bound, "max_requests": APPLY_MAX_ACTIONS }),
        ),
    ] {
        let answer = daemon
            .handle_request(submit_of(kind, params, 0, "client", None), &mut None)
            .await;
        assert_eq!(
            submitted(answer, what),
            id,
            "{what} is admitted as job {id}"
        );
    }
    finish_harness(None, &log_path);
}
/// C127 (a path param is one segment, encoded): a league whose name holds
/// a space is a legitimate segment; it is admitted, and the probe and the
/// GET carry it percent-encoded as one segment, as the scripted server's
/// paths and the journal record.
#[test]
fn c127_a_league_with_a_space_is_admitted_and_sent_encoded() {
    let policy = "X-Rate-Limit-Policy: stash-list-test\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:1:60\r\nX-Rate-Limit-Account-State: 0:1:0\r\n";
    let script = vec![
        ScriptedResponse {
            method: "HEAD",
            path: "/stash/Hard%20Mode",
            status: "204 No Content",
            headers: policy.into(),
            body: String::new(),
        },
        ScriptedResponse {
            method: "GET",
            path: "/stash/Hard%20Mode",
            status: "200 OK",
            headers: policy.replace("0:1:0", "1:1:0"),
            body: r#"{"stashes":[]}"#.into(),
        },
    ];
    let clock = Arc::new(ParkingClock::new());
    let sessions = live_sessions(&clock);
    Door::open(
        Server::Script(script),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(sessions)
    .run(|mut door| async move {
        let submit = submit_of(
            "stashes",
            json!({ "league": "Hard Mode" }),
            0,
            "client",
            Some(ALICE_ID),
        );
        let id = submitted(door.request(submit).await, "a league with a space");
        let (job, outcome) = door.await_terminal(id).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        let paths: Vec<Value> = door
            .journal()
            .iter()
            .map(|send| send["path"].clone())
            .collect();
        assert_eq!(
            paths,
            [json!("/stash/Hard%20Mode"), json!("/stash/Hard%20Mode")]
        );
        door.finish().await;
    });
}
/// C127 (a path param is one segment, encoded): where a URL is rendered,
/// each path param is percent-encoded as one segment, so `%`, `#` and `?`
/// stay inside it; a value that is not one segment renders no URL at all,
/// so a row that never passed the door (a restored row, a child whose id
/// came from a response) sends nothing. That holds of a dot segment
/// behind a `;` or a space, and of a segment over the bound in UTF-8
/// bytes, while one at the bound renders (the admission table refuses
/// each at submit). A component test: `route_for` is a function.
#[test]
fn c127_a_rendered_path_param_is_one_encoded_segment_or_no_url() {
    let (daemon, _) = test_daemon_with(
        Boundary::Function,
        Provider::mock("http://mock"),
        refused(),
        Arc::new(ParkingClock::new()),
        RailsConfig::default(),
    );
    assert_eq!(
        daemon
            .route_for("stash", &json!({ "league": "50% Off #2", "id": "a?b" }))
            .unwrap()
            .1,
        "http://mock/stash/50%25%20Off%20%232/a%3Fb"
    );
    assert_eq!(
        daemon
            .route_for("character", &json!({ "name": "Ünïcode_Exile" }))
            .unwrap()
            .1,
        "http://mock/character/%C3%9Cn%C3%AFcode_Exile"
    );
    for (kind, params) in [
        ("character", json!({ "name": "../../account/leagues?x=" })),
        ("stashes", json!({ "league": ".." })),
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": "\t.." }),
        ),
    ] {
        assert_eq!(daemon.route_for(kind, &params), None, "{kind} {params}");
    }
    for league in [
        "..;",
        ";..",
        "..;x=1",
        ".;",
        ";",
        ";Standard",
        ".. .",
        "...",
        " ",
        " .. ",
    ] {
        let params = json!({ "league": league });
        assert_eq!(daemon.route_for("stashes", &params), None, "{params}");
    }
    let at_bound = json!({ "league": "a".repeat(SEGMENT_MAX_BYTES) });
    assert!(
        daemon.route_for("stashes", &at_bound).is_some(),
        "a league at the bound renders"
    );
    for (kind, params) in [
        (
            "stashes",
            json!({ "league": "a".repeat(SEGMENT_MAX_BYTES + 1) }),
        ),
        (
            "character",
            json!({ "name": "é".repeat(SEGMENT_MAX_BYTES / 2 + 1) }),
        ),
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": "f".repeat(100_000) }),
        ),
    ] {
        let what = format!("{kind} of {} bytes", params.to_string().len());
        assert_eq!(daemon.route_for(kind, &params), None, "{what}");
    }
}

/// What a restored row's failure must say.
enum Said {
    /// It carries these words and none of the misleading causes given.
    Carries(&'static str, &'static [&'static str]),
    /// It is, word for word, the refusal a client's submit of the same
    /// kind, params and account is answered with, and it names the value
    /// refused (these words): a row that fails for a value names the
    /// value, which the equality alone would not hold if the door's own
    /// words omitted it.
    TheDoors(String),
}

/// C127, a row of the restored-rows table: a waiting row as an earlier
/// lifetime's `daemon.db` holds it (kind, params, account, submitter),
/// never having passed the client's door, the sessions it restores
/// beside, and what its failure says. Named for the test it replaced and
/// its case.
struct Restored {
    name: String,
    session: Session,
    kind: &'static str,
    params: Value,
    account: Option<&'static str>,
    submitted_by: &'static str,
    said: Said,
}

/// The restored-rows table's rows, written from the rows and the words of
/// the tests they replaced.
fn restored_rows() -> Vec<Restored> {
    let mut rows = Vec::new();
    // C127 (a row that renders no URL says why): the daemon's own work,
    // as a restored row or a child whose params came from a response, for
    // a live session whose admitted job would send at once.
    for (kind, params, said) in [
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": ".." }),
            "`sub` \"..\" is not one path segment",
        ),
        (
            "stash",
            json!({ "league": "..;", "id": "t1" }),
            "`league` \"..;\" is not one path segment",
        ),
        (
            "character",
            json!({ "name": "a/b" }),
            "`name` \"a/b\" is not one path segment",
        ),
        (
            "stashes",
            json!({ "league": 7 }),
            "`league` must be a string that is one path segment",
        ),
    ] {
        rows.push(Restored {
            name: format!("c127_a_row_that_renders_no_url_fails_naming_the_cause: {kind} {params}"),
            session: Session::Live,
            kind,
            params,
            account: Some(ALICE_ID),
            submitted_by: "daemon",
            said: Said::Carries(said, &["needs an id", "needs a name", "unrenderable realm"]),
        });
    }
    // C127 (a row that renders no URL spends no token): every kind whose
    // path params can render no URL past the daemon's own submit, on a
    // session whose refresh is due, so a handler that authenticates first
    // would send a refresh. Not here: `leagues` and `profile` always
    // render, and `characters` renders none only for a realm the daemon's
    // own submit refuses (the row after these).
    for (kind, params, said) in [
        (
            "stash",
            json!({ "league": "Standard", "id": "t1", "sub": ".." }),
            "`sub` \"..\" is not one path segment",
        ),
        (
            "character",
            json!({ "name": "a/b" }),
            "`name` \"a/b\" is not one path segment",
        ),
        (
            "stashes",
            json!({ "league": 7 }),
            "`league` must be a string that is one path segment",
        ),
    ] {
        rows.push(Restored {
            name: format!(
                "c127_a_row_that_renders_no_url_fails_before_any_refresh: {kind} {params}"
            ),
            session: Session::RefreshDue,
            kind,
            params,
            account: Some(TEST_ID),
            submitted_by: "daemon",
            said: Said::Carries(said, &[]),
        });
    }
    // The same, for `characters`: its one no-URL case is a realm the
    // daemon's own submit refuses, which a restored row never met.
    rows.push(Restored {
        name: "c127_a_characters_row_that_renders_no_url_fails_before_any_refresh".into(),
        session: Session::RefreshDue,
        kind: "characters",
        params: json!({ "realm": "nope" }),
        account: Some(TEST_ID),
        submitted_by: "daemon",
        said: Said::TheDoors("nope".into()),
    });
    // C127 (one bound on `sleep`): a restored sleep whose `seconds` the
    // door would refuse fails in the door's own words rather than run a
    // default: a string `seconds` once slept 3 s.
    for seconds in [json!("1"), json!(true), json!(-1), json!(3601)] {
        rows.push(Restored {
            name: format!(
                "c127_a_restored_sleep_the_door_would_refuse_fails_in_its_words: sleep {seconds}"
            ),
            session: Session::None,
            kind: "sleep",
            params: json!({ "seconds": seconds }),
            account: None,
            submitted_by: "client",
            said: Said::TheDoors(format!("not {seconds}")),
        });
    }
    rows
}

/// C127 and C6, the rows that never passed the client's door: each row
/// is seeded waiting into a `daemon.db` the scenario opened, which the
/// door's daemon restores as a start does (C6), its sessions beside it;
/// the dispatcher runs it, and it fails in the door's words: its
/// `Result` carries the row's words, or equals the refusal a client's
/// submit of the same kind, params and account is answered with. Once
/// the runtime has settled, the account server's record and the journal
/// are empty: nothing was sent for it, no refresh among it. A restored
/// row is a persisted input, trusted as the daemon trusts it.
#[test]
fn c127_rows_that_never_passed_the_door_fail_in_its_words() {
    for row in restored_rows() {
        let Restored {
            name,
            session,
            kind,
            params,
            account,
            submitted_by,
            said,
        } = row;
        let dir = TestPath::dir();
        let db = JobDb::open(&daemon_db_path(&dir)).unwrap();
        db.upsert(&JobRow {
            id: 1,
            kind: kind.into(),
            state: "waiting".into(),
            priority: 0,
            submitted_by: submitted_by.into(),
            parent: None,
            retries: 0,
            account: account.map(str::to_string),
            params: params.clone(),
            outcome: None,
            deferred: None,
            cancel_requested: false,
            submitted_at: 0,
            updated_at: 0,
            started_at: None,
            finished_at: None,
        })
        .unwrap();
        let clock = Arc::new(ParkingClock::new());
        let sessions = session.on(&clock);
        let name = &name;
        Door::open(
            Server::Account(NO_HOLD),
            clock,
            Arc::new(RecordingCredentialStore::default()),
        )
        .sessions(sessions)
        .jobs_db(db)
        .restore_jobs(Retention::default())
        .run(|mut door| async move {
            let (job, outcome) = door.await_terminal(1).await;
            assert_eq!(job.state, JobState::Failed, "{name}: {outcome:?}");
            let Outcome::Failure {
                error,
                kind: Some(FailureKind::Internal),
                ..
            } = &outcome
            else {
                panic!("{name}: {outcome:?}")
            };
            match said {
                Said::Carries(said, wrong) => {
                    assert!(error.contains(said), "{name}: says {said:?}: {error}");
                    for wrong in wrong {
                        assert!(
                            !error.contains(wrong),
                            "{name}: a misleading cause: {error}"
                        );
                    }
                }
                Said::TheDoors(value) => {
                    let submit = submit_of(kind, params, 0, "client", account);
                    let answer = door.request(submit).await;
                    let refusal = assert_refused(answer, name, ErrorKind::Refused, &[], &[]);
                    assert_eq!(error, &refusal, "{name}: the failure is the door's words");
                    assert!(error.contains(&value), "{name}: names {value:?}: {error}");
                }
            }
            door.settle().await;
            assert!(door.sent().is_empty(), "{name}: nothing reached the wire");
            assert!(door.journal().is_empty(), "{name}: nothing was journaled");
            door.finish().await;
        });
    }
}
/// C127 (no legitimate value is refused or changed): realistic league,
/// character, stash and substash values on every realm a family takes,
/// each run through `route_for` and then `url::Url::parse` (what reqwest
/// does with the string), map to exactly these wire paths. A guard: it
/// holds before and after any tightening of the segment rule.
#[test]
fn c127_legitimate_values_render_to_these_wire_paths() {
    let (daemon, _) = test_daemon_with(
        Boundary::Function,
        Provider::mock("https://api.pathofexile.com"),
        refused(),
        Arc::new(ParkingClock::new()),
        RailsConfig::default(),
    );
    let table = [
        (
            "stashes",
            json!({ "league": "Standard" }),
            "/stash/Standard",
        ),
        (
            "stashes",
            json!({ "league": "Hardcore" }),
            "/stash/Hardcore",
        ),
        ("stashes", json!({}), "/stash/Standard"),
        (
            "stashes",
            json!({ "league": "Phrecia 2.0" }),
            "/stash/Phrecia%202.0",
        ),
        (
            "stashes",
            json!({ "league": "SSF Standard" }),
            "/stash/SSF%20Standard",
        ),
        (
            "stashes",
            json!({ "league": "HC SSF Settlers of Kalguur" }),
            "/stash/HC%20SSF%20Settlers%20of%20Kalguur",
        ),
        (
            "stashes",
            json!({ "league": "My League (PL12345)" }),
            "/stash/My%20League%20(PL12345)",
        ),
        (
            "stashes",
            json!({ "league": "Event #2" }),
            "/stash/Event%20%232",
        ),
        (
            "stashes",
            json!({ "league": "Standard", "realm": "xbox" }),
            "/stash/xbox/Standard",
        ),
        (
            "stash",
            json!({ "league": "Standard", "id": "0a1b2c3d4e" }),
            "/stash/Standard/0a1b2c3d4e",
        ),
        (
            "stash",
            json!({ "league": "Phrecia 2.0", "id": "0a1b2c3d4e", "sub": "f9e8d7c6b5", "deep": false }),
            "/stash/Phrecia%202.0/0a1b2c3d4e/f9e8d7c6b5",
        ),
        (
            "stash",
            json!({ "league": "Hardcore", "id": "0a1b2c3d4e", "realm": "xbox" }),
            "/stash/xbox/Hardcore/0a1b2c3d4e",
        ),
        ("characters", json!({}), "/character"),
        ("characters", json!({ "realm": "poe2" }), "/character/poe2"),
        ("characters", json!({ "realm": "xbox" }), "/character/xbox"),
        (
            "character",
            json!({ "name": "Éowyn_Tempête" }),
            "/character/%C3%89owyn_Temp%C3%AAte",
        ),
        (
            "character",
            json!({ "name": "Søren_the_Exile", "realm": "poe2" }),
            "/character/poe2/S%C3%B8ren_the_Exile",
        ),
        (
            "character",
            json!({ "name": "Witch_HC", "realm": "xbox" }),
            "/character/xbox/Witch_HC",
        ),
    ];
    for (kind, params, path) in table {
        let what = format!("{kind} {params}");
        assert_eq!(admit_segments(kind, &params), Ok(()), "{what} is admitted");
        let (_, rendered) = daemon
            .route_for(kind, &params)
            .unwrap_or_else(|| panic!("{what} rendered no URL"));
        let wire = url::Url::parse(&rendered).unwrap();
        assert_eq!(wire.host_str(), Some("api.pathofexile.com"), "{what}");
        assert_eq!(wire.query(), None, "{what}");
        assert_eq!(wire.fragment(), None, "{what}");
        assert_eq!(wire.path(), path, "{what}");
        assert_eq!(wire.as_str(), rendered, "{what}: the parse changed nothing");
    }
}

/// C127 (one list of the kinds a client may submit): every kind the
/// protocol names, the list each frontend prints and the refusal above
/// lists, is a row of the daemon's table, so none is refused as unknown
/// in the words that name it; and every row is a kind a list names, so
/// no kind is the daemon's own (C223: a route's opening HEAD is no job).
/// A component test: a table, no daemon built.
#[test]
fn c127_every_kind_the_protocol_names_is_a_row_of_the_table() {
    use acquisition_protocol::job::CLIENT_KINDS;
    for kind in CLIENT_KINDS.iter().chain(MOCK_ONLY_KINDS) {
        assert!(
            KINDS.iter().any(|row| row.kind == *kind),
            "{kind} is listed and not run"
        );
    }
    for row in KINDS {
        assert!(
            CLIENT_KINDS.contains(&row.kind) || MOCK_ONLY_KINDS.contains(&row.kind),
            "{} is run and listed nowhere",
            row.kind
        );
    }
}

/// C47: an answer that cannot be serialized is answered, not a panic in
/// the connection's task: the writer puts the protocol's `internal`
/// refusal on the line in its place, one frame a client reads as an
/// `error` of kind `internal`, and a write after it is a frame of its
/// own, so the connection carries on. A component test of the writer: no
/// request's answer fails to serialize today, so no request reaches the
/// fallback.
#[tokio::test]
async fn a_response_that_cannot_be_serialized_is_answered_internal() {
    use crate::daemon::server::write_line;
    struct Unserializable;
    impl serde::Serialize for Unserializable {
        fn serialize<S: serde::Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(serde::ser::Error::custom("a value with no JSON form"))
        }
    }
    let mut wire = Vec::new();
    write_line(&mut wire, &Unserializable).await.unwrap();
    write_line(&mut wire, &Response::ResyncRequired { missed: 1 })
        .await
        .unwrap();
    let text = String::from_utf8(wire).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    match serde_json::from_str::<Response>(lines[0]).unwrap() {
        Response::Error { kind, message } => {
            assert_eq!(kind, ErrorKind::Internal, "{message}");
            assert!(message.contains("could not serialize"), "{message}");
        }
        other => panic!("the fallback reads as {other:?}"),
    }
    assert!(
        matches!(
            serde_json::from_str::<Response>(lines[1]).unwrap(),
            Response::ResyncRequired { missed: 1 }
        ),
        "the next frame is intact: {}",
        lines[1]
    );
}

/// C166 (an answer fits its frame; retired, its rule and reason at
/// `list.rs`): an answer whose line would pass the frame bound is never
/// written: the writer puts the protocol's `internal` refusal in its
/// place, which says it was too large and that the connection stays, and
/// the next frame is a frame of its own. A component test of the writer
/// at a bound of 100 bytes: a line of exactly the bound is written as it
/// is, one byte more is answered in the refusal's place.
#[tokio::test]
async fn c166_an_answer_past_the_frame_bound_is_answered_internal() {
    use crate::daemon::server::write_line_within;
    const BOUND: usize = 100;
    // {"resp":"error","kind":"refused","message":"…"} is 46 bytes and
    // the message
    let answer = |message_bytes: usize| Response::Error {
        kind: ErrorKind::Refused,
        message: "m".repeat(message_bytes),
    };
    assert_eq!(serde_json::to_string(&answer(54)).unwrap().len(), BOUND);
    let mut wire = Vec::new();
    write_line_within(&mut wire, &answer(54), BOUND)
        .await
        .unwrap();
    write_line_within(&mut wire, &answer(55), BOUND)
        .await
        .unwrap();
    write_line_within(&mut wire, &Response::ResyncRequired { missed: 1 }, BOUND)
        .await
        .unwrap();
    let text = String::from_utf8(wire).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert_eq!(
        lines[0],
        serde_json::to_string(&answer(54)).unwrap(),
        "the bound is a frame"
    );
    match serde_json::from_str::<Response>(lines[1]).unwrap() {
        Response::Error { kind, message } => {
            assert_eq!(kind, ErrorKind::Internal, "{message}");
            assert!(message.contains("too large to send"), "{message}");
            assert!(message.contains("the connection stays open"), "{message}");
        }
        other => panic!("the answer past the bound reads as {other:?}"),
    }
    assert!(
        matches!(
            serde_json::from_str::<Response>(lines[2]).unwrap(),
            Response::ResyncRequired { missed: 1 }
        ),
        "the next frame is intact: {}",
        lines[2]
    );
}

// ---- persistence (C6) ------------------------------------------------
//
// C6 (the job queue persists; retired, its reason is this comment): a
// `jobs` table in a per-daemon `daemon.db`, written at every state change
// and read back at start. Memory is the source of truth for live trees
// and the table their mirror; a tree whose parent has concluded and whose
// every row is persisted may leave memory, and the table answers for it;
// a child stays until its parent concludes (`evict.rs`). Ids never run
// ahead of disk; a daemon that cannot open the table refuses to start
// (the CLI's `tests/world.rs`); a failed queue write is sticky, the
// restore's delete too. One daemon per world holds the world lock (C83).
// The queue was the one thing a restart lost once results moved to the
// store, and a daemon's memory holds its work, not its lifetime.

/// A harness daemon on a file-backed `daemon.db` (test daemons default
/// to a throwaway in-memory one), restored from it like `run` does.
fn persisting_daemon(db_path: &std::path::Path) -> (Arc<Daemon>, TestPath) {
    let (mut daemon, log_path) =
        test_daemon(Boundary::Function, refused(), Arc::new(ParkingClock::new()));
    Arc::get_mut(&mut daemon).unwrap().jobs_db = Mutex::new(JobDb::open(db_path).unwrap());
    daemon.restore_jobs(Retention::default()).unwrap();
    (daemon, log_path)
}

/// Make every later statement on the daemon's queue fail: the table is
/// dropped through a second connection to the same file, as a neighbour
/// corrupting `daemon.db` under a running daemon would, so the
/// queue-failure handling meets a real failure and the store crate needs
/// no test-only door (a test-only feature, unified into `--all-targets`
/// builds, would give every binary two forms).
fn break_queue(db: &std::path::Path) {
    rusqlite::Connection::open(db)
        .unwrap()
        .execute_batch("DROP TABLE jobs")
        .unwrap();
}

/// C210, what an earlier build filed under a name is not read: a job an
/// earlier build queued under its account's name fails at the restore,
/// saying to submit it again, and nothing is sent for it. The queue is a
/// staged input beside an account index that holds the account by its
/// id: one job of the account under its name, as an earlier build wrote
/// it; one under its id; one that names no account. The first fails
/// where it stands, its words the way on; the others restore as C6
/// says. Through the door, the restore held unlanded so the dispatcher
/// runs nothing restored; the failure is on disk once the run is over.
#[test]
fn c210_a_job_queued_under_its_accounts_name_fails_at_the_restore() {
    let dir = TestPath::dir();
    Index::load(&dir)
        .unwrap()
        .record_login("A#1", "u-a", false, 1)
        .unwrap();
    let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
    let row = |id: u64, kind: &str, account: Option<&str>| JobRow {
        id,
        kind: kind.into(),
        state: "waiting".into(),
        priority: 0,
        submitted_by: "t".into(),
        parent: None,
        retries: 0,
        account: account.map(str::to_string),
        params: json!({ "realm": "pc", "league": "Standard", "seconds": 0.01 }),
        outcome: None,
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    };
    seed.upsert(&row(1, "stashes", Some("A#1"))).unwrap();
    seed.upsert(&row(2, "stashes", Some("u-a"))).unwrap();
    seed.upsert(&row(3, "sleep", None)).unwrap();
    drop(seed);
    queue_door(&dir)
        .store_dir(dir.to_path_buf())
        .restore_jobs(Retention::default())
        .restore_landed(false)
        .run(|mut door| async move {
            let states: Vec<(JobId, JobState)> = listed(&mut door)
                .await
                .iter()
                .map(|j| (j.id, j.state))
                .collect();
            assert_eq!(
                states,
                [
                    (1, JobState::Failed),
                    (2, JobState::Waiting),
                    (3, JobState::Waiting)
                ],
                "the job under a name fails; the rest restore"
            );
            let (info, outcome) = door.await_terminal(1).await;
            assert_eq!(info.account.as_deref(), Some("A#1"));
            let Outcome::Failure {
                error,
                kind: Some(FailureKind::Interrupted),
                ..
            } = outcome
            else {
                panic!("the job under a name did not fail: {outcome:?}")
            };
            for words in ["queued under its account's name", "submit it again"] {
                assert!(error.contains(words), "lacks {words:?}: {error}");
            }
            assert!(door.sent().is_empty(), "the server was reached");
            assert!(door.journal().is_empty(), "{:?}", door.journal());
            door.finish().await;
        });
    let state = |id| on_disk(&dir, id).expect("the row").job.state;
    assert_eq!(state(1), "failed", "the failure is on disk");
    assert_eq!(state(2), "waiting");
}

/// A door on the `daemon.db` under `dir`, as a start opens it: the
/// account server holding nothing, one empty session, the queue file
/// the scenario's own, which it may break (`break_queue`), seed behind
/// the daemon, or read as an observer once the run is over (C45).
fn queue_door(dir: &std::path::Path) -> DoorBuilder {
    Door::open(
        Server::Account(NO_HOLD),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .jobs_db(JobDb::open(&daemon_db_path(dir)).unwrap())
}

/// The refusal a request is answered with: its kind and its words.
fn refusal_of(answer: Response, what: &str) -> (ErrorKind, String) {
    match answer {
        Response::Error { kind, message } => (kind, message),
        other => panic!("{what} answered {other:?}"),
    }
}

/// C6: the queue and its results survive a restart: a finished job's
/// result is answered by the next lifetime, a running job is re-queued,
/// a waiting one keeps its reprioritisation, ids continue, and a third
/// lifetime has nothing to restore. A component test: three lifetimes in
/// one test, the second's Running fabricated under `shared` as `process`
/// writes it, which no door of one lifetime reaches. The jobs the second
/// lifetime runs sleep zero seconds: a sleep is on the daemon's clock
/// (C160), which nothing moves in a component test.
#[tokio::test]
async fn the_queue_and_results_survive_a_daemon_restart() {
    let db = test_db_path();
    // Lifetime 1: one job finished, one running, one waiting. No
    // dispatcher runs — the running state is written the way
    // `process` writes it — so nothing of this lifetime survives the
    // drop to write behind lifetime 2's back.
    let (daemon, log1) = persisting_daemon(&db);
    let done = daemon
        .submit(
            "sleep".into(),
            json!({ "seconds": 0.01 }),
            0,
            "a".into(),
            None,
        )
        .unwrap();
    daemon.start_and_finish(
        done,
        Outcome::Success {
            payload: json!({ "slept_seconds": 0.01 }),
        },
    );
    let running = daemon
        .submit(
            "sleep".into(),
            json!({ "seconds": 0.0 }),
            2,
            "b".into(),
            None,
        )
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        let entry = s.jobs.get_mut(&running).unwrap();
        entry.start(daemon.unix_now());
        daemon.persist(entry);
    }
    let waiting = daemon
        .submit(
            "sleep".into(),
            json!({ "seconds": 0.0 }),
            1,
            "c".into(),
            None,
        )
        .unwrap();
    daemon.set_priority(waiting, 5).unwrap();
    drop(daemon);

    // Lifetime 2: the running job is re-queued, the waiting one kept
    // with its reprioritization, ids continue, and the finished job's
    // result is still answerable over the protocol.
    let (daemon, log2) = persisting_daemon(&db);
    let jobs = daemon.shared.lock().unwrap().list(&daemon);
    let summary: Vec<(JobId, JobState, Priority)> =
        jobs.iter().map(|j| (j.id, j.state, j.priority)).collect();
    assert_eq!(
        summary,
        [
            (running, JobState::Waiting, 2),
            (waiting, JobState::Waiting, 5)
        ],
        "open jobs come back; terminal ones stay in the table"
    );
    assert_eq!(jobs[0].submitted_by, "b", "every field rides along");
    let fresh = daemon
        .submit(
            "sleep".into(),
            json!({ "seconds": 0.0 }),
            0,
            "d".into(),
            None,
        )
        .unwrap();
    assert_eq!(fresh, waiting + 1, "ids continue across the restart");
    match daemon
        .handle_request(Request::Result { id: done }, &mut None)
        .await
    {
        Response::Result {
            outcome: Outcome::Success { payload },
            ..
        } => {
            assert_eq!(payload["slept_seconds"], json!(0.01))
        }
        other => panic!("previous lifetime's result not served: {other:?}"),
    }
    match daemon
        .handle_request(Request::Result { id: 999 }, &mut None)
        .await
    {
        Response::Error { message, .. } => assert_eq!(message, "no job 999"),
        other => panic!("{other:?}"),
    }

    let dispatcher = tokio::spawn(daemon.clone().dispatcher());
    for id in [running, waiting, fresh] {
        let (info, _) = wait_terminal(&daemon, id).await;
        assert_eq!(info.state, JobState::Done, "job {id} runs to completion");
    }
    dispatcher.abort();
    // Lifetime 3 has nothing to restore.
    drop(daemon);
    let (daemon, log3) = persisting_daemon(&db);
    assert!(daemon.shared.lock().unwrap().jobs.is_empty());
    for p in [log1, log2, log3] {
        finish_harness(None, &p);
    }
}

/// C7: a job's params travel on `JobInfo` as submitted: the same JSON
/// value with its object keys in the order they were sent, at every
/// level, as `list` and `status` answer it and as the next lifetime
/// restores it from the ledger. `sleep` reads only `seconds`, so the keys
/// around it stand for keys the kind does not know. `Value`'s `==` ignores
/// key order, so each side is also compared as its serialized text. This
/// is also what fails if the workspace's `serde_json` drops
/// `preserve_order`, which holds that order.
#[tokio::test]
async fn c7_params_read_back_from_list_status_and_the_restored_ledger_as_submitted() {
    let db = test_db_path();
    let sent = json!({
        "zulu": { "yankee": [ { "x": 1, "b": null }, 3, [ { "q": true, "a": "s" } ] ], "alpha": 0.5 },
        "seconds": 0.0,
        "mike": "m",
        "alpha": { "z": 1, "m": { "k": "v", "c": [] }, "a": 2 },
    });
    let as_text = |v: &Value| serde_json::to_string(v).unwrap();
    let check = |what: &str, got: &Value| {
        assert_eq!(got, &sent, "{what}: equal as JSON");
        assert_eq!(as_text(got), as_text(&sent), "{what}: keys in order");
    };

    let (daemon, log1) = persisting_daemon(&db);
    let id = submitted(
        daemon
            .handle_request(
                submit_of("sleep", sent.clone(), 0, "client", None),
                &mut None,
            )
            .await,
        "a sleep with keys the kind does not know",
    );
    let listed = daemon.shared.lock().unwrap().list(&daemon);
    check("list", &listed[0].params);
    match daemon
        .handle_request(Request::Status { id }, &mut None)
        .await
    {
        Response::Status { job } => check("status", &job.params),
        other => panic!("status answered {other:?}"),
    }
    drop(daemon);

    let (daemon, log2) = persisting_daemon(&db);
    let restored = daemon.shared.lock().unwrap().list(&daemon);
    check("list after the restore", &restored[0].params);
    match daemon
        .handle_request(Request::Status { id }, &mut None)
        .await
    {
        Response::Status { job } => check("status after the restore", &job.params),
        other => panic!("status answered {other:?}"),
    }
    for p in [log1, log2] {
        finish_harness(None, &p);
    }
}

/// C225 with C223, the kill no restore can tell from a wait: a daemon
/// killed while a job's route's HEAD was out leaves the row waiting, and
/// the next lifetime sends it as any waiting job, its HEAD first. The
/// row is seeded as that kill leaves it.
#[test]
fn c225_a_row_left_waiting_by_a_kill_during_its_head_is_sent_head_first() {
    let dir = TestPath::dir();
    let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
    seed.upsert(&JobRow {
        id: 1,
        kind: "fetch".into(),
        state: "waiting".into(),
        priority: 0,
        submitted_by: "t".into(),
        parent: None,
        retries: 0,
        account: None,
        params: json!({}),
        outcome: None,
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    })
    .unwrap();
    drop(seed);
    let script = vec![
        ScriptedResponse::full("HEAD", "204 No Content", None, ""),
        ScriptedResponse::full("GET", "200 OK", None, "{}"),
    ];
    Door::open(
        Server::Script(script),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .jobs_db(JobDb::open(&daemon_db_path(&dir)).unwrap())
    .restore_jobs(Retention::default())
    .run(|mut door| async move {
        let (job, outcome) = door.await_terminal(1).await;
        assert_eq!(job.state, JobState::Done, "{outcome:?}");
        assert_eq!(door.journal_methods(), ["HEAD", "GET"]);
        door.finish().await;
    });
}

/// C50 (the fetch belongs to its login's lifetime): a login's profile
/// fetch the last lifetime left waiting (a stop that landed after GGG
/// answered the code exchange) fails at restore, in words that name
/// the lost login and send the user to log in again, and nothing is sent
/// for it. The account's session restores with a refresh token and no
/// access token, so a replay would cost a token POST and a GET with no
/// one waiting. The same fetch a frontend submitted, waiting beside it,
/// still replays: one POST and one GET reach the wire, the account
/// server's, and the journal matches them; after the run, an observer
/// reads both rows' ends on disk.
#[test]
fn c50_a_lost_logins_profile_fetch_fails_at_restore_and_sends_nothing() {
    let dir = TestPath::dir();
    let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
    let waiting_profile = |id: JobId, submitted_by: &str| JobRow {
        id,
        kind: "profile".into(),
        state: "waiting".into(),
        priority: 0,
        submitted_by: submitted_by.into(),
        parent: None,
        retries: 0,
        account: Some(TEST_ID.into()),
        params: json!({}),
        outcome: None,
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    };
    seed.upsert(&waiting_profile(1, "daemon")).unwrap();
    seed.upsert(&waiting_profile(2, "cli:1")).unwrap();
    drop(seed);
    queue_door(&dir)
        .sessions(logged_in_sessions())
        .restore_jobs(Retention::default())
        .run(|mut door| async move {
            let (login, outcome) = door.await_terminal(1).await;
            assert_eq!(login.state, JobState::Failed, "{outcome:?}");
            let Outcome::Failure {
                error,
                kind: Some(FailureKind::NotLoggedIn),
                ..
            } = &outcome
            else {
                panic!("{outcome:?}")
            };
            assert!(
                error.contains("login") && error.contains("log in again") && !error.contains('1'),
                "the failure names the lost login and the remedy, no id: {error}"
            );
            let (client, outcome) = door.await_terminal(2).await;
            assert_eq!(client.state, JobState::Done, "{outcome:?}");
            let wire = door.sent();
            assert_eq!(
                wire,
                [sent("test-user", "POST"), sent("test-user", "GET")],
                "the frontend's fetch replays; the lost login's sends nothing"
            );
            assert_eq!(door.journal_methods(), wire_methods_of(&wire));
            door.finish().await;
        });
    let state = |id| on_disk(&dir, id).expect("the row").job.state;
    assert_eq!(state(1), "failed", "the failure is on disk");
    assert_eq!(
        state(2),
        "done",
        "the wire's two sends are the frontend's fetch"
    );
}

/// C6 and C225, the restore: a running job that was asked to cancel
/// concludes cancelled; a running job that sends, on a route excused
/// from its HEAD or not, had its request started, so it fails as
/// interrupted and is never sent again, where a running job that sends
/// nothing waits to run again; an apply
/// whose last child finished before the daemon died finishes with its
/// held result; and an apply caught mid-fan-out holds for its waiting
/// child, finishing as interrupted, never success (the full child set is
/// unknown), with its children's tally, once that child ends. Its
/// finished child, loaded with it and kept in memory without its
/// outcome, gives its own result while the apply still runs, read from
/// the table. Ids continue past the restored rows. Read through `List`,
/// `Result`, a cancel and a submit, the restore held unlanded so the
/// dispatcher runs nothing restored.
#[test]
fn c225_a_restore_fails_a_running_send_and_finishes_a_parent_whose_children_are_done() {
    let dir = TestPath::dir();
    let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
    let row = |id: u64, kind: &str, state: &str, parent: Option<u64>| JobRow {
        id,
        kind: kind.into(),
        state: state.into(),
        priority: 0,
        submitted_by: "t".into(),
        parent,
        retries: 0,
        account: Some("A#1".into()),
        params: json!({ "route": "fetch@A#1", "league": "Standard" }),
        outcome: (state == "done").then(|| json!({ "outcome": "success", "payload": {} })),
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    };
    // An apply whose last child finished just before the daemon
    // died: its own result is held, deferred.
    let mut parent = row(1, "apply", "running", None);
    parent.deferred = Some(json!({ "outcome": "success", "payload": { "tabs_listed": 1 } }));
    seed.upsert(&parent).unwrap();
    seed.upsert(&row(2, "stash", "done", Some(1))).unwrap();
    // A running job that was asked to cancel: it never ran again.
    let mut cancelling = row(4, "sleep", "running", None);
    cancelling.cancel_requested = true;
    seed.upsert(&cancelling).unwrap();
    // C225: running, so its request had started: on a route opened by
    // a HEAD, and on one excused from it.
    let mut tab = row(3, "stash", "running", None);
    tab.params = json!({ "league": "Standard", "id": "tab-3" });
    seed.upsert(&tab).unwrap();
    seed.upsert(&row(5, "leagues", "running", None)).unwrap();
    // C225: a job that sends nothing runs again.
    seed.upsert(&row(9, "sleep", "running", None)).unwrap();
    // Mid-fan-out: children submitted, held result not yet
    // written. Re-running would duplicate the children.
    seed.upsert(&row(6, "apply", "running", None)).unwrap();
    seed.upsert(&row(7, "stash", "waiting", Some(6))).unwrap();
    // its child that finished, with a body of its own
    let mut landed = row(8, "stash", "done", Some(6));
    landed.outcome =
        Some(json!({ "outcome": "success", "payload": { "stash": { "id": "tab-8" } } }));
    seed.upsert(&landed).unwrap();
    drop(seed);
    queue_door(&dir)
        .restore_jobs(Retention::default())
        .restore_landed(false)
        .run(|mut door| async move {
            let states: Vec<(JobId, JobState)> = listed(&mut door)
                .await
                .iter()
                .map(|j| (j.id, j.state))
                .collect();
            assert_eq!(
                states,
                [
                    (1, JobState::Done),
                    (2, JobState::Done),
                    (3, JobState::Failed),
                    (4, JobState::Cancelled),
                    (5, JobState::Failed),
                    (6, JobState::Running),
                    (7, JobState::Waiting),
                    (8, JobState::Done),
                    (9, JobState::Waiting)
                ],
                "a running send fails; a mid-fan-out parent holds for its children"
            );
            // C165: the rows record no start, as schema v1 wrote them,
            // and a parent the restore persists still running, its result
            // held or its children waiting, never ran again: none is
            // invented
            for job in listed(&mut door).await {
                if [1, 6].contains(&job.id) {
                    assert_eq!(job.times.started_at, None, "{job:?}");
                }
            }
            for sent in [3, 5] {
                let (_, outcome) = door.await_terminal(sent).await;
                let Outcome::Failure {
                    error,
                    kind: Some(FailureKind::Interrupted),
                    ..
                } = outcome
                else {
                    panic!("job {sent}, found running, did not fail: {outcome:?}")
                };
                assert!(
                    error
                        .contains("GGG may have answered it, so the daemon does not send it again"),
                    "{error}"
                );
            }
            let (_, outcome) = door.await_terminal(1).await;
            let Outcome::Success { payload } = outcome else {
                panic!("parent did not finish with its held result: {outcome:?}")
            };
            assert_eq!(payload["tabs_listed"], json!(1));
            assert_eq!(payload["children"]["done"], json!(1));
            // The held parent's finished child, its tree still running,
            // gives its result from the table.
            match door.request(Request::Status { id: 6 }).await {
                Response::Status { job } => assert_eq!(job.state, JobState::Running),
                other => panic!("job 6's status answered {other:?}"),
            }
            match door.request(Request::Result { id: 8 }).await {
                Response::Result {
                    outcome: Outcome::Success { payload },
                    ..
                } => assert_eq!(payload, json!({ "stash": { "id": "tab-8" } })),
                other => panic!("job 8's result answered {other:?}"),
            }
            // The held parent finishes when its remaining child does — as
            // interrupted, never success: the full child set is unknown.
            match door.request(Request::Cancel { id: 7 }).await {
                Response::Ack { .. } => {}
                other => panic!("the cancel of job 7 answered {other:?}"),
            }
            let (_, outcome) = door.await_terminal(6).await;
            let Outcome::Failure {
                error, children, ..
            } = outcome
            else {
                panic!("held parent must finish as interrupted, not success: {outcome:?}")
            };
            assert!(error.contains("mid fan-out"), "{error}");
            // C23 (retired, its rule and reason in `parents.rs`'s module
            // doc): the deferred failure keeps its message and gains the
            // tally.
            assert_eq!(
                children,
                Some(Children {
                    done: 1,
                    failed: 0,
                    cancelled: 1,
                    failed_ids: vec![],
                    ..Children::default()
                }),
                "the interrupted parent carries its children's tally as a field"
            );
            let next = submit_of("sleep", json!({}), 0, "client", None);
            assert_eq!(
                submitted(door.request(next).await, "a sleep after the restore"),
                10,
                "ids continue past the restored rows"
            );
            door.finish().await;
        });
}
/// C47 (a row is input): a held result is kept only on a running row,
/// the one state this daemon writes one in, and a row that carries one in
/// any other state is restored without it. Two persisted trees.
///
/// A finished parent whose row carries a held result: a running root
/// holding its own success, a done intermediate parent under it whose row
/// also carries one, a waiting grandchild under that, and the root's own
/// waiting child, which sleeps a minute so the root still runs when the
/// grandchild ends. The restore keeps the done parent in memory under its
/// running root, its outcome on disk and no held result
/// (`Entry::from_row`, read first as a component); the grandchild runs
/// and ends, and its parent, already done, is not finished again; the
/// root's child ends, and the root finishes over its two children.
///
/// A waiting leaf whose row carries a held result, sleeping half a
/// minute, under a running root holding its own with another child
/// sleeping an hour, which keeps the leaf in memory once it ends. The
/// leaf starts, and a client cancels it while its worker runs. Read as a held result, it would tell the cancel that
/// no worker owns the leaf, and the cancel would end it at once with its
/// worker still to conclude; restored without one, the cancel is asked
/// of the worker, which honours it at the job's end: the leaf ends once,
/// cancelled, the outcome a client asks for when it cancels a job, and
/// the log says no job was asked to end again.
///
/// Through the door: each job's end and result read as a client reads
/// them, the daemon answering throughout.
#[test]
fn a_held_result_on_a_row_that_is_not_running_is_dropped_at_the_restore() {
    let dir = TestPath::dir();
    let held = |row: JobRow| JobRow {
        deferred: Some(json!({ "outcome": "success", "payload": { "held": true } })),
        ..row
    };
    let done_parent = held(JobRow {
        outcome: Some(json!({ "outcome": "success", "payload": { "ended": "once" } })),
        ..disk_row(2, "apply", "done", Some(1))
    });
    let (restored, _) = Entry::from_row(done_parent.clone()).expect("a state this daemon knows");
    assert!(
        restored.deferred().is_none(),
        "a finished row's held result is dropped at the restore"
    );
    let sleeping = |seconds: u64, row: JobRow| JobRow {
        params: json!({ "seconds": seconds }),
        ..row
    };
    {
        let seed = JobDb::open(&daemon_db_path(&dir)).unwrap();
        for row in [
            held(disk_row(1, "apply", "running", None)),
            done_parent,
            sleeping(0, disk_row(3, "sleep", "waiting", Some(2))),
            sleeping(60, disk_row(4, "sleep", "waiting", Some(1))),
            held(disk_row(11, "apply", "running", None)),
            held(sleeping(30, disk_row(12, "sleep", "waiting", Some(11)))),
            sleeping(3600, disk_row(13, "sleep", "waiting", Some(11))),
        ] {
            seed.upsert(&row).unwrap();
        }
    }
    queue_door(&dir)
        .restore_jobs(Retention::default())
        .run(|mut door| async move {
            door.await_job(12, |job| job.state == JobState::Running)
                .await;
            assert!(
                matches!(
                    door.request(Request::Cancel { id: 12 }).await,
                    Response::Ack { .. }
                ),
                "the cancel is acknowledged"
            );
            let (leaf, outcome) = door.await_terminal(12).await;
            assert_eq!(leaf.state, JobState::Cancelled, "{outcome:?}");
            assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}");
            match door.request(Request::Status { id: 11 }).await {
                Response::Status { job } => assert_eq!(job.state, JobState::Running),
                other => panic!("the leaf's root's status answered {other:?}"),
            }

            let (grandchild, outcome) = door.await_terminal(3).await;
            assert_eq!(grandchild.state, JobState::Done, "{outcome:?}");
            match door.request(Request::Status { id: 1 }).await {
                Response::Status { job } => assert_eq!(job.state, JobState::Running),
                other => panic!("the root's status answered {other:?}"),
            }
            let (parent, outcome) = door.await_terminal(2).await;
            assert_eq!(parent.state, JobState::Done);
            let Outcome::Success { payload } = outcome else {
                panic!("{outcome:?}")
            };
            assert_eq!(
                payload,
                json!({ "ended": "once" }),
                "the done parent's outcome as its row holds it"
            );
            let (root, outcome) = door.await_terminal(1).await;
            assert_eq!(root.state, JobState::Done, "{outcome:?}");
            let Outcome::Success { payload } = outcome else {
                panic!("{outcome:?}")
            };
            assert_eq!(payload["children"]["done"], json!(2), "{payload}");
            // a minute on, past the leaf's half-minute sleep, its root
            // still running: the leaf ended once, cancelled
            match door.request(Request::Status { id: 11 }).await {
                Response::Status { job } => assert_eq!(job.state, JobState::Running),
                other => panic!("the leaf's root's status answered {other:?}"),
            }
            match door.request(Request::Result { id: 12 }).await {
                Response::Result { outcome, .. } => {
                    assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}")
                }
                other => panic!("the leaf's result answered {other:?}"),
            }
            let log = door.log_text();
            assert!(!log.contains("asked to end again"), "{log}");
            door.finish().await;
        });
}

/// C6: a submit whose queue write fails rolls its id back, and a failed
/// queue dispatches nothing, its waiting job left unpicked. Its refusal,
/// `QueueFailed` saying the daemon refuses new jobs, is a row of
/// `c6_the_queue_file_failing_through_the_door`. A component test: the
/// rolled-back id and the empty pick have no boundary read (after the
/// break no submit is admitted to show the next id, and the job never
/// picked reads Waiting as one not yet picked does).
#[tokio::test]
async fn a_failed_queue_write_refuses_new_jobs_and_stops_dispatch() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
    daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    break_queue(&db);
    daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap_err();
    assert_eq!(
        daemon.shared.lock().unwrap().next_id,
        2,
        "the refused submit rolled its id back"
    );
    assert!(
        daemon.pass().started().is_empty(),
        "a failed queue dispatches nothing"
    );
    finish_harness(None, &log);
}

/// C6: a concluded tree leaves memory only when every row is
/// persisted, and a finished job's outcome only when its row was written
/// whole and no queue write has failed: after one, a row may say less
/// than memory. Another job's row is frozen and its writes fail, which
/// trips the sticky failure; the job then concludes, its own row's write
/// landing, and memory keeps it with its outcome. Once the table is
/// broken and could not answer, memory answers the job's result whole
/// through the request handler, a second end asked in between changing
/// nothing of it. A component test: the conclusions are
/// fabricated (`start_and_finish`), and what memory keeps has no
/// boundary read.
#[tokio::test]
async fn a_job_concluded_after_a_failed_queue_write_stays_in_memory() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
    let submit = || {
        daemon
            .submit("sleep".into(), json!({}), 0, "t".into(), None)
            .unwrap()
    };
    let (other, id) = (submit(), submit());
    freeze_queue_row(&db, other);
    daemon.start_and_finish(other, Outcome::Success { payload: json!({}) });
    assert!(
        daemon.queue_failed().is_some(),
        "the frozen row's write failed"
    );
    daemon.start_and_finish(
        id,
        Outcome::Success {
            payload: json!({ "slept_seconds": 0.5 }),
        },
    );
    let row = JobDb::open(&db).unwrap().get(id).unwrap().expect("its row");
    assert_eq!(row.state, "done", "the job's own write landed");
    let info = {
        let s = daemon.shared.lock().unwrap();
        let entry = s.jobs.get(&id).expect("memory still holds the job");
        assert!(entry.holds_outcome(), "and its outcome");
        entry.info().clone()
    };
    assert_eq!(info.state, JobState::Done, "concluded");
    assert!(info.times.finished_at.is_some(), "{info:?}");
    // a second end of it changes nothing of what memory holds
    daemon.finish(id, Outcome::Cancelled);
    break_queue(&db);
    let answer = daemon
        .handle_request(Request::Result { id }, &mut None)
        .await;
    let whole = Response::Result {
        id,
        outcome: Outcome::Success {
            payload: json!({ "slept_seconds": 0.5 }),
        },
        times: info.times,
    };
    assert_eq!(
        serde_json::to_value(answer).unwrap(),
        serde_json::to_value(whole).unwrap(),
        "the result, whole, from memory"
    );
    finish_harness(None, &log);
}

/// C6: an outcome with no JSON form is a queue write that failed, never
/// a row written without it and called landed: the sticky failure trips
/// before the table is reached, saying why, so the next submit is
/// refused; the row is what the last write that landed left (the start's,
/// running, with no outcome); and the outcome stays in memory, which
/// answers the result whole. A component test: no outcome a job makes
/// lacks a JSON form, so the test marks one (`Entry::unwritable`).
#[tokio::test]
async fn an_outcome_with_no_json_form_is_a_failed_queue_write() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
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
        .unwritable();
    daemon.start_and_finish(
        id,
        Outcome::Success {
            payload: json!({ "slept_seconds": 0.5 }),
        },
    );
    let failure = daemon.queue_failed().expect("the failed write is sticky");
    assert!(failure.contains("has no JSON form"), "{failure}");
    let refused = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap_err();
    assert_eq!(refused.kind, ErrorKind::QueueFailed, "{}", refused.message);
    let row = JobDb::open(&db).unwrap().get(id).unwrap().expect("the row");
    assert_eq!(
        (row.state.as_str(), row.outcome),
        ("running", None),
        "the start's write, the last that landed"
    );
    let info = daemon
        .shared
        .lock()
        .unwrap()
        .jobs
        .get(&id)
        .map(|e| e.info().clone());
    let info = info.expect("memory still holds the job");
    assert_eq!(info.state, JobState::Done);
    let answer = daemon
        .handle_request(Request::Result { id }, &mut None)
        .await;
    let whole = Response::Result {
        id,
        outcome: Outcome::Success {
            payload: json!({ "slept_seconds": 0.5 }),
        },
        times: info.times,
    };
    assert_eq!(
        serde_json::to_value(answer).unwrap(),
        serde_json::to_value(whole).unwrap(),
        "the result, whole, from memory"
    );
    finish_harness(None, &log);
}

/// A second end changes nothing, and nor does a write of a job whose
/// outcome is on disk alone: its first outcome and its row stand, nothing
/// is written, and the log says each, naming the job and what was
/// asked; no panic, as a queue row is the next lifetime's input
/// (C47). A finished child its live tree keeps in memory, its outcome on
/// disk, has its row frozen, so a write of it would fail and trip the
/// sticky failure; it is then ended again and its row written again, and
/// its result, read through the request handler, is the first, whole. A
/// component test: no path of the daemon ends an ended job or writes one
/// whose outcome is on disk, so the test asks for each itself.
#[tokio::test]
async fn a_second_end_and_a_second_write_change_nothing() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
    let parent = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    {
        let mut s = daemon.shared.lock().unwrap();
        let entry = s.jobs.get_mut(&parent).unwrap();
        entry.start(daemon.unix_now());
        assert!(daemon.persist(entry));
    }
    let child = daemon.submit_child(parent, "sleep", json!({})).unwrap();
    daemon.start_and_finish(
        child,
        Outcome::Success {
            payload: json!({ "ended": "once" }),
        },
    );
    let first = daemon
        .handle_request(Request::Result { id: child }, &mut None)
        .await;
    let Response::Result { outcome, .. } = &first else {
        panic!("{first:?}")
    };
    assert_eq!(
        serde_json::to_value(outcome).unwrap(),
        json!({ "outcome": "success", "payload": { "ended": "once" } }),
        "the first end's outcome"
    );
    freeze_queue_row(&db, child);
    daemon.finish(child, Outcome::Cancelled);
    {
        let mut s = daemon.shared.lock().unwrap();
        let entry = s.jobs.get_mut(&child).expect("its tree is live");
        assert!(!daemon.persist(entry), "no write landed");
    }
    assert_eq!(daemon.queue_failed(), None, "nothing was written");
    let again = daemon
        .handle_request(Request::Result { id: child }, &mut None)
        .await;
    assert_eq!(
        serde_json::to_value(again).unwrap(),
        serde_json::to_value(first).unwrap(),
        "the first result, whole"
    );
    let text = std::fs::read_to_string(&*log).unwrap();
    for line in [
        format!(
            "job {child} has ended done and was asked to end again as cancelled; nothing is \
             changed: its first outcome and its row stand"
        ),
        format!(
            "job {child} has ended done and a write of its row was asked for; nothing is \
             written: its first outcome and its row stand"
        ),
    ] {
        assert!(text.contains(&line), "{line}\n{text}");
    }
    finish_harness(None, &log);
}

/// Make every later write of job `id`'s row fail, the row left readable
/// and every other row writable: a trigger through a second connection to
/// the same file aborts a write over that id (the store writes a row as
/// `INSERT OR REPLACE`), so a state change the daemon persists for it
/// after this fails as [`break_queue`]'s do, and an observer still reads
/// the row as the last write that landed left it.
fn freeze_queue_row(db: &std::path::Path, id: JobId) {
    rusqlite::Connection::open(db)
        .unwrap()
        .execute_batch(&format!(
            "CREATE TRIGGER frozen BEFORE INSERT ON jobs \
             WHEN NEW.id = {id} \
             BEGIN SELECT RAISE(ABORT, 'frozen by the test'); END"
        ))
        .unwrap();
}

/// C225: a row that cannot be written running starts no send. A
/// `profile` job whose refresh is held at the server; its row is frozen
/// and the refresh released. The step that would hand off its GET asks
/// its turn to begin, the row's write fails, and nothing is handed off:
/// the wire holds the POST alone. The job is waiting in memory, as its
/// row says, with no start kept (C165), and the queue is failed (C6: the
/// next submit is refused).
#[test]
fn c225_a_row_that_cannot_be_written_running_starts_no_send() {
    let dir = TestPath::dir();
    let path = daemon_db_path(&dir);
    Door::open(
        Server::Account(("POST", "/token", 0)),
        Arc::new(ParkingClock::new()),
        Arc::new(RecordingCredentialStore::default()),
    )
    .sessions(two_accounts())
    .jobs_db(JobDb::open(&path).unwrap())
    .run(|mut door| async move {
        let (arrived, release) = door.held();
        let id = door.submit("profile", Some(TEST_ID)).await;
        tokio::time::timeout(HANG, arrived)
            .await
            .expect("the refresh reached the server")
            .unwrap();
        freeze_queue_row(&path, id);
        release.send(()).unwrap();
        door.settle().await;
        // The GET waits out the spacing behind the POST (C222), which
        // passes by the scenario's hand.
        door.advance(crate::ratelimit::SPACING);
        door.settle().await;
        let Response::Status { job } = door.request(Request::Status { id }).await else {
            panic!("job {id}'s status did not read")
        };
        assert_eq!(job.state, JobState::Waiting, "no start that did not happen");
        assert_eq!(job.times.started_at, None, "{job:?}");
        assert_eq!(
            door.journal_methods(),
            ["POST"],
            "the GET was never handed off"
        );
        assert!(
            door.log_text().contains("its start could not be recorded"),
            "the log says why: {}",
            door.log_text()
        );
        let (kind, message) = refusal_of(
            door.request(submit_of("sleep", json!({}), 0, "client", None))
                .await,
            "a submit after the failed write",
        );
        assert_eq!(kind, ErrorKind::QueueFailed, "{message}");
        door.finish().await;
    });
    let row = on_disk(&dir, 1).expect("the job's row");
    assert_eq!(
        row.job.state, "waiting",
        "disk says waiting, as memory does"
    );
}

/// A row as a previous daemon (or a neighbour connection) wrote it.
fn disk_row(id: u64, kind: &str, state: &str, parent: Option<u64>) -> JobRow {
    JobRow {
        id,
        kind: kind.into(),
        state: state.into(),
        priority: 0,
        submitted_by: "t".into(),
        parent,
        retries: 0,
        account: None,
        params: json!({}),
        outcome: matches!(state, "done" | "failed" | "cancelled")
            .then(|| json!({ "outcome": "success", "payload": {} })),
        deferred: None,
        cancel_requested: false,
        submitted_at: 0,
        updated_at: 0,
        started_at: None,
        finished_at: None,
    }
}

/// C6, uniform eviction: a tree the restore brought back leaves memory
/// when it concludes, as any tree does, and the list names this daemon's
/// work and what the restore brought back, never the rows between. A
/// waiting job and an apply held for one waiting child (with its done
/// child) are restored; two of the earlier lifetime's finished jobs sit
/// on disk, one before the restored ids and one between them and this
/// daemon's first id. The child concludes, the parent finishes, and
/// memory holds only the waiting job. The list names it, the tree, and
/// a job this daemon then runs; neither earlier finished job, which stay
/// on disk for `result` (a list of every such row is what would carry a
/// long history past the frame). A component test: memory's membership
/// (`shared.jobs`) is what it asserts, which no protocol answer reads
/// apart from the table's.
#[tokio::test]
async fn a_restored_tree_leaves_memory_and_the_list_skips_the_rows_between() {
    let db = test_db_path();
    // The finished rows outside the tree are recent: the restore's prune
    // keeps them, so only the list's rule leaves them out.
    let recent = |id| JobRow {
        updated_at: MANUAL_WALL_ORIGIN.as_secs() as i64,
        ..disk_row(id, "sleep", "done", None)
    };
    {
        let other = JobDb::open(&db).unwrap();
        other
            .upsert(&disk_row(5, "sleep", "waiting", None))
            .unwrap();
        other.upsert(&recent(9)).unwrap();
        let mut parent = disk_row(11, "apply", "running", None);
        parent.deferred = Some(json!({ "outcome": "success", "payload": {} }));
        other.upsert(&parent).unwrap();
        other
            .upsert(&disk_row(12, "sleep", "waiting", Some(11)))
            .unwrap();
        other
            .upsert(&disk_row(13, "sleep", "done", Some(11)))
            .unwrap();
        other.upsert(&recent(14)).unwrap();
    }
    let (daemon, log) = persisting_daemon(&db);
    let in_memory = || {
        let mut ids: Vec<JobId> = daemon.shared.lock().unwrap().jobs.keys().copied().collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(
        in_memory(),
        [5, 11, 12, 13],
        "the restore brought back the open work"
    );

    daemon.start_and_finish(12, Outcome::Success { payload: json!({}) });
    assert_eq!(
        in_memory(),
        [5],
        "the restored tree left memory when it concluded"
    );
    let (info, outcome) = held(&daemon, 11).unwrap();
    assert_eq!(info.state, JobState::Done);
    let Some(Outcome::Success { payload }) = outcome else {
        panic!("the restored parent did not succeed: {outcome:?}")
    };
    assert_eq!(payload["children"]["done"], json!(2), "{payload}");

    let own = daemon
        .submit("sleep".into(), json!({}), 0, "t".into(), None)
        .unwrap();
    assert_eq!(own, 15, "this daemon's first id");
    daemon.start_and_finish(own, Outcome::Success { payload: json!({}) });
    let listed: Vec<JobId> = daemon.job_list().unwrap().iter().map(|j| j.id).collect();
    assert_eq!(
        listed,
        [5, 11, 12, 13, 15],
        "what the restore brought back and this daemon's work, nothing between"
    );
    // C166: the finished pages read the same rows, newest first, the
    // restored by their ids below this daemon's own; the open job is
    // memory's.
    let page = |state, after| {
        let page = daemon.job_page(state, 2, after).unwrap();
        (
            page.jobs.iter().map(|j| j.id).collect::<Vec<_>>(),
            page.next,
        )
    };
    assert_eq!(page(ListState::Finished, None), (vec![15, 13], Some(13)));
    assert_eq!(page(ListState::Finished, Some(13)), (vec![12, 11], None));
    assert_eq!(page(ListState::Open, None), (vec![5], None));
    let counts = daemon.job_page(ListState::Open, 1, None).unwrap().counts;
    assert_eq!((counts.total, counts.waiting, counts.done), (5, 1, 4));
    for id in [9, 14] {
        assert!(
            JobDb::open(&db).unwrap().get(id).unwrap().is_some(),
            "row {id} is still on disk, for `result`"
        );
    }
    finish_harness(None, &log);
}

/// C6: a queue the restore cannot read is fatal to the start, in words
/// that say so. A component test: a restore that fails fails the door's
/// construction, which the door cannot answer.
#[tokio::test]
async fn a_broken_queue_is_fatal_to_restore() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
    break_queue(&db);
    let err = daemon.restore_jobs(Retention::default()).unwrap_err();
    assert!(err.to_string().contains("could not read"), "{err:#}");
    finish_harness(None, &log);
}

/// C6: waiting → running is the transition that gates a send: if its
/// write fails, disk still says waiting, and after a restart a no-probe
/// job would replay blind. The job must not run: it reverts to waiting,
/// and the failed write trips the queue. A component test: the break
/// must land after the admission and before the dispatcher's
/// transition, which no boundary step orders (a door holding its restore
/// unlanded never transitions; one landed transitions at the submit).
#[tokio::test]
async fn a_transition_that_cannot_persist_does_not_run() {
    let db = test_db_path();
    let (daemon, log) = persisting_daemon(&db);
    let id = daemon
        .submit(
            "sleep".into(),
            json!({ "seconds": 0.01 }),
            0,
            "t".into(),
            None,
        )
        .unwrap();
    break_queue(&db);
    let dispatcher = tokio::spawn(daemon.clone().dispatcher());
    // The dispatcher's transition, awaited: its failed write sets the
    // queue failure and reverts in one critical section, so once the
    // failure is read the revert has landed.
    tokio::time::timeout(HANG, async {
        while daemon.queue_failed().is_none() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the failed write tripped the queue");
    let state = daemon.shared.lock().unwrap().jobs[&id].info().state;
    assert_eq!(
        state,
        JobState::Waiting,
        "the job reverted instead of running"
    );
    finish_harness(dispatcher, &log);
}

/// C6 (a queue write that fails is never silent), the queue file failing
/// through the door: the scenario breaks the `daemon.db` its door's
/// daemon holds, and an operation after the break is answered
/// `QueueFailed` with its words. A result the table cannot read is
/// reported, never "no job"; a submit whose write fails refuses new jobs.
#[test]
fn c6_the_queue_file_failing_through_the_door() {
    for (name, request, said) in [
        (
            "a_result_read_failure_is_reported_not_no_job",
            Request::Result { id: 42 },
            "could not read the persisted queue",
        ),
        (
            "a_failed_queue_write_refuses_new_jobs_and_stops_dispatch: the submit",
            submit_of("sleep", json!({}), 0, "client", None),
            "refuses new jobs",
        ),
    ] {
        let dir = TestPath::dir();
        let path = daemon_db_path(&dir);
        queue_door(&dir).run(|mut door| async move {
            break_queue(&path);
            let (kind, message) = refusal_of(door.request(request).await, name);
            assert_eq!(kind, ErrorKind::QueueFailed, "{name}: {message}");
            assert!(message.contains(said), "{name}: says {said:?}: {message}");
            door.finish().await;
        });
    }
}

/// C47: a row this daemon cannot read ([`Unreadable`]) is never "no job"
/// and never an entry. The table below holds each, with its class and
/// what `status`, `cancel` and `result` answer for it: refused under
/// `queue_failed` in the words the restore's log gives it, but for a
/// finished row whose outcome no longer reads, which `status` answers and
/// `cancel` refuses as done, as the list lists it. Each class's words are
/// pinned once, by a row of it. The rows stay on disk as written, through
/// the trees' end and a second restart.
///
/// A tree that holds one (the restore loads the open rows and their
/// children) fails whole and none of it is run: every readable open leaf
/// ends at the restore naming the unreadable row, and every open parent
/// holds that failure and is ended by `maybe_finish_parent`, its result
/// tallying its children (C23): the readable ones as they ended, the
/// unreadable ones, never entries, counted failed. The trees: a parent
/// holding a success over a child in "paused" and a waiting sibling (and
/// a running one asked to cancel); the same nested, the "paused" child
/// itself a parent over a waiting grandchild; a parent over a done child
/// whose outcome no longer reads and a waiting sibling; a parent whose
/// only child is unreadable; a readable intermediate parent over a
/// "paused" child and a waiting one, under a root with a waiting child of
/// its own; a parent over a waiting `probe`, a kind this build does not
/// run, and a waiting `sleep`; and the loops, a waiting row its own
/// parent, two waiting rows each the other's parent with a waiting row
/// under one of them, and a waiting row whose loop runs through a
/// finished row no restore loads, which the restore reads from the table
/// as a lookup does. So is a held result its row gives that cannot
/// be used: a parent holding a success whose payload is no object, and a
/// parent holding a failure whose own tally counts as many done as a
/// count can hold, each over one done child, fails as holding a row this
/// daemon cannot read, naming itself, with the tally memory built.
///
/// A finished row of a kind this build does not run is a record, and
/// reads: standing alone, dated now so retention keeps it, it answers by
/// id what it holds, and the next id is the sequence's, past it; as the
/// child of a parent holding a success beside a waiting `sleep`, its tree
/// restores and runs, the parent's tally counting it done. Both starts
/// run under a liveness guard ([`finished_within`]), so a walk up a loop
/// that never ends fails the test, never hangs it; the open rows the
/// table holds are said again at the second start.
#[test]
fn c47_a_tree_holding_a_row_this_daemon_cannot_read_fails_at_the_restore_whole() {
    /// What a lookup by id answers a row of the table.
    #[derive(Clone, Copy, Debug)]
    enum Answer {
        /// Refused under `queue_failed`, in the words the restore's log
        /// gives the row.
        Refused,
        /// Read as the finished row it is: `status` answers it done,
        /// `cancel` refuses it as done.
        Done,
    }
    use Answer::{Done, Refused};

    let dir = TestPath::dir();
    let held = |id, parent| {
        let mut row = disk_row(id, "apply", "running", parent);
        row.deferred = Some(json!({ "outcome": "success", "payload": {} }));
        row
    };
    // recent, so retention's prune keeps it at both starts
    let recent = |row: JobRow| JobRow {
        updated_at: MANUAL_WALL_ORIGIN.as_secs() as i64,
        ..row
    };
    let exploded = JobRow {
        outcome: Some(json!({ "outcome": "exploded" })),
        ..recent(disk_row(22, "sleep", "done", Some(21)))
    };
    let paused = || Unreadable::State("paused".into());
    let probe = || Unreadable::Kind("probe".into());
    let refused = [Refused; 3];
    // each row this daemon cannot read: the row, its class, and what
    // `status`, `cancel` and `result` answer for it
    let unreadable: [(JobRow, Unreadable, [Answer; 3]); 15] = [
        (disk_row(7, "sleep", "paused", None), paused(), refused),
        (disk_row(12, "sleep", "paused", Some(11)), paused(), refused),
        (exploded, Unreadable::Outcome, [Done, Done, Refused]),
        (
            JobRow {
                state: "paused".into(),
                ..held(32, Some(31))
            },
            paused(),
            refused,
        ),
        (disk_row(42, "sleep", "paused", Some(41)), paused(), refused),
        (disk_row(53, "sleep", "paused", Some(52)), paused(), refused),
        (
            disk_row(81, "sleep", "waiting", Some(81)),
            Unreadable::Loop,
            refused,
        ),
        (
            disk_row(91, "sleep", "waiting", Some(92)),
            Unreadable::Loop,
            refused,
        ),
        (
            disk_row(92, "sleep", "waiting", Some(91)),
            Unreadable::Loop,
            refused,
        ),
        (disk_row(111, "probe", "waiting", None), probe(), refused),
        (
            disk_row(112, "no-such-kind", "waiting", None),
            Unreadable::Kind("no-such-kind".into()),
            refused,
        ),
        (
            disk_row(122, "probe", "waiting", Some(121)),
            probe(),
            refused,
        ),
        // a loop through a finished row no restore loads (127, whose
        // parent is finished): the restore reads it from the table, as a
        // lookup does
        (
            disk_row(126, "sleep", "waiting", Some(127)),
            Unreadable::Loop,
            refused,
        ),
        (
            recent(disk_row(127, "sleep", "done", Some(128))),
            Unreadable::Loop,
            refused,
        ),
        (
            recent(disk_row(128, "sleep", "done", Some(126))),
            Unreadable::Loop,
            refused,
        ),
    ];
    // finished rows of a kind this build does not run, which read
    let finished_probes = [
        recent(disk_row(103, "probe", "done", Some(101))),
        recent(disk_row(131, "probe", "done", None)),
    ];
    {
        let other = JobDb::open(&daemon_db_path(&dir)).unwrap();
        for row in [
            held(11, None),
            disk_row(14, "sleep", "waiting", Some(11)),
            JobRow {
                cancel_requested: true,
                ..disk_row(15, "sleep", "running", Some(11))
            },
            held(21, None),
            disk_row(23, "sleep", "waiting", Some(21)),
            held(31, None),
            disk_row(33, "sleep", "waiting", Some(32)),
            disk_row(34, "sleep", "waiting", Some(31)),
            held(41, None),
            held(51, None),
            held(52, Some(51)),
            disk_row(54, "sleep", "waiting", Some(52)),
            disk_row(55, "sleep", "waiting", Some(51)),
            JobRow {
                deferred: Some(json!({ "outcome": "success", "payload": 7 })),
                ..disk_row(61, "apply", "running", None)
            },
            disk_row(62, "sleep", "done", Some(61)),
            JobRow {
                deferred: Some(json!({
                    "outcome": "failure",
                    "error": "held",
                    "children": { "done": u64::MAX, "failed": 0, "cancelled": 0, "failed_ids": [] },
                })),
                ..disk_row(71, "apply", "running", None)
            },
            disk_row(72, "sleep", "done", Some(71)),
            disk_row(93, "sleep", "waiting", Some(92)),
            held(121, None),
            disk_row(123, "sleep", "waiting", Some(121)),
            held(101, None),
            JobRow {
                params: json!({ "seconds": 0 }),
                ..disk_row(102, "sleep", "waiting", Some(101))
            },
        ]
        .iter()
        .chain(unreadable.iter().map(|(row, ..)| row))
        .chain(&finished_probes)
        {
            other.upsert(row).unwrap();
        }
    }
    let as_written = |id: JobId| {
        JobDb::open(&daemon_db_path(&dir))
            .unwrap()
            .get(id)
            .unwrap()
            .expect("the row stays")
    };
    let kept: Vec<JobId> = unreadable
        .iter()
        .map(|(row, ..)| row.id)
        .chain(finished_probes.iter().map(|row| row.id))
        .collect();
    let before: Vec<JobRow> = kept.iter().copied().map(as_written).collect();
    let path = dir.to_path_buf();
    let table = unreadable.clone();
    finished_within("the first start", move || {
        queue_door(&path)
        .restore_jobs(Retention::default())
        .run(|mut door| async move {
            for (row, class, [status, cancel, result]) in &table {
                let id = row.id;
                for (request, answer) in [
                    (Request::Status { id }, status),
                    (Request::Cancel { id }, cancel),
                    (Request::Result { id }, result),
                ] {
                    let what = format!("{request:?}");
                    match (answer, door.request(request).await) {
                        (Refused, answered) => assert_eq!(
                            refusal_of(answered, &what),
                            (ErrorKind::QueueFailed, class.refusal(id).message),
                            "{what}"
                        ),
                        (Done, Response::Status { job }) => {
                            assert_eq!(job.state, JobState::Done, "{what}")
                        }
                        (Done, answered) => assert_eq!(
                            refusal_of(answered, &what),
                            (ErrorKind::WrongState, format!("job {id} already done")),
                            "{what}"
                        ),
                    }
                }
            }
            // each class's words, as a person reads them
            for (request, words) in [
                (
                    Request::Status { id: 7 },
                    "job 7 is on disk, but its stored state \"paused\" is not one this daemon \
                     knows, so it cannot be read here; the build that wrote it can read it",
                ),
                (
                    Request::Cancel { id: 112 },
                    "job 112 is on disk, but its stored kind \"no-such-kind\" is not one this \
                     daemon knows, so it cannot be read here; the build that wrote it can read it",
                ),
                (
                    Request::Result { id: 81 },
                    "job 81 is on disk, but its stored parents lead back to it, so it cannot be \
                     read here; submit the job again if it is still wanted",
                ),
            ] {
                let what = format!("{request:?}");
                let (_, message) = refusal_of(door.request(request).await, &what);
                assert_eq!(message, words, "{what}");
            }
            // a finished `probe` row answers by id what it holds, its kind
            // by name, standing alone or as a restored tree's child
            for id in [103, 131] {
                match door.request(Request::Status { id }).await {
                    Response::Status { job } => {
                        assert_eq!((job.kind.as_str(), job.state), ("probe", JobState::Done))
                    }
                    other => panic!("the finished probe row {id}'s status answered {other:?}"),
                }
                match door.request(Request::Result { id }).await {
                    Response::Result {
                        outcome: Outcome::Success { payload },
                        ..
                    } => assert_eq!(payload, json!({})),
                    other => panic!("the finished probe row {id}'s result answered {other:?}"),
                }
            }

            for (job, row) in [
                (11, 12),
                (14, 12),
                (21, 22),
                (23, 22),
                (31, 32),
                (33, 32),
                (34, 32),
                (41, 42),
                (51, 53),
                (52, 53),
                (54, 53),
                (55, 53),
                (93, 91),
                (123, 122),
            ] {
                let (info, outcome) = door.await_terminal(job).await;
                assert_eq!(info.state, JobState::Failed, "job {job}: {outcome:?}");
                assert_eq!(info.times.started_at, None, "job {job} never ran");
                assert!(
                    matches!(&outcome, Outcome::Failure { error, kind: Some(FailureKind::Internal), .. }
                        if error == &format!(
                            "not run: its tree holds job {row}, whose stored row this daemon \
                             cannot read; {}",
                            if row == 91 {
                                "submit the job again if it is still wanted"
                            } else {
                                "the build that wrote it can read it"
                            }
                        )),
                    "job {job}: {outcome:?}"
                );
            }
            // the one ending arbitrates a pending cancel everywhere, so a
            // running job asked to cancel in such a tree ends cancelled,
            // as it does in every other arm of the restore
            let (info, outcome) = door.await_terminal(15).await;
            assert_eq!(info.state, JobState::Cancelled, "{outcome:?}");
            assert!(matches!(outcome, Outcome::Cancelled), "{outcome:?}");
            // each parent ends after the restore by
            // `maybe_finish_parent`, its tally its children's as they
            // ended and its unreadable children counted failed: a parent
            // whose only child is unreadable (41), and a readable
            // intermediate parent (52), counted failed by its own (51)
            for (parent, failed, cancelled, failed_ids) in [
                (11, 2, 1, vec![12, 14]),
                (21, 2, 0, vec![22, 23]),
                (31, 2, 0, vec![32, 34]),
                (41, 1, 0, vec![42]),
                (52, 2, 0, vec![53, 54]),
                (51, 2, 0, vec![52, 55]),
                (121, 2, 0, vec![122, 123]),
            ] {
                let (_, outcome) = door.await_terminal(parent).await;
                let Outcome::Failure {
                    children: Some(tally),
                    ..
                } = &outcome
                else {
                    panic!("parent {parent} carries its tally: {outcome:?}")
                };
                assert_eq!(
                    (tally.done, tally.failed, tally.cancelled, &tally.failed_ids),
                    (0, failed, cancelled, &failed_ids),
                    "parent {parent}: {outcome:?}"
                );
            }
            // a held result its row gives that cannot be used: the parent
            // fails as holding a row this daemon cannot read
            for parent in [61, 71] {
                let (info, outcome) = door.await_terminal(parent).await;
                assert_eq!(info.state, JobState::Failed, "parent {parent}: {outcome:?}");
                assert_eq!(
                    serde_json::to_value(&outcome).unwrap(),
                    json!({
                        "outcome": "failure",
                        "error": format!(
                            "its tree holds job {parent}, whose stored row this daemon cannot \
                             read; the build that wrote it can read it"
                        ),
                        "kind": "internal",
                        "children": { "done": 1, "failed": 0, "cancelled": 0, "failed_ids": [] },
                    }),
                    "parent {parent}"
                );
            }
            // the tree whose one odd row is a finished `probe` child
            // restores and runs, its tally counting that child done
            let (child, outcome) = door.await_terminal(102).await;
            assert_eq!(child.state, JobState::Done, "{outcome:?}");
            let (parent, outcome) = door.await_terminal(101).await;
            assert_eq!(parent.state, JobState::Done, "{outcome:?}");
            let Outcome::Success { payload } = &outcome else {
                panic!("{outcome:?}")
            };
            assert_eq!(payload["children"]["done"], json!(2), "{payload}");
            // A leaf is never picked; a parent holding its failure is
            // restored running, and its event says so, as every held
            // parent's does, and is never picked either: none has a
            // start time (above), and nothing is sent
            let log = door.log_text();
            for id in [14, 15, 23, 33, 34, 54, 55, 81, 91, 92, 93, 111, 112, 122, 123] {
                assert!(!log.contains(&format!("job {id} -> running")), "{log}");
            }
            assert!(door.journal().is_empty(), "nothing is sent");
            // each row the restore loaded and cannot read is said in its
            // class's words (7 stands alone and 127's parent has ended, so
            // no restore loads either), and then their count
            for (row, class, _) in table
                .iter()
                .filter(|(row, ..)| ![7, 127].contains(&row.id))
            {
                let line = format!(
                    "job {} not restored: {}; its row is left on disk",
                    row.id,
                    class.why()
                );
                assert!(log.contains(&line), "{line}\n{log}");
            }
            let count = "13 rows not restored: this daemon cannot read them, and the open jobs \
                         of their trees fail";
            assert!(log.contains(count), "{log}");

            // the list's rows and its counts agree, the unreadable rows in
            // neither
            let Response::Jobs { jobs, counts, .. } = door
                .request(Request::List {
                    state: ListState::All,
                    limit: LIST_LIMIT_MAX,
                    after: None,
                })
                .await
            else {
                panic!("the list did not answer")
            };
            let mut ids: Vec<JobId> = jobs.iter().map(|job| job.id).collect();
            ids.sort_unstable();
            assert_eq!(
                ids,
                [
                    11, 14, 15, 21, 23, 31, 33, 34, 41, 51, 52, 54, 55, 61, 62, 71, 72, 93, 101,
                    102, 103, 121, 123
                ],
                "{jobs:?}"
            );
            assert_eq!(counts.total, 23, "{counts:?}");
            assert_eq!(counts.failed, 17, "{counts:?}");
            assert_eq!(counts.cancelled, 1, "{counts:?}");
            // the next id is the sequence's, past every row on disk
            let next = submit_of("sleep", json!({}), 0, "client", None);
            assert_eq!(submitted(door.request(next).await, "a sleep after the restore"), 132);
            door.finish().await;
        });
    });
    let after_the_tree: Vec<JobRow> = kept.iter().copied().map(as_written).collect();
    assert_eq!(after_the_tree, before, "the rows, as written");

    // A second restart loads none of these trees (none is open) but the
    // loops' rows and the three open rows of kinds it does not know, the
    // child of a failed parent among them, which it says again, and
    // writes nothing over the unreadable rows.
    let path = dir.to_path_buf();
    finished_within("the second start", move || {
        queue_door(&path)
            .restore_jobs(Retention::default())
            .run(|door| async move {
                let log = door.log_text();
                let unread: Vec<&str> = log
                    .lines()
                    .filter(|line| line.contains("not restored"))
                    .collect();
                assert_eq!(unread.len(), 9, "{log}");
                for line in [
                    "job 81 not restored",
                    "job 91 not restored",
                    "job 92 not restored",
                    "job 111 not restored",
                    "job 112 not restored",
                    "job 122 not restored",
                    "job 126 not restored",
                    "job 128 not restored",
                    "8 rows not restored",
                ] {
                    assert!(log.contains(line), "{line}\n{log}");
                }
                door.finish().await;
            });
    });
    let after_a_restart: Vec<JobRow> = kept.iter().copied().map(as_written).collect();
    assert_eq!(after_a_restart, before, "the rows, as written");
}

/// `run`, on a thread of its own, finished within [`ANSWERED_WITHIN`]:
/// a start that never finishes (a walk up a loop of parents) fails the
/// test here, naming `what`, inside the runner's kill, instead of hanging
/// it. A panic in `run` is the test's own, carried on.
fn finished_within(what: &str, run: impl FnOnce() + Send + 'static) {
    use std::sync::mpsc::RecvTimeoutError;
    let (done, finished) = std::sync::mpsc::channel();
    let running = std::thread::spawn(move || {
        run();
        let _ = done.send(());
    });
    match finished.recv_timeout(ANSWERED_WITHIN) {
        Ok(()) => running.join().expect("it finished"),
        Err(RecvTimeoutError::Disconnected) => {
            std::panic::resume_unwind(running.join().expect_err("it panicked"))
        }
        Err(RecvTimeoutError::Timeout) => {
            panic!("{what} did not finish within {ANSWERED_WITHIN:?}")
        }
    }
}

/// C47: a finished row whose stored outcome no longer reads as this
/// build's `Outcome` is not "no job" to `result` while `Status` answers
/// it: `Status` reads the row, `result` is refused under `queue_failed`
/// saying the job ended and its outcome cannot be read by this daemon,
/// and the job list that holds it still lists it. The row is written
/// through the test's own connection after the start, at an id past the
/// daemon's first, as this daemon's own work would be. So is a job memory
/// knows has ended whose row gives no outcome: two finished children
/// the restore loaded with their open parent, kept in memory without
/// their outcomes, one whose row holds none and one whose row the test's
/// connection deletes after the start; `Status` answers each from
/// memory, and `result` is refused under `queue_failed` saying the job
/// ended and the queue holds no outcome for it. The restore is held
/// unlanded, so the open child never runs and the tree stays.
#[test]
fn c47_a_finished_row_whose_outcome_no_longer_reads_is_refused_by_result_and_listed() {
    let dir = TestPath::dir();
    let path = daemon_db_path(&dir);
    {
        let seed = JobDb::open(&path).unwrap();
        let mut parent = disk_row(1, "apply", "running", None);
        parent.deferred = Some(json!({ "outcome": "success", "payload": {} }));
        let none_in_it = JobRow {
            outcome: None,
            ..disk_row(2, "sleep", "done", Some(1))
        };
        for row in [
            parent,
            none_in_it,
            disk_row(3, "sleep", "done", Some(1)),
            disk_row(4, "sleep", "waiting", Some(1)),
        ] {
            seed.upsert(&row).unwrap();
        }
    }
    queue_door(&dir)
        .restore_jobs(Retention::default())
        .restore_landed(false)
        .run(|mut door| async move {
        JobDb::open(&path).unwrap().delete(3).unwrap();
        for id in [2, 3] {
            let Response::Status { job } = door.request(Request::Status { id }).await else {
                panic!("job {id}'s status did not read")
            };
            assert_eq!(job.state, JobState::Done, "job {id}");
            let (kind, message) =
                refusal_of(door.request(Request::Result { id }).await, "the result");
            assert_eq!(kind, ErrorKind::QueueFailed, "job {id}: {message}");
            assert_eq!(
                message,
                format!(
                    "job {id} ended, but the persisted queue holds no outcome for it, so its \
                     result cannot be read; submit the job again if its result is still wanted"
                )
            );
        }
        let mut row = disk_row(100, "sleep", "done", None);
        row.outcome = Some(json!({ "outcome": "exploded" }));
        JobDb::open(&path).unwrap().upsert(&row).unwrap();
        let Response::Status { job } = door.request(Request::Status { id: 100 }).await else {
            panic!("the row's status did not read")
        };
        assert_eq!(job.state, JobState::Done);
        let (kind, message) = refusal_of(
            door.request(Request::Result { id: 100 }).await,
            "the result",
        );
        assert_eq!(kind, ErrorKind::QueueFailed, "{message}");
        assert_eq!(
            message,
            "job 100 ended, but its stored outcome cannot be read by this daemon; the build that \
             wrote it can read it"
        );
        let listed: Vec<JobId> = door.every_job().await.iter().map(|job| job.id).collect();
        assert!(listed.contains(&100), "the list keeps it: {listed:?}");
        door.finish().await;
        });
}

/// C6: a cancel and a reprioritisation whose queue write fails say so,
/// `QueueFailed`, instead of claiming success: the priority is unchanged
/// and the cancellation holds for this lifetime only, as `Status` reads
/// them. The door's restore is held unlanded, so the dispatcher picks
/// nothing and the sleep never runs; a sleep's submit with no account,
/// a cancel, a reprioritisation and a status never wait on the restore.
#[test]
fn cancel_and_reprioritize_report_a_failed_queue_write() {
    let dir = TestPath::dir();
    let path = daemon_db_path(&dir);
    queue_door(&dir)
        .restore_landed(false)
        .run(|mut door| async move {
            let submit = submit_of("sleep", json!({}), 3, "client", None);
            let id = submitted(door.request(submit).await, "a sleep");
            break_queue(&path);
            let (kind, message) = refusal_of(
                door.request(Request::SetPriority { id, priority: 9 }).await,
                "a reprioritisation after the break",
            );
            assert_eq!(kind, ErrorKind::QueueFailed, "{message}");
            assert!(message.contains("priority unchanged"), "{message}");
            let (kind, message) = refusal_of(
                door.request(Request::Cancel { id }).await,
                "a cancel after the break",
            );
            assert_eq!(kind, ErrorKind::QueueFailed, "{message}");
            assert!(message.contains("may not survive"), "{message}");
            let Response::Status { job } = door.request(Request::Status { id }).await else {
                panic!("job {id}'s status did not read")
            };
            assert_eq!(
                job.priority, 3,
                "the priority as it was before the failed change"
            );
            assert_eq!(
                job.state,
                JobState::Cancelled,
                "the cancellation still holds for this lifetime"
            );
            door.finish().await;
        });
}

/// C6: a job not in memory is read from the table and never acted on.
/// A row still waiting on disk that memory does not hold (one written
/// behind the daemon) is refused to `cancel` and `set-priority` as
/// `queue_failed`, in words saying the daemon does not hold it and the
/// next start restores it or says why it cannot; a finished row
/// is the `wrong_state` refusal. Nothing panics, and the open row is
/// left as it was: after the run, an observer reads it waiting. The two
/// rows are written behind the daemon, as a neighbour connection would,
/// after the door opened: a staged input.
#[test]
fn a_waiting_row_on_disk_and_not_in_memory_is_never_acted_on() {
    let dir = TestPath::dir();
    let path = daemon_db_path(&dir);
    queue_door(&dir).run(|mut door| async move {
        {
            let other = JobDb::open(&path).unwrap();
            other
                .upsert(&disk_row(40, "sleep", "waiting", None))
                .unwrap();
            other.upsert(&disk_row(41, "sleep", "done", None)).unwrap();
        }
        for request in [
            Request::Cancel { id: 40 },
            Request::SetPriority {
                id: 40,
                priority: 3,
            },
        ] {
            let what = format!("{request:?}");
            let (kind, message) = refusal_of(door.request(request).await, &what);
            assert_eq!(kind, ErrorKind::QueueFailed, "{what}: {message}");
            for words in [
                "job 40 is open on disk",
                "does not hold it",
                "next start of the daemon restores it or says why it cannot",
            ] {
                assert!(message.contains(words), "{what}: {message}");
            }
        }
        let (kind, message) = refusal_of(
            door.request(Request::Cancel { id: 41 }).await,
            "a cancel of the finished row",
        );
        assert_eq!(
            (kind, message.as_str()),
            (ErrorKind::WrongState, "job 41 already done")
        );
        let (kind, message) = refusal_of(
            door.request(Request::SetPriority {
                id: 41,
                priority: 3,
            })
            .await,
            "a reprioritisation of the finished row",
        );
        assert_eq!(
            (kind, message.as_str()),
            (ErrorKind::WrongState, "job 41 is done, not waiting")
        );
        door.finish().await;
    });
    let row = on_disk(&dir, 40).expect("row 40");
    assert_eq!(row.job.state, "waiting", "the open row is left as it was");
}

/// C165 (a job's record says when; retired, its rule and reason at
/// `crates/acquisition-protocol/tests/wire.rs`): each time is set at its
/// transition on the daemon's one clock, through the door — the submission at
/// submit, the first start when the job runs, the finish when it is
/// terminal — and the result and the ledger's row carry the same. A
/// `sleep` of 10 s on the parked clock: running, it has started and not
/// finished; done, it finished 10 s after it started.
#[test]
fn c165_each_time_is_set_at_its_transition_and_the_result_and_row_carry_them() {
    let store_dir = TestPath::dir();
    let clock = Arc::new(ParkingClock::new());
    Door::open(
        Server::Account(NO_HOLD),
        clock,
        Arc::new(RecordingCredentialStore::default()),
    )
    .store_dir(store_dir.to_path_buf())
    .run(|mut door| async move {
        let id = submitted(
            door.request(submit_of(
                "sleep",
                json!({ "seconds": 10 }),
                0,
                "client",
                None,
            ))
            .await,
            "a sleep",
        );
        let running = door
            .await_job(id, |job| job.state == JobState::Running)
            .await;
        let submitted_at = running.times.submitted_at.expect("submitted");
        assert_eq!(
            (running.times.started_at, running.times.finished_at),
            (Some(submitted_at), None),
            "{running:?}"
        );
        let (done, _) = door.await_terminal(id).await;
        assert_eq!(
            (
                done.times.submitted_at,
                done.times.started_at,
                done.times.finished_at
            ),
            (
                Some(submitted_at),
                Some(submitted_at),
                Some(submitted_at + 10)
            ),
            "{done:?}"
        );
        assert!(
            done.times.submitted_at_age.is_none(),
            "the daemon says no age"
        );
        match door.request(Request::Result { id }).await {
            Response::Result { times, .. } => assert_eq!(times, done.times),
            other => panic!("{other:?}"),
        }
        let row = door
            .daemon()
            .jobs_db
            .lock()
            .unwrap()
            .get(id)
            .unwrap()
            .expect("the row");
        assert_eq!(
            (row.submitted_at, row.started_at, row.finished_at),
            (submitted_at, Some(submitted_at), Some(submitted_at + 10))
        );
        door.finish().await;
    });
}

/// C165, a component test of `Entry::start` and `Entry::stamp` (each
/// transition by hand, which a scenario cannot stage without a 429
/// script): a waiting job has no start; its first run sets one, which a
/// 429's re-queue and a second run keep; a persist of a running job
/// starts nothing; its end sets the finish, once.
#[test]
fn c165_a_requeued_job_keeps_its_first_start() {
    let fresh = |state: JobState| {
        Entry::fixture(JobInfo {
            id: 1,
            kind: "stash".into(),
            state,
            priority: 0,
            submitted_by: "client".into(),
            eta_seconds: None,
            parent: None,
            retries: 0,
            account: None,
            params: json!({}),
            times: JobTimes {
                submitted_at: Some(100),
                ..JobTimes::default()
            },
        })
    };
    let mut entry = fresh(JobState::Waiting);
    let at = |entry: &Entry| {
        (
            entry.info().times.started_at,
            entry.info().times.finished_at,
        )
    };
    entry.stamp(101);
    assert_eq!(at(&entry), (None, None), "waiting: no start");
    entry.start(105);
    entry.stamp(105);
    assert_eq!(at(&entry), (Some(105), None), "the first start");
    entry.requeue_429();
    entry.stamp(106);
    entry.start(140);
    entry.stamp(140);
    assert_eq!(at(&entry), (Some(105), None), "a 429's re-queue keeps it");
    // a persist of a running job is no start
    let mut held = fresh(JobState::Running);
    held.stamp(150);
    assert_eq!(at(&held), (None, None), "a persist starts nothing");
    let mut entry = Entry::fixture(JobInfo {
        state: JobState::Done,
        ..entry.info().clone()
    });
    entry.stamp(141);
    entry.stamp(150);
    assert_eq!(at(&entry), (Some(105), Some(141)), "the finish, once");
}
