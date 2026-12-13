# corpus-bytes — what a held corpus costs, where its bytes go, and what a million items cost

## Goal

One recorded measurement of the corpus a resident program holds: its
steady size; how one ask's peak divides among the corpus, the load's
transients and the evaluation's workers; where an item's bytes go, by
field and by kind of item; how much of them is text the game's
vocabulary repeats; what a process keeps across reloads; and each of
these at a million items. It matters because the owner's goal is a
million items (#202), the goal is next written as a ruling with a
number, and the three remedies on the table are each picked by a
different number here: interning by the vocabulary's size, columns by
what the per-field split and the evaluator's reads show, and holding
the kept form by the gap between the kept bytes and the memory they
decode to.

## Inputs

- #202 (the layout this picks), #453 (part 1, the peak unattributed;
  part 2, the least run, as the worker sweep below), #95 (the growth
  across reloads). Each issue's own text is the question.
- C98 (the consumer holds the corpus; a location's items are kept
  beside the facts), C48 (no cached search service), C213 (`acq` alone
  is on mimalloc), C185 (a measurement runs alone on the machine),
  C122 (a behaviour is pinned once: nothing here is a gate test).
- `crates/acquisition-search/src/corpus.rs`'s module doc, for what a
  holding is and how the next corpus is made from the last;
  `derive.rs` for `Item`, `Line` and `Property`; `kept.rs` for the kept
  form; `answer.rs` at `LEAST_RUN` for the workers' rule.
- The examples already in `crates/acquisition-search/examples/`
  (`ask-split`, `landed-tab`, `kept-decode`, `keystroke-cost`): the new
  example opens a world as `ask-split.rs` does, and nothing they
  measure is measured again.
- `tools/ask-times.py`, whose docstring says how a synthetic world is
  made, and `audits/hindsight-2026-12/ASK-TIMES.md`, its record.
- The owner-shaped copy: the world at `$HINDSIGHT_DIR/owner` (default
  `~/.cache/acq-investigation/owner`), a facts copy of the owner's
  store made by the launching session and opened under the mock
  provider. Local, never committed; no item id, name or note of it
  enters the tree, only counts and bytes.

## Decisions

1. **Three nested numbers, each from its own instrument.** What the
   system reports the process holds (macOS's physical footprint, and
   the resident size beside it); what the program has allocated and not
   freed (a counting allocator over the system's, installed by the
   example: bytes requested, and how many allocations); and what a walk
   over the corpus attributes to fields (each string's and vector's
   capacity, each type's inline size). The two gaps are findings: the
   first is what the allocator keeps and rounds, the second what the
   walk cannot see (the corpus's own maps, `made`). An attribution
   whose walk is under 95% of the allocator's live bytes after a load
   is reported as incomplete, never as the split.
2. **The split is by field and by kind.** Fields grouped by what a
   layout would do with them: words of a closed set (a line's source
   and flags, a property's array, rarity, frame, a socket's colour);
   names the game fixes (base, a unique's name, a line's template, a
   property's name, a class); text an item alone has (a rare's name, a
   note, an id); text that restates other fields (a line's `text`
   beside its template and numbers, a property's `text` beside its
   pieces, `item_level`, `requires`); what a location has and every
   item of it repeats (`Place`, and the location fields of `Facts`);
   numbers; and the structs' own inline bytes. Kinds are the item's
   frame crossed with its tab's type.
3. **The vocabulary is measured on real items only.** Per group: bytes
   in all, distinct values, distinct bytes, and distinct values against
   items seen at 1, 2, 5, 10, 20 and 44 thousand in a seeded shuffle.
   Over the owner's copy and the synthetic bodies' first pass, never
   over a synthetic world's repeats, whose repetition is the
   generator's. `prior/` holds the same read over the trade bodies
   and the game's own counts, to be held against.
4. **What a layout would save is computed, not built.** From the walk:
   each distinct string once and a four-byte reference; a restating
   text dropped, with the share of lines whose `text` is exactly its
   template with its numbers put back (the rest are named by template);
   a location's fields once a location; a closed word as a byte. Beside
   them the kept form's bytes an item, which is a dense form the system
   already writes.
5. **A million is run, and the owner's shape is computed.** The
   synthetic world at 1,000,000 says whether cost and time stay in
   proportion and what the allocator does at that size; its mix is
   trade listings (gear), not a stash, and its generator gives every
   item an icon address of its own where a stash repeats one a base.
   The owner-shaped million is the
   per-kind cost over the copy times a stated mix, given with the
   dearest and the cheapest kind as its bounds, and is held to the
   synthetic run by the kinds both have.
6. **Time at size is the warm ask's.** In one process over a held
   corpus, each of `ask-times.py`'s eight asks, the median of eleven,
   and the holder's check: what a window's keystroke pays. The
   whole-process times stay `ask-times.py`'s.
7. **The workers' share is a sweep, through `answer::answer_on`.** At
   1, 2, 4, 8 and every core, over scopes of 4, 8, 22, 44 and 113
   thousand and the million: each ask's median and the allocator's
   peak over its steady bytes. The least run that pays is read from
   it; no constant is changed here.
8. **Reloads are counted by both instruments.** One holder alternating
   membership `live` and `all` for 40 loads, then 200 landings of one
   tab: footprint and live bytes after each. Then the shipped programs
   as a user runs them: `acq-mcp` over stdio as M8 drove it, 40 loads.

## Find first

- `git grep -n 'answer_on\|load_split_with' -- crates` : the doors the
  sweep uses, and who else calls them.
- `git grep -n 'displayed()\|shown_rows()' -- crates/acquisition-search/src`
  : where a line's shown text is matched; `prior/read-surface.md`
  sorts the other reads, and the report corrects it where it is wrong.
- `audits/corpus-memory-2026-12/prior/README.md`: what was read
  before this brief, the million-item probe among it. None of it is a
  record; each is a claim this measurement confirms or corrects.

## Done when

- `crates/acquisition-search/examples/corpus-bytes.rs` exists, its
  module doc says what it prints and that it is never in the gate, and
  `tools/gate.sh` exits 0 on the tree.
- `audits/corpus-memory-2026-12/README.md` holds, each beside the
  command that printed it: the three numbers at the owner's copy and
  at 22,600, 44,000, 113,000 and 1,000,000 synthetic items; the split
  of decision 2; the vocabulary table of decision 3; the savings of
  decision 4; the two millions of decision 5; the warm asks; the sweep;
  the reload curves.
- The README's first block answers, each in a sentence with its
  number: the held corpus's steady bytes an item; the share of an
  ask's peak that is not the corpus; which group of fields is largest;
  whether the vocabulary closes; what a million costs today.
- The measuring agent is not the agent that wrote the example.

## Not in scope

- Any change to the layout, to `LEAST_RUN`, to an allocator or to a
  shipped program: #202's design, #453, C213's "Not doing".
- #453 part 3 (the rule's unit test, `answer_on` behind a door).
- A gate test or a bar: these are rows of a record.

## Rules

`TEMPLATE.md`. Besides: the example links nothing the search crate
does not already link; every `acq` started is under the mock provider
with `ACQ_NO_SPAWN=1`; nothing is run while a build, the gate or a
live run is on the machine.

## Report

`TEMPLATE.md`.
