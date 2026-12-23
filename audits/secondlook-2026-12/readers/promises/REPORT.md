# Promises of a later look, and whether the look was made

Reader `promises`, 2026-12-23. Read tree: `origin/main` at `926c75fcf` (worktree `acquisition-secondlook`); later commits on local `main` were read only where named.

**What counts.** One entry is one commitment, in standing text or open work, to look, count, measure, review, renew or decide later. Work merely not built yet is not one. Where one sentence ties two different looks to two moments, it is two entries. The 64 "Not doing" lines are waits, counted apart (section 4). The grouping and the cut are mine; another reader would get a somewhat different total, so read the shape and not the last digit.

**Verdict words.** *Kept*, *kept sometimes*, *not kept*, *not yet due*, *cannot tell*, *nobody named* (the words tie the look to no moment and no person; in every such entry I also found no look made). I added *overtaken*: the thing to be looked at went, or the owner set the promise aside, before its moment. "Kept" says the look was made, not that it was acted on; that is the next column.

## 1. The counts

| Verdict | Entries |
| --- | ---: |
| kept | 24 |
| kept sometimes | 14 |
| not kept | 7 |
| not yet due | 13 |
| cannot tell | 6 |
| nobody named | 14 |
| overtaken | 3 |
| **all** | 81 |

| Tied to | kept | kept sometimes | not kept | not yet due | cannot tell | nobody named | overtaken | all |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| step close | 1 | 6 | 2 | · | · | · | · | 9 |
| phase close | · | 1 | 1 | · | 1 | · | · | 3 |
| brief or review round | · | 3 | · | · | 1 | · | · | 4 |
| next edit of the thing | 1 | 2 | 1 | 2 | 1 | · | · | 7 |
| surface change | 1 | 1 | · | · | · | · | · | 2 |
| release | 1 | · | · | 2 | · | · | · | 3 |
| live run, login or GGG answer | 4 | 1 | 2 | 2 | 1 | · | 1 | 11 |
| game or league event | 2 | · | · | 1 | · | · | · | 3 |
| owner's sitting | 2 | · | · | · | · | · | 1 | 3 |
| date or count | 7 | · | 1 | 4 | 2 | · | 1 | 15 |
| scheduled CI | 3 | · | · | 2 | · | · | · | 5 |
| CI sighting | 2 | · | · | · | · | · | · | 2 |
| nothing | · | · | · | · | · | 14 | · | 14 |

Commands: `python3 gen.py` prints these from `entries.py`, the list itself.

Of the 48 entries whose moment has come and can be judged (kept, kept sometimes, not kept, overtaken), 24 are kept, 14 kept sometimes, 7 not kept, 3 overtaken. The row "nothing" and the column "nobody named" are the same 14 entries by definition, so that cell is no finding; that no look was made in any of them is.

## 2. The ten oldest looks not made

"Not kept" and "nobody named" together, by the day the promise was made. Numbers are section 3's.

| Made | Promise | Entry | Verdict |
| --- | --- | ---: | --- |
| 2026-08-30 | Treat the `/account/leagues` HEAD as counted until GGG's fix "is observed live", then restore the probe | 69 | nobody named |
| 2026-09-03 | One hand experiment per open forum question (Q3, Q6, Q7, Q8) | 70 | nobody named |
| 2026-09-13 | Awakened PoE Trade: "MIT code (to confirm at the clone)" | 81 | nobody named |
| 2026-10-20 | "A phase close reads the process text for what can now retire" | 10 | not kept |
| 2026-10-20 | M3: the removed-heavy copy "stays asked at every later run"; "one row a build" | 72 | nobody named |
| 2026-10-31 | Deny once at the next live login, to see whether GGG echoes `state` | 34 | not kept |
| 2026-11-28 | Read whether each mutant timeout is a real catch | 76 | nobody named |
| 2026-12-02 | "after each step of the desktop window before the owner sits at it" | 7 | not kept |
| 2026-12-02 | Read the fifteen P1 findings and find the shape | 73 | nobody named |
| 2026-12-06 | The count promised with it: wrong next items taken, notes with nowhere to go | 54 | not kept |

Two more share the tenth's date (entries 77 and 78). One older promise is left out because it was kept for a while: the seat after any change to what an agent meets (2026-10-13), last sat at the CLI or MCP on 2026-11-04.

## 3. The list

