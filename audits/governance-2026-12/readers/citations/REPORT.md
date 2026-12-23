# What uses a rule after it is born

Citations lens, 2026-12-22, at `040270a10`. Tables and scripts are beside this file; `run.sh` lists the commands in order. **[M]** is counted by a script, **[H]** is my hand reading, **[I]** is inferred.

## 1. Summary

1. **Being cited says almost nothing here.** All 237 rulings are named somewhere in the record, and commits alone name one 5,304 times. I read the sentences: 96 rulings have been seen to turn something (a finding, a refusal, dropped or rebuilt work), 70 were weighed as a reason or gave way themselves, and 71 were only ever named. [M, H]
2. **The rulings with nothing behind them are not the dead ones.** 31 of 181 live rulings say `Pinned: nothing yet`, and 17 of those 31 have turned work. 36 of the 44 live rulings that never turned anything are held by a test or a check: built once, then quiet. [M, H]
3. **Deciding is concentrated in rules about the work, not the product.** Of findings in saved reviews that rest on a ruling, one rule has 39 of 186: a brief carries commands, never their output (C174). 28 of the 39 were marked "wording", meaning they changed nothing that got built. 150 of 237 rulings have never stood under a review finding. [M]
4. **Broken rules are found by a fresh reader, not by their holder.** None of the 17 breaches I dated was found by the ruling's own pin. Audits found 7, outside reviews 6, seats 2, a census 1, a builder 1. The time from ruling to discovery ran from 0 to 86 days. [H]
5. **The project's own document checks have never been seen to fail in CI.** In 200 failed runs, what failed was tests, dependencies, lints, docs builds and the checks' own breaker scripts. No failure of the docs, architecture, trade or registry check was found. The committer check has not failed in 765 runs. These checks do fire locally, but a local refusal leaves a trace only if someone writes it down. [M]
6. **A rule can be obeyed with no trace, so silence misleads.** Until 2026-12-22, 6 of 220 step closes carried a line saying they were reviewed. The project's own count of the last 60 closes found 56 had a saved review and never said so. A count of traces would have called that rule dead. [M]
7. **A rule can be followed exactly and still be wrong.** In a trial recorded on 2026-12-22, all fifteen sessions built without asking and fourteen changed the daemon's protocol, as the delegation ruling (C170) let them. No citation count could have shown that. [project's trial, #616]
8. **The clearest dead weight is small:** C181 (dates are advisory) and three unbuilt pricing rulings from 2026-09-03 (C71, C73, C75). The heavier cost is the review checklist: 75 rows, of which 66 are named in no saved review. [M]

## 2. Findings

### 2.1 Where citations are (question 1)

`rulings.tsv` has one row a ruling; `tree.tsv` has the tree at HEAD.

| Surface | (source, ruling) pairs | Most named | Named in none |
| --- | --- | --- | --- |
| Commit messages since 2026-09-02 | 5,304 | C176 307, C53 149, C175 98, C137 87, C154 78 | 0 |
| Briefs | 2,635 | C122 127, C154 102, C153 96, C46 79, C116 75 | 14 |
| Issues, with comments | 1,062 | C170 42, C179 32, C154 30, C176 30, C175 25 | 9 |
| Saved reviews | 468, in 229 of 882 | C174 39, C154 21, C53 17, C16 9 | 87 |

- Tests: 1,267 of 2,249 test functions cite an id, C53 (output levels) in 96 of them. 50 live rulings are cited by no test.
- By month, commits naming any ruling: September 249, October 631, November 828, December 623 (to the 22nd).
- Part of this is manufactured. `docs-check` prints a note naming uncited rulings, and #334 and #337 are work done to give rulings a citation. Brief templates repeat C122, C153 and C154. About a quarter of commit citations are upkeep of the registry itself.
- Reviews of builds seldom use ids: 29 of 272 in November, 51 of 247 in December. Reviews of briefs do: 63 of 118, then 44 of 49. A ruling therefore acts mostly on the plan, before code.

**Invariants and principles** (`invariants.out`): invariant 1 is named in 32 commits, 22 issues and 11 reviews; 2 in 13, 9 and 3; 3 in 17, 21 and 6; 4 in 13, 3 and 2; 5 in 14, 12 and 2. Invariant 3 (never retry through a block) carried a brief finding that changed what was built (`0bdad77b`). Principles P4, P5 and P6 are named in 7, 11 and 13 commits, almost all before November. P1 to P3 cannot be counted: they share names with review severities.

### 2.2 Deciding against mentioning (questions 2 and 8)

**How told apart.** A script kept 1,221 sentences whose grammar ties a conflict or a command to an id ("contradicts C172", "C84 refused it"). I read up to five for each ruling and searched again for about 130 that had few. `coding.tsv` gives each ruling 2, 1 or 0 and the commit or issue it rests on.

