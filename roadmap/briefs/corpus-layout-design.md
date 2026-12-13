# corpus-layout-design — The corpus holds an item's normal form

## Goal
A resident program holds a million items of the owner's mix within
1 GB, after any number of replaced corpora, and answers a search of
them within 100 ms (C229, the million's bar). Every cost the record
measured is one fault: a thing that has an identity is held, compared,
hashed or copied as text. So `Item` stays the document, the corpus
holds its normal form, and identity is a number.

This brief is the design, ruled by the owner on #561. Each build has a
brief of its own with its decisions and done-when: `layout-0` to
`layout-5` (decision 10).

## Inputs
- #202; #95, #556, #557, each with its comment of 2026-12-13.
- `audits/corpus-layout-2026-12/README.md`: the experiments, their
  reports under `reports/`, their programs under `spikes/`. Every
  figure this design rests on is there beside the report that measured
  it, and none is repeated here. `reports/review.md` is the adversarial
  review the shape answers.
- `audits/corpus-memory-2026-12/README.md`: today, and
  `prior/read-surface.md`, what the evaluation reads.
- `roadmap/reviews/corpus-layout-design-brief-b0907d80a.md`: this
  brief's review, whose findings this text answers.
- C98 (a consumer holds the corpus; what a location derives to is kept
  under a key that states what it was derived from; no price is kept),
  C212 (kept bytes are best effort and every failure is a miss), C204
  (a scope may name places), C47 (malformed input is no panic), C122
  and C153 (a behaviour pinned once, a finding joins its surface).
- `crates/acquisition-search/src/corpus.rs`, the module doc, `Held`,
  `Corpus::advance`, `Holder`; `kept.rs`; `answer.rs`, `evaluated`,
  `subject` and `ordered`; `counts.rs`, `field_table`;
  `tests/common/mod.rs`, `held_to_fresh`.

## Decisions
1. **Distinct values are held once, in frozen segments.** A segment is
   a table of strings, each with a role (name, base, template, shown
   text, icon …) so a term reads only its role; of whole lines; of
   whole properties; of the small lists; of classes, categories and
   prices. A corpus holds a list of segments, and the next made from it
   adds at most one. Nothing shared changes after it is published, so a
   search over one corpus never meets the making of the next. The index
   that finds a value's number is the holder's, under the lock it has.
   **What a lineage keeps is bounded:** when its tables hold twice what
   they held at its last whole load, the next corpus is a whole load,
   which makes the segments and the index anew. Ruled out: a table of
   the process, which a reload cannot give back; an append-only table
   shared between corpora, which needs a lock or `unsafe`.
2. **A body is one location's items as its kept bytes say them, and
   nothing else.** A fixed row an item and one run of line and property
   ids, immutable, allocated at its exact size. An id of GGG's form, 64
   hex digits, is its 32 bytes; any other id the tool accepts (a
   test's `r1`) is a symbol, and both come back exactly as given. The
   next corpus carries a body where its key stands.
3. **A placement is what a corpus makes of a location at each load,**
   beside its body: the place said once, the reason an unreadable tab
   type adds, a column of prices, and the names an item takes from
   another location. A reprice writes a column. Nothing is changed
   through a shared pointer, so every `Arc::make_mut` goes. Ruled out:
   the price in the body, which C98 forbids.
4. **A location is a number.** The location table has a row for each
   location the header lists, an empty or retired one and a tab that
   only parents pages among them. `order`, `ranges` and `pages` become
   vectors by it, the index of ids positions sorted by id, `gone`
   sorted fixed rows.
5. **The kept form stays one self-contained block a location:** a body
   with a local table of its values and each value's hash. A load
   reads blocks in batches and maps them into one segment, so it never
   holds the kept file whole. Ruled out: a dictionary kept beside the
   facts, which a block would depend on and its key not state.
6. **The evaluator reads an item through handles.** `ItemRef`,
   `LineRef` and `PropRef` are `Copy`, their fields private, and give
   text, numbers, handles and ids, never a reference to a struct or a
   vector. An `Item` is made for a row that is printed. The one reader
   outside the crate, the window's `picked`, takes a handle too.
7. **A line's shown text is kept, once a distinct line,** not rebuilt
   from its template and numbers by a rule some lines break
   (`reports/census.md`, part 7).
8. **A term is resolved against the distinct values once an ask, and
   the scan is integer tests.** A row with anything unread, or on a
   location whose tab type is unread, takes the general path, so the
   four outcomes of a term are decided in one place. A fast path gives
   every term's outcome on every item, since the terms block counts
   them. An order over every match ranks the distinct values once and
   selects the page asked.
9. **Two oracles, both in the tests' one door.** The reference corpus
   stays today's plain `Held`, compared after decoding, as
   `held_to_fresh` compares now, so a lossy table shows. Each ask is
   answered twice, fast paths off and on, and the whole answers
   compared.
10. **Six steps, each measured alone** into one table,
    `audits/corpus-layout-2026-12/STEPS.md`, a row a step, by
    `measure.py` and `corpus-bytes.rs`; a time is the median of eleven
    warm asks after one untimed, and a bar is met where the whole range
    is under it:

    | Step | What | Bar, at a million of the owner's shape |
    | --- | --- | --- |
    | 0 | The table itself: #557; the owner-shaped million; dirty bytes and the zones beside `footprint`; the id index and `gone` counted; a ninth ask, every item ordered by name | row 0 |
    | 1 | #95, closed at `a04585624` | dirty bytes flat over 40 reloads |
    | 2 | Decision 4, the answer's bookkeeping by it, and a count's buckets keyed by number, not by text. Closes #556 | `empty`, `priced`, `facts`, `counted` under 100 ms; a scoped ask costs no more a place |
    | 3 | Decision 6 over today's layout | bytes and time within 5% of step 2's row |
    | 4 | Decisions 1, 2, 3, 5, 7 | decision 11's; a load and a one-shot ask no slower than step 3's |
    | 5 | Decision 8, a kind of term at a time | all nine asks under 100 ms on one thread |

11. **The memory bar is a resident process's, at its worst.** One
    holder over the owner-shaped million, read as `vmmap`'s dirty
    bytes with what it says was swapped (`footprint` leaves out pages
    that hold live data, `reports/alloc.md`, and dirty leaves out what
    the system compressed, `STEPS.md`, row 0): after 40 loads by turns of membership, and
    while a landed tab's next corpus is made with an ask still
    answering over the last, under 1 GB. So one corpus held is about
    500 B an item, all-in. The owner-shaped world repeats the copy's
    vocabulary, a floor, so the bar is also met with its tables' bytes
    counted once for each copy, the ceiling. The bars are this Mac's;
    Linux and Windows are read once at step 5 and recorded.

## Find first
- `git grep -nE '\.(item|place|class|category|price|site)\b' -- crates/acquisition-search/src`,
  read for a held item's fields: the reads decision 6 moves.
- `git grep -nE '&Held|&Item|&Line|&Property|Corpus::held|\.held\(' -- crates/acquisition-search/src crates/acquisition-window crates/acquisition-verbs`:
  the signatures that lend a struct.
- `git grep -n 'make_mut' -- crates/acquisition-search/src`: what
  decision 3 removes.
- `git grep -n 'coordinate(' -- crates/acquisition-search/src`: the
  string keys decision 4 replaces.

## Done when
- The owner's ruling is recorded (#561, closed with his word), and
  this brief answers its one review.
- `tools/gate.sh --docs` exits 0 on its tree.

## Not in scope
- An allocator for the resident programs (C213's "Not doing" line).
- Whole item bodies shared between items: headroom, taken only if
  step 4 misses its bar.
- Membership `all` within the million's bar: it holds every removed
  item, which C229 does not bound.
- Any change to an answer, a document or the kept file's place.

## Rules
`TEMPLATE.md`. Besides: a step's brief is written when the step before
it has closed, with that step's row as its input.

## Report
`TEMPLATE.md`.
