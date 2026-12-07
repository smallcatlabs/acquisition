`bfa29c60` — The fix-round done-when does not hold. A weighted comparison can still match the wrong bound, and two evidence paths lose information.

1. **P1 · Shape 1 · [eval.rs:891](crates/acquisition-search/src/eval.rs#L891)** — The ten-digit limit protects the computed sum, but the parser rounds the client’s comparison bound to `f64` before testing it. On the committed fixture with `ilvl=84`, `sum(2*ilvl)=168.000000000000001` matches because the bound becomes `168`. The same input with `<` incorrectly fails. Preserve the bound’s decimal meaning through comparison, or refuse unsupported precision before conversion. Pin both operators against that item. [Bound parser](crates/acquisition-search/src/parse.rs#L339)

2. **P2 · [eval.rs:1389](crates/acquisition-search/src/eval.rs#L1389)** — Compared sums call `sorted_by`, which cuts evidence to six entries, then discard its omission count before the comparison applies its own limit. For the client query `sum(2*"# to maximum Life")>0` on a stored item with six matching upstream lines, the evidence has eight entries: the sum, the term subtotal, and six lines. The comparison returns the first six and reports zero omitted. Give the comparison the full evidence and let its existing limit retain seven and report one omitted. This also affects `show --against`. [Comparison limit](crates/acquisition-search/src/eval.rs#L1066)

3. **P2 · Shape 2 · [eval.rs:1465](crates/acquisition-search/src/eval.rs#L1465)** — The row still drops the first term’s evidence when the weighted sum has no readable subtotal. Sorting the committed `big` item by `sum(3*"# to maximum Life")` makes the product incomplete, so the evidence starts with the term’s `4999999999`. The renderer consumes that entry as the cell label even though the incomplete cell already names the requested key. Consume an evidence entry only when it represents the cell itself, and pin the incomplete rendered row alongside the successful one. [Row renderer](crates/acquisition-search/src/words.rs#L649)

4. **P2 · Shapes 3, 6, 7 · [search_cmd.rs:151](crates/acquisition-cli/src/search_cmd.rs#L151)** — Both edited help entries still advertise `'sum("T")'`, which fails when copied because `T` has no numeric slot. The CLI test supplies its own copy of the corrected weighted example, so reverting the help alone leaves that test green. Use a runnable template for the sibling examples and exercise the values extracted from the rendered help. [Sum help](crates/acquisition-cli/src/search_cmd.rs#L227) · [CLI test](crates/acquisition-cli/tests/search_json.rs#L413)

5. **P2 · Shape 2 · [pseudo.rs:920](crates/acquisition-search/tests/pseudo.rs#L920)** — The range test reaches the product guard before it can exercise the finished-sum guard. On `big`, `9999 × 4999999999` already exceeds the limit. Removing only the final-total check therefore leaves this case green. The same fixture can isolate the missing boundary with `sum(2*"# to maximum Life", 2*"# to maximum Mana")`: both products fit, and their sum is exactly `10000000000`. Pin that result as undecided. [Finished-sum check](crates/acquisition-search/src/eval.rs#L1650)

**Execution — not verified.** The read-only review excluded builds, tests, and the gate.

**Nitpicks.** None. The high-precision bound is unusual, but it changes which items match.

**Brief and plan.** Reconcile the brief’s ten-whole-digit weight contract with the fix round’s four-digit limit. A client query such as `sum(10000*ilvl)` changed from valid to refused even when its result fits comfortably.

**Prompt.** No change needed.
