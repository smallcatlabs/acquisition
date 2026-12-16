# pricing-491-price — A price that hangs on a tab whose visibility is not known is unresolved

## Goal
An item in a tab whose visibility is not known is priced today as if the tab were private, though its note or tab name may be what buyers see. After this step, where such text could decide, the price is `unresolved`; one function of the report says which uncertainty decided, its words name the refresh that settles it, and the search, counts, shop and CLI read that answer. Closes #491; builds on `pricing-491`.

## Inputs
- #491, and `roadmap/reviews/listing-audit-2fdf33a9.md` (findings N1, N3 and N4).
- C81, the most specific statement wins, the game's on a tie (retired; its reason and this step's precedent, an unreadable row or note is "never the game's by default", in `crates/acquisition-plan/src/listing.rs`'s module doc); C93, absent and undecided are never one count; C153, one golden per wording.
- `crates/acquisition-plan/unit/tests/listing_before.rs`: the reference copy (its `listing` and its counts), which a property holds equal to the maker.
- CI: run `gh run list --branch main --workflow "Gate (Linux)" --limit 1`, and the same for `Gate (Windows)`.

## Decisions
1. **What could decide.**
   - The game's candidate is the statement it would make if the tab were public: a note that speaks or cannot be read, at the item's level, or else a tab name that speaks, at its tab's level (C80, a substash reads its parent's).
   - The candidate is certain only where the tab is `Public` and the note was read.
   - The existing level comparison runs as it does now, the game winning a tie.
   - An uncertain winner leaves the price `unresolved`, with `from` naming where it sits. A more specific readable row still decides.
2. **Which uncertainty decided is a function, not a key.**
   - A function of the report and the tab's visibility, as `pricing-491` made it, returns `Row`, `Note` or `Visibility`, from what is already serialized:
     - `Visibility` where the tab's visibility is not known and `from` is the candidate's target;
     - `Note` where the tab is public, the note is unread and `from` is the item;
     - `Row` otherwise, which `manual_problem` names.
   - It never collapses: a row decides only when it is strictly more specific than the candidate, so its target is never the candidate's.
   - Nothing is added to the report.
3. **The words.**
   - For `Visibility`, the words name the cause (for `NotListed`, no listing of the tab was received) and say that a refresh of the stash list settles it.
   - Where the note is also unread, they add that if the tab proves public the note still cannot be read.
   - The relation's kind is unchanged, and its closed set gains no value. Where the game's candidate is uncertain for `Visibility`, its sentence says that whether the game states the text is not known, where it said the game states nothing.
   - Neither these words nor the relation's ever say the site cannot see the text.
   - The general definition of `unresolved` ("a row that cannot be read could decide") is reworded once, wherever it stands. A row-specific sentence stays as it is.
   - The rule is written into the module doc.
4. **The search.**
   - `Priced::read` matches the function and stops reading `game.public` and `note_unread`.
   - `Visibility` gets a new `PriceGap::Visibility`, at the next kept byte.
   - `tab.public` for `NotKnown` becomes undecided, by a new `Part::TabPublic` (made as `Part::TabType` is), with the stash-list hint.
   - Both are reasons, not query words: the query language gains no word.
5. **The counts.**
   - `by_game_statement` gains the key `unresolved`. An item counts there only where text that speaks stands in a tab whose visibility is not known; plain text stays under `none`. The key is an addition (C53, a JSON document changes by addition), and each place that lists the count's keys gains it.
   - The committed fixture holds no such item, so it does not move.
   - The CLI renders `priced_tabs_public` and the buckets from the report and counts nothing itself.
6. **The shop's policy, page format and site rules are unchanged.** It consumes the corrected price:
   - The shop tests' world (`unit/tests/shop.rs`) holds no such item today: it gains the ring (a speaking note, no row, in its never-listed tab), which lands in `unresolved` (blocked) where it would have been `nothing_applies` (off the page). `i-unlisted` stays `tab_unlisted`.
   - `reference/shop-render-schema-5.json` is made from that world, so it moves with the ring and with the reworded sentence. Its diff is read, and is an addition, not a bump of `SHOP_SCHEMA`.
   - A hand-priced item there whose note could decide moves from `tab_unlisted` to `unresolved`, and stays blocked.
   - No page that rendered before is blocked: the store writes a tab's index only from a listing.
