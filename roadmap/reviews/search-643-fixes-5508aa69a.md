`5508aa69a` — The fix round’s done-when is partly met. Two findings are fixed and pinned, one is explicitly declined with a reason, and the damage-name finding remains partly open.

## Findings

- **P3 — `crates/acquisition-search/src/pseudo.rs:1139` — Shape 1.** The fallback recognises only unknown names ending in ` Damage`, although the comment at line 1043 promises uncertainty whenever GGG names the damage otherwise. With upstream input identical to the new `odd` weapon except for `[Void] Damage (Local)` in place of `[Void] Damage`, the search returns 15 DPS and reports elemental and chaos damage absent. Recognise plausible qualified damage names under the same uncertainty rule and pin that case, or establish and document why the suffix is sufficient. This is a hand-made counterexample. No observed PoE2 weapon establishes its frequency.

## Cases the brief accepts

- PoE2 quality normalisation remains undecided because the recorded calculation comes from the PoE1 trade site.
- Unseen property families remain undecided even on items that would ordinarily lack them.
- The commit explicitly declines PoE2 duplicate-reading validation because the shipped table has no collision and two fields may legitimately share a PoE2 property.

## What I did not check

Execution, gate results, test counts and observations from the owner’s store were **not verified**, as requested.

## Nitpicks

The qualified damage-name case is a nitpick given the available upstream evidence.

## Brief and review prompt

The brief would benefit from specifying which property-name patterns constitute evidence of an otherwise unrecognised damage range.
