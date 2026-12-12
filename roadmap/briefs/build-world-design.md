# build-world-design — The build decides its world, and no rule says who may start real sending

## Goal
A build made in the tree opens a mock world of its own unless someone
names another, and a released build opens the user's. With that true,
the rules written about the actor go: the terminal check, the MCP's
spawn rule, and the hard rule on an agent's shell (#458, the owner's
ruling of 2026-12-11 in its comments). What those rules protected was
unproven code meeting GGG or a real store, which is a property of the
build and never of who typed. An agent with a released `acq` or
`acq-mcp` then does what a user can after the login.

Two steps, each its own commits, gate and cold review. Step 1 lands
first: step 2 alone would leave a session's bare `acq` free to start a
real daemon on the owner's world.

## Inputs
- #458 with every comment; `audits/simpler-daemon-2026-12/sweep/giveup-7-notes.md`,
  the list of what holds the actor rules (read at `7899c2ae`, so its
  line numbers are stale and its searches are not).
- C88 (the provider default), C13 (the MCP's door), C3, C139 and C14,
  which name them; C82 and C84 (`acq` and the `acqd` beside it are one
  artifact); C132 (the real-mode lock); C154 (a retirement names its
  holder); C122 (the harness's one isolation list).
- `crates/acquisition-protocol/src/provider.rs`, `ggg_mode`, and
  `crates/acquisition-store/src/world.rs`, `default_root`: the only two
  places a default is chosen.
- The spike, run on `e5eb02135`: with those two functions reading a
  compile-time stamp, a bare `acq` under an empty environment and a
  scratch `HOME` named provider mock and a world under the tree's
  `target/`, and wrote nothing under `HOME`. `cargo nextest run
  --workspace --all-targets` then failed two tests of 2065, the two
  that pin "unset is the real provider" (the protocol's and the CLI's
  `c88_` tests). The protocol crate built with the stamp set passed its
  test, and cargo rebuilt it when the stamp changed.
- The last push's CI: Gate (Linux) 48922570522 and Gate (Windows)
  48922570519, both success on `e5eb02135`.

## Decisions
1. **The mark is a compile-time stamp that the release workflow's build
   step alone sets**, read with `option_env!`. Not the cargo profile:
   the owner's words are that a build in the tree is a development
   build, and a tree's `--release` build is one. Not the executable's
   path: a copy would change worlds, and every start would probe the
   disk. An unstamped build copied anywhere stays a development build.
2. **Two defaults move and nothing else.** With no `ACQ_PROVIDER`, a
   development build wants the mock; with no `ACQ_STORE_DIR`, its root
   is a directory under its own tree's `target/`, fixed at compile
   time and spelled without `..`. The protocol and the store link no
   workspace crate (C1), so each reads the stamp itself; one test
   through the binaries holds that they agree. Both words still name
   either provider and any world in any build, and that naming is the
   deliberate act.
3. **A development build's logs default inside its world**, so a bare
   run writes nothing outside the tree.
4. **The released default is pinned where a released build exists**:
   `tools/release-smoke.sh`, with a scratch home and an observing verb
   that starts no daemon, reads that the extracted `acq` names the real
   provider and the platform's data directory. The gate's builds are
   unstamped, so the gate pins the development default.
5. **A test that means the real provider says so.** A test that removes
   `ACQ_PROVIDER` to get real mode now gets the mock and may still
   pass; each names `ggg`.
6. **A build from source is a development build** until its builder
   sets the stamp; `README.md`'s from-source line says how.
7. **Step 2 removes the rule, not the door.** The terminal check and
   the MCP's real-mode spawn refusal go with their words and tests.
   The MCP still never kills or replaces a daemon. The two tests that
   set `ACQ_PROVIDER=ggg` on a use door and rely on the refusal go in
   the rule's own commit, or they start a real daemon.
8. **What the owner keeps**: the first real contact of changed
   send-path code waits for his go-ahead. Who runs a live run is
   C172's (the owner runs anything live), which this step does not
   change.

Drafts, taken as written unless the tree disproves a sentence.

C88: "**C88 — A released build defaults to the real provider and the
user's world, a development build to the mock and a world in its
tree.** `ACQ_PROVIDER` and `ACQ_STORE_DIR` name either in any build;
an unknown provider word, or `ACQ_GGG` at all, is refused at start. No
rule says who may start a real-mode daemon: logging in is the person's
consent. The rails and one daemon per provider stand. *Why:* the rules
about a human and a terminal stood in for unproven code meeting GGG or
a real store, which the build decides and the typist never did; one
gate protects the relationship (C14, agents through one gate)."

`AGENTS.md`'s first hard rule: "**The build decides its world (C88).**
A build made in the tree opens the mock and a world under `target/`,
so a bare `acq` there reaches neither GGG nor the owner's store. Naming
the real provider with a tree build is a live run, and the first real
contact of changed send-path code waits for the owner's go-ahead (the
live-run skill). An installed release is a user's tool, and a session
may use it as a user does."

## Find first
- `git grep -n -e 'env_remove("ACQ_PROVIDER")' -e wanting_ggg -e '"ACQ_PROVIDER", "ggg"' -- crates`:
  every test that means real mode (decision 5).
- The searches of `giveup-7-notes.md`, section 1, run again: the
  rule's holders, words, skills and workflow comments (step 2).
- `git grep -n -e ACQ_PROVIDER -e ACQ_STORE_DIR -- tools .github .claude README.md`:
  every script and skill that sets the two words, to see which still
  need to.
- `python3 -I tools/bothy.py show C88`, `show C13`: where code cites
  each.

## Done when
Step 1:
- A test runs the built `acq` with neither word named and a scratch
  home, and reads provider mock and a root under the tree's `target/`
  whatever that world holds; nothing is written under that home. No
  test starts a bare `acqd`, which would create and lock the tree's own
  world: it reads the same two functions.
- `tools/release-smoke.sh` holds decision 4, and `release.yml`'s build
  step is the one place the stamp is set.
- C88 reads as drafted with its pin line, but for its sentence on who
  starts a real-mode daemon, which step 2 replaces, recorded in the
  commit before the code's; `README.md`, the references and the mock-session skill
  say what is now true.
- The gate exits 0 on the step's tree.

Step 2:
- `git grep -n -e human_present -e 'is_terminal' -- crates/acquisition-client/src`
  finds no door check, and the MCP in real mode spawns into an empty
  socket: a test shows it under the rails that send nothing.
- C13, C3 and C139 are amended, C14 names a pin that exists, and each
  retired test has its `retired X; held by Y` line. The two "Not
  doing" lines that name these rulings stand: a login stays a person's
  act, and a GUI still hosts no daemon.
- `AGENTS.md`'s hard rule reads as drafted; the live-run skill, both
  workflows' opening comments and the README's three lines match.
- The gate exits 0 on the step's tree.

## Not in scope
- The launcher and the one isolation list: #540. The mock-session
  skill loses only the lines the new default makes untrue.
- A development build and the OS keyring: a bare mock login still
  writes the mock's entries there. Raise it in the report.
- Any guard keyed on a harness's variable: ruled out in #458.
- The limiter, the rails and the block's closure: untouched.

## Rules
`TEMPLATE.md`. This step adds: no `acq` is run with a stamped build
outside `release-smoke.sh`'s scratch home, and a stamped build never
goes into the tree's own `target/`.

## Report
`TEMPLATE.md`.
