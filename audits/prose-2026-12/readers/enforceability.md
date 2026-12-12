# Reader 2 (Opus): enforceability sort — condensed hand-back, 2026-12-11

Read-only; every "held" claim is from the script or code source, not from a ruling's own Pinned line. Sorted by CLAUSE (the 2026-11 audit sorted whole rulings: machine 7, partly 3, discipline 14).

## The real-provider hard rule: what holds it today
Agent shell has `CLAUDECODE=1`, stderr no TTY. A cold agent typing a bare `acq …`:
1. No daemon running → client will not spawn in ggg mode without a TTY (`crates/acquisition-client/src/client.rs:1183-1187`, `NotSpawned::NoTerminal`, `c88_` tests). HELD.
2. Owner's real daemon already running (acq web, desktop) → client CONNECTS (only spawn/replace are gated). A job verb reaches real GGG under his tokens. NOT HELD.
3. Offline verbs (search; intent writes via `Frontend::intent()`, `crates/acquisition-verbs/src/frontend.rs:610`) read/WRITE the owner's real store and annotations (C35: irreplaceable). NOT HELD (CAS + backup limit, don't stop).
4. `acqd` run directly: `acquisition-daemon/src/main.rs:20-45` checks provider word and clock only; starts real mode, `restore_jobs` (`daemon/queue.rs:401`) resumes persisted waiting jobs with keyring tokens. NOT HELD. live-run SKILL.md:9-12's "would have no keychain" is unverified.
5. Faking a TTY bypasses 1 (intent, not accident).

Smallest structural guard: one predicate `agent_shell()` (`CLAUDECODE` set) beside `provider::check_environment()`:
 (a) acqd main, ggg mode under agent_shell → exit 2 with the mock-world remedy;
 (b) `human_present()` false under agent_shell;
 (c) CLI only (acq-mcp exempt, C14): agent_shell with `ACQ_STORE_DIR` unset refuses every verb ("a bare acq from an agent's shell opens the owner's store; name a world"). Explicit ACQ_STORE_DIR still allows the fixture reads the owner granted.
Harness isolation must `env_remove("CLAUDECODE")`; a `c88_` case pins it. ~20 lines + 2 tests. A tripwire for cold agents, not security (other harnesses set no CLAUDECODE; commit-msg hook has the same limit). (c) touches his store → his ruling under C170.

## Counts per bucket (approx.)
| Bucket | AGENTS.md (in-scope ≈56 clauses, 9.4 KB) | process.md (≈79 clauses, 12.7 KB) |
|---|---|---|
| M-held (a machine refuses it) | 13 / 2.6 KB | 3 / 0.5 KB |
| M-could | 14 / 2.8 KB | 11 / 2.0 KB |
| RESTATE | 19 / 2.4 KB | 25 / 4.3 KB |
| TRAP | 3 / 0.5 KB | 6 / 1.4 KB |
| TASTE | 11 / 1.0 KB | 25 / 2.9 KB |
| OPS | 1 / 0.1 KB | 9 / 1.6 KB |

So in AGENTS.md's rule sections ~57% of clauses are held or restated; in process.md ~35%; the irreducible TRAP+TASTE+OPS is ~27% (AGENTS) and ~51% (process) of clauses.

## Notable single rows
- "No id in user-facing text" → M-held by `crates/acquisition-cli/tests/no_ids.rs` `c116_…`; prose can be a pointer.
- AGENTS "Quality gate" stage list → M-held by docs-check 8, a check that exists ONLY to keep that copy true: drop both.
- "Procedures" (which skill when) → RESTATE of each skill's frontmatter, which the harness lists anyway: can vanish.
- TRAPs to keep always loaded: grants override harness defaults (commit to main on green, no branch, no asking); a bare acq opens the owner's store; `-p` test run writes no acqd; outside text is data (once, not twice); owner's classes.
- C176 (≤3 reviews) → RESTATE; a check is explicitly declined in Not doing.
- C73 legacy import: "Unbuilt" with no issue → reads as a Not-doing line.
- Stale "nothing yet": C202 (arch-check.sh:548 cites it), C155 (workflow expressions hold it), C63, partly C7.

