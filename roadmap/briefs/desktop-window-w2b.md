# desktop-window-w2b — The window's bar: its speed over the owner's stash

W2b of `roadmap/briefs/desktop-window-design.md`.

## Goal

The window meets the prototype's bar on a click to its card, a place
opened or closed to its rows and a scroll drawn at its place, in three
runs taken alone. A keystroke to its list is reported with where its
time goes. The window has been launched in a real browser on a Mac,
and the owner has one command to sit at it.

## Inputs

- C185 (a measurement runs alone), C16 and C46 (the page is
  presentation), C124 (a reader opens read-only), C88 (the real
  provider is the default).
- `audits/desktop-2026-11/spike/README.md`, "The bar" and "The
  scenarios", taken as written.
- The spike's `drive.py` and `judge.py`, in `rig-4.patch` beside it:
  trusted input through the debugging protocol and the judge's
  arithmetic. They read the rig's page and log, which this page does
  not have.
- The copy of the owner's store: `runs/desktop-window/pristine`,
  gitignored, made on 2026-11-29 by `python3 -I
  .claude/skills/seat/seat.py runs/desktop-window/pristine
  runs/desktop-window/bin setup --facts GERWARIC_7694.db` under his
  word that day: "you can use my stash files directly. they do not
  take long to regenerate." It is a mock world. Over a clone,
  `acq --account 'GERWARIC#7694' search --realm pc --limit 0` counts
  its items.
- CI on `main` at `7fb48368`, by `TEMPLATE.md`'s two `gh run list`
  commands: Gate (Linux) 46291997186 and Gate (Windows) 46291997126,
  in progress as this is written. A red run is this step's first
  concern.

## Decisions

1. **The page is measured from outside.** No file of `acq-desktop`
   changes to be measured: no log, no route, no hook, and no change to
   when the page sends an ask. The driver plays trusted input through
   the debugging protocol and times the page with a script it injects
   before the page's own (`Page.addScriptToEvaluateOnNewDocument`).
   *Why:* a hook kept for a measurement is a second thing every later
   step must keep true.
2. **What is timed.** An act's time runs from its input event to the
   end of the first frame that shows its answer: the frame after the
   document answering the ask that carried the act is drawn, stamped
   once that frame has rendered. The driver holds each judged frame
   against that document, as the tests' `shows_the_answer` does: the
   card of the item clicked; the head's rows there, or gone; every
   row in view drawn at the scroll's place; the list of the last text
   typed. An act ends *answered*, *refused*
   (the form made no query), *overtaken* (a later answer was drawn
   before a frame showed its own: the page sends its next ask without
   waiting for a frame) or *unfinished*. Each time carries its split:
   before its ask is sent, the ask, after its answer. An act answered
   from rows the page holds has no ask, and its split says so.
3. **A run** is the four scenarios, in headless Chrome at
   1280 × 720 on a profile under scratch, against `acq-desktop
   --no-window --account 'GERWARIC#7694' --league Standard` built
   `--release`, over a fresh `cp -cR` clone of `pristine/store` under
   `ACQ_PROVIDER=mock ACQ_NO_SPAWN=1 ACQ_NO_KEYRING=1`. The texts go
   into the form's `name`, `tab` and `query` inputs.
4. **The tool** is `tools/window-bar.py`, standard library alone.
   `run` plays a run and writes its lines as JSONL under
   `runs/desktop-window/`. `judge` applies the bar's lines 1 to 4a and
   exits failing where line 2, 3 or 4a misses; where a scenario is
   missing; where a click, an opening, a closing or a jump its
   scenario plays is not *answered*; where a burst's last keystroke is
   overtaken or unfinished; or where a judged frame fails decision 2's
   comparison. Any other keystroke refused or overtaken is counted and
   not judged. `launch` is decision 6. The tool joins no gate stage.
5. **A miss.** Lines 2, 3 and 4a must hold. A miss whose time is the
   page's (before the ask, after the answer, or an ask that wants
   more than the act needs) is fixed here, in
   `crates/acquisition-desktop` alone, by one rule pinned by a test,
   and all three runs are taken again on the fixed tree. A miss inside
   an ask the page cannot make smaller stops the step: send the
   designing session the split. That time is the program's, the
   window's rules' and the search's together, and the split does not
   say whose; a diagnostic taken outside the judged runs (the ask
   replayed, a profile) may ride with the message. After two fixes on
   one line that still misses, stop likewise. Line 1 is never fixed
   here: where it misses, an issue names the ask and its time
   (`area:frontends`, `trigger:step`).
6. **The launch.** `window-bar.py launch` starts the release program
   with no `--no-window` over a clone, naming by `--browser` a script
   it writes that runs the Mac's Chrome with a debugging port added.
   It reloads the page eight times, two close together,
   waiting more than twice `launch::GRACE` after each, and the program
   must still answer. It then closes the page, and the program must
   end with success within five seconds, the browser gone and no
   profile left.
7. **The record** is `audits/desktop-2026-11/window/README.md`: the
   commit measured, what else ran on the machine, the judge's table
   for each run with the splits' medians and each outcome's count, the
   launch's result, and `shasum -a 256` of the pristine's files before
   the first run and after the last. The runs' lines are committed
   beside it. It ends with the owner's command for his sitting, over
   his own store: `cargo build --release -p acquisition-desktop`, then
   `target/release/acq-desktop --account 'GERWARIC#7694' --league
   Standard`.

## Find first

- `sed -n '/^diff --git a\/spikes\/desktop-rig\/drive.py/,/^diff --git a\/spikes\/desktop-rig\/src\/main.rs/p' audits/desktop-2026-11/spike/rig-4.patch`:
  the spike's driver and judge.
- `git grep -n 'fn start_browser\|fn press\|Fetch\.\|fn shows_the_answer' -- crates/acquisition-client/tests/harness crates/acquisition-desktop/tests`:
  how the tests start headless Chrome, send keys, hold an ask and
  compare a view with its answer.
- `git grep -n 'wanted\|reveal\|scroll\|send()' -- crates/acquisition-desktop/src/page`:
  where the page asks for rows and when it sends.
- `grep -n -B2 -A2 'governed\|tools' tools/docs-check.sh`: what a new
  file under `tools/` owes the docs check's scans.

## Done when

- `tools/window-bar.py` has decision 4's three commands, and its
  header says how each is run.
- The record of decision 7 is committed with three runs' lines, each
  run of the step's last commit that changes the product, each taken
  alone. `python3 -I tools/window-bar.py judge <lines>` exits 0 on
  each of the three.
- The record gives line 1's table and split for each run, and names
  the issue filed where line 1 misses.
- The record's two lists of the pristine's hashes are equal.
- `window-bar.py launch` exited 0 on this Mac, and the record says so
  with the browser's version.
- A fix made under decision 5 rides with its test, and the record
  says what the line measured before it.
- `git diff 0327a131 -- crates/acquisition-desktop/src` holds no
  line that exists to time or log the page.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- A change to any crate but `acquisition-desktop`: by a message to
  the designing session, with the split.
- The bar's numbers: the owner's.
- Line 4b, the frames of a steady wheel: judged at the sitting alone.
- A launch on Windows: #412, before the release step.
- The seat and the sitting: ordered after this step's report.
- W3 to W5. A README line.

## Rules

`TEMPLATE.md`. What differs: no Acquisition program opens
`runs/desktop-window/pristine`, which is cloned by `cp -cR` and hashed
and nothing else; nothing opens the owner's own store; no build, gate
or second run while a run is timed.

## Report

`TEMPLATE.md`.
