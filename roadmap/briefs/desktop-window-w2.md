# desktop-window-w2 — The window: a program and the page it serves

W2 of `roadmap/briefs/desktop-window-design.md`. The rules are W1's
crate, and this step adds none.

## Goal

`acq-desktop` opens one window over one account: the search form, the
places as one scrolled list and the picked item's card, laid out as
the C++ app is, each a drawing of a document `Window::ask` answered.
Its scripts hold no rule, so W3 to W5 add table rows, never page code.

## Inputs

- C202 (a program and one page that draws), C208 (the rules' crate),
  C207 and C138 (the listener, one guard), C16 and C46 (the page is
  presentation), C124 (a reader opens read-only), C88 (the real
  provider is the default), C187 (a browser-driven check).
- `crates/acquisition-window/src/lib.rs`, `state.rs` (`Ask`, `Act`,
  `Wanted`), `document.rs`: the whole contract with the page.
- `crates/acquisition-loopback/src/lib.rs`, whole.
- `crates/acquisition-cli/src/web/mod.rs`, its start alone: an account
  resolved once, refused before the bind (C191: no other part of
  `acq web` is a model).
- `audits/desktop-2026-11/spike/README.md`, "What the C++ app does,
  which the rig follows": the layout, as claims. `rig-4.patch`'s
  `start.sh`: the browser's flags.
- #404, #406 and #407, each met as a decision says.
- CI on `main` at `764c6ba1`, by `TEMPLATE.md`'s `gh run list`: Gate
  (Linux) 46225435839 and Gate (Windows) 46225435801, both success.

## Decisions

1. **The program** is the crate `acquisition-desktop`, binary
   `acq-desktop`. It links the verbs for the door, the window's rules,
   the listener, the search and the store. At its start it resolves
   one account (`Frontend::human("desktop")`, `Frontend::account`,
   `--account`), opens it by `Account::open_read_only`, and prints a
   refusal before any bind. It connects to no daemon.
2. **Three routes** under the token: `GET /` the page, `GET
   /assets/<name>` its files, and `POST /ask`, an `Ask`
   in and a `Document` out, a POST for its body: it writes nothing.
   An ask's time is `acquisition_store::now()`. A body that is no
   `Ask`, or an ask that fails, answers a kind and words as JSON, its
   status failing.
3. **The address is the URL's fragment.** The page reads it as it
   loads, sends it unread, and writes each answer's back with
   `history.replaceState`. `--league` (with `--realm`) makes the
   address the window opens at; with neither it opens on the leagues
   to choose from (the frontends' "Not doing": no remembered league).
4. **Launch.** The URL is the first line on stdout. `--no-window`
   serves until Ctrl-C. Otherwise the program starts a Chromium-family
   browser (`--browser <path>`, else the first known) with
   `--app=<url>` on a profile made under the system's temporary folder
   and removed at exit, and ends when that process does. With none
   found it opens the default browser, says so, and serves until
   Ctrl-C. The list of known browsers moves to the listener's crate
   beside the opener, and the harness is handed it.
5. **A moving store.** #407 is met first, as its comment of
   2026-11-29 says: the window reads again.
6. **Each script owns one thing**, held by a test that reads the
   served files:
   - One asks: `fetch(` and `history.` stand in it alone. It holds
     the address, the acts not yet sent and the one ask in flight.
     Acts made meanwhile ride the next ask, sent as the answer lands,
     so no answer arrives out of order and none is discarded. Edits
     of one input waiting side by side are one.
   - One draws: a document in, the DOM out, by `textContent` and
     attributes. No file names `innerHTML`, `outerHTML`,
     `insertAdjacentHTML`, `document.write`, a storage or a cookie.
   - One listens: an event in, an act or the rows wanted out.
7. **Drawing.** An input's text is written only where it differs from
   the document's and no edit of it waits; focus and selection are
   never moved. `Refused` says its words by the form and dims the rows
   the page keeps. `Choose` lists the leagues. A failed ask says its
   words in the status line, and its acts ride the next.
8. **The list** is one pane of rows of one height: a spacer as tall
   as `rows`, and the rows held under one `list.key`, let go when an
   answer carries another. A scroll asks for the rows in view and a
   margin; `reveal` scrolls only when its row is out of view. A head
   shows a mark, its name and, dim at the right, its count; a click
   is a `Toggle` where `place` is not empty. In the list the arrow,
   page, Home and End keys are `Move`s; in an input they are its own.
9. **Layout.** Three panes side by side, under a bar (the league, the
   layout, the searches) and over a status line (the items counted,
   the query as the search prints it). Each pane scrolls itself and
   the document never does. The card is text: its name, its sections,
   where it lies. `Window::card` gains a last section, `note`: the
   item's note where it has one, a case of the card's test.
10. **The edges.** `tools/arch-check.sh` lets `acquisition-desktop`
    too link the window's rules and the listener, reads its sources
    in the door grep, and meets #404's gap 2 as that issue says.
    `tools/gate.sh`'s `ARTIFACTS` gains the binary. C1's sentence and
    `AGENTS.md`'s workspace table name the crate.

## Find first

- `git grep -n 'only_self acquisition-\(window\|loopback\)\|^doors=' -- tools/arch-check.sh`:
  decision 10.
- `git grep -n 'known_browsers\|locate_browser' -- crates`: decision 4.
- `git grep -n 'mod browser\|fn offline_web\|c16_no_served_script\|held by the debugging' -- crates/acquisition-cli/tests`:
  how a browser test starts, reads served scripts and holds an ask.
- `git grep -n 'const HOSTILE_' -- crates` and
  `git grep -n '1,200 items' -- crates/acquisition-cli/tests`: the
  hostile rows, and how a test records a long tab beside the seed.

## Done when

- Browser checks in `crates/acquisition-desktop/tests`, the program
  started `--no-window` over the seeded world with a tab of 1,200
  items recorded beside it, hold that:
  - at 1280 × 720 and at 800 × 500 the document does not scroll, and
    the list and a form made longer than its pane each do;
  - the hostile tab's name and note are drawn as their own characters;
  - at the top, the middle and the end of the long tab, the rows
    drawn are those `POST /ask` answers for the same rows wanted;
  - a reload draws the same search and pick, and the rows at the pick;
  - text typed while an ask is held is never rewritten, and the list
    settles on the last text typed;
  - a head's click opens and closes it and its count is drawn; the
    keys move the pick into rows never drawn and bring it into view;
  - a refused form keeps its rows and says the refusal's words.
- A test holds decision 6's lists over the served files, and one
  finds every file of its world as it was before the program ran.
- A process test names by `--browser` a stand-in it wrote, which
  records its arguments and exits: the program ran it with the URL
  and a profile, ended when it did, and left no profile.
- The commits that meet #404 and #407 close them.
- `tools/arch-check-breakers.sh` exits 0.
- `tools/gate.sh` exits 0 on the step's tree.

## Not in scope

- The bar, the launch by hand, the seat, the owner's sitting: W2b.
- A rule in a script: a fact the document lacks is the document's
  to gain, by a message to the designing session.
- W3 to W5's work, as the design lists it. A framework or a bundler.
- The default browser's opener on Windows: #408.
- A README line, the release's lists: the owner's word on `alpha.2`.
- A kept profile, a timer before an ask, an answer abandoned: by
  evidence, after the sitting.

## Rules

`TEMPLATE.md`. What differs: `acq-desktop` starts in a mock world
alone (the mock-session skill); a public type of `acquisition-window`
or `acquisition-loopback` changes by a message to the designing
session, answered first.

## Report

`TEMPLATE.md`.
