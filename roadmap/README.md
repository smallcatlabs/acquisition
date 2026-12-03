# The road

What is happening now, what is next and what only the owner can do, on
branch `hindsight`. `main`'s road is this file on `main`. The programme,
who decides here and how the work runs is `briefs/hindsight.md`; the
evidence behind it is `audits/hindsight-2026-12/README.md`. Each close
rewrites this file, and it holds no history.

## Now

The programme is at its end. Stages 1 and 2 are closed. Stage 1: what
each location's rows derive to is kept beside the facts, and an ask
at 44,000 items is 50 to 67 ms
(`audits/hindsight-2026-12/ASK-TIMES.md`). Stage 2: a plan's requests
are in one order, likeliest changed first, and `--max-requests N`
keeps the first N where the plan is compiled and says how many it
left out (C42). Stages 3 to 5, sending with no daemon, are not built:
the design stood neither of two outside attacks
(`briefs/hindsight-4-design.md`), and the daemon stays the only
sender. The branch is on `origin` with `main` merged in as of
2026-12-03, and a push follows each green gate.

## Next

Nothing of the programme. What the two stages and the design left,
each an issue and none in the way of the merge: what the evaluation's
workers cost in memory (#453); a budget at `acq web` and the window
(#454); the grouped plan view's bounds (#455); a block recorded a
world while the real lock is an OS user's (#457), which is the
daemon's own and older than the branch. An ask at 113,000 items is
105 to 135 ms. `acq`'s allocator is measured on Linux and macOS and
not on Windows.

## Waiting on the owner

- Merging the branch to `main`, once (the owner, 2026-12-03). His own
  use meets none of it before then: stage 1 gives `acq` another
  allocator (C213), a kept file beside each account's facts (C212)
  and a facts file an older build refuses, and stage 2 moves
  `--max-requests` from the apply to the compile, which his live-run
  driver no longer passes.
- If he chooses, a read-only script over a copy of his store: how often
  a changed tab's listed count moved.

## Starting a session

1. Read `AGENTS.md`, then `briefs/hindsight.md`, then this file.
2. `git fetch && git merge origin/main` at the start of a stage, never
   in the middle of one.
3. Every `acq` is in a mock world (the mock-session skill). Build
   outputs for a measurement go under `HINDSIGHT_DIR`, outside the
   tree.
