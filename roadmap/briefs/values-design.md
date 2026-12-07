# values-design — A sum of an item's values, each counted alone

## Goal
The language can add an item's values: `sum(pseudo.total_fire_res,
pseudo.total_cold_res)>=60`. One new value serves what four issues
asked for apart, and the trade translation is rebuilt on one sentence:
a stat filter has a value and a presence, a bound compares the value,
and a weighted sum adds the values. That is how the site counts (T49,
T52: each stat as the site counts it alone), and today's translation,
one sum over the union of the lines, cannot say it: it refuses a total
in a sum (#316), counts a line once where the site counts it under two
ids (`scourge-in-sum`), refuses two weights, and has no mean of a pair
(#283) and no number below nothing for a `reduced` line (#46).

This brief is the design of the value. The builds each have a brief
that carries its own decisions and done-when: `values-1` (the
language), `values-2` (the translation), `values-3` (the opposite
word).

## Inputs
- #316, #46, #283, and `docs/design/trade-ground-truth.md`, T46, T48,
  T49 and T52.
- C91 (one typed tree, a text and a JSON), C92 (a comparison binds one
  occurrence; the item's total is asked by name), C93 (absent is false,
  undecided is one outcome), C94 (a named total is reviewed data), C95
  (the counts view takes one number of an item; no aggregation
  language), C104 (the text is carried, the tree returned), C109 (how
  deep a query nests).
- `crates/acquisition-search/src/tree.rs`, `ValueRef`: a field, a
  computed value, a line's sum, one occurrence's number. `eval.rs`,
  `scalar`: the one evaluation of a value (`Value`, `None`,
  `Incomplete`). `exact.rs`: arithmetic in whole units, `Exact::times`
  none where the units cannot hold a product.
- Its review, `roadmap/reviews/values-design-brief-4b7b6385.md`, whose
  findings this text answers; the commit that revised it says where
  each answer stands.

## Decisions
1. **`sum` takes several values.** `sum(a, b …)` adds, for one item,
   each term's own value: a number field, a computed value, a line's
   sum written as one-argument `sum` takes it (`"T"`, `"T".slot`,
   `line(P).slot`), or a `sum( … )` of several values. A term may carry
   a weight, a number of at most four whole digits and four decimals
   and `*` before it:
   `sum(2*pseudo.total_life, "# to maximum Mana")`,
   `sum("#% increased X", -1*"#% reduced X")`. No new word: a person
   already reads `sum` as the item's arithmetic. Ruled out: infix `+`
   and `-`, since `-` is the language's not and `+` before a `#` is
   spelling; a second word, one meaning under two names.
2. **Each term is counted alone, and a term written twice counts
   twice.** A line two terms select counts in each, which is the
   difference from `sum(line(A or B).slot)`, where it counts once. Both
   stay, and `--describe` says the difference in one sentence with one
   example.
3. **A term may be a sum of several values, one level deep.** A value
   that is itself arithmetic keeps its own weight: a pair's mean under
   a group's weight is `sum(0.0001*sum(0.5*line(T).arg1,
   0.5*line(T).arg2), …)`, evaluated inside first, where one flat list
   would need a weight of 0.00005 that the language does not read. The
   inner sum's terms are never sums of several: the check refuses a
   third level, so `sum( … )` stays a term and no level of C109.
4. **One tree per meaning.** A weight of 1 is no weight, wherever it is
   written: it is held as 1, never printed, and absent from the JSON.
   A weight of 0 is refused. After that: one unweighted line term is
   today's `Sum`, unchanged in tree, text and JSON
   (`{"sum":{"lines":…,"slot":…}}`); one unweighted term of any other
   kind is an error showing its reading, the value itself; anything
   else is the new variant, its terms in order. So `sum(1*"T")` is
   `sum("T")` and `sum(1*pseudo.total_life)` is refused with
   `pseudo.total_life`. One canonical pair:
   `sum(pseudo.total_fire_res, 2*"# to maximum Life")` is
   `{"sum_of":[{"value":{"pseudo":"total_fire_res"}},{"weight":2,
   "value":{"sum":{"lines":…,"slot":"arg1"}}}]}`. The JSON reader takes
   `"weight":1` as absent and holds every other rule above as the
   parser does. One maker in `tree.rs` builds a value from terms and
   gives a lone unweighted term back as itself.
5. **Lacked, incomplete, exact.** A term the item lacks adds nothing.
   The sum is lacked only when every term is, so one holding a line's
   sum never is (nothing sums to zero, as now). It is incomplete when
   any term is, its subtotal what was read. Arithmetic is `Exact`'s; a
   product the units cannot hold leaves that item undecided with a
   reason that says so, never a rounded number.
6. **One evaluation.** The binder makes one key of it for a sort, a
   row's value and `--sum`, and a comparison on it is decided from
   `scalar`, the sort's own judgement. The counts view still takes one
   number of an item (C95): this is an item's arithmetic and adds
   nothing across items.

## The registry
C215 (a value may be the sum of an item's values, each term counted
alone) is in `decisions/search.md` since this brief's first commit.
Each "Not doing" line changes with the build that makes it true:
`values-2` deletes the trade area's line on user-authored weighted
sums, and `values-3` adds the search area's line on a `stat("…")`
word.

Two of these choices are in the owner's classes, scope both, and are
taken under his delegation of 2026-12-07 ("you have ownership of the
development process and the code and decision-making"): the weighted
sum is general where the ruled scope was a sum of named totals, since
the oracle's own `build` finding needs a line's sum as a term; and
#46's word is not built. Each is filed for him, closed, by the close
of the build that lands it (C179, what reaches him).

## Done when
- The review is saved under `roadmap/reviews/`, and this text and the
  three build briefs answer each of its findings or say why one is not
  taken, in a commit whose docs gate is green.

## Not in scope
- Anything of the translation, `show` or the catalogue: `values-2` and
  `values-3`.
- An order that is no value (#327), `pseudo.cdps` (#416): steps of
  their own.
- A count of occurrences as a term, which would give a numberless form
  its number: not until a bound on one is met.
- The outbound translation of a query to the site: declined
  (`decisions/trade.md`, "Not doing"), and nothing here writes one.
