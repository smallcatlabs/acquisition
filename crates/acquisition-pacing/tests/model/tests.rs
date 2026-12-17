//! The model's own tests: where a claim quotes what GGG sent, the test
//! sends the requests the claim describes and compares the strings.

use super::world::observed;
use super::{Answer, CounterId, Method, Ms, Request, Scope, Server, Window};
use std::collections::HashSet;

/// A UTC minute's start, so a 5 s and a 60 s grid point (N62).
const M: Ms = 60_000_000;

fn send(s: &mut Server, method: Method, route: &str, account: Option<&str>, at: Ms) -> Answer {
    s.request(Request {
        method,
        route,
        account,
        at,
    })
}

fn get(s: &mut Server, route: &str, account: &str, at: Ms) -> Answer {
    send(s, Method::Get, route, Some(account), at)
}

fn head(s: &mut Server, route: &str, account: &str, at: Ms) -> Answer {
    send(s, Method::Head, route, Some(account), at)
}

fn state<'a>(a: &'a Answer, rule: &str) -> &'a str {
    a.header(&format!("X-Rate-Limit-{rule}-State"))
        .expect("a state header")
}

#[test]
fn n40_a_character_head_is_free_and_answers_204_then_a_get_counts_one() {
    let mut s = Server::new(observed());
    let h = head(&mut s, "/character/{name}", "a", M);
    assert_eq!(h.status, 204);
    assert_eq!(
        h.header("X-Rate-Limit-Policy"),
        Some("character-request-limit")
    );
    assert_eq!(h.header("X-Rate-Limit-Rules"), Some("Account"));
    assert_eq!(h.header("X-Rate-Limit-Account"), Some("5:10:60,30:300:300"));
    assert_eq!(state(&h, "Account"), "0:10:0,0:300:0");
    let g = get(&mut s, "/character/{name}", "a", M + 180);
    assert_eq!((g.status, state(&g, "Account")), (200, "1:10:0,1:300:0"));
    assert_eq!(g.header("Retry-After"), None);
}

#[test]
fn n25_n26_the_stash_state_counts_one_per_request_and_saturates_exactly() {
    let mut s = Server::new(observed());
    let route = "/stash/{league}/{id}";
    // N26: 15 sends at 0.2 s fill the 10 s window, never over (N25).
    for i in 1..=15 {
        let a = get(&mut s, route, "a", M + (i - 1) * 200);
        assert_eq!(state(&a, "Account"), format!("{i}:10:0,{i}:300:0"));
    }
    assert!(s.would_refuse(route, Some("a"), M + 3_000));
    // N62: the first bucket's hits are gone 10 s after its start.
    assert!(s.would_refuse(route, Some("a"), M + 9_999));
    assert!(!s.would_refuse(route, Some("a"), M + 10_000));
    // N26: after 10 + 5 + 1 s, 15 more fill the 300 s window; the last
    // reads `15:10:0,30:300:0`, the string N35 and N60 recorded.
    for i in 1..=15 {
        let a = get(&mut s, route, "a", M + 16_000 + (i - 1) * 200);
        assert_eq!(state(&a, "Account"), format!("{i}:10:0,{}:300:0", 15 + i));
    }
    assert!(s.would_refuse(route, Some("a"), M + 60_000));
    // N25, N62: a clean reset when the minute's hits leave the window.
    assert!(s.would_refuse(route, Some("a"), M + 299_999));
    let a = get(&mut s, route, "a", M + 300_000);
    assert_eq!((a.status, state(&a, "Account")), (200, "1:10:0,1:300:0"));
}

#[test]
fn n39_the_league_head_is_counted_and_answers_200() {
    let mut s = Server::new(observed());
    let h = head(&mut s, "/account/leagues", "a", M + 1_000);
    assert_eq!(h.status, 200);
    assert_eq!(
        h.header("X-Rate-Limit-Policy"),
        Some("league-request-limit")
    );
    assert_eq!(h.header("X-Rate-Limit-Account"), Some("5:10:60,10:60:300"));
    assert_eq!(state(&h, "Account"), "1:10:0,1:60:0");
    let g = get(&mut s, "/account/leagues", "a", M + 1_048);
    assert_eq!((g.status, state(&g, "Account")), (200, "2:10:0,2:60:0"));
}

