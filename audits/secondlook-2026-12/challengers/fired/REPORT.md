# challenge-fired: the fired and overtaken verdicts, attacked

2026-12-23, about 00:25 to 00:45. `origin/main` is now `0d7e80e3c` (pushed; #582 closed 06:29Z), so what the readers call "unpushed" is not.
Scripts here: `show.py` (an issue whole from the fixed copy), `briefs.sh` (briefs and commits naming an issue), `sample.py`, `qt.json`, `disc.json`.

**Count: 33 verdicts (32, and C99's sentence). Stands 20; stands, weaker 9; falls 4.**

"Noticed" = the item itself, or the road, already says the event happened. A comment "this wait is met" on those tells nobody anything.

## Part 1

### Falls (4)

- **store:34, injected clock.** The reader takes `BuildLock::acquire_within` (c942482c6, 12-07) as the store timing "a wait of its own". The store already had such a loop, and the authors knew: #148 (closed 2026-11-01, the day after the line) calls `ensure_wal` "the one project-owned wall-clock loop in the store", gives its wait as a parameter (8de554bf0), and says "Not a candidate for an injected clock (`decisions/store.md`, "Not doing")". The later loop is the same kind, bounded by a parameter. So a retry loop was judged outside this trigger. What is true: the line's words are looser than its authors' meaning.
- **plans:19, `--deep` fan-out.** The Covens run of 2026-12-13 failed because substashes from a 26-day-old listing were gone and that counted as failure. #559 diagnosed that and closed it (C231). #559's text treats the extra cycle as expected ("the loop already expects a tab's substashes a cycle after the tab"). Nobody records that the second cycle hurt. The line's older text (removed in c54111125) reads "genuinely hurts (none so far)". The player study's three rounds are in a mock, and the line asks for live evidence. Leave as not fired, or cannot tell.
- **frontends:40, the daemon's allocator.** Both readings (#461, 12-06; the apply-memory record, 12-08) are older than the line's present words (0307ae43c, 12-15). That commit rewrote C213 and this line together and kept the daemon on its system's allocator. I found no later reading. The words were loosely true the day they were written; nothing has happened since.
- **frontends:49, a test seam into the page's script.** Not overtaken. 31e5e2925 reworded it to "the page's scripts", and it stands on `origin/main` for the desktop window. Its event has not happened. Verdict: not fired.

### Stands, weaker (9)

- **pricing:27, price feeds.** Fired 12-07/08 (#489), but seen and answered: the owner chose "option 1, leave the placeholder for now". Only the line's silence about that is left. Not an unnoticed firing.
- **#503.** Two conditions. The occasion came (e6ce0bfea, 12-16, gave `job.rs` a sixth state and tally fields). The "Waits on" line is the owner's ruling on `JobInfo.params`, still not asked. Do not write "this wait is met".
- **#635.** The note it names exists (f73d68d69, 2026-12-22 23:43, 35 minutes after filing). It turns the design into questions the owner has not answered (decisions 2 and 6). Met in letter; it now waits on his reading.
- **#324.** Wrong word. Its body says it waits on nothing for placement since his "put them in the card" (12-12), and the card (907467639, 12-01) is older than that. Decided, so overtaken, not fired. Only the label is out of date.
- **#302.** The refresh half happened (#578, closed 12-16). A second bullet, that the window writes nothing to the store, is still true: C168 says "no page writes intent until the policy page (#302) is built". Noticed: his comment of 2026-12-23T04:10Z gives direction for the design, which is what is left.
- **#13.** Fired 12-16, noticed the same day on the issue, then narrowed by him (2026-12-23T04:21Z: "Keep 13 open"). It waits on his reading of the player note, section 4.
- **#143.** Its named event, #142 built and showing the shape pays, never happened. A trial and his "I agree: A." replaced it. Noticed: the comment of 2026-12-23T04:27Z says so, and it is on the road.
- **#100 and #25** (two). Slice B's design read both on 12-16 and said "Stays open"; a comment on each says so. Half of an "or" is spent with the answer "needs none of it"; the other half (a consumer) has not happened. "Fired" would mislead. True and unrecorded for #100: that comment says the `frame.rs` row "is declined in 'Not doing'", and `decisions/daemon.md` has no such line.

### Stands (20), with the sentence for a comment

| Item | Noticed? | The evidence sentence |
| --- | --- | --- |
| plans:20 | no link either way | `RUN-LEDGER.md`, 2026-11-17 Standard row: 297 ids listed so as to leave out map and unique tabs, "a folder's children named one by one, so no folder carries a unique tab in"; the owner asked for the feature in #635 on 2026-12-23. (Certain from #635. The 11-17 date is arguable: listing ids did express it, by hand.) |
| process:41 | no | 710a390f7 (2026-12-22) saves "a fourth review of this build, one more than C176 allows", ordered by the session, quoting no word of the owner's. (Drop 0f794d440 of 12-07: it does quote him, though generally.) |
| pricing:28 | no | ddce2c2ea (2026-12-16, #491): "The reference copy (unit/tests/listing_before.rs) takes the same rule in its own text", 234 lines changed; the line is of 36b44b4cd. |
| frontends:42, :46, :51 | done | Removed from `decisions/frontends.md` by 31e5e2925, on `origin/main`. Nothing to say. |
| C99's sentence | no | 6673d1401 (2026-11-23, #303, C195) built the link back for a site search, so "The outbound half is unbuilt" is true only of a query in the language. |
| #182 | no | `acq web` was removed by 31e5e2925 (#582, closed 2026-12-23); of this issue only a job naming its tab by id, not name, is left. |
| #285 | no | The same removal; the window's half is on #424 and #431. |
| #518 | body yes, label no | The owner answered on 2026-12-12 (comment 2026-12-13T04:43Z); `trigger:user` dates from filing on 12-09. It still owes a registry sentence before code. |
| #519 | body yes, label no | "to the store", comment 2026-12-13T04:17Z; label as #518. It still owes an entry in `decisions/store.md` first. |
| #521 | body yes, label no | "constant", comment 2026-12-13T04:17Z; label as #518. |
| #142 | yes | His word of 2026-12-22 (comment 2026-12-23T04:27Z) declines the scenario corpus; the seeds half follows #143. |
| #573 | yes, twice | New fact only: Gate (Windows) 49878192697 (2026-12-16, fba67c06d) was **green** and logged Tcpip event 4231 at 19:09:54Z, before the window's Update tests (99e70227c) were in the tree. I re-read that log and 51223917308's. |
| #290 | not on the issue | **Earlier than the reader says:** e6ce0bfea (2026-12-16, #559) rewrote `job_report`, the apply's end report. A comment on #559 that day said #290 "rides with this step"; the brief then put it "Not in scope" (`roadmap/briefs/plans-559.md` at e4c8c8c9d). c0529cbc8 moved the function hours later. |
| #367 | no | Since the text was last checked (12-15), search steps closed without it: cf0e40282 and 004a57f0b (#484, 12-16), 4e6e754d6 (#395, 12-21), and 3f16e5255 (#479) edited `error.rs` itself. |
| #431 | no | 26b77047d (#608, closed 2026-12-22) changed the stat finder's list (`find.js`, `.found` in `page.css`), the code of the third fault; 3ccdfb7f0 (#579) reworked `draw.js`. Both follow the wait's last check on 12-15. A comment of 2026-12-23T06:21Z adds two faults and does not mention the wait. |
| #366 | yes, first on the road | #479 closed 2026-12-16, #473 closed 2026-12-23T01:25Z. |
| #588 | yes, on the road | #580 closed 2026-12-22; its close does not mention this issue. |
| #582 | closed | Closed by 0d7e80e3c. |

**Worth a comment, by my reading:** #290, #367, #431, #182, #285, #573 (the green run only), and a label note on #324, #518, #519, #521. The rest are noticed, or would be misread as "ready".

Reader's slip: notdoing-b dates pricing:28 and frontends:40 12-03. Those are author dates; the commits are 12-05. No verdict turns on it.

## Part 2: a sample of 12 "not fired"

`python3 -I sample.py` (seed 20261223, over the 74). **Overturned: 0 of 12.**

| Item | What I tried | Result |
| --- | --- | --- |
| #272 price's age | every mention in issues, seats, the player's long note; #574/C230 | C230 records prior notes "before any verb reads them", so no second consumer; no ask of his. Holds |
| #207, #67 a real block, a denial | all `sends.jsonl` under `runs/` (one 503, no 403, no 429); ledger; the C++ app's ground truth | no block, no denial in either project. Hold |
| store:36 derived folder | issues, C++ reports | no report. Holds; his real folder's size unknown |
| process:42 test budget | reran `regrow.py main` | daemon 35,706 against 35,779: 73 short. Holds, barely |
| plans:22 selection notes | seat reports since 10-28, commits | nobody asks. Holds |
| frontends:41 queue TUI | the line's older text | the nearest miss: #580 is a queue view. But the text before c54111125 says "the queue-monitoring **TUI** slice". Holds |
| frontends:50 build step | commits, briefs since 11-06 | no such spike. Holds |
| pricing:25 legacy import | `decisions/`, roadmap, issues | no ruling. Holds |
| daemon:57 supervisor | #1, #633, C++ #187 | no one runs one. Holds |
| #40 one explain | every committed seat call log, tonight's records | no seat log since 10-18 has an explain call. Tonight's PoE2 reader's notes list five explain requests for five separate searches, not one zero term by term. Holds |
| daemon:55 keyring 4 | `Cargo.lock` (3.6.3), commits | no such package. Holds |

What it says of the 74: 0 of 12 fits anywhere from none to about 15 wrong (at 15 wrong a clean sample still has about a 5% chance). My estimate is **0 to 5**, a guess. The sample tests whether a recorded event was missed. It cannot test events that leave no record, which is most of the user waits.

## Part 3: the C++ app's users

`gh issue list -R smallcatlabs/acquisition-qt --state all --limit 1000`, all issue comments since 2026-10-22, and all 7 discussions.

- Since 2026-10-22 **one person** outside reported, twice: #234 (2026-11-11) and #440 (2026-11-21). The third non-owner issue (#715) is a bot's. No outsider wrote in a discussion.
- **#234**: a tab inside a folder is not shown as such, so it is hard to find; tabs left after a league ends cannot be renamed to tell them apart; a match inside a folder did not open it. Nearest to **#427**, whose text includes some thirty tabs sharing one name "with nothing beside it". It does not fire it: another program, a neighbouring fault (folders, where #427 is about characters, pages and leagues), and written 20 days before #427. It is evidence that a real player meets this kind of trouble.
- **#440** and the end of #234: an SSL failure on Windows from a library version and old files left by an installer. The owner first guessed an older Linux, and the user said it was Windows, so it does **not** fire musl (daemon:58), nor packaging (daemon:53, Gatekeeper or SmartScreen).
- Nothing since 10-22 about tabs chosen by type, a remembered league or price import.
- **Waits fired by a C++ user's report: none.**
- Older asks match three lines but predate them, so their authors could have known: headless use (#187, 2026-07-31, near daemon:57), a text export of all items (#120, 2025-08, near search:34), poe.ninja prices (#122, 2025-09, near pricing:27).

So the blind spot was real and changes no verdict. It does soften "a person who does not exist": the person exists on the other app.

## The table

| Verdict | Items |
| --- | --- |
| stands (20) | plans:20, process:41, pricing:28, frontends:42, :46, :51, C99's sentence, #142, #182, #285, #290, #366, #367, #431, #518, #519, #521, #573, #582, #588 |
| stands, weaker (9) | pricing:27, #13, #25, #100, #143, #302, #324, #503, #635 |
| falls (4) | store:34, plans:19, frontends:40, frontends:49 |

Of the 29 left, 15 were already noticed or finished where it matters: pricing:27, frontends:42, :46, :51, #13, #25, #100, #142, #143, #302, #366, #573, #582, #588, and #635 (filed tonight). Four more (#324, #518, #519, #521) say in their own text that nothing is awaited. **About ten are news:** plans:20, process:41, pricing:28, C99, #182, #285, #290, #367, #431, #503.

## Not checked

- Nothing built or run. Whether each fault is still in the code is the readers' word, #182's leftover included.
- The "cannot tell" and "no event named" verdicts, and the 62 "not fired" outside the sample; for #628 I read the issue but did not test the half-fired claim.
- #573: two run logs read, not the 44; attempt 1 of 49898810270 not read.
- Seat reports searched by pattern, not read whole. The C++ app's forum thread not looked at (no fetching allowed).
- A slip: one command of mine ran `du` with a pattern under his real store's path. It matched nothing and printed nothing.
