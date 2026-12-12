d4c5fa021^..bdfed4ada — the brief’s done-when does not fully hold.

Findings, most severe first:

- **P2 — [dispatch.rs:216](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/dispatch.rs:216), shape 7:** the dispatcher can pick an already active job again after its HEAD changes its scheduling key. With valid client input, submit job A; its HEAD reports a named policy with a full window, leaving A waiting while `active_jobs[A]` still holds the original route key. Submit another job of equal priority: A comes first in `queue_order`, its current policy key is absent from `busy`, and a second task starts for A. Both tasks can send A’s GET if the first response’s parsing or storage delays its conclusion; either task also removes the other’s active registration when it exits. A fix must exclude active job IDs independently of lane changes and keep busy-lane accounting current, pinned by a dispatcher wake after a HEAD teaches its policy. A real account can meet the duplicate dispatch during ordinary concurrent submissions while an initial HEAD’s window remains full; duplicate sends additionally require overlapping response processing.

Cases the brief accepts:

- A crash between the running-row write and transport handoff can fail an unsent job.
- A crash after recording a HEAD’s block but before failing its job can leave that job waiting for a later trial; the owner explicitly accepted this window.
- A drain cutting an outstanding GET leaves a running row that fails at the next start.
- A crash after an answer lands but before its outcome row persists can fail completed work.

What I did not check and why:

- Builds, tests, gate, breakers and CI: **not verified**, as requested.
- Live API and browser behavior were outside this read-only review.

Nitpicks: none; the finding concerns duplicate execution of valid submitted work.

Brief/prompt change: distinguish representative coverage from exhaustive coverage—the landed restore test covers two routed kinds, and halt/exit tests do not cover every wait named in the done-when.
