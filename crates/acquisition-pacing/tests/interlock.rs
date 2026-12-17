//! The interlock's rules (#595), each shown at its own calls: the judge
//! alone, told what a caller would tell it, with no server. Whether what
//! it lets start is what GGG would take is the simulation's to try, by
//! two adversaries against the model (`sim/seeds.rs`).
//!
//! Time is whole milliseconds from one origin, the one instant read.

use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

use acquisition_pacing::interlock::{Interlock, Kind, No, Opening, Permit};
use acquisition_pacing::{Policy, Rule, Window, WindowState};

use Kind::{Counted, Probe};

/// "When a send ends".
const BUSY: Result<(), No> = Err(No::WhenASendEnds);

/// A report as the grammar reads it: a policy, and each rule's name, its
/// limits and its state.
fn report(policy: &str, rules: &[(&str, &str, &str)]) -> Policy {
    let mut headers = BTreeMap::new();
    let names: Vec<&str> = rules.iter().map(|(name, ..)| *name).collect();
    headers.insert("x-rate-limit-policy".to_string(), policy.to_string());
    headers.insert("x-rate-limit-rules".to_string(), names.join(","));
    for (name, limits, state) in rules {
        let key = name.to_ascii_lowercase();
        headers.insert(format!("x-rate-limit-{key}"), limits.to_string());
        headers.insert(format!("x-rate-limit-{key}-state"), state.to_string());
    }
    Policy::parse(|name| headers.get(name).cloned()).expect("a report the grammar reads")
}

/// `policy` with one `Account` rule.
fn account(policy: &str, limits: &str, state: &str) -> Policy {
    report(policy, &[("Account", limits, state)])
}

/// One judge, and the origin its instants are offsets from.
struct Run {
    lock: Interlock,
    origin: Instant,
}

impl Run {
    fn new(declared: &[(&str, Opening)]) -> Run {
        Run {
            lock: Interlock::new(declared),
            origin: Instant::now(),
        }
    }

    fn at(&self, ms: u64) -> Instant {
        self.origin + Duration::from_millis(ms)
    }

    fn check(&self, endpoint: &str, kind: Kind, ms: u64) -> Result<(), No> {
        self.lock.check(endpoint, kind, self.at(ms))
    }

    /// A refusal until `ms`.
    fn until(&self, ms: u64) -> Result<(), No> {
        Err(No::Until(self.at(ms)))
    }

    /// A start that is permitted.
    fn start(&mut self, endpoint: &str, kind: Kind, ms: u64) -> Permit {
        let at = self.at(ms);
        match self.lock.start(endpoint, kind, at) {
            Ok(permit) => permit,
            Err(_) => panic!("a {kind:?} on {endpoint} at {ms} ms is refused"),
        }
    }

    fn heard(&mut self, permit: &Permit, report: Option<&Policy>, ms: u64) {
        self.lock.heard(permit, report, self.at(ms));
    }

    fn ended(&mut self, permit: &Permit, ms: u64) {
        self.lock.ended(permit, self.at(ms));
    }

    /// A probe on `endpoint` from `ms`, heard with `report` 50 ms on and
    /// ended 100 ms on: the endpoint is learned.
    fn learn(&mut self, endpoint: &str, report: &Policy, ms: u64) {
        let probe = self.start(endpoint, Probe, ms);
        self.heard(&probe, Some(report), ms + 50);
        self.ended(&probe, ms + 100);
    }
}

#[test]
fn rule_1_no_start_within_200_ms_of_the_last() {
    let mut run = Run::new(&[]);
    run.start("list@a", Probe, 0);
    assert_eq!(run.check("tab@a", Probe, 199), run.until(200));
    assert_eq!(run.check("tab@a", Probe, 200), Ok(()));
    // A start refused is no start: the spacing counts from the last made.
    assert_eq!(
        run.lock.start("tab@a", Probe, run.at(100)),
        Err(No::Until(run.at(200)))
    );
    assert_eq!(run.check("tab@a", Probe, 200), Ok(()));
}

