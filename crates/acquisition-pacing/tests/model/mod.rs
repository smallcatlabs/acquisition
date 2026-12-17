//! A model of the server side of GGG's rate limiting (layer 2 and its
//! timing buckets, layer 3), written from the numbered claims of
//! `docs/design/network-ground-truth.md` alone: given a world and a
//! request arriving at an instant, it answers with a status and the
//! headers GGG would send, and it says what it would refuse. It reads
//! nothing of the crate under test.
//!
//! Time is whole milliseconds the caller passes, the instant a request
//! reaches the server; there is no clock, no randomness and no I/O.
//!
//! # Claims used
//!
//! - N5: the header grammar (`X-Rate-Limit-Policy`, `-Rules`,
//!   `-<rule>`, `-<rule>-State`, `Retry-After` in seconds on a 429).
//! - N6: one policy name is one set of counters, whatever the route;
//!   different names count apart.
//! - N8, N37: a rule is Account-, Ip- or Client-scoped, and an Account
//!   rule counts per account.
//! - N9: a policy's rules, and the policy a route is under, can change
//!   between two requests (`reshape`, `remap`).
//! - N12, N62: a hit is counted from the start of its bucket on a grid
//!   fixed to UTC until one period after that start; the measured
//!   buckets (5 s for a short window, 60 s for the 60 s and 300 s ones).
//! - N23, N33, N39, N41: the observed policies, rules and windows
//!   (`world::observed`).
//! - N24, N39, N40, N41: a HEAD answers 204 and is free on most routes,
//!   answers 200 and is counted on `/account/leagues`; the legacy
//!   route's free HEAD answers 200.
//! - N24: counters live on the server, so another client's hits are in
//!   them (`foreign_hit`).
//! - N25: the state header is post-increment, one per counted request.
//! - N27: a 429 spends the violated policy's budget: a refused request
//!   is counted.
//! - N34: a request without a valid token is answered 401 with no
//!   rate-limit header.
//! - N38: `/profile` has no policy: its GET answers 200 with no header,
//!   its HEAD 403.
//! - N48: GGG's own 429 carries the full header set.
//!
//! # Readings the claims leave open (decision 5: the one refusing more)
//!
//! 1. A window's bucket where none was measured (N12 names four
//!    policies, N62 measures some windows; character-list's 10 s window
//!    "does not round up, and no more"; the PoE2, legacy and token
//!    windows are unmeasured). Readings: the measured analogue's
//!    bucket, or any smaller one. Taken: 1 ms, an exact sliding window,
//!    which keeps a hit longest of the grid readings N62 leaves.
//! 2. N13's advice (add a whole bucket) and N31's round-up reading keep
//!    a hit past its period. N62 refutes that on every measured window,
//!    so the model never counts a hit beyond its period; an unmeasured
//!    window takes reading 1, not a round-up.
//! 3. Whether a refused request is counted (N27 says it spends the
//!    budget; N25 never saw one). Taken: counted, on every counter of
//!    its policy.
//! 4. Whether a counted request refused while a restriction stands
//!    restarts it. Taken: it restarts the restriction of every window
//!    that is restricted or over its limit.
//! 5. Whether a free HEAD is refused while a restriction stands.
//!    Taken: answered 429 with the full set, and not counted.
//! 6. Whether one window over its limit refuses the policy or the rule.
//!    Taken: the policy, on every rule and key the request counts on.
//! 7. A HEAD on an unsampled route (the token endpoint). Taken:
//!    counted, as N39's.
//! 8. Q11, whether a 401 counts. Taken: counted on the policy's
//!    counters it can name (Ip and Client rules); with no account there
//!    is no Account counter to name.
//! 9. What `restriction-active` reports. Taken: the seconds left,
//!    rounded up, and the same for `Retry-After`, the longest left on
//!    the request's counters. Neither changes what is refused.
//! 10. After `reshape`, the hits stay, and a restriction stays with the
//!     window of the same period; one whose window went keeps refusing
//!     until it ends.
//! 11. Comma lists carry no space, as N37 and N60 recorded them (N23's
//!     table writes one).
//!
//! # Not modelled
//!
//! Cloudflare (layer 1), the invalid-request budget's threshold (N27),
//! revocation (N10), the 503 of N35, the 400 of N60 (a counted request
//! answered 200 here), bodies, latency and the client's clock.

