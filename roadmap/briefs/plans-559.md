# plans-559 — an apply ends done when a newer fact spent an action, and names what it skipped

Issue #559, its first step of two. Builder: Opus.

## Goal

An apply whose only unsent actions are fetches the account's stored
listing stopped naming while it ran ends done, and its report names
them. Today each such fetch is refused before the wire, rightly, and
that refusal fails the whole apply: `acq refresh --apply` exits 1 for
a league that lost a tab in the game, though every send was answered.
C38 (plans are binding) already says a new fact spends an action and
never refuses the plan. The live driver's reading of such an apply is
the second step, `plans-559-driver`, and this issue stays open for it.

## Inputs

- The owner's word, 2026-12-15, on #559: asked whether such a refresh
  ends done with what it skipped named, or failed as today, "done".
  He was told it adds to the protocol.
- C227 (no stash fetch is sent before the stored listing is asked),
  `decisions/daemon.md`. This step's first commit amends one sentence
  of it, "One the store no longer names ends not found and unsent, in
  that refusal's words;", to: "One the store no longer names ends
  unsent and unlisted, in that refusal's words, and does not fail a
  parent, which counts it as skipped (C38, plans are binding);".
- C38, `AGENTS.md`. C53 (a JSON document changes by addition). C116
  (no id in user-facing text). C122 (a behaviour is pinned once, at
  the lowest crate that holds it).
- `crates/acquisition-daemon/src/daemon/kinds.rs`, `judge_listed_job`:
  the one place the refused fetch is ended. `daemon/dispatch.rs`,
  `maybe_finish_parent`, `success_with_tally`, `add_held`: the one
  place a parent's verdict and tally are made.
- `crates/acquisition-protocol/src/job.rs`: `FailureKind` (its doc
  gives the rule for a new kind), `Children`.
- `crates/acquisition-cli/src/jobs_cmd.rs`, `job_report`, and the
  verbs' `FailedChild` and `FAILED_CHILDREN_DETAILED`.
- The last push's CI: the builder names each gate's run at launch.

## Decisions

1. **The mark is a failure kind, `unlisted`.** The refused fetch still
   ends failed and unsent in the refusal's own words; its kind is no
   longer `not_found`. C165's rule (the doc on `FailureKind`) is one
   kind per way on, and the two differ: a 404 is GGG's answer and
   spends a request, and this is the tool's own reading of a fact it
   already holds. A real 404 stays `not_found` and still fails its
   parent. Ruled out: a new job state (every list reader, the stored
   row and each page would learn it for one case), and ending the job
   cancelled (cancelled is a client's choice, and it has no kind to
   hang the way on from).
2. **A parent does not fail for an unlisted child.** `Children` gains
   `skipped` and `skipped_ids`, sorted as `failed_ids` is; `failed`
   and `failed_ids` no longer count them. Both new fields are absent
   where nothing was skipped (`serde(default)` and
   `skip_serializing_if`), so every tally written before reads and
   writes unchanged. The verdict's rule is unchanged in words: success
   where nothing failed and nothing was cancelled. A held tally adds
   its skipped as it adds the rest.
3. **A parent that fails for another reason says the skipped too:**
   its sentence gains the count, as it has the cancelled.
4. **The report names them.** A done apply's line gains the count and
   why in words (the stored listing no longer names them), then one
   row per skipped child, detailed by the layer as a failed child is,
   under the same bound. `--json` and the MCP's result carry the rows
   under a new key. The exit status is 0.
5. **A job with no parent that ends unlisted** keeps the way on a
   `not_found` has today (the listing's fetch). Under a parent no way
   on is offered: the listing that dropped it is the newer fact.
6. **The running line is not changed.** It counts states, and a list
   row carries no kind, so while an apply runs a skipped child counts
   among the failed, and the end's report corrects it. Giving a list
   row its kind is a wire change of its own and is not taken here.
7. **Staging it: one mock knob,** `ACQ_MOCK_UNLISTED`, a comma list of
   tab ids and `tab/substash` ids that the mock's listing and the
   tab's own answer stop naming, read at each answer as
   `ACQ_MOCK_DEGRADED_HEAD` is. Spike this before the rest: a world
   whose plan, compiled against a daemon without the knob, names a
   tab that the apply's own listing, from a daemon with it, drops.
   If the harness cannot start a second daemon on one world with
   another environment, say so and stop on this decision.

## Find first

- `git grep -n "FailureKind::NotFound\|FailureKind::ALL\|not_found" -- crates tools`:
  every reader of the kind this splits, and every list of all kinds.
- `git grep -n "failed_ids\|FailedChild\|FAILED_CHILDREN_DETAILED\|\"children\"" -- crates tools`:
  every reader and writer of a parent's tally, the fixtures included.
- `git grep -n "c227_\|a_failed_apply" -- crates`: the tests that pin
  the refused fetch's end and a failed apply's report.
- `git grep -n -i "child jobs failed\|were cancelled" -- crates`: the
  parent's sentences and the goldens that hold them.
- `git grep -n "ACQ_MOCK_" -- crates tools .claude`: how a mock knob
  is read, cleared and documented.

## Done when

- C227 reads as amended, and `python3 -I tools/bothy.py check` passes.
- The `c227_` tests assert the refused fetch ends `unlisted`, unsent.
- A daemon test: a parent whose children are done and unlisted ends
  success, its tally counting and naming the skipped; with one child
  failed otherwise it fails, and its sentence counts both.
- The protocol's fixtures hold the eleventh kind and a tally with the
  skipped; a tally without them reads and writes byte for byte as
  before.
- A CLI test over the mock knob: `acq refresh --apply` of a plan
  whose tab the apply's listing drops exits 0, and one golden holds
  its report, text and JSON, naming the skipped tab. The same for a
  substash its tab's answer drops, as a second state of that golden.
- The MCP's result for that apply carries the skipped rows.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- `tools/tracer-rung.sh`, its rails and its breakers: the second step.
  This step's commits do not close #559.
- The plan option of #559 (a stale tab's substashes left to the next
  cycle): not taken, since it does not reach a dropped tab.
- #290 (a route closed during an apply, said in its end report).
- New work on `acq web`'s pages: only the arms the compiler forces.
- A list row that carries a failed job's kind (decision 6).

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. Do not push, write
no close commit, and do not touch `roadmap/README.md`: the launching
session reviews, closes and pushes.

## Report

`TEMPLATE.md`.
