`351da0803..e82ab768e` (`d75fc965a`, `e82ab768e`) — the wrong-league refresh is fixed, but the fix-round done-when only partly holds. The browser test misses an immediate poll after Stop, and its recovery step synthesizes an event a user cannot produce as described.

**Findings**

- **P3 · shape 2 · [window.rs:3312](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-desktop/tests/window.rs:3312).** The test now counts request starts, including held requests, but takes its baseline after Stop’s answer, the late GET’s answer, and a 300 ms wait. A regression that sends one GET when either answer is drawn puts that GET into the baseline and passes. The sibling assertion at line 3085 has the same gap. Capture the starts when the Stop POST is held, before releasing it, and compare through the end of the observation interval. This is a regression-test fault affecting client polling after an ordinary Stop.
- **P3 · shape 2 · [window.rs:3224](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-desktop/tests/window.rs:3224).** After the failed ask, Hardcore is already selected. Selecting it again in the native control does not fire `change`, but `CHOOSE_HARDCORE` dispatches that event explicitly. The test proves that a later ask can recover, while its stated recovery gesture leaves Update disabled. Drive a real change, such as selecting Standard and then Hardcore, and assert that the eventual POST carries Hardcore’s address. A real user can meet this after an occasional local request failure. The wrong-league send itself is guarded on both HTTP error and fetch rejection.

**Cases the brief accepts**

- A delayed Stop for the window’s own ended job returns its stored end.
- The window follows its own refresh. Closing the window leaves the job running, and the item list can stay stale until later redraw work.
- Reading cost grows with newer jobs. For the fixed halted fixture, the tally and stranded checks traverse the same pages, so doubling the traversal count gives the requested row total.
- The registry updates, seat and owner’s sitting belong to the close.

**What I did not check**

Gate status, browser and test execution, and benchmark timings — **not verified** under the read-only review instructions.

**Nitpicks**

Neither finding is solely a wording nitpick. Both affect what the browser test can prove. Neither shows a refresh sent for the wrong league in the reviewed code.

**Brief or prompt changes**

The brief’s benchmark command names `--test main`, while the measurement lives in `--test daemon`. Align the printed commands so a maintainer runs the intended measurement.
