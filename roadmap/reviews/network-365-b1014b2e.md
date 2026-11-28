b1014b2e — The issue’s done-when is implemented and pinned by the committed test, based on static inspection.

- Findings: None. The marker preserves cookie redaction and passes through the existing send-report path without changing admission, pacing, or permit lifetime.
- Execution: not verified; builds, tests, the gate, and live requests were excluded by your instructions.
- Nitpicks: None.
- Brief/plan/prompt: The supplied issue describes the original cookie implementation; a follow-up acceptance criterion for the journal marker would clarify this commit’s narrower scope.
