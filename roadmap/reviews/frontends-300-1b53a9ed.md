f634853e + 1b53a9ed — fix-round done-when does not fully hold: account identity is still lost on some selection paths.

The findings share a cause: distinct account identities are reduced to usernames after resolution.

- **P1 — crates/acquisition-verbs/src/jobs.rs:74; shape 2:** Preserving explicit UUID selectors leaves implicit selection able to run against another account. **Persisted/client input:** the daemon holds `Alice#1234`/UUID-A, the replaced index contains only `Alice#1234`/UUID-B, and the client submits `profile` without an account selector; the door picks B but sends the username, which the daemon accepts as A. Submission must preserve the resolved UUID wherever available, with a pin covering the mismatched index/session case.

- **P2 — crates/acquisition-verbs/src/refusal.rs:521; shapes 3 and 6:** The duplicate-name state repaired in the refusal rows still produces identical, unusable retry offers. **Persisted/client input:** the fix’s two `Alice#2` entries have different UUIDs; requesting `tabs` without a selector offers the request twice as `Alice#2`, and either retry returns `ambiguous_account` again. Each offer must select its specific account, using its UUID when the username cannot distinguish it.

- **P3 — crates/acquisition-verbs/src/frontend.rs:310; shape 2:** Reconstructing ambiguous candidates by username can include an entry that never matched the selector. **Persisted/client input:** entries A and B retain keyring alias `Old#1`, with current usernames `New#1` and `Other#2`; entry C also has username `New#1` but lacks that alias. Selecting `Old#1` matches A and B, yet the username filter returns A, B and C. The resolver must preserve the actual matching entries through refusal construction.

Not checked: execution, tests and gate results—not verified, as requested; unchanged upstream HTTP handling was not independently re-audited.

Nitpicks: the third finding requires an unlikely combination of retained aliases and duplicate usernames.

Brief: the original issue bodies were absent, so their original done-when could not be independently assessed; the fix round was judged against the saved review. Plan: none was supplied. Prompt: append the issue bodies when requesting assessment of the original issue scope.
