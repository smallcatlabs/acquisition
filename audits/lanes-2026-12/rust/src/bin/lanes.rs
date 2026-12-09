//! `lanes search ...`, `lanes q6`, `lanes replay ...`: see README.md.

use std::fmt::Write as _;
use std::time::Instant;

use lanes_model::lane::CountReading;
use lanes_model::policy::{self, Ms};
use lanes_model::search::{self, Outcome};
use lanes_model::server::Expiry;
use lanes_model::tight::{self, Strategy};
use lanes_model::world::{Config, Reply, replay};

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(|s| s.as_str())
}
fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

pub fn config_from(args: &[String]) -> Config {
    let pol = policy::by_name(arg(args, "--policy").unwrap_or("syn-2-10")).expect("unknown policy");
    let routes: u8 = arg(args, "--routes").map_or(1, |s| s.parse().unwrap());
    let mut c = Config::design(pol, routes);
    // the three restatements first, so a guard flag after it still applies
    if flag(args, "--restated") {
        c.padding = lanes_model::lane::Padding::KnownByStart;
        c.reading = CountReading::InFlightToo;
        c.unreached_wait = 75_000;
    }
    if flag(args, "--no-inflight") {
        c.one_in_flight = false;
    }
    if flag(args, "--no-unreached") {
        c.unreached_wait = 0;
    }
    if let Some(u) = arg(args, "--unreached") {
        c.unreached_wait = u.parse().unwrap();
    }
    if let Some(b) = arg(args, "--buffer") {
        c.buffer = b.parse().unwrap();
    }
    if let Some(s) = arg(args, "--spacing") {
        c.spacing = s.parse().unwrap();
    }
    if arg(args, "--reading") == Some("inflight") {
        c.reading = CountReading::InFlightToo;
    }
    if flag(args, "--503-uncounted") {
        c.uncounted_503 = true;
    }
    if flag(args, "--no-ladder") {
        c.ladder = false;
    }
    if flag(args, "--watch-surprise") {
        c.watch_surprise = true;
    }
    if let Some(b) = arg(args, "--server-buckets") {
        c.server_buckets = Some(b.split(',').map(|x| x.parse().unwrap()).collect());
    }
    if flag(args, "--watch-restriction") {
        c.watch_restriction = true;
    }
    if flag(args, "--429-uncounted") {
        c.count_429 = false;
    }
    if arg(args, "--padding") == Some("port") {
        c.padding = lanes_model::lane::Padding::Port;
    }
    if arg(args, "--padding") == Some("by-start") {
        c.padding = lanes_model::lane::Padding::KnownByStart;
    }
    // round 3: bucket arithmetic with margin m (ms), with rule 1's restated count
    if let Some(m) = arg(args, "--padding").and_then(|p| p.strip_prefix("bucket:")) {
        c.padding = lanes_model::lane::Padding::Bucket(m.parse().unwrap());
        c.reading = CountReading::InFlightToo;
    }
    // round 4: rule B and rule B2, with margin m (ms), rule 1's restated count
    if let Some(m) = arg(args, "--padding").and_then(|p| p.strip_prefix("report-only:")) {
        c.padding = lanes_model::lane::Padding::ReportOnly { m: m.parse().unwrap(), pen: false };
        c.reading = CountReading::InFlightToo;
    }
    if let Some(m) = arg(args, "--padding").and_then(|p| p.strip_prefix("arrival:")) {
        c.padding = lanes_model::lane::Padding::Arrival { m: m.parse().unwrap(), pen: false };
        c.reading = CountReading::InFlightToo;
    }
    if flag(args, "--fallback") {
        c.fallback = true;
    }
    if arg(args, "--expiry") == Some("exclusive") {
        c.expiry = Expiry::Exclusive;
    }
    if arg(args, "--expiry") == Some("sliding") {
        c.expiry = Expiry::Sliding;
    }
    if arg(args, "--expiry") == Some("sliding-inclusive") {
        c.expiry = Expiry::SlidingInclusive;
    }
    if arg(args, "--expiry") == Some("inclusive") {
        c.expiry = Expiry::Inclusive;
    }
    if arg(args, "--expiry") == Some("floor") {
        c.expiry = Expiry::Floor;
    }
    if let Some(f) = arg(args, "--foreign") {
        c.max_foreign = f.parse().unwrap();
    }
    if let Some(f) = arg(args, "--restarts") {
        c.max_restarts = f.parse().unwrap();
    }
    if flag(args, "--no-head") {
        c.head = false;
    }
    if flag(args, "--no-defer") {
        c.defer = false;
    }
    if flag(args, "--no-lose") {
        c.lose = false;
    }
    if let Some(f) = arg(args, "--flag") {
        for r in f.split(',') {
            c.flagged[r.parse::<usize>().unwrap()] = true;
        }
    }
    if let Some(r) = arg(args, "--replies") {
        c.replies = r
            .split(',')
            .map(|x| match x {
                "r" => Reply::Report,
                "2" => Reply::NoReport2xx,
                "5" => Reply::NoReport5xx,
                _ => panic!("reply {x}"),
            })
            .collect();
    }
    if let Some(k) = arg(args, "--tick-k") {
        c.tick_k = k.parse().unwrap();
    }
    if let Some(k) = arg(args, "--max-sends") {
        c.max_sends = k.parse().unwrap();
    }
    c
}

