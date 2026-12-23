# What review bought

Reader: the measurer of reviews. Read at `040270a10`, 2026-12-22. Scripts and tables named below stand in this folder. Those that take `<scratch>` need the review texts, which `extract.py <scratch>` writes out of git.

"Cold review" here is an outside model reading a commit against its brief, without running anything. P1, P2 and P3 are the reviewer's own severity labels, never re-graded by anyone.

## 1. Summary

1. **Review finds real faults, and nearly half of what it finds is product behaviour.** In 58 reviews I read whole, the build reviews made 87 findings: 45% product behaviour, 24% the project's own tools and process, 17% text, 11% tests, 2% internal shape. Of 39 product findings, 35 were answered in code. Only 13 of the 39 would be met in ordinary use. (F2, F3)
2. **Later rounds are not idle, but they mostly review the previous fix.** Rounds two and up produced 37% of all P1s and 33% of all P2s. Of the P1/P2 findings in those rounds that can be placed on a line, 72% sit on a line written since the last review, and another 12% within 15 lines of one. (F4)
3. **Chains do not converge by themselves.** Since 2026-12-06, 25 of the 32 builds that reached a third review still had a P1 or P2 in it. What ends a chain is the count and the owner's word. I found 23 issues asking him about it. In 12 of them he, or the option he took, closed with no further review. (F1, F5)
4. **What broke the long chains was a different kind of reading.** On five steps in December a reader was given the whole history. On at least three it found that the fix rounds had grown what was being faulted. On place-473, the work after that reading removed a net 210 product lines and 1,336 test lines. (F5)
5. **Rules about the number of reviews worked for briefs and not for builds.** Reviews per brief fell from 2.6 to 1.0. Reviews per build were 1.78 at the start and 2.26 in the last window. (F7)
6. **The faults that escaped were mostly found by using or running the tool.** Of 66 product faults filed as issues that I could assign, 28 came from blind seats, 7 from the owner's use and 5 from a later cold review. (F6, F8)
7. **The cost is lines and stops, not days.** The median time from first review to last answer is about 8 minutes. The answers added a net 11,000 product lines and 20,000 test lines. (F9)
8. **`REVIEW-CHECKLIST.md` shows almost no sign of use.** It is 26,687 bytes, every build review is sent to it, and 17 of 877 reviews name something in it. (F10)
9. **A sentence in the rules is not true of the record.** C175 (what is reviewed) gives as its reason that "each reviewed build found a real fault". 14% of first build reviews found nothing. (F2)

No unreviewed group exists to compare with, so none of this shows what would have happened without review.

## 2. Findings

### F1. Rounds per step (question 1)

*Measured, `rounds.py`, `chains.py`.* 877 saved reviews from 2026-10-19 to 2026-12-22: 682 of builds, 195 of briefs, over 384 builds and 122 briefs. A few late ones are not cold; they are marked below.

| Reviews | 1 | 2 | 3 | 4 | 5 | 6 | mean |
|---|---|---|---|---|---|---|---|
| Builds | 180 | 131 | 59 | 8 | 5 | 1 | 1.78 |
| Briefs | 73 | 32 | 13 | 2 | 1 | 1 | 1.60 |

Builds by ISO week, W43 to W52: 1.42, 2.00, 1.66, 1.58, 1.68, 1.51, 1.66, 2.17, 1.75, 2.24. Briefs, W44 to W48: 2.67, 2.54, 2.75, 1.50, 1.40, then exactly 1.

**Longest build chains:**
- desktop-581, signing in from the window: 6 (4 cold, 2 by a reader with the history)
- daemon-safety: 5
- transport-seam-design, a design paper: 5
- lanes-1c, how a live run's driver stops: 5
- place-473, naming a place and what a refusal offers: 5 (3 cold, 2 by such a reader)
- process-540, the tool that makes a mock world: 5 (3 cold, 2 by such a reader)

The longest brief chain is 4-full-1-saved (saved searches), at 6.

**Do chains end clean?**

