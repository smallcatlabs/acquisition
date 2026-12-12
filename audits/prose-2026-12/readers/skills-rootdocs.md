# Reader 3 (Opus): skills and root docs — condensed hand-back, 2026-12-11

Category boundaries are the reader's judgment; byte sums are exact (its scripts: scratchpad/skills/classify.py, rc_sample.py).

## Side findings
- `~/.claude/settings.json:106` auto-mode rule blocks `acq daemon reset-tripwire` "per live-run skill"; the verb is gone (C218, #512). Stale rule in the OWNER's user settings — relay, do not edit.
- AGENTS.md drops `crates/` from 18 backticked paths (11 more in skills/TESTING-NOTES/checklist). docs-check check 3 matches paths by tail, so it passes; a cold Read of the path fails.
- docs-check check 3 matches identifiers as substrings (`grep -qF`, docs-check.sh:274): REVIEW-CHECKLIST:91 names `body_string`, renamed `body_strings`, still passes.

## Skills, 57,377 B — byte shares
| Skill | Bytes | SCRIPTED | SCRIPTABLE | JUDGMENT | TRAP | RESTATE | OWNER |
|---|---|---|---|---|---|---|---|
| live-run | 16,307 | 5 | 21 | 13 | 23 | 29 | 4 |
| seat | 13,423 | 12 | 28 | 29 | 13 | 7 | 4 |
| site-sitting | 11,925 | 8 | 2 | 16 | 33 | 23 | 11 |
| session-close | 4,246 | 4 | 18 | 17 | 11 | 40 | - |
| cold-review | 4,014 | - | 44 | 26 | 7 | 11 | - |
| research-track | 3,163 | - | 9 | 37 | 34 | 8 | - |
| mock-session | 4,299 | 21 | 63 | - | - | 9 | - |
| All | 57,377 | 8 | 23 | 19 | 20 | 20 | 4 |

~31% is or could be a script; 20% restates another home.

## The biggest scriptable block: the mock world
Four hand-kept copies of one isolation list, which disagree:
- `crates/acquisition-client/tests/harness/mod.rs` `isolation()` (l.169): removes EVERY `ACQ_*` by prefix, sets 11 knobs.
- mock-session skill l.21: unsets 3, exports 4.
- `seat.py` `DROPPED` (l.67): drops 4.
- `tools/preflight.sh` `refuse_leftovers` (l.150): refuses 5, unsets 4.
Source reads 30 distinct `ACQ_*` knobs. A mock-session shell passes through a leftover `ACQ_JOURNAL=0`, `ACQ_NO_SPAWN`, `ACQ_MOCK_DEGRADED_HEAD`.
Proposed `tools/mock-world` (best as an example binary that `#[path]`-includes the harness so there is one list): input WORLD, `--seeded | --login USER… | --no-daemon | stop`; writes `WORLD/env.sh` (unset all ACQ_* by prefix; ACQ_PROVIDER=mock, ACQ_NO_KEYRING=1, store+log dirs; target/debug on PATH); refuses a world under the real data dir, a too-long socket path, a missing acq/acqd sibling, a daemon already up; verifies via `acq daemon status`.

## live-run rails: who holds them
- Daemon/client itself: no real-mode spawn without a terminal (`client.rs:1181`); `ACQ_GGG` refused; ceiling counts every method; first 429/block meets the ceiling (C218); closures/ladder survive restart; 60 s deadline; journal always on; mock-only kinds refused in real mode.
- Drivers (tracer-rung.sh, bucket-probe.py, persist-check.sh via preflight.sh): leftover env, dirty tree, running daemon, queue on disk, build+sign, ceiling, journal judged, provenance.
- Reader's discipline alone: the BY-HAND first contact (unset knobs, stop daemon, jobs --all, ACQ_MAX_SENDS=3, read journal for HEAD hits = 0), runs/ vs RUN-LEDGER, league-name check, "never hand him a driver for a refresh", ledger row.
Top conversions: `tools/first-contact.sh` from preflight's functions; a preflight assertion that no runs/20* bundle is newer than the ledger's last row; cut "The rails" (1,854 B restating README Knobs + rails.rs) to a pointer.

## Other skills' top conversions
- seat: `seat.py serve-web|serve-desktop` + teardown (page-door setup is 1,443 B by hand); `setup --bins` refusing a too-long socket path; `doors_test.py` is run by NO gate stage or CI job.
- site-sitting: richest trap list (rows.json folder, ~148-id "too complex", bodies lost after ~15 searches). Delete l.168–199 (2,087 B restating tool internals); composer refuses a weighted group over 20 ids.
- session-close: 40% restates C153/C154/C178/C180/C171/hooks. `tools/road.py close <step> <issues…>`; commit-msg checks the `Step:` trailer.
- cold-review: 44% scriptable → `tools/cold-review.sh <step> <sha|range> [--brief P|--issue N]` (pick prompt, close stdin, save name, print the count against C176).
- research-track: mostly judgment/trap; a commit helper adding only the track dir.

## Root docs — verdicts
| Doc | Bytes | Verdict |
|---|---|---|
| TESTING-NOTES | 12,474 | ~63% describes the harnesses. Shrink to ~4 KB (Purpose, "Looks like coverage", "Three kinds of cannot"); oracle table → daemon/tests/harness.rs module doc. Counter: the table is the one whole oracle↔N-claim map. |
| GLOSSARY | 9,571 | ~25 of 55 entries name a code type. Keep the ~30 process nouns; code nouns → doc comment on the type (Lane, World, Transport, Realm, ConnectOptions, Rails, Facet, Route, Scope, Basis, Closure). Counter: homonyms (door ×6, route ×3, sitting ×3) span types. |
| REVIEW-CHECKLIST | 26,726 | NOT orphaned: REVIEW-PROMPT.md:18 sends every Codex reviewer to its area rows. Sample of 15 (seed 20261211): 11 holders exist and plausibly hold (2 drifted names), 3 discipline-only, 1 partly stale. Shrink to bold shape names (~5 KB) folded into REVIEW-PROMPT. First file to delete, least risk. |
| SURFACES | 10,655 | Keep (the register C79 names; read by 10 tools). |
| CONTRIBUTING/SECURITY | 3,451 | Keep (outside readers; GitHub UI). |
| HISTORY | 7,585 | Keep; slices predate close commits so `git log --grep '^Step:'` cannot rebuild it. |
| TEMPLATE, REVIEW-PROMPT, BRIEF-REVIEW-PROMPT | 12,475 | Keep; the prompts are already executable (codex exec input). |
| network-ground-truth | 80,128 | Keep as LOOKUP: 44 of 62 N ids cited from crates/tools (16/25 sampled). 5 sampled ids cited nowhere (N14, N17, N22, N32, N59). |
| trade-ground-truth | 60,900 | Keep: 43 of 53 T ids cited from code. |
| CLI/MCP-REFERENCE | 119,603 | Generated (goldens cli_reference.rs, mcp_reference.rs). Keep tracked: agents grep the reference in 85/37 transcripts vs `--help` in 28; `no_ids.rs` reads both; Codex's read-only sandbox needs them. Cost: 52+27 commits touched them since 11-11. |

docs-check.sh's checks: (1) road form; (2) registry form, cap 18, cited ids exist; (2b) cited hashes/paths existed; (3) backticked identifiers exist in code (substring / tail match); (4) README tour+knob form; (5) hooksPath note; (6) backticked doc paths exist; (7) every golden named by a `golden(` call; (8) AGENTS gate stage list equals gate.sh's.

## Twelve sentences nothing executable can carry (~1 KB of ~70 KB read)
1. A stop ends the run, and is evidence to read, never a retry prompt. (live-run)
2. Never hand him a driver for a refresh. (live-run)
3. hits > 0 means something else is using this account: stop and find it. (live-run)
4. …recorded if a run ever meets it and never provoked. (live-run)
5. It says nothing of what you expect to be found. (seat prompt)
6. Never continue the first: it has learned the tool. (seat)
7. A search that finds nothing proves nothing until the same search, with one row changed, finds something. (site-sitting)
8. Agreement after the rows were fitted to the items is a fit; the next round's searches are the test. (site-sitting)
9. Add no account of your own to the prompt: your reading would become the reviewer's. (cold-review)
10. A small gap in a promise an agent relies on is closed, not caveated. (cold-review)
11. A byte budget in a runner's prompt is filled to the byte, by every model, and the cuts vanish. (research-track)
12. What else here reads as a check but cannot fail? / the live runs are the un-gameable half and stay human-run. (TESTING-NOTES)
