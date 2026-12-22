This review was made by a model of the author's family (a Claude model, Opus 5.5); no outside reviewer is installed on this machine (C177).

- **ee9ac2f1b** (issue #592, choice A): the done-when mostly holds. The breakers job now runs its eight suites on a push or pull request that touches `tools/`, `.githooks/`, `.github/` or `.cargo/mutants.toml`, on the weekly schedule and on `workflow_dispatch`, and AGENTS.md says so. One gap breaks the stated property "they run when what they test changes": a push that touches a tool loses its breaker run when the next push cancels it (finding 1). That the gate is green is the author's claim and is not verified.

## Findings

1. **P2. `.github/workflows/gate-linux.yml:213` (`BEFORE: ... || github.event.before`), with the workflow-level `concurrency: cancel-in-progress: true` at lines 25–27. Shape 2.** The scope step diffs against the head of the previous push, but that push's run may never have finished. Concrete case: push A to `main` changes `tools/arch-check.sh`, so its breakers start (about 20 minutes). Push B changes only `crates/` and arrives within that window. B's run cancels A's whole run, breakers job included, because both share the group `Gate (Linux)-push-refs/heads/main`. B then diffs A..B, sees no watched path and skips. The tool change in A never gets a CI breaker run until Monday, and both pushes leave CI green.
   - **Who meets it:** the owner, in ordinary use. The audit counts 133 of 285 recent Linux runs as cancelled by a newer push (`audits/test-cost-2026-12/reports/history.md` §6), and C171 sessions push to `main` in quick series.
   - **Mitigation and limit:** AGENTS.md's rule that a change to a check runs its breaker before the push covers this, but only by discipline. The issue's accepted cost is rot from a push that touches *no* tool. This case is different: the tool push itself goes unchecked.
   - **Rule a fix must hold:** the diff base is the last commit where the breakers job completed on that ref, not the previous push's head. One way: ask the API for the `head_sha` of the last breakers run on the ref that was not cancelled, and fall back to `run=true` when it cannot be found. Making the breakers job immune to cancellation is not enough, because GitHub's concurrency keeps only one pending run and replaces the older one. Pull requests are not affected: they diff `base.sha` against the merge commit, which covers the whole pull request every time.
   - **Verified by:** reading only; GitHub's cancellation behaviour was not run.

2. **P3. `.github/workflows/gate-linux.yml:217` (`git diff --name-only "$BEFORE" HEAD --`). Shape 2.** The diff detects renames by default, so moving a file *out* of a watched path lists only its new name. A push that does `git mv tools/x.sh crates/x.sh` prints `crates/x.sh` alone and answers `run=false`. Moving a file out of `tools/` is exactly what can break a breaker (a script that sources it, a path a check names). Separately, `core.quotePath` quotes non-ASCII names, so a new `tools/é.sh` prints as `"tools/\303\251.sh"` and fails the `^(tools|...)/` anchor, also `run=false`.
   - **Who meets it:** a hand-made rename or an unusual file name; rare.
   - **Rule a fix must hold:** list the paths unquoted and without rename pairing, for example `git -c core.quotePath=false diff --name-only --no-renames "$BEFORE" HEAD --`. `--no-renames` lists both the deleted and the added path.
   - **Verified by:** running the step's script under `bash -e` in a throwaway repository: product-only push → false; rename out of `tools/` → false; non-ASCII tool → false; zero sha → true; empty `BEFORE` → true; unknown sha → true; `schedule` → true; `.cargo/mutants.toml` → true; empty commit → false.

3. **P3, words. `.github/workflows/gate-linux.yml:185–187`. Shape 1.** The comment says every red run on record was "a breaker's or a tool's own rot, never a product change". The audit says those rots were *caused* by product changes: `constraints.md` §C2 lists three arch cases whose anchored lines the ladder moved (48369784076) and a choke-point anchor (#403), and its chain (1) reads "a product change moves the line → breakers red on main". The issue's own words are "None caught a product change", meaning none caught a product fault. As written, the sentence can be read as the opposite of the evidence, and it understates what the weekly delay costs (see "Cases the brief accepts" below).
   - **Rule:** say "never caught a fault in the product; each was a breaker's anchor moved by a product change, or a tool's own rot". The commit message carries the same sentence.

4. **P3, words. `.github/workflows/gate-linux.yml:204–206`.** The comment puts "a forced push" in the class whose earlier head "the clone cannot diff against", so the breakers always run. That holds on a hosted runner, where the overwritten head is unreachable and so not fetched. On a self-hosted runner, `actions/checkout` reuses the workspace's `.git`, and the old object can survive there. The diff then succeeds and is scoped like any other push. The outcome is still a correct diff of the two trees, so this is a claim slightly wider than its mechanism, not a wrong answer. In practice the self-hosted runner takes only `main`, where force pushes are refused.
   - **Rule:** say "a new branch, or an earlier head the clone does not hold", or drop "a forced push".

5. **P3. `AGENTS.md:234–236`. Shape 3, words.** "CI runs most of them weekly, and after a push that touches a check or a tool, a hook or a workflow" leaves out pull requests and `.cargo/mutants.toml`, both of which the step watches. The reader is the session deciding whether CI will run its breaker, so the omission is harmless. Every other sentence that states when CI runs the breakers still reads true: the script headers say only "CI runs it beside the gate" or "in the gate workflow's breakers job", and `roadmap/TEST-SHAPE.md:34` is a dated record. Nothing in `decisions/ci.md` states the old behaviour.

## Cases the brief accepts

- **Rot from a push that touches no watched path shows at the weekly run.** The issue states this cost, and the commit message and workflow comment repeat it. The stated cost reads as if it were confined to tool-internal rot. It is in fact the *main* source of recorded breaker failures, and the subjects outside the watched paths are concrete:
  - `arch-check-breakers.sh`: exact-once anchors in product source and manifests. Examples: `use acquisition_transport::{Answer, Prepared, Transport};` in `crates/acquisition-daemon/src/ratelimit/choke.rs`, `&["profile", "league"]` in `crates/acquisition-daemon/src/daemon/routes.rs`, `"crates/acquisition-plan",` in the root `Cargo.toml`, `autotests = false` and other `crates/*/Cargo.toml` lines, and `kinds.rs`, `auth.rs`, `daemon.rs`. This is where every recorded red run on `main` came from.
  - `docs-check-breakers.sh`: anchors in `AGENTS.md` (`## Principles`, the stage-list sentence), `decisions/plans.md` (`## Not doing`, `## Retired`) and `.claude/skills/seat/SKILL.md` (`tests/seat_faults.rs` and `` `seat-mcp.py` ``, each exactly once). It also relies on `search/README.md`, `roadmap/README.md`, `GLOSSARY.md`, `REVIEW-CHECKLIST.md`, `deny.toml`, `crates/acquisition-cli/tests/goldens/seat_faults/` and `crates/acquisition-daemon/src/`.
  - `gate-breakers.sh`: one `rustix` pin in `crates/acquisition-cli/Cargo.toml` and a `rustix 1.x` entry in `Cargo.lock`, so a Dependabot bump can rot it. It also needs `crates/acquisition-protocol/src/lib.rs` to open with `//! `, and uses `GLOSSARY.md`.
  - `trade-check-breakers.sh`: `search/pseudo-stats/data/search-sheet.csv` and `crates/acquisition-search/reference/*.toml`.
  - `preflight-breakers.sh`: its dirty-file list case requires `.claude/skills/live-run`, `RUN-LEDGER.md`, `AGENTS.md`, `decisions`, `crates`, `Cargo.toml` and `Cargo.lock` to exist.
  - Only `bothy-`, `githooks-` and `mutants-compare-breakers.sh` have subjects wholly inside the watched paths.

  So the stated cost is right in kind but narrower than written. Most rot will now arrive unseen and surface at the Monday run, or on the next unrelated tool push, which then goes red for a fault it did not cause. That misattribution is the cost worth adding to the comment. Watching `Cargo.toml`, `**/Cargo.toml` and `Cargo.lock` would cover the manifest and Dependabot anchors at modest cost. The owner may decline.
- **A pull request's diff can include base-branch changes since `base.sha`.** Over-inclusion only: it errs toward running, so it is not a finding.
- **A rebase of a branch whose tool change already ran breakers.** The new product base is not re-tested. This is the same accepted class as the first case.

## What I did not check

- Any run on GitHub: the conditions' evaluation, the job's conclusion when every breaker step is skipped (I read it as success, so a required check stays green), and the actual pull-request payload's `base.sha`. Reading only.
- The commit's "fifteen staged pushes" and "Gate: --docs green": the author's claims, not verified.
- The full text of the eight breaker scripts. I read each header and grepped their anchors and paths, not every case. The anchor list above is examples, not a census.

## Nitpicks

- Findings 2, 4 and 5. Finding 3 is words, but it frames the cost the owner accepted, so I would fix it.
- The scope step is untested shell that lives in a workflow. If it grows (for example, finding 1's API lookup), move it to a script under `tools/` with a small breaker of its own. That would follow "structure over discipline", but it is not owed now.

## About the brief and the prompt

- The issue states no explicit done-when, so I judged against choice A's text.
- The review prompt's "do not run anything" sits beside this task's permission to exercise the script in scratch. The scratch runs were what found finding 2, so I would keep that allowance for workflow rounds.
