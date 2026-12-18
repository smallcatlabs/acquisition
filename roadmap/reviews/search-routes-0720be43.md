Reviewed by a model of the author's family (a fresh Claude subagent on another model): Codex is not installed in the cloud container, and no model outside the family is offered there.

- **5c4eae4^..0720be4** (brief `roadmap/briefs/search-routes.md`): the done-when lines the commits alone can show hold. The grep finds one definition, `common::routes::members`; code lines go +440/−630; the commit message has 19 `retired X; held by Y` lines, and each Y exists and runs as a test of the crate. The lines that need execution are not verified: tests passing in the same number, the times, the fault seen caught, and the gate.

**Findings**

1. **P3, shape 2 (overcount control).** `crates/acquisition-search/tests/common/routes.rs:51`: the reader catches a route that returns more than it counted only through the product's `Asked::answer` `before` filter.
   - Its row limit is now the count, so the extra rows are cut. `routed.total.matched` is printed in the error but never compared.
   - The old `generated_routes::route_ids` compared `total.matched` itself and read up to the scope's size.
   - Failing reading: a count that carries `counted_at` (from the same basis) whose route matches n+1 items. `before` is None, the rows are cut to n, and the check passes.
   - Fix: also refuse `routed.total.matched != n`, and add a control to `the_route_checker_rejects_refusal_miscounts_missing_routes_and_overlap` that lowers a count below what its route returns. Today every count in that control's document is 1, and the only miscount control raises one.
   - Who meets it: only a hand-made state. Answers carry no `counted_at` on a count (B3; asserted in `answer.rs` c100).
2. **P3, shape 10 (sockets.rs `follow` retirement).** The line "retired sockets.rs follow; held by common::routes::members" names a holder that holds less.
   - The old `follow` asserted that a zero count carries no route. `routes::expected` reads a zero count that carries a route as `Some(0)`, follows it and passes.
   - Failing input: a zero bucket of the socket keys that carries a `request` now goes unremarked in `sockets.rs:413`.
   - Fix: make `expected` refuse `(Some(request), 0)` where routes were asked, or name the holder that holds it. `answer.rs`'s `the_route_property…` holds it, but for the worked corpus's term counts only.
   - Who meets it: only a test.
3. **P3 (route row order).** Assertions that compared a route's rows in order now compare sets: `answer.rs:154-166`, `pseudo.rs` (c94, c101, c215, t2, c97), `percentile.rs:645,765`, `ranged.rs`, `rows.rs`.
   - Brief decision 3 says an order check stays in its file. The commit neither keeps nor names the order these assertions pinned (the route's default order).
   - Fix: keep one ordered assertion where order was the point, or state in the message that the order was incidental and name what pins a route's default order.
   - Who meets it: only a test.
4. **P3, shape 1 (unlabelled number).** `crates/acquisition-search/tests/common/routes.rs:14-16`: "made the crate's tests more than a third slower" does not say what it counts.
   - It holds for time summed over tests (42%). It does not hold for wall clock: the commit message's own figures, 80 s to 102 s, are about 27%.
   - Fix: say "the time summed over tests".
   - Who meets it: a reader, in words only.
5. **P3 (cache key).** `crates/acquisition-search/tests/common/routes.rs:46-50`: the cache key is the request with its limit set to `n.max(1)`. A count of 0 and a count of 1 on the same route therefore share a key.
   - The second is answered from the cache with no check. If the first read 0 rows, a count of 1 whose route returns none passes.
   - Fix: key on the count beside the request, or re-check `ids.len() == n` on a cache hit.
   - Who meets it: only a hand-made state.
6. **P3 (asks twice).** `crates/acquisition-search/tests/unread.rs:651-652`: the same query is asked twice, `a` and then again inside `partitioned`. Passing `&a` removes one ask and its fresh-reading cost.

Findings 1, 2 and 5 share one cause: `followed`/`expected` trusts the count's shape instead of comparing every number it can read (the route's matched count, and whether a zero count carries a route).

**Cases the brief accepts**
- Decision 4: the rule stays out of `common::answer` because the summed time rose 42%, against a bound of a tenth. The mean arithmetic in 0720be4 checks out: 377.9 / 266.2. No finding.
- Decision 5: `common/mod.rs` changes only at the `mod routes;` line. Held.
- Decision 6: nothing under `src/` changes. Held.
- "Not in scope": the ask drivers are not folded and there are no `Answer` accessors. Respected.

**What I did not check**
- I ran nothing: not the tests, not the gate, not the off-by-one fault.
- I did not check that the two counts 0720be4's doc says the door cannot read (a vocabulary row's route under all realms; a kind counted with no route) actually fail there.
- I did not check that every route's request names `scope.realm`. `members` and `split` load the store over a missing realm as `None`, where the old pseudo, percentile, ranged and rows helpers forced `"pc"`.
- I did not check the other branch's audit records (no fetch allowed).
- The brief's report items (fault seen caught, ask-driver count, what a typed reading would save) are in neither commit. I took it that the close commit is still to come.

**Nitpicks for cases unlikely in practice:** findings 1, 2, 5 and 6. Finding 4 is words alone.

**About the brief and this prompt**
- The brief says "eighteen helpers", but its own table and the retirements carry nineteen with `common::generated::members`. Saying "eighteen file-local and the shared one" would have saved a recount.
- The brief's report goes "in the close commit", but the range has no close commit. This prompt could say whether a range that ends before its close is judged on those items.
