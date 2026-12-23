# Drafted claims: what is true of GGG and not written in our ledger

Drafted 2026-12-23 by the poe2 department of the night, for
`docs/design/network-ground-truth.md`. **Nothing here is landed.** The
session that runs the ledger lands it, after the owner's answer on
which ledger is the home (the note's decision 6).

**Numbers are the order, not the landing.** The next free number is
N63 (`grep -cE '^\*\*N[0-9]+\.' docs/design/network-ground-truth.md`
gives 62). Issue 634's builder takes one for the veiled mod tonight,
so each draft below takes the next free number on the day it lands.

**Two sources.** *Ours:* the owner's download of 2026-12-22
(`RUN-LEDGER.md`, the row the release department drafted on
`study/release`), 11 sends that name `poe2`, and the stored bodies of 8
PoE2 characters and 156 items read on 2026-12-23 with no daemon; the
scripts and their outputs are under `runs/overnight-2026-12-22/poe2/`
(`items/`, `prep/`, `lead/claims_counts.py`), not committed: they hold
his characters. *Theirs:* the C++ app's ledger at
`acquisition-qt@ff21bc4f`, `docs/design/network-ground-truth.md`, whose
PoE2 claims rest on one capture of 2026-12-13 (the same account, 8
characters, 159 items). The map of the two files is `readers/gt-diff.md`.
Where both saw a thing, ours is the observation and theirs the second
sample. A fact is restated here in this file's words; nothing of the
C++ file is copied (C110).

## A. Six amendments in place, and two notes (7 and 8)

1. **N43, the version.** `metadata.version` on a PoE2 character read
   `4.5.4f` on 2026-09-02, `1.0.0` on 2026-12-13 (theirs, N49) and
   `1.0.0c` on all 8 bodies of 2026-12-22 (ours). The body is still
   `equipment`, `jewels`, `skills` and no `inventory`, on 8 of 8.
2. **N44, a granted skill's copy.** In September the two copies were
   equal. On 2026-12-13 the copy at `skills[0]` carried `x`, `y` and
   `inventoryId`, each `null` (theirs, N44's later paragraph). Ours of
   2026-12-22: 6 granted-skill entries with no id were kept by the
   store; their keys were not compared. Say so.
3. **N42, the list after the launch.** 8 entries, each
   `id name realm class league level experience`, one with
   `current: true`, none with `deleted` or `expired` (ours and theirs).
4. **N41** is already amended on `study/release` (`1f8f50cda`): the
   counters of the two games were read apart in one minute. Add one
   line: a second client, the C++ app's, was answered under the same
   two policies on 2026-12-13 (theirs, N48).
5. **N36.** Since 2026-12-18 the identifier that is drawn anew is the
   veiled mod's `image`; the pointer goes to the veiled claim issue 634
   lands.
6. **N39.** `/account/leagues`, sent with no realm, answered 16
   leagues on 2026-12-22, every one `realm: "pc"`, for an account that
   holds 8 PoE2 characters in 2 leagues. Goes with draft 2.
7. **T4** (trade file): "whether PoE2 has a trade site of its own was
   not read" stays true. The tree knows the path word `trade2` only
   from a test's URL, with no recorded source.
8. **Open question Q4** is answered for pacing in the C++ file
   (theirs, its line 1403 at `ff21bc4f`); ours still has it open. A
   reader should compare the two before closing ours.

## B. New claims, in the file's form

Proposed heading: `### Path of Exile 2 after the launch (December 2026)`.

**Draft 1. Path of Exile 2 launched in December 2026 with no new
endpoint; GGG's changelog "PoE2 - 1.0.0", updated 2026-12-18, then
changed the item format for both games.** [TOM — Provisional, for the
launch: the owner's statement of 2026-12-12 on issue 475 and of
2026-12-13 in the C++ ledger (theirs, N47). DOC — Confirmed, for the
changelog: pasted by the owner on 2026-12-22, issue 634]
The changelog lists: the Endgame Castles public endpoint;
`forgemarked` on Item; `theme` on an incubated item; `veiledMods` as a
list of ItemMods; `image` on ItemMod; the flags `veiled`, `breach`,
`forgemark` and `forgemarked`; `squire` on Character; quest passives in
`passives.hashes` and `passives.skill_overrides`. No stash endpoint for
`poe2` is named. Seen in 21,448 stored items and 53 characters
(issue 634's comment of 2026-12-23): the veiled objects on 13 pc items,
`forgemarked` on 3 PoE2 items, none of `breach`, `forgemark`, `theme`
or `squire`.
Consequence: a format change announced under PoE2's name reaches PoE1
bodies. The changelog page is the only notice; nothing here reads it.

**Draft 2. An account's PoE2 leagues are known from its characters
alone.** [OBSERVED — High; one account, 2026-12-22. Theirs, N50 and
N57, as second samples]
Each entry of `GET /character/poe2` names its `league`: 6 in
`Early Access`, 2 in `Conquerors of Wraeclast`. `GET /account/leagues`
with no realm answered 16 leagues, all pc. The public list asked for
`realm=poe2` answered pc's leagues byte for byte (theirs, N57: one
request with no login, 2026-12-14). `/account/leagues/poe2` has been
asked by neither project. GGG's reference, as the C++ repository's
issue 492 read it on 2026-12-13, documents it ("realm can either be
xbox, sony, or poe2"; the 3.30.0 changelog: the PoE2 form "is now
correctly documented as enabled"), though the page's side menu still
headed it "(PoE1 only)". Our realm table's doc and C59 still say PoE1
only.
Consequence: a PoE2 league with no character in it is invisible to a
client, and a league list that carries no PoE2 league is not evidence
that the account plays none. A `leagues` job that names `poe2` must
refuse or say whose list it returned; today it returns pc's
(`runs/overnight-2026-12-22/poe2/code-poe1/mock.txt`).

**Draft 3. A character's `class` can end in a digit.** [OBSERVED —
High; 2 of 8 characters, 2026-12-22. Theirs, N51]
`Witch3` and `Warrior1`; the other six are `Witch`, `Warrior` and
`Ranger`. On 2026-12-13 the C++ capture read `Witch3` and two
`Warrior`. The reference types the field as a string, with no list of
what it may hold. [HYP] the digit names an ascendancy: the
account's two `Warrior` of 2026-12-13 are a `Warrior` and a `Warrior1`
nine days later. Not confirmed.
Consequence: a class is text to show, never one of a known set.

**Draft 4. What a PoE2 item carries.** [OBSERVED — High; 156 items,
2026-12-22. Theirs, N52, 159 items]
Every item carries `realm: "poe2"`. Keys on PoE2 items and on none of
21,292 pc items of the same store: `gemTabs` 66, `socketedIcon` 37,
`gemSkill` 35, `gemSockets` 35, `supportGemRequirements` 31,
`gemBackground` 23, `iconTierText` 23, `weaponRequirements` 12,
`grantedSkills` 6, `bondedMods` 6, `runeMods` 5, `forgemarked` 3.
`frameTypeId`: `Gem` 66, `Magic` 35, `Rare` 29, `Normal` 18,
`Currency` 6, `Unique` 2. `inventoryId` is on the 119 items at the top
of an array and on none of the 37 socketed in another: `SkillSlots`
33, `Flask` 21, the worn slots, `DefaultAttackSkills` 2, `Weapon2` 1.
Not seen on these characters, all level 33 or lower: a jewel, a
waystone, a corrupted, desecrated, sanctified or veiled PoE2 item.
Consequence: a zero in this sample is no evidence about the game.

**Draft 5. A PoE2 item that is neither gem nor rune names its own
class: its first property has `type` 109, no value, and the class as
its name.** [OBSERVED — High; 84 of 84 such items, 2026-12-22; S9 of
`search/DIGEST.md` read the same in September]
`Flask` 16, `Ring` 10, `Boots` 7, `Body Armour` 7, `Belt` 7, `Gloves`
6, `Helmet` 6, `Amulet` 5, `Charm` 5, `Focus` 4, `Wand` 3,
`One Hand Mace` 2, `Tower Shield` 2, and one each of `Sceptre`,
`Talisman`, `Bow`, `Quiver`. The name comes in the game's markup
(`[Mace|One Hand Mace]`). The other 72 items are 35 skill gems, 31
supports (`support: true`) and 6 runes (a property named `Rune`). No
pc item of the store has such a property.
Both uniques seen carry it. Consequence: a PoE2 worn item's class can
be read from GGG's own body. GGG's words are not the class table's
(`Ring` against `Rings`, `Flask` against `Life Flasks`), so a reader
needs a mapping. Not known: whether a jewel or a waystone does the
same. The C++ app takes its categories from PoE2's game-data export
instead (its issue 644).

**Draft 6. PoE2 displays some properties under other names than
PoE1.** [OBSERVED — High; 2026-12-22. The C++ app's v0.19.0 maps the
same names, `acquisition-qt@ff21bc4f`, `src/item.cpp`]
`Critical Hit Chance` (14 items; PoE1: `Critical Strike Chance`),
`Block chance` (2 shields; PoE1: `Chance to Block`), and a weapon with
one element shows `Cold Damage` or `Fire Damage` (1 each) where one
with two shows `Elemental Damage` (1). Also seen and unknown to PoE1:
`Spirit`, `Charm Slots`, `Reservation`, `Cost Multiplier`,
`Added Attack Time`, `Cooldown Time`. Property names carry markup on
most rows.
Consequence: a reader keyed on PoE1's names answers "the item lacks
it" (issue 643) or leaves damage out of a sum.

**Draft 7. A PoE2 socket is its `group` and its `type`.** [OBSERVED —
High; 76 sockets on 40 items, 2026-12-22. Theirs, N53, 88 sockets]
`type` is `gem` on 70 (two on each of 35 skill gems) and `rune` on 6
(on 5 worn items); 5 more items carry an empty `sockets` list. No
socket has a colour, and every socket is alone in its group.
Consequence: PoE1's links and colours have nothing to read; a count of
sockets adds a gem's support sockets to gear's rune sockets.

**Draft 8. A PoE2 item's lines come in more arrays than PoE1's, and a
gem's effect is in none of them.** [OBSERVED — High; 314 lines,
2026-12-22. Theirs, N52]
`explicitMods` 226 and `implicitMods` 32 are objects with a
`description`; `runeMods` 15, `bondedMods` 36 and `utilityMods` 5 are
strings. A rune's `bondedMods` reads as a small document (a heading
`Bonded:`, a slot's name, then a line), so its lines are conditional.
63 % of mod strings carry the bracket markup of N58 (5 % of a pc
sample). A gem's numbers are in `gemTabs[].pages[].stats` (244 strings
on 66 gems), and a weapon's granted skill in `grantedSkills` (6).
Consequence: a reader that takes every `…Mods` array gets rune and
bonded lines unasked, and reads a rune's conditional line as the
item's own.

