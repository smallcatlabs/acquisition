//! Fit server readings of a rate-limit window to the reported counts.
//!
//! ```text
//! fit <events.tsv> [--delta 0.3] [--sources RQS] [--policy NAME]
//!     [--head-counted] [--no-4xx] [--hourly] [--marks <file>]
//! ```
//!
//! `events.tsv` is `replay/extract.py`'s output (times, statuses, policies,
//! counts; nothing private). Every source's sends on one policy go onto
//! one timeline, the account's one counter; a Rust send that appears in
//! two journals (they are cumulative copies) is kept once.
//!
//! A request's arrival is unknown inside an interval: a Qt capture's
//! `[sent, received]`; an end-only Rust line's `[end - delta, end]`.
//! A reading gives the instant `E(a)` a hit arriving at `a` stops
//! counting; it counts at `t` iff it arrived before `t` and `E(a) > t`.
//! - `sliding`: `a + P`; `lag L`: `a + P + L`;
//! - `up b`: `bucket_end(a) + P`; `down b`: `bucket_start(a) + P`, the
//!   grid `phi + k b` (epoch seconds), `phi` scanned.
//!
//! Per report and window, the reading's count lies in `[min, max]` over
//! the intervals; `below` (reported < min) is a refutation no other
//! client can cause; `above` (reported > max) is a reading that lets a
//! hit go too soon, or a hit no record holds.

use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, PartialEq)]
enum Counted {
    Yes,
    No,
    Maybe,
}

#[derive(Clone)]
struct Ev {
    lo: f64,
    hi: f64,
    k: Counted,
    rep: Option<(u32, u32)>, // (hits, period) for the window under fit
    ds: String,
    seq: String,
}

#[derive(Default, Clone, Copy)]
struct Res {
    n: u32,
    exact: u32,
    inn: u32,
    below: u32,
    above: u32,
}

#[derive(Clone, Copy)]
enum Reading {
    Sliding,
    Lag(f64),
    Up(f64, f64),
    Down(f64, f64),
}

impl Reading {
    fn e(&self, a: f64, p: f64) -> f64 {
        match *self {
            Reading::Sliding => a + p,
            Reading::Lag(l) => a + p + l,
            Reading::Up(b, phi) => ((a - phi) / b).floor() * b + phi + b + p,
            Reading::Down(b, phi) => ((a - phi) / b).floor() * b + phi + p,
        }
    }
}

fn run(ev: &[Ev], p: u32, r: Reading, keep: &dyn Fn(usize) -> bool, marks: Option<&mut Vec<String>>) -> Res {
    let pf = p as f64;
    let mut res = Res::default();
    let mut marks = marks;
    let mut start = 0usize;
    for j in 0..ev.len() {
        let Some((c, per)) = ev[j].rep else { continue };
        if per != p || !keep(j) {
            continue;
        }
        let (lo_r, hi_r) = (ev[j].lo, ev[j].hi);
        let mut mn = (ev[j].k == Counted::Yes) as u32;
        let mut mx = (ev[j].k != Counted::No) as u32;
        let horizon = pf + 70.0;
        while start < ev.len() && ev[start].hi < lo_r - horizon {
            start += 1;
        }
        for i in start..ev.len() {
            if i == j {
                continue;
            }
            let e = &ev[i];
            if e.lo >= hi_r {
                if e.hi > hi_r + 5.0 {
                    break;
                }
                continue;
            }
            if e.k == Counted::No {
                continue;
            }
            if r.e(e.hi, pf) <= lo_r {
                continue;
            }
            mx += 1;
            if e.k == Counted::Yes && e.hi < lo_r && r.e(e.lo, pf) > hi_r {
                mn += 1;
            }
        }
        res.n += 1;
        let verdict = if c < mn {
            res.below += 1;
            "below"
        } else if c > mx {
            res.above += 1;
            "above"
        } else {
            res.inn += 1;
            if mn == mx && mx == c {
                res.exact += 1;
            }
            ""
        };
        if !verdict.is_empty()
            && let Some(m) = marks.as_deref_mut()
        {
            m.push(format!("{}\t{}\t{}\treported {}\tmin {}\tmax {}", ev[j].ds, ev[j].seq, verdict, c, mn, mx));
        }
    }
    res
}

