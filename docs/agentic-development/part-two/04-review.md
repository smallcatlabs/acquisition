# What does review buy, and when does it become churn?

## In plain words

In this project AI agents write the code. Before a piece of work that
changes the tool or its checks is closed, a second AI reads it and lists
faults (this chapter calls each such review a reading). By rule it comes
from another company where one is installed. Since 9 November it marks
each fault serious, medium or minor. The builder fixes or declines each;
a fix that changed what gets built is read again, up to three readings
unless the owner allows more. A written plan for the work (the project
calls it a brief) gets one reading. The tool is for players of an
online game, and nobody but the owner uses it yet. Dates are the
owner's local time, US Central.

The study asked whom the findings protect, what review costs, and when
it turns into churn: work that protects nobody, or finds only what
would have been caught anyway.

**The short answer.** Review reports a fault in most of the work it
reads. About half of the faults it marks serious or medium would
first reach a builder, not a person using the tool. Readers judged
that only one in seven to one in five would reach a person in
ordinary use. Whether reviewed work is safer cannot be told, because
almost nothing went unreviewed. The one place the project tested
what review is worth was a second reading of a plan. It mostly
repeated what was already caught, and the project dropped it.

1. **A second reading of a plan mostly repeated what was already
   caught, and the project dropped it.** For four plans, the project
   ran a second reading and kept its result sealed, so that nobody
   could act on it. The work was built and read as usual. Then the
   sealed reading was opened. It had raised 21 points. Eighteen had
   been dealt with anyway. One of the other three went on to cause two
   later rounds of fixes. The owner then ruled that a plan gets one
   reading.
2. **Most first readings of built work report a fault.** Of 258 first
   readings, 213 reported at least one. About six in ten reported one
   marked serious or medium. The study did not check that each was
   real.
3. **About half of the serious and medium findings would first reach
   a builder, not a person using the tool.** Three AI readers, one of
   them from another company, each sorted the same 100 findings drawn
   at random. They judged that between 45 and 50 would reach a player,
   a player's AI assistant or the game company. All three agreed on
   this split for 94 of the 100. Most of the rest would first meet a
   later builder, such as a test that does not test what it claims. A
   builder's fault can still matter to a player: one reader judged
   that 17 of 47 such findings bear on the game company's limits or on
   what a player sees.
4. **Few findings would reach a person in ordinary use.** The readers
   judged that between 14 and 20 of the 100 would both reach a person
   and be met in ordinary use. Nobody but the owner has used the tool
   yet, so these are judgements, not counts of harm.
5. **"Serious" does not mean "likely".** Its written definition says
   nothing about likelihood. Reviewers marked 46 findings serious from
   9 November on. One reader judged that 6 of those would be met in
   ordinary use. A second reader graded half of the 46, and at that
   rate would put it nearer 10.
6. **Review is quick in machine time; the owner's time on it was never
   measured.** The study could time 46 readings (not the 46 above), all
   on one computer over five days. Half took under 1.3 minutes. Half the
   fix rounds took under 12 minutes of clock time from one reviewed
   change to the next. From 11 November the owner was asked nine times
   how many readings something should get.
7. **Later readings mostly find faults in the fix.** Of 30 findings
   from second and third readings, drawn at random, 18 were faults the
   fix introduced. 10 more were the old fault left in another place.
   Later readers are told to check the fix, so this cannot show how
   many older faults remain.

**Why it matters.** The project knows what a reading costs in machine
time and not what it is worth. The one time it held a reading back
to find out, most of what the reading said had been caught anyway.
The same test has not been run on built work, where most of the
reading happens.

How sure: firm on whether a finding reaches a person, where the
readers agreed on 94 of 100. Less firm on "likely", where their counts
ran from 14 to 20. The timings cover one machine for five days.

What nobody could find out: whether reviewed work is safer. Almost no
product work went unreviewed, so there is nothing to compare. The
title's question is answered only for a plan's second reading; the
same sealed test on built work could answer more. The owner has not
yet sorted findings himself or said what he does with them.

## What we expected

Predictions written before any table was opened; five were wrong:

- 85% of first readings with a serious or medium mark. It is 59%.
- Paperwork-or-nobody findings 10 to 30 of 100, builder ones 20 to 30.
  They were 3 to 12 and 43 to 48.
