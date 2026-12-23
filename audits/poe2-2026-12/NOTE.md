# What Acquisition is for a Path of Exile 2 player

2026-12-23, for the owner, branch `study/poe2`. Cut from `NOTE-LONG.md`;
the foot names the cuts. Read over your real store with no daemon (8
PoE2 characters, 156 items) using the programs kept at `1149a1881`. Six
readers, then a challenger who broke a third of the first draft.
Commands and outputs: `runs/overnight-2026-12-22/poe2/<reader>/`.

**In short.** For PoE2, GGG gives a tool the character and no stash.
This tool takes that in whole and is honest about most of what it
cannot say, but wrong without saying so in eleven places. You have
already ruled the direction, in the C++ repository, and it has not
reached here. Only the stash route needs GGG; the rest needs bodies
you hold and one sitting.

## 1. What is true of GGG and not written here

- **Yours, from the other repository.** 12-07: "The game is derived
  from the realm … one function". 12-14: characters go ahead without
  stashes, "because it might be months". v0.19.0 shipped that hours
  ago. Here PoE2 is still parked behind the stash route.
- **GGG documents a PoE2 league list** for the account, corrected in
  its 3.30.0 changelog (your C++ issue 492, read 12-13). Neither app
  has asked it. Our realm table still says "PoE1 only". Stashes are
  headed "(PoE1 only)".
- **The two ledgers** are not copy and original. By your C++ ruling of
  12-02 each app keeps its own; our entry file says the C++ app copies
  ours. N1 to N46 agree; N47 to N60 are different claims on each side
  (`gt-diff/claims.py`). Ours lacks 13 of theirs. `CLAIMS.md` drafts
  twelve claims and six amendments from last night's bodies, theirs as
  the second sample. A merge renumbers nothing.
- **A PoE2 worn item names its own class**: 84 of 84, none of 21,292
  PoE1 items (`items/q45.py`). Known since September, read by nothing.
- This is not the first PoE2 data here (five characters on 09-02); it
  is the first since the launch.

## 2. What the tool makes of your 156 PoE2 items