7. **The reference copy** takes the same rule, and the new count, in its own `listing`, in the same commit as the maker.
8. **Tests.**
   - In existing files. The plan asserts the outcome, the obstacle, `from` and the facts the words must carry, never a sentence.
   - The CLI's two `price show` lines for the ring are held by a golden under `goldens/seat_faults/`.
9. **Two commits:** (a) the plan, the reference copy, the CLI and the shop's words; (b) the search. The gate runs on the last tree.

## Find first
- Where `unresolved` is defined. Sort each hit as general or row-specific:
  `git grep -nE 'cannot be read could|could decide|a row that could' -- crates CLI-REFERENCE.md MCP-REFERENCE.md README.md`
- The tests that pin "not known" as "not public":
  `git grep -nE 'no_listing_was_received|neither_public_nor_private|listed_at: None|never in a listing|c74_every_item' -- 'crates/*/tests/*' 'crates/*/unit/tests/*'`
- The reference copy and its property:
  `git grep -nE 'fn (listing|judged)\b|by_game_statement|mod before|proptest!' -- crates/acquisition-plan`
- Each place that lists the count's keys:
  `git grep -n 'exact, negotiable, skip' -- crates CLI-REFERENCE.md MCP-REFERENCE.md`
- The goldens and references that would move:
  `git grep -lE 'could decide|cannot be read could|not known whether public|no listing of the tab' -- 'crates/*/reference/*' 'crates/*/tests/goldens/*' CLI-REFERENCE.md MCP-REFERENCE.md`
- The fixture's items and flags:
  `python3 -I -c "import json;[print(l['subject']['target']['id'],l['subject'].get('location'),l['game'].get('public')) for l in json.load(open('crates/acquisition-plan/reference/listing-report-schema-3.json'))['listings'] if l['subject']['target']['scope']=='item']"`

## Done when
The plan's listing tests pin each case, in a tab whose visibility is `NotListed` unless said otherwise:
- A note that speaks, and no row: `unresolved`, obstacle `Visibility`, from the item.
- A note that speaks, and a readable row on the item: `unresolved`, obstacle `Visibility`, from the item.
- A note that cannot be read, a plain name, and a readable row on the item: `unresolved`, obstacle `Visibility`, from the item. Its facts name the stash-list refresh, and that the note stays unread.
- A tab name that speaks, with no note and no row: `unresolved`, obstacle `Visibility`, from the tab.
- A tab name that speaks, and a readable row on the item: decided by the row.
- A tab name that speaks, and an unreadable row on the item: `unresolved`, obstacle `Row`, from the item.
- A plain name, with no note and no row: `none`, as today.
- A `Public` tab with a note that cannot be read: `unresolved`, obstacle `Note`, as today.

The rest:
- The mixed public-status test (`c117_…`) asserts `by_game_statement`'s buckets: text that speaks under `unresolved`, plain text under `none`.
- `c74_every_item_is_posted_omitted_blocked_or_off_the_page_and_counted` puts the ring, added to its world, in the cell `unresolved`.
- The search's seat-faults test:
  - for the ring: `undecided(priced)` and `undecided(tab.public)` return it, and neither `-has:priced` nor `-has:tab.public` does;
  - for a never-listed tab with a plain name, no note and a readable row on the item: the price resolves to the row, and `tab.public` is undecided with the stash-list hint.
- The CLI golden holds the ring's `effective:` and `relation` lines.
- The diff adds no field and no serde attribute to `listing.rs`.
- `LISTING_SCHEMA` is 3.
- `tools/gate.sh` exits 0.

## Not in scope
The shop's policy and page format, the site rules, the query language, the refresh planner and the daemon.

## Rules
`TEMPLATE.md`, and: before the gate, run `ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search --all-targets` with two seeds, and name them in the report.

## Report
`TEMPLATE.md`.
