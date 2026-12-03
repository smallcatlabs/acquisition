bdd99ace^..8fc69fa5 — the fix-round done-when does not fully hold: the lone-socket finding remains unresolved.

- **P2 — tools/trade-sheet.py:3123, shape 2:** Restricting zh05–zh06 to nonunique Stygian Vises still does not isolate one socket. **Failing upstream input:** the committed Golem Bind (`search/pseudo-stats/data/bodies.json:1345`) is a rare, corrupted Stygian Vise with no sockets; zh05 can find such a belt and incorrectly conclude that a lone abyssal socket meets `max` 0. Require exactly one socket in both queries, or qualify conclusions by the sockets actually fetched.

- **P2 — crates/acquisition-search/tests/trade-oracle.toml:126, shape 3:** The quality fix leaves its sibling experiment prescribing the inference the saved review rejected. **Failing upstream reading:** an ignored filter returns ten gems without quality while positive-quality gems exist elsewhere; `asks` still directs the reader to conclude that zero bounds and missing quality meets it. Make this instruction require zh03’s discriminating comparison too, or point to the corrected experiment as its single definition.

- **P3 — tools/trade-sheet.py:3182, shape 11:** “The search #316 and the window’s seat met” introduces session history into code and its generated wording. **Concrete reading:** the experiment carries an account of a past seat without a record citation. Retain the issue reference and experimental purpose; keep the seat’s history in its record.

- **Not checked:** execution, generated-link decoding, gate status and actual site responses — not verified, as instructed; no daemon, frontend request handling or store persistence changed.
- **Nitpicks:** only the P3 history wording; the P2 cases can affect ordinary sitting interpretations.
- **Issue:** the owner’s pending sitting is outside this fix round and is not a finding.
- **Plan:** no separate plan was supplied.
- **Prompt:** no change needed.
