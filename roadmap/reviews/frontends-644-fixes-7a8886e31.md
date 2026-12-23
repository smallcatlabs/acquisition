7a8886e310284e741dcbca8d33aa346f0b1a824b — The fix round’s done-when is incomplete. The account-selection fix remains unpinned and still admits an identity collision.

### Findings

- **P2 — `crates/acquisition-cli/src/run.rs:281` (shape 7).** The live command passes the submitted account’s UUID back through `Frontend::account`, which matches usernames as well as UUIDs. Given persisted account A with UUID `u-a` and account B named `u-a#1234`, selecting A by its username succeeds, but the second lookup is ambiguous and silently drops A’s disk leagues. If A disappears during the wait, B can be selected instead. Retain the selected `Account` through rendering or use an ID-only lookup. Pin the selection with a deterministic collision or index-change test. The collision requires an unusual or hand-made index, but the missing regression pin concerns the original real-account race.
- **P3 — `crates/acquisition-cli/src/store_cmd.rs:1008` (shape 3).** Live text still prints `-` for the realm of an upstream `{"id":"Standard"}` entry, while stored text and JSON now identify it as `pc`. Apply the same absent-realm rule to the live text renderer, leaving raw JSON untouched. This requires the uncommon upstream shape addressed by the previous review.

### Cases the brief accepts

- No first contact with `/account/leagues/poe2`. The existing admission and route checks remain.
- Live `acq leagues --json` preserves the upstream response. Stored JSON includes disk evidence.
- A plan omits the unknown-league note before the relevant listing has been fetched. The policy receipt carries it.
- The retired wildcard test’s replacement tests cover realm-specific membership and notes under the corrected rule. Both are included in the workspace gate.

### What I did not check

Gate, test execution and live GGG behavior — **not verified**, as requested.

### Nitpicks

The live-text discrepancy and the UUID-shaped username collision are unlikely in practice. The missing account-selection regression pin is substantive.

### Brief or prompt

The fix-round criterion should distinguish a correction held structurally by retaining the selected account from one requiring a concurrency test.
