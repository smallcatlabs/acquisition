985005bfa^..3f5c86be1 — The issue’s implementation goal holds by inspection, with two gaps in the evidence and one overstatement.

### Findings

- **P2 — `tools/ask-times.py:332` (shapes 1, 3).** The benchmark promises to mark every timed answer and reject inconsistent answers, but the new `show` loop checks only the item ID. Two runs returning different prices or places for that ID pass. Apply the existing normalized answer comparison to `show`, including its first run, or narrow the documented guarantee. This affects every benchmark run where the answer changes without changing identity.
- **P3 — `crates/acquisition-search/tests/membership.rs:372` (shape 2).** The successful live and removed lookups do not establish that either avoids scanning earlier rows. Both `a` and `b` sort before `damaged` in `t1`, so the old early-return scan would answer both correctly. Put the unreadable persisted row before both requested IDs. The miss cases already catch wholesale restoration of the old scan. This is a test-only gap.
- **P3 — `crates/acquisition-store/src/corpus.rs:1016` (shape 1).** The commit’s claim that no ingest can leave a live item without its location is wider than the writer guarantees. An upstream character listing reusing a PC character ID in another realm changes `characters.realm` on conflict (`lib.rs:1890`) without moving its existing items. The new count includes those stranded items, while the former joined count excludes them. Qualify the claim and make the intended count explicit. This requires an unusual upstream identity collision, with no evidence here that GGG produces one.

### Cases the brief accepts

- Removed items and items outside a held corpus remain available through the store.
- The web page benefits through the shared search implementation without changing the parked page itself.
- A missing ID still requires a live-item count.

### What I did not check

Gate, test results, measured latency and before-and-after output equality — not verified, as execution was prohibited.

### Nitpicks

The successful-lookup test ordering and the cross-realm identity collision are nitpicks.

### Brief and prompt

The issue has no explicit latency target or done-when checklist, so I judged completion by elimination of the full item scan across the three named callers.
