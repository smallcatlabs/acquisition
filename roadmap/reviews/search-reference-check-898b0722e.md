Reviewed by a model of the author's family (a fresh Claude subagent, Opus): Codex is not installed in the cloud container this step ran in, and no model of another family was available there.

- claude/search-reference-check@c08efd4ed^..898b0722e (the measurement and the change to R0): the brief's done-when mostly holds. The table, the time of each form, the rule's answer, the report path and the removal of the switch are all in the commit. The claim that R0 holds every generated world is not met (finding 1). The crate's tests passing and the full gate being green are not verified, since I ran nothing.

**Findings**

1. P2, shapes 1, 7 and 10. `crates/acquisition-search/tests/generated_routes.rs:189–232` builds its own generated world through `common::load`, not through `generated::fixture_with_store`.
   - So its two `proptest!` properties (lines 361 and 516) and their asks are no longer held at all: no `held_to_fresh`, and `hold_asks` is never set.
   - Several places still say every generated world is held:
     - both `retired … held by` lines in 898b0722e's message ("generated::fixture_with_store for every generated world"; "in every test over a generated world");
     - the `held_to_fresh` doc (`tests/common/mod.rs:351`);
     - the `held_afresh` doc (`mod.rs:233–240`);
     - the R0 definition in brief decision 4 ("on every generated world").
   - The measurement agrees with the commit here: the switch also set `GENERATED` only in `fixture_with_store`. So the fault table stands, but the holder named in C154's line covers less than it says.
   - A fix must either have `generated_routes::fixture` hold its load by name and call `generated::hold_asks()`, or have it call `generated::fixture_with_store`, then re-time. Otherwise, narrow the retirement wording and docs to "worlds built by `generated::fixture`".
   - The same fact is now written in six places (clippy.toml, `load_with`, `held_to_fresh`, `held_afresh`, generated.rs, the kept.rs module doc), and that is how this divergence went unnoticed.
   - Who meets it: an agent who adds or relies on a generated routes property; every gate run loses that coverage.

2. P2, shape 3. `decisions/search.md:19`: the *Pinned:* clause of C98 still says `held_to_fresh` holds "every corpus a test loads is the one derived from every row".
   - That is no longer true: a hand-written test's `load`/`load_with` is not held.
   - The commit leaves the four product doc comments alone and gives decision 8 as the reason (`src/corpus.rs:661`, `2407`, `1885`; `src/corpus/form.rs:13`; `src/price.rs:1231`). A rulings file is not product code, so decision 8 does not excuse this one.
   - Fix: restate C98's pin as where the check now runs (by name, generated worlds, shared worlds once), in the ruling's entry form.
   - Who meets it: every session that reads C98's pin as what holds the kept form.

3. P3, shape 1. Two docs claim more than the code does:
   - `tests/common/mod.rs:303–305` (`load_with` doc): "a test whose subject is the load holds what it loads by name".
   - `mod.rs:351–355` (the `held_to_fresh` doc): "the tests whose subject is a load…".

   Several kept.rs tests whose subject is a load do not hold it:
   - `a_load_reads_the_rows_of_the_locations_whose_key_moved_and_of_no_other` (line 129);
   - `a_gem_is_named_from_a_holder_in_another_tab` (292–293);
   - `an_id_of_hex_digits_and_any_other_id_are_held_alike` (334);
   - `a_page_is_fetched_when_its_own_fetch_says…` (1068);
   - `a_location_whose_digest_is_not_settled…` (1111);
   - the first load of `tables_grown_to_twice…` (873), whose doc (867) still says "Every corpus is the reference's".

   Before this commit, each of these loads from kept bytes was held whole to the reference; now each asserts one field. The proptest `every_load_over_a_moving_store_is_the_reference_whatever_was_kept` (by name, through `read_every_way`) keeps most of that property, which is why the sample found no gap.

   A fix either wraps those loads in `held_to_fresh` (cheap: these are small hand-written worlds) or drops the "whose subject is a load" sentence. Only a fault in a kept-file state that the proptest does not generate would get through.

4. P3, shape 1. `tests/common/mod.rs:236–237`: "A hand-written test's asks over a world of its own are not held."
   - A hand-written `seat_faults.rs` test that calls `generated::fixture` (lines 370, 727, 781, 818, 847, 1147) sets the thread-local mark. Any later ask over its own hand-written world is then held.
   - This means more checking, not less, so the harm is in the words only.
   - Fix: say the mark lasts for the rest of the test once any generated fixture is built.

5. P3, shape 1. The report says "The form measured is the form committed". It differs from `switch.patch` in three ways:
   - The measured mark was process-wide, and every later `load_with` in a marked process was held. Committed holds only the fixture's own load.
   - The committed shared-worlds test adds `worked_in`.
   - The mark is thread-local rather than process-wide.

   The author's re-plant of m061/h12 against the committed form (same 15 and 11 failing tests) covers the two faults that matter, so the sentence should say "equivalent for the two faults, re-planted" rather than "the same".

6. P3, shape 11. Code and config now cite a step's working paper and a dated audit path:
   - `clippy.toml:9–10` and `tests/kept.rs:1561` cite `roadmap/briefs/search-reference-check.md`, decision 5;
   - `tests/common/mod.rs:240` and `:356` cite `audits/test-cost-2026-12/reports/…`.

   AGENTS.md says code points at a ruling, a claim or an issue, never at a step or a review. A clippy.toml line already cited `layout-5.md`, so the pattern was there before; this commit adds three more. A fix records where the check runs as a C-id (see finding 2) and cites that.

**Cases the brief accepts**

- A hand-written test's own loads and asks no longer held (decision 4 R0, decision 5). Both `retired X; held by Y` lines hold less than X by design, on the evidence of 148 faults. The report states that cost plainly ("thin… two faults"); I find it stated correctly.
- The four product doc comments left stale (decision 8, kept by the author for the owner). They are listed in the report; the cost is stated.
- The 27 faults caught by neither are listed and left (decision 3).
- "Shared worlds" read as builders shared across files only (`worked`, `worked_in`, `orders`). This was the author's reading of decision 4 and is said in the report.
- The test-only product entries stay (decision 8).

**What I did not check and why**

- That the tree builds, that the 556 tests pass, the gate's exit status, and the timings. I was told to run nothing.
- Each of the 170 fault patches against its CSV row. I spot-checked m061 and h12 in `caught-by.csv` (58/15 and 31/11, as the report says) and read `h12.patch`.
- Whether the "product entries only the tests call" list is complete.
- Whether a `PROPTEST_TIMEOUT` set in the environment would move cases onto other threads and lose the thread-local mark.

**Nitpicks for cases unlikely in practice**

Findings 4, 5 and 6, and finding 3's wording half.

**About the brief and this prompt**

- Decision 5 asks the doc comments to say what holds now, and decision 8 forbids product changes. The two conflict for doc comments under `src/`, and neither says the rulings files are in or out of scope.
- Decision 4's "every generated world" assumed all generated worlds pass through `generated::fixture_with_store`. The brief's "Find first" could have asked for a grep of every `proptest!` file's world builder.
- The prompt says "the commit" but names a range of two commits, one a pure audit. Saying which commit holds the change would have saved a pass.
