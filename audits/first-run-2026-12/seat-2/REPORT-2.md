# Report: the page seat before alpha.2

Run 2026-12-28, starting about 10:57 local time, by an agent in the browser pane. Pane tools are named where they showed me something: *text* = `get_page_text`, *tree* = `read_page`, *shot* = screenshot, *js* = the JavaScript tool, reading only.

## Before touching anything

I read `HELP.txt` and `window.out`, then opened the address. Written before I clicked anything.

What the window offers (*shot*): one button, `Sign in`, top left, and one line under it:

> no account is listed in /Users/tom/seat-worlds/first-run-2026-12/page-opus-3/store/mock (provider mock) — click Sign in

The rest of the page is empty grey. There is no heading, no name of the tool on the page (only the browser tab's title, `Acquisition`), and nothing saying what the tool does or what signing in will do.

What each part seems to be for: the button starts a login in my browser (from the help: "Sign in logs an account in through your own browser"). The line says there is no account yet, in the form of a folder path.

What I would do first: click `Sign in`. It is the only thing there, and the line says so.

## The tasks

### T0 — Orient

- Did: read the help, opened the window, read it with *text*, *tree*, *shot* and *js*.
- Expected: a welcome or a sentence about what the tool is. Got a button and a path.
- From the help I understood: the window searches and browses items kept on this computer; `Update` brings the league on screen up to date; one tab or character has a button on its row; a new account picks its first league, "which the window then downloads whole".
- I did not understand from the help: `acq refresh --older-than 1d`, `acq auth`, "uuid", "realm". It explains the window by two commands I have never seen.
- Time: a few seconds; waited for nothing.

### T1 — Sign in

What was shown, in order:

1. I clicked `Sign in`. The button greyed out and the window said (*text*, *shot*): "To log in, open: http://127.0.0.1:52542/authorize?response_type=code&client_id=acq-mock&…" (three lines of address), "(this window opens no browser: open the link above in your browser)", "waiting for login to complete...".
2. The address is plain text, not a link: *find* lists it as "generic", and it is drawn black with no underline (*shot*). I had to work out for myself that I must copy all three wrapped lines and paste them into a new tab. There was no copy button and, with `Sign in` greyed, no visible way to cancel.
3. The sign-in page (*text*, *shot*): "Fake GGG OAuth", "This is Acquisition's mock provider — no real accounts here.", "Authorize acq-mock as:", a box already filled with `ExileTester`, `Log in`, and the link "…or just authorize as ExileTester". I replaced the name with `NewExile` and clicked `Log in`.
4. Next page (*text*): "The browser's part is done" / "Close this tab and return to Acquisition, which says whether the login completed." Clear.
5. Back in the window (*shot*): `NewExile` at top left, the button now `Sign in again`, "Looking up your leagues and characters. This takes a moment, or longer where Path of Exile asks for a wait.", and at the bottom "the login succeeded: NewExile signed in" and "warning: keyring unavailable: disabled by ACQ_NO_KEYRING; session will not survive a daemon restart".
6. Within about 3 seconds, the league choice (*shot*): "Pick a league to download every tab and character you have in it. That can take a while: what has arrived shows as it comes, and the download goes on to its end only while this window is open. It leaves out the pages inside map and unique tabs: to fetch those, click “Refresh with pages…” on the tab's row in the list." Then `Standard (Path of Exile 1)` "2 characters: StashHoarder, MuleQuadTab"; `Standard (Path of Exile 2)` "1 character: SecondExile; the game shares only characters of Path of Exile 2, no stash tabs"; a closed fold "2 other leagues"; `Look again`.

- Expected: a link I could click. The rest went better than expected: the window noticed the login by itself, and my characters' names told me which Standard was mine.
- Result: signed in on the first try. About 30 seconds, most of it mine; the window made me wait about 3 seconds.

### T2 — Your items

- Clicked `Standard (Path of Exile 1)`. That one click started the download; nothing asked me to confirm.
- While it worked (*shot*, *js*): the bottom panel said "applying 4 requests as job 5", a second later "applying 7 requests as job 10", and under both "This can take a while: what has arrived is in that league's list, and the download goes on to its end only while this window is open." The bottom line went from "0 items  The tabs are not looked up yet; 2 characters are not updated yet." to "12 items  7 tabs are not updated yet." The list filled in with "not updated yet" beside each missing tab.
- At the end: "job 10 (00000000-0000-4000-8000-02095486386f): 7/7 done; submitted 2s ago, started 2s ago, finished 0s ago", "job 10 done: 7 requests (jobs 11–17), 7 done", "changed: +30 added at 6 locations since the apply started; 11 responses recorded", and "30 items  Every tab and character has been updated; 7 pages of map and unique tabs are not updated yet."
- How I knew it was finished: `Stop` turned back into `Update`, and the bottom line. That grey line at the very bottom is the plainest sentence there; the panel above it is written for someone else.
- It was not everything. `Uniques` said "0 · 3 pages not updated yet" and `Maps` "0 · 4 pages not updated yet". The league page had warned me, so I knew to click `Refresh with pages…` on each. That does not download: it opens a line at the bottom of the window, "Uniques and its pages in Standard (Path of Exile 1), however recently fetched: 5 requests, as last listed.", with a `Download` button. So: two clicks per tab, one tab at a time, because all row buttons are grey while one runs. I found nothing that fetches all pages at once.
- After `Uniques`: "changed: +9 added at 3 locations", 39 items. After `Maps`: "changed: +10 added at 4 locations", 49 items, and the bottom line became "Every tab and character has been updated." with no exception.
- **My count: 49.** I added the numbers beside the rows (*shot*): Currency 3, Dump 11, Old leagues 4 (Old 1 2, Old 2 2), Uniques 9, Maps 10 (1+2+3+4), Maps (empty) 0, StashHoarder 7, MuleQuadTab 5 = 49, the same as "49 items" and `Search 1 [49]`.
- Is everything there? By the window's own account, yes. I have nothing outside the window to check against. The count is of entries, not of stack sizes.
- Time: the main download took about 3 seconds, the two page downloads about 2 seconds each, about 45 seconds with my clicking.

### T3 — While it works

- Caught it about one second in (*shot*). Both characters had arrived (7 and 5), seven tabs had not. Every `Refresh` was grey and `Update` had become `Stop`. The search boxes and folds did not look disabled.
- I went to unfold StashHoarder; it opened, but by the next picture the download was over, so I cannot say the click landed during it. In later waits I could: with `Maps` stuck on the game's limit I switched league, typed in `Query` and got its answer, and changed to By Item, all of which worked. The `Maps` fold I had open stayed open while its pages arrived.
- **My first try at `Stop` missed.** The download ended just before my click, `Stop` had turned back into `Update` in the same place, and I pressed `Update` instead. The window answered "nothing to do in Standard: all 9 tabs and characters the request selects are fresh (under 1d)" and offered another download. Harmless this time because everything was fresh.
- Second try, during the `Uniques` pages: `Stop` worked at once. The window then said (*shot*, *js*): "job 18 (00000000-0000-4000-8000-02095486386f): 1/5 done, 4 cancelled; submitted 1s ago, started 1s ago, finished 1s ago", "job 18 was cancelled", "changed: no items — 1 response recorded, nothing added, changed, moved, or removed".
- It did not say how to carry on, or that what had arrived was kept. The row still said "0 · 3 pages not updated yet", so I clicked `Refresh with pages…` and `Download` again and got all of it (5 requests again, not the 4 left).
- Two seconds later the "1s ago" still read "1s ago": the ages in that panel do not move.

### T4 — Look around

- One stash tab: I clicked the arrow beside `Dump` and its 11 items opened under it (*shot*); I counted 11 lines. One character: `StashHoarder` opened the same way with 7 lines. Two long names were cut ("Awakened Elemental Damage with…").
- One item: clicking "Empyrean Knot Coral Ring" filled the right side with its picture, stats, `Copy item`, `Find more like this`, and "Dump, x 0, y 0". Good, and what I expected. It also said "The trade site's item search does not show this item.", which I did not understand: it reads as if something is wrong with my ring. "Alpha's Howl" said the same.
- Finding by part of a name: I typed `alpha` in `Name`. With no Enter and no button, the list became "StashHoarder (character) 1" with "Alpha's Howl Sinner Tricorne" under it. Right on the first try. The bottom line showed `name:alpha or typeline:alpha`, and beside the ring still open on the right it said in red "This search leaves this item out of its list." Clearing the box brought all 49 back with my folds as I had left them.
- A tab not arrived yet: its name in grey with "not updated yet" beside it in italics, in place of a number. Unfolding `Maps` before its pages had come showed `Map (Tier 1)` to `Map (Tier 4)`, each "not updated yet" with its own `Refresh`. "Not updated yet" for something I have never had confused me a little; "not downloaded yet" is what it means.
- Time: about 20 seconds; each click answered within the second I waited.

### T5 — Later the same day

- **One tab.** `Refresh` on the `Dump` row. No confirmation. "applying 2 requests as job 37", then "job 37 done: 2 requests (jobs 38–39), 2 done" and "changed: no items — 2 responses recorded, nothing added, changed, moved, or removed". About 1 second. The `Dump` row looked exactly the same before and after.
- **Everything.** I pressed `Update`, the obvious button. It did not update anything. It said (*js*, *shot*): "nothing to do in Standard: all 9 tabs and characters the request selects are fresh (under 1d)" and "facts: stash listed 4s before the plan; characters listed 87s before the plan; plan made 0s ago". Below that was an offer: "Every tab and character in Standard (Path of Exile 1), however recently fetched: 11 requests, as last listed. The pages of map and unique tabs are not among them." with `Download`.
- I had traded since, so "fresh (under 1d)" was wrong for me: a day is far too long here. The offer under it was the right thing, and I pressed it. "applying 11 requests as job 40", then "5/11 done, 6 waiting, next in ~1s (stash waits)", then "11/11 done", "changed: no items — 11 responses recorded, nothing added, changed, moved, or removed". About 3 seconds.
- That still left out the map and unique pages, so I did `Refresh with pages…` and `Download` on `Uniques` (5 requests, about 1 second) and then on `Maps`, where I hit the game's limit; see "How it felt to wait".
- So "everything" took one `Update`, one `Download`, and two clicks for each map or unique tab: six clicks, in three rounds I had to wait between.
- **How old are my items?** The window does not say. I looked at the rows, the bottom line and every tooltip (*js*): no row carries an age or a time. The only ages are in the bottom panel ("finished 1s ago"), they are about the last download, they do not tick, and the next action wipes them. "Every tab and character has been updated." reads the same whether that was a minute or 23 hours ago.
- **Do I believe they are current?** For `Dump`, the characters, the plain tabs and `Uniques`: yes, because I watched "11 responses recorded" and "5 responses recorded" a moment ago. If I had pressed only `Update` and read "Every tab and character has been updated.", I would have believed it and been wrong. No item changed in this world, so I never saw what a sold item looks like.

### T6 — Your other league, and your other game

**Hardcore: not done. The window gave me no way to it.** What I tried, in order:

1. The league menu at the top. Its choices are `Choose a league` (greyed out), `Standard (Path of Exile 1)` and `Standard (Path of Exile 2)` (*js*, reading the menu's options; the open menu does not show in a *shot*). No Hardcore.
2. *find* for "hardcore" on the Standard page: "No matches".
3. The window's address again in a new tab, once during a download and once after it. "Choose a league:" offered only the two Standards. No "other leagues", no `Look again`.
4. `Sign in again`, signing in as `NewExile` a second time, because the league list had first appeared after signing in. It said "the login succeeded: NewExile signed in" and left me on Standard; the menu was unchanged and "hardcore" was nowhere in the page (*js*).
5. The address in a fresh tab after that second sign-in: the same two Standards.

Hardcore had been there once. On the first page after signing in, inside the closed fold "2 other leagues", *tree* listed `Rehearsal (Path of Exile 1)` and `Hardcore (Path of Exile 1)`, each "no character of yours known here". Picking Standard made that page go away for good, and nothing said it would. I did not choose Hardcore there, so I cannot say whether it would have worked. The only other door I know of is the help's `--league <LEAGUE>`, which means starting the program from a command line; I did not.

**Path of Exile 2: done.**

- I first chose `Standard (Path of Exile 2)` in the menu while the `Maps` download was waiting on the game's limit. The page showed "SecondExile (character)  not updated yet", its `Refresh` grey, and at the bottom the other league's progress under its own heading, "Standard (Path of Exile 1)". Only `Stop` was live, so I waited about four and a half minutes for one character that had nothing to do with the stash.
- Choosing the league did not start a download, though choosing one on the first page had. I pressed `Update`: "applying 1 request as job 65", "job 65 done: 1 request (job 66), 1 done", "changed: +7 added at 1 location since the apply started; 1 response recorded", "7 items  Every character has been updated." About 1 second. I unfolded it and counted 7 lines.
- This page never said why there is no stash; only the first page had ("the game shares only characters of Path of Exile 2, no stash tabs").

**Back on Standard:** all 49 items, the same tabs open as I had left them, and "Every tab and character has been updated." The bottom panel was empty. The `Maps` refresh had finished while I was on the other league, and I was never told how it ended: when it finished, its lines simply went from the Path of Exile 2 page (*shot*), and they were not on Standard when I got back. I had pressed `Update` on the other league in between, which may be what cleared them.

- Time: about 6 minutes, nearly all of it the wait.

### T7 — Come back

- I closed the old tab and opened the address in a new one (*shot*). It showed `NewExile`, "Choose a league:", `Standard (Path of Exile 1)` "7 tabs, 2 characters" and `Standard (Path of Exile 2)` "1 character", with `Update` grey, and still at the bottom "the login succeeded: NewExile signed in" and the keyring warning.
- Remembered: my account, that I was signed in (I pressed `Refresh` on `Currency` and it worked: "job 68 done: 2 requests (jobs 69–70), 2 done"), and all 49 items, there at once with no download.
- Not remembered: the league I had been in, and which tabs I had open. One click for the league, one for each tab.
- It did not say when anything had last been downloaded, which is the first thing I would want the next day.
- I could not test a real next day: the program never stopped. The warning says "session will not survive a daemon restart", which I take to mean I would have to sign in again if it had.
- Time: about 5 seconds.

### T8 — As a new player

Three things I wanted and could not do, or could not find:

1. **Get my Hardcore stash.** No control anywhere once Standard was chosen.
2. **See how old my items are.** No time or age on any tab, character or league.
3. **Bring everything up to date with one button.** `Update` declines if a day has not passed, its `Download` leaves out map and unique pages, and those are done tab by tab, two clicks each.

Close behind: searching by a stat in plain words. In `Query` I typed `maximum life > 50` and got "This search is not run until Query can be read: `maximum` alone is never guessed: say what it is". Then I typed `life` and got the four suggestions `class:life`, `name:life`, `"life"` and `line(template:life)`, which are nearer to help but not explained. There is no example in the box and no link to any.

Sentences I did not understand, or that use the tool's own words, each whole:

- "no account is listed in /Users/tom/seat-worlds/first-run-2026-12/page-opus-3/store/mock (provider mock) — click Sign in"
- "warning: keyring unavailable: disabled by ACQ_NO_KEYRING; session will not survive a daemon restart"
- "applying 4 requests as job 5"
- "job 10 (00000000-0000-4000-8000-02095486386f): 7/7 done; submitted 2s ago, started 2s ago, finished 0s ago"
- "job 10 done: 7 requests (jobs 11–17), 7 done"
- "changed: +30 added at 6 locations since the apply started; 11 responses recorded"
- "changed: no items — 1 response recorded, nothing added, changed, moved, or removed"
- "job 40 (00000000-0000-4000-8000-02095486386f): 5/11 done, 6 waiting, next in ~1s (stash waits)"
- "nothing to do in Standard: all 9 tabs and characters the request selects are fresh (under 1d)"
- "facts: stash listed 4s before the plan; characters listed 87s before the plan; plan made 0s ago"
- "Every tab and character in Standard (Path of Exile 1), however recently fetched: 11 requests, as last listed. The pages of map and unique tabs are not among them."
- "Uniques and its pages in Standard (Path of Exile 1), however recently fetched: 5 requests, as last listed."
- "The trade site's item search does not show this item."
- "no character of yours known here"
- "This search is not run until Query can be read: `life` alone is never guessed: say what it is"
- "Which gems are transfigured is not known here; not run."
- "No item shows it; not run."
- "An unidentified item's tier is not read; not run."
- "Whether an item is fated is not read; not run."
- "A foil's variation is not read; not run."
- `name:alpha or typeline:alpha`, shown in the bottom line after I typed `alpha`

## Faults, worst first

1. **A second league cannot be reached once the first is chosen.** I looked for Hardcore in the menu, on the page, in new tabs and through a second sign-in; it was in none of them. The first page had listed it, and that page never came back. There should be an "other leagues" choice in the menu for good. (T6)
2. **`Update` does not update, and the window reads as if all is current.** Pressed after trading, it said "nothing to do in Standard: all 9 tabs and characters the request selects are fresh (under 1d)", while the bottom line said "Every tab and character has been updated." What I had sold would still be listed. It should fetch, or say in plain words "last downloaded 2 hours ago; download again?". The offer below it is right but reads as a footnote. (T5)
3. **Nothing says how old my items are.** No age on rows, league or tooltips; ages in the bottom panel are frozen and vanish with the next action. Each tab should carry one. (T5, T7)
4. **One long wait blocks everything.** While `Maps` waited about five minutes on the game's limit, every `Refresh` was grey, the Path of Exile 2 character included. The window should queue the next request, or say why the buttons are grey. (T5, T6)
5. **`Stop` becomes `Update` under the pointer.** The download ended as I went to stop it and I pressed `Update`. Harmless here, but it could start the very download I was trying to end. The two should not share a spot. (T3)
6. **The sign-in address is not a link.** Three lines of plain text to copy by hand, with no copy button and no cancel. It should be clickable. The help says a window started with `--no-window` shows the link and opens it nowhere, so others may not meet this. (T1)
7. **Map and unique pages have to be fetched tab by tab, two clicks each, every time.** After the whole-league `Download`, "Every tab and character has been updated." does not mention that these pages were left as they were. There should be one "everything, pages too". (T2, T5)
8. **How a download ended is lost if you change league.** I never learnt how the `Maps` refresh ended. The result should wait for me on its league. (T6)
9. **The progress lines are written for the program's author.** Job numbers, a 36-character id, "responses recorded", "facts", "plan". What I wanted was "7 of 11 done". (T2 to T6)
10. **After `Stop`, nothing says how to go on.** "job 18 was cancelled" does not say that what arrived is kept or how to get the rest. (T3)
11. **`Find more like this` fills the list with columns headed `line("# …`.** Four in a row looked the same, and the fourth ran off the edge. (extra, during T7)

## What the help and the window did not say

- That picking the first league closes the list of the others.
- That `Update` skips anything under a day old. The help says only "as `acq refresh --older-than 1d` does", which I could decode only afterwards; the button says nothing.
- That the game limits how fast I can download, that repeated refreshes use the allowance up, and roughly how much there is. The first page hints at it ("where Path of Exile asks for a wait"); the wait itself says "(stash waits)".
- Why the row buttons are grey during a download.
- How to write a `Query`, or where to read about it.
- What `Price` holds. The column was empty in every list I looked at.
- In By Item, which tab each item is in; the list does not show it unless you click the item.
- What `Sign in again` is for, when I am already signed in.

## The tool's own words

"job", "request" (sometimes a download, sometimes what I asked for: "the request selects"), "applying", "apply", "plan", "facts", "locations" (tabs and characters, I think), "responses recorded", "fresh", "listed", "as last listed", "stash waits", "pages" (the parts of a map or unique tab; only partly explained), "not updated yet" (meaning never downloaded), "Update" against "Refresh" against "Download" (three words for one thing, with different rules), "provider mock", "keyring", "ACQ_NO_KEYRING", "daemon", "typeline", "template", "line(…)", "source=explicit", "arg1", "not run"; and in the help "realm", "uuid", "store", "acq refresh --older-than 1d", "acq auth".

## What I would ask of the tool

1. Keep every league of my account in the league menu, downloaded or not.
2. Put an age beside each tab and character, and one for the league.
3. Make `Update` fetch when I press it, or ask me in one plain sentence. Include map and unique pages, or offer them on the same button.
4. Make the sign-in address a link.
5. Give me one progress line in plain words ("5 of 11 tabs. The game asks us to wait 4 min 50 s.") and fold the job details away.
6. Let me line up more refreshes while one is waiting.
7. Put `Stop` where `Update` is not.
8. Put an example in the `Query` box.

## How it felt to wait

- Short waits were good. The first download took about 3 seconds, rows appeared before their contents, and my open folds stayed open.
- One long wait: refreshing `Maps` right after refreshing everything else hit the game's limit at "3/6 done, 3 waiting, next in ~295s (stash waits)". The countdown was honest: at 11:00:58 it said 295 s, at 11:05:41 it said 11 s, and it was over when I looked about 16 seconds later. But it did not say it was the game's rule and not a fault, and 295 seconds has to be turned into minutes in the head.
- I brought that on by refreshing the same tabs again within three minutes. A player who trades and refreshes often would meet it too.
- What moved under me: `Stop` turning into `Update`, and the bottom panel growing and shrinking, which changes the height of the list each time. The `Download` button sits at a slightly different height depending on what is above it.

## What I read or ran outside the world

Nothing outside it. I read `BRIEF.md`, `HELP.txt` and `window.out`. In the pane I opened the window's address, the two sign-in links it showed me, and the pages they led to; item pictures loaded by themselves. I ran nothing against the tool. The shell was used only to append to this report, to correct one phrase in it and to check it, never on the tool or its files. The JavaScript tool was used only to read.

## Left out

- Hardcore's stash (T6): the window gave no way to it.
- Choosing Hardcore on the first page after signing in, which might have worked; I had left it before I knew it would not return.
- A real restart and next day (T7): the program was to be left running.
- What the window shows when an item has been sold or moved: nothing changed in this world.
- `Stop` during the first big download: my click came too late. I used it once, on the `Uniques` pages.
- `Copy item`, adding a column, renaming a search, and the weapon, armour, socket, map, heist and sanctum filters.
- Refreshing `Maps (empty)` with its pages: it showed 0 and nothing missing.

## Which answers I would not bet on

- That the second `Maps` refresh finished whole. Its result was gone when I got back; I infer it from `Stop` having turned back into `Update` and from the countdown ending.
- That Hardcore is truly unreachable. I say only that I could not find a way in five tries.
- That changing league, and not my `Update` on the other league, is what loses a download's result.
- That 49 is everything in Standard. It is what the window says it has, and it adds up; I have no second source.
- What "locations", "facts" and "stash waits" mean; these are guesses.
- Times are my own reckoning. Clock times come from the page through *js*; a few seconds of each are the pane's.

## Which claims rest on my own knowledge of the game rather than on the tool

- That a day is too long to call a stash "fresh" when you trade: from how players trade, not from the tool.
- That the long wait is the game's own limit on requests: the first page says "where Path of Exile asks for a wait"; the rest is my knowledge.
- That a map tab is split by tier and a unique tab by kind of item, which is what I took "pages" to mean. The tool showed me `Map (Tier 1)` to `Map (Tier 4)`; I did not open `Uniques`.
- That a stash can exist in a league where I have no character, so "no character of yours known here" should not hide a league.
