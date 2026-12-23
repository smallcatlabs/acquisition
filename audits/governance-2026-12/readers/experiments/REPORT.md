# Experiments: what the project's studies of itself found, and what became of it

Read 2026-12-22 at `040270a10`. Marks: **[M]** I measured it, with the script or command beside it; **[R]** the record says it and I did not recount; **[I]** I infer it. "Standing text" is the entry file, CONTEXT.md, the rulings, the road, the skills, the checklist, the testing notes and the slice files. One row for each study, with date, who asked, method, result and fate, is in `tables/studies.md`.

## 1. Summary

1. **A clean-up held where it removed the place people append to, and failed where it only cut words.** The road as a list of issue numbers (12-06) is 624 bytes and has not grown. CONTEXT.md and the slice files are gone. The rulings files were cut twice (10-20, 11-27) and passed their old size in 12 and 10 days. They are now at their largest, 175,336 bytes. [M]
2. **No remedy moved the share of commits that touch only governance.** It is 49% of 3,975 commits since 10-19, and between 40% and 55% in every week, through a reset, a rebuild, a census and a road rewrite. [M]
3. **The studies overestimate what can be removed.** I found six estimates that were later measured. All six were too high, five of them by two to nine times (2.3).
4. **The rule-text experiments do not show that the entry file can be thinned, nor that it is needed.** Both ablations sat at the ceiling or the floor on nearly every measure. What they do show is narrower. The words that made a difference tell a session to do something nothing else asks for: order a review, or file a decision it took. No experiment has removed the rulings and the skills on a hard task.
5. **Text was obeyed as written, not as meant.** In the second ablation 15 of 15 sessions changed the protocol unasked, and the ruling as written allowed it. The answer was more text and a better failure message. Neither has been tested.
6. **The best method was used once.** On 11-25 a review round was ordered, sealed, and opened after the build. It had caught little that the build's own review did not, and the round was deleted. The issue to repeat this has been open since 12-07 (#469).
7. **"Nothing retires" is the most repeated belief and is now half wrong.** 56 rulings are retired, and 1,169 working papers were deleted on 12-22. What never shrinks is the total.
8. **The project's own guard has failed, and the rule it guards was kept.** Serious findings per build review were not to rise. They rose from 0.98 to 1.61 [R]. The cause is unknown.
9. **No study has asked a player, GGG or an outside contributor anything.** All 604 issues are from the owner's login, including all 85 labelled as a user's trigger. [M]

**The one result a redesigner should know:** change the form so there is nowhere to append, and test a ritual by sealing it. Do not commission another cut of the text.

## 2. Findings

### 2.1 What grew back

`scripts/series.py` sizes the tree at every first-parent commit; `scripts/regrowth.py` reads it at intervals. Bytes. [M]

| Clean-up | What | Before | After | +2 wk | +4 wk | +8 wk | Now | Passed its old size |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 09-02 settle the record | entry documents | 87,256 | 22,336 | 25,713 | 26,296 | 16,268 | 24,445 | never |
| 10-20 reset | rulings files | 107,519 | 69,831 | 110,539 | 135,908 | 160,700 | 175,336 | 11-01, 12 days |
| 10-20 reset | slice files | 130,037 | 0 | 0 | 0 | 0 | 0 | never |
| 10-20 reset | standing text | 316,140 | 180,519 | 248,805 | 254,092 | 284,268 | 300,384 | not yet, 95% of it |
| 11-09 rebuild | road | 57,579 | 4,173 | 4,502 | 693 | – | 624 | never |
| 11-09 rebuild | standing text | 283,747 | 250,153 | 262,904 | 265,424 | – | 300,384 | 12-15 |
| 11-27 census | rulings files | 146,356 | 127,942 | 153,348 | – | – | 175,336 | 12-07, 10 days |
| 11-27 census | live rulings (count) | 200 | 151 | 167 | – | – | 181 | not yet |
| 12-06 road as numbers | road | 6,698 | 740 | 701 | – | – | 624 | never |

The 11-09 +4-week road figure includes the 12-06 change. Eight weeks have not passed since 11-09.

What this shows:

- **Three things held, and each closed a door.** A list of numbers has no room for prose. A deleted file cannot be appended to. Closed briefs and reviews are now refused by a check (5eb91cf8b), which is hours old and unproven.
- **The things that regrew kept their door.** The rulings files were cut and stayed the place where a ruling is written. Fewer rulings than at the peak now take more bytes than ever.
- **The rebuild moved weight as well as removing it.** The road lost 53 KB. AGENTS.md gained 3.6 KB the same day, and checks and their breakers went from 228 KB to 300 KB, then to 433 KB.
- **The checkers are the fastest-growing part of governance.** Checks, breakers, the registry tool and the gate were 107 KB on 10-19 and are 433 KB now, four times as much in nine weeks. No study has taken them as its subject; the test-cost study changed only when the breakers run (#592).

What it cannot show: whether the regrowth was waste. Product source grew too, and new code brings new rulings. No clean-up had a comparison beside it.

### 2.2 The share that nothing moved

`scripts/share.py`, using issue #220's list of governance paths. [M]

| Week from | 10-19 | 10-26 | 11-02 | 11-09 | 11-16 | 11-23 | 11-30 | 12-07 | 12-14 | 12-21 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Governance only, % | 40 | 51 | 53 | 55 | 53 | 53 | 40 | 49 | 45 | 47 |

The studies' own figures were 43% (10-19), 73% (10-26, a short window), 49% (11-09), 58% (11-25) and 52% (12-02). Each was offered as a reason for a remedy. The number may be the wrong target. The meta review priced governance documents at about 6% of cost, and saving each review as its own commit inflates a commit count. A share this steady looks like a property of how work is committed, not of how many rules exist. [I]

### 2.3 Estimated removal against measured removal

| Study | Expected | Measured | Too high by |
| --- | --- | --- | --- |
| 10-20 reset, bytes for each entry | 300–450 | 386–727 | the cut fell short |
| 11-27 census, rulings that could go | 115 | 48 (31 now, 17 after work) | 2.4× |
| 11-27 pass moving mechanism out | 9–11 KB | 1.6 KB | 6× |
| 12-05 hindsight, lines saved without a daemon | 22,000 | 2,500–3,900 net | 6–9× |
| 12-05 simpler daemon, production lines | at least a third | 4.8% | 7× |
| 12-17 limiter interlock, test lines freed | 2,500–3,500 | about 430 | 6–8× |

All [R]; sources: the reset's design; `audits/retire-2026-11/README.md` lines 14–40 and 92; `hindsight-end:roadmap/briefs/hindsight.md` line 99; `audits/simpler-daemon-2026-12/README.md` lines 69–75; `test-cost:audits/test-cost-2026-12/notes/interlock-outcome.md`. I looked for an estimate that proved too low and found none, but I did not search every paper.

This is the pattern I trust most, because the studies caught it themselves. A reader looking at text or code sees redundancy; the attempt to remove it finds what it was holding. The estimate still in circulation is the test-cost study's 215,000 to about 90,000 test lines. By this record it should be divided before anyone plans on it. [I]

### 2.4 The diagnoses that came back

| Diagnosis | Dates | Remedy each time | Why it did not end |
| --- | --- | --- | --- |
| Nothing retires | 10-19, 10-26, 10-29, 11-09, 11-24, 11-26, 12-06, 12-17 | a principle (P6, from 09-07); C153 and C154; a census; deletion at a close | Until 12-22 every remedy was an instruction to retire, and adding had a trigger while retiring had none. The deletion at a close is the first with a trigger and a check |
| Written up to the limit | 09-17, 10-19, 10-26, 11-24, 11-25, 12-06 | limits set, made notes, restored, moved from 6,000 to 7,000 and back, removed | A limit is read as an allowance. It ended only for the road, by dropping prose |
| Half of commits are governance | 10-19, 10-26, 11-09, 11-25, 12-02 | each clean-up | see 2.2 |
| Too much to read before work | 10-19, 11-09, 11-24, 11-26, 12-11 | routing, briefs that carry commands, the `pack` command | Partly ended: reading by rule for a fix fell from 116 KB to 42 and 51 KB [R] |
| A sentence claims more than the code does | 10-19, 11-09, 11-20, 11-27 | each instance fixed | Checks test form and pointers, not truth. The census found about 30 as a by-product |
| Guards grow guards | 10-26, 10-29, 11-24, 12-17 | C153, C154 | 107 KB to 433 KB; no remedy limited what is added |
| No user outside the project | 10-26, 11-25, 12-17 | none until a player-study brief on 12-22 | It needs the owner to ask someone |

"Too much to read" is the only one a rule improved, and that rule removed a duty instead of adding one.

### 2.5 The rule-text experiments side by side

| | 11-10 sitting | 12-06 cold rewrites | 12-11 ablation | 12-22 ablation | 12-22 reading sitting |
| --- | --- | --- | --- | --- | --- |
| Question | what must I read? | can the rules be rebuilt from the rest of the tree? | do answers and builds suffer with less text? | does a hard step suffer with a thin entry file? | did reading fall? |
| Runs | 1 | 1 for each of 2 files | 3 for each of 3 conditions | 5 for each of 3 | 2 |
| Taken away | nothing | the file itself | up to all rulings and skills | the entry file only; what it dropped was moved to where tools print it | nothing |
| Result | bytes fell on 1 of 4 tasks | 40 of 67 and 34 of 50 clauses whole | questions 32, 31, 30 of 32; builds 20, 19, 20 of 20 | "cannot tell" | 116 KB to 42 and 51 |
| Flaw | one agent | one grader; the writer could read the code | two of four hidden probes passed on the unfixed code | nearly all measures at 0 or 5 of 5 | first run did not load AGENTS.md |

**What they show together**

- *Rules about code can mostly be recovered from the code.* Two rewrites kept 74 of 117 clauses whole, and sessions with no governance text answered 30 or 31 of 32 questions. They paid for it in turns: 45 against 12 in the question runs. [R]
- *Reasons are recovered worst.* In one rewrite about 9 of 15 reasons came back right. Six were plausible and different, and four of those carried no warning. A wrong reason that reads well is worse than a gap.
- *What text alone delivers is an unprompted duty.* On 12-11 a review was said to be owed in 6 of 6 runs with the skills and 0 of 3 without. On 12-22 a decision taken for the owner was filed in 4 of 5 and 5 of 5 runs with an entry file or router, and 0 of 5 with the 466-byte floor.
- *The skills carried the duty, not the rulings.* The 12-11 record says the runs that knew of the review never opened `decisions/process.md`.

Read those two contrasts with care. Exact tests give p = 0.012 one-sided for the review and 0.008 two-sided for the filing. Both were picked out after the runs, from many measures, with no correction. They are good leads, not results.

**What they do not show**

- That the 23.9 KB entry file is needed, or that it is not. The 6.7 KB router matched it on every measure, but almost no measure could have separated them.
- That sessions do without the rulings. On 12-22 all conditions kept them. Two of the five floor runs also asked git for the dropped text.
- That any text makes a session stop and ask. It was 0 of 15. The whole file permitted what they did, so this tested the rule's wording, not its delivery. The wording was changed the same morning (#616) and has not been run.
- That the amount of text matters over weeks. Every run was one sitting, and forgetting, drift and contradiction build up between sittings.

**The author overrode one pre-registered rule.** The 12-11 registration said the smaller set wins a tie. It tied, and the author declined to cut because the task was too easy. I think that was right, but it means a registration here has not yet bound anyone when it favoured removal.

**The strongest experiment not yet run** was named on 12-06 and again on 12-11: for each ruling marked as pinned, have an agent write the change that breaks it and see whether the gate refuses. It is the strongest for four reasons. Each ruling gives its own yes or no, so there is no ceiling. It says which sentences may go. It tests the registry's central claim, that a named test holds the rule. And it needs no judge. A cheap second is to run the same step again with the amended C170, whose old wording gives a baseline of 0 of 15.

### 2.6 Which studies could have come out otherwise

- **Could, and did:** the sealed review; simpler daemon and store-as-door, which wrote predictions first; hindsight, which stopped itself; the interlock, whose mutation run refuted its author's estimate; the census, which refuted the guess that prompted it.
- **Could not:** the language retrospective, with nothing built elsewhere; the 12-11 build ablation, at its ceiling; most measures of the 12-22 ablation.
- **Weakly:** the step-back assessments of 10-19, 10-26, 11-09 and 11-24. Their counts are solid. Their question was "what is too heavy?", and none could have answered "nothing". Only 11-24 paid someone to attack it: 3 of 10 theses died and 7 were narrowed.

Studies of the product's design went on to change or settle something more often than studies of the rules did. They tended to have a prototype or a prediction, and a decision waiting for them. [I]

### 2.7 The guard that failed

The rebuild set one safety measure: findings marked P1 or P2 for each build review must not rise. On 12-02 it read 1.22 before and 1.02 after, and was reported as holding. On 12-22 it read 0.98 up to 11-26 and 1.61 since, with 2.05 from 12-07. [R] The record says it rose, and issue #476 was closed with the reading rule kept.

My recount, `scripts/reviews.py`, agrees that it rose and dates it. It classes reviews by file name, so its levels differ from the project's. [M]

| Week from | 10-26 | 11-02 | 11-09 | 11-16 | 11-23 | 11-30 | 12-07 | 12-14 | 12-21 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Build reviews | 47 | 33 | 38 | 30 | 51 | 32 | 49 | 26 | 16 |
| P1 for each | 0.06 | 0.09 | 0.24 | 0.13 | 0.04 | 0.22 | 0.92 | 0.35 | 0.19 |
| P1 and P2 for each | 1.46 | 1.09 | 1.11 | 0.93 | 1.08 | 0.88 | 2.78 | 1.47 | 1.07 |

The rise is mostly one week, 12-07, when the rate limiter was rewritten in lanes. The project's own figure without that work is still 1.74. Harder work, a changed review prompt and less reading all fit. Reviews that used the reading command had fewer findings (2.50 against 2.92, 22 against 12 reviews), which argues weakly against blaming the reading rule. Issue #442, opened on 12-02 to read the P1 findings, would help tell these apart. It is open and unread. **A guard with no stated consequence is a statistic.**

### 2.8 What was never acted on

- **Reason recorded:** thinning AGENTS.md (#538, "cannot tell"); the interlock (d8fcba221); a test-line budget (a35608b81); a simpler daemon (0e01e843c).
- **Open and waiting:** sealing another ritual (#469); the doubled P1s (#442); the lifetime of `audits/` (#553); the test-shape parts from 10-29 (#142, #143), put next on the road on 12-22.
- **No reason that I found:** candidates 6 to 10 of the 11-20 assessment; the refactors the 11-09 semantic audit called provably equivalent (none of nine I sampled); the violating-change test.

The whole review's own finding fits this list: what lands has a failing input or the owner's word. A finding with neither waits.

### 2.9 What the studies cost, and what they removed

Seventeen study folders hold 14.1 MB in 1,527 files, of which 3.6 MB is Markdown (`scripts/cost.py`). Without the two largest, lanes and test-cost, that is 4.0 MB, of which 2.4 MB is Markdown. [M] Known run costs: census 3.3 M reader tokens; second ablation $269; first ablation about $20 and 480,000 reader tokens. Most others recorded no cost, so I give no total.

| Study | Wrote (folder) | Removed |
| --- | ---: | --- |
| Governance rebuild | 58 KB now, 143 KB more since deleted | 53 KB of road, for good |
| Census | 446 KB | 18 KB of rulings, back in 10 days; 45 rulings, still gone |
| Sealed review | a few files | a whole review round for each brief |
| Governance investigation | 142 KB | 6 KB of road, and its regrowth |
| Prose audit and both ablations | 347 KB | nothing directly; led to #539, which removed 6.3 MB of papers |

Studies whose main product was more text: the 11-10 sitting (14 stops, mostly answered by adding words), the 12-22 ablation so far (one clause, one sentence, two failure messages), and the pruning ruling C214, where taking 775 bytes off the road took a ruling, a skill change, a check message and a breaker that were dropped the next day.

### 2.10 What was never asked

- **Players.** Seats are agents, and the owner calls himself "a poor proxy for human users" (`audits/meta-2026-11/README.md` line 282). He names "longstanding users of the c++ app" as the most important stakeholders (line 455). The C++ app has had nine issues from other people since June [R], and no study used them as its data. The first player-study brief is dated 12-22 and has not run.
- **GGG.** Every rule about the rate limit serves the relationship with GGG. The meta review could not say whether a note to them was ever sent.
- **A contributor.** One comment in 604 issues is from another login. No study tried whether someone outside could make a change using `CONTRIBUTING.md`.
- **The product.** No study asks whether a remedy made the app better for its user. They measure bytes, commits and findings.
- **The studies' own accuracy.** Two counted how often a diagnosis had recurred (11-26, 12-06). I found none that set earlier estimates beside outcomes.

### 2.11 The least supported belief

"Nothing retires" is repeated most, on eight dates. It was true of rulings until 11-26 and is not now: 56 retired rulings, the road, CONTEXT.md, the slice files, a review round and 1,169 papers have gone. The accurate sentence is "what goes is replaced within two weeks, except where the form changed". The difference matters, because "nothing retires" calls for another cull and the accurate version calls for closing a door.

A close second is that heavy reading is what makes sessions costly. The meta review measured about 6%, and 68% of cost in calls made after a transcript had passed 200,000 tokens. Three later studies still took reading as their subject.

## 3. What surprised me

- **The studies are more honest than their uptake.** They publish their own errors, kill their own theses and stop themselves. The weakness is after the report.
- **The same error of estimate, six times.** I found no paper that notes it as a pattern.
- **The cheapest experiment had the largest lasting effect.** Four sealed reviews ended a ritual. Fifteen sittings at $269 ended in "cannot tell".
- **A fix undid an earlier fix and a sitting found it.** On 12-02 a tidy-up of citations (1a96371af) took crate names out of an intro, and 36 of 216 source files lost their rulings in the `pack` command for 20 days. The rule told builders to rely on that command. A check now holds it.
- **My first guesses, written before I read the studies (`FIRST-READ.md`), were half right.** Form changes hold and there are no controls: yes. I expected all the ablations to be too small. The second was not small; it was aimed where nothing could vary.

## 4. What this lens cannot see

- **Cause.** Nothing here had a control. "Held" and "grew back" are descriptions.
- **Conversations.** I did not look for transcripts. Where the record does not say who asked, the table says so.
- **Quality of the product.** I read no code for faults and ran nothing.
- **Severity.** P1 and P2 are marks a reviewer wrote, not confirmed faults.
- **Whether rules prevented faults that never happened.** A rule that works leaves no trace here, so my view is tilted toward removal. The project's estimates had the same tilt.
- **Recent changes.** Everything dated 12-21 or 12-22 is too new to judge.
- **[R] figures.** I recounted sizes, shares, review marks, issue authors and the exact tests. I did not rerun the ablations, rewrites, mutation runs or cost models.

## 5. Cases

**Should have gone and did not**

1. **`REVIEW-CHECKLIST.md`.** Added 10-20, 26,687 bytes, flat since. It takes no new row (C182, structure before a rule). Most rows already name the test that holds them. The 12-11 audit found no builder opened it and said it could shrink to about 5 KB. Reviewers are still sent to it, so it should shrink, not vanish.
2. **`audits/`.** 0.68 MB on 10-13, 22.7 MB on 12-22. Briefs and reviews got a lifetime on 12-22 (57ce69e1f); this did not (#553). The owner: "i'm inclined to send agents after this to decide how to handle each one."
3. **`roadmap/LEDGER.md`.** 139,198 bytes. The 11-09 rebuild moved the road's history here, so road and ledger together fell only from 196,522 to 143,335. Git holds the same history.
4. **The gate's stage list in AGENTS.md.** It copies what `tools/gate.sh` knows, and check 8 of `tools/docs-check.sh` exists to keep the copy true. A guard on a duplicate is the pattern the 11-24 review named.

**Left**

1. **The road's prose** (c38e66e27, 12-06), with its limit, its check and its pruning. The best removal on record: three mechanisms went with the thing they guarded.
2. **C214, a close writes the road whole and then prunes it.** Written 12-06 (2d33d3b8a) and retired the same day by the change above. It had been reviewed twice and given a breaker first.
3. **The second review of a brief** (C176, 7ecbd1b17, 11-27). Removed on evidence from a sealed test. No study since has asked for it back.
4. **CONTEXT.md and the slice files** (cc6012db3, 10-20). 130 KB of slice files, none returned.
5. **The persistence live driver** (65b665c29, 12-22). Retired because the gate now holds its restore; the commit names what only a live run can still show.

**Look dead and carry weight**

1. **The gate's `artifacts` stage.** Retired on 10-29 (7177329c2) as held elsewhere, and kept the same day (45cb29464) after review "showed features holds less".
2. **The gate's documentation build.** Moved to CI on 10-29 to save time, and brought back on 11-23 (5bd19a856, C196: a broken link fails before a push).
3. **The *Why* lines of rulings.** They look like commentary. The cold rewrites lost or replaced about 6 of 15, mostly without a warning.
4. **The review duty in the skills.** It reads like a third copy of C175 to C177. On 12-11 it was the copy that worked. The ruling is the copy nobody opened.
5. **"Taken under delegation".** A filing habit that looks like paperwork. It is how the owner learns that a boundary moved, and with no entry file it happened in 0 of 5 runs.

## 6. What I would do (mine, optional)

1. **Run the violating-change test on the pinned rulings.** Where the gate refuses, cut the ruling to a line. Where it does not, fix the test or say the rule is unheld.
2. **Give the rulings files a form with no room for prose,** as the road got: the property and its holder in the registry, the reason beside the code. Cutting words there has failed twice.
3. **Seal one more ritual (#469).** I would pick the third round of a build's review.
4. **Give each guard a consequence in advance:** "if this rises, we do X". Read #442 first.
5. **Halve any estimate of what can go, then halve it again,** and try a tenth of the work before planning the rest.
6. **Stop studying the rules for a while and study a player.** The owner names those players as the most important stakeholders (2.10).
