# listing — Whether the site's item search shows an item, as a field and a row's mark

## Goal
A person asks "would the trade site have shown me the same?", and
today the answer is inferred from `has:priced` and `price show`
(#37, the seats it cites). After this step a field, `site`, says what
the seller's item search shows of an item from its place, a row
carries the mark, and where the captured evidence is silent the
answer is undecided with its reason, never a guess. The owner took the
build over T25 and T26 with no new sitting (#37, 2026-11-24). Closes
#37.

## Inputs
- #37 (`gh issue view 37 --comments`); this brief's review,
  `roadmap/reviews/listing-brief-bea2d34e.md`, which it answers.
- `docs/design/trade-ground-truth.md`: T1, T4, T6, T11, T18, T19,
  T25, T26, T29, T30, T32, Q10.
- `crates/acquisition-plan/reference/site-listings-2026-09-09.json`:
  `grep -c '"base": "Obscured Incubator"'` finds a stacked item the
  item search showed from a stash.
- Plan crate: `listing.rs` (`GameSide`, `Subject`), `game_side.rs`
  (`read`, `GamePrice::Invalid`), `unit/tests/listing.rs`.
- Search crate: `price.rs` (`Joined`, `Taker::price`,
  `join_by_snapshots`, `sides`), `corpus.rs` (`Place`: `tab_type`,
  `socketed_in`, `public`), the class table, `bind.rs`
  (`Kind::Closed`, `Thing::PriceSide`, `FIELDS`), `eval.rs`,
  `counts.rs` (`Label`), `describe.rs`, `answer.rs` (`Row`),
  `words.rs` (`Line::of`), `tests/seat_faults.rs`.
- C117 as it now reads, C93, C69 and C81, C74, C116, C122, C153.
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **One closed field, `site`**: `search` or `none`. A term and a
   count's key, no row value of `--value`. A removed item lacks it.
2. **One pure function in the plan crate derives it** from a small
   struct of facts both joins fill (`Taker::price` and
   `join_by_snapshots`): the realm; on a character or not; the tab's
   public flag; a substash's parent type and whether the parent's name
   is a valid price; socketed or not; the stack's kind; the item's
   note as read, with unread apart from absent; the tab's name as
   read, a ratio told apart by type (a variant or a predicate of
   `game_side`, never the words of `why`). Never a hand row or the
   effective price. A fact not known is carried as not known, never
   as its likelier value: no listing of the tab received, a class not
   read. A price is one the site acts on only in a word the site
   reads; the words it is recorded not to read (T32) are one constant,
   and a price in one is read as a text that does not read. Its rules are the rows of one table, in order,
   each naming its claim, each a test case:
   1. realm `poe2`: undecided (that site was not read);
   2. on a character, or the tab not public: `none` (T1, T25);
   3. socketed in another item: `none` (T26);
   4. a stack whose every class is Stackable Currency: `none` (T26,
      the Scroll of Wisdom);
   5. a stack of a class the committed capture shows on the item
      search, Incubators alone today, a constant that names its file:
      goes on to the rules below as an item;
   6. any other stack: undecided (Q10);
   7. the item's note unread: undecided;
   8. the item's note a ratio, or `~skip`: undecided;
   9. the tab's name a ratio that reads: `none` where the item has no note
      (T11), undecided where it has one the site shows as no price;
   10. the tab's name `~skip`, or a price that does not read and is
       no ratio: undecided (T11's "invalid" was seen for a ratio
       alone);
   11. a substash whose parent is not a unique tab with a valid price
       in its name: undecided;
   12. otherwise: `search` (T30, T18, T11, T29), priced or not.
   An item no listing state covers is undecided, as `tab.public` is.
3. **The search carries it through the join** and reads it as any
   closed field, `undecided(site)` and its routes as C93 gives.
4. **A row says it once, three ways.** JSON: a live row has `site`
   (`"search"` or `"none"`) or `site_undecided` (the reason), never
   both; a removed item's row has neither. Text: `site: search`, or
   `site undecided: <reason>`; `none` adds no words. Tables: the mark
   is part of the price cell `Line::of` makes, shown where the item
   has no price too; the web and the window draw that cell.
5. **`--describe site` says the rule in a player's words**: the two
   values; that it is the stash's side and a forum post is never seen;
   that it is the rule captured on PC's Standard, applied to the tab's
   and the item's facts as last fetched; each undecided reason. No
   claim id.
6. **PoE1's three realms take the rule**, one site by T4; the describe
   line says where it was captured.

## Find first
- `git grep -n 'price\.side\|PriceSide\|fn sides' -- crates`.
- `git grep -nF 'tab.public' -- crates README.md CLI-REFERENCE.md
  MCP-REFERENCE.md`: the field's lists, and which references name a
  field at all.
- `git grep -n '!what.contains("site")' -- crates`.
- `git grep -nF 'Line::of(' -- crates`: the row's readers.
- `git grep -n 'Invalid {' -- crates/acquisition-plan/src`.

## Done when
- The plan crate's test has a case for each of the twelve rows, each
  naming its claim; a valid note in a ratio-named tab is `search`, an
  unread one undecided; two substashes alike but for the parent's type
  differ.
- In the C117 test's world, with a stack of an unlisted class added:
  `site=search` returns `noted` and `plain` by id; `site=none` a
  priced item in a private tab; `undecided(site)` the stack with its
  reason. The older assertion on the three fields stands.
- Under membership `all`, a count keyed by `site` has the buckets
  `search`, `none`, undecided and the removed items' absence apart,
  and each bucket's route returns its members.
- The window's document and a web golden show the mark on `plain`,
  which has no price.
- `--describe` and the outputs that list fields are regenerated; the
  report names each that moved.
- The gate is green on the step's tree.

## Not in scope
- The bulk exchange as a value; a forum listing; the site's lag.
- `shop render` and what it omits; the trade translation.
- The daemon, the store and the listing report's schema.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; before the gate, the search crate's generated suites at CI's
count under two seeds (`ACQ_CASES=full PROPTEST_RNG_SEED=<n> cargo
nextest run -p acquisition-search --all-targets`); do not push and do
not close an issue.

## Report
`TEMPLATE.md`.
