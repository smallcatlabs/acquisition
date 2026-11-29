3bd68317^..0f9bef13 — the brief’s done-when does not fully hold.

- **P2 — tools/window-bar.py:388, shape 1:** A scroll answered in its first frame is classified as “held” even when an ask supplied its rows between the client’s scroll event and that frame. This drops the causal ask from the split and undercounts answers from requests already in flight. Classify by which document supplied the rows, rather than whether this was the scroll’s first frame.

- **P2 — tools/window-bar.py:1166, shape 2:** After the 250 ms reload pair, the intermediate document can satisfy the wait because `before` still identifies the document preceding the pair. The tool can therefore sample reload 3 while claiming to measure reload 4; it also never collects the intermediate page’s gap. Track navigation completion and page identity so each claimed gap belongs to the intended document.

- **P2 — tools/window-bar.py:354, shape 2:** The card comparison checks only its names, so two persisted items with identical names but different modifiers or notes can leave the previous card displayed while the click passes. Compare the card’s rendered sections and location with the answering document, as decision 2 requires.

- **P3 — audits/desktop-2026-11/window/README.md:193, shape 1:** “Those scrolls are the overtaken ones” contradicts the committed measurements: run 1’s act 493 and run 2’s act 540 initially lacked rows but finished **answered**, in 66.7 and 44.8 ms. Describe the overlap accurately or remove that sentence.

- **Not checked:** Gate, judge and launch execution, machine isolation, and private-store hashes were not verified; this was a read-only review.

- **Nitpicks:** The final wording finding is minor; the measurement findings affect the evidence supporting completion.

- **Brief:** Incorporate the three subsequent rulings so the measurement contract has one authoritative reading.
- **Plan:** No separate obstacle.
- **Prompt:** No obstacle.
