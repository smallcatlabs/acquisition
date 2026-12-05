# simpler-daemon-0 — the ground: a sweep, counts and two measurements

## Goal

Before anything is designed, the claims of `simpler-daemon.md` are
lists and numbers taken by a session that did not make them, in
`audits/simpler-daemon-2026-12/README.md`: for each of its seven
give-ups, what speaks of the thing it removes and what it deletes;
which tests rest on two sends in flight; and what the daemon's memory
does through a large apply today. No production code changes. The
owner rules on the design brief that follows from these numbers.

## Inputs

- `roadmap/briefs/simpler-daemon.md`: the give-ups, by number.
- `roadmap/briefs/hindsight-4-design.md`: "The engine and its shell",
  and its count of the three crates with its definition of a
  production line: `git grep -n -A4 'lead.s count at' --
  roadmap/briefs/hindsight-4-design.md`. No command was recorded
  beside that count.
- C185 (one build at a time, a measurement alone on the machine);
  the mock-session skill; `AGENTS.md`'s hard rules.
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
- The last push's CI: Gate (Linux) run 47582333566 and Gate (Windows)
  run 47582333601 on `main`, both in progress at this cut. A red one
  is filed as an issue of its own and the step goes on: it changes no
  code a gate runs.

## Decisions

- **Who runs it.** A session that did not write the programme.
- **A production line is hindsight's, counted by one script.** The
  script is written to the paper's definition and kept in the
  record's directory. It runs first at the commit the paper names,
  and the record gives each difference from the paper's three
  figures. The same script on the step's base commit gives P3's two
  denominators.
- **A deletion is attributed by naming it.** A give-up's count is the
  lines of the items it names (a file, a function, a type, a test)
  that lose their reason, as line ranges no two of which overlap,
  each from a command the record gives. An item two give-ups share is
  counted under the lower number. An item that may stay is listed
  apart and added to no total. P3 is judged on the ranges inside the
  three crates for give-ups 1 to 6, and the other crates' are listed
  apart. Nothing is estimated from a file's size, and nothing to be
  written is netted off.
- **The sweep reads the registry, not memory.** For each give-up:
  the rulings that speak of what it removes, with the sentence of
  each that would change; the pins and checks that hold them
  (`tools/arch-check.sh` and the invariants' pins among them, and a
  retired ruling's holders); and the words a user meets (help,
  references, goldens, skills). For P4 a ruling the programme paper
  names is no discovery, and is listed apart.
- **The cap is changed in a scratch worktree and never committed.**
  The worktree is cut at the step's base. Run the tests whole there
  unchanged first, as the baseline: `cargo nextest run --workspace
  --all-targets --no-fail-fast`. Then set `MAX_ACTUAL_SENDS` to 1 and
  run the same command. Record each test that fails only under the
  cap by name, sorted as P1 sorts them, with the assertion or the
  wait that needed a second permit. One whose cause is not found is
  listed as such. Fix none.
- **Memory is read from the running daemon in a mock world**, on the
  tree unchanged, from `target/release/acq` and its sibling `acqd`.
  One apply submitted by hand (`acq submit apply`) whose children are
  the same shallow stash of a tab the mock's fixture holds, at three
  sizes up to at least 3,000, each in a fresh world, with
  `ACQ_MOCK_WINDOW_DIVISOR` shortening the mock's windows. A size
  counts only if every child succeeded. Sample the daemon's resident
  memory once a second, each sample beside the children landed by
  then and their bodies' bytes. Record idle, the reading once the
  children are submitted and none has landed, the peak, the reading
  when the parent ends and a minute after. P2 is answered twice:
  by what the code keeps and when it lets go, and by the samples.
  Nobody has seen this run: spike it at 30 children first, and if
  the mock or the apply's admission bounds the size, say the bound
  and measure at it.
- **A plan on disk is asked of every path that submits an apply**:
  the CLI's flags, the MCP's tool, the web's form and `acq submit`.
  For each: whether a plan that could be applied again is on disk
  before the submit, and who wrote it.
- **Questions are listed, not answered.** What a designer must decide
  goes in the record's last section, a sentence each.

## Find first

- `python3 -I tools/bothy.py list`, then `show C<n>` for each ruling
  P4 names: what names it and where code holds it.
- `git grep -n MAX_ACTUAL_SENDS -- crates`: what reads the cap.
- `git grep -n -e restore_jobs -e evict_tree -e ended_elsewhere --
  crates`: the stored queue's reach, for give-up 1.
- `git grep -n -i -e fault_marker -e FaultMarker -e 'fault\.json' --
  crates`: give-up 2.
- `git grep -n -e begin_exit -e Subscribe -- crates`: give-ups 4
  and 5.
- Those find where a thing is made. Then each give-up's words, 3's
  and 7's being those of C10, C84, C88 and C13, through `crates tools
  decisions .claude .githooks .github *.md`. The record gives each
  search.
- `git grep -n -e '"apply"' -e 'fn apply' --
  crates/acquisition-verbs/src crates/acquisition-cli/src
  crates/acquisition-mcp/src`: the paths that submit an apply.
- `git grep -n ACQ_MOCK_WINDOW_DIVISOR -- crates README.md`: the
  knob's rule.
- `gh issue view 457` and `gh issue view 458`: the programme's two
  issues.

## Done when

- `audits/simpler-daemon-2026-12/README.md` holds, each number beside
  the command that produced it: the four predictions with what was
  found; hindsight's three figures beside the script's; a table a
  give-up of what the sweep found and what it deletes in production
  and test lines; the baseline and the tests failing under the cap;
  the memory readings at each size; each apply path and its plan on
  disk, by the code that shows it; and the questions for the design.
- `git diff --name-only <base> <close>`, the base being the commit
  the worktree was cut at and the record names, prints only paths
  under `audits/simpler-daemon-2026-12/` and `roadmap/`.
- `tools/gate.sh --docs` exits 0 on the step's tree.
- `roadmap/README.md`'s item says the investigation is done and the
  design brief is next, in the close commit, whose trailer is
  `Step: simpler-daemon-0`.

## Not in scope

- Fixing a test the cap breaks, or committing the cap's change: the
  baton is a later step with its own brief.
- A change to a fixture, a hook, a workflow or the test runner's
  settings, or a fix for a red CI run.
- Designing the lanes, the typed wants, the breaker or the guard for
  a building session's mock world (#458): the design brief's.
- Amending or drafting a ruling, or opening an issue for one.
- Weighing hindsight's options again: closed.
- Any send to GGG, the owner's store or his keyring.

## Rules

`TEMPLATE.md`. What differs: each test run and the memory run has
the machine to itself, CI's runners on it included (C185).

## Report

`TEMPLATE.md`.
