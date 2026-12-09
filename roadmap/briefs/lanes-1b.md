# lanes-1b — The tripwire and the reset verb go; a driver stops by the journal

Builds #512: rulings 7 and 8 of `lanes-design.md` ("Inputs"). Its
driver's rule waits on #523 (decision 6).

## Goal

Only the send ceiling and the exit halt the daemon, for the lifetime;
GGG's answers make closures alone, and no knob, verb or file of a
person's undoes either. A live run's driver stops its daemon at the
first answer ruling 7 names, read from the journal while a verb runs.

## Inputs

- #512, its comment (stale sentences in its files), and findings 9,
  10 and 12 of `roadmap/reviews/lanes-1-brief-86fa862e6.md`.
- Held: invariants 1 to 5; C216 and C217 (the ladder, its file);
  C24 (a dead grant's mark); C133 (the exit); `Verdict::of`.
- CI at `d076c068e`, by the template's two commands: Gate (Linux)
  48407540061 and Gate (Windows) 48407540295, in progress at writing.

Drafts, in one commit before the code:

- C24: "The mark persists across restarts." in place of its sentence
  that names the tripwire.
- C25: from "its successor holds the queue" to "no halt": "and no
  halt outlives its lifetime: a halt is the send ceiling's or the
  exit's, and a closure (C216, the ladder) is a wait and no halt."
- C42: "The lifetime ceiling stands apart from it." C83's *Why:* says
  "the rails state" for "the tripwire's state". `GLOSSARY.md`'s rails:
  "the send ceiling".
- Each *Pinned:* follows its tests in the commit that moves them.

## Decisions

1. **The rails state holds the dead grants alone.** `tripped` joins
   `RETIRED_RAILS_FIELDS`, dropped unread. `verify_state` and
   `StateError` go: a file the daemon cannot read is logged at start,
   as the knobs' warnings are, and read as holding nothing (ruling
   6's rule for the closures' file). Its cost is one refresh of a dead
   grant, rejected and marked again (C24); `diagnose` says so.
2. **The knob.** `RailsConfig::from_env` reads `ACQ_TRIPWIRE` only to
   warn, in words of this kind: "ACQ_TRIPWIRE is set and arms nothing:
   no knob halts the daemon on an answer". That warning and its test
   in `tests/environment.rs` keep the knob's name, in capitals alone.
   Every unset, refuse or drop list loses it.
3. **The verb goes whole**, with no alias: the request, the client's
   arm, the CLI's verb and its offline path, the status's
   `tripwire_enabled`, the world lock's "a reset" among its holders,
   the MCP harness's `PERSONS`, the README's line and row, the
   references. The moved wire shapes are filed at the close, taken
   under delegation (C179, what reaches him).
4. **One word for a halt.** The ceiling's and the exit's names and
   words say halt or met, never trip (`announce_trip`,
   `take_unannounced_trip`, `ceiling_tripped`), so "trip" names nothing
   left. The queue's `trip_queue_failure` is another thing and stays.
5. **Each tripwire test retires** by C154's line (the retirement
   rule), held by the ceiling's test or the ladder's, or is restaged
   on `ACQ_MAX_SENDS` where it holds C25. A `REVIEW-CHECKLIST.md` row
   citing a retired test follows it, or retires under C182.
