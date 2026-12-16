# plans-559-driver — the live driver passes a cycle that skipped a fetch

Issue #559, its last step, after `plans-559-verify` and
`plans-559-states`. Builder: Opus. Its close closes #559 and pins
C234. It answers findings 1, 4 and 6 of
`roadmap/reviews/plans-559-driver-brief-c6ad8dc51.md`.

## Goal

`tools/tracer-rung.sh` passes a cycle whose refresh ended done with
fetches skipped (C231), and stops on one send unaccounted for, more or
fewer (C234). After those steps it counts and names what a cycle
skipped and then stops it at the rails, which want the sends
equal to the ceiling and the ceiling's halt in force. Now it asks the
verifier's function about the sends, the one a saved bundle's
`verify.sh` asks again, so the two cannot disagree, and asks the
daemon only what the daemon alone can say. What bounds a cycle's
sending does not change.

## Inputs

- `roadmap/briefs/plans-559-verify.md`: the function, its arithmetic
  and its nine-field row, built. `roadmap/briefs/plans-559-states.md`:
  the states' judgment, the names and the sentence, built.
- C234 (every request and every send accounted for; a cycle that
  skipped ends under its ceiling with no halt; the ceiling is derived
  as before).
- C228 (a session's live run: a driver bounds it). C218 (under a
  ceiling the first 429 or block meets it, and no daemon starts after
  one). C25 (a halt is the ceiling's or the exit's). C88 (the build
  decides its world). Invariants 1 to 3: the driver sends nothing
  itself and ends at a block or a 429, and none of that moves.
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
2. **The driver asks the function, and the daemon.** The verifier
   gains an entry that judges one cycle: the journal, the byte offset
   of the cycle's start, and the row, printing its cycle line. At each
   cycle's end the driver builds the row once, with the skipped count
   and the plan's stash fetches, asks that entry, and appends that
   same row to `cycles.tsv` when the cycle passes. `check_rails` keeps
   what only the daemon can say: `rails.max_sends` equals the ceiling,
   unchanged; `rails.sends` equals the journaled sends; `rails.halted`
   begins `ceiling:` where they equal the ceiling and is empty where
   they are fewer. The login's call holds its count to 2, as now.
   *Why no run that sent more passes:* the function holds the sends
   to the ceiling less the skipped, the daemon is still started under
   that ceiling and refuses past it, and the skipped are counted from
   the daemon's own rows. *What goes:* the driver's own comparison of
   the sends with the ceiling.
3. **The words.** A stop adds that every send must be accounted for.
   The run's last line gains `; N requests skipped, none sent` where
   any were. The driver's header and the live-run skill's "The refresh
   loop" each say that a cycle that skipped ends under its ceiling
   with no halt, its line naming what it skipped.
4. **Proven against the mock, by the breakers, every case built.** The
   staging is `plans-559-states`'s: a drift that rewrites the plan's
   file before its apply. `drift` may take several pairs. Each a mock
   run:
   - skipped: in one cycle the fetch of `dump` names `gone`, in a
     later one that of `m001` names `m-gone`. The run passes; the two
     cycles' lines name `Standard/gone` and `Standard/maps/m-gone`,
     each one send under its ceiling, and neither daemon's saved
     status holds a halt.
   - every stash fetch skipped: in the cycle that fetches tabs and
     characters, every tab's fetch names a tab the listing does not.
     The run passes; that cycle's journal holds no HEAD on the stash
     route, its characters were fetched, and its sends are its ceiling
     less the skipped and one.
   - a ceiling one too high stops, in the skipping cycle and in a run
     that skipped nothing.
   - the existing bound case still finds `passes the run's bound of 3`.
   That step's case of a skip that stops at the rails goes: the
   commit message says `retired` it and names the first case above as
   what holds it (C154, the retirement rule). After every stop no
   later daemon starts. The breakers run the verifier's self-test too.

## Find first

Each command with the claim it establishes.

- What judges a cycle's sends today (decision 2):
  `git grep -n -e check_rails -e sends_since -e 'CYCLE_ROWS' -- tools/tracer-rung.sh`
- What bounds a cycle's sending, left as it is (decision 1):
  `git grep -n -e launch_daemon -e 'ceiling=' -e 'probes=' -e 'posts=' -e 'stashes=' -e SPENT -e within_bound -- tools/tracer-rung.sh`
- The function, the row's reader and how the verifier is entered
  (decision 2):
  `git grep -n -e 'def read_cycles' -e 'def verify' -e 'sys.argv' -- tools/tracer-verify.py`
- Every reader of the row and caller of the verifier:
  `git grep -n -F -e 'cycles.tsv' -e 'tracer-verify.py' -- tools .claude/skills`
- The mock's tabs the cases name (decision 4):
  `git grep -n -e MOCK_TABS -e '"dump"' -e '"maps"' -e '"m001"' -- crates/acquisition-daemon/src/mockggg.rs`
- How a case is staged, and the cases this touches:
  `git grep -n -e drift -e 'passes the run' -e 'skipped' -- tools/tracer-rung-breakers.sh`

## Done when

With `P` the step's parent and `S` its last commit:

- `git diff --stat P S` names the driver, the verifier, the breakers
  and the live-run skill, and no crate and not `tools/preflight.sh`.
- `git diff -U0 P S -- tools/tracer-rung.sh | grep -E '^[-+].*(launch_daemon|within_bound "|ceiling=|probes=|logical=|posts=|lists=|stashes=|chars=|SPENT=|SPENT \+)'`
  prints nothing: the launches, the ceiling and its inputs, the
  bound's comparison and its accumulation stand.
- The verifier's diff adds the entry and changes no case's verdict:
  `python3 -I tools/tracer-verify.py --self-test` ends green.
- `tools/tracer-rung-breakers.sh` ends "all held" with each of
  decision 4's cases among its lines and the earlier steps' others;
  the commit message says it ran on `S`'s tree and that no live run
  was made.
- `tools/gate.sh` exits 0 on `S`'s tree.

## Not in scope

- Any live run. The driver without `--mock` names the real provider:
  the builder never starts it. The changed driver's first live run,
  and its `RUN-LEDGER.md` row, are whoever makes it's, under the
  live-run skill, and no part of this step.
- The function's arithmetic and the row's form: built, not reopened.
- A pass for a cycle whose planned POST did not go, or whose result
  names fewer fetches than it skipped: each stops, and is the owner's.
- Rewriting a saved bundle or its `cycles.tsv`; `RUN-LEDGER.md`'s rows.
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
