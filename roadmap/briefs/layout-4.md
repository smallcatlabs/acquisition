# layout-4 — The corpus holds an item's normal form

## Goal
A resident program holds a million items of the owner's shape within
1 GB at its worst, where today it holds several times that at rest
(`STEPS.md`, row 3, "Held"). The corpus stops holding a struct an item: it holds
each distinct value once and each item as numbers, behind the handles
`layout-3` left. The kept file, what derives an item and every answer
stay as they are; the kept form is the step after this.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`: decisions 1 to 4, 7, 9 and
  11, which this step builds, and 5, which it leaves.
- `audits/corpus-layout-2026-12/README.md`, "The data shape", and
  `spikes/spike-pages.rs`: the shape measured over the same items,
  with what it cost an item and its oracle. A spike, read for the
  shape; `reports/pages.md` says what it did not cover (the unread
  paths, a scope, a landing).
- `audits/corpus-layout-2026-12/reports/review.md`: the faults the
  shape answers. Read findings 1 to 3 before choosing who owns the
  index of values.
- `audits/corpus-layout-2026-12/reports/alloc.md`: why nothing here is
  grown by pushing.
- `roadmap/reviews/layout-4-brief-e366ccd29.md`: this brief's review,
  whose findings this text answers.
- `audits/corpus-layout-2026-12/STEPS.md`, row 3 and "Row 3".
- C98 (the kept form is keyed and holds no price; two corpora of one
  basis are equal), C212 (a kept failure is a miss), C47 (no panic on
  input), C204, C122 and C153, C185, C213 (no allocator).
- `crates/acquisition-search/src/corpus.rs` (the module doc whole;
  `Held`, `Place`, `Corpus`, `Made`, `advanced`, `Holder`, the
  `PartialEq`), `corpus/handle.rs`, `kept.rs`, `price.rs` (`Joined`,
  `Frames`), `tests/common/mod.rs` (`held_to_fresh`).
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **Deriving is untouched and is the oracle.** A location still
   derives to, and decodes from its kept block to, today's structs.
   The corpus makes its normal form from them and drops them, a
   location at a time, so no load holds the structs of more than a
   batch of locations. The tests' reference is those structs: every
   item of every corpus a test loads, read back through
   `ItemRef::document` and its placement, equals what deriving gave,
   in the tests' one door.
2. **Segments.** A segment is frozen tables: strings by role; whole
   lines (source, flags, template, shown text, numbers); whole
   properties; the small lists; classes and categories. A corpus holds
   a list of segments, and a value's number is its place in that
   list's tables, so a number means the same in every corpus that
   carries the segment. The next corpus adds at most one segment.
   When the tables hold twice what they held at the lineage's last
   whole load, the next corpus is a whole load.
3. **The index that finds a value's number is off the ask's path.**
   No ask takes a lock or reads anything a load writes. Two corpora
   advanced from one, at once, are each correct. Who owns the index
   (the holder, the lineage, or nothing, rebuilt from the segments) is
   the builder's, chosen by measuring an advance of one tab.
4. **A body.** One location's items as deriving gave them: a fixed row
   an item and one run of line and property numbers, allocated once at
   its size. An id of 64 lowercase hex digits is 32 bytes, any other
   a string's number, and both read back as given. So `id()` gives an
   `Id`, `Copy`, that equals, hashes, orders and prints as its text
   does, the order between a packed id and a string included; its
   text is made where it is printed. The next corpus carries a body
   whose key stands, by pointer.
5. **A placement.** What a corpus adds to a body at a load: the price
   and what the site shows, a column each whose unpriced row costs no
   more than 4 bytes; the names an item takes from another location;
   the reason an unread tab type adds. A reprice makes columns and
   touches no body. Every `Arc::make_mut` goes.
6. **A handle lends what is held once and makes the rest.** `class`,
   `category`, `price` and `site` lend from a table. `place` gives a
   `PlaceRef`, `Copy`: the location's row and the item's container,
   cell and holder; a `Place` is made for a row that is printed. A
   line or a property that two items share is stored once and is
   still two occurrences: `LineRef::is` and `PropRef::is` say the same
   item and the same position, never the same stored value.
7. **The id index is positions sorted by id; `gone` is sorted rows.**
8. **Equality is of what is said.** Two corpora are equal as today,
   field by field, but that their items are equal where they read back
   equal in order with their placements, whatever numbers their
   segments gave.
9. **`corpus-bytes` says where the bytes are:** a reading of each
   table's and each column's bytes, from their lengths, beside the
   yardstick's readings.
10. **The worst is made to happen.** A mode of `corpus-bytes` lands
    tabs whose items carry texts no segment holds until the lineage's
    tables have doubled and the next corpus is a whole load, with an
    ask still answering over the corpus before it. Its bar, and the
    reloads', is the process's peak footprint as well as the readings,
    since a reading is taken after a load and the peak is during one.
    `yardstick` runs it and `row` cuts its cell.
11. **A location's books are the table's.** What a corpus keeps a
    location (`Made`'s holdings, the ranges, the items at a place, the
    placement's place) is a row or a column by location number, and
    its place is said once, in the location table. No map keyed by a
    coordinate's strings and no allocation a location beyond its body
    and its placement's columns. A fixed row holds nothing its
    location says for all its items, and nothing only a removed item
    has.
12. **What a load frees it gives back.** A load's own transients are
    sized once or reused across locations, so the corpus at rest is
    dirty by little more than the zones hold.

## Find first
- `git grep -n 'make_mut' -- crates/acquisition-search/src`.
- `git grep -nw Held -- crates/acquisition-search`: where a struct an
  item is made, kept or borrowed.
- `git grep -nE '\.(place|class|category|price|site|id|is)\(' -- crates/acquisition-search crates/acquisition-window/src`:
  the lends, the ids and the identities decisions 4 and 6 change.
- `git grep -n 'held_to_fresh' -- crates/acquisition-search/tests`: the
  oracle's door.
- `STEPS.md`, "Row 3": the commands that cut a row.

## Done when
- At `owner-1000000` and `w1000000`, row 4 of `STEPS.md`: Held and the
  id index together are under 500 B an item by dirty bytes; the
  reloads' dirty bytes with what was swapped, at their most, are
  under 1,000 MB, and so is that process's peak footprint.
- The landing's and decision 10's readings and peaks are in the row,
  each cut twice, with the ask answering and with it holding the
  corpus idle. The idle ones are under 1,000 MB. The answering ones
  have no bar here: what an ask allocates while it answers is the
  answer's, measured before this step at more than the corpus it
  reads, and it is `layout-4t`'s to bound.
- The same row against its baseline (row `3`, and at `owner-1000000`
  the settled take, `3 (again)`): no ask's median is over 1.25 times
  the baseline's; an ask whose whole range is under 100 ms there
  stays so. A load from the kept file is recorded with no bar: it
  decodes today's structs and then makes the form, and `layout-4k`
  holds the load's bar.
- The ceiling: with each table's bytes counted once for every copy of
  the owner's items the world holds (its items over the copy's, both
  in the row), Held is still under 500 B an item, computed from
  decision 9's reading and shown.
- The oracle of decision 1 runs in every test that loads a corpus; no
  golden and no expectation changes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The kept form and the kept file: `layout-4k`.
- What an ask allocates while it answers: `layout-4t`, written from
  this step's row.
- A term resolved against the tables: step 5. An ask made faster on
  the way is reported.
- An allocator; `unsafe`; a table of the process; membership `all`
  within the bar where a world holds removed items.
- Whole bodies shared between items that are alike: the design's
  headroom, decided after a miss is reported, never built to avoid
  one.
- Any change to an answer but its basis's build, or to a document.

## Rules
`TEMPLATE.md`. Besides: the first commit is the types and their module
doc, with nothing reading them; a miss of a bar is reported with the
reading of decision 9, never tuned around; the million's readings are
taken once, at the last code commit, on a machine whose load has
settled (`sysctl -n vm.loadavg`, the first figure under 2).

## Report
`TEMPLATE.md`.
