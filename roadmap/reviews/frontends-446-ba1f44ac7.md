1d3da7756^..ba1f44ac7 — the brief’s done-when does not fully hold: load failures can still escape immediate termination, and some cleanup failures remain silent.

- **P2 — [crates/acquisition-client/tests/harness/browser.rs:315](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/browser.rs:315), shape 7:** Load failures are checked only through `receive`, while `Cdp::hold` drains messages through `read_to_here` → `try_receive`. A same-origin `Log.entryAdded` reporting `net::ERR_NO_BUFFER_SPACE` during that drain is queued without classification; subsequent calls do not inspect those queued errors, and `event` can discard them. A wait depending on the failed request can therefore last until nextest kills it. The fix must classify failures consistently across both reading paths and pin this ordering. Only browser tests meet this case, when a rare network failure arrives during a hold’s drain.

- **P2 — [crates/acquisition-client/tests/harness/browser.rs:347](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/browser.rs:347):** An intentionally failed request permanently exempts its URL, including later requests the test did not fail. The existing CLI window test fails a rows request, then scrolls to retry it; if that retry meets `ERR_NO_BUFFER_SPACE`, the URL remains in `failed` and its error cannot terminate the wait. Exemptions must identify the deliberately failed request, rather than every future request to that URL, with a pin covering a failed retry. Only browser tests meet this case, requiring a real network failure after an injected one.

- **P3 — [crates/acquisition-client/tests/harness/mod.rs:85](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/mod.rs:85):** `Path::exists()` treats an unsuccessful metadata lookup as absence, so cleanup can silently succeed after removal failed. For example, denying traversal of a scratch path’s parent makes both removal and metadata lookup fail while the directory remains. The fix must distinguish confirmed absence from an indeterminate existence check and retain the removal error. This concerns filesystem input, requiring a hand-made permission or ACL state; ordinary Chrome sharing violations are not this case.

- Cases the brief accepts: the causal connection between lingering Chromium children and socket exhaustion remains unproven; proving it is not required.
- Cases the brief accepts: choosing cleanup retries instead of process-tree termination or a concurrency cap is permitted.
- Cases the brief accepts: production-page retry and startup-error presentation belong to #558.

- Execution, gate status, test count, twenty Windows rounds, residual-folder checks and Windows diagnostics: **not verified**, because execution was prohibited. No production client-input, persisted-input or GGG-response handling changed in this range.

- Nitpicks for unlikely cases: the P3 cleanup finding; its concrete permission state is artificial.

- Brief/prompt change: clarify whether an asset receiving HTTP 404 or an unusable MIME type must also end waits immediately; the implementation explicitly handles unanswered network requests only.
