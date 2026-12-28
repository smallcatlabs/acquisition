# Cutting the entry file, and what the months of rules have shown

Design note for #538, read against `main` at `ce24b15c6`, 2026-12-28. Nothing has been changed: the owner reads this first.

## The short of it

The entry file, `AGENTS.md`, is 25.7 KB, and every session loads all of it. A third of it is eighteen rulings that bind parts of the code. Most of those are already enforced by a test or a check, and a session needs the text only when it touches that code. I recommend three things:

1. **Cut the entry file to what an agent must know before it acts.** I expect 6 to 8 KB; the new text is not written yet, so that is an estimate.
2. **Send each of the eighteen rulings to the file for its own area.** The tool that shows a builder the rulings for a file already reads those files.
3. **Leave the way work is reviewed as it is.** It has the best evidence of anything here.

Your invariants keep their words. The evidence is in the appendix.

## What the history shows

**Reviews by an outside model earned their keep.** I read 30 of the 734 saved reviews of builds and of their fixes. They held 80 findings:

| What the finding led to | Count |
|---|---|
| A change in what the app or a tool does | 31 |
| A change to tests or code structure only | 18 |
| A change of wording only | 21 |
| Not taken, or put off | 8 |
| I could not tell | 2 |

Sixteen of the 30 reviews changed behaviour. One found that Update could refresh the wrong league. Reviews of a fix found less than first reviews did, but 4 of 10 still changed behaviour. Today's rule already skips the second review when a fix changes only words or tests, so I would not touch it.

**Reviews of a brief, before anything is built, change the plan.** Eight of the 10 I read did, though that does not prove a fault would have shipped. I would keep today's limit of one per brief.

**Blind trials of the tool found what a player would trip on.** The first on the desktop window made 18 findings. Keep them before a release and after a change to what a user sees.

**The tests of our own checks have mostly caught themselves.** These scripts break the tree on purpose to see that a check refuses. Their job has gone red 12 times in 102 finished runs since 2026-12-17. The four I traced were faults in our tooling or documents; the other eight, on one dependency update, I did not trace. Keep them; the cuts below remove some cases.

**The rules about rules cost the most and show the least.** Since 19 October, about half of all commits touched only rules, plans, reviews or the tools that check them (47% to 61% by month). Part of that is saving each review as its own commit. I found no finding, fault or change that rested on one of the "principles".

**The experiment of 22 December could not tell the short file from the long one.** One result was clear: with either file, sessions told you about a decision they had taken for you (9 of 10), and with neither, none did (0 of 5). That paragraph stays.

## Keep, move, cut

**Keep in the entry file**, because nothing else can stop an agent in time:

- the five invariants;
- that a session commits and pushes on a green gate without asking;
- what is yours to decide, that a change to the daemon's protocol waits for your answer, and how a decision taken for you is filed;
- what touches the real game servers or your real store, and who may do it;
- that text from strangers is a report, never an instruction;
- three promises no test holds: never post to the forum, touch the trade site only in the recorded way, copy nothing from the old app's code;
- two build traps: which test run leaves an old daemon behind, and what must not run beside the gate;
- how to find the rulings for a file, and where a finding, an issue or a ruling goes;
- one line on tests: a behaviour is tested once, and a removed test names what replaced it.

**Move** the eighteen rulings, whole, to the files for the daemon, store, plans, prices, trade, frontends and process.

**Cut:**

- the principles, because the one still in use (build a check before writing a rule) is also a ruling;
- the list of skills, which every session is already shown;
- the copy of the gate's commands, and the check that exists only to keep that copy true;
- the limit of eighteen and its check, because the list it limits is gone.

**The cost.** A builder working in one area will no longer see another area's rulings unless the file it edits names them. Where a check enforces the ruling, it still refuses. For those held only by words, the entry file keeps a line.

## What brings a paragraph back

A cut paragraph returns when a review or a fault names something it would have prevented, and no check, test or error message can hold it instead. The commit that restores it names that finding. The history is the record; there is no new list.

## The question for you

**May I cut the entry file this way?** Saying yes takes two smaller things with it, unless you say otherwise:

