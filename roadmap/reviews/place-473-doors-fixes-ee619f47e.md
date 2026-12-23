`d08d36d91^..ee619f47e` — The fix round’s done-when does not fully hold. The original contradictory refusal is fixed, but genuinely disjoint selections lose their required refusal.

### Findings

- **P2 — `crates/acquisition-plan/src/place.rs:346–352` — Shapes 4, 10.** Removing the `apart` branch also removes the distinction required by decision 4 of the inherited `place-473` brief. With persisted tabs `Keepers-1` and `Later-1` in separate pc leagues, client input `acq refresh --tabs Keepers-1,Later-1` now offers both leagues, although neither can fetch both tabs. Each offered plan treats the other tab as unknown. Preserve the refusal explaining where each genuinely disjoint target is held, while excluding unsupported targets from that determination. The replacement pricing test cited in the retirement does not hold this property for selections. Real multi-league accounts can encounter this occasionally.
- **P3 — `crates/acquisition-plan/src/place.rs:348–352` — Shape 1.** “Everything named” can include targets discarded as unknown. Given two pc characters without recorded leagues, two held pc leagues and a PoE2 character `m`, `acq refresh --all --characters a,b,m` can report that everything named is held in both pc leagues. Describe only the known targets that narrowed the candidates. This requires an unusual combination of persisted facts and client input.
- **P3 — `crates/acquisition-desktop/src/main.rs:319` — Shapes 3, 6.** The new remedy interpolates the league without quoting it, as does the existing sibling at line 395. For client input `--league 'Hardcore Standard'`, the displayed `--league Hardcore Standard` splits into two arguments when copied. Quote the league consistently or omit its value from both remedies. Players using multiword league names can encounter this whenever resolution fails.

### Cases the brief accepts

- A character held exclusively in PoE2 does not narrow a selection requesting stash tabs and is reported as unknown by the resulting pc plan.
- A fully named place bypasses inference, leaving endpoint validation to the existing path.
- Reviewed plan files retain their own place and supplied flags remain assertions.
- Raw submissions, all-place listings and the desktop chooser retain their existing scope.

### What I did not check

Gate results, test execution and runtime behaviour — **not verified**, as required by the read-only review.

### Nitpicks

The “everything named” wording is a nitpick given the unusual persisted state it requires.

### Brief and prompt

The inherited `place-473` brief has been deleted from the reviewed tree. I recovered it from `c0d725a81^`. The doors brief should cite that revision and explicitly say whether its disjoint-target rule applies to refresh selections.
