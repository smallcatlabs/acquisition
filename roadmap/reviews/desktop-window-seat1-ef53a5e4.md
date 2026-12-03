b04d214f^..ef53a5e4 — the functional done-when is implemented and pinned by inspection; two P3 findings remain.

- **P3 — crates/acquisition-window/tests/list.rs:322, shape 11:** New test comments record the seat’s history in code. The concrete reading is “the seat’s fault”; corresponding comments occur in this file, tests/update.rs, and acquisition-desktop/tests/window.rs. One cause covers these instances: remove the seat attribution and retain the behavioral explanation, keeping history in the records as AGENTS.md requires.
- **P3 — audits/desktop-2026-11/window/README.md:1003, shape 1:** “The step changed nothing a click waits on but the probe” overstates what the diff supports. An answered pick also traverses changed folding and drawing code, including notice replacement and cell-tooltip creation. Remove this clause or narrow it to what changed in the measurement tool.

- **Not checked:** Execution-dependent done-when criteria—including browser behavior, performance results, and the gate—are **not verified**, because this review was restricted to reading.
- **Nitpicks:** Both findings concern wording and could reasonably be called nitpicks; neither establishes a runtime defect.
- **Brief:** “One commit per fault” conflicts with its grouped fault requirements; explicitly permit one commit per shared cause.
- **Plan:** No additional obstacle.
- **Prompt:** No obstacle.
