`df1bf4b1` — The commit addresses all four prior findings. The three behavioral fixes have direct fixtures, and the count lives in one assertion. Two documentation findings remain.

- **P3 · Shapes 1 and 3 · [trade-forms-v1.toml:65](crates/acquisition-search/reference/trade-forms-v1.toml#L65)** — The header says every opposite form outside the `increased`/`reduced` pair is summed and labelled. The new Sap fixture shows the exception: for client `min: 1`, the stored line `Always Sap Enemies in Chilling Areas` contributes no number and is excluded by the alternative reading. The commit message overstates the converse when it calls a bound exact whenever all forms are summed. The [`more`/`less` fixture](crates/acquisition-search/tests/trade-translate.toml#L1600) sums both forms and remains ambiguous. Describe sum eligibility and fidelity separately.
- **P3 · Shape 1 · [trade-forms-v1.toml:74](crates/acquisition-search/reference/trade-forms-v1.toml#L74)** — The new measurement pointer says it counts “stats a bound labels.” The assertion counts **category/id pairs** for the client filter `min: 1` in an `and` group. The Sap id contributes two pairs, `explicit` and `implicit`, and a maximum-only filter has no alternative reading. Keep the pointer and name its unit and filter.

**Not verified** — Gate status, test execution, regeneration and measured totals. The review was read-only.

**Nitpicks** — Both findings concern wording. I found no behavioral regression in the changed paths.

**Brief** — Decision 4 should use the distinction the fix implements: whether the sum can read the opposite form’s number.
