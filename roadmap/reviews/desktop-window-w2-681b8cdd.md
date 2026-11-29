3122af42^..681b8cdd — W2’s done-when is not fully met: the held-request test does not pin “never rewritten.”

- **P2 — `crates/acquisition-desktop/src/launch.rs:104`:** Browser failures are silently reported as success because `child.wait()`’s result is discarded and stderr is suppressed. A browser executable that exits with status 1 without opening a window leaves `acq-desktop` printing “the window is open” and exiting successfully. Preserve cleanup, but report unsuccessful browser exits and wait errors; distinguish deliberate Ctrl-C termination.

- **P2 — `crates/acquisition-desktop/tests/window.rs:306`, shape 2:** The test checks the input only after the final answer, so it permits the transient overwrite it claims to prevent. With client edits `b` followed by queued `ulk 0007`, removing the drawer’s pending-edit protection would let the first reply overwrite the input with `b`, then the second restore `bulk 0007`, satisfying every assertion. Hold the second request while the first answer draws, then assert the full text and selection remain intact before releasing it.

- **Not checked:** Gate, breaker results and runtime behavior are **not verified**; execution was expressly prohibited. Referenced GitHub issues’ full requirements were unavailable in the supplied material.
- **Nitpicks:** Neither finding.
- **Brief:** Include the controlling text of referenced issues so their requirements can be reviewed offline.
- **Plan:** No change suggested.
- **Prompt:** No change suggested.
