30d7d15ab^..7427590bc — the fix-round done-when does not fully hold.

Findings, most severe first:

- **P3 — [resident.py:433](/Users/tom/Development/GitHub/smallcatlabs/acquisition/audits/corpus-memory-2026-12/resident.py:433):** The new staging loop waits forever if its first background `named` request fails. For example, an HTTP 500 answering this valid driver-generated client request terminates the worker before `named.append`, leaving the foreground polling an empty list indefinitely; the example remains at its checkpoint and outer child cleanup is never reached. This concerns a rare child failure or constructed test, rather than ordinary account data or GGG input. Bound the wait, propagate worker failures, and pin that both children are stopped when the first request fails.

Cases the brief accepts:

- Allocator-related memory misses are recorded for later work.
- Desktop serialization prevents simultaneous search evaluation and loading; the record now describes that behavior.
- Unsupported desktop asks and its single-league scope are disclosed.
- Actual Linux and Windows measurements remain deferred.
- The evaluated sampler averages two asks; the record discloses this and leaves the unresolved search time at `w1000000` unresolved.

Not checked: execution, gate status, test counts and private measurement artifacts — not verified; this review was restricted to committed text.

Nitpicks for unlikely cases: the P3 finding above requires a failing child, but violates the driver’s explicit cleanup promise.

Brief/plan/prompt: no changes suggested.
