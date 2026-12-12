8be295258^..694b669b3 — done-when does not fully hold: both saved findings are corrected, but the transport’s first-poll guarantee still has a gap.

- **P1 — crates/acquisition-daemon/src/ratelimit/choke.rs:382, shape 1:** Polling the outer future once does not guarantee that the transport future is polled. `ChokePoint::carry` reaches `by_on`, whose `tokio::select!` checks cooperative budget before polling either branch; the locked Tokio version returns `Pending` immediately when that budget is exhausted. Concrete setup: two valid client jobs on independent lanes, an exhausted dispatcher budget at the first handoff, and its spawned task delayed beyond the next admission. The first transport poll is deferred to that task, allowing transport starts closer than 200 ms despite correctly spaced handoffs. The initial transport poll must run independently of the caller’s cooperative budget, with that boundary pinned. This involves scheduler state, not malformed client, persisted or upstream input; a real account needs uncommon budget exhaustion and scheduling delay.

Cases the brief accepts:

- Routes may overlap before upstream headers establish that they share a policy.
- A token read before another lane’s rejection lands may still receive a 401 and fail its job.
- A refresh granting insufficient token life fails its job without sending its GET.
- Stored-listing revalidation, lane-based ETAs and refresh landing redesign remain outside this step.

Not verified: tests, gate, breakers and runtime/platform behaviour; only source was read, as requested.

Nitpicks: none. The finding requires unusual scheduling but concerns the pacing invariant.

The brief mixes build and close completion: decision 10 reserves registry cleanup for the close, while its done-when requires that cleanup complete.
