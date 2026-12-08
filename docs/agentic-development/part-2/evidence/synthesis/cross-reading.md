# Cross-reading: what the seven cases show together

This is the cross-reader's report on part two of the case study. Seven questions were each investigated by one
AI agent (a "case") and then attacked by a second (an "attack"). A chapter was written from each pair,
attacked again by a model of another family (the "outside reader"), and revised.

**This is the second version.** The first was written from the cases and first attacks alone. The revisions
then changed 57 of its roughly 200 claims; 15 of those were withdrawn. `corrections.md` lists every one with
old and new. Where a revised chapter says less than the first version did, this version follows the chapter.
`consistency.md` lists where the chapters disagree with each other.

My own notes from before I opened the conjectures are in `notes-before-conjectures.md` and were not edited. My
hand tallies of the first attacks are in `verdict-tally.tsv`, `surprise-tally.tsv`, `flag-tally.tsv` and
`prior-vs-verdict.txt`, and `scripts/tally.py` counts them. Two searches of the private transcript index are
in `scripts/`. Chapter numbers are those of the part-two files: 1 forgetting, 2 rebuilds, 3 delegation, 4
review, 5 delivery, 6 the trade, 7 self-studies.

Words used here:

- A *session* is one conversation between the owner and an AI agent.
- A *step* is one finished piece of work: usually a written plan, a build, a reading by an outside AI model (a
  *review*), and a closing record.
- The *rule book* is the project's numbered rules. The *entry file* is the one file every session loads when
  it starts.
- A *self-study*, or *look*, is a session the owner opens to examine the project itself, not the tool.
- A *sitting* is the owner using the tool himself. A *blind run* is an AI agent set to use the tool with no
  knowledge of how it was built.
- A *grant* is a message in which he hands a session the authority to decide something.
- The *background program* is the part of the tool that alone talks to the game company's servers.
- An *owner clock hour* is an hour of the clock in which he sent at least one message. It is not an hour of
  his attention.
- The *breaker* is the agent that attacked a case. The *outside reader* is the model of another family that
  attacked a chapter.

---

## A. What the seven show together

There are five patterns. After the revisions I would stand on the first, on half of the second, and on the
third as a description. The last two are true as lists and weak as explanations.

### A1. Counts moved a little. Comparisons and readings of intent moved a great deal.

**Plain statement.** When a second reader ran a count again, it got the same count or one a unit or two away.
What fell was what had been made of the count: a ratio, a trend, or a sentence about what somebody meant. This
held at three levels: the breakers against the cases, the outside reader against the chapters, and the
revisions against this report.

**Evidence, first level.**

- The seven first attacks rule on 57 verdicts (`verdict-tally.tsv`). They left 22 standing, narrowed 22, found
  4 that cannot be told from a rival reading and 8 that do not stand. One answered a nearby question.
- Eleven of the 22 that stood were not tested. Of the 46 verdicts an attack did test, 11 stood as written.
- Each investigator kept a list of what surprised it. I classed the 48 items by kind (`surprise-tally.tsv`).
  Thirty are plain counts or times, and none fell at the first attack. Nine are comparisons, and three fell.
  Five are readings of what a person or the project meant, and four fell.

**Evidence, second level.**

- In the five chapters whose revisers kept a tally, the outside reader raised 176 objections. The revisers
  judged 103 right, 58 partly right, 3 wrong and 12 matters of judgement. The other two revisers kept no
  single tally and upheld most.
- The self-studies chapter says of its own outside attack that it found "errors of comparison and of reading
  the public record, not of counting: no hour, class or tally moved".
- Small counts did move. The outside reader corrected about a dozen that two same-family readers had passed:
  71 to 197 self-test cases where the chapter had 72 to 198; 122 pieces of work for 120; 13 requests answered
  for 12; 46 timed reviews for 58; a rate of 61% that is 54% once weighted for how the sample was drawn. None
  carries a verdict.

