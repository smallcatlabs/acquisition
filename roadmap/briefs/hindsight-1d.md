# hindsight-1d — A location that did not move is carried

Step 6 of `roadmap/briefs/hindsight-1.md`; read it first, and
`roadmap/briefs/hindsight.md` for who decides on this branch. Step 5
(`hindsight-1c.md`) made a live corpus a location at a time, its items
`Arc<Held>`.

## Goal

A holder whose corpus is no longer current makes the next one from it:
a location whose items, place and prices rest on what they rested on
is carried, its `Arc`s shared and nothing of it read, decoded, placed
or priced. One landed tab costs that tab, and the header. No answer
changes: a corpus made from another equals the one read fresh.

## Inputs

- The stage brief's "done when": one landed tab reaches a resident
  holder in under 10 ms at 44,000 items, measured by
  `crates/acquisition-search/examples/landed-tab.rs`, which another
  agent runs.
- Where a load's time goes now: `git show -s --format=%B e2483f04`.
- C98 (the holder, the basis, what is kept and by what key). C46 (one
  maker of a price). C47.
- `crates/acquisition-search/src/corpus.rs`: `gather_kept`,
  `assemble`, `Corpus::read`, `LocationPlace`, `Holder::corpus`,
  `is_current`. `price.rs`: `join`, `Taker`. `kept.rs`: `key`, `slot`.
- `crates/acquisition-plan/src/listing.rs`: `Frame`, `Frame::item`,
  `TabInfo`. `crates/acquisition-store/src/snapshot.rs`:
  `pricing_frame`, whose rows are the intent file's alone.
- `tests/common/mod.rs`, `held_to_fresh`; `tests/kept.rs`, the
  property `every_load_over_a_moving_store_is_the_reference_whatever_was_kept`.

## Decisions

1. **A corpus records how each location's block was made**, beside
   `ranges` and out of its equality as `ids` is: the key it was read
   under (`kept::key`, none where the digest is not settled), the
   header's reading for it (`LocationPlace`), whether every socketed
   item in it was named from the block itself, and what its prices
   rested on (decision 3). A corpus read by the reference, or under
   `all` or `removed`, records none and is never carried from.
2. **`Corpus::read` takes the corpus before it**, where the caller has
   one. It is used only where its store's name, its account, its realm
   and its membership (`live`) are this read's. Inside the facts read a
   location is a candidate where the earlier corpus holds a block at
   its coordinate with an equal key, an equal `LocationPlace` and every
   socket named from within. A candidate is asked of neither the kept
   file nor the rows. Every other location is made as step 5 makes it.
3. **What a location's prices rest on is a value the plan makes.**
   `Frame` gains the reading of a container — the `location`, the
   chain above an item and the tab's half of the game side that
   `Frame::item` takes today — as a value with equality, and
   `Frame::item` is written through it: an item's answer is a function
   of its id, its note, that value and the frame's rows, and the rows
   are the intent's. The search records per block which frame took it,
   if any, and that value.
4. **Outside the facts read**, with the frames read as today: a
   candidate is carried, its `Arc`s cloned, where the intent's revision
   is the earlier corpus's and its recorded value equals the one the
   frames give now. A candidate that fails this is priced again from
   clones of its items (`Held: Clone`), and made new `Arc`s. `join`
   prices only what is not carried. The basis is checked as today
   before anything is handed over.
5. **`Holder::corpus` hands the corpus it holds to the read** where
   the scope is the one asked and it is not current, and holds the
   result. Any other case loads as today. `Corpus::load*` pass none.
6. **`Split` counts** the locations carried and the locations priced
   again, and `ask-split` and `landed-tab` are not otherwise changed.

## Find first

- Who makes a corpus and with what:
  `git grep -n 'Self::read(\|Corpus::read(\|request\.corpus(\|fn corpus(' -- crates`
- What a block's place and names are made from:
  `git grep -n 'LocationPlace\|holders_in(\|elsewhere' -- crates/acquisition-search/src`
- What an item's price reads:
  `git grep -n 'fn item(\|fn judged(\|fn with_note(\|tab_by_id\|fn takes(\|fn price(' -- crates/acquisition-plan/src/listing.rs crates/acquisition-search/src/price.rs`
- That a frame's rows are the intent's alone:
  `git grep -n -A32 'pub fn pricing_frame' -- crates/acquisition-store/src/snapshot.rs`
- What moves a key and what does not:
  `git grep -n 'items_digest\|last_seen' -- crates/acquisition-store/src/corpus.rs crates/acquisition-store/src/schema.sql`

## Done when

- The first commit adds tests alone and passes on the code it found:
  in the plan crate, that `Frame::item` over a frame says of each item
  of the existing fixtures what it says today (a golden or the
  existing `listing` tests, named); in `tests/kept.rs`, cases whose
  values are asserted for a tab renamed, a tab whose `public` flips, a
  tab whose name starts or stops being a price, a price row written on
  a tab, on an item and on a folder, a holder renamed while its gem
  lies in another tab, each with the items of the other tabs untouched.
- `held_to_fresh` carries: where it loads a corpus under `live` it
  also makes one from the corpus the same store last gave it in that
  test, where there is one, and holds it equal to the reference, every
  id asked as step 5 asks. The property keeps one corpus per scope
  across its operations and makes each next one from it.
- `tests/kept.rs` pins the sharing by `Arc::ptr_eq`: after one tab is
  recorded again, every item of every other location is the earlier
  corpus's own `Arc`, the tab's are not, and `Split` says one location
  was read and the rest carried; after a price row is written, no
  location is read and every one is priced again.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a candidate carried whatever
  its `LocationPlace`; whatever its recorded price value; whatever the
  intent's revision; with a socket named from elsewhere; from a corpus
  of another realm.
- `git diff --name-only d16f1dc0 HEAD -- ':(glob)**/goldens/**'` prints
  nothing.
- `tools/gate.sh` exits 0 on the step's tree.
- The last commit's message carries `landed-tab`'s output and
  `ask-split`'s, each with its command, over the worlds the lead names
  at launch. A guide and no bar.

## Not in scope

The decode on workers, the corpus forgotten at exit, any change to
`Held`'s shape, to the kept bytes or their key, to `derived.rs`, to
the reference's passes or to what an answer says. Carrying under `all`
or `removed`. A window told which tab landed: the holder finds it.
`tools/ask-times.py`.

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
