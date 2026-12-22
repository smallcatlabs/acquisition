//! The wire — the first of C12's two frontend surfaces — pinned (C85;
//! TESTING-NOTES item 3): one JSON document per
//! `Request`, `Response` and `Outcome` variant, the bootstrap frames, the closed
//! error-kind set and the frame bound, under `tests/fixtures/wire/`. A
//! golden file, not a frozen one (P5): a wire change fails here as a diff
//! a reviewer reads, and
//! `ACQ_UPDATE_FIXTURES=1 cargo test -p acquisition-protocol --test main wire`
//! rewrites the fixtures. The matches over the enums are exhaustive, so
//! a new variant does not compile until it is named here — and named
//! here, it needs a sample below and a fixture on disk.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use acquisition_protocol::artifact::{Artifact, FileIdentity};
use acquisition_protocol::job::{
    Children, FailureKind, JobInfo, JobState, JobTimes, MAX_429_RETRIES, Outcome,
};
use acquisition_protocol::protocol::{
    Bootstrap, BootstrapReply, ErrorKind, ErrorRecord, KeyringOutcome, LIST_LIMIT_DEFAULT,
    LIST_LIMIT_MAX, ListCounts, ListState, MAX_FRAME_BYTES, Quote, QuoteJob, QuoteScope, Request,
    Response, SessionStatus, UNKNOWN, error_message,
};
use acquisition_protocol::status::{
    Closure, ClosureKind, PolicyStatus, RailsStatus, RuleStatus, SendRecord, WindowStatus,
};
use serde::Serialize;
use serde_json::{Value, json};

/// The golden files' line diff, the standard library alone: this file
/// alone of the shared harness, since the protocol's tests link serde
/// and nothing else (`tools/arch-check.sh`).
#[path = "../../acquisition-client/tests/harness/diff.rs"]
mod diff;

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/wire");

fn update() -> bool {
    std::env::var_os("ACQ_UPDATE_FIXTURES").is_some()
}

/// Compare `actual` with the fixture at `name`, or rewrite it under
/// `ACQ_UPDATE_FIXTURES=1`. Returns the mismatch, so a test can report
/// every drifted document at once instead of the first.
fn check(name: &str, actual: &Value) -> Option<String> {
    let path = PathBuf::from(DIR).join(format!("{name}.json"));
    let mut text = serde_json::to_string_pretty(actual).expect("serializable");
    text.push('\n');
    if update() {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
        std::fs::write(&path, &text).expect("writing the fixture");
        return None;
    }
    match std::fs::read_to_string(&path) {
        Ok(on_disk) if on_disk == text => None,
        Ok(on_disk) => Some(format!(
            "{} (- the fixture, + this build):\n{}",
            path.display(),
            diff::unified(&on_disk, &text)
        )),
        Err(e) => Some(format!("{}: {e} — this build:\n{text}", path.display())),
    }
}

