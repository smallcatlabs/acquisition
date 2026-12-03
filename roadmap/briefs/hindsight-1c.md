# hindsight-1c — The corpus is made of its locations

Step 5 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 4
made a live load read each location's items from what an earlier reader
kept (`crates/acquisition-search/src/kept.rs`, `gather_kept`).

## Goal

A live corpus is put together a location at a time, each location's
items made as one block: kept in the order they lie in, placed by one
reading of the header, and held as `Arc<Held>`, so that step 6 can
carry a location that did not move from one corpus into the next. What
follows the rows stops costing a pass over every item. No answer
changes.

## Inputs

- The stage brief's decisions 2, 6 and 7.
- Where the time is, at 44,000 items, in the message of `aecb9a2c`:
  after the rows 106 ms and placing 29 ms of an ask of 305. The lead
  timed the 106 once with timers since removed: `as_they_lie` 83 to 85,
  `name_sockets` 14, `ids_of` 5.6, `ranges_of` 3.5, the rest under 1.
- C98 (what is kept, and by what key). C204 (a place named is read as a
  range of the corpus's items). C103 (place is the store's). C47 (no
  panic on input).
- `crates/acquisition-search/src/corpus.rs`: `gather_kept`, `assemble`,
  `place_of`, `celled`, `tab_type_unread`, `as_they_lie`,
  `name_sockets`, `ranges_of`, `ids_of`, `Corpus::read`, `Way`.
- `crates/acquisition-search/tests/common/mod.rs`, `held_to_fresh`: the
  oracle every corpus a test loads passes through; and `tests/kept.rs`.
- `crates/acquisition-store/src/schema.sql`: `items.id` is the primary
  key, so a corpus holds an id once.
- CI: `gh run list --branch hindsight --limit 2`; a red run comes first.

## Decisions

1. **The reference does not move.** `Way::Reference`, and the reads
   under `all` and `removed`, keep today's passes over every item
   (`as_they_lie`, `name_sockets`) exactly, their result wrapped as
   decision 3 needs. Everything below is `gather_kept`'s path, and the
   oracle is what holds it equal.
2. **The order a location's items lie in is kept.** Within a location
   the order is by the cell the place gives the item, then its id, and
   `celled` reads the item's own facts alone. So a derived location is
   put in that order before it is encoded, the bytes hold it, and the
   kept path sorts no corpus: its locations already stand in the whole
   read's order.
3. **`Corpus.items` is `Vec<Arc<Held>>`**, and `items()` hands
   `&[Arc<Held>]`. A `Held` is whole before it is shared: its place,
   the name of what it is socketed in, its price and its tab's `public`
   are set first, and nothing is changed through an `Arc` after. The
   join therefore runs before the items are shared.
4. **One reading of the header per location.** What `place_of` takes
   from the header for a location (its name, its type, its tab where it
   is a page, when it was fetched, remove-only) is made once, as a
   value; an item's `Place` is that with its container, what it is
   socketed in and its cell. `place_of` is written through it, so there
   is still one maker, which `show.rs` shares.
5. **A location names its own sockets.** An item socketed in another
   is named from its location's own items. One whose parent is not in
   its location (a gem's row left behind when its holder was fetched
   elsewhere) is named from the whole corpus afterwards, as today, and
   the path knows which locations had one. Write this case's test
   first, on the code as it stands.
6. **`ranges` comes from the blocks' lengths.** `ids` is made at first
   use. `Corpus`'s equality then treats it as the function of `items`
   it is, and `held_to_fresh` compares `Corpus::shown`'s answer for
   every id of both corpora, so a lookup made differently still fails.

## Find first

Each finds candidates to inspect.

- `git grep -n '\.items()\|corpus\.items\b\|\.items\.iter' -- crates`
- `git grep -n 'iter_mut\|&mut corpus\|held\.price =\|\.public =' -- crates/acquisition-search/src`
- `git grep -n 'place_of\|placed(\|celled(' -- crates`
- `git grep -n 'ranges\b\|\.ids\b\|fn shown' -- crates/acquisition-search/src`
- `git grep -n 'socketed_in' -- crates/acquisition-search/src crates/acquisition-store/src/lib.rs`

## Done when

- Decision 5's test stands in `tests/kept.rs` and passed before any
  other change: its commit is the step's first.
- `git grep -n 'as_they_lie(\|name_sockets(' -- crates/acquisition-search/src`
  names calls on decision 1's paths alone.
- Three mutants, each failing a named test and reverted, named in the
  message: a location kept in id order; a parent outside the location
  left unnamed; a page's fetch time read from its tab.
- `git diff --name-only 690d05a9 HEAD -- ':(glob)**/goldens/**'` prints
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
workers, the corpus forgotten at exit, any change to the reference's
passes or to what an answer says. `tools/ask-times.py`.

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
