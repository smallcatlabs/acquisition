3e6500052^..06160a13b — the fix round addresses the four original findings, but its done-when does not fully hold: distinct worlds can overwrite each other’s evidence.

Findings, most severe first:

- **P2 — `audits/corpus-memory-2026-12/measure.py:210`:** Absolute WORLD paths are labelled by basename alone, so different stores silently share—and delete—each other’s measurement output. Running `walk` first against `/tmp/a/store` and then `/tmp/b/store`, with the same `--out /tmp/results`, sends both to `readings/at-store` and `raw/at-store`; the second invocation’s `fresh()` removes the first’s evidence. Output identity must distinguish the complete world path, or refuse a label already associated with another world. A measuring agent comparing ordinary persisted stores can meet this whenever their directory names coincide; no malformed store or unusual GGG response is needed.

Cases the brief accepts:

- Inaccessible allocations and allocator-model differences remain in the explicitly unexplained residual.
- Synthetic worlds repeat trade bodies and use distinct icons; their vocabulary is excluded from measurement.
- Layout changes remain estimates, and measurement-specific gate tests are outside scope.
- Loading an absolute-path world may write its kept file, as documented.

What I did not check and why:

- Execution, gate results, regression-test outcomes and measurements: **not verified**, as requested.
- Issue texts #202, #453 and #95 were not supplied; this review uses the committed brief and prior findings.

Nitpicks for unlikely cases: none of the findings above.

What I would change: the brief should specify where fix-round regression pins belong when gate tests are excluded.
