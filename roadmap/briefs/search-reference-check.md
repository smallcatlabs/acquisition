# search-reference-check — What the reference check on every load and every ask catches, and the cheapest form that still catches it

Not on the road. Step 1.1 of `audits/test-cost-2026-12/plan.md`, a
draft plan on the branch `claude/elegant-fermat-2nhy15`. (Off `main`:
test-cost@8a2288e0, as are the files of that branch named below.) The owner
agreed on 2026-12-18 to run the plan's first two steps as sessions of
their own. A measurement first; a change only if the measurement
allows it.

Built on a branch of its own from `main`. Nothing here reaches `main`
but by the owner.

## Goal
Every corpus a search test loads is held to a reference, and every
answer a test asks for is answered a second time and the two held
equal. That is more than half of what the crate's tests cost:

| the two checks | wall clock | summed over tests |
| --- | ---: | ---: |
| on (as `main` is) | 88.5 s | 299 s |
| off | 39.2 s | 138 s |

(555 tests, four cores, one build; `reports/support-code.md`, section
8, on the other branch.)

The checks came with the corpus layout work, to prove a rewrite while
it was being made. That work has closed (#202, 2026-12-15). Nobody has
measured what the checks catch. This step finds out which planted
faults only they catch, and the cheapest place to keep them that still
catches every one.

## Inputs
- `AGENTS.md`; the first section of `decisions/process.md` (C170, who
  decides; C171, commit and push on green; C154, a retirement names
  its holder).
- `crates/acquisition-search/tests/common/mod.rs`:
  - `held_to_fresh` (line 335), on every load through `load` and
    `load_with` (286, 290) and at about thirty sites that call it by
    name (`answer.rs`, `kept.rs`, `membership.rs`, `offers.rs`,
    `rows.rs`, `tabs.rs`). It
    derives the reference (`Corpus::derived_fresh`) and holds the
    corpus equal to it; holds each item's display through its handle
    equal to its document's; holds a total's cut
    (`totals::cut_reads_nothing`); holds what is kept of each location
    to come back from its bytes; holds the id index; loads a second
    time on three workers and holds that; reopens a file store and
    holds that; advances the last live corpus and holds that; and
    holds that a second live load reads no row.
  - `held_afresh` (233), on every ask through `answered` (193),
    `read_back` (209) and `on_workers` (254): the answer whole as JSON
    against `answer::answer_afresh`.
- `crates/acquisition-search/clippy.toml`: why a test may ask only
  through that door.
- `roadmap/briefs/corpus-layout-design.md`, decision 9 ("Two oracles,
  both in the tests' one door"), and `roadmap/briefs/layout-5.md`,
  decision 6 ("The oracle answers twice"): the decisions that put the
  checks where they are, and why.
- `decisions/search.md`: C98 (every answer is derived from one
  consistent basis), C229 (a million items within 1 GB, an answer
  within 100 ms: what the layout was for), C48 in `AGENTS.md` (no
  cached search service).
- `crates/acquisition-search/tests/common/generated.rs`, around line
  2693: the generated worlds load through `load_with` and ask through
  `answer`, so they pass the same door.
- The record, on the other branch, for why:
  `git fetch origin claude/elegant-fermat-2nhy15`, then
  `git show FETCH_HEAD:audits/test-cost-2026-12/reports/support-code.md`
  (sections 6 to 8).

## Decisions
1. **A switch for the experiment, never committed to stay.** An
   environment variable read in `tests/common/mod.rs` alone chooses
   the form the door takes: full, each reduced form below, or off.
   It is removed before any commit meant to land. A switch that can
   turn a check off without a trace is what this repository refuses.
2. **The faults: a sample by machine and ten by hand.** `cargo mutants`
   lists these counts in the code the checks guard, as `main` stands:

   | file | faults |
   | --- | ---: |
   | `src/corpus.rs` | 515 |
   | `src/corpus/*.rs` | 906 |
   | `src/answer.rs` | 653 |
   | `src/kept.rs` | 120 |
   | `src/totals.rs` | 91 |

   All 2,285 is days of machine time. Take about 150, spread evenly
   across those files (the tool's shard option, or every fifteenth of
   its list). Add about ten written by hand, at least one for each
   thing `held_to_fresh` and `held_afresh` say they hold: an item
   priced otherwise than the reference; a kept block that does not
   come back as it went; the id index handing over another item; a
   second live load that reads a row; an advanced corpus that misses
   what moved; a total's cut row that is read; a reading found once
   that differs from the same read afresh; an answer that differs on
   more than one worker. Keep each fault as a patch file.
   Run the tool with `--no-config`: the repository's
   `.cargo/mutants.toml` is the daemon's weekly run. Check the tool's
   own help for the option names; do not trust this brief's memory of
   them.
3. **Three passes, so the long run is the fast one.**
   - Pass A, the checks off, every fault. A fault caught here needs no
     reference check.
   - Pass B, the checks full, over the faults pass A missed. What is
     caught here is what only the checks catch. What is missed by
     both is listed and left: it is not this step's.
   - Pass C, each reduced form, over what only pass B caught.
4. **The reduced forms, cheapest first.**
   - R0: the full check where a test calls `held_to_fresh` by name,
     on every generated world, and once for each world that tests
     share (`worked`, `orders`, and any other builder used across
     tests) in one new test. A hand-written test's own loads and asks
     are not held.
   - R1: R0, and the reference alone (`derived_fresh` and `unlike`) on
     every load.
   - R2: R1, and the answer read afresh on every ask.
   Measure each form's time as the table above does.
5. **The rule that decides.** Take the cheapest form that catches
   every fault the full form catches. If none short of full does,
   change nothing: report which faults only the full form catches, and
   in which tests. If one does, make the change on the branch: the
   door takes that form, the clippy reasons and the doc comments say
   what holds now, and the commit carries a line for each thing
   retired, `retired X; held by Y` (C154).
6. **A bound.** About six hours of machine time for the fault runs.
   If the sample cannot finish in it, report on what ran, and say how
   much that is.
7. **`tests/common/mod.rs` is touched at `answered`, `read_back`,
   `on_workers`, `load`, `load_with`, `held_to_fresh` and
   `held_afresh` alone.** Another session is working at `answer` and
   adding a file beside it (`search-routes`). Move and reformat
   nothing.
8. **No product code changes are committed.** Every planted fault is a
   local edit, undone before a commit. `answer_afresh`,
   `derived_fresh` and `load_split_with` stay in the product whatever
   the outcome: whether an entry the tests alone call should stay is
   the owner's question, and the report says which entries those are.

## Find first
- `git grep -n 'held_to_fresh\|held_afresh\|refused_as_fresh' -- crates/acquisition-search/tests`:
  every site.
- `git grep -c 'load(\|load_with(' -- crates/acquisition-search/tests`
  and the same for `ask(\|answer(\|answered(`: how many loads and asks
  pass the door.
- The time of each half alone: `held_to_fresh` off with `held_afresh`
  on, and the reverse. The table above has only both.
- One number the plan lacks, taken before anything else: the edit
  loop. Change one line in `crates/acquisition-search/src/eval.rs`
  and time `cargo nextest run -p acquisition-search --test main <one test>`
  to its result, three times. Report it.

## Done when
- A table: each fault, where it is, and which of off, full, R0, R1 and
  R2 caught it. Kept as a CSV beside the report, with the patch files.
- The time of each form.
- The rule in decision 5 applied, and its answer said in one sentence.
- If a change was made: the crate's tests pass; the full gate is
  green; the experiment's switch is gone; an outside review of the
  round is ordered and answered (the cold-review skill: this changes
  what every test of the crate checks).
- If no change was made: the report alone, committed.
- The report is `audits/test-cost-2026-12/reports/search-reference-check.md`
  on the session's branch, its data under
  `audits/test-cost-2026-12/data/reference-check/` (both off `main`:
  claude/search-reference-check@98d6af80). Plain words, the
  answer first.

## Not in scope
- The route helpers (`search-routes`).
- The planner's copy of its old resolver (`listing_before.rs`) and the
  store's older-build writers: the same question, the owner's to open.
- Any change to what a test asserts for itself.
- Worlds or cases as data files.

## Rules
- The cloud container runs as root, and the gate needs a user who is
  not: `git show FETCH_HEAD:audits/test-cost-2026-12/tools/as-dev.sh > /tmp/as-dev.sh`,
  then `bash /tmp/as-dev.sh tools/gate.sh`, or any command after it
  (`bash /tmp/as-dev.sh env SWITCH=off cargo nextest run …`). Its
  header says what it does. Install the tools first, as root:
  `cargo install cargo-nextest --locked` and
  `cargo install cargo-mutants --locked`.
- The first commit on the branch is this brief, copied whole from the
  other branch, so the work carries its brief.
- Long runs go in the background, in pieces of under two hours.
  Never run the gate while a fault run is going: they share `target/`.
- No pull request. Push to the session's own branch alone.
- If a decision above cannot hold, stop at that point, push what is
  green, and say which and why. Do not widen the step.

## Report
In the last message and in the close commit: the edit-loop time; the
time of each half of the check and of each form; how many faults ran
and how they fell (caught without the checks, caught only by them,
caught by neither); for those caught only by the checks, which form
catches each; the rule's answer; what was retired and what holds it,
or why nothing was; the product entries only the tests call; anything
a decision above got wrong.
