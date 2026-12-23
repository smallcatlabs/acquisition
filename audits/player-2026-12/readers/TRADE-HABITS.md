# The trade site's habits, and what the desktop window does with them

Collected 2026-12-22 from the repository alone. Nothing was fetched, built or run.

Conventions:
- Paths are relative to `/home/tom/src/github.com/smallcatlabs/acquisition-player`.
- `W/` = `crates/acquisition-window/src/`, `P/` = `crates/acquisition-desktop/src/page/`.
- `SHOT nn` = the numbered `.txt`/`.png` in `/home/tom/src/github.com/smallcatlabs/acquisition/runs/overnight-2026-12-22/player-study/shots/`.
- `WF` = `audits/web-form/sitting/README.md`, the owner's sitting at **`acq web`'s pages**, not the desktop window. `W11` = `audits/web-2026-11/sitting/README.md`, also `acq web`.
- `CAPTURE` = `search/trade-query/data/filters-2026-11-17.json`, the site's own filter list.
- "Not recorded here" = I found nothing in the tree. It does not mean the site lacks it.
- **(inferred)** = my reading of code or data. No document says it and no capture shows it.

Verdicts: **meets** (same words, same behaviour), **bends** (present, different), **breaks** (absent or contrary), **n/a** (no meaning in one's own stash).

## 1. The site's habits

### The top of the page

| Site's habit | Source | Window | Window evidence |
| --- | --- | --- | --- |
| A name box with autocomplete of names and bases | The need for a name finder: `decisions/frontends.md`, "Not doing" ("the trade site's bar needs one only because its results wait for a search"). Its position at the top: not recorded here | **Bends.** A "Name" box, second in the form, no suggestions; the list narrows as one types | `W/form.rs` `OWN`; SHOT 20, 23; the finder is declined in the same "Not doing" line |
| The box matches a whole name or a whole base, "never a word of one" | catalogue row `query.term`, `crates/acquisition-search/reference/trade-catalogue-v1.toml:187` | **Bends**, looser: any part of the name or type line matches | `W/form.rs` `OWN` (`name`, `typeline`); SHOT 24 footer `name:supp or typeline:supp` |
| League chooser | "a dropdown filled with the leagues when the page loads, as the site has": WF stop 3. Where it sits: not recorded here | **Bends.** A drop-down in the top bar, "Choose a league", listing only leagues the store holds, so empty before the first fetch; realm in brackets, no counts | `P/index.html:16`; SHOT 03 against 08; #427 in `audits/desktop-2026-11/seat/README.md` |
| Realm choice: PoE 1 PC, Xbox, Sony, eight leagues each on 2026-09-03 | T4, `docs/design/trade-ground-truth.md:130` | **Bends.** No realm control; the realm is part of the league's label, "Standard (pc)" | SHOT 20 |
| Listing status: "Instant Buyout and In Person", "Instant Buyout", "In Person (Online in League)", "In Person (Online)", "Any" | CAPTURE, `status_filters` | **n/a**, absent. The catalogue: "it means nothing in your stash" | catalogue row `query.status` (`:179`); `W/form.rs` drops a group with no input |
| Two modes, search and bulk exchange | page state `tab:"search"` beside `exchange:{want,have}`, `search/trade-query/data/grammar.json:19`; T27, T33 | **n/a**, absent | `P/index.html:13-45` |

### The filter form

| Site's habit | Source | Window | Window evidence |
| --- | --- | --- | --- |
| Groups in this order: Type, Weapon, Armour, Socket, Requirements, Map, Heist, Sanctum, Ultimatum, Miscellaneous, Trade | CAPTURE | **Meets** order and names; Ultimatum and Trade Filters are absent | SHOT 20; C209 (`decisions/frontends.md:23`): the form is made from this capture |
| Which groups start open | CAPTURE marks every titled group `"hidden": true` except Type Filters. **(inferred)** `hidden` means "starts folded", so Type Filters starts open | **Bends.** All ten groups start folded, Type Filters among them | SHOT 20 |
| Labels and choices of each filter | CAPTURE: 94 filters, status included | **Meets** for the 68 whose catalogue row runs | C209; my count over the capture and the catalogue |
| Filters the window shows but cannot run | (window's own) | **Bends.** 15 lines carry a sentence and no input: Damage, Character Class, Map Series, Map Completion Reward, Contract Objective Value, Transfigured Gem, Imbued Gem, Unidentified Tier, Fated, Foreseeing, Intangibility, Alternate Art, Foil Variation, Corpse Type, Scourge Tier | same count; SHOT 24:138-140 |
| Min and max pairs | CAPTURE `minMax` | **Meets**: two boxes, placeholders `min` and `max` | `P/draw.js:247` |
| Drop-downs whose blank choice is "Any" | CAPTURE | **Meets** | SHOT 24 |
| Yes / No / Any on flags | S168, S173 (`search/DIGEST.md:163`, `:168`) | **Meets** | SHOT 24 |
| Mouse-over tips on armour filters and stat groups | CAPTURE `tip`; S41, S57 (`DIGEST.md:58`, `:74`) | **Breaks**: the form draws neither | no `tip` in `W/form.rs`; `W/stats.rs` `KINDS` holds words only |
| Switching one filter or group off without clearing it | site's `disabled` key, catalogue `stats.filter.disabled` (`:1233`). The control's look: not recorded here | **Breaks**: "a blank input is off" | `W/form.rs` doc of `made` |
| "Clear" for the whole form | Not recorded here as a site habit (only a design for `acq web` names one) | No such control; a fresh search is `+`, and closing one cannot be undone | `P/index.html:21-22`; #431 in the seat README |

### Stat filters

| Site's habit | Source | Window | Window evidence |
| --- | --- | --- | --- |
| A stat section, ready with one empty And group | `grammar.json:19`, `stats:[{type:"and",filters:[]}]`. Its place on the page: not recorded here | **Bends.** "Stat Filters" is the last heading, folded, with no group; "Add a stat…" makes an And group by itself | SHOT 20, 25; `W/stats.rs`, `HOLDS_A_PICK` |
| Group kinds And, Not, If, Count, Weighted Sum, Weighted Sum v2; also Crucible Passive Tree Path and Mercenary Skill Group | S41, S57; `grammar.json` stat groups | **Meets** the first six by name; the last two are not offered | `W/stats.rs` `KINDS`; catalogue `:1219`, `:1226` |
| Finder lists pseudo, explicit, implicit, fractured, enchant, crucible; a leading `~` splits words | the owner's description, W11:44 | **Meets**, with one change: an implicit variant stands beside its explicit line. Words match in any order without `~` | module doc, `crates/acquisition-search/src/trade/vocabulary.rs` |
| Finder answers each keystroke "almost instantly" | S168, the owner | **Bends.** Needs two letters, lists 50; a seat found the list opening below the form's edge | `P/find.js`; `W/find.rs:32`; #431 |
| Weighted sum of pseudo totals; a blank weight counts as 1 | T52, `trade-ground-truth.md:444` | **Meets** by the code. The seat saw both refused (#425); `2db7dc95f` changed it since. Not re-checked in a running window | catalogue row `stats.weight` (`:1205`) |
| A bound on a single stat inside a weighted sum | S57 | **Breaks**: such a group is not run, nor one with a weight of 0 or below | catalogue `:1209` |
| Or/and logic across stats only, not across other filters | S169, the owner | **Meets** in the form; the Query box goes further (section 2) | `W/form.rs` `OWN` |

### Asking and reading results

| Site's habit | Source | Window | Window evidence |
| --- | --- | --- | --- |
| Results wait for a search | `decisions/frontends.md`, "Not doing" (name finder). The button's words and place: not recorded here | **Breaks**, on purpose: no Search button, every edit asks at once. The owner on the old app doing this: "really slick, and I want that as well" (W11:40) | `P/index.html:13-45`; SHOT 22 |
| A live search, a separate `/live` view that watches for new listings | `trade.rs:274` strips `/live`; `liveResultTotalLimit` 500, `grammar.json:23` | **n/a.** Not the same thing as the window's filtering as one types | |
| Results default to cheapest first | `grammar.json:16` `default_sort` | **Bends.** Items stand as they lie in the stash; price orders on a click | `W/state.rs:149-167`; SHOT 20 |
| Results as a column of full item cards | Cards: WF stops 5, 12, 13, and the item template extract. The column layout: not recorded here | **Breaks.** One-line rows under tabs; one card at the right, for the picked row only | SHOT 20; `P/draw.js:636-671` |
| Card's contents and order | `search/trade-query/data/item-template-2026-09-12.txt` | **Bends.** Same order for what is drawn; no sockets, links, influence or weapon DPS | `crates/acquisition-search/src/panel.rs`, `TABLE`, `NOT_DRAWN`; seat #424 |
| Price on the card, labelled "Exact Price", "Asking Price" and so on | T28, `trade-ground-truth.md:172` | **Bends.** Price is a column, e.g. "10 chaos · game · site: search"; the card has none beyond the item's note | SHOT 21:82; #431 |
| Seller's name, whisper, travel to hideout | whisper and hideout tokens, `search/trade-query/MANIFEST.md:23`. The buttons: not recorded here | **n/a** | |
| Clicking a number on a card sorts by it | "the site's gesture", `git show 728e6336b:roadmap/briefs/4-full-1-step6-design.md`, line 30 | **Breaks.** Card lines take no click; sorting is by column head: first click, second reverses, third restores | no card handler in `P/listen.js`; `W/state.rs:149-167` |
| "Filter by Item Stats" on each item | WF stop 12 | **Breaks**: absent. Filed "later" as #323 | `P/index.html`; `P/draw.js:636-671` |
| "Copy Item" on each item | WF stop 13 | **Breaks**: absent. Filed "later" as #324; the seat also looked for it (`REPORT-2.md:227`) | same |
| The search is its URL, to keep or share | S56, S175 (`DIGEST.md:73`, `:170`); T39 | **Breaks.** State sits in the page's address, but an app window shows none. Pasted site searches and saved searches are declined here; the terminal has both | `P/ask.js:58`; `decisions/frontends.md`, "Not doing" |
| Trade Filters: Seller Account, Collapse Listings by Account, Listed, Sale Type, Gold Fee, Buyout Price | CAPTURE | **n/a** for five by the catalogue. Buyout Price is also left out; the window has its own "Priced" yes/no and a Price column | catalogue `:1127-1167`; `W/form.rs` `OWN` |

## 2. What the window has and the site has not

"The site has not" rests on the capture and page state above; the site's page itself is not in the tree.

| Thing | What it does | Evidence |
| --- | --- | --- |
| **Tab** line | Narrows to a stash tab or character by part of its name | `W/form.rs` `OWN` |
| **Query** box | Takes the tool's own search language, any and/or nesting. A seat: "it says nothing about itself"; taught only by its refusal | `REPORT-2.md:139`; #426; SHOT 26 |
| The whole search as text in the footer | Shows what the form came to | SHOT 24 |
| **By Tab / By Item** | Items under their places, or one list. Under By Tab, ordering works inside each tab only | `P/index.html:17-20`; `W/state.rs:125-131`; #428 |
| Outline of folders, tabs and characters, with counts | The stash as a tree; counts are matches while a search is on | `W/outline.rs`; SHOT 20 |
| Search tabs across the bar | Several searches at once, each with its count; rename by double-click or F2 | `P/index.html:21-22`; `REPORT-2.md`, "Top bar" |
| Columns that follow the search | Each value the search compares becomes a sortable column | `W/columns.rs`, module doc |
| **Add a column…** | Adds any stat or number field as a column | same |
| One item card in its own pane | Also says where the item is: "Dump, x 0, y 0" | SHOT 20 |
| Own filter lines | Chaos DPS, Priced, Influenced, Enchanted | `W/form.rs` `OWN` |
| Sentences for filters not run | Says why, instead of hiding the filter | C209; SHOT 24:138-140 |
| **Update**, Stop, Sign in, and refresh text | Fetches the player's own items; progress text stands under the bar | `P/index.html:23-28`; SHOT 20 |

## 3. Path of Exile 2

### Recorded

**The game and its players**
- "PoE2 1.0 ships in December 2026 and league names collide across realms": C58, `decisions/store.md:25`.
- The owner puts PoE2's players "at about ten times PoE1's": `audits/player-2026-12/BRIEF.md:26-27` (the brief's paraphrase).

**Its trade site**
- `BRIEF.md:32-34`: "Only the PoE1 trade site has been analysed here; the PoE2 site's search is more limited, and there are no stash endpoints for PoE2 yet."
- T4 (`trade-ground-truth.md:130`): "whether PoE2 has a trade site of its own was not read". The code knows its URLs only to refuse them: "a `/trade2/` URL is the PoE2 site", `crates/acquisition-search/src/trade.rs:279`.
- The refusal's words: "A Path of Exile 2 search is not read: only Path of Exile 1 searches are." (catalogue `:164`; C113). Work on it waits until "PoE2 trade is in use" (`decisions/trade.md:18`).

**What can be fetched**

| Data | PoE2 | Source |
| --- | --- | --- |
| Character list | yes, `/character/poe2` | N41, N42, `docs/design/network-ground-truth.md:803`, `:828` |
| One character | yes, `/character/poe2/{name}`: equipment, jewels, skills, and **no inventory** | N43, `:850` |
| Stash tabs | no | C59, `decisions/store.md:26`; `README.md`, Known gaps |
| League list | no; the route is PoE1 only, so league names come from characters | `crates/acquisition-protocol/src/realm.rs` |

- A sync policy under `poe2` can name characters only: `CLI-REFERENCE.md:460`, `:527`.
- Live contact was made on 2026-09-02: `RUN-LEDGER.md:63-66`.

**What the search assumes is PoE1's**
- `README.md`, Known gaps: "**Path of Exile 2 is partial.** GGG offers no PoE2 stash tabs, so only characters are fetched, and the search's tables cover PoE1, so a PoE2 item's class and totals are undecided."
- The class, category, beast-colour, defence and totals tables name `pc`, `xbox`, `sony` only (`crates/acquisition-search/reference/*.toml`). So does every currency row (`crates/acquisition-plan/reference/currency-v1.toml`).
- A pseudo total on a PoE2 item is neither a match nor a miss but "undecided": "no totals table for realm poe2 (totals v6 covers pc, xbox, sony)", `crates/acquisition-search/tests/pseudo.rs:219-232`.
- PoE2 items do state their class in their own data: S9, `search/DIGEST.md:29`.

**What the window is tested to do**
- It lists a PoE2 league beside the others: `crates/acquisition-window/tests/kept.rs:85`; and opens in one: `crates/acquisition-desktop/tests/launch.rs:198`.
- A seat saw "Runes of Aldur (poe2)" and "Standard (poe2)" in the chooser: `audits/desktop-2026-11/seat/REPORT-2.md`, "Middle column".
- The card's table has places for rune, bonded and desecrated lines; granted skills and gem sockets are not drawn: `crates/acquisition-search/src/panel.rs`, `TABLE`, `NOT_DRAWN`.

### Inferred: what a PoE2 player would see today

No capture shows the window in a PoE2 league; each line is from code.

- The same PoE1 form, with Map, Heist and Sanctum groups. `W/form.rs`, `W/stats.rs` and `W/find.rs` never mention a realm.
- Characters in the outline and no stash tabs.
- Choosing an Item Category or a pseudo total finds nothing, and the list says only "No item matches this search." (`W/window.rs:684`). The search knows the items were undecided; the word appears nowhere in the window's code.
- Likely to work: Name, Tab (a character's name), rarity, item level, quality, requirements, flags, and stat lines whose text matches a PoE1 stat.

## 4. The owner's own words

### The trade site as the model

- "my muscle memory and search skills are highly adapted to the trade site ... I will be gently steering us towards those familiar features and patterns." (W11:36)
- "this look much more like the familiar trade site … so i expect it to operate like the trade site" (WF stop 1, line 22; of `acq web`)
- "it would be nice for the styling, colors, layout, and other UI elements to match the trade site more. This isn't strictly possible because we do more than the trade site, and we show more, but I'd like it to be a guiding direction." (WF stop 14, line 35)
- "The styling and format of the pages is still spartan compared to the trade site." (`audits/web-2026-11/spike/README.md:376-377`)
- "The trade site lets me select yes/no/any for binary flags. It's stat field's autocomplete distinguishes implicit, explicit, pseudo, fractured, and other modifier types. The stat field autocomplete is also almost instantly responsive to keystrokes and lists autocomplete options that makes sense in an order that makes sence. The c++ mod search box is terrible by comparison on both fronts." (S168, `search/DIGEST.md:163`)
- "Being able to use a trade search query against my stash would be fantastic … or even a basic copy/paste." (S179, `DIGEST.md:174`)

### Where the site is not the model

- "The trade site allows that kind of logic, but only for stat modifiers, not for any of the other search fields, so I can't ask for something like "(Armour > 1000) OR (Required Level < 80)"." (S169, `DIGEST.md:164`)
- "A stash tab is a thing I browse." (W11:37)
- "I wanted the output to be sortable by the characteristics of the search" (W11:39)
- "Once I click a search, I mainly want to see the results table" (WF stop 6, line 27)

### The C++ app as the model

- Of results changing as one types: "really slick, and I want that as well"; and "Seeing the live count change would have been useful." (W11:40)
- "I am used to scrolling hundred or thousands of items in the c++ Qt TreeView window. People who've used acquisition before will expect this, too." (W11:64-66)
- "I feel like we have line of sight to feature parity and beyond with the c++ app." (`audits/desktop-2026-11/spike/README.md:27-28`)
- 2026-12-22, the latest word: it "was not exactly usable, had zero documentation, and no video tutorials", so its value as the model is "less than it would seem". (`audits/player-2026-12/BRIEF.md:28-30`)
- Paraphrased in code as the owner's direction: "never the C++ app's columns copied" (`W/columns.rs:1-3`).

### What a player expects

- "I'd guess that 90-99% of players only have one account." (W11:45)
- The window's text "is probably only comprehensible to you and me. It will make normal users confused and cause their eyes to glaze over." (`BRIEF.md:15-16`)
- "I actually wasn't able to figure out if I needed to run a command line." (`BRIEF.md:19-20`)
- "Players know the concepts of the two games and of the trade sites." (`BRIEF.md:31`, the brief's paraphrase)

## 5. What the repository does not record

- Where anything sits on the site's page: name box, league chooser, Search, Clear, stat section, results.
- The words on its Search, Clear, live-search, whisper and travel buttons.
- Whether `hidden` in the capture means "starts folded".
- Any picture of the site. Page saves were kept out of git and are not on this machine.
- Anything about the PoE2 site's form, filters, stat list or leagues, beyond the owner's "more limited".
- The window drawn in a PoE2 league.
- Issue texts: I did not read GitHub. Fates marked #nnn come from the audits' tables and may have moved.