6. **The driver's stop.** `tools/preflight.sh` takes the one function
   that starts a driver's daemon (today `spawn_daemon` in each). It
   starts a watcher beside the daemon. A few times a second, the
   watcher reads the journal's finished lines from the lifetime's
   offset. At the first line the rule names, it writes the line and
   the reason to `$RUN_DIR/stop.txt` and sends SIGTERM to the daemon
   (C133's exit). `ACQ_NO_SPAWN=1` means the running verb cannot
   start another daemon: the verb fails, and the driver's failure path
   prints `stop.txt` first. A finished line that does not parse stops
   it, and a torn last line waits. `persist-check.sh` calls the start
   inside `$(...)`, so the watcher's output is redirected. A driver
   loses `ACQ_TRIPWIRE` in the commit that gives it the watcher.
   `bucket-probe.py` keeps its own stop (any non-2xx) and its ceiling
   check, and its start stops asking for `tripwire_enabled`.

   **Waiting on #523, the rule.** Under A, every landed non-2xx line
   gains `"block": true|false` where `shape` is written, from the
   choke point's `Verdict.block`. The rule is `status == 429 or block
   == true`, and a landed non-2xx line with no boolean `block` stops
   the run. The field joins the lists of the journal's fields (C153):
   `KEYS`, `journal_projection`'s table, and `heard_of_line`, which
   holds it equal to the verdict on every harness journal. Under B
   there is no field, and the rule is any status that is not 2xx. The
   step does not close until #523 is answered.
7. **What holds the stop** (finding 10): a case in
   `tools/preflight-breakers.sh`, which CI runs. It feeds the watcher
   a journal, with a `sleep` standing in for the daemon. Some rows
   stop it and leave the stand-in dead. Others leave it alive: a torn
   last line, a line before the offset, and under A a 403 or a 503
   with `block` false, and a send with no status. #287 stays out.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/daemon/tests/rails.rs crates/acquisition-store/src/world.rs crates/acquisition-cli/src/run.rs tools/preflight.sh`.
- The enumeration under "Done when", run first: every surface. Report
  its hits by file.
- `python3 -I tools/bothy.py show C24` and `show C25`: the tests
  each *Pinned:* names, which this step moves.
- `grep -n 'rails.rs' .cargo/mutants.toml`, and `tools/arch-check.sh`'s
  check 16 (C200, an excluded mutant's line): lines that move.
- `git grep -n -E '\bKEYS\b|journal_projection|heard_of_line' -- crates/acquisition-daemon/src`.

## Done when

- The drafts stand in a commit before the code.
- A daemon started with `ACQ_TRIPWIRE=1` logs the warning and halts
  on no answer. One started over a rails state holding `tripped` sends,
  and its dead grant stays dead. One over a state it cannot read logs
  and starts.
- The wire table has no `reset_tripwire` and no `tripwire_enabled`.
- `git grep -n '"$ACQD"' -- tools/tracer-rung.sh tools/persist-check.sh`
  prints nothing, and `tools/preflight-breakers.sh` and
  `python3 -I tools/bucket-probe.py selftest` exit 0.
- The live-run skill's "The rails" and "If something trips" say the
  driver's stop and the closures, and no wait before a reset.
- This prints nothing (the knob's name alone stays, in the warning
  and its test):

  ```sh
  X=(. ':!audits' ':!roadmap' ':!docs' ':!*LEDGER.md' ':!HISTORY.md' ':!crates/acquisition-search' ':!crates/acquisition-plan' ':!crates/acquisition-store/src/lib.rs' ':!crates/acquisition-store/unit/tests/lib.rs' ':!crates/acquisition-cli/src/store_cmd.rs')
  { git grep -n -E '[Tt]ripwire|(^|[^_])TRIPWIRE|verify_state|StateError|reset_rails|\.reset\(\)|_resets?(_|\b)|(^|[^a-z])([Aa]|[Tt]he|[Nn]o|any|offline|online|its) reset\b|halt reset' -- "${X[@]}"
    git grep -n -E '(^|[^A-Za-z"_-])[Tt]rip\b|(^|[^A-Za-z"])tripped\b|_trip(_|\b)' -- "${X[@]}" ':!crates/acquisition-daemon/src/daemon/queue.rs' ':!crates/acquisition-daemon/src/daemon/tests/queue.rs'
    git grep -n ACQ_TRIPWIRE -- "${X[@]}" ':!crates/acquisition-daemon/src/rails.rs' ':!crates/acquisition-daemon/tests/environment.rs'
  } | grep -v -E 'round.trip|trip.s .assertion|concurrency the tripwire|never_reset_the_revision|error_not_a_reset|reset and two answers of 409|cut its body: a reset'
  ```

  Each exclusion is another thing: the store's drift tripwire, the
  queue's sticky failure, a round trip, a connection's reset, a
  browser's.
- The gate is green on the step's tree.

## Not in scope

- #287 (persist-check's rehearsal); a mock that serves a block.
- The ceiling, which stays in memory as it is; the journal's other
  fields; rules 1 to 3, 5 to 7 (steps 2 and 3).
- Records (`audits/`, `roadmap/`, the ledgers, `docs/`) stay as written.

## Rules

`TEMPLATE.md`.

## Report

`TEMPLATE.md`.
