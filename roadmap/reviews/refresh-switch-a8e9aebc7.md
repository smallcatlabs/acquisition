**97650b797^..a8e9aebc7 — The fix round’s done-when does not fully hold.** Two prior findings remain unresolved, and the revised guidance overlooks a budget boundary.

### Findings

- **P2 — `crates/acquisition-store/src/coverage.rs:193–203` (shapes 1, 3, 10).** Restoring the JSON array of names fixes compatibility but reintroduces the wrong league ranking. With persisted facts containing ten never-fetched pages under a fetched map tab in Standard and one never-fetched ordinary tab in Hardcore, Standard wins the pointer although its `tabs --never-fetched` lists zero tabs. `crates/acquisition-search/src/describe.rs:247` still promises leagues holding never-fetched tabs, most first. Determine standing against the complete listing, rank by eligible tabs, and preserve the names array. The retirement in `97650b797` names a type that cannot enforce this property. Ordinary accounts with map or unique tabs can encounter this.

- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:989–995,1042–1044` (shape 1).** Both revised sentences promise fetches that the request budget can prevent. With client input `acq refresh tabs maps --pages --max-requests 2`, a listing and a map-tab fetch can consume the entire budget without leaving anything out of the initial plan. Newly discovered pages then receive no fetch. Likewise, a whole-league plan with ten omitted pages can offer a command capped at three requests and say it fetches them all. Qualify continuation and page retrieval by the remaining budget, and pin exact exhaustion as well as an initial cut. Ordinary users bounding refresh traffic can encounter both cases.

- **P3 — `tools/tracer-rung-breakers.sh:89–98` (shapes 1, 10).** The replacement holder for both retirements still runs in neither the gate nor CI, and absence of the literal `policy` in the driver cannot establish preservation of existing persisted intent. A helper invoked by the driver could clear a seeded policy while this check remains green. Preserve a seeded policy through successful and failed runs, with a holder exercised by the gate or CI, or retain the original checks pending removal of policy storage. This concerns an infrequently used driver and future regressions.

- **P3 — `crates/acquisition-verbs/tests/daemon.rs:5697–5700`.** The new cancellation poll has no local deadline. A regression leaving `again` populated indefinitely hangs the supported `cargo test` fallback and relies on nextest killing the process in the gate. Use the harness deadline and report the last refresh document on expiry. Only a failing test encounters this.

### Cases the brief accepts

- Older policy-bearing plans remain spendable after a policy edit, deletion or unreadable row.
- Bare lists may still resolve their league through policy until #707.
- Whole-league refreshes omit map and unique pages unless separately requested.
- A window offer counts the first plan as last listed, so newly discovered pages can increase the eventual work.
- A stash-only league after the first download remains outside this window change.
- The old planner compiles and basis members remain pending #707.

### What I did not check

Gate, tests, browser execution, mock tracer closures and breakers — **not verified**, as required by the read-only review.

### Nitpicks

The unbounded cancellation poll is a nitpick for an unlikely test failure. The tracer retirement gap is uncommon but protects persisted intent.

### Brief and review prompt

The brief should distinguish the search scope’s coverage totals from the eligible tabs used to choose a league for the offered command. The supplied issue, prior review and commit range were sufficient.
