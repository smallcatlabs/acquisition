# refresh-design — A refresh fetches what its request names

A Fable design, 2026-12-26, from the owner's words of that day and
#635, answered once to its cold review
(`roadmap/reviews/refresh-design-brief-2132583c.md`). The owner rules
it before a ruling is recorded or a step starts (C173, a step's six
moves); each step then has a brief of its own.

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
reads a stored sync policy. Over one snapshot at one time, the tabs
or characters a list verb counts under a filter, before its display
limit, are those a refresh under that filter selects, before its
budget.

## Inputs

- Stand: C38 (plans are binding), C39 (the planner plans, the store
  gives neutral snapshots), C42 (a plan is cut where it is compiled),
  C53 (a list's display limit), C111 (each request spent once), C235
  (an unnamed place is the only one held). No step changes the
  protocol's wire or what the daemon does; a step that finds it must
  stops (C170, the wire is asked first).
- `crates/acquisition-plan/src/lib.rs`: `plan_selection`,
  `select_tabs` and `select_characters` are the compile that stays;
  `compile_tabs`, `listing_verdict` and `Evidence::by_window` hold
  the age logic it takes over; `PlanSelection` is the request.
- `crates/acquisition-verbs/src/refresh.rs`, `Opened::plan_after`:
  the round after an apply, compiled from the policy and with no
  budget today.
- `crates/acquisition-search/src/tabs.rs`, `Selection`: the tab
  list's filter. `crates/acquisition-verbs/src/first.rs`: what the
  first run counts as arrived.
- #635, #703, #704, #302, #662, #499.
- CI, as `TEMPLATE.md`'s commands read it at `51838d1af`: Gate
  (Linux) 52006923702 and Gate (Windows) 52006923672 green.

## Decisions

**D1. The request.** `PlanSelection` becomes it: tabs and characters
each none, all, ids or a filter; `pages` (today `deep`); one age
word or none. A league whole is both facets all, and its characters
alone in a realm with no stash.

**D2. Age.** A request takes one age word: `older_than` or
`never_fetched`, both together refused. With none, each selected
thing is fetched however fresh, its listing first, as a selection is
today. Under `older_than`, a thing is fetched when never fetched,
older, or disputed by a newer listing (`by_window`'s reasons, which
the plan names), and a listing when never fetched or older. Under
`never_fetched`, the never fetched alone, and a listing only where
none was ever fetched. So a second request inside its age sends
nothing where nothing was listed anew or left unfinished. A plan's
first lines say its selection's oldest and newest fetch and how many
were never fetched (C162, coverage and age).

**D3. Pages.** A page is fetched by its own id, alone, as today, or
under `pages` with its parent selected, and never by its parent's
selection alone. The parent is always fetched. A page is left out as
empty by today's rule, unchanged: GGG counts none in it and the store
holds none. The plan says the pages it left out and the items GGG
counts in them.

**D4. The filter** is one neutral predicate in the store, the lowest
crate the list verbs and the planner both link, over a view the tab
and character rows and their snapshots each give; the planner still
makes every plan (C39). Tabs: `type`, `name` (contained, any case)
and `folder` (a tab in a folder of that name; a folder is selected
by nothing), each with a `not-` form. Characters: `class`, `name`.
Several values of one word are alternatives, different words all
hold, and a `not-` word excludes last. Ids beside filter words are
refused. `tabs::Selection` becomes it. An age adds to a plan what a
newer listing disputes, which no list shows; the Goal's equality is
over the filter and `never_fetched`.

**D5. Commands.**

```
acq refresh [--realm R] [--league L] [age word]
acq refresh tabs [ID…] [filter] [--pages] [age word]
acq refresh characters [ID…] [filter] [age word]
```

Each takes `--plan`, `--max-requests` and `--json`, prints its plan
and applies to the end. A request authorizes its rounds: each is the
same request compiled again, less what the command has sent. A plan
file authorizes its own actions or fewer and is never compiled again
(C38): `--apply=FILE` and the MCP's `apply_plan` are one round, as
today. `--max-requests N` bounds the command: its rounds together
send at most N, each cut after what was sent is left out (C42), and
the answer says what it left out and the command that goes on. `acq
tabs` and `acq store characters` take the filter and the age words.
`D` is `90m`, `6h`, `2d`; the MCP's `refresh_plan` takes the request
with seconds.

**D6. Place.** A place is held where the store has a live tab,
listed or fetched, or a fetched character, so a character GGG lists
in an old league holds nothing. One derivation in the store says so,
for the resolver and for the first run's arrival; `leagues_held`
stays the wider inventory the lists read. The targets a request
names still narrow the places (C236's rule, kept). An offer of a
refresh carries the account, realm and league that were read, so the
first one runs as printed.

**D7. The window** writes nothing and sends nothing before a click.
The leagues after sign-in are its chooser. A league with nothing
fetched: `acq refresh --realm R --league L`. Update: the same with
`--older-than 1d`; where that plan is empty it says so and offers
the same without the age, with that plan's request count. A tab:
`acq refresh tabs ID`. A character: `acq refresh characters ID`. A
map or unique tab: `acq refresh tabs ID --pages`, with that plan's
count. `/keep` goes.

**D8. What read the policy.** Stored policies stay in their files,
unread; an unreadable one changes nothing. `shop render` loses what
it says of the sync policy (kept, stale, the refresh it cites) and
keeps its page rules and what it says of ages and positions. `acq
leagues --stored` says what is fetched. A backup's manifest still
reads its `policy` field. `acq policy` has two side roles:
`refusal::every_league` takes `acq leagues --stored --expand`, and
`Act::FirstRead` a verb that opens an account's intent and facts
with no daemon, which step 3's brief names. The plan's schema moves.

## Steps

Each commit keeps every command's meaning true.

1. **Add** (#635): `acq refresh tabs` and `acq refresh characters`,
   D1 to D4, the list verbs' filter, the request in the MCP's
   `selection`. They resolve by D6 and read no policy. Nothing old
   changes.
2. **Switch**: the bare `acq refresh`, the MCP's `refresh_plan` with
   no selection and the window (D7) become the league whole; the
   policy's `--plan`, `--apply` and `--to-end` and the old selection
   flags go. Answers #704; #702 is cut again after.
3. **Remove**: `acq policy`, the MCP's three policy tools, the
   policy's compile, storage, refusals and words, D8; every read
   resolves by D6. Closes #703, #302, #662, #499.
4. Later: an answer offers the refresh of its own places.

A seat sits after 3, and alpha.2 (#477) follows it.

## Rulings

Drafts; ids and registry form when recorded, each before the step
that makes it true.

- Step 1. New, plans: the owner's 1, 2, 3 and 5. New, frontends: the
  Goal's last sentence.
- Step 2. C44 (the revision check): a request authorizes each round
  compiled from it, a plan file its own actions; apply checks no
  revision. C168 (a page's writes) loses its policy clause; C232 (a
  click is a command) names D7's commands; `AGENTS.md`'s desktop row
  says read-only.
- Step 3. C236 (a request's places): the owner's 4, held as D6 says.
  C72 (pricing and the policy): the shop reports ages.

## Done when

This design is done when the owner has ruled it and steps 1 to 3 are
issues on the road, each naming this brief; the commit that puts
them there quotes his ruling. Each step's brief then takes its
acceptance from here and its "Find first" from the review's findings
12 and 13:

- Step 1: the Goal's equality, over one table of filters, for tabs
  and for characters; a plan file applied twice sends nothing new and
  is never compiled again; a budget of 1 over two rounds sends 1; an
  unreadable stored policy changes no new request.
- Step 2: a test for each click of D7, the empty Update's offer
  among them; no send before a click; no path from a refresh's entry
  points to the policy's compile.
- Step 3: no reader of the stored policy but the backup's manifest.

## Not in scope

- A saved filter; ticks on tabs or a type filter in the window.
- A smarter order, or a budget in place of a selection.
- PoE2's stash (#475); a ground-truth claim for the pages' count.

Rules and Report, for each step's brief: `TEMPLATE.md`.
