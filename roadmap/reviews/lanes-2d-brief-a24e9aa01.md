`roadmap/briefs/lanes-2d.md` at `a24e9aa01` — a builder should not start from it unchanged.

1. **Done when — changes what gets built.** “One past the highest row on disk” conflicts with the queue’s existing guarantee that ids are never reused after pruning. Evidence: `JobDb::next_id` reads `sqlite_sequence`; `next_id_never_reuses_a_pruned_id` expects 8 after pruning row 7 and reopening an empty table. Replace the criterion with “the existing sequence-derived next id, including pruned rows,” and preserve that test.

2. **Find first, producers — changes what gets built.** The supplied path pattern selects no source files, so the required producer audit returns an empty answer. Running the command for every variant returned exit 1 without hits, including `NotRecorded`, whose producers plainly exist. Replace `'crates/*/src'` with `'‌:(glob)crates/*/src/**'` (without the leading invisible character), or simply search `crates` and classify the hits.

3. **Done when, retirement grep — changes what gets built.** The permitted remainder excludes an unrelated search test that the broader word sweep explicitly excludes. Evidence: the exact grep finds `crates/acquisition-search/src/properties.rs:1171`, where `"probe"` names a synthetic property, not an earlier daemon’s row. Add the same search-crate exclusion to this command; do not require changing that test.

4. **Decision 4 — wording.** “A finished `probe` row is never loaded” is broader than the existing loader’s rule. Evidence: `JobDb::load_open` also selects finished children of open parents, regardless of kind. The first builder guess is whether this sentence requires excluding those children or whether the unknown-kind rule applies to them. State that standalone terminal rows bypass restore, while every unknown-kind row selected by `load_open` joins the unreadable class.

5. **Done when — wording.** The acceptance checks do not cover the promised removal of prose describing the probe job as current. For example, removing the quoted summary arm while retaining `job.rs`’s “daemon’s own (`probe`)” documentation would pass the retirement grep and could leave every done-when line satisfied. Require the commit message to record the classified word-sweep results, with no remaining descriptions of a current probe job or degraded route.

6. **Inputs — wording.** The CI ids and success conclusions carry output without a reproducing command, contrary to C174. Add the corresponding `gh run list` commands scoped to `cdfe15042` and each workflow, or commands inspecting the named runs.

I did not build, run tests, regenerate fixtures, execute project helpers, start a daemon, or independently verify CI and the owner’s approval; this review was limited to reading the tree and running the text searches.

The audit input’s “read at `ad3bc0d13`” caused an avoidable false start: that commit does not contain the audit file; its header identifies that commit as the tree it audited. The prompt itself caused no obstruction.
