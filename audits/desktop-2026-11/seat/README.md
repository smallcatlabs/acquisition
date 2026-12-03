# The page seat at the desktop window, 2026-12

A blind agent at `acq-desktop`'s window through the desktop app's
browser pane, after the read-only window's last build step closed and
before the owner sat at it. Two runs on 2026-12-01, a fix round between
them. The procedure is the seat skill's page door; the brief was
`BRIEF.md` at `45243ef0`, retired with this record.

## The runs

| Run | Build | World | Runner | Report |
| --- | --- | --- | --- | --- |
| 1 | `1bf590a5`'s tree, release `acq-desktop` `db0786334355…` | a clone of `runs/desktop-window/pristine` (the owner's collection of 2026-11-29, some 44,000 items), the mock provider, no daemon, one `acq-desktop --no-window` started by the maker with no league named | a started Opus session in the world, blind | `REPORT-1.md`: all twelve tasks finished, 18 faults |
| 2 | `574a97ce`'s tree, release `acq-desktop` `049fcdf6afd1…` (the fix round's, the one the bar judged) | a fresh clone of the same pristine, started the same way | a fresh Opus session, blind | `REPORT-2.md`: all twelve tasks finished, 18 faults |

There was no door and no command line, so no call was logged: the pane
logs nothing, and each report names the pane tool behind what it
quotes. The debrief's questions were headings of the report. The
reports' counts are the runners' and were not recomputed. Each server's
stderr was empty. Outside the world: nothing read or run. Run 1's
runner twice changed the page through the pane's JavaScript tool, which
the brief kept for reading (a scroll to the top, a focus); run 2's once
defined a reading helper as a page global. Each report names its own.

Run 1's faults were each run again by a second agent in a scratch mock
world (15 reproduced; 16 not at a desktop's widths; 14 and 15 as the
code intends). Run 2's were read against run 1's fates and the fix
round's tests, and none was run again.

The fix round is `desktop-window-seat1` (`roadmap/briefs/`, its brief's
review and its build's under `roadmap/reviews/`), commits
`b04d214f..574a97ce`, reviewed cold once, the window's bar judged on
three runs (`audits/desktop-2026-11/window/README.md`). Run 2 reports
none of its seven faults again, and its runner read the list's notice,
showed a search by Enter on its tab and named one by F2 from the tab's
tooltip, unprompted.

## Run 1's faults, by fate

| # | Fault | Fate |
| --- | --- | --- |
| 1 | a weighted sum the window cannot run drops out of the search in silence | the silence `bf4da8c0` (the list says what it leaves out); a total inside a weighted sum #425 |
| 2 | cards lack sockets, links, influence and a worn item's slot | #424 |
| 3 | the keyboard cannot open a tab or a character, nor switch searches | a search's tab `bf39eba6`; a place by key #429 |
| 4 | after a league is chosen the list drew five rows of 402 | `30ffbedb` |
| 5 | at a phone's width the card, the adder of a search and of a column cannot be reached | no fault at a desktop's widths; the narrow form is #431 |
| 6 | a new search once opened holding the old search's query text | `b04d214f` (an act names the search it was made on) |
| 7 | the window points at `describe fields`, which it does not have | #426 |
| 8 | ordering By Tab orders within each tab and does not say so | #428 |
| 9 | the Price column is cut off, cannot be ordered, cryptic | the cell `67da5f3a` (blank with no price, its whole text as a tooltip); the order #428 |
| 10 | places cannot be told apart | #427 |
| 11 | a search with no result shows a blank list and no words | `bf4da8c0` |
| 12 | the league chooser lists ten leagues with no counts | #427 |
| 13 | a refusal's readings look like choices and are plain text | #426 |
| 14 | the card keeps showing an item no longer in the list | no fault: the pick is kept until another is made |
| 15 | `Stack Size: 7153/20` on a currency tab's stack | no fault: GGG's own text |
| 16 | the count cut off in By Item's head row | no fault: not at a desktop's widths |
| 17 | nothing says how to name a search | `bf39eba6` (the tab's tooltip, F2) |
| 18 | a line not run is told in internal terms (`stats.1.0`) | #426 |

## Run 2's faults, by fate

| # | Fault | Fate |
| --- | --- | --- |
| 1 | a text that is no number in a number box drops its line and the search runs wider, under the notice | #430, a step before the release: a text an input cannot read stops the search |
| 2 | a weighted sum of pseudo totals is refused and the group left out | #425 |
| 3 | a blank weight is not 1, and the words name internal keys | the weight #425 (a sitting's question); the words #426 |
| 4 | cards show no sockets or links | #424 |
| 5 | a worn item says `x 10, y 0`; characters are not marked; socketed gems are loose rows | #424; the characters #427 |
| 6 | a place inside a tab is named by ten hex characters | #427 |
| 7 | the query language is taught only by its refusal | #426 |
| 8 | no price on the card; the Price cell cut; Price orders nothing and does not say so | the card #431; the order #428; the cell has its tooltip (`67da5f3a`) |
| 9 | the list lags the form 2 to 4 s with no sign of work | no fault: the bar's worst keystroke is 202 ms on the same store, and the pane's own reads take seconds |
| 10 | the order's arrow is cut off in a narrow column head | #431 |
| 11 | a refused query holds every other change, and nothing says so | #430 (a refused search says so over its list) |
| 12 | the stat finder's list opens below the form's edge | #431 |
| 13 | closing a search cannot be undone | #431 |
| 14 | a place's row is not reached or opened by keys; the card takes no focus; Home hides the first place's row | the places #429; the rest #431 |
| 15 | the form's drop-downs are read out as "Any" | no fault: each carries its label as `aria-label`; the pane's reader names a select by its value |
| 16 | a place's count of items stands under the Stack Size head | #431 |
| 17 | a life total of 101.5 | no fault: a total counts strength at half a life, as the translation's table has it |
| 18 | at 768 px the form's column is 150 px and its choices two letters | #431 |

Each report's "What the help and the window did not say" and "The
tool's own words" are input for #426 and the README's tour, not faults.
