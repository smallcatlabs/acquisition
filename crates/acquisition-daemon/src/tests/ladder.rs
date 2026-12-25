//! The ladder's own tests (C216, C217): what each answer is heard as,
//! rule 4's table, what makes a closure and how long, a trial alone in
//! its scope, and the file. What a send through the choke point does
//! with them is the wire table's (`daemon/tests/dispatch.rs`).

use super::*;
use crate::news::News;
use crate::testing::ParkingClock;

const STASH: &str = "stash@id-1";
const LIST: &str = "stash-list@id-1";
const CHARACTER: &str = "character@id-1";

fn at(path: Option<PathBuf>, clock: &Arc<ParkingClock>) -> Arc<Ladder> {
    Ladder::open(path, clock.clone(), News::scratch(clock.clone()))
}

/// What `ladder` has said, oldest first: the ring of the news it was
/// opened with, which no one else says in.
fn news_of(ladder: &Ladder) -> Vec<String> {
    ladder.news.said()
}

fn fresh() -> (Arc<Ladder>, Arc<ParkingClock>) {
    let clock = Arc::new(ParkingClock::new());
    (at(None, &clock), clock)
}

fn go(ladder: &Arc<Ladder>, route: &str) -> Ticket {
    match ladder.admit(&Lane::alone(route)) {
        Admit::Go(ticket) => ticket,
        Admit::Wait(wait) => panic!("{route} waits {wait:?}"),
        Admit::Trial => panic!("{route} waits for a trial that is out"),
    }
}

fn waits(ladder: &Arc<Ladder>, route: &str) -> Duration {
    match ladder.admit(&Lane::alone(route)) {
        Admit::Wait(wait) => wait,
        Admit::Trial => panic!("{route} waits for a trial that is out"),
        Admit::Go(ticket) => {
            let trial = ticket.is_trial();
            // Spent, so the drop counts nothing.
            ladder.answer(ticket, &ok(), &Lane::alone(route));
            panic!("{route} goes (trial: {trial})")
        }
    }
}

/// Whether a send on `route` is held by a trial that is out, every
/// closure over it otherwise ended: it asks again when a send ends.
fn held_by_a_trial(ladder: &Arc<Ladder>, route: &str) -> bool {
    match ladder.admit(&Lane::alone(route)) {
        Admit::Trial => true,
        Admit::Wait(_) => false,
        Admit::Go(ticket) => {
            ladder.answer(ticket, &ok(), &Lane::alone(route));
            false
        }
    }
}

/// The lane of the account's two stash routes, as one policy names them.
fn stash_lane() -> Lane {
    Lane {
        key: "stash-request-limit@id-1".to_string(),
        routes: vec![LIST.to_string(), STASH.to_string()],
    }
}

fn block() -> Heard {
    Heard::of(Some(403), true, false, None, None)
}
fn cloudflare_5xx() -> Heard {
    Heard::of(Some(522), false, true, None, None)
}
fn limited(retry_after: u64) -> Heard {
    Heard::of(Some(429), false, false, Some(retry_after), None)
}
fn ok() -> Heard {
    Heard::of(Some(200), false, false, None, None)
}
fn ok_restricted(secs: u64) -> Heard {
    Heard::of(Some(200), false, false, None, Some(secs))
}
fn own(status: u16) -> Heard {
    Heard::of(Some(status), false, false, None, None)
}

/// One send on `route`, answered `heard` on the stash lane.
fn send(ladder: &Arc<Ladder>, route: &str, heard: &Heard) -> Vec<String> {
    let ticket = go(ladder, route);
    ladder.answer(ticket, heard, &stash_lane())
}

/// A clock whose wall face is set back a day: at once ([`SetBack::now`]),
/// or after its next reading ([`SetBack::after_one_reading`]).
struct SetBack {
    inner: Arc<ParkingClock>,
    /// 0: as the inner clock; 1: back after the next reading; 2: back.
    stage: std::sync::atomic::AtomicU8,
}

const DAY: Duration = Duration::from_secs(86_400);

impl SetBack {
    fn over(inner: &Arc<ParkingClock>) -> Arc<SetBack> {
        Arc::new(SetBack {
            inner: inner.clone(),
            stage: 0.into(),
        })
    }
    fn now(&self) {
        self.stage.store(2, std::sync::atomic::Ordering::SeqCst);
    }
    fn after_one_reading(&self) {
        self.stage.store(1, std::sync::atomic::Ordering::SeqCst);
    }
}

