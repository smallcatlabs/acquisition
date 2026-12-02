461e1c4a — the fix-round’s ownership finding is fixed by one rule and pinned; full completion cannot be established from the commit alone.

- **Findings:** None. Persisted legacy credentials are rejected when another account holds the loaded name, including retained names and case variants; unambiguous legacy credentials still restore.
- **Not checked:** Builds, tests, runtime behavior and gate status are **not verified**, because execution was prohibited.
- **Nitpicks:** None.
- **Brief:** No further change needed for this fix round.
- **Plan:** No change needed; the added regression case uses both legacy credential formats named by the finding.
- **Prompt:** No change needed.
