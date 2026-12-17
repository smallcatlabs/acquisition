//! The blind search (#595): every ordering of events in a
//! few small worlds, each state judged, written from the interlock's
//! rules and "What it does not hold" as its documentation states them,
//! and from the model (`super::model`), never from the interlock's
//! body or the simulation. The simulation samples; this counts.
//!
//! `cargo nextest` runs the gate's cut; `EXH=1 cargo test --release -p
//! acquisition-pacing --test main search -- --nocapture` runs the
//! whole search and prints each world's states, time, goals and
//! excuses.
//!
//! # The state and its moves
//!
//! A state is the model's server, the interlock, the sends in flight
//! and what the search knows of them, all values that hash; a visited
//! set of their 128-bit hashes keeps each once. One base `Instant` is
//! fixed and time is that plus whole milliseconds. From each state:
//!
//! - **The client is greedy and free.** On every endpoint it asks for
//!   a probe and a counted send; each `check` that passes is a start,
//!   and the model is sent the method the permit names (a HEAD for a
//!   probe, a GET otherwise).
//! - **Each send's fate** is chosen at its start: all at once; or it
//!   arrives late; or its headers come late; or its body ends late; or
//!   it is answered with no headers, counted by the server; or it is
//!   lost after the server counted it; or lost before. Late is 300 ms,
//!   past the next start's 200 ms. Steps due at one instant are taken
//!   in every order, and time never passes a step due.
//! - **Time moves** to each instant a refusal named, to 100 ms before
//!   it, to the next step due, and by 100 ms, so a whole-second period
//!   and rule 6's 60 s are one jump each.
//! - In the world that has one, **the server moves a route** to
//!   another policy, once, just before a send arrives: moved earlier,
//!   it changes nothing until then.
//!
//! # The cuts
//!
//! - **The fates** are each way alone: two ways together (a late
//!   arrival and a late body, say) are left out, and late is one
//!   length.
//! - **A path starts at most a few sends** (`Speed::starts`: three in
//!   the cut, four in the whole), and **a tick of 100 ms** follows only
//!   a move that was not one (none in the cut, one in the whole):
//!   otherwise time moves only to the instants named above.
//! - **No state past the horizon** (66 s) is expanded.
//! - **A bucket** is the model's sliding window or, in the whole
//!   search, a one-second bucket on the UTC grid at each 100 ms phase
//!   (every instant here is on the 100 ms grid, so a bucket starts at
//!   one of those phases). A bucket of another size is not tried.
//! - **No other tool's hits and no reshape:** the interlock does not
//!   hold them, and the remap is the search's one change of the
//!   server's shape.
//! - **The visited set keeps 128 bits of a state**, from a hasher of
//!   the search's own: two states that collided would be one, and the
//!   second's paths unsearched.
//!
//! # What is judged
//!
//! At each start the interlock allowed: no other start within 200 ms
//! (rule 1); no open send on a counter that the last reports heard on
//! both endpoints named (rule 3); on an endpoint no report has named,
//! what rule 6 asks; a `check` that passed makes `start` pass. At each
//! refusal: its instant is after the one asked about, and a `start` on
//! a copy at the instant asked about refuses too, so forgetting
//! changed no answer (rule 8). At each arrival: the model does not
//! refuse it, unless an excuse below covers it.
//!
//! Rule 6, as the search keeps it: a probe with no send open on its
//! endpoint; a counted send with no send open on its route, on a
//! declared route or after a probe on the endpoint that ended with no
//! report, and not within 60 s of a counted send on the route that
//! ended with none (a policyless route by the first alone).
//!
//! # The excuses, from "What it does not hold"
//!
//! - **unnamed counted**: a counted send on an endpoint no report had
//!   named when it started. Its refusals are counted, and so are the
//!   starts beside an open send it turns out to share a counter with.
//! - **lost refusal**: a refusal answered with no headers or never
//!   answered.
//! - **remap**: a send on the moved route that reaches the server
//!   before a report on its endpoint from after the move is heard.
//!
//! An excuse is by counter, not by cause. An excused send's counters
//! stay excused until its own report is heard, or one is heard and
//! held from a request that reached the server after it, and so is
//! every send that started before then. That is wider than its line:
//! it has no end in time, it covers a refusal on any counter the send
//! shares whichever window refused, and a refused probe whose answer
//! is lost writes one though it restricted nothing.
//!
//! A refusal is counted once, under its send's own excuse before one
//! standing on its counters, and a count is of the transitions
//! explored. The other lines excuse nothing here, and a refusal one
//! would cover ends the search: no server here counts a probe, so
//! none is refused; with no reshape, no restriction is one only
//! `Retry-After` tells; and a report rule 7 drops tells of no hit but
//! its own send's, which the interlock counts, and a blind send's
//! whose own report was lost, which stays excused as that.
//!
//! # What it cannot see
//!
//! A bug put into the interlock alone, written from a rule, ends the
//! search with a trace, two kinds aside, which the interlock's own
//! tests (`interlock.rs`) and the simulation's adversaries
//! (`sim/seeds.rs`) hold:
//!
//! - **The 100 ms past a period** (rule 4): the model's clock is the
//!   interlock's and a hit counts from its arrival, never after the
//!   interlock hears of it, so a window with no margin is never early.
//! - **Rule 7's order**: with no other tool's hit and no reshape, the
//!   older report standing in the newer one's place changed no answer
//!   in any state reached.
//!
//! # What each world must reach
//!
//! Each world names the goals it must reach, under each bucket and at
//! both speeds, and fails without them. A goal names its rule: a
//! refusal until an instant is one past spacing; one until a send ends
//! is on an endpoint a report has named; the hold's end and the probe
//! with no report are met at a counted start on an endpoint still
//! unnamed; the window's second fill is by a send the server took. A
//! world names no goal it cannot reach: a restriction needs a refusal,
//! which only an excused send meets, and only the world of a
//! restriction longer than its period, its two routes declared, meets
//! one within three starts; a report is dropped as older only where two
//! open sends can share a counter; a probe brings no report only on an
//! undeclared route.

