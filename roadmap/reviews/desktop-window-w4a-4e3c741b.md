8b7294f4^..4e3c741b — W4a’s done-when does not fully hold: key uniqueness fails at counter exhaustion.

- **P2 — crates/acquisition-desktop/src/page/draw.js:296:** Newly created rows are deleted from `made.rows` because their group is still detached when `isConnected` is checked. Concrete client-input sequence: pick Life into no group, type `7`, wait for its answer, then type `0`; the redraw recreates the row and reparents the focused input, losing focus and the second digit. Retain rows by document membership rather than connection status, and pin focus across separately answered keystrokes.

- **P3 — crates/acquisition-window/src/stats.rs:197:** Saturating allocation reuses keys, breaking both line identity and address round-tripping. Concrete client input: address `{"searches":[{"made":4294967294}]}`, followed by adding Life without naming a group; the new group and stat both receive key `4294967295`, and reloading drops the stat as a duplicate. Allocation must reserve all required keys before mutation and leave state unchanged when exhausted.

- **Not verified:** gate/test results, browser execution, timing, and pristine-store hashes; this review was restricted to reading.

- **Nitpicks:** The second finding requires a crafted near-exhausted counter and is unlikely in practice; the first affects ordinary typing.

- **Brief:** Add a browser check that types one digit, waits for its answer, then types another while checking focus.
- **Plan:** No change suggested.
- **Prompt:** Nothing impeded the review.
