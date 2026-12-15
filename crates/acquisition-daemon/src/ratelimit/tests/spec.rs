//! The limiter's spec (C33): the tables of reports and the sends since
//! against the wait they must produce, and the choke point's sends against
//! a local server.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

// ---- the spec: test tables -------------------------------------------------
//
// Each row: a policy's headers as the server sent them, when the counted
// sends they answered were answered (seconds before "now"), the sends since
// the last, and the wait the limiter must compute (C219, a lane's count).
// Times are exact because the limiter's arithmetic is; the tolerance only
// absorbs float rounding.

use super::*;
use crate::provider::Provider;
use crate::testing::{HANG, ParkingClock};
use crate::transport::{self, BASE, Hold, InProcess, Reply};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};

/// The API base of a choke point whose test sends no bearer: a port
/// nothing listens on.
const NO_BEARER_API: &str = "http://127.0.0.1:9";

/// A choke point on a parking clock (C158, time moves by the test's own
/// hand): nothing passes between a send and the check after it, so a
/// wait the limiter computes is exact. Rails disabled.
/// Over the refusing transport (C161): a send is refused in-process, in
/// the test support's words, wherever it is addressed. Every choke point
/// the spec builds is in-process ([`parked_over`]) except the real-wiring
/// tests of the production transport, which build theirs by name.
/// The production choke point over a ladder in memory on its own clock,
/// for a test that sends through the production transport to a local
/// server.
fn production_choke(
    clock: Arc<dyn Clock>,
    rails: Arc<Rails>,
    provider: &Provider,
) -> Arc<ChokePoint> {
    let ladder = crate::ladder::Ladder::open(None, clock.clone(), rails.news().clone());
    Arc::new(ChokePoint::with_clock_and_rails(
        clock, rails, ladder, provider,
    ))
}

fn parked_choke() -> Arc<ChokePoint> {
    parked_over(transport::refusing(&Hold::new()))
}

/// [`parked_choke`] over `transport`.
fn parked_over(transport: InProcess) -> Arc<ChokePoint> {
    ChokePoint::with_transport(
        Arc::new(ParkingClock::new()),
        Arc::new(Rails::disabled()),
        &Provider::mock(NO_BEARER_API),
        Box::new(transport),
    )
}

/// One path's answer on the spec's in-process server ([`answering`]),
/// run once, when its request arrives: in the send's first poll.
type Answer1 = Box<dyn FnOnce() -> Pending<'static, Reply> + Send>;

/// `response`'s bytes, answered at once.
fn answer(response: String) -> Answer1 {
    Box::new(move || Box::pin(async move { Reply::Bytes(response) }))
}

/// The arrival announced on `arrived`, then `response`'s head at once
/// and its body withheld until `release` fires.
fn held_body(
    response: String,
    arrived: oneshot::Sender<()>,
    release: oneshot::Receiver<()>,
) -> Answer1 {
    Box::new(move || {
        let _ = arrived.send(());
        Box::pin(async move { Reply::Held(response, release) })
    })
}

/// The arrival announced on `arrived`, then `response` whole once
/// `release` fires.
fn held_whole(
    response: String,
    arrived: oneshot::Sender<()>,
    release: oneshot::Receiver<()>,
) -> Answer1 {
    Box::new(move || {
        let _ = arrived.send(());
        Box::pin(async move {
            let _ = release.await;
            Reply::Bytes(response)
        })
    })
}

/// The spec's in-process server (C161), at [`BASE`]: each request
/// answered once by the answer `paths` names for its path, run in the
/// send's first poll; a path it does not name, or a second request on
/// one, refused in words that name it. The requests it took, as
/// "<method> <path>", in order, come back.
fn answering(paths: Vec<(&'static str, Answer1)>) -> (InProcess, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let took = seen.clone();
    let paths = Mutex::new(paths.into_iter().collect::<HashMap<_, _>>());
    let transport = InProcess::new(&Hold::new(), move |request: crate::mockggg::HttpRequest| {
        took.lock()
            .unwrap()
            .push(format!("{} {}", request.method, request.path));
        let answer = paths.lock().unwrap().remove(request.path.as_str());
        match answer {
            Some(answer) => answer(),
            None => {
                let words = format!(
                    "the spec's server answers each of its paths once, and {} {} came",
                    request.method, request.path
                );
                Box::pin(async move { Reply::Failed(words) }) as Pending<'static, Reply>
            }
        }
    });
    (transport, seen)
}

/// The URL of `path` on the spec's in-process server.
fn at(path: &str) -> String {
    format!("{BASE}{path}")
}

/// A row of the pacing table.
struct Row {
    name: &'static str,
    claims: &'static str,
    headers: &'static [(&'static str, &'static str)],
    /// Seconds before now at which counted sends were each handed off and
    /// answered at once by the headers above, oldest first: the last one's
    /// report is the lane's.
    reports: &'static [f64],
    /// The counted sends since, in handoff order: each ended that many
    /// seconds before now with no report, or unanswered (`None`).
    since: &'static [Option<f64>],
    expect_wait: f64,
}

const CHAR_LIST: &[(&str, &str)] = &[
    ("x-rate-limit-policy", "character-list-request-limit"),
    ("x-rate-limit-rules", "Account"),
    ("x-rate-limit-account", "2:10:60,5:300:300"),
];

fn with_state(
    base: &[(&'static str, &'static str)],
    state: &'static str,
) -> Vec<(&'static str, &'static str)> {
    let mut v = base.to_vec();
    v.push(("x-rate-limit-account-state", state));
    v
}

fn parse(headers: &[(&str, &str)]) -> Result<Policy, PolicyParseError> {
    Policy::parse(|k| {
        headers
            .iter()
            .find(|(h, _)| *h == k)
            .map(|(_, v)| v.to_string())
    })
}

fn parse_single_window(
    limit_period: u64,
    limit_restriction: u64,
    state_period: u64,
    active_restriction: u64,
) -> Result<Policy, PolicyParseError> {
    let limit = format!("1:{limit_period}:{limit_restriction}");
    let state = format!("1:{state_period}:{active_restriction}");
    Policy::parse(|key| match key {
        "x-rate-limit-policy" => Some("bounded-policy".into()),
        "x-rate-limit-rules" => Some("Account".into()),
        "x-rate-limit-account" => Some(limit.clone()),
        "x-rate-limit-account-state" => Some(state.clone()),
        _ => None,
    })
}

fn retry(raw: Option<&str>) -> RetryAfter {
    parse_retry_after(|key| {
        (key == "retry-after")
            .then(|| raw.map(str::to_string))
            .flatten()
    })
}

/// `exchange` under the hang ceiling (C137: a hang's bound, never a
/// measure): a real-wiring test's whole exchange and its completion
/// waits, since the production client keeps no timeout and the choke
/// point's deadline is on a clock such a test moves by hand, if at all.
async fn within_hang<T>(exchange: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(HANG, exchange)
        .await
        .expect("the real-wiring exchange hung")
}

/// A real listener answering one request with `response`, for the
/// real-wiring tests of the production transport alone (C161).
async fn serve_one_raw(response: String) -> (String, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/test", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = [0; 4096];
        let _ = stream.read(&mut request).await.unwrap();
        stream.write_all(response.as_bytes()).await.unwrap();
    });
    (url, task)
}

fn raw_response(status: &str, rate_headers: &str, content_length: usize, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{rate_headers}Content-Type: application/json\r\nContent-Length: {content_length}\r\nConnection: close\r\n\r\n{body}"
    )
}

fn full_rate_headers(policy: &str, retry_after: Option<u64>) -> String {
    let retry_after = retry_after
        .map(|seconds| format!("Retry-After: {seconds}\r\n"))
        .unwrap_or_default();
    format!(
        "X-Rate-Limit-Policy: {policy}\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 2:10:60\r\nX-Rate-Limit-Account-State: 1:10:0\r\n{retry_after}"
    )
}

/// Replay a row's reports: a counted send handed off and answered at once
/// by the row's headers at each instant, oldest first.
fn run(
    limiter: &mut Limiter,
    endpoint: &str,
    headers: &[(&str, &str)],
    history: &[f64],
    now: Instant,
) {
    let policy = parse(headers);
    for &ago in history {
        let at = now - Duration::from_secs_f64(ago);
        limiter
            .observe(endpoint, policy.clone(), serde_json::Value::Null, true, at)
            .expect("table rows carry Full matching policies");
    }
}

fn far_future() -> Instant {
    Instant::now() + Duration::from_secs(24 * 3600)
}

fn assert_wait(name: &str, got: Duration, expect: f64) {
    let got = got.as_secs_f64();
    assert!(
        (got - expect).abs() < 0.01,
        "{name}: expected wait {expect}s, limiter said {got}s"
    );
}

#[test]
fn n5_header_contract_parses() {
    let p = parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")).expect("policy");
    assert_eq!(p.name, "character-list-request-limit");
    assert_eq!(p.rules.len(), 1);
    let r = &p.rules[0];
    assert_eq!(r.name, "Account");
    assert_eq!(
        r.limits,
        vec![
            Window {
                max_hits: 2,
                period_secs: 10,
                restriction_secs: 60
            },
            Window {
                max_hits: 5,
                period_secs: 300,
                restriction_secs: 300
            },
        ]
    );
    assert_eq!(
        r.state,
        vec![
            WindowState {
                hits: 1,
                period_secs: 10,
                restricted_secs: 0
            },
            WindowState {
                hits: 1,
                period_secs: 300,
                restricted_secs: 0
            },
        ]
    );
}

#[test]
fn retry_after_is_independent_of_full_policy_validity() {
    let mut headers = with_state(CHAR_LIST, "1:10:0,1:300:0");
    headers.push(("retry-after", "not-a-number"));
    assert!(parse(&headers).is_ok(), "Retry-After is not part of Full");
    assert_eq!(
        parse_retry_after(|key| headers
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| value.to_string())),
        RetryAfter::Malformed {
            raw: "not-a-number".into()
        }
    );
}

/// The token endpoint's one-window shape (N33), as observed.
const TOKEN_SHAPE: &[(&str, &str)] = &[
    ("x-rate-limit-policy", "token-request-limit"),
    ("x-rate-limit-rules", "Ip"),
    ("x-rate-limit-ip", "60:30:30"),
    ("x-rate-limit-ip-state", "2:30:0"),
];

/// The trade site's three-window shape (N30), as observed.
const TRADE_SHAPE: &[(&str, &str)] = &[
    ("x-rate-limit-policy", "trade-policy"),
    ("x-rate-limit-rules", "Ip"),
    ("x-rate-limit-ip", "5:1:10,20:10:60,100:60:300"),
    ("x-rate-limit-ip-state", "1:1:0,1:10:0,1:60:0"),
];

#[test]
fn full_policy_accepts_observed_one_and_three_window_shapes() {
    let token = parse(TOKEN_SHAPE).unwrap();
    assert_eq!(token.rules[0].limits.len(), 1, "N33");

    let trade = parse(TRADE_SHAPE).unwrap();
    assert_eq!(trade.rules[0].limits.len(), 3, "N30");
}

/// A log line names a rule by the scope GGG documents, `Client` among
/// them, and anything else as outside GGG's. Kills the mutant `delete
/// match arm "Client" in rule_label`, which says "a rule outside GGG's"
/// for a `Client` rule.
#[test]
fn a_documented_scope_is_labelled_by_its_name() {
    for scope in ["Ip", "Account", "Client"] {
        assert_eq!(rule_label(scope), scope);
    }
    assert_eq!(rule_label("Realm"), "a rule outside GGG's");
}

/// A missing rule header is named by its rule in GGG's spelling, read
/// back from the lowercased header key. Kills the mutants `replace
/// capitalise -> String with String::new()` and `with "xyzzy".into()`,
/// each of which names the rule as outside GGG's.
#[test]
fn a_missing_rule_header_names_its_rule_in_gggs_spelling() {
    let error = parse(&[
        ("x-rate-limit-policy", "token-request-limit"),
        ("x-rate-limit-rules", "Ip"),
    ])
    .unwrap_err();
    assert_eq!(error.to_string(), "missing the limits header of rule Ip");
}

/// A rate line says a window is restricted only while its restriction
/// runs: at zero seconds it says nothing of one, at one second it says
/// so. The tie at zero decides a word, so it is pinned, not listed. Kills
/// the mutants `replace > with == in rate_words`, `with <` and `with >=`
/// on `restricted_secs > 0`.
#[test]
fn a_rate_line_says_restricted_only_while_a_restriction_runs() {
    let words = |state: &str| {
        rate_words(&serde_json::json!({
            "x-rate-limit-policy": "token-request-limit",
            "x-rate-limit-rules": "Ip",
            "x-rate-limit-ip": "60:30:30",
            "x-rate-limit-ip-state": state,
        }))
    };
    assert_eq!(words("2:30:0"), "rate Ip 2/60 per 30s");
    assert_eq!(words("2:30:1"), "rate Ip 2/60 per 30s, restricted 1s");
    // A field that was no text, which the snapshot keeps as its
    // placeholder, is unreadable as the parser found it on the wire.
    assert_eq!(
        rate_words(&serde_json::json!({
            "x-rate-limit-policy": "<non-utf8>",
            "x-rate-limit-rules": "Ip",
            "x-rate-limit-ip": "60:30:30",
            "x-rate-limit-ip-state": "2:30:1",
        })),
        "unreadable rate headers"
    );
}

/// Every partial or malformed header set D8 names, each refused whole.
const D8_REJECTED: &[(&str, &[(&str, &str)])] = &[
    ("missing policy", &[]),
    ("empty policy", &[("x-rate-limit-policy", "  ")]),
    (
        "missing rules",
        &[("x-rate-limit-policy", "character-request-limit")],
    ),
    (
        "empty rules",
        &[("x-rate-limit-policy", "p"), ("x-rate-limit-rules", "")],
    ),
    (
        "empty rule name",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account,"),
            ("x-rate-limit-account", "2:10:60"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "missing rule state",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60"),
        ],
    ),
    (
        "short triplet",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "long triplet",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60:9"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "non-numeric triplet",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "two:10:60"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "zero limit hits",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "0:10:60"),
            ("x-rate-limit-account-state", "0:10:0"),
        ],
    ),
    (
        "zero limit period",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:0:60"),
            ("x-rate-limit-account-state", "1:0:0"),
        ],
    ),
    (
        "zero state period",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60"),
            ("x-rate-limit-account-state", "1:0:0"),
        ],
    ),
    (
        // `u64::from_str` takes a leading `+`; the digits-only check before
        // it is what refuses one.
        "signed field",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "+2:10:60"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "hit count outside u32",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "4294967296:10:60"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "window-count mismatch",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60,5:300:300"),
            ("x-rate-limit-account-state", "1:10:0"),
        ],
    ),
    (
        "period mismatch",
        &[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60"),
            ("x-rate-limit-account-state", "1:11:0"),
        ],
    ),
];

#[test]
fn d8_full_header_grammar_rejects_every_partial_or_malformed_shape() {
    for (name, headers) in D8_REJECTED {
        assert!(parse(headers).is_err(), "{name} unexpectedly parsed");
    }
}

/// The operational bounds as their docs state them, a full day, written
/// as a number rather than read from the constants: a bound read from its
/// own constant moves with it: `24 * 60 + 60`, which would refuse GGG's
/// observed 1,800 s period, would leave every bound test green.
const A_DAY_SECS: u64 = 86_400;

#[test]
fn policy_deadline_fields_accept_the_operational_bounds() {
    let cases = [
        ("limit period", A_DAY_SECS, 0, A_DAY_SECS, 0),
        ("limit restriction", 1, A_DAY_SECS, 1, 0),
        ("state period", A_DAY_SECS, 0, A_DAY_SECS, 0),
        ("active restriction", 1, 0, 1, A_DAY_SECS),
    ];
    for (name, limit_period, limit_restriction, state_period, active_restriction) in cases {
        assert!(
            parse_single_window(
                limit_period,
                limit_restriction,
                state_period,
                active_restriction,
            )
            .is_ok(),
            "{name} maximum was rejected"
        );
    }
}

#[test]
fn policy_deadline_fields_reject_one_above_the_operational_bounds() {
    let cases = [
        ("limit period", A_DAY_SECS + 1, 0, A_DAY_SECS, 0),
        ("limit restriction", 1, A_DAY_SECS + 1, 1, 0),
        ("state period", A_DAY_SECS, 0, A_DAY_SECS + 1, 0),
        ("active restriction", 1, 0, 1, A_DAY_SECS + 1),
    ];
    for (name, limit_period, limit_restriction, state_period, active_restriction) in cases {
        assert!(
            matches!(
                parse_single_window(
                    limit_period,
                    limit_restriction,
                    state_period,
                    active_restriction,
                ),
                Err(PolicyParseError::OutOfRangeTriplet { .. })
            ),
            "{name} one-above value did not return PolicyParseError"
        );
    }
}

#[test]
fn observe_and_wait_for_are_total_at_and_above_deadline_bounds() {
    let now = Instant::now();
    let mut limiter = Limiter::new();
    limiter
        .observe(
            "/max-period",
            parse_single_window(
                MAX_POLICY_PERIOD_SECS,
                MAX_POLICY_RESTRICTION_SECS,
                MAX_POLICY_PERIOD_SECS,
                0,
            ),
            serde_json::Value::Null,
            true,
            now,
        )
        .expect("maximum period remains observable");
    assert!(limiter.wait_for("/max-period", now) > Duration::ZERO);

    limiter
        .observe(
            "/max-restriction",
            parse_single_window(
                1,
                MAX_POLICY_RESTRICTION_SECS,
                1,
                MAX_POLICY_RESTRICTION_SECS,
            ),
            serde_json::Value::Null,
            true,
            now,
        )
        .expect("maximum active restriction remains observable");
    assert!(limiter.wait_for("/max-restriction", now) > Duration::ZERO);

    let rejected = limiter.observe(
        "/rejected",
        parse_single_window(
            MAX_POLICY_PERIOD_SECS + 1,
            MAX_POLICY_RESTRICTION_SECS + 1,
            MAX_POLICY_PERIOD_SECS + 1,
            MAX_POLICY_RESTRICTION_SECS + 1,
        ),
        serde_json::Value::Null,
        true,
        now,
    );
    assert!(matches!(
        rejected,
        Err(PolicyObservationError::Parse(
            PolicyParseError::OutOfRangeTriplet { .. }
        ))
    ));
    // A counted send whose report was refused, on a lane no report has
    // reached: a minute (C219).
    assert_eq!(limiter.wait_for("/rejected", now), UNREACHED_WAIT);
}

/// The pacing rows: a lane's report and its sends since against the wait
/// (C219, a lane's count).
fn pacing_rows() -> Vec<Row> {
    vec![
        Row {
            name: "unknown endpoint sends immediately",
            claims: "no headers seen yet — nothing to obey (HEAD-at-boot is a later step, N16)",
            headers: &[],
            reports: &[],
            since: &[],
            expect_wait: 0.0,
        },
        Row {
            name: "under both windows",
            claims: "N25 post-increment: 1 of 2 used → go",
            headers: with_state(CHAR_LIST, "1:10:0,1:300:0").leak(),
            reports: &[0.0],
            since: &[],
            expect_wait: 0.0,
        },
        Row {
            name: "initial window saturated",
            claims: "C219: a window its report shows full is full until one period and 100 ms after the report came (3 s ago); no bucket pads it (N62)",
            headers: with_state(CHAR_LIST, "2:10:0,2:300:0").leak(),
            reports: &[3.0],
            since: &[],
            expect_wait: 10.0 + 0.1 - 3.0,
        },
        Row {
            name: "sustained window saturated",
            claims: "the same of the second window: 300 s and 100 ms after the report (200 s ago)",
            headers: with_state(CHAR_LIST, "1:10:0,5:300:0").leak(),
            reports: &[200.0],
            since: &[],
            expect_wait: 300.0 + 0.1 - 200.0,
        },
        Row {
            name: "both windows saturated → the later one wins",
            claims: "max over saturated windows",
            headers: with_state(CHAR_LIST, "2:10:0,5:300:0").leak(),
            reports: &[3.0],
            since: &[],
            expect_wait: 300.0 + 0.1 - 3.0,
        },
        Row {
            name: "stash-list's 60 s sustained window",
            claims: "each window frees one period after the report, whatever its place in the rule (Q4's classification and its buckets are gone, N62)",
            headers: &[
                ("x-rate-limit-policy", "stash-list-request-limit"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", "10:15:60,30:60:300"),
                ("x-rate-limit-account-state", "10:15:0,30:60:0"),
            ],
            reports: &[0.0],
            since: &[],
            expect_wait: 60.0 + 0.1,
        },
        Row {
            name: "the token policy's one window",
            claims: "N33's single-window token-request-limit pads nothing either: 30 s and 100 ms",
            headers: &[
                ("x-rate-limit-policy", "token-request-limit"),
                ("x-rate-limit-rules", "Ip"),
                ("x-rate-limit-ip", "60:30:30"),
                ("x-rate-limit-ip-state", "60:30:0"),
            ],
            reports: &[0.0],
            since: &[],
            expect_wait: 30.0 + 0.1,
        },
        Row {
            name: "a full report of hits this daemon never sent",
            claims: "N23/N24: counters persist across restarts and other tools share the account; everything a report counts had arrived by the time it came, so the window frees one period after it",
            headers: with_state(CHAR_LIST, "2:10:0,2:300:0").leak(),
            reports: &[0.0],
            since: &[],
            expect_wait: 10.0 + 0.1,
        },
        Row {
            name: "server says 1/2 after two of our sends",
            claims: "invariant 2: a report replaces the lane's count, up or down — two sends 3 s and 0 s ago, and the last report counts one → go",
            headers: with_state(CHAR_LIST, "1:10:0,1:300:0").leak(),
            reports: &[3.0, 0.0],
            since: &[],
            expect_wait: 0.0,
        },
        Row {
            name: "over-full window",
            claims: "N25: a report over the max frees no sooner than a full one: one period after it came",
            headers: with_state(CHAR_LIST, "3:10:0,3:300:0").leak(),
            reports: &[1.0],
            since: &[],
            expect_wait: 10.0 + 0.1 - 1.0,
        },
        Row {
            name: "the window frees at one period and 100 ms",
            claims: "the instant the report is 10.1 s old the window is free (the tie, pinned)",
            headers: with_state(CHAR_LIST, "2:10:0,2:300:0").leak(),
            reports: &[10.1],
            since: &[],
            expect_wait: 0.0,
        },
        Row {
            name: "the window is full just before",
            claims: "50 ms before, it is full for those 50 ms",
            headers: with_state(CHAR_LIST, "2:10:0,2:300:0").leak(),
            reports: &[10.05],
            since: &[],
            expect_wait: 0.05,
        },
        Row {
            name: "restriction active",
            claims: "C216: the limiter paces by the count alone, from the report (10.1 - 5); what the restriction asks is a closure, the ladder's",
            headers: with_state(CHAR_LIST, "2:10:30,2:300:0").leak(),
            reports: &[5.0],
            since: &[],
            expect_wait: 10.0 + 0.1 - 5.0,
        },
        Row {
            name: "N26 observed burst: 15 sends at 0.2s spacing on stash-request-limit",
            claims: "N26: the send after the one whose report filled the window waits one period after that report",
            headers: &[
                ("x-rate-limit-policy", "stash-request-limit"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", "15:10:60,30:300:300"),
                ("x-rate-limit-account-state", "15:10:0,15:300:0"),
            ],
            reports: &[
                2.8, 2.6, 2.4, 2.2, 2.0, 1.8, 1.6, 1.4, 1.2, 1.0, 0.8, 0.6, 0.4, 0.2, 0.0,
            ],
            since: &[],
            expect_wait: 10.0 + 0.1,
        },
        Row {
            name: "a send since that brought no report fills the window",
            claims: "C219: the report (1 of 2, 3 s ago) plus a send since that ended 1 s ago with none is full, and the send's end moves the report's time: 10.1 - 1",
            headers: with_state(CHAR_LIST, "1:10:0,1:300:0").leak(),
            reports: &[3.0],
            since: &[Some(1.0)],
            expect_wait: 10.0 + 0.1 - 1.0,
        },
        Row {
            name: "once the window frees, only the unanswered count",
            claims: "C219: the report (1 of 2, 20 s ago) plus one unanswered send is full by count, but past one period after the report only the one unanswered counts → go",
            headers: with_state(CHAR_LIST, "1:10:0,1:300:0").leak(),
            reports: &[20.0],
            since: &[None],
            expect_wait: 0.0,
        },
        Row {
            name: "a window its unanswered sends fill",
            claims: "C219: one unanswered send fills a window of one past its period, and only its answer frees it: ask again in a second",
            headers: &[
                ("x-rate-limit-policy", "one-a-minute"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", "1:60:60"),
                ("x-rate-limit-account-state", "0:60:0"),
            ],
            reports: &[90.0],
            since: &[None],
            expect_wait: 1.0,
        },
    ]
}

#[test]
fn pacing_table() {
    for row in pacing_rows() {
        let now = far_future();
        let mut limiter = Limiter::new();
        run(&mut limiter, "/ep", row.headers, row.reports, now);
        for since in row.since {
            let id = limiter.issue("/ep", true);
            if let Some(ago) = since {
                limiter.end(id, now - Duration::from_secs_f64(*ago), true);
            }
        }
        let got = limiter.wait_for("/ep", now);
        assert_wait(
            &format!("{} [{}]", row.name, row.claims),
            got,
            row.expect_wait,
        );
    }
}

#[test]
fn n6_same_policy_name_shares_counters_across_endpoints() {
    let now = far_future();
    let mut l = Limiter::new();
    let p = parse(&with_state(CHAR_LIST, "1:10:0,1:300:0"));
    l.observe(
        "/character",
        p.clone(),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(4),
    )
    .unwrap();
    l.observe(
        "/character/pc",
        p,
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(2),
    )
    .unwrap();
    // One lane: a send on the first route that brought no report joins
    // the count the second route's report holds, 1 of 2, and fills it
    // from its end.
    let lost = l.issue("/character", true);
    l.end(lost, now, true);
    assert_wait("shared", l.wait_for("/character", now), 10.0 + 0.1);
    assert_wait("shared", l.wait_for("/character/pc", now), 10.0 + 0.1);
}

#[test]
fn n6_n7_different_policies_are_independent() {
    let now = far_future();
    let mut l = Limiter::new();
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "2:10:0,2:300:0")),
        serde_json::Value::Null,
        true,
        now,
    )
    .unwrap();
    let stash = parse(&[
        ("x-rate-limit-policy", "stash-list-request-limit"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "10:15:60,30:60:300"),
        ("x-rate-limit-account-state", "1:15:0,1:60:0"),
    ]);
    l.observe("/stash/Standard", stash, serde_json::Value::Null, true, now)
        .unwrap();
    assert!(l.wait_for("/character", now) > Duration::ZERO);
    assert_eq!(l.wait_for("/stash/Standard", now), Duration::ZERO);
}

