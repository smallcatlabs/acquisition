# History and process evidence: what the test estate costs, and where the cost comes from

Read-only analysis of `smallcatlabs/acquisition` at `origin/main` = `07d3bb4d0` (2026-12-16). No cargo was run.
Scripts and raw outputs are in `/tmp/claude-0/s/785317677639/scratchpad/hist/` (the shared scratchpad's
top level was being overwritten by another agent, so everything of this arm lives in `hist/`).

| Script | What it does | Output |
|---|---|---|
| `hist/hclassify.py` | path → src / tests / fixtures / rulings / tools / records / build / examples | — |
| `hist/growth.py <step>` | line counts per category at every Nth first-parent commit (inline `#[cfg(test)]` tails counted as test) | `hist/growth.csv` |
| `hist/churn.py 1500` | per-commit diff over the last 1,500 first-parent commits, inline test modules split from src by line number | `hist/churn.jsonl` |
| `hist/analyze_churn.py` | churn shares, ratios, top modified test files, goldens | `hist/churn_out.txt` |
| `hist/steps.py` | whole-era numstat by week and by issue number | `hist/steps_out.txt`, `hist/recs.pkl` |
| `hist/refactors.py` | refactor-ish commits and their test cost | `hist/refactors_out.txt` |
| `hist/refs.py` | references to test fn names outside the defining code | stdout (below) |
| `hist/gatetimes.py` | timings mined from commit messages | stdout (below) |
| `hist/runs.tsv` | the last 800 GitHub Actions runs (REST) | — |

**Era.** The Rust work begins 2026-08-16 (`463a5438b`) under `spikes/rust-playground/`; the root swap is
`e7b813b89` (2026-10-12). Rust era = 5,098 commits in four months (Aug 249, Sep 697, Oct 1,461,
Nov 1,597, Dec 1–16 1,094), 21 merges, essentially linear.

**Prior art in the tree.** The owner has asked this question twice before, and the project measured it both
times: `roadmap/TEST-SHAPE.md` (2026-10-29, "some tests may pin minutiae and block a future rewrite"),
`audits/whole-review-2026-11/findings/tests.md` plus `reports/investigators/tests.md` (late Nov), and
`audits/meta-2026-11/` (method review). Those papers are cited where their numbers are reused; everything else
below was measured here.

---

## 1. Growth curves

`hist/growth.csv` (every 250th first-parent commit; "test" = files under `tests/`, `unit/`, `*tests.rs`, plus the tail of
a src file after its first `#[cfg(test)]`; fixtures = goldens/fixtures/proptest-regressions):

| date | src | inline test | tests/ files | fixtures | #[test] fns | (all test)/src |
|---|---:|---:|---:|---:|---:|---:|
| 2026-09-03 | 19,757 | 12,830 | 1,533 | 0 | 253 | 0.73 |
| 2026-09-12 | 22,989 | 27,584 | 7,625 | 406 | 390 | 1.55 |
| 2026-09-24 | 36,740 | 29,741 | 18,616 | 1,160 | 552 | 1.35 |
| 2026-10-12 (swap) | 47,355 | 30,821 | 37,177 | 1,209 | 780 | 1.46 |
| 2026-10-22 | 65,546 | 23,104 | 63,955 | 4,827 | 1,093 | 1.40 |
| 2026-10-31 | 76,638 | 16,241 | 97,418 | 5,856 | 1,422 | 1.56 |
| 2026-11-11 | 92,480 | 15,824 | 120,913 | 9,455 | 1,616 | 1.58 |
| 2026-11-24 | 100,858 | 17,313 | 132,779 | 12,866 | 1,720 | 1.62 |
| 2026-12-02 | 108,694 | 20,947 | 148,318 | 12,953 | 1,888 | 1.68 |
| 2026-12-09 | 118,207 | 22,635 | 164,779 | 13,811 | 2,047 | 1.70 |
| 2026-12-16 | 124,868 | 26,748 | 174,492 | 14,102 | 2,135 | 1.72 |

(Counts are physical lines including comments/doc comments; the owner's "≈145k vs ≈150k" uses some other
definition. The inline/tests split moves on 2026-10-30 when the store's and plan's inline modules moved to
`unit/tests/` — that is a move, not growth.)

