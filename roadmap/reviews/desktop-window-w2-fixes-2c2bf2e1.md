2c2bf2e1 — The fix round’s code and pinning requirements hold by inspection; its gate condition remains unchecked.

- **Findings:** None. Browser failures now reach stderr and produce failure after cleanup. The held-request test checks text, selection and focus under both answers.
- **Not checked:** Gate status and runtime/test outcomes are **not verified** because execution was prohibited.
- **Nitpicks:** None.
- **Brief:** No change suggested for this fix round.
- **Plan:** No change suggested.
- **Prompt:** No change suggested.
