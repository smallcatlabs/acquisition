//! Question 6: how many requests each strategy completes against the
//! bucketed server, with the bucket's phase unknown to the client.
//!
//! Shared inputs (every strategy): one route, one policy, an unbounded
//! backlog from t = 0; the client holds a report of 0 hits taken just
//! before t = 0 (a free HEAD, N24) and knows the policy's limits from it;
//! no foreign hits; each send reaches the server `ARRIVAL` ms after it
//! starts and is answered `LATENCY` ms after it starts, always with a
//! usable report; the spacing (200 ms) and one send in flight hold for
//! every strategy but the server-only bound. The client never learns the
//! phase (no strategy reads the drop of a count to find the grid).

use crate::lane::{self, CountReading, HeldReport, SendView};
use crate::policy::{BUFFER, Ms, PolicyDef};
use crate::server::{Expiry, Server, Src};

pub const ARRIVAL: Ms = 50;
pub const LATENCY: Ms = 100;
pub const SPACING: Ms = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strategy {
    /// The design: rule 1's count, the ported `next_safe_send`, the spacing.
    BurstThenStall,
    /// Evenly spaced at `max over windows of ceil((P + b) / max)`.
    EvenSafe,
    /// Evenly spaced at `max over windows of ceil((P + b + 1 s) / max)`.
    EvenBuffered,
    /// N26's design note: evenly spaced at `max over windows of P / max`.
    EvenNaive,
    /// The earliest schedule every phase allows, under the spacing and one
    /// send in flight: arrival `a_i >= a_{i-max_w} + P_w + b_w` per window.
    Greedy,
    /// The same with no spacing and no limit on sends in flight: the bound
    /// on any client of the server.
    GreedyServerOnly,
}

pub const ALL: [Strategy; 6] = [
    Strategy::BurstThenStall,
    Strategy::EvenSafe,
    Strategy::EvenBuffered,
    Strategy::EvenNaive,
    Strategy::Greedy,
    Strategy::GreedyServerOnly,
];

#[derive(Clone, Debug, Default)]
pub struct Run {
    /// Answers received at or before each horizon.
    pub done_first_window: u32,
    pub done_hour: u32,
    pub done_second_hour: u32,
    pub over: u32,
    pub first_over_at: Option<Ms>,
}

fn even_gap(p: &PolicyDef, extra: Ms, naive: bool) -> Ms {
    p.windows
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let span = if naive { w.period } else { w.period + p.bucket(i) + extra };
            (span + i64::from(w.max) - 1) / i64::from(w.max)
        })
        .max()
        .unwrap()
        .max(SPACING)
}

/// Start times of a strategy that does not read reports.
fn open_loop(p: &PolicyDef, s: Strategy, horizon: Ms) -> Vec<Ms> {
    let mut starts = Vec::new();
    match s {
        Strategy::EvenSafe | Strategy::EvenBuffered | Strategy::EvenNaive => {
            let gap = match s {
                Strategy::EvenSafe => even_gap(p, 0, false),
                Strategy::EvenBuffered => even_gap(p, BUFFER, false),
                _ => even_gap(p, 0, true),
            };
            let mut t = 0;
            while t < horizon {
                starts.push(t);
                t += gap;
            }
        }
        Strategy::Greedy | Strategy::GreedyServerOnly => {
            let gap = if s == Strategy::Greedy { SPACING.max(LATENCY) } else { 0 };
            let mut arr: Vec<Ms> = Vec::new();
            loop {
                let mut a = arr.last().map_or(ARRIVAL, |&x| x + gap);
                for (i, w) in p.windows.iter().enumerate() {
                    let m = w.max as usize;
                    if arr.len() >= m {
                        a = a.max(arr[arr.len() - m] + w.period + p.bucket(i));
                    }
                }
                if a - ARRIVAL >= horizon {
                    break;
                }
                arr.push(a);
            }
            starts = arr.into_iter().map(|a| a - ARRIVAL).collect();
        }
        Strategy::BurstThenStall => unreachable!(),
    }
    starts
}

pub fn simulate(p: &PolicyDef, s: Strategy, phase: &[Ms], expiry: Expiry) -> Run {
    let horizon: Ms = 7_200_000;
    let first_window = p.windows.iter().map(|w| w.period).max().unwrap();
    let mut srv = Server::new(p.clone(), phase.to_vec(), expiry);
    let mut run = Run::default();
    let record = |answered: Ms, status: u16, at: Ms, run: &mut Run| {
        if answered <= first_window {
            run.done_first_window += 1;
        }
        if answered <= 3_600_000 {
            run.done_hour += 1;
        } else if answered <= 7_200_000 {
            run.done_second_hour += 1;
        }
        if status == 429 {
            run.over += 1;
            run.first_over_at.get_or_insert(at);
        }
    };
    if s != Strategy::BurstThenStall {
        for (k, t) in open_loop(p, s, horizon).into_iter().enumerate() {
            prune(&mut srv, t + ARRIVAL);
            let a = srv.arrive(t + ARRIVAL, Src::Own { send: k as u64, route: 0, lifetime: 0 }, true);
            record(t + LATENCY, a.status, t + ARRIVAL, &mut run);
        }
        return run;
    }
    // The design's loop: one send in flight, so each send starts once the
    // last is answered and the rules allow.
    let n = p.windows.len();
    let mut report = HeldReport { req: 0, req_start: -LATENCY, received: 0, hits: vec![0; n], restricted: vec![0; n] };
    let mut sends: Vec<SendView> = vec![SendView { id: 0, start: -LATENCY, end: Some(0), counted: false, ok2xx: true }];
    let mut last_start: Option<Ms> = None;
    let mut now: Ms = 0;
    let mut id = 1u64;
    loop {
        let count = lane::count_deadline(p, &report, &sends, CountReading::Literal, BUFFER, lane::Padding::Port);
        let t = [Some(now), count, last_start.map(|x| x + SPACING)].into_iter().flatten().max().unwrap();
        if t >= horizon {
            break;
        }
        prune(&mut srv, t + ARRIVAL);
        let a = srv.arrive(t + ARRIVAL, Src::Own { send: id, route: 0, lifetime: 0 }, true);
        let end = t + LATENCY;
        if std::env::var("LANES_TRACE").is_ok() {
            eprintln!("start {t:>8} hits {:?} status {} (count term was {:?})", a.hits, a.status, count);
        }
        record(end, a.status, t + ARRIVAL, &mut run);
        sends.push(SendView { id, start: t, end: Some(end), counted: true, ok2xx: true });
        report = HeldReport { req: id, req_start: t, received: end, hits: a.hits, restricted: a.restricted };
        // keep the dated history short: the padding reads only the last period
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

/// The phases tried per window: `steps` evenly spaced offsets in a bucket.
pub fn phase_grid(p: &PolicyDef, steps: i64) -> Vec<Vec<Ms>> {
    let mut out: Vec<Vec<Ms>> = vec![vec![]];
    for i in 0..p.windows.len() {
        let b = p.bucket(i);
        let mut next = Vec::new();
        for ph in &out {
            for k in 0..steps {
                let mut q = ph.clone();
                q.push(b * k / steps);
                next.push(q);
            }
        }
        out = next;
    }
    out
}
