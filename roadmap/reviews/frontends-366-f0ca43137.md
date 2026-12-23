**f0ca43137 — The fix round’s done-when does not fully hold.** The removed-item fix leaves a consistency race and its regression test misses half the distinction.

## Findings

1. **P3 — `crates/acquisition-plan/src/pricing.rs:1150–1156` (shape 7).** The receipt reads historical presence and live membership in separate SQLite statements, so it can contradict itself. If the daemon first ingests the target between `holds` and `places_of`, the receipt reports `in_facts: false` while offering `price show`, and the CLI calls the target unknown. Derive both properties from one observation of persisted facts, preserving the rule that live membership implies historical presence. Real accounts can encounter this during a concurrent first fetch, although the timing window is narrow.

2. **P3 — `crates/acquisition-cli/tests/offered.rs:512–520` (shape 2).** The removed-item row checks that no show is offered but never checks that `in_facts` remains true. Replacing both receipt fields with live membership would pass the new cases while changing the documented meaning of `in_facts`. Assert historical presence alongside the absence of a show for `item/i-gone`, and absence of both for `item/missing`. This is a test-only gap concerning ordinary persisted removal history.

## Cases the brief accepts

- C235 permits an offered show with an unnamed place to resolve its scope when sent, including an ambiguity refusal.
- The prior policy-snapshot finding is explicitly declined with a rationale in the commit, satisfying the fix round’s disposition requirement. Concurrent policy replacement remains possible.
- The existing MCP replacement test checks the original clear request and executes the restored replacement’s clear. It is included in the gate’s integration-test binary and holds the retired test’s relevant property.

## What I did not check

Execution, gate status, test counts and `bothy.py check` — **not verified**, as requested.

## Nitpicks

Finding 1 requires an unusually timed concurrent ingestion. Finding 2 is a regression-coverage gap.

## Brief and review prompt

The brief should specify the three receipt cases explicitly — never observed, removed and live — including both historical presence and show eligibility.
