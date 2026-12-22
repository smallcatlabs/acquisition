`157525290^..d6f2bcd2d` — The four prior findings are addressed, but the fix round’s done-when is not fully met.

## Findings

- **P3 — `crates/acquisition-verbs/src/refresh.rs:1390`, shape 1.** The revised guidance still promises that Update says what remains when the account has no applicable policy. A terminal can submit a successful Standard `apply` directly without a policy, as the new desktop test does for Dana. Selecting Standard and clicking Update then produces a policy refusal. Qualify the guidance by the policy requirement. This affects real accounts using direct submissions, occasionally.
- **P3 — `crates/acquisition-verbs/src/refreshes.rs:108`, shape 2.** The open-round guard now swallows the no-league refusal. With an own round open, `POST /update` carrying `{"address":""}` returns success and clears any refusal, whereas the previous handler refused it. Validate the supplied league before the open-round guard and retain the unconditional look. This requires hand-made client input because the page displays Stop while its own round is open.
- **P3 — `crates/acquisition-desktop/tests/update.rs:146–147,167`, shapes 1 and 3.** The existing test still says a no-league click reaches no daemon, although the new behavior deliberately observes one. Its empty-world socket check establishes only that none appeared. Say that the click starts no daemon. This affects maintainers reading the test.

## Cases the brief accepts

- A refresh completed between observations leaves its landed facts visible without a bar entry.
- Intent-only writes cause no discovery, preserving idle exit.
- Failed discovery remains silent until another qualifying observation.
- Historical status answers omit child counts when the daemon no longer lists the requests.
- Found refreshes omit submitter-only information about changes, spent work and remaining requests.
- Reports can accumulate until dismissal or an accepted Update.

## What I did not check

Execution, gate status, browser behavior, idle timing and the MCP first-turn byte bound — **not verified**, as requested.

## Nitpicks

The hand-made no-league request during an open round and the stale test wording are nitpicks.

## Brief and review prompt

The brief should distinguish a found `apply` from a policy-backed refresh when prescribing guidance about what remains.
