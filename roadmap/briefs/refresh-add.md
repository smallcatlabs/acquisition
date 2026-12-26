# refresh-add — `acq refresh tabs` and `acq refresh characters` (#635)

Step 1 of `roadmap/briefs/refresh-design.md`: add, with nothing old
changed. #635 says what is built, rule by rule, and its done-when;
this brief adds what the builder must hold and the choices that
needed thought. Read both, and the design's D1 to D6.

## Goal

A refresh can be asked by what a listing carries and by age, through
two new commands, the MCP's `refresh_plan` and one request type the
planner compiles. The list verbs take the same filter, so a list is
its refresh's dry run. The stored sync policy, its commands and the
window work exactly as before.

## Inputs

- C240 (a refresh fetches what its request selects) and C241 (a
  list under a filter is its refresh), both `Unbuilt` under #635.
- Hold: C38 (plans are binding), C39 (the planner alone plans), C42
  (a plan is cut where it is compiled), C111 (each request spent
  once), C122 (a behaviour is pinned once, at its lowest crate),
  C153 (a finding joins a table before it is a file), C116 (no id in
  a user's text), C137 (no test on a wall clock), C235 (the unnamed
  place). C236 (the policy's places) and C232 (a click is a command)
  still bind every old entry point.
- `crates/acquisition-plan/src/lib.rs`: `plan_selection`,
  `select_tabs`, `select_characters` (the compile to extend);
  `compile_tabs`, `compile_characters`, `listing_verdict`,
  `Evidence::by_window` (the age logic, which stays where it is for
  the policy and is called, not copied).
- `crates/acquisition-verbs/src/refresh.rs`: `compile_selection`,
  `Opened::plan_after`, `Sent`, `remaining`.
- `crates/acquisition-search/src/tabs.rs`: `Selection`, the tab
  list's filter today.
- The last push's CI: read it with `TEMPLATE.md`'s three commands; a
  red run is this step's first concern.

## Decisions

1. **The request is a type of its own.** `PlanSelection` carries it,
   with facets none, all, ids or a filter, `pages` and one age word.
   The policy's `Selection` is not widened: a stored policy must not
   start to accept a filter. The plan's schema moves, and an older
   plan file is refused as an unsupported schema is today.
2. **One tab compile, one character compile.** `select_tabs` and
   `select_characters` take the age: none keeps `Selected`, and
   `older_than` goes through `by_window` and `listing_verdict`.
   `never_fetched` takes `Evidence::NeverFetched` alone, and a
   listing only where there is no basis. Fold the policy's twins into
   them only where that changes no policy plan; otherwise leave the
   twins for #707.
3. **Pages** are `select_tabs`' rule as it stands, with `deep`
   renamed. What is new is that the plan names the pages it left
   out and the items their stubs count, per parent, in its document
   and its text.
4. **The filter lives in the store**, one predicate over a view that
   `TabRow`, `TabSnapshot`, `CharacterRow` and `CharacterSnapshot`
   each give. `tabs::Selection` becomes it or wraps it; no second
   matcher. A folder matches nothing; `folder` matches a tab whose
   parent is a folder of that name. A page of a map or unique tab is
   matched through its parent, never by its own empty name.
5. **Rounds.** A plan made from a request is applied to the end:
   `plan_after` compiles `basis.selection` again where a plan has
   one. Under a budget the compile leaves out what the command has
   sent before it cuts (C42), so give the compile that set; a
   budget's rounds send its N and no more. A plan file is one round
   and is never compiled again.
6. **Place.** The two commands resolve over a new derivation in the
   store: a place with a live tab, or a character that was fetched.
   The first run's `arrived` reads it too. `leagues_held` and every
   old `Asks` are untouched. Targets named still narrow.
7. **Words.** `acq refresh tabs [ID…]` and `acq refresh characters
   [ID…]` with `--type`, `--not-type`, `--name`, `--not-name`,
   `--folder`, `--not-folder`, `--class`, `--not-class`, `--pages`,
   `--older-than D`, `--never-fetched`, `--plan`, `--max-requests`,
   `--realm`, `--league`. `D` is a whole number and `m`, `h` or `d`.
   The list verbs take the filter and age words. The MCP's fields
   are the same names, the age in seconds.

## Find first

- `python3 -I tools/bothy.py pack --path crates/acquisition-plan/src/lib.rs crates/acquisition-verbs/src/refresh.rs crates/acquisition-search/src/tabs.rs`:
  the rulings these files cite.
- `git grep -nE 'plan_selection\(|compile_selection\(|PlanSelection|plan_after\(|fn remaining' -- crates`:
  every maker and reader of a selection plan.
- `git grep -nE 'REFRESH_PLAN_SCHEMA|plan_schema' -- crates` and
  `git grep -lE '"selection"' -- crates`: what a schema move and a
  new request shape reach, goldens included.
- `git grep -nE 'tabs::Selection|never_fetched' -- crates`: the tab
  list's filter and its callers, the MCP's among them.
- `git grep -nE 'Asks::' -- crates` and
  `git grep -nE 'leagues_held|fn arrived' -- crates`: how a place is
  resolved, and what "held" reads today.
- `git grep -nE 'acq refresh|refresh_plan' -- README.md CLI-REFERENCE.md MCP-REFERENCE.md .claude/skills`:
  the words to add to; the references are regenerated, never edited.

## Done when

- #635's done-when, each line a test at the lowest crate that holds
  it. The equality is one table of filters in the search crate's
  tests, for tabs and for characters.
- No plan compiled from a stored policy changes: the policy's unit
  tests and goldens pass unedited, but for the schema's number.
- A process test for each new command against the mock: a league's
  tabs but map and unique tabs in one line; `--older-than` run twice
  sends nothing the second time; `--pages` on a parent.
- The plan says the pages it left out, in a golden.
- `README.md`'s tour has a line for each command, and the references
  are regenerated.
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- The bare `acq refresh`, the window, the old flags, `acq policy`:
  #706 and #707. If a rule here cannot be built without changing one
  of them, stop on that rule and say so.
- The protocol's wire and the daemon.
- Reads other than the two commands resolving by the new derivation.
- A saved filter, a filter by level or league, an order of fetches.

## Rules

`TEMPLATE.md`.

## Report

`TEMPLATE.md`.
