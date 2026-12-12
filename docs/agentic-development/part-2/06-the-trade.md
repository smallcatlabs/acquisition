# Does the trade pay?

## In plain words

The project has AI agents write a great deal down: rules, a plan for
each piece of work (a file or a ticket), reviews by a second AI, records
of what was done. The bet is that the agents' work costs less than the
owner's attention, and that the writing saves it. Part one of this study
(26 October) could not say whether the bet pays. This chapter asks again
with the agents' session logs, timed to the second, and a count of the
hours in which the owner sent a message, and scores part one. Dates and
times are the owner's local time, US Central.

The answer is that it cannot be settled yet, because nobody measured
what the writing is meant to buy: the owner's time saved, and faults
kept from reaching a user. One count of output held steady while the
writing fell, but it was chosen after the data was seen, and a second
count fell. The steady count fits writing that bought nothing visible,
and equally writing whose value lies in faults that never happened,
which nobody counted.

1. **After 9 November the project wrote about a third less per line of
   code changed, and the cut fell on papers for one piece of work, not
   on the standing rules.** Plans and reviews for single pieces of work
   went from about one in eight characters a building agent read to
   about one in eleven. The instructions file every agent session loads
   grew by half, to 23 kilobytes. The standing rules an agent read per
   session rose in each of three samples.
2. **The written rules cost the agents little time but a large part of
   what they read.** In 15 timed pieces of work, reading rules and plans
   took 1 to 4 of every 100 minutes; waiting for builds and tests took
   the most, 33 to 39. Rules and plans were 15 to 18 of every 100
   characters the agents' tools returned. The owner also maintains an
   older app, the original version of this tool, which has few written
   rules. There the figure was under 2 of every 100.
3. **Output per owner clock hour depends on what is counted, and two
   counts disagree.** An owner clock hour is an hour in which he sent an
   agent at least one message, not an hour of his attention. A commit is
   one saved change. Commits that alter something a user sees, most of
   them small, came at 0.7 to 1.2 for each such hour, in every week. New
   commands, options and tools came at up to 0.75 per hour in the two
   weeks after part one, then under 0.1, while the agents' work turned
   to web pages and a desktop window.
4. **Plans crowded up to a size line once one was written, and agents
   trimmed them to fit.** After a rule of 9 November questioned any plan
   over 8,000 bytes (about 1,300 words), 42 of the 82 plans written
   later were within a thousand bytes under that size. Seven went over
   it. Session logs record agents cutting plans to get under it. No
   check enforces the size.
5. **The facts of part one that were re-checked hold; it was kind in
   what it chose to count.** It said the tool's core held, citing among
   other things that no run had broken the game company's request
   limits. In the largest run since, the company's server refused 90 of
   the tool's requests in a row over 12 minutes. The tool kept to the
   limits but did not stop sending, though the company says too many
   refused requests can cut off access. Access was not cut off, and the
   project added a pause after such a run the same evening. The run
   ended with those 90 items unfetched.
6. **Part one changed little that can be traced.** Most of its 47 pieces
   of advice described what the project already did, in full or in part.
   The owner says its effect was indirect: it changed how and when he
   steps in to check that rules and clutter are not piling up.

**Why it matters.** The project writes a great deal down to guide its
agents, and every agent pays for it in what it must read. Until the
owner's time and the faults that get through are recorded, nobody can
tell by results whether the project should write more or less.

**How sure.** The counts of writing and plan sizes cover every change
since part one, re-derived by a second reader. The fall of a third
leaves out code that was only moved between files; counted in, the fall
is a sixth. The time split, on 15 pieces of work, is rough. Every
before-and-after crosses the week of 9 November, when four things
changed at once: the rules were rebuilt, the AI model that planned the
work changed version, a new way of marking finished work began, and the
owner began sending messages to agents on his older app in 34 to 46
clock hours a week. No difference can be given to one of the four.

**What nobody could find out.** Whether the writing prevents faults; how
long the owner spends reading; the money. The last section suggests
records of his time and of faults that get through.

## What we expected

Written before any table was opened. Reading rules would take 10 to 20%
of agent time: wrong, 1 to 4%; the share of what was read, another unit,
fell in that range. An owner clock hour would buy 0.1 to 0.5 things a
user would meet: wrong against small visible changes, a count chosen
afterwards, about right against new commands and tools. Part one would
show near-zero use: right for traces. Model and method could not be told
apart: wrong for plan sizes. Part one's advice would be contradicted in
three places: none survives as a contradiction.

## The evidence

