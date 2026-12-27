//! The header contract (N5): GGG's `X-Rate-Limit-*` and `Retry-After`
//! headers read, as text, into policies and seconds, the caps on what they
//! may say, and the words a log line says a header snapshot in. What reads
//! an HTTP header map, and makes the snapshots, is the daemon's
//! (`ratelimit/policy.rs`).
//!
//! Rulings: `decisions/network.md`; the cross-cutting ones are `AGENTS.md`'s.

use super::*;

/// Product policy: a 429 that asks for a longer pause fails its job rather
/// than parking the work for an unobserved duration (C26).
pub const RETRY_AFTER_CAP_SECS: u64 = 900;
/// The longest period, and the longest restriction, a header may name: a
/// day, far above the largest observed (1,800 s and 600 s, N23), so a known
/// policy never meets it while what a header can ask stays bounded (N9).
pub const MAX_POLICY_SECS: u64 = 24 * 60 * 60;

/// One report: its policy's name, and each rule's windows, a window's
/// limit and its state as one value, the state counting the request that
/// carried it (N25).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Policy {
    pub name: String,
    pub rules: Vec<RuleStatus>,
}

/// Why a report cannot be used, in the daemon's own words: GGG's text is
/// the journal's alone.
pub type Unusable = &'static str;

impl Policy {
    /// Parse one full N5 header set. A malformed or partial one is refused
    /// whole: callers never receive a policy that can only pace part of
    /// the server's counter shape (N20).
    pub fn parse(get: impl Fn(&str) -> Option<String>) -> Result<Policy, Unusable> {
        let name = get("x-rate-limit-policy").ok_or("missing x-rate-limit-policy")?;
        let names = get("x-rate-limit-rules").ok_or("missing x-rate-limit-rules")?;
        if name.trim().is_empty() {
            return Err("empty x-rate-limit-policy");
        }
        let rule = |raw: &str| {
            let name = raw.trim();
            if name.is_empty() {
                return Err("an empty rule name");
            }
            let header = format!("x-rate-limit-{}", name.to_ascii_lowercase());
            let limits = get(&header).ok_or("a rule with no limits header")?;
            let states = get(&format!("{header}-state")).ok_or("a rule with no state header")?;
            let (limits, states) = (triplets(&limits)?, triplets(&states)?);
            if limits.len() != states.len() {
                return Err("a rule whose limits and state differ in number");
            }
            let windows = limits.into_iter().zip(states).map(|(limit, state)| {
                if limit.0 == 0 || limit.1 != state.1 {
                    return Err("a window that allows nothing, or whose two periods differ");
                }
                Ok(WindowStatus {
                    hits: state.0,
                    max_hits: limit.0,
                    period_secs: limit.1,
                    restriction_secs: limit.2,
                    restricted_secs: state.2,
                })
            });
            Ok(RuleStatus {
                name: name.to_string(),
                windows: windows.collect::<Result<_, _>>()?,
            })
        };
        Ok(Policy {
            name: name.trim().to_string(),
            rules: names.split(',').map(rule).collect::<Result<_, _>>()?,
        })
    }

    pub(crate) fn windows(&self) -> impl Iterator<Item = &WindowStatus> {
        self.rules.iter().flat_map(|rule| &rule.windows)
    }

    /// The longest restriction the report shows, in seconds; 0 for none.
    pub fn restricted_secs(&self) -> u64 {
        let restricted = self.windows().map(|window| window.restricted_secs);
        restricted.max().unwrap_or(0)
    }
}

/// Whole digits alone: no sign, and no space among them.
fn integer(raw: &str) -> Option<u64> {
    let digits = !raw.is_empty() && raw.bytes().all(|byte| byte.is_ascii_digit());
    digits.then(|| raw.parse().ok()).flatten()
}

/// A header's `count:period:restriction` triplets, each within its range.
fn triplets(raw: &str) -> Result<Vec<(u32, u64, u64)>, Unusable> {
    let one = |raw: &str| {
        let fields = raw.trim().split(':').map(|field| integer(field.trim()));
        match fields.collect::<Option<Vec<u64>>>().as_deref() {
            Some(&[count, period, restriction])
                if (1..=MAX_POLICY_SECS).contains(&period) && restriction <= MAX_POLICY_SECS =>
            {
                u32::try_from(count)
                    .ok()
                    .map(|count| (count, period, restriction))
            }
            _ => None,
        }
    };
    let triplets: Option<Vec<_>> = raw.split(',').map(one).collect();
    triplets.ok_or("a malformed or out-of-range triplet")
}

/// The seconds a `Retry-After` carried; `None` where there is none, or one
/// that is no count of seconds. Apart from the policy, so a malformed
/// report leaves a 429's wait standing.
pub fn parse_retry_after(get: impl Fn(&str) -> Option<String>) -> Option<u64> {
    integer(get("retry-after")?.trim())
}

/// What a header snapshot keeps for a field that is no text.
pub const UNREADABLE: &str = "<non-utf8>";

/// The words a log or a refusal says a `rate_limit_snapshot` in: rule
/// labels, window numbers and the `Retry-After`, values the daemon chose
/// or parsed, never upstream text judged safe by its shape. The raw
/// snapshot stays the journal's and a job's payload.
pub fn rate_words(rate: &serde_json::Value) -> String {
    let get = |name: &str| {
        let text = rate.get(name)?.as_str()?;
        (text != UNREADABLE).then(|| text.to_string())
    };
    let window = |window: &WindowStatus| {
        let held = match window.restricted_secs {
            0 => String::new(),
            secs => format!(", restricted {secs}s"),
        };
        let WindowStatus {
            hits,
            max_hits,
            period_secs,
            ..
        } = window;
        format!("{hits}/{max_hits} per {period_secs}s{held}")
    };
    let rule = |rule: &RuleStatus| {
        // The scopes GGG documents, and no other name of its own.
        let label = match rule.name.as_str() {
            "Ip" => "Ip",
            "Account" => "Account",
            "Client" => "Client",
            _ => "a rule outside GGG's",
        };
        let windows: Vec<String> = rule.windows.iter().map(window).collect();
        format!("{label} {}", windows.join(", "))
    };
    let has_rate = rate
        .as_object()
        .is_some_and(|map| map.keys().any(|name| name.starts_with("x-rate-limit")));
    let mut words = match Policy::parse(get) {
        Ok(policy) => {
            let rules: Vec<String> = policy.rules.iter().map(rule).collect();
            format!("rate {}", rules.join("; "))
        }
        Err(_) if has_rate => "unreadable rate headers".to_string(),
        Err(_) => "no rate headers".to_string(),
    };
    // One over the cap may be a token of digits, so it is not quoted.
    match parse_retry_after(get) {
        None => {}
        Some(secs) if secs > RETRY_AFTER_CAP_SECS => words.push_str(&format!(
            "; Retry-After over the {RETRY_AFTER_CAP_SECS}s product cap"
        )),
        Some(secs) => words.push_str(&format!("; Retry-After {secs}s")),
    }
    words
}
