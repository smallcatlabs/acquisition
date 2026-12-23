# The desktop window for a new player: the long note

2026-12-22, for the owner. This is the uncut text; `NOTE.md` is cut
from it and names what each cut lost. Nothing here is built from until
you have read it.

Seen with the binaries kept at `1149a1881`, in mock worlds of the
study's own. The pictures are in `shots/` with their visible text; the
two readers' counts are in `readers/`.

## The answer in short

A new player cannot get from an empty computer to their first item
without a terminal, and the window does not tell them so in words they
can act on. The window's own text asks them to hold 23 of the tool's
ideas before the first item shows. The design below asks for none: the
player signs in, clicks their league, and their stash fills in from the
top while they watch. Everything else (which tabs, in what order, how
often) is offered later, on the same list, when the player has a reason
to care.

One fact decides most of the design. GGG lets Acquisition read 30 stash
tabs every five minutes for one account (15 of them in the first ten
seconds; ground truth N23's table, `stash-request-limit`,
`15:10:60, 30:300:300`). A player with 4 tabs, or 30, has everything in
about twenty seconds. A player with 300 waits about fifty minutes,
whatever the window looks like. Tonight's real download showed the same
pace: 49 requests took five minutes. So the first-run question is not
"which tabs?" It is "what is on screen in the first twenty seconds, and
in what order does the rest arrive?"

## 1. What a new player meets today

**Nothing on the computer.** One button and one sentence, which is a
folder's path and the word "provider".

![](shots/01-nothing-on-the-computer.png)

**Sign in.** The player's browser opens GGG's page; they approve. The
window comes back with its whole form, an empty league chooser, and a
76-word paragraph. The paragraph is the only way on. It names the
store, a "league of items", the sync policy, a refresh, a terminal and
a command. Update is clickable and answers "Update refreshes the league
the window stands in: choose a league first"; the chooser offers no
league.

![](shots/03-signed-in-nothing-fetched.png)

**The terminal.** The command the paragraph gives only shows the
setting. Its answer gives a second command, which writes one:

```
acq policy set --account NewPlayer --if-revision 0 '{"version":3,"realms":{"pc":{"leagues":{"Standard":{"tabs":"all","characters":"all","max_age_seconds":3600}}}}}'
```

It names Standard. A player in the current league has to edit that line
by hand. Its answer gives a third command (a preview), whose answer
gives a fourth, `acq refresh --apply`. That one downloads the list of
tabs and nothing in them. During all of this the window still shows the
same paragraph, even after the setting is written. Only when the fourth
command ends does the league appear in the window's chooser.

**Back in the window.** The player picks the league. Their tabs are
listed, every one with 0, under a red "No item matches this search."

![](shots/04-league-chosen-nothing-downloaded.png)

They click Update. Thirty items arrive, and five lines of report. The
last says "left: 7 requests more are planned now (what this apply
revealed, such as a map or unique tab's substashes, what it left
undone, or what went stale since)". That sentence means "click Update
again". A second click brings the rest.

![](shots/06-update-round-done-more-left.png)

**The count, from empty to every item.**

