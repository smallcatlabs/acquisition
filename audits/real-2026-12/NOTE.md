# The window and the search over your real collection

2026-12-23, for the owner, branch `study/real`. Read from your store as
downloaded last night, with the programs kept at `1149a1881`. No daemon
ran and nothing was sent to GGG. No item of yours is named here; the
pictures stay under `runs/overnight-2026-12-22/real/shots/`.

## The short of it

1. **On Path of Exile 1 it is fast and it is right.** Your Standard
   (20,724 items) opens in a fifth of a second and faster after that,
   and each letter typed redraws the list in about a twentieth. 193
   choices of the search form left no item undecided. I counted 61 of
   them again from GGG's raw data with a script of my own: 47 agreed,
   and in the six of the other 14 I opened, the search was right by
   its own stated rules.
2. **On Path of Exile 2 the window says things that are not true.**
   Pick any item category and it answers "No item matches this
   search", when the search could not tell. Every row's price reads
   "site undecided: …". Two filters miss items that plainly have what
   was asked.
3. **On both, the window does not say what it has not downloaded.**
   Your 30 unique tabs and 16 map tabs are left out at your word. A
   search for a unique by name says nothing of them.
4. **GGG's new veiled format reads correctly**, on 13 real items.

One correction to tonight's brief, which says nobody has seen the tool
over a large real collection. Two blind agents did twelve tasks each in
the window over a copy of yours on 2026-12-01 (`SEAT-LEDGER.md`, about
44,000 items by #423). New here: PoE2 in the window, today's build and
item format, and the check against the raw data.

## 1. What a player would feel, in order

| | What happens | Who meets it | Where it stands |
| --- | --- | --- | --- |
| 1 | An item category in a PoE2 league: "No item matches this search." All 87 categories. The terminal says "156 undecided" and why | every PoE2 player, at the first filter | filed, #641 |
| 2 | The Price column says "site undecided: …" on all 156 PoE2 items | every PoE2 player, on sight | filed, #642 |
| 3 | A search is silent on tabs never downloaded. Type "Maps" in the Tab box and the 16 map tabs vanish from the list | anyone who leaves tabs out, or is mid-download | decision 1 |
| 4 | "site: search" as the price of 483 unpriced Standard items; "· game" after each real price, which cuts it short | anyone who sells | #642 |
| 5 | The card shows no sockets or links (3,025 PC items), influence (705) or incubator (86) | PoE1, on most gear | on #424, with counts |
| 6 | A PoE2 card does not say what a gem does (66), what weapon it needs (12) or what skill an item grants (6) | PoE2 | on #424 |
| 7 | PoE2 critical chance and block: 14 and 2 items show them, the search finds 0 and says the rest "lack" it | PoE2, by filter | filed, #643 |
| 8 | Sort by price while scrolled down, and the priced items are out of sight above | big lists | on #431 |
| 9 | 289 of Standard's 354 tabs are remove-only, 31 share one name, and the 42 characters come after all of them | old accounts | #427, and the player study's step 8 |
| 10 | Five of the nine leagues offered hold nothing downloaded | old accounts | #427 |

What a player would praise: speed, name search across every tab
grouped by where the items lie, and cards that read like the game's.
For 28 items of different kinds, a script looked for every modifier,
property and requirement of GGG's data in the card's text. All were
there but for the rows above.

## 2. How fast

Milliseconds from the act to the redrawn screen. The build queue was
compiling beside it (load 7 to 9 on 24 threads), so an idle machine
should do no worse. The screen itself redraws every 16.

| Act | Times | Median | Worst |
| --- | ---: | ---: | ---: |
| First open of Standard ever, the search reading each item | 3 | 837 | 881 |
| First open after starting the program | 2 | 211 | 221 |
| Open Standard again | 6 | 64 | 82 |
| First letter of a name, 20,724 items | 5 | 83 | 148 |
| Each later letter | 25 | 49 | 82 |
| Pick an item, its card drawn | 10 | 32 | 33 |
| Jump anywhere in the list | 6 | 49 | 65 |

The first two rows ran on a copy of the store, since deleted, so that
its kept data could be cleared. The program holds 110 to 140 MB. A
search at the terminal takes 0.07 s (median of 193).

## 3. The search

**What could not be read.** Of 21,292 PC items, none has a part the
search could not read. Three have one open question, what the trade
site shows of an item whose note is `~skip`. Of 156 PoE2 items, none
has an unread part, but on all of them the class, the category, the
stat totals, the defence percentile and what the site shows are
undecided, each because no PoE2 table exists.

**Each group of the form, one real query, your Standard:**

| Group | Asked | Found | Raw data |
| --- | --- | ---: | ---: |
| Type | rare | 5,351 | 5,351 |
| Weapon | 1.5 attacks a second or more | 378 | 378 |
| Armour | block 25% or more | 116 | 116 |
| Socket | six linked | 180 | 180 |
| Requirements | level 70 or more | 2,267 | 2,267 |
| Map | pack size 20% or more | 65 | 65 |
| Heist | a wing revealed | 304 | 304 |
| Sanctum | any resolve | 1 | not counted |
| Miscellaneous | corrupted | 2,416 | 2,416 |
| Stat | total maximum life, any | 2,358 | not counted |

Fourteen of the 61 differed. I opened six. Two were names my script
misread. In the rest the search follows a rule it states: a vessel's
monster level counts as area level, a map's "Quality (Quantity)" is
not quality, a gem at its last level counts as 100%, and a rogue's
tool counts for the skill it needs. The other eight
are the other heist skills, 3 to 8 items apart each, I expect for that
last reason. The damage and 20%-quality filters were not recounted.

**PoE2's form.** Of its ten groups, Map, Heist and Sanctum can find
nothing on a character's gear, and Type works by rarity alone. What
works: name, rarity, item level, requirements, armour, evasion, energy
shield, attack speed, physical and elemental damage, gem level, quality
and fractured. "Links" finds 40 items, by counting gem and rune sockets
as links. Damage at 20% quality uses PoE1's rule; nobody has checked it
for PoE2.

## 4. GGG's format change

13 items carry 18 veiled modifiers, every one in the new shape, reading
"Veiled Prefix" or "Veiled Suffix" at the terminal and on the card.
Old searches for `Suffix#` find nothing. Of the changelog's other
additions, only `forgemarked` is in your data, on three PoE2 items; it
cannot be searched or seen on the card. No `theme`, `squire`, `breach`
or `forgemark`. Whether quest passives now appear cannot be told
without an older copy. All of it is on #634.

## 5. Your decisions

1. **When a search runs over a league with tabs never downloaded,
   should the window say so?** You type a unique's name and see two;
   30 unique tabs were never opened. *Yes, one quiet line over the
   list, "46 tabs of this league are not downloaded" (recommended):*
   true in every case and needs no new knowledge; you, who left them
   out on purpose, see it daily. *Only where the search is about those
   tabs* (#39): says less, more to the point; needs a table of which
   tabs hold what. *No:* the grey 0 beside the tab is the only sign,
   and a search hides even that.
2. **What goes in the Price column when there is no price?** *Nothing
   (recommended):* a price or a blank, and "game" moves to the card.
   *A second column for what the trade site shows:* keeps what sellers
   may want; one more column by default. *As now:* the window and the
   terminal say one thing; players read jargon.
3. **In a PoE2 league, should the form draw filters that cannot work
   there?** *Hide them and say why in one line (recommended):* no
   false answers; the form changes shape between games. *Draw them
   greyed, with the reason:* one shape; most of the form is grey.
   *Draw all, and say "could not tell" (#641 alone):* the smallest
   step, wanted under either of the others.

## 6. What I would do next

#641, #642 and #643, in that order: small, waiting on nothing but
decision 2 for the second, and they end the false statements. Then the
card's sockets, links and influence (#424). A PoE2 class table is the
real cure for row 1; that is the PoE2 department's question.

## Not checked

- The app window itself (I drove its page in a headless browser), item
  art (asking GGG's image host was off limits), Update, Sign in.
- Consoles. Scrolling by wheel. A machine slower than this one.
- The stat filters beyond one total. PoE2 filters beyond what eight
  low-level characters wear.
- The eight heist differences one by one.

## Where each number comes from

The scripts are in `scripts/`. They need `ACQ_PROVIDER=ggg`,
`ACQ_STORE_DIR` and `ACQ_NO_SPAWN=1`, and write only where they run.

| Numbers | Command |
| --- | --- |
| 20,724; the 193 choices; 87 categories | `form.py 'Standard (pc)' ADDRESS out.json`, and the same for a PoE2 league |
| undecided, and 0.07 s | `und.py ACQ pc out.json` |
| the 61 recounts | `oracle.py`, beside `form-pc.json` |
| 3,025, 705, 86; 66, 12, 6; the veiled and forgemarked | `dump.py ACQ pc` (and `poe2`), then `bodies.py` |
| all times | `walk.py`, its `time:` step |
| 483 | `acq search --realm pc 'league=Standard site=search -has:priced'` |
| 30, 16, 354 | `acq tabs --realm pc --league Standard` |
| 289, 31, five leagues | a one-off read of the store's `tabs`, `characters`; not kept |
| the 28 cards | a one-off script; not kept |
