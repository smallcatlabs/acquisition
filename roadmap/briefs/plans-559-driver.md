# plans-559-driver — the live driver judges a cycle by its jobs' states

Issue #559, its second and last step. Builder: Opus. The session's
close closes #559 and pins C234.

## Goal

`tools/tracer-rung.sh`, the driver of the refresh loop's live run,
judges a finished cycle by its jobs' states: none failed, none
cancelled, done plus skipped equal to the plan's requests. Today it
stops a run whose refresh ended done with a fetch skipped
(C231): it wants every request a done job, the sends equal to the
ceiling and the ceiling's halt in force, and `tools/tracer-verify.py`
wants each cycle's journal equal to its plan. A skipped fetch sends
nothing, so such a cycle ends under its ceiling with no halt. This
step changes how a cycle that ended is judged, never what bounds its
sending.

## Inputs

- C231 (a moot job ends skipped, and its parent done), built at
  `ab81825ee`; C227 (the listing is asked before a send), where the
  skip is made. C38 (plans are binding: new facts spend an action).
- C234 (the owner's ruling on #587, which this step builds: a cycle
  that skipped passes by exact arithmetic, each skipped fetch named).
- C228 (a session's live run: a driver bounds it). C218 (under a
  ceiling the first 429 or block meets it, and no daemon starts after
  one). Invariants 1 to 3: the
  driver sends nothing itself and ends at a block or a 429, and none
  of that moves.
- `tools/tracer-rung.sh`, `tools/preflight.sh` (not edited),
  `tools/tracer-verify.py`, `tools/tracer-rung-breakers.sh`.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **The boundary: only the judgment of a cycle that ended changes.**
   Not edited: `tools/preflight.sh`; in the driver, the ceiling's
   derivation, both `launch_daemon "$ceiling"` calls, `within_bound`,
   and `SPENT`, which stays the sum of the ceilings: a skip gives
   nothing back to the run's bound. A 429, a block, a halt that is not
   the ceiling's and a line `first_stop` cannot judge stop the run as
   now. *Why:* what may be sent is the daemon's to refuse, and what
   touches the live API is the owner's (C170, who decides). If the
   goal seems to need a ceiling moved, stop and say so.
2. **One judgment of states, read from the job list.** The driver
   saves `acq jobs --all --json` once, when the apply returns, and
   counts the rows under the newest parentless `apply` row by `state`.
   A cycle passes where the apply exited 0, that row is `done`, none
   failed, none cancelled, and done plus skipped equal
   `.plan.logical_requests`; anything else goes to `fail_apply`.
   *What goes:* the done count held equal to the requests, and
   `fail_apply`'s second read of the list.
3. **The sends against the ceiling (C234).** `check_rails` takes the
   cycle's skipped count, S: `max_sends` equals the ceiling,
   unchanged; `rails.sends` equals the journaled sends, and both equal
   the ceiling less S, or one fewer only where S is above 0 and equals
   the plan's stash fetches (tabs and substashes); `rails.halted`
   begins `ceiling:` where the sends equal the ceiling and is empty
   where they are fewer. With S at 0 this is today's check to the
   letter. *Why no run that sent more passes:* the right side is never
   above the ceiling, the daemon still starts under it and refuses
   past it, and S is counted from the daemon's own rows. *Why one
   fewer:* `take` judges a stash job before `lanes.get`, where a
   send or its route's opening HEAD starts, so where every stash fetch
   is skipped that HEAD goes only if one reached its send first. Only
   stash fetches are skipped (`judge_listed_job`).
