# Revision of chapters 8 and 9 after the outside attack

Chapters, in the case-study worktree under `docs/agentic-development/part-two/`:
`08-what-the-seven-show-together.md`, now 339 lines (was 340), and
`09-for-each-reader.md`, now 319 lines (was 278). 72 columns, no em dashes, section order
kept. Not committed. Working files under `synthesis/revise89/`: `08-before.md` and
`09-before.md` (the chapters as I found them), `08-draft.md`, `09-draft.md` (unwrapped),
`08-wrapped.md`, `09-wrapped.md` (what was installed). Wrapper: `scripts/reflow72.py`
(words unchanged; checked by a word-for-word diff of draft against wrapped).

Re-run for this revision: `scripts/tally.py` (46 tested: 11 stood, 22 narrowed, 8 fell, 4
not separated, 1 other; surprises 30 counts: 21 held, 8 narrowed, 1 untested; 9
comparisons: 2 held, 4 narrowed, 3 fell; 5 intent: 4 fell, 1 narrowed), matched;
`scripts/stakeholder_messages.py`, matched its stored output (25 in range, 22 sessions).
Checked by hand: `prior-vs-verdict.txt`, `reports/outward-verified.tsv` (66 rows: 40, 18,
3, 4, 1), the seven `revision.md` tallies, the owner's message of 3 December in
`evidence/transcripts/owner-messages.jsonl`, the design paper at the freeze
(`roadmap/briefs/hindsight-4-design.md` lines 10 to 16), the time of the "waits on the 3.30
tables" message (2026-11-20, so 19 November on the owner's clock), the 12 removal
offers in `cases/forgetting/ask_removals_hand.tsv`, and which outside model drew the fresh
design (`outside-design/transcript.txt`: Codex).

## A. The tallies of chapters 1 to 7 (brief item 3)

| Ch | Given | Checked against `revision.md` |
| --- | --- | --- |
| 1 | 51: 37 R, 9 P, 2 W, 3 J | No total printed. My reading of the 51 entries: 38 right, 6 partly, 2 wrong (8, 17), 3 judgement (18, 49, 51), and 2 (43, 48) where the outside reader judged the advice sound and the reviser kept it. The given split is reproduced if entry 10 ("right on the first three, wrong on the fourth") and entries 43 and 48 are counted partly right. Within grain; accepted. |
| 2 | 8: 4 R, 4 P | Eight numbered objections: 1, 2, 4, 6 right; 3, 7, 8 partly; 5 "right (the last part partly right)". 4/4 if 5 is partly. The report also rules on plain-words rows, four advice items and two publication items outside the eight; the 8 understates its grain. Accepted as given. |
| 3 | 33: 24, 8, 0, 1 | Matches the reviser's tally. |
| 4 | 42: 23, 16, 1, 2 | Matches. |
| 5 | 14: 9, 5, 0, 0 | Matches (one "mostly right with one part wrong" counted partly). |
| 6 | 54: 31, 18, 1, 4 | Matches. |
| 7 | 33: 16, 11, 1, 5 | Matches. |

Sums: 235 = 144 + 71 + 5 + 15; upheld whole or part 215. Section 1, the table and the
evidence note of chapter 8 now use these, say the grain differs, and say the two reports
without a total were counted from the reports. Chapter 9's opening says only what every
`revision.md` shows: in every chapter part of the objections to the advice was upheld.

## B. Chapter 8: objections in the outside report's order

Duplicates across the report's sections are counted once, at first appearance.

1. **The sealed test is reversed: the second review was sealed, not the first (1.1, 2.1,
   and "stood up" in 4.6).** Right. Chapter 4 section 1: the second reading was saved
   unread; 18 of 21 had been dealt with, not wrong. Changed in plain words 5, section 5,
   and chapter 9. Old: "The project sealed the first review of four plans, ran a second".
   New: "a second review was kept sealed until the work was built and its first review was
   in. By then 18 of its 21 points had been dealt with".
2. **Conjecture 3: "failed its own test", "the same rate", "removals came when the owner
   opened a session" (1.2, 2.2, part of 4.8).** Right. Chapter 4: 6 of 110 and 2 of 32, "too
   few to tell"; chapter 1 has five unasked removals. Now: "The idea is neither supported
   nor refuted"; the causal sentence is cut; plain words "Too few cases followed".
