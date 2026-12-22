# Evidence manifest — repoe

Every input this track reads, and how it was obtained (index rule 4). Nothing here is fetched by tooling: the owner cloned three repositories beside this one on 2026-09-13 (`SURFACES.md`, the RePoE and Path of Building rows; the owner, verbatim: "Instead of doing a fetch, I can clone both repos locally" … "I have cloned both projects into directories parallel with acquisition." … "I have cloned poe1 as well."). Tooling reads the checkouts at the commits below; every script refuses to run against another commit — a pull is a new row here first, in the order `tools/game-diff.py` prints. Whole data files are never committed; extracts under `data/` cite the commit on their first line.

## The clones (`../../../<name>` from this directory, beside this repository; `ACQ_CLONES` names another directory)

| Clone | Remote | Commit | Date | Describe | Role |
| --- | --- | --- | --- | --- | --- |
| `repoe/` | `https://github.com/repoe-fork/repoe.git` | `1c72e40a99aa8c8f70e9a3526155f455d5eedd43` | 2026-08-27 | `1c72e40a` | the parser, schemas, and data history to 2025-06-07 |
| `poe1/` | `https://github.com/repoe-fork/poe1.git` | `df587d9045f97710d5cbed73b12334b671b58616` | 2026-12-04 | `df587d90` | the PoE1 export with per-patch history |
| `PathOfBuilding/` | `https://github.com/PathOfBuildingCommunity/PathOfBuilding.git` | `a41fec6c20f822a658ae5df1273e8c69d5969bac` | 2026-11-17 | `v2.68.1` | Path of Building Community |
| `awakened-poe-trade/` | `https://github.com/SnosMe/awakened-poe-trade.git` | `8a058baab5e4fff33c748e979d3bf6406ea95f6c` | 2026-11-17 | `v3.30.101-1-g8a058ba` | Awakened PoE Trade (SURFACES.md, its row), read by `search/category/scripts/` and `search/pseudo-stats/scripts/candidates.py` |

