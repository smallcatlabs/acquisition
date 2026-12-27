719992e48 — All three prior findings are resolved by inspection; the behavioural fixes have regression pins, but the full fix-round done-when remains unconfirmed.

Findings: none.

Cases the brief accepts:

- One unanswered request holds every account and route until its deadline.
- An unanswered trial leaves its persisted closure timed from admission.
- An unreadable closure file is logged and treated as holding none.
- An unlearned route counts separately until headers identify its policy, potentially omitting earlier sends when policies merge.

What I did not check and why:

- Gate results, test execution, simulations, and the commit’s reported comparison counts: **not verified**; this was a read-only source review.

Nitpicks: none.

Brief, plan, or prompt changes: none needed for this fix round.
