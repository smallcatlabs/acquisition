# What did six weeks deliver to a player?

## In plain words

This tool shows players of an online game what they own in it. From 26
October to 7 December 2026 the owner and his AI agents made 2,639
recorded changes to it. None of that work has reached a player as a
new download. The last version anyone can download is from
21 October. The owner had set himself a date in late November for the
next one, and it passed. This chapter asks what was built, for whom, and
what the records show about why none came out. Dates and times are the
owner's local time, US Central.

**The short answer.** A little over half of the work would change
something for a user, and none of it has reached one. No record shows
a technical fault holding the release back. The owner set his own
date aside. In the eight later cases the study traced, an agent
proposed the work put ahead of the release, and he agreed or said
nothing. Nobody outside the project is known to be waiting.

1. **No record shows a technical fault holding the release back.**
   The project has an automated job that builds a version and packages
   it for download. It was started by hand three times in the period,
   and it succeeded each time. Each of those runs skipped two steps a
   real release always takes: signing the Mac programs, which shows
   who made them, and drafting the release page.
2. **A little over half the work changes something a user would
   meet.** The six weeks hold 232 finished pieces of work, of very
   different sizes. 122 of them change what a person, or an AI
   assistant acting for a person, meets when using the tool: web
   pages, a desktop window, saved searches, backups, faster search,
   the item data for the game's new season.
3. **About four in ten pieces of work are for nobody outside.** One
   reader sorted all 232. Three others re-sorted samples of 20 to 40 and
   put this share between 40% and 44%. About half rearrange the tool's
   own code; the rest are the project's rules, tests and records.
   Asked another way, by what a piece of work changes and not whom it
   is for, 110 of the 232 (47%) change nothing anyone would meet.
4. **Nobody but the owner is known to use the tool.** He says nobody
   else has, and that he has made no attempt to publicise it. The
   October version was downloaded 24 times in 45 days. The count
   cannot say by whom.
5. **The owner set the date aside himself, nearly three weeks before
   it fell due. The work then placed in front of the release was
   mostly proposed by agents and approved by him.** On 6 November an
   agent warned that the date was 19 days off. He answered, unprompted,
   that he would rather do good work on the project's own timeline
   than cut corners to meet a deadline. A text search of the agents'
   messages found 39 places where some work is put ahead of the
   release. That overstates it: the search counts every repeat, and at
   least one match is false. The study traced eight later cases in
   full. In each, an agent proposed what should come first, and he
   agreed or said nothing. The largest later addition,
   the desktop window, he ruled in himself. His own account: the date
   "was self-imposed with no external users, and I got caught up in
   making progress honestly."
6. **A fault that a new user would meet was found late, and fixed on
   the last day.** After a login and nothing else, the desktop window
   refused to open. Two test runs by AI agents had missed it, because
   both were handed a window already running over a copy of the
   owner's full collection. The record shows the owner at the window
   for about a minute, on 29 November.
7. **His older app shipped in the same weeks.** The owner maintains
   the original C++ version of this tool with the same AI models.
   From 9 November it published five versions. Their notes list 36
   changes a player would see. At least two of the five answered
   events outside his plans: a change in the game's own interface,
   and a fault a user reported.

**Why it matters.** No user is known to be waiting, and the order of
work was set inside the project. A fault a newcomer would meet on
first use was found on the last day, by an agent working on a related
fault, and not by anyone trying the tool as a newcomer would.

How sure: the releases, downloads and dates are records. The shares
in findings 2 and 3 rest on readers sorting each piece of work from
its summary; three of the four are of the family of models that did
the work. What nobody could find out: whether anyone outside has
tried the tool; how much each of several reasons kept the release
back; and whether not releasing cost anyone anything.

## What we expected

Written before any table was opened. Right: 40% to 55% of the work
serves nobody outside (found 40% to 44%); no outside use; safety work
a minority (21 of 232). Partly wrong: no explicit decision to hold
the release (he set the date aside on 6 November). Wrong: a third to
a half of his requests answered with an explanation (1 of 20). Not
borne out in 6 of 18 sampled: one in four player paragraphs
overstates. Not checkable: a 3 to 10 times gap in output per hour.

## The evidence