### Tied to: step close (9)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Each close "says in plain words what a player or an agent can now do, what was added and what was removed". *decisions/process.md, C171* | e42d6bfa6, 2026-11-26 | 83 of 163 closes since 11-25 match "can now / what a player…" (`closes2.py`, a word match, so rough) | **kept sometimes** (likely) | nothing traced | mine |
| 2 | "Each close says how many are open" (the owner's open decisions). *decisions/process.md, C179; session-close §3* | 9a67168b0, 2026-11-20 | 97 of 187 closes name `trigger:ruling`; 173 of 187 match any wording near it, which overcounts (`closes2.py`) | **kept sometimes** (sure it is not every time; the rate is a range) | nothing traced | mine |
| 3 | "A step's close lists what it retired beside what it pinned". *AGENTS.md, C153; C178* | C153 2026-10-29; the close form 8bd924bb6, 2026-11-09 | 216 of 242 closes use a form of "retire" (`closes2.py`) | **kept sometimes** (likely) | yes: 532 `retired X; held by Y` lines since 11-09 | mine |
| 4 | "Ask what was put up to prove this change, and whether it comes down". *session-close §2* | 188b23ea8, 2026-12-22 | 4 closes since the rule; 3 use its words (11ec066c1 is the rule's own step). Too few to read | **kept sometimes** (a guess) | not seen | mine |
| 5 | A close "names the commit that saved each review or says why none was owed". *C178; session-close §3* | 6d87ee6ed, 2026-12-22, with a hook that refuses | 22 of 22 closes on 12-22 carry the line. Before the hook, 173 of the 220 earlier closes mention any review at all | **kept** (sure) | the hook is the change | mine |
| 6 | "A page seat after each GUI step, before the owner sits at the pages". *seat skill's description, first form* | 7795a78fd, 2026-11-10 | About 18 `acq web` page steps closed 11-11 to 11-23 (`steps.tsv`); seats 11-19 and 11-23 only (SEAT-LEDGER), each over a run of steps | **kept sometimes** (sure) | yes: fix rounds b4 and b5 of each seat (ledger rows of 11-19, 11-23) | mine |
| 7 | "after each step of the desktop window before the owner sits at it". *seat skill's description* | 1a96371af, 2026-12-02 | 0 of 8 closes that changed the window: 14fd32393, cc7541aba, 433baba08, bd266a87e, 275687d96, ccc0e7310, 171c71801, 805db258b. The owner sat on 12-22 with none taken | **not kept** (sure) | - | mine; `late` counts four of these |
| 8 | A round that changes behaviour "is reviewed cold before its step closes". *C175* | 8bd924bb6, 2026-11-09 | 195 of 242 closes name a review or say none; the 47 silent ones were not opened one by one, and some owed none | **kept sometimes** (likely) | yes, constantly (fix rounds) | mine |
| 9 | #580: "The step's seat is taken once, with #581's, before the owner's one sitting". *close ccc0e7310* | 2026-12-22 | #581 closed (805db258b) and the owner sat the same evening; no ledger row | **not kept** (sure) | - | `late`, re-checked |

### Tied to: phase close (3)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 10 | "A phase close reads the process text for what can now retire". *C182; session-close §5* | 7e2001352, 2026-10-20 (first wording); 8bd924bb6, 2026-11-09 | HISTORY.md gained 5 rows since 11-10 (hindsight, simpler daemon, store door, governance, corpus layout). No commit records the read (`git log --grep 'process text'` is empty) | **not kept** (likely; a read that found nothing would leave no trace) | - | mine; the note says the same |
| 11 | "Add the phase's line to HISTORY.md"; "one line per closed slice". *session-close §5; HISTORY.md head* | HISTORY.md in the tree since e7b813b89, 2026-10-12 | 5 series got a row since 11-10; the lanes, the read-only window, the search form and the registry census have none. What counts as a slice is my reading | **kept sometimes** (likely) | the rows only | mine |
| 12 | "Then `cargo clean` in each checkout whose work the phase folded". *session-close §5* | 777715305, 2026-10-25 | Leaves no trace. A shell history or the size of `target/` over time would tell | **cannot tell** (-) | - | mine |

### Tied to: brief or review round (4)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 13 | A brief names "the last push's CI: each gate's run" by id and conclusion. *TEMPLATE.md, Inputs* | 68cc621bc, 2026-10-29 | 179 of 224 briefs added since name a CI run (`briefs_ci.py`; design briefs are in the 224) | **kept sometimes** (likely) | yes: red runs became issues (#403, #510) | mine |
| 14 | The same for `Breakers`, "so that red run has a reader". *TEMPLATE.md; breakers.yml header* | d48d4d569, 2026-12-21 | 5 of about 13 briefs added since 12-21 name it; at least the first three were written before the line | **kept sometimes** (likely) | not traced: the one red since (ce5a8f315, 12-22) was fixed in minutes by its own session (cecb1f9f3) | mine |
| 15 | A build's third review that still finds faults "stops the step for the owner". *C176* | e5efab99c, 2026-11-12, in this form | The governance note counts 21 stops (not re-derived). Two did not stop: #483 (12-07, a fourth review) and #606 (12-22), both filed as taken under delegation | **kept sometimes** (sure of the two misses) | yes: the note says he changed 7 of 21 | mine; the 21 from the note |
| 16 | After a second round with faults, "read before any third round for what could be removed" and "say what the read found" in the message. *cold-review §4* | 6062ff90c, 2026-11-25 | 26 commits since 11-26 speak of removal in such words; I did not match them to rounds. Pairing each third round with its fix commit would tell | **cannot tell** (-) | - | mine |

### Tied to: next edit of the thing (7)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 17 | An entry over the shape's limits "sheds such sentences when it is next amended". *C192; decisions/shape-baseline.tsv ("this file only shrinks")* | 4ea724fc5, 2026-11-09 | The baseline went from 50 to 31 lines, over 12 commits; 9 are the census's own steps of 11-27, 3 came with other work (6b57a2264, fbc303a9b, 8e7b1c8a9). Edits that shed nothing were not counted | **kept sometimes** (likely) | yes: the rows gone | mine; `experiments` has the byte story |
| 18 | Tests removed by "a commit that names what now holds its property". *AGENTS.md, C154* | 12a04b24a, 2026-10-29 | 27 of 28 commits that remove more tests than they add say "retired" (`tests_removed.py`); the one without is fd7fc5fb1, a feature backed out | **kept sometimes** (likely) | yes: one stage and several tests were kept because no holder was found | mine |
| 19 | A listed mutant line that moves is "read again by the commit that moved it". *`.cargo/mutants.toml`* | 2d36e5b01, 2026-11-24 (C200) | arch-check 16 refuses the gate until it is read; f87ecf829 and 1fce7f929 record such reads. No miss found | **kept** (likely) | yes: patterns removed or re-reasoned | mine |
| 20 | "`pub` for the daemon's tests alone, until #594 narrows it" (six comments). *crates/acquisition-pacing/src/limiter.rs:173, 183, 266, 552, 829, 856* | f87ecf829, 2026-12-21 | #594 closed the same day (e3f633bb8); the six comments still stand on `main` | **not kept** (sure the words are stale; whether narrowing was dropped on purpose is not said) | - | mine |
| 21 | A shape of fault that comes back "gets its holding test strengthened". *REVIEW-CHECKLIST.md head; C182* | 649e80ca2, 2026-11-26 | Nothing marks a returning shape as such. Matching findings to rows would tell | **cannot tell** (-) | - | mine |
| 22 | No lint compares the two trees "until the next Rust table is drafted from a C++ one". *AGENTS.md, C110* | c0e6037eb, 2026-10-21 | No such table found | **not yet due** (likely) | - | mine |
| 23 | The daemon harness leaves its folder "the day a fresh build of the daemon starts". *TESTING-NOTES.md, last line* | d3116d8f9, 2026-10-20 | None started; the owner kept the daemon 12-05 | **not yet due** (sure) | - | mine |

### Tied to: surface change (2)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 24 | A seat "after any change to the surface an agent meets". *seat skill* | 43387fb49, 2026-10-13 | Seats at the CLI or MCP on 10-13, 10-17, 10-18, 10-19, 10-27, 11-01, 11-04. Since then the two references changed on 22 separate days (86 and 45 commits since 11-05) and no seat sat at either door | **kept sometimes** (sure) | yes while it ran: a fix round each time | mine; `late` has the gap |
| 25 | One SEAT-LEDGER row per run, with calls set beside the last seat's. *seat skill, step 11* | 5df58a64a, 2026-10-27 | Every seat record under `audits/` dated since has its rows | **kept** (likely) | the series itself; I found no decision that cites it | mine |

### Tied to: release (3)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 26 | A seat "before a release". *seat skill* | 43387fb49, 2026-10-13 | One release, v1.0.0-alpha.1; `audits/release-2026-10/seat/`, six runs | **kept** (sure) | yes: fixes before the tag (10902dbbc and others) | mine |
| 27 | The Keychain round trip earned on the tagged commit before a draft. *release.yml, keyring-macos.yml* | 27efaeed4, 2026-11-23, in this form | No tag since | **not yet due** (sure) | - | mine |
| 28 | The owner's first starts, between the tag and publishing. *#477, comment 2026-12-22* | 2026-12-12, moved 12-22 | No tag yet | **not yet due** (sure) | - | mine |

### Tied to: live run, login or GGG answer (11)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 29 | A live run "after a change to the path a send takes". *live-run skill; C228* | 882d7a665, 2026-11-18; 65533d328, 2026-12-12 | Kept for the transport seam (11-03) and lanes steps 2 and 3 (12-12). Not for the limiter changes of 12-21 (b6dc0f5d5, 57cea14e5): the last row is 12-13. The owner's download of 12-22 (about 400 sends, every answer 2xx) went through that code but is his own use, not this look | **kept sometimes** (likely) | yes: the 12-12 run found the 404s that became #546 | mine; `late` notes the 12-21 gap |
| 30 | First contact on an endpoint: a row and a claim. *live-run skill* | e7b813b89, 2026-10-12, in this tree | The skill says every job kind has had its contact; the ledger's August to October rows bear it out where I read them | **kept** (likely) | yes: C32, N38 to N41 | mine |
| 31 | Every live run is one ledger row; before a run, compare `runs/` with the last row. *live-run skill, Before 4* | a43377a53, 2026-09-02 | Bundles are on another machine; here only 12-09's probe has a folder, and it has its row. The Mac's `runs/` would tell | **cannot tell** (-) | - | mine |
| 32 | "Run it again when GGG may have changed how its windows count: a game update, …" (the bucket probe). *live-run skill* | e576cd876, 2026-12-08 | Run once, 12-09. GGG's API changelog is dated 12-18; no run since (`runs/`, ledger). That the changelog is the "game update" meant is my reading | **not kept** (a guess that the moment came; sure no run followed) | - | mine |
| 33 | New league: record "the real `/account/leagues` answer's fields". *live-run skill* | 4e543dd01, 2026-10-21 | Recorded as N51. The skill still says nothing records it. Its second half (a list for a league that does not exist) has not come up | **kept** (likely) | yes: C148 and N51 | mine |
| 34 | Deny once at the next live login, to see whether GGG echoes `state`. *#67, fifth fact* | 2026-10-31 | At least one login since, before the 12-12 run, and the owner's of 12-22. Nobody denied; the skill has no such step (#67, comment 12-15) | **not kept** (sure for 12-12, likely for 12-22) | - | mine |
| 35 | Read a block's shape, and three other facts, when they next happen. *#67, facts 1 to 4; ground truth Q7; #207* | 2026-10-23 | No block since N2; no 403 or 429 in the ledger's later rows or tonight's journal | **not yet due** (sure for the block) | - | mine |
| 36 | After the next 401, one request inside the short window to see if it counted. *ground truth Q11* | 11ae4c8ce, 2026-08-24 | No later 401 row found in RUN-LEDGER | **not yet due** (likely) | - | mine |
| 37 | `tools/tracer-rung.sh` is run at the next live run. *close 0b70defae; then #465* | 2026-11-18 | The next live run of the refresh loop, 12-12, ran it (12-09 was the bucket probe) | **kept** (sure) | yes: #465 closed; #546 found | mine |
| 38 | One live refresh now sends are paced by account id. *#464* | close 7832d7c1f, 2026-12-02 | 12-12 | **kept** (sure) | closed the issue | mine |
| 39 | `persist-check.sh`: "run it once at the next live run". *audits/assessment-6-5, candidate 8; c467b5695* | 2026-11-11 and 11-20 | Not run at any later live run; the owner ruled on 12-15 that it go, and it went (65b665c29, 12-22) | **overtaken** (sure) | the script was retired instead | mine; `late` and `experiments` cite the removal |

### Tied to: game or league event (3)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 40 | Export pulled: tables regenerated and reviewed as a diff "at each pull". *SURFACES.md, RePoE row* | e7b813b89, 2026-10-12, in this tree | Two pin moves, 11-17 (3409c0374) and 12-22 (03f035fb9); both regenerated | **kept** (likely) | yes: new tables; 312 texts back on 12-22 | mine |
| 41 | Site data captured dated "so captures diff across leagues". *SURFACES.md, trade endpoints* | e7b813b89, 2026-10-12, in this tree | One league since; captures of 11-17 stand beside 09-12's | **kept** (sure) | yes: #276's regeneration | mine |
| 42 | At the league after Covens: a second copy of the collection, the catch-all count, the speed bar. *#423* | 2026-12-01, re-aimed 12-13 | That league has not launched | **not yet due** (sure) | - | mine |

### Tied to: owner's sitting (3)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 43 | "Askable at the next sitting": the one list of questions for the trade site. *#33* | 2026-10-22 | Asked at the sittings of 11-17/18, 11-24 and 12-02; what is left waits for the next | **kept** (sure) | yes: T44 to T53, #481 | mine |
| 44 | Each window step "is designed after the one before it is sat at". *#354* | 2026-11-28 | Set aside by the owner on 12-15 and 12-21 (#575, #580) | **overtaken** (sure) | - | `late`, re-checked |
| 45 | The owner sits once at the window after #579 to #581, then `acq web` goes. *#580, #582* | 2026-12-21 | Sat 12-22 | **kept** (sure) | yes: #302, #582 released | mine |

### Tied to: date or count (15)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 46 | Re-measure what the governance rebuild changed "after 2026-11-30". *#220* | 2026-11-10 | Done 12-02 (42710b6ac) | **kept** (sure) | yes: #442 filed; no rule changed | mine; also `owner`, `experiments` |
| 47 | The guard: serious findings per first build review "must not rise". *audits/meta-2026-11/README.md:230; #220; reading-2026-11* | 2026-11-10 and 11-25 | Read at both moments it was tied to: 12-02 (held) and 12-22 (0.98 to 1.61: rose) | **kept** (sure it was read) | a comment on #442; the rule it guards was kept (ccc9afa54) | mine; also `owner`, `experiments` |
| 48 | The approved-series trial: "counted after" three steps. *audits/meta-2026-11, change 1* | 2026-11-25 | Counted: C171's own reason gives the result (e42d6bfa6, 11-26) | **kept** (likely) | yes: C171 | mine |
| 49 | The sealed second review: opened after four briefs. *audits/meta-2026-11, change 3* | 2026-11-25 | Opened; 3 of 21 items standing (#355, 11-27) | **kept** (sure) | yes: C176, one review a brief | mine; also `experiments` |
| 50 | "Lines removed within a week of being built … read when the programme ends". *audits/meta-2026-11/README.md:229* | 2026-11-25 | No read found; the programme's end is not marked. A close naming its end would tell | **cannot tell** (-) | - | mine |
| 51 | The reading rule is a trial until its sitting is run again. *audits/reading-2026-11/README.md:316; #476* | 2026-11-26 | Run twice on 12-22 (`seat-2/`). It names no date; it took 26 days and an issue on the road | **kept** (sure) | yes: the pack tool routes every source file (ccc9afa54) | mine; also `experiments` |
| 52 | C214 is a trial, "counted after ten closes". *audits/governance-2026-12/README.md:115* | 2026-12-06 | The rule was removed the same day (c38e66e27) | **overtaken** (sure) | - | mine; also `experiments` |
| 53 | The road as numbers, for the owner's read "when about ten steps have closed". *#478* | 2026-12-06 | Read 12-08, after about 19 closes: "keep for now" | **kept** (sure) | kept as it was | mine; also `owner` |
| 54 | The count promised with it: wrong next items taken, notes with nowhere to go. *#478* | 2026-12-06 | "was not made" (#478's closing comment) | **not kept** (sure) | - | `owner`, re-checked |
| 55 | "A week of pushes measures whether anything is left" of the starved runner. *roadmap/TIME-SEAM.md §3; #70* | dd9b7859c, 2026-10-24 | Watched in #70's comments; closed 11-01 on other evidence, since the pushes had moved to another machine | **kept** (likely) | closed #70; no test group added | mine |
| 56 | Milestone dates: 3.30 and alpha.2 by 11-25, the desktop GUI by 12-18. *GitHub milestones (C181 calls them advisory)* | 2026-10-26 | Both dates have passed with the milestones open (1 and 20 issues). Whether anyone weighed them on the day is not recorded | **cannot tell** (-) | - | mine |
| 57 | Governance prediction 1: 1.3 to 1.6 bytes a product line "to 2027-02-15". *study/governance NOTE §4* | 208fee0cc, 2026-12-23 | - | **not yet due** (sure) | - | the note |
| 58 | Prediction 3: under a third of promised reads done "by 2027-02-15". *the same* | 208fee0cc, 2026-12-23 | - | **not yet due** (sure) | - | the note |
| 59 | Prediction 4: a second exit yields under three withdrawals "in 60 days". *the same* | 208fee0cc, 2026-12-23 | Counts from an exit that does not exist yet | **not yet due** (sure) | - | the note |
| 60 | Prediction 5: the thin entry file gains 4 KB, or under 1 KB, "in 60 days". *the same* | 208fee0cc, 2026-12-23 | Counts from a file not adopted yet | **not yet due** (sure) | - | the note |

### Tied to: scheduled CI (5)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 61 | The weekly mutation run (invariant 3's pin): a missed mutant is answered. *weekly.yml; mutants.toml; AGENTS.md invariant 3* | 2026-10-29 (#86) | 8 scheduled runs, 4 red: 11-02 (its `with_rails` and HEAD-guard mutants were answered that night by d831658c0, which cites a later dispatched run; nothing shows the scheduled run itself was opened), 11-23 (#320, next day; "nobody had read it"), 12-07 and 12-14 (#571, 12-15). The red of 12-07 was noticed 12-13, cause unread | **kept** (sure; one was a week late) | yes: tests, code removed, exclusions | mine |
| 62 | The Linux gate's Monday run. *gate-linux.yml* | 2026-10-29 (#86) | 8 runs, 2 red, both cargo-deny: 11-09 (green by the next Monday; the fix is not traced) and 11-23 (921265979, within an hour) | **kept** (likely) | yes: the dependency bumped | mine |
| 63 | Dependabot's weekly pull requests: "merging is the owner's". *dependabot.yml* | 2026-10-29 | 21 opened to 12-14, all merged or closed; 3 of 12-21 open | **kept** (likely) | yes: merges, #566 | mine |
| 64 | The Breakers' Monday run. *breakers.yml* | db56d5935, 2026-12-21 | First Monday is 12-28 | **not yet due** (sure) | - | mine |
| 65 | 100,000 new pacing seeds a week; a failing seed is filed and kept. *weekly.yml* | e3f633bb8, 2026-12-21 | The run of 12-21 was on an older commit | **not yet due** (sure) | - | mine |

### Tied to: CI sighting (2)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 66 | "At the next sighting. Read the ports step … and weigh the cap". *#573* | 2026-12-15 | Two sightings, 12-16 and 12-23; the step was read both times, within a day. The comparison and the cap are not weighed yet | **kept** (sure for the read) | a comment each; no build | mine |
| 67 | The parallel-suite test failure is "worth one look before the next parallel series". *audits/prose-2026-12/README.md §7* | 2026-12-11 | Fixed the same day (e5eb02135, #536) | **kept** (likely) | yes | mine |

### Tied to: nothing (14)

| # | The promise, and where | Made | Looks against moments, with evidence | Verdict (confidence) | Changed anything? | Source |
| --- | --- | --- | --- | --- | --- | --- |
| 68 | #618's close leaves "a seat at the verb" undone. *close 85193bb3a* | 2026-12-22 | No issue, no moment | **nobody named** (sure) | - | `late`, re-checked |
| 69 | Treat the `/account/leagues` HEAD as counted until GGG's fix "is observed live", then restore the probe. *ground truth N39, Q12* | a33e7daf1, 2026-08-30 | The daemon sends that route no HEAD (C32), so no ordinary use can observe it. No look in 115 days | **nobody named** (sure no look; whether GGG has fixed it is unknown) | - | mine |
| 70 | One hand experiment per open forum question (Q3, Q6, Q7, Q8). *trade ground truth; SURFACES.md, forum row* | 4adb9c7a8, 2026-09-03 | Q1, Q4 and Q5 were answered by 09-09, Q2 and Q6 by half; for the open part of these four I found no later look | **nobody named** (likely) | the answered ones changed the render's table | mine |
| 71 | Prediction 2: an empty-computer look finds mostly what is on file. *the same* | 208fee0cc, 2026-12-23 | No date and no one to take the look | **nobody named** (sure) | - | the note |
| 72 | M3: the removed-heavy copy "stays asked at every later run"; "one row a build". *search/M3-LEDGER.md* | 6c1fb5721, 2026-10-20 | No row since 10-20; 306 commits to the search's source since. It is tied only to its own next run, which nothing calls for. A "Not doing" trigger (500 ms, decisions/search.md:33) reads this number | **nobody named** (sure) | - | mine |
| 73 | Read the fifteen P1 findings and find the shape. *#442* | 2026-12-02 | Open 21 days, not on the road; its counts were refreshed three times, the findings not read | **nobody named** (sure) | - | mine; also `owner`, `experiments` |
| 74 | "The sealed test again, on the next most expensive ritual". *#469* | 2026-12-07 | Open, not on the road | **nobody named** (sure) | - | mine; also `experiments` |
| 75 | Agents read `audits/` a record at a time and say what stays. *#553* | 2026-12-13 | Open, not on the road | **nobody named** (sure) | - | mine; also `experiments` |
| 76 | Read whether each mutant timeout is a real catch. *#391* | 2026-11-28 | Counts refreshed; the timeouts unread. #571's step added one partial reading, 12-16 | **nobody named** (sure) | - | mine |
| 77 | Write the violating change for a sample of pinned rulings. *audits/governance-2026-12/README.md:197; prose-2026-12 §8* | 2026-12-06, named again 12-11 | "still unrun" on 12-11; none found since | **nobody named** (likely) | - | `experiments`, re-checked in both records |
| 78 | A cold rewrite is "an audit to run when an area is doubted". *audits/governance-2026-12/README.md* | 2026-12-06 | None run since | **nobody named** (likely) | - | mine |
| 79 | The thin entry file "judged by real work". *#538, the owner's word* | 2026-12-22 | Names no number, date or judge; the cut is not made | **nobody named** (sure) | - | mine |
| 80 | "I will open them [pull requests] when the project settles". *CONTRIBUTING.md* | 31e0deade, 2026-12-10 | - | **nobody named** (sure) | - | mine |
| 81 | Awakened PoE Trade: "MIT code (to confirm at the clone)". *SURFACES.md* | 750f07630, 2026-09-13 | The row says the clone has been read three times since; the words still stand and I found no confirmation in `search/` | **nobody named** (likely) | - | mine |

## 4. The "Not doing" lines as waits

64 lines at `926c75fcf` (`python3 -I tools/bothy.py list | grep -c '^not '`), judged by `waits.py`. "Not fired" is the default there: for most the trigger is a user's report, and no issue in the tracker is an outsider's report of one, so I did not search further line by line. Treat that row as likely, not sure.

| State | Lines |
| --- | ---: |
| fired | 3 |
| overtaken | 2 |
| refused for good | 8 |
| no event named | 4 |
| cannot tell | 4 |
| not fired | 43 |
| **all** | 64 |

| State | Line | Where | Evidence | Confidence |
| --- | --- | --- | --- | --- |
| fired | New work on `acq web`'s pages (their look, their goldens held another way, a live feed for them) | decisions/frontends.md:42 | `acq web` goes: #582, removed on local `main` at 31e5e2925 | sure |
| fired | Type-level sync-policy filters | decisions/plans.md:20 | the owner asked for such an exclusion on 12-22 (#635); that it is one the parent rule "cannot express" is my reading | likely |
| fired | A gate check that counts the reviews of an artifact | decisions/process.md:41 | #483: a fourth review on 12-07 without the owner's word | likely |
| overtaken | Item counts beside `acq web`'s league select | decisions/frontends.md:46 | the page is removed (31e5e2925) | sure |
| overtaken | A login or a logout driven from an `acq web` page | decisions/frontends.md:51 | the page is removed (31e5e2925) | sure |
| no event named | A web listener beyond loopback (a phone on the LAN) | decisions/frontends.md:44 | "a design of its own" | likely |
| no event named | An allowlist of GGG's policy and rule names in the daemon log | decisions/daemon.md:59 | "a demonstrated need" | likely |
| no event named | Typing GGG's text where it enters the daemon (#132) | decisions/daemon.md:61 | "a need or value is identified" | likely |
| no event named | Replacing GGG's policy and rule names with the daemon's labels on `daemon status`, the dashboard and the diagn | decisions/daemon.md:62 | waits on the line above it | likely |
| cannot tell | A totals batch, a kept price or a kept answer | decisions/search.md:33 | 500 ms empty-query load, last read on this yardstick 2026-10-20 (`search/M3-LEDGER.md`) | - |
| cannot tell | A shorter mock stash window for the new-league rehearsal (`ACQ_MOCK_WINDOW_DIVISOR` on the harness's isolation | decisions/frontends.md:48 | needs a reading of what sets the suite's wall time; I found none | - |
| cannot tell | A test-line budget in the gate | decisions/process.md:42 | needs each shrunk crate's size against the size before; not measured here | - |
| cannot tell | The plan text's stale fold printed as a range when its ends are equal (`3 stale (13h–13h)`) | decisions/frontends.md:47 | goldens and transcripts not searched | - |

The refused-for-good lines name no trigger on purpose and are not listed.

## 5. Taken from the governance readers

I read `late`, `experiments`, `owner` and `safety` after making my own list. The Source column says where an entry came from.

- Named by a reader and re-checked by me at its commit or issue: entries 7, 9, 17, 24, 68, 29, 39, 44, 46, 47, 49, 51, 52, 53, 54, 73, 74, 75, 77.
- The governance note's five predictions are entries from the note itself, all not due.
- Used without re-deriving: the 21 third-review stops and "you changed seven" (NOTE.md:219-220), inside the C176 entry.
- Not entered, because they are gaps and not promises of a look, and not re-derived: `late`'s list of things nobody has tried (a sign-in on GGG's real page by a stranger, backup and restore by a person, an upgrade from alpha.1, macOS signing of the window); `owner`'s finding that the risen guard is recorded in a commit, an audit and #442 but not in a message to the owner; `safety`'s test of known methods and paths, open since 2026-11-11.

## 6. Commands

Run from the worktree; scripts are in this folder.

| Figure | Command |
| --- | --- |
| closes that do each duty | `python3 closes2.py` (word matches over `git log --grep='^Step: '`; 242 closes) |
| briefs naming a CI run | `python3 briefs_ci.py` |
| commits that remove tests | `python3 tests_removed.py` |
| retirement lines | `git log --since=2026-11-09 --format=%B \| grep -ciE 'retired .*; held by'` gives 532 |
| baseline commits | `git log --format='%h %cs %s' -- decisions/shape-baseline.tsv` |
| changes to the agent's references | `git log --since=2026-11-05 --format=%cs -- CLI-REFERENCE.md` (86), `MCP-REFERENCE.md` (45), both with `sort -u` (22 days) |
| search commits since the last M3 row | `git log --since=2026-10-21 --format=%h -- crates/acquisition-search/src` (306) |
| scheduled runs | `gh run list --workflow weekly.yml --event schedule`, the same for `gate-linux.yml` |
| Dependabot | `gh pr list --state all --limit 400 --json number,author,createdAt,state` |

## 7. What I did not read

- The rulings and audit records whole. I searched them for wording that promises a look (`kw.py`) and read around each hit; a promise in other words is missed.
- Most closed issues' bodies: only those found by that search or named by an entry.
- Private transcripts; the bundles of live runs on the Mac; `search/`'s tracks whole; the `test-cost` plan whole; the player study beyond a keyword search.
- The 47 closes that name no review, one by one.
- Nothing was compiled and no gate was run.

## 8. A pattern, mine

- **The moment matters less than what carries it.** Looks carried by an issue that named its moment, or by a date or a count, were nearly all made (#220, #476, #478, #464, #465). Looks a machine refuses to go on without were made every time I could check (the `Review:` line, the moved-mutant line). Looks carried only by a sentence in a skill or a record were made for a while and then lapsed (seats), or left no sign (the phase-close read).
- **An issue alone does not carry one.** #442, #469, #553 and #391 are open issues with no moment. None has been done; #391 has one partial reading.
- **A look made does not mean a change.** The guard on serious findings was read both times; the second time it had risen, and the rule it guards was kept with reasons given (ccc9afa54).
- This rests on few cases in each cell and on my own sorting. I would call it likely, not shown.
