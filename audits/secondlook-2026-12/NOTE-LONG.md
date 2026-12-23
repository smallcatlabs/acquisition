# The second look, done once by hand (long)

For the owner, 2026-12-23, branch `study/secondlook`. This is the
uncut text; `NOTE.md` is its cut to 10,000 bytes and says what the
cut lost. Nothing here is built from. The one thing changed outside
this folder is thirteen comments on issues (section 7).

The governance study says nothing weighs a decided thing again unless
you do, and asked for three things to be tried once so you can judge
them as a habit: a scan of every wait for whether its event has come,
the page you would read before approving a run of work, and an honest
account of what that page cannot say. All three are here.

## 1. How it was made, and what it cost

- Ten Opus readers, one question each, none seeing another's work:
  two on the 64 "Not doing" lines, three on the 114 open issues by
  what they wait on, and one each on the countable numbers, the
  promised looks, the accepted gaps, what nothing holds or uses, and
  a new player's first run as a script. Each was asked a question and
  given no answer to confirm (`readers/COMMON.md`).
- Two challengers, each handed claims to break: one the readers' 33
  verdicts of "fired" or "overtaken", one the page and my conclusions.
- Each took five to fourteen minutes on the wall clock, the readers
  side by side. Together about 2.65 million tokens as the harness
  counts them (the sum of the twelve figures returned: 2.05 million
  for the readers, 0.29 and 0.31 for the challengers). My own session
  ran about three hours.
- I re-ran the page's counted commands myself from the branch, walked
  the window script twice, and checked each commit and comment a
  posted comment cites. I did not re-read the readers' judged lists
  row by row.
- Three deviations, as the readers reported them: one read tonight's
  triage before writing its verdicts down (none changed, it says);
  one read the governance study's citations report before its own
  pass, so its list of rulings is not independent of it; one ran a
  `du` with a pattern under your real store's path, which matched and
  printed nothing.

## 2. Triggers that have fired

**The count first.** The governance note's "146 parked items" are
October's: all 146 became issues or "Not doing" lines on 2026-10-20
(`c54111125`). What waits today is 64 "Not doing" lines
(`python3 -I tools/bothy.py list | grep -c '^not '`) and 114 open
issues, each with one `trigger:` label: 62 on an event (a user 33, a
live run or a sitting or a game event 10, the window 6, a second
consumer 6, a red CI run 4, a seat 2, your ruling 1) and 52 on "the
next step". That is the copy taken at 00:13; by morning 123 were open,
the nine new ones all on a step (`python3 -I readers/counts/issues.py`
counts them live).

**The verdicts**, after the challenger. Of the 126 that wait on an
event:

| | Lines | Issues | All |
| --- | ---: | ---: | ---: |
| The event happened, or the thing is gone or decided | 6 | 8 | 14 |
| In part, or already seen and answered | 1 | 8 | 9 |
| Names no event that could be seen to happen | 9 | 7 | 16 |
| Cannot be told from the record | 8 | 2 | 10 |
| Has not happened | 40 | 37 | 77 |

The readers first called 27 of these fired or overtaken, and 5 of the
52 step issues, and one sentence inside a ruling: 33. The challenger
went to each source: 20 stand, 9 stand weaker, 4 fall. It then drew
12 of the "not fired" at random and tried to overturn them: none
fell. This project's estimates of this kind run high, and this one
did, by about half again.

**Against tonight's four events:**

- *Your first sitting at the window.* It released #582, built and
  closed before morning. #302 is down to its design, which the player
  study drafts. #13 you kept open. The design paper's "one round a
  click or every round: asked after the first sitting"
  (`roadmap/briefs/desktop-refresh-decisions.md`) has come due, and
  the player study's decision 3 asks it. Three things wait on "a
  sitting that asks" (saved searches in the window, a finder for a
  name, an update on a timer): you asked for none of them.