- Half the serious marks holding a strict test. 6 to 10 of 46 do.
- A third of re-reading findings old faults. It is 2 of 30.
- 5 to 15 minutes a reading, 30 to 90 a fix. About 1 and 12.

Three were right: the plans' sealed test recounted as the project said;
asking what could be removed did not reverse the fixes' direction,
though too few rounds followed to see a smaller change; reviewed work
could not be told from unreviewed.

## The evidence

### 1. A plan's second reading was tested sealed, and cut

The owner agreed the test on 25 November. For four plans a second
reading was saved unread, the build went ahead, and the sealed answer
was opened when the build's first reading was in. The step closes
count raised against still standing: 0 of 6, 2 of 7, 1 of 6, 0 of 2.
The ruling commit calls the three "none serious"; the second close
says of one that "it is where the next two rounds' trouble came from".
Shown three options on 27 November, the owner chose one reading per
plan. Limits: four plans; the sealed reading followed the first
reading's fixes, so it tested a second reading of a plan already read;
"dealt with" was the building session's judgement.

### 2. Half the findings first reach the build, and that half is mixed

A *finding* is one fault the reviewer names. 100 of the 429 marked
serious or medium in readings of built work were drawn at random, marks
removed. Three readers classed each by who would first meet it, not
whether it was right: the investigator and a second reader, of the
builder's model family (Anthropic's Claude), and a third of the
reviewer's (OpenAI's, run through Codex). The breaker, a fourth of the
builder's family set to knock the investigation down, classed a random
40 blind.

| Who would meet it | First | Second | Third (Codex) |
| --- | --- | --- | --- |
| The game company | 1 | 1 | 1 |
| A player's data or money | 5 | 6 | 11 |
| A player's convenience | 27 | 35 | 21 |
| An AI assistant reading the output | 12 | 4 | 17 |
| A later builder | 43 | 48 | 47 |
| The project's paperwork only | 6 | 2 | 0 |
| Nobody | 6 | 4 | 3 |

On "reaches a person or not", each pair of the three agreed on 95 to
97 of 100 (Cohen's kappa, agreement beyond chance where 1 is perfect,
0.90 to 0.94), all three on 94; the breaker matched each on 90% to
98% of its 40. On the exact class all three agreed on only 71.

The case said review protects "the record"; on its own numbers that
fails (paperwork plus nobody, 3 to 12 of 100). The breaker, not
blind, split the 47 that two of three readers called builder-facing by
what each is about: 9 concern checks that hold the game company's
rules (the single path every request takes, the send timers), 2 more
weakly; 8 tests of what a player sees (backup and restore, the release
download); 2 misleading comments; 7 test tidiness; 19 only the
project's own apparatus (research sheets, the issue tool, experiment
rigs, the live-run driver). That last group is where churn could bite;
nobody counted how many were fixed, or with how many lines.

Two cautions. Product source against anything else matches each
reader's split on 85% to 87% of rows: readers may have sorted by the
file a finding names, and the builder share mirrors what the project
sends to review, "a tool, the gate, a workflow or the shared test
harness" (the gate is the script of checks every change must pass).
And medium is "a fault a user or an agent will meet"; builders are
agents, so medium on a builder's fault is no misuse.

### 3. One in five to one in seven would likely reach a person

Reaching a person and likely in ordinary use: 14 of 100 (first
reader), 15 (second), 20 (third). Counting builders too, they judged
37, 20 and 54 likely, and agreed least here. The one likely fault on a
player's data: armour searches with a minimum put items of 20% quality
on the wrong side of the bound. The one facing the game company (a
request resent after a restart with a token it had refused) is
unlikely. The owner wrote on 7 December: "nobody else has used this
yet."

### 4. The serious mark has no likelihood term, and did not rise

Since 9 November serious is "an invariant, data loss or a wrong
answer", medium "a fault a user or an agent will meet", minor "a fault
in a case unlikely in practice, or in words alone".

The investigator read all 46 serious marks since (45 on builds and
fixes, 1 on a design) against a stricter test, a case met in ordinary
use: 6 held; 28 needed inputs nobody types (a weight of 10^34), a
corrupt file, a rename with a second account taking the old name, or a
race; 12 were not serious by that test. The breaker graded a random
23 blind, agreed on 20 and held more ("ilvl 160" shown for item level
80 is a wrong answer); at its rate, borders in, 10 of 46 hold. By the
instructions' words 21 of its 23 are serious: the marks fit the
definition, which says nothing of faults never marked.

