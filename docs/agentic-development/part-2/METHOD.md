# How part two was made

Part two was made on 7 December 2026, in one day, by AI agents under
one orchestrating AI session, with the owner deciding its scope and
answering its questions. This page says what was done, in order, what
each step caught, and where the result is weak. The method is part of
the subject: chapter 7 asks what a project's studies of itself are
worth, and this is one.

## The period and the sources

The period runs from the commit part one stopped at (`10c40dc2`, 26
October 2026 on the owner's clock) to a freeze commit (`2db7dc95`, 7
December): 2,639 commits. Dates in the chapters are the owner's local
time unless a chapter says otherwise.

- **The repository** at the freeze: its history, its rule book, the
  written plans and saved reviews for each piece of work, its audits,
  its record of runs against the game company's servers.
- **The issue tracker and build servers:** 461 issues, the releases
  and milestones, 2,762 automated build runs.
- **The owner's older app,** the C++ original of this tool, which he
  maintained in the same weeks with the same AI models. It is used as
  a yardstick in two chapters and is not a subject.
- **The session logs.** The owner's working conversations with his
  agents are logged on his two computers. An index was built over 495
  sessions and 3,082 messages of his. These logs are private. They
  were read by the study's agents on his machines, are quoted
  sparingly in the chapters, and are not published.
- **The owner.** He answered seven questions before he had seen any
  of the study's hypotheses, and more after. His answers are in
  `INTERVIEW.md`, each marked with which it was.

## The steps, in order

1. **Scope, with the owner.** He chose a study driven by questions
   over a second telling of the history, named the kinds of reader,
   and allowed the session logs to be read.
2. **An evidence base.** Agents built tables from the repository, the
   issue tracker and the session logs, each reconciled against a
   second count.
3. **Questions sharpened blind.** A separate agent, given the evidence
   base and not the orchestrator's views, rewrote the seven questions
   as hypotheses that could fail. For each it wrote down how likely it
   thought the hypothesis was. It also wrote three general ideas about
   the project, to be tested.
4. **Seven investigations.** One agent took each question. Each wrote
   its predictions before opening the evidence, worked from primary
   sources, kept every script, and drew its samples with fixed seeds
   so that another reader could draw the same ones.
5. **Seven attacks.** A second agent, the breaker, was set on each
   investigation with orders to start from the strongest rival
   explanation, to bring at least one new measurement, and to check
   for sentences kinder or harsher than their evidence.
6. **Second readers.** Where a finding rested on one agent sorting
   items by hand, the same items were sorted again by readers who
   could not see the first marks, one of them an AI model from a
   different company.
7. **An outside design.** For chapter 2, a model from a different
   company was given the tool's requirements without its code and
   asked what it would build and how large it would be.
8. **Seven chapters,** each written by a further agent from what its
   investigation's attack had left standing.
9. **A reader with no background** read one chapter's opening page
   and was asked to say it back. It could repeat the main point but
   not the numbers or what had been built. The orchestrator rewrote
   every opening page in plainer words.
10. **An outside attack on every chapter.** A model from a different
    company was given each chapter's text and the public repository,
    and nothing private, and asked what was wrong. A reviser then
    checked each objection against the evidence and changed the
    chapter.
11. **A cross-reading.** One agent read all seven investigations and
    attacks together, wrote down what it saw before reading the three
    starting ideas, and was then corrected against the revised
    chapters. Chapters 8 and 9 come from it.
12. **A consistency pass** over chapters 1 to 7: one clock for dates,
    one count of the owner's hours, one set of terms, and each figure
    two chapters share checked against its source.
13. **A last cold reading.** Fresh readers with no background read
    each of the nine opening pages. All got part of what they read.
    The orchestrator added a short answer and a "why it matters" to
    each of chapters 1 to 7, and a checking agent compared every
    added or changed sentence with the chapter's evidence.
14. **A privacy pass** over everything published in `evidence/`.
15. **Two summary pages,** added at the owner's request after he had
    skimmed the chapters: one for each part, with a section for each
    kind of reader. A checking agent compared every sentence with the
    reports and changed 68 of about 165. A fresh reader then read
    four of the eight sections cold.

About sixty agent runs did this work, most of them several at once.
The models were from one company's family, the one that built the
project, used at three sizes: the smallest for counting and for the
cold reading, the middle for investigating, attacking, writing and
revising, and the largest for sharpening the questions, the
cross-reading and the orchestration. Twelve further runs were by the
other company's model: the outside design, two blind sortings and
the attacks on the chapters.

## What each check caught

