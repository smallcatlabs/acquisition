//! The limiter judged by a simulation (C33, the spec is tables and a
//! simulation): a seeded world, a driver that makes the choke point's
//! calls in its order, and checkers that read the model
//! ([`crate::model`]) and literals, never the limiter.
//!
//! The driver is the daemon's `Lanes::step` and answer path
//! (`ratelimit/choke.rs`) around one send: `admit`, the ladder's word,
//! `head_due`, `hand_off`; `heard` when its headers come; the ladder's
//! answer and `end` when its exchange does. The ladder here is the least
//! a 429 needs: its lane closed for the `Retry-After` it asked, and its
//! job re-queued twice (C26, a 429's fate). A closure names the routes on
//! the lane at the answer, and is over any lane holding one of them at a
//! start (`Limiter::lane`), as the daemon's is (C216).
//!
//! The checkers, each a failure with its seed:
//!
//! - **spacing**: no start within 200 ms of another (invariant 1; C222,
//!   a send's start).
//! - **one send a lane**: no start while a send that counts on one of the
//!   same server counters is unanswered, unless one of the two routes had
//!   heard no report naming its policy (C222; C219, the discovery).
//! - **refused**: no 429 but one the limiter could not have foreseen: a
//!   foreign hit, a reshape or a remap after the last report it had heard
//!   when the send started, or the one over C219 names. A world with no
//!   fault and less jitter than the spacing excuses nothing.
//! - **headers**: the limiter's word on each answer's headers is the
//!   model's: a report taken, one naming another policy than its route
//!   was on named as that, none at all unusable but on a route declared
//!   to have no policy (C32, declared route knowledge).
//! - **unfinished**, **stuck**: every job ends by a deadline computed
//!   from the world, and an empty queue with a job waiting fails, as a
//!   wait of no time does.
//!
//! Time is whole milliseconds; the one instant read is the origin the
//! limiter's `Instant`s are offsets from, which no trace shows. Every
//! random choice is the seeded generator's ([`Rng`]), so a seed's run is
//! its trace (`seeds::a_seed_run_twice_gives_one_trace`).
//!
//! `SIM_SEED=<n>` runs one seed and prints its trace; `SIM_SEEDS` and
//! `SIM_FROM` set a batch's size and first seed (`seeds.rs`).

mod generate;
mod seeds;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};

use acquisition_pacing::{
    Admission, Limiter, Policy, PolicyObservationError, SendId, endpoint_key,
};

use crate::model::{Answer, CounterId, Method, Ms, Request, Rule, Server, World};
use crate::timeline;

/// Invariant 1's spacing as a number, never the limiter's constant.
const SPACING_MS: Ms = 200;
/// A send with no answer is cut at its deadline (C161): 60 s.
const CUT_MS: Ms = 60_000;
/// C26: a GET's 429 re-queues its job twice, and the third fails it.
const RETRIES: u32 = 2;
/// C219's hold of a lane no report has reached, as a number.
const HOLD_MS: Ms = 60_000;

/// splitmix64: the run's only randomness.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number from `lo` to `hi`, both included.
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }

    pub fn percent(&mut self, p: i64) -> bool {
        self.range(1, 100) <= p
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[self.range(0, from.len() as i64 - 1) as usize]
    }
}

/// What becomes of one send on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    Answered,
    /// N35: a 503 with no header in the answer's place; the server
    /// counted the request, or never saw it.
    Bare {
        counted: bool,
    },
    /// No answer comes, and the send is cut at its deadline; the server
    /// counted the request, or never saw it.
    Lost {
        counted: bool,
    },
}

#[derive(Clone, Debug, Default)]
pub struct Faults {
    /// The percent of sends a bare 503 answers, and of sends none does.
    pub bare: i64,
    pub lost: i64,
    /// N24: someone else's hits; one before time 0 is there at the start.
    pub foreign: Vec<(Ms, CounterId)>,
    /// N9: a policy's rules changed, and a route moved to another policy.
    pub reshape: Option<(Ms, String, Vec<Rule>)>,
    pub remap: Option<(Ms, String, String)>,
    /// A scripted run's fates, by send number.
    pub fates: Vec<(usize, Fate)>,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub at: Ms,
    pub route: String,
    pub account: Option<String>,
    /// The token endpoint's POST: never a HEAD's turn.
    pub post: bool,
}

