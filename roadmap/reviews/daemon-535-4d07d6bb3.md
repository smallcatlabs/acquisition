4d07d6bb3 — #535’s source-level done-when holds; the required assertions and named drain retirements are present.

- **Findings:** **P3, shape 3** — [dispatch.rs:3323](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-daemon/src/daemon/tests/dispatch.rs:3323) still says the wire runner reads only protocol answers, the journal and its clock, but the new `Step::InLog` reads the daemon log. Add the log to that sentence or remove its exhaustive claim. This affects test maintainers reading the comment, with no account-facing consequence. No behavioral defects found.

- **Cases the brief accepts:** Publication runs synchronously under the ladder’s or rails’ state lock; `News` takes only its own locks and introduces no reverse lock acquisition.

- **Cases the brief accepts:** An unreadable persisted closures file is logged and treated as holding none, losing its saved closures under the cited ruling.

- **Cases the brief accepts:** Failed persistence leaves memory authoritative for the current lifetime and reports that a restart may differ.

- **What I did not check:** Build, tests, gate and breakers: **not verified**, as execution was prohibited.

- **Nitpicks:** The sole P3 finding is a documentation nitpick affecting test maintainers.

- **Brief, plan or prompt:** Nothing obstructed the review; no changes suggested.