/// Phases as runs on a circle of `b` seconds, e.g. "4.97..0.03".
fn runs(ps: &[f64], step: f64, b: f64) -> String {
    if ps.is_empty() {
        return "none".into();
    }
    let n = (b / step).round() as usize;
    let mut on = vec![false; n];
    for &p in ps {
        on[((p / step).round() as usize) % n] = true;
    }
    if on.iter().all(|&x| x) {
        return "all".into();
    }
    let start = on.iter().position(|&x| !x).unwrap();
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        let k = (start + i) % n;
        if on[k] {
            let a = k;
            let mut len = 0;
            while i < n && on[(start + i) % n] {
                i += 1;
                len += 1;
            }
            let e = (a + len - 1) % n;
            out.push(format!("{:.2}..{:.2}", a as f64 * step, e as f64 * step));
        } else {
            i += 1;
        }
    }
    out.join(", ")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = &args[0];
    let get = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let has = |f: &str| args.iter().any(|a| a == f);
    let delta: f64 = get("--delta").map(|s| s.parse().unwrap()).unwrap_or(0.3);
    let sources = get("--sources").unwrap_or_else(|| "RQS".into());
    let only = get("--policy");
    let head_counted = has("--head-counted");
    let c4xx = !has("--no-4xx");
    let hourly = has("--hourly");
    let lag_list: Vec<f64> = get("--lags").unwrap_or_else(|| "-5,-2,-1,0,1,5,10,20,30,60".into()).split(',').map(|x| x.parse().unwrap()).collect();
    let only_lags = has("--only-lags");
    let fine: f64 = get("--fine").map(|s| s.parse().unwrap()).unwrap_or(0.05);
    let marks_file = get("--marks");
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let col = |n: &str| header.iter().position(|h| *h == n).unwrap();
    let (cds, cseq, cpol, cm, cst, clo, chi, chs, chits, cper, cmax) = (
        col("dataset"), col("seq"), col("policy"), col("method"), col("status"), col("lo"), col("hi"),
        col("has_start"), col("hits"), col("periods"), col("maxes"),
    );
    let mut seen = HashSet::new();
    let mut by_pol: BTreeMap<String, Vec<Vec<String>>> = BTreeMap::new();
    for l in lines {
        let f: Vec<String> = l.split('\t').map(|s| s.to_string()).collect();
        let src = f[cds].chars().next().unwrap();
        if !sources.contains(src) || f[cpol].is_empty() {
            continue;
        }
        if let Some(o) = &only
            && &f[cpol] != o
        {
            continue;
        }
        let fam = if src == 'Q' { f[cds].clone() } else { "R".into() };
        let key = (fam, f[chi].clone(), f[cm].clone(), f[cst].clone(), f[cpol].clone(), f[chits].clone());
        if !seen.insert(key) {
            continue;
        }
        by_pol.entry(f[cpol].clone()).or_default().push(f);
    }
    println!(
        "fit: delta {delta} s (end-only lines); sources {sources}; HEAD counted {head_counted}; 4xx counted {c4xx}"
    );
    let mut all_marks = Vec::new();
    for (pol, rows) in &by_pol {
        let nrep = rows.iter().filter(|f| !f[chits].is_empty()).count();
        let Some(first) = rows.iter().find(|f| !f[cper].is_empty()) else { continue };
        if nrep < 30 {
            println!("\n{pol}: {nrep} reports, too few to fit");
            continue;
        }
        let periods: Vec<u32> = first[cper].split(',').map(|x| x.parse().unwrap()).collect();
        let maxes: Vec<String> = first[cmax].split(',').map(|x| x.to_string()).collect();
        for (w, &p) in periods.iter().enumerate() {
            let mut ev: Vec<Ev> = rows
                .iter()
                .map(|f| {
                    let hi: f64 = f[chi].parse().unwrap();
                    let lo = if f[chs] == "1" { f[clo].parse().unwrap() } else { hi - delta };
                    let k = match (f[cm].as_str(), f[cst].as_str()) {
                        (_, "none") => Counted::Maybe,
                        ("HEAD", _) => if head_counted { Counted::Yes } else { Counted::No },
                        (_, s) => {
                            let s: u32 = s.parse().unwrap_or(0);
                            if (200..300).contains(&s) {
                                Counted::Yes
                            } else if (400..500).contains(&s) && s != 429 {
                                if c4xx { Counted::Yes } else { Counted::No }
                            } else {
                                Counted::Maybe
                            }
                        }
                    };
                    let rep = if f[chits].is_empty() {
                        None
                    } else {
                        let h: Vec<u32> = f[chits].split(',').map(|x| x.parse().unwrap()).collect();
                        let pp: Vec<u32> = f[cper].split(',').map(|x| x.parse().unwrap()).collect();
                        if h.len() > w { Some((h[w], pp[w])) } else { None }
                    };
                    Ev { lo, hi, k, rep, ds: f[cds].clone(), seq: f[cseq].clone() }
                })
                .collect();
            ev.sort_by(|a, b| a.hi.partial_cmp(&b.hi).unwrap());
            println!("\n{pol} window {w} ({}:{p}): {} requests on the timeline", maxes.get(w).cloned().unwrap_or_default(), ev.len());
            let all = |_: usize| true;
            let lags: Vec<f64> = lag_list.clone();
            for r in lags.iter().map(|&l| Reading::Lag(l)) {
                let name = match r { Reading::Lag(l) if l == 0.0 => "sliding".to_string(), Reading::Lag(l) => format!("lag {l}"), _ => unreachable!() };
                let res = run(&ev, p, r, &all, None);
                println!("  {name:9} n {:5} exact {:5} in {:5} below {:5} above {:5}", res.n, res.exact, res.inn, res.below, res.above);
            }
            if only_lags {
                continue;
            }
            for b in [1.0f64, 5.0, 10.0, 60.0] {
                for up in [true, false] {
                    let step = if b <= 5.0 { fine } else { (b / 100.0).max(0.05) };
                    let mut profile = Vec::new();
                    let mut phi = 0.0;
                    while phi < b - 1e-9 {
                        let r = if up { Reading::Up(b, phi) } else { Reading::Down(b, phi) };
                        profile.push((phi, run(&ev, p, r, &all, None)));
                        phi += step;
                    }
                    let score = |r: &Res| r.below + r.above;
                    let best = profile.iter().min_by_key(|(_, r)| (score(r), u32::MAX - r.exact)).unwrap();
                    let at_best: Vec<f64> = profile.iter().filter(|(_, r)| score(r) == score(&best.1)).map(|(p, _)| *p).collect();
                    let no_below: Vec<f64> = profile.iter().filter(|(_, r)| r.below == 0).map(|(p, _)| *p).collect();
                    let worst = profile.iter().map(|(_, r)| score(r)).max().unwrap();
                    let name = format!("{} {b}", if up { "up" } else { "down" });
                    let r = best.1;
                    println!(
                        "  {name:9} n {:5} exact {:5} in {:5} below {:5} above {:5}  best phase {:.2} of {b} s (step {step:.2}); \
                         phases at the best misfit: {}; phases with no below ({}/{}): {}; worst phase misfit {worst}",
                        r.n, r.exact, r.inn, r.below, r.above, best.0, runs(&at_best, step, b), no_below.len(), profile.len(), runs(&no_below, step, b)
                    );
                    if marks_file.is_some() && (b == 5.0 || b == 60.0) {
                        let mut m = Vec::new();
                        let rd = if up { Reading::Up(b, best.0) } else { Reading::Down(b, best.0) };
                        run(&ev, p, rd, &all, Some(&mut m));
                        for x in m {
                            all_marks.push(format!("{pol}\twindow {w}\t{name} phase {:.2}\t{x}", best.0));
                        }
                    }
                    if hourly && !up && (b == 5.0 || b == 60.0) {
                        let t0 = ev[0].hi;
                        let mut slices: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
                        for (j, e) in ev.iter().enumerate() {
                            if let Some((_, per)) = e.rep
                                && per == p
                            {
                                slices.entry(((e.hi - t0) / 7200.0).floor() as i64).or_default().push(j);
                            }
                        }
                        for (s, js) in slices {
                            if js.len() < 60 {
                                continue;
                            }
                            let set: HashSet<usize> = js.iter().copied().collect();
                            let keep = |j: usize| set.contains(&j);
                            let mut prof = Vec::new();
                            let mut phi = 0.0;
                            while phi < b - 1e-9 {
                                prof.push((phi, run(&ev, p, Reading::Down(b, phi), &keep, None)));
                                phi += step;
                            }
                            let bm = prof.iter().map(|(_, r)| score(r)).min().unwrap();
                            let at: Vec<f64> = prof.iter().filter(|(_, r)| score(r) == bm).map(|(p, _)| *p).collect();
                            let nb: Vec<f64> = prof.iter().filter(|(_, r)| r.below == 0).map(|(p, _)| *p).collect();
                            println!(
                                "      slice {s:4} (2 h each from the first request; {} reports): best misfit {bm} at phases {}; no-below phases {}",
                                js.len(), runs(&at, step, b), runs(&nb, step, b)
                            );
                        }
                    }
                }
            }
        }
    }
    if let Some(mf) = marks_file {
        std::fs::write(mf, all_marks.join("\n") + "\n").unwrap();
    }
}
