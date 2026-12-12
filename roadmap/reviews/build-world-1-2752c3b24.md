- `747c6ff61^..2752c3b24` — Step 1’s done-when does not hold: the required bare-`acqd`, scratch-home, and no-home-writes assertions are absent.

- **P2 — `.claude/skills/live-run/SKILL.md:196`, shapes 3 and 6.** Only the sending command selects the real provider and store; the surrounding queue check, status, and stop commands now address the development mock world. Following this recipe with persisted real jobs checks the wrong queue before startup, then fails to inspect or stop the real daemon afterward. Export one provider/store selection for the entire procedure, including its preconditions and cleanup. The owner meets this on every first-contact run using the printed recipe; the queue hazard involves ordinary persisted jobs, not malformed client or upstream input.

- **P2 — `crates/acquisition-cli/tests/provider_default.rs:56`, shape 8.** The new default-root assertion depends on the developer’s existing world having no accounts. After an ordinary mock login under the new defaults, requesting account `nobody` produces `UnknownAccount`, whose error names known accounts but contains no store path, so the assertion fails despite correct defaults. Use an observation that reports the root independently of persisted account contents, and isolate the required binary checks in a controlled tree. This affects developers running the gate after using their development world; no hand-made corrupt state is needed. The same test also leaves the required daemon and scratch-home write checks unpinned.

- **P3 — `tools/release-smoke.sh:151`, shapes 1 and 2.** The release-root check establishes only that the error contains somewhere under the scratch home, rather than the platform data directory required by decision 4. A released build incorrectly opening `$HOME/store` would pass this check on macOS and Linux while losing access to the user’s existing world. Assert the expected platform store path. This is a gap in the release pin, exposed by a deliberately altered build; the current released-path implementation is correct by inspection.

- Cases the brief accepts:
  - A development mock login can still write mock entries to the OS keyring; this is explicitly out of scope.
  - Explicit provider and store overrides work in either build, as C88 permits.
  - The terminal and MCP actor restrictions remain until step 2.

- What I did not check: gate results, test execution, release-smoke execution, and live behavior are **not verified**, as requested. I inspected the diff, affected startup and account-resolution callers, workflow, scripts, references, and applicable checklist rows.

- Nitpicks for unlikely cases: the release-smoke assertion gap is the only finding I would classify that way; the other two affect ordinary use of the changed defaults.

- Brief change: make step 1’s C88 done-when explicitly retain the actor restrictions, since the quoted final draft removes them while step 2 reserves that removal.
