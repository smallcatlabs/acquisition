# A first sitting at the PoE2 trade site: prepared, not run

For the owner. Nothing here was fetched, and no link was composed:
the tree has no recorded fact about the PoE2 trade site (T4: "whether
PoE2 has a trade site of its own was not read"; the only trace is a
test's URL, `/trade2/search/poe2/Standard/…`, with no source). So this
is the sitting of 2026-09-12 over again, for the other game: a read of
what the site is, before any search is composed from rows.

**Before it, two things only you can do.**

1. `SURFACES.md` registers "the trade site, `pathofexile.com/trade`".
   The PoE2 site needs its own words in those two rows, by a commit
   that says why (the file's rule), and `decisions/trade.md`'s "Not
   doing" line on PoE2 trade is lifted or kept.
2. You sign in and sit: four files to save, the page to save, and
   nine searches by hand. My guess is under half an hour; nothing here
   measured it. No tool opens anything.

## Part 1. What the site is (four files and a page)

As `search/trade-query/MANIFEST.md` records for PoE1: save the page
("Webpage, Complete") and the four data answers the page loads, dated,
and add their rows to that manifest. The questions each answers:

| Saved | Question | What it decides here |
| --- | --- | --- |
| The page and its address | Where is the site, and how do realm and league stand in a search's address? Which leagues does it list? | The claim T4 lacks; whether `acq search --trade` can read a PoE2 address at all |
| `filters` | Which groups and filters does the PoE2 form have? | The window's form for a PoE2 league: today it draws PoE1's 90 lines, of which 20 find anything |
| `items` | Which categories and base names does the site know? | Item Category in PoE2, undecided on 156 of 156 items today; a check of the class GGG's own item states (draft 5 of `CLAIMS.md`) |
| `stats` | Which stat ids and kinds (explicit, implicit, rune, and what else)? Are ids shared with PoE1 for the same words? Are there pseudo totals? | The stat finder (47 of 85 line templates on real PoE2 items have no entry today) and the totals, undecided on 156 of 156 |
| `static` | Which currencies, under which ids and names? | Issue 27's rows, each with its evidence (C68) |

## Part 2. Nine searches by hand

Each is one search typed into the site's form, its request and answer
saved as the September ones were (`q1-request`, `q1-search`,
`q1-fetch`). The kinds are chosen from what your eight characters
carry; the private list of which item to type for each is
`runs/overnight-2026-12-22/poe2/lead/sitting-items.txt`.

| # | Search | Question |
| --- | --- | --- |
| p1 | A unique you own, by name | The address and the query's shape; the status choices; how the listed item's body differs from the API's (keys only) |
| p2 | Your own account as seller | Probably nothing: everything of yours the tool holds is worn or socketed, and nothing recorded says a worn PoE2 item is listed. If something does show: from where, and how does an item come to be listed in PoE2 (a public tab with a note, a tab's name, a price set in game with no note)? What does `listing` carry? |
| p3 | Any listed one-hand mace with one element, damage per second between 55 and 65 | Does the site add `Cold Damage` into its DPS, and does it count quality as PoE1's site does? Read the answer's own computed figures against the item's ranges and speed. (For the tool's own case the readings are 43.5 or 52.2 without the element and 66.7 or 75.4 with it, so only a bound between 52.2 and 66.7 tells them apart.) |
| p4 | The same weapon, critical chance at least 5 | The filter's name and what it reads |
| p5 | A shield, block at least 20 | The same, for block |
| p6 | A piece of gear with a rune socket, by socket count | What a socket filter counts in PoE2: rune sockets alone, or a gem's too? Is there a filter by socket kind? |
| p7 | Any listed body armour of low quality, with an armour bound just above what it displays | Whether a defence is read at the item's quality or at a maximum, as PoE1's is (the tool's `armour.q20` answers in PoE2 today on PoE1's rule, unverified). The bound must lie between the displayed value and that value at 20 %: for a piece showing 107, about 120 |
| p8 | A ring with `+# to maximum Life` at least 30, as an explicit stat, and again as a rune's line | Whether a rune's line counts under the explicit id, and whether a rune's conditional (bonded) line counts at all |
| p9 | A skill gem and a support gem, by category and level | The gem categories, and what of a gem the site can be asked |

The site answers with other sellers' items, so each search is read
from what it returns: a listed item's own ranges, speed and quality
against the figure the site computed or the bound it passed. A search
that finds nothing has found nothing about the site until the same
search with one bound loosened finds something (the skill's rule).
These were written without sight of the site; the first page of Part 1
may show that a search here has no filter to ask it with.

## What the answers become

- A fact of the site: a claim of `docs/design/trade-ground-truth.md`,
  under "The item search", dated.
- The form: a second filters capture beside PoE1's, and the window
  chooses by the league's game.
- A currency: a row of the currency table with its realm, which the
  price check must then read (issue 27: the column exists and nothing
  consults it, so `3 divine` is accepted on a PoE2 item today).
- Whether pricing has a PoE2 form at all: p2 decides it. If a PoE2
  price is set in game and no note is written, the half of Acquisition
  that prices has nothing to write there, and the note's stash-day plan
  loses that part.

## Not asked at this sitting

The pseudo totals' definitions (the sittings of `search/pseudo-stats/`):
only after Part 1 says PoE2 has any. The bulk exchange. Anything of the
forum.