The case said the mark drifted sixfold. Serious marks per reading:
0.04 before 9 November (8 in 189, undefined), 0.14 to 24 November (19
in 136), 0.23 after (26 in 111). 7 December alone, a day of number
limits that drew clusters of like findings, had 15 in 19; without it
the last is 0.12 (11 in 92). A per-reading rate also moves with what
was read: this shows no rise, not a steady bar.

The attack moved the bar twice. A race "on one machine" is this
design's normal state, one background program serving several
frontends at once; the five races stay unlikely only because each
needs a rare act in the window (logging out). And a fault facing the
game company, whose registration the older app's users share, is
judged by consequence. Weighting that one fault and the few touching a
player's own notes, the breaker put the holds at about 9 or 10.

### 5. Quick in machine time; the owner's cost is decisions

Reviewer time: 46 readings on the project's workstation, 2 to 7
December, median 1.3 minutes, longest 3.2; most of the period's ran on
the owner's laptop, untimed. Across 171 fix rounds, the median from
one reviewed commit to the next is 12 minutes of clock time (quartiles
9 to 18), holding the reading, the fix, the checks and any wait.
Tokens, money and the owner's time were not measured; none of his 35
pasted or relayed messages in this period carries a review answer. Of
85 issues filed as waiting on him, 10 were about how many readings
something gets, all from 11 November; 9 came to him.

### 6. Re-readings find the fixes' faults, where they are told to look

Of 221 findings in later readings, 30 drawn at random were checked
against the code before the fix: 18 the fix introduced, 10 the old
fault left in a sibling, 2 older faults missed. The re-reading prompt
says to judge "against those findings, not the brief's build lines",
and a further reading is ordered only when the last found something
that changes what gets built. The sample
holds faults found, not those missed; a race in shared test code that
had passed its readings was found by the checks run after each push.
The one near repeat, two readings ending at one commit from different
starting points and issue texts, found the same medium fault.

The reads that stopped work or reversed a conclusion had a different
task (attack a design, break a draft), from both families. The owner
asked for such a read four times; on 2 December he typed: "With
multiple rounds of review, there is often a meta-pattern or blind spot
that is out of scope for the reviewers."

### 7. Fix rounds add, and their lines last as long as any

Counting code only, fix rounds added a median 102 lines and removed
28; 8 of 142 removed more than they added; 56% of what they add is
test code. From 25 November the prompt asked "what could be removed
instead"; net-removing rounds went from 6 of 110 to 2 of 32, too few
to tell. On lines added before 7 November, the ones with 30 days to
run, 69% of 13,031 fix-round lines survived, against 79% of 53,456
build lines; the case read that as churn. Every commit, same rule: 69%
of 91,325 lines, and about 69% with fix rounds left out. That shows
persistence, not worth; the builds' 79% comes from whole-build diffs,
which hide lines rewritten inside. A fix can cost more than its lines:
on 7 December one that answered a serious mark refused numbers the
tool itself writes, and was taken back out the same day.

### 8. Safer afterwards: cannot tell

Reviewed *steps* (a unit of work with a plan, a build, a review and a
closing commit) were compared with unreviewed ones by later commits
naming a fault. Only 8 unreviewed steps touched code, all tests,
documents or measurements. 3 of 15 size-matched reviewed steps and 1
of 8 unreviewed had such a commit within a week: noise. The review
rule's reason, "the rounds left unreviewed let through none found
later", was written on 30 October about the first group of steps,
whose unreviewed rounds were one comment fix and the closes. It
entered the rule book on 9 November, unmeasured since.

Asked how he checks work done while he was away, the owner wrote on 7
December: "i sometimes review PRs and issues on github, or check a
README file, but usually ask in chat about what was done." Of his 934
typed messages in this period, 66 use a word about review. Before 9
November some answer findings one by one; from then, when the rules
let sessions answer findings, the study found none on a single one.

## Dissent