/// The fixture files under `dir`, by stem.
fn on_disk(dir: &str) -> BTreeSet<String> {
    let path = Path::new(DIR).join(dir);
    std::fs::read_dir(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .map(|entry| {
            let name = entry.expect("entry").file_name();
            let name = name.to_string_lossy();
            name.strip_suffix(".json")
                .unwrap_or_else(|| panic!("{name}: not a .json fixture"))
                .to_string()
        })
        .collect()
}

/// The variant names of an internally tagged enum, from the type itself:
/// serde's unknown-variant error lists every one it expected. This is what
/// makes "one fixture per variant" a property the compiler and serde hold,
/// not a list kept by hand. A change in serde's message shape fails loudly
/// below, never vacuously.
fn variants_of<T: serde::de::DeserializeOwned>(probe: Value) -> BTreeSet<String> {
    let message = serde_json::from_value::<T>(probe)
        .err()
        .expect("the probe names no variant")
        .to_string();
    // "expected one of `a`, `b`, `c`" for three or more variants,
    // "expected `a` or `b`" for two.
    let listed = message
        .split_once("expected ")
        .map(|(_, rest)| rest.trim_start_matches("one of "))
        .unwrap_or_else(|| panic!("serde no longer lists the variants: {message}"));
    let names: BTreeSet<String> = listed
        .split(',')
        .flat_map(|part| part.split(" or "))
        .map(|part| part.trim().trim_matches('`').to_string())
        .filter(|name| !name.is_empty())
        .collect();
    assert!(names.len() > 1, "{message}");
    names
}

/// Pin one plane: every sample against its fixture, the sample set equal
/// to the type's variants and to the fixture set on disk, and every
/// fixture readable back into the type and re-serialized identically (so
/// deserialization is pinned too).
fn pin<T: Serialize + serde::de::DeserializeOwned>(
    dir: &str,
    variants: &BTreeSet<String>,
    samples: &[(&str, T)],
) {
    let mut problems = Vec::new();
    let mut names = BTreeSet::new();
    for (name, sample) in samples {
        assert!(
            names.insert(name.to_string()),
            "{dir}/{name}: sampled twice"
        );
        let value = serde_json::to_value(sample).expect("serializable");
        if let Some(problem) = check(&format!("{dir}/{name}"), &value) {
            problems.push(problem);
        }
        let back: T = serde_json::from_value(value.clone())
            .unwrap_or_else(|e| panic!("{dir}/{name}: does not read back: {e}"));
        assert_eq!(
            serde_json::to_value(&back).expect("serializable"),
            value,
            "{dir}/{name}: changes on a round trip"
        );
    }
    assert_eq!(
        &names, variants,
        "{dir}: the sampled variants are not the type's variants — a variant without a sample, or a sample under the wrong name"
    );
    if !update() {
        let files = on_disk(dir);
        assert_eq!(
            files, names,
            "{dir}: the fixtures on disk are not the sampled variants (stale or missing files)"
        );
    }
    assert!(
        problems.is_empty(),
        "the wire changed. A wire change is asked of the owner before it is built, however clear (C170): with his answer on an issue, review the diff, then `ACQ_UPDATE_FIXTURES=1 cargo test -p acquisition-protocol --test main wire`; without it, ask and wait:\n\n{}",
        problems.join("\n")
    );
}

// ---- samples ------------------------------------------------------------

fn job() -> JobInfo {
    JobInfo {
        id: 42,
        kind: "stash".into(),
        state: JobState::Waiting,
        priority: 0,
        submitted_by: "cli:1234".into(),
        eta_seconds: Some(17),
        parent: Some(41),
        retries: 1,
        account: Some("Alice#1234".into()),
        params: json!({ "league": "Standard", "id": "t1", "deep": false }),
        // re-queued after a 429: waiting again, its first start kept
        times: JobTimes {
            submitted_at: Some(1_800_000_000),
            started_at: Some(1_800_000_002),
            ..JobTimes::default()
        },
    }
}

fn artifact() -> Artifact {
    Artifact {
        file: FileIdentity {
            path: "/opt/acquisition/acqd".into(),
            len: 22_605_208,
            mtime_ns: 1_800_000_000_000_000_000,
            dev: 16_777_233,
            ino: 4_242_424,
        },
        sha256: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".into(),
    }
}

fn rails() -> RailsStatus {
    RailsStatus {
        halted: Some("ceiling: 12 of 12 sends used this daemon lifetime".into()),
        // C133: a halted daemon asked to stop; the stop is its own field.
        stopping: true,
        refresh_failed: None,
        sends: 12,
        max_sends: Some(12),
        journal: Some("/tmp/acq.sock.mock.sends.jsonl".into()),
        journal_path: Some("/tmp/acq.sock.mock.sends.jsonl".into()),
        // C216: a block closes every route, its trial out; a 429 closes
        // its lane, the account's two stash routes, every league's tabs
        // and substashes with them.
        closures: vec![
            Closure {
                kind: ClosureKind::Block,
                routes: vec![],
                since: 1_800_000_000,
                secs: 120,
                until: 1_800_000_120,
                trial_out: true,
            },
            Closure {
                kind: ClosureKind::Limited,
                routes: vec!["stash@Alice#1234".into(), "stash-list@Alice#1234".into()],
                since: 1_800_000_000,
                secs: 90,
                until: 1_800_000_090,
                trial_out: false,
            },
        ],
    }
}

fn rule() -> RuleStatus {
    RuleStatus {
        name: "Account".into(),
        windows: vec![WindowStatus {
            hits: 3,
            max_hits: 45,
            period_secs: 60,
            restriction_secs: 60,
            restricted_secs: 0,
        }],
    }
}

fn quote() -> Quote {
    Quote {
        observed_at: 1_800_000_000,
        provider: "mock".into(),
        account: Some("Alice#1234".into()),
        halted: None,
        work: vec![QuoteJob {
            kind: "stash".into(),
            params: json!({ "league": "Standard", "id": "t1" }),
        }],
        scopes: vec![QuoteScope {
            key: "stash-request-limit@Alice#1234".into(),
            endpoints: vec!["stash@Alice#1234".into()],
            requests: 1,
            queued_ahead: 0,
            policy: Some("stash-request-limit@Alice#1234".into()),
            rules: vec![rule()],
            observed_seconds_ago: Some(4),
            eta_seconds: Some(0),
            notes: vec![],
        }],
        // The daemon's own sentence (`daemon/quote.rs`, the quote's `not_covered`),
        // built from the promise so the sample cannot contradict it (a
        // literal could say 3 beside a constant of 2).
        not_covered: vec![format!(
            "429 re-sends (up to {MAX_429_RETRIES} per request) — possible, never predicted"
        )],
    }
}

/// The wire name of a request, exhaustively: a new variant fails here
/// until it is named, and then wants a sample in `requests`.
fn request_name(r: &Request) -> &'static str {
    match r {
        Request::Submit { .. } => "submit",
        Request::Status { .. } => "status",
        Request::Result { .. } => "result",
        Request::Cancel { .. } => "cancel",
        Request::SetPriority { .. } => "set_priority",
        Request::List { .. } => "list",
        Request::Subscribe {} => "subscribe",
        Request::AuthStart {} => "auth_start",
        Request::AuthStatus {} => "auth_status",
        Request::AuthCheck { .. } => "auth_check",
        Request::AuthLogout { .. } => "auth_logout",
        Request::AuthForget { .. } => "auth_forget",
        Request::Quote { .. } => "quote",
        Request::DaemonStatus {} => "daemon_status",
        Request::Dashboard {} => "dashboard",
    }
}

