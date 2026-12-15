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
- `STEPS.md`, "Row 5" and "The worlds"; `reports/transients.md`, "The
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
   - at its worst: its corpus made again while it answers `named`, if
     its surface lets the two overlap, and what it does when they
     would (waits, answers over the old, refuses) if it does not;
   - how many corpora it holds at once at its most, and why.
4. **The time is read twice**: the eleven asks through the program,
   end to end as its client waits, median of eleven after one untimed;
   and what of that is the search, where the program or a trace can
   say. C229's 100 ms is the search's; the client's wait is recorded
   beside it with no bar.
5. **A store is changed as the yardstick changes one**, by the
   example that lands a tab (`git grep -n landed -- crates/acquisition-search/examples audits/corpus-memory-2026-12/measure.py`),
   never by a daemon and never in a world outside this step's copies.
6. **The driver is a tool of the audit**, beside `measure.py`, small
   enough to read whole; it starts a program, drives it, reads it and
   stops it, and leaves no process behind where it fails. It takes
   the program and the world as arguments, so the same driver can be
   run on another platform, where the memory is read by that
   platform's own count and the record says which.

## Find first
- `git grep -n 'fn main' -- crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`:
  the three programs.
- `git grep -nE 'Corpus::(load|read|of)|corpus::Holder|fn held' -- crates/acquisition-verbs/src crates/acquisition-window/src crates/acquisition-cli/src crates/acquisition-mcp/src crates/acquisition-desktop/src`:
  where each keeps its corpus and what makes it load again.
- `git grep -n 'vmmap\|footprint' -- audits/corpus-memory-2026-12/measure.py | head -20`:
  how a process's memory is read here.
- `ls ~/.cache/acq-investigation/steps/worlds`: the worlds to copy.

## Done when
- `STEPS.md` has a section, "The resident programs", with decision
  3's and 4's readings for each of the three programs at both worlds,
  beside row 5's for the example, and for each program one line:
  it holds C229's memory and time, or it does not, by how much and
  where.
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
