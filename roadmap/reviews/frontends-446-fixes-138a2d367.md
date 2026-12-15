8a0ba5653^..138a2d367 — the fix-round done-when is not fully met: request exemptions still survive one deliberately failed request case.

- **P3 — [crates/acquisition-client/tests/harness/browser.rs:333](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/browser.rs:333), shape 1:** An intentional `Cdp::fail(&held, "Aborted")` leaves its URL exemption unconsumed because `ERR_ABORTED` returns before exemption removal. If the next request to that URL meets `ERR_NO_BUFFER_SPACE`, that unrelated failure consumes the stale exemption and cannot end the wait. The fix must ensure an intentionally aborted request leaves no exemption for later requests, with an aborted-then-retry pin. This concerns synthetic harness/browser-protocol input; no current caller uses `"Aborted"`, so only a hand-written test meets it.

- Cases the brief accepts: the connection between lingering Chromium children and socket exhaustion remains unproven.
- Cases the brief accepts: cleanup retries are a permitted hold; process-tree termination and a concurrency cap are optional candidates.
- Cases the brief accepts: production-page retry and startup-error presentation belong to #558.
- Cases explicitly declined in this round: HTTP error answers and unusable asset MIME types do not trigger immediate termination; the commit records why.

- Execution, gate status, test counts, and the twenty Windows rounds and residual-folder checks: **not verified**, because execution was prohibited. No production client-input, persisted-input, or upstream GGG-response handling changed.

- Nitpicks for unlikely cases: the P3 finding above; it does not affect existing callers.
- Brief/plan/prompt: no change requested.
