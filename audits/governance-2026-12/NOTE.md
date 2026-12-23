# The governance, read with hindsight

For the owner. 2026-12-23, on the branch `study/governance`. Nothing
here is built from until you have read it. This is the long text; the
one cut to 14,000 bytes replaces it in the next commit.

## The short of it

1. **The rules are not running away.** Since late October the rules'
   text has grown in step with the product, about 1.4 bytes for each
   product line, and rulings for each thousand lines have fallen from
   3.4 to 1.3. Most of the registry stands on something real: 87% of
   its bytes are about a hazard or the product's correctness.
2. **What did outgrow the product is the machinery.** Checks and the
   scripts that test the checks went from 1.7 to 3.1 bytes a product
   line between mid-October and mid-November and have stayed there.
   About half of them guard text about the work. Tests doubled against
   the product. Nobody priced either.
3. **The ratchet you suspect is real in form.** 237 rulings have been
   entered and none has ever been withdrawn. All 56 that "retired"
   named something that holds them now, and 52 of the 56 went on two
   days, at your word.
4. **The framing I offer: this project decides once.** It finds its
   faults and writes them down truthfully. It has no moment at which
   something already decided is weighed again: a rule, a gap it
   accepted, a trial's condition, a promise to count later. You are
   that moment, when you sit down or ask a wide question. A rule that
   never leaves is one case of it. The window's first day is another.
5. **So I would not order a fourth clean-up of the rules.** I would
   give the second look three moments that already exist, make the
   exit honest, cut the entry file as you chose, and bring you eight
   decisions.

How this was done: eleven Opus readers, each with one lens and none
seeing another's work; my synthesis; then two challengers told to
break it. They broke its framing and half its proposals. What is here
is what stood, and section 7 says what fell. Every number stands in a
reader's report under `readers/` or `challengers/`, beside its script.

## 1. The trajectory

| | 09-06 | 10-25 | 11-22 | 12-22 |
| --- | ---: | ---: | ---: | ---: |
| Product lines | 23,678 | 73,815 | 104,084 | 141,333 |
| Live rulings | 81 | 145 | 195 | 181 |
| Rulings for each 1,000 product lines | 3.4 | 2.0 | 1.9 | 1.3 |
| Entry file and rulings, bytes a product line | 2.2 | 1.4 | 1.6 | 1.4 |
| Checks and their breaker scripts, bytes a product line | 1.1 | 1.9 | 3.0 | 3.2 |
| Test lines for each product line | 0.76 | 1.28 | 1.47 | 1.53 |
| The entry file every session loads, KB | 5.2 | 15.2 | 20.8 | 24.4 |
| Releases | 0 | 1 | 1 | 1 |

(`challengers/framing/ratios.py`, over the readers' tables;
`readers/work/reading.txt` for the entry file.)

| What happened to the rules | Count |
| --- | --- |
| Rulings entered, 2026-09-02 to 12-22 | 237 |
| Live | 181 |
| Retired, each naming what holds it now | 56 |
| Withdrawn with no successor | 0 |
| Days on which rulings arrived, after the founding | 55 |
| Days on which rulings left | 5 (52 of the 56 on two) |
| Amendments that made an entry longer, of 525 since 10-21 | 406 |
| What bore them: design work, audits, live runs, reviews, build faults | 128, 45, 17, 11, 6 |

(`readers/rules`, `readers/institutions`.)

| Where the work went, since the pre-release of 2026-10-22 | |
| --- | --- |
| Commits since the tag | 4,039 |
| Of 242 closed steps, gave or fixed something a user or agent meets | 133 (55%) |
| Commits in a step that adds a capability | 12.9, of which 5.1 product, 1.9 briefs, 2.9 saved reviews |
| Verbs in the CLI on 2026-11-08, and now | 56, 57 |
| Steps spent on `acq web`, never released, now to be removed | 23 of the 133 |
| Issues opened by anyone but your account | 0 of 604 |
| Questions put to you; about how the work is run; needing what only you have | 91; 44; 28 |

(`readers/work`, `readers/outsider`, `readers/owner`.)

Two numbers you have seen before and should now discount. "Half of all
commits are governance" is steady at 40 to 55% in every week and moved
under no remedy, because one commit in five only saves a review; with
those set aside, the share of commits that change the product has
risen slightly since October. And reading the rules was priced at
about 6% of a session's bill when last measured, in November.