impl Clock for SetBack {
    fn now(&self) -> std::time::Instant {
        self.inner.now()
    }
    fn wall(&self) -> SystemTime {
        use std::sync::atomic::Ordering::SeqCst;
        match self.stage.load(SeqCst) {
            2 => self.inner.wall() - DAY,
            stage => {
                self.stage.store(stage * 2, SeqCst);
                self.inner.wall()
            }
        }
    }
    fn sleep(
        &self,
        duration: Duration,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        self.inner.sleep(duration)
    }
    fn kind(&self) -> &'static str {
        "manual"
    }
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// C226: the sleep the real clock takes at a start, `Clock::sleep_either`
/// as the trait gives it, which `SetBack` leaves alone. It parks a tick
/// at a time and ends once its time has passed on either face: on the
/// wall after a lid close, by its next tick; on `now` otherwise, a wall
/// set back counting as no time passed.
#[test]
fn c226_the_default_sleep_at_a_start_ends_by_whichever_face_passes_first() {
    use std::task::{Context, Waker};
    let inner = Arc::new(ParkingClock::new());
    let clock = SetBack::over(&inner);
    let mut cx = Context::from_waker(Waker::noop());
    let tick = |inner: &ParkingClock| {
        assert_eq!(
            inner.next_deadline(),
            Some(Clock::now(inner) + secs(1)),
            "parked a tick, never its whole wait"
        );
        inner.advance_to_next();
    };

    let mut sleep = clock.sleep_either(secs(60));
    assert!(sleep.as_mut().poll(&mut cx).is_pending());
    inner.laptop_sleep(secs(60));
    assert!(
        sleep.as_mut().poll(&mut cx).is_pending(),
        "a lid close wakes no tick"
    );
    tick(&inner);
    assert!(
        sleep.as_mut().poll(&mut cx).is_ready(),
        "its time passed on the wall: done at the next tick, 59 s early on now"
    );

    let mut sleep = clock.sleep_either(secs(3));
    for _ in 0..3 {
        assert!(sleep.as_mut().poll(&mut cx).is_pending());
        tick(&inner);
    }
    assert!(
        sleep.as_mut().poll(&mut cx).is_ready(),
        "three ticks on now"
    );

    let mut sleep = clock.sleep_either(secs(2));
    assert!(sleep.as_mut().poll(&mut cx).is_pending());
    clock.now();
    for _ in 0..2 {
        assert!(sleep.as_mut().poll(&mut cx).is_pending());
        tick(&inner);
    }
    assert!(
        sleep.as_mut().poll(&mut cx).is_ready(),
        "a wall set back a day holds it no longer than its time on now"
    );

    // The parking clock's own, first polled with its wall time passed.
    let mut sleep = inner.sleep_either(secs(60));
    inner.laptop_sleep(secs(61));
    assert!(
        sleep.as_mut().poll(&mut cx).is_ready(),
        "due on the wall before it first parked"
    );
}

#[test]
fn an_answer_is_heard_as_a_block_gggs_own_limited_a_2xx_failed_or_nothing() {
    // (heard, block, own, limited, ok, failed, nothing)
    let rows = [
        (
            "a block",
            block(),
            [true, false, false, false, false, false],
        ),
        (
            "a block that is a 429",
            Heard::of(Some(429), true, false, Some(30), None),
            [true, false, false, false, false, false],
        ),
        (
            "Cloudflare's 5xx",
            cloudflare_5xx(),
            [false, false, false, false, true, false],
        ),
        (
            "a 429 of GGG's own",
            limited(10),
            [false, true, true, false, false, false],
        ),
        ("a 2xx", ok(), [false, true, false, true, false, false]),
        (
            "a 2xx that reports a restriction",
            ok_restricted(120),
            [false, true, true, true, false, false],
        ),
        (
            "a 2xx whose report shows a restriction of zero",
            Heard::of(Some(200), false, false, None, Some(0)),
            [false, true, false, true, false, false],
        ),
        ("a 404", own(404), [false, true, false, false, true, false]),
        (
            "a 403 of GGG's own",
            own(403),
            [false, true, false, false, true, false],
        ),
        (
            "a 500 of GGG's own",
            own(500),
            [false, true, false, false, true, false],
        ),
        ("a 401", own(401), [false, true, false, false, false, false]),
        ("a 302", own(302), [false, true, false, false, false, false]),
        (
            "nothing",
            Heard::nothing(),
            [false, false, false, false, true, true],
        ),
    ];
    for (name, heard, [block, own, limited, ok, failed, nothing]) in rows {
        assert_eq!(
            [
                heard.block,
                heard.own,
                heard.limited,
                heard.ok,
                heard.failed,
                heard.status.is_none()
            ],
            [block, own, limited, ok, failed, nothing],
            "{name}: block, own, limited, ok, failed, nothing"
        );
    }
    // What an answer asked: its Retry-After or its report's restriction,
    // the longer, and zero where there is neither.
    assert_eq!(limited(10).asked, 10);
    assert_eq!(
        Heard::of(Some(429), false, false, Some(10), Some(300)).asked,
        300
    );
    assert_eq!(ok().asked, 0);
}

