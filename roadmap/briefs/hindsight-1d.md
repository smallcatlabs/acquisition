# hindsight-1d — A location that did not move is carried

Step 6 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 5
(`hindsight-1c.md`) made a live corpus a location at a time
(`git grep -n 'Vec<Arc<Held>>' -- crates/acquisition-search/src`).

## Goal

A holder whose corpus is no longer current makes the next one from it:
a location whose items, place and prices rest on what they rested on
is carried, its `Arc`s shared, and nothing of it is asked of the kept
file, read as rows, decoded, placed or priced. No answer changes: a
corpus made from another equals the one read fresh.

## Inputs

- The stage's bar, one landed tab in under 10 ms at 44,000 items, is
  measured at the stage's close by another agent, not here.
- Where a load's time goes: `git show -s --format=%B 7ad528ca`.
- C98 (the holder, the basis, what is kept and by what key; a location
  with no key is derived from its rows). C46 (one maker of a price).
  C47 (bad input is a structured error, never a panic).
- `crates/acquisition-search/src/`: `corpus.rs` (`gather_kept`,
  `assemble`, `Corpus::read`, `LocationPlace`, `Holder::corpus`),
  `price.rs` (`join`, `Taker`), `kept.rs` (`key`, `slot`).
- `crates/acquisition-plan/src/listing.rs`, `Frame::item`, and its
  whole-report oracle
  `the_frame_answers_each_item_as_the_reference_resolve`
  (`crates/acquisition-plan/unit/tests/listing_before.rs`).
- The oracles: `git grep -n 'fn held_to_fresh\|fn every_load_over_a_moving_store\|fn a_location_whose_digest_is_not_settled' -- crates/acquisition-search/tests`.

## Decisions

1. **One path: `Corpus::advance(&self, store, intent)`**, and
   `advance_split` as `load_split` is to `load`, each inside `reread`.
   The scope is the earlier corpus's own. Under `all` or `removed`, or
   where the store's name or account is not its basis's, it is a load.
   `Holder::corpus` calls it where the corpus it holds is of the scope
   asked and not current, with the request's errors as today;
   `Corpus::load*` are unchanged.
2. **A corpus records how each holding was made**, out of its equality
   as `ids` is, and for a holding of no items too (`ranges` has none
   for it): the key it was read under, the header's reading for it
   (`LocationPlace`), whether every socketed item was named from
   within it, which frame took it with the container value of
   decision 4, and, once per frame, the rows that frame was read with.
   The reference records none.
3. **Inside the facts read a holding is a candidate** where the
   earlier corpus records one at its coordinate, both keys are present
   and equal (two holdings without a settled digest are never equal),
   the `LocationPlace`s are equal and every socket was named from
   within. A candidate is asked of neither the kept file nor the rows.
   Every other holding is made as step 5 makes it.
4. **What a location's prices rest on is a value the plan makes.**
   `Frame` gains the reading of a container — the `location`, the
   chain above an item, the tab's half of the game side and
   `league_unknown` — as a value with equality, and `Frame::item` is
   written through it: an item's answer is a function of its id, its
   note, whether the note was read, that value and the frame's rows.
5. **Outside the facts read**, the frames read as today: a candidate
   is carried, its `Arc`s cloned, where the frame that takes it now is
   the one recorded, its container value is equal, and that frame's
   rows equal the rows recorded for it, compared as values (the
   intent's revision is no evidence: two files can share one). A
   candidate that fails is priced again from clones of its items and
   made new `Arc`s. `join` prices only what is not carried. The basis
   is checked as today before anything is handed over.
6. **`Split` counts** the holdings asked of the kept file, carried,
   and priced again.

## Find first

- Who makes or asks for a corpus:
  `git grep -n 'Corpus::load\|Corpus::read(\|request\.corpus(\|\.corpus(&\|fn corpus(' -- crates ':!crates/acquisition-store'`
- What a block's place and names are made from:
  `git grep -n 'LocationPlace\|holders_in(\|holder_name(\|elsewhere\|ids_of(' -- crates/acquisition-search/src/corpus.rs`
- What an item's price reads:
  `git grep -n 'fn item(\|fn judged(\|fn with_note(\|fn tab_infos\|fn index_rows\|tab_by_id\|fn takes(\|fn price(\|price::join' -- crates/acquisition-plan/src/listing.rs crates/acquisition-search/src`
- That a frame's rows are the intent's alone:
  `git grep -n -A32 'pub fn pricing_frame' -- crates/acquisition-store/src/snapshot.rs`
- What moves a key:
  `git grep -n 'fn key\|fn slot\|items_digest' -- crates/acquisition-search/src/kept.rs crates/acquisition-store/src/corpus.rs crates/acquisition-store/src/digest.rs`

## Done when

- The first commit adds tests alone and passes on the code it found:
  in `crates/acquisition-search/tests/kept.rs`, cases with their
  values asserted for a tab renamed, a tab whose `public` flips, a tab
  whose name starts and stops being a price, a price row written on a
  tab, an item and a folder, and a holder renamed while its gem lies
  in another tab, the other tabs untouched in each.
- In the plan crate, a property over generated frames: where two
  frames give a container the same value and hold the same rows, they
  say the same of every item in it, whole (`ItemListing`).
- `held_to_fresh`, under `live`, also advances from the last live
  corpus its process was given for that store's name and scope, which
  it keeps in a static, and holds the result equal to the reference,
  every id asked. The property keeps one corpus per scope across its
  operations the same way.
- `tests/kept.rs`, through `Holder::corpus` itself, over three tabs
  with items and one with none: after one tab is recorded again with
  the kept file emptied first, every item of the other tabs is the
  earlier corpus's own `Arc` (`Arc::ptr_eq`), the tab's are not, and
  through `advance_split` the rows read are that tab's alone, one
  holding was asked of the kept file and three carried. After a price
  row is written, none is asked or read and each is priced again. A
  second intent file of the same revision and other prices gives the
  fresh answer. A copy of the store at another path shares no `Arc`.
- The unsettled test edits the body a second time, digest still null,
  and advances from the first corpus: the second body is read.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a candidate carried whatever
  its `LocationPlace`; whatever its container value; whatever the
  frame's rows; with a socket named from elsewhere; with neither key
  present; from another store's corpus.
- `git diff --name-only 7ad528ca HEAD -- ':(glob)**/goldens/**'` prints
  nothing. `tools/gate.sh` exits 0 on the step's tree.
- The last commit's message carries `landed-tab`'s and `ask-split`'s
  records whole, each with its command as run. A guide and no bar.

## Not in scope

The decode on workers, the corpus forgotten at exit, `Held`'s shape,
the kept bytes and their key, `derived.rs`, the reference's passes,
what an answer says, `show`'s own read and join, carrying under `all`
or `removed`, a window told which tab landed, `tools/ask-times.py`.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world (the mock-session skill).
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- C98 is amended in the commit that makes it false: the holder makes
  its next corpus from the one it holds.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
