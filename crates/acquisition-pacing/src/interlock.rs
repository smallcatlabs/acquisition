//! The interlock (C235): a second judge of every start, which can only
//! refuse. It shares the parsed report ([`Policy`]) with the limiter and
//! nothing else: it knows what GGG's headers have said and what it has
//! itself let start, and answers from those alone. A caller that is
//! wrong then costs a wait, and a request GGG would refuse only where
//! "What it does not hold" says so. It fails no job, sends nothing and
//! keeps no file.
//!
//! An endpoint is a route and its account, `route@account`. A send is a
//! probe (a HEAD) or counted (anything else); on a declared route every
//! send is counted (N39). A send is open until [`Interlock::ended`].
//! Every instant is the caller's.
//!
//! # The rules
//!
//! 1. **Spacing.** No start within 200 ms of the last start (invariant 1).
//! 2. **Scope.** A rule named `Account` counts per account. A rule of
//!    any other name counts once for every account (N8, N37).
//! 3. **One a lane.** An endpoint is learned once a report has named its
//!    counters. No start while a send is open on a counter the endpoint
//!    counts against. A report's counters are added to every open send
//!    on its endpoint, so a send that began blind, or before its route
//!    moved (N9), holds the lane it turns out to be on.
//! 4. **A full window** refuses every start. It is full when the hits
//!    its report showed and the other counted sends not heard or ended
//!    before that report's request started reach its maximum. A report's
//!    hits count until one period and 100 ms after it was heard (N62);
//!    such a send, until one period and 100 ms after it was heard or
//!    ended.
//! 5. **A restriction a report shows** refuses its counters until the
//!    seconds it names and 100 ms have passed since it was heard.
//! 6. **An unlearned endpoint.** A probe may start when no send is open
//!    on the endpoint. A counted send may start only when no send of its
//!    route is open on any account, only on a declared route or after a
//!    probe on the endpoint that ended with no report (C223), and never
//!    within 60 s of the end of a counted send on the route that brought
//!    none (C219). A route declared policyless (C32) is held by the
//!    first of those three alone.
//! 7. **The newer report stands.** A report from a request older than
//!    the held one's gives no hits; its counters still teach (rule 3).
//! 8. **Forgetting changes no answer.** A window's shape and an
//!    endpoint's counters are kept for the lifetime. A report's hits, a
//!    restriction and an ended send go only when rules 4, 5 and 6 can no
//!    longer read them (`forget`, which every changing call runs first).
//! 9. **It answers and does nothing else.** Yes; or [`No`], with the
//!    instant worth asking again or "when a send ends".
//!
//! # What it does not hold
//!
//! - The first counted send on an endpoint no report has named: on a
//!   declared route, or after a probe that brought no report. It may
//!   meet a counter another endpoint filled, or share one with an open
//!   send (C219's one over).
//! - A probe on an endpoint no report has named, where a counter it
//!   turns out to count against is under a restriction: no report had
//!   placed the endpoint under it.
//! - A lifetime's start: it keeps no file, so every lifetime begins
//!   unlearned.
//! - Other tools' hits (N24), a reshape or a remap before the next
//!   report (N9), Cloudflare's answers, and a claim about GGG that is
//!   wrong.
//! - A restriction only `Retry-After` tells: that header never reaches
//!   it, and the closure it asks is the ladder's (C216).
//! - What a refusal restricted when its answer never came (N35, or a
//!   send cut or lost): the next start on its counters meets it, until
//!   the report of a later request shows it.
//! - A report rule 7 drops that the server made after the held one. A
//!   probe on an unlearned endpoint may be open beside a counted send
//!   on a counter the two turn out to share, and their reports come in
//!   either order.
//! - A report the grammar did not parse: [`Policy::parse`] bounds a
//!   period and a restriction to a day, and no instant here is checked
//!   against a longer one.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use crate::Policy;

/// Rule 1: no two starts within this of each other.
const SPACING: Duration = Duration::from_millis(200);
/// Rules 4 and 5: the clocks' slack past each instant a report gives.
const SLACK: Duration = Duration::from_millis(100);
/// Rule 6: how long a route waits after a counted send that brought no
/// report.
const HOLD: Duration = Duration::from_secs(60);

