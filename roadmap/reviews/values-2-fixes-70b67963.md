`70b67963` — The fix round’s done-when holds for the reported wrong answer. Both refused-weight cases now pin `ilvl>=60 false()`. Two documentation findings remain.

- **P3 · Shapes 1 and 3 · [translate.rs:655](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/trade/translate.rs:655).** The field comment still says weights are read “before anything else of the group is decided.” The new client fixture with `min: 1`, `max: 0` and weight `0` demonstrates the opposite ordering, while the [module documentation](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/trade/translate.rs:59) still predicts an unsupported group for that weight. Keep the precedence in one place. A group with no enabled filters keeps its existing diagnostic. For an otherwise valid weighted group with an enabled filter, inverted bounds produce `false()` before weight validation.
- **P3 · Shapes 1 and 3 · [trade-catalogue-v1.toml:1198](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/reference/trade-catalogue-v1.toml:1198).** Removing “never rounded to fit” leaves the claim that a weight past four decimals is refused, which both weighted groups’ `says` fields also repeat. A pasted client literal of `1.00000000000000001` reaches `weights()` as `1` and passes. Qualify the limit as applying to the decoded JSON number, including in the [module’s numeric rule](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/trade/translate.rs:122). This needs only a wording change.

**Not verified:** Gate status, test results, and fixture regeneration. The review was read-only.

**Nitpicks:** Both findings concern wording. The first could also mislead a maintainer into restoring the ordering that caused the regression.

**Brief, plan, and prompt:** No changes suggested.
