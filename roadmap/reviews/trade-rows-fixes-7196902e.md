`7196902e` — The fix round’s done-when does not fully hold. The commit explains the retained Quality behavior above zero, but its change below zero also alters the ruled behavior of requirement filters.

- **P1 · Shapes 1, 3.** [translate.rs:1625](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/trade/translate.rs:1625) applies Quality’s nonnegative-maximum condition to all four requirement filters. For client input `req_filters.lvl = {"max":-1}`, a stored item with no level requirement previously matched. The new fixture expects it to fail and labels that answer `exact`. The catalogue records the owner’s ruling verbatim, “No requirement meets any maximum,” and all four requirement descriptions still promise that behavior. Preserve it for requirements and pin the negative-maximum Quality case separately. [Owner’s ruling](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/reference/trade-catalogue-v1.toml:463) · [Regression fixture](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/tests/trade-translate.toml:1505)
- **P3 · Shapes 1, 3.** [trade_dps.rs:12](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/tests/trade_dps.rs:12) still describes the physical mean as “within one” of the upstream figure. A difference of 2.2 DPS at two attacks per second is 1.1 damage per hit and lands in the test’s one-point bin. Qualify the module comment and test name with the half-point rounding used by the assertion, as the revised catalogue note does.

**Not verified** — Gate status, test execution and golden regeneration. The review was read-only.

**Nitpicks** — The DPS test wording is a nitpick. A negative requirement maximum is unusual, but the changed result is reported as exact.

**Brief, plan and prompt** — The fix-round criteria were clear.
