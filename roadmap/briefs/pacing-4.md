# pacing-4 — A mixed policy's `Account` windows are kept per account

The fix of #593, choice A, judged by pacing-3's simulation (closed at
`c4f323e03`). **Not to be built until the owner answers #593 and
accepts the draft below**: the fix keeps more than one count on a
lane, and C219 (a lane's count) speaks of one. The second cut: the
first (`9b2705ecd`) was reviewed cold
(`roadmap/reviews/pacing-4-brief-9b2705ec.md`), and every finding is
taken here.

## Goal

The limiter keeps each of a policy's windows where GGG counts it: an
`Account` rule's per account, every other rule's once. One account's
report no longer replaces the count that held another's `Account`
window. The simulation's mixed worlds join its default run and hold.

## Inputs

- #593. N37, N6, N23 in `docs/design/network-ground-truth.md`.
- `crates/acquisition-pacing/src/limiter.rs`; `tests/sim/`; the
  model, which counts by N37 already and is not edited.
- Held: invariants 1 and 2 and their *Pinned* tests; C31; C222 (one
  send a lane); C223; C216, C190 (a closure and a run are over a
  lane); C85 (the wire); C200 (an excluded mutant's line); C153; C154.
- CI: none applies; the step is built on a branch whose runs the
  launch names.

Draft, the owner's, recorded in one commit before the code. C18
gains: "A lane whose policy mixes scopes holds one count for each
scope's rules, C219 (a lane's count) holding of each, and waits for
the latest of them."

## Decisions

1. **State follows the server's counters.** For a send with an
   account, a report's `Account` rules are kept under
   `<policy>@<account>` and its other rules under `<policy>`. A
   policy of one scope keeps the key it has today; a send with no
   account keeps every rule under `<policy>`, as today.
2. **The lane does not change.** A mixed policy's lane is its bare
   name: its sends share the `Ip` counters whatever their account, so
   one is unanswered at a time, and the ladder's run and closure are
   over it. `lane_of`, `Lane` and `EndpointState` keep their meaning.
3. **A send counts on every state it touches, found once.** One
   function gives the states an endpoint counts on; admission (the
   latest wait of them), the hand-off (it joins the sends since of
   each), the report and the views call it and nothing else pairs a
   lane with an account. A report is split by rule scope, each part
   replacing its state under C219's rule on its own. An end answers
   the send, by its id, in every state whose sends since hold it,
   never by deriving again: a report may have moved the route since.
   The excluded mutant (`grep -n limiter .cargo/mutants.toml`) is
   read against the split comparison: its pattern moves, or the tie
   is pinned.
4. **A part no report names is dropped.** A newer report for a route
   with an account, naming no `Account` rule, drops that account's
   part alone: another account's stays until its own report, which
   only over-waits. A policy that goes from mixed to all-`Account`
   leaves each account's part as its whole state and lane, which is
   intended. The orphan a remap leaves is not this step's.
5. **The views say what is kept.** `statuses` gives a mixed policy a
   row for the shared part and one for each account's, each with the
   endpoints that count on it, its own rules, and the raw headers of
   the report it holds, whole. `project` and the ETAs read every
   state: `lane_alone` copies each, and the report a simulated send
   brings is the union of their `report_at`. The row's shape is
   unchanged (C85); no frontend is edited, and a golden changing
   outside the pacing crate and `spec.rs` stops the step.
6. **The pin moves to the property.**
   `mixed_scope_and_accountless_sends_use_the_shared_state` is
   replaced by rows that pin, with two accounts on a mixed policy:
   one's full `Account` window does not hold the other and the `Ip`
   window holds both; the `statuses` rows; `project` and `eta_for`
   for the account whose window is full; a newer report with no
   `Account` rule dropping that account's part. The accountless key
   and `split_endpoint_key`'s two cases stay asserted. The message
   carries the `retired X; held by Y` line.
7. **The simulation stops excluding.** `SIM_MIXED` and the
   generator's `accounts.truncate(1)` go. The reached-state list
   gains the defect's path: an `Account` window full on a mixed
   policy while another account's send starts.
   `the_mixed_scope_defect_is_on_record` goes: `retired …; held by
   every_seed_holds_and_the_batch_reaches_every_state (seed 28)`.
   Each kept seed is shown still to catch the fault it is kept for,
   or is replaced by one that does.
8. **Nothing changes where no two accounts share a mixed policy.**
   An uncommitted test writes the trace of seeds 0 to 999 to the
   scratch directory before and after; every world with at most one
   account on a mixed policy gives the same trace. The message says
   how many worlds that was.

## Find first

- `grep -n 'policies\b' crates/acquisition-pacing/src/limiter.rs`:
  the readers and writers decision 3 gathers.
- `git grep -n -i -E 'mixed.scope|mixing scopes|mixes scopes|SIM_MIXED|over-waits at worst|every rule of the policy' -- . ':!audits' ':!roadmap'`:
  every text that says the old rule; each is brought to the new one.
- `git grep -n -E "lane's count|on the lane since" -- crates/acquisition-protocol`:
  doc comments that say one count a lane.
- `git grep -n -E 'PolicyStatus|statuses\(' -- crates ':!crates/acquisition-pacing'`:
  who reads a status row.
- `SIM_MIXED=1 cargo nextest run -p acquisition-pacing --test main`
  before the change: the failures the fix must end.

## Done when

- The draft stands in a commit before the code.
- `cargo nextest run -p acquisition-pacing` passes with mixed worlds
  in the default batch, and
  `SIM_SEEDS=100000 cargo test --release -p acquisition-pacing --test main every_seed`
  holds; the message gives the time and the excuse counts.
- The reached-state test fails when the generator is kept from
  decision 7's state.
- With the fix taken out of the limiter alone, the default batch
  fails and names a seed; the message names it.
- Each of decision 6's rows fails under a limiter that breaks what it
  pins; the message says which edit failed which.
- Decision 8's comparison is in the message.
- `cargo mutants --in-place --no-shuffle -p acquisition-pacing`
  misses none; the message gives the counts.
- No text the second and third find-first commands print says the
  old rule.
- The gate is green on the step's tree.

## Not in scope

- The ladder, and #601. A 429 on one account's `Account` window
  closes the shared lane for every account: C216's, as today.
- A second account's first send overlapping the shared `Ip` counter
  until its HEAD answers: C219's discovery, as today.
- The interlock: `interlock-design.md`.
- An accountless send to a policy with an `Account` rule.
- The wire's types, a frontend, or any ruling's text but the draft.

## Rules

`TEMPLATE.md`. This machine runs as root: builds, tests and the gate
are run through the wrappers the launch names. Not pushed.

## Report

`TEMPLATE.md`, and: what the views show for a mixed policy, as the
status rows' text; anything the simulation found that this brief did
not foresee.
