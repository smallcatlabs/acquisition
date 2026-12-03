# hindsight-1g — An ask's items are evaluated on workers

The fifth trim of step 7 of `roadmap/briefs/hindsight-1.md`; read it
first, and `roadmap/briefs/hindsight.md` for who decides on this
branch. `hindsight-1e.md` put the decode of a load on workers by the
same means.

## Goal

A query over a large scope is evaluated by several threads, each over
a run of consecutive items, and what they found is joined into exactly
what one pass over the items in order gives. No answer changes, at any
number of workers. One ask of the eight `tools/ask-times.py` times is
still over the stage's 100 ms at 44,000 items, a computed total, and
its evaluation is most of what it costs over the empty query.

## Inputs

- The asks' medians this trim was chosen by:
  `git show -s --format=%B 5e5e9fcc`.
- C15 (the search links no runtime; `std::thread` is no runtime). C47
  (a panic is for a broken invariant alone, and one in evaluation is
  the ask's, as today). C204 (a scope may name places, and the items
  in scope are then those places' alone, in the corpus's order). C98
  (a consumer holds the corpus, and no answer is held between asks).
- `crates/acquisition-search/src/answer.rs`: `matching`, the one loop
  that evaluates every term over every item in scope, and `Matching`,
  what it gathers; its two callers, `matched_at` and `indices`.
- `crates/acquisition-search/src/kept.rs`: `decode_asked` and
  `workers_for`, the means and the rule the load's workers have.
- The oracles: `crates/acquisition-search/tests/common/generated.rs`
  (generated queries and items, `said`), and the goldens.

## Decisions

1. **`matching` is a pass over a run of items, and a join.** The scope
   is cut into consecutive runs, one a worker, each given today's loop
   and its own `Matching`; the caller's thread takes one of them.
2. **The join gives what one pass gives**, field by field: the counts
   (`tallies`, `together`, `n_undecided`) added; `picked` where any
   run picked; `carried` added value by value; `matches` and `truths`
   end to end in the runs' order; `reasons` in the runs' order, one
   kept where none before it has its `unread`, so a reason's example
   is the first item in the corpus's order that met it; `part_matched`
   added over the runs up to and with the first that matched anything,
   since one pass counts the parts until its first match and no
   further.
3. **`std::thread::scope` and `Builder::spawn_scoped`**, as the decode:
   no dependency, no pool, no thread that outlives the call. A spawn
   the system refuses is no panic: its run is evaluated on the
   caller's thread. A worker's panic is the caller's at the join.
4. **How many workers** is one rule in one place: the lesser of the
   decode's rule for that many runs (`workers_for`, so the machine's
   count and the most are said once) and the items in scope over a
   least run. The least run is a constant, 2,048 to begin with; move
   it by what you measure and say so. One worker spawns nothing and is
   today's loop.
5. **The count is an argument for the tests and the measurement
   alone**: `answer::answer_on(corpus, request, workers)`, as `answer`
   with a number of workers, honoured down to one item a run and to
   more workers than items. Every other caller gets decision 4's rule.
6. **A test's count of evaluations** (`EVALUATIONS`) stays one a call
   of `matching`, counted on the caller's thread.

## Find first

- What a worker would share across threads:
  `git grep -n 'Rc<\|RefCell<\|Cell<\|thread_local\|static mut' -- crates/acquisition-search/src`
- Every evaluation and what reads its result:
  `git grep -n 'matching(\|Matching {\|EVALUATIONS\|fn unaged\|fn matched_at\|fn indices' -- crates/acquisition-search/src`
- What the loop does in an order:
  `git grep -n 'matches.is_empty()\|part_matched\|reasons.iter()\|carried.entry\|picked\[' -- crates/acquisition-search/src/answer.rs`
- Who answers, and so who gets the rule:
  `git grep -n 'answer::answer(\|\.answer(&\|answer::indices(\|places::' -- crates ':!crates/acquisition-search/src'`
- The generated oracle's entry:
  `git grep -n 'pub fn said\|pub fn said_of\|pub fn query\|pub fn body' -- crates/acquisition-search/tests/common/generated.rs`

## Done when

- The first commit makes `matching` decisions 1 and 2 with every run
  evaluated on the caller's thread, adds `answer_on`, and adds the
  tests, which pass on it: over generated queries, sorts and items,
  the answer as JSON at 2, 3 and 8 workers and at more workers than
  items equals `answer`'s; and by hand, with their values asserted, an
  undecided reason met in two runs whose example is the earlier
  item's, a query matching nothing in the first run and something in
  the second whose parts' counts are one pass's, and a term whose
  resolved values lie in two runs, each value's count one pass's.
- The second commit puts the runs on threads, and the same tests hold.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: the runs joined last first;
  a reason's example taken from the later run; the parts counted over
  every run; `carried` taken from one run alone; the last run dropped;
  a run's first item evaluated twice.
- `git diff --name-only 5e5e9fcc HEAD -- ':(glob)**/goldens/**'` prints
  nothing.
- `tools/gate.sh` exits 0 on the step's tree, `winclippy` included.
- The last commit's message carries, with each command as run and
  every variable it uses defined: the world made by
  `python3 -I tools/ask-times.py 44000 --runs 2`, copied from
  `~/.cache/acq-investigation/worlds/w44000` to scratch; the release
  `acq` of this tree and of 5e5e9fcc, each built into a target folder
  of its own under scratch, each asked once to fill its kept rows and
  then, by turns, five times each of
  `--json search --realm pc --limit 10` alone and with
  `'pseudo.total_ele_res>=80'`, in a mock world (`ACQ_PROVIDER=mock
  ACQ_NO_SPAWN=1 ACQ_NO_KEYRING=1`, `ACQ_STORE_DIR` the copy,
  `ACQ_LOG_DIR` in scratch), under
  `/usr/bin/time -f 'wall %e s, user %U s, sys %S s, peak %M KB, faults %R'`,
  every line whole; and that the two programs' answers to each are the
  same but for the times an answer prints, by a command the message
  gives. A guide: the lead measures after you, and the stage's bar is
  another agent's at its close.

## Not in scope

What an item's evaluation costs (`eval.rs`), the sort, the counts and
the rows made after the matching, a pool, `rayon`, the load, the
allocator, the tables checked lazily, how a frontend schedules an ask,
what an answer says, `tools/ask-times.py`.

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world; `tools/ask-times.py` makes its own.
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A public doc that links a private item fails the gate's `doc` stage:
  name a private item in plain backticks.
- CI on this branch, a red run first:
  `gh run list --branch hindsight --workflow "Gate (Linux)" --limit 1`,
  and `"Gate (Windows)"`.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it, and record how it was settled.

## Report

`TEMPLATE.md`.