#[test]
fn n37_two_accounts_on_one_address_do_not_share_account_counters() {
    let mut s = Server::new(observed());
    let r = "/character";
    assert_eq!(
        state(&get(&mut s, r, "a", M + 1_000), "Account"),
        "1:10:0,1:300:0"
    );
    let h = head(&mut s, r, "b", M + 5_100);
    assert_eq!((h.status, state(&h, "Account")), (204, "0:10:0,0:300:0"));
    assert_eq!(
        state(&get(&mut s, r, "b", M + 5_300), "Account"),
        "1:10:0,1:300:0"
    );
    assert_eq!(
        state(&get(&mut s, r, "a", M + 30_000), "Account"),
        "1:10:0,2:300:0"
    );
    assert_eq!(
        state(&get(&mut s, r, "b", M + 30_028), "Account"),
        "1:10:0,2:300:0"
    );
}

#[test]
fn n33_the_token_endpoint_counts_both_grants_on_one_ip_rule() {
    let mut s = Server::new(observed());
    let a = send(&mut s, Method::Post, "/oauth/token", None, M);
    assert_eq!(a.status, 200);
    assert_eq!(a.header("X-Rate-Limit-Policy"), Some("token-request-limit"));
    assert_eq!(a.header("X-Rate-Limit-Rules"), Some("Ip"));
    assert_eq!(a.header("X-Rate-Limit-Ip"), Some("60:30:30"));
    assert_eq!(state(&a, "Ip"), "1:30:0");
    let b = send(&mut s, Method::Post, "/oauth/token", None, M + 700);
    assert_eq!(state(&b, "Ip"), "2:30:0");
}

#[test]
fn n41_poe2_routes_carry_their_own_policies_and_free_heads() {
    let mut s = Server::new(observed());
    let h = head(&mut s, "/character/poe2", "a", M);
    assert_eq!((h.status, state(&h, "Account")), (204, "0:10:0,0:300:0"));
    assert_eq!(
        h.header("X-Rate-Limit-Policy"),
        Some("character-list-request-limit-poe2")
    );
    assert_eq!(h.header("X-Rate-Limit-Account"), Some("2:10:60,5:300:300"));
    let g = get(&mut s, "/character/poe2", "a", M + 100);
    assert_eq!((g.status, state(&g, "Account")), (200, "1:10:0,1:300:0"));
    // N6: pc's list is a different name, so a different counter.
    assert_eq!(
        state(&get(&mut s, "/character", "a", M + 200), "Account"),
        "1:10:0,1:300:0"
    );
    let h = head(&mut s, "/character/poe2/{name}", "a", M + 300);
    assert_eq!((h.status, state(&h, "Account")), (204, "0:10:0,0:300:0"));
    for i in 1..=5 {
        let g = get(&mut s, "/character/poe2/{name}", "a", M + 400 + i * 200);
        assert_eq!(state(&g, "Account"), format!("{i}:10:0,{i}:300:0"));
    }
}

#[test]
fn n38_profile_answers_200_without_headers_and_refuses_its_head() {
    let mut s = Server::new(observed());
    let g = get(&mut s, "/profile", "a", M);
    assert_eq!((g.status, g.headers.len()), (200, 0));
    let h = head(&mut s, "/profile", "a", M + 100);
    assert_eq!((h.status, h.headers.len()), (403, 0));
    assert!(!s.would_refuse("/profile", Some("a"), M + 100));
    assert!(s.counters("/profile", Some("a")).is_empty());
}

#[test]
fn n62_the_timed_run_drops_a_hit_at_its_bucket_start_plus_one_period() {
    // The window, its first hit, the request that no longer counts it
    // (13.4 s, 8.4 s, 22 s and 257 s later), and that request's state.
    let rows = [
        ("/stash/{league}", 2_000, 15_400, "1:15:0,2:60:0"),
        ("/stash/{league}/{id}", 2_000, 10_400, "1:10:0,2:300:0"),
        ("/account/leagues", 38_400, 60_400, "1:10:0,1:60:0"),
        ("/character/{name}", 43_400, 300_400, "1:10:0,1:300:0"),
    ];
    for (route, first, second, want) in rows {
        let mut s = Server::new(observed());
        get(&mut s, route, "a", M + first);
        assert_eq!(
            state(&get(&mut s, route, "a", M + second), "Account"),
            want,
            "{route}"
        );
    }
    // The third request, 3.3 s past its bucket's start, counts the second.
    let mut s = Server::new(observed());
    get(&mut s, "/stash/{league}", "a", M + 2_000);
    get(&mut s, "/stash/{league}", "a", M + 15_400);
    let third = get(&mut s, "/stash/{league}", "a", M + 18_300);
    assert_eq!(state(&third, "Account"), "2:15:0,3:60:0");
}

