//! The world the search drives: the daemon's sending rules (rules 1, 3, 4,
//! and the part of rule 2 that decides a route's first method) over the
//! server, with the events the brief names.
//!
//! The model has one account and one server policy `P`; up to two routes
//! both answer under `P` (N6), so a second route "turns out to share the
//! lane". A route starts on a lane of its own; any report names `P` and
//! moves it to `P`'s lane.

use crate::ladder::{self, Ans, Closure};
use crate::lane::{self, CountReading, HeldReport, Padding, SendView};
use crate::policy::{Ms, PolicyDef};
use crate::server::{Expiry, Server, ServerAnswer, Src};
use crate::when::{self, Verdict, WhenInput};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LaneKey {
    Own(u8),
    Pol,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    Head,
    Get,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reply {
    /// The server's own answer, headers and all (a 2xx or GGG's 429).
    Report,
    /// A 2xx whose rate-limit headers cannot be used (rule 7). The server
    /// counted it.
    NoReport2xx,
    /// A 5xx with no rate-limit headers (N35). The server counted it.
    NoReport5xx,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ev {
    /// Time advances to the instant the rules let `route` start, and its
    /// send starts; it reaches the server at once unless `defer`.
    Start { route: u8, defer: bool },
    /// A deferred send reaches the server now.
    Arrive { send: u16 },
    /// A deferred send reaches the origin now, which answers it with a
    /// headerless 503 and does not count it (N35's other reading).
    ArriveUncounted { send: u16 },
    /// An arrived send's answer comes now.
    Answer { send: u16, reply: Reply },
    /// Time advances to the send's deadline and it is cut, arrived or not.
    Lose { send: u16 },
    /// Another client on the account spends a hit now (N23).
    Foreign,
    /// Time advances to a moment something can change.
    Tick { to: Ms },
    /// The daemon restarts: memory lost, closures kept on disk.
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Guard {
    InFlight,
    Unreached,
    Buffer,
    Spacing,
}

pub const GUARDS: [Guard; 4] = [Guard::InFlight, Guard::Unreached, Guard::Buffer, Guard::Spacing];

#[derive(Clone, Debug)]
pub struct Config {
    pub policy: PolicyDef,
    pub routes: u8,
    /// Routes the table flags as taking no HEAD (profile, league, token).
    pub flagged: Vec<bool>,
    /// Model rule 2's opening HEAD (free, N24) for unflagged routes.
    pub head: bool,
    pub one_in_flight: bool,
    pub unreached_wait: Ms,
    pub buffer: Ms,
    pub spacing: Ms,
    pub reading: CountReading,
    pub padding: Padding,
    pub expiry: Expiry,
    pub count_429: bool,
    /// Offer `ArriveUncounted` (a 503 the server did not count).
    pub uncounted_503: bool,
    /// Rule 4 in force (off: closures are never opened).
    pub ladder: bool,
    /// Round 4's fallback: a lane that draws a 429 pads every wait by
    /// `b + 1 s` for the rest of the lifetime (rules B and B2 only).
    pub fallback: bool,
    /// Record `IntoRestriction`.
    pub watch_restriction: bool,
    /// Round 3: run the surprise detectors at every report (they only
    /// log), and class an `Over` before the first (a) or (c) as
    /// `OverBeforeSurprise`.
    pub watch_surprise: bool,
    /// A wrong grid for the server (bucket sizes per window).
    pub server_buckets: Option<Vec<Ms>>,
    pub max_foreign: u8,
    pub max_restarts: u8,
    pub defer: bool,
    pub replies: Vec<Reply>,
    pub lose: bool,
    pub tick_k: usize,
    pub deadline: Ms,
    pub max_sends: u16,
}

impl Config {
    pub fn design(policy: PolicyDef, routes: u8) -> Config {
        Config {
            policy,
            routes,
            flagged: vec![false; routes as usize],
            head: true,
            one_in_flight: true,
            unreached_wait: 60_000,
            buffer: crate::policy::BUFFER,
            spacing: 200,
            reading: CountReading::Literal,
            padding: Padding::Port,
            // round 3: the reading the real journals fit is the default
            expiry: Expiry::Floor,
            count_429: true,
            uncounted_503: false,
            ladder: true,
            watch_restriction: false,
            watch_surprise: false,
            fallback: false,
            server_buckets: None,
            max_foreign: 1,
            max_restarts: 0,
            defer: true,
            replies: vec![Reply::Report, Reply::NoReport2xx],
            lose: true,
            tick_k: 3,
            deadline: 60_000,
            max_sends: 64,
        }
    }

    pub fn without(&self, g: Guard) -> Config {
        let mut c = self.clone();
        match g {
            Guard::InFlight => c.one_in_flight = false,
            Guard::Unreached => c.unreached_wait = 0,
            Guard::Buffer => c.buffer = 0,
            Guard::Spacing => c.spacing = 0,
        }
        c
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SendRec {
    pub id: u16,
    pub route: u8,
    pub method: Method,
    pub lifetime: u8,
    pub start: Ms,
    pub answer: Option<ServerAnswer>,
    pub end: Option<Ms>,
    pub reported: bool,
    pub lost: bool,
    pub ok2xx: bool,
    pub uncounted: bool,
    pub orphan: bool,
    // oracle: what the client held as the send started
    pub held_seq: Option<u32>,
    pub lane_routes: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LaneSt {
    pub key: LaneKey,
    pub report: Option<HeldReport>,
    /// oracle: the server's arrival order of the held report's request.
    pub held_seq: Option<u32>,
    pub run: u32,
    /// Round 4's fallback: a 429 came back on this lane in this lifetime.
    pub penalized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Client {
    pub lifetime: u8,
    pub route_lane: Vec<LaneKey>,
    pub opened: Vec<bool>,
    pub lanes: Vec<LaneSt>,
    pub last_start: Option<Ms>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Disk {
    pub closures: Vec<(LaneKey, Closure)>,
    pub global: Option<Closure>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Class {
    /// Over only by foreign hits after the last report: the design admits it.
    UnseenForeign,
    /// Over by own hits of a route not yet known to share: admitted.
    Unshared,
    /// Over by own hits of an earlier lifetime.
    EarlierLifetime,
    /// Over by the lane's own sends and the foreign hits it was told of.
    Over,
    /// Not an over: a GET that started after a restriction began reached
    /// the server while it was in force (recorded with `watch_restriction`).
    IntoRestriction,
    /// An `Over` before any report tripped detector (a) or (c)
    /// (`watch_surprise`): what a wrong grid costs before it is seen.
    OverBeforeSurprise,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub class: Class,
    pub window: usize,
    pub send: u16,
    pub at: Ms,
    pub own_lane: u32,
    pub own_life: u32,
    pub own_all: u32,
    pub foreign_known: u32,
    pub total: u32,
    pub max: u32,
}

impl Finding {
    /// By how many hits the lane's own sends exceed `max - foreign_known`.
    pub fn excess(&self) -> i64 {
        let own = match self.class {
            Class::Over | Class::OverBeforeSurprise => self.own_lane,
            Class::EarlierLifetime => self.own_all,
            Class::Unshared => self.own_life,
            Class::UnseenForeign => self.total,
            Class::IntoRestriction => return 0,
        };
        i64::from(own) + i64::from(if self.class == Class::UnseenForeign { 0 } else { self.foreign_known })
            - i64::from(self.max)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct World {
    pub now: Ms,
    pub client: Client,
    pub disk: Disk,
    pub server: Server,
    pub sends: Vec<SendRec>,
    pub foreign_used: u8,
    pub restarts_used: u8,
    /// The first send whose report tripped (a) or (c), and its detector;
    /// the first whose report tripped (b).
    pub surprise_ac: Option<(u16, char)>,
    pub surprise_b: Option<u16>,
}

impl World {
    pub fn new(cfg: &Config, phase: Vec<Ms>) -> World {
        let n = cfg.routes as usize;
        World {
            now: 0,
            client: Client {
                lifetime: 0,
                route_lane: (0..n).map(|r| LaneKey::Own(r as u8)).collect(),
                opened: vec![false; n],
                lanes: Vec::new(),
                last_start: None,
            },
            disk: Disk { closures: Vec::new(), global: None },
            server: {
                let mut s = Server::new(cfg.policy.clone(), phase, cfg.expiry);
                s.count_429 = cfg.count_429;
                s.buckets = cfg.server_buckets.clone();
                s
            },
            sends: Vec::new(),
            foreign_used: 0,
            restarts_used: 0,
            surprise_ac: None,
            surprise_b: None,
        }
    }

    fn lane(&self, key: LaneKey) -> Option<&LaneSt> {
        self.client.lanes.iter().find(|l| l.key == key)
    }

    fn lane_mut(&mut self, key: LaneKey) -> &mut LaneSt {
        if let Some(i) = self.client.lanes.iter().position(|l| l.key == key) {
            return &mut self.client.lanes[i];
        }
        self.client.lanes.push(LaneSt { key, report: None, held_seq: None, run: 0, penalized: false });
        self.client.lanes.sort_by_key(|l| l.key);
        let i = self.client.lanes.iter().position(|l| l.key == key).unwrap();
        &mut self.client.lanes[i]
    }

    fn closure(&self, key: LaneKey) -> Option<&Closure> {
        self.disk.closures.iter().find(|(k, _)| *k == key).map(|(_, c)| c)
    }

    /// The live sends of this lifetime on lane `key` (routes mapped to it now).
    fn lane_sends(&self, key: LaneKey) -> impl Iterator<Item = &SendRec> {
        let life = self.client.lifetime;
        self.sends
            .iter()
            .filter(move |s| s.lifetime == life && !s.orphan && self.client.route_lane[s.route as usize] == key)
    }

    fn in_flight(&self) -> impl Iterator<Item = &SendRec> {
        self.sends.iter().filter(|s| s.end.is_none() && !s.orphan)
    }

    pub fn method_for(&self, cfg: &Config, r: u8) -> Method {
        if cfg.head && !self.client.opened[r as usize] && !cfg.flagged[r as usize] {
            Method::Head
        } else {
            Method::Get
        }
    }

    /// The one function's inputs for route `r`, and its verdict.
    pub fn when_input(&self, cfg: &Config, r: u8) -> (WhenInput, bool) {
        let key = self.client.route_lane[r as usize];
        let views: Vec<SendView> = self
            .lane_sends(key)
            .map(|s| SendView { id: s.id as u64, start: s.start, end: s.end, counted: s.method == Method::Get, ok2xx: s.ok2xx })
            .collect();
        let lane_in_flight = views.iter().any(|v| v.end.is_none());
        // Rule 2: while the route's HEAD is out, its job waits on it.
        let head_out = self
            .lane_sends(key)
            .any(|s| s.route == r && s.method == Method::Head && s.end.is_none());
        let lane = self.lane(key);
        let padding = if cfg.fallback && lane.is_some_and(|l| l.penalized) { cfg.padding.penalized() } else { cfg.padding };
        let count = lane.and_then(|l| l.report.as_ref()).and_then(|rep| {
            lane::count_deadline(&cfg.policy, rep, &views, cfg.reading, cfg.buffer, padding)
        });
        let reached = lane.is_some_and(|l| l.report.is_some());
        let unreached = if reached || cfg.unreached_wait == 0 {
            None
        } else {
            let last = self
                .lane_sends(key)
                .filter(|s| s.method == Method::Get)
                .max_by_key(|s| s.id)
                .map(|s| (s.end, s.reported));
            lane::unreached_wait(last, cfg.unreached_wait)
        };
        let spacing = if cfg.spacing > 0 { when::spacing_term(self.client.last_start, cfg.spacing) } else { None };
        let mut trial_in_flight = false;
        let mut closure: Option<Ms> = None;
        let closures = if cfg.ladder { [self.closure(key), self.disk.global.as_ref()] } else { [None, None] };
        for c in closures {
            match ladder::closure_term(c) {
                Err(()) => trial_in_flight = true,
                Ok(Some(e)) => closure = Some(closure.map_or(e, |x: Ms| x.max(e))),
                Ok(None) => {}
            }
        }
        (
            WhenInput {
                now: self.now,
                lane_in_flight,
                one_in_flight: cfg.one_in_flight,
                trial_in_flight,
                count,
                unreached,
                spacing,
                closure,
            },
            head_out,
        )
    }

    pub fn when(&self, cfg: &Config, r: u8) -> Verdict {
        let (i, head_out) = self.when_input(cfg, r);
        if head_out {
            return Verdict::Blocked;
        }
        when::when_may_start(&i)
    }

    /// Which guards bind route `r` now: taking the guard out would let it
    /// start earlier (or at all).
    pub fn binding(&self, cfg: &Config, r: u8) -> Vec<Guard> {
        let base = self.when(cfg, r);
        GUARDS
            .iter()
            .copied()
            .filter(|&g| {
                let alt = self.when(&cfg.without(g), r);
                match (base, alt) {
                    (Verdict::Blocked, Verdict::At(_)) => true,
                    (Verdict::At(a), Verdict::At(b)) => b < a,
                    _ => false,
                }
            })
            .collect()
    }

    /// The latest instant time may advance to: no in-flight send passes its
    /// deadline unprocessed.
    fn cap(&self, cfg: &Config) -> Ms {
        self.in_flight().map(|s| s.start + cfg.deadline).min().unwrap_or(Ms::MAX)
    }

    pub fn enabled(&self, cfg: &Config) -> Vec<Ev> {
        let mut v = Vec::new();
        let cap = self.cap(cfg);
        if (self.sends.len() as u16) < cfg.max_sends {
            for r in 0..cfg.routes {
                if let Verdict::At(t) = self.when(cfg, r)
                    && t <= cap
                {
                    v.push(Ev::Start { route: r, defer: false });
                    if cfg.defer {
                        v.push(Ev::Start { route: r, defer: true });
                    }
                }
            }
        }
        for s in self.in_flight() {
            if self.now <= s.start + cfg.deadline {
                match &s.answer {
                    None => {
                        v.push(Ev::Arrive { send: s.id });
                        if cfg.uncounted_503 && s.method == Method::Get {
                            v.push(Ev::ArriveUncounted { send: s.id });
                        }
                    }
                    Some(a) => {
                        for &reply in &cfg.replies {
                            if reply == Reply::NoReport2xx && a.status != 200 {
                                continue;
                            }
                            if s.uncounted && reply != Reply::NoReport5xx {
                                continue;
                            }
                            v.push(Ev::Answer { send: s.id, reply });
                        }
                    }
                }
            }
            if cfg.lose {
                v.push(Ev::Lose { send: s.id });
            }
        }
        if self.foreign_used < cfg.max_foreign {
            v.push(Ev::Foreign);
        }
        if self.restarts_used < cfg.max_restarts {
            v.push(Ev::Restart);
        }
        let mut c: Vec<Ms> = Vec::new();
        for w in 0..self.server.policy.windows.len() {
            let g = self.server.bucket_end(w, self.now);
            c.push(g - 1);
            c.push(g);
            for h in &self.server.hits {
                let e = self.server.expiry_of(w, h.t);
                c.push(e - 1);
                c.push(e);
            }
        }
        if let crate::lane::Padding::Bucket(m) = cfg.padding {
            for w in 0..self.server.policy.windows.len() {
                let b = self.server.policy.fitted_bucket(w);
                let g = (self.now.div_euclid(b) + 1) * b;
                c.push(g - m - 1);
                c.push(g + m);
            }
        }
        for (_, cl) in &self.disk.closures {
            c.push(cl.end);
        }
        if let Some(g) = &self.disk.global {
            c.push(g.end);
        }
        c.retain(|&t| t > self.now && t <= cap);
        c.sort_unstable();
        c.dedup();
        c.truncate(cfg.tick_k);
        v.extend(c.into_iter().map(|to| Ev::Tick { to }));
        v
    }

    /// Whether a hand-written event can happen next: a tick to any later
    /// instant within the cap, every other event as `enabled` offers it.
    pub fn legal(&self, cfg: &Config, ev: Ev) -> bool {
        match ev {
            Ev::Tick { to } => to > self.now && to <= self.cap(cfg),
            _ => self.enabled(cfg).contains(&ev),
        }
    }

    /// Apply one event; return what the oracle found at a counted arrival.
    pub fn apply(&mut self, cfg: &Config, ev: Ev) -> Vec<Finding> {
        match ev {
            Ev::Start { route, defer } => {
                let Verdict::At(t) = self.when(cfg, route) else {
                    panic!("start of a blocked route")
                };
                self.now = t;
                let id = self.sends.len() as u16;
                let key = self.client.route_lane[route as usize];
                for (k, c) in self.disk.closures.iter_mut() {
                    if *k == key {
                        c.trial = Some(id as u64);
                    }
                }
                if let Some(g) = self.disk.global.as_mut() {
                    g.trial = Some(id as u64);
                }
                let lane_routes = (0..cfg.routes)
                    .filter(|&r| self.client.route_lane[r as usize] == key)
                    .fold(0u8, |m, r| m | (1 << r));
                let held_seq = self.lane(key).and_then(|l| l.held_seq);
                let method = self.method_for(cfg, route);
                self.sends.push(SendRec {
                    id,
                    route,
                    method,
                    lifetime: self.client.lifetime,
                    start: t,
                    answer: None,
                    end: None,
                    reported: false,
                    lost: false,
                    ok2xx: false,
                    uncounted: false,
                    orphan: false,
                    held_seq,
                    lane_routes,
                });
                self.client.last_start = Some(t);
                if defer { Vec::new() } else { self.arrive(cfg, id) }
            }
            Ev::Arrive { send } => self.arrive(cfg, send),
            Ev::ArriveUncounted { send } => {
                let a = self.server.arrive_uncounted_503(self.now);
                let s = &mut self.sends[send as usize];
                s.answer = Some(a);
                s.uncounted = true;
                Vec::new()
            }
            Ev::Answer { send, reply } => {
                let s = &self.sends[send as usize];
                let a = s.answer.clone().expect("answer before arrival");
                let (ans, report) = match reply {
                    Reply::Report => {
                        let ans = if a.status == 429 { Ans::Ggg429 { retry_after: a.retry_after } } else { Ans::Ok2xx };
                        (ans, Some(a))
                    }
                    Reply::NoReport2xx => (Ans::Ok2xx, None),
                    Reply::NoReport5xx => (Ans::Fail5xx, None),
                };
                let now = self.now;
                self.answered(cfg, send, now, ans, report);
                Vec::new()
            }
            Ev::Lose { send } => {
                let end = self.sends[send as usize].start + cfg.deadline;
                self.now = self.now.max(end);
                self.sends[send as usize].lost = true;
                let now = self.now;
                self.answered(cfg, send, now, Ans::None, None);
                Vec::new()
            }
            Ev::Foreign => {
                self.foreign_used += 1;
                self.server.arrive(self.now, Src::Foreign, true);
                Vec::new()
            }
            Ev::Tick { to } => {
                self.now = to;
                Vec::new()
            }
            Ev::Restart => {
                self.restarts_used += 1;
                for s in self.sends.iter_mut() {
                    if s.end.is_none() {
                        s.orphan = true;
                    }
                }
                let n = cfg.routes as usize;
                self.client = Client {
                    lifetime: self.client.lifetime + 1,
                    route_lane: (0..n).map(|r| LaneKey::Own(r as u8)).collect(),
                    opened: vec![false; n],
                    lanes: Vec::new(),
                    last_start: None,
                };
                for (_, c) in self.disk.closures.iter_mut() {
                    c.trial = None;
                }
                if let Some(g) = self.disk.global.as_mut() {
                    g.trial = None;
                }
                Vec::new()
            }
        }
    }

    fn arrive(&mut self, cfg: &Config, id: u16) -> Vec<Finding> {
        let s = self.sends[id as usize].clone();
        let now = self.now;
        let mut out = Vec::new();
        if s.method == Method::Get {
            let srv = &self.server;
            for (w, win) in srv.policy.windows.iter().enumerate() {
                let own = |h: &crate::server::Hit, f: &dyn Fn(u8, u8) -> bool| match h.src {
                    Src::Own { route, lifetime, .. } => f(route, lifetime),
                    Src::Foreign => false,
                };
                let own_lane = srv.count_where(w, now, |h| {
                    own(h, &|r, l| l == s.lifetime && s.lane_routes & (1 << r) != 0)
                }) + 1;
                let own_life = srv.count_where(w, now, |h| own(h, &|_, l| l == s.lifetime)) + 1;
                let own_all = srv.count_where(w, now, |h| own(h, &|_, _| true)) + 1;
                let foreign_known = match s.held_seq {
                    Some(q) => srv.count_where(w, now, |h| h.src == Src::Foreign && h.seq < q),
                    None => 0,
                };
                let total = srv.count_where(w, now, |_| true) + 1;
                let max = win.max;
                let class = if own_lane + foreign_known > max {
                    Some(if cfg.watch_surprise && self.surprise_ac.is_none() { Class::OverBeforeSurprise } else { Class::Over })
                } else if own_life + foreign_known > max {
                    Some(Class::Unshared)
                } else if own_all + foreign_known > max {
                    Some(Class::EarlierLifetime)
                } else if total > max {
                    Some(Class::UnseenForeign)
                } else {
                    None
                };
                if let Some(class) = class {
                    out.push(Finding {
                        class,
                        window: w,
                        send: id,
                        at: now,
                        own_lane,
                        own_life,
                        own_all,
                        foreign_known,
                        total,
                        max,
                    });
                }
            }
        }
        if cfg.watch_restriction && s.method == Method::Get {
            let srv = &self.server;
            for w in 0..srv.policy.windows.len() {
                if srv.restricted_until[w] > now && s.start >= srv.restricted_from[w] {
                    out.push(Finding {
                        class: Class::IntoRestriction,
                        window: w,
                        send: id,
                        at: now,
                        own_lane: 0,
                        own_life: 0,
                        own_all: 0,
                        foreign_known: 0,
                        total: 0,
                        max: srv.policy.windows[w].max,
                    });
                }
            }
        }
        let a = self.server.arrive(
            now,
            Src::Own { send: id as u64, route: s.route, lifetime: s.lifetime },
            s.method == Method::Get,
        );
        self.sends[id as usize].answer = Some(a);
        out
    }

    fn answered(&mut self, _cfg: &Config, id: u16, now: Ms, ans: Ans, report: Option<ServerAnswer>) {
        let (route, method, start) = {
            let s = &mut self.sends[id as usize];
            s.end = Some(now);
            s.ok2xx = ans == Ans::Ok2xx;
            s.reported = report.is_some();
            (s.route, s.method, s.start)
        };
        if let Some(rep) = report {
            // Any report names the policy: the route moves to its lane.
            self.client.route_lane[route as usize] = LaneKey::Pol;
            if _cfg.watch_surprise {
                let m = match _cfg.padding {
                    Padding::Bucket(m) => m,
                    _ => 250,
                };
                let views: Vec<SendView> = self
                    .lane_sends(LaneKey::Pol)
                    .map(|s| SendView { id: s.id as u64, start: s.start, end: s.end, counted: s.method == Method::Get, ok2xx: s.ok2xx })
                    .collect();
                let req = SendView { id: id as u64, start, end: Some(now), counted: method == Method::Get, ok2xx: ans == Ans::Ok2xx };
                let d = crate::surprise::detect(&_cfg.policy, &req, method == Method::Get, rep.status, &rep.hits, &rep.restricted, &views, m);
                if self.surprise_ac.is_none() && d.any_a_or_c() {
                    self.surprise_ac = Some((id, if d.restricted { 'a' } else { 'c' }));
                }
                if self.surprise_b.is_none() && d.above.iter().any(|&x| x) {
                    self.surprise_b = Some(id);
                }
            }
            let lane = self.lane_mut(LaneKey::Pol);
            if rep.status == 429 {
                lane.penalized = true;
            }
            if lane::accepts(lane.report.as_ref(), id as u64) {
                lane.report = Some(HeldReport {
                    req: id as u64,
                    req_start: start,
                    received: now,
                    hits: rep.hits.clone(),
                    restricted: rep.restricted.clone(),
                });
                lane.held_seq = Some(rep.seq);
            }
        }
        if method == Method::Head {
            self.client.opened[route as usize] = true;
        }
        if !_cfg.ladder {
            return;
        }
        // The ladder: only the trial's answer changes a closure.
        let mut trial_of_some = false;
        let mut keep = Vec::new();
        for (k, c) in self.disk.closures.drain(..) {
            if c.trial == Some(id as u64) {
                trial_of_some = true;
                if let Some(next) = ladder::on_trial_answer(&c, ans, now) {
                    keep.push((k, next));
                }
            } else {
                keep.push((k, c));
            }
        }
        self.disk.closures = keep;
        if let Some(g) = self.disk.global
            && g.trial == Some(id as u64)
        {
            trial_of_some = true;
            self.disk.global = ladder::on_trial_answer(&g, ans, now);
        }
        if !trial_of_some {
            let key = self.client.route_lane[route as usize];
            let has = self.closure(key).is_some();
            let lane = self.lane_mut(key);
            let mut run = lane.run;
            let opened = ladder::open_on(ans, &mut run, now);
            lane.run = run;
            if let Some((c, global)) = opened {
                if global {
                    if self.disk.global.is_none() {
                        self.disk.global = Some(c);
                    }
                } else if !has {
                    self.disk.closures.push((key, c));
                    self.disk.closures.sort_by_key(|(k, _)| *k);
                }
            }
        }
    }

    /// One line of a printed sequence: the event as applied.
    pub fn describe(&self, cfg: &Config, ev: Ev, found: &[Finding]) -> String {
        let t = self.now;
        let mut line = match ev {
            Ev::Start { route, defer } => {
                let s = self.sends.last().unwrap();
                format!(
                    "t={t:>7} start  #{} R{} {:?}{} (lane {:?})",
                    s.id,
                    route,
                    s.method,
                    if defer { ", arrives later" } else { ", arrives now" },
                    self.client.route_lane[route as usize]
                )
            }
            Ev::Arrive { send } => format!("t={t:>7} arrive #{send}"),
            Ev::ArriveUncounted { send } => format!("t={t:>7} arrive #{send}, origin answers 503, not counted"),
            Ev::Answer { send, reply } => {
                let a = self.sends[send as usize].answer.as_ref().unwrap();
                format!(
                    "t={t:>7} answer #{send} {:?}: status {} hits {:?} restricted {:?}",
                    reply, a.status, a.hits, a.restricted
                )
            }
            Ev::Lose { send } => format!("t={t:>7} lost   #{send} (deadline)"),
            Ev::Foreign => format!("t={t:>7} foreign hit"),
            Ev::Tick { .. } => format!("t={t:>7} tick"),
            Ev::Restart => format!("t={t:>7} restart"),
        };
        if let Ev::Answer { send, .. } = ev {
            if let Some((s, k)) = self.surprise_ac
                && s == send
            {
                line += &format!("  ** surprise ({k}) first tripped here");
            }
            if self.surprise_b == Some(send) {
                line += "  ** surprise (b) first tripped here";
            }
        }
        if let Ev::Start { .. } | Ev::Arrive { .. } = ev {
            let s = if let Ev::Arrive { send } = ev { &self.sends[send as usize] } else { self.sends.last().unwrap() };
            if let Some(a) = &s.answer {
                line += &format!("  [server counts {:?}, status {}]", a.hits, a.status);
            }
        }
        if let Some(l) = self.lane(LaneKey::Pol)
            && let Some(r) = &l.report
        {
            let views: Vec<SendView> = self
                .lane_sends(LaneKey::Pol)
                .map(|s| SendView { id: s.id as u64, start: s.start, end: s.end, counted: s.method == Method::Get, ok2xx: s.ok2xx })
                .collect();
            let (c, as_of) = lane::count(r, &views, cfg.reading);
            line += &format!("  {{P lane: report #{} count {:?} as_of {}}}", r.req, c, as_of);
        }
        for f in found {
            if f.class == Class::IntoRestriction {
                line += &format!("\n          -- IntoRestriction window {}: a GET started after the restriction began and reached the server while it held", f.window);
                continue;
            }
            line += &format!(
                "\n          !! {:?} window {} ({}:{}s): own on lane {}, own this lifetime {}, own all {}, foreign known {}, total {} > max {} (excess {})",
                f.class,
                f.window,
                cfg.policy.windows[f.window].max,
                cfg.policy.windows[f.window].period / 1000,
                f.own_lane,
                f.own_life,
                f.own_all,
                f.foreign_known,
                f.total,
                f.max,
                f.excess()
            );
        }
        line
    }
}

/// Replay `evs` from a fresh world; the printed sequence.
pub fn replay(cfg: &Config, phase: &[Ms], evs: &[Ev]) -> (String, Vec<Finding>) {
    let mut w = World::new(cfg, phase.to_vec());
    let mut out = format!(
        "policy {} {} | phase {:?} | routes {} flagged {:?} | in-flight guard {} | unreached wait {} | buffer {} | spacing {} | reading {:?} | padding {:?} | expiry {:?} | 429s counted {} | ladder {} | uncounted 503 offered {}\n",
        cfg.policy.name,
        cfg.policy.spec(),
        phase,
        cfg.routes,
        cfg.flagged,
        cfg.one_in_flight,
        cfg.unreached_wait,
        cfg.buffer,
        cfg.spacing,
        cfg.reading,
        cfg.padding,
        cfg.expiry,
        cfg.count_429,
        cfg.ladder,
        cfg.uncounted_503
    );
    let mut all = Vec::new();
    for &ev in evs {
        if !w.legal(cfg, ev) {
            out += &format!("(the next event, {}, is not possible here under these rules: the sequence stops)\n", compact(&[ev]));
            break;
        }
        let f = w.apply(cfg, ev);
        out += &w.describe(cfg, ev, &f);
        out.push('\n');
        all.extend(f);
    }
    (out, all)
}

/// The compact form `lanes replay --events` reads: `S0` (route 0 starts and
/// arrives), `S1d` (starts, arrives later), `A3` (send 3 arrives), `R3r` /
/// `R32` / `R35` (send 3 answered with its report / a 2xx without a usable
/// one / a 5xx without one), `L3` (send 3 lost at its deadline), `F`
/// (foreign hit), `T15000` (time advances to 15000 ms), `X` (restart).
pub fn compact(evs: &[Ev]) -> String {
    evs.iter()
        .map(|e| match *e {
            Ev::Start { route, defer } => format!("S{route}{}", if defer { "d" } else { "" }),
            Ev::Arrive { send } => format!("A{send}"),
            Ev::ArriveUncounted { send } => format!("U{send}"),
            Ev::Answer { send, reply } => format!(
                "R{send}{}",
                match reply {
                    Reply::Report => "r",
                    Reply::NoReport2xx => "2",
                    Reply::NoReport5xx => "5",
                }
            ),
            Ev::Lose { send } => format!("L{send}"),
            Ev::Foreign => "F".into(),
            Ev::Tick { to } => format!("T{to}"),
            Ev::Restart => "X".into(),
        })
        .collect::<Vec<_>>()
        .join(",")
}

pub fn parse_events(s: &str) -> Vec<Ev> {
    s.split(',')
        .filter(|x| !x.is_empty())
        .map(|x| {
            let (head, rest) = x.split_at(1);
            match head {
                "S" => {
                    let defer = rest.ends_with('d');
                    Ev::Start { route: rest.trim_end_matches('d').parse().unwrap(), defer }
                }
                "A" => Ev::Arrive { send: rest.parse().unwrap() },
                "U" => Ev::ArriveUncounted { send: rest.parse().unwrap() },
                "R" => {
                    let (n, k) = rest.split_at(rest.len() - 1);
                    let reply = match k {
                        "r" => Reply::Report,
                        "2" => Reply::NoReport2xx,
                        "5" => Reply::NoReport5xx,
                        _ => panic!("reply {k}"),
                    };
                    Ev::Answer { send: n.parse().unwrap(), reply }
                }
                "L" => Ev::Lose { send: rest.parse().unwrap() },
                "F" => Ev::Foreign,
                "T" => Ev::Tick { to: rest.parse().unwrap() },
                "X" => Ev::Restart,
                _ => panic!("event {x}"),
            }
        })
        .collect()
}

/// How a random choice `c` picks among the enabled events: a quarter of the
/// choices start a send that arrives at once, a quarter answer one with its
/// report (when such events are enabled), the rest are uniform. Biased so
/// that random cases fill the windows of the large policies.
pub fn pick(en: &[Ev], c: u64) -> Ev {
    let k = c % 4;
    let rest = c / 4;
    if k == 0 {
        let s: Vec<&Ev> = en.iter().filter(|e| matches!(e, Ev::Start { defer: false, .. })).collect();
        if !s.is_empty() {
            return *s[(rest % s.len() as u64) as usize];
        }
    } else if k == 1 {
        let s: Vec<&Ev> = en.iter().filter(|e| matches!(e, Ev::Answer { reply: Reply::Report, .. })).collect();
        if !s.is_empty() {
            return *s[(rest % s.len() as u64) as usize];
        }
    }
    en[(rest % en.len() as u64) as usize]
}
