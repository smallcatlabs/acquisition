# Late discoveries: what was found late, by which loop, and why

Reader "late". Read at `040270a10`, 2026-12-22. Dates are the commits'
own; GitHub's times are UTC, so an issue comment dated 12-23 was written
the evening of 12-22. **Measured** means a command or a commit is named
beside it. **Inferred** marks my reading.

## 1. Summary

1. **The desktop window's surprise was a late decision, not a late
   detection.** On 2026-12-22 the owner, at an empty computer, "wasn't
   able to figure out if I needed to run a command line" (#302). That a
   new account needs a terminal to set its sync policy was already
   written down at least six times, first on 2026-11-08 (#189). The
   owner accepted it as a price on 2026-12-16 (#576). All four Codex
   reviews of Sign in, on the day of the sitting, listed it under "Cases
   the brief accepts".
2. **What was new that evening was the starting state.** Every earlier
   human look and both window seats used a copy of the owner's full
   collection or the store itself. I found no earlier human or seat look
   at the window from an empty world.
3. **An accepted gap has no route back.** The review prompt says an
   accepted case "is no finding", a close lists it as "known and left",
   and the road carries only issues placed on it. #302 was never on the
   current road. Several texts told the truth; none reopened the choice.
4. **The loops that use the product stopped while building went on.** The
   last seat at any product surface was 2026-12-01. The seat skill asks
   for one after each window step, and #580's close promised one. Four
   refresh and sign-in steps closed without it. Nothing refuses a close
   for a missing seat.
5. **Each loop finds its own kind of fault.** Reviews and tests find
   faults in the change. Seats find words, dead ends and missing ways
   on. Only real use found a browser refusing every form, 90 bad answers
   in a row, or 9.2 million leftover files. Only cross-cutting reads
   found that no verb made the backup a ruling promised.
6. **Nobody outside has reported anything.** All 604 issues carry the
   owner's login. `trigger:user` is a forecast.
7. **Some lateness is nobody's fault:** GGG's undocumented answers, a
   new league's items, a laptop asleep.
8. **Next candidates:** signing in against GGG's real page from the
   window; the changed rate limiter against GGG; backup and restore by a
   person; upgrading from alpha.1; the signed macOS desktop program; a
   refresh of hours watched from the window.

My suggestion: a step whose surface a person meets closes with one look
from an empty world, and an accepted gap that stops a new person carries
an open issue on the road.

## 2. Findings

### 2.1 The desktop window's timeline

| Date | What happened | Who looked, at what | Record |
| --- | --- | --- | --- |
| 2026-09-02 | Web rendering over loopback ruled (C16) | nobody yet | `56bec9546` |
| 2026-10-25 | `acq web` built, sat at the same day | owner, own store: 11 stops | `fba1b03ee`, `eef9e3f05` |
| 2026-11-08 | Blind seat at the pages | agent; one fresh account beside the collection | #189 |
| 2026-11-19 | Pages ruled a bootstrap; the desktop is separate (C191) | owner, after using them | `f7e1e10d1` |
| 2026-11-27 | Prototype | owner, copy of own stash, 2 min 18 s: "shockingly good" | `audits/desktop-2026-11/spike/` |
| 2026-11-28 to 12-01 | Read-only window built, 12 steps from G1 to the slip step | tests, cold reviews | `window.txt` |
| 2026-11-29 | **First human use of the built window** | owner, own store, "for about a minute": "I'm impressed" | `5e3e58958` |
| 2026-11-30 | Column layout broke when a search adds no value column | owner; every test had a value column | #419, `449e1264c` |
| 2026-12-01 | Two blind seats, 18 faults each | agent, copy of a 44,000-item collection, no daemon | `audits/desktop-2026-11/seat/` |
| 2026-12-07 | A login alone left the window refused; fixed in hours with a sentence naming a terminal command | a builder, by reading | #480, `14fd32393` |
| 2026-12-16 | Refresh and sign-in designed; Update built | owner on paper | #575, #576, `cc7541aba` |
| 2026-12-22, by 08:26 | List follows the store; outside refreshes shown; Sign in | tests, cold reviews | `275687d96`, `ccc0e7310`, `805db258b` |
| 2026-12-22, evening | **First led sitting on an empty world** | owner, mock world | #582, #302 |

Size (measured, `window.py`, the three window crates): 129 commits and
31 closes of window work from 2026-11-28 to 12-22; 62 tests in the
desktop crate, 72 in the window crate, 3 in the loopback crate; 68 saved
reviews with window-like names. The name match is loose.

**The brief's premise needs narrowing.** The owner had used the window on
11-29 and 11-30. The sitting was the first of the refresh and sign-in
work, and the first from nothing.

**Was what the owner saw visible earlier?** Yes, on both main points.

*A new person needs the terminal:*

| Date | Who said it | What became of it |
| --- | --- | --- |
| 2026-11-08 | blind page seat: "A player who starts a new league would be stuck on day one" (#189) | fixed for the pages; the policy write was split off |
| 2026-11-21 | the owner, ruling that the sync policy should become a page (#302) | open, `trigger:gui` |
| 2026-12-07 | the builder of #410 (#480: "Every new user of the window") | a paragraph with a command; a test pins the paragraph |
| 2026-12-16 | the design: "a person with no policy meets the terminal once" (#576) | the owner: "yes, let's do this" |
| 2026-12-16 | #585's comment and #589 (sentences naming commands) | two sentences fixed; #589 open |
| 2026-12-22 | four cold reviews of #581, then its close | "accepted"; "known and left" |

*The text is "probably only comprehensible to you and me":* the first
window seat listed about 18 phrases it did not understand, and #426 (no
help at the query box) has been open since 12-01. The owner had said
much the same of the pages on 11-07 (#182).

So the loops saw it. What they could not supply was its weight. "The
policy is set at a terminal" reads as a scope line; sitting there and
not knowing whether to open a terminal reads as a stop. *(Inferred.)*

### 2.2 Other late discoveries

| What | Built | Found | By | Passed over by |
| --- | --- | --- | --- | --- |
| No `acq web` form could post from a real browser (`c1ec14112`) | 10-25 08:52 | 10-25 12:47 | owner's first sitting | listener tests, which sent the header themselves |
| Browser opener has no Windows command (#408) | 08-16; shipped in alpha.1, 10-22 | 11-29 | a cold review of a brief | the Windows first start, 10-15, recorded as a pass with "no surprises" |
| 90 answers of 400 in a row, all sent (#288) | Aug | 11-18 | owner's full refresh of Standard | tests; smaller live runs |
| No verb makes the backup C35 promises; two refusals tell a person to delete their history (#329, #330) | early Sept (`04b065346`, 08-31) | 11-26 | the meta review's "absent users" reader | every review of that code; the export had nine tests and no caller |
| A new anonymous GGG session per send (#365) | Aug | 11-28 | a measurement of the C++ app | all Rust loops |
| 6,847 leftover browser folders, 9.2 M files (#432, #433) | Nov | 12-02 | owner, on the disk | about three weeks of green gates |
| A full refresh holds about 340 MB (#461) | Aug to Sept | 12-06 | an audit of the daemon | gate, reviews, live runs |
| Rate-limiter order faults (#504, #593, #601) | Aug to Dec | 12-08, 12-17 | model search, seeded simulation | reviews; one test pinned the wrong behaviour |
| Sync policy names tabs by id alone (#635) | about 09-01 (`efa0795b7`) | 12-22 | owner, setting up their own download | about 16 weeks of reviews and seats |
| A bare command does not take the policy's league (#630) | place rules of #473 | 12-22 | owner's answer; #473's note had predicted it | known, left for the owner |

Two shapes recur *(inferred)*:

- **The test supplies what the world should.** The Origin header, a value
  column in every fixture, a full store, a mock login page that takes
  any name.
- **The part works and the whole is missing.** Backup had tests and no
  verb; the window had sign-in and no way to a first item.

The meta review of 2026-11-25 reached much the same view: "Use by a
person with a purpose has redirected this project more than any review".
I agree. Its three changes did not touch the absent user.

### 2.3 Loops against kinds of fault

| Loop | Amount on record | Finds mostly | Only this loop found |
| --- | --- | --- | --- |
| Tests and gate | every change; 40 issues labelled `trigger:ci` | regressions, platform breaks, flakes, advisories | Windows-only and dependency breaks |
| Cold review | 991 saved; Oct to Dec build reviews carry 148 P1, 695 P2, 643 P3 marks | wrong answers in the change, races, claims wider than the code | rare states reached by reading |
| Seat | 20 ledger rows, 39 reports; 49 issues labelled `trigger:seat` | words, dead ends, missing ways on; 18 faults at each window run | "stuck on day one", first |
| Live run | 69 rows; 33 issues labelled `trigger:live` | GGG's real answers, tokens, sleep | HEAD refused, wrong route, 401 after sleep |
| Owner's sitting or use | 13 I could date | priorities, feel, real browser and disk | form post, value column, leftover folders |
| Audit or whole-tree read | on demand | missing callers, duplication, unpinned invariants, memory | backup; bodies held in memory |
| Model and simulation | December | order of events between several senders | #504, #593, #601 |

Commands: `reviews.py`, `loops.py`, `sittings.tsv`. Limits:

- Marks are severity as the reviewer wrote it, not confirmed faults. 116
  of November's 300 build reviews carry none.
- By first path cited, 872 of 1,486 review findings point at source, 227
  at tools or CI, 187 at tests, 161 at documents. A keyword search for a
  new user, first launch or empty store matched 9; I judged 2 or 3 real.
  **Reviewers rarely ask about a first day.**
- `origin.py` sorts 480 issues by the first origin phrase in the body:
  audit 111, seat 48, build 45, CI or gate 40, owner 33, cold review 31,
  live run 27, site sitting 5, says none 140. It overcounts audits, since
  triage edits cite them. Most review findings are fixed without an
  issue, so 31 says little about reviews.

**Overlap.** Seats and the owner overlap most: words, dead ends, density.
Reviews and tests overlap on the change itself. Audits and seats overlap
on missing verbs. Live runs overlap with almost nothing.

### 2.4 How often each loop runs

`loops.txt`, ISO weeks. Closes are counted by the `Step:` line, which
began in W46, so earlier zeros mean nothing.

| Week from | Commits | Closes | Saved reviews | Product seats | Live runs | Owner sits |
| --- | --- | --- | --- | --- | --- | --- |
| 11-09 (W46) | 257 | 40 | 71 | 1 | 1 | 2 |
| 11-16 (W47) | 222 | 23 | 59 | 1 | 5 | 1 |
| 11-23 (W48) | 529 | 47 | 119 | 3 | 0 | 3 |
| 11-30 (W49) | 334 | 32 | 59 | 2 | 0 | 1 |
| 12-07 (W50) | 530 | 45 | 125 | 0 | 10 | 0 |
| 12-14 (W51) | 321 | 28 | 69 | 0 | 0 | 0 |
| 12-21 (W52, 2 days) | 247 | 27 | 53 | 0 | 0 | 1 |

- **On every change:** tests, gate, usually a cold review.
- **On a schedule:** the weekly mutation run and breaker scripts.
- **When someone thinks of it:** seats, live runs, audits, sittings.

From W50 on: 100 closes, no product seat, one sitting. The two seat rows
of 2026-12-22 tested the instructions, not the product. The sittings
were gathered by hand from ledgers, commits and issues, so an unrecorded
use is missing. C189 says the owner's own use is no live run, so ordinary
use may leave no trace.

### 2.5 From "done" to a person's first use

| Built | Closed | First human use on record | Delay |
| --- | --- | --- | --- |
| `acq web` first pages | 10-25 | 10-25 | hours |
| Pages' search form series | 11-23 | 11-24 | 1 day |
| Window, first read-only steps | 11-29 | 11-29 | hours |
| Window columns (W3b) | 11-29 | 11-30 | 1 day |
| Window finder, tabs, item card (W4a to W5) | 11-30 to 12-01 | 12-22 | about 3 weeks |
| Window's first paragraph (#480) | 12-07 | 12-22 | 15 days |
| Update (#578) | 12-16 | 12-22 | 6 days, mock only |
| Live list, outside refresh, Sign in | 12-22 | 12-22 | hours, mock only |
| Backup and restore | 11-27 | none found | 25 days so far |
| Desktop program in release archives | 12-07 | none found | 15 days so far |
| Forget an account (#618) | 12-22 | none; its close names "a seat at the verb" as undone | open |

For the 3-week row I infer the use: the 12-22 record does not say which
controls were touched. The short delays all fall where the owner was
waiting for the thing. Long ones follow a change of order: the sit-first
rule ("Each of 4 to 6 is designed after the one before it is sat at",
#354, 11-28) was set aside on 12-15 (`5fc9a20b8`) and again on 12-21,
when the owner allowed the window steps "without me sitting at the
windows between them" (#580).

### 2.6 Who stands in for the user

| Stand-in | Knows, and a player doesn't | Doesn't know, and a player does |
| --- | --- | --- |
| Seat (an Opus agent) | command-line idiom, JSON, patience to read everything; a task list written by the project | the game ("game terms I only half know"), habits from the trade site, giving up |
| Cold reviewer | the brief, the rulings, the code | what the screen looks like; it does not run the product |
| Browser tests and mock | the expected answer; the login page takes any name | a real browser's profile, GGG's real page, waiting |
| Owner | the whole design, both apps | being new; the owner calls this use "a poor proxy for human users, but the best we have" |

No stand-in has been a new player with an empty computer. The window
seats had no daemon, so they could not reach sign-in or a first fetch.
Any seat given an empty world could have, at no more cost. *(Inferred.)*

### 2.7 What made them late

1. **"Accepted" ends the conversation.** `roadmap/briefs/REVIEW-PROMPT.md`:
   a case the brief accepts "is no finding". Sound for rare races; for a
   gap every new person meets, it silences the frequent loop.
2. **A promised look is not checked.** The seat skill has asked for a seat
   after each window step since `1a96371af` (2026-12-02). #578's close
   says "Not done here: a seat at the window". #580's says it "is taken
   once, with #581's, before the owner's one sitting". The ledger has
   none.
3. **Done-when names the sentence, not the outcome.** #480's test pins
   that a paragraph appears with the first step. No done-when I read says
   a person gets from an empty computer to a first item.
4. **Order.** Refresh came before the policy page, on the reasoning that
   the owner already has a policy. The design asked when #302 would come.
   I found no placement; the road's "Next" on 12-22 is #582, #366, #143,
   #142, #477, #538.
5. **The common world is the owner's.** It is right for speed and scale
   and wrong for a first day.
6. **Waits on people who cannot answer.** #427 and #431 wait for a user's
   report, and no user is known to exist.

**Nobody's fault:** GGG refusing HEAD on some routes (08-30), PoE2 item
shapes (09-02), the new league's items (#275, 11-17), veiled mods
changing shape (#634, 12-18), sleep expiring a token (08-23). The
form-post fault was caught in four hours, which is the system working.
The owner's choice on 12-16 was informed and defensible; the cost was
that nothing brought it back before the sitting.

### 2.8 Candidates for the next late discovery

Ordered by my guess of likelihood times cost. "None found" means none in
the ledgers, commits or issues.

| Candidate | Last outside look |
| --- | --- |
| Sign in from the window on GGG's real page | none; `805db258b`: "nothing here has opened GGG's real page" |
| Rate limiter after its 12-17 and 12-21 changes | last live run 2026-12-13 |
| A refresh of hours in the window's bar | mock only |
| Backup, restore, forget | none found |
| Upgrade of an alpha.1 store and keyring | none found; its archives have 29 downloads |
| macOS signing of `acq-desktop`, the release draft job | never run with it (#477) |
| Window on Windows | one launch, 12-02, closed by its button; nothing used |
| Two accounts in one window | none found |
| PoE2 anywhere in the window | none found; its trade site is not analysed |
| Shop pages posted to the real forum | link rules checked by the owner 09-07; current output not found |

## 3. What surprised me

- How many texts told the plain truth about the terminal, up to the
  morning of the sitting.
- The first Windows live run passed although the program had no way to
  open a browser there. The code at the run's commit (`68a93d666`) has `open` and `xdg-open`
  only, and the row does not say the link was opened by hand.
- The owner's sittings are minutes long and still change the road:
  about one minute on 11-29, 2 min 18 s on 11-27.
- Export code was tested against two racing exports while nobody could
  start one.
- The seat, the loop that first found the new-player gap, is the one
  that lapsed.

## 4. What this lens cannot see

- Use that left no record: the owner's daily use, and whoever downloaded
  alpha.1.
- Conversations. Transcripts are private and I did not look for them, so
  a warning given only in talk is missing here.
- Faults not yet found, so every "only this loop" is "so far".
- Whether an earlier empty-world sitting would have changed the order.
  The owner knew the price; I infer that meeting it weighs more.
- True counts by kind. Review marks, labels and phrases are proxies, and
  I classed late discoveries by judgement, from the record, not a sample.
- I ran no product code.

## 5. Cases

**Should have gone, or been changed, and didn't**

- **`acq web`'s pages.** Called a bootstrap on 2026-11-19 (C191), parked
  11-27 (`8e9703291`), retirement ruled 12-15 (`5fc9a20b8`). They waited
  on the sitting, which cleared them on 12-22 (#582). When the design was
  written they were about 12,300 source lines, 10,800 test lines and
  864 KB of goldens. The wait was reasoned; the carrying cost was real.
- **The wait "until a user reports it".** 85 issues carry `trigger:user`
  (those labelled `trigger:ruling` left out), and none I found records
  an outside person. The meta review said so on 2026-11-25. Triage on
  12-22 still files #427 and #431 as waiting on an outside event.
- **"A seat after each step of the desktop window"** (`1a96371af`,
  2026-12-02). Not followed for #578 to #581. It should be enforced or
  dropped; as it stands it reads as a protection that isn't there.

**Left**

- **The tripwire and `reset-tripwire`.** Removed 2026-12-09
  (`ec6744486`, #512), when the lanes work replaced it.
- **The persistence live driver.** Retired 2026-12-22 (`65b665c29`,
  #287): the gate holds its restore. The commit also says what only a
  live run shows, which is a good form for a retirement.
- **The second cold review of a brief.** Cut to one on 2026-11-27
  (`7ecbd1b17`, #355).
- **The road's size cap, its check and the prune.** Gone 2026-12-06
  (`c38e66e27`).

**Look dead and are carrying weight**

- **The seat at the product.** Idle since 2026-12-01, yet it was first to
  the new-player stop (#189) and the query box's missing help (#426).
- **Live runs and the go-ahead for a first contact.** Idle since
  2026-12-13. In August and September they alone showed the refused HEAD,
  the wrong route and the PoE2 shapes. The next first contact, sign-in
  from the window, is waiting.
- **#302, an old open issue.** It sat for a month off the road. It holds
  the owner's own ruling and is the missing half of the window's first
  day.

## 6. What I would do (mine)

1. **One empty-world look per surface step.** Before a step that changes
   what a person meets closes, a seat starts with no account and no
   items and is asked to reach a first item. Its report names each point
   where it needed something outside the surface.
2. **Make the close say it.** The close already names its review; let it
   name the seat or the reason for none, and let the same check refuse
   silence.
3. **Split "accepted".** A rare case stays no finding. A gap that every
   new person meets is listed first, with its open issue and its place on
   the road.
4. **Put #302 next to #477**, so the release does not ship a window that
   signs a person in and stops.
5. **Ask one outside person.** The meta review named someone who had asked
   for this product. No loop here can stand in for that.
6. **Don't add a loop.** Move effort: about 79 saved reviews a week since
   11-09, against 7 product seat rows in the ledger over the same weeks.
