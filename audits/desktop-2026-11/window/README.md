# The window's bar: its speed over the owner's stash

The record of `roadmap/briefs/desktop-window-w2b.md`. The desktop
window (`acq-desktop`, built in W2) is judged here by the spike's bar
(`audits/desktop-2026-11/spike/README.md`, "The bar" and "The scenarios",
taken as written), over a copy of the owner's stash. Then it is launched
once in a real Chrome on a Mac. The verdict leads.

## Verdict

**The window meets the bar in three runs taken alone.** Every line the
headless runs judge holds in each run: a click to its card (worst 52
ms), a place opened or closed to its rows (worst 44 ms), a scroll drawn
at its place (worst 84 ms), and line 1, a keystroke to its list (a
burst's last within 75 ms, every one within 178 ms). Most of each act's
time is the ask, meaning the program's answer. The page's share is a few
milliseconds before the ask and a frame or less after it. No fix was
needed, so `acquisition-desktop` is as W2 left it. Line 1 holds, so no
issue is filed. The launch holds: eight reloads, the program answering
after each, then the page closed and the program ended with success in
2.11 s, its browser gone and its profile removed.

## What was measured

- **The product**: `acq-desktop` at `0327a131`, the last commit that
  changes the product. It was built with `cargo build --release -p
  acquisition-desktop`, and its binary's sha256 begins `1ed25019faf8a288`.
  `git diff 0327a131 -- crates/acquisition-desktop/src` is empty.
- **The tool**: `tools/window-bar.py` at `3bd68317`, the commit every
  run and the launch name. Its header says how a run times an act. No
  file of the page changed: the tool gives the page a script before its
  own, and that script waits on frames and reads the DOM.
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
- **Alone**: the runs were taken one after another, 13:41 to 13:45 on
  2026-11-29. At each run's start and at each scenario's end, no `cargo`,
  `rustc`, `cargo-nextest`, gate, other `acq-desktop` or `acqd` was
  running (the tool looks for each by name; its judge prints the
  result). The load average stood between 1.36 and 2.35, from the owner's
  other applications.

## Two readings of decision 2

The page's own sending makes two cases that the brief's words do not
settle. They were sent to the designing session before the runs, and
the tool reads them so:

- **A keystroke whose edit was replaced** before its ask was sent (the
  page merges edits of one input waiting side by side, `ask.js`) is
  *overtaken*. No ask carries its text and no document answers it, so
  it is counted and not judged. A burst's last keystroke is never
  replaced.
- **A scroll** ends at the first frame where the list still stands at
  its place with every row in view drawn, each with the content of the
  document that carried it. Its ask is the one whose document that
  frame drew. A scroll whose rows were already drawn in its own frame
  has no ask (*held*). One is overtaken when the view moves on before
  such a frame. A wheel's scroll is timed from the first `wheel` event
  since the scroll before it; a jump from when the driver set the
  position.

## The runs

Each table is `python3 -I tools/window-bar.py judge run-<n>.jsonl`, the
run's lines committed beside this record. The times are milliseconds
from an act's input to the end of the frame that showed its answer.
*Before*, *ask* and *after* are the medians of the answered acts' split.
*Held* counts the scrolls answered from rows the page held. The
keystrokes are those of the keystrokes scenario and the clicks
scenario's typed query, 150 in all; the query box's prefixes are mostly
refused.

### Run 1

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 49 | 75 | 166 | 0.2 | 37 | 5.4 |
| click | 10 | 0 | 0 | 0 | 0 | 41 | 42 | 43 | 0.3 | 34 | 6.9 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 29 | 31 | 41 | 0.3 | 17 | 12 |
| scroll | 383 | 382 | 0 | 53 | 0 | 33 | 41 | 57 | 0.0 | 0.0 | 33 |
| jump | 10 | 0 | 0 | 0 | 0 | 73 | 79 | 80 | 1.2 | 58 | 9.3 |

### Run 2

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 77 | 21 | 0 | 47 | 66 | 178 | 0.1 | 38 | 4.7 |
| click | 10 | 0 | 0 | 0 | 0 | 42 | 42 | 43 | 0.3 | 34 | 7.2 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 33 | 44 | 0.3 | 18 | 9.8 |
| scroll | 463 | 463 | 0 | 69 | 0 | 25 | 41 | 63 | 0.0 | 0.0 | 25 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 79 | 82 | 1.4 | 58 | 10 |

### Run 3

| Act | answered | held | refused | overtaken | unfinished | median | p90 | worst | before | ask | after |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| keystroke | 52 | 0 | 75 | 23 | 0 | 48 | 69 | 176 | 0.2 | 38 | 5.4 |
| click | 10 | 0 | 0 | 0 | 0 | 33 | 45 | 52 | 0.2 | 25 | 7.0 |
| opening or closing | 20 | 0 | 0 | 0 | 0 | 28 | 32 | 44 | 0.4 | 17 | 11 |
| scroll | 465 | 465 | 0 | 67 | 0 | 25 | 41 | 47 | 0.0 | 0.0 | 25 |
| jump | 10 | 0 | 0 | 0 | 0 | 72 | 84 | 84 | 10 | 59 | 5.5 |

### The bar's lines

| Line | asked | run 1 | run 2 | run 3 |
| --- | --- | --- | --- | --- |
| 1a. a burst's last keystroke | 9 in 10 ≤ 350, all ≤ 700 | 12 of 12, worst 75: holds | 12 of 12, worst 57: holds | 12 of 12, worst 56: holds |
| 1b. every answered keystroke | all ≤ 700 | 52 of 52, worst 166: holds | 52 of 52, worst 178: holds | 52 of 52, worst 176: holds |
| 2. a click to its card | 9 in 10 ≤ 100, all ≤ 200 | 10 of 10, worst 43: holds | 10 of 10, worst 43: holds | 10 of 10, worst 52: holds |
| 3. a place opened or closed | 9 in 10 ≤ 100, all ≤ 200 | 20 of 20, worst 41: holds | 20 of 20, worst 44: holds | 20 of 20, worst 44: holds |
| 4a. a scroll at its place | 9 in 10 ≤ 100, all ≤ 250 | 393 of 393, worst 80: holds | 473 of 473, worst 82: holds | 475 of 475, worst 84: holds |

`judge` exits 0 on each run: every scenario is there; every click,
opening, closing and jump played was answered; no burst's last
keystroke was overtaken or left unfinished; and every judged frame
showed its document. Line 4b, the frames of a steady wheel, is not
judged headless.

**Line 1's split.** A keystroke's median is 47 to 49 ms, of which the
ask is 37 to 38. Before it is sent, a keystroke waits 0.1 to 0.2 ms;
after its answer lands, its frame ends 4.7 to 5.4 ms later. The worst,
166 to 178 ms, is in each run the first keystroke, `t` into Name: its
ask alone took 156 to 172 ms, the first filter by name since the program
started. Every other answered keystroke ended within 88 ms.

**What the wheel showed, not judged.** The wheel sent 600 notches of 25
px in 10.00 s each run, and the list travelled 14,950 to 14,975 px. 54,
69 and 67 of its scrolls (436, 532 and 532 in the three runs) drew a
frame with rows in view not yet drawn, while the ask for them was out.
The longest such stretch was 88, 68 and 83 ms. Those scrolls are the
overtaken ones: the view moved on before their rows came. Each answered
scroll was held (one in run 1 waited on an ask).

**The probe's own cost.** The script's work in a frame callback is
inside every time it measures: median 0.3 ms, worst 2.2 to 2.6 ms
across the runs' 668 to 747 frames.

**The expansions scenario** opened five closed heads a round, not six:
before a sixth click, no closed head was left wholly in view. Two rounds
make 10 openings and 10 closings.

## The launch

`python3 -I tools/window-bar.py launch` exited 0 on this Mac, at
`3bd68317`, in Chrome 158.0.8127.88. The program ran with no
`--no-window` over a clone, its `--browser` a script that runs the Mac's
Chrome with a debugging port added. Each of the eight reloads drew
the page again. Reloads 4 and 5 were a quarter of a second apart. After
each reload, or after the pair, the tool waited 4.5 s (more than twice
the program's two-second grace), and the program still answered an ask
with 200. Then the page was closed. The program ended with status 0 in
2.11 s: the browser outlives its window on a Mac, and the program ended
it once the grace had run. The browser's main process was gone, no
process of it was left, and the profile it was handed was removed. The
line is `launch.jsonl` beside this record.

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
