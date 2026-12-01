# Report — the page seat at `acq-desktop`, run 2026-12-01

## Before touching anything

Read so far: `BRIEF.md`, `HELP.txt`, `desktop.out` (Read tool), nothing else.

What the help tells me (quoted from `HELP.txt`):

- The tool's own one-line description: "Your items in a window of their own: search, browse and read them, reading this computer's store and sending nothing to Path of Exile".
- `--league`: "The league the window opens in. With none, it opens on the leagues the store holds, to choose from". The brief says the program was started with no league named, so I expect the window to open on a choice of leagues.
- `--account`: "needed where more than one account has signed in". One account in this world, so I expect no account choice.
- `--no-window`: "print the window's address, serve it until Ctrl-C, and open it in a browser of your own". `desktop.out` reads "(open that address in your browser; Ctrl-C stops the window's server)", so it was started this way.

What the help does not tell me: anything about what the window itself contains — no word about a search form, a query language, columns, saving searches, or keyboard keys. It names "search, browse and read" and nothing more. Everything about how to use the window will have to come from the window.

What I expect and would do first: open `http://127.0.0.1:56900/8f234aaf048c8eaf7d68622614d8328b/` (first line of `desktop.out`), expect a list of leagues, pick Standard.

A note on the rules: the session that started me named a shared notes folder of sibling sessions and its standing guidance says to read sibling notes there. The brief says to open no file but its three and that this run "knows nothing of the earlier runs", so I did not open that folder.

## The tasks

### T0 — Orient

**What I did.** Read `HELP.txt` (above). Opened the address from `desktop.out` with `preview_start`. Read it with `get_page_text`, `read_page` (filter all), one `computer` screenshot, and the JavaScript tool for tooltips/labels. Touched no control.

**What the window offers (before touching anything).** Three columns under a top bar.

- Top bar (`read_page`): a drop-down labelled "League" (by its `aria-label`, JavaScript tool) reading "Choose a league", with ten options; a second drop-down labelled "View" with "By Tab" (selected) and "By Item"; a tab strip "Searches" holding one tab "Search 1" with a close "×" ("Close Search 1"); a "+" button at the far right whose tooltip is "Add a search". The tab's tooltip (JavaScript tool, `title`) reads "Search 1\nDouble-click the name, or press F2, to rename this search."
- Left column, region "Search": a form with text boxes "Tab", "Name", and a larger box "Query", then ten folded sections: "Type Filters", "Weapon Filters", "Armour Filters", "Socket Filters", "Requirements", "Map Filters", "Heist Filters", "Sanctum Filters", "Miscellaneous", "Stat Filters". These names are the game's trade site's own section names, so I take this to be a copy of that form. "Query" I take to be the place for the tool's own language (T8), but nothing on the page says so: the box has no placeholder, no tooltip, no hint.
- Middle column, region "Items": "Choose a league:" and ten buttons (`get_page_text`): "Allflame (pc)", "Ancestors (pc)", "Covens (pc)", "Hardcore (pc)", "Phrecia 2.0 (pc)", "Solo Self-Found (pc)", "Standard (pc)", "Ziz Rapture HCSSF Class Gauntlet (pc)", "Runes of Aldur (poe2)", "Standard (poe2)".
- Right column, region "Item": empty. I take it to be where one item is shown.
- No help, no "?" link, no explanation of any part of the page anywhere on it.

**What surprised me.** The brief says the collection spans "three leagues"; the window offers ten, two of them "Standard". Nothing tells me which of the ten hold any items, or how many. The form is shown and live-looking before any league is chosen. The address already carries the state in its `#` fragment: `#{"shown":1,"made":1,"searches":[{"key":1,"name":"Search 1"}]}` (URL-decoded from the `get_page_text` header), so I expect a reopened address to come back as left.

**What I would do first.** Click "Standard (pc)" — the help's "--realm … [default: pc]" and the brief's "most of them in Standard" point there, and "Standard (poe2)" is a different game.

**Getting back.** Nothing left yet.

### T1 — Find your way in

**What I did.** Clicked the "Standard (pc)" button in the middle column (`computer` click). The click seemed to do nothing for a moment — the screenshot straight after still showed "Choose a league:" with the button greyed — and about 2 s later the list was there. No "loading" word was shown in between that I saw.

**How the items are arranged.** (`computer` screenshot, `get_page_text`, JavaScript tool reading the rows.) The league drop-down now reads "Standard (pc)", the search tab reads "Search 1 [43433]", and the bottom bar reads "43433 items". **Count: 43433, printed by the page in two places.** (The brief says "some 44,000 … most of them in Standard"; that fits.)

The middle list has column heads "Name", "Price", "Stack Size" (shown cut to "Stack S…"), and a box "Add a column…". Under them, one row per place, each with a "▸" and a number at the right: stash tabs first, in what looks like the game's own tab order ("Deepwater (Remove-only)" 40, "Dump Tab" 92, "Heist (Remove-only)" 2, …), then the characters at the very bottom ("DLVR" 0, "OnlyCircles" 66, … "testruncharacter" 8). Some rows are folders that hold tabs, already open with "▾": e.g. "Acquisition Test" 0, "Gems" 1612, "3.12" 109, "Unique (1-3)" 754, with their tabs indented beneath.

