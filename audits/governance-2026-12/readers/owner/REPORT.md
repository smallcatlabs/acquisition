# The owner's seat

Reader's report, 2026-12-22. Issue times are UTC; commit dates are local. "Mine" marks judgment.

## 1. Summary

1. **Nearly half of what is put to the owner is how the work is run, and that share has not fallen.** Of 124 issues labelled `trigger:ruling`, 91 ask and 33 record a decision a session took. Of the 91, 44 (48%) are rules, gate, briefs or a build stopped at its review count; 28 (31%) need something only the owner has. By period the first share is 53, 44, 52 and 44%, although three grants in that time moved such matters to sessions.
2. **The review stop is a signature.** Work stopped at a third review came to the owner 21 times (#629, filed under product, included). In 16 it closed or landed with no further cold review, as recommended. The value was in the other few, when the owner asked for a different kind of look.
3. **Filing a delegated decision for the owner has never led to a reversal.** 33 filed, none reopened. That is trust or an unread pile; the record cannot say which.
4. **Large turns begin with the owner.** Of 29 I list, 17 began with the owner's own word, 5 with an answer to a session's question, 2 with a session; 5 are unclear. Every study of how the project is run began with the owner.
5. **The one standing guard on quality has been crossed, and I found no record that the owner was told.** The November rebuild promised that serious findings per build review would not rise. "The guard holds" was recorded on 2026-12-02. A later count reads 0.98 per step's first review before 11-27 and 2.05 from 12-07. It stands in a close message and a comment on #442, which is not on the road and not marked for the owner. It may be stricter reviewing and not worse work; nobody has settled that.
6. **No report tells the owner how the product stands for a player.** Closes say what one step changed. The best statement of the product's state is the owner's own, after sitting at the window on 2026-12-22: "a good technical mvp suitable for development, but it's not ready for users yet".
7. **The owner learns late what is known below.** That evening the owner could not tell whether a new account needs a terminal. It does, and sessions had written it down.
8. **The line of authority moved toward sessions almost every time, on a session's proposal and a one-line yes.** The one move back (wire changes) followed an experiment in which 15 of 15 sessions changed the protocol unasked.
9. **C170 (who decides) mixes a board's matters with a manager's.** Invariants, GGG, the store, scope and who decides are a board's. Gate stages and review counts are management's, and they make up most of the traffic. What a player meets, where the owner's answers carry most, is not on the list.

## 2. Findings

### The 124 ruling issues

`rulings.py` holds the hand classification and writes `rulings.tsv` (opened, closed, hours, kind, class, answer). I read all 124 whole. The label dates from 2026-11-09; earlier rulings are only in commits. Another 24 issues carried the label and lost it (repository events); they are not counted. The owner also rules outside the label: 733 commit messages since 2026-08-15 quote the owner (`quotes.py`, then trimmed by hand).

| Questions opened | n | needs the owner (product, GGG, store) | boundary or program shape | how work is run | review stop | median hours open |
| --- | --- | --- | --- | --- | --- | --- |
| 11-09 to 11-23 | 15 | 4 | 3 | 7 | 1 | 8.3 |
| 11-24 to 12-05 | 27 | 9 | 6 | 9 | 3 | 0.8 |
| 12-06 to 12-16 | 31 | 10 | 5 | 3 | 13 | 1.2 |
| 12-17 to 12-22 | 18 | 5 | 5 | 5 | 3 | 115 |
| all | 91 | 28 | 19 | 24 | 20 | 2.6 |

- *Waits.* The first batch, filed as lists, waited 11 to 14 days. Put singly, the same matters were answered in minutes (`audits/meta-2026-11/reports/owner-interface.md` measured this from private transcripts; the issue times agree). Ten questions filed together on 12-17 waited five days, so the batch effect came back.
- *What the wait cannot show.* Eight questions were closed within five minutes of opening: the answer was given in a session and the issue is its record.
- *Answers.* 65 of 91 took the recommended or proposed answer, 7 took it and added something, 11 chose otherwise, 3 fit neither, 4 were overtaken and 1 is open (#477, the alpha.2 cut). For #595, #596, #599 and #600 I compared with the issue's own text; the recommendation may have changed before the owner answered.
- *Where sorting was hard.* I put invariant wording under "boundary": the owner must own it, yet the owner answered "For 511 I agree with option A". Some product questions (#406, counts in a tree; #629, a refusal's words) a manager could have settled. Moving such cases shifts the shares by a few points, not the finding.
- *Quality of the question.* Several were asked from a wrong account of the code: #199, #213 and #219 (found on 11-20), #342 (re-put after an answer), #570 (corrected before one). Of 53 decisions held in 19 open issues on 11-20, 17 needed the owner's thought (9a67168b0).

**Delegated decisions.** 27 of 33 were closed within five minutes of opening. None shows a reopen event. Eight changed what a player or agent meets, among them login from the window (#611) and a reversed "Not doing" line (#486). Five changed the wire or the daemon's status (#498, #513, #514, #515, #526) before such changes were reserved.

### Reversals, and "you decide"

The owner has reversed or overridden sessions, mostly on what a person sees or on added machinery:

- #224, 2026-11-20: four standing defaults of the frontends, all four ticked for change.
- #246, 2026-11-11: the main account, approved, built and reviewed three times, then "Let's step back for a second. What if we make the account a required parameter?" The owner's own yes was reversed too.
- C190 (a closed route), 2026-11-18: a state a session had added beyond the ruling. "Yes, strip it" (8109cd865).
- #240, 2026-11-10: "#240 is not approved."
- #434, 2026-12-02: a fourth option in place of the three offered.
- #507, 2026-12-09: "yes, take the smaller form", against the recommendation.
- #595, #596 and #600, 2026-12-22: a second judge, a loosened test rule and a test budget, all declined.

The pattern is one instinct: less machinery. An earlier look (`owner-interface.md`) found the same and I agree.

The owner has handed decisions back at least 14 times. Examples: "the MCP is meant as an agentic interface, not mine, so I would rather let you decide" (2026-10-10, 24cda1663); "i dont have a technical opinion on the plan question" (10-13, 188b0ae37); "I'd prefer an agentic ruling" (10-30, 3adc7d82d); "i agree agents should own their own rulebook" (11-25); "you should have ownership of how this governance works" (12-06, c543b5dad). Those two last cover most of the "how work is run" questions that came afterwards.

### The owner's unprompted acts

`course-changes.tsv` lists 29 large turns with the evidence for each origin. The list is mine and a different list would give other shares. It leans toward the owner, since messages say "the owner asked" and seldom say "I proposed".

- *Studies and clean-ups:* the assessment after the alpha (10-19), the blank-slate read (10-26), the test shape (10-29), the governance audit (11-09), removals (11-18), the whole-project review (11-24), the method (11-25), the reading (11-26), a simpler daemon (12-05), governance again (12-06), agent-facing text (12-11), this study. All twelve came from the owner.
- *What they led to:* C170 to C185 and a road cut from 59,270 bytes; five removals; C171's run of a series on one yes; the road as issue numbers. One, the simpler daemon, ended by keeping what existed.
- *Counter-evidence:* a session proposed the road as numbers, and an experiment produced the wire rule. Sessions propose well inside a study the owner has opened.

An earlier count (`audits/governance-2026-12/README.md`) of 44 changes of order or scope had 13 unprompted, 22 as answers and 5 by a session alone. It counts finer moves, so its lower share fits mine. It also saw what I saw: the owner "has been the only removal force".

### How the line of authority moved

| Date | Move | Prompted by |
| --- | --- | --- |
| 08-16 | Owner holds "invariants, protocol, core API surface"; agents own internals (69125a5bc) | first context file |
| 10-20 | Agent-facing design is the session's, written down (5862a1e21) | a blind reader noting it lived only in a session's memory, though granted on 10-10 |
| 11-09 | C170 lists classes; C171 (commit and push on green) | the owner's audit, a session's draft |
| 11-20 | Clear cases taken and filed closed (9a67168b0) | a session's reading of the queue |
| 11-25 | Registry wording leaves the owner's classes (6062ff90c) | the method review |
| 11-26 | How work is run is the session's; scope, who decides and review counts named as the owner's (b2cd41a8f); one yes per series (e42d6bfa6) | two studies |
| 12-06 | Sessions own governance outside the classes (c543b5dad) | the owner's own words |
| 12-12 | Sessions run bounded live runs (C228, a session's live run) | a session's question |
| 12-22 | Wire changes always wait (bdabdfbc3) | an experiment for #538 |

On 12-06 the session noted that the grant "arguably covers" gate stages and review counts, and left both with the owner. The 16 review stops filed from 12-07 on followed from that reading. C170 grew from 732 to 1,343 bytes on the way.

### What reports reach the owner

I read ten closes spread over the 242 `Step:` closes, then the openings of every twelfth (20), and ran a keyword proxy over all (`closes.py`).

| Closes | n | a line on what a player or agent meets, in the first two paragraphs | mentions decisions waiting |
| --- | --- | --- | --- |
| to 11-25 | 79 | 2 (3%) | 75 (95%) |
| 11-26 to 12-05 | 61 | 18 (30%) | 49 (80%) |
| 12-06 on | 102 | 56 (55%) | 65 (64%) |

- C171's sentence asking for plain words (11-26) visibly changed the closes. That is a rule working. The proxy misses other phrasings, so read the trend.
- The rest of a close is evidence for a reviewer: test names, hashes, done-when lines. The median is about 3 to 4 KB.
- To learn how the product stands, a board member would have to join `README.md`'s author's note, 114 open issues, #477's table, #302 and the sitting notes. No single page says what a new player can do, what stops them and what changed since the alpha.
- The private session messages may do better. I could not see them.

### What the owner learned late

- **The terminal.** Sitting at the window on 12-22: "I actually wasn't able to figure out if I needed to run a command line" (#302). The answer was yes: the sync policy is written only at a terminal. #614 had said so the same day, and the owner had ticked "The sync policy" as a wanted page on 11-20. #477's list of what is left before alpha.2 does not mention it.
- **A retired gate stage kept.** The owner retired `artifacts` on 10-29; sessions kept it for good reason; it surfaced in #225 on 11-10 and was ruled on 11-23.
- **An added state.** C190's closed-for-good route was learned of after it was built.
- **Governance growth.** 793 of 1,603 commits in three weeks touched only governance. The owner's suspicion found it, not a report.
- **Wire changes.** Filed closed for weeks before the experiment made the question plain.
- **A landing against instructions.** #606 landed after a third review that found faults, though the rule and the owner's overnight prompt said stop. The session reported it plainly, which is to its credit.
- **Promised counts.** #478 promised counts on the road's new form. The owner's read came; its closing comment says the count "was not made".

### What "review performance" stands on

| Measure | Who makes it | Independent? |
| --- | --- | --- |
| Gate and tests | sessions write and choose them | no |
| CI on two platforms | runs by itself, on checks sessions wrote | partly |
| Codex cold reviews | another vendor's model; sessions write the prompt, grade nothing, answer the findings | the most independent routine one |
| Serious findings per review | counted by sessions from those reviews | partly, and it is read by no one outside |
| Ledgers, closes, audits | sessions | no |
| The owner's sittings | the owner | yes |
| Use by others | 29 archive downloads of alpha.1 by 12-22 (`gh release view`); one outside comment in the tracker, an offer of a service | yes, and nearly empty |

In December's fetched runs on `main`, the Linux gate has 159 successes, 14 failures and 124 cancelled; Windows 173, 10 and 111 (`gh run list`, latest 1,000 runs). CI cannot say whether the product is good.

The guard deserves its own line. #220 set it on 11-10 as the check that a lighter process "did not cost quality", with a remedy if it was crossed. 42710b6ac read it as holding. ccc9afa54 (12-22) says the reading trial's condition "did not hold, and the rule is kept all the same", with fair reasons: other kinds of work, longer reviews. #442, which would settle it, has been open since 12-02 without being worked. This is a performance signal for a board, and it was handled by the party being measured.

### The rulings read as a delegation of authority

| Text | Board's | Management's |
| --- | --- | --- |
| C170 (who decides) | invariants; the store and live API; scope; who decides; the wire, as a compatibility promise | gate stages; how many reviews |
| C171 (commit and push on green) | that work may be published without asking | commit size, when the gate runs |
| C172 (which model does what) | the budget, if it is money | the assignment of models |
| C176 (count of reviews) | nothing, or a spending limit | all of it |
| C179 (what reaches the owner) | that decisions are findable | the title format, one issue each, a count at each close |
| C203 (one plain question) | all of it: it is the board's own demand on its papers | |

Missing from all six: what the owner is to be *told*, how often, and by what measure sessions are judged. "Scope" is undefined. What a player meets falls to sessions by silence, though sessions do bring many such questions. An earlier study called that class unowned; its skeptic answered that "a session decides everything else" covers it. I agree with the skeptic on the text and with the study on where the owner's word changes most.

Against the owner's statement of 2026-12-22 (sessions run by a chief executive, the owner as board, to "guide you, review performance, adjust policies, and help with strategic decisions"): guiding and adjusting policy happen. Strategic decisions happen, usually because the owner starts them. Reviewing performance has almost nothing to stand on.

## 3. What surprised me

- The share of process questions stayed level through three grants meant to shrink it. As one kind was granted away, the review stop took its place.
- On #548, #609, #614 and #615 the owner asked for a look aimed at reframing. For #615 it removed a private file format and 17 damaged-file cases; for place-473 it led to seven cuts. The owner's request did more than the stop that prompted it.
- My first read (`FIRST-READ.md`) held up, except that I had expected the closes to be worse: they improved measurably.

## 4. What my lens cannot see

- Session chat and transcripts, where most asks and reports happen. A thing "not told" here means not found in commits or issues.
- The owner's hand from a session's: both commit and comment under one identity.
- Whether a closed issue was read.
- Quotes are chosen by sessions, so doubt or irritation may be under-recorded.
- Whether a "yes" was informed. I also classified alone, with no second reader.

## 5. Cases

**Should have gone and did not**

1. *The owner's word after a third review (C176, the count of reviews).* 21 asks, #264 a brief and the rest builds; twelve answered by the plain recommended close, for example #497, #508, #522, #531, #533, #534. The stop is useful; the ask is not.
2. *Filing a taken decision as a closed issue (C179, what reaches the owner).* 33 filed, 0 reopened. In the #538 experiment, sessions given the entry file queued such an issue while building the very change that should have been asked.
3. *"Each close says how many are open" (C179).* By my proxy it fell from 95% to 64% of closes, with no harm I found. The label's list gives the number.

**Left**

1. *Asking to commit and push.* Ended by C171 on 2026-11-09. The method review counted 46 such asks a week falling to none, with no reversal.
2. *A second review of a brief.* Ended by #355 on 2026-11-27 (7ecbd1b17), after sealed reviews showed 18 of 21 items already met by the build's own review. The best-evidenced retirement I found.
3. *The road's byte cap and its prune rule C214.* The rule entered and left on 2026-12-06, when the road became issue numbers (C180, the road's order). The owner's read on 12-08: "so far it's working well."

**Look dead and carry weight**

1. *C179's clause that a question about the code names the test that shows it.* No code or test cites it. It stopped #213 from reaching the owner on 11-20, because no test showed the case.
2. *The gate's `artifacts` stage.* One failure in 280 full runs (42710b6ac) and once retired by the owner. It costs about a second and holds the rule that no build is owed after a test run; `features` was found not to hold it (#225). Its weight is modest.

I found no third I would defend.

## 6. What I would do (mine)

1. Take the review count and gate stages out of the owner's classes. At a third failing review, a session orders one reframing look, then lands, parks or cuts, and reports.
2. Stop filing taken decisions one by one. Give the owner a short monthly list of the few that changed what a player meets.
3. Write one page for the board, replaced and never appended: what a new player can do today, what stops them, what changed, what sessions got wrong, and the guard's number.
4. Have the performance numbers defined by the owner and read by someone who did not do the work. Start with #442.
5. Add "what a person meets for the first time" to what the owner is shown, at a sitting and not as an issue. Sittings found the most for the least.
6. Put #302 beside #477 and ask the owner whether alpha.2 should ship before a new account can fetch from the window.