#[derive(Clone, Debug)]
pub struct Scenario {
    pub world: World,
    /// N24: an earlier session's hits, each under its windows' limits.
    pub residue: Vec<(Ms, CounterId)>,
    /// The daemon's route table: the routes sent no HEAD first (C223)
    /// and those declared policyless (C32).
    pub excused: Vec<String>,
    pub policyless: Vec<String>,
    pub jobs: Vec<Job>,
    /// Latency to the server and back, and a body's length, each from
    /// its least to its most.
    pub up: (Ms, Ms),
    pub down: (Ms, Ms),
    pub body: (Ms, Ms),
    pub faults: Faults,
}

impl Scenario {
    fn clean(&self) -> bool {
        let f = &self.faults;
        f.bare == 0
            && f.lost == 0
            && f.foreign.is_empty()
            && f.reshape.is_none()
            && f.remap.is_none()
            && f.fates.is_empty()
    }

    /// No fault, and sends reach the server in the order they started:
    /// nothing excuses a refusal.
    fn strict(&self) -> bool {
        self.clean() && self.up.1 - self.up.0 < SPACING_MS
    }
}

/// One send, as the checkers record it.
pub struct Sent {
    id: SendId,
    pub endpoint: String,
    route: String,
    account: Option<String>,
    pub head: bool,
    post: bool,
    pub job: usize,
    pub start: Ms,
    fate: Fate,
    /// When this send started: for each counter, the arrival of the
    /// request whose report was the last the limiter had heard.
    known: BTreeMap<CounterId, Ms>,
    /// When this send started, the policy its endpoint's last report had
    /// named.
    taught: Option<String>,
    /// It may be the one over C219 names: its endpoint had heard no
    /// report naming its policy, or a send its counter's count may leave
    /// out was not yet covered by a report.
    one_over: bool,
    /// The counters the server counted it on, and when it arrived.
    counters: Vec<CounterId>,
    arrived: Option<Ms>,
    /// When its headers came, its status, and whether a report came.
    pub heard: Option<(Ms, u16, bool)>,
    retry_after: Ms,
    pub ended: Option<Ms>,
}

enum Ev {
    Submit(usize),
    Arrive(usize),
    Heard(usize, Answer),
    End(usize),
    Wake,
    Foreign(usize),
    Reshape,
    Remap,
}

#[derive(Debug)]
pub struct Failure {
    pub at: Ms,
    pub what: String,
}

pub struct Sim {
    pub sc: Scenario,
    pub server: Server,
    limiter: Limiter,
    origin: Instant,
    rng: Rng,
    queue: BTreeMap<(Ms, u64), Ev>,
    seq: u64,
    now: Ms,
    wakes: BTreeSet<Ms>,
    pub sends: Vec<Sent>,
    /// Each endpoint's jobs not yet sent, oldest first.
    waiting: BTreeMap<String, VecDeque<usize>>,
    tries: Vec<u32>,
    done: Vec<bool>,
    due: Vec<Ms>,
    /// The ladder's stand-in: the routes on the lane each 429 closed, and
    /// until when.
    closed: Vec<(Vec<String>, Ms)>,
    // The checkers' record of what the limiter was told, kept from the
    // model's answers alone.
    last_start: Option<Ms>,
    /// Each endpoint's last report: the policy it named.
    taught: BTreeMap<String, String>,
    /// Each counter's last report: when its request arrived.
    known: BTreeMap<CounterId, Ms>,
    /// Each counter's sends that its count may leave out (C219).
    left_out: BTreeMap<CounterId, BTreeSet<usize>>,
    /// What the server did that only a later report tells: foreign hits
    /// by counter, reshapes by policy.
    foreign: Vec<(Ms, CounterId)>,
    reshaped: Vec<(Ms, String)>,
    /// Each window in the last report heard: its count, for "a lower
    /// report", and until when it is full, if it is.
    counts: BTreeMap<(CounterId, usize), (u32, Option<Ms>)>,
    /// The states reached and the excuses given, by name.
    pub seen: BTreeMap<&'static str, u64>,
    /// Each wait the limiter asked of an endpoint: from, until.
    pub waits: Vec<(String, Ms, Ms)>,
    pub trace: Option<Vec<String>>,
    pub scope: Option<timeline::Scoped>,
}

