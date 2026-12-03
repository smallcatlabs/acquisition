# desktop-window-w4b — A column a person adds

W4b of `roadmap/briefs/desktop-window-design.md` (D8, D14).

## Goal

A person adds a column to the item list by typing a few words of a
value and picking it from the finder W4a built, and removes it again.
The added columns stand after the ones the search compares, are kept
with the search through a reload, and are headed in the trade site's
words. A stat line's own column is headed by its stat's text too.

## Inputs

- The owner: `acq web`'s dropdown and autocomplete; columns relevant
  to a search as the starting point.
- C206 (a kept thing is found by a key equal to all it was derived
  from), C16 (a page holds no state its URL cannot rebuild), C187 (a
  script's presentation rule is held by a browser check), C185 (a
  measurement runs alone).
- `crates/acquisition-search/src/trade/vocabulary.rs`: `values`, the
  entries a column can be added by that hold the words asked, each
  with its id, its texts, its group and the value it reads;
  `value_of`, the value an entry reads, by its id.
- `crates/acquisition-window/src/columns.rs`: `Values::of`, the one
  list for the window, and `head`; `find.rs`, the finder's kinds;
  `state.rs`, `orderable` and a search's fields; `stats.rs`, the stat
  lines a search holds.
- `crates/acquisition-search/src/answer.rs`: `VALUES`, the most values
  a row carries, and how a rows view that names its values is read.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **An added column is an entry of the value listing, by its id.** A
   search holds the ids a person added, in the order added, each once.
   Its value is `value_of` the id and its head the entry's first text,
   so the address holds no value's spelling and no label. An id the
   listing lacks is dropped at the read.
2. **Two acts.** A column added by its entry's id, and a column
   removed by it. An id the listing gives no value for, one whose
   value an id the search holds already reads (the same id, or
   another of the same text), and one more than the list has room
   for change nothing: the search holds at most `VALUES` less one,
   the order's place. So an added value has one id and one head, and
   the read of an address keeps the first of two that read one.
3. **One list still.** `Values::of` gives the default list as today,
   then each added value it lacks, in the order added. Where that
   passes `VALUES`, the query's own values are cut from their end, the
   order's value and the added kept. What is kept (C206) is keyed by
   the added ids as well, and the key of the rows a page holds
   (`Listed::key`) covers the values they were drawn with, so a
   page never shows a row's old cells under new heads. *Why:* a
   person's own choice outlasts what the query happens to compare.
4. **One rule for a head.** A value is headed by the form line that
   compares it (as today), else by the text of a stat line the search
   holds that reads it, else by the added entry that reads it, else by
   its own text. The document says of each head whether a person added
   it, and such a head carries the control that removes it. A column
   both added and compared stays when the add is removed.
5. **The finder gains a kind**, the values: `find` answers it from
   `values`, in its order, an entry by its first text and group. The
   page stands one finder at the end of the heads; a pick sends the
   column's act. `find.js` learns no rule: where a finder stands and
   what its pick sends are the document's and the listener's.

## Find first

- `git grep -n 'Values::of\|fn head\|fn heads\|LABELS' -- crates/acquisition-window/src`:
  where the list and its heads are made.
- `git grep -n 'pub enum Finder\|Finder::Stat\|"finder"' -- crates/acquisition-window crates/acquisition-desktop`:
  every place a finder's kind is named.
- `git grep -n 'pub fn values\|pub fn value_of\|pub const VALUES' -- crates/acquisition-search/src`:
  the calls the decisions name.
- `git grep -n -e finder -e PICKS -e heads -e columns -e dataset.column -e ColumnHead -- crates/acquisition-window crates/acquisition-desktop`:
  where the page and the tests name a finder's kind, a head or the
  columns.
- `git grep -n -A12 'fn key' -- crates/acquisition-window/src/window.rs`:
  what the key of a list's rows covers today.

## Done when

- A test at the window's boundary holds, for a value the query
  neither compares nor orders by: an entry added draws its column
  after the query's, headed by the entry's text, in every stretch;
  removed it is gone. Added twice, or by a second id of the same
  text, it stands once and the first id removes it. An id the
  listing lacks, or gives no value, changes nothing.
- A value the query compares, added, keeps its one column and its
  head from the form line, and stays when the add is removed.
  Decision 4's order is held case by case: a form line before a
  stat line before an added entry before the value's own text.
- With the query comparing `VALUES` values and one column added, the
  added column and the order's value are drawn and the query's last
  are not; a column added past the room the list has changes nothing.
- A stat line with a bound heads its column with the stat's text.
- The state with added columns is the same read back from its
  address; an id the listing lacks is dropped at the read.
- `find` lists, for the values' kind, what `values` lists for the same
  words, in its order.
- In a browser: words typed in the heads' finder list entries; Enter
  adds the column, drawn with its cells in the rows in view
  (`shows_the_answer`); the page reloaded shows it; its remove control
  takes it and no other column. With two stretches each scrolled
  into view, a column added and then removed, the first stretch
  scrolled back to shows the answer's cells each time.
- `python3 -I tools/window-bar.py judge` exits 0 on three runs of the
  step's last commit that changes the product, each a `run` taken
  alone over a fresh clone of the pristine copy, their lines and
  tables added to `audits/desktop-2026-11/window/README.md` under
  this step's name.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A finder for the item's name: not built (`decisions/frontends.md`,
  "Not doing").
- A column moved, widened or hidden; the query's values a full list
  left out, counted and shown.
- A value typed by hand as a column: the query box draws what it
  compares.
- A long choice of the form drawn through the finder: a later step.
- The value listing, `VALUES`: the search's. Any file of `acq web`.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run.

## Report

`TEMPLATE.md`.
