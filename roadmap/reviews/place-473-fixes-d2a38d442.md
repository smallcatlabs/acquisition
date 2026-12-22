`d2a38d442` — **Done-when does not fully hold.** The fix round addresses the original examples, but recovery, JSON compatibility and two test obligations remain incomplete.

## Findings

1. **P2 — `crates/acquisition-plan/src/place.rs:42` — Shape 3.** Renaming the serialized `named` field to `covered` breaks the additive JSON contract. A CLI or MCP client reading `places[0].named` from a `several_places` refusal now gets a missing field. Preserve the existing key alongside the new one, or retain its original name. Every existing consumer of that field encounters this.

2. **P2 — `crates/acquisition-plan/src/pricing.rs:542`, `crates/acquisition-verbs/src/refusal.rs:705–718` — Shape 6.** A recovery offer for a league-less character can lead directly to another refusal. Given persisted facts containing a Sony character `s` without a league and no Sony league held, `price show character/s --realm xbox --league New` offers `price show character/s --realm sony`, which `placed` refuses at line 432. Preserve the named league when determining where that character can be read. Where no league was supplied or held, explain what must be supplied instead of promising a successful lookup. Rare upstream state on a multi-realm account.

3. **P2 — `crates/acquisition-verbs/src/refusal.rs:736–750` — Shape 3.** The search offered for a missing target still discards a named league. With `pc/Standard` and `xbox/Big` held, `price show item/gone --league New` offers correctly scoped statuses alongside a search of every realm with no league constraint, as the new golden records. Preserve the named coordinate in the search or explicitly authorize and explain this additional exception in the brief. Ordinary accounts with stale addresses can encounter this.

4. **P3 — `crates/acquisition-cli/tests/price_json.rs:1851–1877` — Shape 2.** The orphan replay test can pass without the tab's row. It creates `item/gone` and then `tab/xbox/gone`, both at revision 1, and checks only the ID and revision. The item's row alone satisfies the Xbox assertion. Match the full target address, including scope and realm, or use distinct IDs. Test-only defect affecting coverage of ordinary orphan prices.

5. **P3 — `crates/acquisition-verbs/tests/documents.rs:3911–3922` — Shape 10.** The test still pins the complete shared `says` sentence already held by `tests/fixtures/place.txt`. Its hand-made example also offers `tab/xbox/nope` in PC, which `realm_of` rejects. Keep the structured request and tool assertions using a realizable target, and leave the wording to the golden. Maintainers encounter this whenever that sentence changes.

6. **P3 — `decisions/frontends.md:33` — Shape 3.** The ruling still says no offer changes a named coordinate, while the amended brief and implementation explicitly allow a target's show elsewhere. The ordinary Xbox lookup exercised at `price_json.rs:1828–1847` contradicts the registry's unconditional wording. Record the permitted exception in the ruling so the next implementation has one rule to follow.

## Cases the brief accepts

- A character whose listing omitted its league is read in each league its realm holds, with ambiguity refused.
- A league-less character in a realm holding no league requires the caller to name one.
- A fully specified place is read even when nothing is held there.
- Unknown targets do not narrow candidates, and disjoint known targets retain the wider candidates.
- An explicitly identified alternative show may cross the requested place under the amended brief.
- Only ten places are offered directly, with the remaining count and a policy lookup.
- Other verbs' resolution, desktop and web behaviour, and remembered defaults remain outside this round.

## What I did not check

Execution, gate results, test counts and actual command replay — **not verified**, as requested.

## Nitpicks

Findings 4 and 5 concern test coverage and maintenance. Finding 6 concerns wording alone. Finding 2 requires an unusual upstream state but produces a genuine failed remedy.

## Brief and prompt

The amended brief should distinguish searches from place-preserving recovery requests and reconcile its explicit alternative-show exception with the registry. The review prompt otherwise presented no obstacle.
