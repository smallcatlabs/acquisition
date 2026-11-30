# desktop-window-w3b — The columns follow the search

W3b of `roadmap/briefs/desktop-window-design.md` (D8).

## Goal

The item list's columns are Name, Price and each value the search in
hand compares, so a person who filters on a thing sees it beside every
row and can order by it. The list of values is the one the search
crate already gives the CLI and `acq web`; the window's own table of
columns after the C++ app's goes.

## Inputs

- The owner, 2026-11-29, of the C++ app's 26 columns: "I wouldn't go
  out of our way to replicate them exactly yet. I like what we did
  with acq web. I believe it showed columns relevant to a search."
- C46 (shared semantics in Rust), C206 (a kept thing is found by a key
  equal to all it was derived from), C204 (a request's scope may name
  places), C209 (the form is the site's filters), C154 (a retirement
  names what holds its property), C185 (a measurement runs alone).
- `crates/acquisition-search/src/values.rs`, its module doc: the values
  a query compares, and "the default list" a rows view carries where
  it names none. `answer.rs`: `RowsOut::values`, `VALUES`, `STACK`.
- `crates/acquisition-search/src/words.rs`: `Line::of`, the row's one
  line as the CLI and `acq web` word it (`price`, `values`), and
  `value_cell`.
- `crates/acquisition-search/src/trade/vocabulary.rs`: `value_of`, the
  value a site filter compares, by its text.
- `crates/acquisition-window/src/columns.rs`, `outline.rs` (the rows
  asked of each stretch), `window.rs` (`cells`), `state.rs` (the order
  a search holds).
- `crates/acquisition-cli/src/web/page.rs`, `item_heads` and
  `window_rows`: how `acq web` heads and fills its value columns.
  Read; no file of `acq web` changes.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **The values are the search's default list.** The window names no
   list of its own: `COLUMNS`, `Shows` and `columns::computed` go, and
   with them the Q, Stack, Corr, Lvl and ilvl columns. A value appears
   because the query compares it, and `stack` because a match has one.
   *Why:* one rule already says which values a search is about.
2. **One list for the whole window.** The window asks each stretch of
   rows scoped to its own places, and the default list holds `stack`
   only where a match in scope has one, so two stretches could answer
   two lists. The list is asked once of the query over the league
   shown, kept by C206's rule beside the counted places, and named on
   every stretch's ask. *Why:* columns that change as a list scrolls
   are the fault `values.rs` already rules out for one answer.
3. **Name and Price stand first, always.** Name is as today. Price is
   the shown item's (D7, `ShownItem::price`) in the words `Line::of`
   gives a row that carries its item (`words::price_words`), so an
   open or absent price says so as the CLI's row does. Neither is a
   value: Name orders by name, Price orders nothing yet.
4. **A head says what a person filtered on.** Where a form line
   compares the value (`value_of` of a site filter's key equals the
   value's text), the head is that line's label; else it is the value's
   text as spelled. A cell is `value_cell`'s text.
5. **An order names `name` or a value's text.** `State::read` keeps an
   order whose text the search reads as a value (`parse_value`) and
   drops any other. An order by a value the query no longer compares
   keeps its column: the search joins a sort's value to the list.
6. **The document says what the page draws.** Its columns are the
   list as headed, each with whether a click orders by it and whether
   it is the order in hand; a row's cells stand in that order. The
   page learns no rule.

## Find first

- `git grep -n 'COLUMNS\|Shows::\|columns::\|computed()' -- crates/acquisition-window crates/acquisition-desktop tools`:
  every reader of the table.
- `git grep -n "\"by\"\|'by'\|\"ilvl\"\|\"lvl\"\|\"stack\"\|\"corr\"\|\"q\"" -- crates/acquisition-window/tests crates/acquisition-desktop/tests crates/acquisition-desktop/src/page tools/window-bar.py`:
  the tests, the page and the bar's tool where they name a column or
  an order.
- `git grep -n 'values_from_query\|fn stacked\|values_left_out' -- crates/acquisition-search/src`:
  where the default list is made and cut to `VALUES`.
- `git grep -n 'fn value_of\|fn value_cell\|fn price_words\|pub fn of(' -- crates/acquisition-search/src`:
  the calls decisions 3 and 4 name.

## Done when

- `git grep -n 'Shows::\|COLUMNS' -- crates/acquisition-window crates/acquisition-desktop`
  prints nothing.
- Over the seeded world, a test holds: a query that compares two
  values draws Name, Price and those two, in the query's order; the
  same query in a league one of whose places holds a stack draws
  `stack` in every stretch's rows, the places without a stack among
  them; the empty query draws Name and Price, and `stack` where the
  league has one.
- A site filter filled in the form heads its column with the capture's
  label for that filter; a value typed in the query box heads its
  column with its own text.
- An order by a value survives the address written and read back, and
  survives its filter being cleared with its column still drawn.
- The rows the page draws are those the window answers, cell for
  cell (`shows_the_answer`), with a value column in view.
- `python3 -I tools/window-bar.py judge` exits 0 on three runs of the
  step's last commit that changes the product, each taken alone as
  `desktop-window-w2b.md` has them, added to
  `audits/desktop-2026-11/window/README.md` under this step's name.
- A commit removing a column carries `retired X; held by Y` for each
  test that named it.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A column a person adds or removes, and the finder: W4.
- A column's width, its hiding, an order by price or by a place.
- Location and Fetched columns, which `acq web` has: after a sitting.
- A value's wording, `VALUES`, the default list: the search's.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run and the
pristine copy.

## Report

`TEMPLATE.md`.