#[test]
fn n62_the_grid_is_utc_so_moving_model_zero_moves_the_drop() {
    let mut w = observed();
    w.utc_at_zero = 2_000; // model 0 is 2 s into a UTC bucket
    let mut s = Server::new(w);
    get(&mut s, "/stash/{league}/{id}", "a", M);
    // That bucket started 2 s before M, so the hit is gone at M + 8 s.
    let a = get(&mut s, "/stash/{league}/{id}", "a", M + 8_000);
    assert_eq!(state(&a, "Account"), "1:10:0,2:300:0");
}

#[test]
fn reading_1_an_unmeasured_window_slides() {
    let mut s = Server::new(observed());
    get(&mut s, "/character", "a", M + 2_000);
    // Character-list's 10 s window keeps the hit its whole period.
    assert_eq!(
        state(&get(&mut s, "/character", "a", M + 11_999), "Account"),
        "2:10:0,2:300:0"
    );
    assert_eq!(
        state(&get(&mut s, "/character", "a", M + 12_000), "Account"),
        "2:10:0,3:300:0"
    );
}

#[test]
fn n24_another_clients_residue_is_in_the_counter_and_the_legacy_head_is_free() {
    let mut s = Server::new(observed());
    let route = "/character-window/get-stash-items";
    let ids = s.counters(route, Some("a"));
    assert_eq!(
        ids.iter().map(|c| c.rule.as_str()).collect::<Vec<_>>(),
        ["Account", "Ip"]
    );
    s.foreign_hit(&ids[0], M);
    let h = head(&mut s, route, "a", M + 600_000);
    assert_eq!(h.status, 200);
    assert_eq!(h.header("X-Rate-Limit-Rules"), Some("Account,Ip"));
    assert_eq!(
        h.header("X-Rate-Limit-Account"),
        Some("30:60:60,100:1800:600")
    );
    assert_eq!(h.header("X-Rate-Limit-Ip"), Some("45:60:120,180:1800:600"));
    assert_eq!(state(&h, "Account"), "0:60:0,1:1800:0");
    assert_eq!(state(&h, "Ip"), "0:60:0,0:1800:0");
    let g = get(&mut s, route, "a", M + 600_100);
    assert_eq!(
        (state(&g, "Account"), state(&g, "Ip")),
        ("1:60:0,2:1800:0", "1:60:0,1:1800:0")
    );
}

#[test]
fn n5_n27_a_request_over_the_limit_is_refused_counted_and_restricts() {
    let mut s = Server::new(observed());
    let r = "/character";
    get(&mut s, r, "a", M);
    get(&mut s, r, "a", M + 100);
    let over = get(&mut s, r, "a", M + 200);
    assert_eq!(over.status, 429);
    assert_eq!(
        over.header("X-Rate-Limit-Policy"),
        Some("character-list-request-limit")
    );
    assert_eq!(state(&over, "Account"), "3:10:60,3:300:0");
    assert_eq!(over.header("Retry-After"), Some("60"));
    // Reading 5: a free HEAD is refused while it stands, and not counted.
    let h = head(&mut s, r, "a", M + 30_000);
    assert_eq!((h.status, state(&h, "Account")), (429, "0:10:31,3:300:0"));
    assert_eq!(h.header("Retry-After"), Some("31"));
    // Reading 4: a GET refused while it stands restarts it.
    let g = get(&mut s, r, "a", M + 40_000);
    assert_eq!((g.status, state(&g, "Account")), (429, "1:10:60,4:300:0"));
    assert!(s.would_refuse(r, Some("a"), M + 99_999));
    let ok = get(&mut s, r, "a", M + 100_000);
    assert_eq!((ok.status, state(&ok, "Account")), (200, "1:10:0,5:300:0"));
    // N25: the 300 s window now holds its five; the next is refused.
    let over = get(&mut s, r, "a", M + 115_000);
    assert_eq!(
        (over.status, state(&over, "Account")),
        (429, "1:10:0,6:300:300")
    );
    assert_eq!(over.header("Retry-After"), Some("300"));
}

