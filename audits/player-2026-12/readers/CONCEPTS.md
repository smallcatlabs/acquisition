# Concepts a person meets in the desktop window

Read from the worktree `acquisition-player`, branch `study/player`; paths are relative to its root. `NN-….txt` is a capture under `runs/overnight-2026-12-22/player-study/shots/`.

**How it was counted.** One row is one word (or one inseparable set, such as the job states) that a person must interpret; a word is counted once however many surfaces use it. The class is a judgement of where a Path of Exile player would know the word from; it was not tested on a player. "shown" means the quote is in a capture; without it, the quote was read in the source only (a tooltip, a rarer state, or text not captured). Lower-case tags, templates and strings split over two source lines are cited at the line that holds them.

**Capture caveats.** The captures ran against the mock with `--no-window` and `ACQ_NO_KEYRING` set. So the keyring warning (and with it `keyring`, `daemon` and `session` in the login line), `provider mock`, and "(this window opens no browser…)" are not what every real first run shows. An ordinary run says "(asked your system to open it in your default browser; if no page appears, open the link above yourself)" (`crates/acquisition-verbs/src/login.rs:246`). The `ACQ_PROVIDER=… ACQ_STORE_DIR=…` prefix is printed in every world (`crates/acquisition-verbs/src/frontend.rs:513`).

## A. The concepts


### `nowhere`: the tool's own, or a word a player would not know in this meaning (51)

