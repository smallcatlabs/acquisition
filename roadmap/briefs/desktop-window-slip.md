# desktop-window-slip — A text an input cannot read stops the search

Issue #430, from the page seat's rerun
(`audits/desktop-2026-11/seat/REPORT-2.md`, T5; faults 1 and 11).

## Goal

One rule for a slip, where there are two behaviours. Today a text that
is no number in a number box is told under its line and the search
runs without the line, a wider list than was asked for; half a query
in the query box refuses the search and keeps the last list, dimmed,
and nothing over the list says the form is on hold. After this step a
text an input cannot read as its kind stops the search whichever
input holds it, and a stopped search says so where the eyes are.

What is *read and not run* (a filter this build does not translate, a
weighted sum over a total) is not a slip: it stays a line left out and
said over the list, as `desktop-window-seat1` built it.

## Inputs

- C99 (a translation with a remainder is never run as equivalent),
  C46 (the page holds no rule), C143 (a shared text speaks the
  request's words), C116 (no id in a person's text), C187 (a
  presentation rule is held by a browser check), C122, C153 and C154
  (pinned once; a finding joins a test that exists; a retirement names
  its holder), C185.
- `crates/acquisition-window/src/form.rs`: the module doc, `fold` and
  its doc, `Refusal`, `Told`, `number`, `site_value`, `NO_CHOICE`;
  `stats.rs`, `Stats::site`, `group_parts`; `document.rs`,
  `Body::Refused`, `Drawn::says`.
- `crates/acquisition-search/src/trade/translate.rs`, `number`, and
  `exact::reads`: the search's rule for a number it reads (digits, at
  most ten whole and four decimal), private to the search today.
- `crates/acquisition-desktop/src/page/draw.js`: the refusal's box,
  which already stands after the line of the input a refusal names;
  the list's notice (`#says`); the pane's `refused` class.
- `roadmap/briefs/desktop-window-seat1.md`, decision 3, which this
  step narrows.

## Decisions

1. **An input's text is read as its control's kind, in one place,
   before anything is translated.** A number box's text is a number
   the search reads or it is a slip; a choice's text is one of its
   choices or it is a slip. This holds for every input of those kinds:
   a filter's, a stat line's min, max and weight, and a stat group's
   own bounds. A box that holds no text is no slip. What a number is
   has one owner, the search: it gains one public reader of its rule,
   and the form's `number` (a person's comma, spaces and exponent)
   holds what it read to that rule through it. The rule is written
   nowhere twice.
2. **A slip is a refusal naming its input**, the same `Refusal` the
   query box's is: the search is not run, the page keeps the last
   list dimmed, and the refusal's box stands under the slip's line,
   or under its group's head for a group's bound (the page places it
   by the input alone, whatever holds the input).
   Where several inputs slip, the first in the form's order is named;
   the query box's is last. The refusal's words say what the input
   takes and what it holds, in a person's words, with no key of the
   site's query in them.
3. **No text is special.** A number half typed (`-`, `.`, `1e`) is a
   slip while it stands, as half a query is. Add no rule that waits,
   guesses or forgives.
4. **No line is told "not a number" any more.** The words a line was
   told for a slip, and the sentence over the list for it, go with the
   path that made them. If the translation can still answer that a
   value is no number for a text the form passed, that is a fault in
   decision 1's reading, not a second path to keep.
5. **A refused search says so over its list.** The document's refused
   body carries one sentence, made by the window: `This search is not
   run until <label> can be read: <the refusal's message>`, the label
   being the one the form draws the input's line under, with the
   input's part where it has one (`min`); a group's bound is named by
   the group's label. The page draws it in the
   list's notice, as it draws a drawn list's sentences, and draws
   nothing else new.

## Find first

- `git grep -n 'site_value\|fn number\|NO_CHOICE\|takes_number' -- crates/acquisition-window/src`:
  every place a text becomes a value.
- `git grep -n 'not a number\|no number the search reads' -- crates`
  and `git grep -n 'NO_CHOICE\|Told\|told' -- crates/acquisition-window/tests`:
  candidates. Only the window's path for a text typed in a form goes;
  the translation's own answer to a site query handed to it, a stored
  item's reasons, the catalogue's and the daemon's words stay.
- `git grep -n -i 'refus' -- crates/acquisition-window crates/acquisition-desktop`:
  the refusal's makers, readers and tests.
- `git grep -n 'LanguageError' -- crates/acquisition-window/src crates/acquisition-search/src/error.rs`:
  what a refusal's error is made of. Its constructor is the search's
  own; choose the smallest shape that lets the form say a slip with
  one `Refusal` type and one path in the page, and say which in the
  report.
- `git grep -n 'acquisition_window' -- crates/acquisition-cli crates/acquisition-mcp`:
  whether another frontend folds this form. If one does, its goldens
  are regenerated and their diff read, and the report says so.
- `git grep -n 'says' -- crates/acquisition-window crates/acquisition-desktop/src/page crates/acquisition-desktop/tests`:
  the notice and its tests.

## Done when

One commit per decision that changes behaviour, its test named for
the fault; a case that joins a test already there says so.

- At the window's boundary, as a table: for a filter's number box, a
  stat line's min, max and weight, and a count's and a weighted
  group's bounds, each of `seventy`, `-`, `1e`, `1,234`, eleven whole
  digits and five decimals is a refusal naming that input, and makes
  no query; `70`, `7,5`, ` 70 ` and an empty box are none. A choice holding a text that is none of its choices is a
  refusal naming it. Two slips name the first in the form's order; a
  slip beside half a query names the slip.
- No form's texts make a line told that it holds no number: the
  table above meets no such `Told`, and the words are in no golden.
- The refused body's sentence names the input by its label and part,
  for a filter's box, a stat's box, a group's bound and the query
  box, and holds no key of the site's query.
- In a browser: with a list drawn, `seventy` typed in a stat's min
  keeps the rows, dims them, puts the refusal's box under that line
  and the sentence in the list's notice; the address holds the text;
  `70` typed over it draws the narrowed list and clears both. The
  same with half a query in the query box, whose sentence names it,
  and with a weighted group's min, whose box stands under its head.
- `desktop-window-seat1`'s cases of a number box that names its line
  over the list are retired by name, each with what now holds it.
- `tools/window-bar.py` plays and judges as before. The bar, as
  `desktop-window-w5.md`'s done-when has it (three runs, each started
  at a one-minute load under 3), recorded in
  `audits/desktop-2026-11/window/README.md` as a section added and
  none replaced.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The words of a line read and not run, the query language's help and
  clickable readings (#426); a total or a blank weight inside a
  weighted sum (#425); the small faults of #431.
- What the query box refuses and its readings, which stay as they are.
- `acq web`'s pages and `acq search`.
- A sign of work while a search runs.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run. Try the
browser checks at 800 x 600 with a long stat's label: the notice
pushes no pane off the window.

## Report

`TEMPLATE.md`. Say also what a person meets on the way through a
number (`-7`, `1.5`), key by key, as you saw it in a browser.