**Evidence, third level.** The revisions changed 57 claims in the first version of this report. Forty were
carried from a case or attack. Seventeen were sentences or misreadings of my own, and 9 of the 15 withdrawn
claims are among those 17.

The comparisons broke in the same few ways at each level.

- **No baseline.** Review: 69% of lines added while answering a review were still there a month later, read as
  waste. Every change made in those weeks has the same figure (ch. 4).
- **Mixed units.** Rebuilds: a saving of "22,000 lines" added test lines to program lines. The program part
  was 10,000 and became 5,600 on a count (ch. 2, ch. 7).
- **A yardstick that moved.** Delegation: the share of questions about things an agent already owned rose from
  8% to 27%, but the rule that says what an agent owns had widened in between. Against one fixed rule such
  questions fell by about half (ch. 3).
- **A denominator of the writer's choosing.** Forgetting: the owner was first said to be behind "about 90% of
  the lines" removed. That was 90% of 24 events the investigator had picked, which hold 17% of all removed
  lines (ch. 1).
- **Unlike things paired.** Self-studies: nine estimates were said to have shrunk when counted. Four of the
  pairs compared like with like (ch. 7).
- **A test that could not fail.** Self-studies: the test of the first conjecture needed some studies with no
  outside check, and all 17 were coded as having one (ch. 7).
- **A count of mentions read as a count of decisions.** Delivery: 39 passages that place something before the
  release are text-search matches, restatements included (ch. 5).

Trade has the plainest case of a fallen comparison. The case said the project's prose "moved, it was not cut".
Prose per line of changed code fell by a third, or by a sixth if code that was only moved is counted in; the
chapter says the true fall is plausibly between the two (ch. 6).

**What would have contradicted it, and whether it was found.**

- An attack whose main finding is a miscount. None of the seven first attacks; none of the seven outside
  attacks.
- A reading of intent that held. There are some, and each rests on words the owner typed that state the
  intent: he reopened a design on a line count and said so (ch. 2); he named one removal himself (ch. 1); he
  set the release date aside in a sentence the project then made a rule (ch. 5). A reading of intent fell
  where it was taken from timing, from a place in a list, or from silence.

**Strongest rival.** This is a fact about attackers. A count is quick to confirm and a comparison is easy to
dispute, and each attacker was briefed to look for sentences that outran their evidence. The outside reader
could not see the private session records, so it could attack only what the public record shows. I cannot rule
this out. Against it: the fallen comparisons fell on arithmetic with a named denominator, not on opinion.

**How sure.** Fairly sure of the kind of error. The tallies are one reader's.

**Did the errors about the owner run one way?** I expected yes. The tally of the first attacks says no.

- Each attack ran one check for sentences kinder than their evidence and one for sentences harsher. Together
  they flag 59 sentences (`flag-tally.tsv`): 34 too kind and 25 too harsh.
- Twenty of the 59 are about the owner. Ten are too kind to him and ten too harsh.
- The harsh ones stood in more prominent places. The kind ones are sentences such as "removal happens when you
  ask for it" (forgetting) and "where he spent time, he changed something" (delegation), each of which credits
  his judgment on evidence that would read the same if his judgment were poor.

What is systematic is not a direction. Each error took one logged act for a whole decision. The log leaves out
five things.

- **His reading time.** A click 16 seconds after a question was first called hasty. He had been shown the same
  recommendation 40 and 11 minutes earlier. The chapter now says the click time "settles nothing either way"
  (ch. 3).
- **Who wrote the words.** Several quotations first given as his were buttons whose words an agent wrote. One
  handover of authority rests on such a button; a second click fixed a number and handed nothing over (ch. 3).
- **Messages typed while an agent was working.** The first index missed 90 of them.
- **Sessions held elsewhere.** The session in which he decided to keep the background program is not on record
  (ch. 2, ch. 3).
