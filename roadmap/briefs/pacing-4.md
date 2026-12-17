# pacing-4 — A mixed policy's `Account` windows are kept per account

The fix of #593, choice A, judged by pacing-3's simulation. #593 is
the owner's to answer (`trigger:ruling`); he has said to keep to the
recommended approach, and A is the recommendation. The fix is
therefore one commit of its own at the branch's end, which he lands
or leaves.

## Goal

The limiter keeps each of a policy's windows where GGG counts it: an
`Account` rule's per account, every other rule's once. A policy that
mixes scopes no longer keeps one state for every account, so one
account's report no longer replaces the count that held another's
`Account` window. The simulation's mixed worlds join its default run
and hold.

## Inputs

- #593. N37 (`Account` rules count per account), N6 (same-name
  policies share counters), N23 (the one mixed policy seen) in
  `docs/design/network-ground-truth.md`.
- `crates/acquisition-pacing/src/limiter.rs`: `policy_state_key`, and
  every reader of `policies`.
- `crates/acquisition-pacing/tests/sim/`: `seeds.rs`,
  `the_mixed_scope_defect_is_on_record`, and the generator's
  exclusion it names; the model, which already counts by N37 and is
  not edited.
- Held: invariants 1 and 2 and every test their *Pinned* names; C18
  and C31, whose words ("per account for `Account`-scoped rules")
  this step makes true and does not change; C219 (a lane's count);
  C222 (a send's start, one a lane); C223; C216 and C190 (a closure
  and a run are over a lane); C85 (the wire); C153; C154.

No registry entry changes. If the build finds one must, stop and
report: that is the owner's.

## Decisions

1. **State follows the server's counters.** For a send with an
   account, a report's `Account` rules are kept under
   `<policy>@<account>` and its other rules under `<policy>`. A
   policy of one scope keeps exactly the key it has today. A send
   with no account keeps every rule under `<policy>`, as today.
2. **The lane does not change.** A mixed policy's lane is its bare
   name, as today: its sends share the `Ip` counters whatever their
   account, so one is unanswered at a time (C222), and the ladder's
   run and closure are over that lane. `lane_of`, `Lane`,
   `Unanswered.lane` and `EndpointState` keep their meaning.
3. **A send counts on every state it touches.** Admission's wait is
   the latest any of them asks. A hand-off joins the sends since of
   each. A report is split by rule scope, and each part replaces its
   state under C219's rule (the newer request's stands) on its own.
   An end answers the send in each. Another account's send joins the
   shared state's sends since and never this account's.
4. **A state no report names any more is dropped, not left to pace.**
   A newer report for an account whose policy now has no `Account`
   rule removes that account's part; one with no other rule leaves
   the shared part to the endpoints still on it, as a remap does
   today.
5. **The views say what is kept.** `statuses` gives a mixed policy a
   row for the shared part and one for each account's, each naming
   the endpoints that count on it; the row's shape is unchanged
   (C85). A quote's rules and age (`project`) and an ETA read every
   state the endpoint counts on. No frontend is edited: if a golden
   outside the pacing crate and `spec.rs` changes, stop and report.
6. **One derivation.** The states an endpoint counts on are computed
   in one function, which admission, the hand-off, the report, the
   end and the views all call. A second place that pairs a lane with
   an account is the fault this step exists to remove.
7. **The pin moves to the property.**
   `mixed_scope_and_accountless_sends_use_the_shared_state` is
   replaced by a row that pins: two accounts on a mixed policy, one's
   full `Account` window does not hold the other, the `Ip` window
   holds both, and an accountless send is on the bare key. The
   message carries its `retired X; held by Y` line.
8. **The simulation stops excluding.** `SIM_MIXED` and the
   generator's one-account exclusion go; the default batch generates
   mixed policies with two accounts, and the reached-state list gains
   that state. `the_mixed_scope_defect_is_on_record` goes, its seed
   joining the kept seeds, with its `retired … held by` line.
9. **The limiter admits nothing new for a policy of one scope.**
   Before the change, record each of seeds 0 to 999's trace with the
   exclusion in place; after it, a world with no mixed policy gives
   the same trace. Say in the message how that was shown, since the
   generator's change moves what a seed generates.

## Find first

- `grep -n 'policies\b' crates/acquisition-pacing/src/limiter.rs`:
  every reader and writer decision 6 gathers.
- `git grep -n -i -E 'mixed.scope|mixing scopes|mixes scopes|SIM_MIXED|over-waits at worst' -- . ':!audits' ':!roadmap'`:
  every text that says the old rule, the daemon's module doc
  included; each is brought to the new one.
- `git grep -n 'policy_state_key\|policy_name_of'`: the callers.
- `git grep -n -E 'PolicyStatus|statuses\(' -- crates ':!crates/acquisition-pacing'`:
  who reads a status row, to check decision 5's "no frontend is
  edited".
- `SIM_MIXED=1 cargo nextest run -p acquisition-pacing --test main`
  before the change: the failures the fix must end.

## Done when

- `cargo nextest run -p acquisition-pacing` passes with mixed worlds
  in the default batch, and seeds 0 to 99,999 hold
  (`SIM_SEEDS=100000 cargo test --release -p acquisition-pacing --test main every_seed`);
  the message gives the time and the excuse counts.
- The reached-state test fails when the generator is kept from two
  accounts on a mixed policy.
- With the fix taken out of the limiter alone, the default batch
  fails and names a seed; the message names it.
- Decision 9's comparison is in the message.
- Decision 7's row fails under the old `policy_state_key`.
- `cargo mutants -p acquisition-pacing` (the config's run) misses no
  mutant in the lines the step changed; the message gives the counts.
- No text the second find-first command prints says the old rule.
- The gate is green on the step's tree.

## Not in scope

- The ladder, and #601 (a route joining a lane after its closure).
- The interlock: `interlock-design.md`.
- An accountless send to a policy with an `Account` rule: kept as
  today, on the bare key.
- Any change to the wire's types, a frontend, or a ruling's text.
- Narrowing the items pacing-1 made `pub`.

## Rules

`TEMPLATE.md`. This machine runs as root: builds, tests and the gate
are run through the wrappers the launch names. One commit, not
pushed.

## Report

`TEMPLATE.md`, and: what the views now show for a mixed policy, as
the status row's text; anything the simulation found that this brief
did not foresee.
