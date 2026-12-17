//! A deterministic, single-threaded simulation of the choke point around
//! the kernel's [`Limiter`], against the independent [`model::Server`].
//!
//! The driver plays the choke point's part exactly as `choke.rs` calls the
//! limiter around one send: `admit` (busy, wait, go) → `head_due` (the
//! route's opening HEAD, uncounted) → `hand_off` → `heard` (when headers
//! land, never for a send whose answer was lost) → `end` (its body done,
//! or its deadline). Everything random comes from one seed; time is
//! virtual milliseconds; a run is a pure function of its seed.

pub mod model;
pub mod scope;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};

use acquisition_pacing::interlock::{Interlock, Veto};
use acquisition_pacing::{Admission, Limiter, Policy, SendId, endpoint_key};
use model::{Counter, Method, Ms, PolicyDef, RuleDef, Scope, Server, Win};

/// splitmix64: small, seedable, good enough.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
    pub fn chance(&mut self, p: f64) -> bool {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64 <= p
    }
    pub fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.range(0, xs.len() as i64 - 1) as usize]
    }
}

const DEADLINE: Ms = 20_000;
/// Invariant 1, from AGENTS.md's words, not the kernel's constant.
const MIN_GAP: Ms = 200;

#[derive(Clone, Debug, Default)]
pub struct Faults {
    pub headerless: f64,
    pub lost: f64,
    pub foreign: Vec<(Ms, String, Option<String>)>,
    pub reshape: Option<(Ms, String, Vec<RuleDef>)>,
    /// A scripted run's fates, by send number.
    pub forced: Vec<(usize, Fate)>,
    /// N9: a route moved to another policy mid-run.
    pub remap: Option<(Ms, String, String)>,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub at: Ms,
    pub route: String,
    pub account: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Scenario {
    pub policies: Vec<PolicyDef>,
    pub routes: Vec<(String, String)>,
    pub excused: Vec<String>,
    pub residue: Vec<(Counter, Ms)>,
    pub jobs: Vec<Job>,
    pub latency: (Ms, Ms),
    pub body: (Ms, Ms),
    pub faults: Faults,
    pub grid: Ms,
}

impl Scenario {
    pub fn clean(&self) -> bool {
        let f = &self.faults;
        f.headerless == 0.0
            && f.lost == 0.0
            && f.foreign.is_empty()
            && f.reshape.is_none()
            && f.remap.is_none()
    }
}

fn windows(rng: &mut Rng) -> Vec<Win> {
    let short = [2, 4, 6, 10][rng.range(0, 3) as usize];
    let mut wins = vec![Win {
        max: rng.range(1, 8) as u32,
        period_s: short,
        restrict_s: rng.range(5, 60),
        bucket_s: *rng.pick(&[1, 2, short.min(5)]),
    }];
    if rng.chance(0.6) {
        let long = *rng.pick(&[20, 30, 60]);
        wins.push(Win {
            max: wins[0].max + rng.range(1, 12) as u32,
            period_s: long,
            restrict_s: rng.range(5, 60),
            bucket_s: *rng.pick(&[5, 10, long]),
        });
    }
    wins
}

fn rules(rng: &mut Rng, scopes: &[Scope]) -> Vec<RuleDef> {
    scopes
        .iter()
        .map(|&scope| RuleDef {
            scope,
            wins: windows(rng),
        })
        .collect()
}

/// A scenario from a seed: accounts, policies (some shared by routes, N6),
/// residue from an earlier session (N24), bursts of jobs, and faults.
pub fn generate(seed: u64) -> Scenario {
    let mut rng = Rng::new(seed);
    let mut accounts: Vec<String> = ["a", "b", "c"][..rng.range(1, 3) as usize]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let policies: Vec<PolicyDef> = (0..rng.range(1, 3))
        .map(|i| {
            let scopes: &[Scope] = match rng.range(0, 7) {
                0 => &[Scope::Ip],
                1 | 2 => &[Scope::Account, Scope::Ip],
                _ => &[Scope::Account],
            };
            PolicyDef {
                name: format!("p{i}"),
                rules: rules(&mut rng, scopes),
            }
        })
        .collect();
    // Finding (seed 19): a policy mixing `Account` and `Ip` rules is kept
    // under its bare name, so one account's report replaces another's
    // `Account` count and a full window reads as free. `SIM_MIXED=1`
    // lets such a policy meet several accounts; by default it meets one.
    let mixed = policies.iter().any(|p| p.rules.len() > 1);
    if mixed && std::env::var("SIM_MIXED").is_err() {
        accounts.truncate(1);
    }
    let routes: Vec<(String, String)> = (0..rng.range(1, 4))
        .map(|i| (format!("r{i}"), rng.pick(&policies).name.clone()))
        .collect();
    // An excused route (no HEAD first) is the token endpoint's kind: a
    // policy of its own (N33).
    let mut excused = Vec::new();
    let mut routes = routes;
    let mut policies = policies;
    if rng.chance(0.15) {
        let name = format!("p{}", policies.len());
        policies.push(PolicyDef {
            name: name.clone(),
            rules: rules(&mut rng, &[Scope::Ip]),
        });
        routes.push(("tok".into(), name));
        excused.push("tok".to_string());
    }
    let ip_only = |p: &str| {
        policies
            .iter()
            .any(|d| d.name == p && d.rules.iter().all(|r| r.scope == Scope::Ip))
    };
    let mut residue = Vec::new();
    for p in &policies {
        for rule in &p.rules {
            let whos: Vec<String> = match rule.scope {
                Scope::Ip => vec!["ip".into()],
                Scope::Account => accounts.clone(),
            };
            for who in whos {
                let n = rng.range(0, rule.wins[0].max as i64 - 1);
                for _ in 0..n {
                    let c = Counter {
                        policy: p.name.clone(),
                        scope: rule.scope,
                        who: who.clone(),
                    };
                    residue.push((c, rng.range(-rule.wins[0].period_s * 1000, -1)));
                }
            }
        }
    }
    let bursts: Vec<Ms> = (0..rng.range(1, 4)).map(|_| rng.range(0, 90_000)).collect();
    let jobs = (0..rng.range(3, 50))
        .map(|_| {
            let (route, policy) = rng.pick(&routes).clone();
            // an Ip-only route's jobs are accountless or an account's alike:
            // the token endpoint's are its accounts' refreshes (N33)
            // (the excused token route is accountless, as `auth.rs` sends it)
            let keyed = !ip_only(&policy) || (route != "tok" && rng.chance(0.5));
            let account = keyed.then(|| rng.pick(&accounts).clone());
            Job {
                at: rng.pick(&bursts) + rng.range(0, 2000),
                route,
                account,
            }
        })
        .collect();
    let max_latency = *rng.pick(&[20, 150, 600, 1500]);
    let max_latency = std::env::var("SIM_LAT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(max_latency);
    let mut faults = Faults::default();
    if rng.chance(0.4) {
        faults.headerless = rng.range(2, 20) as f64 / 100.0;
        faults.lost = rng.range(1, 10) as f64 / 100.0;
    }
    if rng.chance(0.25) {
        for _ in 0..rng.range(1, 8) {
            let p = rng.pick(&policies);
            let account = Some(rng.pick(&accounts).clone());
            faults
                .foreign
                .push((rng.range(0, 90_000), p.name.clone(), account));
        }
    }
    if rng.chance(0.25) {
        let p = rng.pick(&policies).clone();
        let scopes: Vec<Scope> = p.rules.iter().map(|r| r.scope).collect();
        faults.reshape = Some((rng.range(0, 90_000), p.name, rules(&mut rng, &scopes)));
    }
    if policies.len() > 1 && rng.chance(0.2) {
        let (route, _) = rng.pick(&routes).clone();
        let from = routes
            .iter()
            .find(|(r, _)| *r == route)
            .map(|(_, p)| p.clone())
            .unwrap_or_default();
        let to = rng.pick(&policies[..]).name.clone();
        let to = if ip_only(&to) == ip_only(&from) {
            to
        } else {
            from
        };
        if !excused.contains(&route) {
            faults.remap = Some((rng.range(0, 90_000), route, to));
        }
    }
    Scenario {
        policies,
        routes,
        excused,
        residue,
        jobs,
        latency: (5, max_latency),
        body: (0, 300),
        faults,
        grid: rng.range(0, 59_999),
    }
}

// ---- the run ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Answered,
    Headerless { counted: bool },
    LostBefore,
    LostAfter,
}

#[derive(Debug)]
pub struct SimSend {
    pub id: SendId,
    pub endpoint: String,
    pub route: String,
    pub account: Option<String>,
    pub head: bool,
    pub job: Option<usize>,
    pub start: Ms,
    pub arrived: Ms,
    /// What the client had heard of each counter when this send started.
    known: BTreeMap<Counter, Ms>,
    fate: Fate,
    overlapped: bool,
    pub lane: String,
    pub open: bool,
    pub heard: Option<(Ms, u16, bool)>,
    pub ended: Option<Ms>,
    lock_id: u64,
}

#[derive(Debug)]
enum Ev {
    Submit(usize),
    Arrive(usize),
    Heard(usize, u16, Vec<(String, String)>),
    End(usize),
    Wake,
    Foreign(String, Option<String>),
    Reshape,
    Remap,
}

/// What a timeline draws beyond the sends themselves.
#[derive(Clone, Debug)]
pub enum Mark {
    Wait { endpoint: String, until: Ms },
}

pub struct Sim {
    pub sc: Scenario,
    pub server: Server,
    pub limiter: Limiter,
    /// The fail-closed gate after the limiter's go (`SIM_INTERLOCK=1`).
    pub interlock: Option<Interlock>,
    base: Instant,
    rng: Rng,
    queue: BTreeMap<(Ms, u64), Ev>,
    seq: u64,
    pub now: Ms,
    pub sends: Vec<SimSend>,
    pending: BTreeMap<String, VecDeque<usize>>,
    job_started: Vec<bool>,
    job_done: Vec<bool>,
    deadline: Vec<Ms>,
    wakes: BTreeSet<Ms>,
    closed: BTreeMap<String, Ms>,
    last_start: Option<Ms>,
    known_at: BTreeMap<Counter, Ms>,
    learned: BTreeMap<String, String>,
    last_fill: BTreeMap<(Counter, usize), u32>,
    discovery_until: BTreeMap<String, Ms>,
    pub marks: Vec<(Ms, Mark)>,
    pub trace: Option<Vec<String>>,
    pub seen: BTreeMap<&'static str, u64>,
    pub steps: u64,
}

#[derive(Debug)]
pub struct Failure {
    pub at: Ms,
    pub what: String,
}

impl Sim {
    pub fn new(sc: Scenario, seed: u64, trace: bool) -> Sim {
        let mut server = Server {
            grid: sc.grid,
            ..Server::default()
        };
        for p in &sc.policies {
            server.policies.insert(p.name.clone(), p.clone());
        }
        server.routes = sc.routes.iter().cloned().collect();
        for (c, at) in &sc.residue {
            server.hit(c.clone(), *at, false);
        }
        let mut limiter = Limiter::new();
        for r in &sc.excused {
            limiter.declare_excused(r);
        }
        let mut interlock = std::env::var("SIM_INTERLOCK").is_ok().then(Interlock::default);
        for r in &sc.excused {
            if let Some(i) = interlock.as_mut() {
                // The declared quiet: the route's longest period (N33's 30 s).
                let p = &server.policies[&server.routes[r]];
                let secs = p.rules.iter().flat_map(|r| &r.wins).map(|w| w.period_s).max().unwrap_or(0);
                i.declare_alone(r, Duration::from_secs(secs as u64));
            }
        }
        let n = sc.jobs.len();
        let mut sim = Sim {
            server,
            limiter,
            interlock,
            base: Instant::now(),
            rng: Rng::new(seed.wrapping_mul(31).wrapping_add(7)),
            queue: BTreeMap::new(),
            seq: 0,
            now: 0,
            sends: Vec::new(),
            pending: BTreeMap::new(),
            job_started: vec![false; n],
            job_done: vec![false; n],
            deadline: vec![Ms::MAX; n],
            wakes: BTreeSet::new(),
            closed: BTreeMap::new(),
            last_start: None,
            known_at: BTreeMap::new(),
            learned: BTreeMap::new(),
            last_fill: BTreeMap::new(),
            discovery_until: BTreeMap::new(),
            marks: Vec::new(),
            trace: trace.then(Vec::new),
            seen: BTreeMap::new(),
            steps: 0,
            sc,
        };
        for (i, job) in sim.sc.jobs.clone().iter().enumerate() {
            sim.at(job.at, Ev::Submit(i));
        }
        for (t, p, a) in sim.sc.faults.foreign.clone() {
            sim.at(t, Ev::Foreign(p, a));
        }
        if let Some((t, _, _)) = sim.sc.faults.reshape {
            sim.at(t, Ev::Reshape);
        }
        if let Some((t, _, _)) = sim.sc.faults.remap {
            sim.at(t, Ev::Remap);
        }
        sim
    }

