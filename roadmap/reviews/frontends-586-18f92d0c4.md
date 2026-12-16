`18f92d0c4` — Issue #586’s retry and Update behavior holds on inspection, but the browser test does not establish that a person initiated either retry, and a narrow window can clip the recovery button.

- **P2 · [page.css:65](crates/acquisition-desktop/src/page/page.css#L65)** — Only the query can shrink. The footer keeps the item count and failure message on one line and clips overflow. In a narrow desktop window, the ordinary connection-reset message can push **Try again** past the right edge even when the query has shrunk to zero. A player recovering from a local request failure should be able to see and click the button at that width. Let the failure text wrap or give the button its own line.
- **P2 · Shape 2 · [window.rs:3261](crates/acquisition-desktop/tests/window.rs#L3261)** — The test reads the next held `/ask` after clicking **Try again**, but that request could already have been sent. For example, an immediate automatic retry would be held by the harness, the click would do nothing because `flying` is true, and `held_ask` would still return the expected Hardcore act. The same sequence can pass for Enter. This is a test gap for ordinary client input after a local connection failure. Count `/ask` starts at `fetch` and assert the count stays fixed before each activation and increases by one afterward.

**Cases the brief accepts.** None with a stated cost in the supplied issue.

**Execution** — Browser behavior and gate status not verified, as requested.

**Nitpicks.** Neither finding. Both concern recovery from the failure named in the issue.

**Brief, plan, or prompt changes.** None.
