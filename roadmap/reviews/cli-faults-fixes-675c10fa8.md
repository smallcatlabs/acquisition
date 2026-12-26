`675c10fa8` — The second fix round’s done-when does not fully hold. The first saved finding is fixed and pinned. Three remain unanswered.

### Findings

- **P3 — `crates/acquisition-verbs/src/saved.rs:252` — shape 1.** Undo promises to restore the prior search whole but checks only whether the replacement would succeed. After the new fixture’s membership-only write, applying the offered undo changes the persisted name from `" spaced "` to `"spaced"` because `Set::whole` explicitly supplies it. Offer exact restoration only where the resulting value preserves the prior name. This requires a valid padded name stored by another writer.
- **P3 — `crates/acquisition-verbs/src/jobs.rs:199` — shape 10.** The saved review’s second finding remains unanswered. A fixed 500 ms sleep still passes both replacement tests. Pin the actual wait’s pause using controlled readings and a deterministic clock, or explicitly decline that coverage and explain why. A regression would affect ordinary short waits.
- **P3 — `crates/acquisition-daemon/src/daemon/dispatch.rs:500`.** The saved review’s third finding remains unanswered. A persisted retry count of `u32::MAX` followed by an upstream policy-bearing 429 should report 4294967296 refusals without panicking. Pin that boundary or explicitly decline the test. Only a damaged or hand-made queue reaches it.
- **P3 — `roadmap/briefs/cli-faults.md:104` — shape 1.** The saved review’s fourth finding remains unanswered. The additional commits for #695 and other issues exceed the brief’s one-commit requirement. Record the amendment-driven exceptions at close, as the earlier review permits. This affects the step record alone.

### Cases the brief accepts

- Application-owned stdout retains a failing broken-pipe status to avoid reporting interrupted work as successful.
- Clap’s help and version retain their existing quiet success on a closed reader, explicitly accepted in `811f1132b`.
- Faster polling costs additional local daemon readings without changing GGG sends.
- Account selection has no dedicated race test.
- Policy names containing `@` and enforcement of the defence map’s export pin remain deferred.

### What I did not check

Gate status, test execution and runtime behaviour — **not verified**, as required by the read-only review.

### Nitpicks

The padded-name undo and maximum retry count are unlikely in practice. The commit-count discrepancy is procedural. The lost wait coverage is worth addressing.

### Brief and prompt

The commit explicitly answers only the first saved finding, while the prompt asks for judgment against all four. Naming which findings belong to this commit and which await separate commits would make the review scope clearer.
