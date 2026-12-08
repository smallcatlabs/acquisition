//! The padding arithmetic, ported as it is from
//! `crates/acquisition-daemon/src/ratelimit/limiter.rs` (`next_safe_send`,
//! `window_frees_at`, `window_frees_at_seeded` with no seed). Not improved:
//! question 6 measures it.
//!
//! Two things the port leaves out, because rule 4 replaces them: the 429
//! `retry_hold_until` term (`install_retry_hold`, Retry-After + 60 s + 1 s);
//! the ladder's closure stands in its place. The `restricted-for` branch is
//! kept.

use crate::policy::Ms;

/// One window as `next_safe_send` reads it: the limit, and the count and
/// restriction the lane holds (rule 1's count in place of the reported
/// `hits`, which is what `assume_counted` made it in the daemon).
#[derive(Clone, Copy, Debug)]
pub struct WindowView {
    pub max: u32,
    pub period: Ms,
    pub bucket: Ms,
    pub hits: u32,
    pub restricted: Ms,
}

/// `window_frees_at`: when a saturated window frees, given the dated hits
/// `history` (ascending) and the instant `as_of` the count was last
/// observed or advanced (`last_response`). Hits older than `period` before
/// `as_of` are not "known"; when fewer than `max` are known the oldest
/// known one (or `as_of` with none) is taken, exactly as the daemon does.
pub fn window_frees_at(
    history: &[Ms],
    as_of: Ms,
    max: u32,
    period: Ms,
    bucket: Ms,
    buffer: Ms,
) -> Ms {
    // `as_of.saturating_duration_since(h) < period`: a hit dated after
    // `as_of` has age zero and is known.
    let known: Vec<Ms> = history
        .iter()
        .copied()
        .filter(|&h| (as_of - h).max(0) < period)
        .collect();
    let total = known.len() as u64;
    let oldest = match total.checked_sub(u64::from(max)) {
        Some(idx) if total > 0 => {
            let idx = idx.min(total - 1);
            known[idx as usize]
        }
        _ => known.first().copied().unwrap_or(as_of),
    };
    oldest + period + bucket + buffer
}

/// `next_safe_send` without its 429 hold: the latest deadline over every
/// window that is restricted or saturated, or `None` (may go now).
pub fn next_safe_send(windows: &[WindowView], history: &[Ms], as_of: Ms, buffer: Ms) -> Option<Ms> {
    let mut next: Option<Ms> = None;
    let mut bump = |t: Ms| next = Some(next.map_or(t, |n: Ms| n.max(t)));
    for w in windows {
        if w.restricted > 0 {
            bump(as_of + w.restricted + w.bucket + buffer);
        } else if w.hits >= w.max {
            bump(window_frees_at(history, as_of, w.max, w.period, w.bucket, buffer));
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturated_window_waits_from_the_oldest_hit_that_must_leave() {
        // 3 known hits, max 2: the 2nd-newest (index 1) must leave.
        let d = window_frees_at(&[0, 100, 200], 200, 2, 10_000, 5_000, 1_000);
        assert_eq!(d, 100 + 10_000 + 5_000 + 1_000);
    }

    #[test]
    fn fewer_known_than_max_takes_the_oldest_known() {
        let d = window_frees_at(&[500], 900, 3, 10_000, 5_000, 1_000);
        assert_eq!(d, 500 + 16_000);
        let d = window_frees_at(&[], 900, 3, 10_000, 5_000, 1_000);
        assert_eq!(d, 900 + 16_000);
    }

    #[test]
    fn hits_older_than_the_period_before_as_of_are_not_known() {
        let d = window_frees_at(&[0, 20_000], 20_000, 1, 10_000, 5_000, 1_000);
        assert_eq!(d, 20_000 + 16_000);
    }
}
