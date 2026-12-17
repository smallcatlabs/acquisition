//! Seeded simulation of the limiter under the choke point's protocol,
//! against the independent model server. `SIM_SEEDS` sets how many seeds
//! (default 1000); `SIM_SEED` runs one, traced.

use std::collections::BTreeMap;

use crate::sim::check_seed;

fn seeds() -> u64 {
    std::env::var("SIM_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1000)
}

#[test]
fn the_limiter_holds_every_invariant_on_every_seed() {
    if let Some(seed) = std::env::var("SIM_SEED").ok().and_then(|s| s.parse().ok()) {
        if let Err(failure) = check_seed(seed) {
            panic!("{failure}");
        }
        return;
    }
    let started = std::time::Instant::now();
    let mut seen: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut failures = Vec::new();
    let n = seeds();
    let mut ran = 0;
    for seed in 0..n {
        ran += 1;
        match check_seed(seed) {
            Ok(counts) => {
                for (k, v) in counts {
                    *seen.entry(k).or_default() += v;
                }
            }
            Err(failure) => failures.push(failure),
        }
        if failures.len() >= 1 {
            break;
        }
    }
    eprintln!("{ran} seeds in {:?}; reached: {seen:#?}", started.elapsed());
    if let Some(first) = failures.first() {
        panic!(
            "first failure after {ran} seeds, {:?}:\n{first}",
            started.elapsed()
        );
    }
    // "Sometimes": a generator that never reaches these states proves nothing.
    for state in [
        "window filled",
        "count wait",
        "busy",
        "report lowered",
        "opening HEAD",
        "headerless 503",
        "lost answer",
        "foreign hit",
        "policy reshaped",
        "discovery overlap",
        "unreached hold",
        "route remapped",
    ] {
        assert!(
            seen.get(state).copied().unwrap_or(0) > 0 || n < 200,
            "no run reached `{state}`: the generator is too tame"
        );
    }
}

/// `SIM_COUNT=1`: every seed run to its end, failures counted by kind (the
/// wire-level table of the interlock experiment), never stopping early.
#[test]
fn count_violations() {
    if std::env::var("SIM_COUNT").is_err() {
        return;
    }
    let started = std::time::Instant::now();
    let mut kinds: BTreeMap<String, u64> = BTreeMap::new();
    let mut seen: BTreeMap<&'static str, u64> = BTreeMap::new();
    let mut first: BTreeMap<String, u64> = BTreeMap::new();
    for seed in 0..seeds() {
        match check_seed(seed) {
            Ok(counts) => {
                for (k, v) in counts {
                    *seen.entry(k).or_default() += v;
                }
            }
            Err(failure) => {
                let kind = failure.split(": ").nth(1).unwrap_or("?").to_string();
                first.entry(kind.clone()).or_insert(seed);
                *kinds.entry(kind).or_default() += 1;
            }
        }
    }
    eprintln!("COUNT {} seeds in {:?}", seeds(), started.elapsed());
    eprintln!("COUNT failures by kind (first seed): {:?} {:?}", kinds, first);
    let pick = |k: &str| seen.get(k).copied().unwrap_or(0);
    eprintln!(
        "COUNT passing runs: jobs {} mean wait {:.0} ms; vetoes: spacing {} lane {} full {} unlearned {} head-instead {}; 429 excused {} / {}",
        pick("jobs"),
        pick("job wait, total ms") as f64 / pick("jobs").max(1) as f64,
        pick("veto: spacing"), pick("veto: lane busy"), pick("veto: window full"),
        pick("veto: unlearned"), pick("veto: unlearned, HEAD instead"),
        pick("429 excused: discovery"), pick("429 excused: foreign or reshape"),
    );
    eprintln!("COUNT 429s with the server unchanged: {}", pick("429, server unchanged"));
    eprintln!(
        "COUNT window-full vetoes: server would refuse {}, would admit {}",
        pick("veto: window full, server would refuse"),
        pick("veto: window full, server would admit")
    );
}

/// `SIM_TRACE=<seed>`: print a passing seed's trace (diagnosis only).
#[test]
fn trace_one() {
    let Some(seed) = std::env::var("SIM_TRACE").ok().and_then(|s| s.parse().ok()) else {
        return;
    };
    let mut sim = crate::sim::Sim::new(crate::sim::generate(seed), seed, true);
    let result = sim.run();
    eprintln!("{:#?}\nclean {}\n{}\n{:?}", sim.sc.policies, sim.sc.clean(), sim.trace.unwrap_or_default().join("\n"), result.err());
}

#[test]
fn veto_census() {
    if std::env::var("SIM_CENSUS").is_err() {
        return;
    }
    for seed in 0..200u64 {
        let mut sim = crate::sim::Sim::new(crate::sim::generate(seed), seed, false);
        let _ = sim.run();
        let full = sim.seen.get("veto: window full").copied().unwrap_or(0);
        if full > 0 {
            eprintln!("CENSUS seed {seed} clean {} full {full}", sim.sc.clean());
        }
    }
}
