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
//! job re-queued twice (C26, a 429's fate). A closure is over the lane
//! the limiter names (`Limiter::lane_of`), read at each start, and so
//! over every route on that lane then. The daemon's ladder differs: #601.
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
//! The interlock (#595) is tried in the same worlds by a second pacer
//! ([`Pacer`]). As a veto on the limiter's starts it must leave every
//! checker holding, each job's end among them, and its refusals are
//! counted by its answer and by what the model would have answered the
//! send.
//! Under an adversary the limiter and the ladder are told nothing and
//! the interlock alone decides each start: the spacing and the refusals
//! are judged, and no job is owed its end. An adversary's lane is judged
//! on what the interlock was told, so two sends open on one counter fail
//! unless one of them is the one start the interlock does not hold: a
//! counted send on an endpoint no report had named when it started. A
//! refusal is excused, and counted apart from the limiter's one over,
//! where that send is its cause (itself, or a send beside it) and in
//! four more places, each a line of the interlock's own "What it does
//! not hold" and nothing wider:
//!
//! - a probe on an unlearned endpoint, which the model refuses inside a
//!   restriction (its reading 5) that no report had placed the endpoint
//!   under;
//! - a restriction no state shows: after a reshape of its policy, a 429
//!   whose report has no third field above zero (the model's reading
//!   10) tells its length by `Retry-After` alone, which is the ladder's
//!   (C216) and no adversary has one;
//! - a refusal whose answer never came (N35, or none at all), until a
//!   report of a later request shows what it restricted;
//! - a report its rule 7 dropped: a foreign hit or a reshape that only
//!   the report of an older request told, heard after the held one.
//!
//! Time is whole milliseconds; the one instant read is the origin the
//! limiter's and the interlock's `Instant`s are offsets from, which no
//! trace shows. Every
//! random choice is the seeded generator's ([`Rng`]), so a seed's run is
//! its trace (`seeds::a_seed_run_twice_gives_one_trace`).
//!
//! `SIM_SEED=<n>` runs one seed and prints its trace, under the pacer
//! `SIM_PACER` names (`vetoed`, `eager`, `random`; the limiter with
//! none); `SIM_SEEDS` and `SIM_FROM` set a batch's size and first seed;
//! `SIM_MIXED` generates the mixed-scope worlds of #593 (`seeds.rs`).

mod generate;
mod seeds;

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};

use acquisition_pacing::interlock::{Interlock, Kind, No, Opening, Permit};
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
/// An adversary asks nothing past this: a run it drives ends, whatever
/// the interlock answers.
const HORIZON_MS: Ms = 900_000;
/// The token endpoint's route (N33), which takes no probe (C159).
const TOKEN_ROUTE: &str = "oauth-token";

/// Who asks for each start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pacer {
    /// The limiter, driven as the choke point drives it.
    Limiter,
    /// The limiter, and the interlock a veto on each start it would make.
    Vetoed,
    /// An adversary in the limiter's place: at every event it asks the
    /// interlock to start every endpoint's oldest job, counted, and where
    /// that is refused, as a probe.
    Eager,
    /// An adversary in the limiter's place: at every event and at instants
    /// of its own it asks for a start or two, of either kind, at random.
    Random,
}