### 1. The writing fell; the reading did not lighten

The unit is bytes of prose per line of product and test code changed,
pooled over the two weeks from 26 October and the four from 9 November.
Prose is plans (the project calls them briefs), reviews, rulings
(numbered rules in the project's rule book), the entry file every
session loads, ledgers, commit messages, and GitHub issues. The case's
headline, that the writing "moved, it was not cut", does not stand.
Three commits of 30 October (`d9f33157`, `55d15697`, `e9b8c40e`) moved
test code between files unchanged: about 49,000 of the first week's
129,000 lines of change. The breaker, the agent set to knock the case
down, used a rule, with renames not detected, that drops a code line
from both sides when the same text, trimmed and over three characters,
is added and removed in one commit: 55,000 lines that week. It can pair
unrelated lines. Then:

| bytes per line of code changed | before | after | change |
| --- | --- | --- | --- |
| all channels, file bytes gross | 51.2 | 34.3 | -33% |
| all channels, file bytes net | 45.6 | 29.1 | -36% |
| prose kept in files, gross | 34.1 | 14.7 | -57% |
| prose kept in files, net | 28.5 | 9.5 | -67% |
| commit messages | 15.4 | 15.3 | flat |
| issues and comments | 1.7 | 4.3 | +147% |

On the uncorrected base, prose in files fell 44 to 57% and all channels
17%. Issues took up an eighth of what left the files. Single weeks
scatter (all channels 55 and 45, then 50, 21, 37 and 37). In amount, the
project wrote about 3.2 MB of prose a week before and 1.2 MB after; code
changed per week, moves left out, fell from 62,000 lines to 36,000.

The breaker counted what building sessions read: 12 sessions a side
(seed 2026) and two draws of 20 (seeds 7 and 99), in characters,
including the entry file loaded before any tool call.

| share of everything read | before | after |
| --- | --- | --- |
| standing rules (entry file, skills, rulings) | 8.6 to 11.1% | 12.2 to 15.1% |
| papers for one piece of work | 11.3 to 14.7% | 7.6 to 10.0% |
| the two together | 19.9 to 24.7% | 19.8 to 25.1% |

In amount, the median session read 48 to 78 KB of standing rules before
and 71 to 98 KB after, up in all three draws. From part one's commit to
the freeze, the entry file grew from 15,231 to 22,691 bytes and the rule
book from 91,643 to 146,599. Every session loads the entry file; the
rule book is read in parts, by area.

The owner leaves the rules to the agents because they "are often too
complex or technical for me to understand", and he "usually ask[s] in
chat about what was done" (his answers of 7 December; the second came
after he had seen the study's hypotheses). The record does not
split the rule book's growth between his requests, new parts of the
product and the agents' own additions.

### 2. The rules in clock time and in reading

The investigator drew 15 closed pieces of work (6 before 9 November, 9
after; seed 20261207) and 6 merged pull requests on the owner's older
C++ app (a yardstick, not a matched sample; its windows start at the
branch, so miss reading before it). A script gave each gap between
logged events to what came next, so it cannot tell reading a rule from
thinking about it later; no error bound exists.

| share of agent minutes | before (319) | after (457) | C++ (233) |
| --- | --- | --- | --- |
| reading rules, plan, issue | 0.9% | 4.1% | 0.1% |
| reading and editing code | 20.1% | 18.3% | 22.7% |
| waiting on builds and tests | 38.6% | 32.6% | 40.5% |
| waiting on, then answering, review | 15.8% | 22.7% | 13.1% |
| writing plan and records | 4.1% | 8.3% | 12.1% |
| the model's own text | 20.2% | 12.2% | 9.1% |
| handing work to other sessions | 0.2% | 1.7% | 2.4% |

By characters of tool output in the same windows, rules and plans were
14.8% before, 18.2% after, 1.5% on the C++ side. The breaker reproduced
the direction, but "rules" mixes standing rules and one-off papers,
which moved in opposite directions, and the clock misses the entry file.

### 3. What an owner clock hour buys

Here an owner clock hour is one in which he sent a message in this
repository, an hour with messages in both counting in each: 360 in the
six weeks below, 26 October to 6 December. Reading makes no hour.

| week from | owner h | small visible / h | new capability / h | closed / h |
| --- | --- | --- | --- | --- |
| 26 Oct | 92 | 0.85 | 0.25 | not marked |
| 2 Nov | 65 | 1.17 | 0.75 | not marked |
| 9 Nov | 37 | 0.86 | 0.03 | 1.08 |
| 16 Nov | 41 | 0.85 | 0.02 | 0.56 |
| 23 Nov | 74 | 0.73 | 0.07 | 0.64 |
| 30 Nov | 51 | 0.84 | 0.06 | 0.63 |

A small visible change is a commit touching the generated help, the
README, a file of expected output, or a page asset; one change in three
commits counts three times. A hand-read of 36 (seed 6) found almost all
real and small. New capability is commands, options, agent tools and
their parameters added to the generated references: 23 and 49 in the
first two weeks, then 1, 1, 5 and 3, while web routes grew from 12 to 20
and a desktop window of 8,199 lines appeared. The first count says
output per hour held; the second, that new capability per hour fell
about tenfold. Neither ranks the other.

### 4. The plan-size line

The rule of 9 November: "A brief over 8,000 bytes is carrying the tree
or is two steps", that is, it copies output the builder could get from
the repository, or it is two pieces of work. Of 92 plans added before
that day, 68 were over the line; median 13.2 KB. Of 82 added after, 7
were over, 65 were between 6,000 and 8,000 bytes and 42 between 7,000
and 8,000; median 7.2 KB. The building model, unchanged that week, went
from 29 of 50 plans over to 0 of 18, so the cut follows the rules of 9
November, not the model. The same commit rewrote the plan template,
which carries the line, and the review prompt; the line cannot be split
from them. On 11 November an agent took a plan from 8,044 to 7,946 bytes
before its first commit: "I shortened the Goal and two 'Find first'
lines, dropped decision 6's 'other answer' note, and removed the
shared-tree line from Rules". Two more sessions record trimming to the
line. Whether the dropped text would have helped the builder is not
known; review rounds per plan went from 1.75 to 1.81, but the review
rules changed that week.

### 5. Scoring part one

**The advice.** Of 47 items, about 30 were already practice or partly
so, 4 were adopted on 26 October while part one was being written, 1 was
already contradicted, 4 were neither practised nor adopted, and 6 do not
apply to one person. No later rule, plan or commit cites part one;
influence that leaves no citation cannot be graded. The owner, 7
December, before he saw any hypothesis: "i read session one, so it's
informed my thinking, but the impact is indirect--e.g. it's changed how
and when i intervene to check the governance and cruft accumulation."
His messages asking to step back on clutter rose from 21 of 1,153 to 27
of 937 (leaving out "governance", by then the name of a layer). Treating
each message as independent, which messages in one conversation are not,
chance would give that rise about one time in nine. It fits his account
without proving it.

The case called three items contradicted; the breaker re-cut each. *A
byte budget as a printed note*, because "a hard budget produces
byte-shaving at the margin": the warnings ran two weeks and the review
they were to feed never ran; the plan line bore out the reason. *Measure
the prose and retire something*: a retirement wave took the rule book
from 146 KB to 126 KB in two days, 147 KB by the freeze; prose per line
fell by reshaping the work instead. *Each parallel worker its own
working copy*: the owner ran workers in series and objected to copies of
23 to 30 GB, a cost left out, not a contradiction.

**"The agent is the user."** Part one said the tool's chief customer is
an AI agent, tested by seats (a fresh agent using the tool blind). No
seat since 4 November has been aimed at the command line or the agent
interface; later ones were aimed at the pages, the window and the
project's instructions, though one on 8 November also ran 14 commands.
From 5 November, pages and window took 27.6% of production code change,
the agent interface 6.2% (up from 2.1%).

**"The pace."** Part one counted 71 days to a release and up to 190
commits a week. Commits went on at 222 to 749 a week; releases stopped
after 21 October.

**"The core held."** Part one cited one gate on every traced path, a
server error that halted the background program, and no violation in the
run ledger, and wrote that "the project's most valuable asset was never
put at risk by an agent". The ledger holds 8 runs from 3 November, 0
violations; 2 sent nothing and 1 sent one request. The largest, on 18
November, was the owner's own refresh of his stash, which by the
project's rule takes none of a test run's extra guards: 3,058 requests
over about ten hours. From 16:05:54 to 16:18:13, 90 fetches in a row
were answered 400 with the server's error code 2, each counted against
the limit, none asking the tool to wait. All were sub-tabs of one tab
whose other 111 were answered before and after, so the refusals belonged
to that stretch of time, not to the tab; nothing on the wire names a
cause, and the owner places a game patch at that hour. The tool sent all
90 as separate jobs, retried none, and stayed inside the limits: no 429,
no block. Nothing counted errors across jobs, though the game company
documents that too many invalid requests restrict access, at an
unpublished threshold. Nothing was restricted; the 475 fetches after
were answered. The refresh ended failed, its 90 fetches left for a later
run. About four hours after the refusals, the project finished a rule: a
run of invalid answers closes the route for a cooldown. So the
request-limit guard held, and the guard of the tool's standing had a gap
for this pattern, closed that evening. It was the owner's run, of code
agents built; he reports no word from the company since. Part one's
sentence went beyond its ledger, which counts breaches, not risk.

## Dissent

The breaker holds that the numbers, counted right, lean against the
marginal writing: prose per line of code fell by a third and the flat
count did not move. This chapter prints the lean but does not adopt it:
faults avoided were not counted, the flat count was chosen afterwards,
and the changes of 9 November confound it either way.

The breaker rejects the case's lesson that a limit which fails a check
is obeyed and a warning is not: writers crowded up to the plan line,
which no check reads. Of two limits that fail a check, the count of
cross-cutting rulings in the entry file was raised to 18 on 29 October
and then held while the file grew from 16.3 to 22.7 KB; the cap of 6,000
bytes on the list of next work (the road) was overrun at the owner's
word on 5 December and removed the next day. What separates obeyed from
ignored "looks like where the number sits when the writer writes".
Nobody counted the chances to obey each limit, so none ranks first.

## What this means

**An engineer new to building this way.** Measure prose per change with
moved lines removed, publish the matching rule, and give totals beside
rates; one refactor week made a cut look like a move. Count what agents
read, keeping auto-loaded text, tool output and clock time apart. Watch
for a number in a rule becoming a target.

**A builder without an engineering background.** Written rules cost you
in what your agent must read, and the clock does not show it. Before
cutting text, see what your sessions read: here the one-off plans were
cut while the standing rules grew. To know whether your process pays,
count what it should buy, such as bugs in finished work.

**An agent working here.** When a plan is over its size line, find which
of the rule's two cases it is: cut output copied from the repository, or
split the work. Do not trim decisions to fit: text cut before a plan's
first commit is in no record. Before adding to the entry file, ask
whether the text belongs to one piece of work, since every session loads
it. Name the count and its denominator when you report output per hour.

**The owner.** (1) Note, for each piece of work you look at, the minutes
you spent including reading: perhaps 30 seconds a piece; undo by
stopping. (2) Label every issue that reports a fault in closed work;
undo by dropping the label. These two would measure your time and the
faults that get through, not what the writing prevented. (3) Ask for one
retirement pass aimed at the entry file and rule book, not at plans:
about one session, untried; a revert restores the text. (4) As a rough
pilot, alternate for four weeks between the full form and a light one
(an issue, one review, a short close), keeping (1) and (2); a fault let
through in a light week stays let through. What you may not be seeing:
the reading you delegated grew while the writing you see shrank.

## Evidence note

`evidence/trade/`: `case.md` (withheld: a working paper that quotes
private sessions), `predictions.md`; under `scripts/`,
`sample_steps.py`, `timeline.py`, `split_summary2.txt` (15 units, seed
20261207; C++ `sample_qt.py`, 6 PRs), `read_volume.py`,
`surface_weekly.py`, `all_prose.py`, `brief_sizes.py`, `intervene.py`;
`crate_churn.txt`; `playbook_sheet.tsv`. The attack, under `attack/`:
`prose_rederive.py`, `prose_pooled.txt`; `reading_path.py` and its
summaries (seeds 2026, 7, 99); `surface_count.tsv`;
`surface_commit_sample.txt` (seed 6); `brief_sizes_check.txt`;
`brief_vs_build.txt`; `intervene_check.txt`; `playbook_breaker.tsv` (24
of 47, seed 61207; status agreed on 19 exactly, 22 in substance, an
upper bound: the breaker had read the case); the revision's
`revision/totals.py`, `revision/moved_by_commit.py`. Shared, under
`evidence/shared/github/`: `runs.tsv`, `seats.tsv`; `weekly.tsv`
(withheld: built from the private session records; owner hours from the
corrected corpus). Plan line C174 (`8bd924bb`); owner's use C189;
cooldown C190 (#288, `39947ef2`; see chapter 3); facts N27, N60 and the
run ledger's row of 18 November; road cap `3c1e8018`, `c38e66e2`; the
seat of 8 November, `audits/web-2026-11/seat/calls-blind.csv`.
Investigator, breaker, writer and reviser are AI agents of the family
that built the project, as are both classings.
