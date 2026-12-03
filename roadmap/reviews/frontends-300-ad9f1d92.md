f634853e..ad9f1d92 — fix-round done-when does not fully hold: the retry-offer repair remains incomplete.

- **P3 — crates/acquisition-verbs/src/refusal.rs:519; shapes 2 and 6:** Collision detection is case-sensitive although account resolution is case-insensitive, so some retry offers remain unusable. **Persisted/client input:** an index containing `Alice#2`/UUID-A and `alice#2`/UUID-B, followed by `tabs` without a selector, offers both usernames; either retry returns `ambiguous_account`. Offer selectors must distinguish accounts under the resolver’s actual matching rules, with a pin covering case-only collisions.

- **P3 — decisions/frontends.md:15; shape 1:** Amended C121 still promises a known account without a session is refused before any daemon, with `accounts`, contradicting C3 and the code. **Concrete reading/client input:** with Alice indexed but no live session, `profile` passes the frontend, starts a daemon and receives `not_logged_in` without `accounts`. Restrict the frontend promise to index-selection failures and state separately what daemon refusals carry; add #339’s requested verbs test for a daemon’s `unknown_account` shape.

Not checked: execution, tests and gate results—not verified, as requested; unchanged upstream HTTP handling was not independently re-audited.

Nitpicks: the first finding requires an unlikely stale-index collision; the second concerns contract wording.

Brief: #374 supplies no explicit done-when. Plan: none was supplied. Prompt: no changes suggested.
