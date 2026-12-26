# The page seat at a new player's first run

Run 2026-12-26, through the browser pane only. The tool that showed each
quote is named in brackets.

## Before touching anything

I read `BRIEF.md`, `HELP.txt` and `window.out`, then opened the address.

What I could see (screenshot): one button, `Sign in`, at the top left; under
it one line; then an empty grey page. The line [get_page_text]:

> no account is listed in /Users/tom/seat-worlds/first-run-2026-12/page-opus/store/mock (provider mock) — click Sign in

Nothing visible says what Acquisition is, what it will do with my account, or
what I get by signing in. The tab's title is `Acquisition`; the page itself
has no name or welcome on it.

`read_page` also lists controls that are not drawn yet: a `League` box, a
`View` box (`By Tab` / `By Item`), `Add a search`, `Update`, `Try again`, and
regions called `Refreshes started elsewhere` and `Your leagues`. A person
looking at the screen sees none of them.

What I took each part to be for: the button starts a login; the line is a
status; the rest will fill once I am in. What I would do first: click
`Sign in`. There is nothing else to do, which is a good thing on a first day.

What I expected from the help: a login "through your own browser", then a
choice of league, then a whole download of it. The help's first paragraph
leans on `acq refresh --apply --to-end`, `acq auth` and "sync policy", none
of which a player without a terminal knows.

## The tasks

### T0 — Orient

Done; see above. Under a minute, waited for nothing.

### T1 — Sign in

Signed in as `NewExile`, first try. About a minute; I waited one second for
the window after pressing `Log in`.

What I was shown, in order:

1. I clicked `Sign in`. The button went grey and the window printed
   [get_page_text]: "To log in, open: http://127.0.0.1:53773/authorize?response_type=code&client_id=acq-mock&redirect_uri=…"
   (a four-line address), then "(this window opens no browser: open the link
   above in your browser)" and "waiting for login to complete...".
2. The address is plain text, not a link: the page held no `<a>` element at
   all [javascript_tool, reading]. There was no copy button. I had to work
   out for myself that I should select four wrapped lines, copy them and
   paste them into a new tab.
