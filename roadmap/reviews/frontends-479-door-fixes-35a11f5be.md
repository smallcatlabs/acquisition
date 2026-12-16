`35a11f5be` fixes the reported swapped-file case in both search openers and consolidates the refusal wording, but the fix-round done-when is only partly met. The regression test stages a different persisted state, and a generated continuation can fail for valid client input.

**Findings**

- **P1 — `crates/acquisition-verbs/src/frontend.rs:732`, shape 1.** The identity check covers `open` and `open_read_only`, but `policy_shown` at line 814 and `league_list` at line 832 combine intent and facts through separate opens. Put B’s valid facts database at A’s indexed path and ask for A’s league list. The result can show B’s holdings alongside A’s policy. Check identity wherever an account supplies facts for such a read, preserving `policy_shown`’s existing ability to return A’s policy with holdings marked unavailable. This requires a hand-copied or otherwise inconsistent **persisted database**. The client request is ordinary.
- **P2 — `crates/acquisition-search/src/answer.rs:3400`, shape 6.** `prepare` copies an admitted account name into outgoing requests even when that name needed a separate selector to disambiguate it. With `Alice#1` and `Alice#2` indexed, select `Alice#1` by ID and submit a paginated **client request** naming `alice`. The first page succeeds. Its printed continuation says `--account alice`, so replay fails at account selection before the token is read. A standalone continuation or route must identify the selected entry on its own. Pin replay of the emitted command for this case. Real multi-account users can meet it whenever they submit a shared short name alongside an explicit selection.
- **P3 — `crates/acquisition-verbs/tests/documents.rs:847`, shape 2.** The test records A’s profile, then inserts B’s profile into the same file. Profiles are keyed by UUID, so the refusal sees `[A, B]`. A check that rejected multiple identities but accepted a sole foreign identity would pass this test and reintroduce the reviewed defect. Stage B as the **only** persisted identity at A’s path and retain the same-ID rename as the success case. This is a test defect affecting coverage of a rare hand-copy failure.
- **P3 — `crates/acquisition-verbs/src/frontend.rs:737`, shape 4.** The new `store` refusal identifies the conflicting file and accounts but gives the person who encounters it no recovery action. For the hand-copied database above, direct the user to restore the selected account’s matching facts from a known-good backup while preserving its intent file. This wording is encountered only after persisted state is inconsistent.

**Cases the brief accepts**

- A shared incoming name is admissible when the explicitly selected account is among its matches. The continuation finding concerns replay after that explicit selection has been lost.
- MCP selects by the incoming request’s account. Desktop and places-page searches supply no independent client account to compare.
- Resolver precedence, `--rebind`, and the remaining command printers are deferred. The 121 changed golden lines across 16 files change only the account argument.

**Execution** — Gate, seeded search runs and CI **not verified**, as requested for this read-only review.

**Nitpicks** — Only the recovery wording. The missing single-owner fixture protects against a wrong-account answer despite the rarity of the underlying state.

**Brief** — Distinguish the words accepted under an existing account selection from the selector a generated command needs to recreate that selection.
