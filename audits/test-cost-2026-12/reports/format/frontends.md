# What a world file and a case file would have to say: the frontends' process tests

**Conclusion first.** A world file is easy here. Four fifths of the worlds in this part are already "an account, a login, a list of GGG responses with an age, then some prices and a policy", which is exactly the shape of `Seeded`'s table. A case file is harder than it looks. Only 2 of the CLI's 76 golden-writing tests are a transcript and nothing else. 65 of them add three or more Rust asserts, and 54 also run `--json` and check fields. In 84 CLI tests the world changes after the first command. So "the transcript is the test" works only if a case can say four more things: a world step between commands, a JSON field check, a "must not say" check, and a note with its rulings. With those, it covers the world/question/answer tests of the CLI and the MCP. Browser, lifecycle and grid-invariant tests stay Rust: they are a different kind of test.

## 1. Census of the worlds

Rough counts, from greps over my part's test files (`census.py`, `steps.py` and `pure.py` in the scratchpad's `inv/tools/`) and the support CSV. There are 108 world-builder helpers (~2,500 lines), and about **110–130 distinct worlds**:
- ~15 variants of the shared `Seeded` table. They are made by the table's own methods (`owner`, `home`, `two_realms`, `World::{Whole,Pc,Hardcore}` in `counted_tasks.rs`, `add_bob` via `beyond`) or by editing its responses by hand (desktop `world_with`: a 1,200-item tab and a cards tab; window `world_with`: one more item in `m1`).
- ~40 named seeders (7 in `seat_faults.rs`, 6 in `price_json.rs`, 21 in verbs `documents.rs`, plus `shop_json::seed`, `web::seed` and `tool_refusals::seed{,_two}`).
- ~60 worlds written inline in test bodies (the CLI has 95 `FactsWriter::open` calls).
- ~50 tests run over the mock's own world after a scripted login.

What they contain (examples: `seeded.rs` `alice()`, the rich shared one; `seat_faults.rs` `seed_two_leagues_at`, the typical small one; `shop_json.rs` `seed`, a 122-line near-copy of Alice with other prices):
- **Accounts.** Almost always one, `Alice#1234`, under a test-specific uuid (`u-seat`, `u-verbs`, `u-web`…). About 15 worlds have a second one (`Bob#5678`). 3 have two accounts of one name with different uuids (`seed_twin`, verbs c51), and 2 have an account that only logged in (Carol, `logged_in_alone`). Every world writes the index entry (`record_login`; 59 calls) and a `Profile` response "as a login leaves it".
- **Realms and leagues.** pc/Standard dominates. Also: Allflame, Hardcore, Settlers (listed with nothing on disk), Rehearsal, Big, Empty, Maps, Mirage, Extra1–8, xbox (~6 worlds) and poe2 (in `Seeded`). League-list responses appear in ~15 worlds.
- **Stash tabs.** Mostly PremiumStash. Also Folder with children (~10), MapStash with substashes (~10), UniqueStash and CurrencyStash. `metadata.public` is set 22 times. "Listed, never fetched" tabs appear in `Seeded` (`t3`) and ~12 tests. "Fetched, then dropped from the listing" appears in `Seeded` (`t-gone`) and `retired_parent`.
- **Characters.** ~20 worlds, 7 with equipment. There is one character with no league (`seed_held`).
- **Items.** ~95 item bodies. Six keys are pure boilerplate on every one: `id`, `name: ""`, `typeLine`, `baseType` (always equal to `typeLine`), and `x`, `y` (0 unless a grid is under test). Gear adds `rarity`/`frameTypeId`/`identified`/`ilvl: 84` (~45). The keys that carry a test's meaning are `explicitMods` (39), `stackSize` (25), `note` (12), `implicitMods` (8, one of them deliberately the string `"unreadable"`), `sockets` (4), `properties` (5), `requirements` (3) and `descrText` (2). Never set: crafted, enchant or fractured mods, or socketed items. Status is always 200.
- **Intent.** Buyout rows through `put::<Buyout>` (~35, mostly `price_json`, `shop_json`, `Seeded`). Sync policies (~25). Saved searches (`Seeded`'s one, plus `saved_json`'s `put`/`put_v1` at version 1). Many more prices are written *by the CLI itself* during a test (`acq price set`, `acq policy set`).
- **Times.** Seeded worlds use absolute instants (`EARLY = 30`, `1_000_000`, `NOW - 3600`) with a per-response `age`. Hand worlds use `harness::now()` ± offsets (70 CLI tests), and some use several instants on purpose (`at`, `at+1800`, `at+3600` in `facts_block`).
- **Ledger rows.** Three 16-field `JobRow`/`PersistedJob` literals, in CLI `persisted_queue`, MCP `persisted_queue` and verbs.
- **Logins and keyring.** The keyring is always off (`ACQ_NO_KEYRING`). Planted secrets go into logs and journals (`diagnose::seed`, the verbs `PLANTED_*` sentinels).
- **Damage** (about 60 tests): a facts file stamped newer (byte 60); a policy at version 99 (`NewerPolicy`); a refused body (an item with no id); `chmod` unreadable; a directory or dangling link where the file belongs (`FACTS_TABLE`, 9 states × 3 holders); a busy intent file; `accounts.json` with no uuid; files held open.

