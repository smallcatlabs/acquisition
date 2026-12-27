# policy-removal — the stored sync policy goes (#707)

Step 3 of `roadmap/briefs/refresh-design.md` (D6, D8); #707 and its
comment say what is removed.

## Goal

The tool has no sync policy: no verb, tool, word, refusal or plan of
it. What a player stored stays in its file, read by nothing but the
count a backup's manifest keeps. A request that names no place takes
the only one the store holds, by one rule for reads, jobs sent by hand
and refreshes alike.

## Inputs

- Hold: C38 (plans are binding), C39 (the store is neutral), C46 (one
  meaning, every frontend an adapter), C124 (a reader makes no file),
  C151 (an unreadable row is named, never dropped), C235 (an unnamed
  place), C122 and C153 (pinned once, in a table), C154 (a retirement
  names its holder).
- No change to the protocol's wire or to what the daemon does; a build
  that finds it must stops (C170).
- CI: `TEMPLATE.md`'s three commands.

## Decisions

1. **Rulings first**, one commit before the code.
   - C236 becomes: a request's places are those the store holds a live
     tab or a fetched character in; targets narrow them as today. C240
     loses its "Unbuilt" sentence and what it says of a stored policy.
   - C72 becomes: pricing starts and changes no refresh, and the shop
     reports how old its facts are.
   - Sentences that name the policy in C44, C63, C168 and C235, in the
     plans and pricing "Not doing" lines, the plans intro and
     `GLOSSARY.md`'s *facet* are made true. C44's *Pinned:*
     loses the older-plan test, which the schema retires.
   - C36, C37 and C126 are retired lines whose holders go: each file
     that carries the reason comment is read, and the line names what
     still holds it, or says it left with the policy, as
     `bothy.py check` takes it.
2. **One resolver.** `place::resolve_request`'s candidates
   (`Store::places_held`) become every request's; `resolve` and
   `resolve_realm` read the same list, and `of_policy`, `from_policy`
   and `covered` go. One wording: "the store holds …". `leagues_held` stays the wider inventory.
   A character listed and never fetched is still found by its id or
   name, as a target.
3. **`acq leagues --stored` must be made to serve its two new roles;
   today it serves neither once the policy is gone.**
   - *Every league on disk.* It leaves out a pc league on disk that
     GGG's list does not name, an ended league, and shows none where no
     list was fetched. It lists every league held, in any realm, that
     the list does not name, `known_from` `disk`; C53's bound stands,
     each part cut apart as now. Then `refusal::every_league` offers
     `leagues --stored --expand`, and a test shows each place a refusal
     counted past its ten in that answer.
   - *Making an account's missing files* (`Act::FirstRead`). It makes
     the prices file only because it reads the policy, and every other
     store verb exits non-zero on such an account. `Account::league_list`
     opens through `Account::open`, with a comment that says why, and
     the act prints `acq leagues --stored --account X`. The existing
     tests of that act run the new line, and one deletes both files
     first.
   The MCP's `leagues` reads the same document, so it lists the same.
4. **`leagues_held` loses `policy`, `policy_revision`,
   `policy_names_realm` and `named`** wherever it is carried (`tabs`,
   `price status`, `shop render`), and the stored league list its same
   four. The text says what is on disk alone.
5. **`shop render`** keeps its rendering rules (`ShopRender::policy`,
   the `Cell` table, which is no sync policy), `facts` and
   `position_before_listing`. Every other member of `Freshness`,
   `PolicySource`, `stale_refresh` and the stale line's offer go. The
   shop's schema moves by one.
6. **The plan's schema moves by one**, and its basis keeps the request
   alone: the policy's and the old selection's members go, with
   `plan_refresh`, `plan_selection`, `Store::refresh_snapshot`,
   `uncovered_tabs` and `RefreshSnapshot::policy`. A plan file of an
   older schema is refused by the refusal that stands for one, which
   says to plan again. A test of a planner property that is written
   over the policy's compile and is still a property (cuts, order,
   spent actions, disputes) is rewritten over a request, not dropped:
   the retirement list names each test and its holder.
