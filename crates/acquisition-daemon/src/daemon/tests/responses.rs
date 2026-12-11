//! The classification of an API response and the bound on a 429's re-queue.
//! The classification's component table (C158): the three judgements no
//! other test held at the boundary have wire twins in `dispatch.rs`'s
//! wire table, the rows `a_200_cut_short_is_a_transport_failure_not_bad_json`,
//! `a_500_cut_short_keeps_its_status_and_names_the_body_read_failure` and
//! `a_200_whose_body_is_not_json_is_bad_json`.
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use crate::daemon::dispatch::may_requeue_429;
use crate::daemon::kinds::{classify_api_body, token_failure};
use crate::daemon::*;
use crate::rails::Verdict;

fn rate() -> Value {
    serde_json::json!({ "retry-after": "1" })
}

/// The choke point's verdict on a 429 that carried GGG's policy header,
/// as GGG's own 429s do (N25, N33).
fn ggg_429() -> Option<Verdict> {
    Some(Verdict::of(
        429,
        &serde_json::json!({ "x-rate-limit-policy": "character-list-request-limit" }),
        Some("slow down"),
    ))
}

#[test]
fn bounded_429_requeue_keeps_the_existing_two_retry_contract() {
    assert!(may_requeue_429(0, false));
    assert!(may_requeue_429(1, false));
    assert!(!may_requeue_429(2, false));
    assert!(!may_requeue_429(0, true));
}

/// The re-queue is GGG's 429's alone: one with an acceptable
/// `Retry-After` and GGG's policy header. The same 429 without that
/// header is Cloudflare's (C129, N48): terminal, never re-queued.
#[test]
fn acceptable_429_is_the_only_body_outcome_that_requeues() {
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::TOO_MANY_REQUESTS,
        &RetryAfter::Acceptable { seconds: 1 },
        "/character",
        rate(),
        Ok("slow down".into()),
        ggg_429(),
        &[],
    )
    .unwrap_err();
    assert!(matches!(error, ApiError::RateLimited(_)));

    let headerless = Verdict::of(429, &serde_json::json!({ "retry-after": "30" }), Some("{}"));
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::TOO_MANY_REQUESTS,
        &RetryAfter::Acceptable { seconds: 30 },
        "/character",
        rate(),
        Ok("{}".into()),
        Some(headerless),
        &[],
    )
    .unwrap_err();
    let ApiError::Other(FailureKind::Blocked, message) = error else {
        panic!("a 429 without GGG's policy header entered the retryable arm: {error:?}")
    };
    assert!(
        message.contains("Cloudflare answered in GGG's place"),
        "{message}"
    );
    assert!(message.contains("NOT retrying"), "{message}");
    // C216: an answer that changed no closure, one already standing over
    // every route, still says what holds and that each wait is at most an
    // hour, then its trial.
    assert!(
        message.contains(
            "every route is closed: each wait is at most an hour, then one send goes as its trial"
        ),
        "{message}"
    );

    let terminal = [
        RetryAfter::Missing,
        RetryAfter::Malformed { raw: "soon".into() },
        RetryAfter::Negative { raw: "-1".into() },
        RetryAfter::OverCap { raw: "901".into() },
    ];
    for retry_after in terminal {
        let error = classify_api_body(
            "GET",
            reqwest::StatusCode::TOO_MANY_REQUESTS,
            &retry_after,
            "/character",
            rate(),
            Ok("slow down".into()),
            ggg_429(),
            &[],
        )
        .unwrap_err();
        let ApiError::Other(FailureKind::RateLimited, message) = error else {
            panic!("{retry_after} entered the retryable arm: {error:?}")
        };
        assert!(message.contains("terminal rate limit"));
        assert!(message.contains("NOT retrying"));
    }
}

/// C129, C190: Cloudflare's 5xx is no block. It fails its job as GGG not
/// answering, quoting none of Cloudflare's page, and says the closure its
/// answer made, the fifth failed answer of its lane's run; a block says
/// the closure its own answer made over every route.
#[test]
fn a_cloudflare_5xx_fails_as_upstream_and_says_the_closure_it_made() {
    let page = "<html><title>Cloudflare</title>cf-error-details</html>";
    let closed = ["the stash lane is closed for 60s".to_string()];
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::BAD_GATEWAY,
        &RetryAfter::Missing,
        "/stash/Standard",
        Value::Null,
        Ok(page.into()),
        Some(Verdict::of(502, &Value::Null, Some(page))),
        &closed,
    )
    .unwrap_err();
    let ApiError::Other(FailureKind::Upstream, message) = error else {
        panic!("Cloudflare's 5xx failed by the wrong kind: {error:?}")
    };
    assert!(
        message.contains("Cloudflare could not reach GGG"),
        "{message}"
    );
    assert!(message.contains("502"), "{message}");
    assert!(message.contains(&closed[0]), "{message}");
    assert!(!message.contains("cf-error-details"), "{message}");

    let block = Verdict::of(429, &serde_json::json!({ "retry-after": "30" }), Some("{}"));
    let made = ["every route is closed for 90s".to_string()];
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::TOO_MANY_REQUESTS,
        &RetryAfter::Acceptable { seconds: 30 },
        "/character",
        Value::Null,
        Ok("{}".into()),
        Some(block),
        &made,
    )
    .unwrap_err();
    let ApiError::Other(FailureKind::Blocked, message) = error else {
        panic!("{error:?}")
    };
    assert!(message.contains(&made[0]), "{message}");
}