- **Attention.** He sent messages in 27 clock hours in the week of the rebuild looks. Crediting each typed
  message with the quarter hour before it gives about 11 hours, 8 of them on the looks (ch. 2). In about half
  of his active hours he was writing to two or more sessions.

What this says about reading intent from a log: a log shows who sent what, and when. It does not show why, or
how long he thought, unless he typed that too. A sentence about what he meant needs his typed words stating
it. Without them, print the act.

### A2. Who starts what depends on the subject

**Plain statement.** The owner starts the questioning of anything that already stands: every self-study, most
removals, each loosening, each handing over of authority. Sessions choose what to remove once asked, write the
rules, and fill in the order of work. The first version of this pattern also said that agents put the release
last and that nobody questioned it. That part does not stand as written.

**Where he started and the agents followed.**

- Every step back. He started all 17 self-studies (ch. 7).
- Removal of things that had stood. In 24 traced removals, 14 began with a question of his. Removals he
  started or said yes to hold 62% of the lines the project truly let go of: 5,397 of 8,713 (ch. 1).
- The handing over. Seven grants in chat started with him, and two ran ahead of the rule that later said the
  same (ch. 3).
- The standard of likelihood. He typed that the project is "primarily defending against bugs and network
  hiccups, not red-team attacks" (ch. 2).
- The one loosening of a protection, on his typed yes (ch. 3).
- The release date. On 6 November, unprompted, he proposed to disregard the timeline; three days later a rule
  made every milestone date advisory and gave his sentence as its reason (ch. 5).
- What only a person at the tool found. At two sittings he made 20 requests, and earlier blind runs had not
  reported 9 of them at all (ch. 5).

**Where sessions chose and he assented.**

- Which thing to remove. In 23 of 24 removals a session, a self-study or an outside review named the item (ch.
  1).
- The wording of the rules that hand authority over (ch. 3).
- The figures he acted on. The sum of 22,000 lines on which he reopened a design was an agent's (ch. 2).
- The order of work after 6 November. In the eight placements the breaker traced, an agent proposed first.
  There is no count of all such decisions, and two scopes came from him (ch. 5).
- The option he took. Where an agent's question marked exactly one option "recommended", he took it in 13 of
  17 cases (`scripts/recommended_take.py`, my count, small and unattacked).

**What sessions did on their own.** More than the first version said. Rewrites inside builds are about 55% of
the lines that left outside his events. Sessions dropped things a user met inside redesigns under their own
authority, and nobody counted those (ch. 1). Sessions took 13 decisions in his name and he reopened none (ch.
3).

**The agents' own leanings, each with one number.**

- They add guards. Tests went from 1,197 to 1,991 (ch. 1). Of 142 rounds that answered a review, 8 removed
  more than they added (ch. 4).
- They mark as serious what is unlikely. Of 46 marks of "serious", 36 to 40 fail a test of being met in
  ordinary use. The marks fit the review instructions, which have no word about likelihood (ch. 4).
- They put the gain of their own proposal high. All four estimates that were later counted like for like
  shrank (ch. 7).
- They write up to a visible limit. Of 82 later plans, 42 sit in the last thousand bytes under a line that no
  check enforces (ch. 6).
- They ask less than they did. Questions per hour of a session's own work fell by a quarter to two fifths (ch.
  3).

**The release.** Three things are on record, and they do not add up to "the agents kept it back".

- He said twice why he would wait: in late October that few would come without a first graphical interface,
  and on 6 November that he would rather do good work on the project's own timeline. On 18 November, asked, he
  typed "there are currently no users yet, so we are free to move forward how we like."
- A review by agents on 25 November read the hosting site's traffic, weighed a wide release and advised
  against it, and proposed that the one interested player try the October build. He answered that it might
  wait for the next game's launch.
- In the period no working session offered a new release as a way to find users or faults. The cost of waiting
  was put to him plainly once, on 18 November.

