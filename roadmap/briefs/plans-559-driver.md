# plans-559-driver — the live driver passes a cycle that skipped a fetch, by one arithmetic

Issue #559, its last work, revised after the brief's one cold review
(`roadmap/reviews/plans-559-driver-brief-c6ad8dc51.md`, its eight
findings each answered below). Builder: Opus. This text is whole; it
is built as two steps, cut after decision 4: the verifier's arithmetic
first, then the driver that asks it. The second step's close closes
#559 and pins C234.

## Goal

`tools/tracer-rung.sh`, the driver of the refresh loop's live run,
passes a cycle whose refresh ended done with fetches skipped (C231),
and stops on one send unaccounted for, more or fewer (C234). Today it
stops such a run though nothing was wrong on the wire: it wants every
request a done job, the sends equal to the ceiling and the ceiling's
halt in force, and `tools/tracer-verify.py` wants each cycle's journal
equal to its plan. The sends are judged by one function, in the
verifier, which the driver asks at each cycle's end and the bundle's
`verify.sh` asks again, so the two cannot disagree. The states are
counted from the job list, and the driver's one sentence says both in
the tool's words and names each fetch skipped. What bounds a cycle's
sending does not change.

## Inputs

- C234 (a cycle passes where every request and every send is
  accounted for; the stash route's opening HEAD is the one send beyond
  the skipped fetches' own that may be absent; the line names each
  fetch skipped), `decisions/network.md`: the ruling this builds.
- C231 (a moot job ends skipped, and its parent done), built at
  `ab81825ee`; C227 (the listing is asked before a send), where the
  skip is made; C223 (a route's first send is one HEAD). C38 (plans
  are binding: new facts spend an action).
- C228 (a session's live run: a driver bounds it). C218 (under a
  ceiling the first 429 or block meets it, and no daemon starts after
  one). C88 (the build decides its world). Invariants 1 to 3: the
  driver sends nothing itself and ends at a block or a 429, and none
  of that moves.
- `tools/tracer-rung.sh`, `tools/preflight.sh` (not edited),
  `tools/tracer-verify.py`, `tools/tracer-rung-breakers.sh`. No gate
  stage and no workflow runs the breakers or the verifier's self-test.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **The boundary: only the judgment of a cycle that ended changes.**
   Not edited: `tools/preflight.sh`; and in the driver every line that
   derives a ceiling (the plan's counts by kind, the probes, the
   planned POST), both `launch_daemon "$ceiling"` calls, the
   comparison in `within_bound`, and `SPENT`'s accumulation, which
   stays the sum of the ceilings: a skip gives nothing back to the
   run's bound. A 429, a block, a halt that is not the ceiling's and a
   line `first_stop` cannot judge stop the run as now. `within_bound`'s
   sentence changes its words alone: it says the earlier cycles
   reserved that many sends, where it says they were sent, which a
   skip makes false. *Why:* what may be sent is the daemon's to
   refuse, and what touches the live API is the owner's (C170, who
   decides). If the goal seems to need a ceiling moved, stop and say
   so.
2. **One arithmetic for the sends, in the verifier.** One function
   judges a cycle's journal against its row. With R requests, P
   probes, K planned POSTs, the ceiling C, S skipped and T planned
   stash fetches (tabs and substashes), it passes only where all of
   these hold: C equals K + P + R; the POSTs equal K; the GETs equal
   R − S; the GETs on the stash route equal T − S; the HEADs equal
   P − h; and each route's first send is its HEAD, as now. h is 1
   only where S is above 0, S equals T and the journal holds no HEAD
   on the stash route, and is 0 otherwise. So the sends equal
   C − S − h, and with nothing skipped this is today's check to the
   letter. `verify()` calls it for each cycle in place of its own
   comparison. *Why one function:* the first draft gave the driver an
   equality and the verifier a bound, and a row whose ceiling was one
   too high passed one and stopped the other. *Why T:* the deduction
   is allowed for the stash route's HEAD alone, and a count of GETs
   over all routes cannot tell a skipped fetch that was sent from
   another route's fetch that was not. *Why h:* `take` returns
   `Task::Judge` for an unjudged stash job before `prepare_send` and
   before `lanes.get`, where a token refresh, a route's opening HEAD
   or a GET would start, so where every stash fetch is skipped that
   HEAD goes only if one of them reached its send before the landing
   that dropped it. Only stash jobs are judged (`Entry::waiting`), and
   `judge_listed_job` is the state's one producer.
