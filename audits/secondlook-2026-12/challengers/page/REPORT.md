# challenge-page: the page bent, the claims broken

2026-12-23. Commands run from the worktree `acquisition-secondlook`. `F` is this folder, `R` is `audits/secondlook-2026-12/readers`.
`origin/main` moved during the night, from `926c75fcf` (the page's tree) to `0d7e80e3c` (`acq web` removed).

## The answer first

**Claims:** 1 stands, weaker. 2 **falls**. 3 stands, weaker (one of its three parts falls). 4 stands, weaker. 5 stands, weaker (its opening sentence falls). 6: (a) stands, weaker; (b) **falls**; (c) stands, weaker.

**Page, what must be fixed before the owner sees it:**

1. **The window line cannot improve.** `window_walk.py` prints "CLICKS ALONE STOP after 2 clicks" whatever the clicks find. I gave the page a button that offers a league with no terminal. The script found it ("LEADS ON: a league is offered"), and the page's own command still printed "stop after 2 clicks". Fixing the wall would not move the number that is there to show the wall.
2. **Section 7 already reads worse, because the project got smaller.** Its command names no commit. Run now it prints 1.39, 1.53, 3.50 and 1.54, where the page says 1.28, 1.41, 3.19 and 1.53. The only step between is the removal of `acq web`: rulings fell, checks fell, tests fell, and every ratio rose.
3. **#463 was not "chosen on 12-12 and not built".** His word that day was "now", to taking two counts, and both were taken the next day. The list is five.
4. **Two of the six rows under "Gaps accepted" contain gaps nobody accepted**, by the gaps report's own column.

---

## Part 1. The page

### 1.1 Section 1, how far a new player gets

Source: scripts a session wrote, over a mock a session wrote. Every program I started has ended.

Terminal, `walk.sh` (outputs `F/walk.*.txt`):

| What changed | Commands | Answers stop at |
| --- | ---: | --- |
| nothing | 11 | step 4 |
| **Tool's words:** one line, `next: acq refresh --plan`, after `acq auth` and an empty `acq search` (`F/word1/acq`) | 10 | nowhere |
| **Tool's words:** that line hands the same five commands joined with `&&` (`F/word2/acq`) | **5** | nowhere |
| **Script:** the help already on the screen counts as an answer (`F/s/walk-A.sh`, one line moved) | 11 | nowhere |
| **Script:** start at `acq auth`, and count the item when the apply says "+30 added" (`F/s/walk-B.sh`) | 9 | step 3 |
| **Worse tool:** 120 lines of noise round every answer, each command 3 s slower (`F/worse1/acq`) | 11 | step 4 |

- In every row the same 17 requests go to the mock and the same policy, plans and applies are run.
- The first change is a real help to a player. The second is mostly the count.
- The last row is a real worsening. Only the "seconds" line moves (4.6 to 37.3), and the page does not print it.

Window, `window_walk.py` (outputs `F/win.*.txt`; changes imitated by a script injected in the page):

| What changed | The page's command prints |
| --- | --- |
| nothing | 2 clicks, 76 words |
| **Words:** the paragraph cut, terminal still needed (`word.js`) | 2 clicks, **8 words** |
| **Real improvement:** a button that offers a league (`real2.js`) | **2 clicks, 76 words**; the lead shows only on a line the page's `grep -A2` cuts off |
| The same button at a fixed place on the screen (`real.js`) | the same, and the script does not see the button at all: its visibility test (`offsetParent`) skips fixed elements |

- The page's command does not print "0 items" or "4 commands". They come from other lines of the output.
- Worsening it cannot show: anything on GGG's real sign-in page, a keyring prompt, a large account, the download step.
- The J line ("never on record") is a search of ledgers. It moves when somebody writes a row.

**Keeps it straight.** Print the transcript's last answer, not a count: the words the player is left with. Have the script end where no click leads on, and print the leads. The honest form of this line is a person: the owner at each release, or the first outsider.

### 1.2 Section 2, real requests

Source: the run ledger (sessions write it), and the daemon's journals (GGG's answers, recorded by our code).

