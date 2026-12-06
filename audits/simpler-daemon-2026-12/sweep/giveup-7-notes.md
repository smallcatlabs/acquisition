# Give-up 7 — a rule on who starts real sending (C88's human, C13's spawn rule, #458)

Tree read at `7899c2ae`. Read only; nothing was built or run.

Counts (`giveup-7.tsv`, 31 rows): **7 `goes`** (14 production lines,
all in `acquisition-client`; 175 test lines: client 1, CLI 47, MCP 127)
and **24 `may-stay`** (386 production and 742 test lines, added to no
total). Give-up 7 is outside P3's give-ups 1 to 6.

The rule is two mechanisms, both small:

- **The terminal check** is one function,
  `crates/acquisition-client/src/client.rs:1151-1158` (`fn
  human_present`: `!ggg_mode() || std::io::stderr().is_terminal()`),
  read once at a use door (`client.rs:1650`) and handed to the door's
  machine, which ands it into both the spawn and the replace
  (`crates/acquisition-client/src/door.rs:246-269`) and names it when
  it is the reason (`door.rs:412`, `:453`).
- **The MCP's refusal to spawn in real mode** is one expression,
  `crates/acquisition-verbs/src/frontend.rs:319`
  (`ConnectOptions::autonomous(self.provider != GGG)`), and its words
  at the MCP (`crates/acquisition-mcp/src/told.rs:84-91`).

## 1. Searches

- `python3 -I tools/bothy.py show C88`, `show C13`, and `show` of C3,
  C10, C14's neighbours C83 and C157: the rulings and where code holds
  them.
- `git grep -n -i -e is_terminal -e IsTerminal -e human_present -e
  NoTerminal -- crates`: the check and its reasons (every other
  `is_terminal` is a job state's or `jobs_cmd.rs:228`'s progress line).
- `git grep -n -i -e 'from a terminal' -e 'terminal on stderr' -e 'only
  a human starts' -e 'never starts one' -e "human's act" -e 'never
  spawns' -- crates README.md CLI-REFERENCE.md MCP-REFERENCE.md
  GLOSSARY.md TESTING-NOTES.md .claude/skills tools .github .githooks`:
  the words, in code, goldens, references, skills and tools at once.
- `git grep -n -e ConnectOptions -e NotSpawned -e NotReplaced -e
  autonomous -e 'interactive(' -- crates` and `-e 'Frontend::human' -e
  'Frontend::agent' -e 'Door::Agent' -e 'Door::Human'`: who asks for
  which door.
- `git grep -n -e '"ACQ_PROVIDER", "ggg"' -e 'ACQ_PROVIDER=ggg' -e
  'env_remove("ACQ_PROVIDER")' -e wanting_ggg -- crates`: every test
  that runs a binary in real mode, to see what holds each from a spawn.
- `git grep -n -e ACQ_PROVIDER -e ACQ_NO_SPAWN -e '-t 0' -e '-t 2' --
  tools .github .githooks .claude/settings.json .config` and `-e C88 -e
  'C13\b' -- tools .github .githooks .claude`: holders outside the
  crates.
- `grep -n -i -e 'real-mode\|real mode\|terminal\|C88\|C13\b'
  decisions/*.md AGENTS.md roadmap/README.md`: the rulings' sentences.
- `grep -n` of `fn ` in `crates/acquisition-cli/tests/provider_default.rs`,
  `crates/acquisition-mcp/tests/provider_default.rs` and
  `ggg_refusal.rs`, then each read whole;
  `crates/acquisition-daemon/src/main.rs` read whole for a check of its
  own (there is none).

## 2. Pins

Tests:
- `crates/acquisition-cli/tests/provider_default.rs:89` C88's terminal
  half through the binary: a real-mode use verb with stderr piped
  fails with "started from a terminal" and creates no world.
- `crates/acquisition-mcp/tests/ggg_refusal.rs:51` C13's spawn rule,
  and the pin `AGENTS.md` names for C14: `submit_job` and `apply_plan`
  in real mode say "never starts one" and no socket appears.
- `crates/acquisition-client/src/door.rs:773-780` and `:801-808` the
  door table's two no-terminal rows; `:1195-1203` the effective spawn
  of each door, the no-terminal case among them.
- `crates/acquisition-client/src/client.rs:2922` the absence reason by
  policy before the knob.
- `crates/acquisition-mcp/tests/daemon_status.rs:154` a real-mode
  server's remedy names its provider and store; it sets
  `ACQ_NO_SPAWN=1` (`:179`), so it does not rest on the rule.
- `crates/acquisition-mcp/tests/plan_loop.rs` C13's other named pin:
  the loop in mock mode; it asserts nothing of this rule.

Checks, CI and hooks:
- `.github/workflows/gate-linux.yml:9-10` and
  `.github/workflows/gate-windows.yml:13-14`: "Nothing here talks to
  GGG: every harness sets ACQ_PROVIDER=mock (C88) and no test process
  has a terminal." The second clause is the terminal check used as CI's
  guard.
