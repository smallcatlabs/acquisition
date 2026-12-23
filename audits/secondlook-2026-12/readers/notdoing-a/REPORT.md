# notdoing-a: the "Not doing" lines of daemon, network, store, plans, process

31 lines: daemon 14, network 3, store 5, plans 4, process 5 (`sh count.sh`, by
`bothy.py list` and by a plain count of bullets; both agree). Read at
`origin/main` 926c75fcf. The seven unpushed commits on `main` at 00:20 change
none of the 31 lines (`git diff origin/main main -- decisions/{daemon,network,store,plans,process}.md`).

Verdicts: **fired 4**, **cannot tell 4**, **not fired 15**, **no event named 8**,
overtaken 0 as a whole line (daemon:65 in one of its six parts).

"Written / last" is the first commit with the line in "Not doing" form, and
`git blame` (`dates.sh`, output `dates.txt`). Lines of 2026-10-20 (c54111125)
were condensed from older "Parked" entries, whose fuller triggers I read in
that commit's diff.

Two facts used in many rows:

- **No outsider has reported anything.** Every issue is by `gerwaric`; the only
  other author of a pull request is dependabot (`gh issue list --state all -L 700
  --json author`, `gh pr list --state all -L 200 --json author`). The alpha.1
  archives show 29 downloads: Windows 14, Linux x86 10, macOS 3+1, Linux arm 1
  (`gh release view v1.0.0-alpha.1 --json assets`). So "until a user ..." is
  unmet *on GitHub*; a user stopped and silent would leave no trace here.
- **Real journals on disk**: 6,399 distinct sends, 2026-08-23 to tonight,
  statuses 200 / 204 / 400 / 401 / 503 / none, **no 429**
  (`python3 -I journals.py`, output `journals.txt`; counts only).

## The table