3. The sign-in page [get_page_text on the second tab]: "Fake GGG OAuth",
   "This is Acquisition's mock provider — no real accounts here.",
   "Authorize acq-mock as:", a box already filled with `ExileTester`, a
   `Log in` button, and a link "…or just authorize as ExileTester". I had to
   replace the name in the box with mine. (This page is the rehearsal's.)
4. After `Log in` [get_page_text]: "The browser's part is done" and "Close
   this tab and return to Acquisition, which says whether the login
   completed." Clear and honest.
5. Back in the window, with nothing pressed [read_page, screenshot]: my name
   `NewExile` in bold; "the login succeeded: NewExile signed in"; "warning:
   keyring unavailable: disabled by ACQ_NO_KEYRING; session will not survive
   a daemon restart"; and "Looking up your leagues and characters. This takes
   a moment, or longer where Path of Exile asks for a wait."

The `Sign in` button stays beside my name after I am signed in, with the same
words, so for a moment I wondered whether I was. The warning means nothing to
a player, and it is the second thing the tool ever says to them.

A second or two later the lookup became the list of leagues [get_page_text].

### T2 — Your items

Got everything in Standard with one click. The download took somewhere under
ten seconds; I did nothing but wait and look.

The window offered [get_page_text]: "Pick a league to download every tab and
character you have in it. That can take a while: what has arrived shows as it
comes, and the download goes on to its end only while this window is open."
Then a button "Standard / 2 characters: StashHoarder, MuleQuadTab", a button
"Standard (Path of Exile 2) / 1 character: SecondExile; the game shares only
characters of Path of Exile 2, no stash tabs", a fold "2 other leagues", and
"Look again". This was the best screen of the first run: it knew my characters
and told me what a click would do. I clicked `Standard`.

What it said while it worked:

- First screenshot: "applying 3 requests as job 5"; "This can take a while:
  what has arrived is in the list below, and the download goes on to its end
  only while this window is open."; in red, "No tab or character of this
  league has been updated yet."; my two characters, each "not updated yet";
  "0 items". `Update` had become `Stop`.
- About two seconds on [screenshot, javascript_tool]: "applying 7 requests as
  job 9"; "job 9 (00000000-0000-4000-8000-02095486386f): 4/7 done, 3 waiting";
  "30 items"; `Maps` and `Maps (empty)` "not updated yet".
- At the end [javascript_tool]: "applying 7 requests as job 17"; "job 17
  (00000000-0000-4000-8000-02095486386f): 7/7 done; submitted 2s ago, started
  2s ago, finished 1s ago"; "job 17 done: 7 requests (jobs 18–24), 7 done";
  "changed: +49 added at 13 locations since the apply started; 17 responses
  recorded"; "left: nothing — every covered entry is fresh". `Stop` had gone
  back to `Update`.

How I knew it was finished: `Stop` turned back into `Update`, nothing said
"not updated yet", and the last line said "left: nothing". No sentence says
plainly "all of Standard is here". While it ran, "4/7 done" was no measure of
the whole: the number began again at 7 in a later job.

Is everything there: I believe so. I added the counts beside the rows:
Currency 3, Dump 11, Old leagues 4 (Old 1 2, Old 2 2), Uniques 9, Maps 10,
Maps (empty) 0, StashHoarder 7, MuleQuadTab 5 = 49. The foot says "49 items",
the search tab "[49]", the job "+49". They agree, but all four numbers are the
tool's; I have nothing from the game to check them against.

"13 locations" puzzled me, as the list shows 10 rows. It fits once `Uniques`
and `Maps` are opened (T4): Currency, Dump, Old 1, Old 2, three `u…`, four
`m…` and two characters make 13.

### T3 — While it works

I caught the download about halfway, at "4/7 done, 3 waiting". `Currency` 3,
`Dump` 11 and both characters were already listed with counts, and a `Stop`
button stood where `Update` had been [screenshot].

I tried to open a tab at that moment and the page moved under me. I clicked
the arrow of `Maps`, as placed in a screenshot a few seconds old; the
download had ended meanwhile, two more status lines had appeared, the whole
list had dropped by about 42 pixels, and my click opened `Old 2` instead. My
next click, meant for `Currency`, landed on the `Name` heading and changed
the sorting. So I did not manage to use an arrived tab before the end.

One thing was wrong at the halfway point: `Uniques` was shown in bold with a
plain `0`, not "not updated yet". Seconds later it was 9. A player stopping
there would read "you own no uniques".

**Stopping: not done.** `Stop` was on the page during T2, but the download
ended before I pressed it. I found no second download to stop: `Update` on
Standard fetched nothing (T5), `Update` on Path of Exile 2 was refused (T6),
and the first screen's other leagues could not be reached again. I pressed
where `Stop` stands right after `Update` on Path of Exile 2; it never
appeared, so that was a second `Update`. What the window says after a stop, I
do not know.

### T4 — Look around

All worked; a second's wait at most for each.

- Tab: clicking `Currency` opened it in place: `Fake Item 1`, `Fake Item 2`,
  `Mirror Shard` with 7 under "Stack Size" [screenshot]. Clicking the shard
  showed it at the right: picture, "Stack Size: 7/20", "A stack of 20 shards
  becomes a Mirror of Kalandra.", "Currency, x 0, y 0".
- Character: `StashHoarder` opened to seven rows, among them `Alpha's Howl
  Sinner Tricorne` and `Seven-League Step Rawhide Boots`. Nothing says which
  are worn and which are in the bag; the item's own panel says only
  "StashHoarder".
- `Uniques` opened to `u001`, `u002`, `u003` and `Maps` to `m001` to `m004`.
  Those are not names I know from my stash.
- Search: I typed `howl` in `Name`. With no Enter, the list went to one row,
  `Alpha's Howl Sinner Tricorne` under `StashHoarder`; the foot said "1 item"
  and "name:howl or typeline:howl" [javascript_tool]. Its panel is good and
  reads like the game's. Until I clicked it, the panel went on showing the
  Mirror Shard, which the search had removed from the list.
- A tab not arrived: grey name and "not updated yet" in italics (`Maps`,
  `Maps (empty)`, and both characters at the start). That was clear.

### T5 — Tomorrow

**Not done: the window would not do it.** Two presses of `Update` on Standard,
about a minute apart, each answered in a second or two.

First press [javascript_tool]:

> nothing to do in Standard: covered entries are fresh (under 1d) or do not need fetching
> facts: stash listed 20s before the plan; characters listed 36s before the plan; plan made 0s ago
> skipped 15 tabs: 14 fresh, 1 folder — container only
> skipped 2 characters: 2 fresh

The second press said the same, with "1m" for the ages. As I read it,
`Update` fetches nothing that was downloaded less than a day ago. I looked for
a way to insist and found none: the button has no tooltip [javascript_tool,
reading every `title`], a right click on a tab's row gave nothing [screenshot],
and nothing else on the page speaks of downloading.

I do not believe my items are current. I "have traded since", and the window
looked at none of it. It says when the stash was listed, but no row says when
it was downloaded, so I could not even tell which tabs are old. After a full
day `Update` would presumably fetch; I could not test that.

(The help did not warn me: "bring the league on screen up to date with
Update".)

### T6 — Your other game

**Not done: the window stopped me.** About a minute, a few tries.

1. I chose `Standard (poe2)` in the league box at the top. It showed
   "No tab or character of this league has been updated yet." in red and
   `SecondExile` "not updated yet" [screenshot]. Nothing downloaded, though
   picking `Standard` on the first screen had downloaded at once. The lines at
   the top were still Standard's: "nothing to do in Standard: covered entries
   are fresh". Both leagues are called Standard, so that read as an answer
   about this one, and it was false of it.
2. I pressed `Update`. In red [javascript_tool, screenshot]:

   > the sync policy covers no league on realm poe2, so not Standard: a policy set with `acq policy set` covers a league

   That is a command for a terminal I do not have. I did not run it.
3. Clicking `SecondExile` opened an empty row.
4. In a fresh tab the page offered "Choose a league:" with `Standard (poe2)`
   as a button. It led to the same empty list and no download.

5. Last, I signed in again as `NewExile`, the only button left. It succeeded,
   but the first screen did not come back, in that tab or at the bare address
   opened once more [screenshots]. There I stopped.

What it told me about the game: only on the first screen, "the game shares
only characters of Path of Exile 2, no stash tabs", which is clear and useful.
That first screen offered this very download; once I had picked the other
league it was gone, and nothing had warned me that the pick was the only one.

### T7 — Come back

I opened the bare address in another tab, a second or two to load. This was
not a true next day: the program had never stopped.

- Remembered: I was signed in (`NewExile`), and my 49 items were there with
  no new download once I chose the league.
- Not remembered: the league. It asked "Choose a league:" with `Standard (pc)`
  and `Standard (poe2)`. The opened tabs, the sorting and the chosen item were
  gone too. (I had cleared my search, so I cannot say if one is kept.)
- The top still showed the old answers of the other tab, the four "nothing to
  do in Standard" lines and the red "sync policy" line, before I had done
  anything here.
- `Update` with no league chosen said, in red, "Update refreshes the league
  the window stands in: choose a league first". I then chose one, and the
  line stayed.
- The friendly first screen, with character names, was not offered again.

At sign-in the window had said "session will not survive a daemon restart", so
I would expect to sign in again on a real next day; I could not check.

### T8 — As a new player

Three things I wanted and could not do:

1. See my stash as it is now, after trading. `Update` would not fetch (T5).
2. Get my Path of Exile 2 character. The window sent me to a terminal (T6).
3. Get back to the first screen, where every league was offered with my
   characters beside it. The league box now holds only the two Standards, and
   its "Choose a league" entry cannot be picked (it is a disabled option)
   [javascript_tool]. `Rehearsal` and `Hardcore`, listed there under "2 other
   leagues" [read_page], are out of reach.

I also typed "helmets with cold resistance" in `Query`, which says nothing
about what it takes. It answered "`helmets` alone is never guessed: say what
it is", with four suggestions such as `class:helmets`. That helped a little,
but left me to learn a language. `Type Filters` has a plain "Item Category"
list with `Helmet`, which is the better way for me.

Every sentence I did not understand, or that used an unexplained word, whole:

- "no account is listed in /Users/tom/seat-worlds/first-run-2026-12/page-opus/store/mock (provider mock) — click Sign in"
- "(this window opens no browser: open the link above in your browser)" (I was
  reading it in a browser)
- "warning: keyring unavailable: disabled by ACQ_NO_KEYRING; session will not survive a daemon restart"
- "applying 3 requests as job 5"
- "applying 7 requests as job 9"
- "job 9 (00000000-0000-4000-8000-02095486386f): 4/7 done, 3 waiting"
- "applying 7 requests as job 17"
- "job 17 (00000000-0000-4000-8000-02095486386f): 7/7 done; submitted 2s ago, started 2s ago, finished 1s ago"
- "job 17 done: 7 requests (jobs 18–24), 7 done"
- "changed: +49 added at 13 locations since the apply started; 17 responses recorded"
- "left: nothing — every covered entry is fresh"
- "nothing to do in Standard: covered entries are fresh (under 1d) or do not need fetching"
- "facts: stash listed 20s before the plan; characters listed 36s before the plan; plan made 0s ago"
- "skipped 15 tabs: 14 fresh, 1 folder — container only"
- "skipped 2 characters: 2 fresh"
- "the sync policy covers no league on realm poe2, so not Standard: a policy set with `acq policy set` covers a league"
- "Update refreshes the league the window stands in: choose a league first"
- "This search is not run until Query can be read: `helmets` alone is never guessed: say what it is"
- "name:howl or typeline:howl"

## Faults, worst first

1. **After the first league, no other can be downloaded from the window.**
   T6. I chose `Standard (poe2)` and pressed `Update`; it refused and named
   `acq policy set`, a terminal command. It should download, as the first
   screen's button would have. The first screen never came back: not in a new
   tab, not after a new sign-in.
2. **`Update` does not update.** T5. I pressed it after "trading"; it said
   "nothing to do in Standard" because everything was under a day old. It
   should fetch when I ask, or offer a button to fetch anyway.
3. **A finished-looking `0` for a tab still arriving.** T3. Halfway through,
   `Uniques` was bold with `0`; it ended at 9. It should have said "not
   updated yet", as `Maps` did.
4. **One league's answer stays above another.** T6, T7. After I switched to
   Path of Exile 2 the top still said "nothing to do in Standard", above
   "No tab or character of this league has been updated yet." The lines also
   showed in a new tab, and "choose a league first" stayed after I had
   chosen. They should clear, or say which game they are about.
5. **The sign-in link is not a link.** T1. A four-line address in plain text,
   no copy button. It should be clickable.
6. **The list moves under the pointer as the download talks.** T3. New status
   lines pushed the list down about 42 pixels and my click opened another
   tab. The status area should keep its height.
7. **The status is written for the tool's maker.** T2, T5. Job numbers, a long
   id, "covered entry", "facts", "plan". It should say "Standard is complete:
   49 items".
8. **The league is not remembered at the bare address.** T7. It asked again,
   though it showed my account.
9. **`Uniques` and `Maps` open to codes.** T4. `u001`, `m001` in place of
   names. This may be the invented stash rather than the tool.
10. **`Sign in` stays after signing in.** T1. Same label, beside my name, no
    sign-out and no word on what pressing it again is for.
11. **The item panel outlives the list.** T4. After searching `howl` the panel
    still showed the Mirror Shard, no longer listed.

## What the help and the window did not say

- That `Update` skips anything under a day old, and how to insist.
- That the first screen's league pick is the only one the window lets you
  make, and that another needs `acq policy set`.
- When each tab was last downloaded.
- What Acquisition is, what it keeps, and where, before it asks for a login.
- What "sync policy" is; the help uses it twice and never explains it.
- What `Query` accepts, and what `Price` holds (it was empty in every row I saw).
- What `Stop` keeps and how to go on after it.
- What pressing `Sign in` a second time does.

## The tool's own words

"sync policy", "covers" / "covered entry", "fresh", "the plan", "facts",
"apply" / "applying", "job 17 (jobs 18–24)", "requests", "responses
recorded", "locations", "listed", "container only", "realm", "poe2" and "pc"
(the first screen says "Path of Exile 2", the league box "poe2"), "keyring",
"ACQ_NO_KEYRING", "daemon", "session", "provider mock", "store", "the league
the window stands in", "typeline", "line(template:helmets)", "case aside" (in
the tooltip "by name, A to Z, case aside"). From the help: "acq refresh
--apply --to-end", "acq auth", "uuid".

## What I would ask of the tool

1. Let `Update`, or the league box, download any league I have.
2. Offer "Fetch again anyway" where it says there is nothing to do.
3. Bring the first screen back behind an "Add a league" entry.
4. Say the outcome in one plain line, with the job details folded away.
5. Show each tab's age, and never a `0` for one not fully here.
6. Make the sign-in address a link, with a copy button.
7. Name no command in the window that the window cannot do itself.

## How it felt to wait

Nothing was slow. Sign-in came back within a second or two, the league lookup
took a moment and said so, and the whole of Standard took under ten seconds.
Items appearing as they came felt good. What was hard was the movement: the
list jumped as status lines came and went. "This can take a while" was honest
but gave no idea how long or how much was left.

## What I read or ran outside the world

No file outside `W`, no web search, no command against the tool. In `W` I
read the three files and my own report. Two departures, both small:

- I appended T1 to T7 to this report with shell `cat` rather than the file
  tool the brief names, and listed its headings once with `grep`. Nothing else was
  run in a shell.
- The browser itself saved its screenshots in its own results folder outside
  `W`; I neither chose that nor opened them there.

I opened the window's address, and the two sign-in links it showed me, each
of which led to its "The browser's part is done" page. The JavaScript tool
only read the page. League choices and the `Query` text were set with the
pane's form tool.

## Left out

- Using `Stop` (T3), and opening an arrived tab during a download.
- Path of Exile 2 items (T6) and a real refresh of Standard (T5): refused.
- A real next day, with the program closed and started again.
- `Look again`, `By Item`, `Add a search`, adding a column, and all filter
  groups but `Type Filters`, which I only opened.

## Which answers I would not bet on

- That everything in Standard arrived: only the tool's own numbers say so.
- That `Update` works after a day: my reading of "under 1d", not seen.
- That there is no hidden way to force a fetch. I read tooltips and tried one
  right click, not every key.
- That Path of Exile 2 would have downloaded from the first screen: it offered
  to, and I picked the other.
- The clicks that missed: I aimed from a picture a few seconds old. A person
  is quicker to see the page move, though it did move.
- My times are reckoned, not measured.

## Which claims rest on my own knowledge of the game

- That a character's items are split between worn and carried, and that a
  player would want to know which.
- That `u001` and `m001` are not names a player sees in the unique and map
  tabs.
- That a stash changes within a day through trading, so a day-old copy is
  stale (the brief says I traded).
- That the item panel "reads like the game's".