/// Each window an answer reports: its rule, its count, its limit and
/// its period, read from the header strings here, apart from the crate's
/// parser.
pub fn windows(answer: &Answer) -> Vec<(String, u32, u32, u32)> {
    let triplets = |raw: &str| -> Vec<Vec<u32>> {
        let numbers = |triplet: &str| triplet.split(':').filter_map(|n| n.parse().ok()).collect();
        raw.split(',').map(numbers).collect()
    };
    let mut out = Vec::new();
    for rule in answer.header("X-Rate-Limit-Rules").unwrap_or("").split(',') {
        let limits = answer.header(&format!("X-Rate-Limit-{rule}"));
        let state = answer.header(&format!("X-Rate-Limit-{rule}-State"));
        let (Some(limits), Some(state)) = (limits, state) else {
            continue;
        };
        for (limit, state) in triplets(limits).iter().zip(triplets(state)) {
            if let (&[max, period, _], &[hits, _, _]) = (&limit[..], &state[..]) {
                out.push((rule.to_string(), hits, max, period));
            }
        }
    }
    out
}

impl Sim {
    pub fn new(sc: Scenario, seed: u64, trace: bool) -> Sim {
        let mut server = Server::new(sc.world.clone());
        let mut limiter = Limiter::new();
        for route in &sc.excused {
            limiter.declare_excused(route);
        }
        for route in &sc.policyless {
            limiter.declare_policyless(route);
        }
        // N24: what was on the counters before the client started.
        let mut before: Vec<(Ms, CounterId)> = sc.residue.clone();
        before.extend(sc.faults.foreign.iter().filter(|(t, _)| *t < 0).cloned());
        before.sort();
        for (t, counter) in &before {
            server.foreign_hit(counter, *t);
        }
        let jobs = sc.jobs.len();
        let mut sim = Sim {
            server,
            limiter,
            origin: Instant::now(),
            rng: Rng::new(seed.wrapping_mul(31).wrapping_add(7)),
            queue: BTreeMap::new(),
            seq: 0,
            now: 0,
            wakes: BTreeSet::new(),
            sends: Vec::new(),
            waiting: BTreeMap::new(),
            tries: vec![0; jobs],
            done: vec![false; jobs],
            due: vec![Ms::MAX; jobs],
            closed: Vec::new(),
            last_start: None,
            taught: BTreeMap::new(),
            known: BTreeMap::new(),
            left_out: BTreeMap::new(),
            foreign: before,
            reshaped: Vec::new(),
            counts: BTreeMap::new(),
            seen: BTreeMap::new(),
            waits: Vec::new(),
            trace: trace.then(Vec::new),
            scope: None,
            sc,
        };
        for j in 0..jobs {
            sim.at(sim.sc.jobs[j].at, Ev::Submit(j));
        }
        for (i, (t, _)) in sim.sc.faults.foreign.clone().iter().enumerate() {
            if *t >= 0 {
                sim.at(*t, Ev::Foreign(i));
            }
        }
        if let Some(t) = sim.sc.faults.reshape.as_ref().map(|r| r.0) {
            sim.at(t, Ev::Reshape);
        }
        if let Some(t) = sim.sc.faults.remap.as_ref().map(|r| r.0) {
            sim.at(t, Ev::Remap);
        }
        sim
    }

    fn at(&mut self, t: Ms, ev: Ev) {
        self.seq += 1;
        self.queue.insert((t, self.seq), ev);
    }

    fn wake(&mut self, t: Ms) {
        if self.wakes.insert(t) {
            self.at(t, Ev::Wake);
        }
    }

    fn instant(&self) -> Instant {
        self.origin + Duration::from_millis(self.now as u64)
    }

    fn see(&mut self, what: &'static str) {
        *self.seen.entry(what).or_default() += 1;
    }

    fn log(&mut self, line: impl FnOnce() -> String) {
        let now = self.now;
        if let Some(trace) = &mut self.trace {
            trace.push(format!("{now:>8} ms  {}", line()));
        }
    }

