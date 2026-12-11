`75aec422e^..fae993240` — The brief’s done-when is incomplete. The opening HEAD uses the shared send path, but the malformed-bearer test stops before the next send, and the change breaks previously saved plans.

**Findings**

- **P2 · `crates/acquisition-plan/src/lib.rs:1303` · Persisted input.** Every nonempty plan saved by the preceding build fails validation after upgrade. The writer changed “a HEAD probe on first contact” to “a HEAD on first contact,” and the reader at line 1893 compares the entire prerequisite list. A player applying a valid one-action plan gets an error showing identical actual and expected counts. Preserve the serialized wording or accept both exact representations while continuing to reject forged estimates. Pin this with a plan written in the old format.
- **P2 · `crates/acquisition-daemon/src/daemon/kinds.rs:899` · Upstream answer.** A halt caused by an opening HEAD can go unannounced for the rest of the daemon’s lifetime. With a valid token and `ACQ_MAX_SENDS=1`, a successful HEAD reaches the ceiling, the GET returns `Halted`, and this branch returns before `announce_halt()` at line 914. The job parks and status shows the ceiling, but the dashboard error ring misses the halt. A HEAD that receives GGG’s 429 under a ceiling can also leave the closure announcement pending. Drain these announcements when the HEAD lands, including when no GET follows. The owner can meet this on a routine ceiling-limited run.
- **P2 · `crates/acquisition-cli/src/plan_cmd.rs:1979` · Shapes 3 and 7.** An expanded refresh plan says “a HEAD first” whenever a policy is unknown. After a headerless HEAD and headerless GET, the daemon correctly says the route is open and the next send is a GET. The CLI then prints both accounts in the same quote. Render the daemon’s prerequisite once and keep the ETA wording about the unknown policy. A player meets this when upstream omits usable headers.
- **P3 · `crates/acquisition-daemon/src/daemon/quote.rs:116` · Shape 7.** One client quote reads `head_due` twice for the same route. If a headerless HEAD ends between lines 87 and 116, `not_covered` lists a HEAD while the scope note says the next send is a GET. Use one observation per endpoint for both fields. This requires a quote concurrent with the opening response.
- **P3 · `crates/acquisition-daemon/src/ratelimit/tests/spec.rs:2683` · Shape 2.** The malformed-bearer test proves the invalid token caused no send and left `head_due` true, but never supplies a usable bearer on that route. The brief specifically asks what the next job sends. Follow the refusal with a valid request on the same route and assert `HEAD, GET` at the scripted transport. This is a test gap for a hand-made credential.
- **P3 · `crates/acquisition-cli/src/web/page.rs:4887` · Persisted input.** Removing the `probe` display label makes a retained, completed probe appear as bare `probe` on the web Jobs page. Restore reads open rows and their children, so a previous daemon’s completed top-level probes remain available until retention prunes them. Keep the human-readable label for historical rows. A player can meet this immediately after an ordinary upgrade.
- **P3 · `README.md:192` · Shapes 1 and 3.** The tour says a route’s first use sends a HEAD immediately above `acq profile` and `acq leagues`, both of which skip it. The `characters` help also generalizes the rule and promises the HEAD learns the counters even when upstream supplies no usable report. Limit the claim to routes that take an opening HEAD and make learning conditional on the response. Any reader of the tour encounters the contradiction.

**Cases the brief accepts**

- A crash after a blocked HEAD and before the job’s failure is persisted can replay that job as the closure’s trial.
- A job can retain its original scheduling key after a HEAD discovers a shared policy. The limiter controls subsequent starts on the learned lane.
- The first eligible send can take a closure’s trial, including a send from another job.
- `ACQ_MOCK_DEGRADED_HEAD` opens the route despite incomplete headers, leaving the GET to supply the policy.
- The protocol retains the `probe` kind and an empty `degraded_endpoints` field for this step.

**Execution:** not verified. The review was read-only, so I did not run the gate, breakers, tests, or a live session.

**Nitpicks:** The double-read race is unlikely in practice. The malformed-bearer finding concerns a test-only input. The saved-plan and halt-announcement regressions both have ordinary triggering sequences.

**Brief change:** Specify that restore drops *open* legacy probe rows, and explicitly require a nonempty plan saved by the preceding build to remain readable.
