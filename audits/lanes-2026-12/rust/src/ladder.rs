//! Rule 4: the ladder of closures, as pure functions.
//!
//! > A closure has a scope (one lane, or every lane), an end and a rung. Its
//! > first length is the answer's `Retry-After`, zero where none is usable,
//! > plus 60 s. When it ends one send goes, the trial, and nothing else of
//! > its scope until that is answered. Only the trial's answer changes a
//! > closure. The same answer closes it again for the longer of that
//! > answer's own first length and twice the last, the doubling capped at
//! > one hour. The answer the table names ends it. Any other, or none,
//! > closes it again at its rung.

use crate::policy::Ms;

pub const LADDER_FLOOR: Ms = 60_000;
pub const DOUBLING_CAP: Ms = 3_600_000;
pub const RUN_LENGTH: u32 = 5;

/// An answer as the ladder classes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ans {
    /// A 2xx, usable headers or not (rule 7).
    Ok2xx,
    /// GGG's own 429 (it carries the policy headers, N25).
    Ggg429 { retry_after: Option<Ms> },
    /// A 5xx, Cloudflare's too (ruling 5).
    Fail5xx,
    /// A 4xx of GGG's but 401 and 429.
    Ggg4xx,
    Unauthorized401,
    /// A block (C129's verdict); `Retry-After` as N48 describes.
    Block { retry_after: Option<Ms> },
    /// No answer: the send's deadline passed.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Block,
    Limit,
    Run,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Closure {
    pub kind: Kind,
    pub end: Ms,
    pub rung: Ms,
    /// The trial in flight, by send id.
    pub trial: Option<u64>,
}

pub fn first_length(ans: Ans) -> Ms {
    let ra = match ans {
        Ans::Ggg429 { retry_after } | Ans::Block { retry_after } => retry_after.unwrap_or(0),
        _ => 0,
    };
    ra.max(0) + LADDER_FLOOR
}

/// Is `ans` the answer that closes a closure of `kind` ("the same answer")?
fn same(kind: Kind, ans: Ans) -> bool {
    match kind {
        Kind::Block => matches!(ans, Ans::Block { .. }),
        Kind::Limit => matches!(ans, Ans::Ggg429 { .. }),
        Kind::Run => matches!(ans, Ans::Fail5xx | Ans::Ggg4xx),
    }
}

/// Is `ans` the one the table names as ending a closure of `kind`?
fn ends(kind: Kind, ans: Ans) -> bool {
    match kind {
        // "any answer of GGG's own": reading taken, every answer but a
        // block and none (an origin 5xx counted as GGG's own).
        Kind::Block => !matches!(ans, Ans::Block { .. } | Ans::None),
        Kind::Limit | Kind::Run => ans == Ans::Ok2xx,
    }
}

/// The trial's answer: the closure that follows, or `None` (ended).
pub fn on_trial_answer(c: &Closure, ans: Ans, now: Ms) -> Option<Closure> {
    if ends(c.kind, ans) {
        return None;
    }
    let rung = if same(c.kind, ans) {
        first_length(ans).max((2 * c.rung).min(DOUBLING_CAP))
    } else {
        c.rung
    };
    Some(Closure { kind: c.kind, end: now + rung, rung, trial: None })
}

/// An answer that is no trial's, on a scope with no closure: the closure it
/// opens, if any. `run` is the lane's count of failed answers in a row.
/// Readings: a 2xx resets the run; a lost send (none) leaves it as it is;
/// a 429 and a 401 reset it.
pub fn open_on(ans: Ans, run: &mut u32, now: Ms) -> Option<(Closure, bool)> {
    match ans {
        Ans::Block { .. } => {
            let len = first_length(ans);
            Some((Closure { kind: Kind::Block, end: now + len, rung: len, trial: None }, true))
        }
        Ans::Ggg429 { .. } => {
            *run = 0;
            let len = first_length(ans);
            Some((Closure { kind: Kind::Limit, end: now + len, rung: len, trial: None }, false))
        }
        Ans::Fail5xx | Ans::Ggg4xx => {
            *run += 1;
            if *run >= RUN_LENGTH {
                *run = 0;
                let len = first_length(ans);
                Some((Closure { kind: Kind::Run, end: now + len, rung: len, trial: None }, false))
            } else {
                None
            }
        }
        Ans::Ok2xx | Ans::Unauthorized401 => {
            *run = 0;
            None
        }
        Ans::None => None,
    }
}

/// When a send of the closure's scope may start: `Err(())` while its trial
/// is in flight; otherwise its end.
pub fn closure_term(c: Option<&Closure>) -> Result<Option<Ms>, ()> {
    match c {
        None => Ok(None),
        Some(c) if c.trial.is_some() => Err(()),
        Some(c) => Ok(Some(c.end)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ladder_doubles_to_the_cap_and_a_2xx_ends_it() {
        let mut run = 0;
        let (c, _) = open_on(Ans::Ggg429 { retry_after: Some(60_000) }, &mut run, 0).unwrap();
        assert_eq!(c.rung, 120_000);
        let c = on_trial_answer(&c, Ans::Ggg429 { retry_after: Some(10_000) }, 200_000).unwrap();
        assert_eq!(c.rung, 240_000);
        let c = on_trial_answer(&c, Ans::Fail5xx, 500_000).unwrap();
        assert_eq!(c.rung, 240_000);
        let mut c = c;
        for _ in 0..10 {
            c = on_trial_answer(&c, Ans::Ggg429 { retry_after: None }, 0).unwrap();
        }
        assert_eq!(c.rung, DOUBLING_CAP);
        assert!(on_trial_answer(&c, Ans::Ok2xx, 0).is_none());
    }

    #[test]
    fn five_failures_in_a_row_close_the_lane() {
        let mut run = 0;
        for _ in 0..4 {
            assert!(open_on(Ans::Fail5xx, &mut run, 0).is_none());
        }
        assert!(open_on(Ans::Fail5xx, &mut run, 0).is_some());
    }
}
