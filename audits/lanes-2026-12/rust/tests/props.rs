//! Question 1 as a property over long random sequences on the policies the
//! ledger saw: no counted arrival of the daemon's takes a window past its
//! limit less the foreign hits it was told of (class `Over`).
//!
//! A case is a policy, a phase per window, which routes the table flags, and
//! a list of choices; each choice picks one of the events enabled at that
//! point (modulo their number). proptest shrinks a failure to a short list,
//! printed as the replayed sequence.
//!
//! `restated_*` hold the design with the three restatements this model
//! proposes; `as_written_*` hold the design as `lanes-design.md` words it
//! and are expected to fail (run them by name, `--ignored`).

use lanes_model::lane::{CountReading, Padding};
use lanes_model::policy::{self, Ms};
use lanes_model::world::{Class, Config, Ev, Finding, Reply, World, compact, replay};
use proptest::prelude::*;

fn run(cfg: &Config, phase: &[Ms], choices: &[u16], fail_on: &[Class]) -> (Vec<Ev>, Vec<Finding>) {
    let mut w = World::new(cfg, phase.to_vec());
    let mut evs = Vec::new();
    let mut found = Vec::new();
    for &c in choices {
        let en = w.enabled(cfg);
        if en.is_empty() {
            break;
        }
        let ev = lanes_model::world::pick(&en, c as u64);
        let f = w.apply(cfg, ev);
        evs.push(ev);
        let over = f.iter().any(|f| fail_on.contains(&f.class));
        found.extend(f);
        if over {
            break;
        }
    }
    (evs, found)
}

fn base(pol: usize, routes: u8, flagged: Vec<bool>) -> Config {
    let p = policy::seen()[pol].clone();
    let mut c = Config::design(p, routes);
    c.flagged = flagged;
    c.max_foreign = 40;
    c.replies = vec![Reply::Report, Reply::NoReport2xx, Reply::NoReport5xx];
    c.tick_k = 4;
    c.max_sends = 200;
    c
}

fn restated(mut c: Config) -> Config {
    c.padding = Padding::KnownByStart;
    c.reading = CountReading::InFlightToo;
    c.unreached_wait = 75_000;
    c
}

/// `CASES=<n>` sets the number of cases (default 3000).
fn cases() -> u32 {
    std::env::var("CASES").ok().and_then(|s| s.parse().ok()).unwrap_or(3000)
}

prop_compose! {
    fn case()(pol in 0usize..6, routes in 1u8..=2, f0 in any::<bool>(), f1 in any::<bool>(),
              p0 in 0i64..60_000, p1 in 0i64..60_000,
              choices in prop::collection::vec(any::<u16>(), 1..400))
              -> (usize, u8, Vec<bool>, Vec<Ms>, Vec<u16>) {
        let p = &policy::seen()[pol];
        let phase: Vec<Ms> = (0..p.windows.len()).map(|i| [p0, p1][i] % p.bucket(i)).collect();
        (pol, routes, vec![f0, f1][..routes as usize].to_vec(), phase, choices)
    }
}

fn check(cfg: &Config, phase: &[Ms], choices: &[u16]) -> Result<(), TestCaseError> {
    check_on(cfg, phase, choices, &[Class::Over])
}

