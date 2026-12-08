`d0681227` — The second fix round meets its source-level done-when. Both accepted findings have regression assertions, and the commit names the three declined findings and gives a reason for each.

- **P3 · [cli.rs:1038](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/cli.rs:1038) · shape 1.** The stop help says each session array is empty in its “else” case, but `acq daemon stop --json` with no daemon listening returns `{"stopped":false,"running":false}` and omits both keys. A reader using the help as a schema could therefore reject a valid response. Scope the two-array guarantee to `stopped: true` in the help and generated reference.
- **P3 · [run.rs:869](/home/tom/src/github.com/smallcatlabs/acquisition/crates/acquisition-cli/src/run.rs:869) · shape 11.** The new comment says the key stands “as it always has,” although the parent commit omitted it on precisely this path. The current rule is enough: an acknowledged stop keeps `sessions_ended` for compatibility, and the array is empty when exit is unconfirmed. Remove the historical claim.

**Not verified** — Runtime behavior, test results, and gate status. The requested review was read-only.

**Nitpicks** — Both findings concern wording. The first matters to consumers deriving their parser from the CLI reference.

**Brief and prompt** — The fix-round instructions made clear that an explicitly declined finding counts as answered. No change needed.
