# desktop-window-design — The read-only window: its rules and its steps

A Fable design: slice A of `roadmap/briefs/desktop-design.md`, §4.
Each step below gets a brief of its own from the session that orders
it; this fixes the shape they share.

**The framing.** The window is one function and a page that holds no
rule: an ask in (an address, what a person did, the rows wanted), a
document out. **Ruled:** C206 (#398), what a window may keep; C207
(#399), the listener's crate; #406, a head shows its count. **Taken
under delegation:** C208, the rules' crate. **Still the owner's:**
whether the window ships in `alpha.2`. Where a decision
below and `crates/acquisition-window/src/lib.rs` differ, the crate
governs: it says what each type makes unwritable.

## 1. Decisions

**D1. State, acts, one function.** `State` is what is asked: where
the window stands (a realm's league, or none yet) and the searches; a
search is its form's text, layout, order, two sets of flipped places
and the item picked. The account is the program's. The state has one
codec, its address (C16, the URL is identity): the page writes it
into its URL and sends it back unread, with the acts since and the
rows wanted. `Window::ask` answers a document, a function of its
arguments and the store, with no HTTP and no clock in it. One ask is
in flight, and the next carries every act since. An answer never
writes a field a person is typing in.

**D2. A refused edit.** No act is refused: the state holds a field's
text as typed. A number that is none sets no bound and is named
beside its input. A form the search refuses answers the address, the
form and the refusal's words in a document that has no list; the page
keeps the rows it holds, and the next text that binds draws. An edit
lets go the flips made under the form as it stood (D5).

**D3. What is kept (C206).** Three things, each one slot found by an
equal key: the corpus (`Holder`), the league's listing
(`HeldPlaces`), and the league's places counted under the query on
screen. A maker is a plain function of its sources and its key is
theirs, so a partial key does not compile; a kept thing holds no word
of time. Rows are never kept.

**D4. The outline.** One value, made from the counted places and the
search: segments in order, each a head or the items lying in one
location, with its depth and count. A tab's own items stand under its
head, before its pages. It alone says how many rows there are, what
stands at an index and where an item's row is. Each stretch of items
is asked of the search scoped to its own places (C204, a scope of
places), from the row wanted; a tab's own rows beside its pages' are
parted from the tab's answer by where each lies. *By Item* is one
head and one stretch.

**D5. Open is a default and a flip.** A folder's default is open; a
tab's or a character's is closed with no filter and open under one.
Two sets of flips: one kept (folders always, the rest with no
filter), one for the filter in hand (`acquisition-qt@da7b3cd4`,
`docs/user/searching.md`, "Item list"). A flip names a place by id
and is read only where the league shown lists it; no act clears one.

**D6. The form is a table.** A row is a line: name, label, group, and
what it asks, which is its control, how its text is read and the
terms it means, written in the search's language with `#` for a
number. The document's form, the address's keys and the fold are made
from it. Words become a value of the tree, the query box is parsed
whole, and the trees are joined, never spliced.

**D7. One seam for an item.** The held corpus gives the shown item
(`show::ShownItem`) by id through an index (#395), never by an `id:`
query. The card is made from it in Rust, in the game's order. Art is
the browser's (C140, item art).

**D8. Columns are a table**: head, and one word that says what a cell
shows and what orders the column. A cell is read from the shown item
(D7), or is one of the view's values where the search computes it;
those stay within `answer::VALUES`, held by the table's test. Name
orders by name. A column of marks does not order.

**D9. Keys are acts over the outline.** A key is a move of so many
rows that lands on the nearest item's row, and the answer says the
row to bring into view. A page that opens asks for the rows at the
pick, so the address holds no scroll position.

**D10. One basis in the page, and read-only.** Every drawn document
carries its basis (C98, one basis per answer), and an answer at
another replaces all the page holds. The rules are a crate of their
own, `acquisition-window` (C208): it links the search and the store
alone, opens no file and reads no clock, and the door grep reads it.
The program opens the account through the verbs' read-only door.

**D11. The listener (C207, one guard).** The bind, the token, the
guard and the opener are a crate `acq web` and the window's program
both link (`acquisition-loopback`, built in G2).

**D12. The page** is hand-written modules. It writes text and never
markup. Every pane scrolls itself and the
window never does.

## 2. The steps

One at a time in one tree (C185, builds one at a time). Who builds
is C172's (the models' work). Find first, for the briefs:
`git grep -n 'matched_at' -- crates/acquisition-search/src/places.rs`;
`git grep -n 'fn bind_value\|pub const VALUES' -- crates`;
`git grep -n 'fn guard\|fn mint\|const POLICY:\|open_browser\|c138_' -- crates/acquisition-cli`;
`git grep -n '^struct Cdp\|pub fn known_browsers\|pub fn locate_browser' -- crates`;
`git grep -n 'open_read_only_for\|pub fn facts_read' -- crates`;
`git grep -n 'ARTIFACTS=\|acq-mcp' -- tools .github`.

- **G1, the search (#401), and G2, plumbing moved (#400).** Closed:
  `git log --grep='^Step: desktop-window-g'`.
- **W1, the rules** (`desktop-window-w1.md`), no listener. Done when
  no test of `acquisition-window` is ignored: over the seeded world,
  every row the list counts is drawn and each place's rows are its
  scoped answer parted by location; the acts and the fold are held as
  tables; every form row's term binds.
- **W2, the window** (`desktop-window-w2.md`). Routes, page, launch,
  the gate's binaries, in a mock world. Done when a browser check
  holds, at two sizes, that the document never scrolls and each pane
  does; the seeded world's hostile names are drawn as text; and a
  reload redraws the same search and pick.
- **W2b, its bar**, over a copy of the owner's store, at his word.
  Done when lines 2, 3 and 4a of the bar
  (`audits/desktop-2026-11/spike/README.md`) hold in three runs
  alone. Line 1 is reported with its split, an engine miss filed.
  Then a seat, and the owner's sitting.
- **W3, the tables filled.** Done when every field and column of the
  C++ app (`src/filters/filterspec.cpp`, `src/search.cpp`) is a row
  that binds, or an exclusion the owner approved. A term the
  language lacks is added (C101, fields not doors).
- **W4.** Done when a line picked from the vocabulary (C97, one
  read) filters with a range, and a search added, renamed or closed
  survives a reload.
- **W5.** Done when the card's goldens cover the seeded world's
  kinds of item, the card's sections stand in the game's order, read
  from a registered surface as a reviewed table, and the page draws
  whole with the art refused.

## 3. Not in scope

- Any write, a refresh, the live feed: slices B to D.
- The prototype's code (`desktop-design.md`, §5).
- New work on `acq web`'s pages.
- A field that needs what the store does not hold (a price's age,
  #272): an exclusion put to the owner, never built in W3.
- An answer that can be abandoned, the corpus's layout (#202), a
  packaged shell, saved searches, a trade URL run.

## 4. Not checked

- Which C++ fields the language cannot say; W3's table lists them.
- Windows, and Edge as the app window.
- Memory, with the tree's counts kept.
