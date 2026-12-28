c039644c87045dae612e407709bd9c1657dff8ba — the commit’s four stated goals do not fully hold.

Findings, most severe first:

- **P2 — `crates/acquisition-verbs/src/words.rs:813`, shapes 1 and 3:** Cancellation guidance reaches text rendering but never reaches MCP or CLI JSON results. For an ordinary cancelled refresh, `job_result` serializes `JobResult` directly; cancellation produces neither a recovery offer nor `next`, so the agent still learns nothing about retention or continuing. This meets normal daemon-result input, without malformed client, persisted or upstream data. Put the retention and recovery meaning in the shared result document and pin its structured consumers; otherwise narrow the “every surface” claim. The same text branch also loses the guidance after a daemon restart when `result_live` cannot recover the old job’s kind.

- **P2 — `crates/acquisition-verbs/src/words.rs:511`, shape 1:** The new “fetched … ago” sentence prints the age measured when the plan was generated as though it were measured when answered. Applying a saved empty plan two hours later, with `Fresh { age_seconds: 60 }`, prints “the oldest fetched 60s ago”; the actual fetch was two hours and one minute earlier. This is valid client input through the saved-plan path, encountered when a user or agent reviews a plan before applying it. Either age the fetch at the answer’s time or explicitly say “before the plan”; preserve the historical qualification of the freshness decision. The changed test at line 1371 currently pins the misleading wording.

- **P3 — `crates/acquisition-window/src/outline.rs:77`, shape 7:** The change introduces independent oldest-fetch derivations in `Oldest::of`, `Spot::of` and `Facts::tabs`, despite C162 requiring the store’s shared coverage derivation. The concrete reading is three new reductions over persisted fetch timestamps alongside the existing `coverage::span_of`; an agent changing that shared rule would leave these window answers untouched. Keep each subject’s place selection here, but use the shared derivation for its fetch span. No current runtime disagreement is demonstrated; this is a structural maintenance finding.

Cases the stated scope accepts:

- Update retains its one-day threshold and offers a complete refresh when nothing qualifies; C232 accepts that additional click.
- Map and unique pages remain separate from Update and require their own refreshes; the commit explicitly preserves that cost.
- Queueing refreshes, moving Stop, and retaining results across league changes are outside the four selected report faults.

What I did not check and why:

- Execution, gate exit status, test count and browser behaviour: **not verified**, as requested.
- Live GGG responses and the real store were not accessed. The changed goldens were read as diffs; their wording changes follow the source changes.

Nitpicks for unlikely cases: the third finding is the one I would call a nitpick without evidence of divergent answers; the cancellation omission affects ordinary agent use.

The missing brief leaves no explicit acceptance checklist; I treated the commit message’s four bullets as the done-when, rather than treating every fault in the referenced report as requested work.
