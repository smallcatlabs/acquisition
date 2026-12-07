---
name: session-close
description: End a working session on the Acquisition workspace — run the gate bare, commit with the story in the message, and if the session closed a step or a phase, write its close commit and rewrite the road's state. Use before the last commit of any session.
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
without them: the close commit names what its table says was skipped.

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

The message ends with `Co-Authored-By: Claude <model>
<noreply@anthropic.com>`, which `.githooks/commit-msg` writes as
`Assisted-by:`; the rule is the hooks' (C184, the commit trailer,
retired to them). A hook that refuses a commit prints the line to add;
a revert takes `--no-commit`, then `git commit` with the line.

What else a session writes back, and where, is `AGENTS.md`, "Where
things live": a ruling to its area file, a finding to a test or the
message, work not done to an issue, a user-facing change to the help
and the regenerated references. Nothing else needs a home.

## 3. A step's close

What the close's message carries is C178 (the close commit), and
what it does to the road is C180 (the state file), both in
`decisions/process.md`: read them before writing it. The mechanics:

- The trailer is `Step: <step id>`, above the `Co-Authored-By:` line,
  so `git log --grep='^Step: '` lists the closed steps. The id is the
  brief's file name without `.md` (`governance-tools-2`), or for an
  issue with no brief its area and number (`search-179`), and the
  step's saved reviews carry the same id.
- The step's issue, if it has one, is closed naming the close's
  commit: `(closes #<n>)` in the subject does it when the commit
  reaches `main`.
- In `roadmap/README.md`, "Now", "Next" and "Waiting on the owner" are
  written as they stand after the step; where they already stood true,
  the message says the road is unchanged.
- The road is written whole, with no thought for its cap. Where
  `wc -c roadmap/README.md` is then over the cap `tools/docs-check.sh`
  prints, the close takes two commits (C214, the prune), in this
  order:
  1. Commit the close as it stands, after its own tests and before
     the gate, which the road alone would fail: it is a part of the
     step (C171, commit and push on green).
  2. Launch a fresh agent with the file's path, the cap and C214's
     text, and nothing of your own. It removes whole items, done and
     stale ones first, and never a word from one that stays. It takes
     no open item out of "Next", whose order the road alone holds:
     where the cap cannot be met without one, it stops, and what is
     not next is put to the owner. It gives an item with no other
     home an issue before the item leaves, and reports each item that
     left and where it lives.
  3. Run the gate of section 1 on the pruned tree and commit the
     prune. Its message is the pruner's report and the gate's result,
     with what its table says was skipped.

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
