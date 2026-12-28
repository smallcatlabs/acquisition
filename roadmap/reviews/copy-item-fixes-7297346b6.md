7297346b6 — the prior behavioral finding is fixed and pinned by the refusal test; one P3 finding remains.

Findings:

- **P3 — crates/acquisition-search/src/game_text.rs:114, shape 11.** The new comment puts calendar history into code with “a flag of December 2026”; remove the date and retain the N63 citation, keeping history in the ground-truth record. Only source readers meet this wording; it has no runtime effect.

Cases the brief accepts:

- Persisted bodies carrying an unsupported display field receive a reason instead of guessed text; both added fields now follow that rule.
- PoE2 items still receive neither copy text nor a button.
- Missing chart shapes and resonator sockets still produce reasons.

What I did not check and why:

- Test execution, census results, browser behavior, and the gate: **not verified**, as instructed; review used committed source and affected callers only.

Nitpicks:

- The P3 comment finding is a wording-only nitpick.

What I would change:

- The prior review’s opening mentions a belt mismatch without a corresponding finding; make the opening agree with the findings so the fix round’s obligations are unambiguous.
