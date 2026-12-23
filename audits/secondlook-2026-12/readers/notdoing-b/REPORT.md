# "Not doing" in frontends, search, trade and pricing: has the trigger happened?

Read at `origin/main` = `926c75fcf` (the worktree `../acquisition-secondlook`), and at local `main` =
`7488854fd`, which is seven unpushed commits ahead (`git log origin/main..main`), one of which removes
`acq web` (`31e5e2925`, 2026-12-23 00:01). "On `main`" below always means those unpushed commits.
Nothing was compiled and no test was run.

## The count

**33 lines**: frontends 17, search 9, trade 3, pricing 4.
Command: `python3 -I tools/bothy.py list | grep '^not' | grep -cE ' (frontends|search|trade|pricing) '`
(the same 33 from `blame.sh | wc -l` in this folder). The whole registry has 64 (`wc -l not-lines.txt`,
the saved `not` rows of `bothy.py list`). With the two sentences in C73 and C99, 35 rows below.

| Verdict | Of the 33 lines | Which |
| --- | --- | --- |
| fired | 3 | frontends:40 (likely), pricing:27 (sure), pricing:28 (sure) |
| overtaken | 4 | frontends:42, :46, :49, :51 (all four are about `acq web`) |
| cannot tell | 3 | search:33, search:36, trade:18 |
| no event named | 1 | search:35 |
| not fired | 22 | the rest |

The two sentences: C73 not fired; C99 overtaken in part.

Line numbers are those of `origin/main`. "First / last" is first written / last changed, from
`hist.sh` (`git log -S`) and `blame.sh`. `c54111125` (2026-10-20) moved the older parks into this form,
so for its lines the first date is the older text's. All dates are 2026.

## The table

### decisions/frontends.md

