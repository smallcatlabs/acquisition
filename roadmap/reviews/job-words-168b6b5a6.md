`f991181af^..168b6b5a6`: #518 holds by inspection; #521 is partial because its stated cap-wording drift case remains.

- **P3 — crates/acquisition-cli/src/daemon_cmd.rs:189, shapes 3 and 7:** The cap comparison now reads the shared constant, but the duration claims still independently encode an hour. A future edit to `CAP_SECS = 1800`, with a closure whose `secs` is 1800, makes this branch print “at the hour’s cap: one trial an hour”; the help and MCP descriptions retain the same independent assumption. The search reminder at `crates/acquisition-store/src/closures.rs:18` documents this maintenance requirement without removing the drift case explicitly raised in #521. Derive cap-dependent wording from the shared value, or remove its numeric duration claims. This affects users only after a future source edit; no current upstream response, client request, or persisted closure makes the one-hour wording incorrect.

- **Cases the issues accept:** A waiting job without an estimate still suppresses both bounds; the new ruling explicitly retains that uncertainty.
- **Cases the issues accept:** The run-length constant and “five sends” wording remain unchanged; #521 explicitly leaves that decision open.
- **Cases the issues accept:** Sharing the existing store constant avoids introducing another cap definition; both daemon and CLI already consume the store surface.

- **What I did not check:** Builds, tests, gate results, and runtime behavior: **not verified**, as execution was prohibited. Inspection found no additional behavioral or invariant defect in the changed paths.

- **Nitpicks:** The P3 finding is a maintenance nitpick at today’s one-hour cap, included because #521 expressly names that future drift case.

- **What got in the way:** The issue texts name a web-page file that no longer exists and predate the shared store constant. Explicit acceptance criteria for whether cap prose may remain manually maintained would make #521’s completion judgment less ambiguous.
