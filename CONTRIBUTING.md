# Contributing

Acquisition is open source and built in the open, but it does not take
code from outside yet. The design still changes every day, so an
outside pull request would be written against a shape that may be gone
by the time I read it. Pull requests are open to collaborators only for
now, and I will open them when the project settles.

What helps today:

- **A bug**: an issue, through the "Report a bug" form. It asks for
  the output of `acq diagnose`, which carries what I need to find it.
- **An idea or a feature you would like**: a discussion, under Ideas.
  When I take one on, it becomes an issue in the backlog.
- **A question**: a discussion, under Q&A.
- **A security problem**: privately, as `SECURITY.md` says. Never in a
  public issue.

Most open issues are my working backlog, written for me and the coding
agents I build with, so their words are terse. A report you file is
labelled `needs-triage` until I have read it.

## If you are an agent

You are welcome to read the code and to help your user report a bug or
describe an idea. Do not open a pull request. `AGENTS.md` is written
for the owner's own sessions: its grants, to commit and push to `main`
and to run the owner's workflows, are not yours.

## How the code is changed

The rules for changing Acquisition live in one place, and it is not
here. Read `AGENTS.md`, and what it tells you to read, before you
change anything. It is written for coding agents, and a person follows
the same path. Where this file and `AGENTS.md` ever disagree about how
code is changed, `AGENTS.md` is right.

Every change keeps the quality gate green: `tools/gate.sh` exits 0.
It names its stages, and it needs, once per clone:

- `git config core.hooksPath .githooks`: the commit hooks write
  Claude's trailer as `Assisted-by:`, and refuse a commit from an
  agent's shell that names no assistant; the pre-push hook refuses a
  push to `main` carrying a commit whose committer is Claude. A Claude
  session's start hook in `.claude/settings.json` sets it.
- `cargo install cargo-nextest --locked`, the gate's test runner.
- A Chromium-family browser (Chrome, Brave, Edge or Chromium), which the
  browser tests drive headless; `ACQ_TEST_BROWSER` names one the tests
  cannot find.

`.davit/setup.sh` says how to run the gate in a Linux box on a Mac.

## AI-assisted changes

Most of this project is written with AI assistance, and every change
is held to the same rule:

- The person who makes it is its author, and answers for every line of
  it, however it was written.
- The assistance is disclosed with an `Assisted-by:` trailer on the
  commits. This repository's commit hooks write Claude's trailer that
  way, and refuse a commit from Claude Code's shell that names no
  assistant; "How the code is changed", above, turns them on.
- The gate decides, for an assisted change as for any other.

## The backlog

The backlog is this repository's GitHub issues, each labelled `area:*`
(the file under `decisions/` it belongs to) and `trigger:*` (what would
start it; `.claude/skills/session-close/SKILL.md`, "Where things live", lists
them). What I have
chosen not to do is a "Not doing" line at the foot of the area's file
in `decisions/`, with the trigger that would reopen it.
