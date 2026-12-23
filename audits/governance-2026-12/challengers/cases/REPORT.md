# The "cases" challenge to the first synthesis

## Summary

The synthesis is right that rules lack an exit, that gate stages can move to the sessions, and that a third failing round wants a different look. Way 1, as written, does not survive the record. Six things should change before the owner is told anything.

1. **"A held entry is one line" has been tried and advised against.** A pass on 2026-11-27 moved 1.6 KB of an estimated 9 to 11, and its record says "Do not run another". Re-forming would move or drop 77.6 KB of text in 150 entries. In my random ten, three had a clause outside the headline that changed or directed work, and five carry a clause their pins do not hold.
2. **"Process has no registry entries" empties the skills.** They point at the rulings and say they do not restate them. Every number in the count of reviews is in the registry alone.
3. **The return ticket has been tried.** 146 parked items each had a trigger, and nothing watched them. The losses I found that hurt were ones the cutter did not know they were making, so no ticket would have been written. The documentation stage, the synthesis's one example, is misread.
4. **4,500 bytes does not hold what section 8 lists.** The listed parts come to about 6,000 before any stop or pointer.
5. **"How many reviews" is not clear of the invariants.** Ten of the 21 third-review stops were on code that sends to GGG or drives live runs, which section 7 keeps for the board. In seven the owner's answer changed what was built or how it was looked at.
6. **The count in section 9 is not honest yet.** It omits eight kinds of addition.

What I would tell the owner instead: keep the second exit, but give each withdrawal a reader; shorten an entry only when it is amended for another reason; move process rules into skills clause by clause, before deleting them; let stages go to sessions; keep the count with the owner for the send path.

## The attacks, by weight

### 1. One line per held entry (item 3)

**It was run.** `audits/retire-2026-11/README.md`, "What followed", on the pass over 53 entries (`4f618da4b`): "This census's estimate was six times too high. It gave 9 to 11 KB; the pass moved 1.6 KB." A sentence marked as mechanism from the text was, read against the code, "most often a 'never' or an 'only', the owner's stored data, the antecedent of the next clause, or an `Unbuilt` line". Then: "**Do not run another.**" That is the builder's and the orderer's advice, not an owner's ruling. The synthesis does not mention it.

One cut in that pass removed a promise: "the account index is written atomically, synced" left C144 (the account index) at `f97320688`. A cold review caught it and it was back seven minutes later (`f32ed9d0e`).

**"Held" is true of an entry, not of its clauses.** The same census read 93 entries: of 444 clauses, 267 held, 91 partly or not, 55 that no test could hold, 31 restating another entry. It names 13 entries that are conventions for things not yet written: "That is the one case where an entry does work no holder's comment can."

**What would move** (`held.py`, measured): 181 live entries, 150 with a holder. Between headline and pins they carry 77.6 KB: 55.5 of rule, 22.1 of reason. 95 have more than one holder file, so "the holder" is often not one place. In 11, no pinned file names the ruling's id. All 150 are cited by at least one file the pin does not name.

**What an editor elsewhere loses.** `bothy.py pack` prints whole the rulings a file cites. With one-line entries it prints headlines, and the rest is in a file the editor was not sent to.

**The sample.** Ten of the 150 by `sample.py`, seed 20261223. "Outside the headline" is what one line would drop.

| Entry | Outside the headline | Finding |
| --- | --- | --- |
| C26, a 429 re-queues its job | a malformed `Retry-After` fails the job at once | Tested. Also quoted from the entry by two brief reviews (lanes-design, lanes-2c, 2026-12) to refuse a design before code existed |
| C35, annotations are irreplaceable | "backup is a store-managed snapshot" | Its pin is the `c35_` tests; the four in `annotations.rs` hold first-open races and synchronous writes, not backup |
| C38, plans bind | "new facts spend an action, never refuse the plan" | Held by apply tests |
| C42, the request budget | "a budget over actual wire sends is a different feature" | I found no holder; it marks a boundary of design |
| C59, realms per route | "an unobserved URL shape is never sent" | Relied on by the live-run skill (line 81) and by the poe2-prep brief review, neither a holder. "One row and a first-contact sample" is held by nothing |
| C112, the endpoint | only that user can serve or reach it | Survives as far as I read |
| C215, a sum of values | how terms count | Survives: its tests hold the clauses |
| C227, ask the listing before a stash fetch | a landing makes "the jobs they could change unjudged again" | **The entry was wider than its holder, and right.** Code and test covered less until `bcb1153d4` (2026-12-15), whose message argues from this clause |
| C228, a session's live run | tells the owner before and after; the owner keeps login and first contact | Pinned, but the pin tests only the bound. The rest is held by nothing |
| C230, a change records what it replaced | older events carry neither field; no verb reads them yet | The second half is held by nothing; the reason says why the loss is permanent |

