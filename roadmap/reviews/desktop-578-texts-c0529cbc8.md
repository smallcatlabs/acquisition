`c0529cbc8` — The brief’s done-when does not fully hold. The CLI definition scan is empty and the diff stays within the allowed files, but the commandless failure report contradicts decision 2.

**Findings**

- **P2 · shapes 1 and 3 · `crates/acquisition-cli/src/plan_cmd.rs:690`.** A failed apply whose daemon supplies a log path still gets its final `daemon log: …` line from the CLI. A desktop caller using the shared report cannot reproduce that line from the shared functions. This affects real job failures when the log path is available. Keep path lookup and stderr routing in the adapter, and give the wording one shared function that takes the path.
- **P3 · shape 3 · `crates/acquisition-verbs/src/words.rs:226` and `:283`.** Both audit-mode skip summaries embed `--json` in shared text. An ordinary `refresh --plan --expand` over persisted facts with skipped tabs or characters reaches these branches. The hint is correct for today’s CLI, but any other caller selecting the same detail receives a terminal-only flag. Let the CLI supply the detail hint and preserve its bytes.
- **P3 · shape 2 · `crates/acquisition-verbs/src/words.rs:597` and `:984`.** For a job failure carrying a retained payload, `job_report(result, None)` prints a retention line that decision 2 explicitly says to omit, and the new test requires that deviation. The commit gives a reason worth keeping, but its test uses a hand-made parent failure with no failure kind, so it never exercises the `NotRecorded` case whose way-on suppression motivates the change. Resolve the wording in the brief and pin the combined report and way-on for an actual `NotRecorded` result shape. A real account meets this on a store-write failure after a fetch.

**Cases the brief accepts**

- The terminal owns wait-command spelling, redraw pacing, stream selection, and the count of additional JSON offers.
- Pricing, shop, store-status, web closure wording, and MCP documents keep their own renderers. The desktop round, Stop, and browser interaction belong to later steps.
- Child rows retain their existing target identifiers. Displaying tab names is tracked separately.

**Execution** — Gate status, test results, and runtime byte equivalence were not verified because the review was read-only.

**Nitpicks** — The audit hints work for their current caller. The retained-payload discrepancy affects a rare failure on a commandless surface. Neither indicates data loss.

**Brief and prompt** — The acceptance grep checks named definitions, so it can pass while an apply branch still formats a line inline. Checking the output sites in `apply_plan` would catch the daemon-log case.