#[test]
fn rule_2_a_rule_named_account_counts_per_account_and_any_other_for_every_account() {
    let mut run = Run::new(&[]);
    // `Client` is one of GGG's scopes (N8) and neither of the two the
    // observed policies use.
    let rules = |account: &'static str, client: &'static str| {
        let account = ("Account", "3:4:60", account);
        report("p0", &[account, ("Client", "9:4:60", client)])
    };
    run.learn("list@a", &rules("0:4:0", "0:4:0"), 0);
    run.learn("list@b", &rules("0:4:0", "0:4:0"), 200);
    run.learn("tab@a", &account("p1", "3:4:60", "0:4:0"), 400);
    run.learn("tab@b", &account("p1", "3:4:60", "0:4:0"), 600);
    // Under `Account` alone, one account's open send holds no lane of
    // another's.
    let tab = run.start("tab@a", Counted, 1_000);
    assert_eq!(run.check("tab@b", Counted, 1_200), Ok(()));
    run.ended(&tab, 1_300);
    // The `Client` rule is one counter for both accounts: its lane, and
    // its window, which account a's report fills.
    let list = run.start("list@a", Counted, 2_000);
    assert_eq!(run.check("list@b", Counted, 2_200), BUSY);
    run.heard(&list, Some(&rules("1:4:0", "9:4:0")), 2_300);
    run.ended(&list, 2_400);
    assert_eq!(run.check("list@b", Counted, 2_400), run.until(6_400));
    assert_eq!(run.check("list@b", Counted, 6_400), Ok(()));
}

#[test]
fn rule_3_no_start_while_a_send_is_open_on_a_counter_of_its_endpoint() {
    let mut run = Run::new(&[]);
    let p0 = account("p0", "3:4:60", "0:4:0");
    run.learn("list@a", &p0, 0);
    run.learn("tab@a", &p0, 200);
    let list = run.start("list@a", Counted, 1_000);
    assert_eq!(run.check("tab@a", Counted, 1_200), BUSY);
    assert_eq!(run.check("tab@a", Probe, 1_200), BUSY);
    assert_eq!(run.check("list@a", Counted, 1_200), BUSY);
    // Its headers free nothing: a send is open until it ends.
    run.heard(&list, Some(&account("p0", "3:4:60", "1:4:0")), 1_300);
    assert_eq!(run.check("tab@a", Counted, 1_300), BUSY);
    run.ended(&list, 1_400);
    assert_eq!(run.check("tab@a", Counted, 1_400), Ok(()));
    // A probe holds its lane as a counted send does.
    let probe = run.start("tab@a", Probe, 1_400);
    assert_eq!(run.check("list@a", Counted, 1_600), BUSY);
    run.ended(&probe, 1_700);
    assert_eq!(run.check("list@a", Counted, 1_700), Ok(()));
}

#[test]
fn rule_3_a_blind_send_takes_the_lane_its_report_names() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    run.learn("stash@a", &account("p0", "3:4:60", "0:4:0"), 0);
    // A declared route's first send goes with nothing known of it, and
    // nothing says it shares the stash's counter: both may be open.
    let blind = run.start("leagues@a", Counted, 1_000);
    assert_eq!(run.check("stash@a", Counted, 1_200), Ok(()));
    // Its report names the counter, and it holds that lane until it ends.
    run.heard(&blind, Some(&account("p0", "3:4:60", "1:4:0")), 1_300);
    assert_eq!(run.check("stash@a", Counted, 1_300), BUSY);
    run.ended(&blind, 1_400);
    assert_eq!(run.check("stash@a", Counted, 1_400), Ok(()));
}