impl Pacer {
    fn adversary(self) -> bool {
        matches!(self, Pacer::Eager | Pacer::Random)
    }
}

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
    /// The limiter's id, where the limiter paces, and the interlock's
    /// permit, where it judges.
    id: Option<SendId>,
    permit: Option<Permit>,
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
    /// The same of the report the interlock's rule 7 held: the one whose
    /// request started last.
    kept: BTreeMap<CounterId, Ms>,
    /// When this send started, the policy its endpoint's last report had
    /// named.
    taught: Option<String>,
    /// It may be the one over C219 names: its endpoint had heard no
    /// report naming its policy, or a send its counter's count may leave
    /// out was not yet covered by a report.
    one_over: bool,
    /// Under an adversary: its endpoint had heard no report when it
    /// started. Counted, it is the blind send, the one start the interlock
    /// does not hold (#595); a HEAD, it is a probe the model refuses
    /// inside a restriction no report had placed it under (the model's
    /// reading 5).
    unlearned: bool,
    /// Under an adversary: when it started, the server had refused a send
    /// on one of its counters whose answer never came, and no report
    /// since had shown what that refusal restricted.
    untold: bool,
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
    pub pacer: Pacer,
    limiter: Limiter,
    interlock: Interlock,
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
    /// The ladder's stand-in: each lane a 429 closed, by the limiter's
    /// key for it, and until when. The daemon's ladder differs: #601.
    closed: BTreeMap<String, Ms>,
    // The checkers' record of what the limiter was told, kept from the
    // model's answers alone.
    last_start: Option<Ms>,
    /// Each endpoint's last report: the policy it named.
    taught: BTreeMap<String, String>,
    /// Each counter's last report: when its request arrived.
    known: BTreeMap<CounterId, Ms>,
    /// Each counter's report of the request that started last, as the
    /// interlock's rule 7 holds it: its send, and when it arrived.
    kept: BTreeMap<CounterId, (usize, Ms)>,
    /// Each counter's sends that its count may leave out (C219).
    left_out: BTreeMap<CounterId, BTreeSet<usize>>,
    /// Under an adversary: each counter's last send that the server
    /// refused and whose answer never came (N35, or none at all), until a
    /// report of a later request shows what it restricted.
    untold: BTreeMap<CounterId, usize>,
    /// What the server did that only a later report tells: foreign hits
    /// by counter, reshapes by policy.
    foreign: Vec<(Ms, CounterId)>,
    reshaped: Vec<(Ms, String)>,
    /// Each window's count in the last report heard, for "a lower report".
    counts: BTreeMap<(CounterId, usize), u32>,
    /// The states reached and the excuses given, by name.
    pub seen: BTreeMap<&'static str, u64>,
    /// Each wait the limiter asked of an endpoint: from, until.
    pub waits: Vec<(String, Ms, Ms)>,
    /// The interlock's refusals of a start the limiter would have made:
    /// by its answer, and by whether the model would have refused the send.
    pub vetoes: BTreeMap<(&'static str, bool), u64>,
    /// How long each job that ended took, from its submission.
    pub took: Vec<Ms>,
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

/// The seconds of each restriction an answer's states show: a triplet's
/// third field, where it is above zero.
fn restrictions(answer: &Answer) -> Vec<Ms> {
    let states = answer
        .headers
        .iter()
        .filter(|(name, _)| name.ends_with("-State"));
    let thirds = states
        .flat_map(|(_, value)| value.split(','))
        .filter_map(|triplet| triplet.split(':').nth(2)?.parse::<Ms>().ok());
    thirds.filter(|secs| *secs > 0).collect()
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
        // The same table, as the interlock takes it: a policyless route
        // named last, so that its opening stands.
        let mut declared = vec![(TOKEN_ROUTE, Opening::NoProbe)];
        declared.extend(sc.excused.iter().map(|r| (r.as_str(), Opening::NoProbe)));
        declared.extend(
            sc.policyless
                .iter()
                .map(|r| (r.as_str(), Opening::Policyless)),
        );
        let interlock = Interlock::new(&declared);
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
            pacer: Pacer::Limiter,
            limiter,
            interlock,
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
            closed: BTreeMap::new(),
            last_start: None,
            taught: BTreeMap::new(),
            known: BTreeMap::new(),
            kept: BTreeMap::new(),
            left_out: BTreeMap::new(),
            untold: BTreeMap::new(),
            foreign: before,
            reshaped: Vec::new(),
            counts: BTreeMap::new(),
            seen: BTreeMap::new(),
            waits: Vec::new(),
            vetoes: BTreeMap::new(),
            took: Vec::new(),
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

    /// Run to the end: every job done, or a checker's failure. Under an
    /// adversary the end is an empty queue, and no job is owed one.
    pub fn run(&mut self) -> Result<(), Failure> {
        while let Some(((t, _), ev)) = self.queue.pop_first() {
            timeline::sample(self, t);
            self.now = t;
            self.event(ev)?;
            if self.pacer.adversary() {
                self.adversary()?;
                continue;
            }
            self.dispatch()?;
            if let Some(j) = (0..self.done.len()).find(|&j| !self.done[j] && self.due[j] < t) {
                return self.fail(format!(
                    "unfinished: job {j} is not done by {} ms, the deadline its world gives it",
                    self.due[j]
                ));
            }
        }
        match self.done.iter().position(|done| !done) {
            Some(j) if !self.pacer.adversary() => self.fail(format!(
                "stuck: nothing is left to happen and job {j} is not done"
            )),
            _ => Ok(()),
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
                Admission::Go => match self.closed.get(self.limiter.lane_of(&endpoint)) {
                    Some(&until) if until > self.now => self.wake(until),
                    _ => {
                        let head = !self.sc.jobs[j].post && self.limiter.head_due(&endpoint);
                        let permit = match self.pacer {
                            Pacer::Vetoed => match self.veto(&endpoint, j, head)? {
                                Some(permit) => Some(permit),
                                None => continue,
                            },
                            _ => None,
                        };
                        self.start(&endpoint, j, head, permit)?
                    }
                },
            }
        }
        Ok(())
    }

    /// A limiter's `Instant` as the run's time.
    fn ms(&self, t: Instant) -> Ms {
        t.duration_since(self.origin).as_nanos().div_ceil(1_000_000) as Ms
    }

    /// One ask of the interlock: its check, and its start at the same
    /// instant, which must answer as the check did. A permit, or `None`
    /// with a wake at the instant a refusal names.
    fn ask(&mut self, endpoint: &str, kind: Kind) -> Result<Result<Permit, No>, Failure> {
        let now = self.instant();
        let checked = self.interlock.check(endpoint, kind, now);
        let started = self.interlock.start(endpoint, kind, now);
        if checked.err() != started.as_ref().err().copied() {
            return self.fail(format!(
                "the interlock: its start of a {kind:?} on {endpoint} does not answer as its check at the same instant did"
            ));
        }
        if let Err(No::Until(until)) = started {
            let until = self.ms(until);
            if until <= self.now {
                return self.fail(format!(
                    "the interlock: it refuses a {kind:?} on {endpoint} until {until} ms, which is not after now"
                ));
            }
            self.wake(until);
        }
        Ok(started)
    }

    /// The interlock's word on a start the limiter would make: its
    /// permit, or `None` with the refusal counted by its answer and by
    /// what the model would have answered the send. `No` names no rule,
    /// so no count here is a rule's: a refusal is filed by what it said
    /// and by whether its endpoint had heard a report.
    fn veto(&mut self, endpoint: &str, j: usize, head: bool) -> Result<Option<Permit>, Failure> {
        let kind = if head { Kind::Probe } else { Kind::Counted };
        let no = match self.ask(endpoint, kind)? {
            Ok(permit) if (permit.kind() == Kind::Probe) == head => return Ok(Some(permit)),
            Ok(_) => {
                return self.fail(format!(
                    "the interlock: it permits another kind than the {kind:?} asked on {endpoint}, a route the table sends a HEAD first"
                ));
            }
            Err(no) => no,
        };
        let rule = match (self.taught.contains_key(endpoint), no) {
            (true, No::Until(_)) => "a learned endpoint, until an instant",
            (true, No::WhenASendEnds) => "a learned endpoint, until a send ends",
            (false, No::Until(_)) => "an unlearned endpoint, until an instant",
            (false, No::WhenASendEnds) => "an unlearned endpoint, until a send ends",
        };
        // The model's word: a copy of the server, every send on its way
        // arrived, and then this one.
        let mut server = self.server.clone();
        let job = self.sc.jobs[j].clone();
        let method = |head, post| match (head, post) {
            (true, _) => Method::Head,
            (_, true) => Method::Post,
            _ => Method::Get,
        };
        for ev in self.queue.values() {
            if let Ev::Arrive(o) = ev {
                let other = &self.sends[*o];
                server.request(Request {
                    method: method(other.head, other.post),
                    route: &other.route,
                    account: other.account.as_deref(),
                    at: self.now,
                });
            }
        }
        let answer = server.request(Request {
            method: method(head, job.post),
            route: &job.route,
            account: job.account.as_deref(),
            at: self.now,
        });
        *self.vetoes.entry((rule, answer.status == 429)).or_default() += 1;
        self.log(|| format!("veto {endpoint}: {rule}"));
        Ok(None)
    }

    /// An adversary's asks after an event (#595): the wire checkers judge
    /// whatever the interlock lets it start.
    fn adversary(&mut self) -> Result<(), Failure> {
        let mut heads: Vec<(usize, String)> = self
            .waiting
            .iter()
            .filter_map(|(endpoint, jobs)| Some((*jobs.front()?, endpoint.clone())))
            .collect();
        heads.sort();
        if heads.is_empty() || self.now > HORIZON_MS {
            return Ok(());
        }
        let mut asks: Vec<(usize, String, Kind)> = Vec::new();
        if self.pacer == Pacer::Eager {
            for (j, endpoint) in heads {
                asks.push((j, endpoint.clone(), Kind::Counted));
                asks.push((j, endpoint, Kind::Probe));
            }
        } else {
            for _ in 0..self.rng.range(1, 2) {
                let (j, endpoint) = self.rng.pick(&heads).clone();
                let kind = [Kind::Counted, Kind::Probe][self.rng.range(0, 1) as usize];
                asks.push((j, endpoint, kind));
            }
            if self.wakes.range(self.now + 1..).next().is_none() {
                let tick = self.rng.range(1, 400);
                self.wake(self.now + tick);
            }
        }
        for (j, endpoint, kind) in asks {
            // An ask answered already at this event: the job has left.
            if self.waiting[&endpoint].front() != Some(&j) {
                continue;
            }
            match self.ask(&endpoint, kind)? {
                Ok(permit) => {
                    self.start(&endpoint, j, permit.kind() == Kind::Probe, Some(permit))?
                }
                Err(No::Until(_)) => self.see("a refusal for a time"),
                Err(No::WhenASendEnds) => self.see("a refusal until a send ends"),
            }
        }
        Ok(())
    }

    /// Whether `endpoint`'s last report named the policy the server has
    /// its route under now, by the counters a send on it counts on.
    fn is_taught(&self, endpoint: &str, counters: &[CounterId]) -> bool {
        let named = self.taught.get(endpoint);
        named.is_some_and(|policy| counters.iter().all(|c| c.policy == *policy))
    }

    /// A send of job `j` starts: its HEAD, or the job's own send. The
    /// limiter is told where it paces, and `permit` is the interlock's
    /// where it judges.
    fn start(
        &mut self,
        endpoint: &str,
        j: usize,
        head: bool,
        permit: Option<Permit>,
    ) -> Result<(), Failure> {
        let job = self.sc.jobs[j].clone();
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
        // What a count may leave out: a counted send on counters no report
        // had named for its endpoint. Under an adversary nothing else
        // excuses (#595): the interlock counts every send it was told of.
        let adversary = self.pacer.adversary();
        let unnamed = !taught && !head;
        let unlearned = adversary && !self.taught.contains_key(endpoint);
        let untold = mine.iter().any(|c| self.untold.contains_key(c));
        let mut one_over = if adversary { unnamed } else { !taught };
        if unnamed {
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
            if adversary {
                // Beside an unnamed send, either may be the one refused. A
                // probe at discovery leaves nothing out.
                let left = |c: &&CounterId| self.left_out.get(*c).is_some_and(|l| l.contains(&o));
                if !unnamed && !shared.iter().any(left) {
                    continue;
                }
                self.see("an unnamed send beside an open one");
            } else {
                // C219: the discovery. Either send's report may leave the
                // other out.
                for c in shared {
                    self.left_out.entry(c.clone()).or_default().extend([o, s]);
                }
                self.see("an overlap at discovery");
            }
            self.sends[o].one_over = true;
            one_over = true;
        }
        one_over |= mine.iter().any(|c| self.left_out.contains_key(c));
        let id = match self.pacer {
            Pacer::Limiter | Pacer::Vetoed => {
                Some(self.limiter.hand_off(endpoint, !head, self.instant()))
            }
            _ => None,
        };
        if unlearned && !head {
            self.see("a blind send");
        }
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
            permit,
            endpoint: endpoint.to_string(),
            route: job.route,
            account: job.account,
            head,
            post: job.post,
            job: j,
            start: self.now,
            fate,
            known: self.known.clone(),
            kept: self
                .kept
                .iter()
                .map(|(c, (_, at))| (c.clone(), *at))
                .collect(),
            taught: self.taught.get(endpoint).cloned(),
            one_over,
            unlearned,
            untold,
            counters: Vec::new(),
            arrived: None,
            heard: None,
            retry_after: 0,
            ended: None,
        });
        Ok(())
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
            if self.pacer.adversary() && self.sends[s].fate != Fate::Answered {
                for c in &counters {
                    self.untold.insert(c.clone(), s);
                }
            }
            self.refused(s, &counters, moved, &answer)?;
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
    fn refused(
        &mut self,
        s: usize,
        counters: &[CounterId],
        moved: bool,
        answer: &Answer,
    ) -> Result<(), Failure> {
        let sent = &self.sends[s];
        let since = |c: &CounterId| sent.known.get(c).copied().unwrap_or(Ms::MIN);
        let foreign = |(t, c): &(Ms, CounterId)| counters.contains(c) && *t > since(c);
        let reshaped = |(t, policy): &(Ms, String)| {
            let after = |c: &CounterId| c.policy == *policy && *t > since(c);
            counters.iter().any(after)
        };
        // The same since the report the interlock's rule 7 held, and a
        // reshape of one of its policies at any time.
        let kept = |c: &CounterId| sent.kept.get(c).copied().unwrap_or(Ms::MIN);
        let dropped = self
            .foreign
            .iter()
            .any(|(t, c)| counters.contains(c) && *t > kept(c))
            || (self.reshaped.iter())
                .any(|(t, p)| counters.iter().any(|c| c.policy == *p && *t > kept(c)));
        let ever_reshaped =
            (self.reshaped.iter()).any(|(_, p)| counters.iter().any(|c| c.policy == *p));
        let excuse = if self.sc.strict() {
            None
        } else if moved {
            Some("excused: a remap")
        } else if self.foreign.iter().any(foreign) {
            Some("excused: a foreign hit")
        } else if self.reshaped.iter().any(reshaped) {
            Some("excused: a reshape")
        } else if self.pacer.adversary() && ever_reshaped && restrictions(answer).is_empty() {
            // The model's reading 10: a restriction whose window a reshape
            // took away refuses until it ends, and no state shows it. Its
            // `Retry-After` tells it, which is the ladder's to hold (C216)
            // and never reaches the interlock; an adversary has no ladder.
            Some("excused: a restriction no state shows")
        } else if sent.untold {
            Some("excused: after a refusal whose answer never came")
        } else if sent.unlearned && sent.head {
            Some("excused: a probe on an unlearned endpoint")
        } else if sent.one_over {
            Some(match (self.pacer.adversary(), sent.unlearned) {
                (false, _) => "excused: the one over",
                (true, true) => "excused: a blind send",
                (true, false) => "excused: beside an unnamed send",
            })
        } else if self.pacer.adversary() && dropped {
            // The interlock's rule 7: the report that told of it was of
            // an older request than the held one's, and was dropped.
            Some("excused: a report dropped as older told it")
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
                "refused: #{s} on {} is answered 429, and nothing had changed on its counters since the last report heard before it started",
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
                if self.kept.get(counter).is_none_or(|(o, _)| *o < s) {
                    self.kept.insert(counter.clone(), (s, arrived));
                }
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
                let before = |o: &usize| self.sends[*o].arrived.is_some_and(|at| at < arrived);
                if self.untold.get(counter).is_some_and(before) {
                    self.untold.remove(counter);
                }
                let rule = reports.iter().filter(|(rule, ..)| *rule == counter.rule);
                for (w, (_, hits, ..)) in rule.enumerate() {
                    let before = self.counts.insert((counter.clone(), w), *hits);
                    if before.is_some_and(|before| *hits < before) {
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
        if let Some(permit) = &self.sends[s].permit {
            self.interlock.heard(permit, parsed.as_ref().ok(), now);
        }
        if let Some(id) = id {
            let raw = serde_json::Value::Object(raw);
            let taken = self.limiter.heard(id, &endpoint, parsed, raw, now);
            // The limiter's word on the headers is the model's (C219): a
            // report is taken, and one naming another policy than its
            // route was on is named as the mismatch it is; no rate-limit
            // header at all is unusable, but on a route declared to have
            // no policy (C32).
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
    /// hears the answer, then the limiter the end. An adversary has no
    /// ladder: what a 429 asks is the interlock's to hold.
    fn end(&mut self, s: usize) {
        let sent = &self.sends[s];
        let (id, endpoint, j, head) = (sent.id, sent.endpoint.clone(), sent.job, sent.head);
        let refused = matches!(sent.heard, Some((_, 429, _)));
        if refused && id.is_some() {
            let until = self.now + sent.retry_after * 1000;
            let lane = self.limiter.lane(&endpoint).key;
            let closed = self.closed.entry(lane).or_insert(until);
            *closed = (*closed).max(until);
            // A closure is time no world's deadline foresaw.
            let longer = sent.retry_after * 1000 + self.sc.world.memory_ms.min(self.cycle());
            for due in self.due.iter_mut().filter(|due| **due != Ms::MAX) {
                *due += longer;
            }
        }
        let now = self.instant();
        if let Some(id) = id {
            self.limiter.end(id, now, true);
        }
        if let Some(permit) = &self.sends[s].permit {
            self.interlock.ended(permit, now);
        }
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
            self.took.push(self.now - self.sc.jobs[j].at);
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

/// One seed's run under `pacer`, to its end, or its failure with the
/// trace's last lines.
pub fn run_seed(seed: u64, mixed: bool, pacer: Pacer) -> Result<Sim, String> {
    let mut sim = Sim::new(generate::generate(seed, mixed), seed, false);
    sim.pacer = pacer;
    let Err(failure) = sim.run() else {
        return Ok(sim);
    };
    // A run is its seed's: the same run again, with its trace.
    let mut sim = Sim::new(generate::generate(seed, mixed), seed, true);
    sim.pacer = pacer;
    let _ = sim.run();
    let trace = sim.trace.unwrap_or_default();
    let tail = &trace[trace.len().saturating_sub(40)..];
    let world = if mixed { "SIM_MIXED=1 " } else { "" };
    let asked = match pacer {
        Pacer::Limiter => "",
        Pacer::Vetoed => "SIM_PACER=vetoed ",
        Pacer::Eager => "SIM_PACER=eager ",
        Pacer::Random => "SIM_PACER=random ",
    };
    Err(format!(
        "seed {seed}: {} (at {} ms)\n{}\nits whole trace: {world}{asked}SIM_SEED={seed} cargo nextest run -p acquisition-pacing --test main --no-capture one_seed",
        failure.what,
        failure.at,
        tail.join("\n"),
    ))
}
