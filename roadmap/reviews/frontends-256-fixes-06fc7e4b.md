`06fc7e4b` — The fix-round done-when is partially met. All three apply callers refuse a second action set through the shared reader, but the new public deserializer accepts it, and text review still drops a recorded quote note for an empty plan.

- **P2 — `crates/acquisition-cli/src/plan_cmd.rs:1005`, shape 2.** Save an offline plan whose covered tabs are all fresh. Its JSON carries `quote_note`, but both text paths for `--plan=FILE` return before rendering that note when `actions` is empty. The new text test compares only the uncovered-tabs line. Render the recorded note before either return and pin that case with an actual saved zero-action document.
- **P2 — `crates/acquisition-verbs/src/refresh.rs:38`.** The new public `Deserialize` implementation gives Rust clients a second way to read `Planned`. Given a valid document with a stray top-level `actions: []`, direct deserialization ignores that field and returns the nonempty nested plan that `read_plan` correctly refuses. All three current apply callers use `read_plan`. Keep the unchecked deserialization type private, or make public deserialization enforce the same rule and pin both entry points.
- **P2 — `crates/acquisition-verbs/src/refresh.rs:246`.** On malformed client input, finding the offending member clones and parses the entire validated envelope once per preceding member. A large plan with many unknown sibling keys followed by a numeric `quote_note` makes refusal cost grow with the product of the envelope size and the sibling count. Identify the bad member while reading the wrapper once, independently of the envelope.
- **P3 — `crates/acquisition-verbs/src/refresh.rs:254`, shape 4.** A client sending `"quote_note": 3` gets the field name and a type error, but no recovery instruction. Give this branch the same actionable remedy as the unknown-field branch: submit the original document or its `plan` alone.
- **P3 — `crates/acquisition-plan/src/lib.rs:1334`, shapes 1 and 3.** The planner’s public documentation still says a tampered or hand-built envelope cannot parse. The new test supplies the counterexample by changing only `account_name`. Describe the consistency checks here as precisely as the corrected MCP reference does.

**Execution:** not verified. The review was read-only, so I did not run the build, tests, or gate.

**Nitpicks:** The two P3 wording findings.

**Brief, plan, or prompt:** No change needed.
