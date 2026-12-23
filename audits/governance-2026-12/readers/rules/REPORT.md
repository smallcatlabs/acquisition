# The lives of the rules, 2026-08-16 to 2026-12-22

## 1. Summary

Measured from git over the 804 first-parent commits that touched a rule file.

1. **Rulings leave in reforms, not in ordinary work.** 238 rulings were entered; 57 ended. 52 of those ended on 2026-11-26 and 27, in steps run at the owner's word. Of the other five, three were replaced by newer rulings and two (C214, the two-commit road; the first C187, a main account) ended on the day they were born. The route to retire a ruling because a test holds it has stood open since 11-27 and has not been used since. 181 are live and 149 of them name a holder.
2. **What a reform removes comes back in about twelve days or less.** `decisions/*.md` went 107,301 to 69,831 bytes on 2026-10-20 and was past 107 KB on 11-01. It went 144,625 to 127,376 by 11-27 and was past that on 12-07. It is 174,798 now, the largest it has been, with fewer live rulings (181) than at the 11-22 peak (195).
3. **Retiring moved text; it did not remove it.** The nine wave commits took a net 20 KB out of the registry and added a net 40 KB of Rust comments and 3 KB in tools.
4. **One rule about rules bound: a byte limit that failed a check.** While an entry over 800 bytes failed the gate, no week ended with one. The first week after it became a note ended with 15. Now it is 71 of 181.
5. **Growth is by amendment as well as entry.** Of 396 ordinary amendments, 280 lengthened the entry; the net is +28 KB.
6. **Few rulings came from faults.** By my labels 128 of 238 came from design work, 45 from audits, 17 from live incidents, 11 from reviews, 6 from a build or test fault. I judge 8 to 15% of these labels wrong. The owner's word stands behind 190.
7. **"Not doing" lines leave because the thing gets done or wanted.** 73 born, 9 gone, none because it stopped mattering. One stood 41 days after its thing was built.
8. **The unheld rules are mostly process.** 32 live rulings say "nothing yet"; 17 are about how work is run. They include the ones commit messages name most.
9. **Three collections emptied by three routes.** Parked items: 146 born, 0 left, because they became issues. Principles: 17 to 3, by being folded. The review checklist: 77 born, 2 gone, closed to new rows and kept whole.

**My reading (inferred):** the project can remove rules, cheaply, when someone makes removal the work. Nothing in ordinary work triggers it, and a rule that asks sessions to retire things has never done so.

## 2. Findings

Scripts and tables are in this folder. `rules.tsv` has one row per rule, `events.tsv` one per change, `weeks.tsv` one per week end. To rebuild: `RULES_PICKLE=<scratch>/rules.pkl python3 -I rules.py <this folder>`, then the script named in each finding. Rulings are matched by id, invariants by number, and everything else by text similarity, so **counts for rulings are firm and counts for parks, checklist rows and principles may be a few out**. Weeks use the committer date, because 138 commits were rebased and carry an older author date.

### Q1, Q2. Population (`rules.tsv`, `weeks.tsv`, `lives.txt`)

| Kind | Born | Live | How the rest went |
| --- | --- | --- | --- |
| Ruling (C-id) | 238 (237 ids) | 181 | 56 retired to a line, 1 deleted |
| "Not doing" line | 73 | 64 | 9 deleted |
| Review checklist row | 77 | 75 | 2 deleted |
| Parked item | 146 | 0 | 104 in one commit, `c54111125`, 2026-10-20 |
| Principle | 17 | 3 | folded or deleted |
| Hard rule | 9 | 7 | |
| Invariant | 5 | 5 | none has ever left; median 151 to 457 bytes |
| Decision bullet before the registry | 61 | 0 | 48 got C-ids on 2026-09-02, 13 dropped |

| Week end | 09-06 | 10-11 | 10-25 | 11-08 | 11-22 | 11-29 | 12-06 | 12-20 | 12-22 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Live rulings | 81 | 110 | 145 | 168 | 195 | 157 | 161 | 178 | 181 |
| "Not doing" | – | – | 21 | 38 | 48 | 48 | 57 | 60 | 64 |

- Births ran at 26 and 16 in the two weeks after the October reset, and at 14, 5, 15, 5 and 3 in the last five week ends (the last is two days).
- A retired ruling lived a median 71 days. A live one is a median 61 days old. Age did not decide who went.
- A ruling is amended 2.3 times on average, mass rewrites included. 77 of 238 were never amended. The most amended are C3 (10), C1 (8, the crate edges) and C121 (8).
- Amendments outside the mass rewrites, net bytes: +8,144 (10-21 to 11-08), +2,001 (to 11-25), +1,014 (to 11-29, the shedding days), +14,242 (11-30 to 12-22). **The largest growth by amendment came after the reform that shed clauses.**

