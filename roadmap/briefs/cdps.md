# cdps — A weapon's chaos damage per second, as a value and a line of the window's form

## Goal
The C++ app's search form has a cDPS range and the desktop window's
form has no line for it, because the search language has no chaos
damage value (#416; the window's record, `audits/desktop-2026-11/
window/README.md`, lists cDPS as the one C++ filter with no line).
After this step `pseudo.cdps` is a value like `pseudo.edps`, and the
window's form has a Chaos DPS line that takes a range. Closes #416.

## Inputs
- #416 (`gh issue view 416 --comments`): `pseudo.dps` already counts
  chaos damage, so `pseudo.cdps` must equal `dps - pdps - edps`.
- `crates/acquisition-search/src/pseudo.rs`: `Derived` and every match
  on it (`Pdps`, `Edps`, the damage kinds each reads, the definition
  each prints), and the tests beside them; `tests/trade_dps.rs`.
- `crates/acquisition-window/src/form.rs`: `Own`, `OWN`, `made`, how
  an own line becomes a term, and the test that holds every row's
  term to the search's binder; `stats.rs` and `columns.rs` where a
  line or a head reads `OWN`.
- C46 (shared semantics are in Rust, once), C101 and the totals'
  rulings `pseudo.rs` cites, C116, C122, C153.
- CI: as `TEMPLATE.md` says, read first.

## Decisions
1. **`pseudo.cdps` is made as `pseudo.edps` is**, over the weapon's
   Chaos Damage alone: the range's mean times attacks per second,
   lacked and unread exactly where `edps` is for its own damage. It is
   one more row wherever `Edps` is a row: no new path. No twin at 20 %
   quality: quality raises physical damage alone, as `pdps_q20`'s own
   definition says.
2. **The three parts add to the whole.** Where `dps`, `pdps`, `edps`
   and `cdps` are all decided for an item, `dps` is their sum, held by
   one test over the search crate's weapons and, if the generators
   draw weapons, a generated property.
3. **The window's form gains one own line, Chaos DPS, a range.** It
   stands under the capture's Weapon Filters heading beside the site's
   damage lines, takes a `min` and a `max` read as every number input
   of the form is, and writes what the form's site ranges write: one
   bound as `pseudo.cdps>=min` or `pseudo.cdps<=max`, both as
   `pseudo.cdps=min..max`, a minimum above its maximum as a search
   that matches nothing, told in words that claim nothing of the
   site. A range is a shape an own line has not
   had: it is one more variant of `Asks`, naming the value it bounds,
   so the next ranged own line is a row and no code. The site's own
   ranged lines are untouched.
4. **The line is the window's own**, marked as its other own lines
   are: the trade site has no such filter, so nothing of it goes
   outbound.

## Find first
- `git grep -n 'Derived::Edps\|"edps"' -- crates`: every place the
  elemental value is a row, for the chaos one.
- `git grep -n 'pseudo.edps' -- crates CLI-REFERENCE.md
  MCP-REFERENCE.md README.md`: every list and golden of the damage
  values.
- `git grep -n 'OWN\b\|Own {' -- crates/acquisition-window`: every
  reader of the own lines' table.

## Done when
- `acq search 'pseudo.cdps>=1'`, run by a CLI test over a world its
  harness builds with one weapon that has chaos damage and one that
  has none (the mock provider's items have neither), finds the first
  and its row shows the value; the second lacks it; `--describe
  pseudo.cdps` defines it.
- The test of decision 2 passes, and breaking the chaos row's damage
  kind fails it.
- The window's document shows the Chaos DPS line under Weapon Filters
  with two inputs; a `min` of 100 makes the search `pseudo.cdps>=100`;
  the table's test still holds every own row's term to the binder.
- The record's row for cDPS (`audits/desktop-2026-11/window/
  README.md`) is a record and is left; the form's document, asserted
  in the window's tests, shows the line.
- The two `--describe` goldens are regenerated, each gaining the
  value's row and nothing else.
- The gate is green on the step's tree.

## Not in scope
- A chaos damage filter in a trade site search, inbound or outbound:
  the site has none.
- Other ranged own lines; the form's layout.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; the browser tests need a Chromium-family browser
(`ACQ_TEST_BROWSER`); before the gate, the search crate's generated
suites at CI's count under two seeds (`ACQ_CASES=full
PROPTEST_RNG_SEED=<n> cargo nextest run -p acquisition-search
--all-targets`); do not push and do not close an issue.

## Report
`TEMPLATE.md`.