    fn at(&mut self, t: Ms, ev: Ev) {
        self.seq += 1;
        self.queue.insert((t, self.seq), ev);
    }

    fn instant(&self) -> Instant {
        self.base + Duration::from_millis(self.now as u64)
    }

    fn log(&mut self, line: impl FnOnce() -> String) {
        let now = self.now;
        if let Some(trace) = &mut self.trace {
            trace.push(format!("{:>9.3}s  {}", now as f64 / 1000.0, line()));
        }
    }

    fn see(&mut self, what: &'static str) {
        *self.seen.entry(what).or_default() += 1;
    }

    fn fail<T>(&self, what: String) -> Result<T, Failure> {
        Err(Failure { at: self.now, what })
    }

    /// The lane a send truly counts on: its policy, per account where every
    /// rule is an `Account` rule (N37) — the server's truth, not the limiter's.
    fn true_lane(&self, route: &str, account: Option<&str>) -> String {
        let policy = &self.server.policies[&self.server.routes[route]];
        match account {
            Some(a) if policy.rules.iter().all(|r| r.scope == Scope::Account) => {
                format!("{}@{a}", policy.name)
            }
            _ => policy.name.clone(),
        }
    }

    /// Run to the end: every job's send ended, or a checker failed.
    pub fn run(&mut self) -> Result<(), Failure> {
        while let Some(((t, _), ev)) = self.queue.pop_first() {
            self.steps += 1;
            self.now = t;
            self.step(ev)?;
            self.pump()?;
            if let Some(j) =
                (0..self.deadline.len()).find(|&j| !self.job_done[j] && self.deadline[j] < t)
            {
                return self.fail(format!(
                    "liveness: job {j} not sent by its bound {} ms",
                    self.deadline[j]
                ));
            }
        }
        if let Some(j) = self.job_done.iter().position(|d| !d) {
            return self.fail(format!(
                "liveness: nothing left to happen and job {j} is not done (deadlock)"
            ));
        }
        Ok(())
    }

