`6f5d74772` — Done-when is only partly established. Only `tools/tracer-verify.py` changed, `verify()` delegates the cycle comparison, and all ten requested cases are present, but the verifier accepts journals the brief requires it to reject.

**Findings**

1. **P1 — [tools/tracer-verify.py:163](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:163).** A nine-field row with zero skips loses its stash GET check. For a plan with one listing and three stash fetches, a journal with both opening HEADs, the planned POST, two listing GETs and two stash GETs passes. The fourth GET masks a missing stash fetch. Preserve whether the persisted row supplied `T` and enforce `stash GETs = T − S` whenever it did, including at `S = 0`. The current driver writes legacy rows. The next driver will encounter zero-skip cycles in ordinary use, where this would hide a send regression. The extra self-test at line 545 is worth keeping because it isolates this substitution when `S = 1`.
2. **P2 — [tools/tracer-verify.py:317](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:317).** Moving the first-send check into `judge_cycle` weakens the login verdict. A persisted login journal containing a successful `POST stash@A#1` followed by `GET profile@A#1` now passes the login counts. The parent rejected the unprobed stash POST. Check the exact token and profile routes in the login lifetime, or retain the first-send rule there. This requires a faulty daemon journal or a hand-made bundle. Token-read lifetimes still reject every send.
3. **P3 — [tools/tracer-verify.py:359](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:359), shapes 1 and 3.** The closing explanation and draft ledger omit the permitted missing HEAD. The passing fixture at line 550 records three sends under a ceiling of seven with three skipped fetches. The ledger’s printed equality gives four. Have both summaries account for the unsent stash HEAD when the judge deducted it. A real account can meet this when a listing makes every planned stash fetch moot.
4. **P3 — [tools/tracer-verify.py:144](/home/tom/src/github.com/smallcatlabs/acquisition/tools/tracer-verify.py:144).** A negative skip count authorizes an extra send. With `R=1, P=1, K=0, C=2, S=-1, T=1`, a stash HEAD and two stash GETs satisfy every equality. Require `0 ≤ S ≤ T ≤ R` for rows supplying those counts. This takes a malformed persisted row, such as a hand-edited bundle. Neither a frontend request nor a GGG response supplies these counts.

**Cases the brief accepts**

- Six- and seven-field rows lack a planned stash count and retain their historical aggregate GET check.
- An edited plan or externally changed store can leave every request skipped and a planned token POST unsent. That cycle must fail.
- The current driver still stops at a skip. Driver integration, a command-line entry point, and rewriting saved bundles are outside this step.

**Execution** — Self-test, mock breakers, gate status and test count: not verified; the review was read-only. No live run was in scope.

**Nitpicks** — Finding 4 requires malformed local evidence. Finding 3 affects wording alone, though the ledger arithmetic is observably wrong on a supplied passing case.

**Brief** — Distinguish an absent `T` in a legacy row from a supplied zero. That resolves the tension between preserving historical verdicts and checking stash GETs on every new row.
