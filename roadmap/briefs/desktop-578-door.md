# desktop-578-door — A window from before an update opens no door to a daemon

Issue #578, the third of its four briefs, after `desktop-578-round`;
`desktop-578-window` follows, and its close closes #578. Builder: Opus.

## Goal

A desktop window left open across an update of Acquisition replaces no
daemon. At a click it says "Acquisition was updated since this window
opened: close it and open it again", and whatever the daemon was
running goes on. A window opened since the update reaches a daemon as
`acq` does: it starts one where none runs and replaces one left from
another build. No program uses this door yet: the window takes it in
`desktop-578-window`.

## Inputs

- C233 as the owner's session amends it: only a person's click opens
  the use door, which is `acq`'s: it starts `acqd` where none runs and
  replaces one of this world that is not the `acqd` beside the window.
  A window whose sibling `acqd` is no longer the file it was at the
  window's start opens no door: it replaces nothing, and says to close
  it and open it again. The window holds no connection, and asks the
  daemon nothing while it watches no refresh. Its `Unbuilt (#578)`
  stays until the window's brief.
- C232 (a click is a command typed at the terminal: its rights). C10
  (a use door may replace a mismatch; an observer never spawns or
  replaces) and C84 (the identity is the contract and the artifact).
  C82 (a frontend spawns only the `acqd` beside it). C27 (a client that
  disappears leaves its jobs running). C116 (no id in user-facing
  text). C122 (pinned once, at the lowest crate).
- `crates/acquisition-client/src/artifact.rs`, its module doc: the
  sibling is identified at the moment of a comparison, never cached.
- `refresh::Round`, as `desktop-578-round` left it.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **`Frontend::window(via)`**, a third door beside `human` and
   `agent`. `Door` gains `Window { sibling: Option<FileIdentity> }`: the
   `acqd` beside the program as
   `acquisition_client::artifact::sibling()` identifies it at the call,
   none where it finds none. The desktop program links no client crate
   and gains no edge, so the value is the verbs'. `Door` stops being
   `Copy`. It has one reader, `Frontend::connect`, where a `Window`
   takes `ConnectOptions::interactive`, the terminal's rights whole. A
   field on `Frontend` instead would break the six tests that build one
   by literal. No file of the client crate changes: its door has no
   third policy.
2. **A window from before an update opens no door.**
   `Frontend::connect` (an apply's) and `Frontend::observe` (a
   reading's and, through `attach`, a cancel's) begin a `Window`'s call
   by identifying the sibling again. The same file (`same_file_as`), or
   none at either look (the door then says its own words, as `acq`'s
   does): the call goes on. Otherwise it is `Fault::Updated`, with the
   Goal's sentence. No daemon is contacted first: an observer that met
   the newer daemon would say to stop it, the wrong act for an old
   window. The identity alone decides, never a hash: a reinstall of the
   same bytes costs one reopen and stops nothing.
3. **The fault's sentence carries its remedy.** `fault_words` says it
   as it stands, in the arm that says a fault's own words, with no
   `Way`, no `Act` and no `next`: a `next` is a command run from a
   terminal, and this act has none. So the terminal's and the MCP's
   spellers gain no arm. Its kind is the existing `incompatible` (this
   program and the `acqd` beside it are no longer one build): a new
   kind is a word every frontend's reader learns for a fault only a
   window meets.
4. **A window watching a refresh when its sibling changes says the
   same sentence, and its round is over.** `Round::read` and
   `Round::stop` meet `Updated` at their door: the document's `fault`
   is the sentence, `open` is false and `again` is absent, because the
   file the window started beside does not come back, so no later
   reading could differ. The refresh goes on untouched: the round holds
   no connection, the check stands before any contact, and a job
   outlives its client. Its end is the terminal's to say (`acq
   result`), and a reopened window's once #580 shows a refresh it did
   not start.

## Find first

Each lists candidates; the report says which are in scope.

- The door's readers, and the literals a `Door` that is not `Copy`
  touches:
  `git grep -n -e 'door: ' -e 'Door::Human' -e 'Door::Agent' -e 'self\.door' -- crates/acquisition-verbs crates/acquisition-cli crates/acquisition-mcp crates/acquisition-desktop`
- Every door the verbs open, to see which pass `connect` and `observe`
  (the quote and `daemon status` open the client's observation
  themselves, and are not a window's):
  `git grep -n -e 'Client::connect' -e 'Client::observe' -e '\.connect()' -e '\.observe()' -e '\.attach()' -- crates/acquisition-verbs/src`
- The sibling's identity, the faults that say their own words, and the
  kind:
  `git grep -n -e 'fn sibling' -e same_file_as -e 'fault.to_string()' -e '"incompatible"' -- crates/acquisition-client/src crates/acquisition-protocol/src crates/acquisition-verbs/src`

## Done when

- Verbs tests in `crates/acquisition-verbs/tests/daemon.rs`: a `Window`
  door whose kept identity is not the sibling's refuses `connect` and
  `observe` as `Updated`, in the Goal's sentence, which names no id,
  and a daemon with an open job keeps its pid and its job; one whose
  kept identity is the sibling's connects as `human` does.
- A verbs test: an open round read, and one stopped, through a `Window`
  door whose kept identity is not the sibling's says the sentence, is
  over with no `again`, and its job is still open in the daemon.
- The golden of the round's document gains that state.
- `git show --stat` of each commit names no file under
  `crates/acquisition-client`, `-cli/src`, `-mcp`, `-protocol`,
  `-daemon`, `-desktop` or `-window`, and no `Cargo.toml`: `acq` and
  `acq-mcp` reach a daemon as they did.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- The texts and the round: the two briefs before. The program calling
  `Frontend::window`, the routes, the page and the staged process test
  `a_window_from_before_an_update_replaces_nothing`:
  `desktop-578-window`, where a click exists.
- `acq`'s own door and any policy of the client's: a `human` door
  replaces as it does today.
- A hash of the sibling at the window's start, a watch on the file, and
  a stale window reading the ledger to say a round's end.
- Any request or answer on the wire, and any crate edge. Stop and say
  so if one is needed.
- Sign in (#581), which takes this door.

## Rules

`TEMPLATE.md`, and:
- One heavy job at a time on this machine: `free -g` before each.
- Do not push, write no close commit, and do not touch
  `roadmap/README.md`.

## Report

`TEMPLATE.md`.
