# hindsight-1b — The search prices the items it holds, and an ask's split

Step 2 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 1
(`hindsight-1a.md`) put an item's raw note in a column.

## Goal

Pricing a corpus reads no item row a second time and builds no listing
nobody reads: the plan crate has one maker of what the listing state
says of an item, which `listing::resolve` and the search both call. And
one example prints where an ask's time goes, step by step, since this
machine has no profiler. No answer changes.

## Inputs

- Decision 4 of `hindsight-1.md`, which this step builds, and decision
  7's reference, which it starts.
- C46 (shared semantics are written once, in Rust): the reason for one
  maker. C108 (what the corpus read hands over), amended here: it hands
  each item's `note` and `note_unread` columns. C98 (the check before
  every answer): `still_at` stays where it is. C80 and C117 (a
  substash's `public` is its tab's; a character's item has none).
- `crates/acquisition-plan/src/listing.rs`: `resolve`, its item loop,
  `listing()`, `tab_infos`, `tab_game_side`, `with_note`.
- `crates/acquisition-search/src/price.rs`: `join`, `of_item`,
  `Priced::of`, which reads a listing's `effective`, `game`,
  `manual_problem` and its target, never its subject's other fields or
  its basis. `corpus.rs` and `show.rs` call `join`.
- `crates/acquisition-store/src/snapshot.rs`: `pricing_snapshot`,
  `read_items`; `src/corpus.rs`: `CorpusItem`.

## Decisions

1. **One maker, in the plan crate.** What `resolve` builds before its
   item loop (the currency table, the rows' index, the tabs' chains and
   game sides, the characters) becomes a value made once from a
   snapshot's everything-but-items. It answers for one item, given the
   item's id, where it sits and its raw note with its unread flag, with
   all a `Listing` says but its `subject` and its `basis`. `resolve`
   makes that value and calls it for each item, adding the two; no
   second copy of the item loop's rules exists. A tab's game side is
   made once per tab, not once per item.
2. **The store hands the frame without the items**: the snapshot's
   account, listings, tabs, characters and rows, under the rules
   `pricing_snapshot` reads them by, with `read_items` not run.
   `PricingSnapshot`'s serialized form does not change.
3. **The corpus read hands the note.** `CorpusItem` gains `note` and
   `note_unread`, read by the store's one reader of those columns (a
   row whose columns are not made is read from its body, as
   `read_items` reads it), and the search keeps them beside each held
   item, out of every answer.
4. **The search's join** makes one frame for each pair `join` reads a
   snapshot for today and prices each live item it holds through the
   maker. What today's join covers stays covered and nothing else: an
   item no frame covers is `Priced::uncovered()`, a removed one
   `Priced::removed()`, and a league-less character's item takes the
   first frame that lists its character. `show` prices its one item the
   same way.
5. **Today's join stays as the reference**, reachable from tests and
   named for what it is. `Held` and `Corpus` gain `PartialEq`. Every
   corpus the search's integration tests load and then read comes
   through `tests/common`'s loaders (a test that calls `Corpus::load`
   or `load_of` itself for a corpus moves behind them; one that wants
   the refusal stays), and they load both ways and assert the two
   corpora equal before returning one. `show` has the same check in
   the test that reads a priced item. Step 4 extends this door to the
   kept form, so write it to take a third way.
6. **The split.** `crates/acquisition-search/examples/ask-split.rs`
   takes a mock world's facts file as `landed-tab.rs` does, loads the
   `pc` corpus as an ask does, answers the empty query, and prints one
   JSON object of milliseconds: the header and the rows read; the
   derive; the class and category; the order, ranges, ids and pages;
   the pricing frame; the per-item pricing; the evaluation; the
   answer's serialization; and the whole. Its timing is the load's own,
   through one door that costs nothing measurable when not asked for;
   say how you know. Build it first and commit it alone, so it runs
   over the tree before decision 4 and after.

## Find first

Each finds candidates to inspect.

- `git grep -n 'pricing_snapshot\|read_items\|price::join\|of_item' -- crates`
- `git grep -n 'listing::resolve\|resolve(&' -- crates`: every caller
  whose answer must not move.
- `git grep -n 'CorpusItem {' -- crates`: every maker of a corpus row.
- `git grep -n 'Corpus::load\|Holder::new' -- crates/acquisition-search/tests`:
  the loaders, and the tests that load for themselves.
- `git grep -n 'tab_game_side\|with_note' -- crates/acquisition-plan/src`

## Done when

- `git grep -n 'pricing_snapshot' -- crates/acquisition-search/src`
  names the reference alone.
- The plan crate's tests pass unchanged, and no golden in the workspace
  moves: `git diff --stat` over the step names no file under a
  `goldens/` directory.
- Decision 5's assertion runs under every search test that reads a
  corpus, and it fails where the maker is made to differ (a mutant you
  make and revert, named in the message).
- A plan test holds decision 1's value to `resolve`: over generated
  snapshots (tabs, substashes, folders, characters with and without a
  league, items with notes read, unread and absent, rows that read and
  rows that do not), every item listing `resolve` returns equals the
  maker's answer wrapped in that item's subject and basis.
- C108's entry is amended, and `python3 -I tools/bothy.py check`
  passes.
- `tools/gate.sh` exits 0 on the step's tree.
- The report carries the split's output over a copy of
  `~/.cache/acq-investigation/worlds/w44000` in your scratch, built
  `--release` into `~/.cache/acq-investigation/target`, three runs
  each, at the commit that adds the example and at the step's last.
  They show where to cut next and are no bar: the lead has another
  agent run the ask times.

## Not in scope

The kept form, the derived file, `Corpus::advance`, any kept price, any
trim the split suggests, `show`'s other whole-store reads, and
`tools/ask-times.py`. No change to what `acq price`, `acq search` or
`acq show` answers.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world (the mock-session skill); the world you
  time is a copy in your scratch, which the first open migrates.
- A tricky decision goes back to the lead as a question in your
  report, with the rest of the work carried on.

## Report

`TEMPLATE.md`.