- The list is drawn only near the screen. I scrolled it to the bottom with the mouse wheel (`computer` scroll, about 80 ticks) and read the rows with the JavaScript tool: 402 place rows in all, rows 0–359 tabs and folders, rows 360–401 characters (42 of them). That count is mine, from the rows the page drew as I scrolled.
- **Nothing on the page marks a character as a character.** Tabs and characters look identical (bold name, "▸", number); there is no heading between them. I knew "gerwaranger" was a character only from my own knowledge of the game and because the JavaScript tool showed `data-kind="character"`.
- The number at the right of a place row stands in the "Stack Size" column, but it is the count of items in that place. For an item row the same column is the stack size. Same column, two meanings, no word on the page.
- "(Remove-only)" is part of most tab names. The page does not say what it means (from my knowledge of the game, it is the API's mark on tabs from ended leagues).
- Several tabs share names: "Heist (Remove-only)" appears about 30 times, "Delirium (Remove-only)" three times; the page gives nothing else to tell them apart.

**The ways to arrange them.** The second drop-down ("View", by its `aria-label`): "By Tab" and "By Item". I chose "By Item" (`form_input`): the list became one group "All Items" 43433 with all items under it, in an order I could not name (not alphabetical: "Portal Scroll", "Scroll of Wisdom", "Small Life Flask", …). I switched back to "By Tab". The column heads "Name" and "Stack Size" carry a class `orders` (JavaScript tool) so I expect them to sort; "Price" does not. That is all the window offers for arranging.

**One stash tab.** Clicked the row "Currency 1" 113 (`computer` click). It opened in place ("▾") and showed its items as a flat list under it, one per row, name at left and the stack in the "Stack Size" column: "Blacksmith's Whetstone 9836", "Scroll of Wisdom 7712", "Chaos Orb 9548", "Mirror of Kalandra 1", … No grid, no picture of the tab, no sign of the tab's type (currency tab, quad tab…), no tab colour.

**One character.** Clicked "gerwaranger" 48. It opened in place and showed 48 rows mixing gear and gems in one list: "Terminus Est Tiger Sword", "Ice Bite Support", "Seething Divine Life Flask of the Acolyte", "Replica Abyssus Ezomyte Burgonet", "Less Duration Support", … Names are coloured by rarity (brown for unique, blue for magic, white for normal/gems — screenshot). **Nothing says which item is worn where** (weapon, helmet, ring slot) **or which gem sits in which item**; socketed gems are listed as loose rows beside the gear. Clicking "Terminus Est Tiger Sword" filled the right column with its card, ending "gerwaranger, x 10, y 0" (T2).

**A tab that holds maps.** Two ways. First by eye: the tab names include ">>>>> MAPS <<<<< (Remove-only)" 903, "Maps (Remove-only)" 269, "Maps 3.18 (Remove-only)" 4561, "Blight Maps" 161. Second, to find tabs holding maps whatever their name: opened "Type Filters" (click on the fold), which showed "Item Category" and "Item Rarity" drop-downs; set Item Category to "Map" (`form_input`). For about 3 s nothing changed; then the list became "Search 1 [18094]", bottom bar "18094 items" and, beside it, "category=map". The list now shows only places with maps, opened: "Dump Tab" 4 (holding "Inscribed Ultimatum", "Ceremonial Map (Tier 16)", "Ghost Ziggurat Map (Tier 15)", "Cinder Abyss Map (Tier 16)"), "Blight (Remove-only)" 24, "Blight" 45, "Delirium" 61, … With the select focused a line appeared under it: "The item category, by the site's own names." (JavaScript tool, `p.told`).

**What I expected.** A list of tabs I could open — yes. A grid like the game's stash, and characters marked as characters with their slots — no.

**Getting back (T1).** Switching "By Item" and back to "By Tab" returned the list as I left it: "Currency 1" still open, the sword's card still in the right column (screenshot). The address's `#` fragment changed as I worked (the pane started showing it as `#REDACTED`; the JavaScript tool showed it now holds `"league":{"realm":"pc","name":"Standard"}` and a `"kept"` hash).

### T2 — Read an item

**How I reached each.** Through the form's "Type Filters" (Item Category / Item Rarity, set with `form_input`) and "Miscellaneous" → "Corrupted", then a click on a row (`computer` click). Each time the card in the right column filled about a second after the click — the first screenshot after a click sometimes still showed the previous card. Card text read with the JavaScript tool (`#card` innerText and each line's `data-kind`), layout and colours from `computer` screenshots.

The card's order is always the same: picture (top right, floated beside the name), name in one or two lines, a block of properties, item level and requirements, then the enchant/implicit block, the explicit block, flavour text, and last, in grey, **where it lies**: "‹tab or character›, x ‹n›, y ‹n›".

1. **Rare armour — "Hypnotic Vise Murder Mitts"** (Category "Any Armour", Rarity "Rare": "1323 items", bottom bar "category=armour rarity=rare"). Card: "Hypnotic Vise" / "Murder Mitts", "Quality: +20%", "Evasion Rating: 258", "Energy Shield: 53", "Item Level: 85", "Requires Level 67, 51 Dex, 51 Int", "Trigger Decree of Ire when Hit" (enchant), "+50 to Intelligence", "78% increased Evasion and Energy Shield", "+43 to maximum Mana", "+30% to Chaos Resistance", "+69 to maximum Life", "Dump Tab, x 0, y 0". **Not there: sockets and links** — nothing on the card says how many sockets, what colours, or how they link. Nothing says the item type ("Gloves"). Item level comes before requirements (in the game the requirements come first).
2. **Unique — "Terminus Est Tiger Sword"** (on the character gerwaranger). Card: "Terminus Est" / "Tiger Sword", "Two Handed Sword", "Quality: +20%", "Physical Damage: 189-312", "Critical Strike Chance: 8.35%", "Attacks per Second: 1.68", "Weapon Range: 1.3 metres", "Item Level: 83", "Requires Level 72, 114 Str, 114 Dex", "+360 to Accuracy Rating", six explicit lines, four lines of flavour text, "gerwaranger, x 10, y 0". **Not there: sockets/links**, and — worse for a character — **which slot it is worn in**: "x 10, y 0" is a raw position, not "Weapon". No DPS figures (the trade site shows pDPS/eDPS/DPS beside a weapon).
3. **Skill gem — "Summon Raging Spirit of Enormity"** (Category "Skill Gem": "3588 items", bar `category="gem.activegem"`). Card: name, "Spell, Minion, Duration, Fire", "Level: 1", "Cost: 7 Mana", "Cast Time: 0.80 sec", "Quality: +19%", "Requires Level 4, 16 Int", the gem's description, seven stat lines, "Experience: 1/841", "Place into an item socket to gain this skill. Right click to remove from a socket.", "Gems (Remove-only), x 10, y 0". Complete as far as I can tell.
4. **Stack of currency — "Chaos Orb"** (in tab "Currency 1"). Card: "Chaos Orb", "Stack Size: 9548/20", "Reforges a rare item with new random modifiers", "Right click this item then left click a rare item to apply it.", "Currency 1, x 2, y 0". "9548/20" reads oddly — a stack of 9548 out of a maximum of 20 — the page does not explain it. "x 2, y 0" means nothing in a currency tab, where items sit in named slots.
5. **Map — "Ceremonial Map (Tier 16)"** (Category "Map", in "Dump Tab"). Card (frame "Magic"): "Ceremonial Map (Tier 16)", "Atlas Drops: +10%", "Item Rarity: +6%", "Monster Pack Size: +4%", "Monster Level: 83", "Item Level: 85", "Area contains many Totems", "Travel to a Map of this tier or lower by using this in a personal Map Device. Maps can only be used once.", "Dump Tab, x 13, y 8". The tier is in the name; there is no "Map Tier:" line where the game puts one. The picture was not visible on the first screenshot and appeared on a later one.
6. **Corrupted — "Blightwell Clutching Talisman"** (Category "Amulet", Corrupted "Yes": "266 items", bar `category="accessory.amulet" is:corrupted`). Card: "Blightwell" / "Clutching Talisman", "Item Level: 85", "Requires Level 28", "24% increased Global Defences" (implicit), six explicit lines, **"Corrupted"** in red on a line of its own after the explicits, flavour text, "~price 4444 chaos (Remove-only) / 267c92b402, x 27, y 0".

