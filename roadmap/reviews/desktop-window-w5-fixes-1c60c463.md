741e0eaa^..1c60c463 — both prior findings are resolved and the placement fix is pinned; full done-when remains unconfirmed.

- **P3 — audits/desktop-2026-11/window/README.md:439; shape 1.** An overbroad replacement deletes W3b’s measurements, the W4a–W4c sections, and W5’s introduction, leaving W5’s new results beneath the W3b heading. A reader seeking W3b’s evidence now encounters measurements of `741e0eaa`, while the earlier comparison records are missing. Restore those sections and restrict the measurement replacement to W5; each result must remain attributed to the product measured.

Tests, browser behavior, measurement reproduction and the gate are **not verified**: this was a read-only review, with no project code executed.

Nitpicks: the finding concerns documentation alone, though it materially confuses the measurement history.

Brief: explicitly stating fallback placement across the conditional separator would remove ambiguity. Plan: nothing impeded this review. Prompt: no change suggested.
