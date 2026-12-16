`ff261c98d` — The diff meets the brief’s file and ceiling constraints, but the driver can start another daemon before it detects an extra send from a skipped cycle.

**Findings**

- **P1** — [tools/tracer-rung.sh:517](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:517). The driver judges the journal while the cycle daemon can still send. For example, a cycle skips one fetch and passes at 10 of 11 sends. A second frontend submits a request, and its successful GET is journaled after the rails check but before shutdown completes. `stop_daemon` accepts the 2xx response, and the next cycle can send before bundle verification rejects the previous cycle. The final run verdict catches the extra send, but it comes too late to enforce the stop. Check the rails while the daemon is available, then judge the completed lifetime after shutdown and before recording a pass or launching another daemon. This requires concurrent **client input** on a real account during a narrow interval. A mock breaker can stage it deterministically.
- **P3, shape 3** — [tools/tracer-rung.sh:40](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-rung.sh:40). The bundle guide still describes `daemon-cN-status.json` as the report “at the halt.” An ordinary skipped cycle writes that file with no halt in force. Describe it as the status after the cycle’s sends, including whether a halt was in force. This affects anyone reading the evidence from a skipped cycle.

**Cases the brief accepts**

- A skip reserves its full original ceiling against the run bound, so a later cycle can be refused even when the actual sends would fit.
- A planned token POST that never went, or a skipped fetch the result cannot name, stops the run for the owner.
- The replacement two-skip breaker is present and checks the names, send deficits and saved halt states. It runs by hand, as the brief explicitly allows.

**What I did not check** — Gate, breaker and self-test execution: not verified. The review was read-only and the brief excludes a live run. By inspection, login still requires two sends, a token-read lifetime requires zero, and a mock logout that sends anything fails final verification.

**Nitpicks** — Only the status-file description. The concurrency case is rare, but it can permit further live traffic after the required stop.

**Brief change** — Specify that the cycle verdict uses the journal through daemon exit, and add a breaker that inserts a successful extra send after the rails snapshot and checks that no later daemon starts.
