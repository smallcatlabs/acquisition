# Can this project forget?

## In plain words

This project is built by one owner working with AI agents, and it
keeps adding rules, tests, automated checks and records. On 6 December
its own review of how it governs its rules and records said the owner
had been the only force that removed anything. This chapter checks
that on the code, tests and checks too: what gets removed, who starts
it, whether a retired rule's reason survives, what keeping costs.
Dates and times are the owner's local time, US Central.

**The short answer.** Yes, mostly when the owner asks. Agents named
nearly every item that went. More often than not, they looked because
the owner had asked. What the project gives up, it mostly gives up in
the open. Each change that cut a count of tests or checks named a
replacement, was put back, or went with a removed feature. A retired
rule keeps its reason, though not always the facts behind it. What it
keeps has a cost that shows in machine time. Nobody has measured a
cost to a person.

1. **In the removals the study traced, agents found what could go,
   and the owner said yes.** The study picked 24 deliberate removals.
   For each, it searched the owner's conversations with his agents,
   and the issue tracker, for the first message that named the thing
   to remove.
   An agent named it in 23. In 14, a question from the owner had
   started the search.
   Counting, for each change, the lines it removed beyond those it
   added, the project let go of 8,713 lines of code and tests in six
   weeks. About 62% went in removals the owner started or said yes to.
   About half the rest went in rewrites nobody decided on as removals.
2. **Agents that removed things without asking the owner removed only
   small things.** Five of the 24 were of this kind: unused code, tests
   replaced by others, and twice an agent taking back its own addition
   of that day after a review faulted it. Inside larger rewrites,
   agents also dropped a few things a user would meet, such as an old
   web address that now answers "not found". Nobody has counted those.
3. **The study found one guard given up without a replacement, and it
   was given up in the open.** Tests grew from 1,197 to 1,991. Every
   change that lowered a count of tests or checks named a replacement,
   was put back, or went with a removed feature. But six time limits
   were taken out of tests that stayed, so a slow machine could not
   fail them; a known slow-down would now show only as a printed time.
   The study read 12 of the 44 changes that cut checks out of tests.
4. **When a rule was retired, its reason was kept, but some of the
   facts behind it were not.** The rule's text moves to a comment
   beside the test or check that enforces it. In 20 of 20 retired rules
   drawn at random, the reason is there. In at least 3 of the 53, the
   facts behind it were left out on purpose. A retired rule is also
   harder to come across. Before changing a file, an agent is told to
   run a command that prints the rules that apply to it. Retired rules
   show up on that printed list a third to three quarters less often.
5. **The clearest cost of keeping is time on the project's servers.**
   A typical run of the server checks for a change went from about 6
   minutes to about 20. In the runs whose steps were timed, the rise
   came from one place. One of the project's checking scripts has
   tests of its own. Those grew from 71 to 197, and each one got
   slower. The product's own tests did not slow down. Nobody measured
   whether any person waits.
6. **Building agents rarely open the archive of old plans and
   reviews.** In 15 building sessions, 17 of 2,419 look-ups went to it.
   But a search for a rule's number now returns about one result in
   four from it.
7. **The rule book grew back to its old size, mostly with rules for
   new parts of the product.** It held 162 rules, against 200 before
   its largest cut. None of the 53 retired rules was put back.

**Why it matters.** This project adds rules, tests and checks fast,
and much of what it adds is read or run again and again. If removals
mostly wait for the owner's question, then how much the project
carries depends on how often he asks.

How sure: high on the counts, though an outside reader (an AI model
from another company, set to attack this chapter) found errors,
corrected here. Moderate on who named and approved each removal: one
reader traced the 24, and the second had seen the first one's answers.
Both are AI models of the family that built the project.

What nobody could find out: whether anything let go for good was
needed later; how much of the owner's time removals took; whether a
reason kept in a comment is read when it matters. On 6 December the
owner gave the agents charge of how the rules work, and they chose to
answer a fault by removing first; only one day of record follows.

## What we expected

