---
name: session-close
description: End a working session on the Acquisition workspace — run the gate bare, commit with the story in the message, and if the session closed a step or a phase, write its close commit and take its issues off the road. Use before the last commit of any session.
---

# Session close

## 1. Gate

Run `tools/gate.sh` and gate the commit on its exit status, never on a
filtered grep of its output. `--docs` serves a change that no test and
no build reads, which the session establishes before using it (tests
read `README.md`, the two references and `.gitattributes`, among
others); when unsure, the full gate. While it runs, edit nothing
tracked: the search's build name digests crate sources at build time
and again at test time, so an edit mid-run fails the run
(`acquisition-search/tests/build_name.rs`); draft the next change in
scratch. A gate whose last line is green with checks skipped passed
without them: the commit it gates names what its table says was
skipped.

### Why build order matters

The gate's `artifacts` stage holds that a test run leaves the
executables the plain build writes (C84, the artifact mismatch);
`tools/gate.sh`'s header says how. `cargo build --workspace --release`
and `cargo build --release -p acquisition-cli` uplift two forms of
`target/release/acq` from one source, and a no-op build swaps them, so
a hash in a ledger names the form that built it.

## 2. Commit

One commit per concern. The message carries the story (what changed,
what the review found, what the run showed), because `git log` is
where the next session reads it. A size stated in the message is
measured with `wc -c` after the last edit, never recalled.

A deleted test or check takes its retirement line (C154, the
retirement rule). A step's close lists every such line from the
step's commits beside what the step pinned, and asks what its pins
now let it retire (C153, a close retires as it pins).

Ask what was put up to prove this change, and whether it comes down: a
copy of the old code kept to compare the new against, a check that
holds the two equal, a writer of an older build's rows. What has done
its work goes in this session, a test or a check with its retirement
line. What stays, the message names with what would bring it down. It
is a question and removes nothing by itself.

The message ends with `Co-Authored-By: Claude <model>
<noreply@anthropic.com>`, which `.githooks/commit-msg` writes as
`Assisted-by:`; the rule is the hooks' (C184, the commit trailer,
retired to them). A hook that refuses a commit prints the line to add;
a revert takes `--no-commit`, then `git commit` with the line.

What else a session writes back, and where, is "Where things live", at
the foot of this skill: a ruling to its area file, a finding to a test or the
message, work not done to an issue, a user-facing change to the help
and the regenerated references. Nothing else needs a home.

## 3. A step's close

What the close's message carries is C178 (the close commit), and
what it does to the road is C180 (the road's order), both in
`decisions/process.md`: read them before writing it. The mechanics:

- The trailer is `Step: <step id>`, above the `Co-Authored-By:` line,
  so `git log --grep='^Step: '` lists the closed steps. The id is the
  brief's file name without `.md` (`governance-tools-2`), or for an
  issue with no brief its area and number (`search-179`), and the
  step's saved reviews carry the same id.
- Beside it, a `Review: <sha>` line for each review, the commit that
  saved it, or `No review: <why>`; the commit-msg hook refuses a close
  with neither.
- The close deletes the step's brief and its saved reviews;
  `tools/docs-check.sh` refuses one left behind.
- The step's issue, if it has one, is closed naming the close's
  commit: `(closes #<n>)` in the subject does it when the commit
  reaches `main`.
- In `roadmap/README.md`, delete the line of each issue the step
  closes, and write `- #<n>` at its place in the order for each issue
  the step opened that is next. Nothing else is written there: what an
  item waits on or what is left of it is said in its issue.

A decision in the owner's classes that the step needs or took is filed
before the close, as C179 (what reaches him) says, and the close says
how many are open: `gh issue list --label trigger:ruling --state open`.

## 4. Push

When a session pushes, and what it does with a push the harness
refuses, is C171 (commit and push on green).

## 5. A phase close

Add the phase's line to `HISTORY.md`. Read the process text
(`roadmap/briefs/TEMPLATE.md`, the review prompts, the skills,
`REVIEW-CHECKLIST.md`) for lines that a type, a check or a ruling now
holds, and retire each with its `retired X; held by Y` line (C182).
Then `cargo clean` in each checkout whose work the phase folded, after
its last gate: cargo never collects a target directory, so one grows
without bound.

## Where things live

- **A ruling**: `decisions/<area>.md`, in the entry rule's form, recorded before the code that depends on it; a new entry's id is the highest that `python3 -I tools/bothy.py list` prints, plus one. Its mechanism is a doc comment on the code, headed by the id; its property is a test that cites the id; an entry retires to one line under its file's "Retired", its reason moved to a comment under the id at the holder (`tools/bothy.py`, the retired rule).
- **A finding**: the test named for the fault, or the commit message. A comment beside the code names that test or the fault's issue and does not retell its story. A fault that comes back has its holding test strengthened; `REVIEW-CHECKLIST.md` is the reviewer's record of the shapes that came back, and takes no new row (C182, structure before a rule).
- **Work not done yet**: a GitHub issue, labelled `area:*` (its area file) and `trigger:*` (`user`, a user's report; `seat`, a seat run; `consumer`, a second consumer; `gui`, phase 4; `live`, a live run, a sitting or a game event; `ci`, a red CI run; `ruling`, the owner's word; `step`, the next step in its area). An issue is a step: work one builder would take up whole, open while a session could start it or while it waits on an event that is coming (a league's start, a sitting, the owner's word). What an audit, a seat or a review finds is grouped into such steps before it is filed, one issue a step, and a finding nobody is likely to meet stays in the record that found it. A feature nobody has asked for, and a fault worth its fix only once someone reports it, is no issue: it is a "Not doing" line at the foot of the area's file, naming the report or the event that reopens it. A pin not written is its ruling's `nothing yet`, and becomes an issue only where someone names the edit that would break the property.
- **A decision waiting on the owner**: an open issue labelled `trigger:ruling` (C179, what reaches him).
- **A fact about GGG**: a numbered claim in `docs/design/network-ground-truth.md` (the trade appendix beside it); `acquisition-qt` takes copies, never the reverse.
- **A live run**: one `RUN-LEDGER.md` row, read by its tail; evidence under gitignored `runs/`. A seat: one `SEAT-LEDGER.md` row.
- **What a user meets** (a verb, a flag, a knob, an install step): clap help or the MCP tool text, regenerated into the references with `ACQ_UPDATE_FIXTURES=1`, and one README tour line or knob row; `readme_tour.rs` runs the tour. A refusal's or an answer's words: the type that renders them, found by `git grep` of a phrase, held by one golden (C153, one golden per wording) and regenerated with `ACQ_UPDATE_FIXTURES=1 cargo nextest run -p <crate> --test main <filter>`, whose diff is read before the commit.
- **History**: `HISTORY.md`, one line per slice; the rest is `git log`. History lives there and in the records (the ledgers, `roadmap/`, `audits/`, `search/`, `docs/design/`); code, its comments and the current documents say what is and why, and point at a ruling, a claim, an issue or a cited text, never at a date, a step, a seat or a review. A closed step's record is its close commit, `git log --grep='^Step: '`. A deleted text is cited as `<path>` at `<commit>`.
- **The road**: `roadmap/README.md`, the open issues that are next, in order, by number alone; read first by a session that orders work, and by a builder only to close a step.
- **A step's working papers**: its brief under `roadmap/briefs/`, its reviews' answers under `roadmap/reviews/`, both until its close deletes them (C178, the close commit). A seat's or an audit's record: `audits/<slice>/`. None is on a reading path; a brief or an issue points into one when it is needed.
- **A working noun** (door, world, seat): `GLOSSARY.md`.
