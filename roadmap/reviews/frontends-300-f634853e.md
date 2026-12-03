f634853e — done-when cannot be established: the commit names issues #300, #339 and #374, but their text was not supplied.

Findings, most severe first. The first two share a cause: re-identifying an account by username after selection has distinguished its identity.

- **P1 — crates/acquisition-verbs/src/jobs.rs:71:** Converting every resolved selector to a username can run a job against another account. **Failing persisted/client input:** replace the index with a previously stored `Alice#1234`/UUID-B entry while the daemon holds `Alice#1234`/UUID-A, then submit `profile` selecting UUID-B; the frontend sends `Alice#1234`, and the daemon accepts UUID-A. Preserve the selected stable identity through submission; a different UUID’s live session must never satisfy it.

- **P2 — crates/acquisition-verbs/src/frontend.rs:304:** Looking ambiguous candidates up again with `index.get(name)` can replace distinct account rows with copies of the first row. **Failing persisted input:** record `(Old#1, UUID-A)` and `(New#2, UUID-B)`, then rename UUID-A to `New#2` while UUID-B’s index row remains stale; `record_login` retains both UUID-bearing entries, but `account(None)` reports UUID-A’s metadata twice. Refusal rows must preserve each matching entry’s UUID, store and login information.

- **P3 — crates/acquisition-verbs/src/refusal.rs:530; shapes 4 and 10:** Removing the daemon account remedy leaves a reachable refusal without guidance. **Failing client input:** in mock mode with an account indexed, submit `{"kind":"sleep","params":{"seconds":0},"account":"Missing"}`; the account-free branch forwards the selector unchanged, the daemon returns `unknown_account`, and the wrapped refusal now supplies neither the accounts offer nor the former hint. Preserve guidance for reachable daemon account refusals, or prevent this route before retiring its coverage.

Not checked: execution and gate results—not verified, as requested; upstream HTTP handling was unchanged and was not independently re-audited.

Nitpicks: the third finding is confined to a mock-only job and is the one I would treat as a low-priority edge case.

Brief: the referenced issue text is missing, preventing an independent scope and done-when judgment. Plan: none was supplied. Prompt: append all three issue bodies, as the repository’s review procedure requires for issue-based work.