3. **"The owner started every questioning of something that already stood" (1.3, 4.3).**
   Right. Self-studies are defined by his question (chapter 7); sessions offered removals
   unasked 12 times (I checked `ask_removals_hand.tsv`: 12 rows "session proposed/offered",
   5 approved, 2 deferred, 5 kept). Plain bold now: "The owner asked for every one of the
   project's 17 reviews of itself, and agents chose what to remove", with "that half holds
   by definition". The "what would have contradicted" line no longer uses the untestable
   case.
4. **Run against read was never compared (1.4, 3.1, 4.5, section 6).** Right. Section 4 is
   now "What was run, and what followed", "a list, not a comparison", with the reading
   measures given as "of another kind" and the rival (visibility, not effect) stated. Plain
   words 4 is the outside reader's suggested sentence in substance: "The study did not
   compare using the tool with reviewing its code."
5. **"Lowered the bar", quotation attributed to chapter 2 (1.5, 2.7).** Right. See part D.
   Cut from chapter 8.
6. **"90% of 24 events" is a denominator error (1.6).** Right. Chapter 1: 91.6% of the
   18,568 lines in 24 events, 17% of all. Now "behind 92% of those in 24 events the
   investigator picked, which hold 17% of all".
7. **22,000: "two units"; 5,600 mixes a scope change; "when counted" (1.7).** Partly right.
   Both are lines; the fault was adding test lines to program lines (chapter 2's own
   words). The scope change is real (chapter 2: queue kept, about 2,000). Now: "added both.
   The program part was 10,000; the design drawn later kept about 2,000, and would remove
   5,600." The four shrinking estimates stay: chapter 7 calls them like for like, and it is
   the authority.
8. **"100 of the 429 faults", "reach a person" (1.8, 4.5).** Right. Now "429 findings marked
   serious or medium in reviews of built work, without checking that each was real", and
   "reach a player, a player's AI assistant or the game company, and be met in ordinary
   use".
9. **Three outside signals "changed nothing" (1.9, 2.5).** Partly right. The traffic read
   fed the 25 November recommendation (chapter 5); part one is uncited but he reports an
   indirect effect (chapter 6). Now "left little trace", each with its qualifier. (The
   reader's 23 against 24 downloads is a snapshot difference; chapter 5's 24 kept.)
10. **Search "under 70 ms" is repeated searches; the weekly run's gaps were in tests (1.10).**
    Right. Now "a repeated search ... a first search, to 613 thousandths"; "four gaps in
    the tests, filled the next morning".
11. **Commands per hour leaves out web routes and the window; "one week" is five days
    (1.11).** Partly right (chapter 6 already says the work turned). Now "New commands,
    options and agent tools ... while the work turned to web pages and a desktop window,
    which that count leaves out"; "in the five days of the rebuild investigations".
12. **39 passages; "eight later cases" (1.12).** Partly right. Eight span 21 November to 7
    December; his answers included a ruling and "ideally". Both fixed.
13. **8,713 "truly let go"; 5,397 includes yeses to lists (1.13).** Partly right. Arithmetic
    holds. "Truly" cut; the rule stated; "in five events, two of them a yes to a whole list
    or plan".
14. **8% to 27% is one reader's; "seen" is "shown" (1.14).** Partly right. Both fixed.
15. **376 to 1,180 s covers successful first-attempt Linux runs on main, 90 against 11;
    "seconds on every server run" (1.15).** Partly right. Now "typical successful run ...
    (90 runs in the first week, 11 on the last day)" and "Minutes of machine time on each
    server run".
16. **The list of next work is not loaded every time (1.16).** Right (`AGENTS.md` says who
    reads it). Counterexample cut; "which no chapter records".
17. **"No second project"; "work on the older app began"; "unit first defined" (1.17).**
    Partly right. Now "no matched second project", "the owner's messages about his older
    app began", "a new unit of finished work began" (chapter 6's wording).
