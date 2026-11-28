75b9cb88 — the fix-round done-when is incomplete: scope descriptions still contradict the corrected answers.

- **P3 — [describe.rs:233](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-search/src/describe.rs:233), shapes 1 and 3:** The shared answer description still defines scoped listing age using lists outside the selected places; the sibling `never_fetched_by_type` description at line 241 likewise claims a realm-wide denominator. **Concrete input/reading:** the new fixture’s stash-only request with `league=Standard` returns `list_seen=100`, while the description implies 10 by including the character list; selecting only never-fetched `t3` counts that place alone despite the documented realm-wide span. Both share one cause: the descriptions were left behind when scope-dependent behaviour and terminal wording changed. **Fix rule:** describe listing provenance and coverage over the selected places when present, retaining the existing realm-wide rules otherwise; update the sibling [Coverage field doc](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-store/src/coverage.rs:90) and pin the shared description.

Execution evidence—tests and gate—was **not verified**; this was a read-only source review as requested.

Nitpicks for unlikely cases: none; the finding concerns wording available to ordinary users and agents.

Brief: no additional change suggested for this fix round.  
Plan: no separate change suggested.  
Prompt: nothing obstructed the review.