- `crates/acquisition-client/tests/harness/mod.rs:184` the one
  isolation list sets `ACQ_PROVIDER=mock` for every test process
  (C122): what holds the tests off GGG without the rule.
- `tools/arch-check.sh:526` holds C13's other half (no frontend is
  in-process with the daemon); no check of `tools/arch-check.sh` or
  `tools/docs-check.sh` names the terminal rule.
- `.githooks` and `.claude/settings.json`: nothing found.
- `tools/persist-check.sh:55-57` and `tools/tracer-rung.sh:77` have
  terminal checks of their own on stdin, for the live drivers; they are
  not this rule and stay.

## 3. Words a user meets

- `README.md:99-100` "Logging in is a person's act at a terminal: `acq`
  refuses to start a daemon against GGG without one."
- `README.md:140-141` "against GGG `acq-mcp` never starts one (under
  `ACQ_PROVIDER=mock` it does, for the stand-in): it uses the daemon you
  started".
- `README.md:282` the `ACQ_PROVIDER` knob row: "a real daemon starts
  only from a terminal".
- `MCP-REFERENCE.md:7` and `crates/acquisition-mcp/src/server.rs:990-991`
  "submit_job, apply_plan and cancel_job talk to the daemon; in real
  mode only a human starts one."
- `crates/acquisition-mcp/src/describe.rs:14-15` the `describe` entry
  "real mode": "in real-GGG mode the daemon must already be running: a
  human starts it from the CLI, which also does the login, and this
  server never spawns or replaces one there".
- Refusals: `crates/acquisition-client/src/client.rs:592` "daemon is
  not running, and a real-mode daemon is started from a terminal (none
  is on stderr here) — start one there with a job command (`acq
  profile`), or ACQ_PROVIDER=mock for the mock"; `:598` "replacing it
  with a real-mode daemon is done from a terminal (none is on stderr
  here)"; `crates/acquisition-mcp/src/told.rs:89` "no daemon running in
  real-GGG mode, and this server never starts one there".
- Words that stay but lean on it: `crates/acquisition-verbs/src/ways.rs:391`
  "a person starts one from a terminal: `acqd`" and
  `crates/acquisition-verbs/src/frontend.rs:418` "a person {who} from a
  terminal: …", the remedy under `ACQ_NO_SPAWN` and the login's.
- `CLI-REFERENCE.md` and `crates/acquisition-cli/src/cli.rs`: no line
  speaks of the terminal rule ("never starts one" there is the
  observer's and `cancel`'s). `GLOSSARY.md`, `TESTING-NOTES.md` and the
  goldens under `crates/*/tests/goldens`: nothing found.
- Skills: `.claude/skills/live-run/SKILL.md:8-12` "a real-mode daemon
  is started only from a terminal (the CLI refuses to spawn one without
  a terminal on stderr, and a daemon spawned from cron or a background
  shell would have no keychain and no session)";
  `.claude/skills/mock-session/SKILL.md:22` "the mock is opted into
  (C88): without this every command wants the real provider and the
  owner's" store; `.claude/skills/seat/SKILL.md:188`.

## 4. Rulings

