# refresh-add — `acq refresh tabs` and `acq refresh characters` (#635)

Step 1 of `roadmap/briefs/refresh-design.md`: add, with nothing old
changed. #635 holds every rule of what is built and the whole
done-when, so the design need not be opened. This brief holds the
choices that needed thought and the commands to run first. It was
answered once to its cold review.

## Goal

A refresh can be asked by what a listing carries and by age, through
two new commands and a new field of the MCP's `refresh_plan`, as one
request type the planner compiles. The list verbs take the same
filter, so a list is its refresh's dry run. The stored sync policy,
its commands, the old selection flags, the MCP's `selection` and the
window work exactly as before.

## Inputs

- C240 (a refresh fetches what its request selects, and its place is
  the store's holdings) and C241 (a list under a filter is its
  refresh), both `Unbuilt` under #635. C236 (the policy's places)
  excepts a refresh request and binds every old entry point.
- Hold: C38 (plans are binding), C39 (the planner alone plans), C42
  (a plan is cut where it is compiled, in logical requests), C111
  (each request spent once), C122 (pinned once, at the lowest
  crate), C153 (a finding joins a table), C162 (coverage and age,
  one derivation), C116 (no id in a user's text), C137 (no test on a
  wall clock), C59 (PoE2 has no stash), C232 (a click is a command).
- The last push's CI: `TEMPLATE.md`'s three commands; a red run is
  this step's first concern.

## Decisions

1. **The request is a new type**, beside `PlanSelection`, which
   keeps its shape for the old flags and the MCP's `selection` until
   #706. A plan's basis holds a policy revision, a selection or a
   request, one of the three. `PlanSelection` converts into the
   request for the compile, so there is one selection compile, and
   no old plan changes. The policy's `Selection` is not widened. The
   plan's schema moves.
2. **No policy is read.** A request's snapshot takes the facts and
   the account's pairing check and never the policy's row, for the
   compile, each round and both spend checks. `refresh_snapshot`
   reads that row for everyone today.
3. **Age.** None keeps `Selected` and lists first. `older_than` goes
   through `by_window` and `listing_verdict`, called, not copied.
   `never_fetched` takes `Evidence::NeverFetched` alone, and a
   listing only where there is no basis. The plan's head says the
   selection's oldest and newest fetch and its never fetched, from
   C162's derivation.
4. **The filter is one predicate in the store** over a view each
   maker fills from its own rows: a tab's type, name, and its
   parent's type and name; a character's name and the store's own
   class column, which the snapshot must carry. Type and class match
   whole, any case; name and folder match contained, any case. A
   folder matches nothing. A page matches when its parent does.
   `tabs::Selection` becomes the predicate or wraps it.
5. **What the equality compares.** The selected ids, before a plan's
   skips: tabs that are not pages, against a refresh without
   `--pages`; those and their pages on record, against one with it.
   A list under a filter counts its pages apart from its tabs. An
   orphan page is selected by no filter.
6. **Rounds and the budget.** A command applies to the end:
   `plan_after` compiles the plan's request again. The compile is
   given what the command has sent and leaves it out before it cuts
   (C42), so the rounds send N and no more. A budget no larger than
   the request's listings is refused, saying the smallest that
   works; so the same command run again always sends something new,
   and that command, with the account, realm and league resolved, is
   what a cut answer offers.
7. **`--plan` sends nothing.** It prints one plan, as `acq refresh
   --plan` does, and offers the command without it; its `--json` is
   the plan document, which `acq refresh --apply=FILE` applies as
   one round. Without `--plan`, `--json` is the rounds document that
   `--to-end` prints.
8. **Place.** A new derivation in the store: a live tab, or a
   character that was fetched. The two commands, the MCP's request
   and the first run's `arrived` read it; nothing else does.
9. **Words.** Tabs: `--type`, `--name`, `--folder`, each with a
   `--not-` form, and `--pages`. Characters: `--class`, `--name`,
   each with a `--not-` form, which the design left unsaid. Both:
   `--older-than D`, `--never-fetched`, `--plan`, `--max-requests`,
   `--realm`, `--league`. Ids beside filter words, both age words,
   and a word of the other kind are refused. The MCP's `refresh_plan`
   takes them as `request`, the age in seconds, beside `selection`,
   and refuses both together.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-plan/src/lib.rs crates/acquisition-verbs/src/refresh.rs crates/acquisition-search/src/tabs.rs crates/acquisition-store/src/snapshot.rs crates/acquisition-verbs/src/characters.rs`:
  the rulings these cite.
- `git grep -nE 'fn (select_tabs|select_characters|compile_tabs|compile_characters|listing_verdict|by_window|is_empty_substash|past_window)|struct (TabRow|TabSnapshot|CharacterRow|CharacterSnapshot)' -- crates`:
  the compiles, the age logic and the four rows.
- `git grep -nE 'plan_selection\(|compile_selection\(|PlanSelection|plan_after\(|basis\.selection|\.deep\b|\.compile\(|\.plan\(|\.remaining\(|refresh_snapshot\(|apply_next\(' -- crates`:
  every maker, reader and wrapper of a selection plan.
- `git grep -nE 'REFRESH_PLAN_SCHEMA|plan_schema' -- crates`: what a
  schema move reaches.
- `git grep -nE 'Characters::of|CharactersArgs|CharactersParams|Tabs::of|TabsParams|PlanParams|pages_awaiting|tabs::Selection' -- crates`:
  the two list makers and the MCP's parameters.
- `git grep -nE 'Asks::|leagues_held|fn arrived' -- crates/acquisition-plan crates/acquisition-verbs crates/acquisition-cli crates/acquisition-mcp`:
  how a place is resolved, and what "held" reads.
- `git grep -nE 'acq refresh|refresh_plan|acq tabs|acq store characters' -- README.md CLI-REFERENCE.md MCP-REFERENCE.md .claude/skills`:
  the words to add to; the references are regenerated, never edited.

## Done when

- Every line of #635's done-when is a test at the lowest crate that
  holds it. The equality is one table in the verbs crate's tests,
  which reach both list makers and the planner, and each row names
  the ids it expects.
- The policy's and the old selection's tests and goldens pass
  unedited, but for the schema's number.
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- The bare `acq refresh`, the old flags, the MCP's `selection` and
  no-selection plan, its policy tools, the window, `acq policy`:
  #706 and #707. If a rule cannot be built without changing one,
  stop on that rule and say so.
- The protocol's wire and the daemon. PoE2's stash.
- Any read resolving by the new derivation but those decision 8
  names; any existing answer's offers.
- A saved filter, a filter by level or league, an order of fetches.

Rules and Report: `TEMPLATE.md`.
