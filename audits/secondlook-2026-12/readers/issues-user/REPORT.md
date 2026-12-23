# issues-user: the 35 issues that wait on a user's report or a seat

Read at about 00:15 to 00:21, 2026-12-23. Tree: `origin/main` in the worktree
and `main` at `99f139264`. Commands run from the worktree. `D` below is
`runs/overnight-2026-12-22/secondlook/data`.

## The count

`python3 -I <my folder>/dump.py | head -1` gives **35**: `trigger:user`
33, `trigger:seat` 2 (#159, #390). As expected.

| Verdict | Count | Issues |
| --- | --- | --- |
| fired | 3 | #431, #503, #635 |
| overtaken | 4 | #182, #518, #519, #521 |
| cannot tell | 2 | #4, #23 |
| no event named | 3 | #390, #584, #632 |
| not fired | 23 | the rest |

No verdict of "fired" rests on an outside user. #431 and #503 fired on
the second half of an "or"; #635 waited on a study that finished
tonight.

## Who could have reported (question 4)

- Every issue in the repository is by the owner's login: 607 of 607
  (`gh issue list --state all --limit 700 --json author`, grouped).
  No issue has ever carried `needs-triage`, which the bug form puts on
  each outside report (`.github/ISSUE_TEMPLATE/bug.yml:3`;
  `gh issue list --state all --search 'label:needs-triage'` is empty).
  One discussion exists, the owner's.
- Of 901 issue comments, 891 are the owner's login, 9 dependabot's and
  1 a stranger's: on #104, 2026-11-02, someone offering their own MCP
  comparison tool, reporting nothing met in Acquisition
  (`gh api repos/smallcatlabs/acquisition/issues/comments --paginate`,
  logins counted).
- Sessions file through the owner's login, so the author field cannot
  part the owner as a user from an agent.
- The one release is `v1.0.0-alpha.1`, 2026-10-22. Its archives count
  29 downloads, 14 of them the Windows one
  (`gh release view v1.0.0-alpha.1 --json assets`). How many of those
  were people nothing says; at least one was a department of tonight (`release/a1`).
- That release holds no desktop window: its `Cargo.toml` lists eight
  crates and the window's first commit is `6ef559555`, 2026-11-28.
- People do report on the older C++ app: 57 of `acquisition-qt`'s
  issues are not by the owner's login (one of them is a bot's), two by
  people since 2026-10-22. The kind of person exists there, not here.
- `audits/meta-2026-11/reports/product-frame.md` (2026-11-25) already
  said that `trigger:user` "has drifted to mean 'imagined user'" and
  that such parks "can never fire as things stand". My counts above
  are my own and agree.

**How many wait on a person who does not yet exist here.** I sorted all
35 by what their own text says could start them:

| What could start it | Count | Issues |
| --- | --- | --- |
| Only a user's report, or a user meeting it | **12** | #39 #311 #364 #415 #427 #428 #455 #457 #487 #502 #583 #633 |
| A user, or something else as well (a seat, the owner, a step, another change) | 7 | #29 #31 #40 #177 #431 #503 #631 |
| The owner's asking, and nothing else | 2 | #28 #263 |
| The owner's act or ruling, or the thing met | 2 | #5 #23 |
| The thing met in use, by nobody in particular | 3 | #4 #24 #41 |
| A seat | 1 | #159 |
| Nothing named | 3 | #390 #584 #632 |
| Nothing left, by the issue's own words | 3 | #518 #519 #521 |
| The window's refresh; a study | 2 | #182; #635 |

So **12 of 35** wait only on a kind of person who, on the evidence,
does not exist for this program: nobody outside has reported anything.
If the owner counts as that user the number falls, and that is the
lead's to judge. Three cannot be reported from any release, whoever
the person is: #427 and #428 (the window), and #487 (a sum of several
values, `768933d45`, 2026-12-07). #311 needs the owner's ruling as well as
the user, #364 a person who used alpha.1 and renamed their account.

