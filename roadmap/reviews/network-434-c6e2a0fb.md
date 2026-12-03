81b7d33e — the claimed replacement for #223’s review protection is incomplete; #434 supplies no explicit done-when.

- **P2 — REVIEW-CHECKLIST.md:26 — shapes 1, 10:** The retired export review is stronger than its replacement because transport items already reach other daemon files through `crate::ratelimit` re-exports. Concrete source input: add `Prepared::client(agent) -> reqwest::Client` in the transport crate, then call `crate::ratelimit::Prepared::client(agent).get(url).send().await` elsewhere in the daemon. Check 15 sees neither another `Production` nor a forbidden crate name, yet the send bypasses admission and the gate. Preserve the export review unless its replacement also covers capabilities exposed through re-exported types; the transport documentation’s confinement claim needs the same correction.

- **P2 — tools/arch-check.sh:1124 — shape 2:** The crate-name check misses Cargo dependency renames, although the new rename breaker tests only a Rust `use` alias. Concrete manifest/source input: declare `wire = { package = "acquisition-transport", path = "../acquisition-transport" }`, update the existing choke imports to `wire`, and access an exported sender through `wire` elsewhere. The dependency graph remains permitted and the forbidden spelling disappears. Require the canonical dependency name or discover its actual name before enforcing confinement. Both findings arise from treating one spelling as proof of reachability.

- Execution checks, compilation, and breaker outcomes: **not verified**, as requested. The findings concern source and manifest input to the checker, not client requests, persisted records, or upstream responses.

- Nitpicks: neither finding; both undermine the stated replacement protection, although this commit introduces no runtime bypass itself.

- The supplied issue asks the owner to choose among three options, while this commit implements a fourth design. An explicit acceptance condition for that replacement would make the done-when judgment clearer.
