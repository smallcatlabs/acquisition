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
  terms: unchanged), C98 (no answer is held between asks), C100
  (one answer shape), C162 (coverage is one derivation over a set
  of places), C46 (semantics in Rust), C53 and C149 (the JSON is
  the contract, one object), C122 and C153 (where a test lives),
  C185 (a measurement runs alone).
- The design, whole: its D2 to D6 are this step's decisions and are
  not restated here.
- `crates/acquisition-search/src/`: `places.rs` (`Places::tabs`,
  `Places::characters`, `marked`, `Asked::matched`, `elsewhere`,
  `steady`), `answer.rs` (`Scope`, `ScopeOut` and its
  `realm_not_held`, `prepare`, `matching`, `unaged`, `indices`),
  `corpus.rs` ("The order", `as_they_lie`, `Corpus::order`),
  `counts.rs` (`place_terms`).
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
   those indexes by each item's location. No second evaluation of
   the query stands in `places.rs`.
2. **A held document is its own type.** A places document asked no
   query, with the basis it was read at, is a value a caller holds.
   A method of it takes the corpus and an `Asking` and gives the
   document `Places::tabs` or `Places::characters` would give asked
   the same, reading no store: its signature has none. It refuses
   a corpus whose basis is not its own. `Places` itself gains no
   key, so no document changes a byte.
3. **`scope.places`.** A list of places, each its coordinate: kind,
   id, and the league for a tab; the realm too under a scope of all
   realms. Absent when empty, so every request written today reads
   and writes as before. A place covers what `place_terms` of it
   selects: a tab named covers its pages.
4. **The read is a range.** The corpus, at its load, keeps each
   location's range of items and each tab's pages. An answer under
   `scope.places` evaluates those ranges and no other item; its
   scope block is C162's derivation over those places; a place the
   corpus does not hold is listed there as a realm not held is.
   `indices` and a counts view follow, since they share `matching`.
5. **A route keeps the scope.** Every route, `next` and offer of an
   answer under `scope.places` carries those places.
6. **Its spelling is yours** (C170), recorded in the commit: the
   keys of a place in the request, one repeatable flag at the
   command line, the MCP's words for it. What binds: a printed
   route runs as printed and returns the same scope, and a place is
   exact where the store holds one id under two leagues.
7. **A window over several places is not built** (the design's D4):
   a test shows the rows of a scope of several places, parted by
   the place each carries, are each place's own answer in order.

## Find first

Each finds candidates; class them in your report.

- `git grep -n 'Places::tabs\|Places::characters\|Asking {' -- crates`
  : the document's callers and tests.
- `git grep -n 'is_true(&self.query\|unaged(' crates/acquisition-search/src/places.rs`
  : the passes decision 1 makes one.
- `git grep -n 'realm_not_held' -- crates` : the shape an absent
  place copies, and every renderer of it.
- `git grep -ln 'Scope {' -- crates` : every maker of a scope, each
  of which must compile with the new key.
- `git grep -n 'scope' -- crates/acquisition-mcp/src/params.rs crates/acquisition-cli/src/cli.rs`
  : where a scope is described to a reader.

## Done when

- Over the seeded world, for each query of a table and both
  documents: a place's `matched` is its own request's
  `total.matched`; a folder's is its places' sum; `own` is the
  count of matches whose location is the place itself; `listed` is
  as `places.rs` states it. `git diff --quiet <the commit before> -- crates/acquisition-cli/tests/goldens/web`.
- The first "Find first" grep of `places.rs` finds one pass.
- The held document's method equals the document asked whole, for
  tabs and for characters, under a filter and a query; and refuses
  another basis.
- The scope's property, as a test over sets of places, queries and
  sorts, under one realm and under all: the rows, in order, are
  those of the answer whose query puts the places' terms, joined by
  `or`, before the same query; the scope block, each term's four
  counts, the total and the undecided are of those places alone,
  one fixture's worked by hand. A tab id held under two leagues, a
  league spelled two ways, a tab of pages and a place not held are
  in the fixture.
- A measured line in the second commit's message, from a release
  example the step adds to the search crate: over a store it
  generates through the store's ingest, about 400 tabs and 44,000
  items, the tab of most items, its rows under
  `pseudo.total_life>=70` with a limit of its items, scoped to the
  tab and asked by its terms; the median of twenty `answer` calls
  each, with no build or gate running. The scoped is at most a
  fifth of the other.
- Decision 7's test.
- The references and `--describe` regenerated; C204's *Pinned*
  names the property's test and its `Unbuilt` line is gone; the
  diff of `crates/acquisition-mcp/tests/goldens/counted_tasks.txt`
  is in the commit, or the message says no line moved.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The window, its crate and its rules: fold, open, flatten, the
  card, the intent's read-only door.
- Speed by evidence: an answer that can be stopped, row building,
  the currency check. A count key for an item's own location (the
  design's D1). The places document at the command line or as an
  MCP tool.
- `acq web`'s pages (parked): they keep calling `Places::tabs` and
  `Places::characters`, and no golden of theirs changes.

## Rules

`TEMPLATE.md`. Every `acq` you run is in a mock world (the
mock-session skill); never a bare `acq`, never the owner's store,
and no copy of it. Before building, tell the orchestrator if
decision 2 or 4 has a fault you can see in the code. Commit and
push are yours on a green gate (C171); the close is the
orchestrator's.

## Report

`TEMPLATE.md`.
