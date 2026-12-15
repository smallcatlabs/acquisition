a94f638ea^..c673f0b97 — The fix round’s static requirements hold: prior findings are addressed or explicitly named as not taken with reasons, and row 5 records the permitted one-worker deferrals.

Findings: none.

Cases the brief accepts:

- Four one-worker misses await judgment at the series’ end: `pattern` at `owner-1000000` (100–104 ms); `total` (119–122), `pattern` (108–119) and `sorted` (106–110) at `w1000000`.
- Workers may duplicate readings, at the stated temporary-memory cost.
- Linux and Windows measurements belong at the series’ close.

What I did not check and why:

- Execution, gate status, test results and measured performance: **not verified**; execution was prohibited.
- Scratch counters, drivers and raw samples are outside the committed evidence; I checked the recorded method, arithmetic and comparisons.
- The explicitly deferred places-document and cross-crate oracle paths remain exclusions; this round does not establish their equivalence.

Nitpicks: none.

Brief improvement: update “Find first” to include imported functions and qualified calls; its method-call search still misses the bypasses this round corrected.