/// What a send is: a HEAD, or anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Probe,
    Counted,
}

/// How a declared route opens (C32, C159). Either way it takes no probe:
/// every send on it is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Opening {
    /// Its first send is its own, with no HEAD before it.
    NoProbe,
    /// And its answers carry no report (N38), so no report is waited for.
    Policyless,
}

/// A refusal, and when to ask again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum No {
    /// At this instant, which is after the one asked about.
    Until(Instant),
    /// When a send ends: no instant is known. An endpoint that needs its
    /// probe first is answered so, since only that probe's end changes
    /// the answer.
    WhenASendEnds,
}

/// One permitted start. It is a value: a copy names the same send.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Permit {
    id: u64,
    kind: Kind,
}

impl Permit {
    /// What was permitted, and so the method to send: a HEAD exactly for
    /// a probe. `Counted` for any start on a declared route.
    pub fn kind(&self) -> Kind {
        self.kind
    }
}

/// Rule 2: a policy, one of its rules, and the account where the rule is
/// named `Account`.
type Counter = (String, String, Option<String>);

/// One send permitted, until rule 8 lets it go.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Sent {
    endpoint: String,
    kind: Kind,
    started: Instant,
    /// Rule 3: the counters it holds a lane on.
    counters: Vec<Counter>,
    /// When its answer was last heard, with a report or with none.
    heard: Option<Instant>,
    /// A report came with it.
    reported: bool,
    ended: Option<Instant>,
}

/// The held report's hits on one counter, a window each (rule 4).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Report {
    /// When its request started, and when it was heard.
    started: Instant,
    heard: Instant,
    hits: Vec<u32>,
}

/// What the reports have said of one counter.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
struct Lane {
    /// Rule 7: the request the held report is of, by its permit's number.
    of: u64,
    /// Each window's maximum and period, as that report gave them.
    shape: Vec<(u32, Duration)>,
    report: Option<Report>,
    /// Rule 5: the instant its restriction ends.
    restricted: Option<Instant>,
}

/// The judge. It is a value too: a copy judges on from the same state.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Interlock {
    declared: BTreeMap<String, Opening>,
    last_start: Option<Instant>,
    /// The next permit's number: a later start has a greater one.
    next: u64,
    sends: BTreeMap<u64, Sent>,
    /// Rule 3: each learned endpoint's counters, as its last report named
    /// them.
    learned: BTreeMap<String, Vec<Counter>>,
    /// Rule 6: the endpoints a probe has ended on. It is read of an
    /// unlearned endpoint alone, whose probe then brought no report.
    probed: BTreeSet<String>,
    lanes: BTreeMap<Counter, Lane>,
}

/// An endpoint's route and its account.
fn split(endpoint: &str) -> (&str, Option<&str>) {
    match endpoint.split_once('@') {
        Some((route, account)) => (route, Some(account)),
        None => (endpoint, None),
    }
}

impl Interlock {
    /// `declared`: a route and how it opens, an input it trusts, each
    /// taken as [`Interlock::declare`] takes it.
    pub fn new(declared: &[(&str, Opening)]) -> Interlock {
        let mut new = Interlock {
            declared: BTreeMap::new(),
            last_start: None,
            next: 0,
            sends: BTreeMap::new(),
            learned: BTreeMap::new(),
            probed: BTreeSet::new(),
            lanes: BTreeMap::new(),
        };
        for (route, how) in declared {
            new.declare(route, *how);
        }
        new
    }

    /// One more declared route, the same trusted input: the daemon's own
    /// table, told a route at a time (C159). A route declared both ways
    /// is policyless.
    pub fn declare(&mut self, route: &str, how: Opening) {
        let held = self.declared.entry(route.to_string()).or_insert(how);
        if how == Opening::Policyless {
            *held = how;
        }
    }

    /// The kind a start on `route` is permitted as.
    fn permitted(&self, route: &str, kind: Kind) -> Kind {
        match self.declared.contains_key(route) {
            true => Kind::Counted,
            false => kind,
        }
    }

