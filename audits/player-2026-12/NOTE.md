# The desktop window for a new player

2026-12-22, for the owner. Cut from `NOTE-LONG.md`; the cuts are named
at the foot. Seen with the binaries kept at `1149a1881`, in mock
worlds. Pictures: `shots/`. Counts: `readers/`.

**In short.** A new player cannot reach a first item without a
terminal, and the window asks them to hold 23 of the tool's own ideas
on the way. The design asks for none: sign in, click your league, and
your stash fills in from the top while you watch. Which tabs, in what
order and how often come later, on the same list.

**The fact that decides it.** GGG lets Acquisition read 30 stash tabs
every five minutes for one account, 15 of them in the first ten
seconds (ground truth N23). Thirty tabs or fewer arrive in about
twenty seconds. Three hundred take about fifty minutes, whatever the
window looks like. So the question is what is on screen in the first
twenty seconds, and in what order the rest arrives.

## 1. What a new player meets today

1. **Empty computer:** one button, and a sentence made of a folder's
   path.
2. **After sign-in:** the whole form, an empty league chooser, and a
   76-word paragraph that is the only way on. It names the store, the
   sync policy, a refresh, a terminal and a command.
   ![](shots/03-signed-in-nothing-fetched.png)
3. **The terminal:** that command only shows the setting. Its answer
   gives a second, with 150 characters of settings that name Standard;
   a player in the current league edits them by hand. Then a preview,
   then `acq refresh --apply`, which downloads the list of tabs and
   nothing in them. Only then does the window offer a league.
4. **Back in the window:** every tab shows 0 under a red "No item
   matches this search."
   ![](shots/04-league-chosen-nothing-downloaded.png)
5. **Update, twice.** The first click brings 30 items and five lines.
   The last line, about "substashes", means "click again".
   ![](shots/06-update-round-done-more-left.png)

| Empty to every item | Today | Design |
| --- | --- | --- |
| Leaves the window | once, for 3 or 4 commands | never |
| Typed | 150 characters of settings | nothing |
| Rounds | 3 (one at the terminal) | 1 click |
| Tool-only ideas on the way | 23 | 0 |

Later states:

- *Waiting.* "job 42 (00000000-…): 6/18 done, 12 waiting, next in
  ~295s (stash waits)". It never says that GGG sets the pace, or that
  the player can search what has arrived.
  ![](shots/11-update-waiting.png)
- *Stopped.* "job 42 was cancelled" and three more lines, which stay
  under the bar until the next Update.
- *Signed out.* Update answers `account "00000000-…": not logged in —
  click Sign in`, under the old report: an id the player has never
  seen (`shots/13`). A player back from a break meets this as an
  ordinary state.
- *Opening again.* Always "Choose a league", even with one league;
  with two accounts, always Sign in.

What works: once items are there, the three panes make sense on sight
and are fast. Name narrows the list as you type, and the card looks
like the game's.
![](shots/08-tab-open-item-picked.png)

