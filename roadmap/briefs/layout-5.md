# layout-5 — An ask reads each distinct value once

## Goal
Every ask the yardstick times answers a million items within 100 ms
(C229; `STEPS.md`, row 4k, says which do not yet). An ask reads the
same value again for every item that has it, where the corpus holds
each distinct value once (`reports/census.md` counts them). Since
`layout-4` a value is a number, so what a term makes of a value can be
found once and read by number after.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`, decisions 8 and 9.
- `audits/corpus-layout-2026-12/STEPS.md`, row 4k and its section.
- `audits/corpus-layout-2026-12/reports/profile.md`: where each ask's
  time went before the layout, by function. Its figures are old; its
  method is the one to repeat.
- `audits/corpus-layout-2026-12/reports/census.md`: how many distinct
  lines, properties and texts a corpus holds against its items.
- The owner's word on this series (`roadmap/briefs/layout-4k.md`,
  Goal): a simpler system a little under a mark over a complex or
  fragile one at it.
- C48 (there is no cached search service: nothing an ask finds
  outlives the ask), C98, C204, C47, C122 and C153, C185.
- `crates/acquisition-search/src/eval.rs` (`outcome`, `asked`, `sum`,
  `count`, `satisfying`, `scalar`), `bind.rs` (`TextTest`), `pseudo.rs`
  (a total's reading of a line), `group.rs`, `corpus/handle.rs`
  (`LineRef`, `PropRef`, and the numbers behind them),
  `corpus/form.rs` (`Tables`), `answer.rs` (`matching`, `evaluated`,
  `on_runs`, and the test `every_order_is_its_plain_comparison`).
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **One evaluator, and no second path.** What decides a term on an
   item stays where it is, with its four outcomes. What changes is
   below it: a reading that is a function of one value alone (does
   this text match this pattern, what does this line add to this
   total, which slot of this line does this key read) is asked of a
   value once in an ask and read by the value's number after. An item
   with something unread is evaluated as every item is: the reading
   is the value's, and what is unread is the item's, decided above it.
   Ruled out: a fast evaluator beside a general one, chosen by the
   shape of the query, which the design's decision 8 allowed. Two
   paths must be kept equal for ever, and a fast path has already
   answered wrongly in this series
   (`roadmap/reviews/layout-4t-d4b4315a5.md`, its first finding).
2. **Measured before it is changed.** The step's first commit is a
   record, `audits/corpus-layout-2026-12/reports/evaluation.md`: for
   `total`, `pattern`, `line`, `sorted` and `facts` at a million, where
   the time goes by function, and for each function whether its
   answer depends on the item or only on a value. The readings to
   find once are chosen from it, largest first, and the record's last
   section is the same asks after.
3. **A reading found in an ask dies with the ask.** It is held by the
   evaluation of one request and by nothing else: no corpus, holder
   or process keeps one (C48).
4. **An ask of few items costs what it did.** Whether readings are
   found as items ask for them or for every value before the scan is
   the builder's, by the times; either way `one`, an ask scoped to one
   place, stays under 1 ms, and nothing is sized by the corpus for an
   ask that reads a tab.
5. **Workers share nothing they write, or share it safely.** A table
   of readings a worker fills for itself is the simple shape; one
   shared between workers is taken only if the times need it, and
   then without `unsafe`.
6. **The oracle answers twice.** `tests/common/mod.rs::answer`, which
   every `ask` of the crate's tests passes, answers its request as it
   is (every route asked, as today) with the readings found once and
   with each read afresh, both at one time given to both, and holds
   the two equal whole as JSON, as `on_workers` holds the counts of
   workers equal; what it returns is what it returned. The entry that
   reads afresh stands beside `answer::answer_on`, for the tests and
   the measurement, and no frontend names it. A test that answers
   past that door (the last "Find first" command lists them) either
   comes through it or is named in the report with why it pins
   something evaluation does not decide.
7. **The yardstick reads one worker too.** `corpus-bytes.rs`'s `warm`
   honours `--workers`, and `measure.py` takes the eleven asks on one
   worker beside the crate's own choice, into the row's section. No
   other change to what a row reads.
8. **Linux and Windows are read at the series' close, not here.** The
   design's decision 11 put that reading at this step; #565 since
   found that the yardstick reads an example where the bar is a
   resident program's, so the platforms are read once, with the
   programs themselves, in the step that closes the series.

## Find first
- `git grep -nE 'fn (outcome|asked|sum|count|satisfying|scalar|texts)[[:space:]]*[(<]' -- crates/acquisition-search/src/eval.rs`:
  the evaluation's entries.
- `git grep -nE '\.holds\(|TextTest' -- crates/acquisition-search/src`:
  where a test meets a value; tell a text's from a number's and a
  group's.
- `git grep -n -A30 'fn asks' -- crates/acquisition-search/examples/corpus-bytes.rs`:
  the asks the yardstick times.
- `grep -n '^| 4k ' audits/corpus-layout-2026-12/STEPS.md`: each ask's
  time now; "Row 4k" below it: the commands that cut a row.
- `git grep -nE '\.answer(_on)?\(' -- crates/acquisition-search/tests`:
  every answer a test asks for, the door's and those past it.

## Done when
- Row 5 of `STEPS.md` at `owner-1000000` and `w1000000`: every ask's
  whole range is under 100 ms on the crate's own choice of workers,
  which is what a resident program runs (C229), and on one worker,
  which is the design's bar for this step (its decision 10). A miss
  on one worker alone, after the simple shape, is reported with its
  figure and judged at the series' end with the owner, as the brief's
  Rules say of any near miss.
- No ask's median is over row 4k's, at any of the three worlds, by
  more than a tenth, a median that is over taken once more alone
  before it is called a miss; `one` stays under 1 ms.
- Every memory reading row 4k met is met, and `reports/evaluation.md`
  says how many bytes the readings of the heaviest ask hold at a
  million.
- `reports/evaluation.md` holds its before and its after.
- Decision 6's oracle runs in the tests' one door; no golden and no
  expectation changes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- An index the corpus keeps (of words, of lines by template): a
  second form of the items, and its memory is the bar's.
- Anything kept between asks; SIMD; `unsafe`; a new dependency.
- A change to what a term means, to an outcome, a reason, an order
  or a document; any change to an answer but its basis's build.
- An ask the yardstick does not time. One found slow on the way is
  reported.

## Rules
`TEMPLATE.md`. Besides: a bar missed by a little after the simple
shape is reported with its figure and what would close it, and is not
closed by machinery; the million is taken once the gate is green, each
world alone under `caffeinate -i` on a settled machine
(`sysctl -n vm.loadavg`, the first figure under 2).

## Report
`TEMPLATE.md`.