The investigator guessed, before opening any table, that the owner
unprompted would start 30 to 45% of removals, sessions alone 20 to 35%
and self-studies (the project's reviews of itself) 5 to 15%. The owner
unprompted started 5 of 24; self-studies he ordered were the largest
class, 9 of 24; sessions alone were 5 of 24, but 8% of the events'
lines. The guess that 5 to 7 of ten retired rules keep their reason
was beaten: 10 of 10. Archive reads under 5% held (0.7%), as did flat
test churn. Nobody predicted the rise in server check time.

## The evidence

### 1. Sessions find; the owner says yes

A **ruling** is a numbered rule in the rule book; a **session** is
one working conversation with an AI agent.

The investigator chose 24 removal events (features, rulings, check
stages, the list of next work, which the project calls the road) and
traced each to the first message that named the item. The owner was
behind 91.6% of the events' 18,568 removed product and test lines, 17%
of the 109,315 removed in the range, most of which is code moved
whole. So the attack, by the breaker (an agent set to knock the
investigation down), re-counted with git following renames, taking per
commit the lines removed beyond those added, over source and test
files under the crates. That "net let go" is 8,713 lines. A deletion
and an unrelated addition in one commit cancel in it.

Self-studies the owner ordered hold 2,951 (34%), removals he raised
2,387 (27%), his approvals of a session's offer 59: 5,397, or 62%, in
five events, each with his recorded yes to the item or to a list or
plan that held it. Other events hold 649: sessions alone 521, a session
on an outside review's finding 120, a session's pick in a sweep he
ordered 8. Outside the events, 64 commits let go of 2,667. A
size-weighted sample of 16, holding 1,996 of those lines, found 68.5%
rewrites inside builds, 28.6% comment text cut in sweeps he ordered,
2.4% his choice between two options and 0.6% (11 lines) a session
alone. Carried over, the rewrites are about 1,830 lines, 55% of the
3,316 outside his events.

Who named the item is the sharper split. In 23 of 24 events a session,
a self-study or an outside review named it. The owner named it once,
on 11 November, about the implicit main account: "What if we make the
account a required parameter?" His usual act was to ask agents to
search: 14 of the 24 began with a question of his. Late on 26 November
he wrote: "are there any existing rulings we can retire, or does this
system only ever grow in one direction?" By the next afternoon 52
rulings had been retired; one more went later, 53 by the freeze.

The five removals sessions made without asking him are housekeeping:
a test helper replaced by a test clock, an empty lookup table, single
tests replaced inside five pieces of work, and twice a session taking
back its own same-day addition after a review faulted it. Sessions also
offered removals 12 times; he approved 5, put off 2 and declined 5: a
refusal and the `acq dash` command, which users meet, a rule's reason,
which he had reworded instead, an issue in a milestone and six stored
run records.

Removals inside redesigns are not among the 24. The attack's sample
found three in which a session building a redesign dropped something a
user meets: the web pages' `refresh` route now answers "not found", two
fields of a jobs page went, and the window's hand-written form shapes
went, each replaced by something new. The first commit records the
route change as "Agent-facing design ..., the session's", as the
project's rule on who decides allows. Nobody counted such drops.

On 6 December the owner wrote "we cannot keep everything forever",
and 48 minutes later gave the sessions "ownership of how this
governance works"; they left him the gate's stages and the count of
reviews, and chose to answer a fault by removal first.

The attack re-classed a seeded 12 events, not blind, having read the
case first: 9 of 12 agree, the rest split on whether the owner named
the item or asked a question. The case had read the five session-alone
removals as showing the owner is not the only force; the attack read
them as housekeeping: he triggers, sessions select, he decides.

### 2. Checks rose by count; one guard was given up

| at | tests | checks | gate stages | self-tests | rulings |
|---|---|---|---|---|---|
| part one, 26 Oct | 1,197 | 3 | 11 | 119 | 147 |
| freeze, 7 Dec | 1,991 | 12 | 14 | 336 | 162 |

**The gate** is the script of checks every change must pass before it
is pushed; **self-tests** stage a violation and expect a check to
refuse it. Except live rulings, which fell from 195 at one week's end
to 157 at the next as 52 were retired, no count here, nor of hooks,
workflows or skills, was lower at any week's end than the week before.
Thirty-five commits lowered a count; each named a replacement, was
reversed, or took tests out with a feature the owner removed. Two gate
stages came back, after 19 minutes and after 25 days. A check that
kept the HTTP library's name in one file of the background program
gave way to a structural one: the library moved into its own crate,
which a dependency rule guards.

A count of test functions cannot see a test weakened, so the attack
counted assertion lines: 10,029 added, 4,041 removed, 44 commits ending
with fewer. Of a weighted 12 of those, six folded tests into tables,
two went with a removed feature, one was a session's own addition taken
back, two were rewrites (one trading a tolerance for a looser one), and
one gave up a guard: six upper time bounds in six tests, removed on 29
October so a slow machine could not fail them. The commit said that
two had marked a known quadratic slow-down, whose return "now shows as
a printed time, not a red test". The other 32 were not read, and a
weakened assertion that keeps its line is invisible to this count.

The features taken out (an implicit main account, a terminal
dashboard, a demo command, a "closed for good" state, the search's own
default order) cost no one else anything: by the owner's account and
the issue tracker, nobody else has used the tool. He approved each.

### 3. Reasons kept at the code, harder to reach from a file

A **retired** ruling shrinks to one line in the rule book; its text
moves to a comment at the test, check, hook or workflow that enforces
it. Of ten drawn at random, all ten comments state the reason; of ten
more, none drawn twice, ten of ten. Over all 53, a word-overlap proxy
and a hand reading found the reason kept in 52. The 53rd kept a general
reason and lost its evidence, that the fault "turned up in five places
before the rule was stated once". The project's rule that comments
carry no history removes such evidence by design; the attack found it
gone from at least two more. Git keeps it.

Given a retired ruling's id, the lookup command lists the lines of its
holder file that name it; the first is the reason's comment in 36 of
53. Before changing a file, a session is told to print a pack of the
rulings that bear on the file and its tests. The attack ran the
freeze's version of that command on both trees over the 166 product
source files present in each, each named alone. For the 52 rulings
retired in late November, pairs of file and ruling where the ruling
appeared fell from 1,726 to 454 (74%), while the average pack shrank
6%. With every test file of the crate named too, an upper bound on what
the entry file asks, the pairs fell from 3,270 to 2,170 (34%). How many
tests sessions name, and whether they found a reason when it mattered,
were not measured.

In five reversals, each second decision argues from the first one's
reason. A ruling made as a trial of ten closes went 94 minutes later,
used once, when the list it governed was left nothing to prune.

### 4. The cost that shows: server check time

The median successful first-attempt Linux run on the main branch went
from 376 seconds (week of 26 October, 90 runs) to 1,180 (the freeze
day, 11 runs). The attack read step times from the job records of a
smaller sample, which includes runs on other branches:

| week of | runs | run (s) | check self-tests (s) | tests (s) |
|---|---|---|---|---|
| 19 Oct | 4 | 343 | 105 | 199 |
| 26 Oct | 5 | 520 | 139 | 210 |
| 30 Nov | 3 | 1,162 | 929 | 176 |
| 7 Dec | 2 | 1,163 | 950 | 173 |

The self-tests run in a parallel job and set the run's length. The
architecture check's cases grew from 71 to 197 as the checks they test
grew from 3 to 12, and each case runs the whole check, so each also got
slower: about 1.3 to 1.8 seconds in October, 4.7 to 5 in December. The
largest jump came between 26 November and 3 December, on GitHub's
machines and the project's own alike, with no runner change between.
Test lines changed per product line changed showed no trend, but that
measures how much test code a change touches, not time. Nobody has
shown who waits: pushes are gated on the local gate, which runs no
self-tests.

### 5. The archive is rarely opened, often found

In 15 of 112 building sessions drawn at random, 17 of 2,419 read calls
(0.7%) went to other work's plans (the project calls them briefs) and
reviews or the audit folder: a count of calls, not of bytes or time. Of
the lines at the freeze that name a ruling's id, 28% are in the archive,
against 4% at part one (by a rough pattern match). Separately, the
entry file every session loads grew from 15,231 bytes to 22,691.

### 6. "Grew back in nine days": same size, fewer rulings

The rule files held 146,356 bytes before the retirements of 26 and 27
November, 126,289 after and 146,599 at the freeze; live rulings stood
at 200, 148 and 162. Of the growth, 11,108 bytes are 14 new rulings,
13 for new parts of the product and one on how a decision is put to
the owner; 6,230 longer wording in 45 existing ones; 5,068 the list of
things declined; less 2,096 cut elsewhere. None of the 53 retired came
back as a ruling; whether one came back in other words was not checked.

## Dissent

The breaker held that the December diagnosis survives as "the owner is
the only force that lets standing things go". This chapter does not
adopt it: that review was about rules and records, and the redesign
drops are sessions letting go of standing things by their own recorded
decision. The record carries less: the owner started or approved 17 of
the 24 events, and sessions drop small pieces inside redesigns.

Two rivals stay live. The rule on who decides makes scope the owner's,
so a session offering him a removal may be following it, not showing
it would not remove alone. And decisions inside builds leave fainter
traces than asks and answers, so a study that starts from
conversations finds the owner more often. To separate them, sample
changes to existing behaviour from the diffs first, then record who
commissioned the work, proposed the loss, approved it and had the
authority. The pack's fall has a rival too: leaving out rulings a file
does not cite may help by cutting noise. The server timings rest on 2
to 5 runs a week.

## What this means

**For an engineer.** Read the assertions a change removes, not only
the count of tests. Time server runs by step before blaming the test
stock: here the product tests did not make the runs longer.

**For a builder learning as they go.** Asking a question worked here:
14 of the 24 removals began with the owner's question. Nobody counted
the questions that found nothing, so try it, at a session's cost.

**For an agent working here.**

- Before changing code a retired ruling governs, run `bothy.py show`
  with its id and find the comment that begins with the id in the
  holder file: the first line listed is that comment in only 36 of 53.
- Name the file's tests with it when you print the pack: a retired
  ruling appears only where a named file cites it.
- When you remove an assertion with no replacement, say in the commit
  what is given up, as the time-bounds commit did.
- Scope, the gate's stages and the count of reviews are the owner's; a
  verb, a flag or an answer's words are yours, recorded in the commit
  (the rule on who decides).

**For the owner.** In the removals traced, you started the search or
said yes, and sessions chose the items. You gave them charge of the
rules as "generally the producer and the consumer of this system" (the
public record); one day cannot show how that goes. Things to try:

- Run the architecture check's 197 self-tests on each change to it and
  once a day, not on every push. Cost: about a session, a guess; a
  check broken by the tree moving under it is found up to a day late.
  Undo: revert the workflow file.
- Or split them across runners (no gap, as much runner time), or make
  each case cheaper: each runs the whole check. Cost unknown.

In a month, count removals by sessions alone of anything older than a
day, net lines let go by who started them, live rulings and self-test
seconds, and read the removals too. Cost: one session. Undo: stop.

You told the study that part one "changed how and when i intervene to
check the governance and cruft accumulation". The record cannot show a
change in when: this whole period follows part one.

## Evidence note

Range `10c40dc2..2db7dc95`, 2,639 commits. The self-assessment is
`audits/governance-2026-12/README.md` at `fadc5ae1`; the stance is its
"The choice", item 2. Under `evidence/forgetting/`, each script beside
its table: `counts.py`; `removal_events.tsv`, `removal_sizes.py`,
`ask_removals_hand.tsv`, `attack/events_vs_frame.py`,
`attack/rename_aware.py`, `attack/removal_sample.py` (24, seed
20261207), `attack/outside_sample.py` (16, seed 4417),
`attack/blind_reclass.tsv` (12, seed 7071); `attack/asserts.py` and
`attack/asserts_sample.py` (12, seed 99); `retired_sample.py` (seed
46) and `attack/retired_sample2.py` (seed 5150),
`attack/why_overlap_all.py`; `attack/pack_reach.py` and
`revise/pack_with_tests.py` (166 files, 52 ids, old tree
`51f2e4f9b7^`); `attack/grep_noise.py`; `ci_success.py`,
`attack/ci_steps.py`, `attack/ci_weekly.py`, `revise/per_case.py`,
`tax.py`; `reads.py` (15 of 112 sessions, seed 1207; reads private
session records, not published); `regrowth.py`.

Commits: `fafa4969` (time bounds, C137), `6934d92c` (a tolerance
traded), `45cb2946`, `5bd19a85` (stages back; C196), `24052df0`
(check 13), `51f2e4f9` to `6e37a5e4` (retirements), `2d33d3b8`,
`464caa44`, `c38e66e2` (C214), `8e02bd58`, `55467c6e` (take-backs),
`1ee23513`, `86a63c9f`, `179b790f` (redesign drops), `61ae2496`,
`086cf3df`, `68dbe7ef` (runner changes). Rulings: C154, C170 (who
decides; the handover), C203 (putting a decision to the owner), C54,
C118, C200 (reasons whose evidence went). The investigator and the
breaker each classed alone, both of the model family that built the
project; a model of another family, given only this chapter and the
public repository, checked it afterwards.
