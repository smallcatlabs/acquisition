//! The seeded batch: the gate's seeds are 0 to 999 and the kept seeds
//! below, each run to its end under every checker. `SIM_SEEDS` and
//! `SIM_FROM` set another batch's size and first seed (the weekly run's
//! 100,000 from its run number, `.github/workflows/weekly.yml`), and
//! `SIM_SEED=<n>` runs one seed and prints its trace. The interlock's
//! batches (#595) run the same seeds under the other pacers: the limiter
//! with the interlock's veto, and the two adversaries in each world.
//!
//! A finding about pacing is a seed here: the seed that showed it, kept
//! with what it showed.

use std::collections::BTreeMap;

use super::generate::generate;
use super::{Pacer, Sim, run_seed};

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

/// A seed on which the eager adversary is refused past the interlock's
/// rule 7 (#595), in either world.
const CROSSED: u64 = 62593;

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
    paced(seeds, mixed, Pacer::Limiter, |_| {})
}

/// The same under `pacer`, each seed's run handed to `each` at its end.
fn paced(
    seeds: impl Iterator<Item = u64>,
    mixed: bool,
    pacer: Pacer,
    mut each: impl FnMut(&Sim),
) -> BTreeMap<&'static str, u64> {
    let mut seen = BTreeMap::new();
    for seed in seeds {
        match run_seed(seed, mixed, pacer) {
            Ok(sim) => {
                for (state, count) in &sim.seen {
                    *seen.entry(*state).or_default() += count;
                }
                each(&sim);
            }
            Err(failure) => panic!("{failure}"),
        }
    }
    seen
}

/// The batch's first seed and its size, as the environment sets them.
fn seeds() -> std::ops::Range<u64> {
    let from = env("SIM_FROM").unwrap_or(0);
    let count = env("SIM_SEEDS").unwrap_or(1000);
    assert!(
        count > 0,
        "SIM_SEEDS=0 is a batch of no seed: give the number of seeds to run, 1 or more"
    );
    from..from + count
}

/// `SIM_PACER`: who asks for each start of `one_seed`'s run.
fn pacer() -> Pacer {
    match std::env::var("SIM_PACER").as_deref() {
        Err(_) => Pacer::Limiter,
        Ok("vetoed") => Pacer::Vetoed,
        Ok("eager") => Pacer::Eager,
        Ok("random") => Pacer::Random,
        Ok(other) => panic!("SIM_PACER={other} is no pacer: vetoed, eager or random"),
    }
}

/// What a batch under an adversary must reach, or it has tried nothing:
/// an interlock that refused every start would hold every seed.
const TRIED: [&str; 9] = [
    "a window filled",
    "an opening HEAD",
    "a blind send",
    "an unnamed send beside an open one",
    "a refusal for a time",
    "a refusal until a send ends",
    "a lost answer",
    "an answer with no headers",
    "a remap",
];

/// Seeds 0 to 999 under an adversary in the limiter's place (#595): no
/// start the interlock gave it breaks the spacing or a lane, or is
/// refused by the model but as the checkers excuse. The excuses are
/// printed, and the jobs that ended, which nothing here is owed.
fn an_adversary_gets_nothing_past_the_interlock(pacer: Pacer, mixed: bool) {
    let (mut jobs, mut ended, mut sends) = (0, 0, 0);
    let seeds = seeds();
    let seen = paced(seeds.clone(), mixed, pacer, |sim| {
        jobs += sim.sc.jobs.len();
        ended += sim.took.len();
        sends += sim.sends.len();
    });
    println!(
        "{pacer:?}, mixed {mixed}, seeds {} to {}: {sends} sends, {ended} of {jobs} jobs ended: {seen:#?}",
        seeds.start,
        seeds.end - 1
    );
    let missing: Vec<&str> = TRIED
        .into_iter()
        .filter(|state| !seen.contains_key(state))
        .collect();
    assert!(
        missing.is_empty(),
        "no seed under {pacer:?} reached {missing:?}: the adversary no longer tries it"
    );
}

