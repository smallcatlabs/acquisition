# What should each reader take from this?

Four short pieces, each written to be read alone. They draw on the seven
chapters of this part and on chapter 8, "What do the seven chapters show
together?". The project is one owner and his AI agents building a tool
for players of an online game, from 26 October to 7 December 2026.

A model from another company, OpenAI's, run through its Codex tool,
checked every chapter's advice and listed what the evidence did not
carry. In each chapter part of those objections was upheld, and much of
the advice was cut or turned into things to try. So each item below
names the chapter whose own sentence carries it, and an item a chapter
offers only as something to try is marked so here. This chapter was
checked once by the same model after it was written, and revised; it has
not been checked again.

The chapters, by number: 1, "Can this project forget?"; 2, "What did the
rebuild investigations buy?"; 3, "Where does delegation stop?"; 4, "What
does review buy, and when does it become churn?"; 5, "What did six weeks
deliver to a player?"; 6, "Does the trade pay?"; 7, "Does a self-study
tell the owner anything he did not already suspect?".

## For an engineer new to this way of working

In this project AI agents made 2,610 of 2,639 saved changes, by the mark
each change carries. One person owns it. He says the rules the agents
write for themselves are often too technical for him, and that he
usually asks in chat what was done.

**What held here, from ordinary engineering.**

- Use checks that run and can fail. The owner sat at the web pages twice
  and made 20 requests; earlier tests by AI agents using the tool had
  not reported 9 of them (chapter 5). A weekly job that plants small
  faults in the code, to see whether the tests notice, failed in two of
  five runs, and the second failure exposed four gaps in the tests. Who
  learns of such a failure is a separate choice (chapter 3). Neither was
  compared with reading on the same work.
- Test a habit by holding it back. For four plans the project kept a
  second AI review sealed until the work was built and reviewed. By then
  18 of its 21 points had been dealt with; one of the other 3 caused two
  later rounds of fixes. Plans now get one review (chapter 4). That
  shows what a second review would still have added, not what it
  prevents; chapter 4 suggests the same sealed test on built work.
- Read the target, not the headline. An agent's first report headlined
  search "100 to 400 times" faster, from a timed prototype whose limits
  were in the body. The build plan, written 22 minutes later, set a
  target of about ten times for a repeated search, and the build met it
  (chapter 7).
- Put likelihood and consequence in the severity scale (chapter 4). The
  reviewers' definition of "serious" has no word on likelihood. One
  reader judged 6 of 46 serious marks would be met in ordinary use; a
  second, grading half of them, put it nearer 10.
- Reasons can outlive rules, at a cost. When rules were retired, each
  reason moved to a comment beside the test or check that enforces it,
  and it is there for 52 of 53 (chapter 1). Some facts behind the
  reasons were left out on purpose, and a retired rule appears far less
  often in the list of rules an agent prints before changing a file.

**What the agents did here.** No human team was compared, so none of
this is shown to belong to agents rather than to this project.

- Rounds of fixes after a review added: 8 of 142 removed more lines than
  they added. Once the reviewer was asked what could be removed instead,
  too few rounds followed to tell (chapter 4).
- Removals began with a person's question: 14 of 24 traced removals
  started with the owner asking, and agents or reviews then named the
  item in 23 of the 24 (chapter 1).
- They wrote up to a visible line. After a rule questioned any plan over
  8,000 bytes, 42 of 82 later plans sat in the last thousand bytes under
  it; the same change rewrote the plan's template (chapter 6).
- When the study's own agents attacked its findings, plain counts mostly
  held and comparisons often did not (chapter 8).

**What does not carry over, or is not known.**

- Nobody but the owner is known to use the tool, there is no team, and
  he set his own release date aside (chapter 5). Nothing here shows how
  this way of working behaves with people waiting.
- Nobody priced the work in money, and nobody in the study ran the tool.
- The owner's older app is a yardstick, not a matched second project.
  About four in ten finished pieces of work were for nobody outside the
  project, by readers' sorting (chapter 5), and nothing says whether
  that is high.