| Line | Declines | Event that reopens it, in its words | First / last; issue | Verdict | Evidence | Built in the tree? | Still true of the tree? |
| --- | --- | --- | --- | --- | --- | --- | --- |
| :40 | the daemon on another allocator | "not until it holds a corpus, or a reading shows it keeping what it frees" | `b4ccaade0` 12-03 / `0307ae43c` 12-15; none carries it (#569 last touched it) | **fired**, likely (second half) | #461 and `audits/apply-memory-2026-12/README.md`; paragraph below | no: mimalloc is set in the CLI, MCP and desktop `main.rs` only | yes |
| :41 | a queue TUI, `dash` as its own binary | "not until a queue-monitoring slice opens" | `d199acf30` 09-09 / `c54111125` 10-20; none (#13, open, is the GUI's queue view) | **not fired**, likely | No terminal slice opened (commits since 10-20, issues, `roadmap/`). Near it: #580 (closed 12-22) put refreshes with progress and Stop in the window, and the owner kept #13 open on 12-22. Whether either is "a queue-monitoring slice" is a matter of words | no; the terminal dashboard was removed, `24d60fea0` 11-20 | partly stale: `acq dash` is now a JSON snapshot alone (`crates/acquisition-cli/src/dash.rs`), so there is no TUI to split out |
| :42 | new work on `acq web`'s pages | "refused"; names an end, "retired when the desktop window … refreshes an account" | `8e9703291` 11-27 / `5fc9a20b8` 12-15; #575, #582 | **overtaken**, sure | Window's Update closed at `cc7541aba` 12-16 (#578); pages removed by `31e5e2925`; line replaced on `main` | the pages still stand on `origin/main`, gone on `main` | true on `origin/main` until the push |
| :43 | saved searches and a pasted site search in the window | "not until a sitting at the window asks for either" | `5fc9a20b8` 12-15; named in #302, #326 | **not fired**, likely | The one sitting since is the owner's of 12-22. Its recorded answers (#582, #302, #13) ask for neither. I read those records, not the sitting itself | no (grep of the window and desktop crates) | yes; its last clause about the pages is dropped on `main` |
| :44 | a web listener beyond loopback | "not until a design of its own rules its security story" | `00e440d1f` 10-25; none | **not fired**, sure | No such design in `decisions/`, `roadmap/` or issues (`iss.py 'beyond loopback'`: no hit) | no: `acquisition-loopback/src/lib.rs:100` binds 127.0.0.1 | yes |
| :45 | a finder for an item's name in the window | "not until a sitting asks for it" | `8df1dd09f` 11-30; none | **not fired**, likely | As :43. The player study's wish for Name first in the form is an agent's, and is another thing | no: `find.rs`'s finders are `Stat` and `Value` | yes |
| :46 | item counts beside `acq web`'s league select | "not until one document carries the league list and the counts on one basis" | `d28ba3591` 10-28; #427 cites it | **overtaken**, sure | The select went with the pages (`31e5e2925`), and so did the line on `main` | on `origin/main` a sibling was built, `b1c1c6532` 11-24: each league with its **tabs and characters**, not items | its subject is gone on `main` |
| :47 | the stale fold always printed as a range | "not until a golden, a transcript or a seat captures one" | `ddef49802` 11-05; #131 (closed 11-05) | **not fired**, likely | `stale.sh`: no golden, no seat or audit transcript in the tree, and none of tonight's download output holds it | no: `plan_cmd.rs:1500-1507` prints one age when the two ends read alike | true, but easy to misread; see "Wording" below |
| :48 | a shorter mock window for the rehearsal | "not until a measurement shows that test setting the suite's wall time" | `ddef49802` 11-05; #131 | **not fired**, likely | Measured directly on branch `origin/test-cost`, `reports/levers.md` §3: 197 s against 194 to 206, "no". Near miss, from `slowest.sh` over gate logs: the night of 12-21 the rehearsal was the longest single test (18 to 19 s of 22.6 to 33 s) but not the last to finish; since 12-22 08:27 a window test of about 32 s is longest | no: the variable exists (`mockggg.rs`), not on the isolation list | yes |
| :49 | a test seam into `acq web`'s script | "not until a script rule appears that the browser-driven check cannot reach" | `ddef49802` 11-05 / `916ee9ecb` 11-12; #266 | **overtaken**, likely | Its subject went with the pages; reworded on `main` to "the page's scripts". The event: no commit to a page's script says a rule was out of the browser check's reach (`page-commits.txt`) | no | names a script that is gone on `main` |
| :50 | a front-end build step | "not until a spike inside a build step shows a page's complexity needs a framework" | `84df44186` 11-06; none (#268 is the spike since) | **not fired**, sure | The window's spike (#268, closed 11-12) says "No crate and no framework is added" | no `package.json`, bundler config or vendored script on either ref | yes |
| :51 | login or logout from an `acq web` page | "not until the pages take new work again" | `84df44186` 11-06 / `0e22e37e7` 12-22; #581 | **overtaken**, sure | Pages removed; line dropped on `main` | the wish is half built elsewhere: Sign in from the desktop window, `805db258b` 12-22 (#581). No logout there | its subject is gone on `main` |
| :52 | one type for an offer's `request` | "not until a second consumer reports that the shapes stopped it" | `2821b3760` 12-12; #388 (closed) | **not fired**, likely | No such report in issues or seats since; #366 and #387 only cite it | no | "a link on a page" is stale on `main`, and dropped there |
| :53 | a main account, or `ACQ_ACCOUNT` | "not until a user with several accounts reports what naming the account each time cost them" | `69602ff14` 11-11; #246, #258 (closed) | **not fired**, likely | No report in issues or comments. The player study's note on two accounts is an agent's | no: only a test names `ACQ_ACCOUNT`, to pin that it is ignored (`seat_faults.rs:312`) | yes |
| :54 | a remembered default realm or league | "not until a user reports what naming the league each time cost them" | `d8852684b` 11-20 / `242f39f50` 12-21; #19 | **not fired**, likely | No user's report. #630's body (12-22) does state the cost ("must name the league on every read"), but as a session's design finding. The player study says the window always opens on "Choose a league" | no; but #630 (`7b2dae710`, `777d73e4f`, 12-22) meets much of the need: an unnamed league is now the one the sync policy names | partly stale: "takes the only place held" leaves out that the policy's places now come first (C236) |
| :55 | a refusal saying where each named target is held | "not until a user reports that the plain refusal cost them a refresh" | `e6f25d1b4` / `7b2dae710`, both 12-22; #629 (closed) | **not fired**, sure | One day old; no such report since | no | yes |
| :56 | a page that stops or restarts the daemon, or clears a halt | "not until a user of the pages reports being stopped for want of one" | `d8852684b` 11-20; #224 (item 6) | **not fired**, likely | #588 (open) and #585 describe the case, and both are sessions' findings. The owner's sitting was held up by the sync policy, not by this | no; Update does start a daemon (C233) | "the pages" is stale, reworded on `main` to "the window" |

### decisions/search.md

| Line | Declines | Event that reopens it, in its words | First / last; issue | Verdict | Evidence | Built in the tree? | Still true of the tree? |
| --- | --- | --- | --- | --- | --- | --- | --- |
| :33 | a totals batch, a kept price or a kept answer | "not until the empty-query load passes 500 ms release with every location kept" | `e7b813b89` 09-24 / `51d345ac8` 12-03; #453 (open) is beside it | **cannot tell** | 98 ms on the owner's store, 2,076 ms on a million items; paragraph below | no | the ledger it names has had no reading since 10-20, and points back at a "Parked" section that no longer exists (`search/M3-LEDGER.md:24`) |
| :34 | whole-corpus export of the derived lines | "not until a recorded question the language and the JSON answer cannot serve" | `6b3b4e494` 09-17 / `c54111125` 10-20; none | **not fired**, likely | No such question in issues or seats. Tonight's "real" study did want every item, and the JSON answer served it: `runs/overnight-2026-12-22/real/dump.py` pages `acq search --json` 200 rows at a time | no | yes |
| :35 | a realm word inside a term | none: "refused under C96; two searches are the workaround" | `32ebd2b60` 09-18 / `c54111125` 10-20; none | **no event named**, sure | | no | yes; C96 is now a retired ruling, still listed at search.md:53 |
| :36 | mod attribution (affix type, tier) | "not until a recorded question needs an affix count or a tier" | `3c4331f52` 09-17 / `c54111125` 10-20; none | **cannot tell** | Two blind seats on 11-08 wrote that they missed mod tiers; paragraph below | no; the bodies fetched tonight carry no mod name or tier either (`real/paths-*.json`) | yes; C102 still says it |
| :37 | items showing a wording a release retired | "not until `live`, a second league's regeneration that leaves more than a hundred such items in a store" | `56b37ff16` 11-17; #277 | **not fired**, likely | The regeneration of 12-22 (#281) is within the same league (3.30). #423 waits for the league after Covens. Nobody has counted such items | no | yes |
| :38 | naming a value by its question, a slot by its alternative | "not until `seat` or `user`, a query met at the tool that shows a doubled column or a column holding a number its comparison did not bind" | `d8852684b` 11-20; #294 (closed) | **not fired**, likely | The four search seats since (11-23, 12-01) report neither. Nearest: "Same column, two meanings", place counts under Stack Size (`audits/desktop-2026-11/seat/REPORT-2.md:50`), another matter | no | yes |
| :39 | a word that names a stat however displayed | "not until a person or a seat types a bound on a word-signed line and misses its opposite form" | `afa5aaad1` 12-07; #46, #488 (closed) | **not fired**, likely | No seat has sat at the search since 12-07 (`SEAT-LEDGER.md`); nothing in issues | no | yes |
| :40 | a basis that tells two intent files apart | "not until a user reports prices that did not follow a replaced file, or a verb is added that replaces an intent file that stands" | `b9d1371fe` 12-03; #451 (closed) | **not fired**, sure | No verb replaces one: `restore` leaves a standing file and tells the **person** to move it aside (`CLI-REFERENCE.md:379`). `restore` is older than the line (`aea988a21`, 11-27). `accounts forget` (#618) leaves the files | no | yes. The by-hand case it allows for is a documented step of a restore, though with the daemon stopped |
| :41 | several views of one evaluation | "not until `user`, a wait a person reports at a page or the window that a profile lays to one query matched again" | `e48b4fce4` 12-15; #570 (closed) | **not fired**, likely | No person's report since. A blind seat did report a 3 s wait after each change (`REPORT-2.md`, last message), on 12-01, before the line | no | the `acq web` half is stale on `main`, and dropped there |

### decisions/trade.md

| Line | Declines | Event that reopens it, in its words | First / last; issue | Verdict | Evidence | Built in the tree? | Still true of the tree? |
| --- | --- | --- | --- | --- | --- | --- | --- |
| :18 | sending a query in the language to the site; PoE2 on the trade site | "not until a user needs a search they typed or an agent wrote sent to the site, or PoE2 trade is in use" | older than 10-20 / `07eb17bf1` 12-02; #303 (closed), #27 | **cannot tell** | "in use" says neither by whom nor where it would show; paragraph below | half of the way out: a search that came from the site goes back as a link (C195, `trade.rs:409`). Language: no. PoE2: refused by name | yes |
| :19 | a map tier table for bases naming no tier | "not until the owner registers a source" | `2acda56a3` 10-16 / `c54111125` 10-20; #47 cites it | **not fired**, sure | `SURFACES.md`'s ten commits since 10-16 add no line about a map tier | no | yes |
| :20 | another reading for damage per second at 20 % quality | "not until a seat or a user measures that band by hand" | `78415c4a4` 12-07; #47, #482 (closed) | **not fired**, sure | No seat at the tool since; no such report | no: built for the four defences and Map Tier only | yes |
| C99, :9 | "The outbound half is unbuilt ("Not doing", below)" | none of its own; it points at :18 | `2f9537527` 10-20 / `07eb17bf1` 12-02; #303 | **overtaken** in part, sure | `6673d1401` 11-23 built the link back (C195) | see :18 | not as written: only the language's half is unbuilt |

### decisions/pricing.md

| Line | Declines | Event that reopens it, in its words | First / last; issue | Verdict | Evidence | Built in the tree? | Still true of the tree? |
| --- | --- | --- | --- | --- | --- | --- | --- |
| :25 | the legacy import | "not until the owner rules the replace" | `c54111125` 10-20; #48 | **not fired**, likely | No such ruling in `decisions/`, `README.md`, `roadmap/` or issues | no | yes, but nothing near it says what "the replace" is (Rust replacing the C++ app, in the older text) |
| C73, :16 | the same | "not doing until the owner rules the replace" | the same | **not fired**, likely | the same | no | yes; one wait held in two places |
| :26 | a stored render basis | "not until a user asks" | `0d9fee642` 09-03 / `49ef63c0f` 12-02; #42 (closed) | **not fired**, likely | Nobody asks in issues or seats | no: `rendered_at` is printed, not stored | yes |
| :27 | third-party price feeds | "not until a currency-ratio or suggest-a-price consumer, and then as a governed surface under C79" | `37049a8f1` 09-03 / `c54111125` 10-20; #489 (closed) | **fired**, sure | #489, 12-07; paragraph below | no | true, but silent on having fired and been answered |
| :28 | retiring `unit/tests/listing_before.rs` | "not until a change to the maker would have the reference rewritten to follow it" | `36b44b4cd` 12-03; #452 (closed), #625 names the file | **fired**, sure | `ddce2c2ea`, 12-16; paragraph below | the file stands, included at `acquisition-plan/src/listing.rs:2571` | the file's own header gives another end: "Retired once nothing is asked of the reference" |

## The lines that are fired, overtaken or cannot tell

**frontends:40, the daemon's allocator: fired, likely.** Issue #461 (filed 12-06) says of the daemon: "The
memory is then freed inside the process and reused, but the allocator does not give it back". That is the
line's second half nearly word for word. The fix (`ce8a0e61c`, 12-08) removed most of the cause, but its own
record still reads 11,080 kB idle, 28,432 at the peak and 28,360 a minute after a 3,000-request run
(`audits/apply-memory-2026-12/README.md`), so about 17 MB is still kept. Two things hold this at "likely".
Both readings are older than the line's present wording (12-15), whose commit does not mention them, so its
writer may have known and judged them too small. And the line gives no size. Its first half, "holds a corpus",
has not happened: the daemon links no search crate.

**pricing:27, price feeds: fired, sure.** Issue #489 (12-07) quotes the line and says "This is that
something, so the choice is yours", for a price sort across currencies. The owner ruled on 12-08: "option 1,
leave the placeholder for now", with a new issue to be opened when the true order is missed in use. So it
fired, was seen and was declined again. The line has not changed since 10-20, and the new, narrower event is
written only in the closed issue.

**pricing:28, the reference copy: fired, sure.** `ddce2c2ea` (12-16, #491) says "The reference copy
(unit/tests/listing_before.rs) takes the same rule in its own text" and changes 234 lines of it; `c2ef97427`
followed the same day. An earlier commit, `51db9300b` (12-07, #37), already made the reference read a flag
"as production does". No commit or issue I found remarks that this was the line's event.

**frontends:42, :46, :49, :51: overtaken.** All four are about `acq web`'s pages. On `main` two are removed
and two are rewritten (`git diff origin/main main -- decisions/frontends.md`). They stand only on
`origin/main`, until the push. For :42 the event it names did happen (12-16). For the other three the event
did not happen; the subject went away.

**search:33, the 500 ms load: cannot tell.** The line does not say which store. On the owner's store (44,103
items) the load reads 98 ms with everything kept; on the million-item copies of the owner's shape it reads 2,076 ms and on
the other million-item world 978 ms (`audits/corpus-layout-2026-12/STEPS.md`, row 5). The ledger the line
names measured a copy of the owner's store, and by that it has not fired. But the project has set its search
bar at a million items since 12-13, and by that it is over by four times. What would tell: the line naming
the store it is read on.

**search:36, affix and tier: cannot tell.** Two blind seats on 11-08, after the line was written, each listed
this among what they wanted from an item's card and did not get: "Mod tiers or roll ranges, so I cannot tell a
good 78 from a bad one" (`audits/web-2026-11/seat/REPORT-cards.md:446`, also :142) and "mod tiers or
prefix/suffix" (`REPORT-blind.md:368`). I found no issue and no answer to either (`iss.py 'mod.{0,3}
tier|roll range'`: no hit). What would tell: whether a seat's wish at a card is "a recorded question", or only
a question put to the search is.

**trade:18, outbound and PoE2: cannot tell.** First half: not fired since its present wording. The owner did ask
on 11-21 for a way from a search to the site; it was answered by building the link back (C195) and declining
the language again. Second half: "PoE2 trade is in use" has no reader. PoE2 characters came into a store for
the first time tonight, which is not trade; a comment on #27 (12-13) says neither of that issue's triggers had
fired. What would tell: whose use counts, and where it would be written down.

**C99's sentence: overtaken in part.** True of a query in the language, untrue of a search that came from the
site since 11-23. An audit had already remarked on it (`audits/retire-2026-11/reports/first/trade.md:117`).

## The three counts

My sorting, line by line, so another reader could move a few.

- **Name an event at all: 32 of 33.** The exception is search:35. frontends:42 is counted, though its event
  ends the thing rather than reopening it, so 31 name an event that would *reopen*.
- **An existing record shows it without a person looking: 4 of the 32.** frontends:47 (a golden or a
  transcript), frontends:48 (test times in the gate logs), pricing:28 (the file's own git log) and half of
  search:40 (a new verb changes `CLI-REFERENCE.md`).
  - Another **11** would be written down because a session's own work is the event: frontends:40, :41, :42, :44,
    :46, :49, :50, :51, search:33, :37, pricing:27.
  - Another **6** need a seat, a second consumer or a recorded question: frontends:52, search:34, :36, :38, :39,
    trade:20.
- **Only the owner could notice it: 11 of the 32.** By ruling: trade:19, pricing:25. By sitting: frontends:43,
  :45. By "a user reports", or a use only a user would know of: frontends:53, :54, :55, :56, search:41,
  pricing:26, trade:18. These last seven sit with the owner for as long as there are no outside users: every
  one of the 612 issues was filed from the owner's own login (`gh issue list --state all`), and I found one outside comment
  (#104, 11-02, on another matter).

**None of the 32 is watched.** `bothy.py check` refuses a line that names no trigger (`tools/bothy.py:718-721`)
and never asks whether the trigger happened. The four "shown by a record" are shown to whoever opens the record.

## Wording that no longer says what was meant

Not verdicts, only facts met on the way.

- frontends:47 lost a word. Issue #131's event was a golden, a transcript or a seat "that captures
  `stale (`". As it stands the line reads as though the tree prints `13h–13h`; it prints `13h`.
- pricing:25 and C73 say "the replace" and nothing says what is replaced.
- frontends:41 speaks of `dash` as a TUI; it has been a JSON snapshot since 11-20.
- frontends:54 leaves out the policy, which comes first since 12-22.

## What I did not read

- The owner's sitting itself: no transcript and none of the pictures, only what was recorded on the issues and
  in the night's files. frontends:43 and :45 rest on that.
- Issue and comment bodies whole: I searched all of them by pattern (`iss.py`) and read in full only those named.
- Seat reports whole: I read their "what I wanted" lists and searched the rest. The seats' call logs outside
  the repository are not on this machine.
- `RUN-LEDGER.md` beyond its last twelve rows; the governance and player studies beyond searches; the other
  readers' reports; the triage file, as told.
- No count was run of items showing a retired wording (search:37), and no load was measured (search:33).

## A pattern, mine

- **All three firings came from the project's own work, not from a user.** In each the record is good, in an
  issue or a commit message, and never came back to the line. In #489 the session had even quoted it.
- **Lines are kept true when a step sweeps the file for its subject.** Removing `acq web` corrected or removed
  eight of these 33 in one night. A line whose event is a small side effect of other work gets no such sweep.
- **Events lose their edges as lines are shortened.** "Captures one", "the replace", "in use" and a load with no
  store named are why two of the three "cannot tell" are not answers.
