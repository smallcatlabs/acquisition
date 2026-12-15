c25f0a2c1^..3526db6b6 — The done-when does not fully hold: oracle coverage is incomplete; row 5 remains deferred as instructed.

- **P2 — `crates/acquisition-search/tests/common/mod.rs:182` — shape 3.** The oracle covers callers of the helper, while explicit production `answer` imports still bypass it in `next.rs`, `explain.rs`, `trade_forms.rs`, `trade_oracle.rs` and other suites; `on_workers` also compares only cached evaluations. For example, `explain.rs:22` evaluates its canonical request containing a line comparison and `pseudo.total_res` without comparing the whole answer with fresh readings. These are test client requests over fixture or captured GGG data, and evaluation decides their results, so decision 6’s exception does not cover them. Route every evaluating test entry through the comparison while preserving the original request and worker checks. Maintainers meet this gap on ordinary test runs; no production wrong answer is demonstrated.

- **P3 — `audits/corpus-layout-2026-12/reports/evaluation.md:182` — shape 1.** The recorded cache bytes overcount the bucket allocation: 50,623 boolean entries fit 65,536 buckets, which at the stated 24-byte entry plus control byte cost about **1.64 MB**, versus the reported **3.3 MB**. Likewise, 106,734 entries cost about 3.28 MB versus 6.6 MB. These insert-only maps have no value heap to explain the difference. Correct the bucket calculation and regenerate all dependent byte totals, including the heaviest-ask claim. This affects readers of the measurement record, not client or upstream input.

Cases the brief accepts:

- Readings duplicated between workers are explicitly permitted, with additional temporary memory.
- A small one-worker timing miss may await the owner’s judgment at the series’ end; the profile’s 107 ms `pattern` reading is not a finding.
- Linux and Windows measurements belong at the series’ close.

What I did not check and why:

- Execution, gate status, test results and measured performance: **not verified**; this was a read-only review.
- Scratch profiling drivers and raw samples are outside the committed evidence. Row 5’s outstanding measurements were excluded as requested.

Nitpicks: the byte-accounting finding affects documentation alone; the oracle gap is substantive.

Brief improvement: broaden “Find first” to include imported production functions and `answer_on` entry points—the current method-call search misses those oracle bypasses.