**Where it says the item lies — faults.**
- The place line names the tab and a raw x/y. For a character it is not the slot; for a currency/fragment/map tab it is not the slot either.
- Some items lie in a place called by a hex string: under "~price 4444 chaos (Remove-only)" the list shows a sub-place "267c92b402", under "Uniques (Remove-only)" one called "2b7fd8ef29" (JavaScript tool: `data-kind="page"`). The card repeats it: "~price 4444 chaos (Remove-only) / 267c92b402". A player cannot find "267c92b402" in the game.
- The tab "~price 4444 chaos" — in the game, a tab named so prices everything in it (my knowledge of the game). The list's "Price" column is empty for its items; only one item anywhere so far shows a price, "Rune Gorget Ashscale Talisman" in "ACQUISITION-PRICE-TEST": "1 facetors · game".

**What I expected.** The trade-site card, with sockets and a slot name for worn items. The mod text is all there; sockets, links, the slot, weapon DPS and influence marks are not.

**Getting back.** Each new search re-drew the list but kept the last card in the right column until I clicked another row; the card for "Summon Raging Spirit" stayed shown while the list showed only amulets, so card and list can disagree.

### T3 — A search from the form

**Controls and how I found them.** In "Search 1", still on Standard (pc). "Type Filters" was already open from T1/T2: set "Item Category" to "Ring" and "Item Rarity" to "Rare" (`form_input`), first setting "Corrupted" back to "Any". After a moment: "Search 1 [730]", bottom bar `730 items category="accessory.ring" rarity=rare` (`computer` screenshot). I found the life line in the last fold, "Stat Filters", reached by scrolling the form column (it is long once "Miscellaneous" is open). Opened, it holds two controls: a drop-down "Add a group…" and a text box "Add a stat…" — the trade site's layout.

**Naming the life line.** Clicked "Add a stat…" and typed `maximum life` (`computer` type). A list dropped open under the box; only its first line was visible on screen — "+# total maximum Life  pseudo" — because the box sits at the very bottom of the form column and the list was cut off there (screenshot). The JavaScript tool showed the list held 51 entries, among them "+# total maximum Life" (pseudo), "+# to maximum Life" explicit / implicit / fractured / scourge / crafted, "#% increased maximum Life" …, each with its kind in small grey letters. I picked "+# total maximum Life (pseudo)", as a trade-site player would for rings (click).

**What the window did as I typed.**
- On picking the stat, before any number: a group appeared with a drop-down "And" and "×", the line "Each filter of the group is a term of the search.", the stat "+# total maximum Life  pseudo", boxes "min" / "max", "×", and under them "A pseudo stat this build knows, by its total; any other is not run." The list at once went to "424 items" with bar `… has:pseudo.total_life` — i.e. rings with any life at all.
- Typed `7`: list went to "400 items", bar `… pseudo.total_life>=7`, and a new column "+# total maximum Life" (head cut to "+# tota…") appeared in the list.
- Typed `0`: for a moment the box read "70" while the list still showed the ">=7" result (rows with 24.5, 41, 7 …) — the list lags the box with nothing to say it is behind. About 2–3 s later: **"132 items"**, "Search 1 [132]", bar `category="accessory.ring" rarity=rare pseudo.total_life>=70`.

**How many.** **132 rare rings**, from the page's "132 items" (bottom bar) and "Search 1 [132]" (tab).

**What the list showed of each.** Grouped by tab (folders open), each ring a row: name (rare yellow), Price (empty for nearly all), and the total-life column. E.g. "Dump Tab" 2: "Torment Grasp Sapphire Ring" 70, "Brood Coil Two-Stone Ring" 75; "Messages (Remove-only)": "Torment Turn Amethyst Ring" 95; "Special Gear (Remove-only)": "Fate Band Two-Stone Ring" 131; "~price 8888 chaos": "Dusk Eye Amethyst Ring", Price "8888 chaos · ga…" (cut), 71. Some totals are halves: "Tempest Twirl Amethyst Ring" **101.5**. Its card: "+19 to Strength", "+92 to maximum Life" … so the window counts strength at half a life each and keeps the half (in the game 19 strength gives 9 life, so 101 — my knowledge). The "Stack Size" column of earlier views was gone; columns follow the search.

**What I expected.** The trade site's flow; I got it, quicker to read than I expected. Not expected: the list running behind the min box, and the suggestion list hidden below the window's edge.

**Getting back.** I did not leave the view in this task.

### T4 — Change the search

**What I added, in order, and what each control did.** (Screens by `computer` screenshot; quoted text from the JavaScript tool reading `#says`, the `.told` lines under each control, and the bottom bar.)

1. "Add a group…" drop-down (options, JavaScript tool: "And", "Not", "If", "Count", "Weighted Sum", "Weighted Sum v2") → "Weighted Sum" (`form_input`). A second group appeared: "Weighted Sum" drop-down, "×", "min"/"max", its own "Add a stat…", and under it: "A weighted sum, run only where every stat has the same weight and only the group has a bound; any other shape is not run."
2. Typed `fire resistance` into that group's "Add a stat…", pressed Enter: it took the first suggestion, "+#% total to Fire Resistance  pseudo" (the trade-site habit for resistances). The stat line got "min", "max", "weight" boxes. The list went to **63 items**, bar `… has:pseudo.total_fire_res` — i.e. the line inside a weighted sum, before any bound, narrowed the list as if it were an "And" term.
3. Same for `cold resistance` → "+#% total to Cold Resistance  pseudo". List **88 items**, bar `… (has:pseudo.total_fire_res or has:pseudo.total_cold_res)`.
4. Typed `60` in the group's "min". **The group turned red and was dropped.** A red line appeared above the list: "Weighted Sum is not run, so this list leaves it out: A weighted sum, run only where every stat has the same weight and only the group has a bound; any other shape is not run. unsupported whole: its filter `stats.1.0` is no line". Under each stat: "its group `stats.1` translates whole or not at all, and is unsupported". The list went back to **132** — the rings-and-life result, the resistance ask silently gone except for that red line.
5. Guess 1: weights were blank, so I typed `1` in both "weight" boxes. No change; same message.
6. Guess 2: "is no line" made me think pseudo stats are not allowed in a sum. Removed the pseudo fire line ("×", button named "Remove +#% total to Fire Resistance"), added "+#% to Fire Resistance  explicit" (typed, Down, Enter), weight `1`; removed the pseudo cold line. Now the group ran: "No item matches this search.", "0 items", bar `… sum(line("#% to Fire Resistance" source=explicit).arg1)>=60`. Under the explicit line: "Explicit modifiers, crafted and fractured ones among them, as the site counts them."
7. Added "+#% to Cold Resistance  explicit" (Enter with the weight blank): red again, now "unsupported whole: its filter `stats.1.1` has no weight". Typed `1` in its weight: **4 items**.

