`767ceebda^..34cb64144` — **The fix round’s done-when does not fully hold.** The six previous findings are addressed or explicitly declined, but the new refusal paths leave gaps.

## Findings

1. **P2 — `crates/acquisition-plan/src/pricing.rs:241–259` — Shape 1.** A refused write offers ten read-backs without saying how many places it omitted. The persisted facts in `place.txt:1042` hold `tab/pc/both` in eleven leagues, yet the conflict contains neither `total` nor `left_out`, and its words omit the eleventh place entirely. The orphan write at line 1125 has the same defect for pricing statuses. Apply the existing `Places` counting rule to write read-backs, including blind refusals. Real accounts with many leagues can encounter this, particularly with orphan prices.

2. **P2 — `crates/acquisition-plan/src/pricing.rs:427–428,450–474` — Shape 1.** The new rule for targets held apart applies only when resolution returns `Found::Several`. With the fixture’s two disjoint tabs, `acq price list --in tab/pc/Settlers-1 --covered-by tab/pc/Standard-1 --league Settlers` reaches `not_found` for the second tab instead of `refused` with both locations. The client supplied a league, but the persisted targets remain disjoint. Apply decision 4 consistently or explicitly limit it to unresolved requests. Ordinary multi-league accounts can encounter this when combining filters.

3. **P3 — `crates/acquisition-verbs/tests/documents.rs:3796–3797` — Shapes 1, 2.** The loop described as sending every offer returns success immediately for `PriceSet` and `PriceClear`. For example, the new no-facts clear case at `place.txt:1213` checks no execution of its sole offer. Replay writes against isolated copies of the fixture, or narrow the brief and test documentation to read offers and identify the separate write pins. This affects test coverage.

4. **P3 — `crates/acquisition-plan/src/pricing.rs:177–183` — Shape 6.** A stale write against a readable persisted row at `i64::MAX` still offers a retry at that revision, which the store must refuse because it cannot increment the revision. The existing `a_price_at_the_last_revision_is_refused_in_the_prices_words` demonstrates the terminal state. Suppress retries that cannot advance the revision and explain why. Only a hand-made persisted state is realistically affected.

5. **P3 — `crates/acquisition-verbs/tests/documents.rs:3990`, `crates/acquisition-cli/tests/price_json.rs:579`, `crates/acquisition-mcp/tests/pricing_tools.rs:969,1291` — Shape 10.** The new shared show-offer sentence is again asserted verbatim across three crates despite the verbs golden holding its wording. Rewording `its row and what covers it` requires coordinated edits. Keep adapter-specific request, argument and tool assertions, leaving shared wording to its golden. Maintainers encounter this on wording changes.

## Cases the brief accepts

- A league-less character is readable in a supplied league even when its realm holds none.
- Without a supplied or held league, the refusal explains what to supply and omits the unusable show.
- An alternative show may cross the requested place, and an explicitly described search may span every realm.
- A write whose facts cannot be read offers no factual read-back.
- Ten direct place offers followed by an expanded policy lookup are accepted, provided omissions are counted.
- Keeping `covered` is justified. The locally available `origin/main` has no serialized place field named `named`.
- Other verbs, web pages, remembered defaults and protocol changes remain outside this round.

## What I did not check

Execution, command replay, test counts and gate results — **not verified**, as requested.

## Nitpicks

Findings 3 and 5 concern test maintenance. Finding 4 requires an effectively unreachable revision count.

## Brief and prompt

Decision 4 should specify whether an explicitly named place takes precedence over the disjoint-target refusal.

The review prompt otherwise presented no obstacle.
