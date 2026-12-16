# plans-559-driver — the live driver passes a cycle whose refresh skipped a fetch, and says the arithmetic

Issue #559, its second and last step. Builder: Opus. Its close closes
#559 and takes it off the road; the session writes the close.

## Goal

`tools/tracer-rung.sh`, the driver that bounds a session's live run of
the refresh loop, judges a finished cycle by its jobs' states: none
failed, none cancelled, done plus skipped equal to the plan's requests.
Today it stops a run whose refresh ended done with a fetch skipped
(C231), though nothing was wrong on the wire: it wants every request a
done job, the sends equal to the ceiling, and the ceiling's halt in
force, and `tools/tracer-verify.py` wants each cycle's journal equal
to its plan. A skipped fetch sends nothing, so such a cycle ends under
its ceiling with no halt. This step changes how a cycle that ended is
judged and never what bounds its sending, and the verdict an agent
reads says the arithmetic in the tool's words.

## Inputs

- C231 (a job the stored facts made moot ends skipped, and its parent
  ends done), `decisions/daemon.md`: built at `ab81825ee`. C227 (the
  listing is asked before a send): where the skip is made.
- C38 (plans are binding: new facts spend an action, never refuse the
  plan), `AGENTS.md`.
- C234 (the owner's ruling on #587, which this step builds: a cycle
  that skipped passes by exact arithmetic, and its line names each
  fetch skipped), `decisions/network.md`.
- C228 (a session's live run: a driver bounds it) and C189 (what a live
  run is), `decisions/process.md`. C218 (under a ceiling, the first 429
  or block meets it, and a driver starts no daemon after one) and C25
  (a halt is the ceiling's or the exit's), `decisions/network.md`. C88
  (the build decides its world).
- Invariants 1 to 3 as they bear on a driver: it sends nothing itself
  and starts every daemon under a ceiling; the daemon's count and its
  journal are what it reads; a block or a 429 ends the run. None of
  that moves here.
- `tools/tracer-rung.sh` whole, `tools/preflight.sh` (the launcher and
  the stop, which this step does not edit), `tools/tracer-verify.py`,
  `tools/tracer-rung-breakers.sh`. No gate stage and no workflow runs
  the last two: they are run by hand.
- No ruling is owed first: the driver's relation is its header's
  comment, and no registry entry holds it.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **The boundary: only the judgment of a cycle that ended changes.**
   Not edited: `tools/preflight.sh` (`launch_daemon`, `ceiling_ok`,
   `first_stop`, `end_lifetime`, `refuse_queue`); and in the driver the
   ceiling's derivation (one HEAD per route, one GET per request, the
   planned token POST), both `launch_daemon "$ceiling"` calls,
   `within_bound`, and `SPENT`, which stays the sum of the ceilings: a
   skip gives nothing back to the run's stated bound. A 429, a block,
   a halt that is not the ceiling's, and a line `first_stop` cannot
   judge stop the run as now. *Why:* what may be sent is the daemon's
   to refuse (`ACQ_MAX_SENDS`, counted in `rails.rs`'s `record`), and
   anything that touches the live API is the owner's (C170, who
   decides). *Rules out:* a ceiling lowered or raised for an expected
   skip, a bound counted in sends made, a driver flag. If the goal
   seems to need one of these, stop and say so.
2. **One judgment of states, read from the job list.** The driver
   saves `acq jobs --all --json` once, as soon as the apply returns,
   and counts the rows under the newest parentless `apply` row by
   `state`. A cycle passes where the apply exited 0, that row is
   `done`, none failed, none cancelled, and done plus skipped equal
   `.plan.logical_requests`. Anything else goes to `fail_apply` as
   now, the apply's own words first where it exited non-zero. *Why
   the rows:* each is a child's own state in one shape, where the
   result's tally sits at `payload.children` on success and `children`
   on failure. *What goes:* the count of done children held equal to
   the requests, and `fail_apply`'s second read of the list.
