# The road

What is happening now, what is next, and what only the owner can do.
Each close rewrites this file, and it holds no history: what it said
before is `git log -p -- roadmap/README.md`, and the long record it
carried until 2026-11-09 is `roadmap/README.md` at `73e7e77c`. How a
step runs, who decides, and how work is reviewed and closed is
`decisions/process.md`. The goal is the owner's: a faster, simpler,
better Acquisition that is agent-friendly and agent-forward.

## Now

Nothing is in flight: each series the owner approved has run to its
end (`git log --grep='^Step: '`). Standing while "Next" runs:

- A step that claims the tool got easier shows the diff of
  `acquisition-mcp/tests/goldens/counted_tasks.txt`.
- New work on `acq web`'s pages is parked (the frontends' "Not
  doing"); a fault in what a page does today is still fixed. Parked
  with it: #285, #302, #372, #323 to #326, #182's and #194's rest,
  the pages' goldens held another way, and 4-full's parts 2 and 3.
- The reading rule of `AGENTS.md`, "The workspace", is a trial until
  the sitting of `audits/reading-2026-11/README.md` is run again.

Branch `hindsight` landed on 2026-12-05 (`briefs/hindsight.md`): what
the search derives is kept beside the facts (C212), a plan is ordered
and `--max-requests` cuts it where it is compiled (C42), and the
daemon stays. It left #453, #454 and #455. This file is over its
6,000 bytes by the owner's word, and #459 prunes it.

## Next

In order. A session takes the first item (C180), skipping one that
names a wait not yet met, without a planning session; an item leaves
when its step closes or the owner strikes it.

1. The desktop GUI (C202), in the order of `briefs/desktop-design.md`
   §4. The read-only window, designed in
   `briefs/desktop-window-design.md` (C206, C207), has its steps G1
   to W5 closed. `acq-desktop` opens the window over one account and
   meets the spike's bar over a copy of the owner's stash
   (`audits/desktop-2026-11/window/README.md`). A blind agent sat at
   it twice (`audits/desktop-2026-11/seat/README.md`). Next #410
   and #408, then the release step. The window ships in
   `alpha.2` (ruled 2026-11-29).
2. What is left of the programme after the whole-project review,
   each its own step. `audits/whole-review-2026-11/NEXT.md` says what
   each is; its table is as it stood on 2026-11-25.
   - B5's account half: `Account`'s fields made private. Its router
     half is page work, parked.
   - B2's rest (#366): an answer's other ways on, verb by verb.
   - B1: a design note on what is read when no realm or league is
     named, then the owner's ruling on the note, then the build.
   - B4's first slice (#368): a page test refuses hostile text.
   - A3's other half: a row of `spec.rs` showing what the next send
     does after a counted send whose answer names another policy
     (#66's comment of 2026-11-09 says it goes at once). Whether to
     count that send is then put to the owner, the test before the
     question (C179). #373 (a waiter rekeyed there loses its place)
     is taken with it.
3. The rest of the test-shape group's t6 (#142): the seeds not yet
   read from the seeded world, and the door's corpus. t7 (#143) only
   if t6 shows the shape pays.
4. The queued search and trade issues. First #316 (a weighted sum of
   pseudo totals, ruled to be built), designed with #46 and #327 (an
   order by a price in one currency, which the window's Price column
   needs), since all ask what values the language has and how they
   combine; the sitting of 2026-12-02 answered what #316 asked the
   site (T49, T52). Then #283
   (two answers of the sitting of 2026-11-17), #47 and #37 (built
   from T25 and T26, no sitting first), and #309 (a filter's bound
   of 0), from the captures of rounds zf to zh (T43 to T51 of
   `docs/design/trade-ground-truth.md`).
5. `alpha.2` (milestone "League 3.30 and alpha.2"): the release.
   Before it: item 1's window as it stands after its seat and its
   speed check, waiting on no later step of it (ruled 2026-12-02),
   and the step that adds it to the release; item 4's #316 and #309,
   #256, #222 and the facts door (#212), which the prune verb (#43)
   waits on; #447 (a keyring entry filed under the account's id), a
   design first. #281 waits on the next pin, and #318 is regenerated
   with it.
6. PoE2 (milestone "PoE2 launch", 2026-12-10): the stash route waits
   on `origin/prep/poe2-stash` with its first-contact checklist. The
   contacts and the merge are the owner's, if GGG documents the
   endpoints.
7. A simpler daemon (`briefs/simpler-daemon.md`): its investigation
   is done (`audits/simpler-daemon-2026-12/README.md`), and its
   design brief is next, for the owner to rule; it builds nothing
   and can run beside the others. Its building steps are placed
   after he rules on the brief. #457 and #458 are its.

Issues labelled `trigger:step` are taken by the next step in their
area, and an issue the owner names is its own step whatever its
label: `gh issue list --label trigger:step`.

## Waiting on the owner

His queue is the open issues labelled `trigger:ruling`:
`gh issue list --label trigger:ruling`. What only he can do:

- At a sitting at the desktop window, by the command at the foot of
  `audits/desktop-2026-11/window/README.md`: what misbehaves, noted
  then. His first noted nothing, and the window's design does not
  wait on a list.
- The league run under the rails, at his word: count the undecided
  classes and the untranslated mods.
- A live refresh under the rails: every send is now paced under its
  account's id (C211).
- At the next live login, deny once: whether GGG's authorize page
  echoes `state` on a denial is a fact for
  `docs/design/network-ground-truth.md`.
- At the next live run, `tools/tracer-rung.sh`: rewritten (C189) and
  run against the mock alone. `tools/persist-check.sh` is not his to
  run until #287 is settled: its mock rehearsal aborts.
- Whether to tell the RePoE fork that its 3.30 export joins no trade
  id for a string with markup (#281).
- After about 2026-12-18, his read of whether the plain question
  (C203) and one review of a brief (C176) work as standing rules.
- What his own use meets first now that hindsight has landed, none
  of which goes back: `acq` has another allocator (C213), each
  account's facts have a kept file beside them (C212), an older
  build refuses the facts file, and `--max-requests` is given where
  a plan is compiled, which his live-run driver no longer passes to
  the apply.
- If he chooses, a read-only script over a copy of his store: how
  often a changed tab's listed count moved.

## Starting a session

A session that orders work reads this file, then
`decisions/process.md`, then the step's brief or issue and what it
names. A builder launched with a brief reads what `AGENTS.md`, "The
workspace", says, and this file only to close a step.
