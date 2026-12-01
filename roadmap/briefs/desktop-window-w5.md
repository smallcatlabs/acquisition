# desktop-window-w5 — The item card, in the game's order

W5 of `roadmap/briefs/desktop-window-design.md` (D7).

## Goal

A picked item's card reads as GGG draws an item: its parts in the
order and blocks of GGG's own item template, with the texts the card
lacks today (a unique's flavour, a gem's description, the help line)
and the words for an item's state. The order is one table, held to an
extract of the template, and every string an item displays stands on
its card once.

## Inputs

- C140 (item art is the browser's; a page renders whole without it),
  C79 (a surface is read by the method its row records), C90 (every
  `…Mods` array is a source of lines), C122 (a behaviour is pinned
  once, at the lowest crate), C187 (a presentation rule is held by a
  browser check), C185 (a measurement runs alone).
- GGG's item template, in the page bundle the owner saved:
  `search/trade-query/MANIFEST.md`, the row of `main.<hash>.js`; the
  file under `search/trade-query/raw/` of the owner's checkout (the
  folder this worktree lies under), read and never copied. The
  template is its one string holding `{{#each content}}`: the tags
  from there to `{{note}}` give the order and the separators, and
  the function beside it sets the texts (`corruptedText`).
- `crates/acquisition-search/src/derive.rs`: the module doc, `Item`
  (its lines in it), `property` (a divider shows nothing),
  `Property::array`, `Line::source`, `Item::flags`, `Item::descr`.
- `crates/acquisition-window/src/window.rs`, `Window::card`: `held`
  is the corpus's row, its `item` whole. `document.rs`, `Card`.
- `crates/acquisition-daemon/src/mock-items.json`: what a seat meets.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **The order is an extract, committed.** A script under
   `search/trade-query/scripts/` reads the saved bundle and writes
   `search/trade-query/data/item-template-2026-09-12.txt`: the
   bundle's sha256, then each body key the template draws, in order,
   and a line where a separator may stand. Names and order only. The
   manifest and the trade site's row of `SURFACES.md` gain a clause.
2. **The panel is a table in the search's crate**: blocks in order,
   a block its parts, a part one of: an array's properties; a
   source's lines; the monster level; the item level; the
   requirements' row; a text by its key; a word the item's state
   says; the note. A part has a kind, the word a page colours by. Two
   parts share a block exactly where the extract has no separator
   between them.
3. **Every key of the extract is drawn, but those "Not in scope"
   names.** The table lists those and no other, so a later capture's
   new key fails a test until it is drawn or the owner declines it.
4. **Nothing an item displays is left off.** A line whose source the
   table lacks stands last among the lines of the explicit lines'
   block, its source its kind; a property whose array the table lacks
   stands after `additionalProperties`. `panel(&Item)` gives the
   blocks, none empty, each line a kind and a text.
5. **The deriver keeps three things more**, none searched and none
   in a document of `show`: every top-level key ending in `Text` that
   holds a string or strings, by GGG's key, under the normalisation
   every displayed string gets (`Item::descr` is read from them; the
   panel draws `secDescrText`, `flavourText`, `prophecyText`,
   `descrText`); the monster level as its row, made as the item
   level's is; and, on a property, that a divider of its array stands
   before it, where the panel starts a block.
6. **The state's words** are the site's English, each read from the
   bundle where it is set: unidentified in the explicit lines' block;
   mirrored (`duplicated`), split, unmodifiable, sanctified and
   corrupted in the block after. What the search could not read says
   no word.
7. **The card is the panel of the picked row's item** (`held.item`,
   so the corpus is asked for no shown item), with the name, where it
   lies and the art's URL as today, and the item's frame in place of
   its rarity: a gem has no rarity. The page draws a block as a group
   with a rule between two, a line by its kind, a row break where the
   text has one, and the head coloured by the frame. A kind the
   stylesheet names no colour for draws in the text's own.
8. **The art is shown once it has loaded.** Refused or slow, the card
   holds every line and no mark of a missing image. No test's browser
   asks GGG's CDN: the shared harness gains a call that answers a
   held request with bytes given (`Fetch.fulfillRequest`).

## Find first

- `git grep -n 'strip_suffix("Mods")\|NOT_LINES\|"identified"\|descr\|displayMode' -- crates/acquisition-search/src`:
  the sources, identified, the help line's readers, the divider.
- `git grep -n 'card\|Section\|section\|rarity' -- crates/acquisition-window/src crates/acquisition-window/tests crates/acquisition-desktop/src/page crates/acquisition-desktop/tests tools/window-bar.py`:
  every maker, reader and test of the card, the bar's tool among
  them.
- `git grep -n 'include_str!\|FILTERS_JSON' -- crates/acquisition-search/src crates/acquisition-search/tests`:
  how a shipped reference file is read and held to its capture.
- `git grep -n 'fn hold\|fn fail\|fn let_go' -- crates/acquisition-client/tests/harness/browser.rs`:
  the held requests' calls.

## Done when

- The extract is committed with its script, which run again over the
  bundle writes the same bytes; the commit says so.
- A test holds the table to the extract: its parts by GGG's key stand
  in the extract's order, two share a block exactly where no
  separator stands between them, and the keys not drawn are those
  "Not in scope" names and no other.
- For every item of `mock-items.json`, and a body written for each
  part the table draws that those lack, `panel` holds: each displayed
  string of the item (every property and line, both levels, the
  requirements' row, the note, the four texts) stands once and no
  other line does. One golden holds the mock items' panels as text,
  beside asserts that a unique's flavour follows its explicit lines
  and a gem's description its requirements.
- A property, a divider and a property draw two blocks. A `…Mods`
  array and a property array the table lacks stand at decision 4's
  places. Each of decision 6's states draws its word at its place,
  an unread flag none.
- `show`'s and the rows' goldens are unchanged; the commit says so.
- At the window's boundary, a pick's card is its item's panel,
  frame, name and where it lies.
- In a browser: a picked item's blocks stand in the document's order
  with a rule between two; a line of two rows is drawn two rows high;
  an explicit line's computed colour differs from a property's, a
  unique's head from a rare's, and a kind the stylesheet lacks has
  the text's own; with the art's request failed the card shows every
  line and no image; with it held, the lines stand before it is
  answered and the art after.
- `tools/window-bar.py` compares a click's card with the document's,
  block by block and line by line.
- The bar, as `desktop-window-w4c.md`'s done-when has it, each run
  starting at a one-minute load average under 3, said in the record
  beside the scroll line's worst step.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Not drawn, by the template's keys: `gemSockets`, `hybrid` (a vaal
  gem's base skill as a second panel; its lines and properties stand
  at decision 4's places), `builtInSupport`, `logbookMods`,
  `rewards`, `grantedSkills`, `ultimatumMods`, `notableProperties`,
  `crucible`, `nextLevelRequirements`, `lockedToCharacterText`,
  `flavourTextNote`, `foreseeing`, `incubatedItem`, `scourged`,
  `lockedToAccountText`.
- Sockets and links, influence marks, a line's tier and ranges.
- `acq web`'s item page and `acq show`'s text.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run.

## Report

`TEMPLATE.md`.
