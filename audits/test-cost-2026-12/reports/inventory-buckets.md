# What the tests do: every test sorted into six buckets

2026-12-18. The second half of the inventory (idea 15 in `../ideas.md`).
The first half, `inventory-first-cut.md`, counted what a script can
count. This half is what a reader has to judge: sixteen readers read
all 2,173 tests and gave each six values, and a seventeenth read a
random 112 again so the readings can be checked against each other.
The table is `../data/inventory/judged.csv`, the brief the readers
worked under is `../data/inventory/rubric.md`, and
`../data/inventory/pivot.py` prints every figure below.

Figures are lines inside test functions (130,532) and seconds of test
time summed over tests (737), not the 58,000 lines of support code
beside them, which `support-code.md` covers.

## 1. The answer

1. **Nearly half the test code protects the right answer** (45% of
   lines, 51% of seconds): what a search matches, what a plan fetches,
   what a price is. A fifth (22%) protects the two things that cannot
   be undone, the GGG relationship and the user's secrets and data.
   15% keeps the tool working through a crash, a restart or an
   upgrade. 14% holds wording. 4% tests the tests' own machinery.
2. **Three quarters of it is examples whose expected answer was typed
   into the test by hand** (75% of lines). 9% compares the product with
   a second statement of the answer, 7% asserts a rule that must hold
   for any input, 5% compares with a recorded file, 2% with a capture
   of the real site. Only 3% of tests run on generated input.
3. **Two fifths of it holds still something no user meets** (40% of
   lines): 25% reaches inside the code and 15% holds exact text. That
   is the design lock, and it costs almost no time (21% of seconds).
   **The tests that slow the loop and the tests that lock the design
   are different tests.**
4. **The suite grows from rulings, not from faults.** 57% of test
   lines pin a ruling, 30% a feature, 13% a fault that happened. In
   the daemon it is 83% and 1%.
5. **Two fifths of it cannot be reached by ordinary use** (39% of
   lines): a forced ordering, a crash, a corrupt file, a hostile
   answer, a refusal. In the daemon 64% is forced.

## 2. The six buckets

Tests, lines and seconds, each with its share of the whole.

**What it protects** (the first that applies)

