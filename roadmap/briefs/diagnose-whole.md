# diagnose-whole — a diagnosis names no account and says every closure

## Goal
`acq diagnose` is pasted into public issues. After this step it carries no
account's name or id in the two states where it does today (#686), and with
no daemon running it says each closure that stands on disk (#519), so a
person whose daemon exited under a Cloudflare block reads that it stands,
until when, and that waiting is all there is to do. #686 holds the next
release.

## Inputs
- Issues #686 and #519, each checked against today's code: both stand.
- Rulings: C243 (the closures on disk are read through the store), entered
  in this brief's commit; C216 and C217 (the ladder and its file); C211
  (what the daemon remembers is keyed by the account's id); C237 (an
  account forgotten); C201 (a facts file kept across a rename); C12, C1
  (two surfaces; the store links no workspace crate); C124 (a read never
  migrates); C146 (a count says what it counts).
- `crates/acquisition-verbs/src/diagnose.rs`: `Frontend::diagnose`, the
  accounts it feeds `Redactor::new`, `rails_on_disk`, `earlier_names`.
- `crates/acquisition-store/src/world.rs`: `RailsState` and `read`, the
  shape to follow (one format, one strict read, the daemon's and the
  diagnosis's); `World::closures_path`.
- `crates/acquisition-daemon/src/ladder.rs`: `OnFile`, `read`,
  `write_logged`, `State::bound`.
- `crates/acquisition-cli/src/daemon_cmd.rs`, `closures_text`, and
  `acquisition_verbs::words::closure_words`: the words, which exist.

## Decisions
1. **The redactor is fed from every place the document can name an
   account**: beside today's, the `refresh_failed` marks and the closures'
   routes of a running daemon's report, and the routes of the closures on
   disk. A route's account part is what follows its `@`, one function for
   the journal's, the report's and the file's.
2. **Where the index cannot be read, the names come from the account files
   that stand in the world**, by the store's read-only door: each facts
   file's recorded ids and profile names, and its file's own name; and from
   what a running daemon lists. The issue asks for the daemon's list alone.
   With no daemon there is none, and the log's `logged in as <name> (<id>)`
   would be printed. A file that does not open gives its file name. What
   can still not be known is said in the module doc.
3. **The closures file's format moves to the store** as a type of its own
   with a strict read, and the daemon's ladder reads and writes through it.
   The bytes on disk do not change, and a file today's build wrote reads
   the same. What the ladder decides, bounds, refuses to start over or
   logs does not change: this is invariant 3's file, so a test of the
   ladder that needs an edit beyond a type's name is a stop, reported.
4. **A diagnosis with no daemon carries the closures** beside the rails
   file's marks, as the protocol's `Closure`, so the CLI prints them by
   `closures_text`. An `until` further off than the ladder's cap is said as
   the daemon would hold it, by one bound both read, if that costs no new
   edge; else as the file has it, and the report says so. A file that
   cannot be read says why in its place, and the marks still print.
5. "nothing: no account's refresh disabled" is said only where no closure
   stands either.

## Find first
- `git grep -nE "Closure|OnFile" -- crates/acquisition-daemon/src/ladder.rs crates/acquisition-daemon/src/daemon crates/acquisition-daemon/src/tests/ladder.rs`
- `git grep -n "refresh_failed\|closures" -- crates/acquisition-protocol/src crates/acquisition-verbs/src`
- `git grep -nE "ladder|closures" -- .cargo/mutants.toml tools .github`: what
  names the lines that move, and the breaker or mutation run then owed.
- The tests over a diagnosis: `git grep -n "diagnos" -- crates/*/tests`.
- What else in the document can name an account and is fed to nothing.

## Done when
- A test plants, with a daemon running, a mark and a closure for an account
  the index lacks, and an index that does not read: the document and the
  text hold neither name nor id, and two accounts stay told apart.
- The same with no daemon, the log holding `logged in as`.
- With no daemon and a closure of each kind on disk, the JSON holds each
  and the text says each, its end, and that nothing opens it sooner; with
  none, today's words stand; an unreadable file is said as one.
- A closures file in today's bytes, kept as a fixture, reads to the same
  closures in the store's test and at a daemon's start.
- C243 names its pins; `World::closures_path`'s doc and `ladder.rs`'s say
  who reads the file.
- `tools/gate.sh` exits 0, and each breaker script the change owes.

## Not in scope
- The protocol crate, what a daemon does under a closure, and any verb
  that opens one.
- A closure said by a verb other than `diagnose` with no daemon.

## Rules
`TEMPLATE.md`. Mock worlds only.

## Report
`TEMPLATE.md`. Add the text a person reads for a Cloudflare block on disk.
