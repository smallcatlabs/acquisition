# The window's bar: its speed over the owner's stash

The record of `roadmap/briefs/desktop-window-w2b.md`. The desktop
window (`acq-desktop`, built in W2) is judged here by the spike's bar
(`audits/desktop-2026-11/spike/README.md`, "The bar" and "The scenarios",
taken as written), over a copy of the owner's stash. Then it is launched
once in a real Chrome on a Mac. The verdict leads.

## Verdict

**The window meets the bar in three runs taken alone.** Every line the
headless runs judge holds in each run: a click to its card (worst 50
ms), a place opened or closed to its rows (worst 44 ms), a scroll drawn
at its place (worst 83 ms), and line 1, a keystroke to its list (a
burst's last within 66 ms, every one within 177 ms). Most of each act's
time is the ask, meaning the program's answer. The page's share is a few
tenths of a millisecond before the ask and a frame or less after it.
Line 1 holds, so no issue is filed. No line missed, so no fix was made
under decision 5.

**The launch holds**, after one fault the step found and fixed (below,
"The fix"). Over eight reloads, two of them in pairs, the program kept
answering. Then the page was closed and the program ended with success
in 2.10 s, its browser gone and its profile removed.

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
the new page's `here`. In Chrome the old page leaves after the new
navigation has begun, so that gap is at most the time from the new
navigation's start to its `here`. In the launch that was 4.7 to 11.3
ms for each reload, against a grace of 2 s.

The runs before the fix, at `0327a131`, passed the same lines (worsts
52, 44 and 84 ms for lines 2, 3 and 4a); they are
`audits/desktop-2026-11/window/run-1.jsonl` and its two siblings at
`868fcb1d`, superseded by the runs here.

## What was measured

- **The product**: `acq-desktop` at `b2b80d06`, the step's last commit
  that changes the product. It was built with `cargo build --release -p
  acquisition-desktop`, and its binary's sha256 begins
  `6dfd6fe913ea3a1f`. `git diff 0327a131 -- crates/acquisition-desktop/src`
  is the fix alone: a route, a count and a beacon, none of them to time
  or log the page.
- **The tool**: `tools/window-bar.py` at `96ea04db`, the commit every
  run and the launch name. Its header says how a run times an act. No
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
- **Alone**: the runs were taken one after another from 13:56 to 14:00
  on 2026-11-29, and the launch after them. At each run's start and at
  each scenario's end, no `cargo`, `rustc`, `cargo-nextest`, gate, other
  `acq-desktop` or `acqd` was running (the tool looks for each by name;
  its judge prints the result). The load average stood between 2.02 and
  2.65, from the owner's other applications.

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
| keystroke | 52 | 0 | 75 | 23 | 0 | 47 | 72 | 177 | 0.1 | 38 | 4.7 |
| click | 10 | 0 | 0 | 0 | 0 | 41 | 42 | 43 | 0.3 | 34 | 6.5 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 38 | 44 | 0.3 | 16 | 10 |
| scroll | 433 | 430 | 0 | 56 | 0 | 33 | 40 | 66 | 0.0 | 0.0 | 33 |
| jump | 10 | 0 | 0 | 0 | 0 | 69 | 79 | 83 | 1.3 | 57 | 9.5 |

### Run 2

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 49 | 70 | 166 | 0.1 | 37 | 5.0 |
| click | 10 | 0 | 0 | 0 | 0 | 39 | 41 | 42 | 0.3 | 32 | 6.8 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 34 | 41 | 0.3 | 17 | 12 |
| scroll | 437 | 433 | 0 | 62 | 0 | 32 | 40 | 67 | 0.0 | 0.0 | 32 |
| jump | 10 | 0 | 0 | 0 | 0 | 69 | 78 | 83 | 1.0 | 57 | 11 |

### Run 3

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 49 | 68 | 171 | 0.2 | 37 | 5.3 |
| click | 10 | 0 | 0 | 0 | 0 | 40 | 43 | 50 | 0.2 | 32 | 7.4 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 34 | 37 | 0.3 | 17 | 11 |
| scroll | 412 | 412 | 0 | 65 | 0 | 21 | 40 | 51 | 0.0 | 0.0 | 21 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 78 | 79 | 1.1 | 59 | 10 |

### The two counts the rulings ask for

| | run 1 | run 2 | run 3 |
| --- | ---: | ---: | ---: |
| keystrokes answered | 52 | 52 | 52 |
| replaced before their ask was sent (ruling 2) | 22 | 22 | 22 |
| overtaken by a later answer | 1 | 1 | 1 |
| the wheel's scrolls answered | 433 | 437 | 412 |
| from rows held | 430 | 433 | 412 |
| on an ask already in flight at their input (ruling 1) | 3 | 3 | 0 |
| on an ask sent after their input | 0 | 1 | 0 |

The keystrokes replaced are those of the clicks scenario's query, typed
with no gap between keys: no burst of the keystrokes scenario had a
keystroke replaced. Ruling 1's case carries 3, 3 and 0 of the
scrolls line 4a judges, so the read-ahead of three views stands behind
almost none of the line; the held rows stand behind nearly all of it.

### The bar's lines

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 66: holds | 12 of 12, worst 56: holds | 12 of 12, worst 65: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 177: holds | 52 of 52, worst 166: holds | 52 of 52, worst 171: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 43: holds | 10 of 10, worst 42: holds | 10 of 10, worst 50: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 44: holds | 20 of 20, worst 41: holds | 20 of 20, worst 37: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 443 of 443, worst 83: holds | 447 of 447, worst 83: holds | 422 of 422, worst 79: holds |

`judge` exits 0 on each run: every scenario is there; every click,
opening, closing and jump played was answered; no burst's last
keystroke was overtaken or left unfinished; and every judged frame
showed its document. Line 4b, the frames of a steady wheel, is not
judged headless.

**Line 1's split.** A keystroke's median is 47 to 49 ms, of which the
ask is 37 to 38. Before it is sent, a keystroke waits 0.1 to 0.2 ms;
after its answer lands, its frame ends 4.7 to 5.3 ms later. The worst,
166 to 177 ms, is in each run the first keystroke, `t` into Name: its
ask alone took 159 to 169 ms, the first filter by name since the
program started. Every other answered keystroke ended within 90 ms.

**What the wheel showed, not judged.** The wheel sent 600 notches of 25
px in 10.00 to 10.01 s each run, and the list travelled 14,975 to
15,000 px. 59, 66 and 65 of its scrolls (489, 499 and 477 in the three
runs) drew a frame with rows in view not yet drawn, while the ask for
them was out. The longest such stretch was 89, 87 and 83 ms. Those
scrolls are the overtaken ones: the view moved on before their rows
came.

**The probe's own cost.** The script's work in a frame callback is
inside every time it measures: median 0.3 ms, worst 2.2 to 3.3 ms
across the runs' 705 to 722 frames.

**The expansions scenario** opened five closed heads a round, not six:
before a sixth click, no closed head was left wholly in view. Two rounds
make 10 openings and 10 closings.

## The launch

`python3 -I tools/window-bar.py launch` exited 0 on this Mac, at
`96ea04db`, in Chrome 158.0.8127.88. The program ran with no
`--no-window` over a clone, its `--browser` a script that runs the Mac's
Chrome with a debugging port added. Each of the eight reloads drew the
page again: reloads 3 and 4 a quarter of a second apart, reloads 5 and
6 sent back to back, the rest alone. The pair sent back to back made one
new document; whether the first of the two reached the program as a
`GET /` is not seen from outside it. After each reload or pair, the
tool waited 4.5 s (more than twice the program's two-second grace), and
the program still answered an ask with 200. Each new page said it was
there 4.7 to 11.3 ms after its navigation began. Then the page was
closed. The program ended with status 0 in 2.10 s: the browser outlives
its window on a Mac, and the program ended it once the grace had run.
The browser's main process was gone, no process of it was left, and the
profile it was handed was removed. The line is `launch.jsonl` beside
this record.

## The pristine's hashes

`shasum -a 256` of every file under `runs/desktop-window/pristine`, before
the first run and after the last, equal:

```
96c0b6f3ed1488512dffd7a84f530e64b825f88ea6edcb32f821d571b4cd1970  ./store/mock/GERWARIC_7694.db
1227580a3fad2bc18cb845463d82f5f3a7602069bcd17d0bd34174e34f3ee4d2  ./store/mock/accounts.json
f5896196e7ff09c35917163bfef6c91a1a65ec051fed3a1fbb49fce79ef0f1a5  ./store/mock/cac319d8-e65f-4afa-92be-1de85d620033.annotations.db
4255775d2261305f6a34187d7bfb58574704d46aac7b319b8361ab2d7be8f307  ./world.json
```

## The owner's sitting

Over his own store, from a terminal at the tree's root:

```sh
cargo build --release -p acquisition-desktop
target/release/acq-desktop --account 'GERWARIC#7694' --league Standard
```

The window opens in Chrome as an app window. Closing it ends the
program; Ctrl-C in the terminal does too.
