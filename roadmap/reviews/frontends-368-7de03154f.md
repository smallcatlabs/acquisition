`7de03154f` — #368’s guard and fixture coverage are present. The deliberate `esc(` removal and gate result are **not verified** because this review was read-only.

- **P3** — [web.rs:8365](crates/acquisition-cli/tests/web.rs#L8365) finds the row segment by the literal `<div class="seg"`. Moving `data-route` before `class` would make the test panic before it requests the fragment, although `window.js` would still find `.seg` and read its route. Read `data-route` from the segment independently of attribute order. Only a maintainer changing the markup meets this case.
- **Accepted case** — The desktop keeps its browser test. Its JSON carries the name and note as data, and the test checks the resulting DOM text and absence of injected elements. The web harness checks a different boundary.
- **Accepted case** — The web guard covers recorded HTML bodies. The new test establishes that the persisted hostile name reaches the tabs page and row fragment, and that both the name and note reach the item page. Redesigning the page goldens remains outside #368.
- **Nitpicks** — The attribute-order dependency is the sole nitpick.
- **Brief** — I would say “one exercised `esc(` call” in the done-when so readers can distinguish the requested mutation from coverage of every tab-name rendering path.
