# What Acquisition is for a Path of Exile 2 player

2026-12-23, for the owner, branch `study/poe2`. The long text; `NOTE.md`
is cut from it. Nothing here is built from until you have read it.

Seen with the programs kept at `1149a1881`, over your real store read
with no daemon (8 PoE2 characters, 156 items, downloaded 2026-12-22),
and in mock worlds. Code read at `99f139264` (`main` with `acq web`
removed). Method: six Opus readers, one question set each, none seeing
another's work; my synthesis; one challenger told to break it. Each
number below sits beside its command. Scripts and outputs are on disk
under `runs/overnight-2026-12-22/poe2/<reader>/` (ignored by git: they
hold your characters); the two reports that hold nothing private are
`readers/gt-diff.md` and `readers/cpp-poe2.md` here.

## In short

1. **For PoE2, GGG gives a tool the character and nothing else**: what
   it wears, its skill gems with their supports, its passives. No
   stash, no backpack, no league list. Eight characters arrive in 11
   seconds.
2. **This tool reads all of that without a fault, and is honest
   about most of what it cannot say.** All 156 items derive, none with
   anything reported unread. Class, category, totals and the trade
   site's view are "undecided", with the reason, on every item.
3. **It is wrong without saying so in a few places, and most have
   one root.** Damage per second on 2 of 4 weapons, critical chance
   on 14 items, block on 2, a trade search called "exact", a PoE1
   currency taken on a PoE2 item: each comes from PoE1 knowledge that
   does not say which game it is for. And in the window, "No item
   matches" where the search could not decide.
4. **The framing: PoE2 is a second game and the code has a realm.**
   Where a table names its realms the tool is honest; where it does
   not, it is silently PoE1's. Twelve tables ship; five name their
   realms.
5. **Your own C++ app shipped PoE2, characters only, a few hours ago**
   (v0.19.0). It is the window for a PoE2 player today. What only this
   workspace can be is the same characters for a player's agent, and
   the tool that is ready the day GGG serves PoE2 stashes.
6. **The wait was put on the wrong event.** Everything PoE2 is parked
   behind "GGG documents a stash endpoint". Only the route needs that.
   The names, the class, the leagues, the form, the currencies and a
   true mock need bodies you now hold and one sitting of yours.
7. **The branch prepared for that day has rotted in a dangerous way**:
   its checklist's commands would now talk to the mock and look like a
   pass.

## 1. What GGG gives, and what is not written here

**What the journal shows** (`python3 -I prep/journal.py` over
`download/sends.jsonl`): 11 of the 402 sends name `poe2`, every one 200
or 204. One HEAD and one GET of the list, one HEAD and 8 GETs of
characters, under `character-list-request-limit-poe2`
(`2:10:60,5:300:300`) and `character-request-limit-poe2`
(`5:10:60,30:300:300`), rule `Account`, HEADs uncounted. The 8
characters took 11.4 s, about 10 s of it one wait after the fifth GET
filled the ten-second window. No league endpoint was asked for PoE2,
by this tool or ever by either project.

