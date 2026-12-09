//! Round 3, the owner's addition: three detectors of a SURPRISE, as pure
//! functions over what the client already holds (its own sends on the
//! lane with their exchange intervals, the grid it believes, a report).
//! They log; they change nothing the client does. `replay/surprise.py` is
//! the same arithmetic over the real journals.
//!
//! The grid: multiples of the fitted bucket `b` on the client's clock,
//! within `m` of the server's. A window of period `P` holds `n = P / b`
//! buckets; a hit of bucket `k` is counted until `(k + n) * b` on the
//! server's clock. An exchange `[start, end]` arrived in a bucket from
//! `floor((start - m) / b)` to `floor((end + m) / b)`.

use crate::lane::SendView;
use crate::policy::{Ms, PolicyDef};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Surprise {
    /// (a) The answer is a 429, or the report shows a restriction in force.
    /// Proves: the server judged a window full; nothing about whose hits.
    pub restricted: bool,
    /// (b) Per window: the report is above the most the client's own sends
    /// can explain under the grid. Proves: the window holds a hit the
    /// client cannot name (another client, an earlier lifetime of this
    /// one), OR an own hit lives longer than the grid allows (the server
    /// slides or rounds up). It cannot tell the two apart.
    pub above: Vec<bool>,
    /// (c) Per window: the report is below the least the grid requires
    /// given the client's own sends surely counted. Proves: the grid is
    /// wrong in the direction that frees hits EARLIER than believed (or a
    /// 2xx was not counted). No other client can cause it.
    pub below: Vec<bool>,
    /// Per window: whether (c) could judge, i.e. the least the grid
    /// requires is at least 2 (the report's own request is always 1).
    pub judged: Vec<bool>,
    /// Per window: the least and the most own hits the grid allows.
    pub least: Vec<u32>,
    pub most: Vec<u32>,
}

impl Surprise {
    pub fn any_a_or_c(&self) -> bool {
        self.restricted || self.below.iter().any(|&x| x)
    }
    pub fn any(&self) -> bool {
        self.any_a_or_c() || self.above.iter().any(|&x| x)
    }
}

/// The detectors for one report. `req` is the report's request (its `end`
/// is the receipt), `req_counted` whether it is a counted method; `sends`
/// are the lane's own sends of this lifetime (the request among them or
/// not); `hits`, `restricted` and `status` are the answer's.
pub fn detect(
    policy: &PolicyDef,
    req: &SendView,
    req_counted: bool,
    status: u16,
    hits: &[u32],
    restricted: &[Ms],
    sends: &[SendView],
    m: Ms,
) -> Surprise {
    let received = req.end.expect("a report has a receipt");
    let mut out = Surprise {
        restricted: status == 429 || restricted.iter().any(|&r| r > 0),
        ..Surprise::default()
    };
    for (i, w) in policy.windows.iter().enumerate() {
        let b = policy.fitted_bucket(i);
        let n = w.period / b;
        let early = |t: Ms| (t - m).div_euclid(b);
        let late = |t: Ms| (t + m).div_euclid(b);
        let own = u32::from(req_counted);
        let others = sends.iter().filter(|s| s.id != req.id && s.counted);
        // surely arrived before the report's request and surely still
        // counted when it arrived
        let least = own
            + others
                .clone()
                .filter(|s| s.ok2xx && s.end.is_some_and(|e| e <= req.start))
                .filter(|s| (early(s.start) + n) * b > received + m)
                .count() as u32;
        // possibly arrived before it and possibly still counted
        let most = own
            + others
                .filter(|s| s.start < received)
                .filter(|s| s.end.is_none_or(|e| (late(e) + n) * b > req.start - m))
                .count() as u32;
        let h = hits.get(i).copied().unwrap_or(0);
        out.below.push(h < least);
        out.above.push(h > most);
        out.judged.push(least >= 2);
        out.least.push(least);
        out.most.push(most);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(id: u64, start: Ms, end: Ms) -> SendView {
        SendView { id, start, end: Some(end), counted: true, ok2xx: true }
    }

    #[test]
    fn a_report_below_the_grid_and_one_above_it() {
        let p = PolicyDef::parse("x", "2:10:60");
        // two own hits in bucket [0, 5000): both surely counted at 9000
        let sends = [s(0, 1100, 1200), s(1, 1300, 1400), s(2, 9000, 9100)];
        let d = detect(&p, &sends[2], true, 200, &[2], &[0], &sends, 250);
        assert!(d.below[0] && d.judged[0] && d.least[0] == 3);
        let d = detect(&p, &sends[2], true, 200, &[4], &[0], &sends, 250);
        assert!(d.above[0] && d.most[0] == 3);
        let d = detect(&p, &sends[2], true, 200, &[3], &[0], &sends, 250);
        assert!(!d.any());
    }
}