## 2. The patterns

**The exit asks for a successor.** A ruling may leave only by naming
the test, check or hook that holds it now. So a rule about how
sessions behave, which no machine can hold, cannot leave; 32 rulings
are held by nothing and one of those has ever gone. Two plain repeals
(the road's pruning rule, the probe job) are filed as "held by" files
that say the thing is gone. About seventeen tests were retired with
the words "held by nothing", against the rule. Practice has invented
repeal because the rule does not offer it.

**Rulings leave in campaigns.** 158 arrived over 55 days of ordinary
work. 56 left on five days. The one standing duty to look for what can
go, a sweep at each phase's close, left no trace. All twelve studies
and clean-ups on record began with you.

**Cuts of words come back; the product explains most of it.** The
rulings files were cut on 10-20 and 11-27 and passed their old size in
12 and 10 days. Against the product's size they have not come back:
the level before each cut has not been reached since. So a cut buys a
lower ratio that holds, and the bytes return because the product
grows. What has held in bytes is a change of form: the road as issue
numbers has been 624 bytes for sixteen days.

**The machinery jumped and stayed.** Checks, their breakers, the gate
and the registry tool were 107 KB on 10-19 and are 433 KB. Of the runs
that failed among CI's last 1,000, none failed at the document,
architecture, trade or registry check. The breaker scripts turned twelve commits red:
eleven were the breaker's own rot and one repeated a failure another
step had shown. No study has taken the machinery as its subject.

**A plain sentence works when it names an act at a moment a session is
already at.** One review for a brief: 2.6 fell to 1.0. A retirement
names its holder: 0 of 5 before, 23 of 27 after. A close says in plain
words what a player can now do: 3% of closes, then 55%. A sentence
with no moment did nothing: "retire what is proven" for 80 days, "when
next amended", the sweep at a phase close, every trial "to be counted
later". A refusal by a machine is surer than either.

**Review finds real faults and does not stop by itself.** 45% of
findings in a sample are about what a user, an agent or GGG would
meet, and thirteen of 39 of those would be met in ordinary use. 311 of
384 builds stopped at one or two reviews. But of those that reached a
third in the last seventeen days, 25 of 32 still had a serious finding
in it, and 72% of later rounds' serious findings sit on lines written
since the previous review. Three times a session answered a finding
with a rule wider than the finding and the next round faulted the
rule. A reader given the whole history, used five times and mostly at
your asking, reported that on three.

**Estimates of what can go run high.** Six were later measured. All
six were too high, five by two to nine times. A reader sees
redundancy; the attempt to remove it finds what it was holding. That
applies to this note's own count.

## 3. The blind spots

- **A second look.** Section 4.
- **What a new player meets.** No look had been made from an empty
  computer before yours on 2026-12-22. The seats at the window ran on
  a copy of your store and had no daemon. Seats are agents who know
  the command line; reviewers do not run the product; you know the
  whole design.
- **Cost.** The system hears "a fault got through". It has no ear for
  "we spent too much stopping faults". Nobody waits for a release, so
  a delay costs nothing anyone sees.
- **Whether a rule works.** All 237 rulings are cited somewhere, and
  71 are only named. Of 31 rulings nothing holds, 17 have turned work;
  of 44 that never turned anything, 36 name a holder. Silence, pins
  and citations all fail to tell a dead rule from one that works. And
  a holder that exists may hold less than the sentence: four of
  sixteen sampled did. Of seventeen breaches dated, the rule's own
  test found none; audits and reviews found them.
- **Hazards outside the ones already watched.** Three are in section
  8. And everything the daemon does after a 429 or a Cloudflare block
  has met only the mock: about 6,900 real sends, no 429, no block. The
  rules you fear most for are the least tested by the world.
- **Its own measures.** The one guard set in November to show a
  lighter process "did not cost quality" was read on 12-02 as holding.
  It then rose, from 0.98 serious findings for each step's first
  review to 2.05 from 12-07 (1.74 without the rate limiter's rewrite).
  The session kept the rule, with reasons. The issue that would settle
  it has been open since 12-02. I found no record that you were told.

## 4. The framing: decided once

**The project makes each decision once, well, and writes it down
truthfully. It has no moment at which a thing already decided is
weighed again against what is being built next. Only you supply that
moment.**

A session starts with no memory and must take the record as settled;
that is what lets it start at all, and it is what the rules were built
to give. The same property means nothing becomes unsettled. The review
prompt says a case the brief accepts "is no finding". The road holds
what is next and has no way back for what was set aside.

The cases, which I took for separate problems until a challenger put
them side by side:

| Decided once | What happened after |
| --- | --- |
| A new account needs a terminal before the window can fetch | On record six times from 11-08. Accepted 12-16. Four reviews of 12-22 listed it as accepted. You met it that evening |
| The quality guard "must not rise" | Rose from 12-07. Kept. Not put to you |
| A small test that the daemon can send only known methods and paths | Open since 11-11, waits on nothing, about 128 steps since, not on the road |
| The breaker scripts stay (your word, 10-30) | Since then twelve reds, eleven their own rot; rescheduled in December, not asked again |
| 146 parked items, each with a trigger | "Nothing scans for firing"; turned into issues |
| A "Not doing" line for a thing since built | Stood 41 days |
| "A seat after each window step" | Four steps closed without one |
| A count promised on the road's new form | "Was not made" |
| Each ruling | None weighed again outside a campaign |
| The weekly mutation run, red | Two weeks before anyone read it; it then found a real fault |

And every second look that did happen had a moment: your thirteen
sittings, your twelve studies, the five whole-history readings, one
sealed test opened at a series' end, one census. Once, a number put in
front of a session did it: the mutation run's misses made removal a
standing answer.

So the ratchet is one face of a wider thing, and the window's first
day is another face of the same thing. That makes the problem smaller.
It does not need a way to forget rules. It needs a few moments at
which what is known gets weighed again, and you need not be all of
them.

What it predicts, each of which can fail:

1. With nothing changed, entry file and rulings stay between 1.3 and
   1.6 bytes a product line to 2027-02-15. If they pass 1.6, the
   ratchet is the stronger reading and I am wrong.
2. A look from an empty computer at the next window step finds mostly
   what is already on file: over half its stops are in an open issue.
   It changes the product only if its first stop goes to the head of
   the road.
3. Of the later reads the record promises today (the guard's issue,
   the next sealed test, the lifetime of the audits, the two live-run
   rulings whose test nothing runs), fewer than a third are done by
   2027-02-15 unless each gets a place on the road or you ask.
4. A second exit opened as a permission yields fewer than three
   withdrawals in 60 days outside a step ordered to remove.
5. The thin entry file gains at least 4 KB in 60 days if sessions may
   amend it freely, and under 1 KB if a change needs your word.

## 5. Three ways to end the ratchet

Each was replayed against cases the readers and challengers named.
*Should have gone and did not:* the review checklist (27 KB, closed to
new rows on 11-26, named in 17 of 877 reviews, still on every
reviewer's path); the gate's stage list in the entry file with the
check that guards the copy; the legacy price import, an unbuilt ruling
that is also a "Not doing" line. *Left:* the road's prose and its
pruning rule; a brief's second review; the documentation stage of the
gate, which left and came back. *Look dead and carry weight:* never
posting and never touching the trade site, held by nothing and named
almost nowhere; the duties to order a review and to file a decision
taken for you; the `artifacts` stage, retired and restored in twenty
minutes.

### Way 1. Give the second look three moments

- **Yours, when a session asks you to approve the next series.** One
  page, written fresh each time and replacing the last: how far a new
  player gets from an empty computer; sends, 429s and blocks; days
  since a release; the gaps accepted that every new person meets,
  ranked; each guard and promised later read, with its reading or "not
  read"; rules, checks and tests for each product line; alarms nobody
  has read; what was decided for you that changed what a player meets;
  and what nothing holds and nothing has used, for you to strike.
- **The step's, at its close.** A step that changes what a person
  meets closes with one look from an empty world, in place of a second
  cold review of it. The seat skill has asked for this since 12-02 and
  nothing refuses a close without it.
- **The review's, at a third round.** One reading with the whole
  history, asked what to remove.

*Costs:* the page is written by the party it measures, so each number
is a command and its first line is a look no builder made. *Buys:* the
missing moment, and it removes whatever you strike. *Against the
cases:* the accepted wall and the crossed guard would have been in
front of you before the sitting. The checklist, the legacy import and
the red mutation run would have been lines on the page. Nothing that
carries weight is lost, because you keep hazards. *It fails to remove*
anything the page does not show, and it rests on you. And the
challenger's hardest cases stay as they were: three losses made by an
edit nobody knew was a withdrawal (20, 11 and 43 days unseen) were
found by a later look, which is the same lesson.

### Way 2. Make the exit honest

A ruling that stands on no hazard may be **withdrawn** by a session:
one line, the reason, and what would bring it back. Each withdrawal is
read cold by one reader asked only "what did this hold?". A ruling on
a hazard (GGG, what cannot be refetched, a token, your classes) leaves
as today.

*Costs:* a line of grammar in the registry tool and its check. Some
withdrawals will be wrong. *Buys:* plain repeals stop being filed as
fictions, and the few process rules nothing uses can go. *Against the
cases:* the road's pruning rule is filed truthfully; the checklist
goes, but for two rows only a reviewer holds, one of them about the
choke point, which move into the review prompt. The legacy import
cannot be withdrawn this way: it promises never to overwrite a
person's prices, so it is yours. The `artifacts` stage shows why the
cold read is needed: a review found in twenty minutes that its named
successor held less. *It will not remove much.* Naming in advance what
brings a rule back was tried as the parked items and nobody watched
them. It is honesty, and a small door.

What I proposed first and withdraw: cutting every held ruling to one
line with its reason at the code. It was tried on 11-27, moved 1.6 KB
of a forecast 9 to 11, and its own record says not to run another. In
a sample of ten rulings, three had a clause outside the headline that
changed work, and one was wider than its test and right: a real fault
was later fixed by arguing from the entry. The entry is what audits
read the code against. Also withdrawn: moving the process rulings into
the skills. The skills point at the rulings and do not restate them.

### Way 3. Dates

Every rule nothing holds carries a date, and the gate fails past it
until the rule is deleted or renewed with a case. *Buys:* removal by
default. *Costs:* a new check and renewal by rote. The record says
rote: trials here end in "keep", and the duty to order a review was
kept in 56 of 60 closes and left a trace in 2, so it would have lapsed
or bred ceremony. Both challengers agreed. I would not take it.

### And one step where the weight is

The machinery is the part that outgrew the product, and no way above
touches it. It wants what has worked before: a step whose work is
deletion, on the checks that guard text about the work and the scripts
that test them, and the sealed test on the next ritual. Both are in
your classes. By the record, halve what anyone says can go, and try a
tenth first.

## 6. The thin entry file

`AGENTS-thin.md`, beside this note: 9,477 bytes against 24,445. Every
sentence kept is the current file's own; nothing of yours is reworded.
`AGENTS-thin.MAP.md` says where each part went.

- The eighteen cross-cutting rulings move whole to one area file,
  `decisions/workspace.md`. A session meets their headlines when it
  runs the registry tool before changing a file.
- The lists of what holds each invariant move to
  `decisions/invariants.md`, with a line on when each was last met on
  the real service.
- The principles go. No reader found a decision settled by one.
- The table of crates, the gate's stage list, the command list and the
  list of skills go. The check that kept the stage list equal to the
  gate goes with the copy it guarded.
- The registry tool still reads the entry file as its root, for the
  invariants' words alone.
- One sentence is new: a session changes this file only on your word,
  and it takes no new section. That is prediction 5.

The bytes are the smaller reason to cut. The larger is that each copy
in that file has bred a guard: the stage list has a check, the check a
breaker case, the case a workflow.

## 7. What the challengers broke

- My first framing, that the project does what its events ask and its
  events come from inside. The work follows the road: 96 of 143 closes
  tied to an issue were planned next steps, and the week with no seat
  and no sitting had 71% of its closes user-facing.
- "Every remedy that failed was a sentence." Five sentences worked.
- "You are the only remover." Sessions removed things unasked when a
  number was in front of them, and proposed removals that you refused
  (the breaker scripts in October, a wording test with no holder last
  week).
- "The inside cannot see a player." A blind agent said "stuck on day
  one" on 11-08. The senses worked; the ranking did not.
- "No technical blocker to a release." Two steps are not started, and
  not having users yet is your stated choice.
- Two of my proposals, in section 5, and most of my count.

## 8. Your decisions, in the order I would ask

**1. The entry file.** Shall the file every session loads become the
9.5 KB draft, with the eighteen rulings moved whole to a file a
session meets before it edits? *A (recommended):* yes, and the file
changes only on your word from then. *B:* yes, and sessions keep
amending it as now. *C:* leave it. A costs you a yes for each later
change; B is the form that grew from 15 to 24 KB.

**2. What is put in front of you, and when.** When a session asks you
to approve the next run of work, do you want one page first: how far a
new player gets, how GGG stands, what was accepted and not revisited,
which measures were crossed? *A (recommended):* yes, replaced each
time, about ten lines, each beside its command; you say which numbers
you judge the sessions by. *B:* no page; you ask when you want to
know. B is what you have, and under it the terminal step and the
guard reached you by your own sitting and by this study.

**3. A new player's first ten minutes.** The window cannot take a new
account to its first items without a terminal. Should that be fixed
before `alpha.2`, or does `alpha.2` ship as the tool for terminals and
agents with the window as a preview? *A (recommended):* cut `alpha.2`
when its two remaining steps are done, say so in its notes, and put
the policy page at the head of the road. *B:* the policy page first,
then the cut. *C:* neither yet. A gets you the first people outside
soonest, and they are the second look nobody inside can give.

**4. Stops at a third review.** Of 21, about fourteen closed as the
session recommended; your answer changed the outcome in seven, and
ten were on the send path or live-run code. *A (recommended):* on
that code the stop stays yours. Elsewhere a session orders one
whole-history reading, then lands, parks or cuts, and tells you on the
page. *B:* all stops stay yours. *C:* all go to sessions.

**5. The gate's stages.** In four weeks of stage changes you never
departed from the recommendation, and the cost was the wait: twelve
days of red before the documentation stage came back. *A
(recommended):* a session moves or retires an existing stage and
reports it; a new cap, or ending a whole kind of check, is still
asked. *B:* as now.

**6. The scripts that test the checks.** You kept them on 2026-10-30
because a passing check cannot prove it would refuse. Since then they
turned twelve commits red, eleven by their own rot, and took 19 to 26
minutes of CI before they were rescheduled. *A (recommended):* keep
those for the choke point's checks and the live-run rails, and delete
the rest in one step, a tenth first. *B:* keep all.

**7. Withdrawing a rule.** You ruled on 2026-12-22 that a wording test
no golden holds may not be deleted without a holder. Does the same
hold for a rule about how the work is run that nothing can hold?
*A (recommended):* such a rule may be withdrawn with its reason and a
cold read; tests stay as you ruled. *B:* nothing leaves without a
holder.

**8. Two matters found on the way, each a question of its own.**
`docs/design/network-ground-truth.md` quotes GGG's staff from your
private correspondence and calls the source "Not public"; the
repository is public. May it stay? And the client id is in public
source under a permissive licence: what should someone who builds
their own copy be told about the registration?

## 9. The count

A review of governance that adds governance has failed, so here it is,
with what the first count left out.

| | Adds | Removes |
| --- | --- | --- |
| Loaded by every session | one sentence | 14,968 bytes (8,553 move to the moment before an edit, as 1,821 bytes of headlines; 1,861 to a lookup file; about 4,700 deleted) |
| On every reviewer's path | two checklist rows, in the prompt | the 26,687-byte checklist |
| Rules | a second exit; "this file is his" | three principles and their six ids |
| Standing procedures | the page; the look from an empty world, in place of a second cold review of such a step; the whole-history reading, in place of a third cold round | the count of open decisions at each close; the question to you after a third review off the send path |
| Checks and tools | the withdrawn line's grammar; the holders' file read; headlines printed | the stage-list check and its breaker case; the principles' parsing and cases; if you say so, about 115 KB of breaker scripts |

In bytes a session must read it removes more than it adds. In
procedures it is one for two. In machinery it is about even unless you
take decision 6. By this project's own record, expect half of it.

## 10. What I am least sure of

- "Decided once" rests on about ten cases chosen by judgment, and its
  best evidence is one wall. It was proposed by a challenger and I
  have not had it attacked in turn.
- A steady ratio of rules to product is not a right one. Nobody has
  decided whether rules should grow with code at all.
- The page is a report by the party it measures.
- The 6% for reading is from November. The cost of tests and checks in
  a session's bill has never been measured.
- Every reader classified alone. Where two readers counted the same
  thing they agreed within a few points; where they judged, there was
  no second judge.