#[test]
fn c216_the_table_of_what_a_trials_answer_does_to_each_kind_of_closure() {
    use Step::{Again, End, Twice};
    // (answer, a block's, a limited lane's, a run's)
    let rows = [
        ("a block", block(), [Twice, Again, Again]),
        ("Cloudflare's 5xx", cloudflare_5xx(), [Again, Again, Twice]),
        ("a 429 of GGG's own", limited(0), [End, Twice, Again]),
        ("a 2xx", ok(), [End, End, End]),
        (
            "a 2xx that reports a restriction",
            ok_restricted(60),
            [End, Twice, End],
        ),
        ("a 404", own(404), [End, Again, Twice]),
        ("a 403 of GGG's own", own(403), [End, Again, Twice]),
        ("a 500 of GGG's own", own(500), [End, Again, Twice]),
        ("a 401", own(401), [End, Again, Again]),
        ("a 302", own(302), [End, Again, Again]),
        ("nothing", Heard::nothing(), [Again, Again, Again]),
    ];
    for (name, heard, steps) in rows {
        assert_eq!(
            [Kind::Block, Kind::Limited, Kind::Run].map(|kind| step(kind, &heard)),
            steps,
            "{name}: a block's, a limited lane's, a run's"
        );
    }
}

#[test]
fn each_kind_is_made_by_its_answer_for_what_it_asked_plus_a_minute() {
    // (answer, kind, over, its length)
    let lane = vec![LIST.to_string(), STASH.to_string()];
    let rows = [
        (
            "a block closes every route",
            Heard::of(Some(429), true, false, Some(30), None),
            Kind::Block,
            vec![],
            90,
        ),
        (
            "a block that asks nothing",
            block(),
            Kind::Block,
            vec![],
            60,
        ),
        (
            "a 429 of GGG's own closes its lane",
            limited(10),
            Kind::Limited,
            lane.clone(),
            70,
        ),
        (
            "a 2xx that reports a restriction closes its lane",
            ok_restricted(120),
            Kind::Limited,
            lane.clone(),
            180,
        ),
        (
            "the longer of the two is asked",
            Heard::of(Some(429), false, false, Some(10), Some(300)),
            Kind::Limited,
            lane.clone(),
            360,
        ),
        (
            "at most the cap",
            limited(5000),
            Kind::Limited,
            lane.clone(),
            3600,
        ),
    ];
    for (name, heard, kind, routes, length) in rows {
        let (ladder, clock) = fresh();
        let now = wall_secs(clock.wall());
        let said = send(&ladder, STASH, &heard);
        assert_eq!(
            ladder.closures(),
            vec![Closure {
                kind,
                routes,
                since: now,
                secs: length,
                until: now + length as i64,
                trial_out: false,
            }],
            "{name}"
        );
        assert_eq!(said.len(), 1, "{name}: the answer's job is told");
    }
}

#[test]
fn c190_five_failed_answers_in_a_row_on_a_lane_close_it() {
    let (ladder, clock) = fresh();
    // A run counts its lane's sends, on either route and of every failed
    // kind; a block neither joins nor ends it.
    send(&ladder, STASH, &own(404));
    send(&ladder, LIST, &own(500));
    send(&ladder, STASH, &Heard::nothing());
    send(&ladder, LIST, &cloudflare_5xx());
    assert_eq!(ladder.closures(), vec![], "four are no run");
    // Another answer of GGG's own ends the run: a 401 as a 2xx does.
    send(&ladder, STASH, &own(401));
    for _ in 0..4 {
        send(&ladder, STASH, &own(403));
    }
    assert_eq!(ladder.closures(), vec![], "the run began again at none");
    let now = wall_secs(clock.wall());
    let said = send(&ladder, LIST, &own(404));
    assert_eq!(
        ladder.closures(),
        vec![Closure {
            kind: Kind::Run,
            routes: vec![LIST.to_string(), STASH.to_string()],
            since: now,
            secs: 60,
            until: now + 60,
            trial_out: false,
        }]
    );
    assert_eq!(said.len(), 1);
    // Another lane's run is its own.
    let other = Lane::alone(CHARACTER);
    for _ in 0..4 {
        let ticket = go(&ladder, CHARACTER);
        ladder.answer(ticket, &own(404), &other);
    }
    assert_eq!(ladder.closures().len(), 1);
}

#[test]
fn a_block_neither_joins_nor_ends_a_run() {
    let (ladder, _clock) = fresh();
    for _ in 0..4 {
        send(&ladder, STASH, &own(404));
    }
    // Two sends out together: one is answered by a block, which closes
    // every route, and the other by the run's fifth failure.
    let blocked = go(&ladder, STASH);
    let fifth = go(&ladder, LIST);
    ladder.answer(blocked, &block(), &stash_lane());
    ladder.answer(fifth, &own(404), &stash_lane());
    let kinds: Vec<Kind> = ladder.closures().iter().map(|c| c.kind).collect();
    assert_eq!(kinds, vec![Kind::Block, Kind::Run]);
}

