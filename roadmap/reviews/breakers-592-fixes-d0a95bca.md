This review was made by a model of the author's family (a Claude model, Opus 5.5); no outside reviewer is installed on this machine (C177).

- **3cbcf737f** (issue #592, choice A; the second fix round, answering `roadmap/reviews/breakers-592-fixes-12f9de35.md`), read with the step's net change `ee9ac2f1b^..3cbcf737f`. The round's done-when holds. The second review's finding 1, the only one that changed what a session sees, is closed in substance: `roadmap/briefs/TEMPLATE.md` is the only place in the repository that reads CI (a `git grep` at 3cbcf737f for `gh run`, `--workflow`, `Gate (Linux)`, "CI" and "workflow" across `.claude/`, `decisions/process.md` and `roadmap/README.md` finds no other reader), and it now names the Breakers run. Findings 3, 4 and 6 are fixed as their rules asked. Finding 2's 300-file hole is now a stated cost. Finding 5 is named as not taken, with a reason. The round opens no new fault that changes what runs. One loose end is left in the line that closes finding 1 (finding 1 below). The step as a whole does what #592 asks. The breakers left `Gate (Linux)` and became `.github/workflows/breakers.yml`. They run on a push or pull request that touches `tools/**`, `.githooks/**`, `.github/**` or `.cargo/mutants.toml`, plus the manifests and lockfile (wider than choice A, on the cautious side, and said so). They also run on Mondays at 05:00 UTC and on request. No concurrency group can cancel them. AGENTS.md, `decisions/ci.md`, `weekly.yml` and the two script headers say so. The gate being green ("Gate: --docs green") and the roughly 6-minute Linux run are the author's claims; not verified.

## Findings

1. **P3, wording. `roadmap/briefs/TEMPLATE.md:24–27`. Shapes 6 and 7.** The sentence closes the earlier finding but prints no command for the new read and names no branch for it. "On `main`" belongs to "each gate's run", and the Breakers run is "the last `Breakers` run". A writer who copies the gates' command and drops `--branch main`, as the sentence allows, runs `gh run list --workflow Breakers --limit 1`. That lists the newest run on any branch or pull request. Breakers now runs on pull requests that touch a manifest, `Cargo.lock` or `.github/`. Dependabot opens such pull requests every Monday (`.github/dependabot.yml`: cargo and github-actions, weekly, `day: monday`), and a session's branch that touches a tool opens them too. So on the day the scheduled run reports rot, the newest Breakers run can be a Dependabot pull request's green run, and `main`'s red run is hidden behind it. That is the very failure the round meant to close.
   - **Rule:** print the read whole, with its branch: `gh run list --branch main --workflow Breakers --limit 1`. A scheduled run's branch is the default branch, so this lists it. That is from memory of the runs API's `head_branch`, not checked here.
   - **Who meets it:** every brief writer who builds the command from the sentence rather than from the gates' pattern, on any day a pull request has run Breakers since `main`'s last run. That is common on Mondays. This is the one finding I would take.

2. **P3, wording. `.github/workflows/breakers.yml:21–24`. Shapes 1 and 6.** The 300-file sentence has two problems.
   - **The printed command runs the wrong tree off `main`.** `gh workflow run Breakers` with no `--ref` dispatches on the default branch (from memory of `gh workflow run`). For a large push to a session's branch, or a pull request, it runs `main`'s tree, not the change it was meant to check, and reports green on the wrong commit. Rule: `gh workflow run Breakers --ref <branch>`, or say "on its branch".
   - **"Of a push" is narrower than the limit.** From memory of the workflow-syntax docs, the 300-file limit applies to `pull_request` path filters too. Rule: "of a push or a pull request".
   - **Who meets it:** a push or pull request of more than 300 changed files off `main`. That is rare here.

3. **P3, wording. `.github/workflows/breakers.yml:10–11`. Shape 1.** The header still says the workflow runs "on a push … that touches a path listed below". The second review's finding 2 also noted that path filters are not evaluated for tag pushes, and that `push:` here has no `branches:`/`tags:` key, so every tag push runs all eight suites on a hosted runner. That is from memory of the docs, not verified. The round stated the 300-file exception and left this one unstated. It costs hosted minutes only and errs toward running. Rule: name it beside the 300-file line, or add `branches: ["**"]` under `push` so tags are not matched. The latter changes what runs and is the owner's choice. Nitpick.

4. **P3, wording. Commit message, "Not taken".** The second review's finding 5 offered two fixes: a YAML anchor, or "a one-line comment at the second list saying 'same as push'". The message gives a reason against the anchor only. The comment needs no untested YAML feature and was not taken or refused. `breakers.yml:42` (`pull_request: paths:`) still carries nothing that ties the two lists together. Rule: add the comment, or say why not. Nitpick.

No finding shares a cause with another, except 2 and 3, which are both the header's account of GitHub's filter.

## Each finding of the second review

1. **No reader of a red Breakers run: closed**, with finding 1's residue. TEMPLATE.md is the only reader of CI, and it now names the workflow. The header's pointer back to the template (`breakers.yml:17–18`) states the same fact a second time, but as a pointer, not a copy.
2. **The path filter's limits: the 300-file hole is stated, the rename case is hedged ("if the filter reads only its new name"), and the tag case is not stated** (finding 3). Rename handling remains unknown to me, as before.
3. **What turned them red: fixed.** "their own rot (a case's anchor gone stale under a product change, the mutation run's list emptied)" matches the two kinds in `audits/test-cost-2026-12/reports/constraints.md` §C2.
4. **"Most" to "many": fixed.**
5. **Duplicated path list: not taken, with a reason** (finding 4 on the reason). The two lists are identical at 3cbcf737f (`breakers.yml:33–40` and `:42–49`).
6. **History in the header: removed.** `(#592)` remains as the pointer, which is the records' form.

## Cases the brief accepts

- **Rot from a push touching no watched path shows on Monday or at the next push that touches a listed path.** The issue accepts this cost, and the header now states it with the right subject.
- **Manifest and lockfile pushes and pull requests run the suites**, wider than choice A. The commit names this as the owner's to narrow.
- **Several tool pushes to `main` queue one after another on the single `acq-breakers` runner** with no concurrency group. This costs minutes only, and was accepted in the second review.
- **Until all three commits land on `main` together**, `main` keeps its old breakers job. They are on `scratch/docs-after-pacing-1` and `claude/elegant-fermat-2nhy15`, not on `main`. Landing ee9ac2f1b alone would bring back the first review's finding 1. Landing the range whole does not.

## What I did not check

- Any run on GitHub: the path filter, the schedule, dispatch, and `head_branch` filtering. Every claim above about GitHub's or `gh`'s behaviour is from memory and is marked so. Of those, I am confident of dispatch defaulting to the default branch and of the 300-file limit covering pull requests. I am less sure of the tag exception's exact wording, of Dependabot's default time of day, and of rename handling.
- The gate and the breaker scripts. Nothing was run, as instructed; "Gate: --docs green" is the author's claim.
- The full text of each breaker case. This round changed none.
- Repository settings such as required checks, which are unreadable offline.

## Nitpicks

Findings 3 and 4, and finding 2 given how rare it is. Finding 1 is the one I would fix before the step closes, because it is the remaining piece of the second review's only substantive finding.

## About the brief and the prompt

- The issue states no done-when, so as before I judged the step against choice A's text and the round against the second review's findings.
- The task's instruction to name the GitHub claims made from memory fits workflow rounds well. I would keep it in the standing prompt for them.
