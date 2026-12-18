# What the reference check in the search tests catches, and the cheapest form that still catches it

Step 1.1 of the test-cost plan. Brief:
`roadmap/briefs/search-reference-check.md`. Data:
`audits/test-cost-2026-12/data/reference-check/`. 2026-12-18.

## The answer

**The check on every load and every ask caught almost nothing that the
tests do not already catch for themselves. Of 148 planted faults that
ran, two were caught only by the check, and both are still caught when
the check runs only on the generated worlds, on the worlds the tests
share and where a test asks for it by name. That form is now on the
branch. The search crate's tests take about 45 seconds in place of 80.**

Nothing was deleted from the check itself. It runs in fewer places.

## What was measured

All on one four-core cloud machine, the search crate's tests alone
(`cargo nextest run -p acquisition-search --all-targets`), nothing else
running, the median of three runs.

**The edit loop.** One line changed in `src/eval.rs`, then one test of
the crate run to its result: 17.1, 17.0 and 16.5 seconds. Nearly all
of it is the compiler; the test itself takes 0.1 seconds.

**The time of each form.**

| form | what is checked | wall clock | summed over tests |
| --- | --- | ---: | ---: |
| full (as `main` is) | every load and every ask | 80.3 s | 266 s |
| the load's check alone | every load | 71.2 s | 234 s |
| the ask's check alone | every ask | 47.3 s | 153 s |
| off | nothing | 37.2 s | 118 s |
| R0 | generated worlds, shared worlds once, by-name sites | 45.1 s | 171 s |
| R1 | R0, and the reference alone on every load | 48.3 s | 178 s |
| R2 | R1, and every ask answered twice | 58.0 s | 208 s |
| **what is now on the branch** (R0) | as R0, and the generated routes' own world | **43.6 s** | **162 s** |

The load's check is where the time goes: about 34 of the 43 seconds
the two checks cost. Answering every ask twice costs about 10. This
machine is a little faster than the one the plan's table came from
(80 seconds against 88.5 for the full form).

**The faults.** 170 were planted, one at a time: 152 by
`cargo mutants` (every fifteenth of the 2,285 it lists in the five
places the brief names) and 18 by hand. The hand-written ones aim at
each thing the checks say they hold: a wrong price, a kept block that
comes back changed, the id index handing over the wrong item, a second
load that reads rows, an advanced corpus that misses what moved, a
total's cut row that is read, a reading found once that differs from
the read afresh, an answer that differs on several workers, a display
that differs through the handle.

| how the fault fell | by machine | by hand | all |
| --- | ---: | ---: | ---: |
| did not compile | 22 | 0 | 22 |
| caught with the checks off | 105 | 13 | 118 |
| caught with the checks off, on some runs | 1 | 0 | 1 |
| caught by neither | 23 | 4 | 27 |
| **caught only by the checks** | **1** | **1** | **2** |
| ran | 130 | 18 | 148 |

The two that only the checks caught:

- `m061` (`src/corpus.rs`, line 1358): an item in a tab's page is
  placed under the wrong parent. The load's comparison with the
  reference reports it. Under the full form 58 tests fail; under R0,
  15.
- `h12` (`src/corpus/handle.rs`, line 410, by hand): the item level
  and the requirements are displayed in the other order through the
  handle than in the document. The load's display comparison reports
  it. Under the full form 31 tests fail; under R0, 11.

R0, R1 and R2 each catch both. No fault in the sample was caught only
by answering an ask twice, and none only by the cut check, the kept
round trip, the id index check, the second load, the reopened load,
the advanced load or the no-rows-read check: the hand-written faults
aimed at those were caught first by an ordinary test's own assertion
(`data/reference-check/caught-by.csv` names the test for each).

The one "on some runs" is `m031`. It looked as if only the full form
caught it. It is caught by a generated test's own assertion, in runs
where the random cases happen to reach it: with the checks off, in 2
of 8 reruns. No check of the door reports it.

The 27 caught by neither are listed in `table.csv` and left, as the
brief says. Four of them are hand-written faults that turned out to
change nothing any test world reaches (`h07`, `h09`, `h10`, `h13`); I
wrote others for the same properties, and those were caught.

Machine time for the fault runs: 4.9 hours, inside the six-hour bound,
on two runners in two trees at once (about 2 hours 50 minutes by the
clock).

## The rule applied

The rule: take the cheapest form that catches every fault the full
form catches. **R0, the cheapest, catches both, so R0 is the form.**

What that rests on is thin and should be said plainly: two faults.
What the sample shows firmly is the other side: four in five faults
are caught with no reference check at all, and the two that needed it
were caught in the generated worlds and in the tests that ask for the
check by name. What R0 gives up is a fault in loading that only one
hand-written world's shape triggers and that no test's own assertion
notices. None of the 148 was like that.

