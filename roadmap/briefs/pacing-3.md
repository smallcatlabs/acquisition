# pacing-3 — The limiter judged by a simulation, and what that retires

The third step of #594, after pacing-1 (the crate) and pacing-2 (the
model). The owner's word is in `pacing-1.md`.

## Goal

A seeded simulation in the pacing crate generates worlds, drives the
limiter in the order the choke point calls it, and judges every run
against pacing-2's model. A few scripted runs are drawn as text
timelines a person can read. A finding about pacing is from now on a
seed, a model rule or a timeline, and the rows of `spec.rs` that the
simulation holds are retired. An edit to the limiter answers in
seconds.

## Inputs

- #594 and #593. `audits/test-cost-2026-12/reports/poc-kernel.md`,
  sections 2 to 7: the prototype's driver, checkers, what it caught
  and missed, and its own faults (a checker that read the limiter's
  constant; an excuse judged at arrival). `poc/` and `data/mutants/`
  beside it.
- pacing-2's module doc: the claims it used and the readings it could
  not settle.
- Held: invariants 1 and 2; C219 (a lane's count, and the one over it
  names); C222 (a send's start); C223 (a route's opening); C18; C211;
  C122 (a golden is regenerated under `ACQ_UPDATE_FIXTURES=1` and
  names the facts a reader must find); C153 (a finding joins a
  surface); C154 (the retirement rule).
- CI: as the launch finds it by the template's command.

Drafts, recorded in one commit before the code:

- C33: "**The rate limiter's spec is its tables and its simulation,
  not prose.** `docs/design/network-ground-truth.md` is the input. A
  model of the server written from the claims alone judges every
  seeded run for spacing, one unanswered send a lane, no refusal the
  limiter could have foreseen, and every job's end; the tables hold
  the header grammar, the arithmetic of a wait and the exact cases a
  generator will not reach." Its *Why:* gains: "a table shares its
  author's reading of the claims, and a model written apart does
  not." Its *Pinned:* names the simulation's file beside `spec.rs`.
- C18, if #593 is taken here (decision 7): "per account for
  `Account`-scoped rules" becomes "each rule by its own scope: an
  `Account` rule's windows per account and an `Ip` rule's for every
  account, within one policy".

## Decisions

1. **The driver makes the choke point's calls in its order** (`admit`,
   `head_due`, `hand_off`, `heard`, `end`), read from
   `Lanes::step` and the answer path in `choke.rs`, with the least
   stand-in for the ladder that a 429 needs.
2. **The checkers read the model and literals, never the limiter**:
   200 ms as a number; a lane from the server's counters; a refusal
   excused only by a foreign hit, a reshape or a remap after the last
   report the limiter had heard when the send started, or the one
   over C219 names. A run with no fault and little latency excuses
   nothing. Each excuse is counted, and the counts are printed.
3. **Every run ends.** A job not finished by a deadline computed from
   the world fails the run, and so does an empty event queue with jobs
   waiting.
4. **A generator is judged by what it reaches.** The seeded test
   fails if any named state is never reached in its batch: a window
   filled, a wait, a busy lane, a lower report, an opening HEAD, an
   answer with no headers, a lost answer, a foreign hit, a reshape, a
   remap, an overlap at discovery, the 60 s hold.
5. **The gate's seeds are fixed**: seeds 0 to 999, so a push is never
   stopped by chance. The weekly workflow runs 100,000 fresh ones and
   prints a failing seed, which becomes a row in a list of kept seeds.
   No new dependency: the generator's randomness is a few lines.
6. **Timelines are goldens under the house rule** (C122): a scripted
   run rendered as rows of sends, answers and each window's count, one
   file a run, each naming the facts it holds.
7. **The mixed-scope defect (#593) is fixed here**, by its choice C:
   each rule keyed by its own scope. The generator's mixed world joins
   the default batch, and
   `mixed_scope_and_accountless_sends_use_the_shared_state` is
   rewritten to pin the new keying.
8. **A row of `spec.rs` retires only on evidence.** Apply each bug in
   `audits/test-cost-2026-12/data/mutants/` to the limiter in turn,
   and others of your own where a row guards something none of them
   breaks. A row may go when every bug that fails it also fails the
   simulation or a timeline. A bug only the row catches keeps the
   row, or becomes a timeline. The header grammar's rows, the
   arithmetic of an ETA and every row that drives the choke point
   stay.
9. **What decision 2 of pacing-1 opened closes**: an item made `pub`
   for a retired row is private again.

## Find first

- `git grep -n -E '^\s*(async )?fn [a-z0-9_]+' -- crates/acquisition-daemon/src/ratelimit/tests/spec.rs | wc -l`
  and the same with `-c 'parked_choke\|ChokePoint'` per test: which
  rows touch only the limiter.
- `git grep -n -E 'spec\.rs|pacing_table|c219_|c222_|c223_' -- AGENTS.md decisions .cargo tools`:
  every *Pinned* and exclusion that names a row.
- `git grep -n ACQ_UPDATE_FIXTURES -- crates/*/tests/harness`: the
  golden helper to use.
- `sed -n '/fn step/,/^    }/p' crates/acquisition-daemon/src/ratelimit/choke.rs`:
  the order decision 1 copies.

## Done when

- The drafts stand in a commit before the code.
- `cargo nextest run -p acquisition-pacing` runs seeds 0 to 999 and
  the timelines; the message gives its time after
  `touch crates/acquisition-pacing/src/limiter.rs`, under 10 s.
- The message carries a table: each injected bug, and whether the
  simulation, a timeline and the remaining `spec.rs` catch it. No bug
  the step's base caught is missed by all three.
- Each retired row has its `retired X; held by Y` line, and
  `wc -l crates/acquisition-daemon/src/ratelimit/tests/spec.rs` is
  given before and after.
- `SIM_SEED=<n>` reruns one seed with its trace, and a failing run
  prints its seed.
- A difference between the model and the limiter that is no bug of
  the limiter's is listed in the message with the claim it turns on.
- The gate is green on the step's tree.

## Not in scope

- The interlock: `interlock-design.md`.
- The choke point's own logic, the ladder and the daemon's scenario
  tests.
- Replaying live journals against the model: `runs/` is not in the
  repository.
- Changing the model to agree with the limiter. A fault in the model
  is fixed by its claim and said in the message.

## Rules

`TEMPLATE.md`. This machine runs as root: the gate is run through
the wrapper the launch names.

## Report

`TEMPLATE.md`.
