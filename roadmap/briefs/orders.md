# orders — Every column of the table orders its rows

## Goal
A rows view can be ordered by anything its table shows: the item's
name (as now), its base, its place, when that place was fetched, and
its price, as well as by any value. The heads of the search table that
say today why they do not sort, and the window's price column, each
order the list (#327, the owner at the pages; #428's price half). The
price's order is a placeholder the owner allowed ("you may use a
placeholder for the price order"): by currency, then amount.

## Inputs
- #327 and #428 (`gh issue view <n> --comments`); this brief's review,
  `roadmap/reviews/orders-brief-7aa172cd.md`, which it answers.
- Search crate: `answer.rs` (`Order`, `NAME_ORDER`, `PLACE_ORDER`,
  `ordered`), `words.rs` (`order_words`, `place_words`), `price.rs`
  (`Priced::read`, `PriceOf`), `corpus.rs`, "The order"; `tests/next.rs`.
- Window: `columns.rs` (`NAME`, `PRICE`, `heads`, `Values::queried`),
  `state.rs` (`orderable`, `Order::click`).
- Web: `web/mod.rs` (`view_link`, `ViewChange`, `view_change`,
  `view_picked`) and `web/page.rs` (`FIXED_HEADS`, `ordered`).
- C16 and C46 (a frontend sorts nothing itself), C93 (an unread number
  is said unread, never absent), C100 (a continuation names the order
  it continues), C106 (no table ranks a currency by worth), C113 (a
  site search's sort is reported, never applied), C118, C122, C153.
- CI: as `TEMPLATE.md` says, read first; red is fixed or reported
  before this build starts.

## Decisions
1. **An order is a word of one table, or a value.** `Order::Name`
   becomes one row of a table of order words in `answer.rs`: `name`
   (unchanged), `base`, `place`, `fetched`, `price`. A row holds the
   word, its key, its `--describe` line, the direction a first click
   takes, and its words for each direction. A word is an order and no
   value: it joins no row's values, and `--value` refuses it with the
   reading that `--sort` takes it. One predicate says a text is an
   order word; every place that asks `== NAME` today asks it.
2. **Text orders as `name` does**: case aside, then as written; an
   item lacking it last in both directions; ties as the items lie.
   `base` is GGG's base type. `place` compares what the row prints, in
   the printed order, each part as `place_words` shows it, its
   fallbacks for a nameless page, tab or parent included: the league
   (none last), the parent, then the tab or the character. Cell,
   slot and socket holder break no tie.
3. **`fetched` is the place's last fetch**, the time the row prints:
   oldest first, a place never fetched last in both directions.
4. **`price` is the currency, then the amount.** Currencies stand in
   the currency table's own order of rows. Within one, by the amount
   for one item, a lot as wanted over lot. The search keeps a private
   key from the typed amount where it joins the price
   (`Priced::read`), under its existing limit for a number it does not
   read, and compares two as fractions by cross-products in `u128`:
   `1.5` and `3/2` tie and stay as they lie, both directions. No new
   crate edge, no change to a price's equality or to a stored row. An
   unpriced item is last. An unread price is last and is said as a
   sort by a value says an unread number (C93), by that same path,
   over the population that path uses; an unpriced item alone says
   nothing.
5. **Directions are the table's.** `name`, `base`, `place`: first
   click A first, "A to Z" and "Z to A". `fetched`: first click newest
   first, "newest first" and "oldest first". `price`: first click
   ascending, "by currency, then amount, smallest first" and "…
   largest first", so no reader takes it for cheapest across
   currencies. A value keeps today's. The window's third click resets,
   as now.
6. **A continuation and `indices` take a word as they take `name`.**
7. **The frontends link what the search orders.** In the web, a head
   of an order word changes the order and direction alone at the
   shared `ViewChange` step, the value list kept even when full, on a
   search's table and on a place's; `FIXED_HEADS`' reasons go. In the
   window the price column is keyed by `price`, `orderable` and
   `Values::queried` ask the search's predicate, and an order word
   never becomes a value column.
8. **No other field gains an order**: a closed set (`rarity`) or
   another text (`typeline`) is a row of the table when a column shows
   it. What a value sort takes is `bind.rs`'s `bind_sort`, unchanged.

## Find first
- `git grep -n 'NAME_ORDER\|Order::Name\|is_name_order\|!= NAME\|== NAME'
  -- crates`: every place the one word is special, the window's
  `Values::queried` and `Order::click` among them.
- `git grep -n 'FIXED_HEADS' -- crates`, then read its rows: the heads
  that do not sort.
- `git grep -niE -e 'sort|--value' -- crates/acquisition-cli/src/search_cmd.rs
  crates/acquisition-mcp/src README.md`: candidates for every text
  that says what a sort takes.
- `git grep -n 'PRICE\|"price"' -- crates/acquisition-window`: the
  tests that list `price` among refused orders.
- `git grep -n 'fn view_change\|fn view_picked\|struct ViewChange' --
  crates/acquisition-cli/src/web`.

## Done when
- `acq search --sort base|place|fetched|price`, each with `--desc`,
  orders as decisions 2 to 5 say: one test of each in the search
  crate over a world with two prices in one currency and one in
  another, a lot that ties a decimal, an unpriced item, an unread
  price, a matched item whose place was never fetched, two names
  differing only in case, and a named and a nameless sibling page.
- `tests/next.rs`'s cases run over every order word: the pages' row
  ids joined equal the unlimited answer's, and `indices` those
  positions. The unread price is said with its row off the page.
- `--describe` lists the order words from the table, and the help of
  `--sort` and the MCP's tool text name them.
- Web: a golden of a search's table and one of a place's show each
  head of an order word as a link to that order, the standing order
  marked with its direction's words, and a head pressed with a full
  value list keeping the list.
- Window: the price's head orders; selecting Price in an empty league
  leaves one Price head.
- The gate is green on the step's tree.

## Not in scope
- A price in one currency: it needs rates. A third-party feed waits on
  the trigger `decisions/pricing.md` names. The close opens the
  question for the owner.
- A trade site search's own sort, inbound or outbound (C113), and what
  `price.amount` and `price.lot` mean.
- #428's other half (By Tab orders within each tab unsaid).
- A page sorting anything in the browser.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; the browser tests need a Chromium-family browser
(`ACQ_TEST_BROWSER`); before the gate, the search crate's generated
suites at CI's count under two seeds (`ACQ_CASES=full
PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search
--all-targets`); do not push and do not close an issue.

## Report
`TEMPLATE.md`.