### 1. Nothing was published, and no technical fault stopped it

The one release, `v1.0.0-alpha.1`, was published on 21 October; the
milestone for the next, due 25 November on GitHub (26 in the plan's
text), is open. The release workflow ran by hand on 23 November and
twice on 7 December, green, its signing and draft jobs skipped. On 19
November an agent told the owner the release "waits on the 3.30 tables";
the list of next work that hour said the tables stood at 3.30.

On that list (the project calls it the road) the release was sixth of
seven from 9 November, then fifth of six: on 19 November behind the
search form, two further interface parts, a test-world item and queued
search issues, while the list inside its own entry grew. On 6 December
an agent turned the road into a bare list of issue numbers; the
release's 19th of 21 at the freeze is a change of format, not a fall.
Its issue names four open prerequisites, one the tool's background
program holding about 340 MB through a first large refresh. *Before the
attack:* the case read the 19th place as the release sinking, and said
nothing stood before it on 19 November.

### 2. What was built, and for whom

A unit is a finished piece of work: from 9 November a "step", usually a
written plan (the project calls it a brief), a build, an outside review
and a closing commit: 150; before that, 82 larger rows of an older
ledger. These are counts, not measures of effort or benefit. The
investigator classed all 232 by who meets the change, and by whether it
changes what someone meets:

| Who meets it | Units | Change what someone meets | Commits |
| --- | --- | --- | --- |
| a person at the web pages or window | 51 | 48 | 482 |
| a person at the command line | 16 | 16 | 106 |
| an AI agent using the tool | 6 | 6 | 49 |
| every interface (search, data) | 36 | 36 | 424 |
| account and data safety | 21 | 14 | 189 |
| nobody outside the project | 102 | 2 | 812 |

577 commits tie to no unit. The columns cross (window prototypes; safety
work a user meets, such as backup), so 122 units change what someone
meets and 110 (47%) change nothing, while the four outward rows hold 109
(47%). Among the 122: most of a local web interface (`acq web`, first
built two days before the period), a desktop window (`acq-desktop`),
saved-search commands, the item shapes of the season (the game calls it
a league) launched 17 November, and faster search: over 44,000 items a
repeated search timed at 50.5 to 66.6 ms against 1,001 to 1,059 before,
the first after a start 613 ms against 1,020, while storing them rose
from 1.9 to 2.9 s. Nobody here ran the tool; "works" rests on its tests.

On the line between "nobody outside" and the rest, a blind reader of the
same family agreed on 40 of 40 sampled units, the breaker (the agent set
to knock the investigation down) on 20 of 20, a reader from another
family on 36 of 40; scaled, that reader gives about 92 of 232 (40%)
against 102 (44%). All read summaries the building agents wrote: a
spread of estimates, not a bound. *Before the attack:* the case said the
102 change only rules, tests and records; 49 touch product code, the
largest by moving and splitting.

### 3. The owner's hours

An owner clock hour is one in which he messaged a working session (one
conversation with an AI agent) here; it is not an hour of his attention.
There were about 357 from part one's end, on 26 October, to 7 December.
The breaker accepted two figures, as the sessions that built them carry
their hours: the desktop window about 28 (8%); the agent interface, the
road's stated goal ("agent-friendly and agent-forward"), 2.4 (0.7%).

The split between machinery and outward work is not settled. The
case gave machinery 45% of all hours (21 points of it tied only to
records of plans and reviews) and pages and window 21%. Another 22%
tie to no unit; put all of it one way or the other, and the bounds
are 45% to 67% against 21% to 43%. The error runs one way: a session
that directs other agents commits only records, so its hours land on
machinery. Tying each plan's or review's commit to the step its file
names gives 38% machinery, 40% outward, 24% pages and window.
*Before the attack:* the case printed "45% against 21%" as a finding.

### 4. Nobody outside used it

Of 467 issues and pull requests, all but 20 automated ones are the
owner's; every comment but 8 automated ones and a vendor's sales
pitch is his. The October archives drew 3, 1, 1, 10 and 9 downloads;
the C++ app's 17 pre-releases of 2026 drew 5 to 74 (median 18) from
an audience that exists, so 24 proves no absence. There is no
telemetry. A review by agents in late November read GitHub's traffic
count once (125 views, 18 visitors, 14 days) and records a link he
posted on the older app's issue that asked for such a tool. The
owner, 7 December: "nobody else has used this yet. i have made no
attempt to publicize it, e.g. on reddit." He used it for his own
stash on 17 and 18 November, and later says he has "opened both
apps".

