# desktop-579 — The window's list redraws as a refresh lands

Issue #579, step 2 of `roadmap/briefs/desktop-refresh.md` (section 2.5,
and what 2.2 says of the store's mark). Builder: Opus.

## Goal

The list on screen follows the store by itself. While a refresh lands,
whoever started it, each change is drawn with no act: the scroll
offset, the pick, its card, the focus, a text half typed and a click
half made all stay. A window nobody touches still asks the daemon
nothing.

## Inputs

- C16 (a page holds nothing its URL and one feed line cannot rebuild;
  the basis is the only version there is, and the feed says only that a
  basis moved) and C98 (every answer is labelled with one basis, checked
  before it is given).
- C233 (the window asks the daemon nothing while it watches no refresh),
  C232 (nothing is sent without a click), C202 and C46 (the page draws
  and decides nothing), C208 (the window's rules link the search and the
  store alone, and read no clock), C206 (what a window keeps is found by
  a key), C187 (a script's rule is held by a browser-driven check), C122
  and C153 (pinned once, at the lowest crate; a finding joins a surface
  that exists), C185 (a measurement runs alone).
- `crates/acquisition-desktop/src/page.rs` (each script owns one thing),
  its scripts' headers, and `Window::ask`'s doc.
- CI: `TEMPLATE.md`'s commands. At `645b2a91c`, the commit this branch
  is cut from: Gate (Linux) 50971546508, Gate (Windows) 50971546545 and
  Breakers 50971546498, each `success`.

## Decisions

1. **The mark is the basis, and has no second name.** `Drawn::basis`
   moves to `Document::basis`: a drawn list's is its corpus's, any other
   body's is the store's as it stands. `Basis::standing(store, intent)`
   in the search is the one reading of it, no corpus read, and
   `Corpus::is_current` becomes its comparison with the corpus's own.
2. **The feed is the poll the page already has.** The three `update`
   routes answer one shape, a refused click too: `round` (the verbs'
   document, absent before a round), `refused` (what the last click was
   refused for, absent once one is accepted) and `basis` (the store's,
   absent where an ask holds the window or the store cannot be read: the
   next poll says it). The next poll comes when the round's own `again`
   says while it is open, else after five seconds, a number the page's
   script alone holds. The basis is read after the round, so a round's
   end is never ahead of its last landing. The round and the basis stay
   apart: a page learns from the basis only that it moved. No route is
   added.
3. **The asker asks again where that basis is not the one its last
   answer carried, and compares it with nothing else.** One ask is in
   flight at a time, so a poll that finds one does nothing. What a
   failed ask left waiting rides it, as it rides any ask. An answer the
   page could not draw is not asked for again until the store moves.
4. **An ask that carries no act unsettles nothing.** Update stays
   clickable through one (`Asker.current`): no control shows what the
   address does not hold, and a button disabled under a person's focus
   loses it.
5. **What a redraw does not change, it does not touch.** The drawer
   keeps a node whose document part is equal to the one it was drawn
   from: a row, the heads, the card, the notice, the leagues. Else a
   press and its release fall on two nodes and the click is lost, once
   for each landing. One helper holds what a node was drawn from. The
   refresh's lines are kept the same way, or a poll would drop a
   selection in an ended refresh's report every five seconds.
6. **A view scrolled while an ask flies is looked at again once its
   answer is drawn**: the answer's rows are those of the view as it was
   when the ask was sent.
7. **The bar shows the program's last answer and nothing else the page
   remembers.** The program keeps what the last click was refused for,
   and every answer of the three routes carries it until a click is
   accepted, so each answer takes the place of the one before it whole.
   That a request went unanswered is never stored: it is said from that
   outcome alone, only while the button waits on an answer or a round is
   open, and the program's next answer removes it. A reading or an ask
   that got no answer is made again: a lost ask leaves the page no
   answer's basis, so the next poll sends it. A click that got none is
   never sent again: the page reads at once, the button waiting, and
   that reading says what the program recorded: whether the click took,
   but where the connection fell between the daemon's taking the job and
   the program's recording it.

## Find first

- Who reads a drawn list's basis: `git grep -n 'basis' -- crates/acquisition-window crates/acquisition-desktop`
- Who asks whether a corpus is current: `git grep -n -e 'is_current' -e 'still_at' -e 'Basis::of' -- crates`
- The tests that hold the round's answer whole, or that nothing is asked
  after a round: `git grep -n -e 'json!({})' -e 'started(' -e 'asks_started(' -- crates/acquisition-desktop/tests`
- What the scripts rebuild at each answer: `git grep -n -e 'replaceChildren' -e 'replaceWith' -e '\.remove()' -- crates/acquisition-desktop/src/page`

## Done when

- A search test: `Basis::standing` equals a corpus's basis until the
  store or the intent moves, and then does not.
- A window test: every body (no league, a refused form, a list) carries
  the store's basis, one for all three, and another once a response
  lands.
- Program tests, no browser: `GET /update` before a click answers the
  basis an ask answers; a response landed by another handle moves it;
  no daemon appears; what a click was refused for is in every answer
  until one is accepted.
- Browser checks in `tests/window.rs`:
  - a landing is drawn with no act: the ask carries none and wants the
    rows of the view; the changed row is drawn; the scroll offset, the
    pick, the card's node, an unchanged row's node, the address and the
    focus stay; Update is clickable while the ask is held;
  - a view scrolled and a name typed while such an ask is held: the text
    stands, rides the next ask, and the view is filled;
  - an automatic ask that failed is asked again at a later poll, and a
    page whose store stands still asks for no list;
  - a click on Update fills the list with no other act;
  - each request of the bar lost in turn: what stands meanwhile, and
    after one reading the program's last answer alone.
- `python3 -I tools/bothy.py check` passes; `git show --stat` of the
  build names no `Cargo.toml` and nothing under
  `crates/acquisition-protocol`, `-daemon`, `-client` or `-verbs/src`.
- The time reading is prepared: its command and world in the report. The
  orchestrator runs it and the close carries it.
- `tools/gate.sh` exits 0 on the last tree.

## Not in scope

- A refresh started elsewhere shown in the bar, and any look at the
  daemon as the window opens or the store moves: #580. Sign in: #581.
- Keeping the row under the reader's eyes where a tab above it changes:
  the design leaves it to a sitting.
- A pushed feed; any change to the protocol, a verb or a crate edge.
- The seat, the review and the close.

## Rules

`TEMPLATE.md`, and: work in the step's own worktree; no push, no close
commit, no edit of `roadmap/README.md`; `free -g` before a heavy job;
the full gate is the orchestrator's.

## Report

`TEMPLATE.md`.
