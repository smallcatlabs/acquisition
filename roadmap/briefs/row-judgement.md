# row-judgement — Whether this daemon can read a stored row is judged once

Builds #545.

## Goal

"Can this daemon read this stored job row" has one answer, given by
one function that the restore and every lookup by id call, so a class
of unreadable row cannot be known to one and missed by the other. A
lookup of a row on a parent loop is then refused as the restore's log
names it.

## Inputs

- C47 (bad stored input is a structured error, never a panic and
  never "no job"); C6 (the table answers for a job memory does not
  hold); C23 (a parent's tally); C116 (no id in user-facing text).
- `daemon/queue.rs`: the restore's judgement (the `why` match after
  `load_open`), `stored_job`, `stored_result`, `known_kind`, `Chain`.
  `daemon/entry.rs`: `Entry::from_row_read`, `Entry::from_row`.
  `daemon.rs`: `Refusal::unknown_state`, `unknown_kind`,
  `unreadable_outcome`.
- `daemon/tests/queue.rs`,
  `c47_a_tree_holding_a_row_this_daemon_cannot_read_fails_at_the_restore_whole`.
- The issue: `gh issue view 545`.
- CI on `ed0886d32`: Gate (Linux) 49037436298 and Gate (Windows)
  49037436360, both success; nothing pushed since.

## Decisions

1. **Readability is a property of the row and its stored parents,
   never of who asks.** Today the two sides differ on one more row
   than the issue names: a finished row of a kind this daemon does
   not know. The restore calls it unreadable when it is loaded as the
   child of an open parent, and so fails that whole tree; a lookup
   answers it as it stands; and the same row standing alone is
   answered by both. **The lookup's side wins.** A finished row is a
   record: nothing will run it, so its kind is a label, and what must
   read is its state word and its outcome. A tree with such a child
   restores, and the parent's tally counts the child as it ended.
   This rules out an answer that depends on whether the row's parent
   happened to be open at the last start.
2. **The classes, as one enum with one rendering each.** A state
   word not known. An open row of a kind not known (it cannot be
   run). A finished row whose written outcome does not read. A row
   whose stored parents lead back to it. One function returns the
   class or none; the restore's log line and a lookup's refusal both
   render from the class, so their words cannot drift. The order the
   restore judges in today (the loop first) is kept.
3. **The loop needs the parents, so the judgement takes a way to ask
   for one.** The restore answers from the rows it loaded; a lookup
   reads `parent` from the table, row by row up the chain, stopping
   at a root, at the row it started from (on the loop) or at any row
   seen twice (under a loop, which is readable and fails with its
   tree as now). `Chain` is the walk; give it the one shape both can
   call. A lookup's walk is bounded by the rows it has seen.
4. **`Entry::from_row_read` goes** if the one judgement in front of
   `Entry::from_row` leaves it nothing to do; `stored_job` and
   `stored_result` call the judgement and then the plain mapping.
5. **The c47 test becomes a table**: one row per unreadable id,
   holding the stored row, the class, and what `status`, `cancel`
   and `result` answer; the trees and their tallies stay as
   scenarios around it. The finished child of an unknown kind moves
   from the unreadable rows to a tree that restores. No case is
   dropped: a case the table no longer states is named in the commit
   with what holds it (C154, the retirement rule).

## Find first

- `git grep -n 'known_kind\|from_row_read\|unknown_state\|unknown_kind\|unreadable_outcome\|Chain::of' crates/acquisition-daemon/src`:
  every place readability is judged or said.
- `git grep -n 'cannot read\|lead back' crates/*/src crates/*/tests`:
  the words, and any golden or frontend test that holds them.
- `git grep -n 'stored_job\|stored_result' crates/acquisition-daemon/src`:
  the lookups' callers (`status`, `cancel`, `result`, a wait).

## Done when

- One function judges a stored row, and
  `git grep -n 'known_kind' crates/acquisition-daemon/src` shows no
  caller outside it and the kind table's own uses.
- In the c47 test's table, each row on a loop is refused by `status`,
  `cancel` and `result` in the words the restore's log gives it. It
  fails on the parent commit.
- A tree whose only odd row is a finished child of an unknown kind
  restores and runs, its parent's tally counting that child, and the
  child answers by id. It fails on the parent commit.
- No wire shape and no golden changes; a refusal's words that do
  change are read as what a user now reads, and the commit says why.
- `tools/gate.sh` exits 0.

## Not in scope

- Repairing or pruning an unreadable row: it stays on disk as
  written.
- The list's reading of the table (`job_list`), unless it judges
  readability itself; then it calls the one function.

## Rules

`TEMPLATE.md`. Also: do not push; no closing keyword in a commit
message; run the gate in the foreground, a new log file each run, in
your scratch directory.

## Report

`TEMPLATE.md`. Before building, say if a decision above has a fault.
