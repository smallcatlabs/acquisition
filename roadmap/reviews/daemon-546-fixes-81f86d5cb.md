d495b1f09^..81f86d5cb: the earlier review’s plan cases are addressed and pinned, but #546/C227’s goal remains incomplete.

- **P2 — [kinds.rs:607](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/kinds.rs:607), shapes 1 and 3:** Validation after insertion covers only apply children, leaving other stash admissions able to miss a landing. Concrete upstream case: a `deep=true` fetch of M starts, a newer listing retires M, then M’s delayed successful response arrives; the store withholds its retired facts, but [kinds.rs:838](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/kinds.rs:838) still queues its substashes without judging them, so they are sent. The same admission gap affects valid client input: `admit_listed` accepts G, a listing drops G and finishes its snapshot, then [server.rs:313](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/server.rs:313) inserts G unchecked. A fix must cover every stash insertion with the same ordering rule, with boundary tests for these paths. Real accounts can meet this during overlapping fetches and submissions; no malformed input is required.

- **P3 — [kinds.rs:608](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/kinds.rs:608), shape 1:** The validation hold is memory-only, so a restart can dispatch persisted stash work that was never judged. Concrete persisted input: the store already excludes G, an apply persists its waiting G child, and the process dies before `end_if_unnamed`; restoration preserves that waiting child without rechecking the listing, and dispatch sends it. A crash after a listing commits but before its sweep has the same result. A fix must judge restored waiting stash jobs before dispatch becomes available, or preserve unfinished validation durably, and pin restart behavior. This requires an uncommon interruption window on a real account, not hand-edited storage.

- **Cases accepted:** A request already started when judging reaches it finishes normally.
- **Cases accepted:** No stored listing admits a fetch; substash membership is checked only where the parent’s stored rows name any substashes.
- **Cases accepted:** An unreadable store ends no waiting jobs rather than treating unreadability as absence.
- **Cases accepted:** A tab newer than the stored listing may require another listing fetch before admission.

- **What I did not check:** Execution, gate status, and test results are **not verified**; no builds, tests, or daemon runs were performed.

- **Nitpicks:** None; P3 is unlikely but affects actual persisted work.

- **Brief/plan/prompt:** Issue #546’s original text was absent; I used the commit-message restatement, C227, and the saved review as instructed.
