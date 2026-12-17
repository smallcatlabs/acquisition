//! The interlock alone, checked exhaustively in tiny worlds: a greedy
//! client starts as soon as the interlock allows (a GET, or the HEAD it is
//! allowed instead), branching over every route it may start and, up to
//! `EXH_WAITS` times a path, over waiting a 100 ms tick; every send takes every
//! fate (arrival 0–1 tick, headers 0–1 tick later, body 0–1 tick after
//! that, headerless, lost before or after the server counted it). A tiny
//! server written from N5/N23/N24/N25/N62 answers. No foreign hits, no
//! reshape: what the interlock cannot see is out of scope.
//!
//! Asserted on every path: no 429; no two starts within 200 ms; no two
//! unanswered sends on one lane once both routes are known (invariant 1's
//! "known to count"; a send that went blind counts once its route is).

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use acquisition_pacing::interlock::Interlock;
use acquisition_pacing::{Policy, Rule, Window, WindowState};

const TICK_MS: u64 = 100;

fn at(t: u32) -> Instant {
    static BASE: OnceLock<Instant> = OnceLock::new();
    *BASE.get_or_init(Instant::now) + Duration::from_millis(u64::from(t) * TICK_MS)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Scope {
    Account,
    Ip,
}

struct World {
    name: &'static str,
    /// (endpoint, policy index); the account is after '@'.
    eps: Vec<(&'static str, usize)>,
    /// Per policy: rules of (scope, windows of (max, period seconds)).
    policies: Vec<Vec<(Scope, Vec<(u32, u32)>)>>,
    /// N62: bucket length and grid offset, in ticks.
    bucket: u32,
    offset: u32,
    horizon: u32,
}

type Counter = (usize, Scope, String);

fn counters(w: &World, ep: usize) -> Vec<Counter> {
    let (name, p) = w.eps[ep];
    let acct = name.split_once('@').map_or("-", |(_, a)| a);
    w.policies[p]
        .iter()
        .map(|(s, _)| (p, *s, if *s == Scope::Ip { "ip".into() } else { acct.into() }))
        .collect()
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
struct Flight {
    id: u64,
    ep: usize,
    get: bool,
    /// None: lost before the server saw it.
    arrive: Option<u32>,
    heard: Option<u32>,
    headers: bool,
    end: u32,
    /// Reported hits per rule per window, filled at arrival.
    report: Option<Vec<Vec<u32>>>,
    known_at_start: bool,
}

#[derive(Clone, Hash, PartialEq, Eq)]
struct State {
    tick: u32,
    il: Interlock,
    hits: BTreeMap<Counter, Vec<u32>>,
    flights: Vec<Flight>,
    last_start: Option<u32>,
    known: BTreeSet<usize>,
    waits: u32,
}

struct Search<'w> {
    w: &'w World,
    seen: HashSet<u64>,
    states: u64,
    paths: u64,
    starts: u64,
    trace: Vec<String>,
    fail: Option<String>,
}

fn count(w: &World, hits: &[u32], period_ticks: u32, t: u32) -> u32 {
    hits.iter()
        .filter(|&&a| {
            let (a, b, o) = (i64::from(a), i64::from(w.bucket), i64::from(w.offset));
            let start = (a + o).div_euclid(b) * b - o;
            a <= i64::from(t) && start + i64::from(period_ticks) > i64::from(t)
        })
        .count() as u32
}

impl Search<'_> {
    fn arrive(&mut self, s: &mut State, i: usize, t: u32) {
        let f = s.flights[i].clone();
        let cs = counters(self.w, f.ep);
        let rules = &self.w.policies[self.w.eps[f.ep].1];
        if f.get {
            for (c, (_, wins)) in cs.iter().zip(rules) {
                for &(max, secs) in wins {
                    let n = count(self.w, s.hits.get(c).map_or(&[][..], |v| v), secs * 10, t);
                    if n >= max && self.fail.is_none() {
                        self.fail = Some(format!(
                            "429: send #{} {} GET arrived at tick {t} with {n} of {max} per {secs}s on {c:?}",
                            f.id, self.w.eps[f.ep].0
                        ));
                    }
                }
            }
            for c in &cs {
                s.hits.entry(c.clone()).or_default().push(t);
            }
        }
        let report = cs
            .iter()
            .zip(rules)
            .map(|(c, (_, wins))| {
                wins.iter()
                    .map(|&(_, secs)| count(self.w, s.hits.get(c).map_or(&[][..], |v| v), secs * 10, t))
                    .collect()
            })
            .collect();
        s.flights[i].report = Some(report);
    }

    fn policy(&self, ep: usize, report: &[Vec<u32>]) -> Policy {
        let p = self.w.eps[ep].1;
        Policy {
            name: format!("p{p}"),
            rules: self.w.policies[p]
                .iter()
                .zip(report)
                .map(|((scope, wins), hits)| Rule {
                    name: format!("{scope:?}"),
                    limits: wins
                        .iter()
                        .map(|&(max, secs)| Window { max_hits: max, period_secs: secs.into(), restriction_secs: 60 })
                        .collect(),
                    state: wins
                        .iter()
                        .zip(hits)
                        .map(|(&(_, secs), &h)| WindowState { hits: h, period_secs: secs.into(), restricted_secs: 0 })
                        .collect(),
                })
                .collect(),
        }
    }

    /// Arrivals and deliveries due at `s.tick`, then the client's turn.
    fn step(&mut self, mut s: State) {
        if self.fail.is_some() {
            return;
        }
        let t = s.tick;
        for i in 0..s.flights.len() {
            if s.flights[i].arrive == Some(t) {
                self.arrive(&mut s, i, t);
            }
        }
        let mut i = 0;
        while i < s.flights.len() {
            let f = s.flights[i].clone();
            if f.heard == Some(t) {
                let pol = f.report.as_ref().filter(|_| f.headers).map(|r| self.policy(f.ep, r));
                s.il.heard(f.id, pol.as_ref(), at(t));
                if pol.is_some() {
                    s.known.insert(f.ep);
                }
            }
            if f.end == t {
                s.il.ended(f.id, at(t));
                s.flights.remove(i);
            } else {
                i += 1;
            }
        }
        if self.fail.is_some() {
            return;
        }
        let mut h = DefaultHasher::new();
        s.hash(&mut h);
        if !self.seen.insert(h.finish()) {
            return;
        }
        self.states += 1;
        if t >= self.w.horizon {
            self.paths += 1;
            return;
        }
        // The client: any start the interlock allows (a GET, else a HEAD),
        // or a wait when none is allowed or while its budget lasts.
        let mut choices = Vec::new();
        for ep in 0..self.w.eps.len() {
            let name = self.w.eps[ep].0;
            if s.il.may_start(name, true, at(t)).is_ok() {
                choices.push((ep, true));
            } else if s.il.may_start(name, false, at(t)).is_ok() {
                choices.push((ep, false));
            }
        }
        if choices.is_empty() || s.waits > 0 {
            let mut idle = s.clone();
            idle.tick += 1;
            if !choices.is_empty() {
                idle.waits -= 1;
            }
            self.trace.push(format!("t{t} wait"));
            self.step(idle);
            if self.fail.is_some() {
                return;
            }
            self.trace.pop();
        }
        for (ep, get) in choices {
            {
                self.check_start(&s, ep, t);
                if self.fail.is_some() {
                    return;
                }
                for fate in fates(t) {
                    let mut n = s.clone();
                    self.starts += 1;
                    let id = n.il.started(self.w.eps[ep].0, get, at(t));
                    n.last_start = Some(t);
                    let known_at_start = n.known.contains(&ep);
                    let (arrive, heard, headers, end) = fate;
                    n.flights.push(Flight { id, ep, get, arrive, heard, headers, end, report: None, known_at_start });
                    let k = n.flights.len() - 1;
                    if arrive == Some(t) {
                        self.arrive(&mut n, k, t);
                    }
                    n.tick += 1;
                    self.trace.push(format!(
                        "t{t} start #{id} {} {} fate {:?}",
                        self.w.eps[ep].0,
                        if get { "GET" } else { "HEAD" },
                        fate
                    ));
                    self.step(n);
                    if self.fail.is_some() {
                        return;
                    }
                    self.trace.pop();
                }
            }
        }
    }

    fn check_start(&mut self, s: &State, ep: usize, t: u32) {
        if let Some(ls) = s.last_start.filter(|ls| t - ls < 2) {
            self.fail = Some(format!("spacing: start at tick {t} after one at tick {ls}"));
            return;
        }
        let mine = counters(self.w, ep);
        if s.known.contains(&ep)
            && let Some(f) = s.flights.iter().find(|f| {
                s.known.contains(&f.ep) && counters(self.w, f.ep).iter().any(|c| mine.contains(c))
            })
        {
            self.fail = Some(format!(
                "lane: {} started at tick {t} while #{} {} is unanswered",
                self.w.eps[ep].0, f.id, self.w.eps[f.ep].0
            ));
        }
    }
}

/// (arrival, heard, headers, end), all ticks from `t`; heard ≥ t+1.
fn fates(t: u32) -> Vec<(Option<u32>, Option<u32>, bool, u32)> {
    if std::env::var("EXH_FATES").is_ok_and(|v| v == "all") {
        return all_fates(t);
    }
    // The extremes: arrival now or a tick late (a late hit outlives its
    // report longest), headers at the earliest, body at once or a tick
    // late, headerless, lost after or before the server counted it.
    vec![
        (Some(t), Some(t + 1), true, t + 1),
        (Some(t + 1), Some(t + 1), true, t + 1),
        (Some(t + 1), Some(t + 1), true, t + 2),
        (Some(t + 1), Some(t + 1), false, t + 1),
        (Some(t + 1), None, false, t + 3),
        (None, None, false, t + 3),
    ]
}

fn all_fates(t: u32) -> Vec<(Option<u32>, Option<u32>, bool, u32)> {
    let mut v = Vec::new();
    for d1 in 0..2 {
        let a = t + d1;
        for d2 in 0..2 {
            let h = (a + d2).max(t + 1);
            for d3 in 0..2 {
                v.push((Some(a), Some(h), true, h + d3));
            }
            v.push((Some(a), Some(h), false, h)); // headerless, counted
        }
        v.push((Some(a), None, false, t + 3)); // lost after the server counted it
    }
    v.push((None, None, false, t + 3)); // lost before it arrived
    v.sort();
    v.dedup();
    v
}

fn worlds() -> Vec<World> {
    let env: Option<u32> = std::env::var("EXH_HORIZON").ok().and_then(|s| s.parse().ok());
    let (h1, h2) = (env.unwrap_or(16), env.unwrap_or(12));
    let mut v = Vec::new();
    for (bucket, offset) in [(1, 0), (10, 0), (10, 4)] {
        v.push(World {
            name: "W1 one route, Account 2 per 1 s",
            eps: vec![("r@a", 0)],
            policies: vec![vec![(Scope::Account, vec![(2, 1)])]],
            bucket,
            offset,
            horizon: h1,
        });
        v.push(World {
            name: "W2 two routes share Account 1 per 1 s + 2 per 2 s",
            eps: vec![("r1@a", 0), ("r2@a", 0)],
            policies: vec![vec![(Scope::Account, vec![(1, 1), (2, 2)])]],
            bucket,
            offset,
            horizon: h2,
        });
        v.push(World {
            name: "W3 two accounts, Ip 2 per 1 s shared + Account 2 per 1 s",
            eps: vec![("r@a", 0), ("r@b", 0)],
            policies: vec![vec![(Scope::Ip, vec![(2, 1)]), (Scope::Account, vec![(2, 1)])]],
            bucket,
            offset,
            horizon: h2,
        });
    }
    v
}

#[test]
fn the_interlock_alone_admits_nothing_over_the_limit_in_any_interleaving() {
    // Minutes in a debug build: run under `--release` with EXH=1.
    if std::env::var("EXH").is_err() && std::env::var("EXH_HORIZON").is_err() {
        return;
    }
    let only: Option<usize> = std::env::var("EXH_WORLD").ok().and_then(|s| s.parse().ok());
    let mut failures = Vec::new();
    for (i, w) in worlds().iter().enumerate() {
        if only.is_some_and(|o| o != i) {
            continue;
        }
        let t0 = Instant::now();
        let mut s = Search { w, seen: HashSet::new(), states: 0, paths: 0, starts: 0, trace: vec![], fail: None };
        s.step(State {
            tick: 0,
            il: Interlock::default(),
            hits: BTreeMap::new(),
            flights: vec![],
            last_start: None,
            known: BTreeSet::new(),
            waits: std::env::var("EXH_WAITS").ok().and_then(|s| s.parse().ok()).unwrap_or(1),
        });
        println!(
            "EXH {i} {} bucket {} offset {}: {} states, {} leaves, {} starts tried, depth {} ticks, {:.2?}{}",
            w.name,
            w.bucket,
            w.offset,
            s.states,
            s.paths,
            s.starts,
            w.horizon,
            t0.elapsed(),
            s.fail.as_ref().map_or(String::new(), |f| format!(" FAIL {f}"))
        );
        if let Some(f) = s.fail {
            failures.push(format!("world {i} ({}): {f}\n  {}", w.name, s.trace.join("\n  ")));
            break;
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
