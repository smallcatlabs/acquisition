# layout-4 — The corpus holds an item's normal form

## Goal
A resident program holds a million items of the owner's shape within
1 GB at its worst, where it holds 6.9 GB at rest today (`STEPS.md`,
row 3, "Held"). The corpus stops holding a struct an item: it holds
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
- `reports/review.md`: the faults the shape answers. Read findings 1
  to 3 before choosing who owns the index of values.
- `reports/alloc.md`: why nothing here is grown by pushing.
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
   its size. An id of 64 hex digits is 32 bytes, any other a string's
   number, and both read back as given. The next corpus carries a body
   whose key stands, by pointer.
5. **A placement.** What a corpus adds to a body at a load: the price
   and what the site shows, a column each whose unpriced row costs no
   more than 4 bytes; the names an item takes from another location;
   the reason an unread tab type adds. A reprice makes columns and
   touches no body. Every `Arc::make_mut` goes.
6. **A handle lends what is held once and makes the rest.** `class`,
   `category`, `price` and `site` lend from a table. `place` gives a
   `PlaceRef`, `Copy`: the location's row and the item's container,
   cell and holder; a `Place` is made for a row that is printed.
7. **The id index is positions sorted by id; `gone` is sorted rows.**
8. **Equality is of what is said.** Two corpora are equal where their
   items read back equal in order with their placements, whatever
   numbers their segments gave.
9. **`corpus-bytes` says where the bytes are:** a reading of each
   table's and each column's bytes, from their lengths, beside the
   yardstick's readings.

## Find first
- `git grep -n 'make_mut' -- crates/acquisition-search/src`.
- `git grep -nE 'Arc<Held>|Held \{|Held::' -- crates/acquisition-search`:
  where a struct an item is made or kept.
- `git grep -nE '\.(place|class|category|price|site)\(\)' -- crates/acquisition-search/src crates/acquisition-window/src`:
  the lends decision 6 changes.
- `git grep -n 'held_to_fresh' -- crates/acquisition-search/tests`: the
  oracle's door.
- `STEPS.md`, "Row 3": the commands that cut a row.

## Done when
- At `owner-1000000` and `w1000000`, row 4 of `STEPS.md`: Held and the
  id index together are under 500 B an item by dirty bytes; the
  reloads' and the landing's dirty bytes with what was swapped, at
  their most, are under 1,000 MB.
- The same row: no ask's median is over 1.25 times row 3's, and the
  five under 100 ms there stay under it by their whole range; a load
  from the kept file is no more than twice row 3's.
- With each table's bytes counted once a copy of the owner's
  vocabulary (23), Held is still under 500 B an item: the ceiling,
  computed from decision 9's reading and shown.
- The oracle of decision 1 runs in every test that loads a corpus; no
  golden and no expectation changes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- The kept form and the kept file: `layout-4k`, the next brief.
- A term resolved against the tables: step 5. An ask made faster on
  the way is reported.
- An allocator; `unsafe`; a table of the process; membership `all`
  within the bar where a world holds removed items.
- Any change to an answer but its basis's build, or to a document.

## Rules
`TEMPLATE.md`. Besides: the first commit is the types and their module
doc, with nothing reading them; a miss of a bar is reported with the
reading of decision 9, never tuned around; the million's readings are
taken once, at the last code commit, on a machine whose load has
settled (`sysctl -n vm.loadavg`, the first figure under 2).

## Report
`TEMPLATE.md`.
