//! A scripted run drawn as text, one column a slice of time: each
//! endpoint's sends and answers, and under them each window as the
//! server counts it, so the gap between the server freeing a window and
//! the limiter's next send is read at a glance. Goldens under
//! `tests/goldens/timeline/` (C122): each test names the instants a
//! reader must find, so a blind regeneration fails, and
//! `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-pacing --test main timeline`
//! rewrites the pictures.

use std::collections::BTreeMap;

use acquisition_pacing::endpoint_key;

use crate::model::world::rule;
use crate::model::{CounterId, Head, Method, Ms, Request, Route, Rule, Scope, Window, World};
use crate::sim::{Fate, Faults, Job, Scenario, Sim, windows};

/// The golden files' line diff, the standard library alone, as the
/// protocol's wire test takes it: no harness of another crate is linked.
#[path = "../../acquisition-client/tests/harness/diff.rs"]
mod diff;

const LEGEND: &str = "\
out: H HEAD sent  G GET sent  = unanswered  . job waiting  ~ the limiter says wait
in:  + headers came  ! 429  ? 503 with no header  x no answer, cut at its deadline
a window: the server's own count as each column starts, _ none, # full
";

/// The server's windows sampled as a run goes: one row a window, one
/// character a column.
pub struct Scoped {
    col: Ms,
    next: Ms,
    /// The endpoints whose counters are drawn.
    probes: Vec<(String, Option<String>)>,
    rows: BTreeMap<String, Vec<char>>,
}

/// Each column that starts by `until`: every probed window's count then,
/// asked of a copy of the server by a HEAD that counts nothing (N24).
pub fn sample(sim: &mut Sim, until: Ms) {
    let Some(mut scope) = sim.scope.take() else {
        return;
    };
    while scope.next <= until {
        for (route, account) in &scope.probes {
            let answer = sim.server.clone().request(Request {
                method: Method::Head,
                route,
                account: account.as_deref(),
                at: scope.next,
            });
            let policy = answer.header("X-Rate-Limit-Policy").unwrap_or("?");
            let key = account.as_deref().unwrap_or("ip");
            for (rule, hits, max, period) in windows(&answer) {
                let label = format!("{policy} {rule} {key} {max}/{period}s");
                let row = scope.rows.entry(label).or_default();
                row.resize((scope.next / scope.col) as usize, ' ');
                row.push(match hits {
                    0 => '_',
                    hits if hits >= max => '#',
                    hits => char::from_digit(hits, 36).unwrap_or('*'),
                });
            }
        }
        scope.next += scope.col;
    }
    sim.scope = Some(scope);
}

const LABEL: usize = 24;

fn line(label: &str, cells: &[char]) -> String {
    let cells: String = cells.iter().collect();
    format!("{label:LABEL$}{cells}").trim_end().to_string() + "\n"
}