#[test]
fn rule_3_an_open_send_follows_its_route_to_new_counters_and_keeps_its_old() {
    let mut run = Run::new(&[]);
    let (p0, p1) = (
        account("p0", "3:4:60", "0:4:0"),
        account("p1", "3:4:60", "0:4:0"),
    );
    run.learn("list@a", &p0, 0);
    run.learn("old@a", &p0, 200);
    run.learn("tab@a", &p1, 400);
    let list = run.start("list@a", Counted, 1_000);
    assert_eq!(run.check("tab@a", Counted, 1_200), Ok(()));
    // The server had moved its route (N9): its report names p1.
    run.heard(&list, Some(&account("p1", "3:4:60", "1:4:0")), 1_300);
    assert_eq!(run.check("tab@a", Counted, 1_300), BUSY);
    assert_eq!(run.check("old@a", Counted, 1_300), BUSY);
    run.ended(&list, 1_400);
    assert_eq!(run.check("tab@a", Counted, 1_400), Ok(()));
    assert_eq!(run.check("old@a", Counted, 1_400), Ok(()));
    // The endpoint counts where its last report put it.
    let tab = run.start("tab@a", Counted, 1_400);
    assert_eq!(run.check("list@a", Counted, 1_600), BUSY);
    assert_eq!(run.check("old@a", Counted, 1_600), Ok(()));
    run.ended(&tab, 1_700);
}

#[test]
fn rule_4_a_full_window_refuses_every_start_a_period_and_100_ms_from_its_report() {
    let mut run = Run::new(&[]);
    // 3 per 4 s, and its probe's report shows 3: heard at 50 ms.
    run.learn("stash@a", &account("p0", "3:4:60", "3:4:0"), 0);
    assert_eq!(run.check("stash@a", Counted, 200), run.until(4_150));
    assert_eq!(run.check("stash@a", Probe, 200), run.until(4_150));
    assert_eq!(run.check("stash@a", Counted, 4_149), run.until(4_150));
    assert_eq!(run.check("stash@a", Counted, 4_150), Ok(()));
    // One under its maximum is not full.
    run.learn("list@a", &account("p1", "3:4:60", "2:4:0"), 200);
    assert_eq!(run.check("list@a", Counted, 400), Ok(()));
}

#[test]
fn rule_4_each_window_frees_by_its_own_period() {
    let mut run = Run::new(&[]);
    // 3 per 4 s and 5 per 20 s, both full by one report.
    run.learn(
        "stash@a",
        &account("p0", "3:4:60,5:20:60", "3:4:0,5:20:0"),
        0,
    );
    assert_eq!(run.check("stash@a", Counted, 200), run.until(20_150));
    // A changing call past the short window's end forgets nothing the
    // long one reads.
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 5_000);
    assert_eq!(run.check("stash@a", Counted, 20_149), run.until(20_150));
    assert_eq!(run.check("stash@a", Counted, 20_150), Ok(()));
}

#[test]
fn rule_4_a_send_heard_before_the_reports_request_started_is_in_its_hits() {
    let mut run = Run::new(&[]);
    run.learn("stash@a", &account("p0", "3:4:60", "0:4:0"), 0);
    let first = run.start("stash@a", Counted, 1_000);
    run.heard(&first, Some(&account("p0", "3:4:60", "1:4:0")), 1_100);
    run.ended(&first, 1_200);
    let second = run.start("stash@a", Counted, 1_200);
    run.heard(&second, Some(&account("p0", "3:4:60", "2:4:0")), 1_300);
    run.ended(&second, 1_400);
    // Two of three: the first is among the second report's two, and is
    // not counted again beside them.
    assert_eq!(run.check("stash@a", Counted, 1_400), Ok(()));
    let third = run.start("stash@a", Counted, 1_400);
    run.heard(&third, Some(&account("p0", "3:4:60", "3:4:0")), 1_500);
    run.ended(&third, 1_600);
    assert_eq!(run.check("stash@a", Counted, 1_600), run.until(5_600));
    // One heard at the instant the report's request started is not heard
    // before it, and counts beside the report: one too many, and a wait.
    let fourth = run.start("stash@a", Counted, 5_600);
    run.heard(&fourth, Some(&account("p0", "3:4:60", "1:4:0")), 5_800);
    run.ended(&fourth, 5_800);
    let fifth = run.start("stash@a", Counted, 5_800);
    run.heard(&fifth, Some(&account("p0", "3:4:60", "2:4:0")), 5_900);
    run.ended(&fifth, 6_000);
    assert_eq!(run.check("stash@a", Counted, 6_000), run.until(9_900));
}