## What changed on the branch

In the tests and one configuration file. No product code.

- `tests/common/mod.rs`: `load` and `load_with` hand the corpus back
  without the check. `answered`, `read_back` and `on_workers` answer a
  second time only in a test that holds its asks. `held_to_fresh` is
  unchanged and is called by name.
- `tests/common/generated.rs` and `tests/generated_routes.rs`: every
  generated world is held in full where it is built
  (`generated::held_whole`). Its load goes through `held_to_fresh`, and
  from there on every answer that test asks for is answered twice.
- `tests/kept.rs`: one new test,
  `each_world_the_tests_share_is_held_whole_once`, holds the worked
  example (in memory and in a file) and the `orders` world in full,
  once.
- `clippy.toml` and the doc comments say what holds now. A test still
  asks only through the one door, so the check has one place to be
  turned up again.

**Removed:** the reference check on each hand-written test's own
load, and the second answer on each hand-written test's own ask. The
brief's two counts of the lines that pass the door: 290 that load and
384 that ask, the door's own lines and the by-name sites among them.

**Added:** one test, and a mark a generated world sets so its asks are
held.

**Kept:** the check itself, whole; the thirty-odd places that call it
by name; every generated world; the experiment's switch as a patch
file beside the data, applied to nothing.

Checked after the change: the crate's 556 tests pass, and `m061` and
`h12` planted against the committed form fail, in the tests R0 failed
and, for `h12`, one test of the generated routes as well (15 and 12
tests). Before the review's fix the committed form took 45.2 seconds, 169
summed; after it, three runs: 47.5, 43.6 and 40.5 seconds by the
clock, 174, 162 and 155 summed, which is the table's row.

## Product entries that only the tests call

The brief asks which entries of the product exist for the tests. They
all stay; whether they should is the owner's question.

- Called by the tests alone: `Corpus::derived_fresh` and the
  `Reference` it returns (`unlike`, `ids`, `holds`);
  `answer::answer_afresh`; `totals::cut_reads_nothing`;
  `kept::decode` and `Kept::of`; `Corpus::advance_split`.
- Called by the tests and by the measuring examples under
  `examples/`: `answer::answer_on`, `Corpus::load_split_with`,
  `Corpus::load_split`.

## What the brief's decisions got wrong, or left open

- **Decision 8 against decision 5.** Four doc comments in the product
  still say every corpus the tests are handed is held to the
  reference (`src/corpus.rs` lines 661 and 2407, `src/corpus/form.rs`
  line 13, `src/price.rs` line 1231). Decision 5 wants the comments to
  say what holds now; decision 8 forbids a product change, and an
  edit to a source file also changes the build's name. I left them.
  They are one small commit for the owner to make or decline.
- **Decision 4 did not say how a generated world's asks are told
  apart.** They pass the same door as every other ask. I used a mark
  the generated fixture sets for its own test.
- **Decision 4's "any other builder used across tests".** I took the
  builders that tests in different files share (`worked`, `worked_in`,
  `orders`). Builders private to one test file are not held once each:
  that would open about thirty-five of them to another file.
- **The form committed is R0 as the brief defines it, a little wider
  than R0 as measured.** The experiment's switch marked a whole test
  process and held every later load in it; the committed form marks
  the test and holds the generated world's own load. The committed
  form also holds two things the switch did not: the worked example in
  a file, and the generated world that `tests/generated_routes.rs`
  builds for itself, which the outside review found unheld. The two
  faults only the checks caught were planted again against the
  committed form and fail there.
- **Decision 3's three passes** were run fault by fault, not sweep by
  sweep: one build of a fault served the pass with the checks off,
  then the full form if that missed, then the reduced forms. Same
  results, a third of the builds. The driver is my own script over
  the tool's list, since the tool cannot run a chosen list under
  several forms; the faults are the tool's.
- **Generated tests are randomly seeded**, so one run per form can
  mislabel a fault (`m031`). Each fault only the full form seemed to
  catch was read by its failure message.
- **"Spread evenly"** was taken as every fifteenth of the list, which
  follows the files' sizes: 8 of the sample are in `kept.rs` and 6 in
  `totals.rs`.

## The files

In `audits/test-cost-2026-12/data/reference-check/`:

- `table.csv`: each fault, where it is, how it fell and which of off,
  full, R0, R1 and R2 caught it.
- `faults/`: each fault as a patch file. `faults.csv`: the list the
  driver reads.
- `caught-by.csv`: the failing tests of each run. A run with the
  checks off stops at the first failure, so it names one test or a
  few.
- `results.csv`: the driver's raw rows, with the seconds each fault
  took.
- `timings.txt`: the three timing rounds, and the committed form
  timed again after the review's fix.
- `switch.patch`: the experiment's switch, never committed to the
  tests. `run-faults.sh`: the driver.