| | Today | In the design below |
| --- | --- | --- |
| Times the player leaves the window | 1, for 3 commands at least (4 as printed) | 0 (the browser's sign-in page apart) |
| Things typed | about 150 characters of settings, edited by hand for any league but Standard | none |
| Rounds of updating | 3: one at the terminal, two clicks | 1 click (the league) |
| Tool-only ideas met on the way | 23 (21 with a working keyring) | 0 needed |
| Words on the dead-end screen | 141 | not counted: the wording is later work |

**Later states.**

- *Waiting.* A big update waits on GGG's limit. The window says "job 42
  (00000000-0000-4000-8000-3f214e599881): 6/18 done, 12 waiting, next
  in ~295s (stash waits)". It never says that GGG sets the pace, or
  that the player can keep searching what has arrived.
  ![](shots/11-update-waiting.png)
- *Stopped.* "job 42 was cancelled", and three more lines that stay
  under the bar until the next Update.
- *Signed out.* A sign-in does not last for ever (how long GGG keeps
  one alive is not recorded here). When it has lapsed, Update answers
  in red under the old report: `account "00000000-…": not logged in —
  click Sign in`. The account is named by an id the player has never
  seen. A player who returns after a break will meet this as an
  ordinary state, not a fault.
  ![](shots/13-update-no-session.png)
- *Opening again.* Every start opens on "Choose a league", with one
  league to choose where the player has only one.
- *Two accounts.* Every start opens on Sign in, with a sentence about
  forgetting an account from a terminal.
- *Signed in as another account.* "This window still shows the account
  named in its bar." Clear enough; the way out is to close the window.

**What works already.** Once items are there, the window is fast and
the three panes make sense on sight: the form, the stash as a list, the
item. Typing in Name narrows the list as you type. A tab opens with a
click and an item's card looks like the game's.

![](shots/08-tab-open-item-picked.png)

**Not walked.** GGG's real sign-in page (no login to GGG); the window
in its own app window (every capture is under `--no-window`); the
daemon dying under a refresh (#588 describes it); and the window over
your own store. That last was allowed by the brief and refused by this
session's permission check, so the large-account facts here come from
the terminal's offline reads of your store (354 tabs in Standard, 16
leagues listed) and from the 2026-12-01 seat's report, not from a
picture.

## 2. The concepts

The reader counted 117 distinct ideas across the window, its help and
the README's section (`readers/CONCEPTS.md`): 51 the tool's own, 33
general computing, 18 from the game, 15 from the trade site. The
filter labels are counted apart: 93 are the trade site's own, 7 are
the window's.

| The tool's word | What a player would call it | Known from |
| --- | --- | --- |
| account, Sign in | my account, sign in | the game, any site |
| league | league | the game |
| "(pc)", realm | PC / Xbox / PlayStation; for `poe2`, "Path of Exile 2", a game and not a platform | the game (the word "realm": nowhere) |
| tab, folder, "(Remove-only)" | stash tab, folder, remove-only tab | the game |
| character | character | the game |
| the form's groups, min and max, Any, stat groups, Weighted Sum | the same | the trade site |
| Name | the item's name; on the site it is the box at the top | the trade site |
| Price | the price I put on it | the game and the site |
| store, "holds", "facts", "on disk" | what has been downloaded to this computer | nowhere |
| sync policy, "names", "keep", "covered entry" | which leagues and tabs I want kept up to date | nowhere |
| Update, refresh, apply, fetch | update (one word for one act) | "update" from any app; the other three nowhere |
| job, request, response, plan, "planned", "revealed" | (nothing: a player needs none of them) | nowhere |
| fresh, stale, "under 1h", `max_age_seconds` | how old; "updated 5 minutes ago" | nowhere as words; the idea is plain |
| "next in ~295s (stash waits)" | waiting: GGG limits how fast tabs can be read | nowhere; players do know "rate limit" from the trade site |
| substash | a page of a map or unique tab | the game shows it; the word is nowhere |
| location, place | a tab or a character | nowhere |
| daemon, provider, keyring, revision, the uuid | (nothing) | nowhere |
| Query, and the line in the footer | advanced search | nowhere |
| "not run", "not read", "not known here" | this filter does nothing here | nowhere |
| By Tab / By Item | grouped by stash tab / one list | the old app only |
| Search 1, ×, + | a search tab, as in a browser | any browser |
| "the league the window stands in" | the league I chose | nowhere |

Three words collide with something a player already knows. "Store" is
the game's shop. "Listed" on the trade site means for sale. "Tab" is a
stash tab in the list and a search tab in the bar (the bar never writes
the word, which helps).

**The smallest set a player must hold.** Today, to reach their items:
account, league, store, sync policy, the settings line (version, realm,
"pc", tabs, characters, max age, revision), terminal, refresh, plan,
apply, and that Update is clicked until a sentence stops asking. In the
design: account, league, stash tab, Update. All four come from the
game.

**The vocabulary I would hand to the wording work.** One word for one
thing, each already a player's: *sign in*; *league*; *stash tab*;
*character*; *update* (the only verb for bringing items up to date, for
the button, the progress and the report); *updated 5 minutes ago* and
*not updated yet* (a tab's state); *waiting* (queued behind GGG's
limit); *stop*; *search*; *advanced search* (the Query box); *kept up
to date* and *not kept* (the ticks); *on this computer* (where the
store must be named at all); *details* (the door to the terminal's
sentences).

## 3. The first run without a terminal

Three shapes that really differ. For each: what the player learns,
what the window must be able to save (it saves nothing today, and its
first save is yours to rule, C168), and what happens to 4 tabs and to
300.

### A. Pick a league, and that is all

After sign-in the window asks GGG for the account's leagues and
characters (two small requests) and shows the leagues, the ones with
the player's characters first. The player clicks one. The window saves
"this league: every stash tab and every character", and updates until
nothing is left, the front tabs first.

- *Learns:* nothing new. League is the game's word.
- *Saves:* one line a league, "all of it".
- *4 tabs:* done in about ten seconds, with no decision.
- *300 tabs:* 30 tabs in twenty seconds, then an hour's trickle the
  player did not choose and cannot steer. Remove-only tabs and the
  pages of map and unique tabs come too; you left the last out of your
  own download tonight.
- *Costs:* the hour is spent whether the player wanted those tabs or
  not, though the limit paces it and it happens once.

### B. Tick your tabs, as the stash shows them

After the league, the window downloads the list of tabs (one request)
and shows it with ticks, in the stash's order with its folders. Nothing
downloads until the player presses a button.

- *Learns:* "kept tabs", one new idea, on a list they recognise.
- *Saves:* a league with a list of tabs. A list goes stale: a tab
  bought next week is not on it, so the window needs a rule for new
  tabs.
- *4 tabs:* one more screen and one more decision before the first
  item, for nothing.
- *300 tabs:* 300 names to judge before seeing anything in them. It
  needs "all", "none" and "by kind" to be bearable. It is honest about
  the time before the player commits ("291 tabs, about 50 minutes").
- *Costs:* the decision comes first, when the player knows least.

### C. A short guided start

Three panels in a row: sign in; choose a league; "everything (about N
minutes)" or "let me choose"; then progress.

