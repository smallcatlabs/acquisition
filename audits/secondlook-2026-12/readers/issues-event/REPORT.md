# issues-event: open issues that wait on an event

Count: 10 live, 6 gui, 6 consumer, 4 ci, 1 ruling = 27 (`python3 -I list.py`, over `data/open-issues.json`). A fresh `gh issue list` finds the same 27 open now.

Paths below are at `main` (99f139264, seven commits ahead of `origin/main` 926c75fcf) unless said.

**Order of work, stated plainly:** I had reached a verdict on each issue but had not yet written this file when I opened `issue-triage.md`. So the comparison is not as blind as you asked. The rows of 14 issues came up in the same output as my last evidence reads, the other 13 just after. No verdict was changed because of it.

## Verdicts

| # | Label | What the text says it waits on | Label = text? | Verdict | Confidence | Evidence |
|---|---|---|---|---|---|---|
| 590 | live | "A live run that shows a journal shorter than the daemon's count, or the next change to the preflight's end of a lifetime" | yes, half | **not fired** | sure | Tonight's daemon counted 400 sends (`progress.log`), its journal has 400 for that pid (404 lines: 2 opens, 2 sends of the login daemon). `end_lifetime` has no commit since the issue (`git log -L367,385:tools/preflight.sh`). Its text still fits the code |
| 481 | live | "The owner's next site sitting" | yes | **not fired** | sure | The last commit that landed a sitting is 7f7824a03 (round zh, 2026-12-02): `git log --since=2026-12-02 main -- search docs/design/trade-ground-truth.md`. Tonight's sitting was at the window, not the site. The row is still `exact`, `max_zero = "unlinked"` |
| 475 | live | "GGG documenting the PoE2 stash endpoints, then the owner's go-ahead" | no: a publication by GGG comes first | **not fired** | likely | The 2026-12-18 changelog (#634) names no PoE2 stash route; owner on #302, 2026-12-23: "there are no stash endpoints for PoE2 yet". I did not read GGG's docs. `Family::accepts` still refuses poe2 on stashes. The branch is 1640 behind, 3 ahead (body: 1155) |
| 423 | live | "The owner has refreshed his own store at least once in the league after Covens" | yes | **not fired** | sure | Tonight's PoE1 leagues were Standard and Covens (`run.sh`) |
| 207 | live | "The next real block to read" | yes | **not fired** | sure | No ledger row since 2026-12-12 has a block; tonight 402 of 402 answers 2xx |
| 67 | live | "The next real block, and a live login at which the owner denies once" | yes | **not fired** (a login happened, no denial recorded) | sure on the block, likely on the denial | See below |
| 66 | live | "Nothing in the code"; or "a live run shows the shape" | no: it waits on nothing | **not fired** (the live shape) | sure | Tonight each policy kept one set of rule scopes in every answer. See below on the text |
| 43 | live | The owner's ruling of the packet, put off 2026-12-12 | no: it is his word | **not fired** | likely | No later word in its comments. See below on its two older triggers |
| 33 | live | "The next site sitting, the owner's" | yes | **not fired** | sure | As #481. Its own command still lists nine catalogue rows |
| 27 | live | #475's first contact, or "a PoE2 price the owner wants to set" | no: #475, or his wish | **not fired** | likely | As #475; no comment asks for a PoE2 price. All 42 currency rows are still pc, xbox, sony |
| 324 | gui | "Nothing from the owner on where it goes" ("put them in the card") | label's event is the window's card | **fired** | sure | The card exists (907467639), his word is of 2026-12-12. No crate renders the clipboard text |
| 302 | gui | The window refreshing an account (#575); a design before the build | yes | **fired** | sure | #575 closed 12-16, #578 to #580 built, #581 closed 12-22; owner's sitting comment 12-23 |
| 285 | gui | The pages' look, parked until the window refreshes, then "refused" | yes, as a refusal | **overtaken** | sure | `acq web` is removed by 31e5e2925 (unpushed) |
| 272 | gui | "The owner asking for the column, or a second consumer of the time" | no: his ask, not the window | **not fired** | likely | No ask in its comments, #302's sitting comment or the player note |
| 142 | gui | A brief; since 2026-12-23, behind #143 and #582 | no | **overtaken** in half (scenario corpus declined); the rest **not fired** | sure | Owner's "I agree: A.", 2026-12-23 comment; #582 and #143 are open |
| 13 | gui | Slice B's design | yes | **fired** | sure | #575 closed 12-16, #580 closed 12-22. See below |
| 387 | consumer | Nothing | - | **no event named** | sure | Body has no wait. 44 `to_string_pretty` calls in 13 files on `main` |
| 143 | consumer | "#142 (t6)... only if t6 shows the table shape pays" | no: a trial's result | **fired** | sure | Trial done (`worlds-trial` 236947d3a); owner's word, 2026-12-23 comment |
| 100 | consumer | "Slice B's design... or another consumer that needs a row" | yes | **fired** for slice B (answer: needs no row); **not fired** for another consumer | sure / likely | #100's comment of 12-16 |
| 48 | consumer | "A batch a human cannot review row by row" | yes | **not fired** | likely | No price-plan code; the legacy import is still "until the owner rules" (`decisions/pricing.md`, C73) |
| 25 | consumer | "That agent consumer, or slice B's design" | yes | **fired** for slice B (answer: not needed); **not fired** for an agent | sure / likely | #25's comment of 12-16 |
| 8 | consumer | "A frontend that must not link SQLite" | yes | **not fired** | sure | Every frontend's `Cargo.toml` still names the store |
| 573 | ci | "A sighting" | yes | **fired** (12-16 and 12-23) | sure | See below |
| 558 | ci | Nothing | - | **no event named** | sure | The red-run error its label suggests came twice since (as #573). The page's five `<script defer>` tags have no failure handling that I found |
| 391 | ci | "Nothing outside the step" | - | **no event named** | sure | A newer weekly run exists; see below |
| 383 | ci | "Nothing; the choice above is the step's" | - | **no event named** | sure | cargo-deny still runs only in `gate-linux.yml`. No failed Gate (Linux) run on `main` since 12-13 (`wf-gate-linux.yml.json`) |
| 477 | ruling | "The owner's call to cut" | yes | **not fired** | sure | No later comment, no tag. One listed step's evidence arrived; see below |

Verdict tally (split ones counted by their first word): fired 7 (324, 302, 13, 143, 100, 25, 573), overtaken 2 (285, 142), no event named 4 (387, 558, 391, 383), not fired 14.

## The ones that are fired, overtaken, or need more than a row

**#573, fired, and the logs say more than the issue does.** I read the ports step of all 44 decided Gate (Windows) runs on `main` since the step landed (`ports.sh`, `ports.txt`; last attempts only).
- Event 4231 (TCP ports exhausted) is in two of them: red 51223917308, and **green 49878192697** (2026-12-16, fba67c06d), event at 19:09:54Z. Attempt 1 of 49898810270 is a third, from the issue's comment, not re-read by me. So the space ran out three times and failed a test twice.
- The issue's comment of 12-16 wonders whether the window's new Update tests are the cause. The green run's commit is older than those (`git merge-base --is-ancestor 99e70227c fba67c06d` is false). So exhaustion happened without them.
- The comparison the comment of 12-23 left undone: three green runs without an event also have two excluded blocks of 100 TCP ports. That shape does not mark out the red runs.
- Event 4266 (UDP) is in three green runs.
- Three other red runs on `main` since 12-22 are different faults, with no 4231: 51086015382 (a lock file held by another process), 51094799242 (`ERR_CONNECTION_REFUSED`), 51251973214 ("a login is being recorded"; this one is `origin/main`'s tip). Unpushed b77855710 looks aimed at the last (a guess from its title).

**#477, not fired, but its step 2 has its evidence.** Step 2 is "a bounded live refresh on the current send path". Tonight: ceiling 600, 400 sends, built at 1149a1881, which contains #593, #594 and #601. The body's "No live run has been made since the limiter changed" is out of date. Two differences from a normal live run: no driver, so its verifier did not run, and no ledger row on `main` (a draft row is on `study/release`, 1f8f50cda). The cut itself is still his.

**#302, fired.** The window refreshes and signs in, but still sends a new account to `acq policy set` (`acquisition-desktop/src/main.rs:241`). What remains by its own text is a design. The player study proposes one (`study/player`, NOTE.md §5); he has not read it.

**#13, fired, then narrowed by the owner.** On 2026-12-23 he kept it open for "a tab they know they want refreshed early", to be read by the player study. That study is finished and answers it (NOTE.md §4). It now waits on his reading.

**#324, fired.** Nothing named is still awaited. It shares code with #424, #431 and #30, all open.

**#143, fired.** On the road behind #582, #366 and #634. Its body still says it waits on #142.

**#142, half overtaken.** The scenario corpus is declined. The seeds half is to be re-cut after #143 and #582.

**#285, overtaken** once 31e5e2925 is pushed. The window's half is on #424 and #431.

**#100 and #25.** Slice B was designed and needed neither, so the wait each body still names is spent and only the general consumer is left. The design said #100's `frame.rs` row "is declined in 'Not doing'"; `decisions/daemon.md` has no such line.

**#67.** Tonight's login was one token POST, 200, `wait_ms` 0 on a fresh daemon, then `/profile` 200. The daemon log shows one login flow and no line with "denied" or "cancel". A denial sends nothing to the API, so the send journal could never show one. The login adds nothing on the code's lifetime or on a superseded refresh token.

**#66.** The code moved to `acquisition-pacing/src/limiter.rs`, and #593 changed how a policy that mixes scopes is counted (`parts_of`: the account's old count is now used, not left aside). The body's "orphans the old one" predates that. **Cannot tell** by reading alone which part still holds; a scripted `spec.rs` row would tell. #605 holds a neighbouring fault.

**#43.** Its two older triggers: (a) removed items piling up: tonight's four applies report only `added`, which looks like a store filled from empty (a guess), so tonight says nothing on this, and the counts in the body may no longer describe his store. (b) the empty ask over 500 ms in a release build: **cannot tell**. The body gives 0.37 ms held, 98 ms one-shot warm, 688 ms one-shot the first time, and does not say which the 500 ms was about.

**#391.** Weekly run 50815528249 (2026-12-21, success): 812 mutants, 496 caught, 135 unviable, 181 timeouts, so 27% of 677 viable, as in the two runs before (`weekly.log`). Whether they are real catches is still unread.

## Did tonight's download carry what a `trigger:live` issue asks?

Journal: `python3 -I journal.py <sends.jsonl>`. 402 sends: 6 HEAD (204), 395 GET (200), 1 POST (200). **Not 2xx: 0.** No reported count over its limit, no restriction, least gap between starts 200 ms.

| Route | HEAD | GET |
|---|---|---|
| PoE1 stash list / tab | 1 / 1 | 2 / 336 |
| PoE1 character list / character | 1 / 1 | 1 / 45 |
| PoE2 character list / character | 1 / 1 | 1 / 8 |
| league list, profile | 0 | 1, 1 |
| token (POST) | - | 1 POST |

- It answers part of #477 (step 2) and is a clean instance for #590.
- It has no evidence for #67's five facts, #207 or #66, and does not touch #475, #481, #33, #27 or #423.
- **A correction to the brief:** this was not the first contact with the PoE2 character routes. `RUN-LEDGER.md` has four rows of 2026-09-02 (lines 63 to 66) that fetched them and stored 98 items.
- `RUN-LEDGER.md` on `main` has no row after 2026-12-13.

## Could anything but a person notice the event?

| Event | Record that would show it | Issues |
|---|---|---|
| Block, scope change, short journal | send journal (`status`, `rate`), daemon log | 207, 67, 66, 590 |
| A denied login | daemon log at most, not the journal (unchecked) | 67 |
| Site sitting | a new claim in `trade-ground-truth.md` | 481, 33 |
| New league, his refresh in it | the store's league list | 423 |
| PoE2 stash route | none here; GGG's changelog, outside | 475, 27 |
| An issue closing (#575, #580, #582, #143) | `gh issue view` | 302, 13, 100, 25, 142, 285 |
| Windows port exhaustion | the ports step of each run, **green ones too** | 573 |
| Weekly timeouts | the weekly run's summary | 391 |
| A dependency edge | `tools/arch-check.sh` | 8 |
| The owner's word | an issue comment | 43, 272, 477, 324 |
| An agent or batch consumer | none | 25, 48, 100, 387 |

`gh run list` gives only the last attempt's result: 49898810270 failed on a sighting and now lists as success.

## Against the triage

| # | Triage: blocked by | Agree? |
|---|---|---|
| 590, 423, 475, 207, 67, 272, 48, 8, 25 | outside event | yes (25: it also says the slice B wait is lost) |
| 481, 33, 43, 477 | the owner | yes; 43's "neither trigger has fired" is firmer than I can be on the 500 ms one |
| 66 | nothing | yes for the code; its body also needs re-reading after #593 |
| 27 | another issue (#475) | yes; it names the second trigger too |
| 324, 383, 387, 391, 558, 573 | nothing | yes |
| 302, 13 | the owner | yes on who is next. **13:** it says "closable on the owner's read"; he has since said keep it open (2026-12-23) |
| 285 | another issue (#582) | yes then; the removal is now committed, unpushed |
| 100 | outside event | yes; it says `frame.rs` is "to be declined", which is not done |
| 142 | the owner (his read of the note) | **no longer:** he answered 2026-12-23; it is behind #143 and #582 |
| 143 | another issue (#142) | **no longer:** same answer; it is behind #582 |
| 477 | "steps 1 and 2 are a session's and he has asked for neither" | **partly out of date:** step 2's evidence exists |

The three changes on 13, 142 and 143 came after the triage was written, not from an error in it. None of the 27 was opened or closed since.

## What I did not read

- GGG's documentation or changelog beyond the text pasted in #634.
- His real store; the size of its removed history.
- Attempt 1 of 49898810270; Windows runs on other branches; cancelled runs.
- The timeout logs of the weekly run.
- The two studies' notes beyond a search for these issue numbers and part of the player note.
- The code behind #66 as a test; I compiled and ran nothing.

## A pattern I see (mine)

- On 11 of the 27 the label does not name what the text waits on. Six wait on something else: #475, #27, #43, #272, #142, #143. Five wait on nothing: #66, #383, #387, #391, #558.
- Seven bodies waited on another issue or its design: #302, #285, #13, #100, #25 (#575), #142 and #143. GitHub records those closings, and comments followed them, but the bodies' "Waits on" lines mostly still name the old wait.
