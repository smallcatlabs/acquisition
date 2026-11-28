a09bdbdb — the five prior findings are addressed, but the fix-round done-when does not fully hold.

- **P2 — `crates/acquisition-daemon/src/daemon/tests/bearer.rs:1365`: The assertion deadlocks when its request count is wrong.** The first `gets.lock()` guard survives through the assertion’s comparison; if the count differs from one, formatting the failure locks the same mutex again. A regression producing an extra GET therefore hangs instead of reporting the evidence. Take one snapshot before asserting, or format through one guard.

- **P3 — `crates/acquisition-daemon/src/daemon/tests/bearer.rs:1296`, shapes 1 and 2: The claimed duplicate-send window excludes requests already on the wire when the rename lands.** For client input reapplying a plan under the new name while this scenario’s old-name `characters` GET remains held, `RefreshPlan::unspent` finds neither a matching account name nor a landed response and can authorize another GET, although the original never joined the refresh flight. Broaden or remove the exclusivity claim; retaining it requires exercising the planner’s spent check.

- **Not checked:** Tests, stress runs, gate and CI: **not verified**, as execution was prohibited; no daemon, browser, live API or owner-store operations were exercised.
- **Nitpicks:** The second finding concerns inaccurate wording about an uncommon interleaving; the assertion deadlock is not a nitpick.
- **Brief:** Require the duplicate-send rehearsal to exercise the actual spent check.
- **Plan:** The commit references three orchestrator rules without supplying their text; acceptance-changing rules should be available to the reviewer.
- **Prompt:** No obstruction.