### 5. Why there was no release

On 22 October, the day after the release and just before the period, an
agent asked whether more hardening should come before putting the alpha
in real users' hands; the owner answered that few would come without a
first graphical interface, and held off until there was one. On the
evening of 5 November the first piece of that interface moved ahead of
the release, recorded as his decision in a session not in the logs. The
next evening an agent warned that the milestone was 19 days off. He
answered, unprompted, proposing to disregard the timeline, since the
older app would serve the league; the road records his words: "I'd
rather do good work on our own timeline than make compromises or
sacrifices in the engineering we are doing now to meet a deadline."
Three days later a rule made every milestone's date advisory, giving
that sentence as its reason (the case had found this reading weak).

On 18 November, the day after the league launched, the owner asked
whether to step back. The agent answered (at 06:35), the release
then fifth in the queue: "If alpha.1 has users this league, moving
the release ahead ... is worth more than anything a sitting would add
... I don't know how many people run alpha.1, and that is what
decides it." Three minutes later he typed: "there are currently no
users yet, so we are free to move forward how we like." *Before the
attack:* the case called this an explicit choice not to release; he
answered a test the agent had set.

A text search of agents' top-level messages finds 39 passages in 23
sessions that place something before the release: mentions, each
restatement counted, at least one match about a dependency's own
release; 8 say a change is cheap before anyone depends on it. By the
same search, 5 are dated on or before 17 November and 34 after his "no
users" message of 18 November; the release was due to follow the
season's launch, so later dates also mark it coming near. No passage
found cites the advisory-date rule, or the project's stated principle
that real use validates, for or against a release. The breaker traced
the eight placements it found, 20 November to 7 December, with no count
of all such decisions beside them. In each an agent proposed first; the
owner gave a ruling, a one-line yes, the word "ideally", or nothing. Two
scopes came from him: the order of 5 November, and on 29 November his
ruling that the window ships in the release, to which the agent added
his sitting at it as a precondition.

