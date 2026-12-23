# One morning from six notes

For the owner, 2026-12-23, through the session that runs the project.
Branch `study/morning`. Six studies ended last night, each with its own
list for you: 36 questions. Sorted here: seven decisions for you this morning, which settle
eighteen of them; five the session takes and reports, so you can
strike any; and twelve of yours that wait their turn, one at a time
(one question is split between the last two). Sources are named
as *player 3*, *governance 5*, *PoE2 2*, *real 1*, *second look 4*,
*release 1*: the numbered decisions at the foot of each note
(`audits/<name>-2026-12/NOTE.md` on `origin/study/<name>`).

This is the long text; the page you read is cut from it.

## 1. The picture

Yesterday nobody had seen this tool from an empty computer, over a
large real collection on today's build, or in a Path of Exile 2 league,
and it had gone 62 days without a release. This morning:

- Your real collection is on this computer: 21,292 PoE1 items (20,724
  of them in Standard) and 156 PoE2 items, from about 400 requests
  (one study counts 400, another 402), every one answered 200 or 204.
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
  `alpha.1` opens under today's build, with one fault (#639) and no
  way back to `alpha.1` afterwards.
- GGG's new veiled format reads correctly on 13 real items.
- A study of the governance found the rules are not running away, the
  checks and their test scripts did outgrow the product, and a decided
  thing is rarely weighed a second time unless you do it (collision 10
  below).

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
   reviewed step. That price is my estimate and no note's: the
   prototype is unreviewed, and a step that adds a capability has
   taken 12.9 commits here.
2. **What "everything" is.** The player study recommends that a
   league's click downloads every tab and the pages of map and unique
   tabs. Hours earlier you left those out of your own download so it
   would not take hours, and the real-store study found what that
   costs: a search for a unique says nothing of 30 unique tabs never
   opened. The player study's recommendation also rests on a control
   to leave out remove-only tabs, which are 289 of your Standard's 354
   and which the saved setting cannot express today.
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