mod tests;
pub mod world;

use std::collections::BTreeMap;

/// Whole milliseconds; by default UTC milliseconds (`World::utc_at_zero`).
pub type Ms = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    Head,
    Get,
    Post,
}

#[derive(Clone, Copy, Debug)]
pub struct Request<'a> {
    pub method: Method,
    pub route: &'a str,
    /// The account the bearer token names; `None` is no valid token.
    pub account: Option<&'a str>,
    pub at: Ms,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

impl Answer {
    /// A header's value, its name matched without regard to case
    /// (N5's names; N38 records them lowercased).
    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self
            .headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name));
        found.map(|(_, v)| v.as_str())
    }
}

/// A rule's scope (N8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    Account,
    Ip,
    Client,
}

/// One `hits:period:restriction` triplet (N5) and its bucket (N12, N62).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Window {
    pub hits: u32,
    pub period_s: i64,
    pub restriction_s: i64,
    /// 1 is an exact sliding window (reading 1).
    pub bucket_ms: Ms,
}

impl Window {
    /// A triplet in N5's order, and its bucket (N12, N62).
    pub const fn new(hits: u32, period_s: i64, restriction_s: i64, bucket_ms: Ms) -> Window {
        Window {
            hits,
            period_s,
            restriction_s,
            bucket_ms,
        }
    }
}

/// A rule: its header name, its scope and its windows (N5, N8, N30).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Rule {
    pub name: String,
    pub scope: Scope,
    pub windows: Vec<Window>,
}

