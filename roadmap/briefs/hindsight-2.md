# hindsight-2 — Ordered plans that a budget cuts

Stage 2 of `roadmap/briefs/hindsight.md`; read it first.

## Goal

A plan's actions are in one order, likeliest changed first, and a
budget given where a plan is compiled keeps the first N and says how
many it left out. Today a plan is in the listing's order and a budget
refuses it whole at the daemon. The same targets are fetched as
today; the daemon is not touched.

## Inputs

- C38 (a plan is binding: an apply sends its actions or fewer). C42,
  which this step rewrites (decision 6). C44 and C76 (a selection plan
  fetches what it names however fresh). C111 (a request is spent
  once). C47, C116 (no id in a user's text), C153 (one golden a
  wording).
- `crates/acquisition-plan/src/lib.rs`: `compile`, `plan_selection`,
  the three `_verdict`s, `RefreshPlan`'s `TryFrom`, `from_value`,
  `REFRESH_PLAN_SCHEMA`'s rule. `crates/acquisition-verbs/src/refresh.rs`:
  `Opened`'s compiles, `applying`, `remaining`.
- The oracle: `crates/acquisition-plan/unit/tests/lib.rs`,
  `applying_a_plans_actions_through_the_store_satisfies_the_plan`;
  `crates/acquisition-cli/tests/apply_loop.rs`.

## Decisions

1. **One reading of the evidence gives a fetch its reason and its
   rank.** Of a tab or a character the facts say one of: a listing
   newer than its fetch disagrees with it (a tab's count; a
   character's experience, then its league); it was never fetched; it
   was fetched at a time. A policy plan fetches the first two saying
   so and judges the third by the window. So a tab past the window
   whose count disagrees says the count, where today it says its age:
   the one change to a reason, and none to what is fetched. A
   selection plan fetches what it names saying `selected`, as today,
   ranked by the same reading.
2. **The order**, of a policy plan and a selection plan alike: the
   stash listing, the character listing, then every fetch of both
   facets together: what a listing disagrees with, then the never
   fetched, then the rest. Within each of the three, the oldest fetch
   first; then tabs before characters; then the snapshot's order. It
   is a total order, of the snapshot alone.
3. **A budget is a count of requests, at least one by its type**, given
   to the compile. The plan keeps the first N actions of decision 2's
   order, a listing counted like any other, and carries the budget and
   how many actions it left out; a plan given none carries neither.
   `logical_requests` and `wire_sends` are the kept actions'. What was
   skipped and what is unknown are said as without a budget. The cut
   is made before any quote.
4. **The envelope is schema 7**, by `REFRESH_PLAN_SCHEMA`'s own rule.
   Its parse refuses more actions than its budget, and a count left
   out beside fewer actions than the budget.
5. **Where a budget is given.** `acq refresh --max-requests N` with a
   bare `--plan`, a bare `--apply`, and a selection. With a file
   (`--plan=FILE`, `--apply=FILE`) it is refused in words that say a
   file's budget was given where it was compiled. MCP: `refresh_plan`
   takes `max_requests`, and `apply_plan` no longer does. The verbs'
   compiles take it; `apply`, `apply_to_land` and `apply_params_of`
   lose theirs, so no frontend sends the daemon a `max_requests`.
   `acq web` and the desktop window give none. A plan's text says what
   it kept and what it left out; an apply's answer already says what a
   plan compiled now under no budget would fetch (`remaining`).
6. **C42's entry is rewritten in the commit that makes it false**, to
   this, its `Pinned` naming the tests you add and the daemon's rows it
   names today: "**C42 — The request budget is logical work, and a
   plan is cut to it where it is compiled.** A plan's actions are in
   one order: the listings, then what a newer listing disagrees with,
   then what was never fetched, then the rest, each oldest fetch
   first. A budget keeps the first N and the plan says how many it
   left out; applying cuts nothing, and no frontend gives a budget
   beside a plan already compiled. The daemon refuses at admission an
   apply whose params carry a `max_requests` under its bound, which no
   frontend sends. A budget over actual wire sends is a different
   feature. The tripwire and the lifetime ceiling stand apart from it.
   *Why:* a budget that refuses a plan whole cannot spend thirty
   requests on the thirty tabs likeliest to have changed, and a count
   a newer listing disputes is the one proof of change the facts
   hold."

## Find first

- Every budget outside the daemon:
  `git grep -n 'max_requests' -- crates ':!crates/acquisition-daemon'`
- Every compile and who calls it:
  `git grep -n 'plan_refresh(\|plan_selection(\|compile_selection(\|\.compile(\|\.plan(' -- crates`
- Who reads the actions' order:
  `git grep -n '\.actions' -- 'crates/*/src'`
- Who cites C42: `python3 -I tools/bothy.py show C42`
- A plan's and an apply's words:
  `git grep -n 'fn render_plan\|NOTHING_TO_DO\|remaining_requests' -- crates`

## Done when

- The first commit adds a test alone, passing on the code it found:
  over generated snapshots (tabs, folder children, pages of a map
  tab, characters; never fetched, in and past the window, listings
  older and newer that agree and disagree), a policy plan fetches a
  covered target exactly where the test's own reading of the snapshot
  says never fetched, past the window, or disputed by a newer listing;
  and each covered target is fetched or skipped, once.
- Then, over the same snapshots, for a policy plan and a selection
  plan: the actions are in decision 2's order by the test's own
  reading; for every N from 1 past the plan's length, the plan under N
  is the first N actions of the plan under none, its count left out
  the rest, and all else equal but the two counts decision 3 names; a
  cut plan round-trips; a budget of none, a plan over its budget and a
  count left out beside too few actions do not parse.
- The loop, beside the oracle: under a budget, plan, record each
  action's response through the store, plan again, until a plan under
  no budget is empty. No round sends more than N, no target is fetched
  twice, and the targets in the rounds' order are the uncut plan's.
- At process level, `apply_loop.rs`'s refusal of a plan whole becomes
  a bare `--apply --max-requests N` that sends N and says what is
  left, and a file beside the flag refused; the MCP's `plan_loop.rs`
  likewise. Every golden's diff is read before its commit.
- Mutants, each with its site, the test command and the tests that
  failed, in the message, each reverted: today's order kept; the never
  fetched before the disputed; the newest fetch first; a disputed tab
  past the window ranked by its age; the last N kept; the cut made
  before the order; a selection plan left in the snapshot's order; a
  selection's budget ignored; the count left out one short.
- `git diff --stat 7dd0e628 HEAD -- crates/acquisition-daemon crates/acquisition-protocol crates/acquisition-client crates/acquisition-transport`
  prints nothing.
- Help, `CLI-REFERENCE.md`, `MCP-REFERENCE.md` and the README's line
  for the flag say the cut. `python3 -I tools/bothy.py check` and
  `tools/gate.sh` exit 0 on the step's tree.

## Not in scope

The daemon; a budget kept in the stored policy; a budget at `acq web`
or the window; a cut at apply; a learned change rate; counts left out
by reason; what is covered, skipped or unknown; C111's spend; the
quote; `listing_before.rs` (#452, weighed at the close).

## Rules

`TEMPLATE.md`, and `hindsight.md`, "How the work runs here". The
differences:

- Commit with `git commit`; never rewrite a pushed commit; do not push.
- No `acq` but in a mock world.
- The machine runs one build, gate or measurement at a time, and it is
  yours while you work: the lead runs none.
- A tricky decision is raised to the lead when you meet it; carry on
  with what does not hang on it.

## Report

`TEMPLATE.md`.