#[test]
fn a_trial_goes_alone_in_its_closures_scope() {
    // A lane's closure: its routes wait, another lane's go.
    let (ladder, clock) = fresh();
    send(&ladder, STASH, &limited(0));
    assert_eq!(waits(&ladder, STASH), secs(60));
    assert_eq!(waits(&ladder, LIST), secs(60));
    assert_eq!(ladder.hold(&Lane::alone(LIST)), Some(Hold::Until(secs(60))));
    assert!(!go(&ladder, CHARACTER).is_trial(), "another lane goes");
    clock.advance(secs(59));
    assert_eq!(waits(&ladder, STASH), secs(1));
    clock.advance(secs(1));
    assert_eq!(
        ladder.hold(&Lane::alone(LIST)),
        None,
        "a trial due holds nothing"
    );
    let trial = go(&ladder, LIST);
    assert!(trial.is_trial());
    assert!(ladder.closures()[0].trial_out);
    assert!(held_by_a_trial(&ladder, STASH), "nothing else of its lane");
    assert!(held_by_a_trial(&ladder, LIST));
    assert_eq!(ladder.hold(&Lane::alone(STASH)), Some(Hold::Trial));
    assert!(!go(&ladder, CHARACTER).is_trial());
    ladder.answer(trial, &ok(), &stash_lane());
    assert_eq!(ladder.closures(), vec![]);
    assert!(!go(&ladder, STASH).is_trial());

    // Every route's closure: the first send admitted after its end is
    // the trial, whatever its route, and nothing else goes anywhere.
    let (ladder, clock) = fresh();
    send(&ladder, STASH, &block());
    assert_eq!(waits(&ladder, CHARACTER), secs(60));
    clock.advance(secs(60));
    let trial = go(&ladder, CHARACTER);
    assert!(trial.is_trial());
    assert!(held_by_a_trial(&ladder, STASH));
    assert!(held_by_a_trial(&ladder, "oauth-token"));
    ladder.answer(trial, &own(404), &Lane::alone(CHARACTER));
    assert_eq!(ladder.closures(), vec![], "any answer of GGG's own ends it");
}

#[test]
fn a_trial_answered_the_same_closes_for_twice_as_long_up_to_an_hour() {
    let (ladder, clock) = fresh();
    send(&ladder, STASH, &block());
    let mut lengths = Vec::new();
    for _ in 0..8 {
        let closure = ladder.closures().remove(0);
        lengths.push(closure.secs);
        clock.advance(secs(closure.secs));
        let now = wall_secs(clock.wall());
        let said = send(&ladder, STASH, &block());
        let again = ladder.closures().remove(0);
        assert_eq!(again.since, now, "closed again from the answer");
        assert_eq!(again.until, now + again.secs as i64);
        assert!(!again.trial_out);
        assert_eq!(said, vec![again.words()]);
    }
    assert_eq!(lengths, [60, 120, 240, 480, 960, 1920, 3600, 3600]);
    assert!(ladder.at_cap(&Lane::alone(STASH)) && ladder.at_cap(&Lane::alone(CHARACTER)));

    // The longer of the answer's own first length and twice the last.
    let (ladder, clock) = fresh();
    send(&ladder, STASH, &limited(0));
    clock.advance(secs(60));
    send(&ladder, STASH, &limited(500));
    assert_eq!(ladder.closures()[0].secs, 560);
    assert!(!ladder.at_cap(&Lane::alone(STASH)));
}

#[test]
fn a_trial_answered_otherwise_or_by_nothing_closes_as_long_again() {
    let (ladder, clock) = fresh();
    for _ in 0..5 {
        send(&ladder, STASH, &own(404));
    }
    clock.advance(secs(60));
    send(&ladder, STASH, &own(404));
    assert_eq!(ladder.closures()[0].secs, 120);
    // No answer keeps the rung: a dead network is asked once a rung.
    for _ in 0..3 {
        clock.advance(secs(120));
        let now = wall_secs(clock.wall());
        send(&ladder, LIST, &Heard::nothing());
        let closure = ladder.closures().remove(0);
        assert_eq!((closure.secs, closure.since), (120, now));
    }
    // A 401 is no 2xx: as long again.
    clock.advance(secs(120));
    send(&ladder, STASH, &own(401));
    assert_eq!(ladder.closures()[0].secs, 120);
    // A 2xx ends it, one that reports a restriction too, and that one
    // closes the lane as limited: one answer, two effects.
    clock.advance(secs(120));
    send(&ladder, STASH, &ok_restricted(30));
    let closures = ladder.closures();
    assert_eq!(closures.len(), 1);
    assert_eq!((closures[0].kind, closures[0].secs), (Kind::Limited, 90));
}

/// #601: a closure is over the lane as its routes stand at each asking,
/// by any one route it names, and every read agrees with the admission.
#[test]
fn a_closure_holds_a_route_that_joined_its_lane_after_it_was_made() {
    let (ladder, clock) = fresh();
    let mut joined = stash_lane();
    joined.routes.push(CHARACTER.to_string());
    let ticket = go(&ladder, STASH);
    ladder.answer(ticket, &limited(3600), &stash_lane());
    assert!(matches!(ladder.admit(&joined), Admit::Wait(CAP)));
    assert_eq!(ladder.hold(&joined), Some(Hold::Until(CAP)));
    assert!(ladder.standing(&joined).is_some());
    assert!(ladder.at_cap(&joined));
    clock.advance(CAP);
    let Admit::Go(trial) = ladder.admit(&joined) else {
        panic!("its trial is due")
    };
    assert!(trial.is_trial(), "the first of the lane is the trial");
    assert_eq!(ladder.hold(&joined), Some(Hold::Trial));
    assert!(held_by_a_trial(&ladder, STASH));
    ladder.answer(trial, &limited(0), &joined);
    assert_eq!(ladder.closures().len(), 1, "closed again, and no second");
}

