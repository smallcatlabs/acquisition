# Challenger "framing"

2026-12-22, against `SYNTHESIS-1.md`, sections 3 to 5. My scripts and
their outputs stand beside this file; run each from the tree's root with
`python3 -I <script>` and the arguments its docstring names. "Reader's"
means I use the number and did not recount it.

## Summary

The spine of the framing (rules pile up because relief has no event) is
not what the numbers show. Four things should change before the owner
reads it.

1. **The ratchet mostly vanishes when size is divided by product.** The
   entry file plus the registry is 1.43 bytes for each product line on
   10-25 and 1.41 now, down from 2.7 in September. Live rulings for each
   thousand lines fell from 3.4 to 1.3. On this measure **none of the
   three cuts has refilled**. Checks and breakers have been level at
   about 3 bytes a line since mid-November. The synthesis prints both
   columns and never divides them.
2. **"Every remedy that failed was a sentence" is wrong as a law.** At
   least five sentences with no check behind them changed what sessions
   did, among them the one-review rule for briefs and the 8,000-byte
   line. Sentences fail when they name no occasion, and sometimes when
   they do.
3. **The work does not follow the loop that ran.** The week of 12-07
   had no product seat and no sitting, and 71% of its closes were
   user-facing, the second highest of seven weeks. Of closes I could tie
   to an issue, two in three were planned next steps.
4. **The loops did see the player; nobody re-ranked what they saw.** A
   blind agent said "stuck on day one" on 11-08. The lack is of order,
   not of senses, and the owner has chosen not to seek users yet.

Also: sessions do propose removals and argue weight, and the owner has
refused some. Review chains wrote about an eighth of added test lines,
not the bulk. Two of the four "doors" leaked or are hours old.
Prediction 2 needs only a quarter of today's pace, prediction 3 condemns
the author's own Way 1, and prediction 4 can be moved by changing how
reviews are committed.

What stands: removal of *rulings* came in campaigns; checks and
breakers did outgrow the product in October and November; the terminal wall was accepted and not brought
back; the quality guard was crossed and not put to him; a machine's
refusal beats a sentence where the hazard recurs.

## 1. The ratchet is mostly the product growing

`ratios.py` divides the readers' own tables (`work/sizes.tsv`,
`rules/weeks.tsv`, `institutions/bulk.tsv`).

| Week end | Product lines | Live rulings per 1,000 | Entry file + rulings, bytes a line | Checks + breakers, bytes a line | Tests a line |
| --- | ---: | ---: | ---: | ---: | ---: |
| 09-06 | 23,678 | 3.42 | 2.17 | 1.06 | 0.76 |
| 10-18 | 64,307 | 1.85 | 1.70 | 1.66 | 1.16 |
| 10-25 | 73,815 | 1.96 | 1.43 | 1.88 | 1.28 |
| 11-22 | 104,084 | 1.87 | 1.56 | 2.98 | 1.47 |
| 11-29 | 115,686 | 1.36 | 1.34 | 3.11 | 1.48 |
| 12-22 | 141,333 | 1.28 | 1.41 | 3.19 | 1.53 |

- "Refilled in 40, 16 and 9 days" is true of raw bytes. For each product
  line, the level before the October cut (1.70) and before the November
  cut (1.56) has not come back at any week end since. Nor has
  September's: with the whole registry counted it was 3.57 on 08-30,
  2.75 on 09-06 and never above that since.
- If rules piled up by themselves, they would grow when the product does
  not. The one quiet week, to 10-04, added 305 product lines and 608
  bytes of rules (`lull.py`). Across the 13 weeks without a cut, weekly
  growth of rules and of product go together (r = 0.52; tests 0.86).
  Thirteen points, no controls.
- "Machinery has never shrunk" is true. It is also a jump, from 1.7 to
  3.1 bytes a line between 10-18 and 11-15, and then a plateau. It does
  not track the product week by week (r = 0.08), so this is the one
  place a ratchet may be real, and it was at work in two months of four.

What this does not show. A steady ratio is not a right one. Rules need
not grow with code at all. The last two days run hotter (3,144 product
lines, 10,800 bytes of rules). About 9% of the product is `acq web`,
which is to go, and its removal lifts every ratio by about a tenth. So
the honest sentence is: *governance has grown in step with the product
since late October, after falling against it; nobody has decided whether
it should.* That is a milder claim than the one the owner would read.

**A related over-reading.** Pattern 2 says the route to retire a ruling
"has not been used once since the wave". The census before the wave found
48 of 193 entries that could go, 31 as they stood, and 45 went
(`audits/retire-2026-11/README.md`). The stock was drained. Twenty-five
quiet days after that is what an exhausted backlog looks like, and
cannot be told from a door nobody uses.

## 2. Pattern 4 is false as stated

