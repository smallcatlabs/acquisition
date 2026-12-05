# hindsight-1f — An item is made once, where it will be held

The third trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. The first trim (`hindsight-1e.md`) decodes the kept bytes on
workers.

## Goal

A live load puts each item it decodes straight into the `Arc<Held>`
the corpus will hold, on the thread that decodes it: placed, its
sockets named from within its location, whole but its price. Today a
decoded item sits first in a `Vec<Kept>` of its whole location, is
moved into a `Box<Held>` as it is placed, and moved again into an
`Arc<Held>` as it is priced. No answer changes.

## Inputs

- The measurements this trim was chosen by, and what they do and do
  not attribute: `git show -s --format=%B 65f48029`, `528e3a0a` and
  `84f54fc1`. That the three storages are the cost is the lead's
  reading of them, which this trim tests.
- C98 (what is kept and by what key; bytes that do not decode are a
  miss, and a location is then derived from its rows). C47 (bad input
  is a miss or a structured error, never a panic). `hindsight-1c.md`'s
  decision 3: nothing is changed through an `Arc` a corpus hands out.
- `crates/acquisition-search/src/corpus.rs`: `gather_kept` (the
  `places` it makes before the read, one per holding; `slots`, which
  maps a place asked of the kept file to its holding; the derived
  path's `(None, _) => derived`; the loop that places a block;
  `Lying::least`), `Making`, and `Corpus::read`'s `pricing_put`.
  `crates/acquisition-search/src/kept.rs`: `decode_asked`, `decode`,
  `Reader::count`, `MOST_RESERVED`.
- The oracle: `crates/acquisition-search/tests/common/mod.rs`,
  `held_to_fresh`; `crates/acquisition-search/tests/kept.rs`.

## Decisions

1. **One placement, fed one `Kept` at a time.** It makes the item's
   `Arc<Held>`: its place from its holding's header reading, its cell,
   the reason its tab's type adds to its unread; and, once the block
   is whole, names what each item is socketed in from the block's own
   items and notes those whose parent item is not among them.
2. **The kept bytes are read as a sequence of items**, each handed to
   the placement before the next is decoded, by the thread that
   decodes. `kept::decode` collects from that same sequence, so the
   count's check, the cap on what is reserved and the bytes left over
   are the ones its tests hold. Bytes that end early or leave some
   over are a miss, and the block begun from them is dropped.
3. **`decode_asked` is handed what to make of a place's bytes.** For a
   hit that is the header reading of the holding asked there,
   `places[slots[asked].0]`, never `places[asked]`: a carried holding
   before it moves one and not the other.
4. **A location derived from its rows** is encoded and its bytes read
   back through the same sequence into the same placement. Where the
   read-back fails, the derived items themselves are fed to it, as
   `(None, _) => derived` gives them today, and nothing is kept.
5. **A corpus being made is `Vec<Arc<Held>>` from the first.**
   `Making` and `Lying` go. What is set after a block is made — a
   socket named from another location, the price and `public` — is
   set through `Arc::make_mut`: in place while the item is this read's
   alone, on a clone where an earlier corpus shares it. The order of
   locations asks a block's least item id only where two tie on kind,
   id and realm, as today.
6. **`Split`**: `placing` is what is left on the caller's thread; a
   block's making is the decode's, in `kept_decode` on the caller's
   thread and on no bucket on a worker. The docs say so.

## Find first

- Where an item is stored on its way:
  `git grep -n 'Vec::<Kept>::kept\|Vec<Kept>\|Box<Held>\|Making::\|Lying::\|map(Arc::new)\|Arc::new(held' -- crates/acquisition-search/src/corpus.rs crates/acquisition-search/src/kept.rs`
- What is set on an item after it is made:
  `git grep -n 'parent\.name\|held\.price\|place\.public\|place\.cell\|into_held\|unwrap_or_clone' -- crates/acquisition-search/src/corpus.rs`
- What the placement needs, and the two indices:
  `git grep -n 'LocationPlace::of\|places\[\|slots\[\|hit(asked\|fn cell_of\|fn tab_type_unread\|fn holders_in\|fn lie_in_place' -- crates/acquisition-search/src/corpus.rs`
- Every decode:
  `git grep -n 'decode(\|decode_asked(\|fn count' -- crates/acquisition-search/src/kept.rs crates/acquisition-search/src/corpus.rs crates/acquisition-search/tests crates/acquisition-search/examples`

## Done when

- The first commit adds tests alone and passes on the code it found,
  in `tests/kept.rs`, each through `Holder::corpus`: after a price row
  is written and the holder asked again, the corpus it gave before
  still says each item's earlier price and the new one says the new;
  the test of an item renamed while its gem lies in another tab also
  reads the earlier corpus after the advance, and asserts both names.
- `git grep -n 'Making\|Lying\|Box<Held>' -- crates/acquisition-search/src`
  prints nothing; `gather_kept` and what it calls make a `Held` in one
  place; and no `Vec<Kept>` of a location is made where its bytes
  decode.
- `held_to_fresh` holds every corpus as before, its second load at
  three workers; and
  `git diff --name-only 528e3a0a HEAD -- ':(glob)**/goldens/**'` prints
  nothing.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: a hit placed by
  `places[asked]`, over a store whose first holding is carried; a
  socket within the block left unnamed; bytes that end early giving
  the items read so far; a shared item whose new price is not put
  (`Arc::get_mut` in place of `make_mut`, a `None` skipped).
- `tools/gate.sh` exits 0 on the step's tree, `winclippy` included.
- The last commit's message carries, with each command as run and
  every variable it uses defined: the world made by
  `python3 -I tools/ask-times.py 44000 --runs 2`, copied from
  `~/.cache/acq-investigation/worlds/w44000` to scratch, the copy's
  `mock/derived` removed; the release `ask-split` run directly, under
  `/usr/bin/time -f 'wall %e s, user %U s, sys %S s, peak %M KB, faults %R'`,
  once to fill (it must say it read 44,000 rows) and three times after
  at one worker and at the rule (each must say it read none), the
  records whole; and `landed-tab` over a second copy made after the
  fill. A guide: the lead measures after you, and the stage's bar is
  another agent's at its close.

## Not in scope

Pricing on workers, a pool, the allocator, which locations are carried
and why, the number of workers, their queue and what a refused spawn
does, the bytes and their key, `Held`'s and `Item`'s shape, the store,
the reference's passes (`Way::Reference`, `all` and `removed` keep
theirs), what an answer says, `tools/ask-times.py`.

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