| # | word | where | quoted example | source | class | note |
|--|--|--|--|--|--|--|
| 67 | store | notice, login line, help, README | This store holds no league of items for NewPlayer. | `crates/acquisition-verbs/src/frontend.rs:534`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` | The folder of files on this computer. A player's "store" is the microtransaction shop. |
| 68 | hold / held | notice, help, README | This store holds no league of items for NewPlayer. | `crates/acquisition-verbs/src/frontend.rs:534`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` | "holds" = has been fetched and is on this computer. |
| 69 | provider | login line | (provider mock) — click Sign in | `crates/acquisition-verbs/src/fault.rs:374`; shown `01-empty.txt:2` | `nowhere` | Which server is asked: ggg, or the built-in stand-in. |
| 70 | realm / pc | bar, help, README | Standard (pc) | `crates/acquisition-desktop/src/page/draw.js:68`; shown `07-after-first-round.txt:3` | `nowhere` | pc, xbox, sony or poe2. |
| 71 | keyring | login line | keyring unavailable: disabled by ACQ_NO_KEYRING | `crates/acquisition-verbs/src/login.rs:255`; shown `03-signed-in-nothing-fetched.txt:11` | `nowhere` | The system's password store. Seen because the capture disabled it. |
| 72 | daemon | login line, README | session will not survive a daemon restart | `crates/acquisition-verbs/src/login.rs:255`; shown `03-signed-in-nothing-fetched.txt:11` | `nowhere` | The background program that talks to GGG. |
| 73 | sync policy | notice, help, README | The account's sync policy names the leagues to keep | `crates/acquisition-verbs/src/frontend.rs:534`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` |  |
| 74 | keep (a league) | notice | names the leagues to keep | `crates/acquisition-verbs/src/frontend.rs:535`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` | = have refreshed; nothing is refreshed on a schedule. |
| 75 | fetch | notice, refresh lines, README | fetches that league's items | `crates/acquisition-verbs/src/frontend.rs:535`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` | One request to GGG for a tab or list; a refresh is many. |
| 76 | acq (the terminal program) | notice, help, README | acq policy --account NewPlayer | `crates/acquisition-verbs/src/frontend.rs:616`; shown `03-signed-in-nothing-fetched.txt:36` | `nowhere` | A second program beside the window. |
| 77 | (the league the window) stands in | refresh lines | the league the window stands in | `crates/acquisition-desktop/src/main.rs:140`; shown `04-update-with-no-league.txt:12` | `nowhere` | = the one chosen in the bar. |
| 78 | revision | terminal answer (path), refresh lines when refused | --if-revision 0 | `crates/acquisition-verbs/src/frontend.rs:648` | `nowhere` |  |
| 79 | policy version | terminal answer (path) | {"version":3,"realms" | `crates/acquisition-verbs/src/frontend.rs:629` | `nowhere` |  |
| 80 | max_age_seconds | terminal answer (path) | "max_age_seconds":3600 | `crates/acquisition-verbs/src/frontend.rs:629` | `nowhere` | Later on screen as "under 1h". |
| 81 | apply / applying | refresh lines, README | applying 9 requests as job 5 | `crates/acquisition-verbs/src/words.rs:530`; shown `10-update-running.txt:12` | `nowhere` | "since the apply started": a noun as well. |
| 82 | request | refresh lines | applying 9 requests as job 5 | `crates/acquisition-verbs/src/words.rs:530`; shown `10-update-running.txt:12` | `nowhere` | One question to GGG; one tab, sub-tab, character or list. |
| 83 | job | refresh lines | job 5 done: 9 requests (jobs 6–14), 9 done | `crates/acquisition-verbs/src/words.rs:753`; shown `11-update-round2-done.txt:14` | `nowhere` | Both the whole refresh (job 5) and each request in it (jobs 6–14). |
| 84 | response (recorded) | refresh lines | 9 responses recorded | `crates/acquisition-verbs/src/words.rs:878`; shown `11-update-round2-done.txt:15` | `nowhere` |  |
| 85 | location | refresh lines | +30 added at 6 locations since the apply started | `crates/acquisition-verbs/src/words.rs:886`; shown `11-update-round2-done.txt:15` | `nowhere` | A stash tab, a sub-tab or a character. |
| 86 | plan / planned | refresh lines | 7 requests more are planned now | `crates/acquisition-verbs/src/words.rs:914`; shown `11-update-round2-done.txt:16` | `nowhere` |  |
| 87 | reveal | refresh lines | what this apply revealed | `crates/acquisition-verbs/src/words.rs:915`; shown `11-update-round2-done.txt:16` | `nowhere` | Sub-tabs learned of only by fetching their parent; needs another Update. |
| 88 | substash | refresh lines | unique tab's substashes | `crates/acquisition-verbs/src/words.rs:915`; shown `11-update-round2-done.txt:16` | `nowhere` | GGG's API word for a sub-tab of a map or unique tab. |
| 89 | stale | refresh lines | what went stale since | `crates/acquisition-verbs/src/words.rs:916`; shown `11-update-round2-done.txt:16` | `nowhere` |  |
| 90 | covered entry | refresh lines | left: nothing — every covered entry is fresh | `crates/acquisition-verbs/src/words.rs:910`; shown `12-update-round3-done.txt:16` | `nowhere` | A tab, sub-tab or character the policy names. |
| 91 | fresh | refresh lines | covered entries are fresh (under 1h) or do not need fetching | `crates/acquisition-verbs/src/words.rs:488`; shown `13-update-round4.txt:12` | `nowhere` | Fetched more recently than the policy's age. |
| 92 | facts | refresh lines | facts: stash listed 27s before the plan | `crates/acquisition-verbs/src/words.rs:251`; shown `13-update-round4.txt:13` | `nowhere` | What has been fetched. |
| 93 | listed / listing | refresh lines | stash listed 27s before the plan; characters listed 26s before the plan | `crates/acquisition-verbs/src/words.rs:259`; shown `13-update-round4.txt:13` | `nowhere` | When the list of tabs or characters was fetched. Not a trade listing. |
| 94 | container | refresh lines | 1 folder — container only | `crates/acquisition-verbs/src/words.rs:385`; shown `13-update-round4.txt:14` | `nowhere` |  |
| 95 | … waits | refresh lines | next in ~295s (stash waits) | `crates/acquisition-verbs/src/words.rs:687`; shown `31-update-waiting.txt:13` | `nowhere` | GGG's rate limit is the cause; the line does not name it. |
| 96 | not run | form, notice | Which gems are transfigured is not known here; not run. | `crates/acquisition-search/reference/trade-catalogue-v1.toml:895`; shown `24-type-and-misc-open.txt:140` | `nowhere` | The filter has no effect. |
| 97 | not read | form | A foil's variation is not read; not run. | `crates/acquisition-search/reference/trade-catalogue-v1.toml:1089`; shown `24-type-and-misc-open.txt:223` | `nowhere` | The tool does not get this from GGG's data. |
| 98 | query language (field:value, or) | footer | name:supp or typeline:supp | `crates/acquisition-window/src/form.rs:176`; shown `23-name-typed.txt:50` | `nowhere` | The footer prints what the form means in it. |
| 99 | typeline | footer | name:supp or typeline:supp | `crates/acquisition-window/src/form.rs:176`; shown `23-name-typed.txt:50` | `nowhere` | GGG's API word for the base-type line. |
| 100 | term | form, notice | whitespace separates terms | `crates/acquisition-search/src/parse.rs:737`; shown `26-query-mistyped.txt:19` | `nowhere` |  |
| 101 | game (who set the price) | list (Price cell) | 10 chaos · game · site: search | `crates/acquisition-plan/src/listing.rs:520`; shown `21-by-item.txt:82` | `nowhere` | **Different meaning**: the price comes from the item's note or tab name; the other value is `manual`. |
| 102 | site: search | list (Price cell) | 10 chaos · game · site: search | `crates/acquisition-search/src/words.rs:1536`; shown `21-by-item.txt:82` | `nowhere` | The trade site's search would show the item. |
| 103 | x, y (cell) | card | Dump, x 0, y 0 | `crates/acquisition-window/src/window.rs:558`; shown `20-tab-open-item-picked.txt:102` | `nowhere` | Column and row in the tab, counted from 0. |
| 104 | exact / ambiguous / with a bound (why a stat cannot be picked) | form (finder) | Not run here: a filter of this stat is | `crates/acquisition-window/src/find.rs:131` | `nowhere` | Only on stats that cannot be picked. |
| 105 | the window's program / the page | footer, refresh lines | The window's program is not answering | `crates/acquisition-desktop/src/page/ask.js:54` | `nowhere` |  |
| 106 | submitted by | refresh lines | submitted by | `crates/acquisition-verbs/src/words.rs:557` | `nowhere` | Followed by a program name and process number (jobs.rs:129); on a refresh started elsewhere. |
| 107 | closed / closure | refresh lines | ; closed:  | `crates/acquisition-verbs/src/words.rs:641` | `nowhere` | Sending to GGG is shut for a time. |
| 108 | trial | refresh lines | when one send goes as its trial | `crates/acquisition-verbs/src/words.rs:609` | `nowhere` |  |
| 109 | route | refresh lines | every route | `crates/acquisition-verbs/src/words.rs:594` | `nowhere` |  |
| 110 | spent | refresh lines | already spent | `crates/acquisition-verbs/src/words.rs:533` | `nowhere` | A planned request someone else's refresh already made. |
| 111 | awaiting the listing | refresh lines | awaiting the listing | `crates/acquisition-verbs/src/words.rs:331` | `nowhere` |  |
| 112 | off-record parent / substash stub | refresh lines | with an off-record parent | `crates/acquisition-verbs/src/words.rs:395` | `nowhere` |  |
| 113 | card | README | and the picked item's card | `README.md:119` | `nowhere` | The item panel. Never written on the window. |
| 114 | pick | README | your pick stays while | `README.md:151` | `nowhere` | The selected item. Never written on the window. |
| 115 | compile (a policy) | README | sync policy compiled and applied | `README.md:122` | `nowhere` |  |
| 116 | shop / render the shop | README | price or render the shop | `README.md:153` | `nowhere` | The forum shop; not explained in the section. |
| 117 | acquisition-qt | README | out as acquisition-qt lays them out | `README.md:118` | `nowhere` | The older app, by its repository name. |

### `computing` (33)

| # | word | where | quoted example | source | class | note |
|--|--|--|--|--|--|--|
| 34 | Update (button) | bar, README | Update | `crates/acquisition-desktop/src/page/index.html:23`; shown `03-signed-in-nothing-fetched.txt:8` | `computing` | **Different meaning**: not a new version of the program; it is one refresh of the league on screen. README:156 uses "update of Acquisition" in the ordinary sense. |
| 35 | refresh | notice, README, page labels | Update refreshes the league the window stands in: choose a league first | `crates/acquisition-desktop/src/main.rs:140`; shown `04-update-with-no-league.txt:12` | `computing` | **Different meaning**: not a redraw; it asks GGG for the tabs and characters the sync policy covers that are not fresh. |
| 36 | sign in | bar, notice, README, help | Sign in | `crates/acquisition-desktop/src/page/index.html:24`; shown `01-empty.txt:1` | `computing` |  |
| 37 | log in / login | login line, README | waiting for login to complete... | `crates/acquisition-verbs/src/login.rs:239`; shown `02-signin-clicked.txt:4` | `computing` |  |
| 38 | browser | login line, help, README | open the link above in your browser | `crates/acquisition-verbs/src/login.rs:543`; shown `02-signin-clicked.txt:3` | `computing` |  |
| 39 | link | login line | open the link above in your browser | `crates/acquisition-verbs/src/login.rs:543`; shown `02-signin-clicked.txt:3` | `computing` |  |
| 40 | window | notice, login line, help, README | This window still shows the account named in its bar | `crates/acquisition-verbs/src/login.rs:561`; shown `42-signed-in-as-another.txt:12` | `computing` | **Different meaning**: stands in one league, is bound to one account until closed. |
| 41 | session | login line | session will not survive a daemon restart | `crates/acquisition-verbs/src/login.rs:255`; shown `03-signed-in-nothing-fetched.txt:11` | `computing` | Shown only where the keyring is not in use (the capture had `ACQ_NO_KEYRING` set). |
| 42 | terminal | notice, README | a person shows the account's sync policy from a terminal | `crates/acquisition-verbs/src/frontend.rs:604`; shown `03-signed-in-nothing-fetched.txt:36` | `computing` |  |
| 43 | person | notice | a person shows the account's sync policy from a terminal | `crates/acquisition-verbs/src/frontend.rs:604`; shown `03-signed-in-nothing-fetched.txt:36` | `computing` | **Different meaning**: means "you"; written to exclude an AI agent. |
| 44 | command (--help, --account …) | notice, help | `acq refresh --help` says how | `crates/acquisition-verbs/src/frontend.rs:536`; shown `03-signed-in-nothing-fetched.txt:36` | `computing` |  |
| 45 | environment variable | notice, login line | ACQ_PROVIDER=mock ACQ_STORE_DIR= | `crates/acquisition-verbs/src/frontend.rs:517`; shown `03-signed-in-nothing-fetched.txt:36` | `computing` | Printed always, the defaults included (frontend.rs, `command_in`). |
| 46 | Stop | bar, refresh lines, README | Stop | `crates/acquisition-desktop/src/page/update.js:84`; shown `10-update-running.txt:10` | `computing` |  |
| 47 | Dismiss | refresh lines | Dismiss | `crates/acquisition-desktop/src/page/update.js:121` | `computing` | Only on a refresh started elsewhere. |
| 48 | done / waiting / cancelled / failed / running (states) | refresh lines | 6/18 done, 12 waiting | `crates/acquisition-verbs/src/words.rs:669`; shown `31-update-waiting.txt:13` | `computing` |  |
| 49 | submitted / started / finished | refresh lines | submitted 2s ago, started 2s ago, finished 0s ago | `crates/acquisition-verbs/src/words.rs:699`; shown `11-update-round2-done.txt:13` | `computing` |  |
| 50 | changed (added, changed, moved, removed) | refresh lines | nothing added, changed, moved, or removed | `crates/acquisition-verbs/src/words.rs:883`; shown `30-update-a.txt:15` | `computing` |  |
| 51 | skipped | refresh lines | skipped 15 tabs: 14 fresh | `crates/acquisition-verbs/src/words.rs:356`; shown `13-update-round4.txt:14` | `computing` | Different: not a problem; not asked for because still fresh or a folder. |
| 52 | By Tab / By Item (the view) | bar | By Item | `crates/acquisition-desktop/src/page/index.html:19`; shown `03-signed-in-nothing-fetched.txt:4` | `computing` |  |
| 53 | column | list | Add a column… | `crates/acquisition-desktop/src/page/draw.js:498` | `computing` |  |
| 54 | Query | form, notice | This search is not run until Query can be read | `crates/acquisition-window/src/window.rs:727`; shown `26-query-mistyped.txt:49` | `computing` | **Different meaning**: a box that takes a language of the tool's own. |
| 55 | operator | form, notice | so an operator sits against its name and its value | `crates/acquisition-search/src/parse.rs:737`; shown `26-query-mistyped.txt:19` | `computing` | In the mistyped-query message. |
| 56 | rename / close / remove / add (a search, stat, column) | bar, form, list (tooltips) | Double-click the name, or press F2, to rename this search. | `crates/acquisition-desktop/src/page/draw.js:168` | `computing` |  |
| 57 | Try again | footer | Try again | `crates/acquisition-desktop/src/page/index.html:49` | `computing` | After a failed ask. |
| 58 | backup | login line, README | If you have a backup of them, put it back before signing in | `crates/acquisition-verbs/src/login.rs:299` | `computing` |  |
| 59 | forget (an account) | login line, README | to stop listing an account that is not used here, a person forgets it | `crates/acquisition-verbs/src/frontend.rs:596`; shown `50-two-accounts-none-named.txt:3` | `computing` |  |
| 60 | agent | README | A refresh your agent or a terminal started shows there too | `README.md:140` | `computing` | An AI agent. |
| 61 | app window | README | The window is an app window of a | `README.md:163` | `computing` |  |
| 62 | browser profile | README | on a browser profile made for the window | `README.md:166` | `computing` |  |
| 63 | Chromium-family | README, help | Chromium-family browser | `README.md:164` | `computing` |  |
| 64 | serve / address / Ctrl-C | help, README | it until Ctrl-C | `README.md:171` | `computing` | The window's address: a local web address. |
| 65 | uuid | help, refresh lines | by its name or uuid | `crates/acquisition-desktop/src/main.rs:152` | `computing` | On screen as the bare id in `job 5 (00000000-0000-4000-8000-3f214e599881)`, unnamed (words.rs, `progress_line`). |
| 66 | executable | help | by its executable, one of the | `crates/acquisition-desktop/src/main.rs:168` | `computing` |  |

### `game` (18)

| # | word | where | quoted example | source | class | note |
|--|--|--|--|--|--|--|
| 1 | account | bar (tooltip), notice, login line, help, README | The account whose items this window shows | `crates/acquisition-desktop/src/page/index.html:15` | `game` | The path-of-exile account. |
| 2 | item | footer, list, form, notice | 49 items | `crates/acquisition-desktop/src/page/draw.js:679`; shown `12-update-round3-done.txt:73` | `game` |  |
| 3 | league | bar, notice, refresh lines, help, README | Choose a league | `crates/acquisition-desktop/src/page/draw.js:125`; shown `03-signed-in-nothing-fetched.txt:2` | `game` | Known, but also something "the store holds", "the policy names" and a refresh is "of"; the bar lists only leagues already fetched, not the ones the player is in. |
| 4 | stash | refresh lines | next in ~295s (stash waits) | `crates/acquisition-verbs/src/words.rs:687`; shown `31-update-waiting.txt:13` | `game` | **Different meaning**: here a kind of request (one tab's fetch); in "stash listed 27s before the plan" it is the list of tabs, not their contents. |
| 5 | tab (stash tab) | bar, form, refresh lines, README | By Tab | `crates/acquisition-desktop/src/page/index.html:18`; shown `03-signed-in-nothing-fetched.txt:3` | `game` | "skipped 15 tabs" counts folders and sub-tabs too. The form's Tab line also matches characters (`tab:tabula or character:tabula`). |
| 6 | folder | refresh lines | 1 folder — container only | `crates/acquisition-verbs/src/words.rs:383`; shown `13-update-round4.txt:14` | `game` |  |
| 7 | character | refresh lines | skipped 2 characters: 2 fresh | `crates/acquisition-verbs/src/words.rs:349`; shown `13-update-round4.txt:15` | `game` |  |
| 8 | map tab / unique tab | refresh lines | such as a map or unique tab's substashes | `crates/acquisition-verbs/src/words.rs:915`; shown `11-update-round2-done.txt:16` | `game` |  |
| 9 | Name (form line, column) | form, list | Name | `crates/acquisition-window/src/form.rs:174`; shown `03-signed-in-nothing-fetched.txt:13` | `game` | Matches the name or the base type. |
| 10 | Stack Size (column) | list | Stack Size | `crates/acquisition-search/reference/trade-catalogue-v1.toml:1067`; shown `11-update-round2-done.txt:42` | `game` | Comes and goes with what is listed; also a filter in the block. |
| 11 | currency | list (tooltip on Price) | by price: its currency first, then the amount, smallest first | `crates/acquisition-search/src/answer.rs:1416` | `game` |  |
| 12 | Item Level | card | Item Level: 83 | `crates/acquisition-search/src/derive.rs:366`; shown `20-tab-open-item-picked.txt:86` | `game` | The card's line is GGG's item wording. |
| 13 | Requires (Level …) | card | Requires Level 64 | `crates/acquisition-search/src/derive.rs:394`; shown `20-tab-open-item-picked.txt:88` | `game` | The card's line is GGG's item wording. |
| 14 | Chaos DPS | form (own line) | Chaos DPS | `crates/acquisition-window/src/form.rs:186` | `game` | The site has no such filter. |
| 15 | Influenced | form (own line) | Influenced | `crates/acquisition-window/src/form.rs:198`; shown `24-type-and-misc-open.txt:245` | `game` |  |
| 16 | Enchanted | form (own line) | Enchanted | `crates/acquisition-window/src/form.rs:206`; shown `24-type-and-misc-open.txt:249` | `game` |  |
| 17 | explicit / implicit / fractured / enchant / scourge / crafted (tags in the stat finder) | form (finder) | "explicit" | `crates/acquisition-search/src/trade/stats.rs:49` | `game` | Lower-case tags beside each found stat. |
| 18 | GGG | README (and refresh lines when closed) | GGG's | `README.md:127` | `game` | The maker of the game. |

### `trade site` (15)

| # | word | where | quoted example | source | class | note |
|--|--|--|--|--|--|--|
| 19 | search | bar, footer, notice, help | No item matches this search. | `crates/acquisition-window/src/window.rs:684`; shown `09-league-chosen-tabs-listed-no-items.txt:39` | `trade site` | Here a named, kept tab in the bar ("Search 1"), one of several. |
| 20 | Price (column) | list | Price | `crates/acquisition-window/src/columns.rs:395`; shown `09-league-chosen-tabs-listed-no-items.txt:42` | `trade site` | Different: the item's own price in this tool (note, tab name or a price set by hand), not a market price. |
| 21 | Priced | form (own line) | Priced | `crates/acquisition-window/src/form.rs:192`; shown `24-type-and-misc-open.txt:241` | `trade site` | Same caution as Price. |
| 22 | min / max | form | min | `crates/acquisition-window/src/form.rs:428` | `trade site` | Placeholders in number boxes. |
| 23 | Any / Yes / No | form | Any | `crates/acquisition-window/src/form.rs:361` | `trade site` |  |
| 24 | stat | form | Add a stat… | `crates/acquisition-desktop/src/page/draw.js:364` | `trade site` |  |
| 25 | group (stat group) | form | Add a group… | `crates/acquisition-desktop/src/page/draw.js:387`; shown `25-stat-open.txt:39` | `trade site` | Not to be confused with the headed filter groups. |
| 26 | And (group kind) | form | And | `crates/acquisition-window/src/stats.rs:51` | `trade site` |  |
| 27 | Not (group kind) | form | Not | `crates/acquisition-window/src/stats.rs:52` | `trade site` |  |
| 28 | If (group kind) | form | If | `crates/acquisition-window/src/stats.rs:53` | `trade site` |  |
| 29 | Count (group kind) | form | Count | `crates/acquisition-window/src/stats.rs:54`; shown `25-stat-open.txt:43` | `trade site` |  |
| 30 | Weighted Sum (group kind) | form | Weighted Sum | `crates/acquisition-window/src/stats.rs:55`; shown `25-stat-open.txt:44` | `trade site` |  |
| 31 | Weighted Sum v2 (group kind) | form | Weighted Sum v2 | `crates/acquisition-window/src/stats.rs:56`; shown `25-stat-open.txt:45` | `trade site` |  |
| 32 | filter | form (headings, finder) | Type Filters | `crates/acquisition-search/reference/trade-filters-2026-11-17.json:1`; shown `03-signed-in-nothing-fetched.txt:16` | `trade site` | Also a tag in the column finder, where it marks a value of a site filter. |
| 33 | pseudo (tag in the finders) | form (finder) | "pseudo" | `crates/acquisition-search/src/trade/vocabulary.rs:64` | `trade site` |  |

### The filter block, counted apart from the table

- **93 labels, the trade site's own**: 9 group headings (Type Filters, Weapon Filters, Armour Filters, Socket Filters, Requirements, Map Filters, Heist Filters, Sanctum Filters, Miscellaneous), the tenth heading Stat Filters (`crates/acquisition-window/src/stats.rs:45`), and 83 filter labels under the nine. They come from `crates/acquisition-search/reference/trade-filters-2026-11-17.json`. Their lists offer 226 choices (Item Category, Item Rarity, Any/Yes/No and so on), not counted.
- The capture's Ultimatum Filters and Trade Filters groups are not in the form: a group none of whose lines runs is dropped (`crates/acquisition-window/src/form.rs:391`).
- **7 labels the window adds**: Tab, Name, Query (top row), Chaos DPS (Weapon Filters), Priced, Influenced, Enchanted (Miscellaneous); `crates/acquisition-window/src/form.rs:165` to line 210. The stat section adds "Add a group…", "Add a stat…", "Group type" and "Remove the group" (`crates/acquisition-desktop/src/page/draw.js:387`, `crates/acquisition-desktop/src/page/draw.js:356`).
- **15 of the 83 filters have no input** and show a sentence instead (all in `crates/acquisition-search/reference/trade-catalogue-v1.toml`):

  - Damage: "A weapon's damage as the site totals it is not read; ask for its damage values directly." (`:304`)
  - Character Class: "No item of your account carries a class requirement, so this is not run." (`:495`)
  - Map Series: "Which series a map belongs to is not known here; not run." (`:560`)
  - Contract Objective Value: "A contract's target value is a word, not a number; not run." (`:686`)
  - Transfigured Gem: "Which gems are transfigured is not known here; not run." (`:895`)
  - Unidentified Tier: "An unidentified item's tier is not read; not run." (`:962`)
  - Fated: "Whether an item is fated is not read; not run." (`:970`)
  - Foil Variation: "A foil's variation is not read; not run." (`:1089`)
  - Map Completion Reward, Imbued Gem, Foreseeing, Intangibility, Alternate Art, Corpse Type, Scourge Tier: "No item shows it; not run." (first at `:624`)
- Filters that do run can add a sentence once filled in, from the same file's `says` lines and `crates/acquisition-search/src/trade/translate.rs`. These were sampled, not listed.
- The card's modifier and property lines are GGG's own item wording and were not counted, beyond Item Level and Requires.

## B. Synonym sets

One thing, two or more words:

1. **Bringing the league up to date.** "Update" (`crates/acquisition-desktop/src/page/index.html:23`); "Update refreshes the league…" (`crates/acquisition-desktop/src/main.rs:140`); "applying 9 requests" (`crates/acquisition-verbs/src/words.rs:530`); "since the apply started" (`crates/acquisition-verbs/src/words.rs:886`); "a refresh of a league it names fetches that league's items" (`crates/acquisition-verbs/src/frontend.rs:535`); "bring the league on screen up to date" (`crates/acquisition-desktop/src/main.rs:143`); "sync" survives in "sync policy" only. "fetch" is also the narrower act, one request.
2. **Signing in.** "Sign in" (`crates/acquisition-desktop/src/page/index.html:24`); "To log in, open:" (`crates/acquisition-verbs/src/login.rs:540`); "waiting for login to complete..." (`crates/acquisition-verbs/src/login.rs:239`); one sentence with both: "the login succeeded: NewPlayer signed in" (`crates/acquisition-verbs/src/login.rs:564`).
3. **The whole refresh, and each part.** "9 requests (jobs 6–14)" (`crates/acquisition-verbs/src/words.rs:753`): a request is a job, and so is the refresh that holds them. Each answered one is a "response" (`crates/acquisition-verbs/src/words.rs:878`).
4. **A place items lie in.** "tab" ("skipped 15 tabs"); "location" ("+30 added at 6 locations"); "covered entry" ("every covered entry is fresh", `crates/acquisition-verbs/src/words.rs:910`); "substash"; "container" (`crates/acquisition-verbs/src/words.rs:385`). "place" is in the code only, never on the window.
5. **What this computer has.** "This store holds…" (`crates/acquisition-verbs/src/frontend.rs:534`); "facts:" (`crates/acquisition-verbs/src/words.rs:251`); "what has been fetched into the store on this computer" (`README.md:120`); "recorded"; "listed".
6. **Recent enough.** "fresh (under 1h)" (`crates/acquisition-verbs/src/words.rs:488`); "max_age_seconds" (`crates/acquisition-verbs/src/frontend.rs:629`); "stale", its opposite (`crates/acquisition-verbs/src/words.rs:916`); "do not need fetching".
7. **Ending a refresh.** "Stop" (`crates/acquisition-desktop/src/page/update.js:84`); "job 42 was cancelled" (`crates/acquisition-verbs/src/words.rs:798`); "with Stop to cancel it" (`README.md:124`).
8. **Ignored filter.** "not run", "not read", "not known here", "No item shows it" (list above).
9. **Search, query, filter.** "No item matches this search." (`crates/acquisition-window/src/window.rs:684`); "This search is not run until Query can be read" (`crates/acquisition-window/src/window.rs:727`); "Type Filters".
10. **The person.** "a person … from a terminal" (`crates/acquisition-verbs/src/frontend.rs:604`); "your browser" (`crates/acquisition-verbs/src/login.rs:543`); "account" for the login.
11. **The league shown.** "the league the window stands in" (`crates/acquisition-desktop/src/main.rs:140`); "the league on screen" (`crates/acquisition-desktop/src/main.rs:143`); "Choose a league" (`crates/acquisition-desktop/src/page/draw.js:125`).
12. **The base type.** "Name" in the form is `name:` or `typeline:` in the footer (`crates/acquisition-window/src/form.rs:176`).

One word, two or more things:

- **tab**: a stash tab (visible everywhere). The searches in the bar are a tab list too, but the visible word is "search"; only a screen reader says "tab" (`crates/acquisition-desktop/src/page/index.html:21`).
- **stash**: one tab's fetch in "(stash waits)" (`crates/acquisition-verbs/src/words.rs:687`); the list of tabs in "stash listed 27s before the plan" (`crates/acquisition-verbs/src/words.rs:240`).
- **listed**: when a list was fetched (`crates/acquisition-verbs/src/words.rs:259`); an account known here, "no account is listed in" (`crates/acquisition-verbs/src/fault.rs:374`). On the trade site a listing is an item for sale.
- **left**: "left: 7 requests more are planned now (… what it left undone …)", both senses in one line (`crates/acquisition-verbs/src/words.rs:925`).
- **job**: the refresh, and each request in it.
- **update**: the button; and a new version, "Acquisition was updated since this window opened" (`crates/acquisition-verbs/src/fault.rs:511`).
- **window**: this program; and the terminal, "leaves the variables it sets in that window" (`crates/acquisition-verbs/src/frontend.rs:557`, on shells that keep them).
- **league**: the game's league; and one named by the policy or held by the store.
- **game** and **site** in a Price cell: who set the price; whether the trade site's search shows the item.

"basis" is not in any visible text read.

## C. Counts

**Distinct concepts: 117** (table A; the filter block of 93 + 7 labels is apart, though Tab, Name, Query, Chaos DPS, Priced, Influenced and Enchanted are rows). Folding Update/refresh/apply into one and sign in/log in into one gives 114.

| class | concepts | on the path to the first items | in daily use |
|--|--|--|--|
| `nowhere` | 51 | 23 | 26 |
| `computing` | 33 | 20 | 19 |
| `game` | 18 | 7 | 17 |
| `trade site` | 15 | 3 | 15 |
| all | 117 | 53 | 77 |

**8** words outside `nowhere` are known but used with a different meaning: stash, Price (column), Update (button), refresh, window, person, skipped, Query.

**`nowhere` concepts, (i) before the first items: 23.** store, hold / held, provider, realm / pc, keyring, daemon, sync policy, keep (a league), fetch, acq (the terminal program), (the league the window) stands in, revision, policy version, max_age_seconds, apply / applying, request, job, response (recorded), location, plan / planned, reveal, substash, stale.
The path is captures 01 to 04, the `acq policy` answer as quoted in the task (`crates/acquisition-cli/src/plan_cmd.rs:120`; the example policy `crates/acquisition-verbs/src/frontend.rs:629`), 07 to 10, and the refresh lines of 11, which arrive with the first items. `acq policy` prints a further line, "held: …", not counted. With a working keyring, `keyring` and `daemon` drop out of the login line and are not met elsewhere on this path: 21. The trade site's headings are on screen too and are not in this figure.

**`nowhere` concepts, (ii) in daily use: 26.** realm / pc, fetch, apply / applying, request, job, response (recorded), location, plan / planned, reveal, substash, stale, covered entry, fresh, facts, listed / listing, container, … waits, not run, not read, query language (field:value, or), typeline, term, game (who set the price), site: search, x, y (cell), submitted by.
Daily use is the bar, the refresh report in its ordinary forms, the form, the list, the card and the footer. "submitted by" needs a refresh started elsewhere.

11 are in both, so 38 are met in all; 8 more appear only in rarer states (exact / ambiguous / with a bound (why a stat cannot be picked), the window's program / the page, closed / closure, trial, route, spent, awaiting the listing, off-record parent / substash stub) and 5 only in the README (card, pick, compile (a policy), shop / render the shop, acquisition-qt).

**Words on screen, by capture** (whitespace split; option lists count although a closed list hides them; more captures may have been added after this was run):

| capture | words |
|--|--|
| 01-empty.txt | 14 |
| 02-signin-clicked.txt | 24 |
| 03-signed-in-nothing-fetched.txt | 141 |
| 04-update-with-no-league.txt | 153 |
| 05-policy-set-nothing-fetched.txt | 153 |
| 06-refresh-started-elsewhere.txt | 153 |
| 07-after-first-round.txt | 84 |
| 08-league-listed-chooser.txt | 84 |
| 09-league-chosen-tabs-listed-no-items.txt | 123 |
| 10-update-running.txt | 98 |
| 11-update-round2-done.txt | 159 |
| 12-update-round3-done.txt | 139 |
| 13-update-round4.txt | 137 |
| 20-tab-open-item-picked.txt | 214 |
| 21-by-item.txt | 309 |
| 22-typed.txt | 153 |
| 23-name-typed.txt | 125 |
| 24-type-and-misc-open.txt | 485 |
| 25-stat-open.txt | 137 |
| 26-query-mistyped.txt | 174 |
| 30-update-a.txt | 139 |
| 31-update-waiting.txt | 107 |
| 32-update-waiting-later.txt | 107 |
| 33-stopped.txt | 128 |
| 40-update-no-session.txt | 137 |
| 41-signin-again.txt | 150 |
| 42-signed-in-as-another.txt | 157 |
| 43x.txt | 150 |
| 44-signed-in-again.txt | 147 |
| 45-running.txt | 95 |
| 46-daemon-gone-mid-refresh.txt | 139 |
| 50-two-accounts-none-named.txt | 68 |
| 51-reopened-chooser.txt | 53 |
| 52-reopened-update-no-session.txt | 98 |

**README, "## The window"** (lines 115 to 172): 641 words with the heading, 638 without.

## D. Sentences that name a command, a path, a variable or an internal number

1. "The first step: a person shows the account's sync policy from a terminal: `ACQ_PROVIDER=mock ACQ_STORE_DIR=/home/…/store acq policy --account NewPlayer`…" (`crates/acquisition-verbs/src/frontend.rs:604`; 03): command, two variables, path.
2. "(`acq refresh --help` says how)" (`crates/acquisition-verbs/src/frontend.rs:536`; 03): command.
3. "no account is listed in /home/…/w-empty/store/mock (provider mock) — click Sign in" (`crates/acquisition-verbs/src/fault.rs:374`; 01): path.
4. "to stop listing an account that is not used here, a person forgets it from a terminal: `ACQ_PROVIDER=mock ACQ_STORE_DIR=… acq accounts forget`…" (`crates/acquisition-verbs/src/frontend.rs:596`; 50): command, two variables, path.
5. "warning: keyring unavailable: disabled by ACQ_NO_KEYRING; session will not survive a daemon restart" (`crates/acquisition-verbs/src/login.rs:255`; 03): variable (this capture's own).
6. "applying 9 requests as job 5" (`crates/acquisition-verbs/src/words.rs:530`; 10): job number.
7. "job 5 (00000000-0000-4000-8000-3f214e599881): 9/9 done; submitted 2s ago, …" (`crates/acquisition-verbs/src/words.rs:669`; the uuid `crates/acquisition-verbs/src/words.rs:632`; 11): job number, uuid.
8. "job 5 done: 9 requests (jobs 6–14), 9 done" (`crates/acquisition-verbs/src/words.rs:753`; 11): job numbers.
9. "job 42 was cancelled" (`crates/acquisition-verbs/src/words.rs:798`; 33): job number.
10. "account "00000000-0000-4000-8000-3f214e599881": not logged in — click Sign in" (40; the daemon's sentence `crates/acquisition-daemon/src/daemon.rs:1694`, its ending from `crates/acquisition-desktop/src/main.rs:137`): uuid.
11. "job N: 9 requests in Standard, submitted by …" (`crates/acquisition-verbs/src/words.rs:557`, the name and process number `crates/acquisition-verbs/src/jobs.rs:129`): job number, process id.
12. "the sync policy moved: the plan cites revision N, but revision M is stored — review and replan with Update" (`crates/acquisition-plan/src/lib.rs:1534`): revisions.
13. "no sync policy is set for NewPlayer — declare one first with `acq policy set`" (`crates/acquisition-verbs/src/fault.rs:469`; `crates/acquisition-desktop/src/main.rs:242`): command.
14. "this window shows no refresh as job N: nothing was stopped" (`crates/acquisition-desktop/src/main.rs:693`): job number.
15. "To log in, open: http://127.0.0.1:43757/authorize?response_type=code&client_id=acq-mock…" (`crates/acquisition-verbs/src/login.rs:540`; 02): the raw link, with its codes.

Rarer daemon faults (`crates/acquisition-verbs/src/fault.rs`, `crates/acquisition-client/src/client.rs`) also name process ids, socket paths, `acq daemon stop` and `ACQ_NO_SPAWN`.

