# hindsight-1 — Derive once: the kept form and its key

Stage 1 of `roadmap/briefs/hindsight.md`, which states its goal and its
oracle. This brief is the shape and the order; a step has a launch or a
brief of its own (`hindsight-1a.md`, `hindsight-1b.md`).

## Goal

An ask reads what an earlier reader derived, a holder takes a landed
tab alone, and no read parses a body for a price, with every answer as
it is today.

## Inputs

- The bars' before: the last block of
  `audits/hindsight-2026-12/ASK-TIMES.md`. Its asks:
  `git grep -n -A12 '^ASKS =' -- tools/ask-times.py`.
- `audits/whole-review-2026-11/reports/performance.md`, H2, H3, H5
  (H1 is since fixed: `is_current` reads one row).
- Amended, each in the commit that makes it false: C98 (no search
  service; its waiting projection), C108 (what the corpus read hands
  over), C124 (the read-only door), C204 (nothing held between asks),
  the first "Not doing" line of `decisions/search.md`. Unchanged: C1,
  C34, C47, C103.
- CI runs both gates on every push
  (`gh run list --branch hindsight --limit 2`); a red run comes first.

## Decisions

1. **The form.** One blob for each live location (tab, substash,
   character), replacing that location's last: for each item in the
   read's order, its `Item` as `derive` gives it, its `Classed`, its
   `Category`, and the raw `note` and `note_unread` the store's columns
   hold (decision 4). A hand-written codec: each type's encoder and
   decoder stand in the module that defines the type and destructure it
   with no `..`, so a new field fails to compile until it is kept, and
   `acquisition-search/src/kept.rs` composes them. A `Category` is kept
   as indices into this build's table. A blob that does not decode,
   an index out of the table, and any failure to open or read the kept
   file are each a miss, never an error. A miss is derived, encoded and
   then decoded, so the first ask and the next read the same bytes.
2. **What is never kept**, and is made at load and at every advance
   from the header read then: `Place`, the unread reasons a place adds
   (`tab_type_unread`), the socketed names, the order, `ranges`, `ids`,
   `pages`, coverage, `gone`, listings, games and prices. Removed items
   are derived fresh. Columns read in place stay held.
3. **The key** is the build's digest (`ACQ_SEARCH_BUILD`), the
   location's coordinate, every header field its rows are selected or
   joined by, and the store's digest of its content: SHA-256 over its
   live item rows in id order, every column but `removed_at`, each
   field length-prefixed and a null distinct from an empty one. The
   digest is nulled by a trigger on any write of an item row, for the
   row's old and new location, and on any write of a column the live
   read selects a location's rows by; ingest, `rebuild` and the
   migration recompute the null ones in their own transaction. Null is
   no key: a writer that forgets costs a derivation and never a stale
   answer.
4. **No read parses a body for a note.** Facts v10 keeps `note`,
   `note_unread`, `inventory_id` and `inventory_id_unread` as columns
   under the digest's rule (a null is unmade, and read from the body:
   `hindsight-1a.md`). The plan crate gains the one maker of everything a
   `Listing` says of an item but its subject and its basis, which
   `listing::resolve` calls and wraps; the search prices its own items
   through it (`corpus.rs` and `show.rs`). No price is kept in this
   stage: step 2 reports what the per-item step costs.
5. **Where.** A SQLite file `<provider dir>/derived/<facts file's name>`
   behind `acquisition-store/src/derived.rs`, opaque bytes, no search
   type; an in-memory store has an in-memory one. One facts snapshot
   gives the header with its digests and, inside that same transaction,
   the rows of the locations that missed and no others; only a key and
   bytes read together are written, after it closes, in one immediate
   transaction, best effort. The file has its own version, and one at
   another is emptied. `Store::rebuild` clears it or is an error that
   names the file; a restore need not, since bytes are read only under
   a key the facts make. A file not proven ours is never written or
   removed. Who migrates
   is unchanged; C124 gains: any door may write the kept derivation.
   No checksum: the facts file has none either.
6. **The holder.** `is_current` stays the check. On a moved revision
   `Corpus::advance` reads the header, rebuilds what decision 2 names,
   derives the locations whose key moved and prices again those whose
   chain moved. `Corpus.items` becomes `Vec<Arc<Held>>`. Reusing a
   price rests on an item's listing depending on its chain and rows
   alone, held by a property test in the plan crate first.
7. **The oracle.** Today's whole load and today's join stay as the
   reference (`Corpus::derived_fresh`), with `PartialEq` on `Corpus`
   and `Held`. Tests hold:
   - `tests/common`'s loader loads fresh, kept and kept again from a
     reopened file, asserts all equal and returns the kept;
   - a reader over a populated file is handed no live row by the store;
   - corpora are compared, not answers: an answer is a function of
     the corpus and the request alone;
   - a listing that changes a tab's type alone changes the answer over
     a warm blob;
   - an advance after an edit never seen reads rows for the missed
     locations alone, and a corpus handed out earlier answers as it did;
   - a proptest over ingest sequences (`hindsight-1a.md`'s, and a
     price write, a dropped write, a garbled blob, an unreadable file)
     holds a one-shot, a carried holder and a reader that skipped
     steps to fresh;
   - the store's: every live location's digest equals one recomputed
     from its rows, and none is null after a commit.
8. **The order**, each step on a green gate, reviewed by Codex:
   1. Facts v10: decision 3's digest and decision 4's columns. Opus.
   2. The join, and an example printing an ask's split by step. Opus.
   3. The codec, its round trip, and its decode timed over 44,000
      items on one thread and on eight. The lead builds 3 and 4.
   4. The derived file and `Corpus::read` through it; the oracle.
   5. `Corpus::advance`. Opus.
   6. Trims, one at a time, each measured by another agent and chosen
      by the measured split: decode in `std::thread::scope` workers;
      the corpus forgotten at exit, in `acq search` alone; the tables
      checked lazily; evaluation in chunks.
   Step 3 decides: above 4 µs an item on one thread, sharing repeated
   strings moves ahead of step 4, and that comes to the lead.

## Find first

Each finds candidates to inspect.

- `git grep -n 'pricing_snapshot\|read_items\|body_strings\|price::join' -- crates`
- `git grep -n 'corpus\.items\|\.items()' -- crates`
- `git grep -n 'FACT_SCHEMA\|fn rebuild\|fn init' -- crates/acquisition-store`
  and `crates/acquisition-store/src/schema.sql`
- `git grep -n -B2 -A2 'serde(skip)\]' -- crates/acquisition-search/src/derive.rs crates/acquisition-search/src/class.rs crates/acquisition-search/src/category.rs`
- `git grep -n 'open_read_only\|Account::open\|fn facts(' -- crates`

## Done when

In the tables `python3 -I tools/ask-times.py` prints, run at the
stage's last commit by an agent that built none of it and appended to
`ASK-TIMES.md` with the commit: at 44,000 items every ask's median is
under 100 ms and one landed tab under 10 ms; every answer mark is the
block's before; the gate green. A cell that misses after step 6 is
named in the close with what the next step would cost, and the lead
then closes the stage on what was reached or brings in a held line.

## Not in scope

Columns read in place, a kept price, `show`'s whole-store pass (H3),
the removed membership's speed. No change to what an answer says.

## Rules

`TEMPLATE.md`, and the programme's "How the work runs here". A builder
commits with `git commit` and never rewrites a pushed commit.

## Report

`TEMPLATE.md`.
