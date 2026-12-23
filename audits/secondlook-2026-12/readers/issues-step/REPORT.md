# issues-step: the 52 open issues labelled `trigger:step`

Read at 00:15 to 00:20, 2026-12-23. "The tree" is `main` at `99f139264`
(seven commits past `origin/main`, `926c75fcf`); nothing was compiled or run.

**The count is 52**: `python3 -I -c "import json;print(sum(any(l['name']=='trigger:step' for l in i['labels']) for i in json.load(open('../data/open-issues.json'))))"` from this folder.

## The counts

Each comes from `python3 -I build.py`, which reads `verdicts.tsv` (one line an issue, my verdicts).

| | |
| --- | ---: |
| Wait on nothing now (none named, or the one named has fired) | 49 |
| of those, the subject still stands whole | **44** |
| of those, it stands in part: #214, #326, #385, #572 | 4 |
| of those, it is going: #582 | 1 |
| Still wait: #538, #628, #638 | 3 |
| Of the 44, not on the road | 38 |

- **Named a wait that has fired: 5.** #290, #366, #367, #582, #588.
- **Subject wholly gone: none. Going tonight: 1** (#582: its build is on `main` unpushed as 31e5e2925 and 99f139264, with no close commit yet).
- **#610 is counted as waiting on nothing**: only its second half waits, on a sitting.

**The oldest ten that wait on nothing and whose subject still stands**, by date: #30 (10-22); #196, #197, #201, #213 (11-09); #251, #252, #253, #254 (11-11); #290 (11-19). #214 (11-09) would be among them if a subject standing in part counts. None of the ten is on the road.

## The table

- **Days** are to 2026-12-23. **Steps** are closed steps in every area since the issue's full opening time (`python3 -I age.py`, output `age.txt`). 242 is every closed step there is: the first `Step:` commit is of 2026-11-09, so #30's figure is a floor.
- **Wait verdict** uses COMMON.md's words. "No event named" is also what I write where the text says it waits on nothing.
- **Triage** is what `issue-triage.md` says blocks it, and whether I agree. I opened that file only after `verdicts-before-triage.tsv` was written; one evidence cell (#251) was reworded after, no verdict.

| # | Opened | Days | Steps | Road | The wait, from its text | Wait verdict | Subject | Confidence | Triage: agree? | Evidence |
| ---: | --- | ---: | ---: | --- | --- | --- | --- | --- | --- | --- |
| 30 | 2026-10-22 | 62 | 242 | - | none | no event named | stands | sure | nothing: yes | body "Waits on. Nothing"; no query generator in crates/acquisition-search/src/show.rs on main |
| 196 | 2026-11-09 | 44 | 242 | - | none for checks 10 and 12; "For the door grep, a staging first" (its own work) | no event named | stands | sure | nothing: yes | tools/arch-check.sh:56,66,671 still hold the three; only clippy.toml and the search crate's exist |
| 197 | 2026-11-09 | 44 | 242 | - | none | no event named | stands | sure | nothing: yes | no unwrap lint in the daemon's lib.rs; 252 lines by the issue's kind of grep (253 at filing's recount) |
| 201 | 2026-11-09 | 44 | 242 | - | none | no event named | stands | sure | nothing: yes | no [profile.release] in Cargo.toml; tokio features = ["full"] (Cargo.toml:28) |
| 213 | 2026-11-09 | 44 | 242 | - | none ("Nothing for the test") | no event named | stands | likely | nothing: yes | no commit cites #213 since d084e3a8a (12-02); no such test found in the plan crate's tests by grep |
| 214 | 2026-11-09 | 44 | 242 | - | none | no event named | partly | likely | nothing: yes | columns, status filters (6), constant fields still there; the web items went with 31e5e2925 |
| 251 | 2026-11-11 | 42 | 229 | - | none | no event named | stands | sure | nothing: yes | C63 *Pinned:* nothing yet; store_answers.rs reads one id, c01, in the JSON alone; no MCP test found by grep that reads one |
| 252 | 2026-11-11 | 42 | 229 | - | none | no event named | stands | sure | nothing: yes | C120 *Pinned:* nothing yet; C120 named in code only at acquisition-plan/src/shop.rs:7 |
| 253 | 2026-11-11 | 42 | 229 | - | none | no event named | stands | sure | nothing: yes | C150 *Pinned:* nothing yet; the transport crate has no tests/ directory |
| 254 | 2026-11-11 | 42 | 229 | - | none | no event named | stands | sure | nothing: yes | C155 *Pinned:* nothing yet; no check under tools/ names self-hosted; the guard is now in three workflow files (breakers.yml too) |
| 290 | 2026-11-19 | 34 | 192 | - | "The next step in the frontends area that touches the apply's report" | fired | stands | sure | nothing: yes | c0529cbc8 (2026-12-16, #578) moved job_report to acquisition-verbs/src/words.rs:724; it still says nothing of a closure |
| 326 | 2026-11-25 | 28 | 164 | - | none | no event named | partly | likely | nothing: yes | query_said unchanged (verbs/src/saved.rs:1217); the search form that saved the other kind went with 31e5e2925, rows it saved stay |
| 366 | 2026-11-28 | 25 | 142 | road 2 | #479, and #473 before it on the road | fired | stands | sure | nothing: yes | #479 closed 2026-12-16, #473 closed 2026-12-23T01:25Z; the first search counts 172 lines on main, 162 at e48b4fce4; the web speller part is gone |
| 367 | 2026-11-28 | 25 | 141 | - | "to be taken by the next step in the search" | fired | stands | sure | nothing: yes | many search steps closed since (layout-0 to 6, values-1 to 3, search-376, 382); the words stand at error.rs:225 and in no test or golden |
| 369 | 2026-11-28 | 25 | 139 | - | none ("Nothing but the harness, which is this issue's work") | no event named | stands | sure | nothing: yes | GenerateConsoleCtrlEvent and CREATE_NEW_CONSOLE named nowhere in crates or tools |
| 385 | 2026-11-28 | 25 | 139 | - | none | no event named | partly | sure | nothing: yes | C79, C110, C189 still "nothing yet"; C191 deleted by 31e5e2925; 31 rulings read so on main, 33 at 12-15 |
| 389 | 2026-11-28 | 25 | 139 | - | none ("Nothing recorded") | no event named | stands | sure | nothing: yes | db.prune called only at daemon/queue.rs:526 |
| 392 | 2026-11-28 | 25 | 139 | - | none | no event named | stands | sure | nothing: yes | near() (bind.rs:555) still sorts within a score, keeps three, and ranks a contained word last |
| 414 | 2026-11-29 | 24 | 134 | - | none (its old wait fired and was removed 12-15) | no event named | stands | sure | nothing: yes | no selftest in tools/window-bar.py |
| 424 | 2026-12-01 | 22 | 128 | - | none ("Nothing recorded") | no event named | stands | likely | nothing: yes | gemSockets on NOT_DRAWN (panel.rs); lies (window.rs:551) reads neither container nor socketed_in; no inventoryId in the search's src |
| 426 | 2026-12-01 | 22 | 128 | - | none ("Nothing recorded") | no event named | stands | sure | nothing: yes | bind.rs:1349 "lists all"; draw.js:479-480 draws readings as code |
| 429 | 2026-12-01 | 22 | 128 | - | none ("Nothing recorded") | no event named | stands | sure | nothing: yes | Move (state.rs:875) is By, First, Last; no ArrowRight or ArrowLeft in the page |
| 442 | 2026-12-02 | 21 | 124 | - | none | no event named | stands | likely | nothing: yes | no record classing the 15; the comment of 12-22 re-reads the guard and classes none |
| 453 | 2026-12-03 | 20 | 108 | - | none | no event named | stands | sure | nothing: yes | LEAST_RUN 2048, answer_on and answer_afresh public (answer.rs:3156, 3548, 3562) |
| 463 | 2026-12-07 | 16 | 102 | - | none | no event named | stands | sure | nothing: yes | builtInSupport only on NOT_DRAWN (panel.rs:146); both catalogue rows still say no mark names it |
| 468 | 2026-12-07 | 16 | 102 | - | none | no event named | stands | likely | nothing: yes | no sweep commit; comment lines in arch-check.sh 502 to 545 and docs-check.sh 184 to 216 since 12-07, gate.sh 152 both |
| 469 | 2026-12-07 | 16 | 102 | - | none | no event named | stands | likely | nothing: yes | no commit or record of a second sealed test found by git log --all --grep |
| 499 | 2026-12-08 | 15 | 83 | - | none | no event named | stands | sure | nothing: yes | params.rs:372-373 and server.rs:536 unchanged in the claim |
| 505 | 2026-12-09 | 14 | 81 | - | none | no event named | stands | sure | nothing: yes | mockggg.rs:57-59 and hits_within (103) slide; per-daemon counters |
| 538 | 2026-12-12 | 11 | 73 | road 11 | the design note, "for him to read before anything changes" | not fired | partly | sure | the owner: yes, for another reason | the note is written (origin/study/governance), his read is on no comment; step 1 is over by his word of 12-22 |
| 542 | 2026-12-12 | 11 | 72 | - | none | no event named | stands | likely | nothing: yes | keyring_disabled reads ACQ_NO_KEYRING alone (auth.rs:655); one driver it names, persist-check.sh, went with 65b665c29 |
| 553 | 2026-12-13 | 10 | 61 | - | none | no event named | stands | sure | nothing: yes | 1,638 files under audits/ on main, 1,632 at 12-15; no table to the owner found |
| 555 | 2026-12-13 | 10 | 61 | - | none | no event named | stands | likely | nothing: yes | tracer-rung.sh reads no earlier bundle; tracer-verify.py:87-90 still mirrors bucket_for, which no crate has |
| 563 | 2026-12-14 | 9 | 56 | - | none | no event named | stands | sure | nothing: yes | seat_faults.rs asserts only shown["item"]["unread"][0]["part"] |
| 572 | 2026-12-15 | 8 | 51 | - | none | no event named | partly | sure | nothing: yes | four of five stand: no workflow names tracer-rung-breakers.sh, no daemon site makes KeyringOutcome::Failed, jobs.rs:86-103 docs spliced, protocol.rs:247 |
| 582 | 2026-12-16 | 7 | 44 | road 1 | the owner's sitting at the window; his answer on decision 10 | fired | going | sure | the owner: **no** | comments of 12-22 and 12-23; 31e5e2925 and 99f139264 on main, unpushed, no close commit yet |
| 588 | 2026-12-16 | 7 | 33 | road 6 | "to weigh, with #580" | fired | stands | sure | nothing: yes | #580 closed 2026-12-22; Round::read and met (verbs/src/refresh.rs:1245) keep the round open on any fault but an update |
| 589 | 2026-12-16 | 7 | 33 | - | none for its default way; #581 and #302 for "when" | no event named | stands | sure | nothing: yes | the default "can go at any time"; #581 closed 12-22, #302 open; sentences at client.rs:426,442,484, daemon.rs:584,640,1694, index.rs:146 |
| 605 | 2026-12-22 | 1 | 26 | - | none | no event named | stands | likely | nothing: yes | limiter.rs unchanged since filing; a report moves its own endpoint alone |
| 607 | 2026-12-22 | 1 | 23 | - | none | no event named | stands | likely | nothing: yes | line_value and displayed_as unchanged in kind; the pages, one of its named readers, are gone |
| 610 | 2026-12-22 | 1 | 18 | - | none for the kind; "a sitting for the bound's meaning" | not fired (the second half alone) | stands | sure | nothing (its note names the sitting): yes | trade-game-forms-v1.toml:2609 and 2481 kind = "other"; no sitting since 12-22 in git log -- search |
| 621 | 2026-12-22 | 1 | 5 | road 7 | none | no event named | stands | sure | nothing: yes | run.rs:168-170 calls attach |
| 622 | 2026-12-22 | 1 | 5 | road 8 | none | no event named | stands | sure | nothing: yes | daemon/kinds.rs:736 |
| 623 | 2026-12-22 | 1 | 5 | road 5 | none | no event named | stands | sure | nothing: yes | Redactor::new takes the index's one name; login.rs:398 logs the name |
| 624 | 2026-12-22 | 1 | 4 | - | none | no event named | stands | sure | nothing: yes | the three tests in ratelimit/tests/spec.rs:866,1329,1409; post_form's route at choke.rs:1113 |
| 626 | 2026-12-22 | 1 | 4 | - | none | no event named | stands | sure | nothing: yes | basis_rule masks store and build alone; 13 literals in 8 test files (the issue says 9) |
| 627 | 2026-12-22 | 1 | 4 | - | none | no event named | stands | sure | nothing: yes | 97 tests in the MCP crate's tests (95 in the issue), 13 lines with assert_spoken_as( |
| 628 | 2026-12-22 | 1 | 4 | - | the design note for worlds and cases as data, "add it with that design, not before"; the owner asked whose key it is | not fired | stands | likely | the owner: in part | the design half fired: he adopted the note 12-22 (comment on #143), its build is not made; no answer on the key found on #628 or #598 |
| 634 | 2026-12-23 | 0 | 0 | road 3 | none | no event named | stands | sure | opened after the triage | derive.rs:52-54 still says Suffix#; no new claim in the ground truth |
| 636 | 2026-12-23 | 0 | 0 | - | none | no event named | stands | sure | opened after the triage | take_locks before the log (start.rs:443); ggg_door.rs:59 still makes the empty log |
| 637 | 2026-12-23 | 0 | 0 | - | none | no event named | stands | sure | opened after the triage | desktop main.rs:140, 625; refused cleared only on an accepted click or a login |
| 638 | 2026-12-23 | 0 | 0 | - | "Decide when the window's outline is next worked on" | not fired | stands | sure | opened after the triage | outline.rs's last commit, 99f139264, is 61 s older than the issue; places.rs:99-114 still has the fields |

## The waits, where there is more to say

- **#290, fired 2026-12-16.** "The next step in the frontends area that touches the apply's report." c0529cbc8 (#578) moved `job_report` from the CLI into the verbs, the day after the issue was last checked. No comment on the issue notes it.
- **#367, fired many times.** "To be taken by the next step in the search." Among the search steps closed since are layout-0 to layout-6, values-1 to values-3 and search-382. One, search-376, came back to this issue on 12-02 and left this item.
- **#588, fired 2026-12-22.** It asks to be weighed "with #580", which closed that day without it. It went on the road the same evening (329add120).
- **#628, half fired.** The design note it waits for exists (branch `worlds-trial`, `audits/test-cost-2026-12/design-worlds-and-cases.md`) and the owner adopted it: "I agree: A.", on #143, 2026-12-23T04:27Z. #628 has no comment saying so. The build of that design is #143, not done. The other half, whose the new answer key is to rule, was "left open"; I found no answer on #628 or #598.
- **#538, not fired.** Step 1 is over by his word (comment of 2026-12-23T04:32Z). The note he asked to read first is on `origin/study/governance`; no comment records his read.
- **#638, not fired.** "Decide when the window's outline is next worked on." `outline.rs` was last changed by the commit the issue was filed from.
- **#589** names #581 (closed 12-22) and #302 (open), but says its default way "can go at any time", so I count it as waiting on nothing.

## What goes with the removal of `acq web` (#582)

| Issue | What goes |
| --- | --- |
| #582 | All of it |
| #326 | The search form, the door that saved the second kind of row, and one of the two goldens it names. The terminal's words and rows already saved stay |
| #214 | "One surface only": the web `apply` and `fetch_leagues` items and what the page ignores |
| #385 | C191, one of its four rulings, deleted by 31e5e2925 |
| #366 | The web speller and the question whether it becomes exhaustive |
| #290 | One of the three places it says already hold the advice's words |
| #607, #389, #463, #572 | A mention only: the pages as a reader, or a page golden cited as evidence |
| #626 | Nothing it asks for; it already says the page goldens go with #582 |
| #638 | Nothing: it was filed by the removal, about what the removal left |

## Promises of a later read, count or measurement

| Issue | The promise | Made? |
| --- | --- | --- |
| #538 | "He is told the ablation's result before step 2" | Yes, 2026-12-22 |
| #463 | Two counts over a new league | Yes, 2026-12-13; its three follow-on items are not done |
| #442 | Class the 15 P1 findings; since 12-22, "the window to read is now from 2026-12-07" | No. #476's close counted the marks again and classed none |
| #453 | Workers' share of peak memory, and the least run, on the new corpus layout: "left open" | No record found |
| #505 | Whether a 429 counts "stays a switch until it is measured" | No claim found in the ground truth; tonight's refresh met no 429 (`DEPARTMENTS.md`, not re-derived) |
| #624 | The mutation run "is run again on `main`'s limiter first" | No record found |
| #610 | "One question on a sitting's sheet first" | No sitting found since (`git log --since=2026-12-22 main -- search`) |
| #607 | "Each part measured alone first" | No; `show.rs` changed since only by the web removal and a table update |
| #201 | Release profile, tokio trim and `acq-desktop`'s size, measured | No |
| #389 | A start over a stopped 3,000-tab apply, measured | No record found |
| #468 | The close says "whether the rest of the tree is worth the same" | No sweep yet |
| #469 | Open the sealed ritual at the series' end and count | Not begun |
| #621, #622 | "To check before building", "To check first" | Not yet; both are on tonight's road |
| #628 | The owner is asked whose the key is | Asked 12-22, no answer found |

#414 is the known case of a fired wait nobody saw: its comment of 12-15 says the bar was measured four times after it asked for a check "when the bar is next measured".

## Against the triage

The triage has 48 of the 52: 45 "nothing", 3 "the owner". #634, #636, #637 and #638 were opened after it. I agree on 47 of the 48 as to whether the issue waits.

- **#582, disagree.** The triage says it waits on the owner's sitting at the window. His word that the sitting counts is a comment of 2026-12-23T04:10Z; the triage file was last written at 04:43Z, so it was already out of date.
- **#538, same answer, other reason.** The triage says he is to be told the ablation's result. He had been told and had chosen by 04:32Z; what waits now is his read of the design note.
- **#628, in part.** The owner's answer is one half; the build of the adopted design (#143) is the other, and the triage's note says only "add with the worlds design".
- **#326, a detail.** The triage's "one function and two goldens" is one golden since 31e5e2925.
- Outside my set: the triage has #143 waiting on #142. The owner's comment of 04:27Z ended that wait.

## What I did not do or read

- No program was run, so behaviour is judged from source alone. "Likely" marks where that reading was partial.
- For #213, #442, #453, #468, #469, #624 "not done" means that my searches of `git log` and the tree found nothing, not that nothing exists elsewhere.
- For #214 I checked the columns, filters, constant fields and web items by grep, not every line of its list. For #366 I re-ran two of its searches and did not class the hits. For #468 I counted comment lines by `^ *#` over the whole scripts, not their headers.
- For #624 and #626 to #628 I did not re-derive the issues' estimates of size, except the counts shown.
- I read #142, #143 and #302 and closed #598 beside my set; the other issues mine name were checked only for open or closed.
- `exists.py` looked for every path and backticked name in each body (`exists.txt`); its misses include notations that were never literal text.

## A pattern, marked as mine

- **A wait that names a kind of work, not an issue number, fires without notice**: #290 and #367 here, #414 before them. The two that name issue numbers and are on the road (#366, #588) were noticed.
- **A decision is written on one issue and not on the others it settles**: the worlds design's adoption is on #143 and not on #628.
