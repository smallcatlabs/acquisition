# layout-6 — The bar read on the programs that stay resident

## Goal
C229's bar is a resident program's, and every figure of
`audits/corpus-layout-2026-12/STEPS.md` was read from an example on
the system's allocator (#565). This step reads the bar on the three
programs a user leaves running, on this Mac, and says for each
whether it holds. It measures; what a reading shows to be wrong is a
finding and a step of its own, unless the fix is a line.

## Inputs
- #565, and C229 (`python3 -I tools/bothy.py show C229`), C213 (only
  `acq` allocates through mimalloc), C48, C88 (the build decides its
  world), C185.
- `roadmap/briefs/corpus-layout-design.md`, decision 11: what the bar
  counts, and its two edges, the floor and the ceiling.
- `audits/corpus-layout-2026-12/STEPS.md`, "Row 5" and "The worlds";
  `audits/corpus-layout-2026-12/reports/transients.md`, "The
  allocator, six ways": what mimalloc read on the example.
- `.claude/skills/mock-session/SKILL.md`: how a session runs a program
  of the tree in a world of its own.
- `CLI-REFERENCE.md` (`acq web`), `MCP-REFERENCE.md` (the `search`
  tool), `crates/acquisition-desktop/src/main.rs`'s module doc.
- The owner's word on this series (`roadmap/briefs/layout-4k.md`,
  Goal): a simple system a little under a mark over a fragile one at
  it.

## Decisions
1. **The programs are read as they ship.** `acq web`, `acq-mcp` and
   `acq-desktop`, built by `cargo build --release --workspace` from
   the tree with no feature, variable or setting a user would not
   have, each over a copy of `owner-1000000` and of `w1000000` made
   under this step's own directory. The mock provider, no daemon
   spawned and no keyring, as the mock-session skill sets them.
2. **Each is driven through its own surface, by a client as a user's
   is**: `acq web` by requests to its listener, `acq-mcp` by JSON-RPC
   on its stdio, the desktop window by what its page asks of its
   listener (a headless browser, as the gate's browser tests drive
   it, or the page's requests sent as the page sends them; say
   which). Memory is the program's own process, never the browser's.
3. **What is read, for each program and world**, in megabytes as
   `STEPS.md` reads them (dirty with what was swapped, and the peak
   footprint):
   - held, after its first search;
   - after 40 searches that each make it load its corpus again, by
     whatever makes that program load again (find it: a turn of
     membership, a changed store), with the reading at its most;
   - at an ordinary landing: one tab changed in its store, then a
     search, which a holder answers by advancing the corpus it has;
   - at its worst: a whole load, not an advance, made while it
     answers `named`. The yardstick forces one by landings that grow
     the distinct values until the tables double (`corpus-bytes.rs`,
     `doubling`); do the same to the program's store, or find what
     else makes that program load whole, and show that the load was
     whole (its time and its peak beside an advance's). Whether a
     search can overlap a load on that program's surface is its own
     line: if they cannot overlap, say what the program does when
     they would (waits, answers over the old, refuses), and its worst
     is the load alone;
   - the ceiling: `owner-1000000` repeats one copy's vocabulary, the
     floor, so each held reading is also given with the tables' bytes
     counted once for each copy, as `measure.py`'s `where` counts
     them for the example, with the command and its inputs;
   - how many corpora it holds at once at its most, and why.
4. **The time is the client's wait, and the search's where it can
   be told.** The asks the yardstick times (the third "Find first"
   command) are sent through the program, end to end as its client
   waits: the median of eleven after one untimed, with the least and
   the most, and a bar is met where the whole range is under it, as
   the series reads every time. C229's 100 ms is the search's. Where
   the client's whole wait is under 100 ms the search is too, and
   that is the verdict. Where it is over, the program is not changed
   to tell the two apart: the record gives the wait, the example's
   time for the same ask on the same world, and what a sampler
   (`sample`, as `reports/profile.md` used it) attributes to the
   search and to what surrounds it, or says the search's time was not
   told apart.
5. **An ask a surface cannot make is marked so, not added.** MCP and
   the web listener take a search request as it is. The desktop
   window asks by an address and what it wants of it, and keeps what
   an equal ask gave: for each of the yardstick's asks the record
   names the window's ask that is its equal, or says the window
   cannot ask it, and a repeat the window answers from what it kept
   is recorded as that and timed beside one it evaluates.
6. **A store is changed as the yardstick changes one**, by the
   example that lands a tab (`git grep -n landed -- crates/acquisition-search/examples audits/corpus-memory-2026-12/measure.py`),
   never by a daemon and never in a world outside this step's copies.
7. **The driver is a tool of the audit**, beside `measure.py`, small
   enough to read whole; it starts a program, drives it, reads it and
   stops it, and leaves no process behind where it fails. It takes
   the program and the world as arguments, so the same driver can be
   run on another platform, where the memory is read by that
   platform's own count and the record says which.

## Find first
- `git grep -n 'fn main' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`:
  the three programs.
- `git grep -nE 'Holder|fn corpus|\.corpus\(' -- crates/acquisition-search/src/corpus.rs crates/acquisition-verbs/src crates/acquisition-window/src crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`:
  where each keeps its corpus, and what makes a holder advance it or
  load it whole.
- `git grep -nE 'fn asks|fn warm|scoped|"one"' -- crates/acquisition-search/examples/corpus-bytes.rs`:
  the asks the yardstick times; read their definitions.
- `git grep -n 'vmmap\|footprint' -- audits/corpus-memory-2026-12/measure.py | head -20`:
  how a process's memory is read here.
- `ls ~/.cache/acq-investigation/steps/worlds`: the worlds to copy.

## Done when
- `STEPS.md` has a section, "The resident programs", with decision
  3's, 4's and 5's readings for each of the three programs at both
  worlds, beside row 5's for the example, and for each program one
  line: it holds C229's memory, at the floor and at the ceiling, and
  its time, or it does not, by how much and where; a time that could
  not be told apart from its surroundings is said so, not passed.
- Each difference from the example that is over a tenth is explained
  by a reading (the allocator, a second corpus kept, a copy made to
  render), not by a guess; one that cannot be explained is said so.
- The driver is in the tree with the command that took each reading.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope
- Linux and Windows: read after this step with its driver, by the
  session that orders the work.
- Changing a program so that it holds the bar, beyond a line; the
  allocator (C213); any change to the search crate.
- The owner's store, a daemon, the real provider.

## Rules
`TEMPLATE.md`. Besides: every program runs with `ACQ_PROVIDER=mock
ACQ_NO_SPAWN=1 ACQ_NO_KEYRING=1` and a store directory under
`~/.cache/acq-investigation/layout-6/`; a reading runs alone on a
settled machine (`sysctl -n vm.loadavg`, the first figure under 2)
under `caffeinate -i`; the owner's items never enter the tree or a
report, counts and the game's own texts only.

## Report
`TEMPLATE.md`.