#[test]
fn a_trial_out_over_a_route_leaves_nothing_over_it_a_known_end() {
    let (ladder, clock) = fresh();
    // Two sends out together: one is blocked, the other limited for 100 s.
    let blocked = go(&ladder, CHARACTER);
    let limit = go(&ladder, STASH);
    ladder.answer(blocked, &block(), &Lane::alone(CHARACTER));
    ladder.answer(limit, &limited(100), &stash_lane());
    assert_eq!(
        ladder.hold(&Lane::alone(STASH)),
        Some(Hold::Until(secs(160)))
    );
    clock.advance(secs(60));
    // The block's trial goes on another lane. The stash lane's own
    // closure has 100 s to run, and the trial's answer may close every
    // route again: the stash lane has no known end.
    let trial = go(&ladder, CHARACTER);
    assert_eq!(ladder.hold(&Lane::alone(STASH)), Some(Hold::Trial));
    assert_eq!(waits(&ladder, STASH), secs(100));
    ladder.answer(trial, &ok(), &Lane::alone(CHARACTER));
    assert_eq!(
        ladder.hold(&Lane::alone(STASH)),
        Some(Hold::Until(secs(100)))
    );
}

#[test]
fn only_the_trials_answer_changes_a_closure() {
    let (ladder, clock) = fresh();
    // Three sends out together; the first is blocked.
    let first = go(&ladder, STASH);
    let second = go(&ladder, CHARACTER);
    let third = go(&ladder, LIST);
    ladder.answer(first, &block(), &stash_lane());
    let made = ladder.closures();
    clock.advance(secs(10));
    // A second block makes no second closure and lengthens nothing, and
    // a 2xx that is no trial's ends nothing.
    assert_eq!(
        ladder.answer(second, &block(), &Lane::alone(CHARACTER)),
        Vec::<String>::new()
    );
    ladder.answer(third, &ok(), &stash_lane());
    assert_eq!(ladder.closures(), made);
    assert_eq!(waits(&ladder, STASH), secs(50));
}

#[test]
fn a_blocks_trial_answered_a_429_of_gggs_own_opens_the_other_lanes_and_closes_its_own_in_a_second_lifetime_too()
 {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let ladder = at(Some(path.clone()), &clock);
    send(&ladder, CHARACTER, &block());
    clock.advance(secs(60));
    let now = wall_secs(clock.wall());
    send(&ladder, STASH, &limited(10));
    let expected = vec![Closure {
        kind: Kind::Limited,
        routes: vec![LIST.to_string(), STASH.to_string()],
        since: now,
        secs: 70,
        until: now + 70,
        trial_out: false,
    }];
    assert_eq!(ladder.closures(), expected);
    assert!(!go(&ladder, CHARACTER).is_trial(), "the other lanes go");
    assert_eq!(waits(&ladder, LIST), secs(70));

    // The one write held both changes: a second lifetime reads the same.
    let second = at(Some(path), &clock);
    assert_eq!(second.closures(), expected);
    assert!(!go(&second, CHARACTER).is_trial());
    assert_eq!(waits(&second, STASH), secs(70));
    assert_eq!(news_of(&second), Vec::<String>::new());
}

#[test]
fn a_trials_ticket_dropped_is_an_answer_of_nothing_and_any_other_counts_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let ladder = at(Some(path.clone()), &clock);
    // Four failures, then a ticket dropped unanswered: no fifth.
    for _ in 0..4 {
        send(&ladder, STASH, &own(404));
    }
    drop(go(&ladder, STASH));
    assert_eq!(ladder.closures(), vec![]);
    assert!(!path.exists(), "a send that is no trial writes no file");

    send(&ladder, STASH, &limited(0));
    clock.advance(secs(60));
    let trial = go(&ladder, STASH);
    assert!(read(&path).unwrap().unwrap().closures[0].trial_out);
    clock.advance(secs(5));
    let now = wall_secs(clock.wall());
    drop(trial);
    let closure = ladder.closures().remove(0);
    assert_eq!(
        (closure.secs, closure.since, closure.trial_out),
        (60, now, false),
        "its closure stands again as long, from the drop"
    );
    assert_eq!(read(&path).unwrap().unwrap().closures, vec![closure]);
    assert_eq!(waits(&ladder, LIST), secs(60));
}

#[test]
fn c217_a_start_over_a_trial_out_stands_the_closure_again_as_long() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let ladder = at(Some(path.clone()), &clock);
    send(&ladder, STASH, &block());
    clock.advance(secs(60));
    send(&ladder, STASH, &block());
    clock.advance(secs(120));
    // The trial starts, and the daemon ends before its answer: the
    // ticket is leaked, as a crash leaves it.
    std::mem::forget(go(&ladder, STASH));
    drop(ladder);
    clock.advance(secs(7));

    let now = wall_secs(clock.wall());
    let second = at(Some(path.clone()), &clock);
    let stood = Closure {
        kind: Kind::Block,
        routes: vec![],
        since: now,
        secs: 120,
        until: now + 120,
        trial_out: false,
    };
    assert_eq!(second.closures(), vec![stood.clone()]);
    assert_eq!(read(&path).unwrap().unwrap().closures, vec![stood]);
    assert_eq!(waits(&second, CHARACTER), secs(120));
    let news = news_of(&second);
    assert_eq!(news.len(), 1, "{news:?}");
    assert!(news[0].starts_with("CLOSED AGAIN at "), "{news:?}");
    clock.advance(secs(120));
    assert!(go(&second, CHARACTER).is_trial());
}

