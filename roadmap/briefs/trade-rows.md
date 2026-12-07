# trade-rows — Three answers of the site, built as rows

## Goal
The trade translation reads three things as the site reads them, where
today it labels each ambiguous or misses items: a `max` of 0 on Quality
and on Link Groups (#309), a map's Base under its two blighted prefixes
(#283, its second half), and what is at stake in a bound the site
computes within one of this build's figure, or reads on a map whose
tier it knows and this build does not (#47). Nothing here waits on the
site: each rule is a numbered claim already. Closes #309 and #47; #283
keeps its first half, a pair's mean, for the step that gives the
language a weighted sum of values.

## Inputs
- `docs/design/trade-ground-truth.md`: T43, T50 and T51 (a `max` of 0),
  T47 (the prefixed Base), read whole before a row changes.
- `crates/acquisition-search/reference/trade-catalogue-v1.toml`: its
  header is the rule for every key a row may carry; the rows
  `misc_filters.quality`, `socket_filters.links`, `query.type.map`,
  `map_filters.map_tier`, the four `.q20` defence filters and the two
  damage filters at 20 % quality.
- `crates/acquisition-search/src/trade/translate.rs`: its module doc,
  the paragraphs on a `max` of 0, on `lacked`, and on a clause's other
  reading (C119, the other reading: an ambiguous row may carry the
  fragment it would be read the other way, and the answer counts what
  that adds and drops).
- `crates/acquisition-search/tests/trade-oracle.toml`: the findings
  `quality-max-zero`, `links-max-zero` and `blighted-base`, each `home
  = "build"`; `tests/trade_oracle.rs` fails on a row new or gone.
- C113 (a site search is a third spelling, each clause labelled), C99
  (a translation with a report), C106 (reference data is data and
  convention, never judgment), C122 and C153 (a behaviour pinned once,
  as a row of an existing table before a test of its own), C154 (a
  retirement names its holder), C116 (no id in user-facing text).
- CI at the brief's writing: Gate (Linux) 47848065859 and Gate
  (Windows) 47848065838, both green on `62dea058`.

## Decisions
1. **Quality's `max` of 0 is a bound, and beside it a `min` is left
   out** (T50, T43). An item showing no quality meets it, so the
   clause is `(quality<=0 or -has:quality)`, which the row's `lacked =
   "meets_maximum"` already makes of a maximum alone. The reading is
   the row's, said in the catalogue as `max_zero = "no_bound"` is said
   for Sockets: a second value of that key, named for what it does.
   The report says the `min` was left out, as it says a Sockets `max`
   was.
2. **Link Groups' `max` of 0 reads as no two sockets linked**:
   `links<=1`, a `min` beside it kept (T51: a group of one meets `min`
   1, `max` 1 and `max` 0, a group of two fails `max` 0; `min` 5 with
   `max` 0 found none). It is a third value of the same key. Whether an
   item with no socket meets it no capture shows, so the clause stays
   ambiguous on that one point and carries the other reading, the
   clause or an item with no link group: `({term} or -has:links)`.
   Check first that a lone socket gives `links` 1 in this build, with
   an abyssal one among the cases.
3. **A `max` of 0 on any other filter stays as it is**: compared as
   written, ambiguous, with its note. One table of the key's values in
   the catalogue's header; no filter is named in the translation's
   code.
4. **A map's Base is the unprefixed name under both prefixes** (T47):
   the Base `Map (Tier N)` is that base, `Blighted Map (Tier N)` or
   `Blight-ravaged Map (Tier N)`, as one term of alternatives. The rule
   is the row's, for every base text that is a map's; a prefixed Base
   the site refuses is not this step's to model.
5. **A bound within one says its band.** For the four `.q20` defence
   filters and the two damage filters at 20 % quality, the site's
   figure may fall on either side of this build's by less than one. The
   row's other reading is the one where every item within one of the
   bound falls the other way: it adds the items within one outside the
   bound and drops those within one inside, so the two counts the
   answer prints are the band, each with its route. A reading that only
   widens the bound would print "drops 0" where the site may drop
   items, and is not built. Read how these figures are rounded before
   choosing the band's edges, and say in the row's note what was found.
6. **`map_tier` says what it cannot read.** A bound on it is false on
   an item of the map category whose base names no tier, where the site
   knows a tier this build has no source for (`decisions/trade.md`,
   "Not doing"). The row is ambiguous for that, and its other reading
   adds the map-category items that lack `map_tier`.
7. **Each built finding's rows leave the oracle in the commit that
   builds it**, and the catalogue row's `note` and `says` follow. The
   header's measured counts are measured again by the script the header
   names.
8. One commit per issue's part, in the order above; the gate runs once,
   on the last tree, before the last commit is made final.

## Find first
- `git grep -n 'max_zero\|MAX_ZERO' -- crates` : every reader of the
  key and of the two notes.
- `git grep -n 'quality-max-zero\|links-max-zero\|blighted-base' --
  crates docs search` : every place a finding is named.
- `git grep -n 'other = ' -- crates/acquisition-search/reference` :
  the other readings that exist, for their form.
- `git grep -n 'q20' -- crates/acquisition-search/reference/trade-catalogue-v1.toml`
  : the rows decision 5 covers; report any it should and does not.
- `cargo nextest run -p acquisition-search --test main trade` before
  any edit, for the tests that read these rows.

## Done when
- A site search with Quality `min` 20 `max` 0 translates to the
  maximum alone and matches an item showing no quality; Link Groups
  `max` 0 matches an item of one socket and none with two linked, and
  its report carries the other reading with its counts.
- The Base `Map (Tier 13)` matches a `Blighted Map (Tier 13)` and a
  `Blight-ravaged Map (Tier 13)`.
- A bounded `.q20` defence clause and a bounded `map_tier` clause each
  print an other reading whose added and dropped counts are pinned in
  `crates/acquisition-search/tests/trade-translate.toml`.
- The oracle holds no finding named `quality-max-zero`, `links-max-zero`
  or `blighted-base`, and its test passes.
- `CLI-REFERENCE.md` and `MCP-REFERENCE.md` and every golden a row's
  words reach are regenerated, each diff read.
- The gate is green on the step's tree.

## Not in scope
- A pair's mean (#283's first half), a weighted sum of totals (#316),
  the finding `scourge-in-sum`: the values series.
- A map tier table: declined until a source is registered.
- The plural reader (#318) and the unjoined texts (#281): the next pin.
- Any change to the window's or the pages' form.

## Rules
`TEMPLATE.md`. Also: every `acq` you run is in a mock world under your
scratch (the mock-session skill); do not push, and do not close an
issue: the launching session reviews, closes and pushes.

## Report
`TEMPLATE.md`.
