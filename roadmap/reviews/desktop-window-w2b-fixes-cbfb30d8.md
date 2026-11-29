f7dc088e^..cbfb30d8 — the fix-round done-when does not fully hold.

- **P2 — tools/window-bar.py:1253, shapes 1 and 2:** The launch now silently excludes an unmeasured page’s gap while allowing success. For driver-issued reloads, an intermediate page can send `/here` and leave before its beacon finishes, so the resource-timing lookup returns `null` despite its script having run; `cut` increases, but the success check ignores it. Record the beacon’s send independently of completion, distinguish an unsent beacon from unavailable timing, and pin this schedule before claiming every relevant page’s gap was measured.

- **P3 — audits/desktop-2026-11/window/README.md:107, shape 1:** The stated load range, 1.68–2.48, contradicts the committed measurements. In `run-3.jsonl:1`, `load_after[0]` is 3.4609375; subsequent scenarios also exceed 2.48. Derive the range from every recorded sample and name which load-average interval it describes, or remove the range.

- **Not checked:** Gate, judge and launch execution, machine isolation, and private pristine-store hashes: not verified; this was a read-only review.
- **Nitpicks:** The load-range wording is minor; the omitted page timing affects the evidence this fix must establish.
- **Brief:** Incorporate the three subsequent rulings so the measurement contract has one authoritative reading.
- **Plan:** No separate obstacle.
- **Prompt:** No obstacle.