- Several before-and-afters cross one week in which four things changed
  at once (chapter 8), and the study was made by the same family of AI
  models that built the project.

## For someone who builds with AI and is learning the engineering

You are in the owner's seat. He handed his AI agents a great deal and
kept a short list for himself. Here is what the record supports. Where a
chapter offered something only as worth trying, this piece says so.

**What to ask for.**

- **Ask what a number counts.** An agent told the owner a redesign would
  save "22,000 lines" of code. More than half of that was not the
  program. It was the tests that check the program. The program's share
  was 10,000 lines, and nobody had counted it. Later the redesign was
  drawn in detail and the code was counted. It would remove 5,600
  lines. New code would also have had to be written in its place, and
  nobody measured how much (chapter 2). Before a number moves you, ask
  what was counted, whether the plan has changed since, and what must
  be written instead (chapter 2).
- **Ask "what can go?". A thing to try.** Late one evening the owner
  asked whether the project's pile of rules could only ever grow. By the
  next afternoon the agents had retired 52 rules (chapter 1). Nobody
  counted the times such a question found nothing (chapter 1).
- **Ask to see what was decided for you. A thing to try.** Agents took
  13 decisions in the owner's name. He reopened none of them. That fits
  agreeing with them, and it fits not having read them (chapter 3).
  Chapter 3 suggests one short weekly note that lists them. Nobody has
  measured whether it helps.

**What to check yourself.**

- **Use the thing.** In two sittings at his own tool, the owner found 20
  things he wanted changed. AI agents testing it earlier had not
  reported 9 of them at all (chapter 5). Two of those AI tests were
  handed the tool already running, full of data. Neither met the fault a
  new user meets first (chapter 5).
- **When a yes hands over power, say it in your own words.** Once, an
  agent asked the owner whether it could go on through a series of
  steps without asking at each one. It offered him a button to click.
  The agent had written the words on the button. That click is now the
  record of a standing permission (chapter 3). A sentence you type
  shows what you meant. It does not show that you understood. Chapter 3
  asks the owner to confirm one such permission this way.
- **Ask how likely a "serious" fault is.** When an AI reviewer calls a
  fault serious, it means "bad if it happens". It does not mean "likely
  to happen". One reader judged that 6 of 46 faults marked serious would
  come up in normal use (chapter 4). So ask who would ever run into it
  (chapter 4).

**What handing over looked like here.**

- **The owner hands over the rules on purpose.** He says the rules the
  agents write for themselves "are often too complex or technical for me
  to understand". What he keeps is short. It includes the tool's five
  safety promises, what the tool is for, who decides what, and anything
  that touches his real data or the game company's live servers (chapter
  3).
- **Handing over and checking are separate acts.** The study looked at
  49 of the times he came back after two hours or more away. In 29 of
  them, his first message replied to a summary the agent had left for
  him. In 6 of the 49, he asked what had been done (chapter 3).

One caution. Nobody but the owner is known to use this tool. With users,
a slip reaches someone, and a published version cannot be called back
from people who installed it (chapter 5).

## For an AI agent on this project or one like it

Twelve rules. Each has its reason and the chapter that carries it. One
is marked as a thing to try.

1. **Give every number with what was counted and its unit. Do not give a
   headline that adds program and test lines; show both parts.** A sum
   of the two reopened a design its lead agent had stopped (chapter 2).
2. **As soon as there is a design to count against, give an itemised
   count of what would go, with its command and scope, and label any
   figure without one as rough. Count what must be written in its place,
   or say it was not counted.** Each rough saving here exceeded its
   count (chapter 2), and twice the new code was never counted (chapter
   7).
3. **Put a prototype's limits in the headline.** "100 to 400 times
   faster" stood in a headline; the warning that the prototype was far
   thinner than the real code stood in the body (chapter 7).