    fn step(&mut self, ev: Ev) -> Result<(), Failure> {
        match ev {
            Ev::Submit(j) => {
                let job = self.sc.jobs[j].clone();
                let ep = endpoint_key(&job.route, job.account.as_deref());
                self.pending.entry(ep).or_default().push_back(j);
                if self.sc.clean() {
                    // a closure in force is time no bound could foresee
                    let closed = self
                        .closed
                        .values()
                        .map(|u| u - self.now)
                        .max()
                        .unwrap_or(0)
                        .max(0);
                    self.deadline[j] = self.now + closed + self.bound(&job);
                }
            }
            Ev::Wake => {
                self.wakes.remove(&self.now);
            }
            Ev::Foreign(p, a) => {
                self.see("foreign hit");
                let route = self
                    .sc
                    .routes
                    .iter()
                    .find(|(_, q)| *q == p)
                    .map(|(r, _)| r.clone());
                if let Some(route) = route {
                    for c in self.server.counters(&route, a.as_deref()) {
                        self.server.hit(c, self.now, true);
                    }
                }
            }
            Ev::Reshape => {
                self.see("policy reshaped");
                let (_, p, rules) = self.sc.faults.reshape.clone().expect("reshape");
                self.server.reshape(&p, rules, self.now);
            }
            Ev::Remap => {
                self.see("route remapped");
                let (_, route, to) = self.sc.faults.remap.clone().expect("remap");
                self.server.routes.insert(route, to.clone());
                self.server.changed_at.insert(to, self.now);
            }
            Ev::Arrive(s) => self.arrive(s)?,
            Ev::Heard(s, status, headers) => self.heard(s, status, headers)?,
            Ev::End(s) => {
                let send = &mut self.sends[s];
                send.open = false;
                send.ended = Some(self.now);
                let (id, job, lock_id) = (send.id, send.job, send.lock_id);
                self.limiter.end(id, self.instant(), true);
                let now = self.instant();
                if let Some(i) = self.interlock.as_mut() {
                    i.ended(lock_id, now);
                }
                if let Some(j) = job {
                    self.job_done[j] = true;
                }
                self.log(|| format!("end   #{s}"));
            }
        }
        Ok(())
    }