fn check_on(cfg: &Config, phase: &[Ms], choices: &[u16], fail_on: &[Class]) -> Result<(), TestCaseError> {
    let (evs, found) = run(cfg, phase, choices, fail_on);
    if let Some(f) = found.iter().find(|f| fail_on.contains(&f.class)) {
        let (text, _) = replay(cfg, phase, &evs);
        return Err(TestCaseError::fail(format!(
            "{:?}: over by {} in window {}\nevents: {}\n{}",
            f.class,
            f.excess(),
            f.window,
            compact(&evs),
            text
        )));
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), max_shrink_iters: 200_000, ..ProptestConfig::default() })]

    #[test]
    fn restated_never_over((pol, routes, flagged, phase, choices) in case()) {
        let cfg = restated(base(pol, routes, flagged));
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    #[ignore]
    fn as_written_never_over((pol, routes, flagged, phase, choices) in case()) {
        let cfg = base(pol, routes, flagged);
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    #[ignore]
    fn as_written_one_route_no_foreign_never_over((pol, _r, flagged, phase, choices) in case()) {
        let mut cfg = base(pol, 1, vec![flagged[0]]);
        cfg.max_foreign = 0;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    #[ignore]
    fn as_written_one_route_reports_only_never_over((pol, _r, flagged, phase, choices) in case()) {
        // foreign hits, but every answer carries its report and none is lost
        let mut cfg = base(pol, 1, vec![flagged[0]]);
        cfg.replies = vec![Reply::Report];
        cfg.lose = false;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    #[ignore]
    fn restated_with_restart_never_over((pol, routes, flagged, phase, choices) in case()) {
        let mut cfg = restated(base(pol, routes, flagged));
        cfg.max_restarts = 2;
        check_on(&cfg, &phase, &choices, &[Class::Over, Class::EarlierLifetime])?;
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), max_shrink_iters: 200_000, ..ProptestConfig::default() })]

    #[test]
    fn restated_429_uncounted_never_over((pol, routes, flagged, phase, choices) in case()) {
        let mut cfg = restated(base(pol, routes, flagged));
        cfg.count_429 = false;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    fn restated_503_uncounted_never_over((pol, routes, flagged, phase, choices) in case()) {
        let mut cfg = restated(base(pol, routes, flagged));
        cfg.uncounted_503 = true;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    fn restated_inclusive_expiry_never_over((pol, routes, flagged, phase, choices) in case()) {
        let mut cfg = restated(base(pol, routes, flagged));
        cfg.expiry = lanes_model::server::Expiry::Inclusive;
        check(&cfg, &phase, &choices)?;
    }

    /// The reading the real journals fit (replay/real): floor, 5 s / 60 s.
    #[test]
    fn restated_floor_expiry_never_over((pol, routes, flagged, phase, choices) in case()) {
        let mut cfg = restated(base(pol, routes, flagged));
        cfg.expiry = lanes_model::server::Expiry::Floor;
        check(&cfg, &phase, &choices)?;
    }
}

// Round 3: bucket arithmetic over the fitted server (floor, the fitted
// buckets), with the client's clock skewed by up to 250 ms either way:
// the server's grid sits at the skew on the client's clock, the same in
// every window.
prop_compose! {
    fn skewed()(pol in 0usize..6, routes in 1u8..=2, f0 in any::<bool>(), f1 in any::<bool>(),
                skew in -250i64..=250,
                choices in prop::collection::vec(any::<u16>(), 1..400))
                -> (usize, u8, Vec<bool>, Vec<Ms>, Vec<u16>) {
        let p = &policy::seen()[pol];
        (pol, routes, vec![f0, f1][..routes as usize].to_vec(), vec![skew; p.windows.len()], choices)
    }
}

fn bucket(mut c: Config, m: Ms) -> Config {
    c.padding = Padding::Bucket(m);
    c.reading = CountReading::InFlightToo;
    c.unreached_wait = 75_000;
    c
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), max_shrink_iters: 200_000, ..ProptestConfig::default() })]

    #[test]
    fn bucket_m250_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        check(&bucket(base(pol, routes, flagged), 250), &phase, &choices)?;
    }

    #[test]
    fn bucket_m250_503_uncounted_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        let mut cfg = bucket(base(pol, routes, flagged), 250);
        cfg.uncounted_503 = true;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    fn restated_skewed_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        check(&restated(base(pol, routes, flagged)), &phase, &choices)?;
    }

    /// Expected to fail: the margin is what absorbs the skew.
    #[test]
    #[ignore]
    fn bucket_m0_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        check(&bucket(base(pol, routes, flagged), 0), &phase, &choices)?;
    }

    /// The cost of a wrong grid: the server slides (the mock's reading).
    #[test]
    #[ignore]
    fn bucket_m250_sliding_server_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        let mut cfg = bucket(base(pol, routes, flagged), 250);
        cfg.expiry = lanes_model::server::Expiry::Sliding;
        check(&cfg, &phase, &choices)?;
    }

    /// The cost of a wrong grid: the server rounds up (S3).
    #[test]
    #[ignore]
    fn bucket_m250_up_server_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        let mut cfg = bucket(base(pol, routes, flagged), 250);
        cfg.expiry = lanes_model::server::Expiry::Exclusive;
        check(&cfg, &phase, &choices)?;
    }
}

// Round 4: rule B ("report-only") and rule B2 ("one period after arrival,
// own history"), m = 0, under the fitted server and under an exact sliding
// window, with the client's clock skewed (neither rule reads the grid).
fn round4(mut c: Config, p: Padding) -> Config {
    c.padding = p;
    c.reading = CountReading::InFlightToo;
    c
}

proptest! {
    #![proptest_config(ProptestConfig { cases: cases(), max_shrink_iters: 200_000, ..ProptestConfig::default() })]

    #[test]
    fn rule_b_m0_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        check(&round4(base(pol, routes, flagged), Padding::ReportOnly { m: 0, pen: false }), &phase, &choices)?;
    }

    #[test]
    fn rule_b_m0_sliding_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        let mut cfg = round4(base(pol, routes, flagged), Padding::ReportOnly { m: 0, pen: false });
        cfg.expiry = lanes_model::server::Expiry::Sliding;
        check(&cfg, &phase, &choices)?;
    }

    #[test]
    fn rule_b2_m0_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        check(&round4(base(pol, routes, flagged), Padding::Arrival { m: 0, pen: false }), &phase, &choices)?;
    }

    #[test]
    fn rule_b2_m0_sliding_never_over((pol, routes, flagged, phase, choices) in skewed()) {
        let mut cfg = round4(base(pol, routes, flagged), Padding::Arrival { m: 0, pen: false });
        cfg.expiry = lanes_model::server::Expiry::Sliding;
        check(&cfg, &phase, &choices)?;
    }
}