**Reading.** The stock ratio inflected early — from 0.7 to ~1.5 in the second week of September — and has crept
up since (1.40 → 1.72). But the *marginal* ratio has turned sharply in the last three weeks:

| window | Δsrc | Δtest (all) | marginal test:src |
|---|---:|---:|---:|
| 10-12 → 11-03 | +29.4k | +58.8k | 2.0 (includes the t5 test rewrite) |
| 11-03 → 11-24 | +24.1k | +34.9k | 1.45 |
| 11-24 → 12-16 | +24.0k | +52.4k | **2.18** |

Biggest test growers 11-24 → 12-16 (net lines): `desktop/tests/window.rs` +3,431, `verbs/tests/daemon.rs` +2,633,
`mcp/tests/counted_tasks.rs` +1,676, `search/tests/kept.rs` +1,553, `daemon/tests/queue.rs` +1,458,
`verbs/tests/documents.rs` +1,322, `daemon/tests/dispatch.rs` +1,294, `plan/unit/tests/lib.rs` +1,284.

`#[test]` additions vs removals by ISO week (diff of `#[test]`/`#[tokio::test]` attribute lines, crates/):

| wk | 42 | 43 | 44 | 45 | 46 | 47 | 48 | 49 | 50 | 51 |
|---|---|---|---|---|---|---|---|---|---|---|
| added | 135 | 394 | 899 | 201 | 63 | 50 | 172 | 135 | 144 | 81 |
| removed | 3 | 144 | 643 | 24 | 18 | 11 | 9 | 5 | 57 | 10 |

(wk 43–44 removals are mostly moves.) Since mid-November the suite adds ~80–170 tests a week and removes ~5–60.

Per crate at HEAD (src vs test lines, test fns):

| crate | src | test | fixtures | fns | test/src |
|---|---:|---:|---:|---:|---:|
| search | 44,464 | 52,911 | 3,795 | 556 | 1.19 |
| **daemon** | 13,168 | **42,908** | 0 | 418 | **3.26** |
| cli | 22,748 | 38,930 | 9,505 | 370 | 1.71 |
| plan | 7,413 | 15,119 | 16 | 154 | 2.04 |
| store | 11,590 | 12,378 | 0 | 200 | 1.07 |
| verbs | 10,979 | 11,782 | 107 | 150 | 1.07 |
| mcp | 2,843 | 9,034 | 167 | 104 | 3.18 |
| client | 3,297 | 6,923 | 0 | 42 | 2.10 |
| window | 5,006 | 4,851 | 0 | 72 | 0.97 |
| desktop | 950 | 4,816 | 0 | 43 | 5.07 |

(The daemon's src count uses the first-`#[cfg(test)]` heuristic; `audits/simpler-daemon-2026-12` counts 13,573 by
the same rule, so it agrees.)

## 2. Change coupling (last 1,500 first-parent commits = 2026-11-24 … 12-16)

Churn share, added+deleted lines (`hist/churn_out.txt`):

| category | lines | share |
|---|---:|---:|
| records (roadmap/, audits/, search/, docs/, other *.md) | 351,718 | 63.9% |
| tests (incl. inline modules) | 92,510 | 16.8% |
| src | 76,872 | 14.0% |
| tools/CI/checks | 9,678 | 1.8% |
| fixtures/goldens | 9,258 | 1.7% |
| rulings (decisions/, AGENTS.md, TESTING-NOTES, REVIEW-CHECKLIST, GLOSSARY) | 1,233 | 0.2% |

Within code only: tests 51.8%, goldens/fixtures 5.2%, src 43.0%.

Commits touching src: 419 of 1,500 (28%). Of those, 363 (87%) also touch tests or fixtures.

| per src-touching commit | median | p75 | p90 |
|---|---:|---:|---:|
| (test+fixture lines)/(src lines) | 1.08 | 2.33 | 5.53 |
| code files touched | 5 | — | 17 |
| crates touched | 1 | — | 4 |

Aggregate ratio 1.13. The whole-review found 0.9 over its last 300 commits, so this is stable at ~1:1, not rising.
Weekly (whole era, numstat, inline tests counted as src so this understates tests) shows no trend either:
1.84, 1.50, 0.39, 1.00, 1.27, 0.85, 0.84, 0.88 for weeks 44–51.

Of src-touching commits, the share that also touch: any test 85%, a tests/ file 75%, an inline test module 47%,
a fixture 26%, a golden 20%, records 20%, rulings 16%, tools 10%.

