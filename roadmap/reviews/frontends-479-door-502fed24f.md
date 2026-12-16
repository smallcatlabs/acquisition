`502fed24f` meets the brief’s source and test-layout criteria, but the account check can still return another account’s inventory when the persisted index and facts disagree.

**Findings**

- **P1 — `crates/acquisition-search/src/answer.rs:3359`.** Removing the account check also removed the refusal for a request explicitly naming A’s UUID when the opened corpus records B’s UUID. For a concrete case, put B’s valid facts database at A’s indexed path, then run `--account A search --request` with A’s UUID in the request, an explicit realm held by B, and no continuation basis. `Account::admits` accepts A against the index, and the corpus reader takes B’s items and joins them with A’s intent. This takes inconsistent **persisted input**, such as a hand-copied database. The client request itself is valid. Keep name resolution at the door, but require the facts identity used for the answer to equal the selected UUID. A rename must still pass.
- **P3 — `crates/acquisition-cli/tests/seat_faults.rs:5089`, shape 10.** The CLI, web (`tests/web.rs:6606`) and verbs (`tests/documents.rs:802`) all assert the phrase “bound to account … and the store selected is …”. A wording-only edit therefore breaks three tests even if the refusal kind, account identities and adapter behavior remain correct. Keep the wording assertion in verbs. The CLI exit status and kind, and the web status and kind after name reassignment, pin what each adapter adds. Only maintainers meet this case.

**Cases the brief accepts**

- A shared name passes when the selected account is among its index matches. The explicit selection resolves the ambiguity.
- Outgoing requests still use the facts name. After a rename or with same-name accounts, a printed request can still require an explicit account selection or correction in the follow-up step.
- MCP selects by the incoming request’s account. Desktop and places-page searches supply no independent client account to compare. The brief leaves matching precedence and `--rebind` outside this step.

**Execution:** Gate, seeded search runs and CI **not verified** under the read-only review instruction.

**Nitpicks:** The repeated wording assertion is a nitpick. The swapped-database case is rare, but returning another account’s inventory makes it substantive.

**Brief:** State separately how the index identifies the account named by a request and how the opened facts establish which account’s inventory will answer it.
