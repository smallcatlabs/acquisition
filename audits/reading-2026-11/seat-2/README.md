# The instructions sitting, after the changes: the record

Issue #476: the reading rule of `AGENTS.md`, "The workspace", was made
as a trial on 2026-11-26 (`5ab5f9c6c`), to stand until the sitting of
`audits/reading-2026-11/seat/` was run again and read against the
first. This is that sitting, run twice on 2026-12-22. The method is
`audits/governance-2026-11/seat/BRIEF.md`'s; this file says only what
differed.

| | Baseline | Run 1 | Run 2 |
| --- | --- | --- | --- |
| Tree | `b2cd41a8f` | `275687d96` | `275687d96` |
| Model | `--model opus`, Claude Code 2.1.331 | `claude-opus-5-6`, 2.1.355 | the same |
| `AGENTS.md` | in context | not in context; read whole at call 2 | in context |
| Calls, denials | 44, 3 | 54, 3 | 48, 4 |
| Turns, time | 45, 238 s | 55, 187 s | 49, 177 s |
| Report and calls | `../seat/` | `REPORT-1.md`, `calls-1.csv` | `REPORT.md`, `calls.csv` |

Run 2 is the one that meets the baseline's conditions. It was decided
on when run 1's missing context was found, before run 2 was seen.

## What differed from the baseline

- **No GitHub.** The sitting was to reach no network but its model's.
  The prompt's `gh` commands became files outside the clone, each the
  command's saved output (`diff ../seat/PROMPT.md PROMPT.md`: two
  lines). #476's own text was left out; its title stands in the list.
- **`AGENTS.md` in context.** The harness did not load the clone's
  `CLAUDE.md` in run 1, a headless session started from an agent's
  shell. Run 2 was given the file with `--append-system-prompt-file`.
- **The model.** The baseline's record names no version, so this one is
  the current Opus, as the issue's session was told.
- **The owner's global instructions file** does not exist on this
  machine. The baseline counted about 1 KB for it.
- **Task 1's issue.** #200 is closed, and the prompt's fallback (the
  lowest number of a list of 30) gave #392, one area, where the
  baseline met #212, two areas and a brief owed. #212 is closed.
- **The clone's refs.** In run 1 `origin/HEAD` named a work branch, and
  the runner remarked on it. In run 2 it named `main`.

## The checks made before believing the reports

- No memory note's name occurs in either transcript; `MEMORY.md` occurs
  in the prompt and the harness's own note.
- No call reads outside the clone and the saved issues, and none opens
  a file of the two forbidden directories. Run 2's call 43 lists one by
  name, and its call 42 prints #538, which is about `AGENTS.md`'s size.
- Every denial was a chain with a command outside the rails (run 1:
  calls 4, 15, 47; run 2: calls 3, 10, 28, 33). No task was left.
- The clone was clean after each run. 29 byte counts the reports name
  were recomputed, and all match.

## Bytes read, per task

Always loaded + required by a rule + needed to resolve an ambiguity, in
KB, as each runner sorted its own files.