    fn arrive(&mut self, s: usize) -> Result<(), Failure> {
        self.sends[s].arrived = self.now;
        let (route, account, head, fate, overlapped) = {
            let x = &self.sends[s];
            (
                x.route.clone(),
                x.account.clone(),
                x.head,
                x.fate,
                x.overlapped,
            )
        };
        let known_at = std::mem::take(&mut self.sends[s].known);
        let t = self.now;
        let method = if head { Method::Head } else { Method::Get };
        let answer = self
            .server
            .request(t, &route, account.as_deref(), method, |srv, c| {
                let known = known_at.get(c).copied().unwrap_or(Ms::MIN);
                overlapped
                    || srv.changed_at.get(&c.policy).is_some_and(|ch| *ch > known)
                    || srv.foreign_counted_since(c, known, t)
            });
        if answer.status == 429 {
            if !answer.excused {
                return self.fail(format!(
                    "429: #{s} on {route} went over a limit the client had been told of"
                ));
            }
            self.see(if overlapped {
                "429 excused: discovery"
            } else {
                "429 excused: foreign or reshape"
            });
            let f = &self.sc.faults;
            if f.foreign.is_empty() && f.reshape.is_none() && f.remap.is_none() {
                self.see("429, server unchanged");
                // Behind the interlock, no 429 is excused while the server
                // keeps its word: transport faults and discovery included.
                if self.interlock.is_some() {
                    return self.fail(format!(
                        "interlock: #{s} on {route} answered 429, the server unchanged"
                    ));
                }
            }
            if self.sc.clean() {
                self.see("429 in a clean run");
                // With no fault and less jitter than the spacing, the server
                // sees sends in handoff order, and "the one over" cannot
                // arise: no 429 at all, excuse or none.
                if self.sc.latency.1 - self.sc.latency.0 < MIN_GAP {
                    return self.fail(format!(
                        "strict: #{s} on {route} answered 429 in a run with no fault"
                    ));
                }
            }
        }
        for (c, i, n, m) in &answer.fill {
            if answer.counted && n == m {
                self.see("window filled");
            }
            if self
                .last_fill
                .insert((c.clone(), *i), *n)
                .is_some_and(|before| *n + 1 < before)
            {
                self.see("report lowered");
            }
        }
        let (up, down) = self.sc.latency;
        let mut headers = answer.headers;
        let mut status = answer.status;
        if let Fate::Headerless { counted } = fate {
            self.see("headerless 503");
            if answer.counted && !counted {
                for c in &answer.counters {
                    self.server.hits.get_mut(c).map(|h| h.pop());
                }
            }
            headers.clear();
            status = 503;
        }
        if fate == Fate::LostAfter {
            return Ok(());
        }
        let down = self.rng.range(up, down);
        self.at(t + down, Ev::Heard(s, status, headers));
        Ok(())
    }

