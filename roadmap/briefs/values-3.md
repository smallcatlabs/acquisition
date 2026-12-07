# values-3 — A reduced line is its stat below nothing

## Goal
A bound on a stat the game displays under an opposite word is exact:
the stat's value is its text's sum less its opposite forms' sum, so
The Anvil's `10% reduced Attack Speed` meets a `max` of −5 on the
`increased` id and not −11, as on the site. Today such a bound is
labelled ambiguous for the form no sum holds. The design is
`roadmap/briefs/values-design.md`; `values-2` gave the translation one
maker of a stat filter's value. Closes #46, its word left unbuilt.

## Inputs
- `roadmap/briefs/values-design.md`; #46 (`gh issue view 46
  --comments`); the oracle's finding that cites t01 to t04, the
  `reduced` spelling filed under the `increased` id and read below
  nothing.
- `crates/acquisition-search/src/trade/forms.rs` (`Kind`, `summed`,
  the refusals) and `translate.rs`: the maker of a stat filter's value
  and presence, and where a form no sum holds worsens a bound
  (`stat.text.forms`, `stat.text.refused`, `stat.text.wording`).
- `reference/trade-catalogue-v1.toml`: the row `stat.text.forms`, its
  `other` and `{forms}`, and the header's measured counts.
- C99, C113, C119, C215, C106 (the forms are data; nothing here
  judges), C116, C153, C154.
- CI: the last push's run of each gate, read first.

## Decisions
1. **A stat's value counts its opposite forms at −1.** Where a stat's
   forms include an opposite, its value is one `sum` of the text and
   plurals and, at a weight of −1, the opposite forms at the same
   slot. `Kind::summed` becomes how a kind is summed (with the text,
   against it, or not at all), read by the one maker, so the plain
   bound, a weighted group, `show` and the display index all follow.
2. **Its presence already includes the form**: presence is over every
   form. Where the bound admits zero the presence stands beside it as
   now, so a line of either word guards the bound.
3. **Only this reason is discharged.** A text whose only form no sum
   held was an opposite is exact under a bound; one that also has a
   numberless form or another wording keeps that label; a refused form
   and a text two ids share are untouched. Where every combination of
   two sign words applies to one text (`increased` and `more` in one
   line), the forms table's own pairs say which forms are opposite, and
   a form opposite in two words at once is weighed by its sign: the
   builder reads the table's rule and reports what it does there.
4. **The `{forms}` reading goes where its only use was an opposite
   form.** If every row that fills it was that case, the placeholder
   and its code are deleted and the header says so; if a numberless
   form still fills it, it stays for that kind alone.
5. **No `stat("…")` word.** `decisions/search.md`, "Not doing", gains:
   a word that names a stat however it is displayed, not until a
   person or a seat types a bound on a word-signed line and misses its
   opposite form; `sum("… increased …", -1*"… reduced …")` says it
   today. The line lands in this step's first commit.
6. **The counts are measured**, over every pair, before and after:
   how many bounded pairs are ambiguous by a form no sum holds, and how
   many of those were opposite forms alone.

## Find first
- `git grep -n 'summed()\|Kind::Opposite\|{forms}' -- crates`: every
  reader of a form's kind and of the reading.
- `ACQ_CASES=full cargo nextest run -p acquisition-search -E
  'test(c113_every_stat_id_of_the_table_translates)'` before any edit,
  for the counts decision 6 compares.
- `git grep -n 'reduced' --
  crates/acquisition-search/tests/trade-translate.toml
  crates/acquisition-search/tests/trade-oracle.toml`: the fixtures and
  oracle rows a signed value moves.

## Done when
- A bound of `max` −5 on `#% increased Attack Speed` matches an item
  whose only such line is `10% reduced Attack Speed`, and `max` −11
  does not; `min` 5 matches neither that item nor one with no such
  line. The clause is exact.
- An item carrying both words has the difference compared.
- A weighted group holding such a stat weighs the difference whole.
- `show` gives the signed number the filter compares.
- The catalogue's header and the forms table's header state their
  counts as measured, and the oracle's rows that the change meets
  leave it in the same commit.
- `decisions/search.md` holds the "Not doing" line, and `--describe
  trade`, the references and each golden are regenerated, each diff
  read.
- The gate is green on the step's tree.

## Not in scope
- A numberless form's number; another wording.
- The plural reader (#318), the unjoined texts (#281).
- The word `stat("…")` itself.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch; do not push and do not close an issue.

## Report
`TEMPLATE.md`.
