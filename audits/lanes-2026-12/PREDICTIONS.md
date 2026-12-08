# Predictions for lanes-0

The designer's, written on 2026-12-08 before any model, search or
replay ran (`roadmap/briefs/lanes-0.md`). The modeller and the
attacker are not given this file until the model is recorded. The
record keeps each word for word beside what was found.

- P1. Question 1 holds but for the two cases rule 1 names, a route
  joining a lane late and another client's hit, one hit over each.
- P2. The checker finds at least one sequence that changes a rule's
  wording, most likely in the trial after a restart.
- P3. One send in flight per lane is needed for the order of reports
  and not for the count. The one-second buffer over the bucket is
  needed by nothing in the model. No question needs the spacing: what
  it bounds is outside the model.
- P4. Burst-then-stall is within one bucket's padding of the most any
  rule can send, and even pacing is no faster under the adversarial
  reading, against N26's note.

Before the model ran, the brief's cold review
(`roadmap/reviews/lanes-design-brief-9bf4734c.md`) found by reading
what P2 expected of the checker: an answer that is not the trial's
could end a closure. Rule 4 was changed for it, so P2 is judged on
what the checker finds beyond that.