The breaker holds that the case has not separated its reading from a
rival: review is a cautious project's ordinary cost. At its strongest:
a reading takes minutes, a fix round twelve; what review adds lasts
like everything else; it finds something in 83% of first readings; a
fault fixed before any user is fixed cheapest; and for an owner who
finds the project's rules "often too complex or technical for me to
understand" (7 December), tests and checks are an instrument of
control, though not his only one: he agreed the sealed test and chose
among its options. Where it fails: it shows low cost, not benefit,
and does not answer the 19 of 100 that touch only the apparatus.

Two rivals stand. A reviewer told to list faults reports something
whether or not each is real or matters; checking a sample of first
findings against the code, clean readings kept in the count, would
separate that. And readers may sort by file path more than by effect;
re-sorting a subset with paths hidden would show it.

The investigator holds that the serious mark overstates harm; the
breaker, that the fault is the definition's. Three of the four
readers are of the builder's family, which runs this study. The one
outside, the reviewer's, found the most that reach a person (50) and
are likely (20); one reader cannot separate a family from its own
threshold. The outside reader that attacked this chapter's draft is
that same model, which by rule wrote most of the reviews; several
corrections here are its.

## What this means

**For an engineer new to this way of building.** An outside reviewer
cost a minute or two of machine time a reading and reported something
in most first readings; this study cannot tell a second vendor from a
second reader, nor show what was prevented. Put likelihood and
consequence in the severity scale. Later readings look where pointed
and do not show what is left; to learn that, seal an extra reading,
build without it and count what still stands.

**For a builder learning as they go.** Read "serious" as "a broken
rule, lost data or a wrong answer, if it happens", then ask who would
ever trigger it. Expect a second reading to find faults in your fixes.

**For an agent working on this project.** Before answering a finding,
write down who would meet it first and how: a player, an assistant,
the game company, a builder, nobody. Decline it in words only when you
can say why nobody reaches it, because fixes bring faults: 18 of 30
sampled later findings were a fix's. Keep a fix to its finding; one
that changed the whole search language inside a fix round was taken
back out the same day. Do not read a serious mark as likely harm.
Judge a race by the act that must coincide, not by "one machine",
because one background program serves several frontends. Judge a
fault facing the game company by consequence, because one incident
can cost the standing every user of the shared registration needs.

**For the owner.** Three changes to consider:

1. Add likelihood to the serious mark ("in a case a player or agent
   will meet in ordinary use"), keeping consequence for faults facing
   the game company or a player's own notes. Cost: rare but grave
   faults outside those two may wait. Undo: revert one line; what was
   skipped stays skipped until reopened.
2. Most of the nine questions on counts asked whether a fourth
   reading was due. Let a session order one when the third still finds
   faults in the fix, and say so in its close. Cost: no stop at the
   third. Undo: restore the clause in the rule on who decides.
3. Monthly, run the sealed test on one build, and have a session
   follow 30 findings to their fate (fixed or declined, lines spent).
   Cost: one reading and a session's time, unmeasured. Undo: stop.
   Neither shows what review prevents.

## Evidence note

- Range `10c40dc2..2db7dc95` (freeze 2026-12-07). C175 (what is
  reviewed), C176 (how many times), both `8bd924bb` (2026-11-09),
  which first defined the marks; C175's reason first at `38509751`
  (2026-10-30). C177 (outside reviewer); C170 (the owner's classes).
  Sealed test: closes `efc89a08`, `710f130c`, `c6957e7a`, `6e1b48ec`;
  ruling `7ecbd1b1` (#355). Removal prompt `6062ff90`; armour fix
  `8e762a32`; fix taken back `8e02bd58` (#484); near repeat: the two
  saved readings ending at `b47a6203`.
- All under `part-two/evidence/review/`. Of 436 saved readings of
  builds and fixes, 30 name Codex, 7 a Claude reader, 399 none
  (`attack/out_parser_effect2.txt`). Seeds: `sample_4c.tsv` 4003,
  `attack/breaker_marks_4c.tsv` 20261207, `attack/breaker_p1_grades.tsv`
  46, `sample_4b_classed.tsv` 4002. Scripts: `scripts/` (rounds, cost,
  growth, outcomes, owner messages), `attack/` (agreement, file rule,
  builder split, grade compare, survival), `revision_checks.py` (the
  46, survival without fix rounds, message counts).
- The third reader and the outside reader of the draft are the same
  OpenAI model run through Codex, the tool that by rule ran most
  reviews. Owner quotations: answers of 2026-12-07; the 2 December
  message typed, not pasted.
