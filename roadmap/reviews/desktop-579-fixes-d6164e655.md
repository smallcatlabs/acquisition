**d6164e655 — Both previous findings are addressed, but the fix round’s done-when is only partly met.**

### Findings

- **P3 — `crates/acquisition-desktop/tests/window.rs:3703–3707` (shape 10).** The replacement for `a_first_reading_that_fails_says_nothing_and_is_made_again` loses its check that recovery delivers a changed basis to the list. Let the first reading fail, land a response, then restore polling. A page that draws the recovered bar but ignores that reading’s basis passes the replacement test. Restore the landing and assert that recovery requests the list without a click. This is a test coverage gap affecting real accounts after an uncommon loopback failure.

- **P3 — `crates/acquisition-desktop/src/page/update.js:26–27`, `roadmap/briefs/desktop-579.md:79–81` (shape 1).** The claim that the next reading says whether a lost click took exceeds what the program knows. Disconnect after the daemon accepts the job but before `main.rs:469–475` records the round. The next reading can return the previous round or none while the new job runs. Describe the reading as recovering the program’s recorded state and qualify the acknowledgement guarantee. The commit explicitly acknowledges this rare client-disconnection case.

### Cases the brief accepts

- A refresh started elsewhere changes the list without appearing in the bar.
- A busy window or unreadable store can defer the basis until a later reading.
- An unanswered idle reading remains silent when the button is available and no round is open.
- A changed tab above the viewport can move visible items despite preserving the scroll offset.

### What I did not check

Gate, browser execution, test results and timing were **not verified** under the read-only review instructions.

### Nitpicks

Both P3 findings are minor. The cancellation window is particularly narrow.

### Brief and review prompt

Decision 7 should distinguish recovery of recorded refresh state from proof that a submitted command took effect.
