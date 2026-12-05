# hindsight-1b — The search prices the items it holds, and an ask's split

Step 2 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 1
(`hindsight-1a.md`) put an item's raw note in a column.

## Goal

Pricing a corpus reads no item row a second time and builds no listing
nobody reads: the plan crate has one maker of what the listing state
says of an item, which `listing::resolve` and the search both call. And
one example prints where an ask's time goes, since this machine has no
profiler. No answer changes.

## Inputs

- Decision 4 of `hindsight-1.md`, which this step builds, and decision
  7's reference, which it starts.
- C46 (shared semantics are written once). C108 (what the corpus read
  hands over), amended here: each item's note. C98: `still_at` stays
  where it is. C124: the example opens read-only. C80, C117 (`public`
  is the tab's; a character's item has none).
- `crates/acquisition-plan/src/listing.rs`: `resolve`, `listing()`.
- `crates/acquisition-search/src/price.rs`: `leagues`, `join`,
  `Priced::of` (what it reads of a listing:
  `git grep -n 'listing\.' -- crates/acquisition-search/src/price.rs`).
- `crates/acquisition-store/src/snapshot.rs`: `pricing_snapshot`,
  `read_tabs`, `read_items`, `body_fields_read_sql`.

## Decisions

1. **The split first, alone in its commit**, which changes no pricing
   rule. `crates/acquisition-search/examples/ask-split.rs <store-dir>`
   finds the mock account as `landed-tab.rs` does, opens its facts with
   `Store::open_read_only` (it migrates nothing: `acq store status`
   under the mock migrates your scratch copy first), loads the `pc`
   corpus, answers the empty query at limit 10, and prints one JSON
   object of milliseconds in buckets that share no time: the store's
   stepping of the corpus rows; the derive; class and category; what
   follows the rows (names, order, ranges, ids, pages, coverage); the
   pricing's store read; the pricing's resolution; the prices put on
   the items; the evaluation; the serialization; the whole; and the
   whole less their sum. The load is handed a sink for these, and with
   none it reads no clock: that is how it costs nothing unasked.
2. **One maker, in the plan crate.** What `resolve` builds before its
   item loop becomes a value made once from a snapshot's
   everything-but-items. It answers for one item, given its id, where
   it sits and its raw note with its unread flag, with all a `Listing`
   says but its `subject` and `basis`. `resolve` makes that value and
   calls it per item, adding the two. A tab's game side is made once
   per tab.
3. **The `resolve` of before stays, verbatim, as a test-only reference
   in the plan crate** until the stage closes. A property test holds
   the two to equal reports over generated snapshots: tabs, substashes,
   folders, characters with and without a league, items with notes
   read, unread and absent, rows on every link of a chain, rows that do
   not read.
4. **The store hands the frame**: the snapshot's account, listings,
   tabs, characters and rows as `pricing_snapshot` reads them, by SQL
   that names no `items` (the tabs' counted read stays with those who
   use the count), and stating nothing it did not read. A store test
   holds that. `PricingSnapshot`'s serialized form does not change.
5. **The corpus read hands the note**: `CorpusItem` gains `note` and
   `note_unread` through `body_fields_read_sql` and `BodyFields::of_row`,
   and the search keeps them beside each held item, out of every
   answer.
6. **The search's join** makes one frame per pair of `price::leagues`,
   in its order, its empty-league pair kept, and hands a frame an item
   only where `read_items` would have listed it in that frame's
   snapshot: the realm the frame's; a stash item's league the frame's
   and its tab among the frame's tabs; a character's item where its
   character is among the frame's. The first frame that takes an item
   prices it; one no frame takes is `Priced::uncovered()`; a removed
   one `Priced::removed()`. `show` prices its one item so.
7. **Today's join stays as the search's reference**, named for what it
   is. `Held` and `Corpus` gain `PartialEq`. One helper in
   `tests/common` takes the corpus a successful entry point returned
   (`Corpus::load`, `load_of`, `request.corpus`, `offer.corpus`,
   `holder.corpus`), holds it equal to the reference's, and hands the
   same value back; every such read in the search's tests passes
   through it. Step 4 adds the kept form to this helper.

## Find first

Each finds candidates to inspect.

- `git grep -n 'pricing_snapshot\|read_items\|price::join' -- crates`
- `git grep -n '[^_a-z]resolve(' -- crates`, imports inspected: the
  callers whose answer must not move.
- `git grep -n 'ITEMS_SQL\|body_fields_read_sql\|BodyFields::of_row\|CorpusItem {' -- crates`
- `git grep -n 'Corpus::load\|\.corpus(' -- crates/acquisition-search/tests`
- `git grep -n 'tab_game_side\|with_note\|item_count' -- crates/acquisition-plan/src`

## Done when

- `git grep -n 'pricing_snapshot' -- crates/acquisition-search/src`
  names the reference alone.
- Decision 3's test passes, and fails under a mutant in the maker; the
  helper of decision 7 fails under a mutant in the new join alone (an
  item handed to the wrong frame). Both named in the message, both
  reverted.
- A search test: two leagues hold a tab of one id with different
  `public` and prices, and each item's price and `place.public` are
  its own league's.
- The plan crate's tests pass unchanged, and
  `git diff --name-only b25da1e7 HEAD -- ':(glob)**/goldens/**'`
  prints nothing.
- C108's entry is amended; `python3 -I tools/bothy.py check` passes.
- `tools/gate.sh` exits 0 on the step's tree.
- The last commit's message carries the split's output, with the
  command, over a migrated copy of
  `~/.cache/acq-investigation/worlds/w44000` in your scratch, built
  `--release` into `~/.cache/acq-investigation/target`, three runs at
  decision 1's commit and three at the last. It shows where to cut
  next and is no bar: another agent runs the ask times.

## Not in scope

The kept form, the derived file, `Corpus::advance`, a kept price, any
trim the split suggests, `show`'s other whole-store reads,
`tools/ask-times.py`, a migration from the example. No change to what
`acq price`, `acq search` or `acq show` answers.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world (the mock-session skill).
- A tricky decision is raised to the lead when you meet it (a message
  to the main session); carry on with what does not hang on it, and
  record how it was settled.

## Report

`TEMPLATE.md`.