#[test]
fn rule_4_a_send_started_before_the_held_reports_request_and_heard_after_it_counts() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    // 2 per 10 s, with nothing on it.
    run.learn("tab@a", &account("p0", "2:10:60", "0:10:0"), 0);
    // A blind send starts, and then one on the learned endpoint, whose
    // answer comes first and shows 1: the server had not yet counted the
    // blind one.
    let blind = run.start("leagues@a", Counted, 1_000);
    let tab = run.start("tab@a", Counted, 1_200);
    run.heard(&tab, Some(&account("p0", "2:10:60", "1:10:0")), 1_500);
    run.ended(&tab, 1_600);
    // The blind send's report is of the older request (rule 7): its 2
    // are not taken, and it counts beside the held report's 1.
    run.heard(&blind, Some(&account("p0", "2:10:60", "2:10:0")), 1_900);
    run.ended(&blind, 2_000);
    // Full, until the report's hit goes a period and 100 ms from when it
    // was heard. The blind send's goes as long from when it was.
    assert_eq!(run.check("tab@a", Counted, 2_000), run.until(11_600));
    assert_eq!(run.check("tab@a", Counted, 11_600), Ok(()));
    let next = run.start("tab@a", Counted, 11_600);
    run.ended(&next, 11_700);
    assert_eq!(run.check("tab@a", Counted, 11_999), run.until(12_000));
    assert_eq!(run.check("tab@a", Counted, 12_000), Ok(()));
}

#[test]
fn rule_4_a_counted_send_with_no_report_counts_a_period_and_100_ms_from_its_end() {
    let mut run = Run::new(&[]);
    run.learn("stash@a", &account("p0", "2:4:60", "0:4:0"), 0);
    // Two answers that never come, each cut.
    let first = run.start("stash@a", Counted, 1_000);
    run.ended(&first, 1_500);
    let second = run.start("stash@a", Counted, 1_500);
    assert_eq!(run.check("stash@a", Counted, 1_700), BUSY);
    run.ended(&second, 1_900);
    assert_eq!(run.check("stash@a", Counted, 1_900), run.until(5_600));
    // The report's hits have gone by 4,150 ms, and its window's shape is
    // kept (rule 8): the two sends still fill it.
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 5_000);
    assert_eq!(run.check("stash@a", Counted, 5_599), run.until(5_600));
    assert_eq!(run.check("stash@a", Counted, 5_600), Ok(()));
    // An answer with no usable headers is heard, and its send counts from
    // then: the server counted it no later.
    let third = run.start("stash@a", Counted, 5_600);
    run.heard(&third, None, 5_700);
    run.ended(&third, 6_000);
    let fourth = run.start("stash@a", Counted, 6_000);
    run.heard(&fourth, None, 6_100);
    run.ended(&fourth, 6_400);
    assert_eq!(run.check("stash@a", Counted, 6_400), run.until(9_800));
}

#[test]
fn rule_5_a_restriction_refuses_its_counters_for_its_seconds_and_100_ms_from_its_report() {
    let mut run = Run::new(&[]);
    let p0 = |state| account("p0", "3:4:60", state);
    run.learn("list@a", &p0("0:4:0"), 0);
    run.learn("tab@a", &p0("0:4:0"), 200);
    run.learn("tab@b", &p0("0:4:0"), 400);
    // A 429's report: one hit of three, and restricted for 30 s.
    let list = run.start("list@a", Counted, 1_000);
    run.heard(&list, Some(&p0("1:4:30")), 1_100);
    run.ended(&list, 1_200);
    assert_eq!(run.check("list@a", Counted, 1_200), run.until(31_200));
    assert_eq!(run.check("tab@a", Probe, 1_200), run.until(31_200));
    assert_eq!(run.check("tab@b", Counted, 1_200), Ok(()));
    assert_eq!(run.check("tab@a", Counted, 31_199), run.until(31_200));
    assert_eq!(run.check("tab@a", Counted, 31_200), Ok(()));
}