#[test]
fn n24_an_uncounted_send_is_no_send_since() {
    let now = far_future();
    let mut l = Limiter::new();
    let p = parse(&with_state(CHAR_LIST, "1:10:0,1:300:0"));
    l.observe("/character", p, serde_json::Value::Null, false, now)
        .unwrap();
    // A HEAD out, unanswered, on a window one send from full.
    let _head = l.issue("/character", false);
    assert_eq!(l.statuses(now)[0].sends_since, 0);
    assert_eq!(l.wait_for("/character", now), Duration::ZERO);
}

#[test]
fn n23_a_heads_full_report_holds_the_window_whoever_filled_it() {
    // Our sends are all older than the window; a HEAD at `now` (N24:
    // uncounted) reports the window saturated by someone else. The report
    // is the count, and everything it counts had arrived by the time it
    // came → full until one period after it.
    let now = far_future();
    let mut l = Limiter::new();
    let p = parse(&with_state(CHAR_LIST, "2:10:0,2:300:0"));
    l.observe(
        "/character",
        p.clone(),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(30),
    )
    .unwrap();
    l.observe(
        "/character",
        p.clone(),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(25),
    )
    .unwrap();
    l.observe("/character", p, serde_json::Value::Null, false, now)
        .unwrap();
    assert_wait("all unknown", l.wait_for("/character", now), 10.0 + 0.1);
}

/// C219: the limiter is live while a lane's wait runs or a send is
/// unanswered, and not past either, the idle verdict's one clause from it.
#[test]
fn c219_is_live_while_a_wait_runs_or_a_send_is_unanswered() {
    let now = far_future();
    let mut l = Limiter::new();
    assert!(!l.is_live(now));
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
        serde_json::Value::Null,
        true,
        now,
    )
    .unwrap();
    assert!(!l.is_live(now), "a report under its limits holds nothing");
    let send = l.issue("/character", true);
    assert!(l.is_live(now), "a send unanswered");
    l.end(send, now, true);
    // It brought no report: 2 of 2 until 10.1 s after its end.
    assert!(l.is_live(now + Duration::from_millis(10_099)));
    assert!(!l.is_live(now + Duration::from_millis(10_100)));

    // A lane no report has reached holds a minute after a counted send
    // that brought none.
    let unreached = l.issue("/league", true);
    l.end(unreached, now, true);
    assert!(l.is_live(now + UNREACHED_WAIT - Duration::from_millis(1)));
    assert!(!l.is_live(now + UNREACHED_WAIT));
}

#[test]
fn n9_new_definition_replaces_old() {
    let now = far_future();
    let mut l = Limiter::new();
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "2:10:0,2:300:0")),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(1),
    )
    .unwrap();
    assert!(l.wait_for("/character", now) > Duration::ZERO);
    // GGG loosens the policy: 4 per 10s now, and we've used 2.
    let loosened = parse(&[
        ("x-rate-limit-policy", "character-list-request-limit"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "4:10:60,5:300:300"),
        ("x-rate-limit-account-state", "2:10:0,2:300:0"),
    ]);
    l.observe("/character", loosened, serde_json::Value::Null, true, now)
        .unwrap();
    assert_eq!(l.wait_for("/character", now), Duration::ZERO);
}

/// N9: a report of a new shape replaces the held one, and the sends since
/// stay: they are still on GGG's counter.
#[test]
fn n9_a_new_shape_replaces_the_report_and_keeps_the_sends_since() {
    let now = far_future();
    let mut l = Limiter::new();
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(2),
    )
    .unwrap();
    // A HEAD handed off, then a send, then the HEAD's report, with a 20 s
    // window: the send started after the HEAD's request, so it is one of
    // the sends since.
    let head = l.issue("/character", false);
    let send = l.issue("/character", true);
    l.heard(
        head,
        "/character",
        parse(&[
            ("x-rate-limit-policy", "character-list-request-limit"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:20:90,8:300:600"),
            ("x-rate-limit-account-state", "1:20:0,1:300:0"),
        ]),
        serde_json::Value::Null,
        200,
        now - Duration::from_secs(1),
    )
    .unwrap();
    l.end(head, now - Duration::from_secs(1), true);
    assert_eq!(l.statuses(now)[0].sends_since, 1, "the send since stays");
    l.end(send, now, true);
    assert_wait(
        "1 reported + 1 since fills the new 20 s window from the send's end",
        l.wait_for("/character", now),
        20.0 + 0.1,
    );
}

/// C219 run forward: each simulated send starts when the lane allows, at
/// least 200 ms after the one before (C222, a send's start), and is
/// answered at once by a report of the count it makes.
#[test]
fn eta_simulates_the_pacing_rule_forward() {
    let now = far_future();
    let mut l = Limiter::new();
    // 2 per 10s and 5 per 300s; the last report, at this instant, 2 and 2.
    run(
        &mut l,
        "/character",
        &with_state(CHAR_LIST, "2:10:0,2:300:0"),
        &[4.0, 0.0],
        now,
    );
    // Head of queue: one period and 100 ms after the report.
    assert_wait("head", l.eta_for("/character", 0, now), 10.1);
    // One ahead: the head's report counts 1 of 2 (the full window freed,
    // and nothing is unanswered) and 3 of 5: the next goes the spacing
    // behind it.
    assert_wait("one ahead", l.eta_for("/character", 1, now), 10.3);
    // Two ahead: 2 of 2 again, a period after the second's report.
    assert_wait("two ahead", l.eta_for("/character", 2, now), 20.4);
    // Three ahead: the 300 s window is 5 of 5 at 20.4.
    assert_wait("three ahead", l.eta_for("/character", 3, now), 320.5);
}

/// A policy of one roomy window under `name`, for the lane tests: its
/// count never holds a send.
fn roomy(name: &str) -> Policy {
    parse(&[
        ("x-rate-limit-policy", name),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "100:60:60"),
        ("x-rate-limit-account-state", "1:60:0"),
    ])
    .unwrap()
}

/// C222 (a send's start) at the limiter: a send out holds its lane, and
/// only its lane. While a send on a route is unanswered, a send on that
/// route is refused as busy, and a send on another route, its own lane,
/// goes once the spacing allows; at its end its lane frees.
#[test]
fn c222_a_busy_lane_refuses_and_another_admits() {
    let now = far_future();
    let mut l = Limiter::new();
    for (route, policy) in [("a", "p"), ("b", "q")] {
        l.observe(
            route,
            Ok(roomy(policy)),
            serde_json::Value::Null,
            false,
            now,
        )
        .unwrap();
    }
    let out = l.hand_off("a", true, now);
    let later = now + SPACING;
    assert_eq!(l.admit("a", later), Admission::Busy, "its own lane");
    assert_eq!(l.admit("b", later), Admission::Go, "another lane");
    l.end(out, later, true);
    assert_eq!(l.admit("a", later), Admission::Go, "its lane freed");
}

/// C222: a send counts against the lane its route is on now. Route `x`
/// and route `w` share policy `q`'s lane, `y` is on policy `p`'s; `x`'s
/// send is out. Its report names `p`: from then `y`, on the lane `x`
/// joined, is busy, and `w`, on the lane `x` left, goes.
#[test]
fn c222_a_report_that_moves_a_route_moves_its_send_with_it() {
    let now = far_future();
    let mut l = Limiter::new();
    for (route, policy) in [("x", "q"), ("w", "q"), ("y", "p")] {
        l.observe(
            route,
            Ok(roomy(policy)),
            serde_json::Value::Null,
            false,
            now,
        )
        .unwrap();
    }
    let out = l.hand_off("x", true, now);
    let later = now + SPACING;
    assert_eq!(l.admit("w", later), Admission::Busy, "w shares x's lane");
    assert_eq!(l.admit("y", later), Admission::Go, "y's lane is free");
    l.heard(
        out,
        "x",
        Ok(roomy("p")),
        serde_json::Value::Null,
        200,
        later,
    )
    .unwrap_err();
    assert_eq!(
        l.admit("y", later),
        Admission::Busy,
        "x's send moved onto y's lane"
    );
    assert_eq!(l.admit("w", later), Admission::Go, "and off w's");
}

/// C222's spacing at the limiter: a start 199 ms after another, on
/// another lane, waits the 1 ms left; at 200 ms it goes. The spacing is
/// the wait every reader sees: `wait_for` and the ETA.
#[test]
fn c222_a_start_199_ms_after_another_waits_1_ms() {
    let now = far_future();
    let mut l = Limiter::new();
    let out = l.hand_off("a", true, now);
    l.end(out, now, true);
    let soon = now + Duration::from_millis(199);
    assert_eq!(
        l.admit("b", soon),
        Admission::Wait(Duration::from_millis(1))
    );
    assert_eq!(l.wait_for("b", soon), Duration::from_millis(1));
    assert_eq!(l.eta_for("b", 0, soon), Duration::from_millis(1));
    assert_eq!(l.admit("b", now + SPACING), Admission::Go);
}

