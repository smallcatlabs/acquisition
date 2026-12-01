# desktop-window-w4c — Searches added, renamed and closed

W4c of `roadmap/briefs/desktop-window-design.md` (D1, D13).

## Goal

A person keeps several searches in the window: adds one, moves
between them, names one and closes one, and finds them all as they
were after a reload. The state already holds a list of searches and
which is shown; what is missing is the acts, the tabs' controls, and a
name for a search that does not move when another is closed.

## Inputs

- C16 (a page holds no state its URL cannot rebuild), C187 (a
  script's presentation rule is held by a browser check), C206 (a
  kept thing is found by a key equal to all it was derived from), C185
  (a measurement runs alone).
- `crates/acquisition-window/src/state.rs`: `State` (its searches and
  which is shown, today by its place), `Search`, the read of an
  address, `Act`; `stats.rs`, how a search makes its lines' keys from
  a count it keeps.
- `document.rs`, `SearchTab`; `window.rs`, where the document lists
  the searches; the page's `draw.js` and `listen.js`, where the tabs
  are drawn and a click is heard.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **A search has a key of its own**, by D13's rule: a number from a
   count the state keeps, made as the search is added and never again.
   The state shows a search by its key. The address carries each
   search's key, the key shown and the count. At the read the keys
   an address gives are kept first, the first search to carry a key
   keeping it; then each search with no key, or a key another keeps,
   takes the next above the highest held. A key shown that no search
   has gives the first search, and the count is raised to the
   highest key held. *Why:* named by its place, the search after a
   closed one takes its name, and an act sent before the close lands
   on another search.
2. **Four acts**, each naming a search by its key but the first. A
   search added: a default one, after the last, shown. A search
   shown. A search named: the text as typed, a blank one giving the
   default name. A search closed: where it was shown, the one after it
   is, else the one before; the only search closed leaves a new
   default one. A key the state has not changes nothing.
3. **Every other act is the shown search's**, as today, read when the
   act is applied: acts in one ask apply in order.
4. **A default name is "Search" and the search's key.**
5. **The document's tab** says its search's key, name and whether it
   is shown. The page draws, on each tab, its name and a control that
   closes it, and after the tabs one that adds a search. A click on a
   tab shows it. A double click on a name puts it in a box: Enter or
   leaving the box names the search, Escape leaves the name as it
   was. The count of matches stands on the shown tab alone, as today.
6. **What a page holds is one search's.** A document says the key of
   the search shown, and a page that draws one for another search
   than it holds lets go all it holds of the one before: its rows,
   its heads, its card, the stat lines it built (their keys are one
   search's own) and its finders' asks in flight. So what a refused
   form keeps on screen (D2) is kept within one search and never
   across a switch. Within one search, rows are kept by the list's
   key and the heads are drawn from every answer that has a list.
   *Why:* one rule, as an answer at another basis already replaces
   all a page holds (D10).

## Find first

- `git grep -n 'searches\|shown\|SearchTab' -- crates/acquisition-window/src crates/acquisition-window/tests crates/acquisition-desktop/src/page crates/acquisition-desktop/tests`:
  every reader of the searches and of which is shown.
- `git grep -n 'made' -- crates/acquisition-window/src/stats.rs`: how
  a count makes keys and how the read of an address mends one.
- `git grep -n -A12 'fn key' -- crates/acquisition-window/src/window.rs`:
  what the key of a list's rows covers.
- `git grep -n 'atPick\|editing\|statGroups\|unfind' -- crates/acquisition-desktop/src/page`:
  what the page holds between answers: the edits waiting, the rows
  wanted at the pick, the stat lines built, a finder's ask.

## Done when

- A test at the window's boundary holds the four acts: a search added
  is shown, empty and named by its key; shown, the form, the order,
  the open places and the pick are each search's own; named, and
  named blank; closed where shown with one after, with only one
  before, and as the only search. A key is never made twice over a
  run of adds and closes, and an act naming a closed search changes
  nothing.
- In one ask, a search closed and then an edit: the edit lands on the
  search then shown and on no other.
- The state with three searches, the second shown, is the same read
  back from its address. An address whose searches carry no key, two
  that carry one key, and a key shown that no search has each read as
  decision 1 says; `searches` of one with no key then one keyed 1,
  the key shown 1, shows the second.
- In a browser: a search added by its control and a name typed in its
  form; the first tab clicked shows the first search's form and rows
  (`shows_the_answer`), the second its own; a name changed by a
  double click and Enter, and left by Escape; the page reloaded shows
  both searches, the same one shown; a tab closed takes its search and
  no other. Across a switch: two searches whose stat lines carry the
  same keys and other stats each show their own stats' texts; two
  with one list, one having added a column the query compares, each
  show their own heads' controls; a search whose form is refused,
  switched to from one with rows, shows no row and no card of the
  other.
- `python3 -I tools/window-bar.py judge <lines>` exits 0 on each of
  three runs of the step's last commit that changes the product,
  each a `run` taken
  alone over a fresh clone of the pristine copy, their lines and
  tables added to `audits/desktop-2026-11/window/README.md` under
  this step's name.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A count of matches on a tab not shown: it would ask the search
  once for every tab at every answer.
- A search copied, a tab dragged to another place, a limit on how
  many searches a window holds.
- A search saved under a name outside the window (`acq`'s saved
  searches): slice B and after.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run.

## Report

`TEMPLATE.md`.
