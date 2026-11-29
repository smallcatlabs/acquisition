`roadmap/briefs/desktop-window-w2b.md` at `7fb48368`: needs revision before a builder can implement and judge the measurement unambiguously.

- **Decisions 1–2 — changes what gets built.** The brief leaves the distinction between a DOM update and an answer actually drawn in a frame unresolved. The spike waits for paint before sending another request; current `page/ask.js` calls `Drawer.draw` and immediately sends pending work, so an intermediate answer may be replaced before rendering. The first builder guess is how to classify that act. Specify document-to-DOM verification, a post-render observation point, and answered/refused/overtaken outcomes without changing the product’s request scheduling; reuse the comparison shape in `tests/window.rs::shows_the_answer`.

- **Decision 4 / Done when — changes what gets built.** The judge is required to reject misses but is not required to reject missing or unjudgeable scenarios. Reading the supplied `judge.py::line` shows that no answered acts produces “not judged”; `drive.py` can also leave its click loop without clicking when no items are found. Three incomplete runs could therefore receive successful judge exits while never demonstrating the click bar. Require failure for missing scenarios, missing required samples, invalid frames and unfinished acts, with explicit handling of legitimate refusals and overtaken inputs.

- **Decisions 2 and 5 / Not in scope — changes what gets built.** The prescribed split cannot establish that latency inside an irreducible ask belongs to search. `main.rs::ask` includes scheduling, locking and serialization, while `Window::ask` also folds inputs, builds outlines and cards, and calls `Store::leagues_held`; the external ask duration combines these. Permit a separately described diagnostic outside judged runs, or stop with the cause explicitly unresolved; keep optimization of other backend crates out of scope instead of automatically attributing their time to search.

- **Rules / Decision 7 — wording.** “Nothing opens … pristine but `cp -cR`” prohibits the hashing that decision 7 and Done when require. `shasum` must open the pristine files to read their bytes. Say that no Acquisition process opens pristine, and explicitly allow copying and hashing it.

- **Find first, final command — wording.** Searching only for `tools/` misses checks governing the new Python tool and returns several unrelated references. Running the command misses `docs-check.sh`’s decision-citation scan (`grep … crates tools …`) and its file scans, because they name bare `tools`. Search bare `tools` with surrounding context and include the sections using `governed` for citation and document-path checks. The other three Find first commands locate their stated targets.

- **Inputs, CI — wording.** The CI statuses carry tree-related output without their discovery commands. The template explicitly supplies the two `gh run list --branch main --workflow … --limit 1` commands, but neither accompanies the run IDs here. Add those commands beside the statuses.

**Not checked:** Builds, tests, browser behavior, performance, stash contents or hashes, and remote CI/issue state: this review was restricted to reading the committed tree and running read-only discovery commands. I found no invariant or dependency-edge contradiction in the proposed architecture.

**Form/prompt:** No additional obstruction.
