# 143-search-rows — the search's questions as rows over world files

## Goal
A search test that asks a written world a question is a row of a table
over a world file, and one reader reads the search's worlds and the
process tests' seeded world (C239, a question is a row). The deriver or
the query tree can then be rewritten with the acceptance set standing as
data, and a failing row says its file, its line and every difference.

## Inputs
- #143, whose last comment is the owner's word of 2026-12-22: "I agree:
  A.", adopt for search, share one reader, no CLI case files.
- The design, `design-worlds-and-cases.md` under
  `audits/test-cost-2026-12/` on the branch `worlds-trial`:
  sections 1, 5, 6 and 7. The trial's code is on that branch, to be
  taken where it is right; it was cut from an older main.
- Rulings: C122 (one harness, wording is a golden), C153 (a finding
  joins what holds it), C154 (the retirement line), C34 (one mutation
  path a layer), C98 (what is held afresh), C102 (limits are outputs),
  C107 (legacy is the user's word).
- `tests/acceptance.rs` of the search crate: 16 tests.
- CI at the brief: Gate (Windows) 51276616987 success; Gate (Linux)
  51276616880 queued and Breakers 51266337326 in progress. None is red.

## Decisions
- **The step is the note's section 1 and no more**: the reader, the
  runner, `acceptance.rs`, the seeded world as a file. The rest of the
  issue's list (the next file, under the note's stop rule; the describe
  golden; the version literals) is one issue filed at the close, since
  the note makes the next file a test of whether to go on at all.
- **One directory of worlds**, `acquisition-client/tests/worlds/`, with
  one shapes file, so the reader needs no directory from its caller and
  a shape has one name.
- **Indentation means one thing**, an element. A line goes on with the
  next while its JSON is open, in place of the trial's four spaces,
  under which a tab indented by four was dropped without a word.
- **A line that says more than its verb reads is refused**, and so is a
  question that checks nothing, a row with no `why`, a second row of one
  name, and an answer that is a refusal no check names.
- **The path and the checks are the search runner's own file.** Only one
  runner is built, so the process tests compile none of it.
- **The note's cuts**: `@ use` alone names a world; `lacks` has one
  form; no `-1` step; two whole answers are compared in Rust.
- **Nothing writes a row from a run**, so there is no regeneration for
  `ACQ_UPDATE_FIXTURES=1` to do.

## Find first
- `git grep -n 'acceptance\.rs' -- decisions tools crates .github`: the
  pins and texts that name the converted file.
- `git grep -ln 'seeded.rs"' -- crates`: the crates that include the
  seeded world.
- `git grep -n 'CODE_EXT\|PIN_PATH\|PATH_EXT' tools/bothy.py`: what
  `show` and `check` read.

## Done when
- C239 stands in `decisions/search.md` and names the runner; C102 and
  C107 name the row that holds each.
- `acceptance.rs` holds in Rust only what a row cannot say, and each
  test that left it has a `retired X; held by Y` line.
- Shown in the commit's message: the two worlds hold the same rows, the
  old and the new tests ask the same queries, and an agent that wrote no
  row has mapped each old assertion to the check that holds it.
- Each planted fault the Rust tests caught is caught by the rows.
- The seeded world is a file whose every variation equals the old
  table's, compared once and the comparison taken down.
- `tools/bothy.py show` lists a row that cites a ruling.
- `TESTING-NOTES.md` says how a row is added.
- No file under `crates/*/src` changes.
- The gate is green on the step's tree, and the search crate's tests
  under `ACQ_CASES=full`.

## Not in scope
The metamorphic properties, the expected-answer tables and the trade
oracle; CLI or MCP case files; the CLI's `seat_faults.rs` and the other
seeds (#142); any product code; `AGENTS.md`; the gate's stages.

## Rules
`TEMPLATE.md`.

## Report
`TEMPLATE.md`.
