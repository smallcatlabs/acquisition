# window-arrival — the window while a league downloads (#702)

#702 cut again after #706 and #707; where the two differ, this governs.

## Goal

A player watching a league download, or coming back to one, reads what
is still to arrive and never a count that only looks finished; reads
each line of a refresh as its own league's; and clicks a row that does
not move as lines come and go.

## Inputs

- #702, its body and its comment.
- Hold: C16 (the page composes nothing), C46 (shared semantics in
  Rust), C146 (a count says what it counts), C162 (coverage is one
  derivation, held in the store), C206 (a kept thing is found by its
  key), C208 (the window's rules crate links the search and the store
  alone), C232 (a click is a command), C187 (a page's rule has a browser
  test), C122 and C153 (pinned once, one golden a wording).
- Code: the window crate's `outline.rs` and `window.rs`, the search's
  `places.rs`, the verbs' `refreshes.rs`, `refresh.rs` (`RoundDocument`)
  and `words.rs`, the desktop's `main.rs` and `page/`.
- CI: `TEMPLATE.md`'s three commands.

No click gains a meaning and the protocol is not touched. A build that
finds otherwise stops.

## Decisions

1. **"Still to come" is one predicate, in the store.** A place is still
   to come where it was never fetched, is no folder, and is not a page
   GGG's listing counts empty while the store holds nothing at it. The
   last clause is the planner's `is_empty_page`, over listing metadata
   that `TabRow` does not carry, so `Place::never_fetched` counts such
   a page for ever. The clause moves to the store, the planner reads it
   there, and the row gains what it needs without printing it: no JSON
   of `tabs` or a plan changes.
2. **A head says what under it is still to come, beside its count**:
   `9 · 3 pages not updated yet`, a folder's in tabs, with the pages of
   the tabs it holds. It counts every place under the head, at any
   depth, listed under the query or not. A tab itself never fetched
   says `not updated yet`, as now, and a page listed empty shows its
   plain `0`. The words are the document's, not the page's (C16).
3. **One sentence of the league always stands in the footer**, beside
   the item count, whatever the query and the layout. It is made of the
   league's two listings, the stash's and the characters':
   - A listing never seen is unknown, not empty: it is said to be not
     looked up yet, and nothing is then said to be all here.
   - Over what is listed: how many tabs and characters are not updated
     yet, or, both listings seen, that all are. A listing seen and
     empty adds none.
   - Apart, since Update leaves them out by design: how many pages of
     map and unique tabs are not, also beside an "all".
   - PoE2 shares no stash, so there it speaks of characters alone
     (`Family::accepts` in the store or protocol says which realms).
   The footer's height is the same for every such text. `NOT_UPDATED` goes from the list's notice, this
   sentence holding its case; an empty list under a query still never
   says that nothing matches where nothing has been fetched.
4. **A refresh's lines are its league's.**
   - `RoundDocument` carries its realm and league and is headed by
     their name. A round of several leagues or none, which only one
     started elsewhere can be, says what it says today.
   - The page shows the window's own round while it is open wherever
     the window stands, since Stop is its button; once over, only where
     the league shown is its own. An offer, and a refusal of a click
     made in a league, show only in that league. The refusal for want of
     a league shows only while none is shown; any other refusal of no
     league (a login's) shows everywhere. Coming back to the league shows
     them again unless a later click took their place: one round, one
     offer and one refusal are kept, as now, and no history per league.
     Refreshes started elsewhere stay as they are.
   - The page compares the two documents it holds, so a change of league
     waits for no reading.
5. **A league has one name in the window.** Today the chooser says
   `Standard (pc)`, an offer `Standard`, and PoE2's
   `Standard (Path of Exile 2)`. One function names it, the game always
   said (`Standard (Path of Exile 1)`, a console by its platform), in a
   crate both the verbs and the window's rules link; `leagueWords`
   leaves the page. A sentence that says to choose a league uses
   the chooser's words. The terminal's and the MCP's texts do not
   change.
6. **Update is not clickable where no league is shown**, unless it is
   Stop. The program keeps its refusal for a page that asks anyway.
7. **Nothing that comes or goes by itself stands above the rows.** The
   login's, the refresh's, the offer's and the others' lines go under
   the panes, over the footer, and the list's notice (`#says`) goes
   under the list. They take their height from the list's end, so a row's
   place on the screen stays. With no account, where the panes are
   hidden, the login's lines stay under the bar. A list scrolled to its
   very end may still move as lines go: accepted.
8. **The button says `Sign in again` once an account stands**, and so
   does every sentence of the window that names it then; with none,
   `Sign in`.

## Find first

- Who judges a place fetched, never fetched or empty:
  `git grep -nE "is_empty_page|never_fetched\(|metadata\.get\(\"items\"" -- crates`
- Who makes a `TabRow`: `git grep -nE "TabRow \{" -- crates`
- Who else counts the never fetched, and when a listing was seen:
  `git grep -nE "never_fetched|ListingSeen" -- crates/acquisition-store/src crates/acquisition-search/src`
- Who carries one whole, to see that no JSON gains a key:
  `git grep -nE "Vec<TabRow>|Tab\(TabRow\)" -- crates/*/src`
- How a league is spelled:
  `git grep -nE "league_named|leagueWords|\(pc\)|Path of Exile 2\)" -- crates README.md`
- What names the button: `git grep -nE "SIGN_IN|Sign in" -- crates README.md .claude tools`
- What pins the lines and where they stand:
  `git grep -nE "NOT_UPDATED|not updated yet|#says|#refresh|#login|#offer|#others|#counted|leagueWords" -- crates tools .claude README.md`

## Done when

- The planner and the window's list read one predicate for a page
  listed empty, and a store or search test holds it over the three
  cases: listed empty, listed with items, no count listed.
- The window crate's list tests hold, over one world: a map tab part
  way through its pages, a folder over tabs never fetched, a page
  listed empty; a head that matches a query whose places still to come
  the query leaves out, pages of a tab in a folder among them, still
  counting them; and the footer's sentence with some to come, with all
  here, with all but pages, with each listing unseen, in a PoE2 league,
  and under a query that matches nothing.
- A golden holds a round's document with its league, and the terminal's
  and the MCP's goldens and references are unchanged by this step.
- A browser test shows, for a round that ended and a refusal made in one
  league, that each is gone in another league and back in its own, and
  that an open round stands in both, named; and that the refusal for
  want of a league goes once one is chosen.
- A browser test measures the top of the list's first row before and
  after each of the login's, refresh's, offer's, others' and the
  notice's lines come and go, and finds it unmoved; and with no account
  the login's lines are in view.
- Browser tests hold Update off on the chooser and both of the button's
  labels.
- The README's window section says what the window now does.
- The gate is green on the step's tree.

## Not in scope

- What a places document carries that nothing reads: #638, next.
- A nameless page's id, and counts on the chooser: #427. The card and
  the column heads: #431. A finished job's tab by its id: #657.
- What Update fetches; any new button.

## Rules

`TEMPLATE.md`. Report: `TEMPLATE.md`.
