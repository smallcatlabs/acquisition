# window-faults — the window's small faults: prices, places, orders and the narrow window

## Goal
A player reads the desktop window without being misled: a price is a
price, a place says what it is, an order says what it orders, and the
pieces a narrow window cuts off are seen. Twelve small faults, in one
crate pair, from two blind seats and the owner's own store (#642, #427,
#428, #431).

## Inputs
- Issues #642, #427, #428, #431, with #431's comments, which add two
  faults. Each names the function or selector at fault, read at
  `e48b4fce4`: check each still stands before changing it.
- Rulings: C46 (a frontend evaluates nothing: a cell's or a card's words
  are made in Rust, never on the page), C202 (the window is the one
  page), C206 (what a window keeps), C208 (the window's rules are its
  crate's), C209 (the form is the trade site's filters).
- `crates/acquisition-window/src/{columns,window,outline,document,state}.rs`,
  `crates/acquisition-desktop/src/page/{draw.js,find.js,listen.js,page.css}`,
  `crates/acquisition-search/src/words.rs` (`Line::of`, `price_words`,
  `place_words`, `site_words`).
- The last push's CI at `25e38ef07`: Gate (Linux) 52258111621 in_progress ; Gate (Windows) 52258111505 in_progress ; Committer 52258111622 completed success.

## Decisions
1. **The Price cell is the amount and its currency, or empty** (#642). Who
   set the price and what the trade site shows are the card's to say, in
   one line each in a player's words: the price with where it comes from
   (the game's note, the tab's name, set by hand), an undecided price with
   why, and then whether the trade site shows the item. A PoE2 item, for
   which no site was read, gets no site line. The words come from the
   search crate; the terminal's row does not change.
2. **A page with no name is "Page N" in the window** (#427), N its place
   among its tab's pages in the order the list draws them, with its id in
   the hover text. A named page keeps its name. The card says the same
   words as the list for one place. If N can change under a query, it is
   counted over the listing and not over what matches. The terminal and
   the MCP keep the id, which their reader types back.
3. **A character's head is marked as one** in words or by a mark that has
   words for a screen reader, from the `data-kind` already sent. The
   league list says how many tabs and characters each league holds.
   Tabs that share a name are told apart by position: a tab's head says
   nothing new unless another of the league has its name, and then its
   place in the stash ("tab 12"), if the listing holds one. If it does
   not, stop on this clause alone and say so.
4. **A head in By Tab says it orders within each place** (#428), in its
   hover text and where the standing order is said. The order does not
   change.
5. **#431's, each by the least change:** the order's arrow stands outside
   the text that is cut; the finder's list is brought into view as it
   opens; the card can take the focus and be scrolled by the keys, and
   the list's Tab order stays; Home shows the top of the list; a place's
   count stands beside its name and under no column; at 768 px the form
   is wide enough to read its choices, whatever gives way; an order
   chosen brings the list to its top; a card whose item the list no
   longer holds says so in one line.
6. **Closing a search is not undone.** An undo is state of its own for a
   fault one seat met. It becomes a "Not doing" line in
   `decisions/frontends.md`, reopened by a user who lost a search to it.

## Find first
- `git grep -nE "site undecided|· game|· site" -- crates/acquisition-window crates/acquisition-desktop`:
  what holds the cell's words today.
- `git grep -n "lies" -- crates/acquisition-window crates/acquisition-desktop`.
- `git grep -n "location_name\|leagues_held" -- crates`: the callers.
- What a tab's listing holds of its position (GGG's `index`), and whether
  `HeldPlaces` carries it.
- The window tests that read a column's or a place's text, and any that
  size the page.

## Done when
- For each numbered decision a test at the lowest crate that holds it: the
  words in `acquisition-window`'s tests, and one browser test for each
  thing only a page shows (the arrow, the finder, the focus, Home, the
  widths, the scroll).
- Each browser test is seen to fail on the old code, and the report says
  how.
- The commit messages name each fault by its issue. `tools/gate.sh`
  exits 0.

## Not in scope
- The card's sockets, links and influence (#424); keys that open a place
  (a "Not doing" line); a new look; any change to the terminal's or the
  MCP's words; the daemon's protocol.

## Rules
`TEMPLATE.md`. Mock worlds only. A browser test waits on a condition the
page states, never on a time.

## Report
`TEMPLATE.md`. Add a line for each fault: what a player sees now.
