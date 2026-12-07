`768933d4^..d50e9d93` — The `values-1` done-when does not hold. A valid weighted sum can match the wrong bound, and a row can label the sum as its first term.

1. **P1 — [eval.rs:888](crates/acquisition-search/src/eval.rs#L888).** Weighted comparisons convert the exact result to `f64` before testing it. On an item with `ilvl=1`, the client query `sum(100000000*sum(100000000*ilvl), ilvl)=10000000000000000` matches even though the sum is `10000000000000001`. The sort retains the distinction. Compare the bound and the result without losing a unit, and preserve that distinction in the reported value.

2. **P1 — [eval.rs:1694](crates/acquisition-search/src/eval.rs#L1694), shape 2.** The row renderer takes the first evidence value’s name as the name of the whole cell. On an item with `ilvl=80`, `--sort 'sum(2*ilvl)'` therefore prints `sorts by ilvl 160` and consumes the evidence that `ilvl` was 80. The search test checks the JSON scalar and misses what the player reads. Render the cell under its requested key and keep the first term as evidence. [Rendering caller](crates/acquisition-search/src/words.rs#L649)

3. **P1 — [tree.rs:978](crates/acquisition-search/src/tree.rs#L978).** The third-level refusal converts an inner JSON weight to `Exact` before validating it. A client tree with three nested `sum_of` values, outer weights of 2 and an innermost weight of `1e34`, reaches unchecked multiplication by 100,000 while preparing the suggested correction. That panics with overflow checks enabled. Validate each operand before doing diagnostic arithmetic, or return the nesting refusal without a suggested rewrite. [Conversion](crates/acquisition-search/src/exact.rs#L296)

4. **P1 — [eval.rs:1589](crates/acquisition-search/src/eval.rs#L1589).** A representable weighted product can be reported as undecided because the multiplication overflows *before* removing the fixed-point scale. For a client expression `sum(9000000000*sum(9000000000*price.amount))` and a stored price amount of `9000000000`, the result is exactly `729 × 10²⁷`, which fits in `i128` hundred-thousandths. Its intermediate product does not fit. Cancel the scale before multiplication or use a wider intermediate so the final units determine representability. [Multiplication](crates/acquisition-search/src/exact.rs#L140)

5. **P1 — [counts.rs:429](crates/acquisition-search/src/counts.rs#L429).** The new range of per-item values reaches an unchecked addition in `--sum`. For example, with a stored price amount of `10⁹`, the term `1000000000*sum(1000000000*price.amount)` contributes `10²⁷`. Ten such terms per item over 20,000 matching items give a bucket of `2 × 10³⁸` units. Every item fits, but the bucket panics with overflow checks or wraps without them. Check accumulation for both complete values and readable subtotals, and report a bucket that exceeds the supported range.

6. **P2 — [eval.rs:1435](crates/acquisition-search/src/eval.rs#L1435).** Evidence deduplicates rendered lines by source, flags and text, losing distinct upstream occurrences. With two identical explicit `+10 to maximum Life` lines, `sum(2*"# to maximum Life")` gives 40 but shows only one contributing line. Deduplicate by occurrence identity across terms and retain both occurrences within a term. The existing row renderer already preserves that multiplicity when it receives it. [Row renderer](crates/acquisition-search/src/words.rs#L614)

7. **P2 — [search_cmd.rs:157](crates/acquisition-cli/src/search_cmd.rs#L157), shapes 3 and 6.** The new example `'sum(pseudo.total_res, 2*"T")'` is refused as printed because `"T"` has no numeric slot. The same example appears in `--sum` help, the CLI reference and the README. Use a runnable template such as `"# to maximum Life"` on all four surfaces. [Slot rule](crates/acquisition-search/src/template.rs#L171) · [README](README.md#L222)

**Execution — not verified.** The read-only review excluded builds, tests and the gate.

**Nitpicks.** The large-number cases require unusual inputs, but they produce wrong answers or panics. I would treat none of the findings as a wording-only nitpick.

**Brief and plan.** Add one rendered CLI row and one comparison between adjacent large integers to the acceptance cases. The current examples check ordinary JSON values and a small fractional result.

**Prompt.** No change needed.
