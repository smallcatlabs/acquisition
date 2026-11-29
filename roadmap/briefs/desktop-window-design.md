# desktop-window-design — The read-only window: its rules and its steps

A Fable design: slice A of `roadmap/briefs/desktop-design.md`, §4.
Each step below gets a brief of its own from the session that orders
it; this fixes the shape they share.

**The framing.** The window is two functions and a page that holds
no rule. What a person did changes what is asked; what is asked
decides what is drawn. **Ruled:** C206 (#398), what a window may
keep; C207 (#399), the listener's crate. **Still the owner's, each
put singly:** whether a head shows a count; whether the window ships
in `alpha.2`.

## 1. Decisions

**D1. State, acts, two pure functions.** `State` is what is asked:
account, realm, league, the searches and which is shown; a search is
its form's text, view, order, two sets of toggled places and the
item picked. It is the page's address (C16, the URL is identity) and
the body of every ask. `update(state, acts)` and `view(state, rows
wanted)` are functions of their arguments and the held corpus, with
no HTTP in them. The page sends its last state and the acts since,
draws the answer, writes the state it is handed into its URL and
never reads it. One ask is in flight, and the next carries every act
since. An answer never writes a field a person is typing in.

**D2. A refused edit.** `update` never refuses: the state holds a
field's text as typed. A range's text that is no number sets no
bound and is named in the answer. A query the search refuses answers
the state, the refusal's words and no rows; the page keeps the rows
it holds, and the next text that binds draws. Any edit of the form
empties the filter's toggles (D5).

**D3. What is kept (C206).** Three things, each one slot found by an
equal key: the corpus (`Holder`), the league's listing
(`HeldPlaces`), and the league's tree counted under the query on
screen. Rows are never kept.

**D4. The outline.** One value, made from the counted tree and the
state: segments in order, each a head or the items lying in one
location, with its depth and count. A tab's pages are segments of
their own, and its count is its `own`. It alone says how many rows
there are, what stands at an index and where an item's row is. A
window's rows are one answer scoped to the places in view (C204, a
scope of places), parted by the location each row lies in. *By Item*
is the outline of one head and one segment.

**D5. Open is a default and a toggle.** A place stands open where
its default, flipped if toggled, says so. A folder's default is
open; a tab's or a character's is closed with no filter and open
under one. Two sets: one kept (folders always, the rest with no
filter), one for the filter in hand (`acquisition-qt@da7b3cd4`,
`docs/user/searching.md`, "Item list").

**D6. The form is a table.** A row is a field: name, label, group,
control and the term it means, as a function to the search's tree
(`tree::Node`). The markup, the state's keys and the fold are made
from it. The fold joins trees and the search prints them; the query
box's text is parsed and joined, never spliced.

**D7. One seam for an item.** The held corpus gives the shown item
(`show::ShownItem`) by id through an index (#395), never by an `id:`
query. The card is made from it in Rust, in the game's order; the
page draws it styled and plain. Art is the browser's (C140, item
art).

**D8. Columns are a table**: head, how a cell is made, and the value
that orders it where one does. A cell is read from the shown item
(D7), or is one of the view's values where the search computes it.
The values named stay within `answer::VALUES`, held by the table's
test, so no bound moves. Name orders by name: the search gains that
order in G1. A column of marks does not order; W2's record lists it
as a departure.

**D9. Keys are acts over the outline.** The arrows, Home, End and
the page keys move the pick in Rust, and the answer says its row. A
reload scrolls to the pick, so the address holds no scroll position.

**D10. One basis in the page, and read-only.** Every document
carries its basis (C98, one basis per answer), and an answer at
another replaces all the page holds. The facts and the intent open
through read-only doors. The crate names no client and no daemon,
and the door grep of `tools/arch-check.sh` gains it.

**D11. The listener (C207, one guard).** The bind, the token, the
guard with its headers and the opener move to a crate `acq web` and
the window both link; every route, page and asset of `acq web`
stays. The browser client moves to the shared harness, no crate
added. G2's first commit amends C1 (the workspace's edges), C139
(`acq web` in the CLI crate) and C187 (the browser-driven check).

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

- **G1, the search (#401).** Done when: a league's tree equals its two
  documents asked apart, and a test counts one evaluation; the shown
  item by id equals `show`'s and reads no store; the currency check
  builds no header (#381); `name` orders rows, held to a fixture
  ordered by hand; a release example, alone on the machine, prints a
  keystroke's engine time on a generated store.
- **G2, plumbing moved (#400).** Done when: `git grep -n 'fn guard\|fn mint' -- crates`
  names the listener's crate alone; C138's test also runs against a
  listener that serves no page of `acq web`; no assertion and no
  golden changes; D10's door is the verbs'.
- **W1, the rules**, no listener. Done when: over the seeded world,
  for a table of states, queries and orders, every index of the
  outline draws one row and each segment's rows are its place's
  scoped answer parted by location; `update` and the fold are held
  as tables; every form row's term binds; the rules' module names no
  `axum` or `tokio`.
- **W2, the window.** Routes, page, launch, the gate's and the
  release's binaries. Done when a browser check holds, at two sizes,
  that the document never scrolls and each pane does; the seeded
  world's hostile names are drawn as text; a reload redraws the same
  rows and pick; and lines 2, 3 and 4a of the bar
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
  kinds of item, and the page draws whole with the art refused.

## 3. Not in scope

- Any write, a refresh, the live feed: slices B to D.
- The prototype's code (`desktop-design.md`, §5).
- New work on `acq web`'s pages.
- A field that needs what the store does not hold (a price's age,
  #272): an exclusion put to the owner, never built in W3.
- An answer that can be abandoned, the corpus's layout (#202), a
  packaged shell, saved searches, a trade URL run.

## 4. Not checked

- Which C++ fields the language cannot say; W1's test lists them.
- Windows, and Edge as the app window.
- Memory, with the tree's counts kept.
