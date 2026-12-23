# web-removal — `acq web` and its pages are removed

The build brief of #582, step 5 of the desktop window's refresh. The
design is `roadmap/briefs/desktop-refresh.md` (section 4, step 5) and
its decisions file; this brief adds none to it, so the build's review is
its check.

## Goal

`acq` has no `web` verb and serves no page. The desktop window is the
one graphical frontend, and nothing in the tree (a source, a test, a
golden, a tool, a rule or a document that says how things are now)
speaks of the pages as there. What the pages shared stays where another
frontend uses it, and every property a deleted test held that a
remaining surface still has is held by a test or a check of that
surface. The pages were a second graphical surface to keep true; each
change to a verb's words was regenerated through 800 KB of their markup.

## Inputs

- The issue, #582: its last comment is the owner's word that the step is
  unblocked, its first his answer on C168 (a page writes as the verbs
  write): the rule stands, with no page test until the desktop window
  first saves something (#302).
- The entries whose words or pins speak of the pages, in
  `decisions/frontends.md`: C16 (the GUI is web rendering), C138 (the
  loopback listener), entry 139 (the web UI is a verb), C140 (item art), C168,
  C187 (the browser-driven check), entry 191 (`acq web` is never reshaped),
  C202 (the desktop GUI), C207 (one guard), C213 (the allocator), C235
  (the unnamed place), and its "Not doing" lines. Read
  `tools/bothy.py`'s docstring (the entry rule, the retired rule) first.
- C154 (a deleted test names what now holds its property), C122 (a
  behaviour is pinned once, at the lowest crate), C84 (the artifact
  mismatch, which the feature pins in the CLI's manifest hold).
- The surface to delete: `crates/acquisition-cli/src/web/`,
  `crates/acquisition-cli/tests/web.rs`, `tests/browser.rs`,
  `tests/goldens/web/`, `tests/harness/submitted.rs` and the web part of
  `tests/harness/mod.rs`.
- The last push's CI: Gate (Linux) 51251973295 and Breakers 51218129296
  succeeded; Gate (Windows) 51251973214 failed on one test of the
  desktop window's sign-in, fixed in b77855710, before this brief.

## Decisions

1. **Entries 139 and 191 are deleted, not retired to a line.** Each rules a
   surface that no longer exists, so no file can hold it, and the retired
   rule asks for one (as C18, C22 and C32 went when C219 and C220 took
   their place). Why the pages went stays said by one line under "Not
   doing": a page server in the CLI is declined.
2. **C168 stands with `*Pinned:*` nothing yet**, naming #302 as what
   brings its test. Its rule already speaks of a page, not of `acq web`.
3. **The written channel `web` stays readable.** A saved search or a job
   recorded by a page keeps the word in the user's files; nothing writes
   it any more, and no migration is made.
4. **A wire part only the pages used stays**, and is named in the report
   for the owner (C170, who decides).
5. **Code a library crate holds for the pages alone goes**, with its
   tests; code another frontend calls stays where it is. Whether a thing
   is the pages' alone is judged by its callers outside its own crate's
   tests, never by its doc comment.
6. **The opener stays in the listener's crate**, so the CLI still links
   that crate for `acq auth`; its direct `axum` goes.
7. **Records are not edited**: ledgers, `audits/`, `HISTORY.md`,
   `roadmap/STATE-*`, `GUI-NOTES.md`. `roadmap/briefs/desktop-design.md`
   is kept for #302, and is edited only where it cites an entry this step
   deletes.

## Find first

- Who speaks of the pages:
  `git grep -n -i 'acq web\|web ui\|the pages\b\|C13[9]\|C19[1]\|tests/web\.rs\|goldens/web\|tests/browser\.rs' -- . ':!audits' ':!HISTORY.md' ':!roadmap' ':!*LEDGER.md'`,
  and the skills, the workflows and the issue template by the same words.
- What each deleted test pins: the doc comment above each `#[test]` of
  the two files and of `src/web/`; for each, the test elsewhere that
  names the same id, issue or function.
- What the pages alone called: every `pub` item of a library crate that
  `src/web/`, `tests/web.rs` or `tests/browser.rs` names, and
  `git grep -w` of it over the tree without them.
- What only the pages' tests used of the shared harness
  (`crates/acquisition-client/tests/harness/`).
- Which feature or package only the pages needed:
  `cargo tree -p acquisition-cli -e features` before and after, and
  `tools/gate.sh --only features`.
- Which wire words only the pages sent or read: `Request::` and
  `Response::` in `src/web/`.

## Done when

- `acq web` is refused as an unknown command, and `CLI-REFERENCE.md`,
  regenerated, has no section of it.
- The first "Find first" command finds only sentences that are true
  after the removal, and "Not doing" says the page server is declined.
- The build's commit message carries, for each deleted test and golden,
  `retired X; held by Y`, Y running in the gate at that commit. A test
  whose property ended with the pages says so and why nothing else has
  it. A property that a remaining surface has and nothing held is pinned
  there in the same series, or its test is kept and an issue filed.
- The tests of the shared browser harness itself run in the desktop
  program's binary.
- The sweep that finds a record's id in user-facing text reads the
  desktop page's files where it read the pages' (C116, no id in
  user-facing text).
- C168's `*Pinned:*` is reworded as the owner answered.
- `tools/gate.sh` exits 0 on the step's last code tree.

## Not in scope

- A feature the pages had and the window lacks (saved searches, a pasted
  trade search, ticking tabs): "Not doing" lines hold them, or an issue.
- The wire, and the rewriting of any row a page wrote.
- `AGENTS.md` beyond the words this removal makes false.
- Moving the opener or renaming the listener's crate.

## Rules

`TEMPLATE.md`. The push is the launching session's.

## Report

`TEMPLATE.md`.
