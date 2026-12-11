# accounts-by-id: design read for #447, #479, #450

Read at HEAD `6a3c6f9cc` (main, 2026-12-10). Read only: no cargo, no daemon, no keyring, nothing under `runs/`.
While I read, the builder landed `7af715e0d` (#528: `ratelimit/limiter.rs`, `ratelimit/tests/spec.rs`, `decisions/network.md`). It touches no file cited here.
Paths are from the tree's root. Line numbers are that HEAD's.

A read-only design read (Fable) ordered for #447, #479 and #450. Its request asked for a username fallback and a move
of saved entries; section 0 found the owner had ruled that out (#496), and the rest is read against his ruling. Kept
whole for #479's brief, which cites it; #447 builds from `roadmap/briefs/keyring-id.md`, whose drafted ruling id
C216 is taken and becomes the next free one.

## 0. What changes the task before any design

**#447 is already designed, reviewed, ruled and briefed.** The shape the task asks me to design (id first, username fallback, move the old entry) is the option the owner ruled out.

- Design: `roadmap/briefs/keyring-id-design.md` (commit `46451979f`). Its one cold review: `roadmap/reviews/keyring-id-design-brief-46451979.md` (eight findings, seven of which change what is built, five of them in the delete pass).
- The owner's question: #496, closed. His words (2026-12-08): "we can disregard old saved logins--those only existing on my development computer." Read there as option 1, forget and leave: an entry under a name is **never read, moved or deleted**.
- Build brief, redrawn for that ruling: `roadmap/briefs/keyring-id.md` (commit `0b372d0f8`), written against `a60771cd`. #447's second comment says it is whole and goes straight to a builder (C176: a brief has one review, and it has had it).
- Road: `roadmap/README.md` lists `#528`, then `#447`. #479 and #450 are not on the road.

So for #447 the new brief's work is a drift check and a merge with #479 and #450, not a design. A second design brief would re-open a ruled question.

**Drift since `a60771cd` (125 commits), checked against the brief's own "Find first" commands:**

- `crates/acquisition-store/src/index.rs`: unchanged (`git diff --quiet a60771cd..HEAD` is clean).
- `crates/acquisition-daemon/src/auth.rs`, `daemon/start.rs`, `daemon/refresh.rs`, `daemon/login.rs`: changed, but in the Cloudflare and ladder paths only. No keyring, credential-store or index line moved (diff read, grepped for `keyring|credential|clear|index`).
- `crates/acquisition-daemon/src/daemon/tests/harness.rs` grew by about 520 lines (#524, #528 work). The fake keyring is still at `harness.rs:23-141`. The builder of #528 is in the daemon's tests now, so #447 starts after #528 lands, as the road already orders.
- Find-first command 1 finds every symbol the brief names. Command 2 (`\.(save|load|clear)\((service|self\.provider)`) finds all eight credential-store calls: `login.rs:352`, `login.rs:728`, `refresh.rs:181`, `refresh.rs:192`, `refresh.rs:215`, `refresh.rs:328`, `start.rs:846`, `start.rs:854`. Command 3 finds the tests to retire or turn.
- The tests the done-when names all exist: `c210_two_accounts_under_one_name_each_send_as_themselves` (`daemon/tests/login.rs:455`), `a_token_rejected_is_not_restored_after_a_restart` (`daemon/tests/bearer.rs:1073`), `a_selector_matches_a_held_keyring_name` (`crates/acquisition-store/unit/tests/index.rs:250`), `the_printed_retry_runs_after_a_rename_whose_index_write_failed` (`daemon/tests/refresh.rs:1287`).
- **The one stale thing:** the ruling id. The brief drafted "C216 then"; C216 to C220 are taken. `python3 -I tools/bothy.py list` leaves **C221** free.

## 1. The shape, per issue

### #447 (as ruled; cited so the new brief can point, not retell)

| Question the task asked | Answer under the ruling | Where |
| --- | --- | --- |
| The entry's new name | Service unchanged (`acq` / `acq-mock`, `crates/acquisition-daemon/src/provider.rs:57,68`); user is the bare id | brief decision 1; today's name is set at `auth.rs:658-663` (`entry(service, username)`) |
| Read path at start | Under the id alone. No username fallback. `load_reached` (`start.rs:813-877`) goes; `restore_sessions` (`start.rs:894`) loads by `entry.uuid` | brief decision 3 |
| When an old entry moves | Never. No move exists, so none half-fails | #496 |
| What happens to an old entry | Left in the keyring under the name. `acq auth logout` does not remove it | #496 option 1 |
| `keyring_names` | Retires, with `keyring_name`, `StoredEntry`, `keyring_reach`, and `record_login`'s `hold` (`index.rs:61,76-106,141-149,498-504`). A file holding either field reads with it ignored; the next write drops it | brief decision 5 |
| `hold_keyring_name` (`index.rs:567`) | Its order stays: an unlisted account is listed, not persisted, before its entry is saved; an unreadable index means no save | brief decision 5 |
| Logout / forget | Clears the id's entry, marks not persisted. `clear_account_entries` (`login.rs:720-742`) has one name to clear | brief table |
| A rename | Changes the index's username and nothing in the keyring. `old_name` and the old-name clears (`refresh.rs:144-166, 213-222, 590-600`) go | brief decision 4 |
| A rejected bearer's rewrite | Keeps its own rule (`persist_rejection`, `refresh.rs:307-345`): no index read, a failed save leaves the entry and warns. Only its key becomes the id | brief decision 6, review finding 1 |
| The keyring refuses the write | As today: `persist_credentials` clears the entry the save would have replaced (`refresh.rs:183-199`), the session stays in memory, keyring word `unavailable: …`, a warning | brief table |
| `Index::resolve`'s held-name match (`index.rs:658-667`) | Goes. The logout's printed retry already names the id (`login.rs:678-682`) | brief decision 7 |
| The seam | `CredentialStore::{save,load,clear}` (`daemon.rs:1437-1443`) take the id; the fakes key by it (`daemon/tests/harness.rs:23-141`, `daemon/tests/bearer.rs:638`) | brief decision 8 |

What the ruled design costs the owner, once: one `acq auth` per account per machine, and one leftover item per old login.

Platform notes, from `keyring-3.6.3` in the cargo registry (read, not run):

- Windows: the target name is `{user}.{service}` (`src/windows.rs:378`), so `<uuid>.acq`, far under `CRED_MAX_GENERIC_TARGET_NAME_LENGTH`. The secret's limit is 2560 bytes of UTF-16 (`windows.rs:224`, `CRED_MAX_CREDENTIAL_BLOB_SIZE`), that is 1280 characters. **#447 adds nothing to the secret**: the entry already carries its account's id since C210 (`auth.rs:575-578`, `daemon.rs:793-797`). Whether today's secret (id + refresh token + access token + expiry) fits is held by the Windows gate's round trip only for a short random token (`auth.rs:947-969`), not for GGG's real token lengths. Not this step's fault; worth one line in the owner's Windows first start.
- macOS: `delete_credential` finds the item before deleting (`src/macos.rs:101-107`). No rename or delete of an old item happens under the ruling, so no prompt on a renamed item arises. A new item is created by the running `acqd`, which then owns its access list.
- Linux Secret Service: attributes are service and username, any characters; the label is generated (`src/secret_service.rs:251`). Nothing to weigh.
- Case folding: Windows target names fold case, which is why the entry must say whose it is (brief decision 2). Under ids this matters only if two ids differ in case alone, which GGG's uuids do not.

### #479

**The fault is wider than the issue's two sites.** Four families print or re-resolve an account by its username:

A. **The verbs' ways** (the issue's first site). `Way` variants carrying `account` (`crates/acquisition-verbs/src/refusal.rs:59-165`): 14 of them. Their sources:
   - a fault's `username`: `refusal.rs:463, 487, 510`; `crates/acquisition-verbs/src/ways.rs:189, 208, 227, 248`;
   - the plan crate's carried string (`Missing`, `Retry`, `Shown`, `Several`, `crates/acquisition-plan/src/pricing.rs:131, 139, 155, 394`), read at `refusal.rs:592, 607, 625, 650, 666, 680, 693`. The plan crate uses it for nothing but these offers (`pricing.rs:522-524`: "the scope a refusal's offers carry"; no `{account}` in any plan-crate message), so it can carry a selector with no plan-crate change;
   - receipts and undos: `crates/acquisition-verbs/src/receipt.rs:69, 104, 140, 169, 231`; `frontend.rs:795, 828, 867, 909`; `refused.rs:57`; `saved.rs:341`.
   - Spelled by `crates/acquisition-cli/src/terminal.rs:332-545` and `crates/acquisition-mcp/src/told.rs:207-390`.
   - Already right: an ambiguous or unknown account's rows are offered by id where names are equal (`refusal.rs:529-546`), and the daemon's logout retry names the id (`crates/acquisition-daemon/src/daemon/login.rs:678-682`).
B. **A person's act** (the issue's second site): `Act::FirstRead` and `Act::ShowPolicy` (`frontend.rs:448-458, 532, 537`), made at `frontend.rs:687-689` and `frontend.rs:404-411`; `first_policy_words` (`frontend.rs:503`, called at `crates/acquisition-cli/src/plan_cmd.rs:115`).
C. **The CLI's hand-spelled lines**: `plan_cmd.rs:236, 372, 435, 522, 666, 849, 1054`; `price_cmd.rs:62, 278, 290, 1126, 1149`; `store_cmd.rs:146, 170, 248, 383, 740, 785, 1196`; `saved_cmd.rs:181`; `shop_cmd.rs:103, 131, 247`; MCP `server.rs:79, 426, 757`. Each takes `account.username()` and feeds a command or a way. #366 (third on the road) turns many of these into ways.
D. **The search's requests, not named in the issue.** Every route, `next`, offer and `--print-request` of a search answer names the account by `corpus.account_name`, the name the facts file records, else the uuid: `crates/acquisition-search/src/answer.rs:3158-3165`, `error.rs:303`, `show.rs:830`, `answer.rs:4584-4587`; printed by `crates/acquisition-cli/src/printed.rs:77, 117, 129, 252` and `search_cmd.rs:710-715, 1067`. Run back through `open_as_asked` (`search_cmd.rs:796-800`), which resolves `scope.account` at the door, so with two accounts of one name it is refused as ambiguous. This is the most printed command in the tool. The search crate reads one facts file and never the index, so it cannot know a name is shared.

And two places that re-resolve by name inside one run (no printed command, same fault):

E. `open_once` after a login: `crates/acquisition-cli/src/auth_cmd.rs:99-101` resolves the username the login's answer names (`login_ok` is a name alone, `crates/acquisition-protocol/src/protocol.rs:698`). The login that creates the second account of a name is refused here as ambiguous, and prints a note (`auth_cmd.rs:85-87`).
F. The web page's saved-search write: `crates/acquisition-cli/src/web/mod.rs:4246` passes the served account's username back as a selector. The page's refresh routes already pass the id (`web/mod.rs:3645, 3685`).

**The smallest design that ends it: one maker at the resolver, carried by `Account`.**

1. `acquisition-store`: `Index::selector(&AccountEntry) -> &str`, beside `resolve` (`index.rs:643`). It returns the username where `self.resolve(Some(username))` answers that entry, else the uuid, else (no uuid) the username. It is defined by calling the resolver, not by repeating its comparison. That also closes a small hole in the rule as hand-written today: `refusal.rs:534-538` counts rows equal under `same_name`, but `account_matches` (`index.rs:386-392`) also matches a name without its discriminator, so `Alice` beside `Alice#1` is offered as `Alice`, which is ambiguous again.
2. `acquisition-verbs`: `Account` (`frontend.rs:567-570`) gains the selector, computed where the index is in hand (`Frontend::account`, `frontend.rs:286-312`; `every_account`, `frontend.rs:246-256`). `Account::selector()` is what a command names; `Account::username()` (`frontend.rs:575`) stays what words say. `fault_ways`'s row rule (`refusal.rs:529-546`) calls the same maker.
3. Families A, B, C, F: each site that hands a username to a way, an act or a command hands the selector. `Act::FirstRead { username }` becomes two values or takes the selector, since its sentence prints only the command.
4. Family D needs a seam, and it is the step's one real design choice (section 6, question 1).
5. Family E: leave it. See section 6, question 4.

A selector is computed against the index as it stood. A later login can make a printed name ambiguous. That is the refusal that exists today, which offers each account by id. No machinery.

### #450

- `tools/tracer-rung.sh:284`: `ACTING=$(jq -r '.plan.account_name' "$offline")`. The plan document carries `account_uuid` beside it (`crates/acquisition-plan/src/lib.rs:1359-1360`).
- `tools/tracer-rung.sh:255-265`: `token_seconds` selects `.accounts[]? | select(.username == $u)`. The status row carries `uuid` (`crates/acquisition-protocol/src/protocol.rs:438-446`, filled at `crates/acquisition-daemon/src/daemon/server.rs:27-36`).
- The change is two lines: read `.plan.account_uuid` at line 284, select `.uuid == $u` at line 263. `ACTING` has no other reader (`grep -n ACTING`: lines 262, 284). The `length == 1` guard stays.
- Checks: `tools/tracer-rung.sh --mock`, then `tools/tracer-rung-breakers.sh` (`.claude/skills/mock-session/SKILL.md:66-75`). The breakers' one text drift (`tracer-rung-breakers.sh:73`) does not touch these lines.
- **The rehearsal uses the real OS keyring.** `refuse_leftovers` refuses `ACQ_NO_KEYRING` (`tools/preflight.sh:152`), the login runs in one daemon lifetime (`tracer-rung.sh:206-212`) and each cycle's daemon restores it from the keyring, service `acq-mock`. So run after #447, the rehearsal is also the first restore-by-id against a real Secret Service on the Linux workstation. One run covers both issues.

## 2. #479's spelling

**What `--account` accepts today** (`index.rs:386-392, 643-675`; help at `crates/acquisition-cli/src/cli.rs:38-50`; C51, C121): the exact username, the name without its `#discriminator` (both case aside), or the exact uuid. Never a prefix. Where nothing matches so, a name the entry holds for its keyring, whole (this last goes with #447). None given picks the sole account. So the id in full already runs; a short prefix does not and would need a new resolver rule.

| Spelling | A person reading | An agent copying | Cost |
| --- | --- | --- | --- |
| The id always | Every printed command carries 36 opaque characters; the account is no longer readable from the line | Best: exact, and survives a rename at GGG | Every golden that prints a command changes. Everyone pays for a case almost no one meets |
| A short unique prefix | Readable-ish | Fragile: a prefix that is unique today is not tomorrow | A new resolver rule against C51 ("exactly and never by prefix"). Not weighed further |
| **Username where it resolves to this account alone, else the id** | Unchanged for everyone with distinct names; an id only where a name cannot pick | Runs as printed in both cases; a copied line can go stale after a rename, as it does today | The maker and its callers. Goldens change only in the new two-of-one-name cases |
| Name in the text line, id in `argv` and `request` | Best of both on paper | Best | Two spellings of one command. C156 puts `argv` beside the line as the same words unquoted, and tests compare them. Not recommended |

Recommended: the third. It is what the issue's done-when states, what `refusal.rs:529-546` already does for an ambiguous account's rows, and it leaves every existing answer's words alone.

## 3. Shared meanings at risk

| Value | Meaning now | Meaning after | Every reader |
| --- | --- | --- | --- |
| `CredentialStore::{save,load,clear}`'s last argument (`daemon.rs:1437-1443`) | the username | the account's id (#447) | `auth.rs:658-718` (`entry`, `keyring_save`, `keyring_load`, `keyring_clear`); `OsCredentialStore` (`daemon.rs:1445-1459`); the eight calls in section 0; the fakes. In tests: `RecordingCredentialStore.entries` keyed by it (22 uses in `tests/login.rs`, 22 in `tests/refresh.rs`, 2 each in `bearer.rs` and `credentials.rs`, 1 each in `log.rs`, `sessions.rs`), `.cleared` (4 in `login.rs`, 2 in `refresh.rs`, 1 in `sessions.rs`), `.saves`' third element (9 in `login.rs`, 9 in `sessions.rs`, 2 each in `credentials.rs`, `refresh.rs`, 1 in `stress.rs`), `fail_load_under` (`refresh.rs`). Each assertion that names `"test-user"` as a key must become the id, or it passes for the wrong reason |
| `AccountEntry.keyring_names` (`index.rs:61`) | names an entry may be under | gone (#447) | `index.rs:83-104, 133-134, 143, 549, 585, 615, 664`; `start.rs:828, 852`; `daemon/tests/refresh.rs:1071, 1097, 1159, 1315, 1358`; struct literals at `crates/acquisition-verbs/tests/documents.rs:79, 311` and `crates/acquisition-store/unit/tests/index.rs:12, 378`. Not in `AccountRow` (`frontend.rs:137-150`), so no frontend document changes |
| `Index::record_login`'s `hold` (`index.rs:498-504`) | names to hold | gone (#447) | 102 call sites in 28 files, nearly all `&[]` in tests and examples. A mechanical edit across the CLI's, MCP's, verbs', search's and store's tests; the brief should say so, so the builder does it in one commit of its own |
| `AccountEntry.persisted` (`index.rs:41`), shown as `persisted` in `acq accounts --json` (`frontend.rs:146`) | a login is in the keyring | the same, under the id | `Index::persisted` (`index.rs:627`), `restore_sessions`. On a machine with an old entry it reads true while nothing stands under the id, until the next login or logout. Same as a missing entry today; the log line at `start.rs:938-941` says it |
| `Index::resolve` (`index.rs:643`) | matches a held keyring name last | does not (#447) | `Frontend::account` (`frontend.rs:299`), whose doc names the held-name match (`frontend.rs:277-281`) |
| A way's `account` (`refusal.rs:59-165`) and the plan crate's carried `account` (`pricing.rs:131, 139, 155, 394`) | the username | a selector: the username or the id (#479) | `terminal.rs:338-545`, `told.rs:215-390`, `web/mod.rs:1389-1414`, `web/page.rs:2195`; `Web::serves` (`web/mod.rs:958-962`), which compares the value whole against the served account's username or id, so a selector still matches; the `says` strings built from the same value (`refusal.rs:549-552`: "the same request as {name}") would say an id, which is right there. A reader that prints this value as the account's name in words would print an id: none found, but the builder greps `says` strings |
| A search request's `scope.account` (`answer.rs:3158-3165`) | the name the facts file records, else the uuid | depends on question 1 | `account_is` (`answer.rs:3963-3970`) already accepts the uuid, the name and the bare name, so a request naming an id binds. `scope_words` (`crates/acquisition-search/src/words.rs:313-314`) reads `ScopeOut.account.name`, a different field, and is not affected |
| A status row's `username` (`protocol.rs:442`) | unchanged | unchanged | `tracer-rung.sh:263` stops reading it (#450). Others read it as a name to show |

## 4. Tests

**Staging two accounts of one name.** The issue's "a mock world cannot stage it through a login" is about the mock provider, whose id is its name's hash. Two other ways already exist and are in use:

- In the daemon: a scripted provider whose profile answers carry chosen ids. `c210_two_accounts_under_one_name_each_send_as_themselves` (`daemon/tests/login.rs:455-610`) logs in `Twin#1` as `u-a` and as `u-b` over `Server::Script`, with `RecordingCredentialStore` as the keyring. No new harness is needed.
- In the store, verbs, CLI and MCP: a seeded index. `Index::record_login(name, other_uuid, …)` keeps both rows (`index.rs:525-553`). Used at `crates/acquisition-verbs/tests/documents.rs:251-297` (`several_to_pick_from_is_ambiguous_with_each_accounts_row`) and `crates/acquisition-verbs/tests/daemon.rs:905-911`.

**#447** (the brief's done-when, all in the daemon crate, the lowest that holds it):

- Extend `c210_two_accounts_under_one_name_each_send_as_themselves`: its restart half (`login.rs:545-608`) today **requires** the one-name case to lose an account (`returned` at `login.rs:553-556`). It is rewritten, not joined by a second test (review finding 6).
- An earlier build's world: beside `c210_an_entry_naming_no_account_restores_only_where_one_account_holds_its_name` (`login.rs:1473`), which turns to the new rule.
- Retired with a `retired X; held by Y` line each (C154): the rename-clear tests (`refresh.rs:756, 1021, 1052, 1112, 1232, 1459, 1499`; `login.rs:1707`), the store's `a_selector_matches_a_held_keyring_name`, `c144_a_stop_after_the_renames_write_leaves_the_old_name_in_reach`, `c144_a_name_leaves_only_on_its_successful_clear` (`store/unit/tests/index.rs:250, 294, 326`), `a_bare_secret_reads_as_a_refresh_token` (`auth.rs:887`).
- The real keyrings: `keyring_round_trip_survives_a_fresh_entry` (`auth.rs:947`) runs in both gates and the macOS job with a random user, so it holds nothing about ids. The owner's three first starts hold that.

**#479:**

- Store, the maker's property: for every entry of an index with two of one name, two differing in case, a bare name beside `name#1`, and an entry with no uuid, `resolve(Some(selector(e)))` is `e`. One test in `crates/acquisition-store/unit/tests/index.rs`. This is the pin; the rest are adapters.
- Verbs: `several_to_pick_from_is_ambiguous_with_each_accounts_row` already pins the ambiguous rows by id; it gains the bare-name case. One table test that makes each account-naming way for a seeded pair and resolves its `account` to the account it was made for.
- CLI: the "runs as printed with two accounts known" tests already exist and plant a second account of **another** name: `search_json.rs:223` (`rule_5_every_command_printed_runs_with_a_second_account_known`), `price_json.rs:824, 1660, 2539`, `saved_json.rs:572`, `seat_faults.rs:3958, 4624`, `store_answers.rs:276`. Planting the second account under the **same** name (or running each over both plantings) turns each into #479's "one printed command of each kind" with a small change and no new file (C153).
- MCP: `tool_refusals.rs:510` is the two-account refusal test; the same change.

**#450:** no Rust test. The mock rehearsal and the breakers script, by hand, as the issue says.

## 5. Step split, order, and what reaches the owner

Three builds, in this order:

1. **#447**, from `roadmap/briefs/keyring-id.md` as it stands, with C221 in place of the drafted id. After #528 lands (shared daemon test files). Its own cold review (C175).
2. **#450**, a small fix under its issue (C173: no brief). After #447, so one rehearsal run shows the driver picking its row by id and the daemon restoring by id from a real keyring. It changes a tool, so it takes a cold review, and its breakers run before the push.
3. **#479**, needing a short brief of its own for the search seam (question 1). Its order against #366 is a real choice: #366 turns hand-spelled lines into ways, which shrinks family C. #479 first gives #366's new ways a maker to take from; #366 first leaves #479 fewer sites. I would put #479 first: the maker is small, and every way #366 adds then starts right.

Folding the three into one step is not worth it. They share a subject and no code: #447 is the daemon and the store, #479 is the store's resolver and the frontends, #450 is a shell script.

**What reaches the owner.**

- #447: nothing new. His question is asked and answered (#496). What remains his is the three first starts (the Mac, the Windows VM, the Ubuntu VM, from the release archive), which the brief sends to #477 at the close. On each he logs in again once per account; that is his ruling's known cost.
- #450: nothing. The live run of the driver is #465, already his.
- #479: the spelling and the maker are agent-facing design, the session's (C170). One possible question, only if the brief wants to change the protocol for family E:

  > After a login, the CLI opens the new account's files by the name the daemon reports. If that login is the second account under one name, the open is refused as ambiguous and a note says so. Should the daemon's login answer also carry the account's id, so the CLI opens by id?
  > 1. **No (recommended).** The case needs a rename at GGG and both accounts in one world. The note that prints already offers each account by its id, and the next verb run by id makes the files.
  > 2. Yes: one optional field on the auth answer. It is a protocol change, which is yours, for a case no one has met.

  Recommended: do not ask. Take option 1 and say so in the build's commit.
- A scope option he could be offered, if the session judges #479 not worth its width: decline it as a "Not doing" line until a user reports it, since the refusal already recovers in one step. Scope is his class. I do not recommend raising it: the maker is small, and family D is the only costly part.

## 6. Open questions, by likelihood of mattering in real use

1. **Does #479 cover the search's requests (family D), and through what seam?** Likely to matter more than anything else here, because these are the commands printed most, and the issue's text does not name them while its done-when ("every way that names an account") includes them. Options: (a) the frontend that opened the account tells the search how to name it, one optional value on the corpus read by the three places that fill `scope.account` (`answer.rs:3158-3165`, `error.rs:303`, `show.rs:830`); callers are `search_cmd.rs:490, 509, 705`, MCP `server.rs:248`, `web/mod.rs:1145`, `crates/acquisition-window/src/window.rs:297`. (b) The search always names the uuid: no seam, but every search golden changes and every person reads ids. (c) Leave the search out and say so in the issue. I would take (a).
2. **After #447, an older build run in the same world reads the stale entry left under the name.** The owner switches builds (a release archive, a debug build, a bisect). An older `acqd` finds the old item, restores from a refresh token that may be dead, and sends one token POST that GGG rejects; the grant is marked dead and it says to log in. One wasted request at the token endpoint per such start, none repeated. The design's "Not in scope" names this for `alpha.1`; it holds for any build before #447. Worth one line in the first-start notes: remove the old items by hand once the new build has logged in.
3. **A left-behind entry outlives a logout.** After #447, `acq auth logout` clears the id's entry and not the name's. On the owner's machines a live refresh token stays in the keyring under the name until GGG lets it lapse (#496 says his was refused 14 days after its last use). Still in the keyring, so invariant 5 holds. Covered by his ruling; the same hand removal answers it.
4. **The login's own open by name (family E).** Met by exactly the login that creates a second account of one name. Answered today by a note with by-id offers. Leave it.
5. **A selector goes stale.** A printed username that was unique becomes ambiguous after a later login, or unknown after a rename. Both are today's refusals with their offers. No machinery.
6. **Real token lengths against Windows' 1280-character secret limit.** Not changed by any of the three issues; no test holds it with a real-length token. A line for the Windows first start, or an issue of its own.
7. **A username with no discriminator beside `name#n`** (`refusal.rs:534-538` against `index.rs:386-392`). Real GGG names carry a discriminator, so this is a mock-world case. The maker in section 1 fixes it without being aimed at it.

Not checked: nothing was built or run. The keyring crate was read in the cargo registry (`keyring-3.6.3`), not exercised. Platform prompt behaviour is from its source and the design's own note, not from a start.
