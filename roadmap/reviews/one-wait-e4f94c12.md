e4f94c127e9fc1b88db11ba19457c28fcbac0122 — static done-when items hold; gate, breakers, and claimed failures against the parent are not verified.

Findings:

- **P3 — crates/acquisition-daemon/src/tests/testing.rs:228:** First registration ignores an already elapsed wall deadline. Concrete test input: construct `sleep_either(60s)`, call `laptop_sleep(61s)`, then poll the future; it parks until monotonic time advances despite its wall deadline having passed. First registration must check both deadlines and park for the shorter remainder, as registered sleepers already do. This affects only a deliberately staged component test or an unusual concurrent interleaving, not ordinary account input.

- **P3 — decisions/daemon.md:60 — shape 3:** The retained “Not doing” sentence still says one-second admission slices keep halts prompt, although this commit replaces that mechanism with notifications. A maintainer reading the area’s rules receives conflicting guidance. Remove the obsolete slice explanation while retaining any still-applicable deferral of a state machine. This is a documentation fault met when maintainers consult the ruling.

Cases the brief accepts:

- Wall-clock changes may take up to one timer tick to be noticed; an OS wall timer is expressly deferred.
- Monotonic limiter windows may delay sends after resume, conservatively.
- Send and body deadlines remain monotonic.
- ETA behavior across a lid close remains outside scope.

What I did not check and why:

- I built, executed, and modified nothing, as requested. Runtime behavior, actual OS suspend timing, and live GGG behavior were therefore outside this review.
- I reviewed the committed brief and affected callers; the external issue bodies were not supplied or fetched.

Nitpicks: Both findings qualify: the first requires an unusual test-only ordering; the second concerns words alone. I found no production P1 or P2 defect.

Brief improvement: Require a behavioral test of the default `Clock::sleep_either` implementation as well as `ParkingClock`’s override; the added scenarios exercise the override.