"Every remedy that held needs no later judgment... Every remedy that
failed was a sentence asking a later session to act." The counter-cases,
none held by a check when it worked:

| Sentence | Before | After | Source |
| --- | --- | --- | --- |
| A brief gets one outside review (C176) | 2.6 reviews a brief | 1.0, in all 49 briefs of the last four weeks | `reviews/rounds.txt` |
| A brief over 8,000 bytes is two steps (C174) | 53 of 135 under it when first committed | 138 of 154 | `citations/silent.out`; no check in `tools/` or `.githooks` reads it |
| A retirement names its holder (C154) | 0 of 5 commits | 23 of 27 | the same |
| The checklist takes no new row (C182) | 77 rows born | none since 11-26 | `rules` Q9 |
| A close says in plain words what a player can now do (C171) | 3% of closes | 30%, then 55% | `owner`, by keyword |

The synthesis itself files the grant to commit and push under "held". It
too is a sentence.

Sentences are not sure either. The brief's line became a length to write
to, and "a seat after each window step" named its occasion and was
skipped for four steps. The record supports this much: *a sentence that
names an act at a moment a session is already at often works; a wish
with no moment (P6, "when next amended", "a phase close reads the
process text") does not; a refusal is surer than either.* That matters
for the proposals: Way 1's "a session may withdraw" is a sentence of the
second kind.

## 3. "I find no fourth kind" of exit

The check in section 5 names three causes: the owner's word, a failing
check, or the removal of the thing a rule was about.

- **A fourth kind: something better was built.** C19, C21 and C20
  gave way in December to C219 to C223 as the rate limiter was
  redesigned (`7af715e0d`, `b1ecb54ad`, `75aec422e`). Architecture check
  13 went the day it was born, when a crate edge made its fault
  impossible (`24052df03`). Fifteen test rows went to a simulation
  (`e0f1fbc66`, 534 lines of one file touched, 525 of them deletions).
  The `rules` reader calls this "ordinary supersession, which works
  without any programme".
- **Tests and checks leave in ordinary work, every week.** Counting each
  distinct "retired X; held by Y" line once and leaving rulings out,
  weeks from 11-09 on carry 33, 40, 21, 32, 164, 25 and 110
  (`retired_lines.py`). Tests still grew. But "relief is not an event"
  is a finding about *rulings*, and the synthesis states it of "rules,
  tests, checks and clauses".
- The check is also close to unfalsifiable. The owner's one yes covers a
  whole series of steps, so nearly any commit "traces to his word".

## 4. "The owner is the only remover"

The brief asked for sessions that removed something, or pushed back on
weight. There are several. Few are wholly unprompted, and I say which.

- **Unasked, in ordinary work.** `8b28220e7` and `13f92e68d` (12-06)
  answered two reviews of the road's new tool by deleting its writer and
  then its printer. `f6fa475f5` (12-10) answered a review "mostly by
  removal": 87 lines out of the limiter, 42 in. `9e67954d2` (12-15) made
  removal a standing answer to the weekly mutation run, after seven of
  22 misses proved to be code nothing read. That is an event for "this
  is no longer needed", which section 5 says does not exist.
- **Proposed by a session, then approved.** #441 (the demo verb, about
  70 lines), #458 (the rule on who may start real sending, reframed
  until it could go), #592 (the breakers off every push, since a CI
  run took 20 to 22 minutes and the product's gate about 5), and the road as bare
  numbers. The November wave itself opens with a yes: "yes, let's build
  a way to retire rulings" (#337).
- **Weight named by the party that made it.** #500: "I answered it with
  a rule wider than it needed... the rounds were not converging."
- **Proposed by a session and refused by the owner.** #139, retiring
  the breaker suites: closed undone at his word on 10-30. #596, a wording
  pin going with no holder: "no" on 12-22.

What survives: he *opens* every study, by the readers' lists, and the
whole-history readings came at his request. So "he is the one who asks
the wide question" is supported. "None of them has ever been tired of a
rule" and "the only remover" are not. Sessions see weight when it is a
number in front of them, which argues for showing numbers to sessions as
well as to him.

## 5. The work does not follow the loop that ran

Section 5 offers this check and cites `late` 2.4. That table shows loops
lapsing. It does not show the work following them. `loops_vs_work.py`:

| Week | Product seats | Sittings | Steps closed | User-facing |
| --- | ---: | ---: | ---: | ---: |
| W46 | 0 | 2 | 40 | 38% |
| W47 | 1 | 1 | 23 | 83% |
| W48 | 2 | 3 | 47 | 49% |
| W49 | 2 | 1 | 32 | 53% |
| W50 (from 12-07) | 0 | 0 | 45 | 71% |
| W51 | 0 | 0 | 26 | 50% |
| W52 | 0 | 1 | 29 | 48% |

