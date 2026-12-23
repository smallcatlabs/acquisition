80f2ef5a7 — The fix round’s done-when is partially met. The pricing and desktop fixes hold, but the README still overstates two resolution rules.

## Findings

- **P3 — `README.md:315–316` — Shape 1.** The advice to name the realm when it differs from the policy’s assumes the policy has one realm. With persisted pc Settlers and xbox Settlers policy entries and xbox Standard facts, `acq tabs --league Standard` is refused even though xbox is a policy realm. Recommend naming both realm and league for an unambiguous read outside the policy. Ordinary multi-realm accounts can meet this.
- **P3 — `README.md:311–314` — Shapes 1, 3.** The general description still extends the store fallback to every single-league verb, although both corrected frontend references restrict it for refresh plans. With one stored league and no policy, `acq refresh --plan` refuses. State the stored-policy prerequisite alongside the general rule. Ordinary first-time setup.

## Cases the brief accepts

- A realm named alone outside the policy is refused despite stored facts there.
- A policy-only league can yield an empty read before its first fetch.
- A PoE2-only policy leaves stash requests to eligible stored facts.
- Targets held apart do not narrow a refresh selection.
- Search, raw submissions, the desktop chooser and saved plans retain their separate rules.

## What I did not check

Execution, replay results and the gate are **not verified**, as required by the read-only review.

## Nitpicks

Both findings concern wording. Neither requires a hand-made state.

## Brief and review process

The previous review’s recommendation to name both realm and league unconditionally would have avoided the remaining multi-realm ambiguity.
