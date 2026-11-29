# desktop-window-g1 — What the window asks of the search

## Goal

The search answers a keystroke of the read-only window with no window
in it: a league's tabs and characters counted under a query from one
evaluation, the shown item by id from the held corpus with no read of
the store, a currency check that reads one row, and rows ordered by
name. Each is what the design's D3, D4, D7 and D8 ask of the search
(`roadmap/briefs/desktop-window-design.md`, G1; #401), so the window's
own steps write no search rule.

## Inputs

- The design, for its reasons; where it and this brief differ, this
  brief holds. #401, #395 (`show` scans the store for one id), #381
  (the currency check builds the whole header).
- C98 (no search service: a held corpus, checked against its basis
  before every answer), C204 (a scope of places reads those places
  alone), C206 (a window keeps the corpus, the listing and the counted
  tree, each by an equal key), C103 (one deriver: `ShownItem::of` is
  the one maker of a shown item), C100 (one answer shape), C53 (an age
  said at the answer's time), C46 (semantics in Rust), C108 (the
  store's revision), C170 (agent-facing design is the session's),
  C185 (a measurement runs alone), C122 and C153 (where a test lives).
- `crates/acquisition-search/src/`: `places.rs` (`HeldPlaces`,
  `Listing::placed`, `Places::marked`, `queried`, `steady`),
  `answer.rs` (`matched_at`, `matching`, `ordered`, `indices`,
  `BoundView`, `label`), `corpus.rs` (`Corpus`, `is_current`,
  `still_at`, `Basis::of`, `Holder`), `show.rs` (`ShownItem::of`,
  `read_one`), `bind.rs` (`bind_sort`, `bind_value`), `describe.rs`
  (the rows view's words); `examples/scoped-cost.rs`.
- CI on `main`: `gh run list --branch main --workflow "Gate (Linux)"
  --limit 1`, and the same for `"Gate (Windows)"`. A red run is the
  first concern.

## Decisions

Five concerns, each its own commit.

1. **The currency check reads one row (#381).** `Corpus::is_current`
   compares the store's name, `Store::revision()` and the intent's
   revision with the basis, and reads no header. The account is not
   read: it is written only by a response's ingest, which moves the
   revision. Every other component is the build's own constant.
2. **The shown item by id (#395, for a resident corpus).** The corpus
   keeps an index of its items' ids, made at its load after the
   order. A method on `Corpus` takes an id and a time and gives
   `ShownItem::of` the held item, aged at that time; no store is in
   its signature. An id the corpus does not hold is none; an id held
   twice is the first in the corpus's order. `show` and `acq web`'s
   item page are left as they are, so #395 stays open and the commit
   says "part of".
3. **A league held is both its listings.** `HeldPlaces` reads a
   league's tabs and its characters through one `steady`, so both
   listings and the basis are one state, and its `asked` gives both
   documents from one evaluation: the query's request is answered once
   (`matched_at`) and each listing tallies its places from those
   matches. The result equals `Places::tabs` and `Places::characters`
   asked the same at the same time, and refuses what either refuses:
   a corpus of another basis, realm or membership, a query the search
   refuses, a type filter (the characters have none). `Places::tabs`
   and `Places::characters` keep their signatures and their bytes.
   One evaluation is counted by a test-only counter in `matching`, in
   a unit test of `places.rs`.
4. **`name` orders rows.** `sort: name` orders by the `name` a row
   prints (`label`: GGG's name and type line, or the one the item
   has), compared with case aside and then as written; equal names
   stand as they lie in their place, ascending and with `desc`; an
   item with no name is last. It is an order, never a value: it joins
   no `values`, and `values`, `sum` and `count` still refuse `name`.
   `indices` orders as the answer does. Its words in `--describe`
   are the session's (C170), recorded in the commit.
5. **A keystroke timed.** An example writes a store of about 400 tabs
   and 44,000 items with characters holding items, through the
   store's ingest, sharing `scoped-cost`'s writer, and times a
   keystroke over one held corpus: the holder's check, the league
   asked under a query, the rows of the largest tab in view (a scope
   of that tab, a page of rows) and the shown item of the first row;
   the median of twenty of each and their sum.

## Find first

- `git grep -n 'HeldPlaces' -- crates` : the held listing's callers.
- `git grep -n 'matched_at\|matching(' -- crates/acquisition-search/src`
  : every evaluation of a query.
- `git grep -n 'is_current' -- crates` : the check's callers and
  tests.
- `git grep -n 'ShownItem::of\|fn read_one' -- crates/acquisition-search/src`
  : the one maker's callers.
- `git grep -n 'bind_sort\|sort_joined\|fn ordered' -- crates/acquisition-search/src`
  : where a sort is bound, joined and applied.
- `git grep -ln '"sort"\|--sort' -- crates/acquisition-cli/src crates/acquisition-mcp/src`
  : the help that names what a sort takes.

## Done when

- `git grep -n -A12 'pub fn is_current' -- crates/acquisition-search/src/corpus.rs`
  shows no `read_corpus`, and the C98 tests of `tests/answer.rs` and
  `places.rs` pass unchanged. "Closes #381" is in that commit.
- For every item of the seeded world's live corpus, the method of
  decision 2 equals `show`'s item, class, category, price, lines and
  number fields at one time, in JSON, with the store dropped before
  it is asked; an id not held is none.
- For a table of askings (none, a filter, a query, both, a sorting
  view), the held league asked equals the two documents asked apart,
  in JSON; each refusal of decision 3; and the unit test counts one
  evaluation for an asking with a query and none for one without.
- A fixture of items whose names differ in case, share a name across
  two places, carry a type line alone and carry no name, with its
  order typed by hand, ascending and descending; the second page of a
  continuation and `indices` keep it; `values: ["name"]` is refused.
- The references and `--describe` regenerated
  (`ACQ_UPDATE_FIXTURES=1`); `crates/acquisition-mcp/tests/goldens/counted_tasks.txt`'s
  diff is in the commit or the message says no line moved.
- `cargo run --release -p acquisition-search --example <its name> --
  <a scratch directory>` prints each part and the sum, run alone on
  the machine; the commit's message carries the figures.
- `git diff --quiet <the step's first commit>^ -- crates/acquisition-cli/tests/goldens/web`.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The window, its crate, the listener (G2, #400), and the outline
  (D4: W1 makes it from these documents).
- `acq web`'s pages and their goldens; `acq show`'s path; an answer
  that can be abandoned; the corpus's layout (#202); a row's values
  bound (`answer::VALUES`).
- Holding the counted tree between asks: the search holds nothing
  (C204); C206's keeping is the window's.

## Rules

`TEMPLATE.md`. Every `acq` is in a mock world (the mock-session
skill). The example runs with no build or gate running (C185).

## Report

`TEMPLATE.md`.