Named by the paper: C88, C13.
- **C88** (`decisions/network.md:18`): "A human starts a real-mode
  daemon: the CLI spawns or replaces one in real mode only with a
  terminal on stderr; a mock spawn is free; `acq-mcp` never spawns in
  real mode (C13, the MCP's spawn policy)." Its pin line names "the
  `c88_` tests in `provider_default.rs`, the CLI's and the MCP's", of
  which one goes and two stay.
- **C13** (`decisions/frontends.md:8`): "It never kills or replaces a
  daemon and never spawns one in real mode, login being a human's act
  through the CLI; it spawns lazily in mock mode only." Its pin line
  names `acquisition-mcp/tests/ggg_refusal.rs`.

Found beyond them:
- **C3** (`decisions/daemon.md:7`): "a frontend spawns only where its
  own policy allows (C13, the MCP never in real mode)."
- **C139** (`decisions/frontends.md:17`): "It reaches the daemon
  through the human door as every CLI verb does (C88, the real provider
  and the human)".
- **C14** (`AGENTS.md`, cross-cutting): its text stands; its "*Pinned:*
  `acquisition-mcp/tests/ggg_refusal.rs`" names the file that goes.
- `AGENTS.md:74-78`, the hard rule: "**The real provider is the default
  (C88). Never start a real-mode daemon from an agent shell.** … Live
  runs are the owner's, from a terminal, under the live-run skill." A
  rule on sessions, which the terminal check backs today; the owner's
  condition (#458) is its replacement, not this sweep's.
- `decisions/frontends.md:47`, a "Not doing" line: "login staying a
  person's act through the CLI (C13)".
- `decisions/daemon.md:49`, a "Not doing" line: "the GUI spawns `acqd`
  as the CLI does, and phase 4 records the spawn policy."

## 5. What must stay

- Provider selection and its refusals:
  `crates/acquisition-protocol/src/provider.rs` (`ggg_mode`, `wanted`,
  `check_environment`), and the tests
  `c88_the_real_provider_is_the_default_and_the_retired_knob_is_refused`
  (`crates/acquisition-cli/tests/provider_default.rs:27`) and
  `c88_the_server_refuses_the_retired_knob_and_an_unknown_provider_at_start`
  (`crates/acquisition-mcp/tests/provider_default.rs:12`).
- The other three tests of the CLI's `provider_default.rs` (`:142`,
  `:177`, `:218`: a spawned daemon keeps no pipe, survives a hangup, is
  gone when the stop returns) and its `const SLEEP`, which they use.
- `ACQ_NO_SPAWN`: `fn no_spawn`, `NotSpawned::NoSpawnEnv`,
  `NotReplaced::NoSpawn`, their door-table rows and words. Every
  harness and tool that keeps a use door from spawning rests on it.
- The observe door, which never spawns in any mode: the real-mode
  commands of `daemon_observe.rs` (`fn acq_wanting_ggg`) and of the
  MCP's `daemon_status.rs` are held by it, not by the rule.
- The harness's isolation list (`ACQ_PROVIDER=mock`), and the real-mode
  lock test, which starts real-mode `acqd` directly under
  `ACQ_TRIPWIRE=1 ACQ_MAX_SENDS=0` (`crates/acquisition-cli/tests/world.rs`).
- Login as a person's act: the browser flow, `Act::LogIn`, "a person
  logs in from a terminal: `acq auth`" (`ways.rs:432-447`).
- The MCP never in-process with the daemon (C13's first sentence,
  `tools/arch-check.sh:526`), and C14 with a pin of some kind.
- `fn Frontend::start_command` and the remedy lines: still printed when
  a door did not spawn for the knob.

## 6. Undecided, and surprises

- **The rule guards the client's door, not the daemon.** `acqd` run
  directly checks its arguments, the provider and the clock and no
  terminal (`crates/acquisition-daemon/src/main.rs`); tests already
  start real-mode daemons that way. The paper's "who starts real
  sending" is, in code, "which `acq` door may exec the sibling".
- **`acq web` already passes through the human door**
  (`crates/acquisition-cli/src/web/mod.rs:37-39,573`): a submit from a
  page spawns in real mode only if the server's stderr is a terminal.
  The desktop window also builds `Frontend::human`
  (`crates/acquisition-desktop/src/main.rs:169`) but is read-only: `git
  grep -n -e '\.connect()' -- crates/acquisition-desktop/src` finds no
  use door, so the rule does not reach it today.
- **Two `goes` tests would start a real daemon if left as written**
  once the rule is gone (`provider_default.rs:96-99`, `ggg_refusal.rs:57`):
  they set `ACQ_PROVIDER=ggg` on a use door and rely on the refusal.
  Their deletion belongs in the same change as the rule's.
- **`ggg_refusal.rs` as a whole file.** Classed `goes`; its last twelve
  lines (`:114-124`) assert that under `ACQ_NO_SPAWN` the knob is named
  and not the policy, which stays and is also held by
  `daemon_status.rs:87`. Strictly a `may-stay` if the tail is wanted;
  and C14's pin line must name another holder (C154).
- **The CLI's `c88_…from_a_terminal…` test** also asserts "the mock,
  from the same non-terminal: spawned freely" (`:126-133`), which every
  mock test that spawns holds; classed `goes`.
- **`ConnectOptions::spawn` and `NotSpawned::Policy`** are `may-stay`:
  production passes `spawn: false` only for the MCP in real mode, but
  tests use it as a probe (`crates/acquisition-mcp/tests/plan_loop.rs:258,340`,
  `crates/acquisition-client/tests/contract.rs:674`), and the mock-world
  guard may be built on it.
- **The verbs' `Door`** (`Human`, `Agent`) is shared with give-up 3 and
  goes only if both are ruled; `may-stay` in both TSVs. By the brief's
  rule a shared item counts under the lower number.
- **What the terminal check protects a building session from** is a
  bare `acq <job verb>` in an agent's shell with `ACQ_PROVIDER` unset:
  no terminal, so no real daemon. Nothing else in the tree stands
  there: the session's `ACQ_PROVIDER=mock` is an export the mock-session
  skill asks for, not a structure.
- Left out: doc comments and module docs that state the rule and stay
  with their items (`client.rs:26-29`, `acquisition-mcp/src/main.rs:20-24`,
  `web/mod.rs:37-39`, `frontend.rs:45`), being blocks inside items that
  stay.
- Not read: `gh issue view 458` (the rules allow no `gh`).
