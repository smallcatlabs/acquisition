# values-1 — The language adds an item's values

## Goal
`sum(a, b …)` is a value of the search language: a query compares it,
`--sort` orders by it, `--value` and `--sum` carry it, and
`--describe` says what it is. `acq search 'sum(pseudo.total_fire_res,
pseudo.total_cold_res)>=60'` answers, on the CLI and the MCP alike. The
translation does not use it yet: that is `values-2`. The design is
`roadmap/briefs/values-design.md`, whose six decisions this brief does
not repeat.

## Inputs
- `roadmap/briefs/values-design.md`, whole, and its saved review under
  `roadmap/reviews/`.
- `decisions/search.md`: C215 (a value may be the sum of an item's
  values), in the tree before this build; C91 and C104 (one tree, the
  text and the JSON each print to and parse from it), C92, C93, C95,
  C109 (how deep a query nests: `sum( … )` is a term and no level).
- `crates/acquisition-search/src/`: `tree.rs` (`ValueRef`, `check`,
  `check_value`, the module doc on paths), `parse.rs` (`value_ref`,
  `sum`, the rule that a mistyped shape is an error showing its
  readings), `print.rs`, `json.rs`, `bind.rs` (`bind_value`,
  `SortKey`, `Atom`, `num_test`), `eval.rs` (`scalar`, `sum`, the
  evidence of a `Sum` and of a computed value, `unread_of`),
  `values.rs`, `describe.rs`, `exact.rs`.
- The generators, `tests/generated_*.rs` and `tests/common/`: the
  grammar they draw from. A value the generators cannot draw is not
  pinned by the round-trip, the equivalence or the explain properties.
- CI: the last push's run of each gate, read first; a red run is this
  step's first concern.

## Decisions
1. **The tree's variant** is named for what it is, a sum of weighed
   terms, and holds `Vec` of `{ weight: Number, value: ValueRef }`.
   `check_value` holds the design's decisions 3 and 4: two terms at
   least or one weighed; each term a `Field`, a `Pseudo`, a `Sum`, or
   the variant itself where it stands at the top, never a projection
   and never a third level; no weight of 0. The JSON is the key
   `sum_of` as the design writes it, and the reader holds each rule
   the parser does, a tree arriving as JSON checked as every tree is.
2. **The parser reads a list where it read one argument.** A term is
   an optional weight (`<number>*`), then what one-argument `sum`
   takes, or a computed value, or a field name. One unweighted line
   term gives today's tree, byte for byte. A weight is a small
   number, signed: at most four whole digits and four decimals
   (`exact::weight_reads`), so no product leaves the units. Each mistyped shape is an
   error with its reading: one unweighted term that is no line; a
   `line(P)` with no slot where its template has several; a sum of
   several three levels deep; a weight with no `*`; a weight of 0.
3. **The binder refuses by the field's kind**, with the words
   `bind_value` already has for a field that is no number. A term's
   own refusal (an unknown total, an unknown slot) is the term's, as
   it reads alone.
4. **One key, one judgement.** `SortKey` gains the variant, each term
   a weight in units and a key; `scalar` evaluates it by the design's
   decision 5, an inner sum first. A comparison on it binds to one atom that holds the key
   and the test and is decided from `scalar`: `Value` tests the number,
   `None` is lacked, `Incomplete` is undecided. Whether the atoms of a
   lone `Sum` and of a computed value could become that same atom is
   reported, not done.
5. **A row shows the sum, then its terms.** Evidence is the value by
   its canonical text, then each term's own evidence in order, a line
   shown once where two terms select it. `values.rs` reads a compared
   sum as one value, never its terms.
6. **`--describe`** rewrites the `sum` entry once for both shapes, with
   the sentence on a line counted in each term and one example of each;
   the sizes its text states are measured by the table that measures
   them.
7. **Nothing else changes meaning.** No golden of an existing query
   changes; a diff in one is a finding.

## Find first
- `git grep -n 'ValueRef::' -- crates` and `git grep -n 'SortKey::' --
  crates`: every match site; report the count and any outside the
  search crate.
- `git grep -n 'sum(' -- crates/acquisition-search/tests/language.toml
  crates/acquisition-search/tests/common`: where the grammar's cases
  and the generators' shapes live.
- `git grep -n -i 'sum' -- crates/acquisition-search/src/describe.rs`:
  the entry and what measures it.
- `git grep -n 'sum(' -- README.md CLI-REFERENCE.md MCP-REFERENCE.md
  crates/acquisition-mcp/src`: every text a person or an agent reads
  that states what `sum` takes.

## Done when
- The text, the tree and the JSON of a sum of several values each read
  back to the others, pinned by the language's table and drawn by the
  generators.
- A query, a sort, a row's value and `--sum` each take one, with a
  test of each at the search crate; one test through the CLI and one
  through the MCP show the adapter passes it.
- An item lacking every term is lacked, one with an unread term is
  undecided, a line two terms select counts in each, a term written
  twice counts twice, an inner sum is weighed whole
  (`sum(0.0001*sum(0.5*line(T).arg1, 0.5*line(T).arg2))` over 16 and 22
  is 0.0019), and a product the units cannot hold is undecided with its
  reason: a case each.
- `sum(1*"T")` reads as `sum("T")`, and `sum(1*pseudo.total_life)` and
  a JSON `sum_of` of one unweighted term are each refused with the
  reading.
- `--describe sum` states both shapes; `CLI-REFERENCE.md`,
  `MCP-REFERENCE.md` and the README's line on values are regenerated
  or edited, each diff read.
- The gate is green on the step's tree.

## Not in scope
- The translation (`values-2`), the opposite word (`values-3`).
- An order that is no value (`name` and its kin, #327).
- A count of occurrences as a term; a projection as a term; infix
  arithmetic; `has:` on a sum of several.
- The window's columns: a compared sum is a value like any other, and
  what the window does with one it does already or it is reported.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; do not push and do not close an issue.

## Report
`TEMPLATE.md`.
