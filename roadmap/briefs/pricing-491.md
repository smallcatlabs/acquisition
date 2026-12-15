# pricing-491 — A tab whose visibility is not known: one value, and a price left unresolved

## Goal
A tab's visibility (public, not public, no stash to publish, a folder, not known) travels today as `Option<bool>`, whose `None` means the last three, and each reader tells them apart its own way. When this step is done, one value made by one function carries the states and every reader matches it with no wildcard arm. An item whose tab's visibility is not known is no longer priced as if the tab were known not public: where text the site may see could decide, the price is `unresolved`, and its words name a refresh of the stash list as what settles it. This closes #491.

## Inputs
- Issue #491, and `listing-audit-2fdf33a9.md`, sections 2 and 5: why the flag's readers drifted.
- Rulings:
  - C81, the most specific statement wins and only a public tab's game side is one; retired, its reason in the module doc of `crates/acquisition-plan/src/listing.rs`.
  - C80, a substash reads its parent's name and `public`; C117, GGG's tab facts are search fields; C93, absent and undecided are never one count; C53, JSON changes only by adding; C122, a behaviour is pinned once, lowest; C153, one golden per wording.
  - C1, the crate edges: the search links the plan, the CLI both, so the value lives in the plan.
- Read the module doc of `listing.rs` (the precedent: "never the game's by default"), `Facts::of` in `crates/acquisition-plan/src/site.rs`, and `crates/acquisition-plan/unit/tests/listing_before.rs`, the reference copy a property holds equal to the maker.
- The last CI run on `main`: run `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, then the same for `Gate (Windows)`. Name each run by id and conclusion in the report.

## Decisions
1. **The value.**
   - One enum lives in the plan crate beside `GameSide`. One pure function makes it from the place's target and its `GameSide`.
   - Every reader in the plan, the search and the CLI matches it with no wildcard arm.
   - `GameSide.public` keeps its shape. The listing report's schema stays at version 3.
2. **The causes of "not known".** "Not known" carries its cause, where the function can derive it:
   - the tab was fetched but no listing of it was received: a tab or substash place with a `tab_name` and no `public`;
   - a substash whose parent is not on record: a substash place with no `tab_name`;
   - a tab the frame does not hold: a tab place with no `tab_name`.

   A folder's own listing also has a tab target and no `tab_name`, so it cannot be told from the third cause by those two inputs. The function therefore also takes the subject's tab type, and a folder is its own state: a folder's name is never a price. The CLI's second derivation of the same thing, `price show`'s "no tab name read" branch in `price_cmd.rs`, goes. Its words come from the value.
3. **The effective price.**
   - Where the visibility is not known and a note or the tab's name reads as a price or `~skip`, and that text could decide, the effective price is `unresolved`.
   - Its words say no listing of the tab was received, name a refresh of the realm's stash list as what settles it, and never say the site cannot see the text.
   - The relation's sentence follows the same rule and never says "the game states nothing" of such a text.
   - The new rule is written into the module doc beside the unread-note paragraph.
4. **What could decide.** The rule follows the chain's levels, as for a row that cannot be read:
   - A hand row more specific than the unseen text still decides. A row on the item, or on its substash, outranks the tab's name.
   - A note is the most specific statement and wins a tie, so a note that speaks always leaves the price unresolved.
   - Every sentence that says `unresolved` means "a row that cannot be read could decide" is reworded once, by one rule, wherever it stands.
5. **The reference copy.** `listing_before.rs` takes the new rule in its own `judged`, in the same commit as the maker.
6. **The search.**
   - For a stash item in a never-listed tab, `tab.public` is undecided, not lacked. Its reason comes from the value, not from the price, and its hint names the refresh of the stash list.
   - A price left open this way gets its own `PriceGap` variant, kept at the next free byte.
   - `-has:priced` no longer answers a known absence there.
7. **The counts.**
   - `by_game_statement` counts a not-known item under its own key, so the map still sums to the items. The fixture holds no such item, so it does not move.
   - `priced_tabs_public` and `price status`'s "(N public)" match the value.
8. **Three commits, one range:** (a) the type and its readers, no behaviour change; (b) the effective price, the relation, the reference copy, the CLI's and the shop's words; (c) the search. The full gate runs on the last tree.
9. **Tests** stay in the plan's listing tests, the search's tests and the CLI's seat-faults test, which builds its own world: no new seeded row and no new test file.

## Find first
- Every reader of a tab's visibility, the reference copy included:
  `git grep -n -E 'game\.public|\.public\b|public\(\)|public_word|Place::Tab \{ public|no tab name read' -- crates/acquisition-plan crates/acquisition-search/src crates/acquisition-cli/src`
- Every place the "could decide" sentence stands, generated references and fixtures included:
  `git grep -n -E 'cannot be read could decide|could decide cannot be read|a row that could decide' -- crates CLI-REFERENCE.md MCP-REFERENCE.md README.md`
- The tests that pin "not known" equal to "not public":
  `git grep -n -E 'no listing of the tab was received|not known whether public|never in a listing|has:tab\.public|has:priced' -- 'crates/*/tests/*.rs' 'crates/*/unit/tests/*.rs'`
- The goldens and references that would move:
  `git grep -l -E 'could decide|not known whether public|no listing of the tab' -- 'crates/*/tests/goldens' 'crates/*/reference' CLI-REFERENCE.md MCP-REFERENCE.md`

## Done when
- Commit (a) moves no golden, fixture or reference. Its diff touches no file under `tests/goldens/` or `reference/`.
- No reader matches the value with `_`.
- `c117_price_text_in_a_tab_no_listing_was_received_for_is_neither_statement_nor_residue` (or its renamed successor), in the plan crate's listing tests, asserts that in a tab whose visibility is not known:
  - a note or tab name that speaks leaves the effective price `unresolved`, its words naming the missing listing and the refresh of the stash list;
  - a hand row on the item decides over the tab's name;
  - nothing says the site cannot see the text.
- The issue's done-when holds, over the value's states: no reader has a wildcard arm, and such an item's price is as the line above says.
- The search's seat-faults test asserts `undecided(tab.public)` and `undecided(price)` for the never-listed ring, and asserts that `-has:tab.public` does not return it.
- The CLI's seat-faults test pins the `effective:` and `relation` lines of `price show` for that ring by equality.
- `LISTING_SCHEMA` is still 3.
- `tools/gate.sh` exits 0 on the last commit's tree.

## Not in scope
- The wire, and the listing report's schema version.
- The daemon.
- The refresh planner: it reads no effective price.
- What the shop posts: only the words of an item's left-out reason move.
- These files, which another session owns today: `crates/acquisition-daemon/`, `.cargo/mutants.toml`, `crates/acquisition-client/tests/harness/`, `crates/acquisition-cli/tests/browser.rs`, `crates/acquisition-desktop/tests/window.rs`, `.config/nextest.toml`, `.github/workflows/gate-windows.yml`, `.github/workflows/weekly.yml`.

## Rules
`TEMPLATE.md`, and:
- The search crate changes, and CI draws its generated cases in full while the local gate draws a share. Before the gate, run `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets` with two different seeds. Name both seeds in the report.

## Report
`TEMPLATE.md`.
