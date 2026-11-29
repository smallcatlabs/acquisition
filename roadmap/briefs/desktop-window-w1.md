# desktop-window-w1 — The window's rules, built into their skeleton

W1 of `roadmap/briefs/desktop-window-design.md`. The design is the
crate `crates/acquisition-window` as it stands at this brief's commit:
its types, its signatures, its doc comments and its tests. This brief
says what is left to build inside it.

## Goal

`Window::ask` answers every ask over the seeded world, and no test of
`acquisition-window` is ignored. A page (W2) can then be written that
holds no rule: it sends an address, acts and the rows it wants, and
draws the document it is handed.

## Inputs

- C208 (the rules are a crate that links the search and the store
  alone), C206 (a kept thing is found by an equal key), C98 (one basis
  per answer), C204 (a scope of places), C16 and C46 (the page holds no
  rule), C47 (no panic on external input), C122 (a behaviour pinned
  once, at the lowest crate), C110 (nothing derives from the C++
  code; its user guide is read as claims).
- `crates/acquisition-window/src/lib.rs` first: the reading order and
  what each type makes unwritable. Then each module's doc.
- The search as built: `places.rs` (`HeldPlaces::read`, `asked`,
  `Place::is_listed`, `matched`, `own`), `answer.rs` (`Request`,
  `Scope::places`, `Rows`, `indices`), `corpus.rs` (`Holder`,
  `Corpus::shown`), `show.rs` (`ShownItem`, `Displays`).
- CI on `main` at `7a0266f3`, by `gh run list --branch main
  --workflow "Gate (Linux)" --limit 1` and the same for `Gate
  (Windows)`: runs 46217080834 and 46217080920, both success. The
  builder reads both again for the push that carries this brief.

## Decisions

1. **Fill, do not reshape.** Every `todo!` names this brief: `fold`,
   `Listing::read`, `Counted::of`, `outline::rows`, `outline::nth_of`,
   `Window::ask`. Each doc comment says what its body does and by
   which calls. Private helpers, private fields of `Window` and new
   private modules are yours. A public type, a public signature, a
   table's row shape, a document's key or a test's assertion is the
   design: before changing one, send the designing session the change
   and the reason and wait for its answer. A test's expectation that
   the search disproves (a count, an order, a canonical spelling) is
   corrected to what the search answers, and the report names each.
   Where a doc comment and a test disagree, the test governs and the
   comment is corrected; where two tests do, ask.
2. **One seam is added to the search**: `Corpus::held(&self, id) ->
   Option<&Held>`, the held item by id through the index `shown`
   already uses, so a pick's place is read without a scan and
   `shown` is built on it. Its test joins
   `rows::a_held_corpus_shows_an_item_by_id_as_show_does_with_no_store`
   (C122, C153: a case of that test, not a file).
3. **The clock of a kept thing is its basis's**: `HeldPlaces::read`
   and `asked` take a time; a maker has none to give (the time of an
   ask is no `Source`), and passes `corpus.basis.snapshot.at`. What it
   keeps carries no age. The document says no age in W1.
4. **No list, no toggle and no move.** With no league, or a form that
   makes no query, a toggle and a move change nothing: a refused
   document has no list to change. A toggle of a place the list does
   not hold changes nothing either. **A move** lands on the item row at the target row, else the
   nearest after it in the move's direction, else the nearest before
   it back toward the start; the target is clamped to the list. With
   nothing picked, or a pick whose row is not in the list, it starts
   from above the first row. `tests/update.rs` holds each case.
5. **Rows at the pick** begin `count / 2` rows above the pick's row,
   never before row 0, and `reveal` is that row.
6. **The list's key** is a text equal exactly where the basis, the
   league, the query's text, the order, the layout and the open places
   are: a digest by `std::hash` of those is enough, since it is
   compared within one launch. No crate is added for it.
7. **The leagues** are `Store::leagues_held` for each of the search's
   `REALMS`, a league with a name alone. They are read on every ask and
   stand at no basis: a window in no league has no corpus to read them
   from.
8. **The pick and its card** are drawn where the picked item lies in
   the league shown (`Corpus::held`'s place), in a place open or not;
   the address holds the pick wherever it lies. The card is sections,
   none empty: `property`, `item_level`, `requirement`, then the lines
   by their source in the item's order (`Displays`,
   `ShownItem::lines`); `lies` is the place's name with its tab's and
   its cell where it has them. W5 holds it to goldens; W1's test holds
   one item's sections whole.
9. **A cell.** Name: the item's name and type line, each where it has
   one, joined by a space. A number: whole as its digits, else to one
   decimal. A mark: a check mark where the flag stands, else blank.

## Find first

- `git grep -n 'todo!(' -- crates/acquisition-window`: what is to be
  filled.
- `git grep -n '#\[ignore' -- crates/acquisition-window`: the tests
  that state the done-when.
- `git grep -n 'fn shown\|ids: HashMap' -- crates/acquisition-search/src/corpus.rs`:
  where decision 2 lands.
- `git grep -n 'c204_\|fn scoped_world' -- crates/acquisition-search/tests`:
  how a scoped answer is asked and parted by location.

## Done when

- `git grep -n 'todo!(\|#\[ignore\|allow(unused' -- crates/acquisition-window`
  prints nothing.
- `cargo nextest run -p acquisition-window` passes, and no assertion
  of a test in `crates/acquisition-window/tests` or of a `#[cfg(test)]`
  module of its sources is weakened: `git diff <this brief's commit>`
  over those files shows only what decision 1 allows, each named in the
  close.
- `Corpus::held` stands and its case passes.
- `tools/arch-check.sh` and `tools/arch-check-breakers.sh` exit 0
  unchanged by this step.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A listener, a route, a page, a binary, `acquisition-desktop`: W2.
- Rows added to `LINES` or `COLUMNS` beyond those that stand: W3.
- Mod rows, search tabs added or closed: W4. Card goldens, art: W5.
- Anything kept beyond the three slots, or a faster path for *By
  Item*: by evidence, after a sitting.
- A scope that names a tab without its pages: named in the outline's
  doc as what the search lacks; not built here.

## Rules

`TEMPLATE.md`. What differs: the crate's sources open no door and read
no clock (`tools/arch-check.sh` refuses both); a test opens the store
through `tests/world.rs` and passes `NOW`.

## Report

`TEMPLATE.md`.
