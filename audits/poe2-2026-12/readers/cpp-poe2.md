# cpp-poe2: what the released C++ app does for a Path of Exile 2 player

May be published (facts, counts and kinds only); no private data was read.

**Which version.** The checkout sits at `acquisition-qt@00d60586` = v0.18.12, 91 commits behind its own `origin/master`.
The current release is **v0.19.0** = `acquisition-qt@ff21bc4f`, published 2026-12-23T05:16:55Z (`gh release view v0.19.0`),
about 15 hours after v0.18.12, and it is the first release with PoE2 support. I read it from the clone's git objects
(`git show v0.19.0:<path>`), changing nothing. Paths below are at `ff21bc4f` unless `00d60586` is named.

Labels: [CODE] the source shows it; [DOC] a document, issue or release note of that repository states it;
[FIXTURE] a captured reply in its tests shows it; [MEMORY] I believe it, unverified.

## 1. Choosing PoE2, and what is listed

| Pattern (lines, case-insensitive, `src/`) | 00d60586: `grep -rn -i P src/ \| wc -l` | v0.19.0: `git grep -n -i P v0.19.0 -- src \| wc -l` |
|---|---|---|
| `poe2\|realm` | 379 | 470 |
| `poe2` | 49 | 55 |
| `realm` | 340 | 426 |

- **v0.19.0: yes.** The login window's realm box has `pc, sony, xbox, poe2` (`src/ui/logindialog.cpp:158`) [CODE]. The game is derived from the realm and stored nowhere (`src/poe/realm.h`).
- **v0.18.12: no.** The box had `pc, sony, xbox` (`00d60586:src/ui/logindialog.cpp:60`). The request code for PoE2 characters existed but nothing a user could do reached it.
- **Leagues:** no league endpoint is asked. After OAuth, the login fetches `GET /character/poe2` and offers the distinct `league` values of the characters (`logindialog.cpp:117-131`, `RequestCharacterLeagues` at 340). So a league with no character is not offered and cannot be typed, and an account with no PoE2 character in a league cannot open a session. A character made in a new league shows after a restart.
- That login request bypasses the app's rate limiter by ruling (there is no session yet). It waits 91 s after a failure, or `Retry-After` + 61 s after a 429, and the wait survives a restart (`logindialog.cpp:78-93`, 340-442).
- **Characters:** list and each character. **Stash tabs:** none. The Shop, Buyouts and Currency menus, the map/unique stash options and the price panel are hidden, and the status bar says characters only (`src/ui/mainwindow.cpp:512-532`).
- **User guide's list** (`docs/user/getting-started.md:196-208`) [DOC]: works = worn items, what is socketed in them, skill gems, search and filters, refresh. Not available = stash tabs, *what a character carries*, prices, shop, currency overview, Copy for Path of Building.

### Endpoints (`src/poe/poe_utils.cpp`; the allow table is `src/poe/realm.cpp:18-60`)

| Request | Can it carry PoE2? | Path |
|---|---|---|
| Character list | yes | `api.pathofexile.com/character/poe2` |
| One character | yes | `api.pathofexile.com/character/poe2/<name>` |
| Stash list | no, builder returns nothing, nothing is sent | would be `/stash/poe2/<league>` |
| One stash / substash | no, same | would be `/stash/poe2/<league>/<id>[/<sub>]` |
| League list `/leagues?type=main&compact=1&realm=…` | no, same | (query parameter, not a path segment) |
| Website stash index `character-window/get-stash-items` | no, same | (query parameter) |
| `/account/leagues[/<realm>]` | never called for any realm; a reply type exists, and the scope `account:leagues` is requested (`src/util/oauthmanager.cpp:64`) | issue #739 plans it |
| OAuth authorize and token, forum edit-thread | no realm in them | |

`pc` has no segment; other realms get theirs after the resource name (`poe_utils.cpp:57-69`) [CODE].

### Facts about GGG's service it records (`docs/design/network-ground-truth.md`) [DOC, stated there as observed]

