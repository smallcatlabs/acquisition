# The second look, done once by hand

For the owner, 2026-12-23, branch `study/secondlook`. Nothing here is
built from. The governance study says nothing weighs a decided thing
again unless you do, and asked that it be done once so you can judge
it as a habit. Paths are under `audits/secondlook-2026-12/`;
`R=audits/secondlook-2026-12/readers`.

## The short of it

- **Do not make the scan a habit.** Ten readers read every parked
  item, 178 of them, for about 2.65 million tokens (the sum of the
  figures the twelve agents returned). They found ten things nobody
  had written on the item. Seven are bookkeeping, three are small
  faults a player could meet, and none needed you.
- **What decides whether a thing is built is a place on the road,
  and a scan gives none.** Five fixes you chose on 12-12 have had no
  place since and are not built. Five other things you chose that
  week had a place, and all are built.
- **Have the page, short.** A challenger bent nearly every number of
  its first draft in fourteen minutes. What is left is `PAGE.md`.
- I handed my own six conclusions to the same challenger. Two fell,
  and they are below.

## How it was made

Ten Opus readers, one question each, none seeing another's work
(`readers/COMMON.md`). Then two challengers: one to break the
readers' verdicts of "fired", one to break the page and my
conclusions (`challengers/`). I re-ran the counted commands, checked
every commit a comment cites, and did not re-read the judged lists
row by row.

## Triggers that have fired

What waits today: 64 "Not doing" lines
(`python3 -I tools/bothy.py list | tail -1`) and the 114 issues open
at 00:13, 62 on an event and 52 on "the next step". By morning nine
more wait on a step (`python3 -I $R/counts/issues.py` counts them
live). The "146 parked items" in the governance note are October's.

Of the 126 that wait on an event, as the readers judged and the
first challenger corrected (`readers/*/verdicts*.tsv`,
`challengers/fired/REPORT.md`):

| | Lines | Issues |
| --- | ---: | ---: |
| The event came, or the thing is gone or decided | 6 | 8 |
| In part, or already seen and answered | 1 | 8 |
| Names no event that could be seen to come | 9 | 7 |
| Cannot be told from the record | 8 | 2 |
| Has not come | 40 | 37 |

The readers called 33 fired or overtaken. The challenger left 20
standing, 9 weaker and 4 fallen, then tried to overturn 12 of the
"has not come" drawn at random, and none fell.

**The ten that are news:**

