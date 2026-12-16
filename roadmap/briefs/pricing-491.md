# pricing-491 — A tab's visibility: one function of the report, read by every reader

## Goal
A tab's visibility travels as `GameSide.public: Option<bool>`, whose `None` means a character, a folder or "not known", and ten-odd readers in the plan, the search and the CLI each work out which. After this step:
- one pure function in the plan returns the visibility from what the listing report already serializes;
- every reader matches its value with no wildcard arm;
- the CLI's second derivation is gone.

Nothing a person or a test can observe changes, and nothing new is serialized. This step does not close #491: `pricing-491-price` follows and changes the behaviour.

## Inputs
- `roadmap/reviews/listing-audit-2fdf33a9.md`, sections 2 and 5: the readers and the ways each reads `None`.
- Rulings:
  - C81, the most specific statement wins, the game's on a tie, and only a public tab's game side is a statement. It is retired; its reason sits in `crates/acquisition-plan/src/listing.rs`'s module doc.
  - C80, a substash reads its parent's name and `public`.
  - C117, GGG's tab facts are search fields, and an item on a character lacks `tab.public`.
  - C93, absent and undecided are never one count.
  - C1, the crate edges: the search links the plan and the CLI links both, so the function lives in the plan.
- Code to read:
  - in `listing.rs`: `GameSide`, `tab_game_side`, `Frame::container` and `Container::seen`;
  - `Facts::of` in `crates/acquisition-plan/src/site.rs`;
  - `Joined` and both joins in `crates/acquisition-search/src/price.rs`;
  - `public_word` and the "no tab name read" branch in `crates/acquisition-cli/src/price_cmd.rs`.
- CI: run `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **The function** lives beside `GameSide` and takes the place, its game side, and the subject's tab type where the subject is a tab. `Listing` has a method that passes in its subject's location (or its own target, for a container) and its tab type. The live join calls the function with the container's location.
2. **The states, each with the input it is read from:**
   - `NoStash`: the place is a character.
   - `Folder`: the tab type is the folder type.
   - `Public` or `NotPublic`: a `tab_name` with `public` true or false.
   - `NotKnown(NotListed)`: a `tab_name` and no `public`.
   - `NotKnown(ParentNotOnRecord)`: a substash place with no `tab_name`.
   - `NotKnown(NotHeld)`: a tab place with no `tab_name` that is not a folder, or an item target given as a place.

   An item's subject carries no tab type, so for an item the function cannot tell a folder from a tab the frame does not hold. Neither is a place a live item has: the planner never fetches a folder, and `Frame::container` says a snapshot's items sit at its tabs. The function's doc says so.
3. **The readers**, each matching the value:
   - in `listing.rs`: `Container::seen`, `unseen`, the unread-note gate in `judged`, and the `priced_tabs_public` count;
   - `site::Facts::of`, which maps the value onto its own `Place`; `Place` keeps its shape;
   - in the search: the gate in `Priced::read`;
   - in the CLI: `public_word`, and the "no tab name read" branch, whose three sentences become arms of the value. `NotHeld` keeps today's sentence, "the parent tab is not on record".
4. **The search stores what the function returned.**
   - `Joined.public` becomes an enum: `Listed(visibility)`, `Removed` and `Uncovered`.
   - The corpus's `Place.public` and the handle's `public()` stay `Option<bool>`, each made from the enum by one function (true for `Public`, false for `NotPublic`, none otherwise): tests read both, and no test differs. The evaluation's `tab.public` arms match the enum through an accessor of its own and stop testing that option for none.
   - Today's outcomes are kept, matched explicitly:
     - `tab.public` is true for `Public` and false for `NotPublic`;
     - it is lacked for `NoStash`, `Folder` and `Removed`;
     - `Uncovered` takes the price's reason for a stash item, as now, and stays absent for a character's;
     - `NotKnown` takes the price's reason where the price is open and is lacked otherwise, which is today's outcome. That arm is the one `pricing-491-price` changes.
5. **The reference copy** (`crates/acquisition-plan/unit/tests/listing_before.rs`) changes no assertion. It reads `public` and a tab's listed marks for itself, as the rule stood before, which is what makes it a reference: it never takes the new function, and since `GameSide` keeps its shape it compiles as it is. Where the maker's `effective` or `unseen` takes the function, the reference keeps its own copy of each as it read before (added after the build's review). The property keeps holding it equal to the maker.
6. **One commit.**

## Find first
- The readers:
  `git grep -nE 'game\.public|\.public\b|public\(\)|public_word|Place::Tab \{ public|match (seen|public) \{|fn (unseen|with_note|tab_game_side|no_game_side|seen)\b|Joined::(removed|uncovered)|no tab name read' -- crates/acquisition-plan/src crates/acquisition-search/src crates/acquisition-cli/src`
- The function's inputs are serialized:
  `git grep -nB2 -E 'pub (public|tab_name|location|tab_type|target): ' -- crates/acquisition-plan/src/listing.rs`
- Every constructor of `Joined`, test modules included: `git grep -n 'Joined {' -- crates/acquisition-search/src`
- The CLI's derivation: `git grep -n -B25 'no tab name read' -- crates/acquisition-cli/src`

## Done when
- This range's diff is empty for `'crates/*/tests/*' 'crates/*/unit/tests/*' 'crates/*/reference/*' CLI-REFERENCE.md MCP-REFERENCE.md`: no assertion, golden, fixture, schema or reference differs.
- The diff of `listing.rs` adds no field and no serde attribute to a serialized type.
- Outside `GameSide`'s definition, its constructors and the function, `git grep -nE '\.public\b' -- crates/acquisition-plan/src crates/acquisition-search/src crates/acquisition-cli/src` shows no reader of `GameSide.public`.
- The CLI's "no tab name read" branch derives nothing: it matches the value.
- No `match` on the value has a `_` arm.
- `tools/gate.sh` exits 0.

## Not in scope
- Any change in behaviour or words: that is `pricing-491-price`.
- The listing report's schema.
- The reference copy's assertions.
- The daemon.

## Rules
`TEMPLATE.md`, and: CI draws the search's generated cases in full, so before the gate run `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets` with two seeds, and name them in the report.

## Report
`TEMPLATE.md`.
