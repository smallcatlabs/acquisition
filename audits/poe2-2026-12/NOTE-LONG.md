# What Acquisition is for a Path of Exile 2 player

2026-12-23, for the owner, branch `study/poe2`. The long text; `NOTE.md`
is cut from it. Nothing here is built from until you have read it.

Seen with the programs kept at `1149a1881`, over your real store read
with no daemon (8 PoE2 characters, 156 items, downloaded 2026-12-22),
and in mock worlds. Code read at `99f139264` (`main` with `acq web`
removed). Method: six Opus readers, one question set each, none seeing
another's work; my synthesis; one challenger told to break it, whose
report changed about a third of this text (the foot says what). Each
number sits beside its command. Scripts and outputs are on disk under
`runs/overnight-2026-12-22/poe2/<reader>/` (ignored by git: they hold
your characters); the two reports that hold nothing private are
`readers/gt-diff.md` and `readers/cpp-poe2.md` here.

One premise of my brief was wrong, and tonight's issues repeat it:
this is not the first real PoE2 data here. Five PoE2 characters were
fetched on 2026-09-02 (`RUN-LEDGER.md`) and a November seat counted 98
PoE2 items in a copy of your store. It is the first since the launch
and since GGG's format change of 12-18.

## In short

1. **For PoE2, GGG gives a tool the character**: what it wears, its
   skill gems with their supports, its passives. No stash and no
   backpack. Eight characters arrive in 11 seconds.
2. **This tool takes all of that in, and is honest about most of what
   it cannot say.** All 156 items derive and every mod line is read.
   Class, category, totals and the trade site's view are "undecided",
   with the reason, on every item.
