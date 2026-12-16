`8c270f495^..391dba4de` — the second fix round’s done-when does not fully hold. All five reported examples have fixes and regression tests, but two printed commands still fail the replay rule.

**Findings**

1. **P1 · Shapes 6 and 7 · [plan_cmd.rs:466](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/plan_cmd.rs:466).** When the current index lacks the persisted plan’s UUID, `file_account` uses that UUID as a client selector without checking what it selects. Render a saved plan for `u-a` with a “league list was never fetched” note in a world whose only account is `u-a#1` with UUID `u-b`. The printed `acq leagues --account u-a` selects **B** and fetches into B’s store. Unlike apply, that command receives no plan against which to check identity. Emit account-specific commands only when the index establishes the intended identity, and keep an unreadable index distinguishable from an absent entry. The wrong-account fetch requires a contrived name/ID collision and a plan from another world.
2. **P3 · Shape 6 · [shop_cmd.rs:68](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/shop_cmd.rs:68).** The one-page command can change a valid client-supplied template argument. With a file named `-shop`, `acq shop render --template=-shop` reads it, but the replay prints `--template -shop`, which clap parses as an option where the template value was required. On Unix, `to_string_lossy()` also replaces invalid UTF-8 bytes in a path the original render opened successfully. Preserve the path as a single unambiguous option argument and offer a replay only when it can name the same file. Both cases require unusual filenames.
3. **P3 · Shape 10 · [documents.rs:419](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-verbs/tests/documents.rs:419).** The verbs test splits the printed line at its first `acq `, which can occur inside the store path. With `TMPDIR='/tmp/acq work'`, a correctly quoted command fails this assertion before the test reaches the account selector. The CLI replay now checks the world by observing which intent file was created. Leave that property there and extract the final policy command independently of the path for the verbs table’s account check. This affects test environments only.

**Cases the brief accepts**

- Search-generated requests and the page’s search-derived tabs pointer can carry an ambiguous name until the second step.
- A world-scoped saved-search listing repeats the typed selector. Ambiguous replay requires an account choice.
- The post-login open uses the upstream username and can report ambiguity after another login under that name.
- An unselectable index row remains visible without a retry. A later login can invalidate a selector that was unique when printed.

**Not verified** — builds, test outcomes, gate status, and CI results. The review was read-only.

**Nitpicks** — findings 2 and 3. Finding 1 also needs unusual input, but replay can fetch into the wrong account.

**Brief feedback** — specify what a saved plan may offer when its account is absent from the current world, including commands in league notes as well as apply.
