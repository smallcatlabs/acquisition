# plans-559 — an apply ends done when a newer fact spent an action, and names what it skipped

Issue #559, its first step of two. Builder: Opus.

## Goal

An apply whose only unfinished actions are fetches the account's
stored listing does not name ends done, and its report names them.
Today each such fetch is refused at the dispatcher, rightly, and that
refusal fails the whole apply: `acq refresh --apply` exits 1 for a
league that lost a tab in the game, though every send was answered.
Such a fetch now ends in a state of its own, `skipped`. The live
driver's reading of such an apply is the second step,
`plans-559-driver`, and this issue stays open for it.

## Inputs

- C231 (a job the stored facts made moot ends skipped),
  `decisions/daemon.md`: the ruling this builds. Its `Unbuilt (#559)`
  leaves and its *Pinned:* line arrives in the commit whose tests hold
  it.
- C227 (the listing is asked before a send). The same commit amends
  "One the store no longer names ends not found and unsent, in that
  refusal's words;" to "One the store no longer names ends skipped
  (C231, a moot job ends skipped), in that refusal's words;".
- C164 (the stored listing's door at submit), which this leaves alone.
  C38 (plans are binding), `AGENTS.md`. C53 (JSON changes by
  addition). C116 (no id in user-facing text). C122 (pinned once, at
  the lowest crate). C10 (one version on both ends of the socket).
- `roadmap/reviews/plans-559-brief-a56d95953.md`: its findings 1, 2
  and 4 to 9 are answered here; 3 fell with the failure kind.
- CI: `TEMPLATE.md`'s two commands, and its rule for a red run.

## Decisions

1. **A sixth state and a fourth outcome**, `JobState::Skipped` and
   `Outcome::Skipped { reason }`, as `Cancelled` is both. It is
   terminal, carries no kind and offers no way on. The dispatcher's
   judgment before a send (`judge_listed_job`) gives it where the
   stored listing does not name the fetch: before its first send, or
   before a retry a 429 put back. The reason is that refusal's words,
   "not sent" where nothing went, and that it was not sent again where
   one request did. A real 404 stays a failure, `not_found`, and fails
   its parent. No `FailureKind` is added.
2. **A parent ends done where each child is done or skipped.**
   `Children` gains `skipped` and `skipped_ids`, sorted, both absent
   where nothing was skipped (`serde(default)`,
   `skip_serializing_if`), so a tally from before reads and writes
   byte for byte. A held tally adds its skipped. The parent's failed
   and cancelled sentences count the skipped; a held failure keeps its
   own sentence and kind.
3. **Every reader of a state or an outcome takes the new one where the
   compiler lists it,** and no wildcard arm is added. What it cannot
   list is named under "Find first": `is_terminal`, the ledger row's
   state word (an older build's fault for a state it does not know
   stands), `ByState` (every state named, a zero included, so `acq
   jobs --json` gains the key), `--state finished`, and the help that
   names the finished states. The line printed while an apply runs
   counts it. A page takes its forced arms in one plain sentence.
4. **A done apply's report names them.** The verbs' `JobResult` gains
   `skipped_children`, rows detailed as `failed_children` are and
   under the same bound; past it the count is whole and the ids are
   the tally's. The apply's line gains the count and why in words (the
   account's stored listing does not name them), then the rows.
   `--json` and the MCP's `job_result` carry the key. Exit 0.
5. **A skipped job's own result** says it was skipped and its reason,
   and exits 0; `--json` gives `outcome: skipped` and `reason`. It is
   kept on disk as long as a done job is.
6. **Two things are called skipped.** The MCP's `apply_plan` receipt
   already counts what the plan left out. No key or sentence of that
   kind is renamed; the new key is `skipped_children`, and each new
   sentence says the stored listing is why.
7. **No mock knob.** A test seeds the store through `FactsWriter`, as
   `plan_json.rs`'s `seed_store` does, with a listing holding one tab
   the mock does not serve and a tab's body holding one such
   substash, compiles the real plan and applies it to the ordinary
   mock.
8. **The failed-apply test keeps its property with a real failure.**
   `a_failed_apply_counts_its_failed_requests_from_the_daemons_own_words`
   names a tab no listing holds, which now is skipped. It takes a
   failure that was sent, shown in the journal, and still reads the
   failed child from the ledger after the daemon stops.

## Find first

- The readers the compiler lists:
  `git grep -n -E 'JobState::(Done|Failed|Cancelled)|Outcome::Cancelled' -- ':(glob)crates/*/src/**' ':!:(glob)crates/*/src/**/tests/**'`
- Those it cannot:
  `git grep -n -e '"cancelled"' -e "fn is_terminal" -e "struct ByState" -e "struct Children" -e "failed_ids" -e "failed_children" -e "detailed(" -e "failed or cancelled" -- crates tools README.md`
- `git grep -n -e "fn judge_listed_job" -e "fn judge_stored" -e "fn maybe_finish_parent" -e "fn add_held" -e "fn success_with_tally" -- crates`:
  the judgment and the tally, each made in one place.
- `git grep -n -e "c227_" -e "a_failed_apply" -e "fn seed_store" -- crates`
- `git grep -n -i -e "child jobs failed" -e "were cancelled" -- crates`:
  the parent's sentences and the goldens that hold them.

## Done when

- C227 reads as amended, C231 names its tests, and
  `python3 -I tools/bothy.py check` passes.
- The protocol's wire fixtures hold the state, the outcome and a tally
  with skipped; one without is unchanged, and so is `failure_kinds`.
- The `c227_` tests assert `skipped`, and the journal beside it: no
  request for a fetch unlisted at its first judgment; one request and
  no retry for the one a 429 put back.
- Daemon tests: a parent of done and skipped children ends success,
  its tally counting and naming them; with one child failed, or one
  cancelled, it fails and its sentence counts the skipped; a held
  failure keeps its sentence and its tally counts them; a skipped row
  is read from the ledger after a restart.
- A CLI test (decision 7): the saved plan names the tab, the journal
  shows the listing landed and no request for the tab, the apply
  exits 0, and one golden holds its report, text and JSON, naming the
  skipped tab; a second state holds a dropped substash; `acq jobs`
  counts it skipped; and `acq result`, of the apply and of the
  skipped child, reads the same after the daemon stops, exit 0.
- The MCP's `job_result` for that apply carries `skipped_children`.
- More skipped than the bound: the count is whole and the rows stop
  at the bound, in a test at the verbs.
- Decision 8's test fails for a sent failure.
- Both references are regenerated; the commit names each golden that
  moved and why.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- `tools/tracer-rung.sh`, its rails and its breakers: the second step.
  This step's commits do not close #559.
- The door at submit (`admit_listed`, C164): a client's fresh job for
  a tab the listing does not name is refused before a job exists, as
  now. The change starts at the dispatcher, for a job that exists.
- Plan compilation, and any comparison of a listing's age with a
  plan's.
- A second producer of the state: the stash judgment is the only one.
- #290, and new work on `acq web`'s pages.

## Rules

`TEMPLATE.md`. One heavy job at a time on this machine: `free -g`
before the gate, and no build while another runs. Do not push, write
no close commit, and do not touch `roadmap/README.md`.

## Report

`TEMPLATE.md`.
