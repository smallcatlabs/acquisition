`roadmap/briefs/desktop-window-w1.md` at `e0a6f436`: a builder could begin, but cannot finish without resolving conflicting contracts.

- **Decisions 1 / inherited `Window::ask` contract — changes what gets built.** A toggle under a refused form has no consistent prescribed implementation. `window.rs:41–49` requires `Refused` to read no corpus and directs toggles through `Counted::spot`, but `Counted::of` requires a bound `Meant`; `tests/update.rs` expressly describes toggling under a refused form without testing it. For example, edit the query to `ilvl>=`, then toggle `t1`. The first builder guess is which requirement to relax. **Smallest change:** specify how toggles obtain unfiltered place metadata during refusal, reconcile the no-corpus sentence, and add this sequence to the existing update test.

- **Decisions 1–2 / pick visibility — changes what gets built.** The fixed skeleton gives incompatible criteria for showing a picked item after changing leagues. `State::stand_in` says the pick is read only where the selected league holds it, while `document::Drawn::{pick,card}` says corpus membership suffices; `Window::ask` uses a corpus covering the realm’s live items. Picking Standard’s `r2`, then switching to Hardcore, distinguishes these contracts. **Smallest change:** specify that the address retains the pick while the document hides its pick/card outside the selected league, reconcile the document comments, and extend the league-switch test.

- **Done when / Decision 8 — changes what gets built.** Every completion check can pass while the card omits its contents. The existing card test checks identity, name and a place substring, so `sections: vec![]` satisfies it despite Decision 8 requiring properties, item level, requirements and source-grouped lines. **Smallest change:** require an assertion in the existing card test that a seeded item carries those sections in order; wording goldens can remain W5.

- **Inputs — wording.** The CI success claim lacks its discovery command, contrary to C174 and the template’s explicit CI instructions. The brief supplies commit `7a0266f3`, two run ids and their conclusions without commands beside them. **Smallest change:** add the template’s `gh run list` commands, or commands inspecting those pinned run ids.

- **Find first / first Done when — wording.** The ignore scan also finds prose rather than test attributes. Running the supplied command matches `crates/acquisition-window/tests/main.rs:6`, whose documentation mentions `#[ignore]`; the completion scan matches it too. The other discovery commands found their intended sites. **Smallest change:** anchor the ignore alternative to attribute lines, or explicitly require removing the obsolete documentation as well.

What I did not check and why: I did not build, run tests, execute checks or inspect external CI runs, following the read-only review restriction. I found no direct violation of the GGG invariants or forbidden dependency edges in the proposed work.

Form: making every skeleton comment and test authoritative spreads the contract across files without specifying precedence when they disagree.

Prompt: nothing else obstructed the review.
