8be295258^..55e7506f0 — the final fix round’s done-when holds by source inspection: the cooperative-budget finding is corrected and pinned; no new findings.

Findings: none.

Cases the brief accepts:

- Routes may overlap before upstream headers establish that they share a policy.
- A token read before another lane’s rejection lands may still receive a 401 and fail its job.
- A refresh granting insufficient token life fails its job without sending its GET.
- Stored-listing revalidation, lane-based ETAs, refresh landing redesign and a live run remain outside scope.

Not verified: tests, gate, breakers, reported counts and runtime/platform behaviour; nothing was built or executed, as requested.

Nitpicks: none.

The range includes the build and successive fixes, so I assessed the final tree against the saved findings; the registry cleanup remains reserved for the close, as the brief specifies.
