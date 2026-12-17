# pacing-1 — The limiter in a crate of its own, no behaviour change

Builds the first step of #594. The owner, 2026-12-17, on the
investigation's recommendations (`audits/test-cost-2026-12/README.md`):
"I like the approach you've recommended, so keep to it and see how
much good you can build." Built on the session's branch; #594 stays
open, and the drafts below are his to accept when the branch lands.

## Goal

The limiter's arithmetic and the pure half of the header grammar are
`crates/acquisition-pacing`: a synchronous crate that links the
protocol crate alone and that the daemon alone links. Nothing a
journal line, a frontend or a test meets changes, and the daemon's
`spec.rs` passes as it stands. It matters because the daemon's test
unit is the slowest edit loop in the workspace, and pacing-3's
simulation needs the limiter where it builds in a second.

## Inputs

- #594. `audits/test-cost-2026-12/reports/poc-kernel.md`, section 1:
  the eight obstacles the prototype met. `poc/daemon-uses-kernel.patch`
  and `poc/acquisition-pacing/src/` beside it: the extraction as made
  at `cc7541aba`, a guide and no patch to apply.
- Held: invariants 1 and 2; C18 (state keyed by policy, per account
  for `Account` rules); C219 (a lane's count); C222 (a send's start);
  C223 (a route's opening); C211 (state filed under the account's
  id); C33 (the limiter's spec is test tables); C15 (the crates that
  hold rules link no runtime); C84 (the artifact mismatch: a test
  build writes the executables the plain build writes, so no cargo
  feature a test turns on); C122 (one test binary a crate); C154
  (the retirement rule).
- CI, at `0f8eb5888`: Gate (Linux) 49924388795 and Gate (Windows)
  49924388786, both `success`.

Drafts, recorded in one commit before the code:

- C1, its second and third sentences: "`acqd` is the only GGG sender:
  of the workspace's crates it links the protocol crate, the store,
  the transport crate and the pacing crate alone, and no package links
  it. The transport crate alone links an HTTP client, and only the
  daemon links it. The pacing crate links the protocol crate alone,
  and only the daemon links it."
- C15 names the pacing crate among the crates with no `async fn` and
  no runtime, in its text and its *Pinned*.
- `AGENTS.md`'s workspace table, after the daemon's row:
  "| `acquisition-pacing` | the rate limiter's arithmetic and the
  header grammar, with no I/O: every instant is the caller's |
  `decisions/network.md` |".
- `decisions/daemon.md`, "Not doing": the line on sending with no
  daemon loses "and the limiter as a crate of its own to serve it".
- `decisions/network.md`'s intro names the crate among the files its
  rulings bind. A *Pinned* that names `limiter.rs` follows the file.

## Decisions

1. **The crate links the protocol crate.** The limiter's status views
   build the protocol's status types. A mirror of those types in the
   crate would be a second copy of a contract.
2. **`spec.rs` stays where it is and changes only its `use` lines.**
   What it reaches becomes `pub`. An item made `pub` only because a
   test reads it says so in one doc line that names pacing-3, where
   it narrows. No test-support feature (C84).
3. **The grammar splits at I/O.** What reads a string moves. What
   reads an `http::HeaderMap` or a URL stays in the daemon's
   `policy.rs`, as an extension trait where a caller wrote
   `Policy::from_headers`.
4. **A lane is the limiter's.** `Lane` and `ASK_AGAIN` move with it,
   and `ladder.rs` re-exports them.
5. **The tools follow the files in the same commit**: check 5's edges
   and every path in `tools/arch-check.sh`, the globs and the anchored
   exclusions of `.cargo/mutants.toml`, the breakers' file lists. A
   breaker case each refuses a second crate that links the pacing
   crate and a runtime in it.
6. **No test is added and none retired.** Nothing new holds anything
   yet.

## Find first

- `git grep -n -E 'ratelimit/(limiter|policy)\.rs|limiter\\?\.rs' -- tools .cargo .github decisions AGENTS.md docs`:
  every tool, exclusion and *Pinned* that names a moved file.
- `git grep -n -E 'limiter::|policy::|use super::\*' -- crates/acquisition-daemon/src`:
  the callers of what moves.
- `git grep -n -E '\.policies\[|\.since\b|\.raw\b|\.issue\(|\.observe\(' -- crates/acquisition-daemon/src`:
  the tests that read the limiter's fields (decision 2).
- `git diff cc7541aba HEAD --stat -- crates/acquisition-daemon/src/ratelimit crates/acquisition-daemon/src/ladder.rs`:
  what moved since the prototype.

## Done when

- The drafts stand in a commit before the code, and
  `python3 -I tools/bothy.py check` passes on it.
- Under `crates/acquisition-daemon/src/ratelimit/tests` and
  `crates/acquisition-daemon/src/daemon/tests`, no line but a `use`
  line differs from the step's base.
- `cargo tree -p acquisition-pacing -e normal --depth 1` names serde,
  serde_json and the protocol crate, and nothing else.
- `git grep -n -E 'tokio|async fn' -- crates/acquisition-pacing`
  prints nothing.
- `tools/arch-check-breakers.sh` and `tools/mutants-compare-breakers.sh`
  pass, and the message says so.
- The message carries one measurement: the seconds from
  `touch crates/acquisition-pacing/src/limiter.rs` to the end of
  `cargo build -p acquisition-pacing`.
- The gate is green on the step's tree.

## Not in scope

- The model and the simulation: pacing-2 and pacing-3.
- The mixed-scope state (#593) and any change to what the limiter
  admits.
- Moving or splitting `spec.rs`, and narrowing what decision 2 opened:
  pacing-3.
- The choke point, the ladder's rules and the dispatcher.

## Rules

`TEMPLATE.md`. This machine runs as root: the gate is run through
the wrapper the launch names.

## Report

`TEMPLATE.md`.
