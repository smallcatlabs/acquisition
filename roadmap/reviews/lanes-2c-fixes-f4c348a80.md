`f4c348a80` — The fix-round done-when is incomplete. The ceiling halt is now announced, but a HEAD-induced closure can remain silent throughout the wait it causes. Saved-plan compatibility and the retained-job display also have gaps.

**Findings**

- **P2 · `crates/acquisition-daemon/src/daemon/kinds.rs:866` · Upstream response.** `announce_halt()` runs after the whole HEAD/GET exchange returns. If GGG answers the opening HEAD with `429` and `Retry-After: 0`, the GET waits through the closure for at least a minute. With no other send, the dashboard error ring receives the closure announcement only after the trial, potentially alongside the announcement that the closure ended. Publish the news when the HEAD lands. Pin it by reading the dashboard while the GET is still waiting. A real account can meet this whenever its opening HEAD is rate-limited.
- **P2 · `crates/acquisition-plan/src/lib.rs:1303` · Persisted input.** Restoring “a HEAD probe on first contact” makes older plans readable, but line 1893 now rejects every nonempty schema-7 plan saved by `fae993240`, which wrote “a HEAD on first contact.” A one-action plan from that build fails even though the error reports identical counts and ranges. Accept both exact prerequisite spellings for that schema while continuing to validate the rest of the estimate. This affects anyone who saved a plan with the intervening build.
- **P3 · `crates/acquisition-cli/src/web/page.rs:4886` · Persisted input.** The restored `probe` label fixes the Jobs page, but no web test or golden contains a retained completed probe. Removing this arm would again display bare `probe` after an upgrade. Add one completed legacy row to the existing Jobs-page coverage and assert its displayed description. A player can encounter the row after an ordinary upgrade, until retention removes it.
- **P3 · `crates/acquisition-daemon/src/daemon/quote.rs:127` · Shapes 1 and 3 · Upstream response.** The quote still promises “the next GET … teaches the limiter.” After a headerless HEAD and GET, another headerless GET leaves the policy unknown, exactly as the preceding GET did. Make learning conditional on a usable report, as the revised `characters` help does. This affects quote readers during an upstream header regression.
- **P3 · `crates/acquisition-daemon/src/ratelimit/tests/spec.rs:2684` · Shape 10 · Test only.** The new transport assertion observes `HEAD, GET` on the same route after the malformed bearer, so the earlier `head_due` assertion duplicates the opening property through internal state. Remove that assertion and keep the wire sequence. Only the hand-made credential test meets this case.

**Cases the brief accepts**

- A crash after a blocked HEAD and before persistence of the job failure can replay the job as the closure’s trial.
- A job can keep its original scheduling key after a HEAD discovers a shared policy. The limiter governs subsequent starts.
- The first eligible send can take the closure’s trial, including a send from another job.
- The degraded-HEAD mock opens the route and leaves policy discovery to the GET.
- The protocol retains the `probe` kind and an empty `degraded_endpoints` field until the wire change.

**Execution:** not verified. The read-only review excluded the gate, tests, and breakers. A live run is outside this round.

**Nitpicks:** The redundant internal assertion and the unconditional GET wording. The retained-row test gap concerns an ordinary upgrade path.

**Brief change:** Name the saved-plan writer revisions covered by the compatibility requirement, and specify that a HEAD-induced closure must be visible to a dashboard reader before its GET can start.
