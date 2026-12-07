`1cc5a964..5b129899` — The fix round’s done-when is only partly met. The CLI and generated-sum tests address both P2 findings, but the revised field check rejects a valid numeric comparison and the window still duplicates a wording check.

- **P3 · Shapes 1 and 2 · `crates/acquisition-search/src/trade/translate.rs:1067`** — `between` validates the field by asking whether the item *has* it, which follows different rules from a numeric comparison. For caller input `between("pseudo.adds_fire.avg", Some(Number::Int(11)), None)`, the new check rejects `.avg`, even though `pseudo.adds_fire.avg>=11` is a valid query already exercised in `tests/ranged.rs`. Conversely, `has:priced` succeeds, so reversed bounds on the presence-only field `priced` return `false()` when an ordered comparison would give an error. Validate the numeric comparison before simplifying reversed bounds, and pin both cases. The current window supplies `pseudo.cdps`, so its control does not encounter this regression.
- **P3 · Shape 10 · `crates/acquisition-window/tests/fold.rs:505`** — For the client edit `min=200, max=100`, the preceding assertion already requires the window to forward the search notes exactly. The extra `contains("site")` check repeats a search-layer assertion and can reject unrelated wording such as “opposite.” Keep the window’s forwarding check and the search test’s exact expected notes. Both substring checks can be removed.
- **P3 · Shape 11 · `crates/acquisition-cli/tests/search_json.rs:2191`** — The test comment explains the command by referring to “the brief,” leaving a historical reference in code. Keep the command and its expected result, which explain the test on their own.

**Not verified** — CLI execution, generated runs, mutation checks and the gate. The review was read-only.

**Nitpicks** — The duplicate wording check and the brief reference. The field check is a reproducible API regression, though the current window does not trigger it.

**Brief, plan and prompt** — The amended brief identifies the fixture and expected artifacts clearly. No change to the plan or review prompt is needed.