18. **"Each before-and-after in four chapters" crosses 9 November (1.18).** Right. Now names
    them: chapter 6's, chapter 3's weekly question rates, chapter 4's serious-mark rate;
    chapter 4's 25 November test does not.
19. **"Checker but one"; the outside model "does the project's reviews" (1.19).** Partly
    right. Now one model, named once, "played several parts"; "By the project's rule it
    writes the project's reviews where installed, and chapter 4 finds it wrote most of
    them".
20. **The server guard "stops asking" loses scope and recovery (2.6).** Right. Now "closes a
    failing route for a cooldown after such a run".
21. **Synthesis counts not reproducible; the citation table covers 58 of 66; "five of seven
    chapters"; "advice weakest" (end of section 2).** Partly right. Citation row now 40, 18
    and "8 not checkable or wrong", the note gives 3, 4, 1. "Five of seven" corrected to
    chapters 2, 3, 5 and 7, with chapter 4's timings. "Weakest" replaced by what every
    `revision.md` shows. The synthesis files are not in the public tree yet: see H.
22. **"A count usually held" joins two tallies; "comparisons fell on arithmetic" (3.2,
    4.2).** Right. Plain words 1 now gives the surprise lists alone; section 1 says the two
    tallies cover different sets and neither says why each of the 46 changed; the rival
    paragraph now says arithmetic answers the rival "for those alone".
23. **"One habit whose benefit was measured" (3.3).** Partly right. Now "The nearest is a
    second review of four plans ... That measures what a second review would still have
    added, not faults prevented or time saved."
24. **The attention conjecture leans on his quotation (3.4, 4.8).** Partly right. Now: the
    quotation "fits short attention, time spent on learning, which he names as an aim, and a
    preference for other work alike. That attention ran short is not shown."
25. **"He told the study why" crops his answer; "reopened none" (3.5).** Right. The
    quotation now carries "will write, read, and follow" and "so I want the agents to own
    those when they want to"; his 6 December reason is added; "reopened none, which fits
    agreement and not reading alike". The red-team sentence that followed is cut.
26. **No verdict against its prior is weak evidence (3.6).** Partly right. Now "the priors
    may have been right, and 'holds in part' can hardly fail". Also fixed my own error: the
    first version said both "fails" had little chance; one had "partly true".
27. **"What every session loads grew"; "nobody paid" (3.7, 4.4).** Partly right. Now "No
    chapter measured what the growth cost a person", and section 3 adds that standing rules
    and one-off papers together stayed at a fifth to a quarter, and that the size line
    shares the credit with the template.
28. **Plain words lets a reader give the 46 and 35 to the other company (4.1).** Right. The
    opening now names the two checks in order before any number.
29. **"Each chapter could say what a habit costs"; some costs are proxies (4.6).** Partly
    right. Now "could put a figure on ... Most of the costs are stand-ins".
30. **"Leans"; "part survived" fits rivals (4.7).** Partly right. Now "what fits it fits a
    simpler explanation as well"; chapter 7's "not settled".
31. **"Sure of the counts"; the 57 is the reviser's tally (4.9).** Partly right. "How sure"
    now separates counts anyone can re-run from one reader's sorting and private records;
    the table note says the 57 is the writer's count.
32. **Chapter 8 has no advice section; section 4 could make a reader discount review
    (5.1).** Matter of judgement: the chapter is a synthesis and carries no advice by
    design. The harmful reading is removed by item 4.
33. **Privacy: the owner's remarks; withhold 131 to 134 (5.2).** Partly right. The passage
    is rewritten (items 5 and 25). The remaining owner quotations are his answers, given to
    be quoted, one public sentence, and one typed message of 26 November.

**Tally, chapter 8: 33 objections. Right 14, partly right 18, wrong 0, judgement 1.**

## C. Chapter 9: objections in the outside report's order

1. **"Sealed the first AI review" (1).** Right. Fixed in the engineer piece.
2. **52 retired "in response to one question"; "kept the reason for each" (1, 2.2).** Partly
   right. The reader's "52 in total, up from 7" follows chapter 7's "from 7", which
   `consistency.md` re-checked and found wrong (none before his question; 7 at [time] that
   night; 52 by [time] next day). The "45" in the commit is the batches after those 7. So
   "52 within a day" stands. "The reason for each" overstated: 52 of 53, some facts left out
   (chapter 1). Builder piece now gives the 52 and the "thing to try" from chapter 1;
   engineer piece gives "52 of 53" and the cost.
