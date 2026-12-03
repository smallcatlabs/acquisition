# hindsight-1f — An item is made once, where it will be held

The third trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. The first trim (`hindsight-1e.md`) decodes the kept bytes on
workers.

## Goal

A live load makes each item it reads once, in the `Arc<Held>` the
corpus will hold, by the thread that decodes it: placed, its sockets
named from within, whole but its price. Today an item is made three
times over: in a `Vec<Kept>` of its location, then moved into a
`Box<Held>` as it is placed, then into an `Arc<Held>` as it is priced.
No answer changes.

## Inputs

- What the three makings cost: `git show -s --format=%B b12cbae5`
  (placing is 18 ms after one worker and 31 to 34 after eight) and
  `git show -s --format=%B a2a7711d` (88,000 page faults for a 360 MB
  peak, 0.21 to 0.25 s of system time across the threads).
- C98 (what is kept and by what key; bytes that do not decode are a
  miss). C47 (bad input is a miss or a structured error, never a
  panic). `hindsight-1c.md`'s decision 3: nothing is changed through
  an `Arc` a corpus hands out.
- `crates/acquisition-search/src/corpus.rs`: `gather_kept` (the
  `places` it makes before the read, `Lying`, the loop that places a
  block, `holders_in`, `elsewhere`), `Making`, `Corpus::read`'s
  `pricing_put`. `crates/acquisition-search/src/kept.rs`:
  `decode_asked`, `decode`, `Kept`.
- The oracle: `crates/acquisition-search/tests/common/mod.rs`,
  `held_to_fresh`; `tests/kept.rs`,
  `a_landed_tab_is_read_alone_and_every_other_location_is_carried`.

## Decisions

1. **Whoever decodes a location's bytes makes its block.**
   `decode_asked` is handed what to make of a place's bytes, and the
   corpus hands it a maker that reads the items one at a time and
   makes each straight into its `Arc<Held>`: its place from the
   location's header reading (`places`, made before the read as
   today), its cell, the reason its tab's type adds to its unread, and
   what it is socketed in named from the block's own items. It gives
   the block, the places in it of the items whose holder is not among
   them, and its least item id. Bytes that do not read whole are a
   miss, and nothing made of them is kept.
2. **One maker.** A location derived from its rows is encoded and its
   bytes handed to the same maker, which is its read-back; no second
   placing loop is left in `gather_kept`. `kept::decode` stays for the
   codec's tests, `held_to_fresh`'s round trip and
   `examples/kept-decode.rs`.
3. **A corpus being made is `Vec<Arc<Held>>` from the first.**
   `Making` and `Lying` go. What is set after a block is made — a
   socket named from another location, the price and `public` — is
   set through `Arc::make_mut`: in place while the item is this read's
   alone, and on a clone where an earlier corpus shares it (a carried
   location priced again). So the rule of `hindsight-1c.md` holds by
   construction: a corpus already handed out is never changed.
4. **`Split`**: `placing` is what is left on the caller's thread (each
   location's header reading and whether it is carried, the order of
   locations, the ranges, the sockets named from elsewhere). A block's
   making is the decode's: `kept_decode` on the caller's thread, and
   on no bucket on a worker, as the decode is today. The docs say so.

## Find first

- The three makings:
  `git grep -n 'Vec<Kept>\|Box<Held>\|Box::new(\|Arc::new(\|Making::\|Lying::' -- crates/acquisition-search/src/corpus.rs crates/acquisition-search/src/kept.rs`
- What is set on an item after it is made:
  `git grep -n 'parent\.name\|\.price = \|place\.public = \|into_held\|unwrap_or_clone\|make_mut\|get_mut' -- crates/acquisition-search/src/corpus.rs`
- What a maker needs from the read:
  `git grep -n 'LocationPlace\|fn cell_of\|fn tab_type_unread\|fn holders_in\|fn holder_name\|fn lie_in_place' -- crates/acquisition-search/src/corpus.rs`
- Who else calls the decode:
  `git grep -n 'kept::decode\|decode_asked\|kept::encode' -- crates/acquisition-search`

## Done when

- The first commit adds tests alone and passes on the code it found,
  in `tests/kept.rs`: after a price row is written and a holder asked
  again, the corpus it gave before says of every item the price it
  said before (an advance changes nothing of the corpus it is made
  from); and the same for a gem named from a holder in another tab,
  where the holder is renamed and the tab of the gem is carried or
  not.
- `git grep -n 'Making\|Lying\|Box<Held>' -- crates/acquisition-search/src`
  prints nothing, and `gather_kept` has one place where a `Held` is
  made.
- `held_to_fresh` holds every corpus as before, its second load at
  three workers; no golden moves:
  `git diff --name-only a2a7711d HEAD -- ':(glob)**/goldens/**'` prints
  nothing.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a block placed by the header
  reading of the location before it; a socket within the block left
  unnamed; an item of bytes that end early kept in its block; a shared
  item priced in place (`Arc::make_mut` made a write through the
  earlier corpus's own item, by whatever the build allows).
- `tools/gate.sh` exits 0 on the step's tree, `winclippy` included.
- The last commit's message carries, with each command as run: the
  world made by `python3 -I tools/ask-times.py 44000 --runs 2`, copied
  from `~/.cache/acq-investigation/worlds/w44000` to scratch;
  `ask-split` over the copy once to fill and three times after at one
  worker and at the rule, each under
  `/usr/bin/time -f 'wall %e s, user %U s, sys %S s, peak %M KB, faults %R'`,
  the records whole; and `landed-tab` over a second, filled copy. A
  guide and no bar.

## Not in scope

Pricing on workers, a pool, the allocator, the bytes and their key,
`Held`'s and `Item`'s shape, the store, the reference's passes
(`Way::Reference`, `all`, `removed` keep theirs), what an answer says,
`tools/ask-times.py`. Each is a later trim or none.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world; `tools/ask-times.py` makes its own.
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- CI on this branch, a red run first:
  `gh run list --branch hindsight --workflow "Gate (Linux)" --limit 1`,
  and `"Gate (Windows)"`.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
