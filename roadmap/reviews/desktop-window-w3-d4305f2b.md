179b790f^..d4305f2b — W3’s static done-when is covered; full acceptance remains unconfirmed, with one P2 defect.

- **P2 — crates/acquisition-desktop/src/page/draw.js:134, shape 1:** Replacing the entire section on a group toggle removes the focused heading and can remove an input with a queued edit, contradicting the claim that typing is never interrupted. **Client input:** focus a blank group’s heading and press Space; the answer replaces that button, losing focus, so another Space cannot close it. With a closing answer held, tabbing into an input and typing before that answer lands also destroys the active input despite `editing`. **Fix rule:** preserve the heading across toggles and protect controls with pending edits from replacement; pin both cases with a held-response browser test.

- **Not checked:** Builds, tests, gate, browser behavior, timing judges and pristine hashes are **not verified**; execution was prohibited.

- **Nitpicks:** None; the keyboard-focus failure requires ordinary input.

- **Brief:** Add a browser acceptance case covering keyboard focus and edits queued behind a group toggle.
- **Plan:** No other change suggested.
- **Prompt:** No change suggested.