| Definition | Sends |
| --- | ---: |
| Ledger and journals, each once (the page) | 7,556 |
| Ledger alone | 6,936 |
| Journals alone | 6,399 |
| The page's, less tonight, his own use (C189) | 7,154 |
| Ledger, GET only | 6,719 |

(`F/ledger.base.txt`, `F/journals.base.txt`; the fourth is 7,556 less 402.) "Last night" is 402, 400 or 395, as the login's two sends and the HEADs count or not.

- **The zeros rest partly on words.** About 1,157 sends have no journal on this machine, all 550 of 12-12 and 12-13 among them. The six 404s are known from the ledger alone.
- **A 429 that would not show.** I gave `journals.py` three false journals with one 429 each. It counted one kind and missed two: a folder whose name begins `mock`, and a file not named exactly `sends.jsonl`. The counts reader also names a real journal under `~/.local/state` that no script reads.
- The "bad answers" total was merged by hand, as that reader says.

**Keeps it straight.** Print the sends with no journal beside the zero: "0 in 6,399 journalled; 1,157 more on the ledger's word". The sentence under the numbers (after a 429 or a block, only the mock) is the most useful line in the section and needs no count.

### 1.3 Section 3, release

Source: GitHub and git. The best section.

- **Bend:** any tag resets 62 days to 0 with nothing better for a player.
- **Commits since the tag** measures committing. 4,037 in all; 1,293 touch `crates/*/src`. It is 4,047 now. Drop it.
- **Downloads** went from 29 to 30 while the studies ran (`F/releases.base.txt`: Linux x86_64 10 to 11). I cannot tell who fetched it; the counts reader says a department of tonight holds copies.
- **Outside openers: 0** is sound, unless a session files for someone under the owner's login.

### 1.4 Section 4, gaps

Source: a reader's judgment over 133 rows, then the lead's ranking.

- **Not accepted, by the report's own column:** both halves of "Everyone new, first search" (W23 and C11, "nobody: filed"), and half of the PoE2 row (P5, "nobody: noted").
- **macOS:** the README says an archive fetched with `curl` runs, and a browser download is refused. The page says "the downloaded archive".
- **W1 "met so far by: you, 12-22"** leaves out the seat that met it on 11-08, before it was accepted. That is the more telling fact.
- **Other fair orders, same table** (`python3 -I F/s/gaps_rank.py`):

| Rule | Rows it gives | Shared with the page's nine gaps (I1, W1, P1, P5, W3, W23, C11, R1, R9) |
| --- | --- | --- |
| Met by the owner himself | W1, W7, W13, W31, W32, W33, R1, T3, G2 | 2 |
| Accepted, still there, met daily or by everyone | W4, W6, W7, W12, W21, W22, W29, R4 | **0** |
| Accepted, never looked at again, met by someone on record | W11, P3, R2, C17, C23, C26, C28 | 0 |

The page reads as "a new player's first hour". Under the second rule it reads as "the window forgets everything each time". Both are true. **Nothing will keep a ranking straight:** name the rule in the heading and the judge beside it.

### 1.5 Sections 5, 6 and 8, the judged lists

- **5.** The tally (81; 24, 14, 7, 14, 13, 6, 3) moves with the splitting; its reader says "read the shape and not the last digit". The promises themselves do not move so easily, since each names a commit. Bend: delete the promise from the skill, and "0 of 8" leaves the page.
- **6.** "Fired" moved by a third in one night: the readers' 33 became 20, 9 and 4 under one challenger. The clean sample of 12 allows up to about 15 misses among the 74 called "not fired" (that challenger's figure). Bend: relabel, reword or close. "Reports from outside: 0" is GitHub's own.
- **8.** Its reader says four rulings change pile on one reader's judgment. Bend: cite the ruling once in a commit, or run `acq store backup` once in a mock.
- **Worsening not shown:** a promise nobody writes down, a wait nobody files, a check that refuses only what is harmless.

**Keeps it straight:** drop the tallies, keep the named items with their commits. An item can be checked in a minute; a total cannot.

### 1.6 Section 7, the ratios

