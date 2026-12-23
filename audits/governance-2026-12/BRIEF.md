# The governance, read with hindsight: the study's brief

2026-12-22. For a Fable session started in this worktree (branch
`study/governance`, which never goes to `main`). You design and
synthesise; readers under you (Opus) read and measure. Nothing you
write is built from until the owner has read it.

## Why this study

The owner's words, 2026-12-22, choosing to thin `AGENTS.md` without a
third experiment (#538, where they are recorded):

> "This is also a great opportunity to revisit the project's
> governance structure with the hindsight of several months of
> development and thousands of commits."

And, asking for this study:

> "push whoever investigates and thinks about this to think deeply
> about patterns and blind spots, including options for addressing the
> one-way ratch effect where ruling, rules, and process are often
> added but rarely retired. I suspect there is some framing or
> abstraction or deep insight that an agent like Fable will be able to
> discover or sniff out from this projects trajectory through
> development."

The same evening he said how he sees his own part: the session that
runs the project is "the CEO" and he is "the board of directors", who
is there "to guide you, review performance, adjust policies, and help
with strategic decisions where you need outside context unavailable
from your position", and not to say how the work is managed. Read
C170 (who decides) against that: it may be the largest single change
to weigh.

## The question

What should govern this project from here, given what its own record
shows, and by what means does a rule leave? A list of rules to delete
is the smallest answer and not the one asked for. He is asking whether
there is a better way to see the whole: a framing under which the
ratchet stops being a thing to fight rule by rule.

## The record you have

Measure before you theorise. Every number in the note stands beside
the command that gives it.

- `decisions/*.md` and `python3 -I tools/bothy.py list`: the rulings,
  the retired lines, the "Not doing" lines. `git log -p` on those
  files is each rule's birth, rewording and death.
- `git log` on `main`, whole. `git log --grep='^Step: '` is the
  ledger of steps; close messages say what was retired beside what
  was pinned.
- `AGENTS.md`'s history: its size over time, what entered and left.
- `REVIEW-CHECKLIST.md`, `HISTORY.md`, `roadmap/`, the skills under
  `.claude/skills/` and their histories, `tools/gate.sh`'s stages
  over time, `tools/*-check.sh`.
- Earlier looks at this: `audits/governance-2026-11/`,
  `audits/prose-2026-12/`, `audits/reading-2026-11/`,
  `audits/whole-review-2026-11/`; the second ablation on the branch
  `ablation-track` (`audits/prose-2026-12/build-2/RESULT.md`); the
  test-cost investigation on the branch `test-cost`
  (`audits/test-cost-2026-12/`); the tag `hindsight-end`.
- The issues, open and closed: `gh issue list --state all`. Those
  labelled `trigger:ruling` are what reached the owner, with how long
  each waited. The triage of the open ones made tonight is
  `/home/tom/src/github.com/smallcatlabs/acquisition/runs/overnight-2026-12-22/issue-triage.md`.
- One fresh observation from outside the loop: the owner sat at the
  desktop window for the first time as a user would (his words are on
  #582 and #302). The window "works structurally", its text is
  "probably only comprehensible to you and me", and a new account
  cannot reach its first items without a terminal. Ask what in the
  governance let months pass before that was seen.

## Things worth measuring

Yours to choose and extend. A start:

- Rules born and rules retired, a week at a time; how long a rule
  lives; what kind of event bore each (a review's finding, a fault, a
  live incident, the owner's word, a session's own choice).
- For each ruling, what cites it after its birth: tests, commits,
  reviews, refusals. A rule nothing has cited since may be dead, or
  may be working silently. Say how you would tell.
- How many rulings say "*Pinned:* nothing yet", and what became of
  those that once said it.
- The share of commits and of closed steps that change what a player
  or an agent can do, against those that change tests, tools, process
  or the rules themselves, over time.
- What a session must read before it may act, in bytes, over time.
- Review rounds per step over time, and what share of findings were
  against the rules' text and not the product.
- What each retirement cost, in commits and words, beside what each
  addition cost.

## How to run it

- **Independent readers first.** Give several readers different
  lenses and do not show them each other's work or any hypothesis:
  one measures; one reads as a student of how organisations and
  institutions accrete rules; one reads for safety, asking which
  rules truly stand between the project and losing GGG's goodwill;
  one reads as an outsider who sees only the product and asks what
  the governance bought its users; one argues for deletion, layer by
  layer. Add lenses you think are missing. A reader handed a
  conclusion returns it confirmed, so hand them questions.
- **Then write your own synthesis**, before reading
  `HYPOTHESES.md` beside this file. It holds the guesses of the
  session that wrote this brief. Open it only after your first
  synthesis is on disk, and then treat each guess as a claim to break.
- **Then a challenger** that reads your proposals and the record and
  tries to show, case by case, what each proposal would have lost
  that mattered, and what it would have failed to remove.
- **Test proposals against real cases from the record**: three rules
  that should have gone and did not, three that were retired, three
  that look dead and are load-bearing.
- Give each reader its own folder under
  `audits/governance-2026-12/readers/`.

## What to deliver

`audits/governance-2026-12/NOTE.md`, for the owner, at most 14,000
bytes, in plain words about the project and never in the registry's
shorthand. Write long first, commit the long text, then cut, naming
what each cut lost.

1. The trajectory in numbers, a short table or two.
2. The patterns, and the blind spots: what this way of governing
   cannot see.
3. The framing, if you find one, stated so that it predicts something
   checkable. If you find none worth the name, say so.
4. Two or three ways to end the ratchet, each with what it costs,
   what it buys and how it fared against the real cases.
5. A draft of the thin `AGENTS.md` that follows, as a file beside the
   note, with where the cross-cutting rulings and the principles
   would live and what `tools/bothy.py` would then read as its root.
6. His decisions, each as one question in plain words with the
   options really weighed (C203), in the order you would ask them.

**One rule on your own output.** A governance review that adds
governance has failed. Whatever you propose removes more than it
adds, in rules and in bytes a session must read, and you show the
count. A new standing procedure names two it retires.

## Limits

- Change nothing outside `audits/governance-2026-12/` in this
  worktree: not `AGENTS.md`, not `decisions/`, not a tool, a skill or
  an issue. Read issues; comment on none.
- Build nothing and run no `cargo`, `acq` or gate: a build queue is
  running in the main checkout tonight and builds run one at a time.
- Commit here as you go, on this branch, and push the branch. Never
  push to `main`.
- Spend what the thinking needs. Depth is the point; the night's
  budget is generous and the machine is not the limit for this work.
