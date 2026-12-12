d495b1f09^..d7514cf66: the earlier admission and restart findings are addressed, but #546/C227’s done-when is not fully met.

- **P2 — [dispatch.rs:374](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/dispatch.rs:374), shape 3:** A 429 retry retains its previous membership judgment and can send a fetch the store now excludes. Concrete upstream input: G passes validation and starts fetching; a concurrent listing lands without G, skipping its running job; G then receives a policy-bearing 429 with usable `Retry-After`. `Entry::requeue_429()` returns it to waiting without resetting `unjudged`, so the retry bypasses validation and can spend the predicted 404. A fix must invalidate stash judgment when a job returns to waiting after a send, with a boundary test covering this ordering. Real accounts can meet this through an uncommon overlap between a listing refresh and a recoverable 429; no malformed input is required.

- **P3 — [queue.rs:953](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/queue.rs:953), shapes 1 and 2:** The test no longer distinguishes landing validation from initial dispatch validation, despite its stated breaker. With its immediate responses and FIFO ordering, G and S2 first reach their dispatch checks after the listing and M have landed; those checks produce the asserted failures even with the landing sweep removed. Strengthen the test by first admitting a fetch through judgment, keeping it waiting, then landing facts that remove it and asserting it ends before another send becomes possible. This is a test-evidence fault; the unpinned case concerns ordinary queued work during overlapping refreshes.

- **Case accepted:** An already-started request finishes to its answer; the retry finding concerns a subsequent request.
- **Case accepted:** No stored listing admits a fetch.
- **Case accepted:** Substash membership is unchecked where the parent’s stored rows name no substashes.
- **Case accepted:** An unreadable store ends no queued jobs through this validation.
- **Case accepted:** A tab newer than the stored listing can require another listing fetch before admission, as C164 states.

- **What I did not check:** Execution, gate statuses, test counts and breaker outcomes are **not verified**; no builds, tests or daemon runs were performed.

- **Nitpicks:** None; the P3 finding concerns the claimed behavioral pin.

- **Brief/plan/prompt:** Including issue #546’s full text would let the reviewer check its exact done-when alongside the commit’s restatement and C227.