fn requests() -> Vec<Request> {
    vec![
        Request::Submit {
            kind: "stash".into(),
            params: json!({ "league": "Standard", "id": "t1", "deep": false }),
            priority: 0,
            submitted_by: "cli:1234".into(),
            account: Some("Alice#1234".into()),
        },
        Request::Status { id: 42 },
        Request::Result { id: 42 },
        Request::Cancel { id: 42 },
        Request::SetPriority {
            id: 42,
            priority: 5,
        },
        Request::List {
            state: ListState::Finished,
            limit: 10,
            after: Some(42),
        },
        Request::Subscribe {},
        Request::AuthStart {},
        Request::AuthStatus {},
        Request::AuthCheck {
            account: Some("Alice#1234".into()),
        },
        Request::AuthLogout { account: None },
        Request::AuthForget {
            account: "5c1f8a0e-2f0b-4c1d-9a55-0d6f1c2b7e90".into(),
        },
        Request::Quote {
            jobs: vec![QuoteJob {
                kind: "stash".into(),
                params: json!({ "league": "Standard", "id": "t1" }),
            }],
            account: Some("Alice#1234".into()),
        },
        Request::DaemonStatus {},
        Request::Dashboard {},
    ]
}

/// The wire name of a response, exhaustively (see `request_name`).
fn response_name(r: &Response) -> &'static str {
    match r {
        Response::Submitted { .. } => "submitted",
        Response::Status { .. } => "status",
        Response::Result { .. } => "result",
        Response::Ack { .. } => "ack",
        Response::Jobs { .. } => "jobs",
        Response::Subscribed => "subscribed",
        Response::AuthUrl { .. } => "auth_url",
        Response::Auth { .. } => "auth",
        Response::DaemonStatus { .. } => "daemon_status",
        Response::Quote { .. } => "quote",
        Response::Dashboard { .. } => "dashboard",
        Response::Error { .. } => "error",
        Response::Event { .. } => "event",
        Response::ResyncRequired { .. } => "resync_required",
    }
}

fn responses() -> Vec<Response> {
    vec![
        Response::Submitted { id: 42 },
        Response::Status { job: job() },
        Response::Result {
            id: 42,
            outcome: Outcome::Success {
                payload: json!({ "status": 200, "body": { "stash": { "id": "t1", "items": [] } } }),
            },
            times: JobTimes {
                submitted_at: Some(1_800_000_000),
                started_at: Some(1_800_000_002),
                finished_at: Some(1_800_000_003),
                ..JobTimes::default()
            },
        },
        Response::Ack { keyring: None },
        Response::Jobs {
            jobs: vec![job()],
            next: Some(42),
            counts: ListCounts {
                total: 3,
                running: 1,
                waiting: 1,
                done: 1,
                failed: 0,
                cancelled: 0,
                skipped: 0,
                soonest_eta_seconds: Some(17),
                latest_eta_seconds: Some(17),
            },
        },
        Response::Subscribed,
        Response::AuthUrl {
            authorize_url: "http://127.0.0.1:1234/authorize?client_id=acquisition&state=st-x"
                .into(),
        },
        Response::Auth {
            logged_in: true,
            pending: false,
            login_ok: Some("Alice#1234".into()),
            login_uuid: Some("uuid-alice-1234".into()),
            login_error: None,
            username: Some("Alice#1234".into()),
            uuid: Some("uuid-alice-1234".into()),
            access_expires_in_seconds: Some(3500),
            keyring: "ok".into(),
            provider: "mock".into(),
            accounts: vec![SessionStatus {
                uuid: "uuid-alice-1234".into(),
                username: "Alice#1234".into(),
                access_expires_in_seconds: Some(3500),
                keyring: "ok".into(),
            }],
        },
        Response::DaemonStatus {
            pid: 4242,
            version: "0.0.1".into(),
            contract: "0123456789ab".into(),
            provider: "mock".into(),
            uptime_seconds: 61,
            idle_shutdown_seconds: 60,
            connections: 2,
            jobs_waiting: 1,
            jobs_running: 1,
            policies_known: 1,
            in_flight: 1,
            rails: rails(),
            keyring: "ok".into(),
            log: Some("/home/alice/.local/state/acq/log/0123456789ab/mock/daemon.log".into()),
        },
        Response::Quote { quote: quote() },
        Response::Dashboard {
            pid: 4242,
            version: "0.0.1".into(),
            contract: "0123456789ab".into(),
            provider: "mock".into(),
            uptime_seconds: 61,
            connections: 2,
            logged_in: true,
            username: Some("Alice#1234".into()),
            access_expires_in_seconds: Some(3500),
            keyring: "ok".into(),
            in_flight: 1,
            policies: vec![PolicyStatus {
                policy: "stash-request-limit@Alice#1234".into(),
                endpoints: vec!["stash@Alice#1234".into()],
                rules: vec![rule()],
                next_safe_in_seconds: 0.0,
                last_observed_seconds_ago: 4.5,
                sends_since: 3,
                headers: json!({ "x-rate-limit-policy": "stash-request-limit" }),
            }],
            policyless_endpoints: vec!["profile@Alice#1234".into()],
            jobs: vec![job()],
            sends: vec![SendRecord {
                seconds_ago: 1.5,
                endpoint: "stash@Alice#1234".into(),
                method: "GET".into(),
                url: "http://127.0.0.1:1234/stash/Standard/t1".into(),
                outcome: "200 OK".into(),
                ok: true,
            }],
            rails: rails(),
            errors: vec![ErrorRecord {
                seconds_ago: 9.0,
                message: "submit refused: not logged in — run `acq auth`".into(),
            }],
        },
        Response::Error {
            kind: ErrorKind::UnknownJob,
            message: "no job 99".into(),
        },
        Response::Event { job: job() },
        Response::ResyncRequired { missed: 300 },
    ]
}