Moved for 3.30 (#276), by the owner, who pulled each clone on 2026-11-17; the rows before are `poe1@e2bd511a` (2026-09-09, game 3.29.3.3), `PathOfBuilding@16de4b82` (2026-09-08, `v2.67.2-75-g16de4b82d`) and `awakened-poe-trade@ce551eb7` (`search/prior-art/MANIFEST.md` at `40b55e79`), this file at `f01d2ba0`.

Moved within 3.30 (#281), a session checking out a commit the owner's fetch had brought (his word, 2026-12-15): `poe1` alone, from `poe1@52980e52` (2026-11-17, game 3.30.0.2.2), which gave no trade id to an entry whose strings carry markup.

`poe1/version.txt` = `3.30.0.6`; `exported-version.txt` = `3.30.0.6` (the game version last exported, the fork's own lag marker: its workflow exports only when `version.txt` differs from it; the file exists since `poe1@3e1570f5`); `schema.txt` = `962b7e0d1c00e12582e4f6ae94eac215450d03fe refs/heads/main` (the schema commit the export was generated against). Its history: 590 commits since 2025-06-07, one `Version <v>` commit when the fork's poll sees a new game version and one `Export <v>` when the export runs (README F6 measures the lag from these).

## The PoE1 export's files read (`poe1/data/`)

The byte counts in this table and the next two are as the first pass read the files (2026-09-13), not at the pin; at `poe1@df587d90` `base_items.json` is 8,318,832 and `stat_translations.json` 12,326,956.

| File | Bytes | Read by |
| --- | --- | --- |
| `stat_translations.json` | 12,631,258 | `trade-stat-map.py`, `hash-check.py`, `template-vs-translation.py`, `tools/trade-forms-table.py` (the game's forms of each trade stat, step 7e of the trade brief) — stat ids → English strings; the `trade_stats` the generator joins by text (it fetches `/api/trade/data/stats` live at each export, `stat_translations.py` line 308) |
| `mods.json` | 34,279,067 | `hash-check.py`, `mod-stat-index.py` — mod id → ordered stats with ranges, domain, generation type, weights, tags |
| `base_items.json` | 8,025,343 | `base-taxonomy.py` — base → class, tags, release state, domain; `base-defences.py` — `properties.armour`, `.evasion`, `.energy_shield`, `.ward` as `{min, max}` and `.block` |
| `item_classes.json` | 17,659 | `base-taxonomy.py` — the 103 classes, their display names and 66 categories |
| `stats.json` | 4,372,583 | by hand (README F2): locality and aliases only; no hash column |

Files scoped but not read by an extract: `mods_by_base.json` (which mods roll on which base; the design's, when it asks), `mod_types.json`, `uniques.json`, `stat_value_handlers.json`, `tags.json`, `stats_by_file.json`.

## The parser's files read (`repoe/RePoE/parser/modules/`), by hand

| File | Bytes | Read for |
| --- | --- | --- |
| `stat_translations.py` | 15,671 | the trade join: rendered text, `(Local)`/`(Maps)`/`(Legacy)`/`(Staves)` suffix rules, the per-line fallback for multi-line strings, the digits-to-`#` fallback; the live fetch of the stats endpoint |
| `stats.py` | 1,319 | what `stats.json` carries: `IsLocal`, `IsWeaponLocal`, the two alias columns — never `Hash` |

## Path of Building's files read (`PathOfBuilding/src/`)

| File | Bytes | Read by |
| --- | --- | --- |
| `Data/Mod*.lua` (23 files) | 15,340 KB | `hash-check.py` — one mod per line: id, description lines, `tradeHashes` |
| `Export/Scripts/mods.lua` | 13,385 | by hand — the recipe (lines 161–190), `hash-recipe.md` |
| `Modules/Common.lua` | 32,029 | by hand — `murmurHash2`, `intToBytes` (lines 332–371) |
| `Export/spec.lua` | 189,917 | by hand — the `Stats` table lists a `Hash` column |
| `Classes/Item.lua` | 105,512 | by hand — `BuildRaw`, `ParseRaw`, `pob-format.md` |
| `Data/TradeSiteStats.lua` | 2,762,047 | by hand — a copy of the stats endpoint at Path of Building's 2026-08-23 export, used once to confirm the site lists a renamed line twice under one id |
| `Data/QueryMods.lua` | 1,407,322 | scoped, not read by an extract (mod id → trade mod, corroboration) |

## Sibling tracks' files read

| File | Track | Read by |
| --- | --- | --- |
| `data/stats-2026-09-12.json`, `items-2026-09-12.json`, `filters-2026-09-12.json` | trade-query (`MANIFEST.md` there) | `trade-stat-map.py`, `hash-check.py`, `base-taxonomy.py` |
| `data/captures.json`, `census` (the owner's 2026-09-13 searches, from trade-query's `raw/searches/`) | pseudo-stats | `base-taxonomy.py` — the `Item Class:` clipboard line of 46 listed base types |
| `data/mod-templates.csv` | item-facts | `template-vs-translation.py` |
| `raw/spike-…db`, `raw/cpp-userstore-…db` (local), `scripts/census.py` | item-facts | `base-taxonomy.py` (the corpus's `baseType` values), `template-vs-translation.py` (imports the census's template rule to split lines by frame type) |

## The owner's site check (access method `browser`, the trade-site row of `SURFACES.md`)

| File | Captured | What |
| --- | --- | --- |
| `data/twice-numbered-verdicts.csv` | the owner, 2026-09-13, in a browser: Standard league, pc, status any; 68 searches, the URLs of `twice-numbered-urls.txt` | `found` yes/no per (stat id, trade number): whether the search returned any listing. Hand-kept; no script writes it |

The master-side file read by hand for `pob-format.md`: `acquisition-qt@946a4f51:src/item.cpp`, `Item::POBformat` (line 681).
