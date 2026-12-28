d683e6571d7729eed0fad0144351f6e6bac640c1 — the three prior findings are addressed and pinned; full fix-round done-when is not confirmed.

Findings:

- **P3 — `crates/acquisition-verbs/src/words.rs:513`:** The new unchecked addition can overflow on accepted saved-plan client input. Take an otherwise valid empty plan with one `Fresh { age_seconds: 60 }` skip and set `generated_at` to `i64::MIN`: `PlanSpans` saturates the plan age to `i64::MAX`, then adding 60 panics with overflow checks or wraps and prints “fetched 0s ago” in release. Age arithmetic must saturate or refuse the input before rendering, with a saved-plan boundary case pinned. This requires a hand-made plan; no ordinary account or GGG response is known to produce it.

Cases the stated scope accepts:

- Update keeps its one-day threshold; a complete refresh requires the additional offered click under C232.
- Map and unique pages require separate refreshes.
- Queueing refreshes, moving Stop and retaining results across league changes remain outside this round.

What I did not check and why:

- Execution, gate exit status, test count and browser behaviour: **not verified**, as requested.
- Live GGG and the real store were not accessed. All source inspection used the named commit. The changed wording fixture follows the source change.

Nitpicks for unlikely cases: the sole finding is practical hardening for a hand-made numeric extreme, although its panic conflicts with C47.

What got in the way: the prior review’s restart premise is stale—the daemon’s status handler already falls back to `stored_job`, so the CLI’s direct `result_live` path still recovers retained jobs’ kinds. The fix-round prompt itself supplied a sufficient acceptance target.