1. Declined "until a policy author needs an exclusion the rule
   cannot express": last night's download was the third time a policy
   listed about 290 tab ids to leave out map and unique tabs
   (`RUN-LEDGER.md`, rows of 11-17 and 12-12). You asked for the
   feature that evening (#635); neither names the other.
2. Declined "until a change to the maker would have the reference
   copy rewritten": `ddce2c2ea` (12-16) rewrote 234 lines of it.
3. Declined "until a review past its count is saved without the
   owner's quoted word": `710a390f7` (12-22) saves a fourth.
4. C99 says the trade search's outbound half is unbuilt; half of it
   has been built since 11-23 (`6673d1401`).
5. #290 and #367 wait on "the next step that touches" a thing. Steps
   did on 12-16; one's brief listed #290 as out of scope.
6. #431 waits on "a user's report, or a step in the same code": two
   steps were in that code on 12-22.
7. #503: one of its two conditions came; your ruling was not asked.
8. #182 and #285 are about pages that are gone.
9. #518, #519, #521, #324: you answered them on 12-12; their labels
   still say they wait, and none is on the road.
10. #573: a green Windows run also ran out of ports.

**Tonight's events.** Your sitting released #582, built by morning,
and brought due "one round a click or every round: asked after the
first sitting", which the player study asks. The download answered
nothing that waits on a live run: every answer was 200 or 204
(`python3 -I $R/counts/tonight.py`). It ran with no driver, and it
has no ledger row. GGG's format change touched #634 alone.

**The triage, checked.** Three readers wrote verdicts before opening
it. They agree on 97 of 108 rows. Six differ in substance: #28 and
#263 wait on your word; #584 and #632 name no event; #431 and #503
have an "or" whose second half came.

## The page, and what it cannot honestly say

`PAGE.md` marks each line as from outside the sessions (GitHub, git,
GGG's answers in the journals), from a session's script, or judged.

| First draft | How it bent (`challengers/page/REPORT.md`) | Now |
| --- | --- | --- |
| "Clicks stop after 2" | printed whatever the clicks found | the script fixed; a person is the honest form |
| "11 commands" | 5 with the same commands joined by `&&`; still 11 for a far worse tool | kept as "this script's count" |
| "7,556 requests, no 429" | the zero covers the 6,399 with a journal here | the two printed apart |
| Gaps, ranked | another fair rule shares no row with mine | the rule named |
| Tallies | "fired" moved by a third overnight | named items |
| Rules for each line | removing `acq web` made every ratio worse | raw figures, no ratio |

No page shows a rule made vaguer, a test that no longer tests, or a
wait reworded so it cannot come due. And a page reads what is still
there: it cannot see what was noticed, done and removed.

Three habits keep it straight, with no new rule, check or test. It
names its scripts' commit and prints their changes since the last
page. It goes with that diff to the outside reviewer, asked which
figure moved without its subject. You walk part 1 yourself at each
release.

## What I got wrong, and what stands

- I said a look here has no consequence. False: the look of 12-15
  put #571, #446 and #559 on the road that day (`64eb15952`), and
  all three were closed in a day. A look that ends in a question to
  you, or in an edit of the road, has had its effect. One that ends
  in a corrected issue has not, and tonight's ends in comments.
- I said a "Not doing" line whose event comes is never recorded.
  False: my readers read the lines still in the file. Twelve have
  left since 10-21
  (`python3 -I challengers/page/s/notdoing_gone.py 2026-10-21`).
- I proposed checking waits at each event's own record. Replayed on
  the 29 found met tonight, it catches none.
- Stands: the wait that goes unnoticed is "the next step that
  touches it"; and seeing is not the missing part, since #290 was
  seen and set aside.
- Stands: "a user's report" is the commonest wait, about 26 of the
  77, and none has come from outside.

## Decisions for you

1. **Five fixes you chose on 12-12 are not built and not on the
   road. Do they go on now?** Three change words a player reads when
   blocked or waiting (#518, #519, #521); two are buttons on the
   window's card (#30 a search made from an item, #324 copy an item
   as the game's text). Options: all five; the three now and the two
   in the window's order; or "not now", written on each.
   *Recommended: the three now.* Since you answered, 62 steps closed
   (`git log origin/main --grep='^Step: ' --since=2026-12-12T22:17-06:00 --format=%h | wc -l`).
2. **When you answer a question about a parked item, should the
   session that records it also give the item a place on the road,
   or tell you then that it has none?** Options: yes; no, you order
   the road; or a scan on a schedule. *Recommended: yes, and no scan.*
3. **Do you want the page before you approve a run of work?**
   Options: the short one by script (parts 1 to 4 and 9, minutes, no
   agents); tonight's whole each time; or none. *Recommended: the
   short one, twice, then judge it.*
4. **Does your own play count as "a user's report"?** Options: yes,
   as #635 already did; or no, and those waits say they wait on a
   release that reaches strangers. *Recommended: yes.*
5. **Two things declined "until" have met their condition** (2 and 3
   above). *Recommended: retire the reference copy; decline the
   review-counting check again, saying for how many.*
6. **A blind agent at the tool after each step: keep the promise?**
   Made 0 times in 8 at the window, and not since 11-04 at the CLI
   or the MCP (`$R/promises/REPORT.md`). Options: before a release
   and before you sit; all three; or drop it. *Recommended: the
   first.*

## What I changed

Thirteen comments, each saying what the record shows and that
nothing was built: #290, #367, #431, #503, #182, #285, #573, #518,
#519, #521, #324, #628, #635. No issue edited, closed or filed.

## Not checked

- Nothing was compiled or tested. "Still in the code" is a reading.
- 62 of the 74 first "has not come" verdicts had no second reader,
  and a wait on a user leaves no record to check.
- Your real store was not read. About 1,157 requests rest on the
  ledger's words alone.
- The released alpha, the MCP server and `main`'s own programs were
  not run: the kept copies are of `1149a1881`.
- Three readers left their orders: one read the triage early, one
  read the governance citations first, and one ran a `du` under your
  store's path that printed nothing.

## What the cut lost

`NOTE-LONG.md` keeps: the promised looks (81 found, and what decides
whether one is made); the accepted gaps (133, in 14 kinds of place,
49 of 82 never looked at again); what nothing holds or uses; six
"Not doing" lines whose words have drifted; each comment's
substance; corrections to tonight's other texts.