#[test]
fn rule_6_a_probe_starts_when_no_send_is_open_on_its_endpoint() {
    let mut run = Run::new(&[]);
    let probe = run.start("stash@a", Probe, 0);
    assert_eq!(run.check("stash@a", Probe, 200), BUSY);
    // Another account's endpoint is another endpoint.
    assert_eq!(run.check("stash@b", Probe, 200), Ok(()));
    assert_eq!(probe.kind(), Probe);
    run.ended(&probe, 300);
    assert_eq!(run.check("stash@a", Probe, 300), Ok(()));
}

#[test]
fn rule_6_a_counted_send_on_an_unlearned_endpoint_waits_for_a_probe_that_brought_no_report() {
    let mut run = Run::new(&[]);
    assert_eq!(run.check("stash@a", Counted, 0), BUSY);
    assert_eq!(
        run.lock.start("stash@a", Counted, run.at(0)),
        Err(No::WhenASendEnds)
    );
    let probe = run.start("stash@a", Probe, 0);
    run.heard(&probe, None, 200);
    assert_eq!(run.check("stash@a", Counted, 200), BUSY);
    run.ended(&probe, 300);
    // The probe ended with no report: the endpoint's own send goes blind.
    assert_eq!(run.check("stash@a", Counted, 300), Ok(()));
    // The probe was this endpoint's, and no other's.
    assert_eq!(run.check("stash@b", Counted, 300), BUSY);
    // One blind send a route, on any account.
    let other = run.start("stash@b", Probe, 300);
    run.ended(&other, 400);
    let blind = run.start("stash@a", Counted, 500);
    assert_eq!(run.check("stash@b", Counted, 700), BUSY);
    run.heard(&blind, Some(&account("p0", "3:4:60", "1:4:0")), 800);
    run.ended(&blind, 900);
    assert_eq!(run.check("stash@b", Counted, 900), Ok(()));
}

#[test]
fn rule_6_a_counted_send_that_brought_no_report_holds_its_route_60_s_from_its_end() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    let blind = run.start("leagues@a", Counted, 0);
    run.heard(&blind, None, 300);
    run.ended(&blind, 500);
    assert_eq!(run.check("leagues@a", Counted, 500), run.until(60_500));
    assert_eq!(run.check("leagues@b", Counted, 500), run.until(60_500));
    assert_eq!(run.check("leagues@a", Counted, 60_499), run.until(60_500));
    assert_eq!(run.check("leagues@a", Counted, 60_500), Ok(()));
    // One that brings its report holds nothing but its lane and its
    // windows.
    let next = run.start("leagues@a", Counted, 60_500);
    run.heard(&next, Some(&account("league", "5:10:60", "1:10:0")), 60_600);
    run.ended(&next, 60_700);
    assert_eq!(run.check("leagues@b", Counted, 60_700), Ok(()));
    assert_eq!(run.check("leagues@a", Counted, 60_700), Ok(()));
}

#[test]
fn rule_6_a_policyless_route_is_held_by_its_one_open_send_alone() {
    let mut run = Run::new(&[("profile", Opening::Policyless)]);
    let first = run.start("profile@a", Counted, 0);
    assert_eq!(run.check("profile@b", Counted, 200), BUSY);
    run.heard(&first, None, 300);
    run.ended(&first, 400);
    // No report was owed, so none is waited for.
    assert_eq!(run.check("profile@b", Counted, 400), Ok(()));
    assert_eq!(run.check("profile@a", Counted, 400), Ok(()));
}

