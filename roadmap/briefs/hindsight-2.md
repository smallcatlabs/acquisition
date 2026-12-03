# hindsight-2 — Ordered plans that a budget cuts

Stage 2 of `roadmap/briefs/hindsight.md`; read it first.

## Goal

A plan's actions are in one order, likeliest changed first, and a
budget given to its compile keeps the first N and says how many it
left out. Today a plan is in the listing's order and a budget
refuses it whole. What is fetched does not change, nor the daemon.

## Inputs

- C38 (an apply sends a plan's actions or fewer). C42, as it now
  reads. C44, C76 (a selection fetches what it names however
  fresh, its listing with it). C111 (a request is spent once). C47,
  C116 (no id in a user's text), C153 (one golden a wording).
- `crates/acquisition-plan/src/lib.rs`: `compile`, `plan_selection`,
  the verdicts (`git grep -nE 'fn .*_verdict\(' --` that file),
  `RefreshPlan`'s `TryFrom`, `from_value`, `REFRESH_PLAN_SCHEMA`'s
  rule. `crates/acquisition-verbs/src/refresh.rs`: `Opened`'s
  compiles, `applying`, `remaining`, `Skipped`.
- The oracle: `applying_a_plans_actions_through_the_store_satisfies_the_plan`
  in the planner's unit tests; `crates/acquisition-cli/tests/apply_loop.rs`.

## Decisions

1. **One reading of the evidence gives a fetch its reason and its
   rank.** Of a tab or a character that may be fetched (the checks
   that skip a folder, an empty page, a character deleted, expired or
   of no league stand first, as today) the facts say one of: a listing
   newer than its fetch disagrees with it (a tab's count; a
   character's experience, else its league); it was never fetched; it
   was fetched at a time. A policy plan fetches the first two saying
   so and judges the third by the window. So a tab or a character past
   the window that a listing disputes says the dispute, where today it
   says its age: the one change to a reason. A selection plan says
   `selected`, as today, ranked by the same reading.
2. **The order**, of both kinds of plan: the stash listing, the
   character listing, then every fetch of both facets together: the
   disputed, then the never fetched, then the rest. Within each, the
   oldest fetch first; then tabs before characters; then the
   snapshot's order. The rule is the doc of the one function that
   ranks.
3. **A budget is a count of requests, at least one by its type**, given
   to the compile. The plan keeps the first N actions, a listing
   counted like any other. `logical_requests` and `wire_sends` are the
   kept actions'; what is skipped or unknown is said as without one.
   The cut is made before any quote.
4. **The envelope is schema 7**, with one optional object, `budget`:
   `max_requests` and `left_out`, both always. A plan given no budget
   carries none. The parse (`from_value` and serde alike) refuses a
   `max_requests` of zero, more actions than it, and a `left_out` over
   zero beside fewer actions than it.
5. **Where a budget is given.** `acq refresh --max-requests N` with a
   bare `--plan`, a bare `--apply`, and a selection; with a file
   (`--plan=FILE`, `--apply=FILE`) it is refused, in words that say a
   file's budget was given where it was compiled. MCP: `refresh_plan`
   takes `max_requests`; `apply_plan` no longer does. The verbs'
   compiles take it; `apply`, `apply_to_land` and `apply_params_of`
   lose theirs, so no frontend sends the daemon one. `acq web` and the
   desktop window give none.
6. **What a budget's plan says.** Its text says what it kept and what
   it left out. Every next step printed for a plan compiled under a
   budget carries the budget (`Way::RefreshApply`), and a file's names
   the file alone. An apply's answer carries the plan's `left_out`
   beside `skipped`, in every arm that carries `skipped`: a
   selection's answer has no `remaining_requests` to say it.
7. **C42 is rewritten already** (`decisions/plans.md`), ahead of the
   code. Its `Pinned` gains your tests in the commit that makes it
   true, the daemon's rows staying.
8. **`tools/tracer-rung.sh` applies its file without the flag**, its
   other checks standing. Its breaker makes the apply fail another
   way and holds the same property.

## Find first

- Every budget:
  `git grep -n -e 'max_requests' -e '--max-requests' -- . ':!crates/acquisition-daemon' ':!roadmap' ':!audits'`
- Every compile:
  `git grep -n 'plan_refresh(\|plan_selection(\|compile_selection(\|compile(\|\.plan(' -- crates`
- Who reads the order: `git grep -n '\.actions' -- crates`
- A plan's and an apply's words:
  `git grep -n 'fn render_plan\|fn remaining_line\|RefreshApply\|NOTHING_TO_DO' -- crates`
- Who cites C42: `tools/bothy.py show C42`

## Done when

- The first commit adds a test alone, passing on the code it found:
  over generated snapshots (tabs, folders and their children, pages
  of a map tab, empty pages, characters live and deleted; never
  fetched, in and past the window, listings older and newer that
  agree and dispute), every covered target is fetched or skipped,
  once; and one that decision 1's checks let through is fetched
  exactly where the test's own reading says never fetched, past the
  window, or disputed.
- Then, over the same snapshots and both kinds of plan: the actions
  are in decision 2's order by the test's own reading; a disputed
  target past the window says the dispute, a character's experience
  before its league; for every N from 1 past the plan's length the
  plan under N is the first N actions of the plan under none, its
  `left_out` the rest, all else equal but `budget` and the two counts;
  a cut plan round-trips; each of decision 4's three does not parse.
- The loop, beside the oracle, a policy plan under a budget: plan,
  record each action's response through the store, plan again, until
  a plan under no budget is empty. No round sends over N, no target is
  fetched twice, and each round is the first N of the uncut plan of
  that round's snapshot. Over a world already listed, whose responses
  move no listing and no count, at one clock: the rounds end to end
  are the first uncut plan.
- At process level, values asserted: `--plan --max-requests N`, whose
  golden holds the kept count, the count left out and a next step
  that, run as printed, sends N; a bare `--apply --max-requests N`,
  in place of `apply_loop.rs`'s refusal; a selection under a budget
  with `--json`, its answer carrying `left_out`; a file beside the
  flag refused, both ways. MCP: `refresh_plan` under a budget, its
  envelope to `apply_plan`, the job polled to its end; `apply_plan`
  given `max_requests` refused.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: today's order kept; the never
  fetched before the disputed; the newest fetch first; a disputed tab
  past the window ranked by its age, and a character; the last N kept;
  the cut before the order; a selection in the snapshot's order; a
  selection's budget ignored; `left_out` one short; the next step
  without its budget.
- `git diff --stat 7dd0e628 HEAD -- crates/acquisition-daemon crates/acquisition-protocol crates/acquisition-client crates/acquisition-transport`
  prints nothing. `tools/tracer-rung-breakers.sh` holds, its last line
  in the message.
- Help, both references and the README's line say the cut.
  `tools/gate.sh` exits 0.

## Not in scope

The daemon; a budget kept in the stored policy, at `acq web` or the
window; a cut at apply; how a selection under a budget carries on; a
learned change rate; counts left out by reason; what is covered or
skipped; C111's spend; the quote; `listing_before.rs` (#452).

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; do not push.
- No `acq` but in a mock world. The machine runs one build, gate or
  measurement at a time, and it is yours while you work.
- Read each golden's diff before its commit.
- CI, a red run first: `gh run list --branch hindsight --limit 4`.
- A tricky decision is raised to the lead; carry on with the rest.

## Report

`TEMPLATE.md`.
