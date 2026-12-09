# lanes-1b — The tripwire and the reset verb go

Builds #512: rulings 7 and 8 of `lanes-design.md` ("Inputs"), but
for the driver's stop, which is #524 and waits on #523.

## Goal

Only the send ceiling and the exit halt the daemon, for the lifetime.
GGG's answers make closures alone, and no knob or verb undoes either.

## Inputs

- #512, its comment, and the review of this brief
  (`roadmap/reviews/lanes-1b-brief-267798bd8.md`).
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
   `RETIRED_RAILS_FIELDS`, dropped unread. The strict read at a start
   (`verify_state`) stays, for C24's mark must not vanish with a file
   nobody can read. Its remedy and `diagnose`'s say to remove the file
   by hand with no daemon running: its dead-grant marks go with it, and
   each such account's next refresh is rejected and marked again.
2. **The knob.** `RailsConfig::from_env` reads `ACQ_TRIPWIRE` only to
   warn, in words of this kind: "ACQ_TRIPWIRE is set and arms nothing:
   no knob halts the daemon on an answer". That warning and its test
   in `tests/environment.rs` keep the knob's name, in capitals alone.
   Every unset, refuse or drop list loses it.
3. **The verb goes whole**, with no alias: the request, the client's
   arm, the CLI's verb and its offline path, the status's
   `tripwire_enabled`, the world lock's "a reset" among its holders,
   the README's line and row, the references. The MCP harness's
   `PERSONS` loses the reset's entry alone. The moved wire shapes are
   filed at the close, taken under delegation (C179, what reaches
   him).
4. **No word says a person clears a halt.** The web plan's quote and
   the jobs page say the ceiling's halt ends with the lifetime, its
   golden staged on the ceiling. The ceiling's and the exit's names
   and words say halt or met, never trip (`announce_trip`,
   `take_unannounced_trip`, `ceiling_tripped`), so "trip" names nothing
   left. The queue's `trip_queue_failure` is another thing and stays.
5. **Each tripwire test retires by property** (C154, the retirement
   rule): each of its assertions that outlives the tripwire, such as a
   job's failure kind or its error naming no page, keeps a holder in
   the gate, named in the line; one that holds C25 is restaged on
   `ACQ_MAX_SENDS`. A `REVIEW-CHECKLIST.md` row citing a retired test
   follows it, or retires under C182.
6. **`bucket-probe.py`** keeps its stop on any answer that is not a
   2xx and its ceiling check. Its start stops asking for
   `tripwire_enabled` and its environment loses the knob.
7. **Waiting on #523: the drivers' stop is #524.** The shell drivers
   and the live-run skill's rules are its. This step adds one sentence
   to the skill's "The rails": no live run until #524 lands, for until
   then a driver runs under its ceiling alone.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-daemon/src/rails.rs crates/acquisition-daemon/src/daemon/tests/rails.rs crates/acquisition-store/src/world.rs crates/acquisition-cli/src/run.rs crates/acquisition-cli/src/web/page.rs`.
- The enumeration under "Done when", run first: every surface. Report
  its hits by file.
- `python3 -I tools/bothy.py show C24` and `show C25`: the tests
  each *Pinned:* names, which this step moves.
- `.cargo/mutants.toml`'s `exclude_re` block, read against each file
  the step edits; `tools/arch-check.sh`'s check 16 (C200, an excluded
  mutant's line) fails on one that moved.

## Done when

- The drafts stand in a commit before the code.
- A daemon started with `ACQ_TRIPWIRE=1` logs the warning and halts
  on no answer. One started over a rails state holding `tripped` sends,
  and its dead grant stays dead. One over a state it cannot read
  refuses, naming the file and what removing it loses.
- The wire table has no `reset_tripwire` and no `tripwire_enabled`.
- `python3 -I tools/bucket-probe.py selftest` exits 0.
- This prints nothing. The knob's name alone stays, in the warning and
  its test, and #524's files are its own:

  ```sh
  X=(. ':!audits' ':!roadmap' ':!docs' ':!*LEDGER.md' ':!HISTORY.md' ':!crates/acquisition-search' ':!crates/acquisition-plan' ':!crates/acquisition-store/src/lib.rs' ':!crates/acquisition-store/unit/tests/lib.rs' ':!crates/acquisition-cli/src/store_cmd.rs' ':!tools/tracer-rung.sh' ':!tools/persist-check.sh' ':!.claude/skills/live-run')
  { git grep -n -E '[Tt]ripwire|(^|[^_])TRIPWIRE|[Pp]erson clears|reset_rails|\.reset\(\)|_resets?(_|\b)|(^|[^a-z])([Aa]|[Tt]he|[Nn]o|any|offline|online|its) reset\b|halt reset' -- "${X[@]}"
    git grep -n -E '(^|[^A-Za-z"_-])[Tt]rip\b|(^|[^A-Za-z"])tripped\b|_trip(_|\b)' -- "${X[@]}" ':!crates/acquisition-daemon/src/daemon/queue.rs' ':!crates/acquisition-daemon/src/daemon/tests/queue.rs'
    git grep -n ACQ_TRIPWIRE -- "${X[@]}" ':!crates/acquisition-daemon/src/rails.rs' ':!crates/acquisition-daemon/tests/environment.rs'
  } | grep -v -E 'round.trip|trip.s .assertion|concurrency the tripwire|never_reset_the_revision|error_not_a_reset|reset and two answers of 409|cut its body: a reset'
  ```

  Each exclusion is another thing: the store's drift tripwire, the
  queue's sticky failure, a round trip, a connection's reset, a
  browser's.
- The gate is green on the step's tree.

## Not in scope

- The drivers' stop, the live-run skill's rules, `tracer-rung.sh`,
  `persist-check.sh` (#524); #287.
- The ceiling, which stays in memory as it is; the journal; rules 1
  to 3, 5 to 7 (steps 2 and 3).
- Records (`audits/`, `roadmap/`, the ledgers, `docs/`) stay as written.

## Rules

`TEMPLATE.md`.

## Report

`TEMPLATE.md`.