| | tests | | lines | | seconds | |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| the right answer | 949 | 44% | 58,547 | 45% | 378 | 51% |
| keeps working (crash, restart, upgrade, a stuck job) | 375 | 17% | 19,173 | 15% | 116 | 16% |
| words (help, refusals, notes, page text) | 299 | 14% | 18,858 | 14% | 81 | 11% |
| the GGG relationship | 233 | 11% | 15,539 | 12% | 115 | 16% |
| the user's secrets and data | 201 | 9% | 13,481 | 10% | 34 | 5% |
| nothing of the product (the tests' own machinery) | 116 | 5% | 4,934 | 4% | 13 | 2% |

**What it holds still**

| | tests | | lines | | seconds | |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| a boundary (command line, protocol, public API, file format, page) | 1,260 | 58% | 77,769 | 60% | 579 | 79% |
| the inside (a private function, an internal type, the SQL) | 649 | 30% | 32,862 | 25% | 68 | 9% |
| exact text | 264 | 12% | 19,901 | 15% | 90 | 12% |

**Where the expected answer comes from**

| | tests | | lines | | seconds | |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| typed into the test | 1,696 | 78% | 98,388 | 75% | 303 | 41% |
| a second statement (another frontend, a reference, a fresh computation) | 174 | 8% | 11,871 | 9% | 190 | 26% |
| a rule over any input | 183 | 8% | 9,043 | 7% | 82 | 11% |
| a recorded file a flag regenerates | 51 | 2% | 6,669 | 5% | 71 | 10% |
| a capture of the real thing | 36 | 2% | 2,599 | 2% | 74 | 10% |
| only "it did not fail" | 33 | 2% | 1,962 | 2% | 17 | 2% |

**What path it takes**

| | tests | | lines | | seconds | |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ordinary use | 1,274 | 59% | 77,652 | 59% | 436 | 59% |
| forced (an ordering, a crash, damage, a hostile answer) | 574 | 26% | 35,102 | 27% | 127 | 17% |
| a refusal | 250 | 12% | 15,432 | 12% | 45 | 6% |
| generated input | 75 | 3% | 2,346 | 2% | 128 | 17% |

**Where it came from**

| | tests | | lines | | seconds | |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| a ruling | 1,121 | 52% | 74,673 | 57% | 317 | 43% |
| a feature | 822 | 38% | 39,230 | 30% | 326 | 44% |
| a fault that happened | 230 | 11% | 16,629 | 13% | 94 | 13% |

**Overlap** is not reported as a count: see section 6.

## 3. By crate

Share of each crate's own test lines.

| crate | lines | right answer | GGG, secrets, data | inside | exact text | forced | typed | ruling | fault |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| search | 31,679 | 82% | 0% | 14% | 11% | 12% | 78% | 47% | 17% |
| cli | 30,939 | 34% | 18% | 13% | 36% | 16% | 61% | 44% | 28% |
| daemon | 23,452 | 15% | 51% | 62% | 4% | 64% | 92% | 83% | 1% |
| store | 9,363 | 53% | 28% | 52% | 4% | 42% | 86% | 65% | 3% |
| plan | 9,133 | 67% | 22% | 9% | 6% | 10% | 79% | 76% | 3% |
| verbs | 8,826 | 31% | 40% | 16% | 11% | 35% | 74% | 71% | 12% |
| mcp | 5,785 | 19% | 28% | 7% | 21% | 3% | 62% | 62% | 5% |
| window | 3,773 | 69% | 4% | 18% | 10% | 10% | 72% | 4% | 5% |
| desktop | 3,174 | 30% | 5% | 8% | 10% | 28% | 44% | 22% | 5% |
| client | 2,319 | 4% | 17% | 37% | 12% | 58% | 97% | 89% | 2% |
| pacing | 1,198 | 0% | 61% | 39% | 12% | 32% | 63% | 12% | 4% |
| protocol | 738 | 8% | 18% | 14% | 0% | 42% | 75% | 87% | 0% |

Three crates have three different suites:

- **Search is a book of worked examples.** 82% right answer, 78% typed,
  nearly all at its public API. It is not locked and it is not forced.
  It is large and it is slow (242 s).
- **The daemon is a book of rules about what must never happen.** 51%
  GGG, secrets and data, 64% forced, 83% from a ruling, 62% inside. It
  is the locked crate, and it takes 16 seconds.
- **The CLI is where real use left its marks.** 28% of its lines come
  from a fault (most of them a seat's), 36% hold exact text, and it has
  the recorded files (6,131 of the suite's 6,669 lines of that kind).

## 4. The largest cells

A cell is one value of each of four buckets. There are 137; the first
twelve hold half the lines.

| protects / holds / oracle / path | tests | lines | | seconds | mostly in |
| --- | ---: | ---: | ---: | ---: | --- |
| right answer / boundary / typed / ordinary | 409 | 24,294 | 19% | 79 | search 12,665, plan 3,296, cli 2,893 |
| right answer / boundary / second statement / ordinary | 69 | 5,597 | 4% | 65 | cli 2,148, search 1,643, mcp 655 |
| keeps working / inside / typed / forced | 102 | 4,883 | 4% | 3 | daemon 2,731, store 1,079 |
| words / exact text / typed / ordinary | 94 | 4,506 | 3% | 12 | cli 1,580, search 1,363 |
| right answer / boundary / typed / forced | 72 | 4,478 | 3% | 25 | search 2,236 |
| GGG / inside / typed / forced | 66 | 4,284 | 3% | 2 | daemon 4,147 |
| right answer / inside / typed / ordinary | 76 | 4,032 | 3% | 2 | search 1,489, store 1,034 |
| right answer / exact text / typed / ordinary | 41 | 3,725 | 3% | 13 | cli 2,450, search 1,163 |
| keeps working / boundary / typed / forced | 58 | 3,692 | 3% | 33 | cli 1,162, daemon 827 |
| right answer / boundary / typed / refusal | 63 | 3,591 | 3% | 4 | search 1,421 |
| words / exact text / recorded / ordinary | 24 | 3,421 | 3% | 15 | cli 3,285 |
| GGG / boundary / typed / ordinary | 53 | 3,358 | 3% | 18 | daemon 1,652 |

## 5. What the distribution says

**The largest cell is the easiest to change.** 409 tests, 24,294
lines, a fifth of the suite: an ordinary question asked at a boundary
with the answer typed in. They lock nothing and take 79 seconds. Each
is a row of a table (a world, a question, an answer) written as a
function. This is the lump the "cases as data" idea fits, and half of
it is in search.

**Time is bought by the strong oracles, lines by the weak one.** Typed
examples are 75% of the lines and 41% of the seconds. Second
statements, rules, recorded files, captures and generated input
together are 25% of the lines and 59% of the seconds. The 12 slowest
tests are two captures of the real site (29 s each), a generated
comparison with a reference (26 s), four process walks in the CLI and
MCP, three browser tests and two random adversaries. Cutting time
means running these less often or more cheaply, never deleting them:
they are the checks that do not depend on someone having typed the
right answer.

**The lock has two parts, and only one has an excuse.** Of the 32,862
lines that reach inside, 16,301 (288 tests) do so on a forced path: a
crash, a race or a damaged file cannot be staged from outside, so the
test reaches in to stage it (daemon 9,910, store 2,618). The other
14,314 (302 tests) reach inside on an ordinary path (daemon 4,229, cli
3,067, search 2,643, store 2,167). Those are the first to ask of:
could the same thing be asked at the boundary? The forced half would
need the product to offer a way to stage the fault, and the readers
of the store and the verbs both found the same shape there: 11 and 14
tests that plant a bad row or a newer version with raw SQL.

**Exact text is mostly typed, not recorded.** 19,901 lines hold exact
text; 13,240 of them type the sentence into the test and 5,824 compare
with a recorded file. A typed sentence has to be edited by hand when
the wording changes; a recorded one is regenerated. The CLI holds
11,268 of these lines.

**The ruling is the engine of growth.** 462 tests (29,143 lines, 22%)
are a ruling restated as one typed example on an ordinary path. The
ruling's form has a "Pinned:" slot, so each ruling brings tests. Only
230 tests (13% of lines) trace to something that went wrong, and 190
of those are in the CLI and search, where seats and site sittings
found them. The daemon, the most heavily tested crate per line of
product, has 5.

**Where the suite learned from real use, it learned about words and
answers.** Of the lines that come from a fault, 48% protect the right
answer and 28% protect words; 3% protect GGG.

**116 tests check the tests.** The model of GGG (17), the CLI's text
normaliser (14), the mock (8), the test transports (8), the MCP
harness's reader (8). The support code is large enough to need its
own tests.

## 6. How far to trust it

| bucket | two readers agree | kappa |
| --- | ---: | ---: |
| protects | 84% | 0.78 |
| holds still | 89% | 0.81 |
| oracle | 90% | 0.69 |
| path | 92% | 0.86 |
| origin | 87% | 0.77 |
| overlap | 81% | 0.18 |

Kappa is agreement beyond what chance gives: above 0.6 is usable,
above 0.8 strong. Five buckets are usable as shares; none is exact to
the point. I read nine random rows against the code and all nine held.

**Overlap is not usable as a count.** A reader of one slice cannot see
a twin in another, and the second reader saw a random scatter with no
neighbours at all. The 118 tests a reader marked as saying what a
lower crate or another frontend already says (9,856 lines, 100
seconds) are a floor.

Readers marked a quarter of the rows unsure. The commonest doubt is
"right answer or words": a number printed inside a sentence is both.
7 of the 18 disagreements on `protects` are that pair.

**What the buckets could not hold**, for whoever redraws them:

- `protects` has no value for the safety of the local page and the
  login (the request guard, the open redirect, a hostile row), for
  cost (rows read, bytes per task, memory, no needless wake), for the
  shape of a document a program reads, or for a control doing what a
  user expects. These went to the nearest value.
- `origin` has no value for a research or ground-truth id (N, S, J, T
  and others). Those are counted as features.
- `oracle` has no value for a hand-written fixture file that no flag
  regenerates.
- `path` has no value for hostile crafted input, or for a walk over a
  fixed table.
- `holds still` has no value for "the setup reaches inside and the
  assertion is at the boundary", which is most of the daemon's forced
  tests.

**The inventory undercounts.** It finds `#[test]` functions; tests a
macro generates are not in it. The store's `annotations.rs` makes 24
that way (12 properties over two files).

## 7. What the readers saw across slices

Each of these was reported by two or more readers independently.

- **A world built by hand in every test.** Recording a stash through
  the store's writer with inline item JSON is written out in about 80
  CLI tests and 150 search tests, beside builders that already exist.
- **A table written as one function**, and its opposite, **one table
  written as many functions**: the daemon's wire table (58 rows in
  one function) against search's nine `c162_` and eight `c204_`
  functions over one fixture.
- **The same check made again per file**: "every count's route returns
  what it counted" in six search files; "the offer runs as printed" in
  about 30 CLI tests and 10 MCP tests.
- **A hidden second oracle.** Every search test that loads through the
  common loader is also compared with a fresh reference answer, about
  85 rows in one slice alone. The table shows such a test as `typed`.
- **The same rule pinned twice in one crate**: a unit test in `src/`
  and a test in `tests/` (7 pairs in the window crate; transport
  against tool refusals in MCP).
- **MCP equals CLI**: about 24 tests, most saying the behaviour is
  pinned lower.
- **Damage planted with SQL**: 11 tests in verbs, 14 in the store, 7
  in the planner.