    fn fail<T>(&self, what: String) -> Result<T, Failure> {
        Err(Failure { at: self.now, what })
    }

    /// Run to the end: every job done, or a checker's failure.
    pub fn run(&mut self) -> Result<(), Failure> {
        while let Some(((t, _), ev)) = self.queue.pop_first() {
            timeline::sample(self, t);
            self.now = t;
            self.event(ev)?;
            self.dispatch()?;
            if let Some(j) = (0..self.done.len()).find(|&j| !self.done[j] && self.due[j] < t) {
                return self.fail(format!(
                    "unfinished: job {j} is not done by {} ms, the deadline its world gives it",
                    self.due[j]
                ));
            }
        }
        match self.done.iter().position(|done| !done) {
            Some(j) => self.fail(format!(
                "stuck: nothing is left to happen and job {j} is not done"
            )),
            None => Ok(()),
        }
    }

    fn event(&mut self, ev: Ev) -> Result<(), Failure> {
        match ev {
            Ev::Submit(j) => {
                let job = &self.sc.jobs[j];
                let endpoint = endpoint_key(&job.route, job.account.as_deref());
                self.due[j] = self.now + self.bound(j);
                self.waiting.entry(endpoint).or_default().push_back(j);
            }
            Ev::Wake => {
                self.wakes.remove(&self.now);
            }
            Ev::Foreign(i) => {
                let counter = self.sc.faults.foreign[i].1.clone();
                self.server.foreign_hit(&counter, self.now);
                self.foreign.push((self.now, counter));
                self.see("a foreign hit");
                self.log(|| "foreign hit".to_string());
            }
            Ev::Reshape => {
                let (_, policy, rules) = self.sc.faults.reshape.clone().expect("a reshape");
                self.server.reshape(&policy, rules, self.now);
                self.log(|| format!("reshape {policy}"));
                self.reshaped.push((self.now, policy));
                self.see("a reshape");
            }
            Ev::Remap => {
                let (_, route, to) = self.sc.faults.remap.clone().expect("a remap");
                self.server.remap(&route, &to, self.now);
                self.log(|| format!("remap {route} to {to}"));
                self.see("a remap");
            }
            Ev::Arrive(s) => self.arrive(s)?,
            Ev::Heard(s, answer) => self.heard(s, answer)?,
            Ev::End(s) => self.end(s),
        }
        Ok(())
    }

    /// The dispatcher's pass: each endpoint's oldest job takes the step
    /// (`Lanes::step`), the oldest job first.
    fn dispatch(&mut self) -> Result<(), Failure> {
        let mut heads: Vec<(usize, String)> = self
            .waiting
            .iter()
            .filter_map(|(endpoint, jobs)| Some((*jobs.front()?, endpoint.clone())))
            .collect();
        heads.sort();
        for (j, endpoint) in heads {
            match self.limiter.admit(&endpoint, self.instant()) {
                Admission::Busy => self.see("a busy lane"),
                Admission::Wait(wait) => {
                    let wait = wait.as_nanos().div_ceil(1_000_000) as Ms;
                    if wait == 0 {
                        return self.fail(format!(
                            "stuck: the limiter asks {endpoint} to wait no time, and nothing would ever start it"
                        ));
                    }
                    if wait > SPACING_MS {
                        // A lane no report has reached holds for nothing
                        // but its minute; any other waits for its count.
                        let reached = self.taught.contains_key(&endpoint);
                        self.see(if reached { "a wait" } else { "the 60 s hold" });
                    }
                    self.waits.push((endpoint, self.now, self.now + wait));
                    self.wake(self.now + wait);
                }
                Admission::Go => match self.closed_until(&endpoint) {
                    Some(until) if until > self.now => self.wake(until),
                    _ => self.start(&endpoint, j)?,
                },
            }
        }
        Ok(())
    }

    /// When the last closure over `endpoint`'s lane, as it is now, ends.
    fn closed_until(&self, endpoint: &str) -> Option<Ms> {
        let lane = self.limiter.lane(endpoint).routes;
        let over = |routes: &[String]| routes.iter().any(|route| lane.contains(route));
        let ends = self.closed.iter().filter(|(routes, _)| over(routes));
        ends.map(|(_, until)| *until).max()
    }