**One suspicion of my own, unattacked.** In 25 typed messages across 22 sessions he used the word
"stakeholder" (`scripts/stakeholder_messages.py`). In all but one he tells the agent that it is a main
stakeholder and asks what it would want. At least two of the 25 read as prompts an agent drafted. Whether this
bears on how much of the work serves nobody outside is a question for him. No breaker, outside reader or
reviser has checked this count. [Correction added at publication: this count was re-read during the revision of chapters 8 and 9 and found not to support the description above (see `revision-08-09.md`, section E). Nothing printed in the chapters rests on it.]

**What would have contradicted it, and whether it was found.**

- An agent starting a step back unasked. None found.
- A session removing standing things on its own. Found, and it narrows the pattern: the redesign drops above.
- The owner as a force for adding. Found. He declined 5 of 12 removals that sessions offered (ch. 1). He is
  the source of every large change, of which removal is one kind.

**Strongest rival.** The split is made by the medium. Agents write far more text, so an agent is nearly always
first to put a thing in words, and "an agent proposed first" shows who typed first, not whose idea it was. For
the release order the chapter cannot separate these. For removals it did: he triggers, sessions select, he
decides.

**How sure.** Sure of the half about doubt, removal and handing over, as a description of six weeks. Not sure
of anything about the release beyond the three facts above.

### A3. What every session loads grew, while what is written once shrank

**Plain statement.** Papers written once for one piece of work got shorter. What is loaded at the start of
every session, and what runs on every change, got larger. The first version went further, to an account of
why. The account did not survive.

**Evidence.**

- The middle plan fell from 13.2 to 7.2 KB after a rule questioned any plan over 8,000 bytes. The same commit
  changed the plan template and the review prompt, so the fall cannot be given to the size line alone (ch. 6).
- The entry file grew from 15,231 to 22,691 bytes (ch. 1, ch. 6).
- Standing rules rose from about a tenth to about an eighth of what a building session reads, and the middle
  amount read per session rose in all three draws. Papers for single pieces of work fell (ch. 6).
- Retiring 52 rules cut the rule files from 146,356 to 126,289 bytes. At the freeze they were 146,599 bytes
  again, with 162 live rules where there had been 200. Most of the growth is 14 new rules, 13 of them for new
  parts of the tool (ch. 1).
- The check run on the build servers went from a middle of 376 seconds to 1,180. Its self-tests grew from 71
  cases to 197, and each case also got slower. Nobody has shown who waits for it (ch. 1).
- Every count of tests, checks and stages rose. Live rules are the one count that fell in any week (ch. 1).

**What does not stand from the first version.**

- "The rules folder regrew larger than before." It regrew to the same size.
- "Limits count items and costs are paid in bytes." Two limits fail a check. One held while its file grew. The
  other, a byte cap, was overrun at the owner's word and removed (ch. 6). The plan line, which no check reads,
  was the one writers crowded up to.
- "Nothing measures whether a guard ever fired, so guards only accumulate." For the self-tests that measure is
  unsound (ch. 1 revision).
- "The cut fell in the wrong place." Withdrawn by the trade reviser: the entry file is 3.5 to 5.2% of what a
  session reads.

**What would have contradicted it, and whether it was found.**

- Something loaded every time that was cut. Found: the list of next work was cut twice, both times after the
  owner asked about it by name.
- A guard dropped with no replacement. Found, once in 12 changes read: six time bounds in six tests, removed
  so that a slow machine could not fail them. One tolerance was loosened. Thirty-two such changes were not
  read (ch. 1).

**Strongest rival.** The growth is new ground, not habit: more than half of the rule files' regrowth is rules
for new parts of the tool. I have no answer to that for the rule files.

**How sure.** Sure of the figures, which the outside reader has now also checked. Not sure they amount to a
problem. No chapter shows a cost anyone paid.

### A4. Few signals came from outside the conversations, and most changed the tool

