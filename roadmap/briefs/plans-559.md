# plans-559 — an apply ends done when a newer fact spent an action, and names what it skipped

Issue #559, its first step of two. Builder: Opus.

## Goal

An apply whose only unfinished actions are fetches the account's
stored listing does not name ends done, and its report names them.
Today each such fetch is refused at the dispatcher, rightly, and that
refusal fails the whole apply: `acq refresh --apply` exits 1 for a
league that lost a tab in the game, though every send was answered.
C38 (plans are binding) already says a new fact spends an action and
never refuses the plan. The live driver's reading of such an apply is
the second step, `plans-559-driver`, and this issue stays open for it.

## Inputs

- The owner's word, 2026-12-15, on #559: asked whether such a refresh
  ends done with what it skipped named, or failed as today, "done".
- `roadmap/reviews/plans-559-brief-a56d95953.md`, which this answers.
- C227 (no stash fetch is sent before the stored listing is asked),
  `decisions/daemon.md`. This step's first commit amends one sentence
  of it, "One the store no longer names ends not found and unsent, in
  that refusal's words;", to: "One the store no longer names ends
  unlisted, in that refusal's words, with no send or no further one,
  and does not fail a parent, which counts it as skipped (C38, plans
  are binding);".
- C164 (the stored listing's door at submit), which this leaves alone.
  C38, `AGENTS.md`. C53 (a JSON document changes by addition). C116
  (no id in user-facing text). C122 (pinned once, at the lowest crate).
- `judge_listed_job` and `maybe_finish_parent` in
  `crates/acquisition-daemon/src/daemon/`; `FailureKind` and `Children`
  in `crates/acquisition-protocol/src/job.rs`; the verbs' `JobResult`,
  `FailedChild` and `way_on`; `job_report` in the CLI's `jobs_cmd.rs`.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **The mark is a failure kind, `unlisted`,** given where the
   dispatcher's judgment before a send finds the stored listing does
   not name the fetch: before its first send, or before a retry a 429
   put back. Both are skipped. The job's sentence says which: "not
   sent" where nothing went, and that it was not sent again where one
   request did. A real 404 stays `not_found` and still fails its
   parent. Ruled out: a new job state (every list reader, the stored
   row and each page would learn it for one case), and ending the job
   cancelled (a client's choice).
2. **Its way on is none, on every surface, with or without a parent.**
   That is what sets it apart from `not_found` (the doc on
   `FailureKind`: one kind per way on): a 404 says the stored listing
   is stale, so its way on is the listing's fetch; here the stored
   listing was read and already says so. The sentence still says what
   fetches the listing again. No reader needs to know the parent.
3. **A parent does not fail for an unlisted child.** `Children` gains
   `skipped` and `skipped_ids`, sorted; `failed` and `failed_ids` no
   longer count them. Both are absent where nothing was skipped
   (`serde(default)`, `skip_serializing_if`), so a tally from before
   reads and writes byte for byte. A held tally adds its skipped.
4. **Every parent sentence that counts children counts the skipped:**
   the failed one and the cancelled one. A held failure keeps its own
   sentence and kind, and its tally carries the count.
5. **The report names them.** The verbs' `JobResult` gains
   `skipped_children`, rows detailed as `failed_children` are and
   under the same bound; past it the count is whole and the ids are
   the tally's, as for the failed. A done apply's line gains the count
   and why in words (the account's stored listing does not name
   them), then the rows. `--json` and the MCP's `job_result` carry
   the key. The exit status is 0.
6. **The running line is not changed.** It counts states, and a list
   row carries no kind: while an apply runs a skipped child counts
   among the failed, a job list shows it failed, and the end's report
   is what counts it skipped.
7. **No mock knob.** A test seeds the store through `FactsWriter`, as
   `plan_json.rs`'s `seed_store` does, with a listing holding one tab
   the mock does not serve and a tab's body holding one such
   substash, compiles the real plan and applies it to the ordinary
   mock.
8. **The failed-apply test keeps its property with a real failure.**
   `a_failed_apply_counts_its_failed_requests_from_the_daemons_own_words`
   names a tab no listing holds, which now is skipped. It takes a
   failure that was sent, shown in the journal, and still reads the
   failed child from the ledger after the daemon stops; the skipped
   case reads its rows from the ledger the same way.

## Find first

- `git grep -n -e "FailureKind::NotFound" -e "FailureKind::ALL" -e "fn way_on" -- crates`
- `git grep -n -e "failed_ids" -e "failed_children" -e "FailedChild" -e "detailed(" -e "struct Children" -- crates tools`
- `git grep -n -e "fn judge_listed_job" -e "fn judge_stored" -e "fn maybe_finish_parent" -e "fn add_held" -e "fn success_with_tally" -- crates`:
  the judgment and the tally, each made in one place.
- `git grep -n -e "c227_" -e "a_failed_apply" -e "fn seed_store" -- crates`
- `git grep -n -i -e "child jobs failed" -e "were cancelled" -- crates`:
  the parent's sentences and the goldens that hold them.

## Done when

- C227 reads as amended, and `python3 -I tools/bothy.py check` passes.
- The `c227_` tests assert `unlisted`, and the journal beside it: no
  request for a fetch unlisted at its first judgment; one request and
  no retry for the one a 429 put back.
- Daemon tests: a parent of done and unlisted children ends success,
  its tally counting and naming the skipped; with one child failed
  otherwise, or one cancelled, it fails and its sentence counts the
  skipped; a held failure keeps its sentence and its tally counts them.
- The `failure_kinds` fixture includes `unlisted`; a tally fixture
  holds the skipped, and one without them is unchanged.
- The verbs pin that `unlisted` offers no way on, for a job with a
  parent and one without.
- A CLI test (decision 7): the saved plan names the tab, the journal
  shows the listing landed and no request for the tab, the apply
  exits 0, and one golden holds its report, text and JSON, naming the
  skipped tab; a second state holds a dropped substash; and
  `acq result` reads the same rows after the daemon stops.
- The MCP's `job_result` for that apply carries `skipped_children`.
- More skipped than the bound: the count is whole and the rows stop
  at the bound, in a test at the verbs.
- Decision 8's test fails for a sent failure.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- `tools/tracer-rung.sh`, its rails and its breakers: the second step.
  This step's commits do not close #559.
- The door at submit (`admit_listed`, C164): a client's fresh job for
  a tab the listing does not name is refused before a job exists, as
  now. The change starts at the dispatcher, for a job that exists.
- Plan compilation, and any comparison of a listing's age with a
  plan's: none is needed.
- The plan option of #559, #290, and new work on `acq web`'s pages
  (only the arms the compiler forces).
- A list row that carries a failed job's kind (decision 6).

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. Do not push, write
no close commit, and do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
