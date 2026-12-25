37e1dbc80^..85792f3e7 — #663’s done-when remains unmet: the yardstick, disposition of levers 1–2, and complete measurement samples are missing; #666’s selected profile change is present.

Findings:

- **P2 — [Cargo.toml:56](/Users/tom/Development/GitHub/smallcatlabs/acquisition/Cargo.toml:56):** The required build-measurement yardstick remains absent from the committed tree. A maintainer checking out this commit cannot reproduce the comparisons from fixed inputs; the earlier review’s missing-yardstick finding remains unanswered. Commit the measurement commands, comparison variants and aggregation tool before closing #663. This affects ordinary maintenance and concerns build evidence, not client, persisted or upstream input.

- **P3 — [browser.rs:1015](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-client/tests/harness/browser.rs:1015), shape 2:** The new startup deadline is bypassed when the stderr reader disconnects, because that branch calls an unbounded `Child::wait()`. A stand-in that closes stderr and then sleeps never reaches the promised timeout or diagnostic; a read error while the child survives has the same result. Keep EOF/error handling under the startup deadline and pin that case, rather than treating a closed pipe as proof of process exit. This concerns subprocess input; only a hand-made stand-in is established here.

- **P3 — [window.rs:2888](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-desktop/tests/window.rs:2888), shape 2:** The replacement idle-pace assertion can pass without observing any idle wait. Two immediate `GET update` requests with an empty waits slice satisfy both predicates, so replacing idle scheduling with direct `read()` calls can satisfy this helper while polling continuously. Tie subsequent reads to observed idle timer callbacks and reject intervening unpaced reads. This concerns a regression pin over mock-backed browser behavior; the concrete failing implementation is hand-made, not an observed account failure.

Cases the brief accepts:

- #666 explicitly accepts losing source-frame lines and debugger line stops in programs’ and tests’ own code on macOS, with a rebuild under `packed` to restore them.
- Checking requested delays instead of elapsed wall-clock time accords with the deadline-testing ruling; timer acceleration itself is not the idle-pin finding.

What I did not check and why:

- Execution—gate statuses, test counts, timing results and platform behavior: **not verified**, because this review prohibited building or running anything.
- No golden or reference files changed, and no retirement lines required checking.

Which findings are nitpicks:

- The two P3 cases have low practical impact: one needs an unusual subprocess state, and the other demonstrates weakened regression coverage rather than a current production failure.

Brief, plan or prompt changes:

- Identify whether this is an intermediate optimization round or #663’s closure review; its supplied done-when includes work outside this range.
