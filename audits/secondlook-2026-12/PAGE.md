# The page, first instance: night of 2026-12-23

What the owner reads before he approves the next run of work
(`audits/governance-2026-12/NOTE.md` on `study/governance`, Way 1).
Tree `926c75fcf`; programs, the copies kept at `1149a1881`; scripts,
this folder at this commit, `R=audits/secondlook-2026-12/readers`.

Each line says where it comes from. **Outside**: GitHub's records,
git, or GGG's answers as the daemon journals them; no session writes
these. **Ours**: a session's script over text sessions write.
**Judged**: one reader's reading, named. A challenger bent every line
of this page's first draft (`challengers/page/REPORT.md`); what it
could move without the thing moving is gone or is marked.

**1. A new player** (a mock world; the honest form is a person)

- Ours. The window: sign-in takes 2 clicks, then no click leads on.
  The page leaves the player with a paragraph that sends them to a
  terminal. `python3 $R/firstrun/window_walk.py NEWDIR | grep -A2 CLICKS`
- Ours. The terminal: the tool's answers stop naming a next step
  just after sign-in; 11 commands to a first item, as this script
  counts them. `bash $R/firstrun/walk.sh NEWDIR`
- Judged (`$R/firstrun/REPORT.md`). Walked by a person: you, 12-22.
  By anyone else, or on GGG's real sign-in page from the window, or
  from a browser download on macOS: never on record.

**2. Real requests to GGG**

- Outside. Answered 429: 0, and recognised as a Cloudflare block: 0,
  in the 6,399 requests with a journal on this machine.
  `python3 -I $R/counts/journals.py`
- Ours. About 1,157 more rest on the run ledger's words alone.
  `python3 -I $R/counts/ledger.py`
- So what the daemon does after a 429 or a block has only ever run
  against the mock.
- Judged (`$R/promises/REPORT.md`). No driver has verified a live
  run since the limiter changed on 12-21. Last night's 402 requests
  (all 200 or 204, `python3 -I $R/counts/tonight.py`) were your own
  use: no driver, no ledger row.

**3. Outside the project** (all from GitHub)

- 62 days since the one pre-release. People outside who have opened
  an issue, a pull request or a discussion: 0. `bash $R/counts/releases.sh`
- CI on `main` since 12-09: Linux gate 10 red, 103 green; Windows
  gate 5 red, 113 green; the weekly run 1 red, 2 green. A re-run
  hides a red. `gh run list --branch main --limit 1000 --created '>=2026-12-09' --json workflowName,conclusion`

**4. Chosen by you and not built** (judged, from the issues' own
comments; none has had a place on the road since you answered)

- 12-12: a search made from an item (#30); copy an item as the
  game's text (#324); the job list's "next starts in" (#518); what
  `acq diagnose` says of a block with no daemon (#519); a blocked
  job's message (#521). Eleven days and 62 step closes since.

**5. Gaps a new player meets in the first hour** (judged: the rule
of ranking is mine, and under another the list is the window
forgetting what you set; `$R/gaps/REPORT.md` holds all 133)

| When | The gap | Who accepted it | Met by |
| --- | --- | --- | --- |
| Minute 0 | macOS refuses the archive a browser downloads; Windows warns; no installer | you, 10-20 | nobody on record |
| Minute 2 | after sign-in the window cannot fetch: a terminal, 4 commands | you, 12-16 | the pages, 11-08 (#189); you, 12-22 |
| Minute 1, PoE2 | characters' gear only | the README, 10-19 | the player study |
| First update | one click is one round: 2 or 3 clicks to every item | you, 12-16, "asked after the first sitting" | the player study |
| First search | the query box has no help; `life` does not find total life | nobody: filed 11-28, 12-01 | seats, 12-01 |
| A large account | tabs chosen by id or all | 09-01; you asked for the fix on 12-22 (#635) | you, three times |

**6. Promised looks not made** (judged, `$R/promises/REPORT.md`,
each with its evidence there)

- A blind agent at the window after each of its steps: 0 of 8.
- A blind agent at the CLI or the MCP after a change to what an
  agent meets: none since 11-04.
- The guard on serious findings at a first review: read 12-22, risen
  from 0.98 to 1.61 a review; the read that would explain it (#442)
  is not made.
- Mutants that time out and count as caught: 181 of 677, unread
  (#391).

**7. Waits whose event has come, unrecorded on the item** (judged
twice: ten readers, then a challenger; `challengers/fired/REPORT.md`)

- Declined "until", and the until came: policy filters by tab type
  (now #635); retiring the pricing reference copy (`ddce2c2ea`); a
  gate check that counts reviews (`710a390f7`).
- Small faults a player could meet, each waiting on "the next step
  that touches it", which came and went: #290, #367, #431.

**8. Never used** (judged, `$R/unheld/REPORT.md`)

- Never run by a person, a blind agent or a real run on record:
  `store backup`, `store restore`, `auth logout`, `accounts forget`,
  `policy clear`.
- The gate's `trade` stage has refused nothing, at a desk or in CI.

**9. Size, as raw figures and their change, no ratio**
(`python3 -I $R/counts/sizes.py <commit>`)

| | `926c75fcf` | `0d7e80e3c`, `acq web` removed |
| --- | ---: | ---: |
| Product lines | 141,333 | 128,748 |
| Test lines | 216,849 | 198,638 |
| Rulings | 181 | 179 |
| Entry file and rulings, bytes | 199,781 | 197,045 |
| Checks and their breakers, bytes | 450,613 | 450,454 |