**Draft 9. `forgemarked` is a key of an item and a flag of a mod
line.** [OBSERVED — High; 3 items, 2026-12-22. Theirs, N54, the same
three. DOC since 2026-12-18]
Each of the three also has `fractured: true`, and one explicit line
on each is flagged both. What the mark means is not known here.

**Draft 10. An entry of `passives.skill_overrides` may be `null`, and
one that is present has keys the reference lacks.** [OBSERVED —
High for the keys, 33 overrides on 5 of 8 characters, 2026-12-22.
Theirs, N55, for the `null`: 1 of 31 on 2026-12-13; ours saw none]
Every override's key is among its character's `hashes`. Each has `id`,
`name`, `icon`, `stats` and one of `grantedStrength`,
`grantedDexterity`, `grantedIntelligence`; one has `isFree`.
`specialisations` and `jewel_data` are empty on all 8.
Consequence: a typed reader must take a `null` there; the C++ app
refused a whole character for it.

**Draft 11. The public league list, `GET api.pathofexile.com/leagues`,
needs no login and is limited by address.** [Theirs alone, N56 and N60:
one `curl` on 2026-12-14, four requests on 2026-12-23 UTC. Not observed
by this workspace, which never sends it]
Policy `ladder-view`, rule `Ip`, `5:5:10, 10:10:30, 15:10:300`. Sent
the C++ app's own token it answers 403 `insufficient_scope`, which
agrees with our N39.
Consequence for us: none today. It is recorded so that nobody adds the
route believing it lists PoE2.