| A player asks | PoE2 today |
| --- | --- |
| My leagues | not listed: 0 of 16 (`acq leagues --stored`); typed by hand |
| Download | 8 characters, 11 sends, 11 s (`prep/journal.py`) |
| Name, rarity, base, a mod's words or number | works: all 314 lines read |
| Item category, class, totals | "undecided" on 156, with the reason; the window says "No item matches" (#641) |
| Damage per second | **wrong on 2 of 4 weapons**: 43.5 where the item's ranges give 66.7 |
| Critical chance, block | **"lacks it"** on 14 items and 2 shields (#643) |
| What a gem does; a granted skill | not shown (66, 6); `show` says nothing is unread (#648) |
| Price | `3 divine` accepted on a PoE2 item (#27) |
| My character | not shown; the store holds it |

The window lists `Early Access (poe2)` after seven PoE1 leagues and
shows characters where tabs would be, which reads well. Its form is
PoE1's: of 90 lines, 20 find PoE2 items (`form/ask.py`). Getting PoE2
in took five commands and a hand-written settings file.

## 3. Where the code assumes PoE1

Twelve reference tables ship, all PoE1's. Five have a reader that asks
the item's realm and so answer "undecided". The currency table names
its realms and nothing asks. Six name none (`code-poe1/REPORT.md`).
78 of 2,118 tests name `poe2`; no fixture is PoE2's; the mock plays
PoE2 under PoE1's rate limits, with a backpack no real character has
(#646).

**Mislead:** the window's "No item matches"; damage, critical chance
and block; "unread nothing"; a rune's conditional line read as the
item's own; a trade search called "exact" (#647); the PoE1 currency;
quality figures by PoE1's rule; `acq leagues` and a note that fires on
every PoE2 league, misspelled or not (#644); two answers that offer
refused commands (#645); sockets; the README's "follows at its launch".
**Only waste:** 32 form lines for things PoE2 lacks; "site undecided"
on every row (#642); "(poe2)" for the game's name.

**Two roots.** PoE1 knowledge that never says which game it is for:
your C++ ruling fits, as a reader that asks the item's game. A column
is not enough: currency has one. And what the tool did not recognise,
it did not report: `Cold Damage`, `Critical Hit Chance` and a gem's
text were in the stored body, and the answer was "lacks it". That one
is not about PoE2. It is the next rename in PoE1 too.

## 4. The strategy

**This month.** Not a second PoE2 window: your C++ app has one. In
order:

1. *Honest.* Say before sign-in what PoE2 gets, and give no wrong
   answer. One or two steps, no data from anyone.
2. *Read what GGG's body already says*: the slot, the class, a gem's
   text, a granted skill. Then an agent can be handed a character.
   Passives stay numbers until tree data is held.
3. *Ready for the stash day.*

Nobody on record has asked for either window or agent view (one
outside comment in the C++ repository, 2024; forum and Discord
unread). `alpha.2`'s first PoE2 users are the count.

**The stash day.** Three contacts of yours, the claims, one row. Most
of the path is keyed by realm already. Waiting on a real body: tab
types, pages, an item's place, and whether a price is written where a
tool reads it. The branch is not that readiness: 1,640 commits behind,
8 files of conflicts (`prep/conflicts.sh`), and in a signed-in mock
world its contact commands now pass against the mock.

**A rehearsal exists today:** the PoE2 league list. One documented
request, never sent, and the same procedure as the stash day.

**Ready before the day, each also true today:** the wrong answers
gone; PoE2 leagues listed; class, slot, gem text; a mock cut from real
bodies; the checklist on `main`; your sitting (`SITTING.md`); a
release path that has run; someone reading GGG's changelog (12-18
reached here four days late).

**The smallest honest thing first: "PoE2 says what it is."** The
README line; PoE2 leagues from the characters; damage, critical chance
and block in PoE2's words or undecided; the window says "undecided";
the Price cell holds a price or nothing.

**For the first-run design:** if the sign-in lookup is PoE1's alone, a
PoE2-only player is offered sixteen PoE1 leagues and none of theirs.

## 5. Your decisions, in asking order

Recommended first. 1 and 2 are the player note's 8 and 4, widened.

1. **What is a PoE2 player told, and does this tool get a PoE2 window
   now?** *Told before sign-in: worn gear and skill gems only, and
   why; wrong answers fixed first; no second window this month.* *The
   same, and this window brought up to the C++ app's:* you expect
   months without a stash; several steps for people not yet heard
   from. *Hide PoE2 until stashes exist.*
2. **After sign-in, are PoE2 characters looked up too, so PoE2
   leagues appear without typing?** *Yes, for everyone:* two more
   sends. *Only after the player picks Path of Exile 2.* *As now.*
3. **Is a character, shown as a character, part of Acquisition?**
   *Yes, at the terminal and for agents first.* *In the window too.*
   *No: PoE2 waits for stashes.*
4. **May the tool ask GGG once for your PoE2 league list?** *Yes, as a
   first contact you run and the stash day's rehearsal.* *No: leagues
   from characters are enough, as in the C++ app.* *Later.*
5. **Will you sit once at the PoE2 trade site?** Four files, the page,
   nine searches; it ends the standing refusal to look at PoE2 trade.
   *Yes, before the stash day:* form, categories, currencies, whether
   pricing exists there. *On the day.* *Not until someone asks.*
6. **Do your two C++ rulings hold here?** Each app keeps its own list
   of facts; the game is derived from the realm. *Yes to both:* we
   take the twelve facts as claims that name their source. *Ours is
   the one home.* *Leave both.*
7. **The branch prepared for the stash day?** You said on 12-12 it
   stays. *Delete it; its checklist, corrected, goes on `main`.*
   *Replay it at each release.* *Leave it.*
8. **How will you know the day?** *A session reads GGG's changelog
   each day one runs:* a sanctioned page, never the daemon. *You look,
   as now.* *Your users tell you.*

## Filed

#644 to #648, each a plain fault; evidence added to #643, #27 and
#475. The `real` department's #641 to #643 are confirmed here.

## Not checked

GGG's pages (nothing fetched). The PoE2 trade site. Characters above
level 33: no jewel or waystone. The MCP server, by running it. Item
art, and Update in a PoE2 league. No test was run. "Ten to one" is
yours. Two readers and I read your C++ repository's issues with `gh`,
beyond the rules I had set. A file `user.db` appeared in your real
store at 00:18 from some session's read of the saved searches.

## What the cut lost

The journal's lines and GGG's reference as a table; four rows of the
items table and the form's six classes; the mislead list with each
root; the counts of section 3; what went right at the wire; how the
parking was weighed on 12-12; what is not ready for the stash day;
the limits of the class GGG states; each option's cost; what the
challenge withdrew. All are in `NOTE-LONG.md`.
