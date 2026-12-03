# hindsight-1e — The kept bytes are decoded on workers

The first trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. Steps 4 to 6 made a live load read each location's items from
kept bytes, a location at a time, and carry a location that did not
move.

## Goal

The bytes a load is handed for the locations it asked of the kept file
are decoded by several threads, so the decode's part of a one-shot ask
falls from about 113 ms at 44,000 items towards what the codec step
measured for eight workers on a process's first run (35 to 43 ms). No
answer changes, and nothing a load returns depends on how many workers
it had or how they were scheduled.

## Inputs

- Where an ask's time goes: `git show -s --format=%B f8338369` (the
  four `ask-split` records). What the decode costs on one thread and on
  eight, alone: `git show -s --format=%B 4b8d3a72`, measured by
  `crates/acquisition-search/examples/kept-decode.rs`, whose `decoded`
  is the shape of worker meant here.
- C98 (bytes that do not decode are a miss, and the location is derived
  from its rows). C47 (bad input is a structured error or a miss, never
  a panic). C15 (the search links no runtime: threads are `std`'s).
- `crates/acquisition-search/src/corpus.rs`, `gather_kept`: the call of
  `store.kept` and the `found` it fills. `kept.rs`, `decode`.
  `crates/acquisition-store/src/derived.rs`, `Store::kept`, which hands
  each value borrowed for the length of one callback.
- The oracle: `crates/acquisition-search/tests/common/mod.rs`,
  `held_to_fresh`, and `tests/kept.rs`.

## Decisions

1. **One function decodes a load's blocks**, in `kept.rs`: it is
   handed each asked location's bytes as they are read and a number of
   workers, and gives back, by the place each was asked at, the items
   or a miss. With one worker it spawns nothing and decodes where it
   stands, as today. `gather_kept` calls it and is otherwise unchanged:
   a miss is derived from its rows as before, and a derived location's
   encode and read-back stay where they are.
2. **`std::thread::scope`, nothing else**: no new dependency, no pool
   kept between loads, no thread that outlives the call. The bytes are
   copied out of the store's callback (they are borrowed for its
   length) and handed to the workers while the store reads on, so the
   read and the decode overlap, and a block's copy is freed when it is
   decoded.
3. **How many workers** is one rule in one place: the lesser of
   `std::thread::available_parallelism()`, eight, and the locations
   asked; one where that cannot be read. A load asked of one location
   (a holder's landed tab) therefore spawns nothing.
4. **The store's connections stay on the caller's thread.** A worker
   touches bytes and the search's tables alone. A worker that panics is
   the load's panic, as a panic in today's decode is.
5. **`Split`**: `kept_read` is the store's read with the copies, from
   its start to its end; `kept_decode` is from the read's end to the
   last block decoded, and, where nothing was spawned, the decode's own
   time as today. Their docs say so. The split gains the number of
   workers a load used.

## Find first

- The one caller and what it fills:
  `git grep -n 'store\.kept(\|kept::decode(\|found\[' -- crates/acquisition-search/src`
- What a worker must be able to hold across threads:
  `git grep -n 'pub struct Kept\|pub struct Item\b\|pub struct Classed\|pub struct Category\|Rc<\|RefCell<\|Cell<' -- crates/acquisition-search/src/kept.rs crates/acquisition-search/src/derive.rs crates/acquisition-search/src/class.rs crates/acquisition-search/src/category.rs`
- The tables a decode reads, and how each is reached:
  `git grep -n 'OnceLock\|LazyLock\|fn category_tables\|fn class_table' -- crates/acquisition-search/src`
- Who calls a load from a thread of a runtime:
  `git grep -n 'spawn_blocking\|block_in_place' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src crates/acquisition-verbs/src`
- The thread rules the checks hold:
  `git grep -n -i 'thread\|tokio\|runtime' -- tools/arch-check.sh`

## Done when

- The first commit adds tests alone and passes on the code it found,
  written against a function of decision 1's signature that decodes on
  the caller's thread: over blocks of the search's fixtures, with a
  block of bytes that do not decode and a block of none among them,
  what comes back is each block's own items at its own place and a
  miss at the spoiled one's.
- Then, in `kept.rs`'s tests, the same holds for 1, 2, 3 and 8 workers
  and for more workers than blocks, each equal to the one-worker
  answer; and a property over generated blocks and worker counts holds
  it.
- `held_to_fresh` loads once more through the kept form with the
  workers forced to more than one where a test's corpus has more than
  one location, by an argument and no environment variable, and holds
  that corpus equal to the reference. Say in the report how the count
  reaches `gather_kept` without changing what a frontend calls.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a decoded block put at the
  place of the one before it; a block that does not decode given as no
  items in place of a miss; the last block handed to a worker dropped.
- `tools/gate.sh` exits 0 on the step's tree, the `winclippy` stage
  included.
- The last commit's message carries `ask-split`'s four records whole,
  with its command as run, and `landed-tab`'s. A guide and no bar:
  another agent measures after you.

## Not in scope

Placing or pricing on workers, a pool, `rayon`, any change to the
bytes, their key or `derived.rs`'s schema, the corpus forgotten at
exit, the tables checked lazily, the reference's passes, what an
answer says, `tools/ask-times.py`. Each is a later trim or none, chosen
by what is measured after this one.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world (the mock-session skill).
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A registry entry this makes false is amended in the commit that
  makes it false; `python3 -I tools/bothy.py check` stays green.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