    /// Whether `endpoint`'s last report named the policy the server has
    /// its route under now, by the counters a send on it counts on.
    fn is_taught(&self, endpoint: &str, counters: &[CounterId]) -> bool {
        let named = self.taught.get(endpoint);
        named.is_some_and(|policy| counters.iter().all(|c| c.policy == *policy))
    }

    fn start(&mut self, endpoint: &str, j: usize) -> Result<(), Failure> {
        let job = self.sc.jobs[j].clone();
        let head = !job.post && self.limiter.head_due(endpoint);
        let s = self.sends.len();
        // Spacing: invariant 1.
        if let Some(last) = self.last_start.filter(|last| self.now - last < SPACING_MS) {
            return self.fail(format!(
                "spacing: #{s} on {endpoint} starts {} ms after the last start",
                self.now - last
            ));
        }
        self.last_start = Some(self.now);
        // One send a lane: the lane is the server's counters.
        let mine = self.server.counters(&job.route, job.account.as_deref());
        let taught = self.is_taught(endpoint, &mine);
        let mut one_over = !taught;
        if !taught && !head {
            for c in &mine {
                self.left_out.entry(c.clone()).or_default().insert(s);
            }
        }
        let open = |(o, other): (usize, &Sent)| {
            let account = other.account.as_deref();
            let theirs = self.server.counters(&other.route, account);
            other
                .ended
                .is_none()
                .then(|| (o, other.endpoint.clone(), theirs))
        };
        let open: Vec<_> = self.sends.iter().enumerate().filter_map(open).collect();
        for (o, other, theirs) in open {
            let shared: Vec<&CounterId> = mine.iter().filter(|c| theirs.contains(c)).collect();
            if shared.is_empty() {
                continue;
            }
            if other == endpoint || (taught && self.is_taught(&other, &theirs)) {
                return self.fail(format!(
                    "one send a lane: #{s} on {endpoint} starts while #{o} on {other} is unanswered, and both count on {} {} of {}",
                    shared[0].policy, shared[0].rule, shared[0].key
                ));
            }
            // C219: the discovery. Either send's report may leave the
            // other out.
            for c in shared {
                self.left_out.entry(c.clone()).or_default().extend([o, s]);
            }
            self.sends[o].one_over = true;
            one_over = true;
            self.see("an overlap at discovery");
        }
        one_over |= mine.iter().any(|c| self.left_out.contains_key(c));
        if !head && mine.len() > 1 && mine.iter().any(|c| self.another_is_full(c)) {
            self.see("another account's window full on a mixed policy");
        }
        let id = self.limiter.hand_off(endpoint, !head, self.instant());
        let fate = match self.sc.faults.fates.iter().find(|(n, _)| *n == s) {
            Some((_, fate)) => *fate,
            None if self.rng.percent(self.sc.faults.lost) => Fate::Lost {
                counted: self.rng.percent(50),
            },
            None if self.rng.percent(self.sc.faults.bare) => Fate::Bare {
                counted: self.rng.percent(50),
            },
            None => Fate::Answered,
        };
        if head {
            self.see("an opening HEAD");
        } else {
            self.waiting
                .get_mut(endpoint)
                .expect("its queue")
                .pop_front();
        }
        self.log(|| {
            let method = if head { "HEAD" } else { "GET" };
            format!("start #{s} {method} {endpoint} {fate:?}")
        });
        let up = self.rng.range(self.sc.up.0, self.sc.up.1);
        match fate {
            Fate::Lost { counted } => {
                self.see("a lost answer");
                self.at(self.now + CUT_MS, Ev::End(s));
                if counted {
                    self.at(self.now + up, Ev::Arrive(s));
                }
            }
            Fate::Bare { counted: false } => {
                let down = self.rng.range(self.sc.down.0, self.sc.down.1);
                let bare = Answer {
                    status: 503,
                    headers: Vec::new(),
                };
                self.at(self.now + up + down, Ev::Heard(s, bare));
            }
            _ => self.at(self.now + up, Ev::Arrive(s)),
        }
        self.sends.push(Sent {
            id,
            endpoint: endpoint.to_string(),
            route: job.route,
            account: job.account,
            head,
            post: job.post,
            job: j,
            start: self.now,
            fate,
            known: self.known.clone(),
            taught: self.taught.get(endpoint).cloned(),
            one_over,
            counters: Vec::new(),
            arrived: None,
            heard: None,
            retry_after: 0,
            ended: None,
        });
        Ok(())
    }

