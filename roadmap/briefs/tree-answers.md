# tree-answers — The search's answers shaped for a tree

## Goal

The search answers what a tree of tabs needs, with no window in it:
the count for every place under a query from one pass over the
corpus, and a search told where to look, which reads and counts
only the places its scope names. So opening, scrolling and sorting
a tab under a search costs the size of the tab, nothing is held
between asks, and the desktop window's count, batch and hold rules
are never written (`roadmap/briefs/tree-answers-design.md`, ruled
in #358; this is #362).

## Inputs

- C204 (a scope may name places; entered, unbuilt), C96 (place is
  terms, and the realm is never a term: unchanged), C98 (no answer
  is held between asks), C100 (one answer shape), C162 (coverage
  is one derivation over a set of places), C46 (semantics in
  Rust), C122 and C153 (where a test lives), C185 (a measurement
  runs alone).
- The design, for its reasons. Where it and this brief differ,
  this brief holds.
- `crates/acquisition-search/src/`: `places.rs` (`Places::tabs`,
  `Places::characters`, `marked`, `Asked`, `steady`), `answer.rs`
  (`Scope`, `ScopeOut` and its `realm_not_held`, `prepare`,
  `matching`, `unaged`, `indices`, `stake`, `Router`), `corpus.rs`
  ("The order", `as_they_lie`), `counts.rs` (`place_terms`).
- `roadmap/reviews/tree-answers-brief-c48bb202.md`: the cases this
  brief was rewritten to hold.
- CI on `main`, each gate's last run:
  `gh run list --branch main --workflow "Gate (Linux)" --limit 1`
  and the same for `"Gate (Windows)"`. A red run is your first
  concern.

## Decisions

Two concerns, each its own commit: the count, then the scope.

1. **One pass.** `answer.rs` gains a crate-private maker that gives
   an answer and the corpus indexes of its matches from one
   `matching`. The places document takes its query's total from
   that answer and tallies `matched`, `own` and `elsewhere` from
   those indexes by each item's location. `places.rs` evaluates the
   query nowhere else.
2. **A held document is its own type**, made by a public maker for
   a league's tabs and one for its characters, each reading its
   listing through `steady`, so the listing and the basis it keeps
   are one state. It is of one realm and of live items. Its method
   takes a corpus and an `Asking` and gives the document
   `Places::tabs` or `Places::characters` would give asked the
   same, reading no store: its signature has none. It refuses a
   corpus of another basis, realm or membership. `Places` gains no
   key, so no document changes a byte.
3. **`scope.places`.** A list of places, each its coordinate: kind,
   id, the league for a tab, and the realm under a scope of all
   realms. Absent when empty, so every request written today reads
   and writes as before. A place covers what `place_terms` of it
   selects within its realm: a tab named covers its pages. An item
   two named places cover is searched once.
4. **The read is a range.** The corpus, at its load, keeps each
   location's range of items and each tab's pages. Under
   `scope.places` no item outside those ranges is evaluated, by the
   answer, by `indices`, by a counts view or by an explanation; the
   scope block is C162's derivation over those places; a place the
   corpus does not hold is listed there as a realm not held is.
5. **Everything an answer hands on keeps the scope**: a route, a
   `next`, an offer, a continuation's token, and the command line's
   printed command.
6. **Its spelling is yours** (C170), recorded in the commit: the
   keys of a place, one repeatable flag at the command line, the
   MCP's words. What binds: a printed command runs as printed and
   returns the same scope, and a place is exact where the store
   holds one id under two leagues. Beside a saved search it is
   refused as the other scope words are; a saved search stores
   none.
7. **A window over several places is not built** (the design's
   D4). What the rows carry is enough: parted by the location each
   row carries, a page's, a character's or a pageless tab's rows
   are its own answer in order, and a tab of pages' are the rows of
   its answer that lie in the tab itself.

## Find first

Each finds candidates; class them in your report.

- `git grep -n 'Places::tabs\|Places::characters\|Asking {' -- crates`
  : the document's callers and tests.
- `git grep -n 'is_true\|unaged(' crates/acquisition-search/src/places.rs`
  : today's evaluations in the document.
- `git grep -n 'realm_not_held' -- crates` : the shape an absent
  place copies, and every renderer of it.
- `git grep -ln 'Scope {' -- crates` : every maker of a scope.
- `git grep -n 'realm\|membership' -- crates/acquisition-cli/src/search_cmd.rs crates/acquisition-mcp/src/params.rs crates/acquisition-verbs/src/saved.rs`
  : where a scope is read, described and refused.

## Done when

- Over the seeded world, for each query of a table and both
  documents: a place's `matched` is its own request's
  `total.matched`; a folder's is its places' sum; `own` is the
  count of matches whose location is the place itself; `listed` is
  as `places.rs` states it.
  `git diff --quiet <the commit before> -- crates/acquisition-cli/tests/goldens/web`.
- In `places.rs` the query is evaluated by decision 1's maker
  alone: the second "Find first" search finds no other evaluation
  of it (a place's own terms tried against a match is none).
- The held document's method equals the document asked whole, for
  tabs and for characters, under a filter and a query; and each
  refusal of decision 2.
- The scope's property, over sets of places, queries and sorts.
  Within each realm, the rows are those of the answer whose query
  puts the places' terms, joined by `or`, before the same query;
  under all realms, each realm's so, in the answer's one order. The
  scope block, each term's four counts, the total and the undecided
  are of those places alone, one fixture's worked by hand. In the
  fixture: one coordinate held in two realms, a tab id under two
  leagues, a league spelled two ways, a tab of pages named with one
  of its pages, a place not held, and matching items outside the
  scope.
- Under a scope of places with such items outside it: an
  explanation's counts, every route's request and count, a
  continuation's second page, and the printed command run again,
  each of the scope alone and each carrying it.
- Decision 7, as a test; decision 6's refusal beside a saved
  search, at each door.
- A measured line in the second commit's message, from
  `cargo run --release -p acquisition-search --example scoped-cost -- <a scratch directory>`,
  which the step adds: it writes there, through the store's
  ingest, about 400 tabs and 44,000 items; takes the tab of most
  items; asks its rows under `pseudo.total_life>=70`, with a limit
  of its items, scoped to the tab and by its terms; and prints the
  median of twenty `answer` calls each. Run with no build or gate
  running. The scoped is at most a fifth of the other.
- The references and `--describe` regenerated; C204's *Pinned*
  names the property's test and its `Unbuilt` line is gone;
  `crates/acquisition-mcp/tests/goldens/counted_tasks.txt`: its
  diff is in the commit, or the message says no line moved.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The window, its crate and its rules.
- Speed by evidence; a count key for an item's own location; the
  places document at the command line or as an MCP tool.
- A saved search that stores places.
- `acq web`'s pages: they keep calling `Places::tabs` and
  `Places::characters`, and no golden of theirs changes.

## Rules

`TEMPLATE.md`. Every `acq` you run is in a mock world (the
mock-session skill); never a bare `acq`, never the owner's store,
and no copy of it. Before building, tell the orchestrator if
decision 2, 4 or 7 has a fault you can see in the code. Commit and
push are yours on a green gate (C171); the close is the
orchestrator's.

## Report

`TEMPLATE.md`.
