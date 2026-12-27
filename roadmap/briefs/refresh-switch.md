# refresh-switch — every way a refresh starts is the one request (#706)

Step 2 of `roadmap/briefs/refresh-design.md`. #706 says what is built;
this brief holds the choices that needed thought.

## Goal

The bare `acq refresh`, the MCP's `refresh_plan` with no `request` and
every click in the window ask the request #635 built, so nothing that
starts a refresh reads the stored sync policy. The policy can still be
written and shown until #707, and says that no refresh reads it.

## Inputs

- The rulings this step makes true, amended before it: C44, C168,
  C232, C240, and `AGENTS.md`'s desktop row.
- Hold: C38 (plans are binding), C42 (a plan is cut where it is
  compiled), C111 (each request spent once), C233 (when a daemon is
  contacted), C235 (an unnamed place), C236 (the policy's places, for
  every read until #707), C122 and C153 (pinned once, in a table),
  C116 (no id in a user's text), C137 (no test on a wall clock), C228
  (a session's live run), C59 (PoE2 has no stash).
- #706's comment: six things #635 left in this code.
- CI: `TEMPLATE.md`'s three commands.

## Decisions

1. **The league whole is settled where the place is**, in
   `Account::requested`. Words naming neither facet resolve their
   place over every realm the characters' endpoints take, then become
   both facets, or the characters alone in a realm with no stash. So a
   store holding only PoE2 characters answers a bare `acq refresh`. A
   plan's basis carries the facets chosen, and a plan file naming
   neither is still refused. The terminal spells both facets as the
   bare command.
2. **No age means all of it**, on a league too. The help and the MCP's
   text say what goes on after an interruption: `--never-fetched`, or
   `--older-than`. An agent's loop of plan and apply closes only under
   an age, and the MCP's text says that.
3. **Files.** `--plan=FILE` still renders a reviewed plan and
   `--apply=FILE` still applies one, as one round. Bare `--apply`,
   `--to-end`, `--all`, `--tabs`, `--characters` and `--deep` go, with
   no alias. An age or a budget beside a file is refused.
4. **What goes now and what waits for #707.** Apply's check of the
   policy's revision goes, with its two refusals (C44 as amended), so
   an older plan file that names one applies as it is. The policy's
   compile, the old selection's, their types and the basis members
   that name them stay for #707, which moves the plan's schema once.
   Anything else that loses its last caller is deleted here.
5. **Offers.** Every offer that starts a refresh is a request
   (`Way::Refresh`) or a reviewed file's apply; the ways that named
   the policy's plan and the old `--all` go. `shop render`'s stale line
   offers the league's request at the policy's own window, and its
   count is that request's. The policy's own answers offer no refresh.
6. **The live-run driver** (`tools/tracer-rung.sh`) takes the age it
   closes under, `--older-than D`, required live, and after `--` the
   words of one refresh request (`tabs ID --pages`), the league whole
   with none. It refuses an age, a budget, `--plan` or `--apply` among
   those words. The empty plan's apply is the plan file's. Its bound,
   its ceiling and its stop do not change. Its breakers and the
   live-run skill change with it. No live run is owed: no send path
   changes.
7. **The window's clicks** are `POST /update`, in one of four bodies:
   the address (Update); the address with a head's `place` and `fetch`
   sent back as the row carried them; a league, its realm and name; an
   offer's number. `/keep` goes. `Refreshes` in the verbs says which
   request each is, and a `Round` is driven by a `Requested` alone.
   - **A head's control** is a button at the end of its row, which
     toggles nothing. The window crate says which it is and its label:
     `pages` for a map or unique tab (`holds_pages`, fetched or not),
     `tab` for any other tab and for a page, `character`; none on a
     folder or on By Item's head.
   - **An offer** is held by `Refreshes`: a number, the request, its
     count and its words, never a plan. A `pages` click makes one, and
     so does an Update whose first round is `After::Done`, of the league
     with no age; each compiles offline and starts no daemon. Its words
     name the league and the game, and call the count what is listed
     now: a never fetched map or unique tab's pages are unknown, and it
     says they follow. The next click that asks for a refresh ends it,
     and no reading does. Its button compiles again: another count sends
     nothing and is offered again, and a number not standing is refused.
   - While the window's own refresh is open, each of the four answers
     with that one and starts and offers nothing.
8. **#706's comment.** Search's count of never fetched tabs, where it
   offers `acq tabs --never-fetched`, is of the tabs that command
   lists, its pages said apart; `request_awaiting`'s sentence is true
   where another job holds the listing; `holds_pages` is the one
   spelling outside the mock; the door grep names the request's
   planner functions; one path drives rounds. The bare lists' league
   is #707's.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-verbs/src/refresh.rs crates/acquisition-verbs/src/refreshes.rs crates/acquisition-verbs/src/first.rs crates/acquisition-verbs/src/onward.rs crates/acquisition-cli/src/plan_cmd.rs crates/acquisition-desktop/src/main.rs`:
  the rulings these cite.
- `git grep -nE 'plan_refresh\(|plan_selection\(|compile_selection\(|\.compile\(|\.plan\(|plan_after\(|\.remaining\(|round_to_end\(|\.round\(|\.rounds\(|keep_league\(|uncovered_tabs|Asks::(Policy|Selection)' -- crates`:
  every road to the old compiles, wrappers and tests included.
- `git grep -nE 'Way::(RefreshPlan|RefreshAll|RefreshApply|Refresh)\b|Replan|Policy(Gone|Moved)|check_spendable' -- crates`:
  the offers and the refusals.
- `git grep -nE '"--(to-end|apply|plan|all|tabs|characters|deep)|"selection"|refresh_plan' -- 'crates/*/tests' 'crates/*/unit'`:
  the tests that start a refresh the old way.
- `git grep -nE '/keep|FirstRun|\.keep\(|\bkeeps\b|revision' -- crates/acquisition-desktop crates/acquisition-verbs/src/first.rs crates/acquisition-verbs/tests`:
  the first run's write.
- `git grep -nE 'acq refresh|refresh --|refresh_plan|policy (set|keep|show)|--to-end' -- README.md .claude/skills tools CLI-REFERENCE.md MCP-REFERENCE.md`:
  the words and the driver; the references are regenerated.

## Done when

- #706's own lines. Its clicks are one table in the verbs' tests, each
  row a click and the request `acq refresh`'s own words read to; the
  offer's life (made, kept through readings, ended by a click, counted
  otherwise, not standing) is tested there, and the page's button in a
  browser once.
- A bare refresh over a store holding only PoE2 characters runs, and
  over two leagues is refused with a command for each.
- No production code outside `acquisition-plan` calls
  `plan_refresh` or `plan_selection`, and `tools/arch-check.sh` refuses
  a frontend the names of the planner's request functions.
- Every offered command parses (the CLI's offers table), and no answer
  offers a flag or a field this step removed.
- `tools/tracer-rung.sh --mock` closes its loop, for the league whole
  and for one tab with `--pages`, and `tools/tracer-rung-breakers.sh`
  passes.
- The commit that deletes a test names what holds its property (C154).
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- `acq policy`, its three tools, its storage, its place in the bare
  lists, the schema, and `shop render`'s other policy words: #707.
- What #702 asks of the window: counts still to come, whose league a
  line is of, a list that moves. Add no line that leaves by itself.
- The protocol's wire and the daemon. A stash-only league reached from
  the window after its first download.
- A live run.

Rules and Report: `TEMPLATE.md`.
