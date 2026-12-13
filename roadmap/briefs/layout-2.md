# layout-2 — A location is a number, and the answer keeps its books by it

## Goal
Four of the nine measured asks answer a million items of the owner's
shape within 100 ms on today's layout, and a scope that names places
costs nothing a place. What an answer does once per match on the
caller's thread (which places matched, a count's buckets) and once per
place named (resolving a scope) is done by number, where it is done
today with owned text. No answer changes by a byte. Closes #556.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`, decision 4 (a location is
  a number) and decision 10's row for step 2, with its statistic.
- `audits/corpus-layout-2026-12/STEPS.md`, row 0: the figures this
  step is judged against, and how each cell is cut.
- `audits/corpus-layout-2026-12/reports/profile.md`: where each ask's
  time goes, by function, and #556's attribution; `reports/review.md`,
  finding 5 (no field on a held item: a location's items lie together).
- #556.
- C204 (a scope may name places, and an answer over them reads those
  alone), C98 (one basis; equality of corpora), C122 and C153 (a
  behaviour pinned once), C185 (a measurement runs alone).
- `crates/acquisition-search/src/corpus.rs`: the module doc ("The
  order"), `Corpus`'s `order`, `ranges`, `pages` and `locations`,
  `Corpus::within`, `Corpus::coverage_of`, `ranges_of`, the
  `PartialEq` that names every field. `answer.rs`: `subject`, `placed`,
  `matching`, `runs`, `Matching::join`. `counts.rs`: `field_table`,
  `buckets_of`, `bucket_of`, `league_twins`. `places.rs` and the
  routes (`Router::request`).
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **The corpus has a location table.** One row for each location the
   header lists, in the store's order, so a row's number is its place
   in that order: its coordinate, said once; the range of items that
   lie in it, empty where it holds none; its pages, as numbers. One map
   finds a number by coordinate. `order`, `ranges` and `pages` are
   read from the table and no longer stand as three maps keyed by four
   owned strings. The corpus's equality compares the table.
2. **An item's location is found, never stored.** A location's items
   lie together, so the matches, which arrive in the corpus's order,
   are walked beside the ranges' starts; a single item is found by a
   search of them. `Held` gains no field: the layout's later steps
   would delete it.
3. **What matched is a set of numbers.** `subject` marks each match's
   location and reads the marked rows in order, which is the store's
   order, so its sort goes with its strings. A scope's places resolve
   to numbers once (`placed`, `within`), duplicates fall out of the
   set, and nothing the size of the corpus's locations is built per
   ask. A route that carries its scope lends it and does not copy it.
4. **A count makes no text per match.** A bucket's key borrows from the
   item, or is a number, until the table is printed; its words are
   made once a bucket. An item is evaluated once for its bucket, not
   once to see whether it has one and again to see whether that is
   open. What `league_twins` asks of each match it asks by number.
5. **Workers take their items from a queue of runs.** The scope is cut
   into many more runs than workers, each worker takes the next, and
   the runs are joined in their order, so what comes back is what one
   pass gives however they were scheduled. Ruled out: one equal run a
   worker, where the caller waits for the slowest core's.
6. **A tenth cell: `priced` with every place named.** `corpus-bytes`
   asks it as its sweep scopes a world whole, and `STEPS.md` gains its
   column, row 0's cell cut from a run at the commit this step starts
   from.

## Find first
- `git grep -n 'coordinate(' -- crates/acquisition-search/src`: every
  maker of a string key, each of which becomes a number or stays for a
  stated reason.
- `git grep -nE '\.(order|ranges|pages)\b' -- crates/acquisition-search/src`:
  the three maps' readers.
- `git grep -n 'EVALUATIONS' -- crates/acquisition-search`: the tests
  that count evaluations, which decision 5 must leave as they count.
- `git grep -ln 'count' -- crates/acquisition-search/tests crates/acquisition-cli/tests crates/acquisition-mcp/tests`:
  the goldens a count's order of buckets is held by.
- `python3 -I audits/corpus-memory-2026-12/measure.py --help`: the
  `yardstick` and `row` steps.

## Done when
- `STEPS.md` holds row 2 at this step's commit for its three worlds,
  cut by `measure.py`'s `row`, and at `owner-1000000` the whole range
  of `empty`, `priced`, `facts` and `counted` is under 100 ms.
- At the owner's copy, `priced` with every place named takes no more
  than 1 ms over `priced` with none, median against median.
- No golden and no test's expectation changes in the step's commits
  but for a test of a function the step removes, which takes its
  retirement line (C154, the retirement rule).
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- A field on `Held`, a symbol, a table of distinct values, or any
  change to what is kept: steps 3 and 4.
- `named` and the four asks evaluation bounds: step 5 holds their bar.
- `LEAST_RUN`'s value, an allocator, a gate test of a measured figure.
- Any change to an answer, a count's order, a refusal or a document.

## Rules
`TEMPLATE.md`. Besides: a measurement runs with no build and no other
measurement beside it, and the million's readings are taken once, at
the step's last code commit.

## Report
`TEMPLATE.md`.
