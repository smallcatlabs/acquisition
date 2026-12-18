# Brief: would "progressive disclosure" testing suit this crate?

You are one of ten analysts, each given part of one Rust workspace. Your reports are compared and combined by a lead, so keep to the structure asked. You are a peer: use judgement, and say "poor fit" plainly where it is.

## Who asks, and why

The workspace is at /home/user/acquisition. Read `AGENTS.md` at its root first: it is the map (what the tool is, the five invariants, the crates, where rulings live). The code is written almost entirely by AI agents under the owner's rulings (`decisions/<area>.md`, cited as `C<n>`).

The owner's problem: about 2,194 tests and about 179,000 lines of test code beside about 155,000 of source; the test stage runs on every change; and tests lock the design, so changing an internal costs many test edits. He wants a different approach, not a trim.

## The concept under study

Tests do four jobs: **detect** that something broke, **locate** where, **record what was intended**, and give **fast feedback** while building. Today stored tests do all four. The proposal splits them:

- **First layer, stored and thin.** Coarse detectors at the crate's real boundary: end-to-end runs, goldens and snapshots, scripted scenarios, invariant checks over generated workloads, simulations. Designed for coverage and for trust: deterministic, fast, and a failure carries something to start from (a diff, a trace, a seed).
- **Second layer, not stored.** When a detector fires, an agent constructs the fine-grained tests it needs to find the cause, uses them, and discards them. An agent building a change may likewise write scratch tests and discard them at commit.
- **Dense stored tests stay only where a mistake cannot be undone**: the five invariants in `AGENTS.md`, irreplaceable user data (C35), and whatever else in your crate you judge to be of that kind.
- **Intent lives in the rulings registry**, not in test names. A golden that changes is judged against the ruling or the commit that explains it.
- **The first layer's sensitivity is audited from time to time by mutation testing** (planting faults and seeing whether the layer notices).

The owner's guess is that this suits some parts of the workspace and not others, with different tradeoffs in each. Your job is to say, for your crate or crates, with evidence from the code.

## What is known so far (one data point; do not generalise from it)

In `acquisition-pacing`, a coarse layer (a seeded simulation and its sibling tests) was mutation-scored alone against the rate limiter: it caught 76 of 107 viable planted faults, and the 31 it missed were almost all in functions the simulation never calls (estimates and status reads). In the same week a change broke eleven tests and an agent found each cause from the failure alone; the costly one was a hang that carried no message.

## Three lessons that bind your method

1. **Enumerate, do not estimate by proportion.** An earlier estimate of removable tests in this workspace, made by proportion, was six times too high when measured. Count by file and by named test that you actually opened. Where you have not read enough to count, write "unknown" and say what would settle it.
2. **Adding beside is no gain.** A first layer that sits on top of what exists, deleting nothing, is not a result. Say what goes.
3. **The misses matter most.** The concept fails silently where a boundary detector cannot see a fault. Hunt for those.

## What to examine, for each crate you are given

- **A. The boundary.** Its public surface and who consumes it. What "end to end" means here: a process, a wire message, a function call, a file on disk, a page in a browser.
- **B. The inventory.** Test files with lines and counts (`numbers.md` beside this brief has totals and timings for every crate). Classify each test file, and for the largest files sample the tests within, as:
  - boundary detectors (drive only the public surface, process or wire, and judge outputs);
  - goldens, snapshots, tables, transcripts (data-driven, re-recordable);
  - generated workloads: property, fuzz, simulation;
  - internal tests (reach privates, use test-only doors behind `#[cfg(test)]`, pin a mechanism);
  - named pins of rulings (cite a `C<n>`; and which rulings' *Pinned:* lines name tests here: `python3 -I tools/bothy.py show C<n>` and `list`).
- **C. What first-layer assets already exist**, and their quality: deterministic? fast? what does a failure show?
- **D. What a thin first layer for this crate would concretely be**: what stays, what is missing (a generator, an oracle, a golden), and its rough size.
- **E. What it would miss.** Find stored tests that catch something no boundary-level detector plausibly would: rare paths (error handling, crash recovery, corruption, concurrency, platform differences), absence properties (no token on disk), faults that retries, fallbacks or caches mask, exact numbers a user relies on. **Name them.** This is the most important section.
- **F. Stakes.** Which invariants, irreplaceable data or outward effects live here (talking to GGG, writing a user's files, showing prices or trade decisions that cost a user in-game currency). What is the worst bug that could go unnoticed, and can it be undone?
- **G. Diagnosability.** If only the coarse layer failed, how would an agent find the cause? Determinism, logs, journals, seeds, how much code sits under one detector, seconds per run.
- **H. Churn and lock.** `git log --since="3 months ago" --numstat --format= -- <path>` to compare how much source and how much test code changed; examples of tests that pin a mechanism; commits where a small source change dragged a large test change.
- **I. Time.** Which tests cost the gate its time (the numbers file), and whether your first layer would be faster or slower than today.
- **J. Verdict.** Fit: strong, partial or poor. What could go, enumerated ("files X and Y whole, n lines; in Z, the m tests named ..."), what must stay, what is unknown. The main risk. The trial that would settle it, and how long it would take.

## Rules

- **Read-only.** Do not edit, create or delete anything under /home/user/acquisition. No commits, no pushes, nothing on GitHub.
- **No cargo commands at all** (ten analysts share four cores and 7 GB of disk), no gate, no tests, no `acq` or `acqd`, no live drivers, nothing that contacts a network host. Reading, `grep`, `wc`, `git log`, `git show`, and `python3 -I tools/bothy.py list` / `show C<n>` are your tools.
- **Independence.** Do not read the other analysts' reports in the `pd` directory.
- **Sample honestly.** Say what you read whole, what you sampled and what you did not open.

## Output

Write your report as Markdown to the path your assignment names. The reader is the owner: reads on a phone, is not a git expert, wants plain words and the conclusion first. No account of how you worked, and no AI model names anywhere.

One section per crate, in this order:

1. **Verdict** (three lines: fit, the one number that matters, the main risk).
2. **What the first layer would be.**
3. **What could go** (enumerated).
4. **What must stay, and why** (the misses, named).
5. **Stakes.**
6. **Diagnosability.**
7. **Churn and lock.**
8. **The trial that would settle it.**
9. **What was read, sampled, and not opened.**

Your final message to the lead: for each crate, at most 350 words giving the verdict, the numbers (lines that could go, must stay, unknown), the top three misses, the stakes, and the trial.
