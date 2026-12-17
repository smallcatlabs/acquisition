//! A fail-closed interlock beside the limiter: a second, dumb gate that
//! can only say no. It shares nothing with `limiter.rs` but the parsed
//! [`Policy`]; it is written from the ground-truth claims:
//!
//! - every rule is a counter: `Account` per account, `Ip` shared (N23, N37);
//!   any other rule name is not understood, and its route is unlearned;
//! - a report's hits all arrived before it was heard, and a hit is never
//!   counted longer than one period after its arrival (N25, N62);
//! - one of our sends counts from its start until one period after its
//!   headers, or its end when none came; a send whose headers or end came
//!   before a report's request started is inside that report;
//! - a HEAD is never counted (N24).
//!
//! Over-waiting is allowed; admitting a send that could go over is the one
//! sin. A route no report has named may send only uncounted (its HEAD),
//! unless declared alone on its policy (the token endpoint, N33): then one
//! counted send may go blind, none beside an open one on the route and
//! none within the declared quiet of another's start. That is a trust,
//! not a proof: the route's policy is assumed to be its own and to allow
//! at least one hit per `quiet`.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use crate::Policy;

/// Invariant 1: no two starts within this.
pub const GAP: Duration = Duration::from_millis(200);
/// Clock slack on every expiry (over-waiting is free).
const SLACK: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Counter {
    pub policy: String,
    pub rule: String,
    pub who: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Report {
    /// (max, hits, period) per window, as reported.
    windows: Vec<(u32, u32, Duration)>,
    of: u64,
    sent: Instant,
    heard: Instant,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Sent {
    endpoint: String,
    counters: Vec<Counter>,
    counted: bool,
    start: Instant,
    heard: Option<Instant>,
    ended: Option<Instant>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Veto {
    Spacing(Instant),
    LaneBusy,
    Unlearned,
    Full(Option<Instant>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Interlock {
    last_start: Option<Instant>,
    known: BTreeMap<String, Vec<Counter>>,
    reports: BTreeMap<Counter, Report>,
    sends: BTreeMap<u64, Sent>,
    next: u64,
    alone: BTreeMap<String, Duration>,
}

fn account_of(endpoint: &str) -> Option<&str> {
    endpoint.split_once('@').map(|(_, a)| a)
}

impl Interlock {
    /// Trust: `route` is alone on a policy of its own (N33's token endpoint).
    pub fn declare_alone(&mut self, route: &str, quiet: Duration) {
        self.alone.insert(route.to_string(), quiet);
    }

    pub fn may_start(&self, endpoint: &str, counted: bool, now: Instant) -> Result<(), Veto> {
        if let Some(next) = self.last_start.map(|t| t + GAP).filter(|t| *t > now) {
            return Err(Veto::Spacing(next));
        }
        let Some(counters) = self.known.get(endpoint) else {
            // Discovery: one blind send per endpoint at a time.
            if self.sends.values().any(|s| s.ended.is_none() && s.endpoint == endpoint) {
                return Err(Veto::LaneBusy);
            }
            let route = endpoint.split('@').next().unwrap_or(endpoint);
            if !counted {
                return Ok(());
            }
            let Some(quiet) = self.alone.get(route) else { return Err(Veto::Unlearned) };
            let mine = self.sends.values().filter(|s| s.endpoint.split('@').next() == Some(route));
            if mine.clone().any(|s| s.ended.is_none()) {
                return Err(Veto::LaneBusy);
            }
            return match mine.map(|s| s.start + *quiet).max().filter(|t| *t > now) {
                Some(t) => Err(Veto::Full(Some(t))),
                None => Ok(()),
            };
        };
        let open = |s: &&Sent| s.ended.is_none() && s.counters.iter().any(|c| counters.contains(c));
        if self.sends.values().any(|s| open(&s)) {
            return Err(Veto::LaneBusy);
        }
        if !counted {
            return Ok(());
        }
        let mut frees: Option<Instant> = None;
        let mut full = false;
        for c in counters {
            let Some(rep) = self.reports.get(c) else { return Err(Veto::Unlearned) };
            let mine: Vec<Option<Instant>> = self
                .sends
                .iter()
                .filter(|(id, s)| s.counted && s.counters.contains(c) && **id != rep.of)
                .filter(|(_, s)| s.heard.or(s.ended).is_none_or(|t| t >= rep.sent))
                .map(|(_, s)| s.heard.or(s.ended))
                .collect();
            for &(max, hits, period) in &rep.windows {
                let mut expiries = vec![rep.heard + period + SLACK];
                let base = if now < expiries[0] { hits } else { 0 };
                let own = mine
                    .iter()
                    .filter(|done| done.is_none_or(|t| now < t + period + SLACK))
                    .count() as u32;
                expiries.extend(mine.iter().flatten().map(|t| *t + period + SLACK));
                if base + own >= max {
                    full = true;
                    let next = expiries.into_iter().filter(|t| *t > now).min();
                    frees = match (frees, next) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        (a, b) => a.or(b),
                    };
                }
            }
        }
        if full { Err(Veto::Full(frees)) } else { Ok(()) }
    }

    pub fn started(&mut self, endpoint: &str, counted: bool, now: Instant) -> u64 {
        self.last_start = Some(now);
        self.next += 1;
        let counters = self.known.get(endpoint).cloned().unwrap_or_default();
        let sent = Sent { endpoint: endpoint.to_string(), counters, counted, start: now, heard: None, ended: None };
        self.sends.insert(self.next, sent);
        self.next
    }

    /// The send's headers came: `report` is their parse, `None` if unusable
    /// (then the send counts until its end, as if the server counted it).
    pub fn heard(&mut self, id: u64, report: Option<&Policy>, now: Instant) {
        let (Some(policy), Some(send)) = (report, self.sends.get_mut(&id)) else { return };
        send.heard = Some(now);
        let (endpoint, sent) = (send.endpoint.clone(), send.start);
        let who = account_of(&endpoint).unwrap_or("-").to_string();
        let mut reports = Vec::new();
        for rule in &policy.rules {
            let who = match rule.name.as_str() {
                "Account" => who.clone(),
                "Ip" => "ip".to_string(),
                _ => {
                    self.known.remove(&endpoint);
                    return;
                }
            };
            let windows = rule
                .limits
                .iter()
                .zip(&rule.state)
                .map(|(l, s)| (l.max_hits, s.hits, Duration::from_secs(l.period_secs)))
                .collect();
            let c = Counter { policy: policy.name.clone(), rule: rule.name.clone(), who };
            reports.push((c, Report { windows, of: id, sent, heard: now }));
        }
        let counters: Vec<Counter> = reports.iter().map(|(c, _)| c.clone()).collect();
        // Any report is sound (what it misses of ours is counted beside
        // it); the latest-started one double-counts least.
        for (c, rep) in reports {
            if self.reports.get(&c).is_none_or(|old| old.sent <= rep.sent) {
                self.reports.insert(c, rep);
            }
        }
        // Its open sends now count on the reported counters too (a remap, N9).
        for send in self.sends.values_mut().filter(|s| s.endpoint == endpoint && s.ended.is_none()) {
            for c in &counters {
                if !send.counters.contains(c) {
                    send.counters.push(c.clone());
                }
            }
        }
        self.known.insert(endpoint, counters);
    }

    pub fn ended(&mut self, id: u64, now: Instant) {
        if let Some(send) = self.sends.get_mut(&id) {
            send.ended = Some(now);
        }
    }
}