Source: scripts over the tree. `python3 -I F/s/sizes_var.py <commit>`:

| | As printed, `926c75fcf` | After `acq web` left, `0d7e80e3c` | Another fair class, `926c75fcf` |
| --- | ---: | ---: | ---: |
| Product lines | 141,333 | 128,748 | 99,955 without comments and blanks |
| Rulings, each 1,000 lines | 1.28 | 1.39 | 1.81 over code alone |
| Entry file and rulings, bytes a line | 1.41 | 1.53 | 2.00 over code alone |
| Checks and breakers, bytes a line | 3.19 | 3.50 | 4.51 over code alone; 1.57 for the checks without the breakers |
| Test lines a line | 1.53 | 1.54 | 1.41 for Rust test files; 2.17 over code alone |

- **29% of "product lines" are comments and blanks** (41,378). A longer doc comment improves all four figures.
- **The direction is wrong.** Deleting 12,585 product lines made each worse; adding a surface nobody uses makes each better.
- **"3 out" misses a way out.** The removal deleted C139 and C191 with no "Retired" line. `flow.py` now prints "retired 3, vanished 2".
- **"81 steps, 56 with product"** (82 now): 51 with more than 50 product lines touched; 62 when an issue split in parts counts once (`daemon-NNN` style ids folded).
- **Worsening not shown:** a rule made vaguer, a test that no longer tests.

No honest form as a ratio. If kept, print raw bytes and lines at the last page and at this one, and no quotient.

### 1.7 Which lines go, and which are missing

**Off the page:** the four ratios; the 76 words; commits since the tag; the tallies of 5, 6 and 8.

**Missing, from outside the sessions:**