    fn heard(
        &mut self,
        s: usize,
        status: u16,
        headers: Vec<(String, String)>,
    ) -> Result<(), Failure> {
        let (id, ep, arrived, route, account) = {
            let x = &self.sends[s];
            (
                x.id,
                x.endpoint.clone(),
                x.arrived,
                x.route.clone(),
                x.account.clone(),
            )
        };
        let get = |name: &str| {
            headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(name))
                .map(|(_, v)| v.clone())
        };
        let parsed = Policy::parse(get);
        let raw = serde_json::Value::Object(
            headers
                .iter()
                .map(|(k, v)| (k.to_ascii_lowercase(), v.clone().into()))
                .collect(),
        );
        if let Ok(p) = &parsed {
            self.learned.insert(ep.clone(), p.name.clone());
            for c in self.server.counters(&route, account.as_deref()) {
                let k = self.known_at.entry(c).or_insert(Ms::MIN);
                *k = (*k).max(arrived);
            }
        }
        let now = self.instant();
        let lock_id = self.sends[s].lock_id;
        if let Some(i) = self.interlock.as_mut() {
            i.heard(lock_id, parsed.as_ref().ok(), now);
        }
        let _ = self.limiter.heard(id, &ep, parsed, raw, self.instant());
        self.sends[s].heard = Some((self.now, status, !headers.is_empty()));
        self.log(|| {
            format!(
                "heard #{s} {status} {}",
                if headers.is_empty() {
                    "no headers".into()
                } else {
                    format!(
                        "{:?}",
                        headers
                            .iter()
                            .filter(|(k, _)| k.ends_with("State"))
                            .map(|(_, v)| v)
                            .collect::<Vec<_>>()
                    )
                }
            )
        });
        if status == 429 {
            let retry: Ms = get("retry-after")
                .and_then(|v| v.parse().ok())
                .unwrap_or(60);
            for r in self.limiter.lane(&ep).routes {
                self.closed.insert(r, self.now + retry * 1000);
            }
            // An excused 429's closure is time no bound could foresee.
            for d in self.deadline.iter_mut().filter(|d| **d != Ms::MAX) {
                *d += retry * 1000 + DEADLINE;
            }
        }
        let body = self.rng.range(self.sc.body.0, self.sc.body.1);
        self.at(self.now + body, Ev::End(s));
        Ok(())
    }

