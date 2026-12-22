**31cb9b222^..3ccdfb7f0 — The brief’s done-when is only partly met.** The normal redraw path is covered, but polling recovery and refusal preservation have gaps.

### Findings

- **P2 — `crates/acquisition-desktop/src/page/update.js:64,78–83`**. A failed first `GET /update` permanently stops automatic polling because `again` starts as `null` and only a successful response sets it. A transient loopback connection reset during page load leaves the list stale even after the program recovers and another client refreshes the store. Schedule another reading after an initial failure and pin recovery without a click. This affects real users encountering an uncommon transport failure.

- **P2 — `crates/acquisition-desktop/src/page/update.js:78–83`, `tests/window.rs:3637–3646` (shape 2)**. A failed poll overwrites a click’s refusal, and the following successful poll clears both messages. Click Update without choosing a league, lose one subsequent reading, then restore connectivity. The refusal disappears without another click. The new browser test explicitly requires that disappearance, contrary to decision 7. Keep the click refusal and transient connection failure independently, and assert that recovery restores the refusal. This affects real users when a transport failure follows a refused click.

- **P3 — `crates/acquisition-desktop/tests/window.rs:3015–3023` (shapes 1, 2)**. `reads_at_the_idle_pace` accepts zero readings in 2.5 seconds, so a page that stops polling permanently after a round ends passes both checks. Require evidence that an idle reading eventually occurs after completion, as well as evidence that the active cadence stopped. This is a test coverage gap affecting every completed refresh if that regression lands.

- **P3 — `README.md:127–129` (shape 1)**. “Your place in the list and your pick kept” promises more than the implementation guarantees. A refresh inserting rows above the viewport changes which items are visible at the preserved scroll offset, and an item removed from the league no longer has a card. Describe the preserved scroll offset and qualify the pick by continued availability. Ordinary accounts can encounter both cases.

### Cases the brief accepts

- A tab changing above the viewport can move the row under the reader’s eyes. The design preserves the scroll offset and defers anchoring.
- A refresh started elsewhere updates the list without appearing in the refresh bar. Tracking it belongs to #580.
- A busy window or unreadable store can omit the basis from a reading. The next successful reading supplies it.
- An answer that fails during drawing waits for another basis change or an explicit retry.

### Not verified

Gate, `bothy` check, browser execution, test results and timing preparation were not verified under the read-only review instructions.

### Nitpicks

The post-round cadence test and README wording are minor. The two polling failure paths warrant fixes.

### Brief and review prompt

Decision 7 should explicitly say whether a transport failure temporarily supersedes a click refusal and whether the refusal must return on recovery. The committed test currently chooses a different lifetime from the written rule.