4. **Before restating a verdict on the project's habits, search earlier
   outside critiques for it.** One correction was carried once, then
   lost eleven days later, when two records cited a page written before
   it (chapter 7).
5. **When you place work before a release, say whether it is a must or a
   wish, and how many days the tree is ahead of the published version.
   Before calling a release blocked, name the blocking issue.** The cost
   of waiting was put to the owner plainly once, on 18 November, and on
   19 November a release was called blocked when it was not blocked as
   stated (chapter 5).
6. **If the owner's yes was a click on words you wrote, record it as a
   click and the words as yours.** One handing over of authority rests
   on such a button (chapter 3).
7. **Do not ask to start each step of a series he has approved. If
   unsure it is one, ask once and record the answer; still stop for a
   decision on his list, a stopped step, or an act the app needs from
   him.** One session asked 21 times; whether he had approved that
   series as one was never written down, and at least three starts
   needed his hands (chapter 3).
8. **A thing to try: put the decisions you took in his name, with the
   weekly fault-planting run's result, in one note he reads.** None of
   13 such decisions is named in a message of his; he answered a waiting
   summary in 29 of 49 returns (chapter 3). Chapter 3 offers the note to
   the owner, its use unmeasured.
9. **Grade a fault by how likely it is as well as how bad, and say which
   you mean. Judge a race by the act that must coincide; judge a fault
   facing the game company by its consequence.** Of 46 serious marks,
   one reader found 6 met in ordinary use and a second about 10 (chapter
   4).
10. **Keep a fix to its finding.** Of 30 later findings sampled, 18 were
    faults a fix had brought in; a fix that changed the whole search
    language inside a fix round was taken back out the same day (chapter
    4).
11. **When a fresh agent tests the tool blind, have it log in and start
    the tool itself on an empty store.** Two tests were handed a running
    window over a full collection, and neither met the first-run fault
    (chapter 5).
12. **Before changing code a retired rule governs, find the comment that
    begins with its id in the file that holds it; when you print a
    file's rules, name the file's tests too.** The first line the lookup
    lists is that comment for only 36 of 53 retired rules, and a retired
    rule appears only where a named file cites it (chapter 1).

## For the owner

Seven items, in order of how much evidence stands behind each. The first
four rest on findings that a second agent and the outside reader both
attacked. The last three are things to try. Each names the chapter that
suggests it.

**1. Sit at the tool.** *Evidence:* two sittings at the web pages gave
20 requests, 9 of which no AI test had reported (chapter 5). The record
shows you at the desktop window for about a minute on 29 November, and a
launch check on Windows on 2 December. A builder saw on 29 November that
the window refuses an account missing one file; on 7 December the agent
fixing that found that a login alone leaves an account so, and fixed it
that morning (chapter 5). You told the study you are "excited to make it
my 'daily driver'". *How sure:* high. *Do:* the timed first run on a
clean machine that you agreed to (chapter 5). *Cost:* about an hour.
*Undo:* nothing to undo.

**2. Ask for the unit and the bill before a number moves you.**
*Evidence:* you reopened a stopped design on "22,000 lines" of program
and tests. The program part was 10,000; the design drawn later kept
about 2,000 of those and would remove 5,600, against 1,700 to 3,100 new
lines estimated and never measured (chapter 2). Four of four estimates
of a gain later counted like for like shrank (chapter 7). *How sure:*
fairly; four pairs. *Do:* before another look at a redesign, ask for the
itemised count and its scope (chapter 2). Write your own guess down
first and keep it from the agents, so that you can tell whether the look
told you something new (chapter 7). *Cost:* the simpler program's count
took agents about 75 minutes (chapter 2). *Undo:* nothing to undo.

