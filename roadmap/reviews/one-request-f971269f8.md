1841fcaa0^..49dd0396a — part 1 does not yet meet the brief’s retained properties; its done-when is not established.

Findings, most severe first:

- **P1 — `crates/acquisition-daemon/src/ratelimit/choke.rs:322` (shape 2):** The start timestamp is sampled before acquiring the limiter lock, so lock contention can violate the 200 ms spacing invariant. Concrete schedule: `at` is sampled at 50 ms, the dispatcher holds the lock until 250 ms, the request leaves then and completes at 260 ms; another request can start immediately because the recorded spacing already expired. This needs ordinary client jobs and ordinary upstream responses, with concurrent dispatcher activity. Sample the start after contention and pin spacing with the limiter lock held between task entry and transport delivery; the replacement test only delays task entry.

- **P2 — `crates/acquisition-daemon/src/daemon/dispatch.rs:410`:** The scheduled task sends the bearer selected by the pass without checking its remaining lifetime against the newly reset request deadline. A session token with 61 seconds remaining passes admission; if the task runs 62 seconds later, including across laptop sleep, `carry` grants a fresh 60-second deadline and sends the expired token, producing a failed job instead of refreshing first. This concerns normal session credentials, not malformed client or persisted input; it is timing dependent in ordinary use. Token validity must hold at the start from which the actual request deadline is measured.

- **P3 — `crates/acquisition-pacing/src/limiter.rs:268` (shape 7):** Cached endpoint key lists can omit an account count subsequently learned through another route. With handmade upstream reports, let `r1@a` learn policy `p` with only an `Ip` rule, then let `r2@a` report `p` with both rules and a full `Account` window: `r1@a` still reads only `p`, ignoring the known full `p@a` count and admitting an avoidable request. Derive applicable counts from current policy knowledge or update every affected mapping. No real GGG occurrence is established here; the seeded model explicitly excludes scope changes.

- **P3 — `crates/acquisition-transport/src/lib.rs:22` (shape 3):** The module documentation still says the limiter observes headers before the body is read, whereas the new implementation applies the report after body completion. A maintainer reading the transport contract receives the old ordering. Update or remove that explanation; this affects documentation readers only.

Cases the brief accepts:

- One unanswered request holds every account and route, potentially until its 60-second deadline.
- Dating reports at exchange completion conservatively extends waits for slow bodies.
- An unlearned route counts separately until a report identifies its policy, with the omission cost stated by the revised lane-count ruling.

What I did not check and why:

- Execution of the seeded simulation, gate statuses and test count: **not verified**, as requested.
- No live GGG traffic or platform execution; this was a source-only review.

Nitpicks: the scope-change finding requires handmade upstream input; the transport-documentation finding is words alone.

Brief clarification: define whether “before a send leaves” means admission or transport delivery—the existing cancellation test explicitly places the boundary at admission.