/// The outcome a `result` carries, one sample per variant: `result`'s own
/// sample above is a success, so a failure's fields are pinned here —
/// a parent's, carrying its children's tally (C23, a parent job submits
/// children), the shape a plain failure shares with `children` absent.
/// The success is a parent's whose tally counts a skipped child (C231, a
/// moot job ends skipped); the failure's tally has none, and carries
/// neither key.
fn outcome_name(o: &Outcome) -> &'static str {
    match o {
        Outcome::Success { .. } => "success",
        Outcome::Failure { .. } => "failure",
        Outcome::Cancelled => "cancelled",
        Outcome::Skipped { .. } => "skipped",
    }
}

fn outcomes() -> Vec<Outcome> {
    let tally = Children {
        done: 2,
        skipped: 1,
        skipped_ids: vec![45],
        ..Children::default()
    };
    vec![
        Outcome::Success {
            payload: json!({ "tabs_listed": 3, "children": tally }),
        },
        Outcome::Failure {
            error: "1 of 3 child jobs failed, 2 done".into(),
            kind: Some(FailureKind::Children),
            children: Some(Children {
                done: 2,
                failed: 1,
                cancelled: 0,
                failed_ids: vec![44],
                ..Children::default()
            }),
            payload: None,
        },
        Outcome::Cancelled,
        Outcome::Skipped {
            reason:
                "not sent: the stash listing stored for pc \"Standard\" (fetched 3m ago) names \
                     no tab \"t9\" that stands; a stashes job for pc \"Standard\" fetches the \
                     listing again"
                    .into(),
        },
    ]
}

// ---- the pins -----------------------------------------------------------

#[test]
fn c85_every_request_variant_has_a_pinned_wire_shape() {
    let samples: Vec<(&str, Request)> = requests()
        .into_iter()
        .map(|r| (request_name(&r), r))
        .collect();
    pin(
        "request",
        &variants_of::<Request>(json!({ "req": "__none__" })),
        &samples,
    );
}

#[test]
fn c85_every_response_variant_has_a_pinned_wire_shape() {
    let samples: Vec<(&str, Response)> = responses()
        .into_iter()
        .map(|r| (response_name(&r), r))
        .collect();
    pin(
        "response",
        &variants_of::<Response>(json!({ "resp": "__none__" })),
        &samples,
    );
}

#[test]
fn c85_every_outcome_variant_has_a_pinned_wire_shape() {
    let samples: Vec<(&str, Outcome)> = outcomes()
        .into_iter()
        .map(|o| (outcome_name(&o), o))
        .collect();
    pin(
        "outcome",
        &variants_of::<Outcome>(json!({ "outcome": "__none__" })),
        &samples,
    );
}

/// C231 (a moot job ends skipped): the job states are a closed set whose
/// wire names a fixture pins, each spelled by `Display` as on the wire,
/// which is the word a ledger row records and [`JobState::from_word`]
/// reads back; `skipped` is terminal. A tally with no skipped child
/// reads and writes without either of their keys, as one from before
/// them did.
#[test]
fn c231_the_job_states_are_pinned_and_a_tally_without_skipped_is_unchanged() {
    let names: Vec<Value> = JobState::ALL
        .iter()
        .map(|s| serde_json::to_value(s).unwrap())
        .collect();
    let listed: BTreeSet<String> = names
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        listed,
        variants_of::<JobState>(json!("__none__")),
        "JobState::ALL is not the type's variants"
    );
    assert_eq!(listed.len(), JobState::ALL.len(), "a state listed twice");
    for (state, name) in JobState::ALL.iter().zip(&names) {
        assert_eq!(name, &json!(state.to_string()), "{state:?}");
        assert_eq!(JobState::from_word(&state.to_string()), Some(*state));
    }
    assert_eq!(JobState::from_word("unlisted"), None);
    assert!(JobState::Skipped.is_terminal());
    if let Some(problem) = check("job_states", &Value::Array(names)) {
        panic!(
            "the job-state set changed: a wire change, asked of the owner before it is built (C170), and reviewed as this diff:\n{problem}"
        );
    }
    let old = json!({ "done": 2, "failed": 1, "cancelled": 0, "failed_ids": [44] });
    let read: Children = serde_json::from_value(old.clone()).expect("an old tally reads");
    assert_eq!((read.skipped, read.skipped_ids.len()), (0, 0));
    assert_eq!(serde_json::to_value(&read).expect("serializable"), old);
}