3. **A planned token POST that did not go stops the run.** Where every
   request of a cycle is a stash fetch and each is skipped at its
   first judgment, nothing of the cycle sends: no GET, no HEAD and,
   where the driver planned one, no POST. C234 names the HEAD and
   nothing else, so the function holds the POSTs equal to K, and that
   cycle stops. It is not a case GGG's facts make in a driver's run:
   the plan is compiled from the store the judgment reads, nothing
   lands between the two, and a listing in the cycle reaches
   `prepare_send` itself and sends the POST first. An edited plan or a
   store written from outside the run can make it. No pass is
   designed for it: a pass is the owner's to rule.
4. **The row.** A new row of `cycles.tsv` has nine fields: the seven
   of today with S and T before the quote, which stays last.
   `read_cycles` reads a seven-field row as today with S and T zero,
   and a six-field row as today (one POST) with S and T zero. No
   bundle is rewritten: a bundle verifies through its own copy of the
   verifier. The verifier's cycle line, its closing paragraph and its
   draft ledger row say the skipped where there were any, and say
   "exactly" of the plan less the skipped.
   The self-test pins the function, each case named in its output:
   - one stash fetch of several skipped, its GET absent: passes;
   - the same row with that GET present, a skipped fetch that was
     sent: fails;
   - nothing skipped and one GET short: fails;
   - every stash fetch skipped, no stash HEAD, another route sending:
     passes;
   - every stash fetch skipped, the stash HEAD present: passes;
   - some stash fetches skipped, not all, and no stash HEAD: fails;
   - every stash fetch skipped, the stash HEAD present and the other
     route's HEAD absent: fails;
   - a passing skipped cycle under a row whose ceiling is one too
     high: fails;
   - every request skipped and the planned POST unsent (decision 3):
     fails;
   - a six-field row reads one POST and nothing skipped.

   *(The cut: the first step ends here. The driver is unchanged by it
   and still stops at a skip, as today.)*

5. **The driver asks the function, and the daemon.** The verifier
   gains an entry that judges one cycle: the journal, the byte offset
   of the cycle's start, and the row, printing its cycle line. At each
   cycle's end the driver builds the row once, asks that entry, and
   appends that same row to `cycles.tsv` when the cycle passes.
   `check_rails` keeps what only the daemon can say: `rails.max_sends`
   equals the ceiling, unchanged; `rails.sends` equals the journaled
   sends; `rails.halted` begins `ceiling:` where they equal the
   ceiling and is empty where they are fewer. The login's call holds
   its count to 2, as now. *What goes:* the driver's own comparison of
   the sends with the ceiling.
6. **One judgment of states, read from the job list.** The driver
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
7. **The names.** Where the rows count a skipped child, the driver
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
8. **The words.** Per cycle, passing or stopping, one sentence:
   `cycle 2: 14 requests: 12 done, 2 skipped (Standard/gone,
   Standard/maps/m-gone), 0 failed, 0 cancelled; 13 sends under a
   ceiling of 15`. A stop adds what a pass needs: none failed, none
   cancelled, done plus skipped equal to the requests, every send
   accounted for. The run's last line gains `; N requests skipped,
   none sent` where any were. No new noun. It replaces "N of N
   applied; the daemon halted on its ceiling at M of M sends". The
   driver's header and the live-run skill's "The refresh loop" each
   say that a cycle that skipped ends under its ceiling with no halt,
   its line naming what it skipped, and the header lists
   `result-cN.json`.
9. **Proven against the mock, by the breakers, every case built.** The
   driver makes its own world and a store is seeded only through the
   store crate, so `apply_loop.rs`'s seeded world is out of a script's
   reach. A breaker stages the same judgment as that file's tests do:
   a drift that rewrites the plan's file before its apply, the quote
   removed. `drift` may take several pairs. Each a mock run:
   - skipped: in one cycle the fetch of `dump` names `gone`, in a
     later one that of `m001` names `m-gone`. The run passes; the two
     cycles' lines name `Standard/gone` and `Standard/maps/m-gone`,
     each one send under its ceiling.
   - every stash fetch skipped: in the cycle that fetches tabs and
     characters, every tab's fetch names a tab the listing does not.
     The run passes; that cycle's journal holds no HEAD on the stash
     route, its characters were fetched, and its sends are its ceiling
     less the skipped and one.
   - a ceiling one too high stops, in the skipping cycle and in a run
     that skipped nothing.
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
   - the existing failed apply (`--league NoSuchLeague`, refused before
     any job): its own words are in the bundle as now, and the stop
     says there are no states to count, with no `0 done`.
   - the existing bound case still finds `passes the run's bound of 3`.
   After every stop no later daemon starts. The breakers run the
   verifier's self-test too.