/// The run as text, to `to` ms.
fn render(sim: &Sim, to: Ms) -> String {
    let scope = sim.scope.as_ref().expect("a scripted run has its scope");
    let col = scope.col;
    let cols = (to / col) as usize + 1;
    let column = |t: Ms| ((t.max(0) / col) as usize).min(cols - 1);
    let (mut axis, mut ruler) = (vec![' '; cols + 8], vec![' '; cols]);
    for c in 0..cols {
        let t = c as Ms * col;
        if t % (20 * col) == 0 {
            for (i, ch) in format!("{}s", t / 1000).chars().enumerate() {
                axis[c + i] = ch;
            }
            ruler[c] = '|';
        } else if t % (4 * col) == 0 {
            ruler[c] = '\'';
        }
    }
    let mut out = line("", &axis) + &line("", &ruler);
    let mut endpoints: Vec<&str> = sim.sends.iter().map(|s| s.endpoint.as_str()).collect();
    endpoints.sort();
    endpoints.dedup();
    for endpoint in endpoints {
        let (mut sent, mut came) = (vec![' '; cols], vec![' '; cols]);
        let sends = || sim.sends.iter().filter(|s| s.endpoint == endpoint);
        for (j, job) in sim.sc.jobs.iter().enumerate() {
            if endpoint_key(&job.route, job.account.as_deref()) == endpoint {
                let get = sends().find(|s| s.job == j && !s.head);
                let start = get.map_or(to, |s| s.start);
                sent[column(job.at)..column(start)].fill('.');
            }
        }
        for (waiter, from, until) in &sim.waits {
            if waiter == endpoint {
                sent[column(*from)..column(*until)].fill('~');
            }
        }
        // Spans, then starts, then answers: no mark hides another.
        for s in sends() {
            sent[column(s.start)..=column(s.ended.unwrap_or(to))].fill('=');
        }
        for s in sends() {
            sent[column(s.start)] = if s.head { 'H' } else { 'G' };
            let (t, mark) = match s.heard {
                Some((t, 429, _)) => (t, '!'),
                Some((t, _, false)) => (t, '?'),
                Some((t, _, true)) => (t, '+'),
                None => (s.ended.unwrap_or(to), 'x'),
            };
            came[column(t)] = mark;
        }
        out += &line(&format!("{endpoint} out"), &sent);
        out += &line("    in", &came);
    }
    for (label, row) in &scope.rows {
        out += &line(label, &row[..row.len().min(cols)]);
    }
    out + LEGEND
}

