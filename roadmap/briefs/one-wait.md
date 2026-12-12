# one-wait — A wait at a start ends at what ends it, on either clock

Builds #551, with #379 folded in. C226 (one start) states the
property, `Unbuilt`.

## Goal

Whoever waits to start a send (the dispatcher for a job, the loop
over the step for a refresh or a login) waits once, on two things: a
wake told by everything that can change the step's answer, and the
time the step gave, which ends when that long has passed on the wall
clock or the monotonic one, whichever is first. After the machine
sleeps through a closure's end, its trial goes within a second of
waking. Nothing re-asks the step once a second.

## Inputs

- C226 (one start), as amended in this brief's commit; C216 (a
  closure ends by the wall clock and outlives the daemon); C222 (the
  step, under the limiter's lock); C25 (a halt; a refresh is its
  flight owner's, and one whose job was cancelled is called off);
  C133 (the exit is a halt); C160's comment (every timer through the
  one `Clock`; `tools/arch-check.sh` holds it).
- `daemon/dispatch.rs`, `Daemon::dispatcher`: the wait to keep, and
  to share. `ratelimit/choke.rs`, `ChokePoint::start`: the loop with
  the re-ask. `ratelimit.rs`, `Clock`. `tests/testing.rs`,
  `ParkingClock::laptop_sleep`: the lid close the tests have.
- The issues: `gh issue view 551`, `gh issue view 379`.
- CI on `ed0886d32`: Gate (Linux) 49037436298 and Gate (Windows)
  49037436360, both success; nothing pushed since.

## Decisions

1. **A wait is a hint, and the step is the judge.** A step is asked
   again at every wake and answers from both clocks as they stand, so
   a wake that comes early costs one step and sends nothing early.
   The one thing a wait must not do is outlast what it waits for.
   So `Step::Wait` stays a `Duration`, no wait carries which clock it
   is on, and the mix #379 names (a monotonic wait beside a
   wall-clock remainder) needs no cure: neither can hold a start past
   its time on the other.
2. **`Clock` gains one sleep that ends on either face.** It returns
   once the duration has passed on the monotonic clock or on the
   wall, whichever is first. The system clock has no wall timer to
   arm, so it sleeps in ticks of at most a second and reads the wall
   at each: a tick reads two clocks and takes no lock, passes no
   queue and asks no step. The parking clock parks it on both
   deadlines, and a lid close wakes what is then due on the wall.
   Only the waits of decision 3 use it. A send's deadline, a body's
   deadline and every other timer stay monotonic: a wall clock
   stepped forward must not cut a send on the wire.
3. **One wait, written once.** The dispatcher's wait and `start`'s
   are the same: enable the wake, take the step, then wait for the
   wake or for decision 2's sleep of the step's wait (no timer where
   the step said busy). Write that wait as one function on the choke
   point; the dispatcher adds `work` beside it and `start` adds
   nothing. `wait.min(ASK_AGAIN)` goes.
4. **The wake is told by whatever changes a step's answer but time.**
   Today: a report, a send's end, a trial's leave given back. Add the
   two the re-ask was covering: a halt (the exit's beginning, and the
   ceiling being met where a send's own end does not already tell
   it), and the cancel of a job, which is what calls off its refresh
   (`wanted`). Give the notify a name for what it now says, and give
   the daemon one method to tell it. A halt's and a cancel's waiter
   then leaves at once, not within a second.
5. `ASK_AGAIN` stays where a timer is the only thing there is: a
   trial whose write to disk failed (`Ladder::admit`), and a window
   full of unanswered sends in the forward simulation
   (`window_at`). Say so at the constant.

## Find first

- `git grep -n 'ASK_AGAIN' crates/acquisition-daemon`: each use, and
  each test that waits a second because of it.
- `git grep -n 'freed' crates/acquisition-daemon/src`: who tells the
  wake and who waits on it.
- `git grep -n 'begin_stopping\|ceiling_met\|request_cancel' crates/acquisition-daemon/src`:
  where a halt begins and a cancel is flagged.
- `git grep -n 'laptop_sleep\|lid_closes' crates/acquisition-daemon/src`:
  the scenarios that close the lid, and `assert_paced`'s replay of them.
- `git grep -n 'fn check\b\|\.check(' crates/acquisition-daemon/src`:
  `ChokePoint::check` is `cfg(test)`; if its callers can ask the step
  itself, it goes, and the commit names what holds each (C154, the
  retirement rule).

## Done when

- A door scenario closes the lid past a closure's end while a job
  waits on it, and the trial starts with no other wake. It fails on
  the parent commit.
- A refresh waiting on the token endpoint's rate limit returns
  halted when the exit begins, and called off when its job is
  cancelled, each with the clock not moved. Each fails on the parent
  commit.
- `git grep -n 'min(ASK_AGAIN)' crates` prints nothing, and the
  dispatcher and `start` call one wait.
- C226's `Unbuilt` goes, and its `*Pinned:*` holds.
- No wire shape and no golden changes. `tools/gate.sh` exits 0.

## Not in scope

- An OS wall-clock timer (a `timerfd` on the realtime clock): not
  until a tick's second is shown to matter.
- The limiter's own windows: they are monotonic and err late, which
  is the safe side.
- What an ETA says across a lid close.

## Rules

`TEMPLATE.md`. Also: do not push; no closing keyword in a commit
message; run the gate in the foreground, a new log file each run, in
your scratch directory; and since the step changes the tests' clock,
run every script the `breakers` job of
`.github/workflows/gate-linux.yml` lists whose subject you touched.

## Report

`TEMPLATE.md`. Before building, say if a decision above has a fault.
