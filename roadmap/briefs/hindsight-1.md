# hindsight-1 — Derive once: the kept form and its key

Stage 1 of `roadmap/briefs/hindsight.md`, which states its goal, its
oracle and its done-when; they are not repeated here. This brief is the
shape, chosen from two blind designs (Opus and Fable, uncommitted), and
the order it is built in.

## Goal

An ask reads what an earlier reader derived, a holder takes a landed
tab alone, and the price join reads no body, with every answer as it
is today.

## Inputs

- The bars' before: the last block of
  `audits/hindsight-2026-12/ASK-TIMES.md`, from
  `python3 -I tools/ask-times.py`.
- Where the time goes: `audits/whole-review-2026-11/reports/performance.md`,
  H1, H2, H3 and H5.
- Rulings this stage amends, each in the commit that makes it false:
  C98 (no search service; its waiting projection), C108 (what the
  corpus read hands over), C124 (a read never writes or migrates),
  C204 (nothing held between asks), and the first "Not doing" line of
  `decisions/search.md`. Held unchanged: C1 (the crates' edges), C47
  (bad input is an error), C103 (one deriver per fact), C34
  (derivations reproducible from declared inputs).

## Decisions

Both designs chose 1, 3's file, 5 and 7's order; where they differed
the reason is given.

1. **The form.** One blob per live location (tab, substash, character):
   for each item in the read's order its `Item`, `Classed`, `Category`,
   and its raw `note` and `note_unread` as the store's own reader gives
   them. A hand-written codec in `acquisition-search/src/kept.rs`, each
   encoder destructuring its struct with no `..`, so a new field fails
   to compile until it is kept; a decode that fails is a miss. A
   location that misses is derived, encoded and then decoded, so the
   first ask and the next hold the same bytes' reading. Not kept, made
   at load by the functions that make them today: `Place`, the order,
   `ranges`, `ids`, `pages`, coverage, `gone`, listings, games, prices.
   Removed items are derived fresh: the bars are the live membership's.
   Columns read in place stay held, as the programme says.
2. **The key.** The build's digest (`ACQ_SEARCH_BUILD`, which covers
   every source, table and the lock), the location's coordinate, the
   league its rows were joined with, and a digest of its content that
   the store keeps: a column on `tabs` and `characters`, SHA-256 over
   the location's live item rows in id order, every column but
   `removed_at`. Triggers on `items` null it for the old and the new
   location of any row written; ingest, `rebuild` and the migration
   recompute every null one in the same transaction. Null is no key,
   so a writer that forgets costs a derivation and can never serve a
   stale entry. This is a facts schema version. *Against* a stamp read
   from existing columns (one design's, which named this as what it
   would do were a schema change allowed): its soundness is an argument
   about `record`, and a restored or copied file reuses response ids,
   which content cannot.
3. **Where.** A SQLite file `<provider dir>/derived/<facts file's name>`
   behind `acquisition-store/src/derived.rs`, holding opaque bytes and
   naming no search type; an in-memory store has an in-memory one, so
   every test takes the same path. A subdirectory, since a sidecar
   named from the stem could meet another account's facts file. A
   reader writes after its facts transaction closes, in one immediate
   transaction, best effort: busy, full or unwritable skips the write
   and the answer stands. The file has a version of its own, and one at
   another version is emptied. `Store::rebuild` and the restore door
   clear it. C124 becomes: a read writes neither facts nor intent and
   never migrates; it may write the kept derivation.
4. **The price join.** The plan crate gains the per-item maker that
   `listing::resolve` itself then calls, so one function decides; the
   store hands the pricing snapshot without its items; the search joins
   from its own items and their kept notes. No price is kept unless the
   per-item step, measured in step 1, is too dear. *Against* keeping
   prices under a second key now: an annotation changes a price with no
   fact changing, and that invalidation is not worth owning unmeasured.
5. **The holder.** `is_current` stays the check. On a moved revision
   `Corpus::advance` reads the header, rebuilds every structure made
   from it, re-derives the locations whose key moved, re-places those
   whose row or parent's row moved, and prices again those whose chain
   moved. `Corpus.items` becomes `Vec<Arc<Held>>`. Reusing a price
   rests on an item's listing depending on its own chain and rows
   alone: a property test in the plan crate holds that before the
   holder leans on it.
6. **The oracle.** Today's whole load stays as the reference
   (`Corpus::derived_fresh`), with `PartialEq` on `Corpus` and `Held`.
   `tests/common`'s loader loads fresh, kept and kept again, asserts
   all equal and returns the kept, so every test of the crate and the
   trade oracle run over decoded items. A proptest generator over
   ingest sequences (fetches the same, changed, shorter, longer, empty,
   taking an item from elsewhere; listings that retire, revive, rename,
   move a character's league; a price write; `rebuild`; a dropped write
   and a garbled blob) compares a one-shot, a holder carried across and
   a reader that skipped steps against fresh after each. A store
   property: every live location's digest equals one recomputed from
   its rows, and none is null after a commit.
7. **The order**, each step its own commits on a green gate, reviewed
   by Codex where it changes behaviour:
   1. The join reads the corpus's items, and an example prints an
      ask's split by step. Opus builds. Useful alone.
   2. The codec, its round trip, and its decode timed over 44,000
      items on one thread and on eight. The lead builds 2 to 4.
   3. The digest and the derived file.
   4. `Corpus::read` through them; the oracle; the rulings amended.
   5. `Corpus::advance`. Opus builds.
   6. Trims, one at a time, each measured by another agent: decode in
      `std::thread::scope` workers, the corpus forgotten at exit, the
      tables checked lazily, evaluation in chunks.
   Step 2 decides: above 4 µs an item on one thread, sharing repeated
   strings moves ahead of step 3, and that comes to the lead.

Both designs expect two of the eight asks, the computed total and the
pattern over all text, to miss 100 ms on evaluation alone until step
6's last trim; the close says what was reached.

## Find first

- `git grep -n 'pricing_snapshot\|read_items' -- crates`: the join's
  readers and the store's extraction of a note.
- `git grep -n '\.items\b' -- crates/acquisition-search/src crates/acquisition-window crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`:
  what reads `Corpus.items`.
- `git grep -n 'FACT_SCHEMA_VERSION\|fn rebuild\|fn init' -- crates/acquisition-store/src`:
  where a facts version and its migration land.
- `git grep -n 'serde(skip' -- crates/acquisition-search/src`: what
  the answer's serialisation drops and the codec must keep.
- `git grep -n 'open_read_only' -- crates`: every door C124 names.

## Done when

The programme's lines for stage 1, each measured by
`python3 -I tools/ask-times.py` run by an agent that built none of it,
its tables appended to `ASK-TIMES.md`; every answer mark equal to the
block before; the gate green on the stage's tree; each step's commit
naming this brief.

## Not in scope

Columns read in place, a kept price, a learned change rate, `show`'s
whole-store pass (H3), and the removed membership's speed: each is a
held line of the programme or an issue. No change to what an answer
says.

## Rules

`TEMPLATE.md`, and the programme's "How the work runs here". One
difference: a builder commits with `git commit`, signed by the clone's
own configuration, and never rewrites a pushed commit.

## Report

`TEMPLATE.md`.