7. **The store** keeps `SYNC_POLICY_KIND` and its address for
   `backup::intent_held` alone. The annotation API stays general. A
   test holds that a world with a policy row, a readable one and an
   unreadable one, answers a bare read, a refresh's plan, prices and a
   backup and restore as the same world with none does, but for the
   manifest, and leaves the row as it was.
8. **Words.** A backup's text says `an old sync policy, which nothing
   reads`, only where one is there. Every other sentence names the
   intent file by what it now holds, prices (login, `accounts forget`,
   the store's held refusal, the search's basis and its busy refusal).
   The daemon's bound refusal ends "a request that selects fewer tabs
   or characters plans fewer actions".
9. **Tests and seeds.** The seeded world keeps one policy row, as an
   old store has. Error kinds, `Way`s and receipts that lose their last
   maker go, with their rows. What loses its last caller is deleted
   here, `league_notes` among it if so.

## Find first

`python3 -I tools/bothy.py pack --path` over the files a part opens.

- `git grep -nEi 'sync.?polic|SYNC_POLICY|acq policy|policy_clear|policy (set|show|keep|clear)' -- crates tools .claude .github '*.md' ':!audits' ':!search' ':!roadmap' ':!HISTORY.md' ':!*LEDGER.md'`:
  the names and the words. The same search is the removal check.
- `git grep -nE 'StoredPolicy|stored_policy|Policy(Read|State|Shown|Written|Cleared|Target|Source|Write|Gone|Moved|Stood|Show|Set|Keep|Clear)\b|PutPolicyError|LeaguePolicy|RealmPolicy|NoSyncPolicy|keep_league|entry_said|policy_said|league_notes|policy_revision|policy_names_realm|uncovered|stale_refresh|from_policy|covered' -- crates`:
  the types and their callers. `ShopRender::policy`, `PolicyRow` and
  the rate limiter's policies are other things and stay.
- `git grep -nE 'plan_refresh\(|plan_selection\(|refresh_snapshot\(|PlanSelection|REFRESH_PLAN_SCHEMA|SHOP_SCHEMA' -- crates tools`:
  the compiles, the schemas and their fixtures.
- `git grep -nE 'every_league|FirstRead|policy_line|leagues_held|places_held|known_from' -- crates`:
  the two side roles, the inventory and the held places.
- `git grep -niE 'prices and (the |its )?(sync )?policy|your policy|the policy' -- crates README.md .claude ':!crates/acquisition-daemon/src/ratelimit'`:
  sentences the first search misses.

## Done when

- #707's own lines, its "no code reads" held by decision 7's test.
- The first search finds only: the store's constants, the manifest's
  count, its text and their tests; the seeded row; `tools/`' check
  that the live-run driver writes none; retired registry lines.
- One table of places drives the resolver: a bare read, a job sent by
  hand and a refresh take the same place or meet the same refusal, over
  one league held, several, none, a league with listed characters
  alone, and each unnamed half.
- The three parts of decision 3 are tests, each failing with its part
  reverted.
- The CLI's and the MCP's offers tables parse every offer, and none
  names a verb or a tool removed.
- `tools/arch-check-breakers.sh` and `tools/tracer-rung-breakers.sh`
  pass; the breaker case "a run stores no sync policy" retires to
  arch-check's reading of the driver.
- `tools/gate.sh` is green on the step's tree.

## Not in scope

- Deleting a stored policy from a player's file, or a verb that does.
- #702 (the window while a league downloads), #477 (alpha.2), the
  design's step 4, and #659's words beyond what the one wording settles:
  its comment then says what is left.
- The protocol, the daemon past its one sentence, a live run.

Rules and Report: `TEMPLATE.md`.
