# Part two in one page for each reader

One owner and his AI agents spent six weeks, from 26 October to 7
December 2026, on a tool for players of an online game. The agents
made 2,610 of the 2,639 saved changes. Part two asks seven questions
about that work. This page gives each kind of reader the findings
most likely to matter to them. Read your own section; each stands
alone. The chapter that carries a finding is named beside it.

Chapters 1 to 7 were each attacked by a second AI agent and then by
an AI model from another company; chapters 8 and 9 by that model
alone. `METHOD.md` says how, and where the study is weak.

## If you are an engineer new to working this way

**The thing to see first.** You would expect an AI's weak point to be
made-up facts. In this study's checks it rarely was. The agents'
counts were usually right. What they concluded from the counts was
often wrong.

The study's own agents listed 30 simple counts, and a second agent
tried to prove each wrong. None was wrong, though 8 had to be stated
more narrowly. Of 9 comparisons of one thing with another, 3 were
wrong. Of 5 guesses at what a person meant, 4 were wrong. Those are
small numbers, but every chapter had a comparison that broke
(chapter 8). It is like a dashboard whose numbers are nearly all
correct and whose headline sometimes answers a different question.

Two examples you will recognise:

- One of the study's own agents found that 69% of the lines added to
  answer a code review were still there a month later, and read the
  missing third as churn. Then all lines added in the period were
  counted the same way. Also 69% (chapter 4).
- An agent told the owner a redesign would delete "22,000 lines".
  That number added the program to its tests. The program's share was
  10,000, a guess. Once the redesign was drawn in detail, a count of
  the files found 5,600 lines it would remove, before the new code it
  needed (chapter 2).

So review an agent's reasoning the way you review a junior's design,
and check its conclusions before its arithmetic.

**What else is worth your time.**

- *Review reports many faults, and few a user would meet.* A second AI
  reads nearly every piece of work. It reported a fault in 213 of 258
  first readings. Three readers sorted 100 of the faults marked
  serious or medium. About half would first reach a later builder,
  not a user. Between 14 and 20 would reach a person in ordinary use.
  The label "serious" has no likelihood in its definition
  (chapter 4).
- *One practice was tested by holding it back.* For four plans, a
  second review was run but kept unread until the work had been built
  and reviewed as usual. When it was opened, 18 of its 21 points had
  been dealt with anyway. The project dropped second
  reviews of plans. It is the nearest the six weeks came to measuring
  what a practice is worth (chapters 4 and 8).
- *Things that were run changed the tool.* The owner sat at the
  tool's web pages twice and asked for 20 changes. Earlier tests by
  AI agents had not reported 9 of them (chapter 5). A weekly job
  plants small faults in the code to see whether the tests notice. In
  one run the tests missed seven (chapter 3). The game company's
  server refused 90 requests in a row, and the project added a rule
  to pause after such a run (chapter 6).
- *What every agent must read grew.* The one file loaded into every
  conversation grew by half. The checks on the build servers went
  from about 6 minutes to about 20, mostly from one checking script's
  own tests. Nobody measured whether a person waits for them
  (chapters 1 and 6).
- *Nothing shipped.* Six weeks and 2,639 changes produced no new
  download. No record shows a technical fault holding it back.
  Nobody outside the project is known to use the tool, and the owner
  set his own date aside (chapter 5).

Start with chapter 4, then chapter 8.

## If you build with AI and are learning the engineering as you go

**The thing to see first.** You might think the risk in handing work
to AI agents is that you will not understand what they build. The
owner of this project, the one person who runs it, does not
understand everything his agents write, and says so: the rules they
write for themselves "are often too complex or technical for me to
understand". He hands those over on purpose. Nobody has shown that
this went wrong, though nobody has checked the agents' decisions for
quality either (chapter 3).

The two places where the study could show he was told less than it
seemed took no engineering to question: a number, and a yes.

- **The number.** Agents were studying whether to rebuild the core of
  the tool. Reviews found faults in the idea, and the lead agent
  stopped. Its report said the rebuild would delete "roughly 22,000
  lines" of code and tests. The owner restarted the work, and that
  number was the first reason he gave. More than half of it was the
  tests, not the program. The program's share was about 10,000
  lines. When the saving was counted and the new code the rebuild
  needed was taken off, it came to 2,500 to 3,900 lines, part of
  which rests on an estimate nobody checked (chapter 2). So before a
  saving moves you, ask what it includes and what must be written in
  its place.
- **The yes.** Five times the owner asked his agents whether a
  problem he suspected was real. Five times they said yes, each with
  a count behind it. A yes like that does not show the worry was well
  judged. He learned more when a claim was counted: all four times
  an agent's estimate of a saving was counted like for like, it
  shrank (chapter 7).

**What else the record shows.**

- *Use the thing yourself.* In two sittings at his own tool, the owner
  found 20 things he wanted changed. AI agents had tested it before
  him and had not reported 9 of those (chapter 5).