**Plain statement.** About ten things reached the project from outside its own conversations in six weeks.
Most changed something a player would meet. The far larger volume of inside reading mostly changed the
project's own papers.

| Signal from outside | What followed | Chapter |
| --- | --- | --- |
| The company's servers under a real load of 3,058 requests | 90 refusals in a row; the run ended failed with 90 items unfetched; no cause was named; a rule about four hours later closes a route after such a run | 6 |
| The game's new season, 17 November | new item data | 5 |
| The owner at the web pages, twice | 20 requests, 13 answered by a change | 5 |
| A stopwatch on search, over a made-up collection | about one second fell to 50 to 67 thousandths; storing got slower | 2 |
| An outside model told to break a design | the lead agent stopped the design | 2 |
| A weekly run that plants faults to see if tests notice | failed twice in five runs; the second found four real gaps, closed the next morning | 3 |
| Users of the older app | fault reports, five releases of that app | 5 |
| The game company | no word | 3, 6 |
| Downloads of the October build | 24 in 45 days; an agents' review read the traffic once | 5 |
| Part one of this study | no later rule, plan or commit cites it | 6 |

Against these stand the inside signals. Self-studies fell in 83 of his 371 clock hours; about half of what
they recommended was done; the same two diagnoses came back seven and six times (ch. 7). Reviews ran on nearly
every build; of 100 sampled findings, 14 to 20 would likely reach a person (ch. 4).

**What would have contradicted it.** An outside signal that changed nothing: the last three rows. Inside work
that changed the tool where it matters most: the first case found one, a fault on the sending path found by a
trial inside a whole-code review the owner had ordered. I have not checked that the revised chapters keep it,
and I do not print it in the closing chapters.

So the line that fits is between something that was run and could come back with a no, and something that was
read.

**How sure.** The table is a list from the chapters and may not be complete. As an explanation it is weak: the
outside signals are few and were not chosen at random.

### A5. Each chapter could say what its subject costs, and none what it buys

- Review: a middle of 1.3 minutes of machine time over 46 timed reviews, and 12 minutes of clock for a round
  of fixes. The owner's own time on review was never measured. Whether reviewed work is safer afterwards
  cannot be told (ch. 4).
- Guards: seconds on every server run. Nobody has shown who waits (ch. 1).
- Handing over: the one independent check is the weekly fault-planting run. Agents read it. Whether he would
  know if it stopped is unknown (ch. 3).
- The rules: a fifth to a quarter of what a building session reads, counting papers for single pieces of work
  (ch. 6). Faults that escape a finished step are not counted.
- The rebuild looks: 13.2 agent hours, of which 7.6 built the two improvements that were kept (ch. 2).
- Self-studies: about a fifth of the clock hours in which he messaged the project (ch. 7).
- Not releasing: nothing the record can show (ch. 5).

**What would have contradicted it.** A habit whose yield was measured. There is one, and a cut followed it: a
sealed test of the second review of a plan found that 3 of 21 of its points stood, and plans went to one
review. It is now the review chapter's first finding.

**Strongest rival.** Benefit of this kind is hard to measure anywhere.

**How sure.** Sure as a list.

---

## B. The three conjectures, tested

The conjectures were written before the cases by the agent who framed the seven questions. No verdict word
changed in the second version; the evidence under two of them did.

### Conjecture 1. "An answer follows the lean of its question unless something outside the conversation can contradict it"

**Its prediction.** Wrong if first answers often went against the lean with no outside check, or if outside
attacks rarely changed a headline.

**What was found.**

- The first test could not fail as run: all 17 studies were coded as having an outside check.
- A stricter coding does not separate them: 6 of 9 studies with a real check on the headline went with the
  lean, and 3 of 5 without one did. One row is a weak exception to the strong form.
- The step test neither refutes nor supports: steps judged by reading took 0.38 fewer review rounds, with a
  range from 0.93 fewer to 0.28 more.