#[test]
fn c217_a_file_that_cannot_be_read_is_logged_and_read_as_holding_none() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    for text in ["", "{", "7", r#"{"closures":[{"kind":"a later build's"}]}"#] {
        std::fs::write(&path, text).unwrap();
        let ladder = at(Some(path.clone()), &clock);
        assert_eq!(ladder.closures(), vec![], "{text:?}");
        let news = news_of(&ladder);
        assert_eq!(news.len(), 1, "{text:?}: {news:?}");
        assert!(news[0].starts_with("CLOSURES NOT READ at "), "{news:?}");
        assert!(!go(&ladder, STASH).is_trial(), "{text:?}: it sends");
        // The next closure's write replaces the file.
        send(&ladder, STASH, &block());
        assert_eq!(at(Some(path.clone()), &clock).closures().len(), 1);
    }
    // No file is no fault, and a field of a later build's is read past.
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        news_of(&at(Some(path.clone()), &clock)),
        Vec::<String>::new()
    );
    let now = wall_secs(clock.wall());
    std::fs::write(
        &path,
        format!(
            r#"{{"later":1,"closures":[{{"kind":"run","routes":["{STASH}"],"since":{now},"secs":60,"until":{},"later":true}}]}}"#,
            now + 60
        ),
    )
    .unwrap();
    let ladder = at(Some(path.clone()), &clock);
    assert_eq!(news_of(&ladder), Vec::<String>::new());
    assert_eq!(waits(&ladder, STASH), secs(60));
    // The last closure ended, its file is removed. One already gone (a
    // person deleted it while the trial was out) is no fault either.
    clock.advance(secs(60));
    let trial = go(&ladder, STASH);
    std::fs::remove_file(&path).unwrap();
    ladder.answer(trial, &ok(), &stash_lane());
    assert_eq!(ladder.closures(), vec![]);
    assert_eq!(news_of(&ladder).len(), 1, "{:?}", news_of(&ladder));
    assert!(news_of(&ladder)[0].starts_with("REOPENED at "));
    // One that cannot be removed is said, as a write that fails is: a
    // restart would read the closure it still holds. The next read that
    // can removes it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        send(&ladder, STASH, &block());
        clock.advance(secs(60));
        let trial = go(&ladder, STASH);
        let mode = |mode| std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(dir.path(), mode(0o555)).unwrap();
        ladder.answer(trial, &ok(), &stash_lane());
        let (news, kept) = (news_of(&ladder), read(&path));
        std::fs::set_permissions(dir.path(), mode(0o755)).unwrap();
        assert!(
            news.last()
                .is_some_and(|line| line.starts_with("CLOSURES NOT WRITTEN at ")),
            "{news:?}"
        );
        assert_eq!(kept.unwrap().unwrap().closures.len(), 1);
        assert_eq!(ladder.closures(), vec![]);
        assert!(read(&path).unwrap().is_none(), "removed at the next read");
    }
}

