# The corpus layout for #202: what was tested, and the design it picks

An investigation of 2026-12-13 at `0ac22080c`, on the owner's MacBook
Air (Apple M4, 32 GB, macOS 27.2.1), toward C229: a million items held
within 1 GB by a resident program, reloads counted, and a search of
them within 100 ms. It follows the measurement beside it,
`audits/corpus-memory-2026-12/README.md`. Seven experiments ran, each
by an agent that returned its report whole (`reports/`) and left its
program (`spikes/`, sources only: none is built, and none is in the
gate). Nothing here is a ruling or a brief. It is what a design brief
for #202 starts from.

Every figure names its report. A figure marked computed or inferred is
not a measurement.

## The finding

Every cost measured is one fault: a thing that has an identity is
held, compared, hashed or copied as text.

| Where | Today | With an identity |
| --- | --- | --- |
| A held item | 62 owned strings, 7,380 B | 251 B: each distinct string, line and property held once (`pages.md`) |
| The empty search at a million | 237 ms, 98% of it `answer::subject` building four place strings a match | 0.28 ms for that work with a place number (`profile.md`, a replica) |
| A count by class | 643 ms, 62% a class name boxed and hashed a match | 2.3 to 2.7 ms (`pages.md`) |
| A line's number, a total, a pattern | 124 to 351 ms, a regex on each line's template for each item | 5.5 to 10 ms: the test run once on each distinct value (`pages.md`) |
| A scope that names places (#556) | 13.5 ms over the owner's copy: `answer::placed` removes duplicates by comparing text, each place against all (`profile.md`) | a number compared |

So the design is one rule. **`Item` is the document, the corpus holds
its normal form, and identity is a number.** A string is a symbol, a
line is a line id, a place is its location's number. A term is asked of
the distinct values once an ask, and the scan over items is integer
tests. An `Item` is made again only for a row that is printed.

## What was measured

- **What repeats** (`census.md`, counts over the owner's 44,008
  items). 141,764 lines are 26,187 distinct whole lines, and 114,625
  properties are 10,498. No item has anything unread. A quarter of the
  items share their whole body with another. Computed: 230 B an item,
  173 to 230 MB at a million, the item's own row 69 to 89% of it.
- **The prototype** (`pages.md`, 1,779 lines). Every item of the
  owner's copy and of the synthetic million decodes back equal, part by
  part. At the owner's copy replicated to a million: 222 B an item by
  accounting, 251 B of footprint, a floor (real places add about 53 B).
  The eight asks, each equal to the crate's answer in its count and its
  first ten, take at most 25 ms on one thread and 10 ms on four.
- **Where the time goes today** (`profile.md`). `empty`, `counted`,
  `priced` and `facts` are bound by serial bookkeeping on the caller's
  thread, not by evaluation. `line`, `total`, `pattern` and `sorted` are
  bound by evaluation, and miss 100 ms on it alone. Ten equal runs on
  four fast and six slow cores cost those four 24 to 34% of their wall
  time (inferred).
- **Why a reloading process grows** (`alloc.md`, `precount.md`). The
  `all` load fills its list of items by push, so the list doubles
  fourteen times, and the macOS allocator never reuses that chain of
  freed blocks. Sized from a count first, the growth stops: over the
  owner's copy the dirty bytes at their most fall from 1,718 MB, still
  climbing at the fortieth load, to 582 MB, flat from the fourth (5.4
  times one corpus to 1.8). The patch is 56 lines (`spikes/precount.patch`).
  The proposed shape does not grow under either allocator.
- **`footprint` under-reads** (`alloc.md`). It leaves out pages the
  allocator once marked reusable, even while they hold live data: 102 MB
  read beside a live heap of 284 MB. The earlier record's "least"
  readings are that. The dirty bytes of `vmmap` and the zones' allocated
  bytes are read beside it from here on.
- **A load from one kept block a location** (`keptload.md`). 13.6 ms
  at the owner's 44,008 items against 90 today, and 239 ms at a million
  against 1,117, every item equal. But the load as built holds the whole
  file while it builds, and peaks at 1.37 to 1.49 GB at a million.

## The data shape

Corrected by the review (`review.md`), which found the first draft
wrong in three places: it kept the price in the block, its tables had no
rule for a search that reads one corpus while the next is made, and its
load figure was another form's.

- **A segment** is a frozen table of distinct values: strings, each
  with a role, so a term reads only the role it asks; lines; properties;
  the small lists; classes, categories, prices. A corpus holds a list of
  segments, and the next corpus made from it adds at most one. Nothing
  shared is changed after it is published. The index that finds a
  value's number is the holder's, under the lock it already has.
- **A body** is one location's items as its kept bytes say them, and
  nothing else: a fixed row an item (its id as 32 bytes, its symbols,
  its numbers) and one run of line and property ids. It is immutable,
  allocated at its exact size, and carried into the next corpus where
  its key stands.
- **A placement** is what a corpus makes of a location at each load,
  beside its body: the place, said once; a column of prices; the few
  names an item takes from another location. A reprice writes a column
  and touches no body, and nothing is changed through a shared pointer.
- **The corpus** is its segments, its bodies and placements in order,
  and the location table: one row a location the header lists, an empty
  or retired one among them, by number. The four maps keyed by four
  owned strings become vectors by that number. The index of ids becomes
  positions sorted by id, and `gone` sorted fixed rows.
- **The kept form** stays one self-contained block a location (C98,
  C212): a body with a local table of its values and each value's hash.
  A load reads blocks in batches and maps their values into a segment.
- **Tables belong to the corpus, never to the process.** A load anew
  makes them anew, and the old go with the old corpus. When a holder's
  tables have doubled since its last whole load, its next corpus is a
  whole load.

## The three questions

1. **Accessors as a step of their own: yes.** `ItemRef`, `LineRef` and
   `PropRef` are copyable handles with private fields that give text,
   numbers, handles and ids, never a reference to a struct. It is the
   one wide change with no change of behaviour, the compiler finds every
   site, and it is what a fast path is checked against afterwards.
2. **The 22% of lines: keep the shown text, once a distinct line.**
   92.7% of them are a plus sign the template lacks and 6.9% decimals
   the number loses, and a rule with a sign and a count of decimals
   rebuilds 99.93%. The text costs about 1 MB over the owner's copy and
   5 to 14 MB at a million (computed). The rule would save that and add
   a second way for shown text to be wrong, with 23 lines it cannot
   rebuild.
3. **A reload and a shared table: do not share it with the process.**
   The question arises only where the table is a global.

## The steps

Each is measured alone with `corpus-bytes.rs` and `measure.py`, and
none but the last changes an answer's time by design.

| Step | What | Expected at a million of the owner's shape |
| --- | --- | --- |
| 0 | The yardstick: #557 for icons and for prices; an owner-shaped million as a local world; dirty and zones read beside footprint; the id index, `gone`, the evaluation's transient and a one-shot ask counted | today's figures on a truer ruler |
| 1 | #95: no list the size of a corpus grown by push, and never two whole corpora built at once | reloads flat, at most 1.8 times one corpus (measured at 44,008 and 113,000) |
| 2 | The location table, and the answer's bookkeeping by its numbers. Closes #556 | empty 237 to about 10 ms, priced 58 to 16, facts 67 to 35, counted 643 to about 60 (computed floors) |
| 3 | The evaluator reads through the handles, over today's layout | bytes and time within 5% |
| 4 | The normal form beneath the handles, the kept form with it, the load in batches | at most 300 B an item held and 500 all-in; a load no slower than today's |
| 5 | Terms resolved against distinct values, a kind at a time, a row with anything unread left to the general path | line, total, pattern and sorted at most 25 ms |

Steps 0 to 2 need no change of layout and bring four of the eight asks
under 100 ms. Two oracles hold steps 4 and 5: the reference corpus
stays today's plain items, compared after decoding, as `held_to_fresh`
compares now; and the tests' one door answers each ask twice, fast
paths off and on, and compares the whole answer.

## What could still miss

- **1 GB.** A search still answering, or the next corpus being made,
  keeps the old one alive, so the bar is about 500 B an item all-in.
  The vocabulary's growth is one account's: plan from the linear
  ceiling. Membership `all` holds every removed item, which C229's
  million does not bound. The load's peak, until it reads in batches.
  Linux and Windows are not measured.
- **100 ms.** The prototype's asks give a count and ten rows; an answer
  also tallies every term four ways, and no world measured has an
  unread item, so the undecided paths are untested. A sort over every
  match. Landing one tab at a million (99 ms today) is not measured in
  the new form. Reading 77,000 kept blocks from SQLite is not measured.
- **The build.** The synthetic worlds give every item its own icon and
  its own price (140 B an item a stash does not pay), so step 0 goes
  first or step 4 cannot be read.

## Rulings this touches

None needs to change for the design to stand. C98's kept form becomes a
body, still found by a key that states what it was derived from. C213's
"Not doing" line on an allocator for the resident programs can stay:
mimalloc with a collect after a corpus is dropped brings today's code to
1.01 to 1.06 times one corpus (`alloc.md`), a safety net and not the
remedy. C229's "counted after it has replaced its corpus many times"
wants its instrument named, since `footprint` under-reads.
