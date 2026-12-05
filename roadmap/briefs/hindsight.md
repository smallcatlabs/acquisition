# Hindsight — the programme of branch `hindsight`

The record of a closed programme. It ran on branch `hindsight`,
**ended at stage 2 on 2026-12-05** and landed on `main` that day. The
evidence it rests on is `audits/hindsight-2026-12/README.md`.

**On `main` nothing here governs.** "Who decides" and "How the work
runs here" below were the owner's grant to one branch's lead and that
branch's way of working. Both ended with the branch, and
`decisions/process.md` stands.

**The hashes.** `main` takes linear history only, and the branch had
merged `main` twice. So it landed with new hashes: its first seven
commits as one (`63280e29`, which is stage 0), and the 97 after them
replayed, each with the tree, the author and the message it had. This
file, the briefs beside it and `HISTORY.md` cite the commits `main`
holds. The records under `audits/hindsight-2026-12/`, the saved
reviews under `roadmap/reviews/` and the commits' own messages cite
the branch's hashes as they were, some of them commits that were
folded. Those are kept by the tag `hindsight-end`.

**What the owner's own use meets first**, none of which goes back:
`acq` has another allocator (C213); each account's facts have a kept
file beside them (C212), and an older build refuses the facts file;
`--max-requests` is given where a plan is compiled, and his live-run
driver no longer passes it to the apply.

## Goal

The same Acquisition with two things changed: an ask no longer
derives the corpus, and a refresh spends its requests where a change
is most likely. Both are built (stages 1 and 2). A third, no separate
daemon between a frontend and GGG, was stages 3 to 5. It was designed
in three forms, attacked or examined from outside each time, trialled
under kills and costed from the code, and it is not built: the owner
chose the daemon on 2026-12-05. Every answer a user or an agent gets
today stays the same unless a stage says otherwise in its close.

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
  For the spike of 2026-12-03 he opened his store to be read, and
  his Mac's keychain to one test he ran himself; neither was leave to
  send.
- What reaches `main`. This branch is offered to it; he merges.

## What holds at every commit

- The five invariants of `AGENTS.md`, as properties.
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

**Stages 3 to 5 are not built**, on this branch or any other (the
owner, 2026-12-05). They were to lift the limiter, the rails, the
token grants and the routes into a crate of their own; to give a
frontend a second way to send, with no daemon, beside the first; and
then to delete the daemon, the client and the protocol crates. What
was learned in place of building them is
`hindsight-4-design.md`, whose last sections say how it ended:

- Two forms of the design shared the limiter's history among
  processes and stood no outside attack. The lead stopped the stage
  (`14a4b2e4`) and the owner reopened it on 2026-12-03, to be weighed
  against bugs and network hiccups by how likely each is.
- The third form, a takeover is a restart, held: a prototype of its
  hand-over passed every prediction under kills, on Linux.
- Read from the code, what it would save shrank from 22,000 lines to
  a net 2,500 to 3,900 production lines, and what it would rewrite
  grew to eight places where the daemon assumes it is alone in its
  world, five with no trial behind them. The lift of stage 3 is no
  move: the choke point and the token code name each other.
- The lead recommended the daemon and the owner chose it.

## What a programme after this one takes from here

The owner's next programme keeps the daemon and investigates a much
simpler one. It is not this programme's to design; it starts from
`main`, where this branch landed. So that its reader finds them:

- **The kill trial and the mock that counts in buckets:**
  `audits/hindsight-2026-12/poc/handover` (`trial_handover.py`,
  `mock_handover.py`, the prototype and a README of every arm and
  control), and the first of each beside it, `poc/trial_limiter.py`
  and `poc/mock_ggg.py`.
- **What the daemon holds in memory about GGG**, read from its code:
  `hindsight-4-design.md`, "What the daemon holds, read from its
  code".
- **The engine and its shell:** the same paper's section of that
  name, with the seven places the engine names its shell, each with
  its file and line, and the eight places it assumes it is alone.
- **Why the limiter does not lift into a crate as it stands:** there
  too, with the cycle and the test seams by file and line.
- **A check with no caller.** Stage 2 moved the request budget to
  where a plan is compiled (C42). The daemon still judges
  `max_requests` at an apply's admission
  (`crates/acquisition-daemon/src/daemon/kinds.rs`, the `apply`
  admission check), and no frontend sends it one any more.
- **The measurements:** an ingest under a lock (`poc/ingest`), the
  clocks and a boot's identity on Windows and macOS (`poc/bootclock`),
  the keychain under one identifier (`poc/keychain`).
- **The owner's word on who may start real sending**, and the
  condition he accepted with it: the same paper, "Ruled by the
  owner", and #458.
- **#457** (a block is recorded a world while the real lock is an OS
  user's) is in the daemon's area and passes to it.

**Held, each with what would bring it in:** columns read in place of
derived items (stage 1 missing its bar); a learned per-tab change rate
(the owner's measured share of changes that move a listed count); one
multi-call binary (a daemon no longer its own artifact); a SQL view of the derivation (an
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
  record. The three examinations of stage 4's design are the
  exception, saved under `roadmap/reviews/`, because the stage was
  never built and no test carries them. Three rounds that still find
  faults mean the step is too big, and the lead cuts it.
- **Decisions live where they bind.** A property is a test and the doc
  comment beside the code; no new numbered ruling is written for a
  mechanism. A registry entry this branch makes false is amended or
  retired in the commit that makes it false, so `bothy check` stays
  true and `main` can read what moved: stage 1 the search's "no
  persisted projection", and stage 2 the plans' refusal of a plan over
  its budget.
- **Commits** are small and on this branch, each ending with the
  assistant's line the hook asks for. `main` is merged in at the start
  of each stage. A push follows a green gate.

## What only the owner can do

- If he chooses, one read-only script over a copy of his store that
  says how often a changed tab's listed count moved. Stage 2's order
  does not wait on it; the held change rate does.
- Merging the branch to `main`, once. Done: it landed on 2026-12-05.
