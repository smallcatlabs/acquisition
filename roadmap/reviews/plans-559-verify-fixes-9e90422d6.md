`9e90422d6` addresses all four findings from the first review and adds a self-test for each. The fix round’s source-level done-when holds.

**Findings**

- **P3 · [tools/tracer-verify.py:387](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:387) · Shape 1.** On a mismatch, the cycle line labels the expected total as the journal’s send count. The existing one-GET-short fixture records one POST, two HEADs and three GETs, yet the same line says `sends 7 = ceiling 7`. Print `6 sends observed, 7 expected` and attach the arithmetic to the expectation. An operator investigating a genuine missing send would see this on the failure path.
- **P3 · [tools/tracer-verify.py:403](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:403) · Shape 1.** The success summary says every route was probed, although an ordinary successful login records a token POST and a profile GET, both exempt from probing. Say “each route that requires a probe opened with HEAD in every lifetime.” This affects the wording of ordinary successful runs.
- **P3 · [tools/tracer-verify.py:383](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:383).** The ledger can print another row’s arithmetic because `sums` is keyed by the cycle number supplied in persisted input. Two otherwise passing rows numbered `1`, for different lifetimes, can have different totals. If the first row skipped fetches, its ledger entry prints the second row’s sum. Keep each sum with the row that produced it, or reject duplicate cycle numbers. This requires a malformed bundle. The driver assigns distinct cycle numbers.

**Cases the brief accepts**

- Six- and seven-field rows carry no planned stash-fetch count and retain the aggregate GET check.
- An edited plan or externally changed store can leave every fetch skipped and a planned token POST unsent. The verifier rejects that cycle.
- The current driver still stops at a skip. Driver integration, a single-cycle command and saved-bundle rewrites belong outside this round.

**Execution** — Self-test, mock breakers, gate status and test count: not verified under the read-only review instruction. A live run was outside scope.

**Nitpicks** — The duplicate-cycle finding requires hand-made or damaged evidence. The probe-summary finding affects wording alone.

**Brief** — Decision 3 could describe the legacy stash-fetch count as absent. That distinguishes an old row from a nine-field row explicitly planning zero stash fetches.