| First review | Builds with 3+ reviews | P1/P2 still in the third |
|---|---|---|
| 10-19 to 11-11 | 23 | 11 |
| 11-12 to 12-05 | 18 | 5 |
| 12-06 to 12-22 | 32 | 25 |

*Two limits.* Steps are split into parts (43 reviews carry a `lanes` name, 106 a `4-full-1` name), so counts per step understate the attention one piece of work took. Before 2026-10-19 no reviews were saved. The commit messages show longer chains then: the daemon split of 2026-09-10 and 11 records "twenty-eight review rounds" (`DAEMON-SPLIT-SLICE.md`, now deleted).

### F2. What reviews find (question 2)

*Measured by my own reading, `sample.py`, `classify.py`.* The sample is 58 reviews: per week two of briefs, two first reviews of builds and two of fixes where they exist, seed fixed. That gave 216 findings. One reader classified them, with no second opinion.

| Build reviews | W43–45 (23) | W46–49 (21) | W50–52 (43) | All (87) |
|---|---|---|---|---|
| Product behaviour | 48% | 52% | 40% | 45% |
| Internal shape | 9% | 0 | 0 | 2% |
| Test | 9% | 10% | 14% | 11% |
| Text | 13% | 24% | 16% | 17% |
| Tools and process | 22% | 14% | 30% | 24% |

The periods are small. Only the steady 40 to 50% for product is safe to lean on.

**What answered them.** Product findings got code in 35 of 39. Test findings got a test (10 of 10), text findings got text (15 of 15), tool findings got a tool change (19 of 21). In the sample I found one P1 answered mainly by removal: lanes-2a's, by a ruling and 87 lines taken out.

**Brief reviews** (129 findings) are about what the build would have got wrong:
- product behaviour 31%
- wording, commands and counts 31%
- a done-when or test too weak 20%
- process or measurement 13%
- could not be built as written 5%

**Clean reviews** (`counts.py`). Of all 682 build reviews, 115 (17%) have no finding. Of the 363 first reviews with readable labels, 14% are clean. C175's reason, "each reviewed build found a real fault", was written on 2026-11-09 and does not hold for the record since.

