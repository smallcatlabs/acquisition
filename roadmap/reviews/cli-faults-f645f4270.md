9211443f3^..f645f4270 — The brief’s done-when does not fully hold.

### Findings

- **P2 — `crates/acquisition-cli/src/terminal.rs:113` — shapes 1, 3.** Clap’s help and version output bypasses the new broken-pipe rule. With stdout’s reader already closed, `acq --help` and `acq --version` still exit 0. The pinned `clap_builder` 4.6.10 implementation of `Error::exit` discards the printing error and uses its normal success code. Route informative stdout writes through the same error handling and extend the closed-reader test. Ordinary CLI users and scripts can encounter this.
- **P3 — `crates/acquisition-verbs/src/saved.rs:879` — shapes 6, 7.** Inferring a URL’s realm before checking whether the standing row is readable makes a partial recovery write appear complete. Given an unreadable revision 2, a stale client write naming a name, an Xbox trade URL and membership, but omitting `--realm`, now receives a retry over revision 2. That retry fails the explicit completeness check at lines 359–362 and 442–447. Apply the writer’s completeness rule before inferring missing fields for an unreadable row, and extend the existing later-version test. This requires an older build reading newer or damaged persisted intent.
- **P3 — `crates/acquisition-daemon/src/daemon/dispatch.rs:499` — checklist, a parsed value that overflows.** A restored job with `retries = 4294967295` receiving a policy-bearing 429 overflows `retries + 1` while holding the shared mutex. `Entry::from_row` accepts that persisted `u32` unchanged. Debug builds panic and poison the mutex, while ordinary release arithmetic wraps the count to zero. Widen before adding and pin the malformed persisted case. Only a damaged or hand-made queue can supply this count. Neither client arguments nor an upstream response can set it directly.
- **P3 — `crates/acquisition-verbs/tests/daemon.rs:2267` — shape 10.** `f645f4270` removes `a_wait_ends_soon_after_a_job_that_ends_at_once` without the required `retired X; held by Y` line. Its replacement checks the pause generator, and the message explicitly acknowledges that nothing tests whether `wait` uses it. Replacing `pauses.pause().await` with a fixed half-second sleep would leave both remaining tests green. Record the retirement and hold the integration property with a deterministic clock or equivalent controlled observation. This is a test-coverage gap affecting every short wait if it regresses.
- **P3 — `roadmap/briefs/cli-faults.md:104` — shape 1.** The history requires one commit per issue except #701, but #681 and #665 each have two following the brief amendment. Acknowledge the amendment-driven exceptions in the close or amend the criterion. This affects the step record alone.

### Cases the brief accepts

- Broken stdout exits 141 on Unix and 1 elsewhere, retaining a failing `pipefail` status to avoid reporting interrupted work as successful.
- Faster waits make additional local daemon readings during their first second. The GGG send path remains unchanged.
- The price-status account selection fix has no dedicated race test. The implementation selects and opens once.
- A policy containing `@` remains misreported. No observed GGG policy contains one, and pacing remains correct.
- The defence generator still accepts a map from another export. The dependency is now declared, and enforcement awaits regeneration.
- The protocol crate is unchanged. The diagnostic exclusions and other frontends’ stdout remain outside scope.

### What I did not check

Gate status, test execution, runtime behaviour and mutation results — **not verified**, as required by the read-only review.

### Nitpicks

The malformed retry count and unreadable-row recovery are unlikely in practice. The commit-count discrepancy is procedural. The lost integration coverage is worth addressing despite its P3 classification.

### Brief and prompt

The amended brief should reconcile its one-commit requirement with the corrective commits it necessitated. Its clock-free pause test is sensible, but the done-when should distinguish testing the pause sequence from testing its use by the wait loop.