3. **36 to 40 "would not be met"; instructions "say nothing about likelihood" (1, 2.3).**
   Right. Chapter 4: the definition of serious has no likelihood term; minor does. One
   reader read all 46, the second graded 23. Every use now says "the definition of
   serious", "6 of 46 ... a second, grading half of them, nearer 10".
4. **Asking about removal "did not change that"; agents remove "when a person opens a
   conversation" (1).** Right. Now "too few rounds followed to tell"; "14 of 24 traced
   removals started with the owner asking".
5. **"Four in ten changed nothing a user would meet" mixes two measures (1).** Partly
   right. The 40 to 44% is the "nobody outside the project" class; by the change column 110
   of 232 (47%) change nothing someone meets. Chapter 9 now says "were for nobody outside
   the project, by readers' sorting". Chapter 5's own plain words use the other phrase; see
   H.
6. **10,000 to 5,600 crosses a scope change (1).** Partly right. Builder piece and owner
   item 2 now say a later design kept about 2,000.
7. **"Promised" 100 to 400 times; "half an hour" (1).** Partly right. Now "headlined ...
   from a timed prototype whose limits were in the body"; "22 minutes later" (chapter 7's
   evidence note).
8. **"Their counts held up when checked" (1).** Right. The reassurance and "check the
   conclusion, not the sum" are cut from the builder piece.
9. **"No users", "no second project", "every before-and-after" (1).** Partly right. Now
   "known to use", "not a matched second project", "Several before-and-afters".
10. **"While you were away"; "a quarter to two fifths fewer"; "no decision he had to take
    back" (1).** Right. The rate was per agent-work hour; none reopened is not none needed.
    The bullet is cut; the builder piece now says "That fits agreeing with them, and it fits
    not having read them".
11. **Rule 7 drops the exceptions (1).** Right. Rule 7 now carries chapter 3's whole
    sentence: ask once if unsure, still stop for a decision on his list, a stopped step, or
    an act the app needs; and that approval of the series was never written down and three
    starts needed his hands.
12. **Rule 12's "first line of its new home"; "a third to three quarters fewer" (1).**
    Right. No chapter supports the convention. Rule 12 is now chapter 1's agent advice: find
    the comment that begins with the id; name the file's tests when printing the pack.
13. **Desktop "about a minute" is incomplete; the fault looks current (1, 2.6).** Partly
    right. Owner item 1 now gives the 2 December launch check and the fix on 7 December.
14. **Owner item 6 joined the invitation to the prerequisites (1).** Right. Split into item 6
    (mark musts) and item 7 (ask the player), each with chapter 5's cost.
15. **Provenance: "daily driver", the twenty findings, "bugs and network hiccups", the
    stakeholder count (1).** Right. The note now gives each source. The twenty-findings
    action is cut (no chapter carries it). See D and E.
16. **"GitHub mails you a failed run" is not established (2.7).** Partly right. Kept as
    chapter 3 states it, with chapter 3's "whether you read it, only you know".
17. **Synthesis files and the stakeholder script are not in the public tree (2).** Matter of
    judgement: they are to be published under `evidence/synthesis/`, the script's output
    is private by design. See H.
18. **"A check that is run and can fail beats more reading" (3).** Right. Now "Use checks
    that run and can fail ... Neither was compared with reading on the same work."
19. **"What is particular to agents" has no human comparison (3).** Right. Now "What the
    agents did here. No human team was compared".
20. **"The only yield measured" (3).** Partly right. Now "That shows what a second review
    would still have added, not what it prevents".
21. **"Know what you clicked"; "check the conclusion, not the sum"; a weekly reopening
    quota (3).** Right. The click advice now says a typed sentence shows what was meant, not
    understanding; the sum line is cut; owner item 5 is now chapter 3's note, marked a thing
    to try, cost "not measured".
22. **"In the order that would most change the next six weeks" (3).** Right. Now "in order
    of how much evidence stands behind each".
