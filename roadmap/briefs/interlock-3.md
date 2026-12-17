# interlock-3 — The step asks the interlock, and a send carries its permit

Step 3 of `interlock-design.md`. The owner, 2026-12-17, on wiring the
interlock with the three recommended answers of that file's "For the
owner" and the lines of "What it does not hold": "yes, let's proceed
with item one and see what it it allows us to retire before we decide
to keep it or not." So this step wires, and the next counts what the
wiring lets retire; keeping either is his to say after.

## Goal

Every send the daemon starts has the interlock's permit. A limiter
that says go where the interlock refuses puts nothing on the wire: the
send waits. Nothing else a user or a journal sees changes where the
limiter is right.

## Inputs

- C235 (the interlock's permit), recorded before this brief. C222 (a
  send's start), C223 (a route's opening), C225 (running at the wire),
  C226 (the one wait at a start), C216 and C217 (the ladder, a trial
  dropped), C219 (a lane's count), C32 and C159 (declared routes),
  C47 (panics are for broken internal invariants).
- `crates/acquisition-pacing/src/interlock.rs`: its doc is the rules.
- `crates/acquisition-daemon/src/ratelimit/choke.rs`: `Lanes::step`,
  `Started`, `ChokePoint::observe`, `record_completed`, `Drop for
  Started`, `declare_policyless`, `declare_excused`, the tests' doors
  `opened` and `check`.
- `crates/acquisition-pacing/tests/sim/mod.rs`, `Pacer::Vetoed`: the
  same composition, already tried against the model.
- The last push's CI, `8f4a3effc` on the session's branch: Gate
  (Linux) and Gate (Windows) both success. `main` is not pushed to
  from this session.

## Decisions

1. **The order in the step.** The rails' halt; `Limiter::admit`;
   `Interlock::check`; the ladder's admission; `begin`; the instant;
   then `Limiter::hand_off` and `Interlock::start` at that one
   instant. `check` is before the ladder because a ticket the ladder
   gave and the interlock refused would be a trial dropped (C217).
2. **One hold.** The interlock has a mutex of its own in the choke
   point, taken only under the limiter's lock, as the rails' and the
   ladder's are. The step holds its guard from `check` to `start`, so
   no call falls between them.
3. **A refusal is a wait.** `No::Until(t)` is `Step::Wait` for what
   is left to `t`; `No::WhenASendEnds` is `Step::Busy`. Never a halt
   and never a failed job. A send's end and a report already tell
   whoever waits (`tell_changed`).
4. **The kind asked** is a probe exactly where the request is a GET
   and `Limiter::head_due` says so. The permit is of the kind asked,
   and a `start` after a `check` that passed gives one: either
   failing is a broken internal invariant and panics (C47), with
   nothing sent. It is no graceful refusal because `begin` has by
   then written the job's row running (C225), and the search holds
   that it cannot happen (`search.rs`, "a check that passed makes
   `start` pass").
5. **`Started` holds the permit**, and its `head` flag goes: a send
   is a HEAD exactly where its permit is a probe.
6. **What the interlock hears.** In `observe`: the report the limiter
   is given, or none where it did not parse, at the same instant. In
   `record_completed` and in `Started`'s drop: the end, at the
   instant the limiter is told.
7. **The declared routes have one door.** `Interlock::declare(route,
   how)` is added, and `new` is that call for each of its table: a
   route declared both ways is policyless. The choke point's
   `declare_policyless` and `declare_excused` tell both judges, and
   the token route is declared where the choke point is built. No
   table is copied (C159).
8. **The tests' doors.** `opened` also declares its route to the
   interlock as one sent no HEAD first, which is what a test of a GET
   alone means by it. `check`, a test's reading of the step, asks the
   interlock too. A test that teaches the limiter through its lock
   and then sends is found by the run: it teaches by a real answer,
   or retires where the simulation holds its property (C154 line).
9. **Estimates stay the limiter's** (`eta_for`, `project`, the
   status, `is_live`). An interlock's refusal no estimate foresaw is
   a longer wait than estimated, and the next brief measures how
   often.
10. **The limiter's rules do not move.**

## Find first

- `git grep -n 'limiter' -- crates/acquisition-daemon/src | grep -v ratelimit/choke.rs`:
  who reaches the limiter past the choke point.
- `git grep -n '\.opened(\|declare_policyless\|declare_excused' -- crates/acquisition-daemon/src`:
  the doors of decision 7 and 8.
- `git grep -n 'head' -- crates/acquisition-daemon/src/ratelimit/choke.rs`:
  every reader of the flag decision 5 removes.

## Done when

- In `ratelimit/tests/spec.rs`, three `c235_` tests, each of a choke
  point whose limiter was replaced by a new one through its lock
  after real answers taught both judges: a start into a full window
  waits its period and 100 ms; a start within 200 ms of the last
  waits the rest; a start beside an open send on its lane is busy
  until that send ends. Each fails with `Interlock::check` taken out
  of the step.
- C235 says no `Unbuilt`, and its *Pinned* and invariant 1's name
  the `c235_` tests. The pacing crate's doc no longer says no
  production code calls the interlock.
- The message lists each test changed or retired because of the
  wiring, with its `retired X; held by Y` line where one retires.
- The message gives the full test run's time before and after.
- Only the daemon's `ratelimit/` and its tests, `interlock.rs`
  (decision 7's call and its test), the two crates' docs,
  `decisions/network.md` and `AGENTS.md` change.
- The gate is green on the step's tree.

## Not in scope

The census of what retires, and any retirement the wiring does not
force: the next round. A permit the transport's own signature
requires, and the route, URL and account as one typed value
(`interlock-design.md`, step 4). #601 and #593.

## Rules and Report

`TEMPLATE.md`.
