# The road

What is happening now, what is next, and what only the owner can do.
Each close rewrites this file, and it holds no history: what it said
before is `git log -p -- roadmap/README.md`, and the long record it
carried until 2026-11-09 is `roadmap/README.md` at `73e7e77c`. How a
step runs, who decides, and how work is reviewed and closed is
`decisions/process.md`. The goal is the owner's: a faster, simpler,
better Acquisition that is agent-friendly and agent-forward.

## Now

- **The series approved on 2026-11-28** is closed: the design of
  the search's answers shaped for a tree, ruled (C204, #358), and
  `Step: next-b6`, `Step: next-b2` and `Step: tree-answers`. The
  desktop GUI is a frontend of its own (C202), its order of work
  ruled (`briefs/desktop-design.md`, §4).
- **#365** is closed (`Step: network-365`): a run starts one GGG
  session, not one per send (C205).
- **The programme after the whole-project review**
  (`audits/whole-review-2026-11/NEXT.md`, run as
  `audits/meta-2026-11/README.md` amends it; its closes are
  `git log --grep='^Step: next-'`). Its first series, A1 to A3, is
  closed. A step that claims the tool got easier shows the diff of
  `acquisition-mcp/tests/goldens/counted_tasks.txt`.
- **The reading trial** (`audits/reading-2026-11/README.md`, change
  1, at his word): a builder reads its brief and the rulings its files
  cite, until that audit's sitting is run again (also #220).
- **The registry's retirement** (`audits/retire-2026-11/README.md`)
  is closed (`Step: process-340` to `-350`). Left: #348 (rulings the
  code does not bear out), C121 (#339) and C27's Windows half.
- **The #293 removals**: the five ranked cuts are closed
  (`Step: cut-293`); #293 stays open.
- **`acq web`** (4-full part 1, `git log --grep='^Step: 4-full-1'`)
  stands as built. New work on its pages is parked (the frontends'
  "Not doing"): #285, #317, #327, #323 to #326, #182's and #194's
  rest, `NEXT.md`'s B4 and 4-full's parts 2 and 3.

## Next

In order. A session takes the first item (C180), skipping one that
names a wait not yet met, without a planning session; an item leaves
when its step closes or the owner strikes it.

1. The programme's later steps, each a row of `NEXT.md`'s table:
   A4's 33 drafted issues, filed at his word; B5's account half,
   whose wait is met; B2's rest, verb by verb (#366); B1 waits on
   his ruling. Where they stand against the items below is the
   owner's (its decision 1).
2. The desktop GUI (C202), in the order of `briefs/desktop-design.md`
   §4: the search's answers shaped for a tree are built; next the
   read-only window, a design session for its own rules first.
3. The rest of the test-shape group's t6 (#142): its world is built
   (`Step: next-a1`); the seeds not yet read from it and the door's
   corpus remain. t7 (#143) only if t6 shows the shape pays.
4. The queued search and trade issues. First #316 (a weighted sum of
   pseudo totals, ruled to be built), designed with #46, since both
   ask what values the language has and how they combine. Then #283
   (the translation builds two answers of the sitting of 2026-11-17)
   and #47, #37 (built from T25 and T26, no sitting first), and #309
   (a filter's bound of 0), from the captures of rounds zf and zg
   (sat 2026-11-24, landed: T43 to T48 of
   `docs/design/trade-ground-truth.md`).
5. `alpha.2` (milestone "League 3.30 and alpha.2"): the release, its
   `keyring-macos` job dispatched once by hand before it; the tables
   stand at 3.30 (the close of `search-276`). Before it: item 4's #316
   and #309, #256, #222 and the facts door (#212), which the prune
   verb (#43) waits on. #281, the export's lost trade-id joins, waits
   on the next pin, and #318 (the forms table's missed plurals) is
   regenerated with it.
6. PoE2 (milestone "PoE2 launch"): the stash route waits on
   `origin/prep/poe2-stash` with its first-contact checklist. The
   contacts and the merge are the owner's, if GGG documents the
   endpoints.

Issues labelled `trigger:step` are taken by the next step in their
area, and an issue the owner names is its own step whatever its
label: `gh issue list --label trigger:step`.

## Waiting on the owner

His queue is the open issues labelled `trigger:ruling`:
`gh issue list --label trigger:ruling`. What only he can do:

- The decisions `NEXT.md` lists as his ("What is the owner's"), four
  of them put in plain words in `audits/meta-2026-11/README.md`.
- The league run under the rails, at his word: count the undecided
  classes and the untranslated mods.
- At the next live login, deny once: whether GGG's authorize page
  echoes `state` on a denial is a fact for
  `docs/design/network-ground-truth.md`.
- At the next live run, `tools/persist-check.sh`, not run since it was
  last edited.
- At the next live run, `tools/tracer-rung.sh`, rewritten as the
  evidence run's driver (C189) and run against the mock alone.
- Whether to tell the RePoE fork that its 3.30 export joins no trade
  id for a string with markup (#281): a post on another project's
  tracker.
- After about 2026-12-18, his read of whether the plain question
  (C203) and one review of a brief (C176) work as standing rules.
- After 2026-11-30, re-measure what the governance rebuild changed
  (#220); its four gate questions are built (C196 to C199).

## Starting a session

1. A session that orders work reads this file, then
   `decisions/process.md`, then the step's brief or issue and what it
   names. A builder launched with a brief reads what `AGENTS.md`,
   "The workspace", says, and this file only to close a step.
2. `STATE-2026-10-19.md`, `STATE-2026-10-26.md`, `GUI-NOTES.md`,
   `TIME-SEAM.md`, `TEST-SHAPE.md` and
   `LANGUAGE-RETROSPECTIVE-2026-11-09.md` are dated evidence: read when
   a brief points into them, never rewritten. `LEDGER.md` is the
   closed steps to 2026-11-09 and stands as written; a later close is
   its commit, `git log --grep='^Step: '`.
