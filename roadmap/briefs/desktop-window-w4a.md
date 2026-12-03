# desktop-window-w4a — Stat filters, picked by a finder

W4a of `roadmap/briefs/desktop-window-design.md` (D13, D14).

## Goal

A person adds a stat to the search by typing a few of its words and
picking it, bounds it, and groups stats as the trade site does: And,
Not, If, Count and both weighted sums. A stat line means what the
search's trade translation makes of it, as every site filter does
since W3, and keeps a name of its own while it lives.

## Inputs

- The owner: `acq web`'s dropdown and autocomplete, not the C++
  app's; of the site's stat group types, "All six".
- C209 (the form means what the translation says), C16 (a page holds
  no state its URL cannot rebuild), C187 (a script's presentation
  rule is held by a browser check), C208 (the window's rules link
  the search and the store alone), C185 (a measurement runs alone).
- `crates/acquisition-search/src/trade/vocabulary.rs`: `vocabulary`,
  the stats holding the words asked, each with its texts, group and
  status alone and bounded; `entries`, the same of given ids.
- `trade/translate.rs`: how the query's `stats` are read, the
  clauses' `at` (`stats.<n>`, `stats.<n>.<m>`), and
  `group_value_keys` and `stat_value_keys`. The catalogue's rows
  `stats.<kind>` and `stats.filter.option`.
- `crates/acquisition-window/src/form.rs` (`groups`, `input`, `Texts`,
  `fold`, `Told`) and `state.rs` (`Search`, `Search::edit`, `Act`).
- `crates/acquisition-cli/src/web/assets/lists.js`, its header: how
  `acq web`'s finder behaves. Read; no file of `acq web` changes.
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
   own input's name has no dot and a site input's two.
3. **Four acts.** A group added, of a kind. A stat added to a group by
   its key, or to none, which makes an And group to hold it. A group's
   kind changed, which drops the texts its new kind does not take. A
   group or a stat removed, with its texts. An act naming a kind the
   catalogue does not run, a stat the vocabulary lacks or runs
   neither alone nor bounded, or a key the search has not, changes
   nothing. One that changes the groups lets go the flips made
   under the filter, as `Search::edit` does, and keeps the kept.
4. **The fold writes them as the site's `stats`**, the groups in
   order, a group with no stat left out, a text read as W3 reads a
   site input's, and `translate` reads the whole query once. What a
   clause says is told beside the group or the stat it stands at.
5. **The document's stat section** is a group of the form after the
   site's, open where it holds a stat or a person opened it. Each
   stat group is drawn with its kind as a choice among the kinds
   the catalogue runs (a choice made is the kind's act), a control
   that removes it, its inputs, its stats, each by the vocabulary's
   text and group with a control that removes it, and a finder of
   its own, whose pick adds to that group. After the groups stands
   a choice of kinds that adds a group and, where the search holds
   no group, a finder whose pick makes the And group. The kinds'
   words are a table of the window's own, held by a test to the
   catalogue's rows that run.
6. **The finder** is `POST /find`: which finder and the words typed
   in, the entries out, at most a stated count and how many more
   matched. It is a function in the window's crate of its arguments
   and the build. An entry that would add nothing (decision 3) is
   listed with why and cannot be picked. The page's part is one
   module that behaves as `lists.js`'s finder does: a newer ask
   retires an older, the arrows move a mark, Enter picks, Escape
   empties. A pick sends the stat's act through the asker, naming
   the group its finder stands in.
7. **The first keystroke is not the slow one.** What the finder and
   the translation load on first use is loaded as the program starts,
   off the path of the first ask. Measured in a release build
   started `--no-window` over a clone, two seconds after it prints
   its address: the first request it is ever sent is a `POST` of
   the stat finder's ask for `life` to `find`, timed by `curl -s -o
   /dev/null -w '%{time_total}'`, then the same again. The first is
   within 100 ms.

## Find first

- `git grep -n 'fn input\|fn edit\|held_in\|pub enum Act' -- crates/acquisition-window/src`:
  where a name is resolved, a text set and a group found open.
- `git grep -n 'pub fn vocabulary\|pub fn entries\|fn group_value_keys\|fn stat_value_keys\|"stats\.' -- crates/acquisition-search/src/trade crates/acquisition-search/reference/trade-catalogue-v1.toml`:
  the calls and rows the decisions name.
- `git grep -n 'assets/\|\.route(' -- crates/acquisition-desktop/src crates/acquisition-desktop/tests/served.rs`:
  the routes, and the test that says what each served script owns.

## Done when

- For each kind the catalogue runs, read from it and not listed, a
  test adds a group and stats by acts and holds the fold's text, and
  what each line is told, to what `translate` writes and reports of
  the same site query: once with every drawn input filled, and once
  as a query that runs and adds a term (a weighted sum by its
  group's bounds and a weight above nothing on each stat, no stat
  bounded). An empty group before it does not move what is told.
- With three stats in a group, removing the first leaves the other
  two their texts, and an edit naming the removed stat's input changes
  nothing; a key is never made twice in a search.
- A kind changed drops the texts the new kind does not take and keeps
  the rest. An act decision 3 says changes nothing leaves the state
  as it was. `a_toggle_flips_a_place_for_good_or_for_the_filter_in_hand`
  holds each of the four acts to let the filter's flips go and keep
  the kept.
- The state with groups, stats and texts is the same read back from
  its address; a stat the vocabulary lacks is dropped at the read.
- `find` lists what `vocabulary` lists for the same words, in its
  order; an entry that runs neither way cannot be picked.
- In a browser: words typed in the finder list entries; an arrow and
  Enter add the stat, its group drawn open; a number typed in its
  `min` draws the rows the window answers; a Count group added by
  its control takes a stat from its own finder and a `min` of its
  own; the page reloaded shows the same groups, stats and texts; a
  stat removed takes its line and no other. With the finder's
  replies held: a later ask's entries stand though the earlier is
  let go last; Escape empties the box and its list; Enter on an
  entry that cannot be picked adds nothing.
- Decision 7's two times, before it and after, stand in the commit
  that builds it, the first after it within 100 ms.
- The bar, as `desktop-window-w3b.md`'s done-when has it: `judge` 0
  on three runs of the step's last product commit, recorded under
  this step's name.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A column a person adds, the name's finder: W4b. Search tabs: W4c.
- A stat's `option`, a line switched off without removing it, a group
  moved. A part the translation's lists give and
  its reading then refuses (a stat's own bound in a weighted sum) is
  drawn and told so: the lists are the search's.
- A catalogue row, the translation, the vocabulary: the search's.

## Rules

`TEMPLATE.md`, and `desktop-window-w2b.md`'s for a timed run.

## Report

`TEMPLATE.md`.
