`e49c599a` — Issue #410’s done-when holds only in part. Both missing-file cases are covered, but the printed remedy can fail for an account the desktop successfully opened by UUID.

- **P2 · [frontend.rs:420](crates/acquisition-verbs/src/frontend.rs#L420) · Shape 6.** The remedy discards the resolved account’s UUID and prints its username. If the persisted index contains two accounts named `Alice#1234`, the desktop can select either by UUID, but the printed `acq policy --account 'Alice#1234'` returns `ambiguous_account` and creates neither file. Print the resolved UUID as the selector and pin this case with two same-name accounts.
- **P2 · [frontend.rs:548](crates/acquisition-verbs/src/frontend.rs#L548) · Shape 7.** Checking both paths before opening either masks the first store error. With persisted intent bound to another UUID and the facts file absent, the desktop reports missing facts, but its suggested `acq policy` stops at the intent mismatch before it can create them. Classify absence as each file is opened, preserving intent-first error order.
- **P3 · [fault.rs:328](crates/acquisition-verbs/src/fault.rs#L328) · Shape 1.** A missing intent file cannot establish that “nothing has been set by hand” for the account. The changed test itself sets a policy and then removes its file. Say that no saved prices or sync policy are available for the account in this store.

**Not verified:** Runtime behavior, test results, and gate status. The review was read-only.

**Nitpicks:** Only the P3 wording issue. The two P2 cases leave the printed remedy unable to perform the promised action.

**Brief:** Define the refusal in terms of what the store currently holds. The same missing file can result from first use or loss.
