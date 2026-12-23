# The governance, read with hindsight

For the owner, 2026-12-23, branch `study/governance`. Nothing here is
built from until you have read it. The long text is this file at
`de4fb75d2`; the foot says what the cut lost.

## The short of it

1. **The rules are not running away.** Since late October their text
   has grown in step with the product, and 87% of the registry's bytes
   stand on a hazard or on the product's correctness.
2. **The machinery did outgrow the product**: the checks, the scripts
   that test the checks, and the tests. Nobody priced it.
3. **The ratchet is real in form.** 237 rulings entered, none ever
   withdrawn; 52 of the 56 that "retired" went on two days, at your
   word.
4. **The framing: this project decides once.** It finds its faults and
   records them truthfully, and has no moment at which a thing already
   decided is weighed again. You are that moment. A rule that never
   leaves is one case; the window's first day is another.
5. **So: no fourth clean-up of the rules.** Give the second look three
   moments that already exist, make the exit honest, cut the entry
   file as you chose, and take eight decisions.

Method: eleven Opus readers, one lens each, none seeing another's
work; my synthesis; two challengers told to break it. They broke its
framing ("the project does what its events ask") and half its
proposals; what is here is what stood. Every number is in a report
under `readers/` or `challengers/`, beside its script.

## 1. The trajectory

| | 09-06 | 10-25 | 11-22 | 12-22 |
| --- | ---: | ---: | ---: | ---: |
| Product lines | 23,678 | 73,815 | 104,084 | 141,333 |
| Live rulings | 81 | 145 | 195 | 181 |
| Rulings for each 1,000 product lines | 3.4 | 2.0 | 1.9 | 1.3 |
| Entry file and rulings, bytes a product line | 2.2 | 1.4 | 1.6 | 1.4 |
| Checks and their breaker scripts, bytes a product line | 1.1 | 1.9 | 3.0 | 3.2 |
| Test lines for each product line | 0.76 | 1.28 | 1.47 | 1.53 |
| Entry file every session loads, KB | 5.2 | 15.2 | 20.8 | 24.4 |

(`challengers/framing/ratios.py`; `readers/work/reading.txt`.)

- Rulings arrived on 55 days of ordinary work and left on five. 406 of
  525 amendments made an entry longer. What bore them: design work
  128, audits 45, live runs 17, reviews 11, build faults 6.
- Since the pre-release of 2026-10-22: 4,039 commits, no release. 133
  of 242 closed steps gave a user or an agent something. A step that
  adds a capability takes 12.9 commits, 5.1 of them product. The CLI
  had 56 of today's 57 verbs by 11-08. `acq web` took 23 of the 133
  steps and is to be removed unreleased.
- All 604 issues were opened from your account. Of 91 questions put to
  you, 44 were about how the work is run and 28 needed what only you
  have.
- Discount two familiar numbers. "Half of commits are governance" is
  40 to 55% every week under every remedy, because one commit in five
  only saves a review. Reading the rules was about 6% of a session's
  bill in November.

## 2. The patterns

- **The exit asks for a successor.** A ruling leaves only by naming
  what holds it now, so a rule no machine can hold cannot leave: 32
  are held by nothing and one has ever gone. Two plain repeals are
  filed as "held by" files that say the thing is gone.
- **Rulings leave in campaigns**, and all twelve studies and clean-ups
  began with you. The standing duty to sweep at each phase's close
  left no trace.
- **Cut words return because the product grows.** The rulings files
  passed their old size 12 and 10 days after each cut; against product
  size neither level has returned. What held in bytes was a change of
  form: the road as issue numbers, 624 bytes for sixteen days.
- **The machinery jumped and stayed**: 107 KB to 433 KB in nine weeks,
  about half guarding text about the work. Of CI's failed runs, none
  failed at the document, architecture, trade or registry check. The
  breaker scripts turned twelve commits red, eleven by their own rot.
