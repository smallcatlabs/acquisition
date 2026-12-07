`0f499715` — The requirement-filter regression is fixed and pinned, but the fix-round done-when only partly holds. The public Physical DPS definition still makes the claim corrected in the test.

- **P3 · Shapes 1, 3, 7.** [pseudo.rs:377](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-search/src/pseudo.rs:377) tells readers of `pseudo.pdps_q20` that mean damage is within one point of the upstream figure and reports 902 equal results among 1,095 weapons. The capture test pins 906 of 1,109 in the *rounded zero bin*. A difference of 2.2 DPS at two attacks per second is 1.1 damage per hit and still falls in the one-point bin. Remove the duplicated counts from the field definition and qualify the bound as an observation on captured listings after rounding to the nearest half point.

**Not verified** — Gate status, test execution, and golden regeneration. The review was read-only. The committed web golden’s wording matches the catalogue change.

**Nitpicks** — The sole finding affects vocabulary wording. The search result itself is unaffected.

**Brief, plan, and prompt** — The fix-round criteria were clear.