fn report(cfg: &Config, o: &Outcome, depth: u8, phases: &[Vec<Ms>], secs: f64, cmd: &str) -> String {
    let mut s = String::new();
    writeln!(s, "command: {cmd}").unwrap();
    writeln!(
        s,
        "depth {depth}, phases {phases:?}, nodes {}, {:.1} s{}",
        o.nodes,
        secs,
        if o.truncated { " (TRUNCATED at the node cap)" } else { "" }
    )
    .unwrap();
    if o.shortest.is_empty() {
        writeln!(s, "no window over its limit in any class within these bounds").unwrap();
    }
    for (class, w) in &o.shortest {
        let f = w.finding.as_ref().unwrap();
        let (e, _) = &o.largest[class];
        writeln!(s, "\n== {class:?}: shortest {} events (excess {}), largest excess within depth {}", w.events.len(), f.excess(), e).unwrap();
        writeln!(s, "events: {}", lanes_model::world::compact(&w.events)).unwrap();
        s += &replay(cfg, &w.phase, &w.events).0;
    }
    for (g, w) in &o.binding {
        writeln!(s, "\n-- guard {g:?} binds after {} events (a route would start earlier, or at all, without it)", w.events.len()).unwrap();
        writeln!(s, "events: {}", lanes_model::world::compact(&w.events)).unwrap();
        s += &replay(cfg, &w.phase, &w.events).0;
    }
    s
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("help");
    match cmd {
        "search" => {
            let cfg = config_from(&args);
            let depth: u8 = arg(&args, "--depth").map_or(8, |s| s.parse().unwrap());
            let threads: usize = arg(&args, "--threads").map_or(2, |s| s.parse().unwrap());
            let cap: u64 = arg(&args, "--node-cap").map_or(4_000_000_000, |s| s.parse().unwrap());
            // round 3: by default the grid is the fitted one and the phase is
            // the client's clock skew, the same in every window
            let phases = match arg(&args, "--offsets") {
                Some(o) => search::phases(&cfg, &o.split(',').map(|x| x.parse().unwrap()).collect::<Vec<Ms>>()),
                None => arg(&args, "--skews")
                    .unwrap_or("-250,0,250")
                    .split(',')
                    .map(|x| vec![x.parse::<Ms>().unwrap(); cfg.policy.windows.len()])
                    .collect(),
            };
            let t0 = Instant::now();
            let o = search::search(&cfg, &phases, depth, threads, flag(&args, "--binding"), cap);
            let text = report(&cfg, &o, depth, &phases, t0.elapsed().as_secs_f64(), &args[1..].join(" "));
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &text).unwrap();
            }
            println!("{text}");
        }
        "q6" => {
            // round 3: the fitted server by default; --expiry sliding|exclusive
            // runs the same rules against a wrong grid (the cost of trusting the fit)
            let steps: i64 = arg(&args, "--steps").map_or(20, |s| s.parse().unwrap());
            let skews: Vec<Ms> =
                arg(&args, "--skews").unwrap_or("-250,0,250").split(',').map(|x| x.parse().unwrap()).collect();
            let expiry = match arg(&args, "--expiry") {
                Some("sliding") => Expiry::Sliding,
                Some("exclusive") => Expiry::Exclusive,
                Some("inclusive") => Expiry::Inclusive,
                Some("sliding-inclusive") => Expiry::SlidingInclusive,
                _ => Expiry::Floor,
            };
            let fallback = flag(&args, "--fallback");
            // a server with the fitted bucket sizes under any reading (round 4)
            let fitted_sizes = flag(&args, "--fitted-sizes");
            let only: Option<&str> = arg(&args, "--policy");
            let mut s = String::new();
            writeln!(
                s,
                "Q6 (round 3): completions per rule, min..max over skews {skews:?} ms x {steps} start offsets in the longest bucket. \
                 server {expiry:?} (fitted buckets: 5 s first window, 60 s later). arrival {} ms after start, answer {} ms, spacing {} ms.\n\
                 columns: first = answered within the longest period from the start; hour = within the first hour; \
                 2nd hour = within the second (sustained); 429s = most in 2 h over the runs; excess = most over the limit per window; \
                 100 = seconds to the 100th answer from a cold start (a refresh of 100 tabs). fallback (round 4, B and B2) {fallback}.\n",
                tight::ARRIVAL,
                tight::LATENCY,
                tight::SPACING
            )
            .unwrap();
            for p in policy::seen() {
                if only.is_some_and(|o| o != p.name) {
                    continue;
                }
                let offs = tight::offsets(&p, steps);
                writeln!(s, "{} {}", p.name, p.spec()).unwrap();
                writeln!(s, "  {:<18} {:>11} {:>11} {:>11} {:>8} {:>8} {:>13}", "rule", "first", "hour", "2nd hour", "429s", "excess", "100 (s)").unwrap();
                for st in tight::ALL {
                    let mut runs = Vec::new();
                    for &k in &skews {
                        for &o in &offs {
                            let sizes = fitted_sizes.then(|| (0..p.windows.len()).map(|i| p.fitted_bucket(i)).collect());
                            runs.push(tight::simulate_with(&p, st, k, 1_200_000_000 + o, expiry, sizes, fallback));
                        }
                    }
                    let mm = |f: &dyn Fn(&tight::Run) -> u32| {
                        let a = runs.iter().map(f).min().unwrap();
                        let b = runs.iter().map(f).max().unwrap();
                        if a == b { format!("{a}") } else { format!("{a}..{b}") }
                    };
                    let ex: Vec<u32> =
                        (0..p.windows.len()).map(|w| runs.iter().map(|r| r.max_excess[w]).max().unwrap()).collect();
                    let name = match st {
                        Strategy::Bucket(m) => format!("Bucket m={m}"),
                        Strategy::ReportOnly(m) => format!("B m={m}"),
                        Strategy::Arrival(m) => format!("B2 m={m}"),
                        _ => format!("{st:?}"),
                    };
                    let t: Vec<Ms> = runs.iter().filter_map(|r| r.t100).collect();
                    let t100 = if t.len() < runs.len() {
                        "-".to_string()
                    } else {
                        let a = t.iter().min().unwrap();
                        let b = t.iter().max().unwrap();
                        if a == b { format!("{:.1}", *a as f64 / 1000.0) } else { format!("{:.1}..{:.1}", *a as f64 / 1000.0, *b as f64 / 1000.0) }
                    };
                    writeln!(
                        s,
                        "  {:<18} {:>11} {:>11} {:>11} {:>8} {:>8} {:>13}",
                        name,
                        mm(&|r| r.done_first_window),
                        mm(&|r| r.done_hour),
                        mm(&|r| r.done_second_hour),
                        mm(&|r| r.over),
                        format!("{ex:?}"),
                        t100
                    )
                    .unwrap();
                }
                writeln!(s).unwrap();
            }
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &s).unwrap();
            }
            println!("{s}");
        }
        "surprise" => {
            // Round 3: the design's loop with bucket arithmetic against a
            // wrong grid; when the detectors first trip, and what it cost.
            let steps: i64 = arg(&args, "--steps").map_or(20, |s| s.parse().unwrap());
            let skews: Vec<Ms> =
                arg(&args, "--skews").unwrap_or("-250,0,250").split(',').map(|x| x.parse().unwrap()).collect();
            let rule = match arg(&args, "--rule").unwrap_or("bucket:250") {
                "port" => Strategy::Port,
                "by-start" => Strategy::KnownByStart,
                x if x.starts_with("report-only:") => Strategy::ReportOnly(x[12..].parse().unwrap()),
                x if x.starts_with("arrival:") => Strategy::Arrival(x[8..].parse().unwrap()),
                x => Strategy::Bucket(x.strip_prefix("bucket:").unwrap().parse().unwrap()),
            };
            let mut s = String::new();
            writeln!(s, "command: {}", args[1..].join(" ")).unwrap();
            writeln!(s, "rule {rule:?}; min..max over skews {skews:?} ms x {steps} start offsets; 2 h each.\n\
                columns: first (a)/(c) = the own send whose report first tripped (a) or (c), and which (- = none in 2 h); \
                429s until = sends answered 429 up to and including it; first (b) = the send whose report first tripped (b); \
                429s before (b); 429s in 2 h.\n").unwrap();
            for p in policy::seen() {
                let offs = tight::offsets(&p, steps);
                let nw = p.windows.len();
                let servers: Vec<(String, Expiry, Ms, Option<Vec<Ms>>)> = vec![
                    ("the fitted grid (control)".into(), Expiry::Floor, 0, None),
                    ("sliding".into(), Expiry::Sliding, 0, None),
                    ("rounding up (S3)".into(), Expiry::Exclusive, 0, None),
                    ("grid shifted 2.5 s".into(), Expiry::Floor, 2500, None),
                    ("10 s first bucket".into(), Expiry::Floor, 0, Some((0..nw).map(|i| if i == 0 { 10_000 } else { p.fitted_bucket(i) }).collect())),
                ];
                writeln!(s, "{} {}", p.name, p.spec()).unwrap();
                writeln!(s, "  {:<26} {:>16} {:>12} {:>12} {:>14} {:>10}", "server", "first (a)/(c)", "429s until", "first (b)", "429s before b", "429s 2 h").unwrap();
                for (name, e, shift, b) in servers {
                    let mut runs = Vec::new();
                    for &k in &skews {
                        for &o in &offs {
                            runs.push(tight::simulate_with(&p, rule, k + shift, 1_200_000_000 + o, e, b.clone(), false));
                        }
                    }
                    let fa: Vec<u32> = runs.iter().filter_map(|r| r.first_ac.map(|x| x.0)).collect();
                    let kinds: std::collections::BTreeSet<char> = runs.iter().filter_map(|r| r.first_ac.map(|x| x.1)).collect();
                    let none_ac = runs.iter().filter(|r| r.first_ac.is_none()).count();
                    let fb: Vec<u32> = runs.iter().filter_map(|r| r.first_b).collect();
                    let rng = |v: &[u32]| if v.is_empty() { "-".to_string() } else { format!("{}..{}", v.iter().min().unwrap(), v.iter().max().unwrap()) };
                    writeln!(
                        s,
                        "  {:<26} {:>16} {:>12} {:>12} {:>14} {:>10}",
                        name,
                        format!("{} {}{}", rng(&fa), kinds.iter().collect::<String>(), if none_ac > 0 { format!(" ({none_ac} none)") } else { String::new() }),
                        rng(&runs.iter().map(|r| r.over_until_ac).collect::<Vec<_>>()),
                        rng(&fb),
                        rng(&runs.iter().map(|r| r.over_before_b).collect::<Vec<_>>()),
                        rng(&runs.iter().map(|r| r.over).collect::<Vec<_>>()),
                    )
                    .unwrap();
                }
                writeln!(s).unwrap();
            }
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &s).unwrap();
            }
            println!("{s}");
        }
        "random" => {
            // Random cases as the property tests draw them, with a tally of
            // what the cases reached, so a pass is not an empty experiment.
            let n: u64 = arg(&args, "--cases").map_or(100_000, |s| s.parse().unwrap());
            let mut seed: u64 = arg(&args, "--seed").map_or(0x9e3779b97f4a7c15, |s| s.parse().unwrap());
            let mut rnd = move || {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed
            };
            let mut s = String::new();
            writeln!(s, "command: {}", args[1..].join(" ")).unwrap();
            for p in policy::seen() {
                let mut tally = std::collections::BTreeMap::<&str, u64>::new();
                let mut shortest: Option<(usize, String)> = None;
                for _ in 0..n {
                    let mut a: Vec<String> = args.clone();
                    a.push("--policy".into());
                    a.push(p.name.into());
                    let routes = 1 + (rnd() % 2) as u8;
                    a.push("--routes".into());
                    a.push(routes.to_string());
                    let mut cfg = config_from(&a);
                    cfg.max_foreign = arg(&args, "--foreign").map_or(40, |x| x.parse().unwrap());
                    cfg.tick_k = 4;
                    cfg.max_sends = 200;
                    if !flag(&args, "--keep-replies") {
                        cfg.replies = vec![Reply::Report, Reply::NoReport2xx, Reply::NoReport5xx];
                    }
                    for r in 0..routes as usize {
                        cfg.flagged[r] = rnd() % 2 == 0;
                    }
                    // round 3: --skew-range r draws one clock skew in [-r, r] for every window
                    let phase: Vec<Ms> = match arg(&args, "--skew-range") {
                        Some(r) => {
                            let r: u64 = r.parse().unwrap();
                            vec![(rnd() % (2 * r + 1)) as Ms - r as Ms; p.windows.len()]
                        }
                        None => (0..p.windows.len()).map(|i| (rnd() % p.bucket(i) as u64) as Ms).collect(),
                    };
                    let len = 1 + (rnd() % 400) as usize;
                    let mut w = lanes_model::world::World::new(&cfg, phase.clone());
                    let mut evs = Vec::new();
                    let mut seen = std::collections::BTreeSet::<&str>::new();
                    for _ in 0..len {
                        let en = w.enabled(&cfg);
                        if en.is_empty() {
                            break;
                        }
                        let ev = lanes_model::world::pick(&en, rnd());
                        if let lanes_model::world::Ev::Start { route, .. } = ev {
                            let (i, _) = w.when_input(&cfg, route);
                            let t = match lanes_model::when::when_may_start(&i) {
                                lanes_model::when::Verdict::At(t) => t,
                                _ => unreachable!(),
                            };
                            if t > i.now {
                                if i.count == Some(t) { seen.insert("start held by the count (padding)"); }
                                if i.unreached == Some(t) { seen.insert("start held by the unreached wait"); }
                                if i.spacing == Some(t) { seen.insert("start held by the spacing"); }
                                if i.closure == Some(t) { seen.insert("start held by a closure (a trial)"); }
                            }
                            if w.client.route_lane.iter().all(|k| *k == lanes_model::world::LaneKey::Pol) && routes == 2 {
                                seen.insert("two routes on one lane");
                            }
                        }
                        let f = w.apply(&cfg, ev);
                        evs.push(ev);
                        if let lanes_model::world::Ev::Answer { send, .. } = ev
                            && w.sends[send as usize].answer.as_ref().is_some_and(|a| a.status == 429)
                        {
                            seen.insert("a 429 answered");
                        }
                        for x in &f {
                            seen.insert(match x.class {
                                lanes_model::world::Class::IntoRestriction => "IntoRestriction",
                                lanes_model::world::Class::OverBeforeSurprise => "OverBeforeSurprise",
                                lanes_model::world::Class::Over => "Over",
                                lanes_model::world::Class::Unshared => "Unshared (admitted)",
                                lanes_model::world::Class::UnseenForeign => "UnseenForeign (admitted)",
                                lanes_model::world::Class::EarlierLifetime => "EarlierLifetime",
                            });
                        }
                        if f.iter().any(|x| x.class == lanes_model::world::Class::Over) {
                            if shortest.as_ref().is_none_or(|(l, _)| evs.len() < *l) {
                                shortest = Some((evs.len(), format!("--phase {} --routes {routes} --flag-list {:?} --events {}", phase.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","), cfg.flagged, lanes_model::world::compact(&evs))));
                            }
                            break;
                        }
                    }
                    if w.client.lanes.iter().any(|l| l.report.as_ref().is_some_and(|r| r.hits.iter().zip(&p.windows).any(|(h, win)| *h >= win.max))) {
                        seen.insert("a report at or over a limit held");
                    }
                    for k in seen {
                        *tally.entry(k).or_default() += 1;
                    }
                }
                writeln!(s, "\n{} {} — {n} cases; cases that reached each:", p.name, p.spec()).unwrap();
                for (k, v) in &tally {
                    writeln!(s, "  {v:>8}  {k}").unwrap();
                }
                if let Some((l, x)) = shortest {
                    writeln!(s, "  shortest Over: {l} events: {x}").unwrap();
                }
            }
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &s).unwrap();
            }
            println!("{s}");
        }
        "q6-one" => {
            let p = policy::by_name(arg(&args, "--policy").unwrap()).unwrap();
            let skew: Ms = arg(&args, "--skew").map_or(0, |x| x.parse().unwrap());
            let off: Ms = arg(&args, "--offset").map_or(0, |x| x.parse().unwrap());
            let st = match arg(&args, "--rule").unwrap_or("port") {
                "port" => Strategy::Port,
                "by-start" => Strategy::KnownByStart,
                "greedy" => Strategy::GreedyKnown,
                x if x.starts_with("report-only:") => Strategy::ReportOnly(x[12..].parse().unwrap()),
                x if x.starts_with("arrival:") => Strategy::Arrival(x[8..].parse().unwrap()),
                x => Strategy::Bucket(x.strip_prefix("bucket:").unwrap().parse().unwrap()),
            };
            let expiry = match arg(&args, "--expiry") {
                Some("sliding") => Expiry::Sliding,
                Some("exclusive") => Expiry::Exclusive,
                _ => Expiry::Floor,
            };
            let r = tight::simulate(&p, st, skew, 1_200_000_000 + off, expiry);
            println!("{r:?}");
        }
        "replay" => {
            let cfg = config_from(&args);
            let phase: Vec<Ms> = arg(&args, "--phase").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
            let evs = lanes_model::world::parse_events(arg(&args, "--events").unwrap());
            let (text, _) = replay(&cfg, &phase, &evs);
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &text).unwrap();
            }
            println!("{text}");
        }
        _ => {
            eprintln!("usage: lanes search|q6|replay [options] (see README.md)");
        }
    }
}
