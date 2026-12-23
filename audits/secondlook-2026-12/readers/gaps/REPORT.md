# Accepted gaps: where they are recorded, who accepted them, who meets them

Reader `gaps`, night of 2026-12-22/23. Read at `origin/main` in the
`acquisition-secondlook` worktree; programs are the kept copies built at
`1149a1881`. Not ranked, and nothing here says what should be fixed.

## 1. The numbers

From `python3 -I rows.py counts` (the rows are my hand-made list; the
script only counts them), unless another command is given.

| | |
| --- | --- |
| Gaps a person or an agent would meet | 133 rows |
| Accepted on record: by the owner 35, a session 45, a reviewer 2 | 82 |
| The owner chose a fix and it is not built | 7 |
| Filed or noted, and nobody on record accepted it | 44 |
| Of the 82 accepted: looked at again for itself | 21, and 2 more were closed |
| Of the 82: only re-read in a sweep of all open issues | 10 |
| Of the 82: no second look found | 49 |
| Still present: yes 80, not checked 46, no 2, going with `acq web` 5 | 133 |
| Rows where I found nobody who has met it | 60 |
| Rows I tried myself in a mock world tonight | 20 |
| Contributor-only gaps, left out of the table | 30 at least |

- **"Looked at again"** means the gap itself was reconsidered after the
  date it was accepted. The other readers and departments of tonight
  count only where the row names them.
- **Contributor-only, 30:** 29 of the 64 "Not doing" lines (daemon 11,
  frontends 4, network 2, pricing 1, process 5, search 3, store 3), and
  #530. The split is my reading of each line. The 64:
  `awk '/^## Not doing/{p=1;next}/^## /{p=0}p&&/^- /' decisions/*.md | wc -l`.
  Contributor work that is merely open is not counted.
- **No outside person has met any of these on record.** Every sighting
  below is the owner, a blind seat, a session or a reader.

## 2. Where accepted gaps are recorded: 14 kinds of place

No one place lists them, and none of the 14 points at all the others.