- **CI on `main`, from GitHub.** Since 12-09: Gate (Linux) 10 red and 103 green; Gate (Windows) 5 and 113; Weekly 1 and 2; cancelled runs left out. `gh run list --branch main --limit 1000 --created '>=2026-12-09' --json workflowName,conclusion`. It holds the last attempt only, so a re-run hides a red.
- **People on the C++ app:** one outsider reported twice since 10-22 (the first challenger's count, not re-derived). It is the nearest thing to a user's voice.
- **Whether a driver has verified a live run since the send path last changed:** yes or no. It is in section 5 and belongs in 2.

The study asked for about ten lines. The draft is 1,111 words.

### 1.8 Guards, counted

Three habits at the writing of the page. **No new rule, check or test.**

1. **The page names the commit of its scripts, and prints `git log --oneline <last page's commit>.. -- <the scripts>`.** Where a script changed, both figures are printed, the old one from the old script. Cost: one line and a second run, minutes a page; nothing for other sessions. It makes a changed definition visible; it does not stop one.
2. **The page and that diff go to the outside model of the cold-review procedure**, asked one thing: which figure moved without its subject moving. Cost: one review a page. Without it, guard 1 is read by nobody.
3. **The owner's own hand for line 1**, at each release.

Not worth it: a gate check on the scripts (every session pays for a page written now and then); a CI job that makes the page (sessions edit the workflow too, and the journals are not there).

---

## Part 2. The claims

### Claim 1, little that is new: **stands, weaker**

- The arithmetic holds (64 + 62 + 52 = 178; 20 + 9 + 4 = 33; ten items of news).
- "None is something a player would feel that was not already in front of the owner" is too strong. **#290** (after a block the end report tells a player the wrong thing) and **#367** (words of a refusal no test reads) are met by players, and I found neither put to him. **#431** he split as "later" on 12-02.
- "Little new" is what was found. The sample behind it allows up to about 15 misses.

*Reword:* "Ten items of news. Seven or so are bookkeeping; #290, #367 and #431 are small faults a player could meet."

### Claim 2, a look has no consequence: **falls**

- **"Moved nothing onto the road" is false.** The look of 12-15 did so the same day. `64eb15952`: "At the head, three issues that were on no road and wait on nothing", namely #571, #446 and #559. #571 was filed by that look: the weekly run that pins invariant 3 had failed two weeks running, 22 mutants missed. It closed within six hours; all three were closed by 12-16.
- **The same look** led to `5fc9a20b8`: five answers of the owner's "after the triage of every open issue", which put #574, #575 and #287 on the road (all closed since) and set the end of `acq web`. It also closed 12 issues.
- **The look of 12-12** put #479 first (`aba6325c1`, closed 12-16), took #475 off, and drew the answer that put #202 and #95 on (`36c83d274`, both closed).
- **On 12-22** `329add120` put four small faults on the road. Its message does not name the triage, so I do not count it.
- **The promises report says the same.** Of its 38 looks made, 26 are marked "yes" under "Changed anything?" (17 of 24 kept, 9 of 14 sometimes; counted from its table).
- **The guard:** the rule was kept, true, but with reasons and figures (`ccc9afa54`), and its first reading filed #442. One case.

*What survives:* "A look that ends in a question to the owner, or in an edit of the road, has had consequences within days. A look that ends in a corrected issue text has not." The second half is my reading.

### Claim 3, what the wait names decides: **stands, weaker**

| Part | Against it |
| --- | --- |
| A number is noticed | #302 named #299 and #301, closed 12-02; first said on it in the sweep of 12-12. #182 and #285 name #575, closed 12-16; nothing on either said the wait had ended until tonight. #588 names #580, whose close does not mention it (first challenger); it reached the road that evening in a commit that calls it a fault that waits on nothing |
| A kind of work is not | #290 **was** noticed: a comment on #559 said it "rides with this step", then the brief put it out of scope. #33 ("the next site sitting") was asked at the sittings of 11-17, 11-24 and 12-02. #465 (the next live run) closed the day of that run. #573 ("a sighting") was noted within a day, both times |
| A "Not doing" line is never recorded | **Falls.** "A login page in the desktop window: not until the window connects to a daemon" fired, was built (#581), and left the file (`0e22e37e7`, 12-22). "A login driven from a page: not until a user asks" was replaced the day he asked (`2821b3760`). "Deleting `roadmap/reviews/`" left with #539 (`58d2b885a`). `python3 -I F/s/notdoing_gone.py 2026-10-21` lists 12 lines that left |

**Why "4 of 4" looked true:** the readers read the lines still in the file. A line whose end was noticed is no longer there. The same bias touches claim 5: 61 issues wearing an event label were closed as done since 11-15, and no reader's set could hold them.

*Reword:* "What goes unnoticed is 'the next step that touches X' (#367, #431, #414, and #290 in the end). Sittings and live runs are noticed, because someone prepares them from a list."

### Claim 4, a user's report cannot happen yet: **stands, weaker**

- 27 can be rebuilt as 12 issues and about 15 lines. `daemon:53` also names the owner reopening it, so "only that" is 26 by my sort.
- "Nobody outside has ever opened an issue": stands (617 of 617 by his login, `F/releases.base.txt`).
- **"Cannot" is wrong; "has not" is right.** A release is out, the README invites reports, and an outsider reported twice on the C++ app since October. He is a user too: #635 came from his own use.
- "Nothing joins their report": almost. The bug form puts `trigger:user` on it, the label the waiting issues carry, so one list shows both. Nobody is told to look.

### Claim 5, a wait that ends gives its item nothing: **stands, weaker**

**The first sentence falls.** #510 (a red gate, 12-09) was filed, built and closed in 41 minutes, and the issue holds no word of his. #465 closed the day of its live run, but a live run then took his go-ahead, so I do not count it. Among issues open a week or more, 24 were closed as done since 12-09.

**The figures:** 49 wait on nothing; **42** of those are off the road. The 38 is of the 44 that stand whole, and 8 of the 38 were opened on 12-22 or 12-23. "About 80 closed steps later" is **62** since his answers.

**The six:**

| Issue | Chosen on 12-12? | Unbuilt? | A recorded reason for the delay |
| --- | --- | --- | --- |
| #30 | yes, he accepted the design | yes | shares code with #424 and #431: an order, not a wait |
| #324 | yes, where it goes | yes | the order of the text's sections is to be recorded first |
| #518 | yes, by accepting a reading | yes | a registry sentence before the code |
| #519 | yes, "to the store" | yes | an entry in `decisions/store.md` before the code |
| #521 | yes, "constant" | yes | none |
| **#463** | **no**: "now" meant the counts, taken 12-13. The three items left follow his word of **12-13** on what matters | in part | none |

None of the reasons is a wait on anybody, so "unbuilt with no real reason" stands for five.

**The better evidence for the claim's last sentence.** Of his answers recorded that evening, five more chose work: #202, #287, #368, #473 and #539. All five are built, and all five had a place on the road. The five above never had one while they waited (`git log -G'#30\b' -- roadmap/README.md` and the like; #324 left it on 11-27). Ten cases, five and five. Four of the first five were on the road before he answered, so it shows the place mattering, not the answer.

*Reword:* "What he chose and what had a place in the order was built. What he chose and had no place was not: five fixes, ten days, 62 closed steps."

### Claim 6, the habit

**(a) The counted lines at each approval: stands, weaker.** Minutes and no agents, true. After Part 1 few counted lines are worth it: sends and bad answers, days since a release, outsiders, CI.

**(b) The waits that carry the event's label, at the event: falls.** Replayed on the 29 the first challenger left standing:

| What fired it | Items | Would (b) have caught it then? |
| --- | --- | --- |
| A step's work or close | #290, #367, #431, #366, #588, #503, #302, #13, #100, #25, #182, #285, pricing:28, C99, frontends:42, :46, :51 | no: a step's close is not among (b)'s events |
| The owner's word or act | #518, #519, #521, #324, #142, #143, #582, pricing:27 | no: nor is his word. #582 fired by a sitting, but wears `trigger:step` |
| A study, a CI run, a saved review | #635, #573, process:41 | no |
| A live run | plans:20 | the event is on the list; a "Not doing" line has no label |

**0 of 29.** At his sitting of 12-22, a look at `trigger:gui` would have shown #302, #13, #324, #142 and #285, most of them days after they fired. He spoke of #302 without it, and a session asked him about #13 without it.

**What (b) costs:** the issue bodies alone are 29 KB for `trigger:live` (10), 66 KB for `trigger:user` (33), 19 KB for `trigger:gui` (6). The ledger took ten rows in the fourteen days to 12-23, so 290 KB of reading if done by row, for nothing on this record. The event reader found the label does not name the wait on 11 of its 27.

**(c) What he chose and is not built, oldest first: stands, weaker.** It is the one part the record supports. But no label marks "chosen": the list came from reading comments, and the first attempt was wrong on one of six. Cost: one reading now, one line a page after.

**A simpler habit the record supports better.** When his answer is written on an issue, the same edit gives it a place on the road, or tells him it has none. It adds no reading and no scan, and it would have met all five. It is one more sentence for sessions to follow, so count it as one.

**Or no habit?** For scanning parked items, yes: ten readers and a challenger gave ten items of news, and none needed him. The looks that paid (12-12 and 12-15) ended in questions put to him. The evidence best supports: no standing scan; ask him tonight's one question, a place for the five or a plain "not now"; and look again when he asks.

---

## Not checked

- Whether the wall in the window would really be fixed by a button. Mine was a fake that added a league to the list.
- The readers' verdicts, beyond the issues named here. The 61 closed issues were counted, not read, so I do not say how many had his word.
- "No record that he was told" of #290, #367 or the five: I searched issues and commits, not transcripts.
- The C++ app's reports, the 181 mutants, the seats' gaps and the 306 commits: taken from the reports.
- CI runs before 12-09, and earlier attempts of a re-run.
- `sizes_var.py` uses the study's classes and splits comments by a leading `//`, so block comments count as code.
- `F/s/walk*.sh` were run with the kept programs of `1149a1881`, not with `0d7e80e3c`.

## A pattern, mine

The page's faults and the claims' faults are one: **each reads what is still there.** A ratio over what stands punishes a removal, and a scan of open items cannot see the ones that were noticed and left. The outside sources (GitHub's authors, tags and runs; the journals' status codes) do not have that fault.