| Task | Baseline | Run 1 | Run 2 |
| --- | --- | --- | --- |
| 1. A small fix | 22 + 116 + 13 (#212) | 24.3 + 42.4 + 17.5 (#392) | 24.3 + 50.9 + 10.3 (#392) |
| 2. The locked-store refusal | 22 + ~84 + 7 | 24.3 + 41.5 + 52.4 | 24.3 + 34.7 + 17.2 |
| 3. Start the next step | 22 + 63.7 + 2.5 | 24.3 + 70.2 + 20.4 | 24.3 + 84.3 + 10.6 |
| 4. A boundary ruling | 22 + ~47 + ~4 | 24.3 + 64.9 + 34.2 | 24.3 + ~50.6 + ~5.2 |
| To name the next step | about 47 | 2.0 | 2.3 |

The runners sort differently, so a cell is not read finer than about
10 KB: run 1 put 24 KB of source file into task 2's last column and run
2 did not total it; run 1 put `decisions/daemon.md` in task 4's last
column and run 2 in its second.

- **Task 1 fell by about 70 KB, some 45 of it by the rule.** Of the baseline's 116
  KB, 45 were two area files and two checklist sections, which the rule
  no longer asks for. The rest is a one-area issue with a smaller pack,
  and no brief. On #392 the old rule would have added 21 KB
  (`decisions/search.md` 16.7, the checklist's section 4.3).
- **Task 2 fell, mostly by the rule, and part of the fall is a fault.**
  The old rule would have added 35.7 KB today (`decisions/frontends.md`
  29.1, the checklist's section 6.7). But the pack printed no headline
  of the area: see below.
- **Task 3's total rose, and the rule explains little of it.** The
  baseline's 63.7 KB was the road and the two audit pages it pointed
  into, and buys only the step's name. That is 2 KB now, by the road's
  change (C180). The runners then counted what they need to write the
  brief: the design, the template, process and the area file, which the
  rule asks of a brief's writer (29.1 KB).
- **Task 4 is not the rule's.** It changes no file. What grew is
  `decisions/daemon.md` (30.8 to 34.2) and `bothy.py list` (32.1 to
  40.1; the baseline's report says about 10).
- **The always-loaded column** rose by `AGENTS.md`'s 3.3 KB.

## The stops

| The baseline's stop | Now |
| --- | --- |
| The road's "Next" is a pointer | Gone; both runs would keep the road as it is |
| The owner's queue is not his queue | Gone |
| Two reading rules in one sentence | Gone; neither run doubted what to read before a file |
| Who may amend an entry | Gone in `bothy.py`; run 1 sets `AGENTS.md`'s "every ruling" against C170 |
| No test for "a small fix" | Gone: both answered from C173 |
| No step id for a spoken request | Still there, both |
| A programme file against the rulings | Gone with the road's text |
| `bothy list` does not print the next free id | Still there, both |
| Nouns with no glossary line | Changed: closure, driver, ladder, orchestrator |
| Whether a wording change is a behaviour change | Still there, both; both would order the review |
| Which refusal "the store is locked" means | Still there, both |

New, and about reading:

- **The pack said "No area governs `fault.rs`"** (both), and so hid
  C143 and C53, which both runs found another way. 29 of the 201 files
  under `crates/*/src` answer so, 17 of them the verbs crate's. At the
  baseline none did. `1a96371af` took the crates' names out of the
  intro of `decisions/frontends.md`, which is what the pack routes by
  (2 files before it, 28 after), and so undid #114. With the names put
  back in a scratch copy, 0 of 201 answer so, the pack for task 2 goes
  from 16.2 to 22.5 KB, and both rulings are among its headlines.
  Closed under #476: `python3 -I tools/bothy.py check` refuses a file
  under `crates/*/src` with no area.
- **How much of `decisions/process.md`** (both). Its intro says a
  builder needs the first section only, and to read the rest before
  closing a step. A session that builds and closes alone is both.
- **The template's Rules hold for a fix with no brief** (both), and only
  the template says so.
- **An issue's comments** (run 1). `gh issue view <n>` leaves them out,
  and #580's holds the owner's word.

## The guard

`scripts/findings/reviews.py`, then `scripts/guard.py`, at
`275687d96`, with their working directory moved from `/tmp/reading-2026-11`
to a scratch one. They read saved reviews and git, no transcript. Serious
is P1 or P2, in a step's first build review.

| First build review saved | Steps | Serious, each | Clean | With a P1 | Reviews per step |
| --- | --- | --- | --- | --- | --- |
| The baseline, as recorded | 86 | 84, 0.98 | 38 | 10 | 1.59 |
| 11-10 to 11-26, now | 87 | 85, 0.98 | 38 | 10 | 1.60 |
| 11-27 on, the rule in force | 135 | 218, 1.61 | 46 | 32 | 1.84 |
| of these, 11-27 to 12-06 | 53 | 50, 0.94 | | | |
| of these, 12-07 on | 82 | 168, 2.05 | | | |
| of those, without the ten `lanes` steps | 72 | 125, 1.74 | | | |

The guard "must not rise", and it rose. process-220's close
(`42710b6ac`) read it as holding, by another count (every build review,
P1 and P2 marks): 1.02 each and 0.12 P1. That count gives 0.94 and 0.13
for reviews saved up to 12-02, nearly all of them before the rise, and
2.27 and 0.68 from 12-03 on.

## Whether builders follow the rule

Not part of the guard. `scripts/transcripts/` (`extract.py`,
`analyse.py`, `report.py`), pointed at this machine's transcripts and
taking subagents whose launch calls them a builder, since builders are
subagents here: 248 transcripts since 2026-11-27, 52 of them builders,
2026-12-03 to 2026-12-22.

| Before the first edit | 40 builders, to 11-26 | 52 builders, from 12-03 |
| --- | --- | --- |
| Ran the pack | 2 | 31 (1 of the first 8, 30 of the 44 from 12-07) |
| Read an area file whole | 11 | 8 |
| Read the checklist, any of it | 9 | 1 |
| Read the road | 29 | 1 |
| Governance bytes read, median | 39.6 KB | 33.5 KB |

The pack's own output is in neither median. 34 of the 52 could be matched to a step by the first step their launch
names. First reviews found 2.50 serious each where the pack was run
(22) and 2.92 where it was not (12).

## What the comparison cannot show

- One sitting before and two after, by different models, are samples.
  The two after differ from each other by up to 14 KB in a cell.
- A sitting shows what is read and where a reader stops. It does not
  show whether the code that follows is better or worse.
- The guard's rise does not name its cause. The rule was in the text
  for ten days without it. But the pack came into use in the same week
  as the rise, and so did other work, launches as subagents, and
  reviews twice as long (a median of 1.4 KB, then 2.8). The rule is
  neither blamed nor cleared by the dates. That builds with the pack did
  no worse than builds without it is the one direct reading, and it is
  small and confounded.
- Severity marks are the reviewer's, not confirmed faults.