#[test]
fn n27_a_foreign_hit_over_the_limit_restricts_the_shared_counter() {
    let mut s = Server::new(observed());
    let id = CounterId {
        policy: "character-list-request-limit".into(),
        rule: "Account".into(),
        key: "a".into(),
    };
    for i in 0..3 {
        s.foreign_hit(&id, M + i * 100);
    }
    assert!(s.would_refuse("/character", Some("a"), M + 59_000));
    assert!(!s.would_refuse("/character", Some("b"), M + 59_000));
    assert!(!s.would_refuse("/character", Some("a"), M + 60_200));
}

#[test]
fn n6_n45_two_policies_on_one_account_pace_apart() {
    let mut s = Server::new(observed());
    for i in 0..5 {
        get(&mut s, "/character/{name}", "a", M + i * 200);
    }
    assert!(s.would_refuse("/character/{name}", Some("a"), M + 1_000));
    assert!(!s.would_refuse("/stash/{league}/{id}", Some("a"), M + 1_000));
    // N6: two routes under one policy share its counter.
    get(&mut s, "/stash/{league}/{id}", "a", M + 1_200);
    let sub = get(&mut s, "/stash/{league}/{id}/{sub}", "a", M + 1_400);
    assert_eq!(state(&sub, "Account"), "2:10:0,2:300:0");
}

#[test]
fn n8_n33_n34_counters_are_keyed_by_scope_and_no_token_is_401() {
    let s = Server::new(observed());
    let ip = |key: &str| CounterId {
        policy: "token-request-limit".into(),
        rule: "Ip".into(),
        key: key.into(),
    };
    assert_eq!(s.counters("/oauth/token", None), [ip("192.0.2.1")]);
    assert_eq!(s.counters("/oauth/token", Some("a")), [ip("192.0.2.1")]);
    assert!(s.counters("/character", None).is_empty());
    let mut s = s;
    let a = send(&mut s, Method::Get, "/character", None, M);
    assert_eq!((a.status, a.headers.len()), (401, 0));
    assert!(s.would_refuse("/character", None, M));
    assert!(!s.would_refuse("/character", Some("a"), M));
    // N8: a Client rule, never observed (N23), is keyed by the client.
    let client = super::world::rule("Client", Scope::Client, &[Window::new(9, 10, 60, 1)]);
    s.reshape("token-request-limit", vec![client], M + 100);
    let ids = s.counters("/oauth/token", None);
    assert_eq!(
        (ids[0].rule.as_str(), ids[0].key.as_str()),
        ("Client", "acquisition")
    );
}

#[test]
fn n9_reshape_and_remap_take_effect_at_the_next_request() {
    let mut s = Server::new(observed());
    let r = "/stash/{league}/{id}";
    get(&mut s, r, "a", M);
    let tight = vec![super::world::rule(
        "Account",
        Scope::Account,
        &[Window::new(2, 10, 60, 5_000)],
    )];
    s.reshape("stash-request-limit", tight, M + 100);
    let a = get(&mut s, r, "a", M + 200);
    assert_eq!(
        (a.status, a.header("X-Rate-Limit-Account")),
        (200, Some("2:10:60"))
    );
    assert_eq!(state(&a, "Account"), "2:10:0");
    assert!(s.would_refuse(r, Some("a"), M + 300));
    // The character route moves under the stash policy and shares it.
    s.remap("/character/{name}", "stash-request-limit", M + 400);
    let c = get(&mut s, "/character/{name}", "a", M + 500);
    assert_eq!(c.status, 429);
    assert_eq!(c.header("X-Rate-Limit-Policy"), Some("stash-request-limit"));
}

#[test]
fn decision_2_the_state_is_a_value_and_asking_changes_nothing() {
    let mut s = Server::new(observed());
    get(&mut s, "/character", "a", M);
    let before = s.clone();
    assert!(!s.would_refuse("/character", Some("a"), M + 100));
    assert_eq!(s, before);
    let mut t = s.clone();
    get(&mut s, "/character", "a", M + 100);
    get(&mut t, "/character", "a", M + 100);
    let seen: HashSet<Server> = [s, t, before].into_iter().collect();
    assert_eq!(seen.len(), 2);
    // A forgotten history is no different from none.
    let mut u = Server::new(observed());
    get(&mut u, "/character", "a", M);
    let mut v = Server::new(observed());
    get(&mut u, "/profile", "a", M + 4_000_000);
    get(&mut v, "/profile", "a", M + 4_000_000);
    assert_eq!(u, v);
}
