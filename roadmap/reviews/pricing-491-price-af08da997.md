`ddce2c2ea` and `af08da997` — The commits meet the brief’s static done-when conditions. The gate, seeded search runs and CI results are **not verified** in this read-only review.

**Findings**

- **P3 · Shapes 1 and 3** — [price_cmd.rs:950](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/price_cmd.rs:950) prints `in game: none` for the very ring whose preceding line says the game may state its note. With that ring alone and no hand row, [price_cmd.rs:428](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/price_cmd.rs:428) also prints `sides: nothing priced`, even though the report has one `by_game_statement.unresolved`. Both renderings turn a lack of confirmed statements into a claim of absence. Preserve the unknown game statement in the item and aggregate text, including when a more specific hand row settles the effective price. This reaches a user inspecting persisted facts from a direct tab fetch before a listing, a state the normal refresh planner avoids.
- **P3 · Shape 1** — [listing.rs:1875](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/src/listing.rs:1875) promises that a stash-list refresh “says whether the tab is public.” If the upstream response omits the tab or its missing parent, it supplies no such flag. Qualify the remedy the same way search already does, or say explicitly that the refresh settles visibility **if it lists the tab**. This requires a rare missing-tab state.
- **P3 · Shape 10** — [seat_faults.rs:2469](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/tests/seat_faults.rs:2469) copies both complete rendered lines into the transcript’s required facts, while the golden already holds both lines verbatim. A wording-only edit therefore requires changing both the test source and the golden. Keep short facts in the transcript requirements and let the golden own the sentences. This affects maintainers whenever either line is reworded.
- **P3 · Shape 1** — [shop-render-schema-5.json:367](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/reference/shop-render-schema-5.json:367) shows that the `ddce2c2ea` message misidentifies the final entry in the bounded list. The ring enters the ten and displaces `i-skip`, but `i-game` is last. Correct the account of the measurement. The fixture itself needs no change. This affects only readers of the commit record.

**Cases the brief accepts**

- Relation kinds stay stable. A `none` relation can accompany an unresolved effective price, and `manual_only` can accompany an unknown game statement.
- The game-statement count requires readable price or skip text. An unread note in a plain-named tab can leave the effective price unresolved while contributing to the `none` game-statement bucket.
- The shop blocks the ring under its existing policy. The added blocked item can displace an omission from the ten displayed examples while the full total still counts it.

**What I did not check** — I did not execute the workspace or contact GGG, as requested. The two intervening design commits were outside the review.

**Nitpicks** — The duplicated wording pin and the commit-message description are maintenance and recordkeeping nitpicks. The first two findings affect what a user would believe about the price or the proposed refresh.

**Brief feedback** — The remedy requirement should say what a refresh can establish when the returned listing actually contains the tab.
