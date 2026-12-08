# site-words — No sentence but `site`'s says what the trade site shows of an item

## Goal
`acq price list` calls every item with no price "unlisted", and the
same item's row in a search says `site: search` where its tab is
public: the site shows it, unpriced. "Unlisted means a buyer cannot
see it" is the inference #37 was opened about, and five more
sentences older than the field make a claim of the same kind that
`site` can now contradict (#493). After this step each says what the
tool knows, a price or its absence, and leaves what the site shows to
`site`. Words alone. Closes #493.

## Inputs
- #493 (`gh issue view 493`); the audit's sentence table,
  `roadmap/reviews/listing-audit-2fdf33a9.md`, section 6 (S1 to S20):
  the enumeration this step works from.
- `docs/design/trade-ground-truth.md`: T11, T19, T21, T26, T32, T34,
  for what each old sentence overstates.
- C117 (what `site` says, and that it alone says it), C116, C122,
  C153; `decisions/pricing.md` for the listing report's and the shop
  page's words.
- CI: as `TEMPLATE.md` says, read first.

## The sentences, each with its source and what it says after
| # | Today | Where | After |
| --- | --- | --- | --- |
| 1 | "N unlisted", the word for an item no row prices and the game states nothing of | `price_cmd.rs`, `relation_word` | a word that says no price, which a public unpriced item can bear and which is not the hand row's `no_price`: "unpriced" unless it collides |
| 2 | "the game already lists it at its own price; a page must not contradict what the site shows" | `shop.rs`, `Cell::GameLists` | the game's own price applies to it, and a page states no other; nothing of what the site shows |
| 3 | "…in game a typed ratio unlists the item" | `shop.rs`, `Cell::Ratio` | the clause goes, or says what was seen: one item with a typed ratio, not listed |
| 4 | "tab name starts like a price and does not read as one … (no effect: a note or a hand row applies…)" | `price_cmd.rs`, the status line | no price comes of it; "no effect" is not said, since a ratio name's items are not listed at all |
| 5 | "the site shows public listings, a tab's being tab.public" | `words.rs` `TRADE_OVER`; `describe.rs`, the `fidelity` key | what the site's item search shows of each item is its `site` |
| 6 | "The stash's side alone: an item in a forum post is never seen" | `bind.rs`, `site`'s own description | the tool sees no forum post, and an item a post links may be shown though `site` says `none` |

## Decisions
1. **Each sentence is reworded where it is made**, one constant or one
   arm each; no new derivation, no new field, no reader of `site`
   added to the plan crate or the CLI's price commands.
2. **The table above is the starting enumeration, not the proof.**
   Before editing, grep the plan, search, cli, mcp and window crates'
   sources for every sentence that says what the site shows, lists,
   indexes or sees of an item ("unlist", "lists it", "the site shows",
   "index", "a buyer") and put the full list in the report, each
   marked: one of the six; `site`'s own; a claim that stands on its
   evidence and why (the text the site is known not to see, a hand
   `no_price` shown as "No Price Set"); or NEW, reworded by the same
   rule.
3. **The word for sentence 1 is one word everywhere it is printed**:
   the count line, the container lines, `price show`, the module doc,
   and any MCP or web text that prints the relation. The wire's
   `none` does not change.
4. **`site`'s description keeps its example** `site=none has:priced`
   and says what it finds in a player's words: the priced items the
   item search does not show. It says nothing of which of them a shop
   page can carry: that is `shop render`'s to say.
5. **A sentence this step touches says no more than its code does.**
   Where a reworded sentence describes what a command selects or
   omits, it is checked against the selection itself.

## Find first
- `git grep -n -i 'unlist' -- 'crates/*/src/*' 'crates/*/tests/*'
  CLI-REFERENCE.md MCP-REFERENCE.md README.md`.
- `git grep -n 'site shows\|lists it\|a buyer\|the index' --
  'crates/*/src/*'`.
- `git grep -ln 'unlisted\|a tab.s being tab.public' --
  'crates/*/tests/goldens/*'`: the goldens that move.

## Done when
- In a mock world with an unpriced item in a public tab, `acq price
  list` and `price show` do not call it unlisted, and its search row
  says `site: search`: one CLI test holds the two beside each other.
- Each of the six reads as the table's last column; the report quotes
  each old and new sentence whole.
- No sentence of decision 2's list, outside `site`'s own and those
  marked as standing, says what the site shows of an item.
- Every golden that moved is listed with what moved in it, each a
  change of these words alone; the references are regenerated if a
  help text carries one.
- The gate is green on the step's tree.

## Not in scope
- Any verdict: `site`'s rule, the relation, the effective price, the
  shop page's cells and which items a page takes.
- `tab.public`'s own description and a tab never listed (#491).
- The wire: no JSON key or value moves.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; before the gate, the search and plan crates' generated
suites at CI's count under one seed (`ACQ_CASES=full
PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search -p
acquisition-plan --all-targets`); do not push and do not close an
issue.

## Report
`TEMPLATE.md`.
