# The support code: first thoughts

2026-12-18. The owner, on being shown that a third of the test tree
is support code: "That appears to be a blind spot, and I have no
intuition about what it contains and what we might do to reduce or
eliminate it." This is the answer given while the readers were still
at work, from a script and the first reports, kept as it was written.
What the reading then changed is at the end. The finished account is
`../reports/support-code.md`.

## What the support code is

It is 58,500 lines: 43,700 of code, 9,400 of comments, 5,400 blank.

- **Only a fifth is shared machinery.** 29 dedicated files (harnesses,
  generators, the pacing simulation) hold 9,700 lines of code. The
  other four fifths sit inside the test files, beside the tests.
- **It is about 1,650 small helper functions**, half of them 10 lines
  or fewer.
- **Some of it is test content.** Tables of cases are written as
  functions. The seven largest total about 3,500 lines; one alone is
  1,718.
- **The same words are re-made file by file.** 84 helper names are
  defined in three or more files: `asked` 16 times, `item` 13, `row`
  12, `counts` 12, `stash` 11.
- **Most helpers serve few callers.** A third of helper lines are used
  once at most, and nearly half are used two to five times. The widely
  shared helpers add up to only 7,400 lines.
- **There is also data nobody has counted:** 158 non-Rust files,
  147,000 lines of goldens, captures and reference tables.

## What the early readers added

- **Setup is written out again and again, even where a builder
  exists.** One CLI reader counted about 40 tests that seed the store
  by hand and called it "the bulk of the lines". Another CLI reader
  found about 40 more. A search reader found about 150 tests that
  hand-build a store.
- **The same check is re-made per file:** a dozen local "run the
  printed command" helpers in the CLI, and a "follow every route"
  check in four to six search files.
- **Tests parse the product's output by hand:** about 15 private HTML
  parsers in one file.

## How I would attack it, kind by kind

1. **Case tables.** They are content, not support. Moving them to data
   files cuts few lines, but editing a case would stop recompiling the
   tests, and the first audit found that building tests is the loop's
   cost.
2. **World-building.** By helper name this is roughly a quarter. I
   would keep a handful of named worlds as data, plus one small kit at
   the store crate for variations. The risk is that shared worlds
   couple tests: change one and many break.
3. **Readers of answers.** These exist because tests read the
   product's output as raw JSON and HTML. If the product gave typed
   documents for its answers (issue #598 asks this), the helpers would
   go.
4. **"Runs as printed" and similar rules.** Each becomes one check the
   harness runs on every output of every test, instead of dozens of
   tests each with its own helper.
5. **Models, generators and the simulation.** Keep them. They are the
   second statements of the right answer that make cheap tests
   possible.
6. **Process and browser plumbing.** It is shared once already. The
   readers will say whether each frontend's layer on top repeats the
   others.

## The idea underneath

The support code is the test suite's own language for the product:
how to make a world, ask something, and read the answer. It has been
invented about 1,650 times, locally, because writing a helper costs an
agent nothing. The product has no such language itself.

That is why I think the support code and the test bodies are one
problem. The setup spelled out in each test sits in the 130,000
lines, not the 58,000, so a shared language would shrink both.

The larger version is to make that language part of the product: a
scenario file (a world, steps, what to expect) that the tool itself
can run. Tests become data, and the same format serves a user's bug
report, the README tour, and an agent's scratch checks.

## What the reading changed

- **"Only a fifth is shared machinery" undersold the machinery.** By
  role, models, checkers, the door, the clock and the harness are
  about 16,000 lines, and the readers judged half of all helper lines
  right where they are. The support code is not mostly waste.
- **The kinds held, with sizes.** World builders 26%, models 16%, case
  tables 14%, drivers 11%, readers 10%, checkers 10%, plumbing 10%.
- **"A handful of named worlds" was the wrong shape.** Five readers
  asked for worlds as data, but the hand-built worlds differ because
  the tests need different items. Many small worlds, each beside its
  tests, written in one format; not a few shared ones.
- **The scenario file was already in the tree, three times.** Search
  answers 1,322 rows of a CSV in one test, the daemon runs 58 wire
  scenarios from one table in one test, and the CLI has 82 command
  transcripts with the facts that must appear. None is named as a
  pattern and each crate found its own.
- **The frontend layers barely repeat each other** (about 50 lines).
  The repetition is inside each crate, file by file.
- **Two things I did not expect.** The product carries doors for the
  tests (about 75 test-only sites in the daemon; reference functions
  in search). And one always-on check in search's test door is 54% of
  that crate's test time, measured.
