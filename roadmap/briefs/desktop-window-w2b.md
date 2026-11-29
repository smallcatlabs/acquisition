# desktop-window-w2b — The window's bar: its speed over the owner's stash

W2b of `roadmap/briefs/desktop-window-design.md`. W2 built the window
in a mock world; this step measures it over 44,090 real items.

## Goal

The window meets the prototype's bar on the lines the page and the
window's rules answer: a click to its card, a place opened or closed
to its rows, a scroll drawn at its place, in three runs taken alone.
A keystroke to its list is reported with where its time goes. The
window has been launched in a real browser on a Mac, and the owner has
one command to sit at it. The driver is a tool: the bar is run again
after W3, W4 and W5.

## Inputs

- C185 (a measurement runs alone), C16 and C46 (the page is
  presentation and holds no rule), C124 (a reader opens read-only),
  C88 (the real provider is the default).
- `audits/desktop-2026-11/spike/README.md`, "The bar" and "The
  scenarios": the lines and the four scenarios, taken as written.
- The spike's `drive.py` and `judge.py`, in `rig-4.patch` beside it:
  trusted input through the debugging protocol and the judge's
  arithmetic, in Python's standard library alone. They read the rig's
  page and its log, which this page does not have.
- The copy of the owner's store: `runs/desktop-window/pristine`,
  gitignored, in this tree, made on 2026-11-29 by `python3 -I
  .claude/skills/seat/seat.py runs/desktop-window/pristine
  runs/desktop-window/bin setup --facts GERWARIC_7694.db` under his
  word of that day: "you can use my stash files directly. they do not
  take long to regenerate." It is a mock world. Over a clone of it,
  `acq --account 'GERWARIC#7694' search --realm pc --limit 0` counts
  its items.
- `crates/acquisition-desktop/src/launch.rs`, its module doc: when the
  program ends.
- CI on `main` at `0327a131`: Gate (Windows) 46290400464 success; Gate
  (Linux) 46290400425 in progress as this is written. A red run is
  this step's first concern.

## Decisions

1. **The page is measured from outside.** No file of `acq-desktop`
   changes to be measured: no log, no route, no hook. The driver plays
   trusted input through the debugging protocol and times the page
   with a script it injects before the page's own
   (`Page.addScriptToEvaluateOnNewDocument`). How that script learns
   an answer is drawn is the builder's to find; what it times is
   decision 2. *Why:* the program writes nothing and the page holds
   no rule, and a hook kept for a measurement is a second thing every
   later step must keep true.
2. **What is timed.** An act's time runs from its input event to the
   first frame in which the page shows that act's answer: the card of
   the item clicked; the head's rows there, or gone; every row in view
   drawn at the scroll's place; the list of the last text typed. Each
   time carries its split: before its ask is sent, the ask, and after
   its answer. An act the page answers from rows it holds has no ask,
   and its split says so.
3. **A run** is the four scenarios in turn, as the spike's README
   states them, in headless Chrome at 1280 × 720 on a profile under
   scratch, against `acq-desktop --no-window --account 'GERWARIC#7694'
   --league Standard` built `--release`, over a fresh `cp -cR` clone of
   `pristine/store` under `ACQ_PROVIDER=mock ACQ_NO_SPAWN=1
   ACQ_NO_KEYRING=1`. The texts go into the form's `name`, `tab` and
   `query` inputs. A run in which a judged frame shows a row in view
   not drawn is void.
4. **The tool** is `tools/window-bar.py`, standard library alone:
   `run` plays a run and writes its lines as JSONL under
   `runs/desktop-window/`; `judge` applies the bar's lines 1 to 4a to
   a run's lines and exits failing where line 2, 3 or 4a misses;
   `launch` is decision 6. It joins no gate stage.
5. **A miss.** Lines 2, 3 and 4a must hold. A miss whose time is the
   page's, or an ask that asks for more than the act needs, is fixed
   here by one rule, pinned by a test where the rule lives, and all
   three runs are taken again on the fixed tree. A miss whose time is
   inside an ask the window cannot make smaller is the search's: stop
   and send the designing session the split. After two fixes on one
   line that still misses, stop likewise. Line 1 is never fixed here:
   where it misses, an issue names the ask and its time (`area:search`,
   `trigger:step`).
6. **The launch.** `window-bar.py launch` starts the release program
   with no `--no-window` over a clone, naming by `--browser` a script
   it writes that runs the Mac's Chrome with a debugging port added.
   It reloads the page eight times, two of them close together,
   waiting more than twice `launch::GRACE` after each, and the program
   must still answer. It then closes the page, and the program must
   end with success within five seconds, the browser gone and no
   profile left. *Why:* W2's tests hold this with a stand-in; a real
   Chrome orders a reload's load and leave as it likes.
7. **The record** is `audits/desktop-2026-11/window/README.md`: the
   commit measured, what else ran on the machine, the judge's table
   for each run with the splits' medians, the launch's result, and
   `shasum -a 256` of the pristine's files before the first run and
   after the last. The runs' lines are committed beside it. It ends
   with the owner's command for his sitting, over his own store:
   `cargo build --release -p acquisition-desktop`, then
   `target/release/acq-desktop --account 'GERWARIC#7694' --league
   Standard`.

## Find first

- `sed -n '/^diff --git a\/spikes\/desktop-rig\/drive.py/,/^diff --git a\/spikes\/desktop-rig\/src\/main.rs/p' audits/desktop-2026-11/spike/rig-4.patch`:
  the spike's driver and judge.
- `git grep -n 'fn start_browser\|fn press\|Fetch\.' -- crates/acquisition-client/tests/harness crates/acquisition-desktop/tests`:
  how the tests start headless Chrome, send keys and hold an ask.
- `git grep -n 'wanted\|reveal\|scroll' -- crates/acquisition-desktop/src/page`:
  where the page asks for rows, for decision 5's "more than the act
  needs".
- `git grep -n 'tools/' -- tools/docs-check.sh tools/arch-check.sh`:
  what a new file under `tools/` owes the checks.

## Done when

- `tools/window-bar.py` has the three commands of decision 4, and its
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

- The search's own speed, a change to `acquisition-search`: by a
  message to the designing session, with the split.
- The bar's numbers: the owner's.
- Line 4b, the frames of a steady wheel: judged at the sitting alone.
- A launch on Windows: #412, before the release step.
- The seat and the sitting: ordered after this step's report.
- A gate stage for the bar. W3 to W5. A README line.

## Rules

`TEMPLATE.md`. What differs: nothing opens `runs/desktop-window/pristine`
but `cp -cR`; nothing opens the owner's store under `~/Library`, which
this step does not need; no build, gate or second run while a run is
timed; a public type of
`acquisition-window` or `acquisition-loopback` changes by a message to
the designing session, answered first.

## Report

`TEMPLATE.md`, and the three runs' judged lines.