- All five questions about a symptom got a yes.
- All four estimates of a remedy's gain that were counted like for like shrank.
- One outside correction was kept by the next look and lost eleven days later, in two records that cited a
  page written before the correction.

**This study as a second sample.**

- In the five cases that give one verdict word per hypothesis, 28 of 33 words are "holds" or "holds in part"
  (`prior-vs-verdict.txt`). The two that say "fails" had been given weak priors. No verdict word went against
  its prior.
- The counts did go against expectation, often.
- An opposed reader then changed 35 of the 46 verdicts it tested. A reader of another family then had 161 of
  176 objections upheld in whole or in part. The revisions then changed 57 claims of mine.

**Verdict: narrowed.** What stands: a question that names a suspected symptom gets a yes; a proposer's
estimate of its own remedy shrinks when counted; a reader charged to break a claim changes most of what it
tests, and a reader of another kind changes more. What does not stand: that the direction of a first answer
depends on whether an outside check was present. The chapter's own word is "not settled".

### Conjecture 2. "The fixed quantity is the owner's attention, and most of what the records measure is how he divided it"

**Its prediction.** Wrong if a technical obstacle held the release back; if output per owner hour fell; if
grants do not line up with his absences; or if his own answer about the release says otherwise.

**What was found.**

- No technical block is recorded. The job that builds a release ran green three times with its signing and
  draft steps skipped, and four prerequisites stayed open (ch. 5).
- Output per owner hour is three things. Small changes a user would see stayed flat. New commands and options
  per hour fell from 0.25 and 0.75 to under 0.1. Steps closed per hour fell by about four tenths (ch. 6).
- Chat grants do come as he leaves. In nine absences under a grant, work landed at 3.1 to 3.3 commits an hour
  against 1.3 in other absences with agents busy. Without one night it is 2.3 against 1.3 (ch. 3).
- The date was set aside by his own choice, in his own words, on 6 November (ch. 5). His later answer: "the
  alpha deadline was self-imposed with no external users, and I got caught up in making progress honestly."
- Two small release fixes waited through the rebuild looks. The record cannot show that the looks were why
  (ch. 2).
- His stated reason for handing over is not absence. He says the rules agents write "are often too complex or
  technical for me to understand".

**Verdict: narrowed.** What stands: nothing technical held the release; his clock hours are steady; chat
grants come at departures; the date was his to set aside and he did. What does not: attention as the thing
that ran short. Clock hours overstate it by more than half in the one week measured, and his own account is of
momentum, not of rationing.

### Conjecture 3. "Whether the system adds or removes follows what its judge is asked, not who acts"

**Its prediction.** Wrong if, after the review prompt began asking on 25 November what could be removed,
rounds that remove more than they add became no more common.

**What was found.**

- Before the prompt changed, 6 of 110 rounds removed more than they added. After, 2 of 32 did (ch. 4). The
  same rate, on few rounds.
- Sessions name what could go when the owner opens a session to ask: 23 of 24 removals.
- Sessions dropped user-facing things inside their own redesigns, unasked (ch. 1).

**Verdict: not supported as stated.** Its own refuter came out against it, weakly. A question about removal
produced removals when the owner asked it in a session opened for the purpose, and did not when it sat in a
standing prompt.

---

## C. What this study cannot see, and where it is probably wrong

### Who did the work

Every investigator, breaker, writer and reviser, and this cross-reader, is an AI agent of the model family
that built the project. Three things came from another family: one of three readers who classed review
findings, one design for the tool drawn from outside, and the reader that attacked each chapter. That model is
also the project's own usual reviewer.

### What the layers of checking changed

- The first attacks changed 35 of 46 tested verdicts.
- The outside reader had 161 of 176 objections upheld in whole or in part, in the five chapters with a tally.
- The revisions changed 57 of about 200 claims in this report.
- A separate check of 66 citations to outside research found 40 supported as written, 18 overstated, 3
  unreachable, 4 not found and 1 wrong.