    /// Whether the last report heard of another key's counter of `mine`'s
    /// rule showed a window full, its period not yet over.
    fn another_is_full(&self, mine: &CounterId) -> bool {
        self.counts.iter().any(|((c, _), (_, full))| {
            let other = c.policy == mine.policy && c.rule == mine.rule && c.key != mine.key;
            other && full.is_some_and(|until| until > self.now)
        })
    }

    /// The request reaches the server, and the model answers it.
    fn arrive(&mut self, s: usize) -> Result<(), Failure> {
        let sent = &self.sends[s];
        let method = match (sent.head, sent.post) {
            (true, _) => Method::Head,
            (_, true) => Method::Post,
            _ => Method::Get,
        };
        let (route, account) = (sent.route.clone(), sent.account.clone());
        let counters = self.server.counters(&route, account.as_deref());
        let answer = self.server.request(Request {
            method,
            route: &route,
            account: account.as_deref(),
            at: self.now,
        });
        // N9: its route moved since its endpoint's last report, so it
        // counts where nothing was told of it, beside whatever is out.
        let named = self.sends[s].taught.as_ref();
        let moved = named.is_some_and(|policy| counters.iter().any(|c| c.policy != *policy));
        if moved {
            for o in 0..self.sends.len() {
                let other = &self.sends[o];
                let theirs = self.server.counters(&other.route, other.account.as_deref());
                if other.ended.is_none() && theirs.iter().any(|c| counters.contains(c)) {
                    for c in theirs.iter().filter(|c| counters.contains(c)) {
                        self.left_out.entry(c.clone()).or_default().extend([o, s]);
                    }
                    self.sends[o].one_over = true;
                }
            }
        }
        if answer.status == 429 {
            self.refused(s, &counters, moved)?;
        } else if !self.sends[s].head
            && windows(&answer).iter().any(|(_, hits, max, _)| hits == max)
        {
            self.see("a window filled");
        }
        let sent = &mut self.sends[s];
        sent.counters = counters;
        sent.arrived = Some(self.now);
        let fate = sent.fate;
        self.log(|| format!("arrive #{s}: the server answers {}", answer.status));
        let down = self.rng.range(self.sc.down.0, self.sc.down.1);
        match fate {
            Fate::Answered => self.at(self.now + down, Ev::Heard(s, answer)),
            Fate::Bare { .. } => {
                let bare = Answer {
                    status: 503,
                    headers: Vec::new(),
                };
                self.at(self.now + down, Ev::Heard(s, bare));
            }
            Fate::Lost { .. } => {}
        }
        Ok(())
    }

    /// A 429: excused only by what the limiter could not have known when
    /// the send started.
    fn refused(&mut self, s: usize, counters: &[CounterId], moved: bool) -> Result<(), Failure> {
        let sent = &self.sends[s];
        let since = |c: &CounterId| sent.known.get(c).copied().unwrap_or(Ms::MIN);
        let foreign = |(t, c): &(Ms, CounterId)| counters.contains(c) && *t > since(c);
        let reshaped = |(t, policy): &(Ms, String)| {
            let after = |c: &CounterId| c.policy == *policy && *t > since(c);
            counters.iter().any(after)
        };
        let excuse = if self.sc.strict() {
            None
        } else if moved {
            Some("excused: a remap")
        } else if self.foreign.iter().any(foreign) {
            Some("excused: a foreign hit")
        } else if self.reshaped.iter().any(reshaped) {
            Some("excused: a reshape")
        } else if sent.one_over {
            Some("excused: the one over")
        } else {
            None
        };
        match excuse {
            Some(excuse) => {
                self.see(excuse);
                self.log(|| format!("#{s} is refused, {excuse}"));
                Ok(())
            }
            None => self.fail(format!(
                "refused: #{s} on {} is answered 429, and nothing had changed on its counters since the last report the limiter heard before it started",
                sent.endpoint
            )),
        }
    }

