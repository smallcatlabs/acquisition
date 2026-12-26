# refresh-design — A refresh fetches what its request names

A Fable design, 2026-12-26, from the owner's words of that day and
#635. The owner rules it before a ruling is recorded or a step starts
(C173, a step's six moves); each step then has a brief of its own.

## To the owner, in plain words

The stored sync policy goes. You settled:

1. A refresh fetches what its request names; nothing is stored.
2. A request can choose by what a listing carries (#635) and by an
   optional age the caller gives; the tool has no age of its own.
3. A map or unique tab's pages are fetched only when asked. The tab
   itself is fetched, so its pages and GGG's item count for each are
   known.
4. A command that names no league answers for the only one the store
   holds; over several it is refused with a command for each.
5. A league is its tabs and its characters.

Three choices are mine, for you to overrule: what "holds" means in 4
(D6); `acq refresh tabs` and `acq refresh characters` now, since the
filter's flags need the two kinds apart (D5); the window's Update
passes one day (D7). You rule "Rulings" and "Steps".

## Goal

One request type says what a refresh fetches, one compiler makes its
plan, and the CLI, the MCP and the window send only that. No code
reads a stored sync policy. What a list verb shows under a filter is
what a refresh under the same filter fetches.

## Inputs

- Stand: C38 (plans are binding), C111 (each request spent once),
  C235 (an unnamed place is the only one held). No step changes the
  protocol's wire or what the daemon does; a step that finds it must
  stops (C170, the wire is asked first). One refusal sentence of the
  daemon's names the policy, and step 3 rewords it.
- `crates/acquisition-plan/src/lib.rs`: `plan_selection`,
  `select_tabs` and `select_characters` are the compile that stays;
  `compile_tabs`, `listing_verdict` and `Evidence::by_window` hold
  the age logic it takes over; `PlanSelection` is the request.
- `crates/acquisition-verbs/src/refresh.rs`, `Opened::plan_after`:
  the round after an apply, compiled from the policy today.
- `crates/acquisition-search/src/tabs.rs`, `Selection`: the tab
  list's filter. `crates/acquisition-verbs/src/first.rs`: what the
  first run counts as arrived, D6's rule.
- #635, #703, #704, #302, #662, #499.
- CI on `main` at `51838d1af`: Gate (Linux) 52006923702 and Gate
  (Windows) 52006923672 green; Breakers 51880219183 at `a75359b33`.

## Decisions

**D1. The request.** `PlanSelection` becomes it: tabs and characters
each none, all, ids or a filter; `pages` (today `deep`);
`older_than`, seconds or none; `never_fetched`. A league whole is both facets all, and its
characters alone in a realm with no stash.

**D2. Age.** With no age each selected thing is fetched however
fresh, its listing first, as a selection is today. With one, a thing
is fetched when never fetched, older, or disputed by a newer listing
(`by_window`'s reasons), and a listing when never fetched or older;
so a second request inside its age sends nothing. `never_fetched`
takes those alone. A plan's first lines say its selection's oldest
and newest fetch and how many were never fetched (C162, coverage and
age).

**D3. Pages.** `select_tabs`' rule for every request: the parent is
fetched, a page only under `pages` or by its own id, and one GGG
counts empty not at all. The plan says the pages it left out and the
items GGG counts in them. A fetched page is refreshed only by a
request with `pages`.

**D4. The filter** is one predicate in the store, the lowest crate
the list verbs and the planner both link, over a view the tab and
character rows and their snapshots each give. Tabs: `type` and
`not-type` (GGG's names, any case, several), `name` and `not-name`
(contained, any case), `folder`. Characters: `class`, `name`. Ids
beside filter words are refused. `tabs::Selection` becomes it.

**D5. Commands.**

```
acq refresh [--league L] [--older-than D] [--never-fetched]
acq refresh tabs [ID…] [filter] [--pages] [age words]
acq refresh characters [ID…] [filter] [age words]
```

Each takes `--plan`, `--max-requests` and `--json`, prints its plan
and applies to the end: `plan_after` compiles the plan's request
again, and what was sent ends it. `--apply=FILE` stays.
`--all`, `--tabs`, `--characters`, `--deep`, bare `--apply` and
`--to-end` go. `acq tabs` and `acq store characters` take the same
filter and age words. `D` is `90m`, `6h`, `2d`. The MCP's
`refresh_plan` takes the request with seconds, and its `tabs` and
`characters` the filter.

**D6. Place.** A place is held where the store has a listed tab or a
fetched character (`Store::leagues_held`), so a character GGG lists
in an old league holds nothing. With none held, the refusal offers
`acq refresh --league L` for each league listed.

**D7. The window** writes nothing. The leagues after sign-in are its
chooser. A league with nothing fetched: `acq refresh --league L`.
Update: the same with `--older-than 1d`; where that plan is empty it
says so and offers the same without the age, with its request count.
A tab or character: `acq refresh tabs ID`. A map or unique tab: that
with `--pages` and its count. `/keep` goes.

**D8. What read the policy.** Stored policies stay in their files,
unread. `shop render` says the ages of what it posts and nothing of
kept or stale. `acq leagues --stored` says what is fetched. A
backup's manifest still reads its `policy` field. `acq policy` has
two side roles that need homes: making an account's missing files
(`Act::FirstRead`) and listing every league (`refusal::every_league`).
The plan's schema moves.

## Steps

1. **Add** (#635): D1 to D5 beside the policy path, which is not
   touched.
2. **Switch the window** (D7). Answers #704; #702 is cut again after.
3. **Remove**: the stored policy, `acq policy`, the MCP's three
   policy tools, `plan_refresh`, the revision check, the not-covered
   refusal, the shop's policy fields; D6 and D8; the README. Closes
   #703, #302, #662, #499.
4. Later: an answer offers the refresh of its own places.

A seat sits after 3, and alpha.2 (#477) follows it.

## Rulings

Drafts; ids and registry form when recorded.

- New, plans: the owner's 1, 2, 3 and 5.
- New, frontends: the Goal's last sentence.
- C236 (a request's places): the owner's 4, held as D6 says.
- C44 (the revision check): a plan's authorization is its request;
  apply checks no revision.
- C72 (pricing and the policy): the shop reports ages.
- C168 (a page's writes) loses its policy clause; C232 (a click is a
  command) names D7's commands; `AGENTS.md`'s desktop row says
  read-only.

## Find first

For each step's brief:

- `git grep -nE 'SyncPolicy|StoredPolicy|SYNC_POLICY|PolicyRead|PolicySource|policy_revision|LeagueNotCovered|NoSyncPolicy|PolicyCmd|Policy(Set|Keep|Clear|Show)|set_policy\(|no_policy\(|put_sync_policy\(|keep_league' -- crates`:
  code and fixtures, by names the rate limiter's policy lacks.
- `git grep -niE 'acq policy|policy (show|set|keep|clear)|sync[ _-]policy'`:
  the words, in code, goldens and documents.
- `git grep -nE 'plan_refresh\(|plan_selection\(|plan_after\(' -- crates`:
  each compile's callers.

## Done when

- The owner has ruled "Rulings" and "Steps", each ruling stands in
  `decisions/` as ruled, and `python3 -I tools/bothy.py check` passes.
- Steps 1 to 3 are issues on the road, each naming this brief.
- Step 1's brief holds: over one table of filters, the ids `acq
  tabs` lists are the tabs its plan fetches; a league whole in the
  mock fetches every tab and character and no page; a second request
  inside its age sends nothing.
- Step 3's brief holds: the first two "Find first" commands print
  nothing under `crates`.

## Not in scope

- A saved filter; ticks on tabs or a type filter in the window.
- A smarter order, or a budget in place of a selection.
- PoE2's stash (#475); a ground-truth claim for the pages' count.

Rules and Report, for each step's brief: `TEMPLATE.md`.
