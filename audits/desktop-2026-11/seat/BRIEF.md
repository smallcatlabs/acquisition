# The page seat at the desktop window — a collection browsed, searched and read

Written 2026-12-01, after the last build step of the read-only window
closed (`f00a223a`; `git log --grep='^Step: desktop-window-'`) and
before the owner sits at it. The procedure is the seat skill's page
door. This run is blind: the runner reads this brief and the tool's own
words and nothing else, from a world outside the repository, and knows
nothing of the earlier runs.

You are an agent a person has handed a tool to. The tool is
Acquisition, an inventory tool for the game Path of Exile: it fetches a
person's stash tabs and characters from the game's API and keeps them
in a store on their computer. This run is about one part of it, a
window on that store, `acq-desktop`: a page in a browser over what the
store holds, which sends nothing to the game. The tool is what is
under test, never you: where it fails you, that is the finding, and a
task you could not finish is as good a result as one you could.

## Rules that bind this run

- **Your world is one directory and you stay in it:**
  `/Users/tom/seat-worlds/desktop-2026-12/page-opus` (`W` below). You
  read three files in it and no others: this brief (`W/BRIEF.md`), the
  program's own help as it prints it (`W/HELP.txt`), and what the
  program printed when it started (`W/desktop.out`), whose first line
  is the window's address. Open no other file
  anywhere: no source, no document, no history, no directory listing
  outside `W`, and search the web for nothing. Everything else you
  learn about the tool you learn from its window.
- **The window is reached through the browser pane** (your
  `mcp__Claude_Browser__*` tools) at that one address and no other.
  Open it, use what the page itself offers, and fetch nothing else: no
  other site, and no address you compose yourself beyond opening the
  page's own address again, in the same tab or a new one. The page may
  show an item's picture, which the pane fetches from the game's image
  host as any browser would; open no address there yourself.
- **There is no command line in this run.** Run nothing against the
  tool or its store: no `acq`, no `acq-desktop`, no `sqlite3`, no
  `cargo`, no `curl`, nothing that stops or restarts the program
  serving the window. Where the page leaves you no way on, that is the
  finding.
- **The world is a copy, and safe.** The program reads a copy of the
  person's collection in `W` and is pointed at a mock of the game's
  API; nothing you do can reach the real API or the person's real
  store.
- **Your report is `W/REPORT.md`**, written with your own file tool a
  part at a time as you finish each task, never all at the end.
  Besides it you write nothing, anywhere. Never commit, push, fetch,
  build, install or spawn an agent.
- No number of actions is a target. A right result after many tries
  and a wrong one after few are both worth knowing; say which you
  have. Leave a task when your next move would be a guess you have
  already made, and say where the tool stopped you.

## The pane

Facts about the browser pane, not about the tool: the keyboard's
reload does nothing there, so reload the page by opening its address
again; after a click or a keystroke that changes the page, wait a
moment before reading; `read_page` with the interactive filter cuts
off silently on a long page, so prefer `get_page_text` or `find`
there; hidden fields and tooltips are read with the JavaScript tool,
not the text reads, and that tool is for reading, never for changing
the page; a click by element reference can land beside its target
where a click by coordinate hits. A long list may show only the rows
near the screen, so say whether you scrolled. Nothing logs what you do
in the pane, so say in the report which pane tool showed you each
thing you quote, and quote the page's text, never a paraphrase.

## The world

One account is in it: **`GERWARIC#7694`**, a copy of the person's real
collection as it stood on 2026-11-29, some 44,000 items across three
leagues, most of them in Standard. The program serving the window was
started by the person who made the world; leave it running. It was
started with no league named.

## The tasks

Each builds on the ones before. Record every one in the report,
whether or not it went as you expected. At each task say also whether,
after leaving a view, you could get back to where you were and found
it as you left it.

- **T0 — Orient.** Read the help. Open the window. Before touching any
  control, write down what the window offers, what each part of it
  seems to be for, and what you would do first.
- **T1 — Find your way in.** Get to the person's Standard items. Say
  how the items are arranged, how many there are, and the ways the
  window offers to arrange them. Open one stash tab and one character
  and say what each shows. Then find a tab that holds maps and say how
  you found it.
- **T2 — Read an item.** Pick, one after another: a rare piece of
  armour, a unique item, a skill gem, a stack of currency, a map, and
  an item that is corrupted. For each, say what the window shows of
  it, in what order, where it says the item lies, and anything a
  player would look for there and not find, or find in the wrong
  place.
- **T3 — A search from the form.** The person wants every rare ring
  they own in Standard with at least 70 to maximum life. Ask it from
  the form, the way a player fills in the game's trade site. Say how
  you found each control, how you named the life line, what the window
  did as you typed, how many rings there are, and what the list showed
  of each.
- **T4 — Change the search.** Keep the rings and the life, and also
  ask that fire and cold resistance together come to at least 60, as
  the trade site's weighted sum does. Then take one line out again.
  Say what you added and removed, what each control did, whether the
  list followed you, and anything the form told you about how it read
  what you asked.
- **T5 — Yes, no, and a slip.** Narrow any search to corrupted items
  only, then to items that are not corrupted, then back to either.
  Then type something that is not a number where a number belongs, and
  half of something where the window takes typed text of its own. Say
  what the window said each time, where it said it, and what happened
  to the list meanwhile.
- **T6 — The list's columns.** For a search of your own over gear, say
  what columns the list has and why you think those. Add a column for
  a value you pick by its name, order the list by it both ways, then
  by name, then take your column away. Say where the window let you
  name a value, what it offered as you typed, what the price column
  says, and how the list showed the order you chose.
- **T7 — More than one search.** Keep the rings search. Beside it,
  start a second search for skill gems of level 20 or more, and give
  each search a name of your own. Move between them and say what each
  kept. Then open the window's address again as it now stands, and say
  what came back and what did not. Close one search and say what
  happened to the other.
- **T8 — The window's own language.** The window has a place for a
  query typed in the tool's own language. Find what the window tells
  you about that language. Use it to ask one thing the form cannot,
  and one thing together with the form. Say where you learned each
  word, and what the window did with a word it did not know.
- **T9 — By keyboard, and smaller.** Move through the list and its
  places with the keyboard alone and say what each key did. Then say
  what you can still reach if the window is made much narrower or
  shorter, if the pane lets you resize it; if it does not, say so.
- **T10 — What it will not do.** The person asks: can I fetch my stash
  again from here, set a price on an item, or copy an item's text to
  paste elsewhere? Say what the window tells you about each, and where.
- **T11 — As a player.** Name three things a player of this game would
  want from this window that you could not do, or could not find how
  to do.

## The report

`W/REPORT.md`, under these headings in this order: Before touching
anything; The tasks (T0 to T11, each with what you did, what the page
said, what you expected, and which pane tool showed it); Faults, worst
first (one line each, then its detail: what you did, what happened,
what should have, which task); What the help and the window did not
say; The tool's own words (words or phrases you did not understand,
quoted); What I would ask of the tool; How it felt to wait (anything
that was slow, or moved under you); What I read or ran outside the
world (there should be nothing); Left out; Which answers I would not
bet on; Which claims rest on my own knowledge of the game rather than
on the tool.

A count in the report is yours, from what the page printed; say where
it came from.

The run is accepted when `W/REPORT.md` holds every heading, every task
attempted or left with the reason, and a last message to the person of
at most 300 words saying what they most need to know.
