21e4d699e^..6af31d637 — the source-level done-when is supported by inspection; one P3 wording defect remains.

- **P3 — [crates/acquisition-cli/src/cli.rs:139](/Users/tom/Development/GitHub/smallcatlabs/acquisition/crates/acquisition-cli/src/cli.rs:139), shape 3:** The tabs help still says that omitting realm and league lets `tabs` and `refresh tabs` choose different leagues, although both now resolve the same holdings by the same rule. For an unchanged store and identical filter arguments, that warning describes behavior removed by this range. Remove or correct the sentence and regenerate its two occurrences in `CLI-REFERENCE.md`. Ordinary users and agents meet it whenever they read the relevant help; no malformed client, persisted, or upstream input is needed.

Cases the brief accepts:

- Existing policy rows remain untouched, including unreadable rows, and backups count and preserve them.
- Older plan schemas are refused, requiring a newly compiled plan.
- Characters listed but never fetched do not establish a default place; explicit targets remain available.

What I did not check:

- Gate, tests, breakers, execution counts, and runtime behavior: **not verified**, as this review was restricted to reading. No live API or browser sitting was performed.

Nitpicks: the sole finding is wording-only, though encountered through ordinary help rather than an unlikely state.

Brief, plan, or prompt changes: none suggested.
