# desktop-window-w5 — The item card, in the game's order

W5 of `roadmap/briefs/desktop-window-design.md` (D7).

## Goal

A picked item's card reads as GGG draws an item: its parts in the
order and the blocks of GGG's own item template, with the texts the
card lacks today (a unique's flavour, a gem's description, the help
line) and the words for an item that is unidentified, mirrored, split
or corrupted. The order is one table, held to an extract of the
template, and every string an item displays stands on its card once.

## Inputs

- C140 (item art is the browser's, and a page renders whole without
  it), C79 (a surface is a governed input, read by the method its row
  records), C90 (every `…Mods` array is a source of lines), C122 (a
  behaviour is pinned once, at the lowest crate that holds it), C187
  (a script's presentation rule is held by a browser check), C185 (a
  measurement runs alone).
- GGG's item template, in the page bundle the owner saved:
  `search/trade-query/MANIFEST.md`, the row of `main.<hash>.js`, the
  file itself under `search/trade-query/raw/` of the owner's checkout
  (the folder this worktree lies under), read and never copied. The
  template is the one string of it that holds `{{#each content}}`;
  its `{{…}}` tags from there to `{{note}}` give the order and where
  a separator may stand.
- `crates/acquisition-search/src/derive.rs`: the module doc (what the
  deriver reads and what is not searched), `Item`, `Property::array`,
  `Line::source`, `Item::flags`, `Item::descr`.
- `crates/acquisition-window/src/window.rs`, `Window::card`, and
  `document.rs`, `Card`: the card as it is made today.
- `crates/acquisition-daemon/src/mock-items.json`: the items the mock
  provider serves, which a seat at the window meets.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **The order is an extract, committed.** A script under
   `search/trade-query/scripts/` reads the saved bundle and writes
   `search/trade-query/data/item-template-2026-09-12.txt`: the
   bundle's sha256, then each body key the template draws, in order,
   and a line where a separator may stand. Names and order only,
   none of GGG's markup. The manifest and the trade site's row of
   `SURFACES.md` each gain a clause for it.
2. **The panel is a table in the search's crate**, a list of blocks,
   a block a list of parts, a part one of: the properties of an
   array; the lines of a source; the item level; the requirements'
   row; a text by its key; a word the item's state says; the note.
   Each part has a kind, the word a page colours by. Two parts stand
   in one block exactly where the extract has no separator between
   them. A key of the extract the table does not draw is listed
   beside it with why. *Why:* the order is a fact about GGG's display
   that `show` and every page share, and a new capture then fails a
   test until each new key is drawn or declined.
3. **Nothing an item displays is left off.** A line whose source the
   table lacks stands last among the lines of the explicit lines'
   block, under its own source as its kind; a property whose array
   the table lacks stands after `additionalProperties`. `panel(&Item)` gives the
   blocks, none empty, each line a kind and a text.
4. **The deriver keeps the body's texts**: every top-level key ending
   in `Text` that holds a string or strings, under the normalisation
   every displayed string gets, by GGG's key, as it keeps every
   `…Mods` array. They are not searched and no document of `show`
   prints them; `Item::descr` is read from them. The panel draws
   `secDescrText`, `flavourText`, `prophecyText` and `descrText`.
5. **The state's words** are the site's English: `Unidentified` where
   the body says the item is not identified, in the explicit lines'
   block; `Mirrored` (`duplicated`), `Split` and `Corrupted` in the
   block after. What the search could not read says no word.
6. **The card is the panel's blocks** with the name, where it lies
   and the art's URL as today, and the item's frame in place of its
   rarity: every item has a frame, and a gem or a currency has no
   rarity. The page draws a block as a group with a rule between two,
   a line by its kind, a row break where the text has one, and the
   head coloured by the frame. A kind the stylesheet has no colour
   for draws in the text's own.
7. **The art is shown once it has loaded.** Refused or slow, the card
   holds every line and no mark of a missing image. No test's browser
   asks GGG's CDN: a test that gives an item art answers the request
   through the harness (`Cdp::hold`, `Cdp::fail`).

## Find first

- `git grep -n 'strip_suffix("Mods")\|NOT_LINES\|"identified"\|descr' -- crates/acquisition-search/src`:
  where the sources of lines are read, how identified is held, and
  every reader of the help line.
- `git grep -n 'card\|Section\|rarity' -- crates/acquisition-window/src crates/acquisition-window/tests crates/acquisition-desktop/src/page crates/acquisition-desktop/tests`:
  every maker, reader and test of the card.
- `git grep -n 'include_str!' -- crates/acquisition-search/src`: how a
  reference file the search ships is read and held by a test.
- `git grep -n 'icon' -- crates/acquisition-cli/tests/web.rs crates/acquisition-client/tests/harness`:
  how `acq web`'s tests keep a page's art off the network.

## Done when

- The extract is committed with its script, and the script run again
  over the saved bundle writes the same bytes; the commit says so.
- A test holds the table to the extract: its parts by GGG's key stand
  in the extract's order, two share a block exactly where no
  separator stands between them, and every key of the extract is
  drawn or listed as not drawn.
- For every item of `mock-items.json`, and for a body written for
  each part the table draws that those items lack, `panel` holds:
  each displayed string of the item (every property, every line, the
  item level, the requirements' row, the note, the four texts) stands
  once and no other line stands. One golden holds the panels of the
  mock items as text, beside asserts that a unique's flavour stands
  after its explicit lines and a gem's description after its
  requirements.
- A body with a `…Mods` array and a property array the table lacks
  draws each at decision 3's place. An unidentified, a mirrored, a
  split and a corrupted body each draw their word at decision 5's
  place, and an unread flag draws none.
- `show`'s and the rows' goldens are unchanged; the commit says so.
- At the window's boundary, a pick's card is its item's panel, its
  frame, its name and where it lies.
- In a browser: a picked item's blocks stand in the document's order
  with a rule between two; with the art's request failed the card
  shows every line and no image; with it held, the lines stand before
  the art is let go and the art after.
- The bar, as `desktop-window-w4c.md`'s done-when has it, each run
  starting at a one-minute load average under 3, said in the record
  beside the scroll line's worst step.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Sockets and links, influence marks in the head, a logbook's areas,
  an incubated item's progress, a vaal gem's base skill as a second
  panel (its lines and properties stand at decision 3's places): a
  sitting says which is missed.
- The site's advanced view: a line's tier and ranges.
- `acq web`'s item page and `acq show`'s text: unchanged.
- A link from a card's number to a search.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run.

## Report

`TEMPLATE.md`.