**Would anything but a reader notice?** For most, no. The daemon
sends no telemetry, and an outside report would arrive as a new issue
labelled `trigger:user` and `needs-triage`, which nothing joins to the
one already waiting. The column "Would a record show it?" below says
where one would.

## The table

"Still there" is read from the code on `main` at `99f139264`, not run.

| Issue | Waits on, in its words | Verdict | Sure? | Evidence | Still there? | Would a record show it? | Triage: blocked by | Agree? |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| #4 hash-only artifact | "A false match from file identity seen in use, or a second install location on one machine. Neither has been met." | **cannot tell** | likely | below | yes: `same_file_as` first, `client/src/artifact.rs:153` | no; a false match says "same file" and looks right | outside event | yes |
| #5 elevated daemon | "The owner ruling elevation a boundary, or an elevated daemon met in use" | not fired | likely | no comment since 12-13; no "elevat" in `RUN-LEDGER.md` or `SEAT-LEDGER.md` | yes: no integrity label in the crates | no; I found nothing that reports elevation | outside event | yes |
| #23 bulk-exchange list | "The owner pricing a non-currency item by ratio, or a manual price landing on a stack in a public tab named for a ratio price" | **cannot tell** | sure | below | yes: no code reads the file | only his own annotations file | outside event | yes |
| #24 price row history | "A 'since' question in real use …, or a conflict whose resolution needs more than two writes' history" | not fired | likely | no such words in the pricing seats' reports (league, answer-facts, readiness) or later comments | yes: no history in `annotations.rs` | no | outside event | yes |
| #28 currency over time | "The owner's asking. Not met." | not fired | sure | no later word of his; what it needs recorded is built (#574 closed 12-16, C230) | yes, no verb | his comment | outside event | **no** |
| #29 name to id for a price | "a user or a seat run that stumbles on finding a tab's id before pricing it" | not fired | likely | the logged pricing seats found a tab with one `tabs` call and went on (answer-facts `calls-cli-2.csv` 62, league `calls-cli-2.csv` 60) | yes: ids only in `CLI-REFERENCE.md:734` | a seat's `calls.csv` | outside event | yes |
| #31 a unique's variant | "The owner's answer to the seat's question OQ2 …, or a user asking which variant an item is" | not fired | likely | the last word found is "stays", 2026-10-13 (`parks.tsv:59`) | yes | his comment | outside event | yes |
| #39 never fetched beside the total | "An alpha user misled by a total over a mostly never-fetched tab type" | not fired | likely | nobody reported it. Tonight's policy left his map and unique tabs out, so his own store now has the shape; the player study foresees it (decision 2) but did not meet it | yes: no tab-type column in `categories-v1.toml` | no | outside event | yes |
| #40 one explain for a zero | "a seat run or a user that spends several calls explaining a zero term by term" | not fired | likely | no `explain` in any logged seat call since the alpha (league, answer-facts, readiness); page and window seats log no calls | yes: `explain_left_out`, `answer.rs:4194` | a seat's `calls.csv` | outside event | yes |
| #41 alternatives for a node | "A recorded question that `--explain` cannot serve" | not fired | likely | nearest is a trade seat before the alpha asking "what if I drop X", which explain served (`REPORT-mcp-opus-1.md:55`) | yes | no; no place collects such questions | outside event | yes |
| #159 describe by site group | "a seat that types a group name" | not fired | sure | every `describe` call in the committed seat logs listed; none names a site group. No seat at the CLI or MCP since 2026-11-04 | yes; its "`acq web`'s describe page" is gone (`31e5e2925`) | a seat's `calls.csv` | outside event | yes |
| #177 dashboard and list whole | "A user or a seat meeting either; the dashboard half also on the owner's ruling" | not fired | sure | bound 64 MiB (`protocol.rs:80`). Tonight's ledger reached job 437, about 150 kB at the issue's 339 bytes a row; its largest `dash --json` in a seat log is 59 kB | yes, `server.rs:474` | yes: the daemon answers `internal` in fixed words | outside event | yes |
| #182 `acq web` pages | the pages stay "until the desktop window refreshes an account from the window (#575)" | **overtaken** | sure | below | no: the pages are deleted, unpushed | the commit | another issue (#582) | yes |
| #263 related values unasked | "The owner's use of the window's value table, and his word that he wants this" | not fired | sure on his word | he sat tonight in a 49-item mock with the table on screen; nothing he said is about columns. Whether that was "use" I cannot tell | yes | his comment | outside event | **no** |
| #311 unidentified unique | "Both of these …: a user who meets it, and the owner's ruling on a source" | not fired | sure | neither. It is not rare: 76 unidentified uniques among his 21,292 PoE1 items (note 1) | yes | no; a search that misses says nothing | outside event | yes |
| #364 facts file left by a rename | "Who can meet it: a user of `alpha.1` who renamed their account at GGG before upgrading. Nobody is known to have." | not fired | sure | no report | yes: nothing found that looks for one | no; the file is silent | outside event | yes |
| #390 `leagues` needs `stored: true` | names no wait; label `trigger:seat` | **no event named** | sure | below | yes: `params.rs:247`, a required `bool` | an MCP seat's log | nothing | yes |
| #415 alternate art | "A user who asks for it." | not fired | sure | window and page seats listed it among dead lines (`desktop REPORT-2.md:268`), and the player study counted it; none asked for it. 57 of his PoE1 items have "alt" in the icon's file name (note 1) | yes: `unsupported`, same `says` | no | outside event | yes |
| #427 places and leagues alike | "A user's report" | not fired | sure | below: met three times, by agents | yes: `leagues` keeps the name alone; no CSS rule for a place's kind | no | outside event | yes |
| #428 By Tab order | "A user's report" | not fired | sure | his words tonight do not touch it; the player study knew it from this issue | yes: a value's `said` is `None`, `columns.rs:407` | no | outside event | yes |
| #431 window's small faults | "A user's report, or a step in the same code" | **fired** (the second half) | sure | below | yes, all seven as code | `git log` on the files | outside event | **no** |
| #455 grouped plan view | "A user whose plan's default view is long or unclear at a large account" | not fired | likely | tonight's 333-request apply kept no plan view, so nothing shows how it read (`download/`) | yes: `LIST_UP_TO`, `pages_awaiting`; the page's copy of the notes is gone | no | outside event | yes |
| #457 block known to one world | "A user's report." (his word: "leave it") | not fired | sure | no block in tonight's 402 answers, all 200 or 204 | yes: a file a world, `world.rs:423` | in part: `closures.json` in each world | outside event | yes |
| #487 two slips in one sum | "when someone meets it" | not fired | likely | no report | likely; I read no maker line by line | no | outside event | yes |
| #502 damaged queue file | "When a user's queue file is found damaged. Until then, nothing." | not fired | sure | no report | yes: `maybe_finish_parent` still recurses | in part: the start-up log | outside event | yes |
| #503 request list copied whole | "The owner's ruling …, not asked yet"; "When someone reports the daemon's memory …, or when the protocol's job shape is opened for another reason" | **fired** (the last clause) | likely | below | yes: no `RawValue` in the crates | `git log` on `job.rs` | outside event | **no** |
| #518 "next starts in" | "Nothing. The second way is taken." | **overtaken** | sure | below | yes: `queue.rs:164`, `jobs.rs:599` | the owner's comment | nothing | yes |
| #519 diagnose and a closure | "Nothing from the owner. His word, 2026-12-12: 'to the store'." | **overtaken** | sure | below | yes: only `rails_on_disk` is read, `diagnose.rs:244` | the owner's comment | nothing | yes |
| #521 "invariant 3" in a message | "Nothing. The owner's word on the cap …: 'constant'." | **overtaken** | sure | below | yes: `kinds.rs:1138`, `daemon_cmd.rs:222`; the pages' copies are gone | the owner's comment | nothing | yes |
| #583 landing in another's file | "waits for a report that someone met it" | not fired | sure | no report | yes: `with_store` compares no id | yes: the next read refuses in words | outside event | yes |
| #584 a reading drops conditions | names no wait; label only | **no event named** | sure | below | likely: no later commit names it | no | outside event | **no** |
| #631 line break in a name | "a report of a name that broke a line, or … the next step that adds a text renderer of names" | not fired | sure | tonight's real listings, 415 names: 0 control characters (note 2). Opened hours ago | yes: no escaping helper found | no | outside event | yes |
| #632 league-less character | names no wait; label only | **no event named** | sure | below | yes: `Asks::targets`, `place.rs:303` | the plan's "unknown characters" line | outside event | **no** |
| #633 Windows daemon over ssh | "A user's report of a daemon lost this way." | not fired | sure | no report; opened hours ago; the README says not to (line 92) | yes: `client.rs:2205` | no; the jobs just stop | not in it | – |
| #635 policy by type or name | "The player study's note" | **fired** | sure | below | yes: ids or "all" | the note's commit | not in it | – |

