# pacing-3 — The limiter judged by a simulation, and what that retires

The third step of #594, after pacing-1 (the crate) and pacing-2 (the
model). The owner's word is in `pacing-1.md`. The second cut: the
first (`b40ccaa6b`) was reviewed cold
(`roadmap/reviews/pacing-3-brief-b40ccaa6.md`), and every finding
that changes what gets built is taken here.

## Goal

A seeded simulation in the pacing crate generates worlds, drives the
limiter in the order the choke point calls it, and judges every run
against pacing-2's model. A few scripted runs are drawn as text
timelines a person can read. A finding about pacing is from now on a
seed, a model rule or a timeline; the rows of `spec.rs` that the
simulation holds are retired; and an edit to the limiter answers in
seconds.

## Inputs

- #594. `audits/test-cost-2026-12/reports/poc-kernel.md`, sections 2
  to 7: the prototype's driver and checkers, what it caught and
  missed, and its own faults (a checker that read the limiter's
  constant; an excuse judged at arrival). The limiter bugs in
  `data/mutants/mutate.py`'s table there, applied by hand: its paths
  are a scratch directory's.
- pacing-2's module doc: the claims used and the readings it could
  not settle.
- Held: invariants 1 and 2 and every test their *Pinned* names; C219
  (a lane's count, and the one over it names); C222 (a send's
  start); C223 (a route's opening); C18; C211; C122 (a golden is
  regenerated under `ACQ_UPDATE_FIXTURES=1` and names the facts a
  reader must find); C153; C154 (the retirement rule).
- CI: the runs pacing-1's close names.

Draft, recorded in one commit before the code:

- C33: "**The rate limiter's spec is its tables and its simulation,
  not prose.** `docs/design/network-ground-truth.md` is the input. A
  model of the server written from the claims alone judges every
  seeded run for spacing, one unanswered send a lane, no refusal the
  limiter could have foreseen, and every job's end; the tables hold
  the header grammar, the arithmetic of a wait and the exact cases a
  generator will not reach." Its *Why:* gains: "a table shares its
  author's reading of the claims, and a model written apart does
  not." Its *Pinned:* gains the simulation's file in the commit that
  adds it.

## Decisions

1. **The driver makes the choke point's calls in its order** (`admit`,
   `head_due`, `hand_off`, `heard`, `end`), read from `Lanes::step`
   and the answer path in `choke.rs`, with the least stand-in for the
   ladder that a 429 needs.
2. **The checkers read the model and literals, never the limiter**:
   200 ms as a number; a lane from the server's counters; a refusal
   excused only by a foreign hit, a reshape or a remap after the last
   report the limiter had heard when the send started, or the one
   over C219 names. A run with no fault and little latency excuses
   nothing. Each excuse is counted and the counts printed.
3. **Every run ends.** A job not finished by a deadline computed from
   the world fails the run, and so does an empty event queue with
   jobs waiting. A bug must be caught by a failure, never by a hang.
4. **A generator is judged by what it reaches.** The seeded test
   holds a list of named states and fails when its batch never
   reaches one: a window filled, a wait, a busy lane, a lower report,
   an opening HEAD, an answer with no headers, a lost answer, a
   foreign hit, a reshape, a remap, an overlap at discovery, the 60 s
   hold.
5. **The gate's seeds are fixed**: seeds 0 to 999 and a constant list
   of kept seeds in `tests/sim/seeds.rs`. `SIM_SEEDS` and `SIM_FROM`
   set a batch's size and first seed; the weekly workflow runs
   100,000 from its run number, and a red run is filed `trigger:ci`
   with its seed. No new dependency: the randomness is a few lines.
6. **Timelines are goldens under the house rule**, by a helper local
   to the crate's tests, as the protocol's `wire.rs` has: no harness
   of another crate is linked.
7. **Where the limiter and the model differ.** A fault in the model
   is fixed by its claim. A difference on a reading the model's doc
   lists as unsettled leaves that feature out of the generated
   worlds, under a comment naming the claim, and the message lists
   it. Nothing here changes what the limiter admits.
8. **The mixed-scope defect (#593) is not fixed here.** The mixed
   world stays behind `SIM_MIXED`, and one test holds a kept seed
   that fails under it, so the defect is on record. Its fix is the
   next step, judged by this simulation.
9. **A row retires on the mutation run's evidence.**
   `.cargo/mutants.toml` judges the pacing crate's files by the
   pacing crate's tests beside the daemon's. A row of `spec.rs` that
   touches only the limiter may go when, without it, `cargo mutants`
   over those files misses nothing it caught before, and none of the
   hand bugs. A test that times out counts as catching. A row an
   invariant's *Pinned* names stays. A mutant only the row catches
   keeps the row or becomes a timeline; one only an unreachable
   state shows is the mutants file's own rule's.
10. **What stays, stays in the daemon.** The grammar's rows, an ETA's
    arithmetic and every row that drives the choke point are not
    moved. An item pacing-1 made `pub` for a retired row alone is
    private again.

## Find first

- `awk '/#\[(tokio::)?test/{t=1;next} t&&/fn /{n=$0;t=0;c=0} /ChokePoint|parked_choke/{c=1} /^}/{if(n){print c, n};n=""}' crates/acquisition-daemon/src/ratelimit/tests/spec.rs`:
  each test, and whether it drives the choke point.
- For each row that may go, `git grep -n '<its name>' -- . ':!audits' ':!roadmap'`:
  every *Pinned*, exclusion, skill and comment that names it.
- `git grep -n -E 'fn golden|ACQ_UPDATE_FIXTURES' -- crates/acquisition-protocol/tests crates/acquisition-search/tests`:
  the local helper's shape.
- `sed -n '/fn step/,/^    }/p' crates/acquisition-daemon/src/ratelimit/choke.rs`:
  the order decision 1 copies.
- `grep -n -E 'test_package|examine_globs' -A6 .cargo/mutants.toml`:
  the run decision 9 changes.

## Done when

- The draft stands in a commit before the code.
- `cargo nextest run -p acquisition-pacing` runs seeds 0 to 999, the
  kept seeds and the timelines; the message gives its time after
  `touch crates/acquisition-pacing/src/limiter.rs`, under 10 s.
- The reached-state test fails with any one named state taken out of
  the generator's reach, and the message says how that was shown.
- The message's table has each `spec.rs` test that touches only the
  limiter: retired, with its `retired X; held by Y` line, or kept,
  with the mutant or the *Pinned* that kept it. `wc -l` of `spec.rs`
  is given before and after.
- `cargo mutants` over the pacing crate's files misses none on the
  step's tree, and the message gives its caught, missed and timed-out
  counts.
- `SIM_SEED=<n>` reruns one seed with its trace, and a failing run
  prints its seed.
- Each difference of decision 7 is in the message with its claim.
- The gate is green on the step's tree.

## Not in scope

- The mixed-scope fix (#593), and any change to what the limiter
  admits.
- Moving the rows that stay into the pacing crate.
- The interlock: `interlock-design.md`.
- The choke point's own logic, the ladder, the daemon's scenarios.
- Replaying live journals against the model: `runs/` is not in the
  repository.

## Rules

`TEMPLATE.md`. This machine runs as root: builds, tests and the gate
are run through the wrappers the launch names.

## Report

`TEMPLATE.md`.
