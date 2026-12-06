# Give-up 3 — replacing a mismatched daemon whatever it is doing (C10, C84)

Tree read at `7899c2ae`. Read only; nothing was built or run.

Counts (`giveup-3.tsv`, 79 rows): **4 `goes`** (13 production lines, 4
test lines, all in `acquisition-client`) and **75 `may-stay`** (2,824
lines, added to no total). The `goes` total is small on purpose: which
of the two identity values stays is the design's, so every item that
exists for one value alone is `may-stay`, tagged in its reason:

| tag in the reason | rows | production | test | what it is |
| --- | --- | --- | --- | --- |
| `A (if the artifact is the value dropped)` | 28 | 330 | 420 | the artifact: verdict, wire field, file id, hash, its tests |
| `B (if the contract revision is the value dropped)` | 12 | 101 | 0 | the revision: build script, constant, wire fields, predicate |
| `Joint with give-up 7` | 3 | 17 | 0 | the verbs' `Door` (Human or Agent) |
| no tag (rewritten whichever stays) | 32 | 637 | 1,319 | the functions and tests that handle both values or the never-replace rule |

(The script's sum printed A as 360 and 390: the daemon's `artifact.rs`
is a whole-file row whose lines 44-73 are its test module, moved here
to the test column. B's 56 lines of `build.rs` are a build script: say
whether that is a production line by hindsight's definition.) A inside
the three crates: client 120, daemon 59, protocol 93 production; the
store's 58 are outside them. One of A or B would become `goes` once
the value is chosen; they are alternatives, never a sum.

## The two values, from the code

- **The shared-contract revision.** Computed at build time by
  `crates/acquisition-protocol/build.rs:43-56` through `digest.rs`
  (shared with `crates/acquisition-search/build.rs`, C98): SHA-256,
  first twelve hex digits, over the root `Cargo.toml`, `Cargo.lock`,
  the protocol and store manifests and their `src` trees. A constant
  both sides compile in (`crates/acquisition-protocol/src/lib.rs:42`);
  the comparison is one string equality
  (`crates/acquisition-client/src/client.rs:767`). The daemon's own
  sources are not inputs (`build.rs:5-7`), so alone it misses a
  daemon-only edit ("a stale daemon keeps serving", `client.rs:138-140`).
  It has readers the handshake does not own: the journal header
  (`crates/acquisition-daemon/src/rails.rs:497`), the startup line
  (`daemon/start.rs:519`), a backup's manifest, a persisted format
  (`crates/acquisition-verbs/src/backup.rs:103-109,364`), `acq
  --version` (`crates/acquisition-cli/src/cli.rs:22`), `acq version
  --json` and `diagnose` (`crates/acquisition-verbs/src/diagnose.rs:146`),
  `daemon_status` and the dashboard (`daemon/server.rs:471,504`). C193
  (unbuilt, #212) also rests on it: "It refuses to migrate while a
  daemon of another contract revision is live".
- **The daemon artifact.** Computed at run time: the daemon opens its
  own executable once at startup, takes its file identity (path, length,
  mtime, device and inode, or volume serial and file index on Windows)
  and its SHA-256 (`crates/acquisition-daemon/src/artifact.rs:20-42`),
  and reports them in `hello`. The client opens the sibling `acqd` at
  every handshake, never cached, and compares: same file id, length and
  mtime is the same file; otherwise it hashes the sibling
  (`crates/acquisition-client/src/artifact.rs:139-167`). It is not a
  value of the client: it says nothing of the frontend's own code, so
  alone it misses a frontend rebuilt against an old sibling
  (`client.rs:135-138`). Its other readers: the journal header's
  `daemon` (`rails.rs:498`) and the startup line, which the live-run
  record holds every header to (`tools/persist-verify.py:39-61`,
  `.claude/skills/live-run/SKILL.md:117-124`).
- **Which could stay.** Either, as the code stands. The revision is the
  cheap one to keep (a constant, one comparison, seven other readers)
  and the artifact the costly one to keep (three files, the store's
  file id on two platforms, an open of the sibling at every handshake,
  and outside the crates the gate's `features` and `artifacts` stages,
  the feature pins and the daemon tests' rule of no dev-only feature).
  But the revision as computed does not see the daemon's sources, and
  the artifact does not see the frontend's: one value that sees both is
  neither as built. The paper's "one build (C82, one installation)" is
  what would let one cover both.

## 1. Searches

- `python3 -I tools/bothy.py show C10`, `show C84`, and `show` of C82,
  C86, C147, C185, C13, C88, C3, C83, C157: the rulings and where code
  holds them.
- `git grep -n -w -e C10 -e C84 -- crates` (by file, then by line in
  tests and the outer crates): every citation.
- `git grep -n -i -e artifact -- crates ':!*.md'` and `git grep -n -i -e
  'contract_rev\|CONTRACT_\|contract revision\|shared-contract' --
  crates`: the two values by name.
- `git grep -n 'CONTRACT_REVISION\|VERSION_WITH_CONTRACT' -- crates`:
  every reader of the revision.
- `git grep -n -e sha256_of_open -e 'sha256_of\b' -e file_id -e
  'world::canonical' -- crates`: who else reads the store's helpers.
- `git grep -n -e ConnectOptions -e NeverReplaces -e NotReplaced -e
  NotSpawned -e autonomous -e 'interactive(' -- crates`, and `-e
  'Frontend::human' -e 'Frontend::agent' -e 'Door::Agent' -e
  'Door::Human'`: the rule that a frontend may not replace.
- `git grep -n -e link_beside_this_test -e place_link -e 'same_file(' --
  crates`: the harness's sibling link.
- `grep -n -i -e artifact -e feature -e C84 -e mismatch tools/gate.sh`,
  then the header and the `artifacts` and `features` stages read whole;
  the same words through `tools .github .githooks .claude`.
- `grep -n -i` of the property's words in `CLI-REFERENCE.md
  MCP-REFERENCE.md README.md GLOSSARY.md TESTING-NOTES.md`, and `git
  grep -c -i` of them under `crates/*/tests/goldens` and
  `crates/*/tests/fixtures`.
- `grep -n -i` of `artifact mismatch`, `contract revision`, C84, C10,
  `never replaces` in `decisions/*.md AGENTS.md`.
- Read whole: the client's `artifact.rs`, `door.rs`, `client.rs`
  1-1110 and 1630-2260 and its tests named in the rows; the protocol's
  `build.rs`, `digest.rs`, `src/artifact.rs`, `lib.rs`, the bootstrap
  plane of `protocol.rs`; the daemon's `artifact.rs` and the hello and
  stop arms of `daemon/server.rs:163-220`; `daemon_observe.rs`; the
  MCP's `daemon_status.rs`; the verbs' `daemon.rs`.

## 2. Pins

Tests:
- `crates/acquisition-cli/tests/daemon_observe.rs:40` C10's named pin
  (observation never spawns or replaces); `:190` a partial install
  refuses "still, after a respawn"; `:250` the artifact dimension.
- `crates/acquisition-mcp/tests/daemon_status.rs:24` the MCP's `c84_`.
- `crates/acquisition-client/src/artifact.rs:181`, `:231` the
  comparison; `crates/acquisition-daemon/src/artifact.rs:54` the
  daemon's half; `crates/acquisition-client/src/client.rs:2794` each
  dimension named apart.
- `crates/acquisition-client/src/door.rs:1171` the door table: rows at
  `:749-764` (a mismatch replaced; an autonomous door never replaces),
  `:1084-1164` (the replace path's stop and respawn).
- `crates/acquisition-client/tests/contract.rs:163`, `:636` the
  bootstrap plane across a contract mismatch; `:1008` a failed stop on
  the replace path (C147).
- `crates/acquisition-protocol/tests/wire.rs:697`, `:747-809` the hello
  reply's shape; fixtures
  `crates/acquisition-protocol/tests/fixtures/wire/bootstrap/hello.json`
  and `hello_reply.json`; `tests/line_endings.rs:11` the digest's inputs
  at LF.
- `crates/acquisition-verbs/tests/documents.rs:1184` the report's ten
  identity keys.
- `crates/acquisition-daemon/src/daemon/tests/bearer.rs:935` and
  `rails.rs:1931` the journal header's `contract`.

Checks and CI:
- `tools/gate.sh:35-49` and `:131-188` the `artifacts` stage; `:51-63`
  and `:242-257` the `features` stage, whose failure words cite "C84,
  the artifact mismatch" at `:251`. `tools/gate-breakers.sh:183,200-206`
  break the `features` stage.
- `.github/workflows/gate-linux.yml:143-152` CI runs `--only features`.
- `crates/acquisition-cli/Cargo.toml:36-59` the feature pins, there so
  a test run writes the same `acqd` bytes; the same reason in comments
  at `acquisition-client/Cargo.toml:29`, `acquisition-daemon/Cargo.toml:58,63`,
  `acquisition-store/Cargo.toml:15,30`, `acquisition-search/Cargo.toml:41`,
  `acquisition-mcp/Cargo.toml:34`, `acquisition-desktop/Cargo.toml:17`,
  `acquisition-loopback/Cargo.toml:14`.
- `tools/release-smoke.sh:91-95` (`acq version --json` names the
  sibling), `:121-125` and `:152-155` (the daemon running is the
  extracted `acqd`, read from the report's artifact path).
- `tools/persist-verify.py:39-61` and `tools/persist-check.sh:295` the
  journal header's two values.
- `tools/docs-check.sh:334` leaves `ACQ_CONTRACT_REVISION` out of the
  knob check.
- `tools/arch-check.sh` and `.githooks`: no line found that names C10,
  C84 or either value.

## 3. Words a user meets

- `CLI-REFERENCE.md:30`, `:557` "the shared-contract revision the
  daemon handshake compares — a digest over the protocol and store
  crates' manifests and `src` trees … and the sibling `acqd` a job
  command would start"; clap source `crates/acquisition-cli/src/cli.rs:348-359`,
  and `:19-22` (`--version` prints `(contract <revision>)`).
- `CLI-REFERENCE.md:904`, `:916` "contract revision, the executable it
  runs from and its hash … a daemon of another contract, artifact,
  provider or world … `contract_matches`, `artifact_matches` …
  `artifact_relation`: `same_file`; `same_bytes` …"; clap source
  `cli.rs:977-1004`.
- `CLI-REFERENCE.md:905`, `:927` "this build's — its contract and
  artifact — or another's"; `cli.rs:1005-1006`.
- `MCP-REFERENCE.md:42` and `crates/acquisition-mcp/src/server.rs:956`
  "which of the four match this server (`contract_matches`,
  `artifact_matches`, …) … (never replaced here)";
  `crates/acquisition-mcp/src/describe.rs:14-15`, `:38-39`.
- `README.md:213` "build identity and sibling acqd"; `README.md:274-276`
  "After an update, the next job command replaces the older build's
  daemon. `jobs`, `status` and `daemon status` only observe".
- `GLOSSARY.md:13-18` "*autonomous* for an agent, which never replaces
  one (`ConnectOptions`)".
- `TESTING-NOTES.md:152` "the `src/` the contract revision and the
  search's build name digest".
- Refusals: `crates/acquisition-client/src/client.rs:600-603` "this
  client never replaces a daemon — resolve it with the CLI (`acq daemon
  stop`)"; `:1012-1027` "is another contract (…)", "runs another
  artifact (…)"; `:605-623` "still, after a respawn … build or install
  them together"; `crates/acquisition-cli/src/daemon_cmd.rs:21` "a job
  command (`acq profile`, `acq refresh --apply`) replaces it";
  `crates/acquisition-mcp/src/told.rs:95` "this server never replaces a
  daemon — a person stops it from a terminal".
- Goldens: `crates/acquisition-cli/tests/goldens/diagnose/no_daemon.txt:25`
  "acq <version> (contract <contract>)" (the normaliser,
  `crates/acquisition-cli/tests/harness/mod.rs:770`);
  `crates/acquisition-verbs/tests/fixtures/backup/manifest-format-1.json:10`.
- Skills: `.claude/skills/live-run/SKILL.md:117-124` "two values say
  which code ran (C84)"; `.claude/skills/session-close/SKILL.md:23-24`;
  `.claude/skills/seat/SKILL.md:48` "(never while the gate runs, C84)";
  `.claude/skills/mock-session/SKILL.md:26,28`.

## 4. Rulings

Named by the paper: C10, C84.
- **C10** (`decisions/daemon.md:14`), every sentence but the first
  clause: "A client uses a daemon only when its provider and runtime
  identity (C84, contract and artifact) match what it would itself
  spawn"; "A use verb may replace a mismatch; an observation verb never
  spawns or replaces, and reports absence and mismatch distinctly; an
  autonomous client (the MCP) never replaces."
- **C84** (`decisions/daemon.md:15`), whole: "The runtime identity
  (C10, single-version handshake) is two values: the shared-contract
  revision and the daemon artifact. A mismatch on either is reported by
  name; a rebuilt `acqd` under a live daemon is an artifact mismatch; a
  daemon-only change moves only the artifact."

Found beyond them:
- **C13** (`decisions/frontends.md:8`): "It never kills or replaces a
  daemon" (the rest of the sentence is give-up 7's).
- **C82** (`decisions/daemon.md:23`), its why: "C10's \"the runtime it
  would itself spawn\" (the handshake's identity) must name one file,
  or two installations thrash."
- **C185** (`decisions/process.md:13`), its why: "two builds in one
  tree mismatch their artifacts (C84, the artifact mismatch)".
- **C197** (retired, `decisions/process.md:52`, held by
  `tools/gate.sh`): the header gives C84 as the reason a test run must
  leave the plain build's executables.
- **C193** (`decisions/store.md:13`, unbuilt): "It refuses to migrate
  while a daemon of another contract revision is live".
- **C147** (`decisions/daemon.md:19`): "reports a failed stop on the
  replace path" stays, and is where a busy daemon's refusal would land.
- **C85** (`decisions/daemon.md:13`): "a response is read by a client
  of the same contract (C10)".
- **C3** (`decisions/daemon.md:7`): "A use verb spawns a daemon when
  none runs (C10, single-version handshake)" stands.
- `AGENTS.md`: no invariant and no cross-cutting entry speaks of the
  identity; the build-order hard rule ("held by the gate's `artifacts`
  stage") rests on C197.

## 5. What must stay

- `digest.rs` and `tests/line_endings.rs`: the search's build name
  (C98) is made by the same routine, whichever value goes.
- `Sibling`, `sibling()` and `SiblingError`
  (`crates/acquisition-client/src/artifact.rs:27-84`): `acq version`
  and `acq version --json` print the sibling, and `release-smoke.sh`
  reads it; they are no row.
- The journal header's "which code behaved" (`rails.rs:485-503`) and
  the tools that verify it: a second reason for both values, outside
  the handshake.
- The world dimension (C83, `ConnectError::OtherWorld`, never
  replaced) and the provider dimension: `Verdict`, `DaemonId::report`
  and the mismatch sentence carry four dimensions, and two of them are
  not this give-up's.
- The observer's three answers (`Observed::Absent`, `Incompatible`,
  `Unresponsive`; `DaemonReport`): absence against mismatch is told
  apart for the provider and the world too, so the distinction does not
  exist only for the two values.
- "Still, after a respawn" (`NotReplaced::StillAfterRespawn`,
  `Stopping::AfterRespawn`), the failed stop kept (C147), the spawn
  race's look, the reaper: all on the replace path, all still reached
  by replacing an idle mismatch.
- `daemon stop` stopping a daemon it would not use, over the bootstrap
  plane (C85), busy or not.
- `ACQ_NO_SPAWN` forbidding a replace (`NotReplaced::NoSpawn`).
- The harness's sibling link: four contract tests spawn through the
  client and need a sibling whatever the identity is.

## 6. Undecided, and surprises

- **Nothing today deletes for "the replace of a busy daemon".** The
  door's machine stops any mismatch it may replace
  (`door.rs:456`), and the daemon answers `daemon_stop` unconditionally
  (`crates/acquisition-daemon/src/daemon/server.rs:210-213`); neither
  looks at work. The property is
  the absence of a check, so the give-up adds code here and removes
  none.
- **`hello` carries nothing about work**, and a daemon of another
  contract is readable only on the bootstrap plane
  (`protocol.rs:6-16`): where "an error naming what it is doing" reads
  the busy state across a mismatch is open. The client already reports
  a stop the daemon refused, by its message (`client.rs:1826-1827`,
  `NotReplaced::StopFailed`), and a contract test stages one.
- **"Any frontend" against "observation never replaces".** The paper
  says any frontend replaces an idle mismatch; C10's observation tier
  is asked to stay. Read as "any use door", which is how the rows are
  classed.
- **The verbs' `Door` is shared with give-up 7**: `Agent` differs from
  `Human` by replace (3) and by spawn in real mode (7). It goes only if
  both are ruled, and is `may-stay` in both TSVs.
- **The artifact reaches further than the handshake.** The feature
  pins, two gate stages, a CI step, C185, and the daemon tests' own
  parking clock in place of tokio's `test-util`
  (`crates/acquisition-daemon/src/daemon/tests/door.rs:286`,
  `src/tests/testing.rs:31`) all cite C84. None is a row (outside the
  scope, or it would not be deleted), and whether they lose their
  reason under A depends on C197's build-order rule standing alone.
- `crates/acquisition-protocol/tests/wire.rs:712,785`,
  `crates/acquisition-client/src/client.rs:963` and
  `ArtifactVerdict::Unreported` read a hello "from before the identity
  split": the artifact was the value added second.
- Not decided: whether `Response::DaemonStatus::contract` and
  `Dashboard::contract` are identity or only reporting (tagged B);
  whether `ConnectOptions::replace` should be `goes` when the mock-world
  guard of give-up 7 might want a door that never replaces (classed
  `goes`: no reader of this give-up is left).
- Left out as rows: tests that call `ConnectOptions::autonomous(false)`
  only as a probe for "no daemon" and assert something else
  (`crates/acquisition-client/src/client.rs:2935`,
  `crates/acquisition-mcp/tests/plan_loop.rs:258,340`); the JSON wire
  fixtures that carry `contract` or `artifact` (rewritten, not
  deleted); every Cargo.toml comment and gate stage above (not `.rs`).
- Not read: `gh issue view 458` and `457` (the rules allow no `gh`).