**Draft 12. GGG documents no PoE2 stash, and nobody has asked for
one.** [DOC — High, at second hand: the C++ repository's issue 492
quotes the reference as read on 2026-12-13. No observation in either
project]
The stash endpoints are headed "(PoE1 only)", "realm can either be
xbox or sony". One undated comment in the C++ source says the
reference lists `poe2` for them; it is likely the mistake. Nobody has
sent one. C59 forbids
sending a shape nobody has observed, so the first send is the owner's
first contact (issue 475).

## C. Facts in the C++ records that are PoE1's, for a later pass

Not drafted: `readers/gt-diff.md`, section 4, lists 18 (folders, the
legacy stash index, item ids that persist, forum refusals, requirement
shapes). None bears on PoE2. Their T35 (a vestigial item's implicit
line) was read through the trade site's search, which C79 governs
here: check its access method before it is cited as ours.

## D. What a merge would take

- **No renumbering, on either side.** Both files forbid it, and it
  would touch 36 files here and 16 there. N47 to N60 mean different
  things in the two repositories, so a citation across them names the
  repository: "`acquisition-qt` N52".
- **One sentence is false today.** `AGENTS.md` ("`acquisition-qt` takes
  copies, never the reverse") and the live-run skill say the C++ file
  copies ours. The C++ repository's own ruling of 2026-12-02
  (`dff58224`, its ADR 0003) says each keeps its own. That is the
  owner's to settle (decision 6).
- **Twelve drafts and six amendments**, each under its own source
  tag. Nothing checks the ledger (`tools/docs-check.sh` does not govern
  `docs/design`), so the landing is one commit and a reader's eye.
- **The code already leans on the September claims.** N42 to N44 are
  cited in the protocol's realm table, the store and the search's
  deriver and sockets. Each citation is re-read when its claim is
  amended.
- **Going the other way**, the C++ file lacks our N47 to N61. That is
  its session's work, not this one's.
