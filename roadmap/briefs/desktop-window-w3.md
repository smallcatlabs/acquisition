# desktop-window-w3 — The search form is the trade site's filters

W3 of `roadmap/briefs/desktop-window-design.md` (D6).

## Goal

The window's search form is the trade site's own filters, made from
the capture the search crate ships and meaning what the search's
trade translation says, beside a few lines of the window's own and
the query box. No filter the site has is written by hand in the
window, so the form cannot disagree with `acq search --trade`, and a
player meets the panel their hands know.

## Inputs

- The owner, 2026-11-29: one search panel in the trade site's shape,
  not two modes ("Yes, one panel"); a flag is Any, Yes or No; the C++
  app is not copied.
- C46 (a surface that evaluates for itself is a second semantics),
  C113 (a site search is a spelling of a query), C208 (the window's
  rules link the search and the store alone), C16 (the address is the
  state), C79 (the capture is the owner's, a governed input), C154 (a
  retirement names what holds its property), C185 (a measurement runs
  alone).
- `crates/acquisition-search/src/trade/catalogue.rs`: `FILTERS_JSON`,
  the capture; `Disposition`; a row's `says`. The header of
  `reference/trade-catalogue-v1.toml`: a row's shape and the keys a
  filter's value takes.
- `trade.rs`, `decode_json`; `trade/translate.rs`, `translate`, whose
  `Translation` gives the `tree` and a `Clause` per filter: `at`
  (`<group>.<filter>`), `status`, `notes`.
- `crates/acquisition-window/src/form.rs`: the table, `Texts`, `fold`.
- `crates/acquisition-cli/src/web/form.rs`, its module doc: how `acq
  web` writes a form's fields as the site's query. Read; not linked,
  moved or changed.
- The C++ app's filters with no site filter (`acquisition-qt@da7b3cd4`,
  `src/filters/filterspec.cpp`, as claims): Tab, Priced, Influenced,
  Enchanted, chaos DPS, Alt. art. Its mods are W4.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **A line is a site filter or one of the window's own.** The site's
   lines are made once from `FILTERS_JSON`: a line a filter, in the
   capture's groups and order, with its label and its choices. `Asks`
   gains one variant for them, whose inputs are the keys the filter's
   catalogue row's shape takes. *Why:* the list exists once already.
2. **A site line means what the translation says.** `fold` writes the
   site inputs' texts as the site's query object (a text that reads
   as a number is one, any other stands as typed), `decode_json` and
   `translate` read it, and the translation's tree is joined with the
   own lines' and the query box's as today. The window reads no row's
   `lands`. *Why:* C46; the CLI and the MCP tools read the same call.
3. **What a line says of itself is the same call's.** A clause that
   does not run, or carries notes, is told beside the line its `at`
   names, as a `Fault` is today. A filter whose catalogue row does not
   run is a line with no input and its row's `says`: `Texts` holds no
   text for it, so the form cannot ask what the search will not run.
   A group none of whose filters runs is not drawn.
4. **The state keeps its shape.** `Texts` holds a text by input name;
   a site input's is `<group>.<filter>.<key>`. An address naming a
   line that is gone drops it at the read, as `State::read` does now.
5. **A flag is Any, Yes or No.** `Asks::Ticked` is replaced by a flag
   that means nothing, its term, or the not of its term, drawn as the
   site's own Any, Yes, No filters are.
6. **The own lines** are `tab`, `name`, `priced` (a flag), `query`,
   and each of Influenced, Enchanted and chaos DPS that `acq search
   --describe` can say today. One the language cannot say is not
   built: its issue's text goes to the notes folder (`area:search`,
   `trigger:step`). An own line names its heading: a capture group's
   title puts it at that group's end, none is the top row, any other
   is a group after the site's. `Group` and its headings go.
7. **A group opens and closes in the page.** The document says which
   groups hold a text, and those are drawn open, the rest closed. An
   answer never closes a group. The address holds none of it.

## Find first

- `git grep -n 'LINES\|Group::\|FormLine\|Asks::\|\.heading' -- crates/acquisition-window crates/acquisition-desktop tools`:
  every reader of the table and of the document's form.
- `git grep -n 'rarity\|corrupted\|sockets\|reqlevel\|ticked' -- crates/acquisition-window/tests crates/acquisition-desktop/tests crates/acquisition-desktop/src/page tools/window-bar.py`:
  the tests and the page code that name a line this step removes.
- `sed -n '1,90p' crates/acquisition-search/reference/trade-catalogue-v1.toml`:
  shapes, keys, and how a `max` of 0 and an option's `true` are read.
- `git grep -n 'fn normal\|"min" | "max"' -- crates/acquisition-cli/src/web/form.rs`:
  `acq web`'s rule for a number and for what is dropped as empty.

## Done when

- `git grep -n 'reqlevel\|map_tier\|is:corrupted\|sockets\.' -- crates/acquisition-window/src`
  prints nothing: no site filter's term is written in the window.
- One test walks every filter of the capture, with no list of its
  own. A filter whose row runs has inputs, and with a sample in each
  it folds to a query that binds, the clause at its line running. One
  whose row does not run has no input, and `Texts::set` refuses its
  names.
- For a table of forms (a range, an option, sockets by colour, a link
  group, two filters together), the fold's text equals the text
  `translate` writes of the same site query.
- Every Any, Yes, No filter and every own flag folds Yes to a term,
  No to its not and Any to nothing.
- In a browser: a line that does not run has no control; a number
  typed in a range filter draws the rows the window answers; a group
  holding a text is open after a reload.
- `python3 -I tools/window-bar.py judge` exits 0 on three runs of the
  step's last commit that changes the product, each taken alone as
  `desktop-window-w2b.md` has them, their lines and tables added to
  `audits/desktop-2026-11/window/README.md` under this step's name.
- That record lists each of the C++ app's filters beside the line
  that states it, or the issue's file where none does.
- The commit removing a hand-written line carries `retired X; held
  by Y` for each test that named it.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Stat filters, the finder, a name's autocomplete: W4. Columns: W3b.
- A new word of the language: an issue (decision 6).
- A control for the defences' reading (C142, as displayed): later.
- A trade URL pasted in, or a link to the site: after W4.
- Any file of `acq web`. A second arrangement of the form.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run and the
pristine copy.

## Report

`TEMPLATE.md`.
