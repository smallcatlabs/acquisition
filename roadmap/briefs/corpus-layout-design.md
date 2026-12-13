# corpus-layout-design — The corpus holds an item's normal form

## Goal
A resident program holds a million items of the owner's mix within
1 GB, after any number of replaced corpora, and answers a search of
them within 100 ms (C229, the million's bar). Today an item costs
7,380 B and the slowest measured ask 576 ms. Every cost measured is one
fault: a thing that has an identity is held, compared, hashed or copied
as text. So `Item` stays the document, the corpus holds its normal
form, and identity is a number.

This brief is the design. Each build has a brief of its own with its
decisions and done-when: `layout-0` to `layout-5` (decision 10).

## Inputs
- #202; #95, #556, #557, each with its comment of 2026-12-13.
- `audits/corpus-layout-2026-12/README.md`: seven experiments, their
  reports under `reports/`, their programs under `spikes/`. Every
  figure below is that record's and is cited there to its report.
  `reports/review.md` is the adversarial review this design answers.
- `audits/corpus-memory-2026-12/README.md`: today, and
  `prior/read-surface.md`, what the evaluation reads.
- C98 (a consumer holds the corpus; what a location derives to is kept
  under a key that states what it was derived from; no price is kept),
  C212 (kept bytes are best effort and every failure is a miss), C204
  (a scope may name places), C47 (malformed input is no panic), C122
  and C153 (a behaviour pinned once, a finding joins its surface).
- `crates/acquisition-search/src/corpus.rs`, the module doc, `Held`,
  `Corpus::advance`, `Holder`; `kept.rs`; `answer.rs`, `evaluated` and
  `subject`; `tests/common/mod.rs`, `held_to_fresh`.

## Decisions
1. **Distinct values are held once, in frozen segments.** A segment is
   a table of strings, each with a role (name, base, template, shown
   text, icon …) so a term reads only its role; of whole lines; of
   whole properties; of the small lists; of classes, categories and
   prices. A corpus holds a list of segments, and the next made from it
   adds at most one. Nothing shared changes after it is published, so a
   search over one corpus never meets the making of the next. The index
   that finds a value's number is the holder's, under the lock it has.
   Ruled out: a table of the process, which a reload cannot give back;
   an append-only table shared between corpora, which needs a lock or
   `unsafe`.
2. **A body is one location's items as its kept bytes say them, and
   nothing else.** A fixed row an item (its id as 32 bytes, its
   symbols, its numbers) and one run of line and property ids,
   immutable, allocated at its exact size. The next corpus carries a
   body where its key stands.
3. **A placement is what a corpus makes of a location at each load,**
   beside its body: the place said once, the reason an unreadable tab
   type adds, a column of prices, and the names an item takes from
   another location. A reprice writes a column. Nothing is changed
   through a shared pointer, so every `Arc::make_mut` goes. Ruled out:
   the price in the body, which C98 forbids and which made a reprice
   rebuild a league.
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
   vector. An `Item` is made for a row that is printed.
7. **A line's shown text is kept, once a distinct line,** not rebuilt
   from its template and numbers: 5 to 14 MB at a million against a
   rule that 23 of the owner's lines already break.
8. **A term is resolved against the distinct values once an ask, and
   the scan is integer tests.** A row with anything unread, or on a
   location whose tab type is unread, takes the general path, so the
   four outcomes of a term are decided in one place. A fast path gives
   every term's outcome on every item, since the terms block counts
   them.
9. **Two oracles, both in the tests' one door.** The reference corpus
   stays today's plain `Held`, compared after decoding, as
   `held_to_fresh` compares now, so a lossy table shows. Each ask is
   answered twice, fast paths off and on, and the whole answers
   compared.
10. **Six steps, each measured alone** by `corpus-bytes.rs` and
    `measure.py`, at the owner's copy and at a million:

    | Step | What | Bar |
    | --- | --- | --- |
    | 0 | The yardstick: #557 for icons and prices; an owner-shaped million, local; `vmmap`'s dirty bytes and the zones beside `footprint`; the id index, `gone`, the evaluation's transient and a one-shot ask counted | the record's figures read again |
    | 1 | #95: no corpus-sized list grown by push | dirty bytes flat over 40 reloads |
    | 2 | Decision 4, and the answer's bookkeeping by it. Closes #556 | `empty`, `priced`, `facts`, `counted` under 100 ms; a scoped ask costs no more a place |
    | 3 | Decision 6 over today's layout | bytes and time within 5% |
    | 4 | Decisions 1, 2, 3, 5, 7 | 500 B an item all-in; a load and a one-shot ask no slower than today |
    | 5 | Decision 8, a kind of term at a time | every ask under 100 ms on one thread |

11. **The bar is 500 B an item, all-in,** since a search still
    answering or the next corpus being made keeps the last alive.
    Memory is read as dirty bytes and the zones' allocated bytes:
    `footprint` leaves out pages that hold live data.

## Find first
- `git grep -nE 'held\.(item|place|class|category|price|site)' -- crates/acquisition-search/src`:
  the reads decision 6 moves.
- `git grep -n 'make_mut' -- crates/acquisition-search/src`: what
  decision 3 removes.
- `git grep -nE '\.items\(\)|Held \{' -- crates`: who builds or walks
  a held item outside the evaluator.
- `git grep -n 'coordinate(' -- crates/acquisition-search/src`: the
  string keys decision 4 replaces.

## Done when
- The owner has ruled on this brief, and `layout-0`'s brief is
  committed.
- Each later step's brief is written when the step before it has
  closed, with that step's measured figures as its inputs.

## Not in scope
- An allocator for the resident programs (C213's "Not doing" line
  stands: the pattern is the remedy).
- Whole item bodies shared between items, a quarter of the owner's:
  headroom, taken only if step 4 misses its bar.
- Membership `all` within the million's bar: it holds every removed
  item, which C229 does not bound.
- Any change to an answer, a document or the kept file's place.

## Rules
`TEMPLATE.md`.

## Report
`TEMPLATE.md`.