Not walked: GGG's real sign-in page, the app window itself, and the
window over your own store (the session's permission check refused
it; large-account facts are from the terminal's offline reads).

## 2. The concepts

117 ideas across the window, its help and the README: 51 the tool's
own, 33 computing, 18 the game's, 15 the trade site's. The form's 93
filter labels are the site's own.

| The tool's word | A player's word | Known from |
| --- | --- | --- |
| league, tab, folder, character | the same | the game |
| "(pc)", realm | PC, Xbox, PlayStation; "poe2" is another game | the game |
| the form's groups, min, max, Any | the same | the trade site |
| store, "holds", "facts" | downloaded to this computer | nowhere |
| sync policy, "keep", "covered entry" | what I want kept up to date | nowhere |
| Update, refresh, apply, fetch | update | one known, three not |
| job, request, response, plan | (none needed) | nowhere |
| fresh, stale, `max_age_seconds` | updated 5 minutes ago | nowhere |
| "(stash waits)" | waiting on GGG's limit | nowhere |
| substash, location | a page of a tab; a tab or character | nowhere |
| daemon, provider, keyring, revision, uuid | (none needed) | nowhere |
| Query, the footer's line | advanced search | nowhere |
| By Tab / By Item | by stash tab / one list | the old app |

A player must hold, today: account, league, store, sync policy, the
settings line, terminal, refresh, plan, apply. In the design: account,
league, stash tab, Update.

Vocabulary for the wording work: sign in; league; stash tab;
character; update (the one verb); updated 5 minutes ago / not updated
yet; waiting; stop; search; advanced search; kept up to date / not
kept; on this computer; details.

## 3. The first run without a terminal

| Shape | Learns | Saves | 4 tabs | 300 tabs |
| --- | --- | --- | --- | --- |
| **A. Pick a league**, all of it downloads | nothing | "this league, all of it" | ten seconds, no decision | 30 tabs at once, then an hour they cannot steer |
| **B. Tick your tabs** first, as the stash shows them | "kept tabs" | a league and a list of tabs | a needless screen | 300 names to judge before seeing inside one |
| **C. A guided start**, three panels | the order, said outright | as A or B | three clicks of ceremony | the time estimate up front |

A spends the hour whether or not the player wanted those tabs, the
remove-only ones and the pages of map and unique tabs included. B puts
the decision first, when the player knows least, and a saved list
misses the tab bought next week. C is a second interface, used once,
that must be kept true as the window changes, and a second league next
month needs another door.

**Recommended: A, on a list that becomes B.**

1. Sign in.
2. Leagues to click, each with what the player has there ("Covens: 3
   characters"), the rest under "more leagues". Your store lists 16;
   2 hold tabs.
3. The click saves "all of it" and starts. The tab list appears at
   once in the stash's order, each tab *not updated yet*, filling from
   the top. One line in the bar: tabs done, next batch, time left,
   that GGG sets the pace.
4. While a 300-tab player waits, each tab offers "update this next"
   and a tick for *kept up to date*; one control unticks every
   remove-only tab. A 4-tab player never needs any of it.

The first run is then the daily screen with empty tabs on it, and the
tab list is the queue view. "Sync policy" is never said.

## 4. Daily use, #13, PoE2

**The bar needs:** whose items, which league, how old ("updated 3
hours ago"), Update. During one: tabs done of tabs to do, next batch,
Stop. **It can stop saying:** job numbers and ids, "applying 9
requests", "responses recorded", "facts: …", "skipped 15 tabs…", the
report once read, Sign in while signed in. Keep the terminal's
sentences under *details*.

**Big accounts.** "Everything older than an hour", the terminal's
suggested setting, is fifty minutes a click for 300 tabs. They need a
gentler default and "this tab, now".

**#13.** On a tab's row: *update now* (`acq refresh --tabs`), and on a
waiting tab the same control means *next* (`acq set-priority` moves
one waiting request already). With each tab saying its state, that is
the queue a player needs; #13 closes there.

**Find.** The form is the site's, rightly. Bent where a new player
feels it: Tab is the first box and Name the second; every group starts
folded; an empty stash says "No item matches"; Query explains nothing
(#426). The site is the model for finding, the game's stash for where
things are.

**PoE2.** Honestly, today: what your characters wear, their jewels and
skill gems (tonight's real download: 156 items in two leagues). No
stash (GGG offers none), no backpack (N43), no league list. That is a
gear viewer, not the stash a player opens Acquisition for. If PoE2's
players are ten to one, most who open the window meet this, so say it
before sign-in. Show PoE2 as a game, not "(poe2)"
after a league; put the same line where stash tabs would be; draw only
the filters that work there (today the PoE1 form is drawn whole, and
an item category finds nothing with no reason given: read from the
code, since nobody has seen the window in a PoE2 league). Do
not assume: a league has tabs; leagues come from a list; the form is
PoE1's; prices live in tab names (unchecked, from my own knowledge:
PoE2 prices are set in the game's merchant tabs).

## 5. The steps, in order

What each needs ruled first is in brackets.

1. A terminal command that keeps a league, all of it. [Decision 2]
2. A command that updates to the end. [3]
3. The window looks up the account's leagues and characters and
   offers them. [4]
4. A league's click keeps it and starts: the window's first save. [1,
   which is C168's ruling]
5. One line in the bar, the rest under details. [5]
6. Each tab's row says its state; "not updated yet" replaces "No item
   matches". [none]
7. Update now and next, on a row. [none; closes #13, settles #397]
8. Ticks, and the remove-only control. [6, 7]
9. Name first, the type group open. [none]
10. The PoE2 lines. [8]
11. Open in the only league. [9]

Steps 1 to 4 are the first run; 5 to 8 daily use.

## 6. Your decisions, in asking order

Recommended first in each.

1. **When a new player clicks their league, does the download start at
   once?** They have just signed in and the screen is empty. *Yes,
   everything, front tabs first:* items in seconds for everyone; a
   300-tab player gets an hour's download they can stop or steer but
   did not design. *Ticks first, then a second click:* nothing
   unchosen is downloaded; every player decides before seeing an item,
   and most have nothing to decide. *A guide of three panels:* the
   time up front; a second interface, used once.
2. **What is "everything"?** Your Standard has 354 tabs, 46 of them
   map or unique tabs whose pages cost a request each. *Every tab and
   its pages,* with the remove-only control of step 8: nothing is
   missing from a search, and a new player has none of these anyway.
   *No map or unique pages,* as you chose tonight: faster; a unique is
   then not found and nothing says why. *No remove-only tabs:* much
   faster; old valuables sit there.
3. **Does one click on Update run to the end?** Today it runs one
   round and a sentence asks for the next. *Yes,* with the same
   act at the terminal, so a click is still a command. *One round and
   a plain "click again":* no new command; one more thing to learn.
4. **Is signing in leave to look up leagues and characters?** *Yes:*
   two small requests. *No, a second button:* a click with one
   possible answer.
5. **May the bar say an update in one line?** Today it shows the
   terminal's sentences whole, since a click is a command with its
   words. *Yes, details a click away,* made where the long text is
   made. *Reword the terminal's sentences instead:* one rendering;
   agents get less than they want.
6. **Is next week's new tab kept without asking?** *Yes, "all but
   what I unticked":* the saved setting must hold exceptions, which
   it cannot today. *No, a fixed list:* no change to the setting; new
   tabs stay empty until the player notices.
7. **What does a big account's daily Update re-read?** Nothing
   recorded here says GGG's tab list tells which tabs changed. *Tabs
   not updated for a day, with "update now" on any:* a daily click is
   cheap. *Everything an hour old,* the terminal's suggestion: right
   for 30 tabs, fifty minutes a click for 300. *Only tabs marked as in
   use:* fastest; one more idea, and the rest go quietly out of date.
8. **What is a PoE2 player told before sign-in?** *Characters' gear
   only, and why.* *Nothing:* they learn it after. *No PoE2 until
   stashes exist:* gives up what works.
9. **Where does the window open?** The registry declines a remembered
   league as hidden state. *In the only league; a chooser over
   several:* remembers nothing. *The last league used:* a click saved
   a day; state the terminal lacks.

## Plain faults, filed

- "Choose a league first" stays in red after a league is chosen
  (#637).
- The signed-out refusal names the account by its id, not its name
  (a comment on #589).

## What the cut lost

The terminal's commands as printed and four pictures (the empty
window, signed out, two accounts, another account's sign-in); a third
of the concept rows and the three words that collide with a player's own
(store, listed, tab); each shape's lists of what it buys; the card's
gaps and the site's habits one by one; why each PoE2 assumption
fails; the framing of decisions 4 and 8; how the study was made
and what it rests on. All are in `NOTE-LONG.md`.
