d4c5fa021^..c65879000 — the brief’s done-when does not fully hold: duplicate dispatch remains possible.

Findings, most severe first:

- **P2 — [dispatch.rs:224](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/dispatch.rs:224), shape 7:** an active job can still be picked twice because its lane is read separately when building `busy` and when examining candidates. Concrete case: valid client job A is awaiting its opening HEAD; a dispatcher wake records A’s old route key in `busy`, then the HEAD’s valid upstream headers teach its policy before line 224 reads A’s key again. `observe` changes that mapping without taking `shared`, so the dispatcher accepts A again. Both tasks can subsequently send its GET if the first response remains unconcluded; either task also removes their shared active registration. The fix must exclude IDs already in `active_jobs` independently of lane identity and keep lane accounting consistent. Pin a report arriving during the pick: the added test checks only after the report has settled. Real accounts can meet this during concurrent submissions; it requires an uncommon scheduling overlap, with no malformed or hand-made input.

Cases the brief accepts:

- A crash between writing the running row and handing off the request can fail an unsent job.
- A crash after recording a HEAD’s block but before failing its job can leave that job waiting for a later trial.
- A drain cutting an outstanding GET leaves a running row that fails at the next start.
- A crash after receiving an answer but before persisting the outcome can fail completed work.
- Token expiry during admission waits and the stale-bearer retry remain deferred to the next build.

What I did not check and why:

- Builds, tests, gate, breakers and CI: **not verified**, as requested.
- Live API and browser behavior were outside this read-only review.

Nitpicks: none; the remaining race can duplicate valid submitted work despite its uncommon timing.

Brief change: distinguish representative coverage from exhaustive coverage—the restore test covers two routed kinds, and halt/exit coverage does not span every named wait.
