# Does a self-study tell the owner anything he did not already suspect?

## In plain words

Seventeen times in six weeks the owner asked his AI agents to step back
and judge their own project: whether its rules had grown too heavy,
whether its tests were the right kind, whether its core should have been
built differently. Each time, one agent or a team of up to twenty-five
read the code and its history and wrote him a report. The rest of this
chapter calls each of these a look. (Chapter 2 examines three of them
in detail, and counts them as four.) The chapter asks what the
looks told him that he did not already suspect, what they cost, and what
makes one worth believing. Dates are the owner's local time, US Central.

**The short answer.** More often than not, a look's first report
agreed with what he seemed to expect. When he named a problem he
suspected, the look confirmed it. Four times an agent's claim about
what a change would save was later counted like for like, and each
time the saving shrank. About half of what the looks recommended was
then done.

1. **The looks took about a fifth of the hours in which the owner
   messaged the project.** The study counted each owner clock hour, an
   hour of the clock in which he sent at least one message: 371 from 26
   October to 7 December. In 83 he sent one to a look's session. Such an
   hour is not an hour of attention.
2. **When he suspected a problem, the look confirmed it.** Five looks
   asked whether a problem he suspected was real: rules piling up,
   text growing. All five said yes, each with a count behind it. A
   yes does not show that his worry was well judged.
3. **When an agent's estimate of what a change would save was later
   counted, the count was smaller.** The study could compare like with
   like four times, and all four fell. An agent estimated that
   dropping the project's background program would delete about
   10,000 lines of program code. Counted, it was 5,600, and the owner
   kept the program. Each first estimate was an agent's, not the
   owner's. Twice the new code a change would need was never counted.
4. **About half of what the looks recommended was done.** The looks'
   reports made 229 recommendations and predictions. The study checked
   132 of them, weighted to stand for all. An AI agent marked each one
   as done or not. Of those that called for action, it found 54% done.
   A second, stricter agent found 50%. Both found about two thirds
   done at least in part. Before counting, the agent running this part
   of the study had guessed a third.
5. **The same diagnoses kept coming back.** The looks found seven
   times that "every size limit gets written right up to the limit",
   and six times that "nothing old is ever removed". Later looks
   usually measured again from scratch. Once, a model from another
   company corrected a claim. The next look kept the correction, but two
   records eleven days later repeated the claim uncorrected.

**The idea this chapter set out to test was not settled.** The idea
was that a report tends to agree with what the person asking seems to
expect, unless something outside the conversation can contradict it:
a measurement, or a reader told to find fault. The study's first test
counted every look as having some outside check, so it could find no
exception. A stricter test counted a check only if it could have
contradicted the look's main claim. Fourteen looks could be scored
that way. Nine had such a check, and in 6 of them the first report
agreed with what his opening words seemed to expect. Five had none,
and in 3 the first report agreed. Fourteen looks are too few to say
more.

**Why it matters.** A yes came every time the owner named a problem he
suspected, so the yes alone tells him little. The looks went beyond a
yes where a count came out smaller than an agent's first claim.

How sure: two agents counted the hours separately and agree. The same
two classed the recommendations and agreed on about three in four.
Both are of the family being judged; one of another family checked.

What nobody could find out: whether any look changed a decision the
owner would otherwise have made, or what he knew before each one.
Asked about the first part of this case study, a report much like
these, he said its effect was indirect: it changed "how and when" he
steps in to check. The record counts hours, not what he learned.

## What we expected

The investigator wrote ten predictions before opening any table. It
expected 12 to 16 looks (17); first answers with the lean in 7 to 9 of
about 10 (8 of 13 by its rule); about a third of recommendations done,
with 60% as its surprise line (61% as first counted, 54% weighted); 40
to 80 owner clock hours (83); and a modest gap in review rounds by
judge (none found, on a sample too small to show one). The question's
framer expected recommendations to lapse "because nothing carries
them". For about half, that was wrong.

## The evidence

