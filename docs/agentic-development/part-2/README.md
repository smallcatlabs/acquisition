# Part two: six weeks on, seven questions

[Part one](../part-1/README.md) of this case study described how one
owner and his AI agents rewrote an inventory tool for the game Path of
Exile, up to 26 October 2026. It ended on a question it could not
answer: the project spends the agents' cheap labour on writing things
down, to save the owner's scarce attention, and does that trade pay?

Part two covers the six weeks that followed, to 7 December 2026: 2,639
recorded changes, a rebuilt rule book, a desktop window, four
investigations into whether the tool's core should have been built
differently, and no published release. It does not retell those weeks.
It asks seven questions about them, each investigated from the
project's own records and then attacked.

## Who it is for

Four kinds of reader, and each chapter closes with a paragraph for
each:

- an experienced engineer who has not built software this way;
- someone who builds with AI without an engineering background and is
  learning the engineering as they go;
- an AI agent that will work on this project or one like it;
- the owner, who wants to know what to change and what he is not
  seeing.

[SUMMARY.md](SUMMARY.md) is the place to start: one page, with a
section for each of these readers that leads with the finding most
likely to change how they see this way of working.

Every chapter opens with a section called "In plain words". A reader
who stops there should leave with the true answer. The evidence, the
disagreements and the advice come after.

## The chapters

| # | Question | The short answer |
| --- | --- | --- |
| 1 | [Can this project forget?](01-forgetting.md) | Mostly when the owner asks. Agents name what could go and he says yes. The study found one guard given up with nothing in its place. A retired rule keeps its reason but is harder to come across. |
| 2 | [What did the rebuild investigations buy?](02-rebuilds.md) | The core stayed as it was. Two improvements were built and kept. The saving that started the largest investigation shrank when it was counted. |
| 3 | [Where does delegation stop?](03-delegation.md) | The owner gave the broadest handovers himself. Agents went on asking. The checks behind the tool's safety promises are read by agents and one weekly automated run. |
| 4 | [What does review buy, and when does it become churn?](04-review.md) | Most first reviews report a fault, and about half of the serious and medium ones would first reach a builder, not a user. What a review is worth was tested once, for one narrow case. |
| 5 | [What did six weeks deliver to a player?](05-delivery.md) | A little over half the work changes something a user would meet. None of it was published. The owner set his own release date aside. |
| 6 | [Does the trade pay?](06-the-trade.md) | It cannot be settled yet. Writing per line of code fell while what every session must read grew. The chapter says what to record so that it can be settled. |
| 7 | [Does a self-study tell the owner anything he did not already suspect?](07-self-studies.md) | Each time he named a suspected problem, it said yes. Four estimates of a saving shrank when counted. About half of what was recommended got done. |
| 8 | [What do the seven chapters show together?](08-what-the-seven-show-together.md) | Counts held up when checked. Comparisons, and guesses at what someone meant, often did not. |
| 9 | [What should each reader take from this?](09-for-each-reader.md) | Four short pieces, one for each kind of reader. |

The chapters can be read in any order. Chapter 8 is the place to start
for a reader who wants one chapter. Chapter 9 is the place to start
for a reader who wants to know what to do.

## How far to trust it

[METHOD.md](METHOD.md) says how part two was made and where it is
weak. The short version:

- Every finding was investigated by one AI agent and attacked by a
  second. Each chapter was then attacked by an AI model from a
  different company, and revised. Each round of checking changed most
  of what it tested.
- Nearly everyone who did this work is an AI of the family that built
  the project. This is a self-study, and chapter 7 is about what
  self-studies are worth.
- Counts in these chapters were re-run and mostly held. Sentences that
  join two counts, or say what somebody meant, are where the errors
  were found, and some surely remain.
- The owner's private conversations with his agents were a source.
  They are not published. Chapters quote them sparingly.

[evidence/](evidence/README.md) holds the scripts and tables behind
the chapters, and says what was withheld and why.
[INTERVIEW.md](INTERVIEW.md) holds the owner's answers to the study's
questions.
