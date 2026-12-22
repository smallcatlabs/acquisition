`47edc302c^..b6dc0f5d5` meets the issue’s send-admission criterion on inspection. One progress reader still misses a closure that holds its job.

**Findings**

- **P2 · `crates/acquisition-verbs/src/jobs.rs:376` · shape 7.** Job progress decides which closures can hold a job from the account suffixes in the closure’s original route list. If an upstream 429 closes an IP-scoped lane while it names only `stash@A`, and an outstanding response then puts `stash@B` on that lane, admission correctly holds B’s next job. A user watching B’s job sees no closure explaining the wait because `of_account` filters it out. Progress should use the daemon’s current lane membership when deciding whether to include a closure. This needs a rare discovery overlap on a real multi-account daemon with a shared upstream policy.
- **P3 · `crates/acquisition-daemon/src/ratelimit/choke.rs:1068` · shape 3.** The lock-order comment says only the send step takes the ladder lock under the limiter lock. An ordinary quote now does so through `Lanes::hold`, and the idle check does so through `Lanes::at_cap`. Keep the local fact that the answer path releases the limiter before calling `ladder.answer`, and remove the exclusivity claim. This affects maintainers reasoning about concurrency.

**Cases the brief accepts**

- Status lists the routes recorded when the closure was made. That list remains accurate as history, including when a later join expands the set of held jobs.
- After restart, the persisted closure retains its original routes. An unlisted route can send while the limiter has yet to learn any membership connecting it to a listed route.

**Execution** — not verified. The review was read-only, so I did not run the gate, tests, or seed sweep.

**Nitpicks** — Only the lock-order wording. The multi-account case is rare, but it changes what the user sees while waiting.

**Brief or prompt changes** — I would add job progress to the issue’s named readers because it filters the closure list independently of admission.
