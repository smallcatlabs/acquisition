# notes — A translation's note names a clause by its text, never its place

## Goal
A note the trade translation writes about another clause reads true
wherever a frontend shows it. Today four notes name a filter or a
group by its place in the site's query (`stats.0.1`), which the
desktop window's reader has no way to find and which is the wrong
number there when an empty group stands before it (#421). After this
step no note names a place: a filter is named by its text, a group by
what it is. Closes #421.

## Inputs
- #421 (`gh issue view 421 --comments`).
- `crates/acquisition-search/src/trade/translate.rs`: the notes that
  format an `at` into their words (the group's reason for an
  unsupported filter, `emptied`, `refuse_group`, a weighted sum's stat
  with a bound of its own, and `its group … is unread`), and
  `StatRead::named`, which already names a filter by its quoted text
  and category for a weight's refusal.
- `crates/acquisition-window/src/form.rs` (`fold`) and `stats.rs`
  (`Site::line_at`): where a told's words are shown beside a line.
- C99 and C113 (a translation with a report, each clause labelled),
  C116 (no id in user-facing text), C122 and C153.
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **A note's words carry no place.** A filter is named by
   `StatRead::named`; a filter that has no readable text is "a filter
   of it". A group is named by its kind in a player's words (a count,
   a weighted sum, a `not`, an `if`), or as "its group" from one of
   its own filters. No data is added beside the words for a frontend
   to render: the report already prints each clause's own place on the
   clause's line, and that stays.
2. **One maker names a clause in a note.** Every note that speaks of
   another clause takes its name from one function, so a note added
   later cannot format an `at`.
3. **A defect's message is no note.** The `trade(…)` errors that say a
   clause "runs and writes no presence" are the build's own faults,
   name a place for whoever debugs them, and are unchanged.
4. **The window changes nothing.** It shows the search's words as they
   are; no rewriting of a told's text.

## Find first
- `git grep -n 'r\.at\|read\.at\|{at}\|group_id' --
  crates/acquisition-search/src/trade/translate.rs`: every place an
  `at` reaches a string; sort each into a note, a clause's own place
  in the report, or a defect.
- `git grep -n 'stats\.[0-9]' -- crates/*/tests crates/*/src
  CLI-REFERENCE.md MCP-REFERENCE.md README.md`: every pin and golden
  that holds a place inside a note's words.

## Done when
- One test in the search crate, over every fixture of
  `tests/trade-translate.toml` and every search of the oracle, holds
  that no note and no reason of any clause contains the place of any
  clause of that search. Putting an `at` back into one note fails it.
- A weighted sum with a bound on one stat, and a group whose own
  bounds run backwards, each tell their filters words that name the
  stat at fault by its text or not at all: a fixture of each, and one
  test over the window's document for the same two shapes.
- `acq search --trade`'s goldens for those shapes still print each
  clause's own place on its line; the diff of each golden shows only
  the notes' words changed.
- The gate is green on the step's tree.

## Not in scope
- What a clause's status is, or which clauses run: no translation
  changes, only words.
- The window's own lines and form.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; do not push and do not close an issue.

## Report
`TEMPLATE.md`.