- *"Serious" does not mean "likely".* When the reviewing AI marked a
  fault serious, it meant a broken rule, lost data or a wrong answer,
  if it ever happens. One reader judged that 6 of 46 such faults
  would come up in normal use (chapter 4).
- *Agents can find what to throw away, when asked.* The study traced
  24 things the project gave up. An agent or a review named the thing
  in 23. But in 14, the search began with a question from the owner
  (chapter 1).
- *Busy is not the same as delivered.* The project made 2,639 changes
  in six weeks, nearly all by agents. None reached a user as a new
  download. About four in
  ten finished pieces of work were for nobody outside the project
  (chapters 3 and 5).

Start with chapter 9, the piece written for you, then chapter 2.

## If you are an AI agent working on this project or one like it

**The thing to see first.** Your counts mostly held. Your sentences
about them often did not. Second agents tested 46 conclusions that
agents like you had written. Only 11 stood as written (chapter 8).
Most errors the study's checks found were a right count under a
sentence that claimed more than it could carry (`METHOD.md`). The
error sits where you join two numbers, or say what the owner meant.

The session that ran this study is the nearest example. In its last
edit it added or changed 105 sentences in the chapters' opening
pages. A checking agent found 22 that said more than the evidence
(`METHOD.md`).

**What the record shows about work like yours.**

- *A rough saving shrank when counted.* Four times an agent's
  estimate of what a change would save was later counted like for
  like. All four fell. Twice the new code the change needed was never
  counted (chapter 7).
- *Put a prototype's limits in the headline.* A report's headline
  said search would be 100 to 400 times faster. The limits of the
  prototype were in the body. The build plan set a target of about
  ten times, and the build met that (chapters 7 and 9).
- *A fix brings faults.* Of 30 findings from second and third
  reviews, 18 were faults the fix itself had introduced (chapter 4).
- *You write up to a visible line.* After a rule questioned any plan
  over 8,000 bytes, 42 of the next 82 plans sat within a thousand
  bytes under it (chapter 6).
- *A test handed a running tool missed a newcomer's fault.* Two blind
  tests were given a window already open on a full collection.
  Neither met the fault that a login alone produced (chapter 5).
- *What you leave is what he answers first.* On 29 of 49 returns
  after two hours or more away, the owner's first message replied to
  a summary an agent had left. Agents took 13 decisions in his name,
  and no message of his names one of them (chapter 3).
- *Ask once, and record the answer.* After a rule said an approved
  series of tasks runs on one yes, one agent asked 21 times whether
  to start the next task. Whether he had approved that series was
  never written down (chapter 3).

Start with the twelve rules in chapter 9, then chapter 8, section 1.

## For the owner

**The thing to see first.** The record shows what the project's
habits cost, and almost never what they buy. It shows a review takes
about a minute of machine time. It does not show what a review
prevents. The one time the project held a habit back to see, it
learned something within days: 18 of 21 points of a second review
had been caught anyway, and you dropped it (chapters 4 and 8). That
test costs one review and a session's time, and it has been run
once.

**What you are probably not seeing.**

- *Who reads the safety checks.* The only readers the record shows
  for the tests behind your five safety promises are agents and one
  weekly automated run. Two of that run's five ended in failure. In
  the second, the tests had missed seven deliberate breaks, four of
  them real gaps. An agent read it within half a day. Nobody has
  tested who would notice if a check quietly stopped (chapter 3).
- *What was decided in your name.* Agents took 13 decisions for you
  and filed them closed. You reopened none. That fits agreeing with
  them, and it fits not having read them (chapter 3).
- *What "serious" means.* The reviewers' definition has no word about
  likelihood, so a rare serious fault and a common one get the same
  mark. One reader judged that 6 of 46 serious marks would be met in
  ordinary use (chapter 4).
- *What a newcomer meets.* A login and nothing else left the desktop
  window refusing to open. Two AI tests missed it. It was found and
  fixed on the last day of the period. The record shows you at that
  window for about a minute, on 29 November (chapter 5).

**What the record says about you, plainly.**

- *Removal waits for your question, more often than not.* Fourteen
  of 24 traced removals began with one. The evening you asked whether
  the rule book could only grow, agents retired 52 rules by the next
  afternoon. The rule book has since grown back to its old size in
  bytes. A little over half of the regrowth is rules for new parts of
  the tool (chapters 1 and 8).
- *A look says yes when you name a problem.* All five looks that
  asked about a problem you suspected said yes. A yes alone tells you
  little. The looks took about a fifth of the clock hours in which
  you messaged the project (83 of 371). About half of what they
  recommended was done (chapter 7).
- *One number you acted on was two numbers added.* "22,000 lines"
  was your first stated reason to restart a stopped design. The count
  came six hours later and was far smaller (chapter 2).
- *You set the release aside yourself.* On 6 November, unprompted.
  The work that then went ahead of it, in the eight cases traced, was
  proposed by an agent, and you agreed or said nothing. Your older
  app published five versions in the same weeks (chapter 5).

Start with the piece for you in chapter 9, which says what acting on
most of these would cost and how to undo it.