**Add vs delete in tests** (300-commit buckets): adds 12.8k / 13.5k / 15.8k / 15.6k / 12.5k vs deletions
2.9k / 2.8k / 2.9k / 11.5k (the lanes-1 week) / 2.3k. Test churn is ~76% additions. Rewrites are the minority
and are concentrated:

Top test files by **deleted** lines (rewrite signature), last 1,500 commits:

| −del | +add | commits | file |
|---:|---:|---:|---|
| 1,986 | 2,745 | 22 | daemon/src/ratelimit/tests/spec.rs |
| 1,406 | 1,576 | 23 | daemon/src/ratelimit/choke.rs (inline tests) |
| 1,356 | 2,137 | 23 | daemon/src/daemon/tests/harness.rs |
| 1,081 | 2,375 | 23 | daemon/src/daemon/tests/dispatch.rs |
| 738 | 527 | 16 | daemon/src/rails.rs (inline) |
| 735 | 800 | 11 | daemon/src/daemon/tests/bearer.rs |
| 633 | 2,309 | 1 | mcp/tests/counted_tasks.rs |
| 584 | 2,042 | 21 | daemon/src/daemon/tests/queue.rs |
| 573 | 487 | 30 | daemon/src/daemon.rs (inline) |
| 557 | 609 | 14 | cli/tests/world.rs |
| 552 | 739 | 11 | daemon/src/daemon/tests/refresh.rs |
| 529 | 1,851 | 39 | verbs/tests/documents.rs |
| 501 | 389 | 7 | cli/tests/browser.rs |
| 438 | 3,869 | 16 | desktop/tests/window.rs |
| 359 | 210 | 10 | daemon/src/daemon/tests/rails.rs |

Ten of the fifteen are the daemon's rate-limit / rails / dispatch estate. Top by number of src-coupled modifying
commits: `verbs/tests/documents.rs` 39, `daemon/src/daemon.rs` 30, `cli/tests/web.rs` 27, `cli/tests/seat_faults.rs` 27,
`verbs/tests/daemon.rs` 24, then the daemon files above (full top 30 in `hist/churn_out.txt`).

Goldens most rewritten (commits, deleted lines): `mcp/tests/goldens/counted_tasks.txt` 29 / 241;
`search/tests/trade-translate.toml` 24 / 114; `cli/tests/goldens/web/search_pages.txt` 22 / 690;
`web/answer_ways.txt` 19 / 563; `web/moved_world.txt` 18; `web/saved_pages.txt` 16 / 570. 84 distinct fixture files,
488 fixture touches in 1,500 commits. Whole era: 1,148 golden-file touches; **28 commits touched ≥10 goldens at once**
(list in §3), six of them in the last ten days.

## 3. Refactor cost

167 refactor-ish commits touching code (subject matches refactor|move|rename|split|extract|rewrite|replace|reshape|
fold|retire|seam|…). Median 41 test lines vs 48 src lines; tests > src in 44% of them. The distribution is bimodal:

### Costly (test-heavy) design changes

