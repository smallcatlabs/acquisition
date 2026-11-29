2d82ff4e — Fix-round done-when holds at source level: both prior findings are fixed and pinned; tests and gate status not verified.

- **Findings:** None. Heads use the store’s shared naming rule with an id fallback, and acts that leave state unchanged preserve a move’s reveal. The added cases exercise both reported failures.
- **What I did not check:** Build, test and gate execution, browser behavior, or live traffic, following the read-only review instruction.
- **Nitpicks:** None.
- **Brief:** No change suggested for this fix round.
- **Plan:** No change suggested.
- **Prompt:** Nothing impeded the review.