/// What a HEAD on a route does (N24, N38, N39).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Head {
    /// Answered with this status and the full set, never counted (N24).
    Free(u16),
    /// Answered with this status and counted like a GET (N39).
    Counted(u16),
    /// Answered with this status and no header (N38).
    Refused(u16),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Route {
    /// `None`: not rate limited (N38).
    pub policy: Option<String>,
    pub head: Head,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct World {
    /// Policy name to its rules, in header order (N5, N6).
    pub policies: BTreeMap<String, Vec<Rule>>,
    pub routes: BTreeMap<String, Route>,
    /// The key of every Ip-scoped counter (N8, N33).
    pub address: String,
    /// The key of every Client-scoped counter (N8; none observed, N23).
    pub client: String,
    /// The UTC millisecond that model time 0 is; the grid is UTC (N62).
    pub utc_at_zero: Ms,
    /// How long the server remembers a hit; at least the longest
    /// period. Counters persist across a client's restarts (N24).
    pub memory_ms: Ms,
}

/// One counter: a policy's rule for one key (N6, N8, N37).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CounterId {
    pub policy: String,
    pub rule: String,
    pub key: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
struct Counter {
    /// Arrival instants of the counted hits, in order.
    hits: Vec<Ms>,
    /// A window's period in seconds to the instant its restriction ends.
    restricted: BTreeMap<i64, Ms>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Server {
    world: World,
    counters: BTreeMap<CounterId, Counter>,
    now: Ms,
}

fn ceil_s(ms: Ms) -> i64 {
    (ms + 999).div_euclid(1000)
}

impl Server {
    /// A server with no hits on any counter (N24: a fresh world).
    pub fn new(world: World) -> Server {
        Server {
            world,
            counters: BTreeMap::new(),
            now: Ms::MIN,
        }
    }

    /// The request arrives at `req.at`, never earlier than the last.
    /// Each rule below cites its claim.
    pub fn request(&mut self, req: Request) -> Answer {
        self.advance(req.at);
        let at = req.at;
        let route = self.route(req.route).clone();
        // N38: a route with no policy answers with no header.
        let Some(policy) = route.policy else {
            let status = match (req.method, route.head) {
                (Method::Head, Head::Refused(s) | Head::Free(s) | Head::Counted(s)) => s,
                _ => 200,
            };
            return Answer {
                status,
                headers: Vec::new(),
            };
        };
        // N24, N39: whether this request is a hit.
        let counted = match (req.method, route.head) {
            (Method::Head, Head::Refused(s)) => {
                return Answer {
                    status: s,
                    headers: Vec::new(),
                };
            }
            (Method::Head, Head::Free(_)) => false,
            _ => true,
        };
        let ids = self.counters(req.route, req.account);
        // N34: no valid token, no header; Q11 (reading 8) counts it.
        if self.needs_account(&policy) && req.account.is_none() {
            for id in &ids {
                self.hit(id, at, false);
            }
            return Answer {
                status: 401,
                headers: Vec::new(),
            };
        }
        // N25, N62: over the limit is a counted request arriving when a
        // window already holds its hits; N5: or a restriction stands.
        let refused = self.refuses(&ids, at, counted);
        if counted {
            // N25: post-increment; N27 (reading 3): a 429 counts too.
            for id in &ids {
                self.hit(id, at, refused);
            }
        }
        let mut headers = vec![
            ("X-Rate-Limit-Policy".to_string(), policy.clone()),
            ("X-Rate-Limit-Rules".to_string(), self.rule_names(&policy)),
        ];
        // N5, N48: every answer under a policy carries the full set.
        for id in &ids {
            let (limits, state) = self.rule_headers(id, at);
            headers.push((format!("X-Rate-Limit-{}", id.rule), limits));
            headers.push((format!("X-Rate-Limit-{}-State", id.rule), state));
        }
        if refused {
            // N5: Retry-After in seconds; reading 9: the longest left.
            let left = ids.iter().map(|id| self.restriction_left(id, at)).max();
            headers.push((
                "Retry-After".to_string(),
                ceil_s(left.unwrap_or(0)).to_string(),
            ));
            return Answer {
                status: 429,
                headers,
            };
        }
        // N24, N39, N40: HEAD 204 (or the route's), GET and POST 200.
        let status = match (req.method, route.head) {
            (Method::Head, Head::Free(s) | Head::Counted(s)) => s,
            _ => 200,
        };
        Answer { status, headers }
    }

    /// Would a counted request on this route arriving at `at` be
    /// refused (N5's 429, or N34's 401)? Asks; changes nothing.
    pub fn would_refuse(&self, route: &str, account: Option<&str>, at: Ms) -> bool {
        let Some(policy) = &self.route(route).policy else {
            return false; // N38
        };
        if self.needs_account(policy) && account.is_none() {
            return true; // N34
        }
        self.refuses(&self.counters(route, account), at, true)
    }

    /// The counters a request on this route counts against: one per
    /// rule of its policy, keyed by account, address or client (N6, N8,
    /// N37). An Account rule with no account names none.
    pub fn counters(&self, route: &str, account: Option<&str>) -> Vec<CounterId> {
        let Some(policy) = &self.route(route).policy else {
            return Vec::new(); // N38
        };
        let rules = self
            .world
            .policies
            .get(policy)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let key = |scope: Scope| match scope {
            Scope::Account => account.map(str::to_string),
            Scope::Ip => Some(self.world.address.clone()),
            Scope::Client => Some(self.world.client.clone()),
        };
        rules
            .iter()
            .filter_map(|r| {
                let key = key(r.scope)?;
                Some(CounterId {
                    policy: policy.clone(),
                    rule: r.name.clone(),
                    key,
                })
            })
            .collect()
    }

    /// A hit by someone else on the same account or address (N24's
    /// residue, N23: no Client rule, so other tools share the account's
    /// counters). Counted like the client's own, a hit over the limit
    /// restricting the window (N27, reading 3).
    pub fn foreign_hit(&mut self, counter: &CounterId, at: Ms) {
        self.advance(at);
        self.hit(counter, at, false);
    }

    /// The server changes a policy's rules between two requests (N9).
    /// Hits and restrictions stay (reading 10).
    pub fn reshape(&mut self, policy: &str, rules: Vec<Rule>, at: Ms) {
        self.advance(at);
        self.world.policies.insert(policy.to_string(), rules);
    }

    /// The server moves a route to another policy (N9); a route it did
    /// not have takes a counted HEAD (reading 7).
    pub fn remap(&mut self, route: &str, policy: &str, at: Ms) {
        self.advance(at);
        let head = self
            .world
            .routes
            .get(route)
            .map_or(Head::Counted(200), |r| r.head);
        let route_spec = Route {
            policy: Some(policy.to_string()),
            head,
        };
        self.world.routes.insert(route.to_string(), route_spec);
    }

    fn route(&self, route: &str) -> &Route {
        self.world
            .routes
            .get(route)
            .unwrap_or_else(|| panic!("the world has no route {route}"))
    }

    fn rules(&self, id: &CounterId) -> &[Window] {
        let rules = self
            .world
            .policies
            .get(&id.policy)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        rules
            .iter()
            .find(|r| r.name == id.rule)
            .map_or(&[], |r| r.windows.as_slice())
    }

    fn needs_account(&self, policy: &str) -> bool {
        let rules = self
            .world
            .policies
            .get(policy)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        rules.iter().any(|r| r.scope == Scope::Account)
    }

    fn rule_names(&self, policy: &str) -> String {
        let rules = self
            .world
            .policies
            .get(policy)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        rules
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join(",")
    }

    /// N62: a hit counts from its bucket's start on the UTC grid until
    /// one period after that start, exclusive.
    fn count(&self, id: &CounterId, w: &Window, at: Ms) -> u32 {
        let Some(c) = self.counters.get(id) else {
            return 0;
        };
        let grid = |t: Ms| t - (t + self.world.utc_at_zero).rem_euclid(w.bucket_ms);
        let live = c
            .hits
            .iter()
            .filter(|&&t| t <= at && at < grid(t) + w.period_s * 1000);
        live.count() as u32
    }

    fn restriction_left(&self, id: &CounterId, at: Ms) -> Ms {
        let Some(c) = self.counters.get(id) else {
            return 0;
        };
        c.restricted
            .values()
            .map(|&until| (until - at).max(0))
            .max()
            .unwrap_or(0)
    }

    /// N5: refused while a restriction stands (a free HEAD too, reading
    /// 5); N25, N62: a counted request is refused when any window of any
    /// rule already holds its limit (reading 6).
    fn refuses(&self, ids: &[CounterId], at: Ms, counted: bool) -> bool {
        ids.iter().any(|id| {
            self.restriction_left(id, at) > 0
                || (counted
                    && self
                        .rules(id)
                        .iter()
                        .any(|w| self.count(id, w, at) >= w.hits))
        })
    }

    /// Counts one hit (N25). A window then over its limit, or already
    /// restricted when `refused` (reading 4), restricts for its
    /// restriction from `at` (N5, N27).
    fn hit(&mut self, id: &CounterId, at: Ms, refused: bool) {
        self.counters.entry(id.clone()).or_default().hits.push(at);
        let windows = self.rules(id).to_vec();
        for w in windows {
            let over = self.count(id, &w, at) > w.hits;
            let c = self.counters.entry(id.clone()).or_default();
            let standing = c.restricted.get(&w.period_s).is_some_and(|&u| u > at);
            if over || (refused && standing) {
                let until = at + w.restriction_s * 1000;
                let end = c.restricted.entry(w.period_s).or_insert(until);
                *end = (*end).max(until);
            }
        }
    }

    /// N5: `hits:period:restriction` and `current:period:active`.
    fn rule_headers(&self, id: &CounterId, at: Ms) -> (String, String) {
        let c = self.counters.get(id);
        let windows = self.rules(id);
        let limits = windows
            .iter()
            .map(|w| format!("{}:{}:{}", w.hits, w.period_s, w.restriction_s));
        let state = windows.iter().map(|w| {
            let until = c.and_then(|c| c.restricted.get(&w.period_s)).copied();
            let active = until.map_or(0, |u| ceil_s((u - at).max(0)));
            format!("{}:{}:{}", self.count(id, w, at), w.period_s, active)
        });
        (
            limits.collect::<Vec<_>>().join(","),
            state.collect::<Vec<_>>().join(","),
        )
    }

    /// Time moves forward only; what the server has forgotten goes, so
    /// two equal histories are equal values (decision 2).
    fn advance(&mut self, at: Ms) {
        assert!(at >= self.now, "time went back: {at} after {}", self.now);
        self.now = at;
        let memory = self.world.memory_ms;
        for c in self.counters.values_mut() {
            c.hits.retain(|&t| t > at - memory);
            c.restricted.retain(|_, &mut until| until > at);
        }
        self.counters
            .retain(|_, c| !c.hits.is_empty() || !c.restricted.is_empty());
    }
}