use super::model::world::rule;
use super::model::{
    CounterId, Head, Method, Ms, Request, Route, Rule, Scope, Server, Window, World,
};
use acquisition_pacing::interlock::{Interlock, Kind, No, Opening, Permit};
use acquisition_pacing::{Policy, endpoint_key};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The two speeds: the gate's cut and the whole search.
struct Speed {
    starts: u8,
    ticks: u8,
    horizon: Ms,
    /// The phases of the one-second bucket tried, beside the sliding one.
    phases: &'static [Ms],
}

const CUT: Speed = Speed {
    starts: 3,
    ticks: 0,
    horizon: 66_000,
    phases: &[],
};

const WHOLE: Speed = Speed {
    starts: 4,
    ticks: 1,
    horizon: 66_000,
    phases: &[0, 100, 200, 300, 400, 500, 600, 700, 800, 900],
};

/// A tick, and how much before a refusal's instant time also stops.
const STEP: Ms = 100;
/// How late a step that is not at once comes.
const LATE: Ms = 300;
/// Rule 6's hold.
const HOLD: Ms = 60_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Excuse {
    Unnamed,
    UnnamedShared,
    LostRefusal,
    Remap,
}

const EXCUSES: [(Excuse, &str); 4] = [
    (Excuse::Unnamed, "refusals of an unnamed counted send"),
    (
        Excuse::UnnamedShared,
        "unnamed counted sends started beside an open send on a counter of theirs",
    ),
    (Excuse::LostRefusal, "refusals after a lost refusal"),
    (Excuse::Remap, "refusals after the remap"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Goal {
    Refilled,
    UntilAnInstant,
    UntilASendEnds,
    HoldEnded,
    RestrictionEnded,
    Dropped,
    SilentProbe,
}

const GOALS: [(Goal, &str); 7] = [
    (Goal::Refilled, "a window filled, freed and filled again"),
    (Goal::UntilAnInstant, "a refusal until an instant"),
    (Goal::UntilASendEnds, "a refusal until a send ends"),
    (Goal::HoldEnded, "the 60 s hold ending"),
    (Goal::RestrictionEnded, "a restriction ending"),
    (Goal::Dropped, "a report dropped as older"),
    (
        Goal::SilentProbe,
        "a probe with no report, then a counted send",
    ),
];

/// A step of a send's fate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Step {
    Arrive,
    Hear,
    HearBare,
    End,
}

/// The fates of a send, each step's offset from its
/// start: all at once, and each way alone of not being so.
fn fates() -> Vec<Vec<(Ms, Step)>> {
    use Step::*;
    vec![
        vec![(0, Arrive), (0, Hear), (0, End)],
        vec![(LATE, Arrive), (LATE, Hear), (LATE, End)],
        vec![(0, Arrive), (LATE, Hear), (LATE, End)],
        vec![(0, Arrive), (0, Hear), (LATE, End)],
        vec![(0, Arrive), (0, HearBare), (0, End)],
        vec![(0, Arrive), (0, End)],
        vec![(0, End)],
    ]
}

/// A counter, by its place in the search's table.
type C = u8;

/// What a send's answer was, kept once in the search's table.
struct Answered {
    status: u16,
    report: Option<Policy>,
    shown: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Flight {
    permit: Permit,
    /// Its endpoint, by its place in the world's list.
    endpoint: usize,
    start: Ms,
    /// Why its answer is excused, if it is: fixed at its start, or at
    /// its arrival for a remap.
    blind: Option<Excuse>,
    /// Its fate's steps not yet taken, each at its instant.
    steps: Vec<(Ms, Step)>,
    /// Its answer, by its place in the search's table.
    answer: Option<usize>,
    /// The counters the server counted it on.
    counters: Vec<C>,
    /// The excused counters a report of its own would clear.
    covers: Vec<(C, Excuse, Ms)>,
    /// The excuses that stood on its counters from its start to its
    /// arrival: what the interlock could not know when it let it start.
    standing: Vec<(C, Excuse, Ms)>,
    /// It reached the server after the remap.
    remapped: bool,
    reported: bool,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct State {
    now: Ms,
    idle: u8,
    starts: u8,
    last_start: Option<Ms>,
    server: Server,
    lock: Interlock,
    flights: Vec<Flight>,
    /// Each endpoint's counters as its last heard report named them.
    named: Vec<Option<Vec<C>>>,
    /// A counter to the start of the request whose report rule 7 holds.
    held: BTreeMap<C, Ms>,
    /// Excused counters: the excuse and its send's start.
    taint: BTreeSet<(C, Excuse, Ms)>,
    /// After the remap: the moved route's endpoints no report has
    /// named since.
    remapped: Option<BTreeSet<usize>>,
    // Progress toward the goals.
    fill: Option<(C, u8, Ms)>,
    restriction: Option<(C, Ms)>,
    /// Rule 6's record: each route's last end of a counted send that
    /// brought no report, and the endpoints whose probe brought none.
    quiet: BTreeMap<&'static str, Ms>,
    silent: BTreeSet<usize>,
}

impl State {
    /// A counter excused until a later request's report, and for every
    /// send not yet at the server, which started without knowing it.
    fn excuse_from(&mut self, taint: (C, Excuse, Ms)) {
        for f in self.flights.iter_mut().filter(|f| f.answer.is_none()) {
            f.standing.push(taint);
        }
        self.taint.insert(taint);
    }
}

/// A world: its server, its declared routes and what it must reach.
struct Spec {
    name: &'static str,
    policies: Vec<(&'static str, Vec<Rule>)>,
    routes: Vec<(&'static str, Option<&'static str>, Head)>,
    declared: Vec<(&'static str, Opening)>,
    endpoints: Vec<(&'static str, Option<&'static str>)>,
    remap: Option<(&'static str, &'static str)>,
    goals: Vec<Goal>,
}

fn w(hits: u32, period_s: i64, restriction_s: i64) -> Window {
    Window::new(hits, period_s, restriction_s, 1)
}

fn account(windows: &[Window]) -> Vec<Rule> {
    vec![rule("Account", Scope::Account, windows)]
}

fn worlds() -> Vec<Spec> {
    use Goal::*;
    let free = Head::Free(204);
    let all = vec![
        Refilled,
        UntilAnInstant,
        UntilASendEnds,
        HoldEnded,
        SilentProbe,
    ];
    let more = |extra: &[Goal]| [all.clone(), extra.to_vec()].concat();
    vec![
        Spec {
            name: "one route under an Account rule",
            policies: vec![("p", account(&[w(1, 1, 1)]))],
            routes: vec![("/a", Some("p"), free)],
            declared: vec![],
            endpoints: vec![("/a", Some("x"))],
            remap: None,
            goals: all.clone(),
        },
        Spec {
            name: "two routes sharing a policy with two windows",
            policies: vec![("p", account(&[w(1, 1, 1), w(2, 2, 2)]))],
            routes: vec![("/a", Some("p"), free), ("/b", Some("p"), free)],
            declared: vec![],
            endpoints: vec![("/a", Some("x")), ("/b", Some("x"))],
            remap: None,
            goals: more(&[Dropped]),
        },
        Spec {
            name: "two accounts under an Ip and an Account rule",
            policies: vec![(
                "p",
                vec![
                    rule("Account", Scope::Account, &[w(1, 1, 1)]),
                    rule("Ip", Scope::Ip, &[w(2, 1, 1)]),
                ],
            )],
            routes: vec![("/a", Some("p"), free)],
            declared: vec![],
            endpoints: vec![("/a", Some("x")), ("/a", Some("y"))],
            remap: None,
            goals: more(&[Dropped]),
        },
        Spec {
            name: "a rule of a third name",
            policies: vec![("p", vec![rule("Client", Scope::Client, &[w(1, 1, 1)])])],
            routes: vec![("/a", Some("p"), free)],
            declared: vec![],
            endpoints: vec![("/a", Some("x")), ("/a", Some("y"))],
            remap: None,
            goals: more(&[Dropped]),
        },
        Spec {
            name: "an unlearned endpoint beside a learned one sharing its counter",
            policies: vec![("p", account(&[w(1, 1, 2)]))],
            routes: vec![
                ("/a", Some("p"), free),
                ("/b", Some("p"), Head::Refused(403)),
            ],
            declared: vec![],
            endpoints: vec![("/a", Some("x")), ("/b", Some("x"))],
            remap: None,
            goals: more(&[Dropped]),
        },
        Spec {
            name: "a declared route of each kind",
            policies: vec![("t", vec![rule("Ip", Scope::Ip, &[w(1, 1, 1)])])],
            routes: vec![
                ("/t", Some("t"), Head::Counted(200)),
                ("/p", None, Head::Refused(403)),
            ],
            declared: vec![("/t", Opening::NoProbe), ("/p", Opening::Policyless)],
            endpoints: vec![("/t", None), ("/p", Some("x"))],
            remap: None,
            goals: vec![Refilled, UntilAnInstant, UntilASendEnds, HoldEnded],
        },
        Spec {
            name: "a route the server moves to another policy",
            policies: vec![("p", account(&[w(1, 1, 1)])), ("q", account(&[w(1, 1, 1)]))],
            routes: vec![("/a", Some("p"), free), ("/b", Some("q"), free)],
            declared: vec![],
            endpoints: vec![("/a", Some("x")), ("/b", Some("x"))],
            remap: Some(("/b", "p")),
            goals: more(&[Dropped]),
        },
        Spec {
            name: "a restriction longer than its period",
            policies: vec![("p", account(&[w(1, 1, 3)]))],
            routes: vec![("/a", Some("p"), free), ("/b", Some("p"), free)],
            declared: vec![("/a", Opening::NoProbe), ("/b", Opening::NoProbe)],
            endpoints: vec![("/a", Some("x")), ("/b", Some("x"))],
            remap: None,
            goals: vec![
                Refilled,
                UntilAnInstant,
                UntilASendEnds,
                HoldEnded,
                Dropped,
                RestrictionEnded,
            ],
        },
    ]
}

impl Spec {
    /// The model's world with every window on this bucket and phase.
    fn world(&self, bucket: Ms, phase: Ms) -> World {
        let policies = self.policies.iter().map(|(name, rules)| {
            let mut rules = rules.clone();
            for w in rules.iter_mut().flat_map(|r| r.windows.iter_mut()) {
                w.bucket_ms = bucket;
            }
            (name.to_string(), rules)
        });
        let routes = self.routes.iter().map(|&(path, policy, head)| {
            let route = Route {
                policy: policy.map(str::to_string),
                head,
            };
            (path.to_string(), route)
        });
        let periods = self.policies.iter().flat_map(|(_, rules)| rules);
        let longest = periods.flat_map(|r| &r.windows).map(|w| w.period_s).max();
        World {
            policies: policies.collect(),
            routes: routes.collect(),
            address: "192.0.2.1".to_string(),
            client: "acquisition".to_string(),
            utc_at_zero: phase,
            memory_ms: longest.unwrap_or(1) * 1000,
        }
    }
}

/// What happened, for a counterexample's trace.
#[derive(Clone, Copy)]
enum Event {
    Time,
    Start(usize, Kind),
    Step(usize, Ms, Step),
    Arrived(usize, Ms, usize),
    Remap,
    Refused(usize, Kind, Ms),
}

/// A trace, newest first; each search keeps its own lines.
struct Trace {
    at: Ms,
    event: Event,
    prev: Option<Rc<Trace>>,
}

type Tr = Option<Rc<Trace>>;

fn push(trace: &Tr, at: Ms, event: Event) -> Tr {
    Some(Rc::new(Trace {
        at,
        event,
        prev: trace.clone(),
    }))
}

/// Two multiplicative lanes, for a 128-bit visited set in one pass:
/// the standard hasher spent a third of the search's time.
#[derive(Default)]
struct Two(u64, u64);

impl Two {
    fn add(&mut self, v: u64) {
        self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
        self.1 = (self.1.rotate_left(29) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

impl Hasher for Two {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(word));
        }
        self.add(bytes.len() as u64);
    }
    fn write_u8(&mut self, v: u8) {
        self.add(u64::from(v));
    }
    fn write_u16(&mut self, v: u16) {
        self.add(u64::from(v));
    }
    fn write_u32(&mut self, v: u32) {
        self.add(u64::from(v));
    }
    fn write_u64(&mut self, v: u64) {
        self.add(v);
    }
    fn write_usize(&mut self, v: usize) {
        self.add(v as u64);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

fn hash128(state: &State) -> (u64, u64) {
    let mut two = Two::default();
    state.hash(&mut two);
    (two.0, two.1)
}

fn header<'h>(headers: &'h [(String, String)], name: &str) -> Option<&'h str> {
    let found = headers.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
    found.map(|(_, v)| v.as_str())
}

fn shares(a: &[C], b: &[C]) -> bool {
    a.iter().any(|c| b.contains(c))
}

/// One world's search under one bucket.
struct Search<'a> {
    spec: &'a Spec,
    speed: &'a Speed,
    base: Instant,
    keys: Vec<String>,
    fates: Vec<Vec<(Ms, Step)>>,
    counters: Vec<CounterId>,
    answers: Vec<Answered>,
    answer_ids: HashMap<(u16, Vec<(String, String)>), usize>,
    seen: HashSet<(u64, u64)>,
    states: u64,
    reached: BTreeSet<Goal>,
    excused: BTreeMap<Excuse, u64>,
    bucket: String,
}

impl Search<'_> {
    fn at(&self, ms: Ms) -> Instant {
        self.base + Duration::from_millis(u64::try_from(ms).expect("time is after the base"))
    }

    fn ms(&self, instant: Instant) -> Ms {
        let micros = instant.duration_since(self.base).as_micros();
        i64::try_from(micros.div_ceil(1000)).expect("an instant in range")
    }

    fn counter(&mut self, id: CounterId) -> C {
        let found = self.counters.iter().position(|c| *c == id);
        let index = found.unwrap_or_else(|| {
            self.counters.push(id);
            self.counters.len() - 1
        });
        C::try_from(index).expect("a few counters")
    }

    fn counters_of(&mut self, server: &Server, endpoint: usize) -> Vec<C> {
        let (route, account) = self.spec.endpoints[endpoint];
        let ids = server.counters(route, account);
        ids.into_iter().map(|id| self.counter(id)).collect()
    }

    fn line(&self, trace: &Trace) -> String {
        let at = trace.at;
        let send =
            |e: usize, start: Ms| format!("the send started at {start} ms on {}", self.keys[e]);
        let what = match trace.event {
            Event::Time => String::new(),
            Event::Start(e, kind) => format!("start {kind:?} on {}", self.keys[e]),
            Event::Step(e, start, step) => format!("{} {step:?}", send(e, start)),
            Event::Arrived(e, start, a) => {
                let answer = &self.answers[a];
                format!(
                    "{} arrives: {}{}",
                    send(e, start),
                    answer.status,
                    answer.shown
                )
            }
            Event::Remap => "the server moves a route".to_string(),
            Event::Refused(e, kind, until) => {
                format!("{kind:?} on {} refused until {until} ms", self.keys[e])
            }
        };
        format!("{at} ms: {what}")
    }

    fn fail(&self, trace: &Tr, broken: &str) -> ! {
        let mut lines = Vec::new();
        let mut node = trace.as_deref();
        while let Some(n) = node {
            lines.push(self.line(n));
            node = n.prev.as_deref();
        }
        lines.reverse();
        panic!(
            "counterexample in \"{}\", {}, after {} states:\n  {}\n  broken: {broken}",
            self.spec.name,
            self.bucket,
            self.states,
            lines.join("\n  ")
        );
    }

    fn excuse(&mut self, excuse: Excuse) {
        *self.excused.entry(excuse).or_default() += 1;
    }

    fn run(&mut self, start: State) {
        let mut stack = vec![(start, None)];
        while let Some((state, trace)) = stack.pop() {
            if self.seen.insert(hash128(&state)) {
                self.states += 1;
                self.expand(&state, &trace, &mut stack);
            }
        }
    }

    fn expand(&mut self, s: &State, trace: &Tr, out: &mut Vec<(State, Tr)>) {
        let now = s.now;
        let mut jumps = BTreeSet::new();
        // The client asks for every start.
        for e in 0..self.spec.endpoints.len() {
            for kind in [Kind::Probe, Kind::Counted] {
                let asked = s.lock.check(&self.keys[e], kind, self.at(now));
                let mut copy = s.lock.clone();
                if asked.is_err() && copy.start(&self.keys[e], kind, self.at(now)).is_ok() {
                    let trace = push(trace, now, Event::Start(e, kind));
                    self.fail(
                        &trace,
                        "forgetting changed an answer (rule 8): a check refused this start",
                    );
                }
                match asked {
                    Err(No::Until(until)) => {
                        let until = self.ms(until);
                        if until <= now {
                            let trace = push(trace, now, Event::Refused(e, kind, until));
                            self.fail(
                                &trace,
                                "a refusal's instant is not after the one asked about",
                            );
                        }
                        if s.last_start.is_none_or(|last| until > last + 200) {
                            self.reached.insert(Goal::UntilAnInstant);
                        }
                        jumps.insert(until);
                        jumps.insert(until - STEP);
                    }
                    Err(No::WhenASendEnds) => {
                        if s.named[e].is_some() {
                            self.reached.insert(Goal::UntilASendEnds);
                        }
                    }
                    Ok(()) if s.starts < self.speed.starts => self.start(s, trace, e, kind, out),
                    Ok(()) => {}
                }
            }
        }
        // Each step due now, in every order.
        for i in 0..s.flights.len() {
            if s.flights[i].steps[0].0 == now {
                out.push(self.step(s, trace, i));
            }
        }
        // The server moves a route, once, just before a send arrives:
        // moved earlier, it changes nothing until then.
        let arriving = s.flights.iter().any(|f| f.steps[0] == (now, Step::Arrive));
        if let (Some((route, policy)), None, true) = (self.spec.remap, &s.remapped, arriving) {
            let mut n = s.clone();
            n.server.remap(route, policy, now);
            let moved =
                (0..self.spec.endpoints.len()).filter(|&e| self.spec.endpoints[e].0 == route);
            n.remapped = Some(moved.collect());
            n.idle = 0;
            out.push((n, push(trace, now, Event::Remap)));
        }
        // Time moves, never past a step due.
        if s.idle < self.speed.ticks {
            jumps.insert(now + STEP);
        }
        let due = s.flights.iter().map(|f| f.steps[0].0).min();
        jumps.extend(due);
        let last = due.unwrap_or(Ms::MAX).min(self.speed.horizon);
        for t in jumps.into_iter().filter(|&t| t > now && t <= last) {
            let mut n = s.clone();
            n.now = t;
            n.idle = s.idle.saturating_add(1);
            out.push((n, push(trace, t, Event::Time)));
        }
    }

    fn start(&mut self, s: &State, trace: &Tr, e: usize, kind: Kind, out: &mut Vec<(State, Tr)>) {
        let now = s.now;
        let trace = push(trace, now, Event::Start(e, kind));
        let mut n = s.clone();
        let Ok(permit) = n.lock.start(&self.keys[e], kind, self.at(now)) else {
            self.fail(&trace, "a check that passed and a start refused");
        };
        if let Some(last) = s.last_start.filter(|&last| now - last < 200) {
            self.fail(
                &trace,
                &format!("spacing (rule 1): the last start was at {last} ms"),
            );
        }
        let named = s.named[e].as_deref();
        if let Some(mine) = named {
            let open = s.flights.iter().find(|f| {
                s.named[f.endpoint]
                    .as_deref()
                    .is_some_and(|theirs| shares(mine, theirs))
            });
            if let Some(f) = open {
                let key = &self.keys[f.endpoint];
                let msg = format!(
                    "one a lane (rule 3): the send started at {} ms on {key} is open on a counter both reports named",
                    f.start
                );
                self.fail(&trace, &msg);
            }
        }
        let counted = permit.kind() == Kind::Counted;
        // Rule 6, on an endpoint no report has named.
        let route = self.spec.endpoints[e].0;
        let quiet = s.quiet.get(route).is_none_or(|&end| now >= end + HOLD);
        let opening = self
            .spec
            .declared
            .iter()
            .find(|d| d.0 == route)
            .map(|d| d.1);
        let first = match opening {
            Some(Opening::Policyless) => true,
            Some(Opening::NoProbe) => quiet,
            None => quiet && s.silent.contains(&e),
        };
        let route_open = s
            .flights
            .iter()
            .any(|f| self.spec.endpoints[f.endpoint].0 == route);
        let endpoint_open = s.flights.iter().any(|f| f.endpoint == e);
        let broken = match (named, counted) {
            (Some(_), _) => None,
            (None, true) if first && !route_open => None,
            (None, true) => Some(
                "this counted send has a send open on its route, follows within 60 s one that brought no report, or has no probe that brought none",
            ),
            (None, false) if !endpoint_open => None,
            (None, false) => Some("this probe has a send open on its endpoint"),
        };
        if let Some(broken) = broken {
            self.fail(&trace, &format!("an unlearned endpoint (rule 6): {broken}"));
        }
        let blind = (named.is_none() && counted).then_some(Excuse::Unnamed);
        let mine = self.counters_of(&s.server, e);
        if blind == Some(Excuse::Unnamed) {
            let open: Vec<usize> = s.flights.iter().map(|f| f.endpoint).collect();
            if open
                .into_iter()
                .any(|o| shares(&mine, &self.counters_of(&s.server, o)))
            {
                self.excuse(Excuse::UnnamedShared);
            }
        }
        if counted {
            if let Some(mine) = named {
                if let Some((c, 1, _)) = s.fill.filter(|f| mine.contains(&f.0)) {
                    n.fill = Some((c, 2, now));
                }
                if s.restriction
                    .is_some_and(|(c, end)| mine.contains(&c) && now >= end)
                {
                    self.reached.insert(Goal::RestrictionEnded);
                }
            }
            if blind.is_some() && s.quiet.contains_key(route) {
                self.reached.insert(Goal::HoldEnded);
            }
            if blind.is_some() && s.silent.contains(&e) {
                self.reached.insert(Goal::SilentProbe);
            }
        }
        n.last_start = Some(now);
        n.starts += 1;
        n.idle = 0;
        let standing: Vec<_> = s
            .taint
            .iter()
            .filter(|t| mine.contains(&t.0))
            .copied()
            .collect();
        for fate in &self.fates {
            let mut n = n.clone();
            n.flights.push(Flight {
                permit: permit.clone(),
                endpoint: e,
                start: now,
                blind,
                steps: fate.iter().map(|&(d, step)| (now + d, step)).collect(),
                answer: None,
                counters: Vec::new(),
                covers: Vec::new(),
                standing: standing.clone(),
                remapped: false,
                reported: false,
            });
            out.push((n, trace.clone()));
        }
    }

    /// The send's step due now.
    fn step(&mut self, s: &State, trace: &Tr, i: usize) -> (State, Tr) {
        let now = s.now;
        let mut n = s.clone();
        n.idle = 0;
        let f = &mut n.flights[i];
        let (_, step) = f.steps.remove(0);
        let line = push(trace, now, Event::Step(f.endpoint, f.start, step));
        match step {
            Step::Arrive => {
                let trace = self.arrive(&mut n, i, trace);
                return (n, trace);
            }
            Step::Hear => self.hear(&mut n, i, false),
            Step::HearBare => self.hear(&mut n, i, true),
            Step::End => {
                if !n.flights[i].reported {
                    self.lost_refusal(&mut n, i);
                }
                self.end(&mut n, i);
            }
        }
        (n, line)
    }

    fn arrive(&mut self, n: &mut State, i: usize, trace: &Tr) -> Tr {
        let now = n.now;
        let (e, start, kind) = (
            n.flights[i].endpoint,
            n.flights[i].start,
            n.flights[i].permit.kind(),
        );
        let (route, account) = self.spec.endpoints[e];
        let method = if kind == Kind::Probe {
            Method::Head
        } else {
            Method::Get
        };
        let answer = n.server.request(Request {
            method,
            route,
            account,
            at: now,
        });
        let counters = self.counters_of(&n.server, e);
        let key = (answer.status, answer.headers);
        let a = match self.answer_ids.get(&key) {
            Some(&a) => a,
            None => {
                let headers = &key.1;
                let report = Policy::parse(|h| header(headers, h).map(str::to_string)).ok();
                let shown = headers.iter().filter(|(h, _)| h.ends_with("-State"));
                let shown = shown.map(|(h, v)| format!(" {h} {v}")).collect();
                self.answers.push(Answered {
                    status: key.0,
                    report,
                    shown,
                });
                self.answer_ids.insert(key, self.answers.len() - 1);
                self.answers.len() - 1
            }
        };
        let trace = push(trace, now, Event::Arrived(e, start, a));
        let mut blind = n.flights[i].blind;
        if blind.is_none() && n.remapped.as_ref().is_some_and(|m| m.contains(&e)) {
            blind = Some(Excuse::Remap);
        }
        let status = self.answers[a].status;
        if status == 429 || status == 401 {
            let standing = n.flights[i].standing.iter();
            let tainted = n
                .taint
                .iter()
                .chain(standing)
                .find(|t| counters.contains(&t.0));
            match blind.or(tainted.map(|t| t.1)) {
                Some(excuse) => self.excuse(excuse),
                None => self.fail(&trace, "the model refused a send no excuse covers"),
            }
        }
        if let (Kind::Counted, Some(excuse)) = (kind, blind) {
            for &c in &counters {
                n.excuse_from((c, excuse, start));
            }
        }
        let covers = n
            .taint
            .iter()
            .filter(|t| counters.contains(&t.0))
            .copied()
            .collect();
        let remapped = n.remapped.is_some();
        let f = &mut n.flights[i];
        f.blind = blind;
        f.answer = Some(a);
        f.remapped = remapped;
        f.counters = counters;
        f.covers = covers;
        trace
    }

    fn hear(&mut self, n: &mut State, i: usize, bare: bool) {
        let now = n.now;
        let f = n.flights[i].clone();
        let a = f.answer.expect("heard after it arrived");
        let report = if bare {
            None
        } else {
            self.answers[a].report.as_ref()
        };
        n.lock.heard(&f.permit, report, self.at(now));
        let Some(report) = report else {
            self.lost_refusal(n, i);
            return;
        };
        n.flights[i].reported = true;
        n.named[f.endpoint] = Some(f.counters.clone());
        if let (Some(moved), true) = (&mut n.remapped, f.remapped) {
            moved.remove(&f.endpoint);
        }
        for &c in &f.counters {
            match n.held.get(&c) {
                // Rule 7 drops its hits and still counts the send
                // itself and takes its restriction: its own excuse ends.
                Some(&start) if f.start < start => {
                    self.reached.insert(Goal::Dropped);
                    n.taint.retain(|t| !(t.0 == c && t.2 == f.start));
                }
                _ => {
                    n.held.insert(c, f.start);
                    for t in f.covers.iter().filter(|t| t.0 == c) {
                        n.taint.remove(t);
                    }
                }
            }
        }
        for r in &report.rules {
            let named = f
                .counters
                .iter()
                .find(|&&c| self.counters[usize::from(c)].rule == r.name);
            let Some(&c) = named else {
                continue;
            };
            for (limit, state) in r.limits.iter().zip(&r.state) {
                if state.restricted_secs > 0 {
                    let secs = i64::try_from(state.restricted_secs).expect("a day at most");
                    n.restriction = Some((c, now + secs * 1000));
                }
                if state.hits < limit.max_hits {
                    continue;
                }
                match n.fill {
                    None => n.fill = Some((c, 1, now)),
                    Some((held, 2, since))
                        if held == c && f.start >= since && self.answers[a].status < 400 =>
                    {
                        self.reached.insert(Goal::Refilled);
                    }
                    Some(_) => {}
                }
            }
        }
    }

    /// A refusal heard with no headers, or never heard, restricted what
    /// no report shows.
    fn lost_refusal(&mut self, n: &mut State, i: usize) {
        let f = &n.flights[i];
        if f.answer.is_some_and(|a| self.answers[a].status == 429) {
            let taints: Vec<_> = f
                .counters
                .iter()
                .map(|&c| (c, Excuse::LostRefusal, f.start))
                .collect();
            for t in taints {
                n.excuse_from(t);
            }
        }
    }

    fn end(&mut self, n: &mut State, i: usize) {
        let f = n.flights.remove(i);
        n.lock.ended(&f.permit, self.at(n.now));
        if f.reported {
            return;
        }
        match f.permit.kind() {
            Kind::Counted => {
                n.quiet.insert(self.spec.endpoints[f.endpoint].0, n.now);
            }
            Kind::Probe => {
                n.silent.insert(f.endpoint);
            }
        }
    }
}

fn bucket_name((bucket, phase): (Ms, Ms)) -> String {
    match bucket {
        1 => "a sliding window".to_string(),
        _ => format!("a one-second bucket at phase {phase} ms"),
    }
}

fn speed() -> &'static Speed {
    if std::env::var_os("EXH").is_some_and(|v| v == "1") {
        &WHOLE
    } else {
        &CUT
    }
}

/// What one world's search found.
#[derive(Default)]
struct Found {
    states: u64,
    secs: f64,
    reached: BTreeSet<Goal>,
    excused: BTreeMap<Excuse, u64>,
}

/// One world's search under one bucket: what it found, or the
/// counterexample's trace.
fn search(
    spec: &Spec,
    speed: &Speed,
    base: Instant,
    (bucket, phase): (Ms, Ms),
) -> Result<Found, String> {
    let began = Instant::now();
    let mut search = Search {
        spec,
        speed,
        base,
        keys: spec
            .endpoints
            .iter()
            .map(|&(r, a)| endpoint_key(r, a))
            .collect(),
        fates: fates(),
        counters: Vec::new(),
        answers: Vec::new(),
        answer_ids: HashMap::new(),
        seen: HashSet::new(),
        states: 0,
        reached: BTreeSet::new(),
        excused: BTreeMap::new(),
        bucket: bucket_name((bucket, phase)),
    };
    let start = State {
        now: 0,
        idle: 0,
        starts: 0,
        last_start: None,
        server: Server::new(spec.world(bucket, phase)),
        lock: Interlock::new(&spec.declared),
        flights: Vec::new(),
        named: vec![None; spec.endpoints.len()],
        held: BTreeMap::new(),
        taint: BTreeSet::new(),
        remapped: None,
        fill: None,
        restriction: None,
        quiet: BTreeMap::new(),
        silent: BTreeSet::new(),
    };
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| search.run(start)));
    ran.map_err(|e| match e.downcast::<String>() {
        Ok(trace) => *trace,
        Err(_) => "a panic with no message".to_string(),
    })?;
    Ok(Found {
        states: search.states,
        secs: began.elapsed().as_secs_f64(),
        reached: search.reached,
        excused: search.excused,
    })
}