#[test]
fn body_read_transport_failure_is_not_recast_as_bad_json() {
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::OK,
        &RetryAfter::Missing,
        "/character",
        Value::Null,
        Err("connection closed before message completed".into()),
        None,
        &[],
    )
    .unwrap_err();
    let ApiError::Other(FailureKind::Upstream, message) = error else {
        panic!("body transport failure used the wrong error kind: {error:?}")
    };
    assert!(message.contains("body read transport failure"));
    assert!(message.contains("connection closed before message completed"));
    assert!(!message.contains("bad JSON"));
}

/// A 500's status comes first whatever cut its body: a reset, or the
/// send's deadline (C161) in its words.
#[test]
fn http_status_keeps_precedence_over_error_body_transport_failure() {
    for cause in ["body reset".to_string(), crate::ratelimit::body_expired()] {
        let error = classify_api_body(
            "GET",
            reqwest::StatusCode::INTERNAL_SERVER_ERROR,
            &RetryAfter::Missing,
            "/character",
            Value::Null,
            Err(cause.clone()),
            Some(Verdict::of(500, &Value::Null, None)),
            &[],
        )
        .unwrap_err();
        let ApiError::Other(FailureKind::Upstream, message) = error else {
            panic!("HTTP failure used the wrong error kind: {error:?}")
        };
        assert!(
            message.starts_with("GET /character returned 500 Internal Server Error"),
            "{message}"
        );
        assert!(
            message.contains(&format!("body read transport failure: {cause}")),
            "{message}"
        );
    }
}

#[test]
fn malformed_success_body_remains_a_json_failure() {
    let error = classify_api_body(
        "GET",
        reqwest::StatusCode::OK,
        &RetryAfter::Missing,
        "/character",
        Value::Null,
        Ok("not json".into()),
        None,
        &[],
    )
    .unwrap_err();
    let ApiError::Other(FailureKind::Upstream, message) = error else {
        panic!("JSON failure used the wrong error kind: {error:?}")
    };
    assert!(message.contains("bad JSON"));
}

/// C165 (a failed job says what kind of failure it is), read from the
/// status, never the words: a 404 is `not_found`, whose way on is the
/// listing's fetch; a 403 and a 503 without Cloudflare's signatures,
/// never retried (invariant 3), `not_retried`, and only the choke
/// point's block verdict `blocked`; any other refusal or fault of GGG's
/// `upstream`.
#[test]
fn c165_a_failed_responses_kind_is_read_from_its_status() {
    for (status, kind) in [
        (reqwest::StatusCode::NOT_FOUND, FailureKind::NotFound),
        (reqwest::StatusCode::FORBIDDEN, FailureKind::NotRetried),
        (
            reqwest::StatusCode::SERVICE_UNAVAILABLE,
            FailureKind::NotRetried,
        ),
        (reqwest::StatusCode::BAD_REQUEST, FailureKind::Upstream),
        (reqwest::StatusCode::UNAUTHORIZED, FailureKind::Upstream),
        (reqwest::StatusCode::BAD_GATEWAY, FailureKind::Upstream),
    ] {
        let error = classify_api_body(
            "GET",
            status,
            &RetryAfter::Missing,
            "/stash/Standard/t9",
            Value::Null,
            Ok(r#"{"error":{"code":1,"message":"Resource not found"}}"#.into()),
            Some(Verdict::of(status.as_u16(), &Value::Null, None)),
            &[],
        )
        .unwrap_err();
        let ApiError::Other(read, message) = &error else {
            panic!("{status}: {error:?}")
        };
        assert_eq!(*read, kind, "{status}: {message}");
    }
}

/// C165's table: a token refusal with no typed cause
/// fails its job by the refusal's own kind — a session that cannot give a
/// token is not logged in, the provider not answering is upstream, and
/// anything else is the daemon's own fault; a typed cause decides first.
#[test]
fn a_token_refusal_fails_its_job_by_its_cause_else_its_kind() {
    for (kind, want) in [
        (ErrorKind::NotLoggedIn, FailureKind::NotLoggedIn),
        (ErrorKind::UnknownAccount, FailureKind::NotLoggedIn),
        (ErrorKind::AmbiguousAccount, FailureKind::NotLoggedIn),
        (ErrorKind::Upstream, FailureKind::Upstream),
        (ErrorKind::Internal, FailureKind::Internal),
    ] {
        assert_eq!(token_failure(&Refusal::new(kind, "x")), want, "{kind:?}");
    }
    let typed = Refusal {
        failure: Some(FailureKind::Upstream),
        ..Refusal::new(ErrorKind::NotLoggedIn, "x")
    };
    assert_eq!(token_failure(&typed), FailureKind::Upstream);
}
