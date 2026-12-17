//! An independent model of GGG's rate-limit middleware, written from the
//! ground-truth claims, never from the limiter's arithmetic:
//!
//! - N5: the header contract (policy, rules, `<rule>` and `<rule>-State`
//!   triplets, `Retry-After` on a 429).
//! - N6: same-named policies share counters across routes.
//! - N9: a policy's shape can change at any time ([`Server::reshape`]).
//! - N23/N37: `Account` rules count per account, `Ip` rules per IP.
//! - N24: a HEAD reports and is not counted.
//! - N25: the state is post-increment: a GET's report includes itself.
//! - N62: a hit counts from the start of its bucket, on a fixed grid,
//!   until one period after that start.
//! - N10/N5: a request over a window's limit is answered 429 with
//!   `Retry-After`, and the rule is restricted for the window's
//!   restriction (a 429 itself is not counted: a model choice).

use std::collections::BTreeMap;

pub type Ms = i64;

#[derive(Clone, Debug, PartialEq)]
pub struct Win {
    pub max: u32,
    pub period_s: i64,
    pub restrict_s: i64,
    pub bucket_s: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Scope {
    Account,
    Ip,
}

impl Scope {
    pub fn name(self) -> &'static str {
        match self {
            Scope::Account => "Account",
            Scope::Ip => "Ip",
        }
    }
}

#[derive(Clone, Debug)]
pub struct RuleDef {
    pub scope: Scope,
    pub wins: Vec<Win>,
}

#[derive(Clone, Debug)]
pub struct PolicyDef {
    pub name: String,
    pub rules: Vec<RuleDef>,
}

/// One server-side counter: a policy's rule for one account, or for the IP.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Counter {
    pub policy: String,
    pub scope: Scope,
    pub who: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Head,
    Get,
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub counted: bool,
    pub counters: Vec<Counter>,
    /// (counter, window index, hits after this request) for each window.
    pub fill: Vec<(Counter, usize, u32, u32)>,
    /// A 429 the client could not have foreseen (the checker's excuse).
    pub excused: bool,
}

#[derive(Default)]
pub struct Server {
    pub policies: BTreeMap<String, PolicyDef>,
    pub routes: BTreeMap<String, String>,
    /// Each counter's hits: (arrival, foreign).
    pub hits: BTreeMap<Counter, Vec<(Ms, bool)>>,
    /// Each counter's restriction: (until, the 429 that began it was excused).
    pub restricted: BTreeMap<Counter, (Ms, bool)>,
    /// The UTC grid's offset from the simulation's zero (N62).
    pub grid: Ms,
    /// When each policy's shape last changed (N9).
    pub changed_at: BTreeMap<String, Ms>,
}

impl Server {
    pub fn counters(&self, route: &str, account: Option<&str>) -> Vec<Counter> {
        let policy = &self.policies[&self.routes[route]];
        policy
            .rules
            .iter()
            .map(|rule| Counter {
                policy: policy.name.clone(),
                scope: rule.scope,
                who: match rule.scope {
                    Scope::Account => account.unwrap_or("-").to_string(),
                    Scope::Ip => "ip".to_string(),
                },
            })
            .collect()
    }

    fn rule(&self, c: &Counter) -> &RuleDef {
        let p = &self.policies[&c.policy];
        p.rules.iter().find(|r| r.scope == c.scope).expect("rule")
    }

    /// N62: the hits a window counts at `t`: those whose bucket started
    /// within one period before `t`.
    pub fn count(&self, c: &Counter, w: &Win, t: Ms) -> u32 {
        let b = w.bucket_s * 1000;
        self.hits.get(c).map_or(0, |hits| {
            hits.iter()
                .filter(|(at, _)| {
                    let start = (at + self.grid).div_euclid(b) * b - self.grid;
                    *at <= t && start + w.period_s * 1000 > t
                })
                .count() as u32
        })
    }

