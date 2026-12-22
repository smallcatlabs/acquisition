---
name: seat
description: Sit a blind agent at the tool as its user — a headless session that reads only a committed brief and the tool's own words, drives the release `acq` or `acq-mcp` through one logging door in a mock world, and reports where the tool stopped it — then fix what it found and sit it again. Use before a release, after any change to the surface an agent meets, and after each step of the desktop window before the owner sits at it.
---

# Seat

A seat asks what the tool's own words are worth to someone who has
nothing else. The runner is a headless session started in its world,
told to read its brief and the tour and no other file; every command goes through one door that logs
it; the report cites calls by number. The tool is under test, never
the runner. It has run more than twice and repeats the traps below,
so it is a skill (P6).

## Before the run

1. Pick the record directory, `<AT>` (`audits/<slice>/seat/`). It
   holds the brief and, after each run, its `calls.csv`, `REPORT.md`
   and `DEBRIEF.md` copied out of the world; at close, the README with
   the fate table. A world is a directory outside the repository (a
   runner in the repository can read it), short-pathed under the
   owner's home, holding the brief, the door, `bin/` and what the door
   makes: `store/`, `world.json`, `calls.csv`, `calls/`, `work/`.
2. Write `<AT>/BRIEF.md`. The one to start from is the whole-CLI
   brief at `d1a10dd4`
   (`git show d1a10dd4:audits/rehome-2026-10/seat/BRIEF.md`). It says:
   - what the tool is, in the words a person handing it over would use;
   - the two things the runner may read (the brief, README's tour) and
     that `AGENTS.md`'s reading list does not apply to this run;
   - the door's commands, and that nothing else touches the tool or its
     store: no `acq` by path, no `sqlite3`, `cargo`, `curl`;
   - that every output is read as printed (no pipe, no filter), and
     where a file the tool reads may live (the world's `work/`);
   - the world: which accounts exist, which has no login and why;
   - tasks in a person's words, `T0` (orient before touching anything)
     to the last, later ones building on earlier;
   - the report's headings: before touching anything; the tasks;
     faults, worst first; what the tour and help did not say; the
     tool's own words; what it would ask of the tool; left out;
   - an acceptance sentence, and a last message of at most 300 words.
3. Commit the brief before the run.
4. Run `python3 -I .claude/skills/seat/doors_test.py`: both doors
   against a tool that stalls, answers half a line or not JSON, exits
   or lingers, and a login that prints no URL — each must end within
   its deadline, leave no process and leave a row (a door's reader can
   block past its deadline unless it is tested so).
5. Build the release binaries and the store copier, then the world
   (never while the gate runs, C84):

   ```sh
   cargo build --release -p acquisition-cli -p acquisition-mcp   # -p acquisition-daemon for a world with a login, -p acquisition-desktop for the window
   cargo build --release -p acquisition-search --example copy-as-store
   python3 -I .claude/skills/seat/seat.py <PRISTINE> <BIN> setup --facts <ACCOUNT>.db   # once, never run in
   python3 -I .claude/skills/seat/seat.py <WORLD> <BIN> setup --store <PRISTINE>/store   # or bare: an empty world
   ```

   Every door command takes the world's root and the directory of the
   binaries it runs; copy the binaries into the world's `bin/` and the
   door beside them, so the runner reaches nothing of the repository
   (or `setup --archive <release archive>`, which unpacks a release's
   binaries into the world's `bin/`). `setup`, run from the repository,
   puts beside the door the mock world's definition it reads
   (`mock_world.py` and `mock-world.json`).
   `--facts` copies one facts file of the owner's store, and the intent
   file paired with it, through sqlite's online backup: the owner's
   files are read once and never written (C35). It refuses while a
   daemon's WAL holds pages; the owner stops the daemon first. Every
   command carries `ACQ_NO_SPAWN=1` unless setup said `--daemon` (then
   `bin/` needs `acqd`, and `login` works); `world.json` records the
   source and each binary's sha256. The CLI door is `seat.py` (`run`,
   `login`); the MCP door is `seat-mcp.py` (`open`, `call`), one
   `acq-mcp` process per call over stdio, in a world `seat.py` made.
   Both write `report` and `debrief` to the world.
6. Launch the runner with `launch.sh WORLD MODEL DOOR PROMPT-FILE`,
   in the background, never as a subagent: a subagent starts in the
   repository with its instructions, the memory index and the git log,
   and is not blind. The script's
   rails are its header. The prompt names the brief's path and repeats
   the prohibitions; it says nothing of what you expect to be found.
   The debrief resumes the same session (`… PROMPT-FILE SESSION-ID`):
   the questions of the plan, the last an open one, and among them
   "which answer would you retract, or not bet on?", "which claims in
   your report rest on your own knowledge of the game rather than on
   the tool?" and "did you change the store in any way you did not
   undo?", each a question runners propose and answer unasked.

## After the run

7. Check the report against `calls.csv` and the outputs under the
   world's `calls/` before believing a fault: reproduce it in a scratch
   mock world (the mock-session skill). A fault can be false as
   stated, or not shown by the calls it cites. Say in the record how
   many calls you read.
8. The fix round. One commit per fault; each fix is held where C122
   puts it: a row of an existing table or golden first (C153), at the
   lowest crate that holds the behaviour; a fault in the CLI's adapter
   alone, a test in `crates/acquisition-cli/tests/seat_faults.rs` named
   for the fault. A
   fault that is a ruling's consequence is kept and made visible, or
   the ruling is brought to the owner; one that waits is an issue
   labelled with its trigger (`AGENTS.md`, "Where things live"). Regenerate the references after help
   changes (`ACQ_UPDATE_FIXTURES=1`).
9. The rerun, when the round changed what an agent meets: rename the
   first run's files (`REPORT-1.md`, `calls-1.csv`), move its world
   aside, tell the brief not to open them, build the release again,
   set up a fresh world, and launch a fresh runner. Never continue
   the first: it has learned the tool.
10. Close: write `<AT>/README.md` — the runs, their call counts and
   trees, and one row per fault with its fate (a commit, an issue, or
   why it is no fault); `git rm <AT>/BRIEF.md`, citing its commit;
   `seat.py <WORLD> <BIN> teardown` for each run's world (stops its
   daemon, removes its store); the pristine stays, so a rerun reads
   the same facts. The report's "what the tour and the help did not
   say" is input for the README, not a list of faults.
11. The ledger row, once per run, when its record is committed: a row
   of `SEAT-LEDGER.md` in the form its head states — the date, the
   build, the door and the pristine's path, the calls, the calls to
   the first answer the runner held right per task beside the last
   seat's on the same door, the stops, and the faults by fate as the
   fate table holds them that day (a draft's fates as proposed). A
   fate decided later is a new row, never an edit.

## The page door (a page through the browser pane)

A seat at `acq web`'s pages (its record, `audits/web-2026-11/seat/`)
or at the desktop window (`audits/desktop-2026-11/seat/`). The
runner is a started session, not a headless one: the browser pane is
the desktop app's, and its tools (`mcp__Claude_Browser__*`) come with
a session the app starts. What differs from the CLI and MCP doors:

1. **The world** is made as a CLI world is (`setup --store PRISTINE/store
   --daemon`, then `login <user>` by the world's maker, its row set aside
   as `setup-login.csv`), with the release `acq` and `acqd` copied into
   `W/bin` — the path the brief names, so the runner's first door call
   finds them there and nowhere else. Copy `README.md`
   and the brief in beside `seat.py`.
2. **One page server per account**: `acq web` serves one account, and
   a store with two (the facts copy with no session, the logged-in mock
   account that can refresh) needs two. Start each from the world with
   the door's environment, which runs nothing where it cannot be made:
   `nohup python3 -I tools/mock_world.py run W -- env
   ACQ_IDLE_SHUTDOWN=1800 W/bin/acq web --no-browser --json --account
   <name> > W/web-<role>.out 2> W/web-<role>.err &`, and record the two
   in `W/web.json`. The brief names each `.out` file as the address's
   home. The servers are the maker's to stop (`pkill -f "W/bin/acq
   web"`), before `teardown`.

   **The desktop window** differs in these two: the world is made with
   no `--daemon` and no login, with the release `acq-desktop` in
   `W/bin`, and one `acq-desktop --no-window` (with `--account` where
   the store holds several) is started by the maker with the door's
   environment, its address the first line of its stdout. It connects
   to no daemon; the maker stops it before `teardown`.
3. **The runner** is start_session (fresh, Opus, `cwd` the world,
   `use_worktree: false`) from a turn typed in the desktop app: the app
   refuses it over Remote Control, so keep the prompt in the world as PROMPT.md
   for a start by hand. In the world the session loads no project
   instructions, memory or git state. There are no rails: the brief
   binds it (read the brief and the tour alone; the pages through the
   pane at the brief's addresses alone; the terminal through the door
   alone; write `REPORT.md`, `drafts/` and `work/` alone), and the
   report's "What I read or ran outside the world" is the record.
4. **The log.** The pane logs nothing. The door's `calls.csv` is the
   run's only call log; the brief has the runner cite the pane tool
   that showed each thing it quotes, and the record says the pane's
   actions were not counted. The runner writes its report with its own
   file tool, a task at a time, as the world's REPORT.md; the debrief questions
   are headings of the report, so no second turn is owed.
5. **The pane's traps**, for the brief: keyboard reload does nothing
   (open the address again or follow a link); the network listing shows
   same-origin GETs only, so a write's result is the page landed on and
   the tab's note; read_page with the interactive filter cuts off
   silently on a long page (get_page_text, `find`); hidden fields and
   tooltips read with the JavaScript tool; a click by `ref` can land
   beside its link where a click by coordinate hits; `wait` after a form
   submit before reading.
6. **Alongside a build.** The seat drives the copy in `W/bin`, so a
   worker's debug builds and the gate in the repository do not touch it;
   the two can run at once.

## Traps

- **The runner's harness may refuse it the report file.** A refused
  `REPORT.md` is left only in the task's output; the door's
  `report` command exists so the runner writes through the door, a
  part at a time as each task ends.
- **No redirect means no plan file.** A verb's output becomes a file
  another verb reads only through `run --out NAME`; without it a
  runner cannot try `--apply=FILE` at all.
- **A released build's default is the real provider (C88).** The door gives
  every command the mock world's whole environment (`mock_world.py`),
  so no leftover knob reaches one; a runner that reaches `acq` any other way
  has left the rehearsal. The brief forbids it and says why it is safe
  to write, price and cancel freely.
- **A world's path is its socket's.** A store directory deep under a
  temporary directory makes a socket path too long to bind; keep a
  world with a daemon short-pathed.
- **The harness reads a heredoc as shell.** Under the launch's rails it
  refuses a door command whose heredoc holds prose it cannot parse
  (`?` before an unclosed apostrophe) or JSON with escaped quotes. A
  runner may rewrite a refused call inline, or stop and ask, as its
  brief binds it. Any door command's heredoc may be
  refused, so every one has a file form: `W/drafts/NAME`, written by
  the runner's file tool, read by `report`, `debrief` or `call --from
  NAME`, or by the CLI door's `run --stdin`.
- **The rails deny what is not allowed, not what the harness calls
  safe.** A runner may run `date` outside the door; it reads nothing
  of the repository, but the record
  names it, as it names a harness's spill of a long output read
  outside W.
- **A long output is the runner's context.** The door prints the head
  of anything over 60,000 bytes and says so; a verb that needs that is
  a finding.
- **A report's counts are the runner's.** Unless the session
  recomputes the numbers in the task sections, the record says it did
  not.
- **A pristine torn down is gone.** It is made again only from the
  owner's files, so step 10 keeps it, and the ledger row names it. Make
  the copy before the briefs, and check it is there before a plan names
  it.
- **A missing pristine makes no world.** The door refuses a `--store`
  that is not a directory holding a `.db` (without that refusal a
  missing pristine would make a bare world, `store: []`); make the
  pristine's directory before its `setup`, and read `world.json`'s
  `store` list before a launch.
- **The seat's fix round ends with the gate run bare.** A check
  chained behind a `;` can fail unseen.