**How sure.**
- A looser pattern failed on commits: in a random 50, about 15 truly decided. On reviews, about 34 of a random 40 did. Counts of deciding are therefore given for reviews only.
- A 2 rests on one source each. I re-read 20 drawn at random: 17 showed their sentence in the narrow table and supported the code; 3 came from the second search and were not re-read.
- A 0 is weak. Reviewers often describe a breach without the id, so 71 is an upper bound.

| Area (retired included) | turned work | weighed | only named |
| --- | --- | --- | --- |
| cross-cutting | 10 | 6 | 2 |
| process | 15 | 5 | 8 |
| frontends | 19 | 7 | 3 |
| daemon | 18 | 16 | 12 |
| network | 9 | 12 | 11 |
| store | 9 | 8 | 7 |
| search | 8 | 7 | 10 |
| plans | 3 | 5 | 4 |
| pricing | 2 | 3 | 10 |
| trade | 3 | 1 | 3 |
| ci | 0 | 0 | 1 |

**Concentration.** In reviews the top five rulings carry 34% of findings that rest on one: C174 39, C154 9, C53 8, then C213, C176, C16 and C137 at 4 each. 87 rulings have at least one and 150 have none. Across every surface the narrow sentences are led by C176 (how many reviews) 87, C174 70, C175 (what is reviewed) 43, C170 (who decides) 42 and C53 36. C53 is the only product ruling in that group.

The large quiet group is product behaviour: pricing, network and search rulings built once and held by tests.

### 2.3 Silence, and a test for it (question 3)

Leaving out lists, bare names and upkeep, 8 live rulings went unnamed in prose for four weeks or more: C4, C9, C11, C30, C41, C55, C72 and C224. Three have gone eight weeks or have never been named: C41, C55, C224 (C224 dates only from 2026-12-12). No ruling has gone unnamed everywhere for eight weeks. **Silence cannot pick out the dead here.**

**Proposed test.** For each ruling, using the record alone:
- (a) Name the *occasion*: the event at which the rule would act, such as a brief being committed.
- (b) Count occasions before and after its birth, and how many comply.
- (c) No occasions means no verdict. A jump means it is working, however quiet. No change means habit already did it, or it does nothing.
- (d) For a product rule, ask instead whether something that names it would fail.

`silent.py` runs (a) to (c) on nine process rulings:

| Ruling | Occasion | Before | After | Reading |
| --- | --- | --- | --- | --- |
| C154 a retirement names what holds it | commit netting out 3+ tests | 0 of 5 | 23 of 27 | working |
| C174 a brief under 8,000 bytes | brief first committed | 53 of 135 | 138 of 154 | working; median 11,037 to 7,207 bytes |
| C153 findings join a surface | new test files per 100 commits | 6.4 | 1.6 | probably; C122 pulled the same way |
| C175 a close names its review | step close | 6 of 220 | 22 of 22 | the hook of 2026-12-22 works; **the test fails on the rule**, see below |
| C176 three reviews at most | reviewed thing | 162 of 171 | 321 of 333 | no change: already the habit |
| C177 an outside model reviews | commit saving a review | 176 of 323 | 328 of 541 | cannot tell: the message need not name the model |
| C179 a close reports the queue | step close | none | 191 of 242 | working; my pattern is generous |
| C171 commit straight to main | merge commits | 4 in 2,689 | 0 in 2,439 | no visible change |
| C172 which model does what | trailer on briefs | none | design briefs 13 Fable, 0 Opus | consistent; no baseline |

Four more leave no occasion at all: C110, C181, C183, C185. The test is mute on them.

