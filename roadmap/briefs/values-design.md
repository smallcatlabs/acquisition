# values-design — A sum of an item's values, each counted alone

## Goal
The language can add an item's values: `sum(pseudo.total_fire_res,
pseudo.total_cold_res)>=60`. One new value serves what four issues
asked for apart, and the trade translation is rebuilt on one sentence:
a stat filter has a value, a bound compares it, and a weighted sum adds
them. That is how the site counts (T49, T52: each stat as the site
counts it alone), and today's translation, one sum over the union of
the lines, cannot say it: it refuses a total in a sum (#316), counts a
line once where the site counts it under two ids (`scourge-in-sum`),
refuses two weights, and has no mean of a pair (#283) and no number
below nothing for a `reduced` line (#46). This brief is the design; the
builds are `values-1` (the language), `values-2` (the translation) and
`values-3` (the opposite word), each with a brief of its own.

## Inputs
- #316, #46, #283 and #327, and `docs/design/trade-ground-truth.md`,
  T46, T49 and T52.
- C91 (one typed tree, a text and a JSON), C92 (a comparison binds one
  occurrence; the item's total is asked by name), C93 (absent is false,
  undecided is one outcome), C94 (a named total is reviewed data), C95
  (no aggregation language), C99 and C113 (the translation and its
  report), C119 (the other reading), C104 (the text is carried, the
  tree returned).
- `crates/acquisition-search/src/tree.rs`, `ValueRef`: a field, a
  computed value, a line's sum, one occurrence's number.
  `eval.rs`, `scalar`: the one evaluation of a value (`Value`, `None`,
  `Incomplete`). `exact.rs`: arithmetic in whole units, `Exact::times`
  none where the units cannot hold a product.
- `src/trade/translate.rs`, `weighted` and its callers: every reason a
  weighted sum is refused today; `stat.text.bounds`, the maker of a
  bounded stat's sum.
- The catalogue's own count: of 14,700 stat pairs with a bound, 4,577
  are ambiguous by a form no sum holds.

## Decisions
1. **`sum` takes several values.** `sum(a, b …)` adds, for one item,
   each term's own value: a number field, a computed value, or a line's
   sum written as one-argument `sum` takes it (`"T"`, `"T".slot`,
   `line(P).slot`). A term may carry a weight, a number and `*` before
   it: `sum(2*pseudo.total_life, "# to maximum Mana")`,
   `sum("#% increased X", -1*"#% reduced X")`. No new word: a person
   already reads `sum` as the item's arithmetic. Ruled out: infix `+`
   and `-`, since `-` is the language's not and `+` before a `#` is
   spelling; a second word (`add`, `weighted`), which would be one
   meaning under two names.
2. **Each term is counted alone.** A line two terms select counts in
   each, which is the difference from `sum(line(A or B).slot)`, where it
   counts once. Both stay, and `--describe` says the difference in one
   sentence with one example.
