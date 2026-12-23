# The desktop window for a new player: the study's brief

2026-12-22. For a Fable session started in this worktree (branch
`study/player`, which never goes to `main`). You design; readers and
walkers under you (Opus) capture and count. Nothing you write is
built from until the owner has read it.

## Why this study

The owner sat at the desktop window on 2026-12-22, in the mock world.
His words (recorded on #582 and #302):

- The window "seems to work structurally" and is "a good technical
  mvp suitable for development, but it's not ready for users yet".
- Its text "is probably only comprehensible to you and me. It will
  make normal users confused and cause their eyes to glaze over."
- He is "not as concerned about the language and formatting of the
  text because that's easy to reshape or translate later."
- On an empty computer, after signing in: "I actually wasn't able to
  figure out if I needed to run a command line." Today he did: the
  window shows a paragraph naming the sync policy and a terminal
  command, and cannot take a new account to its first items.

His direction for the design:

- Most users will be new to Acquisition. He puts PoE2's players at
  about ten times PoE1's.
- The C++ app "was not exactly usable, had zero documentation, and no
  video tutorials", so its value as the model is "less than it would
  seem".
- Players know the concepts of the two games and of the trade sites.
  Only the PoE1 trade site has been analysed here; the PoE2 site's
  search is more limited, and there are no stash endpoints for PoE2
  yet.
- On the queue (#13, kept open): a player may want to see into what
  is being fetched, "e.g. if they have a tab they know they want
  refreshed early."

## The question

What does a player who has never seen Acquisition need the window to
be, from first start to the first thing of value, and then in daily
use? Structure and concepts first: what the window can do without a
terminal, what a player must learn, in what order. The wording is
later work; you supply its vocabulary, not its sentences.

## What you have

- **The window as it is.** Tonight's binaries are kept at
  `/home/tom/src/github.com/smallcatlabs/acquisition/runs/overnight-2026-12-22/bin/`
  (`acq`, `acqd`, `acq-desktop`; the commit is in `BUILT-AT`). Run
  them only in a mock world of your own, a directory under that
  `runs/overnight-2026-12-22/`, through
  `python3 -I tools/mock_world.py run <world> -- <program> …` (the
  mock-session skill). Do not build, and do not use `target/`: a
  build queue is rewriting it tonight.
- **Eyes.** `runs/overnight-2026-12-22/shot.py <address> <out> <seconds> <profile-dir>`
  opens an address in a headless browser through its debugging port
  and writes `<out>.png` and `<out>.txt` (the visible text). Start
  `acq-desktop --no-window` in a world; its first line of output is
  the address. Extend the script to click and type where a state
  needs it. Four states from tonight are in `sitting-shots/` beside
  it.
- **What the mock holds**: one league of 49 items in 15 tabs, three
  leagues listed, any username accepted at its login page. A refresh
  is three rounds of a second or two; a policy age of 20 seconds and
  two Updates makes the second wait up to five minutes on the mock's
  rate limit, which is how to see a wait and Stop.
- **What the project knows of the trade site**: `search/`,
  `decisions/trade.md`, `decisions/search.md`,
  `docs/design/network-ground-truth.md` and its trade appendix,
  `SURFACES.md`. What it knows of the window: `decisions/frontends.md`
  (C202 and after), `README.md`'s section "The window", and the
  earlier seats under `audits/desktop-2026-11/`.
- **The open issues about what a person meets**: #302, #13, #424,
  #426, #427, #428, #429, #431, #30, #324, #588, #589, #558.

## What to do

1. **Walk every state the window can reach**, as a new player would
   arrive at it: nothing on the computer; signed in with nothing
   fetched; a league chosen; a refresh running, waiting, stopped,
   failed; a second account; no session. Capture each. For each, say
   what a player is trying to do, what the screen offers, and where
   they must leave the window.
2. **Count the concepts.** Every noun and verb the window, its help
   and the README's window section put in front of a player. For
   each: does a player already know it from the game, from the trade
   site, or from nowhere? What is the smallest set a player must hold
   to get from start to items, today and in your design?
3. **Design the first run without a terminal.** Weigh at least three
   shapes that really differ, for instance: choosing a league is all
   a player ever does and the rest is a default; a list of the
   account's tabs with ticks, as the game's own stash is seen; a
   short guided start. Say for each what the player learns, what the
   window must be able to write (it writes nothing to the store
   today, and its first write is a ruling of the owner's, C168), and
   what it does to someone with 300 tabs and to someone with 4.
4. **Daily use.** After the first day: update, find, read an item,
   and #13's wish to fetch one tab first. What does the bar need to
   say, and what can it stop saying?
5. **PoE2.** With no stash endpoint, what can the window honestly be
   for a PoE2 player today, and what should a PoE2 player who opens
   it see? What in the design must not assume PoE1's shape?
6. **Where the trade site is the model and where it is not.** Players
   know its search form. Which of its habits does the window already
   meet, and which does it break?

Use what you know of interface design: a walk-through of each task
from the player's knowledge, recognition over recall, one primary
action a screen, progressive disclosure, the cost of every mode
switch. Agents are patient readers and do not glaze over, so do not
trust a walker's report that a paragraph was clear. Prefer what can
be counted: words on a screen, concepts needed before first items,
times a player must leave the window.

## What to deliver

`audits/player-2026-12/NOTE.md`, for the owner, at most 14,000 bytes,
in a player's words. Write long first, commit the long text, then
cut, naming what each cut lost. Screenshots beside it.

1. What a new player meets today, as a short walk with pictures.
2. The concepts, as a table: the tool's word, what a player would
   call it, where they know it from.
3. The first-run shapes you weighed, what each costs and buys, and
   the one you recommend.
4. Daily use, #13 and PoE2, each briefly.
5. The steps you would build, in order, each small enough for one
   brief, with what each needs ruled first.
6. His decisions, each as one question in plain words with the
   options really weighed (C203), in the order you would ask them.

## Limits

- Change nothing outside `audits/player-2026-12/` in this worktree.
  A plain fault you meet (the window does something wrong) may be
  filed as an issue with its labels; design is not filed, it goes in
  the note.
- **The owner's real store may be read, in place.** His words,
  2026-12-22: "I would like these sessions to be able to read my data
  directory without copying it. I have no prices I care about keeping
  and a fresh download doesn't take long, so I am fine accepting any
  risk." Read it with the kept binaries and no daemon:
  `env ACQ_PROVIDER=ggg ACQ_STORE_DIR=$HOME/.local/share/acq/store ACQ_NO_SPAWN=1 <bin>/acq …`,
  and the same before `acq-desktop --no-window`. Never through
  `mock_world.py run`, which clears those. As read that evening it
  holds one account, seven leagues, 354 tabs listed in Standard with
  one fetched (81 items), and no sync policy: the shape of a large
  account with few items, unless he has refreshed it since. A read
  rewrites the database's side files, which he accepts. His account's
  name and ids stay out of the note, the screenshots you commit and
  anything sent off this machine.
- On his store, click neither Update, Stop nor Sign in, and start no
  daemon: `ACQ_NO_SPAWN=1` holds that. A daemon may be running on it
  tonight: the owner asked for a download of Standard and Covens (no
  map or unique tabs) and of his two PoE2 leagues' characters, started
  the evening of 2026-12-22 by the session that wrote this brief. Read
  beside it and touch nothing of it; a Stop clicked in the window
  would cancel his download. A refresh of his store sends to GGG and
  is not this study's; every refresh you start is the mock's.
- No login to GGG.
- Fetch nothing from the trade sites, the forums or any third-party
  site: `SURFACES.md` governs those and tooling reads one only with
  the permission its row records (C79). What you know of PoE2 and its
  trade site from your own knowledge is welcome and is labelled as
  such, since nobody here has checked it.
- Stop the programs you start, by their process ids, and remove your
  worlds' daemons (`acq daemon stop` in each world) when you finish.
- Commit here as you go, on this branch, and push the branch. Never
  push to `main`.
