//! A world from a seed: accounts, policies some routes share (N6), the
//! routes the daemon's table knows apart (N33, N38, N39), an earlier
//! session's hits (N24), bursts of jobs, and the faults.
//!
//! Limits and periods are smaller than GGG's, so a run of a few virtual
//! minutes fills, waits out and refills every window. What a world may
//! not hold, and why:
//!
//! - A policy mixing `Account` and `Ip` rules meets one account, unless
//!   `mixed`: across accounts the limiter keeps such a policy's count
//!   under one lane, and one account's report replaces another's
//!   `Account` windows (#593; `seeds::the_mixed_scope_defect_is_on_record`).
//! - No request goes without a token to a policy with an `Account` rule
//!   (N34's 401): what a 401 does is its bearer's and the ladder's.
//! - A reshape keeps its policy's rule names (N9 says a shape changes; a
//!   scope changing under a name is no reading of it), and a remap moves
//!   a route between policies of the same scopes.

use std::collections::BTreeMap;

use super::{Faults, Job, Rng, Scenario};
use crate::model::{CounterId, Head, Ms, Route, Rule, Scope, Window, World};

/// One or two windows: a short one, and often a longer with a higher
/// limit. A bucket is an exact sliding window (the model's reading 1) or
/// a grid no longer than the period (N12, N62).
fn windows(rng: &mut Rng) -> Vec<Window> {
    let short = *rng.pick(&[2, 4, 6, 10]);
    let hits = rng.range(1, 8) as u32;
    let bucket = *rng.pick(&[1, 1000, 2000, short.min(5) * 1000]);
    let mut windows = vec![Window::new(hits, short, rng.range(5, 60), bucket)];
    if rng.percent(60) {
        let long = *rng.pick(&[20, 30, 60]);
        let bucket = *rng.pick(&[1, 5000, 10_000, long * 1000]);
        let hits = hits + rng.range(1, 12) as u32;
        windows.push(Window::new(hits, long, rng.range(5, 60), bucket));
    }
    windows
}

fn rules(rng: &mut Rng, scopes: &[Scope]) -> Vec<Rule> {
    let rule = |&scope: &Scope| Rule {
        name: format!("{scope:?}"),
        scope,
        windows: windows(rng),
    };
    scopes.iter().map(rule).collect()
}

fn route(policy: Option<&str>, head: Head) -> Route {
    Route {
        policy: policy.map(str::to_string),
        head,
    }
}