## Find first

Each command with the claim it establishes; the report gives the hits.

- What judges a cycle today (decisions 5, 6):
  `git grep -n -e check_rails -e 'applied' -e parent_id -e done_n -e fail_apply -- tools/tracer-rung.sh`
- What bounds a cycle's sending, left as it is (decision 1):
  `git grep -n -e launch_daemon -e 'ceiling=' -e 'probes=' -e 'posts=' -e SPENT -e within_bound -- tools/tracer-rung.sh`
- The verifier's relation, its two older row formats and its prose of
  exactness (decisions 2, 4):
  `git grep -n -e 'def read_cycles' -e 'len(fields)' -e 'ok = gets' -e 'plan exactly' -e 'sends == its plan' -e 'def self_test' -- tools/tracer-verify.py`
- Every reader of the row and caller of the verifier:
  `git grep -n -F -e 'cycles.tsv' -e 'tracer-verify.py' -- tools .claude/skills`
- A stash job is judged before its token is read and before its
  lane's step (decisions 2, 3):
  `git grep -n -e 'unjudged()' -e 'Task::Judge' -e 'prepare_send(' -e 'lanes.get(' -- crates/acquisition-daemon/src/daemon/dispatch.rs`
- Only stash jobs are judged, the state has one producer, and the
  ceiling counts in one place:
  `git grep -n -e 'unjudged: ' -e 'Outcome::Skipped' -e 'pub fn record' -- crates/acquisition-daemon/src/daemon/entry.rs crates/acquisition-daemon/src/daemon/kinds.rs crates/acquisition-daemon/src/rails.rs`
- The names' source, form and bound (decision 7):
  `git grep -n -e skipped_children -e 'Standard/gone' -- crates/acquisition-cli/tests/apply_loop.rs`
  and `git grep -n -e FAILED_CHILDREN_DETAILED -e 'pub fn target_of' -- crates/acquisition-verbs/src/jobs.rs crates/acquisition-protocol/src/job.rs`
- The plan edit that stages a 404, and the mock's tabs the cases name
  (decision 9):
  `git grep -n -e 'no-such-substash' -e 'shift_remove("quote")' -- crates/acquisition-cli/tests/apply_loop.rs`
  and `git grep -n -e MOCK_TABS -e '"dump"' -e '"maps"' -e '"m001"' -- crates/acquisition-daemon/src/mockggg.rs`
- How a case is staged, and the two existing cases this touches:
  `git grep -n -e drift -e NoSuchLeague -e 'passes the run' -- tools/tracer-rung-breakers.sh`

## Done when

With `P` the step's parent and `S` its last commit:

- `git diff --stat P S` names the driver, the verifier, the breakers
  and the live-run skill, and no crate and not `tools/preflight.sh`.
- `git diff -U0 P S -- tools/tracer-rung.sh | grep -E '^[-+].*(launch_daemon|within_bound "|ceiling=|probes=|logical=|posts=|lists=|stashes=|chars=|SPENT=|SPENT \+)'`
  prints nothing: the launches, the ceiling and its inputs, the
  bound's comparison and its accumulation stand.
- `python3 -I tools/tracer-verify.py --self-test` ends green with each
  of decision 4's cases among its lines, and the cases it had.
- `tools/tracer-rung-breakers.sh` ends "all held" with each of
  decision 9's cases among its lines; the commit message says it ran
  on `S`'s tree and that no live run was made.
- `tools/gate.sh` exits 0 on `S`'s tree.

## Not in scope

- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it. The changed driver's first live run,
  and its `RUN-LEDGER.md` row, are whoever makes it's, under the
  live-run skill, and no part of this work.
- A pass for decision 3's cycle, or for one that skipped more than
  the result names: each is the owner's.
- Rewriting a saved bundle or its `cycles.tsv`; `RUN-LEDGER.md`'s rows.
- Any crate: C231 is built. A need to change one stops the step.
- `tools/preflight.sh` and its breakers, `tools/persist-check.sh`,
  `tools/bucket-probe.py`.
- A mock knob, or a staging flag in the driver.
- A workflow or gate stage for these breakers: the gate's stages are
  the owner's. Raise it in the report.

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. The breakers and a
rehearsal build through the preflight and start mock daemons: no
daemon up, the `ACQ_*` knobs unset, never while the gate runs. Do not
push, write no close commit, and do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
