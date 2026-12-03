# hindsight-1e — The kept bytes are decoded on workers

The first trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. Steps 4 to 6 made a live load read each location's items from
kept bytes, a location at a time, and carry a location that did not
move.

## Goal

The bytes a load is handed for the locations it asked of the kept file
are decoded by several threads in an ordinary ask, so the read and the
decode together cost less of a one-shot ask than the 134 ms they cost
at 44,000 items. No answer changes, and nothing a load returns depends
on how many workers it had or how they were scheduled.

## Inputs

- Where an ask's time goes: `git show -s --format=%B 6cb87855`. The
  decode alone on one thread and on eight:
  `git show -s --format=%B 4b8d3a72`. That example decodes blobs it
  owns; here the store lends one blob for the length of one callback,
  which is the design question.
- C98 (bytes that do not decode are a miss, derived from the rows).
  C47 (bad input is a miss or a structured error; a panic is for a
  broken invariant alone). C15 (the search links no runtime).
- `crates/acquisition-search/src/corpus.rs`, `gather_kept`: its call
  of `store.kept`, whose callback is handed a place among the slots
  asked (`slots[asked].0` is the holding) and the bytes; and, after
  it, the serial encode and read-back of a derived location, which
  stays. `crates/acquisition-search/src/kept.rs`, `decode`.
- The oracle: `crates/acquisition-search/tests/common/mod.rs`,
  `held_to_fresh`, whose second load is a `Corpus::load_split`.
- CI on this branch, a red run first:
  `gh run list --branch hindsight --workflow "Gate (Linux)" --limit 1`,
  and `"Gate (Windows)"`.

## Decisions

1. **One function in `kept.rs` decodes what a load asked.** It takes
   the number of places asked, a number of workers, and a reader that
   hands it hits, each a place and borrowed bytes, a place at most
   once. It gives back, for every place asked, the items where a hit
   was handed and decodes, a hit of no items included, and a miss
   where none was handed or the bytes do not decode; and the workers
   it used. `gather_kept` calls it, keeps `slots[asked].0`, and is
   otherwise unchanged.
2. **`std::thread::scope` with a spawn that can fail**
   (`std::thread::Builder::spawn_scoped`): no new dependency, no pool,
   no thread that outlives the call. A hit's bytes are copied out of
   the callback and handed over while the store reads on; a copy is
   freed once decoded. A spawn the system refuses is no panic: the
   decode goes on with the workers it has, and on the caller's thread
   with none. A panic inside the decoder is the load's, as today.
3. **How many workers** is one rule in one place: the lesser of
   `std::thread::available_parallelism()`, eight, and the places
   asked; one where that cannot be read. One worker is the caller's
   thread, spawning nothing and copying nothing, as today; nothing
   asked is no worker.
4. **The store's connections stay on the caller's thread.**
5. **`Split`**, its buckets sharing no time. One worker: as today.
   More: `kept_read` is the store's call, hand-over included;
   `kept_decode` is from that call's return to the last block
   decoded. A derived location's encode and read-back stay in
   `kept_decode`. It gains `workers`, the most any read of the load
   used.
6. **The count is an argument for the tests and the measurement
   alone**: `Corpus::load_split_with`, as `load_split` with a number
   of workers, and `ask-split <dir> [workers]`. Every other caller
   gets decision 3's rule and calls nothing new.

## Find first

- The call to move, and the read-back that stays:
  `git grep -n 'store\.kept(\|kept::decode(\|kept::encode(' -- crates/acquisition-search/src`
- What a worker holds across threads:
  `git grep -n 'pub struct Kept\|pub struct Item\b\|pub enum Classed\|pub struct Category\|Rc<\|RefCell<\|Cell<' -- crates/acquisition-search/src/kept.rs crates/acquisition-search/src/derive.rs crates/acquisition-search/src/class.rs crates/acquisition-search/src/category.rs`
- The tables a decode reaches:
  `git grep -n 'fn kept\|fn ids()\|fn category_tables\|fn class_table' -- crates/acquisition-search/src/category.rs crates/acquisition-search/src/class.rs crates/acquisition-search/src/corpus.rs`
- The dependency rule: `git grep -n 'acquisition-search' -- tools/arch-check.sh`

## Done when

- The first commit moves today's serial decode into decision 1's
  function, called by `gather_kept` with one worker, and adds its
  tests: three places asked where only the middle is handed, and its
  bytes hold no items, give a miss, no items, a miss; a hit whose
  bytes do not decode is a miss at its own place; nothing asked gives
  nothing.
- Then the same cases, and a property over generated blocks, places
  handed and worker counts, hold for 1, 2, 3 and 8 workers and for
  more workers than places, each equal to the one-worker answer.
- `held_to_fresh`'s second load, under `live`, is made through
  `load_split_with` at three workers, held equal to the reference as
  today, and its split says more than one worker was used wherever
  more than one place was asked.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a decoded block put at the
  place before its own; bytes that do not decode given as no items; the
  last hit handed over dropped.
- `tools/gate.sh` exits 0 on the step's tree, `winclippy` included.
- The last commit's message carries, with each command as run: the
  world made by `python3 -I tools/ask-times.py 44000 --runs 2`, copied
  from `~/.cache/acq-investigation/worlds/w44000` to scratch with its
  `mock/derived` removed; `ask-split` over it once to fill and three
  times after, at one worker and at the ordinary rule, the records
  whole, with `kept_read + kept_decode` and `whole` set side by side;
  and `landed-tab` over a second copy. A guide and no bar.

## Not in scope

Placing or pricing on workers, a pool, `rayon`, how a frontend
schedules a load, the store's callback and `derived.rs`, the bytes and
their key, the corpus forgotten at exit, the tables checked lazily,
evaluation in chunks, the reference's passes, what an answer says,
`tools/ask-times.py`. Each is a later trim or none.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world; `tools/ask-times.py` makes its own.
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A registry entry this makes false is amended in the commit that
  makes it false; `python3 -I tools/bothy.py check` stays green.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