    /// The send's headers come (`ChokePoint::observe`).
    fn heard(&mut self, s: usize, answer: Answer) -> Result<(), Failure> {
        let sent = &self.sends[s];
        let (id, endpoint) = (sent.id, sent.endpoint.clone());
        let arrived = sent.arrived;
        let policy = answer.header("X-Rate-Limit-Policy").map(str::to_string);
        let before = self.taught.get(&endpoint).cloned();
        let declared = self.sc.policyless.contains(&sent.route);
        if let (Some(policy), Some(arrived)) = (&policy, arrived) {
            // The checkers' record of the report.
            self.taught.insert(endpoint.clone(), policy.clone());
            let counters = sent.counters.clone();
            let reports = windows(&answer);
            for counter in &counters {
                let known = self.known.entry(counter.clone()).or_insert(Ms::MIN);
                *known = (*known).max(arrived);
                // The sends its count may have left out are in it once a
                // report of a request that started and arrived after each
                // of them is heard.
                let covered = |&o: &usize| {
                    let other = &self.sends[o];
                    let never = matches!(
                        other.fate,
                        Fate::Bare { counted: false } | Fate::Lost { counted: false }
                    );
                    o <= s && (never || other.arrived.is_some_and(|at| at <= arrived))
                };
                if self
                    .left_out
                    .get(counter)
                    .is_some_and(|set| set.iter().all(covered))
                {
                    self.left_out.remove(counter);
                }
                let rule: Vec<_> = reports
                    .iter()
                    .filter(|(rule, ..)| *rule == counter.rule)
                    .collect();
                // A window a reshape removed is no longer reported.
                self.counts
                    .retain(|(c, w), _| c != counter || *w < rule.len());
                for (w, (_, hits, max, period)) in rule.into_iter().enumerate() {
                    let full = (hits >= max).then_some(arrived + *period as Ms * 1000);
                    let before = self.counts.insert((counter.clone(), w), (*hits, full));
                    if before.is_some_and(|(before, _)| *hits < before) {
                        self.see("a lower report");
                    }
                }
            }
        } else if !self.sc.policyless.contains(&sent.route) {
            self.see("an answer with no headers");
        }
        let parsed = Policy::parse(|name| answer.header(name).map(str::to_string));
        let raw = answer
            .headers
            .iter()
            .filter(|(name, _)| name.to_ascii_lowercase().starts_with("x-rate-limit-"))
            .map(|(name, value)| (name.to_ascii_lowercase(), value.clone().into()))
            .collect();
        let now = self.instant();
        let taken = self
            .limiter
            .heard(id, &endpoint, parsed, serde_json::Value::Object(raw), now);
        // The limiter's word on the headers is the model's (C219): a
        // report is taken, and one naming another policy than its route
        // was on is named as the mismatch it is; no rate-limit header at
        // all is unusable, but on a route declared to have no policy (C32).
        let said = match &taken {
            Ok(()) => "taken",
            Err(PolicyObservationError::PolicyMismatch { .. }) => "a mismatch",
            Err(PolicyObservationError::Parse(_)) => "unusable",
        };
        let expected = match (&policy, &before) {
            (Some(new), Some(old)) if new != old => "a mismatch",
            (Some(_), _) => "taken",
            (None, None) if declared => "taken",
            (None, _) => "unusable",
        };
        if said != expected {
            return self.fail(format!(
                "headers: the limiter calls #{s}'s on {endpoint} {said} ({taken:?}), and they are {expected}: its route was on {before:?} and its answer names {policy:?}"
            ));
        }
        let retry_after = answer.header("Retry-After").and_then(|v| v.parse().ok());
        let sent = &mut self.sends[s];
        sent.heard = Some((self.now, answer.status, policy.is_some()));
        sent.retry_after = retry_after.unwrap_or(0);
        self.log(|| {
            let state: Vec<String> = windows(&answer)
                .iter()
                .map(|(_, hits, max, _)| format!("{hits}/{max}"))
                .collect();
            format!("heard #{s} {} [{}]", answer.status, state.join(" "))
        });
        let body = self.rng.range(self.sc.body.0, self.sc.body.1);
        self.at(self.now + body, Ev::End(s));
        Ok(())
    }