#[test]
fn rule_7_an_older_requests_report_gives_no_hits_and_still_teaches() {
    let mut run = Run::new(&[]);
    let p0 = |state| account("p0", "2:4:60", state);
    let older = run.start("list@a", Probe, 0);
    let newer = run.start("tab@a", Probe, 200);
    run.heard(&newer, Some(&p0("0:4:0")), 300);
    run.heard(&older, Some(&p0("2:4:0")), 400);
    run.ended(&older, 500);
    run.ended(&newer, 500);
    // The older request's 2 of 2 are not taken: nothing is full.
    assert_eq!(run.check("list@a", Counted, 500), Ok(()));
    // And its endpoint is learned by it: the two share a lane.
    let list = run.start("list@a", Counted, 500);
    assert_eq!(run.check("tab@a", Counted, 700), BUSY);
    // The newer report replaces the held one, a lower count too.
    run.heard(&list, Some(&p0("2:4:0")), 800);
    run.ended(&list, 900);
    assert_eq!(run.check("tab@a", Counted, 900), run.until(4_900));
    let again = run.start("tab@a", Probe, 4_900);
    run.heard(&again, Some(&p0("0:4:0")), 5_000);
    run.ended(&again, 5_100);
    assert_eq!(run.check("tab@a", Counted, 5_100), Ok(()));
}

#[test]
fn rule_8_a_restriction_longer_than_its_window_outlives_forgetting() {
    let mut run = Run::new(&[]);
    // 3 per 4 s, restricted for 30 s: heard at 50 ms.
    run.learn("stash@a", &account("p0", "3:4:60", "1:4:30"), 0);
    assert_eq!(run.check("stash@a", Counted, 200), run.until(30_150));
    let held = run.lock.held();
    // Changing calls past the window's period and 100 ms: the report's
    // hits and its ended probe go, and the restriction stays.
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 5_000);
    run.learn("list@c", &account("p1", "3:4:60", "0:4:0"), 20_000);
    assert!(run.lock.held() <= held, "{} held", run.lock.held());
    assert_eq!(run.check("stash@a", Counted, 30_149), run.until(30_150));
    assert_eq!(run.check("stash@a", Counted, 30_150), Ok(()));
}

#[test]
fn rule_8_the_60_s_after_a_send_with_no_report_outlive_forgetting() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    let blind = run.start("leagues@a", Counted, 0);
    run.ended(&blind, 500);
    // Changing calls while the 60 s run: the ended send stays.
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 5_000);
    run.learn("list@c", &account("p1", "3:4:60", "0:4:0"), 40_000);
    assert_eq!(run.check("leagues@a", Counted, 60_499), run.until(60_500));
    assert_eq!(run.check("leagues@b", Counted, 60_499), run.until(60_500));
    assert_eq!(run.check("leagues@a", Counted, 60_500), Ok(()));
    // And when they have passed it goes: what is held is the last probe
    // and its report, until a later call.
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 70_000);
    run.learn("list@c", &account("p1", "3:4:60", "0:4:0"), 80_000);
    run.learn("list@b", &account("p1", "3:4:60", "0:4:0"), 90_000);
    assert_eq!(run.lock.held(), 2);
}

#[test]
fn rule_8_a_send_and_a_report_go_at_the_instant_no_rule_reads_them() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    run.learn("stash@a", &account("p0", "3:4:60", "0:4:0"), 0);
    // A counted send with no report, which its route's 60 s read last,
    // and one with a report, which a 4 s window does.
    let blind = run.start("leagues@a", Counted, 500);
    run.ended(&blind, 600);
    let send = run.start("stash@a", Counted, 1_000);
    run.heard(&send, Some(&account("p0", "3:4:60", "1:4:0")), 1_100);
    run.ended(&send, 1_200);
    // Both sends, the report and this probe; then the first and the probe.
    let probe = run.start("list@b", Probe, 5_199);
    assert_eq!(run.lock.held(), 4);
    run.ended(&probe, 5_200);
    assert_eq!(run.lock.held(), 2);
    let probe = run.start("list@b", Probe, 60_599);
    assert_eq!(run.lock.held(), 2);
    run.ended(&probe, 60_600);
    assert_eq!(run.lock.held(), 1);
}

