# orders — Every column of the table orders its rows

## Goal
A rows view can be ordered by anything its table shows: the item's
name (as now), its base, its place, when that place was fetched, and
its price, as well as by any value. The pages' five fixed heads and the
window's price column, which today say why they do not sort, each
order the list (#327, the owner at the pages: he wants every column to
sort; #428's price half). The price's order is a placeholder the owner
allowed for this step ("you may use a placeholder for the price
order"). An order by price in one currency is not
built: it needs currency rates, which nothing here holds, and the
price's order says what it is instead.

## Inputs
- #327 and #428 (`gh issue view <n> --comments`).
- `crates/acquisition-search/src/answer.rs`: `Order` (a value, or the
  name), `NAME_ORDER`, `PLACE_ORDER`, `ordered`, and every text that
  says the order an answer stands in (`words.rs`). `corpus.rs`, "The
  order".
- `crates/acquisition-search/src/price.rs`: what a price is (an amount
  or a lot ratio, a currency tag of the currency table, C67 and C68).
- `crates/acquisition-window/src/columns.rs` (`NAME`, `PRICE`, `heads`)
  and `state.rs` (`orderable`); `crates/acquisition-cli/src/web/page.rs`
  (`FIXED_HEADS`, `item_heads`, `view_link`).
- C16 and C46 (a page sorts nothing itself: shared semantics are in
  Rust, once), C100 (one answer shape; a continuation names the order
  it continues), C106 (reference data is never judgment: no table
  ranks one currency above another by worth), C118 (an answer says how
  old each row's place is), C122 and C153 (pinned once, lowest crate).
- CI: the last push's run of each gate, read first.

## Decisions
1. **An order is a word of one table, or a value.** `Order::Name`
   becomes one row of a table of order words in `answer.rs`, each with
   its key, its words for the answer and its `--describe` line: `name`
   (unchanged), `base`, `place`, `fetched`, `price`. A word is an order
   and no value, as `name` is today: it joins no row's values, and
   `--value` refuses it with the reading that `--sort` takes it. `none`
   stays the order items lie in.
2. **Text orders as `name` does**: case aside, then as written; an item
   lacking it last, ascending and descending; ties as the items lie.
   `base` is GGG's base type. `place` is what the row's place shows: the
   league, then the tab's name with its parent's first, or the
   character's name; items of one place stay as they lie.
3. **`fetched` is the place's last fetch**, oldest first, `--desc`
   newest first, an item whose place was never fetched last. It reads
   the same time the row prints.
4. **`price` is the currency, then the amount.** Currencies stand in
   the currency table's own order of rows, which is the table's and no
   ranking by worth; within one, by the amount for one item, a lot
   ratio as wanted over lot, compared as whole-number fractions, never
   floats. An item with no price is last; one whose price is unread is
   last too and the answer's words say some were. The order's words
   and its describe line say "by currency, then amount", so no reader
   takes it for cheapest first across currencies.
5. **A continuation and `indices` take a word as they take `name`.**
6. **The frontends link what the search orders.** The pages' five
   fixed heads become links through `view_link`, each marked when the
   list stands in its order, and `FIXED_HEADS`' reasons go. The
   window's price column is keyed by `price`, and `orderable` asks the
   search's table, so a word added there needs no edit here.
7. **Any number field already orders**; a closed set (`rarity`) or
   another text field (`typeline`) gains no order here. One is a row
   of the table when a column shows it.

## Find first
- `git grep -n 'NAME_ORDER\|Order::Name\|is_name_order' -- crates`:
  every place the one word is special today.
- `git grep -n 'FIXED_HEADS\|unsorted\|orders: false' -- crates`: the
  heads that say they do not sort, and their tests and goldens.
- `git grep -n '"name"' -- crates/acquisition-mcp/src
  crates/acquisition-cli/src/cli.rs CLI-REFERENCE.md MCP-REFERENCE.md
  README.md | grep -i sort`: every text that says what a sort takes.

## Done when
- `acq search --sort base|place|fetched|price`, each with `--desc`,
  orders as decisions 2 to 4 say, a test of each in the search crate
  over one world with two currencies, a lot ratio, an unpriced item, a
  never-fetched place and two names differing only in case.
- `--describe` lists the order words from the table; the help of
  `--sort` and the MCP's tool text name them from it or are regenerated.
- On `acq web` every head of the table is a link that orders the list,
  and on the desktop window the price's head orders; a page test and a
  window test show each, the goldens' diffs read.
- The gate is green on the step's tree.

## Not in scope
- A price in one currency: it needs rates, and third-party price feeds
  are declined (`decisions/pricing.md`, "Not doing"). The close opens
  an issue for the owner that says what would unblock it.
- #428's other half (By Tab orders within each tab and does not say
  so): the window's own.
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