23. **What one invitation would show; item 7's link (3).** Partly right. Item 7 cut (part
    E). Item 6, now 7, keeps chapter 5's own wording and adds the player's time to the cost.
24. **"Attacked" may read as intrusion; "weakest" is a judgement; the tally covered five
    (4).** Partly right. The opening now says "checked ... and listed what the evidence did
    not carry", with what every `revision.md` shows.
25. **"Each piece prints only what the surviving evidence carries" was not kept (4).**
    Right. Every item now names its chapter, and things to try are marked (part F).
26. **"Nobody has attacked this chapter" (4).** Right. Now "checked once by the same model
    after it was written, and revised; it has not been checked again." Chapter 8 likewise.
27. **Engineer piece: each item's support (5).** Partly right. "Beats", "particular to
    agents" and "every" changed (items 18, 19, 9); the reasons bullet now states its cost.
28. **Builder piece: reassurances go beyond the evidence (5).** Right. "What not to worry
    about" is gone. It is now "What handing over looked like here", two facts from chapter 3;
    "what can go" and "what was decided" are marked things to try.
29. **Agent rules 1 to 4 (5).** Partly right. Rule 1 is chapter 2's "Do not give a headline
    that adds program and test lines; show both parts". Rule 2 is chapter 2's "as soon as
    there is a design to count against". Rule 4 is chapter 7's agent sentence.
30. **Agent rules 5 to 8 (5).** Partly right. Rule 5 is chapter 5's (must or wish, days
    ahead). Rule 7 as item 11. Rule 8 marked a thing to try.
31. **Agent rules 9 to 12 (5).** Partly right. Rule 9 drops the owner's design-specific
    standard and takes chapter 4's race and consequence clauses. Rule 10 drops "try
    removing first" and "say what the round removed" (no chapter carries them; chapter 4
    found the removal prompt inconclusive). Rule 12 as item 12.
32. **Owner items 1 and 2 (5).** Partly right. The week of trading is cut (no chapter
    carries it); the private guess is given chapter 7's reason, to tell whether a look told
    him something new; the 75 minutes is named as the simpler program's count.
33. **Owner items 3 to 5 (5).** Partly right. Item 3's harder test is chapter 3's own and is
    kept, with its cost now "a week with one known gap in the checks". Item 4's undo now has
    chapter 4's "what was skipped stays skipped until reopened". Item 5 as item 21.
34. **Owner items 6 and 7 (5).** Right. Split and cut as items 14 and 23.
35. **Privacy: "the one interested player" (6).** Partly right. Now "the one player the
    November review named", no claim about the player's willingness.
36. **Privacy: the owner's private remarks and the stakeholder search (6).** Partly right.
    The stakeholder item is cut; the remaining quotations are listed in D and G.
37. **Put each recommendation beside the observation that warrants it (7).** Right. Done
    for every item (part F).

**Tally, chapter 9: 37 objections. Right 18, partly right 18, wrong 0, judgement 1.**

Both chapters: 70 objections; 32 right, 36 partly right, 0 wrong, 2 judgement; 68 upheld
whole or part. That is the row added to chapter 8's table.

## D. The quotation "primarily defending against bugs and network hiccups, not red-team attacks" (brief item 4)