**Severity rose in December.** First reviews with a P1 or P2 went from 44% (2026-11-29 to 12-05) to 92% (12-06 to 12-09), then 70% (`rules.txt`). I cannot say why. The subjects got harder (the limiter's lanes, site value sums), and the files stopped naming the reviewing model after October, so a change of reviewer cannot be ruled out.

### F3. How serious the product findings are (question 3)

*My judgment on the 39 product findings in the sample.*

- **Who would meet it:** 13 in ordinary use, 17 in a rare but real state, 9 only with a file made or edited by hand.
- **GGG:** one touched the relationship. A P1 on lanes-2a would have let one send too many through.
- **The gate:** it missed all of them, by construction, since a review follows a green build. The November audit judged 30 findings for this: 3 catchable by the gate or CI, 17 only by a cold read, and 5 of those 17 also by a seat. I did not repeat that test. Nothing I read contradicts it.

Ordinary-use examples:
- `store-279`: a command the tool prints does not run.
- `desktop-window-w2`: reloading the page kills the window.
- `daemon-618`: a forgotten account's name still shows in `acq diagnose`.
- `4b-sitting`: new tabs never appear in a refresh.

A crude sort by file path of all 148 P1s puts 41 on tools and process and 19 on the network path. So over a quarter of the top severity went to the project's own scaffolding. That sort was run inline and has no saved script.

### F4. Later rounds, and whose lines they fault (question 4)

*Measured, `counts.py`, `blame.py`.*

| Round | Reviews | Clean | P1 | P2 | P3 per review |
|---|---|---|---|---|---|
| 1 | 363 | 14% | 93 | 467 | 1.13 |
| 2 | 197 | 24% | 37 | 163 | 0.87 |
| 3 | 69 | 22% | 15 | 63 | 0.91 |
| 4+ | 10 | 20% | 3 | 8 | 1.60 |

(43 reviews carry no labels and are left out.)

Later rounds made 538 labelled findings, of which 442 can be tied to one line in unrewritten history:

| | On a line written since the last review | Within 15 lines of one | On older text |
|---|---|---|---|
| All 442 | 68% | 15% | 17% |
| P1 and P2 (244) | 72% | 12% | 16% |

The November audit had 26 of 27 located P1/P2 findings within 15 lines. For the comparable weeks I get 83% of 35. I agree with its direction; its figure was high.

*What this does not show.* A finding on a fix's line is not always a fault the fix created. Reading the sample's fix rounds by hand, I put 29 findings in what the fix wrote or left incomplete, 10 on siblings the fix left standing, and 2 on something older.

### F5. How chains grow, and what stops them

**A finding answered with a rule wider than itself brings the next finding.** The project says this in its own words at least three times:

- **apply-memory, 2026-12-08 (`25f395019`):** "The orchestrator answered it with a rule wider than the finding (no row may ever stop or hang the daemon), and each later review tested that rule and found the next hand-made row." The owner closed it (#500): "an edited or damaged file is not worth recovering."
- **process-540, 2026-12-22 (`94146ded5`):** the reader found that each finding had been answered with a mechanism that made an absolute promise, and the next review found its faults there.
- **#434, 2026-12-02:** a check on what a crate exports. "Rust has no end of ways to export something, so each round found the next spelling." It was about 360 lines before it was moved to the other side of the seam.

**A reading with the whole history breaks the loop.** A cold reviewer sees one commit and cannot see growth. Five times in December a reader was given the full history: process-460, lanes-3a, place-473, process-540 and desktop-581. On process-460, place-473 and process-540 it reported that the rounds had been faulting what the fixes added.

On place-473 (`git log --numstat`, both ranges):

| | Product lines | Test lines |
|---|---|---|
| Answers to the three cold reviews (`fe491dd7b..887ba10c3`) | +911 −582 | +2,410 −713 |
| After the reader (`887ba10c3..1867411a9`) | +222 −432 | +320 −1,656 |

The reader also found a fault the cold rounds had not: one JSON key with three meanings, about to enter a contract that only grows.

*Caution.* This is a handful of cases in one month, and those readers were of the author's model family. That has not been tested against the outside model given the same history.

**The November prompt change did not produce removal.** On 2026-11-25 (`6062ff90c`) the prompt stopped asking for "the smallest fix" and began asking for the rule a fix must hold, or what could be removed. Among commits that say they answer a review, the share where product code shrinks went from 5% of 278 to 8% of 156, and the median net growth from 9 to 10 lines (`removal.py`; commits picked by their wording, so approximate).

### F6. Faults that escaped (question 6)

*My sorting of 93 issues by who found the fault, `escapes.tsv`.* I read the openings of the issues, not every thread. Trigger labels say what an issue waits for, so they could not be used. The table favours seats: a seat's faults are filed as issues, while a review's are usually answered in the step and never filed.

| Finder | Product (66) | Test (18) | Tool (9) |
|---|---|---|---|
| Blind seat | 28 | – | 1 |
| Builder doing other work | 10 | 3 | 2 |
| Audit, simulation or model search | 8 | – | – |
| Owner | 7 | – | 2 |
| CI or gate | 6 | 14 | 3 |
| Later cold review | 5 | – | 1 |
| Measurement | 1 | 1 | – |
| Live run | 1 | – | – |

**Had a review looked at the code?** In the cases I traced, yes:

- **#419, list rows stack on two lines.** Build W3b's review of 2026-11-29 found nothing. The owner met the fault at his sitting the next day, in an ordinary search by rarity. The cause was one invalid CSS value.
- **#315, #319, a stat's bound and an "Add a column" box.** Both builds were reviewed; a seat found both.
- **#504, #601, the limiter one over and a closure that misses a route.** This is the most reviewed code in the project. A model search and a simulation found them.
- **#546, fetching tabs a fresh listing had dropped.** A live run found it.

The reviewer reads and never runs, and says so: "not verified" stands against run-dependent items in review after review.

### F7. Rules about reviewing, and whether rounds changed (question 7)

*Measured, `rules.py`, by date of first review. Each change's reason is from its commit.*

| Date | Change | What prompted it | Effect |
|---|---|---|---|
| 10-19 | A standing prompt, one command | First practice | – |
| 11-09 | At most three reviews; a fourth is the owner's word | "without a stop, one more round always looks like the safe act" | Builds over three: 4 before, then 1, then none until 12-06 |
| 11-12 | Brief two, spike's brief one | The rule had been bent four times | Brief mean 2.61 to 1.67 |
| 11-25 | Prompt asks for the rule or a removal | The November audit | None visible (F5) |
| 11-27 | A brief gets one | A sealed test: 3 of 21 second-review items still stood, none serious | Brief mean 1.0 |
| 11-29 | A fix under its own issue is its own build | The owner's ruling (#418) | Chains can restart under a new name |
| 12-10 | A finding says who meets it; accepted cases are listed | #531 | P1 per first review 1.27 to 0.34; P3 unchanged at 1.65 |
| 12-22 | A close must name its review or say why none; reviews leave the tree | #537, #539 | Too new |

Build means across the windows: 1.78, 1.55, 1.55, 2.0 (4 builds), 1.40, 1.66, 2.62, 1.74, 2.26. **No rule lowered it for long.** The December 10 change came with a change of subject, so its effect is suggestive only.

**The third-review stop became a routine question.** I found 23 issues asking the owner whether to go on after a third review or a last unreviewed fix. In #411, 413, 485, 494, 497, 500, 508, 522, 525, 531, 533 and 534 the step closed with no further review ("No, it stands"; "close it as it stands"). The others were rebuilt, given one more read, given a whole-history reader, or settled a point of design. Four of the 23 were opened on 2026-12-22 alone.

### F8. Seats against code review (question 8)

*From `SEAT-LEDGER.md`, the seat reports and `escapes.tsv`.*

**The clearest comparison is the desktop window.** Its builds g1 to w5 had 22 cold reviews: no P1, 15 P2, 10 P3. The page seat of 2026-12-01 then reported 18 faults in each of two runs. Of the first run's, 15 were reproduced, 7 fixed at once and 7 left for later. None of the 7 fixed was met again.

- **Only seats find:** a true number read wrongly because its scope is unsaid; no way on from a dead end; silence where a group was dropped; internal words; a control nobody discovers; an answer that is true and no help.
- **Only code review finds:** races; crashes between two writes; damaged stored state; two accounts sharing a name; tests that cannot fail; claims wider than the code.

The overlap is small: the November audit put it at 5 of 17. A seat run cost $3.70 to $4.70 where recorded. The ledger shows no page seat after 2026-12-01, though window work went on to 2026-12-22, including a new sign-in flow that was read six times.

### F9. What reviews cost (question 5)

*Measured, `cost.py`. Answering commits are matched by order and wording, so approximate.*

- **Text:** 2,775,976 bytes of reviews, median 2,257 each.
- **Commits:** 850 of 4,018 since 2026-10-19 touch only `roadmap/reviews/` (`save_commits.sh`), 21%. The November audit said 26% from 11-10. Its window and method differ.
- **Time:** from the first review saved to the last answer, median 0.13 hours, 90th percentile 1.2 hours. Review does not add days, except where it waits for the owner.
- **Lines, 775 commits answering 512 build reviews:** product +22,883 −11,760; tests +29,095 −9,430; tools +5,552 −2,803; rules text +264 −211.

The November and December audits said review "can only add". By my count it is about two lines added for each removed in product code and three for one in tests. That is strong growth, but "only" is too strong.

**Steps with no review** (`steps.py`): 32 of 242 closes. Nearly all changed only tests, documents or process, so they are not a control group. One came back: `web-312` (a browser test, 2026-11-23) as #328 on 2026-11-26. C175 says of unreviewed rounds that they "let through none found later"; this is a small counterexample, later than the sentence.

### F10. `REVIEW-CHECKLIST.md` (question 9)

64 rows on 2026-10-20, 70 on 10-27, 74 on 11-02, 76 on 11-11, 75 now. Closed to new rows on 2026-11-26 (`649e80ca2`).

The standing prompt sends every build review to it, yet 17 of 877 reviews name a row or shape from it in words, and 13 give its file name. The November reading audit found 3 of 138, and 9 of 40 builders reading part of it. **By contrast the prompt's own 11 numbered shapes are cited constantly:** shape 1 is cited 592 times, shape 3 307, shape 2 279. A reviewer could be reading the file silently; the record cannot show that.

## 3. What surprised me

- **How fast it is.** I expected review to cost days. Whole chains fit inside an hour.
- **How far the brief's review was cut with no visible harm.** The share of first build reviews with a P1 or P2 was 50% and 44% in the two windows after the cut, no higher than before it, and rose only with the lanes work. The owner agreed on 2026-12-06 to keep it at one (#467).
- **Yet the one brief review now carries more.** Findings that change what gets built rose from about 3 to 4 per brief review (W46–49) to between 5 and 9 (W50–52).
- **The saved reviews became an input.** They were kept as a record, and turned out to be what makes a whole-history reading possible.

## 4. What this lens cannot see

- **What would have happened without review.** There is no comparison group.
- **Findings refused, or faults the reviewer missed that nobody has met.**
- **Whether severity is steady.** Labels are the reviewer's, and the model behind them is mostly unrecorded.
- **The effect of knowing a review is coming** on how a builder works.
- **Tokens and money** for cold reviews; I found no record in the tree.
- **Before 2026-10-19,** except through commit messages.
- **The owner's attention.** I can count his stops, not what each cost him.

## 5. Cases

### Should have gone and did not

- **C175's reason sentence** (what is reviewed; written 2026-11-09, `8bd924bb6`). Both halves are now contradicted by the record (F2, F9). The rule may be right; its stated evidence is not.
- **`REVIEW-CHECKLIST.md` on every review's reading path.** Closed to new rows on 2026-11-26 with its use already measured as slight, and still named in the prompt.
- **The third-review stop as an open question to the owner** (C176, the count of reviews). In 12 of the 23 issues the step simply closed. The limit does work; asking him each time looks like the part that has outlived its use.

### Left

- **A brief's second and third reviews.** Gone 2026-11-27 (`7ecbd1b17`), after a sealed test. This is the best-evidenced retirement I met.
- **"The smallest fix" in the review prompt.** Gone 2026-11-25 (`6062ff90c`), after an audit. Little changed in the fixes.
- **A copy of the prompt saved beside each review.** 108 were saved, 103 of them from 2026-10-31 to 11-07. The practice then stopped, apart from three on 12-05.
- **The main account** (a product feature, not a rule; C187). Backed out by the owner on 2026-11-11 (`69602ff14`) as "a hidden state that will be easy for people with multiple accounts to mix up". Reviews had worked on its details. Its removal came from outside the loop.
- **A route closed for good** (part of C190). Built and reviewed three times on 2026-11-18 under #288, removed the same evening under #291 (`9ca22041a`).

### Look dead and carry weight

- **The review of a fix round.** It looks like polishing, and most of its findings are on the last fix. It also holds 37% of all P1s.
- **A review saved whole in its own commit.** A fifth of all commits, and nobody reads most of them again. They fed the whole-history readings on place-473 and process-540, and every number here.
- **The seat's second run.** It looks like a repeat. On 2026-12-01 it showed the 7 fixes held, and it reported 18 faults of its own.
- **"Not verified" at the foot of a review.** It reads as boilerplate. It marks the region most escaped faults came from: what has to be run.

## 6. What I would do (mine)

1. **Replace the third cold review of a build with one reading that has the whole history,** and ask it what to remove. Try it on ten builds and compare the net lines and what later turns up.
2. **Let a session close after that reading** when nothing left would be met in ordinary use and nothing touches GGG, the store or the wire. Tell the owner; do not ask him.
3. **Sit a seat after each window step that changes what a person sees,** before a second cold review of it.
4. **Take `REVIEW-CHECKLIST.md` off the prompt** for twenty reviews and see whether anything changes.
5. **Correct C175's reason,** and record the reviewing model on each review's first line.
6. **Answer a finding no wider than the finding.** Where the answer needs the word "never" or "every", stop and ask whether the case can be accepted.
