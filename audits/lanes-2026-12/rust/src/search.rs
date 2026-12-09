//! Every event sequence to a depth, after `gate/tests/explore.rs`: from a
//! fresh world, every enabled event in turn, depth-first, with states
//! already searched at least as deep skipped. Records the shortest sequence
//! per class of finding, the largest excess, and the shortest sequence that
//! reaches each guard (taking it out would let a route start earlier).

use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;

use crate::policy::Ms;
use crate::world::{Class, Config, Ev, Finding, Guard, World};

#[derive(Clone, Debug)]
pub struct Witness {
    pub phase: Vec<Ms>,
    pub events: Vec<Ev>,
    pub finding: Option<Finding>,
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub nodes: u64,
    pub shortest: BTreeMap<Class, Witness>,
    pub largest: BTreeMap<Class, (i64, Witness)>,
    pub binding: BTreeMap<Guard, Witness>,
    pub truncated: bool,
}

impl Outcome {
    fn merge(&mut self, o: Outcome) {
        self.nodes += o.nodes;
        self.truncated |= o.truncated;
        for (k, w) in o.shortest {
            match self.shortest.get(&k) {
                Some(x) if x.events.len() <= w.events.len() => {}
                _ => {
                    self.shortest.insert(k, w);
                }
            }
        }
        for (k, (e, w)) in o.largest {
            match self.largest.get(&k) {
                Some((x, xw)) if (*x, std::cmp::Reverse(xw.events.len())) >= (e, std::cmp::Reverse(w.events.len())) => {}
                _ => {
                    self.largest.insert(k, (e, w));
                }
            }
        }
        for (k, w) in o.binding {
            match self.binding.get(&k) {
                Some(x) if x.events.len() <= w.events.len() => {}
                _ => {
                    self.binding.insert(k, w);
                }
            }
        }
    }
}

/// Entries per task's memo before it is cleared (about 40 MB each).
const MEMO_CAP: usize = 2_000_000;

fn h(w: &World) -> u64 {
    let mut s = DefaultHasher::new();
    w.hash(&mut s);
    s.finish()
}

struct Dfs<'a> {
    cfg: &'a Config,
    phase: Vec<Ms>,
    track_binding: bool,
    memo: HashMap<u64, u8>,
    out: Outcome,
    path: Vec<Ev>,
    node_cap: u64,
}

impl Dfs<'_> {
    fn note_binding(&mut self, w: &World) {
        for r in 0..self.cfg.routes {
            for g in w.binding(self.cfg, r) {
                let better = self.out.binding.get(&g).is_none_or(|x| x.events.len() > self.path.len());
                if better {
                    self.out.binding.insert(g, Witness { phase: self.phase.clone(), events: self.path.clone(), finding: None });
                }
            }
        }
    }

    fn go(&mut self, w: &World, left: u8) {
        self.out.nodes += 1;
        if self.out.nodes > self.node_cap {
            self.out.truncated = true;
            return;
        }
        if self.track_binding {
            self.note_binding(w);
        }
        if left == 0 {
            return;
        }
        for ev in w.enabled(self.cfg) {
            let mut next = w.clone();
            let found = next.apply(self.cfg, ev);
            self.path.push(ev);
            let mut stop = false;
            for f in found {
                let wit = || Witness { phase: self.phase.clone(), events: self.path.clone(), finding: Some(f.clone()) };
                if self.out.shortest.get(&f.class).is_none_or(|x| x.events.len() > self.path.len()) {
                    self.out.shortest.insert(f.class, wit());
                }
                let e = f.excess();
                if self.out.largest.get(&f.class).is_none_or(|(x, xw)| e > *x || (e == *x && xw.events.len() > self.path.len())) {
                    self.out.largest.insert(f.class, (e, wit()));
                }
                if matches!(f.class, Class::Over | Class::OverBeforeSurprise) {
                    stop = true;
                }
            }
            if !stop {
                let key = h(&next);
                let seen = self.memo.get(&key).copied();
                if seen.is_none_or(|d| d < left - 1) {
                    // bounded memory: the memo only prunes, so clearing it
                    // costs time, never soundness
                    if self.memo.len() >= MEMO_CAP {
                        self.memo.clear();
                    }
                    self.memo.insert(key, left - 1);
                    self.go(&next, left - 1);
                }
            }
            self.path.pop();
        }
    }
}

/// Search every sequence of `depth` events from each phase in `phases`.
/// Work is split by phase and first event across `threads`.
pub fn search(cfg: &Config, phases: &[Vec<Ms>], depth: u8, threads: usize, track_binding: bool, node_cap: u64) -> Outcome {
    let mut tasks: Vec<(Vec<Ms>, Option<Ev>)> = Vec::new();
    for p in phases {
        let w = World::new(cfg, p.clone());
        for ev in w.enabled(cfg) {
            tasks.push((p.clone(), Some(ev)));
        }
    }
    let queue = Mutex::new(tasks);
    let total = Mutex::new(Outcome::default());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                loop {
                    let Some((phase, first)) = queue.lock().unwrap().pop() else { break };
                    let mut d = Dfs {
                        cfg,
                        phase: phase.clone(),
                        track_binding,
                        memo: HashMap::new(),
                        out: Outcome::default(),
                        path: Vec::new(),
                        node_cap,
                    };
                    let root = World::new(cfg, phase.clone());
                    if track_binding {
                        d.note_binding(&root);
                    }
                    let ev = first.unwrap();
                    let mut next = root.clone();
                    let found = next.apply(cfg, ev);
                    d.path.push(ev);
                    let mut stop = false;
                    for f in found {
                        let wit = Witness { phase: phase.clone(), events: d.path.clone(), finding: Some(f.clone()) };
                        d.out.shortest.entry(f.class).or_insert(wit.clone());
                        d.out.largest.entry(f.class).or_insert((f.excess(), wit));
                        stop |= matches!(f.class, Class::Over | Class::OverBeforeSurprise);
                    }
                    if !stop && depth > 1 {
                        d.go(&next, depth - 1);
                    } else {
                        d.out.nodes += 1;
                    }
                    total.lock().unwrap().merge(d.out);
                }
            });
        }
    });
    total.into_inner().unwrap()
}

/// The phases the search starts from: each window's grid at offset 0 (a
/// hit at time 0 sits on a grid point, the longest lag) and at an offset
/// that puts no event the rules make on a grid point.
pub fn phases(cfg: &Config, offsets: &[Ms]) -> Vec<Vec<Ms>> {
    let n = cfg.policy.windows.len();
    let mut out: Vec<Vec<Ms>> = vec![vec![]];
    for _ in 0..n {
        let mut next = Vec::new();
        for p in &out {
            for &o in offsets {
                let mut q = p.clone();
                q.push(o);
                next.push(q);
            }
        }
        out = next;
    }
    out
}