Note 1: counted by a script over `runs/overnight-2026-12-22/real/items-pc.jsonl`,
which another department made tonight from his store; I did not check
how. "Unidentified" is an item whose flags lack `identified` (438, 76
of them unique).
Note 2: the same kind of script over `download/tabs-Standard.json`,
`tabs-Covens.json` and `poe2-chars.json`: 356 + 51 + 8 names.

## Fired

**#431.** Seven small faults of the window wait for "a user's report,
or for a step that is in the same code anyway". Steps have been in that
code: since 2026-12-03, `page.css` has 10 commits on `main`, `ask.js`
9, `draw.js` 6 and `find.js` 2 (`git log --since=2026-12-03 --oneline
main -- crates/acquisition-desktop/src/page/<file> | wc -l`), from #579,
#580, #581 and #608 among others. All seven faults are still in the
code. One was on screen in the owner's sitting: the picture
`sitting-shots/ready-standard.png` shows each place's item count
standing under a cut-off "Stack Si…" head. He did not remark on it.

**#503.** Two sentences of the issue pull apart. It waits on the
owner's ruling, "not asked yet", and I found no sign it was asked
since. But it also says "when the protocol's job shape is opened for
another reason", and `e6ce0bfea` (2026-12-16, #559) did that: it added
a sixth job state and two fields to a parent's tally in
`acquisition-protocol/src/job.rs`. The fields of `JobInfo` itself, which
this issue would change, I did not see touched, hence "likely". Nobody
has reported the daemon's memory; tonight's 333-request apply left no
memory reading.

