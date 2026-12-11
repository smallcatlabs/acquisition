# lanes-2b — One send in flight per lane, and the 200 ms spacing

Builds the second part of #528: rule 3 of `lanes-design.md` and rule
1's "a send starts on it only when none of its is unanswered", in
place of the gate of two. Invariant 1 says it already (#529, recorded
at `6a3c6f9cc`); C222 (a send's start) states it, `Unbuilt`. Closes
#373. 2a left the count (C219); 2c is the opening HEAD (rule 2), and
gets its brief from the tree this step leaves.

## Threat model

`lanes-2a.md`'s, unchanged: GGG's safety is the daemon's; a case that
needs a hand-made state or a rare interleaving is answered by an error
message or a log line, never by more machinery; each finding is
weighed by how likely it is in real use.

## Goal

Whether a send may start is decided in one step, under one lock, from
its lane, the spacing, its lane's count and the closures over it, and
the send that step admits is one value that holds its lane until its
answer has been heard. Nothing caps sends across lanes, and no two
start within 200 ms. The journal shows each send's start, so the
spacing and the overlap are checked where GGG's side is checked.

## Inputs

- `lanes-design.md`: rules 1 and 3, ruling 4 ("yes, a 200 ms
  spacing"). Invariant 1's words in `AGENTS.md`.
- C222 (a send's start), recorded with this brief. C219 (a lane's
  count) and its one over; C216 (the ladder) and C217 (its file);
  C87 (a 401's token is dead); C218 (the ceiling); C160 (one clock).
- `audits/lanes-2026-12/step-2-readers.md`: tables (a), (d) and (g),
  M1, M3, M8 and M9: the readers of the gate, the rekey and the
  spacing. A read of `ad3bc0d13`; 2a moved lines, so check each row
  against the tree. Its rows for the probe and a degraded route are
  2c's.
- `roadmap/reviews/lanes-2a-fixes-f6fa475f5.md`, P1: the case
  decision 1 settles, and the test it asks for.
- 2a's close, `c1f3bdbe4`: what it left open for this step.
- Held: invariants 2 to 5; C219 and C220 as built; the probe job and
  its routes (2c's); the stale bearer's one retry (step 3's).
- CI: each push since `c1f3bdbe4` cancelled the runs before it; on
  `31e0deade`, which carries 2a's close, Gate (Linux) 48703739643 and
  Gate (Windows) 48703739693 were in progress when this was written.

## Decisions

1. **A send counts against the lane its route is on now.** A lane is
   busy while any unanswered send's route is on it, a HEAD's too. A
   report that moves a route (a discovery, or GGG moving it to another
   policy, N9) moves its unanswered send with it: the new lane is busy
   and the old one free, as GGG's report says. This is invariant 1's
   "known to count", and it ends 2a's P1 by construction. The count
   keeps 2a's decision 7 (a send stays counted where it started): the
   count is conservative, the busy lane is GGG's last word.
2. **One start step.** `ChokePoint::start(route, counted, wanted)`
   loops: `wanted` (it may take `shared`, so never under the limiter),
   then one synchronous step under the limiter's lock: the rails'
   halt; `Limiter::admit(endpoint, now)`, which answers busy, a wait
   (C219's count, a lane no report reached, the spacing) or go;
   `Ladder::admit`; and on its `Go`, `Limiter::hand_off(endpoint,
   counted, now)`, which issues the id and sets the last start. The
   rails' and the ladder's locks nest under the limiter's, a new edge
   in the lock order's doc on `Daemon`; neither takes the limiter's.
   Since an answer is heard (decision 4) before its send ends under
   the same lock, a step after that end meets the halt and the closure
   the answer made, with no recheck. A busy lane waits on a
   `tokio::sync::Notify` every send's end signals, enabled before the
   step so no end is missed; a wait sleeps on the clock, clamped as today
   (`PACING_FLOOR` to `HALT_POLL`). `acquire_send` and `acquire_head`
   become this one loop; `mapping_is_current` and the recheck under
   the permit go, since nothing is decided outside the lock.
3. **The token is read after the step**, as C87 asks, and outside the
   limiter's lock, since `shared` comes before it. A stale bearer
   withdraws the send (`Started::withdraw`, by `Limiter::withdraw(id)`),
   which takes it out of the unanswered and of its lane's sends since, so it is no send (2a's
   decision 2), and its ticket drops as today. The spacing's instant
   stays spent.
4. **One value for a send out.** `Started` replaces `SendPermit`,
   `Handed` and the ticket carried beside them: the start step alone
   makes one; `carry` and `body_by` take it by reference; its answer is
   recorded by consuming it (`record_completed`), which lets the rails
   record, the ladder answer and a bearer hear a 401 of GGG's own, then
   ends the send in the limiter at its exchange's end, then signals.
   Its drop unconsumed is an answer of nothing at the drop, as a
   deadline's cut is (C161). C87's, C216's and C218's "before the
   permit is released" become one type's order, not three comments.
5. **The spacing lives in the limiter**: one last start, set at the
   handoff, read by `wait_for`. Admission, the dispatcher's hint,
   `is_live` and the ETA read the one wait, so a queue's positions on
   one lane are 200 ms apart in its ETA. Other lanes' starts are not
   simulated. The spacing is a lifetime's.
6. **No order across lanes.** The gate's FIFO among eligible policies
   goes; a lane's order is the dispatcher's (priority, then id), and
   lanes take the spacing's starts in whatever order they wake.
7. **The HEAD takes the same step**: its lane and the spacing, nothing
   else. N18's exclusion goes; the probe job stays (2c).
8. **The journal's start.** Every line gains `start`, the clock's wall
   face at the step, in `ts`'s form. `wait_ms` keeps its meaning (ready
   to start) and so includes the spacing. A reader that refuses an
   unknown field is named in the report; one is fixed, none expected.
9. **The harness's oracles.** The pacing oracle's limiter replays
   each line's handoff at its `start` and its answer at its `ts`, all
   lines' events in instant order (2a's deferred exact check). On
   every journal the harness reads, it then checks rule 3, each
   lifetime's starts at least 200 ms apart; and C222, no start while
   a send the replayed limiter puts on the same lane is unanswered,
   but for the one overs below. A wait is excused by the spacing when
   the send was ready within 200 ms of the lifetime's previous start.
   The replay learns a report at its line's end, later than the
   daemon did, so it can miss an overlap but never invent one.
10. **The wire.** `in_flight` is the sends unanswered; `max_in_flight`
    reads 0, its doc says no cap, and it joins `bucket_secs` and
    `history_len` in step 2's one wire removal (2a's decision 12).
    `acq daemon status` prints "in flight: N".
11. **The registry, in the build's first commit.** C21 retires to
    C222. C22's three adaptations read: token traffic on its own lane
    under the spacing, a lane's order the dispatcher's, a 200 ms
    spacing. C87, C128, C130, C216 and C218 lose "gate" and "permit"
    for the step and the lane; `decisions/daemon.md`'s C31 and its
    "Not doing" line say the spacing is the per-process bound.
    Invariant 1's *Pinned* names the tests that replace its two.
    P-B and N18 in `docs/design/network-ground-truth.md` each gain one
    line naming C222 as the bound now stated. `GLOSSARY.md`'s send
    gate becomes a lane. Each retired test by C154's line.

## Accepted, not built

Each is a case the reviewer lists, not finds (`REVIEW-PROMPT.md`):

- **The discovery one over.** Two routes, each with a send unanswered
  on a lane of its own, learn from a report that they share a counter:
  both stay out. Once per route a lifetime; C219 names it.
- **The policy-change one over.** GGG moves a route to a policy whose
  lane has a send already out: two are out on it. Once per change at
  GGG; a 429 closes the lane (C216).
- **Rule 1's row clause, on a route that learns its policy mid-job**:
  a route the table excuses from a probe (`profile`, `league`, the
  token route). The dispatcher's one task per key reads the key it
  picked under, so another job on the lane may start before this
  job's row is written. Its sends never overlap (decision 1). 2c,
  which moves every first contact into a job's turn, settles it (M1).
- **A token read before another lane's 401 was published** lands 401
  too, as C87 already says of a send on the wire.
- **No order across lanes**: a lane that loses a start to another
  tries again at the next; a reservation of the spacing's slots is not
  built.
- **The spacing across lifetimes**: a daemon whose first send is
  within 200 ms of its predecessor's last. A start takes longer.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/ratelimit/choke.rs crates/acquisition-daemon/src/ratelimit/limiter.rs crates/acquisition-daemon/src/gate.rs crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/ratelimit/tests/spec.rs crates/acquisition-daemon/src/daemon/tests/harness.rs`.
- The retirement grep:
  `git grep -nwE 'SendGate|SendPermit|MAX_ACTUAL_SENDS|acquire_head|rekey_policy|mapping_is_current|actual_send_occupancy|Handed|grant_waiters|policy_is_live' -- crates tools .cargo TESTING-NOTES.md GLOSSARY.md`.
- The gate's words, for the rewording:
  `git grep -nE 'the gate|gate permit|gate slot|its permit|the permit|send gate' -- crates decisions AGENTS.md GLOSSARY.md TESTING-NOTES.md docs/design .cargo tools`.
- The parks C87's, C216's and C218's tests build on the width of two:
  `git grep -nE 'under_the_gate|left the gate|gate slot|two wide|parked_in_the_gate' -- crates`.
- The literal waits and sleeper counts the spacing moves:
  `git grep -nE 'wait_ms|journal_waits|sleepers\(\)' -- crates/acquisition-daemon/src`.
- The journal's readers, for `start`:
  `git grep -nE 'wait_ms|"ts"' -- crates/acquisition-client/tests crates/acquisition-cli/tests crates/acquisition-verbs/tests tools`.
- The wire's cap: `git grep -n 'in_flight' -- crates`.
- `grep -nE 'gate|limiter\\.rs|choke\\.rs' .cargo/mutants.toml .github/workflows/weekly.yml`
  and `grep -nE 'CHOKE|LET|BUILD|gate' tools/arch-check-breakers.sh`:
  exclusions at a line and column, and anchors on source text.

## Done when

- C222 loses `Unbuilt`, pinned by `c222_` tests; the registry reads as
  decision 11 says; C21 is a retired line.
- At the limiter, a table: a busy lane refuses, another lane admits, a
  report moving a route onto a busy lane makes it busy and frees the
  old one, a withdrawn send is no send, and a start 199 ms after
  another waits 1 ms.
- At a scripted transport: a second send on one lane reaches the
  transport only after the first's body completes; sends on two lanes
  both reach it, 200 ms apart; 2a's P1 (a route moved to Q while its
  body is held keeps a waiting send on Q back until that body ends);
  and the next send on a lane meets a 401's cleared token, a met
  ceiling and a closure its predecessor's answer made.
- Every journal line has `start`, and the harness checks decision 9's
  two oracles on every journal.
- Each literal wait the diff changes in `crates/acquisition-daemon`
  changes by what the spacing explains; the report counts them.
- The retirement grep prints nothing; `gate.rs` and its explorer are
  gone; `tools/arch-check-breakers.sh` passes on the step's tree; #373
  is closed by the commit; the gate is green.

## Not in scope

- The probe job, the opening HEAD, a degraded route, #346, and the
  dispatcher's key for a route that learns its policy mid-job: 2c.
- The wire's removals, `max_in_flight` with them: step 2's end.
- Rules 5 and 6, the stale bearer's retry: step 3.
- The lane on a journal line and the oracle's lane (#520); the mock's
  windows (#505).

## Rules

`TEMPLATE.md`. The breakers run before the push
(`tools/arch-check-breakers.sh`): the step moves what they anchor on.

## Report

`TEMPLATE.md`.
