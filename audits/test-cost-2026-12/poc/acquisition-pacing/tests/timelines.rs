//! Oscilloscope expect tests: a scripted run drawn as a timeline, its
//! picture held inline. `UPDATE_EXPECT=1 cargo test -p acquisition-pacing`
//! rewrites the pictures; the diff is the review.

use expect_test::expect;

use crate::sim::model::{Counter, PolicyDef, RuleDef, Scope, Win};
use crate::sim::scope::render;
use crate::sim::{Fate, Faults, Job, Scenario, Sim};

fn win(max: u32, period_s: i64, bucket_s: i64) -> Win {
    Win {
        max,
        period_s,
        restrict_s: 60,
        bucket_s,
    }
}

fn scenario(wins: Vec<Win>, routes: &[&str], jobs: &[(&str, i64)]) -> Scenario {
    Scenario {
        policies: vec![PolicyDef {
            name: "p0".into(),
            rules: vec![RuleDef {
                scope: Scope::Account,
                wins,
            }],
        }],
        routes: routes
            .iter()
            .map(|r| (r.to_string(), "p0".to_string()))
            .collect(),
        excused: vec![],
        residue: vec![],
        jobs: jobs
            .iter()
            .map(|(r, at)| Job {
                at: *at,
                route: r.to_string(),
                account: Some("a".into()),
            })
            .collect(),
        latency: (300, 300),
        body: (100, 100),
        faults: Faults::default(),
        grid: 0,
    }
}

fn run(sc: Scenario, to: i64, col: i64) -> String {
    let mut sim = Sim::new(sc, 1, false);
    sim.run().expect("the run holds every invariant");
    render(&sim, to, col)
}

#[test]
fn steady_pacing_against_two_windows() {
    let sc = scenario(
        vec![win(3, 4, 1), win(5, 15, 5)],
        &["stash"],
        &[("stash", 0); 8],
    );
    expect![[r#"
                        0s                  5s                  10s                 15s                 20s                 25s                 30s                 35s
                        |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '
        stash@a out     H=G==G==G===~~~~~~~~~~~~~~~G==G==~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~G==G==G===
                in        +  +  + +                  +  +                                                              +  + +
        p0@a 3/4s       ____11222###########1111____1112222222222222__________________________________________________11222#########2222
        p0@a 5/15s      ____112223333333333333333333444#############################22222222222222222222______________1122233333333333333333333333333333333333333333
        legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
                in:  + headers came (2xx)  ! 429  ? 503, no rate headers  x lost, cut at its deadline
                window rows: the server's count at each column's end, # = full
    "#]].assert_eq(&run(sc, 36_000, 250));
}

#[test]
fn two_routes_share_a_window_that_fills_and_reopens() {
    let mut sc = scenario(
        vec![win(4, 10, 5)],
        &["list", "tab"],
        &[
            ("list", 0),
            ("tab", 0),
            ("list", 0),
            ("tab", 0),
            ("list", 0),
            ("tab", 0),
        ],
    );
    // N24: two hits an earlier session left, which the HEAD reports
    let c = Counter {
        policy: "p0".into(),
        scope: Scope::Account,
        who: "a".into(),
    };
    sc.residue = vec![(c.clone(), -3_000), (c, -2_000)];
    expect![[r#"
                        0s                  5s                  10s                 15s                 20s                 25s                 30s
                        |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |
        list@a out      H=G===..~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~...G===.G===
                in        +  +                                               +     +
        tab@a out       H===.G===~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~G===..G==
                in         +    +                                         +     +
        p0@a 4/10s      222233##############22222222222222222222_________111222333######################
        legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
                in:  + headers came (2xx)  ! 429  ? 503, no rate headers  x lost, cut at its deadline
                window rows: the server's count at each column's end, # = full
    "#]].assert_eq(&run(sc, 30_000, 250));
}

#[test]
fn a_headerless_503_and_a_lost_answer_stay_counted() {
    let mut sc = scenario(vec![win(3, 6, 1)], &["stash"], &[("stash", 0); 5]);
    // send 0 is the HEAD; the second GET's answer is a bare 503 the
    // server counted (N35), the fourth's is lost after the server counted it
    sc.faults.forced = vec![
        (2, Fate::Headerless { counted: true }),
        (4, Fate::LostAfter),
    ];
    expect![[r#"
                        0s                  5s                  10s                 15s                 20s                 25s                 30s                 35s                 40s
                        |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '   '   '   |   '   '
        stash@a out     H=G==G==G===~~~~~~~~~~~~~~~~~~~~~~~G================================================================================~~~~~~~~~~~~~~~~~~~~~~~G===
                in        +  +  ? +                                                                                                        x                          +
        p0@a 3/6s       ____11222###################1111____111111111111111111111111________________________________________________________________________________111111111111111111111111
        legend: out: H HEAD sent  G GET sent  = unanswered  . job queued  ~ limiter says wait
                in:  + headers came (2xx)  ! 429  ? 503, no rate headers  x lost, cut at its deadline
                window rows: the server's count at each column's end, # = full
    "#]].assert_eq(&run(sc, 42_000, 250));
}
