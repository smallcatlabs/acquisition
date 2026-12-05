# hindsight-1g — An ask's items are evaluated on workers

The fifth trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. `hindsight-1e.md` put a load's decode on workers by the same
means.

## Goal

A query over a large scope is evaluated by several threads, each over
a run of consecutive items in scope, and what they found is joined
into exactly what one pass gives. No answer changes, at any number of
workers. One of the eight asks `tools/ask-times.py` times is still
over the stage's 100 ms at 44,000 items, a computed total
(`git show -s --format=%B b4ccaade`), and what it costs over the empty
query is its evaluation.

## Inputs

- C15 (the search links no runtime; `std::thread` is none). C47 (a
  panic is for a broken invariant alone). C204 (a scope may name
  places, and the items in scope are then those places' alone). C98
  (an answer carries its basis, the build among it). C119 (an
  ambiguous trade clause says what its other reading adds and drops).
- `crates/acquisition-search/src/answer.rs`, read whole: `matching`
  and `Matching`; `Prepared::at`, whose indexes may be `[2, 7]`;
  `matched_at` and `indices`, its callers; `stake` and `offers`, which
  read `truths` and `part_matched`. `eval.rs`, `asked`: an item's
  terms in the query's order, a later one reading the earlier.
- `crates/acquisition-search/src/kept.rs`: `decode_asked` and
  `workers_for`, the means and the rule the load's workers have.
- The oracles: `tests/common/generated.rs`; `tests/trade_translate.rs`,
  `c119_an_ambiguous_clause_says_what_its_other_reading_adds_and_drops`;
  the goldens.

## Decisions

1. **Calls of `matching` are cut into runs, and nothing else is.** The
   indexes in scope are cut into consecutive runs, none empty, a run a
   worker, each given today's loop: every term of an item in the
   query's order, the corpus's own index kept in `matches`. A scope of
   no item is today's loop over nothing, so what comes back has the
   query's shape. `stake`, Explain's forced asks, the sort and the
   rows keep their passes.
2. **The join gives what one pass gives**, field by field: `tallies`,
   `together` and `n_undecided` added; `picked` where any run picked;
   `carried` added value by value; `matches` and `truths` end to end
   in the runs' order; `reasons` in the runs' order, one kept where
   none before it has its `unread`; `part_matched` added over the runs
   up to and with the first that matched anything, since one pass
   counts an item's parts until it has pushed its first match.
3. **`std::thread::scope` and `Builder::spawn_scoped`**, as the decode:
   no dependency, no pool. A spawn the system refuses is no panic: its
   run is evaluated on the caller's thread. A worker's panic is the
   caller's at the join.
4. **How many workers** is one rule in one place, for a scope that
   holds an item: the lesser of the decode's rule for that many
   (`workers_for`) and the items over a least run, and never under
   one. The least run is a constant, 2,048 to begin with; move it by
   what you measure and say so. One worker spawns nothing.
5. **The count is an argument for the tests and the measurement
   alone**: `answer::answer_on(corpus, request, workers, now)`, the
   answer at that many workers, honoured down to an item a run and
   clamped to the items, aged at `now`. One worker is the one pass.
   Every other caller gets decision 4's rule.
6. **`EVALUATIONS`** stays one a call, counted on the caller's thread.

## Find first

- What workers would share:
  `git grep -n 'Rc<\|RefCell<\|Cell<\|OnceLock\|thread_local\|static mut' -- crates/acquisition-search/src ':!crates/acquisition-search/src/corpus.rs'`
- Every evaluation, and who reads one:
  `git grep -n 'matching(corpus\|matched_at(\|unaged(\|indices(\|truths\|part_matched\|EVALUATIONS' -- crates/acquisition-search/src`
- Who answers, and so gets the rule:
  `git grep -n 'answer::answer\|answer::{' -- crates ':!crates/acquisition-search/src' ':!crates/acquisition-daemon'`
- The generated oracle's entries:
  `git grep -n 'pub fn said\|pub fn query\|pub fn sort\b\|pub fn body' -- crates/acquisition-search/tests/common/generated.rs`

## Done when

- The first commit makes `matching` decisions 1 and 2 with every run
  on the caller's thread, adds `answer_on`, and adds the tests, which
  pass on it. Each compares a forced count with one worker at the same
  `now`, by the whole answer as JSON:
  - over generated queries, sorts and items, at 2, 3 and 8 workers
    and at more workers than items; over a scope of no item; and over
    two places named with a matching item in the place between them;
  - the C119 fixture, cut so that `truths` out of order changes what
    its other reading adds or drops;
  - by hand, values asserted: two kinds of undecided reason, one met
    in two runs, in one pass's order with the earlier item its
    example; and a term whose resolved values are one shared by two
    runs and one in a single run, each counted as one pass counts.
- Beside `matching`, a unit test: at three runs, the first match in
  the middle one and a part held in the last, `part_matched` is one
  pass's.
- The second commit puts the runs on threads; the same tests hold.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: `truths` alone joined last
  first; `matches` alone; a reason's example taken from the later
  run; the parts counted over every run; a shared value's count taken
  from the later run; the last run dropped; a run's first item
  evaluated twice.
- `git diff --name-only b4ccaade HEAD -- ':(glob)**/goldens/**'` prints
  nothing. `tools/gate.sh` exits 0 on the step's tree.
- The last commit's message carries, with each command as run and
  every variable defined: the world made by
  `python3 -I tools/ask-times.py 44000 --runs 2`, copied twice from
  `~/.cache/acq-investigation/worlds/w44000` to scratch; the release
  `acq` of this tree and of b4ccaade, each built into a target folder
  of its own under scratch and each given one copy, which its first
  ask fills (the kept rows are keyed by the build, and one build's
  replace the other's); then, by turns, five asks each of
  `--json search --realm pc --limit 10` alone and with
  `'pseudo.total_ele_res>=80'`, in a mock world (`ACQ_PROVIDER=mock
  ACQ_NO_SPAWN=1 ACQ_NO_KEYRING=1`, `ACQ_STORE_DIR` its copy,
  `ACQ_LOG_DIR` in scratch), under
  `/usr/bin/time -f 'wall %e s, user %U s, sys %S s, peak %M KB, faults %R'`,
  every line whole; and that the two programs' answers to each are
  one document once the build each names and the ages each prints are
  set aside, by a command the message gives. A guide: the stage's bar
  is another agent's at its close.

## Not in scope

What an item's evaluation costs (`eval.rs`), `stake`'s and Explain's
passes, the sort, the counts and the rows, a pool, `rayon`, the load,
the allocator, the tables checked lazily, how a frontend schedules an
ask, what an answer says, the basis and its checks,
`tools/ask-times.py`.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world; `tools/ask-times.py` makes its own.
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A public doc that links a private item fails the gate's `doc` stage.
- CI on this branch, a red run first:
  `gh run list --branch hindsight --workflow "Gate (Linux)" --limit 1`,
  and `"Gate (Windows)"`.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