/// A fixed caller for `events` calls that change the judge: every 200 ms
/// it asks for a start on the next of eight endpoints, a round of them
/// counted and a round as probes, and each send it is given is heard
/// 200 ms on and ended 200 ms after that. Reports fill each window and
/// show a restriction from time to time, and one route's answers bring
/// a report one time in three. `each` is given the calls so far and what
/// the judge holds, after every one.
fn drive(events: usize, mut each: impl FnMut(usize, usize)) {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    let endpoints = [
        "list@a",
        "list@b",
        "leagues@a",
        "tab@a",
        "tab@b",
        "leagues@b",
        "old@a",
        "old@b",
    ];
    // Each open send: its permit, its endpoint, and when it is heard.
    let mut open: Vec<(Permit, &str, u64)> = Vec::new();
    let (mut tick, mut done, mut sends) = (0, 0, 0);
    while done < events {
        let now = tick as u64 * 200;
        for (permit, endpoint, heard) in std::mem::take(&mut open) {
            if now == heard {
                let restricted = if sends % 23 == 0 { 5 } else { 0 };
                let state = format!("{}:2:{restricted},{}:10:0", sends % 4, sends % 9);
                let report = match endpoint.starts_with("leagues") {
                    true if sends % 3 != 0 => None,
                    true => Some(account("league", "5:10:60", "1:10:0")),
                    false => Some(account("p0", "3:2:10,8:10:10", &state)),
                };
                run.heard(&permit, report.as_ref(), now);
                open.push((permit, endpoint, heard));
            } else {
                run.ended(&permit, now);
            }
            done += 1;
            each(done, run.lock.held());
        }
        let endpoint = endpoints[tick % endpoints.len()];
        let kind = [Counted, Probe][tick / endpoints.len() % 2];
        if let Ok(permit) = run.lock.start(endpoint, kind, run.at(now)) {
            open.push((permit, endpoint, now + 200));
            (done, sends) = (done + 1, sends + 1);
            each(done, run.lock.held());
        }
        tick += 1;
    }
}

#[test]
fn rule_8_what_is_held_is_no_more_after_100_000_events_than_after_10_000() {
    let mut peak = 0;
    drive(100_000, |events, held| {
        if events <= 10_000 {
            peak = peak.max(held);
        } else {
            assert!(
                held <= peak,
                "{held} held after {events} events, and {peak} at the most in the first 10,000: something is never forgotten"
            );
        }
    });
    println!("{peak} held at the most");
    assert!(
        peak > 8,
        "the run holds {peak} at its most: it tries nothing"
    );
}

#[test]
fn a_start_on_a_declared_route_is_permitted_as_counted() {
    let mut run = Run::new(&[
        ("leagues", Opening::NoProbe),
        ("profile", Opening::Policyless),
    ]);
    assert_eq!(run.start("leagues@a", Probe, 0).kind(), Counted);
    assert_eq!(run.start("profile@a", Probe, 200).kind(), Counted);
    assert_eq!(run.start("stash@a", Probe, 400).kind(), Probe);
    // Asked as a probe, it is judged as the counted send it is: one a
    // route, where a probe is one an endpoint.
    assert_eq!(run.check("leagues@b", Probe, 600), BUSY);
    assert_eq!(run.check("stash@b", Probe, 600), Ok(()));
}

#[test]
fn a_route_declared_both_ways_is_policyless_in_either_order() {
    for table in [
        [Opening::Policyless, Opening::NoProbe],
        [Opening::NoProbe, Opening::Policyless],
    ] {
        let mut run = Run::new(&[]);
        for how in table {
            run.lock.declare("profile", how);
        }
        let first = run.start("profile@a", Probe, 0);
        assert_eq!(first.kind(), Counted);
        run.ended(&first, 100);
        // No report was owed, so no 60 s follow its end.
        assert_eq!(run.check("profile@a", Counted, 200), Ok(()));
    }
}

