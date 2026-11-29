`roadmap/briefs/desktop-window-g2.md` at `97f7e89b` — a builder needs the read-only contract clarified before building it as written.

- **Decisions 5 / Not in scope — changes what gets built.** “Every file of the world byte for byte” promises more than the prescribed store opener guarantees. `Store::open_read_only` documents that SQLite may create `-wal` and `-shm` files (`crates/acquisition-store/src/lib.rs:1393`). The first guess is whether sidecars count or storage behavior must change. Narrow the requirement to unchanged persistent contents, no creation or migration of database files, and explicitly permitted SQLite sidecars; exclude storage redesign and the general facts-door work tracked by #212.

- **Decision 5 / Done when — changes what gets built.** Reading and comparing bytes does not establish that the returned handles are read-only. On an already current, initialized world, writable openers can read without changing persistent contents; `Account::open` returns writable `Store` and `Annotations` handles (`frontend.rs:486`). Add a boundary assertion that writes through both returned handles fail, and require missing or incompatible files to be refused without creation or migration.

- **Done when — changes what gets built.** Every listed criterion can pass while the browser client remains in the CLI, leaving one of the goal’s three moves undone. The criteria check the listener definitions, tests, goldens, breakers and read-only door, but never require Decision 4’s relocation. Add a criterion requiring the reusable CDP/page and browser-launch code to reside in the shared harness, with CLI tests importing it and form-specific helpers remaining local.

- **Find first, edge-rule command — wording.** The search omits the existing helper that directly implements “links no workspace crate.” Running the supplied `grep` finds `forbid`, `only_self` and `allow`, but misses `no_member`, defined at `tools/arch-check.sh:435` and already used for the transport crate. Add `no_member ` to the pattern so the builder finds and reuses that shape.

- **Inputs / Done when, CI — wording.** The brief carries CI results without retrieval commands and requires a post-push action without specifying evidence recoverable from the commit. Inputs names two successful runs, whereas `TEMPLATE.md` requires their lookup commands; “both CI gates … are read” records neither the checked revision nor the conclusions. Add the lookup commands beside the inputs, and put the post-push check in Rules/Report with the run IDs, head revision and conclusions.

I did not build or execute tests, gates, breakers or applications, as instructed. I did not independently verify GitHub issues or CI results because this review was confined to the committed tree. All supplied read-only “Find first” commands were run.

The brief’s form caused no additional difficulty beyond the findings above. The prompt caused none.
