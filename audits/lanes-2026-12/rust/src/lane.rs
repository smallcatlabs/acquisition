//! Rule 1: a lane and its count, as pure functions.
//!
//! > Its count is the last report plus every send started after that
//! > report's request: a send is counted as it starts and stays counted
//! > until a usable report replaces the count, and with none it is dated at
//! > its exchange's end. A report from a request that started before the
//! > held report's is dropped. [...] A lane no report has reached waits
//! > 60 s after a GET or a POST that brought none, a declared policyless
//! > route aside.

use crate::pad::{WindowView, next_safe_send};
use crate::policy::{Ms, PolicyDef};

/// The report a lane holds: the counts of the request `req` (a send id;
/// ids rise in start order, so "started before" is `<`), received at
/// `received`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeldReport {
    pub req: u64,
    pub req_start: Ms,
    pub received: Ms,
    pub hits: Vec<u32>,
    pub restricted: Vec<Ms>,
}

/// What rule 1 needs to know of a send on the lane.
#[derive(Clone, Copy, Debug)]
pub struct SendView {
    pub id: u64,
    pub start: Ms,
    /// The exchange's end (answer, or the deadline for a lost send).
    pub end: Option<Ms>,
    /// A GET or a POST; a free HEAD is not counted (N24).
    pub counted: bool,
    /// Answered with a 2xx: proof it reached the server and was counted
    /// (a lost send may never have arrived; a 429 or a 5xx may not count).
    pub ok2xx: bool,
}

/// Which sends a report leaves out and the lane adds back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CountReading {
    /// The rule's words: every send started after the report's request.
    Literal,
    /// A restatement this model tests: also every send that was still in
    /// flight when the report's request started (its arrival at the server
    /// may come after the report's). Equal to `Literal` while one send is
    /// in flight per lane.
    InFlightToo,
}

/// A newer report replaces; an older one is dropped.
pub fn accepts(held: Option<&HeldReport>, req: u64) -> bool {
    held.is_none_or(|h| req > h.req)
}

/// The sends the lane adds to its report.
pub fn added<'a>(
    report: &'a HeldReport,
    sends: &'a [SendView],
    reading: CountReading,
) -> impl Iterator<Item = &'a SendView> + 'a {
    sends.iter().filter(move |s| {
        s.counted
            && s.id != report.req
            && (s.id > report.req
                || (reading == CountReading::InFlightToo
                    && s.id < report.req
                    && s.end.is_none_or(|e| e >= report.req_start)))
    })
}

/// The lane's count per window, and `as_of`: the latest of the report's
/// receipt and the end of every added send that has ended (the daemon's
/// `assume_counted` moves `last_response` to such an end).
pub fn count(report: &HeldReport, sends: &[SendView], reading: CountReading) -> (Vec<u32>, Ms) {
    let mut n = 0u32;
    let mut as_of = report.received;
    for s in added(report, sends, reading) {
        n += 1;
        if let Some(e) = s.end {
            as_of = as_of.max(e);
        }
    }
    (report.hits.iter().map(|h| h + n).collect(), as_of)
}

/// The dated hits the padding reads: every counted send of the lane that
/// has ended, dated at its exchange's end, ascending.
pub fn history(sends: &[SendView]) -> Vec<Ms> {
    let mut h: Vec<Ms> = sends.iter().filter(|s| s.counted).filter_map(|s| s.end).collect();
    h.sort_unstable();
    h
}

/// Which padding the count term uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Padding {
    /// `next_safe_send` as ported.
    Port,
    /// A restatement this model tests: an own hit stands for one of the
    /// report's hits only if it surely is one (it ended before the report's
    /// request started, or is that request, was answered 2xx, and started within
    /// `period - bucket` before the report was received: the shortest life a
    /// hit has under either bucket reading); every other hit of the report is
    /// dated at `as_of`; the sends added after the report are dated at
    /// their ends. The window frees when the `count - max`-th oldest of
    /// those leaves. A reported restriction and a saturated window both
    /// apply (the port takes the restriction alone).
    KnownByStart,
}

/// The lane's count term: when the padding lets the next send start, or
/// `None` (now).
pub fn count_deadline(
    policy: &PolicyDef,
    report: &HeldReport,
    sends: &[SendView],
    reading: CountReading,
    buffer: Ms,
    padding: Padding,
) -> Option<Ms> {
    if padding == Padding::KnownByStart {
        return count_deadline_by_start(policy, report, sends, reading, buffer);
    }
    let (hits, as_of) = count(report, sends, reading);
    let views: Vec<WindowView> = policy
        .windows
        .iter()
        .enumerate()
        .map(|(i, w)| WindowView {
            max: w.max,
            period: w.period,
            bucket: policy.bucket(i),
            hits: hits.get(i).copied().unwrap_or(0),
            restricted: report.restricted.get(i).copied().unwrap_or(0),
        })
        .collect();
    next_safe_send(&views, &history(sends), as_of, buffer)
}

