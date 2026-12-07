# What did the rebuild investigations buy?

## In plain words

The core of this tool is a background program. It alone talks to the
game company's servers, so that one place keeps the tool within the
company's limits on requests. From the evening of 2 December to 6
December, the owner and his agents looked four times at building that
core differently: with no background program, a simpler one, one in
another programming language, and a new way for the tool's other
programs to reach it. This chapter calls each such investigation a
look. The owner started three of them; the fourth grew out of the
third. (Chapter 7 covers all seventeen times the project examined
itself, and counts these four as three.) This chapter asks what the
looks cost and what they bought. Dates and times here are the owner's
local time, US Central.

**The short answer.** The looks changed nothing in the design of the
core, and the owner says it stays for now. They bought two
improvements, both built and kept. They also showed that the largest
redesign would save far less than first claimed. A count of what
would go, less an estimate of the new code it needed, came to a
quarter to four tenths of the first figure. They took most of the
hours in which the owner was in touch with the project that week.

1. **Every look ended with the background program kept, and the owner
   kept it.** Only the first look tried doing without one. His words
   to this study on 7 December: "I think we are sticking with the
   current daemon design for now." (Daemon is the project's word for
   the background program.)
2. **The looks filled most of the hours in which the owner was in
   touch with this project that week.** He sent messages in 27 hours
   of the clock in those days, and in 23 of them at least one went to
   a look; such an hour is not an hour of attention. A stricter
   measure counts only the fifteen minutes before each message he
   typed. By that measure he gave the project about 11 hours in those
   days, and about 8 of them went to the looks. Two small fixes the
   next release needed stayed next in line throughout, and were taken
   up after the last look. The records cannot show whether the looks
   held them back.
3. **The saving that started the largest look got smaller at each
   count, mostly because the design changed and new code had to be
   subtracted.** The first answer said the redesign would remove
   about 10,000 lines of program code. Nobody had counted. When the
   redesign was drawn in detail, it kept one part, holding about
   2,000 of those lines. A count of the files then found 5,600 lines
   that it would remove. It would also need new code: 1,700 to 3,100
   lines, by the lead agent's estimate, which nobody checked. That
   leaves a net saving of 2,500 to 3,900 lines, a quarter to four
   tenths of the first figure.
4. **An added-up number was the first reason the owner gave for
   restarting a design the agent had stopped.** After two outside
   reviews found faults, the agent leading the look stopped it. Its
   report added program lines to test lines and wrote "roughly 22,000
   lines". The owner's message restarting the work opened with that
   number, then asked first for the causes of the faults. The counts
   in finding 3 replaced the number about six hours later, and the
   decision he recorded two days later cites them.
5. **Two improvements were built and kept; the first was already on
   the list of next work.** On a made-up collection of 44,000 items, a
   repeated search went from about one second to a twentieth of one,
   though storing items got slower. A refresh can now be cut short,
   fetching first the parts most likely to have changed; that order
   was only simulated, and no earlier record of it was found.
6. **An AI model from a different company, asked for a fresh design,
   also chose a background program, and estimated a third to a half
   as much code for the same parts.** It saw the requirements and the
   connection types, not the existing code. Half the difference or a
   little more is in the code connecting the background program to the
   programs a person uses. For the request limiter and for login, the
   existing code is just above its estimate.

**Why it matters.** A number that added two different things together
was the first reason the owner gave for restarting work an agent had
stopped. The counted figure came about six hours later, and it was
much smaller.

How sure: the hours and line counts were computed twice, separately,
and agree. Finding 6 is one estimate by one model, never built. Both
savings guessed before an item-by-item count came out larger than it.

What nobody could find out: whether the connecting code is larger
than it needs to be, or the outside model was not told all it must
handle; and how the owner decided, since that conversation is not in
the records, only the reasons his message recording it gives.

## What we expected

Before opening any record, the investigator predicted the first big
saving would shrink five times or more; in program lines it shrank
1.8 to 4 times, and matched for scope hardly at all. It expected 25 to
45 of the owner's clock hours and over half the agents' time: it was
23 hours and 86%, a share that includes building the kept pieces. It
expected 30 to 50% of the attacks' faults to be shared: 4 of 17 were,
6 with partial ones. It did not expect the first built piece to be on
file. Its marks for an outside estimate, near 5,000 lines and near
17,700, mixed two ways of counting; in one unit the estimate landed
between them.

