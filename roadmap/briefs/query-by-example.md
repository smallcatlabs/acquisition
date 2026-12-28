# query-by-example — an item gives the query that finds more like it

## Goal
From an item in hand a person or an agent gets a query to edit: its base
and its lines with their numbers, in the language as it stands. `acq show`
and the MCP's `show` print it, and a button on the desktop window's card
puts it in the query box and asks it. The owner used the trade site's
"Filter by Item Stats" to build a long query quickly and asked for the
same (#30, which holds #323).

## Inputs
- Issue #30. Its "Done when" is met but for two points, decided below
  (3 and 5).
- Rulings: C100 (`show` and its why-not), C103 (one deriver per fact),
  C104 (every tree has one text), C99 (the stat id stays at the trade
  boundary), C102 (no judgment, no fuzzy match), C46 (a frontend
  evaluates nothing), C53 (text a function of the JSON), C233 (the window
  asks through its one form).
- `crates/acquisition-search/src/show.rs`: `Shown`, `ShownItem::of`,
  `ShownLine.value`, `line_value`, `slots_summed`, `show::against`.
- `crates/acquisition-search/src/tree.rs` (`Node`, `Member`) and
  `print.rs` (`print`).
- `crates/acquisition-window/src/window.rs`, `card`; `document.rs`,
  `Card`; `crates/acquisition-desktop/src/page/draw.js` (`card`), `ask.js`.
- The last push's CI at `208f98b10`: Linux (52242602551) and Breakers (52242602581) green, Windows (52242602630) in_progress.

## Decisions
1. **One maker, in a module of its own in the search crate**, from a
   shown item to a tree, printed by `print::print`. No text is pasted
   together, so what it gives always parses.
2. **The terms, joined by and, in this order:** `name="…"` for a unique
   item; `base="…"`; then one `line( … )` a line, in the item's order,
   by its template and its source. The line's own number is a minimum,
   as the site's button makes it: `line("# to maximum Life" source=explicit
   arg1>=70)`. The slot is the one the line's `value` sums, where it sums
   one (`slots_summed`: `arg1`, or `avg` for a ranged pair); where it sums
   several or there is none, each number the line holds has its own bound.
   A line with no number, or one unread, is its template and source alone.
   Two equal terms are one. Nothing else enters: not the id, the place,
   the price, a flag, a socket or a property, each of which narrows to
   this item or says nothing of its kind.
3. **A term that does not hold of its own item is left out, and counted**
   beside the query, so a person knows the query is short of the item.
   The maker asks the evaluator (`show::against`'s) and never guesses
   which kinds fail. An item with no term left has no query.
4. **`Shown` carries it, not `ShownItem`**: a rows view asking `item`
   carries `ShownItem` for each row, and would pay for a query nobody
   asked. The field's name and doc say what it is for in words an agent
   needs no registry for. The terminal prints it as a command that can be
   pasted, by the maker every route's command has, in the item's realm.
5. **The window: one button, on the card.** The owner's word was "put
   them in the card"; the issue's later "and in its table" is not taken,
   as a row's card is one click away and a button a row would make a
   query for every row drawn. The program makes the query with the card.
   The button puts it in the query box and asks as a typed query is
   asked, so the address, Back and a refusal behave as they do for one.
   What it says is a player's words, not the site's stat ids.
6. If `Card` is made on each ask, the cost of the query's making is
   measured on an item of many lines and reported. A cost a person could
   meet (over 5 ms in release) is a stop, reported.

## Find first
- `git grep -n "Shown {" -- crates` and
  `git grep -nE "Card \{|\.card" -- crates`: who makes and reads each.
- `git grep -ln "against" -- crates/acquisition-search/tests crates/acquisition-cli/tests crates/acquisition-mcp/tests`:
  tests over `show`'s document, and its goldens.
- How a route's command is spelled for a shell in `acq search`'s answer.
- Every way the page submits its form: `git grep -n "submit\|requestSubmit" -- crates/acquisition-desktop/src/page`.
- Which fixture and mock items show each kind: a unique, a ranged line,
  two lines of one template, a veiled line, a line over several rows, a
  gem, a currency, a map, a jewel, a flask, a PoE2 item.

## Done when
- A test makes the query of every item of the fixture's world, runs each
  unchanged through the search in the item's realm, and finds that item
  in the answer; each query's text parses and prints back the same.
- A golden holds the query of one item of each kind above.
- `acq show` (text and JSON) and the MCP's `show` carry it, held where
  each surface's wording is held today; the references are regenerated.
- A browser test clicks the card's button and finds the query in the box,
  the item in the list, and the former query back after Back.
- The README's tour line or window section says it in one sentence.
- `tools/gate.sh` exits 0.

## Not in scope
- A button on a table's row, the copy of an item's text (#324), the
  card's price (#431), `acq web`.
- Choosing which lines matter, a range other than the minimum, a query
  from several items, and a link to the trade site.

## Rules
`TEMPLATE.md`. Mock worlds only.

## Report
`TEMPLATE.md`. Add three queries as printed: a rare with many lines, a
unique and a gem.
