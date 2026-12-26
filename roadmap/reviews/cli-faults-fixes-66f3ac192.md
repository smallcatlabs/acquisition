`a826133bc^..66f3ac192` — The fix round’s done-when does not fully hold.

### Findings

- **P3 — `crates/acquisition-verbs/src/saved.rs:879` — shape 7.** `landed` trims a persisted name even when the client leaves it unchanged. A membership-only update to the existing fixture named `" spaced "` now stores `"spaced"`, contrary to `acq saved set`’s promise to keep omitted fields. Trim the supplied name before falling back to the stored name, and extend the padded-name test. This requires a valid row written by another writer that preserves padding.
- **P3 — `crates/acquisition-verbs/src/jobs.rs:199` — shape 10.** The retirement in `66f3ac192` names two tests that together hold less than the retired test. Replacing `pauses.pause().await` with a fixed 500 ms sleep still satisfies both. The existing scripted peer at `tests/daemon.rs:2086` already supplies controlled job readings. Hold the actual wait’s pause with a deterministic clock or equivalent observation. A regression would affect every short wait in ordinary use.
- **P3 — `crates/acquisition-daemon/src/daemon/dispatch.rs:500`.** Widening fixes the overflow, but the requested regression test is missing. A persisted retry count of `u32::MAX` followed by an upstream policy-bearing 429 must produce a count of 4294967296 without panicking. The existing three-refusal assertion cannot detect removal of the widening. Only a damaged or hand-made queue reaches this case.
- **P3 — `roadmap/briefs/cli-faults.md:104` — shape 1.** The saved review’s fifth finding remains unanswered. Neither the brief nor a commit in this range records the amendment-driven exceptions to the one-commit requirement. Acknowledge them at close as the saved review permits. This affects the step record alone.

### Cases the brief accepts

- `811f1132b` explicitly declines changing clap’s help and version exit behaviour and explains why. Both remain quiet with status 0 on a closed reader.
- Application-owned stdout retains the failing broken-pipe status to avoid reporting interrupted work as successful.
- Faster polling costs additional local daemon readings without changing GGG sends.
- The account-selection fix has no dedicated race test.
- Policy names containing `@` and enforcement of the defence map’s export pin remain deferred for the reasons in the brief.

### What I did not check

Gate status, test execution and runtime behaviour — **not verified**, as required by the read-only review.

### Nitpicks

The padded-name regression and maximum retry count are unlikely in practice. The commit-count discrepancy is procedural. The lost wait coverage is worth addressing.

### Brief and prompt

The retirement requirement should distinguish accepting the loss of a property from naming replacement tests that do not hold it.
