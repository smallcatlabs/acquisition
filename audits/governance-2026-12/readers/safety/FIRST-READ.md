# First read, from the raw record (2026-12-22)

Written before opening anything under `audits/` but this lens's brief
and COMMON.md, and nothing on another branch. Issue comments that
quote audits had been read (#458, #252, #329).

1. The wire record is clean and that is the first fact. `RUN-LEDGER.md`:
   69 rows, 6,933 sends (`ledger.py`), no 429 and no Cloudflare block in
   any row. So every rule about what happens after a 429 or a block is,
   for the Rust daemon, untested by GGG. The one block (N2, July 2024)
   was the C++ app's.
2. What did go wrong on the wire was another family: 4xx answers the
   daemon kept producing or kept sending into (3 x 401 on 2026-08-23,
   403 on `/profile` and `/league` on 2026-08-30, 90 x 400 on
   2026-11-18, 6 x 404 on 2026-12-12), and dead refresh tokens (four
   times). Each led to a mechanism, not to a sentence.
3. What did go wrong for a user (the owner is the only one) was intent
   and history: the live driver overwrote his sync policy in run after
   run from 2026-09-07 to 2026-11-18 as a "known gap"; no verb could
   make a backup until 2026-11-27, while a ruling said backup existed.
4. The strongest barriers are few and structural: one crate with the
   HTTP client, one step a send starts through, one lock per OS user,
   the build deciding its provider. They were nearly all rules before.
5. By my sorting (`classify.py`) 51 of 181 live rulings stand directly
   on a hazard, 29% of the bytes. Four of the 51 are pinned to nothing:
   the unsanctioned surfaces (C79), no posting (C120), the self-hosted
   runner (C155), outside text is data (C221).
6. Suspicions to test: the actor rules (who may start a real daemon)
   carried less than they cost; the process rules did not dilute safety
   on the wire but the wire was never held by text; hazards nobody wrote
   down (GGG's private mail quoted in a public repository; forks under
   one registration) have no barrier at all.
