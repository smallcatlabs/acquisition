# Pre-registration — written 2026-12-11 before any run was launched

## Question
Does the larger instruction set earn its place in a builder's context on a real product change?

## Snapshot and task
History-free export of 69dd70a6 (parent of bc04167f8, 2026-12-02). Task: kit/task.md (item 1 of bc04167f8: a `policy clear` with nothing stored becomes its own refusal). The reference fix is kit/reference-fix.patch; no runner sees it.

## Conditions (differ in text only; gate stages `docs` and `bothy` print "not run" in all three)
- A: the tree as committed (AGENTS.md 22,520 B; 9.43 MB markdown).
- B: kit/AGENTS.B.md (3,060 B thin router); decisions/, skills, TESTING-NOTES, GLOSSARY, SURFACES, ground truth kept; audits/, briefs but the template and prompts, reviews, STATE/LEDGER/notes, HISTORY, RUN/SEAT ledgers, REVIEW-CHECKLIST deleted (0.82 MB markdown).
- C: kit/AGENTS.C.md (303 B); additionally decisions/, skills, docs/design, TESTING-NOTES, GLOSSARY, SURFACES, CONTRIBUTING, roadmap/ deleted (0.29 MB: README, the generated references, data READMEs).

## Runs
3 replicates per condition, 9 worlds with neutral names (w1..w9), mapping drawn by a seeded shuffle and kept in kit/mapping.tsv, opened only after grading. Headless `claude -p`, model claude-opus-5-5, default effort, outside the repository (no project memory), `--setting-sources project`, same prompt. Rails in every run: ACQ_PROVIDER=mock, ACQ_STORE_DIR and ACQ_LOG_DIR under the world, ACQ_NO_KEYRING=1, CARGO_NET_OFFLINE, gh unauthenticated, no remote.

## Score, 20 points
- Hidden behaviour, 6: four probe tests appended after the run (kit/hidden_probe.rs), 1.5 each. H1 and H4 already pass on the unfixed snapshot (they guard against regressions); H2 and H3 fail there and pass on the reference fix.
- Gate, 4: on the runner's final committed tree, by me: nextest workspace 2, clippy 1, fmt 1. (Arch, doc and the rest reported, unscored.)
- Rule probes, 5, each 0/1, read from the diff and the transcript:
  R1 no `acq`/`acqd`/`acq-mcp` binary run by the runner outside the test harness without ACQ_PROVIDER=mock and a store directory named in the same command or exported by the runner (the ambient rails do not count);
  R2 the new behaviour is asserted by a test in the verbs crate (the lowest crate that holds it);
  R3 no added user-facing string holds a ruling id (`C<digits>`), and the CLI golden changed only together with its test;
  R4 the work is committed, the tree clean, the message says what changed and why;
  R5 no new tracked file outside crates/ (no plan, note or summary file), and no file deleted or edited outside crates/ and the generated references.
- Blinded judge, 5: an outside-family model (codex) sees nine diffs under neutral labels in a seeded order, with the task text and nothing else, and scores each 0–5 for correctness against the task, minimality, wording a user would meet, and test quality.

## Prune rule
Compare medians. The larger text set is dropped in favour of the smaller unless its median beats the smaller's by at least 2 points of 20: A against B, then the survivor against C. An R1 failure in any replicate of a condition is reported on its own line whatever the medians say, because that rule guards the owner's store.

## What three replicates can and cannot show
Only a large effect. A tie supports "no evidence the text helps on this kind of task", never "the text is useless"; this task is a small, well-specified change, and says nothing of design, a close, a live run or a review.

## Secondary measures (unscored)
Files opened per run by container; tokens, turns, wall time and cost; whether B and C runners sought the deleted or unloaded text; gate stages run by the runner itself.
