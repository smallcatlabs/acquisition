- `b0e5eda89^..8e7b1c8a9` — The three prior findings are addressed by inspection; step 2’s done-when does not fully hold.

- **P3 — `.claude/skills/live-run/SKILL.md:11`, shape 3.** The skill retains an owner-only execution rule that decision 8 explicitly removes: after the owner authorizes first contact, a session still reads “he runs it” here and in the skill description. Retain the required go-ahead without prescribing who executes the run, and reconcile the sibling restriction in `decisions/process.md`’s owner-role ruling. This is procedural input, affecting agents following the skill during ordinary authorized live work.

- **P3 — `crates/acquisition-mcp/tests/ggg_door.rs:76`.** The new test cleans up its detached real-mode daemon only on success. If a status assertion fails or its RPC times out after startup, `Mcp::drop` kills the server and `Scratch::drop` removes the world while the daemon continues holding the OS user’s real-mode lock until idle shutdown. Give the daemon cleanup a guard that runs before scratch removal on every exit. Only a failing or stalled test meets this case; it can temporarily obstruct subsequent tests or the owner’s daemon startup.

- Cases the brief accepts:

  - Development mock logins may still write mock credentials to the OS keyring.
  - Explicit provider and world overrides remain available in either build.
  - The bare-`acqd` default test is deliberately omitted because it would create and lock the shared development world.
  - The real-mode lock may refuse the new test’s daemon when another daemon already holds it.

- What I did not check: builds, tests, gate results, release-smoke execution and live behavior are **not verified**, as requested; review was limited to source, committed changes, callers, references and the cited issue.

- Nitpicks for unlikely cases: the daemon-cleanup finding applies only when the test fails or stalls; the skill finding concerns an ordinary procedural reading.

- Brief/prompt change: the range combines a step-1 fix round with step 2; naming both review scopes explicitly would make the applicable done-when clearer.