/// The golden `<stem>/<name>.txt` under `tests/goldens/` (`file` is this
/// file's `file!()`), as the crates' goldens are (C122): compared, or
/// written under `ACQ_UPDATE_FIXTURES=1`.
fn golden(file: &str, name: &str, about: &str, picture: &str) {
    let stem = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .expect("a test file's name");
    let shown = format!("crates/acquisition-pacing/tests/goldens/{stem}/{name}.txt");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(stem)
        .join(format!("{name}.txt"));
    let actual = format!(
        "# golden {stem}/{name}: {about} Regenerate under ACQ_UPDATE_FIXTURES=1 and read the diff.\n{picture}"
    );
    if std::env::var_os("ACQ_UPDATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
        std::fs::write(&path, actual).expect("writing the golden");
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{shown}: {e}"));
    diff::same_text(
        &expected,
        &actual,
        &shown,
        "ACQ_UPDATE_FIXTURES=1 cargo nextest run -p acquisition-pacing --test main timeline",
    );
}

/// A world of one policy `p0`, an `Account` rule of `windows`, over
/// `routes`; account `a`'s jobs, each a route and when it is submitted.
/// Every exchange is 300 ms there, 300 ms back and a 100 ms body.
fn scripted(windows: &[Window], routes: &[&str], jobs: &[(&str, Ms)]) -> Scenario {
    let rule = Rule {
        name: "Account".into(),
        scope: Scope::Account,
        windows: windows.to_vec(),
    };
    let route = |name: &&str| {
        let route = Route {
            policy: Some("p0".into()),
            head: Head::Free(204),
        };
        (name.to_string(), route)
    };
    let job = |(route, at): &(&str, Ms)| Job {
        at: *at,
        route: route.to_string(),
        account: Some("a".into()),
        post: false,
    };
    Scenario {
        world: World {
            policies: [("p0".to_string(), vec![rule])].into(),
            routes: routes.iter().map(route).collect(),
            address: "192.0.2.1".into(),
            client: "acquisition".into(),
            utc_at_zero: 0,
            memory_ms: 3_600_000,
        },
        residue: Vec::new(),
        excused: Vec::new(),
        policyless: Vec::new(),
        jobs: jobs.iter().map(job).collect(),
        up: (300, 300),
        down: (300, 300),
        body: (100, 100),
        faults: Faults::default(),
    }
}

/// The scripted run, every checker holding, with its scope at `col` ms a
/// column over each job's endpoint.
fn run(sc: Scenario, col: Ms) -> Sim {
    let mut probes: Vec<(String, Option<String>)> = Vec::new();
    for job in &sc.jobs {
        let free = matches!(sc.world.routes[&job.route].head, Head::Free(_));
        if free && !probes.iter().any(|(route, _)| *route == job.route) {
            probes.push((job.route.clone(), job.account.clone()));
        }
    }
    let mut sim = Sim::new(sc, 0, false);
    sim.scope = Some(Scoped {
        col,
        next: 0,
        probes,
        rows: BTreeMap::new(),
    });
    if let Err(failure) = sim.run() {
        panic!("{} (at {} ms)", failure.what, failure.at);
    }
    sim
}

/// When each send started, a HEAD marked.
fn starts(sim: &Sim) -> Vec<(char, Ms)> {
    let mark = |head| if head { 'H' } else { 'G' };
    sim.sends.iter().map(|s| (mark(s.head), s.start)).collect()
}

/// When each send's headers came.
fn heard(sim: &Sim, s: usize) -> Ms {
    sim.sends[s].heard.expect("its headers came").0
}

#[test]
fn steady_pacing_against_two_windows() {
    // 3 per 4 s and 5 per 15 s, both sliding; eight jobs at once.
    let shape = [Window::new(3, 4, 60, 1), Window::new(5, 15, 60, 1)];
    let sim = run(scripted(&shape, &["stash"], &[("stash", 0); 8]), 250);
    let at = starts(&sim);
    // The HEAD counts nothing (N24), and each send waits for the one
    // before to end (C222, a send's start): 700 ms an exchange.
    assert_eq!(at[..4], [('H', 0), ('G', 700), ('G', 1400), ('G', 2100)]);
    // The third GET's report fills the short window: the fourth starts
    // one period and 100 ms after that report came (C219).
    assert_eq!(at[4], ('G', heard(&sim, 3) + 4_000 + 100));
    // The fifth GET's report fills the long window: 15 s and 100 ms.
    assert_eq!(at[6], ('G', heard(&sim, 5) + 15_000 + 100));
    golden(
        file!(),
        "steady_pacing_against_two_windows",
        "eight jobs against 3 per 4 s and 5 per 15 s; a full window is waited out from its report, and the server frees it sooner.",
        &render(&sim, 36_000),
    );
}

#[test]
fn two_routes_share_a_window_another_session_left_hits_on() {
    // 4 per 10 s in 5 s buckets (N12), two routes under it (N6), and
    // two hits an earlier session left (N24).
    let shape = [Window::new(4, 10, 60, 5_000)];
    let jobs = [
        ("list", 0),
        ("tab", 0),
        ("list", 0),
        ("tab", 0),
        ("list", 0),
    ];
    let mut sc = scripted(&shape, &["list", "tab"], &jobs);
    let counter = CounterId {
        policy: "p0".into(),
        rule: "Account".into(),
        key: "a".into(),
    };
    sc.residue = vec![(-3_000, counter.clone()), (-2_000, counter)];
    let sim = run(sc, 250);
    let at = starts(&sim);
    // Two HEADs the spacing apart, on two lanes until each report names
    // the policy; then one lane, a send at a time.
    assert_eq!(at[..2], [('H', 0), ('H', 200)]);
    // Two GETs fill what the residue left, and the third waits one period
    // and 100 ms from the second's report.
    assert_eq!(at[4], ('G', heard(&sim, 3) + 10_000 + 100));
    golden(
        file!(),
        "two_routes_share_a_window_another_session_left_hits_on",
        "two routes under one policy of 4 per 10 s, in 5 s buckets, with two hits an earlier session left; the routes share one lane once each has heard its policy.",
        &render(&sim, 26_000),
    );
}

#[test]
fn a_bare_503_and_a_lost_answer_stay_counted() {
    let shape = [Window::new(3, 6, 60, 1)];
    let mut sc = scripted(&shape, &["stash"], &[("stash", 0); 7]);
    // Send 0 is the HEAD. The second GET is answered by a bare 503 the
    // server counted (N35); the fourth's answer never comes.
    sc.faults.fates = vec![
        (2, Fate::Bare { counted: true }),
        (4, Fate::Lost { counted: true }),
    ];
    let sim = run(sc, 500);
    let at = starts(&sim);
    let ended = |s: usize| sim.sends[s].ended.expect("it ended");
    // 1 reported, the 503 and the third GET: full. The 503 brought no
    // report, so the count is dated at its end where that is the later.
    assert_eq!(at[4], ('G', heard(&sim, 3).max(ended(2)) + 6_000 + 100));
    // The lost send holds its lane to its cut, 60 s from its start, and
    // stays counted from there: the last waits a period and 100 ms more.
    assert_eq!(ended(4), at[4].1 + 60_000);
    assert_eq!(at[5], ('G', ended(4) + 6_000 + 100));
    // That GET's report replaces the count, the lost send in it or aged
    // out of it: 1 of 3, so the next two start as the lane frees.
    assert_eq!(at[6..], [('G', ended(5)), ('G', ended(6))]);
    golden(
        file!(),
        "a_bare_503_and_a_lost_answer_stay_counted",
        "3 per 6 s; a GET answered by a bare 503 and a GET never answered are each counted from their end.",
        &render(&sim, 78_000),
    );
}

#[test]
fn a_lane_no_report_has_reached_holds_a_minute() {
    // A route the table sends no HEAD first (C223; the token endpoint is
    // one, N33): its first GET goes with nothing known, and here a bare
    // 503 answers it.
    let shape = [Window::new(5, 10, 60, 1)];
    let mut sc = scripted(&shape, &["leagues"], &[("leagues", 0); 2]);
    sc.excused = vec!["leagues".into()];
    sc.faults.fates = vec![(0, Fate::Bare { counted: true })];
    let sim = run(sc, 1_000);
    let at = starts(&sim);
    let ended = sim.sends[0].ended.expect("it ended");
    // C219: 60 s from the end of the send that brought no report.
    assert_eq!(at, [('G', 0), ('G', ended + 60_000)]);
    golden(
        file!(),
        "a_lane_no_report_has_reached_holds_a_minute",
        "a route sent no HEAD whose first GET a bare 503 answers; no report has reached its lane, which holds a minute from that send's end.",
        &render(&sim, 64_000),
    );
}

#[test]
fn a_loosened_limit_and_a_second_policy_start_with_no_wait() {
    // `list` under p0, 2 per 10 s, which the server loosens to 4 per 10 s
    // at 1.5 s (N9); `tab` under a policy of its own, p1 (N6, N7), its
    // job submitted at 5 s.
    let per_10_s = |hits| [Window::new(hits, 10, 60, 1)];
    let account = |hits| vec![rule("Account", Scope::Account, &per_10_s(hits))];
    let mut jobs = vec![("list", 0); 5];
    jobs.push(("tab", 5_000));
    let mut sc = scripted(&per_10_s(2), &["list", "tab"], &jobs);
    sc.world.policies.insert("p1".into(), account(5));
    sc.world.routes.get_mut("tab").expect("its route").policy = Some("p1".into());
    sc.faults.reshape = Some((1_500, "p0".into(), account(4)));
    let sim = run(sc, 250);
    let at = starts(&sim);
    let ended = |s: usize| sim.sends[s].ended.expect("it ended");
    // The second GET's report is the first of the new limits, 2 of 4. The
    // third starts as that GET ends: 2 of the old 2 would have held it a
    // period and 100 ms from the report.
    assert_eq!((ended(2), at[3]), (2_100, ('G', 2_100)));
    // `tab`'s job comes at 5 s, on a policy of its own. Its HEAD starts as
    // it comes and its GET as the HEAD ends: neither waits on p0.
    assert_eq!(at[5..7], [('H', 5_000), ('G', 5_700)]);
    // And p0 was full then: the fourth GET's report filled the new window
    // at 3.4 s, and the fifth waits a period and 100 ms from it (C219).
    assert_eq!((heard(&sim, 4), at[7]), (3_400, ('G', 13_500)));
    golden(
        file!(),
        "a_loosened_limit_and_a_second_policy_start_with_no_wait",
        "2 per 10 s loosened to 4 per 10 s, and a second policy beside it; the start after the loosened report does not wait, nor does a send on the second policy while the first is full.",
        &render(&sim, 15_000),
    );
}
