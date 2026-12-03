e351e892^..c8d2a7f9 — done-when is partly established: the guards and breakers landed, but two wording defects remain; the optional bothy assessment is not evidenced in the range.

- **P3 — tools/arch-check.sh:247 (shapes 1, 3):** The new wording promises SQLite exclusivity, while the row governs only `libsqlite3-sys`. A reader of “SQLite only through rusqlite” would infer that other bindings are refused, although the commit explicitly acknowledges uncovered bindings. The same overclaim appears at `AGENTS.md:154` and `tools/arch-check.sh:634`. Narrow these sibling claims to the dependency actually guarded, or leave the broader gap explicitly open.
- **P3 — tools/docs-check.sh:24 (shape 3):** The header still says paths are checked “by [their] file name alone,” contradicting the new whole-path matcher. For example, `missing/gate.sh` now fails despite `tools/gate.sh` existing. Update the header or remove the duplicated description.

- **Not checked:** Gate results, breaker results, test counts, and the ten-file pack comparison: **not verified**, because execution was prohibited. No client requests, persisted application data, or upstream GGG responses were exercised; this range changes checks and documentation.
- **Nitpicks:** Both findings concern words alone; neither demonstrates an application runtime failure.
- **Brief:** Record the optional bothy decision in a commit if this review must judge it without the worker’s report.
- **Plan:** No separate plan was supplied.
- **Prompt:** Include the referenced lane close requirements so their completion can be assessed.
