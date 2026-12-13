# corpus-bytes — what a held corpus costs, where its bytes go, and what a million items cost

## Goal

One recorded measurement of the corpus a resident program holds: its
steady size; how an ask's peak divides among the corpus, the load's
transients and the evaluation's workers; where an item's bytes go, by
field and by kind of item; how much is text the game's vocabulary
repeats; what a process keeps across reloads; and each at a million
items. The owner's goal is a million items (#202), next written as a
ruling with a number, and each remedy is picked by a different number
here: interning by the vocabulary's size, columns by the split and the
evaluation's reads, holding the kept form by the gap between the kept
bytes and what they decode to.

## Inputs

- #202, #453 (parts 1 and 2), #95: each issue's text is the question.
- C98 (the consumer holds the corpus; a location's items are kept
  beside the facts), C213 (`acq` alone declares an allocator, which
  `tools/arch-check.sh`'s last check holds over every file under
  `crates`, examples too), C185 (a measurement runs alone).
- `crates/acquisition-search/src/corpus.rs`'s module doc; `derive.rs`
  for `Item`, `Line`, `Property`; `kept.rs`; `answer.rs` at `LEAST_RUN`.
- `tools/ask-times.py` and `audits/hindsight-2026-12/ASK-TIMES.md`.
- `audits/corpus-memory-2026-12/prior/README.md`: what was read before
  this brief. No record: claims to confirm or correct.
- The owner-shaped copy: the world at `$HINDSIGHT_DIR/owner/store`
  (default `~/.cache/acq-investigation`), read under the mock
  provider. Never committed; no id, name or note of it enters the
  tree, only counts and bytes.

## Decisions

1. **No allocator in the example; the system's tools measure.** The
   example stops at named checkpoints (a line out, then a line read
   from stdin), and a script beside the record reads the process then
   with `vmmap --summary` and `footprint`: physical footprint, and the
   malloc zones' bytes in use and allocation counts, which include
   sqlite's. Checkpoints: the store and intent open (the baseline);
   the corpus held; each ask answered; each reload. A peak is a whole
   process's (`ask-times.py`'s `wait4`), of a run that ends after its
   phase: open alone, load, load and one ask. A phase's share is the
   difference of two such runs. Every load is taken twice and named:
   over a world nothing was kept for (it derives), and again (it reads
   what was kept).
2. **The walk attributes, and says what it missed.** Each string's
   and vector's capacity and each type's inline size, over every field
   of `Held` and what it owns. A table in the example's doc assigns
   each field to one group, none left out; bytes of no group are a row.
   The groups: closed words (a line's source and flags, a property's
   array, rarity, frame, a socket's colour); names the game fixes
   (base, typeline, a unique's name, a template, a property's name, a
   class, the icon); text an item alone has (a rare's name, a note, an
   id); text that restates fields (a line's `text`, a property's
   `text` and pieces, `item_level`, `requires`); values (a property's
   values, a line's numbers); texts no query reads (`texts`, `descr`);
   what a location has and each item repeats (`Place`, the location
   fields of `Facts`); the structs' inline bytes. The walk runs after
   the checkpoints, so it is in none. Its total beside the zones'
   bytes over the baseline is reported with the residual, which is
   named as unexplained (the corpus's own maps, `made`, rounding).
   Kinds are the item's frame crossed with its tab's type.
3. **The vocabulary is measured on real items only.** Per group: bytes,
   distinct values, distinct bytes, and distinct values against items
   seen at 1, 2, 5, 10, 20 thousand and the population's end, in a
   seeded shuffle; a checkpoint past the population is left out. Over
   the owner's copy and a synthetic world of the bodies' one pass,
   never over a world's repeats.
4. **What a layout would save is computed, not built.** From the walk:
   each distinct string once and a four-byte reference; a restating
   text dropped, with the share of lines whose `text` is exactly its
   template with its numbers put back; a location's fields once a
   location; a closed word as a byte. Beside them the kept form's
   bytes an item.
5. **A million is run, and the owner's shape is computed.** The
   synthetic world at 1,000,000 against 113,000: bytes an item and
   time an item are in proportion where within 15%, and the record
   says which were not. Its mix is trade listings, and its generator
   gives every item an icon of its own where a stash repeats one a
   base. The owner-shaped million is the per-kind cost over the copy
   times a stated mix, with the dearest and the cheapest kind as its
   bounds.
6. **Time at size is the warm ask's.** In one process over a held
   corpus, each of `ask-times.py`'s eight asks, the median of eleven,
   and the holder's check: `keystroke-cost.rs`'s way, over these
   worlds.
7. **The workers' share is a sweep, through `answer::answer_on`.** At
   1, 2, 4, 8 and every core, over scopes of 4, 8, 22, 44 and 113
   thousand and the million: each ask's median and range. More workers
   pay at a size where the median falls by over a tenth and the ranges
   do not meet; the record gives the least such size an ask, or says
   none was found. Their memory is decision 1's peaks at 1 worker and
   at every core.
8. **Reloads.** One holder alternating membership `live` and `all` for
   40 loads, then 200 landings of one tab, a checkpoint each. Then
   `acq-mcp` over stdio as M8 drove it, 40 loads, read from outside.

## Find first

- `sed -n '/^# ---- 18/,$p' tools/arch-check.sh`: the allocator rule.
- `git grep -n 'answer_on\|load_split_with' -- crates`: the sweep's
  doors and their callers.
- `git grep -n '^ASKS\|"icon"\|BODIES_BLOB =' tools/ask-times.py`: the
  eight asks, the icon's rule, the bodies.
- `ls crates/acquisition-search/examples`, each one's module doc: an
  existing example's way is reused, and run again over these worlds.
- `git grep -n 'displayed()\|shown_rows()' -- crates/acquisition-search/src`:
  where a line's shown text is matched.

## Done when

- `crates/acquisition-search/examples/corpus-bytes.rs` exists, its doc
  holds decision 2's table and says it is never in the gate, and
  `tools/gate.sh` exits 0 on the tree.
- `audits/corpus-memory-2026-12/README.md` holds, each beside the
  command that printed it: decision 1's readings at every checkpoint
  and the three peaks, derived and kept, at the owner's copy and at
  22,600, 44,000, 113,000 and 1,000,000 synthetic items; the split and
  its residual; the vocabulary; the savings; the two millions; the
  warm asks; the sweep; the reload curves.
- Its first block answers, each in a sentence with its number: the
  held corpus's steady bytes an item; the load's and the evaluation's
  shares of an ask's peak; the largest group; whether the vocabulary
  closes; what a million costs today.
- The measuring agent is not the agent that wrote the example.

## Not in scope

- Any change to the layout, `LEAST_RUN`, an allocator, the
  architecture check or a shipped program.
- #453 part 3; #463's count.
- A gate test or a bar: these are rows of a record.

## Rules

`TEMPLATE.md`. Besides: the example links nothing the search crate
does not; every `acq` started is under the mock provider with
`ACQ_NO_SPAWN=1`; nothing is measured beside a build, the gate or a
live run.

## Report

`TEMPLATE.md`.
