`roadmap/briefs/policy-removal.md` at `795a53faa`: a builder needs corrections before starting as drawn.

- **Decisions 1 and 4 — changes what gets built.** Removing fields from unversioned answers contradicts C53’s requirement that JSON changes be additive. `LeaguesHeld` and `LeagueListShown` in `crates/acquisition-verbs/src/leagues.rs` expose the fields being removed; the plan and shop schema bumps do not version `tabs`, `price_status` or stored `leagues`. Smallest change: record an explicit compatibility exception in the rulings commit, or specify a compatible transition.

- **Decision 5 — changes what gets built.** “Every other member of `Freshness` … go” deletes the total belonging to the position warning that remains. `Freshness::bounded` pairs `position_before_listing` with `position_before_listing_total`, and `shop_cmd.rs` prints that total; with eleven affected items, preserving only the bounded list loses the full count. Smallest change: explicitly retain `position_before_listing_total` and test the warning beyond the display bound.

- **Done when — changes what gets built.** The removal check can pass while a refusal still directs the player to the removed policy. `crates/acquisition-store/src/annotations.rs:78` says “delete it and set the policy again”; the first search misses it, its existing tests require it, and the final search finds it without any done-when condition requiring its correction. Thus the listed checks can pass while the goal’s “no … refusal” remains false. Smallest change: require classification and correction of the final wording search’s hits as well.

- **Inputs and Done when — changes what gets built.** “#707’s own lines” makes acceptance depend on mutable material outside the commit. Neither this brief nor `refresh-design.md` reproduces those acceptance rules. Smallest change: state the required acceptance rules here, or name a committed copy of the issue and the particular comment.

- **Find first, second search; Not in scope — wording.** The unbounded `covered` alternative sweeps unrelated pricing semantics, protocol fields and reference data without clearly excluding them from the deletion. Running it finds `ListingReport::items_covered_by`, the protocol’s `not_covered`, and even Cargo comments containing “discovered.” Smallest change: narrow the symbol search and explicitly exclude pricing inheritance, protocol coverage and governed reference data from scope.

- **Find first, third search — wording.** The command described as finding schemas “and their fixtures” misses literal schema stamps and fixture paths. It does not find `reference/shop-render-schema-5.json:2` (`"schema": 5`) or its path in `unit/tests/shop.rs:1033`. Smallest change: add a fixture-discovery command covering `plan_schema`, literal schema fields and `shop-render-schema` paths.

- **Decision 3 — wording.** The claim that “every other store verb exits non-zero” is an unsupported tree census and is false as written. `store_cmd::status` calls `account.facts()`, whose `facts_door::make_current` path creates missing facts without opening intent. Smallest change: replace the census with the requirement that the offered initialization command create both missing files, and name the command for discovering its callers and tests.

What I did not check: builds, tests, breakers, the gate and project scripts, because this review expressly permits reading only. I ran all five concrete “Find first” searches against `795a53faa`, adding the commit argument.

The brief’s external acceptance reference prevented a complete commit-only assessment. The prompt itself caused no difficulty.

Issue #707 and its comments remained unread: network access failed, and the approval system rejected the subsequent read request with “approval request failed.”