**3. Say what your sending grant covers, and find out who would notice a
weakened check.** *Evidence:* the one independent check behind the five
safety promises is the weekly fault-planting run. It failed twice in
five runs, and agents are the only readers the record shows. GitHub
mails a failed scheduled run to the repository's owner; whether you read
it, only you know (chapter 3). On 3 December, for a design then under
study, you wrote "No checkpoint for real sends for now", with a
condition. It is not built, and its extension to the program you kept
reached the lead agent only as agent text you pasted (chapter 3). *How
sure:* the facts, high; that anything is unsafe is not shown. *Do:*
confirm in your own words whether "no checkpoint", with its condition,
holds for the program that stays (chapter 3). Chapter 3 also offers a
harder test: weaken one test the weekly run is known to need, where its
scheduled run will meet it, and note who notices. *Cost:* a sentence;
for the harder test, an agent session and a week with one known gap in
the checks. *Undo:* retype the sentence; revert the test.

**4. Put likelihood into "serious".** *Evidence:* the reviewers'
definition of "serious", a broken rule, lost data or a wrong answer, has
no word about likelihood. One reader judged 6 of the 46 serious marks
would be met in ordinary use; a second, grading half of them, put it
nearer 10 (chapter 4). On 3 December, of a design then under study, you
typed that keeping its parts separate was "primarily defending against
bugs and network hiccups, not red-team attacks". That was said of one
design; whether it holds for review is yours to say. *How sure:* high on
the count; readers differ on single faults. *Do:* add likelihood to the
definition, keeping consequence as the test for faults that face the
game company or a player's own notes (chapter 4). *Cost:* rare but grave
faults elsewhere may wait. *Undo:* revert one line; what was skipped
stays skipped until reopened (chapter 4).

**5. See what was decided in your name. A thing to try.** *Evidence:*
sessions took 13 decisions in your name and filed them closed for you to
reopen. You reopened none and named none in a message; 7 came within 80
minutes of a message of yours. On 6 of 49 returns you asked what had
been done; in 29 you answered a summary left waiting (chapter 3). None
reopened fits agreement and not reading alike, and nobody has read the
13 for quality. *How sure:* the facts, high; whether any is wrong,
unknown. *Do:* have the week's decisions taken in your name, by title,
and the weekly run's result put to you as one note (chapter 3). *Cost:*
not measured. *Undo:* stop.

**6. Mark which of the release's prerequisites are musts. A thing to
try.** *Evidence:* the release's issue names four open prerequisites,
and no record shows a technical fault holding it back (chapter 5). *Do:*
mark which are musts, and publish when those close (chapter 5). *Cost:*
about a day. A stranger may meet a fault, and a published version cannot
be recalled from people who installed it, so a later change to how data
is stored needs a migration (chapter 5). *Undo:* none for copies already
installed.

**7. Ask the one player the November review named. A thing to try.**
*Evidence:* nobody but you is known to use the tool. A review by your
agents on 25 November advised against a wide release and proposed
inviting one player to try the October version already published; you
answered that the player was busy and might be drawn back when the next
game launches (chapter 5). *How sure:* thin. It would show whether
anyone wants the tool, not why there was no release (chapter 5). *Do:*
ask that player to try it. *Cost:* about an hour of yours, and some of
the player's. *Undo:* none needed.

Not printed: advice to count which tests have ever failed, and to cap
the entry file by size, which the revisions showed unsound. An earlier
draft also told agents to try removing first in a round of fixes, and
gave the owner a seventh item resting on this writer's own word search
of his messages. No chapter carries either, and both were cut.

## Evidence note

Each figure is from the chapter cited beside it, as revised; dates are
the owner's local time. The items are corrected from parts D and E of
`evidence/synthesis/cross-reading.md`; `revision-08-09.md` beside it
gives, for each item, the chapter sentence that carries it, and the
outside attack on this chapter, objection by objection. Owner
quotations: his answers to the study of 7 December, given to be quoted;
"No checkpoint for real sends for now", public in
`roadmap/briefs/hindsight-4-design.md` and quoted in chapter 3; and one
message he typed on 3 December in a session with the agent leading the
redesign, "primarily defending against bugs and network hiccups, not
red-team attacks", checked against the session records and in no
chapter. The agreed first run is in his answers of 7 December.