#[test]
fn the_eager_adversary_gets_nothing_past_the_interlock() {
    an_adversary_gets_nothing_past_the_interlock(Pacer::Eager, false);
}

#[test]
fn the_eager_adversary_gets_nothing_past_the_interlock_in_the_mixed_world() {
    an_adversary_gets_nothing_past_the_interlock(Pacer::Eager, true);
}

#[test]
fn the_random_adversary_gets_nothing_past_the_interlock() {
    an_adversary_gets_nothing_past_the_interlock(Pacer::Random, false);
}

#[test]
fn the_random_adversary_gets_nothing_past_the_interlock_in_the_mixed_world() {
    an_adversary_gets_nothing_past_the_interlock(Pacer::Random, true);
}

/// Seeds 0 to 999 with the limiter as the pacer and the interlock a veto
/// on each start it would make (#595): every checker holds, every job's
/// end among them. Printed: the refusals by answer, each by what the model
/// would have answered the send, and a job's mean time to its end with
/// the veto off and on.
#[test]
fn the_limiter_holds_every_seed_under_the_interlocks_veto() {
    let mean = |took: &[i64]| took.iter().sum::<i64>() / took.len().max(1) as i64;
    let (mut off, mut on) = (Vec::new(), Vec::new());
    let mut vetoes: BTreeMap<(&'static str, bool), u64> = BTreeMap::new();
    let seeds = seeds();
    paced(seeds.clone(), false, Pacer::Limiter, |sim| {
        off.extend(&sim.took)
    });
    let seen = paced(seeds.clone(), false, Pacer::Vetoed, |sim| {
        on.extend(&sim.took);
        for (veto, count) in &sim.vetoes {
            *vetoes.entry(*veto).or_default() += count;
        }
    });
    println!(
        "vetoed, seeds {} to {}: a job's mean time to its end {} ms with the veto off ({} jobs), {} ms with it on ({} jobs)",
        seeds.start,
        seeds.end - 1,
        mean(&off),
        off.len(),
        mean(&on),
        on.len()
    );
    for ((rule, refused), count) in &vetoes {
        let model = if *refused {
            "would have refused"
        } else {
            "would have taken"
        };
        println!("veto by {rule}, a send the model {model}: {count}");
    }
    println!("{seen:#?}");
    assert!(
        !vetoes.is_empty(),
        "the interlock refused no start of the limiter's in the batch: the veto is not tried"
    );
}

/// Rule 7, on record: a probe on an unlearned endpoint may start beside
/// an open counted send on a counter the two turn out to share, and
/// their reports then come in either order. The interlock keeps the one
/// whose request started later. Here the server made that one first, a
/// foreign hit came between the two, and the report that showed the
/// window full is the one dropped: the next start is refused, and
/// excused by that name. This test fails when rule 7 holds such a
/// report: the excuse and the interlock's line on it then go.
#[test]
fn a_fresher_report_of_an_older_request_is_dropped_on_record() {
    for mixed in [false, true] {
        let sim =
            run_seed(CROSSED, mixed, Pacer::Eager).unwrap_or_else(|failure| panic!("{failure}"));
        assert!(
            sim.seen
                .contains_key("excused: a report dropped as older told it"),
            "seed {CROSSED}, mixed {mixed}: no refusal follows a report rule 7 dropped: {:#?}",
            sim.seen
        );
    }
}

#[test]
fn every_seed_holds_and_the_batch_reaches_every_state() {
    let seeds = seeds();
    let (from, count) = (seeds.start, seeds.end - seeds.start);
    let mixed = std::env::var_os("SIM_MIXED").is_some();
    let seen = batch(seeds, mixed);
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
    sim.pacer = pacer();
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
    let failure = run_seed(MIXED, true, Pacer::Limiter)
        .err()
        .expect("the limiter is refused on this seed");
    assert!(failure.contains("refused: "), "{failure}");
    assert!(
        run_seed(MIXED, false, Pacer::Limiter).is_ok(),
        "with one account on the policy, the seed holds"
    );
}