- *The real refresh.* 402 requests, every answer 200 or 204. Nothing
  that waits on a live run was answered by it: no block, no 429, no
  change of a limit's scopes, no journal shorter than the daemon's
  count. It is the evidence #477 wanted for "a bounded live refresh
  on the current send path", with two differences from a live run: no
  driver verified it, and it has no row in `RUN-LEDGER.md`. And it was
  the third time a policy was written as about 290 tab ids to leave
  out map and unique tabs (the ledger's rows of 11-17 and 12-12 are
  the first two), which is the event the line "Type-level sync-policy
  filters" has waited on since September. You asked for the feature
  that evening (#635); neither the line nor the issue names the other.
- *GGG's format change.* #634 alone. One promise may have come due
  with it: the bucket probe is to be run again "when GGG may have
  changed how its windows count"; it has run once, on 12-09.
- *The two studies.* #635 waited on the player study's note, which
  exists; #538 waits on your read of the governance note.

**What is news**, that is, recorded nowhere on the item itself:

1. `decisions/plans.md`, type-level policy filters: fired, above.
2. `decisions/process.md`, "a gate check that counts the reviews of an
   artifact: not until a review past its count is saved without the
   owner's quoted word": `710a390f7` (12-22) saves a fourth review of a
   build and quotes nothing of yours.
3. `decisions/pricing.md`, retiring the plan crate's reference copy
   "not until a change to the maker would have the reference rewritten
   to follow it": `ddce2c2ea` (12-16) rewrote 234 lines of it to follow
   the maker.
4. `decisions/trade.md`, C99: "the outbound half is unbuilt" has been
   half untrue since `6673d1401` (11-23).
5. #290 and #367 wait on "the next step that touches" a thing. Steps
   have touched each (#290's own report was rewritten on 12-16, by a
   step whose brief listed #290 as out of scope).
6. #431 waits on "a user's report, or a step in the same code": two
   steps were in that code on 12-22.
7. #503: one of its two conditions came on 12-16; the ruling it also
   needs from you has not been asked.
8. #182 and #285 are about pages that no longer exist; one part of
   #182 (a job names its tab by id, not name) is held nowhere else.
9. #518, #519, #521 and #324 say in their own text that you answered
   them on 12-12. Their labels still say "waits on a user" or "the
   window", and none is on the road.
10. #573: a green Windows run also ran out of TCP ports, before the
    tests an earlier comment suspects existed.

**Lines whose words have drifted from the tree**, met on the way:
`store.md` says the opener "names the deletion" of a reserved-name
file where the code has said "move it aside and keep it" since 11-27;
`frontends.md` speaks of `dash` as a TUI, which went on 11-20;
`pricing.md` twice says "the replace" and nothing says of what;
`daemon.md` lists "the second send in flight", a cap removed on
12-11; `search.md`'s "500 ms" names no store (98 ms on yours, 2,076
ms at a million items, the size the search has been held to since
12-13); `search.md`'s ledger has had no row since 10-20.

**Tonight's triage, checked.** The three issue readers wrote their own
verdicts, then opened `issue-triage.md`. Of the 108 rows they could
compare, they agree with 97 on what blocks the issue. Six
disagreements are of substance, all among the issues that wait on a
user: #28 and #263 wait on your word and not on an outside event;
#584 and #632 name no event at all; #431 and #503 have an "or" whose
second half has happened. Five rows were out of date within hours, by
your own answers of that evening (#13, #142, #143, #582, part of
#477). The triage says who an issue waits on. It was not asked
whether the event has come, and does not say. One correction to the
night's brief: tonight was not the first real PoE2 data here;
`RUN-LEDGER.md`'s rows of 2026-09-02 are the first contact with the
PoE2 character routes.

## 3. What the other readers found

**Promised looks** (`readers/promises/REPORT.md`; 81 found, the
grouping the reader's own).

- Of the 48 whose moment has come: 24 made every time, 14 some of the
  time, 7 not made, 3 overtaken. Fourteen more are tied to no moment
  and no person, and none of those has been made; the oldest is of
  2026-08-30.
- What decides it is what carries the promise. A machine that refuses
  to go on (the `Review:` line a close must carry, the mutant line
  that must be re-read when it moves): made every time. An issue that
  names its moment, a date or a count: nearly every time (#220, #476,
  #478, #464, #465). A sentence in a skill or a record: made for a
  while, then lapsed. An open issue with no moment (#442, #469, #553,
  #391): not made.
- The seats lapsed. "After each step of the desktop window before the
  owner sits at it": none after eight closes that changed the window;
  you sat on 12-22 without one. "After any change to the surface an
  agent meets": the last seat at the CLI or the MCP was on 11-04, and
  their references changed on 22 separate days since.
- A look made is often a change made, and not always: of the 38
  looks made, 26 changed something by the report's own column. The
  guard on serious findings was read both times it was due; the
  second time it had risen, and the rule it guards was kept, with
  reasons, by the session that read it.

**Accepted gaps** (`readers/gaps/REPORT.md`; 133 rows, and the reader
says another could fairly count 110 or 170).

- They are recorded in 14 kinds of place, and no place lists them
  all. Two of the places, a brief's "Not in scope" and a review's
  "cases the brief accepts", are deleted at each step's close.
- Accepted on record: 82 (by you 35, by a session 45, by a reviewer
  2). Filed with nobody accepting: 44. Chosen by you and not built: 7.
- Of the 82, 21 were weighed again for themselves, 10 only re-read in
  a sweep of every open issue, 49 never.
- Nobody outside has met any of them on record. For 60 the reader
  found nobody at all who has.
- The lists are sorted by where the work was, never by who meets the
  gap: the column "who meets it, and when" had to be written fresh
  for nearly every row. The sign-in wall was in seven places from
  11-08, each correct.
- One gap was on no list: a policy with a wrong shape is refused in
  words that name no field.

**What nothing holds and nothing has used** (`readers/unheld/REPORT.md`).

- Rulings: the same 31 the governance study found. This reader says
  19 turned work, 6 were given as a reason once, 6 show nothing; the
  study said 17 turned work. Four rulings move between the piles on
  one reader's judgment.
- Checks: the gate keeps a record of its own (`runs/gate/verdicts.tsv`,
  gitignored, 593 runs since 12-03) that the governance study did not
  use. By it the document, architecture and registry checks do refuse
  work at a desk (7, 5 and 5 times), though never in CI. The `trade`
  stage has refused nothing anywhere.
- The tool: of 49 verbs that run, 5 have never been run by a person,
  a seat or a real run on record, and 3 of 31 MCP tools. What a
  player reaches for on a bad day is the untried part: log out, back
  up, restore, clear a policy, see what was refused.

**A new player's first run** (`readers/firstrun/REPORT.md`).

- It can be a number a script prints, for a mock world. Both paths
  stop at the same point, just after sign-in: the terminal's answers
  go silent and the window's answer is a paragraph. From the first
  refusal that prints the policy line, every answer hands over the
  next command whole.
- What no script here sees: GGG's real sign-in page from the window,
  a keyring prompt for a new user, a browser download on macOS, the
  window on Windows or macOS past its launch. Every record of a real
  first run is your own hand and account.

## 4. The page, and what it cannot honestly say

The page is `PAGE.md`, nine parts. Its first draft had ratios and
tallies. I handed it to a challenger with one order: move each number
without moving the thing it measures. It moved nearly all of them in
fourteen minutes (`challengers/page/REPORT.md`), and the page here is
what was left.

| Line | How it bent | What keeps it straight |
| --- | --- | --- |
| The window: "clicks stop after 2" | The script printed it whatever the clicks found. A fake button that led on did not change the line | Fixed tonight: the verdict follows the clicks (rerun, same answer). Past that, a person |
| The window: "a 76-word paragraph" | 8 words with the terminal still needed | Dropped. The page prints what the player is left with |
| The terminal: "11 commands" | 10 with one line of wording (a real help); 5 with the same commands joined by `&&` (the count alone); 9 by editing the script. A tool with 120 lines of noise an answer, 3 s slower: still 11 | Your own hand at each release. The count stays as "this script's" |
| Requests: 7,556, no 429 | 7,556, 7,154, 6,936 or 6,399 by what counts. The zeros cover only the 6,399 with a journal here; 1,157 rest on the ledger's words. A planted 429 was missed in 2 of 3 places a journal could sit | The two printed apart. A ledger row that cites its journal |
| Days since a release | Any tag makes it 0 | Beside it, outsiders who opened anything: GitHub's count |
| Gaps, ranked | Three other fair rules share 2, 0 and 0 rows with mine | Nothing. The rule and the judge are named |
| Tallies (81 promises, 126 waits, 31 rulings) | They move with how a reader splits. "Fired" moved by a third in one night | Dropped. Named items with their commits: one can be checked in a minute |
| Rules, checks and tests for each line | Removing `acq web` (12,585 lines) made every ratio worse. 29% of "product lines" are comments and blanks. A surface nobody uses improves all four | No honest form as a ratio. Raw figures and their change |

**What no page shows:** a rule made vaguer; a test that no longer
tests; a promise nobody wrote down; a wait reworded so that it cannot
come due; anything on GGG's real sign-in page. And a page reads what
is still there: it cannot see what was noticed, done and removed. The
challenger named that as the one fault under all the others, and it
was the fault in my own first conclusions (section 5).

**What it takes to keep the page straight**, counted: three habits
when it is written, and no new rule, check or test.

1. The page names the commit of its scripts and prints
   `git log --oneline <last page>.. -- audits/secondlook-2026-12/readers`.
   Where a script changed, both figures are printed.
2. The page and that diff go to the outside model of the cold
   review, asked one thing: which figure moved without its subject.
3. You walk part 1 yourself at each release.

Not worth it: a gate check on the scripts (every session pays, for a
page written now and then); a CI job that makes the page (sessions
edit the workflow too, and the journals are not there).

**Added from outside**, at the challenger's word: CI on `main`. Ten
red Linux gates and five red Windows gates in fourteen days is a
number no session writes.

## 5. What I conclude, after both challenges

I wrote six claims and handed them over to be broken. Two fell and
the rest stand weaker. The ones that fell are the more useful.

**Withdrawn.**

- *"The project looks again, and a look has no consequence."* False.
  The look of 12-15 put #571, #446 and #559 on the road the same day
  (`64eb15952`) and all three closed within a day; #571 was the weekly
  check of the Cloudflare rule failing unread. The look of 12-12 put
  #479 first. Of 38 promised looks made, 26 changed something. What
  is true: a look that ends in a question to you, or in an edit of the
  road, has had its effect within days. A look that ends in a
  corrected issue has had none.
- *"A 'Not doing' line whose event comes is never recorded."* False,
  and for a reason worth keeping: my readers read the lines still in
  the file. Twelve lines have left since 10-21, among them the login
  page in the window, which left the day it was built (`0e22e37e7`).
- *"Check the waits at each event's own record"* (a ledger row, a
  seat's row, a release). Replayed against the 29 waits found met
  tonight, it would have caught none: most were met by a step's work
  or by your own word, which are not such events.

**What stands.**

1. **The scan found ten things nobody had written on the item**, out
   of 178 items read, for about 2.65 million tokens. Seven are
   bookkeeping. Three are small faults a player could meet (#290,
   #367, #431). None needed you, and what a player would feel most was
   already before you from your sitting and the player study.
2. **The wait that goes unnoticed is "the next step that touches
   it".** And noticing is not the missing part: the step that
   rewrote #290's report saw #290 and put it out of scope.
3. **What decides whether a thing is built is a place on the road.**
   Of ten pieces of work you chose around 12-12, the five with a
   place are built and the five without are not, eleven days and 62
   step closes later. 49 of the 52 issues labelled "next step" wait on
   nothing, and about 42 of those are off the road.
4. **"A user's report" is the commonest wait** (26 or 27 of the 77
   not yet met) and none has come from outside. Your own use already
   meets such waits in practice: #635 came from it.

**So, as a habit:** no standing scan. The record is good enough that
ten readers rebuilt every case in ten minutes whenever asked, and the
looks that paid ended in a question to you. What the record supports
is smaller: when your answer is written on an issue, the same edit
gives it a place on the road or tells you it has none. That is one
sentence for sessions to follow, and it would have caught all five.

## 6. Decisions for you

1. **Five fixes you chose on 12-12 are not built and not on the
   road. Do they go on now?** Three change words a player reads when
   blocked or waiting (#518 the job list's "next starts in", #519
   what `acq diagnose` says of a block with no daemon running, #521 a
   blocked job's message naming "invariant 3"). Two are features on
   the window's card (#30 a search made from an item, #324 copy an
   item as the game's text). Options: all five; the three small ones
   now and the two features in the window's own order; or "not now",
   written on each. *Recommended: the three now, the two in the
   window's order.* #518 and #519 each owe a line in the rulings
   first; nothing waits on anybody.
2. **When you answer a question about a parked item, should the
   session that writes your answer down also give the item a place
   on the road, or tell you then that it has none?** Options: yes;
   no, you order the road yourself; or a scan like tonight's on a
   schedule. *Recommended: yes, and no scan.*
3. **Do you want the page before you approve a run of work?**
   Options: the short one (parts 1 to 4 and 9, by script in minutes,
   kept straight by the three habits; the judged parts only when a
   study is run); tonight's whole, with readers, each time; or none,
   and you ask when you want to know. *Recommended: the short one,
   tried twice, then judged.*
4. **Does your own play count as "a user's report"?** About 26
   waits name only that. Options: yes, and each is met when you meet
   the thing, as #635 was; or no, a stranger's only, and then they
   wait on a release that reaches strangers and should say so.
   *Recommended: yes.*
5. **Three things were declined "until", and the until has come.**
   Tab-type filters in the sync policy: you asked on 12-22 (#635), so
   the line goes. Retiring the plan crate's reference copy of the
   listing rule: its condition was a change that forced the copy to
   be rewritten, and 234 lines of it were, on 12-16. *Recommended: go
   ahead; it is a retirement.* A gate check that counts an artifact's
   reviews: a fourth review was saved on 12-22 without your quoted
   word. *Recommended: decline again and say for how many; the commit
   said what it did, which is the visibility the check would buy.*
6. **A blind agent at the tool after each step: keep the promise?**
   It was made 0 times in 8 at the window and not since 11-04 at the
   CLI and the MCP. Options: keep it before a release and before you
   sit, and strike the rest; keep all three and make them; or drop
   it. *Recommended: before a release and before you sit.*

## 7. What I changed: thirteen comments

Each says what the record shows and that nothing was built. I checked
every commit, comment and file a comment cites before posting it.

| Issue | What the comment adds |
| --- | --- |
| #290 | Its wait, "the next step that touches the apply's report", came twice on 12-16; one step's brief listed it as out of scope |
| #367 | Its wait, "the next step in the search", came; a step edited the very file on 12-16 |
| #431 | The second half of its "or" came on 12-22; no user has reported |
| #503 | One of its two conditions came on 12-16; your ruling is still not asked |
| #182 | The pages are gone; one part (a job names its tab by id) is held nowhere else |
| #285 | The pages are gone; the window's half is on #424 and #431 |
| #573 | A green run also ran out of ports, before the suspected tests existed |
| #518, #519, #521, #324 | Answered by you on 12-12; the label still says it waits; not on the road |
| #628 | Half its wait is met on #143 and it does not say so |
| #635 | The note it waits on exists; the "Not doing" line and the ledger rows that name the same thing |

I commented on nothing the challenger called "weaker" as though it
were ready (#302, #13, #143, #100, #25), and filed nothing.

## 8. Corrections to tonight's other texts

- The governance note's "128 steps since 11-11": 205 closes since
  then; 130 is the count since 12-01
  (`git log --grep='^Step: ' --since=<date> --format=%h | wc -l`).
- Its "146 parked items" are October's; today it is 64 lines and 62
  issues that wait on an event, and 52 on a step.
- Its "17 of 31 rulings turned work": a second reader says 19. Four
  move on one reader's judgment.
- It did not use the gate's own log, by which three checks do refuse
  work at a desk.
- The night's brief: tonight's was not the first PoE2 contact.
- Tonight's triage: six rows of substance (section 2).

## 9. Not checked

- No program was built and no test run. "Still in the code" is a
  reader's reading of source, mine for the lines the comments cite.
- The judged lists (133 gaps, 81 promises, 31 rulings) I read as
  reports and spot-checked; I did not re-derive them row by row.
- 62 of the 74 first "not fired" verdicts were not tested by anyone a
  second time, and no test can reach an event that leaves no record,
  which is most of the waits on a user.
- Your real store, your annotations and the journals on the Mac were
  not read. About 1,157 of the 7,556 requests rest on the ledger's
  words alone, with no journal on this machine.
- The released `alpha.1` was not walked; nor a PoE2 league in the
  window, nor `main`'s own programs (the kept copies are of
  `1149a1881`; by reading, no later commit changes a step of the
  walk).
- The MCP server was run by nobody tonight: no copy was kept.
- The second challenger counted, and did not read, the 61 issues
  with an event label closed since 11-15; and looked for a record
  that you were told of #290 and #367 in issues and commits, not in
  session transcripts.
- The window script was changed after the challenge (its verdict now
  follows its clicks) and rerun once; the terminal script is as the
  reader left it.
- Programs seen running that were not mine (browsers of an earlier
  sitting's screenshots, another department's, one `acqd` and two
  `acq-desktop`) were left alone. Nothing I started is running.