    /// The exchange ends (`ChokePoint::record_completed`): the ladder
    /// hears the answer, then the limiter the end.
    fn end(&mut self, s: usize) {
        let sent = &self.sends[s];
        let (id, endpoint, j, head) = (sent.id, sent.endpoint.clone(), sent.job, sent.head);
        let refused = matches!(sent.heard, Some((_, 429, _)));
        if refused {
            let until = self.now + sent.retry_after * 1000;
            self.closed
                .push((self.limiter.lane(&endpoint).routes, until));
            // A closure is time no world's deadline foresaw.
            let longer = sent.retry_after * 1000 + self.sc.world.memory_ms.min(self.cycle());
            for due in self.due.iter_mut().filter(|due| **due != Ms::MAX) {
                *due += longer;
            }
        }
        let now = self.instant();
        self.limiter.end(id, now, true);
        self.sends[s].ended = Some(self.now);
        self.log(|| format!("end #{s}"));
        if head {
            return;
        }
        if refused && self.tries[j] < RETRIES {
            self.tries[j] += 1;
            self.waiting.entry(endpoint).or_default().push_front(j);
        } else {
            self.done[j] = true;
        }
    }

    /// The longest one send can hold its lane and its count: its exchange
    /// to the cut, the minute's hold, the longest window and a restriction.
    fn cycle(&self) -> Ms {
        let windows = self.sc.world.policies.values().flatten();
        let windows = windows.flat_map(|rule| &rule.windows);
        let longest = windows.map(|w| w.period_s.max(w.restriction_s)).max();
        CUT_MS + HOLD_MS + 2 * longest.unwrap_or(0) * 1000 + 1000
    }

    /// How long after it is submitted job `j` may take, from its world.
    /// A world with no fault paces by its windows: the jobs that share a
    /// counter with it go a window's limit each period, behind the spacing
    /// of every other start. Any other world owes each job only an end:
    /// its HEAD and its three tries, a cycle each, behind every other job.
    fn bound(&self, j: usize) -> Ms {
        let jobs = self.sc.jobs.len() as Ms;
        if !self.sc.clean() {
            return jobs * 4 * self.cycle();
        }
        let counters = |k: usize| {
            let job = &self.sc.jobs[k];
            self.server.counters(&job.route, job.account.as_deref())
        };
        let mine = counters(j);
        let shares = |&k: &usize| !self.done[k] && counters(k).iter().any(|c| mine.contains(c));
        let ahead = (0..self.sc.jobs.len()).filter(shares).count() as Ms + 1;
        let exchange = self.sc.up.1 + self.sc.down.1 + self.sc.body.1;
        let policy = mine.first().map(|c| c.policy.as_str()).unwrap_or("");
        let rules = self.sc.world.policies.get(policy);
        let windows = rules.into_iter().flatten().flat_map(|rule| &rule.windows);
        let paced: Ms = windows
            .map(|w| (ahead / w.hits as Ms + 2) * (w.period_s * 1000 + 1100 + exchange))
            .sum();
        paced + 2 * ahead * exchange + 2 * jobs * (SPACING_MS + exchange)
    }
}

/// One seed's run: the states it reached, or its failure with the
/// trace's last lines.
pub fn run_seed(seed: u64) -> Result<BTreeMap<&'static str, u64>, String> {
    let mut sim = Sim::new(generate::generate(seed), seed, false);
    let Err(failure) = sim.run() else {
        return Ok(sim.seen);
    };
    // A run is its seed's: the same run again, with its trace.
    let mut sim = Sim::new(generate::generate(seed), seed, true);
    let _ = sim.run();
    let trace = sim.trace.unwrap_or_default();
    let tail = &trace[trace.len().saturating_sub(40)..];
    Err(format!(
        "seed {seed}: {} (at {} ms)\n{}\nits whole trace: SIM_SEED={seed} cargo nextest run -p acquisition-pacing --test main --no-capture one_seed",
        failure.what,
        failure.at,
        tail.join("\n"),
    ))
}
