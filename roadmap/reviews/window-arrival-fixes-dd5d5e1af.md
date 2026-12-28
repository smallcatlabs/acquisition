dd5d5e1af — the fix round’s done-when does not fully hold: the shared reader fixes the count disagreement, but the completion wording remains inaccurate.

- **P3 — [crates/acquisition-window/src/window.rs:698](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-window/src/window.rs:698), shape 1:** The footer labels a count of **never-fetched** deleted or expired characters as deleted or expired characters generally, while still claiming every character was updated. Concrete persisted input from valid upstream listings: both listings seen, no pending fetches, one previously fetched expired character and one never-fetched deleted character. The footer says “Every character has been updated, but 1 character deleted or expired,” although two are flagged and one was never updated. Both inaccuracies share one cause: the wording does not name the counted subset. Describe completion over fetchable characters and explicitly identify those never updated because they are unavailable; pin the mixed fetched/unfetched case. A real account retaining both kinds meets this on every completed display.

- Case the brief accepts: deleted and expired characters remain excluded from fetching.
- Case the brief accepts: Update excludes map and unique pages, whose pending count remains separate.

- What I did not check: execution—builds, tests, browser behavior and gate status—is **not verified**, as requested. No goldens or references changed.

- Nitpicks: the mixed-state count wording is a minor edge case; the underlying unfetched-character completion claim also occurs in the commit’s single-character fixture.

- Brief/prompt change: none needed for this fix-round review.