#[test]
fn an_end_read_is_at_most_the_cap_from_now() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let now = wall_secs(clock.wall());
    // A file from a clock a year ahead, and a length no build writes;
    // beside it a second closure whose end is near but whose length is
    // over the cap. Each is read, and each is bounded.
    std::fs::write(
        &path,
        format!(
            r#"{{"closures":[{{"kind":"block","since":{},"secs":999999,"until":{}}},{{"kind":"run","routes":["{CHARACTER}"],"since":{now},"secs":7200,"until":{}}}]}}"#,
            now + 31_536_000,
            now + 31_536_000 + 999_999,
            now + 60
        ),
    )
    .unwrap();
    // The status reads the bounded end before any send asks, the file
    // holds it from then, and a restart partway through counts on from
    // it, never a second hour.
    let ladder = at(Some(path.clone()), &clock);
    let bounded = Closure {
        kind: Kind::Block,
        routes: vec![],
        since: now + 31_536_000,
        secs: 3600,
        until: now + 3600,
        trial_out: false,
    };
    let near = Closure {
        kind: Kind::Run,
        routes: vec![CHARACTER.to_string()],
        since: now,
        secs: 3600,
        until: now + 60,
        trial_out: false,
    };
    assert_eq!(ladder.closures(), vec![bounded.clone(), near.clone()]);
    assert_eq!(read(&path).unwrap().unwrap().closures, vec![bounded, near]);
    assert_eq!(waits(&ladder, STASH), CAP);
    clock.advance(secs(3000));
    let second = at(Some(path), &clock);
    assert_eq!(
        second.hold(&Lane::alone(STASH)),
        Some(Hold::Until(secs(600)))
    );
    assert_eq!(waits(&second, STASH), secs(600));
    // And in memory, where the wall clock is set back under a closure:
    // the end is moved once, at the read every send makes first, and
    // counts down from there.
    let (ladder, clock) = fresh();
    send(&ladder, STASH, &block());
    ladder
        .state
        .lock()
        .unwrap()
        .closures
        .get_mut(&0)
        .unwrap()
        .until += 86_400;
    assert_eq!(ladder.hold(&Lane::alone(STASH)), Some(Hold::Until(CAP)));
    clock.advance(secs(600));
    assert_eq!(
        ladder.hold(&Lane::alone(STASH)),
        Some(Hold::Until(secs(3000)))
    );
    assert_eq!(waits(&ladder, STASH), secs(3000));
    clock.advance(secs(3000));
    assert_eq!(ladder.hold(&Lane::alone(STASH)), None);
    assert!(go(&ladder, STASH).is_trial());
    // An end the cap from now and a length of the cap, as a trial
    // answered the same leaves a closure at the top, is at the bound and
    // not past it: reading it moves nothing and writes nothing, so a file
    // that cannot be written then says nothing.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let now = wall_secs(clock.wall());
    std::fs::write(
        &path,
        format!(
            r#"{{"closures":[{{"kind":"block","since":{now},"secs":3600,"until":{}}}]}}"#,
            now + 3600
        ),
    )
    .unwrap();
    std::fs::create_dir(dir.path().join("closures.json.partial")).unwrap();
    let ladder = at(Some(path), &clock);
    assert_eq!(waits(&ladder, STASH), CAP);
    assert_eq!(news_of(&ladder), Vec::<String>::new());
}

#[test]
fn a_clock_set_back_between_two_readings_starts_no_trial_early() {
    let inner = Arc::new(ParkingClock::new());
    let clock = SetBack::over(&inner);
    let ladder = Ladder::open(None, clock.clone(), News::scratch(clock.clone()));
    send(&ladder, STASH, &block());
    // An admission reads the wall clock once: a clock that reads a day
    // earlier at a second reading has no first one to be compared with.
    clock.after_one_reading();
    assert_eq!(waits(&ladder, STASH), secs(60));
    // From then the closure is the cap from the clock as it reads.
    assert_eq!(ladder.hold(&Lane::alone(STASH)), Some(Hold::Until(CAP)));
    assert_eq!(waits(&ladder, STASH), CAP);
}

#[test]
fn an_end_moved_whose_write_failed_is_written_at_the_next_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("closures.json");
    let inner = Arc::new(ParkingClock::new());
    let clock = SetBack::over(&inner);
    let ladder = Ladder::open(
        Some(path.clone()),
        clock.clone(),
        News::scratch(clock.clone()),
    );
    send(&ladder, STASH, &block());
    let made = read(&path).unwrap().unwrap().closures.remove(0);
    assert_eq!(news_of(&ladder).len(), 1, "the closure made");
    // The clock is set back a day while nothing can be written (the
    // write's own partial file cannot be made). The status is the first
    // to read: it gives the end bounded, and the file keeps the old one.
    clock.now();
    let partial = dir.path().join("closures.json.partial");
    std::fs::create_dir(&partial).unwrap();
    let bounded = Closure {
        until: made.until - 86_400 + 3600 - 60,
        ..made.clone()
    };
    assert_eq!(ladder.closures(), vec![bounded.clone()]);
    assert_eq!(read(&path).unwrap().unwrap().closures, vec![made]);
    let news = news_of(&ladder);
    assert!(news[1].starts_with("CLOSURES NOT WRITTEN at "), "{news:?}");
    // It can be written again: the next read writes it, and a start
    // partway through counts on from it, never a second hour.
    std::fs::remove_dir(&partial).unwrap();
    assert_eq!(ladder.closures(), vec![bounded.clone()]);
    assert_eq!(read(&path).unwrap().unwrap().closures, vec![bounded]);
    inner.advance(secs(3000));
    let second = Ladder::open(Some(path), clock.clone(), News::scratch(clock.clone()));
    assert_eq!(
        second.hold(&Lane::alone(STASH)),
        Some(Hold::Until(secs(600)))
    );
}

