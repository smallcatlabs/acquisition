//! Question 6 (round 3): how many requests each rule completes against the
//! server the real journals fit (floored to a UTC grid of the fitted
//! bucket), with the client's clock skewed against the server's.
//!
//! Shared inputs (every strategy): one route, one policy, an unbounded
//! backlog from the start instant `offset`; the client holds a report of 0
//! hits taken just before (a free HEAD, N24) and knows the policy's limits
//! from it; no foreign hits; each send reaches the server `ARRIVAL` ms
//! after it starts and is answered `LATENCY` ms after it starts, always
//! with a usable report; the spacing (200 ms) and one send in flight hold
//! for every strategy but the server-only bound. The server's grid is at
//! `skew` on the client's clock (the client takes it at 0). The round-2
//! version (S3 server, phase unknown) is `tight.rs` at round 2 and
//! `results/q6.txt`.

use crate::lane::{self, CountReading, HeldReport, Padding, SendView};
use crate::policy::{BUFFER, Ms, PolicyDef};
use crate::server::{Expiry, Server, Src};

pub const ARRIVAL: Ms = 50;
pub const LATENCY: Ms = 100;
pub const SPACING: Ms = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// (a) The ported padding as on main: rule 1's count as written,
    /// `next_safe_send`, the 1 s buffer, the spacing.
    Port,
    /// (b) The restated padding: `KnownByStart` with the `P - b` cut,
    /// rule 1's restated count, the 1 s buffer.
    KnownByStart,
    /// (c) Bucket arithmetic with margin `m` ms, rule 1's restated count.
    Bucket(Ms),
    /// Round 4, rule B ("report-only") with margin `m`.
    ReportOnly(Ms),
    /// Round 4, rule B2 (one period after arrival, own history) with `m`.
    Arrival(Ms),
    /// (d) The earliest send the server would accept, knowing the server's
    /// state exactly (grid, skew, every arrival), under the spacing and one
    /// send in flight: the most any safe rule can complete under these
    /// inputs.
    GreedyKnown,
    /// The same without the spacing and the in-flight rule: the bound on
    /// any client of the server.
    GreedyServerOnly,
}

pub const ALL: [Strategy; 11] = [
    Strategy::Port,
    Strategy::KnownByStart,
    Strategy::Bucket(250),
    Strategy::Bucket(500),
    Strategy::Bucket(1000),
    Strategy::ReportOnly(0),
    Strategy::ReportOnly(100),
    Strategy::Arrival(0),
    Strategy::Arrival(100),
    Strategy::GreedyKnown,
    Strategy::GreedyServerOnly,
];

#[derive(Clone, Debug, Default)]
pub struct Run {
    /// Answers received within the longest period from the start.
    pub done_first_window: u32,
    pub done_hour: u32,
    pub done_second_hour: u32,
    /// Sends answered 429.
    pub over: u32,
    /// Per window: the most the server's count went over the limit.
    pub max_excess: Vec<u32>,
    /// The surprise detectors (`surprise.rs`) at every report of the
    /// design's loop: the 1-based index of the first own send whose report
    /// tripped (a) or (c), and which; the first that tripped (b).
    pub first_ac: Option<(u32, char)>,
    pub first_b: Option<u32>,
    /// Sends answered 429 up to and including the first (a)/(c) trip (all
    /// of them if none tripped).
    pub over_until_ac: u32,
    /// Sends answered 429 before the first (b) trip.
    pub over_before_b: u32,
    /// When the 100th answer came, from the start (a refresh of 100 tabs).
    pub t100: Option<Ms>,
}

pub fn simulate(p: &PolicyDef, s: Strategy, skew: Ms, offset: Ms, expiry: Expiry) -> Run {
    simulate_with(p, s, skew, offset, expiry, None, false)
}

