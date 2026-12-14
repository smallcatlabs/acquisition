# layout-4t — What a landing, an ask and a load allocate and let go

## Goal
A resident program stays within 1 GB at a million items of the owner's
shape through its worst moment: a tab landing, by a whole load, while
an ask answers. The corpus at rest is within the bar since `layout-4`
(`STEPS.md`, row 4). What is over it is what is allocated and let go:
a landing of one tab costs more than the whole corpus it advances, an
ask more than the corpus it reads, and what a load frees stays dirty.
After this step each costs in proportion to what it changes or
returns.

## Inputs
- `audits/corpus-layout-2026-12/STEPS.md`, row 4 and "Row 4": the
  figures, where the bytes are, and the misses carried here by name.
- `git log -1 0e86759c8` (the close of `layout-4`) and
  `git log -1 6ff29dc68`, where the second builder says what the gap
  from the zones to dirty is made of and which two shapes did not
  close it.
- `roadmap/briefs/corpus-layout-design.md`, decision 11: the bar.
- `audits/corpus-layout-2026-12/reports/alloc.md`: what macOS's
  allocator keeps, and why a vector grown by pushing costs twice.
- C98, C204, C212, C47, C185, C213 (no allocator in a resident
  program or an example), C122 and C153.
- `crates/acquisition-search/src/corpus.rs` (`advanced`,
  `gather_kept`, `read`, `Holder::corpus`), `corpus/form.rs`
  (`Fixed`, `Making`), `answer.rs` (`matching`, `on_runs`, `ordered`,
  the rows), `counts.rs`, `price.rs` (`Frames`);
  `crates/acquisition-store/src/corpus.rs` (`read_corpus_of`, what a
  read hands over for a location whose key stands).
- `roadmap/reviews/layout-4t-brief-07f989b44.md`: this brief's
  review, whose findings this text answers.
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **Measured before it is changed, and the mechanism is the
   record's.** The step's first commit is a record,
   `audits/corpus-layout-2026-12/reports/transients.md`: for one
   landing of a tab, for a whole load, and for each ask `corpus-bytes`
   times (its `asks()`), at a quarter of the million or more, the
   bytes allocated and the peak live over the corpus at rest, by call
   site, largest first, with the command that read each. It is read
   by instrumentation outside the tree: macOS's `MallocStackLogging`
   with `malloc_history`, or a counting allocator in a copy of the
   example kept in scratch, as `reports/alloc.md`'s was. Decision 6
   is about what the tree ships, not about this. The record then
   says, for each of decisions 2 to 5, the mechanism chosen through
   the calls and types there are, before it is built: this brief
   states properties, and two shapes are known not to hold one
   (`6ff29dc68`). Every change names the line of the record it
   removes, and the record's last section is the same readings after.
2. **A landing allocates for what landed.** An advance that carries a
   location reads nothing of its rows and makes nothing an item of it;
   what is by item across the corpus (where each item lies, the index
   of ids) is carried or made in one allocation of its size. The
   pricing frame is read for what must be priced again.
3. **An ask allocates for what it returns.** Matching keeps a number a
   match and no vector a match; an order ranks numbers; a count's
   piles are sized by its buckets. What a worker needs it sizes once
   a run and reuses.
4. **A load's peak is the corpus and a batch.** What a whole load
   reads beside the corpus (the header, the holdings, the frame) is
   freed before the corpus is made or is of a size the corpus then
   fills.
5. **The fixed row holds what most items have.** A field few items
   have is a side column found by the item; a word of a small
   vocabulary (rarity, frame, container) is a narrow number with one
   value that says "read the table", so a spelling outside the
   vocabulary reads back as given. Which fields, the record says, from
   how many items have each. The oracle holds every field as before.
6. **The worst ask is found, not assumed.** `landing` and `doubling`
   take the ask that answers beside them by name, and the yardstick
   runs them with `empty` and with the ask the record shows to
   allocate most.
7. **The ceiling is cut, not typed.** `measure.py` prints the table
   of where the bytes are and the ceiling from a world's readings, as
   row 4's section computes it, the id strings left out of what is
   multiplied.
8. **No allocator and no `unsafe`.** If a bar cannot be met without
   one, the record says what the same run reads under
   `MallocLargeCache=0` and under mimalloc in a spike outside the
   tree, and the step stops there: C213 is the owner's.

## Find first
- `git grep -nE 'Vec|[.]collect|vec!' -- crates/acquisition-search/src/answer.rs crates/acquisition-search/src/counts.rs`:
  every place an ask may make a vector, to be read against the
  record.
- `git grep -nE 'fn (advanced|gather_kept|read)[[:space:]]*[(]' -- crates/acquisition-search/src/corpus.rs`:
  the advance's path.
- `STEPS.md`, "Row 4": the commands that cut a row.

## Done when
- Row 4t of `STEPS.md` at `owner-1000000` and `w1000000`: the
  landing's and the worst's dirty bytes with what was swapped, and
  each process's peak footprint, are under 1,000 MB, the ask idle,
  `empty` answering and the record's worst ask answering alike; the
  reloads' stay under it.
- The same row: Held and the id index are under 500 B an item by
  dirty at both worlds, and at `owner-1000000` with its tables counted
  once for each copy of the owner's items, as decision 7's command
  prints it.
- No ask's median is over 1.1 times row 4's, and one whose whole
  range was under 100 ms there stays so.
- `reports/transients.md` holds its before and its after.
- The oracle runs as it did; no golden and no expectation changes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The kept form and the load's time: `layout-4k`.
- A term resolved against the tables, an ask made faster: step 5.
- Whole bodies shared between like items; a table of the process.
- Membership `all` within the bar where a world holds removed items,
  and any pruning of what left.
- Any change to an answer but its basis's build, or to a document.

## Rules
`TEMPLATE.md`. Besides: a rehearsal at a quarter of the million
decides nothing by projection, since row 4 read better than its
rehearsals: where a change is made and the gate is green, the million
is taken; a measurement begins with `sysctl -n vm.loadavg`'s first
figure under 2, nothing building beside it.

## Report
`TEMPLATE.md`.