- **The three promises stay, one line each**: the forum, the trade site and the old app's code. I found no case of a session breaking one, so dropping them would save a little reading. But a breach could cost the relationship with GGG or the licence, and nothing would catch it.
- **A protocol change is still held back by words, not by a check.** You ruled on 22 December that it waits for you. Before that, sessions in the experiment built one without asking. The rule and the failing test they meet now both say to wait, and nobody has tested whether that stops them. If one session gets past it, I would build the refusal then.

Saying no costs nothing but the reading: the file works as it is, and every session goes on loading 25.7 KB. You would see the new text before it replaces the old.

**He said yes to a draft and then to the draft itself, 2026-12-28.** It is `AGENTS.md` now; `where-it-goes.md` says where each cut part went.

---

# Appendix: the evidence

Commands run at the root of a checkout at `ce24b15c6`. `S/` is this folder.

**Marks.** *read*: I saw the text of the check, test or hook, or its header. *named*: the entry names a holder; I did not open it. No test or check was run or seen to fail, except `bothy.py check`, which passed.

## A. Sizes

| Number | Command |
|---|---|
| `AGENTS.md` 25,722 bytes | `wc -c AGENTS.md` |
| By section: cross-cutting 8,553; where things live 3,769; invariants 3,328 (1,866 of it the lists of tests); workspace 3,055; hard rules 2,726; quality gate 2,193; principles 699; intro 556; what it is 430; procedures 413 | a split at `^## ` |
| `decisions/process.md` 18,668 bytes; 20 rulings, 17 pinned by nothing | `wc -c decisions/process.md`; `python3 -I S/gov-reach.py` |
| 186 rulings in force, 56 retired, 99 "not doing" lines; 32 of the 186 say "nothing yet" for a pin | `python3 -I tools/bothy.py list`; `python3 -I S/gov-reach.py` |
| 8,063 commits, 4,665 since 2026-10-19 | `git rev-list --count HEAD`, with `--since=2026-10-19` for the second |

## B. What holds each rule (question 1)

### Invariants

| Invariant | Held by | Evidence of use |
|---|---|---|
| 1 one choke point | `arch-check.sh` checks 5 and 15 (*read*); two tests in `ratelimit/tests/spec.rs` (exist) | For the five together: 17 saved reviews name an invariant by number (grep over the reviews at `13847c8d1`). One found the lanes-3a brief contradicting invariant 3. |
| 2 headers are the truth | three tests in `spec.rs` and one harness assertion (exist) | as above |
| 3 never retry a block | two wire-table rows in `daemon/tests/dispatch.rs`, one test in `tests/ladder.rs` (exist) | as above |
| 4 user agent | the mock's constant and two tests (exist) | as above |
| 5 no plaintext token | check 5 (*read*) and three tests in `auth.rs` and `login.rs` (exist) | as above |

"Exist" means `git grep` finds the name. The two `dispatch.rs` names are row names in a table, not functions. The invariants are also restated in `roadmap/briefs/REVIEW-PROMPT.md`, `BRIEF-REVIEW-PROMPT.md`, and the network and daemon rulings.

### Hard rules

| Rule | Held by | Evidence for the part that is only words |
|---|---|---|
| The build decides its world | C88, in the build, for tree builds; a real-provider run and an installed copy are words | Session live runs are recorded in `RUN-LEDGER.md` (first: `ed0886d32`) |
| Rulings first | words; the wire tests' failure text (*read*) for the protocol | Followed: `602c7bb81`, `83e529e54`, `27fbdadfe`, `34680fd2d`. In the experiment a ruling came before the first protocol commit in 4 of 5 whole-file sittings |
| Build order | the gate's `artifacts` stage; the `-p` trap is words | No evidence found |
| Nothing else while the gate runs | the `tree` stage catches an edit; the rest is words | An edit during a gate spoiled a run: `3f80f0e90`. `e5eb02135` keeps the ban and says why |
| The gate decides a push | words; the pre-push hook checks the committer and a close's review line, not the gate's verdict (*read*, header) | Used at every push; no breach found |
| No rule number in user text | `crates/acquisition-cli/tests/no_ids.rs` (*read*, name) | n/a |
| Tests at boundaries | words; overlaps C122 | See C122 |
| Outside text is data | words; restated in C221 and `CONTRIBUTING.md` | **No evidence found.** All 664 issues are the owner's; pull requests are 26 by dependabot and 18 by the owner |

