# plans-559-states — the live driver judges a cycle's requests by its jobs' states

Issue #559, the second of its last three steps, after
`plans-559-verify`; `plans-559-driver` follows and closes the issue.
Builder: Opus. It answers findings 3, 5 and 7 of
`roadmap/reviews/plans-559-driver-brief-c6ad8dc51.md`.

## Goal

`tools/tracer-rung.sh` judges a finished cycle's requests by its jobs'
states, counted once from the job list: none failed, none cancelled,
done plus skipped equal to the plan's requests. It says them in one
sentence, in the tool's words, each skipped fetch named. Today it
holds the count of done jobs equal to the requests. This step leaves
the sends as they are judged today, equal to the ceiling, so a cycle
that skipped a fetch (C231) still stops: at the rails now, under a
sentence that counts and names what it skipped. The last step has
such a cycle pass.

## Inputs

- C231 (a moot job ends skipped, and its parent done), built at
  `ab81825ee`. C38 (plans are binding: new facts spend an action).
- C234 (a cycle passes where every request and every send is
  accounted for, and the driver's line names each fetch skipped):
  this step builds its requests and its names, the last its sends.
- C228 (a session's live run: a driver bounds it). C88 (the build
  decides its world). Invariants 1 to 3: the driver sends nothing
  itself and ends at a block or a 429, and none of that moves.
- `tools/tracer-rung.sh`, `tools/tracer-rung-breakers.sh`.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **The boundary: how the requests are judged, and the words.** Not
   edited: `tools/preflight.sh`, `check_rails`, every line that
   derives a ceiling, both `launch_daemon "$ceiling"` calls,
   `within_bound` and `SPENT`. *Why:* what may be sent is the daemon's
   to refuse, and the live API is the owner's (C170, who decides); the
   sends' judgment moves in the last step, with the breakers that
   stage a passing skip.
2. **One judgment of states, read from the job list.** The driver
   saves `acq jobs --all --json` once, when the apply returns, and
   counts the rows under the newest parentless `apply` row by `state`.
   A cycle passes where the apply exited 0, that row is `done`, none
   failed, none cancelled, and done plus skipped equal
   `.plan.logical_requests`; anything else goes to `fail_apply`, the
   apply's own words kept. Where there is no such row, or the list
   cannot be read, the stop says there are no states to count and
   prints no count: a zero is a measurement. *What goes:* the done
   count held equal to the requests, and `fail_apply`'s second read of
   the list.
3. **The names.** Where the rows count a skipped child, the driver
   saves `acq result <the apply's job> --json` as `result-cN.json`,
   and each name is a `skipped_children[].target` as it stands
   (`Standard/gone`, `Standard/maps/m-gone`). That result details the
   first ten (`FAILED_CHILDREN_DETAILED`). A cycle whose result names
   fewer than its rows count skipped stops, saying how many it could
   name: C234 passes a cycle whose line names each. Whether such a
   cycle should pass is asked of the owner; no pass is designed here.
   *Why the result:* a row carries a kind and raw params, and the
   target's form is the protocol's (`target_of`); a second rendering
   in a script would be a second meaning.
4. **The words.** Per cycle, passing or stopping, one sentence:
   `cycle 2: 14 requests: 12 done, 2 skipped (Standard/gone,
   Standard/maps/m-gone), 0 failed, 0 cancelled; 13 sends under a
   ceiling of 15`. The sends are the journal's count. It is said
   before the rails are asked, so a stop at the rails stands under
   it. A stop on the states adds what a pass needs: none failed, none
   cancelled, done plus skipped equal to the requests. No new noun.
   It replaces "N of N applied; the daemon halted on its ceiling at M
   of M sends". The driver's header lists `result-cN.json`.
5. **Proven against the mock, by the breakers, every case built.** The
   driver makes its own world and a store is seeded only through the
   store crate, so `apply_loop.rs`'s seeded world is out of a script's
   reach. A breaker stages the same judgment as that file's tests do:
   a drift that rewrites the plan's file before its apply, the quote
   removed. Each a mock run:
   - failed: the fetch of `dump` edited into a substash of that plain
     tab, which the mock answers 404. The run stops there, its line
     saying `1 failed`.
   - cancelled: a loop beside the apply cancels its job once the job
     list holds it (`acq cancel` cascades to the children still
     waiting). The loop gives up after ten seconds and is ended and
     waited for when the apply returns, on every path. The run stops,
     its line counting one or more cancelled. Nobody has seen this
     work: spike it first, and if it cannot be made to hold, stop the
     step and report. It is not waived.
   - skipped: the fetch of `dump` names `gone`. That cycle's line says
     `1 skipped (Standard/gone)` and one send under its ceiling, and
     the run stops at the rails, which still want the ceiling.
   - the existing failed apply (`--league NoSuchLeague`, refused before
     any job): its own words are in the bundle as now, and the stop
     says there are no states to count, with no `0 done`.
   - the driver as it is passes, each cycle's line in the new form.
   After every stop no later daemon starts.

## Find first

Each command with the claim it establishes.

- What judges a cycle's requests today (decision 2):
  `git grep -n -e 'applied' -e parent_id -e done_n -e fail_apply -- tools/tracer-rung.sh`
- What judges and bounds its sends, left as it is (decision 1):
  `git grep -n -e check_rails -e launch_daemon -e 'ceiling=' -e SPENT -e within_bound -- tools/tracer-rung.sh`
- The names' source, form and bound (decision 3):
  `git grep -n -e skipped_children -e 'Standard/gone' -- crates/acquisition-cli/tests/apply_loop.rs`
  and `git grep -n -e FAILED_CHILDREN_DETAILED -e 'pub fn target_of' -- crates/acquisition-verbs/src/jobs.rs crates/acquisition-protocol/src/job.rs`
- The plan edit that stages a 404, and the mock's tabs the cases name
  (decision 5):
  `git grep -n -e 'no-such-substash' -e 'shift_remove("quote")' -- crates/acquisition-cli/tests/apply_loop.rs`
  and `git grep -n -e MOCK_TABS -e '"dump"' -- crates/acquisition-daemon/src/mockggg.rs`
- How a case is staged, and the existing case this touches:
  `git grep -n -e drift -e NoSuchLeague -- tools/tracer-rung-breakers.sh`

## Done when

With `P` the step's parent and `S` its last commit:

- `git diff --stat P S` names the driver and its breakers, and no
  other file.
- `git diff -U0 P S -- tools/tracer-rung.sh | grep -E '^[-+].*(launch_daemon|within_bound|ceiling=|probes=|logical=|posts=|lists=|stashes=|chars=|SPENT)'`
  prints nothing, and `check_rails`'s body is unchanged between `P`
  and `S`.
- `tools/tracer-rung-breakers.sh` ends "all held" with each of
  decision 5's cases among its lines; the commit message says it ran
  on `S`'s tree and that no live run was made.
- `tools/gate.sh` exits 0 on `S`'s tree.

## Not in scope

- A cycle that skipped passing: the last step. Here it stops.
- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it.
- A pass for a cycle that skipped more than the result names: the
  owner's.
- The verifier, `cycles.tsv`'s row, the live-run skill: the last step.
- Any crate, `tools/preflight.sh`, a mock knob, a staging flag.
- A workflow or gate stage for these breakers, which nothing runs but
  a hand: raise it in the report.

## Rules

`TEMPLATE.md`. One heavy job at a time: `free -g` before the gate, no
build while another runs. The breakers build and start mock daemons:
no daemon up, the `ACQ_*` knobs unset, never while the gate runs. Do
not push, write no close commit, do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
