This review was made by a model of the author's family (a Claude model, Opus 5.5); no outside reviewer is installed on this machine (C177).

- **ee9ac2f1b^..12f9de354** (issue #592, choice A, fix round for `roadmap/reviews/breakers-592-ee9ac2f1.md`): the fix round's done-when holds for all five findings. Finding 1 is closed by structure: the breakers are now their own workflow with no concurrency group, so no later push can cancel their run. Finding 2 is closed by the same rule: GitHub's path filter replaces the hand-written diff. One caveat: whether that filter counts the *old* path of a rename is not something I can verify offline. Finding 3 was rewritten, and the new sentence is still slightly wider than the audit (finding 3 below). Finding 4 went away with the step. Finding 5 is fixed by pointing at the workflow's own list. The review's offer on manifests was taken. The round opens one new gap: moving the breakers out of "Gate (Linux)" takes their result out of the only CI read the process makes (finding 1). That the gate is green is the author's claim and is not verified.

## Findings

1. **P2. `roadmap/briefs/TEMPLATE.md:24–28`. Shapes 3 and 7.** The brief template's CI read is "each gate's run on `main`", meaning `gh run list --branch main --workflow "Gate (Linux)" --limit 1` and the same for Windows. A red breaker run used to turn "Gate (Linux)" red, so this read caught it. Now it lands in a workflow named "Breakers" that nothing in the process reads.
   - **Concrete reading:** on Monday the scheduled `breakers.yml` run fails on a case whose anchor a product push moved. That is the one failure the new header promises "shows red on Monday". The next brief's writer runs the template's two commands, sees both gates green, and records CI as green.
   - **Who notices instead:** the red is seen only by whoever opens the Actions tab, by the owner if GitHub's failed-schedule email reaches him, or by the next session that touches a tool and runs the suite locally. That last session then meets a red it did not cause, which is the misattribution the first review warned of.
   - **Who meets it:** every brief writer, at every brief, whenever the weekly run is red. The audit says stale anchors are every recorded failure, so that will happen.
   - **Rule a fix must hold:** the template's CI read names the Breakers workflow beside the two gates, and so does anything else that reads CI as "the gates". A read across workflows on `main` also works. Either way, a red Breakers run on `main` reaches the brief.
   - **Not counted:** `roadmap/briefs/one-wait.md:113` ("every script the `breakers` job of `.github/workflows/gate-linux.yml` lists") is a closed step's brief (`62a29aae6`). It is a record, not a finding.
   - **Verified by:** `git grep` at 12f9de354 for `gh run`, `--workflow`, "Gate (Linux)" and `breakers.yml` across `.claude/`, `decisions/`, `tools/`, `AGENTS.md`, `roadmap/README.md` and the template. Nothing reads a Breakers run.

2. **P3. `.github/workflows/breakers.yml:10–12` and `:26–43`. Shape 1.** The header says the breakers run "on a push or a pull request that touches" a watched path. GitHub's path filter makes three exceptions. I remember these from the workflow-syntax docs, `on.<push|pull_request>.paths`, but did not re-read them here.
   - **Tags:** "Path filters are not evaluated for pushes of tags", and `push:` has no `branches:` key, so every tag push (a release tag, a `t5-round6-after`-style marker) runs all eight suites on a hosted runner.
   - **Large diffs:** "Diffs are limited to 300 files". When the watched files are not among the first 300 the filter returns, the workflow does not run. So a push of more than 300 changed files can skip the breakers even if it touches `tools/`.
   - **Very long or slow diffs:** a push of more than 1,000 commits, or one whose diff times out, always runs.
   - **Cost and who meets it:** the tag case costs hosted minutes only, and the old step answered `run=true` for a new tag too, so it is no regression. The 300-file case is the one real hole, and the removed shell step did not have it. It needs a push changing more than 300 files, such as a long branch landed in one push or a mass rename. That is rare here.
   - **Rule:** either say in the header that the filter is GitHub's, with its limits, or accept the 300-file hole as a stated cost. No code change is owed.

3. **P3, words. `.github/workflows/breakers.yml:15–16` and the commit message. Shape 1.** "Every red run of them on record was a case's own anchor gone stale under a product change" is still a little wider than `audits/test-cost-2026-12/reports/constraints.md` §C2 supports.
   - **Two of the three recorded red CI episodes fit:** 48369784076 / `8feb12780`, anchors the ladder moved, and #403 / `5fe10558a`.
   - **The third does not quite:** 49012862937 and 49026391136 / `170845039`. There the mutants-compare suite died because a build emptied `.cargo/mutants.toml`'s exclusion list. That is a case's input gone under a *config* edit inside a watched path, not a line anchor in product code.
   - **Also in §C2:** `fb85d749c` and `c5efd6fee` were dependency-guard cases that became Cargo cycles after manifest changes. Both were found by hand ("nothing ran it"), not by CI. They are now covered by the new manifest paths.
   - **Conclusion:** the sentence's conclusion, that no failure was a check that stopped refusing, stands.
   - **Rule:** "a case's own staging gone stale under a change elsewhere in the tree", or name the two kinds.

4. **P3, words. `.github/workflows/breakers.yml:16–18`. Shape 1.** "Most cases anchor on product lines the paths below do not watch" is a count, and the commit does not measure it.
   - **My rough grep of `tools/arch-check-breakers.sh`:** about 80 mentions of `crates/*/src|tests|examples` paths against about 76 of `Cargo.toml`. So now that manifests are watched, "most" is not evident for the largest suite. Its rotting cases were the `.rs` line anchors, and the manifest edits add to a table and rarely rot.
   - **Rule:** say "many", or "the cases that have rotted", unless someone counts.

5. **P3. `.github/workflows/breakers.yml:26–43`. Shape 7.** The path list is written twice, once under `push` and once under `pull_request`, and paraphrased a third time in the header. AGENTS.md rightly points at the file rather than copying it. Nothing checks that the two YAML lists agree, so a path added to one will run the suite on pushes but not on pull requests, or the reverse.
   - **Who meets it:** the next session that edits the list.
   - **Rule:** one list. GitHub Actions now accepts YAML anchors (`&paths` / `*paths`), which I believe but could not verify offline. Otherwise a one-line comment at the second list saying "same as push". Nitpick.

6. **P3, shape 11. `.github/workflows/breakers.yml:13–14`.** "As a job of the Linux gate they had become the slowest part of every push" tells history in a current document. The `(#592)` pointer already carries it. Nitpick.

## Each finding of the first review

1. **Cancelled run, then a skipped product push: closed.** Each push now gets its own run, filtered on its own `before..after`. With no `concurrency:` key, nothing cancels it. One cost: on the single `acq-breakers` self-hosted runner, several tool pushes to `main` in quick series now queue one after another, about 20 minutes each, where cancel-in-progress used to cut them. On pull requests and hosted runners, superseded runs now finish too. Both cost minutes only. A queued self-hosted job waits up to 24 hours, which C155's push-to-`main`-only rule keeps small. No finding.
2. **Rename and non-ASCII paths: closed for non-ASCII**, because the server-side filter is not subject to `core.quotePath`. Renames are not verified. I do not know from the docs whether GitHub's path filter matches a rename's previous path as well as its new one. If it matches only the new path, a `git mv tools/x.sh crates/x.sh` still skips the breakers, as before. This was a rare, hand-made case. Its closure is the author's reading, unverified, and not a finding.
3. **Wording of the record: rewritten.** The residue is finding 3 above.
4. **Forced-push comment: removed with the step.** For the record: a forced push to an existing branch is a two-dot server-side diff of old head against new head, and a new branch is diffed against "the parent of the ancestor of the deepest commit pushed". Both behave correctly.
5. **AGENTS.md: fixed.** `AGENTS.md:234–237` now points at `breakers.yml`'s own list. That covers pull requests, `mutants.toml` and the manifests, with one fact in one place.

## Other questions checked

- **Glob semantics.** `crates/*/Cargo.toml` matches exactly the 13 workspace member manifests: `*` does not cross `/`. The `audits/**/poc/*/Cargo.toml` manifests are rightly not matched. `Cargo.toml` and `Cargo.lock` match the root only. `tools/**`, `.githooks/**` and `.github/**` match everything below them, and the leading dot is a literal.
- **`schedule` and `workflow_dispatch`.** They take no path filter; `paths` is a key of `push` and `pull_request` only.
- **Schedules run from the default branch only.** Until this lands on `main`, `breakers.yml` has no weekly run and cannot be dispatched from the UI. Meanwhile `main`'s own `gate-linux.yml` still runs the breakers on every push. Nothing is lost in between, provided ee9ac2f1b and 12f9de354 land on `main` in the same push, as the branch has them. If ee9ac2f1b landed alone, the first review's finding 1 would be live on `main` until the fix lands.
- **The commit's "This push touches `.github/`, so it is the workflow's first run."** This holds for a push to a branch, because push events run the pushed commit's workflow files.
- **Required checks.** If branch protection required a `breakers` check, a path-skipped run would leave it "Pending" for good, which is documented behaviour. Nothing in `decisions/`, `.github/`, `CONTRIBUTING.md` or `docs/` names a required check, and I cannot read the repository settings offline.
- **Nothing reads the old job by name.**
  - No workflow uses `needs: breakers` or `workflow_run`.
  - No tool reads `gate-linux.yml`. `githooks-breakers.sh` reads `committer.yml`, `gate-breakers.sh` reads `release.yml`, and `mutants-compare*` reads `weekly.yml`, all unchanged.
  - The headers of `gate-`, `githooks-` and `trade-check-breakers.sh` say "beside the gate", which still reads true.
  - `decisions/ci.md` now lists `breakers.yml`.
  - `roadmap/TEST-SHAPE.md:34` is a dated record.
- **`runs-on` and C155.** The expression is unchanged from the old job: self-hosted only for a push to `main`, with the scheduled and pull-request runs hosted. There is no `permissions:` block, the same as `gate-linux.yml`, so this is not new.

## Cases the brief accepts

- **Staleness from a push touching no watched path shows at the next weekly run or tool push.** The issue accepts this. The header and commit now state it with the right subject: product changes moving anchors. Finding 1 says the weekly half of that promise is unread.
- **Over-inclusion.** Every push and pull request now runs the breakers twice, once for the push and once for the pull request, when it touches a manifest or `Cargo.lock`. Dependabot pull requests are the common case, and they run hosted. This is the cautious side the commit names, and the owner's to narrow.
- **Tag pushes run the suites** (finding 2). This errs toward running.

## What I did not check

- Any run on GitHub: the path filter's evaluation, the first run of `breakers.yml`, and how renames are handled.
- The commit's "62 cases, all green", "both workflow files parse" and "Gate: --docs green", which are the author's claims. I ran nothing in the repository, as instructed.
- GitHub's documented behaviour, which comes from memory, not a fresh read. I am confident of:
  - the tag exception, the 300-file limit and the 1,000-commit/timeout rule;
  - the new-branch and existing-branch diff bases, and the three-dot diff for pull requests;
  - schedules running on the default branch only;
  - `workflow_dispatch` needing the file on the default branch for the UI;
  - path-skipped required checks staying Pending;
  - `*` not crossing `/`.

  I am not sure of:
  - rename handling;
  - YAML anchor support in workflow files;
  - whether the 300 files are ordered in a way that puts `tools/` late.
- The full text of every breaker case. Finding 4's count is a grep of path mentions, not a census of cases.

## Nitpicks

Findings 3, 4, 5 and 6, and the tag half of finding 2. Only finding 1 changes what a session sees.

## About the brief and the prompt

- The issue has no explicit done-when. As the prompt says, I judged the round against the first review's findings.
- This task's prompt listed questions worth asking, and that helped me cover the GitHub-behaviour ground. The "say which claims you are sure of" line belongs in the standing prompt for any workflow round.