| Line | Declines | Trigger, its words | Written / last; issue | Verdict (confidence) | Evidence; is it built?; is the text true? |
|---|---|---|---|---|---|
| daemon:53 | packaging beyond GitHub archives | "the owner reopens a channel, or a user is stopped by Gatekeeper ... or by SmartScreen" | c54111125 2026-10-20; none | not fired (likely) | No report, no reopening. #353 (2026-11-27) put a packaged app later. Not built: `release.yml` makes archives and signs macOS, not notarized. README states both blocks as known. True. |
| daemon:54 | second installation on one world | "refused under C82; a consumer that needs one is a design event" | c54111125; none (#4 near) | not fired (likely) | C82 stands. Tonight a copy (`runs/.../bin/acqd`, hash 7e053e8d) served the owner's real world; both `open` lines in tonight's journal have that one hash, so I saw no second one take it. True. |
| daemon:55 | keyring 4's stores | "a sandboxed package or a provisioning-profile bundle" | c54111125; none | not fired (sure) | No such package in `release.yml`. `Cargo.lock` has keyring 3.6.3. True. |
| daemon:56 | GUI-hosted daemon | none: "refused" | c54111125 / 15ad60182 2026-12-16; #575, #577 | no event named (sure) | `acquisition-desktop` links no daemon crate; C233 exists. True. |
| daemon:57 | a contract for `acqd` under a supervisor | "until a user runs one" | 81038b628 2026-12-22; #1 | not fired (likely) | A day old. No unit or recipe in the tree. #633 holds the Windows ssh part. True. |
| daemon:58 | musl builds | "a user on an older distribution" | c54111125; none | not fired (likely) | No report. `release.yml` builds on the oldest hosted Ubuntu; no musl target. True. |
| daemon:59 | allowlist of GGG's policy and rule names in the log | "a demonstrated need" | 5d3ed1c9c 2026-10-29; none | no event named (likely) | Nothing observable named. Rule names already pass a fixed list (`Ip`, `Account`, `Client`, else "a rule outside GGG's": `acquisition-pacing/src/policy.rs:144`, since b313662ca, the same day); policy names are logged as route keys. So half of it stands in another form. |
| daemon:60 | keeping GGG's text out of the journal | none: "refused" | 5d3ed1c9c; none | no event named (sure) | Tonight's journal holds the header text verbatim. True. |
| daemon:61 | typing GGG's text at the door | "a need or value is identified" | 5d3ed1c9c; #132 closed | no event named (sure) | Not built: no such type found. #623 (a leaked old name in a diagnosis) is about our own login lines, not GGG's text. True. |
| daemon:62 | labels for policy names on status, dashboard, diagnosis | "#132's need" | 4ec81eb51 2026-10-30; #133 closed | no event named (likely) | Hangs on daemon:61. `PolicyStatus` still stands in the protocol. I did not run `daemon status` to see the names. |
| daemon:63 | failed prune stopping the queue | none: "refused" | 1130b231b 2026-11-05 / 425dcaba8 2026-12-11; none | no event named (sure) | `queue.rs:526` logs "JOBS: prune failed" and goes on. True. |
| daemon:64 | sending with no daemon | "the daemon costs a user something measured" | 0e01e843c 2026-12-05 / 27646b2b4 2026-12-22 | **cannot tell** (leans not fired) | See below. Not built. Both cited records resolve. |
| daemon:65 | a smaller daemon by giving up six things | "one of them costs a user something measured" | 0e01e843c 2026-12-05 | **cannot tell**; one part overtaken | See below. |
| daemon:66 | frontends through the store, no socket | "a user meets an environment where a frontend can open the store but cannot reach a local socket or pipe ... or a fault in the socket cannot be fixed inside it" | 8fea6c3e6 2026-12-06; none | not fired (likely) | No report; no such fault among issues made since. Not built. Its "19 requests" is not the count of `Request` variants (15 then and now); I did not reconcile it. |
| network:39 | wire-send budget beside the logical bound | "until a consumer needs it" | c54111125; none | **cannot tell**; partly built | See below. |
| network:40 | journal line before a token POST | "a live run shows an owner cut mid-send" | c03a11c58 2026-10-31 / b1ecb54ad 2026-12-10; none | **cannot tell** | See below. Not built; `record_completed` exists. |
| network:41 | second judge of every send | "a live run or a user's journal shows a 429 the limiter could have foreseen, or a replay ... shows the pacing crate's model ... wrong" | d8fcba221 2026-12-22; #595 | not fired (sure for a 429; likely for the replay) | No 429 in 6,399 sends, tonight's 400 included. No replay found since. Branch `test-cost` and `Started`/`Leaving` exist. Not on `main`. |
| store:34 | injected clock in the store | "until the store times a wait of its own" | e4e6b3059 2026-10-31; #147, #148 | **fired** (likely) | See below. |
| store:35 | migrating a world file holding old facts | "`user`, a report of a real world holding one" | f073c494b 2026-11-07; none | not fired (likely) | No report. **Text false in one clause**: it says the opener "names the deletion"; since e18134d4c (2026-11-27) it says to *move the file aside and keep it*, "its only copy" (`index.rs:306`). |
| store:36 | sweeping kept derived bytes | "`user`, a report of a `derived` folder larger than the facts" | 957f64b22 2026-12-05; none | not fired (likely) | No report. In tonight's mock worlds I looked at, `derived` is smaller than the databases. The real store was not looked at. True. |
| store:37 | holding the facts door through its write | "`user`, a report of a file made or migrated beside a holder that changed" | 4cca50970 2026-12-07 / ec6744486 2026-12-09; #212 closed | not fired (likely) | No report. The door's doc says the same, "Not closed". True. |
| store:38 | deleting a forgotten account's files | "`user`, a report of a person who wanted the space back" | 9c9fc55a5 2026-12-22; #618 | not fired (likely) | A day old. The forget is built (`AuthForget`), returns the files that stand and deletes none. True. |
| plans:19 | dynamic `--deep` fan-out | "live evidence that two-cycle reconciliation hurts" | c54111125, parked since 2026-09; #559 near | **fired** (likely) | See below. Not built: `plan/src/lib.rs:127` still excludes it. |
| plans:20 | type-level sync-policy filters | "a policy author needs an exclusion the parent-covers-children rule cannot express" | c54111125, parked since 2026-09; #635 since tonight | **fired** (sure) | See below. Not built: a facet is "all" or a list of ids. |
| plans:21 | daemon check for two applies racing | "a duplicate fetch is traced to concurrent applies in a journal" | c54111125; none | not fired (likely) | Since that date the same GET answered 200 twice within 15 min only on 2026-10-25 (a sitting, one after the other, minutes apart) and 2026-12-09 (the bucket probe, meant). Not built; C111 still says "two applies racing both send". |
| plans:22 | `notes` on a selection plan | "a consumer asks for it" | d28ba3591 2026-10-28; none | not fired (likely) | No issue asks. Not built: `plan_notes` is called on the policy path alone (`verbs/src/refresh.rs:762`). True. |
| process:41 | gate check counting reviews | "a review past its count is saved without the owner's quoted word" | 8bd924bb6 2026-11-09 / e5efab99c 2026-11-12; #265 | **fired** (sure) | See below. Not built: the hook of 3f87f448c refuses a close with *no* review, and counts none. |
| process:42 | test-line budget | "a crate that a deletion step shrank is back to its size before that step" | a35608b81 2026-12-22; #600 | not fired since written (likely) | See the note below: the daemon's tests are 73 lines short of it. |
| process:43 | byte budget on `AGENTS.md` or an entry | none: "refused" | 8bd924bb6 | no event named (sure) | No whole-entry or `AGENTS.md` budget. A 160-byte limit on an entry's *headline* is in the gate (`bothy.py`, `HEAD_LIMIT`, 4ea724fc5, the same day), which the line calls "shape". |
| process:44 | ledger file of closed steps | none: "refused" | 8bd924bb6 | no event named (sure) | No new one. `roadmap/LEDGER.md` got a small edit of citations on 2026-12-22 (27646b2b4), so "as written to 2026-11-09" is off by that. |
| process:45 | skill for driving workers | "a second harness needs the procedure" | 8bd924bb6 | not fired (likely) | Every `Assisted-by:` since 2026-11-09 is Claude. Codex is used, for reviews only (cold-review skill). No such skill exists. Tonight's handoffs (`BUILD-QUEUE.md`, `DEPARTMENTS.md`) are that procedure, written by hand, in one harness. |

## The lines that fired

**plans:20, type-level policy filters: fired, at the latest 2026-11-17.** That
day's Standard row in `RUN-LEDGER.md` covers "297 tab ids: every tab the fresh
listing held but map and unique tabs ... (a folder's children named one by one,
so no folder carries a unique tab in)". That is the exclusion the rule could not
say, and the rule had to be worked around. It happened again on 2026-12-12 (291
Standard and 45 Covens tabs, "no map or unique tab, a folder's children named one
by one") and tonight for the owner's download. He then asked for the feature:
#635, 2026-12-23 05:08 UTC, "to include or exclude stash tabs by type or tab
name". #635 does not mention this line, and the line does not mention #635. First
firing to the request: 35 days.

**process:41, counting reviews: fired 2026-12-07 or 2026-12-22, by how "quoted
word" is read.** 710a390f7 (2026-12-22) saves "a fourth review of this build, one
more than C176 allows"; its message says the owner "said to land it" and that
"the session ordered this read", and quotes nothing of his. 0f794d440
(2026-12-07, trade-rows) saves a fourth review and quotes a general delegation
("you have ownership of the development process ..."), not a word on that review;
the session filed it as its own decision (#483). Six further reads on 2026-12-22
(eda4dbc0b, 8d46eee8f, 3e8cd7792, f073d13ec, 94146ded5, 48db10c8c) report his word
without quoting it, and say they are not, or need not be, cold reviews. The other
over-count reviews I read since 2026-11-09 do quote him (6e03dd777, 0d6693fa3,
5633938ea, 5ff53cbd7, 5085ed035, 59152abbd, c2fee89f8). List: `reviews.py`, which
groups by file name and can miss a step reviewed under two names.

**store:34, the store's own clock: fired 2026-12-07 on a plain reading.**
c942482c6 added `BuildLock::acquire_within` (`store/src/world.rs:1179`): 50 tries,
10 ms apart, a `thread::sleep` between, on a file lock and not on SQLite. Its doc
says "The wait is this function's own effect". Against: it counts tries and reads
no clock, and its bound is a parameter that a test sets to one try. Separately,
the line's "SQLite is its clock" was not whole when written: `ensure_wal`
(`lib.rs:1554`, since 1eaef2f40, 2026-09-07) already looped on `Instant::now()`
to a deadline with 5 ms sleeps.

**plans:19, `--deep` fan-out: fired 2026-12-13, if that run counts as "hurts".**
The Covens row of that date: the plan took a map tab's substashes from a listing
26 days old; 4 no longer existed, the apply ended failed, 7 new ones were left
unfetched, and a further run was needed for them. #559 records it. The failing
half was cured another way (C231, a skipped state, closed 2026-12-16); the extra
cycle remains. Milder: 2026-11-17's Covens took 3 cycles; #394 found a first sync
takes three applies where the help said two; the player study counts 3 rounds to
every item (its number, not re-derived). Nobody has written "this hurts" against
this line, so the last step is a judgement.

## The lines I cannot tell

**daemon:64, sending with no daemon.** The day after the line, #461 (opened
2026-12-06) gave a measured cost: 342 MB resident through a 3,000-tab apply,
never returned, "every full refresh meets it". It was cured inside the daemon by
2026-12-08 (about 28 MB, `audits/apply-memory-2026-12/`). It was measured in a
mock world, not on a user. What would tell: whether a cost measured on the bench
and then cured counts.

**daemon:65, a smaller daemon.** (a) *Trigger:* the queue on disk has a measured
cost on the owner's own disk: 69.6 MB, 60 MB of it bodies the store also holds
(#389, open). It was measured 2026-11-25, before the line, and the line exempts
"a fault or an improvement in any of them". What would tell: whether #389 is a
"cost" or an "improvement". (b) *Overtaken in part:* "the second send in flight"
meant a cap of two sends across all limits. 35ec4b6b1 (2026-12-11) removed that
cap for one send per rate limit, 200 ms apart (C222), so that give-up no longer
names a thing in the tree. The marker, drain and subscription still occur in the
code; I did not check the second identity value.

**network:39, wire-send budget.** `ACQ_MAX_SENDS` is a bound on actual sends for a
daemon's lifetime, older than the line, and C42 says it "stands apart". Since
C228 (2026-12-12) every session-run live run must state and hold a bound on sends,
and tonight's download ran under one (400 of 600). That is a consumer of a
wire-send bound, served by the ceiling. No record says the ceiling fell short.
What would tell: a sentence saying what a budget would do that the ceiling does
not.

**network:40, line before a token POST.** The event hides itself: the line says a
cut owner leaves no record. What it could leave is a refused refresh token next
time, and the journals show two since the line, 2026-11-03 and 2026-11-17, each
after a gap of nine days or more in what I have. The ledger puts the second down
to N46 (GGG invalidates tokens), which looks the same from here. Every token POST
on record has its line; the one with no answer is 2026-09-12, before the line.

## A near miss

**process:42.** e0f1fbc66 (2026-12-21) took the daemon crate's test lines from
35,779 to 35,263; they stand at 35,706, 73 short (`python3 -I regrow.py main`; my
measure: `*.rs` under `tests/` or named `tests.rs`). Before the line was written
the event had already happened several times by the same measure, for example
daemon 28,717 to 28,442 on 2026-11-18, back by 2026-11-25; #600 itself says
earlier reductions did not hold. Tonight's unpushed 31e5e2925 takes the CLI's
from 35,604 to 23,855, a new and much larger mark to watch.

## The counts asked for

By my reading of each line; the soft ones are marked.

- **Name an event at all: 23 of 31.** The other 8: five refusals with no trigger
  (daemon 56, 60, 63; process 43, 44) and three whose words name nothing that
  could be seen to happen (daemon 59, 61, 62). Of the 23, six are soft, a need or
  a cost someone must judge: daemon 54, 64, 65; network 39; plans 19, 22.
- **An existing record would hold the event with nobody writing it for this
  purpose: 8.** network 41 (journal, and a live driver stops at a 429); plans 21
  (journal); plans 19 and 20 (run ledger); process 41 and 42 (git); daemon 55
  (`release.yml`); store 34 (the source). None raises a flag: no label, test or CI
  job names any of these lines. All 4 that fired are among these 8.
- **Only the owner could notice, or a user who writes to him: 8.** daemon 53, 57,
  58, 66; store 35, 36, 37, 38.
- **The other 7** (daemon 54, 64, 65; network 39, 40; plans 22; process 45) could
  be noticed by a session but have no record that would hold them.

## Not read, not checked

- The owner's real store, so not the size of its `derived` folder.
- The text of closed issues, except about 20; I searched the rest by title.
- `SEAT-LEDGER.md` beyond its last 12 rows; ledger rows before 2026-11-17 by
  pattern only.
- Journals not on this disk. None of the 2026-12-12 and 2026-12-13 live runs'
  journals are here, so "no 429" and "no duplicate" for them rest on the ledger.
- Nothing was built or run. Each "true" means the names and code I looked up
  exist, not that every number in the line was re-derived.
- The triage file was not opened.

## Patterns (mine)

- The four that fired are all in lines a record could have shown. The eight that
  need a user's report are quiet, and there is no outside reporter yet, so their
  quiet says little.
- When plans:20 fired, the ledger row described the workaround in full and nothing
  led from there to the line. The same is true of #635 tonight.
- A line's facts drift as well as its trigger: store:35 names a remedy the code
  stopped giving 26 days ago, and store:34's reason was not whole when written.
