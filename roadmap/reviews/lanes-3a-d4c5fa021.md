d4c5fa021 — the brief’s done-when does not fully hold.

Findings, most severe first:

- **P1 — [dispatch.rs:178](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/dispatch.rs:178): synchronous logging occurs after the recorded handoff and before the transport call, allowing actual sends less than 200 ms apart.** `JobEntered::drop` calls `emit`, which writes to the log, after `limiter.hand_off` releases the limiter. With two valid client jobs on different lanes, a 300 ms log-write delay postpones the first transport call until the second send is already admissible; both can then leave together. The journal still shows compliant timestamps. The fix must keep blocking I/O outside the interval between the start timestamp and transport handoff, as invariant 1 and brief decision 2 require. A real account can meet this during concurrent work with a rare filesystem stall; no malformed input is needed.

- **P2 — [new golden:9](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-cli/tests/goldens/persisted_queue/a_job_found_mid_send_at_a_start_says_why_it_is_not_sent_again.txt:9), shapes 3 and 9: the new interruption explanation is followed by advice to submit the same job again.** For a persisted running row whose response reached the store before the daemon stopped, following this offer fetches already completed work instead of planning what remains missing. The shared cause is the unchanged `FailureKind::Interrupted` recovery in `acquisition-verbs/src/jobs.rs:801`; CLI help and the web explanation retain the same advice. Align the recovery offers and their sibling wording with decision 7’s new-plan remedy, or remove the conflicting resubmit offer. Users and agents meet this after an interrupted send; the triggering crash window is uncommon.

Cases the brief accepts:

- A crash after a HEAD’s block is recorded but before its job fails can leave that job waiting to run as a later trial; #547 explicitly accepts this window.
- A crash between the running-row write and transport handoff can fail an unsent job; the audit explicitly accepts that cost.
- A drain cutting an outstanding GET leaves a running row that fails at the next start.

What I did not check and why:

- Builds, tests, gate, breakers and CI: **not verified**, as requested for this read-only review.
- No live API contact or browser sitting; both are outside this build’s scope.

Nitpicks: neither finding. The first requires an uncommon stall but breaks an invariant; the second supplies actionable, conflicting recovery instructions.

Brief/prompt change: the done-when should distinguish representative boundary coverage from exhaustive tables—the restore pin seeds `stash` and `leagues`, rather than every routed kind, and halt/exit coverage does not span every named wait.