/// C165 (a job's record says when, and a failed job says what kind of
/// failure it is; retired, its reason is this comment): `JobInfo`, a
/// job's result and its ledger row carry `submitted_at`, `started_at` and
/// `finished_at`, each absent until it happens, on the daemon's one clock
/// (each set at its transition: the daemon's `tests/queue.rs`); a
/// failure's outcome carries a `kind` from the closed list the protocol
/// names (the pin below); and each frontend gives the times in words and
/// offers the way on for the kind in its own terms (the verbs crate's
/// `tests/documents.rs`). Additive: no field renamed or removed. An agent
/// could not tell from a job when its fetch landed or failed, nor branch
/// on a failure without reading its sentence.
///
/// Here: each time is absent until it happens, and a record or a result from before the times reads with
/// none and writes as it was read; the ages are a frontend's, never on
/// a record the daemon sends.
#[test]
fn c165_a_jobs_times_are_absent_until_they_happen_and_an_old_record_reads_without_them() {
    let mut waiting = job();
    waiting.retries = 0;
    waiting.times = JobTimes {
        submitted_at: Some(1_800_000_000),
        ..JobTimes::default()
    };
    let wire = serde_json::to_value(&waiting).expect("serializable");
    assert_eq!(wire["submitted_at"], json!(1_800_000_000), "{wire}");
    for absent in [
        "started_at",
        "finished_at",
        "submitted_at_age",
        "started_at_age",
        "finished_at_age",
    ] {
        assert!(wire.get(absent).is_none(), "{absent}: {wire}");
    }
    let mut old = serde_json::to_value(job()).expect("serializable");
    let object = old.as_object_mut().expect("an object");
    object.retain(|key, _| !key.ends_with("_at"));
    let read: JobInfo = serde_json::from_value(old.clone()).expect("an old record reads");
    assert_eq!(read.times, JobTimes::default());
    assert_eq!(serde_json::to_value(&read).expect("serializable"), old);
    let result: Response = serde_json::from_value(json!({
        "resp": "result", "id": 7, "outcome": { "outcome": "cancelled" }
    }))
    .expect("an older daemon's result reads");
    let Response::Result { times, .. } = result else {
        panic!("{result:?}")
    };
    assert_eq!(times, JobTimes::default());
}

/// A plain failure, as every daemon before the tally wrote it and every
/// non-parent failure still is, reads with `children` absent (C23).
#[test]
fn c23_a_failure_without_children_reads_and_writes_without_the_field() {
    let plain: Outcome =
        serde_json::from_value(json!({ "outcome": "failure", "error": "boom" })).expect("reads");
    let Outcome::Failure {
        error,
        children,
        payload,
        ..
    } = &plain
    else {
        panic!("{plain:?}")
    };
    assert_eq!((error.as_str(), children), ("boom", &None));
    assert_eq!(
        payload, &None,
        "a failure from before the payload reads without one"
    );
    assert_eq!(
        serde_json::to_value(&plain).expect("serializable"),
        json!({ "outcome": "failure", "error": "boom" })
    );
}

/// C144 (the daemon reports no success it did not earn): a failure that
/// kept what its job fetched carries it as `payload` and round-trips
/// whole; one without serialises as every failure before the field did
/// (the test above).
#[test]
fn c144_a_failure_with_a_payload_round_trips() {
    let kept = Outcome::failure_keeping(
        "fetched, but the store could not record it: disk full",
        json!({ "params": { "league": "Standard" }, "body": { "stashes": [] } }),
    );
    let wire = serde_json::to_value(&kept).expect("serializable");
    assert_eq!(
        wire,
        json!({
            "outcome": "failure",
            "error": "fetched, but the store could not record it: disk full",
            "kind": "not_recorded",
            "payload": { "params": { "league": "Standard" }, "body": { "stashes": [] } },
        })
    );
    let back: Outcome = serde_json::from_value(wire.clone()).expect("reads");
    assert_eq!(serde_json::to_value(&back).expect("serializable"), wire);
}

/// C152 (the journal's path a field of its own): the rails status a
/// daemon from before the field wrote reads with `journal_path` absent,
/// and `stopping` (C133, the one exit) as false; a key this build does
/// not know is skipped, not refused — the struct carries no
/// `deny_unknown_fields`. Neither reader meets the
/// other's daemon in use (C10, the single-version handshake: the field
/// moves the contract revision, so an observer reports the other daemon
/// by its identity alone); this pins that the document itself is read
/// leniently whichever way it travels.
#[test]
fn c152_the_rails_status_reads_without_the_journal_path_and_past_an_unknown_key() {
    let before = json!({
        "halted": null,
        "refresh_failed": null,
        "sends": 0,
        "max_sends": null,
        "journal": "NOT WRITTEN — journal /srv/runs/sends.jsonl could not be opened: denied",
    });
    let read: RailsStatus = serde_json::from_value(before).expect("reads");
    assert_eq!(read.journal_path, None);
    assert!(
        !read.stopping,
        "a daemon that never says it is stopping is not"
    );
    let mut later = serde_json::to_value(rails()).expect("serializable");
    later["a_later_field"] = json!("kept for a later build");
    let read: RailsStatus = serde_json::from_value(later).expect("reads past the key");
    assert_eq!(read, rails());
}

