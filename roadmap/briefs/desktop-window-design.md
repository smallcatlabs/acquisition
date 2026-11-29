# desktop-window-design — The read-only window: its rules and its steps

A Fable design: slice A of `roadmap/briefs/desktop-design.md`, §4. It
builds nothing. Each step below gets its own brief from the session
that orders it; this one fixes the shape they share.

## To the owner, in plain words

**The framing.** The window is two functions and a page that holds
no rule. *What you did changes what is asked*: a click, a key or a
typed letter goes to Rust, which answers the new "what is asked"
(the form, the league, what stands open, the order, the item
picked). *What is asked decides what is drawn*: Rust makes one list
of rows and hands the page those in view. The prototype's page
decided what stood open and what the arrow keys did.

**Ruled:** the window may remember the counts of the search on
screen (C206, #398).

**Still yours, each put singly:** where two new crates sit among the
workspace's edges (D11); whether a tab's head shows a count, as the
prototype did and the C++ app does not; whether the window ships in
`alpha.2`.

## 1. Decisions

**D1. State, acts, two pure functions.** `State` is what is asked:
account, realm, league, the searches and which is shown; a search is
its form's values, view, order, two sets of toggled places and the
item picked. It is the page's address (C16, the URL is identity) and
the body of every ask. An `Act` is what a person did. `update(state,
acts)` and `view(state, rows wanted)` are functions of their
arguments and the held corpus, with no HTTP in them. The page sends
its last state and the acts since, draws the answer, writes the
state it is handed into its URL and never reads it. One ask is in
flight, and the next carries every act since. An answer never writes
a field a person is typing in.

**D2. What is kept (C206).** Three things, each one slot found by an
equal key: the corpus (`Holder`), the league's listing
(`HeldPlaces`), and the league's tree counted under the query on
screen. Rows are never kept: a window's rows are an answer scoped to
the places in view (C204, a scope of places).

**D3. The outline.** One value, made from the counted tree and the
state: segments in order, each a head or a place's items, with its
depth and count. It alone says how many rows there are, what stands
at an index and where an item's row is. *By Item* is the outline of
one head and one segment. The prototype's check (the rows drawn are
the rows counted) is its property test.

**D4. Open is a default and a toggle.** A place stands open where
its default, flipped if toggled, says so. A folder's default is
open; a tab's or a character's is closed with no filter and open
under one. Two sets: one kept (folders always, the rest with no
filter), one for the filter in hand, which `update` empties when the
folded query changes (`acquisition-qt@da7b3cd4`,
`docs/user/searching.md`, "Item list").

**D5. The form is a table.** A row is a field: name, label, group,
control (text, range, flag, choice, lines) and the term it means, as
a function to the search's tree (`tree::Node`). The form's markup,
the state's keys, the fold and a bad number's words are all made
from it. The fold joins trees and the search prints them; the query
box's text is parsed and joined as a tree, never spliced. A C++
field the language cannot say is a field to add (C101, fields not
doors): filed, its row waiting.

**D6. Columns are a table**: head, the value's text, how it is
drawn. The view's values, the heads and the order read it. A row
carries at most `answer::VALUES`, and the C++ app shows more; G1
says how a caller in the process names more.

**D7. The card** is the shown item (`show::ShownItem`) by id from
the held corpus, found by an index of ids (#395), never by an `id:`
query. A card document made in Rust orders it as the game's tooltip
does; the page draws it styled and plain. Art is the browser's
(C140, item art).

**D8. Keys are acts over the outline.** The arrows, Home, End and
the page keys move the pick in Rust, and the answer says its row,
which the page scrolls to. A reload scrolls to the pick, so the
address holds no scroll position.

**D9. One basis in the page.** Every document carries its basis
(C98, one basis per answer). An answer at another basis replaces
everything the page holds. No feed in this slice.

**D10. Read-only by construction.** The facts and the intent open
through read-only doors; the verbs gain the intent's. The crate
names no client and no daemon, and the door grep of
`tools/arch-check.sh` gains it.

**D11. The listener and the crates.** C138's guard (the loopback
listener) is held once, in a small crate that `acq web` and the
window both link; the window is `acquisition-desktop`. Both are rows
of C1 (the workspace's edges), the owner's to rule. The window opens
as a Chromium-family app window on a profile of its own, else in the
default browser.

**D12. The page** is hand-written modules: no framework, no bundler.
It writes text and never markup, so no script names `innerHTML`.
Every pane scrolls itself and the window never does.

**D13. Tests sit lowest (C122, pinned once).** `update` and the fold
as tables; the outline's properties and the documents' goldens over
the seeded world; a browser check only for what a page alone shows.

## 2. The steps

One at a time in one tree (C185, builds one at a time). Opus builds;
Sonnet takes G2 and W3, where an existing test or the table's own
test says a change is wrong.

- **G1, the search.** A league's tabs and characters counted in one
  evaluation; an item by id with no scan (#395); the currency check
  (#381); D6's bound.
- **G2, plumbing moved, not changed.** D11's crate; the browser
  client and its discovery to the shared harness; D10's door.
- **W1, the rules.** The crate with D1 to D8, no listener.
- **W2, the window.** Routes, page, launch; the gate's and the
  release's lists of binaries; a seat, then the owner's sitting.
- **W3, the tables filled**, a row a commit.
- **W4, W5.** The mod picker over the vocabulary (C97, one read) and
  the search tabs' strip; the tooltip and art.

Find first, for the briefs: `git grep -n 'matched_at' -- crates/acquisition-search/src/places.rs`
(an evaluation a document); `git grep -n 'pub const VALUES' -- crates`;
`git grep -n 'fn guard\|fn mint\|const POLICY\|fn open_browser' -- crates/acquisition-cli/src`
(what D11 moves); `git grep -n '^struct Cdp\|pub fn known_browsers\|pub fn locate_browser' -- crates`
(what G2 moves); `git grep -n 'open_read_only_for\|pub fn facts_read' -- crates`;
`git grep -n 'ARTIFACTS=\|acq-mcp' -- tools .github`.

Done when, drafted:

- G1: the tree's document equals the two documents asked apart, and
  a test counts one evaluation; a release example, alone on the
  machine, measures a keystroke's engine time on a generated store.
- G2: no test's assertion and no golden changes.
- W1: over the seeded world, for a table of states, queries and
  orders, every index of the outline draws one row and each place's
  rows are its scoped answer's; `update` and the fold are held as
  tables; every form row's term binds; no file of the rules' module
  names `axum` or `tokio`.
- W2: the browser check holds, at two window sizes, that the
  document never scrolls and each pane does; the seeded world's
  hostile names are drawn as text; a reload redraws the same rows
  and pick; the bar of `audits/desktop-2026-11/spike/README.md` is
  judged on the product, alone on the machine.

## 3. Not in scope

- Any write, a refresh, the live feed: slices B to D.
- The prototype's code (`desktop-design.md`, §5).
- New work on `acq web`'s pages; G2 moves its guard and changes no
  page.
- An answer that can be abandoned, the corpus's layout (#202), a
  packaged shell.
- Saved searches, a trade URL run: after the sitting.

## 4. Not checked

- Which C++ fields the language cannot say; W1's test lists them.
- Windows, and Edge as the app window.
- Memory, with the tree's counts kept.