3. **One tree per meaning.** One unweighted line term is today's `Sum`,
   unchanged in tree and JSON. Anything else is one new variant holding
   the terms in order, each a weight and a `Field`, `Pseudo` or `Sum`:
   never a projection (inside `sum` a line's slot is its sum, as now),
   never a sum of sums. One unweighted term that is no line
   (`sum(pseudo.x)`) is an error that shows its reading, the value
   itself. A weight of 1 is not written and not held; a weight of 0 is
   refused. One maker in `tree.rs` builds the variant from terms and
   gives a lone unweighted term back as itself, for the translation.
4. **Lacked, incomplete, exact.** A term the item lacks adds nothing.
   The sum is lacked only when every term is, so one holding a line's
   sum never is (nothing sums to zero, as now). It is incomplete when
   any term is, its subtotal what was read. Arithmetic is `Exact`'s; a
   product the units cannot hold leaves that item undecided with a
   reason that says so, never a rounded number.
5. **One evaluation.** The binder makes one key of it for a sort, a
   row's value and `--sum`, and a comparison on it is decided from
   `scalar`, the sort's own judgement. Its evidence on a row is its
   value by its canonical text, then each term's own evidence.
6. **The translation: a stat filter has a value.** One maker gives a
   running stat filter's value: a total's computed value, or a line's
   sum over its text and plurals, its slot the text's own. A plain
   bound compares it; a weighted group is `sum` of each filter's value
   at its weight, compared with the group's bounds as sent. So a total
   joins a sum, weights may differ, lines of different slots add, a
   blank weight is 1 (T52), and a crafted line under its explicit id
   and its crafted id counts twice, as the site counts it (T49). The
   bound is no longer divided by the weight, so the refusals for a
   quotient that is no exact decimal, for two weights and for "no one
   slot" are deleted with their notes.
7. **What that removes.** The row `stat.scourge.summed` and the
   `{without}` reading: the site's sum and this one now agree on
   e043's ring (28 + 28 − 28), so the clause is exact and its oracle
   rows leave. `tree::sum_of_lines` goes if nothing else calls it.
8. **A pair's mean is two half weights.** A text of two `# to #`
   compares `sum(0.5*line(T).arg1, 0.5*line(T).arg2)`, the first
   pair's mean (y07). Every such text the site lists shows one roll
   twice, so the first pair is the row's stated choice, and no slot
   word is added.
9. **The opposite word is a weight of −1.** A stat's value is its
   text's sum less its opposite forms' sum (`reduced` under
   `increased`; The Anvil's 10 % reduced meets `max` −5). The bound is
   then exact where today it is ambiguous by `stat.text.forms`, and
   the `{forms}` reading goes for that kind. A numberless form and
   another wording stay as they are labelled today.
10. **No `stat("…")` word yet.** #46 asked for a name for a stat however
   displayed. With decision 9 the translation is exact without it, and
   a person can type the same sum. The word would be shorthand over
   the forms table, a second way to say one thing, and no answer has
   differed for its lack: it becomes a "Not doing" line whose trigger
   is a person or a seat who types a bound on a word-signed line and
   misses its opposite.
11. **What stays refused in a weighted group**, each by a note that
   names no place in the site's query (#421): a filter with a bound of
   its own, a stat with no number, a stat the build does not read.

## The registry, before any code
`decisions/search.md`, a new entry:

> **C215 — A value may be the sum of an item's values, each term counted alone.** `sum(a, b …)` adds a number field, a computed value or a line's sum, each under an optional weight. A term the item lacks adds nothing; the sum is lacked only when every term is, incomplete when any is, and exact or undecided, never rounded. A line two terms select counts in each. *Why:* the trade site's weighted sum is the sum of each stat's value as the site counts that stat alone, which one sum over the lines' union cannot say, and a person's own sum of two totals otherwise waits for a reviewed total of each pair. *Pinned:* `acquisition-search/tests/language.rs`, `acquisition-search/tests/answer.rs`.

`decisions/trade.md`, "Not doing": the line on user-authored weighted
sums is deleted, since the translation runs every weighted group whose
filters each have a value. `decisions/search.md`, "Not doing", gains
decision 10's line. C215 lands with this brief, since a cited ruling
must be in the registry; the two "Not doing" lines change with the
build that makes each true.

## Done when
- This brief is reviewed once and its findings answered here.
- `values-1`, `values-2` and `values-3` each close on their own
  done-when; the series closes #316, #283 and #46.
- At the series' end the catalogue's header states its counts again,
  measured, and the ambiguous bounded pairs have fallen by the
  opposite-word forms.

## Not in scope
- An order by price in one currency, by text or by fetch time (#327):
  an order is no value, and has its own step.
- `pseudo.cdps` (#416): a derived field, its own step.
- A count of occurrences as a term, which would give a numberless form
  its number: not until a bound on one is met.
- The window's and the pages' forms: they send the site's JSON and
  read the translation, so they change by this and are not edited.