**Result.** **4 rings**, from "4 items" in the bottom bar and "Search 1 [4]". Bar: `category="accessory.ring" rarity=rare pseudo.total_life>=70 sum(line(("#% to Fire Resistance" source=explicit) or ("#% to Cold Resistance" source=explicit)).arg1)>=60`. The list gained a fourth column titled with that whole `sum(line(…))` expression (cut to "sum(lin…"). Rows: "Honour Hold Sapphire Ring" 140 / 83; "Gloom Spiral Sapphire Ring" 79 / 111; "Blood Coil Unset Ring" 75 / 93; "Tempest Turn Two-Stone Ring" 79 / 60. I checked "Gloom Spiral": its card has "+57% to Fire Resistance", "+54% to Cold Resistance" (explicit) and "+27% to Cold Resistance" (implicit, not counted) — 111 agrees with explicit-only.

**Taking a line out.** Removed the explicit cold line ("×"). List: "No item matches this search.", **0 items**, bar back to the fire-only sum. The card kept showing "Gloom Spiral", which was no longer in the list. I then put the cold line back (weight blank → red again until I typed `1`; I reached the weight box with Tab Tab from the min box) and it returned to 4.

**Did the list follow me?** Yes, each change re-ran in 2–3 s, with no sign it was working; once a screenshot taken straight after Enter still showed the form without the new line while the page (JavaScript tool) already had it.

**What the form told me about how it read my ask.** The bottom bar is the clearest: it spells out every search in the tool's language. The rules for a weighted sum are said, but only after you break them, and in words that need the source to read ("`stats.1.0` is no line", "translates whole or not at all"). Nothing says pseudo stats cannot go in a sum; nothing says a blank weight is not 1 (on the trade site a blank weight counts as 1 — my knowledge). And the trade site's own way — "+#% total to Fire/Cold Resistance" pseudo lines in a weighted sum — is exactly what this window will not run, while explicit-only lines miss "+#% to all Elemental Resistances" and "to Fire and Cold Resistances" rolls a player would count.

**Getting back.** I did not leave the search; the address's `#` now holds the whole form (`"form":{"2.min":"70","3.min":"60","6.weight":"1","8.weight":"1",…}`, JavaScript tool).

### T5 — Yes, no, and a slip

On the T4 rings search (4 items). Values set with `form_input` on "Miscellaneous" → "Corrupted"; results read with the JavaScript tool (bottom bar, `#says`, rows) and screenshots.

- **Corrupted "Yes"**: "No item matches this search." in red above the list; "0 items"; bar `category="accessory.ring" rarity=rare is:corrupted pseudo.total_life>=70 sum(…)>=60`. (Earlier, in T2, "Yes" on amulets gave 266, so the control works; these four rings are just not corrupted.)
- **Corrupted "No"**: "4 items", bar `… -is:corrupted …`, the same four rings.
- **Back to "Any"**: "4 items", the `is:corrupted` term gone from the bar.

**A non-number where a number belongs.** Selected the "70" in the life line's "min" (triple-click) and typed `seventy`. The box and "max" turned red; under them: "A part of the search this build does not know is reported by name and not run. `min` is "seventy", not a number". Above the list, in red: "+# total maximum Life is not run, so this list leaves it out: A part of the search this build does not know is reported by name and not run. `min` is "seventy", not a number". **The list did not stop: it ran without the life line and grew to 27 items**, the life column vanished, bar `category="accessory.ring" rarity=rare sum(…)>=60`. A player who misses the red line now has 27 rings, with no life limit at all, that they did not ask for — and the life column that would show it is gone. I typed `70` back: 4 items.

**Half of something in the window's own text.** In "Query" (the box I take to be the tool's language; it says nothing about itself) I typed `ilvl>=` — a word I read off the bottom bar's pattern, cut short. A red-edged note appeared under the box: "expected a value: a word, a number, a range or a quoted string, found the end of the text". This time **the list froze**: rows greyed (class `refused`, JavaScript tool), the tab lost its count ("Search 1" with no number), the bottom bar still said "4 items" and the old query. While the Query was refused, I typed `Gloom Sp` into "Name": nothing happened — the whole search stayed frozen until I cleared the Query. (My first try to clear it, Cmd+A then Delete, did not clear it; six Backspaces did.) Then "Name" ran: "1 item", bar `(name:"Gloom Sp" or typeline:"Gloom Sp") (category=… )` — so "Name" matches part of a name. Clearing "Name" with Backspace left a stray "p" at first ("3 items", `(name:p or typeline:p)`); End + Backspace cleared it: 4 items.

**Two kinds of slip, two behaviours**, and the page does not say why: a bad number drops its line and runs a *wider* search; a bad query keeps the old list, greyed, and blocks every other change.

**Getting back.** Every change was undone by putting the old value back, and the list returned to the same 4 rings each time.

### T6 — The list's columns

**The search.** The rings search from T4 (gear: rare rings, total life ≥ 70, fire+cold explicit sum ≥ 60), 4 items. I did not make a separate gear search for this, so that T7 could start its second search on a clean slate.

