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
            let threads: usize = arg(&args, "--threads").map_or(16, |s| s.parse().unwrap());
            let cap: u64 = arg(&args, "--node-cap").map_or(4_000_000_000, |s| s.parse().unwrap());
            let offsets: Vec<Ms> = arg(&args, "--offsets")
                .map_or(vec![0, 137], |s| s.split(',').map(|x| x.parse().unwrap()).collect());
            let phases = search::phases(&cfg, &offsets);
            let t0 = Instant::now();
            let o = search::search(&cfg, &phases, depth, threads, flag(&args, "--binding"), cap);
            let text = report(&cfg, &o, depth, &phases, t0.elapsed().as_secs_f64(), &args[1..].join(" "));
            if let Some(out) = arg(&args, "--out") {
                std::fs::write(out, &text).unwrap();
            }
            println!("{text}");
        }
        "q6" => {
            let steps: i64 = arg(&args, "--steps").map_or(20, |s| s.parse().unwrap());
            let mut s = String::new();
            writeln!(
                s,
                "Q6: completions per strategy, min..max over a {steps}-per-bucket phase grid per window. \
                 arrival {} ms after start, answer {} ms, spacing {} ms, expiry exclusive (N31).\n\
                 columns: first = answered within the longest period from t=0; hour = within [0, 3600 s); \
                 2nd hour = within (3600, 7200 s] (sustained); over = 429s (own hits over the limit) in 2 h, max over phases.\n",
                tight::ARRIVAL,
                tight::LATENCY,
                tight::SPACING
            )
            .unwrap();
            for p in policy::seen() {
                let grid = tight::phase_grid(&p, steps);
                writeln!(s, "{} {} ({} phases)", p.name, p.spec(), grid.len()).unwrap();
                writeln!(s, "  {:<18} {:>11} {:>11} {:>11} {:>6}", "strategy", "first", "hour", "2nd hour", "over").unwrap();
                for st in tight::ALL {
                    let runs: Vec<_> = grid.iter().map(|ph| tight::simulate(&p, st, ph, Expiry::Exclusive)).collect();
                    let mm = |f: &dyn Fn(&tight::Run) -> u32| {
                        let a = runs.iter().map(f).min().unwrap();
                        let b = runs.iter().map(f).max().unwrap();
                        if a == b { format!("{a}") } else { format!("{a}..{b}") }
                    };
                    writeln!(
                        s,
                        "  {:<18} {:>11} {:>11} {:>11} {:>6}",
                        format!("{st:?}"),
                        mm(&|r| r.done_first_window),
                        mm(&|r| r.done_hour),
                        mm(&|r| r.done_second_hour),
                        runs.iter().map(|r| r.over).max().unwrap()
                    )
                    .unwrap();
                    if st == Strategy::Greedy || st == Strategy::GreedyServerOnly {
                        // the matching bound: the same schedule under the inclusive reading is not safe
                        let inc = grid.iter().map(|ph| tight::simulate(&p, st, ph, Expiry::Inclusive).over).max().unwrap();
                        writeln!(s, "  {:<18} (under the inclusive expiry reading this schedule meets {inc} 429s)", "").unwrap();
                    }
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
                    let phase: Vec<Ms> = (0..p.windows.len()).map(|i| (rnd() % p.bucket(i) as u64) as Ms).collect();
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
            let phase: Vec<Ms> = arg(&args, "--phase").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
            let r = tight::simulate(&p, Strategy::BurstThenStall, &phase, Expiry::Exclusive);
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
