# refresh-add — `acq refresh tabs` and `acq refresh characters` (#635)

Step 1 of `roadmap/briefs/refresh-design.md`: add, with nothing old
changed. #635 holds every rule of what is built and the whole
done-when, so the design need not be opened. This brief holds the
choices that needed thought and the commands to run first. It was
answered once to its cold review, then read against the code.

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
   #706. It has two facets, tabs and characters, each absent, ids or
   a filter (an empty filter is every one), `pages`, and one age or
   none: #706's whole league is both facets. Its own reading refuses
   ids beside filter words and two ages, so the CLI, the MCP and a
   plan file refuse alike. A plan's basis gains `request`, skipped
   when absent: a revision, a selection or a request, one of the
   three. The plan's schema moves.
2. **One compile, and who is chosen is its caller's.** The old `all`
   and ids keep their folder and orphan skips, so no old plan
   changes; a filter chooses neither. The policy's `Selection` is
   not widened.
3. **No policy is read.** A request's snapshot takes the facts and
   the account's pairing check and never the policy's row, for the
   compile, each round and both spend checks: a second read in the
   store, chosen by the plan's basis. The old selection stays on
   `refresh_snapshot`.
4. **Age judges each chosen thing alone**, a page apart from its
   parent, so a fresh parent is not sent again. None keeps
   `Selected` and lists first. `older_than` goes through `by_window`
   and `listing_verdict`, called, not copied. `never_fetched` takes
   `Evidence::NeverFetched` alone, and a listing only where there is
   no basis; what it leaves has a skip reason of its own. The plan's
   head says the selection's oldest and newest fetch and its never
   fetched, from C162's derivation, in the envelope, skipped when
   absent, as the pages left out are.
5. **The filter is one function in the store over a whole row set**,
   each maker's rows given as views, answering the chosen tabs and,
   apart, their pages on record. A tab is judged by its type, its
   name and its folder's name; a page takes its parent's verdict; a
   folder and a page whose parent has no row are chosen by nothing.
   A page is a row whose parent on record is a map or unique tab,
   said once in the store for the filter and the compile. A
   character is judged by its name and the store's own class column,
   which the snapshot must carry. `tabs::Selection` wraps it.
6. **What the equality compares.** The chosen ids, before a plan's
   skips: tabs that are not pages, against a refresh without
   `--pages`; those and their pages on record, against one with it.
   Each row names its place.
7. **Rounds and the budget.** A command applies to the end:
   `plan_after` compiles the plan's request again, given what the
   command has sent, which it leaves out before it cuts (C42), under
   N less that count. With N spent it compiles once more with no
   budget, sends nothing, and says what is left. A round that sends
   nothing ends it, another job's work included: going on would send
   again what was just fetched. A budget no larger
   than the listings that compile plans is refused, saying the
   smallest that works, on a request alone. So the same command run
   again sends something new, and that command, with its N and the
   account, realm and league resolved, is what a cut answer offers.
8. **`--plan` sends nothing.** It prints one plan, as `acq refresh
   --plan` does, and offers the command without it; its `--json` is
   the plan document, which `acq refresh --apply=FILE` applies as
   one round: a request plan has no `remaining`. Without `--plan`,
   `--json` is the rounds document that `--to-end` prints.
9. **Place.** A new derivation in the store, a place at a time: a
   live tab, or a character that was fetched. The two commands, the
   MCP's request and the first run's `arrived` read it; nothing else
   does. A request's refusal has words of its own, none of a policy.
10. **Words** are #635's; the design left unsaid a character's
    `--not-` forms, `--expand`, and the lists' age on the MCP. The
    MCP's first turn's bound rises to the next 1,000 over its
    measure, and the request's shape is `describe`'s. Where an old
    sentence is false of a request it gains an arm, its old text
    untouched.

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
  unedited, but for the schema's number and a new member's line in a
  struct literal, no assertion changed.
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- The bare `acq refresh`, the old flags, the MCP's `selection` and
  no-selection plan, its policy tools, the window, `acq policy`:
  #706 and #707. If a rule cannot be built without changing one,
  stop on that rule and say so.
- The protocol's wire and the daemon. PoE2's stash.
- Any read resolving by the new derivation but those decision 9
  names; any existing answer's offers; the frontends' door grep.
- A saved filter, a filter by level or league, an order of fetches.

Rules and Report: `TEMPLATE.md`.
