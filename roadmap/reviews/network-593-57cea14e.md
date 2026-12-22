`adaaebdca^..57cea14e5` — The ruling precedes the code, and the stable mixed-policy case is fixed. The brief’s full done-when does not hold.

**Findings, most severe first**

- **P1 — `crates/acquisition-pacing/src/limiter.rs:352`.** Admission compares lane names even when two learned routes with different lane names now use the same account counter. Suppose two routes for Alice learned mixed policy `p`, then GGG reports only `Account` on the first route. That route moves to `p@alice`. The second stays on `p`, but `counted_on` still includes `p@alice` for it. With headroom and an unanswered send on the first route, the second can start after 200 ms. Admission must serialize sends known to share a counter across that transition. This takes a rare upstream scope change on a policy shared by two routes. Both routes are already learned, so the discovery exception does not cover it.
- **P1 — `crates/acquisition-pacing/src/limiter.rs:383`.** A mixed upstream policy named `p@v2` silently loses its account window on admission. `parts_of` stores Alice’s count under `p@v2@alice`, but `counted_on` strips the lane at the first `@` and looks for `p@alice`. A report with a full `Account` window and spare `Ip` capacity therefore permits another send after spacing. Derive the write and read keys from the same intact policy identity. The parser accepts this input, but the example is hand-made.
- **P1 — `crates/acquisition-daemon/src/daemon/quote.rs:106` and `crates/acquisition-daemon/src/daemon.rs:937`.** Both ETA callers count jobs ahead on the shared lane, then simulate every one as a send by the account being estimated. With Alice at 1/2, Bob at 0/2, spare IP capacity and Bob queued first, Alice’s quote and waiting-job ETA charge Bob’s send to Alice and predict a full-window wait. Preserve the queued endpoint for each simulated send so it consumes the correct account and shared counts. This affects ordinary two-account client work whenever a live route acquires a mixed policy.
- **P2 — `crates/acquisition-pacing/src/limiter.rs:767` (shape 3).** The projection returns the oldest component age, but `QuoteScope` describes the last headers seen and the CLI prints that age beside each window. If Alice’s account report is 60 seconds old and Bob just refreshed the shared IP count, Alice’s quote labels the fresh IP count “seen 60s ago.” Describe the age once as the oldest contributing observation, or preserve each observation’s age. This affects ordinary quotes after different accounts report on a mixed policy.
- **P3 — `crates/acquisition-pacing/tests/sim/mod.rs:608` (shape 2).** The reached-state check reads hits from a report but the limit and period from the initial world. After a generated reshape from 2 to 8 hits, a report of 2/8 can earn coverage for a full window at another account’s start. Use the limit, hits and period from the same observation, or inspect the server model at that start. This affects simulation evidence only.
- **P3 — `roadmap/briefs/pacing-4.md` on `test-cost`, “Done when”.** The implementation message gives the duration and seed count but omits the requested excuse counts and mutation counts. It explicitly defers the mutation run. Record the counts against this exact tree to satisfy those criteria. This is a review-record gap.

**Cases the brief accepts**

- A second account’s discovery HEAD may overlap a shared IP counter before its route learns the policy.
- A 429 caused by one account closes the shared lane for every account.
- An accountless send keeps all reported rules under the bare policy name.
- A remap may leave an orphaned count, and another account may conservatively retain its old account part until its own report arrives.

**Not verified:** Gate, tests, seed traces, timing and mutation outcomes. This was a read-only review.

**Nitpicks:** The missing commit-message counts are a reporting nit. The hand-made `@` case is unlikely, but dropping a reported full window is substantive.

**Brief change:** Add a two-route scope-transition case and a two-account queued ETA case. The endpoint-level projection tests cannot establish either property.