/// `simulate` against a server with these bucket sizes (a wrong grid).
pub fn simulate_with(
    p: &PolicyDef,
    s: Strategy,
    skew: Ms,
    offset: Ms,
    expiry: Expiry,
    buckets: Option<Vec<Ms>>,
    fallback: bool,
) -> Run {
    let horizon: Ms = 7_200_000;
    let first_window = p.windows.iter().map(|w| w.period).max().unwrap();
    let n = p.windows.len();
    let mut srv = Server::new(p.clone(), vec![skew; n], expiry);
    srv.buckets = buckets;
    let mut run = Run { max_excess: vec![0; n], ..Run::default() };
    let mut answers = 0u32;
    let mut record = |answered: Ms, a: &crate::server::ServerAnswer, run: &mut Run| {
        let rel = answered - offset;
        answers += 1;
        if answers == 100 {
            run.t100 = Some(rel);
        }
        if rel <= first_window {
            run.done_first_window += 1;
        }
        if rel <= 3_600_000 {
            run.done_hour += 1;
        } else if rel <= 7_200_000 {
            run.done_second_hour += 1;
        }
        if a.status == 429 {
            run.over += 1;
        }
        for (w, win) in p.windows.iter().enumerate() {
            run.max_excess[w] = run.max_excess[w].max(a.hits[w].saturating_sub(win.max));
        }
    };
    let mut id = 1u64;
    if let Strategy::GreedyKnown | Strategy::GreedyServerOnly = s {
        let constrained = s == Strategy::GreedyKnown;
        let mut now = offset;
        let mut last_start: Option<Ms> = None;
        loop {
            let mut t = if constrained { last_start.map_or(now, |x| now.max(x + SPACING)) } else { now };
            // the earliest start whose arrival the server accepts
            loop {
                let a = t + ARRIVAL;
                prune(&mut srv, a);
                let mut wait: Option<Ms> = None;
                for (w, win) in p.windows.iter().enumerate() {
                    if srv.count_where(w, a, |_| true) >= win.max {
                        let first_leave =
                            srv.hits.iter().filter(|h| srv.counted_at(w, h, a)).map(|h| srv.expiry_of(w, h.t)).min().unwrap();
                        let leave = if matches!(srv.expiry, Expiry::Inclusive | Expiry::SlidingInclusive) { first_leave + 1 } else { first_leave };
                        wait = Some(wait.map_or(leave, |x: Ms| x.max(leave)));
                    }
                }
                match wait {
                    None => break,
                    Some(l) => t = t.max(l - ARRIVAL),
                }
            }
            if t - offset >= horizon {
                break;
            }
            let a = srv.arrive(t + ARRIVAL, Src::Own { send: id, route: 0, lifetime: 0 }, true);
            record(t + LATENCY, &a, &mut run);
            last_start = Some(t);
            now = if constrained { t + LATENCY } else { t };
            id += 1;
        }
        return run;
    }
    let (padding, reading) = match s {
        Strategy::Port => (Padding::Port, CountReading::Literal),
        Strategy::KnownByStart => (Padding::KnownByStart, CountReading::InFlightToo),
        Strategy::Bucket(m) => (Padding::Bucket(m), CountReading::InFlightToo),
        Strategy::ReportOnly(m) => (Padding::ReportOnly { m, pen: false }, CountReading::InFlightToo),
        Strategy::Arrival(m) => (Padding::Arrival { m, pen: false }, CountReading::InFlightToo),
        _ => unreachable!(),
    };
    let mut report =
        HeldReport { req: 0, req_start: offset - LATENCY, received: offset, hits: vec![0; n], restricted: vec![0; n] };
    let mut sends: Vec<SendView> =
        vec![SendView { id: 0, start: offset - LATENCY, end: Some(offset), counted: false, ok2xx: true }];
    let mut last_start: Option<Ms> = None;
    let mut now: Ms = offset;
    let mut pen = false;
    loop {
        let pad = if fallback && pen { padding.penalized() } else { padding };
        let count = lane::count_deadline(p, &report, &sends, reading, BUFFER, pad);
        let t = [Some(now), count, last_start.map(|x| x + SPACING)].into_iter().flatten().max().unwrap();
        if t - offset >= horizon {
            break;
        }
        prune(&mut srv, t + ARRIVAL);
        let a = srv.arrive(t + ARRIVAL, Src::Own { send: id, route: 0, lifetime: 0 }, true);
        let end = t + LATENCY;
        if std::env::var("LANES_TRACE").is_ok() {
            eprintln!("start {t:>8} hits {:?} status {} (count term was {:?})", a.hits, a.status, count);
        }
        record(end, &a, &mut run);
        pen |= a.status == 429;
        sends.push(SendView { id, start: t, end: Some(end), counted: true, ok2xx: a.status == 200 });
        let m = if let Padding::Bucket(m) = padding { m } else { 250 };
        let d = crate::surprise::detect(p, sends.last().unwrap(), true, a.status, &a.hits, &a.restricted, &sends, m);
        let k = id as u32;
        if run.first_ac.is_none() {
            run.over_until_ac += u32::from(a.status == 429);
            if d.any_a_or_c() {
                run.first_ac = Some((k, if d.restricted { 'a' } else { 'c' }));
            }
        }
        if run.first_b.is_none() {
            if d.above.iter().any(|&x| x) {
                run.first_b = Some(k);
            } else {
                run.over_before_b += u32::from(a.status == 429);
            }
        }
        report = HeldReport { req: id, req_start: t, received: end, hits: a.hits, restricted: a.restricted };
        // keep the dated history short: the paddings read only the last period
        let longest = p.windows.iter().map(|w| w.period).max().unwrap() + 120_000;
        sends.retain(|v| v.end.is_none_or(|e| e + longest >= end));
        last_start = Some(t);
        now = end;
        id += 1;
    }
    run
}

fn prune(srv: &mut Server, now: Ms) {
    let n = srv.policy.windows.len();
    let keep: Vec<bool> = srv.hits.iter().map(|h| (0..n).any(|w| srv.expiry_of(w, h.t) >= now)).collect();
    let mut i = 0;
    srv.hits.retain(|_| {
        let k = keep[i];
        i += 1;
        k
    });
}

/// The start instants tried: `steps` evenly spaced over the longest bucket.
pub fn offsets(p: &PolicyDef, steps: i64) -> Vec<Ms> {
    let b = (0..p.windows.len()).map(|i| p.fitted_bucket(i)).max().unwrap();
    (0..steps).map(|k| b * k / steps).collect()
}