A "look" is a self-study: one agent or up to twenty-five read the code
and history and report on his question. Its "lean" is what his opening
words suggest he expects. An "outside check" is a clock, a count of real
files, a guess written before counting, or a reader of another kind told
to break the report. The investigator built the case this chapter
reports; the breaker is an agent charged to knock it down; the outside
reader, OpenAI's model run through its Codex tool, attacked the chapter.

### The idea under test, and why this evidence cannot decide it

The investigator scored 8 of 13 first answers with the lean and 5
against, found an outside check at each of the five against, and
concluded the idea survived. The breaker showed the test could not
fail: any count of real things (issue states, commit or line counts)
earned the mark, so all 17 rows have one. Two of the five "against"
answers went against an agent's guess, not his lean.

The breaker re-scored with a rule fixed before re-reading: the lean is
the owner's own, and a check counts only if it could have contradicted
the headline claim. With such a check, 6 of 9 first answers went with
his lean; without, 3 of 5. One without a check went against him, but
its own prompt had invited the answer "right as built": a weak
exception to the strong form of the idea, while 6 of 9 against 3 of 5
cannot test the weak form. This re-class was not blind. What fits the
idea: the three answers that went with his lean on reading alone were
each narrowed, reversed or shrunk once something was counted or
attacked. A rival with no lean fits as well: a visible symptom gets
"yes", and a remedy's size a large estimate from reading and a smaller
one from counting.

### What the looks confirmed

Five looks asked whether a suspected problem existed: stale issues, test
scaffolding, rules gathering cruft, rules that never retire, a stale
list of next work (the project calls it the road). He opened one on 9
November with:

> I suspect it has accumulated some cruft

All five agreed, each on a count. A count shows the thing exists, not
that it is too much; such growth shows in nearly any project.

### What the looks changed: the size of a cure

Four first estimates of a gain were later counted on the same basis,
and each came out smaller. Each was an agent's:

- Dropping the background program: about 22,000 lines, 10,000 of them
  program lines and 12,000 test lines. Counted, the program lines that
  would go were 7,207, then 5,600. The owner kept the program. His
  message reopening the design on 3 December began with the figure
  ("Saving 22,000 lines of code is significant"), then other reasons.
- A simpler background program: a third of its program lines gone,
  predicted first. Counted: 4.8% lose their reason, and 19.5% even if
  every rewritten or undecided item went whole.
- Old rules: about 115 could go, a reader's guess from headlines.
  Counted: 31, and 17 more after small work.
- Search: the first report's headline, from timed prototypes, was
  "100–400× faster", and its body warned the prototype was far thinner
  than the real code. Within half an hour the team's build plan set a
  target of under 100 ms at 44,000 items, about ten times faster. As
  built: 50.5 to 66.6 ms against 1,001 to 1,059, 15 to 20 times
  faster. The headline shrank; the plan's target was met.

The investigator wrote that the cure always came out smaller than he
hoped: nine shrank, none grew. The breaker narrowed it: the hopes were
agents' numbers. The outside reader narrowed it further: one of the
nine set the reading's share of an agent's whole context beside a cut
of a third in the reading, and this chapter's first version set 22,000
program and test lines beside 5,600 program lines. Of three counts the
breaker found larger than predicted, two were not misses (a floor that
held, a list predicted incomplete). One stands: a reader arguing
against replacing the socket programs use to reach the background
program put that code under 15% of three packages; it was 19%. The
plan's lead had put it at about 9,500 lines; counted, about 4,340.

Costs were sometimes counted: the search build measured storing items
half again as slow. But both plans to drop the socket or the program
left the new code uncounted: 1,700 to 3,100 lines, "the lead's estimate
and never measured", and "Nothing is netted off for the code to be
written".

What stands: four first estimates of a gain, all agents', shrank when
counted like for like. Three explanations fit, and this evidence
cannot tell them apart: distant guesses run high; only the number that
looked large got counted; or estimates lean the way their maker leans.
The socket code fell below its proposer's figure and rose above its
doubter's, which fits the third; one case cannot carry it.

### What the looks cost

Of his 371 owner clock hours (hours with a message to any session) from
26 October to 7 December, 83 (22%) held a message to a look's sessions,
1 to 15 a look. A click fills an hour; work without a message does not
show. Sessions that also built things count whole; each look's first two
days alone give 79. Agents worked 1,700 minutes (gaps under five), 1,996
with helpers. On 7 December, before seeing any hypothesis, he said of
part one, not of the looks:

> it's informed my thinking, but the impact is indirect--e.g. it's
> changed how and when i intervene to check the governance and cruft
> accumulation.

He has also said he runs this project partly to learn. On that account
a look can be worth its hours without bringing news.

### What was done afterwards

The investigator classed 132 recommendations and predictions: all 107
in the looks' top-level reports and a seeded 25 of the other 122. Of
the 104 that called for action, 63 were done (61%), 6 in part, 14
filed and open, 9 lapsed with no trace, 3 declined, and 9 running, too
recent or not taken. Twelve of 132 were made again by a later look.
The 61% treats the sample as everything, but top-level items were
done more often (53 of 82) than the others (10 of 22), which were
drawn at about one in five. Weighted for that, the rate is 54%.

The breaker classed a seeded half before opening those marks, and
agreed on 51 of 66 (kappa 0.69, where 1 is full agreement and 0 is
chance). Its disagreements lean one way: seven "done" items had a
named part never built. One "done" matched names only: a rule a
reviewer asked to run as a trial was retired about an hour later, and
the trial never ran; there the breaker is right. On those 66 the
investigator has 33 of 50 actionable done (66%); the breaker 26 of 52
(50%), 36 (69%) at least in part. Weighted, the breaker has 50% and
65%; the investigator 54% and 63%. Elsewhere neither is better shown.

Trials fared worse. Of eight set to end after a look and now due, four
were counted, the product's speed targets among them. Four were not
closed by the freeze: the reading look's re-run, a predicted cut in
reading, a test file predicted to fall from 8,300 lines to 3,000 (it
has 8,353), and a count the method look promised.

### What kept coming back

"Every size limit gets written right up to the limit, and the cut
words leave no trace" was found seven times between 26 October and 6
December; "nothing old ever gets removed" six. Later looks usually
re-measured on a new base, so no two counts sit on one scale. The
removal verdict did move: after he asked late on 26 November whether any
rule could retire (be cut to one line), 7 did within the hour and 52 by
the next afternoon; the December look said what one clean-up removed
grew back in nine days. On 25 November an
outside model narrowed "review can only add" to a build's rounds and
to builders not acting on removals; the next day the reading look
recorded the claim as killed. On 6 December two records stated it
unnarrowed, citing a page from before the fix.

### The step-level test

The idea also predicts more review rounds where a reading judges a
reading. A "step" is one unit of work, usually a written plan (the
project calls it a brief), a build, an outside review and a closing
commit. The investigator drew 61 steps, found reading-judged ones took
fewer review rounds (1.12 against 1.50 for test-judged), and called half
the idea refuted. The breaker agreed with 27 of 30 of its classes blind,
and showed the test could refute nothing: 8 reading-judged steps, a
difference of −0.38 rounds (95% interval −0.93 to +0.28), all small
steps with no plan, where the idea placed churn in plans. Measured
there, before a 27 November rule gave a plan one review, plans reached
two or more rounds in 82% of 57 series against 52% of 197 builds, which
the review policy of the time could explain too. Neither refuted nor
supported.

## Dissent

The investigator held that the idea "holds in part": checks turned
answers against the size he hoped for, not his direction. The breaker
accepts the shrinking and rejects the rest: the lean was usually an
agent's, the direction test cannot fail, and the step test was aimed
at the wrong place. Nor does it accept that the agreeing answers were
"mostly right": a recommendation done is not shown right. The
strongest rival needs no lean: symptoms are visible, distant estimates
run high, and only gains get counted. Every result here fits it. The
outside reader names two tests that would separate them: give readers
the same evidence with only the stated expectation changed; and record
every estimate with its unit and outcome, followed up or not.

## What this means

**For an engineer new to this way of working.** Agents asked whether a
problem exists confirmed it every time here, on a count. Their
headline figure for what a fix saves is the weak part: four checked
like for like all shrank. In the search case the team set a target
ten times below its headline before building, and met it: read the
target, not the headline.