- *Learns:* the order of things, said outright.
- *Saves:* what A or B saves.
- *4 tabs:* three clicks of ceremony for ten seconds of work.
- *300 tabs:* gets the time estimate before starting, the one thing A
  lacks.
- *Costs:* a second interface that is used once. Adding a second
  league next month needs another door, or the guide again. Its panels
  must be kept true as the window changes. New users click through
  guides without reading them.

### The recommendation: A, on a list that becomes B

Take A's default, put B's ticks on the ordinary stash list and not
before it, and take from C only its time estimate.

1. **Sign in.** One button. Before the click the window says that the
   browser will open GGG's page.
2. **Leagues, as things to click.** Each with what the player has
   there: "Covens: 3 characters". Leagues with nothing of theirs sit
   folded under "more leagues". (Your store lists 16 leagues; 2 hold
   stash tabs.) A player recognises their league by their characters,
   which is recognition and not recall.
3. **The click starts it.** The tab list appears at once, in the
   stash's order, every tab marked *not updated yet*. Items fill in
   from the top. The bar holds one line: how many tabs are done, when
   the next batch comes, about how long is left, and that GGG sets the
   pace. The player can search what has arrived.
4. **Control arrives when it is wanted.** While a 300-tab player
   waits, each waiting tab offers "update this one next" (#13's wish),
   and each tab or folder has a tick for *kept up to date*. One control
   unticks every remove-only tab. A 4-tab player never sees a reason
   to touch any of it.

So the first run is not a mode. It is the daily screen with empty tabs
on it, and the list of tabs is also the view of the queue. The words
"sync policy" never appear; the window says what is kept.

- *Learns:* nothing before the first item; "kept up to date" when they
  first untick something.
- *Saves:* the league's line at the click; a tick changes it.
- *4 tabs:* sign in, one click, ten seconds.
- *300 tabs:* sign in, one click, the front 30 tabs in twenty seconds,
  and the means to steer the other fifty minutes while they pass.

## 4. Daily use

**Update.** One click should mean "bring this league up to date", to
the end. Today it is one round, and a sentence about substashes asks
for the next.

**What the bar needs to say:** whose items; which league; how old they
are ("updated 3 hours ago"); Update. During an update, one line: tabs
done of tabs to do, when the next batch comes, Stop. After it, one line
of what changed, which then gives way to the age.

**What the bar can stop saying:** job numbers and the account's id;
"applying 9 requests as job 5"; "responses recorded"; "facts: stash
listed 27s before the plan"; "skipped 15 tabs: 14 fresh, 1 folder —
container only"; the whole report once it is read (it stays today until
the next Update); Sign in while signed in (it belongs with the
account's name, and comes forward only when the sign-in has lapsed);
"choose a league first" after a league is chosen. The terminal's
sentences are worth keeping one click away, under *details*, for you
and for an agent reading over a player's shoulder.

**The big account's daily problem.** With 300 tabs, "update everything
older than an hour" (the setting the terminal suggests) is fifty
minutes at every click. Nothing recorded here says GGG's list of tabs
tells which tabs changed, so the window cannot find the changed ones
by itself. A big account needs two things: a default that does not
re-read 300 tabs a day old or less, and a way to say "this tab, now".

**#13: one tab first.** The smallest honest form is on the tab's row:
*update now*. It is one request, it runs today as `acq refresh --tabs`,
and it needs no view of the queue. While a long update runs, the same
control on a waiting tab means "next": the daemon can already move one
waiting request ahead (`acq set-priority`; what it cannot move is a
whole update, the 2026-12-15 finding on #13). So the list of tabs,
each saying *waiting* or *updated*, with that one control, is the
queue view a player needs. I expect #13 closes there, and
`set-priority` has its consumer (#397).

**Find.** The form is the trade site's, and that is right. Four habits
of the site are bent where a new player will feel it:

- The first box is Tab, and Name is second. On the site the item's
  name is the box at the top. A player types "tabula" into the first
  box and gets "No item matches this search."
- Every group starts folded and nothing tells a new player which to
  open. The site's own filter list marks every group folded but its
  type group (the reader's inference from that list).
- A list with nothing downloaded says "No item matches this search" in
  red. The truth is "nothing here has been updated yet".
- The Query box says nothing about itself until it refuses something
  (#426).

Results as you type are better than the site's Search button, and you
asked for them. Items as rows under tabs with one card at the side is
not the site's column of cards, but it is the stash, and "a stash tab
is a thing I browse" (your words) is the right model for where things
are. The site is the model for *finding*. The game's stash is the
model for *where*. The card's missing pieces (#424), its price (#431)
and its two buttons (#30, #324) are the rest of the gap, already on
your list.

**Read an item.** Works. The card stays on the last pick when a search
no longer finds it, which reads as a result until you notice.

## 5. Path of Exile 2

What the tool can honestly do for a PoE2 player today: show what their
characters are wearing, with their jewels and skill gems, and search
that. No stash tab, because GGG offers none for PoE2. No backpack
either: a PoE2 character comes without its inventory (N43). No list of
leagues, so a league exists for the tool only where a character is in
it. Tonight's real download brought 156 items across two PoE2
leagues.

That is a gear viewer. It is not the thing a player opens Acquisition
for, which is their stash. If PoE2's players are ten to one, most
people who open the window will meet this, so it has to be said before
they spend a sign-in on it.

**What a PoE2 player should see.** On the first screen, before
sign-in, one plain line: for Path of Exile 2, GGG does not offer stash
tabs to tools yet, so Acquisition shows your characters' gear only.
After sign-in, PoE2 as a game beside PoE1 and never as "(poe2)" after
a league's name. In a PoE2 league, the same line where the stash tabs
would be, in place of an empty list. A form that shows only what works
there: today the whole PoE1 form is drawn, Heist and Sanctum included,
and choosing an item category finds nothing with no reason given (the
reader's inference from the code; no one has seen the window in a PoE2
league).

**What must not assume PoE1's shape.**

- "A league is stash tabs and characters." In PoE2 it is characters.
  The first-run line and the progress line must be right for a league
  with no tabs.
- "The leagues come from GGG's list." For PoE2 they come from the
  characters.
- "The form is the PoE1 trade site's." The PoE2 site has its own,
  smaller form, which nobody here has read.
- "A realm is a platform." To a player PoE2 is another game. The
  chooser should ask game first, then league.
- "Prices live in a tab's name or an item's note." From my own
  knowledge, unchecked here: PoE2 prices are set in the game's own
  merchant tabs, so the pricing half of Acquisition may have no PoE2
  form at all. Also from my own knowledge: the PoE2 trade site keeps
  the same family of layout (name box, type and requirement filters,
  stat groups) with fewer groups, so the form's shape should carry
  over when someone reads that site.

## 6. The steps I would build, in order

Each is small enough for one brief. What it needs ruled first is in
brackets.

1. **A command that keeps a league.** At the terminal and for an
   agent: "keep this league: all of it", which writes the setting
   without the player composing it. No window change. [Its default:
   what "all" takes in. Decision 2.]
2. **A command that updates to the end.** The loop the terminal's help
   describes ("plan and apply until the plan says nothing to do") as
   one act, with Stop. [Decision 3.]
3. **The window shows the account's leagues.** After sign-in it looks
   up the leagues and the characters, and the chooser offers a league
   the computer holds nothing of yet, with what the player has there.
   [That a sign-in is leave to look these up. Decision 4.]
4. **A league's click keeps it and starts the update.** The window's
   first save. [C168's ruling for the window: decision 1 is that
   ruling. Steps 1 and 2 are what the click is.]
5. **One line in the bar.** Progress, pace and age in the vocabulary
   of section 2; the terminal's sentences under *details*. [That the
   window may say a refresh in fewer words than the terminal does.
   Decision 5.]
6. **Each tab's row says its state.** Updated when, not updated yet,
   waiting, not kept. And "No item matches" gives way to "not updated
   yet" where that is the truth. [Nothing.]
7. **Update now, on a tab's row.** #13's wish: `acq refresh --tabs`
   for a tab at rest, `acq set-priority` for one that is waiting.
   [Nothing; it would close #13 and settle #397.]
8. **Ticks on tabs and folders.** Kept and not kept, with one control
   for remove-only tabs. [How a new tab is treated, and the daily
   default for a big account. Decisions 6 and 7.]
9. **Name first, the type group open.** Small, and can go at any time.
   [Nothing, unless you hold the form's order as C209's.]
10. **The PoE2 lines.** The sentence before sign-in, the game before
    the league, the form's groups that do nothing left out. [Decision
    8.]
11. **Open where it makes sense.** In the only league when there is
    one. [Decision 9 for the case of several.]

Steps 1 to 4 are the first run. After them a new player reaches their
items without a terminal. Steps 5 to 8 are daily use. The order inside
each group can change; the groups should not swap.

## 7. Your decisions, in the order I would ask them

**1. When a new player clicks their league, does the download start at
once?** The player has just signed in and has nothing on screen.
- *Start at once, everything, front tabs first* (recommended). First
  items in seconds for everyone. A 300-tab player gets an hour's
  download they can stop or steer but did not design.
- *Show the tabs with ticks and wait for a second click.* Nothing is
  downloaded that was not chosen. Every player meets a decision before
  their first item, and most have nothing to decide.
- *A guided start of three panels.* Says the order outright and gives
  the time first. A second interface to keep true, used once.

**2. What does "everything" take in?** A big, old account has many
remove-only tabs, and map and unique tabs have pages that cost a
request each (your Standard: 354 tabs, 46 of them map or unique).
- *Every tab and its pages* (recommended, with the remove-only control
  in step 8). Nothing is missing when the player searches, and a new
  player has none of these anyway.
- *Every tab, but no map or unique pages*, as you chose tonight.
  Faster for an old account; a search for a unique then finds nothing
  and cannot say why.
- *No remove-only tabs.* Much faster for an old account; those tabs
  are where old valuables sit.

**3. Does one click on Update run to the end?** Today it runs one
round and a sentence asks for the next.
- *To the end* (recommended). One click, one meaning. It needs the
  same act at the terminal (step 2), so the window still does nothing
  a command does not.
- *One round, with a plain "click again".* No new command. A new
  player still has to learn that Update is pressed until it stops
  asking.

**4. Is signing in leave to look up the player's leagues and
characters?** Two small requests, sent when the sign-in completes.
- *Yes* (recommended). The window can then show leagues to click.
- *No, the player presses a second button to look them up.* The
  window still sends nothing the player did not ask for by name; it
  costs one more click that has only one possible answer.

**5. May the bar say an update in one line, with the terminal's
sentences behind "details"?** Today the window shows the terminal's
sentences whole, by your ruling that a click is a command with its
words.
- *One line, details a click away* (recommended). The same facts,
  fewer of them at once. Two renderings of one answer must not
  disagree, so the short line has to be made where the long one is.
- *Keep the terminal's sentences and reword them there.* One
  rendering. The terminal and the agent then get the shorter text too,
  and they want more than a player does.

**6. Is a tab bought next week kept up to date without asking?**
- *Yes: "everything except what I unticked"* (recommended). It needs
  the saved setting to hold exceptions, which it cannot today.
- *No: the list is what was ticked.* No change to the setting. New
  tabs stay empty until the player notices.

**7. For a big account, what does a daily Update re-read?** At 30
tabs every five minutes, 300 tabs is fifty minutes.
- *Tabs not updated for a day, and "update now" on any tab*
  (recommended). A daily click is cheap after the first day.
- *Everything older than an hour*, as the terminal suggests today.
  Right for 30 tabs; fifty minutes a click for 300.
- *Only tabs the player marked as in use.* Fastest. One more idea to
  learn, and unmarked tabs go quietly out of date.

**8. What does the window tell a PoE2 player before they sign in?**
- *That it shows their characters' gear only, because GGG offers no
  PoE2 stash tabs yet* (recommended). Costs one sentence; saves most
  of the people who open it a wasted sign-in.
- *Nothing until they are in.* The first thing they learn is that
  their stash is not there.
- *Offer PoE2 nothing until stash tabs exist.* Honest, and it gives up
  the gear view that already works.

**9. With several leagues, does the window open in the last one
used?** The registry declines a remembered league as the kind of
hidden state you declined a main account for; the window opens on a
chooser every time, even with one league.
- *Open in the only league when there is one, and on the chooser when
  there are several* (recommended). Remembers nothing.
- *Open in the last league used.* One click fewer a day; the window
  then holds something the terminal does not.

## Plain faults met on the way

Filed as issues, not design:

- After a league is chosen, the red "choose a league first" stays
  until an Update is accepted (#637).
- The signed-out refusal names the account by its id where the bar
  names it by its name (a comment on #589).

## How this was made, and what it rests on

- One session walked the window with `walk.py`, a driver that clicks
  and types in a headless browser, through 30 captures in one mock
  world; 16 are kept.
- Two readers (Opus) counted: the concepts, from the page, the
  program's sentences, the help and the README; and the trade site's
  habits beside the window's, from what the repository records.
  Neither tested a player. The classes in section 2's table are
  judgement.
- No player was watched. A walker's report that a paragraph was clear
  is worth nothing, so nothing here rests on one; the counts are of
  words, commands, clicks and ideas.
- Nothing was fetched from the trade sites. What is said of PoE2's
  pricing and its trade site is from my own knowledge and is marked.
- GGG's pace is from the ground truth's table and from tonight's
  download log. The time for 300 tabs is arithmetic from it, not a
  measurement.