    /// Whether a send of `kind` on `endpoint` may start at `now`. It
    /// changes nothing, and every rule only frees with time: with no
    /// other call between, a check that passed makes a later
    /// [`Interlock::start`] pass.
    pub fn check(&self, endpoint: &str, kind: Kind, now: Instant) -> Result<(), No> {
        let route = split(endpoint).0;
        // The latest instant a rule names, and whether one waits on an end.
        let (mut until, mut busy) = (None, false);
        let mut wait = |t: Instant| until = until.max(Some(t).filter(|t| *t > now));
        let open = || self.sends.values().filter(|send| send.ended.is_none());
        // Rule 1.
        if let Some(last) = self.last_start {
            wait(last + SPACING);
        }
        if let Some(counters) = self.learned.get(endpoint) {
            for counter in counters {
                // Rule 3.
                busy |= open().any(|send| send.counters.contains(counter));
                let lane = &self.lanes[counter];
                // Rule 5.
                if let Some(restricted) = lane.restricted {
                    wait(restricted);
                }
                // Rule 4, a window at a time. `others`: when each other
                // counted send on the counter stops counting, `None`
                // while it is neither heard nor ended.
                let since = lane.report.as_ref().map(|report| report.started);
                for (w, &(max, period)) in lane.shape.iter().enumerate() {
                    let life = period + SLACK;
                    let report = lane.report.as_ref();
                    let report = report.map(|r| (u64::from(r.hits[w]), r.heard + life));
                    let others = self.sends.iter().filter(|(id, send)| {
                        **id != lane.of
                            && send.kind == Kind::Counted
                            && send.counters.contains(counter)
                    });
                    let others: Vec<Option<Instant>> = others
                        .map(|(_, send)| send.heard.or(send.ended))
                        .filter(|done| !done.zip(since).is_some_and(|(done, since)| done < since))
                        .map(|done| done.map(|done| done + life))
                        .collect();
                    let count_at = |t: Instant| {
                        let hits = report
                            .filter(|(_, end)| t < *end)
                            .map_or(0, |(hits, _)| hits);
                        let counts = |end: &&Option<Instant>| end.is_none_or(|end| t < end);
                        hits + others.iter().filter(counts).count() as u64
                    };
                    if count_at(now) >= u64::from(max) {
                        let mut ends: Vec<Instant> = others.iter().flatten().copied().collect();
                        ends.extend(report.map(|(_, end)| end));
                        ends.sort();
                        match ends.into_iter().find(|end| count_at(*end) < u64::from(max)) {
                            Some(end) => wait(end),
                            None => busy = true,
                        }
                    }
                }
            }
        } else if self.permitted(route, kind) == Kind::Probe {
            // Rule 6, a probe.
            busy |= open().any(|send| send.endpoint == endpoint);
        } else {
            // Rule 6, a counted send.
            let on_route = |send: &&Sent| split(&send.endpoint).0 == route;
            let declared = self.declared.get(route);
            busy |= open().any(|send| on_route(&send));
            if declared != Some(&Opening::Policyless) {
                busy |= declared.is_none() && !self.probed.contains(endpoint);
                for send in self.sends.values().filter(on_route) {
                    if let (Kind::Counted, false, Some(ended)) =
                        (send.kind, send.reported, send.ended)
                    {
                        wait(ended + HOLD);
                    }
                }
            }
        }
        match (busy, until) {
            (true, _) => Err(No::WhenASendEnds),
            (false, Some(until)) => Err(No::Until(until)),
            (false, None) => Ok(()),
        }
    }

    /// [`Interlock::check`], and then the stamp: the start is at `now`.
    pub fn start(&mut self, endpoint: &str, kind: Kind, now: Instant) -> Result<Permit, No> {
        self.forget(now);
        self.check(endpoint, kind, now)?;
        let kind = self.permitted(split(endpoint).0, kind);
        let permit = Permit {
            id: self.next,
            kind,
        };
        self.next += 1;
        self.last_start = Some(now);
        let sent = Sent {
            endpoint: endpoint.to_string(),
            kind,
            started: now,
            counters: self.learned.get(endpoint).cloned().unwrap_or_default(),
            heard: None,
            reported: false,
            ended: None,
        };
        self.sends.insert(permit.id, sent);
        Ok(permit)
    }