**For a builder learning as they go.** Write your own guess down, and
keep it from the agents, before they count: only then can you tell
whether a look told you something new. When a number moves you, ask
whose it is and what it counts: the 22,000 lines summed program and
test lines, and the program part, 10,000, became 5,600 on a count.

**For an agent.** Before giving a gain, write the estimate, its unit
and the method that will count it: none of the four here kept its
first size. Put a prototype's limits in the headline. Count a cost as
carefully as the gain, or say it was not. Before restating a verdict
on the project's habits, search earlier looks' outside critiques for
it: one correction was carried once, then lost. End a trial in its
count or a line saying it was superseded: four of eight did neither.

**For the owner.** Three things to try, untried here, each dropped by
leaving it out. Before a look, write in a minute what result would
change which decision; if none would, give it an hour budget as
learning. Ask its agents to start from earlier outside critiques on
its subject. Keep the habit measures as one script with a fixed base,
about an agent hour to write.

## This study as the eighteenth look

This case study is the next look, by the same model family, and shows
the pattern in three places. It was asked with a lean: the idea under
test was written, with a list of what fits, before any count. Its
central test could not fail, since every row was coded as having a
check. And the investigator's plain-words page restated the idea's own
wording, that each answer against the lean came "every time" with
something outside "in the room", and gave the agents' hoped-for
numbers to the owner.

What worked: a prediction file written first, several of whose
predictions failed; seeded samples, which the breaker redrew; counts
that re-run. What half worked: inputs for a blind second reader, of
which 22 of 132 carried the record's verdict. What did not: the
breaker's re-class of the looks was not blind, and it agreed with two of
the three leans it was given, though each on a count. The framer, the
investigator, the breaker and the writer are all of the family judged.

A model of another family, given only this chapter and the public
repository, then attacked it, and found what the investigator, the
breaker and the writer had missed with the private records in hand.
The search example left out the target set before building, two other
pairs compared different quantities, the follow-through rate came from
an unweighted sample (61% where 54% is right), and a correction called
lost had first been carried forward once. These were errors of
comparison and of reading the public record, not of counting: no hour,
class or tally moved; the search example had come in through the
breaker; and several of the outside reader's own objections overreached
for want of the private records.

## Evidence note

Under `evidence/self-study/`: `predictions.md`, `studies.md` (the
owner's reactions withheld: private session text). Under `scripts/`:
`cost.py`, `ft_draw.py` (seed 20261207), `ft_tally.py`, `repeats.py`,
`steps_draw.py` (seed 60, plus one step by hand), `steps_compare.py`;
with `cost/cost.tsv`, `followthrough/sheet.tsv`, `repeats/repeats.md`.
Under `attack/`: `looks.tsv`, `first_answers.py` (its output withheld:
private session text), `hours.py`, `hours.txt` (83 of 369 hours before
missing messages were restored, of 371 after), `ft_half.py` (seed 4242),
`ft_mine.tsv`, `ft_compare.py`, `ft_facts.py`, `steps_half.py` (seed
4243), `steps_power.py` (bootstrap, seed 1, 20,000 draws),
`brief_vs_build.py`. `revision/ft_weighted.py` (rates by stratum, each
sampled item weighted 122/25). The hour, lean and first-answer scripts
read private session records that are not published.

Records at the freeze `2db7dc95`: the search build's timings; its
programme plan (first at `51cb06d2`, tag `hindsight-end`, 22 minutes
after the first report); the design paper; the simpler-daemon,
store-door and retirement-census records (53 retired at the freeze); the
method look's dissent, item 10; the reading look's
`prior-step-backs.md`. Rulings: C176 (at most three outside reviews of a
build and one of a plan, from `7ecbd1b1`, more on the owner's word);
C214, introduced at `2d33d3b8`, retired at `c38e66e2` for C180.

The investigator classed everything alone. The breaker re-classed the
looks not blind, half the follow-through blind (51 of 66), half the
steps blind (27 of 30), and whether a lean was present (14 of 16).
Re-run and matched: the follow-through tallies, the hours, the step
intervals, the plan-against-build series.
