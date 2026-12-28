# The page seat before alpha.2, 2026-12

A blind agent at `acq-desktop`'s window through the desktop app's browser
pane, as a new player with no terminal, after the refresh redesign and
before the owner cuts alpha.2 (#477, which asks for it). Two runs, both on
2026-12-28. The procedure is the seat skill's page door; the brief, the
runner's prompt and the world's making were `BRIEF.md`, `PROMPT.md` and
`WORLD.md` at `29060c5e6`, all three retired with this record.

## The runs

| Run | Build | World | Report |
| --- | --- | --- | --- |
| page-opus-2 | release `acq-desktop` `0735ea2a17dc…`, `acqd` `9779640fb2f8…`, before `29060c5e6` | an empty mock world on the Mac, a daemon allowed and nobody signed in, one `acq-desktop --no-window` started by the maker | `REPORT-1.md`: stopped at T1, the sign-in; no other task was reached |
| page-opus-3 | release `acq-desktop` `f1fd1b40eb0d…`, `acqd` `bf75d51cebe2…`, before `0154ce80c` | the same, made afresh | `REPORT-2.md`: signed in at the first try and had the 49 items of Standard and the Path of Exile 2 character; T6's Hardcore could not be reached; 11 faults |

**The first run stopped at its pane, not at the window.** It was started
as a chat with the world's folder shared into it. That pane is kept to
public hosts, and the desktop app's log says it dropped the sign-in's
redirect to the daemon ("Blocked redirect to private host on
public-hosts-only context"). The same binaries signed in through a real
browser. The skill now says to start a local session of the Code tab,
which is how the second run was started.

There was no door and no command line, so no call was logged; the reports
name the pane tool behind what they quote, and their counts are the
runner's. Fault 1 was checked in the code. Both worlds are torn down.

## The faults of the second run, by fate

The owner took all of them, 2026-12-28: "you may go ahead with whatever
changes you suggest, including the "now" and "later" ones as well as
whatever this report surfaces."

| # | Fault | Fate |
| --- | --- | --- |
| 1 | A second league cannot be reached once the first is chosen | fixed, `c039644c8`: every league the account's list names is in the box |
| 2 | Update says all is fresh and does not say how old it is | fixed, `c039644c8`: it says when the oldest was downloaded, beside the offer to download again |
| 3 | Nothing says how old the items are | fixed, `c039644c8`: each place, each league and the window |
| 4 | One long wait greys every button, unexplained | said, `c6beebdb8` (#711). A second refresh is not lined up behind the first: a window runs one, as a terminal does (C232) |
| 5 | Stop becomes Update under the pointer | fixed, `279774fe9` (#710) |
| 6 | The sign-in address is not a link | fixed, `0154ce80c`; a cancel beside it is the owner's question, #716 |
| 7 | Map and unique pages come a tab at a time | fixed, `206814998` (#712): offered in one click once the league has landed |
| 8 | How a download ended is lost if the league changes | fixed, `206814998` (#713) |
| 9 | The progress lines are the program's author's | fixed, `c6beebdb8` (#714): plain words, the terminal's under Details |
| 10 | After Stop, nothing says how to go on | fixed, `c039644c8` and `d683e6571`, for every frontend |
| 11 | "Find more like this" adds columns headed `line("# …` | fixed, `758027346` (#715) |

What the reports say the help and the window leave out: how to write a
Query is #426; the first line of an empty window, both runs' first
stumble, says since `0154ce80c` what to click and where the sign-in is.