    /// The send's answer was heard at `now`. `report`: its parsed policy,
    /// or `None` for an answer with no usable rate-limit headers. On a
    /// permit already ended it does nothing.
    pub fn heard(&mut self, permit: &Permit, report: Option<&Policy>, now: Instant) {
        self.forget(now);
        let open = |send: &&mut Sent| send.ended.is_none();
        let Some(send) = self.sends.get_mut(&permit.id).filter(open) else {
            return;
        };
        send.heard = Some(now);
        // A report that names no counter teaches nothing: it is none.
        let Some(policy) = report.filter(|policy| !policy.rules.is_empty()) else {
            return;
        };
        send.reported = true;
        let (endpoint, started) = (send.endpoint.clone(), send.started);
        let mut counters = Vec::new();
        for rule in &policy.rules {
            // Rule 2.
            let account = split(&endpoint).1.filter(|_| rule.name == "Account");
            let counter = (
                policy.name.clone(),
                rule.name.clone(),
                account.map(str::to_string),
            );
            let lane = self.lanes.entry(counter.clone()).or_default();
            // Rule 5: the third field of a state, where it is above zero.
            for state in rule.state.iter().filter(|state| state.restricted_secs > 0) {
                let until = now + Duration::from_secs(state.restricted_secs) + SLACK;
                lane.restricted = lane.restricted.max(Some(until));
            }
            // Rule 7.
            if lane.of <= permit.id {
                let windows = || rule.limits.iter().zip(&rule.state);
                let shape = |(limit, _): (&crate::Window, _)| {
                    (limit.max_hits, Duration::from_secs(limit.period_secs))
                };
                lane.of = permit.id;
                lane.shape = windows().map(shape).collect();
                lane.report = Some(Report {
                    started,
                    heard: now,
                    hits: windows().map(|(_, state)| state.hits).collect(),
                });
            }
            counters.push(counter);
        }
        // Rule 3.
        let on_it = |send: &&mut Sent| send.ended.is_none() && send.endpoint == endpoint;
        for send in self.sends.values_mut().filter(on_it) {
            for counter in &counters {
                if !send.counters.contains(counter) {
                    send.counters.push(counter.clone());
                }
            }
        }
        self.learned.insert(endpoint, counters);
    }

    /// The send's exchange ended at `now`: its body complete or cut, or
    /// its answer never come. On a permit already ended it does nothing.
    pub fn ended(&mut self, permit: &Permit, now: Instant) {
        self.forget(now);
        let open = |send: &&mut Sent| send.ended.is_none();
        let Some(send) = self.sends.get_mut(&permit.id).filter(open) else {
            return;
        };
        send.ended = Some(now);
        // Rule 6.
        if send.kind == Kind::Probe {
            self.probed.insert(send.endpoint.clone());
        }
    }

    /// Rule 8, which every changing call runs first: what no check at
    /// `now` or later reads goes. A report's hits, once its longest
    /// window has let them go (rule 4); a restriction, once it has ended
    /// (rule 5); an ended send, once every window of its counters has let
    /// it go (rule 4) and, where it was counted and brought no report,
    /// its 60 s have passed (rule 6).
    fn forget(&mut self, now: Instant) {
        for lane in self.lanes.values_mut() {
            let longest = lane.shape.iter().map(|(_, period)| *period).max();
            let life = longest.unwrap_or_default() + SLACK;
            lane.report.take_if(|report| report.heard + life <= now);
            lane.restricted.take_if(|restricted| *restricted <= now);
        }
        let lanes = &self.lanes;
        self.sends.retain(|_, send| {
            let Some(ended) = send.ended else {
                return true;
            };
            let done = send.heard.unwrap_or(ended);
            let shapes = send
                .counters
                .iter()
                .flat_map(|counter| &lanes[counter].shape);
            let counts = shapes
                .into_iter()
                .any(|(_, period)| now < done + *period + SLACK);
            let holds = !send.reported && now < ended + HOLD;
            send.kind == Kind::Counted && (counts || holds)
        });
    }

    /// The sends, reports and restrictions held, for a test of rule 8.
    pub fn held(&self) -> usize {
        let of_lane = |lane: &Lane| {
            usize::from(lane.report.is_some()) + usize::from(lane.restricted.is_some())
        };
        self.sends.len() + self.lanes.values().map(of_lane).sum::<usize>()
    }
}
