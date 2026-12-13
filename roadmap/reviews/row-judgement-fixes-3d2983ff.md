3d2983ff7 — the fix round’s three findings are fixed and pinned; completion remains subject to execution verification.

Findings: none. Restore now follows missing ancestors from the table, tree failures share the unreadable class’s remedy, and job 22 retains its behavioral assertion without duplicating the outcome sentence pinned by job 100.

Cases the brief accepts:

- Unreadable persisted rows remain on disk; repair and pruning are outside scope.
- Finished rows of unknown kinds remain readable when their outcomes read.
- An unreadable finished outcome is refused by result; status and cancel retain their existing behavior.

What I did not check and why:

- Tests, claimed failures against the parent commit, and the gate: **not verified**, because this review permits reading only.

Nitpicks: none.

Brief, plan, or prompt changes: decision 3’s description of restore using only loaded parents is superseded by this fix; the fix round’s preceding review clearly supplies the corrected requirement.
