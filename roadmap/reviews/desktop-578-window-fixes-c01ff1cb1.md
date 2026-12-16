`7a5f1a1b9..c01ff1cb1` (`fb2d40a51`, `d22014553`, `c01ff1cb1`) — the fix-round done-when does not fully hold. A failed league selection can still authorize a refresh of the previous league.

**Findings**

- **P1, shape 2** — [ask.js:108](crates/acquisition-desktop/src/page/ask.js#L108). On a real account showing Standard, select Hardcore, click Update, and let the league-change `/ask` return an error while `/update` remains available. `failed()` requeues the selection and leaves Hardcore visible, but `settle()` releases the click with Standard’s address. The same path exists for a rejected fetch and for a click made after the failure. This is client input on an occasional local request failure. Update must require a successfully resolved league selection. Pin the failed `/ask` in the browser test and assert that no refresh POST leaves for Standard.
- **P3, shape 2** — [window.rs:3261](crates/acquisition-desktop/tests/window.rs#L3261). The final assertion can pass even if the page sends another poll after Stop. The test still holds `*/update*`, and `rounds_asked()` counts completed resource timings, so an unexpected GET stays paused and invisible to the count. This affects the browser test whenever a regression schedules a poll while leaving the ended document drawn. Count intercepted request starts during the observation interval, or release interception before measuring completions.
- **P3, shape 1** — [daemon.rs:893](crates/acquisition-verbs/tests/daemon.rs#L893). The printed benchmark describes the rows and bytes a reading consumes, but its counter walks the list once even for the halted reading, which walks it twice. A maintainer running the printed command sees 5,004 rows for that case; only the commit message explains the unit. Label both columns as per traversal in the test output or report totals per reading. This affects interpretation of the manual benchmark.

**Cases the brief accepts**

- A delayed Stop for the window’s own ended job returns the stored end. The owner accepted this behavior, and the route test covers it with the daemon stopped and a different job ID refused.
- The window follows its own refresh. Closing it leaves the job running, and the item list can remain stale until the later redraw work.
- Reading cost grows with newer jobs. The brief accepts the paging algorithm and asks for measurement.
- The registry updates belong to the close commit under the supplied review scope.

**What I did not check**

Gate status, test execution, browser behavior and benchmark timings — **not verified**, as requested for this read-only review.

**Nitpicks**

The benchmark labels are a reporting nitpick. The browser-test finding affects regression detection. The wrong-league refresh affects a real account.

**Brief or prompt changes**

Specify what happens to an Update click when the pending league selection fails, alongside the successful-selection case.