- **A sentence works when it names an act at a moment a session is
  already at** (one review a brief: 2.6 to 1.0; a close in plain
  words: 3% to 55%). A wish with no moment did nothing ("retire what
  is proven", "when next amended", every trial "to be counted later").
  A machine's refusal is surer than either.
- **Review finds real faults and does not stop by itself.** 45% of
  sampled findings are about what someone would meet. 311 of 384
  builds stopped at one or two reviews; of recent ones that reached a
  third, 25 of 32 still had a serious finding, and 72% of later
  rounds' serious findings sit on lines the last fix wrote.
- **Estimates of what can go run high**: six of six, five by two to
  nine times. That applies to this note's count.

## 3. The blind spots

- **A second look** (section 4).
- **A new player.** No look from an empty computer before yours. The
  window's seats ran on a copy of your store with no daemon.
- **Cost.** It hears "a fault got through", never "we spent too much".
  Nobody waits for a release, so delay costs nothing anyone sees.
- **Whether a rule works.** Citations, pins and silence all fail to
  tell a dead rule from a working one. Of 31 rulings nothing holds, 17
  have turned work. A holder may hold less than its sentence: 4 of 16.
- **The feared hazard is the least tested.** About 6,900 real sends,
  no 429, no block: everything after either has met only the mock.
- **Its own measure.** The guard set in November, serious findings for
  each step's first review, read 0.98, then 2.05 from 12-07. The rule
  it guarded was kept, with reasons; the issue that would settle it is
  open since 12-02. I found no record that you were told.

## 4. The framing: decided once

**Each decision is made once, well, and written down truthfully.
Nothing weighs a decided thing again against what is built next. Only
you do.**

A session with no memory must take the record as settled; that is what
the rules were built to give, and why nothing becomes unsettled. The
review prompt says an accepted case "is no finding". The road has no
way back for what was set aside.

| Decided once | After |
| --- | --- |
| A new account needs a terminal before the window can fetch | On record six times from 11-08; accepted 12-16; listed as accepted by four reviews on 12-22; you met it that evening |
| The quality guard "must not rise" | Rose; kept; not put to you |
| A small test that the daemon sends only known methods and paths | Open since 11-11, waits on nothing, 128 steps since |
| The breaker scripts stay (your word, 10-30) | Twelve reds since, eleven their own rot; never asked again |
| 146 parked items with triggers; a "Not doing" line for a thing built | Nothing scanned for firing; the line stood 41 days |
| "A seat after each window step" | Four steps closed without one |
| Each ruling | None weighed again outside a campaign |

Every second look on record had a moment: your thirteen sittings, your
twelve studies, five whole-history readings, one sealed test, one
census. So the ratchet and the window's first day are one problem, and
a smaller one: a few moments at which what is known is weighed again.
You need not be all of them.

It predicts, and each can fail:

1. Unchanged, entry file and rulings stay between 1.3 and 1.6 bytes a
   product line to 2027-02-15. Past 1.6, the ratchet is the better
   reading.
2. A look from an empty computer finds mostly what is on file (over
   half its stops in an open issue) and changes the product only if
   its first stop goes to the head of the road.
3. Of the later reads promised today, fewer than a third are done by
   2027-02-15 unless each gets a place on the road.
4. A second exit, as a permission, yields under three withdrawals in
   60 days outside a step ordered to remove.
5. The thin entry file gains 4 KB in 60 days if sessions amend it
   freely, under 1 KB if a change needs your word.

## 5. Three ways, each replayed against the record

Cases. *Should have gone:* the review checklist (27 KB, named in 17 of
877 reviews); the gate's stage list in the entry file, with its check;
the unbuilt legacy price import. *Left:* the road's pruning rule; a
brief's second review; the documentation stage, which came back.
*Look dead, carry weight:* never posting; the duties to order a review
and file a decision; the `artifacts` stage.

**Way 1. Three moments for the second look.** *Yours:* when a session
asks you to approve the next series, one page replacing the last: how
far a new player gets; sends, 429s, blocks; days since a release;
accepted gaps, ranked; each guard and promised read, or "not read";
rules, checks and tests for each product line; what nothing holds and
nothing has used, for you to strike. *The step's:* one that changes
what a person meets closes with a look from an empty world, in place
of a second cold review. *The review's:* a third round is one reading
with the whole history, asked what to remove. Costs: the page is
written by the party it measures, so each number is a command. Against
the cases: the wall, the guard, the checklist and the import would
have been in front of you; nothing that carries weight is lost. It
removes only what you strike.

**Way 2. An honest exit.** A ruling on no hazard may be withdrawn: one
line, the reason, and a cold read asking "what did this hold?". On a
hazard, as today. Against the cases: the pruning rule is filed
truthfully; the checklist goes but for two rows only a reviewer holds;
the import stays yours, since it promises never to overwrite a
person's prices; the `artifacts` stage, saved by a review in twenty
minutes, is why the cold read. It will not remove much.

**Way 3. Dates on every rule nothing holds.** Renewal would be by
rote: trials here end in "keep". Both challengers agreed. Not taken.

**Where the weight is:** one step whose work is deletion, on the
checks that guard text and the scripts that test them (decision 6).
Try a tenth first.

Withdrawn after the challenge: cutting each held ruling to one line
(tried 11-27; it moved 1.6 KB of a forecast 9 to 11, and the entry is
what audits read the code against), and moving process rulings into
the skills, which only point at them.

## 6. The thin entry file

`AGENTS-thin.md`: 9,477 bytes against 24,445, every sentence the
current file's own. `AGENTS-thin.MAP.md` has the detail. The eighteen
cross-cutting rulings move whole to `decisions/workspace.md`, and the
registry tool prints their headlines before an edit. What holds each
invariant moves to `decisions/invariants.md`. The principles, the
table of crates, the stage and command lists and the list of skills
go. The registry tool's root stays the entry file, for the invariants'
words alone. One sentence is new: a session changes this file only on
your word.

## 7. Your decisions, in order

1. **The entry file.** Shall it become the draft? *A (recommended):*
   yes, and it changes only on your word. *B:* yes, amended freely, the
   form that grew from 15 to 24 KB. *C:* leave it.
2. **What you are shown.** Before you approve the next run of work, do
   you want the page of Way 1? *A (recommended):* yes, about ten
   lines; you name the numbers you judge by. *B:* you ask when you
   want to know, as now.
3. **A new player's first ten minutes.** Fix the terminal step before
   `alpha.2`? *A (recommended):* cut `alpha.2` when its two steps are
   done, say so in its notes, and put the policy page at the head of
   the road: the first people outside are the look nobody inside can
   give. *B:* the page first, then the cut. *C:* neither yet.
4. **Stops at a third review.** Of 21, fourteen closed as recommended;
   you changed seven; ten were on the send path. *A (recommended):*
   on that code the stop stays yours; elsewhere the session takes the
   whole-history reading, decides, and tells you. *B:* all yours.
5. **The gate's stages.** You never departed from a recommendation,
   and the wait cost twelve red days. *A (recommended):* a session
   moves or retires an existing stage and reports; a new cap, or
   ending a kind of check, is asked. *B:* as now.
6. **The scripts that test the checks**, kept on 10-30. *A
   (recommended):* keep those for the choke point and the live-run
   rails; delete the rest, about 115 KB. *B:* keep all.
7. **Withdrawing a rule.** You ruled that a wording test with no
   holder may not go. Does that hold for a rule about how the work is
   run? *A (recommended):* it may be withdrawn, read cold. *B:* no.
8. **Found on the way.** `docs/design/network-ground-truth.md` quotes
   GGG's staff from your private mail in a public repository: may it
   stay? And what should someone building their own copy be told
   about the registration?

## 8. The count

| | Adds | Removes |
| --- | --- | --- |
| Loaded by every session | one sentence | 14,968 bytes: 8,553 move to before an edit (1,821 as headlines), 1,861 to a lookup, 4,700 deleted |
| Every reviewer's path | two rows | the 26,687-byte checklist |
| Rules | a second exit | three principles |
| Procedures | the page; two looks, each replacing a cold round | the count at each close; your stop off the send path |
| Tools | the exit's grammar; two files read | the stage-list check; with decision 6, 115 KB |

Least sure: "decided once" rests on ten cases chosen by judgment and
has not itself been attacked; a steady ratio is not a right one; every
reader classified alone.

---

*Lost in the cut from `de4fb75d2`:* the tables of the rules' lives and
of the work; three rows of the framing's table; each way's costs in
full; the list of what the challengers broke; the options' prices in
decisions 1 to 7; the count's caveats; three of five doubts.
