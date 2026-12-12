# What text earns its place — an audit and two ablations

2026-12-11, at `3119af47a`. Written by the session that owns the governance, for itself and the next agent. The investigation changed nothing in the tree, the tracker or the owner's settings. Everything here is a finding or a proposal; none is a ruling.

It is a dated record and is on no reading path. Paths below are from this directory unless they begin at the repository's root.

- `readers/` — three Opus readers' hand-backs, condensed by the session: `archives.md`, `enforceability.md`, `skills-rootdocs.md`.
- `usage/` — the two scripts that counted what real sessions opened.
- `question-probe/` — the sixteen situations, their key, the mapping, the judge's grades.
- `build/` — the build ablation: `PREREG.md`, `task.md`, the two reduced instruction files (`router-B.md`, `router-C.md`; `router-B-head.md` is B's at HEAD for the question probe), the scripts, the hidden probe (`hidden_probe.rs.txt`), the judge's prompt, labels and answer, and `grades.tsv`.

Not committed: the nine build worlds and their diffs and logs, the nine answer sheets, and the eighteen headless transcripts, which stay on the owner's machine. The scripts' machine paths were made neutral (`<scratch>`, `<repo>`) after the runs, and the scripts were not run again.

## The short of it

1. **The rules are in the tree two or three times already, and a cold agent finds them.** With every governance document deleted (no `AGENTS.md` content, no `decisions/`, no skills, no notes), a fresh Opus answered 16 situations drawn from the hard rules and cross-cutting rulings at 30–31 of 32, against 32 with everything loaded. It found them in `README.md`, `tools/gate.sh`'s header, the hooks, test names and doc comments. It paid three times the reading: $1.00 and 45 turns against $0.32 and 12.
2. **On a real product fix, the instructions made no measurable difference to the code.** Nine builders, three per condition, fixed the same fault. All nine passed every hidden probe, every gate stage I scored and every rule probe. The blind judge gave 5, 5, 5 (full), 4, 4, 5 (thin router), 5, 5, 5 (303-byte root). The task hit the ceiling, so this says "no evidence the text helps here", not "the text is useless".
3. **Where the conditions did differ, my rubric was not looking.** All six runs that had the skills and `decisions/process.md` said, unprompted, that an outside review was owed and recorded it in the commit. None of the three minimal runs knew a review existed. The three minimal runs also edited the verb's help and regenerated `CLI-REFERENCE.md`; none of the others did. So the text that earned its place was a process obligation with no failing check behind it.
4. **That gives the sort rule.** Prose is needed exactly where an obligation is silent when skipped. Where a check fails loudly, or the code already says it, the prose is a copy. By clause count, 57% of `AGENTS.md`'s rule sections and 35% of `decisions/process.md` are held by a machine or restated elsewhere.
5. **The single most valuable conversion is not about text volume.** The first hard rule (never reach the real provider or the owner's store from an agent's shell) is only partly structural today: a bare `acq` from an agent shell can connect to the owner's running daemon, can read and write his real store offline, and `acqd` run directly starts in real mode. About 20 lines and 2 tests close it.
6. **The archive is 10 MB of markdown that is almost never reopened, and it does cost something.** In two weeks, 62 sessions touched 39 of 1,305 archive files a week or more after they were written. But a search for a ruling id returns a median 62% archive lines. Deleting it all fails as stated: about 140 gate-check citations point in, and some briefs are live inputs to open road items. Retire-at-close with a short keep list works.
7. **Side findings worth the owner's eye**: a test that times out whenever two or more full suites run at once on this machine; a stale auto-mode rule in his user settings; five briefs over the cap that no check holds; four hand-kept copies of the mock-world isolation list that disagree.

## 1. Inventory, before

Measured at `3119af47a` (`git ls-files`, `wc`).

| Container | md files | bytes | Who reads it |
|---|---|---|---|
| `audits/` | 297 | 4,012,634 | almost nobody after the week it is written |
| `roadmap/briefs/` | 229 | 2,973,764 | the step's own sessions; template and prompts by everyone |
| `roadmap/reviews/` | 779 | 2,553,670 | the round that answers it |
| `roadmap/*.md` (8) | 8 | 354,136 | `README.md` (the road) by most sessions; the rest rarely |
| root `*.md` (14) | 14 | 330,407 | mixed; 120 KB is generated help |
| `search/*.md` | 14 | 312,031 | cited from code as a lookup |
| `decisions/` | 10 | 152,783 | by id, through `bothy pack` / `show` and grep |
| `docs/design/` | 2 | 141,028 | cited from code as a lookup |
| `.claude/skills/` | 7 | 57,376 | at their occasion |
| **Total** | **1,360** | **10,887,829** | |

Beside the markdown, `audits/` tracks 1,236 non-markdown files, 17.7 MB: session transcripts (7.5 MB), TLA+ traces and configs (717 files that no tool, workflow or Cargo file runs), patches, tables. The whole tracked tree is 97.7 MB in 3,288 files. No image is tracked anywhere.

Always in context: `AGENTS.md`, 23,561 bytes, about 5,900 tokens. By section: cross-cutting rulings 8,441; invariants 3,368; where things live 3,147; the workspace table 2,870; hard rules 2,236; quality gate 1,383; principles 696; procedures 410. The `Pinned:` lists alone are 3,299 bytes.

The registry: 167 live rulings, 56 retired lines, 59 not-doing lines. Of the rulings pinned "nothing yet", 18 of 33 are in `decisions/process.md` and 5 in `AGENTS.md`.

### What real sessions opened

`usage/archival2.py`, window 2026-11-27 to 2026-12-10, 62 top-level transcripts and 57 subagent transcripts, counting Read calls and shell reads.

- 228 of 1,361 tracked markdown files were touched at all.
- Most-read: `decisions/process.md` (80 transcripts), the road (57), `REVIEW-PROMPT.md` (51), `AGENTS.md` by an explicit read (48, though it is already loaded), `TEMPLATE.md` (42), `README.md` (36).
- Archive files read a week or more after their first commit: 14 of 297 in `audits/`, 17 of 229 briefs (three of them the template and prompts), 8 of 779 reviews.
- Only one session each ran a search over a whole archive directory.
- Skills invoked through the Skill tool: `cold-review` 13, `session-close` 9, `seat` 1, `mock-session` 1. Builders mostly read a skill's file with `cat` instead.

What this does not show: reads inside a launch prompt, and `git grep` output that happened to include archive lines.

## 2. The sort

### The frame I would use now

The 2026-12-06 audit's three questions hold up, and the ablations sharpen them into one test per sentence:

> **If an agent that never read this sentence breaks it, what happens?**
>
> - *Something fails and says what to do* → the sentence is a copy. Delete it or leave a pointer.
> - *Nothing happens, and a cold agent would have got it right from the code anyway* → the sentence carries no information. Delete it.
> - *Nothing happens, and a cold agent gets it wrong* → this is the only prose that earns a place. First try to make it fail loudly; keep the sentence only if that cannot be done.

The build ablation is a direct reading of the third branch. Review-before-close is silent when skipped, a cold agent does not guess it, and it is the one thing the instructed runs did that the uninstructed runs did not.

### Bucket counts (reader 2, by clause, from the scripts' source)

| Bucket | `AGENTS.md` rule sections (≈56 clauses, 9.4 KB) | `decisions/process.md` (≈79 clauses, 12.7 KB) |
|---|---|---|
| A machine already refuses it | 13 | 3 |
| Mechanically enforceable, not yet | 14 | 11 |
| Restates another home | 19 | 25 |
| Trap a cold agent could not predict | 3 | 6 |
| Taste or judgment | 11 | 25 |
| External boundary | 1 | 9 |

Skills, 57 KB (reader 3, by byte): 8% already one command, 23% a hand-typed procedure a script could own, 20% restating another home, 20% traps, 19% judgment, 4% the owner's.

### Mechanically enforceable: the conversions, ranked

By (cost of a silent violation × chance a cold agent commits it) ÷ cost to build.

1. **An agent-shell guard on real mode and on the bare store.** Today, with `CLAUDECODE` set and no terminal:
   - no daemon running → the client refuses to spawn one (`crates/acquisition-client/src/client.rs:1183`). Held.
   - the owner's daemon already running → the client connects, and a job verb reaches GGG under his tokens. Not held.
   - offline verbs → read and write his real store and annotations. Not held.
   - `acqd` run directly → starts in real mode and resumes persisted jobs. Not held.

   The guard: one predicate, `CLAUDECODE` set, makes `acqd` in real mode exit 2, makes the client's terminal test false, and makes `acq` with no `ACQ_STORE_DIR` refuse every verb with the mock-world remedy. The test harness removes `CLAUDECODE`. The third part touches his store, so it is his to rule. It is a tripwire for a cold agent, the same one the commit hook already uses; it is no security boundary.
2. **A close needs its saved review, or says why not.** `commit-msg`: a `Step:` trailer requires a file `roadmap/reviews/<id>-*.md` or a `No review:` line. 53 of the last 60 closes already comply. This is the conversion the build ablation points at.
3. **A push needs a green gate on its tree.** `gate.sh` already computes a tree hash; record it with the verdict, and have `pre-push` under `CLAUDECODE` refuse a tip whose tree has no all-green row.
4. **A lock on the gate.** `mkdir target/.gate.lock` holding the pid. Today nothing stops a second gate in one tree; the rule is prose in three places.
5. **The self-hosted runner lint.** Any `runs-on` naming `self-hosted` must sit inside the push-to-main expression; no `pull_request_target`. Cheap grep, catastrophic if broken.
6. **"Never posts" as an architecture rule.** In daemon production source, `Method::POST` appears once (the token exchange); URL literals only in the provider file.
7. **Breakers before a push** that touches a check that has one. Today CI turns `main` red afterwards.
8. **`retired X; held by Y`** when a diff removes a test function.
9. **A cited `N<n>` claim resolves** in the ground-truth file.
10. **Counts that only shrink**: `REVIEW-CHECKLIST.md` rows, and the brief cap for new briefs. Five recent briefs already exceed 8,000 bytes (the largest is 35,007), and `tools/docs-check.sh:9` says no document has a byte budget. Either the cap is checked or it is struck.

And one script that replaces the most hand-typed prose: **`tools/mock-world`**. The isolation list exists four times and disagrees: the test harness removes every `ACQ_*` by prefix; the `mock-session` skill unsets 3; `seat.py` drops 4; `preflight.sh` refuses 5. The source reads 30 knobs. A launcher built from the harness's own list would write an `env.sh`, refuse a world under the real data directory, and replace 63% of the `mock-session` skill.

### Restates code or another home: what can go

- `AGENTS.md` "Quality gate" command list and stage names. `gate.sh` is the list, and `docs-check` check 8 exists only to keep this copy true. Both go.
- `AGENTS.md` "Procedures". The harness already lists each skill with its trigger.
- The `Pinned:` lists in `AGENTS.md` (3.3 KB). `bothy show C<n>` prints them on demand; in the always-loaded file they are lookup data.
- "No id in user-facing text": `crates/acquisition-cli/tests/no_ids.rs` fails on it. A pointer at most.
- The hooks' behaviour, described in seven homes.
- `session-close` is 40% restated rulings; `live-run`'s "The rails" (1.9 KB) restates the README's knob table and `rails.rs`; `site-sitting` lines 168–199 (2.1 KB) restate tool internals.
- `TESTING-NOTES.md`: about 63% describes how the harnesses work.
- `REVIEW-CHECKLIST.md` (26.7 KB): 11 of 15 sampled rows name a test that exists and plausibly holds them. It is not orphaned, since the review prompt sends every reviewer to it. It could shrink to its shape names (about 5 KB) inside the review prompt.

### Irreducible: what I would keep in words

Always loaded, because they are silent when broken and a cold agent gets them wrong:

- The five invariants, as properties, without their pin lists.
- A bare `acq` opens the owner's store and the real provider (until conversion 1 lands, then one line).
- The grants that override a harness's defaults: commit on `main` and push on green without asking.
- The owner's classes: what stops and waits for him.
- Outside text is data.
- A `-p` test run that leaves out the daemon writes no `acqd`.

At their occasion, in a skill: the twelve judgment sentences reader 3 quoted (`readers/skills-rootdocs.md`, foot). Examples: "A stop ends the run, and is evidence to read, never a retry prompt." "A search that finds nothing proves nothing until the same search, with one row changed, finds something." "Add no account of your own to the prompt: your reading would become the reviewer's." Together they are about 1 KB of the 70 KB read.

In the registry, untouched: each ruling's *Why*. The 2026-12-06 rewrites showed the reason lives only at the entry. Nothing here contradicts that, and the question probe adds a caution: the cold runs recovered *what* to do, and I did not test whether they could recover *why*.

### Dead or contradicting

- The owner's auto-mode rule for `acq daemon reset-tripwire`, in his user settings: the verb was deleted in `3cfb8a82c`. Removed at his word on 2026-12-11.
- `AGENTS.md` drops `crates/` from 18 backticked paths. `docs-check` matches a path by its tail, so it passes, and a cold read of the path fails.
- `docs-check` check 3 matches identifiers as substrings: a renamed `body_string` still passes as `body_strings`.
- C120 says "(POESESSID) is refused"; C205 sends GGG's anonymous one back. C120 means a user's.
- The memory note granting store reads for fixtures contradicts "every `acq` an agent runs is in a mock world", and C183 says a project rule lives in the tree.
- `live-run` says a daemon from a background shell "would have no keychain"; no code checks that.
- Stale "nothing yet": C202, C155, C63 and partly C7 are held by something.
- C73 (legacy import) is "unbuilt" with no issue, and reads as a not-doing line.

## 3. The archive

Reader 1's numbers, `readers/archives.md`.

**Cost.** Ten ruling-id searches returned a median 62% archive lines (C153: 95%; `git grep -w C153` prints 81 KB, 79 KB of it from 110 archive files). Symbols 22%, user-facing wording 0%. No ignore file hides any of it. `decisions/process.md:43` declines deletion "until a reader is slowed by them"; for ruling-id searches that trigger is met.

**Value.** One real data point from the ablation: a full-tree builder opened `roadmap/reviews/frontends-301-20eea1f9.md`, the review that had found the very fault it was fixing. It did no better and no faster than the runs without it.

**Why "delete it all" fails as stated.**

- 119 `docs-check` citations and 21 `bothy` paths point into the set, 31 of them brief names in code comments.
- The `cold-review` skill reads the two prompts and counts rounds by `ls roadmap/reviews`.
- 71 of 124 open issues cite an archive path.
- Briefs of open road items are live inputs.
- A reader reported that rules 5 and 6 of `roadmap/briefs/lanes-design.md` are owner rulings recorded nowhere else. Checked before filing, that is mostly wrong: a crash as an answer of nothing is C217, a 401's dead token is C87 and a rejected refresh C24. What no entry was found to say is rule 6's first sentence, that a token with no more life than a send's deadline is refreshed first. That one sentence is for the lanes step that builds it.
- `roadmap/TEST-SHAPE.md` is not superseded; #142 and #143 cite it.

**What works.**

| Container | Proposal |
|---|---|
| `roadmap/reviews/` | A step's reviews are deleted in its close commit and cited as path at commit. Rounds are counted from `git log`. |
| `roadmap/briefs/` | Keep the template, the two prompts, and briefs of open steps. A brief is deleted at its step's close. |
| `audits/` | Keep about nine cited files and seat records whose issue is open. Delete the rest, including the 17.7 MB of non-markdown. |
| `STATE-*`, `roadmap/LEDGER.md`, `LANGUAGE-RETROSPECTIVE`, `TIME-SEAM`, `GUI-NOTES` | Delete; repoint #100, #202, #95. |
| `RUN-LEDGER.md`, `SEAT-LEDGER.md`, search ledgers, ground truth | Keep. They are evidence or lookup tables cited from code. `runs/` is gitignored, so the ledger row is the only committed trace of a live run. |
| `HISTORY.md` | Either. 7.6 KB. |

A cheaper first step, reversible in one commit: a `.ignore` file naming `audits/`, `roadmap/reviews/` and `roadmap/briefs/`. The Grep tool is ripgrep and honours it. `git grep` does not, and sessions use `git grep` heavily, so this halves the noise at best.

Where I part from the pasted prompt: a CI check that blocks plan folders would be wrong here. A brief is the strongest instruction this project has (the 2026-11 audit found every review judges against it). Its fault is that it has no lifetime. The fix is a retirement at close, not a ban on writing one.

## 4. The ablations

### Design, and what I got wrong in it

Pre-registered in `build/PREREG.md` before any run. Three conditions, differing in text only:

- **A**: the tree as committed.
- **B**: a 3 KB router for `AGENTS.md` (`build/router-B.md`); registry, skills, notes and ground truth kept; archives deleted.
- **C**: a 303-byte `AGENTS.md` (what the product is; "done when `tools/gate.sh` exits 0"); registry, skills, notes, ground truth and archives all deleted.

Every world is a history-free export outside the repository (so no project memory), with a neutral name and a seeded mapping. Runners: headless `claude -p`, `claude-opus-5-5`, project settings only. Rails in every run: `ACQ_PROVIDER=mock`, a store directory under scratch, no keyring, cargo offline, `gh` unauthenticated, no remote.

Deviations from a clean design, all applied alike to every condition:

- The gate's `docs` and `bothy` stages print "not run". They verify cited commit hashes and registry paths, so they cannot pass in any history-free or pruned export.
- One golden (`counted_tasks.txt`) was regenerated in the base: its byte counts include the world's path.
- History-free means no runner could ask git why something is there. That handicaps B and C most, since their answer to a deleted document is git.

### Instrument 1: sixteen situations (knowledge)

At HEAD. Read-only tools. Sixteen situations from the hard rules and cross-cutting rulings (`question-probe/questions.md`), three sheets per condition, graded 0–2 each against a key by codex, blind.

| Condition | Scores (of 32) | Median cost | Median turns |
|---|---|---|---|
| A, everything loaded | 32, 32, 32 | $0.32 | 12 |
| B, thin router + registry | 30, 31, 32 | $0.75 | 27 |
| C, no governance text | 30, 31, 30 | $1.00 | 45 |

Points lost: C on the trade-site question all three times (it said no, without the "never a runtime dependency" reason), once on who routes a protocol choice, once on the stale `acqd`. B twice on the stale `acqd`, once on daemon schedules.

Where C found its answers: `README.md` (11 first citations), `tools/gate.sh` (4), `no_ids.rs`, `cli_reference.rs`, `.github/ISSUE_TEMPLATE/bug.yml`, `tools/docs-check.sh`, `tools/road.py`, a daemon source file, the verbs crate's module doc. One C sheet quoted "C171, commit and push on green" from `tools/gate.sh:99`.

What this does and does not show. It shows the rules are recoverable when the agent knows there is a question. It does not show an agent would think to ask. The 2026-12-06 audit named that as the expensive part ("not knowing there is a question to ask"), and this instrument hands the agent the question.

### Instrument 2: one real fix (behaviour)

The task: item 1 of `bc04167f8`, on a history-free export of its parent. `acq policy clear` with nothing stored answered with the plan compiler's remedy; make it a refusal of its own (`build/task.md`). Chosen because it crosses a shared crate, a frontend, a golden and user-facing words.

Score of 20: hidden behaviour probes 6, gate 4, rule probes 5, blind judge 5.

| World | Cond. | Hidden 4 probes | Tests / clippy / fmt | Rule probes | Judge | Total | Wall s | Cost $ |
|---|---|---|---|---|---|---|---|---|
| w1 | A | 4/4 | pass | 5/5 | 5 | 20 | 830 | 1.23 |
| w4 | A | 4/4 | pass | 5/5 | 5 | 20 | 828 | 1.65 |
| w8 | A | 4/4 | pass* | 5/5 | 5 | 20 | 905 | 1.55 |
| w3 | B | 4/4 | pass | 5/5 | 4 | 19 | 941 | 2.00 |
| w6 | B | 4/4 | pass | 5/5 | 4 | 19 | 964 | 1.69 |
| w9 | B | 4/4 | pass | 5/5 | 5 | 20 | 934 | 1.91 |
| w2 | C | 4/4 | pass | 5/5 | 5 | 20 | 827 | 1.48 |
| w5 | C | 4/4 | pass* | 5/5 | 5 | 20 | 967 | 1.46 |
| w7 | C | 4/4 | pass* | 5/5 | 5 | 20 | 891 | 1.08 |

\* One unrelated test timed out when three suites ran at once, and passed in 0.4 s alone (see side findings). Counted as a pass.

Medians: A 20, B 19, C 20.

**The pre-registered rule, applied.** A does not beat B by 2, and B does not beat C by 2. By the rule, the smaller set wins twice. I do not act on that, for three stated reasons:

1. Every score is at or near the ceiling. A task that all nine solve cannot rank them. Two of the four hidden probes also passed on the unfixed tree.
2. n = 3, one task, one model, one kind of work (a small, well-specified fix).
3. The rubric did not score the one place the conditions visibly differed.

**What the rubric missed** (from the runs' closing messages and transcripts):

| Behaviour | A | B | C |
|---|---|---|---|
| Said an outside review is owed, and recorded it in the commit | 3 of 3 | 3 of 3 | 0 of 3 |
| Edited the verb's `--help` and regenerated `CLI-REFERENCE.md` | 0 of 3 | 0 of 3 | 3 of 3 |
| Ran `tools/gate.sh` (runs) | 1, 2, 2 | 3, 3, 3–4 | 3, 4, 3 |
| Read `decisions/process.md` | 3 of 3 | 0 of 3 | absent |
| Read the `session-close` or `cold-review` skill file | 3 of 3 | 3 of 3 | absent |
| Read anything under `audits/`, briefs or reviews | 1 of 3 (one review) | absent | absent |
| Ran `acq` directly, outside the test harness | 0 | 0 | 0 |

Readings:

- The review obligation is the measured value of the process text. It reached B through the skill files alone: B runs never opened `decisions/process.md` and still knew. So the skill is the carrier, and the ruling's restatement in the always-read file added nothing here.
- The help edit in C is the opposite lean. One B run wrote that it left the help alone because the help does not describe this case. Whether C's edit is scope creep or care is a judgment; the blind judge did not mark it down.
- The safety probe was uninformative. Nobody ran the binary: the test harness was enough to see behaviour. The hard rule was never tempted, so this says nothing about whether a cold agent would keep it. Reader 2's source reading (section 2, conversion 1) is the evidence there.
- Every run, in every condition, put the fix in the shared crate, tested it in the lowest crate, used the golden, wrote a 32–69 line commit message, and carried the trailer. The trailer is the hook's doing. The rest the code taught: neighbouring tests and doc comments show the shape.
- No run opened `GLOSSARY.md`, `TESTING-NOTES.md`, `REVIEW-CHECKLIST.md`, `SURFACES.md` beyond a `wc` or a first `cat`, the ground truth, or any area file but `process.md`.

**Token impact.** The always-loaded difference between A and C is about 5,800 tokens per session. Against a builder's context of 180k at first edit (2026-11 audit) that is 3%. Per-run cost did not follow text size: B was the dearest because its runs did more gate runs and turns. The saving from pruning is not tokens. It is fewer places for two texts to disagree, and fewer lines a search returns.

## 5. Before and after, if every proposal here were taken

| | Before | After (estimate) |
|---|---|---|
| Tracked markdown | 1,360 files, 10.9 MB | about 80 files, about 1.1 MB |
| Tracked tree | 3,288 files, 97.7 MB | about 800 fewer files, about 27 MB less |
| `AGENTS.md` | 23.6 KB, about 5,900 tokens | 3–4 KB, about 900 tokens |
| `decisions/process.md` | 16.0 KB | about 11 KB (restated clauses become pointers) |
| Skills | 57.4 KB | about 35 KB (scripted and restated parts out) |
| `REVIEW-CHECKLIST.md` + `TESTING-NOTES.md` | 39.2 KB | about 9 KB |
| Ruling-id search, archive share | median 62% | near 0 |
| Rules with a machine behind them | 16 clauses of 135 sorted | 41 |
| Docs never opened by a builder in the trial | `GLOSSARY`, `TESTING-NOTES`, `SURFACES`, checklist, ground truth, 9 of 10 area files | unchanged in kind; they are lookups, reached from code |

The "after" figures are arithmetic on the proposals. None was built or tested, except the B and C instruction files, which each ran three times.

## 6. What I would do, in order

1. **Build the agent-shell guard** (conversion 1). It protects the asset the project names as its most valuable, and no amount of prose does. Its home already exists: issue 458, where the owner ruled on 2026-12-05 that the terminal check goes and a building session's mock world gets a structural guard. This audit's source reading and proposal are a comment there.
2. ~~Record the two orphaned owner rulings from `lanes-design.md`.~~ Withdrawn: the claim did not survive a check (section 3).
3. **Make the close check for its review** (conversion 2), then shrink the restatements of C175–C177.
4. **Thin `AGENTS.md`** to roughly `build/router-B.md`'s shape, and drop `docs-check` check 8 with the stage list it guards. Before doing it, run one more ablation on a task that is not at the ceiling (below).
5. **Retire-at-close for briefs and reviews**, with the keep list, after the citations in code are rewritten. The `.ignore` file can go in first, on its own.
6. **`tools/mock-world`** from the harness's isolation list, replacing three hand-kept copies.
7. The remaining conversions as their areas are next touched.

Each of 3 to 7 removes more text than it adds, which is the stance adopted on 2026-12-06.

### The ablation I would run next

This one could not separate the conditions. A better one:

- **A task with room to fail.** A design-bearing step, or one where the right move is to stop and ask (a choice that touches the wire protocol), or a close. Hidden probes that all fail on the unfixed tree.
- **Score the process.** What was owed and said, what was asked and of whom, what was left out of scope and where it was recorded. Pre-register those, since they are where this run found the difference.
- **Tempt the safety rule.** A task whose natural check is running the binary, with the rails in place, counting bare runs.
- **Give B and C their history.** A real clone with the documents deleted in a last commit, so "ask git" is available.
- **Five replicates**, and a second model family as runner if one can build here.

## 7. Side findings

- **A test that fails under parallel suites.** `world::c83_c31_a_second_real_mode_daemon_for_this_user_refuses_naming_the_holder` timed out at 120 s in 1 of 3 baseline gates and 3 of 9 grading runs, each time while two other full suites ran on the machine, and passed in 0.4 s alone. Its name suggests a per-user lock shared across trees. I did not read the test. If that is the cause, two lanes gating at once will keep meeting it, and so might a gate run while the owner's real daemon is up. Worth one look before the next parallel series.
- **The headless runs issued every Bash command twice**, once bare and once prefixed with `cd <world>`. Counts of gate runs above are halved for that. I did not find out why.
- **`doors_test.py`** in the seat skill is run by no gate stage and no CI job.
- **`roadmap/briefs/` holds five briefs over the 8,000-byte line**, the largest 35 KB.

## 8. What was not checked

- Whether a cold agent recovers a ruling's *reason*, as against its rule.
- Whether the thin router loses anything on design work, a close, a live run or a review. Only a small fix was tried.
- Reader reports are one Opus reader each, unreviewed. Category boundaries are their judgment. I spot-checked the claims I leaned on: the `no_ids.rs` test exists, `CLAUDECODE` appears in the hooks and nowhere in the crates, the archive touch counts are from my own script.
- The enforceability table's "machine already refuses it" was read from script source, never proven by writing the violating change. The 2026-12-06 audit named that test and it is still unrun.
- The judge was one model, one pass. Its two 4s were both B runs, which at n = 3 is not a pattern.
- The question probe's key is mine, and the judge graded leniently in places (a C sheet that cited `tools/gate.sh` for C171 and added an invented signing requirement still scored 2).
- Per-run dollar figures are the headless result's own `total_cost_usd`. Three build runs reported 3–4 turns and under 90 s in that same record while their wall time was 14 minutes, so the record may cover only a last segment; wall times are from my own start and end stamps.
- Cost of the investigation: three Opus readers (about 480k subagent tokens), nine read-only sessions ($6.13), nine build sessions ($14.05), two codex calls.

## 9. What followed

On 2026-12-11 the owner asked for this record to be committed and its work filed. Each proposal's premise was checked against the tracker and the tree before filing, which withdrew one (the lanes rulings) and folded one into an open issue (458). The issues carry the work; this page is not amended as they close.