4. **The verifier reads the skipped from the cycle's row.**
   `cycles.tsv` gains a `skipped` column, an older row read as 0. Per
   cycle: GETs equal requests less skipped, POSTs as planned, HEADs
   equal the probes where nothing was skipped and at most the probes
   otherwise (a route's first send being its HEAD holds the rest),
   sends at most the ceiling less skipped. Its lines and draft ledger
   row say the skipped. Its self-test gains: a skipped request and one
   GET fewer passes; a skipped request that was sent fails; one GET
   short with nothing skipped fails.
5. **The words.** Per cycle, passing or stopping, one sentence:
   `cycle 2: 14 requests: 12 done, 2 skipped, 0 failed, 0 cancelled;
   13 sends under a ceiling of 15`. A count of skipped above 0 is
   followed by each one's name as its row gives it (`2 skipped (stash
   gone, stash m-gone)`): a fetch skipped wrongly passes on the
   counts, and the names are what a reader checks. A stop adds what a
   pass needs. The
   run's last line gains `; N requests skipped, none sent` where any
   were. No new noun. The driver's header and the live-run skill's
   "The refresh loop" each say a cycle that skipped ends under its
   ceiling, with no halt.
6. **Proven against the mock, by the breakers.** The driver makes its
   own world and a store is seeded only through the store crate, so
   `apply_loop.rs`'s seeded world is out of a script's reach. A
   breaker stages the same judgment as that file's tests do: a drift
   that rewrites the plan's file before its apply, the quote removed.
   `drift` may take several pairs. Each a mock run:
   - skipped: in one cycle the fetch of `dump` names `gone`, in a
     later one that of `m001` names `m-gone`. The run passes; each
     cycle's line says `1 skipped` and one send under its ceiling.
   - the same, the skipping cycle's ceiling one too high, stops; so
     does a run that skipped nothing, naming a ceiling not reached.
   - failed: the fetch of `dump` edited into a substash of that plain
     tab, answered 404. The run stops there, saying `1 failed`.
   - cancelled: a loop beside the apply cancels its job once the job
     list holds it (`acq cancel` cascades). The run stops, counting
     one or more cancelled. Spike it first: it is unseen.
   After a stop no later daemon starts. The breakers run the
   verifier's self-test too.

## Find first

- `git grep -n -e check_rails -e done_n -e 'ceiling=' -e launch_daemon -e SPENT -e within_bound -- tools/tracer-rung.sh`
- `git grep -n -e logical -e 'def read_cycles' -e 'def self_test' -- tools/tracer-verify.py`
- `git grep -n -e tracer-rung -e tracer-verify -e 'cycles.tsv' -- . ':!RUN-LEDGER.md' ':!roadmap' ':!audits'`
- `git grep -n -e 'fn take' -e 'fn judge_listed_job' -e 'fn record' -- crates/acquisition-daemon/src`
- `git grep -n -e 'no-such-substash' -e 'shift_remove("quote")' -e drift -- crates/acquisition-cli/tests/apply_loop.rs tools/tracer-rung-breakers.sh`

## Done when

- The commit changes the driver, the verifier, the breakers and the
  live-run skill, and no crate and not `tools/preflight.sh`.
- `git diff -U0 <the step's parent> -- tools/tracer-rung.sh | grep -E '^[-+].*(launch_daemon|ceiling=|SPENT|within_bound)'`
  prints nothing.
- `python3 -I tools/tracer-verify.py --self-test` ends green with
  decision 4's cases.
- `tools/tracer-rung-breakers.sh` ends "all held" with decision 6's
  cases, its earlier ones unchanged; the commit message says it ran
  on the commit's tree, names any case not built, and says no live
  run was made.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it. The changed driver's first live run,
  and its `RUN-LEDGER.md` row, are whoever makes it's, under the
  live-run skill, and no part of this step.
- Any crate: C231 is built. A need to change one stops the step.
- A mock knob, or a staging flag in the driver.
- A workflow or gate stage for these breakers: raise it in the report.

## Rules

`TEMPLATE.md`. One heavy job at a time: `free -g` before the gate. The
breakers build and start mock daemons: no daemon up, `ACQ_*` unset,
never while the gate runs. Do not push, write no close commit, and do
not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
