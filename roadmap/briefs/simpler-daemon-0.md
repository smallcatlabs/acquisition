# simpler-daemon-0 — the ground: a sweep, counts and two measurements

## Goal

Before anything is designed, the claims of `simpler-daemon.md` are
lists and numbers taken by a session that did not make them, in
`audits/simpler-daemon-2026-12/README.md`: for each of its seven
give-ups, what speaks of the thing it removes and what it deletes;
which tests rest on two sends in flight; and what the daemon's memory
does through a large apply today. No production code changes. The
owner rules on the design brief that follows, and the proposer's one
figure so far was wrong: 27,000 lines for a counted 22,600.

## Inputs

- `roadmap/briefs/simpler-daemon.md`: the give-ups, by number.
- `roadmap/briefs/hindsight-4-design.md`: "The engine and its shell",
  and its count of the three crates with its definition of a
  production line (the paragraph that begins "By the lead's count").
- C185 (one build at a time, a measurement alone on the machine);
  the mock-session skill; `AGENTS.md`'s hard rule that every `acq`
  an agent runs is in a mock world.
- The proposer's predictions, written before any measurement. The
  record keeps each word for word beside what was found:
  - P1. With the cap at one, every failing test asserts two sends in
    flight or is the gate's own. No pacing row of
    `ratelimit/tests/spec.rs` fails, and no test of the CLI or MCP.
  - P2. The daemon's memory grows with every landed child of a large
    apply, by at least that child's body, and does not fall before
    the parent ends: an entry keeps its outcome, a stash outcome
    holds the body, and a tree leaves memory only when its root ends
    (`daemon/entry.rs`, `daemon/kinds.rs`, `evict_tree`).
  - P3. Give-ups 1 to 6 delete at least a third of the three crates'
    production lines and at least half of their test lines.
  - P4. The sweep finds rulings beyond the twelve the proposer named:
    C6, C27, C45, C134, C10, C84, C133, C8, C85, C21, C148, C127.
- The last push's CI: Gate (Linux) run 47579025158 and Gate (Windows)
  run 47579025150 on `main`, both in progress when this was written.
  A red one is this step's first concern.

## Decisions

- **Who runs it.** A session that did not write the programme. Its
  author takes no number here.
- **A production line is hindsight's.** Reproduce its three figures
  at the commit its paper names before counting anything else, and
  put the command in the record. Two counts of these crates already
  disagree, and a second definition would make a third.
- **A deletion is attributed by naming it.** A give-up's count is the
  sum over items it names (a file, a function, a type, a test) that
  lose their reason, each counted by a command the record gives. An
  item two give-ups share is counted under the lower number. An item
  that may stay is listed apart and added to no total. This rules out
  an estimate from file sizes.
- **The sweep reads the registry, not memory.** For each give-up:
  the rulings that speak of what it removes, with the sentence of
  each that would change; the pins and checks that hold them
  (`tools/arch-check.sh` and the invariants' pins among them); and
  the words a user meets (help, references, goldens, skills).
- **The cap is changed in a scratch worktree and never committed.**
  Set `MAX_ACTUAL_SENDS` to 1, build, then run the tests whole so one
  failure does not hide the rest: `cargo nextest run --workspace
  --all-targets --no-fail-fast`. Record each failing test by name,
  sorted as P1 sorts them, and for any that P1 did not predict, the
  reason read from the test. Fix none.
- **Memory is read from the running daemon in a mock world**, on the
  tree unchanged, built for release. One apply of stash children
  submitted by hand (`acq submit apply`), at three sizes up to at
  least 3,000 so the growth a child is a slope, with
  `ACQ_MOCK_WINDOW_DIVISOR` shortening the mock's windows. Sample the
  daemon's resident memory once a second to a file. Record idle, the
  peak, the reading when the parent ends and a minute after, and the
  bytes of the bodies landed. Nobody has seen this run: spike it at
  30 children first, and if the mock or the apply's admission bounds
  the size, say the bound and measure at it.
- **Questions are listed, not answered.** What a designer must decide
  goes in the record's last section, a sentence each.

## Find first

- `python3 -I tools/bothy.py list`, then `show C<n>` for each ruling
  P4 names: what names it and where code holds it.
- `git grep -n MAX_ACTUAL_SENDS -- crates`: what reads the cap.
- `git grep -n -e restore_jobs -e evict_tree -e ended_elsewhere --
  crates`: the stored queue's reach, for give-up 1.
- `git grep -n -i -e fault_marker -e FaultMarker -- crates`: give-up 2.
- `git grep -n -e begin_exit -e 'Request::Subscribe' -- crates`:
  give-ups 4 and 5.
- `git grep -n -e '--plan' -e '--apply' --
  crates/acquisition-cli/src/cli.rs`, then the code those flags
  reach: whether a bare apply or a selection leaves its plan on disk.
- `git grep -n ACQ_MOCK_WINDOW_DIVISOR -- crates README.md`: the
  knob's rule.
- `gh issue view 457` and `gh issue view 458`: the two issues the
  road gives this programme.

## Done when

- `audits/simpler-daemon-2026-12/README.md` holds, each number beside
  the command that produced it: the four predictions with what was
  found; hindsight's three figures reproduced; a table a give-up of
  what the sweep found and what it deletes in production and test
  lines; the failing tests under the cap at one; the memory readings
  at each size; whether an apply leaves its plan on disk, by the code
  that shows it; and the questions for the design.
- `git diff --stat <the step's parent> -- crates tools Cargo.toml
  Cargo.lock` prints nothing.
- `tools/gate.sh --docs` exits 0 on the step's tree.
- `roadmap/README.md`'s item says the investigation is done and the
  design brief is next, in the close commit, whose trailer is
  `Step: simpler-daemon-0`.

## Not in scope

- Fixing a test the cap breaks, or committing the cap's change: the
  baton is a later step with its own brief.
- Designing the lanes, the typed wants, the breaker or the guard for
  a building session's mock world (#458): the design brief's.
- Amending or drafting a ruling, or opening an issue for one.
- Weighing hindsight's options again: closed, in its paper.
- Any send to GGG, the owner's store or his keyring.

## Rules

`TEMPLATE.md`. What differs: the build with the cap changed and the
memory run each have the machine to themselves (C185), and no build,
gate or measurement runs while the owner sits at it.

## Report

`TEMPLATE.md`.
