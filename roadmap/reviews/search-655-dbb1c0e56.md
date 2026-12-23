`6f9680ca8^..dbb1c0e56` — The three done-when lines hold by inspection for the five form filters. Two related user-facing paths still need correction.

### Findings

- **P2 — `crates/acquisition-window/src/columns.rs:99` (shapes 3, 7).** Manually added columns still use the realm-independent translation, while the form and its automatic columns use the league’s translation. In PoE2, filter Armour at 110 and add Armour through the column finder. The list can now carry both `armour` and `armour.q20`, both headed “Armour”, with the latter undecided. Resolve a filter’s added column through the same realm-aware rule as its form line, including after a league change, or distinguish the two readings explicitly. An ordinary PoE2 user adding a column can encounter this.
- **P3 — `crates/acquisition-cli/src/search_cmd.rs:162` (shape 3).** `--trade` still ends with “PoE1 only”, while the adjacent `--trade-file` help describes the new PoE2 behaviour. A reader considering `--realm poe2 --trade` with query JSON is told conflicting things about a supported request. Distinguish the supported PoE1 site format from the realm searched, consistently in the help, reference and README tour. Any user consulting the help can encounter this.
- **P3 — `crates/acquisition-search/src/error.rs:317` (shape 1).** Realm refusal wording attributes every eliminated offer to the request’s places, although the new translation check can eliminate offers independently. On a store holding PC and PoE2, submit a realm-less trade Armour request with matching text `armour=110..110` and no places. Only PoE2 survives validation, yet the refusal says “which its places allow”. Attribute narrowing to the actual constraint or use wording covering both. This requires a hand-assembled client request or an agent reusing translated text without its scope.
- **P3 — `crates/acquisition-window/tests/list.rs:1198` (shape 10).** The window test repeats the entire new explanatory sentence already pinned twice in `crates/acquisition-search/tests/cases/poe2.cases:67,77`. A wording change requires three edits across two crates. Keep one wording pin and have the window test establish that the appropriate translation note reaches the correct line. This affects maintainers whenever the wording changes.
- **P3 — `decisions/trade.md:11` (shape 1).** The amended ruling’s `Pinned` path has lost its closing backtick and still points only to the property tests, which do not hold the new realm-dependent translation. Restore the Markdown and name the translation test that holds the added property. This affects readers tracing the ruling to its evidence.

### Cases the brief accepts

- Explicit `*.q20` and `*_q20` language queries remain undecided on PoE2 items. The change concerns site filters, and the quality calculation remains unknown.
- An all-realms search retains one PoE1 translation, leaving affected PoE2 values undecided. The brief concerns a selected PoE2 league.
- PoE2 trade-site URLs remain outside the accepted import format.
- Ward follows the amended ruling, without claiming an observed PoE2 item displaying Ward.

### What I did not check

Execution, browser behaviour, test results and gate status — **not verified**, as requested.

### Nitpicks

The realm-refusal wording, duplicated wording pins and ruling citation are nitpicks for uncommon inputs or maintenance work.

### Brief and prompt

The brief could specify whether a column added by the same filter name must follow the league’s reading when the user changes leagues.