Part (d), on eight product rulings: C11, C72, C224, C4, C30 and C55 have test functions citing them (13, 5, 11, 2, 1 and 2). C41 is held by `arch-check`. C9 (the protocol's transport) is cited by no test, though its Pinned line names a test file. All eight look like working silently.

**Where it failed.**
- C175 is the instructive one. `3f87f448c` read the last 60 closes: 56 had a saved review and no line saying so, 2 had the line, 2 had neither. The rule was being kept; only its trace was missing.
- It cannot separate a rule from whatever else began that day. Seventeen rulings, C169 to C185, date from 2026-11-09, and all but C169 are process rules.
- C154's baseline is five commits.

### 2.4 What holds each property (question 4)

`holders.tsv` classes each live ruling by its own Pinned line. That is the claim, not a proof.

| Named holder | Live rulings |
| --- | --- |
| A test alone | 121 |
| A dependency edge or lexical check, 11 of them with a test as well | 20 |
| Another tool, lint or hook, some with a test | 8 |
| Nothing yet | 31, and part of C202 |

- **31 are held only by being read**, 17 of them in the process area. Of that area's live rulings only C178, C180 and C228 name a holder.
- Two of the 31 understate themselves. C175 is now held in part by the commit hook. C155 (where CI runs) is carried by a workflow expression with no check behind it; #254 asks for one.
- Every named test and path exists: `bothy.py check` enforces it, and I confirmed the tokens (`pins.py`).
- **Existing is not holding.** I read a seeded 16 against the tree. C24, C39, C47, C74, C144, C148, C193 and C231 look well held. Four hold less than they say:
  - C28 (one store read in the daemon): the pin holds edges, not "never looks inside a body".
  - C58 (realm): wire and store only.
  - C78 (price receipts): only the interim, since the rest is unbuilt (#48).
  - C112 (owner of a world): I found no test of the ownership clause in the file it names.
  - The other four I checked for existence and found nothing to say against.
- Outside the sample, C12 (a frontend uses two surfaces only) is pinned to `wire.rs`, which fixes message shapes and could not notice a third channel.

### 2.5 Has the machine fired? (question 5)

**In CI** (`cifail.tsv`; `gh run list`, at most 1,000 runs a workflow, so gate history starts 2026-11-08):

| Workflow | Success | Cancelled | Failure |
| --- | --- | --- | --- |
| Linux gate | 525 | 413 | 59 |
| Windows gate | 564 | 394 | 40 |
| Breakers | 27 | | 2 |
| Weekly mutation run | 7 | | 8 |
| Committer check | 763 | 2 | 0 |

- 73 distinct tests failed, mostly on timing or platform. Tests named for a ruling did fail: C156, C147, C113, C11, C204, C53, C144.
- I found no failure of the docs, architecture, trade, registry or format step. The local gate runs first, so this is what success would look like too.

**Locally, as told in commit messages:**
- `docs-check` refused real work at least six times: `2f9537527`, `0070fafae`, `c0d4f1070`, `febf46670`, `7a72de859`, `9241b67a6`.
- `arch-check` refused a browser crate that brought an HTTP client (C1, C169; 2026-11-12, `c65ae22dc`) and a stale mutation line (C200; 2026-12-09, `b877d4a73`).
- In the product, the version handshake (C84) stopped a real mismatch on 2026-09-10 (`4a74bd6ed`) and again on 2026-10-27 (`9dfbb4fda`). The page guard (C138) refused the project's own forms (2026-10-25, `c1ec14112`).

**Never seen to fire on real work:** the committer check, the commit-msg and pre-push hooks, and `arch-check` checks 10, 11, 12, 14, 17, 18 and 19. That is absence of a record. The gate's own log of verdicts would settle it and was outside my limits.

### 2.6 Violations (question 6)

`violations.tsv` holds 17 with dates. "Days" runs from ruling to discovery, so it is an upper bound on how long the breach stood, except for C87.

| Ruling | Found | Days | By |
| --- | --- | --- | --- |
| C53 no escapes off a terminal: `acq demo` | 2026-11-27 (#338) | 86 | census reading entries against code |
| C54 a fetch owns contents only: tab names overwritten | 2026-11-09 (#205) | 68 | audit |
| C11 one JSON document per answer | 2026-10-13 | 41 | seat |
| C116 no internal words in a refusal | 2026-11-11 (#234) | 24 | audit |
| C133 one exit: a submit races the stop | 2026-11-09 (#209) | 18 | audit |
| C148 no credential I/O on a request task | 2026-11-04 | 9 | outside review |
| C87 a rejected bearer is dead | 2026-10-27 | 0 | outside review, same day C135's change broke it |

- **More than once:** C53, C116, C122, C133, C137, C134 and, by far the most, C174.
- **Repeats stopped after a structure in one case I can show.** C122 (one test harness) was found bypassed on 2026-10-26 (#87) and again on 2026-10-28, when a check replaced the reading (`4edbb709a`). I found no later breach.
- **Finding is not fixing.** C163 (ages beside epochs) was known unmet from 2026-11-09 and met on 2026-12-08. A C216 breach (#605) is open, judged small.
- **Sometimes the ruling was wrong and moved to the code:** C20 on a failed probe (2026-11-27, `8f0e7a807`) and C28 on the daemon's store read (2026-11-04, `ccb5c360c`).

### 2.7 Checklist and skills (question 7)

**`REVIEW-CHECKLIST.md`**: 75 rows. The file is named in 67 commits, 17 issues and 13 of 882 reviews. By row title, 66 rows appear in no review (`shapes.tsv`), though a reviewer may use a row without its title. The most reused in commits are "A second maker" (11), "A claim wider than its evidence" (10), and "A claim the code did not make" and "A sibling sentence left standing" (9 each). It has taken no new row by rule since 2026-11-26.

The eleven numbered shapes in the review prompt are what reviewers use: 433 of 882 reviews name one by number. Shape 1 is in 310, shape 3 in 188, shape 2 in 174. Shape 9 is in 3 and shape 5 in 13.

**Skills**, by commits naming each: live-run 62, session-close 53, seat 36, mock-session 23, cold-review 22, site-sitting 16, research-track 11. Research-track has been named twice since October. I could not measure steps singly: a step followed leaves no mark. The one step I could test, naming the review at a close, was skipped almost always until a hook asked for it.

### 2.8 Against earlier looks (read after `FIRST-READ.md`)

- **2026-11-26, findings against rules** (`audits/reading-2026-11/`): 3 of 138 build and fix reviews cited an id. I get 11% for November with a wider net; the direction agrees. It also found that 9 of 45 serious findings broke a ruling, and only one review named the ruling. That is the best measure of how far my counts fall short.
- **2026-11-27, retirement census**: its readers found about thirty places where an entry and the code disagree. My longest-standing breach came from there. I agree that reading entries against code finds what tests do not.
- **2026-12-11, prose audit**: "Prose is needed exactly where an obligation is silent when skipped." C175 agrees, with an addition: prose got the review done, and only the hook got it recorded.
- **2026-12-06, governance investigation**: "nothing retires" no longer holds for the registry, with 56 retired. It still holds for test files: 2 deleted under `crates/*/tests/` since September.

`FIRST-READ.md` stands as written and has two slips, corrected here: 17 process rulings are unpinned, not 21, and fourteen of the fifteen sessions changed the protocol, not all.

## 3. What surprised me

- Unpinned rulings turned work more often (17 of 31) than test-held ones did (61 of 138). Part of this is that process rules act in text, where I can see them.
- The most violated rule is one whose breaches mostly do not matter.
- A single check run once by a reader (entries against code) beat every standing check at finding old breaches.
- Fourteen of fifteen sessions making the same protocol change unasked was the sign of a fault in the rule, not in the sessions.

## 4. What this lens cannot see

- **Obedience.** A rule read and followed leaves nothing. Every "only named" may be one of these.
- **Local refusals**, unless told. The gate's verdict log and all session transcripts were off limits.
- **Breaches described without the id.**
- **Cause.** Before and after is not a trial.
- **My own coding.** One reader, no second coder, no measured recall.
- 9 of 190 failure logs could not be fetched. Some audits number their own sections "C2" or "C8", which adds a few false citations.

## 5. Cases

**Should have gone, by my evidence**
- **C181**, a milestone's date is advisory (2026-11-09). No test, comment, tool or finding has used it; its only prose use is its birth.
- **C71, C73, C75**, the price plan, the legacy import and where pricing lives (2026-09-03). C71 and C73 are unbuilt and C73's import is on the "Not doing" list; all three are pinned to nothing and have turned nothing. #48 already holds the work.
- **The committer check in CI** (2026-11-10, `cc82e750f`), if judged on firing: 0 of 765. Against that, `3f87f448c` has since made it the backstop for closes.

**Left**
- **C214**, the road's prune. Ruled 2026-12-06 (`2d33d3b8a`), removed the same day (`e2600c63a`) when the road became a list of numbers and there was nothing to prune.
- **C184 and C186**, retired 2026-11-26 to the hook and workflow that hold them (`51f2e4f9b`), with five others.
- **C20**, the probe rule. Corrected to match the code on 2026-11-27, then replaced by C223 in December.

**Look dead, carry weight**
- **C200**, an excluded mutant names a line that holds. Retired to a comment on a check, and refused a real stale line on 2026-12-09 (`b877d4a73`).
- **C191**, `acq web` is never reshaped into a desktop app. Pinned to nothing, no test. On 2026-11-27 it had already ruled out one of the options put to the owner (`368c6ceaa`).
- **C169 with C1**, one TLS stack and one HTTP client. Quiet since birth, then kept out a browser crate on 2026-11-12, and a small hand-written client took its place.

## 6. What I would do (mine, optional)

1. Have the gate write one tracked line when a check refuses something. Without it no one can say which checks earn their place.
2. Stop counting citations as life, and drop the note that asks for them.
3. Repeat the entries-against-code reading on a schedule, a few entries at a time. It found the oldest breaches.
4. Give a process rule a trace when it is made, as the close hook now does, or accept that it cannot be judged.
5. Move C71, C73 and C75 into #48, and C181 to a line in the road or nowhere.
6. Cut the checklist to the rows no test holds.