/// Reported hits this daemon never sent — a restart probe reads counters
/// this daemon didn't produce (N24), and other tools share the account's
/// windows (N23) — pace the forward simulation too, not only the
/// head-of-queue wait. Breaker: simulate the sends alone, from a count
/// of zero, and "one ahead" reads 0.
#[test]
fn eta_counts_reported_hits_the_local_history_never_saw() {
    let now = far_future();
    let mut l = Limiter::new();
    // A probe teaches 1-of-2 used in the 10s window; nothing was sent.
    l.observe(
        "/character",
        Ok(parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")).unwrap()),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    assert_wait("head goes now", l.eta_for("/character", 0, now), 0.0);
    // The head's report counts the probe-reported hit and its own: 2 of
    // 2, so the second waits one period after it, never 0.
    assert_wait("one ahead", l.eta_for("/character", 1, now), 10.1);
    // A count, never sends materialized: 299 of 300 and a u32 near its
    // end each fill the window with the head's own send, and neither
    // loops nor stalls.
    let mut l = Limiter::new();
    let big = [
        ("x-rate-limit-policy", "big-window"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "300:60:60"),
        ("x-rate-limit-account-state", "299:60:0"),
    ];
    l.observe(
        "/big",
        Ok(parse(&big).unwrap()),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    assert_wait("head under 299/300", l.eta_for("/big", 0, now), 0.0);
    assert_wait("second under 299/300", l.eta_for("/big", 1, now), 60.1);
    let mut l = Limiter::new();
    let absurd = [
        ("x-rate-limit-policy", "absurd-window"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "4000000000:60:60"),
        ("x-rate-limit-account-state", "3999999999:60:0"),
    ];
    l.observe(
        "/absurd",
        Ok(parse(&absurd).unwrap()),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    assert_wait(
        "head under an absurd count",
        l.eta_for("/absurd", 0, now),
        0.0,
    );
    assert_wait(
        "second under an absurd count",
        l.eta_for("/absurd", 1, now),
        60.1,
    );
}

/// The mirror of the test above: the server reports fewer hits than this
/// daemon has sent. A report replaces the lane's count, up or down
/// (invariant 2), in the forward simulation as in admission: the head
/// goes now, as `pacing_table`'s lower-count row has it, and so does the
/// one behind it. Breaker: count the sends before the report again, and
/// "one ahead" waits.
#[test]
fn eta_follows_a_lower_reported_count_down() {
    let now = far_future();
    let mut l = Limiter::new();
    // 3 per 10s. Our three sends were answered 2s, 1s and 0s ago, and the
    // last report counts 1 of 3.
    let headers = [
        ("x-rate-limit-policy", "lower-count-window"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "3:10:60,10:300:300"),
        ("x-rate-limit-account-state", "1:10:0,1:300:0"),
    ];
    run(&mut l, "/lower", &headers, &[2.0, 1.0, 0.0], now);
    assert_wait(
        "admission follows the report",
        l.wait_for("/lower", now),
        0.0,
    );
    assert_wait("head goes now", l.eta_for("/lower", 0, now), 0.0);
    // The head's report counts 2 of 3, and the next goes the spacing
    // behind it.
    assert_wait("one ahead", l.eta_for("/lower", 1, now), 0.2);
    // Its report counts 3 of 3: one period after it.
    assert_wait("two ahead", l.eta_for("/lower", 2, now), 10.3);
}

/// `etas_for` is `eta_for` at every queue position, over queues long
/// enough for the windows to fill and free many times, under a two-window
/// policy, one a probe taught, the token policy's single window and a
/// 299-of-300 window.
#[test]
fn etas_for_is_eta_for_at_every_position() {
    let now = far_future();
    let mut cases: Vec<(Limiter, &str)> = Vec::new();

    let mut l = Limiter::new();
    run(
        &mut l,
        "/character",
        &with_state(CHAR_LIST, "2:10:0,2:300:0"),
        &[4.0, 0.0],
        now,
    );
    cases.push((l, "/character"));

    let mut l = Limiter::new();
    l.observe(
        "/character",
        Ok(parse(&with_state(CHAR_LIST, "1:10:0,4:300:0")).unwrap()),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    cases.push((l, "/character"));

    let mut l = Limiter::new();
    let token = [
        ("x-rate-limit-policy", "token-request-limit"),
        ("x-rate-limit-rules", "Ip"),
        ("x-rate-limit-ip", "60:30:30"),
        ("x-rate-limit-ip-state", "1:30:0"),
    ];
    run(&mut l, "oauth-token", &token, &[0.0], now);
    cases.push((l, "oauth-token"));

    let mut l = Limiter::new();
    let big = [
        ("x-rate-limit-policy", "big-window"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "300:60:60"),
        ("x-rate-limit-account-state", "299:60:0"),
    ];
    l.observe(
        "/big",
        Ok(parse(&big).unwrap()),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    cases.push((l, "/big"));

    for (l, endpoint) in &cases {
        let etas = l.etas_for(endpoint, 700, now);
        for k in [0, 1, 2, 57, 299, 300, 699] {
            assert_eq!(
                etas[k],
                l.eta_for(endpoint, k as u32, now),
                "{endpoint} at {k}"
            );
        }
        assert_eq!(etas[0], l.wait_for(endpoint, now), "{endpoint}");
        assert!(etas.windows(2).all(|w| w[0] <= w[1]), "{endpoint}");
        assert!(etas[699] > etas[0], "{endpoint}: {:?}", etas[699]);
    }
    assert!(Limiter::new().etas_for("/unknown", 3, now) == [0, 1, 2].map(|k| SPACING * k));
    assert!(cases[0].0.etas_for("/character", 0, now).is_empty());
}

/// A fixed-seed SplitMix64: the fuzz below is the same on every run and
/// every machine, with no RNG dependency.
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `0..=max`.
    fn upto(&mut self, max: u64) -> u64 {
        self.next() % (max + 1)
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.upto(from.len() as u64 - 1) as usize]
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.upto(99) < percent
    }
}

/// A policy the parser would refuse as well as accept: one or two rules
/// of one to three windows, periods 0 to 1800 s, max hits including 0,
/// reported hits around the limit and some active restrictions.
fn fuzz_policy(rng: &mut SplitMix, name: &str) -> Policy {
    let rules = (0..1 + rng.upto(1))
        .map(|i| {
            let windows = 1 + rng.upto(2);
            let mut limits = Vec::new();
            let mut state = Vec::new();
            for _ in 0..windows {
                let period_secs = if rng.chance(60) {
                    rng.pick(&[0, 1, 2, 5, 10, 30, 60, 300, 1800])
                } else {
                    rng.upto(1800)
                };
                let max_hits = if rng.chance(60) {
                    rng.pick(&[0, 1, 2, 3, 5, 10, 30])
                } else {
                    rng.upto(40) as u32
                };
                limits.push(Window {
                    max_hits,
                    period_secs,
                    restriction_secs: rng.upto(600),
                });
                state.push(WindowState {
                    hits: rng.upto(u64::from(max_hits) + 3) as u32,
                    period_secs,
                    restricted_secs: if rng.chance(20) { 1 + rng.upto(119) } else { 0 },
                });
            }
            Rule {
                name: ["Account", "Ip"][i as usize].to_string(),
                limits,
                state,
            }
        })
        .collect();
    Policy {
        name: name.to_string(),
        rules,
    }
}

/// The same policy under its name with new reported state and limits:
/// a dynamic change within its shape, or with one period moved, a new
/// shape (N9: either replaces the report, and the sends since stay).
fn fuzz_rekey(rng: &mut SplitMix, policy: &Policy) -> Policy {
    let mut next = policy.clone();
    let reshape = rng.chance(30);
    for rule in &mut next.rules {
        for (limit, state) in rule.limits.iter_mut().zip(&mut rule.state) {
            limit.max_hits = rng.upto(40) as u32;
            state.hits = rng.upto(u64::from(limit.max_hits) + 3) as u32;
            if reshape && rng.chance(50) {
                limit.period_secs = rng.upto(1800);
                state.period_secs = limit.period_secs;
            }
        }
    }
    next
}

/// C219's events in orders drawn from a fixed seed, held to what the
/// listing's one pass promises: over one or two rules of one to three
/// windows, periods 0 to 1800 s and max hits including 0, reported hits
/// and active restrictions, sends handed off and answered out of order
/// and at instants out of order, reports of older requests, new
/// definitions of the policy under its name, 429s, HEADs, sends that end
/// with no report and sends left unanswered, the limiter neither panics
/// nor stalls, its head ETA is its wait, and `etas_for` is `eta_for` at
/// every position, never falling.
#[test]
fn etas_for_is_eta_for_over_fuzzed_event_orders() {
    const STATES: usize = 1_000;
    const POSITIONS: usize = 160;
    let now = far_future();
    let mut rng = SplitMix(0x5eed_2f0c_a11e_7a5e);
    let endpoint = "/fuzz";
    for case in 0..STATES {
        let name = rng.pick(&["fuzz-policy", "token-request-limit", "stash-request-limit"]);
        let mut policy = fuzz_policy(&mut rng, name);
        let mut limiter = Limiter::new();
        // An offset from now: mostly the past, as far back as twice the
        // longest window, and sometimes a little after now.
        let at = |rng: &mut SplitMix| {
            if rng.chance(10) {
                now + Duration::from_millis(rng.upto(60_000))
            } else {
                now - Duration::from_millis(rng.upto(3_600_000))
            }
        };
        let first = at(&mut rng);
        if rng.chance(30) {
            limiter
                .observe(
                    endpoint,
                    Ok(policy.clone()),
                    serde_json::Value::Null,
                    false,
                    first,
                )
                .unwrap();
        } else {
            let _ = limiter.observe(
                endpoint,
                Ok(policy.clone()),
                serde_json::Value::Null,
                true,
                first,
            );
        }
        // Sends handed off and not yet answered, answered in any order.
        let mut out: Vec<SendId> = Vec::new();
        for _ in 0..rng.upto(40) {
            let when = at(&mut rng);
            match rng.upto(9) {
                0 => policy = fuzz_rekey(&mut rng, &policy),
                1 | 2 => out.push(limiter.issue(endpoint, !rng.chance(20))),
                3 if !out.is_empty() => {
                    // An answer with no report: the exchange ends.
                    let id = out.remove(rng.upto(out.len() as u64 - 1) as usize);
                    limiter.end(id, when, true);
                }
                4 if !out.is_empty() => {
                    // A 429 or a 2xx with a report, then its end.
                    let id = out.remove(rng.upto(out.len() as u64 - 1) as usize);
                    let status = if rng.chance(30) { 429 } else { 200 };
                    let _ = limiter.heard(
                        id,
                        endpoint,
                        Ok(policy.clone()),
                        serde_json::Value::Null,
                        status,
                        when,
                    );
                    limiter.end(id, at(&mut rng), true);
                }
                5 => {
                    let _ = limiter.observe(
                        endpoint,
                        Ok(policy.clone()),
                        serde_json::Value::Null,
                        false,
                        when,
                    );
                }
                _ => {
                    let _ = limiter.observe(
                        endpoint,
                        Ok(policy.clone()),
                        serde_json::Value::Null,
                        true,
                        when,
                    );
                }
            }
        }
        let etas = limiter.etas_for(endpoint, POSITIONS, now);
        assert_eq!(
            etas[0],
            limiter.wait_for(endpoint, now),
            "state {case}: {policy:?}"
        );
        assert!(
            etas.windows(2).all(|w| w[0] <= w[1]),
            "state {case}: {policy:?}"
        );
        for k in [0, 1, 7, 99, POSITIONS - 1] {
            assert_eq!(
                etas[k],
                limiter.eta_for(endpoint, k as u32, now),
                "state {case} at {k}: {policy:?}"
            );
        }
        let _ = (limiter.statuses(now), limiter.is_live(now));
    }
}

/// C223 (a route's opening) at the limiter: a HEAD's report teaches its
/// route's lane without counting (N24); one with no usable report (N20's
/// shapes) leaves the route on a lane of its own. The end that frees a
/// HEAD's lane opens its route, unless the answer was a block or a 401;
/// a route excused from its HEAD is never due one.
#[test]
fn c223_a_heads_end_opens_its_route_and_its_report_teaches_without_counting() {
    let now = far_future();
    let mut l = Limiter::new();
    assert_eq!(l.endpoint_state("/character"), EndpointState::Unknown);
    assert!(l.head_due("/character"));

    let head = l.hand_off("/character", false, now);
    l.heard(
        head,
        "/character",
        parse(&with_state(CHAR_LIST, "2:10:0,2:300:0")),
        serde_json::Value::Null,
        200,
        now,
    )
    .unwrap();
    assert!(l.head_due("/character"), "its headers open nothing");
    l.end(head, now, true);
    assert!(!l.head_due("/character"), "its end opens the route");
    assert_eq!(
        l.endpoint_state("/character"),
        EndpointState::Policy("character-list-request-limit".into())
    );
    assert_eq!(l.statuses(now)[0].sends_since, 0);
    // Server says 2/2 from hits we never made: full until one period
    // after the report.
    assert_wait("residue via a HEAD", l.wait_for("/character", now), 10.1);

    // N20 shapes: 2xx but no policy header, or (the Dec-2023 regression)
    // a policy name with no rule definitions. The route learns nothing,
    // and is opened all the same: its first GET teaches it.
    let shapes: [(&str, &[(&str, &str)]); 2] = [
        ("/stash", &[]),
        (
            "/stash/x",
            &[("x-rate-limit-policy", "stash-request-limit")],
        ),
    ];
    for (route, headers) in shapes {
        let head = l.hand_off(route, false, now);
        l.heard(
            head,
            route,
            parse(headers),
            serde_json::Value::Null,
            200,
            now,
        )
        .unwrap_err();
        l.end(head, now, true);
        assert_eq!(l.endpoint_state(route), EndpointState::Unknown, "{route}");
        assert!(!l.head_due(route), "{route}");
    }

    // A block's or a 401's end opens nothing: the next send is a HEAD.
    let head = l.hand_off("/fetch", false, now);
    l.end(head, now, false);
    assert!(l.head_due("/fetch"));

    // Opened per account: another account's key is still due its HEAD.
    assert!(l.head_due("/character@other"));

    // Excused: the token route, and a route declared so, under any
    // account.
    assert!(!l.head_due(TOKEN_ROUTE));
    l.declare_excused("/profile");
    assert!(!l.head_due("/profile"));
    assert!(!l.head_due("/profile@acct"));
}

/// Non-Full headers cannot update the policy definition: the report is
/// kept as it was, and the counted send behind them is one of its sends
/// since (C219).
fn assert_report_kept_and_the_send_counted(state: &PolicyState, before: &Policy, since: usize) {
    assert_eq!(
        state.policy, *before,
        "non-Full headers cannot update the report"
    );
    assert_eq!(state.since.len(), since, "the send stays counted");
}

#[test]
fn malformed_observation_never_erases_a_known_policy() {
    let now = far_future();
    let mut l = Limiter::new();
    let raw = serde_json::json!({ "source": "established" });
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
        raw.clone(),
        true,
        now,
    )
    .unwrap();
    let original = l
        .policies
        .get("character-list-request-limit")
        .unwrap()
        .policy
        .clone();
    let result = l.observe("/character", parse(&[]), serde_json::Value::Null, true, now);
    assert!(matches!(result, Err(PolicyObservationError::Parse(_))));
    assert_eq!(
        l.endpoint_state("/character"),
        EndpointState::Policy("character-list-request-limit".into())
    );
    let state = l.policies.get("character-list-request-limit").unwrap();
    assert_eq!(
        state.raw, raw,
        "non-Full headers cannot replace observation"
    );
    // The definition is untouched; the send the server may have counted
    // (N35's 503) is counted.
    assert_report_kept_and_the_send_counted(state, &original, 1);

    let result = l.observe("/token", parse(&[]), serde_json::Value::Null, true, now);
    assert!(matches!(result, Err(PolicyObservationError::Parse(_))));
    assert_eq!(l.endpoint_state("/token"), EndpointState::Unknown);
}

/// #474's row (C219): a counted send whose report names another policy
/// than its route's. The route moves to the named policy's lane, whose
/// report it is, and its next send waits by that lane; the send stays
/// counted on the lane it started on, as one with no report there, so
/// that lane's other routes wait one period after its end. The log's
/// reason is still the mismatch.
#[test]
fn c219_a_report_naming_another_policy_moves_its_route_and_counts_the_send_where_it_started() {
    let now = far_future();
    let mut limiter = Limiter::new();
    for route in ["/character", "/character/pc"] {
        limiter
            .observe(
                route,
                parse(&[
                    ("x-rate-limit-policy", "character-list-request-limit"),
                    ("x-rate-limit-rules", "Account"),
                    ("x-rate-limit-account", "2:10:60,5:300:300"),
                    ("x-rate-limit-account-state", "1:10:0,1:300:0"),
                ]),
                serde_json::json!({ "source": "established" }),
                true,
                now - Duration::from_secs(2),
            )
            .unwrap();
    }
    let mismatch = parse(&[
        ("x-rate-limit-policy", "renamed-policy"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "2:10:60,5:300:300"),
        ("x-rate-limit-account-state", "1:10:0,1:300:0"),
    ]);
    let send = limiter.issue("/character", true);
    assert!(matches!(
        limiter.heard(
            send,
            "/character",
            mismatch,
            serde_json::json!({ "source": "mismatch" }),
            200,
            now - Duration::from_secs(1),
        ),
        Err(PolicyObservationError::PolicyMismatch { .. })
    ));
    limiter.end(send, now, true);

    assert_eq!(
        limiter.endpoint_state("/character"),
        EndpointState::Policy("renamed-policy".into()),
        "the route moved to the lane its report names"
    );
    assert_eq!(
        limiter.wait_for("/character", now),
        Duration::ZERO,
        "its next send waits by that lane: 1 of 2"
    );
    let old = limiter
        .policies
        .get("character-list-request-limit")
        .unwrap();
    assert_eq!(old.raw, serde_json::json!({ "source": "established" }));
    assert_wait(
        "the lane it started on counts it from its end: 2 of 2",
        limiter.wait_for("/character/pc", now),
        10.0 + 0.1,
    );
}

/// #504's first sequence (`audits/lanes-2026-12/main-limiter-f1.diff`),
/// under C219 (a lane's count): an own hit answered at 5001 ms, fourteen
/// foreign hits at 10000 ms the daemon never sees, and a second GET at
/// 15000 ms whose report counts 15 of 15. The window is the report's,
/// full until a period and the margin after it came, never anchored on
/// the earlier own hit: refused at 25099 ms, admitted at 25100 ms.
#[test]
fn c219_a_full_report_holds_its_window_from_when_it_came() {
    let t0 = far_future();
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    let stash = |state: &'static str| {
        parse(&[
            ("x-rate-limit-policy", "stash-request-limit"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "15:10:60,30:300:300"),
            ("x-rate-limit-account-state", state),
        ])
    };
    let mut l = Limiter::new();
    l.observe(
        "/stash",
        Ok(stash("0:10:0,0:300:0").unwrap()),
        serde_json::Value::Null,
        false,
        at(0),
    )
    .unwrap();
    // The GET handed off at 4999 ms, its report at 5001 ms.
    assert_eq!(l.wait_for("/stash", at(4999)), Duration::ZERO);
    let first = l.issue("/stash", true);
    l.heard(
        first,
        "/stash",
        stash("1:10:0,1:300:0"),
        serde_json::Value::Null,
        200,
        at(5001),
    )
    .unwrap();
    l.end(first, at(5001), true);
    assert_eq!(l.wait_for("/stash", at(15000)), Duration::ZERO);
    let second = l.issue("/stash", true);
    l.heard(
        second,
        "/stash",
        stash("15:10:0,16:300:0"),
        serde_json::Value::Null,
        200,
        at(15000),
    )
    .unwrap();
    l.end(second, at(15000), true);
    assert!(l.wait_for("/stash", at(25099)) > Duration::ZERO);
    assert_eq!(l.wait_for("/stash", at(25100)), Duration::ZERO);
    assert_eq!(
        l.eta_for("/stash", 0, at(15000)),
        Duration::from_millis(10_100)
    );
}

/// #504's second sequence under C219, on a 2:10 window: a counted GET
/// handed off at 200 ms and cut at its deadline ends there, a send
/// since the probe's report, 1 of 2. The next GET goes at 65137 ms, one
/// foreign hit before it, and its report counts 2 of 2: that report
/// replaces the count, the lost send in it, and holds the window from
/// when it came: refused at 75236 ms, admitted at 75237 ms. With the
/// foreign hit at 68000 ms and the GET at 69000 ms: 79100 ms.
#[test]
fn c219_a_lost_send_ends_at_its_cut_and_the_next_report_replaces_the_count() {
    let t0 = far_future();
    let at = |ms: u64| t0 + Duration::from_millis(ms);
    let syn = |state: &'static str| {
        parse(&[
            ("x-rate-limit-policy", "syn-2-10"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60"),
            ("x-rate-limit-account-state", state),
        ])
    };
    for (sent, admitted) in [(65137, 75237), (69000, 79100)] {
        let mut l = Limiter::new();
        l.observe(
            "/syn",
            Ok(syn("0:10:0").unwrap()),
            serde_json::Value::Null,
            false,
            at(0),
        )
        .unwrap();
        assert_eq!(l.wait_for("/syn", at(200)), Duration::ZERO);
        let lost = l.issue("/syn", true);
        l.end(lost, at(200) + REQUEST_TIMEOUT, true);
        assert_eq!(l.wait_for("/syn", at(sent)), Duration::ZERO, "{sent}");
        let next = l.issue("/syn", true);
        l.heard(
            next,
            "/syn",
            syn("2:10:0"),
            serde_json::Value::Null,
            200,
            at(sent),
        )
        .unwrap();
        l.end(next, at(sent), true);
        assert!(
            l.wait_for("/syn", at(admitted - 1)) > Duration::ZERO,
            "{sent}"
        );
        assert_eq!(l.wait_for("/syn", at(admitted)), Duration::ZERO, "{sent}");
    }
}

#[test]
fn retry_after_product_vectors_are_total_and_capped() {
    let cases = [
        (None, RetryAfter::Missing),
        (Some("0"), RetryAfter::Acceptable { seconds: 0 }),
        (Some(" 900 "), RetryAfter::Acceptable { seconds: 900 }),
        (Some("soon"), RetryAfter::Malformed { raw: "soon".into() }),
        (Some("-1"), RetryAfter::Negative { raw: "-1".into() }),
        (Some("901"), RetryAfter::OverCap { raw: "901".into() }),
        (
            Some("18446744073709551616"),
            RetryAfter::OverCap {
                raw: "18446744073709551616".into(),
            },
        ),
    ];
    for (raw, expected) in cases {
        assert_eq!(retry(raw), expected, "Retry-After vector {raw:?}");
    }
}

/// A 429 whose rate headers are unusable is recorded before it is
/// classified, and counts; the limiter holds the route for no
/// `Retry-After` (C216: what a 429 asks is a closure, the ladder's).
#[test]
fn retryable_429_records_before_classification_despite_bad_policy() {
    let now = far_future();
    let mut limiter = Limiter::new();
    let raw = serde_json::json!({ "source": "established" });
    limiter
        .observe(
            "/character",
            parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
            raw.clone(),
            true,
            now - Duration::from_secs(1),
        )
        .unwrap();
    let original = limiter
        .policies
        .get("character-list-request-limit")
        .unwrap()
        .policy
        .clone();
    let retry_after = retry(Some("2"));

    let observation = limiter.landed(
        "/character",
        parse(&[]),
        serde_json::json!({ "source": "malformed-429" }),
        true,
        429,
        now,
    );
    // C129: GGG's 429 whose rate headers are unusable is still GGG's and
    // stays retryable; one with no `X-Rate-Limit-Policy` at all (this
    // one's headers) is Cloudflare's, a block, never retried. Either way
    // the limiter has already recorded it (below).
    let ggg = Verdict::of(
        429,
        &serde_json::json!({ "x-rate-limit-policy": "character-list-request-limit" }),
        None,
    );
    assert!(!ggg.block);
    assert!(matches!(
        classify_response(
            Some(429),
            false,
            observation.clone(),
            &retry_after,
            ggg.block
        ),
        ResponseClassification::RateLimited(RetryAfter::Acceptable { seconds: 2 })
    ));
    let headerless = Verdict::of(429, &serde_json::json!({}), None);
    assert!(headerless.block);
    assert_eq!(
        classify_response(
            Some(429),
            false,
            observation,
            &retry_after,
            headerless.block
        ),
        ResponseClassification::Blocked
    );

    let state = limiter
        .policies
        .get("character-list-request-limit")
        .unwrap();
    assert_eq!(limiter.violation_count(), 1);
    assert_report_kept_and_the_send_counted(state, &original, 1);
    assert_eq!(
        state.raw, raw,
        "non-Full headers cannot replace observation"
    );
}

/// An unknown route's 429 with unusable rate headers teaches it nothing.
/// What it asks is its closure's, the ladder's (C216); the limiter holds
/// the route, a lane no report has reached, a minute after the send's end
/// (C219).
#[test]
fn a_429_with_bad_policy_headers_teaches_an_unknown_route_nothing_and_holds_it_a_minute() {
    let now = far_future();
    let mut limiter = Limiter::new();
    let observation = limiter.landed(
        "oauth-token",
        parse(&[]),
        serde_json::Value::Null,
        true,
        429,
        now,
    );

    assert!(observation.is_err());
    assert_eq!(
        limiter.endpoint_state("oauth-token"),
        EndpointState::Unknown
    );
    assert_eq!(limiter.wait_for("oauth-token", now), UNREACHED_WAIT);
    assert_eq!(limiter.violation_count(), 1);
}

/// C26: a landed 429 whose `Retry-After` is missing, malformed, negative
/// or over the cap is terminal, recorded and counted; the closure it makes
/// is the ladder's (C216), and the limiter holds nothing for it.
#[test]
fn every_landed_429_with_an_unusable_retry_after_is_terminal() {
    let cases = [
        retry(None),
        retry(Some("soon")),
        retry(Some("-1")),
        retry(Some("901")),
        retry(Some("5000")),
    ];
    for retry_after in cases {
        let now = far_future();
        let mut limiter = Limiter::new();
        limiter
            .observe(
                "/character",
                parse(&with_state(CHAR_LIST, "0:10:0,0:300:0")),
                serde_json::Value::Null,
                false,
                now,
            )
            .unwrap();
        // GGG's 429 (it names its policy, C129) whose other rate headers
        // are missing: it stays counted (C219). A 429 with no policy
        // header at all is Cloudflare's, a block.
        let headers = [("x-rate-limit-policy", "character-list-request-limit")];
        let observation = limiter.landed(
            "/character",
            parse(&headers),
            serde_json::Value::Null,
            true,
            429,
            now,
        );
        let verdict = Verdict::of(
            429,
            &serde_json::json!({ "x-rate-limit-policy": "character-list-request-limit" }),
            None,
        );
        let classification =
            classify_response(Some(429), false, observation, &retry_after, verdict.block);
        assert_eq!(
            classification,
            ResponseClassification::RateLimited(retry_after.clone())
        );
        assert!(!retry_after.is_acceptable());
        assert_eq!(limiter.statuses(now)[0].sends_since, 1);
        assert_eq!(limiter.violation_count(), 1);
    }
}

/// C223: a HEAD's 429 carrying its policy's full report is a report
/// like any other (C219): it teaches its route's lane, counts as GGG's
/// violation, and adds no send to the count (N24). The closure it makes
/// is the ladder's (C216), as for a GET's.
#[test]
fn c223_a_heads_full_429_teaches_its_lane_and_counts_no_send() {
    let now = far_future();
    let mut limiter = Limiter::new();
    limiter
        .landed(
            "/character",
            parse(&with_state(CHAR_LIST, "0:10:0,0:300:0")),
            serde_json::json!({ "retry-after": "0" }),
            false,
            429,
            now,
        )
        .unwrap();
    assert_eq!(
        limiter.endpoint_state("/character"),
        EndpointState::Policy("character-list-request-limit".into())
    );
    assert_eq!(limiter.violation_count(), 1);
    assert_eq!(limiter.statuses(now)[0].sends_since, 0);
}

#[test]
fn response_classification_precedence_is_status_network_then_protocol() {
    // GGG's headers name the policy and lack the rest: the observation
    // fails, and the response is still GGG's.
    let malformed = PolicyObservationError::Parse(PolicyParseError::MissingHeader {
        name: "x-rate-limit-rules".into(),
    });
    let ggg = Verdict::of(
        429,
        &serde_json::json!({ "x-rate-limit-policy": "p" }),
        None,
    );
    let cloudflare = Verdict::of(429, &serde_json::json!({}), None);
    let retry_after = retry(Some("3"));
    // C129: a block comes first; a 429 that is Cloudflare's is no rate
    // limit of GGG's, whatever its transfer or its headers did.
    assert_eq!(
        classify_response(
            Some(429),
            true,
            Err(malformed.clone()),
            &retry_after,
            cloudflare.block
        ),
        ResponseClassification::Blocked
    );
    assert_eq!(
        classify_response(
            Some(429),
            true,
            Err(malformed.clone()),
            &retry_after,
            ggg.block
        ),
        ResponseClassification::RateLimited(retry_after.clone())
    );
    assert_eq!(
        classify_response(Some(500), true, Err(malformed.clone()), &retry_after, false),
        ResponseClassification::Http(500)
    );
    assert_eq!(
        classify_response(Some(200), true, Err(malformed.clone()), &retry_after, false),
        ResponseClassification::Network
    );
    assert_eq!(
        classify_response(
            Some(200),
            false,
            Err(malformed.clone()),
            &retry_after,
            false
        ),
        ResponseClassification::Protocol(malformed)
    );
    assert_eq!(
        classify_response(Some(204), false, Ok(()), &retry_after, false),
        ResponseClassification::Success
    );
    assert_eq!(
        classify_response(None, true, Ok(()), &retry_after, false),
        ResponseClassification::Network
    );
}

/// A real-wiring test of the production transport, which stays TCP for
/// good (C161).
#[tokio::test]
async fn full_200_with_truncated_body_is_network_after_observing_policy() {
    within_hang(async {
        let route = "full-truncated";
        let raw = raw_response(
            "200 OK",
            &full_rate_headers("full-truncated-policy", None),
            100,
            "{}",
        );
        let (url, server) = serve_one_raw(raw).await;
        let choke = production_choke(
            Arc::new(ParkingClock::new()),
            Arc::new(Rails::disabled()),
            &Provider::mock(NO_BEARER_API),
        );

        choke.opened(route);
        let result = choke.get(route, &url, choke.now(), ALWAYS).await;
        assert!(matches!(result, Err(SendError::Transport(_))));
        assert_eq!(
            choke.endpoint_state(route),
            EndpointState::Policy("full-truncated-policy".into()),
            "landed Full headers must update policy before body transfer fails"
        );
        let send = choke.recent_sends().pop().unwrap();
        assert!(!send.ok);
        assert!(send.outcome.contains("body transfer failure"));
        server.await.unwrap();
    })
    .await;
}

/// C25: a met ceiling refuses every later send before its start, a GET,
/// a HEAD and a token POST alike.
#[tokio::test]
async fn the_ceiling_halts_the_next_send_before_its_start() {
    use crate::rails::{Rails, RailsConfig};
    let route = "ceiling-route";
    let raw = raw_response(
        "200 OK",
        &full_rate_headers("ceiling-policy", None),
        2,
        "{}",
    );
    let (served, seen) = answering(vec![("/test", answer(raw))]);
    let url = at("/test");
    let rails = Arc::new(Rails::with_config(RailsConfig {
        max_sends: Some(1),
        ..RailsConfig::default()
    }));
    let choke = ChokePoint::with_transport(
        Arc::new(ParkingClock::new()),
        rails.clone(),
        &Provider::mock(NO_BEARER_API),
        Box::new(served),
    );
    // Excused from its opening HEAD, so the ceiling's one send is a GET.
    choke.declare_excused(route);

    let landed = choke.get(route, &url, choke.now(), ALWAYS).await.unwrap();
    assert_eq!(landed.status.as_u16(), 200);
    assert_eq!(*seen.lock().unwrap(), ["GET /test"]);
    assert!(rails.halted().unwrap().contains("ceiling: 1 of 1"));

    // Nothing answers this URL: a send would fail as a transport error,
    // so a `Halted` result proves nothing was attempted.
    let unreachable = "http://127.0.0.1:9/never";
    let refused = choke
        .get(route, unreachable, choke.now(), ALWAYS)
        .await
        .err()
        .expect("halted");
    assert!(matches!(refused, SendError::Halted(_)), "{refused}");
    // C223: a route's opening HEAD is refused at the step as any send,
    // and a HEAD never handed off opens nothing.
    let unopened = "unopened-route";
    let head = choke
        .get(unopened, unreachable, choke.now(), ALWAYS)
        .await
        .err()
        .expect("halted");
    assert!(matches!(head, SendError::Halted(_)), "{head}");
    assert!(choke.lanes().head_due(unopened));
    let post = choke
        .post_form(
            "oauth-token",
            unreachable,
            &[("a", "b")],
            choke.now(),
            ALWAYS,
        )
        .await
        .err()
        .expect("halted");
    assert!(matches!(post, SendError::Halted(_)), "{post}");
    assert_eq!(
        choke.recent_sends().len(),
        1,
        "refused sends are not recorded as sends"
    );
}

/// C216 on several workers, through C222's step (a send's start): a send
/// that passed the pacing check and waits out the spacing while another
/// lane's block lands does not go. A HEAD on one lane is out while its
/// answer, Cloudflare's challenge, is withheld; a GET on another lane
/// comes to its step at once and sleeps the 200 ms the spacing asks.
/// The answer lands on another worker, closing every route, and the
/// GET, waking at the spacing's end, meets the closure in the same step:
/// it waits, and nothing of it reaches the server.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_send_spaced_behind_another_lanes_send_does_not_go_after_its_block() {
    let (head_arrived_tx, head_arrived) = oneshot::channel();
    let (release_tx, release) = oneshot::channel();
    let raw = raw_response("403 Forbidden", "cf-mitigated: challenge\r\n", 0, "");
    let (served, hits) = answering(vec![("/probe", held_whole(raw, head_arrived_tx, release))]);
    let clock = Arc::new(ParkingClock::new());
    let origin = clock.now();
    let choke = Arc::new(ChokePoint::with_transport(
        clock.clone(),
        Arc::new(Rails::disabled()),
        &Provider::mock(NO_BEARER_API),
        Box::new(served),
    ));

    let head_choke = choke.clone();
    let head_url = at("/probe");
    // Lane a's route is unopened: its send is its opening HEAD (C223).
    let head = tokio::spawn(async move {
        head_choke
            .get("lane-a", &head_url, head_choke.now(), ALWAYS)
            .await
    });
    head_arrived.await.unwrap();

    let get_url = at("/data");
    assert_eq!(
        choke.check("lane-b"),
        Err(SPACING),
        "the GET waits the spacing alone"
    );
    let mut get = std::pin::pin!(choke.get("lane-b", &get_url, choke.now(), ALWAYS));
    macro_rules! poll_once {
        () => {
            std::future::poll_fn(|cx| std::task::Poll::Ready(get.as_mut().poll(cx))).await
        };
    }
    assert!(
        poll_once!().is_pending(),
        "the GET must wait out the spacing"
    );
    assert_eq!(
        clock.next_deadline(),
        Some(origin + SPACING),
        "the GET sleeps on the spacing, the HEAD on its deadline"
    );

    release_tx.send(()).unwrap();
    let blocked = head.await.unwrap().unwrap();
    assert_eq!(
        blocked.method, "HEAD",
        "a block ends the exchange at its HEAD"
    );
    assert!(blocked.verdict.is_some_and(|v| v.block));
    let woke = clock.advance_to_next().expect("the GET's sleep");
    assert_eq!(woke - origin, SPACING, "the spacing, and no more");
    // The GET wakes at the spacing's end, meets the closure, and sleeps
    // on the clock again, which no one moves.
    for _ in 0..10_000 {
        assert!(poll_once!().is_pending(), "the GET went");
        if clock.sleepers() > 0 {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert!(clock.sleepers() > 0, "the GET waits on the closure");
    assert_eq!(
        *hits.lock().unwrap(),
        ["HEAD /probe"],
        "nothing of the GET was sent"
    );
}

/// C222 (a send's start) and C218 (the ceiling): a send its lane holds
/// meets, at its next step, the ceiling its lane's previous send met. A
/// HEAD is out on a route while its response is delayed; a GET on the
/// same route finds its lane busy and waits for it to free. The HEAD's
/// answer meets a ceiling of one before the HEAD ends; the GET comes
/// out as Halted, unsent.
#[tokio::test]
async fn a_send_its_lane_held_is_refused_after_the_ceiling_is_met() {
    use crate::rails::{Rails, RailsConfig};
    let (head_arrived_tx, head_arrived) = oneshot::channel();
    let (release_tx, release) = oneshot::channel();
    let raw = raw_response(
        "204 No Content",
        &full_rate_headers("parked-policy", None),
        0,
        "",
    );
    // The probe's path alone: a GET reaching the server is refused, and
    // would come back as no `Halted`.
    let (served, hits) = answering(vec![("/probe", held_whole(raw, head_arrived_tx, release))]);
    let rails = Arc::new(Rails::with_config(RailsConfig {
        max_sends: Some(1),
        ..RailsConfig::default()
    }));
    let choke = Arc::new(ChokePoint::with_transport(
        Arc::new(ParkingClock::new()),
        rails.clone(),
        &Provider::mock(NO_BEARER_API),
        Box::new(served),
    ));

    // The route is unopened: the first send is its opening HEAD (C223).
    let head_choke = choke.clone();
    let head_url = at("/probe");
    let head = tokio::spawn(async move {
        head_choke
            .get("parked", &head_url, head_choke.now(), ALWAYS)
            .await
    });
    head_arrived.await.unwrap();

    // Polled once, the GET runs to its step and finds its lane busy: it
    // waits for the lane to free, no clock sleep, so nothing counts it
    // and no sleep is owed for it to arrive.
    let get_url = at("/data");
    let mut get = std::pin::pin!(choke.get("parked", &get_url, choke.now(), ALWAYS));
    let first = std::future::poll_fn(|cx| std::task::Poll::Ready(get.as_mut().poll(cx))).await;
    assert!(first.is_pending(), "the GET must wait for the HEAD's lane");

    release_tx.send(()).unwrap();
    // The HEAD's own GET, after it, meets the ceiling too.
    let after_head = head.await.unwrap().err().expect("halted");
    assert!(matches!(after_head, SendError::Halted(_)), "{after_head}");
    let refused = tokio::time::timeout(HANG, get)
        .await
        .expect("parked GET must resolve after the HEAD releases")
        .err()
        .expect("halted");
    assert!(matches!(refused, SendError::Halted(_)), "{refused}");
    assert_eq!(
        *hits.lock().unwrap(),
        ["HEAD /probe"],
        "only the HEAD reached the server"
    );
}

/// C19 (paced as counted; retired, its rule and reason at
/// `ratelimit/limiter.rs`), now C219 (a lane's count): a landed response
/// with no usable policy headers is a send since the last report, as a
/// lost send is: the server may have counted it, and nothing says
/// otherwise. Were it not counted, a run of headerless 503s would not be
/// paced.
#[test]
fn headerless_counted_response_paces_as_if_counted() {
    let mut limiter = Limiter::new();
    let route = "stash";
    let now = Instant::now();
    // stash-request-limit at 14/15 in the 10 s window, as of now.
    limiter
        .observe(
            route,
            parse(&[
                ("x-rate-limit-policy", "stash-request-limit"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", "15:10:60,30:300:300"),
                ("x-rate-limit-account-state", "14:10:0,20:300:0"),
            ]),
            serde_json::Value::Null,
            true,
            now,
        )
        .unwrap();
    assert_eq!(limiter.wait_for(route, now), Duration::ZERO);

    // The 15th send lands as a 503 with no headers at all.
    let error = limiter
        .observe(
            route,
            Policy::parse(|_| None),
            serde_json::Value::Null,
            true,
            now,
        )
        .unwrap_err();
    assert!(
        matches!(error, PolicyObservationError::Parse(_)),
        "{error:?}"
    );
    // Counted: 14 reported and 1 since, 15/15, so the next send waits
    // one period and the margin from the send's end.
    let wait = limiter.wait_for(route, now);
    assert_eq!(wait, Duration::from_millis(10_100), "{wait:?}");
    // A HEAD (uncounted) with no headers changes nothing.
    let mut probe_only = Limiter::new();
    probe_only
        .observe(
            route,
            parse(&[
                ("x-rate-limit-policy", "stash-request-limit"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", "15:10:60,30:300:300"),
                ("x-rate-limit-account-state", "14:10:0,20:300:0"),
            ]),
            serde_json::Value::Null,
            true,
            now,
        )
        .unwrap();
    let _ = probe_only.observe(
        route,
        Policy::parse(|_| None),
        serde_json::Value::Null,
        false,
        now,
    );
    assert_eq!(probe_only.wait_for(route, now), Duration::ZERO);
}

#[tokio::test]
async fn headerless_503_on_an_established_policy_paces_as_if_counted() {
    let route = "origin-503";
    // N35's shape: an HTML error page, no X-Rate-Limit-* at all.
    let body = "<html><center><h1>503 Service Temporarily Unavailable</h1></center><hr><center>openresty</center></html>";
    let (served, seen) = answering(vec![(
        "/test",
        answer(format!(
            "HTTP/1.1 503 Service Unavailable\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )),
    )]);
    let url = at("/test");
    let choke = parked_over(served);
    choke
        .limiter
        .lock()
        .unwrap()
        .observe(
            route,
            parse(&[
                ("x-rate-limit-policy", "origin-503-policy"),
                ("x-rate-limit-rules", "account"),
                ("x-rate-limit-account", "2:10:60"),
                ("x-rate-limit-account-state", "1:10:0"),
            ]),
            serde_json::Value::Null,
            false,
            choke.now(),
        )
        .unwrap();
    assert!(choke.check(route).is_ok());

    let completed = choke
        .get(route, &url, choke.now(), ALWAYS)
        .await
        .expect("landed");
    assert_eq!(completed.status.as_u16(), 503);
    assert_eq!(*seen.lock().unwrap(), ["GET /test"]);
    // Counted (C219): 1 reported and 1 since, 2/2 in the 10 s window, so
    // the next send waits one period and the margin from the exchange's
    // end, now: no time passes on the parking clock.
    let wait = choke.check(route).unwrap_err();
    assert_eq!(
        wait,
        Duration::from_millis(10_100),
        "the headerless 503 stays counted; window must be full, got {wait:?}"
    );
}

#[tokio::test]
async fn transport_failure_on_an_established_policy_paces_as_if_counted() {
    let route = "lost-send";
    let choke = parked_choke();
    // 2 per 10 s with one hit already reported: one more counted send
    // saturates the window.
    choke
        .limiter
        .lock()
        .unwrap()
        .observe(
            route,
            parse(&[
                ("x-rate-limit-policy", "lost-send-policy"),
                ("x-rate-limit-rules", "account"),
                ("x-rate-limit-account", "2:10:60"),
                ("x-rate-limit-account-state", "1:10:0"),
            ]),
            serde_json::Value::Null,
            false,
            choke.now(),
        )
        .unwrap();
    assert!(choke.check(route).is_ok());

    let refused = choke
        .get(route, "http://127.0.0.1:9/lost", choke.now(), ALWAYS)
        .await
        .err()
        .expect("transport failure");
    assert!(matches!(refused, SendError::Transport(_)), "{refused}");
    // Counted (C219): 2/2 in the 10 s window, so the next send waits one
    // period and the margin from the lost send's end, now on the parking
    // clock.
    let wait = choke.check(route).unwrap_err();
    assert_eq!(
        wait,
        Duration::from_millis(10_100),
        "the lost send stays counted; window must be full, got {wait:?}"
    );

    // C223: a route's opening HEAD that fails in transport counts
    // nothing and opens its route; the GET after it, failing the same
    // way, is the send its exchange ends on.
    let head_choke = parked_choke();
    let failed = driven(
        &head_choke,
        head_choke.get(route, "http://127.0.0.1:9/lost", head_choke.now(), ALWAYS),
    )
    .await
    .err()
    .expect("transport failure");
    assert!(matches!(failed, SendError::Transport(_)), "{failed}");
    assert!(
        !head_choke.lanes().head_due(route),
        "its HEAD opened the route"
    );
    let methods: Vec<String> = head_choke
        .recent_sends()
        .into_iter()
        .rev()
        .map(|send| send.method)
        .collect();
    assert_eq!(methods, ["HEAD", "GET"]);
}

/// Drive `send` on `choke`'s clock, letting each spacing pass (C222) and no
/// longer wait: a route's opening HEAD and its GET start 200 ms apart.
async fn driven<T>(choke: &Arc<ChokePoint>, send: impl std::future::Future<Output = T>) -> T {
    let clock = choke.clock();
    let clock = clock
        .parking()
        .expect("the spec's choke points run on a parking clock");
    let mut send = std::pin::pin!(send);
    tokio::time::timeout(HANG, async {
        loop {
            let polled =
                std::future::poll_fn(|cx| std::task::Poll::Ready(send.as_mut().poll(cx))).await;
            if let std::task::Poll::Ready(out) = polled {
                return out;
            }
            clock.pass_spacing();
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the send ends within its spacing")
}

/// A transport that keeps every request it is handed and answers each a
/// 200 carrying full policy headers and `{}` (C161: the choke point over
/// another transport, through `with_transport`).
#[derive(Clone, Default)]
struct Recording(Arc<Mutex<Vec<Prepared>>>);

impl Transport for Recording {
    fn send(&self, request: Prepared) -> Pending<'_, Result<Answer, String>> {
        self.0.lock().unwrap().push(request);
        Box::pin(async {
            Ok(Answer {
                status: http::StatusCode::OK,
                headers: header_map(&full_rate_headers("recorded-policy", None)),
                body: Box::pin(async { Ok("{}".to_string()) }),
            })
        })
    }
}

/// Raw `Name: value` lines, as `full_rate_headers` writes them, as a map.
fn header_map(raw: &str) -> http::HeaderMap {
    raw.split("\r\n")
        .filter_map(|line| line.split_once(": "))
        .map(|(name, value)| {
            (
                http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                http::HeaderValue::from_str(value).unwrap(),
            )
        })
        .collect()
}

/// `policy`, one hit of two in its 10 s window, learned on `route` at
/// the choke point's now.
fn establish_one_of_two(choke: &Arc<ChokePoint>, route: &str, policy: &'static str) {
    choke
        .limiter
        .lock()
        .unwrap()
        .observe(
            route,
            parse(&[
                ("x-rate-limit-policy", policy),
                ("x-rate-limit-rules", "account"),
                ("x-rate-limit-account", "2:10:60"),
                ("x-rate-limit-account-state", "1:10:0"),
            ]),
            serde_json::Value::Null,
            false,
            choke.now(),
        )
        .unwrap();
}

/// C161: a bearer that is no valid header value fails where reqwest's
/// builder error failed it, before the send's step (C222, a send's
/// start), and keeps its outcomes: the transport is never called, and
/// the words are the daemon's, naming no token text. Nothing started, so
/// it is no send: counted nowhere (C219), journaled nowhere, and the
/// next send on its route goes at once. The GET and a route's opening
/// HEAD alike fail as a transport failure, and the HEAD, never handed
/// off, opens nothing: the next send on its route, its bearer a header
/// value, goes as the route's HEAD and then its GET.
#[tokio::test]
async fn a_bearer_that_is_no_header_value_fails_at_the_send_in_the_daemons_words() {
    use crate::auth::INVALID_BEARER;
    use crate::rails::RailsConfig;
    let unwritable = || bearing("c161-token\ntext");
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path().join("c161-journal.jsonl");
    let rails = Arc::new(Rails::with_config(RailsConfig {
        journal_path: Some(journal.clone()),
        ..RailsConfig::default()
    }));
    let recording = Recording::default();
    let choke = ChokePoint::with_transport(
        Arc::new(ParkingClock::new()),
        rails,
        &Provider::mock(NO_BEARER_API),
        Box::new(recording.clone()),
    );
    let url = format!("{NO_BEARER_API}/profile");

    // The GET row.
    establish_one_of_two(&choke, "c161-get", "c161-get-policy");
    let refused = choke
        .get_bearer("c161-get", &url, unwritable(), choke.now(), ALWAYS)
        .await
        .err()
        .expect("a transport failure");
    assert!(
        matches!(&refused, SendError::Transport(words) if words == INVALID_BEARER),
        "{refused}"
    );
    assert_eq!(
        choke.check("c161-get"),
        Ok(()),
        "nothing was handed to the transport: no send to count"
    );

    // The HEAD row: on a route not yet opened its send would be the
    // route's opening HEAD (C223). It fails the same way, before its
    // step, so it was never handed off and opens nothing.
    let refused = choke
        .get_bearer("c161-head", &url, unwritable(), choke.now(), ALWAYS)
        .await
        .err()
        .expect("a transport failure");
    assert!(
        matches!(&refused, SendError::Transport(words) if words == INVALID_BEARER),
        "{refused}"
    );
    assert!(choke.recent_sends().is_empty(), "no send was recorded");

    assert!(
        recording.0.lock().unwrap().is_empty(),
        "the transport was called"
    );
    let text = std::fs::read_to_string(&journal).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "the header alone: {text}");
    assert!(
        !text.contains("c161-token"),
        "the journal named the token: {text}"
    );

    // The next send on the HEAD row's route, its bearer a valid header
    // value, is the route's opening: a HEAD, then its GET.
    let sent = driven(
        &choke,
        choke.get_bearer(
            "c161-head",
            &url,
            bearing("c128-token"),
            choke.now(),
            ALWAYS,
        ),
    )
    .await;
    let status = sent.map(|response| response.status.as_u16());
    assert!(matches!(status, Ok(200)), "{status:?}");
    let methods: Vec<String> = recording
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.method.to_string())
        .collect();
    assert_eq!(methods, ["HEAD", "GET"], "the next send opens the route");
}

/// One send of the seam's table: what the choke point is asked to send,
/// and what the request it prepares must carry. Every row but the
/// unauthenticated GET carries [`bearing`]'s token. The HEAD row is a
/// route's opening HEAD (C223), sent by a bearer GET on a route not yet
/// opened, its GET after it ([`requests_of`]); every other row's route is
/// opened first ([`ChokePoint::opened`]), so it is sent alone.
struct SeamRow {
    route: &'static str,
    method: &'static str,
    path: &'static str,
    bearer: bool,
    form: &'static [(&'static str, &'static str)],
}

const SEAM_TABLE: &[SeamRow] = &[
    SeamRow {
        route: "c161-bearer-get",
        method: "GET",
        path: "/character",
        bearer: true,
        form: &[],
    },
    SeamRow {
        route: "c161-bearer-head",
        method: "HEAD",
        path: "/stash/Standard",
        bearer: true,
        form: &[],
    },
    SeamRow {
        route: "oauth-token",
        method: "POST",
        path: "/oauth/token",
        bearer: false,
        form: &[
            ("grant_type", "refresh_token"),
            ("refresh_token", "c161-refresh"),
        ],
    },
    SeamRow {
        route: "c161-plain-get",
        method: "GET",
        path: "/fetch",
        bearer: false,
        form: &[],
    },
];

/// The bearer header [`bearing`]'s token writes.
const SEAM_BEARER: &str = "Bearer c128-token";

/// The methods of the requests a row of the seam's table reaches the
/// transport with, in order: the HEAD row's opening HEAD and its GET, or
/// the row's own.
fn requests_of(row: &SeamRow) -> &'static [&'static str] {
    match row.method {
        "HEAD" => &["HEAD", "GET"],
        "POST" => &["POST"],
        _ => &["GET"],
    }
}

/// Each request the seam's table reaches the transport with, beside the
/// row that sent it and its method.
fn seam_requests() -> Vec<(&'static SeamRow, &'static str)> {
    SEAM_TABLE
        .iter()
        .flat_map(|row| requests_of(row).iter().map(move |method| (row, *method)))
        .collect()
}

/// Each row of the seam's table sent through `choke`, its URL on `base`,
/// each landing the 200 its transport answers.
async fn send_the_seam_table(choke: &Arc<ChokePoint>, base: &str) {
    for row in SEAM_TABLE {
        let landed = send_seam_row(choke, row, base).await;
        assert_eq!(landed, Ok(200), "{} {}", row.method, row.route);
        spaced(choke);
    }
}

/// One row of the seam's table sent through `choke`, its URL on `base`:
/// the status it landed with, or its failure in words.
async fn send_seam_row(choke: &Arc<ChokePoint>, row: &SeamRow, base: &str) -> Result<u16, String> {
    send_seam_row_as(choke, row, row.route, &format!("{base}{}", row.path)).await
}

/// One row of the seam's table sent through `choke` as `route` to `url`.
async fn send_seam_row_as(
    choke: &Arc<ChokePoint>,
    row: &SeamRow,
    route: &str,
    url: &str,
) -> Result<u16, String> {
    let bearer = || bearing("c128-token");
    // A GET row's subject is the GET, so its route is opened first; a POST
    // row's route is left unopened, as a POST is never a HEAD (C223).
    if row.method == "GET" {
        choke.opened(route);
    }
    match (row.method, row.bearer) {
        ("HEAD", _) => driven(
            choke,
            choke.get_bearer(route, url, bearer(), choke.now(), ALWAYS),
        )
        .await
        .map(|landed| landed.status.as_u16())
        .map_err(|error| error.to_string()),
        ("POST", _) => choke
            .post_form(route, url, row.form, choke.now(), ALWAYS)
            .await
            .map(|landed| landed.status.as_u16())
            .map_err(|error| error.to_string()),
        (_, true) => choke
            .get_bearer(route, url, bearer(), choke.now(), ALWAYS)
            .await
            .map(|landed| landed.status.as_u16())
            .map_err(|error| error.to_string()),
        (_, false) => choke
            .get(route, url, choke.now(), ALWAYS)
            .await
            .map(|landed| landed.status.as_u16())
            .map_err(|error| error.to_string()),
    }
}

/// The choke point's record of each send, oldest first, without its URL
/// (whose base differs between the runs) or its age.
fn seam_records(choke: &Arc<ChokePoint>) -> Vec<(String, String, String, bool)> {
    let mut records: Vec<_> = choke
        .recent_sends()
        .into_iter()
        .map(|send| (send.method, send.endpoint, send.outcome, send.ok))
        .collect();
    records.reverse();
    records
}

/// C161 (the transport seam; retired, its rule and reason are this
/// paragraph): every request the daemon sends to the provider crosses
/// one transport seam behind the choke point, which prepares it, owns its
/// deadline on the daemon's clock and classifies the answer
/// (`ResponseClassification`), while a transport only carries it; a door
/// scenario's transport is in-process, so no provider exchange in a
/// scenario is real I/O. In production the transport is the one HTTP
/// client, privately owned, and what invariant 1 leaves outside (the
/// browser's authorize) stays outside; that half is invariant 1's and
/// C1's, held by checks 5 and 15 of `tools/arch-check.sh`. A real-wiring
/// test of the production transport keeps its listener: the spec builds
/// every other choke point in-process (`parked_choke`). A test
/// transport holds the clock while a fixture holds a request, from its
/// first poll to its body's end, and a silent part holds nothing. A real
/// socket in a scenario is a wait the park hook cannot see, so the
/// scenario's time could not move by its own hand (C158, the door). This
/// file holds the preparation (this test), the deadline (the `c161_`
/// deadline tests below) and the production transport on the wire;
/// `src/tests/transport.rs` the test transports and their hold;
/// `daemon/tests/door.rs` that every scenario faces one of them. The
/// answer's classification is held case by case here and in the
/// dispatcher's wire table (`daemon/tests/dispatch.rs`).
///
/// Every send the choke point makes is a request it prepares, and
/// the production transport carries it to the wire as prepared. One table
/// of the four sends (a bearer GET, a HEAD with a bearer, the token POST
/// with its form, an unauthenticated GET), each row's method, path,
/// user-agent, bearer and form, run twice. In-process, a recording
/// transport through `with_transport` holds that the choke point writes
/// the user-agent and the bearer onto the prepared request itself, the
/// bearer's value marked sensitive. On the wire, the production transport
/// against a listener that reads each request whole holds that what was
/// prepared is what arrives, the POST's form encoded as a form. The choke
/// point records the same sends in both runs. A real-wiring test of the
/// production transport, which stays TCP for good (C161).
#[tokio::test]
async fn c161_each_send_is_prepared_by_the_choke_point_and_reaches_the_wire_as_prepared() {
    within_hang(async {
        use http::header::{AUTHORIZATION, USER_AGENT};

        // In-process: what the choke point prepared.
        let recording = Recording::default();
        let choke = ChokePoint::with_transport(
            Arc::new(ParkingClock::new()),
            Arc::new(Rails::disabled()),
            &Provider::mock(NO_BEARER_API),
            Box::new(recording.clone()),
        );
        send_the_seam_table(&choke, NO_BEARER_API).await;
        let in_process = seam_records(&choke);
        let prepared = std::mem::take(&mut *recording.0.lock().unwrap());
        assert_eq!(prepared.len(), seam_requests().len());
        for ((row, method), request) in seam_requests().into_iter().zip(&prepared) {
            let name = format!("{method} {}", row.route);
            assert_eq!(request.method.as_str(), method, "{name}");
            assert_eq!(url_path(&request.url), row.path, "{name}");
            assert_eq!(
                request
                    .headers
                    .get(USER_AGENT)
                    .and_then(|value| value.to_str().ok()),
                Some(crate::provider::USER_AGENT),
                "{name}: the prepared request carries the registration's user-agent"
            );
            let bearer = request.headers.get(AUTHORIZATION);
            assert_eq!(
                bearer.and_then(|value| value.to_str().ok()),
                row.bearer.then_some(SEAM_BEARER),
                "{name}"
            );
            assert!(
                bearer.is_none_or(|value| value.is_sensitive()),
                "{name}: the bearer is not marked sensitive"
            );
            let form: Vec<(&str, &str)> = request
                .form
                .iter()
                .flatten()
                .map(|(name, value)| (name.as_str(), value.as_str()))
                .collect();
            assert_eq!(form, row.form, "{name}");
        }

        // On the wire: what the production transport carried.
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let received = Arc::new(Mutex::new(Vec::new()));
        let kept = received.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let request = crate::mockggg::read_request(&mut stream).await.unwrap();
                let body = if request.method == "HEAD" { "" } else { "{}" };
                kept.lock().unwrap().push(request);
                let answer = raw_response(
                    "200 OK",
                    &full_rate_headers("recorded-policy", None),
                    2,
                    body,
                );
                stream.write_all(answer.as_bytes()).await.unwrap();
            }
        });
        let choke = production_choke(
            Arc::new(ParkingClock::new()),
            Arc::new(Rails::disabled()),
            &Provider::mock(&base),
        );
        send_the_seam_table(&choke, &base).await;
        server.abort();
        let received = std::mem::take(&mut *received.lock().unwrap());
        assert_eq!(received.len(), seam_requests().len());
        for ((row, method), request) in seam_requests().into_iter().zip(&received) {
            let name = format!("{method} {}", row.route);
            assert_eq!(request.method, method, "{name}");
            assert_eq!(request.path, row.path, "{name}");
            assert_eq!(
                request.headers.get("user-agent").map(String::as_str),
                Some(crate::provider::USER_AGENT),
                "{name}"
            );
            assert_eq!(
                request.headers.get("authorization").map(String::as_str),
                row.bearer.then_some(SEAM_BEARER),
                "{name}"
            );
            let form: Vec<(String, String)> = url::form_urlencoded::parse(request.body.as_bytes())
                .into_owned()
                .collect();
            let scripted: Vec<(String, String)> = row
                .form
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect();
            assert_eq!(form, scripted, "{name}");
            if !row.form.is_empty() {
                assert_eq!(
                    request.headers.get("content-type").map(String::as_str),
                    Some("application/x-www-form-urlencoded"),
                    "{name}"
                );
            }
        }
        assert_eq!(seam_records(&choke), in_process);
    })
    .await;
}

/// A choke point on `clock` over `transport`, a bearer admitted at
/// [`BASE`] (C128): the deadline's cases move the clock by hand.
fn parked_on(clock: &Arc<ParkingClock>, transport: InProcess) -> Arc<ChokePoint> {
    ChokePoint::with_transport(
        clock.clone(),
        Arc::new(Rails::disabled()),
        &Provider::mock(BASE),
        Box::new(transport),
    )
}

/// C222: the spacing a next send waits out (a send's start), let go by
/// the test's hand on `choke`'s parking clock.
fn spaced(choke: &Arc<ChokePoint>) {
    let clock = choke.clock();
    clock
        .parking()
        .expect("the spec's choke points run on a parking clock")
        .advance(SPACING);
}

/// Under the hang ceiling, until `clock` has `count` sleeps parked.
async fn parked(clock: &ParkingClock, count: usize) {
    tokio::time::timeout(HANG, async {
        while clock.sleepers() != count {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the sleeps parked");
}

/// C161, the deadline's expiry (C137, forced by moving the clock): each
/// send of the seam's table, its transport silent before its headers, is
/// cut at exactly its dispatch plus `REQUEST_TIMEOUT` on the choke
/// point's clock, not a moment before. It fails in the deadline's words,
/// its record says so, and its lane frees at the cut. The HEAD row's cut
/// is no answer, which opens its route (C223): its GET goes at once, and
/// is cut at its own deadline in the same words.
#[tokio::test]
async fn c161_each_send_is_cut_at_its_deadline_and_frees_its_lane() {
    let bound = format!("within {} s", REQUEST_TIMEOUT.as_secs());
    for row in SEAM_TABLE {
        let name = format!("{} {}", row.method, row.route);
        let clock = Arc::new(ParkingClock::new());
        let choke = parked_on(
            &clock,
            InProcess::new(&Hold::new(), |_| async { Reply::Silent }),
        );
        let dispatch = clock.now();
        let send = tokio::spawn({
            let choke = choke.clone();
            async move { send_seam_row(&choke, row, BASE).await }
        });
        parked(&clock, 1).await;
        let deadline = dispatch + REQUEST_TIMEOUT;
        assert_eq!(clock.next_deadline(), Some(deadline), "{name}");
        assert_eq!(choke.in_flight(), 1, "{name}: the send in flight");

        clock.advance_to(deadline - Duration::from_millis(1));
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
        assert!(!send.is_finished(), "{name}: cut before its deadline");

        clock.advance_to(deadline);
        if row.method == "HEAD" {
            parked(&clock, 1).await;
            let deadline = deadline + REQUEST_TIMEOUT;
            assert_eq!(clock.next_deadline(), Some(deadline), "{name}'s GET");
            assert_eq!(choke.in_flight(), 1, "{name}: its lane freed for its GET");
            clock.advance_to(deadline);
        }
        let failed = tokio::time::timeout(HANG, send)
            .await
            .expect("the deadline cut the send")
            .unwrap();
        let words = send_expired();
        let error = failed.expect_err("the send was cut");
        assert!(error.contains(&words), "{name}: {error}");
        assert!(words.ends_with(&bound), "{name}: the words name the bound");
        let records = choke.recent_sends();
        assert_eq!(records.len(), requests_of(row).len(), "{name}");
        for record in records {
            assert_eq!(record.outcome, format!("error: {words}"), "{name}");
        }
        assert_eq!(choke.in_flight(), 0, "{name}: the send in flight");
        assert_eq!(clock.sleepers(), 0, "{name}: the deadline's sleep");
    }
}

/// C161 with D8's precedence: a 500 whose body never completes is cut at
/// the send's one deadline and keeps its status first, the body's failure
/// in the deadline's words beside it, and its lane frees at the cut.
#[tokio::test]
async fn c161_a_silent_body_after_a_500_keeps_its_status() {
    let clock = Arc::new(ParkingClock::new());
    let head = raw_response(
        "500 Internal Server Error",
        &full_rate_headers("silent-body-policy", None),
        2,
        "",
    );
    let choke = parked_on(
        &clock,
        InProcess::new(&Hold::new(), move |_| {
            let head = head.clone();
            async move { Reply::SilentBody(head) }
        }),
    );
    choke.opened("silent-body");
    let dispatch = clock.now();
    let send = tokio::spawn({
        let choke = choke.clone();
        async move {
            choke
                .get("silent-body", &at("/fetch"), choke.now(), ALWAYS)
                .await
        }
    });
    parked(&clock, 1).await;
    assert_eq!(clock.next_deadline(), Some(dispatch + REQUEST_TIMEOUT));
    clock.advance_to(dispatch + REQUEST_TIMEOUT);
    let landed = tokio::time::timeout(HANG, send)
        .await
        .expect("the deadline cut the body")
        .unwrap()
        .expect("a 500 keeps its status");
    assert_eq!(landed.status.as_u16(), 500);
    assert_eq!(landed.body, Err(body_expired()));
    let bound = format!("within {} s", REQUEST_TIMEOUT.as_secs());
    assert!(body_expired().ends_with(&bound), "the words name the bound");
    assert_eq!(
        record_of(&choke, "silent-body").outcome,
        format!(
            "500 Internal Server Error; body transfer failure: {}",
            body_expired()
        )
    );
    assert_eq!(choke.in_flight(), 0, "the send in flight");
}

/// C161 with C21: a send dropped mid-exchange, its future polled until
/// its request is held and then dropped (a protocol cancel stops a job
/// only at admission, so the component test drops it directly), lets go
/// of the transport's hold, its lane and the deadline's sleep,
/// before its headers and during its body alike.
#[tokio::test]
async fn c161_a_dropped_send_releases_its_hold_its_lane_and_its_deadline() {
    let response = raw_response(
        "200 OK",
        &full_rate_headers("dropped-policy", None),
        2,
        "{}",
    );
    for (name, held) in [
        ("before its headers", held_whole as fn(_, _, _) -> Answer1),
        ("during its body", held_body),
    ] {
        let clock = Arc::new(ParkingClock::new());
        let hold = Hold::new();
        let (arrived_tx, arrived) = oneshot::channel();
        let (_release, release_rx) = oneshot::channel();
        let answer = Mutex::new(Some(held(response.clone(), arrived_tx, release_rx)));
        let choke = parked_on(
            &clock,
            InProcess::new(&hold, move |_| {
                let answer = answer.lock().unwrap().take().expect("one request");
                answer()
            }),
        );
        let url = at("/fetch");
        let mut send = Box::pin(choke.get("dropped", &url, choke.now(), ALWAYS));
        tokio::select! {
            biased;
            _ = &mut send => panic!("{name}: the send ended"),
            _ = arrived => {}
        }
        // The first poll took the hold and parked the deadline.
        assert_eq!(clock.sleepers(), 1, "{name}: the deadline's sleep");
        assert_eq!(hold.count(), 1, "{name}: the hold");
        assert_eq!(choke.in_flight(), 1, "{name}: the send in flight");
        drop(send);
        assert_eq!(hold.count(), 0, "{name}: the hold");
        assert_eq!(choke.in_flight(), 0, "{name}: the send in flight");
        assert_eq!(clock.sleepers(), 0, "{name}: the deadline's sleep");
    }
}

/// C161, the deadline on the wire: the production transport sends to a
/// listener that reads the request whole and never answers, from a choke
/// point on a parking clock the test moves to the send's deadline by
/// hand. The send fails in the deadline's words, its lane frees, and the
/// listener's next read is the end of the stream: the transport's future,
/// dropped at the cut, closed its connection, as reqwest's own timer did
/// before the deadline was the choke point's. A real-wiring test of the
/// production transport, which stays TCP for good; bounded by `HANG`
/// alone, since nothing else would end a send that is never cut.
#[tokio::test]
async fn c161_the_deadline_closes_the_production_transports_connection() {
    within_hang(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/silent", listener.local_addr().unwrap());
        let (arrived_tx, arrived) = oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let request = crate::mockggg::read_request(&mut stream).await.unwrap();
            arrived_tx.send(request.path).unwrap();
            let mut next = [0u8; 64];
            stream.read(&mut next).await
        });
        let clock = Arc::new(ParkingClock::new());
        let choke = Arc::new(production_choke(
            clock.clone(),
            Arc::new(Rails::disabled()),
            &Provider::mock(NO_BEARER_API),
        ));
        choke.opened("silent");
        let dispatch = clock.now();
        let send = tokio::spawn({
            let choke = choke.clone();
            async move { choke.get("silent", &url, choke.now(), ALWAYS).await }
        });
        assert_eq!(arrived.await.unwrap(), "/silent");
        parked(&clock, 1).await;
        assert_eq!(clock.next_deadline(), Some(dispatch + REQUEST_TIMEOUT));
        assert_eq!(choke.in_flight(), 1, "the send in flight");
        clock.advance_to(dispatch + REQUEST_TIMEOUT);
        let cut = send.await.unwrap();
        assert!(
            matches!(&cut, Err(SendError::Transport(words)) if *words == send_expired()),
            "{:?}",
            cut.map(|landed| landed.status)
        );
        assert_eq!(choke.in_flight(), 0, "the send in flight");
        assert_eq!(
            server.await.unwrap().unwrap(),
            0,
            "the listener's next read is the end of the stream"
        );
    })
    .await;
}

/// The one send record the choke point holds for `endpoint`.
fn record_of(choke: &Arc<ChokePoint>, endpoint: &str) -> SendRecord {
    let mut records: Vec<SendRecord> = choke
        .recent_sends()
        .into_iter()
        .filter(|send| send.endpoint == endpoint)
        .collect();
    assert_eq!(records.len(), 1, "{endpoint}: {records:?}");
    records.remove(0)
}

/// A HEAD's send record says what the GET's does: a complete 2xx that
/// taught no policy is a protocol failure and not ok; a refusal is its
/// status, never a protocol failure, whatever headers it carried. Each
/// HEAD here is a route's opening one (C223), and its GET after it finds
/// the spec's server has answered its path.
#[tokio::test]
async fn a_heads_record_names_a_protocol_failure_only_on_a_2xx() {
    let (served, seen) = answering(vec![
        ("/headerless", answer(raw_response("200 OK", "", 0, ""))),
        (
            "/refused",
            answer(raw_response(
                "403 Forbidden",
                &full_rate_headers("p", None),
                0,
                "",
            )),
        ),
    ]);
    let choke = parked_over(served);
    let head_of = |route: &str| {
        let mut records: Vec<SendRecord> = choke
            .recent_sends()
            .into_iter()
            .filter(|send| send.endpoint == route && send.method == "HEAD")
            .collect();
        assert_eq!(records.len(), 1, "{route}: {records:?}");
        records.remove(0)
    };
    let _ = driven(
        &choke,
        choke.get("headerless-head", &at("/headerless"), choke.now(), ALWAYS),
    )
    .await;
    assert_eq!(
        *seen.lock().unwrap(),
        ["HEAD /headerless", "GET /headerless"]
    );
    let send = head_of("headerless-head");
    assert!(!send.ok, "{send:?}");
    assert!(send.outcome.contains("protocol failure"), "{send:?}");

    spaced(&choke);
    let _ = driven(
        &choke,
        choke.get("refused-head", &at("/refused"), choke.now(), ALWAYS),
    )
    .await;
    assert_eq!(seen.lock().unwrap().len(), 4);
    let send = head_of("refused-head");
    assert!(!send.ok, "{send:?}");
    assert_eq!(send.outcome, "403 Forbidden", "{send:?}");
}

/// A real-wiring test of the production transport, which stays TCP for
/// good (C161).
#[tokio::test]
async fn malformed_200_with_truncated_body_is_network_and_preserves_policy() {
    within_hang(async {
        let route = "malformed-truncated";
        let choke = production_choke(
            Arc::new(ParkingClock::new()),
            Arc::new(Rails::disabled()),
            &Provider::mock(NO_BEARER_API),
        );
        let established_raw = serde_json::json!({ "source": "established" });
        choke
            .limiter
            .lock()
            .unwrap()
            .observe(
                route,
                parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
                established_raw.clone(),
                false,
                Instant::now(),
            )
            .unwrap();
        let (url, server) = serve_one_raw(raw_response("200 OK", "", 100, "{}")).await;

        let result = choke.get(route, &url, choke.now(), ALWAYS).await;
        assert!(matches!(result, Err(SendError::Transport(_))));
        let status = choke.policy_statuses().pop().unwrap();
        assert_eq!(status.headers, established_raw);
        assert_eq!(
            choke.endpoint_state(route),
            EndpointState::Policy("character-list-request-limit".into())
        );
        server.await.unwrap();
    })
    .await;
}

/// C220 (a body stands): a complete 2xx whose rate-limit headers cannot
/// be used comes back to its caller with its body and the failure named,
/// on a GET as on the token POST, and its send record names the failure
/// and is not ok. The send stays counted (C219): on a route no report has
/// reached, it holds the lane a minute; on an established one, it joins
/// the count. A token-shaped body is a GET's body like any other.
#[tokio::test]
async fn c220_a_2xx_with_unusable_headers_keeps_its_body_and_names_its_failure() {
    let body = r#"{"access_token":"at-x","refresh_token":"rt-x","expires_in":3600,"username":"u"}"#;
    let (served, seen) = answering(vec![
        (
            "/headerless",
            answer(raw_response("200 OK", "", body.len(), body)),
        ),
        (
            "/malformed",
            answer(raw_response(
                "200 OK",
                "X-Rate-Limit-Policy: character-list-request-limit\r\n",
                2,
                "{}",
            )),
        ),
    ]);
    let choke = parked_over(served);
    choke.opened("headerless-get");

    let completed = choke
        .get("headerless-get", &at("/headerless"), choke.now(), ALWAYS)
        .await
        .expect("the 2xx comes back");
    assert_eq!(completed.status, http::StatusCode::OK);
    assert_eq!(completed.body.as_deref(), Ok(body));
    assert!(
        matches!(completed.protocol, Some(PolicyObservationError::Parse(_))),
        "the failure is named"
    );
    let send = record_of(&choke, "headerless-get");
    assert!(!send.ok, "{send:?}");
    assert!(send.outcome.contains("protocol failure"), "{send:?}");
    assert_eq!(
        choke.check("headerless-get"),
        Err(UNREACHED_WAIT),
        "a lane no report has reached holds a minute"
    );

    spaced(&choke);
    let route = "malformed-complete";
    choke
        .limiter
        .lock()
        .unwrap()
        .observe(
            route,
            parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
            serde_json::Value::Null,
            false,
            choke.now(),
        )
        .unwrap();
    let completed = choke
        .get(route, &at("/malformed"), choke.now(), ALWAYS)
        .await
        .expect("the 2xx comes back");
    assert_eq!(completed.body.as_deref(), Ok("{}"));
    assert!(completed.protocol.is_some());
    assert!(!record_of(&choke, route).ok);
    assert_eq!(
        choke.check(route),
        Err(Duration::from_millis(10_100)),
        "1 reported and the send counted fill 2 of 2 from its end"
    );
    assert_eq!(*seen.lock().unwrap(), ["GET /headerless", "GET /malformed"]);
}

/// C219's two instants at the choke point, its headers' and its end's: a
/// GET on a lane reported 1 of 2 in a 2:100 window, whose head comes at
/// 0 s and whose body completes at 50 s. A usable report of 2 of 2 is
/// dated when its headers came: the window frees at 100.1 s, 50.1 s after
/// the body, and the late end of a send that brought its lane a usable
/// report moves nothing, so the next send goes then, not later. Headers
/// the parser refuses are no report: the send ends with its body, at
/// 50 s, joining the count (1 of 2 reported, now 2 of 2) and holding the
/// window to 150.1 s; on a lane no report has reached, to 110 s. The
/// journal's line says so: `heard` at its start, `ts` 50 s after, in
/// every case.
#[tokio::test]
async fn c219_a_held_bodys_report_is_dated_at_its_headers_and_its_lost_report_at_its_end() {
    let usable = "X-Rate-Limit-Policy: two-per-100\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 2:100:60\r\nX-Rate-Limit-Account-State: 2:100:0\r\n";
    let unusable = "X-Rate-Limit-Policy: two-per-100\r\n";
    for (case, headers, established, wait) in [
        ("usable", usable, true, Duration::from_millis(50_100)),
        ("unusable", unusable, true, Duration::from_millis(100_100)),
        ("unreached", unusable, false, UNREACHED_WAIT),
    ] {
        let clock = Arc::new(ParkingClock::new());
        let (arrived, arrival) = oneshot::channel();
        let (release, released) = oneshot::channel();
        let (served, _) = answering(vec![(
            "/held",
            held_body(raw_response("200 OK", headers, 2, "{}"), arrived, released),
        )]);
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path().join("c219-journal.jsonl");
        let rails = Rails::with_config_and_clock(
            crate::rails::RailsConfig {
                journal_path: Some(journal.clone()),
                ..crate::rails::RailsConfig::default()
            },
            clock.clone(),
            crate::news::News::scratch(clock.clone()),
        );
        let choke = Arc::new(ChokePoint::with_transport(
            clock.clone(),
            Arc::new(rails),
            &Provider::mock(BASE),
            Box::new(served),
        ));
        if established {
            choke
                .limiter
                .lock()
                .unwrap()
                .observe(
                    "held",
                    Ok(parse(&[
                        ("x-rate-limit-policy", "two-per-100"),
                        ("x-rate-limit-rules", "Account"),
                        ("x-rate-limit-account", "2:100:60"),
                        ("x-rate-limit-account-state", "1:100:0"),
                    ])
                    .unwrap()),
                    serde_json::Value::Null,
                    false,
                    clock.now(),
                )
                .unwrap();
        }
        choke.opened("held");
        let send = tokio::spawn({
            let choke = choke.clone();
            async move {
                let now = choke.now();
                choke.get("held", &at("/held"), now, ALWAYS).await
            }
        });
        arrival.await.unwrap();
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
        clock.advance(Duration::from_secs(50));
        release.send(()).unwrap();
        let completed = tokio::time::timeout(HANG, send)
            .await
            .expect("the body completed")
            .unwrap()
            .expect("a 2xx comes back");
        assert_eq!(completed.body.as_deref(), Ok("{}"), "{case}");
        let text = std::fs::read_to_string(&journal).unwrap();
        let line: serde_json::Value = serde_json::from_str(text.lines().last().unwrap()).unwrap();
        let instants = ["start", "heard", "ts"].map(|key| line[key].clone());
        assert_eq!(
            instants,
            [
                "2000-01-01T00:00:00.000Z",
                "2000-01-01T00:00:00.000Z",
                "2000-01-01T00:00:50.000Z"
            ]
            .map(serde_json::Value::from),
            "{case}: {line}"
        );
        assert_eq!(choke.check("held"), Err(wait), "{case}");
        clock.advance(wait);
        assert_eq!(choke.check("held"), Ok(()), "{case}: admitted then");
    }
}

/// C219's order by events at the choke point: two GETs one after the
/// other, the second handed off the spacing after the first was answered
/// (C222), its report counting both, 2 of 3: the first is never added to
/// it again, and a third goes once the spacing allows. A report at the widest count,
/// `u32::MAX` of `u32::MAX`, holds its window a period and the margin; a
/// send then, whose report is refused, joins that count, which saturates
/// and holds the window again from the send's end, never wrapping to
/// room.
#[tokio::test]
async fn c219_a_pair_at_one_instant_is_counted_once_and_a_maximum_count_saturates() {
    let report = |hits: &str| {
        format!(
            "X-Rate-Limit-Policy: three-per-10\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 3:10:60\r\nX-Rate-Limit-Account-State: {hits}:10:0\r\n"
        )
    };
    let (served, seen) = answering(vec![
        ("/1", answer(raw_response("200 OK", &report("1"), 2, "{}"))),
        ("/2", answer(raw_response("200 OK", &report("2"), 2, "{}"))),
    ]);
    let choke = parked_over(served);
    choke.opened("pair");
    for path in ["/1", "/2"] {
        choke
            .get("pair", &at(path), choke.now(), ALWAYS)
            .await
            .unwrap();
        spaced(&choke);
    }
    assert_eq!(*seen.lock().unwrap(), ["GET /1", "GET /2"]);
    assert_eq!(choke.check("pair"), Ok(()), "2 of 3: room for a third");

    let max = u32::MAX;
    let (served, _) = answering(vec![(
        "/max",
        answer(raw_response(
            "200 OK",
            "X-Rate-Limit-Policy: widest\r\n",
            2,
            "{}",
        )),
    )]);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    choke
        .limiter
        .lock()
        .unwrap()
        .observe(
            "widest",
            Ok(parse(&[
                ("x-rate-limit-policy", "widest"),
                ("x-rate-limit-rules", "Account"),
                ("x-rate-limit-account", &format!("{max}:10:60")),
                ("x-rate-limit-account-state", &format!("{max}:10:0")),
            ])
            .unwrap()),
            serde_json::Value::Null,
            false,
            choke.now(),
        )
        .unwrap();
    assert_eq!(choke.check("widest"), Err(Duration::from_millis(10_100)));
    clock.advance(Duration::from_millis(10_100));
    choke
        .get("widest", &at("/max"), choke.now(), ALWAYS)
        .await
        .unwrap();
    assert_eq!(choke.check("widest"), Err(Duration::from_millis(10_100)));
    assert_eq!(
        choke.eta_for("widest", 3),
        Some(Duration::from_millis(10_100) + 3 * SPACING),
        "the window, then the spacing between each of the four"
    );
}

/// A 2:10 report of `hits` on the policy two routes learn they share,
/// as GGG answers a GET.
fn shared_report(hits: &str) -> String {
    raw_response(
        "200 OK",
        &format!(
            "X-Rate-Limit-Policy: shared-2-10\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 2:10:60\r\nX-Rate-Limit-Account-State: {hits}:10:0\r\n"
        ),
        2,
        "{}",
    )
}

/// A held send's arrival at the server and its release.
type Held = (oneshot::Receiver<()>, oneshot::Sender<()>);

/// A choke point on a parked clock whose server holds each of `paths`
/// whole until its release, `established` already reported 0 of 2 on
/// the shared policy; each path's arrival and release, in order.
fn shared_lane(
    paths: [(&'static str, &'static str); 3],
    established: &[&str],
) -> (Arc<ChokePoint>, Vec<Held>, Arc<Mutex<Vec<String>>>) {
    let mut held = Vec::new();
    let mut answers = Vec::new();
    for (path, hits) in paths {
        let (arrived, arrival) = oneshot::channel();
        let (release, released) = oneshot::channel();
        answers.push((path, held_whole(shared_report(hits), arrived, released)));
        held.push((arrival, release));
    }
    let (served, seen) = answering(answers);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    for route in established {
        choke
            .limiter
            .lock()
            .unwrap()
            .observe(
                route,
                Ok(parse(&[
                    ("x-rate-limit-policy", "shared-2-10"),
                    ("x-rate-limit-rules", "Account"),
                    ("x-rate-limit-account", "2:10:60"),
                    ("x-rate-limit-account-state", "0:10:0"),
                ])
                .unwrap()),
                serde_json::Value::Null,
                false,
                clock.now(),
            )
            .unwrap();
    }
    // C222's lanes are the subject: each route is opened, its sends GETs.
    for route in ["a", "b", "c"] {
        choke.opened(route);
    }
    (choke, held, seen)
}

fn get_on(
    choke: &Arc<ChokePoint>,
    route: &'static str,
    path: &'static str,
) -> tokio::task::JoinHandle<Result<CompletedResponse, SendError>> {
    let choke = choke.clone();
    tokio::spawn(async move {
        let now = choke.now();
        choke.get(route, &at(path), now, ALWAYS).await
    })
}

/// C219's one over: a report counts the sends handed off after its
/// request, so two routes that learn they share a lane may each have a
/// send the other's report leaves out. GET A, then GET B on the other
/// route while A is unanswered, in both discovery orders (A's route
/// established and B's not, then the reverse); GGG counts B first (1 of
/// 2) and A second (2 of 2), and A's headers reach the daemon first. B's
/// report, the newer, is the count: 1 of 2, so one send more goes, the
/// one over, and no second: with that send out, the lane is full again.
/// A lane whose policy both routes knew before either handoff never
/// admits one over: A holds the lane until it has ended (C222, a send's
/// start), so B's report counts A. Each next start waits out the
/// spacing, by the test's hand.
#[tokio::test]
async fn c219_the_discovery_overlap_admits_at_most_one_send_over() {
    for established in ["a", "b"] {
        let (choke, held, seen) =
            shared_lane([("/a", "2"), ("/b", "1"), ("/c", "2")], &[established]);
        let mut held = held.into_iter();
        let (a_arrival, release_a) = held.next().unwrap();
        let (b_arrival, release_b) = held.next().unwrap();
        let (c_arrival, release_c) = held.next().unwrap();
        let a = get_on(&choke, "a", "/a");
        within_hang(a_arrival).await.unwrap();
        let b = get_on(&choke, "b", "/b");
        spaced(&choke);
        within_hang(b_arrival).await.unwrap();
        release_a.send(()).unwrap();
        within_hang(a).await.unwrap().unwrap();
        release_b.send(()).unwrap();
        within_hang(b).await.unwrap().unwrap();
        assert_eq!(choke.lanes().key("a"), "shared-2-10", "{established}");
        assert_eq!(choke.lanes().key("b"), "shared-2-10", "{established}");
        spaced(&choke);
        assert_eq!(choke.check("a"), Ok(()), "{established}: the one over");
        let c = get_on(&choke, "a", "/c");
        within_hang(c_arrival).await.unwrap();
        assert_eq!(
            choke.check("b"),
            Err(Duration::from_millis(10_100) - SPACING),
            "{established}: no second over, its window from B's report, a \
             spacing before"
        );
        release_c.send(()).unwrap();
        within_hang(c).await.unwrap().unwrap();
        assert_eq!(
            *seen.lock().unwrap(),
            ["GET /a", "GET /b", "GET /c"],
            "{established}"
        );
    }

    let (choke, held, seen) = shared_lane([("/a", "1"), ("/b", "2"), ("/c", "2")], &["a", "b"]);
    let mut held = held.into_iter();
    let (a_arrival, release_a) = held.next().unwrap();
    let (b_arrival, release_b) = held.next().unwrap();
    let a = get_on(&choke, "a", "/a");
    within_hang(a_arrival).await.unwrap();
    let b = get_on(&choke, "b", "/b");
    for _ in 0..16 {
        tokio::task::yield_now().await;
    }
    assert_eq!(*seen.lock().unwrap(), ["GET /a"], "one send per known lane");
    release_a.send(()).unwrap();
    within_hang(a).await.unwrap().unwrap();
    spaced(&choke);
    within_hang(b_arrival).await.unwrap();
    release_b.send(()).unwrap();
    within_hang(b).await.unwrap().unwrap();
    assert_eq!(
        choke.check("a"),
        Err(Duration::from_millis(10_100)),
        "B's report counts A: 2 of 2"
    );
}

/// C219's ETA is admission's wait run forward, every wait admission
/// reads in it: a lane no report has reached, held a minute after a
/// counted send that brought none, holds every queue position as long,
/// each the spacing after the one before (C222).
#[test]
fn c219_the_eta_of_a_lane_no_report_has_reached_waits_its_minute() {
    let now = far_future();
    let mut l = Limiter::new();
    let send = l.issue("league", true);
    l.end(send, now, true);
    let spaced = |first: Duration, k: u32| first + SPACING * k;
    assert_eq!(l.wait_for("league", now), UNREACHED_WAIT);
    assert_eq!(
        l.etas_for("league", 3, now),
        [0, 1, 2].map(|k| spaced(UNREACHED_WAIT, k))
    );
    assert_eq!(l.eta_for("league", 2, now), spaced(UNREACHED_WAIT, 2));
    let later = now + Duration::from_secs(45);
    assert_eq!(
        l.etas_for("league", 2, later),
        [0, 1].map(|k| spaced(Duration::from_secs(15), k))
    );
}

/// C219's ETA reads each simulated send's count as admission would at
/// its start, a count past its period included: a report of 1 of 2 in a
/// 10 s window, 20 s ago, nothing unanswered, lets the first two queued
/// sends go now and the spacing after (C222), and the third a period and
/// the margin after them.
#[test]
fn c219_the_eta_lets_a_below_limit_count_expire_before_a_simulated_send() {
    let now = far_future();
    let mut l = Limiter::new();
    l.observe(
        "/ep",
        Ok(parse(&[
            ("x-rate-limit-policy", "p"),
            ("x-rate-limit-rules", "Account"),
            ("x-rate-limit-account", "2:10:60"),
            ("x-rate-limit-account-state", "1:10:0"),
        ])
        .unwrap()),
        serde_json::Value::Null,
        false,
        now - Duration::from_secs(20),
    )
    .unwrap();
    let etas = l.etas_for("/ep", 3, now);
    for (k, (eta, expect)) in etas.iter().zip([0.0, 0.2, 10.3]).enumerate() {
        assert_wait(&format!("position {k}"), *eta, expect);
    }
}

/// C223 with C222 (a send's start): a route's opening HEAD whose report
/// names a lane holds that lane until its exchange ends, as any send's
/// does: its body held, until it is let go; its body failed, until the
/// cut at its deadline. Another route's GET on that lane waits for it,
/// and goes once the HEAD's exchange ends; the HEAD's own GET follows it
/// too, the route opened.
#[tokio::test]
async fn c223_a_heads_report_holds_its_lane_until_its_body_ends() {
    // A roomy window: only the lane holds a send here, never the count.
    let report = "X-Rate-Limit-Policy: shared-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 10:10:60\r\nX-Rate-Limit-Account-State: 1:10:0\r\n";
    for failed in [false, true] {
        let case = if failed {
            "its body failed"
        } else {
            "its body held"
        };
        let (arrived_tx, arrived) = oneshot::channel();
        let (release_tx, release) = oneshot::channel();
        let head = raw_response("200 OK", report, 2, "{}");
        let opening: Answer1 = if failed {
            Box::new(move || {
                let _ = arrived_tx.send(());
                Box::pin(async move { Reply::SilentBody(head) })
            })
        } else {
            held_body(head, arrived_tx, release)
        };
        let (served, seen) = answering(vec![
            ("/opening", opening),
            ("/peer", answer(raw_response("200 OK", report, 2, "{}"))),
        ]);
        let clock = Arc::new(ParkingClock::new());
        let choke = parked_on(&clock, served);
        establish_one_of_two(&choke, "peer", "shared-policy");

        let opening = tokio::spawn({
            let choke = choke.clone();
            async move {
                choke
                    .get("opening", &at("/opening"), choke.now(), ALWAYS)
                    .await
            }
        });
        arrived.await.unwrap();
        within_hang(async {
            while choke.endpoint_state("opening") != EndpointState::Policy("shared-policy".into()) {
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(
            choke
                .limiter
                .lock()
                .unwrap()
                .admit("peer", choke.now() + SPACING),
            Admission::Busy,
            "{case}: the HEAD's report put it on the peer's lane"
        );
        let peer = tokio::spawn({
            let choke = choke.clone();
            async move { choke.get("peer", &at("/peer"), choke.now(), ALWAYS).await }
        });
        for _ in 0..64 {
            clock.pass_spacing();
            tokio::task::yield_now().await;
        }
        assert!(
            !peer.is_finished(),
            "{case}: the peer's GET went past a busy lane"
        );
        assert_eq!(*seen.lock().unwrap(), ["HEAD /opening"], "{case}");

        // Let the body go, or let the clock reach the HEAD's deadline.
        let _ = release_tx.send(());
        within_hang(async {
            while !(peer.is_finished() && opening.is_finished()) {
                if !clock.pass_spacing() && failed {
                    clock.advance_to_next();
                }
                tokio::task::yield_now().await;
            }
        })
        .await;
        assert_eq!(peer.await.unwrap().unwrap().status.as_u16(), 200, "{case}");
        assert!(
            !choke.lanes().head_due("opening"),
            "{case}: the HEAD opened its route"
        );
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[0], "HEAD /opening", "{case}");
        assert_eq!(seen.len(), 3, "{case}: {seen:?}");
        assert!(seen.contains(&"GET /peer".to_string()), "{case}: {seen:?}");
        assert!(
            seen.contains(&"GET /opening".to_string()),
            "{case}: {seen:?}"
        );
    }
}

/// C223 with C222: two sends on one route not yet opened, the first's
/// opening HEAD out with its body held. The second waits for the lane,
/// and once the HEAD's body ends the route is opened: each goes as a GET,
/// so the wire reads `HEAD, GET, GET` and never a second HEAD.
#[tokio::test]
async fn c223_two_sends_on_one_route_behind_a_held_head_body_go_head_get_get() {
    let (arrived_tx, arrived) = oneshot::channel();
    let (release_tx, release) = oneshot::channel();
    let report = "X-Rate-Limit-Policy: one-route-policy\r\nX-Rate-Limit-Rules: Account\r\n\
X-Rate-Limit-Account: 10:10:60\r\nX-Rate-Limit-Account-State: 1:10:0\r\n";
    let (served, seen) = answering(vec![
        (
            "/first",
            held_body(raw_response("200 OK", report, 2, "{}"), arrived_tx, release),
        ),
        ("/second", answer(raw_response("200 OK", report, 2, "{}"))),
    ]);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    let send = |path: &'static str| {
        let choke = choke.clone();
        tokio::spawn(async move { choke.get("one", &at(path), choke.now(), ALWAYS).await })
    };
    let first = send("/first");
    arrived.await.unwrap();
    let second = send("/second");
    for _ in 0..64 {
        clock.pass_spacing();
        tokio::task::yield_now().await;
    }
    assert!(!second.is_finished(), "the second went past a busy lane");
    assert_eq!(*seen.lock().unwrap(), ["HEAD /first"]);

    release_tx.send(()).unwrap();
    within_hang(async {
        while !(first.is_finished() && second.is_finished()) {
            clock.pass_spacing();
            tokio::task::yield_now().await;
        }
    })
    .await;
    let _ = first.await.unwrap();
    assert_eq!(second.await.unwrap().unwrap().status.as_u16(), 200);
    let seen = seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 3, "{seen:?}");
    assert_eq!(seen[0], "HEAD /first");
    assert!(
        seen[1..].iter().all(|request| request.starts_with("GET ")),
        "{seen:?}"
    );
}

/// C219's two instants of a lane: a quote's and the dashboard's age of
/// the rules is when their report came, and a send since that ends with
/// no report moves only when the lane frees. A report 50 s old, then a
/// counted send ending now with none: the rules read 50 s old, and the
/// window the send fills frees a period and the margin from now.
#[test]
fn c219_the_rules_age_from_their_report_and_a_send_with_none_moves_only_the_wait() {
    let now = far_future();
    let mut l = Limiter::new();
    l.observe(
        "/character",
        parse(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
        serde_json::Value::Null,
        true,
        now - Duration::from_secs(50),
    )
    .unwrap();
    let send = l.issue("/character", true);
    l.end(send, now, true);
    assert_wait("the wait", l.wait_for("/character", now), 10.1);
    assert_eq!(
        l.project("/character", 0, now).observed_seconds_ago,
        Some(50)
    );
    assert_wait(
        "the dashboard's age",
        Duration::from_secs_f64(l.statuses(now)[0].last_observed_seconds_ago),
        50.0,
    );
}

/// A server that answers its first request with what `first` builds from
/// its base URL and every later one with a 200 carrying full policy
/// headers, counting the requests that reach it. Every answer closes its
/// connection, so a followed redirect is a new connection and is counted.
async fn counting_server(
    first: impl FnOnce(&str) -> String,
) -> (
    String,
    Arc<std::sync::atomic::AtomicUsize>,
    tokio::task::JoinHandle<()>,
) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let first = first(&base);
    let requests = Arc::new(AtomicUsize::new(0));
    let seen = requests.clone();
    let task = tokio::spawn(async move {
        loop {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = [0; 4096];
            let _ = stream.read(&mut request).await.unwrap();
            let answer = if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                first.clone()
            } else {
                raw_response("200 OK", &full_rate_headers("c130-after", None), 2, "{}")
            };
            stream.write_all(answer.as_bytes()).await.unwrap();
        }
    });
    (base, requests, task)
}

/// A 3xx carrying full policy headers and a `Location`.
fn redirect_response(status: &str, location: &str) -> String {
    raw_response(
        status,
        &format!(
            "{}Location: {location}\r\n",
            full_rate_headers("c130-policy", None)
        ),
        0,
        "",
    )
}

/// C130: the one client follows no redirect. A 307 on the token POST and
/// a 302 on a GET each land as the response they are: one request reaches
/// the server, the choke point records one send, and the journal writes
/// one line whose headers keep the `location` with its query reduced to a
/// mark. A bearer GET whose 302 points at another port, or at another
/// path on its own origin, sends nothing more.
///
/// A real-wiring test of the production transport, which stays TCP for
/// good (C161).
#[tokio::test]
async fn a_3xx_is_one_send_one_journal_line_and_no_second_request() {
    within_hang(async {
        use crate::rails::RailsConfig;
        use std::sync::atomic::Ordering;
        const SECRET: &str = "c130-sentinel-code";

        for (method, status_line, status) in [
            ("POST", "307 Temporary Redirect", 307),
            ("GET", "302 Found", 302),
        ] {
            let (base, requests, server) = counting_server(|base| {
                redirect_response(status_line, &format!("{base}/elsewhere?code={SECRET}"))
            })
            .await;
            let temp = tempfile::tempdir().unwrap();
            let journal = temp.path().join("c130-journal.jsonl");
            let rails = Arc::new(Rails::with_config(RailsConfig {
                journal_path: Some(journal.clone()),
                ..RailsConfig::default()
            }));
            let choke =
                production_choke(Arc::new(ParkingClock::new()), rails, &Provider::mock(NO_BEARER_API));

            let url = format!("{base}/start");
            let landed = match method {
                "POST" => {
                    choke
                        .post_form(
                            "oauth-token",
                            &url,
                            &[
                                ("grant_type", "refresh_token"),
                                ("refresh_token", "c130-rt"),
                            ],
                            choke.now(),
                            ALWAYS,
                        )
                        .await
                }
                _ => {
                    choke.opened("c130-get");
                    choke
                        .get("c130-get", &url, choke.now(), ALWAYS)
                        .await
                }
            };
            assert_eq!(
                requests.load(Ordering::SeqCst),
                1,
                "a {status} on {method} reached the server more than once: the redirect was followed"
            );
            let landed = landed.unwrap_or_else(|error| panic!("{method} {status}: {error}"));
            assert_eq!(landed.status.as_u16(), status, "{method}");
            let sends = choke.recent_sends();
            assert_eq!(sends.len(), 1, "{method}: one send recorded");
            assert!(!sends[0].ok, "{method}: a 3xx is not a success");

            let text = std::fs::read_to_string(&journal).unwrap();
            let lines: Vec<serde_json::Value> = text
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            assert_eq!(lines.len(), 2, "the header and one send: {text}");
            assert_eq!(lines[1]["method"], method);
            assert_eq!(lines[1]["status"], status);
            assert_eq!(
                lines[1]["headers"]["location"],
                format!("{base}/elsewhere?…"),
                "{text}"
            );
            assert!(!text.contains(SECRET), "the journal kept the query: {text}");
            server.abort();
        }

        // The bearer arm: a 302 to another port of the same host (the residual
        // past C128's check, which judges only the URL a caller hands in), and
        // to another path of the API origin itself.
        let foreign = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let foreign_port = foreign.local_addr().unwrap().port();
        for elsewhere in ["foreign", "own"] {
            let (base, requests, server) = counting_server(|base| {
                let location = match elsewhere {
                    "foreign" => format!("http://127.0.0.1:{foreign_port}/x"),
                    _ => format!("{base}/x"),
                };
                redirect_response("302 Found", &location)
            })
            .await;
            let choke = production_choke(
                Arc::new(ParkingClock::new()),
                Arc::new(Rails::disabled()),
                &Provider::mock(&base),
            );
            let bearer = || bearing("c128-token");
            choke.opened("c130-bearer");
            let landed = choke
                .get_bearer(
                    "c130-bearer",
                    &format!("{base}/profile"),
                    bearer(),
                    choke.now(),
                    ALWAYS,
                )
                .await;
            assert_eq!(
                requests.load(Ordering::SeqCst),
                1,
                "a bearer GET's 302 to the {elsewhere} location was followed"
            );
            assert!(
                tokio::time::timeout(Duration::from_millis(200), foreign.accept())
                    .await
                    .is_err(),
                "a bearer GET's 302 to the {elsewhere} location reached the foreign port"
            );
            assert_eq!(landed.expect("the 302 lands").status.as_u16(), 302);
            assert_eq!(choke.recent_sends().len(), 1, "{elsewhere}: one send");
            server.abort();
        }
    })
    .await;
}

#[test]
fn a_journaled_location_keeps_its_origin_and_path_and_marks_the_rest() {
    // Every arm is judged before the assert, so a red names them all.
    let mut wrong = Vec::new();
    for (raw, kept) in [
        (
            "https://api.example/oauth/token",
            "https://api.example/oauth/token",
        ),
        (
            "https://api.example:8443/a?code=s",
            "https://api.example:8443/a?…",
        ),
        (
            "https://u:p@api.example/a#access_token=s",
            "https://api.example/a#…",
        ),
        ("/relative?refresh_token=s#t", "/relative?…#…"),
        ("/relative#t?x", "/relative#…"),
        // A scheme-relative reference names its own host: shown, with
        // its user information dropped like an absolute one's.
        ("//u:p@evil.example/x?code=s", "//evil.example/x?…"),
        ("//evil.example/x?code=s", "//evil.example/x?…"),
        ("//evil.example:8443/x", "//evil.example:8443/x"),
        ("\\\\evil\\cb?code=s", "//evil/cb?…"),
        ("https:\\\\evil\\cb?code=s", "https://evil/cb?…"),
        // A path-relative one is the path it resolves to.
        ("cb/next?code=s", "/cb/next?…"),
        ("https://secretuser@h/", "https://h/"),
        (
            "https://bücher.example/x?y",
            "https://xn--bcher-kva.example/x?…",
        ),
        ("  https://h/a\tb?code=s", "https://h/ab?…"),
        // A host-less scheme has no origin to show: the scheme alone.
        ("data:text/plain,secret", "data:…"),
        ("mailto:secret@h", "mailto:…"),
        ("urn:secret", "urn:…"),
        ("https://[bad/x?code=s", "<unreadable location>"),
    ] {
        let got = redacted_location(raw);
        if got != kept {
            wrong.push(format!("{raw:?} gave {got:?}, not {kept:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // A location past the bound is cut, and its marks survive the cut.
    let long = format!("https://h/{}?code=s", "a".repeat(200_000));
    let kept = redacted_location(&long);
    assert!(kept.starts_with("https://h/aaa"), "{kept}");
    assert!(kept.ends_with("…?…"), "{kept}");
    assert_eq!(kept.chars().count(), LOCATION_CHARS + 3, "{kept}");
    // One exactly at the bound is whole, no mark.
    let at_bound = format!(
        "https://h/{}",
        "a".repeat(LOCATION_CHARS - "https://h/".len())
    );
    assert_eq!(redacted_location(&at_bound), at_bound);
}

/// A real-wiring test of the production transport, which stays TCP for
/// good (C161).
#[tokio::test]
async fn truncated_429_and_500_keep_status_and_record_transfer_evidence() {
    within_hang(async {
        for (status_line, status, retry_after) in [
            ("429 Too Many Requests", 429, Some(0)),
            ("500 Internal Server Error", 500, None),
        ] {
            let route = format!("truncated-{status}");
            let raw = raw_response(
                status_line,
                &full_rate_headers(&format!("policy-{status}"), retry_after),
                100,
                "{}",
            );
            let (url, server) = serve_one_raw(raw).await;
            let choke = production_choke(
                Arc::new(ParkingClock::new()),
                Arc::new(Rails::disabled()),
                &Provider::mock(NO_BEARER_API),
            );

            choke.opened(&route);
            let response = choke
                .get(&route, &url, choke.now(), ALWAYS)
                .await
                .expect("non-2xx status keeps precedence over body failure");
            assert_eq!(response.status.as_u16(), status);
            assert!(response.body.is_err());
            let send = choke.recent_sends().pop().unwrap();
            assert!(!send.ok);
            assert!(send.outcome.starts_with(status_line));
            assert!(send.outcome.contains("body transfer failure"));
            // reqwest's own words for a cut body, which a job's failure
            // carries to a user: held here, where reqwest runs (C161: the
            // door's scenarios meet the test transport's words instead).
            let words = "error decoding response body";
            assert!(
                response
                    .body
                    .as_ref()
                    .is_err_and(|error| error.contains(words)),
                "{:?}",
                response.body
            );
            assert!(send.outcome.contains(words), "{}", send.outcome);
            server.await.unwrap();
        }
    })
    .await;
}

/// C222 (a send's start) at the seam: each send of the seam's table that
/// carries a body (the bearer GET, the token POST, the plain GET) holds
/// its lane until its body completes, and no lane holds another. Per
/// row, on the parking clock, with every body held: three sends on three
/// routes, three lanes, all reach the transport before any body is let
/// go, each 200 ms after the one before; then two sends on one route,
/// the second reaching the transport only after the first's body
/// completes, and 200 ms after the first's start at the soonest
/// (invariant 1).
#[tokio::test]
async fn c222_each_send_holds_its_lane_until_its_body_completes() {
    for row in SEAM_TABLE.iter().filter(|row| row.method != "HEAD") {
        let name = format!("{} {}", row.method, row.route);
        let clock = Arc::new(ParkingClock::new());
        let origin = clock.now();
        let (arrived_tx, mut arrived_rx) = mpsc::unbounded_channel();
        let mut release_senders = Vec::new();
        let mut paths = Vec::new();
        for (index, path) in ["/0", "/1", "/2", "/3", "/4"].into_iter().enumerate() {
            let (sender, release) = oneshot::channel();
            release_senders.push(Some(sender));
            let arrived = arrived_tx.clone();
            let at_arrival = clock.clone();
            let headers = full_rate_headers(&format!("body-policy-{index}"), None);
            let response = raw_response("200 OK", &headers, 2, "{}");
            let held: Answer1 = Box::new(move || {
                arrived.send((index, at_arrival.now() - origin)).unwrap();
                Box::pin(async move { Reply::Held(response, release) })
            });
            paths.push((path, held));
        }
        let (served, seen) = answering(paths);
        let choke = parked_on(&clock, served);
        let send = |index: usize, route: String| {
            let choke = choke.clone();
            let url = at(&format!("/{index}"));
            tokio::spawn(async move { send_seam_row_as(&choke, row, &route, &url).await })
        };

        // Three lanes: each starts as the spacing lets it, none held by
        // another's body.
        let lanes: Vec<_> = (0..3)
            .map(|index| send(index, format!("{}-{index}", row.route)))
            .collect();
        // Each send out sleeps its deadline on the clock, each other its
        // spacing: three sleeps at each start, the spacing's the soonest.
        let mut starts = Vec::new();
        for k in 0..3 {
            parked(&clock, 3).await;
            let next = tokio::time::timeout(HANG, arrived_rx.recv())
                .await
                .expect("a send on a free lane starts")
                .unwrap();
            starts.push(next);
            if k < 2 {
                clock.advance_to_next();
            }
        }
        let at: Vec<_> = starts.iter().map(|(_, at)| *at).collect();
        assert_eq!(
            at,
            [Duration::ZERO, SPACING, 2 * SPACING],
            "{name}: three lanes start 200 ms apart, no body let go"
        );
        for (index, _) in &starts {
            release_senders[*index].take().unwrap().send(()).unwrap();
        }
        for send in lanes {
            assert_eq!(send.await.unwrap(), Ok(200), "{name}");
        }

        // One lane: the second send waits for the first's body.
        let shared = format!("{}-shared", row.route);
        let first = send(3, shared.clone());
        // The spacing since the third lane's start.
        parked(&clock, 1).await;
        clock.advance_to_next();
        let (_, first_at) = tokio::time::timeout(HANG, arrived_rx.recv())
            .await
            .expect("the first send on the lane starts")
            .unwrap();
        let second = send(4, shared);
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        clock.advance(SPACING * 2);
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        assert!(
            arrived_rx.try_recv().is_err(),
            "{name}: a second send on a lane went beside its first's body"
        );
        release_senders[3].take().unwrap().send(()).unwrap();
        assert_eq!(first.await.unwrap(), Ok(200), "{name}");
        let (index, second_at) = tokio::time::timeout(HANG, arrived_rx.recv())
            .await
            .expect("the lane freed at the first's end")
            .unwrap();
        assert_eq!(index, 4, "{name}");
        assert!(second_at >= first_at + SPACING, "{name}");
        release_senders[4].take().unwrap().send(()).unwrap();
        assert_eq!(second.await.unwrap(), Ok(200), "{name}");
        assert_eq!(seen.lock().unwrap().len(), 5, "{name}");
    }
}

/// [`roomy`]'s report as an answer's headers.
fn roomy_headers(policy: &str) -> String {
    format!(
        "X-Rate-Limit-Policy: {policy}\r\nX-Rate-Limit-Rules: Account\r\nX-Rate-Limit-Account: 100:60:60\r\nX-Rate-Limit-Account-State: 1:60:0\r\n"
    )
}

/// `choke`'s GET on `route` at `path`, spawned: its status, or its error.
fn spawn_get(
    choke: &Arc<ChokePoint>,
    route: &'static str,
    path: &str,
) -> tokio::task::JoinHandle<Result<u16, String>> {
    let (choke, url) = (choke.clone(), at(path));
    tokio::spawn(async move {
        choke
            .get(route, &url, choke.now(), ALWAYS)
            .await
            .map(|response| response.status.as_u16())
            .map_err(|error| error.to_string())
    })
}

/// The runtime let run, `choke`'s clock unmoved, so a send that can
/// start does.
async fn let_run() {
    for _ in 0..1_000 {
        tokio::task::yield_now().await;
    }
}

/// C222 (a send's start): a send counts against the lane its route is
/// on now, through the seam. Routes `x` and `w` share lane `q`, `y` is
/// on lane `p`. `x`'s GET is out, its answer withheld, and `w`'s waits
/// for lane `q`. `x`'s headers come, reporting `p`: `x`'s send moves to
/// lane `p`, so `w`, parked on the lane it left, starts while `x`'s body
/// is still withheld, and `y`, on the lane it joined, waits until that
/// body ends.
#[tokio::test]
async fn c222_a_moved_route_holds_its_new_lane_until_its_body_ends() {
    let (x_arrived_tx, x_arrived) = oneshot::channel();
    let (headers_tx, headers) = oneshot::channel::<()>();
    let (body_tx, body) = oneshot::channel();
    let x_answer = raw_response("200 OK", &roomy_headers("p"), 2, "{}");
    let x: Answer1 = Box::new(move || {
        let _ = x_arrived_tx.send(());
        Box::pin(async move {
            let _ = headers.await;
            Reply::Held(x_answer, body)
        })
    });
    let (served, hits) = answering(vec![
        ("/x", x),
        (
            "/w",
            answer(raw_response("200 OK", &roomy_headers("q"), 2, "{}")),
        ),
        (
            "/y",
            answer(raw_response("200 OK", &roomy_headers("p"), 2, "{}")),
        ),
    ]);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    {
        let mut limiter = choke.limiter.lock().unwrap();
        for (route, policy) in [("x", "q"), ("w", "q"), ("y", "p")] {
            limiter
                .observe(
                    route,
                    Ok(roomy(policy)),
                    serde_json::Value::Null,
                    false,
                    clock.now(),
                )
                .unwrap();
        }
    }

    let x = spawn_get(&choke, "x", "/x");
    x_arrived.await.unwrap();
    spaced(&choke);
    let w = spawn_get(&choke, "w", "/w");
    let_run().await;
    assert_eq!(*hits.lock().unwrap(), ["GET /x"], "w waits for lane q");

    headers_tx.send(()).unwrap();
    assert_eq!(w.await.unwrap(), Ok(200), "w starts on the lane x left");
    spaced(&choke);
    let y = spawn_get(&choke, "y", "/y");
    let_run().await;
    assert_eq!(
        *hits.lock().unwrap(),
        ["GET /x", "GET /w"],
        "y waits for lane p, which x's body holds"
    );

    body_tx.send(()).unwrap();
    assert_eq!(x.await.unwrap(), Ok(200));
    assert_eq!(y.await.unwrap(), Ok(200), "y starts at x's end");
    assert_eq!(*hits.lock().unwrap(), ["GET /x", "GET /w", "GET /y"]);
}

/// C225 with C222 (a send's start): a send's start is recorded before
/// its request leaves, and the spacing counts from the leaving. A GET on
/// lane `a` whose record takes 0.3 s; a GET on lane `b` asked for the
/// moment it has left waits the whole spacing from then, not from before
/// the record. Breaker: read the handoff's instant before the record,
/// and `b` leaves at once, 0 ms after `a`.
#[tokio::test]
async fn c225_the_spacing_counts_from_a_request_leaving_not_from_its_record() {
    let ok = |policy| answer(raw_response("200 OK", &roomy_headers(policy), 2, "{}"));
    let (served, hits) = answering(vec![("/a", ok("a")), ("/b", ok("b"))]);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    choke.opened("a");
    choke.opened("b");

    // A record of its start that takes 0.3 s of the clock, as a slow
    // disk would.
    let slow = || {
        clock.advance(Duration::from_millis(300));
        true
    };
    let sent = choke.get_begun("a", &at("/a"), choke.now(), slow).await;
    assert_eq!(
        sent.map(|response| response.status.as_u16()).ok(),
        Some(200)
    );
    let b = spawn_get(&choke, "b", "/b");
    let_run().await;
    clock.advance(SPACING - Duration::from_millis(1));
    let_run().await;
    assert_eq!(
        *hits.lock().unwrap(),
        ["GET /a"],
        "b waits the spacing from a's leaving"
    );
    clock.advance(Duration::from_millis(1));
    assert_eq!(b.await.unwrap(), Ok(200));
    assert_eq!(*hits.lock().unwrap(), ["GET /a", "GET /b"]);
}

/// C222 with C216 (a 429 closes its lane): the next send on a lane meets
/// the closure its predecessor's answer made. A GET is out on a route,
/// its answer withheld, and a second GET on the same route waits for the
/// lane. The first is answered GGG's own 429: the lane frees closed, and
/// the second, at its next step, waits on the closure, unsent. The
/// closure is the lane's: another route that learned the same policy is
/// closed by it too, and a route on another policy is not.
#[tokio::test]
async fn c222_the_next_send_on_a_lane_meets_the_closure_its_predecessor_made() {
    let (arrived_tx, arrived) = oneshot::channel();
    let (release_tx, release) = oneshot::channel();
    let limited = raw_response(
        "429 Too Many Requests",
        &full_rate_headers("closing-policy", Some(30)),
        2,
        "{}",
    );
    let (served, hits) = answering(vec![("/first", held_whole(limited, arrived_tx, release))]);
    let clock = Arc::new(ParkingClock::new());
    let choke = parked_on(&clock, served);
    for (route, policy) in [
        ("closing", "closing-policy"),
        ("closing-sibling", "closing-policy"),
        ("elsewhere", "other-policy"),
    ] {
        choke
            .limiter
            .lock()
            .unwrap()
            .observe(
                route,
                Ok(roomy(policy)),
                serde_json::Value::Null,
                false,
                clock.now(),
            )
            .unwrap();
    }

    let first = spawn_get(&choke, "closing", "/first");
    arrived.await.unwrap();
    spaced(&choke);
    let second = spawn_get(&choke, "closing", "/second");
    let_run().await;
    assert_eq!(
        *hits.lock().unwrap(),
        ["GET /first"],
        "the second waits for the lane"
    );

    release_tx.send(()).unwrap();
    assert_eq!(first.await.unwrap(), Ok(429));
    // The first's deadline gone, the one sleep is the second's.
    parked(&clock, 1).await;
    let_run().await;
    assert!(!second.is_finished(), "the second went past the closure");
    assert!(
        choke
            .check("closing")
            .is_err_and(|wait| wait > Duration::from_secs(30)),
        "the lane is closed past the 429's wait"
    );
    assert!(
        choke
            .check("closing-sibling")
            .is_err_and(|wait| wait > Duration::from_secs(30)),
        "a route on the same policy is closed with its lane"
    );
    assert!(
        !choke
            .check("elsewhere")
            .is_err_and(|wait| wait > Duration::from_secs(30)),
        "a route on another policy is not closed"
    );
    assert_eq!(
        *hits.lock().unwrap(),
        ["GET /first"],
        "nothing of the second was sent"
    );
    second.abort();
}

#[test]
fn url_path_strips_host() {
    assert_eq!(
        url_path("https://api.pathofexile.com/stash/Standard"),
        "/stash/Standard"
    );
    assert_eq!(url_path("http://127.0.0.1:5555/character"), "/character");
}

// ---- scope keying ---------------------------------------------------

fn char_list_state(state: &'static str) -> Vec<(&'static str, &'static str)> {
    with_state(CHAR_LIST, state)
}

/// N37's property, in the limiter: `Account` rules are paced per
/// account. Alice fills `character-list-request-limit` (2 per 10 s);
/// Bob's first response on the same policy reports *his* count (0→1) —
/// which must not free Alice's window (as one shared state, overwritten,
/// would).
#[test]
fn account_rules_are_paced_per_account() {
    let now = far_future();
    let mut l = Limiter::new();
    let alice = endpoint_key("character-list", Some("Alice#1234"));
    let bob = endpoint_key("character-list", Some("Bob#0001"));
    run(
        &mut l,
        &alice,
        &char_list_state("2:10:0,2:300:0"),
        &[1.0, 0.5],
        now,
    );
    // Alice's window is full: the next send waits one period and the
    // margin from her last report, half a second ago.
    let alice_wait = l.wait_for(&alice, now);
    assert_wait("alice", alice_wait, 10.0 + 0.1 - 0.5);
    assert_eq!(
        l.wait_for(&bob, now),
        Duration::ZERO,
        "Bob is unknown, not held"
    );
    // Bob's probe + first send land, reporting his own counters.
    l.observe(
        &bob,
        parse(&char_list_state("0:10:0,0:300:0")),
        serde_json::Value::Null,
        false,
        now,
    )
    .unwrap();
    run(
        &mut l,
        &bob,
        &char_list_state("1:10:0,1:300:0"),
        &[0.0],
        now,
    );
    assert_eq!(
        l.wait_for(&alice, now),
        alice_wait,
        "Bob's counters did not touch Alice's state"
    );
    assert_eq!(l.wait_for(&bob, now), Duration::ZERO, "Bob has room");
    // Two states under one policy name, and the endpoint keys show which.
    let mut keys: Vec<String> = l.statuses(now).into_iter().map(|p| p.policy).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![
            "character-list-request-limit@Alice#1234".to_string(),
            "character-list-request-limit@Bob#0001".to_string()
        ]
    );
}

/// `Ip` rules are one counter for everyone behind this machine (N33's
/// token endpoint): two accounts' sends share it.
#[test]
fn ip_rules_share_state_across_accounts() {
    const TOKEN: &[(&str, &str)] = &[
        ("x-rate-limit-policy", "token-request-limit"),
        ("x-rate-limit-rules", "Ip"),
        ("x-rate-limit-ip", "2:30:30"),
        ("x-rate-limit-ip-state", "2:30:0"),
    ];
    // The daemon posts every account's token request on the bare
    // `oauth-token` key (auth.rs): an accounted key on a probe-less Ip
    // route would be Unknown — and unpaced — on its first use.
    let now = far_future();
    let mut l = Limiter::new();
    run(&mut l, "oauth-token", TOKEN, &[2.0, 1.0], now);
    assert!(
        l.wait_for("oauth-token", now) > Duration::ZERO,
        "Alice's two logins fill it"
    );
    run(&mut l, "oauth-token", TOKEN, &[0.5], now);
    assert!(
        l.wait_for("oauth-token", now) > Duration::ZERO,
        "Bob's login shares the Ip counter"
    );
    assert_eq!(
        l.statuses(now)
            .into_iter()
            .map(|p| p.policy)
            .collect::<Vec<_>>(),
        vec!["token-request-limit".to_string()],
        "one shared state, no account suffix"
    );
    // Sends that do carry accounts, on a route whose policy is
    // Ip-only: once each account's answer has named the policy there
    // is one state for both, as for a mixed policy below. (Before an
    // account's first answer its key is unknown and unpaced, which is
    // why the token request goes on the bare key.)
    let mut l = Limiter::new();
    for account in ["Alice#1234", "Bob#0001"] {
        run(
            &mut l,
            &endpoint_key("ip-route", Some(account)),
            TOKEN,
            &[1.0],
            now,
        );
    }
    assert_eq!(
        l.statuses(now).len(),
        1,
        "an Ip-only policy is not split by the key's account"
    );
}

/// A policy that mixes scopes is shared (conservative), and a send with
/// no account is always on the bare key.
#[test]
fn mixed_scope_and_accountless_sends_use_the_shared_state() {
    const MIXED: &[(&str, &str)] = &[
        ("x-rate-limit-policy", "mixed-policy"),
        ("x-rate-limit-rules", "Account,Ip"),
        ("x-rate-limit-account", "2:10:60"),
        ("x-rate-limit-account-state", "2:10:0"),
        ("x-rate-limit-ip", "50:10:60"),
        ("x-rate-limit-ip-state", "2:10:0"),
    ];
    let now = far_future();
    let mut l = Limiter::new();
    run(
        &mut l,
        &endpoint_key("mixed", Some("Alice#1234")),
        MIXED,
        &[1.0, 0.5],
        now,
    );
    run(
        &mut l,
        &endpoint_key("mixed", Some("Bob#0001")),
        MIXED,
        &[0.2],
        now,
    );
    assert_eq!(
        l.statuses(now).len(),
        1,
        "one shared state for a mixed-scope policy"
    );
    let mut l = Limiter::new();
    run(
        &mut l,
        "character-list",
        &char_list_state("2:10:0,2:300:0"),
        &[1.0],
        now,
    );
    assert_eq!(l.statuses(now)[0].policy, "character-list-request-limit");
    assert_eq!(
        split_endpoint_key("stash@Alice#1234"),
        ("stash", Some("Alice#1234"))
    );
    assert_eq!(split_endpoint_key("oauth-token"), ("oauth-token", None));
}
#[test]
fn a_declared_policyless_route_accepts_a_headerless_2xx_and_nothing_else_does() {
    let now = far_future();
    let mut l = Limiter::new();
    l.declare_policyless("profile");
    let none: &[(&str, &str)] = &[];
    let profile = endpoint_key("profile", Some("Alice#1234"));
    // Declared route, no headers at all: Policyless, unpaced, Ok.
    l.observe(&profile, parse(none), serde_json::json!({}), true, now)
        .expect("declared policyless");
    assert_eq!(l.endpoint_state(&profile), EndpointState::Policyless);
    assert_eq!(l.wait_for(&profile, now), Duration::ZERO);
    assert_eq!(l.policyless_endpoints(), std::slice::from_ref(&profile));
    // The same answer on an undeclared route is still a protocol failure.
    let err = l
        .observe(
            "character-list",
            parse(none),
            serde_json::json!({}),
            true,
            now,
        )
        .unwrap_err();
    assert!(
        err.to_string().contains("missing x-rate-limit-policy"),
        "{err}"
    );
    // A partial header set on the declared route is not "no headers".
    let partial: &[(&str, &str)] = &[("x-rate-limit-rules", "Account")];
    let raw = serde_json::json!({ "x-rate-limit-rules": "Account" });
    assert!(l.observe(&profile, parse(partial), raw, true, now).is_err());
    // Headers appearing on the declared route are learned strictly.
    l.observe(
        &profile,
        parse(&char_list_state("1:10:0,1:300:0")),
        serde_json::Value::Null,
        true,
        now,
    )
    .expect("a real policy is learned");
    assert!(matches!(
        l.endpoint_state(&profile),
        EndpointState::Policy(_)
    ));
    assert!(
        l.policyless_endpoints().is_empty(),
        "a learned policy leaves the policyless list"
    );
}

/// The choke point's status read of the policyless routes is the
/// limiter's, unchanged (no other row reads it through the choke point).
#[test]
fn the_choke_point_reports_policyless_routes() {
    let choke = parked_choke();
    {
        let mut limiter = choke.limiter.lock().unwrap();
        limiter.declare_policyless("profile");
        let none: &[(&str, &str)] = &[];
        limiter
            .observe(
                "profile",
                parse(none),
                serde_json::json!({}),
                true,
                Instant::now(),
            )
            .expect("declared policyless");
    }
    assert_eq!(choke.policyless_endpoints(), ["profile".to_string()]);
}

/// The ETA frees a full window at its report's time plus its period and
/// the margin (C219), as admission does, the instant itself included: a
/// report of 4 of 4 in a 100 s window, 100.1 s ago, lets four go now,
/// each the spacing after the one before (C222), and holds the fifth a
/// period and the margin behind them; the same report 50 ms later holds
/// all five 50 ms longer.
#[test]
fn the_eta_frees_a_full_window_at_its_report_time_plus_period_and_margin() {
    let now = far_future();
    let headers = [
        ("x-rate-limit-policy", "p"),
        ("x-rate-limit-rules", "Account"),
        ("x-rate-limit-account", "4:100:60"),
        ("x-rate-limit-account-state", "4:100:0"),
    ];
    for (ago, expect) in [
        (100.1, [0.0, 0.2, 0.4, 0.6, 100.7]),
        (100.05, [0.05, 0.25, 0.45, 0.65, 100.75]),
    ] {
        let mut l = Limiter::new();
        l.observe(
            "/ep",
            Ok(parse(&headers).unwrap()),
            serde_json::Value::Null,
            false,
            now - Duration::from_secs_f64(ago),
        )
        .unwrap();
        let etas = l.etas_for("/ep", 5, now);
        for (k, (eta, expect)) in etas.iter().zip(expect).enumerate() {
            assert_wait(&format!("{ago} s ago, position {k}"), *eta, expect);
        }
    }
}

/// A bearer nobody hears a 401 for.
struct Unheard;

impl Bearer for Unheard {
    fn rejected(&self, _token: &crate::auth::Secret) {}
}

/// `token` as a send carries it ([`ChokePoint::get_bearer`]), its 401
/// heard by nobody.
fn bearing(token: &str) -> (Arc<dyn Bearer>, crate::auth::Secret) {
    (Arc::new(Unheard), token.into())
}

/// `send`'s answer at its first poll, polled once with a waker that does
/// nothing: `None` if it pends there.
fn at_first_poll<T>(send: impl std::future::Future<Output = T>) -> Option<T> {
    let send = std::pin::pin!(send);
    match send.poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(answer) => Some(answer),
        std::task::Poll::Pending => None,
    }
}

/// C128: a bearer goes only to the provider's API origin. A send carrying
/// one to another port, another host name or another scheme is refused
/// before its start, on a route not yet opened before its opening HEAD
/// as much as before a GET (C223), the token is never read, and no connection
/// reaches the foreign server or the API's own listener (the other host
/// name and the other scheme point at it). The refusal is the send's
/// answer at its first poll: a send that pends there has waited on
/// something, its lane, the spacing or the wire. The same bearer to the API origin
/// still goes out, carrying the token.
///
/// A real-wiring test of the production transport, which stays TCP for
/// good (C161).
#[tokio::test]
async fn c128_a_bearer_goes_only_to_the_api_origin_and_nothing_reaches_either_server() {
    within_hang(async {
        let api = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let foreign = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api_port = api.local_addr().unwrap().port();
        let foreign_port = foreign.local_addr().unwrap().port();
        let choke = production_choke(
            Arc::new(ParkingClock::new()),
            Arc::new(Rails::disabled()),
            &Provider::mock(&format!("http://127.0.0.1:{api_port}")),
        );
        let bearer = || bearing("c128-token");
        let off_origin = [
            format!("http://127.0.0.1:{foreign_port}/profile"),
            format!("http://localhost:{api_port}/profile"),
            format!("https://127.0.0.1:{api_port}/profile"),
        ];
        for url in &off_origin {
            let get = at_first_poll(choke.get_bearer("c128", url, bearer(), choke.now(), ALWAYS))
                .unwrap_or_else(|| {
                    panic!("a bearer GET to {url} was not refused at its first poll")
                });
            assert!(
                matches!(&get, Err(SendError::OffOrigin(_))),
                "a bearer GET to {url}: {:?}",
                get.as_ref().err()
            );
            // The refusal names the origin it refused.
            let refused = url::Url::parse(url).unwrap().origin().ascii_serialization();
            let words = get
                .as_ref()
                .err()
                .map(ToString::to_string)
                .unwrap_or_default();
            assert!(words.contains(&refused), "{words:?} names no {refused}");
        }
        assert!(
            choke.lanes().head_due("c128"),
            "a refused send is no HEAD handed off: it opens nothing"
        );
        for (name, listener) in [("the foreign server", &foreign), ("the API's", &api)] {
            assert!(
                tokio::time::timeout(Duration::from_millis(200), listener.accept())
                    .await
                    .is_err(),
                "a refused send reached {name} listener"
            );
        }
        assert!(
            choke.recent_sends().is_empty(),
            "a refused send was recorded"
        );

        // The control: the API origin admits the same bearer.
        let server = tokio::spawn(async move {
            let (mut stream, _) = api.accept().await.unwrap();
            let mut request = [0; 4096];
            let n = stream.read(&mut request).await.unwrap();
            let request = String::from_utf8_lossy(&request[..n]).to_ascii_lowercase();
            stream
                .write_all(
                    raw_response("200 OK", &full_rate_headers("c128-policy", None), 2, "{}")
                        .as_bytes(),
                )
                .await
                .unwrap();
            request
        });
        choke.opened("c128-control");
        let landed = choke
            .get_bearer(
                "c128-control",
                &format!("http://127.0.0.1:{api_port}/profile"),
                bearer(),
                choke.now(),
                ALWAYS,
            )
            .await
            .expect("a bearer GET to the API origin goes out");
        assert_eq!(landed.status.as_u16(), 200);
        let request = server.await.unwrap();
        assert!(
            request.contains("authorization: bearer c128-token"),
            "the API origin's send carried no bearer: {request}"
        );
    })
    .await;
}

/// A request's URL and the `Cookie` it carried, as [`Issuing`] keeps it.
type UrlAndCookie = (String, Option<String>);

/// A transport that keeps each request's URL and the `Cookie` it carried,
/// and answers each a 200 under a policy of its own (so no send waits on
/// another's window), setting the cookies its script names in turn.
#[derive(Clone, Default)]
struct Issuing {
    seen: Arc<Mutex<Vec<UrlAndCookie>>>,
    sets: Arc<Mutex<VecDeque<&'static [&'static str]>>>,
}

impl Transport for Issuing {
    fn send(&self, request: Prepared) -> Pending<'_, Result<Answer, String>> {
        let mut seen = self.seen.lock().unwrap();
        let cookie = request
            .headers
            .get(http::header::COOKIE)
            .map(|value| value.to_str().unwrap().to_string());
        seen.push((request.url, cookie));
        let mut headers = header_map(&full_rate_headers(&format!("c205-{}", seen.len()), None));
        for set in self.sets.lock().unwrap().pop_front().unwrap_or_default() {
            headers.append(
                http::header::SET_COOKIE,
                http::HeaderValue::from_static(set),
            );
        }
        Box::pin(async {
            Ok(Answer {
                status: http::StatusCode::OK,
                headers,
                body: Box::pin(async { Ok("{}".to_string()) }),
            })
        })
    }
}

/// C205: the session GGG issued goes to the provider's API origin and its
/// token endpoint alone, on every send method, and only an answer from
/// one of those two replaces it. GGG's shape, the token endpoint on
/// another host than the API: a code exchange carries none and is issued
/// one; a GET, a route's opening HEAD (C223) and its GET, and a bearer
/// GET to the API carry it; a GET to the
/// token's host off its endpoint carries none, and the session its answer
/// sets is not heard; a later answer's session replaces the first, and
/// the refresh carries that one.
#[tokio::test]
async fn c205_the_session_goes_to_the_api_and_the_token_endpoint_alone() {
    const API: &str = "http://api.c205.test";
    const TOKEN: &str = "http://www.c205.test/oauth/token";
    let issuing = Issuing::default();
    let choke = ChokePoint::with_transport(
        Arc::new(ParkingClock::new()),
        Arc::new(Rails::disabled()),
        &Provider {
            api_base: API.into(),
            token_url: TOKEN.into(),
            ..Provider::mock(API)
        },
        Box::new(issuing.clone()),
    );
    issuing.sets.lock().unwrap().extend([
        &[
            "__cf_bm=c; path=/",
            "POESESSID=first; path=/; domain=.c205.test",
        ][..],
        &[],
        &["POESESSID=foreign; path=/"],
        &["POESESSID=second; path=/"],
        &[],
        &[],
        &[],
    ]);
    let bearer = || bearing("c128-token");
    let profile = format!("{API}/profile");
    let forum = "http://www.c205.test/forum";
    let now = choke.now();
    for route in ["c205-get", "c205-forum", "c205-bearer"] {
        choke.opened(route);
    }
    choke
        .post_form(
            TOKEN_ROUTE,
            TOKEN,
            &[("grant_type", "authorization_code")],
            now,
            ALWAYS,
        )
        .await
        .unwrap();
    spaced(&choke);
    choke.get("c205-get", &profile, now, ALWAYS).await.unwrap();
    spaced(&choke);
    choke.get("c205-forum", forum, now, ALWAYS).await.unwrap();
    spaced(&choke);
    driven(
        &choke,
        choke.get_bearer("c205-opening", &profile, bearer(), now, ALWAYS),
    )
    .await
    .unwrap();
    spaced(&choke);
    choke
        .get_bearer("c205-bearer", &profile, bearer(), now, ALWAYS)
        .await
        .unwrap();
    spaced(&choke);
    choke
        .post_form(
            TOKEN_ROUTE,
            TOKEN,
            &[("grant_type", "refresh_token")],
            now,
            ALWAYS,
        )
        .await
        .unwrap();
    let cookie = |value: &str| Some(format!("POESESSID={value}"));
    assert_eq!(
        *issuing.seen.lock().unwrap(),
        [
            (TOKEN.to_string(), None),
            (profile.clone(), cookie("first")),
            (forum.to_string(), None),
            (profile.clone(), cookie("first")),
            (profile.clone(), cookie("second")),
            (profile.clone(), cookie("second")),
            (TOKEN.to_string(), cookie("second")),
        ]
    );
}

// ---- generated header sets ------------------------------------------------
//
// The tables above are the cases someone thought of; this property is the
// ones nobody did. A header set is drawn either from a table row with one
// value replaced, or whole, its fields from the values where the grammar
// and the arithmetic branch: zero, the caps and one past them, the edges
// of `u32` and `u64`, a sign, a padded or empty field, a wrong field count.
// What no set may do (upstream input, a GGG response; `REVIEW-CHECKLIST.md`,
// "A parsed value that overflows"): panic in the parse, be accepted outside
// the caps the parse claims, or panic in the limiter that observes it and
// is read after it.

mod generated_headers {
    use super::*;
    use crate::generated::config;
    use proptest::prelude::*;

    type HeaderSet = Vec<(String, String)>;

    /// The values where the grammar and the arithmetic branch.
    const EDGE_FIELDS: &[&str] = &[
        "0",
        "1",
        "10",
        "300",
        "900",
        "901",
        "86400",
        "86401",
        "4294967295",
        "4294967296",
        "18446744073709551615",
        "18446744073709551616",
        "99999999999999999999",
        "-1",
        "+1",
        "",
        " 7 ",
        "007",
        "1.5",
        "x",
    ];

    fn field() -> impl Strategy<Value = String> {
        prop_oneof![
            3 => (0u64..=700).prop_map(|n| n.to_string()),
            3 => prop::sample::select(EDGE_FIELDS).prop_map(str::to_string),
            1 => any::<u64>().prop_map(|n| n.to_string()),
            1 => "[ 0-9a-z+.:-]{0,6}",
        ]
    }

    fn triplet() -> impl Strategy<Value = String> {
        prop_oneof![
            6 => prop::collection::vec(field(), 3),
            1 => prop::collection::vec(field(), 2..=4),
        ]
        .prop_map(|fields| fields.join(":"))
    }

    fn windows() -> impl Strategy<Value = String> {
        (
            prop::collection::vec(triplet(), 1..=3),
            prop::bool::weighted(0.1),
        )
            .prop_map(|(triplets, trailing)| {
                let mut value = triplets.join(",");
                if trailing {
                    value.push(',');
                }
                value
            })
    }

    /// A header set drawn whole: a policy name, one to three rules (mixed
    /// case, padded, empty or repeated), each with a limit and a state
    /// header present nine times in ten, and a `Retry-After` half the time.
    fn whole_set() -> impl Strategy<Value = HeaderSet> {
        let names = prop::sample::select(&["Account", "Ip", "Client", "account", " Ip", ""][..]);
        (
            prop::sample::select(&["character-list-request-limit", "p", "  ", ""][..]),
            prop::collection::vec(names, 1..=3),
            prop::option::of(field()),
        )
            .prop_flat_map(|(policy, rules, retry)| {
                let windows = prop::collection::vec(
                    (
                        prop::option::weighted(0.9, windows()),
                        prop::option::weighted(0.9, windows()),
                    ),
                    rules.len(),
                );
                (Just(policy), Just(rules), Just(retry), windows)
            })
            .prop_map(|(policy, rules, retry, windows)| {
                let mut set = vec![
                    ("x-rate-limit-policy".to_string(), policy.to_string()),
                    ("x-rate-limit-rules".to_string(), rules.join(",")),
                ];
                for (rule, (limit, state)) in rules.iter().zip(windows) {
                    let key = rule.trim().to_ascii_lowercase();
                    if let Some(limit) = limit {
                        set.push((format!("x-rate-limit-{key}"), limit));
                    }
                    if let Some(state) = state {
                        set.push((format!("x-rate-limit-{key}-state"), state));
                    }
                }
                if let Some(retry) = retry {
                    set.push(("retry-after".to_string(), retry));
                }
                set
            })
    }

    /// Every header set the tables above hold: the N5 contract, the
    /// observed one- and three-window shapes, D8's refusals and the pacing
    /// rows.
    fn table_sets() -> Vec<HeaderSet> {
        let own = |set: &[(&str, &str)]| -> HeaderSet {
            set.iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect()
        };
        let mut sets = vec![
            own(&with_state(CHAR_LIST, "1:10:0,1:300:0")),
            own(TOKEN_SHAPE),
            own(TRADE_SHAPE),
        ];
        sets.extend(D8_REJECTED.iter().map(|(_, set)| own(set)));
        sets.extend(pacing_rows().iter().map(|row| own(row.headers)));
        sets
    }

    /// How a table row is changed: one field of one triplet replaced, so
    /// the rest of the set stays valid and the field alone decides, in the
    /// limit header and, when `paired`, at the same place in its state
    /// header (a period must match across the two to be accepted); or a
    /// whole value replaced by a field or a window list.
    #[derive(Debug, Clone)]
    enum Mutation {
        Field {
            at: prop::sample::Index,
            within: prop::sample::Index,
            value: String,
            paired: bool,
        },
        Value(prop::sample::Index, String),
    }

    fn mutation() -> impl Strategy<Value = Mutation> {
        prop_oneof![
            3 => (
                any::<prop::sample::Index>(),
                any::<prop::sample::Index>(),
                field(),
                any::<bool>(),
            )
                .prop_map(|(at, within, value, paired)| Mutation::Field {
                    at,
                    within,
                    value,
                    paired,
                }),
            1 => (any::<prop::sample::Index>(), prop_oneof![field(), windows()])
                .prop_map(|(at, value)| Mutation::Value(at, value)),
        ]
    }

    /// `raw` with its field at `within` replaced by `value`, counting the
    /// fields across both separators: ':' within a triplet, ',' between.
    fn replace_field(raw: &str, within: prop::sample::Index, value: &str) -> String {
        let fields: Vec<&str> = raw.split([':', ',']).collect();
        let mut separators = raw.chars().filter(|c| *c == ':' || *c == ',');
        let target = within.index(fields.len());
        let mut out = String::new();
        for (index, field) in fields.into_iter().enumerate() {
            out.push_str(if index == target { value } else { field });
            if let Some(separator) = separators.next() {
                out.push(separator);
            }
        }
        out
    }

    /// A table row with one mutation, and a drawn `Retry-After` one time
    /// in five.
    fn mutated_row() -> impl Strategy<Value = HeaderSet> {
        (
            prop::sample::select(table_sets()),
            prop::option::weighted(0.9, mutation()),
            prop::option::weighted(0.2, field()),
        )
            .prop_map(|(mut set, mutation, retry)| {
                match mutation {
                    _ if set.is_empty() => {}
                    None => {}
                    Some(Mutation::Value(at, value)) => {
                        let at = at.index(set.len());
                        set[at].1 = value;
                    }
                    Some(Mutation::Field {
                        at,
                        within,
                        value,
                        paired,
                    }) => {
                        let at = at.index(set.len());
                        let name = set[at].0.clone();
                        set[at].1 = replace_field(&set[at].1, within, &value);
                        let partner = match name.strip_suffix("-state") {
                            Some(limit) => limit.to_string(),
                            None => format!("{name}-state"),
                        };
                        if paired
                            && let Some(other) = set.iter_mut().find(|(key, _)| *key == partner)
                        {
                            other.1 = replace_field(&other.1, within, &value);
                        }
                    }
                }
                if let Some(retry) = retry {
                    set.push(("retry-after".to_string(), retry));
                }
                set
            })
    }

    fn header_set() -> impl Strategy<Value = HeaderSet> {
        prop_oneof![mutated_row(), whole_set()]
    }

    fn get(set: &HeaderSet) -> impl Fn(&str) -> Option<String> + '_ {
        |name| {
            set.iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        }
    }

    /// The set as the choke point's snapshot keeps it.
    fn raw(set: &HeaderSet) -> serde_json::Value {
        serde_json::Value::Object(
            set.iter()
                .filter(|(name, _)| name.starts_with("x-rate-limit") || name == "retry-after")
                .map(|(name, value)| (name.clone(), value.clone().into()))
                .collect(),
        )
    }

    /// What `Policy::parse` claims of every policy it accepts.
    fn assert_within_caps(policy: &Policy) {
        assert!(
            !policy.name.trim().is_empty(),
            "an accepted policy has a name"
        );
        assert!(!policy.rules.is_empty(), "an accepted policy has a rule");
        for rule in &policy.rules {
            assert!(!rule.name.is_empty(), "an accepted rule has a name");
            assert!(!rule.limits.is_empty(), "rule {} has no window", rule.name);
            assert_eq!(rule.limits.len(), rule.state.len(), "rule {}", rule.name);
            for (limit, state) in rule.limits.iter().zip(&rule.state) {
                assert!(limit.max_hits > 0, "{limit:?}");
                assert!(
                    (1..=MAX_POLICY_PERIOD_SECS).contains(&limit.period_secs),
                    "{limit:?}"
                );
                assert!(
                    limit.restriction_secs <= MAX_POLICY_RESTRICTION_SECS,
                    "{limit:?}"
                );
                assert_eq!(limit.period_secs, state.period_secs, "{state:?}");
                assert!(
                    state.restricted_secs <= MAX_POLICY_RESTRICTION_SECS,
                    "{state:?}"
                );
            }
        }
    }

    /// Every read the daemon makes of a limiter, at one instant.
    fn read_all(limiter: &Limiter, endpoint: &str, ahead: u32, at: Instant) {
        let _ = limiter.wait_for(endpoint, at);
        let _ = limiter.eta_for(endpoint, ahead, at);
        let _ = limiter.etas_for(endpoint, ahead as usize, at);
        let _ = limiter.statuses(at);
        let _ = limiter.project(endpoint, ahead, at);
        let _ = limiter.endpoint_state(endpoint);
        let _ = limiter.head_due(endpoint);
        let _ = limiter.is_live(at);
    }

    proptest! {
        #![proptest_config(config(2_048, 100_000))]

        /// A header set, then a second as the next response on the route:
        /// each parsed, the first observed as the history before now, the
        /// second landed as a 200 or a 429, a HEAD's 429 on a second
        /// route, and the limiter read at now and at a drawn later instant.
        /// Every argument that changes how the limiter treats an
        /// observation is drawn: each history entry and the landing are
        /// counted or not (a GET or a HEAD, N24). The second route's 429
        /// is a HEAD's, never counted, so it draws none.
        #[test]
        fn a_generated_header_set_parses_within_its_caps_and_the_limiter_survives_it(
            first in header_set(),
            second in header_set(),
            history in prop::collection::vec((0u64..=4_000, any::<bool>()), 0..=8),
            counted in any::<bool>(),
            status in prop::sample::select(&[200u16, 429][..]),
            ahead in 0u32..=48,
            later in 0u64..=3 * MAX_POLICY_PERIOD_SECS,
        ) {
            let now = far_future();
            let mut limiter = Limiter::new();
            let first_policy = Policy::parse(get(&first));
            let second_policy = Policy::parse(get(&second));
            for policy in [&first_policy, &second_policy].into_iter().flatten() {
                assert_within_caps(policy);
            }
            let mut history = history;
            history.sort_unstable_by_key(|&(ago, _)| std::cmp::Reverse(ago));
            for (ago, counted) in history {
                let _ = limiter.observe(
                    "/ep",
                    first_policy.clone(),
                    raw(&first),
                    counted,
                    now - Duration::from_secs(ago),
                );
            }
            let retry_after = parse_retry_after(get(&second));
            let _ = retry_after.carried_secs();
            let _ = limiter.landed(
                "/ep",
                second_policy.clone(),
                raw(&second),
                counted,
                status,
                now,
            );
            let _ = limiter.landed("/probe", second_policy, raw(&second), false, 429, now);
            for endpoint in ["/ep", "/probe"] {
                read_all(&limiter, endpoint, ahead, now);
                read_all(&limiter, endpoint, ahead, now + Duration::from_secs(later));
            }
        }
    }
}
