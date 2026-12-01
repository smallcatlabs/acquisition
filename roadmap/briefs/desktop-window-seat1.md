# desktop-window-seat1 — The page seat's fix round

The fixes the owner took from the page seat at the desktop window
(`audits/desktop-2026-11/seat/REPORT-1.md`, faults 1, 3, 4, 6, 9, 11 and
17; the seat skill, "After the run", step 8).

## Goal

Three shapes, so that seven faults cannot come back one at a time: an
act says which search it was made on; the rows a page asks for never
depend on whether the list is laid out yet; and a list says of itself,
in one place, what a reader would otherwise have to guess.

## Inputs

- C99 (a translation with a remainder is never run as equivalent),
  C46 (the page holds no rule), C187 (a presentation rule is held by a
  browser check), C122 and C153 (pinned once, at the lowest crate; a
  finding joins a test that exists before it is a file), C185.
- `roadmap/briefs/desktop-window-design.md`: D9 (keys), D12 (panes),
  D13 (a key is made once).
- `crates/acquisition-window/src/state.rs`, `Act` and how a state
  takes one; `document.rs`, the module doc, `Document::search`,
  `Drawn`, `FormLine::told`; `form.rs`, `Told`; `columns.rs`, the
  price's cell (`Line::of`).
- `crates/acquisition-desktop/src/page/ask.js` (the module doc,
  `queue`, `editing`), `listen.js` (`wanted`), `draw.js` (`view`,
  `list`, `tab`, the refusal's box).
- The report's T1, T4 and T8, for what a person did at each fault.

## Decisions

1. **An act on a search names the search.** Every act but the
   window's own (the league, and adding, showing, naming and closing
   a search) is made on what one search holds. The ask carries, with
   each such act, the key of the search the page had drawn when the
   person made it, read from the document it drew. The window does
   the act only where that search is the one shown as the act's turn
   comes; otherwise the act is not done, and the acts after it are.
   The types allow no such act without a key, in Rust and on the
   wire. The drawer leaves an input as typed only for a waiting edit
   of the search it is drawing.
2. **The rows wanted never come from a list not laid out.** Where the
   list has no height of its own (the league's chooser stands in its
   place), the view is sized from the height the list's pane will
   have, never from one row.
3. **A drawn list says of itself.** `Drawn` gains the sentences the
   list says, in order, and the page draws them as one notice in the
   list's pane, outside what scrolls, in the colour a form's told
   has. The window says: for each line or group of the form that
   holds a text and does not run, that it is not run, by the label
   the form draws it under, with its told's words; and where the list
   holds no item (its count of items, in either layout, whatever
   rows were asked for), that no item matches. A list that is the
   whole answer and holds an item says nothing. The sentences are made from the
   same form value that made the query.
4. **A search's tab is a control.** The Tab key reaches each search's
   tab; Enter or Space shows it; F2 starts naming it, as a
   double-click does; its tooltip says both ways to rename it.
5. **A row with no price has a blank Price cell** (`Priced::None`);
   a priced one and one whose price is undecided (`Priced::Open`)
   keep their words. A cell its column cuts shows its whole text as
   its tooltip, every column's. Find first the ruling the price's
   words cite: if one says a row with no price says why wherever a
   row is drawn, change nothing of the cell's text, keep the tooltip,
   and say so in the report.

## Find first

- `git grep -n 'Act::\|"edit"\|"pick"\|"toggle"\|"move"\|"order"' -- crates/acquisition-window crates/acquisition-desktop tools/window-bar.py`:
  the acts' readers and tests, the bar's tool among them; their
  makers in the page by `git grep -n 'Asker.act\|PICKS' -- crates/acquisition-desktop/src/page`.
- `git grep -n 'editing\|atPick\|wanted' -- crates/acquisition-desktop/src/page`:
  what waits and what is asked for.
- `git grep -n 'runs\b\|told' -- crates/acquisition-window/src crates/acquisition-desktop/src/page`:
  where a line says it does not run.
- `git grep -n 'clientHeight\|hidden' -- crates/acquisition-desktop/src/page/draw.js`:
  what is measured, and what may be hidden when it is.
- `git grep -n 'naming\|dblclick\|tabIndex\|tabindex' -- crates/acquisition-desktop/src/page`:
  the tabs' events.
- `git grep -n 'fn ' -- crates/acquisition-desktop/tests/window.rs | head -60`:
  the browser tests a new case joins.

## Done when

One commit per fault, its test named for the fault; a fault that
joins a test already there says so in its commit.

- **Fault 6.** At the window's boundary: after an ask whose acts are
  an added search and then an edit made on the search shown before,
  the new search holds no text and the old one its text unchanged;
  the same for a pick, a toggle, an order, a column and a stat; and
  an act after the one not done is done (the new search named). An
  ask written with a search's act and no key is refused as malformed.
  In a browser: with a text in the query box, a click on the control
  that adds a search and keys typed before the answer lands leave
  the new search's box empty and the first search's text as it was.
- **Fault 4.** In a browser at 1280 x 720 and at 1024 x 768, started
  with no league: after a click on a league in the chooser, the rows
  drawn cover the list's view with no scroll made, and the ask that
  carried the league asked for more rows than the view shows.
- **Faults 1 and 11.** At the window's boundary: a form with a
  weighted sum over a total, beside a line that runs, draws a list
  whose sentences name the group by its label and no other line; a
  number box holding a text that is no number names that line; a
  form whose every line runs and whose list holds an item says
  nothing; a search that matches nothing says no item matches, By
  Tab and By Item, and with no rows asked for. In a browser:
  the notice stands in the list's pane with the list scrolled to its
  end, its computed colour the told's, and is gone when the line is
  removed.
- **Faults 3 and 17.** In a browser, by trusted keys alone: Tab
  reaches a second search's tab, Enter shows that search and Space
  another, F2 opens its name's box, typed text and Enter name it,
  Escape leaves it; the tab's tooltip names the double-click and F2.
- **Fault 9.** At the window's boundary: a row with no price has an
  empty Price cell; a priced row's and an undecided one's are
  unchanged. In a browser: a
  cell whose text is wider than its column has its text as its
  tooltip.
- The rows' and `show`'s goldens of the CLI are unchanged; the commit
  says so.
- `tools/window-bar.py` plays and judges as before. The bar, as
  `desktop-window-w5.md`'s done-when has it (three runs, each started
  at a one-minute load under 3), recorded in
  `audits/desktop-2026-11/window/README.md` as a section added and
  none replaced.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Opening or closing a place by key (#429); a total inside a weighted
  sum (#425); the words of a line not run, a language reference and
  clickable readings (#426); sockets, links, influence and a worn
  item's slot (#424); telling places and leagues apart (#427); what a
  head orders (#428).
- A refused query's box and the dimmed list, which stay as they are.
- `acq web`, `acq search` and the translation's words.
- The seat's record and its rerun, which are the designer's.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run. Before
the first review, try each browser check at 800 x 600 and with a
long text (a long search name, a long sentence in the notice): the
notice and the tabs' strip push no pane off the window. A narrower
window's layout (the seat's fault 5) is not this round's to mend.

## Report

`TEMPLATE.md`.
