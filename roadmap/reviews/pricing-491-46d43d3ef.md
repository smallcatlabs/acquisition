`46d43d3ef` meets the static done-when checks, but the reference resolver no longer independently checks the visibility-dependent price explanation required by decision 5.

**Findings**

- **P2 · Shape 2** — [listing.rs:1692](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/src/listing.rs:1692). The reference resolver calls the same `effective` function as production, and that function now calls `Visibility::of`. Take a persisted tab fetched before its first listing, with a readable price note on an item. If the shared `unseen` branch drops the explanation that visibility is unknown, both resolvers produce the same wrong text and the report-equality property stays green. A separate example test pins this particular sentence, but the generated comparison cannot detect drift in the shared rule. Keep the reference path’s prior explanation rule independent of `Visibility::of`. The blind spot affects the property test, with no wrong user output identified in this commit. [Reference call](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/unit/tests/listing_before.rs:157) · [Existing wording test](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-plan/unit/tests/listing.rs:1231)

**Cases the brief accepts**

- An item subject carries no tab type, so an item placed in a folder reads like one at a missing tab. The planner never fetches folders.
- For a listed item whose tab visibility is unknown, `tab.public` inherits an open price’s reason and otherwise counts as absent. The next pricing step owns that behavior.
- An uncovered character item still lacks `tab.public`. An uncovered stash item takes the price’s reason.
- For a missing tab, the CLI keeps the existing “the parent tab is not on record” wording.

**Not verified** — Gate exit, both seeded search runs, and CI status. The review was limited to reading the commit.

**Nitpicks** — None. The finding concerns what the reference comparison can detect.

**Brief change** — Qualify “`Uncovered` takes the price’s reason” with “for a stash item” so the instruction agrees with the character case and the requirement to preserve behavior.
