5062a60d6^..f1bd224aa — the brief’s done-when does not hold: the required measurement README, readings and numbered conclusions have not landed.

Findings, most severe first:

- **P1 — `crates/acquisition-search/examples/corpus-bytes.rs:1055`, shape 1:** Interning savings use whole-group heap bytes as though every vocabulary occurrence were an owned `String`. For ordinary persisted items, `Category.listed` already contributes its `&str` buffer to that heap, yet the formula adds another 24-byte header per entry; conversely, property-value strings enter the pooled census while their heap bytes are excluded by the `Values` skip. These share one cause: the baseline and replacement count different representations. Compute both from the same occurrences and their actual storage. The measuring agent meets this on normal categorized items with properties.

- **P1 — `crates/acquisition-search/examples/corpus-bytes.rs:1099`, shape 1:** Location savings discard item-specific information by replacing every item’s entire `Place` and location-related facts with the first item’s values. Valid persisted character items can share a location while differing in `container` and `socketed_in`; those fields cannot all become one shared value. A lossless estimate must retain their per-item storage and deduplicate only location constants. The measuring agent meets this on ordinary accounts containing equipped items and socketed gems.

- **P1 — `crates/acquisition-search/examples/corpus-bytes.rs:1278`, shape 1:** The sweep reports the visited prefix’s length rather than the number of items its selected places actually search. With 3,900 items in preceding tabs and 200 in the next tab, the 4,000-item scope searches 4,100 but prints `items: 4000`, which also mislabels the driver’s worker crossover. Count the complete resolved scope. This arises from valid persisted account data whenever a requested boundary falls inside a tab; uniform synthetic tabs conceal it.

- **P2 — `audits/corpus-memory-2026-12/measure.py:206`:** An absolute WORLD argument overrides both output-directory prefixes, placing readings and raw files inside the input store. For example, `walk /tmp/account-copy --out /tmp/results` writes under `/tmp/account-copy`, and `fresh()` removes matching files there. Keep output paths beneath `--out` using a separate world label. An agent meets this whenever using the explicitly supported absolute-path input.

Cases the brief accepts:

- The walk leaves inaccessible allocations and allocator-model differences in an explicitly unexplained residual.
- Synthetic worlds repeat trade bodies and assign distinct icons; their vocabulary is excluded from the vocabulary measurement.
- Layout changes are estimates only, and measurement-specific gate tests are explicitly out of scope.

What I did not check and why:

- Execution, gate results, test counts, OS-instrument output and measured performance: **not verified**, as requested.
- Referenced issue texts #202, #453 and #95 were not supplied; this review uses the committed brief.

Nitpicks for unlikely cases: none of the findings above.

What I would change: distinguish completion of the measuring tools from completion of the measurement record, so a tools-only range has a done-when it can meet.
