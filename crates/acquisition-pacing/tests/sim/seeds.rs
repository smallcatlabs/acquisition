//! The seeded batch: the gate's seeds are 0 to 999 and the kept seeds
//! below, each run to its end under every checker. `SIM_SEEDS` and
//! `SIM_FROM` set another batch's size and first seed (the weekly run's
//! 100,000 from its run number, `.github/workflows/weekly.yml`), and
//! `SIM_SEED=<n>` runs one seed and prints its trace.
//!
//! A finding about pacing is a seed here: the seed that showed it, kept
//! with what it showed.

use std::collections::BTreeMap;

use super::generate::generate;
use super::{Sim, run_seed};

/// Seeds past the gate's thousand, each kept for the fault it catches
/// that no seed under 1,000 does.
const KEPT: &[u64] = &[
    // A HEAD's report on a lane that already holds a count replaces it:
    // a limiter that keeps the older count is refused here.
    1329,
];

/// A seed whose world has a policy mixing `Account` and `Ip` rules over
/// two accounts, on which the limiter is refused (#593).
const MIXED: u64 = 28;

/// What a batch must reach, or its generator has gone tame: a state no
/// run reaches is a rule no run tests.
const STATES: [&str; 12] = [
    "a window filled",
    "a wait",
    "a busy lane",
    "a lower report",
    "an opening HEAD",
    "an answer with no headers",
    "a lost answer",
    "a foreign hit",
    "a reshape",
    "a remap",
    "an overlap at discovery",
    "the 60 s hold",
];

fn env(name: &str) -> Option<u64> {
    let value = std::env::var(name).ok()?;
    Some(
        value
            .parse()
            .unwrap_or_else(|_| panic!("{name}={value} is no whole number: give 0 or more")),
    )
}

/// Every seed of `seeds` holds; the states they reached and the excuses
/// they were given, counted.
fn batch(seeds: impl Iterator<Item = u64>, mixed: bool) -> BTreeMap<&'static str, u64> {
    let mut seen = BTreeMap::new();
    for seed in seeds {
        match run_seed(seed, mixed) {
            Ok(counts) => {
                for (state, count) in counts {
                    *seen.entry(state).or_default() += count;
                }
            }
            Err(failure) => panic!("{failure}"),
        }
    }
    seen
}

#[test]
fn every_seed_holds_and_the_batch_reaches_every_state() {
    let from = env("SIM_FROM").unwrap_or(0);
    let count = env("SIM_SEEDS").unwrap_or(1000);
    assert!(
        count > 0,
        "SIM_SEEDS=0 is a batch of no seed: give the number of seeds to run, 1 or more"
    );
    let mixed = std::env::var_os("SIM_MIXED").is_some();
    let seen = batch(from..from + count, mixed);
    println!("seeds {from} to {}: {seen:#?}", from + count - 1);
    let missing: Vec<&str> = STATES
        .into_iter()
        .filter(|state| !seen.contains_key(state))
        .collect();
    assert!(
        missing.is_empty(),
        "no seed from {from} to {} reached {missing:?}: the generator no longer makes it, and the rule it shows goes untested",
        from + count - 1
    );
}

#[test]
fn the_kept_seeds_hold() {
    batch(KEPT.iter().copied(), false);
}

/// `SIM_SEED=<n>`: one seed's world and its whole trace, and its failure
/// if it has one.
#[test]
fn one_seed() {
    let Some(seed) = env("SIM_SEED") else {
        return;
    };
    let mixed = std::env::var_os("SIM_MIXED").is_some();
    let mut sim = Sim::new(generate(seed, mixed), seed, true);
    let result = sim.run();
    println!("{:#?}", sim.sc);
    println!("{}", sim.trace.take().unwrap_or_default().join("\n"));
    println!("reached: {:#?}", sim.seen);
    if let Err(failure) = result {
        panic!("seed {seed}: {} (at {} ms)", failure.what, failure.at);
    }
}

/// Nothing else refuses a clock read or an unseeded choice in these
/// tests: a run that took one would not repeat.
#[test]
fn a_seed_run_twice_gives_one_trace() {
    for seed in [0, 1, 2, 3, 500] {
        let trace = || {
            let mut sim = Sim::new(generate(seed, false), seed, true);
            let result = sim.run().map_err(|failure| failure.what);
            (result, sim.trace.take(), sim.seen)
        };
        let (first, second) = (trace(), trace());
        assert!(first.1.as_ref().is_some_and(|lines| !lines.is_empty()));
        assert_eq!(first, second, "seed {seed}");
    }
}

/// #593, on record: with two accounts on a policy that mixes `Account`
/// and `Ip` rules, one account's report replaces the other's `Account`
/// count, and the limiter starts a send the server refuses. The
/// generator keeps such a policy to one account unless `SIM_MIXED` is
/// set. This test fails when the defect is fixed: the fix removes it and
/// the generator's exclusion with it.
#[test]
fn the_mixed_scope_defect_is_on_record() {
    let failure = run_seed(MIXED, true).expect_err("the limiter is refused on this seed");
    assert!(failure.contains("refused: "), "{failure}");
    run_seed(MIXED, false).expect("with one account on the policy, the seed holds");
}
