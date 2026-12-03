# The window's bar: its speed over the owner's stash

The record of `roadmap/briefs/desktop-window-w2b.md`. The desktop
window (`acq-desktop`, built in W2) is judged here by the spike's bar
(`audits/desktop-2026-11/spike/README.md`, "The bar" and "The scenarios",
taken as written), over a copy of the owner's stash. Then it is launched
once in a real Chrome on a Mac. The verdict leads. The bar taken again
after each later step is a section of its own, named for the step
("W3", "W3b", "W4a", "W4b", "W4c"), each before the last.

## Verdict

**The window meets the bar in three runs taken alone.** Every line the
headless runs judge holds in each run: a click to its card (worst 50
ms), a place opened or closed to its rows (worst 46 ms), a scroll drawn
at its place (worst 94 ms), and line 1, a keystroke to its list (a
burst's last within 81 ms, every one within 172 ms). Most of each act's
time is the ask, meaning the program's answer. The page's share is a few
tenths of a millisecond before the ask and a frame or less after it.
Line 1 holds, so no issue is filed. No line missed, so no fix was made
under decision 5.

**The launch holds**, after one fault the step found and fixed (below,
"The fix"). Over eight reloads, two of them in pairs, the program kept
answering. Each of the seven pages after the first sent `here` within 7
ms of the page before it leaving. Then the page was closed and the
program ended with success in 2.10 s, its browser gone and its profile
removed.

## The rulings this record reads by

The brief stays as committed. Three rulings of the designing session,
2026-11-29, answered what building found in it:

1. **A scroll** ends at the first frame after its event where its place
   is still in view and every row in view is drawn at its place and
   matches the document those rows came from. Its split names the ask
   whose document that frame drew; *before* is 0 where that ask was
   already in flight, and there is no ask where the rows were held
   (*held*). It is overtaken when the view leaves its place before such
   a frame. The tool times a wheel's scroll from the first `wheel` event
   since the scroll before it, and a jump from when the driver set the
   position.
2. **A keystroke whose edit another took the place of** before it was
   sent (the page merges edits of one input waiting side by side,
   `ask.js`) is overtaken, counted, not judged. Line 1b judges the
   keystrokes whose own text an ask carried.
3. **A page counts as loaded when the script that will say it leaves
   says it is there**; a document whose script never ran is in neither
   count. `GET /` restarts the grace and counts nothing. The fix below
   builds it, and the launch plays a pair of reloads sent back to back
   beside one a quarter of a second apart.

## The fix

The program counted a page as loaded at `GET /`. So a `GET /` that no
script followed (a reload cut short before `ask.js` ran, or anything
else that reads the URL) held the count of loads above the leaves for
good. A program that had started its browser then never ended once its
page closed: on a Mac, a hidden Chrome and a serving program left
behind. Reading the code found it; no launch had shown it. The test
`the_window_ends_when_its_page_has_gone_and_not_at_a_reload` reproduced
it first (the program never ended), and holds the fix: `ask.js` sends
`POST /here` as it starts, the mirror of `POST /bye`, and `GET /` only
restarts the grace (`b2b80d06`).

The grace must now cover a reload's gap from the old page's leave to
the new page's `here`. In the launch the gap was 3.0 to 7.0 ms for
each of the seven pages after the first, against a grace of 2 s. Each
old page left 1.7 to 10.5 ms after the next page's navigation began. `Presence`'s doc names the risk this takes
(`5a4f2a3e`): on a machine stalled past the grace between the two, the
window closes under a reload, and a relaunch restores it.

The runs before the fix, at `0327a131`, passed the same lines (worsts
52, 44 and 84 ms for lines 2, 3 and 4a); they are
`audits/desktop-2026-11/window/run-1.jsonl` and its two siblings at
`868fcb1d`, superseded by the runs here.

## What was measured

- **The product**: `acq-desktop` at `5a4f2a3e`, the step's last commit
  that changes the product (the fix, then `Presence`'s doc, which moves
  the source lines a binary carries). It was built with `cargo build
  --release -p acquisition-desktop`, and its binary's sha256 begins
  `88f835c370568d03`. `git diff 0327a131 -- crates/acquisition-desktop/src`
  is the fix and its comments: a route, a count and a beacon, none of
  them to time or log the page.
- **The tool**: `tools/window-bar.py` at `f7dc088e` for the three runs,
  the tool as its first two cold reviews' answers left it
  (`roadmap/reviews/desktop-window-w2b-0f9bef13.md`,
  `roadmap/reviews/desktop-window-w2b-fixes-23526a56.md`), and at
  `40a5babf` for the launch, which answers the third's finding on it
  (`roadmap/reviews/desktop-window-w2b-fixes-cbfb30d8.md`). `40a5babf`
  changes the launch alone; a run plays the same code at both. Its header says how a run times an act. No
  file of the page changed to be measured: the tool gives the page a
  script before its own, and that script waits on frames and reads the
  DOM.
- **The store**: `runs/desktop-window/pristine` (gitignored), a mock-world
  copy of the owner's account made by `seat.py setup` under his word of
  2026-11-29. A fresh `cp -cR` clone was taken for each run and for the
  launch. By Item over Standard lists 43,434 rows. No program opened the
  copy itself, and its hashes are equal before and after (below).
- **The machine**: an Apple M4 with 10 cores and 32 GB, macOS 27.2.1,
  Chrome 158.0.8127.88. Headless Chrome ran with its viewport set to
  1280 × 720 CSS pixels at a pixel ratio of 1. (The spike's was 1280 ×
  633 inside a 720-high window, so this list shows more rows and its
  asks want more.)
- **Alone**: the launch, then the three runs one after another from
  14:31 to 14:35 on 2026-11-29. At each run's start and at each
  scenario's end, no `cargo`, `rustc`, `cargo-nextest`, gate, other
  `acq-desktop` or `acqd` was running (the tool looks for each by name;
  its judge prints the result). The one-minute load average, sampled at
  each run's start and at each scenario's end, stood between 1.68 and
  3.46 (the highest at the end of run 3's keystrokes), from the owner's
  other applications.

## The runs

Each table is `python3 -I tools/window-bar.py judge run-<n>.jsonl`, the
run's lines committed beside this record. The times are milliseconds
from an act's input to the end of the frame that showed its answer.
*Before*, *ask* and *after* are the medians of the answered acts' split.
*Held* counts the scrolls answered from rows the page held. The
keystrokes are those of the keystrokes scenario and the clicks
scenario's typed query, 150 in all. The query box's prefixes are mostly
refused.

### Run 1

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 47 | 73 | 158 | 0.2 | 38 | 5.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 41 | 0.3 | 31 | 7.0 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 40 | 42 | 0.3 | 15 | 15 |
| scroll | 409 | 379 | 0 | 58 | 0 | 34 | 39 | 72 | 0.0 | 0.0 | 33 |
| jump | 10 | 0 | 0 | 0 | 0 | 70 | 80 | 80 | 1.0 | 56 | 11 |

### Run 2

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 48 | 73 | 172 | 0.1 | 38 | 5.5 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 40 | 50 | 0.3 | 32 | 7.0 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 35 | 39 | 0.3 | 14 | 15 |
| scroll | 464 | 429 | 0 | 67 | 0 | 27 | 42 | 67 | 0.0 | 0.0 | 26 |
| jump | 10 | 0 | 0 | 0 | 0 | 71 | 79 | 81 | 1.2 | 59 | 10 |

### Run 3

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 51 | 70 | 161 | 0.1 | 38 | 7.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 41 | 41 | 0.2 | 32 | 6.7 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 27 | 35 | 46 | 0.3 | 15 | 13 |
| scroll | 459 | 424 | 0 | 70 | 0 | 26 | 43 | 53 | 0.0 | 0.0 | 26 |
| jump | 10 | 0 | 0 | 0 | 0 | 76 | 83 | 94 | 1.2 | 59 | 14 |

### The two counts the rulings ask for

| | run 1 | run 2 | run 3 |
| --- | ---: | ---: | ---: |
| keystrokes answered | 52 | 52 | 52 |
| replaced before their ask was sent (ruling 2) | 22 | 22 | 22 |
| overtaken by a later answer | 0 | 1 | 1 |
| the wheel's scrolls answered | 409 | 464 | 459 |
| from rows held | 379 | 429 | 424 |
| on an ask in flight at their input (ruling 1) | 28 | 32 | 34 |
| on an answer come before their input, drawn after it | 2 | 3 | 1 |
| on an ask sent after their input | 0 | 0 | 0 |

The keystrokes replaced are those of the clicks scenario's query, typed
with no gap between keys: no burst of the keystrokes scenario had a
keystroke replaced. Ruling 1's case carries 28, 32 and 34 of the
wheel's answered scrolls, about one in fourteen: a scroll whose notch
came while an answer was on its way, and whose frame then showed rows
that answer had just put on the page. A few more (2, 3 and 1) came on
an answer whose last byte had arrived before the notch, drawn after it:
no part of their time is the ask's. A scroll's ask is the document
that first drew the row in view that came last, so rows the page sent
for again are not counted as new. The held rows stand behind the rest.

### The bar's lines

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 54: holds | 12 of 12, worst 71: holds | 12 of 12, worst 81: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 158: holds | 52 of 52, worst 172: holds | 52 of 52, worst 161: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 41: holds | 10 of 10, worst 50: holds | 10 of 10, worst 41: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 42: holds | 20 of 20, worst 39: holds | 20 of 20, worst 46: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 419 of 419, worst 80: holds | 474 of 474, worst 81: holds | 469 of 469, worst 94: holds |

`judge` exits 0 on each run: every scenario is there; every click,
opening, closing and jump played was answered; no burst's last
keystroke was overtaken or left unfinished; every judged frame showed
its document; and every split is a partition of its total. Line 4b, the frames of a steady wheel, is not
judged headless.

**Line 1's split.** A keystroke's median is 47 to 51 ms, of which the
ask is 38. Before it is sent, a keystroke waits 0.1 to 0.2 ms; after its
answer lands, its frame ends 5.0 to 7.8 ms later. The worst, 158 to 172
ms, is in each run the first keystroke, `t` into Name: its ask alone
took 151 to 166 ms, the first filter by name since the program started.
Every other answered keystroke ended within 88 ms.

**What the wheel showed, not judged.** The wheel sent 600 notches of 25
px in 10.01 s each run, and the list travelled 14,975 to 15,000 px.
62, 67 and 70 of its scrolls (467, 531 and 529 in the three runs) drew
a frame with rows in view not yet drawn, while the ask for them was out.
The longest such stretch was 100, 68 and 71 ms. Of those scrolls, 58 of
62 in run 1 and all in runs 2 and 3 were overtaken: the view moved on
before their rows came. Run 1's other 4 were answered once their rows
came, each within line 4a.

**The probe's own cost.** The script's work in a frame callback is
inside every time it measures: median 0.3 ms, worst 2.1 to 2.3 ms
across the runs' 702 to 745 frames. What it reads to name a scroll's
ask is read after the frame's end is stamped.

**The expansions scenario** opened five closed heads a round, not six:
before a sixth click, no closed head was left wholly in view. Two rounds
make 10 openings and 10 closings.

## The launch

`python3 -I tools/window-bar.py launch` exited 0 on this Mac, at
`40a5babf`, in Chrome 158.0.8127.88, after the three runs. The program
ran with no `--no-window` over a clone, its `--browser` a script that
runs the Mac's Chrome with a debugging port added. There were eight
reloads: reloads 3 and 4 a quarter of a second apart, reloads 5 and 6
sent back to back, the rest alone. After each reload or pair a new page
drew, the tool waited 4.5 s (more than twice the program's two-second
grace), and the program still answered an ask with 200. A script the
tool gives every page before its own notes when the page sends `here`
(its `sendBeacon` wrapped, so the send is seen whether or not the
request completes), and as the page leaves records into the tab's
session storage, in the launch's own profile, when its navigation began,
whether its own script ran, when it sent `here` and when it left. So
every page that came is counted, whichever reload made it, and the
launch fails closed: a page after the first whose script ran and sent no
`here`, or whose gap reaches the grace, fails it. Eight pages came: the
first, one for each reload alone, both of the quarter-second pair, and
one for the pair sent back to back. Whether that pair's first reload
reached the program as a `GET /` is not seen from outside it. Each of
the seven pages after the first ran its script and sent `here` 3.0 to
7.0 ms after the page before it left, and each leave came 1.7 to 10.5 ms
after the next page's navigation began. Then the page was closed. The
program ended with status 0 in 2.10 s: the browser outlives its window
on a Mac, and the program ended it once the grace had run. The browser's
main process was gone, no process of it was left, and the profile it was
handed was removed. The line is `launch.jsonl` beside this record.

## The launch on Windows

`windows-launch.ps1`, beside this record, held on 2026-12-02 (#412): run
by the owner at the desktop of a Windows VM (Windows NT 10.0.26300, x64,
KVM on his Fedora workstation), since a program started over ssh has no
desktop to open a window on. `acq-desktop` was built there at `7f7824a0`
(release, sha256 `6d24cb75…`), over a seeded mock world (Alice#1234,
Standard; no daemon, no keyring), with no `--browser`. The VM has Edge
and no Chrome, so `known_browsers` found Edge at its `Program Files
(x86)` path, and this launch is Edge's as well as Windows'. The program
printed its address and answered 200; an app window titled
"Acquisition" opened on a profile under `%TEMP%`, its launch 14 Edge
processes. The owner closed it by its close button. The program ended
with status 0, no Edge process of the launch was left five seconds on,
and the profile was removed, so the builder's accepted risk (a helper
holding the profile's files past the removal's retries) did not show.
The 0.15 s the script reports is not from the owner's click: it dates
the close from the moment Edge's window process went, which Edge holds
until the program ends it after the grace, as Chrome does on a Mac. The
eight reloads of the Mac's launch were not played here: the script
drives no page. The line is `windows-launch.jsonl` beside this record.

## The pristine's hashes

`shasum -a 256` of every file under `runs/desktop-window/pristine`, before
the first run and after the last, equal:

```
96c0b6f3ed1488512dffd7a84f530e64b825f88ea6edcb32f821d571b4cd1970  ./store/mock/GERWARIC_7694.db
1227580a3fad2bc18cb845463d82f5f3a7602069bcd17d0bd34174e34f3ee4d2  ./store/mock/accounts.json
f5896196e7ff09c35917163bfef6c91a1a65ec051fed3a1fbb49fce79ef0f1a5  ./store/mock/cac319d8-e65f-4afa-92be-1de85d620033.annotations.db
4255775d2261305f6a34187d7bfb58574704d46aac7b319b8361ab2d7be8f307  ./world.json
```

## W3: the form made from the trade site's filters

The record of `roadmap/briefs/desktop-window-w3.md`. The search form
became the trade site's own filters, made from the capture the search
ships, beside six lines of the window's own. The bar was taken again on
it, and the C++ app's filters are listed beside the lines that now state
them.

**The window still meets the bar in three runs taken alone.** A click
to its card took 50 ms at worst, a place opened or closed 39 ms, a
scroll drawn at its place 101 ms, a burst's last keystroke 77 ms and
any answered keystroke 166 ms. Each is inside the bar. Against the runs
above, taken before the form changed (50, 46, 94, 81 and 172 ms), the
scroll's worst is 7 ms higher and the rest are level or lower.

### Two rulings made as it was built

The brief stays as committed. Two rulings of the designing session,
2026-11-29, answered what building found in it:

1. **Which groups stand open** (the brief's decision 7). The brief let
   a click on a heading add or remove its group whatever the group
   held. A click on the heading of a group holding a text then changed
   the address and nothing drawn, and blanking the text afterwards
   closed the group under the fingers typing in it. The rule built: a
   group is open where it holds a text or is among those a person
   opened; an edit in a group opens it, as a click on its closed
   heading does; and a click on the heading of a group holding a text
   changes nothing.
2. **One teller of a line's trouble** (the brief's decision 2). A site
   filter is whole or not: a bound that does not read as a number
   takes its line out until it reads, and the line says so in the
   translation's words. The form before W3 kept the line's other bound.
   So with a maximum set, typing `-` on the way to a minimum of `-5`
   shows the list without that filter for one keystroke.

### What was measured

- **The product**: `acq-desktop` at `fb0e738c`, the step's last commit
  that changes the product, built with `cargo build --release -p
  acquisition-desktop`; its binary's sha256 begins `1c0eff655fa27ca6`.
  Each run's own lines say the tree was clean and name `1ade4c2b` as
  the last commit under `crates`, which changes test files alone.
  `fb0e738c` is the page's asker sending what waits whether or not an
  answer drew (#417). Two earlier sets of three runs passed the same
  lines and are superseded by the runs here: at `179b790f` (worsts 54,
  45 and 96 ms for lines 2, 3 and 4a; `w3-run-1.jsonl` and its two
  siblings at `d4305f2b`) and at `f9a116d2` (worsts 54, 44 and 81 ms;
  the same files at `5045923c`).
- **The tool**: `tools/window-bar.py` at `40a5babf`, unchanged. Its
  texts go into the form's `tab`, `name` and `query` inputs, which are
  the form's top row and kept their names. No scenario fills a filter
  of the site, so these runs do not time the trade translation. Apart
  from them, a fold of a form holding three site lines took about 20
  µs, the mean of 200 in a test build of `179b790f`, by a scratch test
  that was not kept.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 20:27 to 20:30 on
  2026-11-29. At each run's start and at each scenario's end no build,
  gate, test, other window or daemon was running (the judge prints it).
  The one-minute load average at those moments stood between 2.23 and
  4.68, and the fifteen-minute one near 5: the gate, a review and
  browser tests under load had run in the half hour before. That is
  busier than for the two sets these supersede (1.79 to 4.04), and the
  scroll's worsts here (101, 97 and 99 ms) stand above theirs.
- **The pristine copy**: `shasum -a 256` of every file under it, before
  the first run and after the last, gave the four lines of "The
  pristine's hashes" above, equal to each other and to that list.

### The runs

Each table is `python3 -I tools/window-bar.py judge w3-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 51 | 72 | 160 | 0.1 | 38 | 4.9 |
| click | 10 | 0 | 0 | 0 | 0 | 41 | 42 | 43 | 0.3 | 34 | 6.8 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 27 | 34 | 39 | 0.3 | 16 | 9.5 |
| scroll | 454 | 421 | 0 | 74 | 0 | 30 | 46 | 68 | 0.0 | 0.0 | 30 |
| jump | 10 | 0 | 0 | 0 | 0 | 81 | 100 | 101 | 1.1 | 62 | 14 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 52 | 73 | 166 | 0.1 | 38 | 4.8 |
| click | 10 | 0 | 0 | 0 | 0 | 42 | 43 | 50 | 0.3 | 34 | 6.9 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 34 | 36 | 0.3 | 18 | 13 |
| scroll | 460 | 436 | 0 | 77 | 0 | 22 | 38 | 62 | 0.0 | 0.0 | 22 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 94 | 97 | 1.2 | 63 | 10 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 52 | 77 | 156 | 0.1 | 40 | 5.4 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 40 | 42 | 0.3 | 33 | 6.7 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 27 | 33 | 34 | 0.3 | 15 | 12 |
| scroll | 382 | 346 | 0 | 52 | 0 | 34 | 40 | 55 | 0.0 | 0.0 | 33 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 86 | 99 | 1.2 | 60 | 11 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 72: holds | 12 of 12, worst 73: holds | 12 of 12, worst 77: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 160: holds | 52 of 52, worst 166: holds | 52 of 52, worst 156: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 43: holds | 10 of 10, worst 50: holds | 10 of 10, worst 42: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 39: holds | 20 of 20, worst 36: holds | 20 of 20, worst 34: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 463 of 464 within 100, worst 101: holds | 470 of 470, worst 97: holds | 392 of 392, worst 99: holds |

### The C++ app's filters, each beside the line that states it

The C++ app's search form has 38 filters (`acquisition-qt@da7b3cd4`,
`src/filters/filterspec.cpp`, read as claims). A site line is a filter
of the capture, named as the form names it; "runs" is its catalogue
row's word, and a row that is ambiguous runs with its sentence beside
it.

| C++ filter | The line that states it |
| --- | --- |
| Tab | own line `tab` |
| Name | own line `name` |
| Category | site line `type_filters.category`, runs |
| Rarity | site line `type_filters.rarity`, runs |
| Crit. | site line `weapon_filters.crit`, runs |
| DPS | site line `weapon_filters.dps`, runs (at 20 % quality, as the site's) |
| pDPS | site line `weapon_filters.pdps`, runs (at 20 % quality, as the site's) |
| eDPS | site line `weapon_filters.edps`, runs |
| cDPS | no line: the language has no chaos damage value (#416) |
| APS | site line `weapon_filters.aps`, runs |
| Armour | site line `armour_filters.ar`, runs (at 20 % quality, as the site's) |
| Evasion | site line `armour_filters.ev`, runs (at 20 % quality, as the site's) |
| Shield | site line `armour_filters.es`, runs (at 20 % quality, as the site's) |
| Block | site line `armour_filters.block`, runs |
| Sockets | site line `socket_filters.sockets`, its `min` and `max`, runs |
| Links | site line `socket_filters.links`, its `min` and `max`, runs |
| Colors | site line `socket_filters.sockets`, its `r`, `g`, `b`, `w` and `a`, runs |
| Linked | site line `socket_filters.links`, its `r`, `g`, `b`, `w` and `a`, runs |
| R. Level | site line `req_filters.lvl`, runs |
| R. Str | site line `req_filters.str`, runs |
| R. Dex | site line `req_filters.dex`, runs |
| R. Int | site line `req_filters.int`, runs |
| Quality | site line `misc_filters.quality`, runs |
| Level | site line `misc_filters.gem_level`, runs |
| Map Tier | site line `map_filters.map_tier`, runs |
| ilvl | site line `misc_filters.ilvl`, runs |
| Alt. art | site line `misc_filters.alternate_art`, does not run (#415) |
| Priced | own line `priced` |
| Unidentified | site line `misc_filters.identified` at No, runs |
| Influenced | own line `influenced` |
| Crafted | site line `misc_filters.crafted`, runs |
| Enchanted | own line `enchanted` |
| Corrupted | site line `misc_filters.corrupted`, runs |
| Fractured | site line `misc_filters.fractured_item`, runs |
| Split | site line `misc_filters.split`, runs |
| Synthesized | site line `misc_filters.synthesised_item`, runs |
| Mutated | site line `misc_filters.mutated`, runs |
| Mods | no line of this form: the stat filters are W4's |

Of the 38: 30 are site lines that run, one is a site line that does not,
five are own lines, one waits on a word of the language, and one is the
stat filters.

## W3b: the columns follow the search

The record of `roadmap/briefs/desktop-window-w3b.md`. The item list's
columns became Name, Price and each value the search in hand compares,
one list for the whole window, asked once of the query and the order
over every place of the league, and named on every stretch's ask.

**The window still meets the bar in three runs taken alone.** A click
to its card took 53 ms at worst, a place opened or closed 46 ms, a
scroll drawn at its place 96 ms, a burst's last keystroke 96 ms and any
answered keystroke 182 ms. Each is inside the bar. Against W3's runs
(50, 39, 101, 77 and 166 ms) a keystroke's ask is about 10 ms longer at
the median (49 ms against 38), the list of values asked beside the
counts of a new query; the other medians are level.

### What was measured

- **The product**: `acq-desktop` at `7acb2938`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `dabc7dc2a3cc86d2`. Each run's own lines say the tree was clean and
  name `7acb2938` as the last commit under `crates`. `d1c2b586` is the
  step's change of the product; `7acb2938` after it adds tests and a
  doc comment.
- **The tool**: `tools/window-bar.py` at `40a5babf`, unchanged. Its
  keystrokes type `pseudo.total_life>=70` and `rarity=unique ilvl>=80`
  into the query box, each of which compares a value, so each new query
  asks the list of values; its clicks run under `rarity=unique`, which
  compares none.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 22:41 on
  2026-11-29. At each run's start and at each scenario's end no build,
  gate, test, other window or daemon was running (the judge prints it).
  The one-minute load average at the first run's start stood at 6.30,
  after the release build and the step's tests, and fell to 1.83 by
  the third's.
- **The pristine copy**: `shasum -a 256` of every file under it after
  the last run gave the four lines of "The pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge w3b-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 59 | 84 | 149 | 0.1 | 50 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 51 | 53 | 0.3 | 34 | 5.8 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 33 | 43 | 46 | 0.3 | 15 | 18 |
| scroll | 424 | 399 | 0 | 60 | 0 | 22 | 40 | 50 | 0.0 | 0.0 | 21 |
| jump | 10 | 0 | 0 | 0 | 0 | 70 | 81 | 81 | 2.2 | 57 | 11 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 53 | 96 | 169 | 0.1 | 48 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 43 | 50 | 0.2 | 33 | 5.7 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 35 | 46 | 0.3 | 17 | 14 |
| scroll | 458 | 424 | 0 | 72 | 0 | 28 | 44 | 65 | 0.0 | 0.0 | 28 |
| jump | 10 | 0 | 0 | 0 | 0 | 78 | 84 | 89 | 1.2 | 60 | 9.5 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 56 | 83 | 182 | 0.1 | 49 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 51 | 0.3 | 33 | 6.1 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 26 | 34 | 42 | 0.3 | 17 | 12 |
| scroll | 385 | 354 | 0 | 52 | 0 | 34 | 40 | 55 | 0.0 | 0.0 | 33 |
| jump | 10 | 0 | 0 | 0 | 0 | 80 | 95 | 96 | 3.0 | 60 | 18 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 82: holds | 12 of 12, worst 96: holds | 12 of 12, worst 82: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 149: holds | 52 of 52, worst 169: holds | 52 of 52, worst 182: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 53: holds | 10 of 10, worst 50: holds | 10 of 10, worst 51: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 46: holds | 20 of 20, worst 46: holds | 20 of 20, worst 42: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 434 of 434, worst 81: holds | 468 of 468, worst 89: holds | 395 of 395, worst 96: holds |

## W4a: stat filters, picked by a finder

The record of `roadmap/briefs/desktop-window-w4a.md`. The form gained
a stat section: a stat is picked by a finder into a group of any kind
the trade site has, and the groups are folded into the one query the
search's translation reads. The bar was taken again on it.

**The window still meets the bar in three runs taken alone.** A click
to its card took 52 ms at worst, a place opened or closed 44 ms, a
scroll drawn at its place 89 ms, a burst's last keystroke 92 ms and any
answered keystroke 180 ms. Each is inside the bar. Against W3b's runs
(53, 46, 96, 96 and 182 ms) every worst is lower, and a keystroke's ask
is level at the median (49, 49 and 51 ms against 50, 48 and 49).

The bar's four scenarios add no stat line. They show that what the step
adds to every ask (a search's lines read from its address, the stat
section in every document) does not slow the window as it stood; how
long an ask takes under a stat group is not among the bar's lines and
was not timed.

**A line can name another by a place the form does not show** (#421).
Where a group is not run, its line and its stats can name another line
by its place in the site's query, which the form does not show and
which counts only the groups that hold a stat. A weighted sum with a
bound on one stat is told "its filter `stats.0.1` carries a bound of
its own, a guard with no representation", and each of its stats "its
group `stats.0` translates whole or not at all, and is unsupported".
The words are the search's trade translation's, which the window tells
as written; #421 asks the search to give the places a note names as
data a frontend can word.

Checked, by asking the window: whether such a note stands only on a
line that does not run. It does not, in one case. A Count group or a
weighted sum whose own minimum is above its maximum matches nothing
(the query is `false()`), and each stat of it, still read as running,
is told "its group `stats.0` matches nothing, whatever this filter
holds". Every other note of `translate.rs` that names a place is given
to a group refused whole or to a filter of one, neither of which runs.

These are the runs of `17e838c6`, the fix round that answered the
build's review and the step's last commit that changes the product.
Three runs of `972ff1b8`, the build before that round, passed the judge
too and stood here at `4e3c741b`, their lines beside them.

### What was measured

- **The product**: `acq-desktop` at `17e838c6`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `fe15f1f84ce18fb8`. Each run's own lines say the tree was clean and
  name `17e838c6` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `40a5babf`, unchanged.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 09:21 on
  2026-11-30. At each run's start and at each scenario's end no build,
  gate, test, other window or daemon was running (the judge prints it).
  The one-minute load average at the first run's start stood at 4.38,
  after the gate, the review and the release build, and fell to 1.95
  by the third's.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the step's first run and after its last gave the four lines of "The
  pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge w4a-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 77 | 21 | 0 | 57 | 88 | 180 | 0.1 | 49 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 41 | 52 | 0.3 | 33 | 5.9 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 27 | 39 | 42 | 0.3 | 16 | 10 |
| scroll | 459 | 424 | 0 | 70 | 0 | 29 | 46 | 54 | 0.0 | 0.0 | 29 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 81 | 83 | 1.2 | 58 | 6.7 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 57 | 92 | 178 | 0.1 | 49 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 40 | 0.3 | 33 | 5.7 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 34 | 40 | 0.3 | 15 | 14 |
| scroll | 460 | 430 | 0 | 71 | 0 | 22 | 38 | 59 | 0.0 | 0.0 | 22 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 83 | 85 | 1.2 | 59 | 11 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 60 | 88 | 159 | 0.1 | 51 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 41 | 41 | 0.3 | 33 | 6.2 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 34 | 44 | 0.3 | 15 | 16 |
| scroll | 459 | 423 | 0 | 72 | 0 | 28 | 46 | 66 | 0.0 | 0.0 | 28 |
| jump | 10 | 0 | 0 | 0 | 0 | 76 | 82 | 89 | 1.3 | 61 | 14 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 86: holds | 12 of 12, worst 92: holds | 12 of 12, worst 88: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 180: holds | 52 of 52, worst 178: holds | 52 of 52, worst 159: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 52: holds | 10 of 10, worst 40: holds | 10 of 10, worst 41: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 42: holds | 20 of 20, worst 40: holds | 20 of 20, worst 44: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 469 of 469, worst 83: holds | 470 of 470, worst 85: holds | 469 of 469, worst 89: holds |

## W4b: a column a person adds

The record of `roadmap/briefs/desktop-window-w4b.md`. A person adds a
column by typing a few words of a value in a finder after the list's
heads and picking it, and removes it by the control on its head. The
added columns stand after the ones the query compares, are kept with
the search through a reload by the ids of the value listing's entries,
and are headed in the trade site's words. A stat line's own column is
headed by its stat's text too. The bar was taken again on it.

**The window still meets the bar in three runs taken alone.** A click
to its card took 42 ms at worst, a place opened or closed 46 ms, a
scroll drawn at its place 103 ms (471 of 472 within 100 ms), a burst's
last keystroke 82 ms and any answered keystroke 180 ms. Each is inside
the bar. Against W4a's runs (52, 44, 89, 92 and 180 ms) a scroll's worst
is 14 ms longer, in one scroll of run 2, and the rest are level or
lower; a keystroke's ask is level at the median (51, 49 and 50 ms
against 49, 49 and 51).

The bar's four scenarios add no column. They show that what the step
adds to every ask (the added columns read from the address, a head's
four sources, the list's key over its values) and to the program's
start (every value of the listing made on the warm thread, so a first
ask of the column finder is answered from what is held) does not slow
the window as it stood. How long an ask takes with columns added is
not among the bar's lines and was not timed; a first ask of two letters
of the column finder took 0.45 s over a clone of this store with the
listing not yet made, and 14 ms with it made, each timed once with
`curl` against the debug build.

**What a person meets where a rule bends.**

- A column a person added that the query compares too stands once, at
  the query's place, headed by its form line; its × takes the add, and
  the column stays, the query's own.
- A column a person removed while the list is ordered by it stays, as
  the order's value, headed by the value's own text (for a stat,
  `sum(line("# to maximum Life" source=explicit).arg1)` and the like)
  and with no ×: the order holds the column, as an order by a value the
  query no longer compares holds one. Its head clicked until the items
  stand as they lie lets the order go, and the column with it.
- A second entry of the same value adds nothing. In this build 213
  values are read by two ids of the listing, all of them two stats,
  and 79 of those pairs have different texts (`+# to Armour` and `+# to
  Armour (Local)`): whichever is added first heads the column, and a
  pick of the other changes nothing.
- Eleven columns are the most a search holds (a row carries twelve
  values, the order's among them); a twelfth pick changes nothing. With
  the list full, the query's own values give way from their end.

These are the runs of `556b5a6a`, the step's change of the product.

### What was measured

- **The product**: `acq-desktop` at `556b5a6a`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `f51d0860b27fb4a8`. Each run's own lines say the tree was clean and
  name `556b5a6a` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `40a5babf`, unchanged.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 11:27 on
  2026-11-30. At each run's start and at each scenario's end no build,
  gate, test, other window or daemon was running (the judge prints it).
  The one-minute load average at the first run's start stood at 6.35,
  after the step's tests and the release build, and fell to 1.77 by
  the third's.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the first run and after the last gave the four lines of "The
  pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge w4b-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 58 | 85 | 168 | 0.1 | 51 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 41 | 42 | 0.3 | 32 | 6.3 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 34 | 46 | 0.3 | 17 | 13 |
| scroll | 393 | 371 | 0 | 58 | 0 | 21 | 41 | 56 | 0.0 | 0.0 | 21 |
| jump | 10 | 0 | 0 | 0 | 0 | 71 | 82 | 89 | 1.4 | 60 | 6.6 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 58 | 85 | 171 | 0.1 | 49 | 4.1 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 41 | 0.3 | 32 | 6.1 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 34 | 40 | 0.3 | 17 | 13 |
| scroll | 462 | 428 | 0 | 71 | 0 | 24 | 42 | 50 | 0.0 | 0.0 | 24 |
| jump | 10 | 0 | 0 | 0 | 0 | 78 | 98 | 103 | 3.8 | 60 | 17 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 61 | 85 | 180 | 0.1 | 50 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 40 | 0.2 | 32 | 6.1 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 31 | 36 | 40 | 0.3 | 15 | 14 |
| scroll | 460 | 426 | 0 | 72 | 0 | 24 | 40 | 62 | 0.0 | 0.0 | 24 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 93 | 96 | 1.5 | 61 | 10 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 82: holds | 12 of 12, worst 82: holds | 12 of 12, worst 78: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 168: holds | 52 of 52, worst 171: holds | 52 of 52, worst 180: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 42: holds | 10 of 10, worst 41: holds | 10 of 10, worst 40: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 46: holds | 20 of 20, worst 40: holds | 20 of 20, worst 40: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 403 of 403, worst 89: holds | 471 of 472, worst 103: holds | 470 of 470, worst 96: holds |

## W4c: searches added, named and closed

The record of `roadmap/briefs/desktop-window-w4c.md`. A person keeps
several searches in the window: the control after the tabs adds one,
a click on a tab shows it, a double click on its name puts the name in
a box, and the control on a tab closes its search. Each search has a
key of its own, made once and never again, and the searches, their
names and which is shown come back as they were after a reload. A
page that draws a document for another search lets go of everything
it held of the one before. The tabs are a pane of their own, at most
three lines tall, that scrolls itself. The bar was taken again on it.

**The window still meets the bar in three runs taken alone.** A click
to its card took 55 ms at worst, a place opened or closed 48 ms, a
burst's last keystroke 98 ms and any answered keystroke 176 ms. A
scroll or a jump drawn at its place held its line in each run, 9 in
10 within 100 ms and all within 250: its worsts were 126, 85 and 100
ms, the 126 one jump of run 1 (468 of its 469 within 100 ms). Each is
inside the bar.

**The scroll line's worst is the longest yet.** Over the steps before
it was 81, 96, 89 and 103 ms; here it is 126 ms in run 1 and 100 in
run 3, each one jump. Run 1 started at a load of 8.67, a minute after
the step's browser tests, and the load rose during run 3 (4.03 at its
start, 7.57 at its end), with nothing else running at any run's start
or scenario's end that the judge looks for. The runs do not say
whether the longer jumps are that load or the page. Against W4b a
click's median is 2 to 3 ms longer (42, 40 and 42 ms against 39, 39
and 39), and a keystroke's ask 3 to 5 ms (56, 51 and 54 ms against
51, 49 and 50).

Two earlier sets were taken on this step and passed the judge, each
named here by its worsts:

| Set | a click to its card | a place opened or closed | a scroll at its place | a burst's last keystroke | any answered keystroke | lines at |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| the build, `42d025b3` | 53 | 46 | 85 | 81 | 171 | `ae618d64` |
| the first fix of the tabs, `d3349b4e` | 52 | 43 | 97 | 88 | 160 | `a3bb4025` |

The first of those started at a load of 15.28, a minute after the full
gate.

The bar's four scenarios use one search and never switch. They show
what the step adds to every ask (the searches' keys read from the
address and written back, a tab per search in the document) and to
every draw (the tabs settled by key, the shown search's key compared)
as it stands beside the window before it. A switch of search was not
timed.

These are the runs of `1f967c3a`, the step's last change of the
product. The commit after it that pins the strip's reach by the wheel
(`414fd3bc`) changes a test and the test harness alone, so these runs
stand for the step and were not taken again.

### What was measured

- **The product**: `acq-desktop` at `1f967c3a`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `7fd842bb83c2a7a6`. Each run's own lines say the tree was clean and
  name `1f967c3a` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `40a5babf`, unchanged.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 07:44 (CST) on
  2026-12-01. At each run's start and at each scenario's end no build,
  gate, test, other window or daemon was running (the judge prints it).
  The one-minute load average at the runs' starts stood at 8.67, 3.99
  and 4.03.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the first run of each set and after the last gave the four lines of
  "The pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge w4c-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 64 | 98 | 176 | 0.1 | 56 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 42 | 53 | 54 | 0.2 | 35 | 6.7 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 34 | 45 | 0.3 | 17 | 13 |
| scroll | 459 | 430 | 0 | 75 | 0 | 31 | 46 | 68 | 0.0 | 0.0 | 31 |
| jump | 10 | 0 | 0 | 0 | 0 | 78 | 88 | 126 | 1.1 | 62 | 13 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 62 | 90 | 175 | 0.1 | 51 | 4.4 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 42 | 42 | 0.3 | 33 | 6.4 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 32 | 33 | 0.3 | 15 | 14 |
| scroll | 454 | 421 | 0 | 73 | 0 | 30 | 46 | 53 | 0.0 | 0.0 | 30 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 84 | 85 | 1.0 | 61 | 7.0 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 63 | 89 | 170 | 0.1 | 54 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 42 | 54 | 55 | 0.3 | 36 | 6.4 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 34 | 48 | 0.4 | 18 | 11 |
| scroll | 453 | 417 | 0 | 74 | 0 | 32 | 47 | 70 | 0.0 | 0.0 | 32 |
| jump | 10 | 0 | 0 | 0 | 0 | 80 | 92 | 100 | 7.7 | 64 | 4.9 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 98: holds | 12 of 12, worst 79: holds | 12 of 12, worst 79: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 176: holds | 52 of 52, worst 175: holds | 52 of 52, worst 170: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 54: holds | 10 of 10, worst 42: holds | 10 of 10, worst 55: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 45: holds | 20 of 20, worst 33: holds | 20 of 20, worst 48: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 468 of 469, worst 126: holds | 464 of 464, worst 85: holds | 462 of 463, worst 100: holds |

## W5: the item card in the game's order

The record of `roadmap/briefs/desktop-window-w5.md`. The card of a
picked item is its panel: the item's lines in the blocks and order of
GGG's own item template, the one the trade site draws an item in, held
to a committed extract of it
(`search/trade-query/data/item-template-2026-09-12.txt`). A rule
stands between two blocks, each line is coloured by its kind (a
property, an explicit line, a crafted one, a flavour text), a line of
two rows is drawn two rows high, and the head is coloured by the
item's frame. A unique's flavour, a gem's description and the help
line are on the card, and so are the words for an item's state
(Corrupted, Mirrored, Unidentified). The art is shown once it has
loaded. The card is made from the picked row's item as the window
already holds it, so the corpus is asked for no shown item to draw it.
The bar was taken again on it.

**The window still meets the bar in three runs taken alone.** A click
to its card took 52 ms at worst, a place opened or closed 45 ms, a
burst's last keystroke 90 ms and any answered keystroke 178 ms. Every
scroll or jump drawn at its place held its line in each run, all
within 100 ms: its worsts were 86, 93 and 96 ms, each one jump. Each
is inside the bar.

**The scroll line's worst, beside the load.** Over the five steps
before it was 81, 96, 89, 103 and 126 ms, the last on a loaded
machine. Here each run started at a one-minute load average under 3,
as this step's brief asks (2.66, 1.70 and 2.98), and its worsts are
86, 93 and 96 ms. A click's median is 39, 39 and 40 ms against W4c's
42, 40 and 42: the card is made from the row the window already holds
rather than asked of the corpus as a shown item, and the page keeps a
card it has drawn while the documents after it carry the same one.
The runs do not say which of those, if either, is the difference.

One earlier set was taken on this step and passed the judge, named
here by its worsts:

| Set | a click to its card | a place opened or closed | a scroll at its place | a burst's last keystroke | any answered keystroke | loads at its starts | lines at |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| the build, `90746763` | 53 | 41 | 97 | 82 | 182 | 2.83, 2.75, 1.73 | `d34b41f8` |

**What changed in the tool.** `tools/window-bar.py` held a click's
frame against the document's card by its name, each section's kind
and lines, and where the item lies; it now holds the name, the frame,
block by block each line's kind and text, and where the item lies.
Nothing else in it changed.

**The art in a run.** The owner's items carry their art's URL on
GGG's CDN, and the runs' browser asks for it as the card is drawn, as
it did at every step since W1; the card's lines are drawn without
waiting for it, so the time a click is judged by does not include it.

These are the runs of `741e0eaa`, the step's last change of the
product: the fix of where an unnamed source's lines stand when the
rule between the explicit and the bonded lines stands.

### What was measured

- **The product**: `acq-desktop` at `741e0eaa`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `db0786334355a599`. Each run's own lines say the tree was clean and
  name `741e0eaa` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `90746763`, its card
  comparison changed as above.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.88, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 10:50 (CST) on
  2026-12-01, each started once the one-minute load average stood
  under 3, a minute after a release build. At each run's start and at
  each scenario's end no build, gate, test, other window or daemon was
  running (the judge prints it). The one-minute load average at the
  runs' starts stood at 2.66, 1.70 and 2.98, and at their ends at
  1.70, 3.25 and 2.15.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the first run of each set and after the last gave the four lines of
  "The pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge w5-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 58 | 90 | 157 | 0.1 | 51 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 40 | 42 | 0.3 | 33 | 6.0 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 27 | 36 | 45 | 0.3 | 17 | 10 |
| scroll | 439 | 404 | 0 | 67 | 0 | 31 | 45 | 56 | 0.0 | 0.0 | 31 |
| jump | 10 | 0 | 0 | 0 | 0 | 74 | 82 | 86 | 1.2 | 58 | 9.9 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 64 | 95 | 178 | 0.1 | 54 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 43 | 44 | 0.3 | 32 | 6.3 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 33 | 44 | 0.3 | 15 | 16 |
| scroll | 384 | 360 | 0 | 62 | 0 | 22 | 40 | 51 | 0.0 | 0.0 | 21 |
| jump | 10 | 0 | 0 | 0 | 0 | 87 | 88 | 93 | 1.3 | 67 | 17 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 58 | 85 | 156 | 0.1 | 49 | 3.9 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 41 | 52 | 0.3 | 33 | 6.0 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 32 | 36 | 39 | 0.3 | 18 | 13 |
| scroll | 447 | 417 | 0 | 68 | 0 | 21 | 40 | 46 | 0.0 | 0.0 | 21 |
| jump | 10 | 0 | 0 | 0 | 0 | 74 | 88 | 96 | 1.2 | 60 | 12 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 90: holds | 12 of 12, worst 78: holds | 12 of 12, worst 79: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 157: holds | 52 of 52, worst 178: holds | 52 of 52, worst 156: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 42: holds | 10 of 10, worst 44: holds | 10 of 10, worst 52: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 45: holds | 20 of 20, worst 44: holds | 20 of 20, worst 39: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 449 of 449, worst 86: holds | 394 of 394, worst 93: holds | 457 of 457, worst 96: holds |

## The seat's fix round: an act names its search, and a list says of itself

The record of `roadmap/briefs/desktop-window-seat1.md`, the fixes the
owner took from the page seat (`audits/desktop-2026-11/seat/REPORT-1.md`,
faults 1, 3, 4, 6, 9, 11 and 17). An act made on what a search holds
now names the search it was made on, and the window does it only where
that search is still the one shown; the rows a page asks for as a
league is chosen from the opening chooser fill the list's view; a
drawn list says over itself what the search leaves out and that no
item matches; a search's tab is a control the keys reach, show and
name; a row with no price has a blank Price cell, and every cell its
text as its tooltip. The bar was taken again on it.

**The window still meets the bar in three runs.** A click to its card
took 53 ms at worst, a place opened or closed 47 ms, a burst's last
keystroke 78 ms and any answered keystroke 202 ms. Every scroll or
jump drawn at its place held its line in each run, all within 100 ms:
its worsts were 86, 82 and 88 ms, each one jump. Each is inside the
bar.

**The scroll line's worst, beside the load.** Each run started at a
one-minute load average under 3 (2.70, 2.26 and 2.82), and its worsts
are 86, 82 and 88 ms, against W5's 86, 93 and 96. A click's median in
the first run is 27 ms against 40 in the two after it and 39 to 40 in
W5's; the runs do not say why.

**What changed in the tool.** `tools/window-bar.py`'s probe read the
acts an ask carries bare; it now reads each act made on a search inside
the `on` that names the search (`{"on": {"search": …, "act": …}}`), as
the page now sends it. Nothing else in it changed.

These are the runs of `67da5f3a`, the step's last change of the
product.

### What was measured

- **The product**: `acq-desktop` at `67da5f3a`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `049fcdf6afd1a02f`. Each run's own lines say the tree was clean and
  name `67da5f3a` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `b04d214f`, its probe changed
  as above.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, the viewport 1280 × 720. Chrome updated itself
  between the first run and the second: 158.0.8127.88 for run 1,
  158.0.8127.107 for runs 2 and 3.
- **Alone, but for one idle program**: the three runs one after another
  from 14:40 (CST) on 2026-12-01, each started once the one-minute load
  average stood under 3, a minute after the release build and after the
  step's gate. No build, gate, test or daemon ran beside them. The
  judge names one program beside each run, at its start and at its
  end: another run's `acq-desktop` over a seat's world outside the
  repository, left running and idle, which these runs did not ask. The
  one-minute load average at the runs' starts stood at 2.70, 2.26 and
  2.82, and at their ends at 2.26, 3.74 and 2.02.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the first run and after the last gave the four lines of "The
  pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge seat1-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 57 | 94 | 166 | 0.1 | 48 | 3.7 |
| click | 10 | 0 | 0 | 0 | 0 | 27 | 30 | 39 | 0.1 | 13 | 13 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 36 | 47 | 0.3 | 15 | 13 |
| scroll | 386 | 358 | 0 | 51 | 0 | 24 | 40 | 63 | 0.0 | 0.0 | 23 |
| jump | 10 | 0 | 0 | 0 | 0 | 77 | 83 | 86 | 11 | 58 | 6.4 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 51 | 0 | 76 | 23 | 0 | 60 | 93 | 202 | 0.2 | 53 | 3.9 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 52 | 53 | 0.3 | 33 | 6.8 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 38 | 42 | 0.4 | 16 | 16 |
| scroll | 386 | 358 | 0 | 56 | 0 | 23 | 41 | 57 | 0.0 | 0.0 | 22 |
| jump | 10 | 0 | 0 | 0 | 0 | 73 | 79 | 82 | 1.3 | 58 | 8.8 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 60 | 88 | 165 | 0.1 | 53 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 42 | 52 | 0.3 | 33 | 6.3 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 33 | 39 | 0.3 | 16 | 14 |
| scroll | 458 | 422 | 0 | 70 | 0 | 29 | 46 | 66 | 0.0 | 0.0 | 29 |
| jump | 10 | 0 | 0 | 0 | 0 | 76 | 82 | 88 | 2.4 | 59 | 10 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 75: holds | 12 of 12, worst 78: holds | 12 of 12, worst 75: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 166: holds | 51 of 51, worst 202: holds | 52 of 52, worst 165: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 39: holds | 10 of 10, worst 53: holds | 10 of 10, worst 52: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 47: holds | 20 of 20, worst 42: holds | 20 of 20, worst 39: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 396 of 396, worst 86: holds | 396 of 396, worst 82: holds | 468 of 468, worst 88: holds |

## A text an input cannot read stops the search

The record of `roadmap/briefs/desktop-window-slip.md`, the step that
answers the seat rerun's finding that `seventy` in a number box
dropped its line while half a query stopped the search. A text a
filter's number box or choice, a stat line's bound or weight, or a
stat group's own bound cannot read as its kind is now the refusal the
query box's is, naming that input; the list keeps its rows, dimmed,
and says over itself in one sentence which input the search waits on.
The search crate's number rule has one public reader, which the form
asks of the number it writes. The bar was taken again on it.

**The window still meets the bar in three runs.** A click to its card
took 50 ms at worst, a place opened or closed 48 ms, a burst's last
keystroke 78 ms and any answered keystroke 176 ms. Every scroll or
jump drawn at its place held its line in each run, all within 100 ms:
its worsts were 96, 79 and 85 ms, each one jump. Each is inside the
bar.

**The scroll line's worst, beside the load.** Each run started at a
one-minute load average under 3 (2.65, 1.78 and 2.72), and its worsts
are 96, 79 and 85 ms, against the seat fix round's 86, 82 and 88. The
first run's 96 ms is one jump, its p90 89 ms; the runs do not say why
that jump was slower than the second and third runs' worst.

**What changed in the tool.** Nothing. `tools/window-bar.py` types
only into a search's name, its tab and the query box, and its probe
reads a refused answer's words at the path they keep
(`refused.error.message`), so the step's new sentence (`refused.says`)
passes it by.

These are the runs of `c0023793`, the step's last change of the
product.

### What was measured

- **The product**: `acq-desktop` at `c0023793`, built with `cargo build
  --release -p acquisition-desktop`; its binary's sha256 begins
  `8cc69f137b627458`. Each run's own lines say the tree was clean and
  name `c0023793` as the last commit under `crates`.
- **The tool**: `tools/window-bar.py` at `b04d214f`, unchanged.
- **The store, the machine and the browser**: as above. A fresh `cp
  -cR` clone of `runs/desktop-window/pristine` for each run; an Apple
  M4, macOS 27.2.1, Chrome 158.0.8127.107, the viewport 1280 × 720.
- **Alone**: the three runs one after another from 19:09 (CST) on
  2026-12-01, each started once the one-minute load average stood
  under 3, after the release build. No build,
  gate, test, other window or daemon ran beside them; the judge names
  none at a run's start or at a scenario's end. The one-minute load
  average at the runs' starts stood at 2.65, 1.78 and 2.72, and at
  their ends at 1.84, 2.72 and 1.81.
- **The pristine copy**: `shasum -a 256` of every file under it before
  the first run and after the last gave the four lines of "The
  pristine's hashes" above.

### The runs

Each table is `python3 -I tools/window-bar.py judge slip-run-<n>.jsonl`,
the run's lines committed beside this record, read as the tables above
are. `judge` exits 0 on each.

Run 1:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 63 | 88 | 173 | 0.1 | 54 | 3.8 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 42 | 44 | 0.3 | 34 | 5.6 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 30 | 31 | 32 | 0.3 | 18 | 12 |
| scroll | 461 | 431 | 0 | 71 | 0 | 20 | 36 | 43 | 0.0 | 0.0 | 20 |
| jump | 10 | 0 | 0 | 0 | 0 | 74 | 89 | 96 | 1.3 | 61 | 9.3 |

Run 2:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 62 | 83 | 176 | 0.1 | 55 | 3.7 |
| click | 10 | 0 | 0 | 0 | 0 | 41 | 44 | 50 | 0.3 | 35 | 5.8 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 32 | 35 | 48 | 0.3 | 19 | 14 |
| scroll | 462 | 427 | 0 | 63 | 0 | 31 | 45 | 54 | 0.0 | 0.0 | 31 |
| jump | 10 | 0 | 0 | 0 | 0 | 60 | 72 | 79 | 1.2 | 43 | 10 |

Run 3:

| Act | answered | held | refused | overtaken | unfinished | median ms | p90 ms | worst ms | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 76 | 22 | 0 | 60 | 96 | 173 | 0.1 | 54 | 4.0 |
| click | 10 | 0 | 0 | 0 | 0 | 41 | 42 | 42 | 0.4 | 34 | 6.3 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 31 | 34 | 36 | 0.3 | 18 | 11 |
| scroll | 459 | 423 | 0 | 72 | 0 | 25 | 42 | 48 | 0.0 | 0.0 | 25 |
| jump | 10 | 0 | 0 | 0 | 0 | 77 | 82 | 85 | 1.4 | 59 | 9.4 |

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 78: holds | 12 of 12, worst 77: holds | 12 of 12, worst 77: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 173: holds | 52 of 52, worst 176: holds | 52 of 52, worst 173: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 44: holds | 10 of 10, worst 50: holds | 10 of 10, worst 42: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 32: holds | 20 of 20, worst 48: holds | 20 of 20, worst 36: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 471 of 471, worst 96: holds | 472 of 472, worst 79: holds | 469 of 469, worst 85: holds |

## The owner's sitting

Over his own store, from a terminal at the tree's root:

```sh
cargo build --release -p acquisition-desktop
target/release/acq-desktop --account 'GERWARIC#7694' --league Standard
```

The window opens in Chrome as an app window. Closing it ends the
program; Ctrl-C in the terminal does too.