| Check | What it changed |
| --- | --- |
| Breakers on the seven investigations | 35 of the 46 conclusions they tested |
| The outside model on the seven chapters | 235 objections; the revisers judged 144 right, 71 partly right, 5 wrong and 15 matters of judgement |
| The revised chapters on the cross-reading | 57 of about 200 claims |
| The outside model on chapters 8 and 9 | 70 objections; 68 upheld in whole or part |
| A check of the outside sources an agent had cited | 40 of 66 said what was attributed to them |
| The session-log index against the raw logs | 92 of the owner's messages had been missed, those he typed while an agent was working |

The revisers counted objections at different grain, some by numbered
point and some by sentence, so the second row is a rough total.

Three things follow. Each new kind of reader found errors the last
had passed, and nothing suggests the last reader found everything.
The errors were mostly of one kind: a count that was right, under a
sentence that claimed more than the count could carry. And the reader
from a different company was right far more often than wrong, about
text that three or four agents of the building family had already
checked. It found, in the public repository, an experiment bearing
directly on chapter 4's question that every earlier agent had walked
past.

## Where the orchestrator went wrong

The session that ran the study made its own errors, and they are of
the kinds the chapters describe.

- **It reported leads to the owner before they had been attacked.**
  Through the day it sent him the investigators' strongest findings
  as they arrived. Many were later narrowed or withdrawn, among them
  three sentences about his own conduct that the session logs did not
  support. Each was corrected to him when its attack came in, but he
  read the uncorrected versions first.
- **It briefed with its conclusions showing.** Its briefs to the
  chapter writers stated what it believed each attack had found.
  One writer found the brief and the breaker each partly wrong about
  the source of a figure. An agent told what to find tends to find
  it.
- **It made errors of fact.** It told one writer the last release was
  in mid-November; it was 21 October. Its plainer rewrite of chapter
  2's opening page carried two errors that the outside model caught.
- **Its last edits overstated again.** After readers with no
  background could repeat only part of each opening page, it added a
  short answer and a "why it matters" to chapters 1 to 7 and reworded
  the sentences they had tripped on. A checking agent then found that
  22 of the 105 sentences it had added or changed said more than
  their chapter's evidence, and corrected them.
- **Its three starting ideas did poorly.** None was settled (chapter
  8). An idea added along the way, that the owner's telling agents
  they were stakeholders had turned the work inward, was put to him
  as a finding before anyone had read the messages; read, they did
  not say that, and it was cut. No investigator's verdict went
  against the likelihood it had been handed, although the counts
  often did.
- **It underestimated the work.** It told the owner fifteen to twenty
  agent runs. Attacking every investigation separately, the second
  readers and the revision after the outside attack took it to about
  sixty.

## What part two cannot see

- **Money.** No chapter prices the six weeks or this study.
- **The tool in use.** Nobody in the study ran the tool. That it
  works rests on the project's own tests and the owner's word.
- **Reading that sends nothing.** The logs show what the owner sent
  and when. They do not show what he read, or how long he thought.
  An hour "in which he sent a message" is not an hour of attention.
- **Sessions that were not logged on his machines,** among them the
  one in which he decided to keep the tool's core design.
- **Any other project.** Nothing here says whether a figure is high
  or low for this way of working.
- **The week of 9 November,** when the rule book was rebuilt, the
  model version changed, the unit of work was first defined and work
  on the older app began. Every before-and-after in four chapters
  crosses it.
- **The last week.** The study was frozen just after five days of
  investigations into the tool's design, and those days weigh more in
  the chapters than they would in a study frozen a week earlier.

## Privacy

The session logs, the investigators' and breakers' working papers, and
the index over the logs stay on the owner's machines. The model from a
different company saw only text bound for publication and the public
repository. The owner read and approved each quotation from his
private sessions before publication. No reader of the study is named.
Part one named one; on 7 December that name was replaced by a
description throughout part one and the branch's history was rewritten
to match, with the owner's agreement. The same day its files were
moved into `part-1/`, beside this folder, at the owner's request. Part
one is otherwise as it stood on 27 October.

## Status

Chapters 1 to 7 were each investigated, attacked, written, attacked
again by the outside model and revised. Chapters 8 and 9 were written
from the cross-reading, attacked once by the outside model and
revised. Nothing has been attacked since its last revision. Still to
come from the owner: his answers to a second round of questions, his
own sorting of about twenty review findings (chapter 4), and his
notes from a timed first run of the tool on a clean machine (chapter
5). Each will be folded in where it lands, with the date.