There is no visible relation. Of the 143 closes whose id carries an issue
number, 96 are labelled as the next planned step in an area; 6 came from
a seat, 9 are labelled for a user, 3 for a live run, 14 for CI. (Labels
are today's; 99 closes carry no number.)

So "this project does what its events ask" misreads the source. It does
what its *plan* asks. The same error sits in "a rule is the sediment of
[an event]": section 1 concedes that 128 of 238 rulings came from design
work, then section 5 builds on the opposite.

**"There is no event from outside"** also forgets GGG, whose answers bore
17 rulings (`rules` Q3) and which the daemon met on ten ledger rows in
the week of 12-07 alone.

**A count to correct.** "Product seats, seven rows in all" is not in
all, and not all product. It is `late`'s count since 11-09, and two of
the seven rows (11-10, 11-26) sat an agent at the *instructions*. By
`SEAT-LEDGER.md`: five product runs since 11-09, sixteen since 10-27,
more before.

## 6. The loops did see what a player meets

| Seen by | When | What was done |
| --- | --- | --- |
| Blind agent at the pages (#189) | 11-08 | "stuck on day one"; fixed for the pages, policy left out |
| A builder, by reading (#480) | 12-07 | "Every new user of the window"; a paragraph naming a command |
| Blind seats at the window | 12-01 | 18 faults in each of two runs |
| Four code reviews of Sign in (#581) | 12-22 | listed as accepted |
| This study's own `outsider`, an agent reading text | 12-22 | found the wall, and a shorter road the message does not name |

Seats found 28 of the 66 escaped product faults, the owner 7 (`reviews`
F6). Detection worked four times in six weeks. What failed was rank: the
owner accepted the price on 12-16 with the cost in front of him ("It
needs a policy, set once at the terminal", #576), and nothing brought it
back. Section 4 half says this under "an accepted gap"; section 5 then
drops it for "no event from outside". If senses
are missing, build a sense. If rank is missing, a new sense adds one
more true report to 111 open issues.

**And absence of users is a choice.** The README's author's note, in
his name: "It will probably take several months of work... so I plan on
maintaining both", and no outside code yet, because "the design still
changes every day". On the release: "alpha.2 has no real trigger" (#477).
A blind spot is something one does not know. He knows. "No technical
blocker" also needs its other half: #477 lists an upgrade test and a
live refresh on the changed limiter, neither started, and signing that
has never run on the desktop program.

## 7. "Doors do hold" is measured at the door

- **Slice files.** "Never came back" is true of the folder. The week
  that slice files and road fell from 125,460 to 19,935 bytes, briefs
  and saved reviews went from 0 to 349,445, then 2.4 MB a week later and
  6.1 MB by 12-20 (`institutions/bulk.tsv`). The room moved.
- **Papers that die at a close.** The check is of 12-22. It has held for
  hours.
- **The road as numbers.** Sixteen days, and holding. Its prose became
  issues, and the week of 12-07 wrote more issue text than any other
  (part of it a clean-up pass over the issues).
- **One review a brief.** Held, but it is a count, not a container.

One container is therefore shown to hold, for 16 days. The first great
cut took 40 days to pass its old size. The contrast "cuts refill, doors
have not refilled at all" compares different windows.

## 8. The commit share is partly an artefact

A commit that only saves a review did not exist before 10-19. Since then
it is 20% of commits (`share_without_saves.py`).

| | Product share as counted | Without review-only commits |
| --- | ---: | ---: |
| to 10-18 | 27% | 27% |
| from 10-19 | 26% | 32% |

Like for like, the share that changes the product rose, if anything. "The effort
went to the means" should not rest on commits. The by-step figure (133
of 242 closes gave someone something) is sturdier and points the other
way. 
**Review chains as a place where weight comes from.** Answers to reviews
added 29,095 test lines and 22,883 product lines (`reviews/cost.txt`),
out of 232,861 and 150,491 added since 10-19 (`work/churn.tsv`): 12% and
15%. The project's own count for tests since 11-09 is 7%, "so the growth
is ordinary feature work" (`a35608b81`). Listing chains beside checks and
tests as where the weight lies overstates them.

**"Chains do not converge: 25 of 32."** That is the last 17 days,
and only builds that reached a third review. In the 24 days before it was
5 of 18, and 11 of 23 before that. Of 384 builds, 311 stopped at one or
two reviews. Pattern 5 takes the worst stretch for the rule. "Five times a
reader broke a chain" is also high: the reader was *given* five times,
and its report claims a clear effect on at least three. The best
case's figures are exact (I reran them) but cover the clean-up after three
rounds. The whole chain still added a net 119 product and 355 test lines.

## 9. Best case that the size is about right

- The worst failure ends the registration for every user of two apps.
  About 6,900 sends, no 429, no block (`safety`).
- 87% of registry bytes stand on a hazard or on correctness.
- The text cost about 6% of a session's bill when last measured
  (November), and a review chain's median is about 8 minutes.
- Asking "what fails if this breaks" on 11-09 found two invariants held
  by nothing; both were held the next day.

Against it, fairly: the 6% is old, the bill for tests and checks was
never priced in tokens, and 14 of 20 process rulings protect only the
work or the record.

**What he would lose by believing the synthesis:** a step spent
re-forming the part of the system that is in proportion, and mostly
about safety, while #302, #477, #252 and #442 wait. All four need
ordering, not a new exit. And reading entries against code is how the
longest-standing breach was found (`citations` 2.6). An entry cut to one
line leaves less to read against.

## 10. The five predictions

1. **Thin `AGENTS.md` back over 20 KB in two months.** Falsifiable, and
   likely to fail. From 4.5 KB it needs 15.5 KB. From 10-25 to 12-22 the
   file gained 9.2 KB; the faster gains before that were one-off merges
   (10-12, 10-20). The second half ("one with no room does not grow") is
   true by definition. *Rewrite:* "gains at least 4 KB in 60 days".
2. **Registry over 200 KB by mid-February with under 200 live.** The
   size half can hardly fail: since 12-07 it grows 1,881 bytes a day and
   passes 200,000 on about 01-04; mid-February needs 458 a day. The
   count half probably fails: 157 to 181 in 23 days reaches 200 around
   01-09. The "unless" excuses the rest. *Rewrite by ratio:* "bytes of
   entry file and rulings for each product line pass 1.6 by 02-15". The
   ratchet says yes. I say it stays between 1.3 and 1.5, `acq web`'s
   lines counted as still there.
3. **Nothing leaves by a "withdrawn" door unless tied to an event.** A
   good prediction, testable only if the door opens, and it predicts
   that Way 1, which ties withdrawal to nothing, will not work. The
   author should give the door an event or withdraw the way.
   *Rewrite:* "fewer than three withdrawals in 60 days not made in a
   step ordered to remove".
4. **The commit share stays near a quarter.** Cannot fail as stated: the
   sample's five periods run from 15% to 31%, each give or take 9 to 12,
   and all are "near a quarter". It can also be moved at will: saving
   reviews with their answers lifts it to about a third. *Replace* with
   the user-facing share of closed steps (55%), with a stated band.
5. **The next surprise is on `late`'s list and found by a person.** Ten
   candidates cover most of what is unproven, and "of that kind" is
   undefined. *Rewrite:* name two, with a date. Or drop it.

## 11. Findings the synthesis leaves out that cut against it

- Wrong removals came back in a day, or in 25, with the reason on record;
  "the fear that a wrong cut is unrecoverable has little support"
  (`institutions` 3). The door is less guarded than pattern 1 implies.
- No breach of 17 was found by the rule's own pin; audits found 7
  (`citations` 2.6). That is a stronger case against trusting "a machine
  holds it" than anything in section 4, and it bears on Way 1.
- An agent, not a person, was first to the new-player wall (`late` 3).

## 12. A framing that fits better

*This is a workshop with one customer, before release, whose rules have
grown about as fast as its product. It finds its faults, including the
ones a newcomer meets, and writes them down truthfully. What it lacks is
a moment at which something already known, and once accepted, is weighed
again against what is being built next. Only the owner does that, when he
sits down or asks a wide question. The checks and tests had their own
jump in October and November, which nobody priced.*

It predicts differently:

- A look from an empty computer at each close will mostly re-find what is
  on file (say, over half its stops already in an issue), and will change
  the product only if its first stop goes to the head of the road.
- If the product stops growing for a week, the rules nearly stop too. The
  ratchet says they go on.
- Putting #302 and #477 at the head of the road removes the wall with no
  change to governance.
- Opening a second exit changes the registry's bytes for each product
  line by less than a tenth in 60 days.

Its own weak point: "rank" is inferred from four cases about one wall,
and #252 and #442.

## 13. What I tried to break and could not

- **Rulings leave in campaigns.** 52 of 56 on two days. Holds.
- **The exit asks for a successor.** 56 of 56 name one, and two are
  fictions. Holds, for rulings.
- **The guard was crossed.** 0.98 to 1.61 by the project's count, still
  1.74 without the limiter's steps. I looked for a fall-back since and
  found it only by one of two counts. No open question to him names it.
- **Machinery's rise in October and November,** and that about half of it
  guards text about the work. Holds; it is the best evidence for a
  ratchet, and the synthesis proposes almost nothing about it.
- **Estimates of what can go run high.** Six of six. It should be applied
  to section 9's own table.