### Q3. What bore them (`origins.py`, `origins.tsv`)

I labelled all 238 from the birth commit's message and the issues it names. "Event" is what prompted the ruling; "word" is whose decision it was.

| Event | All | to 09-30 | Oct | Nov | Dec |
| --- | --- | --- | --- | --- | --- |
| Design work | 128 | 84 | 17 | 12 | 15 |
| Audit or reform | 45 | 4 | 18 | 23 | 0 |
| Live incident or run | 17 | 7 | 3 | 5 | 2 |
| Review finding | 11 | 3 | 3 | 1 | 4 |
| Blind-agent seat | 11 | 0 | 7 | 4 | 0 |
| Owner, unprompted | 11 | 1 | 1 | 3 | 6 |
| Session's choice | 9 | 7 | 1 | 0 | 1 |
| Build or test fault | 6 | 2 | 1 | 3 | 0 |

Word: owner 190, unstated 32 (all before October), session 16.

*Error check.* I re-read 40 random ids of C64 to C237 (seed 20261222). Three event labels were wrong (C122, C184, C195) and about three were arguable: 8 to 15%. No word label changed. "Owner's word" often means approving a session's draft; the record cannot separate that from an order.

**Audits and reforms were the second source of rulings overall, and the first in October (18 of 51) and November (23 of 51).**

### Q4. What ended them, and what followed (`rules.tsv`, `daily-bytes.txt`)

- **The wave: 52 of 56 retirements, nine commits, two days.** The owner on #337: "yes, let's build a way to retire rulings. Let's first retire the seven machine-held ones." Steps #337, #340, #343 and #345 followed, guided by a census. The first reform (parks, 2026-10-20) was also a programme of its own.
- **The four since** were supersessions: C214 on 12-06, C19 and C21 on 12-10 (by C219/C220 and by C222), C20 on 12-11 (by C223).
- **After each wave:**

| Wave | Before | After | Back at the old size |
| --- | --- | --- | --- |
| 2026-10-20 | 107,301 (10-19) | 69,831 (10-20) | 11-01, 12 days |
| 2026-11-26/27 | 144,625 (11-25) | 127,376 (11-27) | 12-07, 10 days |

After November the count of rulings did not recover but the bytes did. The regrowth was longer entries, new entries and "Not doing" lines.

### Q5. Where retired text went (`moved.py`)

