`e79f668ad^..3f98279fe` — The fix-round done-when holds in part. The halt estimate uses the dispatcher’s rule, the fetch test waits for `GET /fetch` to return 200, and the permission test independently checks whether access was denied. The recovery advice still has a gap.

- **P2 · Shape 1 · `crates/acquisition-store/src/world.rs:1250`** — Startup and diagnosis still recommend deleting persisted state if a second read fails. A valid `rails.json` can return “too many open files” on both starts. Deleting it then loses every dead-grant mark without relieving descriptor exhaustion. Keep the file for an I/O failure regardless of retry count. Both callers also use `read_to_string`, so a corrupt byte such as `0xff` gets the same I/O remedy. Reading bytes first and then parsing JSON would distinguish a failed read from invalid contents.
- **P3 · Shape 10 · `crates/acquisition-cli/tests/world.rs:629`** — The CLI process test repeats the recovery wording already asserted in `crates/acquisition-daemon/src/rails.rs:1139`. Rewording “mend what kept it from being read” while preserving the remedy requires edits to both tests. Keep the wording pin in one place and have the process test check what startup adds: a failed exit and the remedy reaching stderr.

**Not verified:** Runtime behavior, test results, and the gate’s exit status. The review was read-only.

**Nitpicks:** Only the duplicated wording assertion.

**Brief, plan, and prompt:** No impediments.