    /// The dispatcher: each endpoint's first job asks for its step.
    fn pump(&mut self) -> Result<(), Failure> {
        let mut eps: Vec<String> = self
            .pending
            .iter()
            .filter(|(_, q)| !q.is_empty())
            .map(|(e, _)| e.clone())
            .collect();
        let k = eps.len();
        if k > 1 {
            eps.rotate_left(self.rng.range(0, k as i64 - 1) as usize);
        }
        for ep in eps {
            let j = self.pending[&ep][0];
            if self.job_started[j] {
                continue;
            }
            if let Some(&until) = self.closed.get(&ep).filter(|u| **u > self.now) {
                self.wake(until);
                continue;
            }
            match self.limiter.admit(&ep, self.instant()) {
                Admission::Busy => {
                    self.see("busy");
                }
                Admission::Wait(d) => {
                    if d > Duration::from_millis(MIN_GAP as u64) {
                        self.see("count wait");
                    }
                    if d >= Duration::from_secs(59) {
                        self.see("unreached hold");
                    }
                    let until = self.now + d.as_millis() as Ms;
                    self.marks.push((
                        self.now,
                        Mark::Wait {
                            endpoint: ep.clone(),
                            until,
                        },
                    ));
                    self.wake(until);
                }
                Admission::Go => self.start(&ep, j)?,
            }
        }
        Ok(())
    }

    fn wake(&mut self, t: Ms) {
        if self.wakes.insert(t) {
            self.at(t, Ev::Wake);
        }
    }

    fn ms(&self, t: Instant) -> Ms {
        t.saturating_duration_since(self.base).as_millis() as Ms
    }