/// C210 (an account is its id on the socket): the login's answer gives
/// the id of who signed in, absent where no login has succeeded. An
/// answer from before the field reads with none, and one with a key this
/// build does not know, as a build from before the field meets it, reads
/// past it. Neither is met in use (C10, the single-version handshake).
#[test]
fn c210_the_logins_answer_reads_without_the_id_and_past_an_unknown_key() {
    let answers = responses();
    let auth = answers.iter().find(|r| response_name(r) == "auth");
    let whole = serde_json::to_value(auth.expect("the sample")).expect("serializable");
    let mut before = whole.clone();
    before
        .as_object_mut()
        .expect("an object")
        .shift_remove("login_uuid");
    let read: Response = serde_json::from_value(before.clone()).expect("reads");
    assert!(
        matches!(
            &read,
            Response::Auth {
                login_ok: Some(_),
                login_uuid: None,
                ..
            }
        ),
        "{read:?}"
    );
    assert_eq!(serde_json::to_value(&read).expect("serializable"), before);
    let mut later = whole.clone();
    later["a_later_field"] = json!("kept for a later build");
    let read: Response = serde_json::from_value(later).expect("reads past the key");
    assert_eq!(serde_json::to_value(&read).expect("serializable"), whole);
}

/// The four bootstrap frames, and their lenient readers: a frame keyed
/// on the name alone is read, every other field optional, unknown
/// fields ignored — the property that lets any two revisions identify
/// each other and lets a human stop a daemon across a mismatch.
#[test]
fn c85_the_bootstrap_plane_is_pinned_and_read_leniently() {
    let mut bootstrap = variants_of::<Bootstrap>(json!({ "req": "__none__" }));
    for reply in variants_of::<BootstrapReply>(json!({ "resp": "__none__" })) {
        // The reply plane's `hello` is a distinct frame from the request's.
        bootstrap.insert(if reply == "hello" {
            "hello_reply".into()
        } else {
            reply
        });
    }
    pin(
        "bootstrap",
        &bootstrap,
        &[
            (
                "hello",
                serde_json::to_value(Bootstrap::Hello {
                    version: "0.0.1".into(),
                    contract: "0123456789ab".into(),
                    world: "/home/alice/.local/share/acq/store".into(),
                })
                .unwrap(),
            ),
            (
                "daemon_stop",
                serde_json::to_value(Bootstrap::DaemonStop).unwrap(),
            ),
            (
                "hello_reply",
                serde_json::to_value(BootstrapReply::Hello {
                    version: "0.0.1".into(),
                    contract: "0123456789ab".into(),
                    artifact: Some(artifact()),
                    pid: 4242,
                    provider: "mock".into(),
                    world: "/home/alice/.local/share/acq/store".into(),
                })
                .unwrap(),
            ),
            (
                "stopping",
                serde_json::to_value(BootstrapReply::Stopping).unwrap(),
            ),
        ],
    );

    // A future client's hello: extra fields, a field reshaped, none of
    // this build's fields at all (a client from before the identity split
    // sent `client_version` alone).
    assert_eq!(
        Bootstrap::read(br#"{"req":"hello","contract":{"rev":"x"},"world":"/w"}"#),
        Some(Bootstrap::Hello {
            version: UNKNOWN.into(),
            contract: UNKNOWN.into(),
            world: "/w".into(),
        })
    );
    assert_eq!(
        Bootstrap::read(br#"{"req":"hello","client_version":"0.0.1 (runtime 0123456789ab)"}"#),
        Some(Bootstrap::Hello {
            version: UNKNOWN.into(),
            contract: UNKNOWN.into(),
            world: UNKNOWN.into(),
        })
    );
    assert_eq!(
        Bootstrap::read(
            br#"{"req":"hello","version":"9.9.9","contract":"ffffffffffff","extra":1}"#
        ),
        Some(Bootstrap::Hello {
            version: "9.9.9".into(),
            contract: "ffffffffffff".into(),
            world: UNKNOWN.into(),
        })
    );
    assert_eq!(
        Bootstrap::read(br#"{"req":"daemon_stop","reason":"upgrade"}"#),
        Some(Bootstrap::DaemonStop)
    );
    assert_eq!(Bootstrap::read(br#"{"req":"list"}"#), None);
    assert_eq!(Bootstrap::read(b"not json"), None);
    assert_eq!(Bootstrap::read(br#"{"resp":"hello"}"#), None);

    // A future daemon's hello: identified as foreign, never unparsed —
    // with the artifact read when it is whole, dropped when it is not.
    assert_eq!(
        BootstrapReply::read(
            br#"{"resp":"hello","version":"9.9.9","contract":"ffffffffffff","artifact":{"path":"/w/acqd","len":1,"mtime_ns":2,"dev":3,"ino":4,"sha256":"ab","future":true},"pid":7,"provider":"ggg","world":"/w"}"#
        ),
        Some(BootstrapReply::Hello {
            version: "9.9.9".into(),
            contract: "ffffffffffff".into(),
            artifact: Some(Artifact {
                file: FileIdentity {
                    path: "/w/acqd".into(),
                    len: 1,
                    mtime_ns: 2,
                    dev: 3,
                    ino: 4,
                },
                sha256: "ab".into(),
            }),
            pid: 7,
            provider: "ggg".into(),
            world: "/w".into(),
        })
    );
    assert_eq!(
        BootstrapReply::read(
            br#"{"resp":"hello","version":"9.9.9","contract":"ffffffffffff","artifact":{"sha256":"ab"},"pid":7,"provider":"ggg"}"#
        ),
        Some(BootstrapReply::Hello {
            version: "9.9.9".into(),
            contract: "ffffffffffff".into(),
            artifact: None,
            pid: 7,
            provider: "ggg".into(),
            world: UNKNOWN.into(),
        })
    );
    // A daemon from before the identity split: `daemon_version` alone.
    assert_eq!(
        BootstrapReply::read(
            br#"{"resp":"hello","daemon_version":"0.0.1 (runtime 0123456789ab)","pid":7,"provider":"mock"}"#
        ),
        Some(BootstrapReply::Hello {
            version: UNKNOWN.into(),
            contract: UNKNOWN.into(),
            artifact: None,
            pid: 7,
            provider: "mock".into(),
            world: UNKNOWN.into(),
        })
    );
    assert_eq!(
        BootstrapReply::read(br#"{"resp":"hello"}"#),
        Some(BootstrapReply::Hello {
            version: UNKNOWN.into(),
            contract: UNKNOWN.into(),
            artifact: None,
            pid: 0,
            provider: UNKNOWN.into(),
            world: UNKNOWN.into(),
        })
    );
    assert_eq!(
        BootstrapReply::read(br#"{"resp":"stopping","world":"/w"}"#),
        Some(BootstrapReply::Stopping)
    );
    let error = br#"{"resp":"error","kind":"future_kind","message":"busy"}"#;
    assert_eq!(BootstrapReply::read(error), None);
    assert_eq!(error_message(error).as_deref(), Some("busy"));
    assert_eq!(error_message(br#"{"resp":"ack"}"#), None);

    // The bootstrap requests are not versioned requests, and the versioned
    // parser refuses them: one parser per plane.
    for frame in [
        r#"{"req":"hello","version":"x","contract":"y"}"#,
        r#"{"req":"daemon_stop"}"#,
    ] {
        assert!(serde_json::from_str::<Request>(frame).is_err(), "{frame}");
    }
    for frame in [
        r#"{"resp":"hello","version":"x","contract":"y","pid":1,"provider":"mock"}"#,
        r#"{"resp":"stopping"}"#,
    ] {
        assert!(serde_json::from_str::<Response>(frame).is_err(), "{frame}");
    }
}

/// The error-kind set is closed: its wire names are a fixture, a kind is
/// required on every error frame, and an unknown name does not parse.
#[test]
fn c85_the_error_kind_set_is_closed_and_pinned() {
    let names: Vec<Value> = ErrorKind::ALL
        .iter()
        .map(|k| serde_json::to_value(k).unwrap())
        .collect();
    let listed: BTreeSet<String> = names
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        listed,
        variants_of::<ErrorKind>(json!("__none__")),
        "ErrorKind::ALL is not the type's variants"
    );
    assert_eq!(listed.len(), ErrorKind::ALL.len(), "a kind listed twice");
    for (kind, name) in ErrorKind::ALL.iter().zip(&names) {
        assert_eq!(name, &json!(kind.as_str()), "{kind:?}");
        assert_eq!(
            serde_json::from_value::<ErrorKind>(name.clone()).unwrap(),
            *kind
        );
    }
    if let Some(problem) = check("error_kinds", &Value::Array(names)) {
        panic!("the error-kind set changed — a protocol change, reviewed as this diff:\n{problem}");
    }
    assert!(
        serde_json::from_str::<Response>(r#"{"resp":"error","message":"x"}"#).is_err(),
        "an error frame without a kind is not this version's"
    );
    assert!(
        serde_json::from_str::<Response>(r#"{"resp":"error","kind":"halted","message":"x"}"#)
            .is_err(),
        "a kind outside the closed set does not parse"
    );
}

/// C165 (a failed job says what kind of failure it is): the failure-kind
/// set is closed, its wire names a fixture; a failure from before the
/// field reads with none, and a name outside the set does not parse.
#[test]
fn c165_the_failure_kind_set_is_closed_and_pinned() {
    let names: Vec<Value> = FailureKind::ALL
        .iter()
        .map(|k| serde_json::to_value(k).unwrap())
        .collect();
    let listed: BTreeSet<String> = names
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        listed,
        variants_of::<FailureKind>(json!("__none__")),
        "FailureKind::ALL is not the type's variants"
    );
    assert_eq!(listed.len(), FailureKind::ALL.len(), "a kind listed twice");
    for (kind, name) in FailureKind::ALL.iter().zip(&names) {
        assert_eq!(name, &json!(kind.as_str()), "{kind:?}");
    }
    if let Some(problem) = check("failure_kinds", &Value::Array(names)) {
        panic!(
            "the failure-kind set changed — a protocol change, reviewed as this diff:\n{problem}"
        );
    }
    let old: Outcome =
        serde_json::from_value(json!({ "outcome": "failure", "error": "boom" })).expect("reads");
    assert!(
        matches!(old, Outcome::Failure { kind: None, .. }),
        "{old:?}"
    );
    let kept = Outcome::failure(FailureKind::NotFound, "GET /stash/S/t returned 404");
    assert_eq!(
        serde_json::to_value(&kept).unwrap(),
        json!({ "outcome": "failure", "error": "GET /stash/S/t returned 404", "kind": "not_found" })
    );
    assert!(
        serde_json::from_value::<Outcome>(
            json!({ "outcome": "failure", "error": "x", "kind": "cloudflare" })
        )
        .is_err(),
        "a kind outside the closed set does not parse"
    );
}

/// C166 (the job list is paged): `list` with no field is the first page
/// of open jobs at the default size, and each field reads by its word;
/// the last page's answer carries no `next`.
#[test]
fn c166_a_bare_list_is_the_first_page_of_open_jobs() {
    let bare: Request = serde_json::from_str(r#"{"req":"list"}"#).unwrap();
    assert!(
        matches!(
            bare,
            Request::List {
                state: ListState::Open,
                limit: LIST_LIMIT_DEFAULT,
                after: None,
            }
        ),
        "{bare:?}"
    );
    for (word, state) in [
        ("open", ListState::Open),
        ("finished", ListState::Finished),
        ("all", ListState::All),
    ] {
        let read: Request = serde_json::from_value(
            json!({ "req": "list", "state": word, "limit": LIST_LIMIT_MAX }),
        )
        .unwrap();
        assert!(
            matches!(read, Request::List { state: s, limit: LIST_LIMIT_MAX, after: None } if s == state),
            "{word}: {read:?}"
        );
        assert_eq!(state.as_str(), word);
    }
    let last = serde_json::to_value(Response::Jobs {
        jobs: Vec::new(),
        next: None,
        counts: ListCounts::default(),
    })
    .unwrap();
    assert!(last.get("next").is_none(), "{last}");
}

/// C85: every versioned request refuses a field it does not know, and
/// serde's words name it; the bootstrap plane's `hello` and `daemon_stop`
/// still read past one. Each request variant is tried with its fixture
/// plus one unknown field, so a variant that would read past one fails
/// here by name.
#[test]
fn c85_a_versioned_request_refuses_a_field_it_does_not_know() {
    for request in requests() {
        let name = request_name(&request);
        let mut wire = serde_json::to_value(&request).unwrap();
        wire.as_object_mut()
            .unwrap()
            .insert("stat".into(), json!("finished"));
        let refused = serde_json::from_value::<Request>(wire).unwrap_err();
        assert!(
            refused.to_string().contains("unknown field `stat`"),
            "{name}: {refused}"
        );
    }
    let misspelled = serde_json::from_str::<Request>(r#"{"req":"list","stat":"finished"}"#)
        .unwrap_err()
        .to_string();
    assert!(misspelled.contains("unknown field `stat`"), "{misspelled}");
    assert_eq!(
        Bootstrap::read(br#"{"req":"hello","version":"1","contract":"c","world":"/w","stat":1}"#),
        Some(Bootstrap::Hello {
            version: "1".into(),
            contract: "c".into(),
            world: "/w".into(),
        })
    );
    assert_eq!(
        Bootstrap::read(br#"{"req":"daemon_stop","stat":1}"#),
        Some(Bootstrap::DaemonStop)
    );
}

/// The frame bound is a wire fact both sides share.
#[test]
fn c85_the_frame_bound_is_pinned() {
    if let Some(problem) = check("frame", &json!({ "max_frame_bytes": MAX_FRAME_BYTES })) {
        panic!("the frame bound changed:\n{problem}");
    }
}

/// C144 (the daemon reports no success it did not earn): a logout's
/// answer carries what the keyring did as a field, so no frontend reads
/// it from a sentence a username can forge. The field round-trips in each
/// of its three words; every other ack, and an older daemon's logout, is
/// the bare ack, read with no outcome (unknown).
#[test]
fn c144_the_logout_answer_carries_the_keyring_outcome_as_a_field() {
    for (outcome, word) in [
        (KeyringOutcome::Cleared, "cleared"),
        (KeyringOutcome::Off, "off"),
        (KeyringOutcome::Failed, "failed"),
    ] {
        let wire = serde_json::to_value(Response::Ack {
            keyring: Some(outcome),
        })
        .unwrap();
        assert_eq!(wire, json!({ "resp": "ack", "keyring": word }));
        assert_eq!(outcome.as_str(), word);
        let read: Response = serde_json::from_value(wire).unwrap();
        assert!(
            matches!(read, Response::Ack { keyring: Some(k) } if k == outcome),
            "{read:?}"
        );
    }
    assert_eq!(
        serde_json::to_value(Response::Ack { keyring: None }).unwrap(),
        json!({ "resp": "ack" })
    );
    let bare: Response = serde_json::from_str(r#"{"resp":"ack"}"#).unwrap();
    assert!(matches!(bare, Response::Ack { keyring: None }), "{bare:?}");
}