## The evidence

### Cost: the owner's hours, and the release

An owner clock hour is an hour of the clock holding at least one of his
messages; it may hold other work, and is not an hour of attention. From
18:00 on 2 December to 20:00 on 6 December there were 27 here, 23 with a
message to a look. Agent working time (gaps under 5 minutes, subagents
included) was 13.2 of 15.3 hours, 86%; model output, 92% of 4,158,585
tokens. Building the two kept pieces took 7.6 agent hours and 6 clock
hours; the other looks, 5.6 agent and 18 clock hours (one hour held
both). The breaker, the agent set to knock the investigation down,
re-derived the 23 by its own route; crediting the 15 minutes before each
typed message gives 493 of 670 minutes, about 8 hours. Neither rule sees
reading that sent nothing, nor the 4 to 5 December session where he
decided.

The list of next work (the project calls it the road) named two small
fixes, then the release, as next when each look began. Both were taken
up in one session that began at 23:58 on 6 December, four hours after
the last look, and took several items. One closed at 00:21. The other
was built, reviewed and changed by 01:20, then waited for the owner to
check it on Windows; he did, in a 7-minute session, and it closed at
08:57 on 7 December, 108 hours after the first look began. The record
cannot show that the looks were why they waited.

The owner, answering this study on 7 December, on the release: "the
alpha deadline was self-imposed with no external users, and I got
caught up in making progress honestly." On his two projects: "I'm
letting both repos go in parallel to see what we build and what I
learn." The records cannot show whether he counts the hours as lost
or as the learning he wanted.

### The saving that opened the first look

Late on 2 December the owner sent a long prompt that told an agent it
was "not bound by either your memories or this project's rules" and
asked for "significantly less complexity, fewer dependencies, lower
operational costs and greater reliability". The agent answered at
21:47:

> roughly 10k production lines and about 12k test lines exist only
> because it is a separate process

It kept the two figures apart, as did the branch's first record. The
owner praised it and gave the branch's lead agent full authority,
including over the project's rules. Of its 13 claims, 2 survived, 2
survived smaller, 2 shrank, 6 were withdrawn and 1 was never tested.
Three withdrawn ones had been dropped by the project's whole review
on 25 November; the agent withdrew them 23 minutes later on reading
that review. One, a work queue kept only in memory, came back on 5
December and was dropped again that evening.

The design with no background program was drafted, attacked twice by
an outside model in about two minutes each, and stopped by the lead
agent at 13:38 on 3 December, 28 minutes after drafting began. At
13:32, 15 hours 45 minutes after the first answer, it had written
(the project calls the background program the daemon):

> What it buys is unchanged: roughly 22,000 lines of daemon code and
> tests deleted, and no speed.

A search of every recorded session and the branch's commits found no
earlier use of the sum. The stop message said the owner could overrule
it, and at 17:14 he did:

> Saving 22,000 lines of code is significant--it makes the system
> easier to understand, debug, and maintain. I'm not ready to give up
> on this.

The same message asked for the faults' causes before any new design.
By 23:07 the lead had 5,600 production lines deleted, read from the
code, against 1,700 to 3,100 to write, its estimate and never
measured: a net 2,500 to 3,900. It told him: "That is a weaker trade
than the 22,000 lines you reopened this for." The decision he pasted
in on 5 December cites the net figure. About 2,000 of the first 10,000
went because the redesign kept the job queue; with scope matched,
8,000 stands against 7,207 in the files that go, a ratio of 1.1. The
simpler-program look ran the same way: its plan (the project calls it a
brief) predicted at least a third of the production lines would go, and
its itemised count found 1,080 of 22,617 (4.8%), or 4,417 (19.5%) with
items marked "may stay".

The breaker corrected three of the investigator's claims: "shrank
about seven times" (mixed units), "eleven hours" (15 hours 45 minutes)
and "the number then decided four days" (replaced within six hours).

### What was built and kept