- No verdict word went against the prior its investigator was handed (33 words in five cases), while counts
  often went against expectation.

Each new kind of reader found more than the last. Nothing suggests the last one found everything. The two
closing chapters had not been attacked when written.

### Sources left out

- **Reading that sends nothing.** He says he sometimes reads pull requests, issues or a README, "but usually
  ask in chat about what was done". Neither leaves a mark the study can count.
- **Sessions not on record.** Among them the one in which he decided to keep the background program.
- **Money.** No chapter prices a token or a subscription.
- **The tool itself.** Nobody in the study ran it. "Works" rests on the project's own tests and timings.
- **Any other project.** The older app is the only yardstick, and 91 of its clock hours overlap this one's.

### The framing

- Each question carried one hypothesis labelled as the one "the project would not enjoy".
- The framing set the unit, the owner clock hour, that four chapters divide by. It counts a click as an hour
  and reading as nothing.
- The author of the first conjecture designed its test, and the test could not fail.

### The calendar

- The last five days carry much of the vivid evidence. The rebuild looks of 3 to 7 December appear in five of
  seven chapters. The rise in "serious" marks is one day; without it there is no rise (ch. 4).
- In the week of 9 November four things changed at once: the rule book was rebuilt, the designing model
  changed version, the "step" was first defined, and work on the older app began. Every before-and-after in
  four chapters crosses that week.

### Surviving findings I would still hedge

- **Work lands faster in his absences under a grant** (ch. 3). Nine absences, one night holding 76 of 211
  commits.
- **Any single count of "likely" review findings** (ch. 4). Three readers gave 37, 20 and 54 of 100; the
  reader from another family gave the highest.
- **The split of his hours between the project's machinery and the tool** (ch. 5). Machinery is 45% by one
  rule and 38% by another, and the chapter calls the split not settled.
- **"About half of recommendations done"** (ch. 7). Hand classes, a second reader who could see outcomes in 22
  of 132 inputs.
- **"The outside design needs a third to a half of the code"** (ch. 2). One run of one model, nothing built.
- **Steps closed per owner hour fell** (ch. 6). The comparison crosses the week in which a step was first
  defined.
- **My own two counts**: the "stakeholder" search and the tally of flagged sentences.

---

## D. For the owner

Corrected and re-ranked. The printed form is in chapter 9. Items 1 to 5 rest on findings that a breaker and
the outside reader both attacked. Item 6 is a thing to try on thin evidence. Item 7 is a suspicion nobody has
attacked.

1. **Your own hands on the tool are the strongest test the project has** (was D1). Two sittings, 20 requests,
   9 that no blind run had reported; about a minute at the desktop window; a refusal seen on 29 November whose
   cause was found on 7 December (ch. 5). Supported. Do the timed first run you agreed to, then use it for a
   week.
2. **A number that moves you should come with its unit and its bill** (was D5). The 22,000 lines; four of four
   like-for-like estimates shrank (ch. 2, ch. 7). Supported, on four pairs.
3. **Nobody outside the agents is shown reading the checks that protect the game company** (was D3). The
   weekly run failed twice in five; an agent read it; GitHub mails you a failed run (ch. 3). One loosening, on
   your typed yes. Your "no checkpoint" answer had a condition, and its extension to the program you kept is
   agent text you pasted. Supported as facts; that anything is unsafe is not shown.
4. **The reviewer's "serious" has no word about likelihood** (was D7). 36 to 40 of 46 (ch. 4). Supported.
5. **Decisions taken in your name are not coming back to you** (was D8). 13 decisions, none reopened or named;
   you asked what was done in 6 of 49 returns and answered a waiting summary in 29 (ch. 3). Supported; whether
   any is wrong is unknown.