C227 is the case to show the owner. With the sentence only at the holder, the holder's narrower account would have been the only one.

**Amendments do not shrink on being told to.** C192 (an entry states a property, its mechanism lives at the code) has asked over-limit entries to shed mechanism when amended since 2026-11-20. `decisions/*.md` went from 127,376 bytes on 2026-11-27 to 174,798 on 2026-12-22. New entries are part of that, so this shows the rule did not stop growth, not that it failed each time.

### 2. Process with no registry entries (item 4)

The ablation showed that a review was *owed* reached builders through the skill file. It did not test the count, the exemptions, the stop or the close's contents. And the skills point back. Cold-review: "Hold the count against C176"; "Whether a fix round needs a review of its own is C175's to say, and this skill does not restate it." Session-close sends its reader to C171, C178, C179 and C180.

I read the 20 live entries by clause against skills, hooks, tools, workflows, the brief template, the prompts, `CONTRIBUTING.md` and `AGENTS.md`, by grep and by eye; another reader might move a clause or two.

| Ruling | In no skill, hook or tool text | An outcome it changed |
| --- | --- | --- |
| C170, who decides | the list of the owner's classes (only the wire is elsewhere) | every stop below |
| C171, commit and push on green | one approval runs a series; the owner's look comes after a commit | its grant over a harness's defaults was added after a runner obeyed the harness (`8e04545a0`) |
| C172, who does what | all of it | design choices sent on in #303 and #183 |
| C173, a step's shape | the design brief is ruled first; a step slips rather than ships | – |
| C175, what is reviewed | the exemptions' exact edge: "unless it cuts or moves prose across many files" | the only clause that got the 2026-11-09 move reviewed (case 1 below) |
| C176, how many reviews | **every number and the stop** | all 21 stops |
| C178, the close | what the message must check and answer | – |
| C179, what reaches the owner | one issue one decision; "names the test that shows it" | stopped #213 on 2026-11-20 |
| C181, dates are advisory | all of it | – |
| C183, memory and tree | all of it | – |
| C185, one build, one measurement | no build while the owner sits | the measuring half is in two tools |
| C203, a plain question | all of it | – |

Mostly held elsewhere: C174 (briefs, by the template), C177 (reviewers), C180 (the road), C182 (structure first), C189, C192, C221, C228's bound. "–" means I found no outcome, so C181, C183 and C203 may be fair candidates to withdraw.

So the order matters: move the clauses, then delete. The skills then grow, which section 9 does not say.

### 3. Withdrawn, with the event that brings it back (item 2)

**It ran as "parks".** 146 parked items, each with a trigger, were retired on 2026-10-20 (`c54111125`). `roadmap/STATE-2026-10-19.md` says why: "106 parks held in markdown with no way to notice when a trigger fires", and "nothing scans for firing". The successor, the "Not doing … not until" lines, has the same fault: the `Outcome` classification was built on 2026-11-04 and its line stood until 2026-12-15.

