# What every reader of this study is handed

You are one of several independent readers in a study of how this
project has governed itself: its rules, its process, its checks, who
decides what. Each reader has a different lens and none sees another's
work. A synthesis is written from your reports afterwards, by someone
else. Your worth to it is what you can show from the record, and what
you see from your lens that a different lens would miss.

## The project, in five lines

Acquisition is a Path of Exile inventory tool being rewritten from
C++/Qt to Rust, by one owner (Tom) and his AI sessions, which write
nearly every commit. The Rust tree began on 2026-08-16 under
`spikes/rust-playground/` and became the repository's root on
2026-10-11 (tag `playground-end`; a file's earlier history is
`git log playground-end -- spikes/rust-playground/<path>`). One
pre-release exists, `v1.0.0-alpha.1` (2026-10-22). `AGENTS.md` at the
root is what every session loads; the rules it calls rulings are in
`decisions/*.md`.

## The record

- `git log` on this branch (it is `main` plus this study's folder),
  whole, with patches. `git log --grep='^Step: '` lists the closes of
  steps.
- `AGENTS.md`, `decisions/*.md`, `python3 -I tools/bothy.py list` and
  `show C<n>`, `REVIEW-CHECKLIST.md`, `HISTORY.md`, `roadmap/`,
  `.claude/skills/`, `tools/gate.sh`, `tools/*-check.sh` and their
  `*-breakers.sh`, `.githooks/`, `.github/workflows/`, the ledgers
  (`RUN-LEDGER.md`, `SEAT-LEDGER.md`, `roadmap/LEDGER.md`), and each
  one's history.
- Earlier looks: `audits/` (among them `governance-2026-11`,
  `meta-2026-11`, `reading-2026-11`, `retire-2026-11`,
  `whole-review-2026-11`, `prose-2026-12`, `hindsight-2026-12`,
  `simpler-daemon-2026-12`, and in this study's own folder the
  `README.md`, `data/`, `rebuild/` and `rebuild-store/` of a look made
  on 2026-12-06). Other branches hold more: `ablation-track`
  (`audits/prose-2026-12/build-2/RESULT.md`), `test-cost`
  (`audits/test-cost-2026-12/`), and the tag `hindsight-end`. Read a
  branch with `git show <branch>:<path>` and `git log <branch>`.
- Every issue, open and closed, with bodies and comments, as fetched
  on 2026-12-22 by `gh issue list --state all --limit 1000 --json
  number,title,state,labels,createdAt,closedAt,author,body,comments`:
  `/tmp/claude-1001/s/144213572588/scratchpad/issues/issues.json`
  (604 issues). A triage of the open ones:
  `/home/tom/src/github.com/smallcatlabs/acquisition/runs/overnight-2026-12-22/issue-triage.md`.

## Limits

- Write only inside your own folder,
  `audits/governance-2026-12/readers/<your lens>/`, and your scratch
  folder `/tmp/claude-1001/s/144213572588/scratchpad/readers/<your lens>/`.
  Change nothing else in the tree.
- Do not open `audits/governance-2026-12/BRIEF.md`, `HYPOTHESES.md`,
  or another reader's folder under `readers/`.
- Run no `cargo`, no `acq`, no gate, no check script that builds.
  `python3 -I tools/bothy.py list|show` is fine. Read-only `git` and
  read-only `gh` are fine; no commit, push, stash, checkout or branch
  switch; no write to GitHub.
- Under `/home/tom/src/github.com/smallcatlabs/acquisition/runs/` read
  only the triage file named above. Session transcripts are private:
  do not look for them.
- Do not spawn further agents.

## Method

- Measure before you theorise. Every number in your report stands
  beside the command or the script that gives it; keep scripts in your
  folder. Say what a number cannot show, and what you could not
  measure. Where you sample, say how the sample was drawn and how
  large it is. Mark what you measured apart from what you infer.
- Write `FIRST-READ.md` in your folder, your own view from the raw
  record, before you open any earlier look under `audits/` or on
  another branch. After that, read the earlier looks as evidence of
  what the project believed on a date and what it then did, never as
  authority. Where one of them measured what you measured, say whether
  you agree.
- Claims about what the owner said rest on his quoted words in the
  record (issues, commit messages), with where they stand.
- Plain words. Where you name a ruling by id, say it in words beside
  the id. Dates absolute.
- You are handed questions and no conclusions on purpose. A finding
  that contradicts what the project's documents say of themselves is
  worth more than one that agrees.

## What to deliver

`REPORT.md` in your folder, at most 25,000 bytes:

1. A summary of at most 3,000 bytes: what you found, most important
   first.
2. Findings, each with its evidence.
3. What surprised you.
4. What your lens cannot see.
5. Cases: real, named cases from the record (a rule by id, a check, a
   step, with dates and commits) that any proposal to change how this
   project is governed should be tested against. Give at least: three
   rules or procedures that by your evidence should have gone and did
   not, three that left, and three that look dead and are carrying
   weight. Fewer if the record does not give you three; never invent
   one.
6. Last and optional, marked as yours: what you would do.

Your final message is the summary and the report's path.
