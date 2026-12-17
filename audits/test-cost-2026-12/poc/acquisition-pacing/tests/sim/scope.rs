//! The oscilloscope: a run drawn as text, one column per slice of time.
//! For each endpoint, a row of its sends; under each server counter, one
//! row per window with the server's own count (the model's truth, not the
//! limiter's belief), `#` where the window is full.

use super::model::Ms;
use super::{Mark, Sim};

const LEGEND: &str = "\
legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
        in:  + headers came (2xx)  ! 429  ? 503, no rate headers  x lost, cut at its deadline
        window rows: the server's count at each column's end, # = full";

pub fn render(sim: &Sim, to: Ms, col: Ms) -> String {
    let cols = (to / col) as usize + 1;
    let label_w = 16;
    let mut out = String::new();
    // the axis: a label every 5 s (or every 10 columns)
    let tick = if col <= 500 { 5_000 } else { 10_000 };
    let mut axis = vec![' '; cols + 8];
    let mut ruler = vec![' '; cols];
    for c in 0..cols {
        let t = c as Ms * col;
        if t % tick == 0 {
            for (i, ch) in format!("{}s", t / 1000).chars().enumerate() {
                axis[c + i] = ch;
            }
            ruler[c] = '|';
        } else if t % 1000 == 0 {
            ruler[c] = '\'';
        }
    }
    out += &format!(
        "{:label_w$}{}\n",
        "",
        axis.iter().collect::<String>().trim_end()
    );
    out += &format!(
        "{:label_w$}{}\n",
        "",
        ruler.iter().collect::<String>().trim_end()
    );
    let column = |t: Ms| ((t / col) as usize).min(cols - 1);
    let mut endpoints: Vec<String> = sim.sends.iter().map(|s| s.endpoint.clone()).collect();
    endpoints.sort();
    endpoints.dedup();
    for ep in &endpoints {
        let mut row = vec![' '; cols];
        // waiting: from each job's submission to its GET's start
        for (j, job) in sim.sc.jobs.iter().enumerate() {
            if super::endpoint_key(&job.route, job.account.as_deref()) != *ep {
                continue;
            }
            let start = sim
                .sends
                .iter()
                .find(|s| s.job == Some(j))
                .map_or(to, |s| s.start);
            for cell in &mut row[column(job.at)..column(start)] {
                *cell = '.';
            }
        }
        for (t, mark) in &sim.marks {
            if let Mark::Wait { endpoint, until } = mark
                && endpoint == ep
            {
                for cell in &mut row[column(*t)..column(*until)] {
                    if *cell == '.' {
                        *cell = '~';
                    }
                }
            }
        }
        let sends: Vec<_> = sim.sends.iter().filter(|s| s.endpoint == *ep).collect();
        // spans first, then starts, then answers on top: no mark hides another
        for s in &sends {
            for cell in &mut row[column(s.start)..=column(s.ended.unwrap_or(to))] {
                *cell = '=';
            }
        }
        for s in &sends {
            row[column(s.start)] = if s.head { 'H' } else { 'G' };
        }
        let mut answers = vec![' '; cols];
        for s in &sends {
            let (t, mark) = match s.heard {
                Some((t, 429, _)) => (t, '!'),
                Some((t, _, false)) => (t, '?'),
                Some((t, _, true)) => (t, '+'),
                None => (s.ended.unwrap_or(to), 'x'),
            };
            answers[column(t)] = mark;
        }
        out += &format!(
            "{:label_w$}{}\n",
            format!("{ep} out"),
            row.iter().collect::<String>().trim_end()
        );
        out += &format!(
            "{:label_w$}{}\n",
            "        in",
            answers.iter().collect::<String>().trim_end()
        );
    }
    // the server's windows, each counter that saw a hit
    let mut counters: Vec<_> = sim.server.hits.keys().cloned().collect();
    counters.sort();
    for c in counters {
        let rule = sim.server.policies[&c.policy]
            .rules
            .iter()
            .find(|r| r.scope == c.scope)
            .expect("rule");
        for w in &rule.wins {
            let row: String = (0..cols)
                .map(|i| {
                    let n = sim.server.count(&c, w, (i as Ms + 1) * col - 1);
                    match n {
                        n if n >= w.max => '#',
                        0 => '_',
                        n => char::from_digit(n, 36).unwrap_or('*'),
                    }
                })
                .collect();
            let who = if c.who == "ip" {
                "ip".to_string()
            } else {
                format!("@{}", c.who)
            };
            let label = format!("{}{who} {}/{}s", c.policy, w.max, w.period_s);
            out += &format!("{label:label_w$}{}\n", row.trim_end_matches('_'));
        }
    }
    out += LEGEND;
    out += "\n";
    out
}
