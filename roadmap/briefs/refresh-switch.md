# refresh-switch — every way a refresh starts is the one request (#706)

Step 2 of `roadmap/briefs/refresh-design.md`; #706 says what is built.

## Goal

The bare `acq refresh`, the MCP's `refresh_plan` with no `request` and
every click in the window ask the request #635 built. Nothing that
starts a refresh reads the stored sync policy, which can still be
written and shown until #707.

## Inputs

- Made true here, amended before it: C44 (apply checks no revision),
  C168 (no page writes the policy), C232 (a click is a command), C240
  (a refresh of what is selected), `AGENTS.md`'s desktop row.
- Hold: C38 (plans are binding), C42 (a plan is cut where compiled),
  C111 (each request spent once), C233 (when a daemon is contacted),
  C235 (an unnamed place), C236 (the policy's places, for reads until
  #707), C122 and C153 (pinned once, in a table), C59 (PoE2 has no
  stash).
- CI: `TEMPLATE.md`'s three commands.

## Decisions

1. **The league whole is settled where the place is**, in
   `Account::requested`. Words naming neither facet resolve their
   place over every realm the characters' endpoints take, then become
   both facets, or the characters alone in a realm with no stash. A
   plan's basis carries the facets chosen, and a plan file naming
   neither is still refused. The bare command spells two facets with no
   id, no filter word and no pages, and nothing narrower; a request no
   command asks still has no line.
2. **No age means all of it**, on a league too. The help and the MCP's
   text say that an age goes on after an interruption, and that an
   agent's loop of plan and apply closes only under one.
3. **Files.** `--plan=FILE` still renders a reviewed plan and
   `--apply=FILE` still applies one, as one round. Bare `--apply`,
   `--to-end`, `--all`, `--tabs`, `--characters` and `--deep` go, with
   no alias. An age or a budget beside a file is refused.
4. **What goes now and what waits for #707.** Apply's check of the
   policy's revision goes, with its two refusals (C44 as amended), so
   an older plan file that names one applies as it is, whatever the
   policy row now holds: every plan is spent against the facts alone.
   The two old compiles, their types and their basis members stay for
   #707, which moves the plan's schema once. Anything else that loses
   its last caller is deleted here.
5. **Offers.** Every offer that starts a refresh is a request
   (`Way::Refresh`) or a reviewed file's apply; the ways that named
   the policy's plan and the old `--all` go. `shop render`'s stale line
   offers the league's request at the policy's window rounded down to a
   whole minute, and its count is that request's. The policy's own
   answers offer no refresh. A sentence that says a policy is what lets
   a refresh run is made true (the shop's, the prices'); what they
   report of coverage stays, and the daemon's one sentence is #707's.
6. **The live-run driver** (`tools/tracer-rung.sh`) takes the age it
   closes under, `--older-than D`, required live, and after `--` one
   refresh request's words (`tabs ID --pages`), or none for the league
   whole; an age, a budget, `--plan` or `--apply` among them is
   refused. The empty plan's apply is of its file. Bound, ceiling and
   stop stand. Its breakers and the live-run skill follow.
7. **The window's clicks** are `POST /update`, in one of four bodies:
   the address (Update); the address with a head's `place` and `fetch`
   sent back as the row carried them; a league, its realm and name; an
   offer's number. `/keep` goes. `Refreshes` in the verbs says which
   request each is, and a `Round` is driven by a `Requested` alone.
   - **A head's control** is a button at the end of its row, which
     toggles nothing. The window crate says which it is and its label:
     `tab` for a page, whatever its type (the store's `Standing`),
     `pages` for a map or unique tab, fetched or not, `tab` for any
     other, `character`; none on a folder or on By Item's head.
   - **A second league** in the chooser is downloaded by Update.
   - **An offer** is held by `Refreshes`: a number, the request, its
     count and its words, never a plan. A `pages` click makes one, and
     an Update whose first round is `After::Done`, of the league with no
     age; each compiles offline and starts no daemon. Its words name the
     league and the game, and say the count is as last listed and that a
     never fetched tab's pages follow uncounted. The next refresh click
     ends it, and no reading does. Its button compiles again: another
     count sends nothing and is offered again, and a number not standing
     is refused.
   - While the window's own refresh is open, each of the four answers
     with that one and starts and offers nothing.
8. **#706's comment.** Search's never fetched count, where it offers
   `acq tabs --never-fetched`, is of the tabs that lists, the pages
   apart; `request_awaiting` is true where another job holds the
   listing; `holds_pages` is the one spelling outside the mock; the
   door grep names the request's planner functions; one path drives
   rounds.

## Find first

`python3 -I tools/bothy.py pack --path` over the files a part opens.
Decision 8's names are searched as written.

- `git grep -nE 'plan_refresh\(|plan_selection\(|compile_selection\(|\bcompile\(|\.plan\(|plan_after\(|\.remaining\(|refresh_snapshot\(|round_to_end\(|\.rounds?\(|keep_league\(|uncovered_tabs|Asks::(Policy|Selection)' -- crates ':!crates/acquisition-search'`: the
  old compiles and the policy's row.
- `git grep -nE 'Way::(RefreshPlan|RefreshAll|RefreshApply|Refresh)\b|Replan|Policy(Gone|Moved)|check_spendable' -- crates`:
  the offers and the refusals.
- `git grep -nE '"--(to-end|apply|plan|all|tabs|characters|deep)|"selection"|refresh_plan' -- 'crates/*/tests/**' 'crates/*/unit/**' 'crates/*/src/**'`:
  the tests and parsers of the old way; a list's `selection` and a
  file's apply are neither.
- `git grep -nE '/keep|FirstRun|\.keep\(|\bkeeps\b|leagues_held|Asker\.act' -- crates/acquisition-desktop crates/acquisition-window crates/acquisition-verbs`: the
  first run's write and both choosers.
- `git grep -niE 'sync policy|acq refresh|refresh_plan|--to-end|policy (set|keep)' -- README.md .claude/skills tools 'crates/*/src/**'`:
  the words; the references are regenerated.

## Done when

- #706's own lines. The clicks are one table in the verbs' tests, each
  a click and the request the command's own words read to, a second
  league's Update among them; the offer's life is tested there, and
  the page's buttons in a browser once.
- One expected selection holds for the bare `acq refresh`, the MCP's
  plan with no `request` and the window's league click, over fresh
  tabs, characters and a map tab with pages, under a policy naming
  another league; and over a store of PoE2 characters alone. Two
  leagues held are refused with a command for each.
- A plan file that names a policy revision applies, and applied again
  sends nothing, with the policy moved, gone and unreadable.
- No production code outside `acquisition-plan` calls `plan_refresh`
  or `plan_selection`, or reads the policy's row to spend a plan.
- Every offered command parses (the CLI's offers table), and none
  offers a flag or a field removed here.
- `tools/tracer-rung.sh --mock --older-than 1h`, alone and with
  `-- tabs maps --pages`, ends on an empty plan whose apply started no
  daemon, the second having fetched a page; its breakers and
  `tools/arch-check-breakers.sh` pass.
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- `acq policy`, its three tools, its storage, its place in the bare
  lists, the schema, and `shop render`'s other policy words: #707.
- #702's parts. Add no line that leaves by itself.
- The protocol's wire and the daemon. A stash-only league reached from
  the window after its first download. A live run.
- Which places an answer offers to refresh (the design's step 4).

Rules and Report: `TEMPLATE.md`.