**What the bodies show** (`python3 -I items/q3.py`, `q45.py`,
`lead/claims_counts.py`): still `equipment`, `jewels`, `skills`, no
`inventory`, on 8 of 8. `metadata.version` is `1.0.0c` (our ledger says
`4.5.4f`, September's). Two characters' `class` ends in a digit
(`Witch3`, `Warrior1`). 33 passive overrides on 5 characters.

**The two ledgers.** Your brief had the C++ file as a copy that
drifted. It is not, by your own ruling there: on 2026-12-02 the C++
repository recorded that each app keeps its own ledger
(`acquisition-qt@dff58224`, its ADR 0003). This repository's
`AGENTS.md` and live-run skill still say "`acquisition-qt` takes
copies, never the reverse". Nothing was renumbered: N1 to N46 and T1
to T34 are the same claims on both sides, and each side then counted on
alone, so N47 to N60 are different claims in the two files
(`python3 -I gt-diff/claims.py`: ours 62 N-claims and 53 T; theirs 60
and 35 at `ff21bc4f`).

Ours lacks 13 of theirs. Nine are PoE2 after the launch, from one
capture of 2026-12-13 on your account; your download of last night
re-observes eight of them in our own store, after the format change of
12-18 (the ninth is your own statement that the launch changed
nothing). `CLAIMS.md` drafts twelve claims and eight amendments
in our file's form, ours as the observation and theirs as the second
sample, and says what a merge takes: no renumbering (36 files here and
16 there cite N47 and up), every citation across the two names its
repository, and one sentence of `AGENTS.md` changed on your word.
Nothing checks the ledger: `docs/design` is outside `docs-check`.

Three facts in it a PoE2 design leans on:

- **A PoE2 item names its own class.** The first property of every
  item that is neither gem nor rune has type 109, no value, and the
  class as its name: 84 of 84 (`items/q45.py`). The search research
  recorded this in September (`search/DIGEST.md`, S9), and nothing
  reads it.
- **An account's PoE2 leagues are known from its characters alone.**
  GGG's league list for the account came back with 16 leagues, all
  PoE1's, while you hold 8 PoE2 characters in 2 leagues
  (`acq leagues --stored --expand --json`). The public list asked for
  PoE2 answers PoE1's leagues (theirs, N57).
- **Whether GGG serves PoE2 stashes is unasked.** The C++ records say
  it two ways (its issue 492: the stash endpoints are headed "PoE1
  only"; a comment in its source: the reference lists `poe2`). Nobody
  has sent one, and C59 forbids sending a shape nobody has seen.

## 2. What the tool makes of real PoE2 items

All counts are over your 156 items (66 gems, 84 worn items, 6 runes;
`items/REPORT.md`, `form/REPORT.md`). A control of 1,859 of your PoE1
items read with the same script left nothing unread either, so "PoE2
reads worse" is true of class and category and not of lines.

| A player asks | PoE1 | PoE2 today |
| --- | --- | --- |
| Which leagues am I in? | listed | not listed: 0 of 16; the name is typed by hand |
| Download my things | tabs and characters | characters: 11 sends, 11 s |
| Find by name, rarity, base, words of a mod, a mod's number, level | works | works: all 314 lines read, 295 with numbers; markup on 63 % of them reduced; rune and bonded lines read with no change |
| Item category, class | works | terminal: undecided on 156, says why. Window: "No item matches this search" (#641) |
| Total life, total resistance | works | undecided on 156, says why |
| Damage per second | works | **wrong on 2 of 4 weapons**: 43.5 for a displayed 66.7; 9.8 for 25.2 |
| Critical chance, block | works | **"lacks it"** on 14 items and 2 shields that show it (#643) |
| Sockets and links | colours, links | counts a gem's support sockets with gear's rune sockets (35 of the 40 items found are gems); links can never match |
| What a gem does; a skill a weapon grants | in the mod lines | not shown, not searchable (66 gems, 6 items), while `show` says nothing is unread |
| Its price | notes, tab names, by hand | by hand only, and `3 divine` is accepted on a PoE2 item (#27) |
| The same search on the trade site | a link | refused by name; a query JSON runs as "exact, as the site reads it" on PoE1's vocabulary |
| My character: class, level, slots, passives | not shown | not shown; the store holds all of it |

**The window in a PoE2 league** (`form/shots/`, private). The chooser
lists `Early Access (poe2)` after seven PoE1 leagues; "Path of Exile 2"
is written nowhere. By Tab shows the characters where tabs would be,
each with its count, and reads well. The form is PoE1's whole: 11
groups, 90 lines. Against your items (`python3 -I form/ask.py poe2`,
375 searches):

| Of the form's 90 lines | Lines |
| --- | --- |
| Find PoE2 items | 20 |
| For things PoE2 does not have (heist, sanctum, influence, links; mostly my reader's belief) | 32 |
| Cannot work: the table behind them is PoE1's (Item Category, Base Percentile, Critical Chance, Block) | 4 |
| Answer wrongly (Damage per Second, Elemental DPS) | 2 |
| Nothing in your store to test them on | 17 |
| Draw no input, for either game | 15 |

Item Category is the form's first chooser: all 87 options leave every
item undecided, and the window draws that as a red "No item matches
this search." It tells a PoE2 player they own no boots. The Price
column reads "site undecided: …" on every row (#642). The card is right
in what it draws and leaves out the granted skill (6), gear's sockets
and what is in them (10 and 6), and a gem's own numbers (66).

**Getting there.** For PoE2 alone, last night took five commands and
one hand-written settings document: sign in, list the PoE2 characters,
read the league names off them, write the policy with each name exact
and no `tabs`, apply once per league (`prep/REPORT.md`, section 5). A
misspelled league draws the same note as a right one ("not among the
leagues fetched"), since the list it is checked against holds PoE1's
leagues only.

## 3. Where the code assumes PoE1

Found by command (`code-poe1/REPORT.md`, each row with its own).

| Assumption | Count | Command |
| --- | --- | --- |
| Shipped reference tables, all PoE1's | 12 | `find crates -path '*reference*' -type f`, then `include_str!` in `src/` |
| … that name their realms, and so say "undecided" | 5 | classes, categories, beast colours, defences, totals |
| … that name none, and so answer as PoE1 | 7 | properties, the trade catalogue, the site's filters, two form tables, the stat list, and currency (a column, read by nothing) |
| Places that assume a league has tabs | 10 | `git grep -n 'no tabs known\|by tab\b\|priced tab names' -- '*/src/*.rs'`, and the outputs read |
| A league defaulting to `Standard` in production code | 4 | `git grep -n 'unwrap_or("Standard")' -- crates` |
| The one place a trade address is built | 1 | `crates/acquisition-search/src/trade.rs:402` |
| Sentences in README and the two references false for a PoE2 player | 9 | by reading; listed in the report |
| Test functions that name `poe2` | 78 of 2,118 | `python3 -I code-poe1/tests.py` |
| Fixture files that are PoE2's | 0 | `git ls-files \| grep -i poe2` |
| PoE2 characters the mock plays | 1 | `crates/acquisition-daemon/src/mockggg.rs:521` |

**Which mislead a PoE2 player** (a wrong thing shown as right, or a way
on that is a dead end):

1. The window's "No item matches" for an undecided search (#641).
2. Damage per second without the element; critical chance and block
   as "lacks it" (#643, with tonight's comment).
3. A trade search's JSON run as "exact — every clause … as the site
   reads it" with PoE1's words.
4. `acq leagues` and its help ("a new league is listed here the day it
   opens"): a PoE2 player's leagues are never there.
5. The note "not among the leagues fetched" on every PoE2 plan, right
   or misspelled.
6. `acq tabs` in a PoE2 league offers two commands, and both are
   refused. `acq shop render` says to price an item, then blocks it.
7. `acq show` says "unread nothing" on an item whose granted skill it
   does not show.
8. A price in a PoE1 currency is taken on a PoE2 item.
9. The `.q20` defences and DPS at 20 % quality answer by PoE1's site's
   rule. Whether PoE2's works so is not known here.
10. README: "Path of Exile 2 follows at its launch." It launched.

**Which only waste:** the form's 32 PoE1-only lines and its Map, Heist
and Sanctum groups; "site undecided: …" on 156 of 156 rows; the list of
every PoE1 category id in each `show --json` (1,652 of 4,429 bytes);
"no stash tabs" on every PoE2 policy line; the words "By Tab" and
"Tab"; "(poe2)" for the game's name.

**And one that misleads the builders.** The mock's PoE2 is PoE1 with a
label: its two PoE2 routes answer under PoE1's policy names and share
PoE1's counters, where the real ones end in `-poe2` and count apart;
its PoE2 character has an `inventory`, which no real one has. Every
PoE2 test rehearses a game that does not exist.

## 4. The framing: a second game, and the code has a realm

GGG's API writes PoE2 as a fourth value of `realm`, beside `pc`, `xbox`
and `sony`. The workspace copied that faithfully at the wire, and it
was right to: C58 and C59 are why the download, the store and the
search took PoE2 with no fault (admission, routing, pacing, storage,
the tabs read, the search's scope and the window's places are all
keyed by realm; `prep/REPORT.md`, section 2).

But to a player the first three are platforms of one game and the
fourth is another game: other items, other words on them, another
trade site, other currencies, another way to socket, no stash. Nothing
in the code says "game" (`git grep -n 'enum Game' -- crates` finds
none). So each piece of PoE1 knowledge had to remember, by itself, to
say which realms it speaks for. Five tables did, and each of them
answers a PoE2 question "undecided: no table for realm poe2". Seven did
not, nor did the damage rows written in the code, and every wrong
answer the search gave tonight comes from that list (2, 3, 8 and 9 of
the ten above). The league list is the same fault in another place: an
answer that is PoE1's and does not say so (4 and 5). The other four
are words that assume a stash, and the one place where an honest
answer is lost on its way to the window (1).

That is a rule that can be broken silently, which this project's own
principle says to turn into structure (P4). Three shapes:

- **A. The loader refuses a table that names no realms, and a reader
  must pass the item's realm to get a row** (recommended). Absent
  means "undecided, no table for this game", by construction. The
  seven gain a column; the damage rows and the property names become a
  table's rows. The next PoE1-only table cannot ship silent.
- **B. A `Game` beside `Realm`** (PoE1 for three realms, PoE2 for
  one), and tables keyed by game. Truer to the player; a new word at
  every table and in the basis line, for one extra game.
- **C. Fix the five wrong answers one by one.** Cheapest today; the
  sixth arrives with the next table.

This is internal design and a session's to choose; A is the smaller
move and can become B. It is here because it changes what "PoE2
support" is: a page of capabilities by game where no cell says "wrong",
which is the table of section 2 with its bold rows gone.

**The same pattern, in the parking.** The governance study's "decided
once" shows here in a clean form. PoE2 was decided as "the stash
route", on 2026-11-27, and parked behind one event, GGG documenting an
endpoint. Since then four other events happened and nothing weighed the
park again:

| Event | What waited on it | State |
| --- | --- | --- |
| PoE2 launched (your word, 12-12) | README: "follows at its launch" | still says so |
| PoE2 trade is in use (I believe, from the launch) | "Not doing: PoE2 on the trade site" | not looked at |
| GGG changed the item format, under PoE2's name (12-18) | nothing scanned GGG's changelog | you pasted it four days later |
| The C++ app shipped PoE2 (12-23) | nothing here knows | its ledger and ours disagree on fourteen numbers |
| Real PoE2 bodies are in a store here (12-22) | every "needs a first body" in #27 and S9's class | this note |

And of what was parked, only the route needs GGG. The rest was parked
with it by association.

## 5. The strategy

### What Acquisition should be for a PoE2 player this month

Three things are true at once. The stash is what a player opens
Acquisition for, and nobody can give it for PoE2. Your C++ app now
gives a PoE2 player a window over their characters, with categories
from PoE2's own data, the price and shop menus hidden and a guide that
says what works (`readers/cpp-poe2.md`). And nobody outside has asked:
across that repository's 310 issues and 7 discussions, one comment by
someone else names PoE2, from 2024. Ten players to one is the size of
the crowd, not a count of people waiting for a viewer of worn gear.

So this workspace should not build a second PoE2 window this month.
It should be three things, in this order:

1. **Honest.** Say what it is before sign-in and in the README: for
   PoE2, your characters' worn gear and skill gems, because GGG offers
   tools nothing else; for a window today, acquisition-qt 0.19. And
   give no wrong answer: the list of section 3.
2. **The character, for a player's agent.** This is what the C++ app
   cannot be. An agent asked "what should I upgrade" needs the
   character as a character: class and level, what is in each slot,
   each skill with its supports and what the gem does, the passives.
   The store already holds every one of these and no verb prints them:
   the slot is never shown, `passives` occurs in no crate's source, a
   gem's numbers and a granted skill are not derived. In PoE1 the unit
   is the tab and the instrument is a search over 20,000 items. In
   PoE2 today the unit is the character and 20 items need a sheet, not
   a form of 90 lines.
3. **Ready.** Below.

### The day GGG ships a PoE2 stash endpoint

**What changes that day.** Three contacts, yours, a fresh daemon each,
under a ceiling of three sends: the list, one tab, one page of a tab
if there is one. Then the claims, and one row of the realm table. By
the code that is all: admission, the route, the pacing (the policy's
name and limits are learned from the headers), storage, the tab list,
the search and the window's places are keyed by realm already, and the
shared test world already stores and searches a PoE2 stash tab
(`acquisition-client/tests/harness/seeded.rs:598`).

**What must wait for the first real body:** the list's shape, tab
types, whether folders and pages exist, a stash item's place and
`inventoryId`, the policy's name, and whether a PoE2 price is written
anywhere a tool can read. A mock PoE2 stash written before that is a
guess.

**The branch `prep/poe2-stash` is not that readiness.** It is 1,640
commits behind (`git rev-list --count 9df29bc6d..99f139264`); replaying
it conflicts in 8 files (`prep/conflicts.sh`), all words or a test's
expectation, and main has tests it never met that the change would
break. Worse, its checklist's contact commands name no provider, and
since C88 a build made in the tree talks to the mock: in a signed-in
mock world the first contact would answer 204, 200 and an empty list,
which is what a pass looks like. Its one change is one arm of one
function. A branch cannot be held true by the gate; this one was
prepared once and not read again.

**What could be ready before the day, each of which is also true
today** (so none is lost if the endpoint never comes):

1. The wrong answers gone, by the rule of section 4.
2. PoE2 leagues from the characters, in the list a player meets.
3. Class from GGG's own property; the character's sheet.
4. A mock that plays PoE2 as it is: the `-poe2` policies, no
   `inventory`, a body cut from real ones with the names replaced.
5. The first-contact checklist corrected and kept on `main`; the
   branch deleted.
6. Your sitting at the PoE2 trade site (`SITTING.md`): the form, the
   categories, the currencies for #27, and whether pricing has a PoE2
   form at all.
7. A release path that has run. The governance study counts 4,039
   commits since the last pre-release. If the day comes before `alpha.2`, the tool
   that is ready in code cannot reach a player.
8. Someone watching for the day. The only notice is GGG's changelog
   page, and the last change reached this project four days late.

### The smallest honest thing to ship first

One step, no data from anyone, no decision but the first below:
**"PoE2 says what it is."**

- The README's and the release notes' line (the release department
  drafted it: characters only, since GGG offers no PoE2 stash).
- A PoE2 league is listed where the store holds a character in it;
  the false note goes; `acq tabs` in a PoE2 league says GGG offers no
  stash there instead of offering two refused commands.
- The damage rows and the two property names read PoE2's words (the
  evidence is GGG's own bodies in your store), or say undecided.
- The window says "undecided" where the search did (#641), and its
  Price cell holds a price or nothing (#642).

Then the class and the sheet; then, after your sitting, the form.

**One thing for the first-run design.** The player study's first run
has the window look up "the account's leagues and characters" after
sign-in. If that lookup is PoE1's alone, a PoE2-only player signs in
and is offered sixteen PoE1 leagues that hold nothing of theirs, and
their own are absent. If it also lists the PoE2 characters (two more
requests), PoE2 becomes the best first run the tool has: a click, and
every character is there in seconds, where a PoE1 stash of 300 tabs
takes fifty minutes.

## 6. Your decisions, in asking order

Recommended first in each.

1. **What does this tool tell a PoE2 player it is, this month?**
   *Your characters' worn gear and skill gems, for you and your agent;
   no stash until GGG offers one; for a window today, acquisition-qt*
   (recommended), with the wrong answers of section 3 fixed or named
   in the notes. *Nothing until its window matches the C++ app's:*
   a second PoE2 window, for people nobody has heard from. *That PoE2
   is not supported yet:* gives up what already works and the agent's
   use.
2. **After sign-in, does the tool look up a player's PoE2 characters
   too, so their PoE2 leagues appear without typing?** *Yes, for
   everyone* (recommended): two more small requests at sign-in, PoE1-only
   players included, and one list of leagues with what is in each.
   *Only after the player picks "Path of Exile 2":* nothing asked for
   PoE1-only players; one more choice before the first item. *As now:*
   the league's name typed from a terminal.
3. **Should the tool show a character as a character**: class, level,
   each slot, each skill with its supports and what it does, the
   passives? The store holds it all today. *Yes, at the terminal and
   for agents first* (recommended): the one PoE2 thing only this tool
   can be. *In the window too:* a second view to design. *No:*
   Acquisition is for stashes, and PoE2 waits.
4. **In PoE2, may the item's class come from what GGG's item says of
   itself?** *Yes* (recommended): 84 of 84 worn items, today, with no
   outside data. *Wait for a PoE2 game-data export, as PoE1 did:* your
   C++ app found that export published empty once under an unchanged
   version. *Leave it undecided.*
5. **Will you sit once at the PoE2 trade site?** About twenty
   minutes: four files, the page, nine searches (`SITTING.md`).
   *Yes, before the stash day* (recommended): the form, the categories,
   the currencies, and whether pricing exists there. It needs your word
   on `SURFACES.md` and on the "Not doing" line. *On the stash day.*
   *Not until someone asks.*
6. **Which is true of the two lists of facts about GGG?** Your C++
   repository ruled that each app keeps its own; this one's entry file
   says the C++ app copies ours. *Each keeps its own, and a fact
   crosses by a claim that names its source* (recommended): we take the
   twelve of `CLAIMS.md`, and `AGENTS.md` changes one sentence. *Ours
   is the one home:* reverses your ruling there. *Leave both.*
7. **What becomes of the branch prepared for the stash day?** *Delete
   it; keep its checklist, corrected, on `main`, and its one change as
   three lines in #475* (recommended). *Replay it now and at each
   release:* 8 files of conflicts each time. *Leave it:* its commands
   now pass against the mock.
8. **How will you know the day GGG ships PoE2 stashes?** *A weekly
   session reads GGG's developer changelog page, a sanctioned page,
   and writes on #475 when the stash section changes* (recommended):
   one page a week, read by a tool, never by the daemon. *You look, as
   now:* four days late last time. *Your users tell you.*

## 7. Filed, and added to issues

- Filed: a PoE2 league is in no league list and its note always fires
  (with `acq tabs` offering refused commands); the mock's PoE2 is not
  PoE2's shape; a trade search's JSON is called exact over PoE2;
  `show` says nothing is unread where a granted skill and a gem's
  numbers are not read. Numbers are in `NOTE.md`.
- Comments with evidence: #643 (damage per second), #27 (a PoE1
  currency taken on a PoE2 item), #475 (the checklist against the
  mock, the distance, the conflicts).
- Already filed tonight by the `real` department, and confirmed here:
  #641, #642, #643.

## 8. What I did not check

- GGG's developer pages: nothing was fetched, so whether a PoE2 stash
  endpoint is documented today rests on the C++ repository's records,
  which disagree.
- Anything of the PoE2 trade site, and whether PoE2 prices are written
  where a tool can read them. Every statement here about what PoE2 the
  game has or lacks beyond your 156 items is a reader's belief.
- Characters above level 33: no jewel, waystone, corrupted or
  desecrated item, and two uniques. A zero is not evidence.
- The MCP server was read, not run. No test was run and nothing was
  compiled, so the tests the stash change would break are named by
  reading.
- The window over a PoE2 league was driven headless, with item art
  blocked; nothing behind Update, Stop or Sign in was tried.
- "Ten to one" is your estimate; nothing here measures it.
- One reader read the C++ repository's issues, releases and
  discussions with `gh`, beyond what I had allowed (reading only).
- A file `user.db` appeared in your real store's folder at 00:18 during
  the readers' work. A read of the saved searches creates it; which
  session's read did was not traced.