**#635.** The note exists: `f73d68d69`, 2026-12-22 23:43, on
`study/player`. It weighs what "everything" takes in (decision 2),
whether a new tab is kept without asking (6) and what a big account
re-reads (7). Those are the owner's to answer and he has not read it.
The person who met the gap is the owner, as a user, tonight.

## Overtaken

**#182.** `acq web`'s pages are deleted by `31e5e2925`, on `main` and
not pushed. The design had said the issue "would close at step 5",
which is #582. One part is not about pages: a job that names a tab by
its id. The issue says step 1's brief "takes it or files it"; #578's
history lists it under "Not in scope" with this issue's number, and I
found no issue that holds it apart from this one.

**#518, #519, #521.** Each says it waits on nothing. The owner answered
all three on 2026-12-12 (comments at 04:43 and 04:17 UTC on 12-13).
All three faults are still in the code eleven days later, all three
still say `trigger:user`, and none is on `roadmap/README.md` (searched
for each number: no line). #521's page copies went with `31e5e2925`.

## Cannot tell

**#4.** No false match is recorded, and one would not show itself. The
other half turns on what "a second install location" means. This
machine holds `acqd` in at least four places tonight: `target/debug`,
`target/release`, the kept copies under `runs/…/bin`, and an unpacked
alpha.1 archive. None is an install in the README's sense. Release
archives and tree builds also shared a machine on 2026-10-15
(`RUN-LEDGER.md:78`), before the issue said "neither has been met". What
would tell: the owner's or author's meaning of the phrase.