fn count_deadline_by_start(
    policy: &PolicyDef,
    report: &HeldReport,
    sends: &[SendView],
    reading: CountReading,
    buffer: Ms,
) -> Option<Ms> {
    let (hits, as_of) = count(report, sends, reading);
    let added_ids: Vec<u64> = added(report, sends, reading).map(|s| s.id).collect();
    let mut next: Option<Ms> = None;
    for (i, w) in policy.windows.iter().enumerate() {
        let b = policy.bucket(i);
        let restricted = report.restricted.get(i).copied().unwrap_or(0);
        // Both terms, unlike the port, which skips the saturation check
        // while a restriction is reported.
        let r = (restricted > 0).then_some(as_of + restricted + b + buffer);
        let d = if hits[i] >= w.max {
            let mut surely: Vec<Ms> = sends
                .iter()
                .filter(|s| s.counted && !added_ids.contains(&s.id))
                .filter(|s| s.ok2xx)
                .filter(|s| s.id == report.req || (s.id < report.req && s.end.is_some_and(|e| e <= report.req_start)))
                // Surely still in the report: a hit lives at least
                // `period - bucket` (the floor reading, which the real
                // journals fit; replay/real), so only an own hit started
                // within that much before the report's receipt surely is one.
                .filter(|s| s.start > report.received - (w.period - b))
                .filter_map(|s| s.end)
                .collect();
            surely.sort_unstable();
            let in_report = report.hits[i] as usize;
            if surely.len() > in_report {
                surely.drain(..surely.len() - in_report);
            }
            let mut list = surely.clone();
            list.extend(std::iter::repeat_n(as_of, in_report - surely.len()));
            for s in sends.iter().filter(|s| added_ids.contains(&s.id)) {
                // an added send still in flight has no date yet: it leaves last
                list.push(s.end.unwrap_or(Ms::MAX / 4));
            }
            list.sort_unstable();
            let idx = list.len() - w.max as usize;
            Some(list[idx] + w.period + b + buffer)
        } else {
            None
        };
        for d in [r, d].into_iter().flatten() {
            next = Some(next.map_or(d, |n: Ms| n.max(d)));
        }
    }
    next
}

/// The wait of a lane no report has reached: `wait` after the end of the
/// last GET or POST, when that send brought no report. `last` is
/// `(end, reported)` of the lane's latest counted send. Reading: "after" is
/// after the exchange's end.
pub fn unreached_wait(last: Option<(Option<Ms>, bool)>, wait: Ms) -> Option<Ms> {
    match last {
        Some((Some(end), false)) => Some(end + wait),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(req: u64, start: Ms, received: Ms, hits: u32) -> HeldReport {
        HeldReport { req, req_start: start, received, hits: vec![hits], restricted: vec![0] }
    }

    #[test]
    fn a_report_replaces_and_later_sends_add() {
        let r = rep(3, 1000, 1100, 4);
        let sends = [
            SendView { id: 2, start: 800, end: Some(900), counted: true, ok2xx: true },
            SendView { id: 3, start: 1000, end: Some(1100), counted: true, ok2xx: true },
            SendView { id: 4, start: 1200, end: Some(1300), counted: true, ok2xx: true },
            SendView { id: 5, start: 1400, end: None, counted: true, ok2xx: true },
        ];
        let (c, as_of) = count(&r, &sends, CountReading::Literal);
        assert_eq!(c, vec![6]);
        assert_eq!(as_of, 1300);
    }

    #[test]
    fn an_older_report_is_dropped() {
        assert!(!accepts(Some(&rep(3, 0, 0, 0)), 2));
        assert!(accepts(Some(&rep(3, 0, 0, 0)), 4));
        assert!(accepts(None, 0));
    }

    #[test]
    fn in_flight_too_adds_a_send_overlapping_the_reports_request() {
        let r = rep(3, 1000, 1100, 4);
        let sends = [SendView { id: 2, start: 800, end: Some(1500), counted: true, ok2xx: true }];
        assert_eq!(count(&r, &sends, CountReading::Literal).0, vec![4]);
        assert_eq!(count(&r, &sends, CountReading::InFlightToo).0, vec![5]);
    }
}