Where it is supported: `evidence/transcripts/owner-messages.jsonl`, session `<session>`, at
2026-12-03 ([time] on 3 December on the owner's clock), kind `typed`, no paste, not
relayed. It is the last clause of a longer message about the third form of the redesign:
the value of keeping parts separate, "[withheld]" The rebuilds case's chronology lists it
(`cases/rebuilds/case.md` line 132); the breaker's attack did not object to it, but it is
not among the messages `attack.md` verifies explicitly. I verified it myself. The public
design paper (`roadmap/briefs/hindsight-4-design.md` at the freeze, lines 12 to 15) records
the same standard in its own words: "what is defended against is bugs and network hiccups,
weighed by how likely they are, not an adversary who kills at a chosen instant." No chapter
01 to 07 carries the quotation; chapter 2 says only "the owner's new standard".

What I did. Chapter 8: cut. "Lowered the bar for what counts as a danger" claimed more than
a sentence about one design carries. Chapter 9: kept once, in owner item 4, where it
carries a point (his own standard, for one design, weighs likelihood): "On 3 December, of a
design then under study, you typed that keeping its parts separate was 'primarily defending
against bugs and network hiccups, not red-team attacks'. That was said of one design;
whether it holds for review is yours to say." The evidence note cites it as a typed message
checked against the session records and in no chapter. Removed from agent rule 9.
**For owner approval: this quotation.**

## E. The "stakeholder" count (brief item 5)

Re-ran `scripts/stakeholder_messages.py`; output matches the stored file. 25 messages of kind
`typed` contain the word, from 27 October (UTC) to the freeze, in 22 sessions. I read all 25
privately (no wording is reproduced here or in the chapters):

- 3 are in the older C++ app's repository, not this project.
- Of the 22 in this repository, 2 carry a pasted block (one wholly pasted, 7,524 characters,
  a drafted prompt; one with 915 pasted characters and 92 of his own, sent minutes after he
  asked an agent to suggest a revised prompt), and 1 is relayed from another session. So 19
  are his own typing in this repository, by the index's flags (many are long messages
  without a paste tag, which the index cannot fully rule out as drafted elsewhere).
- Of those 19, 1 says something else: it names long-standing users of the older app and new
  players of the next game as the most important stakeholders.
- The other 18 tell the agent, or agents in general, that it is a main stakeholder in the
  project, as its developer and, in most, as a user of the command line and MCP surfaces.
  About 9 of the 18 go on to ask what it would want or what would serve it; 2 do so in
  part; about 7 use it to encourage autonomy or to say he trusts its judgement.

