`90175a545^..f503cc47f` — **Done-when does not fully hold.** The resolver and both adapters landed, but recovery offers, the orphan-row pin and the single-golden requirement remain incomplete.

## Findings

1. **P1 — `crates/acquisition-plan/src/pricing.rs:428–445` — Wrong answer for a league-less character.** Suppose persisted facts hold `pc/New`, `xbox/New` and a PC character `c` whose upstream listing omitted its league. `price show character/c --league New` returns `not_found` for New in every realm, although explicitly adding `--realm pc` finds it. `held_places` substitutes Standard before checking the named league, whereas `acquisition-store/src/snapshot.rs:935` includes that character in every league’s report. Preserve the Standard exception for an unnamed league while respecting actual report membership for a named one. A rare upstream state on a multi-realm account.

2. **P2 — `crates/acquisition-plan/src/place.rs:318–329`, `pricing.rs:527`, `crates/acquisition-verbs/src/refusal.rs:667–685` — Recovery offers change a named coordinate.** On empty facts with a policy covering Settlers, `price list --league New` offers a Settlers refresh. With facts in `pc/Standard` and `xbox/Big`, an orphan `price show item/gone --league New` offers statuses in Standard and Big. The CLI test at `price_json.rs:1870–1887` even requires an Xbox offer after explicitly requesting PC. These paths share the loss of the original request’s constraints when constructing recovery offers. Retain named coordinates through refusal construction and distinguish an explicitly authorized alternative lookup from repeating the request. Ordinary accounts with multiple leagues, stale addresses or a newly configured policy can encounter this.

3. **P2 — `crates/acquisition-plan/src/pricing.rs:529–543`, `crates/acquisition-verbs/src/refusal.rs:667–685` — Shape 5.** The `not_found` path still prints and offers every place holding the target without a bound. Given a tab held in eleven leagues and `price show tab/pc/t --league Missing`, both the message and offers enumerate eleven places, bypassing the new ten-place rule. Apply the same bound and continuation to both representations. This needs an unusually widely repeated target, readily constructed in a fixture.

4. **P2 — `crates/acquisition-verbs/tests/documents.rs:3651–3688`, `crates/acquisition-plan/unit/tests/pricing.rs:842–857` — Shape 2.** The two-place orphan test checks `listed_in`, while the verbs golden records three status offers without reading any resulting status. Neither establishes the done-when that each offered status actually lists the orphan and its revision. The existing CLI orphan test exercises a different, single-place case. Follow each offered status over the two-place fixture and assert the row and revision. This is a test gap affecting ordinary accounts with retained prices for removed items.

5. **P3 — `crates/acquisition-cli/src/terminal.rs:662–664,408` — Shape 6.** `acq price list --league=-` over two held realms accepts a literal league value but loses every repeat offer because the generic command reconstruction treats any `-` value as stdin. Determine stdin use from the argument’s semantics so literal values survive replay. Hand-made client input.

6. **P3 — `crates/acquisition-cli/src/cli.rs:558,580`, `crates/acquisition-mcp/src/params.rs:402,422` — Shapes 1 and 3.** Both help surfaces and their generated references promise one request per place, although eleven places produce ten repeats and a policy lookup. State the bound and how to inspect the remaining choices on both surfaces. Accounts retaining many leagues can encounter this.

7. **P3 — `crates/acquisition-cli/tests/price_json.rs:2753–2758`, `crates/acquisition-plan/unit/tests/pricing.rs:852–857` — Shape 10.** The shared refusal wording remains pinned outside the new verbs golden, including a complete orphan message and the CLI’s several-place transcript. Keep adapter-specific rendering and replay checks while giving the shared words one golden owner. This affects maintainers whenever refusal wording changes.

## Cases the brief accepts

- A league-less character and its equipment retain Standard when pricing supplies no league.
- Disjoint known targets leave the wider candidates intact, and unknown targets do not narrow them.
- A fully specified place is read even when nothing is held there.
- An unnamed league with a named realm holding nothing can produce a refusal without a repeat offer.
- Other verbs, desktop resolution, web pages and remembered defaults remain outside this step.

## What I did not check

Execution, gate results, test counts and actual command replay — **not verified**, as requested.

## Nitpicks

Findings 3 and 5 concern unlikely inputs. Finding 6 is wording alone. Finding 7 concerns maintenance rather than runtime behaviour.

## Brief and prompt

The brief’s unconditional prohibition on changing named coordinates conflicts with its instruction to retain existing `not_found` remedies and offer every held place’s status for an orphan. It should explicitly define which recovery lookups may cross the requested scope.
