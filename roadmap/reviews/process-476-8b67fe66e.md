**8b67fe66e — The done-when holds on POSIX, but the routing fix is incomplete on Windows.**

### Findings

- **P2 — `tools/bothy.py:733`, `tools/bothy.py:913` (shapes 3, 7).** `check` normalizes path separators to `/`, while `pack --path` passes native separators to the same routing function. On Windows, `crates/acquisition-verbs/src/fault.rs` becomes `crates\acquisition-verbs\src\fault.rs`, so the crate match at line 505 fails and the pack still omits the frontend headlines despite `check` accepting the file. Normalize paths at the shared routing boundary and pin agreement between both callers. Every Windows builder relying on intro-based routing meets this.

### Cases the brief accepts

- Keeping the existing reading rule and leaving `AGENTS.md` unchanged is the session’s stated decision.
- The sitting itself and its original measurements are outside this build review.

### What I did not check

Gate results and breaker execution — **not verified**, as required by the read-only review.

### Nitpicks

None. The Windows discrepancy affects ordinary builder input.

### Brief and prompt

The supplemental brief distinguishes the sitting from the build clearly. I would make agreement between `check` and `pack --path` across native path separators explicit in the acceptance criteria.
