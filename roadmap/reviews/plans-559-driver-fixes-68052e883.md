`68052e883` — The new breaker covers the extra GET from the first review, but the fix-round done-when does not fully hold. A late stash probe can still pass and allow the next daemon to start.

**Findings**

- **P1 — [tools/tracer-rung.sh:525](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:525).** When every planned stash fetch was skipped, the verifier accepts either of two totals depending on whether it sees a stash HEAD. Suppose the apply finishes with no stash HEAD and the rails check passes. A second frontend then requests a stash fetch. Its opening HEAD goes out, and shutdown prevents the GET. The extra HEAD changes both the observed total and the expected total by one, so the completed journal passes. This is rare concurrent **client input** on a real account. Preserve the count observed at the successful rails check and require the completed journal to have that same count as well as passing the plan arithmetic. Pin the HEAD-only case alongside the late GET.
- **P1, shape 1 — [tools/preflight.sh:369](/home/tom/src/github.com/smallcatlabs/acquisition/tools/preflight.sh:369).** Daemon exit alone does not establish that the journal contains every send. A second client's GET can leave the daemon after the rails snapshot, then the daemon can be killed before the exchange is recorded. `wait` discards the exit status, the journal ends cleanly at the previous line, and another daemon can start. A wholly failed journal append leaves the same evidence because the writer discards write and flush errors. This requires a rare process or storage failure during concurrent **client input**. Continuing needs positive evidence of a clean drain and successful journal writes. The same requirement applies before replacing a token-read daemon whose journal shows zero sends. [Journal writer](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-daemon/src/rails.rs:737)
- **P3, shape 3 — [tools/tracer-rung.sh:177](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:177).** The bundle guide was corrected, but the `save_status` comment still calls the snapshot “the rails at the halt.” An ordinary skipped cycle saves it with no halt in force. Describe it as the rails snapshot taken before shutdown. This affects maintainers reading the helper.

**Cases the brief accepts**

- A skip reserves the full ceiling against the run bound and can therefore prevent a later cycle.
- A missing planned token POST or a skipped fetch the result cannot name stops the run for the owner.
- A stash HEAD sent on behalf of a planned fetch before that fetch became moot is allowed. The first finding concerns a different client starting work after the apply finished.
- The mock breakers run by hand. The mock logout is the last daemon, so deferring its zero-send check to bundle verification permits no later launch. The mock login’s two-send check now follows shutdown.

**Not verified** — Gate, breakers and verifier self-test. This was a read-only review, and the brief excludes a live run.

**Nitpicks** — Only the stale `save_status` comment. The first two cases are rare but can permit further live traffic.

**Brief change** — Distinguish the plan’s two legitimate stash-probe outcomes from the requirement that shutdown add zero sends after the rails snapshot. The clean-drain and journal-write guarantees also cross files the brief excludes.
