# hindsight-1c — The corpus is made of its locations

Step 5 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 4
made a live load read each location's items from what an earlier reader
kept (`gather_kept` in `crates/acquisition-search/src/corpus.rs`, over
`kept.rs`).

## Goal

A live corpus is put together a location at a time, each location's
items made as one block: kept in the order they lie in, placed by one
reading of the header, and held as `Arc<Held>`, so that step 6 can
carry a location that did not move from one corpus into the next. A
live load makes no pass over every item but the two it still owes: the
price join, and the making of each `Arc`. No answer changes.

## Inputs

- The stage brief's decisions 2, 6 and 7.
- Where the time is: `git show -s --format=%B aecb9a2c` (the split at
  44,000 items) and `git show -s --format=%B 779ae6ab` (what the lead
  timed inside "after rows").
- C98 (what is kept, and by what key). C204 (a place named is read as a
  range of the corpus's items). C103 (place is the store's). C47 (no
  panic on input).
- `crates/acquisition-search/src/corpus.rs`:
  `git grep -n '^fn \|^pub(crate) fn \|^    fn read' -- crates/acquisition-search/src/corpus.rs`
  lists `gather_kept`, `assemble`, `place_of`, `celled`,
  `tab_type_unread`, `as_they_lie`, `name_sockets`, `ranges_of`,
  `ids_of`, and `Corpus::read` with its `Way`.
- `tests/common/mod.rs`, `held_to_fresh`: the oracle every corpus a
  test loads passes through; `tests/kept.rs`; and `tests/rows.rs`,
  `a_places_items_stand_as_they_lie_with_no_sort_asked`.
- An id is held once: `git grep -n 'PRIMARY KEY' -- crates/acquisition-store/src/schema.sql`.
- CI, each gate: `gh run list --branch hindsight --workflow "Gate (Linux)" --limit 1`,
  and `"Gate (Windows)"`. A red run comes first.

## Decisions

1. **The reference does not move.** `Way::Reference`, and the reads
   under `all` and `removed`, keep today's passes over every item
   exactly, their result wrapped as decision 3 needs. Everything below
   is `gather_kept`'s path, and the oracle holds it equal.
2. **The order a location's items lie in is kept; the order of
   locations is not.** Within a location the order is by the cell the
   place gives the item, then its id, and `celled` reads the item's own
   facts alone: a derived location is put in that order before it is
   encoded. Locations stand as the whole read first meets them, which
   is by each one's least item id where a tab's id is in two leagues:
   `gather_kept` reads that from a block's first item today, and must
   take the least id of the block instead, on a kept and a derived
   read alike. The test named above holds this.
3. **`Corpus.items` is `Vec<Arc<Held>>`**, `items()` hands
   `&[Arc<Held>]`, and a `Held` is whole before it is shared. The
   store's callback returns the items owned and unshared with what was
   made from the header; the path outside it joins the prices, checks
   the basis (`still_at`) and only then makes the `Arc`s. Nothing is
   changed through one after.
4. **One reading of the header per location.** What `place_of` takes
   from the header for a location is made once, as a value; an item's
   `Place` is that with its container, what it is socketed in and its
   cell. `place_of` is written through it, so `show.rs` shares the one
   maker.
5. **A location names its own sockets.** An item socketed in another
   is named from its location's own items. One whose parent is not
   there (a gem's row left behind when its holder was fetched
   elsewhere) is named from the whole corpus, and that lookup is made
   only where a location had such an item.
6. **Under `live`, `assemble` reads no item.** `ranges` and the count
   at each location come from the blocks' lengths; the removed count
   and the leagues of removed items are nothing. `ids` is made at
   first use, and `Corpus`'s equality treats it as the function of
   `items` it is. `held_to_fresh` then asks each corpus it loads, the
   second and the reopened too, for every id of the reference by the
   lookup `ids` serves, expects the reference's own item, and expects
   none for an id nobody holds.

## Find first

- The readers of the items, which decision 3 retypes:
  `git grep -n '\.items()\|self\.items\|corpus\.items\b\|&Held\b\|\[Held\]' -- crates`
- What is set on a `Held` after it is made:
  `git grep -n 'iter_mut()\|held\.price\|place\.public\|socketed_in = \|parent\.name' -- crates/acquisition-search/src/corpus.rs crates/acquisition-search/src/show.rs`
- The makers of a place: `git grep -n 'place_of(\|placed(\|celled(' -- crates`
- The index and the ranges:
  `git grep -n 'ranges\|\bids\b\|ids_of\|fn shown' -- crates/acquisition-search/src/corpus.rs`
- Socketed items, both spellings:
  `git grep -n 'socketed_in\|socketedItems' -- crates/acquisition-search crates/acquisition-store/src`
- The orders: `git grep -n 'ORDER BY\|lying\.sort_by\|fn as_they_lie' -- crates/acquisition-store/src/corpus.rs crates/acquisition-search/src/corpus.rs`

## Done when

- The first commit adds tests alone and passes on the production code
  it found: decision 5's case in `tests/kept.rs` (a gem named from a
  holder in another tab), and a page whose `fetched_at` is not its
  tab's, each value asserted.
- `git grep -n 'as_they_lie(\|name_sockets(' -- crates/acquisition-search/src`
  names calls on decision 1's paths alone, and `assemble` under `live`
  has no loop over `items`.
- Three mutants, each with its site, the test command and the test
  that failed, in the message, each reverted: a location kept in id
  order; a parent outside its location left unnamed; a page's fetch
  time read from its tab.
- `git diff --name-only 8b759803 HEAD -- ':(glob)**/goldens/**'` prints
  nothing.
- `tools/gate.sh` exits 0 on the step's tree.
- The last commit's message carries `ask-split`'s output with its
  command, over the migrated copy of the 44,000-item world the lead
  names at launch, built `--release` into
  `~/.cache/acq-investigation/target`: one run to keep, then three.
  It is a guide and no bar: another agent runs the ask times.

## Not in scope

Carrying a location from one corpus to the next (`Corpus::advance`),
reusing a price, a record of how each location was made, the decode on
workers, the corpus forgotten at exit. The store's schema, its digest
and `derived.rs`. How `show` reads the store. Any change to the
reference's passes or to what an answer says. `tools/ask-times.py`.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world (the mock-session skill).
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A tricky decision is raised to the lead when you meet it (a message
  to the main session); carry on with what does not hang on it, and
  record how it was settled.

## Report

`TEMPLATE.md`.