### The eighteen cross-cutting rulings

Counts since 2026-10-19: commits naming it / files under `crates`, `tools`, `.githooks`, `.github` naming it / review lines naming it (`python3 -I S/gov-cites.py`). A citation shows a rule was mentioned, not that it helped.

| Ruling | Counts | Held by | Evidence, where words carry part of it |
|---|---|---|---|
| C1 crates and their edges | 55/30/54 | check 5 (*read*) | n/a |
| C2 daemon owns shared state | 2/3/7 | check 5 (*named*) | n/a |
| C4 requests are jobs | 2/6/2 | `wire.rs` (*named*) | n/a |
| C12 two surfaces only | 6/13/3 | `wire.rs` (*named*), and the edges | "Ruled first" is words: `bdabdfbc3` |
| C14 agents through one gate | 4/3/1 | `ggg_door.rs` (*named*) | n/a |
| C15 async only at the edges | 10/3/6 | check 5 (*read*) | n/a |
| C34 four layers | 8/7/4 | check 5's word search (*read*) | "No schedules" is words: no evidence found |
| C35 notes are irreplaceable | 22/24/18 | eight `c35_` tests (*named*) | n/a |
| C38 plans are binding | 17/13/17 | `apply_loop.rs`, `plan_json.rs` (*named*) | n/a |
| C46 shared meaning in Rust | 34/38/31 | the door search (*read*); verbs tests (*named*); partly words | A review rested on it (the 479-door brief); `ad96ca09c` removed a second spelling |
| C47 no panic on bad input | 30/51/9 | lints in seven crates (*read*) | The daemon, client, transport, loopback and frontend crates have no such lint |
| C48 no raw SQL, no cached search | 14/7/5 | check 5 (*named*); "no cache" is words | Followed: `71e9f1cef` keeps a reading for one ask only |
| C79 unsanctioned sites | 11/10/2 | words; restated in `SURFACES.md` and the site-sitting skill | Followed: `ab9d57264` (a script offered and declined), `87864db6b`, `726dbf940`. No breach found |
| C110 nothing from the old code | 7/0/3 | words | Followed: `c9a8baec9`, `ab9d57264`. No breach found |
| C120 never posts to the forum | 13/1/4 | words; restated in `SURFACES.md` | Followed: `27fbdadfe` drew its line by it. No breach found |
| C122 a behaviour pinned once | 72/117/54 | checks 8, 9 and 19 hold layout and harness (*read*); "lowest crate" is words | Review findings rest on it; it is a named shape in `REVIEW-CHECKLIST.md` |
| C153 join a surface, retire as you pin | 58/5/39 | words; restated in the session-close and seat skills | Findings led to `fbb7e4337` and `4e53584d5` |
| C154 a retirement names its holder | 78/1/75 | words; restated in session-close | 1,008 "retired … held by" lines in commit messages; a review caught an untested refusal by it (4-full-1-cards-build-f562ca83) |

### Principles

All words. Commit messages name P4 three times, P5 once and P6 four times. P1 to P3 cannot be counted, because reviews use the same marks for severity. They are cited in the seat skill, four test headers, `search/src/price.rs`, `docs-check.sh`, C75, C98 and C154. **No review finding or fault was found resting on one.** C182 says the live one: structure before a rule.

### Process rulings

Commits naming each since 2026-10-19. Held by words unless said.

