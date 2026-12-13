# layout-3 — The evaluator reads an item through handles

## Goal
Nothing that decides an answer names how the corpus holds an item, so
the next step can change what is held and touch no term, total, count
or order. Today the evaluation's functions borrow a `Held`, an `Item`,
a `Line` or a `Property` and read its fields; after this step they
take a handle, over the layout as it is. No answer
changes but in the build its basis names (C98), and no measured figure
moves.

## Inputs
- `roadmap/briefs/corpus-layout-design.md`, decision 6 and decision
  10's row for step 3; decisions 2, 3 and 8, which say what a handle
  must be able to stand over next.
- `audits/corpus-memory-2026-12/prior/read-surface.md`: every field
  the evaluation reads and how (by pattern, by equality, by number).
  It was taken at an older commit: read it for the shape and check a
  line number before trusting it.
- `audits/corpus-layout-2026-12/STEPS.md`, row 2: what this step must
  not move, and how each cell is cut.
- `audits/corpus-layout-2026-12/spikes/spike-pages.rs`, `LineView`
  and the functions that take it: reads over the layout to come, where
  a line is two numbers and no struct. What a handle must be able to
  stand over, not code to take.
- `roadmap/reviews/layout-3-brief-9e5cc5ea9.md`: this brief's review,
  whose findings this text answers.
- C98, C122 and C153, C47, C185.
- `crates/acquisition-search/src/corpus.rs`, `Held`, `Corpus::held`;
  `eval.rs`, `pseudo.rs`, `properties.rs`, `group.rs`, `counts.rs`,
  `sockets.rs`, `answer.rs` (`ordered`, the rows); `show.rs` and
  `panel.rs`, which print; `crates/acquisition-window/src/window.rs`,
  `picked`.
- The last push's CI: `gh run list --branch main --workflow "Gate
  (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **Four handles in one module: `BodyRef`, `ItemRef`, `LineRef`,
   `PropRef`.** Each is `Copy`, its fields private to that module, and
   it gives text as `&str`, numbers, flags, ids, and handles or
   iterators of them. It never gives a reference to a struct or to a
   vector of structs, since the next layout has none to lend. A
   `BodyRef` is an item as its body says it, and is all a load has:
   `BodyRef::of(&Item)`, the crate's own. An `ItemRef` is an item in a
   corpus, made by the corpus alone (`Corpus::held`, and by position):
   it gives its `body()` and what the corpus adds, its place, class,
   category, price and what the site shows. So the design's line
   between a body and a placement is in the types before it is in the
   bytes. Today each is a reference in a private field.
2. **One door gives a whole document, and it is the printing's.** A
   row, `show`, the panel and the window ask the handle for the item
   as a document; today that lends the `Item` held, and the type says
   it may be made (a `Cow`). Nothing that matches, totals, counts or
   orders calls it.
3. **The compiler holds it, not a rule.** `Held`'s fields stop being
   public, inside the crate too, and are reached by the handle's
   module alone. `Corpus::held` gives an `ItemRef`, and the window's
   `picked` takes one: the one change to the crate's public face, and
   the design's ruling covers it. A public function that takes a
   document (`sockets::groups`, `sockets::layout`) keeps its signature
   over the one implementation. A function that makes or stores a
   struct at load (derive, the price join, the kept form) is not the
   evaluation's and keeps its `&Item`.
4. **The examples read as a caller does.** `corpus-bytes` and
   `kept-decode` take an item through the handle and its document.
   `corpus-bytes`'s walk of a held item's fields goes: no row is cut
   from it, and step 4 replaces what it walked. Every reading the
   yardstick takes stays as it is.
5. **A function that serves a load and an ask alike is written once,
   over a `BodyRef`.** No function is copied into two.
6. **No cost.** A handle over today's layout is a reference, and an
   accessor is a field read the compiler inlines. An accessor that
   would allocate, or a `dyn` in a per-item path, is a fault.

## Find first
- `git grep -nE "&('[a-z_]+ )?(mut )?([a-z_]+::)*(Held|Item|Line|Property)([^[:alnum:]_]|$)" -- crates/acquisition-search/src`:
  the borrows of a struct, by file, with a lifetime or a path or
  neither. `parse.rs`'s `Item` is the parser's own and no part of
  this.
- `git grep -nE "Corpus::held|\.held\(|(^|[^[:alnum:]_])Held([^[:alnum:]_]|$)" -- crates/acquisition-window crates/acquisition-verbs crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop crates/acquisition-search/examples crates/acquisition-search/tests`:
  readers outside the crate's sources.
- `git grep -nE '\.items\[' -- crates/acquisition-search/src`: where
  an item is taken by position.
- `STEPS.md`, "Row 2": the commands that cut a row, which this step
  runs with `--step 3`, an `--out` of its own and `--worlds` naming
  the worlds there are.

## Done when
- No file of the search crate but the handle's module and the load's
  (`corpus.rs`'s making of a corpus, `derive.rs`, `price.rs`,
  `kept.rs`) reads a field of `Held`, which the compiler refuses.
- The first find-first command prints no line in `eval.rs`,
  `group.rs`, `counts.rs` or `answer.rs`; elsewhere each line it
  prints is a load's, a printing's or a kept public signature's, and
  the report lists them by kind.
- The document door's callers are the printing's alone: the report
  lists them, and none is reached from a match, a total, a count or
  an order.
- No golden and no test's expectation changes, but a test that named
  a field the step made private, which reads the handle instead.
- `STEPS.md` holds row 3 for its three worlds, and against row 2: each
  ask's median is no more than 5% over row 2's or lies inside row 2's
  range; Held by the zones is within 1%; each load and one-shot time
  is no more than 10% over; and at every reload the zones hold within
  1% of what row 2's held. The reloads' and the landing's dirty bytes
  at their most are read and recorded with no bar: one build's two
  takes differ by 5% there, and a rebuild that changes no code by as
  much (`STEPS.md`, "Row 3").
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- Any change to what is held, to the kept form, or a table of values:
  step 4.
- A faster ask. One found on the way is reported, not built.
- Any change to an answer but its basis's build, or to the crate's
  public face but these: `Held` leaves it, `Corpus::held` and
  `Corpus::items` give `ItemRef`s, `Kept::of` takes what the corpus
  holds, and the handles join it. The workspace is the crate's only
  consumer (`publish = false`).

## Rules
`TEMPLATE.md`. Besides: commits of one concern, a module or a kind of
reader at a time, each after the crate's tests; the million's readings
are taken once, at the step's last code commit, into a directory of
their own with `--worlds` naming the worlds there are.

## Report
`TEMPLATE.md`.