## 2. How worlds vary

There are three patterns:
- **(a) A fresh, small, hand-written world.** This is the majority in `seat_faults`, `price_json`, verbs `documents` and MCP `tool_refusals`. It is usually `seed_two_leagues` plus one or two extra responses.
- **(b) The shared `Seeded`, cut down.** For example `alone`, `scopes`, `unfetched` and `without_*`.
- **(c) The shared world plus one thing.** For example a currency tab, the 8-line ring, the bulk tab, the own item in `m1`, or Bob added.

Changes are almost always additive: one more tab, item, league or account, or a later fetch of the same tab, which then wins. Filters are `Seeded`'s six methods. And **in 84 CLI tests the world changes between commands**, for example `store_status_counts` (two league lists written between two `store status` runs) and `leagues_held` (four writes, one of them a newer-version policy, interleaved with 11 commands). So the format needs both **overlays** (a base plus additions and filters) and **steps** (a world fragment applied mid-case).

## 3. What is computed, not stated

- **Loops** (~25 tests): 40 UniqueStash tabs (`tabs_never_fetched_of_a_type`, MCP `forty_one_tabs`), 1,200 bulk rings (desktop), 27 orbs (`big_league`), 8 extra leagues, 8 Spirit lines, and 12 value terms (part of the question, not the world).
- **Values from constants.** `KAOM_SOCKETS` → GGG socket attrs; `life(n)` lines; `DOOM_LOOP_LIFE - 20`. The expected answers are built from the same constants (`EXPLICIT_LIFE_70`, the counted tasks' `life_90`).
- **Times relative to the test's clock** (`harness::now()`, fixed per process and passed as `ACQ_NOW`). The goldens still mask every age as `<age>`, because `Seeded` writes at epoch 30.
- **Request params derived from the endpoint** (`seeded::params`). Hand seeders write `{}`, `{"league"}` or `{"realm","league"}` inconsistently: a data file should derive them, not state them.
- **Ids minted by the product** (saved-search ids, job ids). These are masked through `placeholder` and the `job` rule.
- **No random generation.** A data file can list everything except the bulk tab (1,200 items) and the byte-level damage.

## 4. The questions and the expected answers

My estimate over the ~600 tests in this part (CLI 305, MCP 95, verbs 121, desktop 40, window 45):

| question | share | answer | a row as it stands? |
| --- | --- | --- | --- |
| `acq` text commands over a world | ~25% | `# holds` substrings, whole text (golden), exit code | yes, already (82 goldens, 243 commands, 943 facts) |
| `acq --json` / one tool call | ~25% | a few fields at JSON pointers, id lists, counts, refusal kind | yes, if a line can say `pointer = value` |
| the same ask at two doors (MCP tool = CLI `--json`, page = `POST /ask`) | ~10% | "the two documents are equal" | yes, as a pair; no value typed |
| a grid over one world (window list/fold/stats, verbs `over_the_seeded_world…`) | ~10% | an invariant between two computations | no: a property, not a row |
| process lifecycle (signals, idle exit, stalls, lock holders, updates) | ~15% | a state, a file's bytes unchanged, "nothing sent" | partly (`FACTS_TABLE` is already a table); stays Rust |
| pages and the browser | ~10% | `<main>` goldens; DOM layout, focus, reach | pages yes if labelled by URL; browser no |
| meta (normaliser, references, `no_ids`, README tour) | ~5% | — | no |

A further cross-cutting kind: about 14 golden tests run each command a text prints ("runs as printed"). That is a directive over an answer, not a value.

## 5. The CLI transcript goldens: well and badly

**Well:**
- A row reads like a terminal session: `$ acq …`, optional `--- stdin`, `# holds "…"`, both streams, then `--- exit N`.
- Facts are checked against the raw output before any masking, so a regeneration cannot drop a fact silently. A golden with no fact is refused.
- A mismatch fails with the golden's path, a unified diff, and the exact command that regenerates it.
- A missing fact names the command and the fact, and prints both streams.
- Masking is eleven named rules, checked idempotent over every committed golden (`normaliser.rs`).

**Badly:**
- **The world is not in the file.** It lives in a Rust seeder, so a reader of the golden cannot see why it says what it says.
- **Facts are written twice.** Each of the 943 is in the Rust and again in the golden.
- **Hidden inputs.** The header is generic and says nothing about offline vs daemon mode, knobs (`Transcript::knob`), cwd or placeholders, all of which shape the output.
- **JSON is barred from transcripts** by design, so its field checks stay as Rust next to the transcript, and negative checks (25 tests) have no line.
- **The note and rulings are elsewhere.** They live in the test's doc comment, and the golden's first line is the same boilerplate in every file.
- **Page goldens can't be replayed.** They label a request with a description (`GET search?<every ring, …>`), not a URL.
- **Mid-case world changes can't be expressed.**
- **Ages are always masked**, though a fixed `ACQ_NOW` and worlds written relative to it would make them exact.

## 6. One statement, two uses

Stating a world at GGG's level works for most facts **if it is stated as a log of responses, each with its age, rather than as a state**. The store is a log: a tab fetched twice, a tab fetched and then left out of a later listing, and a listed tab never fetched are all ordinary in these worlds. A mock can serve the latest response per endpoint. A test can ingest the log directly.

What GGG never returns: the index (login time, persisted flag, same-name twins); intent (prices, policy, saved searches, revisions); old-format or newer-version rows; job ledger rows; logs and journals with planted secrets; file damage (stamps, chmod, directories, links, busy and held files); and the fetch instants themselves, which the mock would have to fake.

So there are two layers:
- **Layer 1: what GGG said, and when.** Responses, plus `login` as the account's index entry and profile. The mock can serve it.
- **Layer 2: what the owner and the machine did.** `price`, `policy`, `saved`, written through the typed puts, so the world can never hold a value the planner refuses, plus a short, closed vocabulary of named damages. The mock never sees layer 2.

A login through the mock overwrites the uuid and orphans layer 2 (the warning at the top of `seeded.rs`). So a case either reads a written world or logs into the mock's own world, never both.

## 7. Proposal

**World file** (`*.world`). Header lines with a verb, then an optional JSON body running to the next header. Request params are derived from the endpoint, and `login` writes the index entry and the profile. Times are `now` or `now-<duration>`, and the runner pins `ACQ_NOW` to a constant, so ages become exact and the `age` rule can go for written worlds.

Verbs:
- **Layer 1:** `login`, `leagues`, `stashes <realm>/<league>`, `stash <realm>/<league>/<id>[/<sub>]`, `characters <realm>`, `character <realm>/<name>`, and `refused` (a body the store must refuse).
- **Layer 2:** `price <scope>/<key>`, `policy`, `saved <id>`, `damage <name>`.
- **Composition:** `use <world>` plus `Seeded`'s filters under the same names: `alone`, `scopes`, `unfetched`, `without saved|intent|league-list`.

Bodies are verbatim JSON, as GGG sent them, with no defaults, since some tests depend on what is absent.

`seed_two_leagues_at` (40 Rust lines) as a world file:
```
login Alice#1234 uuid=u-seat at=now
stashes pc/Standard at=now
{"stashes":[{"id":"a1","name":"Gear","type":"PremiumStash","index":0}]}
stash pc/Standard/a1 at=now
{"stash":{"id":"a1","name":"Gear","type":"PremiumStash","items":[
 {"id":"i-std","name":"","typeLine":"Chaos Orb","baseType":"Chaos Orb","x":0,"y":0}]}}
stashes pc/Allflame at=now
{"stashes":[{"id":"b1","name":"Gear","type":"PremiumStash","index":0}]}
stash pc/Allflame/b1 at=now
{"stash":{"id":"b1","name":"Gear","type":"PremiumStash","items":[
 {"id":"i-all","name":"","typeLine":"Chaos Orb","baseType":"Chaos Orb","x":0,"y":0}]}}
```

**Case file** (`*.case`). This is today's golden, plus a header and four line kinds:
- `# world:` — the world the case starts from;
- `# why:` — the note and its rulings, from the doc comment;
- `@ <world line>` — a step, applied before the next command;
- `# lacks "…"` — a must-not-say check;
- `$ acq --json …` followed by `# json <pointer> = <value>` — a JSON field check, with no stream recorded.

`--- stdout`, `--- stderr` and `--- exit` stay as they are. Regeneration rewrites only the stream sections and keeps every authored line.

Case 1 is `store_status_counts` (40 Rust lines plus a 16-line golden):
```
# world: seat/two-leagues
# why: store status says what its league and tab counts count
$ acq store status
# holds "league ids seen across every league fetch: 0 (never fetched: `acq leagues --account 'Alice#1234'`)"
# holds "tabs 2 (every realm and league)"
--- stdout …
@ leagues at=now
@ {"leagues":[{"id":"Standard","realm":"pc"},{"id":"Allflame","realm":"pc"}]}
@ leagues at=now
@ {"leagues":[{"id":"Standard","realm":"pc"}]}
$ acq store status
# holds "league ids seen across every league fetch: 2 (the latest fetch: 1 league, "
--- stdout …
$ acq --json store status
# json /leagues = 2
# json /league_list = "fetched"
# json /league_list_latest/count = 1
```

Case 2 is `price_text_in_a_tab_no_listing_was_received_for_is_no_residue` (100 Rust lines). Its world is `use seat/two-leagues`, then one `stashes pc/Standard` line listing a private `n1`, and `stash` lines for `n1` and the unlisted `x1`. The case:
```
$ acq --json price status
# json /counts/residue = 1
$ acq price show item/unlisted
# holds "relation none: "
# holds "effective: unresolved"
# lacks "cannot see"
# lacks "states nothing"
--- stdout …
```

**What stays Rust:** the runner, one per boundary (CLI first; MCP next, with `> tool <name> <json>` lines and the same `# json` checks); the normaliser; the 1,200-item bulk generator; byte-level damage (named in the file, done in Rust); grid invariants, lifecycle, browser and paste-through-a-shell tests; the counted tasks' `Reader` model (its 446-line `tasks` table could become data later). Parity tests need no expected values, only a list of (tool call, argv) pairs.

**Trial.** Write `Seeded::owner()` as `seeded.world`, and have `Seeded::write` and the `seeded-world` example read it; the ~60 tests over `Seeded` must pass unchanged. Then convert 10 `seat_faults` tests (one small world, text facts, a few JSON fields, steps: the best fit). The trial has failed if more than 2 of the 10 need a line kind beyond the five above, if a world needs a body default or a Rust callback, if a failure stops naming the case file and the command, or if a case plus its world is longer than the Rust test plus its golden.

## 8. What I read

**Whole:** `seeded.rs`, `seeded-world.rs`, the CLI harness's Transcript/`golden`/rules, the client harness's `isolation`/`now`, `diff.rs`, both support reports. **Sampled:** `seat_faults.rs` (seeders, 8 tests), `search_json.rs` (4 helpers and tests), `shop_json::seed`, `price_json::big_league`, `persisted_queue::row`, verbs `documents.rs` helpers, verbs `FACTS_TABLE` and the seeded places test, MCP `counted_tasks` (`World`, `Task`), `search_tools` head, `tool_refusals` seeders, desktop and window `world_with`, two `list.rs` tests, 4 goldens whole. **Counted by keyword script, not read:** every test body (shares ±10 points). **Not opened:** `web.rs`/`browser.rs` bodies, `populated`/`INVENTORY`, desktop `window.rs` tests, MCP pricing/saved bodies, most goldens.