9. **How far the quality guard rose.** Serious findings at a step's
   first review were 0.98. The governance study reads 2.05 from 12-07
   (1.74 without the limiter's rewrite); the second look reads 1.61
   over a longer stretch. Both say the read that would explain it
   (#442) has not been made, and the governance study found no record
   that you were told.
10. **"Decided once", and its own counter-cases.** The governance
    study's framing is that nothing weighs a decided thing again but
    you. The second look tried to confirm it and withdrew two of its
    own claims: a look on 12-15 put three issues on the road that day
    and all were closed in a day, and twelve "Not doing" lines have
    left since 10-21. What stood: a look that ends in a place on the
    road has its effect, and one that ends in a comment does not.
11. **Does damage work in PoE2?** The real-store study lists physical
    and elemental damage among the filters that work there. The PoE2
    study finds damage per second wrong on 2 of 4 weapons. No step
    should hide or keep a PoE2 filter on either list alone.
12. **The thin entry file keeps the sentence collision 7 disputes.**

## 3. What the session decides and reports

Each is an operating choice: the order of work, the words of an
answer, how a step runs. Strike any.

1. *Player 9.* The window opens in the only league, or on a chooser
   over several. It remembers nothing.
2. *Real 1.* One quiet line over the list when tabs of the league are
   not downloaded: "46 tabs of this league are not downloaded."
3. *Real 2.* The Price column holds a price or nothing (#642).
4. *Second look 1.* The three fixes to words a blocked or waiting
   player reads (#518, #519, #521), which you chose on 12-12, go on
   the road now. The two buttons on the card (#30, #324) go with the
   card's work.
5. *Second look 2.* A session that records your answer about a parked
   item gives the item a place on the road in the same turn, or tells
   you it has none. No scan on a schedule.
6. *Second look 5, its first half.* The pricing reference copy is
   retired, by a commit that names what holds its property now.

And, from no numbered question:

- The road's head: #639 and #640 (with a check that a tag matches the
  version), then the PoE2 false answers as plain faults (#641, #643,
  #644, #645): each says "could not tell" where it could not. The one
  design that would cure them together waits on you (PoE2 6, below).
- Three small faults a player could meet, whose "next step that
  touches it" came and went, get places on the road: #290, #367, #431.
- Before the cut, the live driver runs one bounded refresh and its
  verifier judges it, as #477's own table asks. Last night's download
  is evidence, and is not that run.
- The read of why the guard rose (#442, open since 12-02) is made this
  week.
- The second look's bookkeeping is done: labels that still say
  "waits", two issues about pages that are gone, one ruling whose
  words describe a thing since half built.
- The prototype's worktree (17 GB) is removed after you have sat.

**Look twice at one.** The driver's run talks to GGG. It is under your
standing grant for a bounded run on routes already contacted, and
your word last night.

**Yours, and not this morning.** Thirteen wait behind the seven, one
at a time, none holding the three days' work but the first:

1. *PoE2 6.* Do your two C++ rulings hold here: each app keeps its own
   list of facts about GGG, and the game is derived from the realm?
   The PoE2 faults' one design waits on the second.
2. *Second look 6.* A blind agent after each step, before a release
   and before you sit, or never (collision 3).
3. *Player 5.* May the bar say an update in one line, details a click
   away? It rewords "a click is a command, with its words".
4. *Governance 5.* May a session move or retire a gate stage and
   report it? In four weeks you never departed from a recommendation,
   and waiting cost twelve red days.
5. *Governance 6.* The scripts that test the checks. You kept them on
   10-30, with a reason, against a proposal to remove them. Since
   then: twelve red commits, eleven by their own rot.
6. *Governance 7.* May a rule about how the work runs be withdrawn
   with no holder? You ruled on 12-22 that a wording test may not.
7. *Governance 4.* Stops at a third review. Not counted yet: of the
   seven of 21 whose outcome you changed, how many were off the send
   path.
8. *Second look 4.* Does your own play count as "a user's report"?
9. *Second look 5, its second half.* The check that would count
   reviews met its "until"; decline it again, or build it.
10. *PoE2 4.* One request for your PoE2 league list, a first contact
    you would run.
11. *PoE2 8.* Who watches GGG's changelog for the stash day.
12. *PoE2 7.* The branch prepared for that day, which you said on
    12-12 stays.
13. *PoE2 5.* A sitting at the PoE2 trade site.

And one from no list: #503 waits on your ruling on a field of the
protocol, and has never been asked.

## 4. Your seven decisions, in the order to ask

**1. When a new player signs in and clicks their league, may the
window save that league and download it to the end, with no
terminal?** This is the prototype; sit at it first. It unblocks the
most: the announcement, five more steps of the window, and four rows
of what a stranger hits first.

- *Yes, as the prototype does (recommended).* It is rebuilt on `main`
  as a step, with its review and a blind agent from an empty
  computer; the prototype is one agent's work, unreviewed. Buys:
  items in seconds, no terminal, no setting to learn. Costs: two
  rulings are reworded (the window may write this one setting; Update
  runs to its end, not one round). Signing in becomes leave for three
  look-ups: leagues, PoE1 characters, PoE2 characters. A long
  download needs its window left open. Your own setting is not
  touched: a league already named is not written over.
- *Ticks first, then a second click.* Nothing unchosen is downloaded.
  Every player judges tabs before seeing inside one, and most have
  nothing to decide.
- *A guide of three panels.* The time is said up front. It is a
  second interface, used once, to keep true.

Settles player 1, 3, 4 and PoE2 2.

**2. What does that click keep?** Your Standard has 354 tabs: 289
remove-only, 46 map or unique tabs whose pages cost a request each.

- *Every tab and its pages, a tab bought later included, each read
  again when a day old; the control to leave kinds out is the next
  step, and the announcement waits for it (recommended).* It is the
  only one that can be built today: the saved setting holds no
  exceptions until #635, which you asked for. A new player has none
  of the costly tabs. An old account gets hours of download it can
  stop but not shape, which is what you declined for yourself last
  night. The player study recommends this only together with the
  control.
- *No map or unique pages,* as you chose. Faster. Waits on #635, and
  a unique is then not found unless the window says what is not
  downloaded (the session's number 2).
- *No remove-only tabs.* Much faster. Waits on #635; old valuables
  sit there.

Settles player 2, 6, 7.

**3. `alpha.2`: when is it cut, and who hears?** Going back to
`alpha.1` after it is not possible, and the notes will say so.

- *Cut when the two repairs are in, about day three; announce only if
  the first run is in it (recommended).* A tag tests what nothing
  else does: the step that drafts a release has never run, and
  signing has never signed the window's program. Whether the first
  run is in by then is my hope and no note's finding. If not, the cut
  is quiet and the announcement waits, at the cost of a second round
  of your first starts.
- *Wait for the first run, then cut and announce once.* One round of
  first starts and a good first impression. The wait has no end
  anyone feels: 62 days and 4,039 commits so far.
- *Cut and announce now.* Strangers soonest. They report the
  terminal, which we know, and a PoE2 player meets the false answers.

Your first starts before publishing: Windows in full, with Sign in
and Update from the window, and the Mac's signed programs and logout.
Windows is half of `alpha.1`'s 29 downloads and has the least real
use. Settles governance 3, release 1 and 2.

**4. What is Acquisition for a Path of Exile 2 player this month?**
GGG gives a tool the character and no stash.

- *An honest gear viewer, and a character an agent can be handed
  (recommended).* Before sign-in the window says: worn gear and skill
  gems only, and why. The wrong answers are fixed first. The terminal
  and the agent's tools show a character as a character. In the
  window, PoE2 gets "could not tell" and nothing more this month.
  Costs: if PoE2 players are ten to one, most who open the window
  find little there.
- *The same, and the window made PoE2's:* the game named, its own
  form with only the filters that work, the character shown. You
  expect months without a stash. Several steps, for people not yet
  heard from; your C++ app has that window.
- *Hide PoE2 until stashes exist.* Gives up what works.

Settles player 8, PoE2 1 and 3, and real 3.

**5. May words from your private mail with GGG's staff stay in a
public repository?** The file of facts about GGG marks eleven claims
as from that mail, "verbatim where quoted" and "not public", in both
repositories. The governance study asked and recommended nothing; the
options are mine. Ask this before anything is announced.

- *Keep each fact, say it in your own words, and drop the quotations
  and who said them (recommended).* One small step in each
  repository. The old text stays in the history.
- *Ask GGG.* Only they can say what they mind. It spends a contact,
  and you alone know the tone of that mail.
- *Leave it.*

With it, one sentence for someone who builds their own copy: the
registration is this project's, and a copy registers its own.
Settles governance 8.

**6. Shall the file every session loads become the 9.5 KB draft, and
change only on your word?** You chose the cut already; this is which.

- *Yes, and only on your word (recommended).* 15 KB less at every
  session's start, of which 8.5 KB moves to a read before an edit.
  Costs you a yes for each later change. The draft keeps the sentence
  that the C++ app copies our facts, which waits on PoE2 6.
- *Yes, amended freely.* The form that grew from 15 to 24 KB.
- *Leave it.*

No session has yet worked under the draft. Settles governance 1.

**7. Before you approve a run of work, do you want one page of
numbers first?**

- *A short one made by script, twice, then judge it (recommended).*
  A new player's distance, GGG's answers, days since a release, what
  you chose and is not built. A challenger bent its first draft in
  fourteen minutes, so each line says whether it comes from outside
  the sessions, and you walk its first part yourself at a release.
- *Last night's whole page each time.* Ten readers' work.
- *None:* you ask when you want to know. Under it the terminal step
  reached you by your own sitting, and the risen guard by a study.

Settles governance 2 and second look 3.

## 5. A sitting, fifteen minutes

Nothing here sends to GGG.

1. **The first run, five minutes** (decisions 1, 2 and 3). From
   `.claude/worktrees/agent-a6b170eef7ac3978c` in the main checkout:
   `python3 -I tools/mock_world.py run ~/first-run-world -- ./target/debug/acq-desktop`.
   Sign in, click a league, watch the tabs fill. Close the window
   while it downloads and open it again. Ask yourself whether you
   would show this to a stranger.
2. **PoE2 over your own items, four minutes** (decision 4, and the
   session's 2 and 3). From the main checkout:
   `env ACQ_PROVIDER=ggg ACQ_STORE_DIR=$HOME/.local/share/acq/store ACQ_NO_SPAWN=1 runs/overnight-2026-12-22/bin/acq-desktop`.
   Open a PoE2 league, pick any item category, read the Price column.
   Then Standard: type the name of a unique you know is in a unique
   tab.
3. **The mail, three minutes** (decision 5):
   `grep -n GGG-EMAIL docs/design/network-ground-truth.md`, and read
   two of the passages it finds.
4. **The governance, three minutes** (decisions 6 and 7):
   `git show origin/study/governance:audits/governance-2026-12/AGENTS-thin.md`
   for its length and what is gone, and parts 1 to 4 of
   `git show origin/study/secondlook:audits/secondlook-2026-12/PAGE.md`.

## 6. Three days, proposed

1. Today, waiting on nothing: #639; #640 with the tag check; the PoE2
   false answers (#641, #643, #644, #645) and the Price column
   (#642); the three wording fixes; the build queue's remainder.
2. Today, waiting on an idle machine: the driver's bounded live
   refresh.
3. Waiting on decisions 1 and 2: the first run rebuilt on `main` from
   the prototype, with its review and a blind agent from an empty
   computer. Then #635 and the control to leave kinds out; each
   tab's state on its row; "update now".
4. Waiting on decision 4: the sentence before sign-in and the
   README's line; the character at the terminal and for agents.
5. Waiting on decision 5: the facts file's eleven claims reworded, in
   both repositories, before step 7.
6. Waiting on decision 6: the thin entry file lands.
7. Day three, waiting on decision 3 and both gates green: the
   version, the notes, your tag, your approval of signing, your first
   starts, publish.
8. After: the thirteen that wait, one a day, PoE2 6 first.

## 7. What nobody checked

- **The prototype.** That its gate was green is its builder's own
  report. No review and no blind agent has seen it. I started its
  window program in an empty mock world and it served its address;
  I did not see its page. That it can land in a day or two is
  my estimate.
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
  The sort of 36 questions is one reader's, challenged once.
- **The mail.** Whether the repositories were public from July, and
  what GGG's staff would mind: nobody asked.

## What the challenge changed

One Opus challenger read the six notes and the first draft
(`07c006dcc`). It found every source question sorted, and these
faults, each answered above:

- *Handed to the session, and yours.* Player 5, 6 and 7, second look
  4, the second half of second look 5, and the PoE2 faults' one
  design (half of PoE2 6) went back to you. Real 3 moved under
  decision 4. #503, a question about the protocol never asked, was
  in no list.
- *Collisions smoothed.* The guard's two figures (2.05 and 1.61); the
  second look's counter-cases to "decided once"; whether damage works
  in PoE2; the entry-file draft keeping a disputed sentence. All four
  are now collisions 9 to 12.
- *Not carried by the notes.* One decision bundled three removals and
  hid that two reverse your words of 10-30 and 12-22: it is now three
  questions that wait, each with that fact. "Everything" had lost the
  player study's alternatives and its condition: it is decision 2.
  "One yes and one reviewed step" and the mail's options are marked
  as mine. "The guard reached you by your own sitting" was false.
- *Figures.* 21,292 PoE1 items, not 20,724; eleven claims from the
  mail, not twelve; 400 or 402 requests; no way back to `alpha.1`.