The first piece keeps a derived form of each stash tab (a page of the
player's storage) beside the stored facts, so search does not rebuild
it each time. The project's closing commit timed eight questions on a
made-up collection of 44,000 items: medians fell from 1,001 to 1,059
milliseconds to 50.5 to 66.6, and the first question, which builds the
form, from 1,020 to 613. Storing took 2.9 seconds against 1.9, and the
form 49 MB on disk. Parallel work and a faster memory allocator, made
with it, are part of the gain. No one in this study re-measured it. It
had been an open issue since 21 October, with a rule to open an
experiment once an empty search passed 500 milliseconds; the look
found 964 on a made-up collection of that size.

The second piece orders a refresh by how likely each tab is to have
changed, and lets a budget cut the plan short; the study found no
record of it before the looks. Its benefit is simulated on assumed
behaviour: of a day's touched tabs, at 300 fetches a day, 52 to 81%
fetched that day, against 9% oldest first. Also kept: a timing tool,
three written refusals, and a real fault in the existing program,
filed (a block by the company's network front, recorded under one data
folder, is unknown to a program started on another).

### The outside design

A model of a different family was given the five properties the tool
must keep, the project's numbered facts about the company's interface,
and the protocol's types. It was not told the existing size, was told
it need not have a background program, and read nothing else. It kept
one, because a command can hand back a job number and exit while a
refresh runs for hours. The breaker counted the existing code by the
answer's own rule (program lines neither blank nor comment), placing
every file once:

| Piece | Outside estimate | Existing | Ratio |
| --- | ---: | ---: | ---: |
| Request limiter and timing | 1,000-1,550 | 1,568 | 1.0-1.6 |
| Sending and safety checks | 500-850 | 1,847 | 2.2-3.7 |
| Login and key storage | 750-1,200 | 1,222 | 1.0-1.6 |
| Durable jobs and recovery | 1,300-2,050 | 3,891 | 1.9-3.0 |
| Process life, socket, client | 650-1,100 | 6,199 | 5.6-9.5 |
| Routes, mock, assembly | 500-850 | 1,096 | 1.3-2.2 |
| Protocol (given to it) | 838 | 838 | 1.0 |
| Total of these rows | 5,538-8,438 | 16,661 | 2.0-3.0 |

The process-life row holds half to three fifths of the gap. It also
holds the existing code that answers requests, which the outside model
priced with three thin user programs at 650 to 1,050 lines; counted
whole on its side, the total becomes 9,488, the floor 1.8, and the
process-life ratio 2.9 to 9.5. Against its own budget (about 20%
added) the ratio is 1.8 to 2.0. Its minimum tests come to about 4,900
to 7,700 lines, against 32,833. Its largest cut, 900 to 1,500 lines,
stops exposing each child job of a refresh as a job a user can
reprioritize, cancel or inspect. A search of the looks' records for
child, descendant and fan-out near drop, remove or cut found it in
none; a word search can miss a paraphrase.

Against it: one answer at medium effort, no build, no calibration. Its
inputs named the existing mechanisms and it reused them, so it is a
fresh way to build the existing contract, not a design from the
properties alone. It drops more than one request in flight, written
access control on the Windows pipe, and a newer build replacing a
running older one, so the table matches how lines are counted, not
what they do. It counts lines, not ease.

### How the outside reviews weighed the two designs

The two attacks made 17 numbered findings, nine and eight, several of
the second's revisiting the first's. The investigator found 11 only in
the new design, 4 shared outright or in kind, 2 in part. The breaker,
re-classing 6 drawn at random blind, agreed on 5, its one difference
finding more shared. Both readers are of the project's own family.

The attacks' prompts did not exclude shared faults; the second asked
only its headline verdict to name a new way to wrong the company. The
third examination, under the owner's new standard, did exclude them.
The stop rested on the second headline, a fault only the new design
has. What followed for shared faults was uneven: one was filed, one (a
file write that does not sync its directory) was not. One finding
rated high joined a race of two plans for one target, which a written
rule accepts in the existing program, to a lost parent outcome only
the new design has.

### Whether the question is settled

The owner on 7 December: "I think we are sticking with the current
daemon design for now. once the application is roughly feature complete
i'm very open to refactoring it". The written refusals reopen each
alternative when it "costs a user something measured" or on another
event; his condition is in none of them. The first refusal's reason is
that the design "stood neither of two outside attacks"; the design paper
says its third form was not broken, and "what decided was the cost of
everything around it".

## Dissent

The investigator reads the first look as an opening the prompt made:
a rough count set its size. The breaker's rival: the first answer
pointed at a real mass of code where the background program meets
its clients, and erred in the remedy, blaming that size on the
separate process. Each deletion count measured the remedy, so each
shrank; none measured the diagnosis. The matched ratios and the
outside table's largest row fit the rival as well as the case; against
it stand one uncalibrated estimate and earlier estimates that all ran
small. Neither has the better evidence. A cold build of the boundary
piece alone, against the existing contract and lifecycle tests, would
separate them. The breaker also holds that the investigator's "nobody
has tried" a fresh design is now out of date.

A second rival: the 22,000 may have voiced a wish to keep trying that
the owner already held. Only his own account would separate the two.

## What this means

**For an engineer new to this way of working.** The counts were made
by models of the family that wrote the code, and the simpler program's
was a floor by its own rule (unsure items "may stay"); another family
was not tried. "This code is large" and "removing the process removes
it" are two claims; the looks tested only the second.

**For a builder learning as they go.** Here a prompt asking for
"significantly less complexity" got a large saving on paper. Before
acting on one, ask what it includes, for it counted item by item, and
what must be written in its place. The 22,000 here added tests to
program code and counted a queue the design later kept.

**For an agent.** When asked whether something could be much simpler,
give an itemised count of what would go, with its command and scope,
as soon as there is a design to count against, and label any figure
without one as rough: each rough saving here exceeded its count. Do
not give a headline that adds program and test lines; show both parts,
because a sum here reopened a stopped design. Read the last whole
review's list of dropped ideas first, and say which of yours it
dropped. When a figure shrinks, say how much was scope and netting.

**For the owner.** Add your reopening condition, feature completeness,
beside the three refusals' written ones, and give the first refusal
the design paper's reason: minutes, undone by a revert. File the
unsynced directory write with its cost to the existing program:
minutes. Before another look, ask for the itemised count and its scope
first; the simpler program's took about 75 minutes. If the release
matters more than the learning, cap a look's hours before release
items come first; drop the cap if it chafes. A second outside estimate
of the connecting code alone, itemised, with the Windows pipe and
build replacement in what it is told, costs one outside session and
perhaps an hour of reading, and shows only whether the estimate moves.
The stronger test is a cold build of that piece passing the existing
tests on every supported system, on a branch you can delete.

## Evidence note

Under `part-two/evidence/rebuilds/`: `cost.py`, `cost.tsv`;
`revision/kept_vs_built_hours.py`; `attack/owner_hours.py` (attention
minutes); `lines_copy.py`, `lines_count.txt` (22,617 production and
40,876 test lines at `b4e43fc5`, 22,674 and 40,931 at the freeze
`2db7dc95`); `attack/ratios.py` (the simpler program's 7.0 against its
floor is 1.7 against its ceiling); `attack/count_ncnb.py`,
`attack/compare_outside.py` (with and without the request handlers); the
claim and fault sheets; `attack/draw_2e.py` (seed 20261207, 6 drawn);
`ease_proxy.py` (review findings per 1,000 lines changed: the background
program 1.76, all crates 2.22); `predictions.md`; `outside-design/` (one
account name removed; read-only, medium effort, 48,565 tokens).

Commits: stage 1 close `59b61cf4` (timings in
`audits/hindsight-2026-12/ASK-TIMES.md`); the stop `14a4b2e4`;
refusals `0e01e843`; simpler program `28b0c3fa`, `1d784fc7`; the
database-door look `8fea6c3e`; designs `6b85dd1d`, `1cd24d25`,
`9bc4d330` (tag `hindsight-end`; attack prompts in `roadmap/reviews/`);
the list of next work at `8ba57fb7`; #410 `e49c599a` to `ba695a41`; #408
`76a564a6` to `6721957b`, closed `62dea058`. Rulings C212, C213, C98
(500 ms trigger), C42 (budget), C111 (racing plans); issues #32, #457,
#458, #461. The case and the breaker are of the family that built the
project; of this study's work only the outside design is not, and the
attacks during the looks were also by another family. The owner's
quotations of 7 December are his answers to this study. Hours, line
counts and ratios were re-run and matched, and the outside table's
total corrected; the search speed is the project's own figure.
