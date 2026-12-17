//! The world GGG was observed in: its policies, rules, windows and
//! routes, each citing the claim that observed it.

use super::{Head, Ms, Route, Rule, Scope, Window, World};
use std::collections::BTreeMap;

/// N12, N62: a short window's measured bucket.
pub const SHORT: Ms = 5_000;
/// N62: the 60 s and 300 s windows' measured bucket, the UTC minute.
pub const MINUTE: Ms = 60_000;
/// Reading 1: an unmeasured window is an exact sliding window.
pub const UNMEASURED: Ms = 1;

/// A rule as the headers name it (N5) with its scope (N8).
pub fn rule(name: &str, scope: Scope, windows: &[Window]) -> Rule {
    Rule {
        name: name.to_string(),
        scope,
        windows: windows.to_vec(),
    }
}

fn account(windows: &[Window]) -> Vec<Rule> {
    vec![rule("Account", Scope::Account, windows)]
}

/// The policies of N23, N33, N39 and N41 and the routes under them.
pub fn observed() -> World {
    let w = Window::new;
    let mut policies = BTreeMap::new();
    let mut add = |name: &str, rules: Vec<Rule>| policies.insert(name.to_string(), rules);
    // N23, N62 (both windows measured).
    add(
        "stash-list-request-limit",
        account(&[w(10, 15, 60, SHORT), w(30, 60, 300, MINUTE)]),
    );
    add(
        "stash-request-limit",
        account(&[w(15, 10, 60, SHORT), w(30, 300, 300, MINUTE)]),
    );
    add(
        "character-request-limit",
        account(&[w(5, 10, 60, SHORT), w(30, 300, 300, MINUTE)]),
    );
    // N23; N62: the 10 s window is shown not to round up, and no more.
    add(
        "character-list-request-limit",
        account(&[w(2, 10, 60, UNMEASURED), w(5, 300, 300, MINUTE)]),
    );
    // N39; N62 measures both windows.
    add(
        "league-request-limit",
        account(&[w(5, 10, 60, SHORT), w(10, 60, 300, MINUTE)]),
    );
    // N41: pc's windows, no bucket measured.
    add(
        "character-list-request-limit-poe2",
        account(&[w(2, 10, 60, UNMEASURED), w(5, 300, 300, UNMEASURED)]),
    );
    add(
        "character-request-limit-poe2",
        account(&[w(5, 10, 60, UNMEASURED), w(30, 300, 300, UNMEASURED)]),
    );
    // N23: the legacy policy, the only one with an Ip rule.
    add(
        "backend-item-request-limit",
        vec![
            rule(
                "Account",
                Scope::Account,
                &[w(30, 60, 60, UNMEASURED), w(100, 1800, 600, UNMEASURED)],
            ),
            rule(
                "Ip",
                Scope::Ip,
                &[w(45, 60, 120, UNMEASURED), w(180, 1800, 600, UNMEASURED)],
            ),
        ],
    );
    // N33: one Ip rule, one triplet, both grants on it.
    add(
        "token-request-limit",
        vec![rule("Ip", Scope::Ip, &[w(60, 30, 30, UNMEASURED)])],
    );

    let mut routes = BTreeMap::new();
    let mut route = |path: &str, policy: Option<&str>, head: Head| {
        routes.insert(
            path.to_string(),
            Route {
                policy: policy.map(str::to_string),
                head,
            },
        )
    };
    // N24, N40, N41: free HEADs answered 204.
    route(
        "/stash/{league}",
        Some("stash-list-request-limit"),
        Head::Free(204),
    );
    route(
        "/stash/{league}/{id}",
        Some("stash-request-limit"),
        Head::Free(204),
    );
    route(
        "/stash/{league}/{id}/{sub}",
        Some("stash-request-limit"),
        Head::Free(204),
    );
    route(
        "/character",
        Some("character-list-request-limit"),
        Head::Free(204),
    );
    route(
        "/character/{name}",
        Some("character-request-limit"),
        Head::Free(204),
    );
    route(
        "/character/poe2",
        Some("character-list-request-limit-poe2"),
        Head::Free(204),
    );
    route(
        "/character/poe2/{name}",
        Some("character-request-limit-poe2"),
        Head::Free(204),
    );
    // N39: the counted HEAD, answered 200.
    route(
        "/account/leagues",
        Some("league-request-limit"),
        Head::Counted(200),
    );
    // N38: no policy; its HEAD is refused.
    route("/profile", None, Head::Refused(403));
    // N33; reading 7 for its unsampled HEAD.
    route(
        "/oauth/token",
        Some("token-request-limit"),
        Head::Counted(200),
    );
    // N24: the legacy HEAD answers 200 and is free.
    route(
        "/character-window/get-stash-items",
        Some("backend-item-request-limit"),
        Head::Free(200),
    );

    World {
        policies,
        routes,
        address: "192.0.2.1".to_string(),
        client: "acquisition".to_string(),
        utc_at_zero: 0,
        // N23's longest window is 1800 s; N24: hits outlive the client.
        memory_ms: 3_600_000,
    }
}
