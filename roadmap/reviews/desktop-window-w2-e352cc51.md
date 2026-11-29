b0e34272^..e352cc51 — W2’s amended launch requirement does not hold: a reload can terminate the app window.

- **P2 — `crates/acquisition-desktop/src/launch.rs:62`, shape 2:** A departing page’s beacon can mark its replacement as gone. Concrete client input: during reload, the replacement’s `GET /` reaches `home()` before the old document’s `pagehide` sends `POST /bye`; `left()` records the replacement’s load count, and two seconds later `gone()` kills the browser despite its new page being active. The process test stages only `/bye` followed by `GET /`; the browser reload test uses `--no-window`, which disables this shutdown. A fix must distinguish an old document’s departure from its replacement’s presence and pin reload survival past `GRACE` under the actual browser ordering.

- **Not checked:** Execution results, gate/breaker status and test counts are **not verified**, as execution was prohibited. GitHub issue closure and issue-only requirements were not checked because their text was not supplied.
- **Nitpicks:** None; the finding affects ordinary reloads.
- **Brief:** The launch amendment should allow the replacement request to arrive before the departing document’s beacon.
- **Plan:** No other change suggested.
- **Prompt:** No change suggested.