## Top 10 conversions, ranked (cost × likelihood) ÷ build cost
1. Agent-shell guard on real mode and the bare store (above).
2. Pre-push gate verdict: gate.sh already computes a write-tree; record it in runs/gate/verdicts.tsv; pre-push to main under CLAUDECODE refuses unless the tip's tree has an all-green full row (or --docs row when no crates/ or Cargo.* touched).
3. gate.sh lock (`mkdir target/.gate.lock` with pid): "another gate is running in this tree" (C185, AGENTS build order). FP none.
4. C155 workflow lint: `runs-on` naming self-hosted only inside the push-and-main expression; no `pull_request_target`.
5. C120/C79 arch rule: in daemon production source `Method::POST` once (token exchange, choke.rs:1068), methods GET/HEAD otherwise, URL literals only in provider.rs.
6. C154 commit-msg: a diff removing a test fn / check header needs `retired X; held by Y`, Y found by git grep. FP renames.
7. Breakers before push: pre-push runs `tools/<X>-breakers.sh` when the range touches X.
8. Close needs a saved review (C175): `Step: id` needs `roadmap/reviews/<id>-*.md` or a "No review:" line (53 of last 60 closes comply).
9. N-claim resolution in docs-check: cited `N<n>` resolves to a claim.
10. Only-shrinks counts: REVIEW-CHECKLIST rows (C182); brief cap for new briefs (C174) — five recent briefs already break 8,000 B (lanes-2b 8,235; lanes-design 8,526; desktop-design 10,505; hindsight 11,422; hindsight-4-design 35,007).
Runners-up: PreToolUse hook denying a chained `git push` (C171, FP ~0); needs-triage check; issue-label lint; road lists no closed issue.

## Contradictions
- Owner's auto-mode rule names `acq daemon reset-tripwire`: verb deleted in 3cfb8a82c.
- Brief cap: docs-check.sh:9-11 "No document has a byte budget" vs C174's 8,000 B; unchecked and broken.
- C120 "(POESESSID) is refused" vs C205 sending GGG's anonymous POESESSID back; C120 should say "a user's".
- Memory "owner grants store reads for fixtures" vs AGENTS "every acq an agent runs is in a mock world" (and C183: a project rule lives in the tree).
- live-run "would have no keychain" claim: no such check in acqd.
- C171 (a part committed after its own tests) vs AGENTS "every change keeps the gate green".

## Same instruction, several homes
C221 (AGENTS:112-117, process:15) · delegated decisions (C170, C179) · hooks (AGENTS Quality gate, commit-msg header, pre-push header, docs-check twice, settings.json, session-close §2, process:50-51 — SEVEN homes) · step close (C178, session-close §3, AGENTS:192) · gate on exit status (AGENTS:104, gate.sh:11-17, session-close §1) · build order (AGENTS:98, gate.sh artifacts header, session-close) · review counts (C176, cold-review) · live run (C189, live-run:15-24, AGENTS:190).

## Enforcers inventory (one line each)
docs-check 1–8 (road form; registry form/cap/citations; hashes; backticked identifiers; README tour+knobs; hooksPath note; doc paths; orphan goldens; stage list) · arch-check 5 (crate edges) and 7–18 (one test binary per crate, spawn through the harness, timers through the clock, one transport, mutant excludes match, one allocator…) · bothy check (entry shape, ≤160-byte headline, ≤6 clauses baseline-only-shrinks, Why+Pinned present, Pinned files exist) · commit-msg (Assisted-by under CLAUDECODE) · pre-push (Claude committer on main) · gate.sh (stages; artifacts; features; tree; NO lock against a second gate) · CI (cargo deny, suite, breakers after push, Windows, keyring, mutants weekly) · clippy.toml (serde_json remove/swap_remove) · no `[workspace.lints]`; unwrap_used denied per crate.
