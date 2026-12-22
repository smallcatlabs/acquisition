**75c76ec35 — The fix-round done-when is incomplete.** Ordinary Windows paths are fixed, but equivalent separator spellings can still route differently.

### Findings

- **P2 — `tools/bothy.py:205` (shapes 1, 7).** `Registry.rel` replaces backslashes after platform-specific path normalization, leaving Windows-style relative components unresolved on POSIX. For example, `pack --path '.\crates\acquisition-verbs\src\fault.rs'` produces `./crates/acquisition-verbs/src/fault.rs`, which exists but misses the crate match at line 512, while the slash spelling and `check` find the frontend area. Normalize separators before resolving relative components, and extend the breaker to cover this spelling. An agent copying a Windows relative path into a POSIX checkout encounters this whenever it includes the common `.\` prefix.

### Cases the brief accepts

- Keeping the reading rule and leaving `AGENTS.md` unchanged is the session’s decision.
- The sitting and its measurements are outside this fix round.

### What I did not check

Gate and breaker execution — **not verified**, as required by the read-only review.

### Nitpicks

None. The remaining discrepancy affects ordinary relative-path syntax.

### Brief and prompt

The supplemental brief clearly identifies the finding to review and the required agreement between callers.
