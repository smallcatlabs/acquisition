# One morning from six notes

For the owner, 2026-12-23, through the session that runs the project.
Branch `study/morning`. Six studies ended last night, each with its own
list for you: 36 questions. Sorted here they are seven for you this
morning, eleven the session takes and reports so you can strike any,
and six of yours that wait their turn, one at a time. Sources are named
as *player 3*, *governance 5*, *PoE2 2*, *real 1*, *second look 4*,
*release 1*: the numbered decisions at the foot of each note
(`audits/<name>-2026-12/NOTE.md` on `origin/study/<name>`).

This is the long text; the page you read is cut from it.

## 1. The picture

Yesterday nobody had seen this tool from an empty computer, over a
large real collection on today's build, or in a Path of Exile 2 league,
and it had gone 62 days without a release. This morning:

- Your real collection is on this computer: 20,724 PoE1 items and 156
  PoE2 items, from 400 requests, every one answered 200 or 204.
- Over it, PoE1 is fast and right: a league opens in a fifth of a
  second, a letter typed redraws in a twentieth, and 193 choices of
  the search form left no item undecided.
- Over it, PoE2 says things that are not true, in eleven places: "No
  item matches" where the search could not tell, a weapon's damage
  wrong on 2 of 4, "lacks it" for critical chance and block. Eight
  plain faults are filed (#641 to #648).
- A prototype exists in which a new player goes from Sign in to items
  with two clicks and no terminal. It is on a branch, built, and
  waiting for you to sit at it.
- `acq web` is gone from `main` (#582 closed). A store made by
  `alpha.1` opens under today's build, with one fault (#639).
- GGG's new veiled format reads correctly on 13 real items.
- A study of the governance found the rules are not running away, the
  checks and their test scripts did outgrow the product, and nothing
  here weighs a decided thing a second time unless you do.

**To tell you plainly, before anything else.** The prototype was built
on this machine while the build queue was building: two builds at
once, against the one-build rule. No harm was seen. Readers of the
PoE2 study read your C++ repository's issues with `gh`, beyond the
rules they were given, and one clicked a character's row in the window
over your store. An offline read created two of the tool's own files
in your real store (`ggg/user.db`, `ggg/derived/`); nothing was sent.
Three corrections to what you were told last night: two blind agents
did drive the window over a large copy of your collection on 12-01, so
last night was not the first look at size; PoE2 characters were first
fetched on 09-02, so last night's were not the first; and the "146
parked items" of the governance note is October's figure (178 today).

## 2. Where the notes agree, and where they collide

**The same question in different words (each is asked once below).**

- *The wall after sign-in.* Every note names it as the first thing a
  stranger meets: player 1 to 4, governance 3, release's table row 4,
  the second look's page. The prototype answers it.
- *One click on Update or many:* player 3, the second look's "asked
  after the first sitting", release row 9.
- *What signing in is leave for:* player 4 and PoE2 2. The prototype
  already looks up leagues, PoE1 characters and PoE2 characters.
- *What a PoE2 player is told before sign-in:* player 8, PoE2 1,
  release row 3.
- *When to cut `alpha.2`:* governance 3 and release 1.
- *The page before you approve a run of work:* governance 2 and
  second look 3.
- *Leaving tabs out by kind:* player 6 and 8, your own #635, and the
  second look's first finding (the "not until someone needs it" line
  met its condition three times) are one feature.

**Collisions you should see.**

1. **Announce `alpha.2`, or cut it quietly?** The governance study
   says cut and let the first people outside be the look nobody
   inside can give. The release study says cut this week and tell
   nobody, because the first thing a stranger reports is the terminal,
   which we know. Both were written before the prototype was known to
   work: the release study priced "wait for the first run" at "your
   rulings and four builds", and it is now one yes from you and one
   reviewed step.
2. **What "everything" is.** The player study recommends that a
   league's click downloads every tab and the pages of map and unique
   tabs. Hours earlier you left those out of your own download so it
   would not take hours, and the real-store study found what that
   costs: a search for a unique says nothing of 30 unique tabs never
   opened.
3. **A blind agent at each step, or only before a release?** The
   governance study wants each step that changes what a person meets
   to close with a look from an empty computer, in place of a second
   review. The second look found that same promise kept 0 times in 8
   at the window and recommends the look before a release and before
   you sit. The governance study's own challenge found that a
   blind agent had said "stuck on day one" on 11-08: the senses
   worked and the ranking did not.
4. **Scan the parked items, or not?** The governance study counts it a
   blind spot that nothing scans 146 parked items for triggers that
   fired. The second look did the scan (178 items, ten readers, about
   2.65 million tokens), found ten things of which none needed you,
   and says do not make it a habit: what gets a thing built is a place
   on the road.
5. **Did last night's download count as the real refresh `alpha.2`
   waits on?** The release study says yes: it read the journal and
   found no limit passed and no two requests within 200 ms. The second
   look says no run has been judged by the live driver's own verifier
   since the limiter changed on 12-21, and that your download was your
   own use, with no driver and no ledger row. The release study
   drafted a ledger row for it anyway.
6. **How much PoE2 in the window.** The player study would show PoE2
   as a game of its own in the window and draw only the filters that
   work there. The PoE2 study says no PoE2 window work this month,
   since your C++ app has one and nobody on record has asked. If your
   ten-to-one holds, most people who open the window are PoE2 players.
7. **Whose list of facts about GGG.** This repository's entry file
   says the C++ app copies ours. Your ruling in the C++ repository on
   12-02 says each app keeps its own, and the two lists have drifted
   (ours lacks 13 of theirs). Found by the PoE2 study; the governance
   study's thin entry file keeps the old sentence.
8. **The prototype against the tree.** The tree says one click on
   Update is one round, the window writes no setting, and the window
   sends nothing without a click. The prototype runs every Update to
   its end, saves "keep this league" at a click, and makes three
   look-ups as soon as a sign-in succeeds. It also means a download
   ends when its window closes (after the round in hand), because
   nothing but an open window or a terminal asks for the next round.

## 3. What the session decides and reports

Each is an operating choice: the order of work, the words of an
answer, how a step runs. Strike any.

1. *Player 5.* The bar says an update in one line, with the long text
   a click away, both made where the terminal's text is made.
2. *Player 6.* A tab bought next week is kept without asking. It is
   part of #635, which you asked for.
3. *Player 7.* A kept league reads again what is a day old, with
   "update now" on any tab's row. The prototype already does the
   first.
4. *Player 9.* The window opens in the only league, or on a chooser
   over several. It remembers nothing.
5. *Real 1.* One quiet line over the list when tabs of the league are
   not downloaded: "46 tabs of this league are not downloaded."
6. *Real 2.* The Price column holds a price or nothing (#642).
7. *Real 3.* In a PoE2 league the window first says "could not tell"
   where it could not (#641). Then it hides the filters that cannot
   work there, with one line saying why, once you answer decision 3.
8. *Second look 1.* The three fixes to words a blocked or waiting
   player reads (#518, #519, #521) go on the road now. The two
   buttons on the card (#30, #324) go with the card's work.
9. *Second look 2.* A session that records your answer about a parked
   item gives the item a place on the road in the same turn, or tells
   you it has none. No scan on a schedule.
10. *Second look 4.* Your own play counts as "a user's report", as it
    already did for #635.
11. *Second look 5.* The pricing reference copy is retired, naming
    what holds its property now. The check that would count reviews is
    declined again, saying for how many; that one is taken under your
    delegation and filed for you, closed.

And, from no numbered question:

- The road's head: #639 and #640 (with the check that a tag matches
  the version), then "PoE2 says what it is" (#641, #643, #644, #645).
- The PoE2 faults get one design, not eleven patches: a table of game
  knowledge is read through one function that asks the item's game,
  and a word the tool does not recognise is reported, never answered
  as "lacks it".
- Before the cut, the live driver runs one bounded refresh and its
  verifier judges it, as #477's own table asks. Last night's download
  is evidence, and is not that run.
- The read that would explain why serious findings at a first review
  rose from 0.98 to 1.61 (#442, open since 12-02) is made this week.
  The governance study found no record that you were told it rose;
  now you are.
- The ten small corrections the second look found (labels that still
  say "waits", two issues about pages that are gone, one ruling whose
  words describe a thing since half built) are made.
- The prototype's worktree (17 GB) is removed after you have sat.

**Look twice at these four.** Number 1 changes what the ruling "a
click is a command, with its words" lets the window show. Number 10
is about what counts as your word. Number 11's second half is a gate
check and a count of reviews, both yours by class. The driver's live
run talks to GGG: it is under your standing grant for a bounded run
on routes already contacted, and your word last night.

**Yours, and not this morning.** Six questions wait behind the seven,
one a day, in this order: do your two C++ rulings hold here (PoE2 6:
each app keeps its own facts; the game is derived from the realm);
may the tool ask GGG once for your PoE2 league list, a first contact
you would run (PoE2 4); who watches GGG's changelog for the stash day
(PoE2 8); delete the branch prepared for that day, which you said on
12-12 stays (PoE2 7); will you sit once at the PoE2 trade site (PoE2
5); and stops at a third review (governance 4), which I hold back
because its evidence is not counted: you changed the outcome in seven
of 21, ten were on the send path, and the note does not say how many
of the seven were off it.

## 4. Your seven decisions, in the order to ask

**1. When a new player signs in and clicks their league, may the
window save "all of this league" and download it to the end, with no
terminal?** This is the prototype; sit at it first. It unblocks the
most: the release's announcement, five more steps of the window, and
four rows of what a stranger hits first.

- *Yes, as the prototype does (recommended).* It is rebuilt on `main`
  as a step, with its review and a blind agent from an empty
  computer; the prototype itself is one agent's work, unreviewed.
  Buys: items in seconds, no terminal, no setting to learn. Costs:
  two rulings are reworded (the window may write this one setting;
  Update runs to its end). Sign in becomes leave for three look-ups.
  A 300-tab player gets about an hour's download they did not design
  and must leave the window open for it. "All" includes the pages of
  map and unique tabs, which you left out of your own download, until
  #635 lets a player leave kinds out. Your own setting is not
  touched: a league already named is not written over.
- *Ticks first, then a second click.* Nothing unchosen is downloaded.
  Every player judges tabs before seeing inside one, and most have
  nothing to decide.
- *A guide of three panels.* The time is said up front. It is a
  second interface, used once, to keep true.

Settles player 1, 2, 3, 4 and PoE2 2.

**2. `alpha.2`: when is it cut, and who hears?**

- *Cut when the two repairs are in, about day three; announce only if
  the first run is in it (recommended).* The cut does not wait: it
  tests what only a tag tests (the step that drafts a release has
  never run, and signing has never signed the window's program). If
  you say yes to decision 1 the first run may well be in by then, and
  one release serves both. If it is not, the cut is quiet and the
  announcement waits for the next. Cost: possibly two rounds of your
  first starts.
- *Wait for the first run, then cut and announce once.* One round of
  first starts and a good first impression. Cost: the wait has no
  end anyone feels; it has been 62 days and 4,039 commits.
- *Cut and announce now.* Strangers soonest. Cost: they report the
  terminal, which we know, and a PoE2 player meets the false answers.

Your first starts before publishing: Windows in full, with Sign in
and Update from the window, and the Mac's signed programs and logout.
Windows is half of `alpha.1`'s 29 downloads and has the least real
use. Settles governance 3, release 1 and 2.

**3. What is Acquisition for a Path of Exile 2 player this month?**
GGG gives a tool the character and no stash.

- *An honest gear viewer, and a character an agent can be handed
  (recommended).* Before sign-in the window says: worn gear and skill
  gems only, and why. The wrong answers are fixed first. The terminal
  and the agent's tools show a character as a character (class,
  level, each slot, each skill). No PoE2 window work beyond honesty
  this month. Buys: nothing false; a use no other tool of yours has.
  Costs: if PoE2 players are ten to one, most who open the window
  find little there.
- *The same, and the window brought up to the C++ app's for PoE2.*
  You expect months without a stash. Several steps, for people not
  yet heard from; your C++ app already has that window.
- *Hide PoE2 until stashes exist.* Gives up what works.

Settles player 8, PoE2 1 and 3; real 3 follows it.

**4. May words from your private mail with GGG's staff stay in a
public repository?** The file of facts about GGG marks twelve claims
as from that mail, "verbatim where quoted" and "not public", and it
has been public since July, in both repositories. Ask this before
anything is announced: an announcement brings readers.

- *Keep each fact, say it in your own words, and drop the quotations
  and who said them (recommended).* One small step in each
  repository. The old text stays in the history; rewriting history
  would break every cited commit and cannot recall five months.
- *Ask GGG.* Only they can say what they mind. It spends a contact,
  and you alone know the tone of that mail.
- *Leave it.* Costs nothing today.

With it, one sentence for someone who builds their own copy: the
registration is this project's, and a copy registers its own with GGG
under its own name. Settles governance 8.

**5. Shall the file every session loads become the 9.5 KB draft, and
change only on your word?** You chose the cut already; this is which
cut.

- *Yes, and only on your word (recommended).* 15 KB less in every
  session. The eighteen cross-cutting rulings move whole to a file a
  session is shown before it edits. Costs you a yes for each later
  change.
- *Yes, amended freely.* The form that grew from 15 to 24 KB.
- *Leave it.*

No session has yet worked under the draft. Settles governance 1.

**6. Off the code that sends to GGG, may a session take away a gate
stage, a rule about how the work runs, or a script that tests a check,
and tell you after?**

- *Yes (recommended).* A session moves or retires an existing stage
  and reports it; a new cap, or ending a whole kind of check, is still
  asked. A rule on no hazard may be withdrawn with its reason and one
  cold read asking what it held. The scripts that test the checks go,
  a tenth first, but for those guarding the choke point and the
  live-run rails: about 115 KB. Evidence: in four weeks of stage
  changes you never departed from a recommendation, and the wait cost
  twelve red days; the scripts turned twelve commits red, eleven by
  their own rot; 237 rulings entered and none was ever withdrawn.
  Cost: you learn after. One stage was once saved by a review in
  twenty minutes, which is why the cold read. Expect little to leave:
  the study predicts under three withdrawals in 60 days.
- *As now.* Every removal is asked.

Settles governance 5, 6 and 7.

**7. Where should a second look happen?**

- *A short page before you approve a run of work, twice, then judge
  it; a blind agent before a release and before you sit
  (recommended).* The page is the second look's parts 1 to 4 and 9,
  made by script in minutes. Its first draft was bent by a challenger
  in fourteen minutes, so each line says whether it comes from
  outside the sessions, and you walk its first part yourself at each
  release.
- *The page, and a blind agent at the close of every step that
  changes what a person meets, in place of a second review.* The
  governance study's form. The same promise was kept 0 times in 8.
- *As now:* you ask when you want to know. Under it the terminal step
  and the risen guard reached you by your own sitting.

Settles governance 2, second look 3 and 6.

## 5. A sitting, fifteen minutes

Nothing here sends to GGG.

1. **The first run, five minutes** (decisions 1 and 2). From
   `.claude/worktrees/agent-a6b170eef7ac3978c` in the main checkout:
   `python3 -I tools/mock_world.py run ~/first-run-world -- ./target/debug/acq-desktop`.
   Sign in, click a league, watch the tabs fill. Close the window
   while it downloads and open it again. Ask yourself whether you
   would show this to a stranger.
2. **PoE2 over your own items, four minutes** (decision 3, and the
   session's 5 to 7). From the main checkout:
   `env ACQ_PROVIDER=ggg ACQ_STORE_DIR=$HOME/.local/share/acq/store ACQ_NO_SPAWN=1 runs/overnight-2026-12-22/bin/acq-desktop`.
   Open a PoE2 league, pick any item category, read the Price column.
   Then Standard: type the name of a unique you know is in a unique
   tab.
3. **The mail, three minutes** (decision 4):
   `grep -n GGG-EMAIL docs/design/network-ground-truth.md`, and read
   two of the passages it finds.
4. **The governance, three minutes** (decisions 5 and 7):
   `git show origin/study/governance:audits/governance-2026-12/AGENTS-thin.md`
   for its length and what is gone, and parts 1 to 4 of
   `git show origin/study/secondlook:audits/secondlook-2026-12/PAGE.md`.

## 6. Three days, proposed

1. Today, waiting on nothing: #639; #640 with the tag check; the PoE2
   false answers (#641, #643, #644, #645) and the Price column
   (#642); the three wording fixes; the build queue's remainder.
2. Today, waiting on an idle machine: the driver's bounded live
   refresh.
3. Waiting on decision 1: the first run rebuilt on `main` from the
   prototype, with its review and a blind agent from an empty
   computer. Then the bar's one line, each tab's state on its row,
   "update now", Name first.
4. Waiting on decision 3: the sentence before sign-in and the
   README's line; the character at the terminal and for agents.
5. Waiting on decision 4: the facts file's twelve claims reworded, in
   both repositories, before step 8.
6. Waiting on decision 5: the thin entry file lands.
7. Waiting on decision 6: a tenth of the test scripts deleted, and
   what that showed.
8. Day three, waiting on decision 2 and both gates green: the
   version, the notes, your tag, your approval of signing, your first
   starts, publish.
9. After: the six questions that wait, one a day, and #635.

## 7. What nobody checked

- **The prototype.** That its gate was green is its builder's own
  report. No review and no blind agent has seen it. I started its
  window program in an empty mock world and it served its address;
  I did not see its page.
- **Fast and right at real size.** One study, one machine, the page
  driven headless and never the app window. Of 61 recounts 14
  differed; six were opened and explained, eight are expected to be.
- **The PoE2 faults.** From eight characters at level 33 or below.
  The wrong damage is one reader's arithmetic on 2 weapons. "GGG
  documents a PoE2 league list" rests on a C++ session's reading of
  12-13: nobody fetched GGG's pages last night.
- **Ten to one** is your estimate, and nobody has measured who asks
  for PoE2 here: the forum and Discord were not read.
- **"Decided once."** Ten cases chosen by judgment, proposed by a
  challenger and never attacked in turn. Every reader classified
  alone. The thin entry file has guided no session. The 115 KB is an
  estimate, and this project's estimates of what can go have run two
  to nine times high.
- **The second look.** 62 of its 74 "has not come" verdicts had one
  reader.
- **The release.** The update rehearsal ran on Linux in a mock world:
  no real keyring, no Windows, no Mac, no large store. The drafting
  step and the window's signing have never run. The quoted commands
  in the notes were not tried in an old Windows shell.
- **The player study.** Never walked: GGG's real sign-in page from
  the window. That PoE2 prices live in merchant tabs is from the
  writer's own knowledge.
- **A refusal from GGG.** In 6,399 journaled requests there has been
  no 429 and no block, so everything the daemon does after either has
  met only the mock.
- **This page.** I read no store and ran nothing but that one start.
  The sort of 36 questions is one reader's.