    /// Hits arrived after `since` and still counted at `t` that another
    /// client made (N23: other tools share an account's counters).
    pub fn foreign_counted_since(&self, c: &Counter, since: Ms, t: Ms) -> bool {
        let rule = self.rule(c);
        self.hits.get(c).is_some_and(|hits| {
            hits.iter().any(|(at, foreign)| {
                *foreign
                    && *at > since
                    && rule.wins.iter().any(|w| {
                        let b = w.bucket_s * 1000;
                        let start = (at + self.grid).div_euclid(b) * b - self.grid;
                        start + w.period_s * 1000 > t
                    })
            })
        })
    }

    pub fn hit(&mut self, c: Counter, t: Ms, foreign: bool) {
        self.hits.entry(c).or_default().push((t, foreign));
    }

    pub fn reshape(&mut self, policy: &str, rules: Vec<RuleDef>, t: Ms) {
        self.policies.get_mut(policy).expect("policy").rules = rules;
        self.changed_at.insert(policy.to_string(), t);
    }

    /// One request arriving at `t`. `excused` says whether a 429 it earns
    /// is one the client could not have foreseen (the checker decides).
    pub fn request(
        &mut self,
        t: Ms,
        route: &str,
        account: Option<&str>,
        method: Method,
        excused: impl Fn(&Server, &Counter) -> bool,
    ) -> Answer {
        let counters = self.counters(route, account);
        let mut retry_after = 0;
        let mut over = Vec::new();
        let mut all_excused = true;
        for c in &counters {
            if let Some((until, ok)) = self.restricted.get(c).filter(|(u, _)| *u > t) {
                retry_after = retry_after.max((until - t + 999) / 1000);
                all_excused &= *ok;
                over.push(c.clone());
            }
        }
        if over.is_empty() && method == Method::Get {
            for c in &counters {
                for w in self.rule(c).wins.clone() {
                    if self.count(c, &w, t) >= w.max {
                        let ok = excused(self, c);
                        all_excused &= ok;
                        let until = t + w.restrict_s * 1000;
                        let held = self.restricted.entry(c.clone()).or_insert((until, ok));
                        *held = (held.0.max(until), held.1 && ok);
                        retry_after = retry_after.max(w.restrict_s);
                        over.push(c.clone());
                    }
                }
            }
        }
        let counted = over.is_empty() && method == Method::Get;
        if counted {
            for c in &counters {
                self.hit(c.clone(), t, false);
            }
        }
        let status = match (over.is_empty(), method) {
            (false, _) => 429,
            (true, Method::Head) => 204,
            (true, Method::Get) => 200,
        };
        let policy = &self.policies[&self.routes[route]];
        let mut headers = vec![
            ("X-Rate-Limit-Policy".into(), policy.name.clone()),
            (
                "X-Rate-Limit-Rules".into(),
                policy
                    .rules
                    .iter()
                    .map(|r| r.scope.name())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ];
        let mut fill = Vec::new();
        for (rule, c) in policy.rules.iter().zip(&counters) {
            let left = self
                .restricted
                .get(c)
                .map_or(0, |(u, _)| ((u - t).max(0) + 999) / 1000);
            let limits: Vec<String> = rule
                .wins
                .iter()
                .map(|w| format!("{}:{}:{}", w.max, w.period_s, w.restrict_s))
                .collect();
            let state: Vec<String> = rule
                .wins
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let n = self.count(c, w, t);
                    fill.push((c.clone(), i, n, w.max));
                    format!("{}:{}:{}", n, w.period_s, left)
                })
                .collect();
            let name = rule.scope.name();
            headers.push((format!("X-Rate-Limit-{name}"), limits.join(",")));
            headers.push((format!("X-Rate-Limit-{name}-State"), state.join(",")));
        }
        if status == 429 {
            headers.push(("Retry-After".into(), retry_after.to_string()));
        }
        Answer {
            status,
            headers,
            counted,
            counters,
            fill,
            excused: all_excused,
        }
    }
}