**#23.** Whether he has priced a non-currency item by ratio is in his
annotations file, which I may not read. No issue or ledger row records
it. What would tell: that file, or asking him.

## No event named

**#390.** Two readers met it before it was filed, and a golden shows an
agent being refused and trying again. The body names nothing further.
If the label means "a seat at the MCP", none has been held since the
issue opened on 11-28: the ledger's last MCP row is 2026-11-04.
**#584** and **#632** say who would meet them and wait on nothing in
words. Tonight's eight PoE2 characters all have a league.

## Met by someone, though not by the person named

- **#427**: the page seat of 2026-12-01, twice; and tonight an agent of
  the `real` department at the window over the owner's store. Its
  captures show a chooser of 9 leagues with no count of what each
  holds, and seven names used more than once among about 100 rows. His
  Standard listing has 20 names used more than once, one of them 31
  times. The owner did not meet it: his mock had one league and
  distinct tab names. A C++ app user reported a neighbouring trouble on
  2026-11-11 (`acquisition-qt` #234, tabs in folders not told apart).
- **#635**: the owner, tonight.
- **#311**, **#39**: his store now holds the conditions; nobody is
  recorded as having been caught by either.

## Against the triage (opened after the verdicts above were written)

`issue-triage.md` holds 33 of the 35; **#633 and #635** were filed after
it. I agree with what it says blocks 27 and disagree on six:

- **#431**: "outside event". Its own note says "or a step in the same
  code", and steps have been there (above).
- **#503**: "outside event". Its note names the job shape being opened,
  and `e6ce0bfea` opened it on 12-16. The owner's ruling is also owed.
- **#28, #263**: "outside event". Both wait on the owner's own word,
  which the triage's other value, "the owner", describes.
- **#584, #632**: "outside event". Their texts name no event. For #632
  the triage itself says only that the "label waits for a user".

On **#4** and **#23** I agree about what blocks them; the triage does
not say whether it has happened, and I cannot tell. On **#182** the
blocker it names, #582, is now built on `main`, unpushed. It also saw
that the "tab said by name not id" part may be filed nowhere else, and
I found the same.

## Not read, not checked

- Nothing was compiled or run; "still there" is code read by search and
  in part, never a behaviour seen. For #487 and #584 I did not read the
  code that makes the reading, only that nothing later names them.
- The owner's store, annotations and daemon log; so #23, #24 and #457
  rest on issues, ledgers and tonight's journal.
- The seats' reports and debriefs were searched for words, not read
  whole. The page and window seats logged no calls. Of the ledgers, I
  read `SEAT-LEDGER.md`'s rows and the end of `RUN-LEDGER.md`, and
  searched the rest.
- The governance study, beyond what `DEPARTMENTS.md` says of it.
- The other departments' work is unfinished; I looked at the `real`
  folder at about 00:17 and it may since hold more, #427 and #428 above
  all.
- Of the C++ app's issues I read the titles and part of #234 only.

## Patterns (mine)

- Where a wait has an "or", the second half is the one that fires, and
  nothing looks: #431 and #503.
- The label outlives the wait: #518, #519 and #521 were answered on
  2026-12-12 and keep a label that says to wait for a user.
- `trigger:user` covers at least four things here: an outside person, the
  owner's word, a thing met in use by anyone, and nothing named.
- Most of the "not fired" faults would leave no trace if met, so "nobody
  has reported it" and "nobody has met it" cannot be told apart.
