# desktop-window-w4a — Stat filters, picked by a finder

W4a of `roadmap/briefs/desktop-window-design.md` (D13, D14).

## Goal

A person adds a stat to the search by typing a few of its words and
picking it, bounds it, and groups stats as the trade site does: And,
Not, If, Count and both weighted sums. A stat line means what the
search's trade translation makes of it, as every site filter does
since W3. A line a person adds keeps a name of its own, so a text can
reach no other line whatever was removed meanwhile.

## Inputs

- The owner, 2026-11-29 and 30: the dropdown and autocomplete built
  for `acq web`, not the C++ app's; of the site's stat group types,
  "All six".
- C209 (the form is the site's filters, meaning what the translation
  says), C46 (a surface that evaluates for itself is a second
  semantics), C16 (a page holds no state its URL cannot rebuild), C208
  (the window's rules link the search and the store alone), C154 (a
  retirement names what holds its property), C185 (a measurement runs
  alone).
- `crates/acquisition-search/src/trade/vocabulary.rs`: `vocabulary`,
  the stats holding the words asked, each with its texts, its group
  and its clause's status alone and bounded; `entries`, the same of
  given ids.
- `trade/translate.rs`: how the query's `stats` are read (a group's
  `type`, `value` and `filters`; a filter's `id` and `value`), the
  clauses' `at` (`stats.<n>`, `stats.<n>.<m>`), and `group_value_keys`
  and `stat_value_keys`, the keys a kind takes. The catalogue's rows
  `stats.<kind>` and `stats.filter.option`.
- `crates/acquisition-window/src/form.rs` (`groups`, `input`, `Texts`,
  `fold`, `Told`) and `state.rs` (`Search`, `Search::edit`, `Act`).
- `crates/acquisition-cli/src/web/assets/lists.js`, its header: how
  `acq web`'s finder behaves. `web/form.rs`, `normal`: a stat group
  with no filter says nothing. Read; no file of `acq web` changes.
- CI on `main`, by `TEMPLATE.md`'s two commands, at launch.

## Decisions

1. **A search holds its stat groups, in order.** A group is a kind and
   its stats, a stat an id of the vocabulary. Each group and each stat
   has a key the search makes as it is added and never makes again.
   A search starts with none.
2. **An added line's inputs are `<key>.<part>`**, the parts the
   translation's two lists give for the group's kind, less any whose
   catalogue row does not run (`option`). Their texts lie in the
   search's `Texts`, and `Search::edit` stays the one way a text
   changes: a name of no line the search holds changes nothing. An
   own input's name has no dot and a site input's two, so no name is
   two things.
3. **Four acts.** A group added, of a kind. A stat added to a group by
   its key, or to none, which makes an And group to hold it. A group's
   kind changed, which drops the texts its new kind does not take. A
   group or a stat removed, with its texts. An act naming a kind the
   catalogue does not run, a stat the vocabulary lacks or runs
   neither alone nor bounded, or a key the search has not, changes
   nothing.
4. **The fold writes them as the site's `stats`**, the groups in
   order, a group with no stat left out, a text read as W3 reads a
   site input's, and `translate` reads the whole query once. What a
   clause says is told beside the group or the stat it stands at.
5. **The document's stat section** is a group of the form after the
   site's. It is open where it holds a stat or a person opened it. It
   draws each stat group with its kind among the kinds the catalogue
   runs, its inputs, and its stats, each by the vocabulary's text and
   group. The six kinds' words are a table of the window's own, held
   by a test to the catalogue's rows that run.
6. **The finder** is `POST /find`: which finder and the words typed
   in, the entries out, at most a stated count and how many more
   matched. It is a function in the window's crate of its arguments
   and the build. An entry that would add nothing (decision 3) is
   listed with why and cannot be picked. The page's part is one
   module that behaves as `lists.js`'s finder does: a newer ask
   retires an older, the arrows move a mark, Enter picks, Escape
   empties. A pick sends an act through the asker.
7. **The first keystroke is not the slow one.** What the finder and
   the translation load on first use is loaded as the program starts,
   off the path of the first ask.

## Find first

- `git grep -n 'fn input\|fn edit\|held_in\|pub enum Act' -- crates/acquisition-window/src`:
  where a name is resolved, a text set and a group found open.
- `git grep -n 'pub fn vocabulary\|pub fn entries\|fn group_value_keys\|fn stat_value_keys\|"stats\.' -- crates/acquisition-search/src/trade crates/acquisition-search/reference/trade-catalogue-v1.toml`:
  the calls and rows the decisions name.
- `git grep -n 'assets/\|\.route(' -- crates/acquisition-desktop/src crates/acquisition-desktop/tests/served.rs`:
  the routes, and the test that says what each served script owns.
- `sed -n '1,40p' crates/acquisition-cli/src/web/assets/lists.js`: the
  finder's behaviour, in its author's words.

## Done when

- For each kind the catalogue runs, a test adds a group and stats by
  acts, fills every input the document draws, and holds the fold's
  text to the text `translate` writes of the same site query. The
  kinds are read from the catalogue, not listed in the test.
- With three stats in a group, removing the first leaves the other
  two their texts, and an edit naming the removed stat's input changes
  nothing; a key is never made twice in a search.
- A kind changed drops the texts the new kind does not take and keeps
  the rest. Every act of decision 3's last sentence leaves the state
  as it was.
- The state with groups, stats and texts is the same read back from
  its address; a stat the vocabulary lacks is dropped at the read.
- `find` lists what `vocabulary` lists for the same words, in its
  order; an entry that runs neither way cannot be picked.
- In a browser: words typed in the finder list entries; an arrow and
  Enter add the stat, its group drawn open; a number typed in its
  `min` draws the rows the window answers; the page reloaded shows the
  same groups, stats and texts; a stat removed takes its line and no
  other.
- The step's report gives the time of the first `find` and of a
  later one in a release build started cold, before and after
  decision 7.
- `python3 -I tools/window-bar.py judge` exits 0 on three runs of the
  step's last commit that changes the product, each taken alone as
  `desktop-window-w2b.md` has them, added to
  `audits/desktop-2026-11/window/README.md` under this step's name.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A column a person adds, a finder for the name: W4b. Search tabs:
  W4c.
- A stat's `option`, a line switched off without removing it, a group
  dragged to another place.
- A catalogue row, the translation, the vocabulary: the search's.
- Any file of `acq web`.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run and the
pristine copy.

## Report

`TEMPLATE.md`.