3. **The sends against the ceiling.** Today `check_rails` wants the
   daemon's `rails.max_sends`, its `rails.sends` and the journaled
   sends each equal to the ceiling, and `rails.halted` to begin
   `ceiling:`. Now it also takes the cycle's skipped count, S:
   `max_sends` equals the ceiling, unchanged; `rails.sends` equals the
   journaled sends, and both equal the ceiling less S, or one fewer
   than that only where S is above 0 and equals the plan's stash
   fetches (tabs and substashes together); `rails.halted` begins
   `ceiling:` where the sends equal the ceiling and is empty where
   they are fewer. With S at 0 this is today's check, to the letter;
   the login's call passes 0. *Why it admits no run that sent more
   than it was allowed:* the right side is never above the ceiling,
   the ceiling is still what the daemon was started under and refuses
   past, and S is counted from the daemon's own rows. *Why one fewer:*
   the dispatcher's `take` judges a stash job before `lanes.get`,
   where a send or its route's opening HEAD starts, so where every
   stash fetch is skipped the stash route's HEAD goes only if one
   reached its send before the listing landed. Only stash fetches are
   skipped (`judge_listed_job`, the state's one producer). Read both
   before building.
4. **The verifier reads the skipped from the cycle's row.**
   `cycles.tsv` gains a `skipped` column, an older bundle's row read
   as 0. Per cycle: GETs equal requests less skipped, POSTs as
   planned, HEADs equal the probes where nothing was skipped and at
   most the probes otherwise (the rule that a route's first send is
   its HEAD holds the rest), and the sends at most the ceiling less
   skipped. Its cycle line, its closing paragraph and its draft ledger
   row say the skipped where there were any. Its self-test gains: a
   skipped request and one GET fewer passes; a skipped request that
   was sent fails; one GET short with nothing skipped fails.
5. **The words.** Per cycle, passing or stopping, one sentence:
   `cycle 2: 14 requests: 12 done, 2 skipped, 0 failed, 0 cancelled;
   13 sends under a ceiling of 15`. A stop adds what a pass needs:
   `none failed, none cancelled, done plus skipped equal to the
   requests`. The run's last line is as now, and where the run skipped
   anything it ends `; N requests skipped, none sent`. After a count of skipped above 0 the line names each, in brackets,
   as its row names it (`2 skipped (stash gone, stash m-gone)`): a
   fetch skipped wrongly would pass on the counts, and the names are
   what a reader checks (C234). No new noun:
   requests, done, skipped, failed, cancelled, sends, ceiling. It
   replaces "N of N applied; the daemon halted on its ceiling at M of
   M sends". The driver's header and the live-run skill's "The refresh
   loop" each gain one sentence: a cycle that skipped ends under its
   ceiling with no halt, and its line counts what it skipped.
6. **Proven against the mock, by the breakers.** The driver makes its
   own scratch world and logs in itself, and a store is seeded only
   through the store crate, so the seeded world of `apply_loop.rs` is
   out of a script's reach. A breaker stages the same judgment the way
   that file's tests stage theirs, by an edit to the saved plan: a
   drift that rewrites the plan's file between its quote and its
   apply, the quote removed. `drift` may take more than one pair. The
   cases, each a mock run:
   - skipped: in one cycle the fetch of `dump` names `gone`, in a
     later one the fetch of `m001` names `m-gone`. The run passes, and
     each of the two cycles' lines says `1 skipped` and one send fewer
     than its ceiling, with no halt in that daemon's saved status.
   - the same run with the ceiling one too high stops: the relation
     is an equality.
   - nothing skipped and the ceiling one too high stops, naming a
     ceiling not reached: today's check stands.
   - failed: the fetch of `dump` edited into a substash of that plain
     tab, which the mock answers 404. The run stops at that cycle, its
     line says `1 failed`, and no later daemon starts.
   - cancelled: beside the apply, a loop cancels the apply's job as
     soon as the job list holds it (`acq cancel` cascades to the
     children still waiting). The run stops, its line counts at least
     one cancelled, and no later daemon starts. Spike this case first:
     nobody has seen it work. If it does not hold ten runs in a row,
     report it and build the rest.
   The breakers also run the verifier's self-test, so one command
   proves the step.

## Find first

- `git grep -n -e check_rails -e done_n -e fail_apply -e 'ceiling=' -e launch_daemon -e SPENT -e within_bound -- tools/tracer-rung.sh`:
  what judges a cycle, and what bounds one, which is not edited.
- `git grep -n -e logical -e ceiling -e 'def read_cycles' -e 'def self_test' -- tools/tracer-verify.py`:
  the verifier's relation, its row reader and its cases.
- `git grep -n -e tracer-rung -e tracer-verify -e 'cycles.tsv' -- . ':!RUN-LEDGER.md' ':!roadmap' ':!audits' ':!HISTORY.md'`:
  every reader of the driver's words and its bundle.
- `git grep -n -e 'fn take' -e 'fn judge_listed_job' -e 'fn record' -e 'fn ceiling_met' -- crates/acquisition-daemon/src`:
  decision 3's reasons, read in the code.
- `git grep -n -e 'no-such-substash' -e 'fn a_world_whose_saved_plan' -e 'shift_remove("quote")' -- crates/acquisition-cli/tests/apply_loop.rs`:
  the plan edits the tests stage a real 404 with, and the names the
  skipped case borrows.
- `git grep -n -e 'drift' -e 'run ' tools/tracer-rung-breakers.sh`:
  how a case is staged and read.

## Done when

- The commit changes `tools/tracer-rung.sh`, `tools/tracer-verify.py`,
  `tools/tracer-rung-breakers.sh` and the live-run skill, and no crate
  and not `tools/preflight.sh`.
- `git diff -U0 <the step's parent> -- tools/tracer-rung.sh | grep -E '^[-+].*(launch_daemon|ceiling=|SPENT|within_bound)'`
  prints nothing.
- `check_rails` holds decision 3's relation and no other, and with
  nothing skipped refuses what it refuses today.
- `python3 -I tools/tracer-verify.py --self-test` ends green with
  decision 4's three cases among its lines.
- `tools/tracer-rung-breakers.sh` ends "all held" with decision 6's
  cases among its lines, its earlier cases unchanged; the commit
  message says it was run on the commit's tree, and names any case
  not built and why.
- The commit message says no live run was made.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it. The first live run of the changed
  driver is made under the live-run skill by whoever makes it, who
  writes its `RUN-LEDGER.md` row; it is no part of this step.
- `tools/preflight.sh` and its breakers, `tools/persist-check.sh`,
  `tools/bucket-probe.py`.
- Any crate: C231 is built. A need to change one stops the step.
- A seeded store for the driver, a mock knob, a staging flag.
- A workflow or a gate stage that runs these breakers or the
  self-test: the gate's stages are the owner's. Raise it in the
  report.
- `RUN-LEDGER.md`'s rows, which stay as written.
- `within_bound`'s sentence, which says "already sent" of ceilings:
  after a skip it overstates, the safe way.

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. The breakers and a
rehearsal build through the preflight and start mock daemons: run them
with no daemon up, the `ACQ_*` knobs unset, and never while the gate
runs. Do not push, write no close commit, and do not touch
`roadmap/README.md`.

## Report

`TEMPLATE.md`.