| Commits | Registry | Rust comments | Tools and hooks |
| --- | --- | --- | --- |
| Nine wave commits | −35,078 / +14,829 | −12,511 / +52,828 | −3,184 / +6,043 |
| Seven shedding commits (#347, #349, #350) | −15,165 / +13,517 | none in the same commits | none |

So the wave made the tree about 23 KB larger. This is partly by design: the retired form asks for the reason to be written at the holder. `audits/governance-2026-12` measured 1.9 bytes into comments per byte out; I get 2.0 net. We agree.

The October reforms differ. `c54111125` turned parks into 48 issues and 20 "Not doing" lines (−37,555 / +6,518 in the park file), so text left the tree. Of those 48 issues, 30 are closed and 18 open today.

### Q6. "Pinned: nothing yet" (`pins.py`, `pins.tsv`)

Unpinned at each week end since the field was required (from 10-25): 21, 24, 24, 29, 34, 34, 32, 33, 33, 32.

114 rulings ever said it. 81 later named a holder, **56 of them the same day**. 32 still say it. One (C214) retired unpinned. So a ruling gets its holder at once or, mostly, not at all: the median wait is 0 days, the 90th percentile 21.

Still unpinned: process 17; cross-cutting 5 (C79, C110, C120, C153, C154); pricing 3 (C71, C73, C75); network 2; frontends 2; store, ci and search 1 each. A verdict on each non-process one was given on 2026-11-10 (`74a50aac9`): nine cannot be held, six should be. Of the six issues opened, four are still open: #251, #252, #253 and #254. One of the four concerns never posting to the forum (C120).

### Q7. "Not doing" lines (`rules.tsv`, kind `notdoing`)

73 born (20 from parks, 53 since), 9 gone:

| Line | Left | Why |
| --- | --- | --- |
| Priority levels | 11-27 | its trigger was found already met |
| User-authored weighted sums | 12-07 | built (C215) |
| Virtualising the request timeout | 11-01 | reversed after one day |
| A classification field in `Outcome` | 12-15 | built 11-04; line stale 41 days |
| Admission loop as a machine | 12-12 | the thing it described was gone |
| Login from a page, then a desktop login page | 12-12, 12-22 | wanted, then built |
| Sending with no daemon | 12-05 | reopened by the owner, declined again in new words the same day |
| Deleting old reviews and briefs | 12-22 | done, #539 |

- Nothing checks a line against the code.
- 21 of the 64 live lines carry a date, though registry entries may not hold history. This is where history now collects.

### Q8. Cost (`costs.py`; run it with plain `python3`, it imports `moved.py`)

*Additions:* all 70 rulings born alone in their commit since 2026-10-21. Median 180 words of message, 868 bytes of registry patch, 2,274 bytes of whole patch, and 2 further commits to the entry within 14 days. 90th percentile: 445 words, 10,865 bytes, 4 commits.

*Departures:* all commits naming the four retiring steps.

| Step | Retired | Commits | Words | Patch bytes | Saved reviews |
| --- | --- | --- | --- | --- | --- |
| #337 | 7 | 7 | 2,194 | 477,825 (455,562 is the census) | 2 |
| #340 | 10 | 10 | 2,566 | 56,875 | 1 |
| #343 | 15 | 16 | 3,944 | 73,466 | 1 |
| #345 | 20 | 19 | 5,239 | 85,170 | 1 |

That is about one commit and 270 words per departure, against 180 words per addition. A departure's patch was about 4.6 KB without the census, twice an addition's. **Removing in batches is not much dearer than adding.** The shedding that followed was: 21 commits and 7,482 words for a net 1.6 KB. Neither figure includes reading time or tokens.

### Q9. Rules about rules (`meta.py`, `meta.tsv`)

| Date | Rule | Did measured behaviour change? |
| --- | --- | --- |
| 08-16 | The record is append-only | Reversed the same day |
| 09-02 | A registry; an entry at most 800 bytes; ids never reused | **Yes** for bytes: 0 over at every week end to 10-25. An id was reused once (C187, 11-11/12) |
| 09-02 | Cap on cross-cutting rulings | It binds the count, by being raised: 15 to 16 (10-21), 18 (10-29). At the cap ever since; the list grew 7,325 to 8,212 bytes from 11-09 to 12-22 |
| 09-07 | P6, retire what is proven | No. No ruling was retired for 80 days |
| 10-20 | One *Why*, one *Pinned*, no history | **Yes** on that day, 119 entries rewritten; before it 72 had no pin field |
| 10-26 | Budgets only warn | **Yes, the wrong way**: entries over 800 went 0, 15, 25, 30, 35, 37, 48, 59, 63, 71 |
| 10-29 | A retirement line in the commit (C154) | Yes for tests: 833 such lines since. For rulings 58, nearly all in the wave |
| 11-09 | Structure before a rule (C182); shape limits | Not visible. Births per 100 commits were falling before it. The shape baseline shrank 47 to 28, mostly through the wave |
| 11-26 | The checklist takes no new row | **Yes**: 0 since. Nothing left either |
| 11-26 | A ruling can retire | Yes for two days, then not |
| 12-06 | A session owns the governance (C170) | `process.md` went 15,562 to 17,672 bytes; C214 was removed the day it was made |

**What worked was a check that fails, a closed door, or a dated piece of work.** What did not was a sentence asking later sessions to use judgment.

### Against the earlier looks

- **`audits/retire-2026-11`** (31 can go, 17 after small work, 145 stay): 45 of the 48 went, which my table confirms. It held that newer entries could almost never go. I measure something next to that: none has gone since by that route. It advised against another shedding pass, and the cost above supports it.
- **`audits/governance-2026-12`**: "grown back nine days later". I agree, within a day or so by the level chosen. It says only a failing limit or a deletion step ever moved bytes; I agree for the registry, with one addition: a closed door stopped the checklist. It found 152 of 162 rulings named in a commit in 30 days. My measure is narrower: 33 of 181 have not been named since 11-28 (`uses.tsv`). Being named is not being used, as it says itself.
- **`audits/governance-2026-11`** counted 120 entries, then 169, 25 over 800 and "none ever retired". My figures match.
- **`audits/prose-2026-12`** found that text earns its place where skipping it is silent. The unpinned process rulings are that case, so "unpinned" should not be read as "useless".

## 3. What surprised me

- The registry is at its largest 16 days after a session was given ownership of the governance and adopted "removal first" as a stance.
- An id was reused within a day under a rule that ids never are. No check caught it, and `bothy.py` cannot see it.
- A stray sentence from one "Not doing" line sat inside its neighbour from 11-01 to 12-12 (`e812a0d7f` to `4aba4a2d9`). Many sessions read past it.
- So few rulings came from build faults (6). The registry is mostly a design record, though it is written as law.
- Not one invariant has left or been split. They tripled in length by gaining *Pinned* lists.

## 4. What this lens cannot see

- **Whether a rule was obeyed, or prevented anything.** I count text, not behaviour. A rule that works perfectly leaves no trace here.
- **Reading cost.** No transcripts were opened.
- **Rules that never got written**, and drafts cut before a commit.
- **Cause.** Effects in Q9 are before-and-after on one project with many changes at once. Only the 800-byte limit has a clean on and off, and it went off among other October changes.
- **The owner's unrecorded words.** 32 births do not say who decided.
- **Rules in skills, briefs, tool headers and private memory** were sized, not followed one by one. Skills went from 61 KB (10-18) to 105 KB (12-22), so part of the growth is outside my table.

## 5. Cases to test a proposal against

**By my evidence should have gone, and did not**

1. **C73, the legacy price import** (born 2026-09-03 `889c941dc`). Unbuilt, unpinned, amended 7 times, and declined by a "Not doing" line in the same file. Two entries for one thing not being done. Would the proposal notice?
2. **C181, a milestone's date is advisory** (2026-11-09 `8bd924bb6`). Never amended, cited by no code and no ruling, named in two commits ever, both edits to the registry. Counter-argument: it is the owner's stance and costs 267 bytes.
3. **C63, two character listings print the full id** (2026-09-02 `56bec9546`). One output detail, held by nothing. The test that would let it go is #251, open.
4. **The `Outcome` classification line** (born 10-31 `c808b9096`; built 11-04 `f9254373c`; removed 12-15 `df5522b6d`). It did go, 41 days late. The test: what tells a declined-things list that a thing was done?
5. **C191, `acq web` stays the surface it is** (2026-11-19 `f7e1e10d1`). The pages are to be removed (#582), and the separate desktop app it asks for exists as C202. Due to go with #582: does the proposal take it then, without being asked?

**Left**

1. **C214, a close writes the road and a second commit prunes it** (born `2d33d3b8a`, gone `c38e66e27`, both 2026-12-06). It left when its cause, the road's byte cap, was removed. The cleanest departure on record.
2. **C5, the job queue is a priority queue** (2026-09-02 to 2026-11-27, `c40c4569d`). Its reason is now a comment beside the test in `dispatch.rs`. The model of a good retirement.
3. **C21, replaced by C222** (12-10 `b1ecb54ad`). Ordinary supersession, which works without any programme.
4. **The first C187, a main account** (`02b834660` to `69602ff14`, both 2026-11-11). The owner reversed it the same day, and with it the account variable, which the commit quotes him calling "a hidden state that will be easy for people with multiple accounts to mix up". What survived is a "Not doing" line.

**Look dead, and carry weight**

1. **C120, Acquisition never posts to the forum.** Unpinned, cited in one code file, named in one commit since 11-28. That commit (`27fbdadfe`) had to reason from it to decide the daemon may return GGG's anonymous session cookie (C205). "Uncited" or "unpinned" would drop it.
2. **C110, the licence and the C++ boundary** (2026-10-11). No code cites it, nothing holds it, and it is named once since 11-28. A breach would be silent and hard to undo.
3. **C163, every time has its words beside it.** Retired 2026-11-27 (`6e839064d`), yet its id stands in 76 places in the code. Purging retired lines would break those pointers.
4. **C30, a refused body is evidence, never a fact.** No code file cites it and no commit has named it since 11-28, but it says what the store may believe and two rulings lean on it.

## 6. What I would do (mine, optional)

- **Attach removal to an event that already happens.** When a step builds, replaces or deletes a thing, its close lists the entries that name that thing and says what became of each. That catches cases 1, 4 and 5; nothing I measured suggests a general request to prune would.
- **Hold the registry's total by a check that fails, or stop measuring it.** A note did nothing. The earlier looks show the price of a cap: writers fit the words to it. I would cap the count of live entries per area, not bytes, and expect pressure to raise it.
- **Do not run another shedding pass**, and do not use citations to pick what goes; cases C120 and C110 fail that test.
- **Sort the 17 unpinned process rulings by one question**: is skipping it silent and costly? Keep those that are, and let the rest go to git.