#[test]
fn c217_a_trial_whose_write_fails_does_not_start_and_an_answers_is_logged() {
    let dir = tempfile::tempdir().unwrap();
    let world = dir.path().join("mock");
    std::fs::create_dir(&world).unwrap();
    let path = world.join("closures.json");
    let clock = Arc::new(ParkingClock::new());
    let ladder = at(Some(path.clone()), &clock);
    send(&ladder, STASH, &limited(0));
    assert_eq!(news_of(&ladder).len(), 1, "the closure made");
    clock.advance(secs(60));

    // The file's directory goes: the trial's write fails.
    std::fs::remove_dir_all(&world).unwrap();
    assert_eq!(waits(&ladder, STASH), ASK_AGAIN, "no ticket, no send");
    assert!(!ladder.closures()[0].trial_out);
    assert_eq!(waits(&ladder, STASH), ASK_AGAIN);
    let news = news_of(&ladder);
    assert_eq!(news.len(), 2, "said once while it lasts: {news:?}");
    assert!(news[1].starts_with("CLOSURES NOT WRITTEN at "), "{news:?}");
    assert!(
        !go(&ladder, CHARACTER).is_trial(),
        "a send that is no trial writes nothing"
    );

    // It can be written again: the trial asks again and goes.
    std::fs::create_dir(&world).unwrap();
    let trial = go(&ladder, STASH);
    assert!(read(&path).unwrap().unwrap().closures[0].trial_out);

    // An answer's write that fails is logged, and memory stands.
    std::fs::remove_dir_all(&world).unwrap();
    ladder.answer(trial, &limited(0), &stash_lane());
    let closure = ladder.closures().remove(0);
    assert_eq!((closure.secs, closure.trial_out), (120, false));
    assert_eq!(waits(&ladder, STASH), secs(120));
    let news = news_of(&ladder);
    assert!(
        news[2..]
            .iter()
            .any(|line| line.starts_with("CLOSURES NOT WRITTEN at ")),
        "{news:?}"
    );
}

#[test]
fn a_closure_refuses_a_login_until_its_end_and_holds_no_daemon_at_the_cap() {
    let (ladder, clock) = fresh();
    assert_eq!(ladder.standing(&Lane::alone("oauth-token")), None);
    let ticket = go(&ladder, "oauth-token");
    ladder.answer(ticket, &limited(0), &Lane::alone("oauth-token"));
    assert_eq!(
        ladder.standing(&Lane::alone("oauth-token")),
        Some(ladder.closures()[0].words())
    );
    assert_eq!(
        ladder.standing(&Lane::alone(STASH)),
        None,
        "another lane's is not its"
    );
    assert!(!ladder.at_cap(&Lane::alone("oauth-token")));
    clock.advance(secs(60));
    // Ended, its trial not yet out: the login's own send is the trial.
    assert_eq!(ladder.standing(&Lane::alone("oauth-token")), None);
    assert!(go(&ladder, "oauth-token").is_trial());
}

/// The one holder of the ladder's wordings: the three log lines and the
/// words a job's failure and a login's refusal carry.
#[test]
fn the_words_of_a_closure_made_closed_again_and_ended() {
    let (ladder, clock) = fresh();
    send(
        &ladder,
        STASH,
        &Heard::of(Some(429), true, false, Some(30), None),
    );
    clock.advance(secs(90));
    let trial = go(&ladder, CHARACTER);
    ladder.answer(trial, &Heard::nothing(), &Lane::alone(CHARACTER));
    clock.advance(secs(90));
    for _ in 0..4 {
        // The block's trial, answered by GGG, and three more failures.
        send(&ladder, STASH, &own(404));
    }
    let said = send(&ladder, LIST, &own(404));
    clock.advance(secs(60));
    drop(go(&ladder, STASH));
    clock.advance(secs(60));
    send(&ladder, STASH, &ok());
    assert_eq!(
        said,
        [
            "stash-list@id-1, stash@id-1 closed for 60 s after 5 sends in a row failed (answered as failed, or not at all); nothing is sent there until 2000-01-01T00:04:00.000Z, when one send goes as the trial, and no verb opens it sooner; list the league again: what was fetched just before the closure may be older than GGG's state once it reopens"
        ]
    );
    assert_eq!(
        news_of(&ladder),
        [
            "CLOSED at 2000-01-01T00:00:00.000Z: every route closed for 90 s after Cloudflare answered in GGG's place; nothing is sent there until 2000-01-01T00:01:30.000Z, when one send goes as the trial, and no verb opens it sooner (answered 429)",
            "CLOSED AGAIN at 2000-01-01T00:01:30.000Z: every route closed for 90 s after Cloudflare answered in GGG's place; nothing is sent there until 2000-01-01T00:03:00.000Z, when one send goes as the trial, and no verb opens it sooner; its trial was answered by nothing",
            "REOPENED at 2000-01-01T00:03:00.000Z: every route, its trial answered 404",
            "CLOSED at 2000-01-01T00:03:00.000Z: stash-list@id-1, stash@id-1 closed for 60 s after 5 sends in a row failed (answered as failed, or not at all); nothing is sent there until 2000-01-01T00:04:00.000Z, when one send goes as the trial, and no verb opens it sooner; list the league again: what was fetched just before the closure may be older than GGG's state once it reopens (answered 404)",
            "CLOSED AGAIN at 2000-01-01T00:04:00.000Z: stash-list@id-1, stash@id-1 closed for 60 s after 5 sends in a row failed (answered as failed, or not at all); nothing is sent there until 2000-01-01T00:05:00.000Z, when one send goes as the trial, and no verb opens it sooner; list the league again: what was fetched just before the closure may be older than GGG's state once it reopens; its trial was not answered",
            "REOPENED at 2000-01-01T00:05:00.000Z: stash-list@id-1, stash@id-1, its trial answered 200; list the league again: what was fetched just before the closure may be older than GGG's state",
        ]
    );
}
