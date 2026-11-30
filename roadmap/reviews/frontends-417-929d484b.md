929d484b — issue 417’s fix and diagnostics are present, but its regression pin is unreliable.

- **P2 — crates/acquisition-desktop/tests/window.rs:779, shape 2:** The new test can finish before its injected exception occurs. Its harness-controlled input schedules a zero-delay timer, then waits for a condition `opened()` already established. If those evaluations and teardown’s `Runtime.evaluate("0")` run before the timer, teardown sees no error, kills the browser, and `#[should_panic]` fails despite correct harness behavior. The pin must synchronize with the injected fault rather than an unrelated, already-true condition; it should also identify that specific exception so another page error cannot satisfy it.

- **Not checked:** Execution, gate results, and the diagnostic CI rerun outcome—not verified; execution was prohibited and the rerun record was not supplied. Source inspection covered the diff, affected callers, teardown, and applicable checklist rows.

- **Nitpicks:** None; the scheduling race can make the gate fail intermittently.

- **Issue/plan:** No change suggested.
- **Prompt:** Nothing obstructed the review.