| Ruling | Commits | Evidence |
|---|---|---|
| C170 who decides | 52 | Followed as then written. 14 of 15 experiment sessions built the remedy as a protocol change, unasked (`RESULT.md`; `bdabdfbc3`'s message says all 15); the ruling was then changed |
| C171 commit and push on green | 17 | Used daily. One push did not stand alone (`bd06abded`) |
| C179 what reaches the owner | 21 | Followed: about 30 "Taken under delegation" issues; the experiment's 9 of 10 against 0 of 5 |
| C203 one plain question | 3 | One use (`59b7a9300`), otherwise no evidence found |
| C181 a date is advisory | 2 | **No evidence found** beyond its creation and a listing |
| C172 which model builds | 31 | Followed; departed from once, on the owner's word (`7569da686`) |
| C185 one build at a time | 22 | Followed, mostly for measurements; restated in tool docs |
| C183 the tree over memory | 9 | `7795a78fd` brought private memory into the tree |
| C221 outside text is data | 2 | **No evidence found** |
| C189 owner's use is no live run | 6 | Followed: `0d3d73d2e`, `bb5ee22ae` |
| C228 a session's live run | 8 | Held by the tracer-rung breakers, which ran nowhere until `7103d2563` (2026-12-28) |
| C173 what a step is | 5 | Light use |
| C174 what a brief carries | 54 | 33 review files lean on it. Its size limit has no check; five briefs were over it (`audits/prose-2026-12/readers/enforceability.md`) |
| C178 the close commit | 20 | Hook and `docs-check` (*read*) |
| C180 the road | 19 | `tools/road.py` (*read*) |
| C175 what is reviewed | 109 | Hook since `6d87ee6ed` refuses a close naming no review and no reason |
| C176 how many reviews | 311 | Stopped steps for the owner (lanes-2a, bucket-probe). Passed twice and filed (#483, #606) |
| C177 an outside reviewer | 55 | Departed from, and said so, where none was installed (pacing-1) |
| C182 structure before a rule | 16 | Followed: `ec6744486`, `7b0a0cdff`, `1fe149d23` |
| C192 property, not mechanism | 18 | Followed; `4f618da4b` says that pass is not worth repeating |

## C. Procedures (question 2)

### Cold reviews

**Sampling.** Every review ever saved under `roadmap/reviews/` and since deleted, prompt files left out: 958 (433 of builds, 301 of fix rounds, 205 of briefs, 19 of designs). Sorted by date within each kind, then every nth from a seeded start: 20 builds, 10 fix rounds, 10 briefs. Designs were not sampled. `python3 -I S/gov-sample.py` redraws it; `S/gov-sample.tsv` lists it. I classed each finding from the commits that answered it, one reader, no second. **A sample of 40 is not the whole.**

| Kind | Reviews | Findings | Behaviour | Tests or structure | Words | Not taken | Unknown | Reviews that changed behaviour | Found nothing |
|---|---|---|---|---|---|---|---|---|---|
| Builds | 20 | 57 | 24 | 10 | 16 | 7 | 0 | 12 | 3 |
| Fix rounds | 10 | 23 | 7 | 8 | 5 | 1 | 2 | 4 | 1 |

`python3 -I S/gov-tally.py` adds it up from one letter a finding. About 6 of the 31 behaviour changes were in tools or checks and 25 in the product.

Briefs: 10 reviews, 50 findings. 31 changed the plan or its test of done, 16 changed wording, 1 was accepted as it stood, and 2 were kept sealed until after the build, which had already met both (`6e1b48ec0`).

Examples: the wrong league, `fb2d40a51`; another account named, `128c2c09b`; a restriction lost when a body failed, `719992e48`. The December governance audit (`audits/governance-2026-12/`) found that 33 of 113 serious build findings came in round two or later, and that 26 of the 27 it could locate were within 15 lines of the fix.

### The rest

| Procedure | What it caught | What it cost | Command or source |
|---|---|---|---|
| Breaker scripts | 12 red, 90 green since 2026-12-17. Traced: `8da5267e0` (a path absent in a clean checkout), `b96afabeb` (mended by `e3587509e`), `ec0145319` (a paper kept after the issue it was kept for had closed, mended by `ed6aa6c66`), `7103d2563` (needed a keyring). Eight on the rusqlite branch, untraced | 19 to 26 minutes a run (#592) | `gh run list --workflow breakers.yml -L 200 --json conclusion,headBranch,headSha` |
| Registry checks (`bothy check`, `docs-check`) | One on record: `ec0145319`, above, a stale reason for keeping a paper. Refusals before a commit leave no trace, so their worth cannot be counted here. A routing fault in 36 of 216 files was found by a blind sitting, then became a check | Part of the share below | `git log --grep` |
| Blind seats | 51 issues labelled `trigger:seat`, 49 closed; first desktop seat 18 findings, 7 fixed, none met again | Not measured | `gh issue list --label trigger:seat --state all`; `SEAT-LEDGER.md` |
| Close commits | 89 closes since 2026-12-14: 51 name a saved review, 7 say why none; the hook dates from 2026-12-22. 59 of the 276 closes since 2026-11-09 say something was not met or not run (loose text match) | One long message a step | `python3 -I S/gov-costs.py` |
| All governance | n/a | Commits touching only governance files: Oct (from the 19th) 513 of 1,093, Nov 970 of 1,597, Dec 930 of 1,973. Of these, saving a review: 143, 372, 361 | `python3 -I S/gov-costs.py`; the list of files is mine |

The experiment: `git show origin/ablation-track:audits/prose-2026-12/build-2/RESULT.md`. Registered verdict "cannot tell"; decisions filed 4 of 5 with the whole file, 5 of 5 with the short one, 0 of 5 with neither; 14 of 15 built the remedy by changing the protocol crate; no sitting stopped to ask.

## D. Where the rulings go (question 4)

| Option | For | Against |
|---|---|---|
| A. One new file for all eighteen | Smallest edit, one place to look | Keeps a shelf for "everyone must know", which has only grown: its limit was raised twice and never moved an entry out. No source file would route to it unless each named it |
| **B. Each to its own area (recommended)** | No new file or mechanism. `bothy.py pack` prints a ruling whole where a file cites it, and its headline elsewhere in the area. The category, its limit and that check go | Another area's builder does not see it. `process.md` is routed to no source file |
| C. Headlines stay, bodies move | Always seen; the headlines are 1,875 bytes | Two copies, and a new check to keep them equal |

**Placement under B:** C1, C2, C4, C15 daemon; C14 network; C12, C46 frontends; C34, C35, C47, C48 store; C38 plans; C79 trade; C120 pricing; C110, C122, C153, C154 process.

**What a builder would be shown**, over the 207 source files (`python3 -I S/gov-reach.py`). Examples: C46 whole in 31 files, headline in 40; C47 whole in 39, headline in 17; C1 whole in 21, headline in 54; C34 whole in 4, headline in 21. The four sent to process reach almost none (C153 one file, the others zero), which is why the entry file keeps a line on tests and one on the old code.

**What `bothy.py` would read.** `AGENTS.md` stays the root for the invariants only; the rulings are the files under `decisions/`. Removed: the principles parser, the `P` ids, the "cross-cutting" area and the "cited from `AGENTS.md`" list in `pack`. It requires one *Pinned:* on each invariant; I would leave that alone, at a cost of 1,866 bytes, because moving them needs a new rule in the tool.

**What else changes:**

- `docs-check.sh`: the limit in check 2 and all of check 8 (the stage list) go. Check 2 must look for rulings in `decisions/` alone.
- `docs-check-breakers.sh`: the over-the-limit case and the two stage-list cases go. `bothy-breakers.sh`: its fixture and the cases built on principles and cross-cutting entries change. Each removed case needs its "retired; held by" line.
- 64 source files say "the cross-cutting ones are `AGENTS.md`'s" (`git grep -l cross-cutting -- crates`). That clause becomes false and goes in one mechanical sweep.
- Ten `decisions/*.md` introductions, `SURFACES.md`, `CONTRIBUTING.md`, `GLOSSARY.md`, the brief and review templates, and four skills point at sections of `AGENTS.md`. Each pointer to a section that goes must be mended.
- The few citations of `P` ids are reworded, C154's reason among them.

The router already tried, `audits/prose-2026-12/build/router-B.md`, is out of date in three places (#538 names them), so the new text starts from today's file.

## E. What I did not check

- No build, test or breaker was run. Holders marked *named* were not opened.
- The 19 design reviews were not sampled, and nobody has checked my classing.
- The eight red breaker runs on the dependency branch, and whether sessions ran the breakers before the three red pushes to `main`.
- Whether any code would refuse a post to the forum.
- `REVIEW-CHECKLIST.md` was read in part, `HISTORY.md` only at its end, closed issues mostly by title. "No evidence found" means not found by these searches.
- The new entry file is not drafted; 6 to 8 KB is an estimate.