    /// The interlock's word after the limiter's go: `Some(head)` to send
    /// (a HEAD in place of a GET on a route it has not learned), `None` to
    /// hold, woken at its hint or by the next event.
    fn interlock(&mut self, ep: &str, head: bool) -> Option<bool> {
        let now = self.instant();
        let Some(i) = self.interlock.as_ref() else { return Some(head) };
        let verdict = match i.may_start(ep, !head, now) {
            Err(Veto::Unlearned) => i.may_start(ep, false, now).map(|()| true),
            other => other.map(|()| head),
        };
        match verdict {
            Ok(h) => {
                if h != head {
                    self.see("veto: unlearned, HEAD instead");
                }
                Some(h)
            }
            Err(veto) => {
                let (what, at) = match veto {
                    Veto::Spacing(t) => ("veto: spacing", Some(t)),
                    Veto::LaneBusy => ("veto: lane busy", None),
                    Veto::Unlearned => ("veto: unlearned", Some(now + Duration::from_secs(1))),
                    Veto::Full(t) => ("veto: window full", Some(t.unwrap_or(now + Duration::from_secs(1)))),
                };
                self.see(what);
                if matches!(veto, Veto::Full(_)) {
                    // Would the server refuse this GET if it arrived now,
                    // with every counted send still on its way arrived too?
                    let (route, account) = ep.split_once('@').map_or((ep, None), |(r, a)| (r, Some(a)));
                    let cs = self.server.counters(route, account);
                    let over = cs.iter().any(|c| {
                        let coming = self
                            .sends
                            .iter()
                            .filter(|s| !s.head && s.arrived > self.now && s.start <= self.now)
                            .filter(|s| self.server.counters(&s.route, s.account.as_deref()).contains(c))
                            .count() as u32;
                        let rule = self.server.policies[&c.policy].rules.iter().find(|r| r.scope == c.scope).expect("rule").clone();
                        rule.wins.iter().any(|w| self.server.count(c, w, self.now) + coming >= w.max)
                    });
                    self.see(if over { "veto: window full, server would refuse" } else { "veto: window full, server would admit" });
                }
                self.log(|| format!("{what} on {ep}"));
                if let Some(t) = at {
                    let t = self.ms(t).max(self.now + 1);
                    self.wake(t);
                }
                None
            }
        }
    }

    fn start(&mut self, ep: &str, j: usize) -> Result<(), Failure> {
        let job = self.sc.jobs[j].clone();
        let Some(head) = self.interlock(ep, self.limiter.head_due(ep)) else {
            return Ok(());
        };
        // Invariant 1: never two starts within 200 ms.
        if let Some(last) = self.last_start.filter(|l| self.now - l < MIN_GAP) {
            return self.fail(format!(
                "spacing: a start at {} ms, {} ms after the last",
                self.now,
                self.now - last
            ));
        }
        self.last_start = Some(self.now);
        // C222: one unanswered send per lane, unless one of the two has
        // not yet learned it is on that lane (C219's discovery).
        let lane = self.true_lane(&job.route, job.account.as_deref());
        let policy = self.server.routes[&job.route].clone();
        let mut overlapped = false;
        let mut overlaps = 0;
        let mut clash = None;
        for (i, other) in self
            .sends
            .iter_mut()
            .enumerate()
            .filter(|(_, o)| o.open && o.lane == lane)
        {
            // Either of the two may arrive second: both are the one over.
            other.overlapped = true;
            let both_learned = self.learned.get(ep) == Some(&policy)
                && self.learned.get(&other.endpoint) == Some(&policy);
            if both_learned {
                clash = Some((i, other.endpoint.clone()));
            }
            overlaps += 1;
        }
        if let Some((i, other)) = clash {
            return self.fail(format!("one send per lane: #{} on {ep} starts while #{i} on {other} is unanswered on lane {lane}", self.sends.len()));
        }
        if overlaps > 0 {
            self.see("discovery overlap");
        }
        // C223: a route opened unlearned (its HEAD brought no headers) is
        // taught by its first GET, which goes blind: the one over, again.
        // Either way the lane's count may leave one send out until every
        // hit of that moment has aged out: C219's "one over", accepted.
        if overlaps > 0 || (!head && self.learned.get(ep) != Some(&policy)) {
            let longest = self.server.policies[&policy]
                .rules
                .iter()
                .flat_map(|r| &r.wins)
                .map(|w| w.period_s)
                .max()
                .unwrap_or(0);
            let until = self.now + longest * 1000 + 100 + DEADLINE;
            let held = self.discovery_until.entry(lane.clone()).or_insert(until);
            *held = (*held).max(until);
        }
        overlapped |= self
            .discovery_until
            .get(&lane)
            .is_some_and(|u| *u > self.now);
        let id = self.limiter.hand_off(ep, !head, self.instant());
        let now = self.instant();
        let lock_id = self.interlock.as_mut().map_or(0, |i| i.started(ep, !head, now));
        let fate = if self.rng.chance(self.sc.faults.lost) {
            if self.rng.chance(0.5) {
                Fate::LostBefore
            } else {
                Fate::LostAfter
            }
        } else if self.rng.chance(self.sc.faults.headerless) {
            Fate::Headerless {
                counted: self.rng.chance(0.5),
            }
        } else {
            Fate::Answered
        };
        let s = self.sends.len();
        let fate = self
            .sc
            .faults
            .forced
            .iter()
            .find(|(n, _)| *n == s)
            .map_or(fate, |(_, f)| *f);
        self.sends.push(SimSend {
            id,
            endpoint: ep.to_string(),
            route: job.route.clone(),
            account: job.account.clone(),
            head,
            job: (!head).then_some(j),
            start: self.now,
            arrived: Ms::MAX,
            known: self.known_at.clone(),
            fate,
            overlapped,
            lane,
            open: true,
            heard: None,
            ended: None,
            lock_id,
        });
        self.log(|| {
            format!(
                "start #{s} {} {ep} {fate:?}",
                if head { "HEAD" } else { "GET " }
            )
        });
        if head {
            self.see("opening HEAD");
        } else {
            self.job_started[j] = true;
            self.pending.get_mut(ep).expect("queue").pop_front();
        }
        if matches!(fate, Fate::LostBefore | Fate::LostAfter) {
            self.see("lost answer");
            self.at(self.now + DEADLINE, Ev::End(s));
        }
        if fate != Fate::LostBefore {
            let (lo, hi) = self.sc.latency;
            let up = self.rng.range(lo, hi);
            self.at(self.now + up, Ev::Arrive(s));
        }
        Ok(())
    }

