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
  C113 (a site search is a spelling of a query), C16 (a page holds no
  state its URL cannot rebuild), C208 (the window's rules link the
  search and the store alone), C79 (the capture is the owner's), C154
  (a retirement names what holds its property), C185 (a measurement
  runs alone).
- `crates/acquisition-search/src/trade/catalogue.rs`: `FILTERS_JSON`,
  the capture; `Disposition`; a row's `says`. The header of
  `reference/trade-catalogue-v1.toml`: a row's shape and its keys.
- `trade.rs`, `decode_json`; `trade/translate.rs`, `translate`, whose
  `Translation` gives the `tree` and a `Clause` per filter with its
  `at`, `status` and `notes`.
- `crates/acquisition-window/src/form.rs`: the table, `Texts`, `fold`;
  `state.rs`, `Search::is_open`: an open place is a default and a flip.
- `crates/acquisition-cli/src/web/form.rs`, `filter_path` and
  `emitted`: where `acq web` puts a filter in the site's query and
  which keys it makes inputs of. Read; no file of `acq web` changes.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **A line is a site filter or one of the window's own.** The site's
   lines are made once from `FILTERS_JSON`: a line a filter, in the
   capture's groups and order, with its label and every choice. `Asks`
   gains one variant for them. Its inputs are the keys a person fills,
   by the row's shape as `emitted` has them: an option, a `min` and a
   `max`, the socket words, a text. `disabled` is no input: a blank
   input is off. *Why:* the list exists once already.
2. **A site line means what the translation says.** `fold` writes the
   site inputs' texts as the site's query object, each filter where
   `filter_path` puts it (a text that reads as a number is one, any
   other stands as typed); `decode_json` and `translate` read it; the
   translation's tree is joined with the own lines' and the query
   box's as today. The window reads no row's `lands`, and no row or
   line of the translation changes for the form. *Why:* C46.
3. **What a line says of itself is the same call's.** A line is named
   by the `at` its clause carries: `<group>.<filter>`, and `status`
   for `status_filters.status`. A clause that does not run, or has
   notes, is told beside its line as a `Fault` is today. A filter
   whose row does not run (unsupported, listing only) is a line with
   no input and its row's `says`, so `Texts` cannot hold a text the
   search will not run. A group none of whose filters runs is not
   drawn.
4. **The state keeps its shape.** `Texts` holds a text by input name,
   a site input's `<at>.<key>`. An address naming a line that is gone
   drops it at the read, as `State::read` does now.
5. **An own flag is Any, Yes or No.** `Asks::Ticked` is replaced by a
   flag that means nothing, its term, or the not of its term, drawn
   as the site's Any, Yes, No filters are. A site flag means what its
   option translates to, which is not always a term and its not.
6. **The own lines** are `tab`, `name`, `priced` (a flag), `query`,
   and each C++ filter the capture has no filter for that `acq search
   --describe` can say today. One the language cannot say is not
   built: send the designing session its issue's text (`area:search`,
   `trigger:step`), which files it and returns the number. An own
   line names its heading: a capture group's title puts it at that
   group's end, none is the top row, any other is a group after the
   site's. `Group` and its headings go.
7. **A group is open where it holds a text or a person opened it.**
   The state holds the groups opened by hand, in the address; a click
   on a heading is an act that adds or removes one. A group holding a
   text is always open, so a filter in force is never hidden.

## Find first

- `git grep -n 'LINES\|Group::\|FormLine\|Asks::\|\.heading' -- crates/acquisition-window crates/acquisition-desktop tools`:
  every reader of the table and of the document's form.
- `git grep -n -w 'rarity\|sockets\|links\|colors\|linked\|reqlevel\|quality\|level\|map_tier\|ilvl\|priced\|corrupted\|fractured' -- crates/acquisition-window/tests crates/acquisition-desktop/tests crates/acquisition-desktop/src/page tools/window-bar.py`:
  each hit is an input's name, a word of the query language or an
  item's drawing; only the first changes.
- `git grep -n "'input'\|'change'\|checkbox\|select" -- crates/acquisition-desktop/src/page`:
  where the page reads a control.
- `sed -n '1,90p' crates/acquisition-search/reference/trade-catalogue-v1.toml`:
  shapes, keys, and how a `max` of 0 and an option's `true` are read.
- The C++ app's filters, as claims:
  `git -C "$(git rev-parse --path-format=absolute --git-common-dir)/../../acquisition-qt" show da7b3cd4:src/filters/filterspec.cpp`.
- The capture's filters:
  `python3 -I -c "import json;[print(g['id'],f['id'],f.get('text')) for g in json.load(open('crates/acquisition-search/reference/trade-filters-2026-11-17.json'))['result'] for f in g['filters']]"`.

## Done when

- `git grep -n 'reqlevel\|map_tier\|is:corrupted\|sockets\.' -- crates/acquisition-window/src`
  prints nothing.
- One test walks the capture with no list of its own. The document's
  groups, their order, each line's label and each choice are the
  capture's. A filter whose row runs has inputs; with a sample in
  each, and with each of its choices in turn, the fold's text equals
  the text `translate` writes of the same site query. One whose row
  does not run has no input, and `Texts::set` refuses its names.
- The same equality holds for sockets by colour, a link group and two
  filters together.
- Every own flag folds Yes to its term, No to its not, Any to nothing.
- In a browser: a line that does not run has no control; a number
  typed in a range filter draws the rows the window answers; a group
  opened by hand and one holding a text are open after a reload.
- `python3 -I tools/window-bar.py judge` exits 0 on three runs of the
  step's last commit that changes the product, each taken alone as
  `desktop-window-w2b.md` has them, added to
  `audits/desktop-2026-11/window/README.md` under this step's name.
- That record lists each C++ filter beside the line that states it:
  a site line that runs, one that does not, an own line, or the
  number of the issue for a word the language lacks.
- A commit removing a hand-written line carries `retired X; held by
  Y` for each test that named it.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- Stat filters, the finder, a name's autocomplete: W4. Columns: W3b.
- A new word of the language, a catalogue row, the translation.
- A control for the defences' reading (C142, as displayed): later.
- A trade URL pasted in, or a link to the site: after W4.
- A second arrangement of the form.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run and the
pristine copy.

## Report

`TEMPLATE.md`.