1. "Not doing" at the foot of `decisions/*.md`: 64 lines, 35 of them user-facing.
2. Open issues: 68 of the 114 open are named in the table.
3. Closed issues: "Taken under delegation" (#361, #482, #488, #530 accept a gap) and those closed as not planned.
4. `README.md`: "Known gaps", "What it does not do", and caveats in Install, The window and Before the first command.
5. `CLI-REFERENCE.md` and `MCP-REFERENCE.md`: "not built", "PoE1 only".
6. `acq search --describe`: what is refused by name, and six stated limits.
7. `crates/acquisition-search/reference/trade-catalogue-v1.toml`: 34 of 151 rows `unsupported`.
8. Briefs, "Not in scope" (`roadmap/briefs/`). **Deleted at the step's close.**
9. Saved reviews, "Cases the brief accepts" (`roadmap/reviews/`). **Deleted at the close.**
10. Close and commit messages: "Known and left", "Known and kept", "Left open", "Not taken". 225 commits since 2026-10-22 have such a paragraph (`closes-left.py`; many are about tests, not users).
11. Seat records: `SEAT-LEDGER.md`, and the fates "kept", "later" and "no fault" in `audits/*/seat/README.md`.
12. The release notes and README of `v1.0.0-alpha.1`.
13. The owner's decisions papers (`roadmap/briefs/desktop-refresh-decisions.md`).
14. `SURFACES.md`, for sources not registered.

Two more shape the lists and hold none: `roadmap/briefs/REVIEW-PROMPT.md`
tells a reviewer that a case the brief accepts "is no finding" (since
`1e09ae19e`, 2026-12-10), and `TEMPLATE.md` asks for a "Not in scope".
`REVIEW-CHECKLIST.md` (searched, not read whole) and the tail of
`RUN-LEDGER.md` hold no accepted gap I could see.

## 3. The table

Dates are 2026, month-day. "Mine" is what I saw tonight; section 4 has the
commands. "Nobody found" means none in what I read. A quoted wait is
judged in COMMON.md's words. "Not checked" means the record says the gap
stands and I did not confirm it at the tool or in the code; "yes" rests on
my own run, tonight's readers, or a record that still stands today.

| | Gap | Where recorded | Accepted by, when | Looked at again | Who meets it, when | Met by whom so far | Still present |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W1 | After sign-in the window cannot get a first item: the sync policy is set only at a terminal | #189 (11-08), #302 (11-21), #480 (12-07), #576, `roadmap/briefs/desktop-refresh.md` §3, #581 brief, its reviews and close `805db258b`, README "The window" | owner: 12-16, #576: "a person with no policy meets the terminal once", "yes, let's do this" | real: the owner's sitting 12-22; player study | New player, first ten minutes, right after sign-in | Owner 12-22 (#302, comment 12-23T04:10Z: "I actually wasn't able to figure out if I needed to run a command line"); seat of 11-08; player walk; first-run reader; mine (`demo.txt`, `acq policy`) | yes |
| W2 | The window offers no league the store does not hold, so none after a first sign-in | `desktop-refresh.md` §3; README | session: 12-16, in the design | real: player study | New player, after sign-in | Player walk | yes |
| W3 | One click on Update is one round; new tabs, then substashes, need more clicks | 578 briefs "Not in scope"; `desktop-refresh-decisions.md` item 3 ("Asked after the first sitting"); 578-round reviews | owner: 12-16, #576: "one round a click" | real: player study | New player, first Update; anyone with map or unique tabs | Player walk (two clicks). At the terminal the same two rounds: `demo.txt`. Not in tonight's download: each league ended in one round, map and unique tabs left out. Wait to ask him again: **fired** (sure), the sitting was 12-22 | yes |
| W4 | Progress names the account by its long id | close `cc7541aba` "Known and kept" (12-16) | session: 12-16, close message | real: player study | Everyone who updates, window or terminal | Player walk (shot 11); tonight's download log; mine: `job 2 (00000000-…): 0/2 done` | yes |
| W5 | Signed out, the refusal names the account by id; window and MCP sentences name terminal commands | #589 (12-16) | nobody: filed, waits | sweep: comments to 12-23 | Daily player when a login lapses; agent at the MCP | Player walk (shot 13) | yes |
| W6 | The window always opens on "Choose a league"; nothing is remembered | `decisions/frontends.md` "A remembered default realm or league" (11-20) | owner: 11-20 (`d8852684b`), "until a user reports" | real: reworded 12-21 (C235); player study asks again | Daily player, every launch | Player walk | yes |
| W7 | No main or default account; with several accounts the window opens on Sign in and the CLI refuses until one is named | Not doing (11-11); #612, #618 | owner: 11-11 (`69602ff14`) | real: #612, #618; `acq accounts forget` built 12-22 | Anyone with two accounts, every launch | Owner (#612, 12-22); mine, CLI half: "2 accounts are known and one is to be picked" | yes |
| W8 | A window keeps its account though another signs in | #581 brief decision 9, reviews | session: 12-22, brief | none | Two accounts | nobody found | yes |
| W9 | No logout, account switch or daemon stop in the window; no page restarts the daemon or clears a halt | `desktop-refresh.md` §3; #581 brief; Not doing (11-20) | owner: 11-21 for the halt line; a session's design 12-16 for the rest | none | Anyone who wants to leave, or is halted | nobody found | yes |
| W10 | A login made at a terminal while the window waits is taken for the window's own | #581 close, known and left; #617 | session: 12-22 | real: #617 closed 12-22, part mended | Terminal and window used together | nobody found | not checked |
| W11 | `--no-window` shows the login link and opens it nowhere | #581 reviews; `acq-desktop --help` | reviewer: 12-22 | none | Over ssh, or no Chromium browser | help text read by me | yes |
| W12 | No update on a timer | `desktop-refresh-decisions.md` 9 | session: 12-16, in the design: "Asked only if a sitting asks" | none | Daily player | nobody found. Wait: **not fired** (likely) | yes |
| W13 | No picking of tabs, no one tab first, no reordering, no jobs view | #13 (10-22), #575, `desktop-refresh.md` §3 | owner: 12-16, #576: no ticked tabs; the rest is the design's | real: owner 12-22, "Keep 13 open, please" | Large account, during a long update | Owner asked to keep it open; no report of meeting it | yes |
| W14 | A refresh begun and ended elsewhere between two looks is not shown; one held is not shown until its first tab lands | #580 brief, reviews, close `ccc0e7310`; README | session: 12-22 (#580) | none | CLI or agent beside an open window | nobody found | not checked |
| W15 | Rows move under the reader when a tab above changes | #579 brief, three reviews; README | session: 12-22 (#579), "leaves to a sitting" | none: a sitting came 12-22, no word of it | Reading during an update | nobody found | not checked |
| W16 | Finished-refresh reports pile up until dismissed | #580 reviews | reviewer: 12-22 | none | Long session | nobody found | not checked |
| W17 | A click whose connection drops may leave its refresh out of the bar | `d6164e655` | session: close message | none | Rare | nobody found | not checked |
| W18 | Focus falls back after Try again | `433baba08` | session: close message | none | Keyboard user | nobody found | not checked |
| W19 | If the daemon stops mid-refresh the window waits on and points to a terminal | #588 (12-16) | nobody: filed; on the road | none | Anyone, rare | the builder who filed it | yes |
| W20 | Saved searches and a pasted trade search are not in the window | Not doing (12-15) | owner: 12-15 (`5fc9a20b8`), "until a sitting … asks" | none | Trader, first week | nobody found. Wait: **not fired** (likely): a sitting came, no ask seen | yes |
| W21 | No finder for an item's name in the window | Not doing (11-30) | session: 11-30 (`8df1dd09f`), "until a sitting asks" | none | Daily player | nobody found. Wait: **not fired** (likely) | yes |
| W22 | The card shows no sockets, links, influence or worn slot, and leaves other fields undrawn | #424; W5 brief | session: 11-30 brief | sweep: 12-12, 12-15; owner's split "later" 12-02 | Daily player, first item opened | Both window seats 12-01 | yes |
| W23 | The query box has no help | #426 | nobody: filed; owner's split "later" 12-02 | sweep: the re-reads of all open issues, 12-12 and 12-15 | New player, first search | Both window seats 12-01 | yes |
| W24 | Places and leagues that share a name cannot be told apart; no counts | #427 | nobody: filed; "later" 12-02 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account | Window seats 12-01 | yes |
| W25 | By Tab orders within each place and does not say so | #428 | nobody: filed; "later" 12-02 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Daily player | Window seats 12-01 | yes |
| W26 | Keys cannot open or close a place | #429 | nobody: filed; "later" 12-02 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Keyboard user | Window seats 12-01 | yes |
| W27 | Seven small faults: no price on the card, a cut order arrow, a closed search cannot be undone, … | #431 | nobody: filed; "later" 12-02 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Daily player | Window seat, rerun 12-02 | not checked |
| W28 | Columns cannot be moved, widened or hidden; no counts on other search tabs; no copy of a search | W3, W3b, W4b, W4c briefs | session: 11-30 to 12-02, "Not in scope" | none | Daily player | nobody found | not checked |
| W29 | The card stays on an item the list no longer holds | window seat fate "no fault" (12-01) | session: 12-01 | real: noted again by the player study | Daily player | Seat 12-01; player walk | yes |
| W30 | The page is dead and silent if a script fails to load | #558 (12-13) | nobody: filed; waits on a red CI run | sweep: 12-15 | Rare | CI only | not checked |
| W31 | No button copies an item as the game's text | #324 (11-25) | ruled: 12-12, "put them in the card"; not built | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader | Owner, sitting of 11-24 | yes |
| W32 | No search made from an item in hand | #30 (10-22), #323 | ruled: 12-12, design accepted; not built | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader | Owner, sitting of 11-24 | yes |
| W33 | The table does not show a term's related values unasked | #263 (11-11) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Daily player | Owner raised it 11-11 | not checked |
| W34 | A price shows no age | #272 (11-12) | owner: 11-12, "Yes, leave it out" | sweep: the re-reads of all open issues, 12-12 and 12-15 | Seller | nobody found | yes |
| W35 | "Choose a league first" stays red after a league is chosen | #637 (12-23) | nobody: filed; waits to be built | none | New player, first Update | Player walk | yes |
| P1 | No PoE2 stash tabs: characters only | README Known gaps (10-19), alpha.1 notes, #475, CLI help | owner: 10-19 README; GGG offers none (owner, 12-12) | real: 12-12; the poe2 department tonight | PoE2 player, first refresh | Tonight's download (8 characters, 156 items); mine: "the stashes endpoints do not take realm poe2" | yes |
| P2 | A PoE2 item's class, category and totals are undecided | README; `--describe` limits; #27 | session: 10-19 README | real: the poe2 department tonight | PoE2 player, first search by category | Mine: `category=weapon` gives "0 matches · 7 undecided" | yes |
| P3 | PoE2 trade site not read; its links are refused | `decisions/trade.md` Not doing; catalogue `url.poe2` | owner: 10-20 ("yes to all"); 11-21 | none | PoE2 trader who pastes a link | Mine: "PoE2's trade data is parked" | yes |
| P4 | PoE2 currencies have no tags | #27 (10-22) | nobody: filed 10-22, from an earlier park | real: owner 12-12, neither wait fired | PoE2 seller | nobody found | yes |
| P5 | The window says nothing of the PoE2 limit before sign-in, and draws a PoE1 search form | player study §4 | nobody: noted, no issue seen | none | PoE2 player, first minute | Player study | yes |
| R1 | A policy names tabs and characters by id, or takes all: not by type or name | `decisions/plans.md` Not doing (09-01); #635 | session: 09-01 (`c6ca68fbb`); kept by owner's "yes to all" 10-20 | real: owner 12-22 (#635) | Large account, first policy that leaves tabs out | Owner; tonight's policy lists 300+ ids by hand. Wait: **fired** (sure). Mine: a type is refused with "data did not match any variant of untagged enum SelectionRepr" | yes |
| R2 | Tabs, then substashes, take a second plan and apply (no `--deep`) | Not doing (08-31) | session: 08-31 (`8363f8b82`); owner's "yes to all" 10-20 | none | Anyone with map or unique tabs, first refresh | Mine: after two applies, "7 requests more are planned now". Wait: **cannot tell** | yes |
| R3 | Two applies of one plan at once both send | Not doing (10-20); #576 | owner: 10-20; told again 12-16 | real: #576 | Agent and person together | nobody found; I did not search tonight's journal for duplicates. Wait: **cannot tell** | yes |
| R4 | Reports name tabs by id, not name | #182 fault 5; 578 briefs | session: 12-16 | sweep: 12-12 | Everyone, at the end of an apply | Mine: `acq jobs` shows `Standard/dump` | yes |
| R5 | A long plan lists past its bound and can hide how substashes divide | #455 (12-03) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account | not checked whether tonight's 291-tab plan did | not checked |
| R6 | A character the listing gave no league plans in the policy's realm | #632 (12-22) | nobody: filed; waits on a user | none | Rare | the session that filed it | not checked |
| R7 | Targets across leagues are refused without saying where each lies | Not doing (12-22); #629 | owner: 12-22, "keep the plain refusal" | none | Agent, large account | nobody found | yes |
| R8 | A league held but not in the policy must be named each time | README; `777d73e4f` | owner: 12-22 | none | Player in several leagues | nobody found | yes |
| R9 | A full refresh of a large account is slow, and shows only a repeated count | README "Before the first command" | session: 10-19 README; GGG's limit sets it | real: player study decision 5 (wording) | Large account, first refresh | Tonight: 333 requests in 52 minutes, one league's output 314 lines | yes |
| R10 | No budget of requests can be set at the window or CLI | #454; `decisions/network.md` Not doing | session: 10-20; #454 closed 12-15 | none | Large account | nobody found | yes |
| R11 | A selection plan does not note a league the fetched list lacks | Not doing (10-28) | session: 10-28 (`d28ba3591`) | none | Agent | nobody found | yes |
| R12 | A finished large apply's status is rebuilt whole each time | #503 (12-08) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account | nobody found | not checked |
| R13 | The end report says a route closed during it, whatever the closure | #290 (11-19) | nobody: filed | sweep: the re-reads of all open issues, 12-12 and 12-15 | Anyone after a block | nobody found | not checked |
| R14 | One request can be sent twice when a rename lands mid-refresh | #361 | session: 11-28, under delegation | none | Someone who renames their account | nobody found | yes |
| C1 | The job list comes whole on expand and on `dash` | #177 (11-05) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent, large account | nobody found | not checked |
| C2 | "next starts in" leaves out a job due now | #518 | ruled: 12-12, way chosen; not built | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent that polls | nobody found | not checked |
| C3 | `acq diagnose` with no daemon says nothing of a closure on disk | #519 | ruled: 12-12, way chosen; not built | sweep: the re-reads of all open issues, 12-12 and 12-15 | Anyone reporting a block | nobody found | not checked |
| C4 | A blocked job's message says "invariant 3" | #521 | ruled: 12-12, way chosen; not built | sweep: the re-reads of all open issues, 12-12 and 12-15 | Anyone blocked | no block tonight | not checked |
| C5 | `acq auth logout` cannot log out with no daemon | #621 (12-22) | nobody: filed; on the road | none | Daily player, any time idle | Mine: "daemon is not running (a job command or `acq auth` starts one)" | yes |
| C6 | A diagnosis shows an account's old name after a rename | #623 (12-22) | nobody: filed; on the road | none | Someone who renamed | nobody found | not checked |
| C7 | A second real daemon is refused with no reason | #636 (12-23) | nobody: filed | none | Two worlds at once | the session that filed it | not checked |
| C8 | `--json` is indented, about twice its needed size | #387 (11-28) | nobody: filed; waits on a second consumer | sweep: 12-15 | Agent, every call | cold readers of 11-28 | not checked |
| C9 | MCP `leagues` requires a field with one legal value | #390 (11-28) | nobody: filed; waits on a seat | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent, first call | two readers, 11-28 | not checked |
| C10 | MCP `apply_plan` text says a check is made that is not | #499 (12-08) | nobody: filed | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent | nobody found | not checked |
| C11 | `life` does not lead to `pseudo.total_life` | #392 (11-28) | nobody: filed | sweep: the re-reads of all open issues, 12-12 and 12-15 | New player or agent, first search | cold readers 11-28; mine: `life` offers class, name, text and line; `life>=90` offers `level`, `links`, `site` | yes |
| C12 | A zero answer is explained one term at a time | #40 (10-22) | nobody: filed; waits on a user | sweep: 12-15 | Agent | seat of 10-18 | not checked |
| C13 | No alternatives offered for one part of a query | #41 (10-22) | nobody: filed; waits on a user | sweep: 12-15 | Agent | nobody found | not checked |
| C14 | Never-fetched places are not narrowed to the query's category | #39 (10-22) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account | Mine: "counted over every location in the realm … whatever the query asks" | yes |
| C15 | `--describe` has no groups of the trade site's kind | #159 (11-01) | nobody: filed; waits on a seat; shape is the owner's | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent | seat, 11-01 | not checked |
| C16 | A suggested reading can be refused in turn, or drop the group's other bounds | #487, #584 | nobody: filed; waits on a user | sweep: 12-15 (#487) | Agent, mistyped sum | builders who filed them | not checked |
| C17 | An offer's `request` differs in type by surface | Not doing (12-12); #388 | owner: 12-12, leave it | none | Agent author | one reader, 11-28 | yes |
| C18 | A stale range prints with equal ends, `13h–13h` | Not doing (11-05) | session: 11-05 (`ddef49802`) | none | Anyone | not seen tonight. Wait: **cannot tell** | not checked |
| C19 | Names with control characters print raw | #631 (12-22) | nobody: filed; waits on a user | none | Rare | nobody found | not checked |
| C20 | The saved list cannot tell a form search from a pasted one | #326 (11-25) | nobody: filed | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader | seat, 11-25 | not checked |
| C21 | A reason inside a search answer has words but no kind | #628 (12-22) | ruled: 12-22, "add it with that design, not before" | none | Agent author | nobody found | yes |
| C22 | A mistyped account is refused with the kind `not_logged_in` | seat fates "kept" (C121) | session: 10-27 | closed: the kind is now `unknown_account`; commit not traced | Agent, typo | at least three seats, 10-27 to 11-04; mine: refused as `unknown_account` (`demo3.txt`, `demo4.txt`) | no |
| C23 | A job verb with no login starts a daemon and then refuses | #6; seat fates (C3) | owner: 10-30, closed; "Reopen on a user's report" | none | New player | three seats; mine: "a daemon was started for this command and runs until idle" (`demo3.txt`) | yes |
| C24 | A price's revision outlives its clear | seat fates "kept" (C35) | session: 10-27 to 11-04 | none | Agent that sets prices | seats | not checked |
| C25 | `eta_seconds` is null until limits are learned | seat fates "kept" (C40) | session: 10-27 to 11-04 | none | Agent, first refresh | seats | not checked |
| C26 | Job verbs print raw JSON where other verbs print text | seat fates "kept" (C53) | session: 10-27 to 11-04 | none | Person at a terminal | seats; mine: `acq characters` prints JSON (`demo3.txt`) | yes |
| C27 | `auth --no-browser --json` prints two documents | seat fates "kept" | session: 10-27 to 11-04 | none | Agent, first login | seats | not checked |
| C28 | `--rebind` and `show --basis` are listed and refused | CLI and MCP references; `--describe` | session: on or before 10-12 | none | Agent reading the help | Mine: "not built: rebind (waits for a consumer that asks)". Wait: **not fired** (likely) | yes |
| C29 | No whole export of the derived lines | Not doing (09-17) | session: 09-17; owner's "yes to all" 10-20 | none | Agent, analysis | nobody found | yes |
| C30 | No one stream of changes over facts and prices | #25 (10-22) | nobody: filed; waits on a second consumer | sweep: the re-reads of all open issues, 12-12 and 12-15 | Agent that watches | nobody found | yes |
| C31 | No queue screen in the terminal | Not doing (09-09) | session: 09-09; owner's "yes to all" 10-20 | none | Terminal user | nobody found | yes |
| C32 | A shape error in a policy names no field | no record found | nobody: found by me; not on any list | none | New player who hand-edits a policy | Mine, as in R1 | yes |
| T1 | A pasted trade search leaves out clauses: 34 of 151 catalogue rows are not run | `trade-catalogue-v1.toml` (10-15) | session: 10-15 (`cc7f07da7`) | real: rows moved by later steps and sittings | Trader, by the filter used | Mine: "PARTIAL — 1 clause not run" | yes |
| T2 | Alternate art cannot be asked for | #415 (11-30); T1's table | owner: 11-29, leave it unrun | sweep: the re-reads of all open issues, 12-12 and 12-15 | Collector | Mine: "No item shows it; not run." | yes |
| T3 | An imbued gem cannot be asked for | #463 (12-07) | ruled: 12-12, "now"; not built at `1149a1881` | real: 12-12, 12-13 | League player | owner's counts, 12-07 | yes |
| T4 | A unique's variant is no field | #31 (10-22) | owner: 10-12, stays parked | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader | a seat's question | yes |
| T5 | An unidentified unique is not found by name | #311 (11-24) | owner: 11-24, "Yes, record them" | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader | a sitting at the trade site, 11-24 | yes |
| T6 | Link Groups with a maximum may count differently from the site | #481 (12-07) | nobody: filed; waits on a sitting | sweep: the re-reads of all open issues, 12-12 and 12-15 | Trader, rare | nobody found | not checked |
| T7 | "# additional X" is filed otherwise on the site | #610 (12-22) | nobody: filed | none | Trader | captures | not checked |
| T8 | Damage per second at 20 % quality can miss by a rounding | #47, #482; Not doing (12-07) | session: 12-07, under delegation | none | Trader at a bound's edge | nobody found | yes |
| T9 | A bound on a word-signed line may miss its opposite form | #46, #488; Not doing (12-07) | session: 12-07, under delegation | none | Trader | nobody found | yes |
| T10 | No affix type, tier or count | Not doing (09-17); `--describe` limits | session: 09-17; owner's "yes to all" 10-20 | none | Crafter | nobody found | yes |
| T11 | No search across two realms in one query | Not doing (09-18) | session: 09-18 (C96) | none | Player on two platforms or games | nobody found | yes |
| T12 | A query cannot be turned into a trade site search | Not doing (11-21) | owner: 11-21 (`22337d17d`) | none | Trader, agent | nobody found | yes |
| T13 | Base types naming no tier have no map tier | Not doing (10-16) | session: 10-16; owner's "yes to all" 10-20 | none | Mapper | nobody found | yes |
| T14 | Old wordings of retired mods are read as undecided or missed | Not doing (11-17); `--describe` limits "legacy" | session: 11-17 (`56b37ff16`) | none | Standard player, old items | not checked on the owner's Standard | not checked |
| T15 | League of origin is not known | `--describe` limits | session: on or before 10-12 | none | Standard player | nobody found | yes |
| T16 | A veiled mod reads as a placeholder | `--describe` limits; #634 | session: on or before 10-12 | real: GGG's change of 12-18, #634 | Crafter | session of 12-23 (#634) | yes |
| M1 | No market prices or feeds | README; Not doing (09-03) | owner: 09-03; "yes to all" 10-20 | none | New player who expects appraisals | nobody found | yes |
| M2 | The forum shop is never posted; a person pastes it | C120; README | owner: 10-20 | none | Seller; C++ app user | nobody found | yes |
| M3 | A price target is an id, not a name | #29 (10-22) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Seller at a terminal | Mine: `tab/pc/Maps` is taken with a note, though the tab's id is `maps` | yes |
| M4 | No history of prices or currency | #24, #28 (10-22) | owner: 12-12, #28 "still parked" | real: 12-15, recording ruled (#574) | Seller | nobody found | yes |
| M5 | No bulk ratio prices | #23 (10-22) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Bulk seller | nobody found | yes |
| M6 | No pricing of many at once | #48, #26 | nobody: filed; #26 folded in 12-15 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account seller | nobody found | yes |
| M7 | Shop render does not say what changed since the last post | Not doing (12-02) | session: 12-02 (`49ef63c0f`) | none | Seller, each repost | nobody found | yes |
| M8 | Prices of the C++ app cannot be brought over | Not doing (09-03) | owner: 10-12, waits on his ruling | real: 10-12, 10-20 | C++ app user, first day | nobody found | yes |
| I1 | macOS refuses a browser download; Windows warns; no installer or updates | README Install; Not doing (10-20); #477 | owner: 10-20, "until the owner reopens" | real: #477; the release department tonight | New player, first minute | release department's read; no person on record | not checked |
| I2 | Linux needs glibc 2.35 | README; Not doing (10-20) | owner: 10-20 ("yes to all") | none | Older distribution | nobody found | yes |
| I3 | On Windows a daemon started over ssh dies with the ssh session | #633; README; Not doing (12-22) | owner: 12-22, supervisor contract declined | none | Remote user | the session that filed it | not checked |
| I4 | An elevated Windows daemon serves unelevated clients | #5 (10-22) | nobody: filed; waits on a user | sweep: the re-reads of all open issues, 12-12 and 12-15 | Windows, rare | nobody found | not checked |
| I5 | Old responses are never pruned from the store | #43 (10-22) | owner: 12-12, "let's delay deciding this one" | real: 10-30, 12-12 | Large account, after months | nobody found | yes |
| I6 | The job file keeps every fetched body until a daemon starts | #389 (11-28), #501 | nobody: filed | sweep: the re-reads of all open issues, 12-12 and 12-15 | Large account | not measured on tonight's download | not checked |
| I7 | Forgetting an account leaves its files | Not doing (12-22), C237 | session: 12-22 (`9c9fc55a5`) | none | Two accounts | nobody found | yes |
| I8 | An account renamed under alpha.1 may leave its old facts file unfound | #364 (11-28) | nobody: filed; waits on a user | none | Upgrading from alpha.1 | nobody found | not checked |
| I9 | A file with a reserved name (`user.db`, `daemon.db`) is not migrated | Not doing (11-07) | owner: 11-07 | none | Upgrading, rare | nobody found | not checked |
| I10 | A login under an unreadable index binds by name | #622 (12-22) | nobody: filed; on the road | none | Damaged store | nobody found | not checked |
| I11 | A refresh lands in whatever facts file sits at the path | #583 (12-16) | nobody: filed; waits on a user | none | Copied stores | nobody found | not checked |
| I12 | A damaged queue file is not explained | #502 (12-08) | owner: 12-08, closing #500 | sweep: the re-reads of all open issues, 12-12 and 12-15 | Rare | nobody found | not checked |
| I13 | An intent file replaced by hand at the same revision is not noticed | #451; Not doing (12-03) | owner: 12-03 | none | Restores by hand | nobody found | yes |
| I14 | A block met in one world is unknown to another | #457 (12-03) | owner: 12-12, leave it until a user files | sweep: the re-reads of all open issues, 12-12 and 12-15 | Two worlds | no block tonight | yes |
| I15 | A stripped character shows 0 items | README Known gaps (10-19) | owner: 10-12 (`f4546bddb`), README 10-19 | none | Old characters | not counted in tonight's download | not checked |
| I16 | The daemon listens on this computer alone | Not doing (10-25) | session: 10-25 (`00e440d1f`) | none | Phone user | nobody found | yes |
| I17 | No going back: alpha.1 refuses a store the new build opened | release department note §1 (12-23) | nobody: noted, no issue seen | none | Upgrading from alpha.1 | release department's rehearsal | yes |
| I18 | In alpha.1, `acq policy set` replaces the whole policy | alpha.1 README Known gaps | session: 10-19, in the alpha.1 README | closed: `362294b3c`, 10-20 | Anyone still on alpha.1 | nobody found | no |
| G1 | A finished job at `acq web` does not say what it brought | #182 (11-08) | owner: 12-15, pages retired | sweep: the re-reads of all open issues, 12-12 and 12-15 | `acq web` user | seat of 11-08 | going with `acq web`'s removal |
| G2 | `acq web`'s table and cards are far from the trade site's look | #285 (11-18) | owner: 12-12, 12-15 | sweep: the re-reads of all open issues, 12-12 and 12-15 | `acq web` user | owner | going with `acq web`'s removal |
| G3 | No login or logout on `acq web`'s pages | Not doing (12-12) | owner: 12-12 | real: moved to the window, #581 | `acq web` user | seat of 11-08 | going with `acq web`'s removal |
| G4 | No item counts beside `acq web`'s league choice | Not doing (10-28) | session: 10-28 (`d28ba3591`) | none | `acq web` user | nobody found | going with `acq web`'s removal |
| G5 | No link to never-fetched tabs of other leagues; long form addresses | #194, #325 | session: 12-15, closed not planned | none | `acq web` user | seats | going with `acq web`'s removal |

## 4. What I ran

Four scripts: `demo.sh`, `demo2.sh`, `demo3.sh`, `demo4.sh`, with their
output in the `.txt` beside each. Every line there starts with the command
as given and ends with its exit status; long lines and answers are cut. All
ran against the mock, in worlds under this folder (`w`, `w2`). Nothing went
to GGG and the owner's store was not opened. I stopped each daemon and the
window; `pgrep -af secondlook/gaps` was empty afterwards.

- **A new account's path at the terminal** (`demo.sh`): login, `acq policy`
  ("no sync policy is set", with a command to copy), `policy set`, then two
  `refresh --apply`. The first apply brought no items, the second 30, and a
  third round of 7 requests was still planned.
- **PoE2** (`demo2.sh`): a policy with `tabs` is refused ("PoE1 only"); one
  with characters alone works, and `category=weapon` leaves all 7 items undecided.
- **One old seat fault is gone** (C22): a mistyped account now gets the kind
  `unknown_account`.
- **A wrong shape in a policy** (C32, R1) is refused with a message that names no
  field. I found this on no list.
- I sent the window one malformed Update with `curl`; it was refused as no
  click, which shows nothing about a real click.

## 5. Waits that tonight's events bear on

| Row | The wait, as written | Verdict |
| --- | --- | --- |
| R1 | "until a policy author needs an exclusion the parent-covers-children rule cannot express" | **fired** (sure): the owner's words in #635. The "Not doing" line still stands |
| W3 | one round or every round: "Asked after the first sitting" | **fired** (sure): the sitting was 12-22. I found no record of it being asked yet |
| W20, W21 | until a sitting asks | **not fired** (likely): no ask in the comments I read |
| W12 | "Asked only if a sitting asks for it" | **not fired** (likely) |
| W6 | until a user reports the cost | **cannot tell**: the player study met it, and it is no user |
| R2 | until live evidence that two cycles hurt | **cannot tell**: tonight's download left map and unique tabs out |
| R3 | a duplicate fetch traced to concurrent applies | **cannot tell**: I know of none traced, and did not search tonight's journal |

## 6. Not read, and how sure

- **Not run:** the MCP server (no kept copy), a real click in the window,
  Windows, macOS, a keyring, alpha.1 itself.
- **Not read whole:** the roughly 1,000 deleted reviews (only the desktop
  steps' were), the 225 leftover paragraphs (skimmed), closed issues beyond
  the delegated and not-planned ones, `REVIEW-CHECKLIST.md`, `RUN-LEDGER.md`.
- **Dates** from `notdoing-dates.sh` and `first-dates.sh` are the first commit
  holding the line's opening words; an earlier wording would be older. 2026-10-20
  often means "rewritten then": the owner's "yes to all" to the parks list,
  quoted in `c54111125`.
- **Party** is sure where I quote words or a commit. Where a row says "session"
  for a brief or a seat's fate, it means I found no word of the owner's, not
  that there was none.
- **The row count depends on splitting.** T1 is one row for 34 catalogue rows,
  W27 one for seven faults. Another reader could fairly reach 110 or 170.

## 7. My own pattern (a reading, not a finding)

- The sign-in gap (W1) was recorded in at least seven places from 11-08
  on, by seats, briefs, reviews and a close. Each recorded it correctly. It
  was seen as a first-minute wall only when a person sat down.
- The lists are sorted by where the work was happening, never by who meets the
  gap. The "who meets it" column above had to be written fresh for almost every row.
- Two of the places are deleted at each close, so a gap accepted only in a brief
  or a review (W14 to W18, W28) is afterwards found only by searching history,
  unless the README or a commit message repeats it.
