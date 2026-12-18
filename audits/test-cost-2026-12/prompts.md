# Prompts for the next sessions

2026-12-18. The owner asked for these to start later, on another
computer. Each is pasted whole as a new session's first message. Each
session starts its own branch from the record branch and leaves a
`handoff-*.md` beside this file in place of editing the ledger or the
plan, so two sessions never edit the same record.

## 1. Write the briefs for the next steps

```
You are continuing an investigation for the owner of this repository into making its tests cheaper to hold. Read `AGENTS.md` first, and the first section of `decisions/process.md`.

The record is on the branch `claude/elegant-fermat-2nhy15`, not on main. Start your own branch from it:

git fetch origin claude/elegant-fermat-2nhy15
git checkout -b <your branch> FETCH_HEAD

Read, in this order: `audits/test-cost-2026-12/ideas.md` (the ledger); `audits/test-cost-2026-12/plan.md` (sections 3 to 5; section 5 holds the owner's answers of 2026-12-18); `audits/test-cost-2026-12/reports/support-code.md` (sections 5 to 7); and the two briefs already written, as the model for form: `roadmap/briefs/search-routes.md` and `roadmap/briefs/search-reference-check.md`.

Two build sessions were started from those briefs, on the branches `claude/search-routes` and `claude/search-reference-check`. Fetch both and read their close commits and reports first: what they found changes what comes next.

Your job is to write, not to build. Write one brief under `roadmap/briefs/` for each of these, each small enough for one session and each naming what it removes:

1. Plan step 2.2: constructors and defaults (the job row, the snapshot types, a submit request, a price from text, rate-limit headers from a policy, named answers for the ladder). Split it by crate if one brief is too large.
2. Plan step 2.3: read-only accessors on search's `Answer` and on the protocol's `Response`, changing no wire shape. Read issue #598 first.
3. Plan steps 1.2 and 1.3: a fault-planting run over the planner's listing code and the store's code for older builds' rows, to name what else holds what the planner's `listing_before.rs` and the store's older-build writers hold. They go only if something does. Model it on `search-reference-check.md`.

And two things that are not build briefs:

4. Plan step 2.4: a short design, for the owner to read, of one type for a line of the send journal: which crate may hold it under C1's edges, who reads it, what it deletes. No code.
5. One question added to the session-close skill (`.claude/skills/session-close/`): what was put up to prove this change, and does it come down? A question, not an automatic removal. Make this change yourself as its own commit, and order the outside review the cold-review skill asks for after a change to a workflow.

Rules. For each brief, read the area's rulings file and name each ruling the builder must hold (`AGENTS.md` says how). Check every count and line number you put in a brief against the code. The owner's answers let a session take constructors, defaults and read-only accessors that change no wire shape, no stored format and no dependency edge, and list them in its close; a journal type goes to him as a design first. Do not edit `ideas.md` or `plan.md`: leave `audits/test-cost-2026-12/handoff-briefs.md` saying what you wrote and what should be folded into them. Never push to main and open no pull request. Never contact the real GGG API, and never run a bare `acq` or `acqd`. In a cloud container the gate needs a user who is not root: `audits/test-cost-2026-12/tools/as-dev.sh tools/gate.sh --docs`.

End with a report in plain words, the answer first: the owner reads on a phone and is not a git expert. For each brief, give one paste-ready prompt he can use to start its build session.
```

## 2. The trial and the design note for worlds and cases as data

```
You are continuing an investigation for the owner of this repository into making its tests cheaper to hold. Read `AGENTS.md` first, and the first section of `decisions/process.md`.

The record is on the branch `claude/elegant-fermat-2nhy15`, not on main. Start your own branch from it:

git fetch origin claude/elegant-fermat-2nhy15
git checkout -b <your branch> FETCH_HEAD

Read, in this order: `audits/test-cost-2026-12/ideas.md` (the ledger); `audits/test-cost-2026-12/plan.md` (track 3 and section 5, which holds the owner's answers of 2026-12-18); `audits/test-cost-2026-12/reports/design-input.md`; then the three readers' reports under `audits/test-cost-2026-12/reports/format/`.

Your job is plan steps 3.2 and 3.3: a trial of "a world as data, a case as data" on two different consumers, then a design note.

The trial, on your branch. It may be thrown away.

- Search: `crates/acquisition-search/tests/acceptance.rs` (16 tests, two worlds) as a world file and a case table.
- Frontends: the shared seeded world (`crates/acquisition-client/tests/harness/seeded.rs`) as a world file, with the tests over it passing unchanged; then ten tests of the CLI's `seat_faults.rs` as case files.

Use one world format for both. Measure before and after: compiled lines, the time to build and to run the tests touched, and planted faults caught. Plant the same faults before and after: a converted file must catch every one the Rust caught. Each reader's rule for a failed trial is in `design-input.md`, section 5. The plan's stop rule: a third of the compiled lines gone with every planted fault still caught. If the trial fails, say so and why. That is a result.

The design note, `audits/test-cost-2026-12/design-worlds-and-cases.md`, for the owner to read: the format; where its one writer lives; one runner for each boundary; how a failure reads (it must name the row and show the difference); how a ruling cites a row; and the three choices the readers split on (the syntax, whether an item has defaults, how a time is written), each settled by what the trial showed. The owner has decided the format is a tool of the tests alone until a second real consumer asks: design for that, and say what would change if the tool offered it. Rows are written from the rule, never regenerated blind from a run.

Rules. Two other sessions may have changed search's test support, on the branches `claude/search-routes` and `claude/search-reference-check`: fetch both, and if they have finished, say how your trial sits with what they changed. No product code changes beyond what the owner's answers allow (constructors, defaults and read-only accessors that change no wire shape, no stored format and no dependency edge, each listed in your close). Do not edit `ideas.md` or `plan.md`: leave `audits/test-cost-2026-12/handoff-design.md` saying what you found and what should be folded into them. Never push to main and open no pull request. Never contact the real GGG API, and never run a bare `acq` or `acqd`. In a cloud container the gate needs a user who is not root: `audits/test-cost-2026-12/tools/as-dev.sh tools/gate.sh`, after `cargo install cargo-nextest --locked`.

End with a report in plain words, the answer first: the owner reads on a phone and is not a git expert. Say what was removed beside what was added, and whether the trial passed its stop rule.
```
