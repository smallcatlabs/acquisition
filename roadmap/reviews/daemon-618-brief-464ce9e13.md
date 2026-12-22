`roadmap/briefs/daemon-618.md` at `464ce9e13` — **A builder should not start from it as it stands.**

## Findings

1. **Decisions 5–7, Done when — changes what gets built.** Removing the index entry releases a facts filename that still belongs to the forgotten account, breaking C201’s protection of its history. In `acquisition-store/src/index.rs:450–472`, `facts_for` checks filename ownership against listed entries alone. Forget `u-a` named `Old#1`, then log in as `u-c` named `Old#1`. The latter gets `Old_1.db`, and `daemon/kinds.rs:739–750` binds that file before recording the profile. The existing `c201_two_accounts_never_share_a_facts_file_and_each_keeps_its_own` shows the property at stake. Every proposed acceptance test could pass with this fault. **Smallest change:** require retained facts files to remain protected against reuse by another UUID, settle how ownership survives forgetting before building, and extend that existing test through forget and subsequent login. The exclusion for renamed accounts does not cover this case.

2. **Decision 3 — changes what gets built.** The proposed failure sentence claims the account is still listed when the daemon cannot establish that, contrary to C144. `Index::save` in `acquisition-store/src/index.rs:625–641` replaces the index before syncing its directory. A failed sync returns an error after removal has become visible. `Daemon::index_apply` also collapses load and write failures into the same error. **Smallest change:** reserve “it is still listed” for a successful retention mark, give an index failure its own truthful wording with a way to check the listing, and require a test of the failed removal alongside the existing failed-mark cases.

3. **Done when, daemon — changes what gets built.** The unconditional `unknown_account` expectation contradicts the existing empty-index refusal. The natural fixture, `keyring_door` in `daemon/tests/login.rs:1368`, lists one account. Forgetting it leaves none, for which both `Daemon::known_account` and `Daemon::index_judged` return `not_logged_in`, consistent with C121’s “none known” case. **Smallest change:** require `unknown_account` with another entry remaining and `not_logged_in` after forgetting the last entry. Give the CLI’s forgotten-name case the same qualification.

4. **Decisions 6–7, Not in scope — changes what gets built.** The proposed order can start a daemon for an account the frontend already knows it cannot name on the socket. `Frontend::account` accepts an older entry without a UUID, while `Account::id` returns `Fault::NoSession` (`frontend.rs:794`). The brief puts that check in the verb after `connect`. The existing `jobs::session_account` checks the ID before connecting. **Smallest change:** require ID validation before `connect`, pin the refusal without a daemon start, and exclude forgetting pre-UUID entries until a login gives them an ID.

5. **Decision 8 — changes what gets built.** The window promises a ready command for every account even though the refusal deliberately omits rows with no unique selector. `acquisition-verbs/src/refusal.rs:549–557` uses `row.selector.as_ref()?`. An older UUID-less entry sharing its name with another entry can have no selector. **Smallest change:** say the command lists the accounts and offers a line for each it can select, retaining the existing refusal mechanism. Do not widen account matching to fulfill the sentence.

6. **Done when, verbs — changes what gets built.** File existence and unchanged intent rows do not establish preservation of facts history. A forget that empties the facts database while leaving the file present can pass these checks, and the next login records a fresh profile. **Smallest change:** seed a historical fact that login cannot regenerate and read it back after signing in again. Require a nonempty intent fixture as well.

7. **Done when, window golden — changes what gets built.** The new act introduces a machine-specific command into a fixture currently compared literally. `Frontend::command_in` embeds the store root and shell syntax, while `a_windows_login_at_each_state` normalizes the empty opening alone and asserts that the several-account opening ends with `click Sign in`. **Smallest change:** specify a stable representation of the new command in the golden, reuse the act table to check its actual shell spelling, and assert the sign-in instruction and forget instruction independently.

8. **Find first — wording.** The searches do not cover every site the decisions change. `AuthLogout` misses the raw `auth_logout` case in `acquisition-client/tests/contract.rs:1256`, its wire fixture and direct `daemon.logout(...)` calls including `daemon/tests/refresh.rs:1286`. The older-word search also finds unrelated timers, rejected tokens, derived files and mock flavour text. The wording search finds the literals, including desktop tests, but misses the window golden’s `ends_with("click Sign in")` assertion. The act search finds the test table but misses the unqualified production match. **Smallest change:** supplement the commands with
   ```
   git grep -nE 'auth_logout|\.logout\(' -- crates
   git grep -nE 'click Sign in|NoAccount::Several' -- crates
   git grep -nE 'enum Act|Act::LogIn|fn act\(' -- crates/acquisition-verbs/src/frontend.rs
   ```
   Describe the older-word search as candidates requiring classification.

9. **Done when — wording.** “Each broken once and its test seen to fail” cannot be checked from the resulting tree, and the brief does not require a commit-message record. A builder can report the experiments while leaving the reviewer no evidence in the commit. **Smallest change:** require the commit message to name each deliberate break and the test that caught it. Leave execution output in the report as the template directs.

10. **Inputs — wording.** The CI record omits the run IDs and the latest Breakers result required by `TEMPLATE.md`. The given commit-filtered command cannot find a Breakers run from an earlier push. **Smallest change:** use the template’s per-workflow discovery commands and supply the run IDs and conclusions, retaining Committer if useful.

## What I did not check

I did not verify the owner’s answer on #618 or the remote CI results. Both are outside the specified commit. I read the recorded C237 ruling as the authority for the feature. I did not build, execute tests, stage failures or run the gate, as requested.

## Form and prompt

The brief’s separation of decisions from acceptance criteria made the missing preservation cases easy to identify. The prompt’s instruction to run the read-only discovery commands resolved the broader instruction against running anything.
