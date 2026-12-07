# values-2 — A weighted sum adds each stat's value, as the site does

## Goal
The trade translation has one maker of what a running stat filter is:
its value and its presence. A plain bound compares the value; a
weighted group is `sum` of each filter's value at its weight, compared
with the group's bounds as sent. So a weighted sum of pseudo totals
runs (#316: fire and cold total at least 60, the site's commonest
search), weights may differ, a crafted line under its explicit id and
its crafted id counts twice as the site counts it (T49), and a text of
two `# to #` compares its pair's mean (#283). The design is
`roadmap/briefs/values-design.md`; `values-1` gave the language the
value. Closes #316 and #283.

## Inputs
- `roadmap/briefs/values-design.md` and its review,
  `roadmap/reviews/values-design-brief-4b7b6385.md`, findings 1 to 4
  and 6, which this brief answers.
- `docs/design/trade-ground-truth.md`: T46 and T49 (the crafted line
  under two ids), T48 (the first number of a text that is no pair),
  T52 (totals in a sum; a blank weight is 1; no bound asks one
  present).
- `crates/acquisition-search/src/trade/translate.rs`: `stat`,
  `weighted`, `compose`, `without`, `readings`, `displayed_as`, and
  the module doc's paragraphs on a bound, a group and the guard.
  `src/show.rs`: `trade_value` and the test that holds `show` to every
  translated stat. `src/tree.rs`: `sum_of_lines` and the maker
  `values-1` added.
- `reference/trade-catalogue-v1.toml`: the rows `stats.weight`,
  `stats.weight2`, `stat.text.bounds`, `stat.text.many`,
  `stat.scourge.summed`, and the header's rule for `other`.
- `tests/trade-oracle.toml`: the findings `scourge-in-sum` and
  `pair-mean`, each `home = "build"`.
- C99 and C113 (a translation with a report, each clause labelled),
  C119 (the other reading), C215 (a sum of an item's values), C116 (no
  id in user-facing text), C153 and C154.
- CI: the last push's run of each gate, read first.

## Decisions
1. **One maker: a stat filter's value and its presence.** The value is
   a total's computed value, or the line's sum over its text and
   plurals at the text's own slot. The presence is what it is today:
   the stat's line over every form, a total's `has:`. Every reader of
   a stat's number takes it from this maker: the plain bound, the
   weighted group, `show`'s `trade_value` and the display index.
2. **Presence stands beside a bound exactly where it stands today.** A
   sum of nothing is zero and the site's stat of nothing meets no
   bound, so where a bound admits zero the presence is conjoined. A
   bounded weighted group follows the same rule with one of its stats
   present. A group with no bound keeps its presence branch, totals
   among its stats (T52). No presence rule changes in this step; a
   fixture that moves for a presence is a finding.
3. **A weighted group is the sum of its filters' values**, each at its
   weight, the group's `min` and `max` compared as sent. A weight the
   site leaves blank is 1 (T52). A weight of 0 or below keeps the group
   unsupported, with a note that what the site makes of one is unasked,
   and so does a weight the language does not read (it holds a weight
   to four whole digits and four decimals), with a note that says the
   bound: the translation refuses, it never rounds a weight to fit.
   The bound is no longer divided by the weight, so the refusals for a
   quotient that is no exact decimal, for two weights and for "no one
   slot" go, with their notes and the fixtures that pinned each refusal
   turned into fixtures of what now runs.
4. **A filter whose value is arithmetic is one term**, weighed whole
   (the design's decision 3): a pair's mean inside a weighted group is
   an inner `sum`, never weights multiplied out.
5. **A pair's mean.** A text of two `# to #` compares
   `sum(0.5*line(T).arg1, 0.5*line(T).arg2)`, its first pair's mean
   (y07). Every such text the site lists shows one roll twice; the
   row's note says the first pair is the choice made. T48's text,
   which is no pair, still compares its first number: its fixture
   stands beside y07's as the control.
6. **Each change discharges its own reason and no other.** A clause's
   status is still the worst of every reason that applies to it: a
   text two ids share, a refused form, another wording and the rest
   stand as they are. `stat.scourge.summed` and the `{without}` reading
   go because the sum now agrees with the site on e043's ring (28 + 28
   − 28 is the 28 the site showed); a scourge line in a sum is then
   labelled by whatever else applies to it, or exact.
7. **A note names no place in the site's query** (#421) where this
   step writes or rewrites one: a filter is named by its text.
8. **`decisions/trade.md`, "Not doing"**: the line on user-authored
   weighted sums is deleted in this step's first commit.

## Find first
- `git grep -n 'sum_of_lines\|fn weighted\|Weighted {' -- crates`:
  every caller of the old maker.
- `git grep -n 'stat.scourge.summed\|{without}\|pair-mean\|scourge-in-sum'
  -- crates docs search`: every place the retiring row, reading and
  findings are named.
- `git grep -n 'different weights\|no one slot\|no exact decimal\|is no line'
  -- crates`: the refusals that go, and their fixtures.
- `ACQ_CASES=full cargo nextest run -p acquisition-search -E
  'test(c113_every_stat_id_of_the_table_translates)'` before any edit:
  the counts the catalogue's header states, over every pair.
- `cargo nextest run -p acquisition-search --test main trade show`
  before any edit.

## Done when
- A weighted group of the fire and the cold total at `min` 60
  translates to a sum of the two totals and matches an item whose
  totals add to 60, an all-resistance line counted in each (zh16's 18
  and 18 is 36).
- e043's ring is matched and its row has left the oracle; the findings
  `scourge-in-sum` and `pair-mean` are gone from it and its test
  passes.
- y07's weapon is matched at 19 to 19, and `show` gives 19 for the
  same line where the filter compares 19: the test that holds `show`
  to the translation exercises a pair and no longer skips a value that
  is not a lone sum.
- Two filters at different weights run, and the same pair under a
  weight of 0, and under a weight of 10000, is unsupported with its
  note.
- One rendered text row of a translated weighted sum shows the sum by
  its own text and each filter's value under it.
- The catalogue's header states its counts as the full test measures
  them, and `--describe trade`, the references and each golden a row's
  words reach are regenerated, each diff read.
- The desktop window's document for a weighted sum of two totals with
  a `min` no longer tells a refusal: one test in
  `crates/acquisition-window` or the search crate's fixture it reads.
- The gate is green on the step's tree.

## Not in scope
- The opposite word (`values-3`); a numberless form.
- A filter with a bound of its own inside a weighted group: still
  unsupported.
- The rest of #421 (notes this step does not touch), the form's own
  code, the outbound translation.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; do not push and do not close an issue.

## Report
`TEMPLATE.md`.