#[test]
fn heard_or_ended_on_a_permit_already_ended_does_nothing() {
    let mut run = Run::new(&[("leagues", Opening::NoProbe)]);
    let blind = run.start("leagues@a", Counted, 0);
    run.ended(&blind, 500);
    let before = run.lock.clone();
    // A report after the end teaches nothing, and a second end moves
    // nothing: the 60 s still run from the first.
    run.heard(&blind, Some(&account("league", "5:10:60", "5:10:0")), 600);
    run.ended(&blind, 30_000);
    assert_eq!(run.check("leagues@a", Counted, 60_499), run.until(60_500));
    assert_eq!(run.check("leagues@a", Counted, 60_500), Ok(()));
    // A copy of the permit names the same send.
    let mut other = Run {
        lock: before,
        origin: run.origin,
    };
    other.ended(&blind.clone(), 40_000);
    assert_eq!(other.check("leagues@a", Counted, 60_500), Ok(()));
}

#[test]
fn a_report_the_grammar_would_not_read_fails_closed() {
    let mut run = Run::new(&[]);
    // No rule: it names no counter, and is no report.
    let none = Policy {
        name: "p0".into(),
        rules: Vec::new(),
    };
    let probe = run.start("stash@a", Probe, 0);
    run.heard(&probe, Some(&none), 100);
    run.ended(&probe, 200);
    let blind = run.start("stash@a", Counted, 200);
    run.heard(&blind, Some(&none), 300);
    run.ended(&blind, 400);
    assert_eq!(run.check("stash@a", Counted, 400), run.until(60_400));
    // A window that allows nothing is full for good.
    let nothing = Policy {
        name: "p1".into(),
        rules: vec![Rule {
            name: "Account".into(),
            limits: vec![Window {
                max_hits: 0,
                period_secs: 4,
                restriction_secs: 60,
            }],
            state: vec![WindowState {
                hits: 0,
                period_secs: 4,
                restricted_secs: 0,
            }],
        }],
    };
    run.learn("list@a", &nothing, 1_000);
    assert_eq!(run.check("list@a", Counted, 100_000), BUSY);
}

/// What a search needs of a state and of a send in flight: to fork it,
/// compare it and hash it.
fn a_value<T: Clone + Eq + Hash + Debug>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.clone().hash(&mut hasher);
    hasher.finish()
}

#[test]
fn a_copy_judges_on_from_the_same_state_with_the_same_permits() {
    let mut run = Run::new(&[]);
    run.learn("stash@a", &account("p0", "3:4:60", "0:4:0"), 0);
    let send = run.start("stash@a", Counted, 1_000);
    let mut fork = Run {
        lock: run.lock.clone(),
        origin: run.origin,
    };
    assert_eq!(fork.lock, run.lock);
    assert_eq!(a_value(&fork.lock), a_value(&run.lock));
    assert_eq!(a_value(&send.clone()), a_value(&send));
    // The one ends its send, and the other still holds it.
    fork.ended(&send, 1_100);
    assert_ne!(fork.lock, run.lock);
    assert_eq!(fork.check("stash@a", Counted, 1_200), Ok(()));
    assert_eq!(run.check("stash@a", Counted, 1_200), BUSY);
    // A check is a start's answer, and changes nothing.
    let before = run.lock.clone();
    assert_eq!(run.check("stash@a", Counted, 1_200), BUSY);
    assert_eq!(run.lock, before);
    assert_eq!(
        run.lock.start("stash@a", Counted, run.at(1_200)),
        Err(No::WhenASendEnds)
    );
    assert_eq!(fork.start("stash@a", Counted, 1_200).kind(), Counted);
}