6. **Ask the one interested player** (what is left of D2). The agents' review of 25 November proposed it;
   nobody but you is known to use the tool (ch. 5). Thin; a thing to try.
7. **Whom you tell sessions the work is for** (was D4). My count, unattacked. A suspicion.

Dropped from the first version: D6 (its evidence changed and both its actions were unsound). Cut down: D2,
which said the release decision was being "made by default". He made it, in words, on 6 November; what is left
is item 6.

---

## E. For a future agent on this project

Corrected. Chapter 9 prints twelve rules that differ from these in two places: for want of room it leaves out
rule 7 and the clause on trials in rule 12, and it adds one from chapter 7 (start a self-study from earlier
outside critiques).

1. Give a number with what was counted and in what unit, and never add program lines to test lines (ch. 2).
2. Before you propose a remedy, count its gain item by item and give its cost. Four of four estimates shrank
   when counted (ch. 7).
3. Put a prototype's limits in the headline, not the body (ch. 7).
4. When you place work before the release, say what waiting costs. It was put plainly once (ch. 5).
5. Before you call something blocked, name what blocks it (ch. 5).
6. If the owner's assent was a click, record that it was a click and who wrote the words (ch. 3).
7. When a size line makes you cut, say what you cut (ch. 6).
8. Have a blind run log in and start the tool itself on an empty store (ch. 5).
9. Grade a fault by how likely it is as well as how bad (ch. 4).
10. In a round that answers a review, try removing first, and say what the round removed (ch. 4).
11. When you retire a rule, put its reason on the first line of its new home, and name a file's tests when you
    print its rules (ch. 1).
12. When you decide in the owner's name, say so in the report he reads on his return; close your trials when
    they fall due; and do not ask to start each step of a series he has approved (ch. 3, ch. 7).

Dropped: "offer the release in both frames" (the delivery reviser cut it as unsupported).

---

## F. Questions for a second interview with the owner

1. **"Without the desktop window, would you have released in late November?"** The delivery chapter's own
   first question; it replaces mine about 18 November, which assumed the agents' framing came first.
2. **"When you tell a session it is a main stakeholder, what do you want it to do differently, and has it?"**
   Tests the one suspicion in A2 that nobody has attacked.
   [Correction added at publication: the count behind this question was re-read during the revision of chapters 8 and 9 and found not to support the description it rests on (see `revision-08-09.md`, section E). Nothing printed in the chapters rests on it.]
3. **"In the stretches where the log shows no message from you, what were you doing?"** Calibrates every
   sentence about haste or absence.
4. **"What tipped the decision to keep the background program?"** The session is not on record.
5. **"Do you read the mail when the weekly fault-planting run fails?"** The delegation chapter says only he
   knows.
6. **"Roughly what did these six weeks cost in money, and has the cost ever changed a choice?"**

---

## G. What I changed my mind about

### Between my first notes and the first version

- I thought the investigators' surprises were the claims that fell. What fell was a kind of claim, not the
  surprising ones.
- I thought the errors about the owner ran toward harshness. They split ten and ten.
- I expected the third conjecture to hold.
- I thought "outside against inside" was the line. It is nearer to "run against read".

### Between the first version and this one

- **I wrote that the agents' leaning on the release came first and that nobody questioned the premise.** Both
  were my sentences over another reader's count, and both are withdrawn. The owner set the date aside in his
  own words, and an agents' review weighed a release.
- **I wrote that small release fixes lacked only a place in the order.** The record cannot show why they
  waited.
- **I wrote an account of why weight gathers.** Three of its four supports changed.
- **I wrote that counts held.** Mostly, and I had not looked hard at the small ones.
- **I proposed two measurements to the owner that were unsound**, and one rule to agents that had no support.
- **I flagged "took 7 and 23 minutes" and one misread message of 30 October.** The rebuilds reviser withdrew
  the durations. That flag held.

### Not for print, gathered here

[withheld at publication: a list of private details kept out of print]
