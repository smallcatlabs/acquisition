# desktop-window-design — The read-only window: its rules and its steps

A Fable design: slice A of `roadmap/briefs/desktop-design.md`, §4.
Each step below gets a brief of its own from the session that orders
it; this fixes the shape they share.

**The framing.** The window is one function and a page that holds no
rule: an ask in (an address, what a person did, the rows wanted), a
document out. **Ruled:** C206 (#398), what a window may keep; C207
(#399), the listener's crate; #406, a head shows its count; the
window ships in `alpha.2`. **Taken under delegation:** C208, the
rules' crate. Where a decision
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
text as typed. A text an input cannot read as its kind (a number
box's that is no number the search reads, a choice's that is none of
its choices) refuses the form, naming its input, as a query the
search refuses does. A refused form answers the address, the form,
the refusal's words and one sentence for the list's notice in a
document that has no list; the page keeps the rows it holds, dimmed,
and the next text that binds draws. An edit
lets go the flips made under the form as it stood (D5).

**D3. What is kept (C206).** Four things, each one slot found by an
equal key: the corpus (`Holder`), the league's listing
(`HeldPlaces`), the league's places counted under the query on
screen, and the values its columns show under that query and the
order (D8). A maker is a plain function of its sources and its key is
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

**D6. The form is the site's filters and lines of its own** (C209;
the owner, 2026-11-29: one panel in the trade site's shape, not two
modes). A site line is a filter of the capture the search ships
(`trade::catalogue::FILTERS_JSON`), in its groups and order, and
means what the trade translation makes of it (C113, a site search
is a query). An own line is a row of the window's table: name,
label, heading, and what it asks, written in the search's language
with `#` for a number. The document's form, the address's keys and
the fold are made from the lines. The query box is parsed whole,
and the trees are joined, never spliced.

**D7. One seam for an item.** The card is the panel of the picked
row's item as the held corpus holds it (`panel::panel`), made in Rust
in the blocks and order of GGG's item template, held to a committed
extract of it; every string the item displays stands once. A row's
cells take the shown item (`show::ShownItem`) by id through an index
(#395), never by an `id:` query. Art is the browser's (C140, item
art), shown once it has loaded.

**D8. The columns follow the search** (the owner, 2026-11-29: as
`acq web`'s do, never the C++ app's copied). Name and Price stand
always. After them stands each value the search's rows carry where
none is named (`values.rs`, the default list: what the query
compares, then `stack` where a match has one), one list for the
whole window. A head is the label of the form line that compares
the value, else the value's text, and a click on it orders by it.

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

**D13. A line a person adds has a name of its own** (W4). A search
holds its stat groups in order, each a kind and its stats, and every
group and stat a key, a number from a count the search keeps, made
when it is added and never again. An input of one is
`<key>.<part>`, so its text lies in the form's texts
like any other and an edit can reach no other line, whatever was
removed meanwhile. The fold writes them as the site's `stats` and
the trade translation reads them (C209). A kind the catalogue runs
is offered, and a group's and a stat's inputs are the keys the
translation takes for that kind: the page has no rule for a kind.

**D14. A finder is words in, entries out.** One exchange beside the
ask, a function of the words and the build alone
(`trade::vocabulary`): it reads no state and changes none. A pick is
an act like any other.

## 2. The steps

One at a time in one tree (C185, builds one at a time). Who builds
is C172's (the models' work).

- **G1, G2, W1 to W3, W3b, W4a, W4b, W4c and W5** are closed: `git
  log --grep='^Step: desktop-window-'`. The window meets the bar
  (`audits/desktop-2026-11/window/README.md`), re-run after each
  step below with `tools/window-bar.py`.
- **The page seat**, then the release step (#410, #412, #408).

## 3. Not in scope

- Any write, a refresh, the live feed: slices B to D.
- The prototype's code (`desktop-design.md`, §5).
- New work on `acq web`'s pages.
- A field that needs what the store does not hold (a price's age,
  #272), and a second arrangement of the form: put to the owner.
- An answer that can be abandoned, the corpus's layout (#202), a
  packaged shell, saved searches, a trade URL run.

## 4. Not checked

- Which C++ fields no line states; W3's record lists them.
- The reloads under the grace on Windows: the launch there (`audits/desktop-2026-11/window/README.md`, "The launch on Windows") opened and closed the window in Edge and reloaded nothing.
- Memory, with the tree's counts kept.
