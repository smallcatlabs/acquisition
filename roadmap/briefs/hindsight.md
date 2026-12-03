# Hindsight — the programme of branch `hindsight`

Read this before any work on this branch. The evidence it rests on is
`audits/hindsight-2026-12/README.md`.

## Goal

The same Acquisition with three things changed: an ask no longer
derives the corpus, a refresh spends its requests where a change is
most likely, and no separate daemon stands between a frontend and GGG.
Every answer a user or an agent gets today stays the same unless a
stage says otherwise in its close.

## Who decides

The owner gave this branch to its lead session on 2026-12-02: "On this
branch, you have full authority and ownership of all decisions, which
you may delegate or retain as you see fit", and then: "You may choose
to follow the projects rules and processes. You may also choose to
modify or ignore them." So on this branch the lead rules everything
`decisions/process.md` reserves for the owner, and this file stands
over that one where they differ.

Three things stay his, by the lead's own judgment and not by rule,
because a mistake in them cannot be taken back:

- Anything sent to the real GGG API. No agent starts a real-mode
  daemon or a real-mode send; every `acq` an agent runs is in a mock
  world (the mock-session skill).
- His real store and his keyring. No agent reads or writes either.
- What reaches `main`. This branch is offered to it; he merges.

## What holds at every commit

- The five invariants of `AGENTS.md`, as properties. Stage 5 changes
  how the first is held (a lock every sender takes, in place of one
  process); it never weakens what it promises GGG.
- The user-agent and the TLS stack the registration has always
  presented.
- `tools/gate.sh` exits 0 before a push. A check that stands in the
  way of a stage is changed on purpose, in a commit that says why,
  never skipped.

## The stages

Each is useful alone, and the branch is offered to `main` whole, at
the programme's end (the owner, 2026-12-03). Its
oracle is named before it is built: the thing that says whether the
new way answers as the old way did.

0. **Ground.** The synthetic worlds and the ask timings of
   `audits/hindsight-2026-12/poc` become one command in the tree that
   any session can run alone, `tools/ask-times.py`, and its first
   numbers are the baseline. What it prints at each stage's close is
   kept in `audits/hindsight-2026-12/ASK-TIMES.md`.
   *Done when* the command prints the baseline at 22,600, 44,000 and
   113,000 items.
1. **Derive once.** What the search derives from a tab's bodies is
   kept, found only by a key equal to everything it was derived from,
   built by whichever reader first lacks it, and dropped by `acq store
   rebuild`. A resident frontend takes a landed tab by replacing that
   tab alone. The price join reads the derived items, never the bodies
   a second time. *Oracle:* the corpus from the cache equals the corpus
   derived fresh, over every case of `tests/language.toml`, the trade
   oracle, and random sequences of ingests (moves, removals, changed
   bodies, retired tabs). *Done when* no answer differs; an ask at
   44,000 items is under 100 ms whole-process (it is about a second);
   one landed tab reaches a resident holder in under 10 ms. The
   prototype's 3 to 11 ms and 20 MB are the floor known to exist; stop
   where the next step costs more than it buys.
2. **Ordered plans that a budget cuts.** A plan's actions are ordered:
   the listings, then a listed count that disagrees, then never
   fetched, then oldest first. A budget given at compile time keeps the
   first N and counts what it left out. Applying still sends exactly
   the plan or less. *Oracle:* the planner's own plan, record, replan
   loop. *Done when* a plan cut at N holds the N first-ranked actions
   and the daemon is unchanged.
3. **The law as a library.** The limiter, the rails, the token grants
   and the routes move out of the daemon's binary into a crate it
   links. *Oracle:* the existing tests, unedited but for paths.
4. **A second way to send, beside the first.** A frontend's verbs gain
   a backend with no daemon: one OS lock every sender takes, the
   limiter's history and a durable set of wanted targets in the world,
   a lease a person's login writes that lets a headless process send
   until it lapses, and a mock provider whose state is a file. Mock
   only, chosen by a knob. *Oracle:* the frontends' whole test corpus,
   run against both backends, and the kill trial as a gate test (many
   processes, SIGKILL mid-send, a mock that counts in buckets: no
   violation, no spent token reused). *Done when* both pass on Linux,
   Windows and macOS.
5. **The flip.** The new backend becomes the mock's default; the owner
   runs one live rung; then the daemon, the client and the protocol
   crates are deleted. *Done when* the gate is green without them and
   the close says how many lines went.

**Before stage 3 starts** the lead writes stage 4's design and has it
attacked from outside, and a spike holds the lock on three platforms.
Stages 3 to 5 are built only if that design survives; stages 0 to 2
stand without them.

**Held, each with what would bring it in:** columns read in place of
derived items (stage 1 missing its bar); a learned per-tab change rate
(the owner's measured share of changes that move a listed count); one
multi-call binary (after stage 5); a SQL view of the derivation (an
answer to the three-valued logic it would otherwise re-decide).

## How the work runs here

- **One lead at a time**, a Fable session. It holds this file, takes
  the first unfinished stage, decides what a builder raises, and at
  each stage's close tells the owner in plain words what a player or an
  agent can now do, what went, and what it measured.
- **Two blind designs for a shape others build on** (stage 1's kept
  form and its key; stage 4's lock, set and lease): two agents of
  different models who do not see each other's work. The lead compares
  them and writes the brief. Everything else needs no brief: its launch
  names the stage, its oracle and its done-when.
- **Who builds.** Opus builds. Sonnet moves code under tests that hold
  it (stage 3). The lead builds the first implementation of the two
  shapes above. Haiku counts and sweeps. Whoever meets a tricky
  situation or a nuanced decision, lead or builder, on any model,
  puts that one question to a Fable agent before deciding, and the
  rest of the work carries on (the owner's word, 2026-12-02).
- **One build, gate or measurement at a time on a machine.** Readers,
  designers and reviewers run beside it. A fresh worktree's target is
  about 15 GB, so a second builder is a second machine.
- **A builder never reports its own bar.** A separate agent runs
  `tools/ask-times.py` on the builder's commit, and the close carries
  its numbers.
- **Review from outside the family**: Codex, read-only, over every
  range that changes behaviour (the cold-review skill's command and
  standing prompt). A finding taken becomes a failing test before its
  fix; one not taken is named with its reason in the fix's message. The
  review's text is not committed: the test and the message are its
  record. Three rounds that still find faults mean the step is too big,
  and the lead cuts it.
- **Decisions live where they bind.** A property is a test and the doc
  comment beside the code; no new numbered ruling is written for a
  mechanism. A registry entry this branch makes false is amended or
  retired in the commit that makes it false, so `bothy check` stays
  true and `main` can read what moved: stage 1 the search's "no
  persisted projection", stage 2 the plans' refusal of a plan over its
  budget, stages 4 and 5 the daemon's and the network's entries on who
  sends and how a frontend reaches it.
- **Commits** are small and on this branch, each ending with the
  assistant's line the hook asks for. `main` is merged in at the start
  of each stage. A push follows a green gate.

## What only the owner can do

- The live rung of stage 5, when the lead asks for it.
- If he chooses, one read-only script over a copy of his store that
  says how often a changed tab's listed count moved. Stage 2's order
  does not wait on it; the held change rate does.
- Merging the branch to `main`, at the programme's end.