So "in about two dozen typed messages he told an agent it is a main stakeholder and asked
what would serve it" is not fair: about 18 do the first half in this repository, about half
of those the second, three of the 25 are not his own typing, three are about the other
project, and one points the other way. The agent is also an intended user of the tool
(part one's "the agent is the user", chapter 6; chapter 5 counts an AI agent as a user), so
calling it a stakeholder is not evidence of work that serves nobody. No chapter 01 to 07
carries the item's link to the work's mix, and its advice had no carrying sentence. **Cut
from chapter 9**, with one line in "Not printed" that names neither the word nor the
messages' content. Cross-reading part F's interview question 2 rests on the same count and
should be reworded or dropped if it is used.

## F. Each item of chapter 9 and the sentence that carries it (brief item 6)

Line numbers in chapters 1 to 7 are moving under the consistency edits, so each is given by
section. "Try" marks an item offered as a thing to try.

| Item | Carried by |
| --- | --- |
| Eng: checks that run and can fail | ch 5 §6 (20 requests; 3 plainly, 8 in part, 9 not at all); ch 3 §"What stands behind" (weekly run, two of five, four gaps); ch 3 engineer advice ("who learns of its failures is a separate choice") |
| Eng: test a habit by holding it back | ch 4 plain 1 and §1; ch 4 engineer advice ("seal an extra reading, build without it and count what still stands") |
| Eng: read the target | ch 7 §"size of a cure" (search bullet); ch 7 engineer advice ("read the target, not the headline") |
| Eng: likelihood and consequence | ch 4 engineer advice ("Put likelihood and consequence in the severity scale"); ch 4 §4 |
| Eng: reasons outlive rules, at a cost | ch 1 plain 4 and §3 |
| Eng: what the agents did (four bullets) | ch 4 §7; ch 1 plain 1; ch 6 plain 4 and §4; ch 8 §1 |
| Eng: what does not carry over | ch 5 plain 4 and 5, §7; ch 6 "How sure"; ch 8 |
| Bld: ask what a number counts | ch 2 builder advice ("ask what it includes ... what must be written in its place"); ch 2 §"saving" |
| Bld: ask "what can go?" (try) | ch 1 builder advice ("Nobody counted the questions that found nothing, so try it") |
| Bld: see what was decided (try) | ch 3 §"Four decisions"; ch 3 owner advice ("To try, its use unmeasured ... delegated titles as one note") |
| Bld: use the thing | ch 5 §6; ch 5 builder advice ("AI testers handed a running window over full data missed what a newcomer meets") |
| Bld: say a yes in your own words | ch 3 handover table (button, "the agent's words"); ch 3 builder advice ("A fast click shows neither care nor its absence"); ch 3 owner advice ("confirm in your own words") |
| Bld: ask how likely | ch 4 builder advice ("then ask who would ever trigger it"); ch 4 §4 |
| Bld: hands over on purpose | ch 3 §"handovers" (his list; his answer) |
| Bld: handing over and checking are separate | ch 3 builder advice ("Handing over and checking are separate acts"); ch 3 §"Coming back" |
| Bld: caution | ch 5 owner advice ("withdrawing a release does not recall installed copies") |
| Agent 1 | ch 2 agent advice ("Do not give a headline that adds program and test lines; show both parts") |
| Agent 2 | ch 2 agent advice ("as soon as there is a design to count against ... label any figure without one as rough"); ch 7 agent advice ("Count a cost as carefully as the gain, or say it was not"); ch 7 §"size of a cure" |
| Agent 3 | ch 7 agent advice ("Put a prototype's limits in the headline") |
| Agent 4 | ch 7 agent advice ("search earlier looks' outside critiques for it") |
| Agent 5 | ch 5 agent advice (must or wish; days ahead; name the blocking issue) |
| Agent 6 | ch 3 handover table (the 26 November button, "the agent's words"); a recording rule, no chapter advice sentence |
| Agent 7 | ch 3 agent advice (whole sentence); ch 3 §"Asking fell slowly" |
| Agent 8 (try) | ch 3 owner advice (the note, "its use unmeasured"); ch 3 §"Coming back" |
| Agent 9 | ch 4 agent advice (race; consequence); ch 4 engineer advice |
| Agent 10 | ch 4 agent advice ("Keep a fix to its finding"; 18 of 30) |
| Agent 11 | ch 5 agent advice ("Have a blind test log in and start the tool on an empty store") |
| Agent 12 | ch 1 agent advice (find the comment; 36 of 53; name the file's tests) |
| Owner 1 | ch 5 owner advice (4) (the clean-machine first run) |
| Owner 2 | ch 2 owner advice ("ask for the itemised count and its scope first; ... about 75 minutes"); ch 7 builder advice (write your own guess down) |
| Owner 3 | ch 3 owner advice (confirm "no checkpoint" in your own words; the weakened-test trial) |
| Owner 4 | ch 4 owner advice 1 |
| Owner 5 (try) | ch 3 owner advice (the note) |
| Owner 6 (try) | ch 5 owner advice (1) |
| Owner 7 (try) | ch 5 owner advice (2); ch 5 §5 ("shows whether anyone wants it") |

Cut for want of a carrying sentence: the week of daily trading (owner 1); classing the
twenty findings (owner 4; it is the owner's own agreement in `owner-answers.md`, no
chapter's advice); the weekly reopening quota and "[withheld]" (owner 5); "try removing
first" and "say what the round removed" (agent 10); "first line of its new home" (agent
12); the four "what not to worry about" items, except what chapter 3 carries as fact;
"check the conclusion, not the sum"; owner item 7 (part E).

## G. Steps 5 and 6

**Chapter 8 plain words, sentence by sentence.** Rewritten whole (55 lines). Each finding
leads with one bold sentence; the two checks are named before any number; one number to a
sentence where I could. Corrections beyond the objections: finding 1 now says 8 of the 30
counts were narrowed; finding 4 says "made 20 requests" (one of the 20 was taken as
direction, not a change); the three ideas are one short paragraph with "None was settled"
(the first version said one "failed its own test" and one "did not hold"); "what the study
cannot see" no longer counts "checker but one". No project jargon: "plan" is used, the
project's word "brief" appears once in section 3; "the list of next work" no longer appears.
The unit is defined at first use (section 4): "hours of the clock in which he sent at least
one message".

**Chapter 9's four pieces against the cold-reader standard.** The builder piece is the
plainest text in the study: each item opens with one bold sentence, every number has its
own sentence, the 22,000 story is told in order with what each number is, "a later version
of the design" replaces "the design drawn later", nothing is referred to as known, and each
thing to try is marked. The engineer and agent pieces keep their denser register for their
readers. The owner piece keeps Evidence / How sure / Do / Cost / Undo, each Do now from a
chapter.

**Dates.** Both chapters use the owner's clock: the period 26 October to 7 December; 19
November for the "blocked" message (verified, see H); 3 December for both of his messages
of that day; "late on 26 November" for the retirement question.

**Privacy.** No private person named; no secret, home path or scratch path; no model label
or session id in the reading text. The model from another company is named once in each
chapter. Quotations from private working sessions: chapter 8, one ("only ever grow in one
direction", verified by chapter 1's breaker); chapter 9, one (part D). Other quotations are
the owner's answers to the study, given to be quoted ("got caught up in making progress
honestly", "will write, read, and follow", "often too complex or technical for me to
understand ...", "excited to make it my 'daily driver'"), the public record ("the producer
and the consumer of this system", "No checkpoint for real sends for now"), and the chapters
themselves. **All owner quotations above go to the owner for approval.**

## H. What is still wrong, where the chapters disagree, and what the orchestrator must decide

Disagreements with chapters 1 to 7 (each closing chapter follows the evidence; the chapter
named should change):

1. **Chapter 5's agent advice says "on 20 November it was not blocked as stated".** Its
   evidence section now says 19 November, and the message is at [time] UTC on 20 November,
   19 November on the owner's clock. Chapter 9 says 19 November. Chapter 5's advice line is
   wrong on the agreed clock.
2. **Chapter 7 says 52 rules stood retired "from 7".** `consistency.md` re-checked: none
   before his question; the 7 were the first of the same wave. Chapters 8 and 9 say 52 by the
   next afternoon and do not repeat "from 7". Chapter 7 is wrong.
3. **Chapter 5's plain words call the 40 to 44% "change nothing a user would meet".** That
   share is the "nobody outside the project" class. By chapter 5's own change column, 110
   of 232 (47%) change nothing someone meets. Chapter 9 now says "for nobody outside the
   project"; chapter 8 likewise. Chapter 5's plain words should say the same.
4. **Chapter 2 states its clock as UTC** ("a distinct hour (UTC)", times such as [time] UTC)
   at the time I read it. Chapter 8 avoids its dates and says "the five days of the rebuild
   investigations" and "early December", so it holds whatever the consistency edit does.
5. Chapter 7's definition of an owner clock hour ("a message of his in a look's sessions")
   fits the 83, not the 371 (consistency N2). Chapter 8 uses the general definition.

Still doubtful in the closing chapters:

- "About a dozen counts did move, most by a unit or two" rests on `corrections.md` K3, the
  cross-reader's own list.
- "Of the 15 claims withdrawn ..., 9 were sentences its writer had added" is the
  cross-reader's own classification.
- The grain of the 235: chapter 1's 51 counts sentences, chapter 2's 8 counts numbered
  points; the total is printed as rough.
- Agent rule 6 has a carrying fact but no chapter advice sentence. It asks only for an
  accurate record, so I kept it.

For the orchestrator:

1. **Approve or drop the 3 December quotation** in chapter 9, owner item 4 (part D), with
   the other owner quotations (part G).
2. **Publish `synthesis/` files** the chapters cite: `cross-reading.md`, `corrections.md`,
   `consistency.md`, the tally files, `scripts/tally.py`, this report, and
   `reports/outward-verified.tsv` into `part-two/evidence/`. Do not publish
   `scripts/stakeholder_messages.out.txt` (private text), and consider not publishing
   `stakeholder_messages.py` at all now that nothing printed rests on it. Cross-reading
   part A2's "one suspicion" paragraph and part F's question 2 overstate the count (part E)
   and should carry a correction if published.
3. **Fix items 1 to 3 above** in chapters 5 and 7, or tell me to follow them instead.
4. Chapter 1's tally (37/9/2/3) is reproduced only with entries 43 and 48, where the outside
   reader agreed with the chapter, counted as partly right. If the study prefers to leave
   such agreements out, chapter 1 has 49 objections and the totals become 233, 144 right
   (or 145 with entry 10), 69 partly. Chapter 8 prints 235.
