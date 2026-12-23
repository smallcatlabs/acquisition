**ff0a9749d — The fix round’s done-when holds on static inspection.** Three findings were addressed and the fourth explicitly declined with reasons.

### Findings

- **P3 — `crates/acquisition-verbs/src/words.rs:120–121,170–174` — Shape 5.** The renderer computes inherited coverage for every matching tab before applying the ten-name bound. A persisted policy explicitly listing 1,000 held tabs causes 1,000 scans of those 1,000 rows, even for a default read displaying ten names. Deduplicate and bound the IDs before resolving their descriptions, and use indexed membership for matching them. This affects unusually large, explicitly enumerated policies on both reads and write receipts.

### Cases the brief accepts

- Missing or unreadable facts leave selections available with unresolved IDs marked unknown.
- Default descriptions count omitted entries, while expanded reads expose them.
- Explicitly listing a folder and its child names both selections. The count describes distinct listed IDs, not distinct fetches.
- Control-character escaping remains deferred by explicit decision in the commit. Crafted client input and upstream names can still introduce apparent extra lines in terminal output.

### What I did not check

Gate status, test execution and runtime performance — **not verified**, as requested.

### Nitpicks

The quadratic rendering cost is a nitpick for ordinary accounts with short explicit selection lists.

### Brief and review prompt

The brief should distinguish character IDs from character names and explicitly distinguish listed selections from inherited coverage. The fix-round instructions otherwise made the review scope clear.
