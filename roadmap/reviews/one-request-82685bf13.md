1935d3cce^..82685bf13, including 641eab9c0 — part 2 holds by inspection; part 3 and the fix round do not fully meet their acceptance conditions.

Findings, most severe first:

- **P1 — `crates/acquisition-daemon/src/ladder.rs:233`:** The new early return discards restrictions already received in upstream headers when a 2xx body fails. Concrete input: `200 OK`, policy `p`, rule `Ip`, limits `100:1:600`, state `1:1:300`, followed by a truncated body. `heard_of` supplies no status but retains the parsed restriction; this branch clears `limited` and `asked`, so another request can follow after the spacing instead of waiting behind a 360-second closure. Preserve header-derived restrictions independently of body success, and pin this combined case. This violates the headers-as-truth invariant and the retained closure table; a real account meets it only when a restricted 2xx also suffers a transfer failure.

- **P2 — `crates/acquisition-daemon/src/ratelimit/choke.rs:1132` (shape 2):** The deadline fix still samples its origin after blocking persistence, although token lifetime was checked before those writes. Concrete schedule: an ordinary client job selects a session token with 61 seconds remaining; the closure or running-row write stalls for 62 seconds; `at` is then sampled and grants another 60 seconds, allowing the expired bearer to reach transport. Keep the deadline within the lifetime interval actually checked, including time spent persisting admission. The new deadline test supplies no bearer and delays only after the step, so it misses this remaining case. This affects real accounts during an uncommon storage stall, without malformed client or persisted input.

- **P3 — `crates/acquisition-daemon/src/ratelimit/choke.rs:195` (shape 3):** The deadline documentation still promises 60 seconds after transport handoff, while the fix now counts from the earlier step. With a task delayed 30 seconds after admission, transport receives only 30 seconds. Update or remove this sibling explanation so the documented origin matches the implementation. This affects maintainers reading the contract, not ordinary users directly.

Cases the brief accepts:

- One unanswered request holds every account and route until its deadline.
- Under revised C217, an unanswered trial’s persisted closure runs from trial admission rather than daemon restart.
- An unreadable closure file is logged and treated as holding none.
- An unlearned route counts separately until headers identify its policy, with the omission cost stated by C219.

What I did not check and why:

- Gate statuses, simulation execution, test results and reported measurements: **not verified**, as requested.
- No builds, tests, daemon execution or live traffic; this was a source-only review.

Nitpicks: the deadline-documentation finding is words alone. The restriction finding requires unusual upstream conditions but protects an invariant; I would not dismiss it as a nitpick.

Brief clarification: define the deadline’s origin as an instant shared with the token-lifetime check, including persistence before handoff.
