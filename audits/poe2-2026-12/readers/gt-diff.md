# gt-diff: the two repositories' ground-truth files compared

Everything here may be published (claims, counts, kinds; no character name, item id or body).

Read at: ours = `acquisition-poe2` `99f139264`. C++ = `acquisition-qt`, whose
checkout is at `00d60586` (2026-12-21) but **91 commits behind its own local
`origin/master`, `ff21bc4f` (2026-12-22)**. Five of those commits change the two
files. I read both states and fetched nothing. "co" = line in the checkout,
"om" = line in `origin/master` (saved here as `qt-network-origin.md`,
`qt-trade-origin.md`). Paths below are `docs/design/…` unless said.

## 0. Two premises that do not hold

- **"The C++ file is a copy of ours" is not the C++ repository's rule.** Its
  header (co 24-29) and its ADR 0003, amended in `dff58224` (2026-12-02), record
  a ruling of the maintainer of 2026-12-02: that ledger is kept there, claims are
  written there, and neither is a copy of the other. Ours says the opposite in
  `AGENTS.md:199` and `.claude/skills/live-run/SKILL.md:288-289` ("`acquisition-qt`
  takes copies, never the reverse"); that sentence dates from `e7b813b89`,
  2026-10-12 (`git log -S'takes copies, never the reverse' -- AGENTS.md`), before
  the ruling. I found no record of the ruling in our tree's AGENTS.md.
- **The numbers did not drift by renumbering.** N1-N46 and T1-T34 have the same
  numbers on both sides. Both files then went on counting from the same point, so
  N47-N60 and T35 mean different things on each side.

## 1. The network map

Counts, `grep -cE '^\*\*N[0-9]+\.' <file>`: **ours 62; C++ 58 in the checkout, 60 on
`origin/master`**. Comparison: `python3 -I claims.py` (output `claims-out.txt`; whitespace ignored).

Last identical: both files have sha1 `924e350b…` at ours `6203e984d` = C++
`fb841623` (2026-09-08, N46 and T25-T34). First own claim after that: ours
`94f711c5b` 2026-10-12 (N47); C++ `d678a109` 2026-12-13 (N47).

| Class | C++ numbers (checkout) |
|---|---|
| (a) same number, word for word | 1, 4-8, 10-12, 14-17, 19, 22-30, 33-35, 40, 45 (28) |
| (a) same claim, only pointers or "daemon/spike" wording differ | 2, 32, 37, 38, 39, 46 (6) |
| (c) text differs, about what the C++ client does, no new fact about GGG | 3, 9, 18, 20, 21 (5) |
| (c) ours fuller | 13, 31 (2) |
| (c) C++ fuller about GGG | 36, 41, 42, 43, 44 (5) |
| (d) absent from ours | 47-58 (12) |
| (b) same claim, another number here | none in the checkout; on `origin/master` C++ **N59 = our N62** |

Notes on (c):
- 3: C++ now says nothing in its source looks for 1015; ours still says it does (ours is stale about the client).
- 9, 18, 20, 21: C++ describes its present client (policy changes adopted, HEAD exclusive at the gate, degraded HEAD fails cleanly, bearer scoping tested). Ours keeps the July 2026 description. Ours N18 adds C222.
- 13, 31: ours adds that real traffic refutes the round-up reading (N62). `origin/master` has since added the same (om N13, N31), and also amended N12 (1-minute bucket measured) and N15.
- Open questions: C++ Q4 is resolved for pacing on `origin/master` (om 1403); ours still has it open. Ours Q7 has a tail about Cloudflare's documented shapes that C++ lacks. Q5 has the 11,616-request data point in ours and, on `origin/master`, there too.

`origin/master` total: (d) is then 47-58 and 60 (13), (b) is 59.

Commits that added each C++-only claim:

| Claim | Commit | Date | Subject |
|---|---|---|---|
| N47-N55, and the "Seen again after the launch" paragraphs in N41-N44 | `d678a109` | 2026-12-13 | docs: the network ledger says what the Path of Exile 2 characters showed after the launch (#640) |
| N56 | `9dc9046e` | 2026-12-14 | …the login's league list is rate limited by address (#642) |
| N57 | `19eeaf76` | 2026-12-14 | …the login's league list answers poe2 with pc's leagues (#642) |
| N58, and N36's pointer to it | `43d8b696` | 2026-12-21 | fix: a tab or character with a veiled mod is read again |
| N59 (om) | `afade95a` | 2026-12-22 | fix(ratelimit): wait out a full limit from the last reply |
| N60 (om) | `5ad78888` | 2026-12-22 | fix: ask for the league list without the login's token (#737) |

Our claims absent from the C++ file: **N47-N61 (15)**; N62 too in the checkout (16).
What ours are, with the commit that added each:

| Ours | About | Commit, date |
|---|---|---|
| N47 | a map or unique substash has no user-given name | `94f711c5b` 2026-10-12 |
| N48, N49 | Cloudflare's documented 1015 and rule-block shapes | `76be73d6f` 2026-10-22 |
| N50 | a substash body names its own id and its parent's | `79d57ccf4` 2026-10-26 |
| N51 | a league object carries its start | `829405db3` 2026-11-04 |
| N52 | the Rust daemon's one TLS stack | `4d3ab4a41` 2026-11-09 |
| N53-N59 | 3.30: `wickerman`; two `frameTypeId`s; `doubleCorrupted`; `unidentifiedTier`; Atlas Drops; mod markup; a migrated tab keeps its id | `b325f812b` 2026-11-17 |
| N60 | a run of 400s, error code 2, counted | `0d3d73d2e` 2026-11-18 |
| N61 | an anonymous session per request that sends none | `27fbdadfe` 2026-11-28 |
| N62 | a hit counts from its bucket's start (C++ N59, om) | `d8944e0a0` 2026-12-08 |

## 2. What the C++ file knows and ours does not

"One run" = its capture of 2026-12-13 (replies dated 01:44:50-01:45:07 GMT, December
14): one account, 8 PoE2 characters, 159 items, 11 exchanges, all 2xx. Tag there: `OBS — Confirmed for this run`.

### Fuller text under a shared number (c)

| Claim | Fact | Evidence quoted | Source | co line | Game |
|---|---|---|---|---|---|
| N36 | Since 2026-12-18 the volatile identifier of a veiled mod is its `image` field | points to N58 | OBSERVED + DOC | 712 | both by DOC; seen on PoE1 |
| N41 | After the launch: same two `-poe2` policies, limits, Account rules; both HEADs 204 and uncounted | see N48 | OBS | 847 | PoE2 |
| N42 | After the launch: 8 entries, all `realm: "poe2"`; `current` only on one, no `deleted`/`expired`. The pc list was not asked | "eight entries" | OBS | 874 | PoE2 |
| N43 | After the launch: body still `equipment`, `skills`, `jewels`, no `inventory`; 33 skill entries with ids (32 `SkillSlots`, 1 `DefaultAttackSkills`), 27 supports with ids. The version changed (N49) | "All 159 items" | OBS | 902 | PoE2 |
| N44 | After the launch: a granted skill's copy at `skills[0]` now has three more keys, each null; in September the two copies were identical. 12 of 159 items have no id, all of this kind; socketed runes have one | "`x`, `y` and `inventoryId`, each `null`" | OBS | 941 | PoE2 |

Our N43 ("`metadata.version` `4.5.4f`") and N44 ("deep-equal", "no `inventoryId`") are correct for September and out of date for the launched game, on that one account's evidence.

### Absent from ours (d)

| Claim | Fact | Evidence quoted | Source | co / om line | Game |
|---|---|---|---|---|---|
| N47 | PoE2 launched a few days before December 13; the API did not change with it and gained no endpoint. (GGG's later changelog, updated December 18, did change it: N54, N58) | his statement of 2026-12-13 | TOM, Provisional | 992 / 999 | PoE2 |
| N48 | Both PoE2 character endpoints answer the C++ app's own client under N41's policies | HEAD 204 `0:10:0,0:300:0`; list `2:10:60,5:300:300`; character `5:10:60,30:300:300`; no 429 | OBS | 1028 / 1035 | PoE2 |
| N49 | A PoE2 character reports `metadata.version` `1.0.0` | "On all eight" | OBS | 1047 / 1054 | PoE2 |
| N50 | Each PoE2 list entry names its character's league, so the list yields the leagues the account plays in, and no others | `Early Access` on 6, `Conquerors of Wraeclast` on 2 | OBS | 1050 / 1057 | PoE2 |
| N51 | `class` can carry a digit; its meaning is unknown | `class: "Witch3"`, level 26 | OBS; DOC says only "string" | 1067 / 1074 | PoE2 |
| N52 | Which keys a PoE2 item has. 14 on all: `realm verified w h icon league name typeLine baseType ilvl identified properties frameType frameTypeId`. 13 on none of the C++ repository's 384 PoE1 test items: `realm gemTabs gemSkill gemSockets socketedIcon supportGemRequirements gemBackground iconTierText weaponRequirements runeMods bondedMods grantedSkills forgemarked`. Mod lines in `explicitMods`/`implicitMods` are objects; `runeMods`, `bondedMods`, `utilityMods`, `flavourText` are strings | `gemSockets` always `["W","W"]`; `runeMods` on 6 | OBS | 1076 / 1083 | PoE2 |
| N53 | A PoE2 socket has only `group` and `type`; no `attr`, `sColour` or `item` | 88 sockets on 47 items: 82 `gem`, 6 `rune`; `[{"group":0,"type":"rune"}]` | OBS | 1122 / 1129 | PoE2 |
| N54 | `forgemarked` is an item key and a mod-line flag; its meaning is unknown | 3 items, each also `fractured`: `{"fractured": true, "forgemarked": true}` | OBS; DOC lists it since December 18, "PoE2 only" | 1138 / 1145 | PoE2 |
| N55 | A `passives.skill_overrides` value can be `null`; a present one has an undocumented `id` | 31 overrides, 1 null; `generic_attribute_strength` | OBS; DOC differs | 1160 / 1167 | PoE2 |
| N56 | `GET api.pathofexile.com/leagues` needs no login and is limited per address, not per account | 200; `ladder-view`, `Ip`, `5:5:10,10:10:30,15:10:300`; 16 leagues | OBS, one `curl`, 2026-12-14 | 1182 / 1189 | PoE1 (asked for `pc`) |
| N57 | Asked for `realm=poe2`, that list answers 200 with pc's leagues and no sign of it | same 2,640 bytes and SHA-256 as pc's | OBS, one `curl`, 2026-12-14 | 1266 / 1273 | PoE2 |
| N58 | `veiledMods` is a list of objects, on PoE1 items too; it was a list of strings | `[{"description":"Veiled Suffix","image":"Suffix02","flags":{"veiled":true}}]`; same ring `["Suffix05"]` on December 1 | OBSERVED, one mod; DOC, changelog "PoE2 - 1.0.0", updated 2026-12-18 | 1307 / 1314 | both by DOC, seen on PoE1 only |
| N60 (om) | That league list refuses the C++ app's own login token; without a token it answers | 403 `insufficient_scope`; 4 requests, December 23 UTC | OBS, High | — / 1369 | PoE1 (`pc`, `sony`) |

N59 (om 1335) is our N62 restated, but adds three things ours lacks: 11 full 300 s
windows of December 12-13 waited out without bucket padding and no 429 (runs of
the Rust daemon); no 60 s window has been seen full; the PoE2, legacy-website and
token windows are not measured.

Limits the C++ file states itself: `/account/leagues/poe2` has not been asked
there (co 1304). Our `RUN-LEDGER.md` has no row for it either: its poe2 rows are the four
of 2026-09-02, all `/character/poe2…`.

**What this means for our tree today.** `git grep veiledMods`: our tests write veiled
mods as strings only (`crates/acquisition-search/tests/acceptance.rs:104`,
`derive.rs:348,619`, `panel.rs:121`; `crates/acquisition-store/unit/tests/lib.rs:748`).
I did not test what our code does with an object.

## 3. The trade files

Counts, `grep -cE '^\*\*T[0-9]+\.'`: **ours 53; C++ 35 in both states**.

- (a) T1-T34 same number, same claim: 29 word for word; T6, T9, T13, T33 differ in pointers only.
- (c) T16, C++ co 480: adds only what its own currency table does with `exal`. No GGG fact.
- (d) **T35 is a different claim on each side.** C++ T35 (co 376; `867fe70e`, 2026-11-27): a vestigial
  item's implicit line carries a `vestigial` flag, and the trade site counts the line as an implicit
  stat and in the pseudo totals. Evidence: 20 items read, 18 of 24 implicit lines with
  `"flags": {"vestigial": true}`, 0 of 105 explicit; Item Rarity searches agree. SITE,
  Confirmed for those. PoE1 (Covens, Standard). Read through the site's public search API,
  which our C79 governs: check that before citing it as ours.
- Ours, absent there: our T35 (a minimum above the maximum finds nothing) and T36-T53, 19 claims,
  the item-search sittings of 2026-11-11 to 2026-12-02.
- Q7 is open in ours and answered on `origin/master` (om 813, `899bf7f9`, 2026-12-22): a forum price
  lists an item the game marked `~skip`. One item, September 9, SITE — Provisional. The
  evidence is a file in **our** tree, `crates/acquisition-plan/reference/site-listings-2026-09-09.json`
  (one line of it holds `~skip`, by `grep -c`; I read no more). PoE1.

## 4. Facts in the C++ repository's other records

None of these is in either of our ground-truth files (keyword greps of both). The last column
says whether another file of ours shows the keyword, not that it states the fact.

| Fact | Source | Game | Elsewhere in ours |
|---|---|---|---|
| GGG's docs ask API clients for the User-Agent form `OAuth {clientId}/{version} (contact: {contact})` | `76dcf384`; `docs/cleanup/findings.md` F75 | both | yes, `mockggg.rs`, `provider.rs` |
| The legacy stash index uses one policy name with two shapes: `Ip` only when the session is not valid, `Account,Ip` when it is | findings F65; `docs/design/network-redesign.md` near om 496 | PoE1 | policy name only, `pacing/tests/model/world.rs` |
| That index's whole reply also carries the first tab's items; 48 tabs, tab ids 64 characters long, map and unique tabs present, no folder in this account's list | `a932a959`, `80ff187a`; `tests/fixtures/scenes/README.md` | PoE1 | no |
| Folders: a tab in one carries `folder` = the folder's id; indexes are global, the children's directly after the folder's; no folder inside a folder; never `folder` and `parent` together | `docs/design/folder-tree.md`, Evidence E1-E5 (2026-11-11) | PoE1 | partly, code docs |
| A folder's tabs come only in the stash list; a folder's own reply had no `children` and no items; map and unique children come only in the parent's own reply | findings F49 (live, July 2026) | PoE1 | not checked |
| A stash id is 10 hex digits, a character id 64 | findings F66, `58a238e1` | PoE1 | N42 has the 64 |
| Item ids persist: 1170 of 1171 matched after 14 months | `docs/design/legacy-buyout-import.md`, "Simplifying assumptions" | PoE1 | no |
| Forum: a refused post returns the edit form with the message in a plain list ("Rate limiting active. You must wait 30 seconds."); "Permission Denied" is a logged-in account at another's thread; "Login Required" is a dead session | `045f0dd1`; `tests/fixtures/forum/` (captured 2026-11-27) | PoE1 | N22 has the wait only |
| `PassiveNode.skill` is documented as a uint and sent as a string; `connections[].to` is documented as a uint | `2887456c` | both by DOC | not checked |
| The reference spells the key `specialisations`; it changed several rows with no changelog entry (`mutated`, `colour`, `incubatedItem` deprecated, and others) | `0ff5e555`, `bc5b5c32` | both | no |
| 3.30 changelog also added: `variants` on the atlas tree, three `PassiveNode` keys, `ItemMod` flag `rareonly` | `0ff5e555` | PoE1 (3.30) | not checked |
| Stat requirements arrive as both `Int` and `Intelligence`; catalyst quality as `Quality (<kind>)` | `49312861` | PoE1 | not checked |
| Heist gear's requirement is a pattern with values: `Level {0} in {1}`, `displayMode` 3 | `b9688b96` | PoE1 | not checked |
| A requirement a mod changed has value type 1 | `d47391f2` | PoE1 | not checked |
| One mod line can be flagged both `crafted` and `fractured` | `490cb263`, `1f03ffa9` | PoE1 | not checked |
| A crucible node that gives a support gem has `"stats": []`, its line only in `crucibleMods` | `2ef63305` | PoE1 | not checked |
| Every captured beast has a `Genus` property | `126504c4` | PoE1 | `search/category/` |
| A `runeMods` line beginning "Bonded:" works for one class only | `b9b1a4ef` | PoE2 | no |
| Both games send `utilityMods` | `0cae4665` | both | keyword, PoE1 |
| "Path of Exile does not give applications Path of Exile 2 stashes yet" | `docs/user/getting-started.md` om 199 | PoE2 | see below |

- **The last row is not an observation.** A comment in the C++ source, `src/poe/realm.cpp` (om, note
  (b)), says nobody has asked and that GGG's documentation says `poe2` has stashes. The user guide
  and that comment do not say the same thing. The lead should treat PoE2 stashes as unasked.
- **GGG's changelog of December 18, 2026.** The C++ written records state only the `veiledMods` and
  `forgemarked` parts. `43d8b696` says the other new fields are "named as skipped", without listing
  them; `src/poe/types/glaze_meta.h` has `squire` and `theme` as "PoE2 only". No written record there
  mentions Endgame Castles or quest passives in `hashes` (grep of `docs/` for `castles|squire`).
- `RELEASE.md` (om 169-174) says its PoE2 login test rests on replies from before December 18: I found
  no record there of a PoE2 reply observed after that change.
- `afade95a` says a request was "answered 429" when another client of the account had filled part of a
  limit. It reads as the bug's mechanism, not a dated observation; #709 was not read.

## 5. PoE2 statements in ours beyond N41, N42, N43

`grep -niE 'poe ?2|path of exile 2'` on both files, then read:

- Network: **N44** (871-898, granted skills with no id) is wholly PoE2. Line 796, "Source for all five",
  is the sitting behind N41-N45; N45 itself is about pc policies.
- Trade: **T4** (137-140): the site read was the PoE 1 one, no `poe2` realm in it, and whether PoE2 has
  a trade site was not read.
- Nothing else. All of it dates from September 2026, before the launch.

## 6. The form of a claim, and what renumbering breaks

### The form (network file 12-46, trade file 17-46)

- Heading `**N63. <the claim as a sentence>.** [TAG — Confidence; scope, date]`, then evidence, usually
  then a "Consequence:" paragraph. New claims sit under a dated `###` heading naming the sitting.
- "Claims are numbered N1, N2, … and never renumbered." Upgraded in place; history stays in git.
- Tags, network: DOC, GGG-EMAIL, INCIDENT, OBS, CODE, TOM, HYP, COMMUNITY, SPIKE. Trade: DOC, SITE,
  OWNER, RUN, CODE, COMMUNITY, HYP. In practice the network file writes `OBSERVED` (24 bracketed
  uses) far more than the tabled `OBS` (2), and "Cloudflare public docs" (2) is in no table.
- Confidence: Confirmed, High, Provisional. The trade file adds that a claim states what the evidence
  shows and no more.
- The DOC tag's table row says "read July 17, 2026"; later DOC claims give their own date (N51).
- **Next free: N63 and T54.** But C++ N47-N60 are taken there, so any number we give is ambiguous
  across repositories unless the repository is named.

### Tools

**No tool reads the claims.** `grep -n ground-truth tools/docs-check.sh tools/bothy.py` finds nothing, and
`docs/design` is not among docs-check's `governed` roots (`tools/docs-check.sh:184`). Numbering, tags,
duplicates and dead citations are unchecked. What holds the file: `AGENTS.md:199`,
`live-run/SKILL.md:38-39,58,288`, `site-sitting/SKILL.md:107`, `decisions/network.md:14` (C33: the file
is the limiter's input), `SURFACES.md:12`.

### Citations by number

Command: `python3 -I cites.py <repo> <rev> N <pathspecs>` (all numbers and files in `cites-out.txt`).
It counts each written number; a range such as N1-N4 counts as its two ends.

| Repository, scope | N total | of N47 and up |
|---|---|---|
| ours, all but `docs/design`, `audits`, `runs` | 468, 65 files | 83, 36 files |
| C++ checkout, `src tests docs` less the two ledgers | 155, 36 files | 25, 9 files |
| C++ `origin/master`, same | 174 | 36, 16 files |

Ours, by number: N1:3 N2:6 N3:2 N4:7 N5:19 N6:21 N7:3 N8:9 N9:11 N10:3 N11:3 N12:11 N13:3 N16:7 N19:1
N20:9 N23:19 N24:46 N25:17 N26:6 N27:13 N28:5 N30:3 N31:1 N33:30 N34:8 N35:15 N36:2 N37:13 N38:24 N39:25
N40:6 N41:5 N42:7 N43:5 N44:14 N46:2 **N47:12 N48:6 N49:3 N51:2 N52:4 N53:4 N54:3 N55:3 N56:1 N57:3 N58:2
N60:5 N61:5 N62:30**. Uncited: N14, N15, N17, N18, N21, N22, N29, N32, N45, N50, N59.
False hits: `HISTORY.md:10` "packages N0 to N6" is another numbering (N0:1, one of N6).

C++ checkout, N47 and up: N48:4 N49:1 N50:2 N51:1 N52:2 N53:1 N54:1 N55:4 N56:2 N57:4 N58:2, and N61:1
(ADR 0003, naming our range). On `origin/master` also N59:4, N60:3; N48:5, N56:3, N58:4.

So renumbering our N47-N62 touches 36 files, `acquisition-pacing/tests/model/` most (N62);
renumbering theirs touches 16, `tests/tst_payloads.cpp` and `src/poe/realm.cpp` most. Both files' own
rule forbids either.

Our code already leans on the September claims: N42-N44 are cited in `acquisition-protocol/src/realm.rs:65`,
`acquisition-store/src/lib.rs` (75, 100, 176, 590, 879, 3150), `acquisition-search/src/derive.rs:143`,
`sockets.rs:55` and the mock; N36 at `acquisition-store/src/lib.rs:121,721`.

T-claims from T35 up: ours 76 citations in 13 files (less `SEAT-LEDGER.md`, whose T-numbers are mostly
seat tasks); C++ T35:4 in 3 files, and T53:1 naming our range. Whole-T totals (ours 473, C++ 63 on `origin/master`)
are inflated on our side by those task numbers.

## What I did not check

- The C++ repository's issues and pull requests (#492, #640, #643, #695, #709), and anything on its remote
  newer than the local `origin/master`: not permitted or not fetched.
- The C++ source, beyond grepping it for claim numbers and changelog words: the other reader's.
- Whether each C++ claim is true; I report what it records. I did not open its scene bodies to recount.
- Commit messages: 1,326 commits since 2026-10-01 on `origin/master` (merges included). I listed subjects by keyword, extracted
  sentences by pattern from the non-merge bodies, and read about 50 bodies, many cut to their first 26-40 lines. A fact in
  other wording could be missed. Section 4 is not exhaustive for PoE1 item shapes.
- "Not checked" in section 4's last column means I did not look for it in our code or `search/`.
- What our code does with the new veiled shape, a null `skill_overrides`, or `Witch3`.