In the period no session passage offers a new release as a way to
find users or faults. A review by agents of 25 November, in the
repository, weighed a wide release and advised against it ("A broad
release now would cost more than it teaches"), proposing that one
interested player try the October version; the same evening the owner
answered that the player was busy and might be drawn back when the next
game launches. Two readings
fail: a technical block (none recorded); risk to the relationship
with the game company (no record raises it). Five remain:

- Dates advisory by his choice, work he chose put first: ask "without
  the window, would you have released in late November?"
- No audience, so nothing pulled: asking one player now shows whether
  anyone wants it, not which way it ran in November.
- The list in front grew: partly separated by the trace.
- (the attack's) "No users" licensed breaking changes: count the
  breaks after 18 November an October user would meet, and ask him.
- (the attack's) In the period agents offered a release only as a
  service to existing users: put it to him as a way to find users.

### 6. A person at the tool

At two sittings at the web pages (10 and 24 November) the owner made
20 requests; earlier blind AI tests had reported 3 plainly, 8 in
part, 9 not at all. Thirteen were answered with a change (one in
part), 4 deferred, 1 declined, 1 taken as direction, and 1 with words:
asked that every column sort, he got hover text on five column heads
saying why not, and an open issue for the rest.

On 29 November he ran the window over his own store for about a
minute ("For my first seat at acq-desktop I'm impressed", in the road;
a seat is a test at the tool); on 2 December, a launch check of a later
build on Windows. No record shows him at the window as it stands, three
build stages on. *Before the attack:* the case said he never sat at it.
Two blind AI test runs on 1 December reported 18 faults each, by the
runners' count. Both were handed a window already started over a copy
of his full collection, so neither logged in or started it. On 29
November a builder found that the window refuses an account missing one
of its files; on 7 December the agent fixing that found that a login
alone leaves an account so, fixed that morning.

### 7. The yardstick: the C++ app

The owner's older app is a yardstick, not a subject. 9 Nov to 7 Dec:

| | C++ app | Rust tool |
| --- | --- | --- |
| owner clock hours, by session's repository | 170 | 214 |
| releases published | 5 | 0 |
| player-visible items reaching a download | 36 | 0 |
| merged fixes and features; steps a user meets | 102 | 83 |

The 36 are release-note bullets under user-facing headings; two of
the five releases are test versions, one carrying 22 of the 36 and
drawing 26 downloads. Both projects ran on the same models; in 91
clock hours he messaged both. Two releases answered outside events:
v0.18.10 the league's API changes, v0.18.11 an outside user's fault
report. Per hour in code (0.60 against 0.39) sets a pull request
against a step of unknown size; the case had read it as "of the same
order".

## Dissent

The breaker accepts the facts and rejects three things: the agreement
is weak (readers saw the agents' summaries, three of four share their
family); the window's being quick "because the engine was there" has
an equal rival, its rules being the pages' moved into shared code;
and no hour verdict should stand that the bounds do not settle.

The breaker's rival: nothing was lost. No record shows anyone outside
ran the October build; long-time players got the league's API change
from the C++ app; the owner says he runs both projects to learn. A
release might have cost migration code, support, and more clients
under the one registration. These are hypotheses, as is the case's
opposite ("no users" fulfils itself). A cost would show as a
stranger's download after 17 November; faults in the next release's
first month that predate 18 November; new players at the next game's
launch with only the October build to download.

A reader from another model family offers a rival to the trace: the
owner set the order on 5 November and left its details to agents, as
he says he does with rules too technical for him. Whether each item
was a must or a wish, and ever held back a ready build, would tell
it from agents turning wishes into gates.

## What this means

**An engineer.** The date was set aside early; the release then stayed
fifth while the work inside its entry grew. Count what goes in front
of a release, and mark each item a must or a wish.

**A builder learning as you go.** A date you set yourself, with nobody
known to be waiting, did not hold, and the owner chose that. AI
testers handed a running window over full data missed what a newcomer
meets.

**An agent on this project.** When you place work before a release,
say whether it is a must or a wish, and how many days the tree is
ahead of the published build: in the logs the cost of waiting was put
plainly once, on 18 November. Before calling a release blocked, name
the blocking issue: on 19 November it was not blocked as stated. Have
a blind test log in and start the tool on an empty store: two tests
handed a running window over a full copy missed the first-run fault.

**The owner.** Whether these weeks paid under your aim of learning is
yours to judge; this chapter did not measure it. To try: (1) Mark
which of the release's four open prerequisites are musts, and cut it
when those close: a day; a stranger may meet a fault, and withdrawing
a release does not recall installed copies, so a later change of
stored format, such as #447's, needs a migration. (2) Ask the player
the November review named to try it: an hour. (3) Read GitHub's
traffic page again before the next "no users": five minutes; it
shows visits, not use. (4) Make the clean-machine first run you
agreed to: an hour.

## Evidence note

`evidence/delivery/`: `class-sheet.tsv` (232 units, one reader),
`weigh.py` (122 by its "meets Y or D" rule), `player-sample.txt` (6 of
18, seed 20261207), `sittings-vs-seats.tsv`, `blind-sample.tsv` (40,
seed 5), `classers/agreement.txt` (same-family reader kappa 0.96,
other-family 0.81); the attack's `attack/hours_bounds.py`,
`attack/before_release.py` (a text-search lead) and
`attack/timeline.tsv`; shared
`evidence/shared/github/ci-jobs-sample.tsv`; `weekly-models.tsv`
(withheld: built from the private session records). Range
`10c40dc2..2db7dc95`. The order of 5 November `f74ed339` and 6
November `5c6a8522`; advisory dates C181 (`8bd924bb`); real use
validates, `AGENTS.md`; the road of 19 November `9e367764`; the bare
list `2f47d37d`; the November review
`audits/meta-2026-11/reports/product-frame.md`. Window: sitting
`5e3e5895`, Windows launch `8ba57fb7`, refusal known `c86a3ead`, fixed
`14fd3239`. Issues: the release #477 (open blockers #256, #222, #447,
#461); the first-run fault #480. All readers and writers are AI agents,
all but one reader of the builders' family.