1. **`4476d7509` lanes-1 (#509), the ladder through the choke point** — 2026-12-09. Design: a new closure "ladder" replaces four
   older stop mechanisms (the limiter's 429 hold, rails' block mark, closed routes, runs of failed answers). Cost in this one commit:
   1,759 src, 1,851 test lines (873 deleted) across 13 test files; the wire table's pacing oracle "written again from C216's words";
   seven `retired X; held by Y` lines, each naming its successor; `.cargo/mutants.toml` exclusions re-read and moved "with the limiter's
   lines". The whole lanes-1 series: 65 commits, 6,251 src, 6,503 test (2,181 deleted), 1,950 records, 2,033 tools lines.
2. **The t5 programme (#141), the daemon's tests moved onto the five-call door and the time seam** — 2026-10-31…11-01. A *test-only*
   redesign done because the daemon tests entered through internals (`roadmap/briefs/t5-design.md`: `shared.lock()` 139 times,
   `submit` 111, the choke point 79). ~112 commits matching t5/#141: src 310 lines, tests 18,460 changed (7,696 deleted),
   records 7,714. E.g. `771eb616e` (1,589 test, 0 src), `26e92b66e` (1,359 test, 0 src). This is the project already paying once to
   unpin a mechanism-coupled estate — and the same files are again the deletion hotspot a month later (§2).
3. **The transport seam (#160/#161)** — 2026-11-01…03. 66 commits: src 1,837, tests 5,897 (1,804 deleted), records 3,871.
   `c27557eaa` 111 src / 1,541 test; `05fcb1d97` 20 src / 1,115 test; `038651378` 71 src / 881 test.
4. **`886ab35be` facts v11 (#574)** — 2026-12-15. A store column; 36 src lines. 31 CLI goldens regenerated (342 golden lines), plus
   test downgrade fixtures (AS_V9/AS_V10), migration tests and "the literals that held facts 10" in store, search and verbs tests:
   ~500 test lines for 36 src. Mechanism: every answer prints a `basis` banner of ~14 version numbers
   (`facts v11 · derivation 12 · totals v6 …`), which appears 120 times in 37 golden files; any version bump of any table rewrites
   ~30 goldens. Same shape: `e58407893` (facts v10, 30 goldens), `520bfd1c6` (basis parts as one list, 30 goldens),
   `81864b140` (one number rule, 32 goldens).
5. **`1ee235137` web: "Stash tabs" and "Characters" replace "Refresh"** — 2026-11-18. 946 src, 1,361 test (485 deleted) in 7 files.
   The whole HTML page is the unit of test: per `audits/meta-2026-11/reports/technology.md`, 795 KB of the 1.05 MB of goldens are whole
   pages and a `web/` change touches a median of 10 files.

Also notable: `88949f60b` (renamed account keeps its facts file: 368 src, 529 test across 25 test files), `c942482c6` (#212 facts door:
412 src / 555 test).

### Cheap design changes (and why)

| commit | change | src | test |
|---|---|---:|---:|
| `f3e847930` | CLI `main.rs` split into command tree / dispatch / per-verb text (#203) | 8,070 | 2 |
| `6f03e67ef` | MCP `main.rs` split into tool table / args / telling (#203) | 4,865 | 2 |
| `e6ec4f37e` | search fragments the pages take move to `acquisition_search::words` | 3,492 | 0 |
| `db30d28ad` | pricing verbs move into acquisition-plan | 1,194 | 0 |
| `24052df03` | the one HTTP client moves into its own crate (#160) | 463 | 0 |
| `a2f674179` | client: the door as a machine and its driver | 1,984 | 151 |

What made these cheap: the frontends' tests drive the built binary/process and compare text through goldens, so an internal reshuffle
that keeps output identical touches no test. The transport extraction was cheap because the daemon's tests already went through a seam.

Strongest single datum against "the tests lock the design": `audits/simpler-daemon-2026-12/README.md`, P1 — changing a core daemon policy
(two sends in flight → one) failed **17 tests, all in the daemon crate**, 7 of them the gate's own and 9 asserting two-in-flight; no
pacing-table row, no CLI or MCP test failed. Against it: the hindsight paper estimates what exists only because the daemon is a separate
process at ~10k production + ~12k test lines — a design change there is expensive mainly by volume.

## 4. Step rhythm and review overhead

209 `Step:` close commits (first 2026-11-09). Issue tags are partial (1,444 subjects carry `#NNN`), so per-step overhead is measured weekly:

| ISO wk | commits | src-touching | no code at all | review commits | steps closed | commits/step | reviews/step | src lines/step | test+fixture lines/step |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 46 | 257 | 64 (25%) | 71% | 74 | 40 | 6.4 | 1.9 | 564 | 218 |
| 47 | 222 | 70 (32%) | 64% | 71 | 23 | 9.7 | 3.1 | 891 | 889 |
| 48 | 529 | 106 (20%) | 69% | 147 | 47 | 11.3 | 3.1 | 501 | 634 |
| 49 | 334 | 100 (30%) | 63% | 65 | 32 | 10.4 | 2.0 | 620 | 526 |
| 50 | 530 | 180 (34%) | 63% | 132 | 45 | 11.8 | 2.9 | 929 | 785 |
| 51 (to Wed) | 253 | 80 (32%) | 60% | 48 | 22 | 11.5 | 2.2 | 597 | 526 |

(Weeks 42–45, before steps: no-code share 50%, 52%, 61%, 60%.)

Review commits by kind (subject classified): first reviews / reviews of a fix round / of a second-or-later fix round —
wk44 57/16/32, wk45 44/8/11, wk46 58/13/3, wk47 54/12/5, wk48 126/18/3, wk49 49/12/4, wk50 88/30/14, wk51 35/11/2.

Issues with ≥5 commits: median 7–9 commits each, ~1 review, ~3–4 that touch code; review commits are ~17–18% of an issue's
commits in Nov–Dec. Largest: #528 52 commits (16 reviews, 18 product), #202 50, #293 44, #479 42, #509 35 (18 fix commits), #578 33.

**Reading.** Commits per step rose from ~6 to ~11 and has been flat since week 48; reviews per step ~2–3, flat. Code lines delivered
per step are flat (~500–900 src). So the per-step overhead grew in November and plateaued; it is not still rising. 60–70% of all
commits touch no code; records are 64% of all line churn. The meta audit's conclusion (`audits/meta-2026-11/README.md`) is that the
weekly slowdown was mostly the owner's available hours (agent-hours 78 → 14/week), and that review rounds tend to *grow* what they
review (four concepts grew through rounds and were later cut, none by a builder).

## 5. Process coupling beyond tests

**References to test names** (`hist/refs.py`; 2,117 distinct test fn names at HEAD):

| where | references |
|---|---:|
| audits/ (records) | 1,785 |
| roadmap/ (records) | 614 |
| other `.rs` occurrences beyond the definition | 129 |
| decisions/*.md (*Pinned:* and text) | 115 |
| REVIEW-CHECKLIST.md | 32 |
| AGENTS.md | 12 |
| .github/ | 4 |
| TESTING-NOTES.md | 1 |

1,070 of 2,117 test names are named somewhere outside their code; 168 references sit in live, checked documents.
**695 of 2,117 test names (33%) begin with a ruling id** (`c161_…`), and test code mentions a C-id 2,522 times
(6,548 across all crate code, in 449 files). `.cargo/mutants.toml` holds line-anchored exclusions.

**What breaks when a test is renamed, moved, merged or deleted:**
- `tools/bothy.py check`, rule 7: every ticked name in a ruling's or invariant's *Pinned:* must exist, in a file that *Pinned:* names
  (≤3 files). A rename or a move to another file fails the gate until the ruling text is edited. Retired entries: "each file it names
  exists and cites its id" — moving the holder means moving the citation.
- `tools/docs-check.sh` §3 "stale identifiers": every backticked identifier in AGENTS.md, README, GLOSSARY, REVIEW-CHECKLIST and the
  skills must occur in crates/tools/skills code. A rename of any of the 44 names there fails the gate. docs-check also keeps
  "the uncited ids" (per bothy's docstring), and §7 refuses an orphan golden.
- `tools/arch-check.sh` check 16 (C200): an excluded mutant whose line moved or whose code changed fails the gate — any edit above an
  excluded line in the limiter or ladder trips it ("any edit above it brings it back", `5218a364c`).
- C154 (process): retiring a test or a check requires a commit line `retired X; held by Y` naming a holder running in the gate; "a worker
  that cannot name Y keeps X". C153: a step's close lists what it retired beside what it pinned. C182: a rule is added only where no
  structure holds the fault — i.e. every fault becomes a test, check or type.

**Is retirement a ratchet?** C154 was written 2026-10-29. Since then: 758 `retired …; held by …` lines in 172 commits (189 in Oct, 308
Nov, 261 Dec). Test *files*: 67 added, 3 deleted (goldens 47 added, 5 deleted). `#[test]` attributes: ~80–170 added and ~5–60 removed
per week since wk 45. Most retirement lines retire an assertion, a case or a test *into* a table or another test, not net capacity. The
procedure is asymmetric by construction: adding a test needs nothing; removing one needs a named successor, a commit line, and edits to
any ruling/doc that names it. The whole-review said it plainly: "Deletion alone will never shrink this" (407 retirement lines then, one
deleted file).

**Rulings and checks:**

| date | max C-id | decisions/ bytes | arch-check lines | arch breaker cases | docs-check lines | bothy.py lines | breaker scripts | AGENTS.md bytes |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 10-20 | ~123 | 71.7k | 317 | 57 | 350 | 553 | 5 | 13,815 |
| 11-01 | ~157 | 102.7k | 734 | 99 | 402 | 560 | 8 | 16,268 |
| 11-15 | ~186 | ~134k | 1,091 | 140 | 430 | 834 | 9 | 20,354 |
| 11-25 | ~195–208 | ~132k | 1,183 | 148 | 426 | 835 | 10 | 20,802 |
| 12-05 | ~214 | 144.9k | 1,337 | 196 | 448 | 1,023 | 10 | 22,612 |
| 12-16 | 234 | 164.8k | 1,362 | 206 | 437 | 1,023 | 10 | 23,937 |

`bothy list`: 177 live decisions, 56 retired, 60 "not doing" lines. Rulings are added at ~10/week (C208 on 11-28 → C234 on 12-16).
The retire census (`audits/retire-2026-11/README.md`) retired 45 entries in three batches and found mechanism clauses smaller than feared;
the registry's bytes went down then and are back above where they started (145k → 125k → 165k). arch-check has 18 numbered checks
(some retired); breaker cases: arch 206, docs 63, gate 32, hooks 14, trade 9 (plus non-`run_case` scripts).

## 6. Gate and CI timeline

| when | source | measure |
|---|---|---|
| 10-19 | `roadmap/STATE-2026-10-19.md` | 937 tests, 235 s wall across 84 test binaries |
| 10-26 | `roadmap/STATE-2026-10-26.md` | gate 37 s warm, ~55 s after a leaf edit, 163 s after a store edit, 220 s cold |
| 10-29 | `roadmap/TEST-SHAPE.md` | 1,391 tests in 26 s wall (237 test-s; 1,059 under 0.1 s); gate unedited 61 s; **after one store touch 247 s (test stage 108 s, mostly compile; 607 CPU-s of compile, 433 of them test units)**; Linux CI 7–10 min; Windows CI 9–34 min |
| 10-30…11-01 | t4 (#140) close, `roadmap/LEDGER.md` | inline test modules out of store/plan `src/`; full gate after one store touch 145.85 s → 61 s |
| 11-01 | commit bodies (`hist/gatetimes.py`) | 1,383–1,417 tests; nextest 22–24 s; test stage 22–45 s |
| late Nov | `audits/whole-review-2026-11/reports/ci-tools-security.md`, `…/tests.md` | local gate median 65 s, p90 110 s (228 runs); test stage median 39 s; Linux CI ~12 min, **critical path the breakers job (~11 min; arch-check-breakers 439 s, 147 cases)** vs gate job ~4 min |
| 12-03…12-16 | GitHub REST, `hist/runs.tsv` (800 runs) | Linux gate workflow median **20–22 min** (w49 21.7, w50 20.2, w51 22.5); Windows 17–18 min |

Job breakdown of 12 recent successful Linux runs (seconds):

| run | gate job | build step | test step | breakers job | arch-check-breakers step |
|---|---:|---:|---:|---:|---:|
| 49898810091 | 330 | 50 | 233 | **1,340** | **1,088** |
| 49689850493 | 336 | 46 | 216 | 1,293 | 1,052 |
| 49379838494 | 288 | 46 | 195 | 1,298 | 957 |
| 49082896159 | 291 | 57 | 188 | 1,203 | 1,008 |
| 48982782671 | 288 | 54 | 189 | 1,175 | 934 |
| 48352512155 | 276 | 54 | 170 | 1,147 | 914 |
| 47271410586 | 657 | 94 | 452 | 1,378 | 1,018 |
| 47077736956 | 564 | 85 | 386 | 1,552 | 1,134 |

**CI wall time is set by the breakers job — tests of the governance checks — not by the product tests.** arch-check-breakers went from
147 cases / 439 s (late Nov) to 206 cases / ~1,000 s (now): +40% cases, +130% time (each case runs a grown arch-check with
`cargo metadata`). The product test step is 3–4 min, ~15–20% of the wall. Also: of Linux gate runs in the window, 133 succeeded,
133 were cancelled (superseded by a newer push), 19 failed — pushes outpace CI, so about half of pushes never get their own verdict.
The local gate's verdict log (`runs/gate/verdicts.tsv`) is gitignored and absent from this clone; no local timing after late Nov is in
the history (the commit bodies stop quoting test-stage times after ~11-03). The meta audit measured 36.6 h of agent wall time in
`cargo nextest` over six weeks (Oct–Nov).

## 7. Mutation testing

`.cargo/mutants.toml` mutates 8 files: `ratelimit.rs`, `ratelimit/*.rs`, `transport/src/lib.rs`, `rails.rs`, `ladder.rs`,
`daemon/kinds.rs`, `provider.rs`, `auth.rs` — invariants 1–5 only, judged by the daemon's and transport's tests. ~7% of source
(whole-review's estimate). Weekly workflow, six shards, "a run is hours".

Results on record:
- 10-29 (`5327d8ef0`): first run, 46 alive; 2 caught by other crates' tests; pinned or listed.
- 11-01 (`e24dabc9d`, t5 close): 407/416 mutants paired against the pre-t5 baseline, 18 missed in both, 12 listed; 48 moved from caught
  to *timeout* after the rewrite.
- 11-24 (`5218a364c`): 7 missed, caught or out of scope; check 16 created because line-anchored exclusions drift.
- 12-15 (`f171befb9`, #571): run 49646825037 — **809 mutants: 493 caught, 135 unviable, 181 timeouts, 0 missed.** 22 had been missed on
  12-14 and 3 on 12-07 after lanes-1. 181 timeouts = 27% of the 674 viable mutants, and timeouts **count as caught** (open issue #391).
- Scope history: invariants 1–2 from 10-29; 3–5 added 11-10 (#218).

The whole-review proposed reading the mutants output as a kill matrix ("which daemon tests no mutant needs"); no commit shows it was
done. So there is no evidence yet, either way, on which of the daemon's 418 tests earn their keep. The 27% timeout share means a quarter of
the "caught" verdicts are a hang, not an assertion.

---

## Findings

1. **The suite's run time is not the bottleneck; the governance checks' self-tests are.** CI wall ≈ 20–22 min, of which the product test
   step is 3–4 min and arch-check-breakers alone 15–19 min. Locally, prior measurements say the edit→green time is compile-dominated
   (one store touch: 247 s → 61 s after t4; nextest itself ~23–40 s).
2. **The test stock is accelerating relative to source**: stock ratio 1.40 → 1.72 since the swap; the marginal ratio in the last three weeks
   is 2.2 test lines per src line (it was 1.45 in the three weeks before). ~100+ tests/week added, ~5–60 removed.
3. **Per change, coupling is ~1:1 and stable** (median 1.08, aggregate 1.13; 0.9 in late Nov) with a fat tail (p90 5.5). 87% of src
   commits touch tests. A typical change: 5 code files, 1 crate.
4. **Design lock is concentrated, not general.** Test rewrites (deletions) are ~24% of test churn and ten of the top fifteen files by
   deletion are the daemon's rate-limit/rails/dispatch estate — 3.3× its source in tests, already rewritten once (t5, 18k test lines for
   310 src lines) and again in lanes-1 (6.5k). Frontend/internal reshuffles are nearly free (8k-line splits with 2 test lines) because
   those tests are black-box. A core daemon policy change broke 17 tests, all local.
5. **Goldens lock incidental detail**: a ~14-version `basis` banner in 37 goldens means a schema bump rewrites ~30 goldens (`886ab35be`:
   36 src lines → ~500 test lines); 28 commits touched ≥10 goldens; 76% of golden bytes are whole HTML pages.
6. **The strongest lock is the process web around tests, not the tests**: 33% of test names embed a ruling id; rulings, AGENTS.md,
   REVIEW-CHECKLIST name 159 tests that gate checks verify by name and file; mutants exclusions are line-anchored and gate-checked;
   retiring needs a named successor (C154) while adding needs nothing — 67 test files added vs 3 deleted since C154.
7. **Process volume dwarfs test volume**: 60–70% of commits touch no code; records are 64% of line churn vs 18.5% tests+goldens;
   ~11 commits and 2–3 cold reviews per step (rose from ~6 in Nov, flat since); rulings +10/week; registry bytes regrew past their
   pre-census size.
8. **Mutation evidence is narrow and soft**: 8 files, 0 missed, but 27% of viable mutants "caught" by timeout; no kill matrix, so no
   evidence-based retirement of daemon tests has been possible.

Estimates and caveats: line counts are physical lines and use a first-`#[cfg(test)]` heuristic for inline tests; the refactor and step
classifications are by subject-line keyword; per-week step overhead divides weekly totals by closes, not per-step attribution;
"t5"/"#141" matching may include a few unrelated commits; CI history before 12-03 comes from the project's own papers, not the API.