pub fn generate(seed: u64, mixed: bool) -> Scenario {
    let mut rng = Rng::new(seed);
    let mut accounts: Vec<String> = ["a", "b", "c"][..rng.range(1, 3) as usize]
        .iter()
        .map(|a| a.to_string())
        .collect();
    let mut policies: BTreeMap<String, Vec<Rule>> = BTreeMap::new();
    for p in 0..rng.range(1, 3) {
        let scopes: &[Scope] = match rng.range(0, 7) {
            0 => &[Scope::Ip],
            1 | 2 => &[Scope::Account, Scope::Ip],
            _ => &[Scope::Account],
        };
        policies.insert(format!("p{p}"), rules(&mut rng, scopes));
    }
    if !mixed && policies.values().any(|rules| rules.len() > 1) {
        accounts.truncate(1);
    }
    let shared: Vec<String> = policies.keys().cloned().collect();
    let mut routes: BTreeMap<String, Route> = BTreeMap::new();
    for r in 0..rng.range(1, 4) {
        // N24: a free HEAD answered 204.
        let policy = rng.pick(&shared).clone();
        routes.insert(format!("r{r}"), route(Some(&policy), Head::Free(204)));
    }
    let (mut excused, mut policyless) = (Vec::new(), Vec::new());
    if rng.percent(15) {
        // N33: the token endpoint, its own Ip policy, excused by name.
        policies.insert("token".into(), rules(&mut rng, &[Scope::Ip]));
        routes.insert(
            "oauth-token".into(),
            route(Some("token"), Head::Counted(200)),
        );
    }
    if rng.percent(10) {
        // N39: a HEAD that counts, so the route table excuses the route.
        policies.insert("league".into(), rules(&mut rng, &[Scope::Account]));
        routes.insert("leagues".into(), route(Some("league"), Head::Counted(200)));
        excused.push("leagues".to_string());
    }
    if rng.percent(10) {
        // N38: no policy and a refused HEAD, both declared.
        routes.insert("profile".into(), route(None, Head::Refused(403)));
        excused.push("profile".to_string());
        policyless.push("profile".to_string());
    }
    let scopes =
        |policy: &str| -> Vec<Scope> { policies[policy].iter().map(|r| r.scope).collect() };
    let needs_account = |route: &str| {
        let policy = routes[route].policy.as_deref();
        policy.is_none_or(|p| scopes(p).contains(&Scope::Account))
    };
    let world = World {
        policies: policies.clone(),
        routes: routes.clone(),
        address: "192.0.2.1".into(),
        client: "acquisition".into(),
        // N62: the grid is UTC's, wherever the run starts on it.
        utc_at_zero: rng.range(0, 59_999),
        memory_ms: 3_600_000,
    };
    // Every counter of the world: a rule of a policy, for one key.
    let mut counters: Vec<(CounterId, Vec<Window>)> = Vec::new();
    for (policy, rules) in &policies {
        for rule in rules {
            let keys = match rule.scope {
                Scope::Account => accounts.clone(),
                Scope::Ip => vec![world.address.clone()],
                Scope::Client => vec![world.client.clone()],
            };
            for key in keys {
                let id = CounterId {
                    policy: policy.clone(),
                    rule: rule.name.clone(),
                    key,
                };
                counters.push((id, rule.windows.clone()));
            }
        }
    }
    // N24: fewer hits than any window of the counter allows, so a run
    // with no fault starts under every limit.
    let mut residue = Vec::new();
    for (counter, windows) in &counters {
        let least = windows.iter().map(|w| w.hits).min().unwrap_or(1) as i64;
        let longest = windows.iter().map(|w| w.period_s).max().unwrap_or(1);
        for _ in 0..rng.range(0, least - 1) {
            residue.push((rng.range(-longest * 1000, -1), counter.clone()));
        }
    }
    let names: Vec<String> = routes.keys().cloned().collect();
    let bursts: Vec<Ms> = (0..rng.range(1, 4)).map(|_| rng.range(0, 90_000)).collect();
    let mut jobs = Vec::new();
    for _ in 0..rng.range(3, 50) {
        let route = rng.pick(&names).clone();
        // The token endpoint is sent with no account (N33); an Ip route
        // with one or none.
        let token = route == "oauth-token";
        let keyed = needs_account(&route) || (!token && rng.percent(50));
        jobs.push(Job {
            at: rng.pick(&bursts) + rng.range(0, 2000),
            account: keyed.then(|| rng.pick(&accounts).clone()),
            post: token,
            route,
        });
    }
    let latency = *rng.pick(&[20, 150, 600, 1500]);
    let mut faults = Faults::default();
    if rng.percent(40) {
        faults.bare = rng.range(2, 20);
        faults.lost = rng.range(1, 10);
    }
    if rng.percent(25) {
        // Someone else on the account or the address, before and during.
        for _ in 0..rng.range(1, 8) {
            let (counter, _) = rng.pick(&counters).clone();
            faults.foreign.push((rng.range(-10_000, 90_000), counter));
        }
    }
    if rng.percent(25) {
        let policy = rng.pick(&shared).clone();
        let shape = rules(&mut rng, &scopes(&policy));
        faults.reshape = Some((rng.range(0, 90_000), policy, shape));
    }
    if shared.len() > 1 && rng.percent(20) {
        let moved = format!("r{}", rng.range(0, 3));
        let to = rng.pick(&shared).clone();
        let from = routes.get(&moved).and_then(|r| r.policy.clone());
        if from.is_some_and(|from| from != to && scopes(&from) == scopes(&to)) {
            faults.remap = Some((rng.range(0, 90_000), moved, to));
        }
    }
    Scenario {
        world,
        residue,
        excused,
        policyless,
        jobs,
        up: (5, latency),
        down: (5, latency),
        body: (0, 300),
        faults,
    }
}