#[test]
fn every_ordering_in_small_worlds_keeps_the_interlocks_rules() {
    let speed = speed();
    let base = Instant::now();
    let began = Instant::now();
    let worlds = worlds();
    let buckets: Vec<_> = std::iter::once((1, 0))
        .chain(speed.phases.iter().map(|&p| (1000, p)))
        .collect();
    let jobs: Vec<_> = (0..worlds.len())
        .flat_map(|w| buckets.iter().map(move |&b| (w, b)))
        .collect();
    // The jobs on every core; each ends with what it found or with a
    // counterexample, and the first in the worlds' order is the test's.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                loop {
                    let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(w, bucket)) = jobs.get(j) else {
                        break;
                    };
                    let found = search(&worlds[w], speed, base, bucket);
                    results
                        .lock()
                        .expect("no job panics holding it")
                        .push((j, found));
                }
            });
        }
    });
    let mut results = results.into_inner().expect("every job ended");
    results.sort_by_key(|(j, _)| *j);
    let mut found: Vec<Found> = worlds.iter().map(|_| Found::default()).collect();
    let mut missed = Vec::new();
    for (j, result) in results {
        let (w, bucket) = jobs[j];
        let world = &mut found[w];
        let job = result.unwrap_or_else(|trace| panic!("{trace}"));
        for (goal, name) in GOALS {
            if worlds[w].goals.contains(&goal) && !job.reached.contains(&goal) {
                let (spec, bucket) = (worlds[w].name, bucket_name(bucket));
                missed.push(format!("{spec}, {bucket}: {name}"));
            }
        }
        world.states += job.states;
        world.secs += job.secs;
        world.reached.extend(job.reached);
        for (excuse, count) in job.excused {
            *world.excused.entry(excuse).or_default() += count;
        }
    }
    for (spec, found) in worlds.iter().zip(&found) {
        println!(
            "{}: {} states, {:.2} s",
            spec.name, found.states, found.secs
        );
        for (goal, name) in GOALS {
            let mark = if found.reached.contains(&goal) {
                "reached"
            } else {
                "not reached"
            };
            println!("  {mark}: {name}");
        }
        for (excuse, name) in EXCUSES {
            let count = found.excused.get(&excuse).copied().unwrap_or(0);
            println!("  {count} {name}");
        }
    }
    let total: u64 = found.iter().map(|f| f.states).sum();
    println!(
        "all worlds: {total} states, {:.2} s",
        began.elapsed().as_secs_f64()
    );
    assert!(missed.is_empty(), "goals not reached: {missed:#?}");
}
