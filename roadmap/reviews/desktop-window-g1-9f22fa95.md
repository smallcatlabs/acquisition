605a1c4c^..9f22fa95 — the brief’s source and fixture requirements are met; full done-when remains unconfirmed.

- **P3 — `crates/acquisition-cli/src/search_cmd.rs:164`, shape 3:** Adding name ordering leaves sibling wording that incorrectly treats every sort as a numeric value. For client input, `--value name` is refused despite help saying it accepts what `--sort` takes; `--sort name` also joins no value despite “A sort the list lacks joins it.” The same assumption survives in `--describe answer` (`describe.rs:274`), the generated CLI reference, and the web Item tooltip (`web/page.rs:2781`), which still attributes unavailable ordering to the search refusing text. These share one cause: wording was not updated for the new sort-only exception. Fix by consistently distinguishing numeric values from the `name` order, and describe the web control’s limitation without claiming the engine lacks that capability.

- **Not checked:** Tests, gate status, benchmark figures, CI status and regeneration execution are **not verified**, because this review permits reading only.

- **Nitpicks:** The finding concerns wording; its examples require no unlikely input. I found no behavioral defect in the reviewed paths.

- **Brief:** Its unchanged-web-goldens requirement conflicts with correcting the tooltip made false by this change; allow a wording-only exception.
- **Plan:** No other change suggested.
- **Prompt:** No obstruction encountered.
