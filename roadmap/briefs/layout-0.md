# layout-0 — The yardstick the layout is measured by

## Goal
Each later step of `corpus-layout-design` is judged by one table that
gains a row a step: bytes an item, the eight asks, a load, a one-shot
ask and the reloads, at the owner's copy, at a million items of the
owner's shape and at the synthetic million. This step makes that table
true before any layout changes: the synthetic worlds repeat an icon as
a stash does (#557), a million of the owner's shape exists as a world,
memory is read by an instrument that counts live pages, and what the
record left uncounted is counted. Its row is today's.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`, decisions 10 and 11: the
  steps, their bars, the statistic and the instrument.
- #557, with its comment of 2026-12-13.
- `audits/corpus-layout-2026-12/README.md` and `reports/alloc.md`
  ("The measurement itself is misleading"), `reports/review.md`
  (finding 4: the id index and `gone` are in no measurement).
- `audits/corpus-memory-2026-12/README.md` and `measure.py`, whose
  steps and worlds this one extends; `tools/ask-times.py`;
  `crates/acquisition-search/examples/corpus-bytes.rs`.
- C185 (a measurement runs alone), C213 (no allocator in an example),
  C98 (what a location derives to is kept under its key).
- The owner's copy, `~/.cache/acq-investigation/owner`: never
  committed, and no id, name or note of it enters the tree.
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`; a red run is
  filed and the step goes on.

## Decisions
1. **A synthetic item's icon is drawn from its base, and a unique's
   from its name too,** so a world's distinct icons are of the order of
   its distinct bases (#557's closes-when). Every answer's mark in
   `audits/hindsight-2026-12/ASK-TIMES.md` moves once: the commit says
   so, and the next block taken there states it. The prices stay as the
   generator makes them: say in the record why a quarter of the items
   each hold a distinct price (the guess is that an item's own note
   names that item), since the layout must not pay for it.
2. **The owner-shaped million is a world `measure.py` makes from the
   owner's copy,** outside the tree: the copy's live pc items repeated
   until a count is reached, each copy with ids of its own for its
   items and its locations, so a million items lie in about 76,000
   locations. Made through a door the store has, so every column the
   store derives is what an ingest would have written; where no such
   door exists, stop and say so before building one. Its vocabulary is
   the copy's, which the record states: it is a floor for the tables
   and a fair shape for everything else.
3. **A reading is three numbers:** `vmmap`'s total dirty bytes, the
   zones' allocated bytes, and `footprint`, with "Malloc Large (empty)"
   beside them where a run reloads. Every table `measure.py` cuts
   carries the first two, and a bar is read from dirty.
4. **A ninth ask, `named`: every item, ordered by name.** In
   `corpus-bytes.rs` beside the eight, never in `tools/ask-times.py`,
   whose block of eight stays comparable: the one order over every
   match that the eight do not hold.
5. **What the record left out is a checkpoint.** After the corpus is
   held: one `Corpus::shown` of an item, then a reading, so the index
   of ids is a difference; the ids that left under `live`, counted from
   the store's rows. No change under `src/`.
6. **One table, a row a step:** `audits/corpus-layout-2026-12/STEPS.md`.
   Its columns, per world: bytes an item by dirty and by zones, with the
   corpus held; the same after the id index; each of the nine warm
   asks' median and range; a holder's load from the kept file and derived; a
   one-shot ask by `acq`, first and warm; the reloads' dirty bytes,
   first and most over 40; and the dirty bytes at their most while a
   tab lands with an ask still answering over the corpus before it
   (the design's decision 11), where the world can land a tab, and a
   line saying so where it cannot. Each row names its commit and is cut by one
   `measure.py` step from that run's readings, never typed. This step
   writes row 0.

## Find first
- `git grep -n '"icon"' tools/ask-times.py`: the rule decision 1
  replaces.
- `git grep -n 'ASK-TIMES' -- . ':!audits'`: who reads the marks.
- `git grep -n 'pub fn' crates/acquisition-store/src/lib.rs | grep -i -e rebuild -e record -e ingest`,
  and `crates/acquisition-store/examples/`: the doors decision 2 may
  use.
- `python3 -I audits/corpus-memory-2026-12/measure.py --help`: the
  steps there are.

## Done when
- `python3 -I tools/ask-times.py` makes a world whose distinct icons
  are within twice its distinct bases, shown by a count the commit's
  message gives beside its command.
- `measure.py` makes the owner-shaped world at a count asked, and a
  step cuts `STEPS.md`'s row from a run's readings.
- `audits/corpus-layout-2026-12/STEPS.md` holds row 0 at this step's
  commit for the owner's copy, the owner-shaped million and the
  synthetic million, each figure beside the command that made it, and
  says what was not run and why.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- Any change under a crate's `src/`: the layout's own steps.
- An allocator, `LEAST_RUN`, or a gate test of a measured figure.
- The sweep of workers and `acq-mcp`'s curve: the first record holds
  them, and no later step is judged by them.

## Rules
`TEMPLATE.md`. Besides: every `acq` started is under the mock provider
with `ACQ_NO_SPAWN=1`; a timed run, or one that holds over 2 GB, runs
with no build and no other measurement beside it; a world is made
under `~/.cache/acq-investigation` and never in the tree.

## Report
`TEMPLATE.md`.