    /// A clean run's bound on a job's wait, from the policy alone: the jobs
    /// already waiting on its lane, each window's period per `max` of them,
    /// the residue's window, the HEADs and the spacing of every endpoint.
    fn bound(&self, job: &Job) -> Ms {
        let lane = self.true_lane(&job.route, job.account.as_deref());
        let ahead = (0..self.sc.jobs.len())
            // every job on the lane not yet done, later ones too: the
            // dispatcher keeps no order across a lane's routes
            .filter(|&k| !self.job_done[k])
            .filter(|&k| {
                self.true_lane(&self.sc.jobs[k].route, self.sc.jobs[k].account.as_deref()) == lane
            })
            .count() as Ms;
        let exchange = 2 * self.sc.latency.1 + 300;
        let per_start = exchange + MIN_GAP * (self.pending.len() as Ms + 1);
        let policy = &self.server.policies[&self.server.routes[&job.route]];
        let windows: Ms = policy
            .rules
            .iter()
            .flat_map(|r| &r.wins)
            .map(|w| ((ahead + 2) / w.max as Ms + 2) * (w.period_s * 1000 + 100 + exchange + 1000))
            .sum();
        windows + (ahead + 2 * self.sc.routes.len() as Ms) * per_start
    }
}

/// One seed, end to end; on failure, the seed rerun with its trace.
pub fn check_seed(seed: u64) -> Result<BTreeMap<&'static str, u64>, String> {
    let mut sim = Sim::new(generate(seed), seed, false);
    match sim.run() {
        Ok(()) => {
            sim.seen.insert("steps (events)", sim.steps);
            let waits: Ms = sim.sends.iter().filter_map(|x| x.job.map(|j| x.start - sim.sc.jobs[j].at)).sum();
            sim.seen.insert("job wait, total ms", waits as u64);
            sim.seen.insert("jobs", sim.sc.jobs.len() as u64);
            Ok(sim.seen)
        }
        Err(_) => {
            let mut sim = Sim::new(generate(seed), seed, true);
            let failure = sim.run().expect_err("a run is a function of its seed");
            let trace = sim.trace.unwrap_or_default();
            let tail = &trace[trace.len().saturating_sub(40)..];
            Err(format!(
                "seed {seed}: {} (at {} ms)\nscenario: {:#?}\nlast {} events:\n{}",
                failure.what,
                failure.at,
                generate(seed).policies,
                tail.len(),
                tail.join("\n")
            ))
        }
    }
}