- N41, N48: PoE2 has its own policies, `character-list-request-limit-poe2` (`2:10:60,5:300:300`) and `character-request-limit-poe2` (`5:10:60,30:300:300`), rule `Account`, same windows as pc, separate counters, HEAD uncounted. Seen again after launch, December 13.
- N57: the public league list asked for `realm=poe2` answers **200 with pc's leagues**, byte for byte, with no sign of it. One request.
- N60: that list answers **403** `insufficient_scope` when sent this app's OAuth token; without a token, 200 (N56).
- N50, N51: a PoE2 list entry names its league; one `class` came as `Witch3`.
- `/account/leagues/poe2` has never been asked by that project. Issue #492 records GGG's reference (read 2026-12-13) as documenting it for poe2.
- **A contradiction in that repository about PoE2 stashes.** The comment at `src/poe/realm.cpp:29-31` says GGG's documentation gives poe2 stashes. Issue #492 (read 2026-12-13) says the stash endpoints are headed "(PoE1 only)", and the user guide and v0.19.0 notes say the API has none. Nobody there has asked the endpoint.

## 2. The item reader and PoE2

Read as typed fields (`src/poe/types/`) [CODE; "PoE2 only" is the comment there, taken from GGG's reference]:

- Item: `realm` ("always poe2 if present"), `grantedSkills`, `runeMods`, `desecrated`, `mutated` (comment: Vaal Uniques in PoE2, Foulborn in PoE1). `grantedSkills` and `runeMods` were skipped in v0.18.12 and are read since v0.19.0.
- Mod flag: `desecrated`. Socket: `type` (gem, jewel, rune) and `item` (emerald, sapphire, ruby, rune, soulcore, four talisman kinds, activegem, supportgem); **both parsed, neither used** (`src/item.cpp:832-871`).
- Character: `skills` (a list of items), `passives.specialisations` (set1 to set3), `passives.quest_stats`.

Named only so as to be skipped (`src/poe/types/glaze_meta.h:83-138`, 336), marked PoE2 only:

- item: `gemSockets, sanctified, forgemarked, weaponRequirements, supportGemRequirements, tamedBeastProperties, bondedMods, gemTabs, gemBackground, gemSkill, socketedIcon`
- incubated item: `theme`; mod flags: `breach, forgemark, forgemarked`; character: `squire` (a list of items, so they do not show)
- also skipped, not marked PoE2: `iconTierText`, and the skill override's `id`

**Frame types:** 0 to 15 (`frametype.h`), none marked PoE2. The captured PoE2 items used only 0 to 5 (N52). **Item classes:** none in code; they come from game data (§3).

**PoE2 behaviour added in v0.19.0** (`git diff v0.18.12 v0.19.0 -- src/item.cpp src/itemsfromwire.cpp`) [CODE]:

- The game's `[Key|Shown]` markup is stripped from requirement names and from property and requirement values.
- Fire, Cold and Lightning Damage are separate PoE2 properties and count into elemental DPS (`item.cpp:707-711`).
- "Critical Hit Chance" and "Block chance" are filed under PoE1's names, so the Crit. and Block filters work (715-724).
- Rune lines join the tooltip and the Mods filter; lines beginning `Bonded:` stay under their own text.
- Granted skills show in the tooltip. A granted skill has no `id` and is sent twice (in the host item and as the first of `skills`, N44); it is listed once, in the host (`itemsfromwire.cpp:44-54, 129-140`).
- Charm and utility-flask effects (`utilityMods`) show in the tooltip. They are in no filter.

**An unknown field is ignored** by the shipped reader (`src/util/json_readers.cpp:43-45`); only the test suite reads strictly.
**A known field in another shape refuses the whole reply**, that is the tab or the character. Softened in v0.19.0: a null in a mod list is skipped, and the lists still sent as strings accept strings or objects (`glaze_meta.h:195-232`).
A `null` in `passives.skill_overrides` refused a whole PoE2 character until fixed on December 13 (#678).
I did not test what an unknown frame number does.

**The veiled fix** (`43d8b696`, merged `1b688128`, in v0.18.12). GGG changed `veiledMods` from strings to mod objects on December 18, listed under PoE2 1.0.0 but sent on PoE1 items too (N58). The reader expected strings, so a refresh skipped every tab or character holding a veiled item, and one skip also stops the automatic shop update. The fix reads only the object shape and takes the prefix/suffix side from `image` or the description; a cached reply in the old shape counts as never fetched, so its tab looks empty until refreshed.

## 3. Game data and filters

- Source: RePoE's fork, downloaded at run time after login, one game per session, re-checked by `version.txt` (`src/repoe/repoe.cpp:29-61`) [CODE].
  - PoE1: `https://repoe-fork.github.io`, saved in `repoe/`
  - **PoE2 (since v0.19.0): `https://repoe-fork.github.io/poe2`**, saved in `repoe/poe2/`
  - both: `item_classes`, `base_items`, `mods` (`.min.json`); translations differ: PoE1 `stat_translations` + `necropolis`, PoE2 `stat_translations/stat_descriptions`
- v0.18.12 had the PoE1 address only.
- Issue #644 [DOC]: PoE2's export went out with every translation empty (0 of 11,381), then filled (11,380) **under the same version `1.0.0.5.3`**. The app therefore treats an export that names no mods as unusable. PoE2's item classes carry no `influence_tags`, which is how PoE1 gear classes are recognised. Over four captured characters, PoE1 data left 31 items without a category and PoE2 data 0 (table in #644; I did not re-run it).
- The filter list is the same for both games (`src/filters/filterspec.cpp`, unchanged between the two tags) [CODE]:

| Filters | Depend on | For a PoE2 item |
|---|---|---|
| Category, Mods | the session's game data | PoE2's own lists |
| Total resistances and other pseudo-mods | a fixed list "following poe.trade" (`src/pseudomods.cpp:6-9`) | sums where the wording matches, e.g. resistances, Intelligence [FIXTURE golden] |
| Crit., Block, DPS, eDPS, APS, Armour, Evasion, Shield, R. Level/Str/Dex/Int, Quality, ilvl | the item's own properties | work by property name; first three mapped as in §2 |
| Sockets | count | counts gem and rune sockets alike |
| Links, Colors, Linked | PoE1 socket colours | a socket without colour is skipped, so 0 links and no colours |
| Map Tier, Influenced, Synthesized, Guardian, Wickerman, Alt. art, Split | PoE1 ideas | shown, and expected to find little or nothing [inference] |

There is no filter for rune, socket kind, Spirit, granted skill, desecrated, sanctified or charm effect.

## 4. Pricing and the shop

- One currency table, commented as Path of Exile 1's: 42 rows, 16 offered for a price, 3 retired, the rest read from notes only (`src/currency.cpp:53-101`; `src/currency.h:67-76`) [CODE]. **No PoE2 table and no name marked PoE2.** Names both games share (chaos, exalted, divine, vaal, regal, annul… [MEMORY]) would be read, with PoE1's ranking. #644 says PoE2's currencies "are still not known".
- A PoE2 session has no price entry, no Shop menu, and automatic posting returns early (`src/shop.cpp:505-509`).
- Tab-name prices have nothing to act on without tabs. An item's own note is still parsed with the PoE1 words whatever the realm (`src/item.cpp:333-339`); no captured PoE2 item carries `note`.
- Ruled in #492: shop and pricing wait until GGG serves PoE2 stashes.

## 5. History and demand

| When | What |
|---|---|
| 2025-05 v0.13.0 | release notes: GGG's PoE2 API support is partial; not supported |
| 2025-10 v0.14.0, 2025-12 v0.14.2, 2026-06 v0.16.1, 2026-09 v0.18.6 | wire types follow PoE2 API changes; "still doesn't support PoE2" (v0.14.2) |
| 2026-09-02 | ledger N41 to N45: first PoE2 character observations |
| 2026-11-26 | owner's ruling on #303: will support PoE2 |
| 2026-12-13 | replies captured after launch (#640) |
| 2026-12-22 v0.18.12 | "groundwork… nothing to use yet" |
| **2026-12-23 (UTC) v0.19.0** | **first usable PoE2: characters only** |

(`git log v0.19.0 -i -E --grep='poe ?2|path of exile 2'`, `git tag --contains`, `gh release view`.)

**What users asked for: almost nothing on record.** `gh issue list -R smallcatlabs/acquisition-qt --search poe2 --state all --limit 50` returned 20 issues, 18 of them the maintainer's own (many filed by Claude at their request) and 2 by users, whose titles are not about PoE2. A literal match over titles and bodies of all 310 issues gave 21, **all by the maintainer**. Over comments by others it gave **one**: one person on #26, 2024-12-28, asking whether the app will work for PoE2. In 7 discussions, only the maintainer's own posts mention it. On #122 they wrote that they lack feedback on what people want first. No feedback on v0.19.0 yet; it was hours old.

v0.19.0's notes ask for reports on uniques, jewels and high-level gear. #748 lists what no capture holds: `squire`, `sanctified`, `tamedBeastProperties`, jewel sockets, a socket's `item`, a veiled or desecrated PoE2 item.

## 6. Tests and fixtures

Real captured replies with character names replaced (`tests/fixtures/scenes/README.md`). Command: `python3 -I fixture_keys.py v0.19.0`, output in `fixture_keys.txt`. The five JSON scenes are in both versions.

| `tests/fixtures/scenes/` | Bytes | Items | Level |
|---|---|---|---|
| `poe2-character-level-one.json` | 3,193 | 2 | 1 |
| `poe2-character-granted-skill.json` | 24,352 | 13 | 4 |
| `poe2-character-null-override.json` | 54,989 | 26 | 26 |
| `poe2-character-supported-granted-skill.json` | 74,088 | 34 | 33 |
| `poe2-characters-two-leagues.json` (list of 8) | 1,886 | 0 | |

v0.19.0 adds `tests/fixtures/poe2-repoe/` (game-data excerpt: 31,325 + 9,150 + 53,216 + 35,378 bytes) and `tests/fixtures/poe2-golden/` (expected results). No PoE2 stash fixture and no standalone item fixture exist.

**No capture is above level 33, and all four `jewels` lists are empty.** In the full capture of 8 characters and 159 items, one item was unique (N52); none is unique in the fixtures.

Character keys (all four): `id name realm class league level experience equipment skills jewels passives metadata`. No `inventory`.

Item keys on every item of all four: `baseType frameType frameTypeId h icon identified ilvl league name properties realm typeLine verified w`. Further keys, socketed items included:

- level-one: `descrText id inventoryId rarity x y`
- granted-skill: those, and `explicitMods gemBackground gemSkill gemSockets gemTabs grantedSkills implicitMods requirements secDescrText socketedItems sockets support weaponRequirements`
- null-override: granted-skill's without `weaponRequirements`, and `bondedMods forgemarked fractured iconTierText maxStackSize runeMods socket socketedIcon stackSize supportGemRequirements utilityMods`
- supported-granted-skill: null-override's without `forgemarked fractured`

Sockets are only `{group, type}`, with type `gem` or `rune` [FIXTURE]. The captures predate GGG's change of December 18.

## What I did not check

- The app was not run or built; behaviour is from source, its golden files and its documents.
- GGG's documentation and service, and RePoE's site: not opened. What they say is as that repository records it.
- The older upstream repository (`xyzz/acquisition`), forum threads and Discord, so demand there is unknown.
- How each "PoE1 idea" filter behaves on a PoE2 item (marked inference).
- **Network use beyond the letter of the rules:** the brief allowed `gh issue list` on this repository. I also read issue bodies, comments, release notes, the pull request list and discussions there with `gh`. All read-only; nothing was changed.
