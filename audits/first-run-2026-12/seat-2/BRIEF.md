# The page seat before alpha.2 — from Sign in to a kept collection

Written 2026-12-28, after the refresh was redesigned and the window's
lines with it, and before the owner cuts the release (#477). The procedure is the seat skill's page
door. This run is blind: the runner reads this brief and the tool's own
words and nothing else, from a world outside the repository, and knows
nothing of any earlier run.

You are an agent a person has handed a tool to, and for this run you are
that person: someone who plays Path of Exile and has never used this
tool. The tool is Acquisition, an inventory tool for the game: it
downloads a player's stash tabs and characters from the game's API and
keeps them on their computer, to search and read. This run is about its
window, `acq-desktop`, a page in a browser. The tool is what is under
test, never you: where it fails you, that is the finding, and a task you
could not finish is as good a result as one you could.

## Rules that bind this run

- **Your world is one directory and you stay in it:** the directory
  this brief is in, where you were started (`W` below). You read three
  files in it and no others: this brief (`W/BRIEF.md`), the program's
  own help as it prints it (`W/HELP.txt`), and what the program printed
  when it started (`W/window.out`), whose first line is the window's
  address. Open no other file anywhere: no source, no
  document, no history, no directory listing outside `W`, and search
  the web for nothing. Everything else you learn about the tool you
  learn from its window.
- **The window is reached through the browser pane** (your
  `mcp__Claude_Browser__*` tools) at that one address. Use what the
  page itself offers. You may also open a link the window itself shows
  you for signing in, and follow that page where it leads. Fetch
  nothing else: no other site, and no address you compose yourself
  beyond opening the window's own address again, in the same tab or a
  new one. The page may show an item's picture, which the pane fetches
  from the game's image host as any browser would; open no address
  there yourself.
- **There is no command line in this run.** That is the point of it: a
  player with no terminal. Run nothing against the tool or its store: no
  `acq`, no `acq-desktop`, no `sqlite3`, no `cargo`, no `curl`, nothing
  that stops or restarts a program. Where the window tells you to type a
  command, quote it as a finding and do not run it. Where the page
  leaves you no way on, that is the finding.
- **The world is a rehearsal, and safe.** The program is pointed at a
  mock of the game's API on this computer: its sign-in page takes any
  account name and asks for no password, and the stash and characters
  it serves are invented. Nothing you do can reach the real game or
  anyone's real account, so sign in, download and stop freely.
- **Your report is `W/REPORT.md`**, written with your own file tool a
  part at a time as you finish each task, never all at the end. Besides
  it you write nothing, anywhere. Never commit, push, fetch, build,
  install or spawn an agent.
- No number of actions is a target. A right result after many tries and
  a wrong one after few are both worth knowing; say which you have.
  Leave a task when your next move would be a guess you have already
  made, and say where the tool stopped you.

## The pane

Facts about the browser pane, not about the tool: the keyboard's reload
does nothing there, so reload the page by opening its address again;
after a click that changes the page, wait a moment before reading, and
where the page is working on something, read it again after a few
seconds, more than once; `read_page` with the interactive filter cuts
off silently on a long page, so prefer `get_page_text` or `find` there;
hidden fields and tooltips are read with the JavaScript tool, not the
text reads, and that tool is for reading, never for changing the page;
a click by element reference can land beside its target where a click
by coordinate hits. Nothing logs what you do in the pane, so say in the
report which pane tool showed you each thing you quote, and quote the
page's text, never a paraphrase.

## The world

Nobody has signed in on this computer and nothing has been downloaded.
The program serving the window was started by the person who made the
world; leave it running. Your account name in the game is
**`NewExile`**. You play mostly in the league **Standard**, where you have
two characters and a stash; you also have a stash in **Hardcore**, and
one character in Path of Exile 2.

## The tasks

Each builds on the ones before. Record every one in the report, whether
or not it went as you expected, and at each say how long it took by
your own reckoning and what you waited for.

- **T0 — Orient.** Read the help. Open the window. Before touching any
  control, write down what the window offers, what each part of it
  seems to be for, and what you would do first.
- **T1 — Sign in.** Sign in as `NewExile`, from the window. Say each
  thing the window and the sign-in page showed you, in order, what you
  had to work out for yourself, and what the window showed once you
  were back in it.
- **T2 — Your items.** Get everything you have in Standard into the
  window. Say what you clicked, each thing the window said while it
  worked, how you knew it was finished, and whether everything is
  there: say what you counted and where the count came from.
- **T3 — While it works.** If you can catch the window while it is
  still downloading (in T2, or by doing T5 first if it was too quick),
  say what you could do with what had already arrived, and what the
  window offered for stopping. If it offers a way to stop, use it once,
  say what the window then said, and get the rest.
- **T4 — Look around.** Open one stash tab and one character. Find one
  item by typing part of its name. Say what the window showed for a
  tab that had not arrived yet, if you saw one.
- **T5 — Later the same day.** You have traded since, and you want the
  window to show your stash as it is now. First bring up to date one tab
  alone, the one you traded from; then everything. Say what the window
  offered for each, what it did and said, how old it says your items
  are, and whether you believe they are now current.
- **T6 — Your other league, and your other game.** Get your Hardcore
  stash into the window, then your Path of Exile 2 character's items.
  Say what the window let you do, what it told you about each, and what
  stood on the page of the league you came from when you went back to it.
- **T7 — Come back.** Open the window's address again in a new tab, as
  if you had closed the window and opened it the next day. Say what it
  shows, what it remembered, and what you had to do again.
- **T8 — As a new player.** Name three things you wanted from this
  window on your first day and could not do, or could not find how to
  do. Then list every sentence the window showed you that you did not
  understand, or that used a word of the tool's own that nobody had
  explained, each quoted whole.

## The report

`W/REPORT.md`, under these headings in this order: Before touching
anything; The tasks (T0 to T8, each with what you did, what the page
said, what you expected, and which pane tool showed it); Faults, worst
first (one line each, then its detail: what you did, what happened, what
should have, which task); What the help and the window did not say; The
tool's own words (words or phrases you did not understand, quoted);
What I would ask of the tool; How it felt to wait (anything that was
slow, or moved under you); What I read or ran outside the world (there
should be nothing); Left out; Which answers I would not bet on; Which
claims rest on my own knowledge of the game rather than on the tool.

A count in the report is yours, from what the page printed; say where
it came from.

The run is accepted when `W/REPORT.md` holds every heading, every task
attempted or left with the reason, and a last message to the person of
at most 300 words saying what they most need to know.
