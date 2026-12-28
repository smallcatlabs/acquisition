# copy-item — the card copies an item as the game writes it

## Goal
On the desktop window's card a player clicks "Copy item" and has the item
on the clipboard as the game's own text, the form Path of Building
imports and the trade site's "Copy Item" gives. The owner asked for it at
the pages' sitting and placed it on the card (#324).

## Inputs
- Issue #324.
- Rulings: C110 (nothing derives from another program's code: no parser
  or writer of this text is read, Path of Building's included), C79 and
  C120 (nothing is sent), C46 (a frontend renders, it does not derive),
  C102 (what cannot be read is said, never guessed), C140 (item art).
- **The oracle.** GGG's own text for an item stands beside the item's body
  in each captured page of the trade site's fetch: `extended.text`,
  base64, in `search/*/raw/searches/*-fetch.json`. The issue counts
  70 of them; `search/pseudo-stats/raw` has gained thousands since, all PC
  and PoE1. An item seen twice is one, by its id. These
  are other players' listed items, under a gitignored directory: no body,
  name or text of one enters a commit, a test, a golden or a report.
  Read a pair of each class before writing anything.
- `crates/acquisition-search/src/panel.rs` (the card's blocks, the site's
  order), `derive.rs`, `class.rs` (the class the first line names),
  `like.rs` and the card's button beside it (#30), for the shape.
- The last push's CI at `446b2f051`: Linux (52253251819) and Windows
  (52253251695) in progress; Breakers did not run on it.

## Decisions
1. **One writer in the search crate**, a pure function of the stored body
   and the class table, beside `panel`. It returns the text, or why it
   cannot be written.
2. **What it writes is measured against GGG's text, whole and byte for
   byte**, by an example program (`examples/`, as `derive-census.rs` is)
   that reads the captures, prints how many of each class are equal, and
   groups what differs by its first differing line's shape, naming no
   item. The section order and the separators are read from those pairs
   and written down as facts in the module doc and as one row of
   `search/DIGEST.md`, which corrects S53's count.
3. **The bar is every equipment, jewel, flask, gem and map pair equal,
   and 99% of the rest**, each difference left named by its cause. Where a
   body does not carry what the game writes, that is a finding, and the
   writer leaves the line out and never invents it. A class it cannot
   write to the bar is a stop, reported with its numbers.
4. **A stored item is not a listed one.** What a listing adds (its price
   note, the seller) and what the stash's own body carries differently is
   found and said; the note is written as the stored body has it.
5. **The card carries the text or a reason**, made with the card. The
   button says "Copy item"; it says when it is copied, and when the
   browser refuses the clipboard it says so and shows the text to copy by
   hand. A PoE2 item, which no pair covers, has no button until one does.
6. **No verb and no MCP field.** The owner asked for a button. A person
   at a terminal has `acq show --body`.

## Find first
- `git grep -n "navigator.clipboard" -- crates`: what the page does today,
  and whether the loopback origin is one a browser gives the clipboard to.
- `git grep -nE "fn (panel|like)\b" -- crates/acquisition-search/src`.
- Which body fields each section of the text comes from, over the pairs.
- How the class table answers for the 59 classes the pairs name.

## Done when
- The example's counts meet decision 3's bar; its command and its summary
  are in the commit message.
- A golden holds the text of one item of each kind (equipment, a jewel, a
  flask, a gem, a map, a unique, a currency stack, an unidentified and a
  corrupted item), each a body of the mock's fixture or one written for
  the test.
- A test over every item of the fixture's world: a text, or a reason.
- A browser test clicks the button and reads the clipboard; another meets
  a refused clipboard.
- The README's window section says it in one sentence.
- `tools/gate.sh` exits 0.

## Not in scope
- Reading such a text back in, the PoE2 text, a table row's button, the
  card's price (#431), any request to the trade site.

## Rules
`TEMPLATE.md`. Mock worlds only. The captures are read and never copied
into the tree.

## Report
`TEMPLATE.md`. Add the example's summary by class, and each kind of
difference left.