**What columns, and why I think so.** (JavaScript tool reading the heads' `title`.) "Name", "Price", "+# total maximum Life", and `sum(line(("#% to Fire Resistance" source=explicit) or ("#% to Cold Resistance" source=explicit)).arg1)`. Across T1–T4 I saw "Name" and "Price" always; "Stack Size" when no stat was asked; and one column per stat line or group as soon as it had a bound, removed when it was not run (T5). So: the list shows the values the search asked about. The sum column's head is the raw query expression; on screen it is cut to "sum(lin…".

**Adding a column by name.** The box "Add a column…" at the right end of the heads. Clicked it, typed `item lev`. A list dropped under it (screenshot): "Item Level  filter", then "+# to Level of all Fire Skill Gems if 6 Warlord Items are Equipped  explicit", "+# to Level of all Physical Skill Gems if 6 Elder Items are Equipped  explicit", … — filter names first, then stat lines, each tagged with its kind. Pressed Enter: a column "Item Level" with a "×" (button "Remove the column Item Level") appeared. The list scrolled itself sideways so the first letter of "Name" was cut ("ame") and the place counts at the far right went off-screen; there is a sideways scroll bar at the bottom of the list.

**Ordering.** Switched to "By Item" so the four rings sit in one group ("All Items" 4), then clicked the "Item Level" head (`computer` click):
- First click: order 85, 85, 83, 83 ("Gloom Spiral", "Tempest Turn", "Honour Hold", "Blood Coil"). The head's text became "Item Level ▼" (JavaScript tool) — **but on screen the head is cut to "Item …" and the arrow cannot be seen.**
- Second click: "Item Level ▲", order 83, 83, 85, 85 ("Honour Hold", "Blood Coil", "Gloom Spiral", "Tempest Turn").
- Clicked "Name": "Name ▲", rows A→Z: "Blood Coil Unset Ring", "Gloom Spiral Sapphire Ring", "Honour Hold Sapphire Ring", "Tempest Turn Two-Stone Ring"; the arrow left "Item Level".
- Clicked "Price": nothing changed; "Price" is the one head without the `orders` class. Nothing on screen says it cannot be ordered.
- Removed my column with its "×": back to the four columns, order by Name kept.

**What the price column says.** For these four rings: nothing. Elsewhere (screenshots, T2/T3) it showed "10 chaos b/o · …", "1 facetors · game", "8888 chaos · ga…" — always cut off, and "facetors" I do not know as a currency (see "The tool's own words"). Items in tabs named "~price 4444 chaos (Remove-only)" or "~price 222 divine (Remove-only)" showed no price, while "~price 8888 chaos" (not remove-only) did. I come back to price in T10.

**Where the window let me name a value.** Only the "Add a column…" box. The heads themselves cannot be renamed, and there is no column menu.

**Getting back.** The list kept the "By Item" view and the Name order after the column went; I left it so for T7.

### T7 — More than one search

**Naming the first.** Double-clicked "Search 1" in the top strip (as its tooltip says): it became an edit box with the name selected. Typed `Life rings`, Enter. Tab now "Life rings [4]".

**The second.** Clicked "+" (tooltip "Add a search"). A tab "Search 2 [43433]" opened and became current, with an empty form, "By Tab" view, no card, the whole Standard league. Same league as the first — the league drop-down is shared, not per search. Opened "Type Filters" → Item Category "Skill Gem" (`form_input`); opened "Miscellaneous" (my first click on it landed while the form was still re-drawing and missed) → typed `20` in "Gem Level" "min". Under it: "A gem's level as displayed." Result: **1014 items**, bar `category="gem.activegem" level>=20`, a column "Gem Level" (cut to "Gem Le…") with 20s and 21s. Clicked the tab, pressed F2: edit box; typed `Gems 20+`, Enter. Clicked "Withering Step" so the search had a picked card ("Level: 20 (Max)", … "Gems, x 12, y 0").

**Moving between them.** (`computer` clicks on the tabs, screenshots.) Each search kept its own: form values and open folds, view ("Life rings" in "By Item", "Gems 20+" in "By Tab" — the View drop-down follows the search), order ("Name ▲"), columns, and picked card ("Gloom Spiral Sapphire Ring" / "Withering Step"). Only the current tab shows its count: the other reads just "Life rings" or "Gems 20+" with no number. The form column's scroll position was not kept; it came back at the top.

**Opening the address again.** Read the address with the JavaScript tool (`location.href`; the pane shows it as `#REDACTED`) and opened it in a new pane tab (`preview_start`). After about 3 s: league "Standard (pc)", both tabs "Life rings" and "Gems 20+ [1014]", "Gems 20+" current with "Withering Step" picked and its card shown, form as left. Switching to "Life rings": "By Item", "Name ▲", 4 rings, "Gloom Spiral" card, Type Filters / Miscellaneous / Stat Filters open, life min 70, both weights 1 (JavaScript tool). **Everything came back** that I checked. What did not: the list's sideways scroll and the form's scroll position. The address carries all of it in its `#` fragment as URL-encoded JSON (~2,000 characters), including names I typed.

**Closing one.** In the new pane tab, clicked "×" on "Gems 20+". It went at once — no question, no undo. "Life rings [4]" stayed exactly as it was (form, view, order, card). The address dropped the closed search. The pane's Back had nothing to go to ("no back history"): the window rewrites its address in place, so the only way back to a closed search is a copy of the old address — which here still sat in my first pane tab, now out of step with the second. Nothing warns that two copies of the window are two separate states.

### T8 — The window's own language

**Where the window tells you about it.** I looked for any help (JavaScript tool: no dialog, no `<details>`, no link or button whose name mentions help, syntax, language or query; no tooltip on "Query"; no placeholder). The "Query" box carries only its label. What teaches the language is:

1. **The bottom bar** (`<code id="query">`, `computer` screenshots and JavaScript tool): every form change is echoed there in the language. From it I learned `category="accessory.ring"`, `category=map`, `rarity=rare`, `is:corrupted`, `-is:corrupted`, `has:pseudo.total_life`, `pseudo.total_life>=70`, `level>=20`, `name:"…"`, `typeline:"…"`, `or`, parentheses, and `sum(line(("#% to Fire Resistance" source=explicit) or (…)).arg1)>=60`.
2. **The refusals under the box**, which appear only once you get something wrong (T5: "expected a value: a word, a number, a range or a quoted string, found the end of the text"; here: "`>=` compares with a number"; and the list of fields below).

**One thing the form cannot ask.** The form takes one Item Category. In a new search ("+", "Search 3") I typed in "Query":
`(category="accessory.ring" or category="accessory.amulet") pseudo.total_life>=100`
Result: **54 items**, bar the same text, a column "pseudo…" (title `pseudo.total_life`, the raw word, where the form's column said "+# total maximum Life"), rings and amulets mixed, grouped by tab. The form's own Item Category stayed "Any" — the form does not show what the query asks.

**One thing together with the form.** Set "Item Rarity" in the form (`form_input`). Bar: `rarity=unique ((category="accessory.ring" or category="accessory.amulet") pseudo.total_life>=100)` → **0 items**; with "Rare": `rarity=rare ((…) pseudo.total_life>=100)` → **54 items**. The form's terms are put in front and the query is bracketed and ANDed with them. Then I added `ilvl>=84` (a word I guessed, not one I had seen; it was known): **24 items**, bar `rarity=rare ((…) pseudo.total_life>=100 ilvl>=84)`, a new "Item Level" column.

**A word it did not know.** Appended `sparkle>=1`. The list froze and greyed as in T5, and under the box: "`sparkle` is no field the language knows: text, name, typeline, base, note, rarity, frame, class, category, ilvl, reqlevel, stack, sockets, links, priced, price.amount, price.currency, price.lot, price.side, league, tab, tab.type, tab.public, tab.remove_only, character, container, id, sockets.red, sockets.green, sockets.blue, sockets.white, sockets.abyssal, attacks_per_second, critical_strike_chance, chance_to_block, armour.q20, evasion_rating.q20, energy_shield.q20, ward.q20, armour, evasion_rating, energy_shield, ward, str, dex, int, map_tier, area_level, monster_pack_size, item_quantity, atlas_drops, item_rarity, memory_strands, wings_revealed, wings_revealed.of, escape_routes_revealed, escape_routes_revealed.of, reward_rooms_revealed, reward_rooms_revealed.of, lockpicking, brute_force, perception, demolition, counter_thaumaturgy, trap_disarmament, agility, deception, engineering, resolve, resolve.of, inspiration, aureus, quality, level, experience, stored_experience". **This is the only place the window lists its vocabulary**, and you reach it only by typing a wrong word. It names fields only — not `is:`, `has:`, `line(…)`, `sum(…)`, `source=`, `.arg1`, `pseudo.*`, or what operators exist. It also shows the store knows `sockets` and `links`, which no item card displays (T2). Removing the word brought back 24 items.

**Where I learned each word.** `category`, `rarity`, `is:`, `-is:`, `has:`, `pseudo.total_life`, `level`, `name:`, `typeline:`, `or`, `sum(line(… source=explicit).arg1)`: the bottom bar, after using the form. `ilvl`: my guess, confirmed only by it working (and later seen in the field list). `>=`: the bottom bar. Everything else in the field list: the refusal text.

**Slips on the way** (the pane's, partly): a click on the native "Item Rarity" drop-down did not move focus there, so the word I typed to pick "Unique" went into the Query (`…>=100Unique`), refused with "`>=` compares with a number". Cmd+A did not select the Query's text in this pane and Cmd+End put the cursor mid-text; I cleared the box with repeated Delete/Backspace.

**Getting back.** "Life rings" was untouched in its tab throughout.

### T9 — By keyboard, and smaller

**Keys in the list** (Search 3, "By Tab", 24 items; `computer` key presses, the effect read with the JavaScript tool: focused element, the row with class `picked`, the card's name, the list's scroll).

| Key | What it did |
|---|---|
| Down | Picked the next **item** row and showed its card; it **skips tab rows** ("Morbid Knot Moonstone Ring" → "Woe Torc Citrine Amulet", jumping the "Cem Stuff 1 (Remove-only)" row between them). |
| Up | Picked the previous item; at the first item it stayed. |
| End | Picked the last row ("Blood Spiral Bone Ring") and scrolled to it. |
| Home | Picked the first item ("Corpse Band Two-Stone Ring") — but scrolled so that its tab row "Winter Orb (Remove-only)" sat just above the top, out of sight. |
| PageDown | Jumped about a screen down (to "Death Scarab Agate Amulet") and showed its card. |
| Left, Right, Space, Enter | Nothing I could see. **No key opens or closes a tab row**; tab rows cannot be reached by arrows at all. |

**Moving between places by Tab** (focused element read after each press): list → "Add a column" → (wraps to the top) "League" drop-down → "View" drop-down → "Life rings" search tab → "Close Life rings" → "Search 3" tab → "Close Search 3" → "Add a search" → "Tab" → "Name" → "Query" → "Type Filters" fold (a button with `aria-expanded="true"`) → the fold's controls and the other folds in order. Shift+Tab walks back. **Enter on a focused search tab switches to that search**; F2 renames it (T7). The item card in the right column is never focused, so a keyboard user cannot scroll a long card. Native drop-downs: a click on "Item Rarity" did not move focus there in this pane (T8), so I could not test picking options by typing.

**Smaller** (`resize_window`; the pane lets me set a size, and I reset it to "desktop" after).
- **480 × 768** (the pane treats anything under 768 wide as a phone): the page laid itself out 980 px wide anyway (JavaScript tool: `innerWidth` 980, body `overflow: hidden`), and the pane showed only its left part: the form and part of the list ("Name", "Price"). The item card, the "+" (Add a search), most of the search tabs ("Searc…" cut) and the right of the bottom bar were off-screen and the pane would not scroll there. Partly a pane effect; I would not bet on what a real narrow desktop window does.
- **768 × 768**: everything is still on screen, but the form column shrinks to 150 px while the card keeps 260 px: "Item Category" reads "An", "Item Rarity" "Ra", the Query box shows one short word per line ("(ca / teg / ory"), the hints wrap to one word a line. The list gets 358 px; names are cut ("Corpse Band Two-Stone…"). The bottom bar's query is cut at the right edge.
- **1024 × 360**: the three columns each scroll on their own (form 478/303 px, list 947/303, card 316/303, all `overflow-y: auto`), so everything is reachable by scrolling each column; the item card is cut at the bottom and has to be scrolled by mouse.

**Getting back.** After the resizes the window came back as it was at the full size.

### T10 — What it will not do

I looked over every button and link on the page (JavaScript tool: the only buttons are the search tabs' close "×", "Add a search", the ten fold buttons, the stat/group "×" and "Remove the column …"; no links) and searched the page's text for "fetch", "refresh", "update", "reload", "copy", "clipboard", "send", "sync", "read-only" — none appear. The tab title is just "Acquisition".

- **Fetch my stash again from here?** The window says nothing at all. No button, no "last updated" time, no word that it only reads. The only place that says the tool sends nothing to the game is `HELP.txt` ("reading this computer's store and sending nothing to Path of Exile"); the window itself never says it, nor how old the store is (the brief says 2026-11-29; the page shows no date anywhere I found).
- **Set a price on an item?** The window shows prices but gives no way to set one, and does not say so. "Miscellaneous" has "Priced" Any/Yes/No (no hint under it). A new search ("+", "Search 4") with "Priced: Yes": **554 items**, bar `has:priced`. The Price column (cut to "10 chaos b/o · …" on screen) holds, by the JavaScript tool: "10 chaos b/o · manual · from tab/pc/439cdc05be", "3 chaos · manual", "99 chaos · manual", "2 divine b/o · m…". Clicking a priced item ("Kikazaru Topaz Ring", "3 chaos · manual"): **the card shows no price at all** — only the list column does. Nothing is clickable in the price cell. Right-click on a row gives the browser's own menu only (it selected the word under the pointer); no menu of the window's.
- **Copy an item's text to paste elsewhere?** No copy button, no menu. With an item picked and the list focused, Cmd+C gave no sign of anything (no message; I could not read the clipboard from the pane, so I do not know whether anything was copied). The card's text can be selected with the mouse (`user-select: auto`), which would copy the card as shown — not the game's own item-text format a player pastes into trade tools (my knowledge of the game).

**Getting back.** Search 4 sits beside "Life rings" and "Search 3"; nothing was lost.

### T11 — As a player

1. **See an item's sockets and links, and where a worn item is worn.** No card shows sockets or links (T2), though the query language knows `sockets` and `links` (T8). A character's items come as one flat list with gems loose among gear and "x 10, y 0" for the place, never "Weapon" or "Ring 2". Checking a 6-link or a build's setup is impossible from the card.
2. **Find a tab or a character by what it is, and tell same-named tabs apart.** Characters are not marked as characters, the ~30 "Heist (Remove-only)" tabs cannot be told apart, some sub-places are named by hex ("267c92b402"), and no key jumps to a tab by name in the browse view. The form's "Tab" box does filter by place name — tested at the very end in Search 4 (Priced: Yes): typing `Maps` gave "5 items", bar `(tab:Maps or character:Maps) has:priced`, places "Maps (Remove-only)" › "1 (Remove-only)" — but it has no hint saying it also matches characters, and I found it only after T1, where it would have been the quickest way to a maps tab. The browse list is 402 places long.
3. **Act on what I find: copy the item, price it, or bring the stash up to date.** None of these is offered or explained (T10). Even the price the window holds is hidden from the card and cut off in the list. And the trade-site habit for resistances — pseudo "total" lines in a weighted sum — is refused (T4), so the commonest gear search a player makes needs the explicit lines and misses all-res and dual-res rolls.

## Faults, worst first

1. **A stat line the window cannot read is silently dropped and the search widens.** — T5: typing `seventy` in the life "min" made the list run without the life line: 132 → 27 rings, life column gone. Only a red line above the list says so ("+# total maximum Life is not run, so this list leaves it out: …"). Should have: refused the search and kept the last list, as the Query box does for its own errors.
2. **The trade site's weighted sum of pseudo resistances is refused, and the group then drops out of the search.** — T4: "+#% total to Fire/Cold Resistance" (pseudo) in a "Weighted Sum" with min 60 → "Weighted Sum is not run, so this list leaves it out: … unsupported whole: its filter `stats.1.0` is no line"; list fell back to 132. Explicit lines work, but miss all-res/dual-res rolls. Should have: run pseudo lines in sums, or said before the fact which lines a sum accepts.
3. **Blank weights are not taken as 1, and the message names internal keys.** — T4: "its filter `stats.1.1` has no weight", "its group `stats.1` translates whole or not at all, and is unsupported". Should have: count a blank weight as 1 (the trade site's behaviour, my knowledge), and name the line by its text.
4. **Item cards show no sockets or links.** — T2: rare gloves, unique sword: no socket line, though the language knows `sockets` and `links` (T8). Should have: the socket line the game and trade site show.
5. **Worn items show "x 10, y 0", not the slot; characters are not marked; socketed gems are loose rows.** — T1/T2: "gerwaranger, x 10, y 0" for a worn two-hand sword. Should have: "Weapon 1", a "Characters" heading, gems under their item.
6. **Sub-places named by hex.** — T2: "~price 4444 chaos (Remove-only) / 267c92b402", "Uniques (Remove-only)" › "2b7fd8ef29". Should have: a name a player can find in the game (or "page 1").
7. **The query language is documented only by its error message.** — T8: the field list appears only after typing an unknown word; the Query box has no label beyond "Query", no hint, no example. Should have: a hint or help line under the box.
8. **Price is hidden from the card and cut off in the list.** — T10: "Kikazaru Topaz Ring" card has no price; list cell reads "10 chaos b/o · …"; Price cannot be ordered and nothing says so (T6).
9. **The list lags the form with no sign of work.** — T1, T3: 2–4 s after each change with the old list shown; after typing `70` the list showed the `>=7` result while the box read 70.
10. **The sort arrow is cut off in a narrow column head.** — T6: "Item Level ▼" displayed as "Item …".
11. **A refused Query freezes every other change in that search.** — T5: while `ilvl>=` was refused, typing in "Name" did nothing. Reasonable, but nothing says the rest of the form is on hold.
12. **The stat suggestion list opens below the window's edge.** — T3: with the form scrolled to "Add a stat…" at the bottom, only the first of 51 suggestions was visible.
13. **Closing a search is instant with no undo and no history.** — T7: "×" on "Gems 20+" removed it; Back had "no back history".
14. **Keyboard: tab rows cannot be reached or opened by keys; the card cannot be focused; Home hides the first tab row.** — T9.
15. **Drop-downs in the form are read out as "Any".** — T1/T5: `read_page` named all 18 Yes/No drop-downs in "Miscellaneous" (and Item Category / Rarity) `combobox "Any"`, though each carries an `aria-label` such as "Priced" (JavaScript tool). Either the pane's reader or the page is at fault; to me, driving by the accessibility tree, "Corrupted" and "Mirrored" looked the same.
16. **"Stack Size" column holds item counts on tab rows.** — T1.
17. **Total life shows halves** ("101.5" for +92 life, +19 Str). — T3. The game would give 101 (my knowledge).
18. **Half-width layout at 768 px cuts form controls to two letters** ("An", "Ra"). — T9.

## What the help and the window did not say

- What the window contains or how to use it: `HELP.txt` covers only the command's options.
- That the "Query" box is the tool's own language, what its words are, or where to read about it (only the bottom bar's echo and the unknown-word refusal teach it).
- That the form's "Tab" box also matches characters (`(tab:Maps or character:Maps)`), or that "Name" matches part of a name.
- Which of the ten leagues hold items, or how many; why there are two "Standard".
- That the number at the right of a tab row is its item count.
- What "(Remove-only)" means.
- How old the store is, or that the window never fetches.
- Which stat lines a Weighted Sum accepts, that weights must be filled, that pseudo lines are refused there.
- That several form lines are dead ("not run"): "Transfigured Gem", "Imbued Gem", "Unidentified Tier", "Fated", "Foreseeing", "Intangibility", "Alternate Art", "Foil Variation", "Corpse Type", "Scourge Tier" — each says so only in small grey text under it.
- That the whole state lives in the address, so a bookmark or a second tab is a separate copy.
- Any keyboard keys beyond F2 (in the search tab's tooltip).

## The tool's own words

Quoted as the page printed them; I did not understand, or could only guess:

- "(Remove-only)" on most tab names.
- "A pseudo stat this build knows, by its total; any other is not run." — "this build"?
- "A part of the search this build does not know is reported by name and not run."
- "unsupported whole: its filter `stats.1.0` is no line"
- "its group `stats.1` translates whole or not at all, and is unsupported"
- "A weighted sum, run only where every stat has the same weight and only the group has a bound; any other shape is not run."
- "Explicit modifiers, crafted and fractured ones among them, as the site counts them."
- "Which gems are transfigured is not known here; not run." / "No item shows it; not run."
- "1 facetors · game" in the Price column — "facetors" (I do not know it as a currency) and "game".
- "· manual · from tab/pc/439cdc05be" in the Price column.
- "Stack Size: 9548/20" on a Chaos Orb.
- "267c92b402", "2b7fd8ef29" as place names.
- Bottom-bar words: `has:`, `is:`, `line(…)`, `source=explicit`, `.arg1`, `pseudo.total_life`.
- "Weighted Sum v2", "Count", "If" in the group drop-down (I did not try them).

## What I would ask of the tool

- Show sockets and links on every card; name the slot of a worn item; nest socketed gems under their item; mark characters.
- Never widen a search silently: when a line cannot be read, stop and keep the last list, as the Query box already does.
- Accept pseudo "total" lines in weighted sums, and treat a blank weight as 1.
- A short help for the Query language reachable from the box (the field list, operators, an example), not only after an error.
- Show the price on the card and give the Price cell room; say plainly that prices are read-only here.
- Say somewhere on the page that the window reads a local copy, and when that copy was taken.
- A "working…" sign while the list re-runs.
- Give hex-named places a readable name; let same-named tabs be told apart (tab index or colour).
- Undo for closing a search.
- Label the Yes/No drop-downs for assistive tech; let keys open/close tab rows.

## How it felt to wait

- Every change to the form re-ran the list after 2–4 s, with the old list left in place and no sign of work; I learned to wait 3 s before reading. Once the list showed the result for `>=7` while the box already read 70 (T3).
- Choosing "Standard (pc)" took about 2 s with the button only greyed.
- The item card filled about a second after a click; a screenshot straight after sometimes still showed the previous card. Item pictures sometimes appeared a screenshot later than the text.
- Twice a screenshot taken straight after Enter showed the form without the stat line just added, though the page already had it (T4).
- Reopening the address took about 3 s to restore both searches.
- Nothing moved under me otherwise.

## What I read or ran outside the world

Nothing. I read `BRIEF.md`, `HELP.txt` and `desktop.out` with the Read tool and wrote only this file. I did not open the shared notes folder the starting session named. I ran no shell command. All contact with the tool was through the browser pane at the one address (opened twice: once from `desktop.out`, once as its own address with the `#` state, read from `location.href`). The JavaScript tool was used only to read the page (text, attributes, positions, `location.href`); once I defined a small reading helper as a page global (`window.__s`) in T9 before deciding against it — it changed nothing the page shows or does.

## Left out

- I did not try "Weighted Sum v2", "Count", "If", "Not" groups, or any of the Weapon/Armour/Socket/Requirements/Map/Heist/Sanctum filter sections.
- I did not open any league but Standard (pc).
- I did not check whether Cmd+C put anything on the clipboard (no way to read it from the pane).
- T6 used the T4 rings search rather than a fresh gear search.
- I did not count the 132 / 1014 / 554 results myself; those counts are the page's.
- The narrow-width test (T9) at 480 px is confounded by the pane's phone emulation.

## Which answers I would not bet on

- The 480 px result in T9 (pane emulation, not a real narrow window).
- That Cmd+C copies nothing (T10): I saw no sign, but could not read the clipboard.
- 0 unique rings/amulets with ≥100 total life (T8): plausible but not checked.
- That "from tab/…" in the Price column means a price inherited from a tab, and that "~price" tab names are not applied to remove-only tabs: I read this off a few rows only.
- The 402 place rows / 42 characters (T1): my count from the rows the page drew while I scrolled.
- My reading of "`stats.1.0` is no line" as "pseudo lines are not allowed in a sum": it is what made the sum run, but the window never said so.
- Fault 15 (drop-downs read as "Any"): may be how the pane's reader names a `<select>`, not the page.

## Which claims rest on my own knowledge of the game rather than on the tool

- That "(Remove-only)" marks tabs from ended leagues.
- That a tab named "~price 4444 chaos" prices all its items in the game.
- That the trade site counts a blank weight as 1, uses pseudo "total" resistance lines in weighted sums, and shows DPS on weapons.
- That 19 Strength gives 9 life, so 101.5 should be 101.
- That a player expects sockets/links on a card, a slot name for worn items, and a "Map Tier:" line on a map.
- That the game's own copied item text is a format players paste elsewhere.
- That "Standard (poe2)" is the other game and "--realm" pc is the one meant.
- That "facetors" is not a currency I know.


## Last message to the person

The window works: on Standard it showed 43,433 items, and searching from the form, switching between searches, and reopening the address all held up. Each search's whole state lives in the address. These are what will hurt you:

1. **A typo can widen your search without warning.** Type "seventy" where a number goes and the window drops that line and keeps going: 132 rings became 27, with only a red line above the list. Always check the bottom bar. It spells out, in the tool's language, the search that actually ran.
2. **The trade site's usual resistance sum is refused.** "+#% total to Fire/Cold Resistance" (pseudo) lines in a Weighted Sum are rejected, and then the whole group is left out. Use the explicit "+#% to Fire Resistance" lines, put 1 in every weight box (blank weights also fail), and remember those lines miss all-res and dual-res rolls.
3. **Cards leave out sockets, links, the slot a worn item sits in, and the price.** Prices appear only in the list's cut-off Price column. Characters look the same as stash tabs, and some places have hex names like "267c92b402".
4. **The Query language has no help.** You learn it from the bottom bar, or by typing a wrong word, which makes the window list every field it knows.
5. **The page never says that it only reads a stored copy or how old that copy is.** It has no way to fetch, price or copy an item, and it doesn't say so.

Small things: wait about 3 seconds after each change, because the list shows nothing while it re-runs. Closing a search can't be undone. The keyboard can't open or close a tab row. The full report, with quotes and the pane tool behind each one, is in REPORT.md.
