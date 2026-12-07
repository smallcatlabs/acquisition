`ae5fc4bc` — The fix round’s done-when does not fully hold. The commit explains both declined findings, but two error paths still give the wrong diagnosis, and one replacement test holds less than the retired golden.

- **P2 · `crates/acquisition-daemon/src/daemon/start.rs:411` · Shapes 1 and 4.** Startup reports that another process holds the world for every `Lock::acquire` error. A directory at the persisted `daemon.lock` path makes opening the lock fail even with no holder. Waiting for another command or stopping a daemon cannot help. Give holder advice only for contention, and preserve the filesystem cause for an I/O failure. The offline reset already makes this distinction.
- **P2 · `crates/acquisition-store/src/lib.rs:481` · Shape 1.** A dangling symlink at the persisted facts path still produces `Behind::Absent` because `metadata` follows the link. With the world lock held, `store status` tells the user to free the store so a missing file can be made, although the link still occupies that name. On `NotFound`, distinguish an absent entry from a link with a missing target, and pin the latter through both openers.
- **P3 · `crates/acquisition-cli/src/run.rs:742` · Shape 1.** The offline reset promises that retrying “asks a daemon that is running.” If an incompatible daemon acquired the world after the client observed it absent, the retry takes the `Observed::Incompatible` branch at line 709 and tells the user to stop it. Keep the retry instruction and omit the promise about which action the retry takes.
- **P3 · `crates/acquisition-cli/tests/world.rs:186` · Shape 10.** The replacement for `world/world_lock_held` checks `daemon.lock` and the holder phrase separately. An error naming `/wrong/world/daemon.lock` with the correct PID passes, whereas the retired golden pinned the full normalized path joined to the holder sentence. Assert the complete phrase using the canonical `lock` path and `pid` already in the test.

**Execution — not verified.** The read-only review excluded the build, tests and gate.

**Nitpicks.** The reset wording and the weaker path assertion. The first two findings give users an ineffective remedy for a persistent filesystem condition.

**Brief and plan.** Include a dangling link among the cases that distinguish an absent file from an occupied path. **Prompt.** No change needed.