3. **It is wrong without saying so in a dozen places, from two
   roots.** PoE1 knowledge that never says which game it is for (a
   price in PoE1 currency, a trade search called "exact", the quality
   rule, the league list). And words GGG changed that the tool did not
   recognise and did not report (damage per second, critical chance,
   block, a granted skill, a gem's own text).
4. **You have already ruled most of this, in the other repository.**
   On 12-07: the game is derived from the realm by one function. On
   12-14: character support goes ahead without waiting for stashes,
   "because it might be months". Your C++ app shipped exactly that a
   few hours ago (v0.19.0). None of it has reached this workspace,
   where PoE2 is still parked behind the stash route.
5. **Only the route needs GGG.** The names, the class, the leagues,
   the form, the currencies and a true mock need bodies you have held
   since September and one sitting of yours.
6. **GGG documents one PoE2 endpoint this tool has never asked**: the
   account's league list. One request, yours to allow, and the
   cheapest rehearsal of the stash day there is.
7. **The branch prepared for the stash day has rotted**: in a signed-in
   mock world its checklist's commands would now pass against the mock.

## 1. What GGG gives, and what is not written here

**What the journal shows** (`python3 -I prep/journal.py` over
`download/sends.jsonl`): 11 of the 402 sends name `poe2`, every one 200
or 204. One HEAD and one GET of the list, one HEAD and 8 GETs of
characters, under `character-list-request-limit-poe2`
(`2:10:60,5:300:300`) and `character-request-limit-poe2`
(`5:10:60,30:300:300`), rule `Account`, HEADs uncounted. The 8
characters took 11.4 s, about 10 s of it one wait after the fifth GET
filled the ten-second window. The limit is 30 characters in five
minutes, so a larger account waits.

**What the bodies show** (`python3 -I items/q3.py`, `q45.py`,
`lead/claims_counts.py`): still `equipment`, `jewels`, `skills`, no
`inventory`, on 8 of 8. `metadata.version` is `1.0.0c` (our ledger says
`4.5.4f`, September's). Two characters' `class` ends in a digit. 33
passive overrides on 5 characters.

**What GGG's reference says, as your C++ session read it on
2026-12-13** (its issue 492, which I read; nobody here opened GGG's
page):

| Endpoint | For `poe2` | Asked by either app |
| --- | --- | --- |
| The account's characters | yes | yes, both |
| The account's stashes | no: headed "(PoE1 only)" | never |
| The account's league list, `/account/leagues/poe2` | yes: "realm can either be xbox, sony, or poe2"; its 3.30.0 changelog says the PoE2 form "is now correctly documented as enabled" | **never** |
| The public league list | yes, with a scope neither app holds | once, with no login: it answered PoE1's leagues |

This workspace's realm table still says the account's leagues are
"PoE1 only" (`crates/acquisition-protocol/src/realm.rs`, its module
doc, and C59). So the tool's belief that PoE2 has no league list rests
on a reading older than GGG's correction. What is observed: the
unsuffixed list answered 16 leagues, all PoE1's, while you hold 8 PoE2
characters in 2 leagues (`acq leagues --stored --expand --json`).

**The two ledgers.** My brief had the C++ file as a copy that drifted.
By your ruling there it is not: on 2026-12-02 the C++ repository
recorded that each app keeps its own (`acquisition-qt@dff58224`, its
ADR 0003). This repository's `AGENTS.md` and live-run skill still say
"`acquisition-qt` takes copies, never the reverse". Nothing was
renumbered: N1 to N46 and T1 to T34 are the same claims on both sides,
and each side then counted on alone, so N47 to N60 are different
claims in the two files (`python3 -I gt-diff/claims.py`: ours 62
N-claims and 53 T; theirs 60 and 35 at `ff21bc4f`).

Ours lacks 13 of theirs. Nine are PoE2 after the launch, from one
capture of 2026-12-13 on your account. Last night's download sees six
of them again in our own store, reads two differently (the version is
now `1.0.0c`; no passive override is `null` any more), and the ninth
is your own statement that the launch changed nothing. `CLAIMS.md`
drafts twelve claims and six amendments in our file's form, ours as
the observation and theirs as the second sample, and says what a merge
takes: no renumbering (36 files here and 16 there cite N47 and up),
every citation across the two names its repository, and one sentence
of `AGENTS.md` changed on your word. Nothing checks the ledger:
`docs/design` is outside `docs-check`.

One fact in it a design can lean on: **a PoE2 item names its own
class.** The first property of every worn item has type 109, no value,
and the class as its name: 84 of 84, both uniques among them, and none
of 21,292 PoE1 items (`items/q45.py`; recounted by the challenger).
The search research recorded this in September (`search/DIGEST.md`,
S9) and nothing reads it. Its limits: the 72 gems and runes carry no
such property and need the frame and the `support` flag; GGG's words
(`Ring`, `Flask`) are not the class table's (`Rings`, `Life Flasks`),
so they need a mapping or `class=Rings` becomes a new silent miss; and
everything seen is level 33 or lower. Your C++ app chose PoE2's game
data export instead, and guards against the one time it was published
with its translations empty.

## 2. What the tool makes of real PoE2 items

All counts are over your 156 items (66 gems, 84 worn items, 6 runes;
`items/REPORT.md`, `form/REPORT.md`). A control of 1,859 of your PoE1
items read with the same script left nothing reported unread either,
so "PoE2 reads worse" is true of class and category, not of mod lines.

| A player asks | PoE1 | PoE2 today |
| --- | --- | --- |
| Which leagues am I in? | listed | not listed: 0 of 16; the name is typed by hand |
| Download my things | tabs and characters | characters: 11 sends, 11 s for 8 |
| Find by name, rarity, base, words of a mod, a mod's number, level | works | works: all 314 lines read, 295 with numbers; markup on 63 % of them reduced; rune lines read with no change |
| Item category, class | works | terminal: undecided on 156, says why. Window: "No item matches this search" (#641) |
| Total life, total resistance | works | undecided on 156, says why |
| Damage per second | works | **wrong on 2 of 4 weapons**: 43.5 where the item's own ranges and speed give 66.7; 9.8 for 25.2. The window's filter, at 20 % quality: 52.2 for 75.4, 11.9 for 27.3 |
| Critical chance, block | works | **"lacks it"** on 14 items and 2 shields that show it (#643) |
| A mod with a number | works | a rune's conditional "Bonded:" line counts as the item's own: 6 of 21 matches for life of 20 or more are the runes themselves |
| Sockets and links | colours, links | a gem's support sockets are counted with gear's rune sockets (35 of the 40 items found are gems); links can never match |
| What a gem does; a skill a weapon grants | in the mod lines | not shown, not searchable (66 gems, 6 items), while `show` says nothing is unread (#648) |
| Its price | notes, tab names, by hand | by hand only, and `3 divine` is accepted on a PoE2 item (#27) |
| The same search on the trade site | a link | an address is refused by name; the same search as JSON runs as "exact, as the site reads it" (#647) |
| My character: class, level, slots, passives | not shown | not shown; the store holds the body |

**The window in a PoE2 league** (`form/shots/`, private; item art was
blocked in the run, so nobody has yet seen a PoE2 card as a player
will, and Update was never clicked there). The chooser lists
`Early Access (poe2)` after seven PoE1 leagues; "Path of Exile 2" is
written nowhere. By Tab shows the characters where tabs would be, each
with its count, and reads well. The form is PoE1's whole: 11 groups,
90 lines. Against your items (`python3 -I form/ask.py poe2`, 375
searches):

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
column reads "site undecided: …" on every row (#642). Adding a stat
offers PoE1's list: 47 of the 85 kinds of line on your PoE2 items have
no entry. The card is right in what it draws and leaves out the
granted skill (6), gear's sockets and what is in them (10 and 6), and
a gem's own numbers (66).

**Getting there.** For PoE2 alone, last night took about five commands
and one hand-written settings document: sign in, list the PoE2
characters, read the league names off them, write the policy with each
name exact and no `tabs`, apply once per league (`prep/REPORT.md`,
section 5; the first three are inferred from the journal's order). A
misspelled league draws the same note as a right one ("not among the
leagues fetched"), since the list it is checked against holds PoE1's
leagues only (#644).

## 3. Where the code assumes PoE1

Found by command (`code-poe1/REPORT.md`, each row with its own).

| Assumption | Count | Command |
| --- | --- | --- |
| Shipped reference tables, all PoE1's | 12 | `find crates -path '*reference*' -type f`, then `include_str!` in `src/` |
| … with a `realms` key | 6 | classes, categories, beast colours, defences, totals, currency |
| … whose reader asks the item's realm, and so says "undecided" | 5 | the first five; currency's column is read by nothing |
| … with no realm at all | 6 | properties, the trade catalogue, the site's filters, two form tables, the stat list |
| Places that assume a league has tabs | 10 | by reading the outputs; `git grep -n 'no tabs known\|priced tab names' -- '*/src/*.rs'` finds some |
| A league defaulting to `Standard` in production code | 4 | `git grep -n 'unwrap_or("Standard")' -- crates` |
| The one place a trade address is built | 1 | `crates/acquisition-search/src/trade.rs:402` |
| Sentences in README and the two references false for a PoE2 player | 9 | by reading; listed in the report |
| Test functions that name `poe2` | 78 of 2,118 | `python3 -I code-poe1/tests.py` |
| Fixture files that are PoE2's | 0 | `git ls-files \| grep -i poe2` |
| PoE2 characters the mock plays | 1 | `crates/acquisition-daemon/src/mockggg.rs:521` |

**Which mislead a PoE2 player** (a wrong thing shown as right, or a way
on that is a dead end), with the root of each:

| # | What | Root |
| --- | --- | --- |
| 1 | The window's "No item matches" for an undecided search (#641) | the window drops an honest answer |
| 2 | Damage per second without the element; critical chance and block as "lacks it" (#643) | a word GGG changed, not recognised, not reported |
| 3 | `show` says "unread nothing" over a granted skill and a gem's text (#648) | the same |
| 4 | A rune's conditional line read as the item's own | the same: a new array, read as an old one |
| 5 | A trade search's JSON run as "exact … as the site reads it" (#647) | PoE1 knowledge with no game on it |
| 6 | A price in a PoE1 currency taken on a PoE2 item (#27) | the same; the table names its realms and nothing asks |
| 7 | Defences and DPS "at 20 % quality" by the PoE1 site's rule | the same; whether PoE2 works so is not known here |
| 8 | `acq leagues` ("a new league is listed here the day it opens"); the note on every PoE2 plan; a `leagues` job that names `poe2` and returns PoE1's (#644) | the same: an answer that is PoE1's and does not say so |
| 9 | `acq tabs` offers two commands, both refused; `shop render` says to price an item, then blocks it (#645) | words that assume a stash |
| 10 | Sockets counted across gems and gear; links | a PoE1 idea with nothing to read |
| 11 | README: "Path of Exile 2 follows at its launch." | it launched |

**Which only waste:** the form's 32 PoE1-only lines and its Map, Heist
and Sanctum groups; "site undecided: …" on 156 of 156 rows; the list of
every PoE1 category id in each `show --json` (1,652 of 4,429 bytes);
"no stash tabs" on every PoE2 policy line; the words "By Tab" and
"Tab"; "(poe2)" for the game's name.

**And one that misleads the builders** (#646). The mock's PoE2 routes
answer under PoE1's policy names and share PoE1's counters, where the
real ones end in `-poe2` and count apart; its PoE2 character has an
`inventory`, which no real one has. A test or a seat in a PoE2 mock
world rehearses a service that is not GGG's.

## 4. Two roots, and what you have already ruled

**What went right, first.** GGG writes PoE2 as a fourth `realm`. The
workspace copied that at the wire (C58, C59), keeps GGG's body as it
came, and reads every array whose name ends in `Mods`. That is why
PoE2 loaded with no fault and rune lines appeared unasked.

**Root one: PoE1 knowledge that does not say which game it is for.**
To a player three realms are platforms of one game and the fourth is
another game. Nothing in the code says "game" (`git grep -n 'enum Game'
-- crates` finds none), so each table had to remember by itself. Five
have a reader that asks the item's realm, and each answers a PoE2
question "undecided: no table for realm poe2". The currency table shows
that a column is not enough: all 42 rows name their realms, the loader
refuses a row that names none, and `3 divine` was still accepted on a
PoE2 item, because no reader asks.

You ruled this for the C++ app on 2026-12-07: "The game is derived
from the realm … one function gives the game: `poe2` is Path of Exile
2; `pc`, `sony` and `xbox` are Path of Exile 1", and no game is stored.
The same ruling fits here. What it means in this tree is narrower than
"add a column": a reader of PoE1 knowledge takes the item's realm and
answers "undecided" for the other game, and the property table needs it
per name, since ten of the twenty form lines that work in PoE2 today
(attack speed, armour, evasion, energy shield, the attributes, quality,
gem level) work because PoE2 shares those names.

**Root two: what the tool did not recognise, it did not report.** The
bodies held `Cold Damage`, `Critical Hit Chance`, `Block chance`,
`grantedSkills` and `gemTabs`. The store kept them; no reader knew the
words; and the answers were "lacks it" and "unread nothing". The
damage names are constants in the code, which no table's column would
have caught. This root is not about PoE2: it is what will happen in
PoE1 the next time GGG renames a thing, as it did on 12-18. The tool
already has the place to say it, `unread`, and an item's displayed
property or key that no reader takes is not put there. Said there, the
first look at real PoE2 items would have listed "Critical Hit Chance:
14 items" on the day, where it took six readers to find.

Neither root alone is the honest account; the table above marks which
is which. Both are internal design, a session's to build.

**The parking.** PoE2 was parked here as "the stash route". You weighed
that on 12-12, against the launch: no new endpoint, so the route came
off the road and the branch "stays as it is". That was right for the
route. What was not looked at then, because it sat in the same park:
the README's promise, the class GGG states (known since September),
the trade site's "Not doing" line, the realm table's "PoE1 only" on a
league list GGG has since corrected, and your own two rulings in the
other repository. This is the governance study's "decided once" in a
milder form than I first wrote: the decision was weighed again, and
only against the event it named.

## 5. The strategy

### What Acquisition should be for a PoE2 player this month

What is known. The stash is what a player opens Acquisition for, and
GGG documents none for PoE2. You expect that to last ("it might be
months") and you chose, for the C++ app, to give players their
characters meanwhile; v0.19.0 does, with categories from PoE2's game
data, the price and shop menus hidden, and a guide that says what
works (`readers/cpp-poe2.md`). You put PoE2's players at ten to one.
On record in that repository's 310 issues and 7 discussions, one
comment by someone else names PoE2, from 2024; its forum, Discord and
the older upstream repository were not read, so that is a floor.

What follows for this workspace, in order:

1. **Honest, before anything else.** Say what it is before sign-in
   and in the README: for PoE2, your characters' worn gear and skill
   gems, because GGG offers tools nothing else. And give no wrong
   answer: the eleven rows of section 3. This is one or two steps, and
   it needs no data from anyone.
2. **Read what GGG's body already says.** The slot an item is worn in,
   the class it states, a gem's own text, a weapon's granted skill: all
   are in the stored body and none is shown. With them an agent can be
   handed a character as a character, which is this workspace's own
   ground (the terminal and the MCP server). The limits are real: a
   passive is a number until PoE2's tree data is held, and a class
   reads `Witch3` until someone learns what the digit says.
3. **Ready for the stash day.** Below.

What I would not build this month is a second PoE2 window to match the
C++ app's. That is a judgment, and the same lack of evidence cuts
against my second point: nobody on record has asked for an agent's
view either. If `alpha.2` goes out, its first PoE2 users are the count.

### The day GGG ships a PoE2 stash endpoint

**What changes that day.** Three contacts, yours, a fresh daemon each,
under a ceiling of three sends: the list, one tab, one page of a tab
if there is one. Then the claims, and one row of the realm table. Most
of the path is ready: admission, the route, the pacing (the policy's
name and limits are learned from the headers), storage, the tab list,
the search and the window's places are keyed by realm, and the shared
test world already stores and searches a PoE2 stash tab
(`acquisition-client/tests/harness/seeded.rs:598`). Not ready, by
reading (`prep/REPORT.md`, section 2): the tests that pin "a PoE2
league has no tabs" in three crates; the words "map or unique tab";
and two things that would be new wrong answers on the day, a tab's
name read as a price in PoE1's currencies, and shop links.

**What must wait for the first real body:** the list's shape, tab
types, whether folders and pages exist, a stash item's place and
`inventoryId`, the policy's name, and whether a PoE2 price is written
anywhere a tool can read. A mock PoE2 stash written before that is a
guess.

**The branch `prep/poe2-stash`.** Your word on 12-12 was that it
"stays as it is". Since then: it is 1,640 commits behind
(`git rev-list --count 9df29bc6d..99f139264`); replaying it conflicts
in 8 files (`prep/conflicts.sh`), all words or a test's expectation;
and its checklist's contact commands name no provider, where since C88
a build made in the tree talks to the mock. Run as written they would
fail for want of a login, or, in a signed-in mock world, answer 204,
200 and an empty list: what a pass looks like. Its one change is one
arm of one function. A branch is held true by nothing.

**A rehearsal exists today.** The stash day's procedure is: GGG
documents a realm on a route; one row of the realm table; one first
contact; a claim; the mock follows. GGG documents exactly that for the
account's league list, and this tool has never asked it. One GET with
no HEAD (N39; the PoE1 form of the route allows 5 in 10 seconds). It would give
PoE2 a league list, settle the realm table's stale "PoE1 only", and
run the whole first-contact path once with nothing at stake. Its
product value is small (a PoE2 player's leagues are on their
characters); its value is the rehearsal.

**What else could be ready, each of which is also true today** (so
none is lost if the endpoint never comes):

1. The wrong answers gone, by the two rules of section 4.
2. PoE2 leagues in the list a player meets.
3. The class, the slot, a gem's text, a granted skill.
4. A mock that plays PoE2 as it is (#646): a body cut from real ones
   with the names replaced.
5. The first-contact checklist corrected and kept on `main`.
6. Your sitting at the PoE2 trade site (`SITTING.md`): the form, the
   categories, the currencies for #27, and whether pricing has a PoE2
   form at all.
7. A release path that has run. The governance study counts 4,039
   commits since the last pre-release. If the day comes before
   `alpha.2`, a tool ready in code cannot reach a player.
8. Someone watching for the day. The only notice is GGG's changelog.
   Its 12-18 change reached this workspace four days later, and your
   C++ app three days later.

### The smallest honest thing to ship first

One step: **"PoE2 says what it is."**

- The README's and the release notes' line (the release department
  drafted it).
- A PoE2 league is listed where the store holds a character in it;
  the false note goes; `acq tabs` there says GGG offers no stash for
  Path of Exile 2 (#644, #645).
- Damage, critical chance and block read PoE2's words (the evidence is
  GGG's own bodies in your store), or say undecided (#643).
- The window says "undecided" where the search did (#641), and its
  Price cell holds a price or nothing (#642).

**One thing for the first-run design.** The player study has the
window look up "the account's leagues and characters" after sign-in.
If that lookup is PoE1's alone, a PoE2-only player signs in and is
offered sixteen PoE1 leagues that hold nothing of theirs, and their
own are absent. If it also lists the PoE2 characters (two more sends,
one of them counted), a PoE2 player's first run is short: a click, and
eight characters in eleven seconds.

## 6. Your decisions, in asking order

Two of these are the player note's own, with a part added; they are
marked, so that each is asked once. Recommended first in each.

1. **What is a PoE2 player told, and does this tool get a PoE2 window
   of its own now?** (The player note's decision 8, widened.) *Told
   before sign-in: your characters' worn gear and skill gems only, and
   why; the wrong answers fixed first; no second window this month,
   the C++ app has one* (recommended). *The same, and bring this
   window up to the C++ app's for PoE2:* you expect months without a
   stash, and the window is how a new player comes in; it is several
   steps for people not yet heard from. *Hide PoE2 until stashes
   exist:* gives up what works.
2. **After sign-in, are a player's PoE2 characters looked up too, so
   their PoE2 leagues appear without typing?** (The player note's
   decision 4, which counted "two small requests"; with PoE2 it is
   two more sends.) *Yes, for everyone* (recommended): one list of
   leagues, each with what the player has there. *Only after the
   player picks "Path of Exile 2":* nothing extra for PoE1-only
   players; a choice before the first item. *As now:* the league typed
   at a terminal.
3. **Is a character, shown as a character, part of what Acquisition
   is?** Class, level, what is in each slot, each skill with its
   supports and its text. *Yes, at the terminal and for agents first*
   (recommended); passives stay numbers until tree data is held. *In
   the window too.* *No:* Acquisition is for stashes, and PoE2 waits.
4. **May the tool ask GGG once for your PoE2 league list?** One
   request to an endpoint GGG documents for PoE2 and neither app has
   sent. *Yes, as a first contact you run, and as the rehearsal of the
   stash day* (recommended). *No:* leagues from characters are enough,
   as the C++ app does. *Later.*
5. **Will you sit once at the PoE2 trade site?** Four files, the page
   and nine searches (`SITTING.md`); my guess is under half an hour.
   It needs your word that the PoE2 site may be read as the PoE1 site
   is, and it ends the standing refusal to look at PoE2 trade. *Yes,
   before the stash day* (recommended): the form, the categories, the
   currencies, and whether pricing exists there. *On the stash day.*
   *Not until someone asks.*
6. **Do your two C++ rulings hold here too?** That each app keeps its
   own list of facts about GGG (this repository's entry file says the
   C++ app copies ours), and that the game is derived from the realm.
   *Yes to both* (recommended): we take the twelve facts of
   `CLAIMS.md` as claims of our own that name their source, and one
   sentence of the entry file changes. *Ours is the one home:*
   reverses your ruling there. *Leave both.*
7. **What becomes of the branch prepared for the stash day?** You said
   on 12-12 that it stays. *Delete it now; its checklist, corrected,
   goes on `main` and its one change is three lines in the issue*
   (recommended): as written its commands no longer reach GGG. *Replay
   it at each release:* 8 files of conflicts each time. *Leave it.*
8. **How will you know the day GGG ships PoE2 stashes?** *A session
   reads GGG's developer changelog each day one runs, and writes on
   the issue when the stash section changes* (recommended): one page,
   which the register of outside sources already counts as sanctioned,
   read by a tool and never by the daemon. *You look, as now.* *Your
   users tell you.*

## 7. Filed, and added to issues

- Filed, each a plain fault with its evidence: #644 (a PoE2 league is
  in no league list, and its note always fires), #645 (`acq tabs` and
  `shop render` send a PoE2 player to refused commands), #646 (the
  mock's PoE2), #647 (a trade search called exact over PoE2), #648
  (`show` says nothing is unread).
- Comments with evidence: #643 (damage per second), #27 (a PoE1
  currency taken on a PoE2 item), #475 (the checklist against the
  mock, the distance, the conflicts), #644 (a correction, below).
- Filed tonight by the `real` department and confirmed here: #641,
  #642, #643.
- A correction I owe: #644 to #648 each say "the first real PoE2 data
  in a store here". It is the first since the launch.

## 8. What I did not check

- GGG's developer pages: nothing was fetched. What the reference says
  is as your C++ session recorded it on 12-13.
- Anything of the PoE2 trade site, and whether PoE2 prices are written
  where a tool can read them. Every statement here about what PoE2 the
  game has or lacks beyond your 156 items is a reader's belief.
- Characters above level 33: no jewel, waystone, corrupted or
  desecrated item, and two uniques. A zero is not evidence.
- The MCP server was read, not run. No test was run and nothing was
  compiled: the tests the stash change would break, and what a realm
  on the property table would do to the ten shared lines, are by
  reading.
- The window over a PoE2 league was driven headless with item art
  blocked; nothing behind Update, Stop or Sign in was tried.
- "Ten to one" is your estimate; nothing here measures it. No other
  tool was looked at.
- Whether the registration's scopes would cover a PoE2 stash.

**Conduct, plainly.** Two readers and I read your C++ repository's
issues, releases and discussions with `gh`, which my rules for them
had not allowed (reading only; nothing changed). One reader clicked a
character's row in the window over your store, outside the clicks I
had listed. A file `user.db` appeared in your real store's folder at
00:18: a read of the saved searches creates it; which session's read
did was not traced.

## What the challenge changed

Withdrawn: "no league list" as a fact about GGG; "nothing weighed the
park again"; "the first real PoE2 data"; "every wrong answer comes
from a table with no realm" (two roots now, and the currency table as
the counter-case); "the loader refuses" as the remedy; "only this tool
can"; the class from GGG's property as a question for you (it is a
session's, with its limits stated); a weekly watch. Added: your two
rulings and your words of 12-14; the league list as a decision; the
sitting's bounds, which could not tell two readings apart as first
written.
