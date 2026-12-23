**1717a50ec — The fix round’s done-when does not hold.**

## Findings

1. **P2 — `crates/acquisition-verbs/src/onward.rs:849` (shapes 1, 6).** The new `in_facts` guard still offers `price show` for a removed target. A client writes a price for an item previously fetched and subsequently removed. The persisted row makes `Store::holds` return true (`acquisition-store/src/lib.rs:2719`), but the pricing snapshot excludes removed items (`snapshot.rs:1231`), so the offered read fails. Preserve `in_facts`’s existing meaning and determine offer eligibility from live membership. Pin a removed item alongside the missing-item case. Real accounts encounter this when pricing from stale inventory references.

2. **P2 — `crates/acquisition-cli/src/price_cmd.rs:75,83`, `crates/acquisition-mcp/src/server.rs:606,609` (shape 7).** Both surfaces still read the persisted policy twice when the client leaves its place unnamed. `Account::place` reads `PolicyRead::of_account` at `frontend.rs:985`, then the changed callers read the policy again. A concurrent replacement from Standard to Hardcore can resolve bare `price status` against Standard and describe coverage from the Hardcore revision. Use one policy snapshot for place resolution, holdings and offers. Ordinary bare requests take this path, although the conflicting edit requires concurrent use.

3. **P3 — `crates/acquisition-cli/tests/offered.rs:190,277–289` (shape 2).** The expanded replay checks only that `left_out` is zero, which also passes for an empty selection or all 24 tabs. The seeded world supplies twelve matching unique tabs and twelve fetched quad tabs. Assert the expanded selection’s actual membership against the twelve expected IDs, with both filters preserved. Test-only exposure in the committed row.

4. **P3 — `crates/acquisition-mcp/tests/offered.rs:88–94,119–136` (shapes 1, 2).** The new clear test exercises a replacement, but the main replay table’s price set creates `item/i-noted`, whose undo is a clear. Consequently the two tests do not replay both alternatives of the same replacement as claimed. Seed the same replacement independently for both alternatives, or extend the existing replacement test in `pricing_tools.rs:1364–1399` and remove the redundant replay claim. Test-only exposure.

5. **P3 — `crates/acquisition-verbs/src/onward.rs:475–481`, `crates/acquisition-cli/tests/offered.rs:401–414` (shape 2).** The corrected apply description has no regression pin. Restoring “this plan, applied” for a freshly compiled league would leave the replay table green because it examines the command and ignores `says`. Pin the distinction between recompilation and applying a reviewed file. Every budgeted league preview exposes the description, although the committed wording is now accurate.

## Cases the brief accepts

- The revised C238 permits a truncated job report to name the command that prints its own complete document, without a self-offer.
- A plan read from stdin has no apply offer because its input is spent.
- MCP cannot apply a newly compiled plan by league.
- An unnamed place can be resolved when an offered request is sent, including an ambiguity refusal where necessary.
- A conditional login after a 403 requires human judgment and remains in words.
- Saved-search commands requiring an ID chosen by the reader remain templates in text.

## What I did not check

Execution, gate status, test counts and `bothy.py check` — **not verified**, as requested for this read-only review.

## Nitpicks

Findings 3–5 concern regression coverage. The conflicting policy edit in finding 2 is uncommon, but the duplicate read occurs on ordinary requests.

## Brief and review prompt

The brief should distinguish historical presence from live membership when specifying whether a price target can be shown.

The replay requirement should explicitly demand the expected expanded rows and the descriptions that distinguish materially different apply operations.
