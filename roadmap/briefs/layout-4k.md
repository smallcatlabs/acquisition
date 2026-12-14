# layout-4k — The kept form is a body with its own table

## Goal
A load from the kept file is as fast as it was before the corpus held
the normal form, and holds no more than the corpus it makes and a
batch. Today a kept block decodes to the structs deriving made, and
the load then makes the normal form from them on one thread, so a load
takes three times what it did (`STEPS.md`, rows 3 and 4t, "Load"). A
kept block becomes what the corpus holds of a location: its body, with
a table of the values it names and each value's hash, so a load finds
each value's number and copies rows. And a whole load is the last
thing over the million's memory bar: forced while the heaviest ask
answers, it reads at the bar and not under it, by the large blocks it
frees and the system's allocator keeps (`STEPS.md`, "Row 4t"). This
step makes that load anew, so it decides what blocks it frees.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`, decision 5.
- `audits/corpus-layout-2026-12/reports/keptload.md` and
  `spikes/spike-keptload.rs`: the shape measured over the prototype's
  form, its times by phase, its file's size and its load's peak, which
  held the file whole. A spike, read for the shape.
- `audits/corpus-layout-2026-12/STEPS.md`, rows 3 and 4t and their
  sections; `reports/transients.md`, "A whole load".
- C98 (a kept block is found only by a key equal to everything it was
  derived from, and holds no price), C212 (kept bytes are best effort:
  every failure is a miss, and a write that fails loses nothing), C47
  (bytes that do not decode are a miss, never a panic), C122 and C153,
  C185.
- `crates/acquisition-search/src/kept.rs` (the module doc whole: each
  type keeps itself, no version, a miss on any fault, `MOST_RESERVED`),
  `corpus/form.rs` (`Body`, `Fixed`, `Rare`, `Making`, `Tables`),
  `corpus.rs` (`gather_kept`, `read`), `acquisition-store/src/derived.rs`.
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **A block is a location's body and the values it names.** The fixed
   rows and the run as the corpus holds them, their numbers local to
   the block; then each value the block names, once, with the hash the
   corpus's index finds it by, a value that names others (a line its
   texts, a list its members) naming them by local number. A block
   decodes alone: it names no other block and no number of any corpus.
2. **A value's hash is of what it says,** a text's of its bytes and a
   record's of its members' hashes, so a load hashes nothing it reads:
   it looks a hash up, compares on a hit and adds on a miss. One hash
   function for a kept value, a carried value and a new one.
3. **A load never holds the file.** Blocks are read and made into
   bodies a batch at a time, the workers finding numbers in a table
   they can share. What a load reads, it reads into buffers of one
   size that its workers keep for the whole load, so the allocator is
   asked for few large blocks and the same ones again; nothing a load
   makes is grown by pushing. Which sharing (by shard of the hash, as
   the spike's, or another) is the builder's, by the times.
4. **A block is written from a body.** Deriving a location still makes
   today's structs, the corpus makes its body from them, and the block
   is that body's: one path makes a body, and the kept block is not a
   second form of the item.
5. **What no longer keeps itself goes.** The struct codecs that only
   the old block used are deleted with it, each named in the close
   with what holds its property now (C154, the retirement rule). A
   type a block still writes as a value (a class, a category, an
   unread reason) keeps itself as it does.
6. **Every fault is a miss, as today.** A count the bytes left cannot
   hold is refused; a local number past its table, a hash that does
   not match its value, a text that is not UTF-8, a row whose word is
   out of its vocabulary, bytes left over: each is a miss for that
   location, which is then derived. The property test that feeds a
   decoder arbitrary and mutated bytes holds the new form.
7. **The oracle is unchanged.** A corpus loaded from kept blocks reads
   back equal to deriving's structs, in the tests' one door, and a
   corpus loaded from the kept file equals the one that wrote it.

## Find first
- `git grep -n 'keep_struct!\|keep_enum!' -- crates/acquisition-search/src`:
  each codec, to be sorted into what a block still writes and what
  goes.
- `git grep -n 'decode_each\|decode_asked\|read_each\|kept::encode\|kept::decode' -- crates`:
  the readers and writers of a block.
- `git grep -n 'MOST_RESERVED' -- crates/acquisition-search`: the
  bound a hostile count meets.
- `STEPS.md`, "Row 4t": the commands that cut a row.

## Done when
- Row 4k of `STEPS.md` at `owner-1000000` and `w1000000`: a load from
  the kept file and a warm one-shot `acq` are each no slower than row
  3's, by their medians; a derived load is no more than 1.1 times row
  3's.
- The peak footprint of a process that loads from the kept file and
  exits is under 1,000 MB at both.
- Every memory bar row 4t met is met, and no ask's median is over 1.1
  times row 4t's.
- The worst beside `named` at `owner-1000000`, taken three times: its
  dirty bytes with what was swapped, and its peak footprint, are under
  1,000 MB in every take. The ceiling is under 500 B an item by dirty.
  Where either is missed, the section says what the whole load still
  frees in large blocks, by call site, as `reports/transients.md`
  reads it.
- The kept file's bytes an item are in the row's section beside row
  3's, with no bar.
- The decoder's property test runs over the new form; the oracle runs
  as it did; no golden and no expectation changes.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- A dictionary kept beside the blocks, or a block that names another:
  ruled out by the design, since a key could not state it.
- Any change to the store's table of kept bytes, its key or its
  eviction.
- A term resolved against the tables: step 5.
- Any change to an answer but its basis's build, or to a document.

## Rules
`TEMPLATE.md`. Besides: the first commit is the block's layout as a
module doc and its types, read by nothing; the million is taken once
the gate is green, each world alone on a settled machine
(`sysctl -n vm.loadavg`, the first figure under 2).

## Report
`TEMPLATE.md`.