**A named event that fired did not bring the thing back.** The lighter reading rule was on trial (#476), on the condition that serious findings per first review must not rise. They went from 0.98 to 1.61, and the close says the condition "did not hold, and the rule is kept all the same" (`ccc9afa54`). It gives reasons, and may be right; the event was an argument, not a return.

**The documentation stage is misread.** It did not leave without an event. It left on 2026-10-29 *with* a holder, the Linux CI job (`4b54e8c76`). That job went red on 2026-11-11 and #257 was filed the same day. The remaining 12 of the 25 days were the wait for the owner's ruling. The case supports moving stages to sessions. It says nothing for the ticket.

**Losses for which no ticket would exist**, because nobody knew they were withdrawing:

| Lost | How | Found |
| --- | --- | --- |
| Crate names in the frontends intro, which routed files to rulings | a comment tidy, `1a96371af`, 2026-12-02 | 20 days later, by re-running a trial: 36 of 216 files routed nowhere, 20 to the wrong area (`ccc9afa54`, fix `8b67fe66e`) |
| "A measurement runs alone" | the move of process text, 2026-11-09 | within the hour, by cold review (`126cb753a`, `793555eb4`) |
| The generator of the defence extract | one of 140 files deleted, `c756bd387`, 2026-10-10 | 11 days, when a later step surveyed generators (#53); restored 2026-10-28 |
| The "what did I last post" scope line | the parks' retirement, 2026-10-20 | 43 days, by a cold reader (`49ef63c0f`) |

**Cold review is what found the fast ones.** The `artifacts` stage came back in about 20 minutes because a review found its named holder held less (`7177329c2`, `45cb29464`). But a withdrawal that edits only documents is exempt from review under C175. As drafted, the second exit is the one removal nobody reads. Fix: a withdrawal is read cold by one reader asked only "what did this hold?".

### 4. The thin entry file (items 6 and 7)

`sizes.py`, from the text as it stands: head and "what it is" 985 bytes, the invariants' words 1,497, the rule text alone of who decides, commit and push, what reaches the owner, how to ask, and outside text 3,533. That is 6,015 before any stop or pointer. The hard rules, where the stops are today, are 2,725 more. 4,500 is reachable only by rewording the owner's rulings, which is the owner's.

It is also untested. The trialled router that filed correctly was 6,696 bytes, with the process file and every ruling still in the tree. The 466-byte floor filed 0 of 5. The earlier 3 KB router contradicted `AGENTS.md` in three places four days after it was written (#538).

What each cut paragraph did on record:

| Cut | Without it |
| --- | --- |
| Cross-cutting rulings | C46 (rules live in Rust) caught a second evaluator in the frontends-479 brief (`b3515758e`); C1 (crate edges) ruled out an option in #199. Both were design-time, before any check could fail. `pack` prints "`AGENTS.md` is not repeated here", so moved rulings vanish from it unless the tool changes |
| C154 (a retirement names its holder) | the review findings that a holder held less all lean on it |
| "Where things live" | reviews used its "no history in comments" line; no check covers all of it |
| Build order | I found no saved review naming it. Its failure, a stale `acqd`, now has the `artifacts` stage |
| Principles, stage list, procedures list | nothing found. These cuts survive |

### 5. The count of reviews and the gate's stages (item 5)

**Third-review stops.** I replayed the 21 in `readers/owner/rulings.tsv`. Fourteen are coded as plainly accepted. In these the owner's part changed something:

- #434: a fourth option was built, the check moved to the daemon's side.
- #500: "an edited or damaged file is not worth recovering. i'd recommend a simple error log". This is a ruling on what the product protects, reused later.
- #527: closed by the owner's choice on #524, which dropped the watcher for the ceiling's stop. This is live-run safety.
- #548: "looking for deeper patterns or abstractions that can get to the core issues and perhaps reframe them."
- #609, #614, #615: a reader with the whole history first, which led to cuts.

The proposed rule captures the last four. It would not have produced the first three. It would also impose a whole-history reading on the fourteen that simply closed.

**The conflict.** Ten stops were on the send path or live-run code: #434, #508, #522, #525, #527, #531, #533, #534, #548, #552 (my sort by title and issue). Section 7 gives the board "the invariants and what holds them", then gives management the count on that same code. In #522 the session itself offered a change to the closure ladder's clock.

**What sessions did with the count alone.** Twice a session passed the stop and filed it as a decision taken. In #483 the third review's fault was the session's own instruction, against an earlier ruling of the owner's; the fourth review came back clean. #606 landed after a third failing review, against the owner's prompt for that night, with faults of wording only. Neither did harm I can find, which favours the synthesis off the send path.

**Gate stages.** From 2026-10-27 to 2026-11-23 I found no stage change where the owner departed from the recommendation; the cost was delay. Section 7 survives. Two neighbours differ. A session proposed retiring the breaker suites and the owner's word kept them (#139, 2026-10-30). A session recommended a cap on test lines and the owner said not yet (#600); a replay had it crossed 43 times in six weeks. Sessions may move stages; a new cap, or the end of a whole class of check, should still be asked.

## The cases (item 1)

**The nine named**

| Case | Lost that mattered | Would still not leave |
| --- | --- | --- |
| Review checklist | Two rows whose only holder is the reviewer: no timer in the transport crate (choke-point grade, cited as holder at `acquisition-transport/src/lib.rs:56`) and the web count script. A third, page state, is half tested | those rows, until rehoused |
| Stage list and its check | nothing | – |
| Legacy price import (C73) | "an existing row is never overwritten", a person's prices, so hazard grade by Way 1's own test | the entry: a session could not withdraw it |
| Road's prose and prune | nothing | – |
| A brief's second review | nothing | needed a sealed trial, as the synthesis says |
| Documentation stage | nothing new; see attack 3 | – |
| Never posting; unsanctioned surfaces | nothing | both stay |
| Duties to review and to file | the review duty's edges (attack 2) | section 9 drops filing, which section 6 calls load-bearing |
| `artifacts` stage | nothing | saved by review, not by the door |

**Ten of mine**

| Case | Under the proposal since 2026-09-02 |
| --- | --- |
| 1. Process text moved, 2026-11-09 | The clause that required its review would be gone with the registry entry; the lost measurement rule stays lost |
| 2. C144's atomic index | The same cut, across up to 150 entries |
| 3. Crate names in the intro | Unchanged: 20 days unseen |
| 4. Defence generator | Unchanged: nobody would name "the next game export" for a file thought dead |
| 5. "Last post" scope line | Unchanged: 43 days |
| 6. MCP pricing park, lost in a record cut, restored `e9db23b2b` | Unchanged |
| 7. Live driver refusing every cycle after a daemon field left (`ec6744486`, noted on #524) | Unchanged: no gate or CI job runs its breakers, and no rule was withdrawn |
| 8. Weekly mutation run, a pin of invariant 3, red two weeks with no issue (#571) | Way 3's page could show it, if it lists that run. Section 6 should say so |
| 9. The entry byte cap, softened to a note 2026-10-26 | Entries over it went from 0 to 71. A named event ("entries grow") would have been true at once |
| 10. The wire stop, added 2026-12-22 | Correct growth. No exit touches it, and none should |

Seven of the ten are unchanged or worse. Way 1 acts on rules someone decides to remove; these losses came from edits, dependencies and unread alarms.

## The count (item 7)

The table is right about the bytes leaving `AGENTS.md`. It leaves out:

- 77.6 KB of entry text to be rehoused or dropped, "one step of work" by its account. The retirement wave took a net 20 KB from the registry and added a net 40 KB of comments (the `rules` report). That is the conserved obligation the synthesis itself condemns.
- A check on the form of an amended entry, with breaker cases.
- The withdrawn line's grammar in `bothy.py`, `docs-check.sh` and both breaker suites, and a list that only grows.
- The registry tool's root: it requires a *Pinned:* on each invariant in `AGENTS.md` (#538).
- Skills growing by attack 2's clauses, and every pointer to a process id in skills, hooks, tools and the template.
- A hazard grade for 181 entries, and someone to dispute it. In November, of 64 entries graded a session's and held or nearly so, a re-run kept back 16 whose promise on things not yet written nothing catches.
- Homes for the checklist's reviewer-held rows, and its pointers in code.
- The owner's page, its commands and its keeper; the look from an empty world; the whole-history reading at each third round. The table lists only the page.
- The 6.7 KB "Every session" section is counted as removed, though its content must reappear in the entry file.

## What I tried to break and could not

- Moving existing gate stages to the sessions.
- Dropping the stage list with its check, the principles and the procedures list.
- The road's prune, and the end of a brief's second review.
- Keeping never posting and unsanctioned surfaces in words.
- Asking for a whole-history reading, as an option rather than a duty.
- Rejecting Way 2: dates would have lapsed quiet rules, as it says.
- That plain repeals are filed as fictions: I found nothing against it.

Not done: I did not read the `work` or `outsider` reports, read `late` only in part, and ran no check or build. My count of review findings about weak holders is not tabulated, so I give none.
